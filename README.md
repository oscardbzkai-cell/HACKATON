# 🛒 Tienda de Cosméticos - Solana Program

Este es un proyecto de Smart Contract desarrollado con **Anchor Framework** para la red de Solana. Permite a los usuarios realizar compras de productos cosméticos y acumular puntos de fidelidad directamente en la blockchain.

## 🚀 Características del Proyecto
* **Inicialización de Cuentas:** Configura el espacio en la blockchain para la tienda y el perfil único del usuario.
* **Sistema de Recompensas:** Los usuarios acumulan puntos automáticamente con cada compra realizada.
* **Seguridad Avanzada:** Implementación de PDAs (Program Derived Addresses) para la gestión segura de datos.

## 🛠️ Tecnologías y Herramientas
* **Rust**: Lenguaje de programación para la lógica del Smart Contract.
* **Anchor Framework**: El estándar para el desarrollo seguro en Solana.
* **TypeScript**: Para el desarrollo del cliente y la interacción con el programa.
* **Solana Playground**: Entorno de desarrollo en la nube utilizado para este proyecto.

## 📂 Estructura del Código
* `src/lib.rs`: Código fuente en Rust que define las instrucciones `inicializar` y `comprar_cosmetico`.
* `client/client.ts`: Script de cliente en TypeScript para ejecutar transacciones y consultar saldos de puntos.

## 🔧 Instrucciones de Ejecución

1. **Compilación:** En el menú lateral de Solana Playground, haz clic en el botón **Build** (icono de martillo).
2. **Despliegue:** Una vez compilado, haz clic en **Deploy** (icono de cohete) para subir el programa a la red de prueba.
3. **Interacción:** * Dirígete al archivo `client/client.ts`.
   * Haz clic en el botón **Run** (play) para simular una compra y verificar los puntos acumulados en la consola.

---
### 👥 Desarrollado por:
* **Oscar Díaz Ibarra**
* **Pedro Emmanuel Arredondo Santana**
* **Yahaira del Rocio Alvarez**

*Estudiantes de Desarrollo de Software - Proyecto Académico.*
