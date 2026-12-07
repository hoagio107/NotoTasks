import { Box } from '@/components/ui';
import React, { useState, useEffect, useRef, useMemo, useCallback } from 'react';
import { Surface } from '@/components/ui/surface/Surface';
import { Flex } from '@/components/ui/Flex';
import { Text } from '@/components/ui/Text';
import { ActionArea } from '@/components/ui/ActionArea';
import { cn } from '@/lib/utils';

interface TaskTimePickerInlineProps {
  value?: number;
  hasTime?: boolean;
  selectedDate: Date | null;
  onChange?: (timestamp: number, hasTime: boolean) => void;
  className?: string;
}

const HAND_LENGTH = 70;
const LABEL_RADIUS = 70;
const CENTER_TRANSLATE = 'translate(-50%, -50%)';
const DIGITAL_CELL_BASE_CLASS =
  'w-16 h-16 flex items-center justify-center text-center rounded-xl text-4xl font-bold transition-all duration-200';
const DIGITAL_ACTIVE_CLASS = 'bg-primary/20 text-primary';
const DIGITAL_INACTIVE_CLASS = 'bg-muted text-foreground hover:bg-accent';
const AMPM_BTN_BASE_CLASS =
  'flex-1 flex items-center justify-center text-xs font-semibold transition-colors';
const AMPM_INACTIVE_CLASS = 'bg-transparent text-muted-foreground hover:bg-muted';

const formatPad = (num: number) => String(num).padStart(2, '0');

function resolveHour24FromAngle(angle: number, isPM: boolean): number {
  const rawHour12 = Math.round(angle / 30) || 12;
  if (isPM) {
    return rawHour12 === 12 ? 12 : rawHour12 + 12;
  }
  return rawHour12 === 12 ? 0 : rawHour12;
}

function resolveMinuteFromAngle(angle: number): number {
  const rounded = Math.round(angle / 6);
  return rounded === 60 ? 0 : rounded;
}

function buildClockLabels(clockMode: 'hour' | 'minute') {
  if (clockMode === 'hour') {
    return Array.from({ length: 12 }, (_, idx) => {
      const val = idx + 1;
      return { value: val, display: val.toString(), angle: val * 30 };
    });
  }
  return Array.from({ length: 12 }, (_, idx) => {
    const val = idx * 5;
    return { value: val, display: formatPad(val), angle: val * 6 };
  });
}

