function getFileNameFromPath(path) {
    // 使用正则替换路径中的反斜杠
    path = path.replace(/\\/g, '/');
    const parts = path.split('/');
    return parts[parts.length - 1];
}
function getFolderPath(filePath) {
    // 替换反斜杠为斜杠（可选）
    filePath = filePath.replace(/\\/g, '/');
    const parts = filePath.split('/');
    parts.pop(); // 移除最后一个元素（文件名）
    return parts.join('/'); // 重新组合为文件夹路径
}
export {getFolderPath}
export default getFileNameFromPath;