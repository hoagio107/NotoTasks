import { useShallow } from 'zustand/react/shallow';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { useCustomStyleModalStore } from '@/stores/useCustomStyleModalStore';

export function CustomStyleColorFormat() {
  const { form, updateForm } = useCustomStyleModalStore(
    useShallow((s) => ({
      form: s.form,
      updateForm: s.updateForm,
    })),
  );

  return (
    <Flex direction="col" gap="sm" className="w-full">
      <Flex className="w-full flex-wrap" align="center" gap="lg">
        {/* Text Color */}
        <Flex direction="col" gap="xs">
          <Label className="text-xs text-muted-foreground">Text Color</Label>
          <Flex align="center" gap="sm">
            <Box className="w-8 h-8 rounded-full border border-border overflow-hidden relative">
              <Input
                type="color"
                className="absolute -inset-3 w-12 h-12 cursor-pointer"
                value={form.color || '#000000'}
                onChange={(e) => updateForm({ color: e.target.value })}
              />
            </Box>
            <Input
              className="w-24 h-8 text-xs"
              value={form.color || ''}
              onChange={(e) => updateForm({ color: e.target.value })}
              placeholder="inherit"
            />
          </Flex>
        </Flex>

        {/* Background Color */}
        <Flex direction="col" gap="xs">
          <Label className="text-xs text-muted-foreground">Background</Label>
          <Flex align="center" gap="sm">
            <Box className="w-8 h-8 rounded-full border border-border overflow-hidden relative">
              <Input
                type="color"
                className="absolute -inset-3 w-12 h-12 cursor-pointer"
                value={form.background || '#ffffff'}
                onChange={(e) => updateForm({ background: e.target.value })}
              />
            </Box>
            <Input
              className="w-24 h-8 text-xs"
              value={form.background || ''}
              onChange={(e) => updateForm({ background: e.target.value })}
              placeholder="transparent"
            />
          </Flex>
        </Flex>

        {form.quote && (
          <>
            {/* Quote Background Color */}
            <Flex direction="col" gap="xs">
              <Label className="text-xs text-muted-foreground">Quote BG</Label>
              <Flex align="center" gap="sm">
                <Box className="w-8 h-8 rounded-full border border-border overflow-hidden relative">
                  <Input
                    type="color"
                    className="absolute -inset-3 w-12 h-12 cursor-pointer"
                    value={form.quoteBackgroundColor || '#f8f9fa'}
                    onChange={(e) => updateForm({ quoteBackgroundColor: e.target.value })}
                  />
                </Box>
                <Input
                  className="w-24 h-8 text-xs"
                  value={form.quoteBackgroundColor || ''}
                  onChange={(e) => updateForm({ quoteBackgroundColor: e.target.value })}
                  placeholder="inherit"
                />
              </Flex>
            </Flex>

            {/* Quote Icon Color */}
            <Flex direction="col" gap="xs">
              <Label className="text-xs text-muted-foreground">Quote Border</Label>
              <Flex align="center" gap="sm">
                <Box className="w-8 h-8 rounded-full border border-border overflow-hidden relative">
                  <Input
                    type="color"
                    className="absolute -inset-3 w-12 h-12 cursor-pointer"
                    value={form.quoteIconColor || '#e9ecef'}
                    onChange={(e) => updateForm({ quoteIconColor: e.target.value })}
                  />
                </Box>
                <Input
                  className="w-24 h-8 text-xs"
                  value={form.quoteIconColor || ''}
                  onChange={(e) => updateForm({ quoteIconColor: e.target.value })}
                  placeholder="inherit"
                />
              </Flex>
            </Flex>
          </>
        )}
      </Flex>
    </Flex>
  );
}
