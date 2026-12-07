import { IconUsers, IconLogout, IconDots, IconSettings, IconBrandGoogle } from '@tabler/icons-react';
import { useState } from 'react';
import { useShallow } from 'zustand/react/shallow';
import { Surface } from '@/components/ui/surface/Surface';
import {
  DropdownMenu,
  DropdownMenuTrigger,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuLabel,
  DropdownMenuGroup,
} from '@/components/ui/dropdown-menu';
import { SidebarMenu, SidebarMenuItem, SidebarMenuButton } from '@/components/ui/sidebar';
import { SettingsModal } from '@/components/settings/SettingsModal';
import { useAuthStore, useActiveAccount } from '@/stores/useAuthStore';

export function AccountSettingPopover() {
  const [isOpen, setIsOpen] = useState(false);
  const [isSettingsOpen, setIsSettingsOpen] = useState(false);
  const activeAccount = useActiveAccount();
  const { setAuthModalOpen, removeAccount } = useAuthStore(
    useShallow((s) => ({
      setAuthModalOpen: s.setAuthModalOpen,
      removeAccount: s.removeAccount,
    })),
  );

  const handleSwitchAccount = () => {
    setIsOpen(false);
    setAuthModalOpen(true, 'switch');
  };

  const handleLogout = () => {
    setIsOpen(false);
    if (activeAccount) {
      removeAccount(activeAccount.id);
    }
  };

  return (
    <>
      <SidebarMenu>
        <SidebarMenuItem>
          <DropdownMenu open={isOpen} onOpenChange={setIsOpen}>
            <DropdownMenuTrigger
              render={
                <SidebarMenuButton
                  size="lg"
                  className="data-open:bg-sidebar-accent data-popup-open:bg-sidebar-accent data-open:text-sidebar-accent-foreground data-popup-open:text-sidebar-accent-foreground text-foreground hover:text-foreground bg-background border border-border shadow-sm rounded-md"
                >
                  <Surface className="w-8 h-8 flex items-center justify-center bg-muted font-bold text-sm text-foreground rounded-md overflow-hidden">
                    {activeAccount?.picture ? (
                      <img src={activeAccount.picture} alt="Avatar" className="w-full h-full object-cover" />
                    ) : activeAccount ? (
                      activeAccount.name.charAt(0).toUpperCase()
                    ) : (
                      'U'
                    )}
                  </Surface>
                  <div className="grid flex-1 text-left text-sm leading-tight">
                    <span className="truncate font-semibold">{activeAccount?.name || 'Unregistered User'}</span>
                    <span className="truncate text-xs text-muted-foreground">
                      {activeAccount?.email || 'Local Workspace'}
                    </span>
                  </div>
                  <IconDots size="16" className="ml-auto" />
                </SidebarMenuButton>
              }
            />

            <DropdownMenuContent className="w-56" align="start" side="right" sideOffset={8}>
              <DropdownMenuGroup>
                <DropdownMenuLabel>Account</DropdownMenuLabel>
                <DropdownMenuItem onClick={() => setIsSettingsOpen(true)}>
                  <IconSettings size="16" />
                  Settings
                </DropdownMenuItem>
                <DropdownMenuItem onClick={handleSwitchAccount}>
                  <IconUsers size="16" />
                  Switch Account
                </DropdownMenuItem>
              </DropdownMenuGroup>
              <DropdownMenuSeparator />
              {activeAccount ? (
                <DropdownMenuItem onClick={handleLogout}>
                  <IconLogout size="16" />
                  Log Out
                </DropdownMenuItem>
              ) : (
                <DropdownMenuItem
                  onClick={() => {
                    setIsOpen(false);
                    setAuthModalOpen(true, 'login');
                  }}
                >
                  <IconBrandGoogle size="16" />
                  Log In
                </DropdownMenuItem>
              )}
            </DropdownMenuContent>
          </DropdownMenu>
        </SidebarMenuItem>
      </SidebarMenu>

      <SettingsModal open={isSettingsOpen} onOpenChange={setIsSettingsOpen} />
    </>
  );
}
