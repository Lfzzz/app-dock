<script setup lang="ts">
import { ref, watch, onMounted, nextTick } from "vue";
import { DragDropProvider } from "@dnd-kit/vue";
import { move } from "@dnd-kit/helpers";
import {
  getCurrentWindow,
  LogicalSize,
  LogicalPosition,
  primaryMonitor,
  Monitor,
} from "@tauri-apps/api/window";
import { listen } from "@tauri-apps/api/event";
import SortableItem from "./SortableItem.vue";

const DragDropContainer = ref<HTMLElement | null>(null);
const currentHeight = ref(0);
const screenW = ref(0);
const screenH = ref(0);
const monitor = ref<Monitor | null>(null);

onMounted(async () => {
  nextTick(async () => {
    const monitorObj = await primaryMonitor();
    monitor.value = monitorObj;
    if (monitorObj) {
      screenW.value = monitorObj.size.width / monitorObj.scaleFactor;
      screenH.value = monitorObj.size.height / monitorObj.scaleFactor;
    }

    const savedX = localStorage.getItem("window-x");
    const savedY = localStorage.getItem("window-y");
    if (savedX !== null && savedY !== null) {
      await getCurrentWindow().setPosition(
        new LogicalPosition(Number(savedX), Number(savedY))
      );
    } else {
      const x = Math.floor((screenW.value - 800) / 2);
      const y = Math.floor((screenH.value - currentHeight.value) / 2);
      await getCurrentWindow().setPosition(new LogicalPosition(x, y));
    }
    setTimeout(async () => {
      if (DragDropContainer.value) {
        currentHeight.value =
          DragDropContainer.value.offsetHeight + (isEditPattern.value ? 60 : 40);
        await getCurrentWindow().setSize(
          new LogicalSize(800, currentHeight.value)
        );
      }
    }, 100);
  });

  listen("win-hide", () => {
    isEditPattern.value = false;
    emit("edit-pattern-change", false);
  });

  getCurrentWindow().onMoved((e) => {
    // 保存窗口位置到 localStorage
    if (monitor.value) {
      localStorage.setItem("window-x", String(e.payload.x / monitor.value.scaleFactor));
      localStorage.setItem("window-y", String(e.payload.y / monitor.value.scaleFactor));
    }
  });
});

const isEditPattern = ref(false);

const emit = defineEmits<{
  (e: "open-app", path: string): void;
  (e: "update-sort-apps", apps: any[]): void;
  (e: "delete-app", id: string): void;
  (e: "edit-pattern-change", flag: boolean): void;
}>();

const props = defineProps<{
  apps: Array<{
    real_path: string;
    icon_base64: string;
    id: string;
  }>;
}>();

const items = ref<typeof props.apps>([]);

// 监听 apps 变化，同步到本地 items
watch(
  () => props.apps,
  (newVal) => {
    items.value = JSON.parse(JSON.stringify(newVal));
    if (newVal.length === 0) {
      isEditPattern.value = false;
      emit("edit-pattern-change", false);
    }
  },
  { immediate: true, deep: true }
);

function onDragEnd(event: any) {
  items.value = move(items.value, event);
  emit("update-sort-apps", items.value);
}

const editPattern = async () => {
  if (items.value.length === 0) {
    isEditPattern.value = false;
    emit("edit-pattern-change", isEditPattern.value);
    return;
  }
  isEditPattern.value = !isEditPattern.value;
  emit("edit-pattern-change", isEditPattern.value);
  if (DragDropContainer.value) {
    const h =
      DragDropContainer.value.offsetHeight + (isEditPattern.value ? 60 : 40);
    if (isEditPattern.value) {
      await getCurrentWindow().setSize(new LogicalSize(800, h));
    } else {
      setTimeout(async () => {
        await getCurrentWindow().setSize(new LogicalSize(800, h));
      }, 200);
    }
  }
};

const deleteApps = (id: string) => {
  emit("delete-app", id);
  updateWinSize();
};

const updateWinSize = () => {
  setTimeout(async () => {
    if (DragDropContainer.value) {
      const h =
        DragDropContainer.value.offsetHeight + (isEditPattern.value ? 60 : 40);
      await getCurrentWindow().setSize(new LogicalSize(800, h));
    }
  }, 10);
};

defineExpose({
  updateWinSize,
});
</script>

