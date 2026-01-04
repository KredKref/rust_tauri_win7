<template>
  <el-table :data="tableData" border style="width: 100%">
    <el-table-column prop="time" label="time" width="180"/>
    <el-table-column prop="open" label="open" width="90"/>
    <el-table-column prop="high" label="high" width="90"/>
    <el-table-column prop="low" label="low" width="90"/>
    <el-table-column prop="close" label="close" width="90"/>
    <el-table-column prop="open_up_rate" label="open_up_rate(%)" width="120"/>
    <el-table-column prop="high_up_rate" label="high_up_rate(%)" width="120"/>
    <el-table-column prop="low_up_rate" label="low_up_rate(%)" width="120"/>
    <el-table-column prop="close_up_rate" label="close_up_rate(%)" width="120"/>
  </el-table>

  美东时间：{{ et_time }}
  <br/>

  今日:rsi(14):{{ rsi }}
  <br/>
  <br/>
  今日:sam50:{{ sam50 }}
  <br/>
  <br/>
  今日:sam200:{{ sam200 }}


  <br/>
  <br/>
  昨日:sam50:{{ y_sam50 }}
  <br/>
  <br/>
  昨日:sam200:{{ y_sam200 }}

  <br/>
  <br/>
  <h1>买入信号</h1>
  1)TQQQ收盘价 > 50日简单移动平均线（SMA）: {{ t1 }}<br><br/>
  2)且50日SMA>200日SMA: {{ t2 }}<br><br/>
  3)RSI(14)<70: {{ t3 }}<br><br/>
  4)是否发生金叉(昨日 SMA50 ≤ SMA200)（核心）: {{ t4 }}

  <br/>
  <br/>
  <br/>
  <h1>风险控制</h1>
  1)卖出信号：50日SMA小于200日SMA（死叉）<br><br/>
  2)硬止损：单笔持仓DD超-20%强制卖出（portfolio级）。<br><br/>
  3)仓位上限：不超过总资金80%（留20%现金缓冲）。<br><br/>

  <h1>再入市</h1>
  死叉后，等金叉确认（减少假信号）。
</template>

<script lang="js" setup>
import {ref} from 'vue'
import {onMounted} from 'vue'
import {greet_content} from "./js/greet_msg.js";

// 最近数据
const tableData = ref([]);

const et_time = ref("");
// 最近rsi
const rsi = ref(0);

// 近50日均价
const sam50 = ref(0);
//近200日均价
const sam200 = ref(0);

//昨天近50日均价
const y_sam50 = ref(0);
//昨天近200日均价
const y_sam200 = ref(0);
//三个条件
const t1 = ref(false); //最近收盘价>50日均价
const t2 = ref(false); //近50日均价>200日均价
const t3 = ref(false); //rsi < 70
const t4 = ref(false); //昨日 SMA50 ≤ SMA200

onMounted(() => {

  greet_content({"code": 108, "content": ""}).then(res => {
    rsi.value = res;
    let rsi_arr = JSON.parse(res);
    t3.value = rsi_arr[rsi_arr.length - 1] < 70;
  });
  greet_content({"code": 109, "content": ""}).then(res => {
    let arr = JSON.parse(res);
    sam50.value = arr[0].toFixed(2);
    if (tableData.value.length > 0) {
      t1.value = tableData.value[tableData.value.length - 1].close > arr[0];
    }
    sam200.value = arr[1].toFixed(2);
    t2.value = sam50.value > sam200.value;
  });
  greet_content({"code": 110, "content": ""}).then(res => {
    let arr = JSON.parse(res);
    y_sam50.value = arr[0].toFixed(2);
    y_sam200.value = arr[1].toFixed(2);
    t4.value = y_sam50.value <= y_sam200.value;
  });
  greet_content({"code": 111, "content": ""}).then(res => {
    et_time.value = res;
  });


  greet_content({"code": 107, "content": ""}).then(res => {
    console.log(res);
    let arr = JSON.parse(res);
    arr.forEach(item => {
      item.open = item.open.toFixed(2);
      item.high = item.high.toFixed(2);
      item.close = item.close.toFixed(2);
      item.low = item.low.toFixed(2);
    })


    for (let i = 1; i < arr.length; i++) {
      arr[i].open_up_rate = ((arr[i].open - arr[i - 1].close) * 100 / arr[i - 1].close).toFixed(2);
      arr[i].high_up_rate = ((arr[i].high - arr[i - 1].close) * 100 / arr[i - 1].close).toFixed(2);
      arr[i].low_up_rate = ((arr[i].low - arr[i - 1].close) * 100 / arr[i - 1].close).toFixed(2);
      arr[i].close_up_rate = ((arr[i].close - arr[i - 1].close) * 100 / arr[i - 1].close).toFixed(2);
    }
    tableData.value = arr;
    if (sam50.value > 0) {
      t1.value = tableData.value[tableData.value.length - 1].close > sam50.value;
    }
  })


});

</script>
