<script setup lang="ts">
import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";

const message = ref("Klik tombol di bawah untuk ambil gambar");
const isProcessing = ref(false);

async function takeSnap() {
  isProcessing.value = true;
  try {
    const result = await invoke<string>("capture_screenshot");
    message.value = result;
  } catch (err) {
    message.value = "Error: " + err;
  } finally {
    isProcessing.value = false;
  }
}
</script>

<template>
  <main class="container">
    <h1>Tauri Snapper 📸</h1>
    <div class="card">
      <p>{{ message }}</p>
      <button @click="takeSnap" :disabled="isProcessing">
        {{ isProcessing ? "Mengambil Gambar..." : "Ambil Screenshot" }}
      </button>
    </div>
  </main>
</template>

<style scoped>
.container {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  height: 100vh;
  font-family: sans-serif;
  background-color: #f0f2f5;
}
.card {
  background: white;
  padding: 2rem;
  border-radius: 12px;
  box-shadow: 0 4px 6px rgba(0,0,0,0.1);
  text-align: center;
}
button {
  background-color: #646cff;
  color: white;
  border: none;
  padding: 10px 20px;
  border-radius: 8px;
  font-weight: bold;
  cursor: pointer;
}
button:disabled {
  background-color: #ccc;
}
</style>