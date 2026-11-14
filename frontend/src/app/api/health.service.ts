import { Injectable, inject } from '@angular/core';
import { HttpClient } from '@angular/common/http';
import { Observable } from 'rxjs';

// Formato da resposta de GET /api/health, espelhado da struct Health no Rust
export interface Health {
  status: string;
  version: string;
}

// providedIn: 'root' registra o service no injetor global, sem precisar listá-lo em providers
@Injectable({ providedIn: 'root' })
export class HealthService {
  private http = inject(HttpClient);

  getHealth(): Observable<Health> {
    // Como o proxy está ativo, '/api/health' é repassado para o backend na porta 3000
    return this.http.get<Health>('/api/health');
  }
}