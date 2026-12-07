import React, { useState } from 'react';
import {
  IconCalendar,
  IconCloud,
  IconCloudRain,
  IconCloudStorm,
  IconMapPin,
  IconMoodSmile,
  IconSnowflake,
  IconSun,
  IconTag,
} from '@tabler/icons-react';
import { format } from 'date-fns';
import type { DiaryLocation } from '@/api/db';
import { Button } from '../ui/button';
import { Calendar } from '../ui/calendar';
import { Input } from '../ui/input';
import { Label } from '../ui/label';
import { Popover, PopoverContent, PopoverTrigger } from '../ui/popover';
import { LocationPicker } from './LocationPicker';

const EMOTION_OPTIONS = [
  { emoji: '😀', label: 'Happy' },
  { emoji: '🤩', label: 'Excited' },
  { emoji: '😌', label: 'Calm' },
  { emoji: '😐', label: 'Neutral' },
  { emoji: '😢', label: 'Sad' },
  { emoji: '😡', label: 'Angry' },
  { emoji: '😴', label: 'Tired' },
  { emoji: '✨', label: 'Inspired' },
] as const;

const WEATHER_OPTIONS = [
  { value: 'Sunny', label: 'Sunny', icon: <IconSun size="24" className="text-amber-500" /> },
  { value: 'Cloudy', label: 'Cloudy', icon: <IconCloud size="24" /> },
  { value: 'Rainy', label: 'Rainy', icon: <IconCloudRain size="24" className="text-blue-500" /> },
  { value: 'Stormy', label: 'Stormy', icon: <IconCloudStorm size="24" className="text-purple-500" /> },
  { value: 'Snowy', label: 'Snowy', icon: <IconSnowflake size="24" className="text-cyan-400" /> },
];

