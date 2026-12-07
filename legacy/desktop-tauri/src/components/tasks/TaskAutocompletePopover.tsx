import React, { useEffect, useState } from 'react';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { useTasksStore } from '@notoplus/tasks';
import * as chrono from 'chrono-node';
import { Button } from '@/components/ui/button';
import { Text } from '@/components/ui/Text';
import { Box } from '@/components/ui';
import { format } from 'date-fns';
import type { Project } from '@notoplus/tasks';
import { ProjectIcon } from './ProjectIcon';

export type AutocompleteType = 'tag' | 'project' | 'date' | null;

interface TaskAutocompletePopoverProps {
  isOpen: boolean;
  type: AutocompleteType;
  query: string;
  caretPos: { top: number; left: number; height: number };
  onSelect: (type: AutocompleteType, value: string | number) => void;
  onClose: () => void;
}

export function TaskAutocompletePopover({
  isOpen,
  type,
  query,
  caretPos,
  onSelect,
  onClose
}: TaskAutocompletePopoverProps) {
  const tasks = useTasksStore((s) => s.tasks);
  const projects = useTasksStore((s) => s.projects);
  const globalTags = useTasksStore((s) => s.globalTags);
  const [selectedIndex, setSelectedIndex] = useState(0);

  // Compute options based on type and query
  const options = React.useMemo<{ id: string; label: string; value: string | number; project?: Project }[]>(() => {
    if (!query && type !== 'date' && type !== 'project') return [];
    const q = query.toLowerCase().trim();

    if (type === 'tag') {
      const allTags = new Set<string>(globalTags.map((gt) => gt.name));
      tasks.forEach(t => t.tags?.forEach(tag => allTags.add(tag)));
      const tagsArray = Array.from(allTags);
      
      const matched = tagsArray.filter(t => t.toLowerCase().includes(q));
      // If the query itself is not in the matched tags, we can add it as a "Create new tag" option
      if (q && !matched.some(t => t.toLowerCase() === q)) {
        matched.unshift(query);
      }
      return matched.map(t => ({ id: t, label: `#${t}`, value: t }));
    }

    if (type === 'project') {
      const matched: Array<{ id: string; label: string; value: string; project?: Project }> = projects
        .filter(p => p.name.toLowerCase().includes(q))
        .map(p => ({ id: p.id, label: p.name, value: p.id, project: p }));
        
      if (!matched.some(p => p.label.toLowerCase() === q)) {
        matched.push({ id: '__create__', label: 'Add new project', value: '__CREATE_PROJECT__' });
      }
      return matched;
    }

    if (type === 'date') {
      if (!q) return [];
      const parsed = chrono.parse(q);
      if (parsed.length > 0) {
        const date = parsed[0].start.date();
        return [{
          id: date.getTime().toString(),
          label: format(date, 'MMM d, yyyy (h:mm a)'),
          value: date.getTime()
        }];
      }
      return [];
    }

    return [];
  }, [type, query, tasks, projects, globalTags]);

  // Reset selection when query/type changes
  useEffect(() => {
    setSelectedIndex(0);
  }, [type, query]);

  // Expose keyboard navigation to parent via custom event or just handle it globally?
  // Wait, the parent Input has focus. We must listen to window events OR the parent must forward them.
  // Using global event listener for simplicity, but only active when isOpen is true.
  useEffect(() => {
    if (!isOpen || options.length === 0) return;

    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'ArrowDown') {
        e.preventDefault();
        setSelectedIndex(prev => (prev + 1) % options.length);
      } else if (e.key === 'ArrowUp') {
        e.preventDefault();
        setSelectedIndex(prev => (prev - 1 + options.length) % options.length);
      } else if (e.key === 'Enter' || (e.key === ' ' && type === 'tag')) {
        e.preventDefault();
        e.stopPropagation();
        onSelect(type, options[selectedIndex].value);
      } else if (e.key === 'Escape') {
        e.preventDefault();
        onClose();
      }
    };

    window.addEventListener('keydown', handleKeyDown, true);
    return () => window.removeEventListener('keydown', handleKeyDown, true);
  }, [isOpen, options, selectedIndex, type, onSelect, onClose]);

  if (!isOpen) return null;

  return (
    <Popover open={isOpen} onOpenChange={(o) => !o && onClose()}>
      <PopoverTrigger asChild>
        <Box
          className="absolute w-px pointer-events-none"
          style={{ top: caretPos.top + 8, left: caretPos.left, height: caretPos.height || 20 }}
        />
      </PopoverTrigger>
      <PopoverContent
        onOpenAutoFocus={(e) => e.preventDefault()}
      >
        {options.length === 0 ? (
          <Text className="p-2 text-sm text-muted-foreground">No matches</Text>
        ) : (
          options.map((opt, idx) => (
            <React.Fragment key={opt.id}>
              {opt.value === '__CREATE_PROJECT__' && options.length === 1 && (
                <Text className="px-2 pt-2 pb-1 text-sm text-muted-foreground">No matches</Text>
              )}
              <Button
                variant="ghost"
              className={`w-full justify-start px-2 py-1.5 h-auto ${idx === selectedIndex ? 'bg-muted' : ''}`}
              onClick={() => onSelect(type, opt.value)}
              onMouseEnter={() => setSelectedIndex(idx)}
            >
              {type === 'project' && opt.project ? (
                <Box className="shrink-0 mr-2">
                  <ProjectIcon
                    icon={opt.project.icon}
                    colorClass={opt.project.colorClass}
                    sizeClass="w-4 h-4"
                  />
                </Box>
                ) : null}
                <Text className="text-sm truncate">{opt.label}</Text>
              </Button>
            </React.Fragment>
          ))
        )}
      </PopoverContent>
    </Popover>
  );
}
