import React, { useState, useRef, useEffect } from 'react';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { ScrollArea } from '@/components/ui/scroll-area';
import { Alert, AlertTitle, AlertDescription } from '@/components/ui/alert';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { Badge } from '@/components/ui/badge';
import { IconBulb, IconInfoCircle, IconAlertTriangle } from '@tabler/icons-react';
import { cn } from '@/lib/utils';

const SECTIONS = [
  { id: 'introduction', label: 'Introduction' },
  { id: 'getting-started', label: 'Getting Started' },
  { id: 'markdown-editor', label: 'Markdown Editor' },
  { id: 'knowledge-graph', label: 'Knowledge Graph' },
  { id: 'task-management', label: 'Task Management' },
  { id: 'diary-security', label: 'Diary & Security' },
  { id: 'sync-backup', label: 'Sync & Backup' },
  { id: 'keyboard-shortcuts', label: 'Keyboard Shortcuts' },
];

export function UserGuideView() {
  const [activeSection, setActiveSection] = useState('introduction');
  const scrollRef = useRef<HTMLDivElement>(null);

  // Simple scroll spy
  useEffect(() => {
    const handleScroll = () => {
      if (!scrollRef.current) return;
      const sections = SECTIONS.map(s => document.getElementById(s.id));
      const scrollPosition = scrollRef.current.scrollTop + 200; // offset

      for (let i = sections.length - 1; i >= 0; i--) {
        const section = sections[i];
        if (section && section.offsetTop <= scrollPosition) {
          setActiveSection(SECTIONS[i].id);
          break;
        }
      }
    };

    const viewport = scrollRef.current;
    if (viewport) {
      viewport.addEventListener('scroll', handleScroll);
      return () => viewport.removeEventListener('scroll', handleScroll);
    }
  }, []);

  const scrollToSection = (id: string) => {
    const el = document.getElementById(id);
    if (el && scrollRef.current) {
      scrollRef.current.scrollTo({
        top: el.offsetTop - 40, // padding top
        behavior: 'smooth'
      });
      setActiveSection(id);
    }
  };

  return (
    <Flex direction="row" className="h-full bg-background overflow-hidden w-full">
      {/* Left Sidebar TOC */}
      <Box className="w-64 border-r border-border bg-muted/30 hidden md:block flex-shrink-0">
        <ScrollArea className="h-full py-6">
          <Box className="px-4 mb-4">
            <Text as="h3" className="font-semibold text-sm uppercase tracking-wider text-muted-foreground">
              On this page
            </Text>
          </Box>
          <Box className="space-y-1 px-2">
            {SECTIONS.map((section) => (
              <Box
                role="button"
                tabIndex={0}
                key={section.id}
                onClick={() => scrollToSection(section.id)}
                className={cn(
                  "w-full text-left px-3 py-2 text-sm rounded-md transition-colors",
                  activeSection === section.id
                    ? "bg-primary/10 text-primary font-medium"
                    : "text-muted-foreground hover:bg-muted hover:text-foreground"
                )}
              >
                {section.label}
              </Box>
            ))}
          </Box>
        </ScrollArea>
      </Box>

      {/* Main Content */}
      <Box className="flex-1 overflow-y-auto overflow-x-hidden h-full" ref={scrollRef}>
        <Box className="max-w-4xl mx-auto py-12 px-8 lg:px-12">
          
          {/* Introduction */}
          <Box as="section" id="introduction" className="mb-16">
            <Text as="h1" className="scroll-m-20 font-bold tracking-tight mb-4">
              NotoPlus User Guide
            </Text>
            <Text as="p" className="text-xl text-muted-foreground mb-6">
              The ultimate local-first, privacy-respecting personal knowledge management and productivity suite.
            </Text>
            <Text as="p" className="leading-7 [&:not(:first-child)]:mt-6">
              NotoPlus combines the power of a modern Markdown editor, bidirectional linking (Zettelkasten), advanced task management, and a secure personal diary into a single, cohesive desktop application. Built with offline-first principles, your data remains yours, stored locally and securely.
            </Text>
            
            <Alert className="mt-8">
              <IconBulb className="h-4 w-4" />
              <AlertTitle>Tip</AlertTitle>
              <AlertDescription>
                You can press <Badge variant="secondary" className="font-mono">Ctrl + P</Badge> anywhere in the app to open the Command Palette and quickly navigate between notes, tasks, or settings.
              </AlertDescription>
            </Alert>
          </Box>

          {/* Getting Started */}
          <Box as="section" id="getting-started" className="mb-16">
            <Text as="h2" className="scroll-m-20 border-b pb-2 font-semibold tracking-tight first:mt-0 mb-6">
              Getting Started
            </Text>
            <Text as="p" className="leading-7 mb-4">
              When you first launch NotoPlus, a local profile is automatically created to initialize your encrypted local partition. You can start writing notes immediately without creating any accounts.
            </Text>
            <Box as="ul" className="my-6 ml-6 list-disc space-y-2">
              <Box as="li"><Text as="strong">Workspaces:</Text> The highest level of organization. You can create multiple workspaces (e.g., &quot;Work&quot;, &quot;Personal&quot;) to strictly separate data.</Box>
              <Box as="li"><Text as="strong">Folders &amp; Notes:</Text> Inside a workspace, you can create unlimited nested folders to organize your markdown documents.</Box>
            </Box>
          </Box>

          {/* Markdown Editor */}
          <Box as="section" id="markdown-editor" className="mb-16">
            <Text as="h2" className="scroll-m-20 border-b pb-2 font-semibold tracking-tight first:mt-0 mb-6">
              Markdown Editor
            </Text>
            <Text as="p" className="leading-7 mb-4">
              NotoPlus features a block-based WYSIWYG Markdown editor. You do not need to switch between edit and preview modes; formatting is applied instantly as you type.
            </Text>
            
            <Text as="h3" className="scroll-m-20 text-xl font-semibold tracking-tight mt-8 mb-4">Slash Commands</Text>
            <Text as="p" className="leading-7 mb-4">
              Type <Badge variant="outline" className="font-mono">/</Badge> on any empty line to bring up the block insertion menu. From here, you can insert headings, lists, checklists, quotes, code blocks, and dividers without leaving your keyboard.
            </Text>

            <Text as="h3" className="scroll-m-20 text-xl font-semibold tracking-tight mt-8 mb-4">Code Blocks & Syntax Highlighting</Text>
            <Text as="p" className="leading-7 mb-4">
              Type <Badge variant="outline" className="font-mono">```</Badge> followed by a language name (e.g., <Badge variant="outline" className="font-mono">```typescript</Badge>) to create a code block. NotoPlus supports syntax highlighting for over 50 programming languages.
            </Text>
          </Box>

          {/* Knowledge Graph */}
          <Box as="section" id="knowledge-graph" className="mb-16">
            <Text as="h2" className="scroll-m-20 border-b pb-2 font-semibold tracking-tight first:mt-0 mb-6">
              Knowledge Graph & Backlinks
            </Text>
            <Text as="p" className="leading-7 mb-4">
              Build a second brain using the Zettelkasten method. Bidirectional linking allows your notes to organically connect to each other.
            </Text>
            <Alert variant="default" className="mt-6 mb-6">
              <IconInfoCircle className="h-4 w-4" />
              <AlertTitle>How to link notes</AlertTitle>
              <AlertDescription>
                While typing in the editor, type <Badge variant="secondary" className="font-mono">[[</Badge> to open the note suggestion popover. Select a note to create a permanent hyperlink.
              </AlertDescription>
            </Alert>
            <Text as="p" className="leading-7 mb-4">
              Visit the <Text as="strong">Graph View</Text> from the sidebar to see a visual representation of how your thoughts connect. Larger nodes indicate notes with many incoming connections (backlinks).
            </Text>
          </Box>

          {/* Task Management */}
          <Box as="section" id="task-management" className="mb-16">
            <Text as="h2" className="scroll-m-20 border-b pb-2 font-semibold tracking-tight first:mt-0 mb-6">
              Task Management
            </Text>
            <Text as="p" className="leading-7 mb-4">
              More than just notes, NotoPlus is a full-fledged task manager.
            </Text>
            <Box as="ul" className="my-6 ml-6 list-disc space-y-2">
              <Box as="li"><Text as="strong">Due Dates &amp; Times:</Text> Set exact deadlines for your tasks. NotoPlus will alert you when a task is due.</Box>
              <Box as="li"><Text as="strong">Priorities:</Text> Categorize tasks into P1 (Urgent) down to P4 (Low Priority).</Box>
              <Box as="li"><Text as="strong">Recurring Tasks:</Text> Set tasks to repeat Daily, Weekly, Monthly, or Yearly. We also uniquely support Lunar Calendar repeating for Asian holidays!</Box>
            </Box>
          </Box>

          {/* Diary & Security */}
          <Box as="section" id="diary-security" className="mb-16">
            <Text as="h2" className="scroll-m-20 border-b pb-2 font-semibold tracking-tight first:mt-0 mb-6">
              Diary & Security
            </Text>
            <Text as="p" className="leading-7 mb-4">
              The Diary module provides a secure, timeline-based journaling experience.
            </Text>
            <Alert variant="destructive" className="mt-6 mb-6">
              <IconAlertTriangle className="h-4 w-4" />
              <AlertTitle>Important Security Notice</AlertTitle>
              <AlertDescription>
                To access the Diary, you must set up a Master Password and a Security Question in the Settings. If you forget your Master Password AND the answer to your Security Question, your diary entries cannot be recovered as they are securely encrypted.
              </AlertDescription>
            </Alert>
          </Box>

          {/* Sync & Backup */}
          <Box as="section" id="sync-backup" className="mb-16">
            <Text as="h2" className="scroll-m-20 border-b pb-2 font-semibold tracking-tight first:mt-0 mb-6">
              Sync & Backup
            </Text>
            <Text as="p" className="leading-7 mb-4">
              By default, all your notes, images, and tasks are saved directly to your hard drive inside your chosen Workspace directory.
            </Text>
            <Text as="p" className="leading-7 mb-4">
              <Text as="strong">Bring Your Own Storage (BYOS):</Text> Head over to Settings &gt; Sync to select a Vault folder that is managed by Google Drive, OneDrive, or pCloud. NotoPlus will save your notes directly to this folder, allowing your preferred cloud provider to sync them securely in real-time without requiring any account logins.
            </Text>
            <Text as="p" className="leading-7 mb-4">
              <Text as="strong" className="text-primary">💡 Pro Tip for Offline Access:</Text> Make sure to set your Vault folder to <Text as="strong">&quot;Available offline&quot;</Text> (or &quot;Always keep on this device&quot;) in your cloud drive settings. This ensures you can seamlessly use NotoPlus and edit your notes even when you lose internet connection. Changes will automatically sync to the cloud once your connection is restored!
            </Text>
          </Box>

          {/* Keyboard Shortcuts */}
          <Box as="section" id="keyboard-shortcuts" className="mb-16">
            <Text as="h2" className="scroll-m-20 border-b pb-2 font-semibold tracking-tight first:mt-0 mb-6">
              Keyboard Shortcuts
            </Text>
            <Box className="rounded-md border">
              <Table>
                <TableHeader>
                  <TableRow>
                    <TableHead className="w-72">Action</TableHead>
                    <TableHead>Shortcut (Windows/Linux)</TableHead>
                    <TableHead>Shortcut (macOS)</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  <TableRow>
                    <TableCell className="font-medium">Command Palette</TableCell>
                    <TableCell><Badge variant="outline">Ctrl + P</Badge></TableCell>
                    <TableCell><Badge variant="outline">Cmd + P</Badge></TableCell>
                  </TableRow>
                  <TableRow>
                    <TableCell className="font-medium">New Note</TableCell>
                    <TableCell><Badge variant="outline">Ctrl + N</Badge></TableCell>
                    <TableCell><Badge variant="outline">Cmd + N</Badge></TableCell>
                  </TableRow>
                  <TableRow>
                    <TableCell className="font-medium">Save/Sync</TableCell>
                    <TableCell><Badge variant="outline">Ctrl + S</Badge></TableCell>
                    <TableCell><Badge variant="outline">Cmd + S</Badge></TableCell>
                  </TableRow>
                  <TableRow>
                    <TableCell className="font-medium">Toggle Sidebar</TableCell>
                    <TableCell><Badge variant="outline">Ctrl + B</Badge></TableCell>
                    <TableCell><Badge variant="outline">Cmd + B</Badge></TableCell>
                  </TableRow>
                  <TableRow>
                    <TableCell className="font-medium">Insert Link</TableCell>
                    <TableCell><Badge variant="outline">[[</Badge></TableCell>
                    <TableCell><Badge variant="outline">[[</Badge></TableCell>
                  </TableRow>
                  <TableRow>
                    <TableCell className="font-medium">Open Slash Menu</TableCell>
                    <TableCell><Badge variant="outline">/</Badge></TableCell>
                    <TableCell><Badge variant="outline">/</Badge></TableCell>
                  </TableRow>
                </TableBody>
              </Table>
            </Box>
          </Box>

          <Box className="pb-24 flex items-center justify-center text-muted-foreground">
            <Text as="p">End of User Guide. Happy writing!</Text>
          </Box>
        </Box>
      </Box>
    </Flex>
  );
}