export function DiaryMetadataToolbar({
  date,
  onDateChange,
  emotion,
  onEmotionChange,
  weather,
  onWeatherChange,
  location,
  onLocationChange,
  tagInput,
  onTagInputChange,
  onAddTag,
}: {
  date: Date;
  onDateChange: (next: Date) => void;
  emotion: string;
  onEmotionChange: (next: string) => void;
  weather: string;
  onWeatherChange: (next: string) => void;
  location: string | DiaryLocation | undefined;
  onLocationChange: (next: string | DiaryLocation | undefined) => void;
  tagInput: string;
  onTagInputChange: (next: string) => void;
  onAddTag: () => void;
}) {
  const [isDateOpen, setIsDateOpen] = useState(false);
  const [isEmotionOpen, setIsEmotionOpen] = useState(false);
  const [isWeatherOpen, setIsWeatherOpen] = useState(false);
  const [isLocationOpen, setIsLocationOpen] = useState(false);

  const selectedEmotionLabel = EMOTION_OPTIONS.find((e) => e.emoji === emotion)?.label;
  const selectedWeatherIcon = WEATHER_OPTIONS.find((w) => w.value === weather)?.icon;

  return (
    <div className="flex flex-wrap items-center gap-2 mt-2 shrink-0">
      <Popover open={isDateOpen} onOpenChange={setIsDateOpen}>
        <PopoverTrigger asChild>
          <Button
            variant="outline"
            size="sm"
            className="h-9 gap-2 text-muted-foreground hover:text-foreground active:scale-95"
            data-state={isDateOpen ? 'open' : 'closed'}
          >
            <IconCalendar size="16" />
            {date ? format(date, 'PPP') : 'Pick a date'}
          </Button>
        </PopoverTrigger>
        <PopoverContent className="w-auto p-0" align="start">
          <Calendar
            mode="single"
            selected={date}
            onSelect={(d) => {
              if (d) {
                onDateChange(d);
                setIsDateOpen(false);
              }
            }}
            initialFocus
          />
        </PopoverContent>
      </Popover>

      <Popover open={isEmotionOpen} onOpenChange={setIsEmotionOpen}>
        <PopoverTrigger asChild>
          <Button
            variant="outline"
            size="sm"
            className="active:scale-95 h-9 gap-2 text-muted-foreground hover:text-foreground"
          >
            {!emotion && <IconMoodSmile size="16" />}
            {emotion ? `${emotion} ${selectedEmotionLabel ?? ''}` : 'Emotion'}
          </Button>
        </PopoverTrigger>
        <PopoverContent className="w-auto p-3" align="start" side="top">
          <div className="grid grid-cols-4 gap-2">
            {EMOTION_OPTIONS.map((opt) => (
              <Button
                key={opt.emoji}
                type="button"
                variant={emotion === opt.emoji ? 'default' : 'outline'}
                onClick={() => {
                  onEmotionChange(emotion === opt.emoji ? '' : opt.emoji);
                  setIsEmotionOpen(false);
                }}
                className={`flex flex-col items-center justify-center p-2 w-14 h-14 rounded-xl ${
                  emotion === opt.emoji
                    ? 'bg-primary/10 text-primary hover:bg-primary/20'
                    : 'bg-background hover:bg-muted/50 text-muted-foreground'
                }`}
              >
                <span className="text-xl mb-1 leading-none">{opt.emoji}</span>
                <span className="text-[9px] font-medium leading-none">{opt.label}</span>
              </Button>
            ))}
          </div>
        </PopoverContent>
      </Popover>

      <Popover open={isWeatherOpen} onOpenChange={setIsWeatherOpen}>
        <PopoverTrigger asChild>
          <Button
            variant="outline"
            size="sm"
            className="active:scale-95 h-9 gap-2 text-muted-foreground hover:text-foreground"
          >
            {!weather && <IconSun size="16" />}
            {weather && selectedWeatherIcon && (
              <span className="[&>svg]:size-4 [&>svg]:text-current">{selectedWeatherIcon}</span>
            )}
            {weather || 'Weather'}
          </Button>
        </PopoverTrigger>
        <PopoverContent className="w-auto p-3" align="start" side="top">
          <div className="flex gap-2">
            {WEATHER_OPTIONS.map((opt) => (
              <Button
                key={opt.value}
                type="button"
                variant={weather === opt.value ? 'default' : 'outline'}
                onClick={() => {
                  onWeatherChange(weather === opt.value ? '' : opt.value);
                  setIsWeatherOpen(false);
                }}
                className={`flex flex-col items-center justify-center p-2 w-14 h-14 rounded-xl ${
                  weather === opt.value
                    ? 'bg-primary/10 text-primary hover:bg-primary/20'
                    : 'bg-background hover:bg-muted/50 text-muted-foreground'
                }`}
              >
                <span className="mb-1 leading-none">{opt.icon}</span>
                <span className="text-[9px] font-medium leading-none">{opt.label}</span>
              </Button>
            ))}
          </div>
        </PopoverContent>
      </Popover>

      <Popover open={isLocationOpen} onOpenChange={setIsLocationOpen}>
        <PopoverTrigger asChild>
          <Button
            variant="outline"
            size="sm"
            className="active:scale-95 h-9 gap-2 text-muted-foreground hover:text-foreground overflow-hidden"
          >
            <IconMapPin size="16" className="shrink-0" />
            {typeof location === 'object' ? (
              <span className="truncate max-w-32">{location.address.split(',')[0]}</span>
            ) : location ? (
              <span className="truncate max-w-32">{location}</span>
            ) : (
              'Location'
            )}
          </Button>
        </PopoverTrigger>
        <PopoverContent className="w-auto p-3" align="start" side="top">
          <LocationPicker
            location={location}
            onChange={onLocationChange}
            onClose={() => setIsLocationOpen(false)}
          />
        </PopoverContent>
      </Popover>

      <Popover>
        <PopoverTrigger asChild>
          <Button
            variant="outline"
            size="sm"
            className="active:scale-95 h-9 gap-2 text-muted-foreground hover:text-foreground"
          >
            <IconTag size="16" />
            Tags
          </Button>
        </PopoverTrigger>
        <PopoverContent className="w-64 p-3" align="start" side="top">
          <div className="space-y-2">
            <Label className="text-xs font-semibold">Add Tags</Label>
            <div className="flex gap-2">
              <Input
                value={tagInput}
                onChange={(e) => onTagInputChange(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === 'Enter') {
                    e.preventDefault();
                    onAddTag();
                  }
                }}
                placeholder="e.g. #vacation"
                className="rounded-lg h-9 border-border"
              />
              <Button type="button" onClick={onAddTag} size="sm" className="h-9 px-3">
                Add
              </Button>
            </div>
          </div>
        </PopoverContent>
      </Popover>
    </div>
  );
}
