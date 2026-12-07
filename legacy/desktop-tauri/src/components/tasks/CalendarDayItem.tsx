import { formatLunarDayBadge } from '@notoplus/tasks';
import { cn } from '@/lib/utils';
import { Button } from '@/components/ui/button';
import { Text } from '@/components/ui/Text';
import { useDesktopLocaleStore } from '@/i18n';

export interface CalendarDayItemProps {
  day: {
    date: Date;
    dayName: string;
    dateNum: number;
  };
  selected?: boolean;
  isToday?: boolean;
  showLunar?: boolean;
  onSelect?: () => void;
}

export function CalendarDayItem({
  day,
  selected = false,
  isToday = false,
  showLunar = false,
  onSelect,
}: CalendarDayItemProps) {
  const locale = useDesktopLocaleStore((s) => s.locale);

  const lunarLabel = showLunar
    ? (() => {
        try {
          return formatLunarDayBadge(day.date, { locale });
        } catch (err) {
          console.warn('[CalendarDayItem] Lunar badge failed:', err);
          return '';
        }
      })()
    : '';

  return (
    <Button
      variant="ghost"
      onClick={onSelect}
      className={cn(
        'flex flex-col items-center justify-center h-auto py-3 w-full rounded-2xl transition-all border outline-none relative',
        selected
          ? 'bg-primary border-primary text-primary-foreground hover:bg-primary/90 hover:text-primary-foreground dark:hover:bg-primary/90 dark:hover:text-primary-foreground'
          : isToday
            ? 'bg-accent border-transparent text-accent-foreground hover:bg-accent/80 hover:text-accent-foreground dark:bg-blue-500/15 dark:border-blue-400/60 dark:text-blue-300 dark:hover:bg-blue-500/25 dark:hover:text-blue-200'
            : 'bg-background border-border hover:bg-muted dark:hover:bg-white/10 text-foreground',
      )}
    >
      <Text className="text-display-xs transition-colors" weight={selected || isToday ? 'bold' : 'medium'}>
        <Text as="span">{day.dateNum}</Text>
      </Text>
      {showLunar && (
        <Text
          size="xs"
          className={cn(
            'mt-0.5 transition-colors',
            selected
              ? 'text-primary-foreground/80'
              : isToday
                ? 'text-accent-foreground/80 dark:text-blue-300/85'
                : 'text-muted-foreground',
          )}
        >
          {lunarLabel}
        </Text>
      )}
    </Button>
  );
}
