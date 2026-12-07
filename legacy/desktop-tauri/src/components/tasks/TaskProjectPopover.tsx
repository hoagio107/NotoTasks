import { IconSearch, IconPlus, IconCheck, IconInbox } from '@tabler/icons-react';
import React, { useState, useMemo, useRef, useEffect } from 'react';
import { useShallow } from 'zustand/react/shallow';
import { Popover, PopoverTrigger, PopoverContent } from '@/components/ui/popover';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { Input } from '@/components/ui/input';
import { useTasksStore } from '@notoplus/tasks';
import { cn } from '@/lib/utils';
import { INSTANT_ACTION_MS } from '@/constants/timeout';
import { DEFAULT_PROJECT_ICON } from '@/constants/constants';
import { ProjectIcon } from './ProjectIcon';
import { TaskProjectCreateInlineForm } from './TaskProjectCreateInlineForm';

const DEFAULT_BRAND_COLOR = 'var(--color-brand-500)';

interface TaskProjectPopoverProps {
  open?: boolean;
  onOpenChange?: (open: boolean) => void;
  children?: React.ReactNode;
  projectId?: string;
  onChange: (projectId?: string) => void;
  side?: 'top' | 'right' | 'bottom' | 'left';
  align?: 'start' | 'center' | 'end';
  sideOffset?: number;
}

export interface TaskProjectViewProps {
  projectId?: string;
  projects?: { id: string; name: string; icon?: string; colorClass?: string }[];
  onChange: (projectId?: string) => void | Promise<void>;
  onClose: () => void;
}

function renderProjectItemIcon(icon?: string, colorClass?: string) {
  return <ProjectIcon icon={icon} colorClass={colorClass} sizeClass="w-4 h-4" />;
}

