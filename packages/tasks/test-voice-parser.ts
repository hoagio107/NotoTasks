import { enrichImportedGoogleTask, parseNaturalTaskCommand, toLocalDateKey } from './src';

let passed = 0;
let failed = 0;

function assert(condition: boolean, label: string, detail?: string): void {
  if (condition) {
    console.log(`  ✓ ${label}`);
    passed += 1;
  } else {
    console.error(`  ✗ FAIL: ${label}${detail ? ` (${detail})` : ''}`);
    failed += 1;
  }
}

const FIXED_NOW = new Date(2026, 10, 14, 14, 30, 0, 0).getTime(); // Sat Nov 14, 2026 14:30

console.log('────────────────────────────────────────────────────────────');
console.log('  @notoplus/tasks — LOCAL VIETNAMESE VOICE PARSER TESTS');
console.log('────────────────────────────────────────────────────────────\n');

{
  const res = parseNaturalTaskCommand(
    'Hey Noto, nhắc tôi ngày 20 tháng 11 tặng hoa cho cô giáo',
    FIXED_NOW,
  );
  assert(res.title === 'Tặng hoa cho cô giáo', 'Extracts clean title for 20/11 reminder', res.title);
  assert(
    res.scheduledDate !== undefined && toLocalDateKey(res.scheduledDate) === '2026-11-20',
    'Schedules date to 2026-11-20',
  );
  assert(res.hasTime === false, 'Keeps hasTime=false for date-only speech');
  assert(res.isAlarm === false, 'Normal "nhắc tôi" without alarm phrase keeps isAlarm=false');
  assert(
    res.reminders.length === 1 && res.reminders[0].offsetMinutes === 540,
    'Auto-attaches 09:00 AM (+540m) reminder when "nhắc tôi" is spoken',
  );
}

{
  const res = parseNaturalTaskCommand(
    'Nhắc tôi ngày mai đi tặng hoa cô giáo và bật báo thức',
    FIXED_NOW,
  );
  assert(res.title === 'Đi tặng hoa cô giáo', 'Strips trailing "và bật báo thức" cleanly', res.title);
  assert(
    res.scheduledDate !== undefined && toLocalDateKey(res.scheduledDate) === '2026-11-15',
    'Schedules "ngày mai" to 2026-11-15',
  );
  assert(res.isAlarm === true, 'Detects alarm-clock intent from "và bật báo thức"');
  assert(
    res.reminders.length === 1 &&
      res.reminders[0].offsetMinutes === 540 &&
      res.reminders[0].isAlarm === true,
    'Attaches 09:00 alarm-clock reminder (isAlarm=true)',
  );
}

{
  const res = parseNaturalTaskCommand(
    'Nhắc tôi ngày mai lúc 7 giờ 30 đi tặng hoa cô giáo và đặt chuông báo thức',
    FIXED_NOW,
  );
  assert(
    res.title === 'Đi tặng hoa cô giáo',
    'Strips time + "và đặt chuông báo thức" cleanly',
    res.title,
  );
  assert(
    res.hasTime &&
      res.scheduledDate !== undefined &&
      new Date(res.scheduledDate).getHours() === 7 &&
      new Date(res.scheduledDate).getMinutes() === 30,
    'Sets exact clock 07:30 on tomorrow',
  );
  assert(
    res.isAlarm && res.reminders[0]?.isAlarm === true && res.reminders[0]?.offsetMinutes === 0,
    'Sets exact-time alarm clock reminder',
  );
}

{
  const res = parseNaturalTaskCommand('Báo thức 6 giờ sáng tập thể dục', FIXED_NOW);
  assert(res.title === 'Tập thể dục', 'Strips leading "Báo thức 6 giờ sáng"', res.title);
  assert(res.isAlarm && res.reminders[0]?.isAlarm === true, 'Marks leading "Báo thức" as isAlarm=true');
}

