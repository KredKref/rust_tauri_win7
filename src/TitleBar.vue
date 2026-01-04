<script setup lang="js">
import { appWindow } from '@tauri-apps/api/window';
import {ref} from "vue";

// 窗口状态
const isMaximized = ref(false)

const closeWindow = ()=>{
  appWindow.close()
}
const minimizeWindow = ()=>{
 appWindow.minimize()
  isMaximized.value =false
}
const maximizeWindow = ()=>{
 appWindow.maximize()
  isMaximized.value =true
}
// 还原窗口大小
const unmaximizeWindow = () => {
  appWindow.unmaximize()
  isMaximized.value =false
}




</script>

<template>
  <!-- 自定义标题栏 HTML 示例 -->
  <div class="titlebar" data-tauri-drag-region>
    <div class="titlebar_btn" id="close-btn" @click="closeWindow">✕</div>
    <div class="titlebar_btn" id="max-btn" @click="maximizeWindow"  v-if="!isMaximized">⛶</div>
    <div class="titlebar_btn" id="unmax-btn" @click="unmaximizeWindow"  v-if="isMaximized">❐</div>
    <div class="titlebar_btn" id="min-btn" @click="minimizeWindow">−</div>
    <div style="clear: both;"></div> <!-- 清除浮动 -->
  </div>
</template>

<style scoped>

.titlebar {
  height: 2rem;
  color: black;
  padding-left: 1rem;
  background: antiquewhite;
}

.titlebar_btn {
  text-align: center;
  float: right;
  display: inline-block;
  height: 2rem;
  width: 2rem;
  line-height: 2rem;
  margin: 0;
  box-sizing: border-box;
  border: 0;
  border-radius: 0;
  user-select: none
}
#min-btn:hover {
  background-color: gray;
}
#unmax-btn:hover {
  background-color: gray;
}

#max-btn:hover {
  background-color: gray;
}
#close-btn:hover {
  background-color: red;
}
</style>