export function TaskProjectView({
  projectId,
  projects: propsProjects,
  onChange,
  onClose,
}: TaskProjectViewProps) {
  const { projects: storeProjects, addProject } = useTasksStore(
    useShallow((s) => ({ projects: s.projects, addProject: s.addProject })),
  );
  const projects = propsProjects ?? storeProjects;

  const [searchTerm, setSearchTerm] = useState('');
  const [view, setView] = useState<'list' | 'create'>('list');

  const [draftName, setDraftName] = useState('');
  const [draftColor, setDraftColor] = useState(DEFAULT_BRAND_COLOR);
  const [draftIcon, setDraftIcon] = useState('');
  const [customIcons, setCustomIcons] = useState<string[]>([]);

  const inputRef = useRef<HTMLInputElement>(null);
  const createInputRef = useRef<HTMLInputElement>(null);
  const [internalProjectId, setInternalProjectId] = useState<string | undefined>(projectId);

  useEffect(() => {
    setSearchTerm('');
    setView('list');
    setInternalProjectId(projectId);
    setTimeout(() => {
      inputRef.current?.focus();
    }, INSTANT_ACTION_MS);
  }, [projectId]);

  const allProjects = useMemo(
    () => [...projects].sort((a, b) => a.name.localeCompare(b.name)),
    [projects],
  );

  const filteredProjects = useMemo(() => {
    if (!searchTerm) return allProjects;
    const q = searchTerm.toLowerCase();
    return allProjects.filter((p) => p.name.toLowerCase().includes(q));
  }, [allProjects, searchTerm]);

  const hasExactMatch = useMemo(
    () => allProjects.some((p) => p.name.toLowerCase() === searchTerm.toLowerCase()),
    [allProjects, searchTerm],
  );

  const handleSelect = (id?: string) => {
    setInternalProjectId(id);
    void onChange(id);
    onClose();
  };

  const handleInitCreate = () => {
    setDraftName(searchTerm.trim());
    setDraftColor(DEFAULT_BRAND_COLOR);
    setDraftIcon('');
    setView('create');
    setTimeout(() => {
      createInputRef.current?.focus();
    }, INSTANT_ACTION_MS);
  };

  const handleSaveCreate = async () => {
    if (!draftName.trim()) return;
    const proj = await addProject(draftName.trim(), draftColor, draftIcon || DEFAULT_PROJECT_ICON);
    if (proj) {
      setInternalProjectId(proj.id);
      void onChange(proj.id);
      setView('list');
      setSearchTerm('');
    }
  };

  const handleAddCustomIcon = (svg: string) => {
    setCustomIcons((prev) => [...prev, svg]);
    setDraftIcon(svg);
  };

  const handleRemoveCustomIcon = (svg: string) => {
    setCustomIcons((prev) => prev.filter((i) => i !== svg));
    if (draftIcon === svg) {
      setDraftIcon('');
    }
  };

  const handleSearchKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    if (e.key !== 'Enter') return;
    if (searchTerm && !hasExactMatch) {
      handleInitCreate();
    } else if (filteredProjects.length > 0) {
      handleSelect(filteredProjects[0].id);
    }
  };

  return (
    <Box
      className="flex flex-col w-full bg-background text-foreground"
      onKeyDown={(e) => e.stopPropagation()}
    >
      {view === 'list' && (
        <Flex direction="col">
          <Box className="p-2 border-b border-border relative">
            <IconSearch className="w-4 h-4 absolute left-5 top-1/2 -translate-y-1/2" />
            <Input
              ref={inputRef}
              type="text"
              placeholder="Search project..."
              className="pl-9 h-9 border-0 focus-visible:ring-0 focus-visible:ring-offset-0 shadow-none bg-transparent"
              value={searchTerm}
              onChange={(e) => setSearchTerm(e.target.value)}
              onKeyDown={handleSearchKeyDown}
            />
          </Box>

          <Box className="max-h-60 overflow-y-auto custom-scrollbar">
            <Box className="p-1.5 flex flex-col gap-0.5">
              {!searchTerm && (
                <Flex
                  align="center"
                  className={cn(
                    'px-2 pr-3 py-1.5 rounded-sm cursor-pointer transition-colors text-sm hover:bg-accent hover:text-accent-foreground',
                    !internalProjectId ? 'font-medium text-foreground' : 'text-muted-foreground',
                  )}
                  onMouseDown={(e) => e.preventDefault()}
                  onClick={() => handleSelect(undefined)}
                >
                  <Box className="w-5 h-5 shrink-0 flex items-center justify-center mr-2">
                    <IconInbox className={cn('w-5 h-5', !internalProjectId ? '-solid' : '')} />
                  </Box>
                  <Text as="span" className="flex-1 truncate">
                    No Project
                  </Text>
                  {!internalProjectId && <IconCheck className="w-4 h-4 shrink-0" />}
                </Flex>
              )}

              {filteredProjects.map((project) => {
                const isSelected = internalProjectId === project.id;
                const iconColor = project.colorClass?.startsWith('#')
                  ? 'color-mix(in srgb, var(--prj-color) 70%, var(--foreground))'
                  : project.colorClass;
                return (
                  <Flex
                    key={project.id}
                    align="center"
                    className={cn(
                      'px-2 pr-3 py-1.5 rounded-sm cursor-pointer transition-colors text-sm hover:bg-accent hover:text-accent-foreground text-foreground',
                      isSelected && 'font-medium',
                    )}
                    onMouseDown={(e) => e.preventDefault()}
                    onClick={() => handleSelect(project.id)}
                  >
                    <Box
                      className="w-5 h-5 shrink-0 flex items-center justify-center mr-2"
                      style={
                        {
                          '--prj-color': project.colorClass,
                          color: iconColor,
                        } as React.CSSProperties
                      }
                    >
                      {renderProjectItemIcon(project.icon, project.colorClass)}
                    </Box>
                    <Text as="span" className="flex-1 truncate">
                      {project.name}
                    </Text>
                    {isSelected && <IconCheck className="w-4 h-4 shrink-0" />}
                  </Flex>
                );
              })}

              {searchTerm && !hasExactMatch && (
                <Flex
                  align="center"
                  className="px-2 pr-3 py-1.5 rounded-sm cursor-pointer hover:bg-accent text-sm text-foreground active:scale-95"
                  onMouseDown={(e) => e.preventDefault()}
                  onClick={handleInitCreate}
                >
                  <Box className="relative w-5 h-5 mr-3 shrink-0 flex items-center justify-center">
                    <IconPlus className="w-4 h-4" />
                  </Box>
                  <Text as="span" className="flex-1 truncate">
                    Create Project &quot;{searchTerm}&quot;
                  </Text>
                </Flex>
              )}

              {filteredProjects.length === 0 && (!searchTerm || hasExactMatch) && (
                <Box className="px-3 py-4 text-center text-sm text-muted-foreground">
                  No projects found.
                </Box>
              )}
            </Box>
          </Box>
        </Flex>
      )}

      {view === 'create' && (
        <TaskProjectCreateInlineForm
          createInputRef={createInputRef}
          draftName={draftName}
          onDraftNameChange={setDraftName}
          draftColor={draftColor}
          onDraftColorChange={setDraftColor}
          draftIcon={draftIcon}
          onDraftIconChange={setDraftIcon}
          customIcons={customIcons}
          onAddCustomIcon={handleAddCustomIcon}
          onRemoveCustomIcon={handleRemoveCustomIcon}
          onCancel={() => {
            setView('list');
            setTimeout(() => {
              inputRef.current?.focus();
            }, INSTANT_ACTION_MS);
          }}
          onSave={handleSaveCreate}
        />
      )}
    </Box>
  );
}

export function TaskProjectPopover({
  projectId,
  onChange,
  open: controlledOpen,
  onOpenChange: setControlledOpen,
  children,
  side = 'bottom',
  align = 'start',
  sideOffset = 4,
}: TaskProjectPopoverProps) {
  const [isUncontrolledOpen, setIsUncontrolledOpen] = useState(false);
  const isOpen = controlledOpen ?? isUncontrolledOpen;

  const handleOpenChange = (newOpen: boolean) => {
    setIsUncontrolledOpen(newOpen);
    setControlledOpen?.(newOpen);
  };

  return (
    <Popover open={isOpen} onOpenChange={handleOpenChange}>
      <PopoverTrigger asChild>{children}</PopoverTrigger>
      <PopoverContent
        side={side}
        align={align}
        sideOffset={sideOffset}
        className="w-64 p-0 overflow-hidden"
        style={{ maxHeight: 'var(--radix-popover-content-available-height)' }}
      >
        {isOpen && (
          <TaskProjectView
            projectId={projectId}
            onChange={onChange}
            onClose={() => handleOpenChange(false)}
          />
        )}
      </PopoverContent>
    </Popover>
  );
}

export type WidgetProjectViewProps = TaskProjectViewProps;
export { TaskProjectView as WidgetProjectView };
export { TaskProjectPopover as WidgetProjectPopover };
