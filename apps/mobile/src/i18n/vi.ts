import { VI_BASE_STRINGS } from './vi/baseStrings';
import { VI_NOTES_STRINGS } from './vi/notesStrings';
import { VI_TASK_FORM_STRINGS } from './vi/taskFormStrings';
import { VI_WORKSPACE_STRINGS } from './vi/workspaceStrings';

export const VI_STRINGS = {
  ...VI_BASE_STRINGS,
  ...VI_NOTES_STRINGS,
  ...VI_TASK_FORM_STRINGS,
  ...VI_WORKSPACE_STRINGS,
} as const;
