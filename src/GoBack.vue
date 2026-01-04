<script setup lang="js">

import router from "./router.js";

const goBack = ()=>{
  router.go(-1) // 相当于浏览器的返回按钮
}
</script>

<template>
  <button @click="goBack">←</button>
</template>

<style scoped>
  button{
    display: block;
    border: solid 0;
    text-align: left;
  }
</style>