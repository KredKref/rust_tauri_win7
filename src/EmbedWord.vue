<style scoped>
/* 整个容器 */
.container {
  display: flex;
  width: 100vw;
  height: 100vh;
  overflow: hidden;
}

/* 左侧占位符：Word 会被摆放在这上方 */
.word-area {
  width: 50%;
  background-color: #f0f0f0; /* 可以设为灰色方便调试 */
  pointer-events: none; /* 让鼠标事件穿透（可选） */
}

/* 右侧 Web 界面 */
.web-area {
  width: 50%;
  background-color: white;
  border-left: 2px solid #ccc;
  display: flex;
  flex-direction: column;
  padding: 20px;
  z-index: 10; /* 确保 Web 内容在顶层 */
}
</style>
<template>
  <div class="container">
    <div class="word-area">
    </div>
    <div class="web-area">
      <h1>右侧控制台</h1>
      <p>这里是普通的 Webview 内容。</p>
      <button @click="handleEmbed">点击嵌入 Word</button>
    </div>
  </div>
</template>


<script setup>
import {invoke} from "@tauri-apps/api/core";

const handleEmbed = async function () {
  try {
    await invoke('embed_word');
    alert('嵌入成功！');
  } catch (e) {
    alert(e);
  }
}
</script>
