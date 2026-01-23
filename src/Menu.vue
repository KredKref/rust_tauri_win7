<template>
    <div class="menu">
        <el-menu
            default-active="0"
            class="el-menu-vertical-demo"
            @open="handleOpen"
            @close="handleClose"
        >
            <el-menu-item index="0" @click="homePage">
                <el-icon>
                    <House />
                </el-icon>
                <span>主页</span>
            </el-menu-item>

            <el-sub-menu index="1">
                <template #title>
                    <el-icon>
                        <Document />
                    </el-icon>
                    <span>文本字符</span>
                </template>
                <el-menu-item-group title="文本">
                    <el-menu-item index="1-1" @click="jsonViewer"
                        >json格式化</el-menu-item
                    >
                    <el-menu-item index="1-2" @click="base64"
                        >base64</el-menu-item
                    >
                    <el-menu-item index="1-3" @click="urlEncode"
                        >url编解码</el-menu-item
                    >
                </el-menu-item-group>

                <el-menu-item-group title="日期时间">
                    <el-menu-item index="1-4" @click="nowTime"
                        >时间</el-menu-item
                    >
                </el-menu-item-group>

                <el-sub-menu index="1-5">
                    <template #title>item four</template>
                    <el-menu-item index="1-5-1">item one</el-menu-item>
                </el-sub-menu>
            </el-sub-menu>

            <el-menu-item index="2" @click="llmMenu">
                <el-icon>
                    <ChatLineRound />
                </el-icon>
                <span>大模型对话</span>
            </el-menu-item>

            <el-menu-item index="3" @click="superDoc">
                <el-icon>
                    <document />
                </el-icon>
                <span>SuperDoc</span>
            </el-menu-item>

            <el-menu-item index="4" @click="embed">
                <el-icon>
                    <DataLine />
                </el-icon>
                <span>文本转向量</span>
            </el-menu-item>

            <el-menu-item index="5" @click="ocr">
                <el-icon>
                    <DataLine />
                </el-icon>
                <span>ocr</span>
            </el-menu-item>
            <el-menu-item index="6" @click="extractText">
                <el-icon>
                    <DataLine />
                </el-icon>
                <span>提全文</span>
            </el-menu-item>
          <el-menu-item index="7" @click="embedWord">
                <el-icon>
                    <DataLine />
                </el-icon>
                <span>EmbedWord</span>
            </el-menu-item>
        </el-menu>
    </div>
</template>

<script lang="js" setup>
import {
    ChatLineRound,
    DataLine,
    Document,
    House,
    Setting,
} from "@element-plus/icons-vue";
import router from "./router.js";

/*const props = defineProps({
  //定义属性 激活菜单id
  activeIndex: {
    type: String,
    default: '0',
  }
})*/

const handleOpen = (key, keyPath) => {
    console.log(key, keyPath);
};
const handleClose = (key, keyPath) => {
    console.log(key, keyPath);
};
const llmMenu = () => {
    router.replace("/LlmChat");
};
const homePage = () => {
    router.replace("/");
};
const jsonViewer = () => {
    router.replace("/JsonViewer");
};
const base64 = () => {
    router.replace("/Base64");
};
const urlEncode = () => {
    router.replace("/urlEncode");
};
const superDoc = () => {
    router.replace("/SuperDoc");
};

const nowTime = () => {
    router.replace("/nowTime");
};
const embed = () => {
    router.replace("/embed");
};
const ocr = () => {
    router.replace("/ocr");
};
const extractText = () => {
    router.replace("/extractText");
};
const embedWord = () => {
    router.replace("/embedWord");
};
</script>
<style scoped>
.menu {
    width: 12rem;
}

.el-menu {
    height: 100vh;
}
</style>
