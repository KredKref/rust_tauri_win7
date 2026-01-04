use chrono::{DateTime, Duration, Utc};
use chrono_tz::America::New_York;
use chrono_tz::Tz;
use rand::Rng;
use rust_common::{date, http, tokio_file};
use serde_json::Value;
use std::error::Error;

///! qqq 工具
///! https://finance.yahoo.com/quote/QQQ/

#[derive(Debug, serde::Serialize)]
pub struct Price {
    pub timestamp: i64,
    pub time: String,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
}

pub fn get_qqq_url(start: i64, end: i64) -> String {
    format!("https://query1.finance.yahoo.com/v8/finance/chart/QQQ?period1={}&period2={}&interval=1d&includeAdjustedClose=true", start,end)
}

///美东时间
pub fn et_time() -> String {
    // 方法1：直接获取当前美东时间（推荐）
    let now_eastern: DateTime<Tz> = Utc::now().with_timezone(&New_York);
    println!(
        "当前美东时间: {}",
        now_eastern.format("%Y-%m-%d %H:%M:%S %Z")
    );

    // 如果你只想要 naive 时间（不带时区信息）
    println!("美东本地时间: {}", now_eastern.naive_local());

    // 常用格式化示例
    println!("RFC3339: {}", now_eastern.to_rfc3339());
    println!("美式格式: {}", now_eastern.format("%a %b %e %T %Z %Y"));
    now_eastern.format("%Y-%m-%d %H:%M:%S %Z").to_string()
}

//https://query1.finance.yahoo.com/v8/finance/chart/QQQ?period1=1764518400&period2=1764604800&interval=1d&includeAdjustedClose=true

///最近5天数据
pub async fn get_latest_qqq_data() -> Result<Vec<Price>, Box<dyn Error>> {
    let now = Utc::now();
    let pre = now - Duration::days(24);
    let start = pre.timestamp();
    let end = now.timestamp();
    let url = get_qqq_url(start, end);

    let client = http::HttpClient::new();
    let r = client.get(url.as_str()).await?;
    load_json_data(&r).await
}

pub async fn rsi_14() -> Result<Vec<f64>, Box<dyn Error>> {
    let now = Utc::now();
    let pre = now - Duration::days(24); //近24天
    let start = pre.timestamp();
    let end = now.timestamp();
    let url = get_qqq_url(start, end);

    let client = http::HttpClient::new();
    let r = client.get(url.as_str()).await?;
    let prices = load_json_data(&r).await?;

    calculate_all_rsi_14(&prices)
}

pub async fn sam50_200() -> Result<Vec<f64>, Box<dyn Error>> {
    let now = Utc::now();
    let pre = now - Duration::days(365);
    let start = pre.timestamp();
    let end = now.timestamp();
    let url = get_qqq_url(start, end);

    let client = http::HttpClient::new();
    let r = client.get(url.as_str()).await?;
    let prices = load_json_data(&r).await?;
    let sum_50 = &prices[prices.len() - 50..prices.len()]
        .iter()
        .map(|p| p.close)
        .sum::<f64>();
    let sum_200 = &prices[prices.len() - 200..prices.len()]
        .iter()
        .map(|p| p.close)
        .sum::<f64>();
    Ok(vec![sum_50 / 50., sum_200 / 200.])
}
pub async fn y_sam50_200() -> Result<Vec<f64>, Box<dyn Error>> {
    let now = Utc::now() - Duration::days(1);
    let pre = now - Duration::days(365);
    let start = pre.timestamp();
    let end = now.timestamp();
    let url = get_qqq_url(start, end);

    let client = http::HttpClient::new();
    let r = client.get(url.as_str()).await?;
    let prices = load_json_data(&r).await?;
    let sum_50 = &prices[prices.len() - 50..prices.len()]
        .iter()
        .map(|p| p.close)
        .sum::<f64>();
    let sum_200 = &prices[prices.len() - 200..prices.len()]
        .iter()
        .map(|p| p.close)
        .sum::<f64>();
    Ok(vec![sum_50 / 50., sum_200 / 200.])
}

