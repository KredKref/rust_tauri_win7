<!--问候语接口-->
<script setup lang="js">

import TitleBar from "./TitleBar.vue";
import listenBackendMsg from "./js/listen_back_end.js";
import {ref} from "vue";
import {greet_msg} from "./js/greet_msg.js";
import GoBack from "./GoBack.vue";

listenBackendMsg(msg => {
  if (msg.code === 2) {
    greetMsg.value = msg.content
    return;
  }
  if (msg.code === 3) {
    renSheMsg.value = msg.content
  }

})
const greetMsg = ref("")
const renSheMsg = ref("")

async function generate(code) {
  let msg = {"code": code, "content": ""};
  greet_msg(msg).then(res => {
    console.log(res)
  });
}
</script>

<template>
  <TitleBar></TitleBar>
  <GoBack></GoBack>
  <button @click="generate(2)">生成一段问候语</button>
  <br/>
  <pre>{{ greetMsg }}</pre>

  <button @click="generate(3)">随机人设</button>
  <br/>
  <pre>{{ renSheMsg }}</pre>

</template>

<style scoped>
pre {
  white-space: pre-wrap;
  word-wrap: break-word;
}
</style>