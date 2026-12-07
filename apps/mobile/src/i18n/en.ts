import type { AppStrings } from './types';
import { EN_BASE_STRINGS } from './en/baseStrings';
import { EN_NOTES_STRINGS } from './en/notesStrings';
import { EN_TASK_FORM_STRINGS } from './en/taskFormStrings';
import { EN_WORKSPACE_STRINGS } from './en/workspaceStrings';

export const EN_STRINGS: AppStrings = {
  ...EN_BASE_STRINGS,
  ...EN_NOTES_STRINGS,
  ...EN_TASK_FORM_STRINGS,
  ...EN_WORKSPACE_STRINGS,
};