{
  const res = parseNaturalTaskCommand(
    'Mở NotoTasks và nhắc tôi ngày mai lúc 8 giờ 30 tối họp nhóm #work khẩn cấp nhắc trước 15 phút',
    FIXED_NOW,
  );
  assert(res.title === 'Họp nhóm', 'Strips prefix, schedule, tag, priority & offset cleanly', res.title);
  assert(
    res.scheduledDate !== undefined && toLocalDateKey(res.scheduledDate) === '2026-11-15',
    'Resolves "ngày mai" to 2026-11-15',
  );
  assert(res.hasTime === true, 'Detects explicit clock time 20:30');
  assert(
    res.scheduledDate !== undefined &&
      new Date(res.scheduledDate).getHours() === 20 &&
      new Date(res.scheduledDate).getMinutes() === 30,
    'Normalizes 8 giờ 30 tối -> 20:30',
  );
  assert(res.priority === 'urgent', 'Detects urgent priority from "khẩn cấp"');
  assert(res.tags.includes('work'), 'Extracts #work tag');
  assert(
    res.reminders.length === 1 && res.reminders[0].offsetMinutes === -15,
    'Extracts "-15 phút" reminder offset',
  );
}

{
  const res = parseNaturalTaskCommand('nhắc tôi sau 45 phút tắt bếp', FIXED_NOW);
  assert(res.title === 'Tắt bếp', 'Extracts "Tắt bếp" from relative duration', res.title);
  assert(
    res.hasTime && res.scheduledDate === FIXED_NOW + 45 * 60_000,
    'Computes exact +45m timestamp',
  );
  assert(res.reminders.length === 1 && res.reminders[0].offsetMinutes === 0, 'Attaches exact-time alarm');
}

{
  const res = parseNaturalTaskCommand('Mỗi ngày lúc 7 giờ sáng tập thể dục', FIXED_NOW);
  assert(res.title === 'Tập thể dục', 'Cleans repeating daily task title', res.title);
  assert(res.repeatConfig?.repeatUnit === 'Day', 'Sets daily RepeatConfig');
  assert(
    res.scheduledDate !== undefined && new Date(res.scheduledDate).getHours() === 7,
    'Preserves 07:00 on first recurring occurrence',
  );
}

{
  const res = parseNaturalTaskCommand('rằm tháng 8 âm lịch phá cỗ trông trăng', FIXED_NOW);
  assert(res.title === 'Phá cỗ trông trăng', 'Cleans lunar date phrase', res.title);
  assert(res.scheduledDate !== undefined && res.scheduledDate > FIXED_NOW, 'Resolves future lunar Solar date');
}

{
  const res = parseNaturalTaskCommand('mỗi ngày tập thể dục', FIXED_NOW);
  assert(res.title === 'Tập thể dục', 'Extracts title for time-less repeating task', res.title);
  assert(res.repeatConfig?.repeatUnit === 'Day', 'Sets daily RepeatConfig without clock time');
  assert(
    res.scheduledDate !== undefined && toLocalDateKey(res.scheduledDate) === '2026-11-14',
    'Falls back to first occurrence date on current day',
  );
}

// Hey Google -> Google Tasks import enrichment tests
{
  const dueNov15 = new Date(2026, 10, 15, 0, 0, 0, 0).getTime();
  const enriched = enrichImportedGoogleTask(
    {
      id: 'gt:list:1',
      title: 'Đi tặng hoa cô giáo lúc 8 giờ sáng và bật báo thức',
      completed: false,
      createdAt: FIXED_NOW,
      updatedAt: FIXED_NOW,
      scheduledDate: dueNov15,
      hasTime: false,
    },
    { nowMs: FIXED_NOW, defaultSnoozeMinutes: 10 },
  );
  assert(enriched.wasEnriched === true, 'Google Tasks import detects clock + alarm');
  assert(enriched.task.title === 'Đi tặng hoa cô giáo', 'Google Tasks cleans title', enriched.task.title);
  assert(
    enriched.task.hasTime === true &&
      enriched.task.scheduledDate !== undefined &&
      toLocalDateKey(enriched.task.scheduledDate) === '2026-11-15' &&
      new Date(enriched.task.scheduledDate).getHours() === 8,
    'Google Tasks combines remote due date with spoken 08:00 clock time',
  );
  assert(
    enriched.task.reminders?.[0]?.isAlarm === true &&
      enriched.task.reminders?.[0]?.snoozeMinutes === 10,
    'Google Tasks attaches isAlarm=true with default snoozeMinutes',
  );
}

