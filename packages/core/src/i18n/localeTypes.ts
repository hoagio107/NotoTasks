export type AppLocale = 'vi' | 'en';

export const DEFAULT_APP_LOCALE: AppLocale = 'vi';

export function normalizeAppLocale(value: unknown): AppLocale {
  if (value === 'en' || value === 'en-US' || value === 'English') {
    return 'en';
  }
  return 'vi';
}

export function resolveIntlLocale(locale: AppLocale): 'vi-VN' | 'en-US' {
  return locale === 'en' ? 'en-US' : 'vi-VN';
}

export interface SharedDomainLabels {
  lunarLeapSuffix: string;
  priorities: {
    urgent: string;
    high: string;
    medium: string;
    low: string;
    none: string;
  };
  repeatUnits: {
    Day: string;
    Week: string;
    Month: string;
    Year: string;
  };
  timeBlocks: {
    morning: string;
    afternoon: string;
    evening: string;
    anytime: string;
  };
}

export const SHARED_DOMAIN_LABELS: Record<AppLocale, SharedDomainLabels> = {
  vi: {
    lunarLeapSuffix: 'N',
    priorities: {
      urgent: 'Khẩn cấp',
      high: 'Cao',
      medium: 'Trung bình',
      low: 'Thấp',
      none: 'Không ưu tiên',
    },
    repeatUnits: {
      Day: 'Ngày',
      Week: 'Tuần',
      Month: 'Tháng',
      Year: 'Năm',
    },
    timeBlocks: {
      morning: 'Buổi sáng',
      afternoon: 'Buổi chiều',
      evening: 'Buổi tối',
      anytime: 'Cả ngày',
    },
  },
  en: {
    lunarLeapSuffix: 'L',
    priorities: {
      urgent: 'Urgent',
      high: 'High',
      medium: 'Medium',
      low: 'Low',
      none: 'No Priority',
    },
    repeatUnits: {
      Day: 'Day',
      Week: 'Week',
      Month: 'Month',
      Year: 'Year',
    },
    timeBlocks: {
      morning: 'Morning',
      afternoon: 'Afternoon',
      evening: 'Evening',
      anytime: 'All Day',
    },
  },
};

