# 🚀 User Registration API

Una API REST completa para registro y autenticación de usuarios construida en Rust con Axum, PostgreSQL, JWT y seguridad con Argon2.

## 📋 Tabla de Contenidos

- [🏗️ Stack Tecnológico](#️-stack-tecnológico)
- [⚙️ Prerrequisitos y Setup](#️-prerrequisitos-y-setup)
- [🔧 Build y Cross-Compilation](#-build-y-cross-compilation)
- [🗄️ Configuración de Base de Datos](#️-configuración-de-base-de-datos)
- [🔐 JWT Authentication Flow](#-jwt-authentication-flow)
- [📡 API Endpoints](#-api-endpoints)
- [📋 Modelos de Datos](#-modelos-de-datos)
- [🛡️ Validaciones y Manejo de Errores](#️-validaciones-y-manejo-de-errores)
- [🧪 Testing](#-testing)
- [🚀 Deployment](#-deployment)

---

## 🏗️ Stack Tecnológico

- **Rust 2024** - Lenguaje de programación principal
- **Axum 0.8.8** - Framework web asíncrono
- **SQLx 0.8.6** - Database toolkit con PostgreSQL
- **JWT 10.3.0** - Autenticación basada en tokens
- **Argon2 0.5.3** - Hashing seguro de contraseñas
- **Tokio 1.49.0** - Runtime asíncrono
- **UUID 1.19.0** - Identificadores únicos universales
- **Serde 1.0.228** - Serialización/deserialización JSON

---

## ⚙️ Prerrequisitos y Setup

### Instalación de Dependencias

```bash
# Instalar Rust (si no está instalado)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Instalar PostgreSQL
sudo apt install postgresql postgresql-contrib  # Ubuntu/Debian
brew install postgresql                         # macOS
# Para Windows: descargar desde postgresql.org

# Instalar cargo-make para usar Makefile.toml
cargo install cargo-make

# (Opcional) Instalar targets adicionales para cross-compilation
rustup target add x86_64-unknown-linux-gnu
rustup target add x86_64-pc-windows-gnu
```

### Variables de Entorno

Crea un archivo `.env` en la raíz del proyecto:

```bash
DATABASE_URL=postgresql://username:password@localhost/database_name
JWT_SECRET=your_super_secret_jwt_key_here
```

---

## 🔧 Build y Cross-Compilation

### 1. Instalación de cargo-make

```bash
cargo install cargo-make
```

### 2. Estructura del Makefile.toml

El proyecto utiliza `cargo-make` para automatizar el build multiplataforma:

```toml
[tasks.build-all]
dependencies = ["build-linux", "build-windows"]

[tasks.build-linux]
command = "cargo"
args = ["build", "--release", "--target", "x86_64-unknown-linux-gnu"]

[tasks.build-windows]
command = "cargo"
args = ["build", "--release", "--target", "x86_64-pc-windows-gnu"]
```

### 3. Comandos de Build

#### Build para todas las plataformas (Recomendado)

```bash
cargo make build-all
```

#### Build individual por plataforma

```bash
# Build para Linux x86_64
cargo make build-linux

# Build para Windows x86_64
cargo make build-windows
```

#### Build usando el script bash (Alternativa)

```bash
./build-all.sh
```

### 4. Ubicación de Binarios Generados

Después de ejecutar `cargo make build-all`, los binarios se encontrarán en:

```
target/
├── x86_64-unknown-linux-gnu/
│   └── release/
│       └── register          # Binario ejecutable para Linux
└── x86_64-pc-windows-gnu/
    └── release/
        └── register.exe      # Binario ejecutable para Windows
```

### 5. Flujo de Build Completo

1. **Compilación Release**: Se compila con optimizaciones para producción
2. **Cross-Compilation**: Se generan binarios para múltiples arquitecturas
3. **Verificación**: Se verifica que las dependencias estén correctamente linkadas
4. **Resultados**: Binarios optimizados listos para despliegue

### 6. Comandos de Desarrollo

```bash
# Desarrollo con hot-reload
cargo run

# Build local para development
cargo build

# Build local para release (solo plataforma actual)
cargo build --release

# Limpiar build artifacts
cargo clean

# Ejecutar tests
cargo test

# Formatear código
cargo fmt

# Linting
cargo clippy

# Chequear sintáxis sin compilar
cargo check
```

---

## 🗄️ Configuración de Base de Datos

### Configuración de PostgreSQL

1. Crear base de datos:

```sql
CREATE DATABASE register_db;
CREATE USER register_user WITH PASSWORD 'your_password';
GRANT ALL PRIVILEGES ON DATABASE register_db TO register_user;
```

2. Ejecutar migraciones (si existen):

```bash
sqlx migrate run --database-url "postgresql://register_user:your_password@localhost/register_db"
```

### Testing de Conexión

La aplicación incluye validación de conexión a base de datos al iniciar. Si la conexión falla, la aplicación se detendrá con un mensaje de error.

---

## 🔐 JWT Authentication Flow

### 1. Proceso de Login

```mermaid
sequenceDiagram
    Client->>API: POST /login (email, password)
    API->>DB: Verificar usuario existe
    API->>API: Validar contraseña con Argon2
    API->>API: Generar JWT token
    API->>Client: Response con token y datos del usuario
```

### 2. Middleware de Autenticación

Las rutas protegidas requieren el header `Authorization`:

```http
Authorization: Bearer <jwt_token>
```

### 3. Estructura del Token JWT

```json
{
  "sub": "user_uuid",
  "email": "user@example.com",
  "exp": 1234567890,
  "iat": 1234567890
}
```

---

## 📡 API Endpoints

### 🌐 Base URL

```
http://localhost:3000
```

---

### 🔓 Rutas Públicas (Sin Autenticación)

#### `POST /register-email`

**Propósito:** Registro de nuevos usuarios en el sistema.

**Request Body:**

```json
{
  "email": "user@example.com",
  "password_hash": "SecurePass123!",
  "password_confirm": "SecurePass123!"
}
```

**Response (201 Created):**

```json
{
  "id": "f8ce60eb-d239-4fc2-9c4d-fdddcfc00480",
  "email": "user@example.com",
  "password_hash": "$argon2id$v=19$m=1024,t=1,p=1$...$...",
  "password_version": 1,
  "email_verified": false,
  "created_at": "2024-02-12T10:30:00Z",
  "updated_at": "2024-02-12T10:30:00Z",
  "activo": true
}
```

**Validaciones:**

- `email`: formato válido, lowercase, sin espacios
- `password_hash`: 8-100 caracteres, must contain uppercase, lowercase, numbers, and special characters
- `password_confirm`: debe coincidir exactamente con `password_hash`

---

#### `POST /login`

**Propósito:** Autenticación de usuarios existentes.

**Request Body:**

```json
{
  "email": "user@example.com",
  "password_hash": "SecurePass123!"
}
```

**Response (200 OK):**

```json
{
  "token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "user_id": "f8ce60eb-d239-4fc2-9c4d-fdddcfc00480",
  "email": "user@example.com"
}
```

**Error Responses:**

- `401 Unauthorized`: Credenciales inválidas
- `404 Not Found`: Usuario no encontrado

---

### 🔒 Rutas Protegidas (JWT Requerido)

Todas las siguientes rutas requieren el header:

```http
Authorization: Bearer <jwt_token>
```

---

#### `GET /`

**Propósito:** Obtener todos los usuarios registrados.

**Response (200 OK):**

```json
[
  {
    "id": "f8ce60eb-d239-4fc2-9c4d-fdddcfc00480",
    "email": "user1@example.com",
    "password_hash": "$argon2id$v=19$...",
    "password_version": 1,
    "email_verified": true,
    "created_at": "2024-02-12T10:30:00Z",
    "updated_at": "2024-02-12T10:30:00Z",
    "activo": true
  },
  {
    "id": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
    "email": "user2@example.com",
    "password_hash": "$argon2id$v=19$...",
    "password_version": 2,
    "email_verified": false,
    "created_at": "2024-02-11T15:45:00Z",
    "updated_at": "2024-02-12T09:20:00Z",
    "activo": true
  }
]
```

---

#### `GET /find-by-email`

**Propósito:** Buscar usuario por dirección de email.

**Query Parameters:**

- `email` (string): Email del usuario a buscar

**Example Request:**

```http
GET /find-by-email?email=user@example.com
Authorization: Bearer <jwt_token>
```

**Response (200 OK):**

```json
{
  "id": "f8ce60eb-d239-4fc2-9c4d-fdddcfc00480",
  "email": "user@example.com",
  "password_hash": "$argon2id$v=19$...",
  "password_version": 1,
  "email_verified": true,
  "created_at": "2024-02-12T10:30:00Z",
  "updated_at": "2024-02-12T10:30:00Z",
  "activo": true
}
```

---

#### `GET /find-by-id/{id}`

**Propósito:** Buscar usuario por UUID.

**Path Parameters:**

- `id` (UUID): ID del usuario

**Example Request:**

```http
GET /find-by-id/f8ce60eb-d239-4fc2-9c4d-fdddcfc00480
Authorization: Bearer <jwt_token>
```

**Response (200 OK):**

```json
{
  "id": "f8ce60eb-d239-4fc2-9c4d-fdddcfc00480",
  "email": "user@example.com",
  "password_hash": "$argon2id$v=19$...",
  "password_version": 1,
  "email_verified": true,
  "created_at": "2024-02-12T10:30:00Z",
  "updated_at": "2024-02-12T10:30:00Z",
  "activo": true
}
```

---

#### `PATCH /email/{id}/status`

**Propósito:** Actualizar el estado (activo/inactivo) de un usuario.

**Path Parameters:**

- `id` (UUID): ID del usuario

**Request Body:**

```json
{
  "activo": false
}
```

**Example Request:**

```http
PATCH /email/f8ce60eb-d239-4fc2-9c4d-fdddcfc00480/status
Authorization: Bearer <jwt_token>
Content-Type: application/json

{
  "activo": false
}
```

**Response (200 OK):**

```json
{
  "id": "f8ce60eb-d239-4fc2-9c4d-fdddcfc00480",
  "email": "user@example.com",
  "password_hash": "$argon2id$v=19$...",
  "password_version": 1,
  "email_verified": true,
  "created_at": "2024-02-12T10:30:00Z",
  "updated_at": "2024-02-12T15:45:00Z",
  "activo": false
}
```

---

#### `PUT /update-password/{id}`

**Propósito:** Actualizar la contraseña de un usuario.

**Path Parameters:**

- `id` (UUID): ID del usuario

**Request Body:**

```json
{
  "password": "NewSecurePass123!"
}
```

**Example Request:**

```http
PUT /update-password/f8ce60eb-d239-4fc2-9c4d-fdddcfc00480
Authorization: Bearer <jwt_token>
Content-Type: application/json

{
  "password": "NewSecurePass123!"
}
```

**Response (200 OK):**

```json
{
  "id": "f8ce60eb-d239-4fc2-9c4d-fdddcfc00480",
  "email": "user@example.com",
  "password_hash": "$argon2id$v=19$...", // Nuevo hash
  "password_version": 2, // Incrementado
  "email_verified": true,
  "created_at": "2024-02-12T10:30:00Z",
  "updated_at": "2024-02-12T16:00:00Z",
  "activo": true
}
```

---

## 📋 Modelos de Datos

### Register (Entidad completa del usuario)

```rust
pub struct Register {
    pub id: Uuid,                           // Identificador único
    pub email: String,                      // Email del usuario
    pub password_hash: String,              // Hash Argon2 de la contraseña
    pub password_version: i32,               // Versión de contraseña para tracking
    pub email_verified: bool,                // Estado de verificación de email
    pub created_at: Option<DateTime<Utc>>,   // Fecha de creación
    pub updated_at: Option<DateTime<Utc>>,   // Fecha de actualización
    pub activo: Option<bool>,                // Estado del usuario (activo/inactivo)
}
```

### RegisterUser (Payload de registro)

```rust
pub struct RegisterUser {
    pub email: String,           // Email del usuario
    pub password_hash: String,   // Contraseña en texto plano (se hashea)
    pub password_confirm: String, // Confirmación de contraseña
}
```

### LoginRequest (Payload de login)

```rust
pub struct LoginRequest {
    pub email: String,        // Email del usuario
    pub password_hash: String, // Contraseña en texto plano
}
```

### LoginResponse (Respuesta de login)

```rust
pub struct LoginResponse {
    pub token: String,      // JWT token
    pub user_id: String,    // UUID del usuario como string
    pub email: String,      // Email del usuario
}
```

### UpdateStatusRequest (Payload de actualización de estado)

```rust
pub struct UpdateStatusRequest {
    pub activo: bool,  // Nuevo estado del usuario
}
```

---

## 🛡️ Validaciones y Manejo de Errores

### Validación de Email

La API implementa validaciones estrictas para emails:

```rust
pub fn validate_email(email: &str) -> Result<(), RegisterError> {
    // Reglas de validación:
    // 1. No puede contener espacios
    // 2. No puede contener caracteres whitespace
    // 3. No puede estar vacío
    // 4. Debe estar en lowercase
    // 5. Debe tener formato de email válido (@ y .)
}
```

**Errores comunes:**

- `"Email cannot contain spaces"`
- `"Email cannot contain whitespace characters"`
- `"Email is required"`
- `"Email must be in lowercase"`

### Validación de Password

Requisitos estrictos para contraseñas:

```rust
pub fn validate_password(password: &str) -> Result<(), RegisterError> {
    // Reglas de validación:
    // 1. Mínimo 8 caracteres
    // 2. Máximo 100 caracteres
    // 3. Al menos una letra mayúscula (A-Z)
    // 4. Al menos una letra minúscula (a-z)
    // 5. Al menos un número (0-9)
    // 6. Al menos un carácter especial: !@#$%^&*()-_=+[]{}|;:,.<>?
}
```

**Errores comunes:**

- `"Password must be at least 8 characters long"`
- `"Password cannot exceed 100 characters"`
- `"Password must include uppercase, lowercase, numbers, and special characters"`

### Manejo de Errores HTTP

La API responde con códigos HTTP apropiados:

- `200 OK` - Operación exitosa
- `201 Created` - Recurso creado exitosamente
- `400 Bad Request` - Error de validación
- `401 Unauthorized` - Token inválido o expirado
- `404 Not Found` - Recurso no encontrado
- `500 Internal Server Error` - Error del servidor

### Códigos de Error Personalizados

```rust
#[derive(Debug, thiserror::Error)]
pub enum RegisterError {
    #[error("Invalid email: {0}")]
    InvalidEmail(String),

    #[error("Invalid password: {0}")]
    InvalidPassword(String),

    #[error("Database error: {0}")]
    DatabaseError(#[from] sqlx::Error),

    #[error("JWT error: {0}")]
    JwtError(String),

    #[error("User not found")]
    UserNotFound,
}
```

---

## 🧪 Testing

### Tests Unitarios

El proyecto incluye tests unitarios en varios módulos:

```bash
# Ejecutar todos los tests
cargo test

# Ejecutar tests específicos del módulo de handlers
cargo test handler

# Ejecutar tests con output detallado
cargo test -- --nocapture

# Ejecutar tests específicos de validación
cargo test validate_email
cargo test validate_password
```

### Tests de Integración

Para pruebas de endpoints, se recomienda usar herramientas como:

```bash
# Usando el archivo register.http incluido
# (Compatible con VS Code REST Client, Postman, etc.)

# Ejemplo de prueba con curl:
curl -X POST http://localhost:3000/register-email \
  -H "Content-Type: application/json" \
  -d '{
    "email": "test@example.com",
    "password_hash": "TestPass123!",
    "password_confirm": "TestPass123!"
  }'
```

### Ejemplos de Tests Implementados

```rust
// Test de estructura RegisterUser
#[test]
fn test_register_user_struct() {
    let register = RegisterUser {
        email: "test@example.com".to_string(),
        password_hash: "TuPassword123!".to_string(),
        password_confirm: "ConfirmTuPassword123".to_string(),
    };

    assert_eq!(register.email, "test@example.com");
    assert!(register.email.contains("@"));
    assert!(register.email.contains("."));
}

// Test de hashing Argon2
#[test]
fn test_argon_hash_generation() {
    let password = "TestPassword123!";
    let hash = test_generate_argon_hash(password);

    assert!(hash.starts_with("$argon2"));
    assert!(hash.contains("$"));
}
```

---

## 🚀 Deployment

### Variables de Entorno de Producción

```bash
# .env.production
DATABASE_URL=postgresql://prod_user:secure_password@prod-db-host:5432/prod_db
JWT_SECRET=super_secure_production_jwt_key_at_least_32_chars
SERVER_PORT=3000
SERVER_HOST=0.0.0.0
```

### Configuración del Servidor

La aplicación se configura automáticamente desde las variables de entorno:

```rust
// Configuración del servidor
let config = ServerConfig::from_env();

// Inicia en el puerto y host especificados
let listener = tokio::net::TcpListener::bind(&config.address()).await.unwrap();
```

### Proceso de Deploy

1. **Build Multiplataforma:**

```bash
cargo make build-all
```

2. **Transferir Binarios:**

```bash
scp target/x86_64-unknown-linux-gnu/release/register user@server:/opt/api/
scp target/x86_64-pc-windows-gnu/release/register.exe user@windows-server:/opt/api/
```

3. **Configurar Servicios:**

```bash
# systemd service example
sudo nano /etc/systemd/system/register-api.service
```

```ini
[Unit]
Description=User Registration API
After=network.target

[Service]
Type=simple
User=apiuser
WorkingDirectory=/opt/api
EnvironmentFile=/opt/api/.env
ExecStart=/opt/api/register
Restart=always

[Install]
WantedBy=multi-user.target
```

4. **Iniciar Servicio:**

```bash
sudo systemctl daemon-reload
sudo systemctl enable register-api
sudo systemctl start register-api
sudo systemctl status register-api
```

### Monitoreo y Logs

La aplicación utiliza `tracing` para logging estructurado:

```rust
// Configuración de logging
tracing_subscriber::fmt()
    .with_max_level(tracing::Level::INFO)
    .init();
```

Para producción, configurar logging a archivo:

```bash
# Ejecutar con logging a archivo
RUST_LOG=info ./register 2>&1 | tee /var/log/register-api.log
```

### Health Check

La API incluye un endpoint de health check implícito en la raíz:

```bash
curl http://localhost:3000/ -H "Authorization: Bearer <valid_token>"
```

---

## 📞 Soporte y Contribuciones

### Issues y Bugs

Para reportar problemas o solicitar características:

1. Verificar que no exista un issue similar
2. Proporcionar logs detallados
3. Incluir pasos para reproducir el problema
4. Especificar versión del software y plataforma

### Contribuciones

1. Fork del repositorio
2. Crear branch para la feature/fix
3. Implementar cambios con tests
4. Asegurar que todos los tests pasen
5. Ejecutar `cargo fmt` y `cargo clippy`
6. Crear Pull Request con descripción detallada

### Licencia

Este proyecto está bajo licencia MIT. Ver archivo LICENSE para más detalles.

---

## 📄 Versionado

El proyecto sigue el estándar [Semantic Versioning](https://semver.org/):

- **MAJOR**: Cambios incompatibles hacia atrás
- **MINOR**: Nuevas funcionalidades compatibles
- **PATCH**: Bug fixes y mejoras menores

---

**✨ Gracias por usar nuestra API de Registro de Usuarios!**

Para cualquier consulta adicional, no dudes en revisar la documentación del código fuente o contactar al equipo de desarrollo.
