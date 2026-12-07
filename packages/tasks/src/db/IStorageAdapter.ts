import type { TasksData } from '../types';

export interface IStorageAdapter {
  getTasks(): Promise<TasksData>;
  saveTasks(data: TasksData): Promise<void>;
  setupSync?(onChange: () => void): void;

  getItem(key: string): Promise<string | null>;
  setItem(key: string, value: string): Promise<void>;
  removeItem(key: string): Promise<void>;
}
