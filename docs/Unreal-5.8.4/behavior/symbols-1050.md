# Записи 1049001–1050000

[По модулям](README.md) · [Предыдущий том](symbols-1049.md) · [Следующий том](symbols-1051.md)

<a id="sym-1049001"></a>

## LandscapeEditorUtils::SetHeightmapData

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.cpp, строка 4400 · function

```
bool LandscapeEditorUtils::SetHeightmapData(ALandscapeProxy * Landscape,const TArray<uint16> & Data)
```

AST · строки 4400–4412

```
4402 Объявляет — FIntRect ComponentsRect = Landscape->GetBoundingRect() + Landscape->GetSectionBase();
4404 Если (Data.Num() == (1 + ComponentsRect.Width())*(1 + ComponentsRect.Height()))
4406   Объявляет — FHeightmapAccessor<false> HeightmapAccessor(Landscape->GetLandscapeInfo());
4407   Вызывает HeightmapAccessor.SetData(ComponentsRect.Min.X, ComponentsRect.Min.Y, ComponentsRect.Max.X, ComponentsRect.Max.Y, Data.GetData())
4408   Возвращает true
4411 Возвращает false
```

<a id="sym-1049002"></a>

## LandscapeEditorUtils::SetWeightmapData

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.cpp, строка 4414 · function

```
bool LandscapeEditorUtils::SetWeightmapData(ALandscapeProxy * Landscape,ULandscapeLayerInfoObject * LayerObject,const TArray<uint8> & Data)
```

AST · строки 4414–4426

```
4416 Объявляет — FIntRect ComponentsRect = Landscape->GetBoundingRect() + Landscape->GetSectionBase();
4418 Если (Data.Num() == (1 + ComponentsRect.Width())*(1 + ComponentsRect.Height()))
4420   Объявляет — TAlphamapAccessor</*bInUseInterp = */false> AlphamapAccessor(Landscape->GetLandscapeInfo(), LayerObject);
4421   Вызывает AlphamapAccessor.SetData(ComponentsRect.Min.X, ComponentsRect.Min.Y, ComponentsRect.Max.X, ComponentsRect.Max.Y, Data.GetData(), ELandscapeLayerPaintingRestriction::None)
4422   Возвращает true
4425 Возвращает false
```

<a id="sym-1049003"></a>

## FLandscapeTargetListInfo::GetLayerName

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.cpp, строка 4428 · function

```
FName FLandscapeTargetListInfo::GetLayerName() const
```

AST · строки 4428–4431

```
4430 Возвращает LayerInfoObj.IsValid() ? LayerInfoObj->GetLayerName() : LayerName
```

<a id="sym-1049004"></a>

## FEdModeLandscape::FInputProcessor::StartTrackingInput

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.cpp, строка 4433 · function

```
void FEdModeLandscape::FInputProcessor::StartTrackingInput()
```

Границы Ctags · строки 4433–4439

```
4435 Если (FSlateApplication::IsInitialized())
4437   Вызывает FSlateApplication::Get().RegisterInputPreProcessor(AsShared())
```

<a id="sym-1049005"></a>

## FEdModeLandscape::FInputProcessor::StopTrackingInput

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.cpp, строка 4441 · function

```
void FEdModeLandscape::FInputProcessor::StopTrackingInput()
```

Границы Ctags · строки 4441–4447

```
4443 Если (FSlateApplication::IsInitialized())
4445   Вызывает FSlateApplication::Get().UnregisterInputPreProcessor(AsShared())
```

<a id="sym-1049006"></a>

## FEdModeLandscape::FInputProcessor::HandleKeyDownEvent

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.cpp, строка 4449 · function

```
bool FEdModeLandscape::FInputProcessor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

Границы Ctags · строки 4449–4455

```
4451 Записывает в bIsShiftDown значение SlateApp.GetModifierKeys().IsShiftDown()
4452 Записывает в bIsCtrlDown значение SlateApp.GetModifierKeys().IsControlDown()
4454 Возвращает false
```

<a id="sym-1049007"></a>

## FEdModeLandscape::FInputProcessor::HandleKeyUpEvent

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.cpp, строка 4457 · function

```
bool FEdModeLandscape::FInputProcessor::HandleKeyUpEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

Границы Ctags · строки 4457–4463

```
4459 Записывает в bIsShiftDown значение SlateApp.GetModifierKeys().IsShiftDown()
4460 Записывает в bIsCtrlDown значение SlateApp.GetModifierKeys().IsControlDown()
4462 Возвращает false
```

<a id="sym-1049008"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 39 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLandscapeEdMode,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1049009"></a>

## FLandscapeToolMode::FLandscapeToolMode

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 64 · function

```
FLandscapeToolMode::FLandscapeToolMode(FName InToolModeName,ELandscapeToolTargetTypeFlags InSupportedTargetTypes)
```

AST · строки 64–68

```
65 Инициализирует — : ToolModeName(InToolModeName) , SupportedTargetTypes(InSupportedTargetTypes)
67 Пустое тело функции.
```

<a id="sym-1049010"></a>

## FLandscapeTargetListInfo::FLandscapeTargetListInfo

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 85 · function

```
FLandscapeTargetListInfo::FLandscapeTargetListInfo(FText InTargetLayerDisplayName,ELandscapeToolTargetType InTargetType,const FLandscapeInfoLayerSettings & InLayerSettings,int32 InLayerIndex,bool bInIsLayerReferencedByMaterial)
```

AST · строки 85–97

```
86 Инициализирует — : TargetLayerDisplayName(InTargetLayerDisplayName) , TargetType(InTargetType) , LandscapeInfo(InLayerSettings.Owner->GetLandscapeInfo()) , LayerInfoObj(InLayerSettings.LayerInfoObj) , LayerName(InLayerSettings.LayerName) , Owner(InLayerSettings.Owner) , ThumbnailMIC(InLayerSettings.ThumbnailMIC) , DebugColorChannel(InLayerSettings.DebugColorChannel) , LayerIndex(InLayerIndex) , bIsLayerReferencedByMaterial(bInIsLayerReferencedByMaterial)
96 Пустое тело функции.
```

<a id="sym-1049011"></a>

## FLandscapeTargetListInfo::FLandscapeTargetListInfo

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 99 · function

```
FLandscapeTargetListInfo::FLandscapeTargetListInfo(FText InTargetLayerDisplayName,ELandscapeToolTargetType InTargetType,ULandscapeInfo * InLandscapeInfo,int32 InLayerIndex,bool bInIsLayerReferencedByMaterial)
```

AST · строки 99–110

```
100 Инициализирует — : TargetLayerDisplayName(InTargetLayerDisplayName) , TargetType(InTargetType) , LandscapeInfo(InLandscapeInfo) , LayerInfoObj(nullptr) , LayerName(NAME_None) , Owner(nullptr) , ThumbnailMIC(nullptr) , LayerIndex(InLayerIndex) , bIsLayerReferencedByMaterial(bInIsLayerReferencedByMaterial)
109 Пустое тело функции.
```

<a id="sym-1049012"></a>

## FLandscapeTargetListInfo::GetLandscapeInfoLayerIndex

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 112 · function

```
int32 FLandscapeTargetListInfo::GetLandscapeInfoLayerIndex() const
```

AST · строки 112–129

```
114 Объявляет — int32 Index = INDEX_NONE;
116 Если (TargetType == ELandscapeToolTargetType::Weightmap)
118   Если (LayerInfoObj.IsValid())
120     Записывает в Index значение LandscapeInfo->GetLayerInfoIndex(LayerInfoObj.Get(), Owner.Get())
122   Иначе
124     Записывает в Index значение LandscapeInfo->GetLayerInfoIndex(LayerName, Owner.Get())
128 Возвращает Index
```

<a id="sym-1049013"></a>

## FLandscapeTargetListInfo::GetLandscapeInfoLayerSettings

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 131 · function

```
FLandscapeInfoLayerSettings * FLandscapeTargetListInfo::GetLandscapeInfoLayerSettings() const
```

AST · строки 131–141

```
133 Объявляет — int32 Index = GetLandscapeInfoLayerIndex();
135 Если (Index != INDEX_NONE)
137   Возвращает &LandscapeInfo->Layers[Index]
140 Возвращает nullptr
```

<a id="sym-1049014"></a>

## FLandscapeTargetListInfo::GetTargetLayerSettings

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 143 · function

```
const FLandscapeTargetLayerSettings * FLandscapeTargetListInfo::GetTargetLayerSettings() const
```

AST · строки 143–161

```
145 Если (TargetType == ELandscapeToolTargetType::Weightmap)
147   Вызывает check(LayerInfoObj.IsValid())
148   Объявляет — ALandscapeProxy* Proxy = LandscapeInfo->GetLandscapeProxy();
149   Вызывает check(Proxy != nullptr)
150   Объявляет — const FName* TargetLayerName = Proxy->GetTargetLayers().FindKey(FLandscapeTargetLayerSettings(LayerInfoObj.Get()));
151   Если (TargetLayerName)
153     Возвращает Proxy->GetTargetLayers().Find(*TargetLayerName)
155   Иначе
157     Возвращает &Proxy->AddTargetLayer(LayerInfoObj->GetLayerName(), FLandscapeTargetLayerSettings(LayerInfoObj.Get()))
160 Возвращает nullptr
```

<a id="sym-1049015"></a>

## FLandscapeTargetListInfo::GetLayerName

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 163 · prototype

```
FName FLandscapeTargetListInfo::GetLayerName() const
```

[Разбор связанной реализации](symbols-1050.md#sym-1049003)

<a id="sym-1049016"></a>

## FLandscapeTargetListInfo::GetReimportFilePath

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 165 · function

```
FString FLandscapeTargetListInfo::GetReimportFilePath() const
```

AST · строки 165–187

```
167 Если (TargetType == ELandscapeToolTargetType::Weightmap)
169   Объявляет — const FLandscapeTargetLayerSettings* EditorLayerSettings = GetTargetLayerSettings();
170   Вызывает check(EditorLayerSettings)
171   Возвращает EditorLayerSettings->ReimportLayerFilePath
173 Иначе
175   Если (LandscapeInfo.IsValid())
177     Объявляет — ALandscapeProxy* LandscapeProxy = LandscapeInfo->GetLandscapeProxy();
179     Если (LandscapeProxy)
181       Возвращает LandscapeProxy->ReimportHeightmapFilePath
185   Возвращает FString(TEXT(""))
```

<a id="sym-1049017"></a>

## FLandscapeTargetListInfo::SetReimportFilePath

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 189 · function

```
void FLandscapeTargetListInfo::SetReimportFilePath(const FString & InNewPath)
```

AST · строки 189–215

```
191 Если (TargetType == ELandscapeToolTargetType::Weightmap)
193   Вызывает check(LayerInfoObj.IsValid())
194   Объявляет — ALandscapeProxy* Proxy = LandscapeInfo->GetLandscapeProxy();
195   Объявляет — const FName* TargetLayerName = Proxy->GetTargetLayers().FindKey(FLandscapeTargetLayerSettings(LayerInfoObj.Get()));
196   Если (TargetLayerName)
198     Объявляет — FLandscapeTargetLayerSettings LayerSettings = *Proxy->GetTargetLayers().Find(*TargetLayerName);
199     Записывает в LayerSettings.ReimportLayerFilePath значение InNewPath
200     Вызывает Proxy->UpdateTargetLayer(*TargetLayerName, LayerSettings)
203 Иначе
205   Если (LandscapeInfo.IsValid())
207     Объявляет — ALandscapeProxy* LandscapeProxy = LandscapeInfo->GetLandscapeProxy();
209     Если (LandscapeProxy)
211       Записывает в LandscapeProxy->ReimportHeightmapFilePath значение InNewPath
```

<a id="sym-1049018"></a>

## FLandscapeListInfo::FLandscapeListInfo

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 227 · function

```
FLandscapeListInfo::FLandscapeListInfo(const TCHAR * InName,ULandscapeInfo * InInfo,int32 InComponentQuads,int32 InNumSubsections,int32 InWidth,int32 InHeight)
```

AST · строки 227–235

```
228 Инициализирует — : LandscapeName(InName) , Info(InInfo) , ComponentQuads(InComponentQuads) , NumSubsections(InNumSubsections) , Width(InWidth) , Height(InHeight)
234 Пустое тело функции.
```

<a id="sym-1049019"></a>

## FEdModeLandscape::CopyDataToGizmo

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 295 · prototype

```
void FEdModeLandscape::CopyDataToGizmo()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049443)

<a id="sym-1049020"></a>

## FEdModeLandscape::PasteDataFromGizmo

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 296 · prototype

```
void FEdModeLandscape::PasteDataFromGizmo()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049444)

<a id="sym-1049021"></a>

## FEdModeLandscape::ShowSplineProperties

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 300 · prototype

```
void FEdModeLandscape::ShowSplineProperties()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049749)

<a id="sym-1049022"></a>

## FEdModeLandscape::HasSelectedSplineSegments

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 301 · prototype

```
bool FEdModeLandscape::HasSelectedSplineSegments() const
```

[Разбор связанной реализации](symbols-1050.md#sym-1049745)

<a id="sym-1049023"></a>

## FEdModeLandscape::HasAdjacentLinearSplineConnection

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 302 · prototype

```
bool FEdModeLandscape::HasAdjacentLinearSplineConnection(ESplineNavigationFlags Flags) const
```

[Разбор связанной реализации](symbols-1050.md#sym-1049746)

<a id="sym-1049024"></a>

## FEdModeLandscape::HasEndLinearSplineConnection

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 303 · prototype

```
bool FEdModeLandscape::HasEndLinearSplineConnection(ESplineNavigationFlags Flags) const
```

[Разбор связанной реализации](symbols-1050.md#sym-1049747)

<a id="sym-1049025"></a>

## FEdModeLandscape::FlipSelectedSplineSegments

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 304 · prototype

```
void FEdModeLandscape::FlipSelectedSplineSegments()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049748)

<a id="sym-1049026"></a>

## FEdModeLandscape::GetSelectedSplineOwners

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 305 · prototype

```
void FEdModeLandscape::GetSelectedSplineOwners(TSet<AActor * > & SelectedSplineOwners) const
```

[Разбор связанной реализации](symbols-1050.md#sym-1049750)

<a id="sym-1049027"></a>

## FEdModeLandscape::SelectAllSplineControlPoints

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 306 · prototype

```
void FEdModeLandscape::SelectAllSplineControlPoints(ESplineNavigationFlags Flags)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049751)

<a id="sym-1049028"></a>

## FEdModeLandscape::SelectAllSplineSegments

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 307 · prototype

```
void FEdModeLandscape::SelectAllSplineSegments(ESplineNavigationFlags Flags)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049752)

<a id="sym-1049029"></a>

## FEdModeLandscape::SelectAllConnectedSplineControlPoints

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 308 · prototype

```
void FEdModeLandscape::SelectAllConnectedSplineControlPoints()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049753)

<a id="sym-1049030"></a>

## FEdModeLandscape::SelectAllConnectedSplineSegments

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 309 · prototype

```
void FEdModeLandscape::SelectAllConnectedSplineSegments()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049754)

<a id="sym-1049031"></a>

## FEdModeLandscape::SelectAdjacentLinearSplineElement

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 310 · prototype

```
void FEdModeLandscape::SelectAdjacentLinearSplineElement(ESplineNavigationFlags Flags) const
```

[Разбор связанной реализации](symbols-1050.md#sym-1049755)

<a id="sym-1049032"></a>

## FEdModeLandscape::SelectEndLinearSplineElement

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 311 · prototype

```
void FEdModeLandscape::SelectEndLinearSplineElement(ESplineNavigationFlags Flags) const
```

[Разбор связанной реализации](symbols-1050.md#sym-1049756)

<a id="sym-1049033"></a>

## FEdModeLandscape::SelectSplineControlPointsFromCurrentSegmentSelection

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 312 · prototype

```
void FEdModeLandscape::SelectSplineControlPointsFromCurrentSegmentSelection() const
```

[Разбор связанной реализации](symbols-1050.md#sym-1049757)

<a id="sym-1049034"></a>

## FEdModeLandscape::SelectSplineSegmentsFromCurrentControlPointSelection

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 313 · prototype

```
void FEdModeLandscape::SelectSplineSegmentsFromCurrentControlPointSelection() const
```

[Разбор связанной реализации](symbols-1050.md#sym-1049758)

<a id="sym-1049035"></a>

## FEdModeLandscape::SplineMoveToCurrentLevel

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 314 · prototype

```
void FEdModeLandscape::SplineMoveToCurrentLevel()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049759)

<a id="sym-1049036"></a>

## FEdModeLandscape::CanMoveSplineToCurrentLevel

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 315 · prototype

```
bool FEdModeLandscape::CanMoveSplineToCurrentLevel() const
```

[Разбор связанной реализации](symbols-1050.md#sym-1049760)

<a id="sym-1049037"></a>

## FEdModeLandscape::UpdateSplineMeshLevels

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 316 · prototype

```
void FEdModeLandscape::UpdateSplineMeshLevels()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049761)

<a id="sym-1049038"></a>

## FEdModeLandscape::SetbUseAutoRotateOnJoin

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 317 · prototype

```
void FEdModeLandscape::SetbUseAutoRotateOnJoin(bool InbAutoRotateOnJoin)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049762)

<a id="sym-1049039"></a>

## FEdModeLandscape::GetbUseAutoRotateOnJoin

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 318 · prototype

```
bool FEdModeLandscape::GetbUseAutoRotateOnJoin()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049763)

<a id="sym-1049040"></a>

## FEdModeLandscape::SetbAlwaysRotateForward

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 319 · prototype

```
void FEdModeLandscape::SetbAlwaysRotateForward(bool InbAlwaysRotateForward)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049764)

<a id="sym-1049041"></a>

## FEdModeLandscape::GetbAlwaysRotateForward

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 320 · prototype

```
bool FEdModeLandscape::GetbAlwaysRotateForward()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049765)

<a id="sym-1049042"></a>

## FEdModeLandscape::ApplyRampTool

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 323 · prototype

```
void FEdModeLandscape::ApplyRampTool()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049672)

Комментарий исходника

```
UI callbacks for ramp tool
```

<a id="sym-1049043"></a>

## FEdModeLandscape::CanApplyRampTool

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 324 · prototype

```
bool FEdModeLandscape::CanApplyRampTool()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049673)

<a id="sym-1049044"></a>

## FEdModeLandscape::ResetRampTool

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 325 · prototype

```
void FEdModeLandscape::ResetRampTool()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049674)

<a id="sym-1049045"></a>

## FEdModeLandscape::ApplyMirrorTool

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 328 · prototype

```
void FEdModeLandscape::ApplyMirrorTool()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049562)

Комментарий исходника

```
UI callbacks for mirror tool
```

<a id="sym-1049046"></a>

## FEdModeLandscape::CenterMirrorTool

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 329 · prototype

```
void FEdModeLandscape::CenterMirrorTool()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049563)

<a id="sym-1049047"></a>

## FEdModeLandscape::FEdModeLandscape

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 332 · prototype

```
FEdModeLandscape::FEdModeLandscape()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048840)

Комментарий исходника

```
Constructor
```

<a id="sym-1049048"></a>

## FEdModeLandscape::InitializeBrushes

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 335 · prototype

```
void FEdModeLandscape::InitializeBrushes()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049337)

Комментарий исходника

```
Initialization
```

<a id="sym-1049049"></a>

## FEdModeLandscape::InitializeTool_Paint

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 336 · prototype

```
void FEdModeLandscape::InitializeTool_Paint()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049634)

<a id="sym-1049050"></a>

## FEdModeLandscape::InitializeTool_Smooth

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 337 · prototype

```
void FEdModeLandscape::InitializeTool_Smooth()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049635)

<a id="sym-1049051"></a>

## FEdModeLandscape::InitializeTool_Flatten

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 338 · prototype

```
void FEdModeLandscape::InitializeTool_Flatten()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049636)

<a id="sym-1049052"></a>

## FEdModeLandscape::InitializeTool_Erosion

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 339 · prototype

```
void FEdModeLandscape::InitializeTool_Erosion()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049532)

<a id="sym-1049053"></a>

## FEdModeLandscape::InitializeTool_HydraErosion

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 340 · prototype

```
void FEdModeLandscape::InitializeTool_HydraErosion()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049533)

<a id="sym-1049054"></a>

## FEdModeLandscape::InitializeTool_Noise

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 341 · prototype

```
void FEdModeLandscape::InitializeTool_Noise()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049637)

<a id="sym-1049055"></a>

## FEdModeLandscape::InitializeTool_Retopologize

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 342 · prototype

```
void FEdModeLandscape::InitializeTool_Retopologize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1049056"></a>

## FEdModeLandscape::InitializeTool_NewLandscape

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 343 · prototype

```
void FEdModeLandscape::InitializeTool_NewLandscape()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049504)

<a id="sym-1049057"></a>

## FEdModeLandscape::InitializeTool_ResizeLandscape

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 344 · prototype

```
void FEdModeLandscape::InitializeTool_ResizeLandscape()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049505)

<a id="sym-1049058"></a>

## FEdModeLandscape::InitializeTool_ImportExport

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 345 · prototype

```
void FEdModeLandscape::InitializeTool_ImportExport()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049506)

<a id="sym-1049059"></a>

## FEdModeLandscape::InitializeTool_Select

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 346 · prototype

```
void FEdModeLandscape::InitializeTool_Select()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049507)

<a id="sym-1049060"></a>

## FEdModeLandscape::InitializeTool_AddComponent

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 347 · prototype

```
void FEdModeLandscape::InitializeTool_AddComponent()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049508)

<a id="sym-1049061"></a>

## FEdModeLandscape::InitializeTool_DeleteComponent

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 348 · prototype

```
void FEdModeLandscape::InitializeTool_DeleteComponent()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049509)

<a id="sym-1049062"></a>

## FEdModeLandscape::InitializeTool_MoveToLevel

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 349 · prototype

```
void FEdModeLandscape::InitializeTool_MoveToLevel()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049510)

<a id="sym-1049063"></a>

## FEdModeLandscape::InitializeTool_Mask

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 350 · prototype

```
void FEdModeLandscape::InitializeTool_Mask()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049511)

<a id="sym-1049064"></a>

## FEdModeLandscape::InitializeTool_CopyPaste

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 351 · prototype

```
void FEdModeLandscape::InitializeTool_CopyPaste()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049512)

<a id="sym-1049065"></a>

## FEdModeLandscape::InitializeTool_Visibility

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 352 · prototype

```
void FEdModeLandscape::InitializeTool_Visibility()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049513)

<a id="sym-1049066"></a>

## FEdModeLandscape::InitializeTool_Splines

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 353 · prototype

```
void FEdModeLandscape::InitializeTool_Splines()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049766)

<a id="sym-1049067"></a>

## FEdModeLandscape::InitializeTool_Ramp

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 354 · prototype

```
void FEdModeLandscape::InitializeTool_Ramp()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049675)

<a id="sym-1049068"></a>

## FEdModeLandscape::InitializeTool_Mirror

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 355 · prototype

```
void FEdModeLandscape::InitializeTool_Mirror()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049564)

<a id="sym-1049069"></a>

## FEdModeLandscape::InitializeTool_BlueprintBrush

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 356 · prototype

```
void FEdModeLandscape::InitializeTool_BlueprintBrush()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049243)

<a id="sym-1049070"></a>

## FEdModeLandscape::UpdateToolModes

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 357 · prototype

```
void FEdModeLandscape::UpdateToolModes()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048843)

<a id="sym-1049071"></a>

## FEdModeLandscape::~FEdModeLandscape

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 360 · prototype

```
FEdModeLandscape::~FEdModeLandscape()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048841)

Комментарий исходника

```
Destructor
```

<a id="sym-1049072"></a>

## FEdModeLandscape::PostUpdateLayerContent

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 363 · prototype

```
void FEdModeLandscape::PostUpdateLayerContent()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048846)

Комментарий исходника

```
ILandscapeEdModeInterface
```

<a id="sym-1049073"></a>

## FEdModeLandscape::GetLandscapeToolTargetType

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 364 · prototype

```
ELandscapeToolTargetType FEdModeLandscape::GetLandscapeToolTargetType() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048847)

<a id="sym-1049074"></a>

## FEdModeLandscape::GetLandscapeSelectedLayer

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 365 · prototype

```
const ULandscapeEditLayerBase * FEdModeLandscape::GetLandscapeSelectedLayer() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048848)

<a id="sym-1049075"></a>

## FEdModeLandscape::GetSelectedLandscapeLayerInfo

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 366 · prototype

```
ULandscapeLayerInfoObject * FEdModeLandscape::GetSelectedLandscapeLayerInfo() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048849)

<a id="sym-1049076"></a>

## FEdModeLandscape::OnCanHaveLayersContentChanged

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 369 · function

```
void FEdModeLandscape::OnCanHaveLayersContentChanged()
```

Границы Ctags · строки 369–369

```
369 Пустое тело функции.
```

<a id="sym-1049077"></a>

## FEdModeLandscape::AddReferencedObjects

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 372 · prototype

```
void FEdModeLandscape::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048842)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1049078"></a>

## FEdModeLandscape::UsesToolkits

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 374 · prototype

```
bool FEdModeLandscape::UsesToolkits() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048844)

<a id="sym-1049079"></a>

## FEdModeLandscape::GetUICommandList

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 376 · prototype

```
TSharedRef<FUICommandList> FEdModeLandscape::GetUICommandList() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048845)

<a id="sym-1049080"></a>

## FEdModeLandscape::Enter

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 379 · prototype

```
void FEdModeLandscape::Enter()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048862)

Комментарий исходника

```
FEdMode: Called when the mode is entered
```

<a id="sym-1049081"></a>

## FEdModeLandscape::Exit

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 382 · prototype

```
void FEdModeLandscape::Exit()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048863)

Комментарий исходника

```
FEdMode: Called when the mode is exited
```

<a id="sym-1049082"></a>

## FEdModeLandscape::MouseEnter

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 385 · prototype

```
bool FEdModeLandscape::MouseEnter(FEditorViewportClient * InViewportClient,FViewport * InViewport,int32 MouseX,int32 MouseY)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048867)

Комментарий исходника

```
FEdMode: Called when the mouse enters the viewport area
```

<a id="sym-1049083"></a>

## FEdModeLandscape::MouseLeave

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 388 · prototype

```
bool FEdModeLandscape::MouseLeave(FEditorViewportClient * InViewportClient,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048868)

Комментарий исходника

```
FEdMode: Called when the mouse exits the viewport area
```

<a id="sym-1049084"></a>

## FEdModeLandscape::MouseMove

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 391 · prototype

```
bool FEdModeLandscape::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048869)

Комментарий исходника

```
FEdMode: Called when the mouse is moved over the viewport
```

<a id="sym-1049085"></a>

## FEdModeLandscape::CapturedMouseMove

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 403 · prototype

```
bool FEdModeLandscape::CapturedMouseMove(FEditorViewportClient * InViewportClient,FViewport * InViewport,int32 InMouseX,int32 InMouseY)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048875)

Комментарий исходника

```
FEdMode: Called when the mouse is moved while a window input capture is in effect

@param	InViewportClient	Level editor viewport client that captured the mouse input
@param	InViewport			Viewport that captured the mouse input
@param	InMouseX			New mouse cursor X coordinate
@param	InMouseY			New mouse cursor Y coordinate

@return	true if input was handled
```

<a id="sym-1049086"></a>

## FEdModeLandscape::StartTracking

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 406 · prototype

```
bool FEdModeLandscape::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048876)

Комментарий исходника

```
FEdMode: Called when a mouse button is pressed
```

<a id="sym-1049087"></a>

## FEdModeLandscape::EndTracking

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 409 · prototype

```
bool FEdModeLandscape::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048877)

Комментарий исходника

```
FEdMode: Called when a mouse button is released
```

<a id="sym-1049088"></a>

## FEdModeLandscape::BeginTransform

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 412 · prototype

```
bool FEdModeLandscape::BeginTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048878)

Комментарий исходника

```
FEdMode: Called when a transform operation begins
```

<a id="sym-1049089"></a>

## FEdModeLandscape::EndTransform

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 415 · prototype

```
bool FEdModeLandscape::EndTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048879)

Комментарий исходника

```
FEdMode: Called when a transform operation ends
```

<a id="sym-1049090"></a>

## FEdModeLandscape::DisallowMouseDeltaTracking

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 418 · prototype

```
bool FEdModeLandscape::DisallowMouseDeltaTracking() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048874)

Комментарий исходника

```
FEdMode: Allow us to disable mouse delta tracking during painting
```

<a id="sym-1049091"></a>

## FEdModeLandscape::Tick

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 421 · prototype

```
void FEdModeLandscape::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048865)

Комментарий исходника

```
FEdMode: Called once per frame per viewport
```

<a id="sym-1049092"></a>

## FEdModeLandscape::HandleClick

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 424 · prototype

```
bool FEdModeLandscape::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048900)

Комментарий исходника

```
FEdMode: Called when clicking on a hit proxy
```

<a id="sym-1049093"></a>

## FEdModeLandscape::IsAdjustingBrush

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 427 · prototype

```
bool FEdModeLandscape::IsAdjustingBrush(FEditorViewportClient * InViewportClient) const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048901)

Комментарий исходника

```
True if we are interactively changing the brush size, falloff, or strength
```

<a id="sym-1049094"></a>

## FEdModeLandscape::ChangeBrushSize

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 428 · prototype

```
void FEdModeLandscape::ChangeBrushSize(bool bIncrease)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048902)

<a id="sym-1049095"></a>

## FEdModeLandscape::ChangeBrushFalloff

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 429 · prototype

```
void FEdModeLandscape::ChangeBrushFalloff(bool bIncrease)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048903)

<a id="sym-1049096"></a>

## FEdModeLandscape::ChangeBrushStrength

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 430 · prototype

```
void FEdModeLandscape::ChangeBrushStrength(bool bIncrease)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048904)

<a id="sym-1049097"></a>

## FEdModeLandscape::ChangeAlphaBrushRotation

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 431 · prototype

```
void FEdModeLandscape::ChangeAlphaBrushRotation(bool bIncrease)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048905)

<a id="sym-1049098"></a>

## FEdModeLandscape::InputKey

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 434 · prototype

```
bool FEdModeLandscape::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048906)

Комментарий исходника

```
FEdMode: Called when a key is pressed
```

<a id="sym-1049099"></a>

## FEdModeLandscape::InputDelta

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 437 · prototype

```
bool FEdModeLandscape::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048907)

Комментарий исходника

```
FEdMode: Called when mouse drag input is applied
```

<a id="sym-1049100"></a>

## FEdModeLandscape::Render

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 440 · prototype

```
void FEdModeLandscape::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048944)

Комментарий исходника

```
FEdMode: Render elements for the landscape tool
```

<a id="sym-1049101"></a>

## FEdModeLandscape::DrawHUD

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 443 · prototype

```
void FEdModeLandscape::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048945)

Комментарий исходника

```
FEdMode: Render HUD elements for this tool
```

<a id="sym-1049102"></a>

## FEdModeLandscape::Select

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 446 · prototype

```
bool FEdModeLandscape::Select(AActor * InActor,bool bInSelected)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048952)

Комментарий исходника

```
FEdMode: Handling SelectActor
```

<a id="sym-1049103"></a>

## FEdModeLandscape::IsSelectionAllowed

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 449 · prototype

```
bool FEdModeLandscape::IsSelectionAllowed(AActor * InActor,bool bInSelection) const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048953)

Комментарий исходника

```
FEdMode: Check to see if an actor can be selected in this mode - no side effects
```

<a id="sym-1049104"></a>

## FEdModeLandscape::ActorSelectionChangeNotify

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 452 · prototype

```
void FEdModeLandscape::ActorSelectionChangeNotify()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048954)

Комментарий исходника

```
FEdMode: Called when the currently selected actor has changed
```

<a id="sym-1049105"></a>

## FEdModeLandscape::ActorMoveNotify

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 454 · prototype

```
void FEdModeLandscape::ActorMoveNotify()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048955)

<a id="sym-1049106"></a>

## FEdModeLandscape::PostUndo

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 456 · prototype

```
void FEdModeLandscape::PostUndo()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048956)

<a id="sym-1049107"></a>

## FEdModeLandscape::GetActionEditDuplicate

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 458 · prototype

```
EEditAction::Type FEdModeLandscape::GetActionEditDuplicate()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048890)

<a id="sym-1049108"></a>

## FEdModeLandscape::GetActionEditDelete

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 459 · prototype

```
EEditAction::Type FEdModeLandscape::GetActionEditDelete()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048891)

<a id="sym-1049109"></a>

## FEdModeLandscape::GetActionEditCut

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 460 · prototype

```
EEditAction::Type FEdModeLandscape::GetActionEditCut()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048892)

<a id="sym-1049110"></a>

## FEdModeLandscape::GetActionEditCopy

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 461 · prototype

```
EEditAction::Type FEdModeLandscape::GetActionEditCopy()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048893)

<a id="sym-1049111"></a>

## FEdModeLandscape::GetActionEditPaste

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 462 · prototype

```
EEditAction::Type FEdModeLandscape::GetActionEditPaste()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048894)

<a id="sym-1049112"></a>

## FEdModeLandscape::ProcessEditDuplicate

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 463 · prototype

```
bool FEdModeLandscape::ProcessEditDuplicate()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048895)

<a id="sym-1049113"></a>

## FEdModeLandscape::ProcessEditDelete

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 464 · prototype

```
bool FEdModeLandscape::ProcessEditDelete()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048896)

<a id="sym-1049114"></a>

## FEdModeLandscape::ProcessEditCut

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 465 · prototype

```
bool FEdModeLandscape::ProcessEditCut()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048897)

<a id="sym-1049115"></a>

## FEdModeLandscape::ProcessEditCopy

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 466 · prototype

```
bool FEdModeLandscape::ProcessEditCopy()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048898)

<a id="sym-1049116"></a>

## FEdModeLandscape::ProcessEditPaste

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 467 · prototype

```
bool FEdModeLandscape::ProcessEditPaste()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048899)

<a id="sym-1049117"></a>

## FEdModeLandscape::AllowWidgetMove

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 470 · function

```
bool FEdModeLandscape::AllowWidgetMove()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 470–470

```
470 Возвращает true
```

<a id="sym-1049118"></a>

## FEdModeLandscape::ShouldDrawWidget

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 473 · prototype

```
bool FEdModeLandscape::ShouldDrawWidget() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048947)

Комментарий исходника

```
FEdMode: Draw the transform widget while in this mode?
```

<a id="sym-1049119"></a>

## FEdModeLandscape::UsesTransformWidget

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 476 · prototype

```
bool FEdModeLandscape::UsesTransformWidget() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048946)

Комментарий исходника

```
FEdMode: Returns true if this mode uses the transform widget
```

<a id="sym-1049120"></a>

## FEdModeLandscape::RequiresLegacyViewportInteractions

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 478 · function

```
bool FEdModeLandscape::RequiresLegacyViewportInteractions() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 478–478

```
478 Возвращает true
```

<a id="sym-1049121"></a>

## FEdModeLandscape::GetWidgetAxisToDraw

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 480 · prototype

```
EAxisList::Type FEdModeLandscape::GetWidgetAxisToDraw(UE::Widget::EWidgetMode InWidgetMode) const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048948)

<a id="sym-1049122"></a>

## FEdModeLandscape::GetWidgetLocation

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 482 · prototype

```
FVector FEdModeLandscape::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048949)

<a id="sym-1049123"></a>

## FEdModeLandscape::GetCustomDrawingCoordinateSystem

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 483 · prototype

```
bool FEdModeLandscape::GetCustomDrawingCoordinateSystem(FMatrix & InMatrix,void * InData)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048950)

<a id="sym-1049124"></a>

## FEdModeLandscape::GetCustomInputCoordinateSystem

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 484 · prototype

```
bool FEdModeLandscape::GetCustomInputCoordinateSystem(FMatrix & InMatrix,void * InData)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048951)

<a id="sym-1049125"></a>

## FEdModeLandscape::GetCursor

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 486 · prototype

```
bool FEdModeLandscape::GetCursor(EMouseCursor::Type & OutCursor) const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048870)

<a id="sym-1049126"></a>

## FEdModeLandscape::GetOverrideCursorVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 489 · prototype

```
bool FEdModeLandscape::GetOverrideCursorVisibility(bool & bWantsOverride,bool & bHardwareCursorVisible,bool bSoftwareCursorVisible) const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048871)

Комментарий исходника

```
Get override cursor visibility settings
```

<a id="sym-1049127"></a>

## FEdModeLandscape::PreConvertMouseMovement

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 492 · prototype

```
bool FEdModeLandscape::PreConvertMouseMovement(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048872)

Комментарий исходника

```
Called before mouse movement is converted to drag/rot
```

<a id="sym-1049128"></a>

## FEdModeLandscape::PostConvertMouseMovement

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 495 · prototype

```
bool FEdModeLandscape::PostConvertMouseMovement(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048873)

Комментарий исходника

```
Called after mouse movement is converted to drag/rot
```

<a id="sym-1049129"></a>

## FEdModeLandscape::ForceRealTimeViewports

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 498 · prototype

```
void FEdModeLandscape::ForceRealTimeViewports(const bool bEnable)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048957)

Комментарий исходника

```
Forces real-time perspective viewports
```

<a id="sym-1049130"></a>

## FEdModeLandscape::LandscapeMouseTrace

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 501 · prototype

```
bool FEdModeLandscape::LandscapeMouseTrace(FEditorViewportClient * ViewportClient,float & OutHitX,float & OutHitY)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048880)

Комментарий исходника

```
Trace under the mouse cursor and return the landscape hit and the hit location (in landscape quad space)
```

<a id="sym-1049131"></a>

## FEdModeLandscape::LandscapeMouseTrace

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 502 · prototype

```
bool FEdModeLandscape::LandscapeMouseTrace(FEditorViewportClient * ViewportClient,FVector & OutHitLocation)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048881)

<a id="sym-1049132"></a>

## FEdModeLandscape::LandscapeMouseTrace

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 505 · prototype

```
bool FEdModeLandscape::LandscapeMouseTrace(FEditorViewportClient * ViewportClient,int32 MouseX,int32 MouseY,float & OutHitX,float & OutHitY)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048882)

Комментарий исходника

```
Trace under the specified coordinates and return the landscape hit and the hit location (in landscape quad space)
```

<a id="sym-1049133"></a>

## FEdModeLandscape::LandscapeMouseTrace

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 506 · prototype

```
bool FEdModeLandscape::LandscapeMouseTrace(FEditorViewportClient * ViewportClient,int32 MouseX,int32 MouseY,FVector & OutHitLocation)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048883)

<a id="sym-1049134"></a>

## FEdModeLandscape::LandscapePlaneTrace

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 509 · prototype

```
bool FEdModeLandscape::LandscapePlaneTrace(FEditorViewportClient * ViewportClient,const FPlane & Plane,FVector & OutHitLocation)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048887)

Комментарий исходника

```
Trace under the mouse cursor / specified screen coordinates against a world-space plane and return the hit location (in world space)
```

<a id="sym-1049135"></a>

## FEdModeLandscape::LandscapePlaneTrace

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 510 · prototype

```
bool FEdModeLandscape::LandscapePlaneTrace(FEditorViewportClient * ViewportClient,int32 MouseX,int32 MouseY,const FPlane & Plane,FVector & OutHitLocation)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048888)

<a id="sym-1049136"></a>

## FEdModeLandscape::LandscapeTrace

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 513 · prototype

```
bool FEdModeLandscape::LandscapeTrace(const FVector & InRayOrigin,const FVector & InRayEnd,const FVector & InDirection,FVector & OutHitLocation)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048885)

Комментарий исходника

```
Trace under the specified laser start and direction and return the landscape hit and the hit location (in landscape quad space)
```

<a id="sym-1049137"></a>

## FEdModeLandscape::ProcessLandscapeTraceHits

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 518 · prototype

```
bool FEdModeLandscape::ProcessLandscapeTraceHits(const TArray<FHitResult> & InResults,FProcessLandscapeTraceHitsResult & OutLandscapeTraceHitsResult)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048884)

Комментарий исходника

```
Check if we've collided with the currently edited landscape, OutHitLocation is in the space of the Landscape Actor
```

<a id="sym-1049138"></a>

## FEdModeLandscape::SetCurrentToolMode

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 520 · prototype

```
void FEdModeLandscape::SetCurrentToolMode(FName ToolModeName,bool bRestoreCurrentTool=true)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048908)

<a id="sym-1049139"></a>

## FEdModeLandscape::SetCurrentTool

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 523 · prototype

```
void FEdModeLandscape::SetCurrentTool(FName ToolName,FName TargetLayerName=NAME_None)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048909)

Комментарий исходника

```
Change current tool
```

<a id="sym-1049140"></a>

## FEdModeLandscape::SetCurrentTool

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 524 · prototype

```
void FEdModeLandscape::SetCurrentTool(int32 ToolIdx,FName TargetLayerName=NAME_None)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048911)

<a id="sym-1049141"></a>

## FEdModeLandscape::SetCurrentTargetLayer

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 525 · prototype

```
void FEdModeLandscape::SetCurrentTargetLayer(FName TargetLayerName,TWeakObjectPtr<ULandscapeLayerInfoObject> LayerInfo)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048910)

<a id="sym-1049142"></a>

## FEdModeLandscape::SetCurrentBrushSet

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 527 · prototype

```
void FEdModeLandscape::SetCurrentBrushSet(FName BrushSetName)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048917)

<a id="sym-1049143"></a>

## FEdModeLandscape::SetCurrentBrushSet

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 528 · prototype

```
void FEdModeLandscape::SetCurrentBrushSet(int32 BrushSetIndex)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048918)

<a id="sym-1049144"></a>

## FEdModeLandscape::SetCurrentBrush

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 530 · prototype

```
void FEdModeLandscape::SetCurrentBrush(FName BrushName)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048919)

<a id="sym-1049145"></a>

## FEdModeLandscape::SetCurrentBrush

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 531 · prototype

```
void FEdModeLandscape::SetCurrentBrush(int32 BrushIndex)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048920)

<a id="sym-1049146"></a>

## FEdModeLandscape::UpdateBrushList

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 533 · prototype

```
void FEdModeLandscape::UpdateBrushList()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048998)

<a id="sym-1049147"></a>

## FEdModeLandscape::GetBrushList

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 534 · prototype

```
const TArray<ALandscapeBlueprintBrushBase * > & FEdModeLandscape::GetBrushList() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048921)

<a id="sym-1049148"></a>

## FEdModeLandscape::GetTargetList

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 536 · prototype

```
const TArray<TSharedRef<FLandscapeTargetListInfo>> & FEdModeLandscape::GetTargetList() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048922)

<a id="sym-1049149"></a>

## FEdModeLandscape::GetTargetLandscapeMaterial

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 537 · function

```
UMaterialInterface * FEdModeLandscape::GetTargetLandscapeMaterial() const
```

AST · строки 537–537

```
537 Возвращает CachedLandscapeMaterial
```

<a id="sym-1049150"></a>

## FEdModeLandscape::GetTargetDisplayOrderList

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 538 · prototype

```
const TArray<FName> * FEdModeLandscape::GetTargetDisplayOrderList() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048941)

<a id="sym-1049151"></a>

## FEdModeLandscape::GetTargetLayerStartingIndex

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 539 · prototype

```
int32 FEdModeLandscape::GetTargetLayerStartingIndex() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048940)

<a id="sym-1049152"></a>

## FEdModeLandscape::GetLandscapeList

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 540 · prototype

```
const TArray<FLandscapeListInfo> & FEdModeLandscape::GetLandscapeList()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048923)

<a id="sym-1049153"></a>

## FEdModeLandscape::GetTargetLayerAssetPackagePath

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 541 · prototype

```
const FString FEdModeLandscape::GetTargetLayerAssetPackagePath(const bool bIsEmptyPathValid=false) const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048924)

<a id="sym-1049154"></a>

## FEdModeLandscape::UpdateLandscapeList

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 543 · prototype

```
int32 FEdModeLandscape::UpdateLandscapeList()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048925)

<a id="sym-1049155"></a>

## FEdModeLandscape::UpdateTargetList

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 544 · prototype

```
void FEdModeLandscape::UpdateTargetList(bool bRegenerateThumbnails=false)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048931)

<a id="sym-1049156"></a>

## FEdModeLandscape::SetTargetLandscape

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 545 · prototype

```
void FEdModeLandscape::SetTargetLandscape(const TWeakObjectPtr<ULandscapeInfo> & InLandscapeInfo)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048929)

<a id="sym-1049157"></a>

## FEdModeLandscape::CanEditCurrentTarget

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 546 · prototype

```
bool FEdModeLandscape::CanEditCurrentTarget(FText * Reason=nullptr) const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048930)

<a id="sym-1049158"></a>

## FEdModeLandscape::UpdateTargetLayerDisplayOrder

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 549 · prototype

```
void FEdModeLandscape::UpdateTargetLayerDisplayOrder(ELandscapeLayerDisplayMode InTargetDisplayOrder,bool bInIsAscendingOrder)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048933)

Комментарий исходника

```
Update Display order list
```

<a id="sym-1049159"></a>

## FEdModeLandscape::MoveTargetLayerDisplayOrder

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 550 · prototype

```
void FEdModeLandscape::MoveTargetLayerDisplayOrder(int32 IndexToMove,int32 IndexToDestination)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048942)

<a id="sym-1049160"></a>

## FEdModeLandscape::RequestUpdateLayerUsageInformation

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 552 · prototype

```
void FEdModeLandscape::RequestUpdateLayerUsageInformation()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048937)

<a id="sym-1049161"></a>

## FEdModeLandscape::ShouldShowLayer

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 553 · prototype

```
bool FEdModeLandscape::ShouldShowLayer(TSharedRef<FLandscapeTargetListInfo> Target) const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048939)

<a id="sym-1049162"></a>

## FEdModeLandscape::UpdateLayerUsageInformation

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 554 · prototype

```
void FEdModeLandscape::UpdateLayerUsageInformation(TWeakObjectPtr<ULandscapeLayerInfoObject> * LayerInfoObjectThatChanged=nullptr)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048938)

<a id="sym-1049163"></a>

## FEdModeLandscape::OnLandscapeMaterialChangedDelegate

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 555 · prototype

```
void FEdModeLandscape::OnLandscapeMaterialChangedDelegate(ALandscapeProxy * InProxyChanged,const FOnLandscapeProxyMaterialChangedParams & InParams)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048936)

<a id="sym-1049164"></a>

## FEdModeLandscape::RefreshDetailPanel

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 556 · prototype

```
void FEdModeLandscape::RefreshDetailPanel()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048914)

<a id="sym-1049165"></a>

## FEdModeLandscape::RefreshInspectedObjectsDetailPanel

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 557 · prototype

```
void FEdModeLandscape::RefreshInspectedObjectsDetailPanel()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048915)

<a id="sym-1049166"></a>

## FEdModeLandscape::RegenerateLayerThumbnails

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 558 · prototype

```
void FEdModeLandscape::RegenerateLayerThumbnails()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048916)

<a id="sym-1049167"></a>

## FEdModeLandscape::IsGridBased

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 560 · prototype

```
bool FEdModeLandscape::IsGridBased() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048928)

<a id="sym-1049168"></a>

## FEdModeLandscape::ToggleSplinesTool

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 563 · prototype

```
void FEdModeLandscape::ToggleSplinesTool(const ULandscapeEditLayerBase * InEditLayer)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048977)

Комментарий исходника

```
Edit Layers
```

<a id="sym-1049169"></a>

## FEdModeLandscape::GetLayerCount

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 564 · prototype

```
int32 FEdModeLandscape::GetLayerCount() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048975)

<a id="sym-1049170"></a>

## FEdModeLandscape::SetSelectedEditLayer

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 565 · prototype

```
void FEdModeLandscape::SetSelectedEditLayer(int32 InLayerIndex)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048976)

<a id="sym-1049171"></a>

## FEdModeLandscape::GetSelectedEditLayerIndex

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 566 · prototype

```
int32 FEdModeLandscape::GetSelectedEditLayerIndex() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048978)

<a id="sym-1049172"></a>

## FEdModeLandscape::GetLandscape

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 567 · prototype

```
ALandscape * FEdModeLandscape::GetLandscape() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048979)

<a id="sym-1049173"></a>

## FEdModeLandscape::CanRenameLayerTo

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 568 · prototype

```
bool FEdModeLandscape::CanRenameLayerTo(int32 InLayerIndex,const FName & InNewName) const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048980)

<a id="sym-1049174"></a>

## FEdModeLandscape::GetEditLayer

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 569 · prototype

```
ULandscapeEditLayerBase * FEdModeLandscape::GetEditLayer(int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048983)

<a id="sym-1049175"></a>

## FEdModeLandscape::GetEditLayerConst

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 570 · prototype

```
const ULandscapeEditLayerBase * FEdModeLandscape::GetEditLayerConst(int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048982)

<a id="sym-1049176"></a>

## FEdModeLandscape::IsLayerAlphaVisible

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 571 · prototype

```
bool FEdModeLandscape::IsLayerAlphaVisible(int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048981)

<a id="sym-1049177"></a>

## FEdModeLandscape::GetCurrentEditLayerConst

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 572 · prototype

```
const ULandscapeEditLayerBase * FEdModeLandscape::GetCurrentEditLayerConst() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048992)

<a id="sym-1049178"></a>

## FEdModeLandscape::GetCurrentLayerGuid

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 573 · prototype

```
FGuid FEdModeLandscape::GetCurrentLayerGuid() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048997)

<a id="sym-1049179"></a>

## FEdModeLandscape::AutoUpdateDirtyLandscapeSplines

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 574 · prototype

```
void FEdModeLandscape::AutoUpdateDirtyLandscapeSplines()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048993)

<a id="sym-1049180"></a>

## FEdModeLandscape::CanEditLayer

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 575 · prototype

```
bool FEdModeLandscape::CanEditLayer(FText * Reason=nullptr,const ULandscapeEditLayerBase * InLayer=nullptr)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048994)

<a id="sym-1049181"></a>

## FEdModeLandscape::CanEditSelectedTargetLayer

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 576 · prototype

```
bool FEdModeLandscape::CanEditSelectedTargetLayer(FText * Reason=nullptr,const ULandscapeEditLayerBase * InLayer=nullptr)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048995)

<a id="sym-1049182"></a>

## FEdModeLandscape::CanEditTargetLayer

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 577 · prototype

```
bool FEdModeLandscape::CanEditTargetLayer(FText * Reason=nullptr,const ULandscapeLayerInfoObject * InLayerInfo=nullptr,const ULandscapeEditLayerBase * InLayer=nullptr)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048996)

<a id="sym-1049183"></a>

## FEdModeLandscape::AddBrushToCurrentLayer

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 579 · prototype

```
void FEdModeLandscape::AddBrushToCurrentLayer(class ALandscapeBlueprintBrushBase * InBrush)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048986)

<a id="sym-1049184"></a>

## FEdModeLandscape::RemoveBrushFromCurrentLayer

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 580 · prototype

```
void FEdModeLandscape::RemoveBrushFromCurrentLayer(int32 InBrushIndex)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048987)

<a id="sym-1049185"></a>

## FEdModeLandscape::GetBrushForCurrentLayer

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 581 · prototype

```
class:ALandscapeBlueprintBrushBase * FEdModeLandscape::GetBrushForCurrentLayer(int32 InBrushIndex) const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048988)

<a id="sym-1049186"></a>

## FEdModeLandscape::GetBrushesForCurrentLayer

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 582 · prototype

```
TArray<class ALandscapeBlueprintBrushBase * > FEdModeLandscape::GetBrushesForCurrentLayer()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048989)

<a id="sym-1049187"></a>

## FEdModeLandscape::ShowOnlySelectedBrush

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 584 · prototype

```
void FEdModeLandscape::ShowOnlySelectedBrush(class ALandscapeBlueprintBrushBase * InBrush)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048990)

<a id="sym-1049188"></a>

## FEdModeLandscape::DuplicateBrush

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 586 · prototype

```
void FEdModeLandscape::DuplicateBrush(class ALandscapeBlueprintBrushBase * InBrush)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048991)

<a id="sym-1049189"></a>

## FEdModeLandscape::RequestLayersContentUpdate

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 588 · prototype

```
void FEdModeLandscape::RequestLayersContentUpdate(ELandscapeLayerUpdateMode InUpdateMode)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048984)

<a id="sym-1049190"></a>

## FEdModeLandscape::RequestLayersContentUpdateForceAll

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 589 · prototype

```
void FEdModeLandscape::RequestLayersContentUpdateForceAll(ELandscapeLayerUpdateMode InUpdateMode=ELandscapeLayerUpdateMode::Update_All)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048985)

<a id="sym-1049191"></a>

## FEdModeLandscape::OnLevelActorAdded

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 591 · prototype

```
void FEdModeLandscape::OnLevelActorAdded(AActor * InActor)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048999)

<a id="sym-1049192"></a>

## FEdModeLandscape::OnLevelActorRemoved

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 592 · prototype

```
void FEdModeLandscape::OnLevelActorRemoved(AActor * InActor)
```

[Разбор связанной реализации](symbols-1049.md#sym-1049000)

<a id="sym-1049193"></a>

## FEdModeLandscape::DECLARE_EVENT

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 594 · prototype

```
FEdModeLandscape::DECLARE_EVENT(FEdModeLandscape,FTargetsListUpdated)
```

Явное объявление · строки 594–594

```
Объявляет событие. Аргументы объявления — (FEdModeLandscape,FTargetsListUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1049194"></a>

## FEdModeLandscape::OnPreSaveWorld

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 597 · prototype

```
void FEdModeLandscape::OnPreSaveWorld(class UWorld * InWorld,FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048864)

<a id="sym-1049195"></a>

## FEdModeLandscape::HandleLevelsChanged

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 600 · prototype

```
void FEdModeLandscape::HandleLevelsChanged()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048943)

Комментарий исходника

```
Handle notification that visible levels may have changed and we should update the editable landscapes list
```

<a id="sym-1049196"></a>

## FEdModeLandscape::ReimportData

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 602 · prototype

```
void FEdModeLandscape::ReimportData(const FLandscapeTargetListInfo & TargetInfo)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048958)

<a id="sym-1049197"></a>

## FEdModeLandscape::ImportData

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 603 · prototype

```
void FEdModeLandscape::ImportData(const FLandscapeTargetListInfo & TargetInfo,const FString & Filename)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048967)

<a id="sym-1049198"></a>

## FEdModeLandscape::ImportHeightData

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 604 · prototype

```
void FEdModeLandscape::ImportHeightData(ULandscapeInfo * LandscapeInfo,const FGuid & LayerGuid,const FString & Filename,const FIntRect & ImportRegionVerts,ELandscapeImportTransformType TransformType=ELandscapeImportTransformType::ExpandCentered,FIntPoint Offset=FIntPoint (0,0),const ELandscapeLayerPaintingRestriction & PaintRestriction=ELandscapeLayerPaintingRestriction::None,bool bFlipYAxis=false)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048961)

<a id="sym-1049199"></a>

## FEdModeLandscape::ImportWeightData

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 605 · prototype

```
void FEdModeLandscape::ImportWeightData(ULandscapeInfo * LandscapeInfo,const FGuid & LayerGuid,ULandscapeLayerInfoObject * LayerInfo,const FString & Filename,const FIntRect & ImportRegionVerts,ELandscapeImportTransformType TransformType=ELandscapeImportTransformType::ExpandCentered,FIntPoint Offset=FIntPoint (0,0),const ELandscapeLayerPaintingRestriction & PaintRestriction=ELandscapeLayerPaintingRestriction::None,bool bFlipYAxis=false)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048964)

<a id="sym-1049200"></a>

## FEdModeLandscape::UseSingleFileImport

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 606 · function

```
bool FEdModeLandscape::UseSingleFileImport() const
```

AST · строки 606–606

```
606 Возвращает !IsGridBased()
```

<a id="sym-1049201"></a>

## FEdModeLandscape::ChangeComponentSetting

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 609 · prototype

```
ALandscape * FEdModeLandscape::ChangeComponentSetting(int32 NumComponentsX,int32 NumComponentsY,int32 InNumSubsections,int32 InSubsectionSizeQuads,bool bResample)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048972)

Комментарий исходника

```
Resample landscape to a different resolution or change the component size
```

<a id="sym-1049202"></a>

## FEdModeLandscape::DeleteLandscapeComponents

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 612 · prototype

```
void FEdModeLandscape::DeleteLandscapeComponents(ULandscapeInfo * LandscapeInfo,TSet<ULandscapeComponent * > ComponentsToDelete)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048968)

Комментарий исходника

```
Delete the specified landscape components
```

<a id="sym-1049203"></a>

## FEdModeLandscape::GetEditingState

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 618 · prototype

```
ELandscapeEditingState FEdModeLandscape::GetEditingState() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048974)

<a id="sym-1049204"></a>

## FEdModeLandscape::IsEditingEnabled

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 620 · function

```
bool FEdModeLandscape::IsEditingEnabled() const
```

AST · строки 620–623

```
622 Возвращает GetEditingState() == ELandscapeEditingState::Enabled
```

<a id="sym-1049205"></a>

## FEdModeLandscape::IsLandscapeViewModeExclusiveToEditorMode

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 625 · prototype

```
bool FEdModeLandscape::IsLandscapeViewModeExclusiveToEditorMode(ELandscapeViewMode::Type ViewMode)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048850)

<a id="sym-1049206"></a>

## FEdModeLandscape::SetLandscapeInfo

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 627 · prototype

```
void FEdModeLandscape::SetLandscapeInfo(ULandscapeInfo * InLandscapeInfo)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048851)

<a id="sym-1049207"></a>

## FEdModeLandscape::GetAccumulatedAllLandscapesResolution

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 630 · prototype

```
int32 FEdModeLandscape::GetAccumulatedAllLandscapesResolution() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048852)

Комментарий исходника

```
Returns the sum of all landscape actors resolution.
```

<a id="sym-1049208"></a>

## FEdModeLandscape::IsLandscapeResolutionCompliant

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 633 · prototype

```
bool FEdModeLandscape::IsLandscapeResolutionCompliant() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048854)

Комментарий исходника

```
Returns true if landscape resolution combined to the current tool action is still compliant to the currently applied limitations.
```

<a id="sym-1049209"></a>

## FEdModeLandscape::DoesCurrentToolAffectEditLayers

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 636 · prototype

```
bool FEdModeLandscape::DoesCurrentToolAffectEditLayers() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048855)

Комментарий исходника

```
Returns true if the current landscape tool handles edit layers.
```

<a id="sym-1049210"></a>

## FEdModeLandscape::GetLandscapeResolutionErrorText

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 639 · prototype

```
FText FEdModeLandscape::GetLandscapeResolutionErrorText() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048856)

Комментарий исходника

```
Returns the default Error Text when modifying or creating landscape would break the resolution limit.
```

<a id="sym-1049211"></a>

## FEdModeLandscape::GetNewLandscapeResolutionX

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 641 · prototype

```
int32 FEdModeLandscape::GetNewLandscapeResolutionX() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048857)

<a id="sym-1049212"></a>

## FEdModeLandscape::GetNewLandscapeResolutionY

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 642 · prototype

```
int32 FEdModeLandscape::GetNewLandscapeResolutionY() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048858)

<a id="sym-1049213"></a>

## FEdModeLandscape::GetInspectedObjects

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 644 · function

```
TArray<TWeakObjectPtr<UObject>> FEdModeLandscape::GetInspectedObjects() const
```

AST · строки 644–647

```
646 Возвращает InspectedObjects
```

<a id="sym-1049214"></a>

## FEdModeLandscape::SetInspectedObjects

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 648 · prototype

```
void FEdModeLandscape::SetInspectedObjects(const TArray<TWeakObjectPtr<UObject>> & InObjects)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048859)

<a id="sym-1049215"></a>

## FEdModeLandscape::IsGlobalModifierPressed

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 650 · prototype

```
bool FEdModeLandscape::IsGlobalModifierPressed() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048860)

<a id="sym-1049216"></a>

## FEdModeLandscape::IsGlobalAlternateModifierPressed

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 651 · prototype

```
bool FEdModeLandscape::IsGlobalAlternateModifierPressed() const
```

[Разбор связанной реализации](symbols-1049.md#sym-1048861)

<a id="sym-1049217"></a>

## FEdModeLandscape::GetEstimatedTargetLayerActionType

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 656 · prototype

```
ELandscapeTargetLayerActionType FEdModeLandscape::GetEstimatedTargetLayerActionType(const TSharedRef<FLandscapeTargetListInfo> Target)
```

[Разбор связанной реализации](symbols-1049.md#sym-1048866)

Комментарий исходника

```
See GetTargetLayerActionType, except it's a global function meant to be used in the UX, where there's no viewport, and the action type for a given layer depends on 
the pressed modifier buttons (only available per-viewport), so this will give an "estimate" of the result, based on the fact that the modifier button was pressed on 
at least one of the active viewports. Not pretty, I know...
```

<a id="sym-1049218"></a>

## FEdModeLandscape::FInputProcessor::StartTrackingInput

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 703 · prototype

```
void FEdModeLandscape::FInputProcessor::StartTrackingInput()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049004)

<a id="sym-1049219"></a>

## FEdModeLandscape::FInputProcessor::StopTrackingInput

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 704 · prototype

```
void FEdModeLandscape::FInputProcessor::StopTrackingInput()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049005)

<a id="sym-1049220"></a>

## FEdModeLandscape::FInputProcessor::Tick

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 707 · function

```
void FEdModeLandscape::FInputProcessor::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

Границы Ctags · строки 707–707

```
707 Пустое тело функции.
```

<a id="sym-1049221"></a>

## FEdModeLandscape::FInputProcessor::HandleKeyDownEvent

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 708 · prototype

```
bool FEdModeLandscape::FInputProcessor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049006)

<a id="sym-1049222"></a>

## FEdModeLandscape::FInputProcessor::HandleKeyUpEvent

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 709 · prototype

```
bool FEdModeLandscape::FInputProcessor::HandleKeyUpEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049007)

<a id="sym-1049223"></a>

## FEdModeLandscape::FInputProcessor::GetDebugName

Source/Editor/LandscapeEditor/Private/LandscapeEdMode.h, строка 710 · function

```
const TCHAR * FEdModeLandscape::FInputProcessor::GetDebugName() const
```

Возвращает результат TEXT с аргументами "FEdModeLandscape::FInputProcessor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 710–713

```
712 Возвращает TEXT("FEdModeLandscape::FInputProcessor")
```

<a id="sym-1049224"></a>

## FLandscapeToolBlueprintBrush::FLandscapeToolBlueprintBrush

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBPCustomTools.cpp, строка 36 · function

```
FLandscapeToolBlueprintBrush::FLandscapeToolBlueprintBrush(FEdModeLandscape * InEdMode)
```

AST · строки 36–39

```
37 Инициализирует — : EdMode(InEdMode)
38 Пустое тело функции.
```

<a id="sym-1049225"></a>

## FLandscapeToolBlueprintBrush::UsesTransformWidget

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBPCustomTools.cpp, строка 41 · function

```
bool FLandscapeToolBlueprintBrush::UsesTransformWidget() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-1049226"></a>

## FLandscapeToolBlueprintBrush::OverrideWidgetLocation

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBPCustomTools.cpp, строка 42 · function

```
bool FLandscapeToolBlueprintBrush::OverrideWidgetLocation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-1049227"></a>

## FLandscapeToolBlueprintBrush::OverrideWidgetRotation

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBPCustomTools.cpp, строка 43 · function

```
bool FLandscapeToolBlueprintBrush::OverrideWidgetRotation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-1049228"></a>

## FLandscapeToolBlueprintBrush::AddReferencedObjects

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBPCustomTools.cpp, строка 45 · function

```
void FLandscapeToolBlueprintBrush::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-1049229"></a>

## FLandscapeToolBlueprintBrush::GetToolName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBPCustomTools.cpp, строка 49 · function

```
const TCHAR * FLandscapeToolBlueprintBrush::GetToolName() const
```

Возвращает результат TEXT с аргументами "BlueprintBrush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает TEXT("BlueprintBrush")
```

<a id="sym-1049230"></a>

## FLandscapeToolBlueprintBrush::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBPCustomTools.cpp, строка 50 · function

```
FText FLandscapeToolBlueprintBrush::GetDisplayName() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает FText()
```

<a id="sym-1049231"></a>

## FLandscapeToolBlueprintBrush::GetDisplayMessage

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBPCustomTools.cpp, строка 51 · function

```
FText FLandscapeToolBlueprintBrush::GetDisplayMessage() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает FText()
```

<a id="sym-1049232"></a>

## FLandscapeToolBlueprintBrush::SetEditRenderType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBPCustomTools.cpp, строка 53 · function

```
void FLandscapeToolBlueprintBrush::SetEditRenderType()
```

AST · строки 53–53

```
53 Записывает в GLandscapeEditRenderMode значение ELandscapeEditRenderMode::None | (GLandscapeEditRenderMode & ELandscapeEditRenderMode::BitMaskForMask)
```

<a id="sym-1049233"></a>

## FLandscapeToolBlueprintBrush::SupportsMask

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBPCustomTools.cpp, строка 54 · function

```
bool FLandscapeToolBlueprintBrush::SupportsMask() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–54

```
54 Возвращает false
```

<a id="sym-1049234"></a>

## FLandscapeToolBlueprintBrush::EnterTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBPCustomTools.cpp, строка 56 · function

```
void FLandscapeToolBlueprintBrush::EnterTool()
```

AST · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-1049235"></a>

## FLandscapeToolBlueprintBrush::ExitTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBPCustomTools.cpp, строка 60 · function

```
void FLandscapeToolBlueprintBrush::ExitTool()
```

Передаёт управление GEditor->SelectNone с аргументами true, true. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает GEditor->SelectNone(true, true)
```

<a id="sym-1049236"></a>

## FLandscapeToolBlueprintBrush::Tick

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBPCustomTools.cpp, строка 65 · function

```
void FLandscapeToolBlueprintBrush::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 65–67

```
66 Пустое тело функции.
```

<a id="sym-1049237"></a>

## FLandscapeToolBlueprintBrush::BeginTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBPCustomTools.cpp, строка 69 · function

```
bool FLandscapeToolBlueprintBrush::BeginTool(FEditorViewportClient * ViewportClient,const FLandscapeToolTarget & Target,const FVector & InHitLocation)
```

AST · строки 69–128

```
71 Объявляет — UClass* BrushClassPtr = EdMode->UISettings->BlueprintBrush.Get();
72 Если (BrushClassPtr == nullptr)
74   Возвращает false
77 Объявляет — ALandscapeBlueprintBrushBase* DefaultObject = Cast<ALandscapeBlueprintBrushBase>(BrushClassPtr->GetDefaultObject(false));
79 Если (DefaultObject == nullptr)
81   Возвращает false
84 Объявляет — const ULandscapeEditLayerBase* EditLayer = EdMode->GetCurrentEditLayerConst();
86 Если ((EditLayer && EditLayer->SupportsBlueprintBrushes()) && (DefaultObject->CanAffectHeightmap() || DefaultObject->CanAffectWeightmap() || DefaultObject->CanAffectVisibilityLayer()))
88   Объявляет — ULandscapeInfo* Info = EdMode->CurrentToolTarget.LandscapeInfo.Get();
89   Вызывает check(Info)
91   Объявляет — FVector SpawnLocation = Info->GetLandscapeProxy()->LandscapeActorToWorld().TransformPosition(InHitLocation);
93   Объявляет — FString BrushActorString = FString::Format(TEXT("{0}_{1}"), { Info->LandscapeActor.Get()->GetActorLabel(), BrushClassPtr->GetName() });
94   Объявляет — FName BrushActorName = MakeUniqueObjectName(Info->LandscapeActor.Get()->GetLevel(), BrushClassPtr, FName(BrushActorString));
96   Объявляет — FActorSpawnParameters SpawnInfo;
97   Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
98   Записывает в SpawnInfo.bNoFail значение true
99   Записывает в SpawnInfo.OverrideLevel значение Info->LandscapeActor.Get()->GetLevel()
100   Записывает в SpawnInfo.Name значение BrushActorName
103   Если (!DefaultObject->SupportsBlueprintBrushTool())
105     Возвращает false
108   Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeEdModeBlueprintToolSpawn", "Create landscape brush"));
111   Объявляет — UActorFactory* BrushActorFactory = GEditor->FindActorFactoryForActorClass(BrushClassPtr);
113   Объявляет — UWorld* ActorWorld = ViewportClient->GetWorld();
114   Объявляет — ALandscapeBlueprintBrushBase* Brush = (BrushActorFactory != nullptr) ? CastChecked<ALandscapeBlueprintBrushBase>(BrushActorFactory->CreateActor(ActorWorld, SpawnInfo.OverrideLevel, FTransform(SpawnLocation), SpawnInfo)) : ActorWorld->SpawnActor<ALandscapeBlueprintBrushBase>(BrushClassPtr, SpawnLocation, FRotator(0.0f), SpawnInfo);
117   Записывает в EdMode->UISettings->BlueprintBrush значение nullptr
119   Вызывает Brush->SetActorLabel(BrushActorString)
121   Вызывает GEditor->SelectNone(true, true)
122   Вызывает GEditor->SelectActor(Brush, true, true)
124   Вызывает EdMode->RefreshDetailPanel()
127 Возвращает true
```

<a id="sym-1049238"></a>

## FLandscapeToolBlueprintBrush::EndTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBPCustomTools.cpp, строка 130 · function

```
void FLandscapeToolBlueprintBrush::EndTool(FEditorViewportClient * ViewportClient)
```

AST · строки 130–132

```
131 Пустое тело функции.
```

<a id="sym-1049239"></a>

## FLandscapeToolBlueprintBrush::MouseMove

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBPCustomTools.cpp, строка 134 · function

```
bool FLandscapeToolBlueprintBrush::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 134–137

```
136 Возвращает false
```

<a id="sym-1049240"></a>

## FLandscapeToolBlueprintBrush::InputKey

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBPCustomTools.cpp, строка 139 · function

```
bool FLandscapeToolBlueprintBrush::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

AST · строки 139–146

```
141 Если (InKey == EKeys::Enter && InEvent == IE_Pressed)
145 Возвращает false
```

<a id="sym-1049241"></a>

## FLandscapeToolBlueprintBrush::InputDelta

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBPCustomTools.cpp, строка 148 · function

```
bool FLandscapeToolBlueprintBrush::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 148–151

```
150 Возвращает false
```

<a id="sym-1049242"></a>

## FLandscapeToolBlueprintBrush::Render

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBPCustomTools.cpp, строка 153 · function

```
void FLandscapeToolBlueprintBrush::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 153–168

```
156 Объявляет — const ULandscapeInfo* const LandscapeInfo = EdMode->CurrentToolTarget.LandscapeInfo.Get();
157 Объявляет — const ALandscapeProxy* const LandscapeProxy = LandscapeInfo->GetLandscapeProxy();
158 Если (LandscapeProxy)
160   Объявляет — const FTransform LandscapeToWorld = LandscapeProxy->LandscapeActorToWorld();
162   Объявляет — int32 MinX, MinY, MaxX, MaxY;
163   Если (LandscapeInfo->GetLandscapeExtent(MinX, MinY, MaxX, MaxY))
```

<a id="sym-1049243"></a>

## FEdModeLandscape::InitializeTool_BlueprintBrush

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBPCustomTools.cpp, строка 174 · function

```
void FEdModeLandscape::InitializeTool_BlueprintBrush()
```

AST · строки 174–179

```
176 Объявляет — auto Tool_BlueprintBrush = MakeUnique<FLandscapeToolBlueprintBrush>(this);
177 Вызывает Tool_BlueprintBrush->ValidBrushes.Add("BrushSet_Dummy")
178 Вызывает LandscapeTools.Add(MoveTemp(Tool_BlueprintBrush))
```

<a id="sym-1049244"></a>

## FLandscapeBrush::BeginStroke

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 26 · function

```
void FLandscapeBrush::BeginStroke(float LandscapeX,float LandscapeY,FLandscapeTool * CurrentTool)
```

AST · строки 26–33

```
28 Если (!GInLandscapeBrushTransaction)
30   Вызывает GEditor->BeginTransaction(FText::Format(NSLOCTEXT("UnrealEd", "LandscapeMode_EditTransaction", "Landscape Editing: {0}"), CurrentTool->GetDisplayName()))
31   Записывает в GInLandscapeBrushTransaction значение true
```

<a id="sym-1049245"></a>

## FLandscapeBrush::EndStroke

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 35 · function

```
void FLandscapeBrush::EndStroke()
```

AST · строки 35–42

```
37 Если (ensure(GInLandscapeBrushTransaction))
39   Вызывает GEditor->EndTransaction()
40   Записывает в GInLandscapeBrushTransaction значение false
```

<a id="sym-1049246"></a>

## FLandscapeBrushCircle::CalculateFalloff

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 66 · prototype

```
float FLandscapeBrushCircle::CalculateFalloff(float Distance,float Radius,float Falloff)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1049247"></a>

## FLandscapeBrushCircle::FLandscapeBrushCircle

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 69 · function

```
FLandscapeBrushCircle::FLandscapeBrushCircle(FEdModeLandscape * InEdMode,UMaterialInterface * InBrushMaterial)
```

AST · строки 69–75

```
70 Инициализирует — : LastMousePosition(0, 0) , BrushMaterial(UE::Landscape::CreateToolLandscapeMaterialInstanceConstant(InBrushMaterial)) , bCanPaint(false) , EdMode(InEdMode)
74 Пустое тело функции.
```

<a id="sym-1049248"></a>

## FLandscapeBrushCircle::AddReferencedObjects

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 81 · function

```
void FLandscapeBrushCircle::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами BrushMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает Collector.AddReferencedObject(BrushMaterial)
```

<a id="sym-1049249"></a>

## FLandscapeBrushCircle::LeaveBrush

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 86 · function

```
void FLandscapeBrushCircle::LeaveBrush()
```

AST · строки 86–103

```
88 Цикл — for (auto It = BrushMaterialInstanceMap.CreateIterator(); It; ++It)
90   Если (ULandscapeComponent* Component = It.Key().Get())
92     Записывает в Component->EditToolRenderData.ToolMaterial значение nullptr
93     Вызывает Component->UpdateEditToolRenderData()
97 Объявляет — TArray<TWeakObjectPtr<UMaterialInstanceDynamic>> BrushMaterialInstances;
98 Вызывает ObjectPtrDecay(BrushMaterialInstanceMap).GenerateValueArray(BrushMaterialInstances)
99 Обновляет BrushMaterialFreeInstances операцией += с BrushMaterialInstances
100 Вызывает BrushMaterialInstanceMap.Empty()
101 Вызывает BrushMaterialComponents.Empty()
102 Записывает в bCanPaint значение false
```

<a id="sym-1049250"></a>

## FLandscapeBrushCircle::BeginStroke

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 105 · function

```
void FLandscapeBrushCircle::BeginStroke(float LandscapeX,float LandscapeY,FLandscapeTool * CurrentTool)
```

AST · строки 105–109

```
107 Вызывает Super::BeginStroke(LandscapeX, LandscapeY, CurrentTool)
108 Записывает в LastMousePosition значение FVector2f(LandscapeX, LandscapeY)
```

<a id="sym-1049251"></a>

## FLandscapeBrushCircle::CanPaint

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 111 · function

```
bool FLandscapeBrushCircle::CanPaint(const TSet<ULandscapeComponent * > & InAffectedComponents,bool bInHasUnloadedComponents) const
```

AST · строки 111–164

```
113 Если (bInHasUnloadedComponents)
115   Возвращает false
118 Если (!EdMode->CanEditSelectedTargetLayer())
120   Возвращает false
123 Перебор — for (const ULandscapeComponent* Component : InAffectedComponents)
125   Объявляет — const ALandscapeProxy* LandscapeProxy = Component ? Component->GetLandscapeProxy() : nullptr;
126   Если (Component == nullptr || LandscapeProxy == nullptr)
128     Возвращает false
131   Объявляет — const ULandscapeLayerInfoObject* LayerInfo = EdMode->CurrentToolTarget.LayerInfo.Get();
132   Если (((EdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Weightmap) || (EdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Visibility)) && (EdMode->UISettings->PaintingRestriction != ELandscapeLayerPaintingRestriction::None))
135     Если ((EdMode->UISettings->PaintingRestriction == ELandscapeLayerPaintingRestriction::UseComponentAllowList) && !Component->LayerAllowList.Contains(LayerInfo))
138       Возвращает false
140     Иначе
142       Объявляет — const TArray<FWeightmapLayerAllocationInfo>& ComponentWeightmapLayerAllocations = Component->GetWeightmapLayerAllocations(true);
144       Объявляет — bool bExisting = ComponentWeightmapLayerAllocations.ContainsByPredicate([LayerInfo](const FWeightmapLayerAllocationInfo& Allocation) { return Allocation.LayerInfo == LayerInfo; });
145       Если (!bExisting)
147         Если (((EdMode->UISettings->PaintingRestriction == ELandscapeLayerPaintingRestriction::ExistingOnly) || (EdMode->UISettings->PaintingRestriction == ELandscapeLayerPaintingRestriction::UseMaxLayers)) && (LandscapeProxy->MaxPaintedLayersPerComponent > 0) && (ComponentWeightmapLayerAllocations.Num() >= LandscapeProxy->MaxPaintedLayersPerComponent))
151           Возвращает false
157   Если (EdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Visibility && !Component->IsLandscapeHoleMaterialValid())
159     Возвращает false
163 Возвращает true
```

<a id="sym-1049252"></a>

## FLandscapeBrushCircle::CanPaint::__anonad98938c0102

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 144 · function

```
FLandscapeBrushCircle::CanPaint::__anonad98938c0102(const FWeightmapLayerAllocationInfo& Allocation)
```

Лямбда AST · строки 144–144

```
144 Захват лямбды — [LayerInfo]
144 Возвращает Allocation.LayerInfo == LayerInfo
```

<a id="sym-1049253"></a>

## FLandscapeBrushCircle::Tick

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 166 · function

```
void FLandscapeBrushCircle::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 166–290

```
168 Объявляет — ULandscapeInfo* LandscapeInfo = EdMode->CurrentToolTarget.LandscapeInfo.Get();
169 Объявляет — ALandscapeProxy* Proxy = LandscapeInfo->GetLandscapeProxy();
171 Объявляет — const float ScaleXY = static_cast<float>(FMath::Abs(LandscapeInfo->DrawScale.X));
172 Объявляет — const float TotalRadius = EdMode->UISettings->GetCurrentToolBrushRadius() / ScaleXY;
173 Объявляет — const float Radius = (1.0f - EdMode->UISettings->GetCurrentToolBrushFalloff()) * TotalRadius;
174 Объявляет — const float Falloff = EdMode->UISettings->GetCurrentToolBrushFalloff() * TotalRadius;
176 Объявляет — FIntRect Bounds;
177 Записывает в Bounds.Min.X значение FMath::FloorToInt(LastMousePosition.X - TotalRadius)
178 Записывает в Bounds.Min.Y значение FMath::FloorToInt(LastMousePosition.Y - TotalRadius)
179 Записывает в Bounds.Max.X значение FMath::CeilToInt( LastMousePosition.X + TotalRadius)
180 Записывает в Bounds.Max.Y значение FMath::CeilToInt( LastMousePosition.Y + TotalRadius)
182 Объявляет — TSet<ULandscapeComponent*> NewComponents;
183 Объявляет — bool bHasUnloadedComponents = false;
185 Если (!ViewportClient->IsMovingCamera() || EdMode->IsAdjustingBrush(ViewportClient))
188   Вызывает LandscapeInfo->GetComponentsInRegion(Bounds.Min.X, Bounds.Min.Y, Bounds.Max.X - 1, Bounds.Max.Y - 1, NewComponents)
189   Записывает в bHasUnloadedComponents значение LandscapeInfo->HasUnloadedComponentsInRegion(Bounds.Min.X, Bounds.Min.Y, Bounds.Max.X - 1, Bounds.Max.Y - 1)
193 Объявляет — TSet<ULandscapeComponent*> PreviousComponents;
194 Вызывает PreviousComponents.Reserve(BrushMaterialComponents.Num())
195 Вызывает Algo::TransformIf(BrushMaterialComponents, PreviousComponents, [](TWeakObjectPtr<ULandscapeComponent> Component) { return Component.IsValid(); }, [](TWeakObjectPtr<ULandscapeComponent> Component) { return Component.Get(); })
199 Цикл — for (auto It= BrushMaterialInstanceMap.CreateIterator(); It; ++It)
201   Если (!It.Key().IsValid())
203     Вызывает BrushMaterialFreeInstances.Push(It.Value())
204     Вызывает It.RemoveCurrent()
209 Цикл — for (auto It = BrushMaterialFreeInstances.CreateIterator(); It; ++It)
211   Если (!It->IsValid())
213     Вызывает It.RemoveCurrent()
218 Объявляет — TSet<ULandscapeComponent*> RemovedComponents = PreviousComponents.Difference(NewComponents);
219 Перебор — for (ULandscapeComponent* RemovedComponent : RemovedComponents)
221   Объявляет — TWeakObjectPtr<UMaterialInstanceDynamic> RemovedMaterialInstance;
222   Если (ensure(BrushMaterialInstanceMap.RemoveAndCopyValue(RemovedComponent, RemovedMaterialInstance)))
225     Вызывает check(RemovedMaterialInstance.IsValid())
226     Вызывает BrushMaterialFreeInstances.Push(RemovedMaterialInstance)
229   Записывает в RemovedComponent->EditToolRenderData.ToolMaterial значение nullptr
230   Вызывает RemovedComponent->UpdateEditToolRenderData()
234 Объявляет — TSet<ULandscapeComponent*> AddedComponents = NewComponents.Difference(PreviousComponents);
235 Перебор — for (ULandscapeComponent* AddedComponent : AddedComponents)
237   Объявляет — UMaterialInstanceDynamic* BrushMaterialInstance = nullptr;
239   Цикл с условием — while (BrushMaterialFreeInstances.Num() > 0)
241     Если (auto FreeBrushMaterialInstance = BrushMaterialFreeInstances.Pop(); FreeBrushMaterialInstance.IsValid())
243       Записывает в BrushMaterialInstance значение FreeBrushMaterialInstance.Get()
244       Выходит из ближайшего цикла или switch — break;
248   Если (!BrushMaterialInstance)
250     Записывает в BrushMaterialInstance значение UMaterialInstanceDynamic::Create(BrushMaterial, nullptr)
252   Вызывает BrushMaterialInstanceMap.Add(AddedComponent, BrushMaterialInstance)
253   Записывает в AddedComponent->EditToolRenderData.ToolMaterial значение BrushMaterialInstance
254   Вызывает AddedComponent->UpdateEditToolRenderData()
257 Вызывает BrushMaterialComponents.Empty(NewComponents.Num())
258 Вызывает Algo::Transform(NewComponents, BrushMaterialComponents, [](ULandscapeComponent* Component) { return TWeakObjectPtr<ULandscapeComponent>(Component); })
261 Объявляет — FVector WorldLocation = Proxy->LandscapeActorToWorld().TransformPosition(FVector(LastMousePosition.X, LastMousePosition.Y, 0));
264 Записывает в bCanPaint значение CanPaint(NewComponents, bHasUnloadedComponents)
266 Перебор — for (const auto& BrushMaterialInstancePair : BrushMaterialInstanceMap)
269   Объявляет — ULandscapeComponent* const Component = BrushMaterialInstancePair.Key.Get();
270   Объявляет — UMaterialInstanceDynamic* const MaterialInstance = BrushMaterialInstancePair.Value.Get();
272   Если (Component && MaterialInstance)
275     Если (!AddedComponents.Contains(Component))
277       Если (Component->EditToolRenderData.ToolMaterial == nullptr)
279         Записывает в Component->EditToolRenderData.ToolMaterial значение MaterialInstance
280         Вызывает Component->UpdateEditToolRenderData()
284     Вызывает MaterialInstance->SetScalarParameterValue(FName(TEXT("LocalRadius")), Radius)
285     Вызывает MaterialInstance->SetScalarParameterValue(FName(TEXT("LocalFalloff")), Falloff)
286     Вызывает MaterialInstance->SetDoubleVectorParameterValue(FName(TEXT("WorldPosition")), FVector4(WorldLocation.X, WorldLocation.Y, WorldLocation.Z, ScaleXY))
287     Вызывает MaterialInstance->SetScalarParameterValue("CanPaint", bCanPaint ? 1.0f : 0.0f)
```

<a id="sym-1049254"></a>

## FLandscapeBrushCircle::Tick::__anonad98938c0202

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 195 · function

```
FLandscapeBrushCircle::Tick::__anonad98938c0202(TWeakObjectPtr<ULandscapeComponent> Component)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1049254)

<a id="sym-1049255"></a>

## FLandscapeBrushCircle::Tick::__anonad98938c0302

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 195 · function

```
FLandscapeBrushCircle::Tick::__anonad98938c0302(TWeakObjectPtr<ULandscapeComponent> Component)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1049255)

<a id="sym-1049256"></a>

## FLandscapeBrushCircle::Tick::__anonad98938c0402

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 258 · function

```
FLandscapeBrushCircle::Tick::__anonad98938c0402(ULandscapeComponent* Component)
```

Лямбда AST · строки 258–258

```
258 Захват лямбды — []
258 Возвращает TWeakObjectPtr<ULandscapeComponent>(Component)
```

<a id="sym-1049257"></a>

## FLandscapeBrushCircle::MouseMove

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 292 · function

```
void FLandscapeBrushCircle::MouseMove(float LandscapeX,float LandscapeY)
```

AST · строки 292–295

```
294 Записывает в LastMousePosition значение FVector2f(LandscapeX, LandscapeY)
```

<a id="sym-1049258"></a>

## FLandscapeBrushCircle::GetOverlapInfo

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 297 · function

```
FLandscapeBrush::FOverlapInfo FLandscapeBrushCircle::GetOverlapInfo(const TArray<FLandscapeToolInteractorPosition> & InInteractorPositions) const
```

AST · строки 297–353

```
299 Объявляет — ULandscapeInfo* LandscapeInfo = EdMode->CurrentToolTarget.LandscapeInfo.Get();
300 Объявляет — const float ScaleXY = static_cast<float>(FMath::Abs(LandscapeInfo->DrawScale.X));
301 Объявляет — const float TotalRadius = EdMode->UISettings->GetCurrentToolBrushRadius() / ScaleXY;
303 Объявляет — TArray<FLandscapeToolInteractorPosition> InteractorPositions = CapInteractorPositions(InInteractorPositions);
304 Объявляет — FIntRect ExclusiveBounds;
305 Объявляет — TSet<ULandscapeComponent*> OverlappedComponents;
306 Перебор — for (const FLandscapeToolInteractorPosition& InteractorPosition : InteractorPositions)
308   Объявляет — FIntRect SpotExclusiveBounds;
309   Записывает в SpotExclusiveBounds.Min.X значение FMath::FloorToInt32(InteractorPosition.Position.X - TotalRadius)
310   Записывает в SpotExclusiveBounds.Min.Y значение FMath::FloorToInt32(InteractorPosition.Position.Y - TotalRadius)
311   Записывает в SpotExclusiveBounds.Max.X значение FMath::CeilToInt32(InteractorPosition.Position.X + TotalRadius) + 1
312   Записывает в SpotExclusiveBounds.Max.Y значение FMath::CeilToInt32(InteractorPosition.Position.Y + TotalRadius) + 1
314   Если (ExclusiveBounds.IsEmpty())
316     Записывает в ExclusiveBounds значение SpotExclusiveBounds
318   Иначе
320     Вызывает ExclusiveBounds.Union(SpotExclusiveBounds)
324   Объявляет — TSet<ULandscapeComponent*> SpotOverlappedComponents;
325   Вызывает LandscapeInfo->GetComponentsInRegion(SpotExclusiveBounds.Min.X + 1, SpotExclusiveBounds.Min.Y + 1, SpotExclusiveBounds.Max.X - 1, SpotExclusiveBounds.Max.Y - 1, SpotOverlappedComponents)
326   Вызывает OverlappedComponents.Append(SpotOverlappedComponents)
330 Объявляет — int32 MinX, MaxX, MinY, MaxY;
331 Если (!ensure(LandscapeInfo->GetLandscapeExtent(MinX, MinY, MaxX, MaxY)))
334   Возвращает FLandscapeBrush::FOverlapInfo()
337 Вызывает ExclusiveBounds.Clip(FIntRect(MinX, MinY, MaxX + 1, MaxY + 1))
338 Если (ExclusiveBounds.Area() <= 0)
341   Возвращает FLandscapeBrush::FOverlapInfo()
344 Объявляет — FLandscapeBrush::FOverlapInfo Result;
345 Записывает в Result.ExclusiveBounds значение ExclusiveBounds
346 Записывает в Result.OverlappedLoadedComponents значение OverlappedComponents
350 Записывает в Result.bOverlapsUnloadedComponents значение LandscapeInfo->HasUnloadedComponentsInRegion(ExclusiveBounds.Min.X, ExclusiveBounds.Min.Y, ExclusiveBounds.Max.X, ExclusiveBounds.Max.Y)
352 Возвращает Result
```

<a id="sym-1049259"></a>

## FLandscapeBrushCircle::ApplyBrush

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 355 · function

```
FLandscapeBrushData FLandscapeBrushCircle::ApplyBrush(const TArray<FLandscapeToolInteractorPosition> & InInteractorPositions)
```

AST · строки 355–430

```
359 Если (!bCanPaint)
361   Возвращает FLandscapeBrushData()
364 Объявляет — ULandscapeInfo* LandscapeInfo = EdMode->CurrentToolTarget.LandscapeInfo.Get();
365 Объявляет — const float ScaleXY = static_cast<float>(FMath::Abs(LandscapeInfo->DrawScale.X));
366 Объявляет — const float TotalRadius = EdMode->UISettings->GetCurrentToolBrushRadius() / ScaleXY;
367 Объявляет — const float Radius = (1.0f - EdMode->UISettings->GetCurrentToolBrushFalloff()) * TotalRadius;
368 Объявляет — const float Falloff = EdMode->UISettings->GetCurrentToolBrushFalloff() * TotalRadius;
370 Объявляет — FLandscapeBrush::FOverlapInfo OverlapInfo = GetOverlapInfo(InInteractorPositions);
372 Если (OverlapInfo.ExclusiveBounds.IsEmpty() || OverlapInfo.bOverlapsUnloadedComponents)
374   Возвращает FLandscapeBrushData()
378 Объявляет — TArray<FLandscapeToolInteractorPosition> InteractorPositions = CapInteractorPositions(InInteractorPositions);
380 Объявляет — FLandscapeBrushData BrushData(OverlapInfo.ExclusiveBounds);
382 Перебор — for (const FLandscapeToolInteractorPosition& InteractorPosition : InteractorPositions)
384   Объявляет — FIntRect SpotExclusiveBounds;
385   Записывает в SpotExclusiveBounds.Min.X значение FMath::FloorToInt32(InteractorPosition.Position.X - TotalRadius)
386   Записывает в SpotExclusiveBounds.Min.Y значение FMath::FloorToInt32(InteractorPosition.Position.Y - TotalRadius)
387   Записывает в SpotExclusiveBounds.Max.X значение FMath::CeilToInt32(InteractorPosition.Position.X + TotalRadius) + 1
388   Записывает в SpotExclusiveBounds.Max.Y значение FMath::CeilToInt32(InteractorPosition.Position.Y + TotalRadius) + 1
389   Вызывает SpotExclusiveBounds.Clip(OverlapInfo.ExclusiveBounds)
391   Цикл — for (int32 Y = SpotExclusiveBounds.Min.Y; Y < SpotExclusiveBounds.Max.Y; Y++)
393     Объявляет — float* Scanline = BrushData.GetDataPtr(FIntPoint(0, Y));
395     Цикл — for (int32 X = SpotExclusiveBounds.Min.X; X < SpotExclusiveBounds.Max.X; X++)
397       Объявляет — float PrevAmount = Scanline[X];
398       Если (PrevAmount < 1.0f)
401         Объявляет — float MouseDist = static_cast<float>(FMath::Sqrt(FMath::Square(InteractorPosition.Position.X - X) + FMath::Square(InteractorPosition.Position.Y - Y)));
403         Объявляет — float PaintAmount = CalculateFalloff(MouseDist, Radius, Falloff);
405         Если (PaintAmount > 0.0f)
407           Если (EdMode->CurrentTool && EdMode->CurrentTool->GetToolType() != ELandscapeToolType::Mask && EdMode->UISettings->bUseSelectedRegion && LandscapeInfo->SelectedRegion.Num() > 0)
410             Объявляет — float MaskValue = LandscapeInfo->SelectedRegion.FindRef(FIntPoint(X, Y));
411             Если (EdMode->UISettings->bUseNegativeMask)
413               Записывает в MaskValue значение 1.0f - MaskValue
415             Обновляет PaintAmount операцией *= с MaskValue
418           Если (PaintAmount > PrevAmount)
421             Записывает в Scanline[X] значение PaintAmount
429 Возвращает BrushData
```

<a id="sym-1049260"></a>

## FLandscapeBrushCircle::CapInteractorPositions

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 433 · function

```
TArray<FLandscapeToolInteractorPosition> FLandscapeBrushCircle::CapInteractorPositions(const TArray<FLandscapeToolInteractorPosition> & InInteractorPositions)
```

AST · строки 433–452

```
436 Объявляет — static constexpr int32 MaxInteractorPositions = 10;
437 Объявляет — TArray<FLandscapeToolInteractorPosition> OutInteractorPositions;
438 Если (InInteractorPositions.Num() > MaxInteractorPositions)
440   Вызывает OutInteractorPositions.Reserve(MaxInteractorPositions)
441   Цикл — for (int32 i = 0; i < MaxInteractorPositions; ++i)
444     Вызывает OutInteractorPositions.Add(InInteractorPositions[(i * (InInteractorPositions.Num() - 1)) / (MaxInteractorPositions - 1)])
447 Иначе
449   Записывает в OutInteractorPositions значение InInteractorPositions
451 Возвращает OutInteractorPositions
```

<a id="sym-1049261"></a>

## FLandscapeBrushComponent::GetBrushName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 465 · function

```
const TCHAR * FLandscapeBrushComponent::GetBrushName()
```

Возвращает результат TEXT с аргументами "Component". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–465

```
465 Возвращает TEXT("Component")
```

<a id="sym-1049262"></a>

## FLandscapeBrushComponent::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 466 · function

```
FText FLandscapeBrushComponent::GetDisplayName()
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Brush_Component", "Component". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–466

```
466 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Brush_Component", "Component")
```

<a id="sym-1049263"></a>

## FLandscapeBrushComponent::FLandscapeBrushComponent

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 476 · function

```
FLandscapeBrushComponent::FLandscapeBrushComponent(FEdModeLandscape * InEdMode)
```

AST · строки 476–482

```
477 Инициализирует — : BrushMaterial(nullptr) , EdMode(InEdMode)
480 Объявляет — UMaterial* BaseBrushMaterial = LoadObject<UMaterial>(nullptr, TEXT("/Engine/EditorLandscapeResources/SelectBrushMaterial.SelectBrushMaterial"));
481 Записывает в BrushMaterial значение UE::Landscape::CreateToolLandscapeMaterialInstanceConstant(BaseBrushMaterial)
```

<a id="sym-1049264"></a>

## FLandscapeBrushComponent::AddReferencedObjects

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 485 · function

```
void FLandscapeBrushComponent::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами BrushMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 485–488

```
487 Вызывает Collector.AddReferencedObject(BrushMaterial)
```

<a id="sym-1049265"></a>

## FLandscapeBrushComponent::GetBrushType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 490 · function

```
ELandscapeBrushType FLandscapeBrushComponent::GetBrushType()
```

AST · строки 490–490

```
490 Возвращает ELandscapeBrushType::Component
```

<a id="sym-1049266"></a>

## FLandscapeBrushComponent::LeaveBrush

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 492 · function

```
void FLandscapeBrushComponent::LeaveBrush()
```

AST · строки 492–503

```
494 Перебор — for (TWeakObjectPtr<ULandscapeComponent> ComponentWeakPtr : BrushMaterialComponents)
496   Если (ULandscapeComponent* Component = ComponentWeakPtr.Get())
498     Записывает в Component->EditToolRenderData.ToolMaterial значение nullptr
499     Вызывает Component->UpdateEditToolRenderData()
502 Вызывает BrushMaterialComponents.Empty()
```

<a id="sym-1049267"></a>

## FLandscapeBrushComponent::BeginStroke

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 505 · function

```
void FLandscapeBrushComponent::BeginStroke(float LandscapeX,float LandscapeY,FLandscapeTool * CurrentTool)
```

AST · строки 505–509

```
507 Вызывает Super::BeginStroke(LandscapeX, LandscapeY, CurrentTool)
508 Записывает в LastMousePosition значение FVector2D(LandscapeX, LandscapeY)
```

<a id="sym-1049268"></a>

## FLandscapeBrushComponent::Tick

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 511 · function

```
void FLandscapeBrushComponent::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 511–577

```
513 Объявляет — TSet<TWeakObjectPtr<ULandscapeComponent>, TWeakObjectPtrSetKeyFuncs<TWeakObjectPtr<ULandscapeComponent>>> NewComponents;
516 Если (!ViewportClient->IsMovingCamera() || EdMode->IsAdjustingBrush(ViewportClient))
518   Объявляет — ULandscapeInfo* LandscapeInfo = EdMode->CurrentToolTarget.LandscapeInfo.Get();
519   Если (LandscapeInfo && LandscapeInfo->ComponentSizeQuads > 0)
521     Объявляет — const int32 BrushSize = FMath::Max(EdMode->UISettings->BrushComponentSize, 0);
523     Объявляет — const float BrushOriginX = static_cast<float>(LastMousePosition.X / LandscapeInfo->ComponentSizeQuads - (BrushSize - 1) / 2.0f);
524     Объявляет — const float BrushOriginY = static_cast<float>(LastMousePosition.Y / LandscapeInfo->ComponentSizeQuads - (BrushSize - 1) / 2.0f);
525     Объявляет — const int32 ComponentIndexX = FMath::FloorToInt(BrushOriginX);
526     Объявляет — const int32 ComponentIndexY = FMath::FloorToInt(BrushOriginY);
527     Записывает в BrushExtentsInclusive.Min значение FIntPoint(ComponentIndexX * LandscapeInfo->ComponentSizeQuads, ComponentIndexY * LandscapeInfo->ComponentSizeQuads)
528     Записывает в BrushExtentsInclusive.Max значение FIntPoint((ComponentIndexX + BrushSize) * LandscapeInfo->ComponentSizeQuads + 1, (ComponentIndexY + BrushSize) * LandscapeInfo->ComponentSizeQuads + 1)
530     Цикл — for (int32 YIndex = 0; YIndex < BrushSize; ++YIndex)
532       Цикл — for (int32 XIndex = 0; XIndex < BrushSize; ++XIndex)
534         Объявляет — ULandscapeComponent* Component = LandscapeInfo->XYtoComponentMap.FindRef(FIntPoint((ComponentIndexX + XIndex), (ComponentIndexY + YIndex)));
535         Если (Component && FLevelUtils::IsLevelVisible(Component->GetLandscapeProxy()->GetLevel()))
538           Если (EdMode->CurrentTool->GetToolName() == FName("MoveToLevel"))
540             Если (Component->GetLandscapeProxy() && !Component->GetLandscapeProxy()->GetLevel()->IsCurrentLevel())
542               Вызывает NewComponents.Add(Component)
545           Иначе
547             Вызывает NewComponents.Add(Component)
554     Перебор — for (TWeakObjectPtr<ULandscapeComponent> NewComponent : NewComponents)
556       Если (NewComponent.IsValid())
558         Записывает в NewComponent->EditToolRenderData.ToolMaterial значение BrushMaterial
559         Вызывает NewComponent->UpdateEditToolRenderData()
566 Объявляет — TSet<TWeakObjectPtr<ULandscapeComponent>, TWeakObjectPtrSetKeyFuncs<TWeakObjectPtr<ULandscapeComponent>>> RemovedComponents = BrushMaterialComponents.Difference(NewComponents);
567 Перебор — for (TWeakObjectPtr<ULandscapeComponent> RemovedComponent : RemovedComponents)
569   Если (RemovedComponent.IsValid())
571     Записывает в RemovedComponent->EditToolRenderData.ToolMaterial значение nullptr
572     Вызывает RemovedComponent->UpdateEditToolRenderData()
576 Записывает в BrushMaterialComponents значение MoveTemp(NewComponents)
```

<a id="sym-1049269"></a>

## FLandscapeBrushComponent::MouseMove

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 579 · function

```
void FLandscapeBrushComponent::MouseMove(float LandscapeX,float LandscapeY)
```

AST · строки 579–582

```
581 Записывает в LastMousePosition значение FVector2D(LandscapeX, LandscapeY)
```

<a id="sym-1049270"></a>

## FLandscapeBrushComponent::GetLastMousePosition

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 584 · function

```
TOptional<FVector2D> FLandscapeBrushComponent::GetLastMousePosition() const
```

AST · строки 584–587

```
586 Возвращает LastMousePosition
```

<a id="sym-1049271"></a>

## FLandscapeBrushComponent::ApplyBrush

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 589 · function

```
FLandscapeBrushData FLandscapeBrushComponent::ApplyBrush(const TArray<FLandscapeToolInteractorPosition> & InteractorPositions)
```

AST · строки 589–675

```
592 Объявляет — ULandscapeInfo* LandscapeInfo = EdMode->CurrentToolTarget.LandscapeInfo.Get();
594 Объявляет — FIntRect ExclusiveBounds(INT_MAX, INT_MAX, INT_MIN, INT_MIN);
597 Если (EdMode->CurrentTool->GetToolName() == FName("AddComponent"))
599   Объявляет — const int32 BrushSize = FMath::Max(EdMode->UISettings->BrushComponentSize, 0);
601   Объявляет — const float BrushOriginX = static_cast<float>(LastMousePosition.X / LandscapeInfo->ComponentSizeQuads - (BrushSize - 1) / 2.0f);
602   Объявляет — const float BrushOriginY = static_cast<float>(LastMousePosition.Y / LandscapeInfo->ComponentSizeQuads - (BrushSize - 1) / 2.0f);
603   Объявляет — const int32 ComponentIndexX = FMath::FloorToInt(BrushOriginX);
604   Объявляет — const int32 ComponentIndexY = FMath::FloorToInt(BrushOriginY);
606   Записывает в ExclusiveBounds.Min.X значение (ComponentIndexX) * LandscapeInfo->ComponentSizeQuads
607   Записывает в ExclusiveBounds.Min.Y значение (ComponentIndexY) * LandscapeInfo->ComponentSizeQuads
608   Записывает в ExclusiveBounds.Max.X значение (ComponentIndexX + BrushSize) * LandscapeInfo->ComponentSizeQuads + 1
609   Записывает в ExclusiveBounds.Max.Y значение (ComponentIndexY + BrushSize) * LandscapeInfo->ComponentSizeQuads + 1
611 Иначе
614   Цикл — for (auto It = BrushMaterialComponents.CreateIterator(); It; ++It)
616     Если (!It->IsValid())
618       Вызывает It.RemoveCurrent()
621   Если (BrushMaterialComponents.Num() == 0)
623     Возвращает FLandscapeBrushData()
627   Перебор — for (TWeakObjectPtr<ULandscapeComponent> Component : BrushMaterialComponents)
629     Вызывает check(Component.IsValid())
630     Вызывает Component->GetComponentExtent(ExclusiveBounds.Min.X, ExclusiveBounds.Min.Y, ExclusiveBounds.Max.X, ExclusiveBounds.Max.Y)
633   Вызывает check((ExclusiveBounds.Min.X != INT_MAX) && (ExclusiveBounds.Min.Y != INT_MAX) && (ExclusiveBounds.Max.X != INT_MIN) && (ExclusiveBounds.Max.Y != INT_MIN))
636   Обновляет ExclusiveBounds.Max операцией += с FIntPoint(1, 1)
639 Объявляет — FLandscapeBrushData BrushData(ExclusiveBounds);
641 Цикл — for (int32 Y = ExclusiveBounds.Min.Y; Y < ExclusiveBounds.Max.Y; Y++)
643   Объявляет — float* Scanline = BrushData.GetDataPtr(FIntPoint(0, Y));
645   Цикл — for (int32 X = ExclusiveBounds.Min.X; X < ExclusiveBounds.Max.X; X++)
647     Объявляет — const int32 ComponentIndexX = FMath::FloorToInt(static_cast<float>(X) / LandscapeInfo->ComponentSizeQuads);
648     Объявляет — const int32 ComponentIndexY = FMath::FloorToInt(static_cast<float>(Y) / LandscapeInfo->ComponentSizeQuads);
650     Если (EdMode->UISettings->bBrushComponentIncludeBorder || ((X > BrushExtentsInclusive.Min.X) && (X < (BrushExtentsInclusive.Max.X - 1)) && (Y > BrushExtentsInclusive.Min.Y) && (Y < (BrushExtentsInclusive.Max.Y - 1))))
656       Объявляет — float PaintAmount = 1.0f;
657       Если (EdMode->CurrentTool && EdMode->CurrentTool->GetToolType() != ELandscapeToolType::Mask && EdMode->UISettings->bUseSelectedRegion && LandscapeInfo->SelectedRegion.Num() > 0)
660         Объявляет — float MaskValue = LandscapeInfo->SelectedRegion.FindRef(FIntPoint(X, Y));
661         Если (EdMode->UISettings->bUseNegativeMask)
663           Записывает в MaskValue значение 1.0f - MaskValue
665         Обновляет PaintAmount операцией *= с MaskValue
669       Записывает в Scanline[X] значение PaintAmount
674 Возвращает BrushData
```

<a id="sym-1049272"></a>

## FLandscapeBrushGizmo::GetBrushName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 688 · function

```
const TCHAR * FLandscapeBrushGizmo::GetBrushName()
```

Возвращает результат TEXT с аргументами "Gizmo". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 688–688

```
688 Возвращает TEXT("Gizmo")
```

<a id="sym-1049273"></a>

## FLandscapeBrushGizmo::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 689 · function

```
FText FLandscapeBrushGizmo::GetDisplayName()
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Brush_Gizmo", "Gizmo". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 689–689

```
689 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Brush_Gizmo", "Gizmo")
```

<a id="sym-1049274"></a>

## FLandscapeBrushGizmo::FLandscapeBrushGizmo

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 696 · function

```
FLandscapeBrushGizmo::FLandscapeBrushGizmo(FEdModeLandscape * InEdMode)
```

AST · строки 696–702

```
697 Инициализирует — : BrushMaterial(nullptr) , EdMode(InEdMode)
700 Объявляет — UMaterialInterface* GizmoMaterial = LoadObject<UMaterialInstanceConstant>(nullptr, TEXT("/Engine/EditorLandscapeResources/MaskBrushMaterial_Gizmo.MaskBrushMaterial_Gizmo"));
701 Записывает в BrushMaterial значение UMaterialInstanceDynamic::Create(UE::Landscape::CreateToolLandscapeMaterialInstanceConstant(GizmoMaterial), nullptr)
```

<a id="sym-1049275"></a>

## FLandscapeBrushGizmo::AddReferencedObjects

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 705 · function

```
void FLandscapeBrushGizmo::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами BrushMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 705–708

```
707 Вызывает Collector.AddReferencedObject(BrushMaterial)
```

<a id="sym-1049276"></a>

## FLandscapeBrushGizmo::GetBrushType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 710 · function

```
ELandscapeBrushType FLandscapeBrushGizmo::GetBrushType()
```

AST · строки 710–710

```
710 Возвращает ELandscapeBrushType::Gizmo
```

<a id="sym-1049277"></a>

## FLandscapeBrushGizmo::EnterBrush

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 712 · function

```
void FLandscapeBrushGizmo::EnterBrush()
```

AST · строки 712–721

```
715 Объявляет — ALandscapeGizmoActiveActor* Gizmo = EdMode->UISettings->CurrentGizmoActor.Get();
716 Если (Gizmo)
718   Вызывает GEditor->SelectNone(false, true)
719   Вызывает GEditor->SelectActor(Gizmo, true, false, true)
```

<a id="sym-1049278"></a>

## FLandscapeBrushGizmo::LeaveBrush

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 723 · function

```
void FLandscapeBrushGizmo::LeaveBrush()
```

AST · строки 723–734

```
725 Перебор — for (TWeakObjectPtr<ULandscapeComponent> ComponentWeakPtr : BrushMaterialComponents)
727   Если (ULandscapeComponent* Component = ComponentWeakPtr.Get())
729     Записывает в Component->EditToolRenderData.ToolMaterial значение nullptr
730     Вызывает Component->UpdateEditToolRenderData()
733 Вызывает BrushMaterialComponents.Empty()
```

<a id="sym-1049279"></a>

## FLandscapeBrushGizmo::Tick

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 736 · function

```
void FLandscapeBrushGizmo::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 736–811

```
738 Если (GLandscapeEditRenderMode & ELandscapeEditRenderMode::Gizmo || GLandscapeEditRenderMode & ELandscapeEditRenderMode::Select)
740   Объявляет — ALandscapeGizmoActiveActor* Gizmo = EdMode->UISettings->CurrentGizmoActor.Get();
742   Если (Gizmo && Gizmo->TargetLandscapeInfo.IsValid() && (Gizmo->TargetLandscapeInfo == EdMode->CurrentToolTarget.LandscapeInfo.Get()) && Gizmo->GizmoTexture && Gizmo->GetRootComponent())
744     Объявляет — ULandscapeInfo* LandscapeInfo = Gizmo->TargetLandscapeInfo.Get();
745     Если (LandscapeInfo && LandscapeInfo->GetLandscapeProxy())
747       Объявляет — float ScaleXY = static_cast<float>(FMath::Abs(LandscapeInfo->DrawScale.X));
748       Объявляет — FMatrix LToW = LandscapeInfo->GetLandscapeProxy()->LandscapeActorToWorld().ToMatrixWithScale();
749       Объявляет — FMatrix WToL = LToW.InverseFast();
751       Объявляет — UTexture2D* DataTexture = Gizmo->GizmoTexture;
752       Объявляет — FIntRect Bounds(MAX_int32, MAX_int32, MIN_int32, MIN_int32);
753       Объявляет — FVector LocalPos[4];
755       Цикл — for (int32 i = 0; i < 4; ++i)
758         Записывает в LocalPos[i] значение WToL.TransformPosition(Gizmo->FrustumVerts[i])
759         Записывает в Bounds.Min.X значение FMath::Min(Bounds.Min.X, (int32)LocalPos[i].X)
760         Записывает в Bounds.Min.Y значение FMath::Min(Bounds.Min.Y, (int32)LocalPos[i].Y)
761         Записывает в Bounds.Max.X значение FMath::Max(Bounds.Max.X, (int32)LocalPos[i].X)
762         Записывает в Bounds.Max.Y значение FMath::Max(Bounds.Max.Y, (int32)LocalPos[i].Y)
766       Объявляет — TSet<ULandscapeComponent*> NewComponents;
767       Вызывает LandscapeInfo->GetComponentsInRegion(Bounds.Min.X, Bounds.Min.Y, Bounds.Max.X - 1, Bounds.Max.Y - 1, NewComponents)
769       Объявляет — float SquaredScaleXY = FMath::Square(ScaleXY);
770       Объявляет — FLinearColor AlphaScaleBias( SquaredScaleXY / FMath::Max<float>(1.f, Gizmo->GetWidth() * DataTexture->GetSizeX()), SquaredScaleXY / FMath::Max<float>(1.f, Gizmo->GetHeight() * DataTexture->GetSizeY()), static_cast<float>(Gizmo->TextureScale.X), static_cast<float>(Gizmo->TextureScale.Y) );
776       Вызывает BrushMaterial->SetVectorParameterValue(FName(TEXT("AlphaScaleBias")), AlphaScaleBias)
778       Объявляет — float Angle = static_cast<float>(-EdMode->UISettings->CurrentGizmoActor->GetActorRotation().Euler().Z * PI / 180.0f);
779       Объявляет — FVector4 LandscapeLocation(EdMode->UISettings->CurrentGizmoActor->GetActorLocation().X, EdMode->UISettings->CurrentGizmoActor->GetActorLocation().Y, EdMode->UISettings->CurrentGizmoActor->GetActorLocation().Z, Angle);
781       Вызывает BrushMaterial->SetDoubleVectorParameterValue(FName(TEXT("LandscapeLocation")), LandscapeLocation)
782       Вызывает BrushMaterial->SetTextureParameterValue(FName(TEXT("AlphaTexture")), DataTexture)
785       Перебор — for (ULandscapeComponent* NewComponent : NewComponents)
787         Записывает в NewComponent->EditToolRenderData.GizmoMaterial значение ((Gizmo->DataType != LGT_None) && (GLandscapeEditRenderMode & ELandscapeEditRenderMode::Gizmo) ? BrushMaterial : nullptr)
788         Вызывает NewComponent->UpdateEditToolRenderData()
792       Объявляет — TSet<TWeakObjectPtr<ULandscapeComponent>, TWeakObjectPtrSetKeyFuncs<TWeakObjectPtr<ULandscapeComponent>>> NewComponentsWeakSet;
793       Вызывает NewComponentsWeakSet.Reserve(NewComponents.Num())
794       Вызывает Algo::Transform(NewComponents, NewComponentsWeakSet, [](ULandscapeComponent* Component) { return TWeakObjectPtr<ULandscapeComponent>(Component); })
797       Объявляет — TSet<TWeakObjectPtr<ULandscapeComponent>, TWeakObjectPtrSetKeyFuncs<TWeakObjectPtr<ULandscapeComponent>>> RemovedComponents = BrushMaterialComponents.Difference(NewComponentsWeakSet);
798       Перебор — for (TWeakObjectPtr<ULandscapeComponent> RemovedComponent : RemovedComponents)
800         Если (RemovedComponent.IsValid())
802           Записывает в RemovedComponent->EditToolRenderData.GizmoMaterial значение nullptr
803           Вызывает RemovedComponent->UpdateEditToolRenderData()
807       Записывает в BrushMaterialComponents значение MoveTemp(NewComponentsWeakSet)
```

<a id="sym-1049280"></a>

## FLandscapeBrushGizmo::Tick::__anonad98938c0502

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 794 · function

```
FLandscapeBrushGizmo::Tick::__anonad98938c0502(ULandscapeComponent* Component)
```

Лямбда AST · строки 794–794

```
794 Захват лямбды — []
794 Возвращает TWeakObjectPtr<ULandscapeComponent>(Component)
```

<a id="sym-1049281"></a>

## FLandscapeBrushGizmo::MouseMove

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 813 · function

```
void FLandscapeBrushGizmo::MouseMove(float LandscapeX,float LandscapeY)
```

AST · строки 813–815

```
814 Пустое тело функции.
```

<a id="sym-1049282"></a>

## FLandscapeBrushGizmo::InputKey

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 817 · function

```
TOptional<bool> FLandscapeBrushGizmo::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

AST · строки 817–836

```
820 Если (InKey == EKeys::LeftMouseButton && InEvent == IE_Pressed)
822   Объявляет — int32 HitX = InViewport->GetMouseX();
823   Объявляет — int32 HitY = InViewport->GetMouseY();
824   Объявляет — HHitProxy* HitProxy = InViewport->GetHitProxy(HitX, HitY);
826   Объявляет — HActor* ActorHitProxy = HitProxyCast<HActor>(HitProxy);
827   Если (ActorHitProxy && ActorHitProxy->Actor->IsA<ALandscapeGizmoActor>())
830     Возвращает TOptional<bool>(false)
835 Возвращает TOptional<bool>()
```

<a id="sym-1049283"></a>

## FLandscapeBrushGizmo::ApplyBrush

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 838 · function

```
FLandscapeBrushData FLandscapeBrushGizmo::ApplyBrush(const TArray<FLandscapeToolInteractorPosition> & InteractorPositions)
```

AST · строки 838–938

```
841 Объявляет — ALandscapeGizmoActiveActor* Gizmo = EdMode->UISettings->CurrentGizmoActor.Get();
842 Объявляет — ULandscapeInfo* LandscapeInfo = EdMode->CurrentToolTarget.LandscapeInfo.Get();
844 Если (!Gizmo || !Gizmo->GetRootComponent())
846   Возвращает FLandscapeBrushData()
849 Записывает в Gizmo->TargetLandscapeInfo значение LandscapeInfo
850 Объявляет — float ScaleXY = static_cast<float>(FMath::Abs(LandscapeInfo->DrawScale.X));
853 Объявляет — FIntRect ExclusiveBounds(INT_MAX, INT_MAX, INT_MIN, INT_MIN);
856 Цикл — for (auto It = BrushMaterialComponents.CreateIterator(); It; ++It)
858   Если (!It->IsValid())
860     Вызывает It.RemoveCurrent()
863 Если (BrushMaterialComponents.Num() == 0)
865   Возвращает FLandscapeBrushData()
868 Перебор — for (TWeakObjectPtr<ULandscapeComponent> Component : BrushMaterialComponents)
870   Вызывает check(Component.IsValid())
871   Вызывает Component->GetComponentExtent(ExclusiveBounds.Min.X, ExclusiveBounds.Min.Y, ExclusiveBounds.Max.X, ExclusiveBounds.Max.Y)
874 Вызывает check((ExclusiveBounds.Min.X != INT_MAX) && (ExclusiveBounds.Min.Y != INT_MAX) && (ExclusiveBounds.Max.X != INT_MIN) && (ExclusiveBounds.Max.Y != INT_MIN))
877 Обновляет ExclusiveBounds.Max операцией += с FIntPoint(1, 1)
879 Объявляет — FLandscapeBrushData BrushData(ExclusiveBounds);
882 Объявляет — const float LW = Gizmo->GetWidth() / (2 * ScaleXY);
883 Объявляет — const float LH = Gizmo->GetHeight() / (2 * ScaleXY);
885 Объявляет — FMatrix WToL = LandscapeInfo->GetLandscapeProxy()->LandscapeActorToWorld().ToMatrixWithScale().InverseFast();
886 Объявляет — FVector BaseLocation = WToL.TransformPosition(Gizmo->GetActorLocation());
887 Объявляет — FMatrix LandscapeToGizmoLocal = (FTranslationMatrix(FVector(-LW + 0.5, -LH + 0.5, 0)) * FRotationTranslationMatrix(FRotator(0, Gizmo->GetActorRotation().Yaw, 0), FVector(BaseLocation.X, BaseLocation.Y, 0))).InverseFast();
890 Объявляет — float W = Gizmo->GetWidth() / ScaleXY;
891 Объявляет — float H = Gizmo->GetHeight() / ScaleXY;
893 Цикл — for (int32 Y = ExclusiveBounds.Min.Y; Y < ExclusiveBounds.Max.Y; Y++)
895   Объявляет — float* Scanline = BrushData.GetDataPtr(FIntPoint(0, Y));
897   Цикл — for (int32 X = ExclusiveBounds.Min.X; X < ExclusiveBounds.Max.X; X++)
899     Объявляет — FVector GizmoLocal = LandscapeToGizmoLocal.TransformPosition(FVector(X, Y, 0));
900     Если (GizmoLocal.X < W && GizmoLocal.X > 0 && GizmoLocal.Y < H && GizmoLocal.Y > 0)
902       Объявляет — float PaintAmount = 1.0f;
904       Если (EdMode->UISettings->bSmoothGizmoBrush)
906         Объявляет — FVector TransformedLocal(FMath::Abs(GizmoLocal.X - LW), FMath::Abs(GizmoLocal.Y - LH) * (W / H), 0);
907         Объявляет — float FalloffRadius = LW * EdMode->UISettings->GetCurrentToolBrushFalloff();
908         Объявляет — float SquareRadius = LW - FalloffRadius;
909         Объявляет — float Cos = static_cast<float>(FMath::Abs(TransformedLocal.X) / TransformedLocal.Size2D());
910         Объявляет — float Sin = static_cast<float>(FMath::Abs(TransformedLocal.Y) / TransformedLocal.Size2D());
911         Объявляет — float RatioX = FalloffRadius > 0.0f ? 1.0f - FMath::Clamp<float>(static_cast<float>((FMath::Abs(TransformedLocal.X) - Cos*SquareRadius) / FalloffRadius), 0.0f, 1.0f) : 1.0f;
912         Объявляет — float RatioY = FalloffRadius > 0.0f ? 1.0f - FMath::Clamp<float>(static_cast<float>((FMath::Abs(TransformedLocal.Y) - Sin*SquareRadius) / FalloffRadius), 0.0f, 1.0f) : 1.0f;
913         Объявляет — float Ratio = TransformedLocal.Size2D() > SquareRadius ? RatioX * RatioY : 1.0f;
914         Записывает в PaintAmount значение Ratio*Ratio*(3 - 2 * Ratio)
917       Если (PaintAmount)
919         Если (EdMode->CurrentTool && EdMode->CurrentTool->GetToolType() != ELandscapeToolType::Mask && EdMode->UISettings->bUseSelectedRegion && LandscapeInfo->SelectedRegion.Num() > 0)
922           Объявляет — float MaskValue = LandscapeInfo->SelectedRegion.FindRef(FIntPoint(X, Y));
923           Если (EdMode->UISettings->bUseNegativeMask)
925             Записывает в MaskValue значение 1.0f - MaskValue
927           Обновляет PaintAmount операцией *= с MaskValue
931         Записывает в Scanline[X] значение PaintAmount
937 Возвращает BrushData
```

<a id="sym-1049284"></a>

## FLandscapeBrushSplines::GetBrushName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 949 · function

```
const TCHAR * FLandscapeBrushSplines::GetBrushName()
```

Возвращает результат TEXT с аргументами "Splines". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 949–949

```
949 Возвращает TEXT("Splines")
```

<a id="sym-1049285"></a>

## FLandscapeBrushSplines::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 950 · function

```
FText FLandscapeBrushSplines::GetDisplayName()
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Brush_Splines", "Splines". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 950–950

```
950 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Brush_Splines", "Splines")
```

<a id="sym-1049286"></a>

## FLandscapeBrushSplines::FLandscapeBrushSplines

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 954 · function

```
FLandscapeBrushSplines::FLandscapeBrushSplines(FEdModeLandscape * InEdMode)
```

AST · строки 954–957

```
955 Инициализирует — : EdMode(InEdMode)
956 Пустое тело функции.
```

<a id="sym-1049287"></a>

## FLandscapeBrushSplines::~FLandscapeBrushSplines

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 959 · function

```
FLandscapeBrushSplines::~FLandscapeBrushSplines()
```

AST · строки 959–961

```
960 Пустое тело функции.
```

<a id="sym-1049288"></a>

## FLandscapeBrushSplines::GetBrushType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 963 · function

```
ELandscapeBrushType FLandscapeBrushSplines::GetBrushType()
```

AST · строки 963–963

```
963 Возвращает ELandscapeBrushType::Splines
```

<a id="sym-1049289"></a>

## FLandscapeBrushSplines::MouseMove

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 965 · function

```
void FLandscapeBrushSplines::MouseMove(float LandscapeX,float LandscapeY)
```

AST · строки 965–967

```
966 Пустое тело функции.
```

<a id="sym-1049290"></a>

## FLandscapeBrushSplines::ApplyBrush

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 969 · function

```
FLandscapeBrushData FLandscapeBrushSplines::ApplyBrush(const TArray<FLandscapeToolInteractorPosition> & InteractorPositions)
```

Возвращает результат FLandscapeBrushData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 969–972

```
971 Возвращает FLandscapeBrushData()
```

<a id="sym-1049291"></a>

## FLandscapeBrushDummy::GetBrushName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 983 · function

```
const TCHAR * FLandscapeBrushDummy::GetBrushName()
```

Возвращает результат TEXT с аргументами "Circle_Dummy". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 983–983

```
983 Возвращает TEXT("Circle_Dummy")
```

<a id="sym-1049292"></a>

## FLandscapeBrushDummy::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 984 · function

```
FText FLandscapeBrushDummy::GetDisplayName()
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Brush_None", "None". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 984–984

```
984 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Brush_None", "None")
```

<a id="sym-1049293"></a>

## FLandscapeBrushDummy::FLandscapeBrushDummy

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 988 · function

```
FLandscapeBrushDummy::FLandscapeBrushDummy(FEdModeLandscape * InEdMode)
```

AST · строки 988–991

```
989 Инициализирует — : EdMode(InEdMode)
990 Пустое тело функции.
```

<a id="sym-1049294"></a>

## FLandscapeBrushDummy::~FLandscapeBrushDummy

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 993 · function

```
FLandscapeBrushDummy::~FLandscapeBrushDummy()
```

AST · строки 993–995

```
994 Пустое тело функции.
```

<a id="sym-1049295"></a>

## FLandscapeBrushDummy::GetBrushType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 997 · function

```
ELandscapeBrushType FLandscapeBrushDummy::GetBrushType()
```

AST · строки 997–997

```
997 Возвращает ELandscapeBrushType::Normal
```

<a id="sym-1049296"></a>

## FLandscapeBrushDummy::MouseMove

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 999 · function

```
void FLandscapeBrushDummy::MouseMove(float LandscapeX,float LandscapeY)
```

AST · строки 999–1001

```
1000 Пустое тело функции.
```

<a id="sym-1049297"></a>

## FLandscapeBrushDummy::ApplyBrush

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1003 · function

```
FLandscapeBrushData FLandscapeBrushDummy::ApplyBrush(const TArray<FLandscapeToolInteractorPosition> & InteractorPositions)
```

Возвращает результат FLandscapeBrushData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1003–1006

```
1005 Возвращает FLandscapeBrushData()
```

<a id="sym-1049298"></a>

## FLandscapeBrushCircle_Linear::FLandscapeBrushCircle_Linear

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1015 · function

```
FLandscapeBrushCircle_Linear::FLandscapeBrushCircle_Linear(FEdModeLandscape * InEdMode,UMaterialInterface * InBrushMaterial)
```

AST · строки 1015–1018

```
1016 Инициализирует — : FLandscapeBrushCircle(InEdMode, InBrushMaterial)
1017 Пустое тело функции.
```

<a id="sym-1049299"></a>

## FLandscapeBrushCircle_Linear::CalculateFalloff

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1020 · function

```
float FLandscapeBrushCircle_Linear::CalculateFalloff(float Distance,float Radius,float Falloff)
```

AST · строки 1020–1025

```
1022 Возвращает Distance < Radius ? 1.0f : Falloff > 0.0f ? FMath::Max<float>(0.0f, 1.0f - (Distance - Radius) / Falloff) : 0.0f
```

<a id="sym-1049300"></a>

## FLandscapeBrushCircle_Linear::Create

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1028 · function

```
FLandscapeBrushCircle_Linear * FLandscapeBrushCircle_Linear::Create(FEdModeLandscape * InEdMode)
```

AST · строки 1028–1032

```
1030 Объявляет — UMaterialInstanceConstant* CircleBrushMaterial_Linear = LoadObject<UMaterialInstanceConstant>(nullptr, TEXT("/Engine/EditorLandscapeResources/CircleBrushMaterial_Linear.CircleBrushMaterial_Linear"), nullptr, LOAD_None, nullptr);
1031 Возвращает new FLandscapeBrushCircle_Linear(InEdMode, CircleBrushMaterial_Linear)
```

<a id="sym-1049301"></a>

## FLandscapeBrushCircle_Linear::GetBrushName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1033 · function

```
const TCHAR * FLandscapeBrushCircle_Linear::GetBrushName()
```

Возвращает результат TEXT с аргументами "Circle_Linear". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1033–1033

```
1033 Возвращает TEXT("Circle_Linear")
```

<a id="sym-1049302"></a>

## FLandscapeBrushCircle_Linear::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1034 · function

```
FText FLandscapeBrushCircle_Linear::GetDisplayName()
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Brush_Falloff_Linear", "Linear falloff". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1034–1034

```
1034 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Brush_Falloff_Linear", "Linear falloff")
```

<a id="sym-1049303"></a>

## FLandscapeBrushCircle_Smooth::FLandscapeBrushCircle_Smooth

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1043 · function

```
FLandscapeBrushCircle_Smooth::FLandscapeBrushCircle_Smooth(FEdModeLandscape * InEdMode,UMaterialInterface * InBrushMaterial)
```

AST · строки 1043–1046

```
1044 Инициализирует — : FLandscapeBrushCircle_Linear(InEdMode, InBrushMaterial)
1045 Пустое тело функции.
```

<a id="sym-1049304"></a>

## FLandscapeBrushCircle_Smooth::CalculateFalloff

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1048 · function

```
float FLandscapeBrushCircle_Smooth::CalculateFalloff(float Distance,float Radius,float Falloff)
```

AST · строки 1048–1053

```
1050 Объявляет — float Y = Super::CalculateFalloff(Distance, Radius, Falloff);
1052 Возвращает Y * Y * (3 - 2 * Y)
```

<a id="sym-1049305"></a>

## FLandscapeBrushCircle_Smooth::Create

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1056 · function

```
FLandscapeBrushCircle_Smooth * FLandscapeBrushCircle_Smooth::Create(FEdModeLandscape * InEdMode)
```

AST · строки 1056–1060

```
1058 Объявляет — UMaterialInstanceConstant* CircleBrushMaterial_Smooth = LoadObject<UMaterialInstanceConstant>(nullptr, TEXT("/Engine/EditorLandscapeResources/CircleBrushMaterial_Smooth.CircleBrushMaterial_Smooth"), nullptr, LOAD_None, nullptr);
1059 Возвращает new FLandscapeBrushCircle_Smooth(InEdMode, CircleBrushMaterial_Smooth)
```

<a id="sym-1049306"></a>

## FLandscapeBrushCircle_Smooth::GetBrushName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1061 · function

```
const TCHAR * FLandscapeBrushCircle_Smooth::GetBrushName()
```

Возвращает результат TEXT с аргументами "Circle_Smooth". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1061–1061

```
1061 Возвращает TEXT("Circle_Smooth")
```

<a id="sym-1049307"></a>

## FLandscapeBrushCircle_Smooth::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1062 · function

```
FText FLandscapeBrushCircle_Smooth::GetDisplayName()
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Brush_Falloff_Smooth", "Smooth falloff". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1062–1062

```
1062 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Brush_Falloff_Smooth", "Smooth falloff")
```

<a id="sym-1049308"></a>

## FLandscapeBrushCircle_Spherical::FLandscapeBrushCircle_Spherical

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1071 · function

```
FLandscapeBrushCircle_Spherical::FLandscapeBrushCircle_Spherical(FEdModeLandscape * InEdMode,UMaterialInterface * InBrushMaterial)
```

AST · строки 1071–1074

```
1072 Инициализирует — : FLandscapeBrushCircle(InEdMode, InBrushMaterial)
1073 Пустое тело функции.
```

<a id="sym-1049309"></a>

## FLandscapeBrushCircle_Spherical::CalculateFalloff

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1076 · function

```
float FLandscapeBrushCircle_Spherical::CalculateFalloff(float Distance,float Radius,float Falloff)
```

AST · строки 1076–1090

```
1078 Если (Distance <= Radius)
1080   Возвращает 1.0f
1083 Если (Distance > Radius + Falloff)
1085   Возвращает 0.0f
1089 Возвращает FMath::Sqrt(1.0f - FMath::Square((Distance - Radius) / Falloff))
```

<a id="sym-1049310"></a>

## FLandscapeBrushCircle_Spherical::Create

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1093 · function

```
FLandscapeBrushCircle_Spherical * FLandscapeBrushCircle_Spherical::Create(FEdModeLandscape * InEdMode)
```

AST · строки 1093–1097

```
1095 Объявляет — UMaterialInstanceConstant* CircleBrushMaterial_Spherical = LoadObject<UMaterialInstanceConstant>(nullptr, TEXT("/Engine/EditorLandscapeResources/CircleBrushMaterial_Spherical.CircleBrushMaterial_Spherical"), nullptr, LOAD_None, nullptr);
1096 Возвращает new FLandscapeBrushCircle_Spherical(InEdMode, CircleBrushMaterial_Spherical)
```

<a id="sym-1049311"></a>

## FLandscapeBrushCircle_Spherical::GetBrushName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1098 · function

```
const TCHAR * FLandscapeBrushCircle_Spherical::GetBrushName()
```

Возвращает результат TEXT с аргументами "Circle_Spherical". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1098–1098

```
1098 Возвращает TEXT("Circle_Spherical")
```

<a id="sym-1049312"></a>

## FLandscapeBrushCircle_Spherical::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1099 · function

```
FText FLandscapeBrushCircle_Spherical::GetDisplayName()
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Brush_Falloff_Spherical", "Spherical falloff". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1099–1099

```
1099 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Brush_Falloff_Spherical", "Spherical falloff")
```

<a id="sym-1049313"></a>

## FLandscapeBrushCircle_Tip::FLandscapeBrushCircle_Tip

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1107 · function

```
FLandscapeBrushCircle_Tip::FLandscapeBrushCircle_Tip(FEdModeLandscape * InEdMode,UMaterialInterface * InBrushMaterial)
```

AST · строки 1107–1110

```
1108 Инициализирует — : FLandscapeBrushCircle(InEdMode, InBrushMaterial)
1109 Пустое тело функции.
```

<a id="sym-1049314"></a>

## FLandscapeBrushCircle_Tip::CalculateFalloff

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1112 · function

```
float FLandscapeBrushCircle_Tip::CalculateFalloff(float Distance,float Radius,float Falloff)
```

AST · строки 1112–1126

```
1114 Если (Distance <= Radius)
1116   Возвращает 1.0f
1119 Если (Distance > Radius + Falloff)
1121   Возвращает 0.0f
1125 Возвращает 1.0f - FMath::Sqrt(1.0f - FMath::Square((Falloff + Radius - Distance) / Falloff))
```

<a id="sym-1049315"></a>

## FLandscapeBrushCircle_Tip::Create

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1129 · function

```
FLandscapeBrushCircle_Tip * FLandscapeBrushCircle_Tip::Create(FEdModeLandscape * InEdMode)
```

AST · строки 1129–1133

```
1131 Объявляет — UMaterialInstanceConstant* CircleBrushMaterial_Tip = LoadObject<UMaterialInstanceConstant>(nullptr, TEXT("/Engine/EditorLandscapeResources/CircleBrushMaterial_Tip.CircleBrushMaterial_Tip"), nullptr, LOAD_None, nullptr);
1132 Возвращает new FLandscapeBrushCircle_Tip(InEdMode, CircleBrushMaterial_Tip)
```

<a id="sym-1049316"></a>

## FLandscapeBrushCircle_Tip::GetBrushName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1134 · function

```
const TCHAR * FLandscapeBrushCircle_Tip::GetBrushName()
```

Возвращает результат TEXT с аргументами "Circle_Tip". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1134–1134

```
1134 Возвращает TEXT("Circle_Tip")
```

<a id="sym-1049317"></a>

## FLandscapeBrushCircle_Tip::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1135 · function

```
FText FLandscapeBrushCircle_Tip::GetDisplayName()
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Brush_Falloff_Tip", "Tip falloff". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1135–1135

```
1135 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Brush_Falloff_Tip", "Tip falloff")
```

<a id="sym-1049318"></a>

## FLandscapeBrushAlphaBase::FLandscapeBrushAlphaBase

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1145 · function

```
FLandscapeBrushAlphaBase::FLandscapeBrushAlphaBase(FEdModeLandscape * InEdMode,UMaterialInterface * InBrushMaterial)
```

AST · строки 1145–1148

```
1146 Инициализирует — : FLandscapeBrushCircle_Smooth(InEdMode, InBrushMaterial)
1147 Пустое тело функции.
```

<a id="sym-1049319"></a>

## FLandscapeBrushAlphaBase::GetAlphaSample

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1150 · function

```
float FLandscapeBrushAlphaBase::GetAlphaSample(float SampleX,float SampleY)
```

AST · строки 1150–1180

```
1152 Если (!EdMode->UISettings->HasValidAlphaTextureData())
1154   Возвращает 1.0f
1157 Объявляет — int32 SizeX = EdMode->UISettings->AlphaTextureSizeX;
1158 Объявляет — int32 SizeY = EdMode->UISettings->AlphaTextureSizeY;
1159 Вызывает check((SizeX > 0) && (SizeY > 0))
1162 Объявляет — int32 SampleX0 = FMath::FloorToInt(SampleX);
1163 Объявляет — int32 SampleX1 = (SampleX0 + 1) % SizeX;
1164 Объявляет — int32 SampleY0 = FMath::FloorToInt(SampleY);
1165 Объявляет — int32 SampleY1 = (SampleY0 + 1) % SizeY;
1167 Вызывает check(!EdMode->UISettings->AlphaTextureData.IsEmpty())
1168 Объявляет — const uint8* AlphaData = EdMode->UISettings->AlphaTextureData.GetData();
1170 Объявляет — float Alpha00 = (float)AlphaData[SampleX0 + SampleY0 * SizeX] / 255.0f;
1171 Объявляет — float Alpha01 = (float)AlphaData[SampleX0 + SampleY1 * SizeX] / 255.0f;
1172 Объявляет — float Alpha10 = (float)AlphaData[SampleX1 + SampleY0 * SizeX] / 255.0f;
1173 Объявляет — float Alpha11 = (float)AlphaData[SampleX1 + SampleY1 * SizeX] / 255.0f;
1175 Возвращает FMath::Lerp( FMath::Lerp(Alpha00, Alpha01, FMath::Fractional(SampleX)), FMath::Lerp(Alpha10, Alpha11, FMath::Fractional(SampleX)), FMath::Fractional(SampleY) )
```

<a id="sym-1049320"></a>

## FLandscapeBrushAlphaPattern::FLandscapeBrushAlphaPattern

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1192 · function

```
FLandscapeBrushAlphaPattern::FLandscapeBrushAlphaPattern(FEdModeLandscape * InEdMode,UMaterialInterface * InBrushMaterial)
```

AST · строки 1192–1195

```
1193 Инициализирует — : FLandscapeBrushAlphaBase(InEdMode, InBrushMaterial)
1194 Пустое тело функции.
```

<a id="sym-1049321"></a>

## FLandscapeBrushAlphaPattern::Create

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1198 · function

```
FLandscapeBrushAlphaPattern * FLandscapeBrushAlphaPattern::Create(FEdModeLandscape * InEdMode)
```

AST · строки 1198–1202

```
1200 Объявляет — UMaterialInstanceConstant* PatternBrushMaterial = LoadObject<UMaterialInstanceConstant>(nullptr, TEXT("/Engine/EditorLandscapeResources/PatternBrushMaterial_Smooth.PatternBrushMaterial_Smooth"), nullptr, LOAD_None, nullptr);
1201 Возвращает new FLandscapeBrushAlphaPattern(InEdMode, PatternBrushMaterial)
```

<a id="sym-1049322"></a>

## FLandscapeBrushAlphaPattern::GetBrushType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1204 · function

```
ELandscapeBrushType FLandscapeBrushAlphaPattern::GetBrushType()
```

AST · строки 1204–1204

```
1204 Возвращает ELandscapeBrushType::Alpha
```

<a id="sym-1049323"></a>

## FLandscapeBrushAlphaPattern::CanPaint

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1206 · function

```
bool FLandscapeBrushAlphaPattern::CanPaint(const TSet<ULandscapeComponent * > & InAffectedComponents,bool bInHasUnloadedComponents) const
```

AST · строки 1206–1214

```
1208 Если (!Super::CanPaint(InAffectedComponents, bInHasUnloadedComponents))
1210   Возвращает false
1213 Возвращает EdMode->UISettings->HasValidAlphaTextureData()
```

<a id="sym-1049324"></a>

## FLandscapeBrushAlphaPattern::ApplyBrush

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1216 · function

```
FLandscapeBrushData FLandscapeBrushAlphaPattern::ApplyBrush(const TArray<FLandscapeToolInteractorPosition> & InteractorPositions)
```

AST · строки 1216–1331

```
1218 Если (!bCanPaint)
1220   Возвращает FLandscapeBrushData()
1223 Объявляет — ULandscapeInfo* LandscapeInfo = EdMode->CurrentToolTarget.LandscapeInfo.Get();
1224 Объявляет — const float ScaleXY = static_cast<float>(FMath::Abs(LandscapeInfo->DrawScale.X));
1225 Объявляет — const float TotalRadius = EdMode->UISettings->GetCurrentToolBrushRadius() / ScaleXY;
1226 Объявляет — const float Radius = (1.0f - EdMode->UISettings->GetCurrentToolBrushFalloff()) * TotalRadius;
1227 Объявляет — const float Falloff = EdMode->UISettings->GetCurrentToolBrushFalloff() * TotalRadius;
1229 Объявляет — int32 SizeX = EdMode->UISettings->AlphaTextureSizeX;
1230 Объявляет — int32 SizeY = EdMode->UISettings->AlphaTextureSizeY;
1231 Вызывает check(EdMode->UISettings->HasValidAlphaTextureData() && (SizeX > 0) && (SizeY > 0))
1233 Объявляет — FIntRect ExclusiveBounds;
1234 Записывает в ExclusiveBounds.Min.X значение FMath::FloorToInt(LastMousePosition.X - TotalRadius)
1235 Записывает в ExclusiveBounds.Min.Y значение FMath::FloorToInt(LastMousePosition.Y - TotalRadius)
1236 Записывает в ExclusiveBounds.Max.X значение FMath::CeilToInt(LastMousePosition.X + TotalRadius) + 1
1237 Записывает в ExclusiveBounds.Max.Y значение FMath::CeilToInt(LastMousePosition.Y + TotalRadius) + 1
1240 Объявляет — int32 MinX, MaxX, MinY, MaxY;
1241 Если (!ensure(LandscapeInfo->GetLandscapeExtent(MinX, MinY, MaxX, MaxY)))
1244   Возвращает FLandscapeBrushData()
1247 Вызывает ExclusiveBounds.Clip(FIntRect(MinX, MinY, MaxX + 1, MaxY + 1))
1248 Если (ExclusiveBounds.Area() <= 0)
1251   Возвращает FLandscapeBrushData()
1254 Объявляет — FLandscapeBrushData BrushData(ExclusiveBounds);
1256 Цикл — for (int32 Y = ExclusiveBounds.Min.Y; Y < ExclusiveBounds.Max.Y; Y++)
1258   Объявляет — float* Scanline = BrushData.GetDataPtr(FIntPoint(0, Y));
1260   Цикл — for (int32 X = ExclusiveBounds.Min.X; X < ExclusiveBounds.Max.X; X++)
1262     Объявляет — float Angle;
1263     Объявляет — FVector2D Scale;
1264     Объявляет — FVector2D Bias;
1265     Если (EdMode->UISettings->bUseWorldSpacePatternBrush)
1267       Объявляет — FVector2D LocalOrigin = -FVector2D(LandscapeInfo->GetLandscapeProxy()->LandscapeActorToWorld().InverseTransformPosition(FVector(EdMode->UISettings->WorldSpacePatternBrushSettings.Origin, 0.0f)));
1268       Объявляет — const FVector2D LocalScale = FVector2D( ScaleXY / (EdMode->UISettings->WorldSpacePatternBrushSettings.RepeatSize * ((float)SizeX / SizeY)), ScaleXY / (EdMode->UISettings->WorldSpacePatternBrushSettings.RepeatSize));
1271       Обновляет LocalOrigin операцией *= с LocalScale
1272       Записывает в Angle значение -EdMode->UISettings->WorldSpacePatternBrushSettings.Rotation
1273       Если (EdMode->UISettings->WorldSpacePatternBrushSettings.bCenterTextureOnOrigin)
1275         Обновляет LocalOrigin операцией += с FVector2D(0.5f, 0.5f).GetRotated(-Angle)
1277       Записывает в Scale значение FVector2D(SizeX, SizeY) * LocalScale
1278       Записывает в Bias значение FVector2D(SizeX, SizeY) * LocalOrigin
1280     Иначе
1282       Записывает в Scale.X значение 1.0f / EdMode->UISettings->AlphaBrushScale
1283       Записывает в Scale.Y значение 1.0f / EdMode->UISettings->AlphaBrushScale
1284       Записывает в Bias.X значение SizeX * EdMode->UISettings->AlphaBrushPanU
1285       Записывает в Bias.Y значение SizeY * EdMode->UISettings->AlphaBrushPanV
1286       Записывает в Angle значение EdMode->UISettings->AlphaBrushRotation
1290     Объявляет — FVector2D SamplePos = FVector2D(X, Y) * Scale + Bias;
1291     Записывает в SamplePos значение SamplePos.GetRotated(Angle)
1293     Объявляет — float ModSampleX = FMath::Fmod(static_cast<float>(SamplePos.X), static_cast<float>(SizeX));
1294     Объявляет — float ModSampleY = FMath::Fmod(static_cast<float>(SamplePos.Y), static_cast<float>(SizeY));
1296     Если (ModSampleX < 0.0f)
1298       Обновляет ModSampleX операцией += с (float)SizeX
1300     Если (ModSampleY < 0.0f)
1302       Обновляет ModSampleY операцией += с (float)SizeY
1306     Объявляет — float Alpha = GetAlphaSample(ModSampleX, ModSampleY);
1309     Объявляет — float MouseDist = FMath::Sqrt(FMath::Square(LastMousePosition.X - (float)X) + FMath::Square(LastMousePosition.Y - (float)Y));
1311     Объявляет — float PaintAmount = CalculateFalloff(MouseDist, Radius, Falloff) * Alpha;
1313     Если (PaintAmount > 0.0f)
1315       Если (EdMode->CurrentTool && EdMode->CurrentTool->GetToolType() != ELandscapeToolType::Mask && EdMode->UISettings->bUseSelectedRegion && LandscapeInfo->SelectedRegion.Num() > 0)
1318         Объявляет — float MaskValue = LandscapeInfo->SelectedRegion.FindRef(FIntPoint(X, Y));
1319         Если (EdMode->UISettings->bUseNegativeMask)
1321           Записывает в MaskValue значение 1.0f - MaskValue
1323         Обновляет PaintAmount операцией *= с MaskValue
1326       Записывает в Scanline[X] значение PaintAmount
1330 Возвращает BrushData
```

<a id="sym-1049325"></a>

## FLandscapeBrushAlphaPattern::Tick

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1333 · function

```
void FLandscapeBrushAlphaPattern::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 1333–1405

```
1335 Вызывает Super::Tick(ViewportClient, DeltaTime)
1337 Если (const ALandscapeProxy* Proxy = EdMode->CurrentToolTarget.LandscapeInfo.IsValid() ? EdMode->CurrentToolTarget.LandscapeInfo->GetLandscapeProxy() : nullptr)
1339   Объявляет — const float ScaleXY = static_cast<float>(FMath::Abs(EdMode->CurrentToolTarget.LandscapeInfo->DrawScale.X));
1341   Объявляет — const bool bHasValidAlphaTextureData = EdMode->UISettings->HasValidAlphaTextureData();
1342   Объявляет — int32 SizeX = EdMode->UISettings->AlphaTextureSizeX;
1343   Объявляет — int32 SizeY = EdMode->UISettings->AlphaTextureSizeY;
1344   Вызывает check(!bHasValidAlphaTextureData || ((SizeX > 0) && (SizeY > 0)))
1346   Объявляет — FLinearColor AlphaScaleBias(ForceInitToZero);
1347   Объявляет — float Angle;
1348   Если (EdMode->UISettings->bUseWorldSpacePatternBrush)
1350     Объявляет — FVector2D LocalOrigin = -FVector2D(Proxy->LandscapeActorToWorld().InverseTransformPosition(FVector(EdMode->UISettings->WorldSpacePatternBrushSettings.Origin, 0.0f)));
1351     Объявляет — FVector2D Scale(ForceInitToZero);
1352     Если (bHasValidAlphaTextureData)
1354       Записывает в Scale значение FVector2D( ScaleXY / (EdMode->UISettings->WorldSpacePatternBrushSettings.RepeatSize * ((float)SizeX / SizeY)), ScaleXY / (EdMode->UISettings->WorldSpacePatternBrushSettings.RepeatSize))
1358     Обновляет LocalOrigin операцией *= с Scale
1359     Записывает в Angle значение -EdMode->UISettings->WorldSpacePatternBrushSettings.Rotation
1360     Если (EdMode->UISettings->WorldSpacePatternBrushSettings.bCenterTextureOnOrigin)
1362       Обновляет LocalOrigin операцией += с FVector2D(0.5f, 0.5f).GetRotated(-Angle)
1364     Записывает в AlphaScaleBias значение FLinearColor( static_cast<float>(Scale.X), static_cast<float>(Scale.Y), static_cast<float>(LocalOrigin.X), static_cast<float>(LocalOrigin.Y))
1370   Иначе
1372     Объявляет — const FVector2D Scale(EdMode->UISettings->AlphaBrushScale * SizeX, EdMode->UISettings->AlphaBrushScale * SizeY);
1373     Записывает в AlphaScaleBias значение FLinearColor( static_cast<float>(FMath::IsNearlyZero(Scale.X) ? 1.0 : 1.0 / (Scale.X)), static_cast<float>(FMath::IsNearlyZero(Scale.Y) ? 1.0 : 1.0 / (Scale.Y)), EdMode->UISettings->AlphaBrushPanU, EdMode->UISettings->AlphaBrushPanV)
1378     Записывает в Angle значение EdMode->UISettings->AlphaBrushRotation
1380   Записывает в Angle значение FMath::DegreesToRadians(Angle)
1382   Объявляет — FVector LandscapeLocation = Proxy->LandscapeActorToWorld().GetTranslation();
1383   Объявляет — FVector4 LandscapeLocationParam(LandscapeLocation.X, LandscapeLocation.Y, LandscapeLocation.Z, Angle);
1385   Объявляет — FLinearColor AlphaTextureMask( EdMode->UISettings->AlphaTextureChannel == ELandscapeTextureColorChannel::Red ? 1.0f : 0.0f, EdMode->UISettings->AlphaTextureChannel == ELandscapeTextureColorChannel::Green ? 1.0f : 0.0f, EdMode->UISettings->AlphaTextureChannel == ELandscapeTextureColorChannel::Blue ? 1.0f : 0.0f, EdMode->UISettings->AlphaTextureChannel == ELandscapeTextureColorChannel::Alpha ? 1.0f : 0.0f);
1391   Перебор — for (const auto& BrushMaterialInstancePair : BrushMaterialInstanceMap)
1393     Объявляет — UMaterialInstanceDynamic* const MaterialInstance = BrushMaterialInstancePair.Value.Get();
1394     Если (!MaterialInstance)
1396       Переходит к следующей итерации — continue;
1399     Вызывает MaterialInstance->SetVectorParameterValue(FName(TEXT("AlphaScaleBias")), AlphaScaleBias)
1400     Вызывает MaterialInstance->SetDoubleVectorParameterValue(FName(TEXT("LandscapeLocation")), LandscapeLocationParam)
1401     Вызывает MaterialInstance->SetVectorParameterValue(FName(TEXT("AlphaTextureMask")), AlphaTextureMask)
1402     Вызывает MaterialInstance->SetTextureParameterValue(FName(TEXT("AlphaTexture")), EdMode->UISettings->AlphaTexture)
```

<a id="sym-1049326"></a>

## FLandscapeBrushAlphaPattern::GetBrushName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1407 · function

```
const TCHAR * FLandscapeBrushAlphaPattern::GetBrushName()
```

Возвращает результат TEXT с аргументами "Pattern". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1407–1407

```
1407 Возвращает TEXT("Pattern")
```

<a id="sym-1049327"></a>

## FLandscapeBrushAlphaPattern::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1408 · function

```
FText FLandscapeBrushAlphaPattern::GetDisplayName()
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Brush_PatternAlpha", "Pattern Alpha". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1408–1408

```
1408 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Brush_PatternAlpha", "Pattern Alpha")
```

<a id="sym-1049328"></a>

## FLandscapeBrushAlpha::FLandscapeBrushAlpha

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1424 · function

```
FLandscapeBrushAlpha::FLandscapeBrushAlpha(FEdModeLandscape * InEdMode,UMaterialInterface * InBrushMaterial)
```

AST · строки 1424–1430

```
1425 Инициализирует — : FLandscapeBrushAlphaBase(InEdMode, InBrushMaterial) , LastMouseAngle(0.0f) , OldMousePosition(0.0f, 0.0f) , LastMouseSampleTime(FPlatformTime::Seconds())
1429 Пустое тело функции.
```

<a id="sym-1049329"></a>

## FLandscapeBrushAlpha::Create

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1433 · function

```
FLandscapeBrushAlpha * FLandscapeBrushAlpha::Create(FEdModeLandscape * InEdMode)
```

AST · строки 1433–1437

```
1435 Объявляет — UMaterialInstanceConstant* AlphaBrushMaterial = LoadObject<UMaterialInstanceConstant>(nullptr, TEXT("/Engine/EditorLandscapeResources/AlphaBrushMaterial_Smooth.AlphaBrushMaterial_Smooth"), nullptr, LOAD_None, nullptr);
1436 Возвращает new FLandscapeBrushAlpha(InEdMode, AlphaBrushMaterial)
```

<a id="sym-1049330"></a>

## FLandscapeBrushAlpha::ComputeAlphaBrushScaleAndRadius

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1439 · function

```
bool FLandscapeBrushAlpha::ComputeAlphaBrushScaleAndRadius(float & OutAlphaBrushScale,float & OutRadius,int32 & OutSizeX,int32 & OutSizeY) const
```

AST · строки 1439–1464

```
1441 Объявляет — ULandscapeInfo* LandscapeInfo = EdMode->CurrentToolTarget.LandscapeInfo.Get();
1443 Объявляет — int32 SizeX = EdMode->UISettings->AlphaTextureSizeX;
1444 Объявляет — int32 SizeY = EdMode->UISettings->AlphaTextureSizeY;
1445 Объявляет — bool bIsValidTextureSize = (SizeX > 0) && (SizeY > 0);
1447 Объявляет — float ScaleXY = static_cast<float>(FMath::Abs(LandscapeInfo->DrawScale.X));
1448 Объявляет — float Radius = FMath::IsNearlyZero(ScaleXY) ? 0.0f : EdMode->UISettings->GetCurrentToolBrushRadius() / ScaleXY;
1450 Объявляет — float MaxSize = 2.0f * FMath::Sqrt(FMath::Square(Radius) / 2.0f);
1451 Объявляет — float FinalScale = bIsValidTextureSize ? MaxSize / (float)FMath::Max<int32>(SizeX, SizeY) : 0.0f;
1453 Если (FMath::IsNearlyZero(FinalScale))
1455   Возвращает false
1458 Вызывает check(bIsValidTextureSize)
1459 Записывает в OutAlphaBrushScale значение FinalScale
1460 Записывает в OutRadius значение Radius
1461 Записывает в OutSizeX значение SizeX
1462 Записывает в OutSizeY значение SizeY
1463 Возвращает true
```

<a id="sym-1049331"></a>

## FLandscapeBrushAlpha::CanPaint

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1466 · function

```
bool FLandscapeBrushAlpha::CanPaint(const TSet<ULandscapeComponent * > & InAffectedComponents,bool bInHasUnloadedComponents) const
```

AST · строки 1466–1488

```
1468 Если (!Super::CanPaint(InAffectedComponents, bInHasUnloadedComponents))
1470   Возвращает false
1473 Если (!EdMode->UISettings->HasValidAlphaTextureData())
1475   Возвращает false
1478 Объявляет — float AlphaBrushScale;
1479 Объявляет — float Radius;
1480 Объявляет — int32 SizeX;
1481 Объявляет — int32 SizeY;
1482 Если (!ComputeAlphaBrushScaleAndRadius(AlphaBrushScale, Radius, SizeX, SizeY))
1484   Возвращает false
1487 Возвращает true
```

<a id="sym-1049332"></a>

## FLandscapeBrushAlpha::ApplyBrush

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1490 · function

```
FLandscapeBrushData FLandscapeBrushAlpha::ApplyBrush(const TArray<FLandscapeToolInteractorPosition> & InteractorPositions)
```

AST · строки 1490–1585

```
1492 Если (!bCanPaint)
1494   Возвращает FLandscapeBrushData()
1497 Объявляет — ULandscapeInfo* LandscapeInfo = EdMode->CurrentToolTarget.LandscapeInfo.Get();
1498 Если (EdMode->UISettings->bAlphaBrushAutoRotate && OldMousePosition.IsZero())
1500   Записывает в OldMousePosition значение LastMousePosition
1501   Записывает в LastMouseAngle значение 0.0f
1502   Записывает в LastMouseSampleTime значение FPlatformTime::Seconds()
1503   Возвращает FLandscapeBrushData()
1505 Иначе
1507   Объявляет — float AlphaBrushScale;
1508   Объявляет — float Radius;
1509   Объявляет — int32 SizeX;
1510   Объявляет — int32 SizeY;
1511   Объявляет — bool bIsValid = ComputeAlphaBrushScaleAndRadius(AlphaBrushScale, Radius, SizeX, SizeY);
1512   Вызывает check(bIsValid && !FMath::IsNearlyZero(AlphaBrushScale) && !FMath::IsNearlyZero(Radius) && (SizeX > 0) && (SizeY > 0))
1514   Объявляет — const float BrushAngle = EdMode->UISettings->bAlphaBrushAutoRotate ? LastMouseAngle : FMath::DegreesToRadians(EdMode->UISettings->AlphaBrushRotation);
1515   Объявляет — FIntRect ExclusiveBounds;
1516   Записывает в ExclusiveBounds.Min.X значение FMath::FloorToInt(LastMousePosition.X - Radius)
1517   Записывает в ExclusiveBounds.Min.Y значение FMath::FloorToInt(LastMousePosition.Y - Radius)
1518   Записывает в ExclusiveBounds.Max.X значение FMath::CeilToInt(LastMousePosition.X + Radius) + 1
1519   Записывает в ExclusiveBounds.Max.Y значение FMath::CeilToInt(LastMousePosition.Y + Radius) + 1
1522   Объявляет — int32 MinX, MaxX, MinY, MaxY;
1523   Если (!ensure(LandscapeInfo->GetLandscapeExtent(MinX, MinY, MaxX, MaxY)))
1526     Возвращает FLandscapeBrushData()
1529   Вызывает ExclusiveBounds.Clip(FIntRect(MinX, MinY, MaxX + 1, MaxY + 1))
1530   Если (ExclusiveBounds.Area() <= 0)
1533     Возвращает FLandscapeBrushData()
1536   Объявляет — FLandscapeBrushData BrushData(FIntRect(ExclusiveBounds.Min, ExclusiveBounds.Max));
1538   Цикл — for (int32 Y = ExclusiveBounds.Min.Y; Y < ExclusiveBounds.Max.Y; Y++)
1540     Объявляет — float* Scanline = BrushData.GetDataPtr(FIntPoint(0, Y));
1542     Цикл — for (int32 X = ExclusiveBounds.Min.X; X < ExclusiveBounds.Max.X; X++)
1545       Объявляет — float ScaleSampleX = ((float)X - LastMousePosition.X) / AlphaBrushScale;
1546       Объявляет — float ScaleSampleY = ((float)Y - LastMousePosition.Y) / AlphaBrushScale;
1549       Объявляет — float SampleX = ScaleSampleX * FMath::Cos(BrushAngle) - ScaleSampleY * FMath::Sin(BrushAngle);
1550       Объявляет — float SampleY = ScaleSampleY * FMath::Cos(BrushAngle) + ScaleSampleX * FMath::Sin(BrushAngle);
1552       Обновляет SampleX операцией += с (float)SizeX * 0.5f
1553       Обновляет SampleY операцией += с (float)SizeY * 0.5f
1555       Если (SampleX >= 0 && SampleX <= (SizeX - 1) && SampleY >= 0 && SampleY <= (SizeY - 1))
1559         Объявляет — float Alpha = GetAlphaSample(SampleX, SampleY);
1561         Если (Alpha > 0.0f)
1564           Объявляет — FIntPoint VertexKey = FIntPoint(X, Y);
1566           Если (EdMode->CurrentTool && EdMode->CurrentTool->GetToolType() != ELandscapeToolType::Mask && EdMode->UISettings->bUseSelectedRegion && LandscapeInfo->SelectedRegion.Num() > 0)
1569             Объявляет — float MaskValue = LandscapeInfo->SelectedRegion.FindRef(VertexKey);
1570             Если (EdMode->UISettings->bUseNegativeMask)
1572               Записывает в MaskValue значение 1.0f - MaskValue
1574             Обновляет Alpha операцией *= с MaskValue
1577           Записывает в Scanline[X] значение Alpha
1583   Возвращает BrushData
```

<a id="sym-1049333"></a>

## FLandscapeBrushAlpha::MouseMove

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1587 · function

```
void FLandscapeBrushAlpha::MouseMove(float LandscapeX,float LandscapeY)
```

AST · строки 1587–1607

```
1589 Вызывает Super::MouseMove(LandscapeX, LandscapeY)
1591 Если (EdMode->UISettings->bAlphaBrushAutoRotate)
1594   Объявляет — FVector2f MouseDelta = LastMousePosition - OldMousePosition;
1595   Если (MouseDelta.SizeSquared() >= FMath::Square(0.5f))
1597     Объявляет — double SampleTime = FPlatformTime::Seconds();
1598     Объявляет — float DeltaTime = (float)(SampleTime - LastMouseSampleTime);
1599     Объявляет — FVector2f MouseDirection = MouseDelta.GetSafeNormal();
1600     Объявляет — float MouseAngle = FMath::Lerp(LastMouseAngle, FMath::Atan2(-MouseDirection.Y, MouseDirection.X), FMath::Min<float>(10.0f * DeltaTime, 1.0f));
1601     Записывает в LastMouseAngle значение MouseAngle
1602     Записывает в LastMouseSampleTime значение SampleTime
1603     Записывает в OldMousePosition значение LastMousePosition
```

<a id="sym-1049334"></a>

## FLandscapeBrushAlpha::Tick

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1609 · function

```
void FLandscapeBrushAlpha::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 1609–1655

```
1611 Вызывает Super::Tick(ViewportClient, DeltaTime)
1613 Объявляет — ULandscapeInfo* LandscapeInfo = EdMode->CurrentToolTarget.LandscapeInfo.Get();
1614 Если (LandscapeInfo)
1616   Объявляет — FVector2f Scale(1.0f, 1.0f);
1617   Объявляет — float AlphaBrushScale;
1618   Объявляет — float Radius;
1619   Объявляет — int32 SizeX;
1620   Объявляет — int32 SizeY;
1621   Объявляет — bool bIsValid = ComputeAlphaBrushScaleAndRadius(AlphaBrushScale, Radius, SizeX, SizeY);
1622   Если (bIsValid)
1624     Вызывает check(!FMath::IsNearlyZero(AlphaBrushScale) && !FMath::IsNearlyZero(Radius) && (SizeX > 0) && (SizeY > 0))
1625     Записывает в Scale значение FVector2f(1.0f / (AlphaBrushScale * SizeX), 1.0f / (AlphaBrushScale * SizeY))
1628   Объявляет — FLinearColor BrushScaleRot( Scale.X, Scale.Y, 0.0f, EdMode->UISettings->bAlphaBrushAutoRotate ? LastMouseAngle : FMath::DegreesToRadians(EdMode->UISettings->AlphaBrushRotation) );
1635   Объявляет — FLinearColor AlphaTextureMask(EdMode->UISettings->AlphaTextureChannel == ELandscapeTextureColorChannel::Red ? 1.0f : 0.0f, EdMode->UISettings->AlphaTextureChannel == ELandscapeTextureColorChannel::Green ? 1.0f : 0.0f, EdMode->UISettings->AlphaTextureChannel == ELandscapeTextureColorChannel::Blue ? 1.0f : 0.0f, EdMode->UISettings->AlphaTextureChannel == ELandscapeTextureColorChannel::Alpha ? 1.0f : 0.0f);
1641   Перебор — for (const auto& BrushMaterialInstancePair : BrushMaterialInstanceMap)
1643     Объявляет — UMaterialInstanceDynamic* const MaterialInstance = BrushMaterialInstancePair.Value.Get();
1645     Если (!MaterialInstance)
1647       Переходит к следующей итерации — continue;
1650     Вызывает MaterialInstance->SetVectorParameterValue(FName(TEXT("BrushScaleRot")), BrushScaleRot)
1651     Вызывает MaterialInstance->SetVectorParameterValue(FName(TEXT("AlphaTextureMask")), AlphaTextureMask)
1652     Вызывает MaterialInstance->SetTextureParameterValue(FName(TEXT("AlphaTexture")), EdMode->UISettings->AlphaTexture)
```

<a id="sym-1049335"></a>

## FLandscapeBrushAlpha::GetBrushName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1657 · function

```
const TCHAR * FLandscapeBrushAlpha::GetBrushName()
```

Возвращает результат TEXT с аргументами "Alpha". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1657–1657

```
1657 Возвращает TEXT("Alpha")
```

<a id="sym-1049336"></a>

## FLandscapeBrushAlpha::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1658 · function

```
FText FLandscapeBrushAlpha::GetDisplayName()
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Brush_Alpha", "Alpha". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1658–1658

```
1658 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Brush_Alpha", "Alpha")
```

<a id="sym-1049337"></a>

## FEdModeLandscape::InitializeBrushes

Source/Editor/LandscapeEditor/Private/LandscapeEdModeBrushes.cpp, строка 1663 · function

```
void FEdModeLandscape::InitializeBrushes()
```

AST · строки 1663–1690

```
1665 Объявляет — FLandscapeBrushSet* BrushSet;
1666 Записывает в BrushSet значение new(LandscapeBrushSets)FLandscapeBrushSet(TEXT("BrushSet_Circle"))
1667 Вызывает BrushSet->Brushes.Add(FLandscapeBrushCircle_Smooth::Create(this))
1668 Вызывает BrushSet->Brushes.Add(FLandscapeBrushCircle_Linear::Create(this))
1669 Вызывает BrushSet->Brushes.Add(FLandscapeBrushCircle_Spherical::Create(this))
1670 Вызывает BrushSet->Brushes.Add(FLandscapeBrushCircle_Tip::Create(this))
1672 Записывает в BrushSet значение new(LandscapeBrushSets)FLandscapeBrushSet(TEXT("BrushSet_Alpha"))
1673 Вызывает BrushSet->Brushes.Add(FLandscapeBrushAlpha::Create(this))
1675 Записывает в BrushSet значение new(LandscapeBrushSets)FLandscapeBrushSet(TEXT("BrushSet_Pattern"))
1676 Вызывает BrushSet->Brushes.Add(FLandscapeBrushAlphaPattern::Create(this))
1678 Записывает в BrushSet значение new(LandscapeBrushSets)FLandscapeBrushSet(TEXT("BrushSet_Component"))
1679 Вызывает BrushSet->Brushes.Add(new FLandscapeBrushComponent(this))
1681 Записывает в BrushSet значение new(LandscapeBrushSets)FLandscapeBrushSet(TEXT("BrushSet_Gizmo"))
1682 Записывает в GizmoBrush значение new FLandscapeBrushGizmo(this)
1683 Вызывает BrushSet->Brushes.Add(GizmoBrush)
1685 Записывает в BrushSet значение new(LandscapeBrushSets)FLandscapeBrushSet(TEXT("BrushSet_Splines"))
1686 Вызывает BrushSet->Brushes.Add(new FLandscapeBrushSplines(this))
1688 Записывает в BrushSet значение new(LandscapeBrushSets)FLandscapeBrushSet(TEXT("BrushSet_Dummy"))
1689 Вызывает BrushSet->Brushes.Add(new FLandscapeBrushDummy(this))
```

<a id="sym-1049338"></a>

## FLandscapeToolStrokeSelect::FLandscapeToolStrokeSelect

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 41 · function

```
FLandscapeToolStrokeSelect::FLandscapeToolStrokeSelect(FEdModeLandscape * InEdMode,FEditorViewportClient * InViewportClient,const FLandscapeToolTarget & InTarget)
```

AST · строки 41–46

```
42 Инициализирует — : Super(InEdMode, InViewportClient, InTarget) , bInitializedComponentInvert(false) , bNeedsSelectionUpdate(false)
45 Пустое тело функции.
```

<a id="sym-1049339"></a>

## FLandscapeToolStrokeSelect::~FLandscapeToolStrokeSelect

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 48 · function

```
FLandscapeToolStrokeSelect::~FLandscapeToolStrokeSelect()
```

AST · строки 48–62

```
50 Если (bNeedsSelectionUpdate)
52   Объявляет — TArray<UObject*> Objects;
53   Если (LandscapeInfo)
55     Объявляет — TSet<ULandscapeComponent*> SelectedComponents = LandscapeInfo->GetSelectedComponents();
56     Вызывает Objects.Reset(SelectedComponents.Num())
57     Вызывает Algo::Copy(SelectedComponents, Objects)
59   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
60   Вызывает PropertyModule.UpdatePropertyViews(Objects)
```

<a id="sym-1049340"></a>

## FLandscapeToolStrokeSelect::Apply

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 64 · function

```
void FLandscapeToolStrokeSelect::Apply(FEditorViewportClient * ViewportClient,FLandscapeBrush * Brush,const ULandscapeEditorObject * UISettings,const TArray<FLandscapeToolInteractorPosition> & InteractorPositions)
```

AST · строки 64–123

```
66 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLandscapeToolStrokeSelect_Apply)
68 Если (LandscapeInfo)
70   Вызывает LandscapeInfo->Modify()
73   Объявляет — const FLandscapeBrushData BrushInfo = Brush->ApplyBrush(InteractorPositions);
74   Если (!BrushInfo)
76     Завершает вызов без значения
79   Объявляет — int32 X1, Y1, X2, Y2;
80   Вызывает BrushInfo.GetInclusiveBounds(X1, Y1, X2, Y2)
83   Объявляет — TSet<ULandscapeComponent*> NewComponents;
84   Вызывает LandscapeInfo->GetComponentsInRegion(X1 + 1, Y1 + 1, X2 - 1, Y2 - 1, NewComponents)
86   Если (!bInitializedComponentInvert)
89     Объявляет — const float MouseX = static_cast<float>(InteractorPositions[0].Position.X);
90     Объявляет — const float MouseY = static_cast<float>(InteractorPositions[0].Position.Y);
91     Объявляет — const int32 MouseComponentIndexX = (MouseX >= 0.0f) ? FMath::FloorToInt(MouseX / LandscapeInfo->ComponentSizeQuads) : FMath::CeilToInt(MouseX / LandscapeInfo->ComponentSizeQuads);
92     Объявляет — const int32 MouseComponentIndexY = (MouseY >= 0.0f) ? FMath::FloorToInt(MouseY / LandscapeInfo->ComponentSizeQuads) : FMath::CeilToInt(MouseY / LandscapeInfo->ComponentSizeQuads);
93     Объявляет — ULandscapeComponent* MouseComponent = LandscapeInfo->XYtoComponentMap.FindRef(FIntPoint(MouseComponentIndexX, MouseComponentIndexY));
95     Если (MouseComponent != nullptr)
97       Записывает в bInvert значение LandscapeInfo->GetSelectedComponents().Contains(MouseComponent)
99     Иначе
101       Записывает в bInvert значение false
104     Записывает в bInitializedComponentInvert значение true
107   Объявляет — TSet<ULandscapeComponent*> NewSelection;
108   Если (bInvert)
110     Записывает в NewSelection значение LandscapeInfo->GetSelectedComponents().Difference(NewComponents)
112   Иначе
114     Записывает в NewSelection значение LandscapeInfo->GetSelectedComponents().Union(NewComponents)
117   Вызывает LandscapeInfo->Modify()
118   Вызывает LandscapeInfo->UpdateSelectedComponents(NewSelection)
121   Записывает в bNeedsSelectionUpdate значение true
```

<a id="sym-1049341"></a>

## FLandscapeToolSelect::FLandscapeToolSelect

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 131 · function

```
FLandscapeToolSelect::FLandscapeToolSelect(FEdModeLandscape * InEdMode)
```

AST · строки 131–134

```
132 Инициализирует — : Super(InEdMode)
133 Пустое тело функции.
```

<a id="sym-1049342"></a>

## FLandscapeToolSelect::AffectsEditLayers

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 136 · function

```
bool FLandscapeToolSelect::AffectsEditLayers() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 136–136

```
136 Возвращает false
```

<a id="sym-1049343"></a>

## FLandscapeToolSelect::GetBeginToolContentUpdateFlag

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 138 · function

```
ELandscapeLayerUpdateMode FLandscapeToolSelect::GetBeginToolContentUpdateFlag() const
```

AST · строки 138–141

```
140 Возвращает ELandscapeLayerUpdateMode::Update_None
```

<a id="sym-1049344"></a>

## FLandscapeToolSelect::GetTickToolContentUpdateFlag

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 143 · function

```
ELandscapeLayerUpdateMode FLandscapeToolSelect::GetTickToolContentUpdateFlag() const
```

AST · строки 143–146

```
145 Возвращает ELandscapeLayerUpdateMode::Update_None
```

<a id="sym-1049345"></a>

## FLandscapeToolSelect::GetEndToolContentUpdateFlag

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 148 · function

```
ELandscapeLayerUpdateMode FLandscapeToolSelect::GetEndToolContentUpdateFlag() const
```

AST · строки 148–151

```
150 Возвращает ELandscapeLayerUpdateMode::Update_None
```

<a id="sym-1049346"></a>

## FLandscapeToolSelect::GetToolName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 153 · function

```
const TCHAR * FLandscapeToolSelect::GetToolName() const
```

Возвращает результат TEXT с аргументами "Select". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает TEXT("Select")
```

<a id="sym-1049347"></a>

## FLandscapeToolSelect::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 154 · function

```
FText FLandscapeToolSelect::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Selection", "Component Selection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Selection", "Component Selection")
```

<a id="sym-1049348"></a>

## FLandscapeToolSelect::GetDisplayMessage

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 155 · function

```
FText FLandscapeToolSelect::GetDisplayMessage() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Selection_Message", "Paint a mask on the Landscape to protect areas from editing.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–155

```
155 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Selection_Message", "Paint a mask on the Landscape to protect areas from editing.")
```

<a id="sym-1049349"></a>

## FLandscapeToolSelect::SetEditRenderType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 157 · function

```
void FLandscapeToolSelect::SetEditRenderType()
```

AST · строки 157–157

```
157 Записывает в GLandscapeEditRenderMode значение ELandscapeEditRenderMode::SelectComponent | (GLandscapeEditRenderMode & ELandscapeEditRenderMode::BitMaskForMask)
```

<a id="sym-1049350"></a>

## FLandscapeToolSelect::SupportsMask

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 158 · function

```
bool FLandscapeToolSelect::SupportsMask() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 158–158

```
158 Возвращает false
```

<a id="sym-1049351"></a>

## FLandscapeToolStrokeMask::FLandscapeToolStrokeMask

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 169 · function

```
FLandscapeToolStrokeMask::FLandscapeToolStrokeMask(FEdModeLandscape * InEdMode,FEditorViewportClient * InViewportClient,const FLandscapeToolTarget & InTarget)
```

AST · строки 169–173

```
170 Инициализирует — : Super(InEdMode, InViewportClient, InTarget) , Cache(InTarget.LandscapeInfo.Get())
172 Пустое тело функции.
```

<a id="sym-1049352"></a>

## FLandscapeToolStrokeMask::Apply

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 175 · function

```
void FLandscapeToolStrokeMask::Apply(FEditorViewportClient * ViewportClient,FLandscapeBrush * Brush,const ULandscapeEditorObject * UISettings,const TArray<FLandscapeToolInteractorPosition> & InteractorPositions)
```

AST · строки 175–249

```
177 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLandscapeToolStrokeMask_Apply)
179 Если (LandscapeInfo)
181   Вызывает LandscapeInfo->Modify()
184   Объявляет — bool bInvert = InteractorPositions[ InteractorPositions.Num() - 1].bModifierPressed;
186   Объявляет — const FLandscapeBrushData BrushInfo = Brush->ApplyBrush(InteractorPositions);
187   Если (!BrushInfo)
189     Завершает вызов без значения
192   Объявляет — int32 X1, Y1, X2, Y2;
193   Вызывает BrushInfo.GetInclusiveBounds(X1, Y1, X2, Y2)
196   Объявляет — float Pressure = ViewportClient->Viewport->IsPenActive() ? ViewportClient->Viewport->GetTabletPressure() : 1.0f;
198   Если (!Cache.CacheData(X1, Y1, X2, Y2))
200     Завершает вызов без значения
202   Объявляет — TArray<uint8> Data;
203   Вызывает Cache.GetCachedData(X1, Y1, X2, Y2, Data)
205   Объявляет — TSet<ULandscapeComponent*> NewComponents;
206   Вызывает LandscapeInfo->GetComponentsInRegion(X1, Y1, X2, Y2, NewComponents)
207   Вызывает LandscapeInfo->UpdateSelectedComponents(NewComponents, false)
209   Цикл — for (int32 Y = BrushInfo.GetBounds().Min.Y; Y < BrushInfo.GetBounds().Max.Y; Y++)
211     Объявляет — const float* BrushScanline = BrushInfo.GetDataPtr(FIntPoint(0, Y));
212     Объявляет — uint8* DataScanline = Data.GetData() + (Y - Y1) * (X2 - X1 + 1) + (0 - X1);
214     Цикл — for (int32 X = BrushInfo.GetBounds().Min.X; X < BrushInfo.GetBounds().Max.X; X++)
216       Объявляет — const FIntPoint Key = FIntPoint(X, Y);
217       Объявляет — const float BrushValue = BrushScanline[X];
219       Если (BrushValue > 0.0f && LandscapeInfo->IsValidPosition(X, Y))
221         Объявляет — float PaintValue = BrushValue * UISettings->GetCurrentToolStrength() * Pressure;
222         Объявляет — float Value = DataScanline[X] / 255.0f;
223         Вызывает checkSlow(FMath::IsNearlyEqual(Value, LandscapeInfo->SelectedRegion.FindRef(Key), 1 / 255.0f))
224         Если (bInvert)
226           Записывает в Value значение FMath::Max(Value - PaintValue, 0.0f)
228         Иначе
230           Записывает в Value значение FMath::Min(Value + PaintValue, 1.0f)
232         Если (Value > 0.0f)
234           Вызывает LandscapeInfo->SelectedRegion.Add(Key, Value)
236         Иначе
238           Вызывает LandscapeInfo->SelectedRegion.Remove(Key)
241         Записывает в DataScanline[X] значение static_cast<uint8>(FMath::Clamp<int32>(FMath::RoundToInt(Value * 255), 0, 255))
246   Вызывает Cache.SetCachedData(X1, Y1, X2, Y2, Data)
247   Вызывает Cache.Flush()
```

<a id="sym-1049353"></a>

## FLandscapeToolMask::FLandscapeToolMask

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 260 · function

```
FLandscapeToolMask::FLandscapeToolMask(FEdModeLandscape * InEdMode)
```

AST · строки 260–263

```
261 Инициализирует — : Super(InEdMode)
262 Пустое тело функции.
```

<a id="sym-1049354"></a>

## FLandscapeToolMask::AffectsEditLayers

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 265 · function

```
bool FLandscapeToolMask::AffectsEditLayers() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 265–265

```
265 Возвращает false
```

<a id="sym-1049355"></a>

## FLandscapeToolMask::GetToolName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 267 · function

```
const TCHAR * FLandscapeToolMask::GetToolName() const
```

Возвращает результат TEXT с аргументами "Mask". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–267

```
267 Возвращает TEXT("Mask")
```

<a id="sym-1049356"></a>

## FLandscapeToolMask::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 268 · function

```
FText FLandscapeToolMask::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Mask", "Region Selection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–268

```
268 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Mask", "Region Selection")
```

<a id="sym-1049357"></a>

## FLandscapeToolMask::GetDisplayMessage

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 269 · function

```
FText FLandscapeToolMask::GetDisplayMessage() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Mask_Message", "Region Selection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–269

```
269 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Mask_Message", "Region Selection")
```

<a id="sym-1049358"></a>

## FLandscapeToolMask::SetEditRenderType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 271 · function

```
void FLandscapeToolMask::SetEditRenderType()
```

AST · строки 271–271

```
271 Записывает в GLandscapeEditRenderMode значение ELandscapeEditRenderMode::SelectRegion | (GLandscapeEditRenderMode & ELandscapeEditRenderMode::BitMaskForMask)
```

<a id="sym-1049359"></a>

## FLandscapeToolMask::SupportsMask

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 272 · function

```
bool FLandscapeToolMask::SupportsMask() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 272–272

```
272 Возвращает true
```

<a id="sym-1049360"></a>

## FLandscapeToolMask::GetToolType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 274 · function

```
ELandscapeToolType FLandscapeToolMask::GetToolType() const
```

AST · строки 274–274

```
274 Возвращает ELandscapeToolType::Mask
```

<a id="sym-1049361"></a>

## FLandscapeToolStrokeVisibility::FLandscapeToolStrokeVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 285 · function

```
FLandscapeToolStrokeVisibility::FLandscapeToolStrokeVisibility(FEdModeLandscape * InEdMode,FEditorViewportClient * InViewportClient,const FLandscapeToolTarget & InTarget)
```

AST · строки 285–289

```
286 Инициализирует — : Super(InEdMode, InViewportClient, InTarget) , Cache(InTarget.LandscapeInfo.Get())
288 Пустое тело функции.
```

<a id="sym-1049362"></a>

## FLandscapeToolStrokeVisibility::Apply

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 291 · function

```
void FLandscapeToolStrokeVisibility::Apply(FEditorViewportClient * ViewportClient,FLandscapeBrush * Brush,const ULandscapeEditorObject * UISettings,const TArray<FLandscapeToolInteractorPosition> & InteractorPositions)
```

AST · строки 291–344

```
293 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLandscapeToolStrokeVisibility_Apply)
295 Если (LandscapeInfo)
297   Вызывает LandscapeInfo->Modify()
299   Объявляет — FLandscapeBrushData BrushInfo = Brush->ApplyBrush(InteractorPositions);
300   Если (!BrushInfo)
302     Завершает вызов без значения
305   Объявляет — int32 X1, Y1, X2, Y2;
306   Вызывает BrushInfo.GetInclusiveBounds(X1, Y1, X2, Y2)
309   Объявляет — bool bInvert = InteractorPositions.Last().bModifierPressed;
312   Объявляет — float Pressure = ViewportClient->Viewport->IsPenActive() ? ViewportClient->Viewport->GetTabletPressure() : 1.0f;
314   Если (!Cache.CacheData(X1, Y1, X2, Y2))
316     Завершает вызов без значения
318   Объявляет — TArray<uint8> Data;
319   Вызывает Cache.GetCachedData(X1, Y1, X2, Y2, Data)
321   Цикл — for (int32 Y = BrushInfo.GetBounds().Min.Y; Y < BrushInfo.GetBounds().Max.Y; Y++)
323     Объявляет — const float* BrushScanline = BrushInfo.GetDataPtr(FIntPoint(0, Y));
324     Объявляет — uint8* DataScanline = Data.GetData() + (Y - Y1) * (X2 - X1 + 1) + (0 - X1);
326     Цикл — for (int32 X = BrushInfo.GetBounds().Min.X; X < BrushInfo.GetBounds().Max.X; X++)
328       Объявляет — const float BrushValue = BrushScanline[X];
330       Если (BrushValue > 0.0f)
332         Объявляет — uint8 Value = bInvert ? 0 : 255;
333         Записывает в DataScanline[X] значение Value
338   Вызывает Cache.SetCachedData(X1, Y1, X2, Y2, Data)
339   Вызывает Cache.Flush()
342   Вызывает LandscapeInfo->DirtyRuntimeVirtualTextureForLandscapeArea(X1, Y1, X2, Y2)
```

<a id="sym-1049363"></a>

## FLandscapeToolVisibility::FLandscapeToolVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 355 · function

```
FLandscapeToolVisibility::FLandscapeToolVisibility(FEdModeLandscape * InEdMode)
```

AST · строки 355–358

```
356 Инициализирует — : Super(InEdMode)
357 Пустое тело функции.
```

<a id="sym-1049364"></a>

## FLandscapeToolVisibility::BeginTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 360 · function

```
bool FLandscapeToolVisibility::BeginTool(FEditorViewportClient * ViewportClient,const FLandscapeToolTarget & InTarget,const FVector & InHitLocation)
```

Возвращает результат Super::BeginTool с аргументами ViewportClient, InTarget, InHitLocation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает Super::BeginTool(ViewportClient, InTarget, InHitLocation)
```

<a id="sym-1049365"></a>

## FLandscapeToolVisibility::GetToolName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 365 · function

```
const TCHAR * FLandscapeToolVisibility::GetToolName() const
```

Возвращает результат TEXT с аргументами "Visibility". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–365

```
365 Возвращает TEXT("Visibility")
```

<a id="sym-1049366"></a>

## FLandscapeToolVisibility::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 366 · function

```
FText FLandscapeToolVisibility::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Visibility", "Visibility". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–366

```
366 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Visibility", "Visibility")
```

<a id="sym-1049367"></a>

## FLandscapeToolVisibility::GetDisplayMessage

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 367 · function

```
FText FLandscapeToolVisibility::GetDisplayMessage() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Visibility_Message", "This tool will allow you to mask out the visibility and collision of areas of your Landscape when used in conjunction with the Landscape Hole Material.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–367

```
367 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Visibility_Message", "This tool will allow you to mask out the visibility and collision of areas of your Landscape when used in conjunction with the Landscape Hole Material.")
```

<a id="sym-1049368"></a>

## FLandscapeToolVisibility::SetEditRenderType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 369 · function

```
void FLandscapeToolVisibility::SetEditRenderType()
```

AST · строки 369–369

```
369 Записывает в GLandscapeEditRenderMode значение ELandscapeEditRenderMode::None | (GLandscapeEditRenderMode & ELandscapeEditRenderMode::BitMaskForMask)
```

<a id="sym-1049369"></a>

## FLandscapeToolVisibility::SupportsMask

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 370 · function

```
bool FLandscapeToolVisibility::SupportsMask() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 370–370

```
370 Возвращает false
```

<a id="sym-1049370"></a>

## FLandscapeToolVisibility::GetSupportedTargetType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 372 · function

```
ELandscapeToolTargetType FLandscapeToolVisibility::GetSupportedTargetType() const
```

AST · строки 372–375

```
374 Возвращает ELandscapeToolTargetType::Visibility
```

<a id="sym-1049371"></a>

## FLandscapeToolVisibility::GetTargetLayerActionType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 377 · function

```
ELandscapeTargetLayerActionType FLandscapeToolVisibility::GetTargetLayerActionType(const ULandscapeLayerInfoObject * InLayerInfo,bool bInIsModifierPressed,bool bInIsAlternateModifierPressed) const
```

AST · строки 377–386

```
379 Если (InLayerInfo != ALandscapeProxy::VisibilityLayer)
381   Возвращает ELandscapeTargetLayerActionType::None
384 Объявляет — const bool bInvert = bInIsModifierPressed;
385 Возвращает bInvert ? ELandscapeTargetLayerActionType::Inverted : ELandscapeTargetLayerActionType::Normal
```

<a id="sym-1049372"></a>

## FLandscapeToolStrokeMoveToLevel::FLandscapeToolStrokeMoveToLevel

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 397 · function

```
FLandscapeToolStrokeMoveToLevel::FLandscapeToolStrokeMoveToLevel(FEdModeLandscape * InEdMode,FEditorViewportClient * InViewportClient,const FLandscapeToolTarget & InTarget)
```

AST · строки 397–400

```
398 Инициализирует — : Super(InEdMode, InViewportClient, InTarget)
399 Пустое тело функции.
```

<a id="sym-1049373"></a>

## FLandscapeToolStrokeMoveToLevel::Apply

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 402 · function

```
void FLandscapeToolStrokeMoveToLevel::Apply(FEditorViewportClient * ViewportClient,FLandscapeBrush * Brush,const ULandscapeEditorObject * UISettings,const TArray<FLandscapeToolInteractorPosition> & InteractorPositions)
```

AST · строки 402–530

```
404 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLandscapeToolStrokeMoveToLevel_Apply)
406 Объявляет — ALandscape* Landscape = LandscapeInfo ? LandscapeInfo->LandscapeActor.Get() : nullptr;
408 Если (Landscape)
410   Вызывает Landscape->Modify()
411   Вызывает LandscapeInfo->Modify()
413   Объявляет — TArray<UObject*> RenameObjects;
414   Объявляет — FString MsgBoxList;
417   Если (Landscape->DefaultPhysMaterial && Landscape->DefaultPhysMaterial->GetOutermost() == Landscape->GetOutermost())
420     Вызывает RenameObjects.AddUnique(Landscape->DefaultPhysMaterial)
421     Обновляет MsgBoxList операцией += с Landscape->DefaultPhysMaterial->GetPathName()
422     Обновляет MsgBoxList операцией += с FString::Printf(TEXT("\n"))
426   Цикл — for (int32 i = 0; i < LandscapeInfo->Layers.Num(); ++i)
428     Объявляет — ULandscapeLayerInfoObject* LayerInfo = LandscapeInfo->Layers[i].LayerInfoObj;
429     Если (LayerInfo && LayerInfo->GetOutermost() == Landscape->GetOutermost())
431       Вызывает RenameObjects.AddUnique(LayerInfo)
432       Обновляет MsgBoxList операцией += с LayerInfo->GetPathName()
433       Обновляет MsgBoxList операцией += с FString::Printf(TEXT("\n"))
437   Объявляет — auto SelectedComponents = LandscapeInfo->GetSelectedComponents();
438   Объявляет — bool bBrush = false;
439   Если (!SelectedComponents.Num())
443     Объявляет — FLandscapeBrushData BrushInfo = Brush->ApplyBrush(InteractorPositions);
444     Если (!BrushInfo)
446       Завершает вызов без значения
449     Объявляет — int32 X1, Y1, X2, Y2;
450     Вызывает BrushInfo.GetInclusiveBounds(X1, Y1, X2, Y2)
453     Вызывает LandscapeInfo->GetComponentsInRegion(X1 + 1, Y1 + 1, X2 - 1, Y2 - 1, SelectedComponents)
454     Записывает в bBrush значение true
457   Вызывает check(ViewportClient->GetScene())
458   Объявляет — UWorld* World = ViewportClient->GetScene()->GetWorld();
459   Вызывает check(World)
460   Если (SelectedComponents.Num())
462     Объявляет — bool bIsAllCurrentLevel = true;
463     Перебор — for (ULandscapeComponent* Component : SelectedComponents)
465       Если (Component->GetLandscapeProxy()->GetLevel() != World->GetCurrentLevel())
467         Записывает в bIsAllCurrentLevel значение false
471     Если (bIsAllCurrentLevel)
474       Если (!bBrush)
477         Вызывает LandscapeInfo->ClearSelectedRegion(true)
479       Завершает вызов без значения
482     Перебор — for (ULandscapeComponent* Component : SelectedComponents)
484       Объявляет — UMaterialInterface* LandscapeMaterial = Component->GetLandscapeMaterial();
485       Если (LandscapeMaterial && LandscapeMaterial->GetOutermost() == Component->GetOutermost())
487         Вызывает RenameObjects.AddUnique(LandscapeMaterial)
488         Обновляет MsgBoxList операцией += с Component->GetName() + TEXT("'s ") + LandscapeMaterial->GetPathName()
489         Обновляет MsgBoxList операцией += с FString::Printf(TEXT("\n"))
494     Если (RenameObjects.Num())
496       Если (FMessageDialog::Open(EAppMsgType::OkCancel, FText::Format( NSLOCTEXT("UnrealEd", "LandscapeMoveToStreamingLevel_SharedResources", "The following items must be moved out of the persistent level and into a package that can be shared between multiple levels:\n\n{0}"), FText::FromString(MsgBoxList))) == EAppReturnType::Type::Ok)
501         Объявляет — FString Path = Landscape->GetOutermost()->GetName() + TEXT("_sharedassets/");
502         Объявляет — bool bSucceed = ObjectTools::RenameObjects(RenameObjects, false, TEXT(""), Path);
503         Если (!bSucceed)
505           Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "LandscapeMoveToStreamingLevel_RenameFailed", "Move To Streaming Level did not succeed because shared resources could not be moved to a new package."))
506           Завершает вызов без значения
509       Иначе
511         Завершает вызов без значения
515     Объявляет — FScopedSlowTask SlowTask(0, LOCTEXT("BeginMovingLandscapeComponentsToCurrentLevelTask", "Moving Landscape components to current level"));
516     Вызывает SlowTask.MakeDialogDelayed(10)
518     Если (ALandscapeProxy* LandscapeProxy = LandscapeInfo->MoveComponentsToLevel(SelectedComponents.Array(), World->GetCurrentLevel()))
520       Вызывает GEditor->SelectNone(false, true)
521       Вызывает GEditor->SelectActor(LandscapeProxy, true, false, true)
523       Вызывает GEditor->SelectNone(false, true)
526       Вызывает LandscapeInfo->ClearSelectedRegion(true)
```

<a id="sym-1049374"></a>

## FLandscapeToolMoveToLevel::FLandscapeToolMoveToLevel

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 538 · function

```
FLandscapeToolMoveToLevel::FLandscapeToolMoveToLevel(FEdModeLandscape * InEdMode)
```

AST · строки 538–541

```
539 Инициализирует — : Super(InEdMode)
540 Пустое тело функции.
```

<a id="sym-1049375"></a>

## FLandscapeToolMoveToLevel::AffectsEditLayers

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 542 · function

```
bool FLandscapeToolMoveToLevel::AffectsEditLayers() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 542–542

```
542 Возвращает false
```

<a id="sym-1049376"></a>

## FLandscapeToolMoveToLevel::GetToolName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 544 · function

```
const TCHAR * FLandscapeToolMoveToLevel::GetToolName() const
```

Возвращает результат TEXT с аргументами "MoveToLevel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 544–544

```
544 Возвращает TEXT("MoveToLevel")
```

<a id="sym-1049377"></a>

## FLandscapeToolMoveToLevel::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 545 · function

```
FText FLandscapeToolMoveToLevel::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_MoveToLevel", "Move to Streaming Level". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 545–545

```
545 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_MoveToLevel", "Move to Streaming Level")
```

<a id="sym-1049378"></a>

## FLandscapeToolMoveToLevel::GetDisplayMessage

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 546 · function

```
FText FLandscapeToolMoveToLevel::GetDisplayMessage() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_MoveToLevel_Message", "Move the selected components, via using the Selection tool, to the current streaming level.  This makes it possible to move sections of a Landscape into a streaming level so that they will be streamed in and out with that level, optimizing the performance of the Landscape.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 546–546

```
546 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_MoveToLevel_Message", "Move the selected components, via using the Selection tool, to the current streaming level.  This makes it possible to move sections of a Landscape into a streaming level so that they will be streamed in and out with that level, optimizing the performance of the Landscape.")
```

<a id="sym-1049379"></a>

## FLandscapeToolMoveToLevel::SetEditRenderType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 548 · function

```
void FLandscapeToolMoveToLevel::SetEditRenderType()
```

AST · строки 548–548

```
548 Записывает в GLandscapeEditRenderMode значение ELandscapeEditRenderMode::SelectComponent | (GLandscapeEditRenderMode & ELandscapeEditRenderMode::BitMaskForMask)
```

<a id="sym-1049380"></a>

## FLandscapeToolMoveToLevel::SupportsMask

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 549 · function

```
bool FLandscapeToolMoveToLevel::SupportsMask() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 549–549

```
549 Возвращает false
```

<a id="sym-1049381"></a>

## FLandscapeToolStrokeAddComponent::FLandscapeToolStrokeAddComponent

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 561 · function

```
FLandscapeToolStrokeAddComponent::FLandscapeToolStrokeAddComponent(FEdModeLandscape * InEdMode,FEditorViewportClient * InViewportClient,const FLandscapeToolTarget & InTarget)
```

AST · строки 561–564

```
562 Инициализирует — : Super(InEdMode, InViewportClient, InTarget)
563 Пустое тело функции.
```

<a id="sym-1049382"></a>

## FLandscapeToolStrokeAddComponent::~FLandscapeToolStrokeAddComponent

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 566 · function

```
FLandscapeToolStrokeAddComponent::~FLandscapeToolStrokeAddComponent()
```

AST · строки 566–568

```
567 Пустое тело функции.
```

<a id="sym-1049383"></a>

## FLandscapeToolStrokeAddComponent::Apply

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 570 · function

```
void FLandscapeToolStrokeAddComponent::Apply(FEditorViewportClient * ViewportClient,FLandscapeBrush * Brush,const ULandscapeEditorObject * UISettings,const TArray<FLandscapeToolInteractorPosition> & InteractorPositions)
```

AST · строки 570–723

```
572 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLandscapeToolStrokeAddComponent_Apply)
574 Если (LandscapeInfo)
576   Вызывает check(Brush->GetBrushType() == ELandscapeBrushType::Component)
580   Объявляет — FLandscapeBrushData BrushInfo = Brush->ApplyBrush(InteractorPositions);
581   Если (!BrushInfo)
583     Завершает вызов без значения
586   Объявляет — int32 X1, Y1, X2, Y2;
587   Вызывает BrushInfo.GetInclusiveBounds(X1, Y1, X2, Y2)
590   Объявляет — int32 ComponentIndexX1, ComponentIndexY1, ComponentIndexX2, ComponentIndexY2;
591   Вызывает ALandscape::CalcComponentIndicesNoOverlap(X1, Y1, X2, Y2, LandscapeInfo->ComponentSizeQuads, ComponentIndexX1, ComponentIndexY1, ComponentIndexX2, ComponentIndexY2)
594   Обновляет X1 операцией -= с 1
595   Обновляет Y1 операцией -= с 1
596   Обновляет X2 операцией += с 1
597   Обновляет Y2 операцией += с 1
599   Объявляет — UWorld* World = ViewportClient->GetScene()->GetWorld();
601   Объявляет — ALandscape* Landscape = LandscapeInfo->LandscapeActor.Get();
602   Вызывает check(Landscape != nullptr)
604   Объявляет — TMap<FGuid, TArray<uint16>> PersistentEditLayerData;
606   Перебор — for (const ULandscapeEditLayerBase* LandscapeEditLayer : Landscape->GetEditLayersConst())
608     Вызывает check(LandscapeEditLayer != nullptr)
609     Если (!LandscapeEditLayer->NeedsPersistentTextures())
611       Переходит к следующей итерации — continue;
614     Объявляет — TArray<uint16>& Data = PersistentEditLayerData.FindOrAdd(LandscapeEditLayer->GetGuid());
618     Если (LandscapeEditLayer->SupportsEditingTools())
620       Вызывает Data.AddZeroed((1 + X2 - X1) * (1 + Y2 - Y1))
622       Объявляет — FLandscapeEditDataInterface LandscapeEdit(LandscapeInfo, LandscapeEditLayer->GetGuid(), /*bInUploadTextureChangesToGPU = */false);
625       Вызывает LandscapeEdit.SetShouldDirtyPackage(false)
627       Объявляет — int32 TempX1 = X1;
628       Объявляет — int32 TempX2 = X2;
629       Объявляет — int32 TempY1 = Y1;
630       Объявляет — int32 TempY2 = Y2;
631       Вызывает LandscapeEdit.GetHeightData(TempX1, TempY1, TempX2, TempY2, Data.GetData(), /*Stride = */0)
635   Объявляет — TArray<ULandscapeComponent*> NewComponents;
636   Вызывает LandscapeInfo->Modify()
637   Объявляет — ULandscapeSubsystem* LandscapeSubsystem = World->GetSubsystem<ULandscapeSubsystem>();
638   Цикл — for (int32 ComponentIndexY = ComponentIndexY1; ComponentIndexY <= ComponentIndexY2; ComponentIndexY++)
640     Цикл — for (int32 ComponentIndexX = ComponentIndexX1; ComponentIndexX <= ComponentIndexX2; ComponentIndexX++)
642       Объявляет — ULandscapeComponent* LandscapeComponent = LandscapeInfo->XYtoComponentMap.FindRef(FIntPoint(ComponentIndexX, ComponentIndexY));
643       Если (!LandscapeComponent)
646         Объявляет — FIntPoint ComponentBase = FIntPoint(ComponentIndexX, ComponentIndexY)* LandscapeInfo->ComponentSizeQuads;
648         Если (ALandscapeProxy* LandscapeProxy = LandscapeSubsystem->FindOrAddLandscapeProxy(LandscapeInfo, ComponentBase))
650           Записывает в LandscapeComponent значение NewObject<ULandscapeComponent>(LandscapeProxy, NAME_None, RF_Transactional)
651           Вызывает NewComponents.Add(LandscapeComponent)
652           Вызывает LandscapeComponent->Init( ComponentBase.X, ComponentBase.Y, LandscapeProxy->ComponentSizeQuads, LandscapeProxy->NumSubsections, LandscapeProxy->SubsectionSizeQuads )
660           Вызывает LandscapeInfo->XYtoComponentMap.Add(FIntPoint(ComponentIndexX, ComponentIndexY), LandscapeComponent)
661           Вызывает LandscapeInfo->XYtoAddCollisionMap.Remove(FIntPoint(ComponentIndexX, ComponentIndexY))
664           Объявляет — TArray<FColor> HeightData;
665           Объявляет — const int32 ComponentVerts = (LandscapeComponent->SubsectionSizeQuads + 1) * LandscapeComponent->NumSubsections;
666           Вызывает HeightData.AddZeroed(FMath::Square(ComponentVerts))
667           Вызывает LandscapeComponent->InitHeightmapData(HeightData, /*bUpdateCollision = */false)
670           Перебор — for (TPair<FGuid, TArray<uint16>> LayerDataPair : PersistentEditLayerData)
672             Объявляет — const FGuid& LayerGuid = LayerDataPair.Key;
673             Объявляет — TMap<UTexture2D*, UTexture2D*> CreatedTextures;
674             Вызывает LandscapeComponent->AddDefaultLayerData(LayerGuid, { LandscapeComponent }, CreatedTextures)
676             Объявляет — TArray<uint16>& CachedExtrapolatedData = LayerDataPair.Value;
677             Если (!CachedExtrapolatedData.IsEmpty())
680               Объявляет — FScopedSetLandscapeEditingLayer LayerScope(Landscape, LayerGuid);
683               Объявляет — TArray<uint16> ComponentExtrapolatedCachedData;
685               Объявляет — const int32 SrcDataStride = X2 - X1 + 1;
686               Объявляет — const int32 DstDataStride = ComponentVerts;
687               Вызывает ComponentExtrapolatedCachedData.AddZeroed(FMath::Square(ComponentVerts))
688               Объявляет — uint16* DstDataPtr = ComponentExtrapolatedCachedData.GetData();
689               Цикл — for (int32 Y = ComponentBase.Y; Y < ComponentBase.Y + ComponentVerts; ++Y)
691                 Объявляет — const FIntPoint SrcDataOffset(ComponentBase.X - X1, Y - Y1);
692                 Вызывает check((SrcDataOffset.X >= 0) && (SrcDataOffset.Y >= 0))
693                 Объявляет — uint16* SrcDataPtr = CachedExtrapolatedData.GetData() + SrcDataOffset.X + SrcDataOffset.Y * SrcDataStride;
694                 Вызывает check(SrcDataPtr + DstDataStride < SrcDataPtr + SrcDataStride)
695                 Вызывает FMemory::Memcpy(DstDataPtr, SrcDataPtr, DstDataStride * sizeof(uint16))
696                 Обновляет DstDataPtr операцией += с DstDataStride
700               Объявляет — FLandscapeEditDataInterface LandscapeEdit(LandscapeInfo, LayerGuid);
701               Вызывает LandscapeEdit.SetHeightData(ComponentBase.X, ComponentBase.Y, ComponentBase.X + ComponentVerts - 1, ComponentBase.Y + ComponentVerts - 1, ComponentExtrapolatedCachedData.GetData(), /*InStride = */0, /*InCalcNormals = */false)
705           Вызывает LandscapeComponent->UpdateMaterialInstances()
707           Вызывает LandscapeComponent->UpdateCachedBounds()
708           Вызывает LandscapeComponent->UpdateBounds()
709           Вызывает LandscapeComponent->RegisterComponent()
712           Вызывает LandscapeComponent->UpdateCollisionData()
719   Вызывает Landscape->RequestSplineLayerUpdate()
720   Вызывает Landscape->RequestLayersInitialization()
721   Вызывает GEngine->BroadcastOnActorMoved(Landscape)
```

<a id="sym-1049384"></a>

## FLandscapeToolAddComponent::FLandscapeToolAddComponent

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 731 · function

```
FLandscapeToolAddComponent::FLandscapeToolAddComponent(FEdModeLandscape * InEdMode)
```

AST · строки 731–735

```
732 Инициализирует — : Super(InEdMode) , bIsToolActionResolutionCompliant(true)
734 Пустое тело функции.
```

<a id="sym-1049385"></a>

## FLandscapeToolAddComponent::AffectsEditLayers

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 736 · function

```
bool FLandscapeToolAddComponent::AffectsEditLayers() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 736–736

```
736 Возвращает false
```

<a id="sym-1049386"></a>

## FLandscapeToolAddComponent::GetToolName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 738 · function

```
const TCHAR * FLandscapeToolAddComponent::GetToolName() const
```

Возвращает результат TEXT с аргументами "AddComponent". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 738–738

```
738 Возвращает TEXT("AddComponent")
```

<a id="sym-1049387"></a>

## FLandscapeToolAddComponent::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 739 · function

```
FText FLandscapeToolAddComponent::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_AddComponent", "Add New Landscape Component". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 739–739

```
739 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_AddComponent", "Add New Landscape Component")
```

<a id="sym-1049388"></a>

## FLandscapeToolAddComponent::GetDisplayMessage

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 740 · function

```
FText FLandscapeToolAddComponent::GetDisplayMessage() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_AddComponent_Message", "Create new components for the current Landscape, one at a time.  The cursor shows a green wireframe where new components can be added.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 740–740

```
740 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_AddComponent_Message", "Create new components for the current Landscape, one at a time.  The cursor shows a green wireframe where new components can be added.")
```

<a id="sym-1049389"></a>

## FLandscapeToolAddComponent::SetEditRenderType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 742 · function

```
void FLandscapeToolAddComponent::SetEditRenderType()
```

AST · строки 742–742

```
742 Записывает в GLandscapeEditRenderMode значение ELandscapeEditRenderMode::None | (GLandscapeEditRenderMode & ELandscapeEditRenderMode::BitMaskForMask)
```

<a id="sym-1049390"></a>

## FLandscapeToolAddComponent::SupportsMask

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 743 · function

```
bool FLandscapeToolAddComponent::SupportsMask() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 743–743

```
743 Возвращает false
```

<a id="sym-1049391"></a>

## FLandscapeToolAddComponent::UseSphereTrace

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 746 · function

```
bool FLandscapeToolAddComponent::UseSphereTrace() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 746–746

```
746 Возвращает false
```

<a id="sym-1049392"></a>

## FLandscapeToolAddComponent::CanToolBeActivated

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 748 · function

```
bool FLandscapeToolAddComponent::CanToolBeActivated() const
```

AST · строки 748–751

```
750 Возвращает Super::CanToolBeActivated() && bIsToolActionResolutionCompliant
```

<a id="sym-1049393"></a>

## FLandscapeToolAddComponent::Tick

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 753 · function

```
void FLandscapeToolAddComponent::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 753–761

```
755 Если (EdMode != nullptr)
757   Записывает в bIsToolActionResolutionCompliant значение EdMode->IsLandscapeResolutionCompliant()
760 Вызывает Super::Tick(ViewportClient, DeltaTime)
```

<a id="sym-1049394"></a>

## FLandscapeToolAddComponent::EnterTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 763 · function

```
void FLandscapeToolAddComponent::EnterTool()
```

AST · строки 763–771

```
765 Вызывает Super::EnterTool()
766 Вызывает AddCollision.Reset()
767 Если (ULandscapeInfo* LandscapeInfo = EdMode->CurrentToolTarget.LandscapeInfo.Get())
769   Вызывает LandscapeInfo->UpdateAllAddCollisions()
```

<a id="sym-1049395"></a>

## FLandscapeToolAddComponent::ExitTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 773 · function

```
void FLandscapeToolAddComponent::ExitTool()
```

AST · строки 773–778

```
775 Вызывает Super::ExitTool()
777 Вызывает AddCollision.Reset()
```

<a id="sym-1049396"></a>

## FLandscapeToolAddComponent::Render

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 780 · function

```
void FLandscapeToolAddComponent::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 780–792

```
782 Если (AddCollision.IsSet())
784   Объявляет — const FColor LineColor = CanToolBeActivated() ? FColor(0, 255, 128) : FColor(255, 0, 64);
786   Вызывает PDI->DrawLine(AddCollision->Corners[3], AddCollision->Corners[1], LineColor, SDPG_Foreground)
787   Вызывает PDI->DrawLine(AddCollision->Corners[1], AddCollision->Corners[0], LineColor, SDPG_Foreground)
789   Вызывает PDI->DrawLine(AddCollision->Corners[0], AddCollision->Corners[2], LineColor, SDPG_Foreground)
790   Вызывает PDI->DrawLine(AddCollision->Corners[2], AddCollision->Corners[3], LineColor, SDPG_Foreground)
```

<a id="sym-1049397"></a>

## FLandscapeToolAddComponent::HitTrace

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 794 · function

```
bool FLandscapeToolAddComponent::HitTrace(const FVector & TraceStart,const FVector & TraceEnd,FVector & OutHitLocation)
```

AST · строки 794–832

```
796 Объявляет — ULandscapeInfo* LandscapeInfo = EdMode->CurrentToolTarget.LandscapeInfo.Get();
797 Если (!LandscapeInfo)
799   Возвращает false
802 Объявляет — ALandscapeProxy* Proxy = LandscapeInfo->GetLandscapeProxy();
803 Если (!Proxy)
805   Возвращает false
808 Вызывает AddCollision.Reset()
810 Объявляет — FVector IntersectPoint;
812 Перебор — for (auto& XYToAddCollisionPair : LandscapeInfo->XYtoAddCollisionMap)
814   Объявляет — FLandscapeAddCollision& CurrentAddCollision = XYToAddCollisionPair.Value;
816   Если (RayIntersectTriangle(TraceStart, TraceEnd, CurrentAddCollision.Corners[0], CurrentAddCollision.Corners[3], CurrentAddCollision.Corners[1], IntersectPoint))
818     Записывает в AddCollision значение CurrentAddCollision
819     Записывает в OutHitLocation значение Proxy->LandscapeActorToWorld().InverseTransformPosition(IntersectPoint)
820     Возвращает true
823   Если (RayIntersectTriangle(TraceStart, TraceEnd, CurrentAddCollision.Corners[0], CurrentAddCollision.Corners[2], CurrentAddCollision.Corners[3], IntersectPoint))
825     Записывает в AddCollision значение CurrentAddCollision
826     Записывает в OutHitLocation значение Proxy->LandscapeActorToWorld().InverseTransformPosition(IntersectPoint)
827     Возвращает true
831 Возвращает false
```

<a id="sym-1049398"></a>

## FLandscapeToolAddComponent::GetToolActionResolutionDelta

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 834 · function

```
int32 FLandscapeToolAddComponent::GetToolActionResolutionDelta() const
```

AST · строки 834–875

```
836 Объявляет — int32 ResolutionDelta = 0;
838 Если (EdMode == nullptr)
840   Возвращает 0
843 Объявляет — const FLandscapeToolTarget& ToolTarget = EdMode->CurrentToolTarget;
844 Объявляет — FLandscapeBrush* CurrentBrush = EdMode->CurrentBrush;
845 Объявляет — TOptional<FVector2D> LastMousePosition = CurrentBrush->GetLastMousePosition();
846 Объявляет — FIntRect LandscapeIndices;
848 Объявляет — ULandscapeInfo* LandscapeInfo = EdMode->CurrentToolTarget.LandscapeInfo.Get();
850 Если ( LandscapeInfo != nullptr && ToolTarget.LandscapeInfo.IsValid() && LastMousePosition.IsSet() && ToolTarget.LandscapeInfo->GetLandscapeXYComponentBounds(LandscapeIndices))
852   Объявляет — const int32 BrushSize = FMath::Max(EdMode->UISettings->BrushComponentSize, 0);
853   Объявляет — const int32 ComponentSizeQuads = ToolTarget.LandscapeInfo->ComponentSizeQuads;
854   Объявляет — const float BrushOriginX = static_cast<float>(LastMousePosition.GetValue().X / ComponentSizeQuads - (BrushSize - 1) / 2.0);
855   Объявляет — const float BrushOriginY = static_cast<float>(LastMousePosition.GetValue().Y / ComponentSizeQuads - (BrushSize - 1) / 2.0);
856   Объявляет — const int32 ComponentIndexX = FMath::FloorToInt(BrushOriginX);
857   Объявляет — const int32 ComponentIndexY = FMath::FloorToInt(BrushOriginY);
859   Объявляет — int32 NumNewComponents = 0;
861   Объявляет — int32 HalfBrushSize = BrushSize / 2;
862   Объявляет — FIntRect BrushSupport{ ComponentIndexX - HalfBrushSize, ComponentIndexY - HalfBrushSize, ComponentIndexX + HalfBrushSize, ComponentIndexY + HalfBrushSize };
863   Цикл — for (int32 Y = BrushSupport.Min.Y; Y <= BrushSupport.Max.Y; Y++)
865     Цикл — for (int32 X = BrushSupport.Min.X; X <= BrushSupport.Max.X; X++)
867       Обновляет NumNewComponents операцией += с LandscapeInfo->XYtoComponentMap.FindRef(FIntPoint(X, Y)) == nullptr ? 1 : 0
871   Возвращает NumNewComponents * ComponentSizeQuads * ComponentSizeQuads
874 Возвращает 0
```

<a id="sym-1049399"></a>

## FLandscapeToolAddComponent::RayIntersectTriangle

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 878 · function

```
bool FLandscapeToolAddComponent::RayIntersectTriangle(const FVector & Start,const FVector & End,const FVector & A,const FVector & B,const FVector & C,FVector & IntersectPoint)
```

AST · строки 878–896

```
880 Объявляет — const FVector BA = A - B;
881 Объявляет — const FVector CB = B - C;
882 Объявляет — const FVector TriNormal = BA ^ CB;
884 Объявляет — bool bCollide = FMath::SegmentPlaneIntersection(Start, End, FPlane(A, TriNormal), IntersectPoint);
885 Если (!bCollide)
887   Возвращает false
890 Объявляет — FVector BaryCentric = FMath::ComputeBaryCentric2D(IntersectPoint, A, B, C);
891 Если (BaryCentric.X > 0.0f && BaryCentric.Y > 0.0f && BaryCentric.Z > 0.0f)
893   Возвращает true
895 Возвращает false
```

<a id="sym-1049400"></a>

## FLandscapeToolStrokeDeleteComponent::FLandscapeToolStrokeDeleteComponent

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 910 · function

```
FLandscapeToolStrokeDeleteComponent::FLandscapeToolStrokeDeleteComponent(FEdModeLandscape * InEdMode,FEditorViewportClient * InViewportClient,const FLandscapeToolTarget & InTarget)
```

AST · строки 910–913

```
911 Инициализирует — : Super(InEdMode, InViewportClient, InTarget)
912 Пустое тело функции.
```

<a id="sym-1049401"></a>

## FLandscapeToolStrokeDeleteComponent::Apply

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 915 · function

```
void FLandscapeToolStrokeDeleteComponent::Apply(FEditorViewportClient * ViewportClient,FLandscapeBrush * Brush,const ULandscapeEditorObject * UISettings,const TArray<FLandscapeToolInteractorPosition> & InteractorPositions)
```

AST · строки 915–942

```
917 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLandscapeToolStrokeDeleteComponent_Apply)
919 Если (LandscapeInfo)
921   Объявляет — auto SelectedComponents = LandscapeInfo->GetSelectedComponents();
922   Если (SelectedComponents.Num() == 0)
926     Объявляет — FLandscapeBrushData BrushInfo = Brush->ApplyBrush(InteractorPositions);
927     Если (!BrushInfo)
929       Завершает вызов без значения
932     Объявляет — int32 X1, Y1, X2, Y2;
933     Вызывает BrushInfo.GetInclusiveBounds(X1, Y1, X2, Y2)
936     Вызывает LandscapeInfo->GetComponentsInRegion(X1 + 1, Y1 + 1, X2 - 1, Y2 - 1, SelectedComponents)
940   Вызывает EdMode->DeleteLandscapeComponents(LandscapeInfo, SelectedComponents)
```

<a id="sym-1049402"></a>

## FLandscapeToolDeleteComponent::FLandscapeToolDeleteComponent

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 950 · function

```
FLandscapeToolDeleteComponent::FLandscapeToolDeleteComponent(FEdModeLandscape * InEdMode)
```

AST · строки 950–953

```
951 Инициализирует — : Super(InEdMode)
952 Пустое тело функции.
```

<a id="sym-1049403"></a>

## FLandscapeToolDeleteComponent::AffectsEditLayers

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 955 · function

```
bool FLandscapeToolDeleteComponent::AffectsEditLayers() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 955–955

```
955 Возвращает false
```

<a id="sym-1049404"></a>

## FLandscapeToolDeleteComponent::GetToolName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 957 · function

```
const TCHAR * FLandscapeToolDeleteComponent::GetToolName() const
```

Возвращает результат TEXT с аргументами "DeleteComponent". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 957–957

```
957 Возвращает TEXT("DeleteComponent")
```

<a id="sym-1049405"></a>

## FLandscapeToolDeleteComponent::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 958 · function

```
FText FLandscapeToolDeleteComponent::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_DeleteComponent", "Delete Landscape Components". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 958–958

```
958 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_DeleteComponent", "Delete Landscape Components")
```

<a id="sym-1049406"></a>

## FLandscapeToolDeleteComponent::GetDisplayMessage

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 959 · function

```
FText FLandscapeToolDeleteComponent::GetDisplayMessage() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_DeleteComponent_Message", "Delete selected components . If no components are currently selected, deletes the component highlighted under the mouse cursor. ". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 959–959

```
959 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_DeleteComponent_Message", "Delete selected components . If no components are currently selected, deletes the component highlighted under the mouse cursor. ")
```

<a id="sym-1049407"></a>

## FLandscapeToolDeleteComponent::SetEditRenderType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 961 · function

```
void FLandscapeToolDeleteComponent::SetEditRenderType()
```

AST · строки 961–961

```
961 Записывает в GLandscapeEditRenderMode значение ELandscapeEditRenderMode::SelectComponent | (GLandscapeEditRenderMode & ELandscapeEditRenderMode::BitMaskForMask)
```

<a id="sym-1049408"></a>

## FLandscapeToolDeleteComponent::SupportsMask

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 962 · function

```
bool FLandscapeToolDeleteComponent::SupportsMask() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 962–962

```
962 Возвращает false
```

<a id="sym-1049409"></a>

## FLandscapeToolStrokeCopy::FLandscapeToolStrokeCopy

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 978 · function

```
FLandscapeToolStrokeCopy::FLandscapeToolStrokeCopy(FEdModeLandscape * InEdMode,FEditorViewportClient * InViewportClient,const FLandscapeToolTarget & InTarget)
```

AST · строки 978–984

```
979 Инициализирует — : Super(InEdMode, InViewportClient, InTarget) , Cache(InTarget.LandscapeInfo.Get(), nullptr) // TODO [jonathan.bard] : this won't work for weightmaps , HeightCache(InTarget.LandscapeInfo.Get()) , WeightCache(InTarget.LandscapeInfo.Get())
983 Пустое тело функции.
```

<a id="sym-1049410"></a>

## FLandscapeToolStrokeCopy::Apply

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 992 · function

```
void FLandscapeToolStrokeCopy::Apply(FEditorViewportClient * ViewportClient,FLandscapeBrush * Brush,const ULandscapeEditorObject * UISettings,const TArray<FLandscapeToolInteractorPosition> & InteractorPositions)
```

AST · строки 992–1280

```
994 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLandscapeToolStrokeCopy_Apply)
997 Объявляет — ALandscapeGizmoActiveActor* Gizmo = EdMode->UISettings->CurrentGizmoActor.Get();
998 Если (LandscapeInfo && Gizmo && Gizmo->GizmoTexture && Gizmo->GetRootComponent())
1000   Записывает в Gizmo->TargetLandscapeInfo значение LandscapeInfo
1004   Объявляет — FLandscapeBrushData BrushInfo = Brush->ApplyBrush(InteractorPositions);
1005   Если (!BrushInfo)
1007     Завершает вызов без значения
1010   Объявляет — int32 X1, Y1, X2, Y2;
1011   Вызывает BrushInfo.GetInclusiveBounds(X1, Y1, X2, Y2)
1015   Вызывает Gizmo->ClearGizmoData()
1020   Объявляет — bool bApplyToAll = EdMode->UISettings->bApplyToAllTargets;
1021   Объявляет — const int32 LayerNum = LandscapeInfo->Layers.Num();
1023   Объявляет — TArray<uint16> HeightData;
1024   Объявляет — TArray<uint8> WeightDatas;
1025   Объявляет — TArray<ValueType> Data;
1027   Объявляет — TSet<ULandscapeLayerInfoObject*> LayerInfoSet;
1029   Если (bApplyToAll)
1031     Если (!HeightCache.CacheData(X1, Y1, X2, Y2))
1033       Завершает вызов без значения
1035     Вызывает HeightCache.GetCachedData(X1, Y1, X2, Y2, HeightData)
1037     Объявляет — const bool bHasWeightCache = WeightCache.CacheData(X1, Y1, X2, Y2);
1038     Вызывает check(bHasWeightCache)
1039     Вызывает WeightCache.GetCachedData(X1, Y1, X2, Y2, WeightDatas, LayerNum)
1041   Иначе
1043     Если (!Cache.CacheData(X1, Y1, X2, Y2))
1045       Завершает вызов без значения
1047     Вызывает Cache.GetCachedData(X1, Y1, X2, Y2, Data)
1050   Объявляет — const float ScaleXY = static_cast<float>(LandscapeInfo->DrawScale.X);
1051   Объявляет — float Width = Gizmo->GetWidth();
1052   Объявляет — float Height = Gizmo->GetHeight();
1054   Записывает в Gizmo->CachedWidth значение Width
1055   Записывает в Gizmo->CachedHeight значение Height
1056   Записывает в Gizmo->CachedScaleXY значение ScaleXY
1059   Объявляет — int32 SizeX = FMath::CeilToInt(Width / ScaleXY);
1060   Объявляет — int32 SizeY = FMath::CeilToInt(Height / ScaleXY);
1062   Объявляет — const float W = (Width - ScaleXY) / (2 * ScaleXY);
1063   Объявляет — const float H = (Height - ScaleXY) / (2 * ScaleXY);
1065   Объявляет — FMatrix WToL = LandscapeInfo->GetLandscapeProxy()->LandscapeActorToWorld().ToMatrixWithScale().InverseFast();
1068   Объявляет — FVector BaseLocation = WToL.TransformPosition(Gizmo->GetActorLocation());
1069   Объявляет — FMatrix GizmoLocalToLandscape = FRotationTranslationMatrix(FRotator(0, Gizmo->GetActorRotation().Yaw, 0), FVector(BaseLocation.X, BaseLocation.Y, 0));
1071   Объявляет — const int32 NeighborNum = 4;
1072   Объявляет — bool bDidCopy = false;
1073   Объявляет — bool bFullCopy = !EdMode->UISettings->bUseSelectedRegion || !LandscapeInfo->SelectedRegion.Num();
1077   Цикл — for (int32 Y = 0; Y < SizeY; ++Y)
1079     Цикл — for (int32 X = 0; X < SizeX; ++X)
1081       Объявляет — FVector LandscapeLocal = GizmoLocalToLandscape.TransformPosition(FVector(-W + X, -H + Y, 0));
1082       Объявляет — const int32 LX = FMath::FloorToInt32(LandscapeLocal.X);
1083       Объявляет — const int32 LY = FMath::FloorToInt32(LandscapeLocal.Y);
1086       Цикл — for (int32 i = -1; (!bApplyToAll && i < 0) || i < LayerNum; ++i)
1089         Если ((bApplyToAll && i >= 0 && !LandscapeInfo->Layers[i].LayerInfoObj) || (!bApplyToAll && (EdMode->CurrentToolTarget.TargetType != ELandscapeToolTargetType::Heightmap) && !EdMode->CurrentToolTarget.LayerInfo.Get()))
1092           Переходит к следующей итерации — continue;
1095         Объявляет — FGizmoPreData GizmoPreData[NeighborNum];
1097         Цикл — for (int32 LocalY = 0; LocalY < 2; ++LocalY)
1099           Цикл — for (int32 LocalX = 0; LocalX < 2; ++LocalX)
1101             Объявляет — int32 x = FMath::Clamp(LX + LocalX, X1, X2);
1102             Объявляет — int32 y = FMath::Clamp(LY + LocalY, Y1, Y2);
1103             Записывает в GizmoPreData[LocalX + LocalY * 2].Ratio значение LandscapeInfo->SelectedRegion.FindRef(FIntPoint(x, y))
1104             Объявляет — int32 index = (x - X1) + (y - Y1)*(1 + X2 - X1);
1106             Если (bApplyToAll)
1108               Если (i < 0)
1110                 Записывает в GizmoPreData[LocalX + LocalY * 2].Data значение Gizmo->GetNormalizedHeight(HeightData[index])
1112               Иначе
1114                 Записывает в GizmoPreData[LocalX + LocalY * 2].Data значение WeightDatas[index*LayerNum + i]
1117             Иначе
1119               Объявляет — ValueType OriginalValue = Data[index];
1120               Если (EdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Heightmap)
1122                 Записывает в GizmoPreData[LocalX + LocalY * 2].Data значение Gizmo->GetNormalizedHeight(OriginalValue)
1124               Иначе
1126                 Записывает в GizmoPreData[LocalX + LocalY * 2].Data значение OriginalValue
1132         Объявляет — FGizmoPreData LerpedData;
1133         Объявляет — const float FracX = static_cast<float>(LandscapeLocal.X - LX);
1134         Объявляет — const float FracY = static_cast<float>(LandscapeLocal.Y - LY);
1135         Записывает в LerpedData.Ratio значение bFullCopy ? 1.0f : FMath::Lerp( FMath::Lerp(GizmoPreData[0].Ratio, GizmoPreData[1].Ratio, FracX), FMath::Lerp(GizmoPreData[2].Ratio, GizmoPreData[3].Ratio, FracX), FracY )
1142         Записывает в LerpedData.Data значение FMath::Lerp( FMath::Lerp(GizmoPreData[0].Data, GizmoPreData[1].Data, FracX), FMath::Lerp(GizmoPreData[2].Data, GizmoPreData[3].Data, FracX), FracY )
1148         Если (!bDidCopy && LerpedData.Ratio > 0.0f)
1150           Записывает в bDidCopy значение true
1153         Если (LerpedData.Ratio > 0.0f)
1156           Если (bApplyToAll)
1158             Если (i >= 0)
1160               Вызывает LayerInfoSet.Add(LandscapeInfo->Layers[i].LayerInfoObj)
1163           Иначе
1165             Если (EdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Weightmap)
1167               Вызывает LayerInfoSet.Add(EdMode->CurrentToolTarget.LayerInfo.Get())
1171           Объявляет — FGizmoSelectData* GizmoSelectData = Gizmo->SelectedData.Find(FIntPoint(X, Y));
1172           Если (GizmoSelectData)
1174             Если (bApplyToAll)
1176               Если (i < 0)
1178                 Записывает в GizmoSelectData->HeightData значение LerpedData.Data
1180               Иначе
1182                 Вызывает GizmoSelectData->WeightDataMap.Add(LandscapeInfo->Layers[i].LayerInfoObj, LerpedData.Data)
1185             Иначе
1187               Если (EdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Heightmap)
1189                 Записывает в GizmoSelectData->HeightData значение LerpedData.Data
1191               Иначе
1193                 Вызывает GizmoSelectData->WeightDataMap.Add(EdMode->CurrentToolTarget.LayerInfo.Get(), LerpedData.Data)
1197           Иначе
1199             Объявляет — FGizmoSelectData NewData;
1200             Записывает в NewData.Ratio значение LerpedData.Ratio
1201             Если (bApplyToAll)
1203               Если (i < 0)
1205                 Записывает в NewData.HeightData значение LerpedData.Data
1207               Иначе
1209                 Вызывает NewData.WeightDataMap.Add(LandscapeInfo->Layers[i].LayerInfoObj, LerpedData.Data)
1212             Иначе
1214               Если (EdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Heightmap)
1216                 Записывает в NewData.HeightData значение LerpedData.Data
1218               Иначе
1220                 Вызывает NewData.WeightDataMap.Add(EdMode->CurrentToolTarget.LayerInfo.Get(), LerpedData.Data)
1223             Вызывает Gizmo->SelectedData.Add(FIntPoint(X, Y), NewData)
1231   Если (bDidCopy)
1233     Если (!bApplyToAll)
1235       Если (EdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Heightmap)
1237         Записывает в Gizmo->DataType значение ELandscapeGizmoType(Gizmo->DataType | LGT_Height)
1239       Иначе
1241         Записывает в Gizmo->DataType значение ELandscapeGizmoType(Gizmo->DataType | LGT_Weight)
1244     Иначе
1246       Если (LayerNum > 0)
1248         Записывает в Gizmo->DataType значение ELandscapeGizmoType(Gizmo->DataType | LGT_Height)
1249         Записывает в Gizmo->DataType значение ELandscapeGizmoType(Gizmo->DataType | LGT_Weight)
1251       Иначе
1253         Записывает в Gizmo->DataType значение ELandscapeGizmoType(Gizmo->DataType | LGT_Height)
1257     Вызывает Gizmo->SampleData(SizeX, SizeY)
1260     Перебор — for (ULandscapeLayerInfoObject* LayerInfo : LayerInfoSet)
1262       Вызывает Gizmo->LayerInfos.Add(LayerInfo)
1276   Вызывает Gizmo->ExportToClipboard()
1278   Вызывает GEngine->BroadcastLevelActorListChanged()
```

<a id="sym-1049411"></a>

## FLandscapeToolCopy::FLandscapeToolCopy

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1294 · function

```
FLandscapeToolCopy::FLandscapeToolCopy(FEdModeLandscape * InEdMode)
```

AST · строки 1294–1298

```
1295 Инициализирует — : Super(InEdMode) , BackupCurrentBrush(nullptr)
1297 Пустое тело функции.
```

<a id="sym-1049412"></a>

## FLandscapeToolCopy::GetToolName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1300 · function

```
const TCHAR * FLandscapeToolCopy::GetToolName() const
```

Возвращает результат TEXT с аргументами "Copy". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1300–1300

```
1300 Возвращает TEXT("Copy")
```

<a id="sym-1049413"></a>

## FLandscapeToolCopy::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1301 · function

```
FText FLandscapeToolCopy::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Copy", "Copy". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1301–1301

```
1301 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Copy", "Copy")
```

<a id="sym-1049414"></a>

## FLandscapeToolCopy::GetDisplayMessage

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1302 · function

```
FText FLandscapeToolCopy::GetDisplayMessage() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Copy_Message", "Copy and Paste allows you to copy terrain data from one area of your Landscape to another.  Use the select tool  in conjunction with the Copy gizmo to further refine your selection.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1302–1302

```
1302 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Copy_Message", "Copy and Paste allows you to copy terrain data from one area of your Landscape to another.  Use the select tool  in conjunction with the Copy gizmo to further refine your selection.")
```

<a id="sym-1049415"></a>

## FLandscapeToolCopy::SetEditRenderType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1305 · function

```
void FLandscapeToolCopy::SetEditRenderType()
```

AST · строки 1305–1309

```
1307 Записывает в GLandscapeEditRenderMode значение ELandscapeEditRenderMode::Gizmo | (GLandscapeEditRenderMode & ELandscapeEditRenderMode::BitMaskForMask)
1308 Обновляет GLandscapeEditRenderMode операцией |= с (this->EdMode && this->EdMode->CurrentToolTarget.LandscapeInfo.IsValid() && this->EdMode->CurrentToolTarget.LandscapeInfo->SelectedRegion.Num()) ? ELandscapeEditRenderMode::SelectRegion : ELandscapeEditRenderMode::SelectComponent
```

<a id="sym-1049416"></a>

## FLandscapeToolCopy::GetSupportedTargetType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1311 · function

```
ELandscapeToolTargetType FLandscapeToolCopy::GetSupportedTargetType() const
```

AST · строки 1311–1314

```
1313 Возвращает ToolTarget::TargetType
```

<a id="sym-1049417"></a>

## FLandscapeToolCopy::BeginTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1316 · function

```
bool FLandscapeToolCopy::BeginTool(FEditorViewportClient * ViewportClient,const FLandscapeToolTarget & InTarget,const FVector & InHitLocation)
```

AST · строки 1316–1326

```
1318 Вызывает this->EdMode->GizmoBrush->Tick(ViewportClient, 0.1f)
1322 Записывает в BackupCurrentBrush значение this->EdMode->CurrentBrush
1323 Записывает в this->EdMode->CurrentBrush значение this->EdMode->GizmoBrush
1325 Возвращает Super::BeginTool(ViewportClient, InTarget, InHitLocation)
```

<a id="sym-1049418"></a>

## FLandscapeToolCopy::EndTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1328 · function

```
void FLandscapeToolCopy::EndTool(FEditorViewportClient * ViewportClient)
```

AST · строки 1328–1333

```
1330 Вызывает Super::EndTool(ViewportClient)
1332 Записывает в this->EdMode->CurrentBrush значение BackupCurrentBrush
```

<a id="sym-1049419"></a>

## FLandscapeToolStrokePaste::FLandscapeToolStrokePaste

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1352 · function

```
FLandscapeToolStrokePaste::FLandscapeToolStrokePaste(FEdModeLandscape * InEdMode,FEditorViewportClient * InViewportClient,const FLandscapeToolTarget & InTarget)
```

AST · строки 1352–1359

```
1353 Инициализирует — : Super(InEdMode, InViewportClient, InTarget) , Cache(InTarget.LandscapeInfo.Get(), nullptr) // this won't work for weightmaps (we need to pass the targeted target layers), but this tool is currently not implemented for that case , HeightCache(InTarget.LandscapeInfo.Get()) , WeightCache(InTarget.LandscapeInfo.Get())
1358 Операция — static_assert(ToolTarget::TargetType == ELandscapeToolTargetType::Heightmap, "This tool is currently only implemented for FHeightmapToolTarget as of now");
```

<a id="sym-1049420"></a>

## FLandscapeToolStrokePaste::Apply

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1361 · function

```
void FLandscapeToolStrokePaste::Apply(FEditorViewportClient * ViewportClient,FLandscapeBrush * Brush,const ULandscapeEditorObject * UISettings,const TArray<FLandscapeToolInteractorPosition> & InteractorPositions)
```

AST · строки 1361–1618

```
1363 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLandscapeToolStrokePaste_Apply)
1366 Объявляет — ALandscapeGizmoActiveActor* Gizmo = EdMode->UISettings->CurrentGizmoActor.Get();
1368 Если (LandscapeInfo && Gizmo && Gizmo->GetRootComponent())
1370   Если (Gizmo->SelectedData.Num() == 0)
1372     Завершает вызов без значения
1377   Перебор — for (ULandscapeLayerInfoObject* LayerInfo : Gizmo->LayerInfos)
1379     Объявляет — int32 LayerInfoIndex = LandscapeInfo->GetLayerInfoIndex(LayerInfo);
1380     Если (LayerInfoIndex == INDEX_NONE)
1382       Записывает в LayerInfoIndex значение LandscapeInfo->GetLayerInfoIndex(LayerInfo->GetLayerName())
1383       Если (LayerInfoIndex != INDEX_NONE)
1385         Объявляет — FLandscapeInfoLayerSettings& LayerSettings = LandscapeInfo->Layers[LayerInfoIndex];
1387         Если (LayerSettings.LayerInfoObj == nullptr)
1389           Записывает в LayerSettings.Owner значение LandscapeInfo->GetLandscapeProxy()
1390           Записывает в LayerSettings.LayerInfoObj значение LayerInfo
1396   Записывает в Gizmo->TargetLandscapeInfo значение LandscapeInfo
1397   Объявляет — float ScaleXY = static_cast<float>(LandscapeInfo->DrawScale.X);
1402   Объявляет — FLandscapeBrushData BrushInfo = Brush->ApplyBrush(InteractorPositions);
1403   Если (!BrushInfo)
1405     Завершает вызов без значения
1408   Объявляет — int32 X1, Y1, X2, Y2;
1409   Вызывает BrushInfo.GetInclusiveBounds(X1, Y1, X2, Y2)
1412   Объявляет — float Pressure = (ViewportClient && ViewportClient->Viewport->IsPenActive()) ? ViewportClient->Viewport->GetTabletPressure() : 1.0f;
1415   Обновляет X1 операцией -= с 1
1416   Обновляет Y1 операцией -= с 1
1417   Обновляет X2 операцией += с 1
1418   Обновляет Y2 операцией += с 1
1420   Объявляет — const bool bApplyToAll = EdMode->UISettings->bApplyToAllTargets;
1421   Объявляет — const int32 LayerNum = Gizmo->LayerInfos.Num() > 0 ? LandscapeInfo->Layers.Num() : 0;
1423   Объявляет — TArray<uint16> HeightData;
1424   Объявляет — TArray<uint8> WeightDatas;
1425   Объявляет — TArray<ValueType> Data;
1427   Если (bApplyToAll)
1429     Если (!HeightCache.CacheData(X1, Y1, X2, Y2))
1431       Завершает вызов без значения
1433     Вызывает HeightCache.GetCachedData(X1, Y1, X2, Y2, HeightData)
1435     Если (LayerNum > 0)
1437       Объявляет — const bool bHasWeightCache = WeightCache.CacheData(X1, Y1, X2, Y2);
1438       Вызывает check(bHasWeightCache)
1439       Вызывает WeightCache.GetCachedData(X1, Y1, X2, Y2, WeightDatas, LayerNum)
1442   Иначе
1444     Если (!Cache.CacheData(X1, Y1, X2, Y2))
1446       Завершает вызов без значения
1448     Вызывает Cache.GetCachedData(X1, Y1, X2, Y2, Data)
1451   Объявляет — const float Width = Gizmo->GetWidth();
1452   Объявляет — const float Height = Gizmo->GetHeight();
1454   Объявляет — const float W = Gizmo->GetWidth() / (2 * ScaleXY);
1455   Объявляет — const float H = Gizmo->GetHeight() / (2 * ScaleXY);
1457   Объявляет — const FVector GizmoScale3D = Gizmo->GetRootComponent()->GetRelativeScale3D();
1458   Объявляет — const float SignX = GizmoScale3D.X > 0.0f ? 1.0f : -1.0f;
1459   Объявляет — const float SignY = GizmoScale3D.Y > 0.0f ? 1.0f : -1.0f;
1461   Объявляет — const float ScaleX = Gizmo->CachedWidth / Width * ScaleXY / Gizmo->CachedScaleXY;
1462   Объявляет — const float ScaleY = Gizmo->CachedHeight / Height * ScaleXY / Gizmo->CachedScaleXY;
1464   Объявляет — FMatrix WToL = LandscapeInfo->GetLandscapeProxy()->LandscapeActorToWorld().ToMatrixWithScale().InverseFast();
1466   Объявляет — FVector BaseLocation = WToL.TransformPosition(Gizmo->GetActorLocation());
1468   Объявляет — FMatrix LandscapeToGizmoLocal = (FTranslationMatrix(FVector((-W + 0.5)*SignX, (-H + 0.5)*SignY, 0)) * FScaleRotationTranslationMatrix(FVector(SignX, SignY, 1.0f), FRotator(0, Gizmo->GetActorRotation().Yaw, 0), FVector(BaseLocation.X, BaseLocation.Y, 0))).InverseFast();
1471   Цикл — for (int32 Y = BrushInfo.GetBounds().Min.Y; Y < BrushInfo.GetBounds().Max.Y; Y++)
1473     Объявляет — const float* BrushScanline = BrushInfo.GetDataPtr(FIntPoint(0, Y));
1475     Цикл — for (int32 X = BrushInfo.GetBounds().Min.X; X < BrushInfo.GetBounds().Max.X; X++)
1477       Объявляет — const float BrushValue = BrushScanline[X];
1479       Если (BrushValue > 0.0f)
1484         Объявляет — int32 index = (X - X1) + (Y - Y1)*(1 + X2 - X1);
1485         Объявляет — float PaintAmount = (Brush->GetBrushType() == ELandscapeBrushType::Gizmo) ? BrushValue : BrushValue * EdMode->UISettings->GetCurrentToolStrength() * Pressure;
1487         Объявляет — FVector GizmoLocal = LandscapeToGizmoLocal.TransformPosition(FVector(X, Y, 0));
1488         Обновляет GizmoLocal.X операцией *= с ScaleX * SignX
1489         Обновляет GizmoLocal.Y операцией *= с ScaleY * SignY
1491         Объявляет — const int32 LX = FMath::FloorToInt32(GizmoLocal.X);
1492         Объявляет — const int32 LY = FMath::FloorToInt32(GizmoLocal.Y);
1494         Объявляет — const float FracX = static_cast<float>(GizmoLocal.X - LX);
1495         Объявляет — const float FracY = static_cast<float>(GizmoLocal.Y - LY);
1497         Объявляет — FGizmoSelectData* Data00 = Gizmo->SelectedData.Find(FIntPoint(LX, LY));
1498         Объявляет — FGizmoSelectData* Data10 = Gizmo->SelectedData.Find(FIntPoint(LX + 1, LY));
1499         Объявляет — FGizmoSelectData* Data01 = Gizmo->SelectedData.Find(FIntPoint(LX, LY + 1));
1500         Объявляет — FGizmoSelectData* Data11 = Gizmo->SelectedData.Find(FIntPoint(LX + 1, LY + 1));
1502         Цикл — for (int32 i = -1; (!bApplyToAll && i < 0) || i < LayerNum; ++i)
1504           Если ((bApplyToAll && (i < 0)) || (!bApplyToAll && EdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Heightmap))
1506             Объявляет — float OriginalValue;
1507             Если (bApplyToAll)
1509               Записывает в OriginalValue значение HeightData[index]
1511             Иначе
1513               Записывает в OriginalValue значение Data[index]
1516             Объявляет — float Value = LandscapeDataAccess::GetLocalHeight(static_cast<uint16>(OriginalValue));
1518             Объявляет — float DestValue = FLandscapeHeightCache::ClampValue( LandscapeDataAccess::GetTexHeight( FMath::Lerp( FMath::Lerp(Data00 ? FMath::Lerp(Value, Gizmo->GetLandscapeHeight(Data00->HeightData), Data00->Ratio) : Value, Data10 ? FMath::Lerp(Value, Gizmo->GetLandscapeHeight(Data10->HeightData), Data10->Ratio) : Value, FracX), FMath::Lerp(Data01 ? FMath::Lerp(Value, Gizmo->GetLandscapeHeight(Data01->HeightData), Data01->Ratio) : Value, Data11 ? FMath::Lerp(Value, Gizmo->GetLandscapeHeight(Data11->HeightData), Data11->Ratio) : Value, FracX), FracY )) );
1529             Выбор ветви — switch (EdMode->UISettings->PasteMode)
1531               Ветка ELandscapeToolPasteMode::Raise
1532                 Записывает в PaintAmount значение OriginalValue < DestValue ? PaintAmount : 0.0f
1533                 Выходит из ближайшего цикла или switch — break;
1534               Ветка ELandscapeToolPasteMode::Lower
1535                 Записывает в PaintAmount значение OriginalValue > DestValue ? PaintAmount : 0.0f
1536                 Выходит из ближайшего цикла или switch — break;
1537               Ветка default
1538                 Выходит из ближайшего цикла или switch — break;
1541             Если (bApplyToAll)
1543               Записывает в HeightData[index] значение static_cast<uint16>(FMath::Lerp(OriginalValue, DestValue, PaintAmount))
1545             Иначе
1547               Записывает в Data[index] значение static_cast<uint16>(FMath::Lerp(OriginalValue, DestValue, PaintAmount))
1550           Иначе
1552             Объявляет — ULandscapeLayerInfoObject* LayerInfo;
1553             Объявляет — float OriginalValue;
1554             Если (bApplyToAll)
1556               Записывает в LayerInfo значение LandscapeInfo->Layers[i].LayerInfoObj
1557               Записывает в OriginalValue значение WeightDatas[index*LayerNum + i]
1559             Иначе
1561               Записывает в LayerInfo значение EdMode->CurrentToolTarget.LayerInfo.Get()
1562               Записывает в OriginalValue значение Data[index]
1565             Объявляет — float DestValue = FLandscapeAlphaCache::ClampValue(static_cast<int32>( FMath::Lerp( FMath::Lerp(Data00 ? FMath::Lerp(OriginalValue, Data00->WeightDataMap.FindRef(LayerInfo), Data00->Ratio) : OriginalValue, Data10 ? FMath::Lerp(OriginalValue, Data10->WeightDataMap.FindRef(LayerInfo), Data10->Ratio) : OriginalValue, FracX), FMath::Lerp(Data01 ? FMath::Lerp(OriginalValue, Data01->WeightDataMap.FindRef(LayerInfo), Data01->Ratio) : OriginalValue, Data11 ? FMath::Lerp(OriginalValue, Data11->WeightDataMap.FindRef(LayerInfo), Data11->Ratio) : OriginalValue, FracX), FracY )));
1574             Если (bApplyToAll)
1576               Записывает в WeightDatas[index*LayerNum + i] значение static_cast<uint8>(FMath::Lerp(OriginalValue, DestValue, PaintAmount))
1578             Иначе
1580               Записывает в Data[index] значение static_cast<ValueType>(FMath::Lerp(OriginalValue, DestValue, PaintAmount))
1588   Перебор — for (ULandscapeLayerInfoObject* LayerInfo : Gizmo->LayerInfos)
1590     Если (LandscapeInfo->GetLayerInfoIndex(LayerInfo) != INDEX_NONE)
1592       Вызывает WeightCache.AddDirtyLayer(LayerInfo)
1596   Если (bApplyToAll)
1598     Вызывает HeightCache.SetCachedData(X1, Y1, X2, Y2, HeightData)
1599     Вызывает HeightCache.Flush()
1600     Если (WeightDatas.Num())
1603       Вызывает WeightCache.SetCachedData(X1, Y1, X2, Y2, WeightDatas, LayerNum, ELandscapeLayerPaintingRestriction::None)
1605     Вызывает WeightCache.Flush()
1607   Иначе
1609     Вызывает Cache.SetCachedData(X1, Y1, X2, Y2, Data)
1610     Вызывает Cache.Flush()
1614   Вызывает LandscapeInfo->DirtyRuntimeVirtualTextureForLandscapeArea(X1, Y1, X2, Y2)
1616   Вызывает GEngine->BroadcastLevelActorListChanged()
```

<a id="sym-1049421"></a>

## FLandscapeToolPaste::FLandscapeToolPaste

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1632 · function

```
FLandscapeToolPaste::FLandscapeToolPaste(FEdModeLandscape * InEdMode)
```

AST · строки 1632–1637

```
1633 Инициализирует — : Super(InEdMode) , bUseGizmoRegion(false) , BackupCurrentBrush(nullptr)
1636 Пустое тело функции.
```

<a id="sym-1049422"></a>

## FLandscapeToolPaste::GetToolName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1639 · function

```
const TCHAR * FLandscapeToolPaste::GetToolName() const
```

Возвращает результат TEXT с аргументами "Paste". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1639–1639

```
1639 Возвращает TEXT("Paste")
```

<a id="sym-1049423"></a>

## FLandscapeToolPaste::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1640 · function

```
FText FLandscapeToolPaste::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Region", "Region Copy/Paste". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1640–1640

```
1640 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Region", "Region Copy/Paste")
```

<a id="sym-1049424"></a>

## FLandscapeToolPaste::GetDisplayMessage

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1641 · function

```
FText FLandscapeToolPaste::GetDisplayMessage() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Region_Message", "Copy and Paste allows you to copy terrain data from one area of your Landscape to another.  Use the select tool  in conjunction with the Copy gizmo to further refine your selection.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1641–1641

```
1641 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Region_Message", "Copy and Paste allows you to copy terrain data from one area of your Landscape to another.  Use the select tool  in conjunction with the Copy gizmo to further refine your selection.")
```

<a id="sym-1049425"></a>

## FLandscapeToolPaste::SetEditRenderType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1643 · function

```
void FLandscapeToolPaste::SetEditRenderType()
```

AST · строки 1643–1647

```
1645 Записывает в GLandscapeEditRenderMode значение ELandscapeEditRenderMode::Gizmo | (GLandscapeEditRenderMode & ELandscapeEditRenderMode::BitMaskForMask)
1646 Обновляет GLandscapeEditRenderMode операцией |= с (this->EdMode && this->EdMode->CurrentToolTarget.LandscapeInfo.IsValid() && this->EdMode->CurrentToolTarget.LandscapeInfo->SelectedRegion.Num()) ? ELandscapeEditRenderMode::SelectRegion : ELandscapeEditRenderMode::SelectComponent
```

<a id="sym-1049426"></a>

## FLandscapeToolPaste::SetGizmoMode

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1649 · function

```
void FLandscapeToolPaste::SetGizmoMode(bool InbUseGizmoRegion)
```

Выполняет присваивание bUseGizmoRegion из InbUseGizmoRegion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1649–1652

```
1651 Записывает в bUseGizmoRegion значение InbUseGizmoRegion
```

<a id="sym-1049427"></a>

## FLandscapeToolPaste::GetSupportedTargetType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1654 · function

```
ELandscapeToolTargetType FLandscapeToolPaste::GetSupportedTargetType() const
```

AST · строки 1654–1657

```
1656 Возвращает ToolTarget::TargetType
```

<a id="sym-1049428"></a>

## FLandscapeToolPaste::GetBeginToolContentUpdateFlag

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1659 · function

```
ELandscapeLayerUpdateMode FLandscapeToolPaste::GetBeginToolContentUpdateFlag() const
```

AST · строки 1659–1659

```
1659 Возвращает ELandscapeLayerUpdateMode::Update_All_Editing
```

<a id="sym-1049429"></a>

## FLandscapeToolPaste::GetTickToolContentUpdateFlag

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1661 · function

```
ELandscapeLayerUpdateMode FLandscapeToolPaste::GetTickToolContentUpdateFlag() const
```

Возвращает результат GetBeginToolContentUpdateFlag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1661–1661

```
1661 Возвращает GetBeginToolContentUpdateFlag()
```

<a id="sym-1049430"></a>

## FLandscapeToolPaste::GetEndToolContentUpdateFlag

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1663 · function

```
ELandscapeLayerUpdateMode FLandscapeToolPaste::GetEndToolContentUpdateFlag() const
```

AST · строки 1663–1663

```
1663 Возвращает ELandscapeLayerUpdateMode::Update_All
```

<a id="sym-1049431"></a>

## FLandscapeToolPaste::BeginTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1665 · function

```
bool FLandscapeToolPaste::BeginTool(FEditorViewportClient * ViewportClient,const FLandscapeToolTarget & InTarget,const FVector & InHitLocation)
```

AST · строки 1665–1678

```
1667 Вызывает this->EdMode->GizmoBrush->Tick(ViewportClient, 0.1f)
1671 Записывает в BackupCurrentBrush значение this->EdMode->CurrentBrush
1672 Если (bUseGizmoRegion)
1674   Записывает в this->EdMode->CurrentBrush значение this->EdMode->GizmoBrush
1677 Возвращает Super::BeginTool(ViewportClient, InTarget, InHitLocation)
```

<a id="sym-1049432"></a>

## FLandscapeToolPaste::EndTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1680 · function

```
void FLandscapeToolPaste::EndTool(FEditorViewportClient * ViewportClient)
```

AST · строки 1680–1689

```
1682 Вызывает Super::EndTool(ViewportClient)
1684 Если (bUseGizmoRegion)
1686   Записывает в this->EdMode->CurrentBrush значение BackupCurrentBrush
1688 Вызывает check(this->EdMode->CurrentBrush == BackupCurrentBrush)
```

<a id="sym-1049433"></a>

## FLandscapeToolPaste::MouseMove

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1691 · function

```
bool FLandscapeToolPaste::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

AST · строки 1691–1699

```
1693 Если (bUseGizmoRegion)
1695   Возвращает true
1698 Возвращает FLandscapeToolBase<FLandscapeToolStrokePaste<ToolTarget>>::MouseMove(ViewportClient, Viewport, x, y)
```

<a id="sym-1049434"></a>

## FLandscapeToolPaste::GetTargetLayerActionType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1701 · function

```
ELandscapeTargetLayerActionType FLandscapeToolPaste::GetTargetLayerActionType(const ULandscapeLayerInfoObject * InLayerInfo,bool bInIsModifierPressed,bool bInIsAlternateModifierPressed) const
```

AST · строки 1701–1728

```
1703 Объявляет — ALandscapeGizmoActiveActor* Gizmo = this->EdMode->UISettings->CurrentGizmoActor.Get();
1705 Если (this->EdMode->CurrentToolTarget.LandscapeInfo.IsValid() && Gizmo && Gizmo->GetRootComponent())
1707   Если (Gizmo->SelectedData.Num() == 0)
1709     Объявляет — const bool bApplyToAll = this->EdMode->UISettings->bApplyToAllTargets;
1710     Если (this->EdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Heightmap)
1712       Возвращает ELandscapeTargetLayerActionType::Normal
1714     Иначе
1714       Если (bApplyToAll)
1717         Возвращает Gizmo->LayerInfos.Contains(InLayerInfo) ? ELandscapeTargetLayerActionType::Normal : ELandscapeTargetLayerActionType::None
1719       Иначе
1722         Вызывает checkNoEntry()
1727 Возвращает ELandscapeTargetLayerActionType::None
```

<a id="sym-1049435"></a>

## FLandscapeToolCopyPaste::FLandscapeToolCopyPaste

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1742 · function

```
FLandscapeToolCopyPaste::FLandscapeToolCopyPaste(FEdModeLandscape * InEdMode)
```

AST · строки 1742–1746

```
1743 Инициализирует — : FLandscapeToolPaste<ToolTarget>(InEdMode) , CopyTool(InEdMode)
1745 Пустое тело функции.
```

<a id="sym-1049436"></a>

## FLandscapeToolCopyPaste::GetToolName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1749 · function

```
const TCHAR * FLandscapeToolCopyPaste::GetToolName() const
```

Возвращает результат TEXT с аргументами "CopyPaste". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1749–1749

```
1749 Возвращает TEXT("CopyPaste")
```

<a id="sym-1049437"></a>

## FLandscapeToolCopyPaste::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1750 · function

```
FText FLandscapeToolCopyPaste::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Region", "Region Copy/Paste". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1750–1750

```
1750 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Region", "Region Copy/Paste")
```

<a id="sym-1049438"></a>

## FLandscapeToolCopyPaste::GetDisplayMessage

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1751 · function

```
FText FLandscapeToolCopyPaste::GetDisplayMessage() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Region_Message", "Copy and Paste allows you to copy terrain data from one area of your Landscape to another.  Use the select tool  in conjunction with the Copy gizmo to further refine your selection.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1751–1751

```
1751 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Region_Message", "Copy and Paste allows you to copy terrain data from one area of your Landscape to another.  Use the select tool  in conjunction with the Copy gizmo to further refine your selection.")
```

<a id="sym-1049439"></a>

## FLandscapeToolCopyPaste::EnterTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1753 · function

```
void FLandscapeToolCopyPaste::EnterTool()
```

AST · строки 1753–1763

```
1756 Объявляет — ALandscapeGizmoActiveActor* Gizmo = this->EdMode->UISettings->CurrentGizmoActor.Get();
1757 Если (Gizmo)
1759   Записывает в Gizmo->bFollowTerrainHeight значение false
1760   Вызывает GEditor->SelectNone(false, true)
1761   Вызывает GEditor->SelectActor(Gizmo, true, true, true)
```

<a id="sym-1049440"></a>

## FLandscapeToolCopyPaste::ExitTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1765 · function

```
void FLandscapeToolCopyPaste::ExitTool()
```

AST · строки 1765–1771

```
1767 Если (ALandscapeGizmoActiveActor* Gizmo = this->EdMode->UISettings->CurrentGizmoActor.Get())
1769   Записывает в Gizmo->bFollowTerrainHeight значение true
```

<a id="sym-1049441"></a>

## FLandscapeToolCopyPaste::Copy

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1774 · function

```
void FLandscapeToolCopyPaste::Copy()
```

AST · строки 1774–1778

```
1776 Вызывает CopyTool.BeginTool(nullptr, this->EdMode->CurrentToolTarget, FVector::ZeroVector)
1777 Вызывает CopyTool.EndTool(nullptr)
```

<a id="sym-1049442"></a>

## FLandscapeToolCopyPaste::Paste

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1780 · function

```
void FLandscapeToolCopyPaste::Paste()
```

AST · строки 1780–1786

```
1782 Вызывает this->SetGizmoMode(true)
1783 Вызывает this->BeginTool(nullptr, this->EdMode->CurrentToolTarget, FVector::ZeroVector)
1784 Вызывает this->EndTool(nullptr)
1785 Вызывает this->SetGizmoMode(false)
```

<a id="sym-1049443"></a>

## FEdModeLandscape::CopyDataToGizmo

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1792 · function

```
void FEdModeLandscape::CopyDataToGizmo()
```

AST · строки 1792–1804

```
1795 Если (CopyPasteTool /*&& CopyPasteTool == CurrentTool*/)
1797   Вызывает CopyPasteTool->Copy()
1799 Если (UISettings->CurrentGizmoActor.IsValid())
1801   Вызывает GEditor->SelectNone(false, true)
1802   Вызывает GEditor->SelectActor(UISettings->CurrentGizmoActor.Get(), true, true, true)
```

<a id="sym-1049444"></a>

## FEdModeLandscape::PasteDataFromGizmo

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1806 · function

```
void FEdModeLandscape::PasteDataFromGizmo()
```

AST · строки 1806–1818

```
1809 Если (CopyPasteTool /*&& CopyPasteTool == CurrentTool*/)
1811   Вызывает CopyPasteTool->Paste()
1813 Если (UISettings->CurrentGizmoActor.IsValid())
1815   Вызывает GEditor->SelectNone(false, true)
1816   Вызывает GEditor->SelectActor(UISettings->CurrentGizmoActor.Get(), true, true, true)
```

<a id="sym-1049445"></a>

## HNewLandscapeGrabHandleProxy::DECLARE_HIT_PROXY

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1842 · prototype

```
HNewLandscapeGrabHandleProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1049446"></a>

## HNewLandscapeGrabHandleProxy::HNewLandscapeGrabHandleProxy

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1846 · function

```
HNewLandscapeGrabHandleProxy::HNewLandscapeGrabHandleProxy(ELandscapeEdge::Type InEdge)
```

AST · строки 1846–1850

```
1846 Инициализирует — : HHitProxy(HPP_Wireframe), Edge(InEdge)
1849 Пустое тело функции.
```

<a id="sym-1049447"></a>

## HNewLandscapeGrabHandleProxy::GetMouseCursor

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1852 · function

```
EMouseCursor::Type HNewLandscapeGrabHandleProxy::GetMouseCursor()
```

AST · строки 1852–1871

```
1854 Выбор ветви — switch (Edge)
1856   Ветка ELandscapeEdge::X_Negative
1857   Ветка ELandscapeEdge::X_Positive
1858     Возвращает EMouseCursor::ResizeLeftRight
1859   Ветка ELandscapeEdge::Y_Negative
1860   Ветка ELandscapeEdge::Y_Positive
1861     Возвращает EMouseCursor::ResizeUpDown
1862   Ветка ELandscapeEdge::X_Negative_Y_Negative
1863   Ветка ELandscapeEdge::X_Positive_Y_Positive
1864     Возвращает EMouseCursor::ResizeSouthEast
1865   Ветка ELandscapeEdge::X_Negative_Y_Positive
1866   Ветка ELandscapeEdge::X_Positive_Y_Negative
1867     Возвращает EMouseCursor::ResizeSouthWest
1870 Возвращает EMouseCursor::SlashedCircle
```

<a id="sym-1049448"></a>

## FLandscapeToolNewLandscape::FLandscapeToolNewLandscape

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1887 · function

```
FLandscapeToolNewLandscape::FLandscapeToolNewLandscape(FEdModeLandscape * InEdMode)
```

AST · строки 1887–1894

```
1888 Инициализирует — : FLandscapeTool() , EdMode(InEdMode) , NewLandscapePreviewMode(ENewLandscapePreviewMode::NewLandscape) , DraggingEdge(ELandscapeEdge::None) , DraggingEdge_Remainder(0.0f)
1893 Пустое тело функции.
```

<a id="sym-1049449"></a>

## FLandscapeToolNewLandscape::AffectsEditLayers

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1895 · function

```
bool FLandscapeToolNewLandscape::AffectsEditLayers() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1895–1895

```
1895 Возвращает false
```

<a id="sym-1049450"></a>

## FLandscapeToolNewLandscape::GetToolName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1896 · function

```
const TCHAR * FLandscapeToolNewLandscape::GetToolName() const
```

Возвращает результат TEXT с аргументами "NewLandscape". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1896–1896

```
1896 Возвращает TEXT("NewLandscape")
```

<a id="sym-1049451"></a>

## FLandscapeToolNewLandscape::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1897 · function

```
FText FLandscapeToolNewLandscape::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_NewLandscape", "New Landscape". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1897–1897

```
1897 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_NewLandscape", "New Landscape")
```

<a id="sym-1049452"></a>

## FLandscapeToolNewLandscape::GetDisplayMessage

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1898 · function

```
FText FLandscapeToolNewLandscape::GetDisplayMessage() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_NewLandscape_Message", "Create or import a new heightmap.  Assign a material and configure the components.  When you are ready to create your new Landscape, press the Create button in the lower-right corner of this panel. ". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1898–1898

```
1898 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_NewLandscape_Message", "Create or import a new heightmap.  Assign a material and configure the components.  When you are ready to create your new Landscape, press the Create button in the lower-right corner of this panel. ")
```

<a id="sym-1049453"></a>

## FLandscapeToolNewLandscape::SetEditRenderType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1900 · function

```
void FLandscapeToolNewLandscape::SetEditRenderType()
```

AST · строки 1900–1900

```
1900 Записывает в GLandscapeEditRenderMode значение ELandscapeEditRenderMode::None | (GLandscapeEditRenderMode & ELandscapeEditRenderMode::BitMaskForMask)
```

<a id="sym-1049454"></a>

## FLandscapeToolNewLandscape::SupportsMask

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1901 · function

```
bool FLandscapeToolNewLandscape::SupportsMask() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1901–1901

```
1901 Возвращает false
```

<a id="sym-1049455"></a>

## FLandscapeToolNewLandscape::EnterTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1903 · function

```
void FLandscapeToolNewLandscape::EnterTool()
```

AST · строки 1903–1909

```
1905 Записывает в DraggingEdge значение ELandscapeEdge::None
1906 Записывает в DraggingEdge_Remainder значение 0.0f
1907 Записывает в EdMode->NewLandscapePreviewMode значение NewLandscapePreviewMode
1908 Вызывает EdMode->UISettings->RefreshImports()
```

<a id="sym-1049456"></a>

## FLandscapeToolNewLandscape::ExitTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1911 · function

```
void FLandscapeToolNewLandscape::ExitTool()
```

AST · строки 1911–1916

```
1913 Записывает в NewLandscapePreviewMode значение EdMode->NewLandscapePreviewMode
1914 Записывает в EdMode->NewLandscapePreviewMode значение ENewLandscapePreviewMode::None
1915 Вызывает EdMode->UISettings->ClearImportLandscapeData()
```

<a id="sym-1049457"></a>

## FLandscapeToolNewLandscape::BeginTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1918 · function

```
bool FLandscapeToolNewLandscape::BeginTool(FEditorViewportClient * ViewportClient,const FLandscapeToolTarget & Target,const FVector & InHitLocation)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1918–1922

```
1921 Возвращает false
```

<a id="sym-1049458"></a>

## FLandscapeToolNewLandscape::EndTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1924 · function

```
void FLandscapeToolNewLandscape::EndTool(FEditorViewportClient * ViewportClient)
```

AST · строки 1924–1927

```
1925 Пустое тело функции.
```

<a id="sym-1049459"></a>

## FLandscapeToolNewLandscape::MouseMove

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1929 · function

```
bool FLandscapeToolNewLandscape::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1929–1933

```
1932 Возвращает false
```

<a id="sym-1049460"></a>

## FLandscapeToolNewLandscape::InputKey

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1935 · function

```
bool FLandscapeToolNewLandscape::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

AST · строки 1935–1971

```
1937 Если (Key == EKeys::LeftMouseButton)
1940   Если (Event == IE_Pressed && !IsAltDown(Viewport))
1943     Объявляет — int32 HitX = Viewport->GetMouseX();
1944     Объявляет — int32 HitY = Viewport->GetMouseY();
1945     Объявляет — HHitProxy* HitProxy = Viewport->GetHitProxy(HitX, HitY);
1946     Если (HitProxy)
1948       Если (HitProxy->IsA(HNewLandscapeGrabHandleProxy::StaticGetType()))
1950         Объявляет — HNewLandscapeGrabHandleProxy* EdgeProxy = (HNewLandscapeGrabHandleProxy*)HitProxy;
1951         Записывает в DraggingEdge значение EdgeProxy->Edge
1952         Записывает в DraggingEdge_Remainder значение 0
1954         Возвращает true
1958   Иначе
1958     Если (Event == IE_Released)
1960       Если (DraggingEdge)
1962         Записывает в DraggingEdge значение ELandscapeEdge::None
1963         Записывает в DraggingEdge_Remainder значение 0
1965         Возвращает true
1970 Возвращает false
```

<a id="sym-1049461"></a>

## FLandscapeToolNewLandscape::InputDelta

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1973 · function

```
bool FLandscapeToolNewLandscape::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

AST · строки 1973–2045

```
1975 Объявляет — ULandscapeEditorObject* UISettings = EdMode->UISettings;
1976 Если (InViewportClient->GetCurrentWidgetAxis() != EAxisList::None)
1978   Объявляет — FVector DeltaScale = InScale;
1979   Записывает в DeltaScale.X значение DeltaScale.Y = (FMath::Abs(InScale.X) > FMath::Abs(InScale.Y)) ? InScale.X : InScale.Y
1981   Вызывает UISettings->Modify()
1982   Обновляет UISettings->NewLandscape_Location операцией += с InDrag
1983   Обновляет UISettings->NewLandscape_Rotation операцией += с InRot
1984   Обновляет UISettings->NewLandscape_Scale операцией += с DeltaScale
1986   Возвращает true
1988 Иначе
1988   Если (DraggingEdge != ELandscapeEdge::None)
1990     Объявляет — FVector HitLocation;
1991     Вызывает EdMode->LandscapePlaneTrace(InViewportClient, FPlane(UISettings->NewLandscape_Location, FVector(0, 0, 1)), HitLocation)
1993     Объявляет — FTransform Transform(UISettings->NewLandscape_Rotation, UISettings->NewLandscape_Location, UISettings->NewLandscape_Scale * UISettings->NewLandscape_QuadsPerSection * UISettings->NewLandscape_SectionsPerComponent);
1994     Записывает в HitLocation значение Transform.InverseTransformPosition(HitLocation)
1996     Вызывает UISettings->Modify()
1998     Объявляет — auto DragEdge = [&UISettings, &HitLocation, &Transform](const ELandscapeEdge::Type Edge) { int32& ComponentCount = Edge == ELandscapeEdge::X_Negative || Edge == ELandscapeEdge::X_Positive ? UISettings->NewLandscape_ComponentCount.X : UISettings->NewLandscape_ComponentCount.Y; const float Hit = static_cast<float>(Edge == ELandscapeEdge::X_Negative || Edge == ELandscapeEdge::X_Positive ? HitLocation.X : HitLocation.Y); const float PosOrNeg = Edge == ELandscapeEdge::X_Negative || Edge == ELandscapeEdge::Y_Negative ? -1.0f : 1.0f; const FVector XOrY = Edge == ELandscapeEdge::X_Negative || Edge == ELandscapeEdge::X_Positive ? FVector(1, 0, 0) : FVector(0, 1, 0); const int32 InitialComponentCount = ComponentCount; const int32 Delta = FMath::RoundToInt(Hit - PosOrNeg * static_cast<float>(InitialComponentCount) / 2.0f); ComponentCount = static_cast<int32>(InitialComponentCount + PosOrNeg * Delta); UISettings->NewLandscape_ClampSize(); const float ActualDelta = static_cast<float>(ComponentCount - InitialComponentCount) / 2.0f; UISettings->NewLandscape_Location += PosOrNeg * XOrY * Transform.TransformVector(FVector(ActualDelta, ActualDelta, 0)); };
2013     Если (DraggingEdge == ELandscapeEdge::X_Negative || DraggingEdge == ELandscapeEdge::X_Negative_Y_Negative || DraggingEdge == ELandscapeEdge::X_Negative_Y_Positive)
2017       Вызывает DragEdge(ELandscapeEdge::X_Negative)
2020     Если (DraggingEdge == ELandscapeEdge::X_Positive || DraggingEdge == ELandscapeEdge::X_Positive_Y_Negative || DraggingEdge == ELandscapeEdge::X_Positive_Y_Positive)
2024       Вызывает DragEdge(ELandscapeEdge::X_Positive)
2027     Если (DraggingEdge == ELandscapeEdge::Y_Negative || DraggingEdge == ELandscapeEdge::X_Negative_Y_Negative || DraggingEdge == ELandscapeEdge::X_Positive_Y_Negative)
2031       Вызывает DragEdge(ELandscapeEdge::Y_Negative)
2034     Если (DraggingEdge == ELandscapeEdge::Y_Positive || DraggingEdge == ELandscapeEdge::X_Negative_Y_Positive || DraggingEdge == ELandscapeEdge::X_Positive_Y_Positive)
2038       Вызывает DragEdge(ELandscapeEdge::Y_Positive)
2041     Возвращает true
2044 Возвращает false
```

<a id="sym-1049462"></a>

## FLandscapeToolNewLandscape::InputDelta::__anon70549cf40102

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 1999 · function

```
FLandscapeToolNewLandscape::InputDelta::__anon70549cf40102(const ELandscapeEdge::Type Edge)
```

Лямбда AST · строки 1999–2011

```
1998 Захват лямбды — [&UISettings, &HitLocation, &Transform]
2000 Объявляет — int32& ComponentCount = Edge == ELandscapeEdge::X_Negative || Edge == ELandscapeEdge::X_Positive ? UISettings->NewLandscape_ComponentCount.X : UISettings->NewLandscape_ComponentCount.Y;
2001 Объявляет — const float Hit = static_cast<float>(Edge == ELandscapeEdge::X_Negative || Edge == ELandscapeEdge::X_Positive ? HitLocation.X : HitLocation.Y);
2002 Объявляет — const float PosOrNeg = Edge == ELandscapeEdge::X_Negative || Edge == ELandscapeEdge::Y_Negative ? -1.0f : 1.0f;
2003 Объявляет — const FVector XOrY = Edge == ELandscapeEdge::X_Negative || Edge == ELandscapeEdge::X_Positive ? FVector(1, 0, 0) : FVector(0, 1, 0);
2005 Объявляет — const int32 InitialComponentCount = ComponentCount;
2006 Объявляет — const int32 Delta = FMath::RoundToInt(Hit - PosOrNeg * static_cast<float>(InitialComponentCount) / 2.0f);
2007 Записывает в ComponentCount значение static_cast<int32>(InitialComponentCount + PosOrNeg * Delta)
2008 Вызывает UISettings->NewLandscape_ClampSize()
2009 Объявляет — const float ActualDelta = static_cast<float>(ComponentCount - InitialComponentCount) / 2.0f;
2010 Обновляет UISettings->NewLandscape_Location операцией += с PosOrNeg * XOrY * Transform.TransformVector(FVector(ActualDelta, ActualDelta, 0))
```

<a id="sym-1049463"></a>

## FLandscapeToolNewLandscape::Render

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2047 · function

```
void FLandscapeToolNewLandscape::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 2047–2319

```
2049 Если (EdMode->NewLandscapePreviewMode != ENewLandscapePreviewMode::None)
2051   Объявляет — static constexpr float CornerSize = 0.33f;
2052   Объявляет — static constexpr FLinearColor CornerColor(1.0f, 0.5f, 0.0f);
2053   Объявляет — static constexpr FLinearColor EdgeColor(1.0f, 1.0f, 0.0f);
2054   Объявляет — static constexpr FLinearColor ComponentBorderColor(0.0f, 0.85f, 0.0f);
2055   Объявляет — static constexpr FLinearColor SectionBorderColor(0.0f, 0.4f, 0.0f);
2056   Объявляет — static constexpr FLinearColor InnerColor(0.0f, 0.25f, 0.0f);
2058   Объявляет — const ELevelViewportType ViewportType = ((FEditorViewportClient*)Viewport->GetClient())->ViewportType;
2060   Объявляет — const int32 ComponentCountX = EdMode->UISettings->NewLandscape_ComponentCount.X;
2061   Объявляет — const int32 ComponentCountY = EdMode->UISettings->NewLandscape_ComponentCount.Y;
2062   Объявляет — const int32 QuadsPerComponent = EdMode->UISettings->NewLandscape_SectionsPerComponent * EdMode->UISettings->NewLandscape_QuadsPerSection;
2063   Объявляет — const float ComponentSize = static_cast<float>(QuadsPerComponent);
2064   Объявляет — const int32 GridSize = EdMode->UISettings->WorldPartitionGridSize;
2065   Объявляет — const FVector Offset = EdMode->UISettings->NewLandscape_Location + FTransform(EdMode->UISettings->NewLandscape_Rotation, FVector::ZeroVector, EdMode->UISettings->NewLandscape_Scale).TransformVector(FVector(-ComponentCountX * ComponentSize / 2, -ComponentCountY * ComponentSize / 2, 0));
2066   Объявляет — const FTransform Transform = FTransform(EdMode->UISettings->NewLandscape_Rotation, Offset, EdMode->UISettings->NewLandscape_Scale);
2068   Операция — using LineCoords = TTuple<FVector, FVector>;
2070   Объявляет — auto DrawLine = [&PDI, &Transform](const LineCoords& AB, const FLinearColor& Color, const uint8 DepthPriorityGroup) { PDI->DrawLine(Transform.TransformPosition(AB.Get<0>()), Transform.TransformPosition(AB.Get<1>()), Color, DepthPriorityGroup); };
2075   Объявляет — auto DrawLineBorder = [&PDI, &DrawLine](const ELandscapeEdge::Type Edge, const LineCoords& AB, const FLinearColor& Color) { PDI->SetHitProxy(new HNewLandscapeGrabHandleProxy(Edge)); DrawLine(AB, Color, SDPG_Foreground); };
2081   Если (EdMode->NewLandscapePreviewMode == ENewLandscapePreviewMode::ImportLandscape)
2083     Объявляет — auto GetColor = [&](int32 ComponentIndex) { if (EdMode->IsGridBased() && (ComponentIndex % GridSize == 0)) { return EdgeColor; } return ComponentBorderColor; };
2092     Объявляет — const TArray<uint16>& ImportHeights = EdMode->UISettings->GetImportLandscapeData();
2093     Если (ImportHeights.Num() != 0)
2095       Объявляет — const int32 NumLinesForeground = ComponentCountX * ComponentCountY * 2 + ComponentCountX + ComponentCountY + 8;
2096       Вызывает PDI->AddReserveLines(SDPG_Foreground, NumLinesForeground)
2098       Объявляет — const int32 SizeX = ComponentCountX * QuadsPerComponent + 1;
2099       Объявляет — const int32 SizeY = ComponentCountY * QuadsPerComponent + 1;
2100       Объявляет — const int32 ImportSizeX = EdMode->UISettings->ImportLandscape_Width;
2101       Объявляет — const int32 ImportSizeY = EdMode->UISettings->ImportLandscape_Height;
2102       Объявляет — const int32 OffsetX = (SizeX - ImportSizeX) / 2;
2103       Объявляет — const int32 OffsetY = (SizeY - ImportSizeY) / 2;
2106       Объявляет — auto LineX = [QuadsPerComponent, ImportSizeX, ImportSizeY, &ImportHeights, OffsetX, OffsetY](int32 X, int32 Y) { X *= QuadsPerComponent; const int32 Y0 = Y * QuadsPerComponent; const int32 Y1 = (Y + 1) * QuadsPerComponent; const int32 ImportX = FMath::Clamp<int32>(X - OffsetX, 0, ImportSizeX - 1); const int32 ImportY0 = FMath::Clamp<int32>(Y0 - OffsetY, 0, ImportSizeY - 1); const int32 ImportY1 = FMath::Clamp<int32>(Y1 - OffsetY, 0, ImportSizeY - 1); const float Z0 = LandscapeDataAccess::GetLocalHeight(ImportHeights[ImportX + ImportY0 * ImportSizeX]); const float Z1 = LandscapeDataAccess::GetLocalHeight(ImportHeights[ImportX + ImportY1 * ImportSizeX]); return LineCoords{FVector(X, Y0, Z0), FVector(X, Y1, Z1)}; };
2120       Объявляет — auto LineY = [QuadsPerComponent, ImportSizeX, ImportSizeY, &ImportHeights, OffsetX, OffsetY](int32 X, int32 Y) { Y *= QuadsPerComponent; const int32 X0 = X * QuadsPerComponent; const int32 X1 = (X + 1) * QuadsPerComponent; const int32 ImportY = FMath::Clamp<int32>(Y - OffsetY, 0, ImportSizeY - 1); const int32 ImportX0 = FMath::Clamp<int32>(X0 - OffsetX, 0, ImportSizeX - 1); const int32 ImportX1 = FMath::Clamp<int32>(X1 - OffsetX, 0, ImportSizeX - 1); const float Z0 = LandscapeDataAccess::GetLocalHeight(ImportHeights[ImportX0 + ImportY * ImportSizeX]); const float Z1 = LandscapeDataAccess::GetLocalHeight(ImportHeights[ImportX1 + ImportY * ImportSizeX]); return LineCoords{FVector(X0, Y, Z0), FVector(X1, Y, Z1)}; };
2134       Объявляет — auto DrawBorderX = [&PDI, ComponentCountY, &DrawLine, &DrawLineBorder, &LineX]( const int32 X, ELandscapeEdge::Type FirstCornerEdge, ELandscapeEdge::Type BorderEdge, ELandscapeEdge::Type LastCornerEdge) { const LineCoords FirstComponent = LineX(X, 0); const LineCoords LastComponent = LineX(X, ComponentCountY - 1); const FVector FirstCornerEnd = FirstComponent.Get<0>() + CornerSize * (FirstComponent.Get<1>() - FirstComponent.Get<0>()); const FVector LastCornerBegin = LastComponent.Get<1>() - CornerSize * (LastComponent.Get<1>() - LastComponent.Get<0>()); DrawLineBorder(FirstCornerEdge, {FirstComponent.Get<0>(), FirstCornerEnd}, CornerColor); PDI->SetHitProxy(new HNewLandscapeGrabHandleProxy(BorderEdge)); if (ComponentCountY == 1) { DrawLine({FirstCornerEnd, LastCornerBegin}, EdgeColor, SDPG_Foreground); } else { DrawLine({FirstCornerEnd, FirstComponent.Get<1>()}, EdgeColor, SDPG_Foreground); for (int32 Y = 1; Y < ComponentCountY - 1; ++Y) { DrawLine(LineX(X, Y), EdgeColor, SDPG_Foreground); } DrawLine({LastComponent.Get<0>(), LastCornerBegin}, EdgeColor, SDPG_Foreground); } DrawLineBorder(LastCornerEdge, {LastCornerBegin, LastComponent.Get<1>()}, CornerColor); };
2161       Объявляет — auto DrawBorderY = [&PDI, ComponentCountX, &DrawLine, &DrawLineBorder, &LineY]( const int32 Y, ELandscapeEdge::Type FirstCornerEdge, ELandscapeEdge::Type BorderEdge, ELandscapeEdge::Type LastCornerEdge) { const LineCoords FirstComponent = LineY(0, Y); const LineCoords LastComponent = LineY(ComponentCountX - 1, Y); const FVector FirstCornerEnd = FirstComponent.Get<0>() + CornerSize * (FirstComponent.Get<1>() - FirstComponent.Get<0>()); const FVector LastCornerBegin = LastComponent.Get<1>() - CornerSize * (LastComponent.Get<1>() - LastComponent.Get<0>()); DrawLineBorder(FirstCornerEdge, {FirstComponent.Get<0>(), FirstCornerEnd}, CornerColor); PDI->SetHitProxy(new HNewLandscapeGrabHandleProxy(BorderEdge)); if (ComponentCountX == 1) { DrawLine({FirstCornerEnd, LastCornerBegin}, EdgeColor, SDPG_Foreground); } else { DrawLine({FirstCornerEnd, FirstComponent.Get<1>()}, EdgeColor, SDPG_Foreground); for (int32 X = 1; X < ComponentCountX - 1; ++X) { DrawLine(LineY(X, Y), EdgeColor, SDPG_Foreground); } DrawLine({LastComponent.Get<0>(), LastCornerBegin}, EdgeColor, SDPG_Foreground); } DrawLineBorder(LastCornerEdge, {LastCornerBegin, LastComponent.Get<1>()}, CornerColor); };
2188       Вызывает DrawBorderX(0, ELandscapeEdge::X_Negative_Y_Negative, ELandscapeEdge::X_Negative, ELandscapeEdge::X_Negative_Y_Positive)
2191       Вызывает DrawBorderX(ComponentCountX, ELandscapeEdge::X_Positive_Y_Negative, ELandscapeEdge::X_Positive, ELandscapeEdge::X_Positive_Y_Positive)
2194       Вызывает DrawBorderY(0, ELandscapeEdge::X_Negative_Y_Negative, ELandscapeEdge::Y_Negative, ELandscapeEdge::X_Positive_Y_Negative)
2197       Вызывает DrawBorderY(ComponentCountY, ELandscapeEdge::X_Negative_Y_Positive, ELandscapeEdge::Y_Positive, ELandscapeEdge::X_Positive_Y_Positive)
2200       Вызывает PDI->SetHitProxy(nullptr)
2203       Цикл — for (int32 X = 1; X < ComponentCountX; ++X)
2205         Объявляет — const FLinearColor Color = GetColor(X);
2206         Цикл — for (int32 Y = 0; Y < ComponentCountY; ++Y)
2208           Вызывает DrawLine(LineX(X, Y), Color, SDPG_Foreground)
2213       Цикл — for (int32 Y = 1; Y < ComponentCountY; ++Y)
2215         Объявляет — const FLinearColor Color = GetColor(Y);
2216         Цикл — for (int32 X = 0; X < ComponentCountX; ++X)
2218           Вызывает DrawLine(LineY(X, Y), Color, SDPG_Foreground)
2223   Иначе
2225     Объявляет — auto GetColor = [&](int32 QuadIndex) { if (EdMode->IsGridBased() && (QuadIndex % (GridSize * QuadsPerComponent) == 0)) { return EdgeColor; } if (QuadIndex % QuadsPerComponent == 0) { return ComponentBorderColor; } if (QuadIndex % EdMode->UISettings->NewLandscape_QuadsPerSection == 0) { return SectionBorderColor; } return InnerColor; };
2242     Если (ViewportType == LVT_Perspective || ViewportType == LVT_OrthoXY || ViewportType == LVT_OrthoNegativeXY)
2244       Объявляет — const int32 NumLines = ComponentCountX * QuadsPerComponent + 1 + ComponentCountY * QuadsPerComponent + 1;
2245       Объявляет — const int32 NumLinesForeground = ComponentCountX + 1 + ComponentCountY + 1;
2246       Объявляет — const int32 NumLinesWorld = NumLines - NumLinesForeground;
2247       Объявляет — constexpr int32 NumLinesForegroundCorners = 8;
2249       Вызывает PDI->AddReserveLines(SDPG_Foreground, NumLinesForeground + NumLinesForegroundCorners)
2250       Вызывает PDI->AddReserveLines(SDPG_World, NumLinesWorld)
2253       Объявляет — auto DrawBorderX = [ComponentSize, ComponentCountY, &DrawLineBorder]( const int32 X, ELandscapeEdge::Type FirstCornerEdge, ELandscapeEdge::Type BorderEdge, ELandscapeEdge::Type LastCornerEdge) { DrawLineBorder(FirstCornerEdge, {FVector(X, 0, 0), FVector(X, CornerSize * ComponentSize, 0)}, CornerColor); DrawLineBorder(BorderEdge, {FVector(X, CornerSize * ComponentSize, 0), FVector(X, (ComponentCountY - CornerSize) * ComponentSize, 0)}, EdgeColor); DrawLineBorder(LastCornerEdge, {FVector(X, (ComponentCountY - CornerSize) * ComponentSize, 0), FVector(X, ComponentCountY * ComponentSize, 0)}, CornerColor); };
2262       Объявляет — auto DrawBorderY = [ComponentSize, ComponentCountX, &DrawLineBorder]( const int32 Y, ELandscapeEdge::Type FirstCornerEdge, ELandscapeEdge::Type BorderEdge, ELandscapeEdge::Type LastCornerEdge) { DrawLineBorder(FirstCornerEdge, {FVector(0, Y, 0), FVector(CornerSize * ComponentSize, Y, 0)}, CornerColor); DrawLineBorder(BorderEdge, {FVector(CornerSize * ComponentSize, Y, 0), FVector((ComponentCountX - CornerSize) * ComponentSize, Y, 0)}, EdgeColor); DrawLineBorder(LastCornerEdge, {FVector((ComponentCountX - CornerSize) * ComponentSize, Y, 0), FVector(ComponentCountX * ComponentSize, Y, 0)}, CornerColor); };
2271       Вызывает DrawBorderX(0, ELandscapeEdge::X_Negative_Y_Negative, ELandscapeEdge::X_Negative, ELandscapeEdge::X_Negative_Y_Positive)
2274       Вызывает DrawBorderX(ComponentCountX * QuadsPerComponent, ELandscapeEdge::X_Positive_Y_Negative, ELandscapeEdge::X_Positive, ELandscapeEdge::X_Positive_Y_Positive)
2277       Вызывает DrawBorderY(0, ELandscapeEdge::X_Negative_Y_Negative, ELandscapeEdge::Y_Negative, ELandscapeEdge::X_Positive_Y_Negative)
2280       Вызывает DrawBorderY(ComponentCountY * QuadsPerComponent, ELandscapeEdge::X_Negative_Y_Positive, ELandscapeEdge::Y_Positive, ELandscapeEdge::X_Positive_Y_Positive)
2283       Вызывает PDI->SetHitProxy(nullptr)
2286       Цикл — for (int32 X = 1; X < ComponentCountX * QuadsPerComponent; ++X)
2288         Объявляет — const FLinearColor CurrentColor = GetColor(X);
2289         Объявляет — const uint8 DepthPriority = static_cast<uint8>(CurrentColor == InnerColor ? SDPG_World : SDPG_Foreground);
2290         Вызывает DrawLine({FVector(X, 0, 0), FVector(X, ComponentCountY * ComponentSize, 0)}, CurrentColor, DepthPriority)
2294       Цикл — for (int32 Y = 1; Y < ComponentCountY * QuadsPerComponent; ++Y)
2296         Объявляет — const FLinearColor CurrentColor = GetColor(Y);
2297         Объявляет — const uint8 DepthPriority = static_cast<uint8>(CurrentColor == InnerColor ? SDPG_World : SDPG_Foreground);
2298         Вызывает DrawLine({FVector(0, Y, 0), FVector(ComponentCountX * ComponentSize, Y, 0)}, CurrentColor, DepthPriority)
2301     Иначе
2305       Если (ViewportType == LVT_OrthoXZ || ViewportType == LVT_OrthoNegativeXZ)
2307         Вызывает DrawLine({FVector(0, 0, 0), FVector(ComponentCountX * ComponentSize, 0, 0)}, EdgeColor, SDPG_World)
2308         Вызывает DrawLine({FVector(0, ComponentCountY * QuadsPerComponent, 0), FVector(ComponentCountX * ComponentSize, ComponentCountY * QuadsPerComponent, 0)}, EdgeColor, SDPG_World)
2311       Если (ViewportType == LVT_OrthoYZ || ViewportType == LVT_OrthoNegativeYZ)
2313         Вызывает DrawLine({FVector(0, 0, 0), FVector(0, ComponentCountY * ComponentSize, 0)}, EdgeColor, SDPG_World)
2314         Вызывает DrawLine({FVector(ComponentCountX * QuadsPerComponent, 0, 0), FVector(ComponentCountX * QuadsPerComponent, ComponentCountY * ComponentSize, 0)}, EdgeColor, SDPG_World)
```

<a id="sym-1049464"></a>

## FLandscapeToolNewLandscape::Render::__anon70549cf40202

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2071 · function

```
FLandscapeToolNewLandscape::Render::__anon70549cf40202(const LineCoords& AB, const FLinearColor& Color, const uint8 DepthPriorityGroup)
```

Лямбда AST · строки 2071–2073

```
2070 Захват лямбды — [&PDI, &Transform]
2072 Вызывает PDI->DrawLine(Transform.TransformPosition(AB.Get<0>()), Transform.TransformPosition(AB.Get<1>()), Color, DepthPriorityGroup)
```

<a id="sym-1049465"></a>

## FLandscapeToolNewLandscape::Render::__anon70549cf40302

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2076 · function

```
FLandscapeToolNewLandscape::Render::__anon70549cf40302(const ELandscapeEdge::Type Edge, const LineCoords& AB, const FLinearColor& Color)
```

Лямбда AST · строки 2076–2079

```
2075 Захват лямбды — [&PDI, &DrawLine]
2077 Вызывает PDI->SetHitProxy(new HNewLandscapeGrabHandleProxy(Edge))
2078 Вызывает DrawLine(AB, Color, SDPG_Foreground)
```

<a id="sym-1049466"></a>

## FLandscapeToolNewLandscape::Render::__anon70549cf40402

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2084 · function

```
FLandscapeToolNewLandscape::Render::__anon70549cf40402(int32 ComponentIndex)
```

Лямбда AST · строки 2084–2090

```
2083 Захват лямбды — [&]
2085 Если (EdMode->IsGridBased() && (ComponentIndex % GridSize == 0))
2087   Возвращает EdgeColor
2089 Возвращает ComponentBorderColor
```

<a id="sym-1049467"></a>

## FLandscapeToolNewLandscape::Render::__anon70549cf40502

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2107 · function

```
FLandscapeToolNewLandscape::Render::__anon70549cf40502(int32 X, int32 Y)
```

Лямбда AST · строки 2107–2117

```
2106 Захват лямбды — [QuadsPerComponent, ImportSizeX, ImportSizeY, &ImportHeights, OffsetX, OffsetY]
2108 Обновляет X операцией *= с QuadsPerComponent
2109 Объявляет — const int32 Y0 = Y * QuadsPerComponent;
2110 Объявляет — const int32 Y1 = (Y + 1) * QuadsPerComponent;
2111 Объявляет — const int32 ImportX = FMath::Clamp<int32>(X - OffsetX, 0, ImportSizeX - 1);
2112 Объявляет — const int32 ImportY0 = FMath::Clamp<int32>(Y0 - OffsetY, 0, ImportSizeY - 1);
2113 Объявляет — const int32 ImportY1 = FMath::Clamp<int32>(Y1 - OffsetY, 0, ImportSizeY - 1);
2114 Объявляет — const float Z0 = LandscapeDataAccess::GetLocalHeight(ImportHeights[ImportX + ImportY0 * ImportSizeX]);
2115 Объявляет — const float Z1 = LandscapeDataAccess::GetLocalHeight(ImportHeights[ImportX + ImportY1 * ImportSizeX]);
2116 Возвращает LineCoords{FVector(X, Y0, Z0), FVector(X, Y1, Z1)}
```

<a id="sym-1049468"></a>

## FLandscapeToolNewLandscape::Render::__anon70549cf40602

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2121 · function

```
FLandscapeToolNewLandscape::Render::__anon70549cf40602(int32 X, int32 Y)
```

Лямбда AST · строки 2121–2131

```
2120 Захват лямбды — [QuadsPerComponent, ImportSizeX, ImportSizeY, &ImportHeights, OffsetX, OffsetY]
2122 Обновляет Y операцией *= с QuadsPerComponent
2123 Объявляет — const int32 X0 = X * QuadsPerComponent;
2124 Объявляет — const int32 X1 = (X + 1) * QuadsPerComponent;
2125 Объявляет — const int32 ImportY = FMath::Clamp<int32>(Y - OffsetY, 0, ImportSizeY - 1);
2126 Объявляет — const int32 ImportX0 = FMath::Clamp<int32>(X0 - OffsetX, 0, ImportSizeX - 1);
2127 Объявляет — const int32 ImportX1 = FMath::Clamp<int32>(X1 - OffsetX, 0, ImportSizeX - 1);
2128 Объявляет — const float Z0 = LandscapeDataAccess::GetLocalHeight(ImportHeights[ImportX0 + ImportY * ImportSizeX]);
2129 Объявляет — const float Z1 = LandscapeDataAccess::GetLocalHeight(ImportHeights[ImportX1 + ImportY * ImportSizeX]);
2130 Возвращает LineCoords{FVector(X0, Y, Z0), FVector(X1, Y, Z1)}
```

<a id="sym-1049469"></a>

## FLandscapeToolNewLandscape::Render::__anon70549cf40702

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2136 · function

```
FLandscapeToolNewLandscape::Render::__anon70549cf40702( const int32 X, ELandscapeEdge::Type FirstCornerEdge, ELandscapeEdge::Type BorderEdge, ELandscapeEdge::Type LastCornerEdge)
```

Лямбда AST · строки 2136–2158

```
2134 Захват лямбды — [&PDI, ComponentCountY, &DrawLine, &DrawLineBorder, &LineX]
2137 Объявляет — const LineCoords FirstComponent = LineX(X, 0);
2138 Объявляет — const LineCoords LastComponent = LineX(X, ComponentCountY - 1);
2139 Объявляет — const FVector FirstCornerEnd = FirstComponent.Get<0>() + CornerSize * (FirstComponent.Get<1>() - FirstComponent.Get<0>());
2140 Объявляет — const FVector LastCornerBegin = LastComponent.Get<1>() - CornerSize * (LastComponent.Get<1>() - LastComponent.Get<0>());
2142 Вызывает DrawLineBorder(FirstCornerEdge, {FirstComponent.Get<0>(), FirstCornerEnd}, CornerColor)
2143 Вызывает PDI->SetHitProxy(new HNewLandscapeGrabHandleProxy(BorderEdge))
2144 Если (ComponentCountY == 1)
2146   Вызывает DrawLine({FirstCornerEnd, LastCornerBegin}, EdgeColor, SDPG_Foreground)
2148 Иначе
2150   Вызывает DrawLine({FirstCornerEnd, FirstComponent.Get<1>()}, EdgeColor, SDPG_Foreground)
2151   Цикл — for (int32 Y = 1; Y < ComponentCountY - 1; ++Y)
2153     Вызывает DrawLine(LineX(X, Y), EdgeColor, SDPG_Foreground)
2155   Вызывает DrawLine({LastComponent.Get<0>(), LastCornerBegin}, EdgeColor, SDPG_Foreground)
2157 Вызывает DrawLineBorder(LastCornerEdge, {LastCornerBegin, LastComponent.Get<1>()}, CornerColor)
```

<a id="sym-1049470"></a>

## FLandscapeToolNewLandscape::Render::__anon70549cf40802

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2163 · function

```
FLandscapeToolNewLandscape::Render::__anon70549cf40802( const int32 Y, ELandscapeEdge::Type FirstCornerEdge, ELandscapeEdge::Type BorderEdge, ELandscapeEdge::Type LastCornerEdge)
```

Лямбда AST · строки 2163–2185

```
2161 Захват лямбды — [&PDI, ComponentCountX, &DrawLine, &DrawLineBorder, &LineY]
2164 Объявляет — const LineCoords FirstComponent = LineY(0, Y);
2165 Объявляет — const LineCoords LastComponent = LineY(ComponentCountX - 1, Y);
2166 Объявляет — const FVector FirstCornerEnd = FirstComponent.Get<0>() + CornerSize * (FirstComponent.Get<1>() - FirstComponent.Get<0>());
2167 Объявляет — const FVector LastCornerBegin = LastComponent.Get<1>() - CornerSize * (LastComponent.Get<1>() - LastComponent.Get<0>());
2169 Вызывает DrawLineBorder(FirstCornerEdge, {FirstComponent.Get<0>(), FirstCornerEnd}, CornerColor)
2170 Вызывает PDI->SetHitProxy(new HNewLandscapeGrabHandleProxy(BorderEdge))
2171 Если (ComponentCountX == 1)
2173   Вызывает DrawLine({FirstCornerEnd, LastCornerBegin}, EdgeColor, SDPG_Foreground)
2175 Иначе
2177   Вызывает DrawLine({FirstCornerEnd, FirstComponent.Get<1>()}, EdgeColor, SDPG_Foreground)
2178   Цикл — for (int32 X = 1; X < ComponentCountX - 1; ++X)
2180     Вызывает DrawLine(LineY(X, Y), EdgeColor, SDPG_Foreground)
2182   Вызывает DrawLine({LastComponent.Get<0>(), LastCornerBegin}, EdgeColor, SDPG_Foreground)
2184 Вызывает DrawLineBorder(LastCornerEdge, {LastCornerBegin, LastComponent.Get<1>()}, CornerColor)
```

<a id="sym-1049471"></a>

## FLandscapeToolNewLandscape::Render::__anon70549cf40902

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2226 · function

```
FLandscapeToolNewLandscape::Render::__anon70549cf40902(int32 QuadIndex)
```

Лямбда AST · строки 2226–2240

```
2225 Захват лямбды — [&]
2227 Если (EdMode->IsGridBased() && (QuadIndex % (GridSize * QuadsPerComponent) == 0))
2229   Возвращает EdgeColor
2231 Если (QuadIndex % QuadsPerComponent == 0)
2233   Возвращает ComponentBorderColor
2235 Если (QuadIndex % EdMode->UISettings->NewLandscape_QuadsPerSection == 0)
2237   Возвращает SectionBorderColor
2239 Возвращает InnerColor
```

<a id="sym-1049472"></a>

## FLandscapeToolNewLandscape::Render::__anon70549cf40a02

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2255 · function

```
FLandscapeToolNewLandscape::Render::__anon70549cf40a02( const int32 X, ELandscapeEdge::Type FirstCornerEdge, ELandscapeEdge::Type BorderEdge, ELandscapeEdge::Type LastCornerEdge)
```

Лямбда AST · строки 2255–2259

```
2253 Захват лямбды — [ComponentSize, ComponentCountY, &DrawLineBorder]
2256 Вызывает DrawLineBorder(FirstCornerEdge, {FVector(X, 0, 0), FVector(X, CornerSize * ComponentSize, 0)}, CornerColor)
2257 Вызывает DrawLineBorder(BorderEdge, {FVector(X, CornerSize * ComponentSize, 0), FVector(X, (ComponentCountY - CornerSize) * ComponentSize, 0)}, EdgeColor)
2258 Вызывает DrawLineBorder(LastCornerEdge, {FVector(X, (ComponentCountY - CornerSize) * ComponentSize, 0), FVector(X, ComponentCountY * ComponentSize, 0)}, CornerColor)
```

<a id="sym-1049473"></a>

## FLandscapeToolNewLandscape::Render::__anon70549cf40b02

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2264 · function

```
FLandscapeToolNewLandscape::Render::__anon70549cf40b02( const int32 Y, ELandscapeEdge::Type FirstCornerEdge, ELandscapeEdge::Type BorderEdge, ELandscapeEdge::Type LastCornerEdge)
```

Лямбда AST · строки 2264–2268

```
2262 Захват лямбды — [ComponentSize, ComponentCountX, &DrawLineBorder]
2265 Вызывает DrawLineBorder(FirstCornerEdge, {FVector(0, Y, 0), FVector(CornerSize * ComponentSize, Y, 0)}, CornerColor)
2266 Вызывает DrawLineBorder(BorderEdge, {FVector(CornerSize * ComponentSize, Y, 0), FVector((ComponentCountX - CornerSize) * ComponentSize, Y, 0)}, EdgeColor)
2267 Вызывает DrawLineBorder(LastCornerEdge, {FVector((ComponentCountX - CornerSize) * ComponentSize, Y, 0), FVector(ComponentCountX * ComponentSize, Y, 0)}, CornerColor)
```

<a id="sym-1049474"></a>

## FLandscapeToolNewLandscape::GetToolActionResolutionDelta

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2321 · function

```
int32 FLandscapeToolNewLandscape::GetToolActionResolutionDelta() const
```

AST · строки 2321–2335

```
2323 Если (EdMode != nullptr)
2325   Объявляет — int32 NewLandscapeResolutionX = EdMode->GetNewLandscapeResolutionX();
2326   Объявляет — int32 NewLandscapeResolutionY = EdMode->GetNewLandscapeResolutionY();
2328   Записывает в NewLandscapeResolutionX значение (NewLandscapeResolutionX > 0) ? NewLandscapeResolutionX : 1
2329   Записывает в NewLandscapeResolutionY значение (NewLandscapeResolutionY > 0) ? NewLandscapeResolutionY : 1
2331   Возвращает NewLandscapeResolutionX * NewLandscapeResolutionY
2334 Возвращает 0
```

<a id="sym-1049475"></a>

## FLandscapeToolResizeLandscape::FLandscapeToolResizeLandscape

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2347 · function

```
FLandscapeToolResizeLandscape::FLandscapeToolResizeLandscape(FEdModeLandscape * InEdMode)
```

AST · строки 2347–2351

```
2348 Инициализирует — : FLandscapeTool() , EdMode(InEdMode)
2350 Пустое тело функции.
```

<a id="sym-1049476"></a>

## FLandscapeToolResizeLandscape::AffectsEditLayers

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2353 · function

```
bool FLandscapeToolResizeLandscape::AffectsEditLayers() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2353–2353

```
2353 Возвращает false
```

<a id="sym-1049477"></a>

## FLandscapeToolResizeLandscape::GetToolName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2354 · function

```
const TCHAR * FLandscapeToolResizeLandscape::GetToolName() const
```

Возвращает результат TEXT с аргументами "ResizeLandscape". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2354–2354

```
2354 Возвращает TEXT("ResizeLandscape")
```

<a id="sym-1049478"></a>

## FLandscapeToolResizeLandscape::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2355 · function

```
FText FLandscapeToolResizeLandscape::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "LandscapeMode_ResizeLandscape", "Change Landscape Component Size". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2355–2355

```
2355 Возвращает LOCTEXT("LandscapeMode_ResizeLandscape", "Change Landscape Component Size")
```

<a id="sym-1049479"></a>

## FLandscapeToolResizeLandscape::GetDisplayMessage

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2356 · function

```
FText FLandscapeToolResizeLandscape::GetDisplayMessage() const
```

Возвращает результат LOCTEXT с аргументами "LandscapeMode_ResizeLandscape_Message", "Change Landscape Component Size". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2356–2356

```
2356 Возвращает LOCTEXT("LandscapeMode_ResizeLandscape_Message", "Change Landscape Component Size")
```

<a id="sym-1049480"></a>

## FLandscapeToolResizeLandscape::SetEditRenderType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2358 · function

```
void FLandscapeToolResizeLandscape::SetEditRenderType()
```

AST · строки 2358–2358

```
2358 Записывает в GLandscapeEditRenderMode значение ELandscapeEditRenderMode::None | (GLandscapeEditRenderMode & ELandscapeEditRenderMode::BitMaskForMask)
```

<a id="sym-1049481"></a>

## FLandscapeToolResizeLandscape::SupportsMask

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2359 · function

```
bool FLandscapeToolResizeLandscape::SupportsMask() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2359–2359

```
2359 Возвращает false
```

<a id="sym-1049482"></a>

## FLandscapeToolResizeLandscape::EnterTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2361 · function

```
void FLandscapeToolResizeLandscape::EnterTool()
```

AST · строки 2361–2383

```
2363 Если (ULandscapeInfo* LandscapeInfo = EdMode->CurrentToolTarget.LandscapeInfo.Get())
2365   Объявляет — const int32 ComponentSizeQuads = LandscapeInfo->ComponentSizeQuads;
2366   Объявляет — int32 MinX, MinY, MaxX, MaxY;
2367   Если (EdMode->CurrentToolTarget.LandscapeInfo->GetLandscapeExtent(MinX, MinY, MaxX, MaxY))
2369     Записывает в EdMode->UISettings->ResizeLandscape_Original_ComponentCount.X значение (MaxX - MinX) / ComponentSizeQuads
2370     Записывает в EdMode->UISettings->ResizeLandscape_Original_ComponentCount.Y значение (MaxY - MinY) / ComponentSizeQuads
2371     Записывает в EdMode->UISettings->ResizeLandscape_ComponentCount значение EdMode->UISettings->ResizeLandscape_Original_ComponentCount
2373   Иначе
2375     Записывает в EdMode->UISettings->ResizeLandscape_Original_ComponentCount значение FIntPoint::ZeroValue
2376     Записывает в EdMode->UISettings->ResizeLandscape_ComponentCount значение FIntPoint::ZeroValue
2378   Записывает в EdMode->UISettings->ResizeLandscape_Original_QuadsPerSection значение EdMode->CurrentToolTarget.LandscapeInfo->SubsectionSizeQuads
2379   Записывает в EdMode->UISettings->ResizeLandscape_Original_SectionsPerComponent значение EdMode->CurrentToolTarget.LandscapeInfo->ComponentNumSubsections
2380   Записывает в EdMode->UISettings->ResizeLandscape_QuadsPerSection значение EdMode->UISettings->ResizeLandscape_Original_QuadsPerSection
2381   Записывает в EdMode->UISettings->ResizeLandscape_SectionsPerComponent значение EdMode->UISettings->ResizeLandscape_Original_SectionsPerComponent
```

<a id="sym-1049483"></a>

## FLandscapeToolResizeLandscape::ExitTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2385 · function

```
void FLandscapeToolResizeLandscape::ExitTool()
```

AST · строки 2385–2387

```
2386 Пустое тело функции.
```

<a id="sym-1049484"></a>

## FLandscapeToolResizeLandscape::BeginTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2389 · function

```
bool FLandscapeToolResizeLandscape::BeginTool(FEditorViewportClient * ViewportClient,const FLandscapeToolTarget & Target,const FVector & InHitLocation)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2389–2393

```
2392 Возвращает false
```

<a id="sym-1049485"></a>

## FLandscapeToolResizeLandscape::EndTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2395 · function

```
void FLandscapeToolResizeLandscape::EndTool(FEditorViewportClient * ViewportClient)
```

AST · строки 2395–2398

```
2396 Пустое тело функции.
```

<a id="sym-1049486"></a>

## FLandscapeToolResizeLandscape::MouseMove

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2400 · function

```
bool FLandscapeToolResizeLandscape::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2400–2404

```
2403 Возвращает false
```

<a id="sym-1049487"></a>

## FLandscapeToolImportExport::FLandscapeToolImportExport

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2414 · function

```
FLandscapeToolImportExport::FLandscapeToolImportExport(FEdModeLandscape * InEdMode)
```

AST · строки 2414–2418

```
2415 Инициализирует — : FLandscapeTool() , EdMode(InEdMode)
2417 Пустое тело функции.
```

<a id="sym-1049488"></a>

## FLandscapeToolImportExport::GetToolName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2420 · function

```
const TCHAR * FLandscapeToolImportExport::GetToolName() const
```

Возвращает результат TEXT с аргументами "ImportExport". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2420–2420

```
2420 Возвращает TEXT("ImportExport")
```

<a id="sym-1049489"></a>

## FLandscapeToolImportExport::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2421 · function

```
FText FLandscapeToolImportExport::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "LandscapeMode_ImportExport", "Import Export". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2421–2421

```
2421 Возвращает LOCTEXT("LandscapeMode_ImportExport", "Import Export")
```

<a id="sym-1049490"></a>

## FLandscapeToolImportExport::GetDisplayMessage

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2422 · function

```
FText FLandscapeToolImportExport::GetDisplayMessage() const
```

Возвращает результат LOCTEXT с аргументами "LandscapeMode_ImportExport_Message", "Import/Export Landscape Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2422–2422

```
2422 Возвращает LOCTEXT("LandscapeMode_ImportExport_Message", "Import/Export Landscape Data")
```

<a id="sym-1049491"></a>

## FLandscapeToolImportExport::UsesTransformWidget

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2424 · function

```
bool FLandscapeToolImportExport::UsesTransformWidget() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2424–2424

```
2424 Возвращает true
```

<a id="sym-1049492"></a>

## FLandscapeToolImportExport::SetEditRenderType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2425 · function

```
void FLandscapeToolImportExport::SetEditRenderType()
```

AST · строки 2425–2425

```
2425 Записывает в GLandscapeEditRenderMode значение ELandscapeEditRenderMode::SelectComponent | (GLandscapeEditRenderMode & ELandscapeEditRenderMode::BitMaskForMask)
```

<a id="sym-1049493"></a>

## FLandscapeToolImportExport::SupportsMask

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2426 · function

```
bool FLandscapeToolImportExport::SupportsMask() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2426–2426

```
2426 Возвращает false
```

<a id="sym-1049494"></a>

## FLandscapeToolImportExport::GetWidgetLocation

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2428 · function

```
FVector FLandscapeToolImportExport::GetWidgetLocation() const
```

AST · строки 2428–2439

```
2431 Если (EdMode->UISettings->ImportType != ELandscapeImportTransformType::Resample)
2433   Если (ALandscapeGizmoActiveActor* GizmoActor = EdMode->UISettings->CurrentGizmoActor.Get())
2435     Возвращает EdMode->UISettings->CurrentGizmoActor->GetActorLocation()
2438 Возвращает MinLocation
```

<a id="sym-1049495"></a>

## FLandscapeToolImportExport::GetWidgetRotation

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2441 · function

```
FMatrix FLandscapeToolImportExport::GetWidgetRotation() const
```

AST · строки 2441–2444

```
2443 Возвращает FMatrix::Identity
```

<a id="sym-1049496"></a>

## FLandscapeToolImportExport::EnterTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2446 · function

```
void FLandscapeToolImportExport::EnterTool()
```

AST · строки 2446–2474

```
2448 Если (EdMode)
2450   Вызывает EdMode->UISettings->RefreshImportLayersList(/* bRefreshFromTarget */true)
2451   Вызывает EdMode->UISettings->RefreshImports()
2453   Если (ULandscapeInfo* LandscapeInfo = EdMode->CurrentToolTarget.LandscapeInfo.Get())
2455     Записывает в MinLocation значение FVector(0, 0, 0)
2456     Если (LandscapeInfo->GetLandscapeExtent(LandscapeExtent))
2458       Записывает в MinLocation значение LandscapeInfo->GetLandscapeProxy()->LandscapeActorToWorld().TransformPosition(FVector(LandscapeExtent.Min.X, LandscapeExtent.Min.Y, 0.0f))
2460     Иначе
2462       Записывает в LandscapeExtent значение FIntRect(0, 0, 0, 0)
2465     Объявляет — FVector LocalPosition(EdMode->UISettings->ImportLandscape_GizmoLocalPosition.X, EdMode->UISettings->ImportLandscape_GizmoLocalPosition.Y, 0.0f);
2466     Объявляет — FVector GizmoPosition = LandscapeInfo->GetLandscapeProxy()->LandscapeActorToWorld().TransformPosition(LocalPosition);
2468     Если (ALandscapeGizmoActiveActor* GizmoActor = EdMode->UISettings->CurrentGizmoActor.Get())
2470       Вызывает GizmoActor->SetActorLocation(GizmoPosition)
```

<a id="sym-1049497"></a>

## FLandscapeToolImportExport::ExitTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2476 · function

```
void FLandscapeToolImportExport::ExitTool()
```

AST · строки 2476–2479

```
2477 Пустое тело функции.
```

<a id="sym-1049498"></a>

## FLandscapeToolImportExport::BeginTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2481 · function

```
bool FLandscapeToolImportExport::BeginTool(FEditorViewportClient * ViewportClient,const FLandscapeToolTarget & Target,const FVector & InHitLocation)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2481–2485

```
2484 Возвращает false
```

<a id="sym-1049499"></a>

## FLandscapeToolImportExport::EndTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2487 · function

```
void FLandscapeToolImportExport::EndTool(FEditorViewportClient * ViewportClient)
```

AST · строки 2487–2490

```
2488 Пустое тело функции.
```

<a id="sym-1049500"></a>

## FLandscapeToolImportExport::MouseMove

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2492 · function

```
bool FLandscapeToolImportExport::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2492–2496

```
2495 Возвращает false
```

<a id="sym-1049501"></a>

## FLandscapeToolImportExport::InputDelta

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2498 · function

```
bool FLandscapeToolImportExport::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

AST · строки 2498–2523

```
2500 Если (InViewportClient->GetCurrentWidgetAxis() != EAxisList::None)
2503   Если (EdMode && EdMode->UISettings->ImportType != ELandscapeImportTransformType::Resample)
2505     Если (ALandscapeGizmoActiveActor* GizmoActor = EdMode->UISettings->CurrentGizmoActor.Get())
2507       Вызывает GEditor->ApplyDeltaToActor( GizmoActor, true, &InDrag, nullptr, nullptr, InViewportClient->IsAltPressed(), InViewportClient->IsShiftPressed(), InViewportClient->IsCtrlPressed())
2517       Возвращает true
2522 Возвращает false
```

<a id="sym-1049502"></a>

## FLandscapeToolImportExport::Render

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2525 · function

```
void FLandscapeToolImportExport::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 2525–2642

```
2527 Объявляет — ULandscapeInfo* LandscapeInfo = EdMode->CurrentToolTarget.LandscapeInfo.Get();
2528 Если (!LandscapeInfo)
2530   Завершает вызов без значения
2533 Объявляет — static const float CornerSize = 0.33f;
2534 Объявляет — static const FLinearColor CornerColor(1.0f, 1.0f, 0.5f);
2535 Объявляет — static const FLinearColor EdgeColor(1.0f, 1.0f, 0.0f);
2536 Объявляет — static const FLinearColor ComponentBorderColor(0.0f, 0.85f, 0.0f);
2537 Объявляет — static const FLinearColor SectionBorderColor(0.0f, 0.4f, 0.0f);
2538 Объявляет — static const FLinearColor ComponentOutsideColor(0.0f, 0.0f, 0.85f);
2539 Объявляет — static const FLinearColor InnerColor(0.0f, 0.25f, 0.0f);
2541 Объявляет — const ELevelViewportType ViewportType = ((FEditorViewportClient*)Viewport->GetClient())->ViewportType;
2543 Объявляет — const int32 ComponentSizeInt = EdMode->UISettings->NewLandscape_SectionsPerComponent * EdMode->UISettings->NewLandscape_QuadsPerSection;
2544 Объявляет — const float ComponentSize = static_cast<float>(ComponentSizeInt);
2545 Объявляет — const FTransform GizmoTransform = FTransform(FRotator(0,0,0), GetWidgetLocation(), LandscapeInfo->DrawScale);
2546 Объявляет — const int32 Height = EdMode->UISettings->ImportType == ELandscapeImportTransformType::None ? EdMode->UISettings->ImportLandscape_Height : (LandscapeExtent.Height()+1);
2547 Объявляет — const int32 Width = EdMode->UISettings->ImportType == ELandscapeImportTransformType::None ? EdMode->UISettings->ImportLandscape_Width: (LandscapeExtent.Width()+1);
2548 Объявляет — const int32 ImportHeight = EdMode->UISettings->ImportType != ELandscapeImportTransformType::Resample ? EdMode->UISettings->ImportLandscape_Height : (LandscapeExtent.Height() + 1);
2549 Объявляет — const int32 ImportWidth = EdMode->UISettings->ImportType != ELandscapeImportTransformType::Resample ? EdMode->UISettings->ImportLandscape_Width : (LandscapeExtent.Width() + 1);
2551 Объявляет — const FTransform LandscapeTransfo = FTransform(FRotator(0, 0, 0), MinLocation, LandscapeInfo->DrawScale);
2553 Если (EdMode->ImportExportMode == EImportExportMode::Import)
2555   Если (ViewportType == LVT_Perspective || ViewportType == LVT_OrthoXY || ViewportType == LVT_OrthoNegativeXY)
2557     Цикл — for (int32 x = 0; x < ImportWidth; x++)
2559       Если (x == 0)
2561         Вызывает PDI->DrawLine(GizmoTransform.TransformPosition(FVector(x, 0, 0)), GizmoTransform.TransformPosition(FVector(x, CornerSize * ComponentSize, 0)), CornerColor, SDPG_Foreground)
2562         Вызывает PDI->DrawLine(GizmoTransform.TransformPosition(FVector(x, CornerSize * ComponentSize, 0)), GizmoTransform.TransformPosition(FVector(x, ImportHeight - (CornerSize * ComponentSize), 0)), EdgeColor, SDPG_Foreground)
2563         Вызывает PDI->DrawLine(GizmoTransform.TransformPosition(FVector(x, ImportHeight - (CornerSize * ComponentSize), 0)), GizmoTransform.TransformPosition(FVector(x, ImportHeight, 0)), CornerColor, SDPG_Foreground)
2565       Иначе
2565         Если (x == (ImportWidth - 1))
2567           Вызывает PDI->DrawLine(GizmoTransform.TransformPosition(FVector(x, 0, 0)), GizmoTransform.TransformPosition(FVector(x, CornerSize * ComponentSize, 0)), CornerColor, SDPG_Foreground)
2568           Вызывает PDI->DrawLine(GizmoTransform.TransformPosition(FVector(x, CornerSize * ComponentSize, 0)), GizmoTransform.TransformPosition(FVector(x, ImportHeight - (CornerSize * ComponentSize), 0)), EdgeColor, SDPG_Foreground)
2569           Вызывает PDI->DrawLine(GizmoTransform.TransformPosition(FVector(x, ImportHeight - (CornerSize * ComponentSize), 0)), GizmoTransform.TransformPosition(FVector(x, ImportHeight, 0)), CornerColor, SDPG_Foreground)
2571         Иначе
2571           Если ((x % ComponentSizeInt) == 0)
2573             Вызывает PDI->DrawLine(GizmoTransform.TransformPosition(FVector(x, 0, 0)), GizmoTransform.TransformPosition(FVector(x, ImportHeight, 0)), ComponentBorderColor, SDPG_Foreground)
2575           Иначе
2575             Если ((x % EdMode->UISettings->NewLandscape_QuadsPerSection) == 0)
2577               Вызывает PDI->DrawLine(GizmoTransform.TransformPosition(FVector(x, 0, 0)), GizmoTransform.TransformPosition(FVector(x, ImportHeight, 0)), SectionBorderColor, SDPG_Foreground)
2581     Если (ImportWidth != Width)
2583       Цикл — for (int32 x = 0; x < Width; x++)
2585         Если ((x % ComponentSizeInt) == 0)
2587           Вызывает PDI->DrawLine(LandscapeTransfo.TransformPosition(FVector(x, 0, 0)), LandscapeTransfo.TransformPosition(FVector(x, Height, 0)), ComponentOutsideColor, SDPG_Foreground)
2592   Иначе
2594     Вызывает PDI->DrawLine(GizmoTransform.TransformPosition(FVector(0, 0, 0)), GizmoTransform.TransformPosition(FVector(0, ImportHeight, 0)), EdgeColor, SDPG_Foreground)
2595     Вызывает PDI->DrawLine(GizmoTransform.TransformPosition(FVector(ImportWidth, 0, 0)), GizmoTransform.TransformPosition(FVector(ImportWidth, ImportHeight, 0)), EdgeColor, SDPG_Foreground)
2598   Если (ViewportType == LVT_Perspective || ViewportType == LVT_OrthoXY || ViewportType == LVT_OrthoNegativeXY)
2600     Цикл — for (int32 y = 0; y < ImportHeight; y++)
2602       Если (y == 0)
2604         Вызывает PDI->DrawLine(GizmoTransform.TransformPosition(FVector(0, y, 0)), GizmoTransform.TransformPosition(FVector(CornerSize * ComponentSize, y, 0)), CornerColor, SDPG_Foreground)
2605         Вызывает PDI->DrawLine(GizmoTransform.TransformPosition(FVector(CornerSize * ComponentSize, y, 0)), GizmoTransform.TransformPosition(FVector(ImportWidth - (CornerSize * ComponentSize), y, 0)), EdgeColor, SDPG_Foreground)
2606         Вызывает PDI->DrawLine(GizmoTransform.TransformPosition(FVector(ImportWidth - (CornerSize * ComponentSize), y, 0)), GizmoTransform.TransformPosition(FVector(ImportWidth, y, 0)), CornerColor, SDPG_Foreground)
2608       Иначе
2608         Если (y == (ImportHeight - 1))
2610           Вызывает PDI->DrawLine(GizmoTransform.TransformPosition(FVector(0, y, 0)), GizmoTransform.TransformPosition(FVector(CornerSize * ComponentSize, y, 0)), CornerColor, SDPG_Foreground)
2611           Вызывает PDI->DrawLine(GizmoTransform.TransformPosition(FVector(CornerSize * ComponentSize, y, 0)), GizmoTransform.TransformPosition(FVector(ImportWidth - (CornerSize * ComponentSize), y, 0)), EdgeColor, SDPG_Foreground)
2612           Вызывает PDI->DrawLine(GizmoTransform.TransformPosition(FVector(ImportWidth - (CornerSize * ComponentSize), y, 0)), GizmoTransform.TransformPosition(FVector(ImportWidth, y, 0)), CornerColor, SDPG_Foreground)
2614         Иначе
2614           Если ((y % ComponentSizeInt) == 0)
2616             Вызывает PDI->DrawLine(GizmoTransform.TransformPosition(FVector(0, y, 0)), GizmoTransform.TransformPosition(FVector(ImportWidth, y, 0)), ComponentBorderColor, SDPG_Foreground)
2618           Иначе
2618             Если ((y % EdMode->UISettings->NewLandscape_QuadsPerSection) == 0)
2620               Вызывает PDI->DrawLine(GizmoTransform.TransformPosition(FVector(0, y, 0)), GizmoTransform.TransformPosition(FVector(ImportWidth, y, 0)), SectionBorderColor, SDPG_Foreground)
2624     Если (ImportHeight != Height)
2626       Цикл — for (int32 y = 0; y < Height; y++)
2628         Если ((y % ComponentSizeInt) == 0)
2630           Вызывает PDI->DrawLine(LandscapeTransfo.TransformPosition(FVector(0, y, 0)), LandscapeTransfo.TransformPosition(FVector(Width, y, 0)), ComponentOutsideColor, SDPG_Foreground)
2635   Иначе
2638     Вызывает PDI->DrawLine(GizmoTransform.TransformPosition(FVector(0, 0, 0)), GizmoTransform.TransformPosition(FVector(ImportWidth, 0, 0)), EdgeColor, SDPG_Foreground)
2639     Вызывает PDI->DrawLine(GizmoTransform.TransformPosition(FVector(0, ImportHeight, 0)), GizmoTransform.TransformPosition(FVector(ImportWidth, ImportHeight, 0)), EdgeColor, SDPG_Foreground)
```

<a id="sym-1049503"></a>

## FLandscapeToolImportExport::GetWidgetAxisToDraw

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2644 · function

```
EAxisList::Type FLandscapeToolImportExport::GetWidgetAxisToDraw(UE::Widget::EWidgetMode InWidgetMode) const
```

AST · строки 2644–2647

```
2646 Возвращает EAxisList::XY
```

<a id="sym-1049504"></a>

## FEdModeLandscape::InitializeTool_NewLandscape

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2652 · function

```
void FEdModeLandscape::InitializeTool_NewLandscape()
```

AST · строки 2652–2657

```
2654 Объявляет — auto Tool_NewLandscape = MakeUnique<FLandscapeToolNewLandscape>(this);
2655 Вызывает Tool_NewLandscape->ValidBrushes.Add("BrushSet_Dummy")
2656 Вызывает LandscapeTools.Add(MoveTemp(Tool_NewLandscape))
```

<a id="sym-1049505"></a>

## FEdModeLandscape::InitializeTool_ResizeLandscape

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2659 · function

```
void FEdModeLandscape::InitializeTool_ResizeLandscape()
```

AST · строки 2659–2664

```
2661 Объявляет — auto Tool_ResizeLandscape = MakeUnique<FLandscapeToolResizeLandscape>(this);
2662 Вызывает Tool_ResizeLandscape->ValidBrushes.Add("BrushSet_Dummy")
2663 Вызывает LandscapeTools.Add(MoveTemp(Tool_ResizeLandscape))
```

<a id="sym-1049506"></a>

## FEdModeLandscape::InitializeTool_ImportExport

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2666 · function

```
void FEdModeLandscape::InitializeTool_ImportExport()
```

AST · строки 2666–2671

```
2668 Объявляет — auto Tool_ImportExportLandscape = MakeUnique<FLandscapeToolImportExport>(this);
2669 Вызывает Tool_ImportExportLandscape->ValidBrushes.Add("BrushSet_Dummy")
2670 Вызывает LandscapeTools.Add(MoveTemp(Tool_ImportExportLandscape))
```

<a id="sym-1049507"></a>

## FEdModeLandscape::InitializeTool_Select

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2673 · function

```
void FEdModeLandscape::InitializeTool_Select()
```

AST · строки 2673–2678

```
2675 Объявляет — auto Tool_Select = MakeUnique<FLandscapeToolSelect>(this);
2676 Вызывает Tool_Select->ValidBrushes.Add("BrushSet_Component")
2677 Вызывает LandscapeTools.Add(MoveTemp(Tool_Select))
```

<a id="sym-1049508"></a>

## FEdModeLandscape::InitializeTool_AddComponent

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2680 · function

```
void FEdModeLandscape::InitializeTool_AddComponent()
```

AST · строки 2680–2685

```
2682 Объявляет — auto Tool_AddComponent = MakeUnique<FLandscapeToolAddComponent>(this);
2683 Вызывает Tool_AddComponent->ValidBrushes.Add("BrushSet_Component")
2684 Вызывает LandscapeTools.Add(MoveTemp(Tool_AddComponent))
```

<a id="sym-1049509"></a>

## FEdModeLandscape::InitializeTool_DeleteComponent

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2687 · function

```
void FEdModeLandscape::InitializeTool_DeleteComponent()
```

AST · строки 2687–2692

```
2689 Объявляет — auto Tool_DeleteComponent = MakeUnique<FLandscapeToolDeleteComponent>(this);
2690 Вызывает Tool_DeleteComponent->ValidBrushes.Add("BrushSet_Component")
2691 Вызывает LandscapeTools.Add(MoveTemp(Tool_DeleteComponent))
```

<a id="sym-1049510"></a>

## FEdModeLandscape::InitializeTool_MoveToLevel

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2694 · function

```
void FEdModeLandscape::InitializeTool_MoveToLevel()
```

AST · строки 2694–2699

```
2696 Объявляет — auto Tool_MoveToLevel = MakeUnique<FLandscapeToolMoveToLevel>(this);
2697 Вызывает Tool_MoveToLevel->ValidBrushes.Add("BrushSet_Component")
2698 Вызывает LandscapeTools.Add(MoveTemp(Tool_MoveToLevel))
```

<a id="sym-1049511"></a>

## FEdModeLandscape::InitializeTool_Mask

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2701 · function

```
void FEdModeLandscape::InitializeTool_Mask()
```

AST · строки 2701–2708

```
2703 Объявляет — auto Tool_Mask = MakeUnique<FLandscapeToolMask>(this);
2704 Вызывает Tool_Mask->ValidBrushes.Add("BrushSet_Circle")
2705 Вызывает Tool_Mask->ValidBrushes.Add("BrushSet_Alpha")
2706 Вызывает Tool_Mask->ValidBrushes.Add("BrushSet_Pattern")
2707 Вызывает LandscapeTools.Add(MoveTemp(Tool_Mask))
```

<a id="sym-1049512"></a>

## FEdModeLandscape::InitializeTool_CopyPaste

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2710 · function

```
void FEdModeLandscape::InitializeTool_CopyPaste()
```

AST · строки 2710–2726

```
2712 Объявляет — auto Tool_CopyPaste_Heightmap = MakeUnique<FLandscapeToolCopyPaste<FHeightmapToolTarget>>(this);
2713 Вызывает Tool_CopyPaste_Heightmap->ValidBrushes.Add("BrushSet_Circle")
2714 Вызывает Tool_CopyPaste_Heightmap->ValidBrushes.Add("BrushSet_Alpha")
2715 Вызывает Tool_CopyPaste_Heightmap->ValidBrushes.Add("BrushSet_Pattern")
2716 Вызывает Tool_CopyPaste_Heightmap->ValidBrushes.Add("BrushSet_Gizmo")
2717 Записывает в CopyPasteTool значение Tool_CopyPaste_Heightmap.Get()
2718 Вызывает LandscapeTools.Add(MoveTemp(Tool_CopyPaste_Heightmap))
```

<a id="sym-1049513"></a>

## FEdModeLandscape::InitializeTool_Visibility

Source/Editor/LandscapeEditor/Private/LandscapeEdModeComponentTools.cpp, строка 2728 · function

```
void FEdModeLandscape::InitializeTool_Visibility()
```

AST · строки 2728–2735

```
2730 Объявляет — auto Tool_Visibility = MakeUnique<FLandscapeToolVisibility>(this);
2731 Вызывает Tool_Visibility->ValidBrushes.Add("BrushSet_Circle")
2732 Вызывает Tool_Visibility->ValidBrushes.Add("BrushSet_Alpha")
2733 Вызывает Tool_Visibility->ValidBrushes.Add("BrushSet_Pattern")
2734 Вызывает LandscapeTools.Add(MoveTemp(Tool_Visibility))
```

<a id="sym-1049514"></a>

## FLandscapeToolStrokeErosionBase::FLandscapeToolStrokeErosionBase

Source/Editor/LandscapeEditor/Private/LandscapeEdModeErosionTools.cpp, строка 23 · function

```
FLandscapeToolStrokeErosionBase::FLandscapeToolStrokeErosionBase(FEdModeLandscape * InEdMode,FEditorViewportClient * InViewportClient,const FLandscapeToolTarget & InTarget)
```

AST · строки 23–30

```
24 Инициализирует — : Super(InEdMode, InViewportClient, InTarget) , HeightCache(InTarget.LandscapeInfo.Get()) , EditLayerHeightDataCache(InTarget.LandscapeInfo.Get(), this->HeightCache) , WeightCache(InTarget.LandscapeInfo.Get()) , bWeightApplied(InTarget.TargetType != ELandscapeToolTargetType::Heightmap)
29 Пустое тело функции.
```

<a id="sym-1049515"></a>

## FLandscapeToolErosionBase::FLandscapeToolErosionBase

Source/Editor/LandscapeEditor/Private/LandscapeEdModeErosionTools.cpp, строка 45 · function

```
FLandscapeToolErosionBase::FLandscapeToolErosionBase(FEdModeLandscape * InEdMode)
```

AST · строки 45–48

```
46 Инициализирует — : Super(InEdMode)
47 Пустое тело функции.
```

<a id="sym-1049516"></a>

## FLandscapeToolErosionBase::GetSupportedTargetType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeErosionTools.cpp, строка 50 · function

```
ELandscapeToolTargetType FLandscapeToolErosionBase::GetSupportedTargetType() const
```

AST · строки 50–53

```
52 Возвращает ELandscapeToolTargetType::Heightmap
```

<a id="sym-1049517"></a>

## FLandscapeToolErosionBase::GetTargetLayerActionType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeErosionTools.cpp, строка 55 · function

```
ELandscapeTargetLayerActionType FLandscapeToolErosionBase::GetTargetLayerActionType(const ULandscapeLayerInfoObject * InLayerInfo,bool bInIsModifierPressed,bool bInIsAlternateModifierPressed) const
```

AST · строки 55–59

```
58 Возвращает (this->EdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Heightmap) ? ELandscapeTargetLayerActionType::Normal : ELandscapeTargetLayerActionType::None
```

<a id="sym-1049518"></a>

## FLandscapeToolStrokeErosion::FLandscapeToolStrokeErosion

Source/Editor/LandscapeEditor/Private/LandscapeEdModeErosionTools.cpp, строка 71 · function

```
FLandscapeToolStrokeErosion::FLandscapeToolStrokeErosion(FEdModeLandscape * InEdMode,FEditorViewportClient * InViewportClient,const FLandscapeToolTarget & InTarget)
```

AST · строки 71–74

```
72 Инициализирует — : Super(InEdMode, InViewportClient, InTarget)
73 Пустое тело функции.
```

<a id="sym-1049519"></a>

## FLandscapeToolStrokeErosion::SetEditLayer

Source/Editor/LandscapeEditor/Private/LandscapeEdModeErosionTools.cpp, строка 76 · function

```
void FLandscapeToolStrokeErosion::SetEditLayer(const FGuid & EditLayerGUID)
```

AST · строки 76–80

```
78 Вызывает EditLayerHeightDataCache.SetCacheEditingLayer(EditLayerGUID)
79 Вызывает WeightCache.DataAccess.SetEditLayer(EditLayerGUID)
```

<a id="sym-1049520"></a>

## FLandscapeToolStrokeErosion::Apply

Source/Editor/LandscapeEditor/Private/LandscapeEdModeErosionTools.cpp, строка 82 · function

```
void FLandscapeToolStrokeErosion::Apply(FEditorViewportClient * ViewportClient,FLandscapeBrush * Brush,const ULandscapeEditorObject * UISettings,const TArray<FLandscapeToolInteractorPosition> & InteractorPositions)
```

AST · строки 82–306

```
84 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLandscapeToolStrokeErosion_Apply)
86 Если (!this->LandscapeInfo)
88   Завершает вызов без значения
91 Объявляет — ALandscape* Landscape = this->LandscapeInfo->LandscapeActor.Get();
92 Объявляет — bool bCombinedLayerOperation = UISettings->bCombinedLayersOperation && Landscape;
95 Объявляет — FLandscapeBrushData BrushInfo = Brush->ApplyBrush(InteractorPositions);
96 Если (!BrushInfo)
98   Завершает вызов без значения
101 Объявляет — int32 X1, Y1, X2, Y2;
102 Вызывает BrushInfo.GetInclusiveBounds(X1, Y1, X2, Y2)
105 Объявляет — float Pressure = ViewportClient->Viewport->IsPenActive() ? ViewportClient->Viewport->GetTabletPressure() : 1.0f;
108 Обновляет X1 операцией -= с 1
109 Обновляет Y1 операцией -= с 1
110 Обновляет X2 операцией += с 1
111 Обновляет Y2 операцией += с 1
113 Объявляет — const int32 NeighborNum = 4;
114 Объявляет — const int32 Iteration = UISettings->ErodeIterationNum;
115 Объявляет — const int32 Thickness = UISettings->ErodeSurfaceThickness;
116 Объявляет — const int32 LayerNum = this->LandscapeInfo->Layers.Num();
118 Объявляет — TArray<uint16> HeightData;
119 Вызывает EditLayerHeightDataCache.Initialize(bCombinedLayerOperation)
120 Если (!EditLayerHeightDataCache.Read(X1, Y1, X2, Y2, HeightData))
122   Завершает вызов без значения
125 Объявляет — TArray<uint8> WeightDatas;
126 Если (UISettings->bErosionUseLayerHardness || bWeightApplied)
128   Если (!WeightCache.CacheData(X1, Y1, X2, Y2))
130     Завершает вызов без значения
132   Вызывает WeightCache.GetCachedData(X1, Y1, X2, Y2, WeightDatas, LayerNum)
136 Объявляет — uint16 Thresh = static_cast<uint16>(UISettings->ErodeThresh);
137 Объявляет — int32 WeightMoveThresh = FMath::Min<int32>(FMath::Max<int32>(Thickness >> 2, Thresh), Thickness >> 1);
139 Объявляет — TArray<float> CenterWeights;
140 Объявляет — TArray<float> NeighborWeight;
141 Если (bWeightApplied)
143   Вызывает CenterWeights.Empty(LayerNum)
144   Вызывает CenterWeights.AddUninitialized(LayerNum)
145   Вызывает NeighborWeight.Empty(NeighborNum*LayerNum)
146   Вызывает NeighborWeight.AddUninitialized(NeighborNum*LayerNum)
149 Объявляет — bool bHasChanged = false;
150 Цикл — for (int32 i = 0; i < Iteration; i++)
152   Записывает в bHasChanged значение false
153   Цикл — for (int32 Y = BrushInfo.GetBounds().Min.Y; Y < BrushInfo.GetBounds().Max.Y; Y++)
155     Объявляет — const float* BrushScanline = BrushInfo.GetDataPtr(FIntPoint(0, Y));
157     Цикл — for (int32 X = BrushInfo.GetBounds().Min.X; X < BrushInfo.GetBounds().Max.X; X++)
159       Объявляет — const float BrushValue = BrushScanline[X];
161       Если (BrushValue > 0.0f)
163         Объявляет — int32 Center = (X - X1) + (Y - Y1)*(1 + X2 - X1);
164         Объявляет — int32 Neighbor[NeighborNum] = { (X - 1 - X1) + (Y - Y1)*(1 + X2 - X1), // -X (X + 1 - X1) + (Y - Y1)*(1 + X2 - X1), // +X (X - X1) + (Y - 1 - Y1)*(1 + X2 - X1), // -Y (X - X1) + (Y + 1 - Y1)*(1 + X2 - X1) };
169         Объявляет — uint32 SlopeTotal = 0;
170         Объявляет — uint16 SlopeMax = Thresh;
172         Цикл — for (int32 Idx = 0; Idx < NeighborNum; Idx++)
174           Если (HeightData[Center] > HeightData[Neighbor[Idx]])
176             Объявляет — uint16 Slope = HeightData[Center] - HeightData[Neighbor[Idx]];
177             Если (Slope * BrushValue > Thresh)
179               Обновляет SlopeTotal операцией += с Slope
180               Если (SlopeMax < Slope)
182                 Записывает в SlopeMax значение Slope
188         Если (SlopeTotal > 0)
190           Объявляет — float Softness = 1.0f;
191           Если (UISettings->bErosionUseLayerHardness)
193             Цикл — for (int32 Idx = 0; Idx < LayerNum; Idx++)
195               Объявляет — ULandscapeLayerInfoObject* LayerInfo = this->LandscapeInfo->Layers[Idx].LayerInfoObj;
196               Если (LayerInfo)
198                 Объявляет — uint8 Weight = WeightDatas[Center*LayerNum + Idx];
199                 Обновляет Softness операцией -= с (float)(Weight) / 255.0f * LayerInfo->GetHardness()
203           Если (Softness > 0.0f)
206             Объявляет — float TotalHeightDiff = 0;
207             Объявляет — int32 WeightTransfer = FMath::Min<int32>(WeightMoveThresh, SlopeMax - Thresh);
208             Цикл — for (int32 Idx = 0; Idx < NeighborNum; Idx++)
210               Объявляет — float TotalWeight = 0.0f;
211               Если (HeightData[Center] > HeightData[Neighbor[Idx]])
213                 Объявляет — uint16 Slope = HeightData[Center] - HeightData[Neighbor[Idx]];
214                 Если (Slope > Thresh)
216                   Объявляет — float WeightDiff = Softness * UISettings->GetCurrentToolStrength() * Pressure * ((float)Slope / SlopeTotal) * BrushValue;
218                   Объявляет — float HeightDiff = (SlopeMax - Thresh) * WeightDiff;
219                   Обновляет HeightData[Neighbor[Idx]] операцией += с static_cast<uint16>(HeightDiff)
220                   Обновляет TotalHeightDiff операцией += с HeightDiff
222                   Если (bWeightApplied)
224                     Цикл — for (int32 LayerIdx = 0; LayerIdx < LayerNum; LayerIdx++)
226                       Объявляет — float CenterWeight = (float)(WeightDatas[Center*LayerNum + LayerIdx]) / 255.0f;
227                       Объявляет — float Weight = (float)(WeightDatas[Neighbor[Idx] * LayerNum + LayerIdx]) / 255.0f;
228                       Записывает в NeighborWeight[Idx*LayerNum + LayerIdx] значение Weight*(float)Thickness + CenterWeight*WeightDiff*WeightTransfer
229                       Обновляет TotalWeight операцией += с NeighborWeight[Idx*LayerNum + LayerIdx]
232                     Цикл — for (int32 LayerIdx = 0; LayerIdx < LayerNum; LayerIdx++)
234                       Записывает в WeightDatas[Neighbor[Idx] * LayerNum + LayerIdx] значение (TotalWeight > 0.0f) ? (uint8)(255.0f * NeighborWeight[Idx*LayerNum + LayerIdx] / TotalWeight) : 0
241             Обновляет HeightData[Center] операцией -= с static_cast<uint16>(TotalHeightDiff)
243             Если (bWeightApplied)
245               Объявляет — float TotalWeight = 0.0f;
246               Объявляет — float WeightDiff = Softness * UISettings->GetCurrentToolStrength() * Pressure * BrushValue;
248               Цикл — for (int32 LayerIdx = 0; LayerIdx < LayerNum; LayerIdx++)
250                 Объявляет — float Weight = (float)(WeightDatas[Center*LayerNum + LayerIdx]) / 255.0f;
251                 Записывает в CenterWeights[LayerIdx] значение Weight*Thickness - Weight*WeightDiff*WeightTransfer
252                 Обновляет TotalWeight операцией += с CenterWeights[LayerIdx]
255               Цикл — for (int32 LayerIdx = 0; LayerIdx < LayerNum; LayerIdx++)
257                 Записывает в WeightDatas[Center*LayerNum + LayerIdx] значение (TotalWeight > 0.0f) ? (uint8)(255.0f * CenterWeights[LayerIdx] / TotalWeight) : 0
261             Записывает в bHasChanged значение true
267   Если (!bHasChanged)
269     Выходит из ближайшего цикла или switch — break;
273 Объявляет — float BrushSizeAdjust = 1.0f;
274 Если (UISettings->GetCurrentToolBrushRadius() < UISettings->MaximumValueRadius)
276   Записывает в BrushSizeAdjust значение UISettings->GetCurrentToolBrushRadius() / UISettings->MaximumValueRadius
280 Цикл — for (int32 Y = BrushInfo.GetBounds().Min.Y; Y < BrushInfo.GetBounds().Max.Y; Y++)
282   Объявляет — const float* BrushScanline = BrushInfo.GetDataPtr(FIntPoint(0, Y));
284   Цикл — for (int32 X = BrushInfo.GetBounds().Min.X; X < BrushInfo.GetBounds().Max.X; X++)
286     Объявляет — const float BrushValue = BrushScanline[X];
288     Если (BrushValue > 0.0f)
290       Объявляет — FNoiseParameter NoiseParam(0, UISettings->ErosionNoiseScale, BrushValue * Thresh * UISettings->GetCurrentToolStrength() * BrushSizeAdjust);
291       Объявляет — float PaintAmount = NoiseModeConversion((ELandscapeToolNoiseMode)UISettings->ErosionNoiseMode, NoiseParam.NoiseAmount, NoiseParam.Sample(X, Y));
292       Записывает в HeightData[(X - X1) + (Y - Y1)*(1 + X2 - X1)] значение FLandscapeHeightCache::ClampValue(static_cast<int32>(HeightData[(X - X1) + (Y - Y1)*(1 + X2 - X1)] + PaintAmount))
297 Вызывает EditLayerHeightDataCache.Write(X1, Y1, X2, Y2, HeightData)
298 Если (bWeightApplied)
300   Вызывает WeightCache.SetCachedData(X1, Y1, X2, Y2, WeightDatas, LayerNum, ELandscapeLayerPaintingRestriction::None)
302 Вызывает WeightCache.Flush()
305 Вызывает LandscapeInfo->DirtyRuntimeVirtualTextureForLandscapeArea(X1, Y1, X2, Y2)
```

<a id="sym-1049521"></a>

## FLandscapeToolErosion::FLandscapeToolErosion

Source/Editor/LandscapeEditor/Private/LandscapeEdModeErosionTools.cpp, строка 314 · function

```
FLandscapeToolErosion::FLandscapeToolErosion(FEdModeLandscape * InEdMode)
```

AST · строки 314–317

```
315 Инициализирует — : Super(InEdMode)
316 Пустое тело функции.
```

<a id="sym-1049522"></a>

## FLandscapeToolErosion::GetToolName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeErosionTools.cpp, строка 319 · function

```
const TCHAR * FLandscapeToolErosion::GetToolName() const
```

Возвращает результат TEXT с аргументами "Erosion". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–319

```
319 Возвращает TEXT("Erosion")
```

<a id="sym-1049523"></a>

## FLandscapeToolErosion::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeErosionTools.cpp, строка 320 · function

```
FText FLandscapeToolErosion::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Erosion", "Erosion". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–320

```
320 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Erosion", "Erosion")
```

<a id="sym-1049524"></a>

## FLandscapeToolErosion::GetDisplayMessage

Source/Editor/LandscapeEditor/Private/LandscapeEdModeErosionTools.cpp, строка 321 · function

```
FText FLandscapeToolErosion::GetDisplayMessage() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Erosion_Message", "The Erosion tool uses a thermal erosion simulation to adjust the height of the landscape. This simulates the transfer of soil from higher elevations to lower elevations. The larger the difference in elevation, the more erosion will occur. This tool also applies a noise effect on top of the erosion, if desired, to provide a more natural random appearance. ". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–321

```
321 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Erosion_Message", "The Erosion tool uses a thermal erosion simulation to adjust the height of the landscape. This simulates the transfer of soil from higher elevations to lower elevations. The larger the difference in elevation, the more erosion will occur. This tool also applies a noise effect on top of the erosion, if desired, to provide a more natural random appearance. ")
```

<a id="sym-1049525"></a>

## FLandscapeToolStrokeHydraErosion::FLandscapeToolStrokeHydraErosion

Source/Editor/LandscapeEditor/Private/LandscapeEdModeErosionTools.cpp, строка 334 · function

```
FLandscapeToolStrokeHydraErosion::FLandscapeToolStrokeHydraErosion(FEdModeLandscape * InEdMode,FEditorViewportClient * InViewportClient,const FLandscapeToolTarget & InTarget)
```

AST · строки 334–337

```
335 Инициализирует — : Super(InEdMode, InViewportClient, InTarget)
336 Пустое тело функции.
```

<a id="sym-1049526"></a>

## FLandscapeToolStrokeHydraErosion::SetEditLayer

Source/Editor/LandscapeEditor/Private/LandscapeEdModeErosionTools.cpp, строка 339 · function

```
void FLandscapeToolStrokeHydraErosion::SetEditLayer(const FGuid & EditLayerGUID)
```

AST · строки 339–343

```
341 Вызывает EditLayerHeightDataCache.SetCacheEditingLayer(EditLayerGUID)
342 Вызывает WeightCache.DataAccess.SetEditLayer(EditLayerGUID)
```

<a id="sym-1049527"></a>

## FLandscapeToolStrokeHydraErosion::Apply

Source/Editor/LandscapeEditor/Private/LandscapeEdModeErosionTools.cpp, строка 345 · function

```
void FLandscapeToolStrokeHydraErosion::Apply(FEditorViewportClient * ViewportClient,FLandscapeBrush * Brush,const ULandscapeEditorObject * UISettings,const TArray<FLandscapeToolInteractorPosition> & InteractorPositions)
```

AST · строки 345–543

```
347 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLandscapeToolStrokeHydraErosion_Apply)
349 Если (!this->LandscapeInfo)
351   Завершает вызов без значения
354 Объявляет — ALandscape* Landscape = this->LandscapeInfo->LandscapeActor.Get();
355 Объявляет — bool bCombinedLayerOperation = UISettings->bCombinedLayersOperation && Landscape;
358 Объявляет — FLandscapeBrushData BrushInfo = Brush->ApplyBrush(InteractorPositions);
359 Если (!BrushInfo)
361   Завершает вызов без значения
364 Объявляет — int32 X1, Y1, X2, Y2;
365 Вызывает BrushInfo.GetInclusiveBounds(X1, Y1, X2, Y2)
368 Объявляет — float Pressure = ViewportClient->Viewport->IsPenActive() ? ViewportClient->Viewport->GetTabletPressure() : 1.0f;
371 Обновляет X1 операцией -= с 1
372 Обновляет Y1 операцией -= с 1
373 Обновляет X2 операцией += с 1
374 Обновляет Y2 операцией += с 1
376 Объявляет — const int32 Iteration = UISettings->HErodeIterationNum;
377 Объявляет — const uint16 RainAmount = static_cast<uint16>(UISettings->RainAmount);
378 Объявляет — const float DissolvingRatio = 0.07f * UISettings->GetCurrentToolStrength() * Pressure;
379 Объявляет — const float EvaporateRatio = 0.5f;
380 Объявляет — const float SedimentCapacity = 0.10f * UISettings->SedimentCapacity;
382 Объявляет — TArray<uint16> HeightData;
383 Вызывает EditLayerHeightDataCache.Initialize(bCombinedLayerOperation)
384 Если (!EditLayerHeightDataCache.Read(X1, Y1, X2, Y2, HeightData))
386   Завершает вызов без значения
390 Объявляет — TArray<uint16> WaterData;
391 Вызывает WaterData.Empty((1 + X2 - X1)*(1 + Y2 - Y1))
392 Вызывает WaterData.AddZeroed((1 + X2 - X1)*(1 + Y2 - Y1))
393 Объявляет — TArray<uint16> SedimentData;
394 Вызывает SedimentData.Empty((1 + X2 - X1)*(1 + Y2 - Y1))
395 Вызывает SedimentData.AddZeroed((1 + X2 - X1)*(1 + Y2 - Y1))
398 Объявляет — FNoiseParameter NoiseParam(0, UISettings->RainDistScale, RainAmount);
399 Цикл — for (int32 Y = BrushInfo.GetBounds().Min.Y; Y < BrushInfo.GetBounds().Max.Y; Y++)
401   Объявляет — const float* BrushScanline = BrushInfo.GetDataPtr(FIntPoint(0, Y));
402   Объявляет — auto* WaterDataScanline = WaterData.GetData() + (Y - Y1) * (X2 - X1 + 1) + (0 - X1);
404   Цикл — for (int32 X = BrushInfo.GetBounds().Min.X; X < BrushInfo.GetBounds().Max.X; X++)
406     Объявляет — const float BrushValue = BrushScanline[X];
408     Если (BrushValue >= 1.0f)
410       Объявляет — float PaintAmount = NoiseModeConversion((ELandscapeToolNoiseMode)UISettings->RainDistMode, NoiseParam.NoiseAmount, NoiseParam.Sample(X, Y));
411       Если (PaintAmount > 0)
412         Обновляет WaterDataScanline[X] операцией += с static_cast<uint16>(PaintAmount)
417 Цикл — for (int32 i = 0; i < Iteration; i++)
419   Объявляет — bool bWaterExist = false;
420   Цикл — for (int32 Y = BrushInfo.GetBounds().Min.Y; Y < BrushInfo.GetBounds().Max.Y; Y++)
422     Объявляет — const float* BrushScanline = BrushInfo.GetDataPtr(FIntPoint(0, Y));
424     Цикл — for (int32 X = BrushInfo.GetBounds().Min.X; X < BrushInfo.GetBounds().Max.X; X++)
426       Объявляет — const float BrushValue = BrushScanline[X];
428       Если (BrushValue > 0.0f)
430         Объявляет — int32 Center = (X - X1) + (Y - Y1)*(1 + X2 - X1);
432         Объявляет — const int32 NeighborNum = 8;
433         Объявляет — int32 Neighbor[NeighborNum] = { (X - 1 - X1) + (Y - Y1)*(1 + X2 - X1), // -X (X + 1 - X1) + (Y - Y1)*(1 + X2 - X1), // +X (X - X1) + (Y - 1 - Y1)*(1 + X2 - X1), // -Y (X - X1) + (Y + 1 - Y1)*(1 + X2 - X1), // +Y (X - 1 - X1) + (Y - 1 - Y1)*(1 + X2 - X1), // -X -Y (X + 1 - X1) + (Y + 1 - Y1)*(1 + X2 - X1), // +X +Y (X + 1 - X1) + (Y - 1 - Y1)*(1 + X2 - X1), // +X -Y (X - 1 - X1) + (Y + 1 - Y1)*(1 + X2 - X1) };
444         Объявляет — float DissolvedAmount = DissolvingRatio * WaterData[Center] * BrushValue;
445         Если (DissolvedAmount > 0 && HeightData[Center] >= DissolvedAmount)
447           Обновляет HeightData[Center] операцией -= с static_cast<uint16>(DissolvedAmount)
448           Обновляет SedimentData[Center] операцией += с static_cast<uint16>(DissolvedAmount)
451         Объявляет — uint32 TotalHeightDiff = 0;
452         Объявляет — uint32 TotalAltitudeDiff = 0;
453         Объявляет — uint32 AltitudeDiff[NeighborNum] = { 0 };
454         Объявляет — uint32 TotalWaterDiff = 0;
455         Объявляет — uint32 TotalSedimentDiff = 0;
457         Объявляет — uint32 Altitude = HeightData[Center] + WaterData[Center];
458         Объявляет — float AverageAltitude = 0;
459         Объявляет — uint32 LowerNeighbor = 0;
460         Цикл — for (int32 Idx = 0; Idx < NeighborNum; Idx++)
462           Объявляет — uint32 NeighborAltitude = HeightData[Neighbor[Idx]] + WaterData[Neighbor[Idx]];
463           Если (Altitude > NeighborAltitude)
465             Записывает в AltitudeDiff[Idx] значение Altitude - NeighborAltitude
466             Обновляет TotalAltitudeDiff операцией += с AltitudeDiff[Idx]
467             Операция — LowerNeighbor++
468             Обновляет AverageAltitude операцией += с NeighborAltitude
469             Если (HeightData[Center] > HeightData[Neighbor[Idx]])
471               Обновляет TotalHeightDiff операцией += с HeightData[Center] - HeightData[Neighbor[Idx]]
474           Иначе
476             Записывает в AltitudeDiff[Idx] значение 0
481         Если (LowerNeighbor > 0)
483           Обновляет AverageAltitude операцией /= с (LowerNeighbor)
485           Если (TotalHeightDiff)
487             Обновляет AverageAltitude операцией *= с static_cast<float>(1.0f - 0.1 * UISettings->GetCurrentToolStrength() * Pressure)
491           Объявляет — uint32 WaterTransfer = static_cast<uint32>(FMath::Min<uint32>(WaterData[Center], Altitude - (uint32)AverageAltitude) * BrushValue);
493           Цикл — for (int32 Idx = 0; Idx < NeighborNum; Idx++)
495             Если (AltitudeDiff[Idx] > 0)
497               Объявляет — uint32 WaterDiff = (uint32)(WaterTransfer * (float)AltitudeDiff[Idx] / TotalAltitudeDiff);
498               Обновляет WaterData[Neighbor[Idx]] операцией += с static_cast<uint16>(WaterDiff)
499               Обновляет TotalWaterDiff операцией += с WaterDiff
500               Объявляет — uint32 SedimentDiff = (WaterData[Center] > 0) ? (uint32)(SedimentData[Center] * (float)WaterDiff / WaterData[Center]) : 0;
501               Обновляет SedimentData[Neighbor[Idx]] операцией += с static_cast<uint16>(SedimentDiff)
502               Обновляет TotalSedimentDiff операцией += с SedimentDiff
506           Обновляет WaterData[Center] операцией -= с static_cast<uint16>(TotalWaterDiff)
507           Обновляет SedimentData[Center] операцией -= с static_cast<uint16>(TotalSedimentDiff)
511         Если (WaterData[Center] > 0)
513           Записывает в bWaterExist значение true
514           Записывает в WaterData[Center] значение (uint16)(WaterData[Center] * (1.0f - EvaporateRatio))
515           Объявляет — float SedimentCap = SedimentCapacity*WaterData[Center];
516           Объявляет — float SedimentDiff = SedimentData[Center] - SedimentCap;
517           Если (SedimentDiff > 0)
519             Обновляет SedimentData[Center] операцией -= с static_cast<uint16>(SedimentDiff)
520             Записывает в HeightData[Center] значение FMath::Clamp<uint16>(static_cast<uint16>(HeightData[Center] + SedimentDiff), 0, LandscapeDataAccess::MaxValue)
527   Если (!bWaterExist)
529     Выходит из ближайшего цикла или switch — break;
533 Если (UISettings->bHErosionDetailSmooth)
536   Вызывает LowPassFilter<uint16>(X1, Y1, X2, Y2, BrushInfo, HeightData, UISettings->HErosionDetailScale, 1.0f)
539 Вызывает EditLayerHeightDataCache.Write(X1, Y1, X2, Y2, HeightData)
542 Вызывает LandscapeInfo->DirtyRuntimeVirtualTextureForLandscapeArea(X1, Y1, X2, Y2)
```

<a id="sym-1049528"></a>

## FLandscapeToolHydraErosion::FLandscapeToolHydraErosion

Source/Editor/LandscapeEditor/Private/LandscapeEdModeErosionTools.cpp, строка 551 · function

```
FLandscapeToolHydraErosion::FLandscapeToolHydraErosion(FEdModeLandscape * InEdMode)
```

AST · строки 551–554

```
552 Инициализирует — : Super(InEdMode)
553 Пустое тело функции.
```

<a id="sym-1049529"></a>

## FLandscapeToolHydraErosion::GetToolName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeErosionTools.cpp, строка 556 · function

```
const TCHAR * FLandscapeToolHydraErosion::GetToolName() const
```

Возвращает результат TEXT с аргументами "HydraErosion". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 556–556

```
556 Возвращает TEXT("HydraErosion")
```

<a id="sym-1049530"></a>

## FLandscapeToolHydraErosion::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeErosionTools.cpp, строка 557 · function

```
FText FLandscapeToolHydraErosion::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_HydraErosion", "Hydraulic Erosion". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 557–557

```
557 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_HydraErosion", "Hydraulic Erosion")
```

<a id="sym-1049531"></a>

## FLandscapeToolHydraErosion::GetDisplayMessage

Source/Editor/LandscapeEditor/Private/LandscapeEdModeErosionTools.cpp, строка 558 · function

```
FText FLandscapeToolHydraErosion::GetDisplayMessage() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_HydraErosion_Message", "The Hydro Erosion tool simulates erosion from water to adjust the height of the landscape. A noise filter is used to determine where the initial rain is distributed. Then the simulation is calculated to determine water flow from that initial rain as well as dissolving, water transfer, and evaporation. The result of that calculation provides the actual value used to lower the heightmap.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 558–558

```
558 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_HydraErosion_Message", "The Hydro Erosion tool simulates erosion from water to adjust the height of the landscape. A noise filter is used to determine where the initial rain is distributed. Then the simulation is calculated to determine water flow from that initial rain as well as dissolving, water transfer, and evaporation. The result of that calculation provides the actual value used to lower the heightmap.")
```

<a id="sym-1049532"></a>

## FEdModeLandscape::InitializeTool_Erosion

Source/Editor/LandscapeEditor/Private/LandscapeEdModeErosionTools.cpp, строка 565 · function

```
void FEdModeLandscape::InitializeTool_Erosion()
```

AST · строки 565–572

```
567 Объявляет — auto Tool_Erosion = MakeUnique<FLandscapeToolErosion>(this);
568 Вызывает Tool_Erosion->ValidBrushes.Add("BrushSet_Circle")
569 Вызывает Tool_Erosion->ValidBrushes.Add("BrushSet_Alpha")
570 Вызывает Tool_Erosion->ValidBrushes.Add("BrushSet_Pattern")
571 Вызывает LandscapeTools.Add(MoveTemp(Tool_Erosion))
```

<a id="sym-1049533"></a>

## FEdModeLandscape::InitializeTool_HydraErosion

Source/Editor/LandscapeEditor/Private/LandscapeEdModeErosionTools.cpp, строка 574 · function

```
void FEdModeLandscape::InitializeTool_HydraErosion()
```

AST · строки 574–581

```
576 Объявляет — auto Tool_HydraErosion = MakeUnique<FLandscapeToolHydraErosion>(this);
577 Вызывает Tool_HydraErosion->ValidBrushes.Add("BrushSet_Circle")
578 Вызывает Tool_HydraErosion->ValidBrushes.Add("BrushSet_Alpha")
579 Вызывает Tool_HydraErosion->ValidBrushes.Add("BrushSet_Pattern")
580 Вызывает LandscapeTools.Add(MoveTemp(Tool_HydraErosion))
```

<a id="sym-1049534"></a>

## FLandscapeToolMirror::FLandscapeToolMirror

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 35 · function

```
FLandscapeToolMirror::FLandscapeToolMirror(FEdModeLandscape * InEdMode)
```

AST · строки 35–41

```
36 Инициализирует — : EdMode(InEdMode)
38 Объявляет — UMaterialInterface* BaseMirrorPlaneMaterial = LoadObject<UMaterialInterface>(nullptr, TEXT("/Engine/EditorLandscapeResources/MirrorPlaneMaterial.MirrorPlaneMaterial"));
39 Записывает в MirrorPlaneMaterial значение UMaterialInstanceDynamic::Create(BaseMirrorPlaneMaterial, GetTransientPackage())
40 Вызывает MirrorPlaneMaterial->SetScalarParameterValue(FName("LineThickness"), 2.0f)
```

<a id="sym-1049535"></a>

## FLandscapeToolMirror::AddReferencedObjects

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 43 · function

```
void FLandscapeToolMirror::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами MirrorPlaneMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает Collector.AddReferencedObject(MirrorPlaneMaterial)
```

<a id="sym-1049536"></a>

## FLandscapeToolMirror::GetToolName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 48 · function

```
const TCHAR * FLandscapeToolMirror::GetToolName() const
```

Возвращает результат TEXT с аргументами "Mirror". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает TEXT("Mirror")
```

<a id="sym-1049537"></a>

## FLandscapeToolMirror::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 49 · function

```
FText FLandscapeToolMirror::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeTool_Mirror", "Mirror Landscape". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает NSLOCTEXT("UnrealEd", "LandscapeTool_Mirror", "Mirror Landscape")
```

<a id="sym-1049538"></a>

## FLandscapeToolMirror::GetDisplayMessage

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 50 · function

```
FText FLandscapeToolMirror::GetDisplayMessage() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeTool_Mirror_Message", "Copy one side of a landscape to the other side so that you can easily mirror or rotate the landscape geometry along the X or Y axis.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает NSLOCTEXT("UnrealEd", "LandscapeTool_Mirror_Message", "Copy one side of a landscape to the other side so that you can easily mirror or rotate the landscape geometry along the X or Y axis.")
```

<a id="sym-1049539"></a>

## FLandscapeToolMirror::SetEditRenderType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 52 · function

```
void FLandscapeToolMirror::SetEditRenderType()
```

AST · строки 52–52

```
52 Записывает в GLandscapeEditRenderMode значение ELandscapeEditRenderMode::None | (GLandscapeEditRenderMode & ELandscapeEditRenderMode::BitMaskForMask)
```

<a id="sym-1049540"></a>

## FLandscapeToolMirror::SupportsMask

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 53 · function

```
bool FLandscapeToolMirror::SupportsMask() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-1049541"></a>

## FLandscapeToolMirror::GetSupportedTargetType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 55 · function

```
ELandscapeToolTargetType FLandscapeToolMirror::GetSupportedTargetType() const
```

AST · строки 55–58

```
57 Возвращает ELandscapeToolTargetType::Heightmap
```

<a id="sym-1049542"></a>

## FLandscapeToolMirror::GetTargetLayerActionType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 60 · function

```
ELandscapeTargetLayerActionType FLandscapeToolMirror::GetTargetLayerActionType(const ULandscapeLayerInfoObject * InLayerInfo,bool bInIsModifierPressed,bool bInIsAlternateModifierPressed) const
```

AST · строки 60–63

```
62 Возвращает ELandscapeTargetLayerActionType::Normal
```

<a id="sym-1049543"></a>

## FLandscapeToolMirror::EnterTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 65 · function

```
void FLandscapeToolMirror::EnterTool()
```

AST · строки 65–74

```
67 Если (EdMode->UISettings->MirrorPoint == FVector2D::ZeroVector)
69   Вызывает CenterMirrorPoint()
71 Вызывает GLevelEditorModeTools().SetWidgetMode(UE::Widget::WM_Translate)
72 Записывает в SavedCoordSystem значение GLevelEditorModeTools().GetCoordSystem()
73 Вызывает GLevelEditorModeTools().SetCoordSystem(COORD_Local)
```

<a id="sym-1049544"></a>

## FLandscapeToolMirror::ExitTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 76 · function

```
void FLandscapeToolMirror::ExitTool()
```

AST · строки 76–79

```
78 Вызывает GLevelEditorModeTools().SetCoordSystem(SavedCoordSystem)
```

<a id="sym-1049545"></a>

## FLandscapeToolMirror::BeginTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 81 · function

```
bool FLandscapeToolMirror::BeginTool(FEditorViewportClient * ViewportClient,const FLandscapeToolTarget & Target,const FVector & InHitLocation)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 81–84

```
83 Возвращает true
```

<a id="sym-1049546"></a>

## FLandscapeToolMirror::EndTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 86 · function

```
void FLandscapeToolMirror::EndTool(FEditorViewportClient * ViewportClient)
```

AST · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-1049547"></a>

## FLandscapeToolMirror::MouseMove

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 90 · function

```
bool FLandscapeToolMirror::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 90–93

```
92 Возвращает false
```

<a id="sym-1049548"></a>

## FLandscapeToolMirror::InputKey

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 95 · function

```
bool FLandscapeToolMirror::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

AST · строки 95–103

```
97 Если (InKey == EKeys::Enter && InEvent == IE_Pressed)
99   Вызывает ApplyMirror()
102 Возвращает false
```

<a id="sym-1049549"></a>

## FLandscapeToolMirror::InputDelta

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 105 · function

```
bool FLandscapeToolMirror::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

AST · строки 105–118

```
107 Объявляет — const ALandscapeProxy* LandscapeProxy = EdMode->CurrentToolTarget.LandscapeInfo.IsValid() ? EdMode->CurrentToolTarget.LandscapeInfo->GetLandscapeProxy() : nullptr;
108 Если ((LandscapeProxy != nullptr) && (InViewportClient->GetCurrentWidgetAxis() != EAxisList::None))
110   Объявляет — const FTransform LandscapeToWorld = LandscapeProxy->LandscapeActorToWorld();
112   Обновляет EdMode->UISettings->MirrorPoint операцией += с FVector2D(LandscapeToWorld.InverseTransformVector(InDrag))
114   Возвращает true
117 Возвращает false
```

<a id="sym-1049550"></a>

## FLandscapeToolMirror::Render

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 120 · function

```
void FLandscapeToolMirror::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 120–185

```
123 Объявляет — const ULandscapeInfo* const LandscapeInfo = EdMode->CurrentToolTarget.LandscapeInfo.Get();
124 Если (LandscapeInfo == nullptr)
126   Завершает вызов без значения
129 Объявляет — const ALandscapeProxy* const LandscapeProxy = LandscapeInfo->GetLandscapeProxy();
130 Если (LandscapeProxy)
132   Объявляет — const FTransform LandscapeToWorld = LandscapeProxy->LandscapeActorToWorld();
134   Объявляет — int32 MinX, MinY, MaxX, MaxY;
135   Если (LandscapeInfo->GetLandscapeExtent(MinX, MinY, MaxX, MaxY))
137     Объявляет — FVector MirrorPoint3D = FVector((MaxX + MinX) / 2.0f, (MaxY + MinY) / 2.0f, 0);
138     Объявляет — FVector MirrorPlaneScale = FVector(0, 1, 100);
140     Если (EdMode->UISettings->MirrorOp == ELandscapeMirrorOperation::MinusXToPlusX || EdMode->UISettings->MirrorOp == ELandscapeMirrorOperation::PlusXToMinusX || EdMode->UISettings->MirrorOp == ELandscapeMirrorOperation::RotateMinusXToPlusX || EdMode->UISettings->MirrorOp == ELandscapeMirrorOperation::RotatePlusXToMinusX)
145       Записывает в MirrorPoint3D.X значение EdMode->UISettings->MirrorPoint.X
146       Записывает в MirrorPlaneScale.Y значение (MaxY - MinY) / 2.0f
148     Иначе
150       Записывает в MirrorPoint3D.Y значение EdMode->UISettings->MirrorPoint.Y
151       Записывает в MirrorPlaneScale.Y значение (MaxX - MinX) / 2.0f
154     Записывает в MirrorPoint3D.Z значение GetLocalZAtPoint(LandscapeInfo, FMath::RoundToInt32(MirrorPoint3D.X), FMath::RoundToInt32(MirrorPoint3D.Y))
155     Записывает в MirrorPoint3D значение LandscapeToWorld.TransformPosition(MirrorPoint3D)
157     Объявляет — FMatrix Matrix;
158     Если (EdMode->UISettings->MirrorOp == ELandscapeMirrorOperation::MinusYToPlusY || EdMode->UISettings->MirrorOp == ELandscapeMirrorOperation::PlusYToMinusY || EdMode->UISettings->MirrorOp == ELandscapeMirrorOperation::RotateMinusYToPlusY || EdMode->UISettings->MirrorOp == ELandscapeMirrorOperation::RotatePlusYToMinusY)
163       Записывает в Matrix значение FScaleRotationTranslationMatrix(MirrorPlaneScale, FRotator(0, 90, 0), FVector::ZeroVector)
165     Иначе
167       Записывает в Matrix значение FScaleMatrix(MirrorPlaneScale)
170     Обновляет Matrix операцией *= с LandscapeToWorld.ToMatrixWithScale()
171     Вызывает Matrix.SetOrigin(MirrorPoint3D)
174     Записывает в Matrix значение FMatrix(FVector(0, 1, 0), FVector(0, 0, 1), FVector(1, 0, 0), FVector(0, 0, 0)) * Matrix
176     Объявляет — const FBox Box = FBox(FVector(-1, -1, 0), FVector(+1, +1, 0));
177     Вызывает DrawWireBox(PDI, Matrix, Box, FLinearColor::Green, SDPG_World)
179     Объявляет — const float LandscapeScaleRatio = static_cast<float>(LandscapeToWorld.GetScale3D().Z / LandscapeToWorld.GetScale3D().X);
180     Объявляет — FVector2D UVScale = FVector2D(FMath::RoundToFloat(MirrorPlaneScale.Y / 10), FMath::RoundToFloat(MirrorPlaneScale.Z * LandscapeScaleRatio / 10 / 2) * 2);
181     Вызывает MirrorPlaneMaterial->SetVectorParameterValue(FName("GridSize"), FVector(UVScale, 0))
182     Вызывает DrawPlane10x10(PDI, Matrix, 1, FVector2D(0, 0), FVector2D(1, 1), MirrorPlaneMaterial->GetRenderProxy(), SDPG_World)
```

<a id="sym-1049551"></a>

## FLandscapeToolMirror::OverrideSelection

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 187 · function

```
bool FLandscapeToolMirror::OverrideSelection() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 187–190

```
189 Возвращает true
```

<a id="sym-1049552"></a>

## FLandscapeToolMirror::IsSelectionAllowed

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 192 · function

```
bool FLandscapeToolMirror::IsSelectionAllowed(AActor * InActor,bool bInSelection) const
```

AST · строки 192–201

```
195 Если (bInSelection)
197   Возвращает false
200 Возвращает true
```

<a id="sym-1049553"></a>

## FLandscapeToolMirror::UsesTransformWidget

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 203 · function

```
bool FLandscapeToolMirror::UsesTransformWidget() const
```

AST · строки 203–219

```
206 Объявляет — const ULandscapeInfo* const LandscapeInfo = EdMode->CurrentToolTarget.LandscapeInfo.Get();
207 Если (LandscapeInfo == nullptr)
209   Возвращает false
212 Объявляет — const ALandscapeProxy* const LandscapeProxy = LandscapeInfo->GetLandscapeProxy();
213 Если (LandscapeProxy)
215   Возвращает true
218 Возвращает false
```

<a id="sym-1049554"></a>

## FLandscapeToolMirror::GetWidgetAxisToDraw

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 221 · function

```
EAxisList::Type FLandscapeToolMirror::GetWidgetAxisToDraw(UE::Widget::EWidgetMode CheckMode) const
```

AST · строки 221–244

```
223 Если (CheckMode == UE::Widget::WM_Translate)
225   Выбор ветви — switch (EdMode->UISettings->MirrorOp)
227     Ветка ELandscapeMirrorOperation::MinusXToPlusX
228     Ветка ELandscapeMirrorOperation::PlusXToMinusX
229     Ветка ELandscapeMirrorOperation::RotateMinusXToPlusX
230     Ветка ELandscapeMirrorOperation::RotatePlusXToMinusX
231       Возвращает EAxisList::X
232     Ветка ELandscapeMirrorOperation::MinusYToPlusY
233     Ветка ELandscapeMirrorOperation::PlusYToMinusY
234     Ветка ELandscapeMirrorOperation::RotateMinusYToPlusY
235     Ветка ELandscapeMirrorOperation::RotatePlusYToMinusY
236       Возвращает EAxisList::Y
237     Ветка default
238       Вызывает check(0)
239       Возвращает EAxisList::None
243 Возвращает EAxisList::None
```

<a id="sym-1049555"></a>

## FLandscapeToolMirror::GetWidgetLocation

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 246 · function

```
FVector FLandscapeToolMirror::GetWidgetLocation() const
```

AST · строки 246–285

```
248 Объявляет — const ULandscapeInfo* const LandscapeInfo = EdMode->CurrentToolTarget.LandscapeInfo.Get();
249 Если (LandscapeInfo == nullptr)
251   Возвращает FVector::ZeroVector
254 Объявляет — const ALandscapeProxy* const LandscapeProxy = LandscapeInfo->GetLandscapeProxy();
255 Если (LandscapeProxy)
257   Объявляет — const FTransform LandscapeToWorld = LandscapeProxy->LandscapeActorToWorld();
259   Объявляет — int32 MinX, MinY, MaxX, MaxY;
260   Если (!LandscapeInfo->GetLandscapeExtent(MinX, MinY, MaxX, MaxY))
262     Записывает в MinX значение MinY = 0
263     Записывает в MaxX значение MaxY = 0
266   Объявляет — FVector MirrorPoint3D = FVector((MaxX + MinX) / 2.0f, (MaxY + MinY) / 2.0f, 0);
267   Если (EdMode->UISettings->MirrorOp == ELandscapeMirrorOperation::MinusXToPlusX || EdMode->UISettings->MirrorOp == ELandscapeMirrorOperation::PlusXToMinusX || EdMode->UISettings->MirrorOp == ELandscapeMirrorOperation::RotateMinusXToPlusX || EdMode->UISettings->MirrorOp == ELandscapeMirrorOperation::RotatePlusXToMinusX)
272     Записывает в MirrorPoint3D.X значение EdMode->UISettings->MirrorPoint.X
274   Иначе
276     Записывает в MirrorPoint3D.Y значение EdMode->UISettings->MirrorPoint.Y
278   Записывает в MirrorPoint3D.Z значение GetLocalZAtPoint(LandscapeInfo, FMath::RoundToInt32(MirrorPoint3D.X), FMath::RoundToInt32(MirrorPoint3D.Y))
279   Записывает в MirrorPoint3D значение LandscapeToWorld.TransformPosition(MirrorPoint3D)
280   Обновляет MirrorPoint3D.Z операцией += с 1000.f
281   Возвращает MirrorPoint3D
284 Возвращает FVector::ZeroVector
```

<a id="sym-1049556"></a>

## FLandscapeToolMirror::GetWidgetRotation

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 287 · function

```
FMatrix FLandscapeToolMirror::GetWidgetRotation() const
```

AST · строки 287–305

```
289 Если (const ALandscapeProxy* LandscapeProxy = EdMode->CurrentToolTarget.LandscapeInfo.IsValid() ? EdMode->CurrentToolTarget.LandscapeInfo->GetLandscapeProxy() : nullptr)
291   Объявляет — const FTransform LandscapeToWorld = LandscapeProxy->LandscapeActorToWorld();
293   Объявляет — FMatrix Result = FQuatRotationTranslationMatrix(LandscapeToWorld.GetRotation(), FVector::ZeroVector);
294   Если (EdMode->UISettings->MirrorOp == ELandscapeMirrorOperation::PlusXToMinusX || EdMode->UISettings->MirrorOp == ELandscapeMirrorOperation::PlusYToMinusY || EdMode->UISettings->MirrorOp == ELandscapeMirrorOperation::RotatePlusXToMinusX || EdMode->UISettings->MirrorOp == ELandscapeMirrorOperation::RotatePlusYToMinusY)
299     Записывает в Result значение FRotationMatrix(FRotator(0, 180, 0)) * Result
301   Возвращает Result
304 Возвращает FMatrix::Identity
```

<a id="sym-1049557"></a>

## FLandscapeToolMirror::GetLocalZAtPoint

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 308 · function

```
float FLandscapeToolMirror::GetLocalZAtPoint(const ULandscapeInfo * LandscapeInfo,int32 x,int32 y) const
```

AST · строки 308–320

```
311 Объявляет — TSet<ULandscapeComponent*> Components;
312 Вызывает LandscapeInfo->GetComponentsInRegion(x, y, x, y, Components)
313 Если (auto It = Components.CreateConstIterator(); It)
315   Объявляет — ULandscapeComponent* Component = *It;
316   Объявляет — FLandscapeComponentDataInterface DataInterface(Component);
317   Возвращает LandscapeDataAccess::GetLocalHeight(DataInterface.GetHeight(x - Component->SectionBaseX, y - Component->SectionBaseY))
319 Возвращает 0.0f
```

<a id="sym-1049558"></a>

## FLandscapeToolMirror::ApplyMirrorInternal

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 333 · function

```
void FLandscapeToolMirror::ApplyMirrorInternal(TArrayView<const T> SourceData,TArrayView<T> DestData,int32 SourceSizeX,int32 SourceSizeY,int32 DestSizeX,int32 DestSizeY,int32 MirrorPos,int32 BlendWidth)
```

AST · строки 333–516

```
335 Вызывает checkSlow(SourceData.Num() == SourceSizeX * SourceSizeY)
336 Вызывает checkSlow(DestData.Num() == DestSizeX * DestSizeY)
338 Выбор ветви — switch (EdMode->UISettings->MirrorOp)
340   Ветка ELandscapeMirrorOperation::MinusXToPlusX
341   Ветка ELandscapeMirrorOperation::RotateMinusXToPlusX
343     Вызывает checkSlow(SourceSizeY == DestSizeY)
344     Вызывает checkSlow(MirrorPos + BlendWidth + 1 == SourceSizeX)
345     Объявляет — const int32 BlendStart = (DestSizeX - MirrorPos - 1) - BlendWidth;
346     Объявляет — const int32 BlendEnd = BlendStart + 2 * BlendWidth + 1;
347     Объявляет — const int32 Offset = 2 * MirrorPos - DestSizeX + 1;
348     Объявляет — const bool bFlipY = (EdMode->UISettings->MirrorOp == ELandscapeMirrorOperation::RotateMinusXToPlusX);
349     Цикл — for (int32 Y = 0; Y < DestSizeY; ++Y)
351       Объявляет — TArrayView<const T> SourceLine1 = SourceData.Slice(Y * SourceSizeX, SourceSizeX);
352       Объявляет — TArrayView<const T> SourceLine2 = bFlipY ? SourceData.Slice((SourceSizeY - Y - 1) * SourceSizeX, SourceSizeX) : SourceLine1;
353       Объявляет — TArrayView<T> DestLine = DestData.Slice(Y * DestSizeX, DestSizeX);
356       Объявляет — int32 DestX = 0;
357       Цикл — for (int32 SourceX = Offset; DestX < BlendStart; ++DestX, ++SourceX)
359         Записывает в DestLine.GetData()[DestX] значение SourceLine1.GetData()[SourceX]
363       Цикл — for (int32 SourceX1 = BlendStart + Offset, SourceX2 = BlendEnd + Offset - 1; DestX < BlendEnd; ++DestX, ++SourceX1, --SourceX2)
366         Объявляет — const float Frac = (float)(DestX - BlendStart + 1) / (BlendEnd - BlendStart + 1);
367         Объявляет — const float Alpha = FMath::Cos(Frac * PI) * -0.5f + 0.5f;
368         Записывает в DestLine.GetData()[DestX] значение FMath::Lerp(SourceLine1.GetData()[SourceX1], SourceLine2.GetData()[SourceX2], Alpha)
372       Цикл — for (int32 SourceX = BlendStart + Offset - 1; DestX < DestSizeX; ++DestX, --SourceX)
374         Записывает в DestLine.GetData()[DestX] значение SourceLine2.GetData()[SourceX]
378     Выходит из ближайшего цикла или switch — break;
379   Ветка ELandscapeMirrorOperation::PlusXToMinusX
380   Ветка ELandscapeMirrorOperation::RotatePlusXToMinusX
382     Вызывает checkSlow(SourceSizeY == DestSizeY)
383     Объявляет — const int32 BlendStart = (SourceSizeX - MirrorPos - 1) - BlendWidth;
384     Объявляет — const int32 BlendEnd = BlendStart + 2 * BlendWidth + 1;
385     Объявляет — const int32 Offset = 2 * MirrorPos - SourceSizeX + 1;
386     Объявляет — const bool bFlipY = (EdMode->UISettings->MirrorOp == ELandscapeMirrorOperation::RotatePlusXToMinusX);
387     Цикл — for (int32 Y = 0; Y < DestSizeY; ++Y)
389       Объявляет — TArrayView<const T> SourceLine1 = SourceData.Slice(Y * SourceSizeX, SourceSizeX);
390       Объявляет — TArrayView<const T> SourceLine2 = bFlipY ? SourceData.Slice((SourceSizeY - Y - 1) * SourceSizeX, SourceSizeX) : SourceLine1;
391       Объявляет — TArrayView<T> DestLine = DestData.Slice(Y * DestSizeX, DestSizeX);
394       Объявляет — int32 DestX = 0;
395       Цикл — for (int32 SourceX = SourceSizeX - 1; DestX < BlendStart; ++DestX, --SourceX)
397         Записывает в DestLine.GetData()[DestX] значение SourceLine2.GetData()[SourceX]
401       Цикл — for (int32 SourceX1 = BlendStart + Offset, SourceX2 = BlendEnd + Offset - 1; DestX < BlendEnd; ++DestX, ++SourceX1, --SourceX2)
404         Объявляет — const float Frac = (float)(DestX - BlendStart + 1) / (BlendEnd - BlendStart + 1);
405         Объявляет — const float Alpha = FMath::Cos(Frac * PI) * -0.5f + 0.5f;
406         Записывает в DestLine.GetData()[DestX] значение FMath::Lerp(SourceLine2.GetData()[SourceX2], SourceLine1.GetData()[SourceX1], Alpha)
410       Цикл — for (int32 SourceX = BlendEnd + Offset; DestX < DestSizeX; ++DestX, ++SourceX)
412         Записывает в DestLine.GetData()[DestX] значение SourceLine1.GetData()[SourceX]
416     Выходит из ближайшего цикла или switch — break;
417   Ветка ELandscapeMirrorOperation::MinusYToPlusY
418   Ветка ELandscapeMirrorOperation::RotateMinusYToPlusY
420     Вызывает checkSlow(SourceSizeX == DestSizeX)
421     Вызывает checkSlow(MirrorPos + BlendWidth + 1 == SourceSizeY)
422     Объявляет — const int32 BlendStart = (DestSizeY - MirrorPos - 1) - BlendWidth;
423     Объявляет — const int32 BlendEnd = BlendStart + 2 * BlendWidth + 1;
424     Объявляет — const int32 Offset = 2 * MirrorPos - DestSizeY + 1;
425     Объявляет — const bool bFlipX = (EdMode->UISettings->MirrorOp == ELandscapeMirrorOperation::RotateMinusYToPlusY);
428     Объявляет — int32 DestY = 0;
429     Цикл — for (int32 SourceY = Offset; DestY < BlendStart; ++DestY, ++SourceY)
431       Объявляет — TArrayView<const T> SourceLine = SourceData.Slice(SourceY * SourceSizeX, SourceSizeX);
432       Объявляет — TArrayView<T> DestLine = DestData.Slice(DestY * DestSizeX, DestSizeX);
433       Вызывает FMemory::Memcpy(DestLine.GetData(), SourceLine.GetData(), DestSizeX * sizeof(T))
437     Цикл — for (int32 SourceY1 = BlendStart + Offset, SourceY2 = BlendEnd + Offset - 1; DestY < BlendEnd; ++DestY, ++SourceY1, --SourceY2)
440       Объявляет — const float Frac = (float)(DestY - BlendStart + 1) / (BlendEnd - BlendStart + 1);
441       Объявляет — const float Alpha = FMath::Cos(Frac * PI) * -0.5f + 0.5f;
442       Объявляет — TArrayView<const T> SourceLine1 = SourceData.Slice(SourceY1 * SourceSizeX, SourceSizeX);
443       Объявляет — TArrayView<const T> SourceLine2 = SourceData.Slice(SourceY2 * SourceSizeX, SourceSizeX);
444       Объявляет — TArrayView<T> DestLine = DestData.Slice(DestY * DestSizeX, DestSizeX);
445       Цикл — for (int32 DestX = 0; DestX < DestSizeX; ++DestX)
447         Объявляет — const int32 SourceX2 = bFlipX ? (SourceSizeX - DestX - 1) : DestX;
448         Записывает в DestLine.GetData()[DestX] значение FMath::Lerp(SourceLine1.GetData()[DestX], SourceLine2.GetData()[SourceX2], Alpha)
453     Цикл — for (int32 SourceY = BlendStart + Offset - 1; DestY < DestSizeY; ++DestY, --SourceY)
455       Объявляет — TArrayView<const T> SourceLine = SourceData.Slice(SourceY * SourceSizeX, SourceSizeX);
456       Объявляет — TArrayView<T> DestLine = DestData.Slice(DestY * DestSizeX, DestSizeX);
457       Вызывает FMemory::Memcpy(DestLine.GetData(), SourceLine.GetData(), DestSizeX * sizeof(T))
458       Если (bFlipX)
460         Вызывает Algo::Reverse(DestLine)
464     Выходит из ближайшего цикла или switch — break;
465   Ветка ELandscapeMirrorOperation::PlusYToMinusY
466   Ветка ELandscapeMirrorOperation::RotatePlusYToMinusY
468     Вызывает checkSlow(SourceSizeX == DestSizeX)
469     Объявляет — const int32 BlendStart = (SourceSizeY - MirrorPos - 1) - BlendWidth;
470     Объявляет — const int32 BlendEnd = BlendStart + 2 * BlendWidth + 1;
471     Объявляет — const int32 Offset = 2 * MirrorPos - SourceSizeY + 1;
472     Объявляет — const bool bFlipX = (EdMode->UISettings->MirrorOp == ELandscapeMirrorOperation::RotatePlusYToMinusY);
475     Объявляет — int32 DestY = 0;
476     Цикл — for (int32 SourceY = SourceSizeY - 1; DestY < BlendStart; ++DestY, --SourceY)
478       Объявляет — TArrayView<const T> SourceLine = SourceData.Slice(SourceY * SourceSizeX, SourceSizeX);
479       Объявляет — TArrayView<T> DestLine = DestData.Slice(DestY * DestSizeX, DestSizeX);
480       Вызывает FMemory::Memcpy(DestLine.GetData(), SourceLine.GetData(), DestSizeX * sizeof(T))
481       Если (bFlipX)
483         Вызывает Algo::Reverse(DestLine)
488     Цикл — for (int32 SourceY1 = BlendStart + Offset, SourceY2 = BlendEnd + Offset - 1; DestY < BlendEnd; ++DestY, ++SourceY1, --SourceY2)
491       Объявляет — const float Frac = (float)(DestY - BlendStart + 1) / (BlendEnd - BlendStart + 1);
492       Объявляет — const float Alpha = FMath::Cos(Frac * PI) * -0.5f + 0.5f;
493       Объявляет — TArrayView<const T> SourceLine1 = SourceData.Slice(SourceY1 * SourceSizeX, SourceSizeX);
494       Объявляет — TArrayView<const T> SourceLine2 = SourceData.Slice(SourceY2 * SourceSizeX, SourceSizeX);
495       Объявляет — TArrayView<T> DestLine = DestData.Slice(DestY * DestSizeX, DestSizeX);
496       Цикл — for (int32 DestX = 0; DestX < DestSizeX; ++DestX)
498         Объявляет — const int32 SourceX2 = bFlipX ? (SourceSizeX - DestX - 1) : DestX;
499         Записывает в DestLine.GetData()[DestX] значение FMath::Lerp(SourceLine2.GetData()[SourceX2], SourceLine1.GetData()[DestX], Alpha)
504     Цикл — for (int32 SourceY = BlendEnd + Offset; DestY < DestSizeY; ++DestY, ++SourceY)
506       Объявляет — TArrayView<const T> SourceLine = SourceData.Slice(SourceY * SourceSizeX, SourceSizeX);
507       Объявляет — TArrayView<T> DestLine = DestData.Slice(DestY * DestSizeX, DestSizeX);
508       Вызывает FMemory::Memcpy(DestLine.GetData(), SourceLine.GetData(), DestSizeX * sizeof(T))
511     Выходит из ближайшего цикла или switch — break;
512   Ветка default
513     Вызывает check(0)
514     Завершает вызов без значения
```

<a id="sym-1049559"></a>

## FLandscapeToolMirror::ApplyMirror

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 519 · function

```
void FLandscapeToolMirror::ApplyMirror()
```

AST · строки 519–679

```
521 Объявляет — FText Reason;
522 Если (!EdMode->CanEditLayer(&Reason))
524   Вызывает FMessageDialog::Open(EAppMsgType::Ok, Reason)
525   Завершает вызов без значения
527 Объявляет — FScopedTransaction Transaction(LOCTEXT("Mirror_Apply", "Landscape Editing: Mirror Landscape"));
528 Объявляет — FScopedSetLandscapeEditingLayer Scope(EdMode->GetLandscape(), EdMode->GetCurrentLayerGuid(), [&] { EdMode->RequestLayersContentUpdateForceAll(); });
530 Объявляет — const ULandscapeInfo* const LandscapeInfo = EdMode->CurrentToolTarget.LandscapeInfo.Get();
531 Если (LandscapeInfo == nullptr)
533   Завершает вызов без значения
536 Объявляет — const ALandscapeProxy* const LandscapeProxy = LandscapeInfo->GetLandscapeProxy();
537 Если (LandscapeProxy == nullptr)
539   Завершает вызов без значения
542 Объявляет — const FTransform LandscapeToWorld = LandscapeProxy->LandscapeActorToWorld();
543 Объявляет — const FVector2D MirrorPoint = EdMode->UISettings->MirrorPoint;
544 Объявляет — int32 BlendWidth = FMath::Clamp(EdMode->UISettings->MirrorSmoothingWidth, 0, 32768);
546 Объявляет — FLandscapeEditDataInterface LandscapeEdit(EdMode->CurrentToolTarget.LandscapeInfo.Get());
548 Объявляет — int32 MinX, MinY, MaxX, MaxY;
549 Если (!LandscapeInfo->GetLandscapeExtent(MinX, MinY, MaxX, MaxY))
551   Завершает вызов без значения
554 Объявляет — const int32 SizeX = (1 + MaxX - MinX);
555 Объявляет — const int32 SizeY = (1 + MaxY - MinY);
557 Объявляет — int32 SourceMinX, SourceMinY;
558 Объявляет — int32 SourceMaxX, SourceMaxY;
559 Объявляет — int32 DestMinX, DestMinY;
560 Объявляет — int32 DestMaxX, DestMaxY;
561 Объявляет — int32 MirrorPos;
563 Выбор ветви — switch (EdMode->UISettings->MirrorOp)
565   Ветка ELandscapeMirrorOperation::MinusXToPlusX
566   Ветка ELandscapeMirrorOperation::RotateMinusXToPlusX
567   Ветка ELandscapeMirrorOperation::PlusXToMinusX
568   Ветка ELandscapeMirrorOperation::RotatePlusXToMinusX
570     Записывает в MirrorPos значение FMath::RoundToInt32(MirrorPoint.X)
571     Если (MirrorPos <= MinX || MirrorPos >= MaxX)
573       Завершает вызов без значения
575     Объявляет — const int32 MirrorSize = FMath::Max(MaxX - MirrorPos, MirrorPos - MinX);
576     Записывает в BlendWidth значение FMath::Min(BlendWidth, MirrorSize)
577     Если (EdMode->UISettings->MirrorOp == ELandscapeMirrorOperation::MinusXToPlusX || EdMode->UISettings->MirrorOp == ELandscapeMirrorOperation::RotateMinusXToPlusX)
580       Записывает в SourceMinX значение MirrorPos - MirrorSize
581       Записывает в SourceMaxX значение MirrorPos + BlendWidth
582       Записывает в DestMinX значение MirrorPos - BlendWidth - 1
583       Записывает в DestMaxX значение MirrorPos + MirrorSize
585     Иначе
587       Записывает в SourceMinX значение MirrorPos - BlendWidth
588       Записывает в SourceMaxX значение MirrorPos + MirrorSize
589       Записывает в DestMinX значение MirrorPos - MirrorSize
590       Записывает в DestMaxX значение MirrorPos + BlendWidth + 1
592     Записывает в SourceMinY значение MinY
593     Записывает в SourceMaxY значение MaxY
594     Записывает в DestMinY значение MinY
595     Записывает в DestMaxY значение MaxY
596     Обновляет MirrorPos операцией -= с SourceMinX
598     Выходит из ближайшего цикла или switch — break;
599   Ветка ELandscapeMirrorOperation::MinusYToPlusY
600   Ветка ELandscapeMirrorOperation::RotateMinusYToPlusY
601   Ветка ELandscapeMirrorOperation::PlusYToMinusY
602   Ветка ELandscapeMirrorOperation::RotatePlusYToMinusY
604     Записывает в MirrorPos значение FMath::RoundToInt32(MirrorPoint.Y)
605     Если (MirrorPos <= MinY || MirrorPos >= MaxY)
607       Завершает вызов без значения
609     Объявляет — const int32 MirrorSize = FMath::Max(MaxY - MirrorPos, MirrorPos - MinY);
610     Записывает в SourceMinX значение MinX
611     Записывает в SourceMaxX значение MaxX
612     Записывает в DestMinX значение MinX
613     Записывает в DestMaxX значение MaxX
614     Если (EdMode->UISettings->MirrorOp == ELandscapeMirrorOperation::MinusYToPlusY || EdMode->UISettings->MirrorOp == ELandscapeMirrorOperation::RotateMinusYToPlusY)
617       Записывает в SourceMinY значение MirrorPos - MirrorSize
618       Записывает в SourceMaxY значение MirrorPos + BlendWidth
619       Записывает в DestMinY значение MirrorPos - BlendWidth - 1
620       Записывает в DestMaxY значение MirrorPos + MirrorSize
622     Иначе
624       Записывает в SourceMinY значение MirrorPos - BlendWidth
625       Записывает в SourceMaxY значение MirrorPos + MirrorSize
626       Записывает в DestMinY значение MirrorPos - MirrorSize
627       Записывает в DestMaxY значение MirrorPos + BlendWidth + 1
629     Обновляет MirrorPos операцией -= с SourceMinY
631     Выходит из ближайшего цикла или switch — break;
632   Ветка default
633     Вызывает check(0)
634     Завершает вызов без значения
637 Объявляет — const int32 SourceSizeX = SourceMaxX - SourceMinX + 1;
638 Объявляет — const int32 SourceSizeY = SourceMaxY - SourceMinY + 1;
639 Объявляет — const int32 DestSizeX = DestMaxX - DestMinX + 1;
640 Объявляет — const int32 DestSizeY = DestMaxY - DestMinY + 1;
642 Объявляет — TArray<uint16> SourceHeightData, DestHeightData;
643 Вызывает SourceHeightData.AddUninitialized(SourceSizeX * SourceSizeY)
644 Вызывает DestHeightData.AddUninitialized(DestSizeX * DestSizeY)
645 Объявляет — int32 TempMinX = SourceMinX;
646 Объявляет — int32 TempMaxX = SourceMaxX;
647 Объявляет — int32 TempMinY = SourceMinY;
648 Объявляет — int32 TempMaxY = SourceMaxY;
649 Вызывает LandscapeEdit.GetHeightData(TempMinX, TempMinY, TempMaxX, TempMaxY, &SourceHeightData[0], SourceSizeX)
650 Вызывает ApplyMirrorInternal<uint16>(SourceHeightData, DestHeightData, SourceSizeX, SourceSizeY, DestSizeX, DestSizeY, MirrorPos, BlendWidth)
651 Вызывает LandscapeEdit.SetHeightData(DestMinX, DestMinY, DestMaxX, DestMaxY, &DestHeightData[0], DestSizeX, true)
653 Объявляет — TArray<uint8> SourceWeightData, DestWeightData;
654 Вызывает SourceWeightData.AddUninitialized(SourceSizeX * SourceSizeY)
655 Вызывает DestWeightData.AddUninitialized(DestSizeX * DestSizeY)
656 Перебор — for (const auto& LayerSettings : LandscapeInfo->Layers)
658   Объявляет — ULandscapeLayerInfoObject* LayerInfo = LayerSettings.LayerInfoObj;
659   Если (LayerInfo)
661     Записывает в TempMinX значение SourceMinX
662     Записывает в TempMaxX значение SourceMaxX
663     Записывает в TempMinY значение SourceMinY
664     Записывает в TempMaxY значение SourceMaxY
665     Вызывает LandscapeEdit.GetWeightData(LayerInfo, TempMinX, TempMinY, TempMaxX, TempMaxY, &SourceWeightData[0], SourceSizeX)
666     Вызывает ApplyMirrorInternal<uint8>(SourceWeightData, DestWeightData, SourceSizeX, SourceSizeY, DestSizeX, DestSizeY, MirrorPos, BlendWidth)
667     Вызывает LandscapeEdit.SetAlphaData(LayerInfo, DestMinX, DestMinY, DestMaxX, DestMaxY, &DestWeightData[0], DestSizeX, ELandscapeLayerPaintingRestriction::None)
672 Вызывает LandscapeEdit.Flush()
674 Объявляет — TSet<ULandscapeComponent*> Components;
675 Если (LandscapeEdit.GetComponentsInRegion(DestMinX, DestMinY, DestMaxX, DestMaxY, &Components) && Components.Num() > 0)
677   Вызывает EdMode->UpdateLayerUsageInformation()
```

<a id="sym-1049560"></a>

## FLandscapeToolMirror::ApplyMirror::__anonf27432490102

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 528 · function

```
FLandscapeToolMirror::ApplyMirror::__anonf27432490102
```

Лямбда AST · строки 528–528

```
528 Захват лямбды — [&]
528 Вызывает EdMode->RequestLayersContentUpdateForceAll()
```

<a id="sym-1049561"></a>

## FLandscapeToolMirror::CenterMirrorPoint

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 681 · function

```
void FLandscapeToolMirror::CenterMirrorPoint()
```

AST · строки 681–693

```
683 Объявляет — ULandscapeInfo* const LandscapeInfo = EdMode->CurrentToolTarget.LandscapeInfo.Get();
684 Объявляет — int32 MinX, MinY, MaxX, MaxY;
685 Если (LandscapeInfo && LandscapeInfo->GetLandscapeExtent(MinX, MinY, MaxX, MaxY))
687   Записывает в EdMode->UISettings->MirrorPoint значение FVector2D((float)(MinX + MaxX) / 2.0f, (float)(MinY + MaxY) / 2.0f)
689 Иначе
691   Записывает в EdMode->UISettings->MirrorPoint значение FVector2D(0, 0)
```

<a id="sym-1049562"></a>

## FEdModeLandscape::ApplyMirrorTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 696 · function

```
void FEdModeLandscape::ApplyMirrorTool()
```

AST · строки 696–704

```
698 Если (CurrentTool->GetToolName() == FName("Mirror"))
700   Объявляет — FLandscapeToolMirror* MirrorTool = (FLandscapeToolMirror*)CurrentTool;
701   Вызывает MirrorTool->ApplyMirror()
702   Вызывает GEditor->RedrawLevelEditingViewports()
```

<a id="sym-1049563"></a>

## FEdModeLandscape::CenterMirrorTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 706 · function

```
void FEdModeLandscape::CenterMirrorTool()
```

AST · строки 706–714

```
708 Если (CurrentTool->GetToolName() == FName("Mirror"))
710   Объявляет — FLandscapeToolMirror* MirrorTool = (FLandscapeToolMirror*)CurrentTool;
711   Вызывает MirrorTool->CenterMirrorPoint()
712   Вызывает GEditor->RedrawLevelEditingViewports()
```

<a id="sym-1049564"></a>

## FEdModeLandscape::InitializeTool_Mirror

Source/Editor/LandscapeEditor/Private/LandscapeEdModeMirrorTool.cpp, строка 719 · function

```
void FEdModeLandscape::InitializeTool_Mirror()
```

AST · строки 719–724

```
721 Объявляет — auto Tool_Mirror = MakeUnique<FLandscapeToolMirror>(this);
722 Вызывает Tool_Mirror->ValidBrushes.Add("BrushSet_Dummy")
723 Вызывает LandscapeTools.Add(MoveTemp(Tool_Mirror))
```

<a id="sym-1049565"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY(LogLandscapeTools)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1049566"></a>

## FLandscapeToolPaintBase::FLandscapeToolPaintBase

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 55 · function

```
FLandscapeToolPaintBase::FLandscapeToolPaintBase(FEdModeLandscape * InEdMode)
```

AST · строки 55–58

```
56 Инициализирует — : Super(InEdMode)
57 Пустое тело функции.
```

<a id="sym-1049567"></a>

## FLandscapeToolPaintBase::GetSupportedTargetType

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 60 · function

```
ELandscapeToolTargetType FLandscapeToolPaintBase::GetSupportedTargetType() const
```

AST · строки 60–63

```
62 Возвращает TToolTarget::TargetType
```

<a id="sym-1049568"></a>

## FLandscapeToolPaintBase::GetTargetLayerActionType

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 65 · function

```
ELandscapeTargetLayerActionType FLandscapeToolPaintBase::GetTargetLayerActionType(const ULandscapeLayerInfoObject * InLayerInfo,bool bInIsModifierPressed,bool bInIsAlternateModifierPressed) const
```

AST · строки 65–69

```
68 Возвращает this->EdMode->CurrentToolTarget.GetLayerInfos().Contains(InLayerInfo) ? ELandscapeTargetLayerActionType::Normal : ELandscapeTargetLayerActionType::None
```

<a id="sym-1049569"></a>

## FLandscapeToolStrokePaintBase::FLandscapeToolStrokePaintBase

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 83 · function

```
FLandscapeToolStrokePaintBase::FLandscapeToolStrokePaintBase(FEdModeLandscape * InEdMode,FEditorViewportClient * InViewportClient,const FLandscapeToolTarget & InTarget)
```

AST · строки 83–97

```
84 Инициализирует — : Super(InEdMode, InViewportClient, InTarget)
86 Объявляет — const ULandscapeSettings* Settings = GetDefault<ULandscapeSettings>();
87 Записывает в PaintStrengthGamma значение Settings->PaintStrengthGamma
88 Записывает в bDisablePaintingStartupSlowdown значение Settings->bDisablePaintingStartupSlowdown
91 Объявляет — TArray<ULandscapeLayerInfoObject*> AffectedLayerInfos = InTarget.GetLayerInfos();
92 Вызывает PerTargetLayerCache.Reserve(AffectedLayerInfos.Num())
93 Перебор — for (ULandscapeLayerInfoObject* LayerInfo : AffectedLayerInfos)
95   Вызывает PerTargetLayerCache.Add(LayerInfo, CacheType(InTarget.LandscapeInfo.Get(), LayerInfo))
```

<a id="sym-1049570"></a>

## FLandscapeToolStrokePaintBase::GetStrength

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 99 · function

```
float FLandscapeToolStrokePaintBase::GetStrength(const ULandscapeEditorObject * UISettings) const
```

AST · строки 99–105

```
102 Возвращает (ToolTarget::TargetType == ELandscapeToolTargetType::Heightmap) ? UISettings->GetCurrentToolStrength() : FMath::Pow(UISettings->GetCurrentToolStrength(), PaintStrengthGamma)
```

<a id="sym-1049571"></a>

## FLandscapeToolStrokePaintBase::GetCacheForTargetLayer

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 107 · function

```
CacheType & FLandscapeToolStrokePaintBase::GetCacheForTargetLayer(ULandscapeLayerInfoObject * InLayerInfo)
```

Границы Ctags · строки 107–113

```
109 Вызывает checkf((ToolTarget::TargetType == ELandscapeToolTargetType::Heightmap) ^ (InLayerInfo != nullptr), TEXT("Heightmap type requires no target layer, weightmap type requires one"))
110 Объявляет — CacheType* Cache = PerTargetLayerCache.Find(InLayerInfo);
111 Вызывает check(Cache != nullptr)
112 Возвращает *Cache
```

<a id="sym-1049572"></a>

## FLandscapeToolStrokePaint::FAffectedTargetLayer::FAffectedTargetLayer

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 134 · function

```
FLandscapeToolStrokePaint::FAffectedTargetLayer::FAffectedTargetLayer(ULandscapeLayerInfoObject * InLayer,bool bInInverted)
```

AST · строки 134–137

```
135 Инициализирует — : Layer(InLayer) , bInverted(bInInverted)
137 Пустое тело функции.
```

<a id="sym-1049573"></a>

## FLandscapeToolStrokePaint::FAffectedTargetLayer::GetLayer

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 139 · function

```
ULandscapeLayerInfoObject * FLandscapeToolStrokePaint::FAffectedTargetLayer::GetLayer() const
```

AST · строки 139–142

```
141 Возвращает Layer
```

<a id="sym-1049574"></a>

## FLandscapeToolStrokePaint::FAffectedTargetLayer::IsInverted

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 144 · function

```
bool FLandscapeToolStrokePaint::FAffectedTargetLayer::IsInverted() const
```

AST · строки 144–147

```
146 Возвращает bInverted
```

<a id="sym-1049575"></a>

## FLandscapeToolStrokePaint::FAffectedTargetLayer::GetTargetLayerActionType

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 149 · function

```
ELandscapeTargetLayerActionType FLandscapeToolStrokePaint::FAffectedTargetLayer::GetTargetLayerActionType(bool bInvertRequested,bool bInExclusivePaintingRequested) const
```

AST · строки 149–166

```
152 Если (!bInExclusivePaintingRequested && bInverted)
154   Возвращает ELandscapeTargetLayerActionType::None
158 Если (bInvertRequested && bInverted)
160   Возвращает ELandscapeTargetLayerActionType::None
164 Объявляет — const bool bLayerInvert = bInvertRequested || bInverted;
165 Возвращает bLayerInvert ? ELandscapeTargetLayerActionType::Inverted : ELandscapeTargetLayerActionType::Normal
```

<a id="sym-1049576"></a>

## FLandscapeToolStrokePaint::FLandscapeToolStrokePaint

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 175 · function

```
FLandscapeToolStrokePaint::FLandscapeToolStrokePaint(FEdModeLandscape * InEdMode,FEditorViewportClient * InViewportClient,const FLandscapeToolTarget & InTarget)
```

AST · строки 175–196

```
176 Инициализирует — : Super(InEdMode, InViewportClient, InTarget) , bIsAllowListMode(EdMode->UISettings->PaintingRestriction == ELandscapeLayerPaintingRestriction::UseComponentAllowList && (InViewportClient->Viewport->KeyState(EKeys::Equals) || InViewportClient->Viewport->KeyState(EKeys::Hyphen))) , bAddToAllowList(bIsAllowListMode && InViewportClient->Viewport->KeyState(EKeys::Equals)) , AllAffectedTargetLayers(GetAffectedTargetLayersForTarget(InTarget))
184 Перебор — for (const FAffectedTargetLayer& AffectedTargetLayer : AllAffectedTargetLayers)
186   Если (AffectedTargetLayer.IsInverted())
188     Вызывает check(!this->PerTargetLayerCache.Contains(AffectedTargetLayer.GetLayer()))
189     Вызывает AlternatePerTargetLayerCache.Add(AffectedTargetLayer.GetLayer(), CacheType(InTarget.LandscapeInfo.Get(), AffectedTargetLayer.GetLayer()))
191   Иначе
193     Вызывает check(this->PerTargetLayerCache.Contains(AffectedTargetLayer.GetLayer()))
```

<a id="sym-1049577"></a>

## FLandscapeToolStrokePaint::GetAffectedTargetLayersForTarget

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 198 · function

```
TArray<FAffectedTargetLayer> FLandscapeToolStrokePaint::GetAffectedTargetLayersForTarget(const FLandscapeToolTarget & InTarget)
```

AST · строки 198–229

```
200 Если (!InTarget.LandscapeInfo.IsValid())
202   Возвращает {}
205 Объявляет — TArray<FAffectedTargetLayer> AffectedTargetLayers;
206 Объявляет — TSet<ULandscapeLayerInfoObject*> TargetedLayerInfos(InTarget.GetLayerInfos());
207 Вызывает Algo::Transform(TargetedLayerInfos, AffectedTargetLayers, [](ULandscapeLayerInfoObject* InLayer) { return FAffectedTargetLayer(InLayer, /*bInInverted = */false); })
209 Объявляет — TArray<FTargetLayerBlendGroup> BlendGroups = InTarget.LandscapeInfo->GetTargetLayerBlendGroups();
211 Перебор — for (ULandscapeLayerInfoObject* TargetLayerInfo : TargetedLayerInfos)
213   Объявляет — TOptional<FTargetLayerBlendGroup> BlendGroup = InTarget.LandscapeInfo->GetBlendGroupForTargetLayer(TargetLayerInfo);
214   Если (BlendGroup.IsSet())
217     Перебор — for (TObjectPtr<ULandscapeLayerInfoObject> LayerInfo : BlendGroup->GetTargetLayers())
219       Если (!TargetedLayerInfos.Contains(LayerInfo))
221         Вызывает check(!AffectedTargetLayers.ContainsByPredicate([LayerInfo](const FAffectedTargetLayer& InLayer){ return InLayer.GetLayer() == LayerInfo; }))
222         Вызывает AffectedTargetLayers.Emplace(LayerInfo, /*bInInverted = */true)
228 Возвращает AffectedTargetLayers
```

<a id="sym-1049578"></a>

## FLandscapeToolStrokePaint::GetAffectedTargetLayersForTarget::__anonad4bb29d0102

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 207 · function

```
FLandscapeToolStrokePaint::GetAffectedTargetLayersForTarget::__anonad4bb29d0102(ULandscapeLayerInfoObject* InLayer)
```

Лямбда AST · строки 207–207

```
207 Захват лямбды — []
207 Возвращает FAffectedTargetLayer(InLayer, /*bInInverted = */false)
```

<a id="sym-1049579"></a>

## FLandscapeToolStrokePaint::GetAffectedTargetLayersForTarget::__anonad4bb29d0202

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 221 · function

```
FLandscapeToolStrokePaint::GetAffectedTargetLayersForTarget::__anonad4bb29d0202(const FAffectedTargetLayer& InLayer)
```

Лямбда AST · строки 221–221

```
221 Захват лямбды — [LayerInfo]
221 Возвращает InLayer.GetLayer() == LayerInfo
```

<a id="sym-1049580"></a>

## FLandscapeToolStrokePaint::IsExclusivePaintingRequested

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 231 · function

```
bool FLandscapeToolStrokePaint::IsExclusivePaintingRequested(const ULandscapeEditorObject * UISettings,bool bInAlternateModifierPressed)
```

AST · строки 231–256

```
233 Выбор ветви — switch (UISettings->WeightBlendedTargetLayerPaintMode)
235   Ветка ELandscapeWeightBlendPaintMode::ExclusiveRequiresCtrl
237     Возвращает bInAlternateModifierPressed
239   Ветка ELandscapeWeightBlendPaintMode::ExclusiveRequiresNoCtrl
241     Возвращает !bInAlternateModifierPressed
243   Ветка ELandscapeWeightBlendPaintMode::ForceExclusive
245     Возвращает true
247   Ветка ELandscapeWeightBlendPaintMode::ForceNonExclusive
249     Возвращает false
251   Ветка default
252     Вызывает checkNoEntry()
255 Возвращает false
```

<a id="sym-1049581"></a>

## FLandscapeToolStrokePaint::Apply

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 258 · function

```
void FLandscapeToolStrokePaint::Apply(FEditorViewportClient * ViewportClient,FLandscapeBrush * Brush,const ULandscapeEditorObject * UISettings,const TArray<FLandscapeToolInteractorPosition> & InteractorPositions)
```

AST · строки 258–448

```
260 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLandscapeToolStrokePaint_Apply)
262 Если (!this->LandscapeInfo)
264   Завершает вызов без значения
268 Объявляет — const bool bInvert = InteractorPositions.Last().bModifierPressed;
269 Объявляет — const bool bExclusivePaintingRequested = IsExclusivePaintingRequested(UISettings, InteractorPositions.Last().bAlternateModifierPressed);
270 Вызывает UE_LOGF(LogLandscapeTools, VeryVerbose, "bInvert = %d, bExclusivePaintingRequested = %d", bInvert, bExclusivePaintingRequested)
273 Если (bIsAllowListMode)
276   Объявляет — FLandscapeBrush::FOverlapInfo OverlapInfo = Brush->GetOverlapInfo(InteractorPositions);
277   Если (!OverlapInfo)
279     Завершает вызов без значения
282   Объявляет — TSet<ULandscapeLayerInfoObject*> SelectedLayers;
283   Вызывает PerTargetLayerCache.GetKeys(SelectedLayers)
285   Объявляет — TSet<ULandscapeComponent*> SelectedComponents = OverlapInfo.OverlappedLoadedComponents;
287   Перебор — for (ULandscapeComponent* Component : SelectedComponents)
289     Перебор — for (ULandscapeLayerInfoObject* LayerInfo : SelectedLayers)
291       Если (bAddToAllowList && !Component->LayerAllowList.Contains(LayerInfo))
293         Вызывает Component->Modify()
294         Вызывает Component->LayerAllowList.Add(LayerInfo)
296       Иначе
296         Если (!bAddToAllowList && Component->LayerAllowList.Contains(LayerInfo))
298           Вызывает Component->Modify()
299           Объявляет — FLandscapeEditDataInterface LandscapeEdit(LandscapeInfo);
300           Вызывает Component->LayerAllowList.RemoveSingle(LayerInfo)
301           Вызывает Component->DeleteLayer(LayerInfo, LandscapeEdit)
306   Завершает вызов без значения
310 Объявляет — FLandscapeBrushData BrushInfo = Brush->ApplyBrush(InteractorPositions);
311 Если (!BrushInfo)
313   Завершает вызов без значения
316 Объявляет — int32 X1, Y1, X2, Y2;
317 Вызывает BrushInfo.GetInclusiveBounds(X1, Y1, X2, Y2)
320 Объявляет — float Pressure = ViewportClient->Viewport->IsPenActive() ? ViewportClient->Viewport->GetTabletPressure() : 1.0f;
322 Объявляет — const bool bUseWeightTargetValue = UISettings->bUseWeightTargetValue;
323 Объявляет — const bool bCacheOriginalData = !bUseWeightTargetValue;
325 Перебор — for (const FAffectedTargetLayer& AffectedLayer : AllAffectedTargetLayers)
327   Объявляет — const ELandscapeTargetLayerActionType LayerActionType = AffectedLayer.GetTargetLayerActionType(bInvert, bExclusivePaintingRequested);
328   Если (LayerActionType == ELandscapeTargetLayerActionType::None)
330     Переходит к следующей итерации — continue;
333   Объявляет — CacheType* Cache = AffectedLayer.IsInverted() ? AlternatePerTargetLayerCache.Find(AffectedLayer.GetLayer()) : this->PerTargetLayerCache.Find(AffectedLayer.GetLayer());
334   Вызывает check(Cache != nullptr)
336   Объявляет — TMap<FIntPoint, float>& TotalInfluenceMap = PerTargetTotalInfluenceMap.FindOrAdd(AffectedLayer.GetLayer());
338   Если (!Cache->CacheData(X1, Y1, X2, Y2, bCacheOriginalData))
340     Переходит к следующей итерации — continue;
344   Объявляет — TArray<ValueType> Data;
345   Вызывает Cache->GetCachedData(X1, Y1, X2, Y2, Data)
348   Объявляет — TArray<ValueType>* SourceDataArrayPtr = &Data;
349   Объявляет — TArray<ValueType> OriginalData;
351   Если (!bUseWeightTargetValue)
356     Вызывает Cache->GetOriginalData(X1, Y1, X2, Y2, OriginalData)
357     Записывает в SourceDataArrayPtr значение &OriginalData
359     Цикл — for (int32 Y = Y1; Y <= Y2; Y++)
361       Объявляет — ValueType* DataScanline = Data.GetData() + (Y - Y1) * (X2 - X1 + 1) + (0 - X1);
362       Объявляет — ValueType* OriginalDataScanline = OriginalData.GetData() + (Y - Y1) * (X2 - X1 + 1) + (0 - X1);
363       Цикл — for (int32 X = X1; X <= X2; X++)
365         Объявляет — ValueType& SourceValue = OriginalDataScanline[X];
366         Объявляет — ValueType& CurrentValue = DataScanline[X];
367         Если (bDisablePaintingStartupSlowdown)
369           Записывает в SourceValue значение CurrentValue
371         Иначе
373           Объявляет — float VertexInfluence = TotalInfluenceMap.FindRef(FIntPoint(X, Y));
374           Записывает в SourceValue значение FMath::Lerp(SourceValue, CurrentValue, FMath::Min<float>(VertexInfluence * 0.05f, 1.0f))
381   Объявляет — const float AdjustedStrength = ToolTarget::StrengthMultiplier(this->LandscapeInfo, UISettings->GetCurrentToolBrushRadius());
382   Объявляет — float PaintStrength = this->GetStrength(UISettings) * Pressure * AdjustedStrength;
384   Объявляет — ValueType DestValue = FWeightmapToolTarget::CacheClass::ClampValue(static_cast<int32>(255.0f * UISettings->WeightTargetValue));
390   Если (PaintStrength <= 0.0f)
392     Переходит к следующей итерации — continue;
397   Объявляет — const bool bUseWeightTargetValueForLayer = (LayerActionType == ELandscapeTargetLayerActionType::Inverted) ? false : bUseWeightTargetValue;
398   Если (!bUseWeightTargetValueForLayer)
400     Записывает в PaintStrength значение FMath::Max(PaintStrength, 1.0f)
404   Цикл — for (int32 Y = BrushInfo.GetBounds().Min.Y; Y < BrushInfo.GetBounds().Max.Y; Y++)
406     Объявляет — const float* BrushScanline = BrushInfo.GetDataPtr(FIntPoint(0, Y));
407     Объявляет — ValueType* DataScanline = Data.GetData() + (Y - Y1) * (X2 - X1 + 1) + (0 - X1);
408     Объявляет — ValueType* SourceDataScanline = SourceDataArrayPtr->GetData() + (Y - Y1) * (X2 - X1 + 1) + (0 - X1);
410     Цикл — for (int32 X = BrushInfo.GetBounds().Min.X; X < BrushInfo.GetBounds().Max.X; X++)
412       Объявляет — const FIntPoint Key = FIntPoint(X, Y);
413       Объявляет — const float BrushValue = BrushScanline[X];
416       Объявляет — float VertexInfluence = TotalInfluenceMap.FindRef(Key);
417       Вызывает TotalInfluenceMap.Add(Key, VertexInfluence + BrushValue)
419       Объявляет — float PaintAmount = BrushValue * PaintStrength;
420       Объявляет — ValueType& CurrentValue = DataScanline[X];
421       Объявляет — const ValueType& SourceValue = SourceDataScanline[X];
423       Если (bUseWeightTargetValueForLayer)
425         Записывает в CurrentValue значение FMath::Lerp(CurrentValue, DestValue, PaintAmount / AdjustedStrength)
427       Иначе
429         Объявляет — const int32 IntPaintAmount = FMath::RoundToInt(PaintAmount);
430         Если (LayerActionType == ELandscapeTargetLayerActionType::Inverted)
432           Записывает в CurrentValue значение CacheType::ClampValue(FMath::Min<int32>(SourceValue - IntPaintAmount, CurrentValue))
434         Иначе
436           Записывает в CurrentValue значение CacheType::ClampValue(FMath::Max<int32>(SourceValue + IntPaintAmount, CurrentValue))
442   Вызывает Cache->SetCachedData(X1, Y1, X2, Y2, Data, UISettings->PaintingRestriction)
443   Вызывает Cache->Flush()
447 Вызывает this->LandscapeInfo->DirtyRuntimeVirtualTextureForLandscapeArea(X1, Y1, X2, Y2)
```

<a id="sym-1049582"></a>

## FLandscapeToolPaint::FLandscapeToolPaint

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 473 · function

```
FLandscapeToolPaint::FLandscapeToolPaint(FEdModeLandscape * InEdMode)
```

AST · строки 473–476

```
474 Инициализирует — : Super(InEdMode)
475 Пустое тело функции.
```

<a id="sym-1049583"></a>

## FLandscapeToolPaint::GetToolName

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 478 · function

```
const TCHAR * FLandscapeToolPaint::GetToolName() const
```

Возвращает результат TEXT с аргументами "Paint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–478

```
478 Возвращает TEXT("Paint")
```

<a id="sym-1049584"></a>

## FLandscapeToolPaint::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 479 · function

```
FText FLandscapeToolPaint::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Paint", "Paint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–479

```
479 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Paint", "Paint")
```

<a id="sym-1049585"></a>

## FLandscapeToolPaint::GetDisplayMessage

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 480 · function

```
FText FLandscapeToolPaint::GetDisplayMessage() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Paint_Message", "The Paint tool increases or decreases the weight of the Material layer being applied to the Landscape.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 480–480

```
480 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Paint_Message", "The Paint tool increases or decreases the weight of the Material layer being applied to the Landscape.")
```

<a id="sym-1049586"></a>

## FLandscapeToolPaint::EnterTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 482 · function

```
void FLandscapeToolPaint::EnterTool()
```

AST · строки 482–490

```
484 Если (EdMode->UISettings->PaintingRestriction == ELandscapeLayerPaintingRestriction::UseComponentAllowList)
486   Вызывает EdMode->UISettings->UpdateComponentLayerAllowList()
489 Вызывает Super::EnterTool()
```

<a id="sym-1049587"></a>

## FLandscapeToolPaint::GetTargetLayerActionType

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 492 · function

```
ELandscapeTargetLayerActionType FLandscapeToolPaint::GetTargetLayerActionType(const ULandscapeLayerInfoObject * InLayerInfo,bool bInIsModifierPressed,bool bInIsAlternateModifierPressed) const
```

AST · строки 492–505

```
494 Объявляет — const bool bInvertRequested = bInIsModifierPressed;
495 Объявляет — const bool bExclusivePaintingRequested = FLandscapeToolStrokePaint::IsExclusivePaintingRequested(this->EdMode->UISettings, bInIsAlternateModifierPressed);
497 Объявляет — const TArray<FLandscapeToolStrokePaint::FAffectedTargetLayer> AffectedTargetLayers = FLandscapeToolStrokePaint::GetAffectedTargetLayersForTarget(this->EdMode->CurrentToolTarget);
498 Объявляет — const FLandscapeToolStrokePaint::FAffectedTargetLayer* AffectedLayer = AffectedTargetLayers.FindByPredicate([InLayerInfo](const FLandscapeToolStrokePaint::FAffectedTargetLayer& InAffectedLayer) { return InAffectedLayer.GetLayer() == InLayerInfo; });
502 Возвращает AffectedLayer ? AffectedLayer->GetTargetLayerActionType(bInvertRequested, bExclusivePaintingRequested) : ELandscapeTargetLayerActionType::None
```

<a id="sym-1049588"></a>

## FLandscapeToolPaint::GetTargetLayerActionType::__anonad4bb29d0302

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 499 · function

```
FLandscapeToolPaint::GetTargetLayerActionType::__anonad4bb29d0302(const FLandscapeToolStrokePaint::FAffectedTargetLayer& InAffectedLayer)
```

Лямбда AST · строки 499–501

```
498 Захват лямбды — [InLayerInfo]
500 Возвращает InAffectedLayer.GetLayer() == InLayerInfo
```

<a id="sym-1049589"></a>

## FLandscapeToolStrokeErase::FLandscapeToolStrokeErase

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 519 · function

```
FLandscapeToolStrokeErase::FLandscapeToolStrokeErase(FEdModeLandscape * InEdMode,FEditorViewportClient * InViewportClient,const FLandscapeToolTarget & InTarget)
```

AST · строки 519–521

```
520 Инициализирует — : Super(InEdMode, InViewportClient, InTarget)
521 Пустое тело функции.
```

<a id="sym-1049590"></a>

## FLandscapeToolStrokeErase::Apply

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 523 · function

```
void FLandscapeToolStrokeErase::Apply(FEditorViewportClient * ViewportClient,FLandscapeBrush * Brush,const ULandscapeEditorObject * UISettings,const TArray<FLandscapeToolInteractorPosition> & InteractorPositions)
```

AST · строки 523–595

```
525 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLandscapeToolStrokeErase_Apply)
527 Если (!this->LandscapeInfo)
529   Завершает вызов без значения
533 Объявляет — FLandscapeBrushData BrushInfo = Brush->ApplyBrush(InteractorPositions);
534 Если (!BrushInfo)
536   Завершает вызов без значения
539 Объявляет — int32 X1, Y1, X2, Y2;
540 Вызывает BrushInfo.GetInclusiveBounds(X1, Y1, X2, Y2)
543 Объявляет — float Pressure = ViewportClient->Viewport->IsPenActive() ? ViewportClient->Viewport->GetTabletPressure() : 1.0f;
546 Обновляет X1 операцией -= с 1
547 Обновляет Y1 операцией -= с 1
548 Обновляет X2 операцией += с 1
549 Обновляет Y2 операцией += с 1
552 Объявляет — CacheType& Cache = GetCacheForTargetLayer(/*InLayerInfo = */nullptr);
553 Если (!Cache.CacheData(X1, Y1, X2, Y2))
555   Завершает вызов без значения
558 Объявляет — TArray<ValueType> Data;
559 Вызывает Cache.GetCachedData(X1, Y1, X2, Y2, Data)
561 Объявляет — static const ValueType FlattenHeight = LandscapeDataAccess::GetTexHeight(0.f);
564 Цикл — for (int32 Y = BrushInfo.GetBounds().Min.Y; Y < BrushInfo.GetBounds().Max.Y; Y++)
566   Объявляет — const float* BrushScanline = BrushInfo.GetDataPtr(FIntPoint(0, Y));
567   Объявляет — ValueType* DataScanline = Data.GetData() + (Y - Y1) * (X2 - X1 + 1) + (0 - X1);
569   Цикл — for (int32 X = BrushInfo.GetBounds().Min.X; X < BrushInfo.GetBounds().Max.X; X++)
571     Объявляет — const float BrushValue = BrushScanline[X];
573     Если (BrushValue > 0.0f)
575       Объявляет — float Strength = FMath::Clamp<float>(BrushValue * UISettings->GetCurrentToolStrength() * Pressure, 0.0f, 1.0f);
577       Объявляет — int32 Delta = DataScanline[X] - FlattenHeight;
578       Если (Delta > 0)
580         Записывает в DataScanline[X] значение static_cast<ValueType>(FMath::FloorToInt(FMath::Lerp((float)DataScanline[X], (float)FlattenHeight, Strength)))
582       Иначе
584         Записывает в DataScanline[X] значение static_cast<ValueType>(FMath::CeilToInt(FMath::Lerp((float)DataScanline[X], (float)FlattenHeight, Strength)))
590 Вызывает Cache.SetCachedData(X1, Y1, X2, Y2, Data, UISettings->PaintingRestriction)
591 Вызывает Cache.Flush()
594 Вызывает this->LandscapeInfo->DirtyRuntimeVirtualTextureForLandscapeArea(X1, Y1, X2, Y2)
```

<a id="sym-1049591"></a>

## FLandscapeToolStrokeSculpt::FLandscapeToolStrokeSculpt

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 610 · function

```
FLandscapeToolStrokeSculpt::FLandscapeToolStrokeSculpt(FEdModeLandscape * InEdMode,FEditorViewportClient * InViewportClient,const FLandscapeToolTarget & InTarget)
```

AST · строки 610–612

```
611 Инициализирует — : Super(InEdMode, InViewportClient, InTarget)
612 Пустое тело функции.
```

<a id="sym-1049592"></a>

## FLandscapeToolStrokeSculpt::SetEditLayer

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 614 · function

```
void FLandscapeToolStrokeSculpt::SetEditLayer(const FGuid & EditLayerGUID)
```

AST · строки 614–619

```
617 Объявляет — CacheType& Cache = GetCacheForTargetLayer(/*InLayerInfo = */nullptr);
618 Вызывает Cache.DataAccess.SetEditLayer(EditLayerGUID)
```

<a id="sym-1049593"></a>

## FLandscapeToolStrokeSculpt::Apply

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 621 · function

```
void FLandscapeToolStrokeSculpt::Apply(FEditorViewportClient * ViewportClient,FLandscapeBrush * Brush,const ULandscapeEditorObject * UISettings,const TArray<FLandscapeToolInteractorPosition> & InteractorPositions)
```

AST · строки 621–838

```
623 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLandscapeToolStrokeSculpt_Apply)
625 Если (!this->LandscapeInfo)
627   Завершает вызов без значения
631 Объявляет — const bool bInvert = InteractorPositions.Last().bModifierPressed;
632 Вызывает UE_LOGF(LogLandscapeTools, VeryVerbose, "bInvert = %d", bInvert)
635 Объявляет — FLandscapeBrushData BrushInfo = Brush->ApplyBrush(InteractorPositions);
636 Если (!BrushInfo)
638   Завершает вызов без значения
641 Объявляет — int32 X1, Y1, X2, Y2;
642 Вызывает BrushInfo.GetInclusiveBounds(X1, Y1, X2, Y2)
645 Объявляет — float Pressure = ViewportClient->Viewport->IsPenActive() ? ViewportClient->Viewport->GetTabletPressure() : 1.0f;
648 Обновляет X1 операцией -= с 1
649 Обновляет Y1 операцией -= с 1
650 Обновляет X2 операцией += с 1
651 Обновляет Y2 операцией += с 1
654 Объявляет — CacheType& Cache = GetCacheForTargetLayer(/*InLayerInfo = */nullptr);
655 Если (!Cache.CacheData(X1, Y1, X2, Y2))
657   Завершает вызов без значения
660 Объявляет — bool bUseClayBrush = UISettings->bUseClayBrush;
663 Объявляет — TArray<ValueType> Data;
664 Вызывает Cache.GetCachedData(X1, Y1, X2, Y2, Data)
667 Объявляет — TArray<ValueType>* SourceDataArrayPtr = &Data;
669 Объявляет — FMatrix ToWorld = ToolTarget::ToWorldMatrix(this->LandscapeInfo);
670 Объявляет — FMatrix FromWorld = ToolTarget::FromWorldMatrix(this->LandscapeInfo);
673 Объявляет — const float AdjustedStrength = ToolTarget::StrengthMultiplier(this->LandscapeInfo, UISettings->GetCurrentToolBrushRadius());
675 Объявляет — float SculptStrength = UISettings->GetCurrentToolStrength() * Pressure * AdjustedStrength;
676 Объявляет — const float DeltaTime = FMath::Min<float>(static_cast<float>(FApp::GetDeltaTime()), 0.1f);
677 Обновляет SculptStrength операцией *= с DeltaTime * 3.0f
679 Если (SculptStrength <= 0.0f)
681   Завершает вызов без значения
684 Если (!bUseClayBrush)
686   Записывает в SculptStrength значение FMath::Max(SculptStrength, 1.0f)
689 Объявляет — FPlane BrushPlane(ForceInit);
690 Объявляет — TArray<FVector> Normals;
692 Если (bUseClayBrush)
694   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ComputeClayBrush)
697   Вызывает Normals.Empty(SourceDataArrayPtr->Num())
698   Вызывает Normals.AddZeroed(SourceDataArrayPtr->Num())
700   Цикл — for (int32 Y = Y1; Y < Y2; Y++)
702     Объявляет — ValueType* SourceDataScanline_0 = SourceDataArrayPtr->GetData() + (Y - Y1) * (X2 - X1 + 1) + (0 - X1);
703     Объявляет — ValueType* SourceDataScanline_1 = SourceDataArrayPtr->GetData() + (Y - Y1) * (X2 - X1 + 1) + (0 - X1);
704     Объявляет — FVector* NormalsScanline_0 = Normals.GetData() + (Y - Y1) * (X2 - X1 + 1) + (0 - X1);
705     Объявляет — FVector* NormalsScanline_1 = Normals.GetData() + (Y + 1 - Y1) * (X2 - X1 + 1) + (0 - X1);
706     Цикл — for (int32 X = X1; X < X2; X++)
708       Объявляет — FVector Vert00 = ToWorld.TransformPosition(FVector((float)X + 0.0f, (float)Y + 0.0f, SourceDataScanline_0[X + 0]));
709       Объявляет — FVector Vert01 = ToWorld.TransformPosition(FVector((float)X + 0.0f, (float)Y + 1.0f, SourceDataScanline_1[X + 0]));
710       Объявляет — FVector Vert10 = ToWorld.TransformPosition(FVector((float)X + 1.0f, (float)Y + 0.0f, SourceDataScanline_0[X + 1]));
711       Объявляет — FVector Vert11 = ToWorld.TransformPosition(FVector((float)X + 1.0f, (float)Y + 1.0f, SourceDataScanline_1[X + 1]));
713       Объявляет — FVector FaceNormal1 = ((Vert00 - Vert10) ^ (Vert10 - Vert11)).GetSafeNormal();
714       Объявляет — FVector FaceNormal2 = ((Vert11 - Vert01) ^ (Vert01 - Vert00)).GetSafeNormal();
717       Обновляет NormalsScanline_0[X + 1] операцией += с FaceNormal1
718       Обновляет NormalsScanline_1[X + 0] операцией += с FaceNormal2
719       Обновляет NormalsScanline_0[X + 0] операцией += с FaceNormal1 + FaceNormal2
720       Обновляет NormalsScanline_1[X + 1] операцией += с FaceNormal1 + FaceNormal2
723   Цикл — for (int32 Y = Y1; Y <= Y2; Y++)
725     Объявляет — FVector* NormalsScanline = Normals.GetData() + (Y - Y1) * (X2 - X1 + 1) + (0 - X1);
726     Цикл — for (int32 X = X1; X <= X2; X++)
728       Записывает в NormalsScanline[X] значение NormalsScanline[X].GetSafeNormal()
733   Объявляет — FVector AveragePoint(0.0f, 0.0f, 0.0f);
734   Объявляет — FVector AverageNormal(0.0f, 0.0f, 0.0f);
735   Объявляет — float TotalWeight = 0.0f;
736   Цикл — for (int32 Y = BrushInfo.GetBounds().Min.Y; Y < BrushInfo.GetBounds().Max.Y; Y++)
738     Объявляет — const float* BrushScanline = BrushInfo.GetDataPtr(FIntPoint(0, Y));
739     Объявляет — ValueType* SourceDataScanline = SourceDataArrayPtr->GetData() + (Y - Y1) * (X2 - X1 + 1) + (0 - X1);
740     Объявляет — FVector* NormalsScanline = Normals.GetData() + (Y - Y1) * (X2 - X1 + 1) + (0 - X1);
742     Цикл — for (int32 X = BrushInfo.GetBounds().Min.X; X < BrushInfo.GetBounds().Max.X; X++)
744       Объявляет — const float BrushValue = BrushScanline[X];
746       Если (BrushValue > 0.0f)
748         Обновляет AveragePoint операцией += с FVector((float)X * BrushValue, (float)Y * BrushValue, (float)SourceDataScanline[X] * BrushValue)
750         Объявляет — FVector SampleNormal = NormalsScanline[X];
751         Обновляет AverageNormal операцией += с SampleNormal * BrushValue
753         Обновляет TotalWeight операцией += с BrushValue
758   Если (TotalWeight > 0.0f)
760     Обновляет AveragePoint операцией /= с TotalWeight
761     Записывает в AverageNormal значение AverageNormal.GetSafeNormal()
765   Объявляет — FVector AverageLocation = ToWorld.TransformPosition(AveragePoint);
766   Объявляет — FVector StrengthVector = ToWorld.TransformVector(FVector(0, 0, SculptStrength));
769   Объявляет — FVector OffsetVector = AverageNormal * StrengthVector.Z;
770   Если (bInvert)
772     Обновляет OffsetVector операцией *= с -1
776   Записывает в BrushPlane значение FPlane(AverageLocation + OffsetVector, AverageNormal)
781 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApplyBrush)
783 Цикл — for (int32 Y = BrushInfo.GetBounds().Min.Y; Y < BrushInfo.GetBounds().Max.Y; Y++)
785   Объявляет — const float* BrushScanline = BrushInfo.GetDataPtr(FIntPoint(0, Y));
786   Объявляет — ValueType* DataScanline = Data.GetData() + (Y - Y1) * (X2 - X1 + 1) + (0 - X1);
787   Объявляет — ValueType* SourceDataScanline = SourceDataArrayPtr->GetData() + (Y - Y1) * (X2 - X1 + 1) + (0 - X1);
789   Цикл — for (int32 X = BrushInfo.GetBounds().Min.X; X < BrushInfo.GetBounds().Max.X; X++)
791     Объявляет — const FIntPoint Key = FIntPoint(X, Y);
792     Объявляет — const float BrushValue = BrushScanline[X];
794     Объявляет — float SculptAmount = BrushValue * SculptStrength;
795     Объявляет — ValueType& CurrentValue = DataScanline[X];
796     Объявляет — const ValueType& SourceValue = SourceDataScanline[X];
798     Если (bUseClayBrush)
801       Объявляет — FVector WorldLoc = ToWorld.TransformPosition(FVector(X, Y, SourceValue));
804       Записывает в WorldLoc.Z значение (BrushPlane.W - BrushPlane.X*WorldLoc.X - BrushPlane.Y*WorldLoc.Y) / BrushPlane.Z
807       Объявляет — float PaintValue = FMath::Lerp<float>(SourceValue, static_cast<float>(FromWorld.TransformPosition(WorldLoc).Z), BrushValue);
809       Если (bInvert)
811         Записывает в CurrentValue значение ToolTarget::CacheClass::ClampValue(FMath::Min<int32>(FMath::RoundToInt(PaintValue), CurrentValue))
813       Иначе
815         Записывает в CurrentValue значение ToolTarget::CacheClass::ClampValue(FMath::Max<int32>(FMath::RoundToInt(PaintValue), CurrentValue))
818     Иначе
820       Если (bInvert)
822         Записывает в CurrentValue значение ToolTarget::CacheClass::ClampValue(FMath::Min<int32>(SourceValue - FMath::RoundToInt(SculptAmount), CurrentValue))
824       Иначе
826         Записывает в CurrentValue значение ToolTarget::CacheClass::ClampValue(FMath::Max<int32>(SourceValue + FMath::RoundToInt(SculptAmount), CurrentValue))
833 Вызывает Cache.SetCachedData(X1, Y1, X2, Y2, Data)
834 Вызывает Cache.Flush()
837 Вызывает this->LandscapeInfo->DirtyRuntimeVirtualTextureForLandscapeArea(X1, Y1, X2, Y2)
```

<a id="sym-1049594"></a>

## FLandscapeToolSculpt::FLandscapeToolSculpt

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 846 · function

```
FLandscapeToolSculpt::FLandscapeToolSculpt(FEdModeLandscape * InEdMode)
```

AST · строки 846–849

```
847 Инициализирует — : Super(InEdMode)
848 Пустое тело функции.
```

<a id="sym-1049595"></a>

## FLandscapeToolSculpt::GetToolName

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 851 · function

```
const TCHAR * FLandscapeToolSculpt::GetToolName() const
```

Возвращает результат TEXT с аргументами "Sculpt". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 851–851

```
851 Возвращает TEXT("Sculpt")
```

<a id="sym-1049596"></a>

## FLandscapeToolSculpt::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 852 · function

```
FText FLandscapeToolSculpt::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Sculpt", "Sculpt". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 852–852

```
852 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Sculpt", "Sculpt")
```

<a id="sym-1049597"></a>

## FLandscapeToolSculpt::GetDisplayMessage

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 853 · function

```
FText FLandscapeToolSculpt::GetDisplayMessage() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Sculpt_Message", "Raise or lower the Landscape using the selected brush shape and falloff.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 853–853

```
853 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Sculpt_Message", "Raise or lower the Landscape using the selected brush shape and falloff.")
```

<a id="sym-1049598"></a>

## FLandscapeToolSculpt::GetTargetLayerActionType

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 855 · function

```
ELandscapeTargetLayerActionType FLandscapeToolSculpt::GetTargetLayerActionType(const ULandscapeLayerInfoObject * InLayerInfo,bool bInIsModifierPressed,bool bInIsAlternateModifierPressed) const
```

AST · строки 855–859

```
857 Объявляет — const bool bInvert = bInIsModifierPressed;
858 Возвращает bInvert ? ELandscapeTargetLayerActionType::Inverted : ELandscapeTargetLayerActionType::Normal
```

<a id="sym-1049599"></a>

## FLandscapeToolErase::FLandscapeToolErase

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 867 · function

```
FLandscapeToolErase::FLandscapeToolErase(FEdModeLandscape * InEdMode)
```

AST · строки 867–870

```
868 Инициализирует — : Super(InEdMode)
869 Пустое тело функции.
```

<a id="sym-1049600"></a>

## FLandscapeToolErase::GetToolName

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 872 · function

```
const TCHAR * FLandscapeToolErase::GetToolName() const
```

Возвращает результат TEXT с аргументами "Erase". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 872–872

```
872 Возвращает TEXT("Erase")
```

<a id="sym-1049601"></a>

## FLandscapeToolErase::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 873 · function

```
FText FLandscapeToolErase::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Erase", "Erase". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 873–873

```
873 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Erase", "Erase")
```

<a id="sym-1049602"></a>

## FLandscapeToolErase::GetDisplayMessage

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 874 · function

```
FText FLandscapeToolErase::GetDisplayMessage() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Erase_Message", "Erase the Landscape using the selected brush shape and falloff.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 874–874

```
874 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Erase_Message", "Erase the Landscape using the selected brush shape and falloff.")
```

<a id="sym-1049603"></a>

## FLandscapeToolErase::GetTargetLayerActionType

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 876 · function

```
ELandscapeTargetLayerActionType FLandscapeToolErase::GetTargetLayerActionType(const ULandscapeLayerInfoObject * InLayerInfo,bool bInIsModifierPressed,bool bInIsAlternateModifierPressed) const
```

AST · строки 876–879

```
878 Возвращает ELandscapeTargetLayerActionType::Normal
```

<a id="sym-1049604"></a>

## FLandscapeToolStrokeSmooth::FLandscapeToolStrokeSmooth

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 898 · function

```
FLandscapeToolStrokeSmooth::FLandscapeToolStrokeSmooth(FEdModeLandscape * InEdMode,FEditorViewportClient * InViewportClient,const FLandscapeToolTarget & InTarget)
```

AST · строки 898–908

```
899 Инициализирует — : Super(InEdMode, InViewportClient, InTarget)
902 Перебор — for (auto& It : this->PerTargetLayerCache)
904   Объявляет — ULandscapeLayerInfoObject* LayerInfo = It.Key;
905   Объявляет — CacheType& Cache = It.Value;
906   Вызывает PerTargetLayerEditLayerDataCache.Add(LayerInfo, FLandscapeEditLayerStackDataCache<ToolTarget>(InTarget.LandscapeInfo.Get(), Cache))
```

<a id="sym-1049605"></a>

## FLandscapeToolStrokeSmooth::SetEditLayer

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 910 · function

```
void FLandscapeToolStrokeSmooth::SetEditLayer(const FGuid & EditLayerGUID)
```

AST · строки 910–916

```
912 Перебор — for (auto& It : PerTargetLayerEditLayerDataCache)
914   Вызывает It.Value.SetCacheEditingLayer(EditLayerGUID)
914   Операция — ;
```

<a id="sym-1049606"></a>

## FLandscapeToolStrokeSmooth::Apply

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 918 · function

```
void FLandscapeToolStrokeSmooth::Apply(FEditorViewportClient * ViewportClient,FLandscapeBrush * Brush,const ULandscapeEditorObject * UISettings,const TArray<FLandscapeToolInteractorPosition> & InteractorPositions)
```

AST · строки 918–1038

```
920 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLandscapeToolStrokeSmooth_Apply)
922 Если (!this->LandscapeInfo)
924   Завершает вызов без значения
927 Объявляет — ALandscape* Landscape = this->LandscapeInfo->LandscapeActor.Get();
928 Объявляет — const bool bTargetIsHeightmap = (ToolTarget::TargetType == ELandscapeToolTargetType::Heightmap);
929 Объявляет — const bool bCombinedLayerOperation = bTargetIsHeightmap && UISettings->bCombinedLayersOperation && Landscape;
932 Объявляет — FLandscapeBrushData BrushInfo = Brush->ApplyBrush(InteractorPositions);
933 Если (!BrushInfo)
935   Завершает вызов без значения
938 Объявляет — int32 X1, Y1, X2, Y2;
939 Вызывает BrushInfo.GetInclusiveBounds(X1, Y1, X2, Y2)
942 Объявляет — float Pressure = ViewportClient->Viewport->IsPenActive() ? ViewportClient->Viewport->GetTabletPressure() : 1.0f;
945 Вызывает CA_SUPPRESS(6326)
946 Если (ToolTarget::TargetType == ELandscapeToolTargetType::Heightmap)
949   Обновляет X1 операцией -= с 1
950   Обновляет Y1 операцией -= с 1
951   Обновляет X2 операцией += с 1
952   Обновляет Y2 операцией += с 1
955 Перебор — for (auto& It : this->PerTargetLayerEditLayerDataCache)
957   Объявляет — TArray<ValueType> Data;
958   Объявляет — FLandscapeEditLayerStackDataCache<ToolTarget>& EditLayerDataCache = It.Value;
959   Вызывает EditLayerDataCache.Initialize(bCombinedLayerOperation)
960   Если (!EditLayerDataCache.Read(X1, Y1, X2, Y2, Data))
962     Переходит к следующей итерации — continue;
964   Объявляет — const TArray<ValueType> ReadData { Data };
966   Объявляет — const float ToolStrength = FMath::Clamp<float>(this->GetStrength(UISettings) * Pressure, 0.0f, 1.0f);
969   Если (UISettings->bDetailSmooth)
971     Вызывает LowPassFilter<ValueType>(X1, Y1, X2, Y2, BrushInfo, Data, UISettings->DetailScale, ToolStrength)
973   Иначе
975     Объявляет — const int32 FilterRadius = UISettings->SmoothFilterKernelSize;
977     Цикл — for (int32 Y = BrushInfo.GetBounds().Min.Y; Y < BrushInfo.GetBounds().Max.Y; Y++)
979       Объявляет — const float* BrushScanline = BrushInfo.GetDataPtr(FIntPoint(0, Y));
980       Объявляет — ValueType* DataScanline = Data.GetData() + (Y - Y1) * (X2 - X1 + 1) + (0 - X1);
982       Цикл — for (int32 X = BrushInfo.GetBounds().Min.X; X < BrushInfo.GetBounds().Max.X; X++)
984         Объявляет — const float BrushValue = BrushScanline[X] * ToolStrength;
986         Если (BrushValue > 0.0f)
990           Объявляет — int64 FilterValue = 0;
991           Объявляет — int32 FilterSamplingNumber = 0;
993           Объявляет — const int32 XRadius = FMath::Min3<int32>(FilterRadius, X - BrushInfo.GetBounds().Min.X, BrushInfo.GetBounds().Max.X - X - 1);
994           Объявляет — const int32 YRadius = FMath::Min3<int32>(FilterRadius, Y - BrushInfo.GetBounds().Min.Y, BrushInfo.GetBounds().Max.Y - Y - 1);
996           Объявляет — const int32 SampleX1 = X - XRadius;
996           Вызывает checkSlow(SampleX1 >= BrushInfo.GetBounds().Min.X)
997           Объявляет — const int32 SampleY1 = Y - YRadius;
997           Вызывает checkSlow(SampleY1 >= BrushInfo.GetBounds().Min.Y)
998           Объявляет — const int32 SampleX2 = X + XRadius;
998           Вызывает checkSlow(SampleX2 < BrushInfo.GetBounds().Max.X)
999           Объявляет — const int32 SampleY2 = Y + YRadius;
999           Вызывает checkSlow(SampleY2 < BrushInfo.GetBounds().Max.Y)
1000           Цикл — for (int32 SampleY = SampleY1; SampleY <= SampleY2; SampleY++)
1002             Объявляет — const float* SampleBrushScanline = BrushInfo.GetDataPtr(FIntPoint(0, SampleY));
1003             Объявляет — const float* SampleBrushScanline2 = BrushInfo.GetDataPtr(FIntPoint(0, Y + (Y - SampleY)));
1004             Объявляет — const ValueType* SampleDataScanline = ReadData.GetData() + (SampleY - Y1) * (X2 - X1 + 1) + (0 - X1);
1006             Цикл — for (int32 SampleX = SampleX1; SampleX <= SampleX2; SampleX++)
1009               Объявляет — const float SampleBrushValue = FMath::Min( FMath::Min<float>(SampleBrushScanline[SampleX], SampleBrushScanline[X + (X - SampleX)]), FMath::Min<float>(SampleBrushScanline2[SampleX], SampleBrushScanline2[X + (X - SampleX)]) );
1014               Если (SampleBrushValue > 0.0f)
1016                 Обновляет FilterValue операцией += с SampleDataScanline[SampleX]
1017                 Операция — FilterSamplingNumber++
1022           Если (FilterSamplingNumber > 0)
1024             Обновляет FilterValue операцией /= с FilterSamplingNumber
1027           Записывает в DataScanline[X] значение FMath::Lerp(DataScanline[X], static_cast<ValueType>(FilterValue), BrushValue)
1033   Вызывает EditLayerDataCache.Write(X1, Y1, X2, Y2, Data, UISettings->PaintingRestriction)
1037 Вызывает this->LandscapeInfo->DirtyRuntimeVirtualTextureForLandscapeArea(X1, Y1, X2, Y2)
```

<a id="sym-1049607"></a>

## FLandscapeToolSmooth::FLandscapeToolSmooth

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1047 · function

```
FLandscapeToolSmooth::FLandscapeToolSmooth(FEdModeLandscape * InEdMode)
```

AST · строки 1047–1050

```
1048 Инициализирует — : Super(InEdMode)
1049 Пустое тело функции.
```

<a id="sym-1049608"></a>

## FLandscapeToolSmooth::GetToolName

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1052 · function

```
const TCHAR * FLandscapeToolSmooth::GetToolName() const
```

Возвращает результат TEXT с аргументами "Smooth". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1052–1052

```
1052 Возвращает TEXT("Smooth")
```

<a id="sym-1049609"></a>

## FLandscapeToolSmooth::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1053 · function

```
FText FLandscapeToolSmooth::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Smooth", "Smooth". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1053–1053

```
1053 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Smooth", "Smooth")
```

<a id="sym-1049610"></a>

## FLandscapeToolSmooth::GetDisplayMessage

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1054 · function

```
FText FLandscapeToolSmooth::GetDisplayMessage() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Smooth_Message", "Smooth the Landscape within the brushes influence by averaging the Z position of the Landscape vertices.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1054–1054

```
1054 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Smooth_Message", "Smooth the Landscape within the brushes influence by averaging the Z position of the Landscape vertices.")
```

<a id="sym-1049611"></a>

## FLandscapeToolStrokeFlatten::FLandscapeToolStrokeFlatten

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1080 · function

```
FLandscapeToolStrokeFlatten::FLandscapeToolStrokeFlatten(FEdModeLandscape * InEdMode,FEditorViewportClient * InViewportClient,const FLandscapeToolTarget & InTarget)
```

AST · строки 1080–1097

```
1081 Инициализирует — : FLandscapeToolStrokePaintBase<ToolTarget>(InEdMode, InViewportClient, InTarget)
1083 Если (InEdMode->UISettings->bUseFlattenTarget && (ToolTarget::TargetType == ELandscapeToolTargetType::Heightmap))
1085   Объявляет — FTransform LocalToWorld = InTarget.LandscapeInfo->GetLandscapeProxy()->ActorToWorld();
1086   Объявляет — float Height = static_cast<float>((InEdMode->UISettings->GetFlattenTarget(/*bInReturnPreviewValueIfActive = */false) - LocalToWorld.GetTranslation().Z) / LocalToWorld.GetScale3D().Z);
1087   Объявляет — FFlattenValues& FlattenValues = PerTargetLayerFlattenValues.Add(/*(ULandscapeLayerInfoObject)*/nullptr);
1088   Записывает в FlattenValues.FlattenValue значение static_cast<ValueType>(LandscapeDataAccess::GetTexHeight(Height))
1091 Перебор — for (auto& It : this->PerTargetLayerCache)
1093   Объявляет — ULandscapeLayerInfoObject* LayerInfo = It.Key;
1094   Объявляет — CacheType& Cache = It.Value;
1095   Вызывает PerTargetLayerEditLayerDataCache.Add(LayerInfo, FLandscapeEditLayerStackDataCache<ToolTarget>(InTarget.LandscapeInfo.Get(), Cache))
```

<a id="sym-1049612"></a>

## FLandscapeToolStrokeFlatten::SetEditLayer

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1099 · function

```
void FLandscapeToolStrokeFlatten::SetEditLayer(const FGuid & EditLayerGUID)
```

AST · строки 1099–1105

```
1101 Перебор — for (auto& It : PerTargetLayerEditLayerDataCache)
1103   Вызывает It.Value.SetCacheEditingLayer(EditLayerGUID)
1103   Операция — ;
```

<a id="sym-1049613"></a>

## FLandscapeToolStrokeFlatten::Apply

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1107 · function

```
void FLandscapeToolStrokeFlatten::Apply(FEditorViewportClient * ViewportClient,FLandscapeBrush * Brush,const ULandscapeEditorObject * UISettings,const TArray<FLandscapeToolInteractorPosition> & InteractorPositions)
```

AST · строки 1107–1370

```
1109 Если (!this->LandscapeInfo)
1111   Завершает вызов без значения
1114 Объявляет — ALandscape* Landscape = this->LandscapeInfo->LandscapeActor.Get();
1115 Объявляет — const bool bTargetIsHeightmap = (ToolTarget::TargetType == ELandscapeToolTargetType::Heightmap);
1116 Объявляет — const bool bCombinedLayerOperation = bTargetIsHeightmap && UISettings->bCombinedLayersOperation && Landscape;
1119 Объявляет — bool bUseSlopeFlatten = UISettings->bUseSlopeFlatten && !UISettings->bUseFlattenTarget;
1122 Объявляет — FLandscapeBrushData BrushInfo = Brush->ApplyBrush(InteractorPositions);
1123 Если (!BrushInfo)
1125   Завершает вызов без значения
1128 Объявляет — int32 X1, Y1, X2, Y2;
1129 Вызывает BrushInfo.GetInclusiveBounds(X1, Y1, X2, Y2)
1132 Объявляет — float Pressure = ViewportClient->Viewport->IsPenActive() ? ViewportClient->Viewport->GetTabletPressure() : 1.0f;
1135 Вызывает CA_SUPPRESS(6326)
1136 Если (ToolTarget::TargetType == ELandscapeToolTargetType::Heightmap)
1138   Обновляет X1 операцией -= с 1
1139   Обновляет Y1 операцией -= с 1
1140   Обновляет X2 операцией += с 1
1141   Обновляет Y2 операцией += с 1
1144 Перебор — for (auto& It : this->PerTargetLayerEditLayerDataCache)
1146   Объявляет — ULandscapeLayerInfoObject* LayerInfo = It.Key;
1147   Объявляет — FLandscapeEditLayerStackDataCache<ToolTarget>& EditLayerDataCache = It.Value;
1148   Объявляет — CacheType& Cache = this->GetCacheForTargetLayer(LayerInfo);
1150   Объявляет — FFlattenValues* FlattenValues = PerTargetLayerFlattenValues.Find(LayerInfo);
1151   Объявляет — const bool bInitializedFlattenValue = (FlattenValues != nullptr);
1152   Если (!bInitializedFlattenValue || (UISettings->bPickValuePerApply && bTargetIsHeightmap))
1154     Объявляет — float FlattenX = static_cast<float>(InteractorPositions[0].Position.X);
1155     Объявляет — float FlattenY = static_cast<float>(InteractorPositions[0].Position.Y);
1156     Объявляет — int32 FlattenHeightX = FMath::FloorToInt(FlattenX);
1157     Объявляет — int32 FlattenHeightY = FMath::FloorToInt(FlattenY);
1159     Объявляет — float InterpolatedValue = 0.f;
1160     Объявляет — float V00 = 0.f;
1161     Объявляет — float V10 = 0.f;
1162     Объявляет — float V01 = 0.f;
1163     Объявляет — float V11 = 0.f;
1164     Если (bCombinedLayerOperation)
1167       Объявляет — typename ToolTarget::CacheClass::AccessorClass RuntimeDataAccessor(this->LandscapeInfo, LayerInfo);
1168       Вызывает RuntimeDataAccessor.SetEditLayer(FGuid())
1170       Объявляет — ValueType P00, P10, P01, P11;
1172       Объявляет — FIntPoint SampleCoords(FlattenHeightX, FlattenHeightY);
1173       Вызывает RuntimeDataAccessor.GetData(SampleCoords.X, SampleCoords.Y, SampleCoords.X, SampleCoords.Y, &P00)
1174       Записывает в SampleCoords значение { FlattenHeightX + 1, FlattenHeightY }
1175       Вызывает RuntimeDataAccessor.GetData(SampleCoords.X, SampleCoords.Y, SampleCoords.X, SampleCoords.Y, &P10)
1176       Записывает в SampleCoords значение { FlattenHeightX, FlattenHeightY + 1 }
1177       Вызывает RuntimeDataAccessor.GetData(SampleCoords.X, SampleCoords.Y, SampleCoords.X, SampleCoords.Y, &P01)
1178       Записывает в SampleCoords значение { FlattenHeightX + 1, FlattenHeightY + 1 }
1179       Вызывает RuntimeDataAccessor.GetData(SampleCoords.X, SampleCoords.Y, SampleCoords.X, SampleCoords.Y, &P11)
1181       Вызывает RuntimeDataAccessor.Flush()
1182       Записывает в V00 значение P00
1183       Записывает в V10 значение P10
1184       Записывает в V01 значение P01
1185       Записывает в V11 значение P11
1186       Записывает в InterpolatedValue значение FMath::Lerp(FMath::Lerp(V00, V10, FlattenX - FlattenHeightX), FMath::Lerp(V01, V11, FlattenX - FlattenHeightX), FlattenY - FlattenHeightY)
1188     Иначе
1190       Если (!Cache.CacheData(FlattenHeightX, FlattenHeightY, FlattenHeightX + 1, FlattenHeightY + 1))
1192         Переходит к следующей итерации — continue;
1194       Записывает в InterpolatedValue значение Cache.GetValue(FlattenX, FlattenY)
1197     Записывает в FlattenValues значение &PerTargetLayerFlattenValues.FindOrAdd(LayerInfo)
1198     Записывает в FlattenValues->FlattenValue значение static_cast<ValueType>(InterpolatedValue)
1200     Если (bUseSlopeFlatten && bTargetIsHeightmap)
1202       Если (bCombinedLayerOperation)
1205         Объявляет — FVector Vert00 = FVector(0.0f, 0.0f, V00);
1206         Объявляет — FVector Vert01 = FVector(0.0f, 1.0f, V01);
1207         Объявляет — FVector Vert10 = FVector(1.0f, 0.0f, V10);
1208         Объявляет — FVector Vert11 = FVector(1.0f, 1.0f, V11);
1209         Объявляет — FVector FaceNormal1 = ((Vert00 - Vert10) ^ (Vert10 - Vert11)).GetSafeNormal();
1210         Объявляет — FVector FaceNormal2 = ((Vert11 - Vert01) ^ (Vert01 - Vert00)).GetSafeNormal();
1211         Записывает в FlattenValues->FlattenNormal значение (FaceNormal1 + FaceNormal2).GetSafeNormal()
1213       Иначе
1215         Записывает в FlattenValues->FlattenNormal значение Cache.GetNormal(FlattenHeightX, FlattenHeightY)
1217       Записывает в FlattenValues->FlattenPlaneDist значение static_cast<float>(-(FlattenValues->FlattenNormal | FVector(FlattenX, FlattenY, InterpolatedValue)))
1221   Объявляет — TArray<ValueType> Data;
1222   Вызывает EditLayerDataCache.Initialize(bCombinedLayerOperation)
1223   Если (!EditLayerDataCache.Read(X1, Y1, X2, Y2, Data))
1225     Переходит к следующей итерации — continue;
1228   Объявляет — const float PaintStrength = this->GetStrength(UISettings);
1231   Цикл — for (int32 Y = BrushInfo.GetBounds().Min.Y; Y < BrushInfo.GetBounds().Max.Y; Y++)
1233     Объявляет — const float* BrushScanline = BrushInfo.GetDataPtr(FIntPoint(0, Y));
1234     Объявляет — ValueType* DataScanline = Data.GetData() + (Y - Y1) * (X2 - X1 + 1) + (0 - X1);
1236     Цикл — for (int32 X = BrushInfo.GetBounds().Min.X; X < BrushInfo.GetBounds().Max.X; X++)
1238       Объявляет — const float BrushValue = BrushScanline[X];
1240       Если (BrushValue > 0.0f)
1242         Объявляет — float Strength = FMath::Clamp<float>(BrushValue * PaintStrength * Pressure, 0.0f, 1.0f);
1244         Если (!(bUseSlopeFlatten && bTargetIsHeightmap))
1246           Объявляет — int32 Delta = DataScanline[X] - FlattenValues->FlattenValue;
1247           Выбор ветви — switch (UISettings->FlattenMode)
1249             Ветка ELandscapeToolFlattenMode::Terrace
1250               Если (bTargetIsHeightmap)
1252                 Объявляет — const FTransform& LocalToWorld = this->LandscapeInfo->GetLandscapeProxy()->ActorToWorld();
1253                 Объявляет — float ScaleZ = static_cast<float>(LocalToWorld.GetScale3D().Z);
1254                 Объявляет — float TranslateZ = static_cast<float>(LocalToWorld.GetTranslation().Z);
1255                 Объявляет — float TerraceInterval = FMath::Clamp(UISettings->TerraceInterval, 1.0f, 32768.f);
1256                 Объявляет — float Smoothness = UISettings->TerraceSmooth;
1257                 Объявляет — float WorldHeight = LandscapeDataAccess::GetLocalHeight(DataScanline[X]);
1260                 Записывает в WorldHeight значение (WorldHeight * ScaleZ) + TranslateZ
1261                 Объявляет — float CurrentHeight = WorldHeight;
1264                 Объявляет — float CurrentLevel = WorldHeight / TerraceInterval;
1265                 Записывает в Smoothness значение 1.0f / FMath::Max(Smoothness, 0.0001f)
1266                 Объявляет — float CurrentPhase = FMath::Frac(CurrentLevel);
1267                 Объявляет — float Halfmask = FMath::Clamp(FMath::CeilToFloat(CurrentPhase - 0.5f), 0.0f, 1.0f);
1268                 Записывает в CurrentLevel значение FMath::FloorToFloat(WorldHeight / TerraceInterval)
1269                 Объявляет — float SCurve = FMath::Lerp(CurrentPhase, (1.0f - CurrentPhase), Halfmask) * 2.0f;
1270                 Записывает в SCurve значение FMath::Pow(SCurve, Smoothness) * 0.5f
1271                 Записывает в SCurve значение FMath::Lerp(SCurve, 1.0f - SCurve, Halfmask) * TerraceInterval
1272                 Записывает в WorldHeight значение (CurrentLevel * TerraceInterval) + SCurve
1275                 Объявляет — float FinalHeight = FMath::Lerp(CurrentHeight, WorldHeight, Strength);
1276                 Записывает в FinalHeight значение (FinalHeight - TranslateZ) / ScaleZ
1277                 Записывает в DataScanline[X] значение static_cast<ValueType>(LandscapeDataAccess::GetTexHeight(FinalHeight))
1279               Выходит из ближайшего цикла или switch — break;
1280             Ветка ELandscapeToolFlattenMode::Interval
1281               Если (bTargetIsHeightmap)
1283                 Объявляет — const FTransform& LocalToWorld = this->LandscapeInfo->GetLandscapeProxy()->ActorToWorld();
1284                 Объявляет — float ScaleZ = static_cast<float>(LocalToWorld.GetScale3D().Z);
1285                 Объявляет — float TranslateZ = static_cast<float>(LocalToWorld.GetTranslation().Z);
1286                 Объявляет — float TerraceInterval = UISettings->TerraceInterval;
1287                 Объявляет — float TargetHeight = LandscapeDataAccess::GetLocalHeight(FlattenValues->FlattenValue);
1288                 Объявляет — float CurrentHeight = LandscapeDataAccess::GetLocalHeight(DataScanline[X]);
1291                 Записывает в TargetHeight значение (TargetHeight * ScaleZ) + TranslateZ
1292                 Записывает в CurrentHeight значение (CurrentHeight * ScaleZ) + TranslateZ
1294                 Записывает в TargetHeight значение (FMath::RoundToFloat(TargetHeight / TerraceInterval)) * TerraceInterval
1295                 Записывает в TargetHeight значение FMath::Lerp(CurrentHeight, TargetHeight, BrushValue)
1298                 Записывает в TargetHeight значение (TargetHeight - TranslateZ) / ScaleZ
1299                 Записывает в DataScanline[X] значение static_cast<ValueType>(LandscapeDataAccess::GetTexHeight(TargetHeight))
1302               Выходит из ближайшего цикла или switch — break;
1303             Ветка ELandscapeToolFlattenMode::Raise
1304               Если (Delta < 0)
1306                 Записывает в DataScanline[X] значение static_cast<ValueType>(FMath::CeilToInt(FMath::Lerp((float)DataScanline[X], (float)FlattenValues->FlattenValue, Strength)))
1308               Выходит из ближайшего цикла или switch — break;
1309             Ветка ELandscapeToolFlattenMode::Lower
1310               Если (Delta > 0)
1312                 Записывает в DataScanline[X] значение static_cast<ValueType>(FMath::FloorToInt(FMath::Lerp((float)DataScanline[X], (float)FlattenValues->FlattenValue, Strength)))
1314               Выходит из ближайшего цикла или switch — break;
1315             Ветка default
1316             Ветка ELandscapeToolFlattenMode::Both
1317               Если (Delta > 0)
1319                 Записывает в DataScanline[X] значение static_cast<ValueType>(FMath::FloorToInt(FMath::Lerp((float)DataScanline[X], (float)FlattenValues->FlattenValue, Strength)))
1321               Иначе
1323                 Записывает в DataScanline[X] значение static_cast<ValueType>(FMath::CeilToInt(FMath::Lerp((float)DataScanline[X], (float)FlattenValues->FlattenValue, Strength)))
1325               Выходит из ближайшего цикла или switch — break;
1328         Иначе
1330           Объявляет — ValueType DestValue = static_cast<ValueType>(-(FlattenValues->FlattenNormal.X * X + FlattenValues->FlattenNormal.Y * Y + FlattenValues->FlattenPlaneDist) / FlattenValues->FlattenNormal.Z);
1332           Объявляет — float PlaneDist = static_cast<float>(DataScanline[X] - DestValue);
1333           Записывает в DestValue значение static_cast<ValueType>(DataScanline[X] - PlaneDist * Strength)
1334           Выбор ветви — switch (UISettings->FlattenMode)
1336             Ветка ELandscapeToolFlattenMode::Raise
1337               Если (PlaneDist < 0)
1339                 Записывает в DataScanline[X] значение static_cast<ValueType>(FMath::CeilToInt(FMath::Lerp((float)DataScanline[X], (float)DestValue, Strength)))
1341               Выходит из ближайшего цикла или switch — break;
1342             Ветка ELandscapeToolFlattenMode::Lower
1343               Если (PlaneDist > 0)
1345                 Записывает в DataScanline[X] значение static_cast<ValueType>(FMath::FloorToInt(FMath::Lerp((float)DataScanline[X], (float)DestValue, Strength)))
1347               Выходит из ближайшего цикла или switch — break;
1348             Ветка default
1349             Ветка ELandscapeToolFlattenMode::Both
1350               Если (PlaneDist > 0)
1352                 Записывает в DataScanline[X] значение static_cast<ValueType>(FMath::FloorToInt(FMath::Lerp((float)DataScanline[X], (float)DestValue, Strength)))
1354               Иначе
1356                 Записывает в DataScanline[X] значение static_cast<ValueType>(FMath::CeilToInt(FMath::Lerp((float)DataScanline[X], (float)DestValue, Strength)))
1358               Выходит из ближайшего цикла или switch — break;
1365   Вызывает EditLayerDataCache.Write(X1, Y1, X2, Y2, Data, UISettings->PaintingRestriction)
1369 Вызывает this->LandscapeInfo->DirtyRuntimeVirtualTextureForLandscapeArea(X1, Y1, X2, Y2)
```

<a id="sym-1049614"></a>

## FLandscapeToolFlatten::FLandscapeToolFlatten

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1385 · function

```
FLandscapeToolFlatten::FLandscapeToolFlatten(FEdModeLandscape * InEdMode)
```

AST · строки 1385–1390

```
1386 Инициализирует — : Super(InEdMode) , HeightmapFlattenPlaneMesh(LoadObject<UStaticMesh>(nullptr, TEXT("/Engine/EditorLandscapeResources/FlattenPlaneMesh.FlattenPlaneMesh")))
1389 Вызывает check(HeightmapFlattenPlaneMesh)
```

<a id="sym-1049615"></a>

## FLandscapeToolFlatten::GetCursor

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1392 · function

```
bool FLandscapeToolFlatten::GetCursor(EMouseCursor::Type & OutCursor) const
```

AST · строки 1392–1401

```
1394 Если (this->EdMode->UISettings->bFlattenEyeDropperModeActivated)
1396   Записывает в OutCursor значение EMouseCursor::EyeDropper
1397   Возвращает true
1400 Возвращает false
```

<a id="sym-1049616"></a>

## FLandscapeToolFlatten::SetCanToolBeActivated

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1403 · function

```
void FLandscapeToolFlatten::SetCanToolBeActivated(bool Value)
```

AST · строки 1403–1407

```
1405 Записывает в bCanToolBeActivatedNextTick значение true
1406 Записывает в bCanToolBeActivatedValue значение Value
```

<a id="sym-1049617"></a>

## FLandscapeToolFlatten::AddReferencedObjects

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1409 · function

```
void FLandscapeToolFlatten::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1409–1413

```
1411 Вызывает Collector.AddReferencedObject(HeightmapFlattenPlaneMesh)
1412 Вызывает Collector.AddReferencedObject(HeightmapFlattenPreviewComponent)
```

<a id="sym-1049618"></a>

## FLandscapeToolFlatten::GetToolName

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1415 · function

```
const TCHAR * FLandscapeToolFlatten::GetToolName() const
```

Возвращает результат TEXT с аргументами "Flatten". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1415–1415

```
1415 Возвращает TEXT("Flatten")
```

<a id="sym-1049619"></a>

## FLandscapeToolFlatten::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1416 · function

```
FText FLandscapeToolFlatten::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Flatten", "Flatten". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1416–1416

```
1416 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Flatten", "Flatten")
```

<a id="sym-1049620"></a>

## FLandscapeToolFlatten::GetDisplayMessage

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1417 · function

```
FText FLandscapeToolFlatten::GetDisplayMessage() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Flatten_Message", "Raise and lower the Landscape to be the same Z height as the location from which you started using the tool.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1417–1417

```
1417 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Flatten_Message", "Raise and lower the Landscape to be the same Z height as the location from which you started using the tool.")
```

<a id="sym-1049621"></a>

## FLandscapeToolFlatten::Tick

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1419 · function

```
void FLandscapeToolFlatten::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 1419–1441

```
1421 Если (bCanToolBeActivatedNextTick)
1423   Записывает в this->bCanToolBeActivated значение bCanToolBeActivatedValue
1424   Записывает в bCanToolBeActivatedNextTick значение false
1427 Вызывает Super::Tick(ViewportClient, DeltaTime)
1429 Объявляет — const ALandscapeProxy* LandscapeProxy = this->EdMode->CurrentToolTarget.LandscapeInfo.IsValid() ? this->EdMode->CurrentToolTarget.LandscapeInfo->GetLandscapeProxy() : nullptr;
1430 Если ((LandscapeProxy != nullptr) && (HeightmapFlattenPreviewComponent != nullptr))
1432   Объявляет — bool bShowGrid = this->EdMode->UISettings->bUseFlattenTarget && this->EdMode->UISettings->bShowFlattenTargetPreview;
1433   Вызывает HeightmapFlattenPreviewComponent->SetVisibility(bShowGrid)
1436   Объявляет — const FTransform LocalToWorld = LandscapeProxy->ActorToWorld();
1437   Объявляет — FVector Origin = HeightmapFlattenPreviewComponent->GetRelativeLocation();
1438   Записывает в Origin.Z значение ConvertFlattenTargetToLocalZ(LandscapeProxy, /*bInReturnPreviewValueIfActive = */true)
1439   Вызывает HeightmapFlattenPreviewComponent->SetRelativeLocation(Origin, /*bSweep = */false)
```

<a id="sym-1049622"></a>

## FLandscapeToolFlatten::MouseEnter

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1443 · function

```
bool FLandscapeToolFlatten::MouseEnter(FEditorViewportClient * InViewportClient,FViewport * Viewport,int32 InMouseX,int32 InMouseY)
```

AST · строки 1443–1450

```
1445 Если (InViewportClient->IsLevelEditorClient() && this->EdMode->UISettings->bFlattenEyeDropperModeActivated)
1447   Записывает в this->EdMode->UISettings->bFlattenEyeDropperModeMousingOverViewport значение true
1449 Возвращает true
```

<a id="sym-1049623"></a>

## FLandscapeToolFlatten::MouseLeave

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1452 · function

```
bool FLandscapeToolFlatten::MouseLeave(FEditorViewportClient * InViewportClient,FViewport * Viewport)
```

AST · строки 1452–1459

```
1454 Если (InViewportClient->IsLevelEditorClient() && this->EdMode->UISettings->bFlattenEyeDropperModeActivated)
1456   Записывает в this->EdMode->UISettings->bFlattenEyeDropperModeMousingOverViewport значение false
1458 Возвращает true
```

<a id="sym-1049624"></a>

## FLandscapeToolFlatten::MouseMove

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1461 · function

```
bool FLandscapeToolFlatten::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

AST · строки 1461–1491

```
1463 Объявляет — bool bResult = Super::MouseMove(ViewportClient, Viewport, x, y);
1465 Если (ViewportClient->IsLevelEditorClient())
1467   Объявляет — const ALandscapeProxy* LandscapeProxy = this->EdMode->CurrentToolTarget.LandscapeInfo.IsValid() ? this->EdMode->CurrentToolTarget.LandscapeInfo->GetLandscapeProxy() : nullptr;
1468   Если ((LandscapeProxy != nullptr) && (HeightmapFlattenPreviewComponent != nullptr))
1470     Объявляет — FVector MousePosition;
1471     Если (this->EdMode->LandscapeMouseTrace((FEditorViewportClient*)ViewportClient, x, y, MousePosition))
1473       Объявляет — const FTransform LocalToWorld = this->EdMode->CurrentToolTarget.LandscapeInfo->GetLandscapeProxy()->ActorToWorld();
1474       Объявляет — FVector Origin;
1475       Записывает в Origin.X значение FMath::RoundToDouble(MousePosition.X)
1476       Записывает в Origin.Y значение FMath::RoundToDouble(MousePosition.Y)
1477       Записывает в Origin.Z значение ConvertFlattenTargetToLocalZ(LandscapeProxy, /*bInReturnPreviewValueIfActive = */true)
1478       Вызывает HeightmapFlattenPreviewComponent->SetRelativeLocation(Origin, false)
1481       Объявляет — uint16 TexHeight = LandscapeDataAccess::GetTexHeight(static_cast<float>(MousePosition.Z));
1482       Объявляет — float Height = LandscapeDataAccess::GetLocalHeight(TexHeight);
1485       Записывает в this->EdMode->UISettings->FlattenEyeDropperModeDesiredTarget значение static_cast<float>(Height * LocalToWorld.GetScale3D().Z + LocalToWorld.GetTranslation().Z)
1490 Возвращает bResult
```

<a id="sym-1049625"></a>

## FLandscapeToolFlatten::EnterTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1493 · function

```
void FLandscapeToolFlatten::EnterTool()
```

AST · строки 1493–1521

```
1495 Вызывает Super::EnterTool()
1496 Если (!this->EdMode->CurrentToolTarget.LandscapeInfo.Get())
1498   Завершает вызов без значения
1501 Записывает в this->EdMode->UISettings->bFlattenEyeDropperModeMousingOverViewport значение false
1503 Объявляет — ALandscapeProxy* LandscapeProxy = this->EdMode->CurrentToolTarget.LandscapeInfo.IsValid() ? this->EdMode->CurrentToolTarget.LandscapeInfo->GetLandscapeProxy() : nullptr;
1504 Если ((LandscapeProxy != nullptr) && (ToolTarget::TargetType == ELandscapeToolTargetType::Heightmap))
1506   Записывает в HeightmapFlattenPreviewComponent значение NewObject<UStaticMeshComponent>(LandscapeProxy, NAME_None, RF_Transient)
1507   Вызывает HeightmapFlattenPreviewComponent->SetStaticMesh(HeightmapFlattenPlaneMesh)
1508   Вызывает HeightmapFlattenPreviewComponent->SetCanEverAffectNavigation(false)
1509   Вызывает HeightmapFlattenPreviewComponent->AttachToComponent(LandscapeProxy->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
1510   Вызывает HeightmapFlattenPreviewComponent->RegisterComponent()
1512   Объявляет — bool bShowGrid = this->EdMode->UISettings->bUseFlattenTarget && this->EdMode->UISettings->bShowFlattenTargetPreview;
1513   Вызывает HeightmapFlattenPreviewComponent->SetVisibility(bShowGrid)
1516   Объявляет — const FTransform LocalToWorld = LandscapeProxy->GetRootComponent()->GetComponentToWorld();
1517   Объявляет — FVector Origin = FVector::ZeroVector;
1518   Записывает в Origin.Z значение ConvertFlattenTargetToLocalZ(LandscapeProxy, /*bInReturnPreviewValueIfActive = */false)
1519   Вызывает HeightmapFlattenPreviewComponent->SetRelativeLocation(Origin, false)
```

<a id="sym-1049626"></a>

## FLandscapeToolFlatten::ExitTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1523 · function

```
void FLandscapeToolFlatten::ExitTool()
```

AST · строки 1523–1537

```
1525 Вызывает Super::ExitTool()
1527 Если (HeightmapFlattenPreviewComponent != nullptr)
1529   Вызывает HeightmapFlattenPreviewComponent->DetachFromComponent(FDetachmentTransformRules::KeepRelativeTransform)
1530   Вызывает HeightmapFlattenPreviewComponent->DestroyComponent()
1531   Записывает в HeightmapFlattenPreviewComponent значение nullptr
1535 Записывает в this->EdMode->UISettings->bFlattenEyeDropperModeActivated значение false
1536 Записывает в this->EdMode->UISettings->bFlattenEyeDropperModeMousingOverViewport значение false
```

<a id="sym-1049627"></a>

## FLandscapeToolFlatten::ConvertFlattenTargetToLocalZ

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1540 · function

```
double FLandscapeToolFlatten::ConvertFlattenTargetToLocalZ(const ALandscapeProxy * InLandscapeProxy,bool bInReturnPreviewValueIfActive) const
```

AST · строки 1540–1544

```
1542 Объявляет — const FTransform LocalToWorld = InLandscapeProxy->ActorToWorld();
1543 Возвращает (FMath::RoundToDouble((this->EdMode->UISettings->GetFlattenTarget(bInReturnPreviewValueIfActive) - LocalToWorld.GetTranslation().Z) / LocalToWorld.GetScale3D().Z * LANDSCAPE_INV_ZSCALE) - 0.1f) * LANDSCAPE_ZSCALE
```

<a id="sym-1049628"></a>

## FLandscapeToolStrokeNoise::FLandscapeToolStrokeNoise

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1560 · function

```
FLandscapeToolStrokeNoise::FLandscapeToolStrokeNoise(FEdModeLandscape * InEdMode,FEditorViewportClient * InViewportClient,const FLandscapeToolTarget & InTarget)
```

AST · строки 1560–1563

```
1561 Инициализирует — : Super(InEdMode, InViewportClient, InTarget)
1562 Пустое тело функции.
```

<a id="sym-1049629"></a>

## FLandscapeToolStrokeNoise::Apply

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1565 · function

```
void FLandscapeToolStrokeNoise::Apply(FEditorViewportClient * ViewportClient,FLandscapeBrush * Brush,const ULandscapeEditorObject * UISettings,const TArray<FLandscapeToolInteractorPosition> & InteractorPositions)
```

AST · строки 1565–1671

```
1567 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLandscapeToolStrokeNoise_Apply)
1569 Если (!this->LandscapeInfo)
1571   Завершает вызов без значения
1575 Объявляет — FLandscapeBrushData BrushInfo = Brush->ApplyBrush(InteractorPositions);
1576 Если (!BrushInfo)
1578   Завершает вызов без значения
1581 Объявляет — int32 X1, Y1, X2, Y2;
1582 Вызывает BrushInfo.GetInclusiveBounds(X1, Y1, X2, Y2)
1585 Объявляет — float Pressure = ViewportClient->Viewport->IsPenActive() ? ViewportClient->Viewport->GetTabletPressure() : 1.0f;
1588 Вызывает CA_SUPPRESS(6326)
1589 Если (ToolTarget::TargetType == ELandscapeToolTargetType::Heightmap)
1591   Обновляет X1 операцией -= с 1
1592   Обновляет Y1 операцией -= с 1
1593   Обновляет X2 операцией += с 1
1594   Обновляет Y2 операцией += с 1
1597 Перебор — for (auto& It : this->PerTargetLayerCache)
1599   Объявляет — CacheType& Cache = It.Value;
1600   Если (!Cache.CacheData(X1, Y1, X2, Y2))
1602     Переходит к следующей итерации — continue;
1604   Объявляет — TArray<ValueType> Data;
1605   Вызывает Cache.GetCachedData(X1, Y1, X2, Y2, Data)
1607   Объявляет — float BrushSizeAdjust = 1.0f;
1608   Вызывает CA_SUPPRESS(6326)
1609   Если (ToolTarget::TargetType != ELandscapeToolTargetType::Weightmap && UISettings->GetCurrentToolBrushRadius() < UISettings->MaximumValueRadius)
1611     Записывает в BrushSizeAdjust значение UISettings->GetCurrentToolBrushRadius() / UISettings->MaximumValueRadius
1614   Вызывает CA_SUPPRESS(6326)
1615   Объявляет — bool bUseWeightTargetValue = UISettings->bUseWeightTargetValue && ToolTarget::TargetType == ELandscapeToolTargetType::Weightmap;
1617   Объявляет — const float PaintStrength = this->GetStrength(UISettings);
1620   Цикл — for (int32 Y = BrushInfo.GetBounds().Min.Y; Y < BrushInfo.GetBounds().Max.Y; Y++)
1622     Объявляет — const float* BrushScanline = BrushInfo.GetDataPtr(FIntPoint(0, Y));
1623     Объявляет — ValueType* DataScanline = Data.GetData() + (Y - Y1) * (X2 - X1 + 1) + (0 - X1);
1625     Цикл — for (int32 X = BrushInfo.GetBounds().Min.X; X < BrushInfo.GetBounds().Max.X; X++)
1627       Объявляет — const float BrushValue = BrushScanline[X];
1629       Если (BrushValue > 0.0f)
1631         Объявляет — float OriginalValue = DataScanline[X];
1632         Если (bUseWeightTargetValue)
1634           Объявляет — FNoiseParameter NoiseParam(0, UISettings->NoiseScale, 255.0f / 2.0f);
1635           Объявляет — float DestValue = NoiseModeConversion(ELandscapeToolNoiseMode::Add, NoiseParam.NoiseAmount, NoiseParam.Sample(X, Y)) * UISettings->WeightTargetValue;
1636           Выбор ветви — switch (UISettings->NoiseMode)
1638             Ветка ELandscapeToolNoiseMode::Add
1639               Если (OriginalValue >= DestValue)
1641                 Переходит к следующей итерации — continue;
1643               Выходит из ближайшего цикла или switch — break;
1644             Ветка ELandscapeToolNoiseMode::Sub
1645               Обновляет DestValue операцией += с (1.0f - UISettings->WeightTargetValue) * NoiseParam.NoiseAmount
1646               Если (OriginalValue <= DestValue)
1648                 Переходит к следующей итерации — continue;
1650               Выходит из ближайшего цикла или switch — break;
1652           Записывает в DataScanline[X] значение ToolTarget::CacheClass::ClampValue(FMath::RoundToInt(FMath::Lerp(OriginalValue, DestValue, BrushValue * UISettings->GetCurrentToolStrength() * Pressure)))
1654         Иначе
1656           Объявляет — float TotalStrength = BrushValue * PaintStrength * Pressure * ToolTarget::StrengthMultiplier(this->LandscapeInfo, UISettings->GetCurrentToolBrushRadius());
1657           Объявляет — FNoiseParameter NoiseParam(0, UISettings->NoiseScale, TotalStrength * BrushSizeAdjust);
1658           Объявляет — float PaintAmount = NoiseModeConversion(UISettings->NoiseMode, NoiseParam.NoiseAmount, NoiseParam.Sample(X, Y));
1659           Записывает в DataScanline[X] значение static_cast<ValueType>(ToolTarget::CacheClass::ClampValue(static_cast<int32>(OriginalValue + PaintAmount)))
1665   Вызывает Cache.SetCachedData(X1, Y1, X2, Y2, Data, UISettings->PaintingRestriction)
1666   Вызывает Cache.Flush()
1670 Вызывает this->LandscapeInfo->DirtyRuntimeVirtualTextureForLandscapeArea(X1, Y1, X2, Y2)
```

<a id="sym-1049630"></a>

## FLandscapeToolNoise::FLandscapeToolNoise

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1680 · function

```
FLandscapeToolNoise::FLandscapeToolNoise(FEdModeLandscape * InEdMode)
```

AST · строки 1680–1683

```
1681 Инициализирует — : Super(InEdMode)
1682 Пустое тело функции.
```

<a id="sym-1049631"></a>

## FLandscapeToolNoise::GetToolName

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1685 · function

```
const TCHAR * FLandscapeToolNoise::GetToolName() const
```

Возвращает результат TEXT с аргументами "Noise". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1685–1685

```
1685 Возвращает TEXT("Noise")
```

<a id="sym-1049632"></a>

## FLandscapeToolNoise::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1686 · function

```
FText FLandscapeToolNoise::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Noise", "Noise". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1686–1686

```
1686 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Noise", "Noise")
```

<a id="sym-1049633"></a>

## FLandscapeToolNoise::GetDisplayMessage

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1687 · function

```
FText FLandscapeToolNoise::GetDisplayMessage() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Noise_Message", "The Noise tool applies a noise filter to the heightmap or layer weight. The strength determines the amount of noise.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1687–1687

```
1687 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Noise_Message", "The Noise tool applies a noise filter to the heightmap or layer weight. The strength determines the amount of noise.")
```

<a id="sym-1049634"></a>

## FEdModeLandscape::InitializeTool_Paint

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1694 · function

```
void FEdModeLandscape::InitializeTool_Paint()
```

AST · строки 1694–1713

```
1696 Объявляет — TUniquePtr<FLandscapeToolSculpt> Tool_Sculpt = MakeUnique<FLandscapeToolSculpt>(this);
1697 Вызывает Tool_Sculpt->ValidBrushes.Add("BrushSet_Circle")
1698 Вызывает Tool_Sculpt->ValidBrushes.Add("BrushSet_Alpha")
1699 Вызывает Tool_Sculpt->ValidBrushes.Add("BrushSet_Pattern")
1700 Вызывает Tool_Sculpt->ValidBrushes.Add("BrushSet_Component")
1701 Вызывает LandscapeTools.Add(MoveTemp(Tool_Sculpt))
1703 Объявляет — TUniquePtr<FLandscapeToolErase> Tool_Erase = MakeUnique<FLandscapeToolErase>(this);
1704 Вызывает Tool_Erase->ValidBrushes.Add("BrushSet_Circle")
1705 Вызывает LandscapeTools.Add(MoveTemp(Tool_Erase))
1707 Объявляет — TUniquePtr<FLandscapeToolPaint> Tool_Paint = MakeUnique<FLandscapeToolPaint>(this);
1708 Вызывает Tool_Paint->ValidBrushes.Add("BrushSet_Circle")
1709 Вызывает Tool_Paint->ValidBrushes.Add("BrushSet_Alpha")
1710 Вызывает Tool_Paint->ValidBrushes.Add("BrushSet_Pattern")
1711 Вызывает Tool_Paint->ValidBrushes.Add("BrushSet_Component")
1712 Вызывает LandscapeTools.Add(MoveTemp(Tool_Paint))
```

<a id="sym-1049635"></a>

## FEdModeLandscape::InitializeTool_Smooth

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1715 · function

```
void FEdModeLandscape::InitializeTool_Smooth()
```

AST · строки 1715–1728

```
1717 Объявляет — TUniquePtr<FLandscapeToolSmooth<FHeightmapToolTarget>> Tool_Smooth_Heightmap = MakeUnique<FLandscapeToolSmooth<FHeightmapToolTarget>>(this);
1718 Вызывает Tool_Smooth_Heightmap->ValidBrushes.Add("BrushSet_Circle")
1719 Вызывает Tool_Smooth_Heightmap->ValidBrushes.Add("BrushSet_Alpha")
1720 Вызывает Tool_Smooth_Heightmap->ValidBrushes.Add("BrushSet_Pattern")
1721 Вызывает LandscapeTools.Add(MoveTemp(Tool_Smooth_Heightmap))
1723 Объявляет — TUniquePtr<FLandscapeToolSmooth<FWeightmapToolTarget>> Tool_Smooth_Weightmap = MakeUnique<FLandscapeToolSmooth<FWeightmapToolTarget>>(this);
1724 Вызывает Tool_Smooth_Weightmap->ValidBrushes.Add("BrushSet_Circle")
1725 Вызывает Tool_Smooth_Weightmap->ValidBrushes.Add("BrushSet_Alpha")
1726 Вызывает Tool_Smooth_Weightmap->ValidBrushes.Add("BrushSet_Pattern")
1727 Вызывает LandscapeTools.Add(MoveTemp(Tool_Smooth_Weightmap))
```

<a id="sym-1049636"></a>

## FEdModeLandscape::InitializeTool_Flatten

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1730 · function

```
void FEdModeLandscape::InitializeTool_Flatten()
```

AST · строки 1730–1743

```
1732 Объявляет — TUniquePtr<FLandscapeToolFlatten<FHeightmapToolTarget>> Tool_Flatten_Heightmap = MakeUnique<FLandscapeToolFlatten<FHeightmapToolTarget>>(this);
1733 Вызывает Tool_Flatten_Heightmap->ValidBrushes.Add("BrushSet_Circle")
1734 Вызывает Tool_Flatten_Heightmap->ValidBrushes.Add("BrushSet_Alpha")
1735 Вызывает Tool_Flatten_Heightmap->ValidBrushes.Add("BrushSet_Pattern")
1736 Вызывает LandscapeTools.Add(MoveTemp(Tool_Flatten_Heightmap))
1738 Объявляет — TUniquePtr<FLandscapeToolFlatten<FWeightmapToolTarget>> Tool_Flatten_Weightmap = MakeUnique<FLandscapeToolFlatten<FWeightmapToolTarget>>(this);
1739 Вызывает Tool_Flatten_Weightmap->ValidBrushes.Add("BrushSet_Circle")
1740 Вызывает Tool_Flatten_Weightmap->ValidBrushes.Add("BrushSet_Alpha")
1741 Вызывает Tool_Flatten_Weightmap->ValidBrushes.Add("BrushSet_Pattern")
1742 Вызывает LandscapeTools.Add(MoveTemp(Tool_Flatten_Weightmap))
```

<a id="sym-1049637"></a>

## FEdModeLandscape::InitializeTool_Noise

Source/Editor/LandscapeEditor/Private/LandscapeEdModePaintTools.cpp, строка 1745 · function

```
void FEdModeLandscape::InitializeTool_Noise()
```

AST · строки 1745–1758

```
1747 Объявляет — TUniquePtr<FLandscapeToolNoise<FHeightmapToolTarget>> Tool_Noise_Heightmap = MakeUnique<FLandscapeToolNoise<FHeightmapToolTarget>>(this);
1748 Вызывает Tool_Noise_Heightmap->ValidBrushes.Add("BrushSet_Circle")
1749 Вызывает Tool_Noise_Heightmap->ValidBrushes.Add("BrushSet_Alpha")
1750 Вызывает Tool_Noise_Heightmap->ValidBrushes.Add("BrushSet_Pattern")
1751 Вызывает LandscapeTools.Add(MoveTemp(Tool_Noise_Heightmap))
1753 Объявляет — TUniquePtr<FLandscapeToolNoise<FWeightmapToolTarget>> Tool_Noise_Weightmap = MakeUnique<FLandscapeToolNoise<FWeightmapToolTarget>>(this);
1754 Вызывает Tool_Noise_Weightmap->ValidBrushes.Add("BrushSet_Circle")
1755 Вызывает Tool_Noise_Weightmap->ValidBrushes.Add("BrushSet_Alpha")
1756 Вызывает Tool_Noise_Weightmap->ValidBrushes.Add("BrushSet_Pattern")
1757 Вызывает LandscapeTools.Add(MoveTemp(Tool_Noise_Weightmap))
```

<a id="sym-1049638"></a>

## FLandscapeRampToolHeightRasterPolicy::FLandscapeRampToolHeightRasterPolicy

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 36 · function

```
FLandscapeRampToolHeightRasterPolicy::FLandscapeRampToolHeightRasterPolicy(TArray<uint16> & InData,int32 InMinX,int32 InMinY,int32 InMaxX,int32 InMaxY,bool InbRaiseTerrain,bool InbLowerTerrain)
```

AST · строки 36–45

```
36 Инициализирует — : Data(InData), MinX(InMinX), MinY(InMinY), MaxX(InMaxX), MaxY(InMaxY), bRaiseTerrain(InbRaiseTerrain), bLowerTerrain(InbLowerTerrain)
44 Пустое тело функции.
```

<a id="sym-1049639"></a>

## FLandscapeRampToolHeightRasterPolicy::GetMinX

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 51 · function

```
int32 FLandscapeRampToolHeightRasterPolicy::GetMinX() const
```

AST · строки 51–51

```
51 Возвращает MinX
```

<a id="sym-1049640"></a>

## FLandscapeRampToolHeightRasterPolicy::GetMaxX

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 52 · function

```
int32 FLandscapeRampToolHeightRasterPolicy::GetMaxX() const
```

AST · строки 52–52

```
52 Возвращает MaxX
```

<a id="sym-1049641"></a>

## FLandscapeRampToolHeightRasterPolicy::GetMinY

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 53 · function

```
int32 FLandscapeRampToolHeightRasterPolicy::GetMinY() const
```

AST · строки 53–53

```
53 Возвращает MinY
```

<a id="sym-1049642"></a>

## FLandscapeRampToolHeightRasterPolicy::GetMaxY

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 54 · function

```
int32 FLandscapeRampToolHeightRasterPolicy::GetMaxY() const
```

AST · строки 54–54

```
54 Возвращает MaxY
```

<a id="sym-1049643"></a>

## FLandscapeRampToolHeightRasterPolicy::ProcessPixel

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 56 · function

```
void FLandscapeRampToolHeightRasterPolicy::ProcessPixel(int32 X,int32 Y,const InterpolantType & Interpolant,bool BackFacing)
```

AST · строки 56–68

```
58 Объявляет — const float CosInterpX = static_cast<float>(Interpolant.X >= 1 ? 1 : 0.5 - 0.5 * FMath::Cos(Interpolant.X * PI));
59 Объявляет — const float Alpha = CosInterpX;
60 Объявляет — uint16& Dest = Data[(Y - MinY)*(1 + MaxX - MinX) + X - MinX];
61 Объявляет — float Value = FMath::Lerp((float)Dest, (float)Interpolant.Y, Alpha);
62 Объявляет — uint16 DValue = static_cast<uint16>(FMath::Clamp<float>(Value, 0, LandscapeDataAccess::MaxValue));
63 Если ((bRaiseTerrain && DValue > Dest) || (bLowerTerrain && DValue < Dest))
66   Записывает в Dest значение DValue
```

<a id="sym-1049644"></a>

## HLandscapeRampToolPointHitProxy::DECLARE_HIT_PROXY

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 78 · prototype

```
HLandscapeRampToolPointHitProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1049645"></a>

## HLandscapeRampToolPointHitProxy::HLandscapeRampToolPointHitProxy

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 82 · function

```
HLandscapeRampToolPointHitProxy::HLandscapeRampToolPointHitProxy(int8 InPoint)
```

AST · строки 82–86

```
82 Инициализирует — : HHitProxy(HPP_Foreground), Point(InPoint)
85 Пустое тело функции.
```

<a id="sym-1049646"></a>

## HLandscapeRampToolPointHitProxy::GetMouseCursor

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 88 · function

```
EMouseCursor::Type HLandscapeRampToolPointHitProxy::GetMouseCursor()
```

AST · строки 88–91

```
90 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-1049647"></a>

## FLandscapeToolRamp::FLandscapeToolRamp

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 107 · function

```
FLandscapeToolRamp::FLandscapeToolRamp(FEdModeLandscape * InEdMode)
```

AST · строки 107–115

```
108 Инициализирует — : EdMode(InEdMode) , SpriteTexture(LoadObject<UTexture2D>(NULL, TEXT("/Engine/EditorResources/S_Terrain.S_Terrain"))) , NumPoints(0) , SelectedPoint(INDEX_NONE) , bMovingPoint(false)
114 Вызывает check(SpriteTexture)
```

<a id="sym-1049648"></a>

## FLandscapeToolRamp::AddReferencedObjects

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 117 · function

```
void FLandscapeToolRamp::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами SpriteTexture. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает Collector.AddReferencedObject(SpriteTexture)
```

<a id="sym-1049649"></a>

## FLandscapeToolRamp::GetToolName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 122 · function

```
const TCHAR * FLandscapeToolRamp::GetToolName() const
```

Возвращает результат TEXT с аргументами "Ramp". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает TEXT("Ramp")
```

<a id="sym-1049650"></a>

## FLandscapeToolRamp::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 123 · function

```
FText FLandscapeToolRamp::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Ramp", "Ramp". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Ramp", "Ramp")
```

<a id="sym-1049651"></a>

## FLandscapeToolRamp::GetDisplayMessage

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 124 · function

```
FText FLandscapeToolRamp::GetDisplayMessage() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Ramp_Message", "Create a ramp between two specified points, adding falloffs according to the settings. Note that this tool cannot use any brushes.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Ramp_Message", "Create a ramp between two specified points, adding falloffs according to the settings. Note that this tool cannot use any brushes.")
```

<a id="sym-1049652"></a>

## FLandscapeToolRamp::SetEditRenderType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 126 · function

```
void FLandscapeToolRamp::SetEditRenderType()
```

AST · строки 126–126

```
126 Записывает в GLandscapeEditRenderMode значение ELandscapeEditRenderMode::None | (GLandscapeEditRenderMode & ELandscapeEditRenderMode::BitMaskForMask)
```

<a id="sym-1049653"></a>

## FLandscapeToolRamp::SupportsMask

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 127 · function

```
bool FLandscapeToolRamp::SupportsMask() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 127–127

```
127 Возвращает false
```

<a id="sym-1049654"></a>

## FLandscapeToolRamp::GetSupportedTargetType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 129 · function

```
ELandscapeToolTargetType FLandscapeToolRamp::GetSupportedTargetType() const
```

AST · строки 129–132

```
131 Возвращает ELandscapeToolTargetType::Heightmap
```

<a id="sym-1049655"></a>

## FLandscapeToolRamp::GetTargetLayerActionType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 134 · function

```
ELandscapeTargetLayerActionType FLandscapeToolRamp::GetTargetLayerActionType(const ULandscapeLayerInfoObject * InLayerInfo,bool bInIsModifierPressed,bool bInIsAlternateModifierPressed) const
```

AST · строки 134–137

```
136 Возвращает ELandscapeTargetLayerActionType::Normal
```

<a id="sym-1049656"></a>

## FLandscapeToolRamp::EnterTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 139 · function

```
void FLandscapeToolRamp::EnterTool()
```

AST · строки 139–144

```
141 Записывает в NumPoints значение 0
142 Записывает в SelectedPoint значение INDEX_NONE
143 Вызывает GLevelEditorModeTools().SetWidgetMode(UE::Widget::WM_Translate)
```

<a id="sym-1049657"></a>

## FLandscapeToolRamp::BeginTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 146 · function

```
bool FLandscapeToolRamp::BeginTool(FEditorViewportClient * ViewportClient,const FLandscapeToolTarget & Target,const FVector & InHitLocation)
```

AST · строки 146–169

```
148 Если (NumPoints < 2)
150   Записывает в Points[NumPoints] значение InHitLocation
151   Записывает в SelectedPoint значение NumPoints
152   Операция — NumPoints++
153   Записывает в bMovingPoint значение true
154   Вызывает GLevelEditorModeTools().SetWidgetMode(UE::Widget::WM_Translate)
156 Иначе
158   Если (SelectedPoint != INDEX_NONE)
160     Записывает в Points[SelectedPoint] значение InHitLocation
161     Записывает в bMovingPoint значение true
162     Вызывает GLevelEditorModeTools().SetWidgetMode(UE::Widget::WM_Translate)
166 Вызывает GUnrealEd->RedrawLevelEditingViewports()
168 Возвращает true
```

<a id="sym-1049658"></a>

## FLandscapeToolRamp::EndTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 171 · function

```
void FLandscapeToolRamp::EndTool(FEditorViewportClient * ViewportClient)
```

Выполняет присваивание bMovingPoint из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 171–174

```
173 Записывает в bMovingPoint значение false
```

<a id="sym-1049659"></a>

## FLandscapeToolRamp::MouseMove

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 176 · function

```
bool FLandscapeToolRamp::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

AST · строки 176–204

```
178 Если (bMovingPoint)
180   Если (!Viewport->KeyState(EKeys::LeftMouseButton))
182     Записывает в bMovingPoint значение false
183     Возвращает false
186   Объявляет — FVector HitLocation;
187   Если (EdMode->LandscapeMouseTrace(ViewportClient, x, y, HitLocation))
189     Если (NumPoints == 1)
191       Записывает в SelectedPoint значение NumPoints
192       Операция — NumPoints++
195     Записывает в Points[SelectedPoint] значение HitLocation
197     Вызывает GUnrealEd->RedrawLevelEditingViewports()
200   Возвращает true
203 Возвращает false
```

<a id="sym-1049660"></a>

## FLandscapeToolRamp::InputKey

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 206 · function

```
bool FLandscapeToolRamp::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

AST · строки 206–314

```
208 Если (InKey == EKeys::Enter && InEvent == IE_Pressed)
210   Если (CanApplyRamp())
212     Вызывает ApplyRamp()
216 Если (InKey == EKeys::Escape && InEvent == IE_Pressed)
218   Вызывает ResetRamp()
222 Если (InKey == EKeys::LeftMouseButton)
224   Если (InEvent == IE_Pressed)
226     Если (!InViewport->KeyState(EKeys::MiddleMouseButton) && !InViewport->KeyState(EKeys::RightMouseButton) && !IsAltDown(InViewport) && InViewportClient->GetCurrentWidgetAxis() == EAxisList::None)
228       Объявляет — HHitProxy* HitProxy = InViewport->GetHitProxy(InViewport->GetMouseX(), InViewport->GetMouseY());
229       Если (HitProxy && HitProxy->IsA(HLandscapeRampToolPointHitProxy::StaticGetType()))
231         Объявляет — HLandscapeRampToolPointHitProxy* PointHitProxy = (HLandscapeRampToolPointHitProxy*)HitProxy;
232         Записывает в SelectedPoint значение PointHitProxy->Point
233         Вызывает GLevelEditorModeTools().SetWidgetMode(UE::Widget::WM_Translate)
234         Вызывает GUnrealEd->RedrawLevelEditingViewports()
236         Записывает в bMovingPoint значение true
237         Возвращает true
240     Возвращает false
242   Иначе
242     Если (InEvent == IE_Released)
244       Записывает в bMovingPoint значение false
245       Возвращает false
249 Если (InKey == EKeys::End && InEvent == IE_Pressed)
251   Если (SelectedPoint != INDEX_NONE)
253     Объявляет — const int32 MinX = FMath::FloorToInt32(Points[SelectedPoint].X);
254     Объявляет — const int32 MinY = FMath::FloorToInt32(Points[SelectedPoint].Y);
255     Объявляет — const int32 MaxX = MinX + 1;
256     Объявляет — const int32 MaxY = MinY + 1;
258     Объявляет — FLandscapeEditDataInterface LandscapeEdit(EdMode->CurrentToolTarget.LandscapeInfo.Get());
260     Объявляет — TArray<uint16> Data;
261     Вызывает Data.AddZeroed(4)
263     Объявляет — int32 ValidMinX = MinX;
264     Объявляет — int32 ValidMinY = MinY;
265     Объявляет — int32 ValidMaxX = MaxX;
266     Объявляет — int32 ValidMaxY = MaxY;
267     Вызывает LandscapeEdit.GetHeightData(ValidMinX, ValidMinY, ValidMaxX, ValidMaxY, Data.GetData(), 0)
269     Если (ValidMaxX - ValidMinX != 1 && ValidMaxY - ValidMinY != 1)
272       Возвращает true
275     Вызывает checkSlow(ValidMinX == MinX)
276     Вызывает checkSlow(ValidMinY == MinY)
277     Вызывает checkSlow(ValidMaxX == MaxX)
278     Вызывает checkSlow(ValidMaxY == MaxY)
280     Записывает в Points[SelectedPoint].Z значение (FMath::BiLerp<float>(Data[0], Data[1], Data[2], Data[3], FMath::Frac(Points[SelectedPoint].X), FMath::Frac(Points[SelectedPoint].Y)) - LandscapeDataAccess::MidValue) * LANDSCAPE_ZSCALE
282     Возвращает true
287 Если ((InEvent == IE_Pressed || InEvent == IE_Repeat) && (InKey == EKeys::LeftBracket || InKey == EKeys::RightBracket))
289   Объявляет — const float OldValue = EdMode->UISettings->RampWidth;
290   Объявляет — const float SliderMin = 0.0f;
291   Объявляет — const float SliderMax = 8192.0f;
292   Объявляет — const float Diff = 0.05f;
294   Объявляет — float NewValue;
295   Если (InKey == EKeys::LeftBracket)
297     Записывает в NewValue значение OldValue - OldValue * Diff
298     Записывает в NewValue значение FMath::Min(NewValue, OldValue - 1.0f)
300   Иначе
302     Записывает в NewValue значение OldValue + OldValue * Diff
303     Записывает в NewValue значение FMath::Max(NewValue, OldValue + 1.0f)
306   Записывает в NewValue значение FMath::RoundToFloat(FMath::Clamp(NewValue, SliderMin, SliderMax))
308   Записывает в EdMode->UISettings->RampWidth значение NewValue
310   Возвращает true
313 Возвращает false
```

<a id="sym-1049661"></a>

## FLandscapeToolRamp::InputDelta

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 316 · function

```
bool FLandscapeToolRamp::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

AST · строки 316–331

```
318 Если (SelectedPoint != INDEX_NONE && InViewportClient->GetCurrentWidgetAxis() != EAxisList::None)
320   Если (const ALandscapeProxy* LandscapeProxy = EdMode->CurrentToolTarget.LandscapeInfo.IsValid() ? EdMode->CurrentToolTarget.LandscapeInfo->GetLandscapeProxy() : nullptr)
322     Объявляет — const FTransform LandscapeToWorld = LandscapeProxy->LandscapeActorToWorld();
324     Обновляет Points[SelectedPoint] операцией += с LandscapeToWorld.InverseTransformVector(InDrag)
327   Возвращает true
330 Возвращает false
```

<a id="sym-1049662"></a>

## FLandscapeToolRamp::Render

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 333 · function

```
void FLandscapeToolRamp::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 333–410

```
336 Объявляет — const ALandscapeProxy* LandscapeProxy = EdMode->CurrentToolTarget.LandscapeInfo.IsValid() ? EdMode->CurrentToolTarget.LandscapeInfo->GetLandscapeProxy() : nullptr;
337 Если ((LandscapeProxy != nullptr) && (NumPoints > 0))
339   Объявляет — const FTransform LandscapeToWorld = LandscapeProxy->LandscapeActorToWorld();
341   Объявляет — const FLinearColor SelectedSpriteColor = FLinearColor::White + (GEngine->GetSelectedMaterialColor() * GEngine->SelectionHighlightIntensity * 10);
343   Объявляет — FVector WorldPoints[2];
344   Цикл — for (int32 i = 0; i < NumPoints; i++)
346     Записывает в WorldPoints[i] значение LandscapeToWorld.TransformPosition(Points[i])
349   Объявляет — float SpriteScale = EdMode->UISettings->RampWidth / 4;
350   Если (NumPoints > 1)
352     Записывает в SpriteScale значение FMath::Min(SpriteScale, static_cast<float>((WorldPoints[1] - WorldPoints[0]).Size() / 2))
354   Записывает в SpriteScale значение FMath::Clamp<float>(SpriteScale, 10, 500)
356   Цикл — for (int8 i = 0; i < NumPoints; i++)
358     Объявляет — const FLinearColor SpriteColor = (i == SelectedPoint) ? SelectedSpriteColor : FLinearColor::White;
360     Вызывает PDI->SetHitProxy(new HLandscapeRampToolPointHitProxy(i))
361     Вызывает PDI->DrawSprite(WorldPoints[i], SpriteScale, SpriteScale, SpriteTexture->GetResource(), SpriteColor, SDPG_Foreground, /*U = */0.f, /*UL = */0.f, /*V = */0.f, /*VL = */0.f, SE_BLEND_Masked)
371   Вызывает PDI->SetHitProxy(NULL)
373   Если (NumPoints == 2)
375     Объявляет — const FVector Side = FVector::CrossProduct(Points[1] - Points[0], FVector(0, 0, 1)).GetSafeNormal2D();
376     Объявляет — FVector InnerSide = Side * (EdMode->UISettings->RampWidth * 0.5f * (1 - EdMode->UISettings->RampSideFalloff));
377     Объявляет — FVector OuterSide = Side * (EdMode->UISettings->RampWidth * 0.5f);
378     Записывает в InnerSide значение LandscapeToWorld.TransformVectorNoScale(InnerSide)
379     Записывает в OuterSide значение LandscapeToWorld.TransformVectorNoScale(OuterSide)
381     Объявляет — FVector InnerVerts[2][2];
382     Записывает в InnerVerts[0][0] значение WorldPoints[0] - InnerSide
383     Записывает в InnerVerts[0][1] значение WorldPoints[0] + InnerSide
384     Записывает в InnerVerts[1][0] значение WorldPoints[1] - InnerSide
385     Записывает в InnerVerts[1][1] значение WorldPoints[1] + InnerSide
387     Объявляет — FVector OuterVerts[2][2];
388     Записывает в OuterVerts[0][0] значение WorldPoints[0] - OuterSide
389     Записывает в OuterVerts[0][1] значение WorldPoints[0] + OuterSide
390     Записывает в OuterVerts[1][0] значение WorldPoints[1] - OuterSide
391     Записывает в OuterVerts[1][1] значение WorldPoints[1] + OuterSide
394     Вызывает DrawDashedLine(PDI, OuterVerts[0][0], OuterVerts[1][0], FColor::White, 50, SDPG_Foreground)
397     Вызывает DrawDashedLine(PDI, InnerVerts[0][0], InnerVerts[0][1], FColor::White, 50, SDPG_Foreground)
398     Вызывает PDI->DrawLine(InnerVerts[0][0], InnerVerts[0][1], FLinearColor::White, SDPG_World)
399     Вызывает DrawDashedLine(PDI, InnerVerts[0][0], InnerVerts[1][0], FColor::White, 50, SDPG_Foreground)
400     Вызывает PDI->DrawLine(InnerVerts[0][0], InnerVerts[1][0], FLinearColor::White, SDPG_World)
401     Вызывает DrawDashedLine(PDI, InnerVerts[0][1], InnerVerts[1][1], FColor::White, 50, SDPG_Foreground)
402     Вызывает PDI->DrawLine(InnerVerts[0][1], InnerVerts[1][1], FLinearColor::White, SDPG_World)
403     Вызывает DrawDashedLine(PDI, InnerVerts[1][0], InnerVerts[1][1], FColor::White, 50, SDPG_Foreground)
404     Вызывает PDI->DrawLine(InnerVerts[1][0], InnerVerts[1][1], FLinearColor::White, SDPG_World)
407     Вызывает DrawDashedLine(PDI, OuterVerts[0][1], OuterVerts[1][1], FColor::White, 50, SDPG_Foreground)
```

<a id="sym-1049663"></a>

## FLandscapeToolRamp::OverrideSelection

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 412 · function

```
bool FLandscapeToolRamp::OverrideSelection() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 412–415

```
414 Возвращает true
```

<a id="sym-1049664"></a>

## FLandscapeToolRamp::IsSelectionAllowed

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 417 · function

```
bool FLandscapeToolRamp::IsSelectionAllowed(AActor * InActor,bool bInSelection) const
```

AST · строки 417–426

```
420 Если (bInSelection)
422   Возвращает false
425 Возвращает true
```

<a id="sym-1049665"></a>

## FLandscapeToolRamp::UsesTransformWidget

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 428 · function

```
bool FLandscapeToolRamp::UsesTransformWidget() const
```

AST · строки 428–437

```
430 Если (SelectedPoint != INDEX_NONE)
433   Возвращает EdMode->CurrentToolTarget.LandscapeInfo.IsValid() && (EdMode->CurrentToolTarget.LandscapeInfo->GetLandscapeProxy() != nullptr)
436 Возвращает false
```

<a id="sym-1049666"></a>

## FLandscapeToolRamp::GetWidgetAxisToDraw

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 439 · function

```
EAxisList::Type FLandscapeToolRamp::GetWidgetAxisToDraw(UE::Widget::EWidgetMode CheckMode) const
```

AST · строки 439–454

```
441 Если (SelectedPoint != INDEX_NONE)
443   Если (CheckMode == UE::Widget::WM_Translate)
445     Возвращает EAxisList::XYZ
447   Иначе
449     Возвращает EAxisList::None
453 Возвращает EAxisList::None
```

<a id="sym-1049667"></a>

## FLandscapeToolRamp::GetWidgetLocation

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 456 · function

```
FVector FLandscapeToolRamp::GetWidgetLocation() const
```

AST · строки 456–469

```
458 Если (SelectedPoint != INDEX_NONE)
460   Объявляет — const ALandscapeProxy* LandscapeProxy = EdMode->CurrentToolTarget.LandscapeInfo->GetLandscapeProxy();
461   Если (LandscapeProxy)
463     Объявляет — const FTransform LandscapeToWorld = LandscapeProxy->LandscapeActorToWorld();
464     Возвращает LandscapeToWorld.TransformPosition(Points[SelectedPoint])
468 Возвращает FVector::ZeroVector
```

<a id="sym-1049668"></a>

## FLandscapeToolRamp::GetWidgetRotation

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 471 · function

```
FMatrix FLandscapeToolRamp::GetWidgetRotation() const
```

AST · строки 471–484

```
473 Если (SelectedPoint != INDEX_NONE)
475   Объявляет — const ALandscapeProxy* LandscapeProxy = EdMode->CurrentToolTarget.LandscapeInfo->GetLandscapeProxy();
476   Если (LandscapeProxy)
478     Объявляет — const FTransform LandscapeToWorld = LandscapeProxy->LandscapeActorToWorld();
479     Возвращает FQuatRotationTranslationMatrix(LandscapeToWorld.GetRotation(), FVector::ZeroVector)
483 Возвращает FMatrix::Identity
```

<a id="sym-1049669"></a>

## FLandscapeToolRamp::ApplyRamp

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 486 · function

```
void FLandscapeToolRamp::ApplyRamp()
```

AST · строки 486–613

```
488 Объявляет — FText Reason;
489 Если (!EdMode->CanEditLayer(&Reason))
491   Вызывает FMessageDialog::Open(EAppMsgType::Ok, Reason)
492   Завершает вызов без значения
495 Если (!CanApplyRamp())
497   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("RampApplyError", "Cannot apply ramp, make sure 2 control points are used."))
498   Завершает вызов без значения
501 Объявляет — FScopedTransaction Transaction(LOCTEXT("Ramp_Apply", "Landscape Editing: Add ramp"));
502 Объявляет — ALandscape* Landscape = EdMode->GetLandscape();
503 Объявляет — FGuid EditLayerGUID = EdMode->GetCurrentLayerGuid();
505 Объявляет — const ULandscapeInfo* LandscapeInfo = EdMode->CurrentToolTarget.LandscapeInfo.Get();
506 Объявляет — const ALandscapeProxy* LandscapeProxy = LandscapeInfo->GetLandscapeProxy();
507 Объявляет — const FTransform LandscapeToWorld = LandscapeProxy->LandscapeActorToWorld();
509 Объявляет — const FVector2D Side = FVector2D(FVector::CrossProduct(Points[1] - Points[0], FVector(0,0,1))).GetSafeNormal();
510 Объявляет — const FVector2D InnerSide = Side * (EdMode->UISettings->RampWidth * 0.5f * (1 - EdMode->UISettings->RampSideFalloff)) / LandscapeToWorld.GetScale3D().X;
511 Объявляет — const FVector2D OuterSide = Side * (EdMode->UISettings->RampWidth * 0.5f) / LandscapeToWorld.GetScale3D().X;
513 Объявляет — FVector2D InnerVerts[2][2];
514 Записывает в InnerVerts[0][0] значение FVector2D(Points[0]) - InnerSide
515 Записывает в InnerVerts[0][1] значение FVector2D(Points[0]) + InnerSide
516 Записывает в InnerVerts[1][0] значение FVector2D(Points[1]) - InnerSide
517 Записывает в InnerVerts[1][1] значение FVector2D(Points[1]) + InnerSide
519 Объявляет — FVector2D OuterVerts[2][2];
520 Записывает в OuterVerts[0][0] значение FVector2D(Points[0]) - OuterSide
521 Записывает в OuterVerts[0][1] значение FVector2D(Points[0]) + OuterSide
522 Записывает в OuterVerts[1][0] значение FVector2D(Points[1]) - OuterSide
523 Записывает в OuterVerts[1][1] значение FVector2D(Points[1]) + OuterSide
525 Объявляет — const double Heights[2] = { Points[0].Z * LANDSCAPE_INV_ZSCALE + LandscapeDataAccess::MidValue, Points[1].Z * LANDSCAPE_INV_ZSCALE + LandscapeDataAccess::MidValue };
530 Объявляет — int32 MinX = FMath::CeilToInt32(FMath::Min(FMath::Min(OuterVerts[0][0].X, OuterVerts[0][1].X), FMath::Min(OuterVerts[1][0].X, OuterVerts[1][1].X))) - 1;
531 Объявляет — int32 MinY = FMath::CeilToInt32(FMath::Min(FMath::Min(OuterVerts[0][0].Y, OuterVerts[0][1].Y), FMath::Min(OuterVerts[1][0].Y, OuterVerts[1][1].Y))) - 1;
532 Объявляет — int32 MaxX = FMath::FloorToInt32(FMath::Max(FMath::Max(OuterVerts[0][0].X, OuterVerts[0][1].X), FMath::Max(OuterVerts[1][0].X, OuterVerts[1][1].X))) + 1;
533 Объявляет — int32 MaxY = FMath::FloorToInt32(FMath::Max(FMath::Max(OuterVerts[0][0].Y, OuterVerts[0][1].Y), FMath::Max(OuterVerts[1][0].Y, OuterVerts[1][1].Y))) + 1;
536 Объявляет — int32 LandscapeMinX, LandscapeMinY, LandscapeMaxX, LandscapeMaxY;
537 Если (!LandscapeInfo->GetLandscapeExtent(LandscapeMinX, LandscapeMinY, LandscapeMaxX, LandscapeMaxY))
539   Завершает вызов без значения
542 Записывает в MinX значение FMath::Max(MinX, LandscapeMinX)
543 Записывает в MinY значение FMath::Max(MinY, LandscapeMinY)
544 Записывает в MaxX значение FMath::Min(MaxX, LandscapeMaxX)
545 Записывает в MaxY значение FMath::Min(MaxY, LandscapeMaxY)
547 Если (MinX > MaxX || MinY > MaxY)
550   Завершает вызов без значения
554 Объявляет — FLandscapeEditDataInterface LandscapeEdit(EdMode->CurrentToolTarget.LandscapeInfo.Get(), EditLayerGUID);
555 Объявляет — FLandscapeHeightCache HeightCache(EdMode->CurrentToolTarget.LandscapeInfo.Get());
556 Объявляет — FLandscapeEditLayerStackDataCache<FHeightmapToolTarget> EditLayerHeightDataCache(EdMode->CurrentToolTarget.LandscapeInfo.Get(), HeightCache);
557 Вызывает EditLayerHeightDataCache.SetCacheEditingLayer(EditLayerGUID)
559 Объявляет — const bool bCombinedLayerOperation = EdMode->UISettings->bCombinedLayersOperation && Landscape;
560 Вызывает EditLayerHeightDataCache.Initialize(bCombinedLayerOperation)
563 Объявляет — bool bRaiseTerrain = true;
564 Объявляет — bool bLowerTerrain = true;
565 Если (bRaiseTerrain || bLowerTerrain)
567   Объявляет — TArray<uint16> Data;
568   Вызывает Data.AddZeroed((1 + MaxY - MinY) * (1 + MaxX - MinX))
570   Объявляет — int32 ValidMinX = MinX;
571   Объявляет — int32 ValidMinY = MinY;
572   Объявляет — int32 ValidMaxX = MaxX;
573   Объявляет — int32 ValidMaxY = MaxY;
574   Объявляет — const bool bHasData = EditLayerHeightDataCache.Read(ValidMinX, ValidMinY, ValidMaxX, ValidMaxY, Data);
576   Если (!bHasData || ValidMinX > ValidMaxX || ValidMinY > ValidMaxY)
579     Завершает вызов без значения
582   Вызывает FLandscapeEditDataInterface::ShrinkData(Data, MinX, MinY, MaxX, MaxY, ValidMinX, ValidMinY, ValidMaxX, ValidMaxY)
584   Записывает в MinX значение ValidMinX
585   Записывает в MinY значение ValidMinY
586   Записывает в MaxX значение ValidMaxX
587   Записывает в MaxY значение ValidMaxY
589   Объявляет — FTriangleRasterizer<FLandscapeRampToolHeightRasterPolicy> Rasterizer( FLandscapeRampToolHeightRasterPolicy(Data, MinX, MinY, MaxX, MaxY, bRaiseTerrain, bLowerTerrain));
593   Вызывает Rasterizer.DrawTriangle(FVector2D(0, Heights[0]), FVector2D(1, Heights[0]), FVector2D(0, Heights[1]), OuterVerts[0][0], InnerVerts[0][0], OuterVerts[1][0], false)
594   Вызывает Rasterizer.DrawTriangle(FVector2D(1, Heights[0]), FVector2D(0, Heights[1]), FVector2D(1, Heights[1]), InnerVerts[0][0], OuterVerts[1][0], InnerVerts[1][0], false)
597   Вызывает Rasterizer.DrawTriangle(FVector2D(1, Heights[0]), FVector2D(1, Heights[0]), FVector2D(1, Heights[1]), InnerVerts[0][0], InnerVerts[0][1], InnerVerts[1][0], false)
598   Вызывает Rasterizer.DrawTriangle(FVector2D(1, Heights[0]), FVector2D(1, Heights[1]), FVector2D(1, Heights[1]), InnerVerts[0][1], InnerVerts[1][0], InnerVerts[1][1], false)
601   Вызывает Rasterizer.DrawTriangle(FVector2D(1, Heights[0]), FVector2D(0, Heights[0]), FVector2D(1, Heights[1]), InnerVerts[0][1], OuterVerts[0][1], InnerVerts[1][1], false)
602   Вызывает Rasterizer.DrawTriangle(FVector2D(0, Heights[0]), FVector2D(1, Heights[1]), FVector2D(0, Heights[1]), OuterVerts[0][1], InnerVerts[1][1], OuterVerts[1][1], false)
604   Вызывает EditLayerHeightDataCache.Write(MinX, MinY, MaxX, MaxY, Data)
607   Вызывает LandscapeInfo->DirtyRuntimeVirtualTextureForLandscapeArea(MinX, MinY, MaxX, MaxY)
609 Если (Landscape)
611   Вызывает Landscape->RequestLayersContentUpdate(ELandscapeLayerUpdateMode::Update_Heightmap_All)
```

<a id="sym-1049670"></a>

## FLandscapeToolRamp::CanApplyRamp

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 615 · function

```
bool FLandscapeToolRamp::CanApplyRamp()
```

AST · строки 615–618

```
617 Возвращает EdMode->CanEditLayer() && (NumPoints == 2)
```

<a id="sym-1049671"></a>

## FLandscapeToolRamp::ResetRamp

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 620 · function

```
void FLandscapeToolRamp::ResetRamp()
```

AST · строки 620–624

```
622 Записывает в NumPoints значение 0
623 Записывает в SelectedPoint значение INDEX_NONE
```

<a id="sym-1049672"></a>

## FEdModeLandscape::ApplyRampTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 627 · function

```
void FEdModeLandscape::ApplyRampTool()
```

AST · строки 627–635

```
629 Если (CurrentTool->GetToolName() == FName("Ramp"))
631   Объявляет — FLandscapeToolRamp* RampTool = (FLandscapeToolRamp*)CurrentTool;
632   Вызывает RampTool->ApplyRamp()
633   Вызывает GEditor->RedrawLevelEditingViewports()
```

<a id="sym-1049673"></a>

## FEdModeLandscape::CanApplyRampTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 637 · function

```
bool FEdModeLandscape::CanApplyRampTool()
```

AST · строки 637–646

```
639 Если (CurrentTool->GetToolName() == FName("Ramp"))
641   Объявляет — FLandscapeToolRamp* RampTool = (FLandscapeToolRamp*)CurrentTool;
643   Возвращает RampTool->CanApplyRamp()
645 Возвращает false
```

<a id="sym-1049674"></a>

## FEdModeLandscape::ResetRampTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 648 · function

```
void FEdModeLandscape::ResetRampTool()
```

AST · строки 648–656

```
650 Если (CurrentTool->GetToolName() == FName("Ramp"))
652   Объявляет — FLandscapeToolRamp* RampTool = (FLandscapeToolRamp*)CurrentTool;
653   Вызывает RampTool->ResetRamp()
654   Вызывает GEditor->RedrawLevelEditingViewports()
```

<a id="sym-1049675"></a>

## FEdModeLandscape::InitializeTool_Ramp

Source/Editor/LandscapeEditor/Private/LandscapeEdModeRampTool.cpp, строка 661 · function

```
void FEdModeLandscape::InitializeTool_Ramp()
```

AST · строки 661–666

```
663 Объявляет — auto Tool_Ramp = MakeUnique<FLandscapeToolRamp>(this);
664 Вызывает Tool_Ramp->ValidBrushes.Add("BrushSet_Dummy")
665 Вызывает LandscapeTools.Add(MoveTemp(Tool_Ramp))
```

<a id="sym-1049676"></a>

## FLandscapeToolSplines::FLandscapeToolSplines

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 53 · function

```
FLandscapeToolSplines::FLandscapeToolSplines(FEdModeLandscape * InEdMode)
```

AST · строки 53–80

```
54 Инициализирует — : EdMode(InEdMode) , LandscapeInfo(nullptr) , SplineSelection(nullptr) , DraggingTangent_Segment(nullptr) , DraggingTangent_Length(0.0f) , DraggingTangent_CacheCoordSpace(ECoordSystem::COORD_None) , DraggingTangent_End(false) , bMovingControlPoint(false) , bAutoRotateOnJoin(true) , bAlwaysRotateForward(false) , bAutoChangeConnectionsOnMove(true) , bDeleteLooseEnds(false) , bCopyMeshToNewControlPoint(false) , bAllowDuplication(true) , bDuplicatingControlPoint(false) , bUpdatingAddSegment(false) , DuplicateDelay(0) , DuplicateDelayAccumulatedDrag(FVector::ZeroVector) , DuplicateCachedRotation(FRotator::ZeroRotator) , DuplicateCacheSplitSegmentParam(0.0f) , DuplicateCacheSplitSegmentTangentLenStart(0.0f) , DuplicateCacheSplitSegmentTangentLenEnd(0.0f) , DuplicateCacheSplitSegmentTangentLen(0.0f)
79 Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-1049677"></a>

## FLandscapeToolSplines::AddReferencedObjects

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 82 · function

```
void FLandscapeToolSplines::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 82–87

```
84 Вызывает Collector.AddReferencedObject(LandscapeInfo)
85 Вызывает Collector.AddReferencedObject(SplineSelection)
86 Вызывает Collector.AddReferencedObject(DraggingTangent_Segment)
```

<a id="sym-1049678"></a>

## FLandscapeToolSplines::~FLandscapeToolSplines

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 89 · function

```
FLandscapeToolSplines::~FLandscapeToolSplines()
```

AST · строки 89–97

```
92 Если (UObjectInitialized() && !IsEngineExitRequested())
95   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-1049679"></a>

## FLandscapeToolSplines::GetToolName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 99 · function

```
const TCHAR * FLandscapeToolSplines::GetToolName() const
```

Возвращает результат TEXT с аргументами "Splines". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает TEXT("Splines")
```

<a id="sym-1049680"></a>

## FLandscapeToolSplines::GetDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 100 · function

```
FText FLandscapeToolSplines::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Splines", "Splines". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Splines", "Splines")
```

<a id="sym-1049681"></a>

## FLandscapeToolSplines::GetDisplayMessage

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 101 · function

```
FText FLandscapeToolSplines::GetDisplayMessage() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealEd", "LandscapeMode_Splines_Message", "Create a Landscape Spline to carve your landscape, modify blendmasks and deform meshes into roads and other linear features.  Spline mesh settings can be found in the details panel when you have  segments selected.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает NSLOCTEXT("UnrealEd", "LandscapeMode_Splines_Message", "Create a Landscape Spline to carve your landscape, modify blendmasks and deform meshes into roads and other linear features.  Spline mesh settings can be found in the details panel when you have  segments selected.")
```

<a id="sym-1049682"></a>

## FLandscapeToolSplines::SetEditRenderType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 103 · function

```
void FLandscapeToolSplines::SetEditRenderType()
```

AST · строки 103–103

```
103 Записывает в GLandscapeEditRenderMode значение ELandscapeEditRenderMode::None | (GLandscapeEditRenderMode & ELandscapeEditRenderMode::BitMaskForMask)
```

<a id="sym-1049683"></a>

## FLandscapeToolSplines::SupportsMask

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 104 · function

```
bool FLandscapeToolSplines::SupportsMask() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 104–104

```
104 Возвращает false
```

<a id="sym-1049684"></a>

## FLandscapeToolSplines::AddSegment

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 106 · function

```
void FLandscapeToolSplines::AddSegment(ULandscapeSplineControlPoint * Start,ULandscapeSplineControlPoint * End,bool bAutoRotateStart,bool bAutoRotateEnd)
```

AST · строки 106–229

```
108 Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_AddSegment", "Add Landscape Spline Segment"));
110 Если (Start == End)
113   Завершает вызов без значения
116 Если (Start->GetOuterULandscapeSplinesComponent() != End->GetOuterULandscapeSplinesComponent())
119   Завершает вызов без значения
122 Перебор — for (const FLandscapeSplineConnection& Connection : Start->ConnectedSegments)
125   Если (Connection.GetFarConnection().ControlPoint == End)
128     Завершает вызов без значения
132 Объявляет — ULandscapeSplinesComponent* SplinesComponent = Start->GetOuterULandscapeSplinesComponent();
133 Вызывает SplinesComponent->Modify()
134 Вызывает Start->Modify()
135 Вызывает End->Modify()
137 Объявляет — ULandscapeSplineSegment* NewSegment = NewObject<ULandscapeSplineSegment>(SplinesComponent, NAME_None, RF_Transactional);
138 Вызывает SplinesComponent->Segments.Add(NewSegment)
140 Записывает в NewSegment->Connections[0].ControlPoint значение Start
141 Записывает в NewSegment->Connections[1].ControlPoint значение End
143 Записывает в NewSegment->Connections[0].SocketName значение Start->GetBestConnectionTo(End->Location)
144 Записывает в NewSegment->Connections[1].SocketName значение End->GetBestConnectionTo(Start->Location)
146 Объявляет — FVector StartLocation;
146 Объявляет — FRotator StartRotation;
147 Вызывает Start->GetConnectionLocationAndRotation(NewSegment->Connections[0].SocketName, StartLocation, StartRotation)
148 Объявляет — FVector EndLocation;
148 Объявляет — FRotator EndRotation;
149 Вызывает End->GetConnectionLocationAndRotation(NewSegment->Connections[1].SocketName, EndLocation, EndRotation)
152 Записывает в NewSegment->Connections[0].TangentLen значение static_cast<float>((EndLocation - StartLocation).Size())
153 Записывает в NewSegment->Connections[1].TangentLen значение NewSegment->Connections[0].TangentLen
155 Вызывает NewSegment->AutoFlipTangents()
158 Объявляет — ULandscapeSplineSegment* CopyFromSegment = nullptr;
159 Если (Start->ConnectedSegments.Num() > 0)
161   Записывает в CopyFromSegment значение Start->ConnectedSegments[0].Segment
163 Иначе
163   Если (End->ConnectedSegments.Num() > 0)
165     Записывает в CopyFromSegment значение End->ConnectedSegments[0].Segment
167   Иначе
172 Если (CopyFromSegment != nullptr)
174   Записывает в NewSegment->LayerName значение CopyFromSegment->LayerName
175   Записывает в NewSegment->SplineMeshes значение CopyFromSegment->SplineMeshes
176   Записывает в NewSegment->LDMaxDrawDistance значение CopyFromSegment->LDMaxDrawDistance
177   Записывает в NewSegment->bRaiseTerrain значение CopyFromSegment->bRaiseTerrain
178   Записывает в NewSegment->bLowerTerrain значение CopyFromSegment->bLowerTerrain
179   Записывает в NewSegment->bPlaceSplineMeshesInStreamingLevels значение CopyFromSegment->bPlaceSplineMeshesInStreamingLevels
180   Записывает в NewSegment->BodyInstance значение CopyFromSegment->BodyInstance
181   Записывает в NewSegment->bCastShadow значение CopyFromSegment->bCastShadow
182   Записывает в NewSegment->TranslucencySortPriority значение CopyFromSegment->TranslucencySortPriority
183   Записывает в NewSegment->RuntimeVirtualTextures значение CopyFromSegment->RuntimeVirtualTextures
184   Записывает в NewSegment->VirtualTextureLodBias значение CopyFromSegment->VirtualTextureLodBias
185   Записывает в NewSegment->VirtualTextureCullMips значение CopyFromSegment->VirtualTextureCullMips
186   Записывает в NewSegment->VirtualTextureRenderPassType значение CopyFromSegment->VirtualTextureRenderPassType
187   Записывает в NewSegment->bRenderCustomDepth значение CopyFromSegment->bRenderCustomDepth
188   Записывает в NewSegment->CustomDepthStencilWriteMask значение CopyFromSegment->CustomDepthStencilWriteMask
189   Записывает в NewSegment->CustomDepthStencilValue значение CopyFromSegment->CustomDepthStencilValue
192 Вызывает Start->ConnectedSegments.Add(FLandscapeSplineConnection(NewSegment, 0))
193 Вызывает End->ConnectedSegments.Add(FLandscapeSplineConnection(NewSegment, 1))
195 Объявляет — bool bUpdatedStart = false;
196 Объявляет — bool bUpdatedEnd = false;
197 Если (bAutoRotateStart)
199   Вызывает Start->AutoCalcRotation(bAlwaysRotateForward)
200   Вызывает Start->UpdateSplinePoints()
201   Записывает в bUpdatedStart значение true
203 Если (bAutoRotateEnd)
205   Вызывает End->AutoCalcRotation(bAlwaysRotateForward)
206   Вызывает End->UpdateSplinePoints()
207   Записывает в bUpdatedEnd значение true
211 Если (!bUpdatedStart && Start->Mesh)
213   Вызывает Start->UpdateSplinePoints()
215 Если (!bUpdatedEnd && End->Mesh)
217   Вызывает End->UpdateSplinePoints()
221 Если (!(bUpdatedStart || bUpdatedEnd))
223   Вызывает NewSegment->UpdateSplinePoints()
227 Вызывает SplineSelection->ResetNavigationPath()
228 Вызывает SplineSelection->SelectNavigationControlPoint(Start)
```

<a id="sym-1049685"></a>

## FLandscapeToolSplines::FlipSelectedSplineSegments

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 231 · function

```
void FLandscapeToolSplines::FlipSelectedSplineSegments()
```

AST · строки 231–238

```
233 Перебор — for (ULandscapeSplineSegment* Segment : SplineSelection->GetSelectedSplineSegments())
235   Вызывает FlipSegment(Segment)
237 Вызывает EdMode->AutoUpdateDirtyLandscapeSplines()
```

<a id="sym-1049686"></a>

## FLandscapeToolSplines::UpdateAddSegment

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 241 · function

```
bool FLandscapeToolSplines::UpdateAddSegment(ULandscapeSplineControlPoint * ControlPoint,FVector Location)
```

AST · строки 241–310

```
243 Если (ControlPoint->ConnectedSegments.Num() != 1)
245   Возвращает false
248 Объявляет — ULandscapeSplineSegment* Segment = ControlPoint->ConnectedSegments[0].Segment;
249 Объявляет — bool bAutoRotateStart = ControlPoint == Segment->Connections[0].ControlPoint ? false : bAutoRotateOnJoin;
250 Объявляет — bool bAutoRotateEnd = ControlPoint == Segment->Connections[1].ControlPoint ? false : bAutoRotateOnJoin;
252 Объявляет — ULandscapeSplineControlPoint* Start = Segment->Connections[0].ControlPoint;
253 Объявляет — ULandscapeSplineControlPoint* End = Segment->Connections[1].ControlPoint;
255 Записывает в ControlPoint->Location значение Location
257 Объявляет — FVector StartLocation;
257 Объявляет — FRotator StartRotation;
258 Вызывает Start->GetConnectionLocationAndRotation(Segment->Connections[0].SocketName, StartLocation, StartRotation)
259 Объявляет — FVector EndLocation;
259 Объявляет — FRotator EndRotation;
260 Вызывает End->GetConnectionLocationAndRotation(Segment->Connections[1].SocketName, EndLocation, EndRotation)
263 Записывает в Segment->Connections[0].TangentLen значение static_cast<float>((EndLocation - StartLocation).Size())
264 Записывает в Segment->Connections[1].TangentLen значение Segment->Connections[0].TangentLen
266 Вызывает Segment->AutoFlipTangents()
268 Объявляет — bool bUpdatedStart = false;
269 Объявляет — bool bUpdatedEnd = false;
270 Если (bAutoRotateStart)
272   Вызывает Start->AutoCalcRotation(bAlwaysRotateForward)
273   Вызывает Start->UpdateSplinePoints()
274   Записывает в bUpdatedStart значение true
277 Если (bAutoRotateEnd)
279   Вызывает End->AutoCalcRotation(bAlwaysRotateForward)
280   Вызывает End->UpdateSplinePoints()
281   Записывает в bUpdatedEnd значение true
285 Если (!bUpdatedStart && (Start->Mesh || Start == ControlPoint))
287   Вызывает Start->UpdateSplinePoints()
288   Записывает в bUpdatedStart значение true
290 Если (!bUpdatedEnd && (End->Mesh || End == ControlPoint))
292   Вызывает End->UpdateSplinePoints()
293   Записывает в bUpdatedEnd значение true
297 Если (!(bUpdatedStart || bUpdatedEnd))
299   Вызывает Segment->UpdateSplinePoints()
302 Объявляет — ULandscapeSplinesComponent* SplinesComponent = ControlPoint->GetOuterULandscapeSplinesComponent();
303 Вызывает SplinesComponent->MarkRenderStateDirty()
306 Вызывает SplineSelection->ResetNavigationPath()
307 Вызывает SplineSelection->SelectNavigationControlPoint(Start)
309 Возвращает true
```

<a id="sym-1049687"></a>

## FLandscapeToolSplines::AddControlPoint

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 312 · function

```
void FLandscapeToolSplines::AddControlPoint(ULandscapeSplinesComponent * SplinesComponent,const FVector & LocalLocation)
```

AST · строки 312–387

```
314 Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_AddControlPoint", "Add Landscape Spline Control Point"));
316 Вызывает SplinesComponent->Modify()
318 Объявляет — ULandscapeSplineControlPoint* NewControlPoint = NewObject<ULandscapeSplineControlPoint>(SplinesComponent, NAME_None, RF_Transactional);
319 Вызывает SplinesComponent->ControlPoints.Add(NewControlPoint)
321 Записывает в NewControlPoint->Location значение LocalLocation
323 Объявляет — const TArray<ULandscapeSplineControlPoint*> SelectedSplineControlPoints = SplineSelection->GetSelectedSplineControlPoints();
325 Если (SelectedSplineControlPoints.Num() > 0)
327   Объявляет — ULandscapeSplineControlPoint* FirstPoint = *SelectedSplineControlPoints.CreateConstIterator();
329   Если (bDuplicatingControlPoint)
331     Записывает в NewControlPoint->Rotation значение FirstPoint->Rotation
333   Иначе
335     Объявляет — FVector NewSegmentDirection = (NewControlPoint->Location - FirstPoint->Location) * (FirstPoint->ConnectedSegments.Num() == 0 || FirstPoint->ConnectedSegments[0].End ? 1.0f : -1.0f);
336     Записывает в NewControlPoint->Rotation значение NewSegmentDirection.Rotation()
339   Записывает в NewControlPoint->Width значение FirstPoint->Width
340   Записывает в NewControlPoint->LayerWidthRatio значение FirstPoint->LayerWidthRatio
341   Записывает в NewControlPoint->SideFalloff значение FirstPoint->SideFalloff
342   Записывает в NewControlPoint->LeftSideFalloffFactor значение FirstPoint->LeftSideFalloffFactor
343   Записывает в NewControlPoint->RightSideFalloffFactor значение FirstPoint->RightSideFalloffFactor
344   Записывает в NewControlPoint->LeftSideLayerFalloffFactor значение FirstPoint->LeftSideLayerFalloffFactor
345   Записывает в NewControlPoint->RightSideLayerFalloffFactor значение FirstPoint->RightSideLayerFalloffFactor
346   Записывает в NewControlPoint->EndFalloff значение FirstPoint->EndFalloff
348   Если (bCopyMeshToNewControlPoint)
350     Записывает в NewControlPoint->Mesh значение FirstPoint->Mesh
351     Записывает в NewControlPoint->MeshScale значение FirstPoint->MeshScale
352     Записывает в NewControlPoint->bPlaceSplineMeshesInStreamingLevels значение FirstPoint->bPlaceSplineMeshesInStreamingLevels
353     Записывает в NewControlPoint->BodyInstance значение FirstPoint->BodyInstance
354     Записывает в NewControlPoint->bCastShadow значение FirstPoint->bCastShadow
357   Перебор — for (ULandscapeSplineControlPoint* ControlPoint : SelectedSplineControlPoints)
359     Если (ControlPoint->ConnectedSegments.Num() == 0 || ControlPoint->ConnectedSegments[0].End)
361       Вызывает AddSegment(ControlPoint, NewControlPoint, bAutoRotateOnJoin, !bDuplicatingControlPoint)
363     Иначе
365       Вызывает AddSegment(NewControlPoint, ControlPoint, !bDuplicatingControlPoint, bAutoRotateOnJoin)
369 Иначе
372   Вызывает NewControlPoint->UpdateSplinePoints()
375 Вызывает SplineSelection->ResetNavigationPath()
376 Вызывает SplineSelection->SelectControlPoint(NewControlPoint, ESplineNavigationFlags::UpdatePropertiesWindows)
378 Вызывает EdMode->AutoUpdateDirtyLandscapeSplines()
379 Если (!SplinesComponent->IsRegistered())
381   Вызывает SplinesComponent->RegisterComponent()
383 Иначе
385   Вызывает SplinesComponent->MarkRenderStateDirty()
```

<a id="sym-1049688"></a>

## FLandscapeToolSplines::DeleteSegment

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 389 · function

```
void FLandscapeToolSplines::DeleteSegment(ULandscapeSplineSegment * ToDelete,bool bInDeleteLooseEnds)
```

AST · строки 389–436

```
391 Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_DeleteSegment", "Delete Landscape Spline Segment"));
393 Объявляет — ULandscapeSplinesComponent* SplinesComponent = ToDelete->GetOuterSafe();
394 Если (!SplinesComponent)
397   Завершает вызов без значения
400 Если (SplineSelection->IsSegmentSelected(ToDelete))
402   Вызывает SplineSelection->DeSelectSegment(ToDelete, ESplineNavigationFlags::None)
405 Вызывает SplinesComponent->Modify()
407 Вызывает ToDelete->Modify()
408 Вызывает ToDelete->DeleteSplinePoints()
410 Вызывает ToDelete->Connections[0].ControlPoint->Modify()
411 Вызывает ToDelete->Connections[1].ControlPoint->Modify()
412 Вызывает ToDelete->Connections[0].ControlPoint->ConnectedSegments.Remove(FLandscapeSplineConnection(ToDelete, 0))
413 Вызывает ToDelete->Connections[1].ControlPoint->ConnectedSegments.Remove(FLandscapeSplineConnection(ToDelete, 1))
415 Если (bInDeleteLooseEnds)
417   Если (ToDelete->Connections[0].ControlPoint->ConnectedSegments.Num() == 0)
419     Вызывает SplinesComponent->ControlPoints.Remove(ToDelete->Connections[0].ControlPoint)
421   Если (ToDelete->Connections[1].ControlPoint != ToDelete->Connections[0].ControlPoint && ToDelete->Connections[1].ControlPoint->ConnectedSegments.Num() == 0)
424     Вызывает SplinesComponent->ControlPoints.Remove(ToDelete->Connections[1].ControlPoint)
428 Вызывает SplinesComponent->Segments.Remove(ToDelete)
429 Вызывает SplineSelection->ResetNavigationPath()
431 Вызывает ToDelete->Connections[0].ControlPoint->UpdateSplinePoints()
432 Вызывает ToDelete->Connections[1].ControlPoint->UpdateSplinePoints()
434 Вызывает EdMode->AutoUpdateDirtyLandscapeSplines()
435 Вызывает SplinesComponent->MarkRenderStateDirty()
```

<a id="sym-1049689"></a>

## FLandscapeToolSplines::DeleteControlPoint

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 438 · function

```
void FLandscapeToolSplines::DeleteControlPoint(ULandscapeSplineControlPoint * ToDelete,bool bInDeleteLooseEnds)
```

AST · строки 438–552

```
440 Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_DeleteControlPoint", "Delete Landscape Spline Control Point"));
442 Объявляет — ULandscapeSplinesComponent* SplinesComponent = ToDelete->GetOuterSafe();
443 Если (!SplinesComponent)
446   Завершает вызов без значения
451 Объявляет — bool bConnectable = ToDelete->ConnectedSegments.Num() == 2 && ToDelete->ConnectedSegments[0].Segment != ToDelete->ConnectedSegments[1].Segment;
452 Объявляет — int32 ConnectChoice = EAppReturnType::No;
453 Если (bConnectable)
455   Записывает в ConnectChoice значение FMessageDialog::Open(EAppMsgType::YesNoCancel, LOCTEXT("WantToJoinControlPoint", "Control point has two segments attached, do you want to join them?"))
457   Если (ConnectChoice == EAppReturnType::Cancel)
459     Завершает вызов без значения
466 Если (SplineSelection->IsControlPointSelected(ToDelete))
468   Вызывает SplineSelection->DeselectControlPoint(ToDelete, ESplineNavigationFlags::None)
471 Вызывает SplinesComponent->Modify()
472 Вызывает ToDelete->Modify()
473 Вызывает ToDelete->DeleteSplinePoints()
474 Вызывает SplineSelection->ResetNavigationPath()
476 Если (bConnectable)
478   Выбор ветви — switch (ConnectChoice)
480     Ветка EAppReturnType::Yes
483       Объявляет — TArray<FLandscapeSplineConnection>& Connections = ToDelete->ConnectedSegments;
484       Вызывает Connections[0].Segment->Modify()
485       Вызывает Connections[1].Segment->Modify()
487       Записывает в Connections[0].GetNearConnection() значение Connections[1].GetFarConnection()
488       Вызывает Connections[0].Segment->UpdateSplinePoints()
490       Вызывает Connections[1].Segment->DeleteSplinePoints()
493       Объявляет — ULandscapeSplineControlPoint* OtherEnd = Connections[1].GetFarConnection().ControlPoint;
494       Вызывает OtherEnd->Modify()
496       Объявляет — FLandscapeSplineConnection* OtherConnection = OtherEnd->ConnectedSegments.FindByKey(FLandscapeSplineConnection(Connections[1].Segment, 1 - Connections[1].End));
497       Записывает в *OtherConnection значение FLandscapeSplineConnection(Connections[0].Segment, Connections[0].End)
499       Вызывает SplinesComponent->Segments.Remove(Connections[1].Segment)
501       Вызывает ToDelete->ConnectedSegments.Empty()
503       Вызывает SplinesComponent->ControlPoints.Remove(ToDelete)
504       Вызывает EdMode->AutoUpdateDirtyLandscapeSplines()
505       Вызывает SplinesComponent->MarkRenderStateDirty()
507       Завершает вызов без значения
509     Ветка EAppReturnType::No
511       Выходит из ближайшего цикла или switch — break;
512     Ветка default
513       Вызывает check(false)
514       Выходит из ближайшего цикла или switch — break;
518 Перебор — for (FLandscapeSplineConnection& Connection : ToDelete->ConnectedSegments)
520   Вызывает Connection.Segment->Modify()
521   Вызывает Connection.Segment->DeleteSplinePoints()
526   Объявляет — ULandscapeSplineControlPoint* OtherEnd = Connection.GetFarConnection().ControlPoint;
527   Вызывает OtherEnd->Modify()
528   Вызывает OtherEnd->ConnectedSegments.Remove(FLandscapeSplineConnection(Connection.Segment, 1 - Connection.End))
530   Если (OtherEnd->GetOuterSafe() != nullptr)
532     Вызывает OtherEnd->UpdateSplinePoints()
535   Вызывает SplinesComponent->Segments.Remove(Connection.Segment)
537   Если (bInDeleteLooseEnds)
539     Если (OtherEnd != ToDelete && OtherEnd->ConnectedSegments.Num() == 0)
542       Вызывает SplinesComponent->ControlPoints.Remove(OtherEnd)
547 Вызывает ToDelete->ConnectedSegments.Empty()
549 Вызывает SplinesComponent->ControlPoints.Remove(ToDelete)
550 Вызывает EdMode->AutoUpdateDirtyLandscapeSplines()
551 Вызывает SplinesComponent->MarkRenderStateDirty()
```

<a id="sym-1049690"></a>

## FLandscapeToolSplines::SplitSegment

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 554 · function

```
void FLandscapeToolSplines::SplitSegment(ULandscapeSplineSegment * Segment,const FVector & LocalLocation)
```

AST · строки 554–638

```
556 Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_SplitSegment", "Split Landscape Spline Segment"));
558 Объявляет — ULandscapeSplinesComponent* SplinesComponent = Segment->GetOuterULandscapeSplinesComponent();
559 Вызывает SplinesComponent->Modify()
560 Вызывает Segment->Modify()
561 Вызывает Segment->Connections[1].ControlPoint->Modify()
563 Объявляет — float t;
564 Объявляет — FVector Location;
565 Объявляет — FVector Tangent;
566 Вызывает Segment->FindNearest(LocalLocation, t, Location, Tangent)
568 Если (bDuplicatingControlPoint)
570   Записывает в DuplicateCacheSplitSegmentParam значение t
571   Записывает в DuplicateCacheSplitSegmentTangentLenStart значение Segment->Connections[0].TangentLen
572   Записывает в DuplicateCacheSplitSegmentTangentLenEnd значение Segment->Connections[1].TangentLen
573   Записывает в DuplicateCacheSplitSegmentTangentLen значение static_cast<float>(Tangent.Size())
576 Объявляет — ULandscapeSplineControlPoint* NewControlPoint = NewObject<ULandscapeSplineControlPoint>(SplinesComponent, NAME_None, RF_Transactional);
577 Вызывает SplinesComponent->ControlPoints.Add(NewControlPoint)
579 Если (bDuplicatingControlPoint)
581   Записывает в NewControlPoint->Location значение LocalLocation
582   Записывает в NewControlPoint->Rotation значение DuplicateCachedRotation
584 Иначе
586   Записывает в NewControlPoint->Location значение Location
587   Записывает в NewControlPoint->Rotation значение Tangent.Rotation()
588   Записывает в NewControlPoint->Rotation.Roll значение FMath::Lerp(Segment->Connections[0].ControlPoint->Rotation.Roll, Segment->Connections[1].ControlPoint->Rotation.Roll, t)
591 Записывает в NewControlPoint->Width значение FMath::Lerp(Segment->Connections[0].ControlPoint->Width, Segment->Connections[1].ControlPoint->Width, t)
592 Записывает в NewControlPoint->LayerWidthRatio значение FMath::Lerp(Segment->Connections[0].ControlPoint->LayerWidthRatio, Segment->Connections[1].ControlPoint->LayerWidthRatio, t)
593 Записывает в NewControlPoint->SideFalloff значение FMath::Lerp(Segment->Connections[0].ControlPoint->SideFalloff, Segment->Connections[1].ControlPoint->SideFalloff, t)
594 Записывает в NewControlPoint->EndFalloff значение FMath::Lerp(Segment->Connections[0].ControlPoint->EndFalloff, Segment->Connections[1].ControlPoint->EndFalloff, t)
595 Записывает в NewControlPoint->LeftSideFalloffFactor значение FMath::Clamp(FMath::Lerp(Segment->Connections[0].ControlPoint->LeftSideFalloffFactor, Segment->Connections[1].ControlPoint->LeftSideFalloffFactor, t), 0.f, 1.f)
596 Записывает в NewControlPoint->RightSideFalloffFactor значение FMath::Clamp(FMath::Lerp(Segment->Connections[0].ControlPoint->RightSideFalloffFactor, Segment->Connections[1].ControlPoint->RightSideFalloffFactor, t), 0.f, 1.f)
597 Записывает в NewControlPoint->LeftSideLayerFalloffFactor значение FMath::Clamp(FMath::Lerp(Segment->Connections[0].ControlPoint->LeftSideLayerFalloffFactor, Segment->Connections[1].ControlPoint->LeftSideLayerFalloffFactor, t), 0.f, 1.f)
598 Записывает в NewControlPoint->RightSideLayerFalloffFactor значение FMath::Clamp(FMath::Lerp(Segment->Connections[0].ControlPoint->RightSideLayerFalloffFactor, Segment->Connections[1].ControlPoint->RightSideLayerFalloffFactor, t), 0.f, 1.f)
600 Объявляет — ULandscapeSplineSegment* NewSegment = NewObject<ULandscapeSplineSegment>(SplinesComponent, NAME_None, RF_Transactional);
601 Вызывает SplinesComponent->Segments.Add(NewSegment)
603 Записывает в NewSegment->Connections[0].ControlPoint значение NewControlPoint
604 Записывает в NewSegment->Connections[0].TangentLen значение static_cast<float>(Tangent.Size() * (1 - t))
605 Вызывает NewSegment->Connections[0].ControlPoint->ConnectedSegments.Add(FLandscapeSplineConnection(NewSegment, 0))
606 Записывает в NewSegment->Connections[1].ControlPoint значение Segment->Connections[1].ControlPoint
607 Записывает в NewSegment->Connections[1].TangentLen значение Segment->Connections[1].TangentLen * (1 - t)
608 Вызывает NewSegment->Connections[1].ControlPoint->ConnectedSegments.Add(FLandscapeSplineConnection(NewSegment, 1))
609 Записывает в NewSegment->LayerName значение Segment->LayerName
610 Записывает в NewSegment->SplineMeshes значение Segment->SplineMeshes
611 Записывает в NewSegment->LDMaxDrawDistance значение Segment->LDMaxDrawDistance
612 Записывает в NewSegment->bRaiseTerrain значение Segment->bRaiseTerrain
613 Записывает в NewSegment->bLowerTerrain значение Segment->bLowerTerrain
614 Записывает в NewSegment->BodyInstance значение Segment->BodyInstance
615 Записывает в NewSegment->bCastShadow значение Segment->bCastShadow
616 Записывает в NewSegment->TranslucencySortPriority значение Segment->TranslucencySortPriority
617 Записывает в NewSegment->RuntimeVirtualTextures значение Segment->RuntimeVirtualTextures
618 Записывает в NewSegment->VirtualTextureLodBias значение Segment->VirtualTextureLodBias
619 Записывает в NewSegment->VirtualTextureCullMips значение Segment->VirtualTextureCullMips
620 Записывает в NewSegment->VirtualTextureRenderPassType значение Segment->VirtualTextureRenderPassType
621 Записывает в NewSegment->bRenderCustomDepth значение Segment->bRenderCustomDepth
622 Записывает в NewSegment->CustomDepthStencilWriteMask значение Segment->CustomDepthStencilWriteMask
623 Записывает в NewSegment->CustomDepthStencilValue значение Segment->CustomDepthStencilValue
625 Обновляет Segment->Connections[0].TangentLen операцией *= с t
626 Вызывает Segment->Connections[1].ControlPoint->ConnectedSegments.Remove(FLandscapeSplineConnection(Segment, 1))
627 Записывает в Segment->Connections[1].ControlPoint значение NewControlPoint
628 Записывает в Segment->Connections[1].TangentLen значение static_cast<float>(-Tangent.Size() * t)
629 Вызывает Segment->Connections[1].ControlPoint->ConnectedSegments.Add(FLandscapeSplineConnection(Segment, 1))
631 Вызывает Segment->UpdateSplinePoints()
632 Вызывает NewSegment->UpdateSplinePoints()
634 Вызывает SplineSelection->ClearSelection()
636 Вызывает SplinesComponent->MarkRenderStateDirty()
637 Вызывает SplinesComponent->CheckSplinesValid()
```

<a id="sym-1049691"></a>

## FLandscapeToolSplines::UpdateSplitSegment

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 640 · function

```
bool FLandscapeToolSplines::UpdateSplitSegment(ULandscapeSplineControlPoint * ControlPoint,const FVector & LocalLocation)
```

AST · строки 640–711

```
642 Вызывает check(ControlPoint->ConnectedSegments.Num() == 2)
643 Объявляет — ULandscapeSplineSegment* Segment0 = ControlPoint->ConnectedSegments[0].Segment;
644 Объявляет — ULandscapeSplineSegment* Segment1 = ControlPoint->ConnectedSegments[1].Segment;
645 Объявляет — ULandscapeSplineSegment *Segment, *NewSegment;
646 Если (ControlPoint->ConnectedSegments[0].End == 0)
648   Записывает в Segment значение ControlPoint->ConnectedSegments[1].Segment
649   Записывает в NewSegment значение ControlPoint->ConnectedSegments[0].Segment
651 Иначе
653   Записывает в Segment значение ControlPoint->ConnectedSegments[0].Segment
654   Записывает в NewSegment значение ControlPoint->ConnectedSegments[1].Segment
657 Объявляет — float t, t0, t1, tseg;
658 Объявляет — FVector Location0, Location1;
659 Объявляет — FVector Tangent0, Tangent1;
660 Вызывает Segment->FindNearest(LocalLocation, t0, Location0, Tangent0)
661 Вызывает NewSegment->FindNearest(LocalLocation, t1, Location1, Tangent1)
663 Объявляет — ULandscapeSplineSegment* UseSegment;
664 Если (FVector::Distance(LocalLocation, Location0) < FVector::Distance(LocalLocation, Location1))
666   Записывает в t значение DuplicateCacheSplitSegmentParam * t0
667   Записывает в tseg значение t0
668   Записывает в UseSegment значение Segment
670 Иначе
672   Записывает в t значение DuplicateCacheSplitSegmentParam + (1 - DuplicateCacheSplitSegmentParam) * t1
673   Записывает в tseg значение t1
674   Записывает в UseSegment значение NewSegment
676 Записывает в DuplicateCacheSplitSegmentParam значение t
678 Записывает в ControlPoint->Location значение LocalLocation
682 Записывает в ControlPoint->Width значение FMath::Lerp(UseSegment->Connections[0].ControlPoint->Width, UseSegment->Connections[1].ControlPoint->Width, tseg)
683 Записывает в ControlPoint->LayerWidthRatio значение FMath::Lerp(UseSegment->Connections[0].ControlPoint->LayerWidthRatio, UseSegment->Connections[1].ControlPoint->LayerWidthRatio, tseg)
684 Записывает в ControlPoint->SideFalloff значение FMath::Lerp(UseSegment->Connections[0].ControlPoint->SideFalloff, UseSegment->Connections[1].ControlPoint->SideFalloff, tseg)
685 Записывает в ControlPoint->LeftSideFalloffFactor значение FMath::Clamp(FMath::Lerp(UseSegment->Connections[0].ControlPoint->LeftSideFalloffFactor, UseSegment->Connections[1].ControlPoint->LeftSideFalloffFactor, tseg), 0.f, 1.f)
686 Записывает в ControlPoint->RightSideFalloffFactor значение FMath::Clamp(FMath::Lerp(UseSegment->Connections[0].ControlPoint->RightSideFalloffFactor, UseSegment->Connections[1].ControlPoint->RightSideFalloffFactor, tseg), 0.f, 1.f)
687 Записывает в ControlPoint->LeftSideLayerFalloffFactor значение FMath::Clamp(FMath::Lerp(UseSegment->Connections[0].ControlPoint->LeftSideLayerFalloffFactor, UseSegment->Connections[1].ControlPoint->LeftSideLayerFalloffFactor, tseg), 0.f, 1.f)
688 Записывает в ControlPoint->RightSideLayerFalloffFactor значение FMath::Clamp(FMath::Lerp(UseSegment->Connections[0].ControlPoint->RightSideLayerFalloffFactor, UseSegment->Connections[1].ControlPoint->RightSideLayerFalloffFactor, tseg), 0.f, 1.f)
689 Записывает в ControlPoint->EndFalloff значение FMath::Lerp(UseSegment->Connections[0].ControlPoint->EndFalloff, UseSegment->Connections[1].ControlPoint->EndFalloff, tseg)
691 Записывает в Segment->Connections[0].TangentLen значение DuplicateCacheSplitSegmentTangentLenStart * t
692 Записывает в Segment->Connections[1].TangentLen значение -DuplicateCacheSplitSegmentTangentLen * t
694 Записывает в NewSegment->Connections[0].TangentLen значение DuplicateCacheSplitSegmentTangentLen * (1 - t)
695 Записывает в NewSegment->Connections[1].TangentLen значение DuplicateCacheSplitSegmentTangentLenEnd * (1 - t)
697 Если (bAutoChangeConnectionsOnMove)
699   Вызывает ControlPoint->AutoSetConnections(true)
702 Вызывает ControlPoint->UpdateSplinePoints()
703 Вызывает Segment->UpdateSplinePoints()
704 Вызывает NewSegment->UpdateSplinePoints()
706 Объявляет — ULandscapeSplinesComponent* SplinesComponent = ControlPoint->GetOuterULandscapeSplinesComponent();
707 Вызывает SplinesComponent->MarkRenderStateDirty()
708 Вызывает SplinesComponent->CheckSplinesValid()
710 Возвращает true
```

<a id="sym-1049692"></a>

## FLandscapeToolSplines::FlipSegment

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 713 · function

```
void FLandscapeToolSplines::FlipSegment(ULandscapeSplineSegment * Segment)
```

AST · строки 713–728

```
715 Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_FlipSegment", "Flip Landscape Spline Segment"));
717 Объявляет — ULandscapeSplinesComponent* SplinesComponent = Segment->GetOuterULandscapeSplinesComponent();
718 Вызывает SplinesComponent->Modify()
719 Вызывает Segment->Modify()
721 Вызывает Segment->Connections[0].ControlPoint->Modify()
722 Вызывает Segment->Connections[1].ControlPoint->Modify()
723 Записывает в Segment->Connections[0].ControlPoint->ConnectedSegments.FindByKey(FLandscapeSplineConnection(Segment, 0))->End значение 1
724 Записывает в Segment->Connections[1].ControlPoint->ConnectedSegments.FindByKey(FLandscapeSplineConnection(Segment, 1))->End значение 0
725 Вызывает Swap(Segment->Connections[0], Segment->Connections[1])
727 Вызывает Segment->UpdateSplinePoints()
```

<a id="sym-1049693"></a>

## FLandscapeToolSplines::SnapControlPointToGround

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 730 · function

```
void FLandscapeToolSplines::SnapControlPointToGround(ULandscapeSplineControlPoint * ControlPoint)
```

AST · строки 730–752

```
732 Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_SnapToGround", "Snap Landscape Spline to Ground"));
734 Объявляет — ULandscapeSplinesComponent* SplinesComponent = ControlPoint->GetOuterULandscapeSplinesComponent();
735 Вызывает SplinesComponent->Modify()
736 Вызывает ControlPoint->Modify()
738 Объявляет — const FTransform LocalToWorld = SplinesComponent->GetComponentToWorld();
739 Объявляет — const FVector Start = LocalToWorld.TransformPosition(ControlPoint->Location);
740 Объявляет — const FVector End = Start + FVector(0, 0, -HALF_WORLD_MAX);
742 Объявляет — static FName TraceTag = FName(TEXT("SnapLandscapeSplineControlPointToGround"));
743 Объявляет — FHitResult Hit;
744 Объявляет — UWorld* World = SplinesComponent->GetWorld();
745 Вызывает check(World)
746 Если (World->LineTraceSingleByObjectType(Hit, Start, End, FCollisionObjectQueryParams(ECC_WorldStatic), FCollisionQueryParams(NAME_None, FCollisionQueryParams::GetUnknownStatId(),true)))
748   Записывает в ControlPoint->Location значение LocalToWorld.InverseTransformPosition(Hit.Location)
749   Вызывает ControlPoint->UpdateSplinePoints()
750   Вызывает SplinesComponent->MarkRenderStateDirty()
```

<a id="sym-1049694"></a>

## FLandscapeToolSplines::UpdateSplineMeshLevels

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 754 · function

```
void FLandscapeToolSplines::UpdateSplineMeshLevels()
```

AST · строки 754–770

```
756 Перебор — for (ULandscapeSplineControlPoint* ControlPoint : SplineSelection->GetSelectedSplineControlPoints())
758   Объявляет — const bool bUpdateCollision = true;
759   Объявляет — const bool bUpdateSegments = false;
760   Объявляет — const bool bUpdateMeshLevel = true;
761   Вызывает ControlPoint->UpdateSplinePoints(bUpdateCollision, bUpdateSegments, bUpdateMeshLevel)
764 Перебор — for (ULandscapeSplineSegment* Segment : SplineSelection->GetSelectedSplineSegments())
766   Объявляет — const bool bUpdateCollision = true;
767   Объявляет — const bool bUpdateMeshLevel = true;
768   Вызывает Segment->UpdateSplinePoints(bUpdateCollision, bUpdateMeshLevel)
```

<a id="sym-1049695"></a>

## FLandscapeToolSplines::CanMoveSelectedToLevel

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 772 · function

```
bool FLandscapeToolSplines::CanMoveSelectedToLevel() const
```

AST · строки 772–786

```
775 Перебор — for (ULandscapeSplineControlPoint* ControlPoint : SplineSelection->GetSelectedSplineControlPoints())
777   Объявляет — ULandscapeSplinesComponent* LandscapeSplinesComp = ControlPoint->GetOuterULandscapeSplinesComponent();
778   Объявляет — ALandscapeProxy* FromProxy = LandscapeSplinesComp ? Cast<ALandscapeProxy>(LandscapeSplinesComp->GetOuter()) : nullptr;
779   Если (!FromProxy)
781     Возвращает false
785 Возвращает true
```

<a id="sym-1049696"></a>

## FLandscapeToolSplines::MoveSelectedToLevel

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 788 · function

```
void FLandscapeToolSplines::MoveSelectedToLevel()
```

AST · строки 788–830

```
790 Объявляет — TSet<ALandscapeProxy*> FromProxies;
791 Объявляет — ALandscapeProxy* ToLandscape = nullptr;
793 Перебор — for (ULandscapeSplineControlPoint* ControlPoint : SplineSelection->GetSelectedSplineControlPoints())
795   Объявляет — ULandscapeSplinesComponent* LandscapeSplinesComp = ControlPoint->GetOuterULandscapeSplinesComponent();
796   Объявляет — ALandscapeProxy* FromProxy = LandscapeSplinesComp ? Cast<ALandscapeProxy>(LandscapeSplinesComp->GetOuter()) : nullptr;
797   Если (FromProxy)
799     Объявляет — ULandscapeInfo* ProxyLandscapeInfo = FromProxy->GetLandscapeInfo();
800     Вызывает check(ProxyLandscapeInfo)
801     Если (!ToLandscape)
803       Записывает в ToLandscape значение ProxyLandscapeInfo->GetCurrentLevelLandscapeProxy(true)
804       Если (!ToLandscape)
807         Завершает вызов без значения
811     Вызывает ProxyLandscapeInfo->MoveSplineToLevel(ControlPoint, ToLandscape->GetLevel())
815 Объявляет — ULandscapeSplinesComponent* SplineComponent = ToLandscape ? ToLandscape->GetSplinesComponent() : nullptr;
816 Если (SplineComponent)
818   Если (!SplineComponent->IsRegistered())
820     Вызывает SplineComponent->RegisterComponent()
822   Иначе
824     Вызывает SplineComponent->MarkRenderStateDirty()
826   Вызывает SplineComponent->CheckSplinesValid()
829 Вызывает GUnrealEd->RedrawLevelEditingViewports()
```

<a id="sym-1049697"></a>

## FLandscapeToolSplines::ShowSplineProperties

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 832 · function

```
void FLandscapeToolSplines::ShowSplineProperties()
```

AST · строки 832–848

```
834 Объявляет — TArray<UObject*> Objects;
835 Вызывает Objects.Reset(SplineSelection->GetSelectedSplineControlPoints().Num() + SplineSelection->GetSelectedSplineSegments().Num())
836 Вызывает Algo::Copy(SplineSelection->GetSelectedSplineControlPoints(), Objects)
837 Вызывает Algo::Copy(SplineSelection->GetSelectedSplineSegments(), Objects)
839 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
840 Если (!PropertyModule.HasUnlockedDetailViews())
842   Вызывает PropertyModule.CreateFloatingDetailsView(Objects, true)
844 Иначе
846   Вызывает PropertyModule.UpdatePropertyViews(Objects)
```

<a id="sym-1049698"></a>

## FLandscapeToolSplines::BeginTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 850 · function

```
bool FLandscapeToolSplines::BeginTool(FEditorViewportClient * ViewportClient,const FLandscapeToolTarget & InTarget,const FVector & InHitLocation)
```

AST · строки 850–935

```
852 Объявляет — HHitProxy* HitProxy = ViewportClient->Viewport->GetHitProxy(ViewportClient->Viewport->GetMouseX(), ViewportClient->Viewport->GetMouseY());
853 Если (HitProxy && ViewportClient->IsCtrlPressed())
855   Записывает в LandscapeInfo значение InTarget.LandscapeInfo.Get()
856   Объявляет — ILandscapeSplineInterface* SplineOwner = nullptr;
859   Объявляет — const TArray<ULandscapeSplineControlPoint*> SelectedSplineControlPoints = SplineSelection->GetSelectedSplineControlPoints();
861   Если (SelectedSplineControlPoints.Num() > 0)
863     Объявляет — ULandscapeSplineControlPoint* FirstPoint = *SelectedSplineControlPoints.CreateConstIterator();
864     Объявляет — ULandscapeSplinesComponent* SelectedSplinesComponent = FirstPoint->GetOuterULandscapeSplinesComponent();
866     Если (SelectedSplinesComponent)
868       Записывает в SplineOwner значение SelectedSplinesComponent->GetSplineOwner()
872   Объявляет — const bool bIsGridBased = EdMode->IsGridBased();
875   Если (!SplineOwner)
877     Если (HitProxy->IsA(HActor::StaticGetType()))
879       Объявляет — HActor* ActorProxy = (HActor*)HitProxy;
881       Если (bIsGridBased)
883         Записывает в SplineOwner значение Cast<ALandscapeSplineActor>(ActorProxy->Actor)
885       Иначе
887         Записывает в SplineOwner значение Cast<ALandscapeProxy>(ActorProxy->Actor)
893   Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_AddControlPoint", "Add Landscape Spline Control Point"));
894   Если (!SplineOwner)
896     Если (bIsGridBased)
899       Объявляет — FVector WorldHitLocation = LandscapeInfo->LandscapeActor.Get()->LandscapeActorToWorld().TransformPosition(InHitLocation);
900       Записывает в SplineOwner значение LandscapeInfo->CreateSplineActor(WorldHitLocation)
902     Иначе
905       Записывает в SplineOwner значение LandscapeInfo->GetCurrentLevelLandscapeProxy(true)
910   Если (!SplineOwner || !SplineOwner->IsSplineOwnerValid())
912     Возвращает false
915   Объявляет — ULandscapeSplinesComponent* SplinesComponent = SplineOwner->GetSplinesComponent();
916   Если (!SplinesComponent)
918     Вызывает SplineOwner->CreateSplineComponent()
919     Записывает в SplinesComponent значение SplineOwner->GetSplinesComponent()
920     Вызывает check(SplinesComponent)
924   Объявляет — const FTransform LandscapeToSpline = SplineOwner->LandscapeActorToWorld().GetRelativeTransform(SplinesComponent->GetComponentTransform());
927   Вызывает AddControlPoint(SplinesComponent, LandscapeToSpline.TransformPosition(InHitLocation))
929   Вызывает GUnrealEd->RedrawLevelEditingViewports()
931   Возвращает true
934 Возвращает false
```

<a id="sym-1049699"></a>

## FLandscapeToolSplines::EndTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 937 · function

```
void FLandscapeToolSplines::EndTool(FEditorViewportClient * ViewportClient)
```

Выполняет присваивание LandscapeInfo из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 937–940

```
939 Записывает в LandscapeInfo значение nullptr
```

<a id="sym-1049700"></a>

## FLandscapeToolSplines::MouseMove

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 942 · function

```
bool FLandscapeToolSplines::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

AST · строки 942–955

```
944 Объявляет — FVector HitLocation;
945 Если (EdMode->LandscapeMouseTrace(ViewportClient, x, y, HitLocation))
954 Возвращает true
```

<a id="sym-1049701"></a>

## FLandscapeToolSplines::ApplyTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 957 · function

```
void FLandscapeToolSplines::ApplyTool(FEditorViewportClient * ViewportClient)
```

AST · строки 957–959

```
958 Пустое тело функции.
```

<a id="sym-1049702"></a>

## FLandscapeToolSplines::SetTargetLandscapeBasedOnSelection

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 962 · function

```
void FLandscapeToolSplines::SetTargetLandscapeBasedOnSelection(T * Selection)
```

AST · строки 962–973

```
964 Вызывает check(Selection)
965 Если (ALandscapeProxy* LandscapeProxy = Selection->template GetTypedOuter<ALandscapeProxy>())
967   Объявляет — ALandscape* NewLandscapeActor = LandscapeProxy->GetLandscapeActor();
968   Если (NewLandscapeActor && (NewLandscapeActor != EdMode->GetLandscape()))
970     Вызывает EdMode->SetTargetLandscape(LandscapeProxy->GetLandscapeInfo())
```

<a id="sym-1049703"></a>

## FLandscapeToolSplines::HandleClick

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 975 · function

```
bool FLandscapeToolSplines::HandleClick(HHitProxy * HitProxy,const FViewportClick & Click)
```

AST · строки 975–1070

```
977 Объявляет — ULandscapeSplineControlPoint* ClickedControlPoint = nullptr;
978 Объявляет — ULandscapeSplineSegment* ClickedSplineSegment = nullptr;
980 Объявляет — bool bIsValidSplineHitProxy = false;
982 Если (HitProxy)
984   Если (HitProxy->IsA(HLandscapeSplineProxy_ControlPoint::StaticGetType()))
986     Объявляет — HLandscapeSplineProxy_ControlPoint* SplineProxy = (HLandscapeSplineProxy_ControlPoint*)HitProxy;
987     Записывает в ClickedControlPoint значение SplineProxy->ControlPoint
989   Иначе
989     Если (HitProxy->IsA(HLandscapeSplineProxy_Segment::StaticGetType()))
991       Объявляет — HLandscapeSplineProxy_Segment* SplineProxy = (HLandscapeSplineProxy_Segment*)HitProxy;
992       Записывает в ClickedSplineSegment значение SplineProxy->SplineSegment
994     Иначе
994       Если (HitProxy->IsA(HWidgetAxis::StaticGetType()) || HitProxy->IsA(HLandscapeSplineProxy_Tangent::StaticGetType()))
996         Записывает в bIsValidSplineHitProxy значение true
998       Иначе
998         Если (HitProxy->IsA(HActor::StaticGetType()))
1000           Объявляет — HActor* ActorProxy = (HActor*)HitProxy;
1001           Объявляет — AActor* Actor = ActorProxy->Actor;
1002           Объявляет — const UMeshComponent* MeshComponent = Cast<UMeshComponent>(ActorProxy->PrimComponent);
1003           Если (MeshComponent)
1005             Объявляет — ULandscapeSplinesComponent* SplineComponent = Actor->FindComponentByClass<ULandscapeSplinesComponent>();
1006             Если (SplineComponent)
1008               Объявляет — UObject* ComponentOwner = SplineComponent->GetOwnerForMeshComponent(MeshComponent);
1009               Если (ComponentOwner)
1011                 Если (ULandscapeSplineControlPoint* ControlPoint = Cast<ULandscapeSplineControlPoint>(ComponentOwner))
1013                   Записывает в ClickedControlPoint значение ControlPoint
1015                 Иначе
1015                   Если (ULandscapeSplineSegment* SplineSegment = Cast<ULandscapeSplineSegment>(ComponentOwner))
1017                     Записывает в ClickedSplineSegment значение SplineSegment
1025 Записывает в bIsValidSplineHitProxy значение bIsValidSplineHitProxy || ClickedSplineSegment || ClickedControlPoint
1027 Если (!HitProxy || !bIsValidSplineHitProxy)
1029   Вызывает SplineSelection->ClearSelection()
1030   Возвращает false
1033 Если (ClickedControlPoint != nullptr)
1035   Если (Click.IsShiftDown() && ClickedControlPoint->IsSplineSelected())
1037     Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_DeselectPoint", "Deselect Landscape Spline Point"));
1038     Вызывает SplineSelection->DeselectControlPoint(ClickedControlPoint, ESplineNavigationFlags::UpdatePropertiesWindows)
1039     Вызывает GEditor->SelectNone(true, true)
1041   Иначе
1043     Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_SelectPoint", "Select Landscape Spline Point"));
1044     Вызывает SetTargetLandscapeBasedOnSelection(ClickedControlPoint)
1045     Вызывает SplineSelection->SelectControlPoint(ClickedControlPoint, ESplineNavigationFlags::UpdatePropertiesWindows | (Click.IsShiftDown() ? ESplineNavigationFlags::AddToSelection : ESplineNavigationFlags::None))
1046     Вызывает GEditor->SelectNone(true, true)
1048   Возвращает true
1050 Иначе
1050   Если (ClickedSplineSegment != nullptr)
1053     Если (Click.IsShiftDown() && ClickedSplineSegment->IsSplineSelected())
1055       Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_DeselectSegment", "Deselect Landscape Spline Segment"));
1056       Вызывает SplineSelection->DeSelectSegment(ClickedSplineSegment, ESplineNavigationFlags::UpdatePropertiesWindows)
1057       Вызывает GEditor->SelectNone(true, true)
1059     Иначе
1061       Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_SelectSegment", "Select Landscape Spline Segment"));
1062       Вызывает SetTargetLandscapeBasedOnSelection(ClickedSplineSegment)
1063       Вызывает SplineSelection->SelectSegment(ClickedSplineSegment, ESplineNavigationFlags::UpdatePropertiesWindows | (Click.IsShiftDown() ? ESplineNavigationFlags::AddToSelection : ESplineNavigationFlags::None))
1064       Вызывает GEditor->SelectNone(true, true)
1066     Возвращает true
1069 Возвращает false
```

<a id="sym-1049704"></a>

## FLandscapeToolSplines::InputKey

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1072 · function

```
bool FLandscapeToolSplines::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

AST · строки 1072–1417

```
1074 Объявляет — TArray<ULandscapeSplineControlPoint*> SelectedSplineControlPoints = SplineSelection->GetSelectedSplineControlPoints();
1075 Объявляет — TArray<ULandscapeSplineSegment*> SelectedSplineSegments = SplineSelection->GetSelectedSplineSegments();
1077 Если (InKey == EKeys::F4 && InEvent == IE_Pressed)
1079   Если (SelectedSplineControlPoints.Num() > 0 || SelectedSplineSegments.Num() > 0)
1081     Вызывает ShowSplineProperties()
1082     Возвращает true
1086 Если (InKey == EKeys::R && InEvent == IE_Pressed)
1088   Если (SelectedSplineControlPoints.Num() > 0 || SelectedSplineSegments.Num() > 0)
1090     Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_AutoRotate", "Auto-rotate Landscape Spline Control Points"));
1092     Перебор — for (ULandscapeSplineControlPoint* ControlPoint : SelectedSplineControlPoints)
1094       Вызывает ControlPoint->AutoCalcRotation(bAlwaysRotateForward)
1095       Вызывает ControlPoint->UpdateSplinePoints()
1098     Перебор — for (ULandscapeSplineSegment* Segment : SelectedSplineSegments)
1100       Вызывает Segment->Connections[0].ControlPoint->AutoCalcRotation(bAlwaysRotateForward)
1101       Вызывает Segment->Connections[0].ControlPoint->UpdateSplinePoints()
1102       Вызывает Segment->Connections[1].ControlPoint->AutoCalcRotation(bAlwaysRotateForward)
1103       Вызывает Segment->Connections[1].ControlPoint->UpdateSplinePoints()
1106     Вызывает EdMode->AutoUpdateDirtyLandscapeSplines()
1107     Возвращает true
1111 Если (InKey == EKeys::F && InEvent == IE_Pressed)
1113   Если (SelectedSplineSegments.Num() > 0)
1115     Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_FlipSegments", "Flip Selected Landscape Spline Segments"));
1116     Вызывает FlipSelectedSplineSegments()
1117     Возвращает true
1121 Если (InKey == EKeys::T && InEvent == IE_Pressed)
1123   Если (SelectedSplineControlPoints.Num() > 0 || SelectedSplineSegments.Num() > 0)
1125     Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_AutoFlipTangents", "Auto-flip Landscape Spline Tangents"));
1127     Перебор — for (ULandscapeSplineControlPoint* ControlPoint : SelectedSplineControlPoints)
1129       Вызывает ControlPoint->AutoFlipTangents()
1130       Вызывает ControlPoint->UpdateSplinePoints()
1133     Перебор — for (ULandscapeSplineSegment* Segment : SelectedSplineSegments)
1135       Вызывает Segment->Connections[0].ControlPoint->AutoFlipTangents()
1136       Вызывает Segment->Connections[0].ControlPoint->UpdateSplinePoints()
1137       Вызывает Segment->Connections[1].ControlPoint->AutoFlipTangents()
1138       Вызывает Segment->Connections[1].ControlPoint->UpdateSplinePoints()
1141     Вызывает EdMode->AutoUpdateDirtyLandscapeSplines()
1142     Возвращает true
1146 Если (InKey == EKeys::End && InEvent == IE_Pressed)
1148   Если (SelectedSplineControlPoints.Num() > 0 || SelectedSplineSegments.Num() > 0)
1150     Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_SnapToGround", "Snap Landscape Spline to Ground"));
1152     Перебор — for (ULandscapeSplineControlPoint* ControlPoint : SelectedSplineControlPoints)
1154       Вызывает SnapControlPointToGround(ControlPoint)
1156     Перебор — for (ULandscapeSplineSegment* Segment : SelectedSplineSegments)
1158       Вызывает SnapControlPointToGround(Segment->Connections[0].ControlPoint)
1159       Вызывает SnapControlPointToGround(Segment->Connections[1].ControlPoint)
1161     Вызывает SplineSelection->UpdatePropertiesWindows()
1162     Вызывает EdMode->AutoUpdateDirtyLandscapeSplines()
1163     Возвращает true
1167 Если (InKey == EKeys::A && InEvent == IE_Pressed && IsCtrlDown(InViewport))
1170   Если (SelectedSplineControlPoints.Num() > 0 || SelectedSplineSegments.Num() > 0)
1172     Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_SelectConnectedSegments", "Select Landscape Spline Connected Segments"));
1173     Вызывает SplineSelection->SelectConnected()
1174     Вызывает SplineSelection->UpdatePropertiesWindows()
1175     Возвращает true
1179 Если (SelectedSplineControlPoints.Num() > 0)
1181   Если (InKey == EKeys::LeftMouseButton && InEvent == IE_Pressed && IsCtrlDown(InViewport))
1184     Объявляет — int32 HitX = InViewport->GetMouseX();
1185     Объявляет — int32 HitY = InViewport->GetMouseY();
1186     Объявляет — HHitProxy* HitProxy = InViewport->GetHitProxy(HitX, HitY);
1187     Если (HitProxy != nullptr)
1189       Объявляет — ULandscapeSplineControlPoint* ClickedControlPoint = nullptr;
1191       Если (HitProxy->IsA(HLandscapeSplineProxy_ControlPoint::StaticGetType()))
1193         Объявляет — HLandscapeSplineProxy_ControlPoint* SplineProxy = (HLandscapeSplineProxy_ControlPoint*)HitProxy;
1194         Записывает в ClickedControlPoint значение SplineProxy->ControlPoint
1196       Иначе
1196         Если (HitProxy->IsA(HActor::StaticGetType()))
1198           Объявляет — HActor* ActorProxy = (HActor*)HitProxy;
1199           Объявляет — AActor* Actor = ActorProxy->Actor;
1200           Объявляет — const UMeshComponent* MeshComponent = Cast<UMeshComponent>(ActorProxy->PrimComponent);
1201           Если (MeshComponent)
1203             Объявляет — ULandscapeSplinesComponent* SplineComponent = Actor->FindComponentByClass<ULandscapeSplinesComponent>();
1204             Если (SplineComponent)
1206               Объявляет — UObject* ComponentOwner = SplineComponent->GetOwnerForMeshComponent(MeshComponent);
1207               Если (ComponentOwner)
1209                 Если (ULandscapeSplineControlPoint* ControlPoint = Cast<ULandscapeSplineControlPoint>(ComponentOwner))
1211                   Записывает в ClickedControlPoint значение ControlPoint
1218       Если (ClickedControlPoint != nullptr)
1221         Если (SelectedSplineControlPoints.Num() == 1)
1223           Объявляет — ULandscapeSplineControlPoint* SourceControlPoint = *SelectedSplineControlPoints.CreateIterator();
1225           Объявляет — ULandscapeSplinesComponent* SourceComponent = SourceControlPoint->GetOuterULandscapeSplinesComponent();
1226           Объявляет — ALandscapeSplineActor* SourceSplineActor = SourceComponent ? Cast<ALandscapeSplineActor>(SourceComponent->GetOuter()) : nullptr;
1228           Объявляет — ULandscapeSplinesComponent* ClickedComponent = ClickedControlPoint->GetOuterULandscapeSplinesComponent();
1229           Объявляет — ALandscapeSplineActor* ClickedSplineActor = ClickedComponent ? Cast<ALandscapeSplineActor>(ClickedComponent->GetOuter()) : nullptr;
1231           Если (SourceSplineActor && ClickedSplineActor && SourceSplineActor != ClickedSplineActor)
1233             Если (SourceSplineActor->GetLandscapeGuid() != ClickedSplineActor->GetLandscapeGuid())
1235               Вызывает UE_LOGF(LogLandscapeEdMode, Warning, "Can't merge LandscapeSplineActors belonging to different Landscapes")
1236               Возвращает true
1240             Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_MergeSpline", "Merge Spline"));
1242             Объявляет — ULandscapeInfo* SourceLandscapeInfo = SourceSplineActor->GetLandscapeInfo();
1243             Вызывает check(SourceLandscapeInfo)
1245             Вызывает SourceLandscapeInfo->MoveSpline(ClickedControlPoint, SourceSplineActor)
1246             Вызывает AddSegment(SourceControlPoint, ClickedControlPoint, true, true)
1249             Если (ClickedComponent->GetControlPoints().Num() == 0)
1251               Вызывает ClickedSplineActor->GetWorld()->EditorDestroyActor(ClickedSplineActor, true)
1254             Вызывает SourceComponent->CheckSplinesValid()
1256             Возвращает true
1260         Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_AddSegment", "Add Landscape Spline Segment"));
1261         Перебор — for (ULandscapeSplineControlPoint* ControlPoint : SelectedSplineControlPoints)
1263           Вызывает AddSegment(ControlPoint, ClickedControlPoint, bAutoRotateOnJoin, bAutoRotateOnJoin)
1266         Вызывает EdMode->AutoUpdateDirtyLandscapeSplines()
1267         Вызывает GUnrealEd->RedrawLevelEditingViewports()
1269         Возвращает true
1275 Если (SelectedSplineControlPoints.Num() == 0)
1277   Если (InKey == EKeys::LeftMouseButton && InEvent == IE_Pressed && IsCtrlDown(InViewport))
1280     Объявляет — int32 HitX = InViewport->GetMouseX();
1281     Объявляет — int32 HitY = InViewport->GetMouseY();
1282     Объявляет — HHitProxy* HitProxy = InViewport->GetHitProxy(HitX, HitY);
1283     Если (HitProxy)
1285       Объявляет — ULandscapeSplineSegment* ClickedSplineSegment = nullptr;
1286       Объявляет — FTransform LandscapeToSpline;
1288       Если (HitProxy->IsA(HLandscapeSplineProxy_Segment::StaticGetType()))
1290         Объявляет — HLandscapeSplineProxy_Segment* SplineProxy = (HLandscapeSplineProxy_Segment*)HitProxy;
1291         Объявляет — ULandscapeSplinesComponent* SplineComponent = SplineProxy->SplineSegment->GetOuterULandscapeSplinesComponent();
1292         Объявляет — ILandscapeSplineInterface* SplineOwner = SplineComponent->GetSplineOwner();
1293         Вызывает check(SplineOwner)
1294         Если (SplineOwner->IsSplineOwnerValid())
1296           Записывает в ClickedSplineSegment значение SplineProxy->SplineSegment
1297           Записывает в LandscapeToSpline значение SplineOwner->LandscapeActorToWorld().GetRelativeTransform(SplineComponent->GetComponentTransform())
1300       Иначе
1300         Если (HitProxy->IsA(HActor::StaticGetType()))
1302           Объявляет — HActor* ActorProxy = (HActor*)HitProxy;
1303           Объявляет — AActor* Actor = ActorProxy->Actor;
1304           Объявляет — const UMeshComponent* MeshComponent = Cast<UMeshComponent>(ActorProxy->PrimComponent);
1305           Если (MeshComponent)
1307             Объявляет — ULandscapeSplinesComponent* SplineComponent = Actor->FindComponentByClass<ULandscapeSplinesComponent>();
1308             Если (SplineComponent)
1310               Объявляет — UObject* ComponentOwner = SplineComponent->GetOwnerForMeshComponent(MeshComponent);
1311               Если (ComponentOwner)
1313                 Если (ULandscapeSplineSegment* SplineSegment = Cast<ULandscapeSplineSegment>(ComponentOwner))
1316                   Записывает в SplineComponent значение SplineSegment->GetTypedOuter<ULandscapeSplinesComponent>()
1317                   Объявляет — ILandscapeSplineInterface* SplineOwner = SplineComponent->GetSplineOwner();
1318                   Если (SplineOwner->IsSplineOwnerValid())
1320                     Записывает в ClickedSplineSegment значение SplineSegment
1321                     Записывает в LandscapeToSpline значение SplineOwner->LandscapeActorToWorld().GetRelativeTransform(SplineComponent->GetComponentTransform())
1329       Если (ClickedSplineSegment != nullptr)
1331         Объявляет — FVector HitLocation;
1332         Если (EdMode->LandscapeMouseTrace(InViewportClient, HitLocation))
1334           Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_SplitSegment", "Split Landscape Spline Segment"));
1336           Вызывает SplitSegment(ClickedSplineSegment, LandscapeToSpline.TransformPosition(HitLocation))
1338           Вызывает GUnrealEd->RedrawLevelEditingViewports()
1341         Возвращает true
1347 Если (InKey == EKeys::LeftMouseButton)
1350   Если (InEvent == IE_Pressed)
1353     Объявляет — int32 HitX = InViewport->GetMouseX();
1354     Объявляет — int32 HitY = InViewport->GetMouseY();
1355     Объявляет — HHitProxy* HitProxy = InViewport->GetHitProxy(HitX, HitY);
1356     Если (HitProxy)
1358       Если (HitProxy->IsA(HWidgetAxis::StaticGetType()))
1361         Объявляет — const bool bIsDuplicatingControlPoints = InViewportClient->IsAltPressed();
1362         Вызывает BeginTransformInternal(FGizmoState(), bIsDuplicatingControlPoints)
1364         Возвращает false
1366       Иначе
1366         Если (HitProxy->IsA(HLandscapeSplineProxy_Tangent::StaticGetType()))
1368           Объявляет — HLandscapeSplineProxy_Tangent* SplineProxy = (HLandscapeSplineProxy_Tangent*)HitProxy;
1369           Записывает в DraggingTangent_Segment значение SplineProxy->SplineSegment
1370           Записывает в DraggingTangent_End значение SplineProxy->End
1371           Записывает в DraggingTangent_Length значение DraggingTangent_Segment->Connections[DraggingTangent_End].TangentLen
1374           Записывает в DraggingTangent_CacheCoordSpace значение InViewportClient->GetWidgetCoordSystemSpace()
1375           Вызывает InViewportClient->SetWidgetCoordSystemSpace(ECoordSystem::COORD_Local)
1376           Вызывает InViewportClient->SetRequiredCursorOverride(true, EMouseCursor::GrabHandClosed)
1378           Вызывает GEditor->BeginTransaction(LOCTEXT("LandscapeSpline_ModifyTangent", "Modify Landscape Spline Tangent"))
1379           Объявляет — ULandscapeSplinesComponent* SplinesComponent = DraggingTangent_Segment->GetOuterULandscapeSplinesComponent();
1380           Вызывает SplinesComponent->Modify()
1381           Вызывает DraggingTangent_Segment->Modify()
1383           Возвращает false
1387   Иначе
1387     Если (InEvent == IE_Released)
1389       Если (bMovingControlPoint)
1391         Вызывает EndTransform(FGizmoState())
1393       Иначе
1393         Если (DraggingTangent_Segment)
1395           Вызывает DraggingTangent_Segment->UpdateSplinePoints(true)
1397           Записывает в DraggingTangent_Segment значение nullptr
1399           Вызывает InViewportClient->SetWidgetCoordSystemSpace(DraggingTangent_CacheCoordSpace)
1400           Вызывает InViewportClient->SetRequiredCursorOverride(false)
1402           Вызывает EdMode->AutoUpdateDirtyLandscapeSplines()
1403           Вызывает GEditor->EndTransaction()
1405           Возвращает false
1411 Если (InKey == EKeys::RightMouseButton && IsCtrlDown(InViewport) && InEvent == IE_Released && SelectedSplineControlPoints.Num() > 0)
1413   Вызывает EdMode->AutoUpdateDirtyLandscapeSplines()
1416 Возвращает false
```

<a id="sym-1049705"></a>

## FLandscapeToolSplines::ResetAllowDuplication

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1419 · function

```
void FLandscapeToolSplines::ResetAllowDuplication()
```

AST · строки 1419–1431

```
1421 Записывает в bAllowDuplication значение true
1422 Записывает в bDuplicatingControlPoint значение false
1423 Записывает в bUpdatingAddSegment значение false
1424 Записывает в DuplicateDelay значение 0
1425 Записывает в DuplicateDelayAccumulatedDrag значение FVector::ZeroVector
1426 Записывает в DuplicateCachedRotation значение FRotator::ZeroRotator
1427 Записывает в DuplicateCacheSplitSegmentParam значение 0.0f
1428 Записывает в DuplicateCacheSplitSegmentTangentLenStart значение 0.0f
1429 Записывает в DuplicateCacheSplitSegmentTangentLenEnd значение 0.0f
1430 Записывает в DuplicateCacheSplitSegmentTangentLen значение 0.0f
```

<a id="sym-1049706"></a>

## FLandscapeToolSplines::DuplicateControlPoint

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1433 · function

```
bool FLandscapeToolSplines::DuplicateControlPoint(FVector & InDrag)
```

AST · строки 1433–1506

```
1435 Если (InDrag.IsZero())
1437   Возвращает false
1440 Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_DuplicatePoint", "Duplicate Landscape Spline Point"));
1442 Объявляет — ULandscapeSplineControlPoint* SelectedControlPoint = *SplineSelection->GetSelectedSplineControlPoints().CreateConstIterator();
1443 Объявляет — ULandscapeSplinesComponent* SplinesComponent = SelectedControlPoint->GetOuterULandscapeSplinesComponent();
1444 Объявляет — FVector LocalDrag = SplinesComponent->GetComponentTransform().InverseTransformVector(InDrag);
1446 Объявляет — ULandscapeSplineSegment* SegmentToSplit = nullptr;
1448 Если (SelectedControlPoint->ConnectedSegments.Num() > 0)
1450   Объявляет — bool bHasPrevAngle = false;
1451   Объявляет — float PrevAngle = 0.0f;
1453   Перебор — for (const FLandscapeSplineConnection& Connection : SelectedControlPoint->ConnectedSegments)
1455     Объявляет — ULandscapeSplineControlPoint* AdjacentControlPoint = Connection.Segment->Connections[Connection.End == 1 ? 0 : 1].ControlPoint;
1456     Объявляет — FVector SegmentDirection = AdjacentControlPoint->Location - SelectedControlPoint->Location;
1457     Если (SegmentDirection.IsZero())
1459       Переходит к следующей итерации — continue;
1462     Объявляет — float CurrentAngle = static_cast<float>(FMath::Acos(FVector::DotProduct(LocalDrag, SegmentDirection) / (LocalDrag.Size() * SegmentDirection.Size())));
1466     Если ((SelectedControlPoint->ConnectedSegments.Num() == 1 && CurrentAngle < HALF_PI) || (SelectedControlPoint->ConnectedSegments.Num() > 1 && (!bHasPrevAngle || CurrentAngle < PrevAngle)))
1469       Записывает в SegmentToSplit значение Connection.Segment
1472     Записывает в bHasPrevAngle значение true
1473     Записывает в PrevAngle значение CurrentAngle
1477 Объявляет — FVector Location = SelectedControlPoint->Location + LocalDrag;
1478 Записывает в DuplicateCachedRotation значение SelectedControlPoint->Rotation
1480 Если (SegmentToSplit)
1482   Вызывает SplitSegment(SegmentToSplit, Location)
1484   Объявляет — UE::Widget::EWidgetMode WidgetMode = EdMode->GetModeManager()->GetWidgetMode();
1485   Вызывает SplineSelection->SelectControlPoint(SplinesComponent->ControlPoints.Last())
1486   Вызывает EdMode->GetModeManager()->SetWidgetMode(WidgetMode)
1488 Иначе
1490   Вызывает AddControlPoint(SplinesComponent, Location)
1491   Записывает в bUpdatingAddSegment значение true
1492   Вызывает GUnrealEd->RedrawLevelEditingViewports()
1496 Записывает в SelectedControlPoint значение *SplineSelection->GetSelectedSplineControlPoints().CreateConstIterator()
1498 Если (bAutoChangeConnectionsOnMove)
1500   Вызывает SelectedControlPoint->AutoSetConnections(true)
1503 Вызывает SelectedControlPoint->UpdateSplinePoints(false)
1505 Возвращает true
```

<a id="sym-1049707"></a>

## FLandscapeToolSplines::UpdateDuplicateControlPoint

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1509 · function

```
bool FLandscapeToolSplines::UpdateDuplicateControlPoint(FVector & InDrag)
```

AST · строки 1509–1522

```
1511 Объявляет — ULandscapeSplineControlPoint* SelectedControlPoint = *SplineSelection->GetSelectedSplineControlPoints().CreateConstIterator();
1512 Объявляет — ULandscapeSplinesComponent* SplinesComponent = SelectedControlPoint->GetOuterULandscapeSplinesComponent();
1513 Объявляет — FVector LocalDrag = SplinesComponent->GetComponentTransform().InverseTransformVector(InDrag);
1514 Объявляет — FVector Location = SelectedControlPoint->Location + LocalDrag;
1516 Если (bUpdatingAddSegment)
1518   Возвращает UpdateAddSegment(SelectedControlPoint, Location)
1521 Возвращает UpdateSplitSegment(SelectedControlPoint, Location)
```

<a id="sym-1049708"></a>

## FLandscapeToolSplines::GetOverrideCursorVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1524 · function

```
bool FLandscapeToolSplines::GetOverrideCursorVisibility(bool & bWantsOverride,bool & bHardwareCursorVisible,bool bSoftwareCursorVisible) const
```

AST · строки 1524–1537

```
1526 Если (DraggingTangent_Segment)
1528   Записывает в bWantsOverride значение true
1529   Записывает в bHardwareCursorVisible значение true
1530   Записывает в bSoftwareCursorVisible значение false
1531   Возвращает true
1534 Записывает в bWantsOverride значение false
1536 Возвращает false
```

<a id="sym-1049709"></a>

## FLandscapeToolSplines::PreConvertMouseMovement

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1539 · function

```
bool FLandscapeToolSplines::PreConvertMouseMovement(FEditorViewportClient * InViewportClient)
```

AST · строки 1539–1549

```
1541 Если (DraggingTangent_Segment)
1543   Вызывает InViewportClient->SetWidgetModeOverride(UE::Widget::WM_Translate)
1544   Вызывает InViewportClient->SetCurrentWidgetAxis(EAxisList::X)
1545   Возвращает true
1548 Возвращает false
```

<a id="sym-1049710"></a>

## FLandscapeToolSplines::PostConvertMouseMovement

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1551 · function

```
bool FLandscapeToolSplines::PostConvertMouseMovement(FEditorViewportClient * InViewportClient)
```

AST · строки 1551–1561

```
1553 Если (DraggingTangent_Segment)
1555   Вызывает InViewportClient->SetWidgetModeOverride(UE::Widget::WM_Scale)
1556   Вызывает InViewportClient->SetCurrentWidgetAxis(EAxisList::None)
1557   Возвращает true
1560 Возвращает false
```

<a id="sym-1049711"></a>

## FLandscapeToolSplines::InputDelta

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1563 · function

```
bool FLandscapeToolSplines::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

AST · строки 1563–1672

```
1565 Объявляет — FVector Drag = InDrag;
1567 Если (DraggingTangent_Segment)
1569   Вызывает InViewportClient->SetRequiredCursorOverride(true, EMouseCursor::GrabHandClosed)
1571   Объявляет — const ULandscapeSplinesComponent* SplinesComponent = DraggingTangent_Segment->GetOuterULandscapeSplinesComponent();
1572   Объявляет — FLandscapeSplineSegmentConnection& Connection = DraggingTangent_Segment->Connections[DraggingTangent_End];
1574   Объявляет — FVector StartLocation;
1574   Объявляет — FRotator StartRotation;
1575   Вызывает Connection.ControlPoint->GetConnectionLocationAndRotation(Connection.SocketName, StartLocation, StartRotation)
1576   Объявляет — FVector ForwardVector = FQuatRotationMatrix(StartRotation.Quaternion()).TransformVector(FVector(1.0f, 0.0f, 0.0f));
1578   Объявляет — FVector DragLocal = SplinesComponent->GetComponentTransform().InverseTransformVector(Drag);
1579   Объявляет — float Angle = static_cast<float>(FMath::Acos(FVector::DotProduct(DragLocal, ForwardVector) / DragLocal.Size()));
1580   Объявляет — float OldTangentLen = Connection.TangentLen;
1581   Записывает в Connection.TangentLen значение static_cast<float>(DraggingTangent_Length + (Angle < HALF_PI ? 2.0 : -2.0) * DragLocal.Size())
1584   Если ((Connection.TangentLen > 0 && OldTangentLen < 0) || (Connection.TangentLen < 0 && OldTangentLen > 0) || Connection.TangentLen == 0)
1588     Если (OldTangentLen > 0)
1590       Записывает в Connection.TangentLen значение SMALL_NUMBER
1592     Иначе
1594       Записывает в Connection.TangentLen значение -SMALL_NUMBER
1599   Если (Connection.SocketName != NAME_None)
1601     Записывает в Connection.TangentLen значение FMath::Max(SMALL_NUMBER, Connection.TangentLen)
1604   Вызывает DraggingTangent_Segment->UpdateSplinePoints(false)
1606   Возвращает true
1609 Объявляет — TArray<ULandscapeSplineControlPoint*> SelectedSplineControlPoints = SplineSelection->GetSelectedSplineControlPoints();
1611 Если (SelectedSplineControlPoints.Num() == 1 && InViewportClient->IsAltPressed() && InViewportClient->GetWidgetMode() == UE::Widget::WM_Translate && InViewportClient->GetCurrentWidgetAxis() != EAxisList::None)
1613   Объявляет — static const int MaxDuplicationDelay = 3;
1615   Если (bAllowDuplication)
1617     Если (DuplicateDelay < MaxDuplicationDelay)
1619       Операция — DuplicateDelay++
1620       Обновляет DuplicateDelayAccumulatedDrag операцией += с Drag
1622       Возвращает true
1624     Иначе
1626       Обновляет Drag операцией += с DuplicateDelayAccumulatedDrag
1627       Записывает в DuplicateDelayAccumulatedDrag значение FVector::ZeroVector
1630     Записывает в bAllowDuplication значение false
1631     Записывает в bDuplicatingControlPoint значение true
1633     Возвращает DuplicateControlPoint(Drag)
1635   Иначе
1637     Возвращает UpdateDuplicateControlPoint(Drag)
1641 Если (SelectedSplineControlPoints.Num() > 0 && InViewportClient->GetCurrentWidgetAxis() != EAxisList::None)
1643   Перебор — for (ULandscapeSplineControlPoint* ControlPoint : SelectedSplineControlPoints)
1645     Объявляет — const ULandscapeSplinesComponent* SplinesComponent = ControlPoint->GetOuterULandscapeSplinesComponent();
1647     Обновляет ControlPoint->Location операцией += с SplinesComponent->GetComponentTransform().InverseTransformVector(Drag)
1649     Объявляет — FVector RotAxis;
1649     Объявляет — float RotAngle;
1650     Вызывает InRot.Quaternion().ToAxisAndAngle(RotAxis, RotAngle)
1651     Записывает в RotAxis значение (SplinesComponent->GetComponentTransform().GetRotation().Inverse() * ControlPoint->Rotation.Quaternion().Inverse()).RotateVector(RotAxis)
1654     Обновляет ControlPoint->Rotation операцией += с FQuat(RotAxis, RotAngle).Rotator().GetNormalized()
1656     Записывает в ControlPoint->Rotation.Yaw значение FRotator::NormalizeAxis(ControlPoint->Rotation.Yaw)
1657     Записывает в ControlPoint->Rotation.Pitch значение FMath::Clamp(ControlPoint->Rotation.Pitch, -85.0f, 85.0f)
1658     Записывает в ControlPoint->Rotation.Roll значение FMath::Clamp(ControlPoint->Rotation.Roll, -85.0f, 85.0f)
1660     Если (bAutoChangeConnectionsOnMove)
1662       Вызывает ControlPoint->AutoSetConnections(true)
1665     Вызывает ControlPoint->UpdateSplinePoints(false)
1668   Возвращает true
1671 Возвращает false
```

<a id="sym-1049712"></a>

## FLandscapeToolSplines::BeginTransform

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1674 · function

```
bool FLandscapeToolSplines::BeginTransform(const FGizmoState & InState)
```

AST · строки 1674–1683

```
1676 Объявляет — const TArray<ULandscapeSplineControlPoint*> SelectedSplineControlPoints = SplineSelection->GetSelectedSplineControlPoints();
1678 Объявляет — const bool bShouldDuplicateSelectedControlPoints = SelectedSplineControlPoints.Num() == 1 && FSlateApplication::Get().GetModifierKeys().IsAltDown() && InState.TransformMode == EGizmoTransformMode::Translate;
1682 Возвращает BeginTransformInternal(InState, bShouldDuplicateSelectedControlPoints)
```

<a id="sym-1049713"></a>

## FLandscapeToolSplines::BeginTransformInternal

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1685 · function

```
bool FLandscapeToolSplines::BeginTransformInternal(const FGizmoState & InState,const bool bInIsDuplicating)
```

AST · строки 1685–1708

```
1687 Объявляет — TArray<ULandscapeSplineControlPoint*> SelectedSplineControlPoints = SplineSelection->GetSelectedSplineControlPoints();
1689 Вызывает checkSlow(SelectedSplineControlPoints.Num() > 0)
1690 Записывает в bMovingControlPoint значение true
1692 Если (bInIsDuplicating)
1694   Вызывает GEditor->BeginTransaction(LOCTEXT("LandscapeSpline_DuplicateControlPoint", "Duplicate Landscape Spline Control Point"))
1696 Иначе
1698   Вызывает GEditor->BeginTransaction(LOCTEXT("LandscapeSpline_ModifyControlPoint", "Modify Landscape Spline Control Point"))
1701 Перебор — for (ULandscapeSplineControlPoint* ControlPoint : SelectedSplineControlPoints)
1703   Вызывает ControlPoint->Modify()
1704   Вызывает ControlPoint->GetOuterULandscapeSplinesComponent()->Modify()
1707 Возвращает false
```

<a id="sym-1049714"></a>

## FLandscapeToolSplines::EndTransform

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1710 · function

```
bool FLandscapeToolSplines::EndTransform(const FGizmoState & InState)
```

AST · строки 1710–1732

```
1712 Объявляет — TArray<ULandscapeSplineControlPoint*> SelectedSplineControlPoints = SplineSelection->GetSelectedSplineControlPoints();
1714 Записывает в bMovingControlPoint значение false
1716 Перебор — for (ULandscapeSplineControlPoint* ControlPoint : SelectedSplineControlPoints)
1718   Если (bDuplicatingControlPoint && bAutoRotateOnJoin)
1720     Вызывает ControlPoint->AutoCalcRotation(bAlwaysRotateForward)
1723   Вызывает ControlPoint->UpdateSplinePoints(true)
1726 Вызывает ResetAllowDuplication()
1728 Вызывает EdMode->AutoUpdateDirtyLandscapeSplines()
1729 Вызывает GEditor->EndTransaction()
1731 Возвращает false
```

<a id="sym-1049715"></a>

## FLandscapeToolSplines::OnUndo

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1734 · function

```
void FLandscapeToolSplines::OnUndo()
```

AST · строки 1734–1740

```
1736 Если (EdMode && EdMode->CurrentToolMode && EdMode->CurrentToolMode->CurrentToolName == "Splines" && SplineSelection)
1738   Вызывает SplineSelection->UpdatePropertiesWindows()
```

<a id="sym-1049716"></a>

## FLandscapeToolSplines::EnterTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1742 · function

```
void FLandscapeToolSplines::EnterTool()
```

AST · строки 1742–1757

```
1744 Вызывает GEditor->SelectNone(true, true, false)
1745 Записывает в SplineSelection значение NewObject<ULandscapeSplineSelection>(GetTransientPackage(), TEXT("LandscapeSplineSelection"), RF_Transactional)
1747 Перебор — for (const FLandscapeListInfo& Info : EdMode->GetLandscapeList())
1749   Вызывает Info.Info->ForAllSplineActors([this](TScriptInterface<ILandscapeSplineInterface> SplineOwner) { if (ULandscapeSplinesComponent* SplineComponent = SplineOwner->GetSplinesComponent()) { SplineComponent->ShowSplineEditorMesh(true); } })
```

<a id="sym-1049717"></a>

## FLandscapeToolSplines::EnterTool::__anon697d5fcc0102

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1750 · function

```
FLandscapeToolSplines::EnterTool::__anon697d5fcc0102(TScriptInterface<ILandscapeSplineInterface> SplineOwner)
```

Лямбда AST · строки 1750–1755

```
1749 Захват лямбды — [this]
1751 Если (ULandscapeSplinesComponent* SplineComponent = SplineOwner->GetSplinesComponent())
1753   Вызывает SplineComponent->ShowSplineEditorMesh(true)
```

<a id="sym-1049718"></a>

## FLandscapeToolSplines::ExitTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1759 · function

```
void FLandscapeToolSplines::ExitTool()
```

AST · строки 1759–1776

```
1761 Вызывает SplineSelection->UpdatePropertiesWindows()
1763 Перебор — for (const FLandscapeListInfo& Info : EdMode->GetLandscapeList())
1765   Вызывает Info.Info->ForAllSplineActors([this](TScriptInterface<ILandscapeSplineInterface> SplineOwner) { if (ULandscapeSplinesComponent* SplineComponent = SplineOwner->GetSplinesComponent()) { SplineComponent->ShowSplineEditorMesh(false); } })
1774 Вызывает SplineSelection->ClearSelection()
1775 Записывает в SplineSelection значение nullptr
```

<a id="sym-1049719"></a>

## FLandscapeToolSplines::ExitTool::__anon697d5fcc0202

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1766 · function

```
FLandscapeToolSplines::ExitTool::__anon697d5fcc0202(TScriptInterface<ILandscapeSplineInterface> SplineOwner)
```

Лямбда AST · строки 1766–1771

```
1765 Захват лямбды — [this]
1767 Если (ULandscapeSplinesComponent* SplineComponent = SplineOwner->GetSplinesComponent())
1769   Вызывает SplineComponent->ShowSplineEditorMesh(false)
```

<a id="sym-1049720"></a>

## FLandscapeToolSplines::Render

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1778 · function

```
void FLandscapeToolSplines::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 1778–1834

```
1781 Если (const ALandscapeProxy* LandscapeProxy = EdMode->CurrentToolTarget.LandscapeInfo.IsValid() ? EdMode->CurrentToolTarget.LandscapeInfo->GetLandscapeProxy() : nullptr)
1783   Перебор — for (ULandscapeSplineControlPoint* ControlPoint : SplineSelection->GetSelectedSplineControlPoints())
1785     Объявляет — const ULandscapeSplinesComponent* SplinesComponent = ControlPoint->GetOuterULandscapeSplinesComponent();
1787     Объявляет — FVector HandlePos0 = SplinesComponent->GetComponentTransform().TransformPosition(ControlPoint->Location + ControlPoint->Rotation.Vector() * -20);
1788     Объявляет — FVector HandlePos1 = SplinesComponent->GetComponentTransform().TransformPosition(ControlPoint->Location + ControlPoint->Rotation.Vector() * 20);
1789     Вызывает DrawDashedLine(PDI, HandlePos0, HandlePos1, FColor::White, 20, SDPG_Foreground)
1791     Если (GLevelEditorModeTools().GetWidgetMode() == UE::Widget::WM_Scale && !Viewport->GetClient()->IsOrtho())
1793       Перебор — for (const FLandscapeSplineConnection& Connection : ControlPoint->ConnectedSegments)
1795         Объявляет — FVector StartLocation;
1795         Объявляет — FRotator StartRotation;
1796         Вызывает Connection.GetNearConnection().ControlPoint->GetConnectionLocationAndRotation(Connection.GetNearConnection().SocketName, StartLocation, StartRotation)
1798         Объявляет — FVector StartPos = SplinesComponent->GetComponentTransform().TransformPosition(StartLocation);
1799         Объявляет — FVector HandlePos = SplinesComponent->GetComponentTransform().TransformPosition(StartLocation + StartRotation.Vector() * Connection.GetNearConnection().TangentLen / 2);
1801         Объявляет — FColor TangentColor = (Connection.Segment == DraggingTangent_Segment && Connection.End == DraggingTangent_End) ? FColor::Yellow : FColor::White;
1802         Вызывает PDI->DrawLine(StartPos, HandlePos, TangentColor, SDPG_Foreground)
1803         Если (PDI->IsHitTesting())
1803           Вызывает PDI->SetHitProxy(new HLandscapeSplineProxy_Tangent(Connection.Segment, Connection.End))
1804         Вызывает PDI->DrawPoint(HandlePos, TangentColor, 10.0f, SDPG_Foreground)
1805         Если (PDI->IsHitTesting())
1805           Вызывает PDI->SetHitProxy(nullptr)
1810   Если (GLevelEditorModeTools().GetWidgetMode() == UE::Widget::WM_Scale && !Viewport->GetClient()->IsOrtho())
1812     Перебор — for (ULandscapeSplineSegment* Segment : SplineSelection->GetSelectedSplineSegments())
1814       Объявляет — const ULandscapeSplinesComponent* SplinesComponent = Segment->GetOuterULandscapeSplinesComponent();
1815       Цикл — for (int32 End = 0; End <= 1; End++)
1817         Объявляет — const FLandscapeSplineSegmentConnection& Connection = Segment->Connections[End];
1819         Объявляет — FVector StartLocation;
1819         Объявляет — FRotator StartRotation;
1820         Вызывает Connection.ControlPoint->GetConnectionLocationAndRotation(Connection.SocketName, StartLocation, StartRotation)
1822         Объявляет — FVector EndPos = SplinesComponent->GetComponentTransform().TransformPosition(StartLocation);
1823         Объявляет — FVector EndHandlePos = SplinesComponent->GetComponentTransform().TransformPosition(StartLocation + StartRotation.Vector() * Connection.TangentLen / 2);
1825         Объявляет — FColor TangentColor = (Segment == DraggingTangent_Segment && End == DraggingTangent_End) ? FColor::Yellow : FColor::White;
1826         Вызывает PDI->DrawLine(EndPos, EndHandlePos, TangentColor, SDPG_Foreground)
1827         Если (PDI->IsHitTesting())
1827           Вызывает PDI->SetHitProxy(new HLandscapeSplineProxy_Tangent(Segment, !!End))
1828         Вызывает PDI->DrawPoint(EndHandlePos, TangentColor, 10.0f, SDPG_Foreground)
1829         Если (PDI->IsHitTesting())
1829           Вызывает PDI->SetHitProxy(nullptr)
```

<a id="sym-1049721"></a>

## FLandscapeToolSplines::OverrideSelection

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1836 · function

```
bool FLandscapeToolSplines::OverrideSelection() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1836–1839

```
1838 Возвращает true
```

<a id="sym-1049722"></a>

## FLandscapeToolSplines::IsSelectionAllowed

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1841 · function

```
bool FLandscapeToolSplines::IsSelectionAllowed(AActor * InActor,bool bInSelection) const
```

AST · строки 1841–1850

```
1844 Если (bInSelection)
1846   Возвращает false
1849 Возвращает true
```

<a id="sym-1049723"></a>

## FLandscapeToolSplines::UsesTransformWidget

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1852 · function

```
bool FLandscapeToolSplines::UsesTransformWidget() const
```

AST · строки 1852–1861

```
1854 Если (SplineSelection->GetSelectedSplineControlPoints().Num() > 0 || DraggingTangent_Segment)
1857   Возвращает EdMode->CurrentToolTarget.LandscapeInfo.IsValid() && (EdMode->CurrentToolTarget.LandscapeInfo->GetLandscapeProxy() != nullptr)
1860 Возвращает false
```

<a id="sym-1049724"></a>

## FLandscapeToolSplines::GetWidgetAxisToDraw

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1863 · function

```
EAxisList::Type FLandscapeToolSplines::GetWidgetAxisToDraw(UE::Widget::EWidgetMode CheckMode) const
```

AST · строки 1863–1884

```
1865 Если (SplineSelection->GetSelectedSplineControlPoints().Num() > 0)
1873   Если (CheckMode != UE::Widget::WM_Scale)
1875     Возвращает EAxisList::XYZ
1877   Иначе
1879     Возвращает EAxisList::None
1883 Возвращает EAxisList::None
```

<a id="sym-1049725"></a>

## FLandscapeToolSplines::GetWidgetLocation

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1886 · function

```
FVector FLandscapeToolSplines::GetWidgetLocation() const
```

AST · строки 1886–1913

```
1888 Объявляет — TArray<ULandscapeSplineControlPoint*> SelectedSplineControlPoints = SplineSelection->GetSelectedSplineControlPoints();
1890 Если (const ALandscapeProxy* LandscapeProxy = EdMode->CurrentToolTarget.LandscapeInfo.IsValid() ? EdMode->CurrentToolTarget.LandscapeInfo->GetLandscapeProxy() : nullptr)
1892   Если (DraggingTangent_Segment)
1894     Объявляет — const FLandscapeSplineSegmentConnection& Connection = DraggingTangent_Segment->Connections[DraggingTangent_End];
1895     Объявляет — ULandscapeSplineControlPoint* ControlPoint = Connection.ControlPoint;
1896     Объявляет — ULandscapeSplinesComponent* SplinesComponent = ControlPoint->GetOuterULandscapeSplinesComponent();
1897     Объявляет — FVector StartLocation;
1897     Объявляет — FRotator StartRotation;
1898     Вызывает ControlPoint->GetConnectionLocationAndRotation(Connection.SocketName, StartLocation, StartRotation)
1901     Возвращает SplinesComponent->GetComponentTransform().TransformPosition(StartLocation + StartRotation.Vector() * DraggingTangent_Length / 2)
1904   Иначе
1904     Если (SelectedSplineControlPoints.Num() > 0)
1906       Объявляет — ULandscapeSplineControlPoint* FirstPoint = *SelectedSplineControlPoints.CreateConstIterator();
1907       Объявляет — ULandscapeSplinesComponent* SplinesComponent = FirstPoint->GetOuterULandscapeSplinesComponent();
1908       Возвращает SplinesComponent->GetComponentTransform().TransformPosition(FirstPoint->Location)
1912 Возвращает FVector::ZeroVector
```

<a id="sym-1049726"></a>

## FLandscapeToolSplines::GetWidgetRotation

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1915 · function

```
FMatrix FLandscapeToolSplines::GetWidgetRotation() const
```

AST · строки 1915–1939

```
1917 Объявляет — TArray<ULandscapeSplineControlPoint*> SelectedSplineControlPoints = SplineSelection->GetSelectedSplineControlPoints();
1919 Объявляет — const ALandscapeProxy* LandscapeProxy = EdMode->CurrentToolTarget.LandscapeInfo.IsValid() ? EdMode->CurrentToolTarget.LandscapeInfo->GetLandscapeProxy() : nullptr;
1920 Если (LandscapeProxy)
1922   Если (DraggingTangent_Segment)
1924     Объявляет — const FLandscapeSplineSegmentConnection& Connection = DraggingTangent_Segment->Connections[DraggingTangent_End];
1925     Объявляет — ULandscapeSplinesComponent* SplinesComponent = Connection.ControlPoint->GetOuterULandscapeSplinesComponent();
1926     Объявляет — FVector StartLocation;
1926     Объявляет — FRotator StartRotation;
1927     Вызывает Connection.ControlPoint->GetConnectionLocationAndRotation(Connection.SocketName, StartLocation, StartRotation)
1928     Возвращает FQuatRotationTranslationMatrix(StartRotation.Quaternion() * SplinesComponent->GetComponentTransform().GetRotation(), FVector::ZeroVector)
1930   Иначе
1930     Если (SelectedSplineControlPoints.Num() > 0)
1932       Объявляет — ULandscapeSplineControlPoint* FirstPoint = *SelectedSplineControlPoints.CreateConstIterator();
1933       Объявляет — ULandscapeSplinesComponent* SplinesComponent = FirstPoint->GetOuterULandscapeSplinesComponent();
1934       Возвращает FQuatRotationTranslationMatrix(FirstPoint->Rotation.Quaternion() * SplinesComponent->GetComponentTransform().GetRotation(), FVector::ZeroVector)
1938 Возвращает FMatrix::Identity
```

<a id="sym-1049727"></a>

## FLandscapeToolSplines::GetActionEditDuplicate

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1941 · function

```
EEditAction::Type FLandscapeToolSplines::GetActionEditDuplicate()
```

AST · строки 1941–1949

```
1943 Если (SplineSelection->GetSelectedSplineControlPoints().Num() > 0 || SplineSelection->GetSelectedSplineSegments().Num() > 0)
1945   Возвращает EEditAction::Process
1948 Возвращает EEditAction::Skip
```

<a id="sym-1049728"></a>

## FLandscapeToolSplines::GetActionEditDelete

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1951 · function

```
EEditAction::Type FLandscapeToolSplines::GetActionEditDelete()
```

AST · строки 1951–1959

```
1953 Если (SplineSelection->GetSelectedSplineControlPoints().Num() > 0 || SplineSelection->GetSelectedSplineSegments().Num() > 0)
1955   Возвращает EEditAction::Process
1958 Возвращает EEditAction::Skip
```

<a id="sym-1049729"></a>

## FLandscapeToolSplines::GetActionEditCut

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1961 · function

```
EEditAction::Type FLandscapeToolSplines::GetActionEditCut()
```

AST · строки 1961–1969

```
1963 Если (SplineSelection->GetSelectedSplineControlPoints().Num() > 0 || SplineSelection->GetSelectedSplineSegments().Num() > 0)
1965   Возвращает EEditAction::Process
1968 Возвращает EEditAction::Skip
```

<a id="sym-1049730"></a>

## FLandscapeToolSplines::GetActionEditCopy

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1971 · function

```
EEditAction::Type FLandscapeToolSplines::GetActionEditCopy()
```

AST · строки 1971–1979

```
1973 Если (SplineSelection->GetSelectedSplineControlPoints().Num() > 0 || SplineSelection->GetSelectedSplineSegments().Num() > 0)
1975   Возвращает EEditAction::Process
1978 Возвращает EEditAction::Skip
```

<a id="sym-1049731"></a>

## FLandscapeToolSplines::GetActionEditPaste

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1981 · function

```
EEditAction::Type FLandscapeToolSplines::GetActionEditPaste()
```

AST · строки 1981–1991

```
1983 Объявляет — FString PasteString;
1984 Вызывает FPlatformApplicationMisc::ClipboardPaste(PasteString)
1985 Если (PasteString.StartsWith(FLandscapeSplineTextObjectFactory::SplineBeginTag))
1987   Возвращает EEditAction::Process
1990 Возвращает EEditAction::Skip
```

<a id="sym-1049732"></a>

## FLandscapeToolSplines::ProcessEditDuplicate

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1993 · function

```
bool FLandscapeToolSplines::ProcessEditDuplicate()
```

AST · строки 1993–1997

```
1995 Вызывает InternalProcessEditDuplicate()
1996 Возвращает true
```

<a id="sym-1049733"></a>

## FLandscapeToolSplines::ProcessEditDelete

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 1999 · function

```
bool FLandscapeToolSplines::ProcessEditDelete()
```

AST · строки 1999–2003

```
2001 Вызывает InternalProcessEditDelete()
2002 Возвращает true
```

<a id="sym-1049734"></a>

## FLandscapeToolSplines::ProcessEditCut

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2005 · function

```
bool FLandscapeToolSplines::ProcessEditCut()
```

AST · строки 2005–2009

```
2007 Вызывает InternalProcessEditCut()
2008 Возвращает true
```

<a id="sym-1049735"></a>

## FLandscapeToolSplines::ProcessEditCopy

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2011 · function

```
bool FLandscapeToolSplines::ProcessEditCopy()
```

AST · строки 2011–2015

```
2013 Вызывает InternalProcessEditCopy()
2014 Возвращает true
```

<a id="sym-1049736"></a>

## FLandscapeToolSplines::ProcessEditPaste

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2017 · function

```
bool FLandscapeToolSplines::ProcessEditPaste()
```

AST · строки 2017–2021

```
2019 Вызывает InternalProcessEditPaste()
2020 Возвращает true
```

<a id="sym-1049737"></a>

## FLandscapeToolSplines::InternalProcessEditDuplicate

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2023 · function

```
void FLandscapeToolSplines::InternalProcessEditDuplicate()
```

AST · строки 2023–2033

```
2025 Если (SplineSelection->GetSelectedSplineControlPoints().Num() > 0 || SplineSelection->GetSelectedSplineSegments().Num() > 0)
2027   Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_Duplicate", "Duplicate Landscape Splines"));
2029   Объявляет — FString Data;
2030   Вызывает InternalProcessEditCopy(&Data)
2031   Вызывает InternalProcessEditPaste(&Data, true)
```

<a id="sym-1049738"></a>

## FLandscapeToolSplines::InternalProcessEditDelete

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2035 · function

```
void FLandscapeToolSplines::InternalProcessEditDelete()
```

AST · строки 2035–2068

```
2039 Объявляет — const TArray<ULandscapeSplineControlPoint*> SelectedSplineControlPoints = SplineSelection->GetSelectedSplineControlPoints();
2040 Объявляет — const TArray<ULandscapeSplineSegment*> SelectedSplineSegments = SplineSelection->GetSelectedSplineSegments();
2041 Объявляет — TSet<ULandscapeSplinesComponent*> AffectedSplineComponents;
2043 Если (SelectedSplineControlPoints.Num() > 0 || SelectedSplineSegments.Num() > 0)
2045   Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_Delete", "Delete Landscape Splines"));
2047   Перебор — for (ULandscapeSplineControlPoint* ControlPoint : SelectedSplineControlPoints)
2049     Вызывает AffectedSplineComponents.Add(ControlPoint->GetOuterSafe())
2050     Вызывает DeleteControlPoint(ControlPoint, bDeleteLooseEnds)
2052   Перебор — for (ULandscapeSplineSegment* Segment : SelectedSplineSegments)
2054     Вызывает AffectedSplineComponents.Add(Segment->GetOuterSafe())
2055     Вызывает DeleteSegment(Segment, bDeleteLooseEnds)
2057   Вызывает SplineSelection->ClearSelection()
2060 Перебор — for (ULandscapeSplinesComponent* Component : AffectedSplineComponents)
2063   Если (Component)
2065     Вызывает Component->CheckSplinesValid()
```

<a id="sym-1049739"></a>

## FLandscapeToolSplines::InternalProcessEditCut

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2070 · function

```
void FLandscapeToolSplines::InternalProcessEditCut()
```

AST · строки 2070–2079

```
2072 Если (SplineSelection->GetSelectedSplineControlPoints().Num() > 0 || SplineSelection->GetSelectedSplineSegments().Num() > 0)
2074   Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_Cut", "Cut Landscape Splines"));
2076   Вызывает InternalProcessEditCopy()
2077   Вызывает InternalProcessEditDelete()
```

<a id="sym-1049740"></a>

## FLandscapeToolSplines::InternalProcessEditCopy

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2081 · function

```
void FLandscapeToolSplines::InternalProcessEditCopy(FString * OutData=nullptr)
```

AST · строки 2081–2143

```
2083 Объявляет — bool bFirstSplineLocation = true;
2084 Объявляет — FVector SplineLocation;
2086 Объявляет — auto GetSplineLocation = [&bFirstSplineLocation, &SplineLocation](ULandscapeSplineControlPoint* ControlPoint, const FVector& Location) { if (bFirstSplineLocation) { ILandscapeSplineInterface* SplineOwner = ControlPoint->GetOuterULandscapeSplinesComponent()->GetSplineOwner(); const FTransform LocalToWorld = ControlPoint->GetOuterULandscapeSplinesComponent()->GetComponentTransform(); SplineLocation = LocalToWorld.TransformPosition(ControlPoint->Location); bFirstSplineLocation = false; } };
2097 Объявляет — TArray<ULandscapeSplineControlPoint*> SelectedSplineControlPoints = SplineSelection->GetSelectedSplineControlPoints();
2098 Объявляет — TArray<ULandscapeSplineSegment*> SelectedSplineSegments = SplineSelection->GetSelectedSplineSegments();
2100 Если (SelectedSplineControlPoints.Num() > 0 || SelectedSplineSegments.Num() > 0)
2102   Объявляет — TArray<UObject*> Objects;
2103   Вызывает Objects.Reserve(SelectedSplineControlPoints.Num() + SelectedSplineSegments.Num() * 3)
2106   Перебор — for (ULandscapeSplineControlPoint* ControlPoint : SelectedSplineControlPoints)
2108     Вызывает GetSplineLocation(ControlPoint, ControlPoint->Location)
2109     Вызывает Objects.Add(ControlPoint)
2111   Перебор — for (ULandscapeSplineSegment* Segment : SelectedSplineSegments)
2113     Вызывает GetSplineLocation(Segment->Connections[0].ControlPoint, Segment->Connections[0].ControlPoint->Location)
2114     Вызывает Objects.AddUnique(Segment->Connections[0].ControlPoint)
2115     Вызывает Objects.AddUnique(Segment->Connections[1].ControlPoint)
2117   Перебор — for (ULandscapeSplineSegment* Segment : SelectedSplineSegments)
2119     Вызывает Objects.Add(Segment)
2123   Объявляет — FStringOutputDevice Ar;
2124   Объявляет — const FExportObjectInnerContext Context;
2126   Вызывает Ar.Logf(TEXT("%s\r\n"), *FLandscapeSplineTextObjectFactory::SplineBeginTag)
2127   Вызывает Ar.Logf(TEXT("%s%s\r\n"), *FLandscapeSplineTextObjectFactory::SplineLocationTag, *SplineLocation.ToString())
2128   Перебор — for (UObject* Object : Objects)
2130     Вызывает UExporter::ExportToOutputDevice(&Context, Object, nullptr, Ar, TEXT("copy"), 3, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false, Object->GetOuter())
2132   Вызывает Ar.Logf(TEXT("%s\r\n"), *FLandscapeSplineTextObjectFactory::SplineEndTag)
2134   Если (OutData != nullptr)
2136     Записывает в *OutData значение MoveTemp(Ar)
2138   Иначе
2140     Вызывает FPlatformApplicationMisc::ClipboardCopy(*Ar)
```

<a id="sym-1049741"></a>

## FLandscapeToolSplines::InternalProcessEditCopy::__anon697d5fcc0302

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2087 · function

```
FLandscapeToolSplines::InternalProcessEditCopy::__anon697d5fcc0302(ULandscapeSplineControlPoint* ControlPoint, const FVector& Location)
```

Лямбда AST · строки 2087–2095

```
2086 Захват лямбды — [&bFirstSplineLocation, &SplineLocation]
2088 Если (bFirstSplineLocation)
2090   Объявляет — ILandscapeSplineInterface* SplineOwner = ControlPoint->GetOuterULandscapeSplinesComponent()->GetSplineOwner();
2091   Объявляет — const FTransform LocalToWorld = ControlPoint->GetOuterULandscapeSplinesComponent()->GetComponentTransform();
2092   Записывает в SplineLocation значение LocalToWorld.TransformPosition(ControlPoint->Location)
2093   Записывает в bFirstSplineLocation значение false
```

<a id="sym-1049742"></a>

## FLandscapeToolSplines::InternalProcessEditPaste

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2145 · function

```
void FLandscapeToolSplines::InternalProcessEditPaste(FString * InData=nullptr,bool bOffset=false)
```

AST · строки 2145–2212

```
2147 Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_Paste", "Paste Landscape Splines"));
2149 Объявляет — TScriptInterface<ILandscapeSplineInterface> SplineOwner;
2150 Объявляет — const bool bGridBased = EdMode->IsGridBased();
2151 Если (bGridBased)
2153   Если (ULandscapeInfo* CurrentLandscapeInfo = EdMode->CurrentToolTarget.LandscapeInfo.Get())
2155     Записывает в SplineOwner значение CurrentLandscapeInfo->CreateSplineActor(FVector::ZeroVector)
2158 Иначе
2160   Записывает в SplineOwner значение EdMode->CurrentToolTarget.LandscapeInfo->GetCurrentLevelLandscapeProxy(true)
2163 Если (!SplineOwner)
2165   Завершает вызов без значения
2168 Объявляет — ULandscapeSplinesComponent* SplineComponent = SplineOwner->GetSplinesComponent();
2169 Если (!SplineComponent)
2171   Вызывает SplineOwner->CreateSplineComponent()
2172   Записывает в SplineComponent значение SplineOwner->GetSplinesComponent()
2173   Вызывает check(SplineComponent)
2176 Вызывает SplineComponent->Modify()
2178 Объявляет — const TCHAR* Data = nullptr;
2179 Объявляет — FString PasteString;
2180 Если (InData != nullptr)
2182   Записывает в Data значение **InData
2184 Иначе
2186   Вызывает FPlatformApplicationMisc::ClipboardPaste(PasteString)
2187   Записывает в Data значение *PasteString
2190 Объявляет — FLandscapeSplineTextObjectFactory Factory;
2191 Объявляет — TArray<UObject*> OutObjects = Factory.ImportSplines(SplineComponent, Data);
2193 Если (ALandscapeSplineActor* SplineActor = Cast<ALandscapeSplineActor>(SplineOwner.GetObject()))
2195   Вызывает SplineActor->SetActorLocation(Factory.SplineLocation)
2198 Если (bOffset)
2200   Перебор — for (UObject* Object : OutObjects)
2202     Объявляет — ULandscapeSplineControlPoint* ControlPoint = Cast<ULandscapeSplineControlPoint>(Object);
2203     Если (ControlPoint != nullptr)
2205       Обновляет ControlPoint->Location операцией += с FVector(500, 500, 0)
2206       Вызывает ControlPoint->UpdateSplinePoints()
2211 Вызывает SplineComponent->CheckSplinesValid()
```

<a id="sym-1049743"></a>

## FLandscapeToolSplines::PostUndo

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2216 · function

```
void FLandscapeToolSplines::PostUndo(bool bSuccess)
```

Передаёт управление OnUndo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2216–2216

```
2216 Вызывает OnUndo()
```

<a id="sym-1049744"></a>

## FLandscapeToolSplines::PostRedo

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2217 · function

```
void FLandscapeToolSplines::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 2217–2217

```
2217 Вызывает PostUndo(bSuccess)
```

<a id="sym-1049745"></a>

## FEdModeLandscape::HasSelectedSplineSegments

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2274 · function

```
bool FEdModeLandscape::HasSelectedSplineSegments() const
```

AST · строки 2274–2277

```
2276 Возвращает SplinesTool && (SplinesTool->SplineSelection->GetSelectedSplineSegments().Num() > 0)
```

<a id="sym-1049746"></a>

## FEdModeLandscape::HasAdjacentLinearSplineConnection

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2279 · function

```
bool FEdModeLandscape::HasAdjacentLinearSplineConnection(ESplineNavigationFlags Flags) const
```

AST · строки 2279–2297

```
2281 Если (!SplinesTool)
2283   Возвращает false
2287 Вызывает check(FMath::CountBits(static_cast<uint8>(Flags & ESplineNavigationFlags::SelectModeMask)) == 1)
2289 Если (EnumHasAllFlags(Flags, ESplineNavigationFlags::SegmentSelectModeEnabled))
2291   Возвращает SplinesTool->SplineSelection->HasAdjacentSegmentInLinearPath(Flags)
2293 Иначе
2295   Возвращает SplinesTool->SplineSelection->HasAdjacentControlPointInLinearPath(Flags)
```

<a id="sym-1049747"></a>

## FEdModeLandscape::HasEndLinearSplineConnection

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2299 · function

```
bool FEdModeLandscape::HasEndLinearSplineConnection(ESplineNavigationFlags Flags) const
```

AST · строки 2299–2318

```
2301 Если (!SplinesTool)
2303   Возвращает false
2306 Вызывает check(FMath::CountBits(static_cast<uint8>(Flags & ESplineNavigationFlags::SelectModeMask)) == 1)
2308 Если (EnumHasAllFlags(Flags, ESplineNavigationFlags::SegmentSelectModeEnabled))
2310   Объявляет — const ULandscapeSplineSegment* EndSegment = SplinesTool->SplineSelection->GetEndSegmentInLinearPath(Flags);
2311   Возвращает EndSegment != nullptr && !EndSegment->IsSplineSelected() && SplinesTool->SplineSelection->IsSelectionValidForNavigation()
2313 Иначе
2315   Объявляет — const ULandscapeSplineControlPoint* EndControlPoint = SplinesTool->SplineSelection->GetEndControlPointInLinearPath(Flags);
2316   Возвращает EndControlPoint != nullptr && !EndControlPoint->IsSplineSelected() && SplinesTool->SplineSelection->IsSelectionValidForNavigation()
```

<a id="sym-1049748"></a>

## FEdModeLandscape::FlipSelectedSplineSegments

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2320 · function

```
void FEdModeLandscape::FlipSelectedSplineSegments()
```

AST · строки 2320–2330

```
2322 Если (!SplinesTool)
2324   Завершает вызов без значения
2328 Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_FlipSegments", "Flip Selected Landscape Spline Segments"));
2329 Вызывает SplinesTool->FlipSelectedSplineSegments()
```

<a id="sym-1049749"></a>

## FEdModeLandscape::ShowSplineProperties

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2332 · function

```
void FEdModeLandscape::ShowSplineProperties()
```

AST · строки 2332–2338

```
2334 Если (SplinesTool /*&& SplinesTool == CurrentTool*/)
2336   Вызывает SplinesTool->ShowSplineProperties()
```

<a id="sym-1049750"></a>

## FEdModeLandscape::GetSelectedSplineOwners

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2340 · function

```
void FEdModeLandscape::GetSelectedSplineOwners(TSet<AActor * > & SelectedSplineOwners) const
```

AST · строки 2340–2351

```
2342 Перебор — for (ULandscapeSplineSegment* Segment : SplinesTool->SplineSelection->GetSelectedSplineSegments())
2344   Вызывает SelectedSplineOwners.Add(Segment->GetTypedOuter<AActor>())
2347 Перебор — for (ULandscapeSplineControlPoint* ControlPoint : SplinesTool->SplineSelection->GetSelectedSplineControlPoints())
2349   Вызывает SelectedSplineOwners.Add(ControlPoint->GetTypedOuter<AActor>())
```

<a id="sym-1049751"></a>

## FEdModeLandscape::SelectAllSplineControlPoints

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2353 · function

```
void FEdModeLandscape::SelectAllSplineControlPoints(ESplineNavigationFlags Flags)
```

AST · строки 2353–2369

```
2355 Вызывает check(EnumOnlyContainsFlags(Flags, ESplineNavigationFlags::AddToSelection))
2357 Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_SelectAllPoints", "Select All Landscape Spline Points"));
2359 Объявляет — ULandscapeInfo* CurrentLandscapeInfo = CurrentToolTarget.LandscapeInfo.Get();
2360 Если (SplinesTool && CurrentLandscapeInfo)
2362   Если (!EnumHasAllFlags(Flags, ESplineNavigationFlags::AddToSelection))
2364     Вызывает SplinesTool->SplineSelection->ClearSelection()
2366   Вызывает SplinesTool->SplineSelection->SelectAllControlPoints(*CurrentLandscapeInfo)
2367   Вызывает SplinesTool->SplineSelection->UpdatePropertiesWindows()
```

<a id="sym-1049752"></a>

## FEdModeLandscape::SelectAllSplineSegments

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2371 · function

```
void FEdModeLandscape::SelectAllSplineSegments(ESplineNavigationFlags Flags)
```

AST · строки 2371–2387

```
2373 Вызывает check(EnumOnlyContainsFlags(Flags, ESplineNavigationFlags::AddToSelection))
2375 Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_SelectAllSegments", "Select All Landscape Spline Segments"));
2377 Объявляет — ULandscapeInfo* CurrentLandscapeInfo = CurrentToolTarget.LandscapeInfo.Get();
2378 Если (SplinesTool && CurrentLandscapeInfo)
2380   Если (!EnumHasAllFlags(Flags, ESplineNavigationFlags::AddToSelection))
2382     Вызывает SplinesTool->SplineSelection->ClearSelection()
2384   Вызывает SplinesTool->SplineSelection->SelectAllSplineSegments(*CurrentLandscapeInfo)
2385   Вызывает SplinesTool->SplineSelection->UpdatePropertiesWindows()
```

<a id="sym-1049753"></a>

## FEdModeLandscape::SelectAllConnectedSplineControlPoints

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2389 · function

```
void FEdModeLandscape::SelectAllConnectedSplineControlPoints()
```

AST · строки 2389–2401

```
2391 Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_SelectConnectedPoints", "Select Landscape Spline Connected Points"));
2393 Если (SplinesTool /*&& SplinesTool == CurrentTool*/)
2395   Вызывает SplinesTool->SplineSelection->SelectAdjacentControlPoints()
2396   Вызывает SplinesTool->SplineSelection->ClearSelectedSegments()
2397   Вызывает SplinesTool->SplineSelection->SelectConnected()
2399   Вызывает SplinesTool->SplineSelection->UpdatePropertiesWindows()
```

<a id="sym-1049754"></a>

## FEdModeLandscape::SelectAllConnectedSplineSegments

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2403 · function

```
void FEdModeLandscape::SelectAllConnectedSplineSegments()
```

AST · строки 2403–2415

```
2405 Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_SelectConnectedSegments", "Select Landscape Spline Connected Segments"));
2407 Если (SplinesTool /*&& SplinesTool == CurrentTool*/)
2409   Вызывает SplinesTool->SplineSelection->SelectAdjacentSegments()
2410   Вызывает SplinesTool->SplineSelection->ClearSelectedControlPoints()
2411   Вызывает SplinesTool->SplineSelection->SelectConnected()
2413   Вызывает SplinesTool->SplineSelection->UpdatePropertiesWindows()
```

<a id="sym-1049755"></a>

## FEdModeLandscape::SelectAdjacentLinearSplineElement

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2417 · function

```
void FEdModeLandscape::SelectAdjacentLinearSplineElement(ESplineNavigationFlags Flags) const
```

AST · строки 2417–2450

```
2419 Если (SplinesTool /*&& SplinesTool == CurrentTool*/)
2422   Вызывает check(FMath::CountBits(static_cast<uint8>(Flags & ESplineNavigationFlags::SelectModeMask)) == 1)
2423   Объявляет — const bool bAddToSelection = EnumHasAllFlags(Flags, ESplineNavigationFlags::AddToSelection);
2425   Если (EnumHasAllFlags(Flags, ESplineNavigationFlags::SegmentSelectModeEnabled))
2427     Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_SelectAdjacentSegment", "Select Landscape Spline Segment"));
2428     Объявляет — ULandscapeSplineSegment* AdjacentSegment = SplinesTool->SplineSelection->GetAdjacentSegmentInLinearPath(Flags);
2431     Вызывает SplinesTool->SplineSelection->SelectSegment(AdjacentSegment, bAddToSelection ? ESplineNavigationFlags::AddToSelection : ESplineNavigationFlags::None)
2434     Вызывает SplinesTool->SplineSelection->ClearSelectedControlPoints()
2436   Иначе
2438     Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_SelectAdjacentPoint", "Select Landscape Spline Point"));
2439     Объявляет — ULandscapeSplineControlPoint* AdjacentPoint = SplinesTool->SplineSelection->GetAdjacentControlPointInPath(Flags);
2442     Вызывает SplinesTool->SplineSelection->SelectControlPoint(AdjacentPoint, bAddToSelection ? ESplineNavigationFlags::AddToSelection : ESplineNavigationFlags::None)
2445     Вызывает SplinesTool->SplineSelection->ClearSelectedSegments()
2448   Вызывает SplinesTool->SplineSelection->UpdatePropertiesWindows()
```

<a id="sym-1049756"></a>

## FEdModeLandscape::SelectEndLinearSplineElement

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2452 · function

```
void FEdModeLandscape::SelectEndLinearSplineElement(ESplineNavigationFlags Flags) const
```

AST · строки 2452–2480

```
2454 Если (SplinesTool /*&& SplinesTool == CurrentTool*/)
2457   Вызывает check(FMath::CountBits(static_cast<uint8>(Flags & ESplineNavigationFlags::SelectModeMask)) == 1)
2459   Если (EnumHasAllFlags(Flags, ESplineNavigationFlags::SegmentSelectModeEnabled))
2461     Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_SelectEndSegment", "Select Landscape Spline Segment"));
2463     Объявляет — ULandscapeSplineSegment* EndSegment = SplinesTool->SplineSelection->GetEndSegmentInLinearPath(Flags);
2464     Если (EndSegment != nullptr)
2466       Вызывает SplinesTool->SplineSelection->SelectSegment(EndSegment, ESplineNavigationFlags::UpdatePropertiesWindows)
2469   Иначе
2471     Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_SelectEndPoint", "Select Landscape Spline Point"));
2473     Объявляет — ULandscapeSplineControlPoint* EndPoint = SplinesTool->SplineSelection->GetEndControlPointInLinearPath(Flags);
2474     Если (EndPoint != nullptr)
2476       Вызывает SplinesTool->SplineSelection->SelectControlPoint(EndPoint, ESplineNavigationFlags::UpdatePropertiesWindows)
```

<a id="sym-1049757"></a>

## FEdModeLandscape::SelectSplineControlPointsFromCurrentSegmentSelection

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2482 · function

```
void FEdModeLandscape::SelectSplineControlPointsFromCurrentSegmentSelection() const
```

AST · строки 2482–2492

```
2484 Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_ConvertToPoints", "Switch selected Segments to Points"));
2486 Если (SplinesTool /*&& SplinesTool == CurrentTool*/)
2488   Вызывает SplinesTool->SplineSelection->SelectAdjacentControlPoints()
2489   Вызывает SplinesTool->SplineSelection->ClearSelectedSegments()
2490   Вызывает SplinesTool->SplineSelection->UpdatePropertiesWindows()
```

<a id="sym-1049758"></a>

## FEdModeLandscape::SelectSplineSegmentsFromCurrentControlPointSelection

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2494 · function

```
void FEdModeLandscape::SelectSplineSegmentsFromCurrentControlPointSelection() const
```

AST · строки 2494–2504

```
2496 Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_ConvertToSegments", "Switch selected Points to Segments"));
2498 Если (SplinesTool /*&& SplinesTool == CurrentTool*/)
2500   Вызывает SplinesTool->SplineSelection->SelectAdjacentSegments()
2501   Вызывает SplinesTool->SplineSelection->ClearSelectedControlPoints()
2502   Вызывает SplinesTool->SplineSelection->UpdatePropertiesWindows()
```

<a id="sym-1049759"></a>

## FEdModeLandscape::SplineMoveToCurrentLevel

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2506 · function

```
void FEdModeLandscape::SplineMoveToCurrentLevel()
```

AST · строки 2506–2521

```
2508 Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_MoveToCurrentLevel", "Move Landscape Spline to current level"));
2510 Если (SplinesTool /*&& SplinesTool == CurrentTool*/)
2513   Вызывает SplinesTool->SplineSelection->SelectAdjacentSegments()
2514   Вызывает SplinesTool->SplineSelection->SelectAdjacentControlPoints()
2515   Вызывает SplinesTool->SplineSelection->SelectConnected()
2517   Вызывает SplinesTool->MoveSelectedToLevel()
2519   Вызывает SplinesTool->SplineSelection->ClearSelection()
```

<a id="sym-1049760"></a>

## FEdModeLandscape::CanMoveSplineToCurrentLevel

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2523 · function

```
bool FEdModeLandscape::CanMoveSplineToCurrentLevel() const
```

AST · строки 2523–2531

```
2525 Если (SplinesTool)
2527   Возвращает SplinesTool->CanMoveSelectedToLevel()
2530 Возвращает false
```

<a id="sym-1049761"></a>

## FEdModeLandscape::UpdateSplineMeshLevels

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2533 · function

```
void FEdModeLandscape::UpdateSplineMeshLevels()
```

AST · строки 2533–2543

```
2535 Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeSpline_UpdateSplineMeshes", "Update Spline Meshes Level"));
2537 Если (SplinesTool)
2539   Вызывает SelectAllConnectedSplineSegments()
2541   Вызывает SplinesTool->UpdateSplineMeshLevels()
```

<a id="sym-1049762"></a>

## FEdModeLandscape::SetbUseAutoRotateOnJoin

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2545 · function

```
void FEdModeLandscape::SetbUseAutoRotateOnJoin(bool InbAutoRotateOnJoin)
```

AST · строки 2545–2551

```
2547 Если (SplinesTool /*&& SplinesTool == CurrentTool*/)
2549   Записывает в SplinesTool->bAutoRotateOnJoin значение InbAutoRotateOnJoin
```

<a id="sym-1049763"></a>

## FEdModeLandscape::GetbUseAutoRotateOnJoin

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2553 · function

```
bool FEdModeLandscape::GetbUseAutoRotateOnJoin()
```

AST · строки 2553–2560

```
2555 Если (SplinesTool /*&& SplinesTool == CurrentTool*/)
2557   Возвращает SplinesTool->bAutoRotateOnJoin
2559 Возвращает true
```

<a id="sym-1049764"></a>

## FEdModeLandscape::SetbAlwaysRotateForward

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2562 · function

```
void FEdModeLandscape::SetbAlwaysRotateForward(bool InbAlwaysRotateForward)
```

AST · строки 2562–2568

```
2564 Если (SplinesTool /*&& SplinesTool == CurrentTool*/)
2566   Записывает в SplinesTool->bAlwaysRotateForward значение InbAlwaysRotateForward
```

<a id="sym-1049765"></a>

## FEdModeLandscape::GetbAlwaysRotateForward

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2570 · function

```
bool FEdModeLandscape::GetbAlwaysRotateForward()
```

AST · строки 2570–2577

```
2572 Если (SplinesTool /*&& SplinesTool == CurrentTool*/)
2574   Возвращает SplinesTool->bAlwaysRotateForward
2576 Возвращает false
```

<a id="sym-1049766"></a>

## FEdModeLandscape::InitializeTool_Splines

Source/Editor/LandscapeEditor/Private/LandscapeEdModeSplineTools.cpp, строка 2579 · function

```
void FEdModeLandscape::InitializeTool_Splines()
```

AST · строки 2579–2585

```
2581 Объявляет — auto Tool_Splines = MakeUnique<FLandscapeToolSplines>(this);
2582 Вызывает Tool_Splines->ValidBrushes.Add("BrushSet_Splines")
2583 Записывает в SplinesTool значение Tool_Splines.Get()
2584 Вызывает LandscapeTools.Add(MoveTemp(Tool_Splines))
```

<a id="sym-1049767"></a>

## FNoiseParameter::FNoiseParameter

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 37 · function

```
FNoiseParameter::FNoiseParameter()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-1049768"></a>

## FNoiseParameter::FNoiseParameter

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 40 · function

```
FNoiseParameter::FNoiseParameter(float InBase,float InScale,float InAmount)
```

AST · строки 40–45

```
40 Инициализирует — : Base(InBase), NoiseScale(InScale), NoiseAmount(InAmount)
44 Пустое тело функции.
```

<a id="sym-1049769"></a>

## FNoiseParameter::Sample

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 48 · function

```
float FNoiseParameter::Sample(int32 X,int32 Y) const
```

AST · строки 48–65

```
50 Объявляет — float Noise = 0.0f;
51 Записывает в X значение FMath::Abs(X)
52 Записывает в Y значение FMath::Abs(Y)
54 Если (NoiseScale > DELTA)
56   Цикл — for (uint32 Octave = 0; Octave < 4; Octave++)
58     Объявляет — float OctaveShift = static_cast<float>(1 << Octave);
59     Объявляет — float OctaveScale = OctaveShift / NoiseScale;
60     Обновляет Noise операцией += с PerlinNoise2D(X * OctaveScale, Y * OctaveScale) / OctaveShift
64 Возвращает Base + Noise * NoiseAmount
```

<a id="sym-1049770"></a>

## FNoiseParameter::TestGreater

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 68 · function

```
bool FNoiseParameter::TestGreater(int32 X,int32 Y,float TestValue) const
```

AST · строки 68–94

```
70 Объявляет — float ParameterValue = Base;
72 Если (NoiseScale > DELTA)
74   Цикл — for (uint32 Octave = 0; Octave < 4; Octave++)
76     Объявляет — float OctaveShift = static_cast<float>(1 << Octave);
77     Объявляет — float OctaveAmplitude = NoiseAmount / OctaveShift;
81     Если (TestValue > ParameterValue + OctaveAmplitude)
82       Возвращает 1
83     Иначе
83       Если (TestValue < ParameterValue - OctaveAmplitude)
84         Возвращает 0
85       Иначе
87         Объявляет — float OctaveScale = OctaveShift / NoiseScale;
88         Обновляет ParameterValue операцией += с PerlinNoise2D(X * OctaveScale, Y * OctaveScale) * OctaveAmplitude
93 Возвращает TestValue >= ParameterValue
```

<a id="sym-1049771"></a>

## FNoiseParameter::TestLess

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 97 · function

```
bool FNoiseParameter::TestLess(int32 X,int32 Y,float TestValue) const
```

AST · строки 97–97

```
97 Возвращает !TestGreater(X, Y, TestValue)
```

<a id="sym-1049772"></a>

## FNoiseParameter::operator ==

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 102 · function

```
bool FNoiseParameter::operator ==(const FNoiseParameter & SrcNoise)
```

AST · строки 102–112

```
104 Если ((Base == SrcNoise.Base) && (NoiseScale == SrcNoise.NoiseScale) && (NoiseAmount == SrcNoise.NoiseAmount))
108   Возвращает true
111 Возвращает false
```

<a id="sym-1049773"></a>

## FNoiseParameter::operator =

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 114 · function

```
void FNoiseParameter::operator =(const FNoiseParameter & SrcNoise)
```

AST · строки 114–119

```
116 Записывает в Base значение SrcNoise.Base
117 Записывает в NoiseScale значение SrcNoise.NoiseScale
118 Записывает в NoiseAmount значение SrcNoise.NoiseAmount
```

<a id="sym-1049774"></a>

## FNoiseParameter::Fade

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 122 · function

```
float FNoiseParameter::Fade(float T) const
```

AST · строки 122–125

```
124 Возвращает T * T * T * (T * (T * 6 - 15) + 10)
```

<a id="sym-1049775"></a>

## FNoiseParameter::Grad

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 128 · function

```
float FNoiseParameter::Grad(int32 Hash,float X,float Y) const
```

AST · строки 128–134

```
130 Объявляет — int32 H = Hash & 15;
131 Объявляет — float U = H < 8 || H == 12 || H == 13 ? X : Y, V = H < 4 || H == 12 || H == 13 ? Y : 0;
133 Возвращает ((H & 1) == 0 ? U : -U) + ((H & 2) == 0 ? V : -V)
```

<a id="sym-1049776"></a>

## FNoiseParameter::PerlinNoise2D

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 136 · function

```
float FNoiseParameter::PerlinNoise2D(float X,float Y) const
```

AST · строки 136–159

```
138 Объявляет — int32 TruncX = FMath::TruncToInt(X), TruncY = FMath::TruncToInt(Y), IntX = TruncX & 255, IntY = TruncY & 255;
142 Объявляет — float FracX = X - TruncX, FracY = Y - TruncY;
145 Объявляет — float U = Fade(FracX), V = Fade(FracY);
148 Объявляет — int32 A = Permutations[IntX] + IntY, AA = Permutations[A & 255], AB = Permutations[(A + 1) & 255], B = Permutations[(IntX + 1) & 255] + IntY, BA = Permutations[B & 255], BB = Permutations[(B + 1) & 255];
155 Возвращает FMath::Lerp(FMath::Lerp(Grad(Permutations[AA], FracX, FracY), Grad(Permutations[BA], FracX - 1, FracY), U), FMath::Lerp(Grad(Permutations[AB], FracX, FracY - 1), Grad(Permutations[BB], FracX - 1, FracY - 1), U), V)
```

<a id="sym-1049777"></a>

## LowPassFilter

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 169 · function

```
void LowPassFilter(int32 X1,int32 Y1,int32 X2,int32 Y2,FLandscapeBrushData & BrushInfo,TArray<DataType> & Data,const float DetailScale,const float ApplyRatio=1.0f)
```

AST · строки 169–278

```
171 Ветка препроцессора — #if WITH_KISSFFT
173   Объявляет — int32 FFTWidth = X2 - X1 - 1;
174   Объявляет — int32 FFTHeight = Y2 - Y1 - 1;
176   Если (FFTWidth <= 1 && FFTHeight <= 1)
179     Завершает вызов без значения
182   Объявляет — const int32 NDims = 2;
183   Объявляет — const int32 Dims[NDims] = { FFTHeight, FFTWidth };
184   Объявляет — kiss_fftnd_cfg stf = kiss_fftnd_alloc(Dims, NDims, 0, NULL, NULL), sti = kiss_fftnd_alloc(Dims, NDims, 1, NULL, NULL);
187   Объявляет — kiss_fft_cpx *buf = (kiss_fft_cpx *)KISS_FFT_MALLOC(sizeof(kiss_fft_cpx) * Dims[0] * Dims[1]);
188   Объявляет — kiss_fft_cpx *out = (kiss_fft_cpx *)KISS_FFT_MALLOC(sizeof(kiss_fft_cpx) * Dims[0] * Dims[1]);
190   Цикл — for (int32 Y = Y1 + 1; Y <= Y2 - 1; Y++)
192     Объявляет — const typename TArray<DataType>::ElementType* DataScanline = Data.GetData() + (Y - Y1) * (X2 - X1 + 1) + (0 - X1);
193     Объявляет — kiss_fft_cpx* BufScanline = buf + (Y - (Y1 + 1)) * Dims[1] + (0 - (X1 + 1));
195     Цикл — for (int32 X = X1 + 1; X <= X2 - 1; X++)
197       Записывает в BufScanline[X].r значение DataScanline[X]
198       Записывает в BufScanline[X].i значение 0
203   Вызывает kiss_fftnd(stf, buf, out)
205   Объявляет — int32 CenterPos[2] = { Dims[0] >> 1, Dims[1] >> 1 };
206   Цикл — for (int32 Y = 0; Y < Dims[0]; Y++)
208     Объявляет — float DistFromCenter;
209     Цикл — for (int32 X = 0; X < Dims[1]; X++)
211       Если (Y < CenterPos[0])
213         Если (X < CenterPos[1])
216           Записывает в DistFromCenter значение static_cast<float>(X*X + Y*Y)
218         Иначе
221           Записывает в DistFromCenter значение static_cast<float>((X - Dims[1])*(X - Dims[1]) + Y*Y)
224       Иначе
226         Если (X < CenterPos[1])
229           Записывает в DistFromCenter значение static_cast<float>(X*X + (Y - Dims[0])*(Y - Dims[0]))
231         Иначе
234           Записывает в DistFromCenter значение static_cast<float>((X - Dims[1])*(X - Dims[1]) + (Y - Dims[0])*(Y - Dims[0]))
238       Объявляет — float Ratio = 1.0f - DetailScale;
239       Объявляет — float Dist = FMath::Min<float>((Dims[0] * Ratio)*(Dims[0] * Ratio), (Dims[1] * Ratio)*(Dims[1] * Ratio));
240       Объявляет — float Filter = 1.0f / (1.0f + DistFromCenter / Dist);
241       Вызывает CA_SUPPRESS(6385)
242       Обновляет out[X + Y*Dims[1]].r операцией *= с Filter
243       Обновляет out[X + Y*Dims[1]].i операцией *= с Filter
248   Вызывает kiss_fftnd(sti, out, buf)
250   Объявляет — const float Scale = static_cast<float>(Dims[0] * Dims[1]);
251   Объявляет — const int32 BrushX1 = FMath::Max<int32>(BrushInfo.GetBounds().Min.X, X1 + 1);
252   Объявляет — const int32 BrushY1 = FMath::Max<int32>(BrushInfo.GetBounds().Min.Y, Y1 + 1);
253   Объявляет — const int32 BrushX2 = FMath::Min<int32>(BrushInfo.GetBounds().Max.X, X2);
254   Объявляет — const int32 BrushY2 = FMath::Min<int32>(BrushInfo.GetBounds().Max.Y, Y2);
255   Цикл — for (int32 Y = BrushY1; Y < BrushY2; Y++)
257     Объявляет — const float* BrushScanline = BrushInfo.GetDataPtr(FIntPoint(0, Y));
258     Объявляет — typename TArray<DataType>::ElementType* DataScanline = Data.GetData() + (Y - Y1) * (X2 - X1 + 1) + (0 - X1);
259     Объявляет — const kiss_fft_cpx* BufScanline = buf + (Y - (Y1 + 1)) * Dims[1] + (0 - (X1 + 1));
261     Цикл — for (int32 X = BrushX1; X < BrushX2; X++)
263       Объявляет — const float BrushValue = BrushScanline[X];
265       Если (BrushValue > 0.0f)
267         Записывает в DataScanline[X] значение static_cast<DataType>(FMath::Lerp(static_cast<float>(DataScanline[X]), BufScanline[X].r / Scale, BrushValue * ApplyRatio))
273   Вызывает KISS_FFT_FREE(stf)
274   Вызывает KISS_FFT_FREE(sti)
275   Вызывает KISS_FFT_FREE(buf)
276   Вызывает KISS_FFT_FREE(out)
```

<a id="sym-1049778"></a>

## TLandscapeEditCache::TLandscapeEditCache

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 295 · function

```
TLandscapeEditCache::TLandscapeEditCache(ULandscapeInfo * InLandscapeInfo,ULandscapeLayerInfoObject * InLayerInfo)
```

AST · строки 295–301

```
296 Инициализирует — : DataAccess(InLandscapeInfo, InLayerInfo) , LayerInfo(InLayerInfo) , LandscapeInfo(InLandscapeInfo)
300 Вызывает check(LandscapeInfo != nullptr)
```

<a id="sym-1049779"></a>

## TLandscapeEditCache::CacheData

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 310 · function

```
bool TLandscapeEditCache::CacheData(int32 X1,int32 Y1,int32 X2,int32 Y2,bool bCacheOriginalData=false)
```

AST · строки 310–416

```
312 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TLandscapeEditCache_CacheData)
314 Если (!bIsValid)
316   Если (Accessor::bUseInterp)
319     Объявляет — int32 ValidX1 = X1;
320     Объявляет — int32 ValidY1 = Y1;
321     Объявляет — int32 ValidX2 = X2;
322     Объявляет — int32 ValidY2 = Y2;
323     Вызывает DataAccess.GetData(ValidX1, ValidY1, ValidX2, ValidY2, CachedData)
325     Если (ValidX1 > ValidX2 || ValidY1 > ValidY2)
329       Вызывает CachedData.Reset()
330       Записывает в bIsValid значение false
331       Возвращает false
334   Иначе
336     Вызывает DataAccess.GetDataFast(X1, Y1, X2, Y2, CachedData)
338   Записывает в CachedX1 значение X1
339   Записывает в CachedY1 значение Y1
340   Записывает в CachedX2 значение X2
341   Записывает в CachedY2 значение Y2
344   Вызывает VisualizeLandscapeRegion(CachedX1, CachedY1, CachedX2, CachedY2, FColor::Red, FString::Printf(TEXT("Cache Data (X1:%i, Y1:%i, X2:%i, Y2:%i)"), CachedX1, CachedY1, CachedX2, CachedY2))
346   Если (bCacheOriginalData)
348     Записывает в OriginalData значение CachedData
350   Записывает в bIsValid значение true
352 Иначе
354   Объявляет — auto ExtendCache = [this, bCacheOriginalData](const int32 InX1, const int32 InY1, const int32 InX2, const int32 InY2) { if (Accessor::bUseInterp) { // GetData alters its args, so make temp copies to avoid screwing things up : int32 ValidX1 = InX1; int32 ValidY1 = InY1; int32 ValidX2 = InX2; int32 ValidY2 = InY2; DataAccess.GetData(ValidX1, ValidY1, ValidX2, ValidY2, CachedData); } else { DataAccess.GetDataFast(InX1, InY1, InX2, InY2, CachedData); } if (bCacheOriginalData) { CacheOriginalData(InX1, InY1, InX2, InY2); // Drop a visual log to indicate the area covered by this cache region extension : VisualizeLandscapeRegion(InX1, InY1, InX2, InY2, FColor::Purple, FString::Printf(TEXT("Cache Original Data (X1:%i, Y1:%i, X2:%i, Y2:%i)"), InX1, InY1, InX2, InY2), /*InZOffset = */10.0); } };
379   Объявляет — bool bCacheExtended = false;
380   Если (X1 < CachedX1)
382     Вызывает ExtendCache(X1, CachedY1, CachedX1 - 1, CachedY2)
383     Записывает в CachedX1 значение X1
384     Записывает в bCacheExtended значение true
387   Если (X2 > CachedX2)
389     Вызывает ExtendCache(CachedX2 + 1, CachedY1, X2, CachedY2)
390     Записывает в CachedX2 значение X2
391     Записывает в bCacheExtended значение true
394   Если (Y1 < CachedY1)
396     Вызывает ExtendCache(CachedX1, Y1, CachedX2, CachedY1 - 1)
397     Записывает в CachedY1 значение Y1
398     Записывает в bCacheExtended значение true
401   Если (Y2 > CachedY2)
403     Вызывает ExtendCache(CachedX1, CachedY2 + 1, CachedX2, Y2)
404     Записывает в CachedY2 значение Y2
405     Записывает в bCacheExtended значение true
408   Если (bCacheExtended)
411     Вызывает VisualizeLandscapeRegion(CachedX1, CachedY1, CachedX2, CachedY2, FColor::Red, FString::Printf(TEXT("Cache Data (X1:%i, Y1:%i, X2:%i, Y2:%i)"), CachedX1, CachedY1, CachedX2, CachedY2))
415 Возвращает true
```

<a id="sym-1049780"></a>

## TLandscapeEditCache::CacheData::__anon00c95a460102

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 355 · function

```
TLandscapeEditCache::CacheData::__anon00c95a460102(const int32 InX1, const int32 InY1, const int32 InX2, const int32 InY2)
```

Лямбда AST · строки 355–376

```
354 Захват лямбды — [this, bCacheOriginalData]
356 Если (Accessor::bUseInterp)
359   Объявляет — int32 ValidX1 = InX1;
360   Объявляет — int32 ValidY1 = InY1;
361   Объявляет — int32 ValidX2 = InX2;
362   Объявляет — int32 ValidY2 = InY2;
363   Вызывает DataAccess.GetData(ValidX1, ValidY1, ValidX2, ValidY2, CachedData)
365 Иначе
367   Вызывает DataAccess.GetDataFast(InX1, InY1, InX2, InY2, CachedData)
370 Если (bCacheOriginalData)
372   Вызывает CacheOriginalData(InX1, InY1, InX2, InY2)
374   Вызывает VisualizeLandscapeRegion(InX1, InY1, InX2, InY2, FColor::Purple, FString::Printf(TEXT("Cache Original Data (X1:%i, Y1:%i, X2:%i, Y2:%i)"), InX1, InY1, InX2, InY2), /*InZOffset = */10.0)
```

<a id="sym-1049781"></a>

## TLandscapeEditCache::CacheDataDirect

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 420 · function

```
void TLandscapeEditCache::CacheDataDirect(FIntRect NewDataRect,FIntRect RequestedRect,FIntRect LandscapeExtent,TConstArrayView<AccessorType> Data)
```

AST · строки 420–475

```
422 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TLandscapeEditCache_CacheDataDirect)
423 Вызывает check(!NewDataRect.IsEmpty())
424 Вызывает check(Data.Num() >= NewDataRect.Area())
425 Вызывает check(LandscapeExtent.Contains(NewDataRect))
426 Вызывает check(RequestedRect.Contains(NewDataRect))
429 Объявляет — FIntRect AllowedCacheExtent = LandscapeExtent;
430 Вызывает AllowedCacheExtent.InflateRect(1)
432 Объявляет — FIntRect OldCachedRect(CachedX1, CachedY1, CachedX2 + 1, CachedY2 + 1);
434 Объявляет — FIntRect NewCachedRect = RequestedRect;
435 Вызывает NewCachedRect.Clip(AllowedCacheExtent)
436 Вызывает check(NewCachedRect.Contains(NewDataRect))
441 Объявляет — auto ClampToLandscape = [&LandscapeExtent](FInt32Point Point) -> FInt32Point { return { FMath::Clamp(Point.X, LandscapeExtent.Min.X, LandscapeExtent.Max.X - 1), FMath::Clamp(Point.Y, LandscapeExtent.Min.Y, LandscapeExtent.Max.Y - 1) }; };
447 Объявляет — int32 Stride = NewDataRect.Max.X - NewDataRect.Min.X;
448 Вызывает CachedData.Reserve(NewCachedRect.Area())
449 Цикл — for (int32 Y = NewCachedRect.Min.Y; Y < NewCachedRect.Max.Y; ++Y)
451   Цикл — for (int32 X = NewCachedRect.Min.X; X < NewCachedRect.Max.X; ++X)
453     Объявляет — FIntPoint Coord(X, Y);
454     Если (!bIsValid || !OldCachedRect.Contains(Coord))
456       Объявляет — FIntPoint Clamped = ClampToLandscape(Coord);
457       Объявляет — FIntPoint BufferRelative = Clamped - NewDataRect.Min;
458       Объявляет — int32 Idx = BufferRelative.Y * Stride + BufferRelative.X;
459       Вызывает CachedData.Add(Coord, Data[Idx])
464 Записывает в bIsValid значение true
466 Записывает в CachedX1 значение NewCachedRect.Min.X
467 Записывает в CachedY1 значение NewCachedRect.Min.Y
468 Записывает в CachedX2 значение NewCachedRect.Max.X - 1
469 Записывает в CachedY2 значение NewCachedRect.Max.Y - 1
471 Вызывает ensure(CachedData.Contains({ CachedX1 , CachedY1 }))
472 Вызывает ensure(CachedData.Contains({ CachedX1 , CachedY2 }))
473 Вызывает ensure(CachedData.Contains({ CachedX2 , CachedY1 }))
474 Вызывает ensure(CachedData.Contains({ CachedX2 , CachedY2 }))
```

<a id="sym-1049782"></a>

## TLandscapeEditCache::CacheDataDirect::__anon00c95a460202

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 442 · function

```
FInt32Point TLandscapeEditCache::CacheDataDirect::__anon00c95a460202(FInt32Point Point)
```

Лямбда AST · строки 442–445

```
441 Захват лямбды — [&LandscapeExtent]
443 Возвращает { FMath::Clamp(Point.X, LandscapeExtent.Min.X, LandscapeExtent.Max.X - 1), FMath::Clamp(Point.Y, LandscapeExtent.Min.Y, LandscapeExtent.Max.Y - 1) }
```

<a id="sym-1049783"></a>

## TLandscapeEditCache::GetValueRef

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 477 · function

```
AccessorType * TLandscapeEditCache::GetValueRef(int32 LandscapeX,int32 LandscapeY)
```

AST · строки 477–480

```
479 Возвращает CachedData.Find(FIntPoint(LandscapeX, LandscapeY))
```

<a id="sym-1049784"></a>

## TLandscapeEditCache::GetValue

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 482 · function

```
float TLandscapeEditCache::GetValue(float LandscapeX,float LandscapeY)
```

AST · строки 482–501

```
484 Объявляет — int32 X = FMath::FloorToInt(LandscapeX);
485 Объявляет — int32 Y = FMath::FloorToInt(LandscapeY);
486 Объявляет — AccessorType* P00 = CachedData.Find(FIntPoint(X, Y));
487 Объявляет — AccessorType* P10 = CachedData.Find(FIntPoint(X + 1, Y));
488 Объявляет — AccessorType* P01 = CachedData.Find(FIntPoint(X, Y + 1));
489 Объявляет — AccessorType* P11 = CachedData.Find(FIntPoint(X + 1, Y + 1));
492 Объявляет — float V00 = P00 ? *P00 : (P10 ? *P10 : (P01 ? *P01 : (P11 ? *P11 : 0.0f)));
493 Объявляет — float V10 = P10 ? *P10 : (P00 ? *P00 : (P11 ? *P11 : (P01 ? *P01 : 0.0f)));
494 Объявляет — float V01 = P01 ? *P01 : (P00 ? *P00 : (P11 ? *P11 : (P10 ? *P10 : 0.0f)));
495 Объявляет — float V11 = P11 ? *P11 : (P10 ? *P10 : (P01 ? *P01 : (P00 ? *P00 : 0.0f)));
497 Возвращает FMath::Lerp( FMath::Lerp(V00, V10, LandscapeX - X), FMath::Lerp(V01, V11, LandscapeX - X), LandscapeY - Y)
```

<a id="sym-1049785"></a>

## TLandscapeEditCache::GetNormal

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 503 · function

```
FVector TLandscapeEditCache::GetNormal(int32 X,int32 Y)
```

AST · строки 503–524

```
505 Объявляет — AccessorType* P00 = CachedData.Find(FIntPoint(X, Y));
506 Объявляет — AccessorType* P10 = CachedData.Find(FIntPoint(X + 1, Y));
507 Объявляет — AccessorType* P01 = CachedData.Find(FIntPoint(X, Y + 1));
508 Объявляет — AccessorType* P11 = CachedData.Find(FIntPoint(X + 1, Y + 1));
511 Объявляет — float V00 = P00 ? *P00 : (P10 ? *P10 : (P01 ? *P01 : (P11 ? *P11 : 0.0f)));
512 Объявляет — float V10 = P10 ? *P10 : (P00 ? *P00 : (P11 ? *P11 : (P01 ? *P01 : 0.0f)));
513 Объявляет — float V01 = P01 ? *P01 : (P00 ? *P00 : (P11 ? *P11 : (P10 ? *P10 : 0.0f)));
514 Объявляет — float V11 = P11 ? *P11 : (P10 ? *P10 : (P01 ? *P01 : (P00 ? *P00 : 0.0f)));
516 Объявляет — FVector Vert00 = FVector(0.0f, 0.0f, V00);
517 Объявляет — FVector Vert01 = FVector(0.0f, 1.0f, V01);
518 Объявляет — FVector Vert10 = FVector(1.0f, 0.0f, V10);
519 Объявляет — FVector Vert11 = FVector(1.0f, 1.0f, V11);
521 Объявляет — FVector FaceNormal1 = ((Vert00 - Vert10) ^ (Vert10 - Vert11)).GetSafeNormal();
522 Объявляет — FVector FaceNormal2 = ((Vert11 - Vert01) ^ (Vert01 - Vert00)).GetSafeNormal();
523 Возвращает (FaceNormal1 + FaceNormal2).GetSafeNormal()
```

<a id="sym-1049786"></a>

## TLandscapeEditCache::SetValue

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 526 · function

```
void TLandscapeEditCache::SetValue(int32 LandscapeX,int32 LandscapeY,AccessorType Value)
```

AST · строки 526–529

```
528 Вызывает CachedData.Add(FIntPoint(LandscapeX, LandscapeY), Forward<AccessorType>(Value))
```

<a id="sym-1049787"></a>

## TLandscapeEditCache::HasCachedData

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 531 · function

```
bool TLandscapeEditCache::HasCachedData(int32 X1,int32 Y1,int32 X2,int32 Y2) const
```

AST · строки 531–534

```
533 Возвращает (bIsValid && X1 >= CachedX1 && Y1 >= CachedY1 && X2 <= CachedX2 && Y2 <= CachedY2)
```

<a id="sym-1049788"></a>

## TLandscapeEditCache::GetDataAndCacheWithVisibilityOverride

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 538 · function

```
bool TLandscapeEditCache::GetDataAndCacheWithVisibilityOverride(int32 X1,int32 Y1,int32 X2,int32 Y2,TArray<AccessorType> & OutData,TBitArray<> LayerVisibility,ALandscape * Landscape)
```

AST · строки 538–605

```
541 Вызывает VisualizeLandscapeRegion(X1, Y1, X2, Y2, FColor::Blue, TEXT("CacheDataRequest"))
543 Если (!HasCachedData(X1, Y1, X2, Y2))
547   Объявляет — FIntRect NewCacheBounds(bIsValid ? FMath::Min(X1, CachedX1) : X1, bIsValid ? FMath::Min(Y1, CachedY1) : Y1, bIsValid ? FMath::Max(X2, CachedX2) : X2, bIsValid ? FMath::Max(Y2, CachedY2) : Y2);
550   Объявляет — const bool bIsHeightmap = std::is_same<AccessorType, uint16>::value;
551   Вызывает check(bIsHeightmap)
558   Объявляет — FIntRect DesiredCacheBounds;
559   Записывает в DesiredCacheBounds.Min.X значение (FMath::FloorToInt((float)NewCacheBounds.Min.X / LandscapeInfo->ComponentSizeQuads)) * LandscapeInfo->ComponentSizeQuads
560   Записывает в DesiredCacheBounds.Min.Y значение (FMath::FloorToInt((float)NewCacheBounds.Min.Y / LandscapeInfo->ComponentSizeQuads)) * LandscapeInfo->ComponentSizeQuads
561   Записывает в DesiredCacheBounds.Max.X значение (FMath::CeilToInt((float)NewCacheBounds.Max.X / LandscapeInfo->ComponentSizeQuads)) * LandscapeInfo->ComponentSizeQuads
562   Записывает в DesiredCacheBounds.Max.Y значение (FMath::CeilToInt((float)NewCacheBounds.Max.Y / LandscapeInfo->ComponentSizeQuads)) * LandscapeInfo->ComponentSizeQuads
564   Объявляет — FIntRect LandscapeExtent;
565   Объявляет — bool bRet = LandscapeInfo->GetLandscapeExtent(LandscapeExtent);
566   Если (!ensure(bRet))
569     Возвращает false
574   Объявляет — FIntRect EvaluateRect = DesiredCacheBounds;
578   Вызывает EvaluateRect.Clip(LandscapeExtent)
579   Обновляет EvaluateRect.Max операцией += с FInt32Point(1, 1)
581   Ветка препроцессора — #if 0
582     Вызывает UE_LOGF(LogLandscapeTools, Warning, "PartialRender - New ---- (fr%u)  Base [%d, %d]-[%d, %d]  s[%d, %d],   Padded [%d, %d]-[%d, %d] s[%d, %d],   Evaluate [%d, %d]-[%d, %d] s[%d, %d]", GFrameNumber, NewCacheBounds.Min.X, NewCacheBounds.Min.Y, NewCacheBounds.Max.X, NewCacheBounds.Max.Y, NewCacheBounds.Size().X, NewCacheBounds.Size().Y, DesiredCacheBounds.Min.X, DesiredCacheBounds.Min.Y, DesiredCacheBounds.Max.X, DesiredCacheBounds.Max.Y, DesiredCacheBounds.Size().X, DesiredCacheBounds.Size().Y, EvaluateRect.Min.X, EvaluateRect.Min.Y, EvaluateRect.Max.X, EvaluateRect.Max.Y, EvaluateRect.Size().X, EvaluateRect.Size().Y)
588   Объявляет — TArray<AccessorType> Results;
589   Вызывает Results.AddUninitialized(EvaluateRect.Area())
591   Записывает в bRet значение AccessorClass::GetSelectiveLayerData(Landscape, EvaluateRect, LayerVisibility, Results)
592   Вызывает ensure(bRet)
595   Объявляет — FIntRect DesiredCacheBoundsExcl = DesiredCacheBounds;
596   Обновляет DesiredCacheBoundsExcl.Max операцией += с FInt32Point(1, 1)
597   Объявляет — FIntRect LandscapeExtentExcl = LandscapeExtent;
598   Обновляет LandscapeExtentExcl.Max операцией += с FInt32Point(1, 1)
600   Вызывает CacheDataDirect(EvaluateRect, DesiredCacheBoundsExcl, LandscapeExtentExcl, Results)
602 Вызывает ensureMsgf(!bIsValid || HasCachedData(X1, Y1, X2, Y2), TEXT("Data failed to cache (X1:%i, Y1:%i, X2:%i, Y2:%i), (CachedX1:%i, CachedY1:%i, CachedX2:%i, CachedY2:%i)"), X1, Y1, X2, Y2, CachedX1, CachedY1, CachedX2, CachedY2)
603 Вызывает GetCachedData(X1, Y1, X2, Y2, OutData)
604 Возвращает true
```

<a id="sym-1049789"></a>

## TLandscapeEditCache::GetCachedData

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 608 · function

```
void TLandscapeEditCache::GetCachedData(int32 X1,int32 Y1,int32 X2,int32 Y2,TArray<AccessorType> & OutData)
```

AST · строки 608–628

```
610 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TLandscapeEditCache_GetCachedData)
612 Объявляет — const int32 XSize = (1 + X2 - X1);
613 Объявляет — const int32 YSize = (1 + Y2 - Y1);
614 Объявляет — const int32 NumSamples = XSize * YSize;
615 Вызывает OutData.Empty(NumSamples)
616 Вызывает OutData.AddUninitialized(NumSamples)
618 Цикл — for (int32 Y = Y1; Y <= Y2; Y++)
620   Объявляет — const int32 YOffset = (Y - Y1) * XSize;
621   Цикл — for (int32 X = X1; X <= X2; X++)
623     Объявляет — const int32 XYOffset = YOffset + (X - X1);
624     Объявляет — AccessorType* Ptr = GetValueRef(X, Y);
625     Записывает в OutData[XYOffset] значение Ptr ? *Ptr : (AccessorType)0
```

<a id="sym-1049790"></a>

## TLandscapeEditCache::SetCachedData

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 631 · function

```
void TLandscapeEditCache::SetCachedData(int32 X1,int32 Y1,int32 X2,int32 Y2,TArray<AccessorType> & Data,ELandscapeLayerPaintingRestriction PaintingRestriction=ELandscapeLayerPaintingRestriction::None,bool bUpdateData=true)
```

AST · строки 631–651

```
633 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TLandscapeEditCache_SetCachedData)
635 Вызывает checkSlow(Data.Num() == (1 + Y2 - Y1) * (1 + X2 - X1))
638 Цикл — for (int32 Y = Y1; Y <= Y2; Y++)
640   Цикл — for (int32 X = X1; X <= X2; X++)
642     Вызывает SetValue(X, Y, Data[(X - X1) + (Y - Y1)*(1 + X2 - X1)])
646 Если (bUpdateData)
649   Вызывает DataAccess.SetData(X1, Y1, X2, Y2, Data.GetData(), PaintingRestriction)
```

<a id="sym-1049791"></a>

## TLandscapeEditCache::GetOriginalData

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 655 · function

```
void TLandscapeEditCache::GetOriginalData(int32 X1,int32 Y1,int32 X2,int32 Y2,TArray<AccessorType> & OutOriginalData)
```

AST · строки 655–671

```
657 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TLandscapeEditCache_GetOriginalData)
659 Объявляет — int32 NumSamples = (1 + X2 - X1)*(1 + Y2 - Y1);
660 Вызывает OutOriginalData.Empty(NumSamples)
661 Вызывает OutOriginalData.AddUninitialized(NumSamples)
663 Цикл — for (int32 Y = Y1; Y <= Y2; Y++)
665   Цикл — for (int32 X = X1; X <= X2; X++)
667     Объявляет — AccessorType* Ptr = OriginalData.Find(FIntPoint(X, Y));
668     Записывает в OutOriginalData[(X - X1) + (Y - Y1) * (1 + X2 - X1)] значение Ptr ? *Ptr : (AccessorType)0
```

<a id="sym-1049792"></a>

## TLandscapeEditCache::Flush

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 673 · function

```
void TLandscapeEditCache::Flush()
```

AST · строки 673–677

```
675 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TLandscapeEditCache_Flush)
676 Вызывает DataAccess.Flush()
```

<a id="sym-1049793"></a>

## TLandscapeEditCache::CacheOriginalData

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 681 · function

```
void TLandscapeEditCache::CacheOriginalData(int32 X1,int32 Y1,int32 X2,int32 Y2)
```

AST · строки 681–696

```
683 Цикл — for (int32 Y = Y1; Y <= Y2; Y++)
685   Цикл — for (int32 X = X1; X <= X2; X++)
687     Объявляет — FIntPoint Key = FIntPoint(X, Y);
688     Объявляет — AccessorType* Ptr = CachedData.Find(Key);
689     Если (Ptr)
691       Вызывает check(OriginalData.Find(Key) == NULL)
692       Вызывает OriginalData.Add(Key, *Ptr)
```

<a id="sym-1049794"></a>

## TLandscapeEditCache::VisualizeLandscapeRegion

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 699 · function

```
void TLandscapeEditCache::VisualizeLandscapeRegion(int32 InX1,int32 InY1,int32 InX2,int32 InY2,const FColor & InColor,const FString & InDescription,double InZOffset=0.0f)
```

AST · строки 699–713

```
701 Вызывает check(LandscapeInfo != nullptr)
702 Объявляет — ALandscapeProxy* LandscapeProxy = LandscapeInfo->GetLandscapeProxy();
703 Вызывает check(LandscapeProxy != nullptr)
704 Объявляет — const FTransform& LandscapeTransform = LandscapeProxy->GetTransform();
705 Объявляет — static constexpr double BaseZOffset = 10.0;
706 Объявляет — FVector ZOffset(0.0, 0.0, BaseZOffset + InZOffset);
708 Обновляет ZOffset операцией /= с LandscapeTransform.GetScale3D()
709 Объявляет — FTransform WorldTransformForVisLog = FTransform(ZOffset) * LandscapeTransform;
711 Вызывает UE_VLOG_OBOX(LandscapeProxy, LogLandscapeTools, Log, FBox(FVector(InX1, InY1, 0.0) - FVector(0.5, 0.5, 0.0), FVector(InX2, InY2, 0.0) + FVector(0.5, 0.5, 0.0)), WorldTransformForVisLog.ToMatrixWithScale(), InColor, TEXT("%s"), *InDescription)
```

<a id="sym-1049795"></a>

## FHeightmapAccessorTool::FHeightmapAccessorTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 732 · function

```
FHeightmapAccessorTool::FHeightmapAccessorTool(ULandscapeInfo * InLandscapeInfo,ULandscapeLayerInfoObject * InLayerInfo=nullptr)
```

AST · строки 732–737

```
733 Инициализирует — : FHeightmapAccessor<bInUseInterp>(InLandscapeInfo, InLayerInfo)
736 Вызывает check(InLayerInfo == nullptr)
```

<a id="sym-1049796"></a>

## FLandscapeHeightCache::ClampValue

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 742 · function

```
uint16 FLandscapeHeightCache::ClampValue(int32 Value)
```

AST · строки 742–742

```
742 Возвращает static_cast<uint16>(FMath::Clamp(Value, 0, LandscapeDataAccess::MaxValue))
```

<a id="sym-1049797"></a>

## FLandscapeHeightCache::FLandscapeHeightCache

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 744 · function

```
FLandscapeHeightCache::FLandscapeHeightCache(ULandscapeInfo * InLandscapeInfo,ULandscapeLayerInfoObject * InLayerInfo=nullptr)
```

AST · строки 744–749

```
745 Инициализирует — : TLandscapeEditCache<FHeightmapAccessorTool</*bInUseInterp = */true>, uint16>(InLandscapeInfo, /*InLayerInfo = */nullptr)
748 Вызывает check(InLayerInfo == nullptr)
```

<a id="sym-1049798"></a>

## TAlphamapAccessorTool::TAlphamapAccessorTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 755 · function

```
TAlphamapAccessorTool::TAlphamapAccessorTool(ULandscapeInfo * InLandscapeInfo,ULandscapeLayerInfoObject * InLayerInfo)
```

AST · строки 755–757

```
756 Инициализирует — : TAlphamapAccessor<bInUseInterp>(InLandscapeInfo, InLayerInfo)
757 Пустое тело функции.
```

<a id="sym-1049799"></a>

## FLandscapeAlphaCache::ClampValue

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 762 · function

```
uint8 FLandscapeAlphaCache::ClampValue(int32 Value)
```

AST · строки 762–762

```
762 Возвращает static_cast<uint8>(FMath::Clamp(Value, 0, 255))
```

<a id="sym-1049800"></a>

## FLandscapeAlphaCache::FLandscapeAlphaCache

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 764 · function

```
FLandscapeAlphaCache::FLandscapeAlphaCache(ULandscapeInfo * InLandscapeInfo,ULandscapeLayerInfoObject * InLayerInfo)
```

AST · строки 764–767

```
765 Инициализирует — : TLandscapeEditCache<TAlphamapAccessorTool</*bInUseInterp = */true>, uint8>(InLandscapeInfo, InLayerInfo)
766 Пустое тело функции.
```

<a id="sym-1049801"></a>

## FLandscapeVisCache::ClampValue

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 772 · function

```
uint8 FLandscapeVisCache::ClampValue(int32 Value)
```

AST · строки 772–772

```
772 Возвращает static_cast<uint8>(FMath::Clamp(Value, 0, 255))
```

<a id="sym-1049802"></a>

## FLandscapeVisCache::FLandscapeVisCache

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 774 · function

```
FLandscapeVisCache::FLandscapeVisCache(ULandscapeInfo * InLandscapeInfo)
```

AST · строки 774–777

```
775 Инициализирует — : TLandscapeEditCache<TAlphamapAccessorTool</*bInUseInterp = */false>, uint8>(InLandscapeInfo, ALandscapeProxy::VisibilityLayer)
776 Пустое тело функции.
```

<a id="sym-1049803"></a>

## FLandscapeEditLayerStackDataCache::FLandscapeEditLayerStackDataCache

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 786 · function

```
FLandscapeEditLayerStackDataCache::FLandscapeEditLayerStackDataCache(ULandscapeInfo * InLandscapeInfo,ToolTarget::CacheClass & Cache)
```

AST · строки 786–797

```
787 Инициализирует — : LandscapeInfo(InLandscapeInfo) , Landscape(nullptr) , EditingLayerGuid() , EditingLayerIndex(MAX_uint8) , bIsInitialized(false) , bCombinedLayerOperation(false) , bTargetIsHeightmap(ToolTarget::TargetType == ELandscapeToolTargetType::Heightmap) , CacheUpToEditingLayer(Cache) , CacheBottomLayers(InLandscapeInfo, Cache.LayerInfo)
796 Пустое тело функции.
```

<a id="sym-1049804"></a>

## FLandscapeEditLayerStackDataCache::SetCacheEditingLayer

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 799 · function

```
void FLandscapeEditLayerStackDataCache::SetCacheEditingLayer(const FGuid & InEditLayerGUID)
```

AST · строки 799–804

```
801 Вызывает CacheUpToEditingLayer.DataAccess.SetEditLayer(InEditLayerGUID)
802 Вызывает CacheBottomLayers.DataAccess.SetEditLayer(InEditLayerGUID)
803 Записывает в EditingLayerGuid значение InEditLayerGUID
```

<a id="sym-1049805"></a>

## FLandscapeEditLayerStackDataCache::Initialize

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 806 · function

```
void FLandscapeEditLayerStackDataCache::Initialize(bool bInCombinedLayerOperation)
```

AST · строки 806–829

```
808 Вызывает check(EditingLayerGuid.IsSet())
809 Если (!bIsInitialized)
811   Записывает в Landscape значение LandscapeInfo ? LandscapeInfo->LandscapeActor.Get() : nullptr
812   Записывает в bCombinedLayerOperation значение Landscape && bInCombinedLayerOperation && bTargetIsHeightmap
813   Если (bCombinedLayerOperation)
815     Объявляет — int32 I = 0;
816     Перебор — for (const ULandscapeEditLayerBase* EditLayer : Landscape->GetEditLayersConst())
818       Вызывает BackupLayerVisibility.Add(EditLayer->IsVisible())
819       Если (EditLayer->GetGuid() == EditingLayerGuid.GetValue())
821         Записывает в EditingLayerIndex значение I
823       Операция — ++I
825     Вызывает check(Landscape->GetEditLayersConst().IsValidIndex(EditingLayerIndex))
827   Записывает в bIsInitialized значение true
```

<a id="sym-1049806"></a>

## FLandscapeEditLayerStackDataCache::Read

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 833 · function

```
bool FLandscapeEditLayerStackDataCache::Read(int32 X1,int32 Y1,int32 X2,int32 Y2,TArray<typename ToolTarget::CacheClass::DataType> & Data)
```

AST · строки 833–874

```
835 Вызывает check(bIsInitialized)
836 Если (bCombinedLayerOperation)
838   Объявляет — TBitArray<> NewLayerVisibility;
839   Объявляет — int32 I = 0;
840   Перебор — for (const ULandscapeEditLayerBase* EditLayer : Landscape->GetEditLayersConst())
842     Вызывает NewLayerVisibility.Add((I > EditingLayerIndex) ? false : EditLayer->IsVisible())
843     Операция — ++I
847   Объявляет — FGuid PreviousLayerGUID = EditingLayerGuid.GetValue();
848   Вызывает SetCacheEditingLayer(FGuid())
850   Объявляет — bool bSuccess = CacheUpToEditingLayer.GetDataAndCacheWithVisibilityOverride(X1, Y1, X2, Y2, Data, NewLayerVisibility, Landscape);
851   Если (bSuccess)
854     Записывает в NewLayerVisibility[EditingLayerIndex] значение false
856     Записывает в bSuccess значение CacheBottomLayers.GetDataAndCacheWithVisibilityOverride(X1, Y1, X2, Y2, BottomLayersData, NewLayerVisibility, Landscape)
860   Вызывает SetCacheEditingLayer(PreviousLayerGUID)
861   Вызывает check(PreviousLayerGUID == CacheUpToEditingLayer.DataAccess.GetEditLayer())
863   Возвращает bSuccess
865 Иначе
867   Если (!CacheUpToEditingLayer.CacheData(X1, Y1, X2, Y2))
869     Возвращает false
871   Вызывает CacheUpToEditingLayer.GetCachedData(X1, Y1, X2, Y2, Data)
872   Возвращает true
```

<a id="sym-1049807"></a>

## FLandscapeEditLayerStackDataCache::Write

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 876 · function

```
void FLandscapeEditLayerStackDataCache::Write(int32 X1,int32 Y1,int32 X2,int32 Y2,TArray<typename ToolTarget::CacheClass::DataType> & Data,ELandscapeLayerPaintingRestriction PaintingRestriction=ELandscapeLayerPaintingRestriction::None)
```

AST · строки 876–911

```
878 Вызывает check(bIsInitialized)
879 Если (bCombinedLayerOperation)
881   Объявляет — const ULandscapeEditLayerBase* EditLayer = Landscape->GetEditLayerConst(EditingLayerIndex);
882   Вызывает check(EditLayer != nullptr)
883   Вызывает check(bTargetIsHeightmap)
884   Объявляет — const float Alpha = EditLayer->GetAlphaForTargetType(ELandscapeToolTargetType::Heightmap);
885   Объявляет — const float InverseAlpha = (Alpha != 0.f) ? 1.f / Alpha : 1.f;
886   Объявляет — TArray<typename ToolTarget::CacheClass::DataType> DataContribution;
887   Вызывает DataContribution.Empty(Data.Num())
888   Вызывает DataContribution.AddUninitialized(Data.Num())
889   Вызывает check(Data.Num() == BottomLayersData.Num())
890   Цикл — for (int i = 0; i < Data.Num(); ++i)
892     Объявляет — float Contribution = (LandscapeDataAccess::GetLocalHeight(Data[i]) - LandscapeDataAccess::GetLocalHeight(BottomLayersData[i])) * InverseAlpha;
893     Записывает в DataContribution[i] значение static_cast<typename ToolTarget::CacheClass::DataType>(LandscapeDataAccess::GetTexHeight(Contribution))
896   Объявляет — FGuid CacheAccessorLayerGuid = CacheUpToEditingLayer.DataAccess.GetEditLayer();
897   Вызывает checkf(EditingLayerGuid.GetValue() == CacheAccessorLayerGuid, TEXT("Editing Layer has changed between Initialize and Write. Was: %s (%s). Is now: %s (%s)"), Landscape->GetEditLayerConst(*EditingLayerGuid) ? *(Landscape->GetEditLayerConst(*EditingLayerGuid)->GetName().ToString()) : TEXT("<unknown>"), *EditingLayerGuid->ToString(), Landscape->GetEditLayerConst(CacheAccessorLayerGuid) ? *(Landscape->GetEditLayerConst(CacheAccessorLayerGuid)->GetName().ToString()) : TEXT("<unknown>"), *CacheAccessorLayerGuid.ToString())
901   Вызывает CacheUpToEditingLayer.SetCachedData(X1, Y1, X2, Y2, Data, PaintingRestriction, false)
903   Вызывает CacheUpToEditingLayer.DataAccess.SetData(X1, Y1, X2, Y2, DataContribution.GetData(), PaintingRestriction)
904   Вызывает CacheUpToEditingLayer.DataAccess.Flush()
906 Иначе
908   Вызывает CacheUpToEditingLayer.SetCachedData(X1, Y1, X2, Y2, Data, PaintingRestriction)
909   Вызывает CacheUpToEditingLayer.Flush()
```

<a id="sym-1049808"></a>

## FFullWeightmapAccessor::FFullWeightmapAccessor

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 935 · function

```
FFullWeightmapAccessor::FFullWeightmapAccessor(ULandscapeInfo * InLandscapeInfo,ULandscapeLayerInfoObject * InLayerInfo)
```

AST · строки 935–940

```
936 Инициализирует — : LandscapeInfo(InLandscapeInfo) , LandscapeEdit(InLandscapeInfo)
938 Пустое тело функции.
```

<a id="sym-1049809"></a>

## FFullWeightmapAccessor::SetEditLayer

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 942 · function

```
void FFullWeightmapAccessor::SetEditLayer(const FGuid & InEditLayerGUID)
```

Передаёт управление LandscapeEdit.SetEditLayer с аргументами InEditLayerGUID. Сам вызов записан как отдельная инструкция.

AST · строки 942–945

```
944 Вызывает LandscapeEdit.SetEditLayer(InEditLayerGUID)
```

<a id="sym-1049810"></a>

## FFullWeightmapAccessor::GetEditLayer

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 947 · function

```
FGuid FFullWeightmapAccessor::GetEditLayer() const
```

Возвращает результат LandscapeEdit.GetEditLayer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 947–950

```
949 Возвращает LandscapeEdit.GetEditLayer()
```

<a id="sym-1049811"></a>

## FFullWeightmapAccessor::GetData

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 952 · function

```
void FFullWeightmapAccessor::GetData(int32 & X1,int32 & Y1,int32 & X2,int32 & Y2,TMap<FIntPoint,TArray<uint8>> & Data)
```

AST · строки 952–956

```
955 Вызывает check(false && TEXT("Do not support interpolation for FullWeightmapAccessor for now"))
```

<a id="sym-1049812"></a>

## FFullWeightmapAccessor::GetDataFast

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 958 · function

```
void FFullWeightmapAccessor::GetDataFast(int32 X1,int32 Y1,int32 X2,int32 Y2,TMap<FIntPoint,TArray<uint8>> & Data)
```

AST · строки 958–962

```
960 Вызывает DirtyLayerInfos.Empty()
961 Вызывает LandscapeEdit.GetWeightDataFast(NULL, X1, Y1, X2, Y2, Data)
```

<a id="sym-1049813"></a>

## FFullWeightmapAccessor::SetData

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 964 · function

```
void FFullWeightmapAccessor::SetData(int32 X1,int32 Y1,int32 X2,int32 Y2,const uint8 * Data,ELandscapeLayerPaintingRestriction PaintingRestriction)
```

AST · строки 964–972

```
966 Объявляет — TSet<ULandscapeComponent*> Components;
967 Если (LandscapeEdit.GetComponentsInRegion(X1, Y1, X2, Y2, &Components))
969   Вызывает LandscapeEdit.SetAlphaData(DirtyLayerInfos, X1, Y1, X2, Y2, Data, /*Stride = */0, PaintingRestriction)
971 Вызывает DirtyLayerInfos.Empty()
```

<a id="sym-1049814"></a>

## FFullWeightmapAccessor::Flush

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 974 · function

```
void FFullWeightmapAccessor::Flush()
```

Передаёт управление LandscapeEdit.Flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 974–977

```
976 Вызывает LandscapeEdit.Flush()
```

<a id="sym-1049815"></a>

## FLandscapeFullWeightCache::FLandscapeFullWeightCache

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 989 · function

```
FLandscapeFullWeightCache::FLandscapeFullWeightCache(ULandscapeInfo * InLandscapeInfo)
```

AST · строки 989–992

```
990 Инициализирует — : TLandscapeEditCache<FFullWeightmapAccessor</*bInUseInterp = */false>, TArray<uint8>>(InLandscapeInfo, /*InLayerInfo = */ nullptr)
991 Пустое тело функции.
```

<a id="sym-1049816"></a>

## FLandscapeFullWeightCache::GetCachedData

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 995 · function

```
void FLandscapeFullWeightCache::GetCachedData(int32 X1,int32 Y1,int32 X2,int32 Y2,TArray<uint8> & OutData,int32 ArraySize)
```

AST · строки 995–1030

```
997 Если (ArraySize == 0)
999   Вызывает OutData.Empty()
1000   Завершает вызов без значения
1003 Объявляет — const int32 XSize = (1 + X2 - X1);
1004 Объявляет — const int32 YSize = (1 + Y2 - Y1);
1005 Объявляет — const int32 Stride = XSize * ArraySize;
1006 Объявляет — int32 NumSamples = XSize * YSize * ArraySize;
1007 Вызывает OutData.Empty(NumSamples)
1008 Вызывает OutData.AddUninitialized(NumSamples)
1010 Цикл — for (int32 Y = Y1; Y <= Y2; Y++)
1012   Объявляет — const int32 YOffset = (Y - Y1) * Stride;
1013   Цикл — for (int32 X = X1; X <= X2; X++)
1015     Объявляет — const int32 XYOffset = YOffset + (X - X1) * ArraySize;
1016     Объявляет — TArray<uint8>* Ptr = GetValueRef(X, Y);
1017     Если (Ptr)
1019       Цикл — for (int32 Z = 0; Z < ArraySize; Z++)
1021         Записывает в OutData[XYOffset + Z] значение (*Ptr)[Z]
1024     Иначе
1026       Вызывает FMemory::Memzero((void*)&OutData[XYOffset], (SIZE_T)ArraySize)
```

<a id="sym-1049817"></a>

## FLandscapeFullWeightCache::SetCachedData

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1033 · function

```
void FLandscapeFullWeightCache::SetCachedData(int32 X1,int32 Y1,int32 X2,int32 Y2,TArray<uint8> & Data,int32 ArraySize,ELandscapeLayerPaintingRestriction PaintingRestriction)
```

AST · строки 1033–1053

```
1036 Цикл — for (int32 Y = Y1; Y <= Y2; Y++)
1038   Цикл — for (int32 X = X1; X <= X2; X++)
1040     Объявляет — TArray<uint8> Value;
1041     Вызывает Value.Empty(ArraySize)
1042     Вызывает Value.AddUninitialized(ArraySize)
1043     Цикл — for (int32 Z = 0; Z < ArraySize; Z++)
1045       Записывает в Value[Z] значение Data[((X - X1) + (Y - Y1)*(1 + X2 - X1)) * ArraySize + Z]
1047     Вызывает SetValue(X, Y, MoveTemp(Value))
1052 Вызывает DataAccess.SetData(X1, Y1, X2, Y2, Data.GetData(), PaintingRestriction)
```

<a id="sym-1049818"></a>

## FLandscapeFullWeightCache::AddDirtyLayer

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1055 · function

```
void FLandscapeFullWeightCache::AddDirtyLayer(ULandscapeLayerInfoObject * InLayerInfo)
```

Передаёт управление DataAccess.DirtyLayerInfos.Add с аргументами InLayerInfo. Сам вызов записан как отдельная инструкция.

AST · строки 1055–1058

```
1057 Вызывает DataAccess.DirtyLayerInfos.Add(InLayerInfo)
```

<a id="sym-1049819"></a>

## FDatamapAccessor::FDatamapAccessor

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1068 · function

```
FDatamapAccessor::FDatamapAccessor(ULandscapeInfo * InLandscapeInfo,ULandscapeLayerInfoObject * InLayerInfo=nullptr)
```

AST · строки 1068–1073

```
1069 Инициализирует — : LandscapeEdit(InLandscapeInfo)
1072 Вызывает check(InLayerInfo == nullptr)
```

<a id="sym-1049820"></a>

## FDatamapAccessor::GetData

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1075 · function

```
void FDatamapAccessor::GetData(int32 & X1,int32 & Y1,int32 & X2,int32 & Y2,TMap<FIntPoint,uint8> & Data)
```

Передаёт управление LandscapeEdit.GetSelectData с аргументами X1, Y1, X2, Y2, Data. Сам вызов записан как отдельная инструкция.

AST · строки 1075–1078

```
1077 Вызывает LandscapeEdit.GetSelectData(X1, Y1, X2, Y2, Data)
```

<a id="sym-1049821"></a>

## FDatamapAccessor::GetDataFast

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1080 · function

```
void FDatamapAccessor::GetDataFast(const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,TMap<FIntPoint,uint8> & Data)
```

Передаёт управление LandscapeEdit.GetSelectData с аргументами X1, Y1, X2, Y2, Data. Сам вызов записан как отдельная инструкция.

AST · строки 1080–1083

```
1082 Вызывает LandscapeEdit.GetSelectData(X1, Y1, X2, Y2, Data)
```

<a id="sym-1049822"></a>

## FDatamapAccessor::SetData

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1085 · function

```
void FDatamapAccessor::SetData(int32 X1,int32 Y1,int32 X2,int32 Y2,const uint8 * Data,ELandscapeLayerPaintingRestriction PaintingRestriction=ELandscapeLayerPaintingRestriction::None)
```

AST · строки 1085–1091

```
1087 Если (LandscapeEdit.GetComponentsInRegion(X1, Y1, X2, Y2))
1089   Вызывает LandscapeEdit.SetSelectData(X1, Y1, X2, Y2, Data, 0)
```

<a id="sym-1049823"></a>

## FDatamapAccessor::Flush

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1093 · function

```
void FDatamapAccessor::Flush()
```

Передаёт управление LandscapeEdit.Flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1093–1096

```
1095 Вызывает LandscapeEdit.Flush()
```

<a id="sym-1049824"></a>

## FLandscapeDataCache::ClampValue

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1104 · function

```
uint8 FLandscapeDataCache::ClampValue(int32 Value)
```

AST · строки 1104–1104

```
1104 Возвращает static_cast<uint8>(FMath::Clamp(Value, 0, 255))
```

<a id="sym-1049825"></a>

## FLandscapeDataCache::FLandscapeDataCache

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1106 · function

```
FLandscapeDataCache::FLandscapeDataCache(ULandscapeInfo * InLandscapeInfo)
```

AST · строки 1106–1109

```
1107 Инициализирует — : TLandscapeEditCache<FDatamapAccessor</*bInUseInterp = */false>, uint8>(InLandscapeInfo, /*InLayerInfo = */ nullptr)
1108 Пустое тело функции.
```

<a id="sym-1049826"></a>

## FHeightmapToolTarget::StrengthMultiplier

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1121 · function

```
float FHeightmapToolTarget::StrengthMultiplier(ULandscapeInfo * LandscapeInfo,float BrushRadius)
```

AST · строки 1121–1129

```
1123 Если (LandscapeInfo)
1126   Возвращает static_cast<float>(BrushRadius * LANDSCAPE_INV_ZSCALE / LandscapeInfo->DrawScale.Z)
1128 Возвращает 5.0f * LANDSCAPE_INV_ZSCALE
```

<a id="sym-1049827"></a>

## FHeightmapToolTarget::ToWorldMatrix

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1131 · function

```
FMatrix FHeightmapToolTarget::ToWorldMatrix(ULandscapeInfo * LandscapeInfo)
```

AST · строки 1131–1136

```
1133 Объявляет — FMatrix Result = FTranslationMatrix(FVector(0, 0, -LandscapeDataAccess::MidValue));
1134 Обновляет Result операцией *= с FScaleMatrix(FVector(1.0f, 1.0f, LANDSCAPE_ZSCALE) * LandscapeInfo->DrawScale)
1135 Возвращает Result
```

<a id="sym-1049828"></a>

## FHeightmapToolTarget::FromWorldMatrix

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1138 · function

```
FMatrix FHeightmapToolTarget::FromWorldMatrix(ULandscapeInfo * LandscapeInfo)
```

AST · строки 1138–1143

```
1140 Объявляет — FMatrix Result = FScaleMatrix(FVector(1.0f, 1.0f, LANDSCAPE_INV_ZSCALE) / (LandscapeInfo->DrawScale));
1141 Обновляет Result операцией *= с FTranslationMatrix(FVector(0, 0, LandscapeDataAccess::MidValue))
1142 Возвращает Result
```

<a id="sym-1049829"></a>

## FWeightmapToolTarget::StrengthMultiplier

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1152 · function

```
float FWeightmapToolTarget::StrengthMultiplier(ULandscapeInfo * LandscapeInfo,float BrushRadius)
```

AST · строки 1152–1155

```
1154 Возвращает 255.0f
```

<a id="sym-1049830"></a>

## FWeightmapToolTarget::ToWorldMatrix

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1157 · function

```
FMatrix FWeightmapToolTarget::ToWorldMatrix(ULandscapeInfo * LandscapeInfo)
```

AST · строки 1157–1157

```
1157 Возвращает FMatrix::Identity
```

<a id="sym-1049831"></a>

## FWeightmapToolTarget::FromWorldMatrix

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1158 · function

```
FMatrix FWeightmapToolTarget::FromWorldMatrix(ULandscapeInfo * LandscapeInfo)
```

AST · строки 1158–1158

```
1158 Возвращает FMatrix::Identity
```

<a id="sym-1049832"></a>

## FLandscapeToolStrokeBase::FLandscapeToolStrokeBase

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1169 · function

```
FLandscapeToolStrokeBase::FLandscapeToolStrokeBase(FEdModeLandscape * InEdMode,FEditorViewportClient * InViewportClient,const FLandscapeToolTarget & InTarget)
```

AST · строки 1169–1176

```
1170 Инициализирует — : EdMode(InEdMode) , LandscapeInfo(InTarget.LandscapeInfo.Get())
1173 Вызывает check(InEdMode->CurrentTool != nullptr)
1174 Объявляет — ELandscapeToolTargetType SupportedTargetType = InEdMode->CurrentTool->GetSupportedTargetType();
1175 Записывает в bUseContinuousApply значение (SupportedTargetType == ELandscapeToolTargetType::Weightmap) ? InEdMode->UISettings->bApplyWithoutMovingPaint : InEdMode->UISettings->bApplyWithoutMovingSculpt
```

<a id="sym-1049833"></a>

## FLandscapeToolStrokeBase::SetEditLayer

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1178 · function

```
void FLandscapeToolStrokeBase::SetEditLayer(const FGuid & EditLayerGUID)
```

AST · строки 1178–1183

```
1179 Пустое тело функции.
```

<a id="sym-1049834"></a>

## FLandscapeToolStrokeBase::AddReferencedObjects

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1188 · function

```
void FLandscapeToolStrokeBase::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами LandscapeInfo. Сам вызов записан как отдельная инструкция.

AST · строки 1188–1191

```
1190 Вызывает Collector.AddReferencedObject(LandscapeInfo)
```

<a id="sym-1049835"></a>

## FLandscapeToolStrokeBase::GetReferencerName

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1193 · function

```
FString FLandscapeToolStrokeBase::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FLandscapeToolStrokeBase". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1193–1196

```
1195 Возвращает TEXT("FLandscapeToolStrokeBase")
```

<a id="sym-1049836"></a>

## FLandscapeToolStrokeBase::GetUseContinuousApply

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1198 · function

```
bool FLandscapeToolStrokeBase::GetUseContinuousApply() const
```

AST · строки 1198–1201

```
1200 Возвращает bUseContinuousApply
```

<a id="sym-1049837"></a>

## FLandscapeToolBase::FLandscapeToolBase

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1221 · function

```
FLandscapeToolBase::FLandscapeToolBase(FEdModeLandscape * InEdMode)
```

AST · строки 1221–1228

```
1222 Инициализирует — : LastInteractorPosition(FVector2D::ZeroVector) , TimeSinceLastInteractorMove(0.0f) , EdMode(InEdMode) , bCanToolBeActivated(true) , ToolStroke()
1227 Пустое тело функции.
```

<a id="sym-1049838"></a>

## FLandscapeToolBase::ShouldUpdateEditingLayer

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1230 · function

```
bool FLandscapeToolBase::ShouldUpdateEditingLayer() const
```

Возвращает результат AffectsEditLayers без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1230–1233

```
1232 Возвращает AffectsEditLayers()
```

<a id="sym-1049839"></a>

## FLandscapeToolBase::GetBeginToolContentUpdateFlag

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1235 · function

```
ELandscapeLayerUpdateMode FLandscapeToolBase::GetBeginToolContentUpdateFlag() const
```

AST · строки 1235–1239

```
1237 Объявляет — bool bUpdateHeightmap = this->EdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Heightmap;
1238 Возвращает bUpdateHeightmap ? ELandscapeLayerUpdateMode::Update_Heightmap_Editing : ELandscapeLayerUpdateMode::Update_Weightmap_Editing
```

<a id="sym-1049840"></a>

## FLandscapeToolBase::GetTickToolContentUpdateFlag

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1241 · function

```
ELandscapeLayerUpdateMode FLandscapeToolBase::GetTickToolContentUpdateFlag() const
```

Возвращает результат GetBeginToolContentUpdateFlag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1241–1244

```
1243 Возвращает GetBeginToolContentUpdateFlag()
```

<a id="sym-1049841"></a>

## FLandscapeToolBase::GetEndToolContentUpdateFlag

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1246 · function

```
ELandscapeLayerUpdateMode FLandscapeToolBase::GetEndToolContentUpdateFlag() const
```

AST · строки 1246–1250

```
1248 Объявляет — bool bUpdateHeightmap = this->EdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Heightmap;
1249 Возвращает bUpdateHeightmap ? ELandscapeLayerUpdateMode::Update_Heightmap_All_Modes : ELandscapeLayerUpdateMode::Update_Weightmap_All_Modes
```

<a id="sym-1049842"></a>

## FLandscapeToolBase::BeginTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1252 · function

```
bool FLandscapeToolBase::BeginTool(FEditorViewportClient * ViewportClient,const FLandscapeToolTarget & InTarget,const FVector & InHitLocation)
```

AST · строки 1252–1288

```
1254 Вызывает TRACE_BOOKMARK(TEXT("BeginTool - %s"), GetToolName())
1256 Объявляет — ALandscape* Landscape = this->EdMode->GetLandscape();
1257 Если (Landscape)
1259   Если (ShouldUpdateEditingLayer())
1261     Вызывает Landscape->RequestLayersContentUpdate(GetBeginToolContentUpdateFlag())
1262     Вызывает Landscape->SetEditingLayer(this->EdMode->GetCurrentLayerGuid())
1264   Вызывает Landscape->SetGrassUpdateEnabled(false)
1267 Если (!ensure(InteractorPositions.Num() == 0))
1269   Вызывает InteractorPositions.Empty(1)
1272 Если (ensure(!IsToolActive()))
1274   Вызывает ToolStroke.Emplace(EdMode, ViewportClient, InTarget)
1275   Вызывает ToolStroke->SetEditLayer(this->EdMode->GetCurrentLayerGuid())
1276   Вызывает EdMode->CurrentBrush->BeginStroke(static_cast<float>(InHitLocation.X), static_cast<float>(InHitLocation.Y), this)
1280 Записывает в LastInteractorPosition значение FVector2D(InHitLocation)
1281 Вызывает InteractorPositions.Emplace(LastInteractorPosition, IsModifierPressed(ViewportClient), IsAlternateModifierPressed(ViewportClient))
1282 Записывает в TimeSinceLastInteractorMove значение 0.0f
1284 Вызывает ToolStroke->Apply(ViewportClient, EdMode->CurrentBrush, EdMode->UISettings, InteractorPositions)
1286 Вызывает InteractorPositions.Empty(1)
1287 Возвращает true
```

<a id="sym-1049843"></a>

## FLandscapeToolBase::Tick

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1290 · function

```
void FLandscapeToolBase::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 1290–1323

```
1292 Если (!this->EdMode->CurrentToolTarget.LandscapeInfo.IsValid())
1294   Завершает вызов без значения
1297 Если (IsToolActive())
1299   Если (InteractorPositions.Num() > 0)
1301     Вызывает ToolStroke->Apply(ViewportClient, EdMode->CurrentBrush, EdMode->UISettings, InteractorPositions)
1302     Вызывает ViewportClient->Invalidate(false, false)
1303     Вызывает InteractorPositions.Empty(1)
1305   Иначе
1305     Если (ToolStroke->GetUseContinuousApply() && TimeSinceLastInteractorMove >= 0.25f)
1307       Вызывает InteractorPositions.Emplace(LastInteractorPosition, IsModifierPressed(ViewportClient), IsAlternateModifierPressed(ViewportClient))
1308       Вызывает ToolStroke->Apply(ViewportClient, EdMode->CurrentBrush, EdMode->UISettings, InteractorPositions)
1309       Вызывает ViewportClient->Invalidate(false, false)
1310       Вызывает InteractorPositions.Empty(1)
1312   Обновляет TimeSinceLastInteractorMove операцией += с DeltaTime
1314   Если (ShouldUpdateEditingLayer())
1316     Объявляет — ALandscape* Landscape = this->EdMode->CurrentToolTarget.LandscapeInfo->LandscapeActor.Get();
1317     Если (Landscape != nullptr)
1319       Вызывает Landscape->RequestLayersContentUpdate(GetTickToolContentUpdateFlag())
```

<a id="sym-1049844"></a>

## FLandscapeToolBase::EndTool

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1325 · function

```
void FLandscapeToolBase::EndTool(FEditorViewportClient * ViewportClient)
```

AST · строки 1325–1349

```
1327 Если (IsToolActive() && InteractorPositions.Num())
1329   Вызывает ToolStroke->Apply(ViewportClient, EdMode->CurrentBrush, EdMode->UISettings, InteractorPositions)
1330   Вызывает InteractorPositions.Empty(1)
1333 Вызывает ToolStroke.Reset()
1334 Вызывает EdMode->CurrentBrush->EndStroke()
1335 Вызывает EdMode->UpdateLayerUsageInformation(&EdMode->CurrentToolTarget.LayerInfo)
1337 Объявляет — ALandscape* Landscape = this->EdMode->GetLandscape();
1338 Если (Landscape)
1340   Если (ShouldUpdateEditingLayer())
1342     Вызывает Landscape->RequestLayersContentUpdate(GetEndToolContentUpdateFlag())
1343     Вызывает Landscape->SetEditingLayer()
1345   Вызывает Landscape->SetGrassUpdateEnabled(true)
1348 Вызывает TRACE_BOOKMARK(TEXT("EndTool - %s"), GetToolName())
```

<a id="sym-1049845"></a>

## FLandscapeToolBase::MouseMove

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1351 · function

```
bool FLandscapeToolBase::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

AST · строки 1351–1389

```
1353 Если (ViewportClient != nullptr && Viewport != nullptr)
1355   Объявляет — FVector HitLocation;
1356   Если (EdMode->LandscapeMouseTrace(ViewportClient, x, y, HitLocation))
1359     Если (EdMode->CurrentBrush && !EdMode->IsAdjustingBrush(ViewportClient))
1362       Вызывает EdMode->CurrentBrush->MouseMove(static_cast<float>(HitLocation.X), static_cast<float>(HitLocation.Y))
1365     Если (IsToolActive())
1368       Если (InteractorPositions.Num() == 0 || LastInteractorPosition != FVector2D(HitLocation))
1370         Записывает в LastInteractorPosition значение FVector2D(HitLocation)
1371         Вызывает InteractorPositions.Emplace(LastInteractorPosition, IsModifierPressed(ViewportClient), IsAlternateModifierPressed(ViewportClient))
1373       Записывает в TimeSinceLastInteractorMove значение 0.0f
1377 Иначе
1379   Объявляет — const FVector2D NewPosition(x, y);
1380   Если (InteractorPositions.Num() == 0 || LastInteractorPosition != FVector2D(NewPosition))
1382     Записывает в LastInteractorPosition значение FVector2D(NewPosition)
1383     Вызывает InteractorPositions.Emplace(LastInteractorPosition, IsModifierPressed(ViewportClient), IsAlternateModifierPressed(ViewportClient))
1385   Записывает в TimeSinceLastInteractorMove значение 0.0f
1388 Возвращает true
```

<a id="sym-1049846"></a>

## FLandscapeToolBase::IsToolActive

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1391 · function

```
bool FLandscapeToolBase::IsToolActive() const
```

Возвращает результат ToolStroke.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1391–1391

```
1391 Возвращает ToolStroke.IsSet()
```

<a id="sym-1049847"></a>

## FLandscapeToolBase::SetCanToolBeActivated

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1393 · function

```
void FLandscapeToolBase::SetCanToolBeActivated(bool Value)
```

Выполняет присваивание bCanToolBeActivated из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1393–1393

```
1393 Записывает в bCanToolBeActivated значение Value
```

<a id="sym-1049848"></a>

## FLandscapeToolBase::CanToolBeActivated

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1394 · function

```
bool FLandscapeToolBase::CanToolBeActivated() const
```

AST · строки 1394–1394

```
1394 Возвращает bCanToolBeActivated
```

<a id="sym-1049849"></a>

## FLandscapeToolBase::GetTargetLayerActionType

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1396 · function

```
ELandscapeTargetLayerActionType FLandscapeToolBase::GetTargetLayerActionType(const ULandscapeLayerInfoObject * InLayerInfo,bool bInIsModifierPressed,bool bInIsAlternateModifierPressed) const
```

AST · строки 1396–1399

```
1398 Возвращает ELandscapeTargetLayerActionType::None
```

<a id="sym-1049850"></a>

## FLandscapeToolBase::IsModifierPressed

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1409 · function

```
bool FLandscapeToolBase::IsModifierPressed(const class FEditorViewportClient * ViewportClient)
```

AST · строки 1409–1413

```
1411 Вызывает UE_LOGF(LogLandscapeTools, VeryVerbose, "ViewportClient = %d, IsModifierDown = %d", (ViewportClient != nullptr), (ViewportClient != nullptr && IsShiftDown(ViewportClient->Viewport)))
1412 Возвращает ViewportClient != nullptr && IsShiftDown(ViewportClient->Viewport)
```

<a id="sym-1049851"></a>

## FLandscapeToolBase::IsAlternateModifierPressed

Source/Editor/LandscapeEditor/Private/LandscapeEdModeTools.h, строка 1415 · function

```
bool FLandscapeToolBase::IsAlternateModifierPressed(const FEditorViewportClient * ViewportClient)
```

AST · строки 1415–1419

```
1417 Вызывает UE_LOGF(LogLandscapeTools, VeryVerbose, "ViewportClient = %d, IsAlternateModifierDown = %d", (ViewportClient != nullptr), (ViewportClient != nullptr && IsCtrlDown(ViewportClient->Viewport)))
1418 Возвращает ViewportClient != nullptr && IsCtrlDown(ViewportClient->Viewport)
```

<a id="sym-1049852"></a>

## FLandscapeEditLayerObjectNameEditSink::GetSupportedClass

Source/Editor/LandscapeEditor/Private/LandscapeEditLayerObjectNameEditSink.h, строка 13 · function

```
UClass * FLandscapeEditLayerObjectNameEditSink::GetSupportedClass() const
```

Возвращает результат ULandscapeEditLayerBase::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает ULandscapeEditLayerBase::StaticClass()
```

<a id="sym-1049853"></a>

## FLandscapeEditLayerObjectNameEditSink::GetObjectDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEditLayerObjectNameEditSink.h, строка 18 · function

```
FText FLandscapeEditLayerObjectNameEditSink::GetObjectDisplayName(UObject * Object) const
```

AST · строки 18–22

```
20 Объявляет — ULandscapeEditLayerBase* EditLayer = CastChecked<ULandscapeEditLayerBase>(Object);
21 Возвращает FText::FromString(EditLayer->GetName().ToString())
```

<a id="sym-1049854"></a>

## FLandscapeEditLayerObjectNameEditSink::IsObjectDisplayNameReadOnly

Source/Editor/LandscapeEditor/Private/LandscapeEditLayerObjectNameEditSink.h, строка 24 · function

```
bool FLandscapeEditLayerObjectNameEditSink::IsObjectDisplayNameReadOnly(UObject * Object) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–27

```
26 Возвращает false
```

<a id="sym-1049855"></a>

## FLandscapeEditLayerObjectNameEditSink::SetObjectDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEditLayerObjectNameEditSink.h, строка 29 · function

```
bool FLandscapeEditLayerObjectNameEditSink::SetObjectDisplayName(UObject * Object,FString DisplayName)
```

AST · строки 29–38

```
31 Если (ULandscapeEditLayerBase* EditLayer = CastChecked<ULandscapeEditLayerBase>(Object))
33   Вызывает EditLayer->SetName(*DisplayName, /*bInModify =*/ true)
34   Возвращает true
37 Возвращает false
```

<a id="sym-1049856"></a>

## FLandscapeEditLayerObjectNameEditSink::GetObjectNameTooltip

Source/Editor/LandscapeEditor/Private/LandscapeEditLayerObjectNameEditSink.h, строка 40 · function

```
FText FLandscapeEditLayerObjectNameEditSink::GetObjectNameTooltip(UObject * Object) const
```

Возвращает результат LOCTEXT с аргументами "NonEditableLandscapeEditLayerLabel_TooltipFmt", "Edit Layer Name". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает LOCTEXT("NonEditableLandscapeEditLayerLabel_TooltipFmt", "Edit Layer Name")
```

<a id="sym-1049857"></a>

## FLandscapeEditorCommands::FLandscapeEditorCommands

Source/Editor/LandscapeEditor/Private/LandscapeEditorCommands.cpp, строка 20 · function

```
FLandscapeEditorCommands::FLandscapeEditorCommands()
```

AST · строки 20–29

```
21 Инициализирует — : TCommands<FLandscapeEditorCommands> ( FLandscapeEditorCommands::LandscapeContext, // Context name for fast lookup NSLOCTEXT("Contexts", "LandscapeEditor", "Landscape Editor"), // Localized context name for displaying NAME_None, //"LevelEditor" // Parent FAppStyle::GetAppStyleSetName() // Icon Style Set )
28 Пустое тело функции.
```

<a id="sym-1049858"></a>

## FLandscapeEditorCommands::RegisterCommands

Source/Editor/LandscapeEditor/Private/LandscapeEditorCommands.cpp, строка 31 · function

```
void FLandscapeEditorCommands::RegisterCommands()
```

AST · строки 31–147

```
33 Вызывает UI_COMMAND(ManageMode, "Mode - Manage", "", EUserInterfaceActionType::RadioButton, FInputChord())
34 Вызывает NameToCommandMap.Add("ToolMode_Manage", ManageMode)
35 Вызывает UI_COMMAND(SculptMode, "Mode - Sculpt", "", EUserInterfaceActionType::RadioButton, FInputChord())
36 Вызывает NameToCommandMap.Add("ToolMode_Sculpt", SculptMode)
37 Вызывает UI_COMMAND(PaintMode, "Mode - Paint", "", EUserInterfaceActionType::RadioButton, FInputChord())
38 Вызывает NameToCommandMap.Add("ToolMode_Paint", PaintMode)
40 Вызывает UI_COMMAND(NewLandscape, "New", "Create or import a new landscape", EUserInterfaceActionType::RadioButton, FInputChord())
41 Вызывает NameToCommandMap.Add("Tool_NewLandscape", NewLandscape)
43 Вызывает UI_COMMAND(ResizeLandscape, "Resize", "Change landscape component size.\n\nResize is not supported when using World Partition.", EUserInterfaceActionType::RadioButton, FInputChord())
44 Вызывает NameToCommandMap.Add("Tool_ResizeLandscape", ResizeLandscape)
46 Вызывает UI_COMMAND(ImportExportTool, "Import", "Import or Export landscape data", EUserInterfaceActionType::RadioButton, FInputChord())
47 Вызывает NameToCommandMap.Add("Tool_ImportExport", ImportExportTool)
49 Вызывает UI_COMMAND(SculptTool, "Sculpt", "Sculpt height data.\n\nClick to raise, Shift+Click to lower.", EUserInterfaceActionType::RadioButton, FInputChord())
50 Вызывает NameToCommandMap.Add("Tool_Sculpt", SculptTool)
52 Вызывает UI_COMMAND(EraseTool, "Erase", "Erase height data.", EUserInterfaceActionType::RadioButton, FInputChord())
53 Вызывает NameToCommandMap.Add("Tool_Erase", EraseTool)
55 Вызывает UI_COMMAND(PaintTool, "Paint", "Paint weight data.\n\nClick to paint, Shift+Click to erase.", EUserInterfaceActionType::RadioButton, FInputChord())
56 Вызывает NameToCommandMap.Add("Tool_Paint", PaintTool)
58 Вызывает UI_COMMAND(SmoothTool, "Smooth", "Smooths heightmaps or blend layers.", EUserInterfaceActionType::RadioButton, FInputChord())
59 Вызывает NameToCommandMap.Add("Tool_Smooth", SmoothTool)
61 Вызывает UI_COMMAND(FlattenTool, "Flatten", "Flattens an area of heightmap or blend layer.", EUserInterfaceActionType::RadioButton, FInputChord())
62 Вызывает NameToCommandMap.Add("Tool_Flatten", FlattenTool)
64 Вызывает UI_COMMAND(RampTool, "Ramp", "Creates a ramp between two points.", EUserInterfaceActionType::RadioButton, FInputChord())
65 Вызывает NameToCommandMap.Add("Tool_Ramp", RampTool)
67 Вызывает UI_COMMAND(ErosionTool, "Erosion", "Thermal Erosion - Simulates erosion caused by the movement of soil from higher areas to lower areas", EUserInterfaceActionType::RadioButton, FInputChord())
68 Вызывает NameToCommandMap.Add("Tool_Erosion", ErosionTool)
70 Вызывает UI_COMMAND(HydroErosionTool, "Hydro", "Hydro Erosion - Simulates erosion caused by rainfall", EUserInterfaceActionType::RadioButton, FInputChord())
71 Вызывает NameToCommandMap.Add("Tool_HydraErosion", HydroErosionTool)
73 Вызывает UI_COMMAND(NoiseTool, "Noise", "Adds noise to the heightmap or blend layer", EUserInterfaceActionType::RadioButton, FInputChord())
74 Вызывает NameToCommandMap.Add("Tool_Noise", NoiseTool)
76 Вызывает UI_COMMAND(VisibilityTool, "Visibility", "Mask out individual quads in the landscape, leaving a hole.", EUserInterfaceActionType::RadioButton, FInputChord())
77 Вызывает NameToCommandMap.Add("Tool_Visibility", VisibilityTool)
79 Вызывает UI_COMMAND(BlueprintBrushTool, "Blueprint", "Custom Blueprint-based brushes that will procedurally affect the landscape's heightmaps and/or weightmaps.", EUserInterfaceActionType::RadioButton, FInputChord())
80 Вызывает NameToCommandMap.Add("Tool_BlueprintBrush", BlueprintBrushTool)
82 Вызывает UI_COMMAND(SelectComponentTool, "Select", "Select components to use with other tools", EUserInterfaceActionType::RadioButton, FInputChord())
83 Вызывает NameToCommandMap.Add("Tool_Select", SelectComponentTool)
85 Вызывает UI_COMMAND(AddComponentTool, "Add", "Add components to the landscape", EUserInterfaceActionType::RadioButton, FInputChord())
86 Вызывает NameToCommandMap.Add("Tool_AddComponent", AddComponentTool)
88 Вызывает UI_COMMAND(DeleteComponentTool, "Delete", "Delete components from the landscape, leaving a hole", EUserInterfaceActionType::RadioButton, FInputChord())
89 Вызывает NameToCommandMap.Add("Tool_DeleteComponent", DeleteComponentTool)
91 Вызывает UI_COMMAND(MoveToLevelTool, "Move", "Move landscape components to a landscape proxy in the currently active streaming level, so that they can be streamed in/out independently of the rest of the landscape.\n\nMove is not supported when using World Partition.", EUserInterfaceActionType::RadioButton, FInputChord())
92 Вызывает NameToCommandMap.Add("Tool_MoveToLevel", MoveToLevelTool)
94 Вызывает UI_COMMAND(RegionSelectTool, "Select", "Select a region of landscape to use as a mask for other tools", EUserInterfaceActionType::RadioButton, FInputChord())
95 Вызывает NameToCommandMap.Add("Tool_Mask", RegionSelectTool)
96 Вызывает UI_COMMAND(RegionCopyPasteTool, "Copy", "Copy/Paste areas of the landscape, or import/export a copied area of landscape from disk", EUserInterfaceActionType::RadioButton, FInputChord())
97 Вызывает NameToCommandMap.Add("Tool_CopyPaste", RegionCopyPasteTool)
98 Вызывает UI_COMMAND(MirrorTool, "Mirror", "Copies one side of a landscape to the other, to easily create a mirrored landscape.", EUserInterfaceActionType::RadioButton, FInputChord())
99 Вызывает NameToCommandMap.Add("Tool_Mirror", MirrorTool)
101 Вызывает UI_COMMAND(SplineTool, "Splines", "Create splines that will procedurally affect the landscape's heightmaps and/or weightmaps.", EUserInterfaceActionType::RadioButton, FInputChord())
102 Вызывает NameToCommandMap.Add("Tool_Splines", SplineTool)
104 Вызывает UI_COMMAND(CircleBrush, "Circle", "Simple circular brush", EUserInterfaceActionType::RadioButton, FInputChord())
105 Вызывает NameToCommandMap.Add("BrushSet_Circle", CircleBrush)
106 Вызывает UI_COMMAND(AlphaBrush, "Alpha", "Alpha brush, orients a mask image with the brush stroke", EUserInterfaceActionType::RadioButton, FInputChord())
107 Вызывает NameToCommandMap.Add("BrushSet_Alpha", AlphaBrush)
108 Вызывает UI_COMMAND(AlphaBrush_Pattern, "Pattern", "Pattern brush, tiles a mask image across the landscape", EUserInterfaceActionType::RadioButton, FInputChord())
109 Вызывает NameToCommandMap.Add("BrushSet_Pattern", AlphaBrush_Pattern)
110 Вызывает UI_COMMAND(ComponentBrush, "Component", "Work with entire landscape components", EUserInterfaceActionType::RadioButton, FInputChord())
111 Вызывает NameToCommandMap.Add("BrushSet_Component", ComponentBrush)
112 Вызывает UI_COMMAND(GizmoBrush, "Gizmo", "Work with the landscape gizmo, used for copy/pasting landscape", EUserInterfaceActionType::RadioButton, FInputChord())
113 Вызывает NameToCommandMap.Add("BrushSet_Gizmo", GizmoBrush)
114 Вызывает NameToCommandMap.Add("BrushSet_Splines", SplineTool)
116 Вызывает UI_COMMAND(CircleBrush_Smooth, "Smooth", "Smooth falloff", EUserInterfaceActionType::RadioButton, FInputChord())
117 Вызывает NameToCommandMap.Add("Circle_Smooth", CircleBrush_Smooth)
118 Вызывает UI_COMMAND(CircleBrush_Linear, "Linear", "Sharp, linear falloff", EUserInterfaceActionType::RadioButton, FInputChord())
119 Вызывает NameToCommandMap.Add("Circle_Linear", CircleBrush_Linear)
120 Вызывает UI_COMMAND(CircleBrush_Spherical, "Spherical", "Spherical falloff, smooth at the center and sharp at the edge", EUserInterfaceActionType::RadioButton, FInputChord())
121 Вызывает NameToCommandMap.Add("Circle_Spherical", CircleBrush_Spherical)
122 Вызывает UI_COMMAND(CircleBrush_Tip, "Tip", "Tip falloff, sharp at the center and smooth at the edge", EUserInterfaceActionType::RadioButton, FInputChord())
123 Вызывает NameToCommandMap.Add("Circle_Tip", CircleBrush_Tip)
125 Вызывает UI_COMMAND(ViewModeNormal, "Normal", "", EUserInterfaceActionType::RadioButton, FInputChord())
126 Вызывает UI_COMMAND(ViewModeLOD, "LOD", "", EUserInterfaceActionType::RadioButton, FInputChord())
127 Вызывает UI_COMMAND(ViewModeLayerUsage, "Layer Usage", "", EUserInterfaceActionType::RadioButton, FInputChord())
128 Вызывает UI_COMMAND(ViewModeLayerDensity, "Layer Density", "", EUserInterfaceActionType::RadioButton, FInputChord())
129 Вызывает UI_COMMAND(ViewModeLayerDebug, "Layer Debug", "", EUserInterfaceActionType::RadioButton, FInputChord())
130 Вызывает UI_COMMAND(ViewModeWireframeOnTop, "Wireframe on Top", "", EUserInterfaceActionType::RadioButton, FInputChord())
132 Вызывает UI_COMMAND(ViewModeLayerContribution, "Layer Contribution", "", EUserInterfaceActionType::RadioButton, FInputChord())
134 Вызывает UI_COMMAND(IncreaseBrushSize, "Increase Brush Size", "Press this key to increase brush size by a fixed increment.", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::RightBracket))
135 Вызывает UI_COMMAND(DecreaseBrushSize, "Decrease Brush Size", "Press this key to decrease brush size by a fixed increment.", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::LeftBracket))
136 Вызывает UI_COMMAND(IncreaseBrushFalloff, "Increase Brush Falloff", "Press this key to increase brush falloff by a fixed increment.", EUserInterfaceActionType::RadioButton, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::RightBracket))
137 Вызывает UI_COMMAND(DecreaseBrushFalloff, "Decrease Brush Falloff", "Press this key to decrease brush falloff by a fixed increment.", EUserInterfaceActionType::RadioButton, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::LeftBracket))
138 Вызывает UI_COMMAND(IncreaseBrushStrength, "Increase Brush Strength", "Press this key to increase brush strength by a fixed increment.", EUserInterfaceActionType::RadioButton, FInputChord(EModifierKey::Control, EKeys::RightBracket))
139 Вызывает UI_COMMAND(DecreaseBrushStrength, "Decrease Brush Strength", "Press this key to decrease brush strength by a fixed increment.", EUserInterfaceActionType::RadioButton, FInputChord(EModifierKey::Control, EKeys::LeftBracket))
140 Вызывает UI_COMMAND(IncreaseAlphaBrushRotation, "Increase Alpha Brush Rotation", "Press this key to increase alpha brush rotation by a fixed increment.", EUserInterfaceActionType::Button, FInputChord())
141 Вызывает UI_COMMAND(DecreaseAlphaBrushRotation, "Decrease Alpha Brush Rotation", "Press this key to decrease alpha brush rotation by a fixed increment.", EUserInterfaceActionType::Button, FInputChord())
143 Вызывает UI_COMMAND(DragBrushSizeAndFalloff, "Change Brush Size And Falloff", "Hold this key and then drag to increase or decrease brush size (right/left) or falloff (up/down).", EUserInterfaceActionType::RadioButton, FInputChord(EModifierKey::Control | EModifierKey::Alt, EKeys::RightMouseButton))
144 Вызывает UI_COMMAND(DragBrushSize, "Change Brush Size", "Hold this key and then drag to increase or decrease brush size.", EUserInterfaceActionType::RadioButton, FInputChord())
145 Вызывает UI_COMMAND(DragBrushFalloff, "Change Brush Falloff", "Hold this key and then drag to increase or decrease brush falloff.", EUserInterfaceActionType::RadioButton, FInputChord())
146 Вызывает UI_COMMAND(DragBrushStrength, "Change Brush Strength", "Hold this key and then drag to increase or decrease brush strength.", EUserInterfaceActionType::RadioButton, FInputChord())
```

<a id="sym-1049859"></a>

## FLandscapeEditorCommands::FLandscapeEditorCommands

Source/Editor/LandscapeEditor/Private/LandscapeEditorCommands.h, строка 19 · prototype

```
FLandscapeEditorCommands::FLandscapeEditorCommands()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049857)

<a id="sym-1049860"></a>

## FLandscapeEditorCommands::RegisterCommands

Source/Editor/LandscapeEditor/Private/LandscapeEditorCommands.h, строка 25 · prototype

```
void FLandscapeEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049858)

Комментарий исходника

```
Initialize commands
```

<a id="sym-1049861"></a>

## FTextureMaskThumbnailViewportClient::FTextureMaskThumbnailViewportClient

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_AlphaBrush.cpp, строка 35 · function

```
FTextureMaskThumbnailViewportClient::FTextureMaskThumbnailViewportClient(TSharedRef<class STextureMaskThumbnail> InParent)
```

AST · строки 35–38

```
36 Инициализирует — : Parent(InParent)
37 Пустое тело функции.
```

<a id="sym-1049862"></a>

## FTextureMaskThumbnailViewportClient::Draw

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_AlphaBrush.cpp, строка 41 · prototype

```
void FTextureMaskThumbnailViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049868)

Комментарий исходника

```
FViewportClient interface
```

<a id="sym-1049863"></a>

## STextureMaskThumbnail::SLATE_BEGIN_ARGS

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_AlphaBrush.cpp, строка 52 · function

```
STextureMaskThumbnail::SLATE_BEGIN_ARGS(STextureMaskThumbnail)
```

AST · строки 52–53

```
53 Инициализирует — : _TextureChannel( 0 )
53 Пустое тело функции.
```

<a id="sym-1049864"></a>

## STextureMaskThumbnail::SLATE_ATTRIBUTE

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_AlphaBrush.cpp, строка 54 · function

```
STextureMaskThumbnail::SLATE_ATTRIBUTE(UTexture2D *,Texture)
```

Границы Ctags · строки 54–105

```
60 Записывает в Texture значение InArgs._Texture
61 Записывает в TextureChannel значение InArgs._TextureChannel
63 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
64 Объявляет — FLinearColor AssetColor(ForceInitToZero);
65 Если (UTexture2D* Texture2D = Texture.Get())
67   Объявляет — TWeakPtr<IAssetTypeActions> AssetTypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(Texture2D->GetClass());
68   Записывает в AssetColor значение AssetTypeActions.Pin()->GetTypeColor()
71 Операция — ChildSlot [ SNew(SBorder) .Padding(4.0f) .BorderImage( FAppStyle::GetBrush("PropertyEditor.AssetTileItem.DropShadow") ) .OnMouseDoubleClick(this, &STextureMaskThumbnail::OnAssetThumbnailDoubleClick) //.OnClicked_Static(&FLandscapeEditorDetailCustomization_AlphaBrush::OnTextureButtonClicked) [ SNew(SBox) .ToolTipText(this, &STextureMaskThumbnail::OnGetToolTip) .WidthOverride(64.0f) .HeightOverride(64.0f) [ SNew(SBorder) .Padding(2) .BorderImage(FAppStyle::GetBrush("AssetThumbnail", ".Border")) //.BorderBackgroundColor(this, &SAssetThumbnail::GetViewportBorderColorAndOpacity) .BorderBackgroundColor(AssetColor) //.ColorAndOpacity(this, &SAssetThumbnail::GetViewportColorAndOpacity) //.Visibility(this, &SAssetThumbnail::GetViewportVisibility) [ SAssignNew(ViewportWidget, SViewport) .EnableGammaCorrection(false) ] ] ] ]
99 Записывает в ViewportClient значение MakeShareable(new FTextureMaskThumbnailViewportClient(SharedThis(this)))
101 Записывает в Viewport значение FSceneViewport::Create(ViewportClient, ViewportWidget)
103 Объявляет — UTexture2D* Texture2D = Texture.Get();
104 Записывает в bCanRender значение (Texture2D && !Texture2D->IsCompiling() && Texture2D->GetResource())
```

<a id="sym-1049865"></a>

## STextureMaskThumbnail::OnAssetThumbnailDoubleClick

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_AlphaBrush.cpp, строка 107 · function

```
FReply STextureMaskThumbnail::OnAssetThumbnailDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 107–116

```
109 Объявляет — UTexture2D* Texture2D = Texture.Get();
110 Если (Texture2D)
112   Вызывает GEditor->EditObject(Texture2D)
115 Возвращает FReply::Handled()
```

<a id="sym-1049866"></a>

## STextureMaskThumbnail::OnGetToolTip

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_AlphaBrush.cpp, строка 118 · function

```
FText STextureMaskThumbnail::OnGetToolTip() const
```

AST · строки 118–123

```
121 Объявляет — UTexture2D* Texture2D = Texture.Get();
122 Возвращает Texture2D ? FText::FromString(Texture2D->GetOutermost()->GetName()) : FText()
```

<a id="sym-1049867"></a>

## STextureMaskThumbnail::OnPaint

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_AlphaBrush.cpp, строка 125 · function

```
int32 STextureMaskThumbnail::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 125–149

```
127 Объявляет — UTexture2D* NewTexture = Texture.Get();
128 Объявляет — int32 NewTextureChannel = TextureChannel.Get();
129 Если (Texture.IsBound() || TextureChannel.IsBound())
131   Если (NewTexture != CachedTexture || NewTextureChannel != CachedTextureChannel)
134     Записывает в CachedTexture значение NewTexture
135     Записывает в CachedTextureChannel значение static_cast<uint8>(NewTextureChannel)
136     Вызывает Viewport->Invalidate()
140 Объявляет — bool bCanRenderBefore = bCanRender;
141 Записывает в bCanRender значение (NewTexture && !NewTexture->IsCompiling() && NewTexture->GetResource())
143 Если (!bCanRenderBefore && bCanRender)
145   Вызывает Viewport->Invalidate()
148 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-1049868"></a>

## FTextureMaskThumbnailViewportClient::Draw

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_AlphaBrush.cpp, строка 164 · function

```
void FTextureMaskThumbnailViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

AST · строки 164–188

```
166 Объявляет — TSharedPtr<STextureMaskThumbnail> PinnedParent = Parent.Pin();
167 Если (!PinnedParent.IsValid())
169   Завершает вызов без значения
172 Вызывает Canvas->Clear( FLinearColor::Black)
174 Если (UTexture2D* Texture = PinnedParent->Texture.Get(); Texture && !Texture->IsCompiling())
177   Вызывает Texture->SetForceMipLevelsToBeResident(30.0f)
178   Вызывает Texture->WaitForStreaming()
180   Если (FTextureResource* TextureResource = Texture->GetResource())
183     Объявляет — FCanvasTileItem TileItem( FVector2D( 0.0f, 0.0f ), TextureResource, Viewport->GetSizeXY(), FLinearColor::White );
184     Записывает в TileItem.BlendMode значение (ESimpleElementBlendMode)(SE_BLEND_RGBA_MASK_START + (1<<PinnedParent->TextureChannel.Get()) + 16)
185     Вызывает Canvas->DrawItem( TileItem )
```

<a id="sym-1049869"></a>

## FLandscapeEditorDetailCustomization_AlphaBrush::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_AlphaBrush.cpp, строка 192 · function

```
TSharedRef<IDetailCustomization> FLandscapeEditorDetailCustomization_AlphaBrush::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLandscapeEditorDetailCustomization_AlphaBrush. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает MakeShareable(new FLandscapeEditorDetailCustomization_AlphaBrush)
```

<a id="sym-1049870"></a>

## FLandscapeEditorDetailCustomization_AlphaBrush::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_AlphaBrush.cpp, строка 198 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FLandscapeEditorDetailCustomization_AlphaBrush::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 198–293

```
200 Если (!IsBrushSetActive("BrushSet_Alpha") && !IsBrushSetActive("BrushSet_Pattern"))
202   Завершает вызов без значения
205 Объявляет — IDetailCategoryBuilder& BrushSettingsCategory = DetailBuilder.EditCategory("Brush Settings");
207 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_AlphaTexture = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, AlphaTexture));
208 Вызывает DetailBuilder.HideProperty(PropertyHandle_AlphaTexture)
209 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_AlphaTextureChannel = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, AlphaTextureChannel));
210 Вызывает DetailBuilder.HideProperty(PropertyHandle_AlphaTextureChannel)
212 Операция — BrushSettingsCategory.AddProperty(PropertyHandle_AlphaTexture) .CustomWidget() .NameContent() [ PropertyHandle_AlphaTexture->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(250.0f) // copied from SPropertyEditorAsset::GetDesiredWidth .MaxDesiredWidth(0) [ SNew(SAssetDropTarget) .OnAssetsDropped_Static(&FLandscapeEditorDetailCustomization_AlphaBrush::OnAssetDropped, PropertyHandle_AlphaTexture) .OnAreAssetsAcceptableForDrop_Static(&FLandscapeEditorDetailCustomization_AlphaBrush::OnAssetDraggedOver) .ToolTipText(PropertyHandle_AlphaTexture->GetToolTipText()) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 2.0f, 0.0f) .AutoWidth() [ SNew(STextureMaskThumbnail) .Texture_Static(&FLandscapeEditorDetailCustomization_AlphaBrush::GetObjectPropertyValue<UTexture2D>, PropertyHandle_AlphaTexture) .TextureChannel_Static(&FLandscapeEditorDetailCustomization_AlphaBrush::GetPropertyValue<uint8>, PropertyHandle_AlphaTextureChannel) ] + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SObjectPropertyEntryBox) .IsEnabled(true) .PropertyHandle(PropertyHandle_AlphaTexture) .AllowedClass(UTexture2D::StaticClass()) .OnShouldFilterAsset_Lambda([](const FAssetData& AssetData) -> bool { // We cannot use cooked texture as parameter for now. if ((AssetData.PackageFlags & PKG_Cooked) != 0) { return true; } const UTexture2D* Texture = Cast<UTexture2D>(AssetData.GetAsset()); return (Texture == nullptr) || !Texture->Source.IsValid(); }) .AllowClear(false) ] ] ]
260 Вызывает BrushSettingsCategory.AddProperty(PropertyHandle_AlphaTextureChannel)
262 Если (IsBrushSetActive("BrushSet_Pattern"))
264   Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_bUseWorldSpacePatternBrush = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bUseWorldSpacePatternBrush));
265   Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_AlphaBrushScale = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, AlphaBrushScale));
266   Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_AlphaBrushRotation = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, AlphaBrushRotation));
267   Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_AlphaBrushPanU = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, AlphaBrushPanU));
268   Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_AlphaBrushPanV = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, AlphaBrushPanV));
270   Объявляет — auto NonWorld_Visibility = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([=]() { return GetPropertyValue<bool>(PropertyHandle_bUseWorldSpacePatternBrush) ? EVisibility::Collapsed : EVisibility::Visible; } ));
271   Объявляет — auto World_Visibility = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([=]() { return GetPropertyValue<bool>(PropertyHandle_bUseWorldSpacePatternBrush) ? EVisibility::Visible : EVisibility::Collapsed; } ));
273   Вызывает BrushSettingsCategory.AddProperty(PropertyHandle_bUseWorldSpacePatternBrush)
274   Вызывает BrushSettingsCategory.AddProperty(PropertyHandle_AlphaBrushScale) .Visibility(NonWorld_Visibility)
276   Вызывает BrushSettingsCategory.AddProperty(PropertyHandle_AlphaBrushRotation) .Visibility(NonWorld_Visibility)
278   Вызывает BrushSettingsCategory.AddProperty(PropertyHandle_AlphaBrushPanU) .Visibility(NonWorld_Visibility)
280   Вызывает BrushSettingsCategory.AddProperty(PropertyHandle_AlphaBrushPanV) .Visibility(NonWorld_Visibility)
283   Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_WorldSpacePatternBrushSettings = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, WorldSpacePatternBrushSettings));
284   Вызывает PropertyHandle_WorldSpacePatternBrushSettings->MarkHiddenByCustomization()
285   Объявляет — uint32 NumWorldSpaceSettings = 0;
286   Вызывает PropertyHandle_WorldSpacePatternBrushSettings->GetNumChildren(NumWorldSpaceSettings)
287   Цикл — for (uint32 i = 0; i < NumWorldSpaceSettings; i++)
289     Вызывает BrushSettingsCategory.AddProperty(PropertyHandle_WorldSpacePatternBrushSettings->GetChildHandle(i)) .Visibility(World_Visibility)
```

<a id="sym-1049871"></a>

## FLandscapeEditorDetailCustomization_AlphaBrush::CustomizeDetails::__anonf48b8b3e0102

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_AlphaBrush.cpp, строка 244 · function

```
bool FLandscapeEditorDetailCustomization_AlphaBrush::CustomizeDetails::__anonf48b8b3e0102(const FAssetData& AssetData)
```

Лямбда AST · строки 244–254

```
243 Захват лямбды — []
246 Если ((AssetData.PackageFlags & PKG_Cooked) != 0)
248   Возвращает true
251 Объявляет — const UTexture2D* Texture = Cast<UTexture2D>(AssetData.GetAsset());
253 Возвращает (Texture == nullptr) || !Texture->Source.IsValid()
```

<a id="sym-1049872"></a>

## FLandscapeEditorDetailCustomization_AlphaBrush::CustomizeDetails::__anonf48b8b3e0202

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_AlphaBrush.cpp, строка 270 · function

```
FLandscapeEditorDetailCustomization_AlphaBrush::CustomizeDetails::__anonf48b8b3e0202()
```

Лямбда AST · строки 270–270

```
270 Захват лямбды — [=]
270 Возвращает GetPropertyValue<bool>(PropertyHandle_bUseWorldSpacePatternBrush) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1049873"></a>

## FLandscapeEditorDetailCustomization_AlphaBrush::CustomizeDetails::__anonf48b8b3e0302

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_AlphaBrush.cpp, строка 271 · function

```
FLandscapeEditorDetailCustomization_AlphaBrush::CustomizeDetails::__anonf48b8b3e0302()
```

Лямбда AST · строки 271–271

```
271 Захват лямбды — [=]
271 Возвращает GetPropertyValue<bool>(PropertyHandle_bUseWorldSpacePatternBrush) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1049874"></a>

## FLandscapeEditorDetailCustomization_AlphaBrush::OnAssetDraggedOver

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_AlphaBrush.cpp, строка 296 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION bool FLandscapeEditorDetailCustomization_AlphaBrush::OnAssetDraggedOver(TArrayView<FAssetData> InAssets)
```

AST · строки 296–299

```
298 Возвращает Cast<UTexture2D>(InAssets[0].GetAsset()) != nullptr
```

<a id="sym-1049875"></a>

## FLandscapeEditorDetailCustomization_AlphaBrush::OnAssetDropped

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_AlphaBrush.cpp, строка 301 · function

```
void FLandscapeEditorDetailCustomization_AlphaBrush::OnAssetDropped(const FDragDropEvent &,TArrayView<FAssetData> InAssets,TSharedRef<IPropertyHandle> PropertyHandle_AlphaTexture)
```

AST · строки 301–307

```
303 Если (!InAssets.IsEmpty())
305   Вызывает PropertyHandle_AlphaTexture->SetValue(InAssets[0].GetAsset())
```

<a id="sym-1049876"></a>

## FLandscapeEditorDetailCustomization_AlphaBrush::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_AlphaBrush.h, строка 22 · prototype

```
TSharedRef<IDetailCustomization> FLandscapeEditorDetailCustomization_AlphaBrush::MakeInstance()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049869)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1049877"></a>

## FLandscapeEditorDetailCustomization_AlphaBrush::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_AlphaBrush.h, строка 25 · prototype

```
void FLandscapeEditorDetailCustomization_AlphaBrush::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1049878"></a>

## FLandscapeEditorDetailCustomization_AlphaBrush::OnAssetDraggedOver

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_AlphaBrush.h, строка 28 · prototype

```
bool FLandscapeEditorDetailCustomization_AlphaBrush::OnAssetDraggedOver(TArrayView<FAssetData> InAssets)
```

Реализация для этой записи пока не установлена.

<a id="sym-1049879"></a>

## FLandscapeEditorDetailCustomization_AlphaBrush::OnAssetDropped

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_AlphaBrush.h, строка 29 · prototype

```
void FLandscapeEditorDetailCustomization_AlphaBrush::OnAssetDropped(const FDragDropEvent &,TArrayView<FAssetData> InAssets,TSharedRef<IPropertyHandle> PropertyHandle_AlphaTexture)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049875)

<a id="sym-1049880"></a>

## LandscapeCustomization::GetEditorMode

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.cpp, строка 10 · function

```
FEdModeLandscape * LandscapeCustomization::GetEditorMode()
```

AST · строки 10–13

```
12 Возвращает (FEdModeLandscape*)GLevelEditorModeTools().GetActiveMode(FBuiltinEditorModes::EM_Landscape)
```

<a id="sym-1049881"></a>

## LandscapeCustomization::IsToolActive

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.cpp, строка 15 · function

```
bool LandscapeCustomization::IsToolActive(FName ToolName)
```

AST · строки 15–25

```
17 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
18 Если (LandscapeEdMode != NULL && LandscapeEdMode->CurrentTool != NULL)
20   Объявляет — const FName CurrentToolName = LandscapeEdMode->CurrentTool->GetToolName();
21   Возвращает CurrentToolName == ToolName
24 Возвращает false
```

<a id="sym-1049882"></a>

## LandscapeCustomization::IsBrushSetActive

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.cpp, строка 27 · function

```
bool LandscapeCustomization::IsBrushSetActive(FName BrushSetName)
```

AST · строки 27–37

```
29 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
30 Если (LandscapeEdMode && LandscapeEdMode->CurrentBrushSetIndex >= 0)
32   Объявляет — const FName CurrentBrushSetName = LandscapeEdMode->LandscapeBrushSets[LandscapeEdMode->CurrentBrushSetIndex].BrushSetName;
33   Возвращает CurrentBrushSetName == BrushSetName
36 Возвращает false
```

<a id="sym-1049883"></a>

## FLandscapeEditorDetailCustomization_Base::GetEditorMode

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.cpp, строка 40 · function

```
FEdModeLandscape * FLandscapeEditorDetailCustomization_Base::GetEditorMode()
```

Возвращает результат LandscapeCustomization::GetEditorMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает LandscapeCustomization::GetEditorMode()
```

<a id="sym-1049884"></a>

## FLandscapeEditorDetailCustomization_Base::IsToolActive

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.cpp, строка 45 · function

```
bool FLandscapeEditorDetailCustomization_Base::IsToolActive(FName ToolName)
```

Возвращает результат LandscapeCustomization::IsToolActive с аргументами ToolName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает LandscapeCustomization::IsToolActive(ToolName)
```

<a id="sym-1049885"></a>

## FLandscapeEditorDetailCustomization_Base::IsBrushSetActive

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.cpp, строка 50 · function

```
bool FLandscapeEditorDetailCustomization_Base::IsBrushSetActive(FName BrushSetName)
```

Возвращает результат LandscapeCustomization::IsBrushSetActive с аргументами BrushSetName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает LandscapeCustomization::IsBrushSetActive(BrushSetName)
```

<a id="sym-1049886"></a>

## FLandscapeEditorStructCustomization_Base::GetEditorMode

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.cpp, строка 57 · function

```
FEdModeLandscape * FLandscapeEditorStructCustomization_Base::GetEditorMode()
```

Возвращает результат LandscapeCustomization::GetEditorMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает LandscapeCustomization::GetEditorMode()
```

<a id="sym-1049887"></a>

## FLandscapeEditorStructCustomization_Base::IsToolActive

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.cpp, строка 62 · function

```
bool FLandscapeEditorStructCustomization_Base::IsToolActive(FName ToolName)
```

Возвращает результат LandscapeCustomization::IsToolActive с аргументами ToolName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает LandscapeCustomization::IsToolActive(ToolName)
```

<a id="sym-1049888"></a>

## FLandscapeEditorDetailCustomization_Base::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.h, строка 21 · prototype

```
void FLandscapeEditorDetailCustomization_Base::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1049889"></a>

## FLandscapeEditorDetailCustomization_Base::GetEditorMode

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.h, строка 24 · prototype

```
FEdModeLandscape * FLandscapeEditorDetailCustomization_Base::GetEditorMode()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049883)

<a id="sym-1049890"></a>

## FLandscapeEditorDetailCustomization_Base::IsToolActive

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.h, строка 25 · prototype

```
bool FLandscapeEditorDetailCustomization_Base::IsToolActive(FName ToolName)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049884)

<a id="sym-1049891"></a>

## FLandscapeEditorDetailCustomization_Base::IsBrushSetActive

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.h, строка 26 · prototype

```
bool FLandscapeEditorDetailCustomization_Base::IsBrushSetActive(FName BrushSetName)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049885)

<a id="sym-1049892"></a>

## FLandscapeEditorDetailCustomization_Base::OnGetValue

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.h, строка 29 · prototype

```
TOptional<type> FLandscapeEditorDetailCustomization_Base::OnGetValue(TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049900)

<a id="sym-1049893"></a>

## FLandscapeEditorDetailCustomization_Base::OnValueChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.h, строка 32 · prototype

```
void FLandscapeEditorDetailCustomization_Base::OnValueChanged(type NewValue,TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049901)

<a id="sym-1049894"></a>

## FLandscapeEditorDetailCustomization_Base::OnValueCommitted

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.h, строка 35 · prototype

```
void FLandscapeEditorDetailCustomization_Base::OnValueCommitted(type NewValue,ETextCommit::Type CommitType,TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049902)

<a id="sym-1049895"></a>

## FLandscapeEditorDetailCustomization_Base::GetPropertyValue

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.h, строка 38 · prototype

```
type FLandscapeEditorDetailCustomization_Base::GetPropertyValue(TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049903)

<a id="sym-1049896"></a>

## FLandscapeEditorDetailCustomization_Base::GetOptionalPropertyValue

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.h, строка 41 · prototype

```
TOptional<type> FLandscapeEditorDetailCustomization_Base::GetOptionalPropertyValue(TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049904)

<a id="sym-1049897"></a>

## FLandscapeEditorDetailCustomization_Base::GetObjectPropertyValue

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.h, строка 44 · prototype

```
type * FLandscapeEditorDetailCustomization_Base::GetObjectPropertyValue(TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049905)

<a id="sym-1049898"></a>

## FLandscapeEditorDetailCustomization_Base::GetPropertyValueText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.h, строка 46 · prototype

```
FText FLandscapeEditorDetailCustomization_Base::GetPropertyValueText(TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049906)

<a id="sym-1049899"></a>

## FLandscapeEditorDetailCustomization_Base::SetPropertyValue

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.h, строка 49 · prototype

```
void FLandscapeEditorDetailCustomization_Base::SetPropertyValue(type NewValue,ETextCommit::Type CommitInfo,TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049907)

<a id="sym-1049900"></a>

## FLandscapeEditorDetailCustomization_Base::OnGetValue

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.h, строка 53 · function

```
TOptional<type> FLandscapeEditorDetailCustomization_Base::OnGetValue(TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 53–63

```
55 Объявляет — type Value;
56 Если (PropertyHandle->GetValue(Value) == FPropertyAccess::Success)
58   Возвращает TOptional<type>(Value)
62 Возвращает TOptional<type>()
```

<a id="sym-1049901"></a>

## FLandscapeEditorDetailCustomization_Base::OnValueChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.h, строка 66 · function

```
void FLandscapeEditorDetailCustomization_Base::OnValueChanged(type NewValue,TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 66–70

```
68 Объявляет — const EPropertyValueSetFlags::Type Flags = EPropertyValueSetFlags::InteractiveChange;
69 Вызывает PropertyHandle->SetValue(NewValue, Flags)
```

<a id="sym-1049902"></a>

## FLandscapeEditorDetailCustomization_Base::OnValueCommitted

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.h, строка 73 · function

```
void FLandscapeEditorDetailCustomization_Base::OnValueCommitted(type NewValue,ETextCommit::Type CommitType,TSharedRef<IPropertyHandle> PropertyHandle)
```

Передаёт управление PropertyHandle->SetValue с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает PropertyHandle->SetValue(NewValue)
```

<a id="sym-1049903"></a>

## FLandscapeEditorDetailCustomization_Base::GetPropertyValue

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.h, строка 79 · function

```
type FLandscapeEditorDetailCustomization_Base::GetPropertyValue(TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 79–89

```
81 Объявляет — type Value;
82 Если (PropertyHandle->GetValue(Value) == FPropertyAccess::Success)
84   Возвращает Value
88 Возвращает type{}
```

<a id="sym-1049904"></a>

## FLandscapeEditorDetailCustomization_Base::GetOptionalPropertyValue

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.h, строка 92 · function

```
TOptional<type> FLandscapeEditorDetailCustomization_Base::GetOptionalPropertyValue(TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 92–102

```
94 Объявляет — type Value;
95 Если (PropertyHandle->GetValue(Value) == FPropertyAccess::Success)
97   Возвращает Value
101 Возвращает TOptional<type>()
```

<a id="sym-1049905"></a>

## FLandscapeEditorDetailCustomization_Base::GetObjectPropertyValue

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.h, строка 105 · function

```
type * FLandscapeEditorDetailCustomization_Base::GetObjectPropertyValue(TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 105–115

```
107 Объявляет — UObject* Value;
108 Если (PropertyHandle->GetValue(Value) == FPropertyAccess::Success)
110   Возвращает Cast<type>(Value)
114 Возвращает nullptr
```

<a id="sym-1049906"></a>

## FLandscapeEditorDetailCustomization_Base::GetPropertyValueText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.h, строка 117 · function

```
FText FLandscapeEditorDetailCustomization_Base::GetPropertyValueText(TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 117–126

```
119 Объявляет — FString Value;
120 Если (PropertyHandle->GetValueAsFormattedString(Value) == FPropertyAccess::Success)
122   Возвращает FText::FromString(Value)
125 Возвращает FText()
```

<a id="sym-1049907"></a>

## FLandscapeEditorDetailCustomization_Base::SetPropertyValue

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.h, строка 129 · function

```
void FLandscapeEditorDetailCustomization_Base::SetPropertyValue(type NewValue,ETextCommit::Type CommitInfo,TSharedRef<IPropertyHandle> PropertyHandle)
```

Передаёт управление PropertyHandle->SetValue с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает PropertyHandle->SetValue(NewValue)
```

<a id="sym-1049908"></a>

## FLandscapeEditorStructCustomization_Base::GetEditorMode

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.h, строка 137 · prototype

```
FEdModeLandscape * FLandscapeEditorStructCustomization_Base::GetEditorMode()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049886)

<a id="sym-1049909"></a>

## FLandscapeEditorStructCustomization_Base::IsToolActive

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Base.h, строка 138 · prototype

```
bool FLandscapeEditorStructCustomization_Base::IsToolActive(FName ToolName)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049887)

<a id="sym-1049910"></a>

## FLandscapeEditorDetailCustomization_Blueprint::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Blueprint.cpp, строка 16 · function

```
TSharedRef<IDetailCustomization> FLandscapeEditorDetailCustomization_Blueprint::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLandscapeEditorDetailCustomization_Blueprint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает MakeShareable(new FLandscapeEditorDetailCustomization_Blueprint)
```

<a id="sym-1049911"></a>

## FLandscapeEditorDetailCustomization_Blueprint::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Blueprint.cpp, строка 22 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FLandscapeEditorDetailCustomization_Blueprint::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 22–41

```
24 Объявляет — IDetailCategoryBuilder& ToolsCategory = DetailBuilder.EditCategory("Tool Settings");
26 Если (const FEdModeLandscape* LandscapeEdMode = GetEditorMode(); LandscapeEdMode && LandscapeEdMode->GetLandscape() && LandscapeEdMode->CurrentToolMode)
28   Объявляет — const ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetCurrentEditLayerConst();
29   Вызывает check(EditLayer != nullptr)
30   Объявляет — const bool bSupportsBPBrushes = EditLayer->SupportsBlueprintBrushes();
32   Объявляет — const FText EnabledToolTip = LOCTEXT("LandscapeBlueprintBrush_EnabledToolTip", "Selects the blueprint brush to apply to the current edit layer. Click on the landscape to apply it.");
33   Объявляет — const FText DisabledToolTip = FText::Format(LOCTEXT("LandscapeBlueprintBrush_DisabledToolTip", "Cannot add blueprint brush : the type of layer {0} ({1}) doesn't support blueprint brushes."), FText::FromName(EditLayer->GetName()), EditLayer->GetClass()->GetDisplayNameText());
36   Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_Blueprint = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, BlueprintBrush));
37   Вызывает ToolsCategory.AddProperty(PropertyHandle_Blueprint) .IsEnabled(bSupportsBPBrushes) .ToolTip(bSupportsBPBrushes ? EnabledToolTip : DisabledToolTip)
```

<a id="sym-1049912"></a>

## FLandscapeEditorDetailCustomization_Blueprint::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Blueprint.h, строка 18 · prototype

```
TSharedRef<IDetailCustomization> FLandscapeEditorDetailCustomization_Blueprint::MakeInstance()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049910)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1049913"></a>

## FLandscapeEditorDetailCustomization_Blueprint::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_Blueprint.h, строка 21 · prototype

```
void FLandscapeEditorDetailCustomization_Blueprint::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1049914"></a>

## FLandscapeEditorDetailCustomization_CopyPaste::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.cpp, строка 30 · function

```
TSharedRef<IDetailCustomization> FLandscapeEditorDetailCustomization_CopyPaste::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLandscapeEditorDetailCustomization_CopyPaste. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает MakeShareable(new FLandscapeEditorDetailCustomization_CopyPaste)
```

<a id="sym-1049915"></a>

## FLandscapeEditorDetailCustomization_CopyPaste::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.cpp, строка 36 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FLandscapeEditorDetailCustomization_CopyPaste::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 36–254

```
38 Если (!IsToolActive("CopyPaste"))
40   Завершает вызов без значения
45 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
47   Если (!LandscapeEdMode->UISettings->GizmoHeightmapFilenameString.IsEmpty())
49     Вызывает GenerateGuessDimensionList()
53 Объявляет — IDetailCategoryBuilder& ToolsCategory = DetailBuilder.EditCategory("Tool Settings");
55 Операция — ToolsCategory.AddCustomRow(LOCTEXT("CopyToGizmo", "Copy Data to Gizmo")) [ SNew(SButton) .ToolTipText(LOCTEXT("CopyToGizmo.Tooltip", "Copies the data within the gizmo bounds to the gizmo taking into account any masking from selected regions.")) .Text(LOCTEXT("CopyToGizmo", "Copy Data to Gizmo")) .HAlign(HAlign_Center) .OnClicked(this, &FLandscapeEditorDetailCustomization_CopyPaste::OnCopyToGizmoButtonClicked) ]
64 Операция — ToolsCategory.AddCustomRow(LOCTEXT("FitGizmoToSelection", "Fit Gizmo to Selected Regions")) [ SNew(SButton) .ToolTipText(LOCTEXT("FitGizmoToSelection.Tooltip", "Positions and resizes the gizmo so that it completely encompasses all region selections.")) .Text(LOCTEXT("FitGizmoToSelection", "Fit Gizmo to Selected Regions")) .HAlign(HAlign_Center) .OnClicked(this, &FLandscapeEditorDetailCustomization_CopyPaste::OnFitGizmoToSelectionButtonClicked) ]
73 Операция — ToolsCategory.AddCustomRow(LOCTEXT("FitHeightsToGizmo", "Fit Height Values to Gizmo Size")) [ SNew(SButton) .ToolTipText(LOCTEXT("FitHeightsToGizmo.Tooltip", "Scales the data in the gizmo to fit the gizmo's Z size")) .Text(LOCTEXT("FitHeightsToGizmo", "Fit Height Values to Gizmo Size")) .HAlign(HAlign_Center) .OnClicked(this, &FLandscapeEditorDetailCustomization_CopyPaste::OnFitHeightsToGizmoButtonClicked) ]
82 Операция — ToolsCategory.AddCustomRow(LOCTEXT("ClearGizmoData", "Clear Gizmo Data")) [ SNew(SButton) .ToolTipText(LOCTEXT("ClearGizmoData.Tooltip", "Clears the gizmo of any copied data.")) .Text(LOCTEXT("ClearGizmoData", "Clear Gizmo Data")) .HAlign(HAlign_Center) .OnClicked(this, &FLandscapeEditorDetailCustomization_CopyPaste::OnClearGizmoDataButtonClicked) ]
91 Объявляет — IDetailGroup& GizmoImportExportGroup = ToolsCategory.AddGroup("Gizmo Import / Export", LOCTEXT("ImportExportTitle", "Gizmo Import / Export"), true);
93 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_Heightmap = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, GizmoHeightmapFilenameString));
94 Вызывает DetailBuilder.HideProperty(PropertyHandle_Heightmap)
95 Операция — GizmoImportExportGroup.AddPropertyRow(PropertyHandle_Heightmap) .CustomWidget() .NameContent() [ PropertyHandle_Heightmap->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(250.0f) .MaxDesiredWidth(0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ PropertyHandle_Heightmap->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .AutoWidth() //.Padding(0,0,12,0) // Line up with the other properties due to having no reset to default button [ SNew(SButton) .ContentPadding(FMargin(4, 0)) .Text(NSLOCTEXT("UnrealEd", "GenericOpenDialog", "...")) .OnClicked(this, &FLandscapeEditorDetailCustomization_CopyPaste::OnGizmoHeightmapFilenameButtonClicked, PropertyHandle_Heightmap) ] ]
121 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_ImportSize = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, GizmoImportSize));
122 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_ImportSize_X = PropertyHandle_ImportSize->GetChildHandle("X").ToSharedRef();
123 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_ImportSize_Y = PropertyHandle_ImportSize->GetChildHandle("Y").ToSharedRef();
124 Вызывает DetailBuilder.HideProperty(PropertyHandle_ImportSize)
125 Операция — GizmoImportExportGroup.AddPropertyRow(PropertyHandle_ImportSize) .CustomWidget() .NameContent() [ PropertyHandle_ImportSize->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(250.0f) .MaxDesiredWidth(0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SNumericEntryBox<int32>) .LabelVAlign(VAlign_Center) .Font(DetailBuilder.GetDetailFont()) .MinValue(1) .MaxValue(8192) .MinSliderValue(1) .MaxSliderValue(8192) .AllowSpin(true) .UndeterminedString(NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")) .Value_Static(&FLandscapeEditorDetailCustomization_Base::OnGetValue<int32>, PropertyHandle_ImportSize_X) .OnValueChanged_Static(&FLandscapeEditorDetailCustomization_Base::OnValueChanged<int32>, PropertyHandle_ImportSize_X) .OnValueCommitted_Static(&FLandscapeEditorDetailCustomization_Base::OnValueCommitted<int32>, PropertyHandle_ImportSize_X) .IsEnabled(this, &FLandscapeEditorDetailCustomization_CopyPaste::GetGizmoGuessSizeButtonIsEnabled) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(FText::FromString(FString().AppendChar(0xD7))) // Multiply sign ] + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SNumericEntryBox<int32>) .LabelVAlign(VAlign_Center) .Font(DetailBuilder.GetDetailFont()) .MinValue(1) .MaxValue(8192) .MinSliderValue(1) .MaxSliderValue(8192) .AllowSpin(true) .UndeterminedString(NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")) .Value_Static(&FLandscapeEditorDetailCustomization_Base::OnGetValue<int32>, PropertyHandle_ImportSize_Y) .OnValueChanged_Static(&FLandscapeEditorDetailCustomization_Base::OnValueChanged<int32>, PropertyHandle_ImportSize_Y) .OnValueCommitted_Static(&FLandscapeEditorDetailCustomization_Base::OnValueCommitted<int32>, PropertyHandle_ImportSize_Y) .IsEnabled(this, &FLandscapeEditorDetailCustomization_CopyPaste::GetGizmoGuessSizeButtonIsEnabled) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ForegroundColor(FSlateColor::UseForeground()) .CollapseMenuOnParentFocus(true) .IsEnabled(this, &FLandscapeEditorDetailCustomization_CopyPaste::GetGizmoGuessSizeButtonIsEnabled) .ToolTipText(LOCTEXT("GuessSizeGizmoData.Tooltip", "Generated possible size from the specified file to import. If your size is not include, please fill the values manually.")) .MenuContent() [ SNew(SListView<TSharedPtr<FString>>) .ListItemsSource(&GuessedDimensionComboList) .SelectionMode(ESelectionMode::Type::Single) .OnGenerateRow_Lambda([](TSharedPtr<FString> InItem, const TSharedRef<STableViewBase>& Owner) { return SNew(STableRow<TSharedPtr<FString>>, Owner) .Padding(FMargin(16, 4, 16, 4)) [ SNew(STextBlock).Text(FText::FromString(*InItem)) ]; }) .OnSelectionChanged_Lambda([this](TSharedPtr<FString> InItem, ESelectInfo::Type) { if (InItem.IsValid()) { CurrentGuessedDimension = *InItem.Get(); TArray<FString> SeparatedValues; CurrentGuessedDimension.ParseIntoArray(SeparatedValues, TEXT(" ")); check(SeparatedValues.Num() == 3); // it should contain Number1 x Number2 int32 FirstNumber = FCString::Atoi(*SeparatedValues[0]); int32 SecondNumber = FCString::Atoi(*SeparatedValues[2]); FEdModeLandscape* LandscapeEdMode = GetEditorMode(); if (LandscapeEdMode != nullptr) { LandscapeEdMode->UISettings->GizmoImportSize.X = FirstNumber; LandscapeEdMode->UISettings->GizmoImportSize.Y = SecondNumber; } } }) ] ] ]
230 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_ImportTargetLayers = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, GizmoImportLayers));
231 Вызывает DetailBuilder.HideProperty(PropertyHandle_ImportTargetLayers)
232 Вызывает GizmoImportExportGroup.AddPropertyRow(PropertyHandle_ImportTargetLayers)
234 Операция — GizmoImportExportGroup.AddWidgetRow() .FilterString(LOCTEXT("GizmoImportExport", "ImportExport")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("GizmoImport", "Import")) .IsEnabled(this, &FLandscapeEditorDetailCustomization_CopyPaste::GetGizmoImportButtonIsEnabled) .OnClicked(this, &FLandscapeEditorDetailCustomization_CopyPaste::OnGizmoImportButtonClicked) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("GizmoExport", "Export")) .OnClicked(this, &FLandscapeEditorDetailCustomization_CopyPaste::OnGizmoExportButtonClicked) ] ]
```

<a id="sym-1049916"></a>

## FLandscapeEditorDetailCustomization_CopyPaste::CustomizeDetails::__anonfc484fcc0102

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.cpp, строка 197 · function

```
FLandscapeEditorDetailCustomization_CopyPaste::CustomizeDetails::__anonfc484fcc0102(TSharedPtr<FString> InItem, const TSharedRef<STableViewBase>& Owner)
```

Лямбда AST · строки 197–203

```
196 Захват лямбды — []
198 Возвращает SNew(STableRow<TSharedPtr<FString>>, Owner) .Padding(FMargin(16, 4, 16, 4)) [ SNew(STextBlock).Text(FText::FromString(*InItem)) ]
```

<a id="sym-1049917"></a>

## FLandscapeEditorDetailCustomization_CopyPaste::CustomizeDetails::__anonfc484fcc0202

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.cpp, строка 205 · function

```
FLandscapeEditorDetailCustomization_CopyPaste::CustomizeDetails::__anonfc484fcc0202(TSharedPtr<FString> InItem, ESelectInfo::Type)
```

Лямбда AST · строки 205–225

```
204 Захват лямбды — [this]
206 Если (InItem.IsValid())
208   Записывает в CurrentGuessedDimension значение *InItem.Get()
210   Объявляет — TArray<FString> SeparatedValues;
211   Вызывает CurrentGuessedDimension.ParseIntoArray(SeparatedValues, TEXT(" "))
213   Вызывает check(SeparatedValues.Num() == 3)
215   Объявляет — int32 FirstNumber = FCString::Atoi(*SeparatedValues[0]);
216   Объявляет — int32 SecondNumber = FCString::Atoi(*SeparatedValues[2]);
218   Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
219   Если (LandscapeEdMode != nullptr)
221     Записывает в LandscapeEdMode->UISettings->GizmoImportSize.X значение FirstNumber
222     Записывает в LandscapeEdMode->UISettings->GizmoImportSize.Y значение SecondNumber
```

<a id="sym-1049918"></a>

## FLandscapeEditorDetailCustomization_CopyPaste::OnCopyToGizmoButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.cpp, строка 257 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply FLandscapeEditorDetailCustomization_CopyPaste::OnCopyToGizmoButtonClicked()
```

AST · строки 257–266

```
259 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
260 Если (LandscapeEdMode != nullptr)
262   Вызывает LandscapeEdMode->CopyDataToGizmo()
265 Возвращает FReply::Handled()
```

<a id="sym-1049919"></a>

## FLandscapeEditorDetailCustomization_CopyPaste::OnFitGizmoToSelectionButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.cpp, строка 268 · function

```
FReply FLandscapeEditorDetailCustomization_CopyPaste::OnFitGizmoToSelectionButtonClicked()
```

AST · строки 268–283

```
270 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
271 Если (LandscapeEdMode != nullptr)
273   Объявляет — ALandscapeGizmoActiveActor* Gizmo = LandscapeEdMode->UISettings->CurrentGizmoActor.Get();
274   Если (Gizmo && Gizmo->TargetLandscapeInfo.IsValid())
276     Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeGizmo_FitToSelection", "Fit gizmo size to selection"));
277     Вызывает Gizmo->Modify()
278     Вызывает Gizmo->FitToSelection()
282 Возвращает FReply::Handled()
```

<a id="sym-1049920"></a>

## FLandscapeEditorDetailCustomization_CopyPaste::OnFitHeightsToGizmoButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.cpp, строка 285 · function

```
FReply FLandscapeEditorDetailCustomization_CopyPaste::OnFitHeightsToGizmoButtonClicked()
```

AST · строки 285–300

```
287 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
288 Если (LandscapeEdMode != nullptr)
290   Объявляет — ALandscapeGizmoActiveActor* Gizmo = LandscapeEdMode->UISettings->CurrentGizmoActor.Get();
291   Если (Gizmo && Gizmo->TargetLandscapeInfo.IsValid())
293     Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeGizmo_FitMinMaxHeight", "Set gizmo height to fix contained data"));
294     Вызывает Gizmo->Modify()
295     Вызывает Gizmo->FitMinMaxHeight()
299 Возвращает FReply::Handled()
```

<a id="sym-1049921"></a>

## FLandscapeEditorDetailCustomization_CopyPaste::OnClearGizmoDataButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.cpp, строка 302 · function

```
FReply FLandscapeEditorDetailCustomization_CopyPaste::OnClearGizmoDataButtonClicked()
```

AST · строки 302–315

```
304 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
305 Если (LandscapeEdMode != nullptr)
307   Объявляет — ALandscapeGizmoActiveActor* Gizmo = LandscapeEdMode->UISettings->CurrentGizmoActor.Get();
308   Если (Gizmo && Gizmo->TargetLandscapeInfo.IsValid())
310     Вызывает Gizmo->ClearGizmoData()
314 Возвращает FReply::Handled()
```

<a id="sym-1049922"></a>

## FLandscapeEditorDetailCustomization_CopyPaste::OnGizmoHeightmapFilenameButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.cpp, строка 317 · function

```
FReply FLandscapeEditorDetailCustomization_CopyPaste::OnGizmoHeightmapFilenameButtonClicked(TSharedRef<IPropertyHandle> HeightmapPropertyHandle)
```

AST · строки 317–355

```
319 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
320 Если (LandscapeEdMode != nullptr)
323   Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
324   Если (DesktopPlatform != nullptr)
326     Объявляет — TArray<FString> OpenFilenames;
327     Объявляет — bool bOpened = DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), NSLOCTEXT("UnrealEd", "Import", "Import").ToString(), LandscapeEdMode->UISettings->LastImportPath, TEXT(""), TEXT("Raw Heightmap files (*.raw,*.r16)|*.raw;*.r16|All files (*.*)|*.*"), EFileDialogFlags::None, OpenFilenames);
336     Если (bOpened)
338       Объявляет — FString CurrentValue;
339       Вызывает HeightmapPropertyHandle->GetValue(CurrentValue)
341       Если (!CurrentValue.Equals(OpenFilenames[0]))
343         Вызывает HeightmapPropertyHandle->SetValue(OpenFilenames[0])
344         Записывает в LandscapeEdMode->UISettings->LastImportPath значение FPaths::GetPath(OpenFilenames[0])
345         Записывает в LandscapeEdMode->UISettings->GizmoImportSize.X значение 0
346         Записывает в LandscapeEdMode->UISettings->GizmoImportSize.Y значение 0
348         Вызывает GenerateGuessDimensionList()
354 Возвращает FReply::Handled()
```

<a id="sym-1049923"></a>

## FLandscapeEditorDetailCustomization_CopyPaste::GetGizmoImportButtonIsEnabled

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.cpp, строка 357 · function

```
bool FLandscapeEditorDetailCustomization_CopyPaste::GetGizmoImportButtonIsEnabled() const
```

AST · строки 357–369

```
359 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
360 Если (LandscapeEdMode != nullptr)
362   Если (!LandscapeEdMode->UISettings->GizmoHeightmapFilenameString.IsEmpty() && LandscapeEdMode->UISettings->GizmoImportSize != FIntPoint(0, 0))
364     Возвращает true
368 Возвращает false
```

<a id="sym-1049924"></a>

## FLandscapeEditorDetailCustomization_CopyPaste::GetGizmoGuessSizeButtonIsEnabled

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.cpp, строка 371 · function

```
bool FLandscapeEditorDetailCustomization_CopyPaste::GetGizmoGuessSizeButtonIsEnabled() const
```

AST · строки 371–383

```
373 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
374 Если (LandscapeEdMode != nullptr)
376   Если (!LandscapeEdMode->UISettings->GizmoHeightmapFilenameString.IsEmpty())
378     Возвращает true
382 Возвращает false
```

<a id="sym-1049925"></a>

## FLandscapeEditorDetailCustomization_CopyPaste::GenerateGuessDimensionList

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.cpp, строка 385 · function

```
void FLandscapeEditorDetailCustomization_CopyPaste::GenerateGuessDimensionList()
```

AST · строки 385–469

```
387 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
389 Если (LandscapeEdMode != nullptr)
391   Вызывает check(!LandscapeEdMode->UISettings->GizmoHeightmapFilenameString.IsEmpty())
393   Объявляет — int64 GizmoFileSize = IFileManager::Get().FileSize(*LandscapeEdMode->UISettings->GizmoHeightmapFilenameString) / 2;
394   Объявляет — TMap<uint32, int32> PrimeNumberCount;
396   Если (GizmoFileSize != INDEX_NONE)
398     Объявляет — int64 InitialGizmoDimension = GizmoFileSize;
399     Объявляет — int64 MaxGizmoDimension = InitialGizmoDimension;
401     Цикл — for (int32 i = 2; i <= MaxGizmoDimension; ++i)
403       Объявляет — int32 Count = 0;
405       Цикл с условием — while (MaxGizmoDimension % i == 0)
407         Операция — ++Count
408         Обновляет MaxGizmoDimension операцией /= с i
411       Если (Count > 0)
413         Вызывает PrimeNumberCount.Add(i, Count)
417     Объявляет — TArray<uint32> FinalValuesLeft;
418     Объявляет — TArray<uint32> PreviousIterValues;
419     Вызывает PreviousIterValues.Add(1)
421     Цикл — for (TMap<uint32, int32>::TIterator It(PrimeNumberCount); It; ++It)
423       Объявляет — TArray<uint32> CurrentValues;
424       Цикл — for (int32 i = 0; i <= It.Value(); ++i)
426         Вызывает CurrentValues.Add(static_cast<uint32>(FMath::Pow(static_cast<float>(It.Key()), i)))
429       Цикл — for (int32 i = 0; i < PreviousIterValues.Num(); ++i)
431         Цикл — for (int32 j = 0; j < CurrentValues.Num(); ++j)
433           Объявляет — int32 Value = PreviousIterValues[i] * CurrentValues[j];
435           Если (Value > 0)
437             Вызывает FinalValuesLeft.AddUnique(Value)
442       Записывает в PreviousIterValues значение FinalValuesLeft
445     Вызывает FinalValuesLeft.Sort()
447     Объявляет — TArray<uint32> FinalValuesRight;
449     Цикл — for (int32 i = 0; i < FinalValuesLeft.Num(); ++i)
451       Вызывает FinalValuesRight.Add(static_cast<uint32>(InitialGizmoDimension / FinalValuesLeft[i]))
454     Вызывает GuessedDimensionComboList.Empty(FinalValuesLeft.Num())
456     Цикл — for (int32 i = 0; i < FinalValuesLeft.Num(); ++i)
458       Объявляет — float LeftValue = (float)FinalValuesLeft[i];
459       Объявляет — float RightValue = (float)FinalValuesRight[i];
462       Если ((LeftValue <= RightValue && LeftValue / RightValue > 0.001f) || (LeftValue > RightValue && RightValue / LeftValue > 0.001f))
464         Вызывает GuessedDimensionComboList.Add(MakeShared<FString>(FString::Printf(TEXT("%d x %d"), FinalValuesLeft[i], FinalValuesRight[i])))
```

<a id="sym-1049926"></a>

## FLandscapeEditorDetailCustomization_CopyPaste::OnGizmoImportButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.cpp, строка 471 · function

```
FReply FLandscapeEditorDetailCustomization_CopyPaste::OnGizmoImportButtonClicked()
```

AST с фрагментами · строки 471–542

```
473 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
474 Если (LandscapeEdMode != nullptr)
476   Объявляет — ALandscapeGizmoActiveActor* Gizmo = LandscapeEdMode->UISettings->CurrentGizmoActor.Get();
477   Если (Gizmo)
479     Объявляет — TArray<uint8> Data;
481     Вызывает FFileHelper::LoadFileToArray(Data, *LandscapeEdMode->UISettings->GizmoHeightmapFilenameString)
483     Если (Data.Num() <= 0 || Data.Num() != (LandscapeEdMode->UISettings->GizmoImportSize.X * LandscapeEdMode->UISettings->GizmoImportSize.Y * sizeof(uint16)))
486       Объявляет — const FText MessageFormat = NSLOCTEXT("UnrealEd", "LandscapeImport_BadHeightmapSize", "File size does not match.\nExpected {0} entries but file contains {1}.");
487       Объявляет — const FText Message = FText::Format(MessageFormat, FText::AsNumber(LandscapeEdMode->UISettings->GizmoImportSize.X * LandscapeEdMode->UISettings->GizmoImportSize.Y), FText::AsNumber(Data.Num() / 2));
490       Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message)
491       Возвращает FReply::Handled()
494     Объявляет — TArray<ULandscapeLayerInfoObject*> LayerInfos;
495     Объявляет — TArray<TArray<uint8> > LayerDataArrays;
496     Объявляет — TArray<uint8*> LayerDataPtrs;
498     Цикл — for (int32 TargetLayerIndex = 0; TargetLayerIndex < LandscapeEdMode->UISettings->GizmoImportLayers.Num(); TargetLayerIndex++)
500       Объявляет — const FGizmoImportLayer& TargetLayer = LandscapeEdMode->UISettings->GizmoImportLayers[TargetLayerIndex];
501       Объявляет — FString TargetLayerName = TargetLayer.LayerName.Replace(TEXT(" "), TEXT(""));
502       Если (TargetLayerName.IsEmpty() && !TargetLayer.bNoImport)
504         Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(NSLOCTEXT("UnrealEd", "LandscapeImport_BadTargetLayerName", "You must enter a name for the target layer being imported from {0}."), FText::FromString(TargetLayer.LayerFilename)))
506         Возвращает FReply::Handled()
509       Если (!TargetLayer.LayerFilename.IsEmpty() && !TargetLayer.bNoImport)
511         Объявляет — TArray<uint8>* LayerData = new(LayerDataArrays)(TArray<uint8>);
512         Вызывает FFileHelper::LoadFileToArray(*LayerData, *TargetLayer.LayerFilename)
514         Если (LayerData->Num() != (LandscapeEdMode->UISettings->GizmoImportSize.X * LandscapeEdMode->UISettings->GizmoImportSize.Y))
516           Объявляет — const FText MessageFormat = NSLOCTEXT("UnrealEd", "LandscapeImport_BadTargetLayerSize", "Target Layer {0} file size does not match.\nExpected {1} entries but file contains {2}.");
517           Объявляет — const FText Message = FText::Format(MessageFormat, FText::FromString(TargetLayer.LayerFilename), FText::AsNumber(LandscapeEdMode->UISettings->GizmoImportSize.X * LandscapeEdMode->UISettings->GizmoImportSize.Y), FText::AsNumber(LayerData->Num()));
521           Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message)
522           Возвращает FReply::Handled()
525         Если (ULandscapeLayerInfoObject* LayerInfoObject = LandscapeEdMode->CurrentToolTarget.LandscapeInfo->GetLayerInfoByName(FName(*TargetLayerName)))
527           Вызывает LayerInfos.Add(LayerInfoObject)
528           Вызывает LayerDataPtrs.Add(&(*LayerData)[0])
533     Вызывает Gizmo->Import(LandscapeEdMode->UISettings->GizmoImportSize.X, LandscapeEdMode->UISettings->GizmoImportSize.Y, (uint16*)Data.GetData(), LayerInfos, LayerDataPtrs.Num() ? LayerDataPtrs.GetData() : nullptr)
536     Вызывает GEditor->SelectNone(false, true)
537     Вызывает GEditor->SelectActor(Gizmo, true, false, true)
541 Возвращает FReply::Handled()
```

<a id="sym-1049927"></a>

## FLandscapeEditorDetailCustomization_CopyPaste::OnGizmoExportButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.cpp, строка 544 · function

```
FReply FLandscapeEditorDetailCustomization_CopyPaste::OnGizmoExportButtonClicked()
```

AST · строки 544–630

```
546 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
547 Если (LandscapeEdMode != nullptr)
549   Объявляет — ALandscapeGizmoActiveActor* Gizmo = LandscapeEdMode->UISettings->CurrentGizmoActor.Get();
550   Если (Gizmo && Gizmo->TargetLandscapeInfo.IsValid() && Gizmo->SelectedData.Num())
552     Объявляет — int32 TargetIndex = -1;
553     Объявляет — ULandscapeInfo* LandscapeInfo = Gizmo->TargetLandscapeInfo.Get();
554     Объявляет — TArray<FString> Filenames;
557     Объявляет — TSet<ULandscapeLayerInfoObject*> LayerInfoSet;
558     Цикл — for (int32 i = 0; i < Gizmo->LayerInfos.Num(); i++)
560       Если (LandscapeEdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Weightmap && LandscapeEdMode->CurrentToolTarget.LayerInfo == Gizmo->LayerInfos[i])
562         Записывает в TargetIndex значение i
564       Вызывает LayerInfoSet.Add(Gizmo->LayerInfos[i])
567     Цикл — for (int32 i = -1; i < Gizmo->LayerInfos.Num(); i++)
569       Если (!LandscapeEdMode->UISettings->bApplyToAllTargets && i != TargetIndex)
571         Переходит к следующей итерации — continue;
573       Объявляет — FString SaveDialogTitle;
574       Объявляет — FString DefaultFilename;
575       Объявляет — FString FileTypes;
577       Если (i < 0)
579         Если (!(Gizmo->DataType & LGT_Height))
581           Переходит к следующей итерации — continue;
583         Записывает в SaveDialogTitle значение NSLOCTEXT("UnrealEd", "LandscapeExport_HeightmapFilename", "Choose filename for Heightmap Export").ToString()
584         Записывает в DefaultFilename значение TEXT("Heightmap.raw")
585         Записывает в FileTypes значение TEXT("Heightmap .raw files|*.raw|Heightmap .r16 files|*.r16|All files|*.*")
587       Иначе
589         Если (!(Gizmo->DataType & LGT_Weight))
591           Переходит к следующей итерации — continue;
594         Объявляет — FName LayerName = Gizmo->LayerInfos[i]->GetLayerName();
595         Записывает в SaveDialogTitle значение FText::Format(NSLOCTEXT("UnrealEd", "LandscapeExport_LayerFilename", "Choose filename for Layer {0} Export"), FText::FromString(LayerName.ToString())).ToString()
596         Записывает в DefaultFilename значение FString::Printf(TEXT("%s.raw"), *LayerName.ToString())
597         Записывает в FileTypes значение TEXT("Layer .raw files|*.raw|Layer .r8 files|*.r8|All files|*.*")
600       Объявляет — TArray<FString> SaveFilenames;
601       Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
602       Объявляет — bool bSave = false;
603       Если (DesktopPlatform)
605         Записывает в bSave значение DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), SaveDialogTitle, LandscapeEdMode->UISettings->LastImportPath, DefaultFilename, FileTypes, EFileDialogFlags::None, SaveFilenames )
616       Если (!bSave)
618         Возвращает FReply::Handled()
621       Вызывает Filenames.Add(SaveFilenames[0])
622       Записывает в LandscapeEdMode->UISettings->LastImportPath значение FPaths::GetPath(SaveFilenames[0])
625     Вызывает Gizmo->Export(TargetIndex, Filenames)
629 Возвращает FReply::Handled()
```

<a id="sym-1049928"></a>

## FLandscapeEditorStructCustomization_FGizmoImportLayer::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.cpp, строка 634 · function

```
TSharedRef<IPropertyTypeCustomization> FLandscapeEditorStructCustomization_FGizmoImportLayer::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLandscapeEditorStructCustomization_FGizmoImportLayer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 634–637

```
636 Возвращает MakeShareable(new FLandscapeEditorStructCustomization_FGizmoImportLayer)
```

<a id="sym-1049929"></a>

## FLandscapeEditorStructCustomization_FGizmoImportLayer::CustomizeHeader

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.cpp, строка 639 · function

```
void FLandscapeEditorStructCustomization_FGizmoImportLayer::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 639–641

```
640 Пустое тело функции.
```

<a id="sym-1049930"></a>

## FLandscapeEditorStructCustomization_FGizmoImportLayer::CustomizeChildren

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.cpp, строка 643 · function

```
void FLandscapeEditorStructCustomization_FGizmoImportLayer::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 643–674

```
645 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_LayerFilename = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGizmoImportLayer, LayerFilename)).ToSharedRef();
646 Операция — ChildBuilder.AddProperty(PropertyHandle_LayerFilename) .CustomWidget() .NameContent() [ PropertyHandle_LayerFilename->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(250.0f) .MaxDesiredWidth(0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ PropertyHandle_LayerFilename->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .AutoWidth() //.Padding(0,0,12,0) // Line up with the other properties due to having no reset to default button [ SNew(SButton) .ContentPadding(FMargin(4, 0)) .Text(NSLOCTEXT("UnrealEd", "GenericOpenDialog", "...")) .OnClicked(this, &FLandscapeEditorStructCustomization_FGizmoImportLayer::OnGizmoImportLayerFilenameButtonClicked, PropertyHandle_LayerFilename) ] ]
672 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_LayerName = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGizmoImportLayer, LayerName)).ToSharedRef();
673 Вызывает ChildBuilder.AddProperty(PropertyHandle_LayerName)
```

<a id="sym-1049931"></a>

## FLandscapeEditorStructCustomization_FGizmoImportLayer::OnGizmoImportLayerFilenameButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.cpp, строка 676 · function

```
FReply FLandscapeEditorStructCustomization_FGizmoImportLayer::OnGizmoImportLayerFilenameButtonClicked(TSharedRef<IPropertyHandle> PropertyHandle_LayerFilename)
```

AST · строки 676–706

```
678 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
679 Если (!LandscapeEdMode)
681   Возвращает FReply::Handled()
685 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
686 Если (DesktopPlatform != nullptr)
688   Объявляет — TArray<FString> OpenFilenames;
689   Объявляет — bool bOpened = DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), NSLOCTEXT("UnrealEd", "Import", "Import").ToString(), LandscapeEdMode->UISettings->LastImportPath, TEXT(""), TEXT("Raw Layer files (*.raw,*.r16)|*.raw;*.r16|All files (*.*)|*.*"), EFileDialogFlags::None, OpenFilenames);
698   Если (bOpened)
700     Вызывает PropertyHandle_LayerFilename->SetValue(OpenFilenames[0])
701     Записывает в LandscapeEdMode->UISettings->LastImportPath значение FPaths::GetPath(OpenFilenames[0])
705 Возвращает FReply::Handled()
```

<a id="sym-1049932"></a>

## FLandscapeEditorDetailCustomization_CopyPaste::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.h, строка 22 · prototype

```
TSharedRef<IDetailCustomization> FLandscapeEditorDetailCustomization_CopyPaste::MakeInstance()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049914)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1049933"></a>

## FLandscapeEditorDetailCustomization_CopyPaste::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.h, строка 25 · prototype

```
void FLandscapeEditorDetailCustomization_CopyPaste::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1049934"></a>

## FLandscapeEditorDetailCustomization_CopyPaste::OnCopyToGizmoButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.h, строка 28 · prototype

```
FReply FLandscapeEditorDetailCustomization_CopyPaste::OnCopyToGizmoButtonClicked()
```

Реализация для этой записи пока не установлена.

<a id="sym-1049935"></a>

## FLandscapeEditorDetailCustomization_CopyPaste::OnFitGizmoToSelectionButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.h, строка 29 · prototype

```
FReply FLandscapeEditorDetailCustomization_CopyPaste::OnFitGizmoToSelectionButtonClicked()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049919)

<a id="sym-1049936"></a>

## FLandscapeEditorDetailCustomization_CopyPaste::OnFitHeightsToGizmoButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.h, строка 30 · prototype

```
FReply FLandscapeEditorDetailCustomization_CopyPaste::OnFitHeightsToGizmoButtonClicked()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049920)

<a id="sym-1049937"></a>

## FLandscapeEditorDetailCustomization_CopyPaste::OnClearGizmoDataButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.h, строка 31 · prototype

```
FReply FLandscapeEditorDetailCustomization_CopyPaste::OnClearGizmoDataButtonClicked()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049921)

<a id="sym-1049938"></a>

## FLandscapeEditorDetailCustomization_CopyPaste::OnGizmoHeightmapFilenameButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.h, строка 32 · prototype

```
FReply FLandscapeEditorDetailCustomization_CopyPaste::OnGizmoHeightmapFilenameButtonClicked(TSharedRef<IPropertyHandle> HeightmapPropertyHandle)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049922)

<a id="sym-1049939"></a>

## FLandscapeEditorDetailCustomization_CopyPaste::GetGizmoImportButtonIsEnabled

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.h, строка 34 · prototype

```
bool FLandscapeEditorDetailCustomization_CopyPaste::GetGizmoImportButtonIsEnabled() const
```

[Разбор связанной реализации](symbols-1050.md#sym-1049923)

<a id="sym-1049940"></a>

## FLandscapeEditorDetailCustomization_CopyPaste::GetGizmoGuessSizeButtonIsEnabled

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.h, строка 35 · prototype

```
bool FLandscapeEditorDetailCustomization_CopyPaste::GetGizmoGuessSizeButtonIsEnabled() const
```

[Разбор связанной реализации](symbols-1050.md#sym-1049924)

<a id="sym-1049941"></a>

## FLandscapeEditorDetailCustomization_CopyPaste::OnGizmoImportButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.h, строка 37 · prototype

```
FReply FLandscapeEditorDetailCustomization_CopyPaste::OnGizmoImportButtonClicked()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049926)

<a id="sym-1049942"></a>

## FLandscapeEditorDetailCustomization_CopyPaste::OnGizmoExportButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.h, строка 38 · prototype

```
FReply FLandscapeEditorDetailCustomization_CopyPaste::OnGizmoExportButtonClicked()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049927)

<a id="sym-1049943"></a>

## FLandscapeEditorDetailCustomization_CopyPaste::GenerateGuessDimensionList

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.h, строка 44 · prototype

```
void FLandscapeEditorDetailCustomization_CopyPaste::GenerateGuessDimensionList()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049925)

<a id="sym-1049944"></a>

## FLandscapeEditorStructCustomization_FGizmoImportLayer::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.h, строка 50 · prototype

```
TSharedRef<IPropertyTypeCustomization> FLandscapeEditorStructCustomization_FGizmoImportLayer::MakeInstance()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049928)

<a id="sym-1049945"></a>

## FLandscapeEditorStructCustomization_FGizmoImportLayer::CustomizeHeader

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.h, строка 52 · prototype

```
void FLandscapeEditorStructCustomization_FGizmoImportLayer::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049929)

<a id="sym-1049946"></a>

## FLandscapeEditorStructCustomization_FGizmoImportLayer::CustomizeChildren

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.h, строка 53 · prototype

```
void FLandscapeEditorStructCustomization_FGizmoImportLayer::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049930)

<a id="sym-1049947"></a>

## FLandscapeEditorStructCustomization_FGizmoImportLayer::OnGizmoImportLayerFilenameButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_CopyPaste.h, строка 56 · prototype

```
FReply FLandscapeEditorStructCustomization_FGizmoImportLayer::OnGizmoImportLayerFilenameButtonClicked(TSharedRef<IPropertyHandle> PropertyHandle_LayerFilename)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049931)

<a id="sym-1049948"></a>

## FLandscapeEditLayerCustomizationCommon::GetEditorMode

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 17 · function

```
FEdModeLandscape * FLandscapeEditLayerCustomizationCommon::GetEditorMode()
```

AST · строки 17–20

```
19 Возвращает (FEdModeLandscape*)GLevelEditorModeTools().GetActiveMode(FBuiltinEditorModes::EM_Landscape)
```

<a id="sym-1049949"></a>

## FLandscapeEditLayerCustomizationCommon::CanDeleteLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 22 · function

```
bool FLandscapeEditLayerCustomizationCommon::CanDeleteLayer(int32 InLayerIndex,FText & OutReason) const
```

AST · строки 22–46

```
24 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
25 Объявляет — ALandscape* Landscape = LandscapeEdMode ? LandscapeEdMode->GetLandscape() : nullptr;
26 Если (!Landscape || Landscape->GetEditLayersConst().Num() <= 1)
28   Записывает в OutReason значение LOCTEXT("DeleteLayer_CantDeleteLastLayer", "The last layer cannot be deleted")
29   Возвращает false
32 Объявляет — const ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetEditLayerConst(InLayerIndex);
33 Если (EditLayer == nullptr)
35   Возвращает false
38 Если (EditLayer->IsLocked())
40   Записывает в OutReason значение LOCTEXT("DeleteLayer_CantDeleteLocked", "Cannot delete a locked edit layer")
41   Возвращает false
44 Записывает в OutReason значение LOCTEXT("DeleteLayer_CanDelete", "Delete the edit layer")
45 Возвращает true
```

<a id="sym-1049950"></a>

## FLandscapeEditLayerCustomizationCommon::DeleteLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 48 · function

```
void FLandscapeEditLayerCustomizationCommon::DeleteLayer(int32 InLayerIndex)
```

AST · строки 48–68

```
50 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
51 Объявляет — ALandscape* Landscape = LandscapeEdMode ? LandscapeEdMode->GetLandscape() : nullptr;
52 Если (Landscape && Landscape->GetEditLayersConst().Num() > 1)
54   Объявляет — const ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetEditLayerConst(InLayerIndex);
55   Если (EditLayer)
57     Объявляет — EAppReturnType::Type Result = FMessageDialog::Open(EAppMsgType::YesNo, FText::Format(LOCTEXT("Landscape_DeleteLayer_Message", "The layer {0} will be deleted.  Continue?"), FText::FromName(EditLayer->GetName())));
58     Если (Result == EAppReturnType::Yes)
60       Объявляет — const FScopedTransaction Transaction(LOCTEXT("Landscape_Layers_Delete", "Delete Layer"));
62       Вызывает Landscape->DeleteLayer(InLayerIndex)
63       Вызывает LandscapeEdMode->UpdateTargetList()
64       Вызывает LandscapeEdMode->RefreshDetailPanel()
```

<a id="sym-1049951"></a>

## FLandscapeEditLayerCustomizationCommon::CanCollapseLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 70 · function

```
bool FLandscapeEditLayerCustomizationCommon::CanCollapseLayer(int32 InLayerIndex,FText & OutReason) const
```

AST · строки 70–151

```
72 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
73 Объявляет — ALandscape* Landscape = LandscapeEdMode ? LandscapeEdMode->GetLandscape() : nullptr;
75 Если (Landscape == nullptr)
77   Записывает в OutReason значение LOCTEXT("Landscape_CollapseLayer_Reason_InvalidLandscape", "Landscape is invalid")
78   Возвращает false
81 Если (Landscape->GetEditLayersConst().Num() <= 1)
83   Записывает в OutReason значение LOCTEXT("Landscape_CollapseLayer_Reason_NotEnoughLayersToCollapse", "Not enough layers to do collapse")
84   Возвращает false
87 Если (InLayerIndex < 1)
89   Записывает в OutReason значение LOCTEXT("Landscape_CollapseLayer_Reason_CantCollapseBaseLayer", "Cannot collapse the first layer")
90   Возвращает false
93 Объявляет — const FLandscapeLayer* TopLayer = Landscape->GetLayerConst(InLayerIndex);
94 Объявляет — const FLandscapeLayer* BottomLayer = Landscape->GetLayerConst(InLayerIndex - 1);
95 Если ((TopLayer == nullptr) || (BottomLayer == nullptr))
97   Возвращает false
100 Объявляет — const ULandscapeEditLayerBase* TopEditLayer = LandscapeEdMode->GetEditLayerConst(InLayerIndex);
101 Объявляет — const ULandscapeEditLayerBase* BottomEditLayer = LandscapeEdMode->GetEditLayerConst(InLayerIndex - 1);
103 Вызывает check((TopEditLayer != nullptr) && (BottomEditLayer != nullptr))
105 Если (!TopEditLayer->SupportsCollapsingTo())
107   Записывает в OutReason значение FText::Format(LOCTEXT("Landscape_CollapseLayer_Reason_TopLayerDoesntSupportCollapsing", "Cannot collapse layer '{0}' onto layer '{1}'. The type of layer '{0}' ({2}) doesn't support collapsing to another one"), FText::FromName(TopEditLayer->GetName()), FText::FromName(BottomEditLayer->GetName()), TopEditLayer->GetClass()->GetDisplayNameText())
109   Возвращает false
112 Если (!BottomEditLayer->SupportsBeingCollapsedAway())
114   Записывает в OutReason значение FText::Format(LOCTEXT("Landscape_CollapseLayer_Reason_BottomLayerDoesntSupportCollapsing", "Cannot collapse layer '{0}' onto layer '{1}'. The type of layer '{1}' ({2}) doesn't support being collapsed away"), FText::FromName(TopEditLayer->GetName()), FText::FromName(BottomEditLayer->GetName()), BottomEditLayer->GetClass()->GetDisplayNameText())
116   Возвращает false
119 Если (TopEditLayer->IsLocked())
121   Записывает в OutReason значение FText::Format(LOCTEXT("Landscape_CollapseLayer_Reason_TopLayerIsLocked", "Cannot collapse layer '{0}' onto layer '{1}'. Layer '{0}' will be deleted in the operation but it is currently locked"), FText::FromName(TopEditLayer->GetName()), FText::FromName(BottomEditLayer->GetName()))
123   Возвращает false
126 Если (BottomEditLayer->IsLocked())
128   Записывает в OutReason значение FText::Format(LOCTEXT("Landscape_CollapseLayer_Reason_BottomLayerIsLocked", "Cannot collapse layer '{0}' onto layer '{1}'. Destination layer '{1}' is currently locked"), FText::FromName(TopEditLayer->GetName()), FText::FromName(BottomEditLayer->GetName()))
130   Возвращает false
134 Если (TopLayer->Brushes.Num() > 0)
136   Записывает в OutReason значение FText::Format(LOCTEXT("Landscape_CollapseLayer_Reason_TopLayerHasBrush", "Cannot collapse layer '{0}' onto layer '{1}'. Layer '{0}' contains brush(es)"), FText::FromName(TopEditLayer->GetName()), FText::FromName(BottomEditLayer->GetName()))
138   Возвращает false
141 Если (BottomLayer->Brushes.Num() > 0)
143   Записывает в OutReason значение FText::Format(LOCTEXT("Landscape_CollapseLayer_Reason_BottomLayerHasBrush", "Cannot collapse layer '{0}' onto layer '{1}'. Layer '{1}' contains brush(es)"), FText::FromName(TopEditLayer->GetName()), FText::FromName(BottomEditLayer->GetName()))
145   Возвращает false
148 Записывает в OutReason значение FText::Format(LOCTEXT("Landscape_CollapseLayer_Reason_Collapse", "Collapse layer '{0}' onto layer '{1}'"), FText::FromName(TopEditLayer->GetName()), FText::FromName(BottomEditLayer->GetName()))
150 Возвращает true
```

<a id="sym-1049952"></a>

## FLandscapeEditLayerCustomizationCommon::CollapseLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 153 · function

```
void FLandscapeEditLayerCustomizationCommon::CollapseLayer(int32 InLayerIndex)
```

AST · строки 153–176

```
155 Объявляет — FText Reason;
156 Вызывает check(CanCollapseLayer(InLayerIndex, Reason))
158 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
160   Объявляет — ALandscape* Landscape = LandscapeEdMode->GetLandscape();
161   Объявляет — const ULandscapeEditLayerBase* Layer = LandscapeEdMode->GetEditLayerConst(InLayerIndex);
162   Объявляет — const ULandscapeEditLayerBase* BaseLayer = LandscapeEdMode->GetEditLayerConst(InLayerIndex - 1);
164   Если (Landscape && Layer && BaseLayer)
166     Объявляет — EAppReturnType::Type Result = FMessageDialog::Open(EAppMsgType::YesNo, FText::Format(LOCTEXT("Landscape_CollapseLayer_Message", "The layer '{0}' will be collapsed into layer '{1}'.  Continue?"), FText::FromName(Layer->GetName()), FText::FromName(BaseLayer->GetName())));
167     Если (Result == EAppReturnType::Yes)
169       Объявляет — const FScopedTransaction Transaction(LOCTEXT("Landscape_Layers_Collapse", "Collapse Layer"));
170       Вызывает Landscape->CollapseLayer(InLayerIndex)
171       Вызывает OnLayerSelectionChanged(InLayerIndex - 1)
172       Вызывает LandscapeEdMode->RefreshDetailPanel()
```

<a id="sym-1049953"></a>

## FLandscapeEditLayerCustomizationCommon::CanCollapseAllLayers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 178 · function

```
bool FLandscapeEditLayerCustomizationCommon::CanCollapseAllLayers(FText & OutReason) const
```

AST · строки 178–228

```
180 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
181 Объявляет — ALandscape* Landscape = LandscapeEdMode ? LandscapeEdMode->GetLandscape() : nullptr;
182 Если (Landscape == nullptr)
184   Записывает в OutReason значение LOCTEXT("Landscape_CollapseLayer_Reason_InvalidLandscape", "Landscape is invalid")
185   Возвращает false
188 Если (Landscape->GetEditLayersConst().Num() <= 1)
190   Записывает в OutReason значение LOCTEXT("Landscape_CollapseLayer_Reason_NotEnoughLayersToCollapse", "Not enough layers to do collapse")
191   Возвращает false
194 Объявляет — const ULandscapeEditLayerBase* BaseEditLayer = Landscape->GetEditLayerConst(0);
195 Вызывает check(BaseEditLayer)
197 Если (!BaseEditLayer->SupportsBeingCollapsedAway())
199   Записывает в OutReason значение FText::Format(LOCTEXT("Landscape_CollapseAllLayers_Reason_DefaultLayerDoesntSupportCollapsing", "Cannot collapse all layers onto layer '{0}'. The type of layer '{1}' doesn't support being collapsed away"), FText::FromName(BaseEditLayer->GetName()), BaseEditLayer->GetClass()->GetDisplayNameText())
201   Возвращает false
204 Объявляет — TArray<FString> InvalidEditLayerNames;
205 Перебор — for (const ULandscapeEditLayerBase* EditLayer : Landscape->GetEditLayersConst())
207   Вызывает check(EditLayer != nullptr)
209   Если (EditLayer->IsLocked())
211     Вызывает InvalidEditLayerNames.Add(EditLayer->GetName().ToString())
215 Если (InvalidEditLayerNames.Num() > 0)
217   Объявляет — FFormatNamedArguments Args;
218   Вызывает Args.Add(TEXT("Count"), InvalidEditLayerNames.Num())
219   Вызывает Args.Add(TEXT("NameList"), FText::FromString(FString::Join(InvalidEditLayerNames, TEXT(", "))))
220   Записывает в OutReason значение FText::Format(LOCTEXT("Landscape_CollapseAllLayers_Reason_LayerLocked", "Cannot collapse all layers. '{NameList}' {Count}|plural(one=is,other=are) included in the collapse but {Count}|plural(one=is,other=are) locked."), Args)
222   Возвращает false
225 Записывает в OutReason значение FText::Format(LOCTEXT("Landscape_CollapseAllLayers_Reason_Collapse", "Collapse all layers into '{0}', preserving data while removing all Blueprint Brushes and hidden edit layer data."), FText::FromName(BaseEditLayer->GetName()))
227 Возвращает true
```

<a id="sym-1049954"></a>

## FLandscapeEditLayerCustomizationCommon::CollapseAllEditLayers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 230 · function

```
void FLandscapeEditLayerCustomizationCommon::CollapseAllEditLayers()
```

AST · строки 230–251

```
232 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
234   Объявляет — ALandscape* Landscape = LandscapeEdMode->GetLandscape();
235   Объявляет — const ULandscapeEditLayerBase* BaseLayer = LandscapeEdMode->GetEditLayerConst(0);
237   Если (Landscape && BaseLayer)
239     Объявляет — EAppReturnType::Type Result = FMessageDialog::Open(EAppMsgType::YesNo, FText::Format(LOCTEXT("Landscape_CollapseAllLayer_Message", "All edit layer data will be collapsed into layer '{0}'. Blueprint brushes and hidden edit layer data will be removed. Continue?"), FText::FromName(BaseLayer->GetName())));
242     Если (Result == EAppReturnType::Yes)
244       Объявляет — const FScopedTransaction Transaction(LOCTEXT("Landscape_Layers_Collapse_All", "Collapse All Layers"));
245       Вызывает Landscape->CollapseAllEditLayers()
246       Вызывает OnLayerSelectionChanged(0)
247       Вызывает LandscapeEdMode->RefreshDetailPanel()
```

<a id="sym-1049955"></a>

## FLandscapeEditLayerCustomizationCommon::CanToggleVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 253 · function

```
bool FLandscapeEditLayerCustomizationCommon::CanToggleVisibility(int32 InLayerIndex,FText & OutReason) const
```

AST · строки 253–273

```
255 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
257   Объявляет — const ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetEditLayerConst(InLayerIndex);
258   Если (EditLayer == nullptr)
260     Возвращает false
263   Если (EditLayer->IsLocked())
265     Записывает в OutReason значение LOCTEXT("ToggleVisibility_CantToggleLocked", "Cannot change the visibility of a locked edit layer")
266     Возвращает false
269   Записывает в OutReason значение LOCTEXT("ToggleVisibility_CanToggle", "Toggle the visibility of the edit layer")
272 Возвращает true
```

<a id="sym-1049956"></a>

## FLandscapeEditLayerCustomizationCommon::OnToggleVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 275 · function

```
FReply FLandscapeEditLayerCustomizationCommon::OnToggleVisibility(int32 InLayerIndex)
```

AST · строки 275–292

```
277 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
279   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Landscape_Layers_SetVisibility", "Set Layer Visibility"));
281   Если (ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetEditLayer(InLayerIndex))
283     Вызывает EditLayer->SetVisible(!EditLayer->IsVisible(), /*bInModify= */true)
285     Если (EditLayer->IsVisible())
287       Вызывает OnLayerSelectionChanged(InLayerIndex)
291 Возвращает FReply::Handled()
```

<a id="sym-1049957"></a>

## FLandscapeEditLayerCustomizationCommon::GetVisibilityBrushForLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 294 · function

```
const FSlateBrush * FLandscapeEditLayerCustomizationCommon::GetVisibilityBrushForLayer(int32 InLayerIndex) const
```

AST · строки 294–307

```
296 Объявляет — bool bIsVisible = false;
298 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
300   Если (const ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetEditLayerConst(InLayerIndex))
302     Записывает в bIsVisible значение EditLayer->IsVisible()
306 Возвращает bIsVisible ? FAppStyle::GetBrush("Level.VisibleIcon16x") : FAppStyle::GetBrush("Level.NotVisibleIcon16x")
```

<a id="sym-1049958"></a>

## FLandscapeEditLayerCustomizationCommon::OnLayerSelectionChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 309 · function

```
void FLandscapeEditLayerCustomizationCommon::OnLayerSelectionChanged(int32 InLayerIndex)
```

AST · строки 309–316

```
311 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode(); LandscapeEdMode && LandscapeEdMode->GetSelectedEditLayerIndex() != InLayerIndex)
313   Вызывает LandscapeEdMode->SetSelectedEditLayer(InLayerIndex)
314   Вызывает LandscapeEdMode->UpdateTargetList()
```

<a id="sym-1049959"></a>

## FLandscapeEditLayerCustomizationCommon::ShowOnlySelectedLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 318 · function

```
void FLandscapeEditLayerCustomizationCommon::ShowOnlySelectedLayer(int32 InLayerIndex)
```

AST · строки 318–328

```
320 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
321 Объявляет — ALandscape* Landscape = LandscapeEdMode ? LandscapeEdMode->GetLandscape() : nullptr;
322 Если (Landscape)
324   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ShowOnlySelectedLayer", "Show Only Selected Layer"));
325   Вызывает Landscape->ShowOnlySelectedLayer(InLayerIndex)
326   Вызывает OnLayerSelectionChanged(InLayerIndex)
```

<a id="sym-1049960"></a>

## FLandscapeEditLayerCustomizationCommon::ShowAllLayers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 330 · function

```
void FLandscapeEditLayerCustomizationCommon::ShowAllLayers()
```

AST · строки 330–339

```
332 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
333 Объявляет — ALandscape* Landscape = LandscapeEdMode ? LandscapeEdMode->GetLandscape() : nullptr;
334 Если (Landscape)
336   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ShowAllLayers", "Show All Layers"));
337   Вызывает Landscape->ShowAllLayers()
```

<a id="sym-1049961"></a>

## FLandscapeEditLayerCustomizationCommon::GetLayerAlpha

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 342 · function

```
TOptional<float> FLandscapeEditLayerCustomizationCommon::GetLayerAlpha(int32 InLayerIndex) const
```

AST · строки 342–353

```
344 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
346   Если (const ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetEditLayerConst(InLayerIndex))
348     Возвращает EditLayer->GetAlphaForTargetType(LandscapeEdMode->GetLandscapeToolTargetType())
352 Возвращает 1.0f
```

<a id="sym-1049962"></a>

## FLandscapeEditLayerCustomizationCommon::GetLayerAlphaMinValue

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 355 · function

```
float FLandscapeEditLayerCustomizationCommon::GetLayerAlphaMinValue() const
```

AST · строки 355–365

```
357 Если (const FEdModeLandscape* LandscapeEdMode = GetEditorMode(); LandscapeEdMode && LandscapeEdMode->GetLandscapeToolTargetType() == ELandscapeToolTargetType::Heightmap)
359   Возвращает -1.0f
361 Иначе
363   Возвращает 0.0f
```

<a id="sym-1049963"></a>

## FLandscapeEditLayerCustomizationCommon::CanSetLayerAlpha

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 367 · function

```
bool FLandscapeEditLayerCustomizationCommon::CanSetLayerAlpha(int32 InLayerIndex,FText & OutReason) const
```

AST · строки 367–398

```
369 Объявляет — const FEdModeLandscape* LandscapeEdMode = GetEditorMode();
371 Если (LandscapeEdMode == nullptr)
373   Возвращает false
376 Объявляет — const ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetEditLayerConst(InLayerIndex);
377 Если (EditLayer == nullptr)
379   Возвращает false
382 Если (!EditLayer->SupportsAlphaForTargetType(LandscapeEdMode->GetLandscapeToolTargetType()))
384   Записывает в OutReason значение FText::Format(LOCTEXT("SetLayerAlpha_LayerDoesntSupportAlpha", "Cannot change alpha : the type of layer {0} ({1}) doesn't support alpha"), FText::FromName(EditLayer->GetName()), EditLayer->GetClass()->GetDisplayNameText())
386   Возвращает false
390 Если (EditLayer->IsLocked())
392   Записывает в OutReason значение LOCTEXT("SetLayerAlpha_LayerIsLocked", "Cannot change the alpha of a locked edit layer")
393   Возвращает false
396 Записывает в OutReason значение LOCTEXT("SetLayerAlpha_CanSet", "Set the edit layer's alpha")
397 Возвращает true
```

<a id="sym-1049964"></a>

## FLandscapeEditLayerCustomizationCommon::SetLayerAlpha

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 400 · function

```
void FLandscapeEditLayerCustomizationCommon::SetLayerAlpha(float InAlpha,int32 InLayerIndex,bool bCommit,int32 InSliderIndex)
```

AST · строки 400–412

```
402 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
403 Если (LandscapeEdMode)
405   Если (ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetEditLayer(InLayerIndex))
407     Объявляет — FScopedTransaction Transaction(LOCTEXT("Landscape_Layers_SetAlpha", "Set Layer Alpha"), InSliderIndex == INDEX_NONE && bCommit);
409     Вызывает EditLayer->SetAlphaForTargetType(LandscapeEdMode->GetLandscapeToolTargetType(), InAlpha, /*bInModify = */true, bCommit ? EPropertyChangeType::ValueSet : EPropertyChangeType::Interactive)
```

<a id="sym-1049965"></a>

## FLandscapeEditLayerContextMenuCustomization_Base::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 414 · function

```
TSharedRef<IEditLayerCustomization> FLandscapeEditLayerContextMenuCustomization_Base::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLandscapeEditLayerContextMenuCustomization_Base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–417

```
416 Возвращает MakeShareable(new FLandscapeEditLayerContextMenuCustomization_Base)
```

<a id="sym-1049966"></a>

## FLandscapeEditLayerContextMenuCustomization_Base::CustomizeContextMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 419 · function

```
void FLandscapeEditLayerContextMenuCustomization_Base::CustomizeContextMenu(ULandscapeEditLayerBase * InEditLayer,FEditLayerCategoryToEntryMap & OutContextMenuEntryMap)
```

AST · строки 419–501

```
421 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
422 Объявляет — ALandscape* Landscape = LandscapeEdMode ? LandscapeEdMode->GetLandscape() : nullptr;
424 Если (Landscape && LandscapeEdMode && InEditLayer)
426   Объявляет — const int32 EditLayerIndex = Landscape->GetLayerIndex(InEditLayer->GetGuid());
428   Объявляет — const FName EditLayerCategory = FName("Edit Layers");
429   Записывает в OutContextMenuEntryMap.FindOrAdd(EditLayerCategory).SectionLabel значение LOCTEXT("LandscapeEditLayerContextMenuCommon.Heading", "Edit Layers")
432   Объявляет — FMenuEntryParams DeleteLayerEntry;
433   Записывает в DeleteLayerEntry.DirectActions значение FUIAction( FExecuteAction::CreateSP(this, &FLandscapeEditLayerContextMenuCustomization_Base::DeleteLayer, EditLayerIndex), FCanExecuteAction::CreateSPLambda(this, [this, EditLayerIndex] { FText Reason; return CanDeleteLayer(EditLayerIndex, Reason); }))
436   Записывает в DeleteLayerEntry.ToolTipOverride значение MakeAttributeLambda([this, EditLayerIndex] { FText Reason; CanDeleteLayer(EditLayerIndex, Reason); return Reason; })
440   Записывает в DeleteLayerEntry.LabelOverride значение LOCTEXT("DeleteLayer", "Delete")
442   Вызывает OutContextMenuEntryMap.FindOrAdd(EditLayerCategory).Entries.Add(DeleteLayerEntry)
445   Объявляет — FMenuEntryParams CollapseLayerEntry;
446   Записывает в CollapseLayerEntry.DirectActions значение FUIAction( FExecuteAction::CreateSP(this, &FLandscapeEditLayerContextMenuCustomization_Base::CollapseLayer, EditLayerIndex), FCanExecuteAction::CreateSPLambda(this, [this, EditLayerIndex] { FText Reason; return CanCollapseLayer(EditLayerIndex, Reason); }))
449   Записывает в CollapseLayerEntry.ToolTipOverride значение MakeAttributeSPLambda(this, [this, EditLayerIndex] { FText Reason; CanCollapseLayer(EditLayerIndex, Reason); return Reason; })
450   Записывает в CollapseLayerEntry.LabelOverride значение LOCTEXT("CollapseLayer", "Collapse")
452   Вызывает OutContextMenuEntryMap.FindOrAdd(EditLayerCategory).Entries.Add(CollapseLayerEntry)
455   Объявляет — FMenuEntryParams CollapseAllLayersEntry;
456   Записывает в CollapseAllLayersEntry.DirectActions значение FUIAction( FExecuteAction::CreateSP(this, &FLandscapeEditLayerContextMenuCustomization_Base::CollapseAllEditLayers), FCanExecuteAction::CreateSPLambda(this, [this, EditLayerIndex] { FText Reason; return CanCollapseAllLayers(Reason); }))
459   Записывает в CollapseAllLayersEntry.ToolTipOverride значение MakeAttributeSPLambda(this, [this, EditLayerIndex] { FText Reason; CanCollapseAllLayers(Reason); return Reason; })
460   Записывает в CollapseAllLayersEntry.LabelOverride значение LOCTEXT("CollapseAllLayers", "Collapse All Layers")
462   Вызывает OutContextMenuEntryMap.FindOrAdd(EditLayerCategory).Entries.Add(CollapseAllLayersEntry)
465   Объявляет — const FName VisibilityCategory = "Visibility";
466   Записывает в OutContextMenuEntryMap.FindOrAdd(VisibilityCategory).SectionLabel значение LOCTEXT("LandscapeEditLayerContextMenuVisibility.Heading", "Visibility")
469   Объявляет — FText VisibilityText = LOCTEXT("ShowSelected", "Show Selected");
470   Если (InEditLayer->IsVisible())
473     Записывает в VisibilityText значение LOCTEXT("HideSelected", "Hide Selected")
475   Объявляет — FMenuEntryParams VisibilityEntry;
476   Записывает в VisibilityEntry.LabelOverride значение VisibilityText
477   Записывает в VisibilityEntry.ToolTipOverride значение MakeAttributeSPLambda(this, [this, EditLayerIndex] { FText Reason; CanToggleVisibility(EditLayerIndex, Reason); return Reason; })
478   Записывает в VisibilityEntry.DirectActions значение FUIAction(FExecuteAction::CreateSPLambda(this, [this, EditLayerIndex] { OnToggleVisibility(EditLayerIndex); }), FCanExecuteAction::CreateSPLambda(this, [this, EditLayerIndex] { FText Reason; return CanToggleVisibility(EditLayerIndex, Reason); }))
481   Вызывает OutContextMenuEntryMap.FindOrAdd(VisibilityCategory).Entries.Add(VisibilityEntry)
484   Объявляет — FUIAction ShowOnlySelectedLayerAction = FUIAction(FExecuteAction::CreateSPLambda(this, [this, EditLayerIndex] { ShowOnlySelectedLayer(EditLayerIndex); }));
485   Объявляет — FMenuEntryParams ShowOnlyEntry;
486   Записывает в ShowOnlyEntry.LabelOverride значение LOCTEXT("ShowOnlySelected", "Show Only Selected")
487   Записывает в ShowOnlyEntry.ToolTipOverride значение LOCTEXT("ShowOnlySelectedLayerTooltip", "Show Only Selected Layer")
488   Записывает в ShowOnlyEntry.DirectActions значение ShowOnlySelectedLayerAction
490   Вызывает OutContextMenuEntryMap.FindOrAdd(VisibilityCategory).Entries.Add(ShowOnlyEntry)
493   Объявляет — FUIAction ShowAllLayersAction = FUIAction(FExecuteAction::CreateSP(this, &FLandscapeEditLayerContextMenuCustomization_Base::ShowAllLayers));
494   Объявляет — FMenuEntryParams ShowAllEntry;
495   Записывает в ShowAllEntry.LabelOverride значение LOCTEXT("ShowAllLayers", "Show All Layers")
496   Записывает в ShowAllEntry.ToolTipOverride значение LOCTEXT("ShowAllLayersTooltip", "Show All Layers")
497   Записывает в ShowAllEntry.DirectActions значение ShowAllLayersAction
499   Вызывает OutContextMenuEntryMap.FindOrAdd(VisibilityCategory).Entries.Add(ShowAllEntry)
```

<a id="sym-1049967"></a>

## FLandscapeEditLayerContextMenuCustomization_Base::CustomizeContextMenu::__anonbb13c98a0102

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 435 · function

```
FLandscapeEditLayerContextMenuCustomization_Base::CustomizeContextMenu::__anonbb13c98a0102
```

Лямбда AST · строки 435–435

```
435 Захват лямбды — [this, EditLayerIndex]
435 Объявляет — FText Reason;
435 Возвращает CanDeleteLayer(EditLayerIndex, Reason)
```

<a id="sym-1049968"></a>

## FLandscapeEditLayerContextMenuCustomization_Base::CustomizeContextMenu::__anonbb13c98a0202

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 436 · function

```
FLandscapeEditLayerContextMenuCustomization_Base::CustomizeContextMenu::__anonbb13c98a0202
```

Лямбда AST · строки 436–439

```
436 Захват лямбды — [this, EditLayerIndex]
437 Объявляет — FText Reason;
438 Вызывает CanDeleteLayer(EditLayerIndex, Reason)
439 Возвращает Reason
```

<a id="sym-1049969"></a>

## FLandscapeEditLayerContextMenuCustomization_Base::CustomizeContextMenu::__anonbb13c98a0302

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 448 · function

```
FLandscapeEditLayerContextMenuCustomization_Base::CustomizeContextMenu::__anonbb13c98a0302
```

Лямбда AST · строки 448–448

```
448 Захват лямбды — [this, EditLayerIndex]
448 Объявляет — FText Reason;
448 Возвращает CanCollapseLayer(EditLayerIndex, Reason)
```

<a id="sym-1049970"></a>

## FLandscapeEditLayerContextMenuCustomization_Base::CustomizeContextMenu::__anonbb13c98a0402

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 449 · function

```
FLandscapeEditLayerContextMenuCustomization_Base::CustomizeContextMenu::__anonbb13c98a0402
```

Лямбда AST · строки 449–449

```
449 Захват лямбды — [this, EditLayerIndex]
449 Объявляет — FText Reason;
449 Вызывает CanCollapseLayer(EditLayerIndex, Reason)
449 Возвращает Reason
```

<a id="sym-1049971"></a>

## FLandscapeEditLayerContextMenuCustomization_Base::CustomizeContextMenu::__anonbb13c98a0502

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 458 · function

```
FLandscapeEditLayerContextMenuCustomization_Base::CustomizeContextMenu::__anonbb13c98a0502
```

Лямбда AST · строки 458–458

```
458 Захват лямбды — [this, EditLayerIndex]
458 Объявляет — FText Reason;
458 Возвращает CanCollapseAllLayers(Reason)
```

<a id="sym-1049972"></a>

## FLandscapeEditLayerContextMenuCustomization_Base::CustomizeContextMenu::__anonbb13c98a0602

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 459 · function

```
FLandscapeEditLayerContextMenuCustomization_Base::CustomizeContextMenu::__anonbb13c98a0602
```

Лямбда AST · строки 459–459

```
459 Захват лямбды — [this, EditLayerIndex]
459 Объявляет — FText Reason;
459 Вызывает CanCollapseAllLayers(Reason)
459 Возвращает Reason
```

<a id="sym-1049973"></a>

## FLandscapeEditLayerContextMenuCustomization_Base::CustomizeContextMenu::__anonbb13c98a0702

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 477 · function

```
FLandscapeEditLayerContextMenuCustomization_Base::CustomizeContextMenu::__anonbb13c98a0702
```

Лямбда AST · строки 477–477

```
477 Захват лямбды — [this, EditLayerIndex]
477 Объявляет — FText Reason;
477 Вызывает CanToggleVisibility(EditLayerIndex, Reason)
477 Возвращает Reason
```

<a id="sym-1049974"></a>

## FLandscapeEditLayerContextMenuCustomization_Base::CustomizeContextMenu::__anonbb13c98a0802

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 478 · function

```
FLandscapeEditLayerContextMenuCustomization_Base::CustomizeContextMenu::__anonbb13c98a0802
```

Лямбда AST · строки 478–478

```
478 Захват лямбды — [this, EditLayerIndex]
478 Вызывает OnToggleVisibility(EditLayerIndex)
```

<a id="sym-1049975"></a>

## FLandscapeEditLayerContextMenuCustomization_Base::CustomizeContextMenu::__anonbb13c98a0902

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 479 · function

```
FLandscapeEditLayerContextMenuCustomization_Base::CustomizeContextMenu::__anonbb13c98a0902
```

Лямбда AST · строки 479–479

```
479 Захват лямбды — [this, EditLayerIndex]
479 Объявляет — FText Reason;
479 Возвращает CanToggleVisibility(EditLayerIndex, Reason)
```

<a id="sym-1049976"></a>

## FLandscapeEditLayerContextMenuCustomization_Base::CustomizeContextMenu::__anonbb13c98a0a02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 484 · function

```
FLandscapeEditLayerContextMenuCustomization_Base::CustomizeContextMenu::__anonbb13c98a0a02
```

Лямбда AST · строки 484–484

```
484 Захват лямбды — [this, EditLayerIndex]
484 Вызывает ShowOnlySelectedLayer(EditLayerIndex)
```

<a id="sym-1049977"></a>

## FLandscapeEditLayerContextMenuCustomization_Layer::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 503 · function

```
TSharedRef<IEditLayerCustomization> FLandscapeEditLayerContextMenuCustomization_Layer::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLandscapeEditLayerContextMenuCustomization_Layer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–506

```
505 Возвращает MakeShareable(new FLandscapeEditLayerContextMenuCustomization_Layer)
```

<a id="sym-1049978"></a>

## FLandscapeEditLayerContextMenuCustomization_Layer::CustomizeContextMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 508 · function

```
void FLandscapeEditLayerContextMenuCustomization_Layer::CustomizeContextMenu(ULandscapeEditLayerBase * InEditLayer,FEditLayerCategoryToEntryMap & OutContextMenuEntryMap)
```

AST · строки 508–545

```
510 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
511 Объявляет — ALandscape* Landscape = LandscapeEdMode ? LandscapeEdMode->GetLandscape() : nullptr;
512 Если (Landscape && LandscapeEdMode && InEditLayer)
514   Объявляет — const int32 EditLayerIndex = Landscape->GetLayerIndex(InEditLayer->GetGuid());
515   Объявляет — const FName BrushCategory = FName("Brushes");
516   Записывает в OutContextMenuEntryMap.FindOrAdd(BrushCategory).SectionLabel значение LOCTEXT("LandscapeEditLayerContextMenuBrushes.Heading", "Brushes")
519   Объявляет — const TArray<ALandscapeBlueprintBrushBase*>& Brushes = LandscapeEdMode->GetBrushList();
520   Объявляет — TArray<ALandscapeBlueprintBrushBase*> FilteredBrushes = Brushes.FilterByPredicate([](ALandscapeBlueprintBrushBase* Brush) { return Brush->GetOwningLandscape() == nullptr; });
523   Если (FilteredBrushes.Num() > 0 && InEditLayer->SupportsBlueprintBrushes())
525     Объявляет — FMenuEntryParams AssignBrushEntry;
526     Записывает в AssignBrushEntry.LabelOverride значение LOCTEXT("LandscapeEditorBrushAddSubMenu", "Assign Existing Brush")
527     Записывает в AssignBrushEntry.ToolTipOverride значение LOCTEXT("LandscapeEditorBrushAddSubMenuToolTip", "To modify the terrain, brushes need to be assigned to a landscape actor. Add the brush to this edit layer")
528     Записывает в AssignBrushEntry.bIsSubMenu значение true
529     Записывает в AssignBrushEntry.EntryBuilder значение FNewMenuDelegate::CreateSP(this, &FLandscapeEditLayerContextMenuCustomization_Layer::FillUnassignedBrushMenu, FilteredBrushes, EditLayerIndex)
531     Вызывает OutContextMenuEntryMap.FindOrAdd(BrushCategory).Entries.Add(AssignBrushEntry)
533   Иначе
535     Объявляет — FMenuEntryParams NoBrushEntry;
536     Операция — NoBrushEntry.LabelOverride = LOCTEXT("LandscapeEditorBrushNone", "None"), NoBrushEntry.ToolTipOverride = InEditLayer->SupportsBlueprintBrushes() ? LOCTEXT("LandscapeEditorBrushAllBrushActorsAssigned", "All Blueprint Brush actors are assigned to a landscape edit layer") : FText::Format(LOCTEXT("LandscapeEditorBrushUnsupported", "This layer's type ({0}) doesn't support blueprint brushes."), InEditLayer->GetClass()->GetDisplayNameText())
539     Записывает в NoBrushEntry.DirectActions значение FUIAction(FExecuteAction::CreateLambda([]() {}), FCanExecuteAction::CreateLambda([]() { return false; }))
542     Вызывает OutContextMenuEntryMap.FindOrAdd(BrushCategory).Entries.Add(NoBrushEntry)
```

<a id="sym-1049979"></a>

## FLandscapeEditLayerContextMenuCustomization_Layer::CustomizeContextMenu::__anonbb13c98a0b02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 520 · function

```
FLandscapeEditLayerContextMenuCustomization_Layer::CustomizeContextMenu::__anonbb13c98a0b02(ALandscapeBlueprintBrushBase* Brush)
```

Лямбда AST · строки 520–520

```
520 Захват лямбды — []
520 Возвращает Brush->GetOwningLandscape() == nullptr
```

<a id="sym-1049980"></a>

## FLandscapeEditLayerContextMenuCustomization_Layer::CustomizeContextMenu::__anonbb13c98a0c02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 539 · function

```
FLandscapeEditLayerContextMenuCustomization_Layer::CustomizeContextMenu::__anonbb13c98a0c02()
```

Лямбда AST · строки 539–539

```
539 Захват лямбды — []
539 Пустое тело функции.
```

<a id="sym-1049981"></a>

## FLandscapeEditLayerContextMenuCustomization_Layer::CustomizeContextMenu::__anonbb13c98a0d02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 540 · function

```
FLandscapeEditLayerContextMenuCustomization_Layer::CustomizeContextMenu::__anonbb13c98a0d02()
```

Лямбда AST · строки 540–540

```
540 Захват лямбды — []
540 Возвращает false
```

<a id="sym-1049982"></a>

## FLandscapeEditLayerContextMenuCustomization_Layer::FillUnassignedBrushMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 547 · function

```
void FLandscapeEditLayerContextMenuCustomization_Layer::FillUnassignedBrushMenu(FMenuBuilder & MenuBuilder,TArray<ALandscapeBlueprintBrushBase * > Brushes,int32 InLayerIndex)
```

AST · строки 547–554

```
549 Перебор — for (ALandscapeBlueprintBrushBase* Brush : Brushes)
551   Объявляет — FUIAction AddAction = FUIAction(FExecuteAction::CreateSP(this, &FLandscapeEditLayerContextMenuCustomization_Layer::AssignBrushToEditLayer, Brush, InLayerIndex));
552   Вызывает MenuBuilder.AddMenuEntry(FText::FromString(Brush->GetActorLabel()), FText(), FSlateIcon(), AddAction)
```

<a id="sym-1049983"></a>

## FLandscapeEditLayerContextMenuCustomization_Layer::AssignBrushToEditLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 556 · function

```
void FLandscapeEditLayerContextMenuCustomization_Layer::AssignBrushToEditLayer(ALandscapeBlueprintBrushBase * Brush,const int32 InLayerIndex)
```

AST · строки 556–566

```
558 Объявляет — const FScopedTransaction Transaction(LOCTEXT("LandscapeBrushAddToCurrentLayerTransaction", "Add brush to edit layer"));
559 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
561   Если (ALandscape* Landscape = LandscapeEdMode->GetLandscape())
563     Вызывает Landscape->AddBrushToLayer(InLayerIndex, Brush)
```

<a id="sym-1049984"></a>

## FLandscapeEditLayerContextMenuCustomization_Persistent::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 568 · function

```
TSharedRef<IEditLayerCustomization> FLandscapeEditLayerContextMenuCustomization_Persistent::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLandscapeEditLayerContextMenuCustomization_Persistent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 568–571

```
570 Возвращает MakeShareable(new FLandscapeEditLayerContextMenuCustomization_Persistent)
```

<a id="sym-1049985"></a>

## FLandscapeEditLayerContextMenuCustomization_Persistent::CustomizeContextMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 573 · function

```
void FLandscapeEditLayerContextMenuCustomization_Persistent::CustomizeContextMenu(ULandscapeEditLayerBase * InEditLayer,FEditLayerCategoryToEntryMap & OutContextMenuEntryMap)
```

AST · строки 573–610

```
575 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
576 Объявляет — ALandscape* Landscape = LandscapeEdMode ? LandscapeEdMode->GetLandscape() : nullptr;
577 Если (Landscape && LandscapeEdMode && InEditLayer)
579   Объявляет — const int32 EditLayerIndex = Landscape->GetLayerIndex(InEditLayer->GetGuid());
582   Объявляет — const FName DataCategory = FName("Data");
583   Записывает в OutContextMenuEntryMap.FindOrAdd(DataCategory).SectionLabel значение LOCTEXT("LandscapeEditLayerContextMenuData.Heading", "Data")
585   Если (LandscapeEdMode->DoesCurrentToolAffectEditLayers())
587     Объявляет — const ELandscapeToolTargetType CurrentTargetType = LandscapeEdMode->CurrentToolTarget.TargetType;
589     Объявляет — FText ClearEditLayerDataText = LOCTEXT("ClearAllTargetLayers", "Clear All Target Layers");
591     Если (CurrentTargetType == ELandscapeToolTargetType::Heightmap)
593       Записывает в ClearEditLayerDataText значение LOCTEXT("ClearSculptLayer", "Clear Sculpt Layer")
595     Иначе
595       Если (LandscapeEdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Visibility)
597         Записывает в ClearEditLayerDataText значение LOCTEXT("ClearVisibilityLayer", "Clear Visibility Layer")
600     Объявляет — FMenuEntryParams ClearEditLayerEntry;
601     Записывает в ClearEditLayerEntry.LabelOverride значение ClearEditLayerDataText
602     Записывает в ClearEditLayerEntry.ToolTipOverride значение MakeAttributeSPLambda(this, [this, EditLayerIndex, CurrentTargetType] { FText Reason; CanClearEditLayerData(EditLayerIndex, CurrentTargetType, Reason); return Reason; })
603     Записывает в ClearEditLayerEntry.DirectActions значение FUIAction( FExecuteAction::CreateSP(this, &FLandscapeEditLayerContextMenuCustomization_Persistent::ClearEditLayerData, EditLayerIndex, CurrentTargetType), FCanExecuteAction::CreateSPLambda(this, [this, EditLayerIndex, CurrentTargetType] { FText Reason; return CanClearEditLayerData(EditLayerIndex, CurrentTargetType, Reason); }))
607     Вызывает OutContextMenuEntryMap.FindOrAdd(DataCategory).Entries.Add(ClearEditLayerEntry)
```

<a id="sym-1049986"></a>

## FLandscapeEditLayerContextMenuCustomization_Persistent::CustomizeContextMenu::__anonbb13c98a0e02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 602 · function

```
FLandscapeEditLayerContextMenuCustomization_Persistent::CustomizeContextMenu::__anonbb13c98a0e02
```

Лямбда AST · строки 602–602

```
602 Захват лямбды — [this, EditLayerIndex, CurrentTargetType]
602 Объявляет — FText Reason;
602 Вызывает CanClearEditLayerData(EditLayerIndex, CurrentTargetType, Reason)
602 Возвращает Reason
```

<a id="sym-1049987"></a>

## FLandscapeEditLayerContextMenuCustomization_Persistent::CustomizeContextMenu::__anonbb13c98a0f02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 605 · function

```
FLandscapeEditLayerContextMenuCustomization_Persistent::CustomizeContextMenu::__anonbb13c98a0f02
```

Лямбда AST · строки 605–605

```
605 Захват лямбды — [this, EditLayerIndex, CurrentTargetType]
605 Объявляет — FText Reason;
605 Возвращает CanClearEditLayerData(EditLayerIndex, CurrentTargetType, Reason)
```

<a id="sym-1049988"></a>

## FLandscapeEditLayerContextMenuCustomization_Persistent::ClearEditLayerData

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 612 · function

```
void FLandscapeEditLayerContextMenuCustomization_Persistent::ClearEditLayerData(int32 InEditLayerIndex,ELandscapeToolTargetType InClearMode)
```

AST · строки 612–636

```
614 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
616   Объявляет — ALandscape* Landscape = LandscapeEdMode->GetLandscape();
617   Объявляет — const ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetEditLayerConst(InEditLayerIndex);
618   Если (Landscape != nullptr && EditLayer != nullptr)
620     Объявляет — const FText ClearType = UEnum::GetDisplayValueAsText(InClearMode);
622     Объявляет — EAppReturnType::Type Result = FMessageDialog::Open(EAppMsgType::YesNo, FText::Format(LOCTEXT("Landscape_ClearEditLayer_Dialog", "Edit layer {0}'s {1} data will be completely cleared.  Continue?"), FText::FromName(EditLayer->GetName()), ClearType));
623     Если (Result == EAppReturnType::Yes)
625       Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("Landscape_Edit_Layers_Clear", "Clear Edit Layer {0} Data"), ClearType));
626       Вызывает Landscape->ClearEditLayer(InEditLayerIndex, /*InComponents = */ nullptr, UE::Landscape::GetLandscapeToolTargetTypeAsFlags(InClearMode))
627       Вызывает OnLayerSelectionChanged(InEditLayerIndex)
629       Если (InClearMode == ELandscapeToolTargetType::Weightmap || InClearMode == ELandscapeToolTargetType::Visibility)
631         Вызывает LandscapeEdMode->RequestUpdateLayerUsageInformation()
```

<a id="sym-1049989"></a>

## FLandscapeEditLayerContextMenuCustomization_Persistent::CanClearEditLayerData

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 638 · function

```
bool FLandscapeEditLayerContextMenuCustomization_Persistent::CanClearEditLayerData(int32 InEditLayerIndex,ELandscapeToolTargetType InClearMode,FText & OutToolTip) const
```

AST · строки 638–668

```
640 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
642   Выбор ветви — switch (InClearMode)
644     Ветка ELandscapeToolTargetType::Invalid
646       Записывает в OutToolTip значение LOCTEXT("EditLayerContextMenu.Clear_WeightmapNoneToolTip", "No target layer data to clear for this edit layer.")
647       Возвращает false
648     Ветка ELandscapeToolTargetType::Heightmap
649       Записывает в OutToolTip значение LOCTEXT("EditLayerContextMenu.Clear_HeightmapTooltip", "Clears all sculpting heightmap data for this edit layer.")
650       Выходит из ближайшего цикла или switch — break;
651     Ветка ELandscapeToolTargetType::Visibility
652       Записывает в OutToolTip значение LOCTEXT("EditLayerContextMenu.Clear_VisibilityLayerTooltip", "Removes all holes painted in visibility for this edit layer.")
653       Выходит из ближайшего цикла или switch — break;
654     Ветка ELandscapeToolTargetType::Weightmap
655       Записывает в OutToolTip значение LOCTEXT("EditLayerContextMenu.Clear_AllTargetLayerTooltip", "Clears all target layer weightmap data for this edit layer.")
656       Выходит из ближайшего цикла или switch — break;
657     Ветка default
658       Вызывает check(false)
659       Возвращает false
663   Вызывает check(OutToolTip.ToString() != FString())
664   Объявляет — const ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetEditLayerConst(InEditLayerIndex);
665   Возвращает EditLayer && LandscapeEdMode->GetLandscape() && LandscapeEdMode->CanEditLayer(&OutToolTip, EditLayer)
667 Возвращает false
```

<a id="sym-1049990"></a>

## FLandscapeEditLayerContextMenuCustomization_Splines::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 670 · function

```
TSharedRef<IEditLayerCustomization> FLandscapeEditLayerContextMenuCustomization_Splines::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLandscapeEditLayerContextMenuCustomization_Splines. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 670–673

```
672 Возвращает MakeShareable(new FLandscapeEditLayerContextMenuCustomization_Splines)
```

<a id="sym-1049991"></a>

## FLandscapeEditLayerContextMenuCustomization_Splines::CustomizeContextMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 675 · function

```
void FLandscapeEditLayerContextMenuCustomization_Splines::CustomizeContextMenu(ULandscapeEditLayerBase * InEditLayer,FEditLayerCategoryToEntryMap & OutContextMenuEntryMap)
```

AST · строки 675–697

```
677 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
678 Если (LandscapeEdMode && InEditLayer)
680   Объявляет — const FName SplinesCategory = FName("Splines");
681   Записывает в OutContextMenuEntryMap.FindOrAdd(SplinesCategory).SectionLabel значение LOCTEXT("LandscapeEditLayerContextMenuSplines.Heading", "Splines")
683   Объявляет — FMenuEntryParams ToggleSplineEntry;
684   Операция — ToggleSplineEntry.LabelOverride = LOCTEXT("LandscapeEditorToggleSplinesTool", "Toggle Splines Tool"), ToggleSplineEntry.ToolTipOverride = LOCTEXT("LandscapeEditorToggleSplinesToolTip", "Toggles between Landscape Splines and the last Landscape Edit mode")
686   Записывает в ToggleSplineEntry.InputBindingOverride значение LOCTEXT("LandscapeEditorToggleSplinesToolTipInputBinding", "Dbl-Click")
687   Записывает в ToggleSplineEntry.DirectActions значение FUIAction(FExecuteAction::CreateLambda([LandscapeEdMode, InEditLayer]() { if (LandscapeEdMode && InEditLayer) { LandscapeEdMode->ToggleSplinesTool(InEditLayer); } }))
695   Вызывает OutContextMenuEntryMap.FindOrAdd(SplinesCategory).Entries.Add(ToggleSplineEntry)
```

<a id="sym-1049992"></a>

## FLandscapeEditLayerContextMenuCustomization_Splines::CustomizeContextMenu::__anonbb13c98a1002

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.cpp, строка 688 · function

```
FLandscapeEditLayerContextMenuCustomization_Splines::CustomizeContextMenu::__anonbb13c98a1002()
```

Лямбда AST · строки 688–693

```
687 Захват лямбды — [LandscapeEdMode, InEditLayer]
689 Если (LandscapeEdMode && InEditLayer)
691   Вызывает LandscapeEdMode->ToggleSplinesTool(InEditLayer)
```

<a id="sym-1049993"></a>

## FLandscapeEditLayerCustomizationCommon::GetEditorMode

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 19 · prototype

```
FEdModeLandscape * FLandscapeEditLayerCustomizationCommon::GetEditorMode()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049948)

<a id="sym-1049994"></a>

## FLandscapeEditLayerCustomizationCommon::CanDeleteLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 21 · prototype

```
bool FLandscapeEditLayerCustomizationCommon::CanDeleteLayer(int32 InLayerIndex,FText & OutReason) const
```

[Разбор связанной реализации](symbols-1050.md#sym-1049949)

<a id="sym-1049995"></a>

## FLandscapeEditLayerCustomizationCommon::DeleteLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 22 · prototype

```
void FLandscapeEditLayerCustomizationCommon::DeleteLayer(int32 InLayerIndex)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049950)

<a id="sym-1049996"></a>

## FLandscapeEditLayerCustomizationCommon::CanCollapseLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 24 · prototype

```
bool FLandscapeEditLayerCustomizationCommon::CanCollapseLayer(int32 InLayerIndex,FText & OutReason) const
```

[Разбор связанной реализации](symbols-1050.md#sym-1049951)

<a id="sym-1049997"></a>

## FLandscapeEditLayerCustomizationCommon::CollapseLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 25 · prototype

```
void FLandscapeEditLayerCustomizationCommon::CollapseLayer(int32 InLayerIndex)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049952)

<a id="sym-1049998"></a>

## FLandscapeEditLayerCustomizationCommon::CanCollapseAllLayers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 27 · prototype

```
bool FLandscapeEditLayerCustomizationCommon::CanCollapseAllLayers(FText & OutReason) const
```

[Разбор связанной реализации](symbols-1050.md#sym-1049953)

<a id="sym-1049999"></a>

## FLandscapeEditLayerCustomizationCommon::CollapseAllEditLayers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 28 · prototype

```
void FLandscapeEditLayerCustomizationCommon::CollapseAllEditLayers()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049954)

<a id="sym-1050000"></a>

## FLandscapeEditLayerCustomizationCommon::CanToggleVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 30 · prototype

```
bool FLandscapeEditLayerCustomizationCommon::CanToggleVisibility(int32 InLayerIndex,FText & OutReason) const
```

[Разбор связанной реализации](symbols-1050.md#sym-1049955)

