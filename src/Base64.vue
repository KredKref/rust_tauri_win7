<script setup lang="ts">


import {greet_content} from "./js/greet_msg";
import {ref} from "vue";
//当前菜单id
const activeMenu = ref('1-2')  // 控制当前激活的菜单项

//文本内容
const textContent = ref("请输入文本")
const resultText = ref("结果...")

//编码
const encodeBase64 = () => {
  //101:base64解码 102：base64编码
  greet_content({"code": 102, "content": textContent.value}).then(res => {
    resultText.value = res
  })
}
//解码
const decodeBase64 = () => {
  //101:base64解码 102：base64编码
  greet_content({"code": 101, "content": textContent.value}).then(res => {
    resultText.value = res
  })
}


</script>

<template>
  <textarea v-model="textContent"></textarea>
  <el-button type="primary" plain @click="encodeBase64">编码</el-button>
  <el-button type="primary" plain @click="decodeBase64">解码</el-button>
  <div style="width: 99%">
    <el-text class="mx-1" size="small">{{ resultText }}</el-text>
  </div>
</template>

<style scoped>

</style>