// ==================== 终极判定函数（我们所有规则全在这里） ====================
#[derive(Debug, PartialEq)]
pub enum TradeSignal {
    LongTQQQ,  // 绿灯：10倍投 TQQQ
    ShortSQQQ, // 红灯：10倍投 SQQQ
    NoTrade,   // 灰灯：必须空仓
    Holiday,   // 周末
}

pub async fn do_should_trade_tqqq(
    yesterday_pre_price: &Price, //前天
    yesterday_price: &Price,     //昨天
    today_price: &Price,         //当天价格
) -> Result<TradeSignal, Box<dyn Error>> {
    //昨天跌
    if yesterday_price.close < yesterday_pre_price.close {
        //今天涨
        return go_tqqq(yesterday_price, today_price);
    }
    //昨天涨
    go_sqqq(yesterday_price, today_price)
}

///是否交易tqqq
fn go_tqqq(yesterday_price: &Price, today_price: &Price) -> Result<TradeSignal, Box<dyn Error>> {
    //盘前 跌
    if today_price.open < yesterday_price.close {
        return Ok(TradeSignal::NoTrade); //不交易
    }
    let premarket_change = today_price.open - yesterday_price.close;
    let up_rate = (today_price.high - today_price.open) / today_price.open;
    //盘前涨,盘中涨幅要>0.2%
    if premarket_change > 0. && up_rate > 0.002 {
        return Ok(TradeSignal::LongTQQQ);
    }

    Ok(TradeSignal::NoTrade)
}

///是否交易sqqq
fn go_sqqq(yesterday_price: &Price, today_price: &Price) -> Result<TradeSignal, Box<dyn Error>> {
    //盘前涨
    if today_price.open > yesterday_price.close {
        return Ok(TradeSignal::NoTrade); //不交易
    }
    let down_rate = (today_price.open - today_price.low) / today_price.open;

    // 盘前跌,盘中跌幅大于0.2%
    if today_price.open < yesterday_price.close && down_rate > 0.002 {
        return Ok(TradeSignal::ShortSQQQ); //交易
    }
    Ok(TradeSignal::NoTrade)
}

///测试历史数据
pub async fn test_history2() -> Result<(), Box<dyn Error>> {
    let my_money = 10000_f64;
    let mut borrow = my_money;
    let mut money = my_money + borrow;
    let borrow_rate = 0.07_f64;
    //加载近qqq数据

    let prices = load_history_data("QQQ2021-2025.json").await?;


    let start_time = date::timestr2date("2024-01-01 00:00:00")? / 1000;

    let end_time = date::timestr2date("2026-01-01 00:00:00")? / 1000;

    let mut start_index = 0;
    let mut end_index = 0;
    for i in 0..prices.len() {
        let time = prices[i].timestamp;
        if time >= start_time {
            start_index = i;
            break;
        }
    }
    for i in 0..prices.len() {
        let time = prices[i].timestamp;
        if time <= end_time {
            end_index = i;
        }
    }

    println!("start:{:?}", prices[start_index]);
    println!("end:{:?}", prices[end_index]);

    //暂停融资
    let mut stop_borrow = false;
    //暂停后最低点
    let mut stop_min = 0_f64;

    //融资天数
    let mut borrow_day = 0_f64;

    //高点
    let mut max = prices[start_index].high;
    for i in start_index..end_index {
        if (!stop_borrow) {
            borrow_day += 1.;
        }
        if prices[i].high > max {
            max = prices[i].high;
        }


        if stop_borrow {
            if prices[i].low < stop_min {
                stop_min = prices[i].low;
            }
            //从最低点到当前涨幅
            let max_gains = (prices[i].close - stop_min) / stop_min;
            let pre_vag_200 = pre_avg_200(&prices, i);
            println!("max_gains:{}, price:{}, pre_vag_200:{}", max_gains,  prices[i].close, pre_vag_200);
            if max_gains > 0.1 && prices[i].close > pre_vag_200 {
                stop_borrow = false;

                //继续融资买入
                borrow = money;
                money = money + borrow;
                //重置最高点
                max = prices[i].close;
            }
        }
        let gains = (prices[i].close - prices[i - 1].close) / prices[i - 1].close;
        money = money * (1. + gains);

        let max_losses = (max - prices[i].low) / max;
        if !stop_borrow && max_losses > 0.1 {
            //暂停融资
            stop_borrow = true;
            //卖出归还融资
            money = money - borrow * (1_f64 + borrow_rate / borrow_day);
            //暂停后最低点
            stop_min = prices[i].low;
            borrow_day = 0.;
        }

        println!(
            "time:{} , price:{:.2}, max:{:.2},stop_min:{:.2}   money: {:.2},  stop: {}",
            prices[i].time, prices[i].close, max, stop_min, money, stop_borrow
        );
    }
    if !stop_borrow {
        money = money - borrow * (1_f64 + borrow_rate/borrow_day);
    }

    println!("money:{}", money);
    Ok(())
}

