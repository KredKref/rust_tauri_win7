<script setup>
import {greet_content} from "./js/greet_msg";
import {ref} from "vue";
//文本内容
const textContent = ref("请输入文本")
const resultText = ref("结果...")
const pdfPath = ref("test.pdf")
const embed = () => {
  //101:base64解码 102：base64编码
  greet_content({"code": 110, "content": textContent.value}).then(res => {
    resultText.value = res
  })
}

const createLanceDb = () => {
  //101:base64解码 102：base64编码
  greet_content({"code": 111, "content": pdfPath.value}).then(res => {
    resultText.value = res
  })
}
const testLanceDbSearch = () => {
  //101:base64解码 102：base64编码
  greet_content({"code": 112, "content": ""}).then(res => {
    resultText.value = res
  })
}



</script>

<template>
  <h2>lancedb向量库</h2>
  <el-text>语料文件路径(pdf)</el-text>
  <el-input v-model="pdfPath" style="width: 240px" placeholder="Please input" />
  <el-button type="primary" plain @click="createLanceDb">测试lanceDb</el-button>
  <el-button type="primary" plain @click="testLanceDbSearch">测试lanceDb向量检索</el-button>

  <h2>转向量</h2>
  <textarea v-model="textContent"></textarea>
  <el-button type="primary" plain @click="embed">转向量</el-button>

  <h2>操作结果：</h2>
  <div style="width: 99%">
    <el-text class="mx-1" size="small">{{ resultText }}</el-text>
  </div>
</template>

<style scoped>

</style>