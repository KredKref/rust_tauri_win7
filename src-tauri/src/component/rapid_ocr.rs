//! @Author: DengLibin
//! @Date: Create in 2024-09-14 13:54:37
//! @Description:

use std::{
    error::Error,
    ffi::{c_char, c_float, c_int, c_void, CStr},
    sync::atomic::{AtomicPtr, Ordering},
};
use rust_common::file_util;



use super::rust_c;

//常量
const DET_MODEL: &str = "assets/models/ch_PP-OCRv3_det_infer.onnx\0";
const CLS_MODEL: &str = "assets/models/ch_ppocr_mobile_v2.0_cls_infer.onnx\0";
const REC_MODEL: &str = "assets/models/ch_PP-OCRv3_rec_infer.onnx\0";


const KEY_FILE: &str = "assets/models/ppocr_keys_v1.txt\0";

const THREAD_NUM: i32 = 3;

const DEFAULT_IMG_PATH: &str = "assets/images/\0";

const DEFAULT_IMG_NAME: &str = "1.jpg\0";

#[repr(C)]
pub struct OcrParam {
    padding: c_int,
    max_side_len: c_int,
    box_score_thresh: c_float,
    box_thresh: c_float,
    un_clip_ratio: c_float,
    do_angle: c_int,   // 1 means do
    most_angle: c_int, // 1 means true
}

#[link(name = "RapidOcrOnnx")]
extern "C" {
    /// @Author: DengLibin
    /// @Date: Create in 2024-09-14 14:19:34
    /// @Description: 初始化引擎
    pub fn OcrInit(
        szDetModel: *const c_char,
        szClsModel: *const c_char,
        szRecModel: *const c_char,
        szKeyPath: *const c_char,
        nThreads: c_int,
    ) -> *const c_void;

    /// @Author: DengLibin
    /// @Date: Create in 2024-09-14 14:25:40
    /// @Description: 预测
    pub fn OcrDetect(
        handle: *const c_void,
        imgPath: *const c_char,
        imgName: *const c_char,
        pParam: *mut OcrParam,
    ) -> c_char;

    /// @Author: DengLibin
    /// @Date: Create in 2024-09-14 14:27:21
    /// @Description: 结果长度
    pub fn OcrGetLen(handle: *const c_void) -> c_int;

    /// @Author: DengLibin
    /// @Date: Create in 2024-09-14 14:28:42
    /// @Description: 获取结果
    pub fn OcrGetResult(handle: *const c_void, szBuf: *mut c_char, nLen: c_int) -> c_char;

    /// @Author: DengLibin
    /// @Date: Create in 2024-09-14 14:52:41
    /// @Description: 销毁
    pub fn OcrDestroy(handle: *const c_void) -> c_void;
}

pub struct RapidOcr {
    ocr_handle: AtomicPtr<c_void>, //ocr 句柄
}
///@Author: DengLibin
///@Date: Create in 2025-03-09 21:41:22
///@Description: 实现drop，关闭引擎
impl Drop for RapidOcr {
    fn drop(&mut self) {
        self.close();
    }
}
impl RapidOcr {
    ///@Author: DengLibin
    ///@Date: Create in 2025-03-09 20:54:32
    ///@Description: 新建实例 初始化ocr引擎
    pub fn new() -> Result<Self, Box<dyn Error>> {
        //检测模型文件
        check_model_files()?;

        let handle = init_ocr_engine()?;

        let ocr = RapidOcr {
            ocr_handle: AtomicPtr::new(handle as *mut c_void),
        };
        Ok(ocr)
    }
    /// @Author: DengLibin
    /// @Date: Create in 2025-03-13 14:24:10
    /// @Description: 获取句柄
    fn get_handle(&self) -> *const c_void {
        //拷贝一份指针
        self.ocr_handle.load(Ordering::SeqCst)
    }
    ///@Author: DengLibin
    ///@Date: Create in 2025-03-09 21:35:19
    ///@Description: 关闭 ocr引擎
    fn close(&self) {
        //swap() 方法确保 关闭时不会有并发问题
        let ptr = self.ocr_handle.swap(std::ptr::null_mut(), Ordering::SeqCst);
        if !ptr.is_null() {
            unsafe { OcrDestroy(ptr) }; // 调用 C API 释放句柄
        }
    }

    ///@Author: DengLibin
    ///@Date: Create in 2025-03-09 21:10:05
    ///@Description: 执行ocr 不保证线程安全
    pub fn do_ocr(&self, img_path: &str) -> Result<String, Box<dyn Error>> {
        //参数对象
        let mut ocr_param = OcrParam {
            padding: 0,
            max_side_len: 0,
            box_score_thresh: 0.0,
            box_thresh: 0.0,
            un_clip_ratio: 0.0,
            do_angle: 0,
            most_angle: 0,
        };

        let engin_handle = self.get_handle();

        let mut parent_dir = file_util::get_file_parent_str(img_path).unwrap_or_default();
        if parent_dir.is_empty() {
            parent_dir.push_str("\0");
        } else {
            parent_dir.push_str("/\0");
        }

        let mut file_name = file_util::get_file_name_str(img_path).unwrap_or_default();
        file_name.push('\0');

        let text = unsafe {
            let default_img_path =
                CStr::from_bytes_with_nul(parent_dir.as_bytes())?.as_ptr() as *const c_char;
            let default_img_name =
                CStr::from_bytes_with_nul(file_name.as_bytes())?.as_ptr() as *const c_char;
            let r = OcrDetect(
                engin_handle,
                default_img_path,
                default_img_name,
                &mut ocr_param,
            );
            if r == 0 {
                log::error!("ocr预测失败");
                "".into()
            } else {
                let n_len = OcrGetLen(engin_handle);
                //分配缓冲区
                let mut buf: Vec<c_char> = Vec::with_capacity(n_len as usize);
                let buf_ptr = buf.as_mut_ptr();

                //获取结果
                let r = OcrGetResult(engin_handle, buf_ptr, n_len);
                if r == 0 {
                    log::error!("ocr获取结果失败");
                    "".into()
                } else {
                    let char_p = buf.as_ptr();
                    let result = rust_c::c_p_char2_string(char_p);
                    if let Some(s) = result {
                        s
                    } else {
                        "".into()
                    }
                }
            }
        };
        Ok(text)
    }
}

