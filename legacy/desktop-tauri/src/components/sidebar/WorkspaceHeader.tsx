import { IconDots, IconCheck, IconPlus, IconPencil } from '@tabler/icons-react';
import { useState, useEffect } from 'react';
import { SidebarMenu, SidebarMenuItem } from '@/components/ui/sidebar';
import { getDbKey } from '@/api/db/helpers';
import {
  DropdownMenu,
  DropdownMenuTrigger,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuLabel,
  DropdownMenuGroup,
} from '@/components/ui/dropdown-menu';
import { CreateWorkspaceDialog, type Workspace } from './CreateWorkspaceDialog';

const DATA_DIR_KEY = 'localnote-data-dir';
const WORKSPACES_KEY = 'localnote-workspaces';

function getContrastColor(hexcolor: string | undefined): string {
  if (!hexcolor?.startsWith('#')) return '#ffffff';
  const hex = hexcolor.replace('#', '');
  if (hex.length !== 6 && hex.length !== 3) return '#ffffff';

  let r: number;
  let g: number;
  let b: number;
  if (hex.length === 3) {
    r = parseInt(hex[0] + hex[0], 16);
    g = parseInt(hex[1] + hex[1], 16);
    b = parseInt(hex[2] + hex[2], 16);
  } else {
    r = parseInt(hex.substring(0, 2), 16);
    g = parseInt(hex.substring(2, 4), 16);
    b = parseInt(hex.substring(4, 6), 16);
  }

  const yiq = (r * 299 + g * 587 + b * 114) / 1000;
  return yiq >= 128 ? '#000000' : '#ffffff';
}

