# Записи 854001–855000

[По модулям](README.md) · [Предыдущий том](symbols-0854.md) · [Следующий том](symbols-0856.md)

<a id="sym-854001"></a>

## ULensFile::GetSTMapPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 147 · prototype

```
UE_API TArray<FSTMapPointInfo> ULensFile::GetSTMapPoints() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853243)

Комментарий исходника

```
Gets all ST Map points struct with focus, zoom and info
```

<a id="sym-854002"></a>

## ULensFile::GetImageCenterPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 151 · prototype

```
UE_API TArray<FImageCenterPointInfo> ULensFile::GetImageCenterPoints() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853244)

Комментарий исходника

```
Gets all Image Center points struct with focus, zoom and info
```

<a id="sym-854003"></a>

## ULensFile::GetNodalOffsetPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 155 · prototype

```
UE_API TArray<FNodalOffsetPointInfo> ULensFile::GetNodalOffsetPoints() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853245)

Комментарий исходника

```
Gets all Nodal Offset points struct with focus, zoom and info
```

<a id="sym-854004"></a>

## ULensFile::GetDistortionPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 159 · prototype

```
UE_API bool ULensFile::GetDistortionPoint(float InFocus,float InZoom,FDistortionInfo & OutDistortionInfo) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853246)

Комментарий исходника

```
Gets a Distortion point by given focus and zoom, if point does not exists returns false
```

<a id="sym-854005"></a>

## ULensFile::GetFocalLengthPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 163 · prototype

```
UE_API bool ULensFile::GetFocalLengthPoint(float InFocus,float InZoom,FFocalLengthInfo & OutFocalLengthInfo) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853247)

Комментарий исходника

```
Gets a Focal Length point by given focus and zoom, if point does not exists returns false
```

<a id="sym-854006"></a>

## ULensFile::GetImageCenterPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 167 · prototype

```
UE_API bool ULensFile::GetImageCenterPoint(float InFocus,float InZoom,FImageCenterInfo & OutImageCenterInfo) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853248)

Комментарий исходника

```
Gets a Image Center point by given focus and zoom, if point does not exists returns false
```

<a id="sym-854007"></a>

## ULensFile::GetNodalOffsetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 171 · prototype

```
UE_API bool ULensFile::GetNodalOffsetPoint(float InFocus,float InZoom,FNodalPointOffset & OutNodalPointOffset) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853249)

Комментарий исходника

```
Gets a Nodal Offset point by given focus and zoom, if point does not exists returns false
```

<a id="sym-854008"></a>

## ULensFile::GetSTMapPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 175 · prototype

```
UE_API bool ULensFile::GetSTMapPoint(float InFocus,float InZoom,FSTMapInfo & OutSTMapInfo) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853250)

Комментарий исходника

```
Gets a ST Map point by given focus and zoom, if point does not exists returns false
```

<a id="sym-854009"></a>

## ULensFile::AddDistortionPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 179 · prototype

```
UE_API void ULensFile::AddDistortionPoint(float NewFocus,float NewZoom,const FDistortionInfo & NewPoint,const FFocalLengthInfo & NewFocalLength)
```

[Разбор связанной реализации](symbols-0854.md#sym-853251)

Комментарий исходника

```
Adds a distortion point in our map. If a point already exist at the location, it is updated
```

<a id="sym-854010"></a>

## ULensFile::AddFocalLengthPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 183 · prototype

```
UE_API void ULensFile::AddFocalLengthPoint(float NewFocus,float NewZoom,const FFocalLengthInfo & NewFocalLength)
```

[Разбор связанной реализации](symbols-0854.md#sym-853252)

Комментарий исходника

```
Adds a focal length point in our map. If a point already exist at the location, it is updated
```

<a id="sym-854011"></a>

## ULensFile::AddImageCenterPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 187 · prototype

```
UE_API void ULensFile::AddImageCenterPoint(float NewFocus,float NewZoom,const FImageCenterInfo & NewPoint)
```

[Разбор связанной реализации](symbols-0854.md#sym-853253)

Комментарий исходника

```
Adds an ImageCenter point in our map. If a point already exist at the location, it is updated
```

<a id="sym-854012"></a>

## ULensFile::AddNodalOffsetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 191 · prototype

```
UE_API void ULensFile::AddNodalOffsetPoint(float NewFocus,float NewZoom,const FNodalPointOffset & NewPoint)
```

[Разбор связанной реализации](symbols-0854.md#sym-853254)

Комментарий исходника

```
Adds an NodalOffset point in our map. If a point already exist at the location, it is updated
```

<a id="sym-854013"></a>

## ULensFile::AddSTMapPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 195 · prototype

```
UE_API void ULensFile::AddSTMapPoint(float NewFocus,float NewZoom,const FSTMapInfo & NewPoint)
```

[Разбор связанной реализации](symbols-0854.md#sym-853255)

Комментарий исходника

```
Adds an STMap point in our map. If a point already exist at the location, it is updated
```

<a id="sym-854014"></a>

## ULensFile::RemoveFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 199 · prototype

```
UE_API void ULensFile::RemoveFocusPoint(ELensDataCategory InDataCategory,float InFocus)
```

[Разбор связанной реализации](symbols-0854.md#sym-853256)

Комментарий исходника

```
Removes a focus point
```

<a id="sym-854015"></a>

## ULensFile::HasFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 203 · prototype

```
UE_API bool ULensFile::HasFocusPoint(ELensDataCategory InDataCategory,float InFocus) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853257)

Комментарий исходника

```
Checks to see if there is a focal point for the specified focus in the data category
```

<a id="sym-854016"></a>

## ULensFile::ChangeFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 207 · prototype

```
UE_API void ULensFile::ChangeFocusPoint(ELensDataCategory InDataCategory,float InExistingFocus,float InNewFocus)
```

[Разбор связанной реализации](symbols-0854.md#sym-853258)

Комментарий исходника

```
Changes the value of a focus point
```

<a id="sym-854017"></a>

## ULensFile::MergeFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 211 · prototype

```
UE_API void ULensFile::MergeFocusPoint(ELensDataCategory InDataCategory,float InSrcFocus,float InDestFocus,bool bReplaceExistingZoomPoints)
```

[Разбор связанной реализации](symbols-0854.md#sym-853259)

Комментарий исходника

```
Merges the contents of one focus point into another focus point
```

<a id="sym-854018"></a>

## ULensFile::RemoveZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 215 · prototype

```
UE_API void ULensFile::RemoveZoomPoint(ELensDataCategory InDataCategory,float InFocus,float InZoom)
```

[Разбор связанной реализации](symbols-0854.md#sym-853260)

Комментарий исходника

```
Removes a zoom point
```

<a id="sym-854019"></a>

## ULensFile::HasZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 219 · prototype

```
UE_API bool ULensFile::HasZoomPoint(ELensDataCategory InDataCategory,float InFocus,float InZoom)
```

[Разбор связанной реализации](symbols-0854.md#sym-853261)

Комментарий исходника

```
Removes a zoom point
```

<a id="sym-854020"></a>

## ULensFile::ChangeZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 223 · prototype

```
UE_API void ULensFile::ChangeZoomPoint(ELensDataCategory InDataCategory,float InFocus,float InExistingZoom,float InNewZoom)
```

[Разбор связанной реализации](symbols-0854.md#sym-853262)

Комментарий исходника

```
Changes the value of a zoom point
```

<a id="sym-854021"></a>

## ULensFile::ClearAll

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 227 · prototype

```
UE_API void ULensFile::ClearAll()
```

[Разбор связанной реализации](symbols-0854.md#sym-853263)

Комментарий исходника

```
Removes all points of all tables
```

<a id="sym-854022"></a>

## ULensFile::ClearData

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 231 · prototype

```
UE_API void ULensFile::ClearData(ELensDataCategory InDataCategory)
```

[Разбор связанной реализации](symbols-0854.md#sym-853264)

Комментарий исходника

```
Removes table associated to data category
```

<a id="sym-854023"></a>

## ULensFile::HasSamples

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 235 · prototype

```
UE_API bool ULensFile::HasSamples(ELensDataCategory InDataCategory) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853265)

Комментарий исходника

```
Returns whether a category has data samples
```

<a id="sym-854024"></a>

## ULensFile::GetTotalPointNum

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 239 · prototype

```
UE_API int32 ULensFile::GetTotalPointNum(ELensDataCategory InDataCategory) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853266)

Комментарий исходника

```
Returns total number of the points for given category
```

<a id="sym-854025"></a>

## ULensFile::GetDataTable

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 242 · prototype

```
UE_API const FBaseLensTable * ULensFile::GetDataTable(ELensDataCategory InDataCategory) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853267)

Комментарий исходника

```
Get data table reference based on given category
```

<a id="sym-854026"></a>

## ULensFile::GetDataTable

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 245 · prototype

```
UE_API FBaseLensTable * ULensFile::GetDataTable(ELensDataCategory InDataCategory)
```

[Разбор связанной реализации](symbols-0854.md#sym-853268)

Комментарий исходника

```
Get data table reference based on given category
```

<a id="sym-854027"></a>

## ULensFile::OnLensFileModelChanged

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 248 · function

```
FOnLensFileModelChanged & ULensFile::OnLensFileModelChanged()
```

Границы Ctags · строки 248–248

```
248 Возвращает OnLensFileModelChangedDelegate
```

<a id="sym-854028"></a>

## ULensFile::GetBlendState

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 251 · prototype

```
UE_API void ULensFile::GetBlendState(float InFocus,float InZoom,FVector2D InFilmback,FDisplacementMapBlendingParams & OutBlendState)
```

[Разбор связанной реализации](symbols-0854.md#sym-853228)

Комментарий исходника

```
Returns the distortion state and blend paramters for input focus and zoom
```

<a id="sym-854029"></a>

## ULensFile::UpdateDerivedData

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 255 · prototype

```
UE_API void ULensFile::UpdateDerivedData()
```

[Разбор связанной реализации](symbols-0854.md#sym-853273)

Комментарий исходника

```
Updates derived data entries to make sure it matches what is assigned in map points based on data mode
```

<a id="sym-854030"></a>

## ULensFile::CreateIntermediateDisplacementMaps

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 258 · prototype

```
UE_API void ULensFile::CreateIntermediateDisplacementMaps(const FIntPoint DisplacementMapResolution)
```

[Разбор связанной реализации](symbols-0854.md#sym-853274)

Комментарий исходника

```
Create the intermediate displacement maps needed to do map blending to get final distortion/undistortion maps
```

<a id="sym-854031"></a>

## ULensFile::ComputeOverscan

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 261 · prototype

```
UE_API float ULensFile::ComputeOverscan(const FDistortionData & DerivedData,FVector2D PrincipalPoint) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853226)

Комментарий исходника

```
Returns the overscan factor based on distorted UV and image center
```

<a id="sym-854032"></a>

## ULensFile::SetupNoDistortionOutput

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 264 · prototype

```
UE_API void ULensFile::SetupNoDistortionOutput(ULensDistortionModelHandlerBase * LensHandler) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853227)

Комментарий исходника

```
Clears output displacement map on LensHandler to have no distortion and setup distortion data to match that
```

<a id="sym-854033"></a>

## ULensFile::EvaluateDistortionForParameters

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 267 · prototype

```
UE_API bool ULensFile::EvaluateDistortionForParameters(float InFocus,float InZoom,FVector2D InFilmback,ULensDistortionModelHandlerBase * LensHandler) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853229)

Комментарий исходника

```
Evaluates distortion based on InFocus and InZoom using parameters
```

<a id="sym-854034"></a>

## ULensFile::EvaluateDistortionForSTMaps

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 270 · prototype

```
UE_API bool ULensFile::EvaluateDistortionForSTMaps(float InFocus,float InZoom,FVector2D InFilmback,ULensDistortionModelHandlerBase * LensHandler) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853232)

Комментарий исходника

```
Evaluates distortion based on InFocus and InZoom using STMaps
```

<a id="sym-854035"></a>

## ULensFile::BuildLensTableFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 274 · prototype

```
UE_API void ULensFile::BuildLensTableFocusCurves()
```

[Разбор связанной реализации](symbols-0854.md#sym-853276)

Комментарий исходника

```
Builds the lens table focus curves to match the existing data in the tables
```

<a id="sym-854036"></a>

## FLensFilePicker::GetLensFile

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 372 · prototype

```
UE_API ULensFile * FLensFilePicker::GetLensFile() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853275)

Комментарий исходника

```
Get the proper lens whether it's the default one or the picked one
```

<a id="sym-854037"></a>

## FLensFileEvalData::FLensFileEvalData

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 409 · function

```
FLensFileEvalData::FLensFileEvalData()
```

Передаёт управление Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 409–412

```
411 Вызывает Invalidate()
```

<a id="sym-854038"></a>

## FLensFileEvalData::Invalidate

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 453 · function

```
void FLensFileEvalData::Invalidate()
```

AST · строки 453–466

```
455 Записывает в LensFile значение nullptr
457 Записывает в Input.Focus значение 0.0f
458 Записывает в Input.Iris значение 0.0f
459 Записывает в Input.Zoom значение 0.0f
461 Записывает в Distortion.Filmback значение FVector2D(0)
463 Записывает в Camera.UniqueId значение INDEX_NONE
464 Записывает в Distortion.bWasEvaluated значение false
465 Записывает в NodalOffset.bWasApplied значение false
```

<a id="sym-854039"></a>

## FLensFileObjectVersion::FLensFileObjectVersion

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFileObjectVersion.h, строка 23 · prototype

```
FLensFileObjectVersion::FLensFileObjectVersion()
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-854040"></a>

## FDisplacementMapBlendPatchCorner::FDisplacementMapBlendPatchCorner

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFileRendering.h, строка 25 · function

```
FDisplacementMapBlendPatchCorner::FDisplacementMapBlendPatchCorner(float InX,float InY,float InTangentX,float InTangentY)
```

AST · строки 25–30

```
26 Инициализирует — : X(InX) , Y(InY) , TangentX(InTangentX) , TangentY(InTangentY)
30 Пустое тело функции.
```

<a id="sym-854041"></a>

## FDisplacementMapBlendPatchCorner::FDisplacementMapBlendPatchCorner

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFileRendering.h, строка 32 · function

```
FDisplacementMapBlendPatchCorner::FDisplacementMapBlendPatchCorner()
```

AST · строки 32–34

```
33 Инициализирует — : FDisplacementMapBlendPatchCorner(0.0f, 0.0f, 0.0f, 0.0f)
34 Пустое тело функции.
```

<a id="sym-854042"></a>

## FDisplacementMapBlendPatchCorner::ToVector

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFileRendering.h, строка 37 · function

```
FVector4f FDisplacementMapBlendPatchCorner::ToVector() const
```

Возвращает результат FVector4f с аргументами X, Y, TangentX, TangentY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает FVector4f(X, Y, TangentX, TangentY)
```

<a id="sym-854043"></a>

## LensFileRendering::ClearDisplacementMap

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFileRendering.h, строка 78 · prototype

```
void LensFileRendering::ClearDisplacementMap(UTextureRenderTarget2D * OutRenderTarget)
```

[Разбор связанной реализации](symbols-0854.md#sym-853280)

Комментарий исходника

```
Clears the given render target. Useful when no distortion can be applied and the RT has to be resetted
```

<a id="sym-854044"></a>

## LensFileRendering::DrawBlendedDisplacementMap

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFileRendering.h, строка 84 · prototype

```
bool LensFileRendering::DrawBlendedDisplacementMap(UTextureRenderTarget2D * OutRenderTarget,const FDisplacementMapBlendingParams & BlendParams,UTextureRenderTarget2D * SourceTextureOne,UTextureRenderTarget2D * SourceTextureTwo=nullptr,UTextureRenderTarget2D * SourceTextureThree=nullptr,UTextureRenderTarget2D * SourceTextureFour=nullptr)
```

[Разбор связанной реализации](symbols-0854.md#sym-853282)

Комментарий исходника

```
Draws the blended result of displacement map from input textures based on blend parameters
One texture is always needed to do a passthrough. Up to four textures can be blended using bilinear
```

<a id="sym-854045"></a>

## UAnamorphicLensModel::GetParameterStruct

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Models/AnamorphicLensModel.h, строка 89 · prototype

```
UE_API UScriptStruct * UAnamorphicLensModel::GetParameterStruct() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853330)

Комментарий исходника

```
~ Begin ULensModel interface
```

<a id="sym-854046"></a>

## UAnamorphicLensModel::GetModelName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Models/AnamorphicLensModel.h, строка 90 · prototype

```
UE_API FName UAnamorphicLensModel::GetModelName() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853331)

<a id="sym-854047"></a>

## UAnamorphicLensModel::GetShortModelName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Models/AnamorphicLensModel.h, строка 91 · prototype

```
UE_API FName UAnamorphicLensModel::GetShortModelName() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853332)

<a id="sym-854048"></a>

## UBrownConradyDULensModel::GetParameterStruct

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Models/BrownConradyDULensModel.h, строка 24 · prototype

```
UE_API UScriptStruct * UBrownConradyDULensModel::GetParameterStruct() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853333)

Комментарий исходника

```
~ Begin ULensModel interface
```

<a id="sym-854049"></a>

## UBrownConradyDULensModel::GetModelName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Models/BrownConradyDULensModel.h, строка 25 · prototype

```
UE_API FName UBrownConradyDULensModel::GetModelName() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853334)

<a id="sym-854050"></a>

## UBrownConradyDULensModel::GetShortModelName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Models/BrownConradyDULensModel.h, строка 26 · prototype

```
UE_API FName UBrownConradyDULensModel::GetShortModelName() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853335)

<a id="sym-854051"></a>

## UBrownConradyUDLensModel::GetParameterStruct

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Models/BrownConradyUDLensModel.h, строка 65 · prototype

```
UE_API UScriptStruct * UBrownConradyUDLensModel::GetParameterStruct() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853336)

Комментарий исходника

```
~ Begin ULensModel interface
```

<a id="sym-854052"></a>

## UBrownConradyUDLensModel::GetModelName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Models/BrownConradyUDLensModel.h, строка 66 · prototype

```
UE_API FName UBrownConradyUDLensModel::GetModelName() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853337)

<a id="sym-854053"></a>

## UBrownConradyUDLensModel::GetShortModelName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Models/BrownConradyUDLensModel.h, строка 67 · prototype

```
UE_API FName UBrownConradyUDLensModel::GetShortModelName() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853338)

<a id="sym-854054"></a>

## ULensModel::GetModelName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Models/LensModel.h, строка 27 · prototype

```
FName ULensModel::GetModelName() const
```

Явное объявление · строки 27–27

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-854055"></a>

## ULensModel::GetShortModelName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Models/LensModel.h, строка 30 · prototype

```
FName ULensModel::GetShortModelName() const
```

Явное объявление · строки 30–30

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-854056"></a>

## ULensModel::GetParameterStruct

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Models/LensModel.h, строка 33 · prototype

```
UScriptStruct * ULensModel::GetParameterStruct() const
```

Явное объявление · строки 33–33

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-854057"></a>

## ULensModel::GetDefaultParameterArray

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Models/LensModel.h, строка 36 · prototype

```
UE_API void ULensModel::GetDefaultParameterArray(TArray<float> & OutParameterValues) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853341)

Комментарий исходника

```
Returns an array of floats representing the default values of each property in the parameter struct
```

<a id="sym-854058"></a>

## ULensModel::GetParameterDisplayNames

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Models/LensModel.h, строка 40 · prototype

```
UE_API TArray<FText> ULensModel::GetParameterDisplayNames() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853340)

Комментарий исходника

```
Get the names of each float parameters supported by this model
```

<a id="sym-854059"></a>

## ULensModel::GetNumParameters

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Models/LensModel.h, строка 44 · prototype

```
UE_API uint32 ULensModel::GetNumParameters() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853342)

Комментарий исходника

```
Get the number of float fields in the parameter struct supported by this model
```

<a id="sym-854060"></a>

## ULensModel::ToArray

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Models/LensModel.h, строка 51 · function

```
void ULensModel::ToArray(const StructType & SrcData,TArray<float> & DstArray) const
```

AST · строки 51–54

```
53 Вызывает ToArray_Internal(StructType::StaticStruct(), &SrcData, DstArray)
```

<a id="sym-854061"></a>

## ULensModel::ToArray

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Models/LensModel.h, строка 60 · function

```
void ULensModel::ToArray(const FStructOnScope & SrcData,TArray<float> & DstArray) const
```

AST · строки 60–63

```
62 Вызывает ToArray_Internal(static_cast<const UScriptStruct*>(SrcData.GetStruct()), reinterpret_cast<const void*>(SrcData.GetStructMemory()), DstArray)
```

<a id="sym-854062"></a>

## ULensModel::FromArray

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Models/LensModel.h, строка 70 · function

```
void ULensModel::FromArray(const TArray<float> & SrcArray,StructType & DstData)
```

AST · строки 70–73

```
72 Вызывает FromArray_Internal(StructType::StaticStruct(), SrcArray, &DstData)
```

<a id="sym-854063"></a>

## ULensModel::GetHandlerClass

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Models/LensModel.h, строка 76 · prototype

```
UE_API TSubclassOf<ULensDistortionModelHandlerBase> ULensModel::GetHandlerClass(TSubclassOf<ULensModel> LensModel)
```

[Разбор связанной реализации](symbols-0854.md#sym-853343)

Комментарий исходника

```
Returns the first handler that supports the given LensModel
```

<a id="sym-854064"></a>

## ULensModel::ToArray_Internal

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Models/LensModel.h, строка 80 · prototype

```
UE_API void ULensModel::ToArray_Internal(const UScriptStruct * TypeStruct,const void * SrcData,TArray<float> & DstArray) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853344)

Комментарий исходника

```
Internal implementation of ToArray. See declaration of public template method.
```

<a id="sym-854065"></a>

## ULensModel::FromArray_Internal

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Models/LensModel.h, строка 83 · prototype

```
UE_API void ULensModel::FromArray_Internal(UScriptStruct * TypeStruct,const TArray<float> & SrcArray,void * DstData)
```

[Разбор связанной реализации](symbols-0854.md#sym-853345)

Комментарий исходника

```
Internal implementation of FromArray. See declaration of public template method.
```

<a id="sym-854066"></a>

## USphericalLensModel::GetParameterStruct

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Models/SphericalLensModel.h, строка 54 · prototype

```
UE_API UScriptStruct * USphericalLensModel::GetParameterStruct() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853346)

Комментарий исходника

```
~ Begin ULensModel interface
```

<a id="sym-854067"></a>

## USphericalLensModel::GetModelName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Models/SphericalLensModel.h, строка 55 · prototype

```
UE_API FName USphericalLensModel::GetModelName() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853347)

<a id="sym-854068"></a>

## USphericalLensModel::GetShortModelName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Models/SphericalLensModel.h, строка 56 · prototype

```
UE_API FName USphericalLensModel::GetShortModelName() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853348)

<a id="sym-854069"></a>

## OverlayRendering::DrawCrosshairOverlay

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/OverlayRendering.h, строка 31 · prototype

```
bool OverlayRendering::DrawCrosshairOverlay(UTextureRenderTarget2D * OutRenderTarget,const FCrosshairOverlayParams & CrosshairParams)
```

[Разбор связанной реализации](symbols-0854.md#sym-853351)

Комментарий исходника

```
Draws a crosshair overlay to the output render target
```

<a id="sym-854070"></a>

## USphericalLensDistortionModelHandler::InitializeHandler

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/SphericalLensDistortionModelHandler.h, строка 21 · prototype

```
UE_API void USphericalLensDistortionModelHandler::InitializeHandler()
```

[Разбор связанной реализации](symbols-0854.md#sym-853356)

Комментарий исходника

```
~ Begin ULensDistortionModelHandlerBase interface
```

<a id="sym-854071"></a>

## USphericalLensDistortionModelHandler::ComputeDistortedUV

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/SphericalLensDistortionModelHandler.h, строка 22 · prototype

```
UE_API FVector2D USphericalLensDistortionModelHandler::ComputeDistortedUV(const FVector2D & InScreenUV) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853357)

<a id="sym-854072"></a>

## USphericalLensDistortionModelHandler::ComputeUndistortedUV

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/SphericalLensDistortionModelHandler.h, строка 23 · prototype

```
UE_API FVector2D USphericalLensDistortionModelHandler::ComputeUndistortedUV(const FVector2D & InScreenUV) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853358)

<a id="sym-854073"></a>

## USphericalLensDistortionModelHandler::InitDistortionMaterials

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/SphericalLensDistortionModelHandler.h, строка 24 · prototype

```
UE_API void USphericalLensDistortionModelHandler::InitDistortionMaterials()
```

[Разбор связанной реализации](symbols-0854.md#sym-853359)

<a id="sym-854074"></a>

## USphericalLensDistortionModelHandler::UpdateMaterialParameters

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/SphericalLensDistortionModelHandler.h, строка 25 · prototype

```
UE_API void USphericalLensDistortionModelHandler::UpdateMaterialParameters()
```

[Разбор связанной реализации](symbols-0854.md#sym-853360)

<a id="sym-854075"></a>

## USphericalLensDistortionModelHandler::InterpretDistortionParameters

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/SphericalLensDistortionModelHandler.h, строка 26 · prototype

```
UE_API void USphericalLensDistortionModelHandler::InterpretDistortionParameters()
```

[Разбор связанной реализации](symbols-0854.md#sym-853362)

<a id="sym-854076"></a>

## USphericalLensDistortionModelHandler::GetDistortionShaderPath

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/SphericalLensDistortionModelHandler.h, строка 27 · prototype

```
UE_API FString USphericalLensDistortionModelHandler::GetDistortionShaderPath() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853363)

<a id="sym-854077"></a>

## USphericalLensDistortionModelHandler::ExecuteDistortionShader

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/SphericalLensDistortionModelHandler.h, строка 28 · prototype

```
UE_API void USphericalLensDistortionModelHandler::ExecuteDistortionShader(class FRDGBuilder & GraphBuilder,const FLensDistortionState & InCurrentState,float InverseOverscan,float CameraOverscan,const FVector2D & SensorSize,FRDGTextureRef & OutDistortionMap) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853364)

<a id="sym-854078"></a>

## FLinkPointMetadata::FLinkPointMetadata

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 25 · prototype

```
FLinkPointMetadata::FLinkPointMetadata()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-854079"></a>

## FLinkPointMetadata::FLinkPointMetadata

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 27 · function

```
FLinkPointMetadata::FLinkPointMetadata(const bool bInRemoveByDefault)
```

AST · строки 27–29

```
28 Инициализирует — : bRemoveByDefault(bInRemoveByDefault)
29 Пустое тело функции.
```

<a id="sym-854080"></a>

## FBaseFocusPoint::~FBaseFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 44 · prototype

```
FBaseFocusPoint::~FBaseFocusPoint()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-854081"></a>

## FBaseFocusPoint::GetFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 47 · prototype

```
float FBaseFocusPoint::GetFocus() const
```

Явное объявление · строки 47–47

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-854082"></a>

## FBaseFocusPoint::GetNumPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 50 · prototype

```
int32 FBaseFocusPoint::GetNumPoints() const
```

Явное объявление · строки 50–50

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-854083"></a>

## FBaseFocusPoint::GetZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 53 · prototype

```
float FBaseFocusPoint::GetZoom(int32 Index) const
```

Явное объявление · строки 53–53

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-854084"></a>

## FBaseFocusCurve::AddPointToCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 73 · prototype

```
FKeyHandle FBaseFocusCurve::AddPointToCurve(FRichCurve & InCurve,float InFocus,float InValue,float InputTolerance,FKeyHandle InOptionalKeyHandle=FKeyHandle ())
```

[Разбор связанной реализации](symbols-0854.md#sym-853365)

Комментарий исходника

```
Adds a new key to the specified curve
```

<a id="sym-854085"></a>

## FBaseFocusCurve::SetPointInCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 76 · prototype

```
FKeyHandle FBaseFocusCurve::SetPointInCurve(FRichCurve & InCurve,float InFocus,float InValue,float InputTolerance)
```

[Разбор связанной реализации](symbols-0854.md#sym-853366)

Комментарий исходника

```
Sets the value of an existing key in the specified curve
```

<a id="sym-854086"></a>

## FBaseFocusCurve::DeletePointFromCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 79 · prototype

```
void FBaseFocusCurve::DeletePointFromCurve(FRichCurve & InCurve,float InFocus,float InputTolerance)
```

[Разбор связанной реализации](symbols-0854.md#sym-853367)

Комментарий исходника

```
Deletes a key at the specified focus from the specified curve
```

<a id="sym-854087"></a>

## FBaseFocusCurve::ChangeFocusInCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 82 · prototype

```
void FBaseFocusCurve::ChangeFocusInCurve(FRichCurve & InCurve,float InExistingFocus,float InNewFocus,float InputTolerance)
```

[Разбор связанной реализации](symbols-0854.md#sym-853368)

Комментарий исходника

```
Changes the focus of a key in the specified curve
```

<a id="sym-854088"></a>

## FBaseFocusCurve::MergeFocusInCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 85 · prototype

```
void FBaseFocusCurve::MergeFocusInCurve(FRichCurve & InCurve,float InExistingFocus,float InNewFocus,bool bReplaceExisting,float InputTolerance)
```

[Разбор связанной реализации](symbols-0854.md#sym-853369)

Комментарий исходника

```
Changes the focus of a key in the specified curve and optionally replaces any key that already exists at the new focus
```

<a id="sym-854089"></a>

## FBaseLensTable::GetLinkedCategories

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 107 · prototype

```
TMap<ELensDataCategory,FLinkPointMetadata> FBaseLensTable::GetLinkedCategories() const
```

Явное объявление · строки 107–107

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-854090"></a>

## FBaseLensTable::DoesFocusPointExists

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 114 · prototype

```
bool FBaseLensTable::DoesFocusPointExists(float InFocus,float InputTolerance=KINDA_SMALL_NUMBER) const
```

Явное объявление · строки 114–114

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-854091"></a>

## FBaseLensTable::DoesZoomPointExists

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 123 · prototype

```
bool FBaseLensTable::DoesZoomPointExists(float InFocus,float InZoom,float InputTolerance=KINDA_SMALL_NUMBER) const
```

Явное объявление · строки 123–123

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-854092"></a>

## FBaseLensTable::CopyCurveKeys

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 126 · prototype

```
UE_API void FBaseLensTable::CopyCurveKeys(const FRichCurve & InSourceCurve,FRichCurve & InDestCurve,TArrayView<const FKeyHandle> InKeys)
```

[Разбор связанной реализации](symbols-0854.md#sym-853370)

Комментарий исходника

```
Copies the specified keys from the source curve to the destination curve
```

<a id="sym-854093"></a>

## FBaseLensTable::PropagateCurveValuesToCrossCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 129 · prototype

```
UE_API void FBaseLensTable::PropagateCurveValuesToCrossCurves(const FRichCurve & InCurve,float InCrossCurveTime,TFunctionRef<FRichCurve * (float)> GetCurveFn)
```

[Разбор связанной реализации](symbols-0854.md#sym-853371)

Комментарий исходника

```
Propagates the values of a curve to a set of cross curves at the specified time
```

<a id="sym-854094"></a>

## FBaseLensTable::~FBaseLensTable

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 132 · prototype

```
FBaseLensTable::~FBaseLensTable()
```

Явное объявление · строки 132–132

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-854095"></a>

## FBaseLensTable::ForEachPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 138 · prototype

```
void FBaseLensTable::ForEachPoint(FFocusPointCallback InCallback) const
```

Явное объявление · строки 138–138

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-854096"></a>

## FBaseLensTable::GetFocusPointNum

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 141 · prototype

```
int32 FBaseLensTable::GetFocusPointNum() const
```

Явное объявление · строки 141–141

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-854097"></a>

## FBaseLensTable::GetTotalPointNum

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 144 · prototype

```
int32 FBaseLensTable::GetTotalPointNum() const
```

Явное объявление · строки 144–144

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-854098"></a>

## FBaseLensTable::GetBaseFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 147 · prototype

```
const FBaseFocusPoint * FBaseLensTable::GetBaseFocusPoint(int32 InIndex) const
```

Явное объявление · строки 147–147

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-854099"></a>

## FBaseLensTable::GetScriptStruct

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 150 · prototype

```
UScriptStruct * FBaseLensTable::GetScriptStruct() const
```

Явное объявление · строки 150–150

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-854100"></a>

## FBaseLensTable::BuildParameterCurveAtFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 156 · prototype

```
bool FBaseLensTable::BuildParameterCurveAtFocus(float InFocus,int32 ParameterIndex,FRichCurve & OutCurve) const
```

Явное объявление · строки 156–156

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-854101"></a>

## FBaseLensTable::BuildParameterCurveAtZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 165 · prototype

```
bool FBaseLensTable::BuildParameterCurveAtZoom(float InZoom,int32 ParameterIndex,FRichCurve & OutCurve) const
```

Явное объявление · строки 165–165

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-854102"></a>

## FBaseLensTable::SetParameterCurveKeysAtFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 174 · prototype

```
void FBaseLensTable::SetParameterCurveKeysAtFocus(float InFocus,int32 InParameterIndex,const FRichCurve & InSourceCurve,TArrayView<const FKeyHandle> InKeys)
```

Явное объявление · строки 174–174

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-854103"></a>

## FBaseLensTable::SetParameterCurveKeysAtZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 183 · prototype

```
void FBaseLensTable::SetParameterCurveKeysAtZoom(float InZoom,int32 InParameterIndex,const FRichCurve & InSourceCurve,TArrayView<const FKeyHandle> InKeys)
```

Явное объявление · строки 183–183

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-854104"></a>

## FBaseLensTable::CanEditCurveKeyPositions

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 190 · prototype

```
bool FBaseLensTable::CanEditCurveKeyPositions(int32 InParameterIndex) const
```

Явное объявление · строки 190–190

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-854105"></a>

## FBaseLensTable::CanEditCurveKeyAttributes

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 197 · prototype

```
bool FBaseLensTable::CanEditCurveKeyAttributes(int32 InParameterIndex) const
```

Явное объявление · строки 197–197

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-854106"></a>

## FBaseLensTable::GetCurveKeyPositionRange

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 204 · function

```
TRange<double> FBaseLensTable::GetCurveKeyPositionRange(int32 InParameterIndex) const
```

AST · строки 204–204

```
204 Возвращает TRange<double>(TNumericLimits<double>::Lowest(), TNumericLimits<double>::Max())
```

<a id="sym-854107"></a>

## FBaseLensTable::GetParameterValueLabel

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 207 · function

```
FText FBaseLensTable::GetParameterValueLabel(int32 InParameterIndex) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–207

```
207 Возвращает FText()
```

<a id="sym-854108"></a>

## FBaseLensTable::GetParameterValueUnitLabel

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 210 · function

```
FText FBaseLensTable::GetParameterValueUnitLabel(int32 InParameterIndex) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–210

```
210 Возвращает FText()
```

<a id="sym-854109"></a>

## FBaseLensTable::GetFriendlyPointName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 213 · prototype

```
UE_API FName FBaseLensTable::GetFriendlyPointName(ELensDataCategory InCategory)
```

[Разбор связанной реализации](symbols-0854.md#sym-853372)

Комментарий исходника

```
Get Names of this Data Point
```

<a id="sym-854110"></a>

## FBaseLensTable::ForEachFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 221 · prototype

```
UE_API void FBaseLensTable::ForEachFocusPoint(FFocusPointCallback InCallback,const float InFocus,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853373)

Комментарий исходника

```
Loop through all Focus Points base on given focus value
@param InCallback Callback with Focus point reference
@param InFocus focus value to check 
@param InputTolerance Maximum allowed difference for considering them as 'nearly equal'
```

<a id="sym-854111"></a>

## FBaseLensTable::ForEachLinkedFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 229 · prototype

```
UE_API void FBaseLensTable::ForEachLinkedFocusPoint(FLinkedFocusPointCallback InCallback,const float InFocus,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853375)

Комментарий исходника

```
Loop through all linked Focus Points base on given focus value
@param InCallback Callback with Focus point reference, category and link meta
@param InFocus focus value to check 
@param InputTolerance Maximum allowed difference for considering them as 'nearly equal'
```

<a id="sym-854112"></a>

## FBaseLensTable::HasLinkedFocusValues

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 237 · prototype

```
UE_API bool FBaseLensTable::HasLinkedFocusValues(const float InFocus,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853377)

Комментарий исходника

```
Whether the linkage exists for given focus value
@param InFocus focus value to check 
@param InputTolerance Maximum allowed difference for considering them as 'nearly equal'
@return true if linkage exists
```

<a id="sym-854113"></a>

## FBaseLensTable::HasLinkedZoomValues

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 246 · prototype

```
UE_API bool FBaseLensTable::HasLinkedZoomValues(const float InFocus,const float InZoomPoint,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853378)

Комментарий исходника

```
Whether the linkage exists for given focus and zoom values
@param InFocus focus value to check 
@param InZoomPoint zoom value to check
@param InputTolerance Maximum allowed difference for considering them as 'nearly equal'
@return true if linkage exists
```

<a id="sym-854114"></a>

## FBaseLensTable::IsFocusBetweenNeighbor

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 254 · prototype

```
UE_API bool FBaseLensTable::IsFocusBetweenNeighbor(const float InFocusPoint,const float InFocusValueToEvaluate) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853379)

Комментарий исходника

```
Whether given value fit between Focus Point Neighbors
@param InFocusPoint given focus point
@param InFocusValueToEvaluate value to evaluate between focus point neighbors
@return true if value fit between neighbors
```

<a id="sym-854115"></a>

## FBaseLensTable::GetLensFile

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/BaseLensTable.h, строка 257 · function

```
ULensFile * FBaseLensTable::GetLensFile() const
```

Возвращает результат LensFile.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–257

```
257 Возвращает LensFile.Get()
```

<a id="sym-854116"></a>

## FDistortionFocusPoint::GetFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 45 · function

```
float FDistortionFocusPoint::GetFocus() const
```

AST · строки 45–45

```
45 Возвращает Focus
```

<a id="sym-854117"></a>

## FDistortionFocusPoint::GetNumPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 46 · prototype

```
UE_API int32 FDistortionFocusPoint::GetNumPoints() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853380)

<a id="sym-854118"></a>

## FDistortionFocusPoint::GetZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 47 · prototype

```
UE_API float FDistortionFocusPoint::GetZoom(int32 Index) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853381)

<a id="sym-854119"></a>

## FDistortionFocusPoint::RemovePoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 50 · prototype

```
UE_API void FDistortionFocusPoint::RemovePoint(float InZoomValue)
```

[Разбор связанной реализации](symbols-0854.md#sym-853385)

<a id="sym-854120"></a>

## FDistortionFocusPoint::GetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 53 · prototype

```
UE_API bool FDistortionFocusPoint::GetPoint(float InZoom,FDistortionInfo & OutData,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853382)

Комментарий исходника

```
Returns data type copy value for a given float
```

<a id="sym-854121"></a>

## FDistortionFocusPoint::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 56 · prototype

```
UE_API bool FDistortionFocusPoint::AddPoint(float InZoom,const FDistortionInfo & InData,float InputTolerance,bool bIsCalibrationPoint)
```

[Разбор связанной реализации](symbols-0854.md#sym-853383)

Комментарий исходника

```
Adds a new point at InZoom. Updates existing one if tolerance is met
```

<a id="sym-854122"></a>

## FDistortionFocusPoint::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 59 · prototype

```
UE_API bool FDistortionFocusPoint::SetPoint(float InZoom,const FDistortionInfo & InData,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853384)

Комментарий исходника

```
Sets an existing point at InZoom. Updates existing one if tolerance is met
```

<a id="sym-854123"></a>

## FDistortionFocusPoint::IsCalibrationPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 62 · function

```
bool FDistortionFocusPoint::IsCalibrationPoint(float InZoom,float InputTolerance=KINDA_SMALL_NUMBER)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–62

```
62 Возвращает false
```

<a id="sym-854124"></a>

## FDistortionFocusPoint::IsEmpty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 65 · prototype

```
UE_API bool FDistortionFocusPoint::IsEmpty() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853387)

Комментарий исходника

```
Returns true if this point is empty
```

<a id="sym-854125"></a>

## FDistortionFocusPoint::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 68 · prototype

```
UE_API const FRichCurve * FDistortionFocusPoint::GetCurveForParameter(int32 InParameterIndex) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853388)

Комментарий исходника

```
Gets the curve for the specified parameter, or nullptr if the parameter index is invalid
```

<a id="sym-854126"></a>

## FDistortionFocusPoint::SetParameterValue

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 70 · prototype

```
UE_API void FDistortionFocusPoint::SetParameterValue(int32 InZoomIndex,float InZoomValue,int32 InParameterIndex,float InParameterValue)
```

[Разбор связанной реализации](symbols-0854.md#sym-853389)

<a id="sym-854127"></a>

## FDistortionFocusCurve::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 95 · prototype

```
UE_API void FDistortionFocusCurve::AddPoint(float InFocus,const FDistortionInfo & InData,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853390)

Комментарий исходника

```
Adds a new point to the focus curve, or updates a matching existing point if one is found
```

<a id="sym-854128"></a>

## FDistortionFocusCurve::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 98 · prototype

```
UE_API void FDistortionFocusCurve::SetPoint(float InFocus,const FDistortionInfo & InData,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853391)

Комментарий исходника

```
Updates an existing point if one is found
```

<a id="sym-854129"></a>

## FDistortionFocusCurve::RemovePoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 101 · prototype

```
UE_API void FDistortionFocusCurve::RemovePoint(float InFocus,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853392)

Комментарий исходника

```
Removes the point at the specified focus if one is found
```

<a id="sym-854130"></a>

## FDistortionFocusCurve::ChangeFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 104 · prototype

```
UE_API void FDistortionFocusCurve::ChangeFocus(float InExistingFocus,float InNewFocus,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853393)

Комментарий исходника

```
Changes the focus value of the point at the specified focus, if one is found
```

<a id="sym-854131"></a>

## FDistortionFocusCurve::MergeFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 107 · prototype

```
UE_API void FDistortionFocusCurve::MergeFocus(float InExistingFocus,float InNewFocus,bool bReplaceExisting,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853394)

Комментарий исходника

```
Changes the focus value of the point at the specified focus and optionally replaces any point at the new focus with the old point
```

<a id="sym-854132"></a>

## FDistortionFocusCurve::IsEmpty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 110 · prototype

```
UE_API bool FDistortionFocusCurve::IsEmpty() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853395)

Комментарий исходника

```
Gets whether the curve is empty
```

<a id="sym-854133"></a>

## FDistortionFocusCurve::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 113 · prototype

```
UE_API const FRichCurve * FDistortionFocusCurve::GetCurveForParameter(int32 InParameterIndex) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853396)

Комментарий исходника

```
Gets the curve for the specified parameter, or nullptr if the parameter index is invalid
```

<a id="sym-854134"></a>

## FDistortionTable::GetLinkedCategories

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 144 · prototype

```
UE_API TMap<ELensDataCategory,FLinkPointMetadata> FDistortionTable::GetLinkedCategories() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853429)

Комментарий исходника

```
~ Begin FBaseDataTable Interface
```

<a id="sym-854135"></a>

## FDistortionTable::DoesFocusPointExists

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 145 · prototype

```
UE_API bool FDistortionTable::DoesFocusPointExists(float InFocus,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853426)

<a id="sym-854136"></a>

## FDistortionTable::DoesZoomPointExists

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 146 · prototype

```
UE_API bool FDistortionTable::DoesZoomPointExists(float InFocus,float InZoom,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853427)

<a id="sym-854137"></a>

## FDistortionTable::GetBaseFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 147 · prototype

```
UE_API const FBaseFocusPoint * FDistortionTable::GetBaseFocusPoint(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853428)

<a id="sym-854138"></a>

## FDistortionTable::ForEachPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 152 · prototype

```
UE_API void FDistortionTable::ForEachPoint(FFocusPointCallback InCallback) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853414)

Комментарий исходника

```
~ Begin FBaseDataTable Interface
```

<a id="sym-854139"></a>

## FDistortionTable::GetFocusPointNum

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 153 · function

```
int32 FDistortionTable::GetFocusPointNum() const
```

Возвращает результат FocusPoints.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает FocusPoints.Num()
```

<a id="sym-854140"></a>

## FDistortionTable::GetTotalPointNum

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 154 · prototype

```
UE_API int32 FDistortionTable::GetTotalPointNum() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853397)

<a id="sym-854141"></a>

## FDistortionTable::GetScriptStruct

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 155 · prototype

```
UE_API UScriptStruct * FDistortionTable::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853398)

<a id="sym-854142"></a>

## FDistortionTable::BuildParameterCurveAtFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 156 · prototype

```
UE_API bool FDistortionTable::BuildParameterCurveAtFocus(float InFocus,int32 InParameterIndex,FRichCurve & OutCurve) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853399)

<a id="sym-854143"></a>

## FDistortionTable::BuildParameterCurveAtZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 157 · prototype

```
UE_API bool FDistortionTable::BuildParameterCurveAtZoom(float InZoom,int32 InParameterIndex,FRichCurve & OutCurve) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853400)

<a id="sym-854144"></a>

## FDistortionTable::SetParameterCurveKeysAtFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 158 · prototype

```
UE_API void FDistortionTable::SetParameterCurveKeysAtFocus(float InFocus,int32 InParameterIndex,const FRichCurve & InSourceCurve,TArrayView<const FKeyHandle> InKeys)
```

[Разбор связанной реализации](symbols-0854.md#sym-853401)

<a id="sym-854145"></a>

## FDistortionTable::SetParameterCurveKeysAtZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 159 · prototype

```
UE_API void FDistortionTable::SetParameterCurveKeysAtZoom(float InZoom,int32 InParameterIndex,const FRichCurve & InSourceCurve,TArrayView<const FKeyHandle> InKeys)
```

[Разбор связанной реализации](symbols-0854.md#sym-853402)

<a id="sym-854146"></a>

## FDistortionTable::CanEditCurveKeyPositions

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 160 · prototype

```
UE_API bool FDistortionTable::CanEditCurveKeyPositions(int32 InParameterIndex) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853403)

<a id="sym-854147"></a>

## FDistortionTable::CanEditCurveKeyAttributes

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 161 · prototype

```
UE_API bool FDistortionTable::CanEditCurveKeyAttributes(int32 InParameterIndex) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853404)

<a id="sym-854148"></a>

## FDistortionTable::GetParameterValueLabel

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 162 · prototype

```
UE_API FText FDistortionTable::GetParameterValueLabel(int32 InParameterIndex) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853405)

<a id="sym-854149"></a>

## FDistortionTable::GetFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 166 · prototype

```
UE_API const FDistortionFocusPoint * FDistortionTable::GetFocusPoint(float InFocus,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853406)

Комментарий исходника

```
Returns const point for a given focus
```

<a id="sym-854150"></a>

## FDistortionTable::GetFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 169 · prototype

```
UE_API FDistortionFocusPoint * FDistortionTable::GetFocusPoint(float InFocus,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853408)

Комментарий исходника

```
Returns point for a given focus
```

<a id="sym-854151"></a>

## FDistortionTable::GetFocusCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 172 · prototype

```
UE_API const FDistortionFocusCurve * FDistortionTable::GetFocusCurve(float InZoom,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853410)

Комментарий исходника

```
Gets the focus curve for the specified zoom, or nullptr if none were found
```

<a id="sym-854152"></a>

## FDistortionTable::GetFocusCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 175 · prototype

```
UE_API FDistortionFocusCurve * FDistortionTable::GetFocusCurve(float InZoom,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853412)

Комментарий исходника

```
Gets the focus curve for the specified zoom, or nullptr if none were found
```

<a id="sym-854153"></a>

## FDistortionTable::GetFocusPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 178 · prototype

```
UE_API TConstArrayView<FDistortionFocusPoint> FDistortionTable::GetFocusPoints() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853415)

Комментарий исходника

```
Returns all focus points
```

<a id="sym-854154"></a>

## FDistortionTable::GetFocusPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 181 · prototype

```
UE_API TArray<FDistortionFocusPoint> & FDistortionTable::GetFocusPoints()
```

[Разбор связанной реализации](symbols-0854.md#sym-853416)

Комментарий исходника

```
Returns all focus points
```

<a id="sym-854155"></a>

## FDistortionTable::GetFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 184 · prototype

```
UE_API TConstArrayView<FDistortionFocusCurve> FDistortionTable::GetFocusCurves() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853417)

Комментарий исходника

```
Returns all focus curves
```

<a id="sym-854156"></a>

## FDistortionTable::GetFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 187 · prototype

```
UE_API TArray<FDistortionFocusCurve> & FDistortionTable::GetFocusCurves()
```

[Разбор связанной реализации](symbols-0854.md#sym-853418)

Комментарий исходника

```
Returns all focus curves
```

<a id="sym-854157"></a>

## FDistortionTable::RemoveFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 190 · prototype

```
UE_API void FDistortionTable::RemoveFocusPoint(float InFocus)
```

[Разбор связанной реализации](symbols-0854.md#sym-853419)

Комментарий исходника

```
Removes a focus point identified as InFocusIdentifier
```

<a id="sym-854158"></a>

## FDistortionTable::HasFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 193 · prototype

```
UE_API bool FDistortionTable::HasFocusPoint(float InFocus,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853420)

Комментарий исходника

```
Checks to see if there exists a focus point matching the specified focus value
```

<a id="sym-854159"></a>

## FDistortionTable::ChangeFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 196 · prototype

```
UE_API void FDistortionTable::ChangeFocusPoint(float InExistingFocus,float InNewFocus,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853421)

Комментарий исходника

```
Changes the value of a focus point
```

<a id="sym-854160"></a>

## FDistortionTable::MergeFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 199 · prototype

```
UE_API void FDistortionTable::MergeFocusPoint(float InSrcFocus,float InDestFocus,bool bReplaceExistingZoomPoints,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853422)

Комментарий исходника

```
Merges the points in the specified source focus into the specified destination focus
```

<a id="sym-854161"></a>

## FDistortionTable::RemoveZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 202 · prototype

```
UE_API void FDistortionTable::RemoveZoomPoint(float InFocus,float InZoom)
```

[Разбор связанной реализации](symbols-0854.md#sym-853423)

Комментарий исходника

```
Removes a zoom point from a focus point
```

<a id="sym-854162"></a>

## FDistortionTable::HasZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 205 · prototype

```
UE_API bool FDistortionTable::HasZoomPoint(float InFocus,float InZoom,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853424)

Комментарий исходника

```
Checks to see if there exists a zoom point matching the specified zoom and focus values
```

<a id="sym-854163"></a>

## FDistortionTable::ChangeZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 208 · prototype

```
UE_API void FDistortionTable::ChangeZoomPoint(float InFocus,float InExistingZoom,float InNewZoom,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853425)

Комментарий исходника

```
Changes the value of a zoom point
```

<a id="sym-854164"></a>

## FDistortionTable::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 211 · prototype

```
UE_API bool FDistortionTable::AddPoint(float InFocus,float InZoom,const FDistortionInfo & InData,float InputTolerance,bool bIsCalibrationPoint)
```

[Разбор связанной реализации](symbols-0854.md#sym-853430)

Комментарий исходника

```
Adds a new point in the table
```

<a id="sym-854165"></a>

## FDistortionTable::GetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 214 · prototype

```
UE_API bool FDistortionTable::GetPoint(const float InFocus,const float InZoom,FDistortionInfo & OutData,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853431)

Комментарий исходника

```
Get the point from the table
```

<a id="sym-854166"></a>

## FDistortionTable::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 217 · prototype

```
UE_API bool FDistortionTable::SetPoint(float InFocus,float InZoom,const FDistortionInfo & InData,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853432)

Комментарий исходника

```
Set a new point into the table
```

<a id="sym-854167"></a>

## FDistortionTable::BuildFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/DistortionParametersTable.h, строка 220 · prototype

```
UE_API void FDistortionTable::BuildFocusCurves()
```

[Разбор связанной реализации](symbols-0854.md#sym-853433)

Комментарий исходника

```
Builds the focus curves to match existing data in the table
```

<a id="sym-854168"></a>

## FEncodersTable::GetNumFocusPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/EncodersTable.h, строка 24 · prototype

```
UE_API int32 FEncodersTable::GetNumFocusPoints() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853434)

Комментарий исходника

```
Returns number of focus points
```

<a id="sym-854169"></a>

## FEncodersTable::GetFocusInput

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/EncodersTable.h, строка 27 · prototype

```
UE_API float FEncodersTable::GetFocusInput(int32 Index) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853435)

Комментарий исходника

```
Returns raw focus value for a given index
```

<a id="sym-854170"></a>

## FEncodersTable::GetFocusValue

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/EncodersTable.h, строка 30 · prototype

```
UE_API float FEncodersTable::GetFocusValue(int32 Index) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853436)

Комментарий исходника

```
Returns focus value for a given index
```

<a id="sym-854171"></a>

## FEncodersTable::RemoveFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/EncodersTable.h, строка 33 · prototype

```
UE_API bool FEncodersTable::RemoveFocusPoint(float InRawFocus)
```

[Разбор связанной реализации](symbols-0854.md#sym-853437)

Комментарий исходника

```
Removes a focus mapping point at the given raw input
```

<a id="sym-854172"></a>

## FEncodersTable::GetNumIrisPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/EncodersTable.h, строка 36 · prototype

```
UE_API int32 FEncodersTable::GetNumIrisPoints() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853438)

Комментарий исходника

```
Returns number of focus points
```

<a id="sym-854173"></a>

## FEncodersTable::GetIrisInput

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/EncodersTable.h, строка 39 · prototype

```
UE_API float FEncodersTable::GetIrisInput(int32 Index) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853439)

Комментарий исходника

```
Returns  value for a given index
```

<a id="sym-854174"></a>

## FEncodersTable::GetIrisValue

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/EncodersTable.h, строка 42 · prototype

```
UE_API float FEncodersTable::GetIrisValue(int32 Index) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853440)

Комментарий исходника

```
Returns zoom value for a given index
```

<a id="sym-854175"></a>

## FEncodersTable::RemoveIrisPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/EncodersTable.h, строка 45 · prototype

```
UE_API bool FEncodersTable::RemoveIrisPoint(float InRawIris)
```

[Разбор связанной реализации](symbols-0854.md#sym-853441)

Комментарий исходника

```
Removes a iris mapping point at the given raw input
```

<a id="sym-854176"></a>

## FEncodersTable::ClearAll

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/EncodersTable.h, строка 48 · prototype

```
UE_API void FEncodersTable::ClearAll()
```

[Разбор связанной реализации](symbols-0854.md#sym-853442)

Комментарий исходника

```
Removes all focus and iris points
```

<a id="sym-854177"></a>

## FFocalLengthFocusPoint::GetFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 49 · function

```
float FFocalLengthFocusPoint::GetFocus() const
```

AST · строки 49–49

```
49 Возвращает Focus
```

<a id="sym-854178"></a>

## FFocalLengthFocusPoint::GetNumPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 50 · prototype

```
UE_API int32 FFocalLengthFocusPoint::GetNumPoints() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853443)

<a id="sym-854179"></a>

## FFocalLengthFocusPoint::GetZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 51 · prototype

```
UE_API float FFocalLengthFocusPoint::GetZoom(int32 Index) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853444)

<a id="sym-854180"></a>

## FFocalLengthFocusPoint::GetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 55 · prototype

```
UE_API bool FFocalLengthFocusPoint::GetPoint(float InZoom,FFocalLengthInfo & OutData,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853445)

Комментарий исходника

```
Returns data type copy value for a given float
```

<a id="sym-854181"></a>

## FFocalLengthFocusPoint::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 58 · prototype

```
UE_API bool FFocalLengthFocusPoint::AddPoint(float InZoom,const FFocalLengthInfo & InData,float InputTolerance,bool bIsCalibrationPoint)
```

[Разбор связанной реализации](symbols-0854.md#sym-853446)

Комментарий исходника

```
Adds a new point at InZoom. Updates existing one if tolerance is met
```

<a id="sym-854182"></a>

## FFocalLengthFocusPoint::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 61 · prototype

```
UE_API bool FFocalLengthFocusPoint::SetPoint(float InZoom,const FFocalLengthInfo & InData,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853447)

Комментарий исходника

```
Sets an existing point at InZoom. Updates existing one if tolerance is met
```

<a id="sym-854183"></a>

## FFocalLengthFocusPoint::IsCalibrationPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 64 · prototype

```
UE_API bool FFocalLengthFocusPoint::IsCalibrationPoint(float InZoom,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853448)

Комментарий исходника

```
Gets whether the point at InZoom is a calibration point.
```

<a id="sym-854184"></a>

## FFocalLengthFocusPoint::GetValue

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 67 · prototype

```
UE_API bool FFocalLengthFocusPoint::GetValue(int32 Index,FFocalLengthInfo & OutData) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853449)

Комментарий исходника

```
Returns data at the requested index
```

<a id="sym-854185"></a>

## FFocalLengthFocusPoint::RemovePoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 70 · prototype

```
UE_API void FFocalLengthFocusPoint::RemovePoint(float InZoomValue)
```

[Разбор связанной реализации](symbols-0854.md#sym-853450)

Комментарий исходника

```
Removes a point corresponding to specified zoom
```

<a id="sym-854186"></a>

## FFocalLengthFocusPoint::IsEmpty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 73 · prototype

```
UE_API bool FFocalLengthFocusPoint::IsEmpty() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853452)

Комментарий исходника

```
Returns true if this point is empty
```

<a id="sym-854187"></a>

## FFocalLengthFocusPoint::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 76 · prototype

```
UE_API const FRichCurve * FFocalLengthFocusPoint::GetCurveForParameter(int32 InParameterIndex) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853453)

Комментарий исходника

```
Gets the curve for the specified parameter, or nullptr if the parameter index is invalid
```

<a id="sym-854188"></a>

## FFocalLengthFocusPoint::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 79 · prototype

```
UE_API FRichCurve * FFocalLengthFocusPoint::GetCurveForParameter(int32 InParameterIndex)
```

[Разбор связанной реализации](symbols-0854.md#sym-853454)

Комментарий исходника

```
Gets the curve for the specified parameter, or nullptr if the parameter index is invalid
```

<a id="sym-854189"></a>

## FFocalLengthFocusCurve::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 107 · prototype

```
UE_API void FFocalLengthFocusCurve::AddPoint(float InFocus,const FFocalLengthInfo & InData,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853455)

Комментарий исходника

```
Adds a new point to the focus curve, or updates a matching existing point if one is found
```

<a id="sym-854190"></a>

## FFocalLengthFocusCurve::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 110 · prototype

```
UE_API void FFocalLengthFocusCurve::SetPoint(float InFocus,const FFocalLengthInfo & InData,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853456)

Комментарий исходника

```
Updates an existing point if one is found
```

<a id="sym-854191"></a>

## FFocalLengthFocusCurve::RemovePoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 113 · prototype

```
UE_API void FFocalLengthFocusCurve::RemovePoint(float InFocus,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853457)

Комментарий исходника

```
Removes the point at the specified focus if one is found
```

<a id="sym-854192"></a>

## FFocalLengthFocusCurve::ChangeFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 116 · prototype

```
UE_API void FFocalLengthFocusCurve::ChangeFocus(float InExistingFocus,float InNewFocus,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853458)

Комментарий исходника

```
Changes the focus value of the point at the specified focus, if one is found
```

<a id="sym-854193"></a>

## FFocalLengthFocusCurve::MergeFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 119 · prototype

```
UE_API void FFocalLengthFocusCurve::MergeFocus(float InExistingFocus,float InNewFocus,bool bReplaceExisting,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853459)

Комментарий исходника

```
Changes the focus value of the point at the specified focus and optionally replaces any point at the new focus with the old point
```

<a id="sym-854194"></a>

## FFocalLengthFocusCurve::IsEmpty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 122 · prototype

```
UE_API bool FFocalLengthFocusCurve::IsEmpty() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853460)

Комментарий исходника

```
Gets whether the curve is empty
```

<a id="sym-854195"></a>

## FFocalLengthFocusCurve::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 125 · prototype

```
UE_API const FRichCurve * FFocalLengthFocusCurve::GetCurveForParameter(int32 InParameterIndex) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853461)

Комментарий исходника

```
Gets the curve for the specified parameter, or nullptr if the parameter index is invalid
```

<a id="sym-854196"></a>

## FFocalLengthFocusCurve::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 128 · prototype

```
UE_API FRichCurve * FFocalLengthFocusCurve::GetCurveForParameter(int32 InParameterIndex)
```

[Разбор связанной реализации](symbols-0854.md#sym-853462)

Комментарий исходника

```
Gets the curve for the specified parameter, or nullptr if the parameter index is invalid
```

<a id="sym-854197"></a>

## FFocalLengthTable::FParameters::IsValid

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 163 · function

```
bool FFocalLengthTable::FParameters::IsValid(int32 InParameterIndex)
```

AST · строки 163–163

```
163 Возвращает InParameterIndex >= 0 && InParameterIndex < 2
```

<a id="sym-854198"></a>

## FFocalLengthTable::FParameters::IsValidOrAggregate

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 166 · function

```
bool FFocalLengthTable::FParameters::IsValidOrAggregate(int32 InParameterIndex)
```

AST · строки 166–166

```
166 Возвращает IsValid(InParameterIndex) || InParameterIndex == Aggregate
```

<a id="sym-854199"></a>

## FFocalLengthTable::GetLinkedCategories

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 171 · prototype

```
UE_API TMap<ELensDataCategory,FLinkPointMetadata> FFocalLengthTable::GetLinkedCategories() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853465)

Комментарий исходника

```
~ Begin FBaseDataTable Interface
```

<a id="sym-854200"></a>

## FFocalLengthTable::DoesFocusPointExists

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 172 · prototype

```
UE_API bool FFocalLengthTable::DoesFocusPointExists(float InFocus,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853496)

<a id="sym-854201"></a>

## FFocalLengthTable::DoesZoomPointExists

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 173 · prototype

```
UE_API bool FFocalLengthTable::DoesZoomPointExists(float InFocus,float InZoom,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853463)

<a id="sym-854202"></a>

## FFocalLengthTable::GetBaseFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 174 · prototype

```
UE_API const FBaseFocusPoint * FFocalLengthTable::GetBaseFocusPoint(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853464)

<a id="sym-854203"></a>

## FFocalLengthTable::ForEachPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 179 · prototype

```
UE_API void FFocalLengthTable::ForEachPoint(FFocusPointCallback InCallback) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853488)

Комментарий исходника

```
~ Begin FBaseDataTable Interface
```

<a id="sym-854204"></a>

## FFocalLengthTable::GetFocusPointNum

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 180 · function

```
int32 FFocalLengthTable::GetFocusPointNum() const
```

Возвращает результат FocusPoints.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает FocusPoints.Num()
```

<a id="sym-854205"></a>

## FFocalLengthTable::GetTotalPointNum

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 181 · prototype

```
UE_API int32 FFocalLengthTable::GetTotalPointNum() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853466)

<a id="sym-854206"></a>

## FFocalLengthTable::GetScriptStruct

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 182 · prototype

```
UE_API UScriptStruct * FFocalLengthTable::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853467)

<a id="sym-854207"></a>

## FFocalLengthTable::BuildParameterCurveAtFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 183 · prototype

```
UE_API bool FFocalLengthTable::BuildParameterCurveAtFocus(float InFocus,int32 ParameterIndex,FRichCurve & OutCurve) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853468)

<a id="sym-854208"></a>

## FFocalLengthTable::BuildParameterCurveAtZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 184 · prototype

```
UE_API bool FFocalLengthTable::BuildParameterCurveAtZoom(float InZoom,int32 ParameterIndex,FRichCurve & OutCurve) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853469)

<a id="sym-854209"></a>

## FFocalLengthTable::SetParameterCurveKeysAtFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 185 · prototype

```
UE_API void FFocalLengthTable::SetParameterCurveKeysAtFocus(float InFocus,int32 InParameterIndex,const FRichCurve & InSourceCurve,TArrayView<const FKeyHandle> InKeys)
```

[Разбор связанной реализации](symbols-0854.md#sym-853470)

<a id="sym-854210"></a>

## FFocalLengthTable::SetParameterCurveKeysAtZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 186 · prototype

```
UE_API void FFocalLengthTable::SetParameterCurveKeysAtZoom(float InZoom,int32 InParameterIndex,const FRichCurve & InSourceCurve,TArrayView<const FKeyHandle> InKeys)
```

[Разбор связанной реализации](symbols-0854.md#sym-853472)

<a id="sym-854211"></a>

## FFocalLengthTable::CanEditCurveKeyPositions

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 187 · function

```
bool FFocalLengthTable::CanEditCurveKeyPositions(int32 InParameterIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 187–187

```
187 Возвращает true
```

<a id="sym-854212"></a>

## FFocalLengthTable::CanEditCurveKeyAttributes

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 188 · function

```
bool FFocalLengthTable::CanEditCurveKeyAttributes(int32 InParameterIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 188–188

```
188 Возвращает true
```

<a id="sym-854213"></a>

## FFocalLengthTable::GetCurveKeyPositionRange

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 189 · prototype

```
UE_API TRange<double> FFocalLengthTable::GetCurveKeyPositionRange(int32 InParameterIndex) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853473)

<a id="sym-854214"></a>

## FFocalLengthTable::GetParameterValueLabel

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 190 · prototype

```
UE_API FText FFocalLengthTable::GetParameterValueLabel(int32 InParameterIndex) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853474)

<a id="sym-854215"></a>

## FFocalLengthTable::GetParameterValueUnitLabel

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 191 · prototype

```
UE_API FText FFocalLengthTable::GetParameterValueUnitLabel(int32 InParameterIndex) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853475)

<a id="sym-854216"></a>

## FFocalLengthTable::GetFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 195 · prototype

```
UE_API const FFocalLengthFocusPoint * FFocalLengthTable::GetFocusPoint(float InFocus,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853476)

Комментарий исходника

```
Returns const point for a given focus
```

<a id="sym-854217"></a>

## FFocalLengthTable::GetFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 198 · prototype

```
UE_API FFocalLengthFocusPoint * FFocalLengthTable::GetFocusPoint(float InFocus,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853478)

Комментарий исходника

```
Returns point for a given focus
```

<a id="sym-854218"></a>

## FFocalLengthTable::GetFocusCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 201 · prototype

```
UE_API const FFocalLengthFocusCurve * FFocalLengthTable::GetFocusCurve(float InZoom,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853480)

Комментарий исходника

```
Gets the focus curve for the specified zoom, or nullptr if none were found
```

<a id="sym-854219"></a>

## FFocalLengthTable::GetFocusCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 204 · prototype

```
UE_API FFocalLengthFocusCurve * FFocalLengthTable::GetFocusCurve(float InZoom,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853482)

Комментарий исходника

```
Gets the focus curve for the specified zoom, or nullptr if none were found
```

<a id="sym-854220"></a>

## FFocalLengthTable::GetFocusPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 207 · prototype

```
UE_API TConstArrayView<FFocalLengthFocusPoint> FFocalLengthTable::GetFocusPoints() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853484)

Комментарий исходника

```
Returns all focus points
```

<a id="sym-854221"></a>

## FFocalLengthTable::GetFocusPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 210 · prototype

```
UE_API TArray<FFocalLengthFocusPoint> & FFocalLengthTable::GetFocusPoints()
```

[Разбор связанной реализации](symbols-0854.md#sym-853485)

Комментарий исходника

```
Returns all focus points
```

<a id="sym-854222"></a>

## FFocalLengthTable::GetFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 213 · prototype

```
UE_API TConstArrayView<FFocalLengthFocusCurve> FFocalLengthTable::GetFocusCurves() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853486)

Комментарий исходника

```
Returns all focus curves
```

<a id="sym-854223"></a>

## FFocalLengthTable::GetFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 216 · prototype

```
UE_API TArray<FFocalLengthFocusCurve> & FFocalLengthTable::GetFocusCurves()
```

[Разбор связанной реализации](symbols-0854.md#sym-853487)

Комментарий исходника

```
Returns all focus curves
```

<a id="sym-854224"></a>

## FFocalLengthTable::RemoveFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 219 · prototype

```
UE_API void FFocalLengthTable::RemoveFocusPoint(float InFocus)
```

[Разбор связанной реализации](symbols-0854.md#sym-853489)

Комментарий исходника

```
Removes a focus point identified as InFocusIdentifier
```

<a id="sym-854225"></a>

## FFocalLengthTable::HasFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 222 · prototype

```
UE_API bool FFocalLengthTable::HasFocusPoint(float InFocus,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853490)

Комментарий исходника

```
Checks to see if there exists a focus point matching the specified focus value
```

<a id="sym-854226"></a>

## FFocalLengthTable::ChangeFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 225 · prototype

```
UE_API void FFocalLengthTable::ChangeFocusPoint(float InExistingFocus,float InNewFocus,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853491)

Комментарий исходника

```
Changes the value of a focus point
```

<a id="sym-854227"></a>

## FFocalLengthTable::MergeFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 228 · prototype

```
UE_API void FFocalLengthTable::MergeFocusPoint(float InSrcFocus,float InDestFocus,bool bReplaceExistingZoomPoints,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853492)

Комментарий исходника

```
Merges the points in the specified source focus into the specified destination focus
```

<a id="sym-854228"></a>

## FFocalLengthTable::RemoveZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 231 · prototype

```
UE_API void FFocalLengthTable::RemoveZoomPoint(float InFocus,float InZoom)
```

[Разбор связанной реализации](symbols-0854.md#sym-853493)

Комментарий исходника

```
Removes a zoom point from a focus point
```

<a id="sym-854229"></a>

## FFocalLengthTable::HasZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 234 · prototype

```
UE_API bool FFocalLengthTable::HasZoomPoint(float InFocus,float InZoom,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853494)

Комментарий исходника

```
Checks to see if there exists a zoom point matching the specified zoom and focus values
```

<a id="sym-854230"></a>

## FFocalLengthTable::ChangeZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 237 · prototype

```
UE_API void FFocalLengthTable::ChangeZoomPoint(float InFocus,float InExistingZoom,float InNewZoom,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853495)

Комментарий исходника

```
Changes the value of a zoom point
```

<a id="sym-854231"></a>

## FFocalLengthTable::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 240 · prototype

```
UE_API bool FFocalLengthTable::AddPoint(float InFocus,float InZoom,const FFocalLengthInfo & InData,float InputTolerance,bool bIsCalibrationPoint)
```

[Разбор связанной реализации](symbols-0854.md#sym-853497)

Комментарий исходника

```
Adds a new point in the table
```

<a id="sym-854232"></a>

## FFocalLengthTable::GetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 243 · prototype

```
UE_API bool FFocalLengthTable::GetPoint(const float InFocus,const float InZoom,FFocalLengthInfo & OutData,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853498)

Комментарий исходника

```
Get the point from the table
```

<a id="sym-854233"></a>

## FFocalLengthTable::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 246 · prototype

```
UE_API bool FFocalLengthTable::SetPoint(float InFocus,float InZoom,const FFocalLengthInfo & InData,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853499)

Комментарий исходника

```
Set a new point into the table
```

<a id="sym-854234"></a>

## FFocalLengthTable::BuildFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/FocalLengthTable.h, строка 249 · prototype

```
UE_API void FFocalLengthTable::BuildFocusCurves()
```

[Разбор связанной реализации](symbols-0854.md#sym-853500)

Комментарий исходника

```
Builds the focus curves to match existing data in the table
```

<a id="sym-854235"></a>

## FImageCenterFocusPoint::GetFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 25 · function

```
float FImageCenterFocusPoint::GetFocus() const
```

AST · строки 25–25

```
25 Возвращает Focus
```

<a id="sym-854236"></a>

## FImageCenterFocusPoint::GetNumPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 26 · prototype

```
UE_API int32 FImageCenterFocusPoint::GetNumPoints() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853501)

<a id="sym-854237"></a>

## FImageCenterFocusPoint::GetZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 27 · prototype

```
UE_API float FImageCenterFocusPoint::GetZoom(int32 Index) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853502)

<a id="sym-854238"></a>

## FImageCenterFocusPoint::GetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 31 · prototype

```
UE_API bool FImageCenterFocusPoint::GetPoint(float InZoom,FImageCenterInfo & OutData,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853503)

Комментарий исходника

```
Returns data type copy value for a given float
```

<a id="sym-854239"></a>

## FImageCenterFocusPoint::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 34 · prototype

```
UE_API bool FImageCenterFocusPoint::AddPoint(float InZoom,const FImageCenterInfo & InData,float InputTolerance,bool bIsCalibrationPoint)
```

[Разбор связанной реализации](symbols-0854.md#sym-853504)

Комментарий исходника

```
Adds a new point at InZoom. Updates existing one if tolerance is met
```

<a id="sym-854240"></a>

## FImageCenterFocusPoint::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 37 · prototype

```
UE_API bool FImageCenterFocusPoint::SetPoint(float InZoom,const FImageCenterInfo & InData,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853505)

Комментарий исходника

```
Sets an existing point at InZoom. Updates existing one if tolerance is met
```

<a id="sym-854241"></a>

## FImageCenterFocusPoint::IsCalibrationPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 40 · function

```
bool FImageCenterFocusPoint::IsCalibrationPoint(float InZoom,float InputTolerance=KINDA_SMALL_NUMBER)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–40

```
40 Возвращает false
```

<a id="sym-854242"></a>

## FImageCenterFocusPoint::RemovePoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 43 · prototype

```
UE_API void FImageCenterFocusPoint::RemovePoint(float InZoomValue)
```

[Разбор связанной реализации](symbols-0854.md#sym-853506)

Комментарий исходника

```
Removes a point corresponding to specified zoom
```

<a id="sym-854243"></a>

## FImageCenterFocusPoint::IsEmpty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 46 · prototype

```
UE_API bool FImageCenterFocusPoint::IsEmpty() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853507)

Комментарий исходника

```
Returns true if this point is empty
```

<a id="sym-854244"></a>

## FImageCenterFocusPoint::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 49 · prototype

```
UE_API const FRichCurve * FImageCenterFocusPoint::GetCurveForParameter(int32 InParameterIndex) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853508)

Комментарий исходника

```
Gets the curve for the specified parameter, or nullptr if the parameter index is invalid
```

<a id="sym-854245"></a>

## FImageCenterFocusPoint::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 52 · prototype

```
UE_API FRichCurve * FImageCenterFocusPoint::GetCurveForParameter(int32 InParameterIndex)
```

[Разбор связанной реализации](symbols-0854.md#sym-853509)

Комментарий исходника

```
Gets the curve for the specified parameter, or nullptr if the parameter index is invalid
```

<a id="sym-854246"></a>

## FImageCenterFocusCurve::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 77 · prototype

```
UE_API void FImageCenterFocusCurve::AddPoint(float InFocus,const FImageCenterInfo & InData,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853510)

Комментарий исходника

```
Adds a new point to the focus curve, or updates a matching existing point if one is found
```

<a id="sym-854247"></a>

## FImageCenterFocusCurve::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 80 · prototype

```
UE_API void FImageCenterFocusCurve::SetPoint(float InFocus,const FImageCenterInfo & InData,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853511)

Комментарий исходника

```
Updates an existing point if one is found
```

<a id="sym-854248"></a>

## FImageCenterFocusCurve::RemovePoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 83 · prototype

```
UE_API void FImageCenterFocusCurve::RemovePoint(float InFocus,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853512)

Комментарий исходника

```
Removes the point at the specified focus if one is found
```

<a id="sym-854249"></a>

## FImageCenterFocusCurve::ChangeFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 86 · prototype

```
UE_API void FImageCenterFocusCurve::ChangeFocus(float InExistingFocus,float InNewFocus,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853513)

Комментарий исходника

```
Changes the focus value of the point at the specified focus, if one is found
```

<a id="sym-854250"></a>

## FImageCenterFocusCurve::MergeFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 89 · prototype

```
UE_API void FImageCenterFocusCurve::MergeFocus(float InExistingFocus,float InNewFocus,bool bReplaceExisting,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853514)

Комментарий исходника

```
Changes the focus value of the point at the specified focus and optionally replaces any point at the new focus with the old point
```

<a id="sym-854251"></a>

## FImageCenterFocusCurve::IsEmpty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 92 · prototype

```
UE_API bool FImageCenterFocusCurve::IsEmpty() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853515)

Комментарий исходника

```
Gets whether the curve is empty
```

<a id="sym-854252"></a>

## FImageCenterFocusCurve::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 95 · prototype

```
UE_API const FRichCurve * FImageCenterFocusCurve::GetCurveForParameter(int32 InParameterIndex) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853516)

Комментарий исходника

```
Gets the curve for the specified parameter, or nullptr if the parameter index is invalid
```

<a id="sym-854253"></a>

## FImageCenterFocusCurve::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 98 · prototype

```
UE_API FRichCurve * FImageCenterFocusCurve::GetCurveForParameter(int32 InParameterIndex)
```

[Разбор связанной реализации](symbols-0854.md#sym-853517)

Комментарий исходника

```
Gets the curve for the specified parameter, or nullptr if the parameter index is invalid
```

<a id="sym-854254"></a>

## FImageCenterTable::FParameters::IsValid

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 132 · function

```
bool FImageCenterTable::FParameters::IsValid(int32 InParameterIndex)
```

AST · строки 132–132

```
132 Возвращает InParameterIndex >= 0 && InParameterIndex < 2
```

<a id="sym-854255"></a>

## FImageCenterTable::GetLinkedCategories

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 137 · prototype

```
UE_API TMap<ELensDataCategory,FLinkPointMetadata> FImageCenterTable::GetLinkedCategories() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853543)

Комментарий исходника

```
~ Begin FBaseDataTable Interface
```

<a id="sym-854256"></a>

## FImageCenterTable::DoesFocusPointExists

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 138 · prototype

```
UE_API bool FImageCenterTable::DoesFocusPointExists(float InFocus,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853519)

<a id="sym-854257"></a>

## FImageCenterTable::DoesZoomPointExists

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 139 · prototype

```
UE_API bool FImageCenterTable::DoesZoomPointExists(float InFocus,float InZoom,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853541)

<a id="sym-854258"></a>

## FImageCenterTable::GetBaseFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 140 · prototype

```
UE_API const FBaseFocusPoint * FImageCenterTable::GetBaseFocusPoint(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853542)

<a id="sym-854259"></a>

## FImageCenterTable::ForEachPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 145 · prototype

```
UE_API void FImageCenterTable::ForEachPoint(FFocusPointCallback InCallback) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853518)

Комментарий исходника

```
~ Begin FBaseDataTable Interface
```

<a id="sym-854260"></a>

## FImageCenterTable::GetFocusPointNum

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 146 · function

```
int32 FImageCenterTable::GetFocusPointNum() const
```

Возвращает результат FocusPoints.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–146

```
146 Возвращает FocusPoints.Num()
```

<a id="sym-854261"></a>

## FImageCenterTable::GetTotalPointNum

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 147 · prototype

```
UE_API int32 FImageCenterTable::GetTotalPointNum() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853520)

<a id="sym-854262"></a>

## FImageCenterTable::GetScriptStruct

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 148 · prototype

```
UE_API UScriptStruct * FImageCenterTable::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853521)

<a id="sym-854263"></a>

## FImageCenterTable::BuildParameterCurveAtFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 149 · prototype

```
UE_API bool FImageCenterTable::BuildParameterCurveAtFocus(float InFocus,int32 ParameterIndex,FRichCurve & OutCurve) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853522)

<a id="sym-854264"></a>

## FImageCenterTable::BuildParameterCurveAtZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 150 · prototype

```
UE_API bool FImageCenterTable::BuildParameterCurveAtZoom(float InZoom,int32 ParameterIndex,FRichCurve & OutCurve) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853523)

<a id="sym-854265"></a>

## FImageCenterTable::SetParameterCurveKeysAtFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 151 · prototype

```
UE_API void FImageCenterTable::SetParameterCurveKeysAtFocus(float InFocus,int32 InParameterIndex,const FRichCurve & InSourceCurve,TArrayView<const FKeyHandle> InKeys)
```

[Разбор связанной реализации](symbols-0854.md#sym-853524)

<a id="sym-854266"></a>

## FImageCenterTable::SetParameterCurveKeysAtZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 152 · prototype

```
UE_API void FImageCenterTable::SetParameterCurveKeysAtZoom(float InZoom,int32 InParameterIndex,const FRichCurve & InSourceCurve,TArrayView<const FKeyHandle> InKeys)
```

[Разбор связанной реализации](symbols-0854.md#sym-853526)

<a id="sym-854267"></a>

## FImageCenterTable::CanEditCurveKeyPositions

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 153 · function

```
bool FImageCenterTable::CanEditCurveKeyPositions(int32 InParameterIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 153–153

```
153 Возвращает true
```

<a id="sym-854268"></a>

## FImageCenterTable::CanEditCurveKeyAttributes

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 154 · function

```
bool FImageCenterTable::CanEditCurveKeyAttributes(int32 InParameterIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 154–154

```
154 Возвращает true
```

<a id="sym-854269"></a>

## FImageCenterTable::GetParameterValueLabel

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 155 · prototype

```
UE_API FText FImageCenterTable::GetParameterValueLabel(int32 InParameterIndex) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853528)

<a id="sym-854270"></a>

## FImageCenterTable::GetFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 159 · prototype

```
UE_API const FImageCenterFocusPoint * FImageCenterTable::GetFocusPoint(float InFocus,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853529)

Комментарий исходника

```
Returns const point for a given focus
```

<a id="sym-854271"></a>

## FImageCenterTable::GetFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 162 · prototype

```
UE_API FImageCenterFocusPoint * FImageCenterTable::GetFocusPoint(float InFocus,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853531)

Комментарий исходника

```
Returns const point for a given focus
```

<a id="sym-854272"></a>

## FImageCenterTable::GetFocusCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 165 · prototype

```
UE_API const FImageCenterFocusCurve * FImageCenterTable::GetFocusCurve(float InZoom,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853533)

Комментарий исходника

```
Gets the focus curve for the specified zoom, or nullptr if none were found
```

<a id="sym-854273"></a>

## FImageCenterTable::GetFocusCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 168 · prototype

```
UE_API FImageCenterFocusCurve * FImageCenterTable::GetFocusCurve(float InZoom,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853535)

Комментарий исходника

```
Gets the focus curve for the specified zoom, or nullptr if none were found
```

<a id="sym-854274"></a>

## FImageCenterTable::GetFocusPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 171 · prototype

```
UE_API TConstArrayView<FImageCenterFocusPoint> FImageCenterTable::GetFocusPoints() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853537)

Комментарий исходника

```
Returns all focus points
```

<a id="sym-854275"></a>

## FImageCenterTable::GetFocusPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 174 · prototype

```
UE_API TArray<FImageCenterFocusPoint> & FImageCenterTable::GetFocusPoints()
```

[Разбор связанной реализации](symbols-0854.md#sym-853538)

Комментарий исходника

```
Returns all focus points
```

<a id="sym-854276"></a>

## FImageCenterTable::GetFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 177 · prototype

```
UE_API TConstArrayView<FImageCenterFocusCurve> FImageCenterTable::GetFocusCurves() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853539)

Комментарий исходника

```
Returns all focus curves
```

<a id="sym-854277"></a>

## FImageCenterTable::GetFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 180 · prototype

```
UE_API TArray<FImageCenterFocusCurve> & FImageCenterTable::GetFocusCurves()
```

[Разбор связанной реализации](symbols-0854.md#sym-853540)

Комментарий исходника

```
Returns all focus curves
```

<a id="sym-854278"></a>

## FImageCenterTable::RemoveFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 183 · prototype

```
UE_API void FImageCenterTable::RemoveFocusPoint(float InFocus)
```

[Разбор связанной реализации](symbols-0854.md#sym-853544)

Комментарий исходника

```
Removes a focus point identified as InFocusIdentifier
```

<a id="sym-854279"></a>

## FImageCenterTable::HasFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 186 · prototype

```
UE_API bool FImageCenterTable::HasFocusPoint(float InFocus,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853545)

Комментарий исходника

```
Checks to see if there exists a focus point matching the specified focus value
```

<a id="sym-854280"></a>

## FImageCenterTable::ChangeFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 189 · prototype

```
UE_API void FImageCenterTable::ChangeFocusPoint(float InExistingFocus,float InNewFocus,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853546)

Комментарий исходника

```
Changes the value of a focus point
```

<a id="sym-854281"></a>

## FImageCenterTable::MergeFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 192 · prototype

```
UE_API void FImageCenterTable::MergeFocusPoint(float InSrcFocus,float InDestFocus,bool bReplaceExistingZoomPoints,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853547)

Комментарий исходника

```
Merges the points in the specified source focus into the specified destination focus
```

<a id="sym-854282"></a>

## FImageCenterTable::RemoveZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 195 · prototype

```
UE_API void FImageCenterTable::RemoveZoomPoint(float InFocus,float InZoom)
```

[Разбор связанной реализации](symbols-0854.md#sym-853548)

Комментарий исходника

```
Removes a zoom point from a focus point
```

<a id="sym-854283"></a>

## FImageCenterTable::HasZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 198 · prototype

```
UE_API bool FImageCenterTable::HasZoomPoint(float InFocus,float InZoom,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853549)

Комментарий исходника

```
Checks to see if there exists a zoom point matching the specified zoom and focus values
```

<a id="sym-854284"></a>

## FImageCenterTable::ChangeZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 201 · prototype

```
UE_API void FImageCenterTable::ChangeZoomPoint(float InFocus,float InExistingZoom,float InNewZoom,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853550)

Комментарий исходника

```
Changes the value of a zoom point
```

<a id="sym-854285"></a>

## FImageCenterTable::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 204 · prototype

```
UE_API bool FImageCenterTable::AddPoint(float InFocus,float InZoom,const FImageCenterInfo & InData,float InputTolerance,bool bIsCalibrationPoint)
```

[Разбор связанной реализации](symbols-0854.md#sym-853551)

Комментарий исходника

```
Adds a new point in the table
```

<a id="sym-854286"></a>

## FImageCenterTable::GetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 207 · prototype

```
UE_API bool FImageCenterTable::GetPoint(const float InFocus,const float InZoom,FImageCenterInfo & OutData,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853552)

Комментарий исходника

```
Get the point from the table
```

<a id="sym-854287"></a>

## FImageCenterTable::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 210 · prototype

```
UE_API bool FImageCenterTable::SetPoint(float InFocus,float InZoom,const FImageCenterInfo & InData,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853553)

Комментарий исходника

```
Set a new point into the table
```

<a id="sym-854288"></a>

## FImageCenterTable::BuildFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/ImageCenterTable.h, строка 213 · prototype

```
UE_API void FImageCenterTable::BuildFocusCurves()
```

[Разбор связанной реализации](symbols-0854.md#sym-853554)

Комментарий исходника

```
Builds the focus curves to match existing data in the table
```

<a id="sym-854289"></a>

## FNodalOffsetFocusPoint::GetFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 26 · function

```
float FNodalOffsetFocusPoint::GetFocus() const
```

AST · строки 26–26

```
26 Возвращает Focus
```

<a id="sym-854290"></a>

## FNodalOffsetFocusPoint::GetNumPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 27 · prototype

```
UE_API int32 FNodalOffsetFocusPoint::GetNumPoints() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853587)

<a id="sym-854291"></a>

## FNodalOffsetFocusPoint::GetZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 28 · prototype

```
UE_API float FNodalOffsetFocusPoint::GetZoom(int32 Index) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853588)

<a id="sym-854292"></a>

## FNodalOffsetFocusPoint::GetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 32 · prototype

```
UE_API bool FNodalOffsetFocusPoint::GetPoint(float InZoom,FNodalPointOffset & OutData,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853589)

Комментарий исходника

```
Returns data type copy value for a given float
```

<a id="sym-854293"></a>

## FNodalOffsetFocusPoint::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 35 · prototype

```
UE_API bool FNodalOffsetFocusPoint::AddPoint(float InZoom,const FNodalPointOffset & InData,float InputTolerance,bool bIsCalibrationPoint)
```

[Разбор связанной реализации](symbols-0854.md#sym-853590)

Комментарий исходника

```
Adds a new point at InZoom. Updates existing one if tolerance is met
```

<a id="sym-854294"></a>

## FNodalOffsetFocusPoint::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 38 · prototype

```
UE_API bool FNodalOffsetFocusPoint::SetPoint(float InZoom,const FNodalPointOffset & InData,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853591)

Комментарий исходника

```
Sets an existing point at InZoom. Updates existing one if tolerance is met
```

<a id="sym-854295"></a>

## FNodalOffsetFocusPoint::IsCalibrationPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 41 · function

```
bool FNodalOffsetFocusPoint::IsCalibrationPoint(float InZoom,float InputTolerance=KINDA_SMALL_NUMBER)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-854296"></a>

## FNodalOffsetFocusPoint::RemovePoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 44 · prototype

```
UE_API void FNodalOffsetFocusPoint::RemovePoint(float InZoomValue)
```

[Разбор связанной реализации](symbols-0854.md#sym-853592)

Комментарий исходника

```
Removes a point corresponding to specified zoom
```

<a id="sym-854297"></a>

## FNodalOffsetFocusPoint::IsEmpty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 47 · prototype

```
UE_API bool FNodalOffsetFocusPoint::IsEmpty() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853593)

Комментарий исходника

```
Returns true if there are no points
```

<a id="sym-854298"></a>

## FNodalOffsetFocusPoint::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 50 · prototype

```
UE_API const FRichCurve * FNodalOffsetFocusPoint::GetCurveForParameter(int32 InParameterIndex) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853594)

Комментарий исходника

```
Gets the curve for the specified parameter, or nullptr if the parameter index is invalid
```

<a id="sym-854299"></a>

## FNodalOffsetFocusPoint::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 53 · prototype

```
UE_API FRichCurve * FNodalOffsetFocusPoint::GetCurveForParameter(int32 InParameterIndex)
```

[Разбор связанной реализации](symbols-0854.md#sym-853595)

Комментарий исходника

```
Gets the curve for the specified parameter, or nullptr if the parameter index is invalid
```

<a id="sym-854300"></a>

## FNodalOffsetFocusCurve::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 84 · prototype

```
UE_API void FNodalOffsetFocusCurve::AddPoint(float InFocus,const FNodalPointOffset & InData,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853596)

Комментарий исходника

```
Adds a new point to the focus curve, or updates a matching existing point if one is found
```

<a id="sym-854301"></a>

## FNodalOffsetFocusCurve::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 87 · prototype

```
UE_API void FNodalOffsetFocusCurve::SetPoint(float InFocus,const FNodalPointOffset & InData,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853597)

Комментарий исходника

```
Updates an existing point if one is found
```

<a id="sym-854302"></a>

## FNodalOffsetFocusCurve::RemovePoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 90 · prototype

```
UE_API void FNodalOffsetFocusCurve::RemovePoint(float InFocus,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853598)

Комментарий исходника

```
Removes the point at the specified focus if one is found
```

<a id="sym-854303"></a>

## FNodalOffsetFocusCurve::ChangeFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 93 · prototype

```
UE_API void FNodalOffsetFocusCurve::ChangeFocus(float InExistingFocus,float InNewFocus,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853599)

Комментарий исходника

```
Changes the focus value of the point at the specified focus, if one is found
```

<a id="sym-854304"></a>

## FNodalOffsetFocusCurve::MergeFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 96 · prototype

```
UE_API void FNodalOffsetFocusCurve::MergeFocus(float InExistingFocus,float InNewFocus,bool bReplaceExisting,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853600)

Комментарий исходника

```
Changes the focus value of the point at the specified focus and optionally replaces any point at the new focus with the old point
```

<a id="sym-854305"></a>

## FNodalOffsetFocusCurve::IsEmpty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 99 · prototype

```
UE_API bool FNodalOffsetFocusCurve::IsEmpty() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853601)

Комментарий исходника

```
Gets whether the curve is empty
```

<a id="sym-854306"></a>

## FNodalOffsetFocusCurve::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 102 · prototype

```
UE_API const FRichCurve * FNodalOffsetFocusCurve::GetCurveForParameter(int32 InParameterIndex) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853602)

Комментарий исходника

```
Gets the curve for the specified parameter, or nullptr if the parameter index is invalid
```

<a id="sym-854307"></a>

## FNodalOffsetFocusCurve::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 105 · prototype

```
UE_API FRichCurve * FNodalOffsetFocusCurve::GetCurveForParameter(int32 InParameterIndex)
```

[Разбор связанной реализации](symbols-0854.md#sym-853603)

Комментарий исходника

```
Gets the curve for the specified parameter, or nullptr if the parameter index is invalid
```

<a id="sym-854308"></a>

## FNodalOffsetTable::FParameters::Compose

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 139 · function

```
int32 FNodalOffsetTable::FParameters::Compose(int32 InParameterIndex,EAxis::Type Axis)
```

AST · строки 139–139

```
139 Возвращает InParameterIndex * 3 + (Axis - 1)
```

<a id="sym-854309"></a>

## FNodalOffsetTable::FParameters::Decompose

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 142 · function

```
void FNodalOffsetTable::FParameters::Decompose(int32 InComposedIndex,int32 & OutParameterIndex,EAxis::Type & OutAxis)
```

AST · строки 142–146

```
144 Записывает в OutParameterIndex значение InComposedIndex / 3
145 Записывает в OutAxis значение (EAxis::Type)(InComposedIndex % 3 + 1)
```

<a id="sym-854310"></a>

## FNodalOffsetTable::FParameters::IsValidComposed

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 149 · function

```
bool FNodalOffsetTable::FParameters::IsValidComposed(int32 InComposedIndex)
```

AST · строки 149–149

```
149 Возвращает InComposedIndex >= 0 && InComposedIndex < 6
```

<a id="sym-854311"></a>

## FNodalOffsetTable::GetLinkedCategories

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 154 · prototype

```
UE_API TMap<ELensDataCategory,FLinkPointMetadata> FNodalOffsetTable::GetLinkedCategories() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853606)

Комментарий исходника

```
~ Begin FBaseDataTable Interface
```

<a id="sym-854312"></a>

## FNodalOffsetTable::DoesFocusPointExists

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 155 · prototype

```
UE_API bool FNodalOffsetTable::DoesFocusPointExists(float InFocus,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853637)

<a id="sym-854313"></a>

## FNodalOffsetTable::DoesZoomPointExists

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 156 · prototype

```
UE_API bool FNodalOffsetTable::DoesZoomPointExists(float InFocus,float InZoom,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853604)

<a id="sym-854314"></a>

## FNodalOffsetTable::GetBaseFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 157 · prototype

```
UE_API const FBaseFocusPoint * FNodalOffsetTable::GetBaseFocusPoint(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853605)

<a id="sym-854315"></a>

## FNodalOffsetTable::ForEachPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 162 · prototype

```
UE_API void FNodalOffsetTable::ForEachPoint(FFocusPointCallback InCallback) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853629)

Комментарий исходника

```
~ Begin FBaseDataTable Interface
```

<a id="sym-854316"></a>

## FNodalOffsetTable::GetFocusPointNum

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 163 · function

```
int32 FNodalOffsetTable::GetFocusPointNum() const
```

Возвращает результат FocusPoints.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–163

```
163 Возвращает FocusPoints.Num()
```

<a id="sym-854317"></a>

## FNodalOffsetTable::GetTotalPointNum

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 164 · prototype

```
UE_API int32 FNodalOffsetTable::GetTotalPointNum() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853607)

<a id="sym-854318"></a>

## FNodalOffsetTable::GetScriptStruct

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 165 · prototype

```
UE_API UScriptStruct * FNodalOffsetTable::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853608)

<a id="sym-854319"></a>

## FNodalOffsetTable::BuildParameterCurveAtFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 166 · prototype

```
UE_API bool FNodalOffsetTable::BuildParameterCurveAtFocus(float InFocus,int32 InParameterIndex,FRichCurve & OutCurve) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853609)

<a id="sym-854320"></a>

## FNodalOffsetTable::BuildParameterCurveAtZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 167 · prototype

```
UE_API bool FNodalOffsetTable::BuildParameterCurveAtZoom(float InZoom,int32 InParameterIndex,FRichCurve & OutCurve) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853610)

<a id="sym-854321"></a>

## FNodalOffsetTable::SetParameterCurveKeysAtFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 168 · prototype

```
UE_API void FNodalOffsetTable::SetParameterCurveKeysAtFocus(float InFocus,int32 InParameterIndex,const FRichCurve & InSourceCurve,TArrayView<const FKeyHandle> InKeys)
```

[Разбор связанной реализации](symbols-0854.md#sym-853611)

<a id="sym-854322"></a>

## FNodalOffsetTable::SetParameterCurveKeysAtZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 169 · prototype

```
UE_API void FNodalOffsetTable::SetParameterCurveKeysAtZoom(float InZoom,int32 InParameterIndex,const FRichCurve & InSourceCurve,TArrayView<const FKeyHandle> InKeys)
```

[Разбор связанной реализации](symbols-0854.md#sym-853613)

<a id="sym-854323"></a>

## FNodalOffsetTable::CanEditCurveKeyPositions

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 170 · function

```
bool FNodalOffsetTable::CanEditCurveKeyPositions(int32 InParameterIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 170–170

```
170 Возвращает true
```

<a id="sym-854324"></a>

## FNodalOffsetTable::CanEditCurveKeyAttributes

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 171 · function

```
bool FNodalOffsetTable::CanEditCurveKeyAttributes(int32 InParameterIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 171–171

```
171 Возвращает true
```

<a id="sym-854325"></a>

## FNodalOffsetTable::GetParameterValueLabel

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 172 · prototype

```
UE_API FText FNodalOffsetTable::GetParameterValueLabel(int32 InParameterIndex) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853615)

<a id="sym-854326"></a>

## FNodalOffsetTable::GetParameterValueUnitLabel

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 173 · prototype

```
UE_API FText FNodalOffsetTable::GetParameterValueUnitLabel(int32 InParameterIndex) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853616)

<a id="sym-854327"></a>

## FNodalOffsetTable::GetFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 177 · prototype

```
UE_API const FNodalOffsetFocusPoint * FNodalOffsetTable::GetFocusPoint(float InFocus,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853617)

Комментарий исходника

```
Returns const point for a given focus
```

<a id="sym-854328"></a>

## FNodalOffsetTable::GetFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 180 · prototype

```
UE_API FNodalOffsetFocusPoint * FNodalOffsetTable::GetFocusPoint(float InFocus,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853619)

Комментарий исходника

```
Returns point for a given focus
```

<a id="sym-854329"></a>

## FNodalOffsetTable::GetFocusCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 183 · prototype

```
UE_API const FNodalOffsetFocusCurve * FNodalOffsetTable::GetFocusCurve(float InZoom,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853621)

Комментарий исходника

```
Gets the focus curve for the specified zoom, or nullptr if none were found
```

<a id="sym-854330"></a>

## FNodalOffsetTable::GetFocusCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 186 · prototype

```
UE_API FNodalOffsetFocusCurve * FNodalOffsetTable::GetFocusCurve(float InZoom,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853623)

Комментарий исходника

```
Gets the focus curve for the specified zoom, or nullptr if none were found
```

<a id="sym-854331"></a>

## FNodalOffsetTable::GetFocusPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 189 · prototype

```
UE_API TConstArrayView<FNodalOffsetFocusPoint> FNodalOffsetTable::GetFocusPoints() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853625)

Комментарий исходника

```
Returns all focus points
```

<a id="sym-854332"></a>

## FNodalOffsetTable::GetFocusPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 192 · prototype

```
UE_API TArray<FNodalOffsetFocusPoint> & FNodalOffsetTable::GetFocusPoints()
```

[Разбор связанной реализации](symbols-0854.md#sym-853626)

Комментарий исходника

```
Returns all focus points
```

<a id="sym-854333"></a>

## FNodalOffsetTable::GetFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 195 · prototype

```
UE_API TConstArrayView<FNodalOffsetFocusCurve> FNodalOffsetTable::GetFocusCurves() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853627)

Комментарий исходника

```
Returns all focus curves
```

<a id="sym-854334"></a>

## FNodalOffsetTable::GetFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 198 · prototype

```
UE_API TArray<FNodalOffsetFocusCurve> & FNodalOffsetTable::GetFocusCurves()
```

[Разбор связанной реализации](symbols-0854.md#sym-853628)

Комментарий исходника

```
Returns all focus curves
```

<a id="sym-854335"></a>

## FNodalOffsetTable::RemoveFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 201 · prototype

```
UE_API void FNodalOffsetTable::RemoveFocusPoint(float InFocus)
```

[Разбор связанной реализации](symbols-0854.md#sym-853630)

Комментарий исходника

```
Removes a focus point identified as InFocusIdentifier
```

<a id="sym-854336"></a>

## FNodalOffsetTable::HasFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 204 · prototype

```
UE_API bool FNodalOffsetTable::HasFocusPoint(float InFocus,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853631)

Комментарий исходника

```
Checks to see if there exists a focus point matching the specified focus value
```

<a id="sym-854337"></a>

## FNodalOffsetTable::ChangeFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 207 · prototype

```
UE_API void FNodalOffsetTable::ChangeFocusPoint(float InExistingFocus,float InNewFocus,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853632)

Комментарий исходника

```
Changes the value of a focus point
```

<a id="sym-854338"></a>

## FNodalOffsetTable::MergeFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 210 · prototype

```
UE_API void FNodalOffsetTable::MergeFocusPoint(float InSrcFocus,float InDestFocus,bool bReplaceExistingZoomPoints,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853633)

Комментарий исходника

```
Merges the points in the specified source focus into the specified destination focus
```

<a id="sym-854339"></a>

## FNodalOffsetTable::RemoveZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 213 · prototype

```
UE_API void FNodalOffsetTable::RemoveZoomPoint(float InFocus,float InZoom)
```

[Разбор связанной реализации](symbols-0854.md#sym-853634)

Комментарий исходника

```
Removes a zoom point from a focus point
```

<a id="sym-854340"></a>

## FNodalOffsetTable::HasZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 216 · prototype

```
UE_API bool FNodalOffsetTable::HasZoomPoint(float InFocus,float InZoom,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853635)

Комментарий исходника

```
Checks to see if there exists a zoom point matching the specified zoom and focus values
```

<a id="sym-854341"></a>

## FNodalOffsetTable::ChangeZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 219 · prototype

```
UE_API void FNodalOffsetTable::ChangeZoomPoint(float InFocus,float InExistingZoom,float InNewZoom,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853636)

Комментарий исходника

```
Changes the value of a zoom point
```

<a id="sym-854342"></a>

## FNodalOffsetTable::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 222 · prototype

```
UE_API bool FNodalOffsetTable::AddPoint(float InFocus,float InZoom,const FNodalPointOffset & InData,float InputTolerance,bool bIsCalibrationPoint)
```

[Разбор связанной реализации](symbols-0854.md#sym-853638)

Комментарий исходника

```
Adds a new point in the table
```

<a id="sym-854343"></a>

## FNodalOffsetTable::GetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 225 · prototype

```
UE_API bool FNodalOffsetTable::GetPoint(const float InFocus,const float InZoom,FNodalPointOffset & OutData,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853639)

Комментарий исходника

```
Get the point from the table
```

<a id="sym-854344"></a>

## FNodalOffsetTable::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 228 · prototype

```
UE_API bool FNodalOffsetTable::SetPoint(float InFocus,float InZoom,const FNodalPointOffset & InData,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853640)

Комментарий исходника

```
Set a new point into the table
```

<a id="sym-854345"></a>

## FNodalOffsetTable::BuildFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/NodalOffsetTable.h, строка 231 · prototype

```
UE_API void FNodalOffsetTable::BuildFocusCurves()
```

[Разбор связанной реализации](symbols-0854.md#sym-853641)

Комментарий исходника

```
Builds the focus curves to match existing data in the table
```

<a id="sym-854346"></a>

## FSTMapFocusPoint::GetFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 78 · function

```
float FSTMapFocusPoint::GetFocus() const
```

AST · строки 78–78

```
78 Возвращает Focus
```

<a id="sym-854347"></a>

## FSTMapFocusPoint::GetNumPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 79 · prototype

```
UE_API int32 FSTMapFocusPoint::GetNumPoints() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853642)

<a id="sym-854348"></a>

## FSTMapFocusPoint::GetZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 80 · prototype

```
UE_API float FSTMapFocusPoint::GetZoom(int32 Index) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853643)

<a id="sym-854349"></a>

## FSTMapFocusPoint::GetZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 84 · prototype

```
UE_API const FSTMapZoomPoint * FSTMapFocusPoint::GetZoomPoint(float InZoom) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853644)

Комментарий исходника

```
Returns const point for a given zoom
```

<a id="sym-854350"></a>

## FSTMapFocusPoint::GetZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 87 · prototype

```
UE_API FSTMapZoomPoint * FSTMapFocusPoint::GetZoomPoint(float InZoom)
```

[Разбор связанной реализации](symbols-0854.md#sym-853646)

Комментарий исходника

```
Returns point for a given focus
```

<a id="sym-854351"></a>

## FSTMapFocusPoint::GetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 90 · prototype

```
UE_API bool FSTMapFocusPoint::GetPoint(float InZoom,FSTMapInfo & OutData,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853648)

Комментарий исходника

```
Returns zoom value for a given float
```

<a id="sym-854352"></a>

## FSTMapFocusPoint::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 93 · prototype

```
UE_API bool FSTMapFocusPoint::AddPoint(float InZoom,const FSTMapInfo & InData,float InputTolerance,bool bIsCalibrationPoint)
```

[Разбор связанной реализации](symbols-0854.md#sym-853649)

Комментарий исходника

```
Adds a new point at InZoom. Updates existing one if tolerance is met
```

<a id="sym-854353"></a>

## FSTMapFocusPoint::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 96 · prototype

```
UE_API bool FSTMapFocusPoint::SetPoint(float InZoom,const FSTMapInfo & InData,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853650)

Комментарий исходника

```
Sets an existing point at InZoom. Updates existing one if tolerance is met
```

<a id="sym-854354"></a>

## FSTMapFocusPoint::IsCalibrationPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 99 · prototype

```
UE_API bool FSTMapFocusPoint::IsCalibrationPoint(float InZoom,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853651)

Комментарий исходника

```
Gets whether the point at InZoom is a calibration point.
```

<a id="sym-854355"></a>

## FSTMapFocusPoint::RemovePoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 102 · prototype

```
UE_API void FSTMapFocusPoint::RemovePoint(float InZoomValue)
```

[Разбор связанной реализации](symbols-0854.md#sym-853652)

Комментарий исходника

```
Removes a point corresponding to specified zoom
```

<a id="sym-854356"></a>

## FSTMapFocusPoint::IsEmpty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 105 · prototype

```
UE_API bool FSTMapFocusPoint::IsEmpty() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853654)

Комментарий исходника

```
Returns true if this point is empty
```

<a id="sym-854357"></a>

## FSTMapFocusCurve::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 130 · prototype

```
UE_API void FSTMapFocusCurve::AddPoint(float InFocus,const FSTMapInfo & InData,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853655)

Комментарий исходника

```
Adds a new point to the focus curve, or updates a matching existing point if one is found
```

<a id="sym-854358"></a>

## FSTMapFocusCurve::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 133 · prototype

```
UE_API void FSTMapFocusCurve::SetPoint(float InFocus,const FSTMapInfo & InData,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853656)

Комментарий исходника

```
Updates an existing point if one is found
```

<a id="sym-854359"></a>

## FSTMapFocusCurve::RemovePoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 136 · prototype

```
UE_API void FSTMapFocusCurve::RemovePoint(float InFocus,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853657)

Комментарий исходника

```
Removes the point at the specified focus if one is found
```

<a id="sym-854360"></a>

## FSTMapFocusCurve::ChangeFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 139 · prototype

```
UE_API void FSTMapFocusCurve::ChangeFocus(float InExistingFocus,float InNewFocus,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853658)

Комментарий исходника

```
Changes the focus value of the point at the specified focus, if one is found
```

<a id="sym-854361"></a>

## FSTMapFocusCurve::MergeFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 142 · prototype

```
UE_API void FSTMapFocusCurve::MergeFocus(float InExistingFocus,float InNewFocus,bool bReplaceExisting,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853659)

Комментарий исходника

```
Changes the focus value of the point at the specified focus and optionally replaces any point at the new focus with the old point
```

<a id="sym-854362"></a>

## FSTMapFocusCurve::IsEmpty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 145 · prototype

```
UE_API bool FSTMapFocusCurve::IsEmpty() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853660)

Комментарий исходника

```
Gets whether the curve is empty
```

<a id="sym-854363"></a>

## FSTMapTable::GetLinkedCategories

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 170 · prototype

```
UE_API TMap<ELensDataCategory,FLinkPointMetadata> FSTMapTable::GetLinkedCategories() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853690)

Комментарий исходника

```
~ Begin FBaseDataTable Interface
```

<a id="sym-854364"></a>

## FSTMapTable::DoesFocusPointExists

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 171 · prototype

```
UE_API bool FSTMapTable::DoesFocusPointExists(float InFocus,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853662)

<a id="sym-854365"></a>

## FSTMapTable::DoesZoomPointExists

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 172 · prototype

```
UE_API bool FSTMapTable::DoesZoomPointExists(float InFocus,float InZoom,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853663)

<a id="sym-854366"></a>

## FSTMapTable::GetBaseFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 173 · prototype

```
UE_API const FBaseFocusPoint * FSTMapTable::GetBaseFocusPoint(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853664)

<a id="sym-854367"></a>

## FSTMapTable::ForEachPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 178 · prototype

```
UE_API void FSTMapTable::ForEachPoint(FFocusPointCallback InCallback) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853661)

Комментарий исходника

```
~ Begin FBaseDataTable Interface
```

<a id="sym-854368"></a>

## FSTMapTable::GetFocusPointNum

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 179 · function

```
int32 FSTMapTable::GetFocusPointNum() const
```

Возвращает результат FocusPoints.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает FocusPoints.Num()
```

<a id="sym-854369"></a>

## FSTMapTable::GetTotalPointNum

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 180 · prototype

```
UE_API int32 FSTMapTable::GetTotalPointNum() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853665)

<a id="sym-854370"></a>

## FSTMapTable::GetScriptStruct

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 181 · prototype

```
UE_API UScriptStruct * FSTMapTable::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853666)

<a id="sym-854371"></a>

## FSTMapTable::BuildParameterCurveAtFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 182 · prototype

```
UE_API bool FSTMapTable::BuildParameterCurveAtFocus(float InFocus,int32 ParameterIndex,FRichCurve & OutCurve) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853667)

<a id="sym-854372"></a>

## FSTMapTable::BuildParameterCurveAtZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 183 · prototype

```
UE_API bool FSTMapTable::BuildParameterCurveAtZoom(float InZoom,int32 ParameterIndex,FRichCurve & OutCurve) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853668)

<a id="sym-854373"></a>

## FSTMapTable::SetParameterCurveKeysAtFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 184 · prototype

```
UE_API void FSTMapTable::SetParameterCurveKeysAtFocus(float InFocus,int32 InParameterIndex,const FRichCurve & InSourceCurve,TArrayView<const FKeyHandle> InKeys)
```

[Разбор связанной реализации](symbols-0854.md#sym-853669)

<a id="sym-854374"></a>

## FSTMapTable::SetParameterCurveKeysAtZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 185 · prototype

```
UE_API void FSTMapTable::SetParameterCurveKeysAtZoom(float InZoom,int32 InParameterIndex,const FRichCurve & InSourceCurve,TArrayView<const FKeyHandle> InKeys)
```

[Разбор связанной реализации](symbols-0854.md#sym-853670)

<a id="sym-854375"></a>

## FSTMapTable::CanEditCurveKeyPositions

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 186 · function

```
bool FSTMapTable::CanEditCurveKeyPositions(int32 InParameterIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 186–186

```
186 Возвращает false
```

<a id="sym-854376"></a>

## FSTMapTable::CanEditCurveKeyAttributes

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 187 · function

```
bool FSTMapTable::CanEditCurveKeyAttributes(int32 InParameterIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 187–187

```
187 Возвращает true
```

<a id="sym-854377"></a>

## FSTMapTable::GetFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 191 · prototype

```
UE_API const FSTMapFocusPoint * FSTMapTable::GetFocusPoint(float InFocus,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853671)

Комментарий исходника

```
Returns const point for a given focus
```

<a id="sym-854378"></a>

## FSTMapTable::GetFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 194 · prototype

```
UE_API FSTMapFocusPoint * FSTMapTable::GetFocusPoint(float InFocus,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853673)

Комментарий исходника

```
Returns point for a given focus
```

<a id="sym-854379"></a>

## FSTMapTable::GetFocusCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 197 · prototype

```
UE_API const FSTMapFocusCurve * FSTMapTable::GetFocusCurve(float InZoom,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853675)

Комментарий исходника

```
Gets the focus curve for the specified zoom, or nullptr if none were found
```

<a id="sym-854380"></a>

## FSTMapTable::GetFocusCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 200 · prototype

```
UE_API FSTMapFocusCurve * FSTMapTable::GetFocusCurve(float InZoom,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853677)

Комментарий исходника

```
Gets the focus curve for the specified zoom, or nullptr if none were found
```

<a id="sym-854381"></a>

## FSTMapTable::GetFocusPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 203 · prototype

```
UE_API TConstArrayView<FSTMapFocusPoint> FSTMapTable::GetFocusPoints() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853679)

Комментарий исходника

```
Returns all focus points
```

<a id="sym-854382"></a>

## FSTMapTable::GetFocusPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 206 · prototype

```
UE_API TArrayView<FSTMapFocusPoint> FSTMapTable::GetFocusPoints()
```

[Разбор связанной реализации](symbols-0854.md#sym-853680)

Комментарий исходника

```
Returns all focus points
```

<a id="sym-854383"></a>

## FSTMapTable::GetFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 209 · prototype

```
UE_API TConstArrayView<FSTMapFocusCurve> FSTMapTable::GetFocusCurves() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853681)

Комментарий исходника

```
Returns all focus curves
```

<a id="sym-854384"></a>

## FSTMapTable::GetFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 212 · prototype

```
UE_API TArray<FSTMapFocusCurve> & FSTMapTable::GetFocusCurves()
```

[Разбор связанной реализации](symbols-0854.md#sym-853682)

Комментарий исходника

```
Returns all focus curves
```

<a id="sym-854385"></a>

## FSTMapTable::RemoveFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 215 · prototype

```
UE_API void FSTMapTable::RemoveFocusPoint(float InFocus)
```

[Разбор связанной реализации](symbols-0854.md#sym-853683)

Комментарий исходника

```
Removes a focus point identified as InFocusIdentifier
```

<a id="sym-854386"></a>

## FSTMapTable::HasFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 218 · prototype

```
UE_API bool FSTMapTable::HasFocusPoint(float InFocus,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853684)

Комментарий исходника

```
Checks to see if there exists a focus point matching the specified focus value
```

<a id="sym-854387"></a>

## FSTMapTable::ChangeFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 221 · prototype

```
UE_API void FSTMapTable::ChangeFocusPoint(float InExistingFocus,float InNewFocus,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853685)

Комментарий исходника

```
Changes the value of a focus point
```

<a id="sym-854388"></a>

## FSTMapTable::MergeFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 224 · prototype

```
UE_API void FSTMapTable::MergeFocusPoint(float InSrcFocus,float InDestFocus,bool bReplaceExistingZoomPoints,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853686)

Комментарий исходника

```
Merges the points in the specified source focus into the specified destination focus
```

<a id="sym-854389"></a>

## FSTMapTable::RemoveZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 227 · prototype

```
UE_API void FSTMapTable::RemoveZoomPoint(float InFocus,float InZoom)
```

[Разбор связанной реализации](symbols-0854.md#sym-853687)

Комментарий исходника

```
Removes a zoom point from a focus point
```

<a id="sym-854390"></a>

## FSTMapTable::HasZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 230 · prototype

```
UE_API bool FSTMapTable::HasZoomPoint(float InFocus,float InZoom,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853688)

Комментарий исходника

```
Checks to see if there exists a zoom point matching the specified zoom and focus values
```

<a id="sym-854391"></a>

## FSTMapTable::ChangeZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 233 · prototype

```
UE_API void FSTMapTable::ChangeZoomPoint(float InFocus,float InExistingZoom,float InNewZoom,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853689)

Комментарий исходника

```
Changes the value of a zoom point
```

<a id="sym-854392"></a>

## FSTMapTable::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 236 · prototype

```
UE_API bool FSTMapTable::AddPoint(float InFocus,float InZoom,const FSTMapInfo & InData,float InputTolerance,bool bIsCalibrationPoint)
```

[Разбор связанной реализации](symbols-0854.md#sym-853691)

Комментарий исходника

```
Adds a new point in the table
```

<a id="sym-854393"></a>

## FSTMapTable::GetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 239 · prototype

```
UE_API bool FSTMapTable::GetPoint(const float InFocus,const float InZoom,FSTMapInfo & OutData,float InputTolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853692)

Комментарий исходника

```
Get the point from the table
```

<a id="sym-854394"></a>

## FSTMapTable::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 242 · prototype

```
UE_API bool FSTMapTable::SetPoint(float InFocus,float InZoom,const FSTMapInfo & InData,float InputTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0854.md#sym-853693)

Комментарий исходника

```
Set a new point into the table
```

<a id="sym-854395"></a>

## FSTMapTable::BuildFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/Tables/STMapTable.h, строка 245 · prototype

```
UE_API void FSTMapTable::BuildFocusCurves()
```

[Разбор связанной реализации](symbols-0854.md#sym-853694)

Комментарий исходника

```
Builds the focus curves to match existing data in the table
```

<a id="sym-854396"></a>

## FCalibrationPointComponentDetails::MakeInstance

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/CalibrationPointComponentDetails.cpp, строка 14 · function

```
TSharedRef<IDetailCustomization> FCalibrationPointComponentDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FCalibrationPointComponentDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает MakeShareable(new FCalibrationPointComponentDetails)
```

<a id="sym-854397"></a>

## FCalibrationPointComponentDetails::CustomizeDetails

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/CalibrationPointComponentDetails.cpp, строка 19 · function

```
void FCalibrationPointComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 19–39

```
21 Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory("Calibration");
23 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjectsList = DetailBuilder.GetSelectedObjects();
25 Объявляет — FCameraCalibrationCoreEditorModule& CameraCalibrationCoreEditorModule = FModuleManager::Get().LoadModuleChecked<FCameraCalibrationCoreEditorModule>("CameraCalibrationCoreEditor");
28 Перебор — for (TWeakPtr<ICalibrationPointComponentDetailsRow>& RowGenerator : CameraCalibrationCoreEditorModule.GetRegisteredCalibrationPointComponentDetailsRows())
30   Если (!RowGenerator.IsValid())
32     Переходит к следующей итерации — continue;
35   Объявляет — FDetailWidgetRow& WidgetRow = Category.AddCustomRow(RowGenerator.Pin()->GetSearchString(), RowGenerator.Pin()->IsAdvanced());
37   Вызывает RowGenerator.Pin()->CustomizeRow(WidgetRow, SelectedObjectsList)
```

<a id="sym-854398"></a>

## FCalibrationPointComponentDetails::MakeInstance

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/CalibrationPointComponentDetails.h, строка 15 · prototype

```
TSharedRef<IDetailCustomization> FCalibrationPointComponentDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0855.md#sym-854396)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-854399"></a>

## FCalibrationPointComponentDetails::CustomizeDetails

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/CalibrationPointComponentDetails.h, строка 18 · prototype

```
void FCalibrationPointComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0855.md#sym-854397)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it */
static TSharedRef<IDetailCustomization> MakeInstance();

//~ Begin IDetailCustomization interface
```

<a id="sym-854400"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/CameraCalibrationCoreEditorLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCameraCalibrationCoreEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-854401"></a>

## LLM_DEFINE_TAG

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/CameraCalibrationCoreEditorModule.cpp, строка 20 · prototype

```
LLM_DEFINE_TAG(CameraCalibrationCore_CameraCalibrationCoreEditor)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-854402"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/CameraCalibrationCoreEditorModule.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY(LogCameraCalibrationCoreEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-854403"></a>

## FCameraCalibrationCoreEditorModule::StartupModule

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/CameraCalibrationCoreEditorModule.cpp, строка 26 · function

```
void FCameraCalibrationCoreEditorModule::StartupModule()
```

AST · строки 26–40

```
28 Вызывает LLM_SCOPE_BYTAG(CameraCalibrationCore_CameraCalibrationCoreEditor)
30 Вызывает FCameraCalibrationCoreEditorStyle::Get()
32 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
34 Вызывает PropertyEditorModule.RegisterCustomClassLayout( UCalibrationPointComponent::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FCalibrationPointComponentDetails::MakeInstance) )
39 Вызывает RegisterPlacementModeItems()
```

<a id="sym-854404"></a>

## FCameraCalibrationCoreEditorModule::ShutdownModule

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/CameraCalibrationCoreEditorModule.cpp, строка 42 · function

```
void FCameraCalibrationCoreEditorModule::ShutdownModule()
```

AST · строки 42–54

```
44 Вызывает LLM_SCOPE_BYTAG(CameraCalibrationCore_CameraCalibrationCoreEditor)
46 Если (!IsEngineExitRequested() && GEditor && UObjectInitialized())
48   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
50   Вызывает PropertyModule.UnregisterCustomClassLayout(UCalibrationPointComponent::StaticClass()->GetFName())
52   Вызывает UnregisterPlacementModeItems()
```

<a id="sym-854405"></a>

## FCameraCalibrationCoreEditorModule::UnregisterPlacementModeItems

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/CameraCalibrationCoreEditorModule.cpp, строка 56 · function

```
void FCameraCalibrationCoreEditorModule::UnregisterPlacementModeItems()
```

AST · строки 56–69

```
58 Объявляет — IPlacementModeModule& PlacementModeModule = IPlacementModeModule::Get();
60 Перебор — for (TOptional<FPlacementModeID>& PlaceActor : PlaceActors)
62   Если (PlaceActor.IsSet())
64     Вызывает PlacementModeModule.UnregisterPlaceableItem(*PlaceActor)
68 Вызывает PlaceActors.Empty()
```

<a id="sym-854406"></a>

## FCameraCalibrationCoreEditorModule::GetVirtualProductionCategoryRegisteredInfo

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/CameraCalibrationCoreEditorModule.cpp, строка 71 · function

```
const FPlacementCategoryInfo * FCameraCalibrationCoreEditorModule::GetVirtualProductionCategoryRegisteredInfo() const
```

AST · строки 71–93

```
73 Объявляет — IPlacementModeModule& PlacementModeModule = IPlacementModeModule::Get();
75 Если (const FPlacementCategoryInfo* RegisteredInfo = PlacementModeModule.GetRegisteredPlacementCategory(FLevelEditorOutlinerBuiltInCategories::VirtualProduction()))
77   Возвращает RegisteredInfo
79 Иначе
81   Объявляет — FPlacementCategoryInfo Info( LOCTEXT("VirtualProductionCategoryName", "Virtual Production"), FSlateIcon(FCameraCalibrationCoreEditorStyle::Get().GetStyleSetName(), "PlacementBrowser.Icons.VirtualProduction"), FLevelEditorOutlinerBuiltInCategories::VirtualProduction(), TEXT("PMVirtualProduction"), 25 // Determines where the category shows up in the list with respect to the others. );
88   Записывает в Info.ShortDisplayName значение LOCTEXT("VirtualProductionShortCategoryName", "VP")
89   Вызывает IPlacementModeModule::Get().RegisterPlacementCategory(Info)
91   Возвращает PlacementModeModule.GetRegisteredPlacementCategory(FLevelEditorOutlinerBuiltInCategories::VirtualProduction())
```

<a id="sym-854407"></a>

## FCameraCalibrationCoreEditorModule::RegisterPlacementModeItems

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/CameraCalibrationCoreEditorModule.cpp, строка 95 · function

```
void FCameraCalibrationCoreEditorModule::RegisterPlacementModeItems()
```

AST с фрагментами · строки 95–136

```
97 Объявляет — auto RegisterPlaceActors = [&]() -> void { LLM_SCOPE_BYTAG(CameraCalibrationCore_CameraCalibrationCoreEditor) if (!GEditor) { return; } const FPlacementCategoryInfo* Info = GetVirtualProductionCategoryRegisteredInfo(); if (!Info) { UE_LOGF(LogCameraCalibrationCoreEditor, Warning, "Could not find or create VirtualProduction Place Actor Category"); return; } // Register the Checkerboard PlaceActors.Add(IPlacementModeModule::Get().RegisterPlaceableItem(Info->UniqueHandle, MakeShared<FPlaceableItem>( *ACameraCalibrationCheckerboard::StaticClass(), FAssetData(ACameraCalibrationCheckerboard::StaticClass()), NAME_None, NAME_None, TOptional<FLinearColor>(), TOptional<int32>(), NSLOCTEXT("PlacementMode", "Checkerboard", "Checkerboard") ))); };
125 Если (FApp::CanEverRender())
127   Если (GEngine && GEngine->IsInitialized())
129     Вызывает RegisterPlaceActors()
131   Иначе
133     Записывает в PostEngineInitHandle значение FCoreDelegates::GetOnPostEngineInit().AddLambda(RegisterPlaceActors)
```

<a id="sym-854408"></a>

## FCameraCalibrationCoreEditorModule::RegisterPlacementModeItems::__anon4fa7062e0102

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/CameraCalibrationCoreEditorModule.cpp, строка 98 · function

```
void FCameraCalibrationCoreEditorModule::RegisterPlacementModeItems::__anon4fa7062e0102()
```

Лямбда AST с фрагментами · строки 98–123

```
97 Захват лямбды — [&]
99 Вызывает LLM_SCOPE_BYTAG(CameraCalibrationCore_CameraCalibrationCoreEditor)
100 Если (!GEditor)
102   Завершает вызов без значения
105 Объявляет — const FPlacementCategoryInfo* Info = GetVirtualProductionCategoryRegisteredInfo();
107 Если (!Info)
109   Вызывает UE_LOGF(LogCameraCalibrationCoreEditor, Warning, "Could not find or create VirtualProduction Place Actor Category")
110   Завершает вызов без значения
114 Вызывает PlaceActors.Add(IPlacementModeModule::Get().RegisterPlaceableItem(Info->UniqueHandle, MakeShared<FPlaceableItem>( *ACameraCalibrationCheckerboard::StaticClass(), FAssetData(ACameraCalibrationCheckerboard::StaticClass()), NAME_None, NAME_None, TOptional<FLinearColor>(), TOptional<int32>(), NSLOCTEXT("PlacementMode", "Checkerboard", "Checkerboard") )))
```

<a id="sym-854409"></a>

## FCameraCalibrationCoreEditorModule::RegisterCalibrationPointDetailsRow

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/CameraCalibrationCoreEditorModule.cpp, строка 138 · function

```
void FCameraCalibrationCoreEditorModule::RegisterCalibrationPointDetailsRow(const TWeakPtr<ICalibrationPointComponentDetailsRow> Row)
```

AST · строки 138–151

```
141 Вызывает RegisteredCalibrationPointComponentDetailsRows.RemoveAll([](TWeakPtr<ICalibrationPointComponentDetailsRow> Elem) { return !Elem.IsValid(); })
145 Если (!Row.IsValid() || RegisteredCalibrationPointComponentDetailsRows.Contains(Row))
147   Завершает вызов без значения
150 Вызывает RegisteredCalibrationPointComponentDetailsRows.Add(Row)
```

<a id="sym-854410"></a>

## FCameraCalibrationCoreEditorModule::RegisterCalibrationPointDetailsRow::__anon4fa7062e0202

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/CameraCalibrationCoreEditorModule.cpp, строка 141 · function

```
FCameraCalibrationCoreEditorModule::RegisterCalibrationPointDetailsRow::__anon4fa7062e0202(TWeakPtr<ICalibrationPointComponentDetailsRow> Elem)
```

Лямбда AST · строки 141–143

```
141 Захват лямбды — []
142 Возвращает !Elem.IsValid()
```

<a id="sym-854411"></a>

## FCameraCalibrationCoreEditorModule::UnregisterCalibrationPointDetailsRow

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/CameraCalibrationCoreEditorModule.cpp, строка 153 · function

```
void FCameraCalibrationCoreEditorModule::UnregisterCalibrationPointDetailsRow(const TWeakPtr<ICalibrationPointComponentDetailsRow> Row)
```

AST · строки 153–166

```
156 Вызывает RegisteredCalibrationPointComponentDetailsRows.RemoveAll([](TWeakPtr<ICalibrationPointComponentDetailsRow> Elem) { return !Elem.IsValid(); })
160 Если (!Row.IsValid())
162   Завершает вызов без значения
165 Вызывает RegisteredCalibrationPointComponentDetailsRows.Remove(Row)
```

<a id="sym-854412"></a>

## FCameraCalibrationCoreEditorModule::UnregisterCalibrationPointDetailsRow::__anon4fa7062e0302

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/CameraCalibrationCoreEditorModule.cpp, строка 156 · function

```
FCameraCalibrationCoreEditorModule::UnregisterCalibrationPointDetailsRow::__anon4fa7062e0302(TWeakPtr<ICalibrationPointComponentDetailsRow> Elem)
```

Лямбда AST · строки 156–158

```
156 Захват лямбды — []
157 Возвращает !Elem.IsValid()
```

<a id="sym-854413"></a>

## FCameraCalibrationCoreEditorModule::GetRegisteredCalibrationPointComponentDetailsRows

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/CameraCalibrationCoreEditorModule.cpp, строка 168 · function

```
TArray<TWeakPtr<ICalibrationPointComponentDetailsRow>> FCameraCalibrationCoreEditorModule::GetRegisteredCalibrationPointComponentDetailsRows()
```

AST · строки 168–171

```
170 Возвращает RegisteredCalibrationPointComponentDetailsRows
```

<a id="sym-854414"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/CameraCalibrationCoreEditorModule.cpp, строка 173 · prototype

```
IMPLEMENT_MODULE(FCameraCalibrationCoreEditorModule,CameraCalibrationCoreEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-854415"></a>

## FCameraCalibrationCoreEditorStyle::FCameraCalibrationCoreEditorStyle

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/CameraCalibrationCoreEditorStyle.h, строка 19 · function

```
FCameraCalibrationCoreEditorStyle::FCameraCalibrationCoreEditorStyle()
```

AST · строки 19–28

```
19 Инициализирует — : FSlateStyleSet("CameraCalibrationCoreEditorStyle")
21 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
24 Вызывает SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate/"))
25 Вызывает Set("PlacementBrowser.Icons.VirtualProduction", new IMAGE_BRUSH_SVG("Starship/Common/VirtualProduction", Icon16x16))
27 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-854416"></a>

## FCameraCalibrationCoreEditorStyle::~FCameraCalibrationCoreEditorStyle

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/CameraCalibrationCoreEditorStyle.h, строка 31 · function

```
FCameraCalibrationCoreEditorStyle::~FCameraCalibrationCoreEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-854417"></a>

## FCameraCalibrationCoreEditorStyle::Get

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/CameraCalibrationCoreEditorStyle.h, строка 36 · function

```
FCameraCalibrationCoreEditorStyle & FCameraCalibrationCoreEditorStyle::Get()
```

Границы Ctags · строки 36–40

```
38 Объявляет — static FCameraCalibrationCoreEditorStyle Inst;
39 Возвращает Inst
```

<a id="sym-854418"></a>

## FLensDistortionStateDetailCustomization::FLensDistortionStateDetailCustomization

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/LensDistortionStateDetailCustomization.cpp, строка 10 · function

```
FLensDistortionStateDetailCustomization::FLensDistortionStateDetailCustomization(TSubclassOf<ULensModel> InLensModel)
```

AST · строки 10–13

```
11 Инициализирует — : LensModel(InLensModel)
12 Пустое тело функции.
```

<a id="sym-854419"></a>

## FLensDistortionStateDetailCustomization::CustomizeHeader

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/LensDistortionStateDetailCustomization.cpp, строка 15 · function

```
void FLensDistortionStateDetailCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 15–27

```
17 Объявляет — TSharedPtr<IPropertyUtilities> PropertyUtils = CustomizationUtils.GetPropertyUtilities();
19 Операция — HeaderRow.NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ InPropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-854420"></a>

## FLensDistortionStateDetailCustomization::CustomizeChildren

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/LensDistortionStateDetailCustomization.cpp, строка 29 · function

```
void FLensDistortionStateDetailCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 29–58

```
31 Объявляет — TSharedPtr<IPropertyUtilities> PropertyUtils = CustomizationUtils.GetPropertyUtilities();
33 Объявляет — uint32 NumChildren;
34 Вызывает PropertyHandle->GetNumChildren(NumChildren)
36 Цикл — for (uint32 Index = 0; Index < NumChildren; ++Index)
38   Объявляет — TSharedRef<IPropertyHandle> ChildPropertyHandle = PropertyHandle->GetChildHandle(Index).ToSharedRef();
40   Объявляет — const FName PropertyName = ChildPropertyHandle->GetProperty()->GetFName();
41   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FLensDistortionState, DistortionInfo))
43     Вызывает CustomizeDistortionInfo(ChildPropertyHandle, ChildBuilder, CustomizationUtils)
45   Иначе
45     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FLensDistortionState, FocalLengthInfo))
47       Вызывает CustomizeFocalLengthInfo(ChildPropertyHandle, ChildBuilder, CustomizationUtils)
49     Иначе
49       Если (PropertyName == GET_MEMBER_NAME_CHECKED(FLensDistortionState, ImageCenter))
51         Вызывает CustomizeImageCenterInfo(ChildPropertyHandle, ChildBuilder, CustomizationUtils)
53       Иначе
55         Вызывает ChildBuilder.AddProperty(ChildPropertyHandle).ShowPropertyButtons(false)
```

<a id="sym-854421"></a>

## FLensDistortionStateDetailCustomization::CustomizeDistortionInfo

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/LensDistortionStateDetailCustomization.cpp, строка 60 · function

```
void FLensDistortionStateDetailCustomization::CustomizeDistortionInfo(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 60–97

```
62 Объявляет — uint32 NumChildren;
63 Вызывает PropertyHandle->GetNumChildren(NumChildren)
65 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
67   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = PropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
68   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
70   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDistortionInfo, Parameters))
72     Объявляет — TSharedPtr<IPropertyHandleArray> ParameterArrayHandle = ChildHandle->AsArray();
73     Объявляет — uint32 NumParameters = 0;
74     Вызывает ParameterArrayHandle->GetNumElements(NumParameters)
76     Если (LensModel)
78       Объявляет — const TArray<FText> ParameterNames = LensModel.GetDefaultObject()->GetParameterDisplayNames();
80       Если (ParameterNames.Num() == NumParameters)
82         Цикл — for (uint32 ParameterIndex = 0; ParameterIndex < NumParameters; ++ParameterIndex)
84           Объявляет — TSharedRef<IPropertyHandle> ParameterHandle = ParameterArrayHandle->GetElement(ParameterIndex);
85           Вызывает ParameterHandle->SetPropertyDisplayName(ParameterNames[ParameterIndex])
90     Вызывает ChildBuilder.AddProperty(ChildHandle).ShowPropertyButtons(false)
92   Иначе
94     Вызывает ChildBuilder.AddProperty(ChildHandle).ShowPropertyButtons(false)
```

<a id="sym-854422"></a>

## FLensDistortionStateDetailCustomization::CustomizeFocalLengthInfo

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/LensDistortionStateDetailCustomization.cpp, строка 99 · function

```
void FLensDistortionStateDetailCustomization::CustomizeFocalLengthInfo(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 99–110

```
102 Объявляет — uint32 NumChildren;
103 Вызывает PropertyHandle->GetNumChildren(NumChildren)
105 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
107   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = PropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
108   Вызывает ChildBuilder.AddProperty(ChildHandle).ShowPropertyButtons(false)
```

<a id="sym-854423"></a>

## FLensDistortionStateDetailCustomization::CustomizeImageCenterInfo

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Private/LensDistortionStateDetailCustomization.cpp, строка 112 · function

```
void FLensDistortionStateDetailCustomization::CustomizeImageCenterInfo(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 112–123

```
115 Объявляет — uint32 NumChildren;
116 Вызывает PropertyHandle->GetNumChildren(NumChildren)
118 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
120   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = PropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
121   Вызывает ChildBuilder.AddProperty(ChildHandle).ShowPropertyButtons(false)
```

<a id="sym-854424"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Public/CameraCalibrationCoreEditorModule.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCameraCalibrationCoreEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-854425"></a>

## FCameraCalibrationCoreEditorModule::StartupModule

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Public/CameraCalibrationCoreEditorModule.h, строка 26 · prototype

```
void FCameraCalibrationCoreEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0855.md#sym-854403)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-854426"></a>

## FCameraCalibrationCoreEditorModule::ShutdownModule

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Public/CameraCalibrationCoreEditorModule.h, строка 27 · prototype

```
void FCameraCalibrationCoreEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0855.md#sym-854404)

<a id="sym-854427"></a>

## FCameraCalibrationCoreEditorModule::RegisterCalibrationPointDetailsRow

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Public/CameraCalibrationCoreEditorModule.h, строка 31 · prototype

```
void FCameraCalibrationCoreEditorModule::RegisterCalibrationPointDetailsRow(const TWeakPtr<ICalibrationPointComponentDetailsRow> Row)
```

[Разбор связанной реализации](symbols-0855.md#sym-854409)

Комментарий исходника

```
Register a details row generator for CalibrationPointComponent
```

<a id="sym-854428"></a>

## FCameraCalibrationCoreEditorModule::UnregisterCalibrationPointDetailsRow

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Public/CameraCalibrationCoreEditorModule.h, строка 34 · prototype

```
void FCameraCalibrationCoreEditorModule::UnregisterCalibrationPointDetailsRow(const TWeakPtr<ICalibrationPointComponentDetailsRow> Row)
```

[Разбор связанной реализации](symbols-0855.md#sym-854411)

Комментарий исходника

```
Unregister a details row generator for CalibrationPointComponent
```

<a id="sym-854429"></a>

## FCameraCalibrationCoreEditorModule::GetRegisteredCalibrationPointComponentDetailsRows

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Public/CameraCalibrationCoreEditorModule.h, строка 37 · prototype

```
TArray<TWeakPtr<ICalibrationPointComponentDetailsRow>> FCameraCalibrationCoreEditorModule::GetRegisteredCalibrationPointComponentDetailsRows()
```

[Разбор связанной реализации](symbols-0855.md#sym-854413)

Комментарий исходника

```
Returns a copy of the set of registered calibration point details rows
```

<a id="sym-854430"></a>

## FCameraCalibrationCoreEditorModule::RegisterPlacementModeItems

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Public/CameraCalibrationCoreEditorModule.h, строка 42 · prototype

```
void FCameraCalibrationCoreEditorModule::RegisterPlacementModeItems()
```

[Разбор связанной реализации](symbols-0855.md#sym-854407)

Комментарий исходника

```
Register items to show up in the Place Actors panel.
```

<a id="sym-854431"></a>

## FCameraCalibrationCoreEditorModule::UnregisterPlacementModeItems

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Public/CameraCalibrationCoreEditorModule.h, строка 45 · prototype

```
void FCameraCalibrationCoreEditorModule::UnregisterPlacementModeItems()
```

[Разбор связанной реализации](symbols-0855.md#sym-854405)

Комментарий исходника

```
Unregister items in Place Actors panel
```

<a id="sym-854432"></a>

## FCameraCalibrationCoreEditorModule::GetVirtualProductionCategoryRegisteredInfo

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Public/CameraCalibrationCoreEditorModule.h, строка 48 · prototype

```
const FPlacementCategoryInfo * FCameraCalibrationCoreEditorModule::GetVirtualProductionCategoryRegisteredInfo() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854406)

Комментарий исходника

```
Gathers the Info on the Virtual Production Place Actors Category
```

<a id="sym-854433"></a>

## ICalibrationPointComponentDetailsRow::~ICalibrationPointComponentDetailsRow

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Public/ICalibrationPointComponentDetailsRow.h, строка 16 · prototype

```
ICalibrationPointComponentDetailsRow::~ICalibrationPointComponentDetailsRow()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-854434"></a>

## ICalibrationPointComponentDetailsRow::GetSearchString

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Public/ICalibrationPointComponentDetailsRow.h, строка 21 · prototype

```
FText ICalibrationPointComponentDetailsRow::GetSearchString() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-854435"></a>

## ICalibrationPointComponentDetailsRow::IsAdvanced

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Public/ICalibrationPointComponentDetailsRow.h, строка 24 · prototype

```
bool ICalibrationPointComponentDetailsRow::IsAdvanced() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-854436"></a>

## ICalibrationPointComponentDetailsRow::CustomizeRow

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Public/ICalibrationPointComponentDetailsRow.h, строка 32 · prototype

```
void ICalibrationPointComponentDetailsRow::CustomizeRow(FDetailWidgetRow & WidgetRow,const TArray<TWeakObjectPtr<UObject>> & SelectedObjectsList)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-854437"></a>

## FLensDistortionStateDetailCustomization::FLensDistortionStateDetailCustomization

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Public/LensDistortionStateDetailCustomization.h, строка 15 · prototype

```
UE_API FLensDistortionStateDetailCustomization::FLensDistortionStateDetailCustomization(TSubclassOf<ULensModel> InLensModel)
```

[Разбор связанной реализации](symbols-0855.md#sym-854418)

<a id="sym-854438"></a>

## FLensDistortionStateDetailCustomization::CustomizeHeader

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Public/LensDistortionStateDetailCustomization.h, строка 18 · prototype

```
UE_API void FLensDistortionStateDetailCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0855.md#sym-854419)

Комментарий исходника

```
Begin IDetailCustomization interface
```

<a id="sym-854439"></a>

## FLensDistortionStateDetailCustomization::CustomizeChildren

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Public/LensDistortionStateDetailCustomization.h, строка 19 · prototype

```
UE_API void FLensDistortionStateDetailCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0855.md#sym-854420)

<a id="sym-854440"></a>

## FLensDistortionStateDetailCustomization::CustomizeDistortionInfo

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Public/LensDistortionStateDetailCustomization.h, строка 24 · prototype

```
UE_API void FLensDistortionStateDetailCustomization::CustomizeDistortionInfo(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0855.md#sym-854421)

Комментарий исходника

```
Customize the FDistortionInfo struct property
```

<a id="sym-854441"></a>

## FLensDistortionStateDetailCustomization::CustomizeFocalLengthInfo

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Public/LensDistortionStateDetailCustomization.h, строка 27 · prototype

```
UE_API void FLensDistortionStateDetailCustomization::CustomizeFocalLengthInfo(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0855.md#sym-854422)

Комментарий исходника

```
Customize the FFocalLengthInfo struct property
```

<a id="sym-854442"></a>

## FLensDistortionStateDetailCustomization::CustomizeImageCenterInfo

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/Public/LensDistortionStateDetailCustomization.h, строка 30 · prototype

```
UE_API void FLensDistortionStateDetailCustomization::CustomizeImageCenterInfo(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0855.md#sym-854423)

Комментарий исходника

```
Customize the FImageCenterInfo struct property
```

<a id="sym-854443"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/CameraCalibrationML/Source/CameraCalibrationML/Private/CameraCalibrationMLModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,CameraCalibrationML)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-854444"></a>

## UCameraCalibration::PostInitProperties

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CameraCalibration.cpp, строка 16 · function

```
void UCameraCalibration::PostInitProperties()
```

AST · строки 16–26

```
18 Вызывает Super::PostInitProperties()
20 Ветка препроцессора — #if WITH_EDITORONLY_DATA
21   Если (!HasAnyFlags(RF_ClassDefaultObject))
23     Записывает в AssetImportData значение NewObject<UAssetImportData>(this, TEXT("AssetImportData"))
```

<a id="sym-854445"></a>

## UCameraCalibration::PostLoad

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CameraCalibration.cpp, строка 28 · function

```
void UCameraCalibration::PostLoad()
```

AST · строки 28–61

```
30 Вызывает Super::PostLoad()
38 Если (CameraCalibrations.Num() == 2)
40   Если (CameraCalibrations[0].Name.IsEmpty() && CameraCalibrations[1].Name.IsEmpty())
42     Если (CameraCalibrations[0].LensFile)
44       Если (CameraCalibrations[0].LensFile->LensInfo.ImageDimensions.X == CameraCalibrations[1].LensFile->LensInfo.ImageDimensions.X * 2)
46         Записывает в CameraCalibrations[0].Name значение TEXT("iPhone")
48       Иначе
50         Записывает в CameraCalibrations[0].Name значение TEXT("bot")
53     Иначе
55       Записывает в CameraCalibrations[0].Name значение TEXT("Unknown")
58     Записывает в CameraCalibrations[1].Name значение TEXT("Depth")
```

<a id="sym-854446"></a>

## UCameraCalibration::GetAssetRegistryTags

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CameraCalibration.cpp, строка 63 · function

```
void UCameraCalibration::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 63–71

```
65 Ветка препроцессора — #if WITH_EDITORONLY_DATA
66   Если (AssetImportData != nullptr)
68     Вызывает OutTags.Emplace(SourceFileTagName(), AssetImportData->GetSourceData().ToJson(), FAssetRegistryTag::TT_Hidden)
```

<a id="sym-854447"></a>

## UCameraCalibration::ConvertToTrackerNodeCameraModels

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CameraCalibration.cpp, строка 73 · function

```
bool UCameraCalibration::ConvertToTrackerNodeCameraModels(TArray<FCameraCalibration> & OutCalibrations,TArray<TPair<FString,FString>> & OutStereoReconstructionPairs) const
```

AST · строки 73–165

```
76 Вызывает OutCalibrations.SetNum(CameraCalibrations.Num())
77 Вызывает OutStereoReconstructionPairs.SetNum(StereoPairs.Num())
79 Цикл — for (int32 Pair = 0; Pair < OutStereoReconstructionPairs.Num(); Pair++)
81   Записывает в OutStereoReconstructionPairs[Pair] значение TPair<FString, FString>(FString::FromInt(StereoPairs[Pair].CameraIndex1), FString::FromInt(StereoPairs[Pair].CameraIndex2))
84 Цикл — for (int32 Cam = 0; Cam < CameraCalibrations.Num(); Cam++)
86   Объявляет — FCameraCalibration CurCalib;
87   Записывает в CurCalib.CameraId значение CameraCalibrations[Cam].Name
88   Записывает в CurCalib.CameraType значение CameraCalibrations[Cam].IsDepthCamera ? FCameraCalibration::Depth : FCameraCalibration::Video
89   Записывает в CurCalib.ImageSize.X значение CameraCalibrations[Cam].LensFile->LensInfo.ImageDimensions.X
90   Записывает в CurCalib.ImageSize.Y значение CameraCalibrations[Cam].LensFile->LensInfo.ImageDimensions.Y
92   Если (CameraCalibrations[Cam].LensFile->LensInfo.LensModel != USphericalLensModel::StaticClass())
94     Вызывает UE_LOGF(LogCaptureDataCore, Warning, "Camera calibration does not contain a SphericalLensModel lens distortion.")
95     Возвращает false
98   Объявляет — const FDistortionTable& DistortionTable = CameraCalibrations[Cam].LensFile->DistortionTable;
99   Объявляет — FDistortionInfo DistortionData;
100   Объявляет — bool bGotPoint = DistortionTable.GetPoint(0.0f, 0.0f, DistortionData);
102   Если (!bGotPoint)
104     Вызывает UE_LOGF(LogCaptureDataCore, Warning, "Camera calibration does not contain a valid lens distortion.")
105     Возвращает false
108   Вызывает check(DistortionData.Parameters.Num() == 5)
109   Записывает в CurCalib.K1 значение DistortionData.Parameters[0]
110   Записывает в CurCalib.K2 значение DistortionData.Parameters[1]
111   Записывает в CurCalib.K3 значение DistortionData.Parameters[2]
112   Записывает в CurCalib.P1 значение DistortionData.Parameters[3]
113   Записывает в CurCalib.P2 значение DistortionData.Parameters[4]
114   Записывает в CurCalib.K4 значение 0.0
115   Записывает в CurCalib.K5 значение 0.0
116   Записывает в CurCalib.K6 значение 0.0
118   Объявляет — const FFocalLengthTable& FocalLengthTable = CameraCalibrations[Cam].LensFile->FocalLengthTable;
119   Объявляет — FFocalLengthInfo FocalLengthData;
120   Записывает в bGotPoint значение FocalLengthTable.GetPoint(0.0f, 0.0f, FocalLengthData)
122   Если (!bGotPoint)
124     Вызывает UE_LOGF(LogCaptureDataCore, Warning, "Camera calibration does not contain a valid focal length.")
125     Возвращает false
127   Объявляет — const FVector2D& FxFy = FocalLengthData.FxFy;
128   Записывает в CurCalib.FocalLength значение FxFy * CurCalib.ImageSize
129   Записывает в CurCalib.FocalLengthNormalized значение FxFy
131   Объявляет — const FImageCenterTable& ImageCenterTable = CameraCalibrations[Cam].LensFile->ImageCenterTable;
132   Объявляет — FImageCenterInfo ImageCenterData;
133   Записывает в bGotPoint значение ImageCenterTable.GetPoint(0.0f, 0.0f, ImageCenterData)
135   Если (!bGotPoint)
137     Вызывает UE_LOGF(LogCaptureDataCore, Warning, "Camera calibration does not contain a valid image center.")
138     Возвращает false
140   Объявляет — const FVector2D& PrincipalPoint = ImageCenterData.PrincipalPoint;
141   Записывает в CurCalib.PrincipalPoint значение PrincipalPoint * CurCalib.ImageSize
142   Записывает в CurCalib.PrincipalPointNormalized значение PrincipalPoint
144   Объявляет — const FNodalOffsetTable& NodalOffsetTable = CameraCalibrations[Cam].LensFile->NodalOffsetTable;
145   Объявляет — FNodalPointOffset NodalOffsetData;
146   Записывает в bGotPoint значение NodalOffsetTable.GetPoint(0.0f, 0.0f, NodalOffsetData)
148   Если (!bGotPoint)
150     Вызывает UE_LOGF(LogCaptureDataCore, Warning, "Camera calibration does not contain a valid nodal offset.")
151     Возвращает false
154   Объявляет — FTransform Transform;
155   Вызывает Transform.SetLocation(NodalOffsetData.LocationOffset)
156   Вызывает Transform.SetRotation(NodalOffsetData.RotationOffset)
157   Вызывает FOpenCVHelperLocal::ConvertUnrealToOpenCV(Transform)
158   Записывает в CurCalib.Transform значение Transform.ToMatrixWithScale()
159   Записывает в CurCalib.Orientation значение CameraOrientation
161   Записывает в OutCalibrations[Cam] значение CurCalib
164 Возвращает true
```

<a id="sym-854448"></a>

## UCameraCalibration::ConvertFromTrackerNodeCameraModels

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CameraCalibration.cpp, строка 167 · function

```
bool UCameraCalibration::ConvertFromTrackerNodeCameraModels(const TArray<FCameraCalibration> & InCalibrations,bool bInUsingUnrealCoordinateSystem)
```

AST · строки 167–186

```
169 Цикл — for (int32 Index = 0; Index < InCalibrations.Num(); ++Index)
171   Объявляет — const FCameraCalibration& Calibration = InCalibrations[Index];
172   Объявляет — const FString ObjectName = Calibration.CameraType == FCameraCalibration::Depth ? FString::Printf(TEXT("%s_Depth_LensFile"), *GetName()) : FString::Printf(TEXT("%s_%s_RGB_LensFile"), *GetName(), *Calibration.CameraId);
176   Вызывает CreateLensFileForCalibration(Calibration, ObjectName, bInUsingUnrealCoordinateSystem)
179 Если (InCalibrations.Num() == 3)
182   Вызывает AddStereoPair()
185 Возвращает true
```

<a id="sym-854449"></a>

## UCameraCalibration::ConvertFromTrackerNodeCameraModels

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CameraCalibration.cpp, строка 188 · function

```
bool UCameraCalibration::ConvertFromTrackerNodeCameraModels(const TArray<FCameraCalibration> & InCalibrations,const TMap<FString,FString> & InLensAssetNamesMap,bool bInUsingUnrealCoordinateSystem)
```

AST · строки 188–219

```
190 Цикл — for (int32 Index = 0; Index < InCalibrations.Num(); ++Index)
192   Объявляет — const FCameraCalibration& Calibration = InCalibrations[Index];
194   Объявляет — FString LensFileAssetName;
195   Если (!InLensAssetNamesMap.IsEmpty() && InLensAssetNamesMap.Find(*Calibration.CameraId))
197     Записывает в LensFileAssetName значение InLensAssetNamesMap[*Calibration.CameraId]
199   Иначе
202     Записывает в LensFileAssetName значение Calibration.CameraType == FCameraCalibration::Depth ? FString::Printf(TEXT("%s_Depth_LensFile"), *GetName()) : FString::Printf(TEXT("%s_%s_RGB_LensFile"), *GetName(), *Calibration.CameraId)
206     Вызывает UE_LOGF(LogCaptureDataCore, Warning, "No lens file asset name specified. Using default lens file asset name.")
209   Вызывает CreateLensFileForCalibration(Calibration, LensFileAssetName, bInUsingUnrealCoordinateSystem)
212 Если (InCalibrations.Num() == 3)
215   Вызывает AddStereoPair()
218 Возвращает true
```

<a id="sym-854450"></a>

## UCameraCalibration::GetCalibrationIndexByName

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CameraCalibration.cpp, строка 221 · function

```
int32 UCameraCalibration::GetCalibrationIndexByName(const FString & InName) const
```

AST · строки 221–244

```
223 Цикл — for (int32 Index = 0; Index < CameraCalibrations.Num(); ++Index)
225   Объявляет — const FExtendedLensFile& Calibration = CameraCalibrations[Index];
227   Если (Calibration.Name == InName)
229     Возвращает Index
233 Объявляет — const FString AvailableNames = BuildAvailableCalibrationsString();
235 Вызывает UE_LOGF( LogCaptureDataCore, Warning, "Camera name \"%ls\" could not be found in the camera calibration asset. Available names are %ls", *InName, *AvailableNames )
243 Возвращает INDEX_NONE
```

<a id="sym-854451"></a>

## UCameraCalibration::CreateLensFileForCalibration

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CameraCalibration.cpp, строка 246 · function

```
void UCameraCalibration::CreateLensFileForCalibration(const FCameraCalibration & InCalibration,const FString & InAssetName,bool bInUsingUnrealCoordinateSystem)
```

AST · строки 246–348

```
248 Объявляет — FString ParentPath = FString::Printf(TEXT("%s/../%s"), *GetPackage()->GetPathName(), *InAssetName);
249 Вызывает FPaths::CollapseRelativeDirectories(ParentPath)
250 Объявляет — UObject* Parent = CreatePackage(*ParentPath);
251 Вызывает checkf(Parent, TEXT("Failed to create parent"))
253 Объявляет — FExtendedLensFile CameraCalibration;
254 Записывает в CameraCalibration.Name значение InCalibration.CameraId
255 Записывает в CameraCalibration.IsDepthCamera значение InCalibration.CameraType == FCameraCalibration::Depth
256 Записывает в CameraCalibration.LensFile значение NewObject<ULensFile>(Parent, ULensFile::StaticClass(), *InAssetName, GetFlags())
259 Объявляет — const float Focus = 0.0f;
260 Объявляет — const float Zoom = 0.0f;
263 Записывает в CameraCalibration.LensFile->LensInfo.LensModel значение USphericalLensModel::StaticClass()
264 Записывает в CameraCalibration.LensFile->LensInfo.LensModelName значение FString::Printf(TEXT("Lens"))
268 Записывает в CameraCalibration.LensFile->LensInfo.ImageDimensions значение FIntPoint(InCalibration.ImageSize.X, InCalibration.ImageSize.Y)
271 Объявляет — FFocalLengthInfo FocalLengthInfo;
272 Если (!InCalibration.FocalLengthNormalized.Equals(FVector2D::Zero()))
274   Записывает в FocalLengthInfo.FxFy значение InCalibration.FocalLengthNormalized
276 Иначе
278   Записывает в FocalLengthInfo.FxFy значение InCalibration.FocalLength / InCalibration.ImageSize
282 Объявляет — FDistortionInfo DistortionInfo;
283 Объявляет — FSphericalDistortionParameters SphericalParameters;
285 Записывает в SphericalParameters.K1 значение InCalibration.K1
286 Записывает в SphericalParameters.K2 значение InCalibration.K2
287 Записывает в SphericalParameters.P1 значение InCalibration.P1
288 Записывает в SphericalParameters.P2 значение InCalibration.P2
289 Записывает в SphericalParameters.K3 значение InCalibration.K3
291 Вызывает USphericalLensModel::StaticClass()->GetDefaultObject<ULensModel>()->ToArray( SphericalParameters, DistortionInfo.Parameters )
297 Объявляет — FImageCenterInfo ImageCenterInfo;
298 Если (!InCalibration.PrincipalPointNormalized.Equals(FVector2D::Zero()))
300   Записывает в ImageCenterInfo.PrincipalPoint значение InCalibration.PrincipalPointNormalized
302 Иначе
304   Записывает в ImageCenterInfo.PrincipalPoint значение InCalibration.PrincipalPoint / InCalibration.ImageSize
308 Объявляет — FNodalPointOffset NodalPointOffset;
309 Объявляет — FTransform Transform;
310 Вызывает Transform.SetFromMatrix(InCalibration.Transform)
311 Если (!bInUsingUnrealCoordinateSystem)
313   Вызывает FOpenCVHelperLocal::ConvertOpenCVToUnreal(Transform)
316 Записывает в NodalPointOffset.LocationOffset значение Transform.GetLocation()
317 Записывает в NodalPointOffset.RotationOffset значение Transform.GetRotation()
319 Если (InCalibration.Orientation == EMediaOrientation::CW90 || InCalibration.Orientation == EMediaOrientation::CW270)
322   Вызывает Swap(CameraCalibration.LensFile->LensInfo.ImageDimensions.X, CameraCalibration.LensFile->LensInfo.ImageDimensions.Y)
323   Вызывает Swap(CameraCalibration.LensFile->LensInfo.SensorDimensions.X, CameraCalibration.LensFile->LensInfo.SensorDimensions.Y)
324   Вызывает Swap(FocalLengthInfo.FxFy.X, FocalLengthInfo.FxFy.Y)
326   Объявляет — FVector2D UnrotatedPrincipalPoint = ImageCenterInfo.PrincipalPoint;
327   Записывает в ImageCenterInfo.PrincipalPoint.X значение 1.0 - UnrotatedPrincipalPoint.Y
328   Записывает в ImageCenterInfo.PrincipalPoint.Y значение UnrotatedPrincipalPoint.X
331 Вызывает CameraCalibration.LensFile->AddDistortionPoint(Focus, Zoom, DistortionInfo, FocalLengthInfo)
332 Вызывает CameraCalibration.LensFile->AddImageCenterPoint(Focus, Zoom, ImageCenterInfo)
333 Вызывает CameraCalibration.LensFile->AddNodalOffsetPoint(Focus, Zoom, NodalPointOffset)
336 Если (UPackage* AssetPackage = CameraCalibration.LensFile->GetPackage())
338   Ветка препроцессора — #if WITH_METADATA
339     Вызывает AssetPackage->GetMetaData().SetValue(CameraCalibration.LensFile, TEXT("CameraId"), *InCalibration.CameraId)
343 Вызывает CameraCalibration.LensFile->MarkPackageDirty()
344 Вызывает FAssetRegistryModule::AssetCreated(CameraCalibration.LensFile)
346 Вызывает CameraCalibrations.Add(CameraCalibration)
347 Записывает в CameraOrientation значение InCalibration.Orientation
```

<a id="sym-854452"></a>

## UCameraCalibration::AddStereoPair

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CameraCalibration.cpp, строка 350 · function

```
void UCameraCalibration::AddStereoPair()
```

AST · строки 350–356

```
352 Объявляет — FStereoPair CameraPair;
353 Записывает в CameraPair.CameraIndex1 значение 0
354 Записывает в CameraPair.CameraIndex2 значение 1
355 Вызывает StereoPairs.Add(CameraPair)
```

<a id="sym-854453"></a>

## UCameraCalibration::BuildAvailableCalibrationsString

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CameraCalibration.cpp, строка 358 · function

```
FString UCameraCalibration::BuildAvailableCalibrationsString() const
```

AST · строки 358–375

```
360 Объявляет — FString CalibrationNames = TEXT("[");
362 Если (!CameraCalibrations.IsEmpty())
364   Обновляет CalibrationNames операцией += с CameraCalibrations[0].Name
367 Цикл — for (int32 Index = 1; Index < CameraCalibrations.Num(); ++Index)
369   Обновляет CalibrationNames операцией += с FString::Printf(TEXT(", %s"), *CameraCalibrations[Index].Name)
372 Обновляет CalibrationNames операцией += с TEXT("]")
374 Возвращает CalibrationNames
```

<a id="sym-854454"></a>

## UCaptureData::PostEditChangeProperty

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 41 · function

```
void UCaptureData::PostEditChangeProperty(struct FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 41–45

```
43 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
44 Вызывает NotifyInternalsChanged()
```

<a id="sym-854455"></a>

## UCaptureData::PostTransacted

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 47 · function

```
void UCaptureData::PostTransacted(const FTransactionObjectEvent & InTransactionEvent)
```

AST · строки 47–51

```
49 Вызывает Super::PostTransacted(InTransactionEvent)
50 Вызывает NotifyInternalsChanged()
```

<a id="sym-854456"></a>

## UCaptureData::NotifyInternalsChanged

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 55 · function

```
void UCaptureData::NotifyInternalsChanged()
```

Передаёт управление OnCaptureDataInternalsChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает OnCaptureDataInternalsChangedDelegate.Broadcast()
```

<a id="sym-854457"></a>

## UMeshCaptureData::IsInitialized

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 63 · function

```
bool UMeshCaptureData::IsInitialized(ECaptureDataInitializedCheck InInitializedCheck) const
```

AST · строки 63–71

```
66 Ветка препроцессора — #if WITH_EDITOR
67   Возвращает TargetMesh != nullptr && (TargetMesh->IsA<UStaticMesh>() || TargetMesh->IsA<USkeletalMesh>())
68   Ветка препроцессора — #else
69     Возвращает false
```

<a id="sym-854458"></a>

## UMeshCaptureData::GetDataForConforming

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 73 · function

```
void UMeshCaptureData::GetDataForConforming(const FTransform & InTransform,TArray<float> & OutVertices,TArray<int32> & OutTriangles) const
```

AST · строки 73–144

```
75 Ветка препроцессора — #if WITH_EDITOR
76   Если (USkeletalMesh* TargetSkeletalMesh = Cast<USkeletalMesh>(TargetMesh))
79     Объявляет — FSkeletalMeshModel* ImportedModel = TargetSkeletalMesh->GetImportedModel();
80     Объявляет — FSkeletalMeshLODModel& LODModel = ImportedModel->LODModels[0];
82     Вызывает OutVertices.Reset(LODModel.NumVertices * 3)
84     Перебор — for (FSkelMeshSection& Section : LODModel.Sections)
86       Объявляет — const int32 NumVertices = Section.GetNumVertices();
87       Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
89         Объявляет — FSoftSkinVertex& OriginalVertex = Section.SoftVertices[VertexIndex];
90         Объявляет — FVector TransformedVertex = InTransform.TransformPosition(FVector{ OriginalVertex.Position });
91         Вызывает OutVertices.Add(TransformedVertex.Y)
92         Вызывает OutVertices.Add(-TransformedVertex.Z)
93         Вызывает OutVertices.Add(TransformedVertex.X)
97     Вызывает OutTriangles.Reset(LODModel.IndexBuffer.Num())
98     Перебор — for (uint32 Index : LODModel.IndexBuffer)
100       Вызывает OutTriangles.Add(Index)
103   Иначе
103     Если (UStaticMesh* TargetStaticMesh = Cast<UStaticMesh>(TargetMesh))
105       Объявляет — FMeshDescription* MeshDescription = TargetStaticMesh->GetMeshDescription(0);
106       Вызывает check(MeshDescription)
107       Объявляет — FStaticMeshAttributes Attributes(*MeshDescription);
109       Объявляет — TVertexAttributesRef<FVector3f> OriginalMeshVerts = Attributes.GetVertexPositions();
110       Объявляет — TTriangleAttributesRef<TArrayView<FVertexID>> OriginalMeshIndices = Attributes.GetTriangleVertexIndices();
112       Вызывает OutVertices.Reset(OriginalMeshVerts.GetNumElements())
114       Цикл — for (int32 RenderCtr = 0; RenderCtr < OriginalMeshVerts.GetNumElements(); ++RenderCtr)
117         Объявляет — FVector3f OriginalVertex = OriginalMeshVerts.Get(RenderCtr);
118         Объявляет — FVector TransformedVertex = InTransform.TransformPosition(FVector{ OriginalVertex });
119         Вызывает OutVertices.Add(TransformedVertex.Y)
120         Вызывает OutVertices.Add(-TransformedVertex.Z)
121         Вызывает OutVertices.Add(TransformedVertex.X)
124       Вызывает OutTriangles.Reset(OriginalMeshIndices.GetNumElements())
125       Объявляет — const TArrayView<FVertexID>& RawIndArray = OriginalMeshIndices.GetRawArray();
126       Перебор — for (const auto& Index : RawIndArray)
128         Вызывает OutTriangles.Add(Index.GetValue())
131     Иначе
134       Если (TargetMesh != nullptr)
136         Вызывает UE_LOGF(LogCaptureDataCore, Error, "Failed to get data for conforming as TargetMesh is a '%ls' but should be a UStaticMesh or USkeletalMesh", *TargetMesh->GetClass()->GetName())
138       Иначе
140         Вызывает UE_LOGF(LogCaptureDataCore, Error, "Failed to get data for conforming as TargetMesh is invalid")
```

<a id="sym-854459"></a>

## UFootageCaptureData::FPathAssociation::FPathAssociation

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 149 · function

```
UFootageCaptureData::FPathAssociation::FPathAssociation(const FString & InPathOnDisk,const FString & InAssetPath)
```

Границы Ctags · строки 149–153

```
152 Пустое тело функции.
```

<a id="sym-854460"></a>

## FFootageCaptureMetadata::ParseIosDeviceVersion

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 155 · function

```
TOptional<FFootageCaptureMetadata::FIosDeviceVersion> FFootageCaptureMetadata::ParseIosDeviceVersion(const FString & Prefix,const FString & ModelName)
```

AST · строки 155–168

```
157 Объявляет — FString CombinedModelNumbers;
158 Если (ModelName.Split(Prefix, nullptr, &CombinedModelNumbers))
160   Объявляет — TArray<FString> SeparatedModelNumbers;
161   Если (CombinedModelNumbers.ParseIntoArray(SeparatedModelNumbers, TEXT(",")) == 2)
163     Возвращает FIosDeviceVersion(FCString::Atoi(*SeparatedModelNumbers[0]), FCString::Atoi(*SeparatedModelNumbers[1]))
167 Возвращает TOptional<FIosDeviceVersion>()
```

<a id="sym-854461"></a>

## FFootageCaptureMetadata::IPhoneDeviceClass

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 170 · function

```
EFootageDeviceClass FFootageCaptureMetadata::IPhoneDeviceClass(TOptional<FIosDeviceVersion> IosDeviceVersion)
```

AST · строки 170–213

```
172 Если (IosDeviceVersion.IsSet())
174   Объявляет — const FIosDeviceVersion Version = IosDeviceVersion.GetValue();
175   Объявляет — const uint16 Major = Version.Major;
176   Объявляет — const uint16 Minor = Version.Minor;
177   Если (Major < 12)
179     Возвращает EFootageDeviceClass::iPhone11OrEarlier
181   Иначе
181     Если (Major == 12)
183       Объявляет — const TArray<uint16> IPhone11MinorVersions = { 1, 3, 5 };
184       Если (IPhone11MinorVersions.Contains(Minor))
186         Возвращает EFootageDeviceClass::iPhone11OrEarlier
189     Иначе
189       Если (Major == 13)
191         Возвращает EFootageDeviceClass::iPhone12
193       Иначе
193         Если (Major == 14)
195           Объявляет — const TArray<uint16> IPhone13MinorVersions = { 2, 3, 4, 5 };
196           Объявляет — const TArray<uint16> IPhone14MinorVersions = { 7, 8 };
197           Если (IPhone13MinorVersions.Contains(Minor))
199             Возвращает EFootageDeviceClass::iPhone13
201           Иначе
201             Если (IPhone14MinorVersions.Contains(Minor))
203               Возвращает EFootageDeviceClass::iPhone14OrLater
206         Иначе
206           Если (Major >= 15)
208             Возвращает EFootageDeviceClass::iPhone14OrLater
212 Возвращает EFootageDeviceClass::OtheriOSDevice
```

<a id="sym-854462"></a>

## FFootageCaptureMetadata::SetDeviceClass

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 215 · function

```
void FFootageCaptureMetadata::SetDeviceClass(const FString & InDeviceModel)
```

AST · строки 215–237

```
217 Объявляет — const FString IPhone = TEXT("iPhone");
218 Объявляет — const FString IPad = TEXT("iPad");
219 Объявляет — const FString StereoHMC = TEXT("StereoHMC");
221 Если (InDeviceModel.StartsWith(IPhone))
223   Записывает в DeviceClass значение IPhoneDeviceClass(ParseIosDeviceVersion(IPhone, InDeviceModel))
225 Иначе
225   Если (InDeviceModel.StartsWith(IPad))
227     Записывает в DeviceClass значение EFootageDeviceClass::OtheriOSDevice
229   Иначе
229     Если (InDeviceModel == StereoHMC)
231       Записывает в DeviceClass значение EFootageDeviceClass::StereoHMC
233     Иначе
235       Записывает в DeviceClass значение EFootageDeviceClass::Unspecified
```

<a id="sym-854463"></a>

## UFootageCaptureData::IsInitialized

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 242 · function

```
bool UFootageCaptureData::IsInitialized(ECaptureDataInitializedCheck InInitializedCheck) const
```

AST · строки 242–245

```
244 Возвращает !VerifyData(InInitializedCheck).HasError()
```

<a id="sym-854464"></a>

## UFootageCaptureData::VerifyData

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 247 · function

```
UFootageCaptureData::FVerifyResult UFootageCaptureData::VerifyData(ECaptureDataInitializedCheck InInitializedCheck) const
```

AST · строки 247–262

```
249 Вызывает CHECK_AND_RET_ERROR(ViewsContainsValidData(InInitializedCheck))
251 Если (EnumHasAnyFlags(InInitializedCheck, ECaptureDataInitializedCheck::Calibrations))
253   Вызывает CHECK_AND_RET_ERROR(CalibrationContainsValidData())
256 Если (EnumHasAnyFlags(InInitializedCheck, ECaptureDataInitializedCheck::Metadata))
258   Вызывает CHECK_AND_RET_ERROR(MetadataContainsValidData())
261 Возвращает MakeValue()
```

<a id="sym-854465"></a>

## UFootageCaptureData::CheckImageSequencePaths

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 264 · function

```
TArray<UFootageCaptureData::FPathAssociation> UFootageCaptureData::CheckImageSequencePaths() const
```

AST · строки 264–277

```
266 Объявляет — TArray<FPathAssociation> InvalidImageSequences;
268 Перебор — for (const TObjectPtr<class UImgMediaSource>& ImageSequence : ImageSequences)
270   Если (ImageSequence && !FPaths::DirectoryExists(ImageSequence->GetFullPath()))
272     Вызывает InvalidImageSequences.Emplace(ImageSequence->GetFullPath(), ImageSequence->GetPathName())
276 Возвращает InvalidImageSequences
```

<a id="sym-854466"></a>

## UFootageCaptureData::ViewsContainsValidData

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 279 · function

```
UFootageCaptureData::FVerifyResult UFootageCaptureData::ViewsContainsValidData(ECaptureDataInitializedCheck InInitializedCheck) const
```

AST · строки 279–313

```
281 Объявляет — auto IsFrameRateValid = [](const FFrameRate& InFrameRate) { return InFrameRate.Numerator > 0 && InFrameRate.Denominator > 0; };
286 Если (EnumHasAnyFlags(InInitializedCheck, ECaptureDataInitializedCheck::ImageSequences))
288   Вызывает CHECK_AND_PRINT_RET(!ImageSequences.IsEmpty(), TEXT("Capture Data doesn't contain image sequences"))
290   Цикл — for (int32 Index = 0; Index < ImageSequences.Num(); ++Index)
292     Объявляет — UImgMediaSource* ImageSequence = ImageSequences[Index];
294     Вызывает CHECK_AND_PRINT_RET(FImageSequenceUtils::IsImageSequenceValid(ImageSequence), TEXT("Image Sequence asset is invalid"))
295     Вызывает CHECK_AND_PRINT_RET(IsFrameRateValid(ImageSequence->FrameRateOverride), TEXT("Image Sequence asset contains invalid frame rate"))
299 Если (EnumHasAnyFlags(InInitializedCheck, ECaptureDataInitializedCheck::DepthSequences))
301   Вызывает CHECK_AND_PRINT_RET(!DepthSequences.IsEmpty(), TEXT("Capture Data doesn't contain depth sequences"))
303   Цикл — for (int32 Index = 0; Index < DepthSequences.Num(); ++Index)
305     Объявляет — UImgMediaSource* DepthSequence = DepthSequences[Index];
307     Вызывает CHECK_AND_PRINT_RET(FImageSequenceUtils::IsImageSequenceValid(DepthSequence), TEXT("Depth Sequence asset is invalid"))
308     Вызывает CHECK_AND_PRINT_RET(IsFrameRateValid(DepthSequence->FrameRateOverride), TEXT("Depth Sequence asset contains invalid frame rate"))
312 Возвращает MakeValue()
```

<a id="sym-854467"></a>

## UFootageCaptureData::ViewsContainsValidData::__anonfed4d47f0102

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 282 · function

```
UFootageCaptureData::ViewsContainsValidData::__anonfed4d47f0102(const FFrameRate& InFrameRate)
```

Лямбда AST · строки 282–284

```
281 Захват лямбды — []
283 Возвращает InFrameRate.Numerator > 0 && InFrameRate.Denominator > 0
```

<a id="sym-854468"></a>

## UFootageCaptureData::MetadataContainsValidData

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 315 · function

```
UFootageCaptureData::FVerifyResult UFootageCaptureData::MetadataContainsValidData() const
```

AST · строки 315–320

```
317 Вызывает CHECK_AND_PRINT_RET(!FMath::IsNearlyZero(Metadata.FrameRate), TEXT("Frame rate can't be set to 0"))
319 Возвращает MakeValue()
```

<a id="sym-854469"></a>

## UFootageCaptureData::CalibrationContainsValidData

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 322 · function

```
UFootageCaptureData::FVerifyResult UFootageCaptureData::CalibrationContainsValidData() const
```

AST · строки 322–331

```
324 Вызывает CHECK_AND_PRINT_RET(!CameraCalibrations.IsEmpty(), TEXT("Calibration assets are empty"))
325 Перебор — for (UCameraCalibration* CameraCalibration : CameraCalibrations)
327   Вызывает CHECK_AND_PRINT_RET(CameraCalibration != nullptr, TEXT("Calibration asset not configured"))
328   Вызывает CHECK_AND_PRINT_RET(!CameraCalibration->CameraCalibrations.IsEmpty(), TEXT("Calibration asset not configured"))
330 Возвращает MakeValue()
```

<a id="sym-854470"></a>

## GetFrameRange

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 336 · function

```
TRange<FFrameNumber> GetFrameRange(const FFrameRate & InTargetRate,const FTimecode & InMediaTimecode,const FFrameRate & InMediaTimecodeRate,bool bInMediaStartFrameIsZero,const FFrameRate & InMediaRate,const FFrameNumber & InMediaDuration)
```

AST · строки 336–363

```
341 Объявляет — auto IsFrameRateUsable = [](const FFrameRate& InRate) { return InRate.Numerator > 0 && InRate.Denominator > 0; };
346 Если (!IsFrameRateUsable(InTargetRate) || !IsFrameRateUsable(InMediaTimecodeRate) || !IsFrameRateUsable(InMediaRate))
348   Вызывает UE_LOGF(LogCaptureDataCore, Warning, "GetFrameRange skipped: invalid frame rate (Target=%d/%d, MediaTimecode=%d/%d, Media=%d/%d). Returning empty range.", InTargetRate.Numerator, InTargetRate.Denominator, InMediaTimecodeRate.Numerator, InMediaTimecodeRate.Denominator, InMediaRate.Numerator, InMediaRate.Denominator)
353   Возвращает TRange<FFrameNumber>(0, 0)
356 Объявляет — const FFrameNumber MediaStartFrame = bInMediaStartFrameIsZero ? 0 : InMediaTimecode.ToFrameNumber(InMediaTimecodeRate);
357 Объявляет — const FFrameTime TargetStartFrameTime = FFrameRate::TransformTime(MediaStartFrame, InMediaTimecodeRate, InTargetRate);
358 Объявляет — const FFrameTime TargetDurationTime = FFrameRate::TransformTime(InMediaDuration, InMediaRate, InTargetRate);
359 Объявляет — const FFrameTime TargetEndFrameTime = TargetStartFrameTime + TargetDurationTime;
361 Объявляет — TRange<FFrameNumber> TargetFrameRange(TargetStartFrameTime.CeilToFrame(), TargetEndFrameTime.FloorToFrame());
362 Возвращает TargetFrameRange
```

<a id="sym-854471"></a>

## GetFrameRange::__anonfed4d47f0202

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 342 · function

```
GetFrameRange::__anonfed4d47f0202(const FFrameRate& InRate)
```

Лямбда AST · строки 342–344

```
341 Захват лямбды — []
343 Возвращает InRate.Numerator > 0 && InRate.Denominator > 0
```

<a id="sym-854472"></a>

## GetFrameRange

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 365 · function

```
TRange<FFrameNumber> GetFrameRange(const FFrameRate & InTargetRate,UImgMediaSource * InMedia,const FTimecode & InMediaTimecode,const FFrameRate & InMediaTimecodeRate,bool bInMediaStartFrameIsZero)
```

AST · строки 365–373

```
367 Объявляет — int32 Duration = 0;
368 Объявляет — FIntVector2 ImageDimensions;
369 Объявляет — const bool bImageOK = FImageSequenceUtils::GetImageSequenceInfoFromAsset(InMedia, ImageDimensions, Duration);
370 Вызывает ensure(bImageOK)
372 Возвращает GetFrameRange(InTargetRate, InMediaTimecode, InMediaTimecodeRate, bInMediaStartFrameIsZero, InMedia->FrameRateOverride, Duration)
```

<a id="sym-854473"></a>

## GetFrameRange

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 375 · function

```
TRange<FFrameNumber> GetFrameRange(const FFrameRate & InTargetRate,USoundWave * InMedia,const FTimecode & InMediaTimecode,const FFrameRate & InMediaTimecodeRate,bool bInMediaStartFrameIsZero)
```

AST · строки 375–380

```
377 Объявляет — const int32 Duration = InMedia->GetDuration() * InMediaTimecodeRate.AsDecimal();
379 Возвращает GetFrameRange(InTargetRate, InMediaTimecode, InMediaTimecodeRate, bInMediaStartFrameIsZero, InMediaTimecodeRate, Duration)
```

<a id="sym-854474"></a>

## UFootageCaptureData::GetFootageColorResolution

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 382 · function

```
FIntPoint UFootageCaptureData::GetFootageColorResolution() const
```

AST · строки 382–404

```
384 Объявляет — FIntPoint Resolution(ForceInit);
386 Если (!CameraCalibrations.IsEmpty())
388   Объявляет — TArray<FCameraCalibration> Calibrations;
389   Объявляет — TArray<TPair<FString, FString>> StereoPairs;
390   Вызывает CameraCalibrations[0]->ConvertToTrackerNodeCameraModels(Calibrations, StereoPairs)
392   Объявляет — FCameraCalibration* VideoCalibration = Calibrations.FindByPredicate([](const FCameraCalibration& InCalibration) { return InCalibration.CameraType == FCameraCalibration::Video; });
397   Если (VideoCalibration)
399     Записывает в Resolution значение FIntPoint(VideoCalibration->ImageSize.X, VideoCalibration->ImageSize.Y)
403 Возвращает Resolution
```

<a id="sym-854475"></a>

## UFootageCaptureData::GetFootageColorResolution::__anonfed4d47f0302

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 393 · function

```
UFootageCaptureData::GetFootageColorResolution::__anonfed4d47f0302(const FCameraCalibration& InCalibration)
```

Лямбда AST · строки 393–395

```
392 Захват лямбды — []
394 Возвращает InCalibration.CameraType == FCameraCalibration::Video
```

<a id="sym-854476"></a>

## UFootageCaptureData::GetFrameRanges

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 406 · function

```
void UFootageCaptureData::GetFrameRanges(const FFrameRate & InTargetRate,ETimecodeAlignment InTimecodeAlignment,bool bInIncludeAudio,TMap<TWeakObjectPtr<UObject>,TRange<FFrameNumber>> & OutMediaFrameRanges,TRange<FFrameNumber> & OutProcessingFrameRange,TRange<FFrameNumber> & OutMaximumFrameRange) const
```

AST · строки 406–513

```
408 Вызывает OutMediaFrameRanges.Reset()
409 Записывает в OutProcessingFrameRange значение TRange<FFrameNumber>(0, 0)
410 Записывает в OutMaximumFrameRange значение TRange<FFrameNumber>(0, 0)
412 Объявляет — const bool bMediaStartFrameIsZero = InTimecodeAlignment == ETimecodeAlignment::None;
414 Цикл — for (int32 Index = 0; Index < ImageSequences.Num(); ++Index)
416   Объявляет — const TObjectPtr<UImgMediaSource>& ImageSequence = ImageSequences[Index];
418   Если (ImageSequence)
420     Объявляет — const FTimecode EffectiveImageTimecode = GetEffectiveImageTimecode(Index);
421     Объявляет — const FFrameRate EffectiveImageTimecodeRate = GetEffectiveImageTimecodeRate(Index);
422     Объявляет — const TRange<FFrameNumber> ImageFrameFrange = GetFrameRange(InTargetRate, ImageSequence, EffectiveImageTimecode, EffectiveImageTimecodeRate, bMediaStartFrameIsZero);
424     Вызывает OutMediaFrameRanges.Add(ImageSequence, ImageFrameFrange)
428 Цикл — for (int32 Index = 0; Index < DepthSequences.Num(); ++Index)
430   Объявляет — const TObjectPtr<UImgMediaSource>& DepthSequence = DepthSequences[Index];
432   Если (DepthSequence)
434     Объявляет — const FTimecode EffectiveDepthTimecode = GetEffectiveDepthTimecode(Index);
435     Объявляет — const FFrameRate EffectiveDepthTimecodeRate = GetEffectiveDepthTimecodeRate(Index);
436     Объявляет — const TRange<FFrameNumber> DepthFrameRange = GetFrameRange(InTargetRate, DepthSequence, EffectiveDepthTimecode, EffectiveDepthTimecodeRate, bMediaStartFrameIsZero);
438     Вызывает OutMediaFrameRanges.Add(DepthSequence, DepthFrameRange)
442 Если (bInIncludeAudio)
444   Перебор — for (TObjectPtr<class USoundWave> Audio : AudioTracks)
446     Если (Audio)
448       Объявляет — const FTimecode EffectiveAudioTimecode = GetEffectiveAudioTimecode();
449       Объявляет — const FFrameRate EffectiveAudioTimecodeRate = GetEffectiveAudioTimecodeRate();
450       Объявляет — const TRange<FFrameNumber> AudioFrameRange = GetFrameRange(InTargetRate, Audio, EffectiveAudioTimecode, EffectiveAudioTimecodeRate, bMediaStartFrameIsZero);
452       Вызывает OutMediaFrameRanges.Add(Audio, AudioFrameRange)
457 Если (InTimecodeAlignment == ETimecodeAlignment::Relative)
459   Объявляет — FFrameNumber LowestStartFrame;
461   Объявляет — bool bFirstPass = true;
462   Перебор — for (const TPair<TWeakObjectPtr<UObject>, TRange<FFrameNumber>>& MediaFrameRangePair : OutMediaFrameRanges)
464     Если (bFirstPass || MediaFrameRangePair.Value.GetLowerBoundValue() < LowestStartFrame)
466       Записывает в LowestStartFrame значение MediaFrameRangePair.Value.GetLowerBoundValue()
469     Записывает в bFirstPass значение false
472   Перебор — for (TPair<TWeakObjectPtr<UObject>, TRange<FFrameNumber>>& MediaFrameRangePair : OutMediaFrameRanges)
474     Вызывает MediaFrameRangePair.Value.SetLowerBoundValue(MediaFrameRangePair.Value.GetLowerBoundValue() - LowestStartFrame)
475     Вызывает MediaFrameRangePair.Value.SetUpperBoundValue(MediaFrameRangePair.Value.GetUpperBoundValue() - LowestStartFrame)
479 Объявляет — bool bFirstPass = true;
480 Перебор — for (const TPair<TWeakObjectPtr<UObject>, TRange<FFrameNumber>>& MediaFrameRangePair : OutMediaFrameRanges)
482   Если (MediaFrameRangePair.Key.IsValid() && (MediaFrameRangePair.Key->IsA(UImgMediaSource::StaticClass()) || MediaFrameRangePair.Key->IsA(USoundWave::StaticClass())))
485     Если (bFirstPass || MediaFrameRangePair.Value.GetLowerBoundValue() > OutProcessingFrameRange.GetLowerBoundValue())
487       Вызывает OutProcessingFrameRange.SetLowerBoundValue(MediaFrameRangePair.Value.GetLowerBoundValue())
490     Если (bFirstPass || MediaFrameRangePair.Value.GetUpperBoundValue() < OutProcessingFrameRange.GetUpperBoundValue())
492       Вызывает OutProcessingFrameRange.SetUpperBoundValue(MediaFrameRangePair.Value.GetUpperBoundValue())
495     Если (bFirstPass || MediaFrameRangePair.Value.GetLowerBoundValue() < OutMaximumFrameRange.GetLowerBoundValue())
497       Вызывает OutMaximumFrameRange.SetLowerBoundValue(MediaFrameRangePair.Value.GetLowerBoundValue())
500     Если (bFirstPass || MediaFrameRangePair.Value.GetUpperBoundValue() > OutMaximumFrameRange.GetUpperBoundValue())
502       Вызывает OutMaximumFrameRange.SetUpperBoundValue(MediaFrameRangePair.Value.GetUpperBoundValue())
505     Записывает в bFirstPass значение false
509 Если (OutProcessingFrameRange.GetUpperBoundValue() <= OutProcessingFrameRange.GetLowerBoundValue())
511   Записывает в OutProcessingFrameRange значение TRange<FFrameNumber>(0, 0)
```

<a id="sym-854477"></a>

## UFootageCaptureData::GetAudioFrameRange

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 515 · function

```
TRange<FFrameNumber> UFootageCaptureData::GetAudioFrameRange(const FFrameRate & InTargetRate,ETimecodeAlignment InTimecodeAlignment,USoundWave * InMedia,const FTimecode & InMediaTimecode,const FFrameRate & InMediaTimecodeRate)
```

AST · строки 515–528

```
517 Объявляет — bool bInMediaStartFrameIsZero = InTimecodeAlignment == ETimecodeAlignment::None;
518 Объявляет — TRange<FFrameNumber> AudioFrameRange = GetFrameRange(InTargetRate, InMedia, InMediaTimecode, InMediaTimecodeRate, bInMediaStartFrameIsZero);
520 Если (InTimecodeAlignment == ETimecodeAlignment::Relative)
522   Объявляет — FFrameNumber StartFrame = AudioFrameRange.GetLowerBoundValue();
523   Вызывает AudioFrameRange.SetLowerBoundValue(AudioFrameRange.GetLowerBoundValue() - StartFrame)
524   Вызывает AudioFrameRange.SetUpperBoundValue(AudioFrameRange.GetUpperBoundValue() - StartFrame)
527 Возвращает AudioFrameRange
```

<a id="sym-854478"></a>

## UFootageCaptureData::GetEffectiveImageTimecode

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 530 · function

```
FTimecode UFootageCaptureData::GetEffectiveImageTimecode(int32 InView) const
```

AST · строки 530–545

```
532 Вызывает check(InView < ImageSequences.Num())
534 Объявляет — FTimecode ImgSequenceTimecode = UImageSequenceTimecodeUtils::GetTimecode(ImageSequences[InView]);
535 Если (UImageSequenceTimecodeUtils::IsValidTimecode(ImgSequenceTimecode))
537   Возвращает ImgSequenceTimecode
540 Объявляет — FTimecode Timecode;
541 Объявляет — FFrameRate FrameRate;
542 Вызывает GetDefaultTimecodeInfo(Timecode, FrameRate)
544 Возвращает Timecode
```

<a id="sym-854479"></a>

## UFootageCaptureData::GetEffectiveImageTimecodeRate

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 547 · function

```
FFrameRate UFootageCaptureData::GetEffectiveImageTimecodeRate(int32 InView) const
```

AST · строки 547–562

```
549 Вызывает check(InView < ImageSequences.Num())
551 Объявляет — FFrameRate ImgSequenceFrameRate = UImageSequenceTimecodeUtils::GetFrameRate(ImageSequences[InView]);
552 Если (UImageSequenceTimecodeUtils::IsValidFrameRate(ImgSequenceFrameRate))
554   Возвращает ImgSequenceFrameRate
557 Объявляет — FTimecode Timecode;
558 Объявляет — FFrameRate FrameRate;
559 Вызывает GetDefaultTimecodeInfo(Timecode, FrameRate)
561 Возвращает FrameRate
```

<a id="sym-854480"></a>

## UFootageCaptureData::GetEffectiveDepthTimecode

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 564 · function

```
FTimecode UFootageCaptureData::GetEffectiveDepthTimecode(int32 InView) const
```

AST · строки 564–579

```
566 Вызывает check(InView < DepthSequences.Num())
568 Объявляет — FTimecode DepthSequenceTimecode = UImageSequenceTimecodeUtils::GetTimecode(DepthSequences[InView]);
569 Если (UImageSequenceTimecodeUtils::IsValidTimecode(DepthSequenceTimecode))
571   Возвращает DepthSequenceTimecode
574 Объявляет — FTimecode Timecode;
575 Объявляет — FFrameRate FrameRate;
576 Вызывает GetDefaultTimecodeInfo(Timecode, FrameRate)
578 Возвращает Timecode
```

<a id="sym-854481"></a>

## UFootageCaptureData::GetEffectiveDepthTimecodeRate

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 581 · function

```
FFrameRate UFootageCaptureData::GetEffectiveDepthTimecodeRate(int32 InView) const
```

AST · строки 581–596

```
583 Вызывает check(InView < DepthSequences.Num())
585 Объявляет — FFrameRate DepthSequenceFrameRate = UImageSequenceTimecodeUtils::GetFrameRate(DepthSequences[InView]);
586 Если (UImageSequenceTimecodeUtils::IsValidFrameRate(DepthSequenceFrameRate))
588   Возвращает DepthSequenceFrameRate
591 Объявляет — FTimecode Timecode;
592 Объявляет — FFrameRate FrameRate;
593 Вызывает GetDefaultTimecodeInfo(Timecode, FrameRate)
595 Возвращает FrameRate
```

<a id="sym-854482"></a>

## UFootageCaptureData::GetEffectiveAudioTimecode

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 598 · function

```
FTimecode UFootageCaptureData::GetEffectiveAudioTimecode() const
```

AST · строки 598–624

```
600 Объявляет — FTimecode Timecode;
601 Объявляет — bool TimecodeFromAsset = false;
603 Если (AudioTracks.Num() > 0)
605   Объявляет — const USoundWave* SoundWave = AudioTracks[0].Get();
606   Если (SoundWave != nullptr)
609     Если (USoundWaveTimecodeUtils::HasTimecode(SoundWave))
611       Записывает в Timecode значение USoundWaveTimecodeUtils::GetTimecode(SoundWave)
612       Записывает в TimecodeFromAsset значение true
617 Если (!TimecodeFromAsset)
619   Объявляет — FFrameRate FrameRate;
620   Вызывает GetDefaultTimecodeInfo(Timecode, FrameRate)
623 Возвращает Timecode
```

<a id="sym-854483"></a>

## UFootageCaptureData::GetEffectiveAudioTimecodeRate

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 626 · function

```
FFrameRate UFootageCaptureData::GetEffectiveAudioTimecodeRate() const
```

AST · строки 626–651

```
628 Объявляет — FFrameRate FrameRate;
629 Объявляет — bool TimecodeRateFromAsset = false;
631 Если (AudioTracks.Num() > 0)
633   Объявляет — const USoundWave* SoundWave = AudioTracks[0].Get();
634   Если (SoundWave != nullptr)
636     Если (USoundWaveTimecodeUtils::HasTimecodeRate(SoundWave))
638       Записывает в FrameRate значение USoundWaveTimecodeUtils::GetFrameRate(SoundWave)
639       Записывает в TimecodeRateFromAsset значение true
644 Если (!TimecodeRateFromAsset)
646   Объявляет — FTimecode Timecode;
647   Вызывает GetDefaultTimecodeInfo(Timecode, FrameRate)
650 Возвращает FrameRate
```

<a id="sym-854484"></a>

## UFootageCaptureData::GetDefaultTimecodeInfo

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 653 · function

```
void UFootageCaptureData::GetDefaultTimecodeInfo(FTimecode & OutTimecode,FFrameRate & OutFrameRate) const
```

AST · строки 653–729

```
655 Объявляет — bool bTimecodeSet = false;
656 Объявляет — bool bFrameRateSet = false;
658 Перебор — for (const TObjectPtr<class UImgMediaSource>& ImageSequence : ImageSequences)
660   Если (ImageSequence.Get() != nullptr)
662     Объявляет — FTimecode Timecode = UImageSequenceTimecodeUtils::GetTimecode(ImageSequence);
663     Объявляет — FFrameRate FrameRate = UImageSequenceTimecodeUtils::GetFrameRate(ImageSequence);
665     Если (!bTimecodeSet && UImageSequenceTimecodeUtils::IsValidTimecode(Timecode))
667       Записывает в OutTimecode значение MoveTemp(Timecode)
668       Записывает в bTimecodeSet значение true
671     Если (!bFrameRateSet && UImageSequenceTimecodeUtils::IsValidFrameRate(FrameRate))
673       Записывает в OutFrameRate значение MoveTemp(FrameRate)
674       Записывает в bFrameRateSet значение true
679 Перебор — for (const TObjectPtr<class UImgMediaSource>& DepthSequence : DepthSequences)
681   Если (DepthSequence.Get() != nullptr)
683     Объявляет — FTimecode Timecode = UImageSequenceTimecodeUtils::GetTimecode(DepthSequence);
684     Объявляет — FFrameRate FrameRate = UImageSequenceTimecodeUtils::GetFrameRate(DepthSequence);
686     Если (!bTimecodeSet && UImageSequenceTimecodeUtils::IsValidTimecode(Timecode))
688       Записывает в OutTimecode значение MoveTemp(Timecode)
689       Записывает в bTimecodeSet значение true
692     Если (!bFrameRateSet && UImageSequenceTimecodeUtils::IsValidFrameRate(FrameRate))
694       Записывает в OutFrameRate значение MoveTemp(FrameRate)
695       Записывает в bFrameRateSet значение true
700 Если (AudioTracks.Num() > 0)
702   Объявляет — const USoundWave* SoundWave = AudioTracks[0].Get();
703   Если (SoundWave != nullptr)
706     Если (!bTimecodeSet && USoundWaveTimecodeUtils::HasTimecode(SoundWave))
708       Записывает в OutTimecode значение USoundWaveTimecodeUtils::GetTimecode(SoundWave)
709       Записывает в bTimecodeSet значение true
712     Если (!bFrameRateSet)
714       Записывает в OutFrameRate значение USoundWaveTimecodeUtils::GetFrameRate(SoundWave)
715       Записывает в bFrameRateSet значение true
720 Если (!bTimecodeSet)
722   Записывает в OutTimecode значение FTimecode(0, 0, 0, 0, false)
725 Если (!bFrameRateSet)
727   Записывает в OutFrameRate значение FFrameRate(30, 1)
```

<a id="sym-854485"></a>

## UFootageCaptureData::PostLoad

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 731 · function

```
void UFootageCaptureData::PostLoad()
```

AST · строки 731–843

```
733 Вызывает Super::PostLoad()
735 Если (Metadata.DeviceModel_DEPRECATED != EFootageDeviceClass::Unspecified)
737   Записывает в Metadata.DeviceClass значение Metadata.DeviceModel_DEPRECATED
738   Записывает в Metadata.DeviceModel_DEPRECATED значение EFootageDeviceClass::Unspecified
741 Если (CameraCalibration_DEPRECATED != nullptr)
743   Вызывает CameraCalibrations.Add(MoveTemp(CameraCalibration_DEPRECATED))
744   Записывает в CameraCalibration_DEPRECATED значение nullptr
747 Если (Audio_DEPRECATED != nullptr)
749   Вызывает AudioTracks.Add(MoveTemp(Audio_DEPRECATED))
750   Записывает в Audio_DEPRECATED значение nullptr
753 Если (!Audios_DEPRECATED.IsEmpty())
755   Перебор — for (TObjectPtr<USoundWave> Audio : Audios_DEPRECATED)
757     Вызывает AudioTracks.Add(MoveTemp(Audio))
759   Вызывает Audios_DEPRECATED.Empty()
762 Объявляет — TQueue<TWeakObjectPtr<UObject>> ObjectsToMarkDirty;
764 Ветка препроцессора — #if WITH_EDITOR
765   Перебор — for (FFootageCaptureView& View : Views_DEPRECATED)
767     Если (View.bImageTimecodePresent)
769       Вызывает UImageSequenceTimecodeUtils::SetTimecodeInfo(View.ImageTimecode, View.ImageTimecodeRate, View.ImageSequence.Get())
772     Вызывает ObjectsToMarkDirty.Enqueue(View.ImageSequence)
773     Вызывает ImageSequences.Add(MoveTemp(View.ImageSequence))
775     Если (View.bDepthTimecodePresent)
777       Вызывает UImageSequenceTimecodeUtils::SetTimecodeInfo(View.DepthTimecode, View.DepthTimecodeRate, View.DepthSequence.Get())
780     Вызывает ObjectsToMarkDirty.Enqueue(View.DepthSequence)
781     Вызывает DepthSequences.Add(MoveTemp(View.DepthSequence))
784 Если (AudioTracks.Num() > 0 && bAudioTimecodePresent_DEPRECATED == true)
786   Объявляет — USoundWave* SoundWave = AudioTracks[0].Get();
787   Вызывает check(IsValid(SoundWave))
789   Вызывает USoundWaveTimecodeUtils::SetTimecodeInfo(AudioTimecode_DEPRECATED, AudioTimecodeRate_DEPRECATED, SoundWave)
790   Записывает в bAudioTimecodePresent_DEPRECATED значение false
791   Вызывает ObjectsToMarkDirty.Enqueue(SoundWave)
795 Перебор — for (TObjectPtr<UCameraCalibration> CalibrationAsset : CameraCalibrations)
797   Если (IsValid(CalibrationAsset))
799     Перебор — for (FExtendedLensFile& Calibration : CalibrationAsset->CameraCalibrations)
801       Объявляет — ULensFile* LensFile = Calibration.LensFile;
802       Если (IsValid(LensFile))
804         Если (UPackage* AssetPackage = LensFile->GetPackage())
806           Ветка препроцессора — #if WITH_METADATA
807             Если (AssetPackage && !AssetPackage->GetMetaData().HasValue(LensFile, TEXT("CameraId")))
809               Вызывает AssetPackage->GetMetaData().SetValue(LensFile, TEXT("CameraId"), *Calibration.Name)
810               Вызывает ObjectsToMarkDirty.Enqueue(LensFile)
819 Ветка препроцессора — #if WITH_EDITOR
829   Если (!ObjectsToMarkDirty.IsEmpty())
831     Объявляет — using namespace UE::CaptureManager;
833     Объявляет — ICaptureDataEditorBridge& EditorBridge = FModuleManager::LoadModuleChecked<ICaptureDataEditorBridge>("CaptureDataEditor");
835     Объявляет — TWeakObjectPtr<UObject> ObjectToMarkDirty;
837     Цикл с условием — while (ObjectsToMarkDirty.Dequeue(ObjectToMarkDirty))
839       Вызывает EditorBridge.DeferMarkDirty(MoveTemp(ObjectToMarkDirty))
```

<a id="sym-854486"></a>

## UFootageCaptureData::PopulateCameraNames

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 845 · function

```
void UFootageCaptureData::PopulateCameraNames(UFootageCaptureData * InFootageCaptureData,FString & InOutCamera,TArray<TSharedPtr<FString>> & OutCameraNames)
```

AST · строки 845–896

```
847 Вызывает OutCameraNames.Reset()
849 Если (InFootageCaptureData)
851   Если (InFootageCaptureData->CameraCalibrations.IsEmpty())
853     Цикл — for (int32 Index = 0; Index < InFootageCaptureData->ImageSequences.Num(); ++Index)
855       Вызывает OutCameraNames.Add(MakeShared<FString>(FString::Printf(TEXT("Camera %i"), Index)))
858   Иначе
860     Объявляет — const UCameraCalibration* CameraCalibration = InFootageCaptureData->CameraCalibrations[0];
861     Если (CameraCalibration)
863       Перебор — for (const FExtendedLensFile& LensFile : CameraCalibration->CameraCalibrations)
865         Если (!LensFile.IsDepthCamera)
867           Вызывает OutCameraNames.Add(MakeShared<FString>(LensFile.Name))
874 Если (OutCameraNames.IsEmpty())
876   Записывает в InOutCamera значение TEXT("")
878 Иначе
880   Объявляет — bool bNameFound = false;
882   Перебор — for (TSharedPtr<FString> Name : OutCameraNames)
884     Если (*Name == InOutCamera)
886       Записывает в bNameFound значение true
887       Выходит из ближайшего цикла или switch — break;
891   Если (!bNameFound)
893     Записывает в InOutCamera значение *OutCameraNames[0]
```

<a id="sym-854487"></a>

## FindCameraByName

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 899 · function

```
int32 FindCameraByName(const TArray<TObjectPtr<UImgMediaSource>> & InSequence,const FString & InName)
```

AST · строки 899–923

```
901 Цикл — for (int32 Index = 0; Index < InSequence.Num(); ++Index)
903   Объявляет — TObjectPtr<const UImgMediaSource> ImageSequence = InSequence[Index];
905   Объявляет — UPackage* Package = ImageSequence.GetPackage();
906   Вызывает check(Package)
908   Объявляет — FMetaData& MetaData = Package->GetMetaData();
909   Если (!MetaData.HasValue(ImageSequence, "CameraId"))
912     Возвращает INDEX_NONE
915   Объявляет — FString CameraId = MetaData.GetValue(ImageSequence, "CameraId");
916   Если (CameraId == InName)
918     Возвращает Index
922 Возвращает INDEX_NONE
```

<a id="sym-854488"></a>

## CheckCalibrationArray

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 926 · function

```
int32 CheckCalibrationArray(const TArray<FExtendedLensFile> & InCalibrationArray,const FString & InName,bool bIsDepth)
```

AST · строки 926–947

```
928 Объявляет — int32 Index = 0;
929 Перебор — for (const FExtendedLensFile& Calibration : InCalibrationArray)
932   Если (Calibration.IsDepthCamera != bIsDepth)
934     Переходит к следующей итерации — continue;
937   Если (Calibration.Name == InName)
939     Возвращает Index
943   Операция — ++Index
946 Возвращает INDEX_NONE
```

<a id="sym-854489"></a>

## UFootageCaptureData::GetViewIndexByCameraName

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 949 · function

```
int32 UFootageCaptureData::GetViewIndexByCameraName(const FString & InName) const
```

AST · строки 949–1017

```
951 Если (CameraCalibrations.IsEmpty())
953   Объявляет — int32 Index = INDEX_NONE;
955   Объявляет — TArray<FString> Tokens;
956   Вызывает InName.ParseIntoArray(Tokens, TEXT(" "))
958   Если (Tokens.Num() == 2 && Tokens[1].IsNumeric())
960     Записывает в Index значение FCString::Atoi(*Tokens[1])
963   Возвращает Index
967 Вызывает ensure(CameraCalibrations.Num() >= 1)
969 Если (!CameraCalibrations[0])
971   Возвращает INDEX_NONE
974 Объявляет — int32 Index = INDEX_NONE;
976 Ветка препроцессора — #if WITH_EDITORONLY_DATA
977   Записывает в Index значение FindCameraByName(ImageSequences, InName)
978   Если (Index != INDEX_NONE)
980     Возвращает Index
983   Записывает в Index значение FindCameraByName(DepthSequences, InName)
984   Если (Index != INDEX_NONE)
986     Возвращает Index
991 Записывает в Index значение CheckCalibrationArray(CameraCalibrations[0]->CameraCalibrations, InName, false)
993 Если (Index != INDEX_NONE && ImageSequences.IsValidIndex(Index))
995   Возвращает Index
999 Записывает в Index значение CheckCalibrationArray(CameraCalibrations[0]->CameraCalibrations, InName, true)
1001 Если (Index != INDEX_NONE && DepthSequences.IsValidIndex(Index))
1003   Возвращает Index
1006 Объявляет — const FString AvailableNames = BuildAvailableCalibrationsString();
1008 Вызывает UE_LOGF( LogCaptureDataCore, Warning, "Camera name \"%ls\" could not be found among the calibrations of the capture data asset. Available names are %ls", *InName, *AvailableNames )
1016 Возвращает INDEX_NONE
```

<a id="sym-854490"></a>

## UFootageCaptureData::BuildAvailableCalibrationsString

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureData.cpp, строка 1019 · function

```
FString UFootageCaptureData::BuildAvailableCalibrationsString() const
```

AST · строки 1019–1045

```
1024 Объявляет — FString CalibrationNames = TEXT("[");
1026 Если (!CameraCalibrations.IsEmpty())
1029   Объявляет — const TArray<FExtendedLensFile>& LensFiles = CameraCalibrations[0]->CameraCalibrations;
1031   Если (!LensFiles.IsEmpty())
1033     Обновляет CalibrationNames операцией += с LensFiles[0].Name
1036   Цикл — for (int32 Index = 1; Index < LensFiles.Num(); ++Index)
1038     Обновляет CalibrationNames операцией += с FString::Printf(TEXT(", %s"), *LensFiles[Index].Name)
1042 Обновляет CalibrationNames операцией += с TEXT("]")
1044 Возвращает CalibrationNames
```

<a id="sym-854491"></a>

## FCaptureDataCoreModule::StartupModule

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureDataCoreModule.cpp, строка 15 · function

```
void FCaptureDataCoreModule::StartupModule()
```

AST · строки 15–19

```
17 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
18 Вызывает AssetRegistryModule.Get().OnFilesLoaded().AddRaw(this, &FCaptureDataCoreModule::CheckAssetMigration)
```

<a id="sym-854492"></a>

## FCaptureDataCoreModule::ShutdownModule

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureDataCoreModule.cpp, строка 21 · function

```
void FCaptureDataCoreModule::ShutdownModule()
```

AST · строки 21–24

```
22 Пустое тело функции.
```

<a id="sym-854493"></a>

## FCaptureDataCoreModule::CheckAssetMigration

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureDataCoreModule.cpp, строка 29 · function

```
void FCaptureDataCoreModule::CheckAssetMigration()
```

AST · строки 29–56

```
31 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
32 Объявляет — TArray<FAssetData> Assets;
35 Объявляет — FARFilter Filter;
36 Вызывает Filter.ClassPaths.Add(FTopLevelAssetPath(FName("/Script/MetaHumanCaptureData"), FName("FootageCaptureData")))
37 Вызывает Filter.ClassPaths.Add(FTopLevelAssetPath(FName("/Script/MetaHumanCaptureData"), FName("MeshCaptureData")))
38 Вызывает Filter.ClassPaths.Add(FTopLevelAssetPath(FName("/Script/MetaHumanCore"), FName("MetaHumanCameraCalibration")))
39 Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
41 Вызывает AssetRegistryModule.Get().GetAssets(Filter, Assets)
44 Если (!Assets.IsEmpty())
46   Вызывает UE_LOGF(LogCaptureDataCore, Display, "Found %d Capture Data assets which need to be updated. Starting update ...", Assets.Num())
47   Перебор — for (FAssetData AssetData : Assets)
49     Если (UObject* Asset = AssetData.GetAsset())
51       Вызывает Asset->ReloadConfig()
54   Вызывает UE_LOGF(LogCaptureDataCore, Display, "Finished updating Capture Data assets")
```

<a id="sym-854494"></a>

## FCaptureDataCoreModule::StartupModule

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureDataCoreModule.h, строка 12 · prototype

```
void FCaptureDataCoreModule::StartupModule()
```

[Разбор связанной реализации](symbols-0855.md#sym-854491)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-854495"></a>

## FCaptureDataCoreModule::ShutdownModule

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureDataCoreModule.h, строка 13 · prototype

```
void FCaptureDataCoreModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0855.md#sym-854492)

<a id="sym-854496"></a>

## FCaptureDataCoreModule::CheckAssetMigration

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureDataCoreModule.h, строка 17 · prototype

```
void FCaptureDataCoreModule::CheckAssetMigration()
```

[Разбор связанной реализации](symbols-0855.md#sym-854493)

<a id="sym-854497"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/CaptureDataLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogCaptureDataCore)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-854498"></a>

## FFrameRange::operator ==

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/FrameRange.cpp, строка 7 · function

```
bool FFrameRange::operator ==(const FFrameRange & InOther) const
```

AST · строки 7–10

```
9 Возвращает (Name == InOther.Name && StartFrame == InOther.StartFrame && EndFrame == InOther.EndFrame)
```

<a id="sym-854499"></a>

## FFrameRange::ContainsFrame

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/FrameRange.cpp, строка 12 · function

```
bool FFrameRange::ContainsFrame(int32 InFrame,const TArray<FFrameRange> & InFrameRangeArray)
```

AST · строки 12–25

```
14 Перебор — for (const FFrameRange& FrameRange : InFrameRangeArray)
16   Если ((FrameRange.StartFrame >= 0 || FrameRange.EndFrame >= 0) && (FrameRange.StartFrame < 0 || InFrame >= FrameRange.StartFrame) && //-V590 (FrameRange.EndFrame < 0 || InFrame <= FrameRange.EndFrame))
20     Возвращает true
24 Возвращает false
```

<a id="sym-854500"></a>

## PackIntoFrameRanges

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/FrameRange.cpp, строка 27 · function

```
TArray<FFrameRange> PackIntoFrameRanges(TArray<FFrameNumber> InFrameNumbers)
```

AST · строки 27–73

```
29 Объявляет — TArray<FFrameRange> FrameRanges;
31 Если (InFrameNumbers.IsEmpty())
33   Возвращает FrameRanges
37 Вызывает InFrameNumbers.Sort()
39 Объявляет — TOptional<FFrameNumber> LastFrameNumber;
40 Объявляет — TOptional<FFrameNumber> CurrentRangeStart;
42 Перебор — for (const FFrameNumber FrameNumber : InFrameNumbers)
44   Если (!CurrentRangeStart.IsSet())
46     Записывает в CurrentRangeStart значение FrameNumber
49   Если (!LastFrameNumber.IsSet())
51     Записывает в LastFrameNumber значение FrameNumber
54   Если (FrameNumber - *LastFrameNumber > 1)
56     Объявляет — FFrameRange NewRange;
57     Записывает в NewRange.StartFrame значение CurrentRangeStart->Value
58     Записывает в NewRange.EndFrame значение LastFrameNumber->Value
59     Записывает в CurrentRangeStart значение FrameNumber
61     Вызывает FrameRanges.Emplace(MoveTemp(NewRange))
64   Записывает в LastFrameNumber значение FrameNumber
67 Объявляет — FFrameRange LastRange;
68 Записывает в LastRange.StartFrame значение CurrentRangeStart->Value
69 Записывает в LastRange.EndFrame значение LastFrameNumber->Value
70 Вызывает FrameRanges.Emplace(MoveTemp(LastRange))
72 Возвращает FrameRanges
```

<a id="sym-854501"></a>

## UE::CaptureData::FImageSequencePathChecker::FImageSequencePathChecker

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/ImageSequencePathChecker.cpp, строка 22 · function

```
UE::CaptureData::FImageSequencePathChecker::FImageSequencePathChecker(FText InAssetDisplayName)
```

AST · строки 22–27

```
22 Инициализирует — : NumCaptureDataFootageAssets(0), NumInvalidImageSequences(0), AssetDisplayName(MoveTemp(InAssetDisplayName))
26 Пустое тело функции.
```

<a id="sym-854502"></a>

## UE::CaptureData::FImageSequencePathChecker::Check

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/ImageSequencePathChecker.cpp, строка 29 · function

```
void UE::CaptureData::FImageSequencePathChecker::Check(const UFootageCaptureData & InCaptureData)
```

AST · строки 29–57

```
31 Операция — ++NumCaptureDataFootageAssets
33 Объявляет — const TArray<UFootageCaptureData::FPathAssociation> InvalidImageSequences = InCaptureData.CheckImageSequencePaths();
34 Обновляет NumInvalidImageSequences операцией += с InvalidImageSequences.Num()
36 Если (!InvalidImageSequences.IsEmpty())
38   Вызывает UE_LOGF( LogCaptureDataCore, Warning, "%ls contains image sequence(s) with missing data (see below): %ls", *AssetDisplayName.ToString(), *InCaptureData.GetPathName() )
46   Перебор — for (const UFootageCaptureData::FPathAssociation& InvalidImageSequence : InvalidImageSequences)
48     Вызывает UE_LOGF( LogCaptureDataCore, Warning, "Image sequence path does not exist or is not a folder: %ls (%ls)", *InvalidImageSequence.PathOnDisk, *InvalidImageSequence.AssetPath )
```

<a id="sym-854503"></a>

## UE::CaptureData::FImageSequencePathChecker::DisplayDialog

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/ImageSequencePathChecker.cpp, строка 59 · function

```
void UE::CaptureData::FImageSequencePathChecker::DisplayDialog() const
```

AST · строки 59–69

```
61 Объявляет — FFormatNamedArguments Args;
62 Вызывает Args.Add(TEXT("NumCaptureDataFootageAssets"), NumCaptureDataFootageAssets)
63 Вызывает Args.Add(TEXT("AssetDisplayName"), AssetDisplayName)
64 Вызывает Args.Add(TEXT("NumInvalidImageSequences"), NumInvalidImageSequences)
66 Объявляет — const FText DialogMessage = FText::Format(DialogMessageFormat, Args);
68 Вызывает FMessageDialog::Open(EAppMsgType::Ok, DialogMessage, DialogTitle)
```

<a id="sym-854504"></a>

## UE::CaptureData::FImageSequencePathChecker::HasError

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/ImageSequencePathChecker.cpp, строка 71 · function

```
bool UE::CaptureData::FImageSequencePathChecker::HasError() const
```

Результат определяет оператор > для левого операнда NumInvalidImageSequences и правого операнда 0.

AST · строки 71–74

```
73 Возвращает NumInvalidImageSequences > 0
```

<a id="sym-854505"></a>

## FImageSequenceUtils::GetImageSequencePathAndFilesFromAsset

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/ImageSequenceUtils.cpp, строка 17 · function

```
bool FImageSequenceUtils::GetImageSequencePathAndFilesFromAsset(const UImgMediaSource * InImgSequence,FString & OutFullSequencePath,TArray<FString> & OutImageFiles)
```

AST · строки 17–27

```
19 Если (InImgSequence == nullptr)
21   Возвращает false
24 Записывает в OutFullSequencePath значение InImgSequence->GetFullPath()
26 Возвращает GetImageSequenceFilesFromPath(OutFullSequencePath, OutImageFiles)
```

<a id="sym-854506"></a>

## FImageSequenceUtils::GetImageSequenceFilesFromPath

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/ImageSequenceUtils.cpp, строка 29 · function

```
bool FImageSequenceUtils::GetImageSequenceFilesFromPath(const FString & InFullSequencePath,TArray<FString> & OutImageFiles,bool bInSort)
```

AST · строки 29–70

```
31 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(TEXT("ImageWrapper"));
32 Объявляет — IFileManager& FileManager = IFileManager::Get();
34 Объявляет — bool bIterateResult = FileManager.IterateDirectory(*InFullSequencePath, [&OutImageFiles, &ImageWrapperModule](const TCHAR* InFilenameOrDirectory, bool bInIsDirectory) { if (!bInIsDirectory) { EImageFormat Format = ImageWrapperModule.GetImageFormatFromExtension(*FPaths::GetExtension(InFilenameOrDirectory)); if (Format != EImageFormat::Invalid) { OutImageFiles.Add(FPaths::GetCleanFilename(InFilenameOrDirectory)); } } return true; });
48 Если (bInSort)
50   Объявляет — using namespace UE::CaptureData;
52   Объявляет — FRegexPattern Pattern = GetRegexPattern();
53   Вызывает OutImageFiles.Sort([&Pattern](const FString& InLeft, const FString& InRight) { FString Dummy; FString LeftDigits, RightDigits; bool bSuccess = ExtractInfoFromFileName(Pattern, InLeft, Dummy, LeftDigits, Dummy); bSuccess = bSuccess && ExtractInfoFromFileName(Pattern, InRight, Dummy, RightDigits, Dummy); if (bSuccess) { return FCString::Atoi(*LeftDigits) < FCString::Atoi(*RightDigits); } return InLeft < InRight; })
69 Возвращает !OutImageFiles.IsEmpty() && bIterateResult
```

<a id="sym-854507"></a>

## FImageSequenceUtils::GetImageSequenceFilesFromPath::__anonf01c0ebe0102

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/ImageSequenceUtils.cpp, строка 35 · function

```
FImageSequenceUtils::GetImageSequenceFilesFromPath::__anonf01c0ebe0102(const TCHAR* InFilenameOrDirectory, bool bInIsDirectory)
```

Лямбда AST · строки 35–46

```
34 Захват лямбды — [&OutImageFiles, &ImageWrapperModule]
36 Если (!bInIsDirectory)
38   Объявляет — EImageFormat Format = ImageWrapperModule.GetImageFormatFromExtension(*FPaths::GetExtension(InFilenameOrDirectory));
39   Если (Format != EImageFormat::Invalid)
41     Вызывает OutImageFiles.Add(FPaths::GetCleanFilename(InFilenameOrDirectory))
45 Возвращает true
```

<a id="sym-854508"></a>

## FImageSequenceUtils::GetImageSequenceFilesFromPath::__anonf01c0ebe0202

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/ImageSequenceUtils.cpp, строка 54 · function

```
FImageSequenceUtils::GetImageSequenceFilesFromPath::__anonf01c0ebe0202(const FString& InLeft, const FString& InRight)
```

Лямбда AST · строки 54–66

```
53 Захват лямбды — [&Pattern]
55 Объявляет — FString Dummy;
56 Объявляет — FString LeftDigits, RightDigits;
57 Объявляет — bool bSuccess = ExtractInfoFromFileName(Pattern, InLeft, Dummy, LeftDigits, Dummy);
58 Записывает в bSuccess значение bSuccess && ExtractInfoFromFileName(Pattern, InRight, Dummy, RightDigits, Dummy)
60 Если (bSuccess)
62   Возвращает FCString::Atoi(*LeftDigits) < FCString::Atoi(*RightDigits)
65 Возвращает InLeft < InRight
```

<a id="sym-854509"></a>

## FImageSequenceUtils::GetImageSequenceInfoFromAsset

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/ImageSequenceUtils.cpp, строка 72 · function

```
bool FImageSequenceUtils::GetImageSequenceInfoFromAsset(const class UImgMediaSource * InImgSequence,FIntVector2 & OutDimensions,int32 & OutNumImages)
```

AST · строки 72–81

```
74 Если (InImgSequence == nullptr)
76   Вызывает UE_LOGF(LogCaptureDataCore, Warning, "GetImageSequenceInfoFromAsset: InImgSequence is null.")
77   Возвращает false
80 Возвращает GetImageSequenceInfoFromPath(InImgSequence->GetFullPath(), OutDimensions, OutNumImages)
```

<a id="sym-854510"></a>

## FImageSequenceUtils::GetImageSequenceInfoFromPath

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/ImageSequenceUtils.cpp, строка 83 · function

```
bool FImageSequenceUtils::GetImageSequenceInfoFromPath(const FString & InFullSequencePath,FIntVector2 & OutDimensions,int32 & OutNumImages)
```

AST · строки 83–124

```
85 Объявляет — TArray<FString> ImageFiles;
86 Объявляет — bool bFoundImages = GetImageSequenceFilesFromPath(InFullSequencePath, ImageFiles, false);
88 Если (!bFoundImages)
90   Вызывает UE_LOGF(LogCaptureDataCore, Warning, "GetImageSequenceInfoFromPath: No image files found in '%ls'.", *InFullSequencePath)
91   Возвращает false
94 Записывает в OutNumImages значение ImageFiles.Num()
96 Если (ImageFiles.IsEmpty())
98   Вызывает UE_LOGF(LogCaptureDataCore, Warning, "GetImageSequenceInfoFromPath: Image file list is empty for '%ls'.", *InFullSequencePath)
99   Возвращает false
102 Объявляет — const FString SampleImagePath = InFullSequencePath / ImageFiles[0];
104 Объявляет — TArray<uint8> RawFileData;
105 Если (!FFileHelper::LoadFileToArray(RawFileData, *SampleImagePath))
107   Вызывает UE_LOGF(LogCaptureDataCore, Warning, "GetImageSequenceInfoFromPath: Failed to load file '%ls'.", *SampleImagePath)
108   Возвращает false
111 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(TEXT("ImageWrapper"));
112 Объявляет — EImageFormat ImageFormat = ImageWrapperModule.DetectImageFormat(RawFileData.GetData(), RawFileData.Num());
113 Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(ImageFormat);
115 Если (!ImageWrapper.IsValid() || !ImageWrapper->SetCompressed(RawFileData.GetData(), RawFileData.Num()))
117   Вызывает UE_LOGF(LogCaptureDataCore, Warning, "GetImageSequenceInfoFromPath: Failed to decode image '%ls'.", *SampleImagePath)
118   Возвращает false
121 Записывает в OutDimensions.X значение ImageWrapper->GetWidth()
122 Записывает в OutDimensions.Y значение ImageWrapper->GetHeight()
123 Возвращает true
```

<a id="sym-854511"></a>

## FImageSequenceUtils::IsImageSequenceValid

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/ImageSequenceUtils.cpp, строка 127 · function

```
bool FImageSequenceUtils::IsImageSequenceValid(const UImgMediaSource * InImgSequence)
```

AST · строки 127–161

```
129 Если (!InImgSequence)
131   Возвращает false
134 Объявляет — FString FullImageSequencePath = InImgSequence->GetFullPath();
136 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(TEXT("ImageWrapper"));
137 Объявляет — IFileManager& FileManager = IFileManager::Get();
139 Объявляет — bool bImageFound = false;
141 Вызывает FileManager.IterateDirectory(*FullImageSequencePath, [&bImageFound, &ImageWrapperModule](const TCHAR* InFilenameOrDirectory, bool bInIsDirectory) { if (bInIsDirectory) { return true; } EImageFormat Format = ImageWrapperModule.GetImageFormatFromExtension(*FPaths::GetExtension(InFilenameOrDirectory)); if (Format == EImageFormat::Invalid) { return true; } bImageFound = true; // Break the loop when we find the image return false; })
160 Возвращает bImageFound
```

<a id="sym-854512"></a>

## FImageSequenceUtils::IsImageSequenceValid::__anonf01c0ebe0302

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/ImageSequenceUtils.cpp, строка 142 · function

```
FImageSequenceUtils::IsImageSequenceValid::__anonf01c0ebe0302(const TCHAR* InFilenameOrDirectory, bool bInIsDirectory)
```

Лямбда AST · строки 142–158

```
141 Захват лямбды — [&bImageFound, &ImageWrapperModule]
143 Если (bInIsDirectory)
145   Возвращает true
148 Объявляет — EImageFormat Format = ImageWrapperModule.GetImageFormatFromExtension(*FPaths::GetExtension(InFilenameOrDirectory));
149 Если (Format == EImageFormat::Invalid)
151   Возвращает true
154 Записывает в bImageFound значение true
157 Возвращает false
```

<a id="sym-854513"></a>

## FOpenCVHelperLocal::ConvertCoordinateSystem

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/OpenCVHelperLocal.cpp, строка 6 · function

```
void FOpenCVHelperLocal::ConvertCoordinateSystem(FTransform & Transform,const EAxis SrcXInDstAxis,const EAxis SrcYInDstAxis,const EAxis SrcZInDstAxis)
```

AST · строки 6–25

```
18 Объявляет — FMatrix M12 = FMatrix::Identity;
20 Вызывает M12.SetColumn(0, UnitVectorFromAxisEnum(SrcXInDstAxis))
21 Вызывает M12.SetColumn(1, UnitVectorFromAxisEnum(SrcYInDstAxis))
22 Вызывает M12.SetColumn(2, UnitVectorFromAxisEnum(SrcZInDstAxis))
24 Вызывает Transform.SetFromMatrix(M12.GetTransposed() * Transform.ToMatrixWithScale() * M12)
```

<a id="sym-854514"></a>

## FOpenCVHelperLocal::ConvertUnrealToOpenCV

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/OpenCVHelperLocal.cpp, строка 27 · function

```
void FOpenCVHelperLocal::ConvertUnrealToOpenCV(FTransform & Transform)
```

Передаёт управление ConvertCoordinateSystem с аргументами Transform, EAxis::Y, EAxis::Zn, EAxis::X. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает ConvertCoordinateSystem(Transform, EAxis::Y, EAxis::Zn, EAxis::X)
```

<a id="sym-854515"></a>

## FOpenCVHelperLocal::ConvertOpenCVToUnreal

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/OpenCVHelperLocal.cpp, строка 32 · function

```
void FOpenCVHelperLocal::ConvertOpenCVToUnreal(FTransform & Transform)
```

Передаёт управление ConvertCoordinateSystem с аргументами Transform, EAxis::Z, EAxis::X, EAxis::Yn. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает ConvertCoordinateSystem(Transform, EAxis::Z, EAxis::X, EAxis::Yn)
```

<a id="sym-854516"></a>

## FOpenCVHelperLocal::ConvertUnrealToOpenCV

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/OpenCVHelperLocal.cpp, строка 37 · function

```
FVector FOpenCVHelperLocal::ConvertUnrealToOpenCV(const FVector & Vector)
```

Возвращает результат FVector с аргументами Vector.Y, -Vector.Z, Vector.X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает FVector(Vector.Y, -Vector.Z, Vector.X)
```

<a id="sym-854517"></a>

## FOpenCVHelperLocal::ConvertOpenCVToUnreal

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/OpenCVHelperLocal.cpp, строка 42 · function

```
FVector FOpenCVHelperLocal::ConvertOpenCVToUnreal(const FVector & Vector)
```

Возвращает результат FVector с аргументами Vector.Z, Vector.X, -Vector.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает FVector(Vector.Z, Vector.X, -Vector.Y)
```

<a id="sym-854518"></a>

## FOpenCVHelperLocal::ConvertOpenCVToUnreal

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/OpenCVHelperLocal.cpp, строка 47 · function

```
void FOpenCVHelperLocal::ConvertOpenCVToUnreal(const FMatrix & InRotationOpenCV,const FVector & InTranslationOpenCV,FRotator & OutRotatorUE,FVector & OutTranslationUE)
```

AST · строки 47–60

```
53 Объявляет — FVector XAxisUE = FVector(InRotationOpenCV.M[2][2], InRotationOpenCV.M[2][0], -InRotationOpenCV.M[2][1]);
54 Объявляет — FVector YAxisUE = FVector(InRotationOpenCV.M[0][2], InRotationOpenCV.M[0][0], -InRotationOpenCV.M[0][1]);
55 Объявляет — FMatrix RotationUE = FRotationMatrix::MakeFromXY(XAxisUE, YAxisUE);
58 Записывает в OutTranslationUE значение FVector(InTranslationOpenCV.Z, InTranslationOpenCV.X, -InTranslationOpenCV.Y)
59 Записывает в OutRotatorUE значение TransformConverter<FRotator>::Convert(RotationUE)
```

<a id="sym-854519"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/Tests/FootageCaptureMetadata.spec.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFootageCaptureMetadataSpec,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-854520"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/Tests/FootageCaptureMetadata.spec.cpp, строка 16 · function

```
END_DEFINE_SPEC(FootageCaptureMetadataSpec)
```

Границы Ctags · строки 16–82

```
19 Вызывает Describe("SetDeviceClass", [this]() { // https://theapplewiki.com/wiki/Models ModelNameToDeviceClass.Reset(); ModelNameToDeviceClass.Add("iPhone10,1", EFootageDeviceClass::iPhone11OrEarlier); // iPhone 8 (1) ModelNameToDeviceClass.Add("iPhone10,2", EFootageDeviceClass::iPhone11OrEarlier); // iPhone 8 Plus (1) ModelNameToDeviceClass.Add("iPhone10,3", EFootageDeviceClass::iPhone11OrEarlier); // iPhone X (1) ModelNameToDeviceClass.Add("iPhone10,4", EFootageDeviceClass::iPhone11OrEarlier); // iPhone 8 (2) ModelNameToDeviceClass.Add("iPhone10,5", EFootageDeviceClass::iPhone11OrEarlier); // iPhone Plus (2) ModelNameToDeviceClass.Add("iPhone10,6", EFootageDeviceClass::iPhone11OrEarlier); // iPhone X (2) ModelNameToDeviceClass.Add("iPhone11,2", EFootageDeviceClass::iPhone11OrEarlier); // iPhone XS ModelNameToDeviceClass.Add("iPhone11,4", EFootageDeviceClass::iPhone11OrEarlier); // iPhone XS Max (1) ModelNameToDeviceClass.Add("iPhone11,6", EFootageDeviceClass::iPhone11OrEarlier); // iPhone XS Max (2) ModelNameToDeviceClass.Add("iPhone11,8", EFootageDeviceClass::iPhone11OrEarlier); // iPhone XR ModelNameToDeviceClass.Add("iPhone12,1", EFootageDeviceClass::iPhone11OrEarlier); // iPhone 11 ModelNameToDeviceClass.Add("iPhone12,3", EFootageDeviceClass::iPhone11OrEarlier); // iPhone 11 Pro ModelNameToDeviceClass.Add("iPhone12,5", EFootageDeviceClass::iPhone11OrEarlier); // iPhone 11 Pro Max ModelNameToDeviceClass.Add("iPhone12,8", EFootageDeviceClass::OtheriOSDevice); // iPhone SE 2 ModelNameToDeviceClass.Add("iPhone13,1", EFootageDeviceClass::iPhone12); // iPhone 12 Mini ModelNameToDeviceClass.Add("iPhone13,2", EFootageDeviceClass::iPhone12); // iPhone 12 ModelNameToDeviceClass.Add("iPhone13,3", EFootageDeviceClass::iPhone12); // iPhone 12 Pro ModelNameToDeviceClass.Add("iPhone13,4", EFootageDeviceClass::iPhone12); // iPhone 12 Pro Max ModelNameToDeviceClass.Add("iPhone14,2", EFootageDeviceClass::iPhone13); // iPhone 13 Pro ModelNameToDeviceClass.Add("iPhone14,3", EFootageDeviceClass::iPhone13); // iPhone 13 Pro Max ModelNameToDeviceClass.Add("iPhone14,4", EFootageDeviceClass::iPhone13); // iPhone 13 Mini ModelNameToDeviceClass.Add("iPhone14,5", EFootageDeviceClass::iPhone13); // iPhone 13 ModelNameToDeviceClass.Add("iPhone14,6", EFootageDeviceClass::OtheriOSDevice); // iPhone SE 3 ModelNameToDeviceClass.Add("iPhone14,7", EFootageDeviceClass::iPhone14OrLater); // iPhone 14 ModelNameToDeviceClass.Add("iPhone14,8", EFootageDeviceClass::iPhone14OrLater); // iPhone 14 Plus ModelNameToDeviceClass.Add("iPhone15,2", EFootageDeviceClass::iPhone14OrLater); // iPhone 14 Pro ModelNameToDeviceClass.Add("iPhone15,3", EFootageDeviceClass::iPhone14OrLater); // iPhone 14 Pro Max ModelNameToDeviceClass.Add("iPhone15,4", EFootageDeviceClass::iPhone14OrLater); // iPhone 15 ModelNameToDeviceClass.Add("iPhone15,5", EFootageDeviceClass::iPhone14OrLater); // iPhone 15 Plus ModelNameToDeviceClass.Add("iPhone16,1", EFootageDeviceClass::iPhone14OrLater); // iPhone 15 Pro ModelNameToDeviceClass.Add("iPhone16,2", EFootageDeviceClass::iPhone14OrLater); // iPhone 15 Pro Max ModelNameToDeviceClass.Add("iPhone99,1", EFootageDeviceClass::iPhone14OrLater); // Future iPhone ModelNameToDeviceClass.Add("iPhone999,9", EFootageDeviceClass::iPhone14OrLater); // Distant Future iPhone ModelNameToDeviceClass.Add("iPhone", EFootageDeviceClass::OtheriOSDevice); // Invalid iPhone Model Number ModelNameToDeviceClass.Add("iPhone1,2,3", EFootageDeviceClass::OtheriOSDevice); // Invalid iPhone Model Number ModelNameToDeviceClass.Add("iPad8,1", EFootageDeviceClass::OtheriOSDevice); // iPad Pro 11-inch 1 ModelNameToDeviceClass.Add("iPad11,3", EFootageDeviceClass::OtheriOSDevice); // iPad Air 3 ModelNameToDeviceClass.Add("iPad13,11", EFootageDeviceClass::OtheriOSDevice); // iPad Pro 12.9-inch 5 ModelNameToDeviceClass.Add("iPad", EFootageDeviceClass::OtheriOSDevice); // Invalid iPad Model Number ModelNameToDeviceClass.Add("StereoHMC", EFootageDeviceClass::StereoHMC); // Stereo HMC ModelNameToDeviceClass.Add("iTablet", EFootageDeviceClass::Unspecified); // Invalid Model Number ModelNameToDeviceClass.Add("NotAnIPhone", EFootageDeviceClass::Unspecified); // Invalid Model Number for (const TPair<FString, EFootageDeviceClass>& Mapping : ModelNameToDeviceClass) { const FString ModelName = Mapping.Key; const EFootageDeviceClass Expected = Mapping.Value; const FString ExpectedName = UEnum::GetDisplayValueAsText(Expected).ToString(); It(FString::Printf(TEXT("should set DeviceClass to '%s' when DeviceModel is '%s'"), *ExpectedName, *ModelName), [this, ModelName, Expected] { Metadata.SetDeviceClass(ModelName); const EFootageDeviceClass Actual = Metadata.DeviceClass; TestEqual("DeviceClass", Actual, Expected); }); } })
```

<a id="sym-854521"></a>

## END_DEFINE_SPEC::__anon73e571460102

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/Tests/FootageCaptureMetadata.spec.cpp, строка 20 · function

```
END_DEFINE_SPEC::__anon73e571460102()
```

Лямбда AST · строки 20–81

```
19 Захват лямбды — [this]
22 Вызывает ModelNameToDeviceClass.Reset()
23 Вызывает ModelNameToDeviceClass.Add("iPhone10,1", EFootageDeviceClass::iPhone11OrEarlier)
24 Вызывает ModelNameToDeviceClass.Add("iPhone10,2", EFootageDeviceClass::iPhone11OrEarlier)
25 Вызывает ModelNameToDeviceClass.Add("iPhone10,3", EFootageDeviceClass::iPhone11OrEarlier)
26 Вызывает ModelNameToDeviceClass.Add("iPhone10,4", EFootageDeviceClass::iPhone11OrEarlier)
27 Вызывает ModelNameToDeviceClass.Add("iPhone10,5", EFootageDeviceClass::iPhone11OrEarlier)
28 Вызывает ModelNameToDeviceClass.Add("iPhone10,6", EFootageDeviceClass::iPhone11OrEarlier)
29 Вызывает ModelNameToDeviceClass.Add("iPhone11,2", EFootageDeviceClass::iPhone11OrEarlier)
30 Вызывает ModelNameToDeviceClass.Add("iPhone11,4", EFootageDeviceClass::iPhone11OrEarlier)
31 Вызывает ModelNameToDeviceClass.Add("iPhone11,6", EFootageDeviceClass::iPhone11OrEarlier)
32 Вызывает ModelNameToDeviceClass.Add("iPhone11,8", EFootageDeviceClass::iPhone11OrEarlier)
33 Вызывает ModelNameToDeviceClass.Add("iPhone12,1", EFootageDeviceClass::iPhone11OrEarlier)
34 Вызывает ModelNameToDeviceClass.Add("iPhone12,3", EFootageDeviceClass::iPhone11OrEarlier)
35 Вызывает ModelNameToDeviceClass.Add("iPhone12,5", EFootageDeviceClass::iPhone11OrEarlier)
36 Вызывает ModelNameToDeviceClass.Add("iPhone12,8", EFootageDeviceClass::OtheriOSDevice)
37 Вызывает ModelNameToDeviceClass.Add("iPhone13,1", EFootageDeviceClass::iPhone12)
38 Вызывает ModelNameToDeviceClass.Add("iPhone13,2", EFootageDeviceClass::iPhone12)
39 Вызывает ModelNameToDeviceClass.Add("iPhone13,3", EFootageDeviceClass::iPhone12)
40 Вызывает ModelNameToDeviceClass.Add("iPhone13,4", EFootageDeviceClass::iPhone12)
41 Вызывает ModelNameToDeviceClass.Add("iPhone14,2", EFootageDeviceClass::iPhone13)
42 Вызывает ModelNameToDeviceClass.Add("iPhone14,3", EFootageDeviceClass::iPhone13)
43 Вызывает ModelNameToDeviceClass.Add("iPhone14,4", EFootageDeviceClass::iPhone13)
44 Вызывает ModelNameToDeviceClass.Add("iPhone14,5", EFootageDeviceClass::iPhone13)
45 Вызывает ModelNameToDeviceClass.Add("iPhone14,6", EFootageDeviceClass::OtheriOSDevice)
46 Вызывает ModelNameToDeviceClass.Add("iPhone14,7", EFootageDeviceClass::iPhone14OrLater)
47 Вызывает ModelNameToDeviceClass.Add("iPhone14,8", EFootageDeviceClass::iPhone14OrLater)
48 Вызывает ModelNameToDeviceClass.Add("iPhone15,2", EFootageDeviceClass::iPhone14OrLater)
49 Вызывает ModelNameToDeviceClass.Add("iPhone15,3", EFootageDeviceClass::iPhone14OrLater)
50 Вызывает ModelNameToDeviceClass.Add("iPhone15,4", EFootageDeviceClass::iPhone14OrLater)
51 Вызывает ModelNameToDeviceClass.Add("iPhone15,5", EFootageDeviceClass::iPhone14OrLater)
52 Вызывает ModelNameToDeviceClass.Add("iPhone16,1", EFootageDeviceClass::iPhone14OrLater)
53 Вызывает ModelNameToDeviceClass.Add("iPhone16,2", EFootageDeviceClass::iPhone14OrLater)
54 Вызывает ModelNameToDeviceClass.Add("iPhone99,1", EFootageDeviceClass::iPhone14OrLater)
55 Вызывает ModelNameToDeviceClass.Add("iPhone999,9", EFootageDeviceClass::iPhone14OrLater)
56 Вызывает ModelNameToDeviceClass.Add("iPhone", EFootageDeviceClass::OtheriOSDevice)
57 Вызывает ModelNameToDeviceClass.Add("iPhone1,2,3", EFootageDeviceClass::OtheriOSDevice)
59 Вызывает ModelNameToDeviceClass.Add("iPad8,1", EFootageDeviceClass::OtheriOSDevice)
60 Вызывает ModelNameToDeviceClass.Add("iPad11,3", EFootageDeviceClass::OtheriOSDevice)
61 Вызывает ModelNameToDeviceClass.Add("iPad13,11", EFootageDeviceClass::OtheriOSDevice)
62 Вызывает ModelNameToDeviceClass.Add("iPad", EFootageDeviceClass::OtheriOSDevice)
64 Вызывает ModelNameToDeviceClass.Add("StereoHMC", EFootageDeviceClass::StereoHMC)
66 Вызывает ModelNameToDeviceClass.Add("iTablet", EFootageDeviceClass::Unspecified)
67 Вызывает ModelNameToDeviceClass.Add("NotAnIPhone", EFootageDeviceClass::Unspecified)
69 Перебор — for (const TPair<FString, EFootageDeviceClass>& Mapping : ModelNameToDeviceClass)
71   Объявляет — const FString ModelName = Mapping.Key;
72   Объявляет — const EFootageDeviceClass Expected = Mapping.Value;
73   Объявляет — const FString ExpectedName = UEnum::GetDisplayValueAsText(Expected).ToString();
74   Вызывает It(FString::Printf(TEXT("should set DeviceClass to '%s' when DeviceModel is '%s'"), *ExpectedName, *ModelName), [this, ModelName, Expected] { Metadata.SetDeviceClass(ModelName); const EFootageDeviceClass Actual = Metadata.DeviceClass; TestEqual("DeviceClass", Actual, Expected); })
```

<a id="sym-854522"></a>

## END_DEFINE_SPEC::__anon73e571460102::__anon73e571460202

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/Tests/FootageCaptureMetadata.spec.cpp, строка 75 · function

```
END_DEFINE_SPEC::__anon73e571460102::__anon73e571460202
```

Лямбда AST · строки 75–79

```
74 Захват лямбды — [this, ModelName, Expected]
76 Вызывает Metadata.SetDeviceClass(ModelName)
77 Объявляет — const EFootageDeviceClass Actual = Metadata.DeviceClass;
78 Вызывает TestEqual("DeviceClass", Actual, Expected)
```

<a id="sym-854523"></a>

## UE::MetaHuman::Private::FrameRangeForEachFrameNumber

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/Tests/TestPackIntoFrameRanges.cpp, строка 12 · function

```
TArray<FFrameRange> UE::MetaHuman::Private::FrameRangeForEachFrameNumber(const TArray<FFrameNumber> InFrameNumbers)
```

AST · строки 12–26

```
14 Объявляет — TArray<FFrameRange> FrameRanges;
15 Вызывает FrameRanges.Reserve(InFrameNumbers.Num())
17 Перебор — for (const FFrameNumber FrameNumber : InFrameNumbers)
19   Объявляет — FFrameRange FrameRange;
20   Записывает в FrameRange.StartFrame значение FrameNumber.Value
21   Записывает в FrameRange.EndFrame значение FrameNumber.Value
22   Вызывает FrameRanges.Add(MoveTemp(FrameRange))
25 Возвращает FrameRanges
```

<a id="sym-854524"></a>

## UE::MetaHuman::Private::FPackIntoFrameRangesTest_Empty::RunTest

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/Tests/TestPackIntoFrameRanges.cpp, строка 33 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPackIntoFrameRangesTest_Empty,"MetaHuman.Capture.CaptureDataCore.PackIntoFrameRanges.Empty",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FPackIntoFrameRangesTest_Empty::RunTest(const FString & InParameters)
```

AST · строки 33–40

```
35 Объявляет — TArray<FFrameNumber> FrameNumbers;
36 Объявляет — TArray<FFrameRange> FrameRanges = PackIntoFrameRanges(FrameNumbers);
37 Вызывает UTEST_TRUE("Frame ranges is empty", FrameRanges.IsEmpty())
39 Возвращает true
```

<a id="sym-854525"></a>

## UE::MetaHuman::Private::FPackIntoFrameRangesTest_SingleBlock::RunTest

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/Tests/TestPackIntoFrameRanges.cpp, строка 47 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPackIntoFrameRangesTest_SingleBlock,"MetaHuman.Capture.CaptureDataCore.PackIntoFrameRanges.SingleBlock",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FPackIntoFrameRangesTest_SingleBlock::RunTest(const FString & InParameters)
```

AST · строки 47–61

```
49 Объявляет — TArray<FFrameNumber> FrameNumbers = { 1, 2, 3 };
50 Объявляет — TArray<FFrameRange> FrameRanges = PackIntoFrameRanges(FrameNumbers);
52 Объявляет — TArray<FFrameRange> ExpectedFrameRanges;
53 Объявляет — FFrameRange FrameRange;
54 Записывает в FrameRange.StartFrame значение 1
55 Записывает в FrameRange.EndFrame значение 3
56 Вызывает ExpectedFrameRanges.Emplace(MoveTemp(FrameRange))
58 Вызывает UTEST_EQUAL("Frame ranges", FrameRanges, ExpectedFrameRanges)
60 Возвращает true
```

<a id="sym-854526"></a>

## UE::MetaHuman::Private::FPackIntoFrameRangesTest_TwoBlocks::RunTest

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/Tests/TestPackIntoFrameRanges.cpp, строка 68 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPackIntoFrameRangesTest_TwoBlocks,"MetaHuman.Capture.CaptureDataCore.PackIntoFrameRanges.TwoBlocks",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FPackIntoFrameRangesTest_TwoBlocks::RunTest(const FString & InParameters)
```

AST · строки 68–87

```
70 Объявляет — TArray<FFrameNumber> FrameNumbers = { 1, 2, 3, 5, 6, 7 };
71 Объявляет — TArray<FFrameRange> FrameRanges = PackIntoFrameRanges(FrameNumbers);
73 Объявляет — TArray<FFrameRange> ExpectedFrameRanges;
74 Объявляет — FFrameRange FirstBlock;
75 Записывает в FirstBlock.StartFrame значение 1
76 Записывает в FirstBlock.EndFrame значение 3
77 Вызывает ExpectedFrameRanges.Emplace(MoveTemp(FirstBlock))
79 Объявляет — FFrameRange SecondBlock;
80 Записывает в SecondBlock.StartFrame значение 5
81 Записывает в SecondBlock.EndFrame значение 7
82 Вызывает ExpectedFrameRanges.Emplace(MoveTemp(SecondBlock))
84 Вызывает UTEST_EQUAL("Frame ranges", FrameRanges, ExpectedFrameRanges)
86 Возвращает true
```

<a id="sym-854527"></a>

## UE::MetaHuman::Private::FPackIntoFrameRangesTest_TwoBlocksUnsorted::RunTest

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/Tests/TestPackIntoFrameRanges.cpp, строка 94 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPackIntoFrameRangesTest_TwoBlocksUnsorted,"MetaHuman.Capture.CaptureDataCore.PackIntoFrameRanges.TwoBlocksUnsorted",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FPackIntoFrameRangesTest_TwoBlocksUnsorted::RunTest(const FString & InParameters)
```

AST · строки 94–113

```
96 Объявляет — TArray<FFrameNumber> FrameNumbers = { 7, 5, 3, 6, 2, 1 };
97 Объявляет — TArray<FFrameRange> FrameRanges = PackIntoFrameRanges(FrameNumbers);
99 Объявляет — TArray<FFrameRange> ExpectedFrameRanges;
100 Объявляет — FFrameRange FirstBlock;
101 Записывает в FirstBlock.StartFrame значение 1
102 Записывает в FirstBlock.EndFrame значение 3
103 Вызывает ExpectedFrameRanges.Emplace(MoveTemp(FirstBlock))
105 Объявляет — FFrameRange SecondBlock;
106 Записывает в SecondBlock.StartFrame значение 5
107 Записывает в SecondBlock.EndFrame значение 7
108 Вызывает ExpectedFrameRanges.Emplace(MoveTemp(SecondBlock))
110 Вызывает UTEST_EQUAL("Frame ranges", FrameRanges, ExpectedFrameRanges)
112 Возвращает true
```

<a id="sym-854528"></a>

## UE::MetaHuman::Private::FPackIntoFrameRangesTest_NoBlocks::RunTest

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/Tests/TestPackIntoFrameRanges.cpp, строка 120 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPackIntoFrameRangesTest_NoBlocks,"MetaHuman.Capture.CaptureDataCore.PackIntoFrameRanges.NoBlocks",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FPackIntoFrameRangesTest_NoBlocks::RunTest(const FString & InParameters)
```

AST · строки 120–129

```
122 Объявляет — TArray<FFrameNumber> FrameNumbers = { 1, 3, 5, 7, 9, 11 };
123 Объявляет — TArray<FFrameRange> FrameRanges = PackIntoFrameRanges(FrameNumbers);
125 Объявляет — TArray<FFrameRange> ExpectedFrameRanges = FrameRangeForEachFrameNumber(FrameNumbers);
126 Вызывает UTEST_EQUAL("Frame ranges", FrameRanges, ExpectedFrameRanges)
128 Возвращает true
```

<a id="sym-854529"></a>

## UE::MetaHuman::Private::FPackIntoFrameRangesTest_NegativeSingleBlock::RunTest

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/Tests/TestPackIntoFrameRanges.cpp, строка 136 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPackIntoFrameRangesTest_NegativeSingleBlock,"MetaHuman.Capture.CaptureDataCore.PackIntoFrameRanges.NegativeSingleBlock",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FPackIntoFrameRangesTest_NegativeSingleBlock::RunTest(const FString & InParameters)
```

AST · строки 136–150

```
138 Объявляет — TArray<FFrameNumber> FrameNumbers = { -3, -2, -1 };
139 Объявляет — TArray<FFrameRange> FrameRanges = PackIntoFrameRanges(FrameNumbers);
141 Объявляет — TArray<FFrameRange> ExpectedFrameRanges;
142 Объявляет — FFrameRange FrameRange;
143 Записывает в FrameRange.StartFrame значение -3
144 Записывает в FrameRange.EndFrame значение -1
145 Вызывает ExpectedFrameRanges.Emplace(MoveTemp(FrameRange))
147 Вызывает UTEST_EQUAL("Frame ranges", FrameRanges, ExpectedFrameRanges)
149 Возвращает true
```

<a id="sym-854530"></a>

## UE::MetaHuman::Private::FPackIntoFrameRangesTest_NegativeSingleBlockUnsorted::RunTest

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/Tests/TestPackIntoFrameRanges.cpp, строка 157 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPackIntoFrameRangesTest_NegativeSingleBlockUnsorted,"MetaHuman.Capture.CaptureDataCore.PackIntoFrameRanges.NegativeSingleBlockUnsorted",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FPackIntoFrameRangesTest_NegativeSingleBlockUnsorted::RunTest(const FString & InParameters)
```

AST · строки 157–171

```
159 Объявляет — TArray<FFrameNumber> FrameNumbers = { -1, -2, -3 };
160 Объявляет — TArray<FFrameRange> FrameRanges = PackIntoFrameRanges(FrameNumbers);
162 Объявляет — TArray<FFrameRange> ExpectedFrameRanges;
163 Объявляет — FFrameRange FrameRange;
164 Записывает в FrameRange.StartFrame значение -3
165 Записывает в FrameRange.EndFrame значение -1
166 Вызывает ExpectedFrameRanges.Emplace(MoveTemp(FrameRange))
168 Вызывает UTEST_EQUAL("Frame ranges", FrameRanges, ExpectedFrameRanges)
170 Возвращает true
```

<a id="sym-854531"></a>

## UE::MetaHuman::Private::FPackIntoFrameRangesTest_NegativeTwoBlocksUnsorted::RunTest

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/Tests/TestPackIntoFrameRanges.cpp, строка 178 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPackIntoFrameRangesTest_NegativeTwoBlocksUnsorted,"MetaHuman.Capture.CaptureDataCore.PackIntoFrameRanges.NegativeTwoBlocksUnsorted",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FPackIntoFrameRangesTest_NegativeTwoBlocksUnsorted::RunTest(const FString & InParameters)
```

AST · строки 178–197

```
180 Объявляет — TArray<FFrameNumber> FrameNumbers = { -1, -2, -3, -6, -7, -8 };
181 Объявляет — TArray<FFrameRange> FrameRanges = PackIntoFrameRanges(FrameNumbers);
183 Объявляет — TArray<FFrameRange> ExpectedFrameRanges;
184 Объявляет — FFrameRange FirstBlock;
185 Записывает в FirstBlock.StartFrame значение -8
186 Записывает в FirstBlock.EndFrame значение -6
187 Вызывает ExpectedFrameRanges.Emplace(MoveTemp(FirstBlock))
189 Объявляет — FFrameRange SecondBlock;
190 Записывает в SecondBlock.StartFrame значение -3
191 Записывает в SecondBlock.EndFrame значение -1
192 Вызывает ExpectedFrameRanges.Emplace(MoveTemp(SecondBlock))
194 Вызывает UTEST_EQUAL("Frame ranges", FrameRanges, ExpectedFrameRanges)
196 Возвращает true
```

<a id="sym-854532"></a>

## UE::MetaHuman::Private::FPackIntoFrameRangesTest_MixturePostiveNegativeWithDuplicatesUnsorted::RunTest

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Private/Tests/TestPackIntoFrameRanges.cpp, строка 204 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPackIntoFrameRangesTest_MixturePostiveNegativeWithDuplicatesUnsorted,"MetaHuman.Capture.CaptureDataCore.PackIntoFrameRanges.MixturePostiveNegativeWithDuplicatesUnsorted",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FPackIntoFrameRangesTest_MixturePostiveNegativeWithDuplicatesUnsorted::RunTest(const FString & InParameters)
```

AST · строки 204–223

```
206 Объявляет — TArray<FFrameNumber> FrameNumbers = { 8, -2, 7, -1, 6, -3, 9, -3, 7 };
207 Объявляет — TArray<FFrameRange> FrameRanges = PackIntoFrameRanges(FrameNumbers);
209 Объявляет — TArray<FFrameRange> ExpectedFrameRanges;
210 Объявляет — FFrameRange FirstBlock;
211 Записывает в FirstBlock.StartFrame значение -3
212 Записывает в FirstBlock.EndFrame значение -1
213 Вызывает ExpectedFrameRanges.Emplace(MoveTemp(FirstBlock))
215 Объявляет — FFrameRange SecondBlock;
216 Записывает в SecondBlock.StartFrame значение 6
217 Записывает в SecondBlock.EndFrame значение 9
218 Вызывает ExpectedFrameRanges.Emplace(MoveTemp(SecondBlock))
220 Вызывает UTEST_EQUAL("Frame ranges", FrameRanges, ExpectedFrameRanges)
222 Возвращает true
```

<a id="sym-854533"></a>

## UCameraCalibration::PostInitProperties

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CameraCalibration.h, строка 92 · prototype

```
UE_API void UCameraCalibration::PostInitProperties()
```

[Разбор связанной реализации](symbols-0855.md#sym-854444)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-854534"></a>

## UCameraCalibration::PostLoad

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CameraCalibration.h, строка 93 · prototype

```
UE_API void UCameraCalibration::PostLoad()
```

[Разбор связанной реализации](symbols-0855.md#sym-854445)

<a id="sym-854535"></a>

## UCameraCalibration::GetAssetRegistryTags

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CameraCalibration.h, строка 94 · prototype

```
UE_API void UCameraCalibration::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-0855.md#sym-854446)

<a id="sym-854536"></a>

## UCameraCalibration::ConvertToTrackerNodeCameraModels

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CameraCalibration.h, строка 109 · prototype

```
UE_API bool UCameraCalibration::ConvertToTrackerNodeCameraModels(TArray<FCameraCalibration> & OutCalibrations,TArray<TPair<FString,FString>> & OutStereoReconstructionPairs) const
```

[Разбор связанной реализации](symbols-0855.md#sym-854447)

<a id="sym-854537"></a>

## UCameraCalibration::ConvertFromTrackerNodeCameraModels

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CameraCalibration.h, строка 112 · prototype

```
UE_API bool UCameraCalibration::ConvertFromTrackerNodeCameraModels(const TArray<FCameraCalibration> & InCalibrations,bool bInUsingUnrealCoordinateSystem=false)
```

[Разбор связанной реализации](symbols-0855.md#sym-854448)

<a id="sym-854538"></a>

## UCameraCalibration::ConvertFromTrackerNodeCameraModels

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CameraCalibration.h, строка 113 · prototype

```
UE_API bool UCameraCalibration::ConvertFromTrackerNodeCameraModels(const TArray<FCameraCalibration> & InCalibrations,const TMap<FString,FString> & InLensAssetNamesMap,bool bInUsingUnrealCoordinateSystem=false)
```

[Разбор связанной реализации](symbols-0855.md#sym-854449)

<a id="sym-854539"></a>

## UCameraCalibration::GetCalibrationIndexByName

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CameraCalibration.h, строка 115 · prototype

```
UE_API int32 UCameraCalibration::GetCalibrationIndexByName(const FString & InName) const
```

[Разбор связанной реализации](symbols-0855.md#sym-854450)

<a id="sym-854540"></a>

## UCameraCalibration::CreateLensFileForCalibration

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CameraCalibration.h, строка 119 · prototype

```
UE_API void UCameraCalibration::CreateLensFileForCalibration(const FCameraCalibration & InCalibration,const FString & InAssetName,bool bInUsingUnrealCoordinateSystem)
```

[Разбор связанной реализации](symbols-0855.md#sym-854451)

<a id="sym-854541"></a>

## UCameraCalibration::AddStereoPair

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CameraCalibration.h, строка 120 · prototype

```
UE_API void UCameraCalibration::AddStereoPair()
```

[Разбор связанной реализации](symbols-0855.md#sym-854452)

<a id="sym-854542"></a>

## UCameraCalibration::BuildAvailableCalibrationsString

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CameraCalibration.h, строка 121 · prototype

```
UE_API FString UCameraCalibration::BuildAvailableCalibrationsString() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854453)

<a id="sym-854543"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 34 · prototype

```
ENUM_CLASS_FLAGS(ECaptureDataInitializedCheck)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-854544"></a>

## UCaptureData::IsInitialized

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 53 · prototype

```
bool UCaptureData::IsInitialized(ECaptureDataInitializedCheck InInitializedCheck) const
```

Явное объявление · строки 53–53

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-854545"></a>

## UCaptureData::OnCaptureDataInternalsChanged

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 55 · function

```
FOnCaptureDataInternalsChanged & UCaptureData::OnCaptureDataInternalsChanged()
```

Границы Ctags · строки 55–58

```
57 Возвращает OnCaptureDataInternalsChangedDelegate
```

<a id="sym-854546"></a>

## UCaptureData::PostEditChangeProperty

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 63 · prototype

```
void UCaptureData::PostEditChangeProperty(struct FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0855.md#sym-854454)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-854547"></a>

## UCaptureData::PostTransacted

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 64 · prototype

```
void UCaptureData::PostTransacted(const FTransactionObjectEvent & InTransactionEvent)
```

[Разбор связанной реализации](symbols-0855.md#sym-854455)

<a id="sym-854548"></a>

## UCaptureData::NotifyInternalsChanged

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 71 · prototype

```
void UCaptureData::NotifyInternalsChanged()
```

[Разбор связанной реализации](symbols-0855.md#sym-854456)

Комментарий исходника

```
Notify that something internal to the capture data changed
```

<a id="sym-854549"></a>

## UMeshCaptureData::IsInitialized

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 96 · prototype

```
UE_API bool UMeshCaptureData::IsInitialized(ECaptureDataInitializedCheck InInitializedCheck) const
```

[Разбор связанной реализации](symbols-0855.md#sym-854457)

Комментарий исходника

```
UCaptureData interface
```

<a id="sym-854550"></a>

## UMeshCaptureData::GetDataForConforming

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 100 · prototype

```
UE_API void UMeshCaptureData::GetDataForConforming(const FTransform & InTransform,TArray<float> & OutVertices,TArray<int32> & OutTriangles) const
```

[Разбор связанной реализации](symbols-0855.md#sym-854458)

Комментарий исходника

```
Gets the data in the format expected by the face fitting API
```

<a id="sym-854551"></a>

## FFootageCaptureMetadata::SetDeviceClass

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 146 · prototype

```
UE_API void FFootageCaptureMetadata::SetDeviceClass(const FString & InDeviceModel)
```

[Разбор связанной реализации](symbols-0855.md#sym-854462)

Комментарий исходника

```
Sets the DeviceClass property parsing the model string accordingly
```

<a id="sym-854552"></a>

## FFootageCaptureMetadata::FIosDeviceVersion::FIosDeviceVersion

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 154 · function

```
FFootageCaptureMetadata::FIosDeviceVersion::FIosDeviceVersion(uint16 Major,uint16 Minor)
```

AST · строки 154–156

```
155 Инициализирует — : Major(Major), Minor(Minor)
156 Пустое тело функции.
```

<a id="sym-854553"></a>

## FFootageCaptureMetadata::ParseIosDeviceVersion

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 158 · prototype

```
UE_API TOptional<FIosDeviceVersion> FFootageCaptureMetadata::ParseIosDeviceVersion(const FString & Prefix,const FString & ModelName)
```

Реализация для этой записи пока не установлена.

<a id="sym-854554"></a>

## FFootageCaptureMetadata::IPhoneDeviceClass

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 159 · prototype

```
UE_API EFootageDeviceClass FFootageCaptureMetadata::IPhoneDeviceClass(TOptional<FIosDeviceVersion> IosDeviceVersion)
```

[Разбор связанной реализации](symbols-0855.md#sym-854461)

<a id="sym-854555"></a>

## UFootageCaptureData::IsInitialized

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 223 · prototype

```
UE_API bool UFootageCaptureData::IsInitialized(ECaptureDataInitializedCheck InInitializedCheck) const
```

[Разбор связанной реализации](symbols-0855.md#sym-854463)

Комментарий исходника

```
~Begin UCaptureData interface
```

<a id="sym-854556"></a>

## UFootageCaptureData::PostLoad

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 227 · prototype

```
UE_API void UFootageCaptureData::PostLoad()
```

[Разбор связанной реализации](symbols-0855.md#sym-854485)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-854557"></a>

## UFootageCaptureData::GetFootageColorResolution

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 274 · prototype

```
UE_API FIntPoint UFootageCaptureData::GetFootageColorResolution() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854474)

Комментарий исходника

```
Gets the resolution of the color channel
```

<a id="sym-854558"></a>

## UFootageCaptureData::GetFrameRanges

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 276 · prototype

```
UE_API void UFootageCaptureData::GetFrameRanges(const FFrameRate & InTargetRate,ETimecodeAlignment InTimecodeAlignment,bool bInIncludeAudio,TMap<TWeakObjectPtr<UObject>,TRange<FFrameNumber>> & OutMediaFrameRanges,TRange<FFrameNumber> & OutProcessingFrameRange,TRange<FFrameNumber> & OutMaximumFrameRange) const
```

[Разбор связанной реализации](symbols-0855.md#sym-854476)

<a id="sym-854559"></a>

## UFootageCaptureData::GetAudioFrameRange

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 278 · prototype

```
UE_API TRange<FFrameNumber> UFootageCaptureData::GetAudioFrameRange(const FFrameRate & InTargetRate,ETimecodeAlignment InTimecodeAlignment,USoundWave * InMedia,const FTimecode & InMediaTimecode,const FFrameRate & InMediaTimecodeRate)
```

[Разбор связанной реализации](symbols-0855.md#sym-854477)

<a id="sym-854560"></a>

## UFootageCaptureData::GetEffectiveImageTimecode

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 283 · prototype

```
UE_API FTimecode UFootageCaptureData::GetEffectiveImageTimecode(int32 InView) const
```

[Разбор связанной реализации](symbols-0855.md#sym-854478)

Комментарий исходника

```
Functions for getting the effective timecode info on a track - note some tracks may not have a timecode set
  in which case their effective timecode is defined by others tracks that do have a timecode set.
```

<a id="sym-854561"></a>

## UFootageCaptureData::GetEffectiveImageTimecodeRate

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 284 · prototype

```
UE_API FFrameRate UFootageCaptureData::GetEffectiveImageTimecodeRate(int32 InView) const
```

[Разбор связанной реализации](symbols-0855.md#sym-854479)

<a id="sym-854562"></a>

## UFootageCaptureData::GetEffectiveDepthTimecode

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 286 · prototype

```
UE_API FTimecode UFootageCaptureData::GetEffectiveDepthTimecode(int32 InView) const
```

[Разбор связанной реализации](symbols-0855.md#sym-854480)

<a id="sym-854563"></a>

## UFootageCaptureData::GetEffectiveDepthTimecodeRate

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 287 · prototype

```
UE_API FFrameRate UFootageCaptureData::GetEffectiveDepthTimecodeRate(int32 InView) const
```

[Разбор связанной реализации](symbols-0855.md#sym-854481)

<a id="sym-854564"></a>

## UFootageCaptureData::GetEffectiveAudioTimecode

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 289 · prototype

```
UE_API FTimecode UFootageCaptureData::GetEffectiveAudioTimecode() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854482)

<a id="sym-854565"></a>

## UFootageCaptureData::GetEffectiveAudioTimecodeRate

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 290 · prototype

```
UE_API FFrameRate UFootageCaptureData::GetEffectiveAudioTimecodeRate() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854483)

<a id="sym-854566"></a>

## UFootageCaptureData::VerifyData

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 292 · prototype

```
UE_API FVerifyResult UFootageCaptureData::VerifyData(ECaptureDataInitializedCheck InInitializedCheck) const
```

[Разбор связанной реализации](symbols-0855.md#sym-854464)

<a id="sym-854567"></a>

## UFootageCaptureData::FPathAssociation::FPathAssociation

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 296 · prototype

```
UFootageCaptureData::FPathAssociation::FPathAssociation(const FString & InPathOnDisk,const FString & InAssetPath)
```

[Разбор связанной реализации](symbols-0855.md#sym-854459)

<a id="sym-854568"></a>

## UFootageCaptureData::CheckImageSequencePaths

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 303 · prototype

```
UE_API TArray<FPathAssociation> UFootageCaptureData::CheckImageSequencePaths() const
```

Комментарий исходника

```
Check the existence of the parent directory for all image sequences and return a list of those which fail the test.
```

<a id="sym-854569"></a>

## UFootageCaptureData::PopulateCameraNames

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 306 · prototype

```
UE_API void UFootageCaptureData::PopulateCameraNames(UFootageCaptureData * InFootageCaptureData,FString & InOutCamera,TArray<TSharedPtr<FString>> & OutCameraNames)
```

[Разбор связанной реализации](symbols-0855.md#sym-854486)

Комментарий исходника

```
List of all RGB cameras (views) in the footage capture data. Ensures InOutCamera is a valid camera name.
```

<a id="sym-854570"></a>

## UFootageCaptureData::GetViewIndexByCameraName

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 308 · prototype

```
UE_API int32 UFootageCaptureData::GetViewIndexByCameraName(const FString & InName) const
```

[Разбор связанной реализации](symbols-0855.md#sym-854489)

<a id="sym-854571"></a>

## UFootageCaptureData::ViewsContainsValidData

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 312 · prototype

```
UE_API FVerifyResult UFootageCaptureData::ViewsContainsValidData(ECaptureDataInitializedCheck InInitializedCheck) const
```

[Разбор связанной реализации](symbols-0855.md#sym-854466)

Комментарий исходника

```
Checks if camera calibration and views are valid.
```

<a id="sym-854572"></a>

## UFootageCaptureData::MetadataContainsValidData

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 313 · prototype

```
UE_API FVerifyResult UFootageCaptureData::MetadataContainsValidData() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854468)

<a id="sym-854573"></a>

## UFootageCaptureData::CalibrationContainsValidData

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 314 · prototype

```
UE_API FVerifyResult UFootageCaptureData::CalibrationContainsValidData() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854469)

<a id="sym-854574"></a>

## UFootageCaptureData::GetDefaultTimecodeInfo

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 316 · prototype

```
UE_API void UFootageCaptureData::GetDefaultTimecodeInfo(FTimecode & OutTimecode,FFrameRate & OutFrameRate) const
```

[Разбор связанной реализации](symbols-0855.md#sym-854484)

<a id="sym-854575"></a>

## UFootageCaptureData::BuildAvailableCalibrationsString

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureData.h, строка 317 · prototype

```
UE_API FString UFootageCaptureData::BuildAvailableCalibrationsString() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854490)

<a id="sym-854576"></a>

## UE::CaptureManager::ICaptureDataEditorBridge::DeferMarkDirty

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureDataEditorBridge.h, строка 16 · prototype

```
void UE::CaptureManager::ICaptureDataEditorBridge::DeferMarkDirty(TWeakObjectPtr<UObject> InObject)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-854577"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/CaptureDataLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCaptureDataCore,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-854578"></a>

## FFrameRange::operator ==

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/FrameRange.h, строка 19 · prototype

```
UE_API bool FFrameRange::operator ==(const FFrameRange & InOther) const
```

[Разбор связанной реализации](symbols-0855.md#sym-854498)

<a id="sym-854579"></a>

## FFrameRange::ContainsFrame

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/FrameRange.h, строка 30 · prototype

```
UE_API bool FFrameRange::ContainsFrame(int32 InFrame,const TArray<FFrameRange> & InFrameRangeArray)
```

[Разбор связанной реализации](symbols-0855.md#sym-854499)

<a id="sym-854580"></a>

## PackIntoFrameRanges

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/FrameRange.h, строка 46 · prototype

```
TArray<FFrameRange> PackIntoFrameRanges(TArray<FFrameNumber> InFrameNumbers)
```

[Разбор связанной реализации](symbols-0855.md#sym-854500)

Комментарий исходника

```
Packs a list of frame numbers into a sorted array of frame ranges. Essentially collapsing consecutive frame numbers into blocks
```

<a id="sym-854581"></a>

## UE::CaptureData::FImageSequencePathChecker::FImageSequencePathChecker

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/ImageSequencePathChecker.h, строка 17 · prototype

```
UE_API UE::CaptureData::FImageSequencePathChecker::FImageSequencePathChecker(FText InAssetDisplayName)
```

[Разбор связанной реализации](symbols-0855.md#sym-854501)

<a id="sym-854582"></a>

## UE::CaptureData::FImageSequencePathChecker::Check

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/ImageSequencePathChecker.h, строка 19 · prototype

```
UE_API void UE::CaptureData::FImageSequencePathChecker::Check(const UFootageCaptureData & InCaptureData)
```

[Разбор связанной реализации](symbols-0855.md#sym-854502)

<a id="sym-854583"></a>

## UE::CaptureData::FImageSequencePathChecker::DisplayDialog

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/ImageSequencePathChecker.h, строка 20 · prototype

```
UE_API void UE::CaptureData::FImageSequencePathChecker::DisplayDialog() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854503)

<a id="sym-854584"></a>

## UE::CaptureData::FImageSequencePathChecker::HasError

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/ImageSequencePathChecker.h, строка 21 · prototype

```
UE_API bool UE::CaptureData::FImageSequencePathChecker::HasError() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854504)

<a id="sym-854585"></a>

## FImageSequenceUtils::GetImageSequencePathAndFilesFromAsset

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/ImageSequenceUtils.h, строка 14 · prototype

```
UE_API bool FImageSequenceUtils::GetImageSequencePathAndFilesFromAsset(const class UImgMediaSource * InImgSequence,FString & OutFullSequencePath,TArray<FString> & OutImageFiles)
```

[Разбор связанной реализации](symbols-0855.md#sym-854505)

Комментарий исходника

```
Get image sequence path and list of files from image media source asset.
```

<a id="sym-854586"></a>

## FImageSequenceUtils::GetImageSequenceFilesFromPath

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/ImageSequenceUtils.h, строка 17 · prototype

```
UE_API bool FImageSequenceUtils::GetImageSequenceFilesFromPath(const FString & InFullSequencePath,TArray<FString> & OutImageFiles,bool bInSort=true)
```

[Разбор связанной реализации](symbols-0855.md#sym-854506)

Комментарий исходника

```
Get list of image file paths from the image sequence path.
```

<a id="sym-854587"></a>

## FImageSequenceUtils::GetImageSequenceInfoFromAsset

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/ImageSequenceUtils.h, строка 20 · prototype

```
UE_API bool FImageSequenceUtils::GetImageSequenceInfoFromAsset(const class UImgMediaSource * InImgSequence,FIntVector2 & OutDimensions,int32 & OutNumImages)
```

[Разбор связанной реализации](symbols-0855.md#sym-854509)

Комментарий исходника

```
Get image sequence info (e.g. dimensions, number of images) from image media source asset.
```

<a id="sym-854588"></a>

## FImageSequenceUtils::GetImageSequenceInfoFromPath

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/ImageSequenceUtils.h, строка 23 · prototype

```
UE_API bool FImageSequenceUtils::GetImageSequenceInfoFromPath(const FString & InFullSequencePath,FIntVector2 & OutDimensions,int32 & OutNumImages)
```

[Разбор связанной реализации](symbols-0855.md#sym-854510)

Комментарий исходника

```
Get image sequence info (e.g. dimensions, number of images) from image sequence path.
```

<a id="sym-854589"></a>

## FImageSequenceUtils::IsImageSequenceValid

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/ImageSequenceUtils.h, строка 26 · prototype

```
UE_API bool FImageSequenceUtils::IsImageSequenceValid(const class UImgMediaSource * InImgSequence)
```

[Разбор связанной реализации](symbols-0855.md#sym-854511)

Комментарий исходника

```
Returns if the image sequence is valid
```

<a id="sym-854590"></a>

## FOpenCVHelperLocal::UnitVectorFromAxisEnum

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/OpenCVHelperLocal.h, строка 30 · function

```
const FVector & FOpenCVHelperLocal::UnitVectorFromAxisEnum(const EAxis Axis)
```

Границы Ctags · строки 30–33

```
32 Возвращает UnitVectors[std::underlying_type_t<EAxis>(Axis)]
```

<a id="sym-854591"></a>

## FOpenCVHelperLocal::ConvertCoordinateSystem

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/OpenCVHelperLocal.h, строка 36 · prototype

```
UE_API void FOpenCVHelperLocal::ConvertCoordinateSystem(FTransform & Transform,const EAxis DstXInSrcAxis,const EAxis DstYInSrcAxis,const EAxis DstZInSrcAxis)
```

[Разбор связанной реализации](symbols-0855.md#sym-854513)

Комментарий исходника

```
Converts in-place the coordinate system of the given FTransform by specifying the source axes in terms of the destination axes
```

<a id="sym-854592"></a>

## FOpenCVHelperLocal::ConvertUnrealToOpenCV

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/OpenCVHelperLocal.h, строка 39 · prototype

```
UE_API void FOpenCVHelperLocal::ConvertUnrealToOpenCV(FTransform & Transform)
```

[Разбор связанной реализации](symbols-0855.md#sym-854514)

Комментарий исходника

```
Converts in-place an FTransform in Unreal coordinates to OpenCV coordinates
```

<a id="sym-854593"></a>

## FOpenCVHelperLocal::ConvertOpenCVToUnreal

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/OpenCVHelperLocal.h, строка 42 · prototype

```
UE_API void FOpenCVHelperLocal::ConvertOpenCVToUnreal(FTransform & Transform)
```

[Разбор связанной реализации](symbols-0855.md#sym-854515)

Комментарий исходника

```
Converts in-place an FTransform in OpenCV coordinates to Unreal coordinates
```

<a id="sym-854594"></a>

## FOpenCVHelperLocal::ConvertUnrealToOpenCV

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/OpenCVHelperLocal.h, строка 45 · prototype

```
UE_API FVector FOpenCVHelperLocal::ConvertUnrealToOpenCV(const FVector & Transform)
```

[Разбор связанной реализации](symbols-0855.md#sym-854516)

Комментарий исходника

```
Converts an FVector in Unreal coordinates to OpenCV coordinates
```

<a id="sym-854595"></a>

## FOpenCVHelperLocal::ConvertOpenCVToUnreal

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/OpenCVHelperLocal.h, строка 48 · prototype

```
UE_API FVector FOpenCVHelperLocal::ConvertOpenCVToUnreal(const FVector & Transform)
```

[Разбор связанной реализации](symbols-0855.md#sym-854517)

Комментарий исходника

```
Converts an FTransform in OpenCV coordinates to Unreal coordinates
```

<a id="sym-854596"></a>

## FOpenCVHelperLocal::ConvertOpenCVToUnreal

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/Public/OpenCVHelperLocal.h, строка 51 · prototype

```
UE_API void FOpenCVHelperLocal::ConvertOpenCVToUnreal(const FMatrix & InRotationOpenCV,const FVector & InTranslationOpenCV,FRotator & OutRotatorUE,FVector & OutTranslationUE)
```

[Разбор связанной реализации](symbols-0855.md#sym-854518)

Комментарий исходника

```
Converts a FMatrix and FVector in OpenCV coordinates to FRotator and FVector in Unreal coordinates
```

<a id="sym-854597"></a>

## UAssetDefinition_CameraCalibration::GetAssetDisplayName

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/AssetDefinition_CameraCalibration.cpp, строка 8 · function

```
FText UAssetDefinition_CameraCalibration::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "CaptureData", "CameraCalibrationAssetName", "Camera Calibration". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает NSLOCTEXT("CaptureData", "CameraCalibrationAssetName", "Camera Calibration")
```

<a id="sym-854598"></a>

## UAssetDefinition_CameraCalibration::GetAssetColor

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/AssetDefinition_CameraCalibration.cpp, строка 13 · function

```
FLinearColor UAssetDefinition_CameraCalibration::GetAssetColor() const
```

AST · строки 13–16

```
15 Возвращает FColor::Turquoise
```

<a id="sym-854599"></a>

## UAssetDefinition_CameraCalibration::GetAssetClass

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/AssetDefinition_CameraCalibration.cpp, строка 18 · function

```
TSoftClassPtr<UObject> UAssetDefinition_CameraCalibration::GetAssetClass() const
```

Возвращает результат UCameraCalibration::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает UCameraCalibration::StaticClass()
```

<a id="sym-854600"></a>

## UAssetDefinition_CameraCalibration::GetAssetCategories

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/AssetDefinition_CameraCalibration.cpp, строка 23 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CameraCalibration::GetAssetCategories() const
```

AST · строки 23–29

```
25 Объявляет — static FAssetCategoryPath Path(NSLOCTEXT("CaptureData", "CaptureDataAssetCategoryLabel", "MetaHuman"), NSLOCTEXT("CaptureData", "CaptureDataAdvancedAssetCategoryLabel", "Advanced"), ECategoryMenuType::Section);
26 Объявляет — static FAssetCategoryPath Categories[] = { Path };
28 Возвращает Categories
```

<a id="sym-854601"></a>

## UAssetDefinition_CameraCalibration::CanImport

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/AssetDefinition_CameraCalibration.cpp, строка 31 · function

```
bool UAssetDefinition_CameraCalibration::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–34

```
33 Возвращает true
```

<a id="sym-854602"></a>

## UAssetDefinition_MeshCaptureData::GetAssetDisplayName

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/AssetDefinition_CaptureData.cpp, строка 12 · function

```
FText UAssetDefinition_MeshCaptureData::GetAssetDisplayName() const
```

AST · строки 12–15

```
14 Возвращает NSLOCTEXT("CaptureData", "MeshCaptureDataAssetName", "Capture Data (Mesh)")
```

<a id="sym-854603"></a>

## UAssetDefinition_MeshCaptureData::GetAssetColor

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/AssetDefinition_CaptureData.cpp, строка 17 · function

```
FLinearColor UAssetDefinition_MeshCaptureData::GetAssetColor() const
```

AST · строки 17–20

```
19 Возвращает FColor::Red
```

<a id="sym-854604"></a>

## UAssetDefinition_MeshCaptureData::GetAssetClass

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/AssetDefinition_CaptureData.cpp, строка 22 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MeshCaptureData::GetAssetClass() const
```

Возвращает результат UMeshCaptureData::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает UMeshCaptureData::StaticClass()
```

<a id="sym-854605"></a>

## UAssetDefinition_MeshCaptureData::GetAssetCategories

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/AssetDefinition_CaptureData.cpp, строка 27 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MeshCaptureData::GetAssetCategories() const
```

AST · строки 27–33

```
29 Объявляет — static FAssetCategoryPath Path(NSLOCTEXT("CaptureData", "CaptureDataAssetCategoryLabel", "MetaHuman"));
30 Объявляет — static FAssetCategoryPath Categories[] = { Path };
32 Возвращает Categories
```

<a id="sym-854606"></a>

## UAssetDefinition_FootageCaptureData::GetAssetDisplayName

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/AssetDefinition_CaptureData.cpp, строка 38 · function

```
FText UAssetDefinition_FootageCaptureData::GetAssetDisplayName() const
```

AST · строки 38–41

```
40 Возвращает NSLOCTEXT("CaptureData", "FootageCaptureDataAssetName", "Capture Data (Footage)")
```

<a id="sym-854607"></a>

## UAssetDefinition_FootageCaptureData::GetAssetColor

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/AssetDefinition_CaptureData.cpp, строка 43 · function

```
FLinearColor UAssetDefinition_FootageCaptureData::GetAssetColor() const
```

AST · строки 43–46

```
45 Возвращает FColor::Red
```

<a id="sym-854608"></a>

## UAssetDefinition_FootageCaptureData::GetAssetClass

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/AssetDefinition_CaptureData.cpp, строка 48 · function

```
TSoftClassPtr<UObject> UAssetDefinition_FootageCaptureData::GetAssetClass() const
```

Возвращает результат UFootageCaptureData::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает UFootageCaptureData::StaticClass()
```

<a id="sym-854609"></a>

## UAssetDefinition_FootageCaptureData::GetAssetCategories

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/AssetDefinition_CaptureData.cpp, строка 53 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_FootageCaptureData::GetAssetCategories() const
```

AST · строки 53–59

```
55 Объявляет — static FAssetCategoryPath Path(NSLOCTEXT("CaptureData", "CaptureDataAssetCategoryLabel", "MetaHuman"));
56 Объявляет — static FAssetCategoryPath Categories[] = { Path };
58 Возвращает Categories
```

<a id="sym-854610"></a>

## UAssetDefinition_FootageCaptureData::OpenAssets

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/AssetDefinition_CaptureData.cpp, строка 61 · function

```
EAssetCommandResult UAssetDefinition_FootageCaptureData::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

AST · строки 61–79

```
63 Объявляет — UE::CaptureData::FImageSequencePathChecker ImageSequencePathChecker(GetAssetDisplayName());
65 Перебор — for (const UFootageCaptureData* FootageCaptureData : InOpenArgs.LoadObjects<UFootageCaptureData>())
67   Если (FootageCaptureData)
69     Вызывает ImageSequencePathChecker.Check(*FootageCaptureData)
73 Если (ImageSequencePathChecker.HasError())
75   Вызывает ImageSequencePathChecker.DisplayDialog()
78 Возвращает UAssetDefinitionDefault::OpenAssets(InOpenArgs)
```

<a id="sym-854611"></a>

## UCameraCalibrationFactory::UCameraCalibrationFactory

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/CameraCalibrationFactory.cpp, строка 12 · function

```
UCameraCalibrationFactory::UCameraCalibrationFactory()
```

AST · строки 12–17

```
14 Записывает в bCreateNew значение true
15 Записывает в bEditAfterNew значение true
16 Записывает в SupportedClass значение UCameraCalibration::StaticClass()
```

<a id="sym-854612"></a>

## UCameraCalibrationFactory::FactoryCreateNew

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/CameraCalibrationFactory.cpp, строка 20 · function

```
UObject * UCameraCalibrationFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

AST · строки 20–23

```
22 Возвращает NewObject<UCameraCalibration>(InParent, InClass, InName, InFlags)
```

<a id="sym-854613"></a>

## UCameraCalibrationMetadata::SetCameraCalibrationMetadata

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/CameraCalibrationMetadata.cpp, строка 7 · function

```
void UCameraCalibrationMetadata::SetCameraCalibrationMetadata(UObject * InObject,const UCameraCalibrationMetadata * InCameraCalibrationMetadata)
```

AST · строки 7–11

```
10 Вызывает UE::SetMetadataObject<UCameraCalibrationMetadata>(InObject, const_cast<UCameraCalibrationMetadata*>(InCameraCalibrationMetadata))
```

<a id="sym-854614"></a>

## UCameraCalibrationMetadata::GetCameraCalibrationMetadata

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/CameraCalibrationMetadata.cpp, строка 13 · function

```
UCameraCalibrationMetadata * UCameraCalibrationMetadata::GetCameraCalibrationMetadata(const UObject * InObject)
```

AST · строки 13–16

```
15 Возвращает UE::GetMetadataObject<UCameraCalibrationMetadata>(InObject)
```

<a id="sym-854615"></a>

## UCameraCalibrationMetadata::ClearCameraCalibrationMetadata

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/CameraCalibrationMetadata.cpp, строка 18 · function

```
void UCameraCalibrationMetadata::ClearCameraCalibrationMetadata(const UObject * InObject)
```

AST · строки 18–21

```
20 Вызывает UE::ClearMetadataObject<UCameraCalibrationMetadata>(InObject)
```

<a id="sym-854616"></a>

## UCameraCalibrationMetadata::ShowCameraCalibrationMetadataObjects

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/CameraCalibrationMetadata.cpp, строка 23 · function

```
bool UCameraCalibrationMetadata::ShowCameraCalibrationMetadataObjects(const FText & InTitle,const TArray<UObject * > & InObjects)
```

Возвращает результат UE::ShowMetadataObjects с аргументами InTitle, InObjects. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает UE::ShowMetadataObjects(InTitle, InObjects)
```

<a id="sym-854617"></a>

## FCaptureDataEditorModule::StartupModule

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/CaptureDataEditorModule.cpp, строка 14 · function

```
void FCaptureDataEditorModule::StartupModule()
```

AST · строки 14–20

```
16 Записывает в CaptureMetadataName значение UCaptureMetadata::StaticClass()->GetFName()
17 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
18 Вызывает PropertyEditorModule.RegisterCustomClassLayout(CaptureMetadataName, FOnGetDetailCustomizationInstance::CreateStatic(&FCaptureMetadataCustomization::MakeInstance))
```

<a id="sym-854618"></a>

## FCaptureDataEditorModule::ShutdownModule

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/CaptureDataEditorModule.cpp, строка 22 · function

```
void FCaptureDataEditorModule::ShutdownModule()
```

AST · строки 22–28

```
24 Если (FPropertyEditorModule* PropertyEditorModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
26   Вызывает PropertyEditorModule->UnregisterCustomClassLayout(CaptureMetadataName)
```

<a id="sym-854619"></a>

## FCaptureDataEditorModule::DeferMarkDirty

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/CaptureDataEditorModule.cpp, строка 30 · function

```
void FCaptureDataEditorModule::DeferMarkDirty(TWeakObjectPtr<UObject> InObject)
```

AST · строки 30–36

```
32 Объявляет — using namespace UE::CaptureManager;
34 Объявляет — FDeferredObjectDirtier& ObjectDirtier = FDeferredObjectDirtier::Get();
35 Вызывает ObjectDirtier.Enqueue(MoveTemp(InObject))
```

<a id="sym-854620"></a>

## FCaptureDataEditorModule::StartupModule

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/CaptureDataEditorModule.h, строка 13 · prototype

```
void FCaptureDataEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0855.md#sym-854617)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-854621"></a>

## FCaptureDataEditorModule::ShutdownModule

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/CaptureDataEditorModule.h, строка 14 · prototype

```
void FCaptureDataEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0855.md#sym-854618)

<a id="sym-854622"></a>

## FCaptureDataEditorModule::DeferMarkDirty

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/CaptureDataEditorModule.h, строка 18 · prototype

```
void FCaptureDataEditorModule::DeferMarkDirty(TWeakObjectPtr<UObject> InObject)
```

[Разбор связанной реализации](symbols-0855.md#sym-854619)

Комментарий исходника

```
~Begin ICaptureDataEditorBridge interface
```

<a id="sym-854623"></a>

## UMeshCaptureDataFactory::UMeshCaptureDataFactory

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/CaptureDataFactory.cpp, строка 11 · function

```
UMeshCaptureDataFactory::UMeshCaptureDataFactory()
```

AST · строки 11–16

```
13 Записывает в bCreateNew значение true
14 Записывает в bEditAfterNew значение true
15 Записывает в SupportedClass значение UMeshCaptureData::StaticClass()
```

<a id="sym-854624"></a>

## UMeshCaptureDataFactory::FactoryCreateNew

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/CaptureDataFactory.cpp, строка 18 · function

```
UObject * UMeshCaptureDataFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

AST · строки 18–21

```
20 Возвращает NewObject<UMeshCaptureData>(InParent, InClass, InName, InFlags)
```

<a id="sym-854625"></a>

## UFootageCaptureDataFactory::UFootageCaptureDataFactory

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/CaptureDataFactory.cpp, строка 26 · function

```
UFootageCaptureDataFactory::UFootageCaptureDataFactory()
```

AST · строки 26–31

```
28 Записывает в bCreateNew значение true
29 Записывает в bEditAfterNew значение true
30 Записывает в SupportedClass значение UFootageCaptureData::StaticClass()
```

<a id="sym-854626"></a>

## UFootageCaptureDataFactory::FactoryCreateNew

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/CaptureDataFactory.cpp, строка 33 · function

```
UObject * UFootageCaptureDataFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

AST · строки 33–36

```
35 Возвращает NewObject<UFootageCaptureData>(InParent, InClass, InName, InFlags)
```

<a id="sym-854627"></a>

## UCaptureMetadata::SetCaptureMetadata

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/CaptureMetadata.cpp, строка 9 · function

```
void UCaptureMetadata::SetCaptureMetadata(UObject * InObject,const UCaptureMetadata * InCaptureMetadata)
```

AST · строки 9–13

```
12 Вызывает UE::SetMetadataObject<UCaptureMetadata>(InObject, const_cast<UCaptureMetadata*>(InCaptureMetadata))
```

<a id="sym-854628"></a>

## UCaptureMetadata::GetCaptureMetadata

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/CaptureMetadata.cpp, строка 15 · function

```
UCaptureMetadata * UCaptureMetadata::GetCaptureMetadata(const UObject * InObject)
```

AST · строки 15–18

```
17 Возвращает UE::GetMetadataObject<UCaptureMetadata>(InObject)
```

<a id="sym-854629"></a>

## UCaptureMetadata::ClearCaptureMetadata

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/CaptureMetadata.cpp, строка 20 · function

```
void UCaptureMetadata::ClearCaptureMetadata(const UObject * InObject)
```

AST · строки 20–23

```
22 Вызывает UE::ClearMetadataObject<UCaptureMetadata>(InObject)
```

<a id="sym-854630"></a>

## UCaptureMetadata::ShowCaptureMetadataObjects

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/CaptureMetadata.cpp, строка 25 · function

```
bool UCaptureMetadata::ShowCaptureMetadataObjects(const FText & InTitle,const TArray<UObject * > & InObjects,const FCaptureMetadataWindowOptions & InOptions)
```

AST · строки 25–36

```
27 Перебор — for (UObject* Object : InObjects)
29   Если (UCaptureMetadata* CaptureMetadata = Cast<UCaptureMetadata>(Object))
31     Записывает в CaptureMetadata->bIsEditable значение InOptions.bAllowEdit
35 Возвращает UE::ShowMetadataObjects(InTitle, InObjects)
```

<a id="sym-854631"></a>

## UCaptureMetadata::IsEditable

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/CaptureMetadata.cpp, строка 38 · function

```
bool UCaptureMetadata::IsEditable() const
```

AST · строки 38–41

```
40 Возвращает bIsEditable
```

<a id="sym-854632"></a>

## UCaptureMetadata::GetOwnerName

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/CaptureMetadata.cpp, строка 43 · function

```
FString UCaptureMetadata::GetOwnerName() const
```

Возвращает результат OwnerName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает OwnerName.ToString()
```

<a id="sym-854633"></a>

## FFootageCaptureDataCustomization::MakeInstance

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/Customizations/CaptureDataCustomizations.cpp, строка 9 · function

```
TSharedRef<IDetailCustomization> FFootageCaptureDataCustomization::MakeInstance()
```

AST · строки 9–12

```
11 Возвращает MakeShared<FFootageCaptureDataCustomization>()
```

<a id="sym-854634"></a>

## FFootageCaptureDataCustomization::CustomizeDetails

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/Customizations/CaptureDataCustomizations.cpp, строка 14 · function

```
void FFootageCaptureDataCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 14–37

```
16 Вызывает InDetailBuilder.AddPropertyToCategory(InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFootageCaptureData, ImageSequences)))
17 Вызывает InDetailBuilder.AddPropertyToCategory(InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFootageCaptureData, DepthSequences)))
18 Вызывает InDetailBuilder.AddPropertyToCategory(InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFootageCaptureData, AudioTracks)))
19 Вызывает InDetailBuilder.AddPropertyToCategory(InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFootageCaptureData, CameraCalibrations)))
20 Вызывает InDetailBuilder.AddPropertyToCategory(InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFootageCaptureData, Metadata)))
22 Объявляет — UFootageCaptureData* FootageCaptureData = nullptr;
25 Если (!InDetailBuilder.GetSelectedObjects().IsEmpty())
27   Записывает в FootageCaptureData значение Cast<UFootageCaptureData>(InDetailBuilder.GetSelectedObjects()[0].Get())
29 Иначе
31   Завершает вызов без значения
34 Объявляет — TSharedRef<IPropertyHandle> CaptureExcludedFramesProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFootageCaptureData, CaptureExcludedFrames));
35 Объявляет — IDetailCategoryBuilder& CaptureExcludedFramesCategory = InDetailBuilder.EditCategory(CaptureExcludedFramesProperty->GetDefaultCategoryName());
36 Вызывает CaptureExcludedFramesCategory.AddCustomBuilder(MakeShareable(new FFrameRangeArrayBuilder(CaptureExcludedFramesProperty, FootageCaptureData->CaptureExcludedFrames)), false)
```

<a id="sym-854635"></a>

## FCaptureMetadataCustomization::MakeInstance

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/Customizations/CaptureMetadataCustomization.cpp, строка 10 · function

```
TSharedRef<IDetailCustomization> FCaptureMetadataCustomization::MakeInstance()
```

AST · строки 10–13

```
12 Возвращает MakeShared<FCaptureMetadataCustomization>()
```

<a id="sym-854636"></a>

## FCaptureMetadataCustomization::CustomizeDetails

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/Customizations/CaptureMetadataCustomization.cpp, строка 15 · function

```
void FCaptureMetadataCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 15–57

```
17 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
18 Вызывает InDetailBuilder.GetObjectsBeingCustomized(Objects)
20 Вызывает check(!Objects.IsEmpty())
22 Объявляет — TWeakObjectPtr<UCaptureMetadata> CaptureMetadataPtr = StaticCast<UCaptureMetadata*>(Objects[0].Get());
27 Объявляет — const FString NewCategoryName = CaptureMetadataPtr->OwnerName.ToString();
28 Объявляет — TArray<FName> CategoryNames;
29 Вызывает InDetailBuilder.GetCategoryNames(CategoryNames)
31 Перебор — for (const FName& Category : CategoryNames)
33   Объявляет — IDetailCategoryBuilder& CategoryBuilder = InDetailBuilder.EditCategory(Category);
34   Вызывает CategoryBuilder.SetDisplayName(FText::FromString(NewCategoryName))
37 Вызывает InDetailBuilder.HideProperty(InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBaseCaptureMetadata, OwnerName), UBaseCaptureMetadata::StaticClass()))
39 Если (!CaptureMetadataPtr->IsEditable())
41   Объявляет — TFieldIterator<FProperty> Iterator(InDetailBuilder.GetBaseClass());
42   Цикл с условием — while (Iterator)
44     Объявляет — FProperty* Property = *Iterator;
46     Объявляет — TSharedRef<IPropertyHandle> PropertyHandle = InDetailBuilder.GetProperty(Property->GetFName());
47     Объявляет — IDetailPropertyRow* PropertyRow = InDetailBuilder.EditDefaultProperty(PropertyHandle);
49     Если (PropertyRow)
51       Вызывает PropertyRow->IsEnabled(false)
54     Операция — ++Iterator
```

<a id="sym-854637"></a>

## FCaptureMetadataCustomization::MakeInstance

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/Customizations/CaptureMetadataCustomization.h, строка 13 · prototype

```
TSharedRef<IDetailCustomization> FCaptureMetadataCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0855.md#sym-854635)

<a id="sym-854638"></a>

## FCaptureMetadataCustomization::CustomizeDetails

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/Customizations/CaptureMetadataCustomization.h, строка 16 · prototype

```
void FCaptureMetadataCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0855.md#sym-854636)

Комментарий исходника

```
~Begin IDetailCustomization interface
```

<a id="sym-854639"></a>

## UE::CaptureManager::FDeferredObjectDirtier::Get

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/DeferredObjectDirtier.cpp, строка 10 · function

```
FDeferredObjectDirtier & UE::CaptureManager::FDeferredObjectDirtier::Get()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static FDeferredObjectDirtier Instance;
13 Возвращает Instance
```

<a id="sym-854640"></a>

## UE::CaptureManager::FDeferredObjectDirtier::Enqueue

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/DeferredObjectDirtier.cpp, строка 16 · function

```
void UE::CaptureManager::FDeferredObjectDirtier::Enqueue(TWeakObjectPtr<UObject> InObject)
```

AST · строки 16–20

```
18 Вызывает check(IsInGameThread())
19 Вызывает ObjectsToMarkDirty.Emplace(MoveTemp(InObject))
```

<a id="sym-854641"></a>

## UE::CaptureManager::FDeferredObjectDirtier::Tick

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/DeferredObjectDirtier.cpp, строка 22 · function

```
void UE::CaptureManager::FDeferredObjectDirtier::Tick(const float InDeltaTime)
```

AST · строки 22–34

```
24 Перебор — for (TWeakObjectPtr<UObject>& ObjectToMarkDirty : ObjectsToMarkDirty)
26   Если (ObjectToMarkDirty.IsValid())
28     Вызывает ObjectToMarkDirty->Modify()
29     Вызывает ObjectToMarkDirty->MarkPackageDirty()
33 Вызывает ObjectsToMarkDirty.Empty()
```

<a id="sym-854642"></a>

## UE::CaptureManager::FDeferredObjectDirtier::IsTickable

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/DeferredObjectDirtier.cpp, строка 36 · function

```
bool UE::CaptureManager::FDeferredObjectDirtier::IsTickable() const
```

AST · строки 36–39

```
38 Возвращает !ObjectsToMarkDirty.IsEmpty()
```

<a id="sym-854643"></a>

## UE::CaptureManager::FDeferredObjectDirtier::GetStatId

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/DeferredObjectDirtier.cpp, строка 41 · function

```
TStatId UE::CaptureManager::FDeferredObjectDirtier::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FDeferredObjectDirtier, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FDeferredObjectDirtier, STATGROUP_Tickables)
```

<a id="sym-854644"></a>

## UE::CaptureManager::FDeferredObjectDirtier::Get

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/DeferredObjectDirtier.h, строка 15 · prototype

```
FDeferredObjectDirtier & UE::CaptureManager::FDeferredObjectDirtier::Get()
```

[Разбор связанной реализации](symbols-0855.md#sym-854639)

<a id="sym-854645"></a>

## UE::CaptureManager::FDeferredObjectDirtier::Enqueue

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/DeferredObjectDirtier.h, строка 16 · prototype

```
void UE::CaptureManager::FDeferredObjectDirtier::Enqueue(TWeakObjectPtr<UObject> InObject)
```

[Разбор связанной реализации](symbols-0855.md#sym-854640)

<a id="sym-854646"></a>

## UE::CaptureManager::FDeferredObjectDirtier::Tick

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/DeferredObjectDirtier.h, строка 18 · prototype

```
void UE::CaptureManager::FDeferredObjectDirtier::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0855.md#sym-854641)

<a id="sym-854647"></a>

## UE::CaptureManager::FDeferredObjectDirtier::IsTickable

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/DeferredObjectDirtier.h, строка 19 · prototype

```
bool UE::CaptureManager::FDeferredObjectDirtier::IsTickable() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854642)

<a id="sym-854648"></a>

## UE::CaptureManager::FDeferredObjectDirtier::GetStatId

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/DeferredObjectDirtier.h, строка 20 · prototype

```
TStatId UE::CaptureManager::FDeferredObjectDirtier::GetStatId() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854643)

<a id="sym-854649"></a>

## UE::CaptureManager::FDeferredObjectDirtier::FDeferredObjectDirtier

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/DeferredObjectDirtier.h, строка 23 · prototype

```
UE::CaptureManager::FDeferredObjectDirtier::FDeferredObjectDirtier()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-854650"></a>

## FFrameRangeArrayBuilder::FFrameRangeArrayBuilder

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/FrameRangeArrayBuilder.cpp, строка 15 · function

```
FFrameRangeArrayBuilder::FFrameRangeArrayBuilder(TSharedRef<IPropertyHandle> InBaseProperty,TArray<FFrameRange> & InOutFrameRange,FOnGetCurrentFrame * InOnGetCurrentFrameDelegate)
```

AST · строки 15–20

```
16 Инициализирует — : FDetailArrayBuilder(InBaseProperty) , FrameRange(InOutFrameRange) , OnGetCurrentFrameDelegate(InOnGetCurrentFrameDelegate)
19 Пустое тело функции.
```

<a id="sym-854651"></a>

## FFrameRangeArrayBuilder::GenerateChildContent

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/FrameRangeArrayBuilder.cpp, строка 22 · function

```
void FFrameRangeArrayBuilder::GenerateChildContent(IDetailChildrenBuilder & InOutChildrenBuilder)
```

AST · строки 22–213

```
24 Объявляет — const FVector2f LabelSize = FSlateApplication::Get().GetRenderer()->GetFontMeasureService()->Measure(TEXT("Start"), IDetailLayoutBuilder::GetDetailFont()) * 1.5;
26 Цикл — for (int32 Index = 0; Index < FrameRange.Num(); ++Index)
28   Объявляет — TSharedRef<SHorizontalBox> StartRow = SNew(SHorizontalBox);
30   Операция — StartRow->AddSlot() .AutoWidth() [ SNew(STextBlock) .MinDesiredWidth(LabelSize.X) .Text(LOCTEXT("Start", "Start")) ]
38   Операция — StartRow->AddSlot() [ SNew(SSpinBox<int32>) .IsEnabled_Lambda([this]() { return GetPropertyHandle()->IsEditable(); }) .Value_Lambda([this, Index]() { return Index < FrameRange.Num() ? FrameRange[Index].StartFrame : -2; // Index can be temporarily invalid when deleting an entry, return an arbitrary value - should never be actually visible }) .OnValueChanged_Lambda([this, Index](int32 InValue) { const FScopedTransaction Transaction{ LOCTEXT("SetStartFrame", "Set Start Frame") }; GetPropertyHandle()->NotifyPreChange(); if (FrameRange[Index].StartFrame == -1 && FrameRange[Index].EndFrame == -1) { FrameRange[Index].EndFrame = InValue; } FrameRange[Index].StartFrame = InValue; GetPropertyHandle()->NotifyPostChange(EPropertyChangeType::ValueSet); }) ]
63   Если (OnGetCurrentFrameDelegate)
65     Операция — StartRow->AddSlot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("Set", "Set")) .HAlign(HAlign_Center) .OnClicked_Lambda([this, Index]() { if (OnGetCurrentFrameDelegate->IsBound()) { const FScopedTransaction Transaction{ LOCTEXT("SetStartFrame", "Set Start Frame") }; GetPropertyHandle()->NotifyPreChange(); if (FrameRange[Index].StartFrame == -1 && FrameRange[Index].EndFrame == -1) { FrameRange[Index].EndFrame = OnGetCurrentFrameDelegate->Execute().Value; } FrameRange[Index].StartFrame = OnGetCurrentFrameDelegate->Execute().Value; GetPropertyHandle()->NotifyPostChange(EPropertyChangeType::ValueSet); } return FReply::Handled(); }) ]
92   Объявляет — TSharedRef<SHorizontalBox> EndRow = SNew(SHorizontalBox);
94   Операция — EndRow->AddSlot() .AutoWidth() [ SNew(STextBlock) .MinDesiredWidth(LabelSize.X) .Text(LOCTEXT("End", "End")) ]
102   Операция — EndRow->AddSlot() [ SNew(SSpinBox<int32>) .IsEnabled_Lambda([this]() { return GetPropertyHandle()->IsEditable(); }) .Value_Lambda([this, Index]() { return Index < FrameRange.Num() ? FrameRange[Index].EndFrame : -2; // Index can be temporarily invalid when deleting an entry, return an arbitrary value - should never be actually visible }) .OnValueChanged_Lambda([this, Index](int32 InValue) { const FScopedTransaction Transaction{ LOCTEXT("SetEndFrame", "Set End Frame") }; GetPropertyHandle()->NotifyPreChange(); if (FrameRange[Index].StartFrame == -1 && FrameRange[Index].EndFrame == -1) { FrameRange[Index].StartFrame = InValue; } FrameRange[Index].EndFrame = InValue; GetPropertyHandle()->NotifyPostChange(EPropertyChangeType::ValueSet); }) ]
127   Если (OnGetCurrentFrameDelegate)
129     Операция — EndRow->AddSlot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("Set", "Set")) .HAlign(HAlign_Center) .OnClicked_Lambda([this, Index]() { if (OnGetCurrentFrameDelegate->IsBound()) { const FScopedTransaction Transaction{ LOCTEXT("SetEndFrame", "Set End Frame") }; GetPropertyHandle()->NotifyPreChange(); if (FrameRange[Index].StartFrame == -1 && FrameRange[Index].EndFrame == -1) { FrameRange[Index].StartFrame = OnGetCurrentFrameDelegate->Execute().Value; } FrameRange[Index].EndFrame = OnGetCurrentFrameDelegate->Execute().Value; GetPropertyHandle()->NotifyPostChange(EPropertyChangeType::ValueSet); } return FReply::Handled(); }) ]
156   Объявляет — TSharedRef<SVerticalBox> FrameControls = SNew(SVerticalBox);
158   Операция — FrameControls->AddSlot() [ StartRow ]
163   Операция — FrameControls->AddSlot() [ EndRow ]
168   Если (GetPropertyHandle()->IsEditable())
170     Операция — FrameControls->AddSlot() [ SNew(SButton) .Text(LOCTEXT("Delete", "Delete")) .HAlign(HAlign_Center) .OnClicked_Lambda([this, Index]() { const FScopedTransaction Transaction{ LOCTEXT("DeleteFrameRange", "Delete Frame Range") }; GetPropertyHandle()->NotifyPreChange(); FrameRange.RemoveAt(Index); GetPropertyHandle()->NotifyPostChange(EPropertyChangeType::ArrayRemove); return FReply::Handled(); }) ]
189   Операция — InOutChildrenBuilder.AddCustomRow(LOCTEXT("Frame", "Frame")) .NameContent() [ SNew(SEditableTextBox) .Text_Lambda([this, Index]() { return Index < FrameRange.Num() ? FText::FromString(FrameRange[Index].Name) : FText(); // Index can be temporarily invalid when deleting an entry, return an arbitrary value - should never be actually visible }) .OnTextCommitted_Lambda([this, Index](FText InValue, ETextCommit::Type) { const FScopedTransaction Transaction{ LOCTEXT("NameFrameRange", "Name Frame Range") }; GetPropertyHandle()->NotifyPreChange(); FrameRange[Index].Name = InValue.ToString(); GetPropertyHandle()->NotifyPostChange(EPropertyChangeType::ValueSet); }) ] .ValueContent() .MinDesiredWidth(450.0f) .MaxDesiredWidth(0.0f) [ FrameControls ]
```

<a id="sym-854652"></a>

## FFrameRangeArrayBuilder::GenerateChildContent::__anon40b1a10d0102

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/FrameRangeArrayBuilder.cpp, строка 42 · function

```
FFrameRangeArrayBuilder::GenerateChildContent::__anon40b1a10d0102()
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — [this]
43 Возвращает GetPropertyHandle()->IsEditable()
```

<a id="sym-854653"></a>

## FFrameRangeArrayBuilder::GenerateChildContent::__anon40b1a10d0202

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/FrameRangeArrayBuilder.cpp, строка 46 · function

```
FFrameRangeArrayBuilder::GenerateChildContent::__anon40b1a10d0202()
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — [this, Index]
47 Возвращает Index < FrameRange.Num() ? FrameRange[Index].StartFrame : -2
```

<a id="sym-854654"></a>

## FFrameRangeArrayBuilder::GenerateChildContent::__anon40b1a10d0302

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/FrameRangeArrayBuilder.cpp, строка 50 · function

```
FFrameRangeArrayBuilder::GenerateChildContent::__anon40b1a10d0302(int32 InValue)
```

Лямбда AST · строки 50–60

```
49 Захват лямбды — [this, Index]
51 Объявляет — const FScopedTransaction Transaction{ LOCTEXT("SetStartFrame", "Set Start Frame") };
53 Вызывает GetPropertyHandle()->NotifyPreChange()
54 Если (FrameRange[Index].StartFrame == -1 && FrameRange[Index].EndFrame == -1)
56   Записывает в FrameRange[Index].EndFrame значение InValue
58 Записывает в FrameRange[Index].StartFrame значение InValue
59 Вызывает GetPropertyHandle()->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-854655"></a>

## FFrameRangeArrayBuilder::GenerateChildContent::__anon40b1a10d0402

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/FrameRangeArrayBuilder.cpp, строка 72 · function

```
FFrameRangeArrayBuilder::GenerateChildContent::__anon40b1a10d0402()
```

Лямбда AST · строки 72–87

```
71 Захват лямбды — [this, Index]
73 Если (OnGetCurrentFrameDelegate->IsBound())
75   Объявляет — const FScopedTransaction Transaction{ LOCTEXT("SetStartFrame", "Set Start Frame") };
77   Вызывает GetPropertyHandle()->NotifyPreChange()
78   Если (FrameRange[Index].StartFrame == -1 && FrameRange[Index].EndFrame == -1)
80     Записывает в FrameRange[Index].EndFrame значение OnGetCurrentFrameDelegate->Execute().Value
82   Записывает в FrameRange[Index].StartFrame значение OnGetCurrentFrameDelegate->Execute().Value
83   Вызывает GetPropertyHandle()->NotifyPostChange(EPropertyChangeType::ValueSet)
86 Возвращает FReply::Handled()
```

<a id="sym-854656"></a>

## FFrameRangeArrayBuilder::GenerateChildContent::__anon40b1a10d0502

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/FrameRangeArrayBuilder.cpp, строка 106 · function

```
FFrameRangeArrayBuilder::GenerateChildContent::__anon40b1a10d0502()
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — [this]
107 Возвращает GetPropertyHandle()->IsEditable()
```

<a id="sym-854657"></a>

## FFrameRangeArrayBuilder::GenerateChildContent::__anon40b1a10d0602

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/FrameRangeArrayBuilder.cpp, строка 110 · function

```
FFrameRangeArrayBuilder::GenerateChildContent::__anon40b1a10d0602()
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — [this, Index]
111 Возвращает Index < FrameRange.Num() ? FrameRange[Index].EndFrame : -2
```

<a id="sym-854658"></a>

## FFrameRangeArrayBuilder::GenerateChildContent::__anon40b1a10d0702

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/FrameRangeArrayBuilder.cpp, строка 114 · function

```
FFrameRangeArrayBuilder::GenerateChildContent::__anon40b1a10d0702(int32 InValue)
```

Лямбда AST · строки 114–124

```
113 Захват лямбды — [this, Index]
115 Объявляет — const FScopedTransaction Transaction{ LOCTEXT("SetEndFrame", "Set End Frame") };
117 Вызывает GetPropertyHandle()->NotifyPreChange()
118 Если (FrameRange[Index].StartFrame == -1 && FrameRange[Index].EndFrame == -1)
120   Записывает в FrameRange[Index].StartFrame значение InValue
122 Записывает в FrameRange[Index].EndFrame значение InValue
123 Вызывает GetPropertyHandle()->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-854659"></a>

## FFrameRangeArrayBuilder::GenerateChildContent::__anon40b1a10d0802

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/FrameRangeArrayBuilder.cpp, строка 136 · function

```
FFrameRangeArrayBuilder::GenerateChildContent::__anon40b1a10d0802()
```

Лямбда AST · строки 136–151

```
135 Захват лямбды — [this, Index]
137 Если (OnGetCurrentFrameDelegate->IsBound())
139   Объявляет — const FScopedTransaction Transaction{ LOCTEXT("SetEndFrame", "Set End Frame") };
141   Вызывает GetPropertyHandle()->NotifyPreChange()
142   Если (FrameRange[Index].StartFrame == -1 && FrameRange[Index].EndFrame == -1)
144     Записывает в FrameRange[Index].StartFrame значение OnGetCurrentFrameDelegate->Execute().Value
146   Записывает в FrameRange[Index].EndFrame значение OnGetCurrentFrameDelegate->Execute().Value
147   Вызывает GetPropertyHandle()->NotifyPostChange(EPropertyChangeType::ValueSet)
150 Возвращает FReply::Handled()
```

<a id="sym-854660"></a>

## FFrameRangeArrayBuilder::GenerateChildContent::__anon40b1a10d0902

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/FrameRangeArrayBuilder.cpp, строка 176 · function

```
FFrameRangeArrayBuilder::GenerateChildContent::__anon40b1a10d0902()
```

Лямбда AST · строки 176–184

```
175 Захват лямбды — [this, Index]
177 Объявляет — const FScopedTransaction Transaction{ LOCTEXT("DeleteFrameRange", "Delete Frame Range") };
179 Вызывает GetPropertyHandle()->NotifyPreChange()
180 Вызывает FrameRange.RemoveAt(Index)
181 Вызывает GetPropertyHandle()->NotifyPostChange(EPropertyChangeType::ArrayRemove)
183 Возвращает FReply::Handled()
```

<a id="sym-854661"></a>

## FFrameRangeArrayBuilder::GenerateChildContent::__anon40b1a10d0a02

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/FrameRangeArrayBuilder.cpp, строка 194 · function

```
FFrameRangeArrayBuilder::GenerateChildContent::__anon40b1a10d0a02()
```

Лямбда AST · строки 194–196

```
193 Захват лямбды — [this, Index]
195 Возвращает Index < FrameRange.Num() ? FText::FromString(FrameRange[Index].Name) : FText()
```

<a id="sym-854662"></a>

## FFrameRangeArrayBuilder::GenerateChildContent::__anon40b1a10d0b02

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/FrameRangeArrayBuilder.cpp, строка 198 · function

```
FFrameRangeArrayBuilder::GenerateChildContent::__anon40b1a10d0b02(FText InValue, ETextCommit::Type)
```

Лямбда AST · строки 198–204

```
197 Захват лямбды — [this, Index]
199 Объявляет — const FScopedTransaction Transaction{ LOCTEXT("NameFrameRange", "Name Frame Range") };
201 Вызывает GetPropertyHandle()->NotifyPreChange()
202 Записывает в FrameRange[Index].Name значение InValue.ToString()
203 Вызывает GetPropertyHandle()->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-854663"></a>

## UE::ShowMetadataObjects

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Private/Metadata/MetadataHandler.cpp, строка 12 · function

```
bool UE::ShowMetadataObjects(const FText & InTitle,const TArray<UObject * > & InObjects)
```

AST · строки 12–25

```
14 Ветка препроцессора — #if WITH_EDITOR
15   Объявляет — FEditorDialogLibraryObjectDetailsViewOptions Options;
16   Записывает в Options.bShowObjectName значение false
17   Записывает в Options.bAllowResizing значение true
18   Записывает в Options.MinWidth значение 400
19   Записывает в Options.MinHeight значение 200
21   Возвращает UEditorDialogLibrary::ShowObjectsDetailsView(InTitle, InObjects, Options)
22   Ветка препроцессора — #else
23     Возвращает false
```

<a id="sym-854664"></a>

## UAssetDefinition_CameraCalibration::GetAssetDisplayName

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/AssetDefinition_CameraCalibration.h, строка 17 · prototype

```
FText UAssetDefinition_CameraCalibration::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854597)

Комментарий исходника

```
~Begin UAssetDefinitionDefault interface
```

<a id="sym-854665"></a>

## UAssetDefinition_CameraCalibration::GetAssetColor

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/AssetDefinition_CameraCalibration.h, строка 18 · prototype

```
FLinearColor UAssetDefinition_CameraCalibration::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854598)

<a id="sym-854666"></a>

## UAssetDefinition_CameraCalibration::GetAssetClass

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/AssetDefinition_CameraCalibration.h, строка 19 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_CameraCalibration::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854599)

<a id="sym-854667"></a>

## UAssetDefinition_CameraCalibration::GetAssetCategories

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/AssetDefinition_CameraCalibration.h, строка 20 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CameraCalibration::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854600)

<a id="sym-854668"></a>

## UAssetDefinition_CameraCalibration::CanImport

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/AssetDefinition_CameraCalibration.h, строка 21 · prototype

```
bool UAssetDefinition_CameraCalibration::CanImport() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854601)

<a id="sym-854669"></a>

## UAssetDefinition_MeshCaptureData::GetAssetDisplayName

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/AssetDefinition_CaptureData.h, строка 20 · prototype

```
FText UAssetDefinition_MeshCaptureData::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854602)

Комментарий исходника

```
~Begin UAssetDefinitionDefault interface
```

<a id="sym-854670"></a>

## UAssetDefinition_MeshCaptureData::GetAssetColor

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/AssetDefinition_CaptureData.h, строка 21 · prototype

```
FLinearColor UAssetDefinition_MeshCaptureData::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854603)

<a id="sym-854671"></a>

## UAssetDefinition_MeshCaptureData::GetAssetClass

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/AssetDefinition_CaptureData.h, строка 22 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_MeshCaptureData::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854604)

<a id="sym-854672"></a>

## UAssetDefinition_MeshCaptureData::GetAssetCategories

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/AssetDefinition_CaptureData.h, строка 23 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MeshCaptureData::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854605)

<a id="sym-854673"></a>

## UAssetDefinition_FootageCaptureData::GetAssetDisplayName

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/AssetDefinition_CaptureData.h, строка 38 · prototype

```
FText UAssetDefinition_FootageCaptureData::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854606)

Комментарий исходника

```
~Begin UAssetDefinitionDefault interface
```

<a id="sym-854674"></a>

## UAssetDefinition_FootageCaptureData::GetAssetColor

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/AssetDefinition_CaptureData.h, строка 39 · prototype

```
FLinearColor UAssetDefinition_FootageCaptureData::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854607)

<a id="sym-854675"></a>

## UAssetDefinition_FootageCaptureData::GetAssetClass

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/AssetDefinition_CaptureData.h, строка 40 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_FootageCaptureData::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854608)

<a id="sym-854676"></a>

## UAssetDefinition_FootageCaptureData::GetAssetCategories

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/AssetDefinition_CaptureData.h, строка 41 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_FootageCaptureData::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854609)

<a id="sym-854677"></a>

## UAssetDefinition_FootageCaptureData::OpenAssets

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/AssetDefinition_CaptureData.h, строка 43 · prototype

```
EAssetCommandResult UAssetDefinition_FootageCaptureData::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0855.md#sym-854610)

<a id="sym-854678"></a>

## UCameraCalibrationFactory::UCameraCalibrationFactory

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/CameraCalibrationFactory.h, строка 19 · prototype

```
UCameraCalibrationFactory::UCameraCalibrationFactory()
```

[Разбор связанной реализации](symbols-0855.md#sym-854611)

<a id="sym-854679"></a>

## UCameraCalibrationFactory::FactoryCreateNew

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/CameraCalibrationFactory.h, строка 22 · prototype

```
UObject * UCameraCalibrationFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

[Разбор связанной реализации](symbols-0855.md#sym-854612)

Комментарий исходника

```
~ UFactory interface
```

<a id="sym-854680"></a>

## UCameraCalibrationMetadata::SetCameraCalibrationMetadata

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/CameraCalibrationMetadata.h, строка 22 · prototype

```
UE_API void UCameraCalibrationMetadata::SetCameraCalibrationMetadata(UObject * InObject,const UCameraCalibrationMetadata * InCameraCalibrationMetadata)
```

[Разбор связанной реализации](symbols-0855.md#sym-854613)

<a id="sym-854681"></a>

## UCameraCalibrationMetadata::GetCameraCalibrationMetadata

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/CameraCalibrationMetadata.h, строка 25 · prototype

```
UE_API UCameraCalibrationMetadata * UCameraCalibrationMetadata::GetCameraCalibrationMetadata(const UObject * InObject)
```

[Разбор связанной реализации](symbols-0855.md#sym-854614)

<a id="sym-854682"></a>

## UCameraCalibrationMetadata::ClearCameraCalibrationMetadata

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/CameraCalibrationMetadata.h, строка 28 · prototype

```
UE_API void UCameraCalibrationMetadata::ClearCameraCalibrationMetadata(const UObject * InObject)
```

[Разбор связанной реализации](symbols-0855.md#sym-854615)

<a id="sym-854683"></a>

## UCameraCalibrationMetadata::ShowCameraCalibrationMetadataObjects

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/CameraCalibrationMetadata.h, строка 31 · prototype

```
UE_API bool UCameraCalibrationMetadata::ShowCameraCalibrationMetadataObjects(const FText & InTitle,const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0855.md#sym-854616)

<a id="sym-854684"></a>

## UMeshCaptureDataFactory::UMeshCaptureDataFactory

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/CaptureDataFactory.h, строка 21 · prototype

```
UMeshCaptureDataFactory::UMeshCaptureDataFactory()
```

[Разбор связанной реализации](symbols-0855.md#sym-854623)

Комментарий исходника

```
~ UFactory Interface
```

<a id="sym-854685"></a>

## UMeshCaptureDataFactory::FactoryCreateNew

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/CaptureDataFactory.h, строка 23 · prototype

```
UObject * UMeshCaptureDataFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

[Разбор связанной реализации](symbols-0855.md#sym-854624)

<a id="sym-854686"></a>

## UFootageCaptureDataFactory::UFootageCaptureDataFactory

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/CaptureDataFactory.h, строка 37 · prototype

```
UFootageCaptureDataFactory::UFootageCaptureDataFactory()
```

[Разбор связанной реализации](symbols-0855.md#sym-854625)

Комментарий исходника

```
~ UFactory Interface
```

<a id="sym-854687"></a>

## UFootageCaptureDataFactory::FactoryCreateNew

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/CaptureDataFactory.h, строка 39 · prototype

```
UObject * UFootageCaptureDataFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

[Разбор связанной реализации](symbols-0855.md#sym-854626)

<a id="sym-854688"></a>

## FCaptureMetadataWindowOptions::GENERATED_USTRUCT_BODY

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/CaptureMetadata.h, строка 15 · prototype

```
FCaptureMetadataWindowOptions::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-854689"></a>

## UCaptureMetadata::SetCaptureMetadata

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/CaptureMetadata.h, строка 30 · prototype

```
UE_API void UCaptureMetadata::SetCaptureMetadata(UObject * InObject,const UCaptureMetadata * InCaptureMetadata)
```

[Разбор связанной реализации](symbols-0855.md#sym-854627)

<a id="sym-854690"></a>

## UCaptureMetadata::GetCaptureMetadata

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/CaptureMetadata.h, строка 33 · prototype

```
UE_API UCaptureMetadata * UCaptureMetadata::GetCaptureMetadata(const UObject * InObject)
```

[Разбор связанной реализации](symbols-0855.md#sym-854628)

<a id="sym-854691"></a>

## UCaptureMetadata::ClearCaptureMetadata

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/CaptureMetadata.h, строка 36 · prototype

```
UE_API void UCaptureMetadata::ClearCaptureMetadata(const UObject * InObject)
```

[Разбор связанной реализации](symbols-0855.md#sym-854629)

<a id="sym-854692"></a>

## UCaptureMetadata::ShowCaptureMetadataObjects

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/CaptureMetadata.h, строка 39 · prototype

```
UE_API bool UCaptureMetadata::ShowCaptureMetadataObjects(const FText & InTitle,const TArray<UObject * > & InObjects,const FCaptureMetadataWindowOptions & InOptions)
```

[Разбор связанной реализации](symbols-0855.md#sym-854630)

<a id="sym-854693"></a>

## UCaptureMetadata::IsEditable

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/CaptureMetadata.h, строка 44 · prototype

```
bool UCaptureMetadata::IsEditable() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854631)

<a id="sym-854694"></a>

## UCaptureMetadata::GetOwnerName

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/CaptureMetadata.h, строка 45 · prototype

```
FString UCaptureMetadata::GetOwnerName() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854632)

<a id="sym-854695"></a>

## FFootageCaptureDataCustomization::MakeInstance

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/Customizations/CaptureDataCustomizations.h, строка 15 · prototype

```
UE_API TSharedRef<IDetailCustomization> FFootageCaptureDataCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0855.md#sym-854633)

<a id="sym-854696"></a>

## FFootageCaptureDataCustomization::CustomizeDetails

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/Customizations/CaptureDataCustomizations.h, строка 18 · prototype

```
UE_API void FFootageCaptureDataCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0855.md#sym-854634)

Комментарий исходника

```
~Begin IDetailCustomization interface
```

<a id="sym-854697"></a>

## FFrameRangeArrayBuilder::DECLARE_DELEGATE_RetVal

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/FrameRangeArrayBuilder.h, строка 14 · prototype

```
FFrameRangeArrayBuilder::DECLARE_DELEGATE_RetVal(FFrameNumber,FOnGetCurrentFrame)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FFrameNumber,FOnGetCurrentFrame). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-854698"></a>

## FFrameRangeArrayBuilder::FFrameRangeArrayBuilder

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/FrameRangeArrayBuilder.h, строка 16 · prototype

```
UE_API FFrameRangeArrayBuilder::FFrameRangeArrayBuilder(TSharedRef<IPropertyHandle> InBaseProperty,TArray<FFrameRange> & InOutFrameRange,FOnGetCurrentFrame * InOnGetCurrentFrameDelegate=nullptr)
```

[Разбор связанной реализации](symbols-0855.md#sym-854650)

<a id="sym-854699"></a>

## FFrameRangeArrayBuilder::GenerateChildContent

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/FrameRangeArrayBuilder.h, строка 18 · prototype

```
UE_API void FFrameRangeArrayBuilder::GenerateChildContent(IDetailChildrenBuilder & InOutChildrenBuilder)
```

[Разбор связанной реализации](symbols-0855.md#sym-854651)

<a id="sym-854700"></a>

## UE::SetMetadataObject

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/Metadata/MetadataHandler.h, строка 28 · function

```
requires UE::CDerivedFrom<T,UBaseCaptureMetadata> void UE::SetMetadataObject(UObject * InObject,T * InMetadata)
```

AST · строки 28–80

```
30 Если (!IsValid(InObject))
32   Завершает вызов без значения
35 Если (!IsValid(InMetadata))
37   Завершает вызов без значения
40 Ветка препроцессора — #if WITH_EDITORONLY_DATA
41   Объявляет — FMetaData& Metadata = InObject->GetPackage()->GetMetaData();
43   Объявляет — TFieldIterator<FProperty> It(InMetadata->GetClass());
45   Объявляет — bool bIsEdited = false;
47   Цикл с условием — while (It)
49     Объявляет — FProperty* Property = *It;
51     Если (Property->GetFName() != GET_MEMBER_NAME_CHECKED(UBaseCaptureMetadata, OwnerName))
53       Объявляет — const void* ValueAddr = Property->ContainerPtrToValuePtr<void>(InMetadata);
55       Объявляет — FString Value;
56       Вызывает Property->ExportText_Direct(Value, ValueAddr, ValueAddr, InMetadata, 0)
58       Объявляет — FString OldValue;
59       Если (Metadata.HasValue(InObject, Property->GetFName()))
61         Записывает в OldValue значение Metadata.GetValue(InObject, Property->GetFName())
64       Если (Value != OldValue)
66         Вызывает Metadata.SetValue(InObject, Property->GetFName(), *Value)
68         Записывает в bIsEdited значение true
72     Операция — ++It
75   Если (bIsEdited)
77     Вызывает InObject->MarkPackageDirty()
```

<a id="sym-854701"></a>

## UE::GetMetadataObject

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/Metadata/MetadataHandler.h, строка 84 · function

```
requires UE::CDerivedFrom<T,UBaseCaptureMetadata> T * UE::GetMetadataObject(const UObject * InObject)
```

AST · строки 84–123

```
86 Если (!IsValid(InObject))
88   Возвращает nullptr
91 Ветка препроцессора — #if WITH_EDITORONLY_DATA
92   Объявляет — FMetaData& Metadata = InObject->GetPackage()->GetMetaData();
94   Объявляет — TMap<FName, FString>* MetadataMap = Metadata.GetMapForObject(InObject);
95   Если (!MetadataMap)
97     Возвращает nullptr
100   Объявляет — T* MetadataObject = NewObject<T>(GetTransientPackage());
101   Записывает в MetadataObject->OwnerName значение InObject->GetFName()
103   Перебор — for (const TPair<FName, FString>& MetadataPair : *MetadataMap)
105     Если (MetadataPair.Key == GET_MEMBER_NAME_CHECKED(UBaseCaptureMetadata, OwnerName))
107       Переходит к следующей итерации — continue;
110     Объявляет — FProperty* Property = MetadataObject->GetClass()->FindPropertyByName(MetadataPair.Key);
112     Если (Property)
114       Объявляет — void* ValueAddr = Property->ContainerPtrToValuePtr<void>(MetadataObject);
115       Вызывает Property->ImportText_Direct(*MetadataPair.Value, ValueAddr, MetadataObject, 0)
119   Возвращает MetadataObject
120   Ветка препроцессора — #else
121     Возвращает nullptr
```

<a id="sym-854702"></a>

## UE::ClearMetadataObject

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/Metadata/MetadataHandler.h, строка 127 · function

```
requires UE::CDerivedFrom<T,UBaseCaptureMetadata> void UE::ClearMetadataObject(const UObject * InObject)
```

AST · строки 127–166

```
129 Если (!IsValid(InObject))
131   Завершает вызов без значения
134 Ветка препроцессора — #if WITH_EDITORONLY_DATA
135   Объявляет — FMetaData& Metadata = InObject->GetPackage()->GetMetaData();
137   Объявляет — TMap<FName, FString>* MetadataMap = Metadata.GetMapForObject(InObject);
138   Если (!MetadataMap)
140     Завершает вызов без значения
143   Объявляет — TMap<FName, FString> MetadataCopy = *MetadataMap;
145   Объявляет — bool bIsEdited = false;
146   Перебор — for (const TPair<FName, FString>& MetadataPair : MetadataCopy)
148     Объявляет — FProperty* Property = T::StaticClass()->FindPropertyByName(MetadataPair.Key);
150     Если (Property)
152       Если (Metadata.HasValue(InObject, MetadataPair.Key))
154         Вызывает Metadata.RemoveValue(InObject, MetadataPair.Key)
156         Записывает в bIsEdited значение true
161   Если (bIsEdited)
163     Вызывает InObject->MarkPackageDirty()
```

<a id="sym-854703"></a>

## UE::ShowMetadataObjects

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/Public/Metadata/MetadataHandler.h, строка 168 · prototype

```
bool UE::ShowMetadataObjects(const FText & InTitle,const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0855.md#sym-854663)

<a id="sym-854704"></a>

## UE::CaptureData::EstimateSmpteTimecodeRate

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Internal/SmpteTimecodeUtils.cpp, строка 8 · function

```
FFrameRate UE::CaptureData::EstimateSmpteTimecodeRate(const FFrameRate InMediaFrameRate)
```

AST · строки 8–40

```
10 Объявляет — constexpr double Tolerance = UE_DOUBLE_KINDA_SMALL_NUMBER;
12 Если (FMath::IsNearlyEqual(InMediaFrameRate.AsDecimal(), 60.0, Tolerance))
14   Возвращает FFrameRate(30'000, 1'000)
17 Если (FMath::IsNearlyEqual(InMediaFrameRate.AsDecimal(), 59.94, Tolerance))
20   Возвращает FFrameRate(30'000, 1'001)
23 Если (FMath::IsNearlyEqual(InMediaFrameRate.AsDecimal(), 50.0, Tolerance))
25   Возвращает FFrameRate(25'000, 1'000)
28 Если (FMath::IsNearlyEqual(InMediaFrameRate.AsDecimal(), 48.0, Tolerance))
30   Возвращает FFrameRate(24'000, 1'000)
33 Если (FMath::IsNearlyEqual(InMediaFrameRate.AsDecimal(), 47.952, Tolerance))
36   Возвращает FFrameRate(24'000, 1'001)
39 Возвращает InMediaFrameRate
```

<a id="sym-854705"></a>

## UE::CaptureData::EstimateSmpteTimecodeRate

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Internal/SmpteTimecodeUtils.h, строка 10 · prototype

```
UE_INTERNAL FFrameRate UE::CaptureData::EstimateSmpteTimecodeRate(const FFrameRate InMediaFrameRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-854706"></a>

## UE::MetaHuman::Private::FSmpteTimecodeUtils_5over1::RunTest

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Internal/TestSmpteTimecodeUtils.cpp, строка 17 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSmpteTimecodeUtils_5over1,"MetaHuman.Capture.SmpteTimecodeUtils.InputArbitraryFrameRate",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FSmpteTimecodeUtils_5over1::RunTest(const FString & InParameters)
```

AST · строки 17–26

```
19 Объявляет — FFrameRate InputFrameRate = FFrameRate(5, 1);
21 Объявляет — FFrameRate OutputFrameRate = UE::CaptureData::EstimateSmpteTimecodeRate(InputFrameRate);
23 Вызывает UTEST_EQUAL("Smpte Timecode Rate", OutputFrameRate, InputFrameRate)
25 Возвращает true
```

<a id="sym-854707"></a>

## UE::MetaHuman::Private::FSmpteTimecodeUtils_30000over1000::RunTest

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Internal/TestSmpteTimecodeUtils.cpp, строка 33 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSmpteTimecodeUtils_30000over1000,"MetaHuman.Capture.SmpteTimecodeUtils.Input_30fps_(30000/1000)",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FSmpteTimecodeUtils_30000over1000::RunTest(const FString & InParameters)
```

AST · строки 33–42

```
35 Объявляет — FFrameRate InputFrameRate = FFrameRate(30'000, 1'000);
37 Объявляет — FFrameRate OutputFrameRate = UE::CaptureData::EstimateSmpteTimecodeRate(InputFrameRate);
39 Вызывает UTEST_EQUAL("Smpte Timecode Rate", OutputFrameRate, InputFrameRate)
41 Возвращает true
```

<a id="sym-854708"></a>

## UE::MetaHuman::Private::FSmpteTimecodeUtils_60over1::RunTest

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Internal/TestSmpteTimecodeUtils.cpp, строка 49 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSmpteTimecodeUtils_60over1,"MetaHuman.Capture.SmpteTimecodeUtils.Input_60fps_(60/1)",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FSmpteTimecodeUtils_60over1::RunTest(const FString & InParameters)
```

AST · строки 49–58

```
51 Объявляет — FFrameRate InputFrameRate = FFrameRate(60, 1);
53 Объявляет — FFrameRate OutputFrameRate = UE::CaptureData::EstimateSmpteTimecodeRate(InputFrameRate);
55 Вызывает UTEST_EQUAL("Smpte Timecode Rate", OutputFrameRate, FFrameRate(30'000, 1'000))
57 Возвращает true
```

<a id="sym-854709"></a>

## UE::MetaHuman::Private::FSmpteTimecodeUtils_60000over1000::RunTest

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Internal/TestSmpteTimecodeUtils.cpp, строка 65 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSmpteTimecodeUtils_60000over1000,"MetaHuman.Capture.SmpteTimecodeUtils.Input_60fps_(60000/1000)",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FSmpteTimecodeUtils_60000over1000::RunTest(const FString & InParameters)
```

AST · строки 65–74

```
67 Объявляет — FFrameRate InputFrameRate = FFrameRate(60'000, 1000);
69 Объявляет — FFrameRate OutputFrameRate = UE::CaptureData::EstimateSmpteTimecodeRate(InputFrameRate);
71 Вызывает UTEST_EQUAL("Smpte Timecode Rate", OutputFrameRate, FFrameRate(30'000, 1'000))
73 Возвращает true
```

<a id="sym-854710"></a>

## UE::MetaHuman::Private::FSmpteTimecodeUtils_60000over1001::RunTest

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Internal/TestSmpteTimecodeUtils.cpp, строка 81 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSmpteTimecodeUtils_60000over1001,"MetaHuman.Capture.SmpteTimecodeUtils.Input_59.94fps_(60000/1001)",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FSmpteTimecodeUtils_60000over1001::RunTest(const FString & InParameters)
```

AST · строки 81–90

```
83 Объявляет — FFrameRate InputFrameRate = FFrameRate(60'000, 1001);
85 Объявляет — FFrameRate OutputFrameRate = UE::CaptureData::EstimateSmpteTimecodeRate(InputFrameRate);
87 Вызывает UTEST_EQUAL("Smpte Timecode Rate", OutputFrameRate, FFrameRate(30'000, 1'001))
89 Возвращает true
```

<a id="sym-854711"></a>

## UE::MetaHuman::Private::FSmpteTimecodeUtils_50over1::RunTest

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Internal/TestSmpteTimecodeUtils.cpp, строка 97 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSmpteTimecodeUtils_50over1,"MetaHuman.Capture.SmpteTimecodeUtils.Input_50fps_(50/1)",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FSmpteTimecodeUtils_50over1::RunTest(const FString & InParameters)
```

AST · строки 97–106

```
99 Объявляет — FFrameRate InputFrameRate = FFrameRate(50, 1);
101 Объявляет — FFrameRate OutputFrameRate = UE::CaptureData::EstimateSmpteTimecodeRate(InputFrameRate);
103 Вызывает UTEST_EQUAL("Smpte Timecode Rate", OutputFrameRate, FFrameRate(25'000, 1'000))
105 Возвращает true
```

<a id="sym-854712"></a>

## UE::MetaHuman::Private::FSmpteTimecodeUtils_50000over1000::RunTest

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Internal/TestSmpteTimecodeUtils.cpp, строка 113 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSmpteTimecodeUtils_50000over1000,"MetaHuman.Capture.SmpteTimecodeUtils.Input_50fps_(50000/1000)",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FSmpteTimecodeUtils_50000over1000::RunTest(const FString & InParameters)
```

AST · строки 113–122

```
115 Объявляет — FFrameRate InputFrameRate = FFrameRate(50'000, 1000);
117 Объявляет — FFrameRate OutputFrameRate = UE::CaptureData::EstimateSmpteTimecodeRate(InputFrameRate);
119 Вызывает UTEST_EQUAL("Smpte Timecode Rate", OutputFrameRate, FFrameRate(25'000, 1'000))
121 Возвращает true
```

<a id="sym-854713"></a>

## UE::MetaHuman::Private::FSmpteTimecodeUtils_48over1::RunTest

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Internal/TestSmpteTimecodeUtils.cpp, строка 129 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSmpteTimecodeUtils_48over1,"MetaHuman.Capture.SmpteTimecodeUtils.Input_48fps_(48/1)",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FSmpteTimecodeUtils_48over1::RunTest(const FString & InParameters)
```

AST · строки 129–138

```
131 Объявляет — FFrameRate InputFrameRate = FFrameRate(48, 1);
133 Объявляет — FFrameRate OutputFrameRate = UE::CaptureData::EstimateSmpteTimecodeRate(InputFrameRate);
135 Вызывает UTEST_EQUAL("Smpte Timecode Rate", OutputFrameRate, FFrameRate(24'000, 1'000))
137 Возвращает true
```

<a id="sym-854714"></a>

## UE::MetaHuman::Private::FSmpteTimecodeUtils_48000over1000::RunTest

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Internal/TestSmpteTimecodeUtils.cpp, строка 145 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSmpteTimecodeUtils_48000over1000,"MetaHuman.Capture.SmpteTimecodeUtils.Input_48fps_(48000/1000)",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FSmpteTimecodeUtils_48000over1000::RunTest(const FString & InParameters)
```

AST · строки 145–154

```
147 Объявляет — FFrameRate InputFrameRate = FFrameRate(48'000, 1000);
149 Объявляет — FFrameRate OutputFrameRate = UE::CaptureData::EstimateSmpteTimecodeRate(InputFrameRate);
151 Вызывает UTEST_EQUAL("Smpte Timecode Rate", OutputFrameRate, FFrameRate(24'000, 1'000))
153 Возвращает true
```

<a id="sym-854715"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Private/CaptureDataUtilsModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FCaptureDataUtilsModule,CaptureDataUtils)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-854716"></a>

## UImageSequenceTimecodeUtils::SetTimecodeInfo

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Private/ImageSequenceTimecodeUtils.cpp, строка 9 · function

```
void UImageSequenceTimecodeUtils::SetTimecodeInfo(const FTimecode & InTimecode,const FFrameRate & InFrameRate,UImgMediaSource * InImageSequence)
```

AST · строки 9–16

```
11 Если (ensure(IsValid(InImageSequence)))
13   Записывает в InImageSequence->StartTimecode значение InTimecode
14   Записывает в InImageSequence->FrameRateOverride значение InFrameRate
```

<a id="sym-854717"></a>

## UImageSequenceTimecodeUtils::SetTimecodeInfoString

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Private/ImageSequenceTimecodeUtils.cpp, строка 18 · function

```
void UImageSequenceTimecodeUtils::SetTimecodeInfoString(const FString & InTimecode,const FString & InFrameRate,UImgMediaSource * InImageSequence)
```

AST · строки 18–27

```
20 Если (ensure(IsValid(InImageSequence)))
22   Записывает в InImageSequence->StartTimecode значение ParseTimecode(InTimecode)
24   Объявляет — double TimecodeRate = FCString::Atod(*InFrameRate);
25   Записывает в InImageSequence->FrameRateOverride значение ConvertFrameRate(TimecodeRate)
```

<a id="sym-854718"></a>

## UImageSequenceTimecodeUtils::GetTimecode

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Private/ImageSequenceTimecodeUtils.cpp, строка 29 · function

```
FTimecode UImageSequenceTimecodeUtils::GetTimecode(UImgMediaSource * InImageSequence)
```

AST · строки 29–36

```
31 Если (ensure(IsValid(InImageSequence)))
33   Возвращает InImageSequence->StartTimecode
35 Возвращает FTimecode()
```

<a id="sym-854719"></a>

## UImageSequenceTimecodeUtils::GetFrameRate

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Private/ImageSequenceTimecodeUtils.cpp, строка 38 · function

```
FFrameRate UImageSequenceTimecodeUtils::GetFrameRate(UImgMediaSource * InImageSequence)
```

AST · строки 38–45

```
40 Если (ensure(IsValid(InImageSequence)))
42   Возвращает InImageSequence->FrameRateOverride
44 Возвращает FFrameRate()
```

<a id="sym-854720"></a>

## UImageSequenceTimecodeUtils::GetTimecodeString

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Private/ImageSequenceTimecodeUtils.cpp, строка 47 · function

```
FString UImageSequenceTimecodeUtils::GetTimecodeString(UImgMediaSource * InImageSequence)
```

AST · строки 47–54

```
49 Если (ensure(IsValid(InImageSequence)))
51   Возвращает InImageSequence->StartTimecode.ToString()
53 Возвращает FString()
```

<a id="sym-854721"></a>

## UImageSequenceTimecodeUtils::GetFrameRateString

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Private/ImageSequenceTimecodeUtils.cpp, строка 56 · function

```
FString UImageSequenceTimecodeUtils::GetFrameRateString(UImgMediaSource * InImageSequence)
```

AST · строки 56–63

```
58 Если (ensure(IsValid(InImageSequence)))
60   Возвращает FString::SanitizeFloat(InImageSequence->FrameRateOverride.AsDecimal())
62 Возвращает FString()
```

<a id="sym-854722"></a>

## UImageSequenceTimecodeUtils::IsValidTimecodeInfo

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Private/ImageSequenceTimecodeUtils.cpp, строка 65 · function

```
bool UImageSequenceTimecodeUtils::IsValidTimecodeInfo(const FTimecode & InTimecode,const FFrameRate & InTimecodeRate)
```

AST · строки 65–68

```
67 Возвращает IsValidTimecode(InTimecode) && IsValidFrameRate(InTimecodeRate)
```

<a id="sym-854723"></a>

## UImageSequenceTimecodeUtils::IsValidTimecode

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Private/ImageSequenceTimecodeUtils.cpp, строка 70 · function

```
bool UImageSequenceTimecodeUtils::IsValidTimecode(const FTimecode & InTimecode)
```

AST · строки 70–73

```
72 Возвращает InTimecode.IsValid() && InTimecode != FTimecode()
```

<a id="sym-854724"></a>

## UImageSequenceTimecodeUtils::IsValidFrameRate

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Private/ImageSequenceTimecodeUtils.cpp, строка 75 · function

```
bool UImageSequenceTimecodeUtils::IsValidFrameRate(const FFrameRate & InTimecodeRate)
```

AST · строки 75–78

```
77 Возвращает InTimecodeRate.IsValid() && InTimecodeRate != FFrameRate() && InTimecodeRate.Numerator > 0
```

<a id="sym-854725"></a>

## ParseTimecode

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Private/ParseTakeUtils.cpp, строка 8 · function

```
FTimecode ParseTimecode(const FString & InTimecodeString)
```

AST · строки 8–45

```
10 Объявляет — TArray<FString> ParsedStringArray;
11 Вызывает InTimecodeString.ParseIntoArray(ParsedStringArray, TEXT(":"))
13 Если (ParsedStringArray.Num() != 4 && ParsedStringArray.Num() != 3)
15   Возвращает FTimecode(0, 0, 0, 0, false)
18 Объявляет — int32 Hours = FCString::Atoi(*ParsedStringArray[0]);
19 Объявляет — int32 Minutes = FCString::Atoi(*ParsedStringArray[1]);
21 Объявляет — int32 Seconds = 0;
22 Объявляет — int32 Frames = 0;
23 Объявляет — bool bIsFrameDrop = ParsedStringArray[2].Contains(TEXT(";"));
24 Если (bIsFrameDrop)
27   Объявляет — TArray<FString> SecondsAndFrames;
28   Вызывает ParsedStringArray[2].ParseIntoArray(SecondsAndFrames, TEXT(";"))
30   Если (SecondsAndFrames.Num() != 2)
32     Возвращает FTimecode(0, 0, 0, 0, false)
35   Записывает в Seconds значение FCString::Atoi(*SecondsAndFrames[0])
36   Записывает в Frames значение FCString::Atoi(*SecondsAndFrames[1])
38 Иначе
40   Записывает в Seconds значение FCString::Atoi(*ParsedStringArray[2])
41   Записывает в Frames значение FCString::Atoi(*ParsedStringArray[3])
44 Возвращает FTimecode(Hours, Minutes, Seconds, Frames, bIsFrameDrop)
```

<a id="sym-854726"></a>

## ConvertFrameRate

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Private/ParseTakeUtils.cpp, строка 47 · function

```
FFrameRate ConvertFrameRate(double InFrameRate)
```

AST · строки 47–51

```
49 Возвращает FFrameRate(FMath::CeilToInt(InFrameRate) * 1000, FMath::IsNearlyZero(FMath::Fractional(InFrameRate)) ? 1000 : 1001)
```

<a id="sym-854727"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Private/SoundWaveTimecodeUtils.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSoundWaveTimecodeUtils,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-854728"></a>

## USoundWaveTimecodeUtils::SetTimecodeInfo

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Private/SoundWaveTimecodeUtils.cpp, строка 12 · function

```
void USoundWaveTimecodeUtils::SetTimecodeInfo(const FTimecode & InTimecode,const FFrameRate & InFrameRate,USoundWave * OutSoundWave)
```

AST · строки 12–38

```
14 Если (!ensure(IsValid(OutSoundWave)))
16   Вызывает UE_LOGF(LogSoundWaveTimecodeUtils, Error, "[%ls] Sound wave pointer is invalid", ANSI_TO_TCHAR(__FUNCTION__))
17   Завершает вызов без значения
21 Вызывает check(InFrameRate != FFrameRate())
23 Объявляет — const float SampleRate = OutSoundWave->GetSampleRateForCurrentPlatform();
24 Вызывает check(SampleRate > 0.0f)
26 Ветка препроцессора — #if WITH_EDITORONLY_DATA
27   Объявляет — FSoundWaveTimecodeInfo SoundWaveTimecodeInfo;
28   Записывает в SoundWaveTimecodeInfo.NumSamplesPerSecond значение SampleRate
29   Записывает в SoundWaveTimecodeInfo.TimecodeRate значение InFrameRate
30   Записывает в SoundWaveTimecodeInfo.NumSamplesSinceMidnight значение InTimecode.ToTimespan(InFrameRate).GetTotalSeconds() * SoundWaveTimecodeInfo.NumSamplesPerSecond
31   Записывает в SoundWaveTimecodeInfo.bTimecodeIsDropFrame значение InTimecode.bDropFrameFormat
32   Вызывает OutSoundWave->SetTimecodeInfo(SoundWaveTimecodeInfo)
33   Ветка препроцессора — #else
35     Вызывает check(false)
36     Вызывает UE_LOGF(LogSoundWaveTimecodeUtils, Error, "Function %ls is not supported in non-editor targets", ANSI_TO_TCHAR(__FUNCTION__))
```

<a id="sym-854729"></a>

## USoundWaveTimecodeUtils::GetTimecode

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Private/SoundWaveTimecodeUtils.cpp, строка 40 · function

```
FTimecode USoundWaveTimecodeUtils::GetTimecode(const USoundWave * InSoundWave)
```

AST · строки 40–76

```
42 Если (!ensure(IsValid(InSoundWave)))
44   Вызывает UE_LOGF(LogSoundWaveTimecodeUtils, Error, "[%ls] Sound wave pointer is invalid", ANSI_TO_TCHAR(__FUNCTION__))
45   Возвращает {}
48 Объявляет — TOptional<FSoundWaveTimecodeInfo> SoundWaveTimecodeInfo;
50 Ветка препроцессора — #if WITH_EDITORONLY_DATA
51   Записывает в SoundWaveTimecodeInfo значение InSoundWave->GetTimecodeInfo()
52   Ветка препроцессора — #else
54     Вызывает check(false)
55     Вызывает UE_LOGF(LogSoundWaveTimecodeUtils, Error, "Function %ls is not supported in non-editor targets", ANSI_TO_TCHAR(__FUNCTION__))
58 Если (!SoundWaveTimecodeInfo)
60   Возвращает {}
64 Вызывает check(SoundWaveTimecodeInfo->TimecodeRate != FFrameRate())
67 Вызывает check(SoundWaveTimecodeInfo->NumSamplesPerSecond > 0)
69 Объявляет — constexpr bool bRollover = true;
70 Объявляет — FTimecode Timecode(SoundWaveTimecodeInfo->GetNumSecondsSinceMidnight(), SoundWaveTimecodeInfo->TimecodeRate, SoundWaveTimecodeInfo->bTimecodeIsDropFrame, bRollover);
75 Возвращает Timecode
```

<a id="sym-854730"></a>

## USoundWaveTimecodeUtils::GetFrameRate

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Private/SoundWaveTimecodeUtils.cpp, строка 78 · function

```
FFrameRate USoundWaveTimecodeUtils::GetFrameRate(const USoundWave * InSoundWave)
```

AST · строки 78–102

```
80 Если (!ensure(IsValid(InSoundWave)))
82   Вызывает UE_LOGF(LogSoundWaveTimecodeUtils, Error, "[%ls] Sound wave pointer is invalid", ANSI_TO_TCHAR(__FUNCTION__))
83   Возвращает {}
86 Объявляет — TOptional<FSoundWaveTimecodeInfo> SoundWaveTimecodeInfo;
88 Ветка препроцессора — #if WITH_EDITORONLY_DATA
89   Записывает в SoundWaveTimecodeInfo значение InSoundWave->GetTimecodeInfo()
90   Ветка препроцессора — #else
92     Вызывает check(false)
93     Вызывает UE_LOGF(LogSoundWaveTimecodeUtils, Error, "Function %ls is not supported in non-editor targets", ANSI_TO_TCHAR(__FUNCTION__))
96 Если (!SoundWaveTimecodeInfo)
98   Возвращает {}
101 Возвращает SoundWaveTimecodeInfo->TimecodeRate
```

<a id="sym-854731"></a>

## USoundWaveTimecodeUtils::HasTimecode

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Private/SoundWaveTimecodeUtils.cpp, строка 104 · function

```
bool USoundWaveTimecodeUtils::HasTimecode(const USoundWave * InSoundWave)
```

AST · строки 104–138

```
106 Если (!ensure(IsValid(InSoundWave)))
108   Вызывает UE_LOGF(LogSoundWaveTimecodeUtils, Error, "[%ls] Sound wave pointer is invalid", ANSI_TO_TCHAR(__FUNCTION__))
109   Возвращает false
112 Объявляет — TOptional<FSoundWaveTimecodeInfo> SoundWaveTimecodeInfo;
114 Ветка препроцессора — #if WITH_EDITORONLY_DATA
115   Записывает в SoundWaveTimecodeInfo значение InSoundWave->GetTimecodeInfo()
116   Ветка препроцессора — #else
118     Вызывает check(false)
119     Вызывает UE_LOGF(LogSoundWaveTimecodeUtils, Error, "Function %ls is not supported in non-editor targets", ANSI_TO_TCHAR(__FUNCTION__))
122 Если (!SoundWaveTimecodeInfo)
124   Возвращает false
127 Если (!SoundWaveTimecodeInfo->TimecodeRate.IsValid() || SoundWaveTimecodeInfo->TimecodeRate.Numerator <= 0 || SoundWaveTimecodeInfo->TimecodeRate == FFrameRate())
129   Возвращает false
132 Если (SoundWaveTimecodeInfo->NumSamplesPerSecond == 0)
134   Возвращает false
137 Возвращает true
```

<a id="sym-854732"></a>

## USoundWaveTimecodeUtils::HasTimecodeRate

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Private/SoundWaveTimecodeUtils.cpp, строка 140 · function

```
bool USoundWaveTimecodeUtils::HasTimecodeRate(const USoundWave * InSoundWave)
```

AST · строки 140–169

```
142 Если (!ensure(IsValid(InSoundWave)))
144   Вызывает UE_LOGF(LogSoundWaveTimecodeUtils, Error, "[%ls] Sound wave pointer is invalid", ANSI_TO_TCHAR(__FUNCTION__))
145   Возвращает false
148 Объявляет — TOptional<FSoundWaveTimecodeInfo> SoundWaveTimecodeInfo;
150 Ветка препроцессора — #if WITH_EDITORONLY_DATA
151   Записывает в SoundWaveTimecodeInfo значение InSoundWave->GetTimecodeInfo()
152   Ветка препроцессора — #else
154     Вызывает check(false)
155     Вызывает UE_LOGF(LogSoundWaveTimecodeUtils, Error, "Function %ls is not supported in non-editor targets", ANSI_TO_TCHAR(__FUNCTION__))
158 Если (!SoundWaveTimecodeInfo)
160   Возвращает false
163 Если (!SoundWaveTimecodeInfo->TimecodeRate.IsValid() || SoundWaveTimecodeInfo->TimecodeRate.Numerator <= 0 || SoundWaveTimecodeInfo->TimecodeRate == FFrameRate())
165   Возвращает false
168 Возвращает true
```

<a id="sym-854733"></a>

## UE::CaptureData::GetRegexPattern

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Private/TakeDirectoryUtils.cpp, строка 15 · function

```
FRegexPattern UE::CaptureData::GetRegexPattern()
```

AST · строки 15–18

```
17 Возвращает FRegexPattern(TEXT("^(.*?)(\\d+)\\.(\\w+)$"))
```

<a id="sym-854734"></a>

## UE::CaptureData::ExtractInfoFromFileName

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Private/TakeDirectoryUtils.cpp, строка 20 · function

```
bool UE::CaptureData::ExtractInfoFromFileName(const FRegexPattern & InPattern,const FString & InFileName,FString & OutPrefix,FString & OutDigits,FString & OutExtension)
```

AST · строки 20–34

```
22 Объявляет — FRegexMatcher Matcher(InPattern, InFileName);
24 Если (Matcher.FindNext())
26   Записывает в OutPrefix значение Matcher.GetCaptureGroup(1)
27   Записывает в OutDigits значение Matcher.GetCaptureGroup(2)
28   Записывает в OutExtension значение Matcher.GetCaptureGroup(3)
30   Возвращает true
33 Возвращает false
```

<a id="sym-854735"></a>

## UE::CaptureData::GetFileFormat

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Private/TakeDirectoryUtils.cpp, строка 36 · function

```
FString UE::CaptureData::GetFileFormat(const FRegexPattern & InPattern,const FString & InFileName)
```

AST · строки 36–47

```
38 Объявляет — FString Prefix;
39 Объявляет — FString Digits;
40 Объявляет — FString Extension;
41 Если (ExtractInfoFromFileName(InPattern, InFileName, Prefix, Digits, Extension))
43   Возвращает FString::Format(TEXT("{0}%0{1}d.{2}"), { Prefix, FString::FromInt(Digits.Len()), Extension })
46 Возвращает FString()
```

<a id="sym-854736"></a>

## UE::CaptureData::GetFileNameFormat

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Private/TakeDirectoryUtils.cpp, строка 49 · function

```
FString UE::CaptureData::GetFileNameFormat(const FString & InDirectory)
```

AST · строки 49–75

```
51 Объявляет — IFileManager& FileManager = IFileManager::Get();
52 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::Get().LoadModuleChecked<IImageWrapperModule>(TEXT("ImageWrapper"));
54 Объявляет — FString FileName;
55 Вызывает FileManager.IterateDirectory(*InDirectory, [&FileName, &ImageWrapperModule](const TCHAR* InFilenameOrDirectory, bool bInIsDirectory) { if (bInIsDirectory) { return true; } FString Extension = FPaths::GetExtension(InFilenameOrDirectory, false); if (ImageWrapperModule.GetImageFormatFromExtension(*Extension) != EImageFormat::Invalid) { // Found the correct extension and return false to exit the iteration FileName = FPaths::GetCleanFilename(InFilenameOrDirectory); return false; } return true; })
74 Возвращает GetFileFormat(GetRegexPattern(), FileName)
```

<a id="sym-854737"></a>

## UE::CaptureData::GetFileNameFormat::__anondd9d4c040102

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Private/TakeDirectoryUtils.cpp, строка 56 · function

```
UE::CaptureData::GetFileNameFormat::__anondd9d4c040102(const TCHAR* InFilenameOrDirectory, bool bInIsDirectory)
```

Лямбда AST · строки 56–72

```
55 Захват лямбды — [&FileName, &ImageWrapperModule]
57 Если (bInIsDirectory)
59   Возвращает true
62 Объявляет — FString Extension = FPaths::GetExtension(InFilenameOrDirectory, false);
63 Если (ImageWrapperModule.GetImageFormatFromExtension(*Extension) != EImageFormat::Invalid)
66   Записывает в FileName значение FPaths::GetCleanFilename(InFilenameOrDirectory)
68   Возвращает false
71 Возвращает true
```

<a id="sym-854738"></a>

## UE::CaptureData::GetImageSequenceFilesFromPath

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Private/TakeDirectoryUtils.cpp, строка 77 · function

```
TArray<FString> UE::CaptureData::GetImageSequenceFilesFromPath(const FString & InFullSequencePath,bool bInShouldSort)
```

AST · строки 77–120

```
79 Объявляет — TArray<FString> ImageFiles;
81 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(TEXT("ImageWrapper"));
82 Объявляет — IFileManager& FileManager = IFileManager::Get();
84 Объявляет — bool bIterateResult = FileManager.IterateDirectory(*InFullSequencePath, [&ImageFiles, &ImageWrapperModule](const TCHAR* InFilenameOrDirectory, bool bInIsDirectory) { if (!bInIsDirectory) { EImageFormat Format = ImageWrapperModule.GetImageFormatFromExtension(*FPaths::GetExtension(InFilenameOrDirectory)); if (Format != EImageFormat::Invalid) { ImageFiles.Add(InFilenameOrDirectory); } } return true; });
99 Если (bInShouldSort)
101   Объявляет — FRegexPattern Pattern = GetRegexPattern();
103   Вызывает ImageFiles.Sort([&Pattern](const FString& InLeft, const FString& InRight) { FString Dummy; FString LeftDigits, RightDigits; bool bSuccess = ExtractInfoFromFileName(Pattern, InLeft, Dummy, LeftDigits, Dummy); bSuccess = bSuccess && ExtractInfoFromFileName(Pattern, InRight, Dummy, RightDigits, Dummy); if (bSuccess) { return FCString::Atoi(*LeftDigits) < FCString::Atoi(*RightDigits); } return InLeft < InRight; })
119 Возвращает ImageFiles
```

<a id="sym-854739"></a>

## UE::CaptureData::GetImageSequenceFilesFromPath::__anondd9d4c040202

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Private/TakeDirectoryUtils.cpp, строка 86 · function

```
UE::CaptureData::GetImageSequenceFilesFromPath::__anondd9d4c040202(const TCHAR* InFilenameOrDirectory, bool bInIsDirectory)
```

Лямбда AST · строки 86–97

```
85 Захват лямбды — [&ImageFiles, &ImageWrapperModule]
87 Если (!bInIsDirectory)
89   Объявляет — EImageFormat Format = ImageWrapperModule.GetImageFormatFromExtension(*FPaths::GetExtension(InFilenameOrDirectory));
90   Если (Format != EImageFormat::Invalid)
92     Вызывает ImageFiles.Add(InFilenameOrDirectory)
96 Возвращает true
```

<a id="sym-854740"></a>

## UE::CaptureData::GetImageSequenceFilesFromPath::__anondd9d4c040302

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Private/TakeDirectoryUtils.cpp, строка 104 · function

```
UE::CaptureData::GetImageSequenceFilesFromPath::__anondd9d4c040302(const FString& InLeft, const FString& InRight)
```

Лямбда AST · строки 104–116

```
103 Захват лямбды — [&Pattern]
105 Объявляет — FString Dummy;
106 Объявляет — FString LeftDigits, RightDigits;
107 Объявляет — bool bSuccess = ExtractInfoFromFileName(Pattern, InLeft, Dummy, LeftDigits, Dummy);
108 Записывает в bSuccess значение bSuccess && ExtractInfoFromFileName(Pattern, InRight, Dummy, RightDigits, Dummy)
110 Если (bSuccess)
112   Возвращает FCString::Atoi(*LeftDigits) < FCString::Atoi(*RightDigits)
115 Возвращает InLeft < InRight
```

<a id="sym-854741"></a>

## UE::CaptureData::GetImageDimensionsFromPath

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Private/TakeDirectoryUtils.cpp, строка 122 · function

```
bool UE::CaptureData::GetImageDimensionsFromPath(const FString & InImagePath,FIntPoint & OutDimensions)
```

AST · строки 122–140

```
124 Объявляет — TArray<uint8> RawFileData;
125 Если (FFileHelper::LoadFileToArray(RawFileData, *InImagePath))
127   Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(TEXT("ImageWrapper"));
128   Объявляет — EImageFormat ImageFormat = ImageWrapperModule.DetectImageFormat(RawFileData.GetData(), RawFileData.Num());
129   Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(ImageFormat);
131   Если (ImageWrapper.IsValid() && ImageWrapper->SetCompressed(RawFileData.GetData(), RawFileData.Num()))
133     Записывает в OutDimensions.X значение ImageWrapper->GetWidth()
134     Записывает в OutDimensions.Y значение ImageWrapper->GetHeight()
135     Возвращает true
139 Возвращает false
```

<a id="sym-854742"></a>

## UImageSequenceTimecodeUtils::SetTimecodeInfo

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Public/ImageSequenceTimecodeUtils.h, строка 24 · prototype

```
UE_API void UImageSequenceTimecodeUtils::SetTimecodeInfo(const FTimecode & InTimecode,const FFrameRate & InFrameRate,UImgMediaSource * InImageSequence)
```

[Разбор связанной реализации](symbols-0855.md#sym-854716)

<a id="sym-854743"></a>

## UImageSequenceTimecodeUtils::SetTimecodeInfoString

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Public/ImageSequenceTimecodeUtils.h, строка 27 · prototype

```
UE_API void UImageSequenceTimecodeUtils::SetTimecodeInfoString(const FString & InTimecode,const FString & InFrameRate,UImgMediaSource * InImageSequence)
```

[Разбор связанной реализации](symbols-0855.md#sym-854717)

<a id="sym-854744"></a>

## UImageSequenceTimecodeUtils::GetTimecode

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Public/ImageSequenceTimecodeUtils.h, строка 30 · prototype

```
UE_API FTimecode UImageSequenceTimecodeUtils::GetTimecode(UImgMediaSource * InImageSequence)
```

[Разбор связанной реализации](symbols-0855.md#sym-854718)

<a id="sym-854745"></a>

## UImageSequenceTimecodeUtils::GetFrameRate

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Public/ImageSequenceTimecodeUtils.h, строка 33 · prototype

```
UE_API FFrameRate UImageSequenceTimecodeUtils::GetFrameRate(UImgMediaSource * InImageSequence)
```

[Разбор связанной реализации](symbols-0855.md#sym-854719)

<a id="sym-854746"></a>

## UImageSequenceTimecodeUtils::GetTimecodeString

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Public/ImageSequenceTimecodeUtils.h, строка 36 · prototype

```
UE_API FString UImageSequenceTimecodeUtils::GetTimecodeString(UImgMediaSource * InImageSequence)
```

[Разбор связанной реализации](symbols-0855.md#sym-854720)

<a id="sym-854747"></a>

## UImageSequenceTimecodeUtils::GetFrameRateString

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Public/ImageSequenceTimecodeUtils.h, строка 39 · prototype

```
UE_API FString UImageSequenceTimecodeUtils::GetFrameRateString(UImgMediaSource * InImageSequence)
```

[Разбор связанной реализации](symbols-0855.md#sym-854721)

<a id="sym-854748"></a>

## UImageSequenceTimecodeUtils::IsValidTimecodeInfo

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Public/ImageSequenceTimecodeUtils.h, строка 41 · prototype

```
UE_API bool UImageSequenceTimecodeUtils::IsValidTimecodeInfo(const FTimecode & InTimecode,const FFrameRate & InTimecodeRate)
```

[Разбор связанной реализации](symbols-0855.md#sym-854722)

<a id="sym-854749"></a>

## UImageSequenceTimecodeUtils::IsValidTimecode

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Public/ImageSequenceTimecodeUtils.h, строка 42 · prototype

```
UE_API bool UImageSequenceTimecodeUtils::IsValidTimecode(const FTimecode & InTimecode)
```

[Разбор связанной реализации](symbols-0855.md#sym-854723)

<a id="sym-854750"></a>

## UImageSequenceTimecodeUtils::IsValidFrameRate

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Public/ImageSequenceTimecodeUtils.h, строка 43 · prototype

```
UE_API bool UImageSequenceTimecodeUtils::IsValidFrameRate(const FFrameRate & InTimecodeRate)
```

[Разбор связанной реализации](symbols-0855.md#sym-854724)

<a id="sym-854751"></a>

## ParseTimecode

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Public/ParseTakeUtils.h, строка 10 · prototype

```
FTimecode ParseTimecode(const FString & InTimecodeString)
```

[Разбор связанной реализации](symbols-0855.md#sym-854725)

<a id="sym-854752"></a>

## ConvertFrameRate

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Public/ParseTakeUtils.h, строка 11 · prototype

```
FFrameRate ConvertFrameRate(double InFrameRate)
```

[Разбор связанной реализации](symbols-0855.md#sym-854726)

<a id="sym-854753"></a>

## USoundWaveTimecodeUtils::SetTimecodeInfo

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Public/SoundWaveTimecodeUtils.h, строка 22 · prototype

```
UE_API void USoundWaveTimecodeUtils::SetTimecodeInfo(const FTimecode & InTimecode,const FFrameRate & InFrameRate,USoundWave * OutSoundWave)
```

[Разбор связанной реализации](symbols-0855.md#sym-854728)

<a id="sym-854754"></a>

## USoundWaveTimecodeUtils::GetTimecode

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Public/SoundWaveTimecodeUtils.h, строка 25 · prototype

```
UE_API FTimecode USoundWaveTimecodeUtils::GetTimecode(const USoundWave * InSoundWave)
```

[Разбор связанной реализации](symbols-0855.md#sym-854729)

<a id="sym-854755"></a>

## USoundWaveTimecodeUtils::GetFrameRate

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Public/SoundWaveTimecodeUtils.h, строка 28 · prototype

```
UE_API FFrameRate USoundWaveTimecodeUtils::GetFrameRate(const USoundWave * InSoundWave)
```

[Разбор связанной реализации](symbols-0855.md#sym-854730)

<a id="sym-854756"></a>

## USoundWaveTimecodeUtils::HasTimecode

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Public/SoundWaveTimecodeUtils.h, строка 31 · prototype

```
UE_API bool USoundWaveTimecodeUtils::HasTimecode(const USoundWave * InSoundWave)
```

[Разбор связанной реализации](symbols-0855.md#sym-854731)

<a id="sym-854757"></a>

## USoundWaveTimecodeUtils::HasTimecodeRate

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Public/SoundWaveTimecodeUtils.h, строка 34 · prototype

```
UE_API bool USoundWaveTimecodeUtils::HasTimecodeRate(const USoundWave * InSoundWave)
```

[Разбор связанной реализации](symbols-0855.md#sym-854732)

<a id="sym-854758"></a>

## UE::CaptureData::GetRegexPattern

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Public/TakeDirectoryUtils.h, строка 13 · prototype

```
UE_API FRegexPattern UE::CaptureData::GetRegexPattern()
```

[Разбор связанной реализации](symbols-0855.md#sym-854733)

<a id="sym-854759"></a>

## UE::CaptureData::ExtractInfoFromFileName

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Public/TakeDirectoryUtils.h, строка 14 · prototype

```
UE_API bool UE::CaptureData::ExtractInfoFromFileName(const FRegexPattern & InPattern,const FString & InFileName,FString & OutPrefix,FString & OutDigits,FString & OutExtension)
```

[Разбор связанной реализации](symbols-0855.md#sym-854734)

<a id="sym-854760"></a>

## UE::CaptureData::GetFileFormat

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Public/TakeDirectoryUtils.h, строка 16 · prototype

```
UE_API FString UE::CaptureData::GetFileFormat(const FRegexPattern & InPattern,const FString & InFileName)
```

[Разбор связанной реализации](symbols-0855.md#sym-854735)

<a id="sym-854761"></a>

## UE::CaptureData::GetFileNameFormat

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Public/TakeDirectoryUtils.h, строка 17 · prototype

```
UE_API FString UE::CaptureData::GetFileNameFormat(const FString & InDirectory)
```

[Разбор связанной реализации](symbols-0855.md#sym-854736)

<a id="sym-854762"></a>

## UE::CaptureData::GetImageSequenceFilesFromPath

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Public/TakeDirectoryUtils.h, строка 19 · prototype

```
UE_API TArray<FString> UE::CaptureData::GetImageSequenceFilesFromPath(const FString & InFullSequencePath,bool bInShouldSort=true)
```

[Разбор связанной реализации](symbols-0855.md#sym-854738)

<a id="sym-854763"></a>

## UE::CaptureData::GetImageDimensionsFromPath

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/Public/TakeDirectoryUtils.h, строка 20 · prototype

```
UE_API bool UE::CaptureData::GetImageDimensionsFromPath(const FString & InImagePath,FIntPoint & OutDimensions)
```

[Разбор связанной реализации](symbols-0855.md#sym-854741)

<a id="sym-854764"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/CaptureManagerEditorModule.cpp, строка 19 · function

```
IMPLEMENT_MODULE(FCaptureManagerEditorModule,CaptureManagerEditor)
```

Границы Ctags · строки 19–31

```
23 Вызывает IModularFeatures::Get().RegisterModularFeature(ILiveLinkHubApplicationModeFactory::ModularFeatureName, this)
24 Вызывает UThumbnailManager::Get().RegisterCustomRenderer(UTakeVirtualAsset::StaticClass(), UTakeThumbnailRenderer::StaticClass())
26 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
27 Вызывает PropertyEditorModule.RegisterCustomClassLayout( UIngestJobSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FIngestJobSettingsCustomization::MakeInstance) )
```

<a id="sym-854765"></a>

## FCaptureManagerEditorModule::ShutdownModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/CaptureManagerEditorModule.cpp, строка 33 · function

```
void FCaptureManagerEditorModule::ShutdownModule()
```

AST · строки 33–42

```
35 Если (UObjectInitialized())
37   Вызывает UThumbnailManager::Get().UnregisterCustomRenderer(UTakeThumbnailRenderer::StaticClass())
39   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
40   Вызывает PropertyEditorModule.UnregisterCustomClassLayout(UIngestJobSettings::StaticClass()->GetFName())
```

<a id="sym-854766"></a>

## FCaptureManagerEditorModule::CreateLiveLinkHubAppMode

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/CaptureManagerEditorModule.cpp, строка 45 · function

```
TSharedRef<FLiveLinkHubApplicationMode> FCaptureManagerEditorModule::CreateLiveLinkHubAppMode(TSharedPtr<FLiveLinkHubApplicationBase> InApp)
```

AST · строки 45–48

```
47 Возвращает MakeShared<FLiveLinkHubCaptureManagerMode>(InApp)
```

<a id="sym-854767"></a>

## UE::CaptureManager::FIngestJob::FIngestJob

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJob.cpp, строка 8 · function

```
UE::CaptureManager::FIngestJob::FIngestJob(FGuid InCaptureDeviceId,FTakeId InTakeId,FTakeMetadata InTakeMetadata,EIngestCapability_ProcessConfig InPipelineConfig,FSettings InSettings)
```

AST · строки 8–22

```
14 Инициализирует — : JobGuid(FGuid::NewGuid()), CaptureDeviceId(InCaptureDeviceId), TakeId(InTakeId), TakeMetadata(MoveTemp(InTakeMetadata)), PipelineConfig(InPipelineConfig), Settings(MoveTemp(InSettings))
21 Пустое тело функции.
```

<a id="sym-854768"></a>

## UE::CaptureManager::FIngestJob::GetGuid

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJob.cpp, строка 24 · function

```
const FGuid & UE::CaptureManager::FIngestJob::GetGuid() const
```

Границы Ctags · строки 24–27

```
26 Возвращает JobGuid
```

<a id="sym-854769"></a>

## UE::CaptureManager::FIngestJob::GetCaptureDeviceId

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJob.cpp, строка 29 · function

```
FGuid UE::CaptureManager::FIngestJob::GetCaptureDeviceId() const
```

AST · строки 29–32

```
31 Возвращает CaptureDeviceId
```

<a id="sym-854770"></a>

## UE::CaptureManager::FIngestJob::GetTakeId

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJob.cpp, строка 34 · function

```
FTakeId UE::CaptureManager::FIngestJob::GetTakeId() const
```

AST · строки 34–37

```
36 Возвращает TakeId
```

<a id="sym-854771"></a>

## UE::CaptureManager::FIngestJob::GetTakeMetadata

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJob.cpp, строка 39 · function

```
const FTakeMetadata & UE::CaptureManager::FIngestJob::GetTakeMetadata() const
```

Границы Ctags · строки 39–42

```
41 Возвращает TakeMetadata
```

<a id="sym-854772"></a>

## UE::CaptureManager::FIngestJob::GetProcessingState

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJob.cpp, строка 44 · function

```
FIngestJob::FProcessingState UE::CaptureManager::FIngestJob::GetProcessingState() const
```

AST · строки 44–48

```
46 Объявляет — FScopeLock ScopeLock(&CriticalSection);
47 Возвращает ProcessingState
```

<a id="sym-854773"></a>

## UE::CaptureManager::FIngestJob::GetProgress

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJob.cpp, строка 50 · function

```
double UE::CaptureManager::FIngestJob::GetProgress() const
```

AST · строки 50–53

```
52 Возвращает Progress
```

<a id="sym-854774"></a>

## UE::CaptureManager::FIngestJob::GetSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJob.cpp, строка 55 · function

```
const FIngestJob::FSettings & UE::CaptureManager::FIngestJob::GetSettings() const
```

Границы Ctags · строки 55–59

```
57 Объявляет — FScopeLock ScopeLock(&CriticalSection);
58 Возвращает Settings
```

<a id="sym-854775"></a>

## UE::CaptureManager::FIngestJob::GetPipelineConfig

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJob.cpp, строка 61 · function

```
EIngestCapability_ProcessConfig UE::CaptureManager::FIngestJob::GetPipelineConfig() const
```

AST · строки 61–64

```
63 Возвращает PipelineConfig
```

<a id="sym-854776"></a>

## UE::CaptureManager::FIngestJob::SetProcessingState

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJob.cpp, строка 66 · function

```
void UE::CaptureManager::FIngestJob::SetProcessingState(FIngestJob::FProcessingState InProcessingState)
```

AST · строки 66–70

```
68 Объявляет — FScopeLock ScopeLock(&CriticalSection);
69 Записывает в ProcessingState значение MoveTemp(InProcessingState)
```

<a id="sym-854777"></a>

## UE::CaptureManager::FIngestJob::SetProgress

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJob.cpp, строка 72 · function

```
void UE::CaptureManager::FIngestJob::SetProgress(const double InProgress)
```

Выполняет присваивание Progress из InProgress. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–75

```
74 Записывает в Progress значение InProgress
```

<a id="sym-854778"></a>

## UE::CaptureManager::FIngestJob::SetSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJob.cpp, строка 77 · function

```
void UE::CaptureManager::FIngestJob::SetSettings(FSettings InSettings)
```

AST · строки 77–81

```
79 Объявляет — FScopeLock ScopeLock(&CriticalSection);
80 Записывает в Settings значение MoveTemp(InSettings)
```

<a id="sym-854779"></a>

## UE::CaptureManager::FIngestJob::FIngestJob

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJob.h, строка 53 · prototype

```
UE::CaptureManager::FIngestJob::FIngestJob(FGuid InCaptureDeviceId,FTakeId InTakeId,FTakeMetadata InTakeMetadata,EIngestCapability_ProcessConfig InPipelineConfig,FSettings InSettings)
```

[Разбор связанной реализации](symbols-0855.md#sym-854767)

<a id="sym-854780"></a>

## UE::CaptureManager::FIngestJob::GetGuid

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJob.h, строка 61 · prototype

```
const FGuid & UE::CaptureManager::FIngestJob::GetGuid() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854768)

<a id="sym-854781"></a>

## UE::CaptureManager::FIngestJob::GetCaptureDeviceId

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJob.h, строка 62 · prototype

```
FGuid UE::CaptureManager::FIngestJob::GetCaptureDeviceId() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854769)

<a id="sym-854782"></a>

## UE::CaptureManager::FIngestJob::GetTakeId

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJob.h, строка 63 · prototype

```
FTakeId UE::CaptureManager::FIngestJob::GetTakeId() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854770)

<a id="sym-854783"></a>

## UE::CaptureManager::FIngestJob::GetTakeMetadata

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJob.h, строка 64 · prototype

```
const FTakeMetadata & UE::CaptureManager::FIngestJob::GetTakeMetadata() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854771)

<a id="sym-854784"></a>

## UE::CaptureManager::FIngestJob::GetPipelineConfig

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJob.h, строка 65 · prototype

```
EIngestCapability_ProcessConfig UE::CaptureManager::FIngestJob::GetPipelineConfig() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854775)

<a id="sym-854785"></a>

## UE::CaptureManager::FIngestJob::GetSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJob.h, строка 66 · prototype

```
const FSettings & UE::CaptureManager::FIngestJob::GetSettings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-854786"></a>

## UE::CaptureManager::FIngestJob::GetProcessingState

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJob.h, строка 67 · prototype

```
FProcessingState UE::CaptureManager::FIngestJob::GetProcessingState() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854772)

<a id="sym-854787"></a>

## UE::CaptureManager::FIngestJob::GetProgress

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJob.h, строка 68 · prototype

```
double UE::CaptureManager::FIngestJob::GetProgress() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854773)

<a id="sym-854788"></a>

## UE::CaptureManager::FIngestJob::SetSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJob.h, строка 70 · prototype

```
void UE::CaptureManager::FIngestJob::SetSettings(FSettings Settings)
```

[Разбор связанной реализации](symbols-0855.md#sym-854778)

<a id="sym-854789"></a>

## UE::CaptureManager::FIngestJob::SetProcessingState

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJob.h, строка 71 · prototype

```
void UE::CaptureManager::FIngestJob::SetProcessingState(FProcessingState ProcessingState)
```

Реализация для этой записи пока не установлена.

<a id="sym-854790"></a>

## UE::CaptureManager::FIngestJob::SetProgress

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJob.h, строка 72 · prototype

```
void UE::CaptureManager::FIngestJob::SetProgress(double Progress)
```

[Разбор связанной реализации](symbols-0855.md#sym-854777)

<a id="sym-854791"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCaptureManagerIngestJobExecutor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-854792"></a>

## UE::CaptureManager::ConvertImagePixelFormat

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.cpp, строка 29 · function

```
ECaptureManagerPixelFormat UE::CaptureManager::ConvertImagePixelFormat(::EImagePixelFormat InImagePixelFormat)
```

AST · строки 29–39

```
31 Выбор ветви — switch (InImagePixelFormat)
33   Ветка ::EImagePixelFormat::U8_Mono
34     Возвращает ECaptureManagerPixelFormat::U8_Mono
35   Ветка ::EImagePixelFormat::U8_BGRA
36   Ветка default
37     Возвращает ECaptureManagerPixelFormat::U8_BGRA
```

<a id="sym-854793"></a>

## UE::CaptureManager::ConvertImageRotation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.cpp, строка 41 · function

```
ECaptureManagerRotation UE::CaptureManager::ConvertImageRotation(::EImageRotation InImageRotation)
```

AST · строки 41–55

```
43 Выбор ветви — switch (InImageRotation)
45   Ветка ::EImageRotation::CW_90
46     Возвращает ECaptureManagerRotation::CW_90
47   Ветка ::EImageRotation::CW_180
48     Возвращает ECaptureManagerRotation::CW_180
49   Ветка ::EImageRotation::CW_270
50     Возвращает ECaptureManagerRotation::CW_270
51   Ветка ::EImageRotation::None
52   Ветка default
53     Возвращает ECaptureManagerRotation::None
```

<a id="sym-854794"></a>

## UE::CaptureManager::FIngestJobExecutor::Create

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.cpp, строка 57 · function

```
TSharedRef<FIngestJobExecutor> UE::CaptureManager::FIngestJobExecutor::Create(FString InExecutorName,TSharedRef<FIngestJobQueue> InProcessingQueue,FOnComplete InOnComplete,FJobProcessingStateChanged InJobProcessingStateChanged)
```

AST · строки 57–71

```
64 Возвращает MakeShared<FIngestJobExecutor>( FPrivateToken(), MoveTemp(InExecutorName), MoveTemp(InProcessingQueue), MoveTemp(InOnComplete), MoveTemp(InJobProcessingStateChanged) )
```

<a id="sym-854795"></a>

## UE::CaptureManager::FIngestJobExecutor::FIngestJobExecutor

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.cpp, строка 73 · function

```
UE::CaptureManager::FIngestJobExecutor::FIngestJobExecutor(FPrivateToken InPrivateToken,FString InExecutorName,TSharedRef<FIngestJobQueue> InProcessingQueue,FOnComplete InOnComplete,FJobProcessingStateChanged InJobProcessingStateChanged)
```

AST · строки 73–88

```
79 Инициализирует — : ExecutorName(MoveTemp(InExecutorName)), ProcessingQueue(MoveTemp(InProcessingQueue)), Complete(MoveTemp(InOnComplete)), JobProcessingStateChanged(MoveTemp(InJobProcessingStateChanged)), bIsRunning(false), bStopRequested(false), Thread(TUniquePtr<FRunnableThread>(FRunnableThread::Create(this, *ExecutorName)))
87 Пустое тело функции.
```

<a id="sym-854796"></a>

## UE::CaptureManager::FIngestJobExecutor::~FIngestJobExecutor

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.cpp, строка 90 · function

```
UE::CaptureManager::FIngestJobExecutor::~FIngestJobExecutor()
```

AST · строки 90–96

```
92 Если (Thread)
94   Вызывает Thread->Kill(true)
```

<a id="sym-854797"></a>

## UE::CaptureManager::FIngestJobExecutor::Init

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.cpp, строка 98 · function

```
bool UE::CaptureManager::FIngestJobExecutor::Init()
```

AST · строки 98–102

```
100 Записывает в bIsRunning значение true
101 Возвращает true
```

<a id="sym-854798"></a>

## UE::CaptureManager::FIngestJobExecutor::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.cpp, строка 104 · function

```
uint32 UE::CaptureManager::FIngestJobExecutor::Run()
```

AST · строки 104–169

```
106 Цикл с условием — while (!bStopRequested)
108   Объявляет — TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>();
109   Объявляет — TFuture<void> Future = Promise->GetFuture();
111   Объявляет — TSharedPtr<FIngestJob> Job = ProcessingQueue->ClaimFirstPending(FIngestJob::EProcessingState::Running);
113   Если (Job)
115     Объявляет — FIngestJob::EProcessingState State = Job->GetProcessingState().State;
116     Вызывает check(State != FIngestJob::EProcessingState::Pending)
117     Вызывает JobProcessingStateChanged.ExecuteIfBound(Job->GetGuid(), State)
119     Объявляет — FScopeLock Lock(&CriticalSection);
129     Объявляет — TUniquePtr<FIngestJobExecutor::FRunIngestContext> RunIngestContext = RunIngest(Job.ToSharedRef(), Promise);
132     Если (RunIngestContext)
134       Записывает в RunIngestProcessContext значение MoveTemp(RunIngestContext)
138       Если (bStopRequested && !Future.IsReady() && RunIngestProcessContext)
140         Вызывает ILiveLinkDeviceCapability_Ingest::Execute_CancelIngestProcess(RunIngestProcessContext->Device.Get(), RunIngestProcessContext->ProcessHandle.Get())
144   Иначе
147     Вызывает Promise->SetValue()
148     Записывает в bStopRequested значение true
151   Вызывает Future.Wait()
154   Объявляет — FScopeLock Lock(&CriticalSection);
156   Если (RunIngestProcessContext)
158     Записывает в RunIngestProcessContext значение nullptr
162   Если (!bStopRequested)
164     Вызывает FPlatformProcess::Sleep(1.0)
168 Возвращает 0
```

<a id="sym-854799"></a>

## UE::CaptureManager::FIngestJobExecutor::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.cpp, строка 171 · function

```
void UE::CaptureManager::FIngestJobExecutor::Stop()
```

AST · строки 171–181

```
173 Записывает в bStopRequested значение true
175 Объявляет — FScopeLock Lock(&CriticalSection);
177 Если (RunIngestProcessContext.IsValid())
179   Вызывает ILiveLinkDeviceCapability_Ingest::Execute_CancelIngestProcess(RunIngestProcessContext->Device.Get(), RunIngestProcessContext->ProcessHandle.Get())
```

<a id="sym-854800"></a>

## UE::CaptureManager::FIngestJobExecutor::CancelForDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.cpp, строка 183 · function

```
void UE::CaptureManager::FIngestJobExecutor::CancelForDevice(const FGuid & InDeviceId)
```

AST · строки 183–191

```
185 Объявляет — FScopeLock Lock(&CriticalSection);
187 Если (RunIngestProcessContext.IsValid() && RunIngestProcessContext->Device.IsValid() && RunIngestProcessContext->Device->GetDeviceId() == InDeviceId)
189   Вызывает ILiveLinkDeviceCapability_Ingest::Execute_CancelIngestProcess(RunIngestProcessContext->Device.Get(), RunIngestProcessContext->ProcessHandle.Get())
```

<a id="sym-854801"></a>

## UE::CaptureManager::FIngestJobExecutor::Exit

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.cpp, строка 193 · function

```
void UE::CaptureManager::FIngestJobExecutor::Exit()
```

AST · строки 193–197

```
195 Записывает в bIsRunning значение false
196 Вызывает Complete.ExecuteIfBound()
```

<a id="sym-854802"></a>

## UE::CaptureManager::FIngestJobExecutor::RunIngest

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.cpp, строка 199 · function

```
TUniquePtr<FIngestJobExecutor::FRunIngestContext> UE::CaptureManager::FIngestJobExecutor::RunIngest(TSharedRef<FIngestJob> InJob,TSharedRef<TPromise<void>> InPromise)
```

AST · строки 199–371

```
201 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FIngestJobExecutor_RunIngest)
203 Если (!GEditor)
205   Объявляет — FText Message = LOCTEXT("IngestProcessStateMessage_GeditorUnavailable", "Ingest failed, GEditor unavailble");
206   Вызывает UE_LOGF( LogCaptureManagerIngestJobExecutor, Error, "[%ls] %ls", *ExecutorName, *Message.ToString() )
213   Вызывает InJob->SetProcessingState(FIngestJob::FProcessingState{ FIngestJob::EProcessingState::Aborted, MoveTemp(Message) })
214   Вызывает InPromise->SetValue()
215   Возвращает nullptr
218 Объявляет — ULiveLinkDeviceSubsystem* DeviceSubsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>();
219 Вызывает check(DeviceSubsystem)
221 Объявляет — const TObjectPtr<ULiveLinkDevice>* DevicePtr = DeviceSubsystem->GetDeviceMap().Find(InJob->GetCaptureDeviceId());
223 Если (!DevicePtr)
225   Объявляет — FText Message = LOCTEXT("IngestProcessStateMessage_DeviceDoesNotExist", "Ingest failed, Capture Device does not exist");
226   Вызывает UE_LOGF( LogCaptureManagerIngestJobExecutor, Error, "[%ls] %ls", *ExecutorName, *Message.ToString() )
233   Вызывает InJob->SetProcessingState(FIngestJob::FProcessingState{ FIngestJob::EProcessingState::Aborted, MoveTemp(Message) })
234   Вызывает InPromise->SetValue()
235   Возвращает nullptr
238 Объявляет — TObjectPtr<ULiveLinkDevice> Device = *DevicePtr;
239 Вызывает check(Device)
240 Объявляет — const FText DeviceName = Device->GetDisplayName();
242 Объявляет — UIngestCapability_Options* IngestOptions = NewObject<UIngestCapability_Options>();
245 Объявляет — UNamingTokensEngineSubsystem* NamingTokensSubsystem = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>();
246 Вызывает check(NamingTokensSubsystem)
248 Вызывает NamingTokensSubsystem->SetCacheEnabled(false)
250 Объявляет — FNamingTokenFilterArgs GeneralNamingTokenArgs;
251 Объявляет — const TObjectPtr<const UCaptureManagerGeneralTokens> Tokens = GetDefault<UCaptureManagerSettings>()->GetGeneralNamingTokens();
252 Вызывает check(Tokens)
254 Вызывает GeneralNamingTokenArgs.AdditionalNamespacesToInclude.Add(Tokens->GetNamespace())
255 Записывает в GeneralNamingTokenArgs.bNativeOnly значение true
257 Объявляет — const FIngestJob::FSettings Settings = InJob->GetSettings();
259 Вызывает check(!Settings.UploadHostName.IsEmpty())
261 Объявляет — FStringFormatNamedArguments GeneralArgs;
263 Объявляет — using namespace UE::CaptureManager;
264 Вызывает GeneralArgs.Add(Tokens->GetToken(FString(GeneralTokens::IdKey)).Name, InJob->GetTakeMetadata().UniqueId)
265 Вызывает GeneralArgs.Add(Tokens->GetToken(FString(GeneralTokens::DeviceKey)).Name, DeviceName.ToString())
266 Вызывает GeneralArgs.Add(Tokens->GetToken(FString(GeneralTokens::SlateKey)).Name, InJob->GetTakeMetadata().Slate)
267 Вызывает GeneralArgs.Add(Tokens->GetToken(FString(GeneralTokens::TakeKey)).Name, InJob->GetTakeMetadata().TakeNumber)
270 Объявляет — FString WorkingDirectory = FString::Format(*Settings.WorkingDirectory, GeneralArgs);
271 Объявляет — FNamingTokenResultData WorkingDirectoryResult = NamingTokensSubsystem->EvaluateTokenString(WorkingDirectory, GeneralNamingTokenArgs);
272 Записывает в IngestOptions->WorkingDirectory значение WorkingDirectoryResult.EvaluatedText.ToString()
274 Объявляет — FString DownloadDirectory = FString::Format(*Settings.DownloadFolder, GeneralArgs);
275 Объявляет — FNamingTokenResultData DownloadDirectoryResult = NamingTokensSubsystem->EvaluateTokenString(DownloadDirectory, GeneralNamingTokenArgs);
276 Записывает в IngestOptions->DownloadDirectory значение DownloadDirectoryResult.EvaluatedText.ToString()
278 Объявляет — FString FileNamePrefix = FString::Format(*Settings.VideoSettings.FileNamePrefix, GeneralArgs);
279 Объявляет — FNamingTokenResultData VideoPrefixResult = NamingTokensSubsystem->EvaluateTokenString(FileNamePrefix, GeneralNamingTokenArgs);
280 Объявляет — FIngestCapability_VideoOptions VideoOptions;
281 Записывает в VideoOptions.FileNamePrefix значение VideoPrefixResult.EvaluatedText.ToString()
282 Записывает в VideoOptions.Format значение StaticEnum<EOutputImageFormat>()->GetDisplayNameTextByValue(static_cast<std::underlying_type_t<EOutputImageFormat>>(Settings.VideoSettings.Format)).ToString()
283 Записывает в VideoOptions.PixelFormat значение ConvertImagePixelFormat(Settings.VideoSettings.ImagePixelFormat)
284 Записывает в VideoOptions.Rotation значение ConvertImageRotation(Settings.VideoSettings.ImageRotation)
285 Записывает в IngestOptions->Video значение VideoOptions
287 Объявляет — FString AudioPrefix = FString::Format(*Settings.AudioSettings.FileNamePrefix, GeneralArgs);
288 Объявляет — FNamingTokenResultData AudioPrefixResult = NamingTokensSubsystem->EvaluateTokenString(AudioPrefix, GeneralNamingTokenArgs);
289 Объявляет — FIngestCapability_AudioOptions AudioOptions;
290 Записывает в AudioOptions.FileNamePrefix значение AudioPrefixResult.EvaluatedText.ToString()
291 Записывает в AudioOptions.Format значение StaticEnum<EAudioFormat>()->GetDisplayNameTextByValue(static_cast<std::underlying_type_t<EAudioFormat>>(Settings.AudioSettings.Format)).ToString()
292 Записывает в IngestOptions->Audio значение AudioOptions
294 Записывает в IngestOptions->UploadHostName значение Settings.UploadHostName
296 Если (!Device->Implements<ULiveLinkDeviceCapability_Ingest>())
298   Объявляет — FText Message = FText::Format(LOCTEXT("IngestProcessStateMessage_DeviceDoesNotSupportIngestCapability", "Ingest failed, Capture Device {0} does not support the ingest capability"), FText::FromString(Device->GetName()));
299   Вызывает UE_LOGF( LogCaptureManagerIngestJobExecutor, Error, "[%ls] %ls", *ExecutorName, *Message.ToString() )
306   Вызывает InJob->SetProcessingState(FIngestJob::FProcessingState{FIngestJob::EProcessingState::Aborted, MoveTemp(Message)})
307   Вызывает InPromise->SetValue()
308   Возвращает nullptr
311 Объявляет — FIngestProcessFinishReporter ProcessFinished = FIngestProcessFinishReporter::Type::CreateLambda( [This = AsShared(), Promise = InPromise, Job = InJob](const UIngestCapability_ProcessHandle* InProcessHandle, TValueOrError<void, FIngestCapability_Error> IngestError) mutable { FIngestJob::EProcessingState ProcessingState; FText Message; bool bIsDone = InProcessHandle->IsDone(); if (IngestError.HasError()) { ProcessingState = FIngestJob::EProcessingState::Aborted; Message = FText::Format(LOCTEXT("IngestProcessStateMessage_Aborted", "Ingest failed : {0} (Error code : {1})"), FText::FromString(IngestError.GetError().GetMessage()), FText::AsNumber(IngestError.GetError().GetCode())); UE_LOGF(LogCaptureManagerIngestJobExecutor, Error, "[%ls] %ls", *This->ExecutorName, *Message.ToString()); bIsDone = true; } else if (bIsDone) { ProcessingState = FIngestJob::EProcessingState::Complete; Job->SetProgress(1.0); Message = LOCTEXT("IngestProcessStateMessage_Complete", "Success"); } else { ProcessingState = FIngestJob::EProcessingState::Running; Message = LOCTEXT("IngestProcessStateMessage_Running", "Running..."); } Job->SetProcessingState(FIngestJob::FProcessingState{ ProcessingState, MoveTemp(Message) }); This->JobProcessingStateChanged.ExecuteIfBound(Job->GetGuid(), ProcessingState); if (bIsDone) { Promise->SetValue(); } } );
348 Объявляет — FIngestProcessProgressReporter ProgressReporter = FIngestProcessProgressReporter::Type::CreateLambda( [Job = InJob, LastProgress = 0.0](const UIngestCapability_ProcessHandle* InProcessHandle, const double Progress) mutable { // A little sanity check that we're receiving updates in the expected order. check(Progress >= LastProgress); LastProgress = Progress; Job->SetProgress(Progress); } );
359 Объявляет — TStrongObjectPtr<UIngestCapability_ProcessHandle> ProcessHandle( ILiveLinkDeviceCapability_Ingest::Execute_CreateIngestProcess(Device, InJob->GetTakeId(), InJob->GetPipelineConfig()));
362 Записывает в ProcessHandle->OnProcessFinishReporter() значение MoveTemp(ProcessFinished)
363 Записывает в ProcessHandle->OnProcessProgressReporter() значение MoveTemp(ProgressReporter)
365 Вызывает ILiveLinkDeviceCapability_Ingest::Execute_RunIngestProcess(Device, ProcessHandle.Get(), IngestOptions)
367 Объявляет — TUniquePtr<FRunIngestContext> Context = MakeUnique<FRunIngestContext>();
368 Записывает в Context->Device значение TStrongObjectPtr<ULiveLinkDevice>(Device)
369 Записывает в Context->ProcessHandle значение MoveTemp(ProcessHandle)
370 Возвращает Context
```

<a id="sym-854803"></a>

## UE::CaptureManager::FIngestJobExecutor::RunIngest::__anondd27e41a0102

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.cpp, строка 313 · function

```
UE::CaptureManager::FIngestJobExecutor::RunIngest::__anondd27e41a0102(const UIngestCapability_ProcessHandle* InProcessHandle, TValueOrError<void, FIngestCapability_Error> IngestError)
```

Лямбда AST · строки 313–345

```
312 Захват лямбды — [This = AsShared(), Promise = InPromise, Job = InJob]
314 Объявляет — FIngestJob::EProcessingState ProcessingState;
315 Объявляет — FText Message;
317 Объявляет — bool bIsDone = InProcessHandle->IsDone();
319 Если (IngestError.HasError())
321   Записывает в ProcessingState значение FIngestJob::EProcessingState::Aborted
322   Записывает в Message значение FText::Format(LOCTEXT("IngestProcessStateMessage_Aborted", "Ingest failed : {0} (Error code : {1})"), FText::FromString(IngestError.GetError().GetMessage()), FText::AsNumber(IngestError.GetError().GetCode()))
323   Вызывает UE_LOGF(LogCaptureManagerIngestJobExecutor, Error, "[%ls] %ls", *This->ExecutorName, *Message.ToString())
324   Записывает в bIsDone значение true
326 Иначе
326   Если (bIsDone)
328     Записывает в ProcessingState значение FIngestJob::EProcessingState::Complete
329     Вызывает Job->SetProgress(1.0)
330     Записывает в Message значение LOCTEXT("IngestProcessStateMessage_Complete", "Success")
332   Иначе
334     Записывает в ProcessingState значение FIngestJob::EProcessingState::Running
335     Записывает в Message значение LOCTEXT("IngestProcessStateMessage_Running", "Running...")
338 Вызывает Job->SetProcessingState(FIngestJob::FProcessingState{ ProcessingState, MoveTemp(Message) })
339 Вызывает This->JobProcessingStateChanged.ExecuteIfBound(Job->GetGuid(), ProcessingState)
341 Если (bIsDone)
343   Вызывает Promise->SetValue()
```

<a id="sym-854804"></a>

## UE::CaptureManager::FIngestJobExecutor::RunIngest::__anondd27e41a0202

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.cpp, строка 350 · function

```
UE::CaptureManager::FIngestJobExecutor::RunIngest::__anondd27e41a0202(const UIngestCapability_ProcessHandle* InProcessHandle, const double Progress)
```

Лямбда AST · строки 350–356

```
349 Захват лямбды — [Job = InJob, LastProgress = 0.0]
352 Вызывает check(Progress >= LastProgress)
353 Записывает в LastProgress значение Progress
355 Вызывает Job->SetProgress(Progress)
```

<a id="sym-854805"></a>

## UE::CaptureManager::FIngestJobExecutor::FPrivateToken::FPrivateToken

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.h, строка 16 · prototype

```
UE::CaptureManager::FIngestJobExecutor::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-854806"></a>

## UE::CaptureManager::FIngestJobExecutor::DECLARE_DELEGATE

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.h, строка 19 · prototype

```
UE::CaptureManager::FIngestJobExecutor::DECLARE_DELEGATE(FOnComplete)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnComplete). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-854807"></a>

## UE::CaptureManager::FIngestJobExecutor::DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.h, строка 20 · prototype

```
UE::CaptureManager::FIngestJobExecutor::DECLARE_DELEGATE_TwoParams(FJobProcessingStateChanged,FGuid,FIngestJob::EProcessingState)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FJobProcessingStateChanged,FGuid,FIngestJob::EProcessingState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-854808"></a>

## UE::CaptureManager::FIngestJobExecutor::Create

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.h, строка 22 · prototype

```
TSharedRef<FIngestJobExecutor> UE::CaptureManager::FIngestJobExecutor::Create(FString InExecutorName,TSharedRef<FIngestJobQueue> InProcessingQueue,FOnComplete InOnComplete,FJobProcessingStateChanged InJobProcessingStateChanged)
```

[Разбор связанной реализации](symbols-0855.md#sym-854794)

<a id="sym-854809"></a>

## UE::CaptureManager::FIngestJobExecutor::FIngestJobExecutor

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.h, строка 29 · prototype

```
UE::CaptureManager::FIngestJobExecutor::FIngestJobExecutor(FPrivateToken InPrivateToken,FString InExecutorName,TSharedRef<FIngestJobQueue> InProcessingQueue,FOnComplete InOnComplete,FJobProcessingStateChanged InJobProcessingStateChanged)
```

[Разбор связанной реализации](symbols-0855.md#sym-854795)

<a id="sym-854810"></a>

## UE::CaptureManager::FIngestJobExecutor::~FIngestJobExecutor

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.h, строка 37 · prototype

```
UE::CaptureManager::FIngestJobExecutor::~FIngestJobExecutor()
```

[Разбор связанной реализации](symbols-0855.md#sym-854796)

<a id="sym-854811"></a>

## UE::CaptureManager::FIngestJobExecutor::FIngestJobExecutor

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.h, строка 39 · prototype

```
UE::CaptureManager::FIngestJobExecutor::FIngestJobExecutor(const FIngestJobExecutor &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-854812"></a>

## UE::CaptureManager::FIngestJobExecutor::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.h, строка 40 · prototype

```
FIngestJobExecutor & UE::CaptureManager::FIngestJobExecutor::operator =(const FIngestJobExecutor &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-854813"></a>

## UE::CaptureManager::FIngestJobExecutor::FIngestJobExecutor

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.h, строка 42 · prototype

```
UE::CaptureManager::FIngestJobExecutor::FIngestJobExecutor(FIngestJobExecutor &&)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-854814"></a>

## UE::CaptureManager::FIngestJobExecutor::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.h, строка 43 · prototype

```
FIngestJobExecutor UE::CaptureManager::FIngestJobExecutor::operator =(FIngestJobExecutor &&)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-854815"></a>

## UE::CaptureManager::FIngestJobExecutor::Init

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.h, строка 45 · prototype

```
bool UE::CaptureManager::FIngestJobExecutor::Init()
```

[Разбор связанной реализации](symbols-0855.md#sym-854797)

<a id="sym-854816"></a>

## UE::CaptureManager::FIngestJobExecutor::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.h, строка 46 · prototype

```
uint32 UE::CaptureManager::FIngestJobExecutor::Run()
```

[Разбор связанной реализации](symbols-0855.md#sym-854798)

<a id="sym-854817"></a>

## UE::CaptureManager::FIngestJobExecutor::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.h, строка 47 · prototype

```
void UE::CaptureManager::FIngestJobExecutor::Stop()
```

[Разбор связанной реализации](symbols-0855.md#sym-854799)

<a id="sym-854818"></a>

## UE::CaptureManager::FIngestJobExecutor::Exit

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.h, строка 48 · prototype

```
void UE::CaptureManager::FIngestJobExecutor::Exit()
```

[Разбор связанной реализации](symbols-0855.md#sym-854801)

<a id="sym-854819"></a>

## UE::CaptureManager::FIngestJobExecutor::CancelForDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.h, строка 50 · prototype

```
void UE::CaptureManager::FIngestJobExecutor::CancelForDevice(const FGuid & InDeviceId)
```

[Разбор связанной реализации](symbols-0855.md#sym-854800)

<a id="sym-854820"></a>

## UE::CaptureManager::FIngestJobExecutor::RunIngest

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobExecutor.h, строка 59 · prototype

```
TUniquePtr<FIngestJobExecutor::FRunIngestContext> UE::CaptureManager::FIngestJobExecutor::RunIngest(TSharedRef<FIngestJob> InJob,TSharedRef<TPromise<void>> InPromise)
```

[Разбор связанной реализации](symbols-0855.md#sym-854802)

<a id="sym-854821"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCaptureManagerIngestJobProcessor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-854822"></a>

## UE::CaptureManager::Private::StopUnrealEndpointConnections

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.cpp, строка 18 · function

```
void UE::CaptureManager::Private::StopUnrealEndpointConnections()
```

AST · строки 18–58

```
20 Объявляет — FCaptureManagerUnrealEndpointModule* EndpointModule = FModuleManager::GetModulePtr<FCaptureManagerUnrealEndpointModule>("CaptureManagerUnrealEndpoint");
22 Если (!EndpointModule)
24   Завершает вызов без значения
27 Объявляет — TOptional<TSharedRef<FUnrealEndpointManager>> MaybeUnrealEndpointManager = EndpointModule->GetEndpointManagerIfValid();
28 Если (!MaybeUnrealEndpointManager.IsSet())
30   Завершает вызов без значения
33 Объявляет — TSharedRef<FUnrealEndpointManager> UnrealEndpointManager = MaybeUnrealEndpointManager.GetValue();
34 Объявляет — const TArray<TWeakPtr<FUnrealEndpoint>> WeakEndpoints = UnrealEndpointManager->GetEndpoints();
36 Перебор — for (const TWeakPtr<FUnrealEndpoint>& WeakEndpoint : WeakEndpoints)
38   Если (const TSharedPtr<FUnrealEndpoint> Endpoint = WeakEndpoint.Pin())
40     Вызывает Endpoint->StopConnection()
45 Перебор — for (const TWeakPtr<FUnrealEndpoint>& WeakEndpoint : WeakEndpoints)
47   Если (const TSharedPtr<FUnrealEndpoint> Endpoint = WeakEndpoint.Pin())
49     Объявляет — const bool bIsStopped = Endpoint->WaitForConnectionState(FUnrealEndpoint::EConnectionState::Disconnected, 3'000);
51     Если (!bIsStopped)
53       Объявляет — FString EndpointInfoString = UnrealEndpointInfoToString(Endpoint->GetInfo());
54       Вызывает UE_LOGF(LogCaptureManagerIngestJobProcessor, Warning, "Failed to stop unreal endpoint: %ls", *EndpointInfoString)
```

<a id="sym-854823"></a>

## UE::CaptureManager::FIngestJobProcessor::MakeInstance

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.cpp, строка 61 · function

```
TSharedRef<FIngestJobProcessor> UE::CaptureManager::FIngestJobProcessor::MakeInstance(int32 NumExecutors)
```

AST · строки 61–64

```
63 Возвращает MakeShared<FIngestJobProcessor>(FPrivateToken(), NumExecutors)
```

<a id="sym-854824"></a>

## UE::CaptureManager::FIngestJobProcessor::FIngestJobProcessor

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.cpp, строка 66 · function

```
UE::CaptureManager::FIngestJobProcessor::FIngestJobProcessor(FPrivateToken PrivateToken,int32 InNumExecutors)
```

AST · строки 66–70

```
66 Инициализирует — : NumExecutors(InNumExecutors), ProcessingQueue(MakeShared<FIngestJobQueue>())
69 Пустое тело функции.
```

<a id="sym-854825"></a>

## UE::CaptureManager::FIngestJobProcessor::~FIngestJobProcessor

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.cpp, строка 72 · prototype

```
UE::CaptureManager::FIngestJobProcessor::~FIngestJobProcessor()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-854826"></a>

## UE::CaptureManager::FIngestJobProcessor::StartProcessing

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.cpp, строка 74 · function

```
void UE::CaptureManager::FIngestJobProcessor::StartProcessing()
```

AST · строки 74–131

```
76 Объявляет — using namespace UE::CaptureManager::Private;
78 Если (IsProcessing())
80   Завершает вызов без значения
83 Вызывает check(NumExecutorsRunning == 0)
84 Записывает в bStopRequested значение false
87 Объявляет — FScopeLock Lock(&CriticalSection);
88 Вызывает Executors.Empty()
91 Вызывает ProcessingStateChanged.ExecuteIfBound(EProcessingState::Processing)
93 Цикл — for (int32 NumExecutor = 0; NumExecutor < NumExecutors; ++NumExecutor)
95   Объявляет — FIngestJobExecutor::FOnComplete OnComplete = FIngestJobExecutor::FOnComplete::CreateLambda( [this]() { if (--NumExecutorsRunning == 0) { // No more executors running, processing is complete. // Stop all unreal endpoints which have been started. Block until this is complete StopUnrealEndpointConnections(); ProcessingStateChanged.ExecuteIfBound(EProcessingState::NotProcessing); } } );
110   Объявляет — FIngestJobExecutor::FJobProcessingStateChanged OnJobProcessingStateChanged = FIngestJobExecutor::FJobProcessingStateChanged::CreateLambda( [this](const FGuid JobGuid, const FIngestJob::EProcessingState ProcessingState) { JobProcessingStateChanged.ExecuteIfBound(JobGuid, ProcessingState); } );
117   Операция — ++NumExecutorsRunning
120   Объявляет — FScopeLock Lock(&CriticalSection);
121   Вызывает Executors.Emplace( FIngestJobExecutor::Create( FString::Printf(TEXT("Ingest Executor %d"), NumExecutor + 1), ProcessingQueue, MoveTemp(OnComplete), MoveTemp(OnJobProcessingStateChanged) ) )
```

<a id="sym-854827"></a>

## UE::CaptureManager::FIngestJobProcessor::StartProcessing::__anonf8b683ab0102

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.cpp, строка 97 · function

```
UE::CaptureManager::FIngestJobProcessor::StartProcessing::__anonf8b683ab0102()
```

Лямбда AST · строки 97–107

```
96 Захват лямбды — [this]
98 Если (--NumExecutorsRunning == 0)
103   Вызывает StopUnrealEndpointConnections()
105   Вызывает ProcessingStateChanged.ExecuteIfBound(EProcessingState::NotProcessing)
```

<a id="sym-854828"></a>

## UE::CaptureManager::FIngestJobProcessor::StartProcessing::__anonf8b683ab0202

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.cpp, строка 112 · function

```
UE::CaptureManager::FIngestJobProcessor::StartProcessing::__anonf8b683ab0202(const FGuid JobGuid, const FIngestJob::EProcessingState ProcessingState)
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [this]
113 Вызывает JobProcessingStateChanged.ExecuteIfBound(JobGuid, ProcessingState)
```

<a id="sym-854829"></a>

## UE::CaptureManager::FIngestJobProcessor::StopProcessing

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.cpp, строка 133 · function

```
void UE::CaptureManager::FIngestJobProcessor::StopProcessing()
```

AST · строки 133–150

```
135 Если (!IsProcessing())
137   Завершает вызов без значения
140 Записывает в bStopRequested значение true
142 Объявляет — FScopeLock Lock(&CriticalSection);
144 Перебор — for (const TSharedRef<FIngestJobExecutor>& Executor : Executors)
146   Вызывает Executor->Stop()
```

<a id="sym-854830"></a>

## UE::CaptureManager::FIngestJobProcessor::IsProcessing

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.cpp, строка 152 · function

```
bool UE::CaptureManager::FIngestJobProcessor::IsProcessing() const
```

Результат определяет оператор > для левого операнда NumExecutorsRunning и правого операнда 0.

AST · строки 152–155

```
154 Возвращает NumExecutorsRunning > 0
```

<a id="sym-854831"></a>

## UE::CaptureManager::FIngestJobProcessor::IsStopping

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.cpp, строка 157 · function

```
bool UE::CaptureManager::FIngestJobProcessor::IsStopping() const
```

AST · строки 157–160

```
159 Возвращает bStopRequested && IsProcessing()
```

<a id="sym-854832"></a>

## UE::CaptureManager::FIngestJobProcessor::AddJobs

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.cpp, строка 162 · function

```
int32 UE::CaptureManager::FIngestJobProcessor::AddJobs(TArray<TSharedRef<FIngestJob>> InIngestJobs)
```

AST · строки 162–169

```
164 Объявляет — TArray<TSharedRef<FIngestJob>> AddedJobs = ProcessingQueue->AddJobs(MoveTemp(InIngestJobs));
165 Объявляет — const int32 NumJobsAdded = AddedJobs.Num();
166 Вызывает JobsAdded.ExecuteIfBound(MoveTemp(AddedJobs))
168 Возвращает NumJobsAdded
```

<a id="sym-854833"></a>

## UE::CaptureManager::FIngestJobProcessor::SetJobSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.cpp, строка 171 · function

```
bool UE::CaptureManager::FIngestJobProcessor::SetJobSettings(const FGuid & JobGuid,FIngestJob::FSettings InSettings)
```

AST · строки 171–174

```
173 Возвращает ProcessingQueue->SetJobSettings(JobGuid, MoveTemp(InSettings))
```

<a id="sym-854834"></a>

## UE::CaptureManager::FIngestJobProcessor::CountQueuedDeviceJobs

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.cpp, строка 176 · function

```
uint32 UE::CaptureManager::FIngestJobProcessor::CountQueuedDeviceJobs(const FGuid InDeviceId,const uint32 InJobsToCountFlags)
```

Возвращает результат ProcessingQueue->CountQueuedDeviceJobs с аргументами InDeviceId, InJobsToCountFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает ProcessingQueue->CountQueuedDeviceJobs(InDeviceId, InJobsToCountFlags)
```

<a id="sym-854835"></a>

## UE::CaptureManager::FIngestJobProcessor::RemoveJobsForDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.cpp, строка 181 · function

```
int32 UE::CaptureManager::FIngestJobProcessor::RemoveJobsForDevice(const FGuid InDeviceId)
```

AST · строки 181–191

```
183 Объявляет — TArray<FGuid> JobsGuidsRemoved = ProcessingQueue->RemoveJobsForDevice(InDeviceId);
185 Если (JobsGuidsRemoved.Num() > 0)
187   Вызывает JobsRemoved.ExecuteIfBound(JobsGuidsRemoved)
190 Возвращает JobsGuidsRemoved.Num()
```

<a id="sym-854836"></a>

## UE::CaptureManager::FIngestJobProcessor::StopProcessingForDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.cpp, строка 193 · function

```
void UE::CaptureManager::FIngestJobProcessor::StopProcessingForDevice(const FGuid & InDeviceId)
```

AST · строки 193–206

```
195 Если (!IsProcessing())
197   Завершает вызов без значения
200 Объявляет — FScopeLock Lock(&CriticalSection);
202 Перебор — for (const TSharedRef<FIngestJobExecutor>& Executor : Executors)
204   Вызывает Executor->CancelForDevice(InDeviceId)
```

<a id="sym-854837"></a>

## UE::CaptureManager::FIngestJobProcessor::RemoveJobs

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.cpp, строка 208 · function

```
int32 UE::CaptureManager::FIngestJobProcessor::RemoveJobs(const TArray<FGuid> & JobGuidsToRemove)
```

AST · строки 208–224

```
210 Если (JobGuidsToRemove.IsEmpty())
212   Возвращает 0
215 Объявляет — TArray<FGuid> JobsGuidsRemoved = ProcessingQueue->Remove(JobGuidsToRemove);
216 Вызывает check(JobsGuidsRemoved == JobGuidsToRemove)
218 Если (JobsGuidsRemoved.Num() > 0)
220   Вызывает JobsRemoved.ExecuteIfBound(JobsGuidsRemoved)
223 Возвращает JobsGuidsRemoved.Num()
```

<a id="sym-854838"></a>

## UE::CaptureManager::FIngestJobProcessor::RemoveAllJobs

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.cpp, строка 226 · function

```
int32 UE::CaptureManager::FIngestJobProcessor::RemoveAllJobs()
```

AST · строки 226–237

```
228 Если (IsProcessing())
230   Возвращает 0
233 Объявляет — TArray<FGuid> JobsGuidsRemoved = ProcessingQueue->RemoveAll();
234 Вызывает JobsRemoved.ExecuteIfBound(MoveTemp(JobsGuidsRemoved))
236 Возвращает JobsGuidsRemoved.Num()
```

<a id="sym-854839"></a>

## UE::CaptureManager::FIngestJobProcessor::OnJobsAdded

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.cpp, строка 239 · function

```
FIngestJobProcessor::FJobsAdded & UE::CaptureManager::FIngestJobProcessor::OnJobsAdded()
```

Границы Ctags · строки 239–242

```
241 Возвращает JobsAdded
```

<a id="sym-854840"></a>

## UE::CaptureManager::FIngestJobProcessor::OnJobsRemoved

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.cpp, строка 244 · function

```
FIngestJobProcessor::FJobsRemoved & UE::CaptureManager::FIngestJobProcessor::OnJobsRemoved()
```

Границы Ctags · строки 244–247

```
246 Возвращает JobsRemoved
```

<a id="sym-854841"></a>

## UE::CaptureManager::FIngestJobProcessor::OnJobProcessingStateChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.cpp, строка 249 · function

```
FIngestJobProcessor::FJobProcessingStateChanged & UE::CaptureManager::FIngestJobProcessor::OnJobProcessingStateChanged()
```

Границы Ctags · строки 249–252

```
251 Возвращает JobProcessingStateChanged
```

<a id="sym-854842"></a>

## UE::CaptureManager::FIngestJobProcessor::OnProcessingStateChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.cpp, строка 254 · function

```
FIngestJobProcessor::FProcessingStateChanged & UE::CaptureManager::FIngestJobProcessor::OnProcessingStateChanged()
```

Границы Ctags · строки 254–257

```
256 Возвращает ProcessingStateChanged
```

<a id="sym-854843"></a>

## UE::CaptureManager::FIngestJobProcessor::FPrivateToken::FPrivateToken

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.h, строка 15 · prototype

```
UE::CaptureManager::FIngestJobProcessor::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-854844"></a>

## UE::CaptureManager::FIngestJobProcessor::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.h, строка 23 · prototype

```
UE::CaptureManager::FIngestJobProcessor::DECLARE_DELEGATE_OneParam(FJobsAdded,TArray<TSharedRef<FIngestJob>>)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FJobsAdded,TArray<TSharedRef<FIngestJob>>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-854845"></a>

## UE::CaptureManager::FIngestJobProcessor::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.h, строка 24 · prototype

```
UE::CaptureManager::FIngestJobProcessor::DECLARE_DELEGATE_OneParam(FJobsRemoved,TArray<FGuid>)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FJobsRemoved,TArray<FGuid>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-854846"></a>

## UE::CaptureManager::FIngestJobProcessor::DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.h, строка 25 · prototype

```
UE::CaptureManager::FIngestJobProcessor::DECLARE_DELEGATE_TwoParams(FJobProcessingStateChanged,FGuid,FIngestJob::EProcessingState)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FJobProcessingStateChanged,FGuid,FIngestJob::EProcessingState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-854847"></a>

## UE::CaptureManager::FIngestJobProcessor::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.h, строка 26 · prototype

```
UE::CaptureManager::FIngestJobProcessor::DECLARE_DELEGATE_OneParam(FProcessingStateChanged,EProcessingState)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FProcessingStateChanged,EProcessingState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-854848"></a>

## UE::CaptureManager::FIngestJobProcessor::MakeInstance

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.h, строка 28 · prototype

```
TSharedRef<FIngestJobProcessor> UE::CaptureManager::FIngestJobProcessor::MakeInstance(int32 NumExecutors)
```

[Разбор связанной реализации](symbols-0855.md#sym-854823)

<a id="sym-854849"></a>

## UE::CaptureManager::FIngestJobProcessor::FIngestJobProcessor

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.h, строка 30 · prototype

```
UE::CaptureManager::FIngestJobProcessor::FIngestJobProcessor(FPrivateToken PrivateToken,int32 NumExecutors)
```

[Разбор связанной реализации](symbols-0855.md#sym-854824)

<a id="sym-854850"></a>

## UE::CaptureManager::FIngestJobProcessor::~FIngestJobProcessor

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.h, строка 31 · prototype

```
UE::CaptureManager::FIngestJobProcessor::~FIngestJobProcessor()
```

[Разбор связанной реализации](symbols-0855.md#sym-854825)

<a id="sym-854851"></a>

## UE::CaptureManager::FIngestJobProcessor::AddJobs

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.h, строка 33 · prototype

```
int32 UE::CaptureManager::FIngestJobProcessor::AddJobs(TArray<TSharedRef<FIngestJob>> IngestJobs)
```

[Разбор связанной реализации](symbols-0855.md#sym-854832)

<a id="sym-854852"></a>

## UE::CaptureManager::FIngestJobProcessor::CountQueuedDeviceJobs

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.h, строка 34 · prototype

```
uint32 UE::CaptureManager::FIngestJobProcessor::CountQueuedDeviceJobs(const FGuid InDeviceId,const uint32 InJobsToCountFlags)
```

[Разбор связанной реализации](symbols-0855.md#sym-854834)

<a id="sym-854853"></a>

## UE::CaptureManager::FIngestJobProcessor::RemoveJobsForDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.h, строка 35 · prototype

```
int32 UE::CaptureManager::FIngestJobProcessor::RemoveJobsForDevice(const FGuid InDeviceId)
```

[Разбор связанной реализации](symbols-0855.md#sym-854835)

<a id="sym-854854"></a>

## UE::CaptureManager::FIngestJobProcessor::RemoveJobs

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.h, строка 36 · prototype

```
int32 UE::CaptureManager::FIngestJobProcessor::RemoveJobs(const TArray<FGuid> & JobGuidsToRemove)
```

[Разбор связанной реализации](symbols-0855.md#sym-854837)

<a id="sym-854855"></a>

## UE::CaptureManager::FIngestJobProcessor::RemoveAllJobs

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.h, строка 37 · prototype

```
int32 UE::CaptureManager::FIngestJobProcessor::RemoveAllJobs()
```

[Разбор связанной реализации](symbols-0855.md#sym-854838)

<a id="sym-854856"></a>

## UE::CaptureManager::FIngestJobProcessor::SetJobSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.h, строка 38 · prototype

```
bool UE::CaptureManager::FIngestJobProcessor::SetJobSettings(const FGuid & JobGuid,FIngestJob::FSettings Settings)
```

[Разбор связанной реализации](symbols-0855.md#sym-854833)

<a id="sym-854857"></a>

## UE::CaptureManager::FIngestJobProcessor::StartProcessing

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.h, строка 40 · prototype

```
void UE::CaptureManager::FIngestJobProcessor::StartProcessing()
```

[Разбор связанной реализации](symbols-0855.md#sym-854826)

<a id="sym-854858"></a>

## UE::CaptureManager::FIngestJobProcessor::StopProcessing

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.h, строка 41 · prototype

```
void UE::CaptureManager::FIngestJobProcessor::StopProcessing()
```

[Разбор связанной реализации](symbols-0855.md#sym-854829)

<a id="sym-854859"></a>

## UE::CaptureManager::FIngestJobProcessor::StopProcessingForDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.h, строка 42 · prototype

```
void UE::CaptureManager::FIngestJobProcessor::StopProcessingForDevice(const FGuid & InDeviceId)
```

[Разбор связанной реализации](symbols-0855.md#sym-854836)

<a id="sym-854860"></a>

## UE::CaptureManager::FIngestJobProcessor::IsProcessing

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.h, строка 44 · prototype

```
bool UE::CaptureManager::FIngestJobProcessor::IsProcessing() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854830)

<a id="sym-854861"></a>

## UE::CaptureManager::FIngestJobProcessor::IsStopping

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.h, строка 45 · prototype

```
bool UE::CaptureManager::FIngestJobProcessor::IsStopping() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854831)

<a id="sym-854862"></a>

## UE::CaptureManager::FIngestJobProcessor::OnJobsAdded

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.h, строка 47 · prototype

```
FJobsAdded & UE::CaptureManager::FIngestJobProcessor::OnJobsAdded()
```

[Разбор связанной реализации](symbols-0855.md#sym-854839)

<a id="sym-854863"></a>

## UE::CaptureManager::FIngestJobProcessor::OnJobsRemoved

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.h, строка 48 · prototype

```
FJobsRemoved & UE::CaptureManager::FIngestJobProcessor::OnJobsRemoved()
```

[Разбор связанной реализации](symbols-0855.md#sym-854840)

<a id="sym-854864"></a>

## UE::CaptureManager::FIngestJobProcessor::OnJobProcessingStateChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.h, строка 49 · prototype

```
FJobProcessingStateChanged & UE::CaptureManager::FIngestJobProcessor::OnJobProcessingStateChanged()
```

[Разбор связанной реализации](symbols-0855.md#sym-854841)

<a id="sym-854865"></a>

## UE::CaptureManager::FIngestJobProcessor::OnProcessingStateChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.h, строка 50 · prototype

```
FProcessingStateChanged & UE::CaptureManager::FIngestJobProcessor::OnProcessingStateChanged()
```

[Разбор связанной реализации](symbols-0855.md#sym-854842)

<a id="sym-854866"></a>

## UE::CaptureManager::FIngestJobProcessor::JobCanBeAdded

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobProcessor.h, строка 53 · prototype

```
bool UE::CaptureManager::FIngestJobProcessor::JobCanBeAdded(const FIngestJob & IngestJob) const
```

Реализация для этой записи пока не установлена.

<a id="sym-854867"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobQueue.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCaptureIngestJobQueue,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-854868"></a>

## UE::CaptureManager::FIngestJobQueue::Remove

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobQueue.cpp, строка 12 · function

```
TArray<FGuid> UE::CaptureManager::FIngestJobQueue::Remove(const TArray<FGuid> GuidsToRemove)
```

AST · строки 12–37

```
14 Объявляет — TArray<FGuid> GuidsRemoved;
15 Вызывает GuidsRemoved.Reserve(GuidsToRemove.Num())
17 Объявляет — FScopeLock Lock(&CriticalSection);
19 Перебор — for (const FGuid& GuidToRemove : GuidsToRemove)
21   Объявляет — const int32 NumRemoved = Jobs.RemoveAll( [&GuidToRemove](const TSharedRef<FIngestJob>& Job) { return Job->GetGuid() == GuidToRemove; } );
28   Вызывает check(NumRemoved == 1)
30   Если (NumRemoved > 0)
32     Вызывает GuidsRemoved.Emplace(GuidToRemove)
36 Возвращает GuidsRemoved
```

<a id="sym-854869"></a>

## UE::CaptureManager::FIngestJobQueue::Remove::__anonbc37da900102

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobQueue.cpp, строка 23 · function

```
UE::CaptureManager::FIngestJobQueue::Remove::__anonbc37da900102(const TSharedRef<FIngestJob>& Job)
```

Лямбда AST · строки 23–25

```
22 Захват лямбды — [&GuidToRemove]
24 Возвращает Job->GetGuid() == GuidToRemove
```

<a id="sym-854870"></a>

## UE::CaptureManager::FIngestJobQueue::RemoveAll

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobQueue.cpp, строка 39 · function

```
TArray<FGuid> UE::CaptureManager::FIngestJobQueue::RemoveAll()
```

AST · строки 39–53

```
41 Объявляет — FScopeLock Lock(&CriticalSection);
43 Объявляет — TArray<FGuid> GuidsRemoved;
44 Вызывает GuidsRemoved.Reserve(Jobs.Num())
46 Цикл с условием — while (!Jobs.IsEmpty())
48   Объявляет — TSharedRef<FIngestJob> Job = Jobs.Pop();
49   Вызывает GuidsRemoved.Emplace(Job->GetGuid())
52 Возвращает GuidsRemoved
```

<a id="sym-854871"></a>

## UE::CaptureManager::FIngestJobQueue::CountQueuedDeviceJobs

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobQueue.cpp, строка 54 · function

```
uint32 UE::CaptureManager::FIngestJobQueue::CountQueuedDeviceJobs(const FGuid InDeviceId,const uint32 InJobsToCountFlags)
```

AST · строки 54–67

```
56 Перебор — for (const TSharedRef<FIngestJob>& Job : Jobs)
58   Если (Job->GetCaptureDeviceId() == InDeviceId)
60     Если (static_cast<uint32>(Job->GetProcessingState().State) & InJobsToCountFlags)
62       Возвращает true
66 Возвращает false
```

<a id="sym-854872"></a>

## UE::CaptureManager::FIngestJobQueue::RemoveJobsForDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobQueue.cpp, строка 69 · function

```
TArray<FGuid> UE::CaptureManager::FIngestJobQueue::RemoveJobsForDevice(const FGuid InDeviceId)
```

AST · строки 69–86

```
71 Объявляет — TArray<FGuid> GuidsRemoved;
73 Объявляет — const int32 NumRemoved = Jobs.RemoveAll( [&InDeviceId, &GuidsRemoved](const TSharedRef<FIngestJob>& Job) { bool IsDeviceJob = Job->GetCaptureDeviceId() == InDeviceId; if (IsDeviceJob) { GuidsRemoved.Add(Job->GetGuid()); } return IsDeviceJob; } );
85 Возвращает GuidsRemoved
```

<a id="sym-854873"></a>

## UE::CaptureManager::FIngestJobQueue::RemoveJobsForDevice::__anonbc37da900202

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobQueue.cpp, строка 75 · function

```
UE::CaptureManager::FIngestJobQueue::RemoveJobsForDevice::__anonbc37da900202(const TSharedRef<FIngestJob>& Job)
```

Лямбда AST · строки 75–83

```
74 Захват лямбды — [&InDeviceId, &GuidsRemoved]
76 Объявляет — bool IsDeviceJob = Job->GetCaptureDeviceId() == InDeviceId;
77 Если (IsDeviceJob)
79   Вызывает GuidsRemoved.Add(Job->GetGuid())
82 Возвращает IsDeviceJob
```

<a id="sym-854874"></a>

## UE::CaptureManager::FIngestJobQueue::ClaimFirstPending

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobQueue.cpp, строка 88 · function

```
TSharedPtr<FIngestJob> UE::CaptureManager::FIngestJobQueue::ClaimFirstPending(const FIngestJob::EProcessingState ProcessingState)
```

AST · строки 88–109

```
90 Вызывает check(ProcessingState != FIngestJob::EProcessingState::Pending)
92 Если (ProcessingState == FIngestJob::EProcessingState::Pending)
94   Возвращает nullptr
97 Объявляет — FScopeLock Lock(&CriticalSection);
99 Перебор — for (const TSharedRef<FIngestJob>& Job : Jobs)
101   Если (Job->GetProcessingState().State == FIngestJob::EProcessingState::Pending)
103     Вызывает Job->SetProcessingState(FIngestJob::FProcessingState{ ProcessingState, FText(LOCTEXT("IngestProcessStateMessage_Pending","Pending...")) })
104     Возвращает Job
108 Возвращает nullptr
```

<a id="sym-854875"></a>

## UE::CaptureManager::FIngestJobQueue::AddJobs

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobQueue.cpp, строка 111 · function

```
TArray<TSharedRef<FIngestJob>> UE::CaptureManager::FIngestJobQueue::AddJobs(const TArray<TSharedRef<FIngestJob>> InIngestJobs)
```

AST · строки 111–130

```
113 Объявляет — TArray<TSharedRef<FIngestJob>> JobsAdded;
114 Вызывает JobsAdded.Reserve(InIngestJobs.Num())
117 Объявляет — FScopeLock Lock(&CriticalSection);
119 Перебор — for (const TSharedRef<FIngestJob>& IngestJob : InIngestJobs)
121   Если (JobCanBeAdded(*IngestJob))
123     Вызывает Jobs.Emplace(IngestJob)
124     Вызывает JobsAdded.Emplace(IngestJob)
129 Возвращает JobsAdded
```

<a id="sym-854876"></a>

## UE::CaptureManager::FIngestJobQueue::SetJobSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobQueue.cpp, строка 132 · function

```
bool UE::CaptureManager::FIngestJobQueue::SetJobSettings(const FGuid & JobGuid,FIngestJob::FSettings InSettings)
```

AST · строки 132–151

```
134 Объявляет — bool bUpdated = false;
135 Объявляет — FScopeLock Lock(&CriticalSection);
137 Объявляет — TSharedRef<FIngestJob>* Found = Jobs.FindByPredicate( [&JobGuid](const TSharedRef<FIngestJob>& Job) { return Job->GetGuid() == JobGuid; } );
144 Если (Found)
146   Вызывает (*Found)->SetSettings(MoveTemp(InSettings))
147   Записывает в bUpdated значение true
150 Возвращает bUpdated
```

<a id="sym-854877"></a>

## UE::CaptureManager::FIngestJobQueue::SetJobSettings::__anonbc37da900302

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobQueue.cpp, строка 139 · function

```
UE::CaptureManager::FIngestJobQueue::SetJobSettings::__anonbc37da900302(const TSharedRef<FIngestJob>& Job)
```

Лямбда AST · строки 139–141

```
138 Захват лямбды — [&JobGuid]
140 Возвращает Job->GetGuid() == JobGuid
```

<a id="sym-854878"></a>

## UE::CaptureManager::FIngestJobQueue::JobCanBeAdded

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobQueue.cpp, строка 153 · function

```
bool UE::CaptureManager::FIngestJobQueue::JobCanBeAdded(const FIngestJob & JobToCheck) const
```

AST · строки 153–176

```
155 Объявляет — const bool bAlreadyExists = Jobs.ContainsByPredicate( [&JobToCheck](const TSharedRef<FIngestJob>& IngestJob) { // This is a limitation ot the ingest process, everything is keyed around the take ID return IngestJob->GetCaptureDeviceId() == JobToCheck.GetCaptureDeviceId() && IngestJob->GetTakeId() == JobToCheck.GetTakeId(); } );
164 Если (bAlreadyExists)
166   Вызывает UE_LOGF( LogCaptureIngestJobQueue, Warning, "Job could not be added to the queue, it already exists: %ls #%d", *JobToCheck.GetTakeMetadata().Slate, JobToCheck.GetTakeMetadata().TakeNumber )
175 Возвращает !bAlreadyExists
```

<a id="sym-854879"></a>

## UE::CaptureManager::FIngestJobQueue::JobCanBeAdded::__anonbc37da900402

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobQueue.cpp, строка 157 · function

```
UE::CaptureManager::FIngestJobQueue::JobCanBeAdded::__anonbc37da900402(const TSharedRef<FIngestJob>& IngestJob)
```

Лямбда AST · строки 157–161

```
156 Захват лямбды — [&JobToCheck]
159 Возвращает IngestJob->GetCaptureDeviceId() == JobToCheck.GetCaptureDeviceId() && IngestJob->GetTakeId() == JobToCheck.GetTakeId()
```

<a id="sym-854880"></a>

## UE::CaptureManager::FIngestJobQueue::AddJobs

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobQueue.h, строка 13 · prototype

```
TArray<TSharedRef<FIngestJob>> UE::CaptureManager::FIngestJobQueue::AddJobs(TArray<TSharedRef<FIngestJob>> InIngestJobs)
```

[Разбор связанной реализации](symbols-0855.md#sym-854875)

<a id="sym-854881"></a>

## UE::CaptureManager::FIngestJobQueue::ClaimFirstPending

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobQueue.h, строка 23 · prototype

```
TSharedPtr<FIngestJob> UE::CaptureManager::FIngestJobQueue::ClaimFirstPending(FIngestJob::EProcessingState ProcessingState)
```

[Разбор связанной реализации](symbols-0855.md#sym-854874)

Комментарий исходника

```
Find the first pending job in the queue and return it.

Since multiple executors may be calling this function at the same time, we must immediately mark the job with a
new (non-pending) state, to prevent the same job getting picked up by multiple executors.

@param ProcessingState The new state for the returned job (must not be Pending!).
```

<a id="sym-854882"></a>

## UE::CaptureManager::FIngestJobQueue::Remove

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobQueue.h, строка 25 · prototype

```
TArray<FGuid> UE::CaptureManager::FIngestJobQueue::Remove(TArray<FGuid> GuidsToRemove)
```

[Разбор связанной реализации](symbols-0855.md#sym-854868)

<a id="sym-854883"></a>

## UE::CaptureManager::FIngestJobQueue::RemoveAll

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobQueue.h, строка 26 · prototype

```
TArray<FGuid> UE::CaptureManager::FIngestJobQueue::RemoveAll()
```

[Разбор связанной реализации](symbols-0855.md#sym-854870)

<a id="sym-854884"></a>

## UE::CaptureManager::FIngestJobQueue::CountQueuedDeviceJobs

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobQueue.h, строка 27 · prototype

```
uint32 UE::CaptureManager::FIngestJobQueue::CountQueuedDeviceJobs(const FGuid InDeviceId,const uint32 InJobsToCountFlags)
```

[Разбор связанной реализации](symbols-0855.md#sym-854871)

<a id="sym-854885"></a>

## UE::CaptureManager::FIngestJobQueue::RemoveJobsForDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobQueue.h, строка 28 · prototype

```
TArray<FGuid> UE::CaptureManager::FIngestJobQueue::RemoveJobsForDevice(const FGuid InDeviceId)
```

[Разбор связанной реализации](symbols-0855.md#sym-854872)

<a id="sym-854886"></a>

## UE::CaptureManager::FIngestJobQueue::SetJobSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobQueue.h, строка 30 · prototype

```
bool UE::CaptureManager::FIngestJobQueue::SetJobSettings(const FGuid & JobGuid,FIngestJob::FSettings InSettings)
```

[Разбор связанной реализации](symbols-0855.md#sym-854876)

<a id="sym-854887"></a>

## UE::CaptureManager::FIngestJobQueue::JobCanBeAdded

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobQueue.h, строка 33 · prototype

```
bool UE::CaptureManager::FIngestJobQueue::JobCanBeAdded(const FIngestJob & JobToCheck) const
```

[Разбор связанной реализации](symbols-0855.md#sym-854878)

<a id="sym-854888"></a>

## UE::CaptureManager::FIngestJobSettingsManager::FIngestJobSettingsManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobSettingsManager.cpp, строка 8 · function

```
UE::CaptureManager::FIngestJobSettingsManager::FIngestJobSettingsManager()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-854889"></a>

## UE::CaptureManager::FIngestJobSettingsManager::ApplyJobSpecificSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobSettingsManager.cpp, строка 12 · function

```
void UE::CaptureManager::FIngestJobSettingsManager::ApplyJobSpecificSettings(const FGuid & InJobGuid,const FIngestJob::FSettings & InSettings)
```

AST · строки 12–27

```
14 Объявляет — FScopeLock Lock(&CriticalSection);
16 Объявляет — TStrongObjectPtr<UIngestJobSettings>& Object = Settings.Emplace_GetRef(NewObject<UIngestJobSettings>());
17 Записывает в Object->JobGuid значение InJobGuid
18 Записывает в Object->AudioFileNamePrefix значение InSettings.AudioSettings.FileNamePrefix
19 Записывает в Object->AudioFormat значение InSettings.AudioSettings.Format
20 Записывает в Object->UploadHostName значение InSettings.UploadHostName
21 Записывает в Object->WorkingDirectory значение FDirectoryPath(InSettings.WorkingDirectory)
22 Записывает в Object->DownloadFolder значение FDirectoryPath(InSettings.DownloadFolder)
23 Записывает в Object->ImageFileNamePrefix значение InSettings.VideoSettings.FileNamePrefix
24 Записывает в Object->ImageFormat значение InSettings.VideoSettings.Format
25 Записывает в Object->ImagePixelFormat значение InSettings.VideoSettings.ImagePixelFormat
26 Записывает в Object->ImageRotation значение InSettings.VideoSettings.ImageRotation
```

<a id="sym-854890"></a>

## UE::CaptureManager::FIngestJobSettingsManager::RemoveSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobSettingsManager.cpp, строка 29 · function

```
int32 UE::CaptureManager::FIngestJobSettingsManager::RemoveSettings(const TArray<FGuid> & JobGuids)
```

AST · строки 29–41

```
31 Объявляет — FScopeLock Lock(&CriticalSection);
33 Объявляет — const int32 NumRemoved = Settings.RemoveAll( [&JobGuids](const TStrongObjectPtr<UIngestJobSettings>& Entry) { return JobGuids.Contains(Entry->JobGuid); } );
40 Возвращает NumRemoved
```

<a id="sym-854891"></a>

## UE::CaptureManager::FIngestJobSettingsManager::RemoveSettings::__anonab0a2bf70102

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobSettingsManager.cpp, строка 35 · function

```
UE::CaptureManager::FIngestJobSettingsManager::RemoveSettings::__anonab0a2bf70102(const TStrongObjectPtr<UIngestJobSettings>& Entry)
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — [&JobGuids]
36 Возвращает JobGuids.Contains(Entry->JobGuid)
```

<a id="sym-854892"></a>

## UE::CaptureManager::FIngestJobSettingsManager::GetSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobSettingsManager.cpp, строка 43 · function

```
TArray<TWeakObjectPtr<UIngestJobSettings>> UE::CaptureManager::FIngestJobSettingsManager::GetSettings(const TArray<FGuid> & InJobGuids) const
```

AST · строки 43–59

```
45 Объявляет — FScopeLock Lock(&CriticalSection);
47 Объявляет — TArray<TWeakObjectPtr<UIngestJobSettings>> JobSettings;
48 Вызывает JobSettings.Reserve(InJobGuids.Num())
50 Перебор — for (const TStrongObjectPtr<UIngestJobSettings>& Entry : Settings)
52   Если (InJobGuids.Contains(Entry->JobGuid))
54     Вызывает JobSettings.Emplace(Entry.Get())
58 Возвращает JobSettings
```

<a id="sym-854893"></a>

## UE::CaptureManager::FIngestJobSettingsManager::FIngestJobSettingsManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobSettingsManager.h, строка 15 · prototype

```
UE::CaptureManager::FIngestJobSettingsManager::FIngestJobSettingsManager()
```

[Разбор связанной реализации](symbols-0855.md#sym-854888)

<a id="sym-854894"></a>

## UE::CaptureManager::FIngestJobSettingsManager::ApplyJobSpecificSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobSettingsManager.h, строка 17 · prototype

```
void UE::CaptureManager::FIngestJobSettingsManager::ApplyJobSpecificSettings(const FGuid & InJobGuid,const FIngestJob::FSettings & InSettings)
```

[Разбор связанной реализации](symbols-0855.md#sym-854889)

<a id="sym-854895"></a>

## UE::CaptureManager::FIngestJobSettingsManager::GetSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobSettingsManager.h, строка 18 · prototype

```
TArray<TWeakObjectPtr<UIngestJobSettings>> UE::CaptureManager::FIngestJobSettingsManager::GetSettings(const TArray<FGuid> & InJobGuids) const
```

[Разбор связанной реализации](symbols-0855.md#sym-854892)

<a id="sym-854896"></a>

## UE::CaptureManager::FIngestJobSettingsManager::RemoveSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestJobSettingsManager.h, строка 20 · prototype

```
int32 UE::CaptureManager::FIngestJobSettingsManager::RemoveSettings(const TArray<FGuid> & InJobGuids)
```

[Разбор связанной реализации](symbols-0855.md#sym-854890)

<a id="sym-854897"></a>

## UE::CaptureManager::FIngestPipelineManager::FIngestPipelineManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestPipelineManager.cpp, строка 12 · function

```
UE::CaptureManager::FIngestPipelineManager::FIngestPipelineManager()
```

AST · строки 12–42

```
14 Объявляет — UEnum* ProcessConfig = StaticEnum<EIngestCapability_ProcessConfig>();
16 Цикл — for (int32 EnumIndex = 0; EnumIndex < ProcessConfig->NumEnums() - 1; ++EnumIndex) // -1 to skip the implicit "MAX"
18   Если (ProcessConfig->HasMetaData(TEXT("Hidden"), EnumIndex))
20     Переходит к следующей итерации — continue;
23   Объявляет — FText DisplayName = ProcessConfig->GetDisplayNameTextByIndex(EnumIndex);
24   Объявляет — FText Tooltip = ProcessConfig->GetToolTipTextByIndex(EnumIndex);
25   Объявляет — EIngestCapability_ProcessConfig PipelineConfig = static_cast<EIngestCapability_ProcessConfig>(ProcessConfig->GetValueByIndex(EnumIndex));
28   Объявляет — FPipelineDetails PipelineDetails = { .DisplayName = MoveTemp(DisplayName), .ToolTip = MoveTemp(Tooltip), .PipelineConfig = PipelineConfig };
35   Если (PipelineConfig == EIngestCapability_ProcessConfig::Ingest)
37     Записывает в SelectedPipeline значение PipelineDetails
40   Вызывает Pipelines.Emplace(MoveTemp(PipelineDetails))
```

<a id="sym-854898"></a>

## UE::CaptureManager::FIngestPipelineManager::GetPipelines

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestPipelineManager.cpp, строка 44 · function

```
const TArray<FPipelineDetails> & UE::CaptureManager::FIngestPipelineManager::GetPipelines() const
```

Границы Ctags · строки 44–47

```
46 Возвращает Pipelines
```

<a id="sym-854899"></a>

## UE::CaptureManager::FIngestPipelineManager::SelectPipelineByDisplayName

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestPipelineManager.cpp, строка 49 · function

```
TOptional<FPipelineDetails> UE::CaptureManager::FIngestPipelineManager::SelectPipelineByDisplayName(const FText & DisplayName)
```

AST · строки 49–60

```
51 Объявляет — TOptional<FPipelineDetails> MaybePipeline = GetPipelineByDisplayName(DisplayName);
53 Если (MaybePipeline.IsSet())
55   Записывает в SelectedPipeline значение MoveTemp(MaybePipeline.GetValue())
56   Возвращает SelectedPipeline
59 Возвращает TOptional<FPipelineDetails>()
```

<a id="sym-854900"></a>

## UE::CaptureManager::FIngestPipelineManager::GetPipelineByDisplayName

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestPipelineManager.cpp, строка 62 · function

```
TOptional<FPipelineDetails> UE::CaptureManager::FIngestPipelineManager::GetPipelineByDisplayName(const FText & DisplayName)
```

AST · строки 62–77

```
64 Объявляет — const FPipelineDetails* Pipeline = Pipelines.FindByPredicate( [&DisplayName](const FPipelineDetails& InPipelineDetails) { return InPipelineDetails.DisplayName.CompareTo(DisplayName) == 0; } );
71 Если (Pipeline)
73   Возвращает *Pipeline
76 Возвращает TOptional<FPipelineDetails>()
```

<a id="sym-854901"></a>

## UE::CaptureManager::FIngestPipelineManager::GetPipelineByDisplayName::__anonc6f7d0a10102

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestPipelineManager.cpp, строка 66 · function

```
UE::CaptureManager::FIngestPipelineManager::GetPipelineByDisplayName::__anonc6f7d0a10102(const FPipelineDetails& InPipelineDetails)
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — [&DisplayName]
67 Возвращает InPipelineDetails.DisplayName.CompareTo(DisplayName) == 0
```

<a id="sym-854902"></a>

## UE::CaptureManager::FIngestPipelineManager::GetSelectedPipeline

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestPipelineManager.cpp, строка 79 · function

```
const FPipelineDetails & UE::CaptureManager::FIngestPipelineManager::GetSelectedPipeline() const
```

Границы Ctags · строки 79–82

```
81 Возвращает SelectedPipeline
```

<a id="sym-854903"></a>

## UE::CaptureManager::FIngestPipelineManager::FIngestPipelineManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestPipelineManager.h, строка 23 · prototype

```
UE::CaptureManager::FIngestPipelineManager::FIngestPipelineManager()
```

[Разбор связанной реализации](symbols-0855.md#sym-854897)

<a id="sym-854904"></a>

## UE::CaptureManager::FIngestPipelineManager::GetPipelines

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestPipelineManager.h, строка 25 · prototype

```
const TArray<FPipelineDetails> & UE::CaptureManager::FIngestPipelineManager::GetPipelines() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854898)

<a id="sym-854905"></a>

## UE::CaptureManager::FIngestPipelineManager::SelectPipelineByDisplayName

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestPipelineManager.h, строка 26 · prototype

```
TOptional<FPipelineDetails> UE::CaptureManager::FIngestPipelineManager::SelectPipelineByDisplayName(const FText & DisplayName)
```

[Разбор связанной реализации](symbols-0855.md#sym-854899)

<a id="sym-854906"></a>

## UE::CaptureManager::FIngestPipelineManager::GetPipelineByDisplayName

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestPipelineManager.h, строка 27 · prototype

```
TOptional<FPipelineDetails> UE::CaptureManager::FIngestPipelineManager::GetPipelineByDisplayName(const FText & DisplayName)
```

[Разбор связанной реализации](symbols-0855.md#sym-854900)

<a id="sym-854907"></a>

## UE::CaptureManager::FIngestPipelineManager::GetSelectedPipeline

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/IngestPipelineManager.h, строка 28 · prototype

```
const FPipelineDetails & UE::CaptureManager::FIngestPipelineManager::GetSelectedPipeline() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854902)

<a id="sym-854908"></a>

## UIngestJobSettings::UIngestJobSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/UIngestJobSettings.cpp, строка 11 · function

```
UIngestJobSettings::UIngestJobSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–30

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в DisplayName значение LOCTEXT("DefaultText", "Default")
15 Записывает в DownloadFolder значение GetDefault<UCaptureManagerSettings>()->DownloadDirectory
16 Записывает в WorkingDirectory значение GetDefault<UCaptureManagerSettings>()->DefaultWorkingDirectory
17 Записывает в ImageFormat значение EOutputImageFormat::JPEG
18 Записывает в ImageFileNamePrefix значение TEXT("frame")
19 Записывает в ImagePixelFormat значение EImagePixelFormat::U8_BGRA
20 Записывает в ImageRotation значение EImageRotation::None
21 Записывает в AudioFormat значение EAudioFormat::WAV
22 Записывает в AudioFileNamePrefix значение TEXT("audio")
25 Записывает в UploadHostName значение GetDefault<UCaptureManagerSettings>()->DefaultUploadHostName
29 Вызывает check(!UploadHostName.IsEmpty())
```

<a id="sym-854909"></a>

## UIngestJobSettings::PostEditChangeProperty

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/UIngestJobSettings.cpp, строка 32 · function

```
void UIngestJobSettings::PostEditChangeProperty(struct FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 32–51

```
34 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
36 Если (WorkingDirectory.Path.IsEmpty())
38   Записывает в WorkingDirectory значение GetDefault<UCaptureManagerSettings>()->DefaultWorkingDirectory
41 Если (DownloadFolder.Path.IsEmpty())
43   Записывает в DownloadFolder значение GetDefault<UCaptureManagerSettings>()->DownloadDirectory
46 Если (UploadHostName.IsEmpty())
48   Записывает в UploadHostName значение GetDefault<UCaptureManagerSettings>()->DefaultUploadHostName
49   Вызывает check(!UploadHostName.IsEmpty())
```

<a id="sym-854910"></a>

## UIngestJobSettings::UIngestJobSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/UIngestJobSettings.h, строка 80 · prototype

```
UIngestJobSettings::UIngestJobSettings(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0855.md#sym-854908)

<a id="sym-854911"></a>

## UIngestJobSettings::PostEditChangeProperty

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/IngestManagement/UIngestJobSettings.h, строка 84 · prototype

```
void UIngestJobSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0855.md#sym-854909)

<a id="sym-854912"></a>

## ULiveLinkHubCaptureDevice::FImpl::FSession::FSession

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 26 · prototype

```
ULiveLinkHubCaptureDevice::FImpl::FSession::FSession(const TObjectPtr<ULiveLinkDevice> InDevice)
```

[Разбор связанной реализации](symbols-0855.md#sym-854923)

<a id="sym-854913"></a>

## ULiveLinkHubCaptureDevice::FImpl::FImpl

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 38 · prototype

```
ULiveLinkHubCaptureDevice::FImpl::FImpl()
```

[Разбор связанной реализации](symbols-0855.md#sym-854924)

<a id="sym-854914"></a>

## ULiveLinkHubCaptureDevice::FImpl::IngestTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 40 · prototype

```
TObjectPtr<UIngestCapability_ProcessResult> ULiveLinkHubCaptureDevice::FImpl::IngestTake(const FLiveLinkHubTakeMetadata & InTake,const TObjectPtr<const UIngestCapability_Options> InConversionSettings) const
```

[Разбор связанной реализации](symbols-0855.md#sym-854934)

<a id="sym-854915"></a>

## ULiveLinkHubCaptureDevice::FImpl::DownloadTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 42 · prototype

```
TObjectPtr<UIngestCapability_ProcessResult> ULiveLinkHubCaptureDevice::FImpl::DownloadTake(const FLiveLinkHubTakeMetadata & InTake,const TObjectPtr<const UIngestCapability_Options> InConversionSettings) const
```

[Разбор связанной реализации](symbols-0855.md#sym-854935)

<a id="sym-854916"></a>

## ULiveLinkHubCaptureDevice::FImpl::FetchTakes

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 45 · prototype

```
TObjectPtr<UIngestCapability_ProcessResult> ULiveLinkHubCaptureDevice::FImpl::FetchTakes(TArray<FLiveLinkHubTakeMetadata> & OutTakes) const
```

[Разбор связанной реализации](symbols-0855.md#sym-854938)

<a id="sym-854917"></a>

## ULiveLinkHubCaptureDevice::FImpl::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 47 · prototype

```
TObjectPtr<UIngestCapability_ProcessResult> ULiveLinkHubCaptureDevice::FImpl::Start(const int32 InTimeoutSeconds)
```

[Разбор связанной реализации](symbols-0855.md#sym-854925)

<a id="sym-854918"></a>

## ULiveLinkHubCaptureDevice::FImpl::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 48 · prototype

```
TObjectPtr<UIngestCapability_ProcessResult> ULiveLinkHubCaptureDevice::FImpl::Stop()
```

[Разбор связанной реализации](symbols-0855.md#sym-854929)

<a id="sym-854919"></a>

## ULiveLinkHubCaptureDevice::FImpl::StartCaptureDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 50 · prototype

```
bool ULiveLinkHubCaptureDevice::FImpl::StartCaptureDevice(int32 InTimeoutSeconds)
```

[Разбор связанной реализации](symbols-0855.md#sym-854926)

<a id="sym-854920"></a>

## ULiveLinkHubCaptureDevice::FImpl::StopCaptureDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 51 · prototype

```
void ULiveLinkHubCaptureDevice::FImpl::StopCaptureDevice()
```

[Разбор связанной реализации](symbols-0855.md#sym-854930)

<a id="sym-854921"></a>

## ULiveLinkHubCaptureDevice::FImpl::RemoveDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 52 · prototype

```
void ULiveLinkHubCaptureDevice::FImpl::RemoveDevice()
```

[Разбор связанной реализации](symbols-0855.md#sym-854933)

<a id="sym-854922"></a>

## ULiveLinkHubCaptureDevice::FImpl::RunProcessTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 60 · prototype

```
TObjectPtr<UIngestCapability_ProcessResult> ULiveLinkHubCaptureDevice::FImpl::RunProcessTake(const FLiveLinkHubTakeMetadata & InTake,const TObjectPtr<const UIngestCapability_Options> InConversionSettings,EIngestCapability_ProcessConfig InProcessConfig) const
```

[Разбор связанной реализации](symbols-0855.md#sym-854936)

<a id="sym-854923"></a>

## ULiveLinkHubCaptureDevice::FImpl::FSession::FSession

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 65 · function

```
ULiveLinkHubCaptureDevice::FImpl::FSession::FSession(const TObjectPtr<ULiveLinkDevice> InDevice)
```

Границы Ctags · строки 65–74

```
68 Объявляет — ULiveLinkDeviceSubsystem* Subsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>();
70 Объявляет — const FGuid* MaybeDevice = Subsystem->GetDeviceMap().FindKey(InDevice);
71 Вызывает check(MaybeDevice)
73 Записывает в CaptureDeviceId значение *MaybeDevice
```

<a id="sym-854924"></a>

## ULiveLinkHubCaptureDevice::FImpl::FImpl

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 76 · function

```
ULiveLinkHubCaptureDevice::FImpl::FImpl()
```

Границы Ctags · строки 76–78

```
77 Пустое тело функции.
```

<a id="sym-854925"></a>

## ULiveLinkHubCaptureDevice::FImpl::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 80 · function

```
TObjectPtr<UIngestCapability_ProcessResult> ULiveLinkHubCaptureDevice::FImpl::Start(const int32 InTimeoutSeconds)
```

Границы Ctags · строки 80–98

```
82 Объявляет — using namespace UE::CaptureManager;
84 Если (Session)
86   Возвращает UIngestCapability_ProcessResult::Success()
89 Объявляет — const bool bIsStarted = StartCaptureDevice(InTimeoutSeconds);
91 Если (bIsStarted)
93   Записывает в Session значение FSession(BackgroundDevice)
94   Возвращает UIngestCapability_ProcessResult::Success()
97 Возвращает UIngestCapability_ProcessResult::Error(StartTimedOutText)
```

<a id="sym-854926"></a>

## ULiveLinkHubCaptureDevice::FImpl::StartCaptureDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 100 · function

```
bool ULiveLinkHubCaptureDevice::FImpl::StartCaptureDevice(const int32 InTimeoutSeconds)
```

Границы Ctags · строки 100–129

```
102 Объявляет — using namespace UE::CaptureManager;
104 Объявляет — FEventRef ReachableEvent;
106 Объявляет — UConnectionDelegate* ConnectionDelegate = ILiveLinkDeviceCapability_Connection::Execute_GetConnectionDelegate(BackgroundDevice);
107 Объявляет — FDelegateHandle DelegateHandle = ConnectionDelegate->ConnectionChanged.AddLambda([&ReachableEvent](ELiveLinkDeviceConnectionStatus InEvent) { if (InEvent == ELiveLinkDeviceConnectionStatus::Connected) { ReachableEvent->Trigger(); } });
116 Вызывает AsyncTask( ENamedThreads::AnyThread, [this]() { ILiveLinkDeviceCapability_Connection::Execute_Connect(BackgroundDevice); } )
124 Объявляет — bool bResult = ReachableEvent->Wait(FTimespan::FromSeconds(InTimeoutSeconds));
126 Вызывает ConnectionDelegate->ConnectionChanged.Remove(DelegateHandle)
128 Возвращает bResult
```

<a id="sym-854927"></a>

## ULiveLinkHubCaptureDevice::FImpl::StartCaptureDevice::__anon502a74a80102

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 109 · function

```
ULiveLinkHubCaptureDevice::FImpl::StartCaptureDevice::__anon502a74a80102(ELiveLinkDeviceConnectionStatus InEvent)
```

Лямбда AST · строки 109–114

```
108 Захват лямбды — [&ReachableEvent]
110 Если (InEvent == ELiveLinkDeviceConnectionStatus::Connected)
112   Вызывает ReachableEvent->Trigger()
```

<a id="sym-854928"></a>

## ULiveLinkHubCaptureDevice::FImpl::StartCaptureDevice::__anon502a74a80202

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 119 · function

```
ULiveLinkHubCaptureDevice::FImpl::StartCaptureDevice::__anon502a74a80202()
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [this]
120 Вызывает ILiveLinkDeviceCapability_Connection::Execute_Connect(BackgroundDevice)
```

<a id="sym-854929"></a>

## ULiveLinkHubCaptureDevice::FImpl::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 131 · function

```
TObjectPtr<UIngestCapability_ProcessResult> ULiveLinkHubCaptureDevice::FImpl::Stop()
```

Границы Ctags · строки 131–145

```
133 Объявляет — using namespace UE::CaptureManager;
135 Если (!Session)
137   Возвращает UIngestCapability_ProcessResult::Success()
140 Вызывает StopCaptureDevice()
141 Вызывает RemoveDevice()
142 Вызывает Session.Reset()
144 Возвращает UIngestCapability_ProcessResult::Success()
```

<a id="sym-854930"></a>

## ULiveLinkHubCaptureDevice::FImpl::StopCaptureDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 147 · function

```
void ULiveLinkHubCaptureDevice::FImpl::StopCaptureDevice()
```

Границы Ctags · строки 147–176

```
149 Объявляет — using namespace UE::CaptureManager;
151 Объявляет — FEventRef UnreachableEvent;
153 Объявляет — auto OnReachableEvent = [&UnreachableEvent](ELiveLinkDeviceConnectionStatus InEvent) { if (InEvent == ELiveLinkDeviceConnectionStatus::Disconnected) { UnreachableEvent->Trigger(); return; } };
162 Объявляет — UConnectionDelegate* ConnectionDelegate = ILiveLinkDeviceCapability_Connection::Execute_GetConnectionDelegate(BackgroundDevice);
163 Объявляет — FDelegateHandle DelegateHandle = ConnectionDelegate->ConnectionChanged.AddLambda(MoveTemp(OnReachableEvent));
165 Вызывает AsyncTask( ENamedThreads::AnyThread, [this]() { ILiveLinkDeviceCapability_Connection::Execute_Disconnect(BackgroundDevice); } )
173 Вызывает UnreachableEvent->Wait()
175 Вызывает ConnectionDelegate->ConnectionChanged.Remove(DelegateHandle)
```

<a id="sym-854931"></a>

## ULiveLinkHubCaptureDevice::FImpl::StopCaptureDevice::__anon502a74a80302

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 154 · function

```
ULiveLinkHubCaptureDevice::FImpl::StopCaptureDevice::__anon502a74a80302(ELiveLinkDeviceConnectionStatus InEvent)
```

Лямбда AST · строки 154–160

```
153 Захват лямбды — [&UnreachableEvent]
155 Если (InEvent == ELiveLinkDeviceConnectionStatus::Disconnected)
157   Вызывает UnreachableEvent->Trigger()
158   Завершает вызов без значения
```

<a id="sym-854932"></a>

## ULiveLinkHubCaptureDevice::FImpl::StopCaptureDevice::__anon502a74a80402

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 168 · function

```
ULiveLinkHubCaptureDevice::FImpl::StopCaptureDevice::__anon502a74a80402()
```

Лямбда AST · строки 168–170

```
167 Захват лямбды — [this]
169 Вызывает ILiveLinkDeviceCapability_Connection::Execute_Disconnect(BackgroundDevice)
```

<a id="sym-854933"></a>

## ULiveLinkHubCaptureDevice::FImpl::RemoveDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 178 · function

```
void ULiveLinkHubCaptureDevice::FImpl::RemoveDevice()
```

Границы Ctags · строки 178–182

```
180 Объявляет — ULiveLinkDeviceSubsystem* Subsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>();
181 Вызывает Subsystem->RemoveDevice(BackgroundDevice)
```

<a id="sym-854934"></a>

## ULiveLinkHubCaptureDevice::FImpl::IngestTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 184 · function

```
TObjectPtr<UIngestCapability_ProcessResult> ULiveLinkHubCaptureDevice::FImpl::IngestTake(const FLiveLinkHubTakeMetadata & InTake,TObjectPtr<const UIngestCapability_Options> InConversionSettings) const
```

Границы Ctags · строки 184–188

```
187 Возвращает RunProcessTake(InTake, MoveTemp(InConversionSettings), EIngestCapability_ProcessConfig::Ingest)
```

<a id="sym-854935"></a>

## ULiveLinkHubCaptureDevice::FImpl::DownloadTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 190 · function

```
TObjectPtr<UIngestCapability_ProcessResult> ULiveLinkHubCaptureDevice::FImpl::DownloadTake(const FLiveLinkHubTakeMetadata & InTake,TObjectPtr<const UIngestCapability_Options> InConversionSettings) const
```

Границы Ctags · строки 190–194

```
193 Возвращает RunProcessTake(InTake, MoveTemp(InConversionSettings), EIngestCapability_ProcessConfig::Download)
```

<a id="sym-854936"></a>

## ULiveLinkHubCaptureDevice::FImpl::RunProcessTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 196 · function

```
TObjectPtr<UIngestCapability_ProcessResult> ULiveLinkHubCaptureDevice::FImpl::RunProcessTake(const FLiveLinkHubTakeMetadata & InTake,const TObjectPtr<const UIngestCapability_Options> InConversionSettings,EIngestCapability_ProcessConfig InProcessConfig) const
```

Границы Ctags · строки 196–260

```
200 Объявляет — using namespace UE::CaptureManager;
202 Если (!Session)
204   Возвращает UIngestCapability_ProcessResult::Error(NoSessionText)
207 Если (InTake.SessionId != Session->Id)
209   Возвращает UIngestCapability_ProcessResult::Error(InvalidTakeSessionIdText)
212 Если (!BackgroundDevice->Implements<ULiveLinkDeviceCapability_Ingest>())
214   Возвращает UIngestCapability_ProcessResult::Error(IngestNotSupportedText)
217 Объявляет — FEventRef ImportCompleteEvent;
218 Объявляет — bool bImportSuccess = false;
219 Объявляет — FText ErrorMessage;
221 Объявляет — TManagedDelegate<const UIngestCapability_ProcessHandle*, TValueOrError<void, FIngestCapability_Error>> OnIngestFinished( [&ImportCompleteEvent, &bImportSuccess, &ErrorMessage](const UIngestCapability_ProcessHandle* InProcessHandle, TValueOrError<void, FIngestCapability_Error> InImportResult) { bool bIsDone = InProcessHandle->IsDone(); if (InImportResult.HasError()) { ErrorMessage = FText::Format(ImportFailedFormatText, FText::FromString(InImportResult.GetError().GetMessage())); bIsDone = true; } else if (bIsDone) { bImportSuccess = true; } if (bIsDone) { ImportCompleteEvent->Trigger(); } }, EDelegateExecutionThread::InternalThread );
244 Объявляет — TStrongObjectPtr<UIngestCapability_ProcessHandle> ProcessHandle( ILiveLinkDeviceCapability_Ingest::Execute_CreateIngestProcess(BackgroundDevice, InTake.TakeId, InProcessConfig));
246 Вызывает check(ProcessHandle)
248 Записывает в ProcessHandle->OnProcessFinishReporter() значение MoveTemp(OnIngestFinished)
250 Вызывает ILiveLinkDeviceCapability_Ingest::Execute_RunIngestProcess(BackgroundDevice, ProcessHandle.Get(), InConversionSettings)
252 Вызывает ImportCompleteEvent->Wait()
254 Если (bImportSuccess)
256   Возвращает UIngestCapability_ProcessResult::Success()
259 Возвращает UIngestCapability_ProcessResult::Error(ErrorMessage)
```

<a id="sym-854937"></a>

## ULiveLinkHubCaptureDevice::FImpl::RunProcessTake::__anon502a74a80502

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 223 · function

```
ULiveLinkHubCaptureDevice::FImpl::RunProcessTake::__anon502a74a80502(const UIngestCapability_ProcessHandle* InProcessHandle, TValueOrError<void, FIngestCapability_Error> InImportResult)
```

Лямбда AST · строки 223–240

```
222 Захват лямбды — [&ImportCompleteEvent, &bImportSuccess, &ErrorMessage]
224 Объявляет — bool bIsDone = InProcessHandle->IsDone();
226 Если (InImportResult.HasError())
228   Записывает в ErrorMessage значение FText::Format(ImportFailedFormatText, FText::FromString(InImportResult.GetError().GetMessage()))
229   Записывает в bIsDone значение true
231 Иначе
231   Если (bIsDone)
233     Записывает в bImportSuccess значение true
236 Если (bIsDone)
238   Вызывает ImportCompleteEvent->Trigger()
```

<a id="sym-854938"></a>

## ULiveLinkHubCaptureDevice::FImpl::FetchTakes

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 262 · function

```
TObjectPtr<UIngestCapability_ProcessResult> ULiveLinkHubCaptureDevice::FImpl::FetchTakes(TArray<FLiveLinkHubTakeMetadata> & OutTakes) const
```

Границы Ctags · строки 262–316

```
264 Объявляет — using namespace UE::CaptureManager;
266 Если (!OutTakes.IsEmpty())
269   Вызывает OutTakes.Empty()
272 Если (!Session)
274   Возвращает UIngestCapability_ProcessResult::Error(NoSessionText)
277 Если (!BackgroundDevice->Implements<ULiveLinkDeviceCapability_Ingest>())
279   Возвращает UIngestCapability_ProcessResult::Error(IngestNotSupportedText)
282 Объявляет — FEventRef TakeListUpdatedEvent;
283 Объявляет — TArray<FLiveLinkHubTakeMetadata> Takes;
285 Объявляет — TManagedDelegate<TArray<FTakeId>> OnTakesListUpdated( [SessionId = Session->Id, Device = BackgroundDevice, &Takes, &TakeListUpdatedEvent](const TArray<FTakeId>& InTakeIds) { for (const FTakeId& TakeId : InTakeIds) { UIngestCapability_TakeInformation* Metadata = ILiveLinkDeviceCapability_Ingest::Execute_GetTakeInformation(Device, TakeId); FLiveLinkHubTakeMetadata Take; Take.TakeId = TakeId; Take.SessionId = SessionId; Take.Metadata = Metadata; Takes.Emplace(MoveTemp(Take)); } TakeListUpdatedEvent->Trigger(); }, EDelegateExecutionThread::InternalThread );
305 Объявляет — UIngestCapability_UpdateTakeListCallback* UpdateTakeListCallback = NewObject<UIngestCapability_UpdateTakeListCallback>();
306 Вызывает check(UpdateTakeListCallback)
308 Записывает в UpdateTakeListCallback->Callback значение MoveTemp(OnTakesListUpdated)
310 Вызывает ILiveLinkDeviceCapability_Ingest::Execute_UpdateTakeList(BackgroundDevice, UpdateTakeListCallback)
311 Вызывает TakeListUpdatedEvent->Wait()
313 Записывает в OutTakes значение MoveTemp(Takes)
315 Возвращает UIngestCapability_ProcessResult::Success()
```

<a id="sym-854939"></a>

## ULiveLinkHubCaptureDevice::FImpl::FetchTakes::__anon502a74a80602

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 287 · function

```
ULiveLinkHubCaptureDevice::FImpl::FetchTakes::__anon502a74a80602(const TArray<FTakeId>& InTakeIds)
```

Лямбда AST · строки 287–301

```
286 Захват лямбды — [SessionId = Session->Id, Device = BackgroundDevice, &Takes, &TakeListUpdatedEvent]
288 Перебор — for (const FTakeId& TakeId : InTakeIds)
290   Объявляет — UIngestCapability_TakeInformation* Metadata = ILiveLinkDeviceCapability_Ingest::Execute_GetTakeInformation(Device, TakeId);
292   Объявляет — FLiveLinkHubTakeMetadata Take;
293   Записывает в Take.TakeId значение TakeId
294   Записывает в Take.SessionId значение SessionId
295   Записывает в Take.Metadata значение Metadata
297   Вызывает Takes.Emplace(MoveTemp(Take))
300 Вызывает TakeListUpdatedEvent->Trigger()
```

<a id="sym-854940"></a>

## ULiveLinkHubCaptureDeviceFactory::CreateDeviceByClass

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 318 · function

```
ULiveLinkHubCaptureDevice * ULiveLinkHubCaptureDeviceFactory::CreateDeviceByClass(FString InName,UClass * InDeviceClass,ULiveLinkDeviceSettings * InSettings)
```

AST · строки 318–335

```
320 Объявляет — TSubclassOf<ULiveLinkDevice> DeviceClass = InDeviceClass;
322 Объявляет — ULiveLinkDeviceSubsystem* DeviceSubsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>();
323 Вызывает check(DeviceSubsystem)
325 Объявляет — ULiveLinkDeviceSubsystem::FCreateResult DeviceResult = DeviceSubsystem->CreateDeviceOfClass(DeviceClass, InSettings);
326 Объявляет — ULiveLinkDevice* NewDevice = DeviceResult.GetValue().Device;
328 Вызывает check(NewDevice->Implements<ULiveLinkDeviceCapability_Ingest>())
330 Объявляет — TObjectPtr<ULiveLinkHubCaptureDevice> Device = NewObject<ULiveLinkHubCaptureDevice>(this);
331 Записывает в Device->Name значение MoveTemp(InName)
332 Записывает в Device->ImplPtr->BackgroundDevice значение MoveTemp(NewDevice)
334 Возвращает Device
```

<a id="sym-854941"></a>

## ULiveLinkHubCaptureDevice::ULiveLinkHubCaptureDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 337 · function

```
ULiveLinkHubCaptureDevice::ULiveLinkHubCaptureDevice()
```

AST · строки 337–340

```
337 Инициализирует — : ImplPtr(MakePimpl<FImpl>())
339 Пустое тело функции.
```

<a id="sym-854942"></a>

## ULiveLinkHubCaptureDevice::~ULiveLinkHubCaptureDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 342 · prototype

```
ULiveLinkHubCaptureDevice::~ULiveLinkHubCaptureDevice()
```

Явное объявление · строки 342–342

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-854943"></a>

## ULiveLinkHubCaptureDevice::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 344 · function

```
UIngestCapability_ProcessResult * ULiveLinkHubCaptureDevice::Start(const int32 InTimeoutSeconds)
```

Возвращает результат ImplPtr->Start с аргументами InTimeoutSeconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–347

```
346 Возвращает ImplPtr->Start(InTimeoutSeconds)
```

<a id="sym-854944"></a>

## ULiveLinkHubCaptureDevice::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 349 · function

```
UIngestCapability_ProcessResult * ULiveLinkHubCaptureDevice::Stop()
```

Возвращает результат ImplPtr->Stop без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–352

```
351 Возвращает ImplPtr->Stop()
```

<a id="sym-854945"></a>

## ULiveLinkHubCaptureDevice::IngestTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 354 · function

```
UIngestCapability_ProcessResult * ULiveLinkHubCaptureDevice::IngestTake(const FLiveLinkHubTakeMetadata & InTake,const UIngestCapability_Options * InConversionSettings) const
```

AST · строки 354–358

```
356 Объявляет — TObjectPtr<const UIngestCapability_Options> ConversionSettings = InConversionSettings;
357 Возвращает ImplPtr->IngestTake(InTake, MoveTemp(ConversionSettings))
```

<a id="sym-854946"></a>

## ULiveLinkHubCaptureDevice::DownloadTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 360 · function

```
UIngestCapability_ProcessResult * ULiveLinkHubCaptureDevice::DownloadTake(const FLiveLinkHubTakeMetadata & InTake,const FString & InDownloadDirectory) const
```

AST · строки 360–365

```
362 Объявляет — TObjectPtr<UIngestCapability_Options> ConversionSettings = NewObject<UIngestCapability_Options>();
363 Записывает в ConversionSettings->DownloadDirectory значение InDownloadDirectory
364 Возвращает ImplPtr->DownloadTake(InTake, MoveTemp(ConversionSettings))
```

<a id="sym-854947"></a>

## ULiveLinkHubCaptureDevice::FetchTakes

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.cpp, строка 367 · function

```
FLiveLinkHubFetchTakesResult ULiveLinkHubCaptureDevice::FetchTakes() const
```

AST · строки 367–377

```
369 Объявляет — TArray<FLiveLinkHubTakeMetadata> Takes;
370 Объявляет — TObjectPtr<UIngestCapability_ProcessResult> Status = ImplPtr->FetchTakes(Takes);
372 Объявляет — FLiveLinkHubFetchTakesResult Result;
373 Записывает в Result.Status значение MoveTemp(Status)
374 Записывает в Result.Takes значение MoveTemp(Takes)
376 Возвращает Result
```

<a id="sym-854948"></a>

## ULiveLinkHubCaptureDeviceFactory::CreateDeviceByClass

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.h, строка 49 · prototype

```
ULiveLinkHubCaptureDevice * ULiveLinkHubCaptureDeviceFactory::CreateDeviceByClass(FString InName,UClass * InDeviceClass,ULiveLinkDeviceSettings * Settings)
```

[Разбор связанной реализации](symbols-0855.md#sym-854940)

<a id="sym-854949"></a>

## ULiveLinkHubCaptureDevice::ULiveLinkHubCaptureDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.h, строка 58 · prototype

```
ULiveLinkHubCaptureDevice::ULiveLinkHubCaptureDevice()
```

[Разбор связанной реализации](symbols-0855.md#sym-854941)

<a id="sym-854950"></a>

## ULiveLinkHubCaptureDevice::~ULiveLinkHubCaptureDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.h, строка 59 · prototype

```
ULiveLinkHubCaptureDevice::~ULiveLinkHubCaptureDevice()
```

[Разбор связанной реализации](symbols-0855.md#sym-854942)

<a id="sym-854951"></a>

## ULiveLinkHubCaptureDevice::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.h, строка 62 · prototype

```
UIngestCapability_ProcessResult * ULiveLinkHubCaptureDevice::Start(int32 InTimeoutSeconds)
```

[Разбор связанной реализации](symbols-0855.md#sym-854943)

<a id="sym-854952"></a>

## ULiveLinkHubCaptureDevice::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.h, строка 65 · prototype

```
UIngestCapability_ProcessResult * ULiveLinkHubCaptureDevice::Stop()
```

[Разбор связанной реализации](symbols-0855.md#sym-854944)

<a id="sym-854953"></a>

## ULiveLinkHubCaptureDevice::IngestTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.h, строка 68 · prototype

```
UIngestCapability_ProcessResult * ULiveLinkHubCaptureDevice::IngestTake(const FLiveLinkHubTakeMetadata & InTake,const UIngestCapability_Options * InConversionSettings) const
```

[Разбор связанной реализации](symbols-0855.md#sym-854945)

<a id="sym-854954"></a>

## ULiveLinkHubCaptureDevice::DownloadTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.h, строка 71 · prototype

```
UIngestCapability_ProcessResult * ULiveLinkHubCaptureDevice::DownloadTake(const FLiveLinkHubTakeMetadata & InTake,const FString & InDownloadDirectory) const
```

[Разбор связанной реализации](symbols-0855.md#sym-854946)

<a id="sym-854955"></a>

## ULiveLinkHubCaptureDevice::FetchTakes

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/Scripting/ULiveLinkHubCaptureDevice.h, строка 74 · prototype

```
FLiveLinkHubFetchTakesResult ULiveLinkHubCaptureDevice::FetchTakes() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854947)

<a id="sym-854956"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCaptureManagerPanelController,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-854957"></a>

## UE::CaptureManager::Private::GetNumberOfIngestExecutors

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 27 · function

```
int32 UE::CaptureManager::Private::GetNumberOfIngestExecutors()
```

AST · строки 27–41

```
29 Объявляет — const UCaptureManagerSettings* Settings = GetDefault<UCaptureManagerSettings>();
30 Вызывает check(Settings)
33 Объявляет — int32 NumExecutors = 1;
35 Если (Settings)
37   Записывает в NumExecutors значение Settings->NumIngestExecutors
40 Возвращает NumExecutors
```

<a id="sym-854958"></a>

## FCaptureManagerPanelController::MakeInstance

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 44 · function

```
TSharedPtr<FCaptureManagerPanelController> FCaptureManagerPanelController::MakeInstance()
```

AST · строки 44–50

```
47 Объявляет — TSharedPtr<FCaptureManagerPanelController> PanelController = MakeShared<FCaptureManagerPanelController>(FPrivateToken{});
48 Вызывает PanelController->CreateViews()
49 Возвращает PanelController
```

<a id="sym-854959"></a>

## FCaptureManagerPanelController::FCaptureManagerPanelController

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 52 · function

```
FCaptureManagerPanelController::FCaptureManagerPanelController(FPrivateToken InPrivateToken)
```

AST · строки 52–66

```
52 Инициализирует — : IngestPipelineManager(MakeShared<UE::CaptureManager::FIngestPipelineManager>()), UnrealEndpointManager(FModuleManager::LoadModuleChecked<FCaptureManagerUnrealEndpointModule>("CaptureManagerUnrealEndpoint").GetEndpointManager()), IngestJobSettingsManager(MakeShared<UE::CaptureManager::FIngestJobSettingsManager>())
57 Объявляет — using namespace UE::CaptureManager;
59 Объявляет — ULiveLinkDeviceSubsystem* Subsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>();
60 Вызывает Subsystem->OnDeviceAdded().AddRaw(this, &FCaptureManagerPanelController::OnDeviceAdded)
61 Вызывает Subsystem->OnDeviceRemoved().AddRaw(this, &FCaptureManagerPanelController::OnDeviceRemoved)
63 Записывает в UpdateTakeListManager значение FUpdateTakeListManager::Create()
65 Вызывает UnrealEndpointManager->Start()
```

<a id="sym-854960"></a>

## FCaptureManagerPanelController::~FCaptureManagerPanelController

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 68 · function

```
FCaptureManagerPanelController::~FCaptureManagerPanelController()
```

AST · строки 68–84

```
70 Если (FModuleManager::Get().IsModuleLoaded("LiveLinkDevice"))
72   Вызывает ILiveLinkDeviceModule::Get().OnSelectionChanged().Remove(DeviceSelectionChangedHandle)
74 Вызывает IngestJobDetailsView->OnFinishedChangingProperties().Remove(FinishedChangingPropertiesHandle)
76 Вызывает IngestJobProcessorWidget->OnJobsAdded().Unbind()
77 Вызывает IngestJobProcessorWidget->OnJobsRemoved().Unbind()
78 Вызывает IngestJobProcessorWidget->OnProcessingStateChanged().Unbind()
79 Вызывает IngestJobProcessorWidget->OnSelectionChanged().Unbind()
81 Записывает в UpdateTakeListManager значение nullptr
83 Вызывает UnrealEndpointManager->Stop()
```

<a id="sym-854961"></a>

## FCaptureManagerPanelController::CreateViews

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 86 · function

```
void FCaptureManagerPanelController::CreateViews()
```

AST · строки 86–93

```
88 Вызывает CreateIngestManagementViews()
90 Записывает в TakesView значение MakeShared<FTakesView>(AsShared())
92 Записывает в DeviceSelectionChangedHandle значение ILiveLinkDeviceModule::Get().OnSelectionChanged().AddSP(this, &FCaptureManagerPanelController::OnDeviceSelectionChanged)
```

<a id="sym-854962"></a>

## FCaptureManagerPanelController::CreateIngestManagementViews

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 95 · function

```
void FCaptureManagerPanelController::CreateIngestManagementViews()
```

AST · строки 95–109

```
97 Объявляет — using namespace UE::CaptureManager;
98 Объявляет — using namespace UE::CaptureManager::Private;
100 Объявляет — const int32 NumExecutors = GetNumberOfIngestExecutors();
101 Записывает в IngestJobProcessorWidget значение SNew(SIngestJobProcessor).NumExecutors(NumExecutors)
102 Записывает в IngestJobDetailsView значение CreateIngestJobDetailsView().ToSharedPtr()
103 Записывает в FinishedChangingPropertiesHandle значение IngestJobDetailsView->OnFinishedChangingProperties().AddRaw(this, &FCaptureManagerPanelController::OnFinishedEditingJobProperties)
105 Вызывает IngestJobProcessorWidget->OnJobsAdded().BindRaw(this, &FCaptureManagerPanelController::OnJobsAdded)
106 Вызывает IngestJobProcessorWidget->OnJobsRemoved().BindRaw(this, &FCaptureManagerPanelController::OnJobsRemoved)
107 Вызывает IngestJobProcessorWidget->OnProcessingStateChanged().BindRaw(this, &FCaptureManagerPanelController::OnProcessingStateChanged)
108 Вызывает IngestJobProcessorWidget->OnSelectionChanged().BindRaw(this, &FCaptureManagerPanelController::OnIngestJobSelectionChanged)
```

<a id="sym-854963"></a>

## FCaptureManagerPanelController::GetIngestJobProcessorWidget

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 111 · function

```
TSharedRef<UE::CaptureManager::SIngestJobProcessor> FCaptureManagerPanelController::GetIngestJobProcessorWidget() const
```

Возвращает результат IngestJobProcessorWidget.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает IngestJobProcessorWidget.ToSharedRef()
```

<a id="sym-854964"></a>

## FCaptureManagerPanelController::GetIngestJobDetailsWidget

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 116 · function

```
TSharedRef<SWidget> FCaptureManagerPanelController::GetIngestJobDetailsWidget() const
```

Возвращает результат IngestJobDetailsView.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает IngestJobDetailsView.ToSharedRef()
```

<a id="sym-854965"></a>

## FCaptureManagerPanelController::GetIngestPipelineManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 121 · function

```
TSharedRef<UE::CaptureManager::FIngestPipelineManager> FCaptureManagerPanelController::GetIngestPipelineManager() const
```

AST · строки 121–124

```
123 Возвращает IngestPipelineManager
```

<a id="sym-854966"></a>

## FCaptureManagerPanelController::GetIngestJobSettingsManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 126 · function

```
TSharedRef<UE::CaptureManager::FIngestJobSettingsManager> FCaptureManagerPanelController::GetIngestJobSettingsManager() const
```

AST · строки 126–129

```
128 Возвращает IngestJobSettingsManager
```

<a id="sym-854967"></a>

## FCaptureManagerPanelController::CreateIngestJobDetailsView

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 131 · function

```
TSharedRef<IDetailsView> FCaptureManagerPanelController::CreateIngestJobDetailsView()
```

AST · строки 131–157

```
133 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
135 Объявляет — FDetailsViewArgs DetailsViewArgs;
136 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
137 Записывает в DetailsViewArgs.bLockable значение false
138 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
139 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
140 Записывает в DetailsViewArgs.ViewIdentifier значение NAME_None
141 Записывает в DetailsViewArgs.bShowOptions значение false
142 Записывает в DetailsViewArgs.bAllowSearch значение false
144 Объявляет — TSharedRef<IDetailsView> MainPropertyView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
145 Вызывает MainPropertyView->SetObject(nullptr)
147 Вызывает MainPropertyView->SetIsPropertyReadOnlyDelegate( FIsPropertyReadOnly().CreateLambda( [](const FPropertyAndParent&) { return true; } ) )
156 Возвращает MainPropertyView
```

<a id="sym-854968"></a>

## FCaptureManagerPanelController::CreateIngestJobDetailsView::__anon02f454600102

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 150 · function

```
FCaptureManagerPanelController::CreateIngestJobDetailsView::__anon02f454600102(const FPropertyAndParent&)
```

Лямбда AST · строки 150–152

```
149 Захват лямбды — []
151 Возвращает true
```

<a id="sym-854969"></a>

## FCaptureManagerPanelController::GetTakesView

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 159 · function

```
TSharedPtr<STakesView> FCaptureManagerPanelController::GetTakesView() const
```

AST · строки 159–162

```
161 Возвращает TakesView->TakesTileView
```

<a id="sym-854970"></a>

## FCaptureManagerPanelController::GetCaptureDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 164 · function

```
TObjectPtr<ULiveLinkDevice> FCaptureManagerPanelController::GetCaptureDevice(FGuid InDeviceId) const
```

AST · строки 164–181

```
166 Объявляет — ULiveLinkDeviceSubsystem* Subsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>();
168 Если (IsValid(Subsystem))
170   Объявляет — const TObjectPtr<ULiveLinkDevice>* DevicePtr = Subsystem->GetDeviceMap().Find(InDeviceId);
172   Если (DevicePtr)
174     Объявляет — TObjectPtr<ULiveLinkDevice> Device = *DevicePtr;
175     Вызывает check(Device->Implements<ULiveLinkDeviceCapability_Ingest>())
176     Возвращает Device
180 Возвращает nullptr
```

<a id="sym-854971"></a>

## FCaptureManagerPanelController::GetCaptureDevices

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 183 · function

```
TArray<TObjectPtr<ULiveLinkDevice>> FCaptureManagerPanelController::GetCaptureDevices() const
```

AST · строки 183–204

```
185 Объявляет — ULiveLinkDeviceSubsystem* Subsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>();
187 Объявляет — TArray<TObjectPtr<ULiveLinkDevice>> CaptureDevices;
188 Если (IsValid(Subsystem))
190   Перебор — for (const TPair<FGuid, TObjectPtr<ULiveLinkDevice>>& DevicePair : Subsystem->GetDeviceMap())
192     Объявляет — TObjectPtr<ULiveLinkDevice> Device = DevicePair.Value;
194     Если (!Device->Implements<ULiveLinkDeviceCapability_Ingest>())
196       Переходит к следующей итерации — continue;
199     Вызывает CaptureDevices.Add(MoveTemp(Device))
203 Возвращает CaptureDevices
```

<a id="sym-854972"></a>

## FCaptureManagerPanelController::GetUpdateTakeListManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 206 · function

```
TSharedRef<FUpdateTakeListManager> FCaptureManagerPanelController::GetUpdateTakeListManager() const
```

Возвращает результат UpdateTakeListManager.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает UpdateTakeListManager.ToSharedRef()
```

<a id="sym-854973"></a>

## FCaptureManagerPanelController::OnDeviceSelectionChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 211 · function

```
void FCaptureManagerPanelController::OnDeviceSelectionChanged(ULiveLinkDevice * InDevice)
```

Передаёт управление TakesView->DeviceSelectionChanged с аргументами InDevice. Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает TakesView->DeviceSelectionChanged(InDevice)
```

<a id="sym-854974"></a>

## FCaptureManagerPanelController::OnDeviceAdded

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 216 · function

```
void FCaptureManagerPanelController::OnDeviceAdded(FGuid InDeviceId,ULiveLinkDevice * InDevice)
```

AST · строки 216–251

```
218 Если (!InDevice->Implements<ULiveLinkDeviceCapability_Ingest>())
220   Завершает вызов без значения
223 Если (InDevice->Implements<ULiveLinkDeviceCapability_Connection>())
225   Объявляет — UConnectionDelegate* Delegate = ILiveLinkDeviceCapability_Connection::Execute_GetConnectionDelegate(InDevice);
226   Вызывает Delegate->ConnectionChanged.AddSP(AsShared(), &FCaptureManagerPanelController::OnReachableEvent, InDeviceId)
229 Вызывает TakesView->CaptureDeviceAdded(InDevice)
231 Если (SourcesReachableMap.Contains(InDeviceId) && SourcesReachableMap[InDeviceId])
233   Вызывает TakesView->CaptureDeviceStarted(InDeviceId)
235 Иначе
235   Если (!SourcesReachableMap.Contains(InDeviceId))
237     Объявляет — ELiveLinkDeviceConnectionStatus ConnectionStatus = ILiveLinkDeviceCapability_Connection::Execute_GetConnectionStatus(InDevice);
239     Объявляет — bool bConnectionStatus = ConnectionStatus == ELiveLinkDeviceConnectionStatus::Connected;
240     Вызывает SourcesReachableMap.Add(InDeviceId, bConnectionStatus)
242     Если (ConnectionStatus == ELiveLinkDeviceConnectionStatus::Connected)
244       Вызывает TakesView->CaptureDeviceStarted(InDeviceId)
246     Иначе
248       Вызывает ILiveLinkDeviceCapability_Connection::Execute_Connect(InDevice)
```

<a id="sym-854975"></a>

## FCaptureManagerPanelController::OnDeviceRemoved

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 253 · function

```
void FCaptureManagerPanelController::OnDeviceRemoved(FGuid InDeviceId,ULiveLinkDevice * InDevice)
```

AST · строки 253–268

```
255 Если (!InDevice->Implements<ULiveLinkDeviceCapability_Ingest>())
257   Завершает вызов без значения
260 Если (InDevice->Implements<ULiveLinkDeviceCapability_Connection>())
262   Объявляет — UConnectionDelegate* Delegate = ILiveLinkDeviceCapability_Connection::Execute_GetConnectionDelegate(InDevice);
263   Вызывает Delegate->ConnectionChanged.RemoveAll(this)
266 Вызывает TakesView->CaptureDeviceRemoved(InDevice)
267 Вызывает SourcesReachableMap.Remove(InDeviceId)
```

<a id="sym-854976"></a>

## FCaptureManagerPanelController::OnReachableEvent

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 270 · function

```
void FCaptureManagerPanelController::OnReachableEvent(ELiveLinkDeviceConnectionStatus InStatus,FGuid InDeviceId)
```

AST · строки 270–286

```
272 Объявляет — using namespace UE::CaptureManager;
274 Объявляет — bool ConnectionStatus = InStatus == ELiveLinkDeviceConnectionStatus::Connected;
275 Вызывает SourcesReachableMap.Add(InDeviceId, ConnectionStatus)
277 Если (ConnectionStatus)
279   Вызывает TakesView->CaptureDeviceStarted(InDeviceId)
281 Иначе
283   Вызывает IngestJobProcessorWidget->RemoveJobsForDevice(InDeviceId)
284   Вызывает TakesView->CaptureDeviceStopped(InDeviceId)
```

<a id="sym-854977"></a>

## FCaptureManagerPanelController::OnJobsAdded

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 288 · function

```
void FCaptureManagerPanelController::OnJobsAdded(TArray<TSharedRef<UE::CaptureManager::FIngestJob>> IngestJobs)
```

AST · строки 288–296

```
290 Объявляет — using namespace UE::CaptureManager;
292 Перебор — for (const TSharedRef<FIngestJob>& IngestJob : IngestJobs)
294   Вызывает IngestJobSettingsManager->ApplyJobSpecificSettings(IngestJob->GetGuid(), IngestJob->GetSettings())
```

<a id="sym-854978"></a>

## FCaptureManagerPanelController::OnJobsRemoved

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 298 · function

```
void FCaptureManagerPanelController::OnJobsRemoved(const TArray<FGuid> JobGuids)
```

AST · строки 298–311

```
300 Объявляет — const int32 NumRemoved = IngestJobSettingsManager->RemoveSettings(JobGuids);
302 Если (NumRemoved != JobGuids.Num())
304   Вызывает UE_LOGF( LogCaptureManagerPanelController, Warning, "Some ingest job settings were not removed from the settings manager (%d out of %d removed)", NumRemoved, JobGuids.Num() )
```

<a id="sym-854979"></a>

## FCaptureManagerPanelController::OnProcessingStateChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 313 · function

```
void FCaptureManagerPanelController::OnProcessingStateChanged(const UE::CaptureManager::FIngestJobProcessor::EProcessingState ProcessingState)
```

AST · строки 313–342

```
315 Объявляет — using namespace UE::CaptureManager;
317 Вызывает check(IngestJobDetailsView)
318 Вызывает check(TakesView)
319 Вызывает check(TakesView->TakesTileView)
321 Объявляет — const bool bIsProcessing = ProcessingState == FIngestJobProcessor::EProcessingState::Processing;
323 Вызывает AsyncTask( ENamedThreads::GameThread, [bIsProcessing, Controller = SharedThis(this)]() { Controller->IngestJobDetailsView->SetIsPropertyReadOnlyDelegate( FIsPropertyReadOnly().CreateLambda( [bIsProcessing] (const FPropertyAndParent&) { return bIsProcessing; } ) ); // We disable the "Add to Queue" button, as we currently do not allow editing of job settings while processing is running. This means // it does not really make sense to add a job to the queue unless its preset settings are perfect (you don't want to edit them). Controller->TakesView->TakesTileView->SetAddToQueueButtonEnabled(!bIsProcessing); } )
```

<a id="sym-854980"></a>

## FCaptureManagerPanelController::OnProcessingStateChanged::__anon02f454600202

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 326 · function

```
FCaptureManagerPanelController::OnProcessingStateChanged::__anon02f454600202()
```

Лямбда AST · строки 326–340

```
325 Захват лямбды — [bIsProcessing, Controller = SharedThis(this)]
327 Вызывает Controller->IngestJobDetailsView->SetIsPropertyReadOnlyDelegate( FIsPropertyReadOnly().CreateLambda( [bIsProcessing] (const FPropertyAndParent&) { return bIsProcessing; } ) )
339 Вызывает Controller->TakesView->TakesTileView->SetAddToQueueButtonEnabled(!bIsProcessing)
```

<a id="sym-854981"></a>

## FCaptureManagerPanelController::OnProcessingStateChanged::__anon02f454600202::__anon02f454600302

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 331 · function

```
FCaptureManagerPanelController::OnProcessingStateChanged::__anon02f454600202::__anon02f454600302(const FPropertyAndParent&)
```

Лямбда AST · строки 331–333

```
329 Захват лямбды — [bIsProcessing]
332 Возвращает bIsProcessing
```

<a id="sym-854982"></a>

## FCaptureManagerPanelController::OnFinishedEditingJobProperties

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 344 · function

```
void FCaptureManagerPanelController::OnFinishedEditingJobProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 344–381

```
346 Объявляет — using namespace UE::CaptureManager;
348 Цикл — for (int32 Index = 0; Index < PropertyChangedEvent.GetNumObjectsBeingEdited(); Index++)
350   Если (const UIngestJobSettings* Settings = Cast<const UIngestJobSettings>(PropertyChangedEvent.GetObjectBeingEdited(Index)))
353     Вызывает check(!Settings->UploadHostName.IsEmpty())
356     Объявляет — FIngestJob::FSettings IngestJobSettings = { .WorkingDirectory = Settings->WorkingDirectory.Path, .DownloadFolder = Settings->DownloadFolder.Path, .VideoSettings = { .Format = Settings->ImageFormat, .FileNamePrefix = Settings->ImageFileNamePrefix, .ImagePixelFormat = Settings->ImagePixelFormat, .ImageRotation = Settings->ImageRotation }, .AudioSettings = { .Format = Settings->AudioFormat, .FileNamePrefix = Settings->AudioFileNamePrefix }, .UploadHostName = Settings->UploadHostName };
375     Если (!IngestJobProcessorWidget->SetJobSettings(Settings->JobGuid, MoveTemp(IngestJobSettings)))
377       Вызывает UE_LOGF(LogCaptureManagerPanelController, Warning, "Failed to update job settings. Job may not exist or may already be in progress")
```

<a id="sym-854983"></a>

## FCaptureManagerPanelController::OnIngestJobSelectionChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 383 · function

```
void FCaptureManagerPanelController::OnIngestJobSelectionChanged(const TArray<FGuid> & InJobGuids)
```

AST · строки 383–416

```
385 Объявляет — using namespace UE::CaptureManager;
387 Вызывает check(IngestJobDetailsView)
389 Объявляет — TArray<TWeakObjectPtr<UIngestJobSettings>> SettingsForJobs = IngestJobSettingsManager->GetSettings(InJobGuids);
391 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsForDetailsView;
392 Вызывает ObjectsForDetailsView.Reserve(SettingsForJobs.Num())
394 Перебор — for (TWeakObjectPtr<UIngestJobSettings> SettingsForJob : SettingsForJobs)
396   Вызывает ObjectsForDetailsView.Emplace(SettingsForJob)
399 Объявляет — const bool bIsProcessing = IngestJobProcessorWidget->IsProcessing();
401 Вызывает AsyncTask( ENamedThreads::GameThread, [DetailsView = IngestJobDetailsView, Objects = MoveTemp(ObjectsForDetailsView), bIsProcessing]() { DetailsView->SetObjects(Objects); DetailsView->SetIsPropertyReadOnlyDelegate( FIsPropertyReadOnly().CreateLambda( [bIsProcessing](const FPropertyAndParent&) { return bIsProcessing; } ) ); } )
```

<a id="sym-854984"></a>

## FCaptureManagerPanelController::OnIngestJobSelectionChanged::__anon02f454600402

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 404 · function

```
FCaptureManagerPanelController::OnIngestJobSelectionChanged::__anon02f454600402()
```

Лямбда AST · строки 404–414

```
403 Захват лямбды — [DetailsView = IngestJobDetailsView, Objects = MoveTemp(ObjectsForDetailsView), bIsProcessing]
405 Вызывает DetailsView->SetObjects(Objects)
406 Вызывает DetailsView->SetIsPropertyReadOnlyDelegate( FIsPropertyReadOnly().CreateLambda( [bIsProcessing](const FPropertyAndParent&) { return bIsProcessing; } ) )
```

<a id="sym-854985"></a>

## FCaptureManagerPanelController::OnIngestJobSelectionChanged::__anon02f454600402::__anon02f454600502

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.cpp, строка 409 · function

```
FCaptureManagerPanelController::OnIngestJobSelectionChanged::__anon02f454600402::__anon02f454600502(const FPropertyAndParent&)
```

Лямбда AST · строки 409–411

```
408 Захват лямбды — [bIsProcessing]
410 Возвращает bIsProcessing
```

<a id="sym-854986"></a>

## FCaptureManagerPanelController::FPrivateToken::FPrivateToken

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.h, строка 42 · prototype

```
FCaptureManagerPanelController::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-854987"></a>

## FCaptureManagerPanelController::MakeInstance

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.h, строка 45 · prototype

```
TSharedPtr<FCaptureManagerPanelController> FCaptureManagerPanelController::MakeInstance()
```

[Разбор связанной реализации](symbols-0855.md#sym-854958)

<a id="sym-854988"></a>

## FCaptureManagerPanelController::FCaptureManagerPanelController

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.h, строка 47 · prototype

```
FCaptureManagerPanelController::FCaptureManagerPanelController(FPrivateToken InPrivateToken)
```

[Разбор связанной реализации](symbols-0855.md#sym-854959)

<a id="sym-854989"></a>

## FCaptureManagerPanelController::~FCaptureManagerPanelController

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.h, строка 48 · prototype

```
FCaptureManagerPanelController::~FCaptureManagerPanelController()
```

[Разбор связанной реализации](symbols-0855.md#sym-854960)

<a id="sym-854990"></a>

## FCaptureManagerPanelController::GetTakesView

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.h, строка 50 · prototype

```
TSharedPtr<STakesView> FCaptureManagerPanelController::GetTakesView() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854969)

<a id="sym-854991"></a>

## FCaptureManagerPanelController::GetIngestJobProcessorWidget

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.h, строка 52 · prototype

```
TSharedRef<UE::CaptureManager::SIngestJobProcessor> FCaptureManagerPanelController::GetIngestJobProcessorWidget() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854963)

<a id="sym-854992"></a>

## FCaptureManagerPanelController::GetIngestJobDetailsWidget

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.h, строка 53 · prototype

```
TSharedRef<SWidget> FCaptureManagerPanelController::GetIngestJobDetailsWidget() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854964)

<a id="sym-854993"></a>

## FCaptureManagerPanelController::GetIngestPipelineManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.h, строка 54 · prototype

```
TSharedRef<UE::CaptureManager::FIngestPipelineManager> FCaptureManagerPanelController::GetIngestPipelineManager() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854965)

<a id="sym-854994"></a>

## FCaptureManagerPanelController::GetIngestJobSettingsManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.h, строка 55 · prototype

```
TSharedRef<UE::CaptureManager::FIngestJobSettingsManager> FCaptureManagerPanelController::GetIngestJobSettingsManager() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854966)

<a id="sym-854995"></a>

## FCaptureManagerPanelController::GetCaptureDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.h, строка 57 · prototype

```
TObjectPtr<ULiveLinkDevice> FCaptureManagerPanelController::GetCaptureDevice(FGuid InDeviceId) const
```

[Разбор связанной реализации](symbols-0855.md#sym-854970)

<a id="sym-854996"></a>

## FCaptureManagerPanelController::GetCaptureDevices

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.h, строка 58 · prototype

```
TArray<TObjectPtr<ULiveLinkDevice>> FCaptureManagerPanelController::GetCaptureDevices() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854971)

<a id="sym-854997"></a>

## FCaptureManagerPanelController::GetUpdateTakeListManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.h, строка 60 · prototype

```
TSharedRef<FUpdateTakeListManager> FCaptureManagerPanelController::GetUpdateTakeListManager() const
```

[Разбор связанной реализации](symbols-0855.md#sym-854972)

<a id="sym-854998"></a>

## FCaptureManagerPanelController::OnDeviceSelectionChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.h, строка 64 · prototype

```
void FCaptureManagerPanelController::OnDeviceSelectionChanged(ULiveLinkDevice * InDevice)
```

[Разбор связанной реализации](symbols-0855.md#sym-854973)

<a id="sym-854999"></a>

## FCaptureManagerPanelController::OnDeviceAdded

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.h, строка 65 · prototype

```
void FCaptureManagerPanelController::OnDeviceAdded(FGuid InDeviceId,ULiveLinkDevice * InDevice)
```

[Разбор связанной реализации](symbols-0855.md#sym-854974)

<a id="sym-855000"></a>

## FCaptureManagerPanelController::OnDeviceRemoved

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.h, строка 66 · prototype

```
void FCaptureManagerPanelController::OnDeviceRemoved(FGuid InDeviceId,ULiveLinkDevice * InDevice)
```

[Разбор связанной реализации](symbols-0855.md#sym-854975)

