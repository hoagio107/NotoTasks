import { convertFileSrc } from '@tauri-apps/api/core';

const AUDIO_CLOSE_DELAY_MS = 900;

function getAudioContextConstructor(): typeof AudioContext | null {
  if (typeof window === 'undefined') return null;
  return (
    window.AudioContext ||
    (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext ||
    null
  );
}

function playSynthesizedTone(soundType: string): boolean {
  const AudioCtx = getAudioContextConstructor();
  if (!AudioCtx) return false;

  try {
    const ctx = new AudioCtx();
    const now = ctx.currentTime;

    if (soundType === 'pop') {
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = 'sine';
      osc.frequency.setValueAtTime(320, now);
      osc.frequency.exponentialRampToValueAtTime(680, now + 0.08);
      gain.gain.setValueAtTime(0.001, now);
      gain.gain.linearRampToValueAtTime(0.35, now + 0.015);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.18);
      osc.connect(gain);
      gain.connect(ctx.destination);
      osc.start(now);
      osc.stop(now + 0.2);
    } else if (soundType === 'subtle') {
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = 'sine';
      osc.frequency.setValueAtTime(523.25, now);
      gain.gain.setValueAtTime(0.001, now);
      gain.gain.linearRampToValueAtTime(0.18, now + 0.03);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.35);
      osc.connect(gain);
      gain.connect(ctx.destination);
      osc.start(now);
      osc.stop(now + 0.36);
    } else {
      // Default 'chime': warm two-note bell (D5 -> A5)
      const notes = [
        { freq: 587.33, startOffset: 0, duration: 0.32, peak: 0.28 },
        { freq: 880, startOffset: 0.11, duration: 0.48, peak: 0.32 },
      ];
      for (const note of notes) {
        const osc = ctx.createOscillator();
        const gain = ctx.createGain();
        osc.type = 'triangle';
        osc.frequency.setValueAtTime(note.freq, now + note.startOffset);
        gain.gain.setValueAtTime(0.001, now + note.startOffset);
        gain.gain.linearRampToValueAtTime(note.peak, now + note.startOffset + 0.02);
        gain.gain.exponentialRampToValueAtTime(
          0.001,
          now + note.startOffset + note.duration,
        );
        osc.connect(gain);
        gain.connect(ctx.destination);
        osc.start(now + note.startOffset);
        osc.stop(now + note.startOffset + note.duration + 0.02);
      }
    }

    window.setTimeout(() => {
      void ctx.close().catch((err) => console.warn('AudioContext close warning', err));
    }, AUDIO_CLOSE_DELAY_MS);

    return true;
  } catch (err) {
    console.warn('Failed to synthesize notification tone', err);
    return false;
  }
}

export async function playNotificationAudio(
  soundType: string,
  ringtonePath?: string,
): Promise<boolean> {
  if (ringtonePath && ringtonePath.trim().length > 0) {
    try {
      const audioUrl = convertFileSrc(ringtonePath);
      const audio = new Audio(audioUrl);
      await audio.play();
      return true;
    } catch (err) {
      console.warn('Custom ringtone playback failed, falling back to chime', err);
    }
  }
  return playSynthesizedTone(soundType);
}

