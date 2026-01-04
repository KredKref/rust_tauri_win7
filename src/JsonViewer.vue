<template>


  <textarea v-model="jsonValue"></textarea>
  <el-button type="primary" plain @click="showJson">格式化</el-button>
  <JsonViewer :value="jsonData" copyable boxed sort expanded expandDepth="2" theme="light" @onKeyClick="keyClick"/>
  <!--
      <h4>暗黑</h4>
      <JsonViewer :value="jsonData" copyable boxed sort theme="dark"  @onKeyClick="keyClick"/>
      -->

</template>

<script setup>
import {JsonViewer} from "vue3-json-viewer"
// if you used v1.0.5 or latster ,you should add import "vue3-json-viewer/dist/index.css"
import "vue3-json-viewer/dist/vue3-json-viewer.css";
import {ref} from "vue";


let obj = {
  name: "qiu",//字符串
  age: 18,//数组
  isMan: false,//布尔值
  date: new Date(),
  fn: () => {
  },
  arr: [1, 2, 5],
  reg: /ab+c/i
};
const jsonData = ref(obj);

const jsonValue = ref("{\"id\": 1}")
const showJson = () => {
  try {
    jsonData.value = JSON.parse(jsonValue.value)

  } catch (ex) {
    alert("无效的 JSON 格式，请检查输入")
    console.error(ex)
  }

}

const keyClick = (keyName) => {
  console.log(keyName, "被点击了")
}
</script>

<style>
.box {
  margin-top: 1rem;
}

textarea {
  width: 99%;
  height: 4rem;
}
</style>
