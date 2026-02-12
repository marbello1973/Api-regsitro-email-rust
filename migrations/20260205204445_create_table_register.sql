-- Add migration script here
CREATE TABLE IF NOT EXISTS register (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email VARCHAR(255) NOT NULL UNIQUE,
    password_hash VARCHAR(255) NOT NULL,
    password_version INTEGER NOT NULL DEFAULT 1,
    email_verified BOOLEAN NOT NULL DEFAULT false,
    created_at TIMESTAMPTZ DEFAULT now(),
    updated_at TIMESTAMPTZ DEFAULT now(),
    activo BOOLEAN DEFAULT true
);

-- Índices para mejorar el rendimiento (SEPARADOS de CREATE TABLE)
CREATE INDEX IF NOT EXISTS idx_register_email ON register(email);
CREATE INDEX IF NOT EXISTS idx_register_activo ON register(activo);
CREATE INDEX IF NOT EXISTS idx_register_created_at ON register(created_at DESC);

-- Trigger para actualizar automáticamente updated_at
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = now();
    RETURN NEW;
END;
$$ language 'plpgsql';

CREATE TRIGGER update_ordenes_updated_at
    BEFORE UPDATE ON register
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

-- Insertar un registro 
INSERT INTO register (email, password_hash, password_version, email_verified, activo)
SELECT
    'usuario@ejemplo.com',
    '$2b$12$EixZaYVK1fsbw1ZfbX3OXePaWxn96p36WQoeG6Lruj3vjPGga31lW',
    1,
    true,
    true
    WHERE NOT EXISTS (
        SELECT 1 FROM register WHERE email = 'usuario@ejemplo.com'
    );
