<script setup lang="ts">


import Menu from "./Menu.vue";
import MainContainer from "./MainContainer.vue";
import {greet_content} from "./js/greet_msg";
import {ref} from "vue";
//当前菜单id
const activeMenu = ref('1-3')  // 控制当前激活的菜单项

//文本内容
const textContent = ref("请输入文本")
const resultText = ref("结果...")

//编码
const encode = () => {
  // 103:url解码 104:url编码
  greet_content({"code": 104, "content": textContent.value}).then(res => {
    resultText.value = res
  })
}
//解码
const decode = () => {
  //103:url解码 104:url编码
  greet_content({"code": 103, "content": textContent.value}).then(res => {
    resultText.value = res
  })
}


</script>

<template>

  <textarea v-model="textContent"></textarea>
  <el-button type="primary" plain @click="encode">编码</el-button>
  <el-button type="primary" plain @click="decode">解码</el-button>
  <div>
    <el-text class="mx-1" size="small">{{ resultText }}</el-text>

  </div>

</template>

<style scoped>

</style>