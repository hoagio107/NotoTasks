import { IconList, IconCode, IconArrowsVertical, IconRepeat, IconMessageCircle } from '@tabler/icons-react';
import { useShallow } from 'zustand/react/shallow';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Button } from '@/components/ui/button';
import { AppTooltip } from '@/components/ui/AppTooltip';
import { Select, SelectContent, SelectItem, SelectTrigger } from '@/components/ui/select';
import { useCustomStyleModalStore } from '@/stores/useCustomStyleModalStore';

const LINE_HEIGHTS = ['normal', '1', '1.15', '1.5', '2', '2.5', '3'];
const MARGINS = ['0', '2', '4', '8', '12', '16', '24', '32'];
const SELECT_TRIGGER_CLS =
  'w-16 h-8 px-2 border-transparent hover:bg-muted data-open:bg-accent data-popup-open:bg-accent data-open:text-accent-foreground data-popup-open:text-accent-foreground active:scale-95 data-[state=open]:bg-accent data-[state=open]:text-accent-foreground';

export function CustomStyleParagraphFormat() {
  const { form, updateForm, toggleCodeBlock, toggleQuoteBlock, toggleTaskList } = useCustomStyleModalStore(
    useShallow((s) => ({
      form: s.form,
      updateForm: s.updateForm,
      toggleCodeBlock: s.toggleCodeBlock,
      toggleQuoteBlock: s.toggleQuoteBlock,
      toggleTaskList: s.toggleTaskList,
    })),
  );

  return (
    <Flex direction="col" gap="sm" className="w-full">
      <Flex className="w-full flex-wrap" align="center" gap="sm">
        {/* Alignments */}
        <Flex align="center" gap="xs">
          <AppTooltip content="Align Left">
            <Button
              variant="ghost"
              size="icon"
              className={`h-8 w-8 ${form.textAlign === 'left' ? 'bg-muted' : ''}`}
              onClick={() => updateForm({ textAlign: 'left' })}
            >
              <IconList strokeWidth={1.5} className="h-4 w-4" />
            </Button>
          </AppTooltip>
          <AppTooltip content="Align Center">
            <Button
              variant="ghost"
              size="icon"
              className={`h-8 w-8 ${form.textAlign === 'center' ? 'bg-muted' : ''}`}
              onClick={() => updateForm({ textAlign: 'center' })}
            >
              <IconList strokeWidth={1.5} className="h-4 w-4" />
            </Button>
          </AppTooltip>
          <AppTooltip content="Align Right">
            <Button
              variant="ghost"
              size="icon"
              className={`h-8 w-8 ${form.textAlign === 'right' ? 'bg-muted' : ''}`}
              onClick={() => updateForm({ textAlign: 'right' })}
            >
              <IconList strokeWidth={1.5} className="h-4 w-4" />
            </Button>
          </AppTooltip>
          <AppTooltip content="Align Justify">
            <Button
              variant="ghost"
              size="icon"
              className={`h-8 w-8 ${form.textAlign === 'justify' ? 'bg-muted' : ''}`}
              onClick={() => updateForm({ textAlign: 'justify' })}
            >
              <IconList strokeWidth={1.5} className="h-4 w-4" />
            </Button>
          </AppTooltip>
        </Flex>

        <Box className="w-px h-6 bg-muted mx-2" />

        {/* Indent */}
        <Flex align="center" gap="xs">
          <AppTooltip content="Decrease IconList">
            <Button
              variant="ghost"
              size="icon"
              className="h-8 w-8"
              onClick={() => updateForm({ indent: Math.max(0, (form.indent || 0) - 1) })}
            >
              <IconList strokeWidth={1.5} className="h-4 w-4" />
            </Button>
          </AppTooltip>
          <AppTooltip content="Increase IconList">
            <Button
              variant="ghost"
              size="icon"
              className="h-8 w-8"
              onClick={() => updateForm({ indent: (form.indent || 0) + 1 })}
            >
              <IconList strokeWidth={1.5} className="h-4 w-4" />
            </Button>
          </AppTooltip>
        </Flex>

        <Box className="w-px h-6 bg-muted mx-2" />

        {/* Code & Quote */}
        <Flex align="center" gap="xs">
          <AppTooltip content="IconCode">
            <Button
              variant="ghost"
              size="icon"
              className={`h-8 w-8 ${form.code ? 'bg-muted' : ''}`}
              onClick={toggleCodeBlock}
            >
              <IconCode strokeWidth={1.5} className="h-4 w-4" />
            </Button>
          </AppTooltip>
          <AppTooltip content="ChatCircle">
            <Button
              variant="ghost"
              size="icon"
              className={`h-8 w-8 ${form.quote ? 'bg-muted' : ''}`}
              onClick={toggleQuoteBlock}
            >
              <IconMessageCircle className="h-4 w-4" />
            </Button>
          </AppTooltip>
        </Flex>
      </Flex>

      <Flex className="w-full flex-wrap" align="center" gap="sm">
        {/* Lists */}
        <Flex align="center" gap="xs">
          <Select
            value={form.bulletListStyle || ''}
            onValueChange={(val) =>
              updateForm({ bulletListStyle: val, code: false, quote: false, orderedListStyle: '', taskList: false })
            }
          >
            <AppTooltip content="Bullet IconList">
              <SelectTrigger className={SELECT_TRIGGER_CLS}>
                <IconList strokeWidth={1.5} className="h-4 w-4" />
              </SelectTrigger>
            </AppTooltip>
            <SelectContent>
              <SelectItem value="default">None</SelectItem>
              <SelectItem value="disc">Disc</SelectItem>
              <SelectItem value="circle">Circle</SelectItem>
              <SelectItem value="square">Square</SelectItem>
            </SelectContent>
          </Select>

          <Select
            value={form.orderedListStyle || ''}
            onValueChange={(val) =>
              updateForm({ orderedListStyle: val, code: false, quote: false, bulletListStyle: '', taskList: false })
            }
          >
            <AppTooltip content="Ordered IconList">
              <SelectTrigger className={SELECT_TRIGGER_CLS}>
                <IconList strokeWidth={1.5} className="h-4 w-4" />
              </SelectTrigger>
            </AppTooltip>
            <SelectContent>
              <SelectItem value="default">None</SelectItem>
              <SelectItem value="decimal">1, 2, 3</SelectItem>
              <SelectItem value="lower-alpha">a, b, c</SelectItem>
              <SelectItem value="upper-alpha">A, B, C</SelectItem>
              <SelectItem value="lower-roman">i, ii, iii</SelectItem>
              <SelectItem value="upper-roman">I, II, III</SelectItem>
            </SelectContent>
          </Select>

          <AppTooltip content="Task IconList">
            <Button
              variant="ghost"
              size="icon"
              className={`h-8 w-8 ${form.taskList ? 'bg-muted' : ''}`}
              onClick={toggleTaskList}
            >
              <IconList strokeWidth={1.5} className="h-4 w-4" />
            </Button>
          </AppTooltip>
        </Flex>

        <Box className="w-px h-6 bg-muted mx-2" />

        {/* Spacing */}
        <Flex align="center" gap="xs">
          <Select value={form.lineHeight || ''} onValueChange={(val) => updateForm({ lineHeight: val })}>
            <AppTooltip content="Line Spacing">
              <SelectTrigger className={SELECT_TRIGGER_CLS}>
                <IconArrowsVertical strokeWidth={1.5} className="h-4 w-4" />
              </SelectTrigger>
            </AppTooltip>
            <SelectContent>
              <SelectItem value="default">Default</SelectItem>
              {LINE_HEIGHTS.map((h) => (
                <SelectItem key={h} value={h}>
                  {h}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>

          <Select value={form.marginTop || ''} onValueChange={(val) => updateForm({ marginTop: val })}>
            <AppTooltip content="Margin Top">
              <SelectTrigger className={SELECT_TRIGGER_CLS}>
                <IconRepeat strokeWidth={1.5} className="h-4 w-4" />
              </SelectTrigger>
            </AppTooltip>
            <SelectContent>
              <SelectItem value="default">Default</SelectItem>
              {MARGINS.map((m) => (
                <SelectItem key={m} value={`${m}px`}>
                  {m}px
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </Flex>
      </Flex>
    </Flex>
  );
}