export function WorkspaceHeader() {
  const [isOpen, setIsOpen] = useState(false);
  const [isCreateOpen, setIsCreateOpen] = useState(false);
  const [editWorkspace, setEditWorkspace] = useState<Workspace | undefined>(undefined);
  const [workspaces, setWorkspaces] = useState<Workspace[]>([]);
  const [activeWorkspacePath, setActiveWorkspacePath] = useState<string>('');

  useEffect(() => {
    const storedDir = localStorage.getItem(getDbKey(DATA_DIR_KEY)) || 'Default';
    setActiveWorkspacePath(storedDir);

    const workspacesStorageKey = getDbKey(WORKSPACES_KEY);
    const storedWorkspaces = localStorage.getItem(workspacesStorageKey);
    if (storedWorkspaces) {
      try {
        setWorkspaces(JSON.parse(storedWorkspaces) as Workspace[]);
      } catch (err) {
        console.warn('Failed to parse stored workspaces:', err);
      }
    } else {
      const defaultName = storedDir === 'Default' ? 'NotoPlus' : storedDir.split(/[\\/]/).pop() || 'Workspace';
      const initial: Workspace[] = [{ id: 'default', name: defaultName, path: storedDir }];
      setWorkspaces(initial);
      localStorage.setItem(workspacesStorageKey, JSON.stringify(initial));
    }
  }, []);

  const activeWorkspace = workspaces.find((w) => w.path === activeWorkspacePath) ??
    workspaces[0] ?? { name: 'NotoPlus', path: '' };

  const handleSaveWorkspace = (workspaceToSave: Workspace) => {
    const newWorkspaces = [...workspaces];
    const existingIndex = newWorkspaces.findIndex((w) => w.id === workspaceToSave.id);
    const workspacesStorageKey = getDbKey(WORKSPACES_KEY);

    if (existingIndex >= 0) {
      newWorkspaces[existingIndex] = workspaceToSave;
      localStorage.setItem(workspacesStorageKey, JSON.stringify(newWorkspaces));
      setWorkspaces(newWorkspaces);
    } else {
      if (!newWorkspaces.find((w) => w.path === workspaceToSave.path)) {
        newWorkspaces.push(workspaceToSave);
        localStorage.setItem(workspacesStorageKey, JSON.stringify(newWorkspaces));
        setWorkspaces(newWorkspaces);
      }
      localStorage.setItem(getDbKey(DATA_DIR_KEY), workspaceToSave.path);
      window.location.reload();
    }
  };

  const handleSwitchWorkspace = (path: string) => {
    localStorage.setItem(getDbKey(DATA_DIR_KEY), path);
    window.location.reload();
  };

  return (
    <>
      <SidebarMenu>
        <SidebarMenuItem>
          <div className="flex items-center w-full gap-2 px-2 py-1.5">
            <div
              className="relative w-8 h-8 flex-shrink-0 flex items-center justify-center font-bold text-sm rounded-md overflow-hidden"
              style={{
                backgroundColor: activeWorkspace.color || 'var(--color-neutral-950)',
                color: getContrastColor(activeWorkspace.color || '#000000'),
              }}
            >
              <span>{activeWorkspace.name.charAt(0).toUpperCase()}</span>
            </div>
            <div className="grid flex-1 text-left text-sm leading-tight">
              <span className="truncate font-semibold">{activeWorkspace.name}</span>
            </div>
            <DropdownMenu open={isOpen} onOpenChange={setIsOpen}>
              <DropdownMenuTrigger
                render={
                  <button className="flex items-center justify-center w-6 h-6 rounded-md hover:bg-sidebar-accent hover:text-sidebar-accent-foreground text-muted-foreground transition-colors outline-none focus-visible:ring-2 focus-visible:ring-ring">
                    <IconDots size="16" />
                  </button>
                }
              />

              <DropdownMenuContent className="w-64" align="start" side="right" sideOffset={8}>
                <DropdownMenuGroup>
                  <DropdownMenuLabel>Workspaces</DropdownMenuLabel>

                  {workspaces.map((workspace) => (
                    <DropdownMenuItem
                      key={workspace.id}
                      className="group flex items-center justify-between cursor-pointer"
                      onClick={() => handleSwitchWorkspace(workspace.path)}
                    >
                      <div className="flex items-center gap-2">
                        <div
                          className="w-6 h-6 flex flex-shrink-0 items-center justify-center font-bold text-xs rounded-md"
                          style={{
                            backgroundColor: workspace.color || 'var(--color-neutral-950)',
                            color: getContrastColor(workspace.color || '#000000'),
                          }}
                        >
                          {workspace.name.charAt(0).toUpperCase()}
                        </div>
                        <span className="text-sm font-normal">{workspace.name}</span>
                      </div>
                      <div className="flex items-center gap-1">
                        <div
                          className="opacity-0 group-hover:opacity-100 p-1 hover:bg-accent rounded-md text-muted-foreground hover:text-foreground transition-opacity active:scale-95"
                          onClick={(e) => {
                            e.stopPropagation();
                            setEditWorkspace(workspace);
                            setIsCreateOpen(true);
                            setIsOpen(false);
                          }}
                          title="Edit Workspace"
                        >
                          <IconPencil size="14" />
                        </div>
                        {activeWorkspacePath === workspace.path && <IconCheck size="16" className="ml-1" />}
                      </div>
                    </DropdownMenuItem>
                  ))}
                </DropdownMenuGroup>

                <DropdownMenuSeparator />

                <DropdownMenuItem
                  className="cursor-pointer"
                  onClick={() => {
                    setEditWorkspace(undefined);
                    setIsCreateOpen(true);
                  }}
                >
                  <IconPlus size="16" className="mr-2" />
                  New Workspace
                </DropdownMenuItem>
              </DropdownMenuContent>
            </DropdownMenu>
          </div>
        </SidebarMenuItem>
      </SidebarMenu>

      <CreateWorkspaceDialog
        open={isCreateOpen}
        onOpenChange={setIsCreateOpen}
        onSuccess={handleSaveWorkspace}
        initialData={editWorkspace}
      />
    </>
  );
}