fn pre_avg_200(prices: &[Price], index: usize) -> f64 {
    let mut sum = 0_f64;
    for i in index - 200..index {
        sum += prices[i].close;
    }
    sum / 200_f64
}

///测试历史数据
pub async fn test_history() -> Result<(), Box<dyn Error>> {
    let mut money = 10000_f64;
    //加载近1年qqq数据
    let prices = load_history_data("qqq_20241206-20251205.json").await?;

    println!("天数:{}", prices.len());
    let mut tqqq_count = 0_i32;
    let mut sqqq_count = 0_i32;
    let mut no_trade_count = 0_i32;

    for i in 180..prices.len() {
        let yesterday_pre_price: &Price = &prices[i - 2]; //前天
        let yesterday_price: &Price = &prices[i - 1]; //昨天
        let today_price: &Price = &prices[i]; //当天价格
                                              //预测做tqqq还是sqqq
        let r = do_should_trade_tqqq(&yesterday_pre_price, &yesterday_price, &today_price).await?;

        match r {
            //tqqq
            TradeSignal::LongTQQQ => {
                tqqq_count += 1;
                //设置止盈涨幅(定价单)
                let setting_rate = 0.008_f64;
                //涨幅
                let mut up_rate = 0.;

                //当天最高达到的涨幅
                let max_rate = (today_price.high - today_price.open) / today_price.open;
                //超过止盈按止盈率算
                if max_rate >= setting_rate {
                    up_rate = setting_rate;
                } else {
                    //没到止盈率 收盘强制平仓 按收盘算
                    up_rate = (today_price.close - today_price.open) / today_price.open;
                }
                //设置止损，跌到开盘价 则卖出止损
                //收盘跌，中途最多跌到开盘价，卖出止损
                if up_rate < 0. {
                    up_rate = 0.;
                } else {
                    //收盘涨，但中途有可能是跌到收盘价 估算概率为27%
                    let x: f32 = rand::rng().random::<f32>();
                    if x < 0.27 {
                        up_rate = 0.;
                    }
                }
                // 涨幅超0.002买的，所以减去
                up_rate = up_rate - 0.002;
                up_rate = up_rate * 3.; //3倍杠杆

                let borrow = 9.0 * money; //融资
                money = money + borrow;
                money = money * (1. + up_rate);
                money = money - 10.; //手续费
                money = money - borrow; //归还融资(0利率)

                println!(
                    "前天（{}）价格: {:?}",
                    prices[i - 2].time,
                    yesterday_pre_price
                );
                println!("昨天（{}）价格: {:?}", prices[i - 1].time, yesterday_price);
                println!("今天（{}）价格: {:?}", prices[i].time, today_price);
                println!(
                    "今天交易TQQQ: {}  资产:{}, 收益率:{}",
                    prices[i].time, money, up_rate
                );
                println!("----------------------分隔符--------------------------");
            }
            TradeSignal::ShortSQQQ => {
                sqqq_count += 1;

                //设置止盈跌幅(定价单)
                let setting_rate = 0.008_f64;
                let mut down_rate = 0.; //(today_price.open - today_price.close) / today_price.open;

                //当天最低达到的跌幅
                let max_down_rate = (today_price.open - today_price.low) / today_price.open;
                ////超过止盈按止盈率算
                if max_down_rate > setting_rate {
                    down_rate = setting_rate;
                } else {
                    //没到止盈率 收盘强制平仓 按收盘算
                    down_rate = (today_price.open - today_price.close) / today_price.open;
                }
                //跌幅为负数，表示上涨了sqqq失败。以开盘价，卖出止损
                if down_rate < 0. {
                    down_rate = 0.;
                } else {
                    //中途有可能涨幅超过开盘价 估算概率为27%
                    let x: f32 = rand::rng().random::<f32>();
                    if x < 0.27 {
                        down_rate = 0.;
                    }
                }
                down_rate = down_rate - 0.002;
                down_rate = down_rate * 3.; //3倍杠杆 放大
                let borrow = 9.0 * money; //融资
                money = money + borrow;

                money = money * (1.0 + down_rate);
                money = money - 10.; //手续费
                money = money - borrow; //归还融资(0利率)
                println!(
                    "前天（{}）价格: {:?}",
                    prices[i - 2].time,
                    yesterday_pre_price
                );
                println!("昨天（{}）价格: {:?}", prices[i - 1].time, yesterday_price);
                println!("今天（{}）价格: {:?}", prices[i].time, today_price);
                println!(
                    "今天交易SQQQ： {}   资产:{} 收益率:{}",
                    prices[i].time, money, down_rate
                );
                println!("----------------------分隔符--------------------------");
            }
            TradeSignal::NoTrade => {
                no_trade_count += 1;
            }
            TradeSignal::Holiday => {
                no_trade_count += 1;
            }
        }

        // println!("{}   {:?}", times[i], r);
    }

    println!("tqqq_count:{}", tqqq_count);
    println!("sqqq_count:{}", sqqq_count);
    println!("no_trade_count:{}", no_trade_count);
    println!("money:{}", money);

    Ok(())
}

