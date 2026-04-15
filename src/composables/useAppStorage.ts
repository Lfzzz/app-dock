import { ref } from "vue";

const STORAGE_KEY = "saved-apps";

/** 应用数据结构 */
export interface AppItem {
  id: string;
  real_path: string;
  icon_base64: string;
  name?: string;
}

/**
 * 从文件路径中提取文件名（不含扩展名）
 * @param path - 文件完整路径
 * @returns 提取的文件名，路径无效时返回"未知"
 */
function getFileName(path: string): string {
  if (!path) return "未知";
  const parts = path.split(/[/\\]/);
  const fileName = parts[parts.length - 1];
  return fileName.replace(/\.\w+$/, "") || "未知";
}

/**
 * 应用存储管理 - 管理桌面图标的持久化存储
 */
export function useAppStorage() {
  const savedApps = ref<AppItem[]>([]);

  /**
   * 从 localStorage 加载已保存的应用列表
   */
  function loadApps(): void {
    try {
      const stored = localStorage.getItem(STORAGE_KEY);
      if (stored) {
        savedApps.value = JSON.parse(stored) as AppItem[];
      }
    } catch (e) {
      console.error("加载应用失败:", e);
      savedApps.value = [];
    }
  }

  function saveApps(): void {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(savedApps.value));
    } catch (e) {
      console.error("保存应用失败:", e);
    }
  }

  function addApp(app: AppItem): void {
    const exists = savedApps.value.some((a) => a.real_path === app.real_path);
    if (!exists) {
      const appWithName: AppItem = {
        ...app,
        name: app.name || getFileName(app.real_path),
      };
      savedApps.value.push(appWithName);
      saveApps();
    }
  }

  function removeApp(id: string): void {
    savedApps.value = savedApps.value.filter((a) => a.id !== id);
    saveApps();
  }

  function updateSort(newApps: AppItem[]): void {
    const idOrder = newApps.map((app) => app.id);
    savedApps.value = idOrder
      .map((id) => savedApps.value.find((app) => app.id === id))
      .filter((item): item is AppItem => item !== undefined);
    saveApps();
  }

  return {
    savedApps,
    loadApps,
    addApp,
    removeApp,
    updateSort,
  };
}
