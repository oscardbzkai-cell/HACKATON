import * as web3 from "@solana/web3.js";
import * as anchor from "@coral-xyz/anchor";
import type { TiendaCosmeticos } from "../target/types/tienda_cosmeticos";

// Configure the client to use the local cluster
anchor.setProvider(anchor.AnchorProvider.env());

const program = anchor.workspace.TiendaCosmeticos as anchor.Program<TiendaCosmeticos>;

const program = program;
const owner = program.provider.publicKey;

async function main() {
  console.log("🚀 Iniciando cliente...");

  const [tiendaPDA] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("tienda"), owner.toBuffer()],
    program.programId
  );

  const [usuarioPDA] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("usuario"), owner.toBuffer()],
    program.programId
  );

  try {
    // Intentamos inicializar primero (solo la primera vez)
    try {
        console.log("🛠️ Intentando inicializar cuentas...");
        await program.methods
          .inicializar()
          .accounts({
            tienda: tiendaPDA,
            usuario: usuarioPDA,
            comprador: owner,
            systemProgram: anchor.web3.SystemProgram.programId,
          })
          .rpc();
        console.log("✅ Cuentas creadas.");
    } catch (e) {
        console.log("ℹ️ Las cuentas ya existen, procediendo a la compra...");
    }

    const modeloProducto = "vynili link"; 
    console.log(`🛒 Comprando ${modeloProducto}...`);

    const tx = await program.methods
      .comprarCosmetico(modeloProducto)
      .accounts({
        tienda: tiendaPDA,
        usuario: usuarioPDA,
        comprador: owner,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

    console.log("✅ ¡Compra exitosa!");
    console.log("🔗 Firma:", tx);

    const datosUsuario = await program.account.usuario.fetch(usuarioPDA);
    console.log("-----------------------------------------");
    console.log("📈 Puntos acumulados:", datosUsuario.puntos.toString());
    console.log("-----------------------------------------");

  } catch (err) {
    console.error("❌ Error:", err);
  }
}

main();