<template>
  <div
    ref="DragDropContainer"
    class="drag-drop-container"
    @click.right="editPattern"
  >
    <!-- 空状态提示 -->
    <div v-if="items.length === 0" class="empty-container">
      <div class="empty-hint-box">
        <img src="../assets/images/add.png" class="add-icon" />
        <p>拖拽桌面图标到此添加</p>
      </div>
      <div class="shortcut-help-box">
        <div class="shortcut-item">
          <p><kbd>ALT</kbd> + <kbd>L</kbd></p>
          <p>显示/隐藏 桌面图标</p>
        </div>
        <div class="shortcut-item">
          <p><kbd>ALT</kbd> + <kbd>A</kbd></p>
          <p>显示/隐藏 小抽屉</p>
        </div>
        <div class="shortcut-item">
          <img src="../assets/images/mouse-right.png" class="mouse-icon" />
          <p>进入/退出 编辑模式</p>
        </div>
      </div>
    </div>

    <!-- 应用图标网格 -->
    <DragDropProvider @dragEnd="onDragEnd">
      <div class="icon-grid">
        <SortableItem
          v-for="(item, index) in items"
          :key="item.id"
          :id="item.id"
          :index="index"
        >
          <div class="icon-container">
            <Transition name="bounce">
              <img
                v-show="isEditPattern"
                src="../assets/images/delete_icon.png"
                class="delete-icon"
                @click="deleteApps(item.id)"
              />
            </Transition>
            <img
              :src="item.icon_base64"
              :class="[isEditPattern ? 'shake-box' : 'icon-img']"
              @click="emit('open-app', item.real_path)"
            />
          </div>
        </SortableItem>
      </div>
    </DragDropProvider>
  </div>
</template>

<style scoped>
.drag-drop-container {
  position: relative;
  z-index: 10;
  min-height: 48px;
}

.icon-container {
  position: relative;
  display: flex;
  justify-content: center;
  align-items: center;
}

.delete-icon {
  position: absolute;
  width: 22px;
  height: 22px;
  right: -8px;
  top: -8px;
  cursor: pointer;
  background: #ffffff;
  border-radius: 100%;
  z-index: 10;
}

/* 图标摇晃动画 */
@keyframes shake {
  0% {
    transform: rotate(0deg);
  }
  25% {
    transform: rotate(-5deg);
  }
  50% {
    transform: rotate(0deg);
  }
  75% {
    transform: rotate(5deg);
  }
  100% {
    transform: rotate(0deg);
  }
}

.shake-box {
  width: 48px;
  height: 48px;
  object-fit: contain;
  animation: shake 0.3s ease-in-out infinite;
  transform-origin: center;
  transition: 0.3s;
  cursor: default;
}

/* 删除按钮出现/消失动画 */
.bounce-enter-active {
  animation: bounce-in 0.3s;
}
.bounce-leave-active {
  animation: bounce-in 0.3s reverse;
}

@keyframes bounce-in {
  0% {
    transform: scale(0);
    opacity: 0;
  }
  100% {
    transform: scale(1);
    opacity: 1;
  }
}

.delete-icon:hover ~ .shake-box {
  opacity: 0.6;
}

/* 空状态容器 */
.empty-container {
  width: 100%;
  color: #ffffff;
  pointer-events: none;
  display: flex;
  align-items: center;
  justify-content: space-around;
}

.empty-container p {
  margin: 0;
}

/* 空状态提示框 */
.empty-hint-box {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  width: 300px;
  height: 189px;
  background: rgba(0, 0, 0, 0.6);
  border-radius: 10px;
}

.add-icon {
  width: 52px;
  height: 52px;
  opacity: 0.9;
  margin-bottom: 10px;
}

/* 快捷键帮助信息框 */
.shortcut-help-box {
  display: flex;
  flex-direction: column;
  align-items: center;
  width: 300px;
  height: 189px;
  background: rgba(0, 0, 0, 0.6);
  border-radius: 10px;
  padding: 20px;
}

.shortcut-item {
  display: flex;
  align-items: center;
  margin-bottom: 30px;
}

.shortcut-item p:first-child {
  margin-right: 10px;
}

.shortcut-item:last-child {
  margin-bottom: 0;
}

.mouse-icon {
  width: 36px;
  height: 36px;
  margin-right: 5px;
}

/* 键盘样式 */
kbd {
  display: inline-block;
  padding: 2px 8px;
  margin: 0 3px;
  font-size: 16px;
  color: #222;
  background: #fff;
  border: 1px solid #bbb;
  border-radius: 3px;
  box-shadow: 0 2px 0 #999, 0 8px 8px rgba(0, 0, 0, 0.1);
  line-height: 1.3;
}

/* 图标网格布局 */
.icon-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, 48px);
  grid-auto-rows: 48px;
  grid-auto-flow: dense;
  gap: 22px;
  padding: 0;
  max-width: 800px;
  margin-inline: auto;
  justify-content: center;
}

/* 应用图标 */
.icon-img {
  width: 48px;
  height: 48px;
  object-fit: contain;
  transition: 0.3s;
}
.icon-img:hover {
  cursor: pointer;
  transform: scale(1.15);
}
</style>