///@Author: DengLibin
///@Date: Create in 2025-03-09 20:57:20
///@Description: 检查模型文件是否存在
fn check_model_files() -> Result<(), Box<dyn Error>> {
    let b = file_util::exist(&DET_MODEL[..DET_MODEL.len() - 1]);
    if !b {
        return Result::Err(anyhow::anyhow!("{}模型文件不存在", DET_MODEL).into());
    }
    let b = file_util::exist(&CLS_MODEL[..CLS_MODEL.len() - 1]);
    if !b {
        return Result::Err(anyhow::anyhow!("{}模型文件不存在", CLS_MODEL).into());
    }
    let b = file_util::exist(&REC_MODEL[..REC_MODEL.len() - 1]);
    if !b {
        return Result::Err(anyhow::anyhow!("{}模型文件不存在", REC_MODEL).into());
    }
    let b = file_util::exist(&KEY_FILE[..KEY_FILE.len() - 1]);
    if !b {
        return Result::Err(anyhow::anyhow!("{}字典文件不存在", KEY_FILE).into());
    }
    Ok(())
}

///@Author: DengLibin
///@Date: Create in 2025-03-09 21:06:37
///@Description:
fn init_ocr_engine() -> Result<*const c_void, Box<dyn Error>> {
    let det_model = DET_MODEL.as_ptr() as *const c_char;
    let cls_model = CStr::from_bytes_with_nul(CLS_MODEL.as_bytes())?.as_ptr() as *const c_char;
    let rec_model = CStr::from_bytes_with_nul(REC_MODEL.as_bytes())?.as_ptr() as *const c_char;
    let key_file = CStr::from_bytes_with_nul(KEY_FILE.as_bytes())?.as_ptr() as *const c_char;
    log::info!("初始化ocr引擎");

    let handle = unsafe {
        //初始化引擎
        let handle = OcrInit(det_model, cls_model, rec_model, key_file, THREAD_NUM);
        handle
    };
    log::info!("初始化ocr引擎成功");
    Ok(handle)
}

///@Author: DengLibin
///@Date: Create in 2025-03-09 20:50:05
///@Description: 示例
pub fn ocr_demo() {
    let det_model = DET_MODEL.as_ptr() as *const c_char;
    let cls_model = CStr::from_bytes_with_nul(CLS_MODEL.as_bytes())
        .unwrap()
        .as_ptr() as *const c_char;
    let rec_model = CStr::from_bytes_with_nul(REC_MODEL.as_bytes())
        .unwrap()
        .as_ptr() as *const c_char;
    let key_file = CStr::from_bytes_with_nul(KEY_FILE.as_bytes())
        .unwrap()
        .as_ptr() as *const c_char;
    println!("初始化ocr引擎");

    unsafe {
        //初始化引擎
        let handle = OcrInit(det_model, cls_model, rec_model, key_file, THREAD_NUM);
        if handle as c_char == 0 {
            println!("初始化ocr引擎失败");
            return;
        }
        println!("初始化ocr引擎成功");

        //参数对象
        let mut ocr_param = OcrParam {
            padding: 0,
            max_side_len: 0,
            box_score_thresh: 0.0,
            box_thresh: 0.0,
            un_clip_ratio: 0.0,
            do_angle: 0,
            most_angle: 0,
        };

        let default_img_path = CStr::from_bytes_with_nul(DEFAULT_IMG_PATH.as_bytes())
            .unwrap()
            .as_ptr() as *const c_char;
        let default_img_name = CStr::from_bytes_with_nul(DEFAULT_IMG_NAME.as_bytes())
            .unwrap()
            .as_ptr() as *const c_char;
        let r = OcrDetect(handle, default_img_path, default_img_name, &mut ocr_param);
        if r == 0 {
            println!("ocr预测失败");
        } else {
            println!("ocr预测成功");
            let n_len = OcrGetLen(handle);
            //分配缓冲区
            let mut buf: Vec<c_char> = Vec::with_capacity(n_len as usize);
            let buf_ptr = buf.as_mut_ptr();

            //获取结果
            let r = OcrGetResult(handle, buf_ptr, n_len);
            if r == 0 {
                println!("ocr获取结果失败");
            } else {
                let char_p = buf.as_ptr();
                let result = rust_c::c_p_char2_string(char_p);
                if let Some(s) = result {
                    println!("ocr结果:\n{}", s);
                }
            }
        }

        //销毁
        OcrDestroy(handle);
    }
}