///加载历史qqq数据

pub async fn load_history_data(data_path: &str) -> Result<Vec<Price>, Box<dyn Error>> {
    let json = tokio_file::read_all_txt(data_path).await?;
    load_json_data(&json).await
}
pub async fn load_json_data(json_data: &str) -> Result<Vec<Price>, Box<dyn Error>> {
    let v: Value = serde_json::from_str(json_data)?;
    let timestamps = &v["chart"]["result"][0]["timestamp"].as_array().unwrap();
    let opens = &v["chart"]["result"][0]["indicators"]["quote"][0]["open"]
        .as_array()
        .unwrap();
    let highs = &v["chart"]["result"][0]["indicators"]["quote"][0]["high"]
        .as_array()
        .unwrap();
    let lows = &v["chart"]["result"][0]["indicators"]["quote"][0]["low"]
        .as_array()
        .unwrap();
    let closes = &v["chart"]["result"][0]["indicators"]["quote"][0]["close"]
        .as_array()
        .unwrap();
    let mut prices = vec![];
    for i in 0..opens.len() {
        let timestamp = timestamps[i].as_i64().unwrap();
        let time = date::timstamp2datetime(timestamp);
        let price = Price {
            timestamp,
            time,
            open: opens[i].as_f64().unwrap(),
            high: highs[i].as_f64().unwrap(),
            low: lows[i].as_f64().unwrap(),
            close: closes[i].as_f64().unwrap(),
        };

        // println!("{}   {:?}", time, price);

        prices.push(price);
    }

    Ok(prices)
}

