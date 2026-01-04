<!-- 
@Author: DengLibin
@Date: Create in 2025-05-22 14:06:18
@Description: 
-->
<script setup>
import {ref} from 'vue'


import {open} from '@tauri-apps/api/dialog';
import {invoke} from "@tauri-apps/api/tauri";
import TitleBar from "./TitleBar.vue";

//方式1
async function selectFile() {
  open({
    multiple: false, // 允许多选就设为 true
    filters: [
      {
        name: 'Docx',
        extensions: ['png'],
      },
    ],
  }).then(filePath => {
    console.log('选中的文件路径:', filePath);
    setFilePath(filePath);

    let msg = {"code": 0, "content": filePath};
    invoke("greet_msg", {jsonMsg: msg}).then(res => {
      console.log("结果:", res);

    });

  });


}

async function testInvoke() {
  let msg = {"code": 0, "content": "hello"};
  let res = await invoke("greet_msg", {jsonMsg: msg});

  console.log("结果:", res);
}


const filePath = ref('')
const setFilePath = (path) => {
  filePath.value = path
}


</script>
<template>
  <TitleBar></TitleBar>
  <div>
    <h1>测试文件选择</h1>
    <button @click="selectFile">选择文件</button>
    <button @click="testInvoke">测试调用</button>
    <p v-if="filePath">选择的文件路径：{{ filePath }}</p>
    <h1>路由</h1>
    <div class="route">
      <router-link to="/LlmChat">LLM</router-link>
    </div>
    <div class="route">
      <router-link to="/hello">Hello World</router-link>
    </div>
    <div class="route">
      <router-link to="/GreetText">GreetText</router-link>
    </div>
    <div class="route">
      <router-link to="/JsonViewer">JsonViewer</router-link>
    </div>


  </div>
</template>
<style scoped>
h1 {
  text-align: left;
}

.route {
  margin-bottom: 0.5rem;
  width: 10rem;
  background: darkseagreen;
  color: black;
  box-shadow: 0 4px 8px rgba(0, 0, 0, 0.2);
  border-radius: 1rem;
  text-align: center;
}
</style>