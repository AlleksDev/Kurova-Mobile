# Arquitectura de Kurova-Mobile

Las vistas consumen ViewModels. Los ViewModels invocan casos de uso mediante contratos de dominio. Los repositorios se implementan en data y se inyectan desde di. Sólo core/di y core/navigation pueden componer distintas funcionalidades. La regla permite dependencias entre dominios únicamente cuando se declaran expresamente.

## Ramas de trabajo

- feature/profile
- feature/onboarding
- feature/catalog
- feature/workout
- feature/history
- feature/activity
- feature/home
- feature/timers
- feature/gyms
- feature/routines
- feature/measurements
- feature/progress
- feature/account
- feature/sync
- feature/privacy
- feature/places

## Revisión

Cada cambio se integra en develop con pruebas de la regla o contrato afectado. Comprobar los límites entre paquetes con PowerShell 7 desde la raíz.

~~~powershell
pwsh -File scripts/check-architecture.ps1
~~~

El archivo scripts/dependencies.json enumera las dependencias locales permitidas. Declarar una dependencia en Cargo sólo cuando se utilice. Revisar manualmente el uso de módulos estándar con efectos externos y la separación de responsabilidades dentro de cada paquete.
