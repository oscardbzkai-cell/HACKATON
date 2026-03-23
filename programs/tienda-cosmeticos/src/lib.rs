use anchor_lang::prelude::*;

// NOTA: Playground generará tu propio ID al hacer 'Build'. 
// Si ya tienes uno, puedes dejarlo.
declare_id!("FypWJs89Awhc9E66wA7L5nwiEMWD8aZjBoUyAGuMg81b"); 

#[program]
pub mod tienda_cosmeticos {
    use super::*;

    // Función para crear la tienda y el usuario por primera vez
    pub fn inicializar(ctx: Context<Inicializar>) -> Result<()> {
        let tienda = &mut ctx.accounts.tienda;
        let usuario = &mut ctx.accounts.usuario;
        usuario.puntos = 0;
        msg!("Tienda y Usuario inicializados correctamente");
        Ok(())
    }

    pub fn comprar_cosmetico(ctx: Context<ComprarCosmetico>, modelo_producto: String) -> Result<()> {
        let usuario = &mut ctx.accounts.usuario;
        usuario.puntos += 10;
        msg!("Compra exitosa de: {}", modelo_producto);
        msg!("Puntos totales: {}", usuario.puntos);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Inicializar<'info> {
    #[account(init, payer = comprador, space = 8 + 32, seeds = [b"tienda", comprador.key().as_ref()], bump)]
    pub tienda: Account<'info, Tienda>,
    #[account(init, payer = comprador, space = 8 + 8, seeds = [b"usuario", comprador.key().as_ref()], bump)]
    pub usuario: Account<'info, Usuario>,
    #[account(mut)]
    pub comprador: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ComprarCosmetico<'info> {
    #[account(mut, seeds = [b"tienda", comprador.key().as_ref()], bump)]
    pub tienda: Account<'info, Tienda>,
    #[account(mut, seeds = [b"usuario", comprador.key().as_ref()], bump)]
    pub usuario: Account<'info, Usuario>,
    #[account(mut)]
    pub comprador: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
pub struct Tienda {
    pub nombre: String,
}

#[account]
pub struct Usuario {
    pub puntos: u64,
}