{
  const dueNov15 = new Date(2026, 10, 15, 0, 0, 0, 0).getTime();
  const enriched = enrichImportedGoogleTask(
    {
      id: 'gt:list:2',
      title: 'Đi tặng hoa cô giáo và bật báo thức',
      completed: false,
      createdAt: FIXED_NOW,
      updatedAt: FIXED_NOW,
      scheduledDate: dueNov15,
      hasTime: false,
    },
    { nowMs: FIXED_NOW },
  );
  assert(enriched.wasEnriched && enriched.task.title === 'Đi tặng hoa cô giáo', 'Google Tasks date-only alarm cleans title');
  assert(
    enriched.task.reminders?.[0]?.isAlarm === true &&
      enriched.task.reminders?.[0]?.offsetMinutes === 540,
    'Google Tasks date-only alarm schedules 09:00 alarm on due date',
  );
}

{
  const dueNov15 = new Date(2026, 10, 15, 0, 0, 0, 0).getTime();
  const plain = enrichImportedGoogleTask(
    {
      id: 'gt:list:3',
      title: 'Mua sữa tươi',
      completed: false,
      createdAt: FIXED_NOW,
      updatedAt: FIXED_NOW,
      scheduledDate: dueNov15,
      hasTime: false,
    },
    { nowMs: FIXED_NOW },
  );
  assert(plain.wasEnriched === false && plain.task.title === 'Mua sữa tươi', 'Plain Google Task stays untouched');
}

// Project routing ("Vào dự án ...") tests
{
  const known = [
    { id: 'proj_company', name: 'Công ty' },
    { id: 'proj_personal', name: 'Cá nhân' },
  ];
  const existingRes = parseNaturalTaskCommand(
    'Nhắc tôi ngày mai nộp báo cáo vào dự án công ty và bật báo thức',
    FIXED_NOW,
    { knownProjects: known },
  );
  assert(existingRes.title === 'Nộp báo cáo', 'Strips "vào dự án công ty" + alarm from title', existingRes.title);
  assert(
    existingRes.projectId === 'proj_company' &&
      existingRes.projectName === 'Công ty' &&
      existingRes.isNewProject === false,
    'Matches existing project case-insensitively',
  );
  assert(existingRes.isAlarm === true, 'Keeps alarm-clock flag alongside project extraction');

  const newProjRes = parseNaturalTaskCommand(
    'Đặt vé máy bay ngày mai vào dự án Du lịch Đà Lạt',
    FIXED_NOW,
    { knownProjects: known },
  );
  assert(newProjRes.title === 'Đặt vé máy bay', 'Strips new project phrase cleanly', newProjRes.title);
  assert(
    newProjRes.projectId === undefined &&
      newProjRes.projectName === 'Du lịch Đà Lạt' &&
      newProjRes.isNewProject === true,
    'Flags unknown project for auto-creation',
  );

  const midSentenceRes = parseNaturalTaskCommand(
    'Thêm vào dự án Công ty họp nhóm ngày mai lúc 8 giờ sáng',
    FIXED_NOW,
    { knownProjects: known },
  );
  assert(midSentenceRes.title === 'Họp nhóm', 'Extracts title when existing project is mid-sentence', midSentenceRes.title);
  assert(midSentenceRes.projectId === 'proj_company', 'Matches mid-sentence existing project');

  const noFalsePositive = parseNaturalTaskCommand('Viết báo cáo dự án mới ngày mai', FIXED_NOW, {
    knownProjects: known,
  });
  assert(
    noFalsePositive.title === 'Viết báo cáo dự án mới' && noFalsePositive.projectName === undefined,
    'Does not false-match bare "dự án" inside task title',
    noFalsePositive.title,
  );

  const gtProj = enrichImportedGoogleTask(
    {
      id: 'gt:list:4',
      title: 'Gửi hợp đồng vào dự án Khách hàng VIP bật báo thức',
      completed: false,
      createdAt: FIXED_NOW,
      updatedAt: FIXED_NOW,
      scheduledDate: new Date(2026, 10, 15, 0, 0, 0, 0).getTime(),
      hasTime: false,
    },
    { nowMs: FIXED_NOW, knownProjects: known },
  );
  assert(gtProj.wasEnriched && gtProj.task.title === 'Gửi hợp đồng', 'Google Tasks strips project + alarm');
  assert(gtProj.newProjectName === 'Khách hàng VIP', 'Google Tasks reports new project to auto-create');
}

console.log(`\nResults: ${passed} passed, ${failed} failed\n`);
if (failed > 0) process.exit(1);
