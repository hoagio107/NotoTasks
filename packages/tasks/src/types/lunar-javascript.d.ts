declare module 'lunar-javascript' {
  export class Solar {
    getYear(): number;
    getMonth(): number;
    getDay(): number;
  }

  export class Lunar {
    static fromDate(date: Date): Lunar;
    static fromYmd(year: number, month: number, day: number): Lunar;
    getYear(): number;
    getMonth(): number;
    getDay(): number;
    getWeek(): number;
    getSolar(): Solar;
  }

  export class LunarMonth {
    static fromYm(year: number, month: number): LunarMonth | null;
    getMonth(): number;
    getDayCount(): number;
  }

  export class LunarYear {
    static fromYear(year: number): LunarYear;
    getLeapMonth(): number;
    getMonthsInYear(): LunarMonth[];
  }

  const lunarModule: {
    Lunar: typeof Lunar;
    LunarMonth: typeof LunarMonth;
    LunarYear: typeof LunarYear;
    Solar: typeof Solar;
  };
  export default lunarModule;
}
