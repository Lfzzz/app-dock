<script setup>
import { ref, onMounted, watch, nextTick } from "vue";
import { invoke } from "@tauri-apps/api/core";
import dndGrid from "./components/dnd-grid.vue";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useAppStorage } from "./composables/useAppStorage.ts";
import { v4 as uuidv4 } from "uuid";
import { enable } from "@tauri-apps/plugin-autostart";

const { savedApps, loadApps, addApp, removeApp, updateSort } = useAppStorage();

onMounted(async () => {
  loadApps();
  listenAddIcon();
  // 启用开机自启动
  await enable();
});

let timer = null;
const openApp = (path) => {
  if (isEditPattern.value) return;
  if (timer) clearTimeout(timer);

  timer = setTimeout(() => {
    invoke("open_exe", { path });
  }, 300);
};

const dndGridRef = ref(null);

const listenAddIcon = async () => {
  await getCurrentWebview().onDragDropEvent(async (event) => {
    if (event.payload.type === "drop") {
      const paths = event.payload.paths;
      if (paths && paths.length > 0) {
        paths.forEach(async (path) => {
          const lnkInfo = await invoke("get_file_info", {
            path: `${path}`,
            size: 64,
          });
          addApp({
            real_path: lnkInfo.real_path,
            icon_base64: lnkInfo.icon_base64,
            id: uuidv4(),
          });
          dndGridRef.value.updateWinSize();
        });
      }
    }
  });
};

const isEditPattern = ref(false);
const editPatternChange = (flag) => {
  isEditPattern.value = flag;
  if (savedApps.value.length === 0) {
    getCurrentWindow().setAlwaysOnTop(true);
  } else {
    getCurrentWindow().setAlwaysOnTop(flag);
  }
};

watch(
  () => savedApps.value,
  (newVal) => {
    nextTick(async () => {
      console.log(newVal.length);
      if (newVal.length === 0) {
        getCurrentWindow().setAlwaysOnTop(true);
      } else {
        if (isEditPattern.value === false) {
          getCurrentWindow().setAlwaysOnTop(false);
        }
      }
    });
  },
  { immediate: true, deep: true }
);
</script>

<template>
  <main
    id="main"
    :style="{
      padding: isEditPattern ? '40px 0 20px 0' : '20px 0',
      backgroundColor:
        savedApps.length === 0 ? 'rgba(0, 0, 0, 0)' : 'rgba(0, 0, 0, 0.3)',
    }"
  >
    <div
      class="drag-region"
      :class="[isEditPattern ? 'drag-region-active' : '']"
      data-tauri-drag-region
    >
      <div class="drag-icon" data-tauri-drag-region></div>
    </div>
    <dnd-grid
      ref="dndGridRef"
      :apps="savedApps"
      @open-app="openApp"
      @update-sort-apps="updateSort"
      @delete-app="removeApp"
      @edit-pattern-change="editPatternChange"
    ></dnd-grid>
  </main>
</template>

<style scoped>
#main {
  border-radius: 26px;
  width: 100%;
  position: relative;
  transition: 0.3s;
}

.drag-region {
  height: 0px;
  width: 100%;
  left: 0;
  top: 0;
  position: absolute;
  border-radius: 30px;
  display: flex;
  justify-content: center;
  align-items: center;
  cursor: grab;
  overflow: hidden;
  transition: 0.3s;
}

.drag-region-active {
  height: 40px !important;
}

.drag-icon {
  width: 80px;
  height: 6px;
  border-radius: 10px;
  background-color: rgba(255, 255, 255, 0.6);
  position: relative;
  bottom: 4px;
}
.drag-region:active,
.drag-icon:active {
  cursor: grabbing;
  cursor: -webkit-grabbing;
}
</style>
