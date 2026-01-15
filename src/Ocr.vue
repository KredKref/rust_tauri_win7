<script setup>
import {greet_content} from "./js/greet_msg";
import {ref} from "vue";
//文本内容
const resultText = ref("结果...")
const imgPath = ref("content.png")


const test_ocr = () => {
  //101:base64解码 102：base64编码
  greet_content({"code": 120, "content": imgPath.value}).then(res => {
    resultText.value = res
  })
}
const test_ocr2 = () => {
  //101:base64解码 102：base64编码
  greet_content({"code": 121, "content": imgPath.value}).then(res => {
    resultText.value = res
  })
}




</script>

<template>
  <h2>paddleocr</h2>
  <el-text>图片路径</el-text>
  <el-input v-model="imgPath" style="width: 240px" placeholder="Please input" />
  <el-button type="primary" plain @click="test_ocr">测试radpid-ocr</el-button>
  <el-button type="primary" plain @click="test_ocr2">测试ort-ocr</el-button>

  <h2>操作结果：</h2>
  <div style="width: 99%">
    <el-text class="mx-1" size="small">{{ resultText }}</el-text>
  </div>
</template>

<style scoped>

</style>
