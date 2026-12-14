// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
import { invoke } from '@tauri-apps/api/core';

import type { TrayLabels } from '$lib/types';

export function updateTrayLabels(labels: TrayLabels) {
  return invoke<void>('update_tray_labels', { labels });
}
