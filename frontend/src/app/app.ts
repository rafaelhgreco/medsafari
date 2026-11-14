import { Component, inject } from '@angular/core';
import { toSignal } from '@angular/core/rxjs-interop';
import { catchError, of } from 'rxjs';
import { HealthService } from './api/health.service';

@Component({
  selector: 'app-root',
  template: `
    <h1>Status do backend</h1>

    @let h = health();

    @if (h === undefined) {
      <p>Carregando...</p>
    } @else if (h === null) {
      <p>Backend indisponível. Verifique se o <code>cargo dev</code> está rodando.</p>
    } @else {
      <p>Status: {{ h.status }}</p>
      <p>Versão: {{ h.version }}</p>
    }
  `,
})
export class App {
  private healthService = inject(HealthService);

  // Converte o Observable em Signal.
  // undefined = ainda carregando, null = erro, objeto = resposta recebida.
  readonly health = toSignal(
    this.healthService.getHealth().pipe(catchError(() => of(null))),
    { initialValue: undefined },
  );
}