pub async fn calculate_rsi() {
    let prices = load_history_data("qqq_20241206-20251205.json")
        .await
        .unwrap();
    for i in 14..prices.len() {
        //前14天涨跌幅
        let mut up = 0_f64;
        let mut down = 0_f64;
        let start = i - 14;
        let end = i;
        for j in start + 1..end + 1 {
            let change = prices[j].close - prices[j - 1].close;
            if change > 0_f64 {
                //涨
                up += change;
            } else {
                down += (-change);
            }
        }
        //平均涨跌幅
        let avg_up = up / 14_f64;
        let avg_down = down / 14_f64;

        //相对强度
        let rs = avg_up / avg_down;
        let rsi = 100_f64 - (100_f64 / (1_f64 + rs));

        println!(
            "i:{}, time:{}, price:{:?} rsi: {}",
            i, prices[i].time, prices[i], rsi
        );
    }
}

///@param prices 历史数据（日线） 大于等于15天
// 这是一个逻辑示意，需要您根据实际需求实现完整的迭代和平滑计算。
pub fn calculate_all_rsi_14(prices: &Vec<Price>) -> Result<Vec<f64>, Box<dyn Error>> {
    const PERIOD: usize = 14;
    if prices.len() < PERIOD + 1 {
        return Err("数据不足以计算第一个RSI值".into());
    }

    let mut gains = 0.0;
    let mut losses = 0.0;
    let mut rsi_values = Vec::new();

    // 1. 计算初始 14 周期总涨幅和跌幅 (15个价格点)
    for i in 1..=PERIOD {
        let change = prices[i].close - prices[i - 1].close;
        if change > 0.0 {
            gains += change;
        } else {
            losses += -change;
        }
    }

    let mut avg_gain = gains / PERIOD as f64;
    let mut avg_loss = losses / PERIOD as f64;

    // 计算并存储第一个 RSI
    if avg_loss == 0.0 {
        // 根据惯例，如果avg_loss为0，RS为无限大，RSI为100
        rsi_values.push(100.0);
    } else {
        let rs = avg_gain / avg_loss;
        let rsi = 100.0 - (100.0 / (1.0 + rs));
        rsi_values.push(rsi);
    }

    // 2. 从第 15 个价格点开始，使用平滑平均值进行迭代计算
    for i in (PERIOD + 1)..prices.len() {
        let change = prices[i].close - prices[i - 1].close;
        let current_gain = change.max(0.0);
        let current_loss = (-change).max(0.0);

        // 使用平滑公式 (类似于 EMA 的平滑方式)
        avg_gain = (avg_gain * (PERIOD as f64 - 1.0) + current_gain) / PERIOD as f64;
        avg_loss = (avg_loss * (PERIOD as f64 - 1.0) + current_loss) / PERIOD as f64;

        if avg_loss == 0.0 {
            rsi_values.push(100.0);
        } else {
            let rs = avg_gain / avg_loss;
            let rsi = 100.0 - (100.0 / (1.0 + rs));
            rsi_values.push(rsi);
        }
    }

    Ok(rsi_values)
}

pub async fn calculate_daily_rate() -> Result<(), Box<dyn Error>> {
    let prices = load_history_data("TQQQ.2024-2025json.json").await?;
    let mut total_open_high_rate = 0.;
    let mut total_open_low_rate = 0.;
    for i in 0..prices.len() {
        let price = &prices[i];
        let open_high_rate = (price.high - price.open) / price.open;
        let open_low_rate = (price.low - price.open) / price.open;
        total_open_high_rate += open_high_rate;
        total_open_low_rate += open_low_rate;
    }
    let avg_open_high_rate = total_open_high_rate / prices.len() as f64;
    let avg_open_low_rate = total_open_low_rate / prices.len() as f64;
    println!("avg_open_high_rate:{}", avg_open_high_rate);
    println!("avg_open_low_rate:{}", avg_open_low_rate);

    Ok(())
}
