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

          <el-menu-item index="2" @click="dataAnalysis">
            <el-icon>
              <DataAnalysis/>
            </el-icon>
            <span>DataAnalysis</span>
          </el-menu-item>

        </el-menu>
    </div>
</template>

<script lang="js" setup>
import {
  ChatLineRound, DataAnalysis,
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
const dataAnalysis = () => {
    router.replace("/dataAnalysis");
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