export function TaskTimePickerInline({
  value,
  hasTime,
  selectedDate,
  onChange,
  className,
}: TaskTimePickerInlineProps) {
  const [clockMode, setClockMode] = useState<'hour' | 'minute'>('hour');
  const [hour, setHour] = useState(0);
  const [minute, setMinute] = useState(0);
  const [isDragging, setIsDragging] = useState(false);
  const clockRef = useRef<HTMLDivElement>(null);

  const onChangeRef = useRef(onChange);
  onChangeRef.current = onChange;
  const selectedDateRef = useRef(selectedDate);
  selectedDateRef.current = selectedDate;

  useEffect(() => {
    if (value && hasTime) {
      const d = new Date(value);
      setHour(d.getHours());
      setMinute(d.getMinutes());
      return;
    }
    const defaultHour = new Date().getHours();
    setHour(defaultHour);
    setMinute(0);
    const baseDate = selectedDateRef.current ?? (value ? new Date(value) : new Date());
    const d = new Date(baseDate);
    d.setHours(defaultHour, 0, 0, 0);
    onChangeRef.current?.(d.getTime(), true);
  }, [value, hasTime]);

  const emitChanges = useCallback(
    (newHour: number, newMinute: number) => {
      const baseDate = selectedDate ?? (value ? new Date(value) : new Date());
      const d = new Date(baseDate);
      d.setHours(newHour, newMinute, 0, 0);
      onChange?.(d.getTime(), true);
    },
    [selectedDate, value, onChange],
  );

  const isPM = hour >= 12;
  const hour12 = hour % 12 === 0 ? 12 : hour % 12;

  const handlePMToggle = (shouldSetPM: boolean) => {
    let newHour = hour;
    if (shouldSetPM && hour < 12) newHour += 12;
    else if (!shouldSetPM && hour >= 12) newHour -= 12;
    setHour(newHour);
    emitChanges(newHour, minute);
  };

  const currentLabels = useMemo(() => buildClockLabels(clockMode), [clockMode]);

  const isTickActive = (tick: number) =>
    clockMode === 'hour' ? (hour12 * 5) % 60 === tick : minute === tick;

  const isActiveValue = (val: number) => (clockMode === 'hour' ? hour12 === val : minute === val);
  const handAngle = clockMode === 'hour' ? hour12 * 30 : minute * 6;

  const updateTimeFromEvent = useCallback(
    (clientX: number, clientY: number) => {
      if (!clockRef.current) return;
      const rect = clockRef.current.getBoundingClientRect();
      const dx = clientX - (rect.left + rect.width / 2);
      const dy = clientY - (rect.top + rect.height / 2);
      const rawAngle = (Math.atan2(dx, -dy) * 180) / Math.PI;
      const angle = rawAngle < 0 ? rawAngle + 360 : rawAngle;

      if (clockMode === 'hour') {
        const nextHour = resolveHour24FromAngle(angle, isPM);
        setHour(nextHour);
        emitChanges(nextHour, minute);
      } else {
        const nextMinute = resolveMinuteFromAngle(angle);
        setMinute(nextMinute);
        emitChanges(hour, nextMinute);
      }
    },
    [clockMode, isPM, hour, minute, emitChanges],
  );

  const handlePointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
    (e.target as HTMLElement).setPointerCapture(e.pointerId);
    setIsDragging(true);
    updateTimeFromEvent(e.clientX, e.clientY);
  };

  const handlePointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    if (isDragging) updateTimeFromEvent(e.clientX, e.clientY);
  };

  const handlePointerUp = (e: React.PointerEvent<HTMLDivElement>) => {
    (e.target as HTMLElement).releasePointerCapture(e.pointerId);
    if (isDragging && clockMode === 'hour') {
      setClockMode('minute');
    }
    setIsDragging(false);
  };

  return (
    <Surface className={cn('p-1 h-full', className)} variant="transparent" direction="col">
      <Flex className="mb-6 mt-2" align="center" justify="center">
        <Flex align="center" gap="xs">
          <ActionArea
            className={cn(
              DIGITAL_CELL_BASE_CLASS,
              clockMode === 'hour' ? DIGITAL_ACTIVE_CLASS : DIGITAL_INACTIVE_CLASS,
            )}
            onClick={() => setClockMode('hour')}
          >
            {formatPad(hour12)}
          </ActionArea>
          <Text className="text-4xl text-muted-foreground" weight="bold" style={{ paddingBottom: 4 }}>
            :
          </Text>
          <ActionArea
            className={cn(
              DIGITAL_CELL_BASE_CLASS,
              clockMode === 'minute' ? DIGITAL_ACTIVE_CLASS : DIGITAL_INACTIVE_CLASS,
            )}
            onClick={() => setClockMode('minute')}
          >
            {formatPad(minute)}
          </ActionArea>
        </Flex>

        <Flex direction="col" className="ml-4 border border-border rounded-xl overflow-hidden h-16 w-12">
          <ActionArea
            className={cn(AMPM_BTN_BASE_CLASS, !isPM ? DIGITAL_ACTIVE_CLASS : AMPM_INACTIVE_CLASS)}
            onClick={() => handlePMToggle(false)}
          >
            AM
          </ActionArea>
          <Box className="h-px w-full bg-border" />
          <ActionArea
            className={cn(AMPM_BTN_BASE_CLASS, isPM ? DIGITAL_ACTIVE_CLASS : AMPM_INACTIVE_CLASS)}
            onClick={() => handlePMToggle(true)}
          >
            PM
          </ActionArea>
        </Flex>
      </Flex>

      <Box
        ref={clockRef}
        className="relative w-56 h-56 mx-auto mb-2 rounded-full bg-muted select-none touch-none hover:bg-accent active:scale-95"
        onPointerDown={handlePointerDown}
        onPointerMove={handlePointerMove}
        onPointerUp={handlePointerUp}
        onPointerCancel={handlePointerUp}
      >
        <Box className="absolute top-1/2 left-1/2 w-2 h-2 rounded-full bg-primary z-10 -translate-x-1/2 -translate-y-1/2 pointer-events-none" />

        <Box
          className={cn(
            'absolute top-1/2 left-1/2 bg-primary origin-bottom pointer-events-none transition-all duration-200',
            isDragging && 'transition-none',
          )}
          style={{
            width: '2px',
            height: `${HAND_LENGTH}px`,
            transform: `translate(-50%, -100%) rotate(${handAngle}deg)`,
          }}
        />

        <Flex
          className={cn(
            'absolute w-8 h-8 rounded-full bg-primary pointer-events-none transition-all duration-200',
            isDragging && 'transition-none',
          )}
          align="center"
          justify="center"
          style={{
            left: `calc(50% + ${HAND_LENGTH * Math.sin((handAngle * Math.PI) / 180)}px)`,
            top: `calc(50% - ${HAND_LENGTH * Math.cos((handAngle * Math.PI) / 180)}px)`,
            transform: CENTER_TRANSLATE,
          }}
        >
          {clockMode === 'minute' && minute % 5 !== 0 && (
            <Box className="w-1.5 h-1.5 rounded-full bg-primary-foreground" />
          )}
        </Flex>

        {Array.from({ length: 60 }).map((_, i) => {
          const tick = i + 1;
          const val = tick === 60 ? 0 : tick;
          const isActive = isTickActive(val);
          return (
            <Box
              key={`tick-${tick}`}
              className={cn(
                'absolute rounded-full pointer-events-none transition-colors duration-200',
                isActive
                  ? 'bg-primary w-1.5 h-1.5'
                  : tick % 5 === 0
                    ? 'w-1.5 h-1.5 bg-muted-foreground opacity-60'
                    : 'w-1 h-1 bg-muted-foreground opacity-30',
              )}
              style={{
                left: `calc(50% + ${95 * Math.sin((tick * 6 * Math.PI) / 180)}px)`,
                top: `calc(50% - ${95 * Math.cos((tick * 6 * Math.PI) / 180)}px)`,
                transform: CENTER_TRANSLATE,
              }}
            />
          );
        })}

        {currentLabels.map((label) => (
          <Box
            key={label.value}
            className={cn(
              'absolute flex items-center justify-center pointer-events-none transition-all duration-200 w-8 h-8 font-medium text-sm rounded-full',
              isActiveValue(label.value) ? 'text-primary-foreground font-bold' : 'text-foreground',
            )}
            style={{
              left: `calc(50% + ${LABEL_RADIUS * Math.sin((label.angle * Math.PI) / 180)}px)`,
              top: `calc(50% - ${LABEL_RADIUS * Math.cos((label.angle * Math.PI) / 180)}px)`,
              transform: CENTER_TRANSLATE,
            }}
          >
            <Text as="span">{label.display}</Text>
          </Box>
        ))}
      </Box>
    </Surface>
  );
}
