# cosmic-applets en COSMIC

Categoría: Núcleo del escritorio

## Rol en COSMIC
Workspace con los binarios de applets del panel (reloj, audio, batería, bluetooth, red, energía, tiling, workspaces, bandeja, teclado, etc.) y botones del panel.

## Relación con otros componentes
Se ejecutan dentro de cosmic-panel y usan libcosmic; muchos leen estado del sistema o hablan con settings-daemon/D-Bus.

## Build, check y pruebas
```bash
just build-release
just check
```

Puntos de entrada útiles: Cada applet tiene su crate en el workspace; revisa `Cargo.toml` y el `justfile` para los binarios.

Dificultad orientativa: ★★

## Contribución en este fork
- Fork: `Ciberguajiro/cosmic-applets` · Upstream: `pop-os/cosmic-applets`
- Crea una rama antes de editar (`git switch -c fix/...`): este submódulo suele estar en HEAD separado y el repo padre fija un commit concreto.
- Compila y valida este componente antes de actualizar el gitlink en el repo padre.
- Flujo completo: `cosmic-epoch/docs/CONTRIBUTING.md`
- Mapa del escritorio: `cosmic-epoch/docs/ARCHITECTURE.md`
