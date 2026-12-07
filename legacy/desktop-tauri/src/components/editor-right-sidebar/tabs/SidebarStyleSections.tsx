import { useState } from 'react';
import { IconPlus, IconMinus, IconDots, IconWaveSine, IconTypography } from '@tabler/icons-react';
import { Flex } from '@/components/ui/Flex';
import { ImagePicker } from '@/components/ui/image-picker';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { Surface } from '@/components/ui/surface/Surface';
import { Button } from '@/components/ui/button';
import {
  DropdownMenu,
  DropdownMenuTrigger,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
} from '@/components/ui/dropdown-menu';
import {
  AlertDialog,
  AlertDialogContent,
  AlertDialogHeader,
  AlertDialogTitle,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogCancel,
  AlertDialogAction,
} from '@/components/ui/alert-dialog';

const SECTION_TITLE_CLS =
  'flex h-8 shrink-0 items-center rounded-md pr-2 text-xs font-semibold text-foreground/90 mb-0.5';

export function SidebarCoverSection({
  coverImage,
  coverHeight,
  onSelectCover,
  onRemoveCover,
  onSelectHeight,
}: {
  coverImage?: string;
  coverHeight?: 'small' | 'medium' | 'large';
  onSelectCover: (url: string) => Promise<void>;
  onRemoveCover: () => void;
  onSelectHeight: (height: 'small' | 'medium' | 'large') => void;
}) {
  const [isCoverPopoverOpen, setIsCoverPopoverOpen] = useState(false);
  const [isRemoveCoverAlertOpen, setIsRemoveCoverAlertOpen] = useState(false);
  const resolvedHeight = coverHeight || 'medium';

  return (
    <Box className="space-y-2 pt-3">
      <Text as="h3" className={SECTION_TITLE_CLS}>
        Cover
      </Text>
      <Box>
        <Flex className="pr-2 py-1 rounded-lg items-center justify-between text-muted-foreground">
          <Text size="sm" className="font-medium">
            Cover Image
          </Text>
          <Flex gap="2">
            {coverImage ? (
              <>
                <DropdownMenu open={isCoverPopoverOpen} onOpenChange={setIsCoverPopoverOpen}>
                  <DropdownMenuTrigger asChild>
                    <button className="w-8 h-6 rounded border border-border text-muted-foreground overflow-hidden hover:opacity-80 active:scale-95 transition-all outline-none focus-visible:ring-2 focus-visible:ring-ring">
                      <img src={coverImage} alt="" className="w-full h-full object-cover" />
                    </button>
                  </DropdownMenuTrigger>
                  <DropdownMenuContent className="w-48" align="end">
                    <ImagePicker
                      onSelect={async (url) => {
                        await onSelectCover(url);
                        setIsCoverPopoverOpen(false);
                      }}
                      trigger={
                        <DropdownMenuItem onSelect={(e) => e.preventDefault()} className="cursor-pointer">
                          Change Cover
                        </DropdownMenuItem>
                      }
                    />
                    <DropdownMenuSeparator />
                    <DropdownMenuItem
                      className="cursor-pointer"
                      onSelect={(e) => {
                        e.preventDefault();
                        setIsRemoveCoverAlertOpen(true);
                      }}
                    >
                      Remove Cover
                    </DropdownMenuItem>
                  </DropdownMenuContent>
                </DropdownMenu>

                <AlertDialog open={isRemoveCoverAlertOpen} onOpenChange={setIsRemoveCoverAlertOpen}>
                  <AlertDialogContent>
                    <AlertDialogHeader>
                      <AlertDialogTitle>Remove Cover Image?</AlertDialogTitle>
                      <AlertDialogDescription>
                        This will remove the cover image from your note. This action cannot be undone.
                      </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                      <AlertDialogCancel>Cancel</AlertDialogCancel>
                      <AlertDialogAction
                        onClick={() => {
                          onRemoveCover();
                          setIsCoverPopoverOpen(false);
                        }}
                        className="bg-destructive text-destructive-foreground hover:bg-destructive/90 active:scale-95"
                      >
                        Remove
                      </AlertDialogAction>
                    </AlertDialogFooter>
                  </AlertDialogContent>
                </AlertDialog>
              </>
            ) : (
              <ImagePicker
                onSelect={onSelectCover}
                trigger={
                  <button className="w-8 h-6 rounded border border-border flex items-center justify-center text-muted-foreground overflow-hidden hover:bg-accent hover:text-foreground active:scale-95 transition-all outline-none focus-visible:ring-2 focus-visible:ring-ring">
                    <IconPlus strokeWidth={1.5} className="w-4 h-4" />
                  </button>
                }
              />
            )}
          </Flex>
        </Flex>

        {coverImage && (
          <Flex className="pr-2 py-1 items-center justify-between text-muted-foreground">
            <Text size="sm" className="font-medium">
              Cover Height
            </Text>
            <Flex gap="sm" className="bg-transparent rounded-lg">
              {(
                [
                  ['small', 'S'],
                  ['medium', 'M'],
                  ['large', 'L'],
                ] as const
              ).map(([sizeKey, label]) => (
                <Button
                  key={sizeKey}
                  variant={resolvedHeight === sizeKey ? 'default' : 'outline'}
                  size="xs"
                  className="w-8 h-6 active:scale-95 shadow-none hover:bg-muted"
                  onClick={() => onSelectHeight(sizeKey)}
                >
                  {label}
                </Button>
              ))}
            </Flex>
          </Flex>
        )}
      </Box>
    </Box>
  );
}

