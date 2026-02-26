<template>

  <div>DataAnalysis</div>
  <el-button @click="selectFile">select json file</el-button>
  <div>count:{{count}}</div>

</template>

<script lang="js" setup>
import {ref} from "vue";
import {greet_msg} from "./js/greet_msg.js";
import listenBackendMsg from "./js/listen_back_end.js";
const count =ref('...')
listenBackendMsg(msg=>{
  if(msg.code === 107){
    count.value = msg.content

  }
});

const selectFile = () => {
  let msg = {code: 107, content: ""};
  greet_msg(msg);
}
</script>
<style scoped>

</style>
