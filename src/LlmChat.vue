<template>


  <div id="answer_box" class="msg_show" v-html="msgShowHtml">
  </div>
  <form class="user_input" @submit="onSubmit">
    <el-select v-model="modelValue" placeholder="Select" style="width: 8rem">
      <el-option
          v-for="item in options"
          :key="item.value"
          :label="item.label"
          :value="item.value"
      />
    </el-select>
    <!--        <textarea id="input_area" v-model="inputValue"></textarea>-->
    <el-input
        v-model="inputValue"
        autosize
        type="textarea"
        placeholder="Please input"
    />

    <!--        <input class="send_btn" type="submit" value="发送">-->
    <el-button type="success" native-type="submit">发送</el-button>

  </form>
</template>
<script setup>
import {nextTick, ref} from 'vue'
import {greet_msg, greet_content} from "./js/greet_msg.js";

import listenBackendMsg from "./js/listen_back_end.js";



//输入内容
const inputValue = ref('')
//显示html
const msgShowHtml = ref('')

//消息数据
let showMsg = [];

const modelValue = ref(1001)

// 1001: 问答消息 ollama
// 1, 1002: 问答消息 gui_ji
// 1003: 问答消息 火山
const options = [
  {
    value: 1001,
    label: 'ollama',
  },
  {
    value: 1002,
    label: '硅基流动-Qwen3-8B',
  },
  {
    value: 1003,
    label: '字节火山-deepseek-v3',
  }
]


function appendUserMsg(msg) {
  showMsg.push({"role": "user", "content": msg, "htmlContent": `<div class="question">${msg}</div>`})
  renderingContent()
}

/**
 *
 * @param msg 内容
 * @param thinking 思考内容
 */
function appendAssistantShowMsg(msg, thinking) {
  let last = showMsg[showMsg.length - 1]

  if (last.role === "user") {
    last = {"role": "assistant", "content": "", "htmlContent": "", "thinking": ""}
    showMsg.push(last);
  }
  if (msg) {
    last.content += msg
  }
  if (thinking) {
    last.thinking += thinking

  }


  //转markdown格式的content为html
  greet_content({"code": 100, "content": last.content}).then(htmlMsg => {

    last.htmlContent = htmlMsg
    renderingContent()

    //nextTick(() => scrollToBottom()) 会在 Vue 完成 DOM 更新（包括 v-html 渲染）后，再执行滚动逻辑。
    nextTick(() => {
      scrollToBottom()

    })
  });

}

/**
 * 渲染内容
 */
function renderingContent() {
  let html = ''

  for (let msg of showMsg) {
    if (msg.thinking) {
      html += `<div class="think">${msg.thinking}</div>`
    }
    if (msg.htmlContent) {
      html += msg.htmlContent

    }
  }

  msgShowHtml.value = html
}

let thinkContent = false;
/**
 * 监听消息
 */
listenBackendMsg(msg => {
  if (msg.code !== 1) {
    return;
  }
  let sseMsg = JSON.parse(msg.content);


  let message = sseMsg.message;
  if (message) { //ollama接口 有message
    let content = message.content;
    if (content === '<think>') {
      thinkContent = true
    } else if (content === '</think>') {
      thinkContent = false
    } else {
      if (thinkContent) {
        appendAssistantShowMsg(null, content)
      } else {
        appendAssistantShowMsg(content, null)
      }
    }
    return;
  }
  //线上接口

  let reasoning_content = sseMsg.choices[0].delta.reasoning_content;
  if (reasoning_content != null) {
    appendAssistantShowMsg(null, reasoning_content)
  } else {
    let content = sseMsg.choices[0].delta.content
    appendAssistantShowMsg(content, null)
  }


})


/**
 * 提交事件
 * @param event
 */
function onSubmit(event) {
  event.preventDefault()  // 阻止默认刷新行为
  let question = inputValue.value;
  inputValue.value = ''

  req(question)

  appendUserMsg(question)

}


/**
 * 请求接口
 * @param question
 * @returns {Promise<void>}
 */
function req(question) {
  console.log(modelValue.value)
  let msg = {"code": modelValue.value, "content": question};
  greet_msg(msg).then(res => {
    console.log(res)
  });
}

// 自动滚动到最新内容
function scrollToBottom() {
  const div = document.getElementById('answer_box');
  div.scrollTop = div.scrollHeight;  // 滚动条移动到内容的最底部
}
</script>


<style scoped>
:deep(think) {
  color: gray;
  font-size: 0.8rem;
}
.llm_main {
  flex: 1; /* 占据剩余空间 */
  padding: 0;
  display: flex;
  flex-direction: column; /*垂直排列*/
  align-items: center; /* 水平居中 */
  position: relative; /*自己成为子元素 position: absolute 定位的“参照父级”。*/
}

.msg_show {
  margin: auto;
  width: 50rem;
  height: calc(100vh - 2rem - 2rem);
  overflow-y: auto; /* 超出纵向滚动 */
  overflow-x: hidden; /* 防止横向滚动 */
  word-wrap: break-word; /* 强制长单词或 URL 换行 */
  white-space: normal; /* 允许自动换行（默认值） */
  border-radius: 0.5rem;
}

.user_input {
  margin: auto;

  bottom: 0;
  left: 50%;
  width: 50rem;
  height: 3rem;

  display: flex;
  flex-direction: row;
  align-items: center; /* 垂直居中对齐 */
  gap: 0.2rem; /* 可选，增加间距 */
  padding: 0.2rem;
  box-sizing: border-box;
}

#input_area {
  flex: 1; /* 填满剩余空间 */
  height: 100%;
  padding: 0.4rem;
  border: 0.1rem solid black;
  font-size: 1rem;
  resize: none;
  box-sizing: border-box;
  margin: 0;
  border-radius: 0.5rem;
}

.send_btn {
  width: 6rem;
  height: 100%;
  padding: 0;
  font-size: 1rem;
  cursor: pointer;
}

:deep(.question) {
  background: greenyellow;
  margin-bottom: 0.5rem;
}

:deep(.think) {
  color: gray;
  font-size: 0.8rem;
}

:deep(.answer) {
  background: orange;
  margin-bottom: 0.5rem;
}

</style>