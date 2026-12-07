import { IconX, IconPlus } from '@tabler/icons-react';




import React from 'react';
import { Flex } from '@/components/ui/Flex';
import { Surface } from '@/components/ui/surface/Surface';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Checkbox } from '@/components/ui/checkbox';

import { SubtaskIcon } from '@/components/icons/SubtaskIcon';
import { INSTANT_ACTION_MS } from '@/constants/timeout';

export interface SubtaskItem {
  id: string;
  title: string;
  completed: boolean;
  subtasks: SubtaskItem[];
}

interface TaskAddSubtasksProps {
  subtasks: SubtaskItem[];
  showArea: boolean;
  onChange: (subtasks: SubtaskItem[]) => void;
  onUpdateShowArea: (show: boolean) => void;
}

export function TaskAddSubtasks({ subtasks, showArea, onChange, onUpdateShowArea }: TaskAddSubtasksProps) {
  const [focusId, setFocusId] = React.useState<string | null>(null);
  const inputRefs = React.useRef<Record<string, HTMLInputElement | null>>({});

  React.useEffect(() => {
    if (focusId && inputRefs.current[focusId]) {
      // Small delay to ensure render is complete
      setTimeout(() => {
        inputRefs.current[focusId]?.focus();
        setFocusId(null);
      }, INSTANT_ACTION_MS);
    }
  }, [focusId, subtasks]);

  if (!showArea && subtasks.length === 0) return null;

  const addSubtask = (afterIndex?: number) => {
    const newSubtasks = [...subtasks];
    const newItem = { id: crypto.randomUUID(), title: '', completed: false, subtasks: [] };
    if (typeof afterIndex === 'number') {
      newSubtasks.splice(afterIndex + 1, 0, newItem);
    } else {
      newSubtasks.push(newItem);
    }
    setFocusId(newItem.id);
    onChange(newSubtasks);
  };

  const addNestedSubtask = (parentIndex: number, afterChildIndex?: number) => {
    const newSubtasks = [...subtasks];
    const parent = newSubtasks[parentIndex];
    if (!parent.subtasks) parent.subtasks = [];
    const newItem = { id: crypto.randomUUID(), title: '', completed: false, subtasks: [] };
    if (typeof afterChildIndex === 'number') {
      parent.subtasks.splice(afterChildIndex + 1, 0, newItem);
    } else {
      parent.subtasks.push(newItem);
    }
    setFocusId(newItem.id);
    onChange(newSubtasks);
  };

  const removeSubtask = (index: number) => {
    const newSubtasks = [...subtasks];
    newSubtasks.splice(index, 1);
    onChange(newSubtasks);
    if (newSubtasks.length === 0) {
      onUpdateShowArea(false);
    }
  };

  const removeNestedSubtask = (parentIndex: number, childIndex: number) => {
    const newSubtasks = [...subtasks];
    newSubtasks[parentIndex].subtasks.splice(childIndex, 1);
    onChange(newSubtasks);
  };

  const updateSubtaskTitle = (index: number, title: string) => {
    const newSubtasks = [...subtasks];
    newSubtasks[index].title = title;
    onChange(newSubtasks);
  };

  const updateSubtaskCompleted = (index: number, completed: boolean) => {
    const newSubtasks = [...subtasks];
    newSubtasks[index].completed = completed;
    onChange(newSubtasks);
  };

  const updateNestedTitle = (pIndex: number, cIndex: number, title: string) => {
    const newSubtasks = [...subtasks];
    newSubtasks[pIndex].subtasks[cIndex].title = title;
    onChange(newSubtasks);
  };

  const updateNestedCompleted = (pIndex: number, cIndex: number, completed: boolean) => {
    const newSubtasks = [...subtasks];
    newSubtasks[pIndex].subtasks[cIndex].completed = completed;
    onChange(newSubtasks);
  };

  return (
    <Flex direction="col" className="mt-2">
      {subtasks.map((element, index) => (
        <Flex key={element.id} direction="col" className="group/item">
          <Surface variant="transparent" align="center" className="group py-1 border-transparent hover:border-border transition-colors" border="default" borderPosition="bottom">
            <Checkbox checked={element.completed} onCheckedChange={(c) => updateSubtaskCompleted(index, !!c)} className="mr-2 shrink-0" />
            <Input
              ref={(el) => { inputRefs.current[element.id] = el; }}
              value={element.title}
              autoFocus={focusId === element.id}
              onChange={(e) => updateSubtaskTitle(index, e.target.value)}
              className="flex-1 py-1 h-auto text-sm border-none shadow-none focus-visible:ring-0 px-0 bg-transparent text-foreground"
              placeholder="Subtask title"
              onKeyDown={(e) => { if (e.key === 'Enter') addSubtask(index); }}
            />
            <Button variant="ghost" size="icon" className="text-muted-foreground hover:text-foreground shrink-0 opacity-0 group-hover:opacity-100 mr-2 h-8 w-8 active:scale-95" onClick={() => addNestedSubtask(index)} title="Add subtask">
              <SubtaskIcon className="w-4 h-4" />
            </Button>
            <Button variant="ghost" size="icon" className="text-muted-foreground hover:text-destructive shrink-0 opacity-0 group-hover:opacity-100 h-8 w-8 active:scale-95" onClick={() => removeSubtask(index)} title="Remove">
              <IconX strokeWidth={1.5} className="w-5 h-5" />
            </Button>
          </Surface>

          {/* Nested Subtasks */}
          {element.subtasks && element.subtasks.length > 0 && (
            <Flex direction="col" className="ml-8 mt-0">
              {element.subtasks.map((sub, subIdx) => (
                <Surface variant="transparent" key={sub.id} align="center" className="group py-1 border-transparent hover:border-border transition-colors" border="default" borderPosition="bottom">
                  <Checkbox checked={sub.completed} onCheckedChange={(c) => updateNestedCompleted(index, subIdx, !!c)} className="mr-2 shrink-0" />
                  <Input
                    ref={(el) => { inputRefs.current[sub.id] = el; }}
                    value={sub.title}
                    autoFocus={focusId === sub.id}
                    onChange={(e) => updateNestedTitle(index, subIdx, e.target.value)}
                    className="flex-1 py-1 h-auto text-sm border-none shadow-none focus-visible:ring-0 px-0 bg-transparent text-foreground"
                    placeholder="Nested subtask title"
                    onKeyDown={(e) => { if (e.key === 'Enter') addNestedSubtask(index, subIdx); }}
                  />
                  <Button variant="ghost" size="icon" className="text-muted-foreground hover:text-destructive shrink-0 opacity-0 group-hover:opacity-100 h-8 w-8 active:scale-95" onClick={() => removeNestedSubtask(index, subIdx)} title="Remove">
                    <IconX strokeWidth={1.5} className="w-5 h-5" />
                  </Button>
                </Surface>
              ))}
            </Flex>
          )}
        </Flex>
      ))}

      <Button variant="ghost" size="sm" className="font-semibold text-muted-foreground hover:text-muted-foreground bg-transparent hover:bg-background border-none justify-start self-start mt-2 h-8 active:scale-95" style={{ marginLeft: '38px' }} onClick={() => addSubtask()}>
        <IconPlus strokeWidth={1.5} className="w-5 h-5 mr-2" />
        Add a subtask
      </Button>
    </Flex>
  );
}
