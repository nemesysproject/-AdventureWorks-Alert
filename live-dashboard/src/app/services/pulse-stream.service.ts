import { Injectable, computed, signal } from '@angular/core';
import { retry, timer } from 'rxjs';
import { webSocket, WebSocketSubject } from 'rxjs/webSocket';
import { EnrichedEvent } from '../models/enriched-event.model';

const MAX_BUFFER = 100;
const WS_URL = 'ws://localhost:3000/ws/events';

@Injectable({
  providedIn: 'root',
})
export class PulseStreamService {
  private socket$: WebSocketSubject<EnrichedEvent> | null = null;

  readonly connected = signal(false);
  readonly events = signal<EnrichedEvent[]>([]);

  readonly totalEvents = computed(() => this.events().length);
  readonly totalRevenue = computed(() =>
    this.events().reduce((acc, ev) => acc + ev.net_revenue, 0)
  );
  readonly anomalyCount = computed(() =>
    this.events().filter((ev) => ev.is_anomaly).length
  );
  readonly anomalies = computed(() =>
    this.events().filter((ev) => ev.is_anomaly).slice(0, 10)
  );

  connect(endpoint: string = WS_URL): void {
    if (this.socket$) {
      return;
    }

    this.socket$ = webSocket<EnrichedEvent>({
      url: endpoint,
      openObserver: {
        next: () => this.connected.set(true),
      },
      closeObserver: {
        next: () => this.connected.set(false),
      },
    });

    this.socket$
      .pipe(
        retry({
          delay: () => timer(3000),
        })
      )
      .subscribe({
        next: (event) => {
          this.events.update((current) => [event, ...current].slice(0, MAX_BUFFER));
        },
        error: () => this.connected.set(false),
      });
  }

  disconnect(): void {
    this.socket$?.complete();
    this.socket$ = null;
    this.connected.set(false);
  }
}
