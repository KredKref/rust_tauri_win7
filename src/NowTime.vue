<script setup lang="js">
import {ref} from 'vue'
import listenBackendMsg from "./js/listen_back_end.js";
import {greet_content} from "./js/greet_msg.js";

const timeText = ref('')

const timestamp = ref('')
const datetime = ref('');

//时间戳转日期时间
const timeStamp2DateTime = async (timestamp) => {
  return await greet_content({"code": 105, "content": timestamp + ""});
}

//日期时间转时间戳
const dateTime2TimeStamp = async (datetime) => {
  return await greet_content({"code": 106, "content": datetime});
}

const timestampChange = async (value) => {
  datetime.value = await timeStamp2DateTime(value)
}

const datetimeChange = async (value) => {
  timestamp.value = await dateTime2TimeStamp(value)
}
/**
 * 监听消息
 */
listenBackendMsg(msg => {
  if (msg.code !== 104) {
    return
  }
  timeText.value = msg.content
  if (datetime.value === "") {
    datetime.value = msg.content
    datetimeChange(datetime.value)
  }
})


</script>

<template>

  当前时间:
  <el-text class="mx-1" size="small">{{ timeText }}</el-text>
  <br/>
  <br/>
  时间戳(s)转日期时间：
  <el-input v-model="timestamp" @change="timestampChange" style="width: 240px" placeholder="时间戳转日期时间"/>
  <br/>
  <br/>
  日期时间转时间戳(s)：
  <el-input v-model="datetime" style="width: 240px" @change="datetimeChange" placeholder="2025-05-22 14:06:18"/>
</template>

<style scoped>

</style>