<script setup>
import { ref } from "vue";
import { greet_msg } from "./js/greet_msg.js";
import  listenBackendMsg from "./js/listen_back_end.js";
const filePath = ref("");
const resultText = ref("");

listenBackendMsg((msg) => {
    if (msg.code !== 121) {
        return;
    }
    resultText.value = msg.content;
});

const extractText = () => {
    let msg = { code: 121, content: filePath.value };
    greet_msg(msg).then((res) => {
        console.log(res);
    });
};
</script>
<template>
    <h2>paddleocr</h2>
    <el-text>文件路径</el-text>
    <el-input
        v-model="filePath"
        style="width: 240px"
        placeholder="Please input"
    />
    <el-button type="primary" plain @click="extractText">全文提取</el-button>

    <h2>操作结果：</h2>
    <div style="width: 99%">
        <el-text class="mx-1" size="small">{{ resultText }}</el-text>
    </div>
</template>
