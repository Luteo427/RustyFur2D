# OpenCVHelper

[Все модули](README.md)

## `` OpenCVBlueprintFunctionLibrary:OpenCVArucoDetectMarkers ``

Обнаруживает все маркеры ArUco в предоставленном изображении

@param InRenderTarget: изображение на входе, в котором нужно искать маркеры
@param InDictionary: какой словарь маркеров ArUco использовать для обнаружения
@param InDictionarySize: размер словаря маркеров ArUco
@param bDebugDrawMarkers: если true, выводит Texture2D, отображающую информацию об отладке обнаруженного маркера, поверх изображения на входе
@param bEstimatePose: если true, возвращает трёхмерную позу для каждого маркера относительно положения камеры
@param InMarkerLengthInMeters: длина в метрах одной стороны физического маркера (необходима, если для bEstimatePose установлено значение true)
@param InCameraCalibrationParameters: параметры искажения объектива для входящего изображения (необходимы, если для bEstimatePose установлено значение true)
@param OutDebugTexture: выводит изображение отладки (необходимо, если для bDebugDrawMarkers установлено значение true)
@param OutDetectedMarkers: выводит массив маркеров, обнаруженных на изображении на входе
@return: возвращает общее количество маркеров, обнаруженных на изображении на входе

`` /Script/OpenCVHelper.OpenCVBlueprintFunctionLibrary:OpenCVArucoDetectMarkers ``

## `` OpenCVBlueprintFunctionLibrary:OpenCVChessboardDetectCorners ``

Обнаруживает в представленном изображении шахматную доску для калибровки камеры

@param InRenderTarget Входящее изображение, на котором следует искать шахматную доску
@param InPatternSize Количество внутренних углов на физической шахматной доске (строки, столбцы)
@param bDebugDrawCorners Если true, выводится Texture2D, показывающая информацию об обнаруженном угле, наложенную поверх входящего изображения.
@param OutDebugTexture Выходное отладочное изображение (требуется, если bDebugDrawCorners имеет значение true)
@param OutDetectedCorners Выходной массив углов, обнаруженных на входящем изображении.
@return Общее количество углов, обнаруженное на входящем изображении

`` /Script/OpenCVHelper.OpenCVBlueprintFunctionLibrary:OpenCVChessboardDetectCorners ``

