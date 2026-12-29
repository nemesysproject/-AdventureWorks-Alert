import { CommonModule, CurrencyPipe, DatePipe } from '@angular/common';
import { Component, OnDestroy, OnInit, inject } from '@angular/core';
import { PulseStreamService } from './services/pulse-stream.service';

@Component({
  selector: 'app-root',
  standalone: true,
  imports: [CommonModule, CurrencyPipe, DatePipe],
  templateUrl: './app.component.html',
  styleUrl: './app.component.css',
})
export class AppComponent implements OnInit, OnDestroy {
  readonly stream = inject(PulseStreamService);

  ngOnInit(): void {
    this.stream.connect();
  }

  ngOnDestroy(): void {
    this.stream.disconnect();
  }
}
