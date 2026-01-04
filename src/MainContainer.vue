<script setup lang="js">
import Menu from './Menu.vue'

</script>

<template>
  <div class="main_container">
    <Menu /> <!-- 固定放置，只渲染一次 -->
    <div class="main_body">
      <router-view /> <!-- 页面内容区域，根据路由变化 使用子路由 -->
    </div>
  </div>
</template>

<style scoped>
.main_container {
  display: flex;
}
.main_body {
  flex: 1; /* 占据剩余空间 */
  overflow: auto; /* 超出则显示滚动条 */
}
</style>