export function SidebarSeparatorAndFontSection({
  separatorStyle,
  fontStyle,
  isWidePage,
  onSelectSeparator,
  onSelectFont,
  onToggleWidePage,
}: {
  separatorStyle: 'line' | 'dots' | 'wave';
  fontStyle?: 'default' | 'serif' | 'mono';
  isWidePage: boolean;
  onSelectSeparator: (style: 'line' | 'dots' | 'wave') => void;
  onSelectFont: (style: 'default' | 'serif' | 'mono') => void;
  onToggleWidePage: () => void;
}) {
  const resolvedFont = fontStyle || 'default';

  return (
    <>
      <Box className="space-y-2 pt-3">
        <Text as="h3" className={SECTION_TITLE_CLS}>
          Separator Style
        </Text>
        <Surface className="bg-transparent p-0 flex flex-row space-x-2 border-none shadow-none" radius="lg" align="center">
          <Button
            variant={separatorStyle === 'line' ? 'default' : 'outline'}
            className="flex-1 flex items-center justify-center rounded-md font-medium text-sm space-x-2 h-8 hover:bg-accent hover:text-foreground active:scale-95 shadow-none"
            onClick={() => onSelectSeparator('line')}
          >
            <IconMinus strokeWidth={1.5} className="w-4 h-4" />
            <Text as="span">Line</Text>
          </Button>
          <Button
            variant={separatorStyle === 'dots' ? 'default' : 'outline'}
            className="flex-1 flex items-center justify-center rounded-md h-8 hover:bg-accent hover:text-foreground active:scale-95 shadow-none"
            onClick={() => onSelectSeparator('dots')}
          >
            <IconDots strokeWidth={1.5} className="w-5 h-5" />
          </Button>
          <Button
            variant={separatorStyle === 'wave' ? 'default' : 'outline'}
            className="flex-1 flex items-center justify-center rounded-md h-8 hover:bg-accent hover:text-foreground active:scale-95 shadow-none"
            onClick={() => onSelectSeparator('wave')}
          >
            <IconWaveSine strokeWidth={1.5} className="w-5 h-5" />
          </Button>
        </Surface>
      </Box>

      <Box className="space-y-2 pt-3">
        <Text as="h3" className={SECTION_TITLE_CLS}>
          Font
        </Text>
        <Flex className="space-x-2" align="center">
          <Button
            variant={resolvedFont === 'default' ? 'default' : 'outline'}
            className="flex-3 flex items-center justify-center rounded-lg font-medium text-sm space-x-2 h-8 hover:bg-accent hover:text-foreground active:scale-95 shadow-none"
            onClick={() => onSelectFont('default')}
          >
            <IconTypography strokeWidth={1.5} className="w-4 h-4" />
            <Text as="span">Default</Text>
          </Button>
          <Button
            variant={resolvedFont === 'serif' ? 'default' : 'outline'}
            className="flex-1 rounded-lg text-sm h-8 hover:bg-accent hover:text-foreground active:scale-95 shadow-none font-serif"
            onClick={() => onSelectFont('serif')}
          >
            Aa
          </Button>
          <Button
            variant={resolvedFont === 'mono' ? 'default' : 'outline'}
            className="flex-1 rounded-lg text-sm h-8 hover:bg-accent hover:text-foreground active:scale-95 shadow-none font-mono"
            onClick={() => onSelectFont('mono')}
          >
            Ss
          </Button>
        </Flex>
      </Box>

      <Box className="space-y-2 pt-3">
        <Text as="h3" className={SECTION_TITLE_CLS}>
          Advanced
        </Text>
        <Box>
          <Flex className="pr-2 py-1 rounded-lg hover:bg-accent cursor-pointer transition-colors active:scale-95 items-center justify-between text-muted-foreground hover:text-foreground">
            <Text size="sm" className="font-medium">
              Wide Page
            </Text>
            <Button
              variant="ghost"
              className={`w-10 h-6 rounded-full relative transition-colors cursor-pointer active:scale-95 ${
                isWidePage ? 'bg-foreground' : 'bg-muted'
              }`}
              onClick={onToggleWidePage}
            >
              <Box
                className={`absolute left-1 top-1 w-4 h-4 bg-background rounded-full shadow-sm transition-transform ${
                  isWidePage ? 'translate-x-4' : ''
                }`}
              />
            </Button>
          </Flex>
        </Box>
      </Box>
    </>
  );
}
