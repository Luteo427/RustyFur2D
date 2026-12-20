# Записи 227001–228000

[По модулям](README.md) · [Предыдущий том](symbols-0227.md) · [Следующий том](symbols-0229.md)

<a id="sym-227001"></a>

## FColorCorrectRegionsModule::RegisterOutlinerFilters

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsModule.cpp, строка 35 · function

```
void FColorCorrectRegionsModule::RegisterOutlinerFilters()
```

AST · строки 35–50

```
37 Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor")))
39   Если (const TSharedPtr<FFilterCategory> FilterCategory = LevelEditorModule->GetOutlinerFilterCategory(FLevelEditorOutlinerBuiltInCategories::VirtualProduction()))
41     Объявляет — const TSharedRef<FCustomClassFilterData> ColorCorrectionRegionActorClassData = MakeShared<FCustomClassFilterData>(AColorCorrectionRegion::StaticClass(), FilterCategory, FLinearColor::White);
43     Вызывает LevelEditorModule->AddCustomClassFilterToOutliner(ColorCorrectionRegionActorClassData)
45     Объявляет — const TSharedRef<FCustomClassFilterData> ColorCorrectionWindowActorClassData = MakeShared<FCustomClassFilterData>(AColorCorrectionWindow::StaticClass(), FilterCategory, FLinearColor::White);
47     Вызывает LevelEditorModule->AddCustomClassFilterToOutliner(ColorCorrectionWindowActorClassData)
```

<a id="sym-227002"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsModule.cpp, строка 55 · prototype

```
IMPLEMENT_MODULE(FColorCorrectRegionsModule,ColorCorrectRegions)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-227003"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsModule.cpp, строка 56 · prototype

```
DEFINE_LOG_CATEGORY(ColorCorrectRegions)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-227004"></a>

## FColorCorrectRegionsPostProcessMaterialShader::SHADER_USE_PARAMETER_STRUCT_WITH_LEGACY_BASE

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 102 · prototype

```
FColorCorrectRegionsPostProcessMaterialShader::SHADER_USE_PARAMETER_STRUCT_WITH_LEGACY_BASE(FColorCorrectRegionsPostProcessMaterialShader,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1796)

<a id="sym-227005"></a>

## FColorCorrectRegionsPostProcessMaterialShader::ShouldCompilePermutation

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 104 · function

```
bool FColorCorrectRegionsPostProcessMaterialShader::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 104–107

```
106 Возвращает !IsMobilePlatform(Parameters.Platform)
```

<a id="sym-227006"></a>

## FColorCorrectRegionsPostProcessMaterialShader::ModifyCompilationEnvironment

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 109 · function

```
void FColorCorrectRegionsPostProcessMaterialShader::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FMaterialShader::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает FMaterialShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-227007"></a>

## FColorCorrectRegionMaterialVS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 119 · prototype

```
FColorCorrectRegionMaterialVS::DECLARE_GLOBAL_SHADER(FColorCorrectRegionMaterialVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-227008"></a>

## FColorCorrectRegionMaterialVS::FColorCorrectRegionMaterialVS

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 121 · prototype

```
FColorCorrectRegionMaterialVS::FColorCorrectRegionMaterialVS()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-227009"></a>

## FColorCorrectRegionMaterialVS::FColorCorrectRegionMaterialVS

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 122 · function

```
FColorCorrectRegionMaterialVS::FColorCorrectRegionMaterialVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 122–124

```
123 Инициализирует — : FColorCorrectRegionsPostProcessMaterialShader(Initializer)
124 Пустое тело функции.
```

<a id="sym-227010"></a>

## FColorCorrectRegionMaterialVS::SetParameters

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 126 · function

```
void FColorCorrectRegionMaterialVS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FSceneView & View)
```

AST · строки 126–129

```
128 Вызывает FGlobalShader::SetParameters<FViewUniformShaderParameters>(BatchedParameters, View.ViewUniformBuffer)
```

<a id="sym-227011"></a>

## FColorCorrectGenericPS::FColorCorrectGenericPS

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 148 · prototype

```
FColorCorrectGenericPS::FColorCorrectGenericPS()
```

Явное объявление · строки 148–148

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-227012"></a>

## FColorCorrectGenericPS::FColorCorrectGenericPS

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 149 · function

```
FColorCorrectGenericPS::FColorCorrectGenericPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 149–151

```
150 Инициализирует — : FColorCorrectRegionsPostProcessMaterialShader(Initializer)
151 Пустое тело функции.
```

<a id="sym-227013"></a>

## FColorCorrectGenericPS::SetParameters

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 153 · function

```
void FColorCorrectGenericPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FSceneView & View)
```

AST · строки 153–156

```
155 Вызывает FGlobalShader::SetParameters<FViewUniformShaderParameters>(BatchedParameters, View.ViewUniformBuffer)
```

<a id="sym-227014"></a>

## FColorCorrectRegionMaterialPS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 163 · prototype

```
FColorCorrectRegionMaterialPS::DECLARE_GLOBAL_SHADER(FColorCorrectRegionMaterialPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-227015"></a>

## FColorCorrectRegionMaterialPS::FColorCorrectRegionMaterialPS

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 169 · prototype

```
FColorCorrectRegionMaterialPS::FColorCorrectRegionMaterialPS()
```

Явное объявление · строки 169–169

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-227016"></a>

## FColorCorrectRegionMaterialPS::FColorCorrectRegionMaterialPS

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 170 · function

```
FColorCorrectRegionMaterialPS::FColorCorrectRegionMaterialPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 170–172

```
171 Инициализирует — : FColorCorrectGenericPS(Initializer)
172 Пустое тело функции.
```

<a id="sym-227017"></a>

## FColorCorrectWindowMaterialPS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 180 · prototype

```
FColorCorrectWindowMaterialPS::DECLARE_GLOBAL_SHADER(FColorCorrectWindowMaterialPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-227018"></a>

## FColorCorrectWindowMaterialPS::FColorCorrectWindowMaterialPS

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 186 · prototype

```
FColorCorrectWindowMaterialPS::FColorCorrectWindowMaterialPS()
```

Явное объявление · строки 186–186

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-227019"></a>

## FColorCorrectWindowMaterialPS::FColorCorrectWindowMaterialPS

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 187 · function

```
FColorCorrectWindowMaterialPS::FColorCorrectWindowMaterialPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 187–189

```
188 Инициализирует — : FColorCorrectGenericPS(Initializer)
189 Пустое тело функции.
```

<a id="sym-227020"></a>

## FColorCorrectScreenPassVS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 196 · prototype

```
FColorCorrectScreenPassVS::DECLARE_GLOBAL_SHADER(FColorCorrectScreenPassVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-227021"></a>

## FColorCorrectScreenPassVS::FColorCorrectScreenPassVS

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 198 · prototype

```
FColorCorrectScreenPassVS::FColorCorrectScreenPassVS()
```

Явное объявление · строки 198–198

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-227022"></a>

## FColorCorrectScreenPassVS::FColorCorrectScreenPassVS

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 199 · function

```
FColorCorrectScreenPassVS::FColorCorrectScreenPassVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 199–201

```
200 Инициализирует — : FGlobalShader(Initializer)
201 Пустое тело функции.
```

<a id="sym-227023"></a>

## FClearRectPS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 207 · prototype

```
FClearRectPS::DECLARE_GLOBAL_SHADER(FClearRectPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-227024"></a>

## FClearRectPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 208 · prototype

```
FClearRectPS::SHADER_USE_PARAMETER_STRUCT(FClearRectPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-227025"></a>

## FClearRectPS::ModifyCompilationEnvironment

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 210 · function

```
void FClearRectPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 210–214

```
212 Вызывает FColorCorrectRegionMaterialPS::ModifyCompilationEnvironment(Parameters, OutEnvironment)
213 Вызывает OutEnvironment.SetDefine(TEXT("CLEAR_PS"), 1)
```

<a id="sym-227026"></a>

## FCCRStencilMergerVS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 226 · prototype

```
FCCRStencilMergerVS::DECLARE_GLOBAL_SHADER(FCCRStencilMergerVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-227027"></a>

## FCCRStencilMergerVS::FCCRStencilMergerVS

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 228 · prototype

```
FCCRStencilMergerVS::FCCRStencilMergerVS()
```

Явное объявление · строки 228–228

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-227028"></a>

## FCCRStencilMergerVS::FCCRStencilMergerVS

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 229 · function

```
FCCRStencilMergerVS::FCCRStencilMergerVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 229–231

```
230 Инициализирует — : FGlobalShader(Initializer)
231 Пустое тело функции.
```

<a id="sym-227029"></a>

## FCCRStencilMergerPS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 237 · prototype

```
FCCRStencilMergerPS::DECLARE_GLOBAL_SHADER(FCCRStencilMergerPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-227030"></a>

## FCCRStencilMergerPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 238 · prototype

```
FCCRStencilMergerPS::SHADER_USE_PARAMETER_STRUCT(FCCRStencilMergerPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-227031"></a>

## FCCRStencilMergerPS::ShouldCompilePermutation

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsPostProcessMaterial.h, строка 240 · function

```
bool FCCRStencilMergerPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 240–243

```
242 Возвращает !IsMobilePlatform(Parameters.Platform)
```

<a id="sym-227032"></a>

## __anon56f127ea0111::GetTextureViewportParameters

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSceneViewExtension.cpp, строка 26 · function

```
FScreenPassTextureViewportParameters __anon56f127ea0111::GetTextureViewportParameters(const FScreenPassTextureViewport & InViewport)
```

AST · строки 26–60

```
28 Объявляет — const FVector2f Extent(InViewport.Extent);
29 Объявляет — const FVector2f ViewportMin(InViewport.Rect.Min.X, InViewport.Rect.Min.Y);
30 Объявляет — const FVector2f ViewportMax(InViewport.Rect.Max.X, InViewport.Rect.Max.Y);
31 Объявляет — const FVector2f ViewportSize = ViewportMax - ViewportMin;
33 Объявляет — FScreenPassTextureViewportParameters Parameters;
35 Если (!InViewport.IsEmpty())
37   Записывает в Parameters.Extent значение FVector2f(Extent)
38   Записывает в Parameters.ExtentInverse значение FVector2f(1.0f / Extent.X, 1.0f / Extent.Y)
40   Записывает в Parameters.ScreenPosToViewportScale значение FVector2f(0.5f, -0.5f) * ViewportSize
41   Записывает в Parameters.ScreenPosToViewportBias значение (0.5f * ViewportSize) + ViewportMin
43   Записывает в Parameters.ViewportMin значение InViewport.Rect.Min
44   Записывает в Parameters.ViewportMax значение InViewport.Rect.Max
46   Записывает в Parameters.ViewportSize значение ViewportSize
47   Записывает в Parameters.ViewportSizeInverse значение FVector2f(1.0f / Parameters.ViewportSize.X, 1.0f / Parameters.ViewportSize.Y)
49   Записывает в Parameters.UVViewportMin значение ViewportMin * Parameters.ExtentInverse
50   Записывает в Parameters.UVViewportMax значение ViewportMax * Parameters.ExtentInverse
52   Записывает в Parameters.UVViewportSize значение Parameters.UVViewportMax - Parameters.UVViewportMin
53   Записывает в Parameters.UVViewportSizeInverse значение FVector2f(1.0f / Parameters.UVViewportSize.X, 1.0f / Parameters.UVViewportSize.Y)
55   Записывает в Parameters.UVViewportBilinearMin значение Parameters.UVViewportMin + 0.5f * Parameters.ExtentInverse
56   Записывает в Parameters.UVViewportBilinearMax значение Parameters.UVViewportMax - 0.5f * Parameters.ExtentInverse
59 Возвращает Parameters
```

<a id="sym-227033"></a>

## __anon56f127ea0111::GetPixelSpaceBoundingRect

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSceneViewExtension.cpp, строка 63 · function

```
void __anon56f127ea0111::GetPixelSpaceBoundingRect(const FSceneView & InView,const FVector & InBoxCenter,const FVector & InBoxExtents,FIntRect & OutViewport,float & OutMaxDepth,float & OutMinDepth)
```

AST · строки 63–102

```
66 Объявляет — constexpr int32 CMaxViewportDimension = 32767;
68 Записывает в OutViewport значение FIntRect(CMaxViewportDimension, CMaxViewportDimension, -CMaxViewportDimension, -CMaxViewportDimension)
71 Объявляет — const int NumCorners = 8;
72 Объявляет — const FVector Verts[NumCorners] = { FVector(1, 1, 1), FVector(1, 1,-1), FVector(1,-1, 1), FVector(1,-1,-1), FVector(-1, 1, 1), FVector(-1, 1,-1), FVector(-1,-1, 1), FVector(-1,-1,-1) };
82 Цикл — for (int32 Index = 0; Index < NumCorners; Index++)
85   Объявляет — const FVector WorldVert = InBoxCenter + (Verts[Index] * InBoxExtents);
86   Объявляет — FVector2D PixelVert;
87   Объявляет — FVector4 ScreenSpaceCoordinate = InView.WorldToScreen(WorldVert);
89   Записывает в OutMaxDepth значение FMath::Max<float>(ScreenSpaceCoordinate.W, OutMaxDepth)
90   Записывает в OutMinDepth значение FMath::Min<float>(ScreenSpaceCoordinate.W, OutMinDepth)
92   Если (InView.ScreenToPixel(ScreenSpaceCoordinate, PixelVert))
95     Записывает в OutViewport.Min.X значение FMath::Min<int32>(OutViewport.Min.X, PixelVert.X)
96     Записывает в OutViewport.Min.Y значение FMath::Min<int32>(OutViewport.Min.Y, PixelVert.Y)
98     Записывает в OutViewport.Max.X значение FMath::Max<int32>(OutViewport.Max.X, PixelVert.X)
99     Записывает в OutViewport.Max.Y значение FMath::Max<int32>(OutViewport.Max.Y, PixelVert.Y)
```

<a id="sym-227034"></a>

## __anon56f127ea0111::CalculatePlaneAABBIntersectionPoints

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSceneViewExtension.cpp, строка 105 · function

```
void __anon56f127ea0111::CalculatePlaneAABBIntersectionPoints(const FPlane & Plane,const FVector & BoxCenter,const FVector & BoxExtents,TArray<FVector> & OutPoints)
```

AST · строки 105–151

```
107 Объявляет — const FVector MaxCorner = BoxCenter + BoxExtents;
109 Объявляет — const FVector Verts[3][4] = { { // X Direction FVector(-1, -1, -1), FVector(-1, 1, -1), FVector(-1, -1, 1), FVector(-1, 1, 1), }, { // Y Direction FVector(-1, -1, -1), FVector( 1, -1, -1), FVector( 1, -1, 1), FVector(-1, -1, 1), }, { // Z Direction FVector(-1, -1, -1), FVector( 1, -1, -1), FVector( 1, 1, -1), FVector(-1, 1, -1), } };
133 Объявляет — FVector Intersection;
134 Объявляет — FVector Start;
135 Объявляет — FVector End;
137 Цикл — for (int RunningAxis_Dir = 0; RunningAxis_Dir < 3; RunningAxis_Dir++)
139   Объявляет — const FVector *CornerLocations = Verts[RunningAxis_Dir];
140   Цикл — for (int RunningCorner = 0; RunningCorner < 4; RunningCorner++)
142     Записывает в Start значение BoxCenter + BoxExtents * CornerLocations[RunningCorner]
143     Записывает в End значение FVector(Start.X, Start.Y, Start.Z)
144     Записывает в End[RunningAxis_Dir] значение MaxCorner[RunningAxis_Dir]
145     Если (FMath::SegmentPlaneIntersection(Start, End, Plane, Intersection))
147       Вызывает OutPoints.Add(Intersection)
```

<a id="sym-227035"></a>

## __anon56f127ea0111::UpdateMinMaxWithFrustrumAABBIntersection

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSceneViewExtension.cpp, строка 154 · function

```
void __anon56f127ea0111::UpdateMinMaxWithFrustrumAABBIntersection(const FSceneView & InView,const FVector & InBoxCenter,const FVector & InBoxExtents,FIntRect & OutViewportToUpdate,float & OutMaxDepthToUpdate)
```

AST · строки 154–199

```
156 Объявляет — TArray<FVector> Points;
157 Вызывает Points.Reserve(6)
158 Объявляет — static bool bNotifiedOfClippingPlaneError = false;
160 Если (InView.bHasNearClippingPlane)
162   Вызывает CalculatePlaneAABBIntersectionPoints(InView.NearClippingPlane, InBoxCenter, InBoxExtents, Points)
165 Иначе
165   Если (InView.ViewFrustum.Planes.Num() == 5)
167     Вызывает CalculatePlaneAABBIntersectionPoints(InView.ViewFrustum.Planes[4], InBoxCenter, InBoxExtents, Points)
169   Иначе
169     Если (!bNotifiedOfClippingPlaneError)
171       Записывает в bNotifiedOfClippingPlaneError значение true
172       Вызывает UE_LOGF(ColorCorrectRegions, Error, "Couldn't find a correct near clipping plane in View Frustrum")
175 Если (Points.Num() == 0)
177   Завершает вызов без значения
180 Перебор — for (FVector Point : Points)
183   Объявляет — FVector4 ScreenSpaceCoordinate = InView.WorldToScreen(Point);
184   Объявляет — FVector4 ScreenSpaceCoordinateScaled = ScreenSpaceCoordinate * 1.0 / ScreenSpaceCoordinate.W;
186   Записывает в OutMaxDepthToUpdate значение FMath::Max<float>(ScreenSpaceCoordinate.W, OutMaxDepthToUpdate)
187   Объявляет — FVector2D PixelVert;
189   Если (InView.ScreenToPixel(ScreenSpaceCoordinate, PixelVert))
192     Записывает в OutViewportToUpdate.Min.X значение FMath::Min<int32>(OutViewportToUpdate.Min.X, PixelVert.X)
193     Записывает в OutViewportToUpdate.Min.Y значение FMath::Min<int32>(OutViewportToUpdate.Min.Y, PixelVert.Y)
195     Записывает в OutViewportToUpdate.Max.X значение FMath::Max<int32>(OutViewportToUpdate.Max.X, PixelVert.X)
196     Записывает в OutViewportToUpdate.Max.Y значение FMath::Max<int32>(OutViewportToUpdate.Max.Y, PixelVert.Y)
```

<a id="sym-227036"></a>

## __anon56f127ea0111::ViewSupportsRegions

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSceneViewExtension.cpp, строка 201 · function

```
bool __anon56f127ea0111::ViewSupportsRegions(const FSceneView & View)
```

AST · строки 201–205

```
203 Возвращает View.Family->EngineShowFlags.PostProcessing && View.Family->EngineShowFlags.PostProcessMaterial
```

<a id="sym-227037"></a>

## __anon56f127ea0111::GetRegionShader

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSceneViewExtension.cpp, строка 208 · function

```
TShaderMapRef<FColorCorrectRegionMaterialPS> __anon56f127ea0111::GetRegionShader(const FGlobalShaderMap * GlobalShaderMap,EColorCorrectRegionsType RegionType,FColorCorrectGenericPS::ETemperatureType TemperatureType,bool bIsAdvanced,bool bUseStencil)
```

AST · строки 208–217

```
210 Объявляет — FColorCorrectRegionMaterialPS::FPermutationDomain PermutationVector;
211 Вызывает PermutationVector.Set<FColorCorrectGenericPS::FAdvancedShader>(bIsAdvanced)
212 Вызывает PermutationVector.Set<FColorCorrectGenericPS::FStencilEnabled>(bUseStencil)
213 Вызывает PermutationVector.Set<FColorCorrectGenericPS::FTemperatureType>(TemperatureType)
214 Вызывает PermutationVector.Set<FColorCorrectRegionMaterialPS::FShaderType>(static_cast<EColorCorrectRegionsType>(FMath::Min(static_cast<int32>(RegionType), static_cast<int32>(EColorCorrectRegionsType::MAX) - 1)))
216 Возвращает TShaderMapRef<FColorCorrectRegionMaterialPS>(GlobalShaderMap, PermutationVector)
```

<a id="sym-227038"></a>

## __anon56f127ea0111::GetWindowShader

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSceneViewExtension.cpp, строка 220 · function

```
TShaderMapRef<FColorCorrectWindowMaterialPS> __anon56f127ea0111::GetWindowShader(const FGlobalShaderMap * GlobalShaderMap,EColorCorrectWindowType RegionType,FColorCorrectGenericPS::ETemperatureType TemperatureType,bool bIsAdvanced,bool bUseStencil)
```

AST · строки 220–229

```
222 Объявляет — FColorCorrectWindowMaterialPS::FPermutationDomain PermutationVector;
223 Вызывает PermutationVector.Set<FColorCorrectGenericPS::FAdvancedShader>(bIsAdvanced)
224 Вызывает PermutationVector.Set<FColorCorrectGenericPS::FStencilEnabled>(bUseStencil)
225 Вызывает PermutationVector.Set<FColorCorrectGenericPS::FTemperatureType>(TemperatureType)
226 Вызывает PermutationVector.Set<FColorCorrectWindowMaterialPS::FShaderType>(static_cast<EColorCorrectWindowType>(FMath::Min(static_cast<int32>(RegionType), static_cast<int32>(EColorCorrectWindowType::MAX) - 1)))
228 Возвращает TShaderMapRef<FColorCorrectWindowMaterialPS>(GlobalShaderMap, PermutationVector)
```

<a id="sym-227039"></a>

## __anon56f127ea0111::Clamp

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSceneViewExtension.cpp, строка 231 · function

```
FVector4 __anon56f127ea0111::Clamp(const FVector4 & VectorToClamp,float Min,float Max)
```

AST · строки 231–237

```
233 Возвращает FVector4(FMath::Clamp(VectorToClamp.X, Min, Max), FMath::Clamp(VectorToClamp.Y, Min, Max), FMath::Clamp(VectorToClamp.Z, Min, Max), FMath::Clamp(VectorToClamp.W, Min, Max))
```

<a id="sym-227040"></a>

## __anon56f127ea0111::StencilMerger

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSceneViewExtension.cpp, строка 240 · function

```
void __anon56f127ea0111::StencilMerger(FRDGBuilder & GraphBuilder,const FGlobalShaderMap * GlobalShaderMap,const FScreenPassRenderTarget & SceneColorRenderTarget,const FSceneView & View,const FScreenPassTextureViewportParameters & SceneTextureViewportParams,const FScreenPassTextureViewport & RegionViewport,const FSceneTextureShaderParameters & SceneTextures,const TArray<uint32> & StencilIds,FScreenPassRenderTarget & OutMergedStencilRenderTarget)
```

AST · строки 240–288

```
251 Если (StencilIds.Num() == 0)
253   Завершает вызов без значения
255 Объявляет — FRDGTextureDesc DepthBufferOutputDesc = SceneColorRenderTarget.Texture->Desc;
256 Записывает в DepthBufferOutputDesc.Format значение EPixelFormat::PF_DepthStencil
257 Записывает в DepthBufferOutputDesc.ClearValue значение FClearValueBinding(0)
258 Записывает в DepthBufferOutputDesc.Flags значение TexCreate_RenderTargetable | TexCreate_DepthStencilTargetable
259 Записывает в DepthBufferOutputDesc.ClearValue значение FClearValueBinding(0, 0)
261 Объявляет — FRDGTextureDesc Desc = SceneColorRenderTarget.Texture->Desc;
262 Записывает в Desc.Format значение EPixelFormat::PF_R8_UINT
263 Объявляет — FRDGTexture* MergedStencilTexture = GraphBuilder.CreateTexture(Desc, TEXT("CCR_MergedStencil"));
264 Записывает в OutMergedStencilRenderTarget значение FScreenPassRenderTarget(MergedStencilTexture, SceneColorRenderTarget.ViewRect, ERenderTargetLoadAction::EClear)
266 Объявляет — TShaderMapRef<FCCRStencilMergerPS> StencilMergerPS(GlobalShaderMap);
267 Объявляет — TShaderMapRef<FColorCorrectScreenPassVS> StencilMergerVS(GlobalShaderMap);
268 Объявляет — FCCRStencilMergerPS::FParameters* Parameters = GraphBuilder.AllocParameters<FCCRStencilMergerPS::FParameters>();
269 Записывает в Parameters->SceneTextures значение SceneTextures
270 Записывает в Parameters->RenderTargets[0] значение OutMergedStencilRenderTarget.GetRenderTargetBinding()
271 Записывает в Parameters->PostProcessOutput значение SceneTextureViewportParams
272 Записывает в Parameters->View значение View.ViewUniformBuffer
274 Записывает в Parameters->StencilIds значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(CreateStructuredBuffer(GraphBuilder, TEXT("CCR.StencilIdBuffer"), sizeof(uint32), StencilIds.Num(), &StencilIds[0], sizeof(uint32) * StencilIds.Num())))
275 Записывает в Parameters->StencilIdCount значение StencilIds.Num()
277 Вызывает AddDrawScreenPass( GraphBuilder, RDG_EVENT_NAME("ColorCorrectRegions_StencilMerger"), View, RegionViewport, RegionViewport, StencilMergerVS, StencilMergerPS, Parameters )
```

<a id="sym-227041"></a>

## __anon56f127ea0111::SortRegionProxiesByDistance

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSceneViewExtension.cpp, строка 290 · function

```
void __anon56f127ea0111::SortRegionProxiesByDistance(TArray<FColorCorrectRenderProxyPtr> & ProxiesDistanceBased,const FVector & ViewLocation)
```

AST · строки 290–306

```
292 Вызывает check(IsInRenderingThread())
294 Объявляет — TMap<FColorCorrectRenderProxyPtr, double> DistanceMap;
295 Перебор — for (FColorCorrectRenderProxyPtr State : ProxiesDistanceBased)
297   Объявляет — FVector CameraToRegionVec = (State->BoxOrigin - ViewLocation);
298   Вызывает DistanceMap.Add(State, CameraToRegionVec.Dot(CameraToRegionVec))
301 Вызывает ProxiesDistanceBased.Sort([&DistanceMap](const FColorCorrectRenderProxyPtr& A, const FColorCorrectRenderProxyPtr& B) { // Regions with the same distance could potentially cause flickering on overlap return DistanceMap[A] > DistanceMap[B]; })
```

<a id="sym-227042"></a>

## __anon56f127ea0111::SortRegionProxiesByDistance::__anon56f127ea0202

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSceneViewExtension.cpp, строка 301 · function

```
__anon56f127ea0111::SortRegionProxiesByDistance::__anon56f127ea0202(const FColorCorrectRenderProxyPtr& A, const FColorCorrectRenderProxyPtr& B)
```

Лямбда AST · строки 301–304

```
301 Захват лямбды — [&DistanceMap]
303 Возвращает DistanceMap[A] > DistanceMap[B]
```

<a id="sym-227043"></a>

## __anon56f127ea0111::RenderRegion

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSceneViewExtension.cpp, строка 308 · function

```
bool __anon56f127ea0111::RenderRegion(FRDGBuilder & GraphBuilder,const FSceneView & View,const FSceneViewFamily & ViewFamily,FColorCorrectRenderProxyPtr RegionState,const FIntRect & PrimaryViewRect,const FScreenPassRenderTarget & SceneColorRenderTarget,const float ScreenPercentage,FScreenPassRenderTarget & BackBufferRenderTarget,const FScreenPassTextureViewportParameters & SceneTextureViewportParams,const FScreenPassTextureInput & SceneTextureInput,const FSceneTextureShaderParameters & SceneTextures,FGlobalShaderMap * GlobalShaderMap,FRHIBlendState * DefaultBlendState)
```

AST · строки 308–661

```
323 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, ColorCorrectRegion, "ColorCorrectRegion")
325 Объявляет — FRHIDepthStencilState* DepthStencilState = FScreenPassPipelineState::FDefaultDepthStencilState::GetRHI();
331 Если (!RegionState->bIsActiveThisFrame || View.HiddenPrimitives.Contains(RegionState->FirstPrimitiveId) || (View.ShowOnlyPrimitives.IsSet() && !View.ShowOnlyPrimitives->Contains(RegionState->FirstPrimitiveId)) )
336   Возвращает false
340 Если (RegionState->BoxExtent.IsNearlyZero())
342   Возвращает false
345 Объявляет — FIntRect BoundingRectangle;
347 Объявляет — float MaxDepth = -BIG_NUMBER;
348 Объявляет — float MinDepth = BIG_NUMBER;
350 Если (RegionState->Invert)
353   Записывает в BoundingRectangle значение PrimaryViewRect
355 Иначе
357   Вызывает GetPixelSpaceBoundingRect(View, RegionState->BoxOrigin, RegionState->BoxExtent, BoundingRectangle, MaxDepth, MinDepth)
361   Объявляет — float MaxBoxExtent = FMath::Abs(RegionState->BoxExtent.GetMax());
362   Если (MaxDepth >= 0 && MinDepth < 0)
364     Вызывает UpdateMinMaxWithFrustrumAABBIntersection(View, RegionState->BoxOrigin, RegionState->BoxExtent, BoundingRectangle, MaxDepth)
367   Объявляет — FIntRect ConstrainedViewRect = View.UnscaledViewRect;
370   Обновляет BoundingRectangle.Min операцией -= с ConstrainedViewRect.Min
371   Объявляет — UE::Math::TIntRect<int64> BoundingRectToBeTruncated(BoundingRectangle);
374   Записывает в BoundingRectToBeTruncated значение BoundingRectToBeTruncated.Scale(ScreenPercentage)
377   Если ((BoundingRectToBeTruncated.Min.X >= PrimaryViewRect.Width() || BoundingRectToBeTruncated.Min.Y >= PrimaryViewRect.Height() || BoundingRectToBeTruncated.Max.X <= 0.0f || BoundingRectToBeTruncated.Max.Y <= 0.0f || MaxDepth < 0.0f))
383     Возвращает false
387   Записывает в BoundingRectangle значение FIntRect( FIntPoint((int32)BoundingRectToBeTruncated.Min.X, (int32)BoundingRectToBeTruncated.Min.Y), FIntPoint((int32)BoundingRectToBeTruncated.Max.X, (int32)BoundingRectToBeTruncated.Max.Y) )
394   Вызывает BoundingRectangle.Clip(PrimaryViewRect)
397   Объявляет — constexpr int32 CMaxViewportDimension = 32767;
400   Объявляет — constexpr int32 CMinViewportDimension = -32768;
403   Записывает в BoundingRectangle.Min.X значение FMath::Clamp(BoundingRectangle.Min.X, CMinViewportDimension, CMaxViewportDimension)
404   Записывает в BoundingRectangle.Min.Y значение FMath::Clamp(BoundingRectangle.Min.Y, CMinViewportDimension, CMaxViewportDimension)
405   Записывает в BoundingRectangle.Max.X значение FMath::Clamp(BoundingRectangle.Max.X, CMinViewportDimension, CMaxViewportDimension)
406   Записывает в BoundingRectangle.Max.Y значение FMath::Clamp(BoundingRectangle.Max.Y, CMinViewportDimension, CMaxViewportDimension)
409   Если (BoundingRectangle.Width() == 0 || BoundingRectangle.Height() == 0)
411     Возвращает false
416 Объявляет — bool bIsAdvanced = false;
418 Объявляет — const FVector4 One(1., 1., 1., 1.);
419 Объявляет — const FVector4 Zero(0., 0., 0., 0.);
420 Объявляет — TArray<const FColorGradePerRangeSettings*> AdvancedSettings{ &RegionState->ColorGradingSettings.Shadows, &RegionState->ColorGradingSettings.Midtones, &RegionState->ColorGradingSettings.Highlights };
425 Цикл — for (auto SettingsIt = AdvancedSettings.CreateConstIterator(); SettingsIt; ++SettingsIt)
427   Объявляет — const FColorGradePerRangeSettings* ColorGradingSettings = *SettingsIt;
428   Если (!ColorGradingSettings->Saturation.Equals(One, SMALL_NUMBER) || !ColorGradingSettings->Contrast.Equals(One, SMALL_NUMBER) || !ColorGradingSettings->Gamma.Equals(One, SMALL_NUMBER) || !ColorGradingSettings->Gain.Equals(One, SMALL_NUMBER) || !ColorGradingSettings->Offset.Equals(Zero, SMALL_NUMBER))
434     Записывает в bIsAdvanced значение true
435     Выходит из ближайшего цикла или switch — break;
439 Объявляет — const FScreenPassTextureViewport RegionViewport(SceneColorRenderTarget.Texture, BoundingRectangle);
441 Объявляет — FCCRShaderInputParameters* PostProcessMaterialParameters = GraphBuilder.AllocParameters<FCCRShaderInputParameters>();
442 Записывает в PostProcessMaterialParameters->RenderTargets[0] значение BackBufferRenderTarget.GetRenderTargetBinding()
444 Записывает в PostProcessMaterialParameters->WorkingColorSpace значение GDefaultWorkingColorSpaceUniformBuffer.GetUniformBufferRef()
445 Записывает в PostProcessMaterialParameters->PostProcessOutput значение SceneTextureViewportParams
446 Записывает в PostProcessMaterialParameters->PostProcessInput[0] значение SceneTextureInput
447 Записывает в PostProcessMaterialParameters->SceneTextures значение SceneTextures
448 Записывает в PostProcessMaterialParameters->View значение View.ViewUniformBuffer
450 Объявляет — TShaderMapRef<FColorCorrectRegionMaterialVS> VertexShader(GlobalShaderMap);
451 Объявляет — const float DefaultTemperature = 6500;
452 Объявляет — const float DefaultTint = 0;
455 Объявляет — FColorCorrectRegionMaterialPS::ETemperatureType TemperatureType = FMath::IsNearlyEqual(RegionState->Temperature, DefaultTemperature) && FMath::IsNearlyEqual(RegionState->Tint, DefaultTint) ? FColorCorrectRegionMaterialPS::ETemperatureType::Disabled : static_cast<FColorCorrectRegionMaterialPS::ETemperatureType>(RegionState->TemperatureType);
459 Объявляет — FScreenPassRenderTarget MergedStencilRenderTarget;
460 Если (RegionState->bEnablePerActorCC)
462   Объявляет — TArray<uint32> StencilIds = RegionState->StencilIds;
463   Вызывает StencilMerger(GraphBuilder, GlobalShaderMap, SceneColorRenderTarget, View, SceneTextureViewportParams, RegionViewport, SceneTextures, StencilIds, MergedStencilRenderTarget)
466 Объявляет — TShaderRef<FColorCorrectGenericPS> PixelShader;
467 Если (RegionState->ProxyType == FColorCorrectRenderProxy::DistanceBased)
469   Записывает в PixelShader значение GetWindowShader(GlobalShaderMap, RegionState->WindowType, TemperatureType, bIsAdvanced, MergedStencilRenderTarget.IsValid())
471 Иначе
471   Если (RegionState->ProxyType == FColorCorrectRenderProxy::PriorityBased)
473     Записывает в PixelShader значение GetRegionShader(GlobalShaderMap, RegionState->Type, TemperatureType, bIsAdvanced, MergedStencilRenderTarget.IsValid())
476 Если (MergedStencilRenderTarget.IsValid())
478   Записывает в PostProcessMaterialParameters->MergedStencilTexture значение MergedStencilRenderTarget.Texture
481 Вызывает ClearUnusedGraphResources(VertexShader, PixelShader, PostProcessMaterialParameters)
483 Объявляет — FCCRRegionDataInputParameter RegionData;
484 Объявляет — FCCRColorCorrectParameter CCBase;
485 Объявляет — FCCRColorCorrectShadowsParameter CCShadows;
486 Объявляет — FCCRColorCorrectMidtonesParameter CCMidtones;
487 Объявляет — FCCRColorCorrectHighlightsParameter CCHighlights;
491 Записывает в RegionData.Rotate значение FMath::DegreesToRadians<FVector3f>(RegionState->ActorRotation)
492 Записывает в RegionData.Translate значение RegionState->ActorLocation
494 Объявляет — const float ScaleMultiplier = View.WorldToMetersScale / 2.;
496 Записывает в RegionData.Scale значение (FVector3f)RegionState->ActorScale * ScaleMultiplier
498 Записывает в RegionData.WhiteTemp значение RegionState->Temperature
499 Записывает в RegionData.Tint значение RegionState->Tint
501 Записывает в RegionData.Inner значение RegionState->Inner
502 Записывает в RegionData.Outer значение RegionState->Outer
504 Записывает в RegionData.Falloff значение RegionState->Falloff
505 Записывает в RegionData.Intensity значение RegionState->Intensity
506 Записывает в RegionData.Invert значение RegionState->Invert
507 Записывает в RegionData.ExcludeStencil значение static_cast<uint32>(RegionState->PerActorColorCorrection)
509 Записывает в CCBase.ColorSaturation значение (FVector4f)RegionState->ColorGradingSettings.Global.Saturation
510 Записывает в CCBase.ColorContrast значение (FVector4f)RegionState->ColorGradingSettings.Global.Contrast
511 Записывает в CCBase.ColorGamma значение (FVector4f)RegionState->ColorGradingSettings.Global.Gamma
512 Записывает в CCBase.ColorGain значение (FVector4f)RegionState->ColorGradingSettings.Global.Gain
513 Записывает в CCBase.ColorOffset значение (FVector4f)RegionState->ColorGradingSettings.Global.Offset
516 Если (bIsAdvanced)
518   Объявляет — const float GammaMin = 0.02f;
519   Объявляет — const float GammaMax = 10.f;
521   Записывает в CCShadows.ColorSaturation значение (FVector4f)RegionState->ColorGradingSettings.Shadows.Saturation
522   Записывает в CCShadows.ColorContrast значение (FVector4f)RegionState->ColorGradingSettings.Shadows.Contrast
523   Записывает в CCShadows.ColorGamma значение (FVector4f)Clamp(RegionState->ColorGradingSettings.Shadows.Gamma, GammaMin, GammaMax)
524   Записывает в CCShadows.ColorGain значение (FVector4f)RegionState->ColorGradingSettings.Shadows.Gain
525   Записывает в CCShadows.ColorOffset значение (FVector4f)RegionState->ColorGradingSettings.Shadows.Offset
526   Записывает в CCShadows.ShadowMax значение RegionState->ColorGradingSettings.ShadowsMax
528   Записывает в CCMidtones.ColorSaturation значение (FVector4f)RegionState->ColorGradingSettings.Midtones.Saturation
529   Записывает в CCMidtones.ColorContrast значение (FVector4f)RegionState->ColorGradingSettings.Midtones.Contrast
530   Записывает в CCMidtones.ColorGamma значение (FVector4f)Clamp(RegionState->ColorGradingSettings.Midtones.Gamma, GammaMin, GammaMax)
531   Записывает в CCMidtones.ColorGain значение (FVector4f)RegionState->ColorGradingSettings.Midtones.Gain
532   Записывает в CCMidtones.ColorOffset значение (FVector4f)RegionState->ColorGradingSettings.Midtones.Offset
534   Записывает в CCHighlights.ColorSaturation значение (FVector4f)RegionState->ColorGradingSettings.Highlights.Saturation
535   Записывает в CCHighlights.ColorContrast значение (FVector4f)RegionState->ColorGradingSettings.Highlights.Contrast
536   Записывает в CCHighlights.ColorGamma значение (FVector4f)Clamp(RegionState->ColorGradingSettings.Highlights.Gamma, GammaMin, GammaMax)
537   Записывает в CCHighlights.ColorGain значение (FVector4f)RegionState->ColorGradingSettings.Highlights.Gain
538   Записывает в CCHighlights.ColorOffset значение (FVector4f)RegionState->ColorGradingSettings.Highlights.Offset
539   Записывает в CCHighlights.HighlightsMin значение RegionState->ColorGradingSettings.HighlightsMin
544 Ветка препроцессора — #if CLIP_PIXELS_OUTSIDE_AABB
547   Если (BackBufferRenderTarget.LoadAction == ERenderTargetLoadAction::ELoad)
549     Объявляет — FClearRectPS::FParameters* Parameters = GraphBuilder.AllocParameters<FClearRectPS::FParameters>();
550     Объявляет — TShaderMapRef<FClearRectPS> CopyPixelShader(GlobalShaderMap);
551     Объявляет — TShaderMapRef<FColorCorrectScreenPassVS> ScreenPassVS(GlobalShaderMap);
552     Записывает в Parameters->RenderTargets[0] значение BackBufferRenderTarget.GetRenderTargetBinding()
554     Вызывает AddDrawScreenPass( GraphBuilder, RDG_EVENT_NAME("ColorCorrectRegions_ClearViewport"), View, RegionViewport, RegionViewport, ScreenPassVS, CopyPixelShader, DefaultBlendState, Parameters )
568 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("ColorCorrectRegions"), PostProcessMaterialParameters, ERDGPassFlags::Raster, [&View, RegionViewport, VertexShader, PixelShader, DefaultBlendState, DepthStencilState, PostProcessMaterialParameters, RegionData, CCBase, CCShadows, CCMidtones, CCHighlights, bIsAdvanced, MergedStencilRenderTarget](FRHICommandList& RHICmdList) { DrawScreenPass( RHICmdList, View, RegionViewport, // Output Viewport RegionViewport, // Input Viewport FScreenPassPipelineState(VertexShader, PixelShader, DefaultBlendState, DepthStencilState), EScreenPassDrawFlags::None, [&](FRHICommandList& RHICmdList) { FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters(); SetUniformBufferParameterImmediate(BatchedParameters, PixelShader->GetUniformBufferParameter<FCCRRegionDataInputParameter>(), RegionData); SetUniformBufferParameterImmediate(BatchedParameters, PixelShader->GetUniformBufferParameter<FCCRColorCorrectParameter>(), CCBase); if (bIsAdvanced) { SetUniformBufferParameterImmediate(BatchedParameters, PixelShader->GetUniformBufferParameter<FCCRColorCorrectShadowsParameter>(), CCShadows); SetUniformBufferParameterImmediate(BatchedParameters, PixelShader->GetUniformBufferParameter<FCCRColorCorrectMidtonesParameter>(), CCMidtones); SetUniformBufferParameterImmediate(BatchedParameters, PixelShader->GetUniformBufferParameter<FCCRColorCorrectHighlightsParameter>(), CCHighlights); } PixelShader->SetParameters(BatchedParameters, View); SetShaderParameters(BatchedParameters, PixelShader, *PostProcessMaterialParameters); RHICmdList.SetBatchedShaderParameters(PixelShader.GetPixelShader(), BatchedParameters); BatchedParameters.Reset(); VertexShader->SetParameters(BatchedParameters, View); SetShaderParameters(BatchedParameters, VertexShader, *PostProcessMaterialParameters); RHICmdList.SetBatchedShaderParameters(VertexShader.GetVertexShader(), BatchedParameters); }); })
623 Записывает в BackBufferRenderTarget.LoadAction значение ERenderTargetLoadAction::ELoad
625 Объявляет — FCopyRectPS::FParameters* Parameters = GraphBuilder.AllocParameters<FCopyRectPS::FParameters>();
626 Записывает в Parameters->InputTexture значение BackBufferRenderTarget.Texture
627 Записывает в Parameters->InputSampler значение TStaticSamplerState<>::GetRHI()
628 Записывает в Parameters->RenderTargets[0] значение SceneColorRenderTarget.GetRenderTargetBinding()
630 Объявляет — TShaderMapRef<FCopyRectPS> CopyPixelShader(GlobalShaderMap);
631 Объявляет — TShaderMapRef<FColorCorrectScreenPassVS> ScreenPassVS(GlobalShaderMap);
633 Ветка препроцессора — #if CLIP_PIXELS_OUTSIDE_AABB
636   Объявляет — FRHIBlendState* CopyBlendState = TStaticBlendState<CW_RGB, BO_Add, BF_SourceAlpha, BF_InverseSourceAlpha, BO_Add, BF_Zero, BF_One>::GetRHI();
637   Ветка препроцессора — #else
638     Объявляет — FRHIBlendState* CopyBlendState = DefaultBlendState;
640 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("ColorCorrectRegions_CopyViewport"), Parameters, ERDGPassFlags::Raster, [&View, ScreenPassVS, CopyPixelShader, RegionViewport, Parameters, CopyBlendState](FRHICommandList& RHICmdList) { DrawScreenPass( RHICmdList, View, RegionViewport, RegionViewport, FScreenPassPipelineState(ScreenPassVS, CopyPixelShader, CopyBlendState), EScreenPassDrawFlags::None, [&](FRHICommandList&) { SetShaderParameters(RHICmdList, CopyPixelShader, CopyPixelShader.GetPixelShader(), *Parameters); }); })
659 Возвращает true
```

<a id="sym-227044"></a>

## __anon56f127ea0111::RenderRegion::__anon56f127ea0302

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSceneViewExtension.cpp, строка 586 · function

```
__anon56f127ea0111::RenderRegion::__anon56f127ea0302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 586–620

```
572 Захват лямбды — [&View, RegionViewport, VertexShader, PixelShader, DefaultBlendState, DepthStencilState, PostProcessMaterialParameters, RegionData, CCBase, CCShadows, CCMidtones, CCHighlights, bIsAdvanced, MergedStencilRenderTarget]
587 Вызывает DrawScreenPass( RHICmdList, View, RegionViewport, // Output Viewport RegionViewport, // Input Viewport FScreenPassPipelineState(VertexShader, PixelShader, DefaultBlendState, DepthStencilState), EScreenPassDrawFlags::None, [&](FRHICommandList& RHICmdList) { FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters(); SetUniformBufferParameterImmediate(BatchedParameters, PixelShader->GetUniformBufferParameter<FCCRRegionDataInputParameter>(), RegionData); SetUniformBufferParameterImmediate(BatchedParameters, PixelShader->GetUniformBufferParameter<FCCRColorCorrectParameter>(), CCBase); if (bIsAdvanced) { SetUniformBufferParameterImmediate(BatchedParameters, PixelShader->GetUniformBufferParameter<FCCRColorCorrectShadowsParameter>(), CCShadows); SetUniformBufferParameterImmediate(BatchedParameters, PixelShader->GetUniformBufferParameter<FCCRColorCorrectMidtonesParameter>(), CCMidtones); SetUniformBufferParameterImmediate(BatchedParameters, PixelShader->GetUniformBufferParameter<FCCRColorCorrectHighlightsParameter>(), CCHighlights); } PixelShader->SetParameters(BatchedParameters, View); SetShaderParameters(BatchedParameters, PixelShader, *PostProcessMaterialParameters); RHICmdList.SetBatchedShaderParameters(PixelShader.GetPixelShader(), BatchedParameters); BatchedParameters.Reset(); VertexShader->SetParameters(BatchedParameters, View); SetShaderParameters(BatchedParameters, VertexShader, *PostProcessMaterialParameters); RHICmdList.SetBatchedShaderParameters(VertexShader.GetVertexShader(), BatchedParameters); })
```

<a id="sym-227045"></a>

## __anon56f127ea0111::RenderRegion::__anon56f127ea0302::__anon56f127ea0402

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSceneViewExtension.cpp, строка 595 · function

```
__anon56f127ea0111::RenderRegion::__anon56f127ea0302::__anon56f127ea0402(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 595–618

```
594 Захват лямбды — [&]
596 Объявляет — FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters();
598 Вызывает SetUniformBufferParameterImmediate(BatchedParameters, PixelShader->GetUniformBufferParameter<FCCRRegionDataInputParameter>(), RegionData)
599 Вызывает SetUniformBufferParameterImmediate(BatchedParameters, PixelShader->GetUniformBufferParameter<FCCRColorCorrectParameter>(), CCBase)
600 Если (bIsAdvanced)
602   Вызывает SetUniformBufferParameterImmediate(BatchedParameters, PixelShader->GetUniformBufferParameter<FCCRColorCorrectShadowsParameter>(), CCShadows)
603   Вызывает SetUniformBufferParameterImmediate(BatchedParameters, PixelShader->GetUniformBufferParameter<FCCRColorCorrectMidtonesParameter>(), CCMidtones)
604   Вызывает SetUniformBufferParameterImmediate(BatchedParameters, PixelShader->GetUniformBufferParameter<FCCRColorCorrectHighlightsParameter>(), CCHighlights)
607 Вызывает PixelShader->SetParameters(BatchedParameters, View)
608 Вызывает SetShaderParameters(BatchedParameters, PixelShader, *PostProcessMaterialParameters)
610 Вызывает RHICmdList.SetBatchedShaderParameters(PixelShader.GetPixelShader(), BatchedParameters)
612 Вызывает BatchedParameters.Reset()
614 Вызывает VertexShader->SetParameters(BatchedParameters, View)
615 Вызывает SetShaderParameters(BatchedParameters, VertexShader, *PostProcessMaterialParameters)
617 Вызывает RHICmdList.SetBatchedShaderParameters(VertexShader.GetVertexShader(), BatchedParameters)
```

<a id="sym-227046"></a>

## __anon56f127ea0111::RenderRegion::__anon56f127ea0502

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSceneViewExtension.cpp, строка 645 · function

```
__anon56f127ea0111::RenderRegion::__anon56f127ea0502(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 645–657

```
644 Захват лямбды — [&View, ScreenPassVS, CopyPixelShader, RegionViewport, Parameters, CopyBlendState]
646 Вызывает DrawScreenPass( RHICmdList, View, RegionViewport, RegionViewport, FScreenPassPipelineState(ScreenPassVS, CopyPixelShader, CopyBlendState), EScreenPassDrawFlags::None, [&](FRHICommandList&) { SetShaderParameters(RHICmdList, CopyPixelShader, CopyPixelShader.GetPixelShader(), *Parameters); })
```

<a id="sym-227047"></a>

## __anon56f127ea0111::RenderRegion::__anon56f127ea0502::__anon56f127ea0602

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSceneViewExtension.cpp, строка 654 · function

```
__anon56f127ea0111::RenderRegion::__anon56f127ea0502::__anon56f127ea0602(FRHICommandList&)
```

Лямбда AST · строки 654–656

```
653 Захват лямбды — [&]
655 Вызывает SetShaderParameters(RHICmdList, CopyPixelShader, CopyPixelShader.GetPixelShader(), *Parameters)
```

<a id="sym-227048"></a>

## FColorCorrectRegionsSceneViewExtension::FColorCorrectRegionsSceneViewExtension

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSceneViewExtension.cpp, строка 665 · function

```
FColorCorrectRegionsSceneViewExtension::FColorCorrectRegionsSceneViewExtension(const FAutoRegister & AutoRegister,UWorld * InWorld,UColorCorrectRegionsSubsystem * InWorldSubsystem)
```

AST · строки 665–668

```
665 Инициализирует — : FWorldSceneViewExtension(AutoRegister, InWorld), WorldSubsystem(InWorldSubsystem)
667 Пустое тело функции.
```

<a id="sym-227049"></a>

## FColorCorrectRegionsSceneViewExtension::BeginRenderViewFamily

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSceneViewExtension.cpp, строка 670 · function

```
void FColorCorrectRegionsSceneViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 670–676

```
672 Если (IsValid(WorldSubsystem))
674   Вызывает WorldSubsystem->TransferStates()
```

<a id="sym-227050"></a>

## FColorCorrectRegionsSceneViewExtension::PrePostProcessPass_RenderThread

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSceneViewExtension.cpp, строка 678 · function

```
void FColorCorrectRegionsSceneViewExtension::PrePostProcessPass_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessingInputs & Inputs)
```

AST · строки 678–780

```
680 Если (IsValid(WorldSubsystem))
683   Если ((WorldSubsystem->ProxiesPriorityBased.Num() == 0 && WorldSubsystem->ProxiesDistanceBased.Num() == 0) || !ViewSupportsRegions(View))
685     Завершает вызов без значения
688 Иначе
690   Завершает вызов без значения
693 Вызывает Inputs.Validate()
695 Объявляет — const FSceneViewFamily& ViewFamily = *View.Family;
697 Объявляет — const FIntRect PrimaryViewRect = UE::FXRenderingUtils::GetRawViewRectUnsafe(View);
700 Объявляет — const float ScreenPercentage = (View.UnscaledViewRect.Width() > 0) ? static_cast<float>(PrimaryViewRect.Width()) / static_cast<float>(View.UnscaledViewRect.Width()) : ViewFamily.SecondaryViewFraction;
702 Объявляет — FScreenPassTexture SceneColor((*Inputs.SceneTextures)->SceneColorTexture, PrimaryViewRect);
704 Если (!SceneColor.IsValid())
706   Завершает вызов без значения
711 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
714 Объявляет — FRDGTextureDesc ColorCorrectRegionsOutputDesc = SceneColor.Texture->Desc;
716 Записывает в ColorCorrectRegionsOutputDesc.Format значение PF_FloatRGBA
717 Объявляет — FLinearColor ClearColor(0., 0., 0., 0.);
718 Записывает в ColorCorrectRegionsOutputDesc.ClearValue значение FClearValueBinding(ClearColor)
720 Объявляет — FRDGTexture* BackBufferRenderTargetTexture = GraphBuilder.CreateTexture(ColorCorrectRegionsOutputDesc, TEXT("BackBufferRenderTargetTexture"));
721 Объявляет — FScreenPassRenderTarget BackBufferRenderTarget = FScreenPassRenderTarget(BackBufferRenderTargetTexture, SceneColor.ViewRect, ERenderTargetLoadAction::EClear);
722 Объявляет — FScreenPassRenderTarget SceneColorRenderTarget(SceneColor, ERenderTargetLoadAction::ELoad);
723 Объявляет — const FScreenPassTextureViewport SceneColorTextureViewport(SceneColor);
725 Объявляет — FRHIBlendState* DefaultBlendState = FScreenPassPipelineState::FDefaultBlendState::GetRHI();
727 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "Color Correct Regions %dx%d", SceneColorTextureViewport.Rect.Width(), SceneColorTextureViewport.Rect.Height())
729 Объявляет — FRHISamplerState* PointClampSampler = TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI();
730 Объявляет — const FScreenPassTextureViewportParameters SceneTextureViewportParams = GetTextureViewportParameters(SceneColorTextureViewport);
731 Объявляет — FScreenPassTextureInput SceneTextureInput;
733 Записывает в SceneTextureInput.Viewport значение SceneTextureViewportParams
734 Записывает в SceneTextureInput.Texture значение SceneColorRenderTarget.Texture
735 Записывает в SceneTextureInput.Sampler значение PointClampSampler
740 Объявляет — FSceneTextureShaderParameters SceneTextures = CreateSceneTextureShaderParameters(GraphBuilder, View, ESceneTextureSetupMode::All);
743 Цикл — for (auto It = WorldSubsystem->ProxiesPriorityBased.CreateConstIterator(); It; ++It)
745   Объявляет — FColorCorrectRenderProxyPtr Region = *It;
746   Вызывает RenderRegion(GraphBuilder , View , ViewFamily , Region , PrimaryViewRect , SceneColorRenderTarget , ScreenPercentage , BackBufferRenderTarget , SceneTextureViewportParams , SceneTextureInput , SceneTextures , GlobalShaderMap , DefaultBlendState)
760 Вызывает SortRegionProxiesByDistance(WorldSubsystem->ProxiesDistanceBased, View.ViewLocation)
761 Цикл — for (auto It = WorldSubsystem->ProxiesDistanceBased.CreateConstIterator(); It; ++It)
763   Объявляет — FColorCorrectRenderProxyPtr Region = *It;
764   Вызывает RenderRegion(GraphBuilder , View , ViewFamily , Region , PrimaryViewRect , SceneColorRenderTarget , ScreenPercentage , BackBufferRenderTarget , SceneTextureViewportParams , SceneTextureInput , SceneTextures , GlobalShaderMap , DefaultBlendState)
```

<a id="sym-227051"></a>

## FColorCorrectRegionsSceneViewExtension::Invalidate

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSceneViewExtension.cpp, строка 782 · function

```
void FColorCorrectRegionsSceneViewExtension::Invalidate()
```

Выполняет присваивание WorldSubsystem из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 782–785

```
784 Записывает в WorldSubsystem значение nullptr
```

<a id="sym-227052"></a>

## FColorCorrectRegionsSceneViewExtension::FColorCorrectRegionsSceneViewExtension

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSceneViewExtension.h, строка 14 · prototype

```
FColorCorrectRegionsSceneViewExtension::FColorCorrectRegionsSceneViewExtension(const FAutoRegister & AutoRegister,UWorld * InWorld,UColorCorrectRegionsSubsystem * InWorldSubsystem)
```

[Разбор связанной реализации](symbols-0228.md#sym-227048)

<a id="sym-227053"></a>

## FColorCorrectRegionsSceneViewExtension::SetupViewFamily

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSceneViewExtension.h, строка 17 · function

```
void FColorCorrectRegionsSceneViewExtension::SetupViewFamily(FSceneViewFamily & InViewFamily)
```

Границы Ctags · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-227054"></a>

## FColorCorrectRegionsSceneViewExtension::SetupView

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSceneViewExtension.h, строка 18 · function

```
void FColorCorrectRegionsSceneViewExtension::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

Границы Ctags · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-227055"></a>

## FColorCorrectRegionsSceneViewExtension::BeginRenderViewFamily

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSceneViewExtension.h, строка 19 · prototype

```
void FColorCorrectRegionsSceneViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0228.md#sym-227049)

<a id="sym-227056"></a>

## FColorCorrectRegionsSceneViewExtension::PrePostProcessPass_RenderThread

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSceneViewExtension.h, строка 20 · prototype

```
void FColorCorrectRegionsSceneViewExtension::PrePostProcessPass_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessingInputs & Inputs)
```

[Разбор связанной реализации](symbols-0228.md#sym-227050)

<a id="sym-227057"></a>

## FColorCorrectRegionsSceneViewExtension::Invalidate

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSceneViewExtension.h, строка 24 · prototype

```
void FColorCorrectRegionsSceneViewExtension::Invalidate()
```

[Разбор связанной реализации](symbols-0228.md#sym-227051)

Комментарий исходника

```
Called when owning subsystem needs to release this extension.
```

<a id="sym-227058"></a>

## __anon818920310111::FindIfActorIsUsedByCCR

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsStencilManager.cpp, строка 46 · function

```
bool __anon818920310111::FindIfActorIsUsedByCCR(TSoftObjectPtr<AActor> ActorToSearchFor,const TArray<AActor * > & CCRsToSearchIn,TSharedPtr<FStencilData> & OutStencilDataToUse)
```

AST · строки 46–72

```
48 Объявляет — bool bAssignNewStencilId = false;
49 Записывает в OutStencilDataToUse значение nullptr
51 Перебор — for (const AActor* ActorCCR : CCRsToSearchIn)
53   Объявляет — const AColorCorrectRegion* CCR = Cast<AColorCorrectRegion>(ActorCCR);
54   Если (CCR->PerAffectedActorStencilData.Contains(ActorToSearchFor))
56     Записывает в OutStencilDataToUse значение CCR->PerAffectedActorStencilData[ActorToSearchFor]
57     Если (CCR->PerAffectedActorStencilData.Num() > 1)
59       Объявляет — TSharedPtr<FStencilData> TempStencilData = CCR->PerAffectedActorStencilData[ActorToSearchFor];
60       Перебор — for (const TPair<TSoftObjectPtr<AActor>, TSharedPtr<FStencilData>>& StencilDataPair : CCR->PerAffectedActorStencilData)
62         Если (StencilDataPair.Key != ActorToSearchFor && StencilDataPair.Value->AssignedStencil == TempStencilData->AssignedStencil)
64           Записывает в bAssignNewStencilId значение true
65           Возвращает bAssignNewStencilId
71 Возвращает bAssignNewStencilId
```

<a id="sym-227059"></a>

## __anon818920310111::AssignStencilIdToActor

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsStencilManager.cpp, строка 79 · function

```
void __anon818920310111::AssignStencilIdToActor(AColorCorrectRegion * InRegion,bool bIgnoreUserNotification,bool bSoftAssign,TSoftObjectPtr<AActor> ActorToAssignStencilTo,TSharedPtr<FStencilData> StencilData)
```

AST · строки 79–127

```
81 Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
82 Вызывает ActorToAssignStencilTo->GetComponents<UPrimitiveComponent>(PrimitiveComponents)
83 Ветка препроцессора — #if WITH_EDITOR
84   Если (!bSoftAssign)
86     Вызывает ActorToAssignStencilTo->Modify()
89 Объявляет — uint8 StencilIdMin = FMath::Min(CVarStencilIdRangeMin.GetValueOnAnyThread(), CVarStencilIdRangeMax.GetValueOnAnyThread());
90 Объявляет — uint8 StencilIdMax = FMath::Max(CVarStencilIdRangeMin.GetValueOnAnyThread(), CVarStencilIdRangeMax.GetValueOnAnyThread());
91 Перебор — for (UPrimitiveComponent* PrimitiveComponent : PrimitiveComponents)
94   Если ((PrimitiveComponent->bRenderCustomDepth && PrimitiveComponent->CustomDepthStencilValue < StencilIdMin))
96     Объявляет — EAppReturnType::Type Answer = EAppReturnType::Yes;
97     Если (!bIgnoreUserNotification)
99       Объявляет — auto Text = FString::Printf(TEXT("The actor \'%s\' already has Custom Depth Stencil Id assigned that is out of range.\
													\nWould you like for Color Correct Regions to manage Stencil Id?\
													\nThe value will be reassigned to within managed range [%d %d]."), *ActorToAssignStencilTo->GetName(), StencilIdMin, StencilIdMax);
102       Записывает в Answer значение FMessageDialog::Open(EAppMsgType::YesNo, FText::FromString(Text))
105     Если (Answer == EAppReturnType::No)
107       Записывает в StencilData->AssignedStencil значение PrimitiveComponent->CustomDepthStencilValue
108       Вызывает InRegion->PerAffectedActorStencilData.Add(ActorToAssignStencilTo, StencilData)
109       Завершает вызов без значения
112   Если (!bSoftAssign)
114     Ветка препроцессора — #if WITH_EDITOR
115       Вызывает PrimitiveComponent->Modify()
117     Вызывает PrimitiveComponent->SetRenderCustomDepth(true)
118     Записывает в PrimitiveComponent->CustomDepthStencilValue значение static_cast<int32>(StencilData->AssignedStencil)
119     Вызывает PrimitiveComponent->MarkRenderStateDirty()
121   Иначе
123     Записывает в StencilData->AssignedStencil значение PrimitiveComponent->CustomDepthStencilValue
126 Вызывает InRegion->PerAffectedActorStencilData.Add(ActorToAssignStencilTo, StencilData)
```

<a id="sym-227060"></a>

## __anon818920310111::ClearStencilIdFromActor

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsStencilManager.cpp, строка 132 · function

```
void __anon818920310111::ClearStencilIdFromActor(TSoftObjectPtr<AActor> ActorToAssignStencilTo)
```

AST с фрагментами · строки 132–175

```
134 Объявляет — uint8 StencilIdMin = FMath::Min(CVarStencilIdRangeMin.GetValueOnAnyThread(), CVarStencilIdRangeMax.GetValueOnAnyThread());
135 Если (ActorToAssignStencilTo.IsValid())
137   Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
138   Вызывает ActorToAssignStencilTo->GetComponents<UPrimitiveComponent>(PrimitiveComponents)
140   Объявляет — bool bNeedsDirtying = false;
141   Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponentsToDirty;
143   Перебор — for (UPrimitiveComponent* PrimitiveComponent : PrimitiveComponents)
146     Если (PrimitiveComponent->bRenderCustomDepth && PrimitiveComponent->CustomDepthStencilValue >= StencilIdMin)
148       Записывает в bNeedsDirtying значение true
149       Вызывает PrimitiveComponentsToDirty.Add(PrimitiveComponent)
153   Фрагмент с неоднозначным синтаксисом — if (bNeedsDirtying
154   Ветка препроцессора — #if WITH_EDITOR
155     Фрагмент с неоднозначным синтаксисом — && GEditor #endif ) {
159     Ветка препроцессора — #if WITH_EDITOR
160       Объявляет — const FScopedTransaction Transaction(LOCTEXT("PerActorCCActorCleaned", "Per actor CC Actor Stencil Id Cleared."));
161       Вызывает ActorToAssignStencilTo->Modify()
164     Перебор — for (UPrimitiveComponent* PrimitiveComponent : PrimitiveComponentsToDirty)
166       Ветка препроцессора — #if WITH_EDITOR
167         Вызывает PrimitiveComponent->Modify()
169       Вызывает PrimitiveComponent->SetRenderCustomDepth(false)
170       Записывает в PrimitiveComponent->CustomDepthStencilValue значение 0
171       Вызывает PrimitiveComponent->MarkRenderStateDirty()
```

<a id="sym-227061"></a>

## __anon818920310111::IsActorAssignedToOtherCCR

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsStencilManager.cpp, строка 180 · function

```
bool __anon818920310111::IsActorAssignedToOtherCCR(AColorCorrectRegion * CurrentCCR,TSoftObjectPtr<AActor> ActorToSearchFor,const TArray<AActor * > & CCRsToSearchIn)
```

AST · строки 180–197

```
182 Объявляет — bool bAssignNewStencilId = false;
184 Перебор — for (const AActor* ActorCCR : CCRsToSearchIn)
186   Объявляет — const AColorCorrectRegion* CCR = Cast<AColorCorrectRegion>(ActorCCR);
187   Если (CurrentCCR == CCR)
189     Переходит к следующей итерации — continue;
191   Если (CCR->PerAffectedActorStencilData.Contains(ActorToSearchFor))
193     Возвращает true
196 Возвращает false
```

<a id="sym-227062"></a>

## FColorCorrectRegionsStencilManager::AssignStencilNumberToActorForSelectedRegion

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsStencilManager.cpp, строка 201 · function

```
void FColorCorrectRegionsStencilManager::AssignStencilNumberToActorForSelectedRegion(UWorld * CurrentWorld,AColorCorrectRegion * Region,TSoftObjectPtr<AActor> ActorToAssignStencilTo,bool bIgnoreUserNotifications,bool bSoftAssign)
```

AST · строки 201–302

```
203 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("CCR.StencilManager.AssignStencilNumberToActorForSelectedRegion %s"), *Region->GetName()))
204 Вызывает verify(ActorToAssignStencilTo.IsValid())
206 Объявляет — TArray<FStencilData> StencilDatas;
208 Объявляет — ULevel* CurrentLevel = CurrentWorld->GetCurrentLevel();
209 Если (Region->PerAffectedActorStencilData.Contains(ActorToAssignStencilTo) && Region->PerAffectedActorStencilData[ActorToAssignStencilTo]->AssignedStencil != 0)
212   Завершает вызов без значения
216 Объявляет — TArray<AActor*> AllCCRsInCurrentLevel;
218 Объявляет — TSharedPtr<FStencilData> StencilDataToUse;
219 Объявляет — TSortedMap<uint32, TSharedPtr<FStencilData>> AllUsedIds;
222 Цикл — for (TActorIterator<AColorCorrectRegion> It(CurrentWorld); It; ++It)
224   Объявляет — AColorCorrectRegion* CCR = *It;
225   Вызывает AllCCRsInCurrentLevel.Add(CCR)
226   Перебор — for (const TPair<TSoftObjectPtr<AActor>, TSharedPtr<FStencilData>>& StencilDataPair : CCR->PerAffectedActorStencilData)
228     Вызывает AllUsedIds.Add(StencilDataPair.Value->AssignedStencil, StencilDataPair.Value)
233 Объявляет — bool bAssignNewStencilId = FindIfActorIsUsedByCCR(ActorToAssignStencilTo, AllCCRsInCurrentLevel, StencilDataToUse);
235 Объявляет — bool bUsedByAnotherCCR = StencilDataToUse.IsValid();
237 Объявляет — uint8 StencilIdMin = FMath::Min(CVarStencilIdRangeMin.GetValueOnAnyThread(), CVarStencilIdRangeMax.GetValueOnAnyThread());
238 Объявляет — uint8 StencilIdMax = FMath::Max(CVarStencilIdRangeMin.GetValueOnAnyThread(), CVarStencilIdRangeMax.GetValueOnAnyThread());
247 Если (!StencilDataToUse.IsValid())
249   Записывает в StencilDataToUse значение MakeShared<FStencilData>()
250   Записывает в bAssignNewStencilId значение true
252   Если (Region->PerAffectedActorStencilData.Num() > 0)
254     Перебор — for (const TPair<TSoftObjectPtr<AActor>, TSharedPtr<FStencilData>>& ActorDataPair : Region->PerAffectedActorStencilData)
256       Если (!IsActorAssignedToOtherCCR(Region, ActorDataPair.Key, AllCCRsInCurrentLevel))
258         Если (ActorDataPair.Value->AssignedStencil >= StencilIdMin && ActorDataPair.Value->AssignedStencil <= StencilIdMax)
262           Записывает в bAssignNewStencilId значение false
263           Записывает в StencilDataToUse->AssignedStencil значение ActorDataPair.Value->AssignedStencil
264           Выходит из ближайшего цикла или switch — break;
276 Если (!bAssignNewStencilId)
278   Вызывает AssignStencilIdToActor(Region, bUsedByAnotherCCR || bIgnoreUserNotifications, bSoftAssign, ActorToAssignStencilTo, StencilDataToUse)
279   Завершает вызов без значения
282 Если (bAssignNewStencilId)
284   Объявляет — uint8 NextAvailableStencilId = StencilIdMin;
286   Цикл с условием — while (NextAvailableStencilId <= StencilIdMax)
288     Если (!AllUsedIds.Contains(NextAvailableStencilId))
290       Выходит из ближайшего цикла или switch — break;
292     Операция — NextAvailableStencilId++
294   Если (NextAvailableStencilId > StencilIdMax)
296     Вызывает UE_LOGF(ColorCorrectRegions, Error, "Run out of Custom Depth Stencil ID values to be used. The maximum stencil ID is assigned. This may yeild unexpected results. ")
297     Записывает в NextAvailableStencilId значение StencilIdMax
299   Записывает в StencilDataToUse->AssignedStencil значение NextAvailableStencilId
300   Вызывает AssignStencilIdToActor(Region, bUsedByAnotherCCR || bIgnoreUserNotifications, bSoftAssign, ActorToAssignStencilTo, StencilDataToUse)
```

<a id="sym-227063"></a>

## FColorCorrectRegionsStencilManager::RemoveStencilNumberForSelectedRegion

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsStencilManager.cpp, строка 304 · function

```
void FColorCorrectRegionsStencilManager::RemoveStencilNumberForSelectedRegion(UWorld * CurrentWorld,AColorCorrectRegion * Region)
```

AST · строки 304–346

```
306 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("CCR.StencilManager.RemoveStencilNumberForSelectedRegion %s"), *Region->GetName()))
307 Объявляет — TSet<TSoftObjectPtr<AActor>> ActorsToCleanup;
310 Перебор — for (const TPair<TSoftObjectPtr<AActor>, TSharedPtr<FStencilData>>& ActorDataPair : Region->PerAffectedActorStencilData)
312   Если (!Region->AffectedActors.Contains(ActorDataPair.Key))
314     Вызывает ActorsToCleanup.Add(ActorDataPair.Key)
318 Объявляет — ULevel* CurrentLevel = CurrentWorld->GetCurrentLevel();
319 Объявляет — TArray<AActor*> AllCCRsInCurrentLevel = ObjectPtrDecay(CurrentLevel->Actors).FilterByPredicate([](const AActor* Actor) { return Cast<AColorCorrectRegion>(Actor) != nullptr; });
322 Перебор — for (TSoftObjectPtr<AActor> ActorToRemove : ActorsToCleanup)
324   Вызывает Region->PerAffectedActorStencilData.Remove(ActorToRemove)
326   Объявляет — bool bUsedByAnotherActor = false;
327   Перебор — for (AActor* ActorCCR : AllCCRsInCurrentLevel)
329     Объявляет — AColorCorrectRegion* OtherCCR = Cast<AColorCorrectRegion>(ActorCCR);
331     Если (OtherCCR->PerAffectedActorStencilData.Contains(ActorToRemove))
333       Вызывает OtherCCR->PerAffectedActorStencilData.Remove(ActorToRemove)
334       Вызывает AssignStencilNumberToActorForSelectedRegion(CurrentWorld, OtherCCR, ActorToRemove, true, false)
335       Записывает в bUsedByAnotherActor значение true
336       Выходит из ближайшего цикла или switch — break;
341   Если (!bUsedByAnotherActor)
343     Вызывает ClearStencilIdFromActor(ActorToRemove)
```

<a id="sym-227064"></a>

## FColorCorrectRegionsStencilManager::RemoveStencilNumberForSelectedRegion::__anon818920310202

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsStencilManager.cpp, строка 319 · function

```
FColorCorrectRegionsStencilManager::RemoveStencilNumberForSelectedRegion::__anon818920310202(const AActor* Actor)
```

Лямбда AST · строки 319–319

```
319 Захват лямбды — []
319 Возвращает Cast<AColorCorrectRegion>(Actor) != nullptr
```

<a id="sym-227065"></a>

## FColorCorrectRegionsStencilManager::OnCCRRemoved

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsStencilManager.cpp, строка 348 · function

```
void FColorCorrectRegionsStencilManager::OnCCRRemoved(UWorld * CurrentWorld,AColorCorrectRegion * Region)
```

AST · строки 348–381

```
350 Объявляет — ULevel* CurrentLevel = CurrentWorld->GetCurrentLevel();
351 Объявляет — TArray<AActor*> AllCCRsInCurrentLevel = ObjectPtrDecay(CurrentLevel->Actors).FilterByPredicate([](const AActor* Actor) { return Cast<AColorCorrectRegion>(Actor) != nullptr; });
354 Перебор — for (const TPair<TSoftObjectPtr<AActor>, TSharedPtr<FStencilData>>& ActorDataPair : Region->PerAffectedActorStencilData)
356   Объявляет — bool bUsedByAnotherActor = false;
357   Перебор — for (AActor* ActorCCR : AllCCRsInCurrentLevel)
359     Объявляет — AColorCorrectRegion* OtherCCR = Cast<AColorCorrectRegion>(ActorCCR);
360     Если (OtherCCR == Region)
362       Переходит к следующей итерации — continue;
365     Если (OtherCCR->PerAffectedActorStencilData.Contains(ActorDataPair.Key))
367       Вызывает OtherCCR->PerAffectedActorStencilData.Remove(ActorDataPair.Key)
368       Вызывает AssignStencilNumberToActorForSelectedRegion(CurrentWorld, OtherCCR, ActorDataPair.Key, true, false)
369       Записывает в bUsedByAnotherActor значение true
370       Выходит из ближайшего цикла или switch — break;
375   Если (!bUsedByAnotherActor)
377     Вызывает ClearStencilIdFromActor(ActorDataPair.Key)
380 Вызывает Region->PerAffectedActorStencilData.Empty()
```

<a id="sym-227066"></a>

## FColorCorrectRegionsStencilManager::OnCCRRemoved::__anon818920310302

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsStencilManager.cpp, строка 351 · function

```
FColorCorrectRegionsStencilManager::OnCCRRemoved::__anon818920310302(const AActor* Actor)
```

Лямбда AST · строки 351–351

```
351 Захват лямбды — []
351 Возвращает Cast<AColorCorrectRegion>(Actor) != nullptr
```

<a id="sym-227067"></a>

## FColorCorrectRegionsStencilManager::ClearInvalidActorsForSelectedRegion

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsStencilManager.cpp, строка 383 · function

```
void FColorCorrectRegionsStencilManager::ClearInvalidActorsForSelectedRegion(AColorCorrectRegion * Region)
```

AST · строки 383–397

```
385 Объявляет — TArray<TSoftObjectPtr<AActor>> ActorsToCleanup;
386 Перебор — for (TSoftObjectPtr<AActor> Actor : Region->AffectedActors)
388   Если (!Actor.IsValid())
390     Вызывает ActorsToCleanup.Add(Actor)
393 Перебор — for (TSoftObjectPtr<AActor> Actor : ActorsToCleanup)
395   Вызывает Region->AffectedActors.Remove(Actor)
```

<a id="sym-227068"></a>

## FColorCorrectRegionsStencilManager::AssignStencilIdsToAllActorsForCCR

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsStencilManager.cpp, строка 399 · function

```
void FColorCorrectRegionsStencilManager::AssignStencilIdsToAllActorsForCCR(UWorld * CurrentWorld,AColorCorrectRegion * Region,bool bIgnoreUserNotifications,bool bSoftAssign)
```

AST · строки 399–411

```
401 Если (Region->AffectedActors.Num() > 0)
403   Перебор — for (TSoftObjectPtr<AActor> Actor : Region->AffectedActors)
405     Если (Actor.IsValid())
407       Вызывает FColorCorrectRegionsStencilManager::AssignStencilNumberToActorForSelectedRegion(CurrentWorld, Region, Actor, bIgnoreUserNotifications, bSoftAssign)
```

<a id="sym-227069"></a>

## FColorCorrectRegionsStencilManager::CleanActor

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsStencilManager.cpp, строка 413 · function

```
void FColorCorrectRegionsStencilManager::CleanActor(AActor * Actor)
```

Передаёт управление ClearStencilIdFromActor с аргументами Actor. Сам вызов записан как отдельная инструкция.

AST · строки 413–416

```
415 Вызывает ClearStencilIdFromActor(Actor)
```

<a id="sym-227070"></a>

## FColorCorrectRegionsStencilManager::CheckAssignedActorsValidity

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsStencilManager.cpp, строка 418 · function

```
void FColorCorrectRegionsStencilManager::CheckAssignedActorsValidity(AColorCorrectRegion * Region)
```

AST · строки 418–468

```
420 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("CCR.StencilManager.CheckAssignedActorsValidity %s"), *Region->GetName()))
422 Если (Region->PerAffectedActorStencilData.Num() > 0)
424   Объявляет — TMap<TSoftObjectPtr<AActor>, TSharedPtr<FStencilData>> ActorsToUpdate;
425   Перебор — for (const TPair<TSoftObjectPtr<AActor>, TSharedPtr<FStencilData>>& StencilDataPair : Region->PerAffectedActorStencilData)
427     Объявляет — TSoftObjectPtr<AActor> Actor = StencilDataPair.Key;
428     Если (Actor.IsValid())
430       Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
432       Вызывает Actor->GetComponents<UPrimitiveComponent>(PrimitiveComponents)
433       Если (AColorCorrectRegion* CCRCast = Cast<AColorCorrectRegion>(Actor.Get()))
435         Переходит к следующей итерации — continue;
437       Перебор — for (UPrimitiveComponent* PrimitiveComponent : PrimitiveComponents)
439         Если (PrimitiveComponent->CustomDepthStencilValue != StencilDataPair.Value->AssignedStencil || !PrimitiveComponent->bRenderCustomDepth)
441           Объявляет — auto Text = FString::Printf(TEXT("Custom Stencil Id for Actor: '%s', Component: '%s' is managed by Color Correct Region '%s' and has been modified manually. Would you like to change the id back?"), *Actor->GetName(), *PrimitiveComponent->GetName(), *Region->GetName());
442           Объявляет — EAppReturnType::Type Answer = EAppReturnType::No;
443           Если (CVarEnablePopupStencilIdChangedOnActors.GetValueOnAnyThread())
445             Записывает в Answer значение FMessageDialog::Open(EAppMsgType::YesNo, FText::FromString(Text))
447           Если (Answer == EAppReturnType::No)
450             Записывает в StencilDataPair.Value->AssignedStencil значение PrimitiveComponent->CustomDepthStencilValue
452           Вызывает ActorsToUpdate.Add(StencilDataPair.Key, StencilDataPair.Value)
453           Выходит из ближайшего цикла или switch — break;
459   Перебор — for (const TPair<TSoftObjectPtr<AActor>, TSharedPtr<FStencilData>>& ActorToUpdate : ActorsToUpdate)
461     Вызывает Region->PerAffectedActorStencilData.Remove(ActorToUpdate.Key)
464     Вызывает AssignStencilIdToActor(Region, true, false, ActorToUpdate.Key, ActorToUpdate.Value)
```

<a id="sym-227071"></a>

## FColorCorrectRegionsStencilManager::AssignStencilNumberToActorForSelectedRegion

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsStencilManager.h, строка 13 · prototype

```
void FColorCorrectRegionsStencilManager::AssignStencilNumberToActorForSelectedRegion(UWorld * CurrentWorld,AColorCorrectRegion * Region,TSoftObjectPtr<AActor> ActorToAssignStencilTo,bool bIgnoreUserNotifications,bool bSoftAssign)
```

[Разбор связанной реализации](symbols-0228.md#sym-227062)

<a id="sym-227072"></a>

## FColorCorrectRegionsStencilManager::RemoveStencilNumberForSelectedRegion

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsStencilManager.h, строка 14 · prototype

```
void FColorCorrectRegionsStencilManager::RemoveStencilNumberForSelectedRegion(UWorld * CurrentWorld,AColorCorrectRegion * Region)
```

[Разбор связанной реализации](symbols-0228.md#sym-227063)

<a id="sym-227073"></a>

## FColorCorrectRegionsStencilManager::OnCCRRemoved

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsStencilManager.h, строка 15 · prototype

```
void FColorCorrectRegionsStencilManager::OnCCRRemoved(UWorld * CurrentWorld,AColorCorrectRegion * Region)
```

[Разбор связанной реализации](symbols-0228.md#sym-227065)

<a id="sym-227074"></a>

## FColorCorrectRegionsStencilManager::ClearInvalidActorsForSelectedRegion

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsStencilManager.h, строка 16 · prototype

```
void FColorCorrectRegionsStencilManager::ClearInvalidActorsForSelectedRegion(AColorCorrectRegion * Region)
```

[Разбор связанной реализации](symbols-0228.md#sym-227067)

<a id="sym-227075"></a>

## FColorCorrectRegionsStencilManager::AssignStencilIdsToAllActorsForCCR

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsStencilManager.h, строка 17 · prototype

```
void FColorCorrectRegionsStencilManager::AssignStencilIdsToAllActorsForCCR(UWorld * CurrentWorld,AColorCorrectRegion * Region,bool bIgnoreUserNotifications,bool bSoftAssign)
```

[Разбор связанной реализации](symbols-0228.md#sym-227068)

<a id="sym-227076"></a>

## FColorCorrectRegionsStencilManager::CleanActor

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsStencilManager.h, строка 18 · prototype

```
void FColorCorrectRegionsStencilManager::CleanActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-0228.md#sym-227069)

<a id="sym-227077"></a>

## FColorCorrectRegionsStencilManager::CheckAssignedActorsValidity

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsStencilManager.h, строка 21 · prototype

```
void FColorCorrectRegionsStencilManager::CheckAssignedActorsValidity(AColorCorrectRegion * Region)
```

[Разбор связанной реализации](symbols-0228.md#sym-227070)

Комментарий исходника

```
Runs over all actors assigned to the selected Region and makes sure that Stencil Ids match the ones assigned to it.
```

<a id="sym-227078"></a>

## UColorCorrectRegionsSubsystem::Initialize

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSubsystem.h, строка 45 · prototype

```
void UColorCorrectRegionsSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0227.md#sym-226981)

Комментарий исходника

```
Subsystem Init/Deinit
```

<a id="sym-227079"></a>

## UColorCorrectRegionsSubsystem::Deinitialize

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSubsystem.h, строка 46 · prototype

```
void UColorCorrectRegionsSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0227.md#sym-226982)

<a id="sym-227080"></a>

## UColorCorrectRegionsSubsystem::IsTickableInEditor

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSubsystem.h, строка 48 · function

```
bool UColorCorrectRegionsSubsystem::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-227081"></a>

## UColorCorrectRegionsSubsystem::Tick

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSubsystem.h, строка 49 · prototype

```
void UColorCorrectRegionsSubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0227.md#sym-226986)

<a id="sym-227082"></a>

## UColorCorrectRegionsSubsystem::GetStatId

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSubsystem.h, строка 50 · function

```
TStatId UColorCorrectRegionsSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UColorCorrectRegionsSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 50–50

```
50 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UColorCorrectRegionsSubsystem, STATGROUP_Tickables)
```

<a id="sym-227083"></a>

## UColorCorrectRegionsSubsystem::OnActorSpawned

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSubsystem.h, строка 55 · prototype

```
void UColorCorrectRegionsSubsystem::OnActorSpawned(AActor * InActor)
```

[Разбор связанной реализации](symbols-0227.md#sym-226991)

Комментарий исходника

```
A callback for CC Region creation.
```

<a id="sym-227084"></a>

## UColorCorrectRegionsSubsystem::OnActorDeleted

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSubsystem.h, строка 58 · prototype

```
void UColorCorrectRegionsSubsystem::OnActorDeleted(AActor * InActor,bool bClearStencilIdValues)
```

[Разбор связанной реализации](symbols-0227.md#sym-226992)

Комментарий исходника

```
A callback for CC Region deletion.
```

<a id="sym-227085"></a>

## UColorCorrectRegionsSubsystem::OnDuplicateActorsBegin

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSubsystem.h, строка 61 · function

```
void UColorCorrectRegionsSubsystem::OnDuplicateActorsBegin()
```

Выполняет присваивание bDuplicationStarted из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–61

```
61 Записывает в bDuplicationStarted значение true
```

<a id="sym-227086"></a>

## UColorCorrectRegionsSubsystem::OnDuplicateActorsEnd

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSubsystem.h, строка 64 · prototype

```
void UColorCorrectRegionsSubsystem::OnDuplicateActorsEnd()
```

[Разбор связанной реализации](symbols-0227.md#sym-226993)

Комментарий исходника

```
Called when duplication process is ended in the level.
```

<a id="sym-227087"></a>

## UColorCorrectRegionsSubsystem::AssignStencilIdsToPerActorCC

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSubsystem.h, строка 67 · prototype

```
void UColorCorrectRegionsSubsystem::AssignStencilIdsToPerActorCC(AColorCorrectRegion * Region,bool bIgnoreUserNotificaion=false,bool bSoftAssign=false)
```

[Разбор связанной реализации](symbols-0227.md#sym-226994)

Комментарий исходника

```
Handles Stencil Ids for the selected CCR and corresponding actor.
```

<a id="sym-227088"></a>

## UColorCorrectRegionsSubsystem::ClearStencilIdsToPerActorCC

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSubsystem.h, строка 70 · prototype

```
void UColorCorrectRegionsSubsystem::ClearStencilIdsToPerActorCC(AColorCorrectRegion * Region)
```

[Разбор связанной реализации](symbols-0227.md#sym-226995)

Комментарий исходника

```
Handles removal of Stencil Ids for the selected CCR.
```

<a id="sym-227089"></a>

## UColorCorrectRegionsSubsystem::CheckAssignedActorsValidity

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSubsystem.h, строка 73 · prototype

```
void UColorCorrectRegionsSubsystem::CheckAssignedActorsValidity(AColorCorrectRegion * Region)
```

[Разбор связанной реализации](symbols-0227.md#sym-226996)

Комментарий исходника

```
Handles cases when stencil Id has been changed from outside by the user manually.
```

<a id="sym-227090"></a>

## UColorCorrectRegionsSubsystem::NotifyPerActorCCChanged

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSubsystem.h, строка 80 · prototype

```
void UColorCorrectRegionsSubsystem::NotifyPerActorCCChanged(AColorCorrectRegion * Region)
```

[Разбор связанной реализации](symbols-0227.md#sym-226997)

Комментарий исходника

```
Notifies connected multi-user clients that per-actor CC stencil assignment changed for
the given region. Called after local stencil operations complete. No-op when no Concert
session is active or in non-editor builds.
```

<a id="sym-227091"></a>

## UColorCorrectRegionsSubsystem::RefreshRegions

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSubsystem.h, строка 85 · prototype

```
void UColorCorrectRegionsSubsystem::RefreshRegions()
```

[Разбор связанной реализации](symbols-0227.md#sym-226998)

Комментарий исходника

```
Repopulates array of region actors.
```

<a id="sym-227092"></a>

## UColorCorrectRegionsSubsystem::TransferStates

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsSubsystem.h, строка 91 · prototype

```
void UColorCorrectRegionsSubsystem::TransferStates()
```

[Разбор связанной реализации](symbols-0227.md#sym-226988)

Комментарий исходника

```
Copy states required for rendering to be consumed by Scene view extension to render all active 
CCRs and CCWs.
```

<a id="sym-227093"></a>

## ENUM_RANGE_BY_COUNT

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectWindow.cpp, строка 15 · function

```
ENUM_RANGE_BY_COUNT(EColorCorrectWindowType,EColorCorrectWindowType::MAX)
```

Границы Ctags · строки 15–55

```
21 Записывает в PositionalParams.DistanceFromCenter значение 300.f
22 Записывает в PositionalParams.Longitude значение 0.f
23 Записывает в PositionalParams.Latitude значение 30.f
24 Записывает в PositionalParams.Spin значение 0.f
25 Записывает в PositionalParams.Pitch значение 0.f
26 Записывает в PositionalParams.Yaw значение 0.5
27 Записывает в PositionalParams.RadialOffset значение -0.5f
28 Записывает в PositionalParams.Scale значение FVector2D(1.f)
30 Объявляет — UMaterial* Material = LoadObject<UMaterial>(NULL, TEXT("/ColorCorrectRegions/Materials/M_ColorCorrectRegionTransparentPreview.M_ColorCorrectRegionTransparentPreview"), NULL, LOAD_None, NULL);
31 Объявляет — const TArray<UStaticMesh*> StaticMeshes = { Cast<UStaticMesh>(StaticLoadObject(UStaticMesh::StaticClass(), NULL, TEXT("/Engine/BasicShapes/Plane"))), Cast<UStaticMesh>(StaticLoadObject(UStaticMesh::StaticClass(), NULL, TEXT("/Engine/BasicShapes/Cylinder"))) };
36 Перебор — for (EColorCorrectWindowType CCWType : TEnumRange<EColorCorrectWindowType>())
38   Объявляет — UStaticMeshComponent* MeshComponent = CreateDefaultSubobject<UStaticMeshComponent>(*UEnum::GetValueAsString(CCWType));
39   Вызывает MeshComponents.Add(MeshComponent)
40   Вызывает MeshComponent->SetupAttachment(RootComponent)
41   Вызывает MeshComponent->SetStaticMesh(StaticMeshes[static_cast<uint8>(CCWType)])
42   Вызывает MeshComponent->SetWorldScale3D(FVector(1., 1., 0.001))
43   Вызывает MeshComponent->SetMaterial(0, Material)
44   Вызывает MeshComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
45   Вызывает MeshComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
46   Записывает в MeshComponent->CastShadow значение false
47   Вызывает MeshComponent->SetHiddenInGame(true)
50 Вызывает ChangeShapeVisibilityForActorType()
52 Ветка препроцессора — #if WITH_METADATA
53   Вызывает CreateIcon()
```

<a id="sym-227094"></a>

## AColorCorrectionWindow::~AColorCorrectionWindow

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectWindow.cpp, строка 57 · function

```
AColorCorrectionWindow::~AColorCorrectionWindow()
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-227095"></a>

## AColorCorrectionWindow::PostEditChangeProperty

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectWindow.cpp, строка 62 · function

```
void AColorCorrectionWindow::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 62–72

```
64 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
66 Если (PropertyName == GET_MEMBER_NAME_CHECKED(AColorCorrectionWindow, WindowType))
68   Вызывает ChangeShapeVisibilityForActorType()
71 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-227096"></a>

## AColorCorrectionWindow::PostEditMove

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectWindow.cpp, строка 74 · function

```
void AColorCorrectionWindow::PostEditMove(bool bFinished)
```

Передаёт управление Super::PostEditMove с аргументами bFinished. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает Super::PostEditMove(bFinished)
```

<a id="sym-227097"></a>

## AColorCorrectionWindow::GetCustomIconName

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectWindow.cpp, строка 79 · function

```
FName AColorCorrectionWindow::GetCustomIconName() const
```

Возвращает результат TEXT с аргументами "CCW.OutlinerThumbnail". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает TEXT("CCW.OutlinerThumbnail")
```

<a id="sym-227098"></a>

## AColorCorrectionWindow::CreateIcon

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectWindow.cpp, строка 88 · function

```
void AColorCorrectionWindow::CreateIcon()
```

AST · строки 88–128

```
91 Если (GIsEditor && !IsRunningCommandlet())
95   Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> SpriteTextureObject; FName ID_ColorCorrectRegion; FText NAME_ColorCorrectRegion; FConstructorStatics() : SpriteTextureObject(TEXT("/ColorCorrectRegions/Icons/S_ColorCorrectWindowIcon")) , ID_ColorCorrectRegion(TEXT("Color Correct Window")) , NAME_ColorCorrectRegion(NSLOCTEXT("SpriteCategory", "ColorCorrectWindow", "Color Correct Window")) { } }
109   Объявляет — static FConstructorStatics ConstructorStatics;
111   Записывает в SpriteComponent значение CreateEditorOnlyDefaultSubobject<UBillboardComponent>(TEXT("Color Correct Window Icon"))
113   Если (SpriteComponent)
115     Записывает в SpriteComponent->Sprite значение ConstructorStatics.SpriteTextureObject.Get()
116     Записывает в SpriteComponent->SpriteInfo.Category значение ConstructorStatics.ID_ColorCorrectRegion
117     Записывает в SpriteComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_ColorCorrectRegion
118     Вызывает SpriteComponent->SetIsVisualizationComponent(true)
119     Вызывает SpriteComponent->SetRelativeLocationAndRotation(FVector::ZeroVector, FRotator::ZeroRotator)
120     Вызывает SpriteComponent->SetMobility(EComponentMobility::Movable)
121     Записывает в SpriteComponent->bHiddenInGame значение true
122     Записывает в SpriteComponent->bIsScreenSizeScaled значение true
124     Вызывает SpriteComponent->AttachToComponent(RootComponent, FAttachmentTransformRules::KeepRelativeTransform)
```

<a id="sym-227099"></a>

## AColorCorrectionWindow::CreateIcon::FConstructorStatics::FConstructorStatics

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectWindow.cpp, строка 101 · function

```
AColorCorrectionWindow::CreateIcon::FConstructorStatics::FConstructorStatics()
```

AST · строки 101–106

```
102 Инициализирует — : SpriteTextureObject(TEXT("/ColorCorrectRegions/Icons/S_ColorCorrectWindowIcon")) , ID_ColorCorrectRegion(TEXT("Color Correct Window")) , NAME_ColorCorrectRegion(NSLOCTEXT("SpriteCategory", "ColorCorrectWindow", "Color Correct Window"))
105 Пустое тело функции.
```

<a id="sym-227100"></a>

## AColorCorrectionWindow::ChangeShapeVisibilityForActorType

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectWindow.cpp, строка 131 · function

```
void AColorCorrectionWindow::ChangeShapeVisibilityForActorType()
```

AST · строки 131–134

```
133 Вызывает ChangeShapeVisibilityForActorTypeInternal<EColorCorrectWindowType>(WindowType)
```

<a id="sym-227101"></a>

## AColorCorrectionWindow::FixMeshComponentReferences

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectWindow.cpp, строка 137 · function

```
void AColorCorrectionWindow::FixMeshComponentReferences()
```

AST · строки 137–140

```
139 Вызывает FixMeshComponentReferencesInternal<EColorCorrectWindowType>(WindowType)
```

<a id="sym-227102"></a>

## ADEPRECATED_ColorCorrectWindow::ADEPRECATED_ColorCorrectWindow

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectWindow.cpp, строка 143 · function

```
ADEPRECATED_ColorCorrectWindow::ADEPRECATED_ColorCorrectWindow(const FObjectInitializer & ObjectInitializer)
```

AST · строки 143–147

```
144 Инициализирует — : Super(ObjectInitializer)
145 Пустое тело функции.
```

<a id="sym-227103"></a>

## FCCRMultiUserManager::FCCRMultiUserManager

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/MultiUser/ColorCorrectRegionsMultiUserManager.cpp, строка 21 · function

```
FCCRMultiUserManager::FCCRMultiUserManager(UColorCorrectRegionsSubsystem * InSubsystem)
```

AST · строки 21–48

```
22 Инициализирует — : WeakSubsystem(InSubsystem)
24 Объявляет — IConcertSyncClientModule* ConcertModule = FModuleManager::GetModulePtr<IConcertSyncClientModule>("ConcertSyncClient");
25 Если (!ConcertModule)
27   Завершает вызов без значения
30 Объявляет — TSharedPtr<IConcertSyncClient> ConcertSyncClient = ConcertModule->GetClient(TEXT("MultiUser"));
31 Если (!ConcertSyncClient)
33   Завершает вызов без значения
36 Объявляет — IConcertClientRef Client = ConcertSyncClient->GetConcertClient();
37 Записывает в ConcertClient значение Client
38 Записывает в SessionStartupHandle значение Client->OnSessionStartup().AddRaw(this, &FCCRMultiUserManager::OnSessionStartup)
39 Записывает в SessionShutdownHandle значение Client->OnSessionShutdown().AddRaw(this, &FCCRMultiUserManager::OnSessionShutdown)
40 Записывает в SessionConnectionChangedHandle значение Client->OnSessionConnectionChanged().AddRaw(this, &FCCRMultiUserManager::OnSessionConnectionChanged)
44 Если (TSharedPtr<IConcertClientSession> CurrentSession = Client->GetCurrentSession())
46   Вызывает OnSessionStartup(CurrentSession.ToSharedRef())
```

<a id="sym-227104"></a>

## FCCRMultiUserManager::~FCCRMultiUserManager

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/MultiUser/ColorCorrectRegionsMultiUserManager.cpp, строка 50 · function

```
FCCRMultiUserManager::~FCCRMultiUserManager()
```

AST · строки 50–63

```
52 Если (TSharedPtr<IConcertClient> Client = ConcertClient.Pin())
54   Вызывает Client->OnSessionStartup().Remove(SessionStartupHandle)
55   Вызывает Client->OnSessionShutdown().Remove(SessionShutdownHandle)
56   Вызывает Client->OnSessionConnectionChanged().Remove(SessionConnectionChangedHandle)
59 Если (TSharedPtr<IConcertClientSession> Session = WeakSession.Pin())
61   Вызывает Session->UnregisterCustomEventHandler<FConcertCCRPerActorAssignmentEvent>(this)
```

<a id="sym-227105"></a>

## FCCRMultiUserManager::OnSessionStartup

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/MultiUser/ColorCorrectRegionsMultiUserManager.cpp, строка 65 · function

```
void FCCRMultiUserManager::OnSessionStartup(TSharedRef<IConcertClientSession> Session)
```

AST · строки 65–74

```
67 Если (TSharedPtr<IConcertClientSession> PreviousSession = WeakSession.Pin())
69   Вызывает PreviousSession->UnregisterCustomEventHandler<FConcertCCRPerActorAssignmentEvent>(this)
71 Записывает в WeakSession значение Session
72 Вызывает Session->RegisterCustomEventHandler<FConcertCCRPerActorAssignmentEvent>( this, &FCCRMultiUserManager::HandlePerActorAssignmentEvent)
```

<a id="sym-227106"></a>

## FCCRMultiUserManager::OnSessionShutdown

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/MultiUser/ColorCorrectRegionsMultiUserManager.cpp, строка 76 · function

```
void FCCRMultiUserManager::OnSessionShutdown(TSharedRef<IConcertClientSession> Session)
```

AST · строки 76–80

```
78 Вызывает Session->UnregisterCustomEventHandler<FConcertCCRPerActorAssignmentEvent>(this)
79 Вызывает WeakSession.Reset()
```

<a id="sym-227107"></a>

## FCCRMultiUserManager::OnSessionConnectionChanged

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/MultiUser/ColorCorrectRegionsMultiUserManager.cpp, строка 82 · function

```
void FCCRMultiUserManager::OnSessionConnectionChanged(IConcertClientSession & Session,EConcertConnectionStatus ConnectionStatus)
```

AST · строки 82–101

```
84 Если (ConnectionStatus == EConcertConnectionStatus::Connected)
86   Если (TSharedPtr<IConcertClient> Client = ConcertClient.Pin())
88     Если (TSharedPtr<IConcertClientSession> CurrentSession = Client->GetCurrentSession())
92       Вызывает OnSessionStartup(CurrentSession.ToSharedRef())
96 Иначе
96   Если (ConnectionStatus == EConcertConnectionStatus::Disconnecting)
98     Вызывает Session.UnregisterCustomEventHandler<FConcertCCRPerActorAssignmentEvent>(this)
99     Вызывает WeakSession.Reset()
```

<a id="sym-227108"></a>

## FCCRMultiUserManager::SendPerActorAssignmentEvent

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/MultiUser/ColorCorrectRegionsMultiUserManager.cpp, строка 103 · function

```
void FCCRMultiUserManager::SendPerActorAssignmentEvent(AColorCorrectRegion * Region)
```

AST · строки 103–122

```
105 Объявляет — TSharedPtr<IConcertClientSession> Session = WeakSession.Pin();
106 Если (!Session || !Region)
108   Завершает вызов без значения
111 Объявляет — FConcertCCRPerActorAssignmentEvent Event;
112 Записывает в Event.CCRActorPath значение FSoftObjectPath(Region)
116 Перебор — for (const TSoftObjectPtr<AActor>& Actor : Region->AffectedActors)
118   Вызывает Event.AffectedActors.Add(Actor.ToSoftObjectPath())
121 Вызывает Session->SendCustomEvent(Event, Session->GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-227109"></a>

## FCCRMultiUserManager::HandlePerActorAssignmentEvent

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/MultiUser/ColorCorrectRegionsMultiUserManager.cpp, строка 124 · function

```
void FCCRMultiUserManager::HandlePerActorAssignmentEvent(const FConcertSessionContext & Context,const FConcertCCRPerActorAssignmentEvent & Event)
```

AST · строки 124–164

```
129 Объявляет — TSharedPtr<IConcertClientSession> Session = WeakSession.Pin();
130 Если (!Session || Context.SourceEndpointId == Session->GetSessionClientEndpointId())
132   Завершает вызов без значения
135 Объявляет — UColorCorrectRegionsSubsystem* Subsystem = WeakSubsystem.Get();
136 Если (!Subsystem)
138   Завершает вызов без значения
141 Объявляет — UWorld* World = Subsystem->GetWorld();
142 Если (!World)
144   Завершает вызов без значения
147 Объявляет — AColorCorrectRegion* Region = Cast<AColorCorrectRegion>(Event.CCRActorPath.ResolveObject());
148 Если (!Region || Region->GetWorld() != World)
150   Завершает вызов без значения
155 Вызывает Region->AffectedActors.Empty()
156 Перебор — for (const FSoftObjectPath& Path : Event.AffectedActors)
158   Вызывает Region->AffectedActors.Add(TSoftObjectPtr<AActor>(Path))
162 Вызывает Subsystem->ClearStencilIdsToPerActorCC(Region)
163 Вызывает Subsystem->AssignStencilIdsToPerActorCC(Region, /*bIgnoreUserNotification=*/true)
```

<a id="sym-227110"></a>

## FCCRMultiUserManager::FCCRMultiUserManager

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/MultiUser/ColorCorrectRegionsMultiUserManager.h, строка 32 · prototype

```
FCCRMultiUserManager::FCCRMultiUserManager(UColorCorrectRegionsSubsystem * InSubsystem)
```

[Разбор связанной реализации](symbols-0228.md#sym-227103)

<a id="sym-227111"></a>

## FCCRMultiUserManager::~FCCRMultiUserManager

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/MultiUser/ColorCorrectRegionsMultiUserManager.h, строка 33 · prototype

```
FCCRMultiUserManager::~FCCRMultiUserManager()
```

[Разбор связанной реализации](symbols-0228.md#sym-227104)

<a id="sym-227112"></a>

## FCCRMultiUserManager::SendPerActorAssignmentEvent

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/MultiUser/ColorCorrectRegionsMultiUserManager.h, строка 40 · prototype

```
void FCCRMultiUserManager::SendPerActorAssignmentEvent(AColorCorrectRegion * Region)
```

[Разбор связанной реализации](symbols-0228.md#sym-227108)

Комментарий исходника

```
Sends a Concert custom event to all connected clients indicating that per-actor CC
stencil assignment changed for the given region. Should be called after local stencil
assignment is complete. Does nothing when no Concert session is active.
```

<a id="sym-227113"></a>

## FCCRMultiUserManager::OnSessionStartup

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/MultiUser/ColorCorrectRegionsMultiUserManager.h, строка 43 · prototype

```
void FCCRMultiUserManager::OnSessionStartup(TSharedRef<IConcertClientSession> Session)
```

[Разбор связанной реализации](symbols-0228.md#sym-227105)

<a id="sym-227114"></a>

## FCCRMultiUserManager::OnSessionShutdown

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/MultiUser/ColorCorrectRegionsMultiUserManager.h, строка 44 · prototype

```
void FCCRMultiUserManager::OnSessionShutdown(TSharedRef<IConcertClientSession> Session)
```

[Разбор связанной реализации](symbols-0228.md#sym-227106)

<a id="sym-227115"></a>

## FCCRMultiUserManager::OnSessionConnectionChanged

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/MultiUser/ColorCorrectRegionsMultiUserManager.h, строка 45 · prototype

```
void FCCRMultiUserManager::OnSessionConnectionChanged(IConcertClientSession & Session,EConcertConnectionStatus ConnectionStatus)
```

[Разбор связанной реализации](symbols-0228.md#sym-227107)

<a id="sym-227116"></a>

## FCCRMultiUserManager::HandlePerActorAssignmentEvent

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/MultiUser/ColorCorrectRegionsMultiUserManager.h, строка 48 · prototype

```
void FCCRMultiUserManager::HandlePerActorAssignmentEvent(const FConcertSessionContext & Context,const FConcertCCRPerActorAssignmentEvent & Event)
```

[Разбор связанной реализации](symbols-0228.md#sym-227109)

Комментарий исходника

```
Called when a remote client sends a FConcertCCRPerActorAssignmentEvent.
```

<a id="sym-227117"></a>

## AColorCorrectRegion::PostEditChangeProperty

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 212 · prototype

```
void AColorCorrectRegion::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0227.md#sym-226948)

Комментарий исходника

```
Called when any of the properties are changed.
```

<a id="sym-227118"></a>

## AColorCorrectRegion::PostEditMove

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 213 · prototype

```
void AColorCorrectRegion::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-0227.md#sym-226949)

<a id="sym-227119"></a>

## AColorCorrectRegion::PostTransacted

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 214 · prototype

```
void AColorCorrectRegion::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0227.md#sym-226950)

<a id="sym-227120"></a>

## AColorCorrectRegion::ShouldTickIfViewportsOnly

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 222 · prototype

```
bool AColorCorrectRegion::ShouldTickIfViewportsOnly() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226942)

<a id="sym-227121"></a>

## AColorCorrectRegion::GetCCProxy_RenderThread

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 230 · function

```
FColorCorrectRenderProxyPtr AColorCorrectRegion::GetCCProxy_RenderThread()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 230–230

```
230 Возвращает nullptr
```

<a id="sym-227122"></a>

## AColorCorrectRegion::TransferState

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 236 · function

```
void AColorCorrectRegion::TransferState()
```

Границы Ctags · строки 236–236

```
236 Пустое тело функции.
```

<a id="sym-227123"></a>

## AColorCorrectRegion::ChangeShapeVisibilityForActorType

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 245 · function

```
void AColorCorrectRegion::ChangeShapeVisibilityForActorType()
```

Границы Ctags · строки 245–245

```
245 Пустое тело функции.
```

<a id="sym-227124"></a>

## AColorCorrectRegion::ChangeShapeVisibilityForActorTypeInternal

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 249 · function

```
void AColorCorrectRegion::ChangeShapeVisibilityForActorTypeInternal(TCCActorType InDesiredType)
```

AST с фрагментами · строки 249–281

```
251 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
258 Перебор — for (TCCActorType CCActorType : TEnumRange<TCCActorType>())
260   Объявляет — uint8 TypeIndex = static_cast<uint8>(CCActorType);
262   Если (!IsValid(MeshComponents[TypeIndex]))
264     Ветка препроцессора — #if WITH_EDITOR
265       Вызывает FixMeshComponentReferencesInternal<TCCActorType>(InDesiredType)
266       Ветка препроцессора — #else
267         Вызывает ensure(IsValid(MeshComponents[TypeIndex]))
269     Завершает вызов без значения
272   Если (CCActorType == InDesiredType)
274     Вызывает MeshComponents[TypeIndex]->SetVisibility(true, true)
276   Иначе
278     Вызывает MeshComponents[TypeIndex]->SetVisibility(false, true)
```

<a id="sym-227125"></a>

## AColorCorrectRegion::FixMeshComponentReferences

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 286 · function

```
void AColorCorrectRegion::FixMeshComponentReferences()
```

Границы Ctags · строки 286–286

```
286 Пустое тело функции.
```

<a id="sym-227126"></a>

## AColorCorrectRegion::FixMeshComponentReferencesInternal

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 289 · function

```
void AColorCorrectRegion::FixMeshComponentReferencesInternal(TCCActorType InDesiredType)
```

AST · строки 289–315

```
291 Если (!RootComponent)
293   Завершает вызов без значения
296 Объявляет — TArray<USceneComponent*> ChildComponents;
297 Вызывает RootComponent->GetChildrenComponents(false, ChildComponents)
298 Вызывает MeshComponents.Empty()
299 Перебор — for (TCCActorType CCActorType : TEnumRange<TCCActorType>())
301   Объявляет — const FString ShapeNameString = UEnum::GetValueAsString(CCActorType);
302   Перебор — for (USceneComponent* ChildComponent : ChildComponents)
304     Объявляет — TObjectPtr<UStaticMeshComponent> ChildMeshComponent = Cast<UStaticMeshComponent>(ChildComponent);
305     Если (ChildMeshComponent && ChildComponent->GetName() == ShapeNameString)
307       Вызывает MeshComponents.Add(ChildMeshComponent)
308       Выходит из ближайшего цикла или switch — break;
314 Вызывает ChangeShapeVisibilityForActorTypeInternal<TCCActorType>(InDesiredType)
```

<a id="sym-227127"></a>

## AColorCorrectRegion::HandleAffectedActorsPropertyChange

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 324 · prototype

```
void AColorCorrectRegion::HandleAffectedActorsPropertyChange(uint32 ActorListChangeType)
```

[Разбор связанной реализации](symbols-0227.md#sym-226944)

Комментарий исходника

```
AffectedActors property change could potentially invoke a Dialog Window, which should be displayed on Game Thread.
ActorListChangeType represents EPropertyChangeType
```

<a id="sym-227128"></a>

## AColorCorrectRegion::OnSequencerTimeChanged

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 328 · prototype

```
void AColorCorrectRegion::OnSequencerTimeChanged(TWeakPtr<class ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0227.md#sym-226943)

Комментарий исходника

```
Called when a sequencer has its time changed.
```

<a id="sym-227129"></a>

## AColorCorrectRegion::SetLongitude

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 335 · prototype

```
void AColorCorrectRegion::SetLongitude(double InValue)
```

[Разбор связанной реализации](symbols-0227.md#sym-226951)

Комментарий исходника

```
~Begin IDisplayClusterStageActor interface
```

<a id="sym-227130"></a>

## AColorCorrectRegion::GetLongitude

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 337 · prototype

```
double AColorCorrectRegion::GetLongitude() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226952)

<a id="sym-227131"></a>

## AColorCorrectRegion::SetLatitude

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 340 · prototype

```
void AColorCorrectRegion::SetLatitude(double InValue)
```

[Разбор связанной реализации](symbols-0227.md#sym-226953)

<a id="sym-227132"></a>

## AColorCorrectRegion::GetLatitude

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 342 · prototype

```
double AColorCorrectRegion::GetLatitude() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226954)

<a id="sym-227133"></a>

## AColorCorrectRegion::SetDistanceFromCenter

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 345 · prototype

```
void AColorCorrectRegion::SetDistanceFromCenter(double InValue)
```

[Разбор связанной реализации](symbols-0227.md#sym-226955)

<a id="sym-227134"></a>

## AColorCorrectRegion::GetDistanceFromCenter

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 347 · prototype

```
double AColorCorrectRegion::GetDistanceFromCenter() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226956)

<a id="sym-227135"></a>

## AColorCorrectRegion::SetSpin

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 350 · prototype

```
void AColorCorrectRegion::SetSpin(double InValue)
```

[Разбор связанной реализации](symbols-0227.md#sym-226957)

<a id="sym-227136"></a>

## AColorCorrectRegion::GetSpin

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 352 · prototype

```
double AColorCorrectRegion::GetSpin() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226958)

<a id="sym-227137"></a>

## AColorCorrectRegion::SetPitch

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 355 · prototype

```
void AColorCorrectRegion::SetPitch(double InValue)
```

[Разбор связанной реализации](symbols-0227.md#sym-226959)

<a id="sym-227138"></a>

## AColorCorrectRegion::GetPitch

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 357 · prototype

```
double AColorCorrectRegion::GetPitch() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226960)

<a id="sym-227139"></a>

## AColorCorrectRegion::SetYaw

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 360 · prototype

```
void AColorCorrectRegion::SetYaw(double InValue)
```

[Разбор связанной реализации](symbols-0227.md#sym-226961)

<a id="sym-227140"></a>

## AColorCorrectRegion::GetYaw

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 362 · prototype

```
double AColorCorrectRegion::GetYaw() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226962)

<a id="sym-227141"></a>

## AColorCorrectRegion::SetRadialOffset

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 365 · prototype

```
void AColorCorrectRegion::SetRadialOffset(double InValue)
```

[Разбор связанной реализации](symbols-0227.md#sym-226963)

<a id="sym-227142"></a>

## AColorCorrectRegion::GetRadialOffset

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 367 · prototype

```
double AColorCorrectRegion::GetRadialOffset() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226964)

<a id="sym-227143"></a>

## AColorCorrectRegion::SetScale

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 370 · prototype

```
void AColorCorrectRegion::SetScale(const FVector2D & InScale)
```

[Разбор связанной реализации](symbols-0227.md#sym-226965)

<a id="sym-227144"></a>

## AColorCorrectRegion::GetScale

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 372 · prototype

```
FVector2D AColorCorrectRegion::GetScale() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226966)

<a id="sym-227145"></a>

## AColorCorrectRegion::SetOrigin

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 375 · prototype

```
void AColorCorrectRegion::SetOrigin(const FTransform & InOrigin)
```

[Разбор связанной реализации](symbols-0227.md#sym-226967)

<a id="sym-227146"></a>

## AColorCorrectRegion::GetOrigin

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 377 · prototype

```
FTransform AColorCorrectRegion::GetOrigin() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226968)

<a id="sym-227147"></a>

## AColorCorrectRegion::SetPositionalParams

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 380 · prototype

```
void AColorCorrectRegion::SetPositionalParams(const FDisplayClusterPositionalParams & InParams)
```

[Разбор связанной реализации](symbols-0227.md#sym-226969)

<a id="sym-227148"></a>

## AColorCorrectRegion::GetPositionalParams

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 382 · prototype

```
FDisplayClusterPositionalParams AColorCorrectRegion::GetPositionalParams() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226970)

<a id="sym-227149"></a>

## AColorCorrectRegion::GetPositionalProperties

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 384 · prototype

```
void AColorCorrectRegion::GetPositionalProperties(FPositionalPropertyArray & OutPropertyPairs) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226971)

<a id="sym-227150"></a>

## AColorCorrectRegion::GetPositionalPropertiesMemberName

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 385 · prototype

```
FName AColorCorrectRegion::GetPositionalPropertiesMemberName() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226972)

<a id="sym-227151"></a>

## AColorCorrectionRegion::PostEditChangeProperty

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 415 · prototype

```
void AColorCorrectionRegion::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0227.md#sym-226975)

Комментарий исходника

```
Called when any of the properties are changed.
```

<a id="sym-227152"></a>

## AColorCorrectionRegion::GetCustomIconName

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 416 · prototype

```
FName AColorCorrectionRegion::GetCustomIconName() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226976)

<a id="sym-227153"></a>

## AColorCorrectionRegion::FixMeshComponentReferences

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 419 · prototype

```
void AColorCorrectionRegion::FixMeshComponentReferences()
```

[Разбор связанной реализации](symbols-0227.md#sym-226977)

<a id="sym-227154"></a>

## AColorCorrectionRegion::ChangeShapeVisibilityForActorType

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 423 · prototype

```
void AColorCorrectionRegion::ChangeShapeVisibilityForActorType()
```

[Разбор связанной реализации](symbols-0227.md#sym-226974)

<a id="sym-227155"></a>

## AColorCorrectionRegion::CreateIcon

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegion.h, строка 428 · prototype

```
void AColorCorrectionRegion::CreateIcon()
```

[Разбор связанной реализации](symbols-0227.md#sym-226945)

Комментарий исходника

```
Creates an icon for CCR/CCW to be clicked on in Editor.
```

<a id="sym-227156"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegionsModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(ColorCorrectRegions,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-227157"></a>

## FColorCorrectRegionsModule::StartupModule

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegionsModule.h, строка 15 · prototype

```
void FColorCorrectRegionsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0227.md#sym-226999)

Комментарий исходника

```
IModuleInterface implementation start
```

<a id="sym-227158"></a>

## FColorCorrectRegionsModule::ShutdownModule

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegionsModule.h, строка 16 · prototype

```
void FColorCorrectRegionsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0227.md#sym-227000)

<a id="sym-227159"></a>

## FColorCorrectRegionsModule::RegisterOutlinerFilters

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectRegionsModule.h, строка 20 · prototype

```
void FColorCorrectRegionsModule::RegisterOutlinerFilters()
```

[Разбор связанной реализации](symbols-0228.md#sym-227001)

<a id="sym-227160"></a>

## AColorCorrectionWindow::PostEditChangeProperty

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectWindow.h, строка 35 · prototype

```
void AColorCorrectionWindow::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0228.md#sym-227095)

Комментарий исходника

```
Called when any of the properties are changed.
```

<a id="sym-227161"></a>

## AColorCorrectionWindow::PostEditMove

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectWindow.h, строка 36 · prototype

```
void AColorCorrectionWindow::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-0228.md#sym-227096)

<a id="sym-227162"></a>

## AColorCorrectionWindow::GetCustomIconName

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectWindow.h, строка 37 · prototype

```
FName AColorCorrectionWindow::GetCustomIconName() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227097)

<a id="sym-227163"></a>

## AColorCorrectionWindow::FixMeshComponentReferences

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectWindow.h, строка 40 · prototype

```
void AColorCorrectionWindow::FixMeshComponentReferences()
```

[Разбор связанной реализации](symbols-0228.md#sym-227101)

<a id="sym-227164"></a>

## AColorCorrectionWindow::ChangeShapeVisibilityForActorType

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectWindow.h, строка 44 · prototype

```
void AColorCorrectionWindow::ChangeShapeVisibilityForActorType()
```

[Разбор связанной реализации](symbols-0228.md#sym-227100)

<a id="sym-227165"></a>

## AColorCorrectionWindow::CreateIcon

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Public/ColorCorrectWindow.h, строка 48 · prototype

```
void AColorCorrectionWindow::CreateIcon()
```

[Разбор связанной реализации](symbols-0228.md#sym-227098)

<a id="sym-227166"></a>

## FColorCorrectWindowDetails::MakeInstance

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectRegionCustomization.cpp, строка 16 · function

```
TSharedRef<IDetailCustomization> FColorCorrectWindowDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FColorCorrectWindowDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает MakeShareable(new FColorCorrectWindowDetails)
```

<a id="sym-227167"></a>

## FColorCorrectWindowDetails::CustomizeDetails

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectRegionCustomization.cpp, строка 21 · function

```
void FColorCorrectWindowDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 21–116

```
24 Объявляет — const FText PerActorCCCategoryName = LOCTEXT("PerActorCCCategory", "Per-Actor CC");
25 Объявляет — IDetailCategoryBuilder& PerActorCCCategory = DetailBuilder.EditCategory("Per Actor CC", PerActorCCCategoryName);
26 Вызывает PerActorCCCategory.SetDisplayName(PerActorCCCategoryName)
29 Объявляет — const bool bHasCCWs = DetailBuilder.GetSelectedObjects().ContainsByPredicate([](const TWeakObjectPtr<UObject>& SelectedObject) { return SelectedObject.IsValid() && SelectedObject->IsA<AColorCorrectionWindow>(); });
34 Если (bHasCCWs)
36   Объявляет — TSharedRef<IPropertyHandle> PriorityProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(AColorCorrectRegion, Priority));
37   Вызывает DetailBuilder.HideProperty(PriorityProperty)
39   Объявляет — TSharedRef<IPropertyHandle> TypeProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(AColorCorrectRegion, Type));
40   Вызывает DetailBuilder.HideProperty(TypeProperty)
44 Объявляет — IDetailCategoryBuilder& ColorGradingCategory = DetailBuilder.EditCategory("Color Grading", LOCTEXT("ColorGradingCategory", "Color Grading"));
45 Операция — ColorGradingCategory.AddCustomRow(LOCTEXT("OpenColorGrading", "Open Color Grading")) .RowTag("OpenColorGrading") [ ColorGradingEditorUtil::MakeColorGradingLaunchButton() ]
52 Вызывает ColorGradingCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(AColorCorrectRegion, Enabled)))
56 Объявляет — IDetailGroup& TemperatureGroup = ColorGradingCategory.AddGroup("Temperature", LOCTEXT("ColorGradingTemperatureGroup", "Temperature"));
58 Объявляет — const TArray<FName> TemperaturePropertyNames = { GET_MEMBER_NAME_CHECKED(AColorCorrectionRegion, TemperatureType), GET_MEMBER_NAME_CHECKED(AColorCorrectionRegion, Temperature), GET_MEMBER_NAME_CHECKED(AColorCorrectionRegion, Tint) };
64 Перебор — for (const FName& PropertyName : TemperaturePropertyNames)
66   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = DetailBuilder.GetProperty(PropertyName);
67   Вызывает TemperatureGroup.AddPropertyRow(ChildHandle.ToSharedRef())
72 Вызывает DetailBuilder.SortCategories([&](const TMap<FName, IDetailCategoryBuilder*>& CategoryMap) { for (const TPair<FName, IDetailCategoryBuilder*>& Pair : CategoryMap) { int32 SortOrder = Pair.Value->GetSortOrder(); const FName CategoryName = Pair.Key; const IDetailCategoryBuilder* Category = Pair.Value; if (CategoryName == "TransformCommon") { SortOrder = 0; } else if (CategoryName == "Region") { SortOrder = 1; } else if (Pair.Value == &ColorGradingCategory) { SortOrder = 2; } else if (Pair.Value == &PerActorCCCategory) { SortOrder = 3; } else if (CategoryName == "Orientation") { SortOrder = 4; } else { const int32 ValueSortOrder = Pair.Value->GetSortOrder(); if (ValueSortOrder >= SortOrder && ValueSortOrder < SortOrder + 10) { SortOrder += 10; } else { continue; } } Pair.Value->SetSortOrder(SortOrder); } })
```

<a id="sym-227168"></a>

## FColorCorrectWindowDetails::CustomizeDetails::__anonf76981910102

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectRegionCustomization.cpp, строка 30 · function

```
FColorCorrectWindowDetails::CustomizeDetails::__anonf76981910102(const TWeakObjectPtr<UObject>& SelectedObject)
```

Лямбда AST · строки 30–32

```
29 Захват лямбды — []
31 Возвращает SelectedObject.IsValid() && SelectedObject->IsA<AColorCorrectionWindow>()
```

<a id="sym-227169"></a>

## FColorCorrectWindowDetails::CustomizeDetails::__anonf76981910202

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectRegionCustomization.cpp, строка 73 · function

```
FColorCorrectWindowDetails::CustomizeDetails::__anonf76981910202(const TMap<FName, IDetailCategoryBuilder*>& CategoryMap)
```

Лямбда AST · строки 73–115

```
72 Захват лямбды — [&]
74 Перебор — for (const TPair<FName, IDetailCategoryBuilder*>& Pair : CategoryMap)
76   Объявляет — int32 SortOrder = Pair.Value->GetSortOrder();
77   Объявляет — const FName CategoryName = Pair.Key;
78   Объявляет — const IDetailCategoryBuilder* Category = Pair.Value;
80   Если (CategoryName == "TransformCommon")
82     Записывает в SortOrder значение 0
84   Иначе
84     Если (CategoryName == "Region")
86       Записывает в SortOrder значение 1
88     Иначе
88       Если (Pair.Value == &ColorGradingCategory)
90         Записывает в SortOrder значение 2
92       Иначе
92         Если (Pair.Value == &PerActorCCCategory)
94           Записывает в SortOrder значение 3
96         Иначе
96           Если (CategoryName == "Orientation")
98             Записывает в SortOrder значение 4
100           Иначе
102             Объявляет — const int32 ValueSortOrder = Pair.Value->GetSortOrder();
103             Если (ValueSortOrder >= SortOrder && ValueSortOrder < SortOrder + 10)
105               Обновляет SortOrder операцией += с 10
107             Иначе
109               Переходит к следующей итерации — continue;
113   Вызывает Pair.Value->SetSortOrder(SortOrder)
```

<a id="sym-227170"></a>

## FColorCorrectWindowDetails::MakeInstance

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectRegionCustomization.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FColorCorrectWindowDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0228.md#sym-227166)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-227171"></a>

## FColorCorrectWindowDetails::CustomizeDetails

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectRegionCustomization.h, строка 19 · prototype

```
void FColorCorrectWindowDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0228.md#sym-227167)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-227172"></a>

## FColorCorrectRegionsEditorModule::StartupModule

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectRegionsEditorModule.cpp, строка 19 · function

```
void FColorCorrectRegionsEditorModule::StartupModule()
```

AST · строки 19–42

```
21 Вызывает FColorCorrectRegionsStyle::Initialize()
22 Вызывает IPlacementModeModule::Get().OnPlacementModeCategoryRefreshed().AddRaw(this, &FColorCorrectRegionsEditorModule::OnPlacementModeRefresh)
24 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
25 Вызывает PropertyModule.RegisterCustomClassLayout(AColorCorrectRegion::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FColorCorrectWindowDetails::MakeInstance))
27 Вызывает FColorGradingEditorDataModel::RegisterColorGradingDataModelGenerator<AColorCorrectRegion>( FGetDetailsDataModelGenerator::CreateStatic(&FColorGradingDataModelGenerator_ColorCorrectRegion::MakeInstance))
30 Вызывает FColorGradingMixerObjectFilterRegistry::RegisterActorClassToPlace(AColorCorrectionRegion::StaticClass())
31 Вызывает FColorGradingMixerObjectFilterRegistry::RegisterActorClassToPlace(AColorCorrectionWindow::StaticClass())
33 Вызывает FColorGradingMixerObjectFilterRegistry::RegisterObjectClassToFilter( AColorCorrectRegion::StaticClass(), FGetObjectHierarchyConfig::CreateStatic(&FColorGradingHierarchyConfig_ColorCorrectRegion::MakeInstance) )
38 Вызывает RegisterSectionMappings()
40 Записывает в ContextMenu значение MakeShared<FColorCorrectionActorContextMenu>()
41 Вызывает ContextMenu->RegisterContextMenuExtender()
```

<a id="sym-227173"></a>

## FColorCorrectRegionsEditorModule::RegisterSectionMappings

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectRegionsEditorModule.cpp, строка 44 · function

```
void FColorCorrectRegionsEditorModule::RegisterSectionMappings()
```

AST · строки 44–76

```
46 Объявляет — static const FName PropertyEditor("PropertyEditor");
47 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditor);
49 Объявляет — const TArray<FName> ClassNames = { AColorCorrectionRegion::StaticClass()->GetFName(), AColorCorrectionWindow::StaticClass()->GetFName() };
54 Перебор — for (const FName& ClassName : ClassNames)
57   Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(ClassName, "Color Grading", LOCTEXT("DetailsSectionColor Grading", "Color Grading"));
58   Вызывает Section->AddCategory("Color Grading")
62   Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(ClassName, "Orientation", LOCTEXT("DetailsSectionOrientation", "Orientation"));
63   Вызывает Section->AddCategory("Orientation")
67   Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(ClassName, "Per Actor CC", LOCTEXT("DetailsSectionPerActorCC", "Per Actor CC"));
68   Вызывает Section->AddCategory("Per Actor CC")
72   Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(ClassName, "Region", LOCTEXT("DetailsSectionRegion", "Region"));
73   Вызывает Section->AddCategory("Region")
```

<a id="sym-227174"></a>

## FColorCorrectRegionsEditorModule::OnPlacementModeRefresh

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectRegionsEditorModule.cpp, строка 78 · function

```
void FColorCorrectRegionsEditorModule::OnPlacementModeRefresh(FName CategoryName)
```

AST · строки 78–109

```
80 Объявляет — static FName VolumeName = FName(TEXT("Volumes"));
81 Объявляет — static FName AllClasses = FName(TEXT("AllClasses"));
83 Если (CategoryName == VolumeName || CategoryName == AllClasses)
85   Объявляет — IPlacementModeModule& PlacementModeModule = IPlacementModeModule::Get();
87   Объявляет — FPlaceableItem* CCRPlaceableItem = new FPlaceableItem( *AColorCorrectionRegion::StaticClass(), FAssetData(AColorCorrectionRegion::StaticClass(), true), FName("CCR.PlaceActorThumbnail"), FName("CCR.OutlinerThumbnail"), TOptional<FLinearColor>(), TOptional<int32>(), NSLOCTEXT("PlacementMode", "Color Correction Region", "Color Correction Region") );
97   Объявляет — FPlaceableItem* CCWPlaceableItem = new FPlaceableItem( *AColorCorrectionWindow::StaticClass(), FAssetData(AColorCorrectionWindow::StaticClass()), FName("CCW.PlaceActorThumbnail"), FName("CCW.OutlinerThumbnail"), TOptional<FLinearColor>(), TOptional<int32>(), NSLOCTEXT("PlacementMode", "Color Correction Window", "Color Correction Window"));
106   Вызывает PlacementModeModule.RegisterPlaceableItem(CategoryName, MakeShareable(CCWPlaceableItem))
107   Вызывает PlacementModeModule.RegisterPlaceableItem(CategoryName, MakeShareable(CCRPlaceableItem))
```

<a id="sym-227175"></a>

## FColorCorrectRegionsEditorModule::ShutdownModule

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectRegionsEditorModule.cpp, строка 111 · function

```
void FColorCorrectRegionsEditorModule::ShutdownModule()
```

AST · строки 111–115

```
113 Вызывает FColorCorrectRegionsStyle::Shutdown()
114 Вызывает ContextMenu->UnregisterContextMenuExtender()
```

<a id="sym-227176"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectRegionsEditorModule.cpp, строка 119 · prototype

```
IMPLEMENT_MODULE(FColorCorrectRegionsEditorModule,ColorCorrectRegionsEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-227177"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectRegionsEditorModule.cpp, строка 120 · prototype

```
DEFINE_LOG_CATEGORY(ColorCorrectRegionsEditorLogOutput)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-227178"></a>

## FColorCorrectRegionsStyle::Initialize

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectRegionsStyle.cpp, строка 11 · function

```
void FColorCorrectRegionsStyle::Initialize()
```

AST · строки 11–34

```
13 Если (CCRStyle.IsValid())
15   Завершает вызов без значения
18 Записывает в CCRStyle значение MakeShared<FSlateStyleSet>(FName("ColorCorrectRegionsStyle"))
20 Объявляет — FString CCR_IconPath = IPluginManager::Get().FindPlugin(TEXT("ColorCorrectRegions"))->GetBaseDir() + TEXT("/Resources/Template_CCR_64.svg");
21 Объявляет — FString CCW_IconPath = IPluginManager::Get().FindPlugin(TEXT("ColorCorrectRegions"))->GetBaseDir() + TEXT("/Resources/Template_CCW_64.svg");
23 Вызывает CCRStyle->Set("CCR.PlaceActorThumbnail", new FSlateVectorImageBrush(CCR_IconPath, FVector2D(40.0f, 40.0f)))
24 Вызывает CCRStyle->Set("CCW.PlaceActorThumbnail", new FSlateVectorImageBrush(CCW_IconPath, FVector2D(40.0f, 40.0f)))
26 Вызывает CCRStyle->Set("CCR.OutlinerThumbnail", new FSlateVectorImageBrush(CCR_IconPath, FVector2D(20.0f, 20.0f)))
27 Вызывает CCRStyle->Set("CCW.OutlinerThumbnail", new FSlateVectorImageBrush(CCW_IconPath, FVector2D(20.0f, 20.0f)))
28 Вызывает CCRStyle->Set("ClassIcon.ColorCorrectionWindow", new FSlateVectorImageBrush(CCW_IconPath, FVector2D(20.0f, 20.0f)))
29 Вызывает CCRStyle->Set("ClassIcon.ColorCorrectionRegion", new FSlateVectorImageBrush(CCR_IconPath, FVector2D(20.0f, 20.0f)))
30 Вызывает CCRStyle->Set("ClassThumbnail.ColorCorrectionWindow", new FSlateVectorImageBrush(CCW_IconPath, FVector2D(20.0f, 20.0f)))
31 Вызывает CCRStyle->Set("ClassThumbnail.ColorCorrectionRegion", new FSlateVectorImageBrush(CCR_IconPath, FVector2D(20.0f, 20.0f)))
33 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*CCRStyle.Get())
```

<a id="sym-227179"></a>

## FColorCorrectRegionsStyle::Shutdown

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectRegionsStyle.cpp, строка 36 · function

```
void FColorCorrectRegionsStyle::Shutdown()
```

AST · строки 36–44

```
38 Если (CCRStyle.IsValid())
40   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*CCRStyle.Get())
41   Вызывает ensure(CCRStyle.IsUnique())
42   Вызывает CCRStyle.Reset()
```

<a id="sym-227180"></a>

## __anonb8dd0f0d0111::FCCActorPickingMode::FCCActorPickingMode

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 44 · prototype

```
__anonb8dd0f0d0111::FCCActorPickingMode::FCCActorPickingMode(SSceneOutliner * InSceneOutliner,FOnSceneOutlinerItemPicked InOnCCActorPicked)
```

Реализация для этой записи пока не установлена.

<a id="sym-227181"></a>

## __anonb8dd0f0d0111::FCCActorPickingMode::~FCCActorPickingMode

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 45 · function

```
__anonb8dd0f0d0111::FCCActorPickingMode::~FCCActorPickingMode()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-227182"></a>

## __anonb8dd0f0d0111::FCCActorPickingMode::OnItemSelectionChanged

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 48 · prototype

```
void __anonb8dd0f0d0111::FCCActorPickingMode::OnItemSelectionChanged(FSceneOutlinerTreeItemPtr Item,ESelectInfo::Type SelectionType,const FSceneOutlinerItemSelection & Selection)
```

Комментарий исходника

```
Begin ISceneOutlinerMode Implementation
```

<a id="sym-227183"></a>

## __anonb8dd0f0d0111::FCCActorPickingMode::ShowViewButton

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 49 · function

```
bool __anonb8dd0f0d0111::FCCActorPickingMode::ShowViewButton() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-227184"></a>

## __anonb8dd0f0d0111::FCCActorPickingMode::ShouldShowFolders

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 50 · function

```
bool __anonb8dd0f0d0111::FCCActorPickingMode::ShouldShowFolders() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-227185"></a>

## __anonb8dd0f0d0111::AddActorsToPerActorCC

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 62 · function

```
void __anonb8dd0f0d0111::AddActorsToPerActorCC(TArray<AActor * > InCCActors,TArray<AActor * > InAffectedActors)
```

AST · строки 62–88

```
64 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddToPerActorCCTransaction", "Add actors to Per-Actor CC"));
66 Перебор — for (AActor* CCActor : InCCActors)
68   Если (AColorCorrectRegion* CCActorPtr = Cast<AColorCorrectRegion>(CCActor))
71     Объявляет — const FName AffectedActorsPropertyName = GET_MEMBER_NAME_CHECKED(AColorCorrectRegion, AffectedActors);
72     Объявляет — FProperty* AffectedActorsProperty = FindFieldChecked<FProperty>(AColorCorrectRegion::StaticClass(), AffectedActorsPropertyName);
73     Вызывает CCActorPtr->PreEditChange(AffectedActorsProperty)
75     Записывает в CCActorPtr->bEnablePerActorCC значение true
77     Перебор — for (AActor* SelectedActor : InAffectedActors)
79       Объявляет — TSoftObjectPtr<AActor> SelectedActorPtr(SelectedActor);
80       Вызывает CCActorPtr->AffectedActors.Add(SelectedActorPtr)
83     Объявляет — FPropertyChangedEvent PropertyEvent(AffectedActorsProperty);
84     Записывает в PropertyEvent.ChangeType значение EPropertyChangeType::ArrayAdd
85     Вызывает CCActorPtr->PostEditChangeProperty(PropertyEvent)
```

<a id="sym-227186"></a>

## __anonb8dd0f0d0111::RemoveActorsFromPerActorCC

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 91 · function

```
void __anonb8dd0f0d0111::RemoveActorsFromPerActorCC(TSharedPtr<TPerActorCCRemovalMap> RemovalMap)
```

AST · строки 91–120

```
93 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveFromPerActorCCTransaction", "Remove actors from Per-Actor CC"));
95 Перебор — for (TPair<AActor*, TArray<AColorCorrectRegion*>> Pair : *RemovalMap)
97   Объявляет — AActor* ActorToRemove = Pair.Key;
98   Объявляет — TArray<AColorCorrectRegion*>& CCActors = Pair.Value;
100   Перебор — for (AColorCorrectRegion* CCActor : CCActors)
103     Объявляет — const FName AffectedActorsPropertyName = GET_MEMBER_NAME_CHECKED(AColorCorrectRegion, AffectedActors);
104     Объявляет — FProperty* AffectedActorsProperty = FindFieldChecked<FProperty>(AColorCorrectRegion::StaticClass(), AffectedActorsPropertyName);
105     Вызывает CCActor->PreEditChange(AffectedActorsProperty)
107     Вызывает CCActor->AffectedActors.Remove(ActorToRemove)
110     Если (CCActor->AffectedActors.IsEmpty())
112       Записывает в CCActor->bEnablePerActorCC значение false
115     Объявляет — FPropertyChangedEvent PropertyEvent(AffectedActorsProperty);
116     Записывает в PropertyEvent.ChangeType значение EPropertyChangeType::ArrayRemove
117     Вызывает CCActor->PostEditChangeProperty(PropertyEvent)
```

<a id="sym-227187"></a>

## __anonb8dd0f0d0111::CreateNewCCActor

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 123 · function

```
void __anonb8dd0f0d0111::CreateNewCCActor(ECCType InType,TSharedPtr<TArray<AActor * >> SelectedActors)
```

AST · строки 123–179

```
125 Если (!SelectedActors.IsValid() || SelectedActors->Num() == 0)
127   Завершает вызов без значения
131 Объявляет — FVector Origin;
132 Объявляет — FVector BoxExtent;
133 Вызывает UGameplayStatics::GetActorArrayBounds(*SelectedActors, false /*bOnlyCollidingComponents*/, Origin, BoxExtent)
134 Объявляет — UWorld* World = (*SelectedActors)[0]->GetWorld();
136 Если (!World)
138   Завершает вызов без значения
141 Объявляет — AWorldSettings* WorldSettings = World->GetWorldSettings();
143 Если (!WorldSettings)
145   Завершает вызов без значения
148 Объявляет — TObjectPtr<AColorCorrectRegion> CCActorPtr;
149 Объявляет — FTransform Transform;
150 Объявляет — const FVector Scale = BoxExtent / (WorldSettings->WorldToMeters / 2.);
153 Вызывает Transform.SetScale3D(Scale*1.01)
154 Вызывает Transform.SetLocation(Origin)
156 Если (InType == ECCType::Window)
158   Записывает в CCActorPtr значение World->SpawnActor<AColorCorrectionWindow>()
160 Иначе
162   Объявляет — AColorCorrectionRegion* CCActorRawPtr = World->SpawnActor<AColorCorrectionRegion>();
163   Записывает в CCActorRawPtr->Type значение EColorCorrectRegionsType::Box
164   Записывает в CCActorPtr значение CCActorRawPtr
166   Объявляет — FPropertyChangedEvent TypeChangedEvent(AColorCorrectRegion::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(AColorCorrectRegion, Type)));
167   Вызывает CCActorPtr->PostEditChangeProperty(TypeChangedEvent)
170 Вызывает CCActorPtr->SetActorTransform(Transform)
171 Вызывает AddActorsToPerActorCC({ CCActorPtr }, *SelectedActors)
174 Вызывает FSlateApplication::Get().DismissAllMenus()
177 Вызывает GEditor->SelectNone(false/*bNoteSelectionChange*/, true/*bDeselectBSPSurfs*/)
178 Вызывает GEditor->SelectActor(CCActorPtr, true/*bInSelected*/, true/*bNotify*/)
```

<a id="sym-227188"></a>

## __anonb8dd0f0d0111::OnAddPerActorCCFromCCRTreeItemSelected

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 182 · function

```
void __anonb8dd0f0d0111::OnAddPerActorCCFromCCRTreeItemSelected(TSharedRef<ISceneOutlinerTreeItem> NewAffectedActor,TSharedPtr<TArray<AActor * >> CCActors)
```

AST · строки 182–191

```
184 Если (FActorTreeItem* ActorItem = NewAffectedActor->CastTo<FActorTreeItem>())
186   Вызывает AddActorsToPerActorCC(*CCActors, { ActorItem->Actor.Get() })
190 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-227189"></a>

## __anonb8dd0f0d0111::OnAddPerActorCCFromActorTreeItemSelected

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 194 · function

```
void __anonb8dd0f0d0111::OnAddPerActorCCFromActorTreeItemSelected(TSharedRef<ISceneOutlinerTreeItem> CCActor,TSharedPtr<TArray<AActor * >> AffectedActors)
```

AST · строки 194–203

```
196 Если (FActorTreeItem* ActorItem = CCActor->CastTo<FActorTreeItem>())
198   Вызывает AddActorsToPerActorCC({ ActorItem->Actor.Get()}, *AffectedActors)
202 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-227190"></a>

## __anonb8dd0f0d0111::IsActorCCR

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 206 · function

```
bool __anonb8dd0f0d0111::IsActorCCR(const AActor * const InActor)
```

AST · строки 206–209

```
208 Возвращает (Cast<AColorCorrectRegion>(InActor) != nullptr)
```

<a id="sym-227191"></a>

## __anonb8dd0f0d0111::CanActorBeAddedToPerActorCC

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 212 · function

```
bool __anonb8dd0f0d0111::CanActorBeAddedToPerActorCC(const AActor * const InActor)
```

AST · строки 212–220

```
214 Если (IsActorCCR(InActor))
216   Возвращает false
219 Возвращает InActor->GetComponentByClass<UPrimitiveComponent>() != nullptr
```

<a id="sym-227192"></a>

## __anonb8dd0f0d0111::PickCCActorMode

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 223 · function

```
FReply __anonb8dd0f0d0111::PickCCActorMode(TSharedPtr<TArray<AActor * >> InSelectedActors)
```

AST · строки 223–237

```
225 Вызывает FSlateApplication::Get().DismissAllMenus()
226 Объявляет — FActorPickerModeModule& ActorPickerModeModule = FModuleManager::Get().GetModuleChecked<FActorPickerModeModule>("ActorPickerMode");
228 Вызывает ActorPickerModeModule.BeginActorPickingMode( FOnGetAllowedClasses(), FOnShouldFilterActor::CreateStatic(IsActorCCR), FOnActorSelected::CreateLambda([InSelectedActors](AActor* InCCActor) { AddActorsToPerActorCC({ InCCActor }, *InSelectedActors); }) )
236 Возвращает FReply::Handled()
```

<a id="sym-227193"></a>

## __anonb8dd0f0d0111::PickCCActorMode::__anonb8dd0f0d0202

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 232 · function

```
__anonb8dd0f0d0111::PickCCActorMode::__anonb8dd0f0d0202(AActor* InCCActor)
```

Лямбда AST · строки 232–234

```
231 Захват лямбды — [InSelectedActors]
233 Вызывает AddActorsToPerActorCC({ InCCActor }, *InSelectedActors)
```

<a id="sym-227194"></a>

## __anonb8dd0f0d0111::PickActorToAddToCCMode

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 240 · function

```
FReply __anonb8dd0f0d0111::PickActorToAddToCCMode(TSharedPtr<TArray<AActor * >> InCCActors)
```

AST · строки 240–254

```
242 Вызывает FSlateApplication::Get().DismissAllMenus()
243 Объявляет — FActorPickerModeModule& ActorPickerModeModule = FModuleManager::Get().GetModuleChecked<FActorPickerModeModule>("ActorPickerMode");
245 Вызывает ActorPickerModeModule.BeginActorPickingMode( FOnGetAllowedClasses(), FOnShouldFilterActor::CreateStatic(CanActorBeAddedToPerActorCC), FOnActorSelected::CreateLambda([InCCActors](AActor* InSelectedActor) { AddActorsToPerActorCC(*InCCActors, { InSelectedActor }); }) )
253 Возвращает FReply::Handled()
```

<a id="sym-227195"></a>

## __anonb8dd0f0d0111::PickActorToAddToCCMode::__anonb8dd0f0d0302

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 249 · function

```
__anonb8dd0f0d0111::PickActorToAddToCCMode::__anonb8dd0f0d0302(AActor* InSelectedActor)
```

Лямбда AST · строки 249–251

```
248 Захват лямбды — [InCCActors]
250 Вызывает AddActorsToPerActorCC(*InCCActors, { InSelectedActor })
```

<a id="sym-227196"></a>

## __anonb8dd0f0d0111::CreateAddPerActorCCFromCCRMenu

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 257 · function

```
void __anonb8dd0f0d0111::CreateAddPerActorCCFromCCRMenu(UToolMenu * Menu,TSharedPtr<TArray<AActor * >> InSelectedActors)
```

AST · строки 257–306

```
259 Объявляет — FCreateSceneOutlinerMode ModeFactory = FCreateSceneOutlinerMode::CreateLambda([](SSceneOutliner* Outliner, TSharedPtr<TArray<AActor*>> SelectedActors) { return new FCCActorPickingMode(Outliner, FOnSceneOutlinerItemPicked::CreateStatic(OnAddPerActorCCFromCCRTreeItemSelected, SelectedActors)); }, InSelectedActors);
264 Объявляет — FSceneOutlinerInitializationOptions TargetSceneOutlinerInitOptions;
265 Записывает в TargetSceneOutlinerInitOptions.bShowHeaderRow значение false
266 Записывает в TargetSceneOutlinerInitOptions.bFocusSearchBoxWhenOpened значение true
267 Записывает в TargetSceneOutlinerInitOptions.ModeFactory значение ModeFactory
268 Вызывает TargetSceneOutlinerInitOptions.Filters->AddFilterPredicate<FActorTreeItem>(FActorTreeItem::FFilterPredicate::CreateStatic(CanActorBeAddedToPerActorCC))
270 Объявляет — TSharedRef<SWidget> CCSceneOutliner = SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SSceneOutliner, TargetSceneOutlinerInitOptions) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) ] + SHorizontalBox::Slot() .VAlign(VAlign_Top) .AutoWidth() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 9.0f, 0.0f, 0.0f) [ SNew(SButton) .ToolTipText(LOCTEXT("PickActorButtonLabel", "Pick an Actor")) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(FOnClicked::CreateStatic(PickActorToAddToCCMode, InSelectedActors)) .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.EyeDropper")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ];
302 Объявляет — FToolMenuSection& ExistingSection = Menu->AddSection("Existing", LOCTEXT("ExistingCCActorSection", "Existing"));
303 Вызывает ExistingSection.AddEntry( FToolMenuEntry::InitWidget("Picker", CCSceneOutliner, FText::GetEmpty(), /*bNoIndent=*/ true) )
```

<a id="sym-227197"></a>

## __anonb8dd0f0d0111::CreateAddPerActorCCFromCCRMenu::__anonb8dd0f0d0402

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 260 · function

```
__anonb8dd0f0d0111::CreateAddPerActorCCFromCCRMenu::__anonb8dd0f0d0402(SSceneOutliner* Outliner, TSharedPtr<TArray<AActor*>> SelectedActors)
```

Лямбда AST · строки 260–262

```
259 Захват лямбды — []
261 Возвращает new FCCActorPickingMode(Outliner, FOnSceneOutlinerItemPicked::CreateStatic(OnAddPerActorCCFromCCRTreeItemSelected, SelectedActors))
```

<a id="sym-227198"></a>

## __anonb8dd0f0d0111::CreateAddPerActorCCFromActorMenu

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 309 · function

```
void __anonb8dd0f0d0111::CreateAddPerActorCCFromActorMenu(UToolMenu * Menu,TSharedPtr<TArray<AActor * >> InSelectedActors)
```

AST · строки 309–379

```
311 Объявляет — FToolMenuSection& TopSection = Menu->AddSection(NAME_None);
313 Вызывает TopSection.AddMenuEntry( "CreateAttachCCW", LOCTEXT("MenuCreateAttachCCW", "Add to New Color Correction Window"), LOCTEXT("MenuCreateAttachCCW_Tooltip", "Creates new Color Correction Window (CCW) and adds valid selected actors to Per-Actor CC of the newly created CCW."), FSlateIcon(), FExecuteAction::CreateStatic(CreateNewCCActor, Window, InSelectedActors), EUserInterfaceActionType::Button )
322 Вызывает TopSection.AddMenuEntry( "CreateAttachCCR", LOCTEXT("MenuCreateAttachCCR", "Add to New Color Correction Region"), LOCTEXT("MenuCreateAttachCCR_Tooltip", "Creates new Color Correction Region (CCR) and adds valid selected actors to Per-Actor CC of the newly created CCR."), FSlateIcon(), FExecuteAction::CreateStatic(CreateNewCCActor, Region, InSelectedActors), EUserInterfaceActionType::Button )
331 Объявляет — FCreateSceneOutlinerMode ModeFactory = FCreateSceneOutlinerMode::CreateLambda([](SSceneOutliner* Outliner, TSharedPtr<TArray<AActor*>> SelectedActors) { return new FCCActorPickingMode(Outliner, FOnSceneOutlinerItemPicked::CreateStatic(OnAddPerActorCCFromActorTreeItemSelected, SelectedActors)); }, InSelectedActors);
336 Объявляет — FSceneOutlinerInitializationOptions CCSceneOutlinerInitOptions;
337 Записывает в CCSceneOutlinerInitOptions.bShowHeaderRow значение false
338 Записывает в CCSceneOutlinerInitOptions.bFocusSearchBoxWhenOpened значение true
339 Записывает в CCSceneOutlinerInitOptions.ModeFactory значение ModeFactory
340 Вызывает CCSceneOutlinerInitOptions.Filters->AddFilterPredicate<FActorTreeItem>(FActorTreeItem::FFilterPredicate::CreateStatic(IsActorCCR))
342 Объявляет — TSharedRef<SWidget> CCSceneOutliner = SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SSceneOutliner, CCSceneOutlinerInitOptions) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) ] + SHorizontalBox::Slot() .VAlign(VAlign_Top) .AutoWidth() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 9.0f, 0.0f, 0.0f) [ SNew(SButton) .ToolTipText(LOCTEXT("PickCCActorButtonLabel", "Pick a Color Correction Actor")) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(FOnClicked::CreateStatic(PickCCActorMode, InSelectedActors)) .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.EyeDropper")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ];
375 Объявляет — FToolMenuSection& ExistingSection = Menu->AddSection("Existing", LOCTEXT("ExistingCCActorSection", "Existing"));
376 Вызывает ExistingSection.AddEntry( FToolMenuEntry::InitWidget("Picker", CCSceneOutliner, FText::GetEmpty(), /*bNoIndent=*/ true) )
```

<a id="sym-227199"></a>

## __anonb8dd0f0d0111::CreateAddPerActorCCFromActorMenu::__anonb8dd0f0d0502

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 332 · function

```
__anonb8dd0f0d0111::CreateAddPerActorCCFromActorMenu::__anonb8dd0f0d0502(SSceneOutliner* Outliner, TSharedPtr<TArray<AActor*>> SelectedActors)
```

Лямбда AST · строки 332–334

```
331 Захват лямбды — []
333 Возвращает new FCCActorPickingMode(Outliner, FOnSceneOutlinerItemPicked::CreateStatic(OnAddPerActorCCFromActorTreeItemSelected, SelectedActors))
```

<a id="sym-227200"></a>

## __anonb8dd0f0d0111::AddAddToPerActorCCMenuEntry

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 386 · function

```
void __anonb8dd0f0d0111::AddAddToPerActorCCMenuEntry(FToolMenuSection & InSection,TSharedPtr<TArray<AActor * >> InSelectedActors)
```

AST · строки 386–415

```
388 Объявляет — const bool bIsCCROnlySelection = !InSelectedActors->ContainsByPredicate([](AActor* Actor) { return !IsActorCCR(Actor); });
393 Объявляет — const bool bSelectionHasValidCCTargets = InSelectedActors->ContainsByPredicate(CanActorBeAddedToPerActorCC);
395 Объявляет — const FText EntryLabel = LOCTEXT("AddToPerActorCCEntryName", "Add to Per-Actor CC");
397 Если (bIsCCROnlySelection)
399   Вызывает InSection.AddSubMenu( TEXT("AddToPerActorCCEntry_CCR"), EntryLabel, LOCTEXT("AddToPerActorCCEntryTooltip_CCR", "Add actor selected in the following menu to the list of actors that get affected by the currently selected CC Actors."), FNewToolMenuDelegate::CreateStatic(CreateAddPerActorCCFromCCRMenu, InSelectedActors) )
406 Иначе
406   Если (bSelectionHasValidCCTargets)
408     Вызывает InSection.AddSubMenu( TEXT("AddToPerActorCCEntry_Actor"), EntryLabel, LOCTEXT("AddToPerActorCCEntryTooltip_Actor", "Add currently selected actors to the list of actors that get affected by selected CC Actor in the following menu."), FNewToolMenuDelegate::CreateStatic(CreateAddPerActorCCFromActorMenu, InSelectedActors) )
```

<a id="sym-227201"></a>

## __anonb8dd0f0d0111::AddAddToPerActorCCMenuEntry::__anonb8dd0f0d0602

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 389 · function

```
__anonb8dd0f0d0111::AddAddToPerActorCCMenuEntry::__anonb8dd0f0d0602(AActor* Actor)
```

Лямбда AST · строки 389–391

```
388 Захват лямбды — []
390 Возвращает !IsActorCCR(Actor)
```

<a id="sym-227202"></a>

## __anonb8dd0f0d0111::AddRemoveFromPerActorCCMenuEntry

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 420 · function

```
void __anonb8dd0f0d0111::AddRemoveFromPerActorCCMenuEntry(UToolMenu * InMenu,FToolMenuSection & InSection,TSharedPtr<TArray<AActor * >> InSelectedActors)
```

AST · строки 420–475

```
423 Если (!InMenu->FindContext<UColorGradingMixerContextObject>())
425   Завершает вызов без значения
429 Объявляет — UObjectMixerEditorListMenuContext* ObjectMixerContext = InMenu->FindContext<UObjectMixerEditorListMenuContext>();
430 Если (!ObjectMixerContext)
432   Завершает вызов без значения
436 Объявляет — TPerActorCCRemovalMap RemovalMap;
438 Перебор — for (const TSharedPtr<ISceneOutlinerTreeItem>& TreeItem : ObjectMixerContext->Data.SelectedItems)
440   Если (!TreeItem.IsValid() || !TreeItem->GetParent().IsValid())
442     Переходит к следующей итерации — continue;
445   Если (FActorTreeItem* ParentActorItem = TreeItem->GetParent()->CastTo<FActorTreeItem>())
447     Если (AColorCorrectRegion* ParentCCR = Cast<AColorCorrectRegion>(ParentActorItem->Actor))
449       Перебор — for (AActor* SelectedActor : *InSelectedActors)
451         Если (ParentCCR->AffectedActors.Contains(SelectedActor))
453           Вызывает RemovalMap.FindOrAdd(SelectedActor).Add(ParentCCR)
460 Если (RemovalMap.IsEmpty())
462   Завершает вызов без значения
465 Объявляет — const TSharedPtr<TPerActorCCRemovalMap> SharedRemovalMap = MakeShared<TPerActorCCRemovalMap>(MoveTemp(RemovalMap));
467 Вызывает InSection.AddMenuEntry( "MenuRemoveFromPerActorCC", LOCTEXT("MenuRemoveFromPerActorCC", "Remove from Per-Actor CC"), LOCTEXT("MenuRemoveFromPerActorCC_Tooltip", "Removes selected actors from the Per-Actor CC of the selection's parent CC Actors."), FSlateIcon(), FExecuteAction::CreateStatic(RemoveActorsFromPerActorCC, SharedRemovalMap), EUserInterfaceActionType::Button )
```

<a id="sym-227203"></a>

## __anonb8dd0f0d0111::AddColorCorrectRegionsSection

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 478 · function

```
void __anonb8dd0f0d0111::AddColorCorrectRegionsSection(UToolMenu * InMenu,TSharedPtr<TArray<AActor * >> InSelectedActors)
```

AST · строки 478–488

```
480 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection( "ColorCorrectionRegionsSection", LOCTEXT("ColorCorrectionRegions", "Color Correction Regions"), FToolMenuInsert("ActorTypeTools", EToolMenuInsertType::After) );
486 Вызывает AddAddToPerActorCCMenuEntry(Section, InSelectedActors)
487 Вызывает AddRemoveFromPerActorCCMenuEntry(InMenu, Section, InSelectedActors)
```

<a id="sym-227204"></a>

## FColorCorrectionActorContextMenu::RegisterContextMenuExtender

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 491 · function

```
void FColorCorrectionActorContextMenu::RegisterContextMenuExtender()
```

AST · строки 491–520

```
493 Если (UToolMenu* ActorContextMenu = UToolMenus::Get()->ExtendMenu("LevelEditor.ActorContextMenu"))
495   Объявляет — FToolMenuSection& Section = ActorContextMenu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { if (ULevelEditorContextMenuContext* Context = InMenu->FindContext<ULevelEditorContextMenuContext>()) { TArray<AActor*> SelectedActors; if (Context->CurrentSelection) { Context->CurrentSelection->ForEachSelectedObject([&SelectedActors](UObject* Object) { if (AActor* Actor = Cast<AActor>(Object)) { SelectedActors.Add(Actor); } return true; }); } AddColorCorrectRegionsSection(InMenu, MakeShared<TArray<AActor*>>(MoveTemp(SelectedActors))); } }), FToolMenuInsert("ColorCorrectionRegionsSection", EToolMenuInsertType::After) );
```

<a id="sym-227205"></a>

## FColorCorrectionActorContextMenu::RegisterContextMenuExtender::__anonb8dd0f0d0702

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 497 · function

```
FColorCorrectionActorContextMenu::RegisterContextMenuExtender::__anonb8dd0f0d0702(UToolMenu* InMenu)
```

Лямбда AST · строки 497–516

```
496 Захват лямбды — []
498 Если (ULevelEditorContextMenuContext* Context = InMenu->FindContext<ULevelEditorContextMenuContext>())
500   Объявляет — TArray<AActor*> SelectedActors;
502   Если (Context->CurrentSelection)
504     Вызывает Context->CurrentSelection->ForEachSelectedObject([&SelectedActors](UObject* Object) { if (AActor* Actor = Cast<AActor>(Object)) { SelectedActors.Add(Actor); } return true; })
514   Вызывает AddColorCorrectRegionsSection(InMenu, MakeShared<TArray<AActor*>>(MoveTemp(SelectedActors)))
```

<a id="sym-227206"></a>

## FColorCorrectionActorContextMenu::RegisterContextMenuExtender::__anonb8dd0f0d0702::__anonb8dd0f0d0802

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 505 · function

```
FColorCorrectionActorContextMenu::RegisterContextMenuExtender::__anonb8dd0f0d0702::__anonb8dd0f0d0802(UObject* Object)
```

Лямбда AST · строки 505–511

```
504 Захват лямбды — [&SelectedActors]
506 Если (AActor* Actor = Cast<AActor>(Object))
508   Вызывает SelectedActors.Add(Actor)
510 Возвращает true
```

<a id="sym-227207"></a>

## FColorCorrectionActorContextMenu::UnregisterContextMenuExtender

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 522 · function

```
void FColorCorrectionActorContextMenu::UnregisterContextMenuExtender()
```

AST · строки 522–533

```
524 Если (FModuleManager::Get().IsModuleLoaded("LevelEditor"))
526   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
527   Вызывает LevelEditorModule.GetAllLevelViewportContextMenuExtenders().RemoveAll( [&](const FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors& Delegate) { return Delegate.GetHandle() == ContextMenuExtenderDelegateHandle; })
```

<a id="sym-227208"></a>

## FColorCorrectionActorContextMenu::UnregisterContextMenuExtender::__anonb8dd0f0d0902

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 529 · function

```
FColorCorrectionActorContextMenu::UnregisterContextMenuExtender::__anonb8dd0f0d0902(const FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors& Delegate)
```

Лямбда AST · строки 529–531

```
528 Захват лямбды — [&]
530 Возвращает Delegate.GetHandle() == ContextMenuExtenderDelegateHandle
```

<a id="sym-227209"></a>

## FCCActorPickingMode::FCCActorPickingMode

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 535 · function

```
FCCActorPickingMode::FCCActorPickingMode(SSceneOutliner * InSceneOutliner,FOnSceneOutlinerItemPicked InOnCCActorPicked)
```

AST · строки 535–539

```
536 Инициализирует — : FActorMode(FActorModeParams(InSceneOutliner)) , OnCCActorPicked(InOnCCActorPicked)
538 Пустое тело функции.
```

<a id="sym-227210"></a>

## FCCActorPickingMode::OnItemSelectionChanged

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.cpp, строка 541 · function

```
void FCCActorPickingMode::OnItemSelectionChanged(FSceneOutlinerTreeItemPtr Item,ESelectInfo::Type SelectionType,const FSceneOutlinerItemSelection & Selection)
```

AST · строки 541–552

```
543 Объявляет — auto SelectedItems = SceneOutliner->GetSelectedItems();
544 Если (SelectedItems.Num() > 0)
546   Объявляет — auto FirstItem = SelectedItems[0];
547   Если (FirstItem->CanInteract())
549     Вызывает OnCCActorPicked.ExecuteIfBound(FirstItem.ToSharedRef())
```

<a id="sym-227211"></a>

## FColorCorrectionActorContextMenu::RegisterContextMenuExtender

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.h, строка 12 · prototype

```
void FColorCorrectionActorContextMenu::RegisterContextMenuExtender()
```

[Разбор связанной реализации](symbols-0228.md#sym-227204)

Комментарий исходника

```
Create all required callbacks for context menu's widget and button creation.
```

<a id="sym-227212"></a>

## FColorCorrectionActorContextMenu::UnregisterContextMenuExtender

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorCorrectionActorContextMenu.h, строка 15 · prototype

```
void FColorCorrectionActorContextMenu::UnregisterContextMenuExtender()
```

[Разбор связанной реализации](symbols-0228.md#sym-227207)

Комментарий исходника

```
Release context menu related resources such as handles.
```

<a id="sym-227213"></a>

## FColorGradingDataModelGenerator_ColorCorrectRegion::MakeInstance

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingDataModelGenerator_ColorCorrectRegion.cpp, строка 29 · function

```
TSharedRef<IColorGradingEditorDataModelGenerator> FColorGradingDataModelGenerator_ColorCorrectRegion::MakeInstance()
```

AST · строки 29–32

```
31 Возвращает MakeShareable(new FColorGradingDataModelGenerator_ColorCorrectRegion())
```

<a id="sym-227214"></a>

## FColorCorrectRegionCustomization::CustomizeDetails

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingDataModelGenerator_ColorCorrectRegion.cpp, строка 37 · function

```
void FColorCorrectRegionCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 37–93

```
40 Объявляет — TArray<FName> Categories;
41 Вызывает DetailBuilder.GetCategoryNames(Categories)
43 Перебор — for (const FName& Category : Categories)
45   Объявляет — const FString RawCategoryName = Category.ToString();
46   Объявляет — FName CategoryRootName;
48   Объявляет — int32 SeparatorIndex;
49   Если (RawCategoryName.FindChar('|', SeparatorIndex))
51     Записывает в CategoryRootName значение FName(RawCategoryName.Left(SeparatorIndex))
53   Иначе
55     Записывает в CategoryRootName значение Category
58   Если (!VisibleCategories.Contains(CategoryRootName))
60     Вызывает DetailBuilder.HideCategory(Category)
65 Вызывает DetailBuilder.HideCategory(TEXT("TransformCommon"))
67 Объявляет — IDetailCategoryBuilder& PerActorCCCategoryBuilder = DetailBuilder.EditCategory(TEXT("PerActorColorCorrection"), LOCTEXT("PerActorCCDisplayName", "Per-Actor Color Correction"));
69 Вызывает PerActorCCCategoryBuilder.AddProperty(DetailBuilder.GetProperty((GET_MEMBER_NAME_CHECKED(AColorCorrectionRegion, bEnablePerActorCC))))
70 Вызывает PerActorCCCategoryBuilder.AddProperty(DetailBuilder.GetProperty((GET_MEMBER_NAME_CHECKED(AColorCorrectionRegion, PerActorColorCorrection))))
73 Объявляет — const bool bHasCCWs = DetailBuilder.GetSelectedObjects().ContainsByPredicate([](const TWeakObjectPtr<UObject>& SelectedObject) { return SelectedObject.IsValid() && SelectedObject->IsA<AColorCorrectionWindow>(); });
78 Если (bHasCCWs)
80   Объявляет — TSharedRef<IPropertyHandle> PriorityProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(AColorCorrectRegion, Priority));
81   Вызывает DetailBuilder.HideProperty(PriorityProperty)
83   Объявляет — TSharedRef<IPropertyHandle> TypeProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(AColorCorrectRegion, Type));
84   Вызывает DetailBuilder.HideProperty(TypeProperty)
87 Объявляет — IDetailCategoryBuilder& ColorGradingElementsCategory = DetailBuilder.EditCategory(FName("ColorGradingElements"));
89 Вызывает ColorGradingElementsCategory.AddProperty(DetailBuilder.GetProperty((GET_MEMBER_NAME_CHECKED(AColorCorrectionRegion, ColorGradingSettings.Global))))
90 Вызывает ColorGradingElementsCategory.AddProperty(DetailBuilder.GetProperty((GET_MEMBER_NAME_CHECKED(AColorCorrectionRegion, ColorGradingSettings.Shadows))))
91 Вызывает ColorGradingElementsCategory.AddProperty(DetailBuilder.GetProperty((GET_MEMBER_NAME_CHECKED(AColorCorrectionRegion, ColorGradingSettings.Midtones))))
92 Вызывает ColorGradingElementsCategory.AddProperty(DetailBuilder.GetProperty((GET_MEMBER_NAME_CHECKED(AColorCorrectionRegion, ColorGradingSettings.Highlights))))
```

<a id="sym-227215"></a>

## FColorCorrectRegionCustomization::CustomizeDetails::__anon40118de40102

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingDataModelGenerator_ColorCorrectRegion.cpp, строка 74 · function

```
FColorCorrectRegionCustomization::CustomizeDetails::__anon40118de40102(const TWeakObjectPtr<UObject>& SelectedObject)
```

Лямбда AST · строки 74–76

```
73 Захват лямбды — []
75 Возвращает SelectedObject.IsValid() && SelectedObject->IsA<AColorCorrectionWindow>()
```

<a id="sym-227216"></a>

## FColorGradingDataModelGenerator_ColorCorrectRegion::Initialize

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingDataModelGenerator_ColorCorrectRegion.cpp, строка 96 · function

```
void FColorGradingDataModelGenerator_ColorCorrectRegion::Initialize(const TSharedRef<class FColorGradingEditorDataModel> & ColorGradingDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

AST · строки 96–102

```
98 Вызывает PropertyRowGenerator->RegisterInstancedCustomPropertyLayout(AColorCorrectRegion::StaticClass(), FOnGetDetailCustomizationInstance::CreateLambda([] { return MakeShared<FColorCorrectRegionCustomization>(); }))
```

<a id="sym-227217"></a>

## FColorGradingDataModelGenerator_ColorCorrectRegion::Initialize::__anon40118de40202

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingDataModelGenerator_ColorCorrectRegion.cpp, строка 99 · function

```
FColorGradingDataModelGenerator_ColorCorrectRegion::Initialize::__anon40118de40202
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — []
100 Возвращает MakeShared<FColorCorrectRegionCustomization>()
```

<a id="sym-227218"></a>

## FColorGradingDataModelGenerator_ColorCorrectRegion::Destroy

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingDataModelGenerator_ColorCorrectRegion.cpp, строка 104 · function

```
void FColorGradingDataModelGenerator_ColorCorrectRegion::Destroy(const TSharedRef<class FColorGradingEditorDataModel> & ColorGradingDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

AST · строки 104–107

```
106 Вызывает PropertyRowGenerator->UnregisterInstancedCustomPropertyLayout(AColorCorrectRegion::StaticClass())
```

<a id="sym-227219"></a>

## FColorGradingDataModelGenerator_ColorCorrectRegion::GenerateDataModel

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingDataModelGenerator_ColorCorrectRegion.cpp, строка 109 · function

```
void FColorGradingDataModelGenerator_ColorCorrectRegion::GenerateDataModel(IPropertyRowGenerator & PropertyRowGenerator,FColorGradingEditorDataModel & OutColorGradingDataModel)
```

AST · строки 109–185

```
111 Объявляет — TArray<TWeakObjectPtr<AColorCorrectRegion>> SelectedCCRs;
112 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = PropertyRowGenerator.GetSelectedObjects();
113 Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : SelectedObjects)
115   Если (SelectedObject.IsValid() && SelectedObject->IsA<AColorCorrectRegion>())
117     Объявляет — TWeakObjectPtr<AColorCorrectRegion> SelectedRootActor = CastChecked<AColorCorrectRegion>(SelectedObject.Get());
118     Вызывает SelectedCCRs.Add(SelectedRootActor)
122 Если (!SelectedCCRs.Num())
124   Завершает вызов без значения
127 Объявляет — const TArray<TSharedRef<IDetailTreeNode>>& RootNodes = PropertyRowGenerator.GetRootTreeNodes();
129 Объявляет — const TSharedRef<IDetailTreeNode>* ColorGradingElementsPtr = RootNodes.FindByPredicate([](const TSharedRef<IDetailTreeNode>& Node) { return Node->GetNodeName() == TEXT("ColorGradingElements"); });
134 Если (ColorGradingElementsPtr)
136   Объявляет — const TSharedRef<IDetailTreeNode> ColorGradingElements = *ColorGradingElementsPtr;
137   Объявляет — FColorGradingEditorDataModel::FColorGradingGroup ColorGradingGroup;
139   Вызывает ColorGradingGroup.DetailsViewCategories.Append(VisibleCategories)
141   Объявляет — TArray<TSharedRef<IDetailTreeNode>> ColorGradingPropertyNodes;
142   Вызывает ColorGradingElements->GetChildren(ColorGradingPropertyNodes)
144   Перебор — for (const TSharedRef<IDetailTreeNode>& PropertyNode : ColorGradingPropertyNodes)
146     Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyNode->CreatePropertyHandle();
148     Объявляет — FColorGradingEditorDataModel::FColorGradingElement ColorGradingElement = CreateColorGradingElement(PropertyNode, FText::FromName(PropertyNode->GetNodeName()));
149     Вызывает ColorGradingGroup.ColorGradingElements.Add(ColorGradingElement)
152   Записывает в ColorGradingGroup.GroupHeaderWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0, 1, 6, 1)) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(16) .HeightOverride(16) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FClassIconFinder::FindIconForActor(SelectedCCRs[0])) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(MakeAttributeLambda([WeakActor = SelectedCCRs[0]]() { return WeakActor.IsValid() ? FText::FromString(WeakActor->GetActorLabel()) : FText::GetEmpty(); })) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ]
183   Вызывает OutColorGradingDataModel.ColorGradingGroups.Add(ColorGradingGroup)
```

<a id="sym-227220"></a>

## FColorGradingDataModelGenerator_ColorCorrectRegion::GenerateDataModel::__anon40118de40302

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingDataModelGenerator_ColorCorrectRegion.cpp, строка 130 · function

```
FColorGradingDataModelGenerator_ColorCorrectRegion::GenerateDataModel::__anon40118de40302(const TSharedRef<IDetailTreeNode>& Node)
```

Лямбда AST · строки 130–132

```
129 Захват лямбды — []
131 Возвращает Node->GetNodeName() == TEXT("ColorGradingElements")
```

<a id="sym-227221"></a>

## FColorGradingDataModelGenerator_ColorCorrectRegion::GenerateDataModel::__anon40118de40402

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingDataModelGenerator_ColorCorrectRegion.cpp, строка 175 · function

```
FColorGradingDataModelGenerator_ColorCorrectRegion::GenerateDataModel::__anon40118de40402()
```

Лямбда AST · строки 175–179

```
174 Захват лямбды — [WeakActor = SelectedCCRs[0]]
176 Возвращает WeakActor.IsValid() ? FText::FromString(WeakActor->GetActorLabel()) : FText::GetEmpty()
```

<a id="sym-227222"></a>

## FColorGradingDataModelGenerator_ColorCorrectRegion::CreateColorGradingElement

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingDataModelGenerator_ColorCorrectRegion.cpp, строка 187 · function

```
FColorGradingEditorDataModel::FColorGradingElement FColorGradingDataModelGenerator_ColorCorrectRegion::CreateColorGradingElement(const TSharedRef<IDetailTreeNode> & GroupNode,FText ElementLabel)
```

AST · строки 187–229

```
189 Объявляет — FColorGradingEditorDataModel::FColorGradingElement ColorGradingElement;
190 Записывает в ColorGradingElement.DisplayName значение ElementLabel
192 Объявляет — TArray<TSharedRef<IDetailTreeNode>> ChildNodes;
193 Вызывает GroupNode->GetChildren(ChildNodes)
195 Перебор — for (const TSharedRef<IDetailTreeNode>& ChildNode : ChildNodes)
197   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = ChildNode->CreatePropertyHandle();
198   Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
200     Объявляет — const FString ColorGradingModeString = PropertyHandle->GetProperty()->GetMetaData(TEXT("ColorGradingMode")).ToLower();
202     Если (!ColorGradingModeString.IsEmpty())
204       Если (ColorGradingModeString.Compare(TEXT("saturation")) == 0)
206         Записывает в ColorGradingElement.SaturationPropertyHandle значение PropertyHandle
208       Иначе
208         Если (ColorGradingModeString.Compare(TEXT("contrast")) == 0)
210           Записывает в ColorGradingElement.ContrastPropertyHandle значение PropertyHandle
212         Иначе
212           Если (ColorGradingModeString.Compare(TEXT("gamma")) == 0)
214             Записывает в ColorGradingElement.GammaPropertyHandle значение PropertyHandle
216           Иначе
216             Если (ColorGradingModeString.Compare(TEXT("gain")) == 0)
218               Записывает в ColorGradingElement.GainPropertyHandle значение PropertyHandle
220             Иначе
220               Если (ColorGradingModeString.Compare(TEXT("offset")) == 0)
222                 Записывает в ColorGradingElement.OffsetPropertyHandle значение PropertyHandle
228 Возвращает ColorGradingElement
```

<a id="sym-227223"></a>

## FColorGradingDataModelGenerator_ColorCorrectRegion::MakeInstance

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingDataModelGenerator_ColorCorrectRegion.h, строка 14 · prototype

```
TSharedRef<IColorGradingEditorDataModelGenerator> FColorGradingDataModelGenerator_ColorCorrectRegion::MakeInstance()
```

[Разбор связанной реализации](symbols-0228.md#sym-227213)

<a id="sym-227224"></a>

## FColorGradingDataModelGenerator_ColorCorrectRegion::Initialize

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingDataModelGenerator_ColorCorrectRegion.h, строка 17 · prototype

```
void FColorGradingDataModelGenerator_ColorCorrectRegion::Initialize(const TSharedRef<class FColorGradingEditorDataModel> & ColorGradingDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

[Разбор связанной реализации](symbols-0228.md#sym-227216)

Комментарий исходника

```
~ IColorGradingDataModelGenerator interface
```

<a id="sym-227225"></a>

## FColorGradingDataModelGenerator_ColorCorrectRegion::Destroy

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingDataModelGenerator_ColorCorrectRegion.h, строка 18 · prototype

```
void FColorGradingDataModelGenerator_ColorCorrectRegion::Destroy(const TSharedRef<class FColorGradingEditorDataModel> & ColorGradingDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

[Разбор связанной реализации](symbols-0228.md#sym-227218)

<a id="sym-227226"></a>

## FColorGradingDataModelGenerator_ColorCorrectRegion::GenerateDataModel

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingDataModelGenerator_ColorCorrectRegion.h, строка 19 · prototype

```
void FColorGradingDataModelGenerator_ColorCorrectRegion::GenerateDataModel(IPropertyRowGenerator & PropertyRowGenerator,FColorGradingEditorDataModel & OutColorGradingDataModel)
```

[Разбор связанной реализации](symbols-0228.md#sym-227219)

<a id="sym-227227"></a>

## FColorGradingDataModelGenerator_ColorCorrectRegion::CreateColorGradingElement

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingDataModelGenerator_ColorCorrectRegion.h, строка 24 · prototype

```
FColorGradingEditorDataModel::FColorGradingElement FColorGradingDataModelGenerator_ColorCorrectRegion::CreateColorGradingElement(const TSharedRef<IDetailTreeNode> & GroupNode,FText ElementLabel)
```

[Разбор связанной реализации](symbols-0228.md#sym-227222)

Комментарий исходника

```
Creates a new color grading element structure for the specified detail tree node, which is expected to have child color properties with the ColorGradingMode metadata set
```

<a id="sym-227228"></a>

## FColorGradingHierarchyConfig_ColorCorrectRegion::MakeInstance

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingHierarchyConfig_ColorCorrectRegion.cpp, строка 12 · function

```
TSharedRef<IColorGradingMixerObjectHierarchyConfig> FColorGradingHierarchyConfig_ColorCorrectRegion::MakeInstance()
```

AST · строки 12–15

```
14 Возвращает MakeShared<FColorGradingHierarchyConfig_ColorCorrectRegion>()
```

<a id="sym-227229"></a>

## FColorGradingHierarchyConfig_ColorCorrectRegion::FindAssociatedActors

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingHierarchyConfig_ColorCorrectRegion.cpp, строка 17 · function

```
TArray<AActor * > FColorGradingHierarchyConfig_ColorCorrectRegion::FindAssociatedActors(UObject * ParentObject) const
```

AST · строки 17–37

```
19 Объявляет — TArray<AActor*> AssociatedActors;
22 Если (const AColorCorrectRegion* Region = Cast<AColorCorrectRegion>(ParentObject))
24   Если (Region->bEnablePerActorCC)
26     Перебор — for (TSoftObjectPtr<AActor> Actor : Region->AffectedActors)
28       Если (Actor.IsValid())
30         Вызывает AssociatedActors.Add(Actor.Get())
36 Возвращает MoveTemp(AssociatedActors)
```

<a id="sym-227230"></a>

## FColorGradingHierarchyConfig_ColorCorrectRegion::IsActorAssociated

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingHierarchyConfig_ColorCorrectRegion.cpp, строка 39 · function

```
bool FColorGradingHierarchyConfig_ColorCorrectRegion::IsActorAssociated(UObject * ParentObject,AActor * AssociatedActor) const
```

AST · строки 39–50

```
41 Если (const AColorCorrectRegion* Region = Cast<AColorCorrectRegion>(ParentObject))
43   Если (Region->bEnablePerActorCC)
45     Возвращает Region->AffectedActors.Contains(AssociatedActor)
49 Возвращает false
```

<a id="sym-227231"></a>

## FColorGradingHierarchyConfig_ColorCorrectRegion::HasCustomDropHandling

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingHierarchyConfig_ColorCorrectRegion.cpp, строка 52 · function

```
bool FColorGradingHierarchyConfig_ColorCorrectRegion::HasCustomDropHandling() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–55

```
54 Возвращает true
```

<a id="sym-227232"></a>

## FColorGradingHierarchyConfig_ColorCorrectRegion::ValidateDrop

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingHierarchyConfig_ColorCorrectRegion.cpp, строка 57 · function

```
FSceneOutlinerDragValidationInfo FColorGradingHierarchyConfig_ColorCorrectRegion::ValidateDrop(UObject * DropTarget,const FSceneOutlinerDragDropPayload & Payload) const
```

AST · строки 57–74

```
59 Если (AColorCorrectRegion* Region = Cast<AColorCorrectRegion>(DropTarget))
61   Если (Payload.SourceOperation.IsOfType<FActorDragDropOp>())
63     Возвращает FSceneOutlinerDragValidationInfo( ESceneOutlinerDropCompatibility::CompatibleAttach, FText::Format( LOCTEXT("FoldersOnActorError", "Add to Per-Actor CC for {0}"), FText::FromString(Region->GetActorLabel()) ) )
73 Возвращает FSceneOutlinerDragValidationInfo::Invalid()
```

<a id="sym-227233"></a>

## FColorGradingHierarchyConfig_ColorCorrectRegion::OnDrop

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingHierarchyConfig_ColorCorrectRegion.cpp, строка 76 · function

```
bool FColorGradingHierarchyConfig_ColorCorrectRegion::OnDrop(UObject * DropTarget,const FSceneOutlinerDragDropPayload & Payload,const FSceneOutlinerDragValidationInfo & ValidationInfo) const
```

AST · строки 76–123

```
78 Если (AColorCorrectRegion* Region = Cast<AColorCorrectRegion>(DropTarget))
80   Если (Payload.SourceOperation.IsOfType<FActorDragDropOp>())
82     Вызывает GEditor->BeginTransaction(LOCTEXT("AddToPerActorCCTransaction", "Add actors to Per-Actor CC"))
85     Если (!Region->bEnablePerActorCC)
87       Объявляет — const FName EnablePerActorCCPropertyName = GET_MEMBER_NAME_CHECKED(AColorCorrectRegion, bEnablePerActorCC);
88       Объявляет — FProperty* EnablePerActorCCProperty = FindFieldChecked<FProperty>(AColorCorrectRegion::StaticClass(), EnablePerActorCCPropertyName);
89       Вызывает Region->PreEditChange(EnablePerActorCCProperty)
91       Записывает в Region->bEnablePerActorCC значение true
93       Объявляет — FPropertyChangedEvent PropertyEvent(EnablePerActorCCProperty);
94       Записывает в PropertyEvent.ChangeType значение EPropertyChangeType::ValueSet
95       Вызывает Region->PostEditChangeProperty(PropertyEvent)
99     Объявляет — const FName AffectedActorsPropertyName = GET_MEMBER_NAME_CHECKED(AColorCorrectRegion, AffectedActors);
100     Объявляет — FProperty* AffectedActorsProperty = FindFieldChecked<FProperty>(AColorCorrectRegion::StaticClass(), AffectedActorsPropertyName);
101     Вызывает Region->PreEditChange(AffectedActorsProperty)
103     Объявляет — const FActorDragDropOp& ActorDragDropOp = StaticCast<const FActorDragDropOp&>(Payload.SourceOperation);
104     Перебор — for (TWeakObjectPtr<AActor> Actor : ActorDragDropOp.Actors)
106       Если (Actor.IsValid())
108         Вызывает Region->AffectedActors.Add(Actor.Get())
112     Объявляет — FPropertyChangedEvent PropertyEvent(AffectedActorsProperty);
113     Записывает в PropertyEvent.ChangeType значение EPropertyChangeType::ArrayAdd
114     Вызывает Region->PostEditChangeProperty(PropertyEvent)
116     Вызывает GEditor->EndTransaction()
118     Возвращает true
122 Возвращает false
```

<a id="sym-227234"></a>

## FColorGradingHierarchyConfig_ColorCorrectRegion::GetPropertiesThatRequireListRefresh

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingHierarchyConfig_ColorCorrectRegion.cpp, строка 125 · function

```
TSet<FName> FColorGradingHierarchyConfig_ColorCorrectRegion::GetPropertiesThatRequireListRefresh() const
```

AST · строки 125–131

```
127 Возвращает { GET_MEMBER_NAME_CHECKED(AColorCorrectionRegion, bEnablePerActorCC), GET_MEMBER_NAME_CHECKED(AColorCorrectionRegion, AffectedActors) }
```

<a id="sym-227235"></a>

## FColorGradingHierarchyConfig_ColorCorrectRegion::MakeInstance

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingHierarchyConfig_ColorCorrectRegion.h, строка 11 · prototype

```
TSharedRef<IColorGradingMixerObjectHierarchyConfig> FColorGradingHierarchyConfig_ColorCorrectRegion::MakeInstance()
```

[Разбор связанной реализации](symbols-0228.md#sym-227228)

<a id="sym-227236"></a>

## FColorGradingHierarchyConfig_ColorCorrectRegion::FindAssociatedActors

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingHierarchyConfig_ColorCorrectRegion.h, строка 14 · prototype

```
TArray<AActor * > FColorGradingHierarchyConfig_ColorCorrectRegion::FindAssociatedActors(UObject * ParentObject) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227229)

Комментарий исходника

```
~ IColorGradingMixerObjectHierarchyConfig interface
```

<a id="sym-227237"></a>

## FColorGradingHierarchyConfig_ColorCorrectRegion::IsActorAssociated

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingHierarchyConfig_ColorCorrectRegion.h, строка 15 · prototype

```
bool FColorGradingHierarchyConfig_ColorCorrectRegion::IsActorAssociated(UObject * ParentObject,AActor * AssociatedActor) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227230)

<a id="sym-227238"></a>

## FColorGradingHierarchyConfig_ColorCorrectRegion::HasCustomDropHandling

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingHierarchyConfig_ColorCorrectRegion.h, строка 16 · prototype

```
bool FColorGradingHierarchyConfig_ColorCorrectRegion::HasCustomDropHandling() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227231)

<a id="sym-227239"></a>

## FColorGradingHierarchyConfig_ColorCorrectRegion::ValidateDrop

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingHierarchyConfig_ColorCorrectRegion.h, строка 17 · prototype

```
FSceneOutlinerDragValidationInfo FColorGradingHierarchyConfig_ColorCorrectRegion::ValidateDrop(UObject * DropTarget,const FSceneOutlinerDragDropPayload & Payload) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227232)

<a id="sym-227240"></a>

## FColorGradingHierarchyConfig_ColorCorrectRegion::OnDrop

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingHierarchyConfig_ColorCorrectRegion.h, строка 18 · prototype

```
bool FColorGradingHierarchyConfig_ColorCorrectRegion::OnDrop(UObject * DropTarget,const FSceneOutlinerDragDropPayload & Payload,const FSceneOutlinerDragValidationInfo & ValidationInfo) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227233)

<a id="sym-227241"></a>

## FColorGradingHierarchyConfig_ColorCorrectRegion::GetPropertiesThatRequireListRefresh

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Private/ColorGradingHierarchyConfig_ColorCorrectRegion.h, строка 19 · prototype

```
TSet<FName> FColorGradingHierarchyConfig_ColorCorrectRegion::GetPropertiesThatRequireListRefresh() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227234)

<a id="sym-227242"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Public/ColorCorrectRegionsEditorModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(ColorCorrectRegionsEditorLogOutput,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-227243"></a>

## FColorCorrectRegionsEditorModule::StartupModule

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Public/ColorCorrectRegionsEditorModule.h, строка 15 · prototype

```
void FColorCorrectRegionsEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0228.md#sym-227172)

Комментарий исходника

```
IModuleInterface implementation start
```

<a id="sym-227244"></a>

## FColorCorrectRegionsEditorModule::ShutdownModule

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Public/ColorCorrectRegionsEditorModule.h, строка 16 · prototype

```
void FColorCorrectRegionsEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0228.md#sym-227175)

<a id="sym-227245"></a>

## FColorCorrectRegionsEditorModule::RegisterSectionMappings

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Public/ColorCorrectRegionsEditorModule.h, строка 19 · prototype

```
void FColorCorrectRegionsEditorModule::RegisterSectionMappings()
```

[Разбор связанной реализации](symbols-0228.md#sym-227173)

<a id="sym-227246"></a>

## FColorCorrectRegionsEditorModule::OnPlacementModeRefresh

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Public/ColorCorrectRegionsEditorModule.h, строка 20 · prototype

```
void FColorCorrectRegionsEditorModule::OnPlacementModeRefresh(FName CategoryName)
```

[Разбор связанной реализации](symbols-0228.md#sym-227174)

<a id="sym-227247"></a>

## FColorCorrectRegionsStyle::Initialize

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Public/ColorCorrectRegionsStyle.h, строка 11 · prototype

```
void FColorCorrectRegionsStyle::Initialize()
```

[Разбор связанной реализации](symbols-0228.md#sym-227178)

<a id="sym-227248"></a>

## FColorCorrectRegionsStyle::Shutdown

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Public/ColorCorrectRegionsStyle.h, строка 12 · prototype

```
void FColorCorrectRegionsStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0228.md#sym-227179)

<a id="sym-227249"></a>

## FColorCorrectRegionsStyle::Get

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/Public/ColorCorrectRegionsStyle.h, строка 13 · function

```
TSharedPtr<ISlateStyle> FColorCorrectRegionsStyle::Get()
```

AST · строки 13–13

```
13 Возвращает CCRStyle
```

<a id="sym-227250"></a>

## FAssetTypeActions_ConversationDatabase::GetCategories

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/AssetTypeActions_ConversationDatabase.cpp, строка 13 · function

```
uint32 FAssetTypeActions_ConversationDatabase::GetCategories()
```

AST · строки 13–16

```
15 Возвращает EAssetTypeCategories::Gameplay
```

<a id="sym-227251"></a>

## FAssetTypeActions_ConversationDatabase::OpenAssetEditor

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/AssetTypeActions_ConversationDatabase.cpp, строка 18 · function

```
void FAssetTypeActions_ConversationDatabase::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<IToolkitHost> EditWithinLevelEditor)
```

AST · строки 18–28

```
20 Объявляет — const EToolkitMode::Type Mode = EditWithinLevelEditor.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
21 Перебор — for (UObject* Object : InObjects)
23   Если (UConversationDatabase* Bank = Cast<UConversationDatabase>(Object))
25     Вызывает FConversationEditor::CreateConversationEditor(Mode, EditWithinLevelEditor, Bank)
```

<a id="sym-227252"></a>

## FAssetTypeActions_ConversationDatabase::GetSupportedClass

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/AssetTypeActions_ConversationDatabase.cpp, строка 30 · function

```
UClass * FAssetTypeActions_ConversationDatabase::GetSupportedClass() const
```

Возвращает результат UConversationDatabase::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает UConversationDatabase::StaticClass()
```

<a id="sym-227253"></a>

## FAssetTypeActions_ConversationDatabase::PerformAssetDiff

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/AssetTypeActions_ConversationDatabase.cpp, строка 35 · function

```
void FAssetTypeActions_ConversationDatabase::PerformAssetDiff(UObject * OldAsset,UObject * NewAsset,const struct FRevisionInfo & OldRevision,const struct FRevisionInfo & NewRevision) const
```

AST · строки 35–80

```
37 Объявляет — UConversationDatabase* OldBank = Cast<UConversationDatabase>(OldAsset);
38 Объявляет — UConversationDatabase* NewBank = Cast<UConversationDatabase>(NewAsset);
39 Вызывает check(NewBank != nullptr || OldBank != nullptr)
43 Объявляет — const bool bIsSingleAsset = !NewBank || !OldBank || (NewBank->GetName() == OldBank->GetName());
45 Объявляет — FString BankName;
46 Если (NewBank)
48   Записывает в BankName значение NewBank->GetName()
50 Иначе
50   Если (OldBank)
52     Записывает в BankName значение OldBank->GetName()
54 Объявляет — const FText WindowTitle = bIsSingleAsset ? FText::Format(LOCTEXT("Conversation Diff", "{0} - Conversation Diff"), FText::FromString(BankName)) : LOCTEXT("NamelessConversationDiff", "Conversation Diff");
58 Объявляет — const TSharedPtr<SWindow> Window = SNew(SWindow) .Title(WindowTitle) .ClientSize(FVector2D(1000,800));
62 Вызывает Window->SetContent(SNew(SConversationDiff) .OldBank(OldBank) .NewBank(NewBank) .OldRevision(OldRevision) .NewRevision(NewRevision) .ShowAssetNames(!bIsSingleAsset) .OpenInDefaults(const_cast<FAssetTypeActions_ConversationDatabase*>(this), &FAssetTypeActions_ConversationDatabase::OpenInDefaults) )
71 Объявляет — TSharedPtr<SWindow> ActiveModal = FSlateApplication::Get().GetActiveModalWindow();
72 Если ( ActiveModal.IsValid() )
74   Вызывает FSlateApplication::Get().AddWindowAsNativeChild( Window.ToSharedRef(), ActiveModal.ToSharedRef() )
76 Иначе
78   Вызывает FSlateApplication::Get().AddWindow( Window.ToSharedRef() )
```

<a id="sym-227254"></a>

## FAssetTypeActions_ConversationDatabase::OpenInDefaults

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/AssetTypeActions_ConversationDatabase.cpp, строка 82 · function

```
void FAssetTypeActions_ConversationDatabase::OpenInDefaults(UConversationDatabase * OldBank,UConversationDatabase * NewBank) const
```

AST · строки 82–92

```
84 Объявляет — const FString OldTextFilename = DumpAssetToTempFile(OldBank);
85 Объявляет — const FString NewTextFilename = DumpAssetToTempFile(NewBank);
88 Объявляет — const FString DiffCommand = GetDefault<UEditorLoadingSavingSettings>()->TextDiffToolPath.FilePath;
90 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
91 Вызывает AssetToolsModule.Get().CreateDiffProcess(DiffCommand, OldTextFilename, NewTextFilename)
```

<a id="sym-227255"></a>

## FCommonConversationEditorModule::StartupModule

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/CommonConversationEditorModule.cpp, строка 12 · function

```
void FCommonConversationEditorModule::StartupModule()
```

AST · строки 12–25

```
14 Вызывает ItemDataAssetTypeActions.Add(MakeShared<FAssetTypeActions_ConversationDatabase>())
16 Объявляет — IAssetTools& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
17 Перебор — for (TSharedPtr<FAssetTypeActions_Base> AssetActionPtr : ItemDataAssetTypeActions)
19   Вызывает AssetToolsModule.RegisterAssetTypeActions(AssetActionPtr.ToSharedRef())
22 Объявляет — TArray<FCoreRedirect> Redirects;
23 Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Package, TEXT("/Script/CommonDialogueEditor"), TEXT("/Script/CommonConversationEditor"))
24 Вызывает FCoreRedirects::AddRedirectList(Redirects, TEXT("CommonConversationEditor"))
```

<a id="sym-227256"></a>

## FCommonConversationEditorModule::ShutdownModule

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/CommonConversationEditorModule.cpp, строка 27 · function

```
void FCommonConversationEditorModule::ShutdownModule()
```

AST · строки 27–42

```
30 Если (FModuleManager::Get().IsModuleLoaded("AssetTools"))
32   Объявляет — IAssetTools& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
33   Перебор — for (auto& AssetTypeAction : ItemDataAssetTypeActions)
35     Если (AssetTypeAction.IsValid())
37       Вызывает AssetToolsModule.UnregisterAssetTypeActions(AssetTypeAction.ToSharedRef())
41 Вызывает ItemDataAssetTypeActions.Empty()
```

<a id="sym-227257"></a>

## FConversationDebugger::FConversationDebugger

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 23 · function

```
FConversationDebugger::FConversationDebugger()
```

AST · строки 23–43

```
25 Записывает в TreeAsset значение NULL
26 Записывает в bIsPIEActive значение false
27 Записывает в bIsCurrentSubtree значение false
28 Записывает в StepForwardIntoIdx значение INDEX_NONE
29 Записывает в StepForwardOverIdx значение INDEX_NONE
30 Записывает в StepBackIntoIdx значение INDEX_NONE
31 Записывает в StepBackOverIdx значение INDEX_NONE
32 Записывает в StepOutIdx значение INDEX_NONE
33 Записывает в SavedTimestamp значение 0.0f
34 Записывает в CurrentTimestamp значение 0.0f
36 Вызывает FEditorDelegates::BeginPIE.AddRaw(this, &FConversationDebugger::OnBeginPIE)
37 Вызывает FEditorDelegates::EndPIE.AddRaw(this, &FConversationDebugger::OnEndPIE)
38 Вызывает FEditorDelegates::PausePIE.AddRaw(this, &FConversationDebugger::OnPausePIE)
40 Ветка препроцессора — #if USE_CONVERSATION_DEBUGGER
41   Операция — UConversationComponent::ActiveDebuggerCounter++
```

<a id="sym-227258"></a>

## FConversationDebugger::~FConversationDebugger

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 45 · function

```
FConversationDebugger::~FConversationDebugger()
```

AST · строки 45–58

```
47 Вызывает FEditorDelegates::BeginPIE.RemoveAll(this)
48 Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
49 Вызывает FEditorDelegates::PausePIE.RemoveAll(this)
50 Вызывает USelection::SelectObjectEvent.RemoveAll(this)
55 Ветка препроцессора — #if USE_CONVERSATION_DEBUGGER
56   Операция — UConversationComponent::ActiveDebuggerCounter--
```

<a id="sym-227259"></a>

## FConversationDebugger::CacheRootNode

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 60 · function

```
void FConversationDebugger::CacheRootNode()
```

AST · строки 60–75

```
61 Пустое тело функции.
```

<a id="sym-227260"></a>

## FConversationDebugger::Setup

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 77 · function

```
void FConversationDebugger::Setup(UConversationDatabase * InTreeAsset,TSharedRef<FConversationEditor> InEditorOwner)
```

AST · строки 77–97

```
79 Записывает в EditorOwner значение InEditorOwner
80 Записывает в TreeAsset значение InTreeAsset
81 Записывает в DebuggerInstanceIndex значение INDEX_NONE
82 Записывает в ActiveStepIndex значение 0
83 Записывает в LastValidStepId значение INDEX_NONE
84 Вызывает ActiveBreakpoints.Reset()
87 Вызывает CacheRootNode()
89 Ветка препроцессора — #if USE_CONVERSATION_DEBUGGER
90   Если (IsPIESimulating())
92     Вызывает OnBeginPIE(GEditor->bIsSimulatingInEditor)
94     Вызывает Refresh()
```

<a id="sym-227261"></a>

## FConversationDebugger::Refresh

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 99 · function

```
void FConversationDebugger::Refresh()
```

Передаёт управление CacheRootNode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 99–127

```
101 Вызывает CacheRootNode()
```

<a id="sym-227262"></a>

## FConversationDebugger::Tick

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 129 · function

```
void FConversationDebugger::Tick(float DeltaTime)
```

AST · строки 129–210

```
131 Если (TreeAsset == NULL || IsPlaySessionPaused())
133   Завершает вызов без значения
147 Ветка препроцессора — #if USE_CONVERSATION_DEBUGGER
148   Объявляет — TArray<uint16> EmptyPath;
150   Объявляет — int32 TestStepIndex = 0;
151   Цикл — for (int32 Idx = TreeInstance->DebuggerSteps.Num() - 1; Idx >= 0; Idx--)
153     Объявляет — const FConversationExecutionStep& Step = TreeInstance->DebuggerSteps[Idx];
154     Если (Step.StepIndex == LastValidStepId)
156       Записывает в TestStepIndex значение Idx
157       Выходит из ближайшего цикла или switch — break;
162   Цикл — for (int32 i = TestStepIndex; i < TreeInstance->DebuggerSteps.Num(); i++)
164     Объявляет — const FConversationExecutionStep& Step = TreeInstance->DebuggerSteps[i];
165     Если (Step.StepIndex > DisplayedStepIndex)
167       Записывает в ActiveStepIndex значение i
168       Записывает в LastValidStepId значение Step.StepIndex
170       Вызывает UpdateDebuggerInstance()
171       Вызывает UpdateAvailableActions()
173       Если (DebuggerInstanceIndex != INDEX_NONE)
175         Вызывает UpdateDebuggerViewOnStepChange()
177         Объявляет — const FConversationDebuggerInstance& ShowInstance = TreeInstance->DebuggerSteps[ActiveStepIndex].InstanceStack[DebuggerInstanceIndex];
178         Вызывает OnActiveNodeChanged(ShowInstance.ActivePath, HasContinuousPrevStep() ? TreeInstance->DebuggerSteps[ActiveStepIndex - 1].InstanceStack[DebuggerInstanceIndex].ActivePath : EmptyPath)
185     Если (IsPlaySessionPaused())
187       Выходит из ближайшего цикла или switch — break;
191   Вызывает UpdateDebuggerInstance()
192   Если (DebuggerInstanceIndex != INDEX_NONE)
194     Объявляет — const FConversationDebuggerInstance& ShowInstance = TreeInstance->DebuggerSteps[ActiveStepIndex].InstanceStack[DebuggerInstanceIndex];
196     Если (DisplayedStepIndex != TreeInstance->DebuggerSteps[ActiveStepIndex].StepIndex)
198       Вызывает UpdateAssetFlags(ShowInstance, RootNode.Get(), ActiveStepIndex)
202     Объявляет — TArray<FString> RuntimeDescriptions;
203     Вызывает TreeInstance->StoreDebuggerRuntimeValues(RuntimeDescriptions, ShowInstance.RootNode, DebuggerInstanceIndex)
205     Вызывает UpdateAssetRuntimeDescription(RuntimeDescriptions, RootNode.Get())
208   Вызывает UpdateDebuggerViewOnTick()
```

<a id="sym-227263"></a>

## FConversationDebugger::IsTickable

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 212 · function

```
bool FConversationDebugger::IsTickable() const
```

Возвращает результат IsDebuggerReady без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает IsDebuggerReady()
```

<a id="sym-227264"></a>

## FConversationDebugger::OnBeginPIE

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 217 · function

```
void FConversationDebugger::OnBeginPIE(const bool bIsSimulating)
```

AST · строки 217–240

```
219 Записывает в bIsPIEActive значение true
220 Если (EditorOwner.IsValid())
222   Объявляет — TSharedPtr<FConversationEditor> EditorOwnerPtr = EditorOwner.Pin();
223   Вызывает EditorOwnerPtr->RegenerateMenusAndToolbars()
227 Вызывает ActiveBreakpoints.Reset()
230 Вызывает FindMatchingTreeInstance()
233 Вызывает USelection::SelectObjectEvent.RemoveAll(this)
237 Вызывает USelection::SelectObjectEvent.AddRaw(this, &FConversationDebugger::OnObjectSelected)
```

<a id="sym-227265"></a>

## FConversationDebugger::OnEndPIE

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 242 · function

```
void FConversationDebugger::OnEndPIE(const bool bIsSimulating)
```

AST · строки 242–260

```
244 Записывает в bIsPIEActive значение false
245 Если (EditorOwner.IsValid())
247   Вызывает EditorOwner.Pin()->RegenerateMenusAndToolbars()
250 Вызывает USelection::SelectObjectEvent.RemoveAll(this)
254 Вызывает ClearDebuggerState()
255 Вызывает ActiveBreakpoints.Reset()
259 Вызывает UpdateDebuggerViewOnInstanceChange()
```

<a id="sym-227266"></a>

## FConversationDebugger::OnPausePIE

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 262 · function

```
void FConversationDebugger::OnPausePIE(const bool bIsSimulating)
```

AST · строки 262–277

```
264 Ветка препроцессора — #if USE_CONVERSATION_DEBUGGER
266   Объявляет — TSharedPtr<FConversationEditor> EditorOwnerPin = EditorOwner.Pin();
267   Если (EditorOwnerPin.IsValid() && TreeInstance.IsValid() && TreeInstance->DebuggerSteps.IsValidIndex(ActiveStepIndex))
269     Объявляет — const FConversationExecutionStep& StepInfo = TreeInstance->DebuggerSteps[ActiveStepIndex];
270     Объявляет — const int32 LastInstanceIndex = StepInfo.InstanceStack.Num() - 1;
271     Если (StepInfo.InstanceStack.IsValidIndex(LastInstanceIndex) && StepInfo.InstanceStack[LastInstanceIndex].TreeAsset != TreeAsset)
273       Вызывает EditorOwnerPin->DebuggerSwitchAsset(StepInfo.InstanceStack[LastInstanceIndex].TreeAsset)
```

<a id="sym-227267"></a>

## FConversationDebugger::OnObjectSelected

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 279 · function

```
void FConversationDebugger::OnObjectSelected(UObject * Object)
```

AST · строки 279–292

```
280 Пустое тело функции.
```

<a id="sym-227268"></a>

## FConversationDebugger::OnAIDebugSelected

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 294 · function

```
void FConversationDebugger::OnAIDebugSelected(const APawn * Pawn)
```

AST · строки 294–304

```
295 Пустое тело функции.
```

<a id="sym-227269"></a>

## FConversationDebugger::ClearDebuggerState

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 322 · function

```
void FConversationDebugger::ClearDebuggerState(bool bKeepSubtree)
```

AST · строки 322–335

```
323 Пустое тело функции.
```

<a id="sym-227270"></a>

## FConversationDebugger::UpdateDebuggerInstance

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 337 · function

```
void FConversationDebugger::UpdateDebuggerInstance()
```

AST · строки 337–367

```
339 Ветка препроцессора — #if 0
340   Объявляет — int32 PrevStackIndex = DebuggerInstanceIndex;
341   Записывает в DebuggerInstanceIndex значение INDEX_NONE
343   Если (TreeInstance.IsValid())
345     Ветка препроцессора — #if USE_CONVERSATION_DEBUGGER
346       Если (TreeInstance->DebuggerSteps.IsValidIndex(ActiveStepIndex))
348         Объявляет — const FConversationExecutionStep& StepInfo = TreeInstance->DebuggerSteps[ActiveStepIndex];
349         Цикл — for (int32 i = 0; i < StepInfo.InstanceStack.Num(); i++)
351           Если (StepInfo.InstanceStack[i].TreeAsset == TreeAsset)
353             Записывает в DebuggerInstanceIndex значение i
354             Выходит из ближайшего цикла или switch — break;
359     Вызывает UpdateCurrentSubtree()
362   Если (DebuggerInstanceIndex != PrevStackIndex)
364     Вызывает UpdateDebuggerViewOnInstanceChange()
```

<a id="sym-227271"></a>

## FConversationDebugger::SetCompositeDecoratorFlags

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 425 · function

```
void FConversationDebugger::SetCompositeDecoratorFlags(const struct FConversationDebuggerInstance & Data,class UConversationGraphNode_CompositeDecorator * Node)
```

AST · строки 425–474

```
426 Пустое тело функции.
```

<a id="sym-227272"></a>

## FConversationDebugger::UpdateAssetFlags

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 476 · function

```
void FConversationDebugger::UpdateAssetFlags(const struct FConversationDebuggerInstance & Data,class UConversationGraphNode * Node,int32 StepIdx)
```

AST · строки 476–555

```
477 Пустое тело функции.
```

<a id="sym-227273"></a>

## FConversationDebugger::UpdateAssetRuntimeDescription

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 557 · function

```
void FConversationDebugger::UpdateAssetRuntimeDescription(const TArray<FString> & RuntimeDescriptions,class UConversationGraphNode * Node)
```

AST · строки 557–613

```
558 Пустое тело функции.
```

<a id="sym-227274"></a>

## FConversationDebugger::CollectBreakpointsFromAsset

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 638 · function

```
void FConversationDebugger::CollectBreakpointsFromAsset(class UConversationGraphNode * Node)
```

AST · строки 638–668

```
639 Пустое тело функции.
```

<a id="sym-227275"></a>

## FConversationDebugger::FindLockedDebugActor

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 709 · function

```
void FConversationDebugger::FindLockedDebugActor(UWorld * World)
```

AST · строки 709–738

```
711 Ветка препроцессора — #if 0
712   Объявляет — APlayerController* LocalPC = GEngine->GetFirstLocalPlayerController(World);
713   Если (LocalPC && LocalPC->GetHUD() && LocalPC->GetPawnOrSpectator())
715     Объявляет — APawn* SelectedPawn = NULL;
716     Ветка препроцессора — #if WITH_ENGINE
717       Объявляет — const UEditorEngine* EEngine = Cast<UEditorEngine>(GEngine);
718       Цикл — for (FSelectionIterator It = EEngine->GetSelectedActorIterator(); It; ++It)
720         Записывает в SelectedPawn значение Cast<APawn>(*It)
721         Если (SelectedPawn)
723           Выходит из ближайшего цикла или switch — break;
728     Объявляет — UConversationComponent* TestInstance = FindInstanceInActor((APawn*)SelectedPawn);
729     Если (TestInstance)
731       Записывает в TreeInstance значение TestInstance
732       Ветка препроцессора — #if USE_CONVERSATION_DEBUGGER
733         Записывает в ActiveStepIndex значение TestInstance->DebuggerSteps.Num() - 1
```

<a id="sym-227276"></a>

## FConversationDebugger::FindMatchingTreeInstance

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 740 · function

```
void FConversationDebugger::FindMatchingTreeInstance()
```

AST · строки 740–799

```
742 Ветка препроцессора — #if 0
743   Вызывает KnownInstances.Reset()
746   Объявляет — UWorld* PlayWorld = nullptr;
747   Перебор — for (const FWorldContext& PieContext : GEditor->GetWorldContexts())
749     Если (PieContext.WorldType == EWorldType::PIE && PieContext.World() != nullptr)
751       Если (PieContext.RunAsDedicated)
753         Записывает в PlayWorld значение PieContext.World()
754         Выходит из ближайшего цикла или switch — break;
756       Иначе
756         Если (!PlayWorld)
758           Записывает в PlayWorld значение PieContext.World()
764   Если (PlayWorld == NULL)
766     Завершает вызов без значения
769   Объявляет — UConversationComponent* MatchingComp = NULL;
770   Цикл — for (FActorIterator It(PlayWorld); It; ++It)
772     Объявляет — AActor* TestActor = *It;
773     Объявляет — UConversationComponent* TestComp = TestActor ? TestActor->FindComponentByClass<UConversationComponent>() : nullptr;
775     Если (TestComp)
777       Вызывает KnownInstances.Add(TestComp)
779       Объявляет — const int32 MatchingIdx = FindMatchingDebuggerStack(*TestComp);
780       Если (MatchingIdx != INDEX_NONE)
782         Записывает в MatchingComp значение TestComp
784         Если (TestActor->IsSelected())
786           Записывает в TreeInstance значение TestComp
787           Завершает вызов без значения
793   Если (MatchingComp != TreeInstance)
795     Записывает в TreeInstance значение MatchingComp
796     Вызывает UpdateDebuggerViewOnInstanceChange()
```

<a id="sym-227277"></a>

## FConversationDebugger::IsDebuggerReady

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 801 · function

```
bool FConversationDebugger::IsDebuggerReady() const
```

AST · строки 801–804

```
803 Возвращает bIsPIEActive
```

<a id="sym-227278"></a>

## FConversationDebugger::IsDebuggerRunning

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 806 · function

```
bool FConversationDebugger::IsDebuggerRunning() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 806–810

```
809 Возвращает false
```

<a id="sym-227279"></a>

## FConversationDebugger::IsShowingCurrentState

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 812 · function

```
bool FConversationDebugger::IsShowingCurrentState() const
```

AST · строки 812–822

```
814 Ветка препроцессора — #if USE_CONVERSATION_DEBUGGER
815   Если (TreeInstance.IsValid() && TreeInstance->DebuggerSteps.Num())
817     Возвращает (TreeInstance->DebuggerSteps.Num() - 1) == ActiveStepIndex
821 Возвращает false
```

<a id="sym-227280"></a>

## FConversationDebugger::GetShownStateIndex

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 824 · function

```
int32 FConversationDebugger::GetShownStateIndex() const
```

AST · строки 824–834

```
826 Ветка препроцессора — #if USE_CONVERSATION_DEBUGGER
827   Если (TreeInstance.IsValid())
829     Возвращает (TreeInstance->DebuggerSteps.Num() - 1) - ActiveStepIndex
833 Возвращает 0
```

<a id="sym-227281"></a>

## FConversationDebugger::StepForwardInto

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 836 · function

```
void FConversationDebugger::StepForwardInto()
```

AST · строки 836–841

```
838 Ветка препроцессора — #if USE_CONVERSATION_DEBUGGER
839   Вызывает UpdateCurrentStep(ActiveStepIndex, StepForwardIntoIdx)
```

<a id="sym-227282"></a>

## ForEachGameWorld

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 843 · function

```
void ForEachGameWorld(const TFunction<void (UWorld *)> & Func)
```

AST · строки 843–853

```
845 Перебор — for (const FWorldContext& PieContext : GUnrealEd->GetWorldContexts())
847   Объявляет — UWorld* PlayWorld = PieContext.World();
848   Если (PlayWorld && PlayWorld->IsGameWorld())
850     Вызывает Func(PlayWorld)
```

<a id="sym-227283"></a>

## AreAllGameWorldPaused

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 855 · function

```
bool AreAllGameWorldPaused()
```

AST · строки 855–863

```
857 Объявляет — bool bPaused = true;
858 Вызывает ForEachGameWorld([&](UWorld* World) { bPaused = bPaused && World->bDebugPauseExecution; })
862 Возвращает bPaused
```

<a id="sym-227284"></a>

## AreAllGameWorldPaused::__anon6637a0bb0102

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 859 · function

```
AreAllGameWorldPaused::__anon6637a0bb0102(UWorld* World)
```

Лямбда AST · строки 859–861

```
858 Захват лямбды — [&]
860 Записывает в bPaused значение bPaused && World->bDebugPauseExecution
```

<a id="sym-227285"></a>

## FConversationDebugger::CanStepForwardInto

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 865 · function

```
bool FConversationDebugger::CanStepForwardInto() const
```

AST · строки 865–868

```
867 Возвращает AreAllGameWorldPaused() && (StepForwardIntoIdx != INDEX_NONE)
```

<a id="sym-227286"></a>

## FConversationDebugger::StepForwardOver

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 870 · function

```
void FConversationDebugger::StepForwardOver()
```

AST · строки 870–875

```
872 Ветка препроцессора — #if USE_CONVERSATION_DEBUGGER
873   Вызывает UpdateCurrentStep(ActiveStepIndex, StepForwardOverIdx)
```

<a id="sym-227287"></a>

## FConversationDebugger::CanStepForwardOver

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 877 · function

```
bool FConversationDebugger::CanStepForwardOver() const
```

AST · строки 877–880

```
879 Возвращает AreAllGameWorldPaused() && (StepForwardOverIdx != INDEX_NONE)
```

<a id="sym-227288"></a>

## FConversationDebugger::StepOut

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 882 · function

```
void FConversationDebugger::StepOut()
```

AST · строки 882–887

```
884 Ветка препроцессора — #if USE_CONVERSATION_DEBUGGER
885   Вызывает UpdateCurrentStep(ActiveStepIndex, StepOutIdx)
```

<a id="sym-227289"></a>

## FConversationDebugger::CanStepOut

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 889 · function

```
bool FConversationDebugger::CanStepOut() const
```

AST · строки 889–892

```
891 Возвращает AreAllGameWorldPaused() && (StepOutIdx != INDEX_NONE)
```

<a id="sym-227290"></a>

## FConversationDebugger::StepBackInto

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 894 · function

```
void FConversationDebugger::StepBackInto()
```

AST · строки 894–899

```
896 Ветка препроцессора — #if USE_CONVERSATION_DEBUGGER
897   Вызывает UpdateCurrentStep(ActiveStepIndex, StepBackIntoIdx)
```

<a id="sym-227291"></a>

## FConversationDebugger::CanStepBackInto

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 901 · function

```
bool FConversationDebugger::CanStepBackInto() const
```

AST · строки 901–904

```
903 Возвращает AreAllGameWorldPaused() && (StepBackIntoIdx != INDEX_NONE)
```

<a id="sym-227292"></a>

## FConversationDebugger::StepBackOver

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 906 · function

```
void FConversationDebugger::StepBackOver()
```

AST · строки 906–911

```
908 Ветка препроцессора — #if USE_CONVERSATION_DEBUGGER
909   Вызывает UpdateCurrentStep(ActiveStepIndex, StepBackOverIdx)
```

<a id="sym-227293"></a>

## FConversationDebugger::CanStepBackOver

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 913 · function

```
bool FConversationDebugger::CanStepBackOver() const
```

AST · строки 913–916

```
915 Возвращает AreAllGameWorldPaused() && (StepBackOverIdx != INDEX_NONE)
```

<a id="sym-227294"></a>

## FConversationDebugger::UpdateCurrentStep

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 918 · function

```
void FConversationDebugger::UpdateCurrentStep(int32 PrevStepIdx,int32 NewStepIdx)
```

AST · строки 918–961

```
920 Ветка препроцессора — #if USE_CONVERSATION_DEBUGGER
921   Если (TreeInstance.IsValid() && TreeInstance->DebuggerSteps.IsValidIndex(NewStepIdx))
923     Объявляет — const int32 CurInstaceIdx = FindActiveInstanceIdx(PrevStepIdx);
924     Объявляет — const int32 NewInstanceIdx = FindActiveInstanceIdx(NewStepIdx);
926     Объявляет — const FConversationExecutionStep& CurStepInfo = TreeInstance->DebuggerSteps[PrevStepIdx];
927     Объявляет — const FConversationExecutionStep& NewStepInfo = TreeInstance->DebuggerSteps[NewStepIdx];
929     Записывает в ActiveStepIndex значение NewStepIdx
931     Если (NewInstanceIdx != INDEX_NONE && NewStepInfo.InstanceStack[NewInstanceIdx].TreeAsset != TreeAsset)
933       Если (CurInstaceIdx != NewInstanceIdx || CurStepInfo.InstanceStack[CurInstaceIdx].TreeAsset != NewStepInfo.InstanceStack[NewInstanceIdx].TreeAsset)
936         Если (EditorOwner.IsValid())
938           Вызывает EditorOwner.Pin()->DebuggerSwitchAsset(NewStepInfo.InstanceStack[NewInstanceIdx].TreeAsset)
940         Вызывает UpdateCurrentSubtree()
944     Если (NewStepInfo.InstanceStack.IsValidIndex(DebuggerInstanceIndex))
946       Объявляет — const FConversationDebuggerInstance& ShowInstance = NewStepInfo.InstanceStack[DebuggerInstanceIndex];
947       Вызывает UpdateAssetFlags(ShowInstance, RootNode.Get(), ActiveStepIndex)
949     Иначе
951       Записывает в ActiveStepIndex значение INDEX_NONE
953       Объявляет — FConversationDebuggerInstance EmptyData;
954       Вызывает UpdateAssetFlags(EmptyData, RootNode.Get(), INDEX_NONE)
957     Вызывает UpdateDebuggerViewOnStepChange()
958     Вызывает UpdateAvailableActions()
```

<a id="sym-227295"></a>

## FConversationDebugger::HasContinuousNextStep

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 963 · function

```
bool FConversationDebugger::HasContinuousNextStep() const
```

AST · строки 963–980

```
965 Ветка препроцессора — #if USE_CONVERSATION_DEBUGGER
966   Если (TreeInstance.IsValid() && TreeInstance->DebuggerSteps.IsValidIndex(ActiveStepIndex + 1))
968     Объявляет — const FConversationExecutionStep& NextStepInfo = TreeInstance->DebuggerSteps[ActiveStepIndex + 1];
969     Объявляет — const FConversationExecutionStep& CurStepInfo = TreeInstance->DebuggerSteps[ActiveStepIndex];
971     Если (CurStepInfo.InstanceStack.IsValidIndex(DebuggerInstanceIndex) && CurStepInfo.InstanceStack.Num() == NextStepInfo.InstanceStack.Num() && CurStepInfo.InstanceStack[DebuggerInstanceIndex].TreeAsset == NextStepInfo.InstanceStack[DebuggerInstanceIndex].TreeAsset)
975       Возвращает true
979 Возвращает false
```

<a id="sym-227296"></a>

## FConversationDebugger::HasContinuousPrevStep

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 982 · function

```
bool FConversationDebugger::HasContinuousPrevStep() const
```

AST · строки 982–999

```
984 Ветка препроцессора — #if USE_CONVERSATION_DEBUGGER
985   Если (TreeInstance.IsValid() && TreeInstance->DebuggerSteps.IsValidIndex(ActiveStepIndex - 1))
987     Объявляет — const FConversationExecutionStep& PrevStepInfo = TreeInstance->DebuggerSteps[ActiveStepIndex - 1];
988     Объявляет — const FConversationExecutionStep& CurStepInfo = TreeInstance->DebuggerSteps[ActiveStepIndex];
990     Если (CurStepInfo.InstanceStack.IsValidIndex(DebuggerInstanceIndex) && CurStepInfo.InstanceStack.Num() == PrevStepInfo.InstanceStack.Num() && CurStepInfo.InstanceStack[DebuggerInstanceIndex].TreeAsset == PrevStepInfo.InstanceStack[DebuggerInstanceIndex].TreeAsset)
994       Возвращает true
998 Возвращает false
```

<a id="sym-227297"></a>

## FConversationDebugger::OnActiveNodeChanged

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 1001 · function

```
void FConversationDebugger::OnActiveNodeChanged(const TArray<uint16> & ActivePath,const TArray<uint16> & PrevStepPath)
```

AST · строки 1001–1033

```
1003 Объявляет — bool bShouldPause = false;
1004 Записывает в StoppedOnBreakpointExecutionIndex значение MAX_uint16
1010 Цикл — for (int32 i = 0; i < ActivePath.Num(); i++)
1012   Объявляет — const uint16 TestExecutionIndex = ActivePath[i];
1013   Если (!PrevStepPath.Contains(TestExecutionIndex))
1015     Если (ActiveBreakpoints.Contains(TestExecutionIndex))
1017       Записывает в bShouldPause значение true
1018       Записывает в StoppedOnBreakpointExecutionIndex значение TestExecutionIndex
1019       Выходит из ближайшего цикла или switch — break;
1024 Если (bShouldPause)
1026   Если (EditorOwner.IsValid())
1028     Вызывает EditorOwner.Pin()->FocusWindow(TreeAsset)
1031   Вызывает PausePlaySession()
```

<a id="sym-227298"></a>

## FConversationDebugger::StopPlaySession

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 1035 · function

```
void FConversationDebugger::StopPlaySession()
```

AST · строки 1035–1048

```
1037 Если (GUnrealEd->PlayWorld)
1039   Вызывает GEditor->RequestEndPlayMap()
1043   Если (FSlateApplication::Get().InKismetDebuggingMode())
1045     Вызывает FSlateApplication::Get().LeaveDebuggingMode()
```

<a id="sym-227299"></a>

## FConversationDebugger::PausePlaySession

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 1050 · function

```
void FConversationDebugger::PausePlaySession()
```

AST · строки 1050–1056

```
1052 Если (GUnrealEd->SetPIEWorldsPaused(true))
1054   Вызывает GUnrealEd->PlaySessionPaused()
```

<a id="sym-227300"></a>

## FConversationDebugger::ResumePlaySession

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 1058 · function

```
void FConversationDebugger::ResumePlaySession()
```

AST · строки 1058–1071

```
1060 Если (GUnrealEd->SetPIEWorldsPaused(false))
1064   Если (FSlateApplication::Get().InKismetDebuggingMode())
1066     Вызывает FSlateApplication::Get().LeaveDebuggingMode()
1069   Вызывает GUnrealEd->PlaySessionResumed()
```

<a id="sym-227301"></a>

## FConversationDebugger::IsPlaySessionPaused

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 1073 · function

```
bool FConversationDebugger::IsPlaySessionPaused()
```

Возвращает результат AreAllGameWorldPaused без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1073–1076

```
1075 Возвращает AreAllGameWorldPaused()
```

<a id="sym-227302"></a>

## FConversationDebugger::IsPlaySessionRunning

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 1078 · function

```
bool FConversationDebugger::IsPlaySessionRunning()
```

AST · строки 1078–1081

```
1080 Возвращает !AreAllGameWorldPaused()
```

<a id="sym-227303"></a>

## FConversationDebugger::IsPIESimulating

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 1083 · function

```
bool FConversationDebugger::IsPIESimulating()
```

AST · строки 1083–1086

```
1085 Возвращает GEditor->bIsSimulatingInEditor || GEditor->PlayWorld
```

<a id="sym-227304"></a>

## FConversationDebugger::IsPIENotSimulating

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 1088 · function

```
bool FConversationDebugger::IsPIENotSimulating()
```

AST · строки 1088–1091

```
1090 Возвращает !GEditor->bIsSimulatingInEditor && (GEditor->PlayWorld == NULL)
```

<a id="sym-227305"></a>

## FConversationDebugger::OnBreakpointAdded

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 1093 · function

```
void FConversationDebugger::OnBreakpointAdded(class UConversationGraphNode * Node)
```

AST · строки 1093–1103

```
1094 Пустое тело функции.
```

<a id="sym-227306"></a>

## FConversationDebugger::OnBreakpointRemoved

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 1105 · function

```
void FConversationDebugger::OnBreakpointRemoved(class UConversationGraphNode * Node)
```

AST · строки 1105–1115

```
1106 Пустое тело функции.
```

<a id="sym-227307"></a>

## FConversationDebugger::UpdateDebuggerViewOnInstanceChange

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 1117 · function

```
void FConversationDebugger::UpdateDebuggerViewOnInstanceChange()
```

AST · строки 1117–1143

```
1119 Ветка препроцессора — #if USE_CONVERSATION_DEBUGGER
1120   Объявляет — UBlackboardData* BBAsset = EditorOwner.IsValid() ? EditorOwner.Pin()->GetBlackboardData() : nullptr;
1121   Если (TreeInstance.IsValid() && TreeInstance->DebuggerSteps.IsValidIndex(ActiveStepIndex) && TreeInstance->DebuggerSteps[ActiveStepIndex].InstanceStack.IsValidIndex(DebuggerInstanceIndex))
1125     Объявляет — const FConversationDebuggerInstance& ShowInstance = TreeInstance->DebuggerSteps[ActiveStepIndex].InstanceStack[DebuggerInstanceIndex];
1126     Если (ShowInstance.TreeAsset)
1128       Записывает в BBAsset значение ShowInstance.TreeAsset->BlackboardAsset
1132   Вызывает OnDebuggedBlackboardChangedEvent.Broadcast(BBAsset)
1134   Если (DebuggerInstanceIndex != INDEX_NONE)
1136     Вызывает Refresh()
1138   Иначе
1140     Вызывает ClearDebuggerState(/*bKeepSubtreeData=*/true)
```

<a id="sym-227308"></a>

## FConversationDebugger::UpdateDebuggerViewOnStepChange

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 1145 · function

```
void FConversationDebugger::UpdateDebuggerViewOnStepChange()
```

AST · строки 1145–1158

```
1147 Ветка препроцессора — #if USE_CONVERSATION_DEBUGGER
1148   Если (IsDebuggerRunning() && TreeInstance.IsValid() && TreeInstance->DebuggerSteps.IsValidIndex(ActiveStepIndex))
1152     Объявляет — const FConversationExecutionStep& ShowStep = TreeInstance->DebuggerSteps[ActiveStepIndex];
1154     Записывает в SavedTimestamp значение ShowStep.TimeStamp
1155     Записывает в SavedValues значение ShowStep.BlackboardValues
```

<a id="sym-227309"></a>

## FConversationDebugger::UpdateDebuggerViewOnTick

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 1160 · function

```
void FConversationDebugger::UpdateDebuggerViewOnTick()
```

AST · строки 1160–1171

```
1162 Ветка препроцессора — #if USE_CONVERSATION_DEBUGGER
1163   Если (IsDebuggerRunning() && TreeInstance.IsValid())
1165     Объявляет — const float GameTime = GEditor && GEditor->PlayWorld ? GEditor->PlayWorld->GetTimeSeconds() : 0.0f;
1166     Записывает в CurrentTimestamp значение GameTime
1168     Вызывает TreeInstance->StoreDebuggerBlackboard(CurrentValues)
```

<a id="sym-227310"></a>

## FConversationDebugger::FindValueForKey

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 1173 · function

```
FText FConversationDebugger::FindValueForKey(const FName & InKeyName,bool bUseCurrentState) const
```

AST · строки 1173–1202

```
1175 Ветка препроцессора — #if USE_CONVERSATION_DEBUGGER
1176   Если (IsDebuggerRunning() && TreeInstance.IsValid())
1179     Объявляет — const TMap<FName, FString>* MapToQuery = nullptr;
1180     Если (bUseCurrentState)
1182       Записывает в MapToQuery значение &CurrentValues
1184     Иначе
1184       Если (TreeInstance->DebuggerSteps.IsValidIndex(ActiveStepIndex))
1186         Записывает в MapToQuery значение &TreeInstance->DebuggerSteps[ActiveStepIndex].BlackboardValues
1189     Если (MapToQuery != nullptr)
1191       Объявляет — const FString* FindValue = MapToQuery->Find(InKeyName);
1192       Если (FindValue != nullptr)
1194         Возвращает FText::FromString(*FindValue)
1199   Возвращает FText()
1201 Возвращает FText()
```

<a id="sym-227311"></a>

## FConversationDebugger::GetTimeStamp

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 1204 · function

```
float FConversationDebugger::GetTimeStamp(bool bUseCurrentState) const
```

Выбирает возвращаемое выражение по условию bUseCurrentState. При истинном условии вычисляется CurrentTimestamp, при ложном — SavedTimestamp.

AST · строки 1204–1207

```
1206 Возвращает bUseCurrentState ? CurrentTimestamp : SavedTimestamp
```

<a id="sym-227312"></a>

## FConversationDebugger::GetDebuggedInstanceDesc

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 1209 · function

```
FString FConversationDebugger::GetDebuggedInstanceDesc() const
```

AST · строки 1209–1214

```
1213 Возвращает NSLOCTEXT("BlueprintEditor", "DebugActorNothingSelected", "No debug object selected").ToString()
```

<a id="sym-227313"></a>

## FConversationDebugger::InitializeFromParent

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 1279 · function

```
void FConversationDebugger::InitializeFromParent(class FConversationDebugger * ParentDebugger)
```

AST · строки 1279–1298

```
1281 Вызывает ClearDebuggerState()
1283 Ветка препроцессора — #if USE_CONVERSATION_DEBUGGER
1284   Записывает в TreeInstance значение ParentDebugger->TreeInstance
1285   Записывает в ActiveStepIndex значение ParentDebugger->ActiveStepIndex
1287   Вызывает UpdateDebuggerInstance()
1288   Вызывает UpdateAvailableActions()
1290   Если (TreeInstance.IsValid() && TreeInstance->DebuggerSteps.IsValidIndex(ActiveStepIndex) && TreeInstance->DebuggerSteps[ActiveStepIndex].InstanceStack.IsValidIndex(DebuggerInstanceIndex))
1294     Объявляет — const FConversationDebuggerInstance& ShowInstance = TreeInstance->DebuggerSteps[ActiveStepIndex].InstanceStack[DebuggerInstanceIndex];
1295     Вызывает UpdateAssetFlags(ShowInstance, RootNode.Get(), ActiveStepIndex)
```

<a id="sym-227314"></a>

## FConversationDebugger::FindActiveInstanceIdx

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 1300 · function

```
int32 FConversationDebugger::FindActiveInstanceIdx(int32 StepIdx) const
```

AST · строки 1300–1314

```
1302 Ветка препроцессора — #if USE_CONVERSATION_DEBUGGER
1303   Объявляет — const FConversationExecutionStep& StepInfo = TreeInstance->DebuggerSteps[StepIdx];
1304   Цикл — for (int32 i = StepInfo.InstanceStack.Num() - 1; i >= 0; i--)
1306     Если (StepInfo.InstanceStack[i].IsValid())
1308       Возвращает i
1313 Возвращает INDEX_NONE
```

<a id="sym-227315"></a>

## FConversationDebugger::UpdateCurrentSubtree

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 1316 · function

```
void FConversationDebugger::UpdateCurrentSubtree()
```

AST · строки 1316–1331

```
1318 Записывает в bIsCurrentSubtree значение false
1320 Ветка препроцессора — #if USE_CONVERSATION_DEBUGGER
1321   Если (TreeInstance->DebuggerSteps.IsValidIndex(ActiveStepIndex))
1323     Объявляет — const FConversationExecutionStep& StepInfo = TreeInstance->DebuggerSteps[ActiveStepIndex];
1327     Записывает в bIsCurrentSubtree значение ((DebuggerInstanceIndex == 0) || (StepInfo.InstanceStack.IsValidIndex(DebuggerInstanceIndex) && StepInfo.InstanceStack[DebuggerInstanceIndex].IsValid())) && (!StepInfo.InstanceStack.IsValidIndex(DebuggerInstanceIndex + 1) || !StepInfo.InstanceStack[DebuggerInstanceIndex + 1].IsValid())
```

<a id="sym-227316"></a>

## FConversationDebugger::UpdateAvailableActions

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.cpp, строка 1348 · function

```
void FConversationDebugger::UpdateAvailableActions()
```

AST · строки 1348–1427

```
1350 Записывает в StepForwardIntoIdx значение INDEX_NONE
1351 Записывает в StepForwardOverIdx значение INDEX_NONE
1352 Записывает в StepBackIntoIdx значение INDEX_NONE
1353 Записывает в StepBackOverIdx значение INDEX_NONE
1354 Записывает в StepOutIdx значение INDEX_NONE
1356 Ветка препроцессора — #if USE_CONVERSATION_DEBUGGER
1357   Объявляет — UConversationComponent* TreeInstancePtr = TreeInstance.Get();
1358   Если (TreeInstancePtr && TreeInstancePtr->DebuggerSteps.IsValidIndex(ActiveStepIndex) && DebuggerInstanceIndex >= 0)
1360     Объявляет — const FConversationExecutionStep& CurStepInfo = TreeInstancePtr->DebuggerSteps[ActiveStepIndex];
1362     Если (TreeInstancePtr->DebuggerSteps.IsValidIndex(ActiveStepIndex - 1))
1364       Записывает в StepBackIntoIdx значение ActiveStepIndex - 1
1367     Если (TreeInstancePtr->DebuggerSteps.IsValidIndex(ActiveStepIndex + 1))
1369       Записывает в StepForwardIntoIdx значение ActiveStepIndex + 1
1372     Объявляет — UConversationDatabase* CurTree = CurStepInfo.InstanceStack.IsValidIndex(DebuggerInstanceIndex) ? CurStepInfo.InstanceStack[DebuggerInstanceIndex].TreeAsset : NULL;
1374     Объявляет — const int32 CurStepInstances = DebuggerInstanceIndex + 1;
1376     Цикл — for (int32 TestStepIndex = ActiveStepIndex - 1; TestStepIndex >= 0; TestStepIndex--)
1378       Объявляет — const FConversationExecutionStep& TestStepInfo = TreeInstancePtr->DebuggerSteps[TestStepIndex];
1379       Объявляет — UConversationDatabase* TestTree = NULL;
1380       Объявляет — const int32 TestStepInstances = GetNumActiveInstances(TestStepInfo, TestTree);
1382       Записывает в StepBackOverIdx значение TestStepIndex
1385       Если (TestStepInstances <= CurStepInstances || TestStepInfo.InstanceStack[DebuggerInstanceIndex].TreeAsset != CurStepInfo.InstanceStack[DebuggerInstanceIndex].TreeAsset)
1388         Выходит из ближайшего цикла или switch — break;
1392     Цикл — for (int32 TestStepIndex = ActiveStepIndex + 1; TestStepIndex < TreeInstancePtr->DebuggerSteps.Num(); TestStepIndex++)
1394       Объявляет — const FConversationExecutionStep& TestStepInfo = TreeInstancePtr->DebuggerSteps[TestStepIndex];
1395       Объявляет — UConversationDatabase* TestTree = NULL;
1396       Объявляет — int32 TestStepInstances = GetNumActiveInstances(TestStepInfo, TestTree);
1398       Записывает в StepForwardOverIdx значение TestStepIndex
1401       Если (TestStepInstances <= CurStepInstances || TestStepInfo.InstanceStack[DebuggerInstanceIndex].TreeAsset != CurStepInfo.InstanceStack[DebuggerInstanceIndex].TreeAsset)
1404         Выходит из ближайшего цикла или switch — break;
1408     Если (CurStepInfo.InstanceStack.IsValidIndex(DebuggerInstanceIndex) && CurStepInfo.InstanceStack[DebuggerInstanceIndex].ActivePath.Num())
1410       Цикл — for (int32 TestStepIndex = ActiveStepIndex + 1; TestStepIndex < TreeInstancePtr->DebuggerSteps.Num(); TestStepIndex++)
1412         Объявляет — const FConversationExecutionStep& TestStepInfo = TreeInstancePtr->DebuggerSteps[TestStepIndex];
1413         Объявляет — UConversationDatabase* TestTree = NULL;
1414         Объявляет — int32 TestStepInstances = GetNumActiveInstances(TestStepInfo, TestTree);
1416         Если (TestStepInstances < CurStepInstances || TestStepInfo.InstanceStack[DebuggerInstanceIndex].TreeAsset != CurStepInfo.InstanceStack[DebuggerInstanceIndex].TreeAsset)
1420           Записывает в StepOutIdx значение TestStepIndex
1421           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-227317"></a>

## FConversationDebugger::FConversationDebugger

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 23 · prototype

```
FConversationDebugger::FConversationDebugger()
```

[Разбор связанной реализации](symbols-0228.md#sym-227257)

<a id="sym-227318"></a>

## FConversationDebugger::~FConversationDebugger

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 24 · prototype

```
FConversationDebugger::~FConversationDebugger()
```

[Разбор связанной реализации](symbols-0228.md#sym-227258)

<a id="sym-227319"></a>

## FConversationDebugger::Tick

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 26 · prototype

```
void FConversationDebugger::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0228.md#sym-227262)

<a id="sym-227320"></a>

## FConversationDebugger::IsTickable

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 27 · prototype

```
bool FConversationDebugger::IsTickable() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227263)

<a id="sym-227321"></a>

## FConversationDebugger::IsTickableWhenPaused

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 28 · function

```
bool FConversationDebugger::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-227322"></a>

## FConversationDebugger::IsTickableInEditor

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 29 · function

```
bool FConversationDebugger::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-227323"></a>

## FConversationDebugger::GetStatId

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 30 · function

```
TStatId FConversationDebugger::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FConversationEditorTickHelper, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 30–30

```
30 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FConversationEditorTickHelper, STATGROUP_Tickables)
```

<a id="sym-227324"></a>

## FConversationDebugger::Refresh

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 33 · prototype

```
void FConversationDebugger::Refresh()
```

[Разбор связанной реализации](symbols-0228.md#sym-227261)

Комментарий исходника

```
Refresh the debugging information we are displaying (only when paused, as Tick() updates when running)
```

<a id="sym-227325"></a>

## FConversationDebugger::Setup

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 35 · prototype

```
void FConversationDebugger::Setup(UConversationDatabase * InTreeAsset,TSharedRef<class FConversationEditor> InEditorOwner)
```

[Разбор связанной реализации](symbols-0228.md#sym-227260)

<a id="sym-227326"></a>

## FConversationDebugger::CacheRootNode

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 38 · prototype

```
void FConversationDebugger::CacheRootNode()
```

[Разбор связанной реализации](symbols-0228.md#sym-227259)

Комментарий исходника

```
Store the root node for easy access if we have not already
```

<a id="sym-227327"></a>

## FConversationDebugger::IsDebuggerReady

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 40 · prototype

```
bool FConversationDebugger::IsDebuggerReady() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227277)

<a id="sym-227328"></a>

## FConversationDebugger::IsDebuggerRunning

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 41 · prototype

```
bool FConversationDebugger::IsDebuggerRunning() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227278)

<a id="sym-227329"></a>

## FConversationDebugger::IsShowingCurrentState

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 42 · prototype

```
bool FConversationDebugger::IsShowingCurrentState() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227279)

<a id="sym-227330"></a>

## FConversationDebugger::GetShownStateIndex

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 43 · prototype

```
int32 FConversationDebugger::GetShownStateIndex() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227280)

<a id="sym-227331"></a>

## FConversationDebugger::OnObjectSelected

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 45 · prototype

```
void FConversationDebugger::OnObjectSelected(UObject * Object)
```

[Разбор связанной реализации](symbols-0228.md#sym-227267)

<a id="sym-227332"></a>

## FConversationDebugger::OnAIDebugSelected

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 46 · prototype

```
void FConversationDebugger::OnAIDebugSelected(const APawn * Pawn)
```

[Разбор связанной реализации](symbols-0228.md#sym-227268)

<a id="sym-227333"></a>

## FConversationDebugger::OnBeginPIE

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 48 · prototype

```
void FConversationDebugger::OnBeginPIE(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0228.md#sym-227264)

Комментарий исходника

```
void OnTreeStarted(const UConversationComponent& OwnerComp, const UConversationDatabase& InTreeAsset);
```

<a id="sym-227334"></a>

## FConversationDebugger::OnEndPIE

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 49 · prototype

```
void FConversationDebugger::OnEndPIE(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0228.md#sym-227265)

<a id="sym-227335"></a>

## FConversationDebugger::OnPausePIE

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 50 · prototype

```
void FConversationDebugger::OnPausePIE(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0228.md#sym-227266)

<a id="sym-227336"></a>

## FConversationDebugger::OnBreakpointAdded

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 52 · prototype

```
void FConversationDebugger::OnBreakpointAdded(UConversationGraphNode * Node)
```

[Разбор связанной реализации](symbols-0228.md#sym-227305)

<a id="sym-227337"></a>

## FConversationDebugger::OnBreakpointRemoved

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 53 · prototype

```
void FConversationDebugger::OnBreakpointRemoved(UConversationGraphNode * Node)
```

[Разбор связанной реализации](symbols-0228.md#sym-227306)

<a id="sym-227338"></a>

## FConversationDebugger::StepBackInto

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 55 · prototype

```
void FConversationDebugger::StepBackInto()
```

[Разбор связанной реализации](symbols-0228.md#sym-227290)

<a id="sym-227339"></a>

## FConversationDebugger::StepBackOver

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 56 · prototype

```
void FConversationDebugger::StepBackOver()
```

[Разбор связанной реализации](symbols-0228.md#sym-227292)

<a id="sym-227340"></a>

## FConversationDebugger::StepForwardInto

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 57 · prototype

```
void FConversationDebugger::StepForwardInto()
```

[Разбор связанной реализации](symbols-0228.md#sym-227281)

<a id="sym-227341"></a>

## FConversationDebugger::StepForwardOver

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 58 · prototype

```
void FConversationDebugger::StepForwardOver()
```

[Разбор связанной реализации](symbols-0228.md#sym-227286)

<a id="sym-227342"></a>

## FConversationDebugger::StepOut

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 59 · prototype

```
void FConversationDebugger::StepOut()
```

[Разбор связанной реализации](symbols-0228.md#sym-227288)

<a id="sym-227343"></a>

## FConversationDebugger::CanStepBackInto

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 60 · prototype

```
bool FConversationDebugger::CanStepBackInto() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227291)

<a id="sym-227344"></a>

## FConversationDebugger::CanStepBackOver

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 61 · prototype

```
bool FConversationDebugger::CanStepBackOver() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227293)

<a id="sym-227345"></a>

## FConversationDebugger::CanStepForwardInto

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 62 · prototype

```
bool FConversationDebugger::CanStepForwardInto() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227285)

<a id="sym-227346"></a>

## FConversationDebugger::CanStepForwardOver

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 63 · prototype

```
bool FConversationDebugger::CanStepForwardOver() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227287)

<a id="sym-227347"></a>

## FConversationDebugger::CanStepOut

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 64 · prototype

```
bool FConversationDebugger::CanStepOut() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227289)

<a id="sym-227348"></a>

## FConversationDebugger::StopPlaySession

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 66 · prototype

```
void FConversationDebugger::StopPlaySession()
```

[Разбор связанной реализации](symbols-0228.md#sym-227298)

<a id="sym-227349"></a>

## FConversationDebugger::PausePlaySession

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 67 · prototype

```
void FConversationDebugger::PausePlaySession()
```

[Разбор связанной реализации](symbols-0228.md#sym-227299)

<a id="sym-227350"></a>

## FConversationDebugger::ResumePlaySession

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 68 · prototype

```
void FConversationDebugger::ResumePlaySession()
```

[Разбор связанной реализации](symbols-0228.md#sym-227300)

<a id="sym-227351"></a>

## FConversationDebugger::IsPlaySessionPaused

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 69 · prototype

```
bool FConversationDebugger::IsPlaySessionPaused()
```

[Разбор связанной реализации](symbols-0228.md#sym-227301)

<a id="sym-227352"></a>

## FConversationDebugger::IsPlaySessionRunning

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 70 · prototype

```
bool FConversationDebugger::IsPlaySessionRunning()
```

[Разбор связанной реализации](symbols-0228.md#sym-227302)

<a id="sym-227353"></a>

## FConversationDebugger::IsPIESimulating

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 71 · prototype

```
bool FConversationDebugger::IsPIESimulating()
```

[Разбор связанной реализации](symbols-0228.md#sym-227303)

<a id="sym-227354"></a>

## FConversationDebugger::IsPIENotSimulating

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 72 · prototype

```
bool FConversationDebugger::IsPIENotSimulating()
```

[Разбор связанной реализации](symbols-0228.md#sym-227304)

<a id="sym-227355"></a>

## FConversationDebugger::GetDebuggedInstanceDesc

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 74 · prototype

```
FString FConversationDebugger::GetDebuggedInstanceDesc() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227312)

<a id="sym-227356"></a>

## FConversationDebugger::InitializeFromParent

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 79 · prototype

```
void FConversationDebugger::InitializeFromParent(class FConversationDebugger * ParentDebugger)
```

[Разбор связанной реализации](symbols-0228.md#sym-227313)

<a id="sym-227357"></a>

## FConversationDebugger::HasContinuousNextStep

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 80 · prototype

```
bool FConversationDebugger::HasContinuousNextStep() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227295)

<a id="sym-227358"></a>

## FConversationDebugger::HasContinuousPrevStep

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 81 · prototype

```
bool FConversationDebugger::HasContinuousPrevStep() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227296)

<a id="sym-227359"></a>

## FConversationDebugger::FindValueForKey

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 89 · prototype

```
FText FConversationDebugger::FindValueForKey(const FName & InKeyName,bool bUseCurrentState) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227310)

Комментарий исходника

```
Find a (display) value for a given key.
@param	InKeyName			Key to find a value for
@param	bUseCurrentState	Whether to use the current (present) state or the state at the active step index
@return the value to display to the user.
```

<a id="sym-227360"></a>

## FConversationDebugger::GetTimeStamp

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 92 · prototype

```
float FConversationDebugger::GetTimeStamp(bool bUseCurrentState) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227311)

Комментарий исходника

```
Gets the timestamp to be displayed, either current or saved
```

<a id="sym-227361"></a>

## FConversationDebugger::DECLARE_EVENT_OneParam

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 95 · prototype

```
FConversationDebugger::DECLARE_EVENT_OneParam(FConversationDebugger,FOnDebuggedBlackboardChanged,UBlackboardData *)
```

Явное объявление · строки 95–95

```
Объявляет событие. Аргументы объявления — (FConversationDebugger,FOnDebuggedBlackboardChanged,UBlackboardData *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-227362"></a>

## FConversationDebugger::OnDebuggedBlackboardChanged

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 96 · function

```
FOnDebuggedBlackboardChanged & FConversationDebugger::OnDebuggedBlackboardChanged()
```

Границы Ctags · строки 96–96

```
96 Возвращает OnDebuggedBlackboardChangedEvent
```

<a id="sym-227363"></a>

## FConversationDebugger::UpdateDebuggerInstance

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 155 · prototype

```
void FConversationDebugger::UpdateDebuggerInstance()
```

[Разбор связанной реализации](symbols-0228.md#sym-227270)

Комментарий исходника

```
set value of DebuggerInstanceIndex variable
```

<a id="sym-227364"></a>

## FConversationDebugger::ClearDebuggerState

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 158 · prototype

```
void FConversationDebugger::ClearDebuggerState(bool bKeepSubtree=false)
```

[Разбор связанной реализации](symbols-0228.md#sym-227269)

Комментарий исходника

```
clear all runtime variables
```

<a id="sym-227365"></a>

## FConversationDebugger::OnActiveNodeChanged

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 161 · prototype

```
void FConversationDebugger::OnActiveNodeChanged(const TArray<uint16> & ActivePath,const TArray<uint16> & PrevStepPath)
```

[Разбор связанной реализации](symbols-0228.md#sym-227297)

Комментарий исходника

```
try using breakpoints on node change
```

<a id="sym-227366"></a>

## FConversationDebugger::FindMatchingTreeInstance

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 165 · prototype

```
void FConversationDebugger::FindMatchingTreeInstance()
```

[Разбор связанной реализации](symbols-0228.md#sym-227276)

Комментарий исходника

```
scan all actors and try to find matching BT component
used only when user starts PIE before opening editor
```

<a id="sym-227367"></a>

## FConversationDebugger::FindLockedDebugActor

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 174 · prototype

```
void FConversationDebugger::FindLockedDebugActor(class UWorld * World)
```

[Разбор связанной реализации](symbols-0228.md#sym-227275)

Комментарий исходника

```
try to find pawn currently locked by ai debug tool
```

<a id="sym-227368"></a>

## FConversationDebugger::CollectBreakpointsFromAsset

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 177 · prototype

```
void FConversationDebugger::CollectBreakpointsFromAsset(class UConversationGraphNode * Node)
```

[Разбор связанной реализации](symbols-0228.md#sym-227274)

Комментарий исходника

```
recursively collect all breakpoint indices from child nodes
```

<a id="sym-227369"></a>

## FConversationDebugger::UpdateAssetFlags

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 180 · prototype

```
void FConversationDebugger::UpdateAssetFlags(const struct FConversationDebuggerInstance & Data,class UConversationGraphNode * Node,int32 StepIdx)
```

[Разбор связанной реализации](symbols-0228.md#sym-227272)

Комментарий исходника

```
recursively update node flags on all child nodes
```

<a id="sym-227370"></a>

## FConversationDebugger::SetCompositeDecoratorFlags

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 186 · prototype

```
void FConversationDebugger::SetCompositeDecoratorFlags(const struct FConversationDebuggerInstance & Data,class UConversationGraphNode_CompositeDecorator * Node)
```

[Разбор связанной реализации](symbols-0228.md#sym-227271)

Комментарий исходника

```
set debugger flags on GraphNode for composite decorator
```

<a id="sym-227371"></a>

## FConversationDebugger::UpdateAssetRuntimeDescription

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 189 · prototype

```
void FConversationDebugger::UpdateAssetRuntimeDescription(const TArray<FString> & RuntimeDescriptions,class UConversationGraphNode * Node)
```

[Разбор связанной реализации](symbols-0228.md#sym-227273)

Комментарий исходника

```
recursively update node flags on all child nodes
```

<a id="sym-227372"></a>

## FConversationDebugger::UpdateDebuggerViewOnInstanceChange

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 198 · prototype

```
void FConversationDebugger::UpdateDebuggerViewOnInstanceChange()
```

[Разбор связанной реализации](symbols-0228.md#sym-227307)

Комментарий исходника

```
updates variables in debugger details view
```

<a id="sym-227373"></a>

## FConversationDebugger::UpdateDebuggerViewOnStepChange

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 199 · prototype

```
void FConversationDebugger::UpdateDebuggerViewOnStepChange()
```

[Разбор связанной реализации](symbols-0228.md#sym-227308)

<a id="sym-227374"></a>

## FConversationDebugger::UpdateDebuggerViewOnTick

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 200 · prototype

```
void FConversationDebugger::UpdateDebuggerViewOnTick()
```

[Разбор связанной реализации](symbols-0228.md#sym-227309)

<a id="sym-227375"></a>

## FConversationDebugger::FindActiveInstanceIdx

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 203 · prototype

```
int32 FConversationDebugger::FindActiveInstanceIdx(int32 StepIdx) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227314)

Комментарий исходника

```
find valid instance for given debugger step
```

<a id="sym-227376"></a>

## FConversationDebugger::UpdateCurrentSubtree

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 206 · prototype

```
void FConversationDebugger::UpdateCurrentSubtree()
```

[Разбор связанной реализации](symbols-0228.md#sym-227315)

Комментарий исходника

```
check if currently debugged instance is active subtree
```

<a id="sym-227377"></a>

## FConversationDebugger::UpdateCurrentStep

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 209 · prototype

```
void FConversationDebugger::UpdateCurrentStep(int32 PrevStepIdx,int32 NewStepIdx)
```

[Разбор связанной реализации](symbols-0228.md#sym-227294)

Комментарий исходника

```
updates currently displayed execution step
```

<a id="sym-227378"></a>

## FConversationDebugger::UpdateAvailableActions

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationDebugger.h, строка 212 · prototype

```
void FConversationDebugger::UpdateAvailableActions()
```

[Разбор связанной реализации](symbols-0228.md#sym-227316)

Комментарий исходника

```
updates button states
```

<a id="sym-227379"></a>

## HasBreakpoint

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 54 · function

```
bool HasBreakpoint(UConversationGraphNode * Node)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–54

```
54 Возвращает false
```

<a id="sym-227380"></a>

## HasEnabledBreakpoint

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 55 · function

```
bool HasEnabledBreakpoint(UConversationGraphNode * Node)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–55

```
55 Возвращает false
```

<a id="sym-227381"></a>

## SetBreakpointEnabled

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 56 · function

```
void SetBreakpointEnabled(UConversationGraphNode * Node,bool bNewState)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-227382"></a>

## RemoveBreakpoint

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 57 · function

```
void RemoveBreakpoint(UConversationGraphNode * Node)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-227383"></a>

## FNewNodeClassFilter::FNewNodeClassFilter

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 64 · function

```
FNewNodeClassFilter::FNewNodeClassFilter(UClass * InBaseClass)
```

AST · строки 64–67

```
65 Инициализирует — : BaseClass(InBaseClass)
66 Пустое тело функции.
```

<a id="sym-227384"></a>

## FNewNodeClassFilter::IsClassAllowed

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 69 · function

```
bool FNewNodeClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 69–76

```
71 Если (InClass != nullptr)
73   Возвращает InClass->IsChildOf(BaseClass)
75 Возвращает false
```

<a id="sym-227385"></a>

## FNewNodeClassFilter::IsUnloadedClassAllowed

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 78 · function

```
bool FNewNodeClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

Возвращает результат InUnloadedClassData->IsChildOf с аргументами BaseClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает InUnloadedClassData->IsChildOf(BaseClass)
```

<a id="sym-227386"></a>

## FConversationEditor::FConversationEditor

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 90 · function

```
FConversationEditor::FConversationEditor()
```

AST · строки 90–95

```
92 Записывает в ConversationAsset значение nullptr
94 Записывает в bCheckDirtyOnAssetSave значение true
```

<a id="sym-227387"></a>

## FConversationEditor::~FConversationEditor

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 97 · function

```
FConversationEditor::~FConversationEditor()
```

Передаёт управление Debugger.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает Debugger.Reset()
```

<a id="sym-227388"></a>

## FConversationEditor::CreateConversationEditor

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 102 · function

```
TSharedRef<FConversationEditor> FConversationEditor::CreateConversationEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UObject * Object)
```

AST · строки 102–107

```
104 Объявляет — TSharedRef<FConversationEditor> NewConversationEditor(new FConversationEditor());
105 Вызывает NewConversationEditor->InitConversationEditor(Mode, InitToolkitHost, Object)
106 Возвращает NewConversationEditor
```

<a id="sym-227389"></a>

## FConversationEditor::PostUndo

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 109 · function

```
void FConversationEditor::PostUndo(bool bSuccess)
```

Передаёт управление FAIGraphEditor::PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает FAIGraphEditor::PostUndo(bSuccess)
```

<a id="sym-227390"></a>

## FConversationEditor::PostRedo

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 114 · function

```
void FConversationEditor::PostRedo(bool bSuccess)
```

Передаёт управление FAIGraphEditor::PostRedo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает FAIGraphEditor::PostRedo(bSuccess)
```

<a id="sym-227391"></a>

## FConversationEditor::NotifyPostChange

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 119 · function

```
void FConversationEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 119–121

```
120 Пустое тело функции.
```

<a id="sym-227392"></a>

## FConversationEditor::RegisterTabSpawners

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 123 · function

```
void FConversationEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 123–128

```
125 Вызывает DocumentManager->SetTabManager(InTabManager)
127 Вызывает FWorkflowCentricApplication::RegisterTabSpawners(InTabManager)
```

<a id="sym-227393"></a>

## FConversationEditor::RegisterToolbarTab

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 130 · function

```
void FConversationEditor::RegisterToolbarTab(const TSharedRef<class FTabManager> & InTabManager)
```

Передаёт управление FAssetEditorToolkit::RegisterTabSpawners с аргументами InTabManager. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
```

<a id="sym-227394"></a>

## FConversationEditor::InitConversationEditor

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 135 · function

```
void FConversationEditor::InitConversationEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UObject * InObject)
```

AST · строки 135–195

```
137 Объявляет — UConversationDatabase* ConversationToEdit = Cast<UConversationDatabase>(InObject);
139 Если (ConversationToEdit != nullptr)
141   Записывает в ConversationAsset значение ConversationToEdit
144 Объявляет — TSharedPtr<FConversationEditor> ThisPtr(SharedThis(this));
145 Если (!DocumentManager.IsValid())
147   Записывает в DocumentManager значение MakeShareable(new FDocumentTracker)
148   Вызывает DocumentManager->Initialize(ThisPtr)
152   Объявляет — TSharedRef<FDocumentTabFactory> GraphEditorFactory = MakeShareable(new FConversationGraphEditorSummoner(ThisPtr, FConversationGraphEditorSummoner::FOnCreateGraphEditorWidget::CreateSP(this, &FConversationEditor::CreateGraphEditorWidget) ));
157   Записывает в GraphEditorTabFactoryPtr значение GraphEditorFactory
158   Вызывает DocumentManager->RegisterDocumentFactory(GraphEditorFactory)
162 Объявляет — TArray<UObject*> ObjectsToEdit;
163 Если (ConversationAsset != nullptr)
165   Вызывает ObjectsToEdit.Add(ConversationAsset)
168 Если (!ToolbarBuilder.IsValid())
170   Записывает в ToolbarBuilder значение MakeShareable(new FConversationEditorToolbar(SharedThis(this)))
173 Вызывает FGraphEditorCommands::Register()
174 Вызывает FConversationEditorCommonCommands::Register()
175 Вызывает FConversationDebuggerCommands::Register()
177 Объявляет — const TSharedRef<FTabManager::FLayout> DummyLayout = FTabManager::NewLayout("NullLayout")->AddArea(FTabManager::NewPrimaryArea());
178 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
179 Объявляет — const bool bCreateDefaultToolbar = true;
180 Вызывает InitAssetEditor( Mode, InitToolkitHost, ConversationEditorAppIdentifier, DummyLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, ObjectsToEdit )
182 Вызывает BindCommonCommands()
183 Вызывает ExtendMenu()
184 Вызывает CreateInternalWidgets()
186 Записывает в Debugger значение MakeShareable(new FConversationDebugger)
187 Вызывает Debugger->Setup(ConversationAsset, SharedThis(this))
188 Вызывает BindDebuggerToolbarCommands()
190 Вызывает AddApplicationMode(GraphViewMode, MakeShareable(new FConversationEditorApplicationMode_GraphView(SharedThis(this))))
191 Вызывает SetCurrentMode(GraphViewMode)
193 Вызывает OnClassListUpdated()
194 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-227395"></a>

## FConversationEditor::RestoreConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 197 · function

```
void FConversationEditor::RestoreConversation()
```

AST · строки 197–252

```
201 Объявляет — int32 NumGraphs = FConversationCompiler::GetNumGraphs(ConversationAsset);
202 Если (NumGraphs == 0)
204   Вызывает FConversationCompiler::AddNewGraph(ConversationAsset, TEXT("ConversationGraph"))
205   Операция — ++NumGraphs
208 Цикл — for (int32 GraphIndex = 0; GraphIndex < NumGraphs; ++GraphIndex)
210   Объявляет — UConversationGraph* MyGraph = FConversationCompiler::GetGraphFromBank(ConversationAsset, GraphIndex);
211   Вызывает check(MyGraph)
214   Вызывает MyGraph->OnLoaded()
215   Вызывает MyGraph->Initialize()
216   Вызывает MyGraph->UpdateAsset(/*UConversationGraph::KeepRebuildCounter*/0)
221 Если (ConversationAsset->LastEditedDocuments.Num() == 0)
223   Если (UConversationGraph* MyGraph = FConversationCompiler::GetGraphFromBank(ConversationAsset, 0))
225     Вызывает ConversationAsset->LastEditedDocuments.Add(FEditedDocumentInfo(MyGraph))
230 Перебор — for (const FEditedDocumentInfo& DocumentInfo : ConversationAsset->LastEditedDocuments)
232   Если (UObject* DocumentObject = DocumentInfo.EditedObjectPath.ResolveObject())
234     Объявляет — TSharedRef<FTabPayload_UObject> Payload = FTabPayload_UObject::Make(DocumentObject);
236     Если (UConversationGraph* ConversationGraph = Cast<UConversationGraph>(DocumentObject))
238       Объявляет — TSharedPtr<SDockTab> DocumentTab = DocumentManager->OpenDocument(Payload, FDocumentTracker::RestorePreviousDocument);
240       Объявляет — TSharedRef<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(DocumentTab->GetContent());
241       Вызывает GraphEditor->SetViewLocation(DocumentInfo.SavedViewOffset, DocumentInfo.SavedZoomAmount)
243     Иначе
245       Вызывает DocumentManager->OpenDocument(Payload, FDocumentTracker::RestorePreviousDocument)
250 Вызывает FConversationCompiler::RebuildBank(ConversationAsset)
251 Вызывает RefreshDebugger()
```

<a id="sym-227396"></a>

## FConversationEditor::SaveEditedObjectState

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 254 · function

```
void FConversationEditor::SaveEditedObjectState()
```

AST · строки 254–261

```
257 Вызывает ConversationAsset->LastEditedDocuments.Empty()
260 Вызывает DocumentManager->SaveAllState()
```

<a id="sym-227397"></a>

## FConversationEditor::HandleGetDebugKeyValue

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 263 · function

```
FText FConversationEditor::HandleGetDebugKeyValue(const FName & InKeyName,bool bUseCurrentState) const
```

AST · строки 263–271

```
265 Если (IsDebuggerReady())
267   Возвращает Debugger->FindValueForKey(InKeyName, bUseCurrentState)
270 Возвращает FText()
```

<a id="sym-227398"></a>

## FConversationEditor::HandleGetDebugTimeStamp

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 273 · function

```
float FConversationEditor::HandleGetDebugTimeStamp(bool bUseCurrentState) const
```

AST · строки 273–281

```
275 Если (IsDebuggerReady())
277   Возвращает Debugger->GetTimeStamp(bUseCurrentState)
280 Возвращает 0.0f
```

<a id="sym-227399"></a>

## FConversationEditor::IsDebuggerReady

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 283 · function

```
bool FConversationEditor::IsDebuggerReady() const
```

AST · строки 283–286

```
285 Возвращает Debugger.IsValid() && Debugger->IsDebuggerReady()
```

<a id="sym-227400"></a>

## FConversationEditor::IsDebuggerPaused

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 288 · function

```
bool FConversationEditor::IsDebuggerPaused() const
```

AST · строки 288–291

```
290 Возвращает IsDebuggerReady() && GUnrealEd->PlayWorld && GUnrealEd->PlayWorld->bDebugPauseExecution
```

<a id="sym-227401"></a>

## FConversationEditor::GetDebuggerDetailsVisibility

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 293 · function

```
EVisibility FConversationEditor::GetDebuggerDetailsVisibility() const
```

AST · строки 293–296

```
295 Возвращает Debugger.IsValid() && Debugger->IsDebuggerRunning() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-227402"></a>

## FConversationEditor::GetGraphAppearance

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 298 · function

```
FGraphAppearanceInfo FConversationEditor::GetGraphAppearance() const
```

AST · строки 298–318

```
300 Объявляет — FGraphAppearanceInfo AppearanceInfo;
301 Записывает в AppearanceInfo.CornerText значение LOCTEXT("AppearanceCornerText", "CONVERSATION")
303 Объявляет — const int32 StepIdx = Debugger.IsValid() ? Debugger->GetShownStateIndex() : 0;
304 Если (Debugger.IsValid() && !Debugger->IsDebuggerRunning())
306   Записывает в AppearanceInfo.PIENotifyText значение LOCTEXT("InactiveLabel", "INACTIVE")
308 Иначе
308   Если (StepIdx)
310     Записывает в AppearanceInfo.PIENotifyText значение FText::Format(LOCTEXT("StepsBackLabelFmt", "STEPS BACK: {0}"), FText::AsNumber(StepIdx))
312   Иначе
312     Если (FConversationDebugger::IsPlaySessionPaused())
314       Записывает в AppearanceInfo.PIENotifyText значение LOCTEXT("PausedLabel", "PAUSED")
317 Возвращает AppearanceInfo
```

<a id="sym-227403"></a>

## FConversationEditor::GetToolkitFName

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 320 · function

```
FName FConversationEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "Conversation Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает FName("Conversation Editor")
```

<a id="sym-227404"></a>

## FConversationEditor::GetBaseToolkitName

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 325 · function

```
FText FConversationEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Conversation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–328

```
327 Возвращает LOCTEXT("AppLabel", "Conversation")
```

<a id="sym-227405"></a>

## FConversationEditor::GetWorldCentricTabPrefix

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 330 · function

```
FString FConversationEditor::GetWorldCentricTabPrefix() const
```

AST · строки 330–333

```
332 Возвращает LOCTEXT("WorldCentricTabPrefix", "Conversation ").ToString()
```

<a id="sym-227406"></a>

## FConversationEditor::GetWorldCentricTabColorScale

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 335 · function

```
FLinearColor FConversationEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами  0.0f, 0.0f, 0.2f, 0.5f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–338

```
337 Возвращает FLinearColor( 0.0f, 0.0f, 0.2f, 0.5f )
```

<a id="sym-227407"></a>

## FConversationEditor::CreateGraphEditorWidget

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 340 · function

```
TSharedRef<SGraphEditor> FConversationEditor::CreateGraphEditorWidget(UEdGraph * InGraph)
```

AST · строки 340–416

```
342 Вызывает check(InGraph != NULL)
344 Если (!GraphEditorCommands.IsValid())
346   Вызывает CreateCommandList()
349   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().AddBreakpoint, FExecuteAction::CreateSP( this, &FConversationEditor::OnAddBreakpoint ), FCanExecuteAction::CreateSP( this, &FConversationEditor::CanAddBreakpoint ), FIsActionChecked(), FIsActionButtonVisible::CreateSP( this, &FConversationEditor::CanAddBreakpoint ) )
356   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().RemoveBreakpoint, FExecuteAction::CreateSP( this, &FConversationEditor::OnRemoveBreakpoint ), FCanExecuteAction::CreateSP( this, &FConversationEditor::CanRemoveBreakpoint ), FIsActionChecked(), FIsActionButtonVisible::CreateSP( this, &FConversationEditor::CanRemoveBreakpoint ) )
363   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().EnableBreakpoint, FExecuteAction::CreateSP( this, &FConversationEditor::OnEnableBreakpoint ), FCanExecuteAction::CreateSP( this, &FConversationEditor::CanEnableBreakpoint ), FIsActionChecked(), FIsActionButtonVisible::CreateSP( this, &FConversationEditor::CanEnableBreakpoint ) )
370   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().DisableBreakpoint, FExecuteAction::CreateSP( this, &FConversationEditor::OnDisableBreakpoint ), FCanExecuteAction::CreateSP( this, &FConversationEditor::CanDisableBreakpoint ), FIsActionChecked(), FIsActionButtonVisible::CreateSP( this, &FConversationEditor::CanDisableBreakpoint ) )
377   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().ToggleBreakpoint, FExecuteAction::CreateSP( this, &FConversationEditor::OnToggleBreakpoint ), FCanExecuteAction::CreateSP( this, &FConversationEditor::CanToggleBreakpoint ), FIsActionChecked(), FIsActionButtonVisible::CreateSP( this, &FConversationEditor::CanToggleBreakpoint ) )
385 Объявляет — SGraphEditor::FGraphEditorEvents InEvents;
386 Записывает в InEvents.OnSelectionChanged значение SGraphEditor::FOnSelectionChanged::CreateSP(this, &FConversationEditor::OnSelectedNodesChanged)
387 Записывает в InEvents.OnNodeDoubleClicked значение FSingleNodeEvent::CreateSP(this, &FConversationEditor::OnNodeDoubleClicked)
388 Записывает в InEvents.OnTextCommitted значение FOnNodeTextCommitted::CreateSP(this, &FConversationEditor::OnNodeTitleCommitted)
391 Объявляет — TSharedRef<SWidget> TitleBarWidget = SNew(SBorder) .BorderImage( FAppStyle::GetBrush( TEXT("Graph.TitleBackground") ) ) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .FillWidth(1.f) [ SNew(STextBlock) .Text(LOCTEXT("ConversationGraphLabel", "Conversation Editor")) .TextStyle( FAppStyle::Get(), TEXT("GraphBreadcrumbButtonText") ) ] ];
408 Объявляет — const bool bGraphIsEditable = InGraph->bEditable;
409 Возвращает SNew(SGraphEditor) .AdditionalCommands(GraphEditorCommands) .IsEditable(this, &FConversationEditor::InEditingMode, bGraphIsEditable) .Appearance(this, &FConversationEditor::GetGraphAppearance) .TitleBar(TitleBarWidget) .GraphToEdit(InGraph) .GraphEvents(InEvents)
```

<a id="sym-227408"></a>

## FConversationEditor::InEditingMode

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 418 · function

```
bool FConversationEditor::InEditingMode(bool bGraphIsEditable) const
```

AST · строки 418–421

```
420 Возвращает bGraphIsEditable && FConversationDebugger::IsPIENotSimulating()
```

<a id="sym-227409"></a>

## FConversationEditor::SpawnSearch

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 423 · function

```
TSharedRef<SWidget> FConversationEditor::SpawnSearch()
```

AST · строки 423–427

```
425 Записывает в FindResults значение SNew(SFindInConversation, SharedThis(this))
426 Возвращает FindResults.ToSharedRef()
```

<a id="sym-227410"></a>

## FConversationEditor::SpawnProperties

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 429 · function

```
TSharedRef<SWidget> FConversationEditor::SpawnProperties()
```

AST · строки 429–439

```
431 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) .HAlign(HAlign_Fill) [ DetailsView.ToSharedRef() ]
```

<a id="sym-227411"></a>

## FConversationEditor::SpawnConversationTree

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 441 · function

```
TSharedRef<SWidget> FConversationEditor::SpawnConversationTree()
```

AST · строки 441–445

```
443 Записывает в TreeEditor значение SNew(SConversationTreeEditor, SharedThis(this))
444 Возвращает TreeEditor.ToSharedRef()
```

<a id="sym-227412"></a>

## FConversationEditor::OnSelectedNodesChanged

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 447 · function

```
void FConversationEditor::OnSelectedNodesChanged(const TSet<class UObject * > & NewSelection)
```

AST · строки 447–471

```
449 Объявляет — ConversationEditorUtils::FPropertySelectionInfo SelectionInfo;
450 Объявляет — TArray<UObject*> Selection = ConversationEditorUtils::GetSelectionForPropertyEditor(NewSelection, SelectionInfo);
452 Записывает в bForceDisablePropertyEdit значение false
454 Если (DetailsView.IsValid())
456   Если (Selection.Num() == 0)
459     Вызывает DetailsView->SetObject(GetConversationAsset())
461   Иначе
461     Если (Selection.Num() == 1)
463       Вызывает DetailsView->SetObjects(Selection)
465     Иначе
468       Вызывает DetailsView->SetObject(nullptr)
```

<a id="sym-227413"></a>

## FConversationEditor::CreateInternalWidgets

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 473 · function

```
void FConversationEditor::CreateInternalWidgets()
```

AST · строки 473–487

```
475 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>( "PropertyEditor" );
476 Объявляет — FDetailsViewArgs DetailsViewArgs;
477 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
478 Записывает в DetailsViewArgs.NotifyHook значение this
479 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Hide
481 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView( DetailsViewArgs )
482 Вызывает DetailsView->SetObject( nullptr )
483 Вызывает DetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateSP(this, &FConversationEditor::IsPropertyEditable))
484 Вызывает DetailsView->OnFinishedChangingProperties().AddSP(this, &FConversationEditor::OnFinishedChangingProperties)
```

<a id="sym-227414"></a>

## FConversationEditor::ExtendMenu

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 489 · function

```
void FConversationEditor::ExtendMenu()
```

AST · строки 489–513

```
491 Операция — struct Local { static void FillEditMenu(FMenuBuilder& MenuBuilder) { MenuBuilder.BeginSection("EditSearch", LOCTEXT("EditMenu_SearchHeading", "Search")); { MenuBuilder.AddMenuEntry(FConversationEditorCommonCommands::Get().SearchConversation); } MenuBuilder.EndSection(); } }
503 Объявляет — TSharedPtr<FExtender> MenuExtender = MakeShareable(new FExtender);
506 Вызывает MenuExtender->AddMenuExtension( "EditHistory", EExtensionHook::After, GetToolkitCommands(), FMenuExtensionDelegate::CreateStatic(&Local::FillEditMenu))
512 Вызывает AddMenuExtender(MenuExtender)
```

<a id="sym-227415"></a>

## FConversationEditor::ExtendMenu::Local::FillEditMenu

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 493 · function

```
void FConversationEditor::ExtendMenu::Local::FillEditMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 493–500

```
495 Вызывает MenuBuilder.BeginSection("EditSearch", LOCTEXT("EditMenu_SearchHeading", "Search"))
497 Вызывает MenuBuilder.AddMenuEntry(FConversationEditorCommonCommands::Get().SearchConversation)
499 Вызывает MenuBuilder.EndSection()
```

<a id="sym-227416"></a>

## FConversationEditor::BindCommonCommands

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 515 · function

```
void FConversationEditor::BindCommonCommands()
```

AST · строки 515–521

```
517 Вызывает ToolkitCommands->MapAction(FConversationEditorCommonCommands::Get().SearchConversation, FExecuteAction::CreateSP(this, &FConversationEditor::SearchConversationDatabase), FCanExecuteAction::CreateSP(this, &FConversationEditor::CanSearchConversationDatabase) )
```

<a id="sym-227417"></a>

## FConversationEditor::SearchConversationDatabase

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 523 · function

```
void FConversationEditor::SearchConversationDatabase()
```

AST · строки 523–527

```
525 Вызывает TabManager->TryInvokeTab(FConversationEditorTabs::SearchID)
526 Вызывает FindResults->FocusForUse()
```

<a id="sym-227418"></a>

## FConversationEditor::CanSearchConversationDatabase

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 529 · function

```
bool FConversationEditor::CanSearchConversationDatabase() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 529–532

```
531 Возвращает true
```

<a id="sym-227419"></a>

## FConversationEditor::OnGetDebuggerActorsMenu

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 534 · function

```
TSharedRef<class SWidget> FConversationEditor::OnGetDebuggerActorsMenu()
```

AST · строки 534–569

```
536 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
538 Если (Debugger.IsValid())
568 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-227420"></a>

## FConversationEditor::GetDebuggerActorDesc

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 579 · function

```
FText FConversationEditor::GetDebuggerActorDesc() const
```

AST · строки 579–582

```
581 Возвращает Debugger.IsValid() ? FText::FromString(Debugger->GetDebuggedInstanceDesc()) : FText::GetEmpty()
```

<a id="sym-227421"></a>

## FConversationEditor::BindDebuggerToolbarCommands

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 584 · function

```
void FConversationEditor::BindDebuggerToolbarCommands()
```

AST · строки 584–631

```
586 Объявляет — const FConversationDebuggerCommands& Commands = FConversationDebuggerCommands::Get();
587 Объявляет — TSharedRef<FConversationDebugger> DebuggerOb = Debugger.ToSharedRef();
589 Вызывает ToolkitCommands->MapAction( Commands.BackOver, FExecuteAction::CreateSP(DebuggerOb, &FConversationDebugger::StepBackOver), FCanExecuteAction::CreateSP(DebuggerOb, &FConversationDebugger::CanStepBackOver))
594 Вызывает ToolkitCommands->MapAction( Commands.BackInto, FExecuteAction::CreateSP(DebuggerOb, &FConversationDebugger::StepBackInto), FCanExecuteAction::CreateSP(DebuggerOb, &FConversationDebugger::CanStepBackInto))
599 Вызывает ToolkitCommands->MapAction( Commands.ForwardInto, FExecuteAction::CreateSP(DebuggerOb, &FConversationDebugger::StepForwardInto), FCanExecuteAction::CreateSP(DebuggerOb, &FConversationDebugger::CanStepForwardInto))
604 Вызывает ToolkitCommands->MapAction( Commands.ForwardOver, FExecuteAction::CreateSP(DebuggerOb, &FConversationDebugger::StepForwardOver), FCanExecuteAction::CreateSP(DebuggerOb, &FConversationDebugger::CanStepForwardOver))
609 Вызывает ToolkitCommands->MapAction( Commands.StepOut, FExecuteAction::CreateSP(DebuggerOb, &FConversationDebugger::StepOut), FCanExecuteAction::CreateSP(DebuggerOb, &FConversationDebugger::CanStepOut))
614 Вызывает ToolkitCommands->MapAction( Commands.PausePlaySession, FExecuteAction::CreateStatic(&FConversationDebugger::PausePlaySession), FCanExecuteAction::CreateStatic(&FConversationDebugger::IsPlaySessionRunning), FIsActionChecked(), FIsActionButtonVisible::CreateStatic(&FConversationDebugger::IsPlaySessionRunning))
621 Вызывает ToolkitCommands->MapAction( Commands.ResumePlaySession, FExecuteAction::CreateStatic(&FConversationDebugger::ResumePlaySession), FCanExecuteAction::CreateStatic(&FConversationDebugger::IsPlaySessionPaused), FIsActionChecked(), FIsActionButtonVisible::CreateStatic(&FConversationDebugger::IsPlaySessionPaused))
628 Вызывает ToolkitCommands->MapAction( Commands.StopPlaySession, FExecuteAction::CreateStatic(&FConversationDebugger::StopPlaySession))
```

<a id="sym-227422"></a>

## FConversationEditor::IsPropertyEditable

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 633 · function

```
bool FConversationEditor::IsPropertyEditable() const
```

AST · строки 633–642

```
635 Если (FConversationDebugger::IsPIESimulating() || bForceDisablePropertyEdit)
637   Возвращает false
640 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = UpdateGraphEdPtr.Pin();
641 Возвращает FocusedGraphEd.IsValid() && FocusedGraphEd->GetCurrentGraph() && FocusedGraphEd->GetCurrentGraph()->bEditable
```

<a id="sym-227423"></a>

## FConversationEditor::OnFinishedChangingProperties

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 644 · function

```
void FConversationEditor::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 644–654

```
646 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = UpdateGraphEdPtr.Pin();
647 Если (FocusedGraphEd.IsValid() && FocusedGraphEd->GetCurrentGraph())
649   Вызывает FocusedGraphEd->GetCurrentGraph()->GetSchema()->ForceVisualizationCacheClear()
653 Вызывает FConversationCompiler::RebuildBank(ConversationAsset)
```

<a id="sym-227424"></a>

## FConversationEditor::OnNodeDoubleClicked

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 656 · function

```
void FConversationEditor::OnNodeDoubleClicked(UEdGraphNode * Node)
```

AST · строки 656–662

```
658 Если (Node && Node->CanJumpToDefinition())
660   Вызывает Node->JumpToDefinition()
```

<a id="sym-227425"></a>

## FConversationEditor::OnGraphEditorFocused

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 664 · function

```
void FConversationEditor::OnGraphEditorFocused(const TSharedRef<SGraphEditor> & InGraphEditor)
```

AST · строки 664–675

```
666 Если (UpdateGraphEdPtr.Pin() != InGraphEditor)
668   Записывает в UpdateGraphEdPtr значение InGraphEditor
669   Вызывает FocusedGraphEditorChanged.Broadcast()
672 Объявляет — FGraphPanelSelectionSet CurrentSelection;
673 Записывает в CurrentSelection значение InGraphEditor->GetSelectedNodes()
674 Вызывает OnSelectedNodesChanged(CurrentSelection)
```

<a id="sym-227426"></a>

## FConversationEditor::OnEnableBreakpoint

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 677 · function

```
void FConversationEditor::OnEnableBreakpoint()
```

AST · строки 677–689

```
679 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
680 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
682   Объявляет — UConversationGraphNode* SelectedNode = Cast<UConversationGraphNode>(*NodeIt);
683   Если (SelectedNode && HasBreakpoint(SelectedNode) && !HasEnabledBreakpoint(SelectedNode))
685     Вызывает SetBreakpointEnabled(SelectedNode, true)
686     Вызывает Debugger->OnBreakpointAdded(SelectedNode)
```

<a id="sym-227427"></a>

## FConversationEditor::CanEnableBreakpoint

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 691 · function

```
bool FConversationEditor::CanEnableBreakpoint() const
```

AST · строки 691–704

```
693 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
694 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
696   Объявляет — UConversationGraphNode* SelectedNode = Cast<UConversationGraphNode>(*NodeIt);
697   Если (SelectedNode && HasBreakpoint(SelectedNode) && !HasEnabledBreakpoint(SelectedNode))
699     Возвращает true
703 Возвращает false
```

<a id="sym-227428"></a>

## FConversationEditor::OnDisableBreakpoint

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 706 · function

```
void FConversationEditor::OnDisableBreakpoint()
```

AST · строки 706–718

```
708 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
709 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
711   Объявляет — UConversationGraphNode* SelectedNode = Cast<UConversationGraphNode>(*NodeIt);
712   Если (SelectedNode && HasBreakpoint(SelectedNode) && HasEnabledBreakpoint(SelectedNode))
714     Вызывает SetBreakpointEnabled(SelectedNode, false)
715     Вызывает Debugger->OnBreakpointRemoved(SelectedNode)
```

<a id="sym-227429"></a>

## FConversationEditor::CanDisableBreakpoint

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 720 · function

```
bool FConversationEditor::CanDisableBreakpoint() const
```

AST · строки 720–733

```
722 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
723 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
725   Объявляет — UConversationGraphNode* SelectedNode = Cast<UConversationGraphNode>(*NodeIt);
726   Если (SelectedNode && HasBreakpoint(SelectedNode) && HasEnabledBreakpoint(SelectedNode))
728     Возвращает true
732 Возвращает false
```

<a id="sym-227430"></a>

## FConversationEditor::OnAddBreakpoint

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 735 · function

```
void FConversationEditor::OnAddBreakpoint()
```

AST · строки 735–747

```
737 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
738 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
740   Объявляет — UConversationGraphNode* SelectedNode = Cast<UConversationGraphNode>(*NodeIt);
741   Если (SelectedNode && SelectedNode->CanPlaceBreakpoints() && !HasBreakpoint(SelectedNode))
743     Вызывает SetBreakpointEnabled(SelectedNode, true)
744     Вызывает Debugger->OnBreakpointAdded(SelectedNode)
```

<a id="sym-227431"></a>

## FConversationEditor::CanAddBreakpoint

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 749 · function

```
bool FConversationEditor::CanAddBreakpoint() const
```

AST · строки 749–762

```
751 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
752 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
754   Объявляет — UConversationGraphNode* SelectedNode = Cast<UConversationGraphNode>(*NodeIt);
755   Если (SelectedNode && SelectedNode->CanPlaceBreakpoints() && !HasBreakpoint(SelectedNode))
757     Возвращает true
761 Возвращает false
```

<a id="sym-227432"></a>

## FConversationEditor::OnRemoveBreakpoint

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 764 · function

```
void FConversationEditor::OnRemoveBreakpoint()
```

AST · строки 764–776

```
766 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
767 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
769   Объявляет — UConversationGraphNode* SelectedNode = Cast<UConversationGraphNode>(*NodeIt);
770   Если (SelectedNode && SelectedNode->CanPlaceBreakpoints() && HasBreakpoint(SelectedNode))
772     Вызывает RemoveBreakpoint(SelectedNode)
773     Вызывает Debugger->OnBreakpointRemoved(SelectedNode)
```

<a id="sym-227433"></a>

## FConversationEditor::CanRemoveBreakpoint

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 778 · function

```
bool FConversationEditor::CanRemoveBreakpoint() const
```

AST · строки 778–791

```
780 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
781 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
783   Объявляет — UConversationGraphNode* SelectedNode = Cast<UConversationGraphNode>(*NodeIt);
784   Если (SelectedNode && SelectedNode->CanPlaceBreakpoints() && HasBreakpoint(SelectedNode))
786     Возвращает true
790 Возвращает false
```

<a id="sym-227434"></a>

## FConversationEditor::OnToggleBreakpoint

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 793 · function

```
void FConversationEditor::OnToggleBreakpoint()
```

AST · строки 793–813

```
795 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
796 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
798   Объявляет — UConversationGraphNode* SelectedNode = Cast<UConversationGraphNode>(*NodeIt);
799   Если (SelectedNode && SelectedNode->CanPlaceBreakpoints())
801     Если (HasBreakpoint(SelectedNode))
803       Вызывает RemoveBreakpoint(SelectedNode)
804       Вызывает Debugger->OnBreakpointRemoved(SelectedNode)
806     Иначе
808       Вызывает SetBreakpointEnabled(SelectedNode, true)
809       Вызывает Debugger->OnBreakpointAdded(SelectedNode)
```

<a id="sym-227435"></a>

## FConversationEditor::CanToggleBreakpoint

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 815 · function

```
bool FConversationEditor::CanToggleBreakpoint() const
```

AST · строки 815–828

```
817 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
818 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
820   Объявляет — UConversationGraphNode* SelectedNode = Cast<UConversationGraphNode>(*NodeIt);
821   Если (SelectedNode && SelectedNode->CanPlaceBreakpoints())
823     Возвращает true
827 Возвращает false
```

<a id="sym-227436"></a>

## FConversationEditor::JumpToNode

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 830 · function

```
void FConversationEditor::JumpToNode(const UEdGraphNode * Node)
```

AST · строки 830–841

```
832 Объявляет — TSharedPtr<SDockTab> ActiveTab = DocumentManager->GetActiveTab();
833 Если (ActiveTab.IsValid())
835   Объявляет — TSharedPtr<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(ActiveTab->GetContent());
836   Если (GraphEditor.IsValid())
838     Вызывает GraphEditor->JumpToNode(Node, false)
```

<a id="sym-227437"></a>

## FConversationEditor::GetFocusedGraphPtr

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 843 · function

```
TWeakPtr<SGraphEditor> FConversationEditor::GetFocusedGraphPtr() const
```

AST · строки 843–846

```
845 Возвращает UpdateGraphEdPtr
```

<a id="sym-227438"></a>

## FConversationEditor::GetLocalizedMode

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 848 · function

```
FText FConversationEditor::GetLocalizedMode(FName InMode)
```

AST · строки 848–862

```
850 Объявляет — static TMap< FName, FText > LocModes;
852 Если (LocModes.Num() == 0)
854   Вызывает LocModes.Add(GraphViewMode, LOCTEXT("GraphVieWMode", "Graph") )
855   Вызывает LocModes.Add(TreeViewMode, LOCTEXT("TreeViewMode", "Tree View") )
858 Вызывает check( InMode != NAME_None )
859 Объявляет — const FText* OutDesc = LocModes.Find( InMode );
860 Вызывает check( OutDesc )
861 Возвращает *OutDesc
```

<a id="sym-227439"></a>

## FConversationEditor::FocusWindow

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 864 · function

```
void FConversationEditor::FocusWindow(UObject * ObjectToFocusOn)
```

Передаёт управление FWorkflowCentricApplication::FocusWindow с аргументами ObjectToFocusOn. Сам вызов записан как отдельная инструкция.

AST · строки 864–867

```
866 Вызывает FWorkflowCentricApplication::FocusWindow(ObjectToFocusOn)
```

<a id="sym-227440"></a>

## FConversationEditor::OnNodeTitleCommitted

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 869 · function

```
void FConversationEditor::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

AST · строки 869–877

```
871 Если (NodeBeingChanged)
873   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ConversationRenameNode", "Rename Node"));
874   Вызывает NodeBeingChanged->Modify()
875   Вызывает NodeBeingChanged->OnRenameNode(NewText.ToString())
```

<a id="sym-227441"></a>

## FConversationEditor::GetToolkitName

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 879 · function

```
FText FConversationEditor::GetToolkitName() const
```

AST · строки 879–882

```
881 Возвращает ConversationAsset ? FAssetEditorToolkit::GetLabelForObject(ConversationAsset) : FText()
```

<a id="sym-227442"></a>

## FConversationEditor::GetToolkitToolTipText

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 884 · function

```
FText FConversationEditor::GetToolkitToolTipText() const
```

AST · строки 884–887

```
886 Возвращает ConversationAsset ? FAssetEditorToolkit::GetToolTipTextForObject(ConversationAsset) : FText()
```

<a id="sym-227443"></a>

## FConversationEditor::GetConversationAsset

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 889 · function

```
UConversationDatabase * FConversationEditor::GetConversationAsset() const
```

AST · строки 889–892

```
891 Возвращает ConversationAsset
```

<a id="sym-227444"></a>

## FConversationEditor::RefreshDebugger

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 894 · function

```
void FConversationEditor::RefreshDebugger()
```

Передаёт управление Debugger->Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 894–897

```
896 Вызывает Debugger->Refresh()
```

<a id="sym-227445"></a>

## FConversationEditor::CanCreateNewNodeClasses

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 899 · function

```
bool FConversationEditor::CanCreateNewNodeClasses() const
```

AST · строки 899–902

```
901 Возвращает !IsDebuggerReady()
```

<a id="sym-227446"></a>

## FConversationEditor::HandleCreateNewClassMenu

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 904 · function

```
TSharedRef<SWidget> FConversationEditor::HandleCreateNewClassMenu(UClass * BaseClass) const
```

AST · строки 904–913

```
906 Объявляет — FClassViewerInitializationOptions Options;
907 Записывает в Options.bShowUnloadedBlueprints значение true
908 Вызывает Options.ClassFilters.Add(MakeShareable( new FNewNodeClassFilter(BaseClass) ))
910 Объявляет — FOnClassPicked OnPicked( FOnClassPicked::CreateSP( this, &FConversationEditor::HandleNewNodeClassPicked ) );
912 Возвращает FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer").CreateClassViewer(Options, OnPicked)
```

<a id="sym-227447"></a>

## FConversationEditor::HandleNewNodeClassPicked

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 915 · function

```
void FConversationEditor::HandleNewNodeClassPicked(UClass * InClass) const
```

AST · строки 915–957

```
917 Если (ConversationAsset != nullptr)
919   Объявляет — const FString ClassName = FBlueprintEditorUtils::GetClassNameWithoutSuffix(InClass);
921   Объявляет — FString PathName = ConversationAsset->GetOutermost()->GetPathName();
922   Записывает в PathName значение FPaths::GetPath(PathName)
926   Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
927   Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveAssetDialogTitle", "Save Asset As")
928   Записывает в SaveAssetDialogConfig.DefaultPath значение PathName
929   Записывает в SaveAssetDialogConfig.DefaultAssetName значение ClassName + TEXT("_New")
930   Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::Disallow
932   Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
933   Объявляет — const FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
934   Если (!SaveObjectPath.IsEmpty())
936     Объявляет — const FString SavePackageName = FPackageName::ObjectPathToPackageName(SaveObjectPath);
937     Объявляет — const FString SavePackagePath = FPaths::GetPath(SavePackageName);
938     Объявляет — const FString SaveAssetName = FPaths::GetBaseFilename(SavePackageName);
940     Объявляет — UPackage* Package = CreatePackage(*SavePackageName);
941     Если (ensure(Package))
944       Если (UBlueprint* NewBP = FKismetEditorUtilities::CreateBlueprint(InClass, Package, FName(*SaveAssetName), BPTYPE_Normal, UBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass()))
946         Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(NewBP)
949         Вызывает FAssetRegistryModule::AssetCreated(NewBP)
952         Вызывает Package->MarkPackageDirty()
```

<a id="sym-227448"></a>

## FConversationEditor::FixupPastedNodes

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.cpp, строка 959 · function

```
void FConversationEditor::FixupPastedNodes(const TSet<UEdGraphNode * > & PastedGraphNodes,const TMap<FGuid,FGuid> & NewToOldNodeMapping)
```

Передаёт управление FAIGraphEditor::FixupPastedNodes с аргументами PastedGraphNodes, NewToOldNodeMapping. Сам вызов записан как отдельная инструкция.

AST · строки 959–964

```
961 Вызывает FAIGraphEditor::FixupPastedNodes(PastedGraphNodes, NewToOldNodeMapping)
```

<a id="sym-227449"></a>

## FConversationEditor::FConversationEditor

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 29 · prototype

```
FConversationEditor::FConversationEditor()
```

[Разбор связанной реализации](symbols-0228.md#sym-227386)

<a id="sym-227450"></a>

## FConversationEditor::~FConversationEditor

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 31 · prototype

```
FConversationEditor::~FConversationEditor()
```

[Разбор связанной реализации](symbols-0228.md#sym-227387)

Комментарий исходника

```
Destructor
```

<a id="sym-227451"></a>

## FConversationEditor::RegisterTabSpawners

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 35 · prototype

```
void FConversationEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0228.md#sym-227392)

<a id="sym-227452"></a>

## FConversationEditor::InitConversationEditor

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 37 · prototype

```
void FConversationEditor::InitConversationEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UObject * InObject)
```

[Разбор связанной реализации](symbols-0228.md#sym-227394)

<a id="sym-227453"></a>

## FConversationEditor::CreateConversationEditor

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 39 · prototype

```
TSharedRef<FConversationEditor> FConversationEditor::CreateConversationEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UObject * Object)
```

[Разбор связанной реализации](symbols-0228.md#sym-227388)

<a id="sym-227454"></a>

## FConversationEditor::GetToolkitFName

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 42 · prototype

```
FName FConversationEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227403)

Комментарий исходника

```
~ Begin IToolkit Interface
```

<a id="sym-227455"></a>

## FConversationEditor::GetBaseToolkitName

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 43 · prototype

```
FText FConversationEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227404)

<a id="sym-227456"></a>

## FConversationEditor::GetWorldCentricTabPrefix

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 44 · prototype

```
FString FConversationEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227405)

<a id="sym-227457"></a>

## FConversationEditor::GetWorldCentricTabColorScale

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 45 · prototype

```
FLinearColor FConversationEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227406)

<a id="sym-227458"></a>

## FConversationEditor::GetToolkitName

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 46 · prototype

```
FText FConversationEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227441)

<a id="sym-227459"></a>

## FConversationEditor::GetToolkitToolTipText

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 47 · prototype

```
FText FConversationEditor::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227442)

<a id="sym-227460"></a>

## FConversationEditor::FocusWindow

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 50 · prototype

```
void FConversationEditor::FocusWindow(UObject * ObjectToFocusOn=NULL)
```

[Разбор связанной реализации](symbols-0228.md#sym-227439)

<a id="sym-227461"></a>

## FConversationEditor::PostUndo

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 53 · prototype

```
void FConversationEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0228.md#sym-227389)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-227462"></a>

## FConversationEditor::PostRedo

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 54 · prototype

```
void FConversationEditor::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0228.md#sym-227390)

<a id="sym-227463"></a>

## FConversationEditor::NotifyPostChange

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 58 · prototype

```
void FConversationEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0228.md#sym-227391)

Комментарий исходника

```
~ Begin FNotifyHook Interface
```

<a id="sym-227464"></a>

## FConversationEditor::OnNodeDoubleClicked

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 62 · prototype

```
void FConversationEditor::OnNodeDoubleClicked(class UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-0228.md#sym-227424)

Комментарий исходника

```
Delegates
```

<a id="sym-227465"></a>

## FConversationEditor::OnGraphEditorFocused

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 63 · prototype

```
void FConversationEditor::OnGraphEditorFocused(const TSharedRef<SGraphEditor> & InGraphEditor)
```

[Разбор связанной реализации](symbols-0228.md#sym-227425)

<a id="sym-227466"></a>

## FConversationEditor::OnNodeTitleCommitted

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 64 · prototype

```
void FConversationEditor::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

[Разбор связанной реализации](symbols-0228.md#sym-227440)

<a id="sym-227467"></a>

## FConversationEditor::OnEnableBreakpoint

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 66 · prototype

```
void FConversationEditor::OnEnableBreakpoint()
```

[Разбор связанной реализации](symbols-0228.md#sym-227426)

<a id="sym-227468"></a>

## FConversationEditor::CanEnableBreakpoint

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 67 · prototype

```
bool FConversationEditor::CanEnableBreakpoint() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227427)

<a id="sym-227469"></a>

## FConversationEditor::OnToggleBreakpoint

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 68 · prototype

```
void FConversationEditor::OnToggleBreakpoint()
```

[Разбор связанной реализации](symbols-0228.md#sym-227434)

<a id="sym-227470"></a>

## FConversationEditor::CanToggleBreakpoint

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 69 · prototype

```
bool FConversationEditor::CanToggleBreakpoint() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227435)

<a id="sym-227471"></a>

## FConversationEditor::OnDisableBreakpoint

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 70 · prototype

```
void FConversationEditor::OnDisableBreakpoint()
```

[Разбор связанной реализации](symbols-0228.md#sym-227428)

<a id="sym-227472"></a>

## FConversationEditor::CanDisableBreakpoint

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 71 · prototype

```
bool FConversationEditor::CanDisableBreakpoint() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227429)

<a id="sym-227473"></a>

## FConversationEditor::OnAddBreakpoint

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 72 · prototype

```
void FConversationEditor::OnAddBreakpoint()
```

[Разбор связанной реализации](symbols-0228.md#sym-227430)

<a id="sym-227474"></a>

## FConversationEditor::CanAddBreakpoint

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 73 · prototype

```
bool FConversationEditor::CanAddBreakpoint() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227431)

<a id="sym-227475"></a>

## FConversationEditor::OnRemoveBreakpoint

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 74 · prototype

```
void FConversationEditor::OnRemoveBreakpoint()
```

[Разбор связанной реализации](symbols-0228.md#sym-227432)

<a id="sym-227476"></a>

## FConversationEditor::CanRemoveBreakpoint

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 75 · prototype

```
bool FConversationEditor::CanRemoveBreakpoint() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227433)

<a id="sym-227477"></a>

## FConversationEditor::SearchConversationDatabase

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 77 · prototype

```
void FConversationEditor::SearchConversationDatabase()
```

[Разбор связанной реализации](symbols-0228.md#sym-227417)

<a id="sym-227478"></a>

## FConversationEditor::CanSearchConversationDatabase

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 78 · prototype

```
bool FConversationEditor::CanSearchConversationDatabase() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227418)

<a id="sym-227479"></a>

## FConversationEditor::JumpToNode

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 80 · prototype

```
void FConversationEditor::JumpToNode(const UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-0228.md#sym-227436)

<a id="sym-227480"></a>

## FConversationEditor::IsPropertyEditable

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 82 · prototype

```
bool FConversationEditor::IsPropertyEditable() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227422)

<a id="sym-227481"></a>

## FConversationEditor::OnFinishedChangingProperties

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 83 · prototype

```
void FConversationEditor::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0228.md#sym-227423)

<a id="sym-227482"></a>

## FConversationEditor::UpdateToolbar

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 85 · prototype

```
void FConversationEditor::UpdateToolbar()
```

Реализация для этой записи пока не установлена.

<a id="sym-227483"></a>

## FConversationEditor::IsDebuggerReady

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 86 · prototype

```
bool FConversationEditor::IsDebuggerReady() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227399)

<a id="sym-227484"></a>

## FConversationEditor::IsDebuggerPaused

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 89 · prototype

```
bool FConversationEditor::IsDebuggerPaused() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227400)

Комментарий исходника

```
Get whether the debugger is currently running and the PIE session is paused
```

<a id="sym-227485"></a>

## FConversationEditor::OnGetDebuggerActorsMenu

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 91 · prototype

```
TSharedRef<class SWidget> FConversationEditor::OnGetDebuggerActorsMenu()
```

[Разбор связанной реализации](symbols-0228.md#sym-227419)

<a id="sym-227486"></a>

## FConversationEditor::GetDebuggerActorDesc

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 93 · prototype

```
FText FConversationEditor::GetDebuggerActorDesc() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227420)

Комментарий исходника

```
void OnDebuggerActorSelected(TWeakObjectPtr<UConversationComponent> InstanceToDebug);
```

<a id="sym-227487"></a>

## FConversationEditor::GetGraphAppearance

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 95 · prototype

```
FGraphAppearanceInfo FConversationEditor::GetGraphAppearance() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227402)

<a id="sym-227488"></a>

## FConversationEditor::InEditingMode

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 96 · prototype

```
bool FConversationEditor::InEditingMode(bool bGraphIsEditable) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227408)

<a id="sym-227489"></a>

## FConversationEditor::GetDebuggerDetailsVisibility

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 98 · prototype

```
EVisibility FConversationEditor::GetDebuggerDetailsVisibility() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227401)

<a id="sym-227490"></a>

## FConversationEditor::GetInjectedNodeVisibility

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 99 · prototype

```
EVisibility FConversationEditor::GetInjectedNodeVisibility() const
```

Реализация для этой записи пока не установлена.

<a id="sym-227491"></a>

## FConversationEditor::GetFocusedGraphPtr

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 101 · prototype

```
TWeakPtr<SGraphEditor> FConversationEditor::GetFocusedGraphPtr() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227437)

<a id="sym-227492"></a>

## FConversationEditor::GetLocalizedMode

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 108 · prototype

```
FText FConversationEditor::GetLocalizedMode(FName InMode)
```

[Разбор связанной реализации](symbols-0228.md#sym-227438)

Комментарий исходника

```
Get the localized text to display for the specified mode 
@param	InMode	The mode to display
@return the localized text representation of the mode
```

<a id="sym-227493"></a>

## FConversationEditor::GetToolbarBuilder

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 111 · function

```
TSharedPtr<class FConversationEditorToolbar> FConversationEditor::GetToolbarBuilder()
```

AST · строки 111–111

```
111 Возвращает ToolbarBuilder
```

<a id="sym-227494"></a>

## FConversationEditor::GetConversationAsset

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 114 · prototype

```
UConversationDatabase * FConversationEditor::GetConversationAsset() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227443)

Комментарий исходника

```
Get the behavior tree we are editing (if any)
```

<a id="sym-227495"></a>

## FConversationEditor::SpawnProperties

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 117 · prototype

```
TSharedRef<SWidget> FConversationEditor::SpawnProperties()
```

[Разбор связанной реализации](symbols-0228.md#sym-227410)

Комментарий исходника

```
Spawns the tab with the update graph inside
```

<a id="sym-227496"></a>

## FConversationEditor::SpawnSearch

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 120 · prototype

```
TSharedRef<SWidget> FConversationEditor::SpawnSearch()
```

[Разбор связанной реализации](symbols-0228.md#sym-227409)

Комментарий исходника

```
Spawns the search tab
```

<a id="sym-227497"></a>

## FConversationEditor::SpawnConversationTree

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 123 · prototype

```
TSharedRef<SWidget> FConversationEditor::SpawnConversationTree()
```

[Разбор связанной реализации](symbols-0228.md#sym-227411)

Комментарий исходника

```
Spawns the conversation tree tab
```

<a id="sym-227498"></a>

## FConversationEditor::RegisterToolbarTab

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 126 · prototype

```
void FConversationEditor::RegisterToolbarTab(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0228.md#sym-227393)

Комментарий исходника

```
@todo This is a hack for now until we reconcile the default toolbar with application modes [duplicated from counterpart in Blueprint Editor]
```

<a id="sym-227499"></a>

## FConversationEditor::RestoreConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 129 · prototype

```
void FConversationEditor::RestoreConversation()
```

[Разбор связанной реализации](symbols-0228.md#sym-227395)

Комментарий исходника

```
Restores the behavior tree graph we were editing or creates a new one if none is available
```

<a id="sym-227500"></a>

## FConversationEditor::SaveEditedObjectState

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 132 · prototype

```
void FConversationEditor::SaveEditedObjectState()
```

[Разбор связанной реализации](symbols-0228.md#sym-227396)

Комментарий исходника

```
Save the graph state for later editing
```

<a id="sym-227501"></a>

## FConversationEditor::HandleGetDebugKeyValue

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 135 · prototype

```
FText FConversationEditor::HandleGetDebugKeyValue(const FName & InKeyName,bool bUseCurrentState) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227397)

Комментарий исходника

```
Delegate handler for displaying debugger values
```

<a id="sym-227502"></a>

## FConversationEditor::HandleGetDebugTimeStamp

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 138 · prototype

```
float FConversationEditor::HandleGetDebugTimeStamp(bool bUseCurrentState) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227398)

Комментарий исходника

```
Delegate handler for retrieving timestamp to display
```

<a id="sym-227503"></a>

## FConversationEditor::CanCreateNewNodeClasses

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 141 · prototype

```
bool FConversationEditor::CanCreateNewNodeClasses() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227445)

Комментарий исходника

```
Are we allowed to create new node classes right now?
```

<a id="sym-227504"></a>

## FConversationEditor::HandleCreateNewClassMenu

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 144 · prototype

```
TSharedRef<SWidget> FConversationEditor::HandleCreateNewClassMenu(UClass * BaseClass) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227446)

Комментарий исходника

```
Create the menu used to make a new task node
```

<a id="sym-227505"></a>

## FConversationEditor::HandleNewNodeClassPicked

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 147 · prototype

```
void FConversationEditor::HandleNewNodeClassPicked(UClass * InClass) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227447)

Комментарий исходника

```
Handler for when a node class is picked
```

<a id="sym-227506"></a>

## FConversationEditor::FixupPastedNodes

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 150 · prototype

```
void FConversationEditor::FixupPastedNodes(const TSet<UEdGraphNode * > & PastedGraphNodes,const TMap<FGuid,FGuid> & NewToOldNodeMapping)
```

[Разбор связанной реализации](symbols-0228.md#sym-227448)

<a id="sym-227507"></a>

## FConversationEditor::CreateGraphEditorWidget

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 154 · prototype

```
TSharedRef<class SGraphEditor> FConversationEditor::CreateGraphEditorWidget(UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-0228.md#sym-227407)

Комментарий исходника

```
Create widget for graph editing
```

<a id="sym-227508"></a>

## FConversationEditor::CreateInternalWidgets

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 157 · prototype

```
void FConversationEditor::CreateInternalWidgets()
```

[Разбор связанной реализации](symbols-0228.md#sym-227413)

Комментарий исходника

```
Creates all internal widgets for the tabs to point at
```

<a id="sym-227509"></a>

## FConversationEditor::ExtendMenu

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 160 · prototype

```
void FConversationEditor::ExtendMenu()
```

[Разбор связанной реализации](symbols-0228.md#sym-227414)

Комментарий исходника

```
Add custom menu options
```

<a id="sym-227510"></a>

## FConversationEditor::BindCommonCommands

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 163 · prototype

```
void FConversationEditor::BindCommonCommands()
```

[Разбор связанной реализации](symbols-0228.md#sym-227416)

Комментарий исходника

```
Setup common commands
```

<a id="sym-227511"></a>

## FConversationEditor::BindDebuggerToolbarCommands

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 166 · prototype

```
void FConversationEditor::BindDebuggerToolbarCommands()
```

[Разбор связанной реализации](symbols-0228.md#sym-227421)

Комментарий исходника

```
Setup commands
```

<a id="sym-227512"></a>

## FConversationEditor::OnSelectedNodesChanged

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 169 · prototype

```
void FConversationEditor::OnSelectedNodesChanged(const TSet<class UObject * > & NewSelection)
```

[Разбор связанной реализации](symbols-0228.md#sym-227412)

Комментарий исходника

```
Called when the selection changes in the GraphEditor
```

<a id="sym-227513"></a>

## FConversationEditor::RefreshDebugger

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditor.h, строка 172 · prototype

```
void FConversationEditor::RefreshDebugger()
```

[Разбор связанной реализации](symbols-0228.md#sym-227444)

Комментарий исходника

```
Refresh the debugger's display
```

<a id="sym-227514"></a>

## FConversationEditorCommonCommands::FConversationEditorCommonCommands

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorCommands.cpp, строка 11 · function

```
FConversationEditorCommonCommands::FConversationEditorCommonCommands()
```

AST · строки 11–14

```
12 Инициализирует — : TCommands<FConversationEditorCommonCommands>("ConversationEditor.Common", LOCTEXT("ComversationEditorCommandsLabel", "Conversation Editor"), NAME_None, FAppStyle::GetAppStyleSetName())
13 Пустое тело функции.
```

<a id="sym-227515"></a>

## FConversationEditorCommonCommands::RegisterCommands

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorCommands.cpp, строка 16 · function

```
void FConversationEditorCommonCommands::RegisterCommands()
```

AST · строки 16–19

```
18 Вызывает UI_COMMAND(SearchConversation, "Search", "Search this conversation bank.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::F))
```

<a id="sym-227516"></a>

## FConversationDebuggerCommands::FConversationDebuggerCommands

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorCommands.cpp, строка 24 · function

```
FConversationDebuggerCommands::FConversationDebuggerCommands()
```

AST · строки 24–27

```
25 Инициализирует — : TCommands<FConversationDebuggerCommands>("ConversationEditor.Debugger", LOCTEXT("Debugger", "Debugger"), NAME_None, FAppStyle::GetAppStyleSetName())
26 Пустое тело функции.
```

<a id="sym-227517"></a>

## FConversationDebuggerCommands::RegisterCommands

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorCommands.cpp, строка 29 · function

```
void FConversationDebuggerCommands::RegisterCommands()
```

AST · строки 29–43

```
31 Вызывает UI_COMMAND(BackInto, "Back: Into", "Show state from previous step, can go into subtrees", EUserInterfaceActionType::Button, FInputChord())
32 Вызывает UI_COMMAND(BackOver, "Back: Over", "Show state from previous step, don't go into subtrees", EUserInterfaceActionType::Button, FInputChord())
33 Вызывает UI_COMMAND(ForwardInto, "Forward: Into", "Show state from next step, can go into subtrees", EUserInterfaceActionType::Button, FInputChord())
34 Вызывает UI_COMMAND(ForwardOver, "Forward: Over", "Show state from next step, don't go into subtrees", EUserInterfaceActionType::Button, FInputChord())
35 Вызывает UI_COMMAND(StepOut, "Step Out", "Show state from next step, leave current subtree", EUserInterfaceActionType::Button, FInputChord())
37 Вызывает UI_COMMAND(PausePlaySession, "Pause", "Pause simulation", EUserInterfaceActionType::Button, FInputChord())
38 Вызывает UI_COMMAND(ResumePlaySession, "Resume", "Resume simulation", EUserInterfaceActionType::Button, FInputChord() )
39 Вызывает UI_COMMAND(StopPlaySession, "Stop", "Stop simulation", EUserInterfaceActionType::Button, FInputChord())
41 Вызывает UI_COMMAND(CurrentValues, "Current", "View current values", EUserInterfaceActionType::RadioButton, FInputChord())
42 Вызывает UI_COMMAND(SavedValues, "Saved", "View saved values", EUserInterfaceActionType::RadioButton, FInputChord())
```

<a id="sym-227518"></a>

## FConversationEditorCommonCommands::FConversationEditorCommonCommands

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorCommands.h, строка 13 · prototype

```
FConversationEditorCommonCommands::FConversationEditorCommonCommands()
```

[Разбор связанной реализации](symbols-0228.md#sym-227514)

<a id="sym-227519"></a>

## FConversationEditorCommonCommands::RegisterCommands

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorCommands.h, строка 18 · prototype

```
void FConversationEditorCommonCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0228.md#sym-227515)

Комментарий исходника

```
Initialize commands
```

<a id="sym-227520"></a>

## FConversationDebuggerCommands::FConversationDebuggerCommands

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorCommands.h, строка 27 · prototype

```
FConversationDebuggerCommands::FConversationDebuggerCommands()
```

[Разбор связанной реализации](symbols-0228.md#sym-227516)

<a id="sym-227521"></a>

## FConversationDebuggerCommands::RegisterCommands

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorCommands.h, строка 43 · prototype

```
void FConversationDebuggerCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0228.md#sym-227517)

Комментарий исходника

```
Initialize commands
```

<a id="sym-227522"></a>

## FConversationEditorApplicationMode_GraphView::FConversationEditorApplicationMode_GraphView

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorModes.cpp, строка 12 · function

```
FConversationEditorApplicationMode_GraphView::FConversationEditorApplicationMode_GraphView(TSharedPtr<FConversationEditor> InConversationEditor)
```

AST · строки 12–55

```
13 Инициализирует — : FApplicationMode(FConversationEditor::GraphViewMode, FConversationEditor::GetLocalizedMode)
15 Записывает в ConversationEditor значение InConversationEditor
17 Вызывает ConversationEditorTabFactories.RegisterFactory(MakeShareable(new FConversationDetailsSummoner(InConversationEditor)))
18 Вызывает ConversationEditorTabFactories.RegisterFactory(MakeShareable(new FConversationSearchSummoner(InConversationEditor)))
19 Вызывает ConversationEditorTabFactories.RegisterFactory(MakeShareable(new FConversationTreeEditorSummoner(InConversationEditor)))
21 Записывает в TabLayout значение FTabManager::NewLayout( "Standalone_ConversationEditor_GraphView_Layout_v4" ) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) ->AddTab(FConversationEditorTabs::GraphEditorID, ETabState::ClosedTab) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.3f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.6f) ->AddTab(FConversationEditorTabs::GraphDetailsID, ETabState::OpenedTab) ->AddTab(FConversationEditorTabs::SearchID, ETabState::ClosedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.4f) ->AddTab(FConversationEditorTabs::TreeEditorID, ETabState::OpenedTab) ) ) )
53 Вызывает InConversationEditor->GetToolbarBuilder()->AddDebuggerToolbar(ToolbarExtender)
54 Вызывает InConversationEditor->GetToolbarBuilder()->AddConversationEditorToolbar(ToolbarExtender)
```

<a id="sym-227523"></a>

## FConversationEditorApplicationMode_GraphView::RegisterTabFactories

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorModes.cpp, строка 57 · function

```
void FConversationEditorApplicationMode_GraphView::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 57–66

```
59 Вызывает check(ConversationEditor.IsValid())
60 Объявляет — TSharedPtr<FConversationEditor> ConversationEditorPtr = ConversationEditor.Pin();
62 Вызывает ConversationEditorPtr->RegisterToolbarTab(InTabManager.ToSharedRef())
65 Вызывает ConversationEditorPtr->PushTabFactories(ConversationEditorTabFactories)
```

<a id="sym-227524"></a>

## FConversationEditorApplicationMode_GraphView::PreDeactivateMode

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorModes.cpp, строка 68 · function

```
void FConversationEditorApplicationMode_GraphView::PreDeactivateMode()
```

AST · строки 68–76

```
70 Вызывает FApplicationMode::PreDeactivateMode()
72 Вызывает check(ConversationEditor.IsValid())
73 Объявляет — TSharedPtr<FConversationEditor> ConversationEditorPtr = ConversationEditor.Pin();
75 Вызывает ConversationEditorPtr->SaveEditedObjectState()
```

<a id="sym-227525"></a>

## FConversationEditorApplicationMode_GraphView::PostActivateMode

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorModes.cpp, строка 78 · function

```
void FConversationEditorApplicationMode_GraphView::PostActivateMode()
```

AST · строки 78–86

```
81 Вызывает check(ConversationEditor.IsValid())
82 Объявляет — TSharedPtr<FConversationEditor> ConversationEditorPtr = ConversationEditor.Pin();
83 Вызывает ConversationEditorPtr->RestoreConversation()
85 Вызывает FApplicationMode::PostActivateMode()
```

<a id="sym-227526"></a>

## FConversationEditorApplicationMode_GraphView::FConversationEditorApplicationMode_GraphView

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorModes.h, строка 17 · prototype

```
FConversationEditorApplicationMode_GraphView::FConversationEditorApplicationMode_GraphView(TSharedPtr<FConversationEditor> InConversationEditor)
```

[Разбор связанной реализации](symbols-0228.md#sym-227522)

<a id="sym-227527"></a>

## FConversationEditorApplicationMode_GraphView::RegisterTabFactories

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorModes.h, строка 19 · prototype

```
void FConversationEditorApplicationMode_GraphView::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-0228.md#sym-227523)

<a id="sym-227528"></a>

## FConversationEditorApplicationMode_GraphView::PreDeactivateMode

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorModes.h, строка 20 · prototype

```
void FConversationEditorApplicationMode_GraphView::PreDeactivateMode()
```

[Разбор связанной реализации](symbols-0228.md#sym-227524)

<a id="sym-227529"></a>

## FConversationEditorApplicationMode_GraphView::PostActivateMode

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorModes.h, строка 21 · prototype

```
void FConversationEditorApplicationMode_GraphView::PostActivateMode()
```

[Разбор связанной реализации](symbols-0228.md#sym-227525)

<a id="sym-227530"></a>

## FConversationDetailsSummoner::FConversationDetailsSummoner

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.cpp, строка 15 · function

```
FConversationDetailsSummoner::FConversationDetailsSummoner(TSharedPtr<FConversationEditor> InConversationEditorPtr)
```

AST · строки 15–26

```
16 Инициализирует — : FWorkflowTabFactory(FConversationEditorTabs::GraphDetailsID, InConversationEditorPtr) , ConversationEditorPtr(InConversationEditorPtr)
19 Записывает в TabLabel значение LOCTEXT("ConversationDetailsLabel", "Details")
20 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.Components")
22 Записывает в bIsSingleton значение true
24 Записывает в ViewMenuDescription значение LOCTEXT("ConversationDetailsView", "Details")
25 Записывает в ViewMenuTooltip значение LOCTEXT("ConversationDetailsView_ToolTip", "Show the details view")
```

<a id="sym-227531"></a>

## FConversationDetailsSummoner::CreateTabBody

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.cpp, строка 28 · function

```
TSharedRef<SWidget> FConversationDetailsSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 28–32

```
30 Вызывает check(ConversationEditorPtr.IsValid())
31 Возвращает ConversationEditorPtr.Pin()->SpawnProperties()
```

<a id="sym-227532"></a>

## FConversationDetailsSummoner::GetTabToolTipText

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.cpp, строка 34 · function

```
FText FConversationDetailsSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "ConversationDetailsTabTooltip", "The behavior tree details tab allows editing of the properties of behavior tree nodes". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает LOCTEXT("ConversationDetailsTabTooltip", "The behavior tree details tab allows editing of the properties of behavior tree nodes")
```

<a id="sym-227533"></a>

## FConversationSearchSummoner::FConversationSearchSummoner

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.cpp, строка 42 · function

```
FConversationSearchSummoner::FConversationSearchSummoner(TSharedPtr<FConversationEditor> InConversationEditorPtr)
```

AST · строки 42–53

```
43 Инициализирует — : FWorkflowTabFactory(FConversationEditorTabs::SearchID, InConversationEditorPtr) , ConversationEditorPtr(InConversationEditorPtr)
46 Записывает в TabLabel значение LOCTEXT("ConversationSearchLabel", "Search")
47 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.FindResults")
49 Записывает в bIsSingleton значение true
51 Записывает в ViewMenuDescription значение LOCTEXT("ConversationSearchView", "Search")
52 Записывает в ViewMenuTooltip значение LOCTEXT("ConversationSearchView_ToolTip", "Show the behavior tree search tab")
```

<a id="sym-227534"></a>

## FConversationSearchSummoner::CreateTabBody

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.cpp, строка 55 · function

```
TSharedRef<SWidget> FConversationSearchSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 55–58

```
57 Возвращает ConversationEditorPtr.Pin()->SpawnSearch()
```

<a id="sym-227535"></a>

## FConversationSearchSummoner::GetTabToolTipText

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.cpp, строка 60 · function

```
FText FConversationSearchSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "ConversationSearchTabTooltip", "The behavior tree search tab allows searching within behavior tree nodes". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает LOCTEXT("ConversationSearchTabTooltip", "The behavior tree search tab allows searching within behavior tree nodes")
```

<a id="sym-227536"></a>

## FConversationTreeEditorSummoner::FConversationTreeEditorSummoner

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.cpp, строка 68 · function

```
FConversationTreeEditorSummoner::FConversationTreeEditorSummoner(TSharedPtr<FConversationEditor> InConversationEditorPtr)
```

AST · строки 68–79

```
69 Инициализирует — : FWorkflowTabFactory(FConversationEditorTabs::TreeEditorID, InConversationEditorPtr) , ConversationEditorPtr(InConversationEditorPtr)
72 Записывает в TabLabel значение LOCTEXT("ConversationTreeEditorLabel", "Conversation Tree")
73 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.Tree")
75 Записывает в bIsSingleton значение true
77 Записывает в ViewMenuDescription значение LOCTEXT("ConversationTreeEditorView", "Conversation Tree")
78 Записывает в ViewMenuTooltip значение LOCTEXT("ConversationTreeEditorView_ToolTip", "Conversation Tree")
```

<a id="sym-227537"></a>

## FConversationTreeEditorSummoner::CreateTabBody

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.cpp, строка 81 · function

```
TSharedRef<SWidget> FConversationTreeEditorSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 81–84

```
83 Возвращает ConversationEditorPtr.Pin()->SpawnConversationTree()
```

<a id="sym-227538"></a>

## FConversationTreeEditorSummoner::GetTabToolTipText

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.cpp, строка 86 · function

```
FText FConversationTreeEditorSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает FText()
```

<a id="sym-227539"></a>

## FConversationGraphEditorSummoner::FConversationGraphEditorSummoner

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.cpp, строка 94 · function

```
FConversationGraphEditorSummoner::FConversationGraphEditorSummoner(TSharedPtr<FConversationEditor> InConversationEditorPtr,FOnCreateGraphEditorWidget CreateGraphEditorWidgetCallback)
```

AST · строки 94–99

```
95 Инициализирует — : FDocumentTabFactoryForObjects<UEdGraph>(FConversationEditorTabs::GraphEditorID, InConversationEditorPtr) , ConversationEditorPtr(InConversationEditorPtr) , OnCreateGraphEditorWidget(CreateGraphEditorWidgetCallback)
98 Пустое тело функции.
```

<a id="sym-227540"></a>

## FConversationGraphEditorSummoner::OnTabActivated

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.cpp, строка 101 · function

```
void FConversationGraphEditorSummoner::OnTabActivated(TSharedPtr<SDockTab> Tab) const
```

AST · строки 101–106

```
103 Вызывает check(ConversationEditorPtr.IsValid())
104 Объявляет — TSharedRef<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(Tab->GetContent());
105 Вызывает ConversationEditorPtr.Pin()->OnGraphEditorFocused(GraphEditor)
```

<a id="sym-227541"></a>

## FConversationGraphEditorSummoner::OnTabRefreshed

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.cpp, строка 108 · function

```
void FConversationGraphEditorSummoner::OnTabRefreshed(TSharedPtr<SDockTab> Tab) const
```

AST · строки 108–112

```
110 Объявляет — TSharedRef<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(Tab->GetContent());
111 Вызывает GraphEditor->NotifyGraphChanged()
```

<a id="sym-227542"></a>

## FConversationGraphEditorSummoner::ConstructTabNameForObject

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.cpp, строка 114 · function

```
TAttribute<FText> FConversationGraphEditorSummoner::ConstructTabNameForObject(UEdGraph * DocumentID) const
```

AST · строки 114–117

```
116 Возвращает TAttribute<FText>( FText::FromString( DocumentID->GetName() ) )
```

<a id="sym-227543"></a>

## FConversationGraphEditorSummoner::CreateTabBodyForObject

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.cpp, строка 119 · function

```
TSharedRef<SWidget> FConversationGraphEditorSummoner::CreateTabBodyForObject(const FWorkflowTabSpawnInfo & Info,UEdGraph * DocumentID) const
```

Возвращает результат OnCreateGraphEditorWidget.Execute с аргументами DocumentID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает OnCreateGraphEditorWidget.Execute(DocumentID)
```

<a id="sym-227544"></a>

## FConversationGraphEditorSummoner::GetTabIconForObject

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.cpp, строка 124 · function

```
const FSlateBrush * FConversationGraphEditorSummoner::GetTabIconForObject(const FWorkflowTabSpawnInfo & Info,UEdGraph * DocumentID) const
```

Возвращает результат FAppStyle::GetBrush с аргументами "NoBrush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает FAppStyle::GetBrush("NoBrush")
```

<a id="sym-227545"></a>

## FConversationGraphEditorSummoner::SaveState

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.cpp, строка 129 · function

```
void FConversationGraphEditorSummoner::SaveState(TSharedPtr<SDockTab> Tab,TSharedPtr<FTabPayload> Payload) const
```

AST · строки 129–142

```
131 Вызывает check(ConversationEditorPtr.IsValid())
132 Вызывает check(ConversationEditorPtr.Pin()->GetConversationAsset())
134 Объявляет — TSharedRef<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(Tab->GetContent());
136 Объявляет — FVector2f ViewLocation;
137 Объявляет — float ZoomAmount;
138 Вызывает GraphEditor->GetViewLocation(ViewLocation, ZoomAmount)
140 Объявляет — UEdGraph* Graph = FTabPayload_UObject::CastChecked<UEdGraph>(Payload);
141 Вызывает ConversationEditorPtr.Pin()->GetConversationAsset()->LastEditedDocuments.Add(FEditedDocumentInfo(Graph, ViewLocation, ZoomAmount))
```

<a id="sym-227546"></a>

## FConversationDetailsSummoner::FConversationDetailsSummoner

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.h, строка 15 · prototype

```
FConversationDetailsSummoner::FConversationDetailsSummoner(TSharedPtr<FConversationEditor> InConversationEditorPtr)
```

[Разбор связанной реализации](symbols-0228.md#sym-227530)

<a id="sym-227547"></a>

## FConversationDetailsSummoner::CreateTabBody

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.h, строка 17 · prototype

```
TSharedRef<SWidget> FConversationDetailsSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227531)

<a id="sym-227548"></a>

## FConversationDetailsSummoner::GetTabToolTipText

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.h, строка 18 · prototype

```
FText FConversationDetailsSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227532)

<a id="sym-227549"></a>

## FConversationSearchSummoner::FConversationSearchSummoner

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.h, строка 27 · prototype

```
FConversationSearchSummoner::FConversationSearchSummoner(TSharedPtr<FConversationEditor> InConversationEditorPtr)
```

[Разбор связанной реализации](symbols-0228.md#sym-227533)

<a id="sym-227550"></a>

## FConversationSearchSummoner::CreateTabBody

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.h, строка 29 · prototype

```
TSharedRef<SWidget> FConversationSearchSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227534)

<a id="sym-227551"></a>

## FConversationSearchSummoner::GetTabToolTipText

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.h, строка 30 · prototype

```
FText FConversationSearchSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227535)

<a id="sym-227552"></a>

## FConversationTreeEditorSummoner::FConversationTreeEditorSummoner

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.h, строка 39 · prototype

```
FConversationTreeEditorSummoner::FConversationTreeEditorSummoner(TSharedPtr<FConversationEditor> InConversationEditorPtr)
```

[Разбор связанной реализации](symbols-0228.md#sym-227536)

<a id="sym-227553"></a>

## FConversationTreeEditorSummoner::CreateTabBody

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.h, строка 41 · prototype

```
TSharedRef<SWidget> FConversationTreeEditorSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227537)

<a id="sym-227554"></a>

## FConversationTreeEditorSummoner::GetTabToolTipText

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.h, строка 42 · prototype

```
FText FConversationTreeEditorSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227538)

<a id="sym-227555"></a>

## FConversationGraphEditorSummoner::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.h, строка 51 · prototype

```
FConversationGraphEditorSummoner::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SGraphEditor>,FOnCreateGraphEditorWidget,UEdGraph *)
```

Явное объявление · строки 51–51

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SGraphEditor>,FOnCreateGraphEditorWidget,UEdGraph *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-227556"></a>

## FConversationGraphEditorSummoner::FConversationGraphEditorSummoner

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.h, строка 53 · prototype

```
FConversationGraphEditorSummoner::FConversationGraphEditorSummoner(TSharedPtr<FConversationEditor> InConversationEditorPtr,FOnCreateGraphEditorWidget CreateGraphEditorWidgetCallback)
```

[Разбор связанной реализации](symbols-0228.md#sym-227539)

<a id="sym-227557"></a>

## FConversationGraphEditorSummoner::OnTabActivated

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.h, строка 55 · prototype

```
void FConversationGraphEditorSummoner::OnTabActivated(TSharedPtr<SDockTab> Tab) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227540)

<a id="sym-227558"></a>

## FConversationGraphEditorSummoner::OnTabRefreshed

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.h, строка 56 · prototype

```
void FConversationGraphEditorSummoner::OnTabRefreshed(TSharedPtr<SDockTab> Tab) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227541)

<a id="sym-227559"></a>

## FConversationGraphEditorSummoner::ConstructTabNameForObject

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.h, строка 59 · prototype

```
TAttribute<FText> FConversationGraphEditorSummoner::ConstructTabNameForObject(UEdGraph * DocumentID) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227542)

<a id="sym-227560"></a>

## FConversationGraphEditorSummoner::CreateTabBodyForObject

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.h, строка 60 · prototype

```
TSharedRef<SWidget> FConversationGraphEditorSummoner::CreateTabBodyForObject(const FWorkflowTabSpawnInfo & Info,UEdGraph * DocumentID) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227543)

<a id="sym-227561"></a>

## FConversationGraphEditorSummoner::GetTabIconForObject

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.h, строка 61 · prototype

```
const FSlateBrush * FConversationGraphEditorSummoner::GetTabIconForObject(const FWorkflowTabSpawnInfo & Info,UEdGraph * DocumentID) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227544)

<a id="sym-227562"></a>

## FConversationGraphEditorSummoner::SaveState

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorTabFactories.h, строка 62 · prototype

```
void FConversationGraphEditorSummoner::SaveState(TSharedPtr<SDockTab> Tab,TSharedPtr<FTabPayload> Payload) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227545)

<a id="sym-227563"></a>

## SConversationModeSeparator::SLATE_BEGIN_ARGS

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorToolbar.cpp, строка 21 · function

```
SConversationModeSeparator::SLATE_BEGIN_ARGS(SConversationModeSeparator)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-227564"></a>

## SConversationModeSeparator::SLATE_END_ARGS

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorToolbar.cpp, строка 22 · function

```
SConversationModeSeparator::SLATE_END_ARGS()
```

Границы Ctags · строки 22–31

```
26 Вызывает SBorder::Construct( SBorder::FArguments() .BorderImage(FAppStyle::GetBrush("BlueprintEditor.PipelineSeparator")) .Padding(0.0f) )
```

<a id="sym-227565"></a>

## SConversationModeSeparator::ComputeDesiredSize

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorToolbar.cpp, строка 34 · function

```
FVector2D SConversationModeSeparator::ComputeDesiredSize(float) const
```

AST · строки 34–39

```
36 Объявляет — const float Height = 20.0f;
37 Объявляет — const float Thickness = 16.0f;
38 Возвращает FVector2D(Thickness, Height)
```

<a id="sym-227566"></a>

## FConversationEditorToolbar::AddDebuggerToolbar

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorToolbar.cpp, строка 43 · function

```
void FConversationEditorToolbar::AddDebuggerToolbar(TSharedPtr<FExtender> Extender)
```

AST · строки 43–91

```
46 Операция — struct Local { static void FillToolbar(FToolBarBuilder& ToolbarBuilder, TWeakPtr<FConversationEditor> ConversationEditor) { TSharedPtr<FConversationEditor> ConversationEditorPtr = ConversationEditor.Pin(); const bool bCanShowDebugger = ConversationEditorPtr->IsDebuggerReady(); if (bCanShowDebugger) { TSharedRef<SWidget> SelectionBox = SNew(SComboButton) .OnGetMenuContent(ConversationEditorPtr.Get(), &FConversationEditor::OnGetDebuggerActorsMenu ) .ButtonContent() [ SNew(STextBlock) .ToolTipText( LOCTEXT("SelectDebugActor", "Pick actor to debug") ) .Text(ConversationEditorPtr.Get(), &FConversationEditor::GetDebuggerActorDesc ) ]; ToolbarBuilder.BeginSection("CachedState"); { ToolbarBuilder.AddToolBarButton(FConversationDebuggerCommands::Get().BackOver); ToolbarBuilder.AddToolBarButton(FConversationDebuggerCommands::Get().BackInto); ToolbarBuilder.AddToolBarButton(FConversationDebuggerCommands::Get().ForwardInto); ToolbarBuilder.AddToolBarButton(FConversationDebuggerCommands::Get().ForwardOver); ToolbarBuilder.AddToolBarButton(FConversationDebuggerCommands::Get().StepOut); } ToolbarBuilder.EndSection(); ToolbarBuilder.BeginSection("World"); { ToolbarBuilder.AddToolBarButton(FConversationDebuggerCommands::Get().PausePlaySession); ToolbarBuilder.AddToolBarButton(FConversationDebuggerCommands::Get().ResumePlaySession); ToolbarBuilder.AddToolBarButton(FConversationDebuggerCommands::Get().StopPlaySession); ToolbarBuilder.AddSeparator(); ToolbarBuilder.AddWidget(SelectionBox); } ToolbarBuilder.EndSection(); } } }
86 Объявляет — TSharedPtr<FConversationEditor> ConversationEditorPtr = ConversationEditor.Pin();
88 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
89 Вызывает ToolbarExtender->AddToolBarExtension("Asset", EExtensionHook::After, ConversationEditorPtr->GetToolkitCommands(), FToolBarExtensionDelegate::CreateStatic( &Local::FillToolbar, ConversationEditor ))
90 Вызывает ConversationEditorPtr->AddToolbarExtender(ToolbarExtender)
```

<a id="sym-227567"></a>

## FConversationEditorToolbar::AddDebuggerToolbar::Local::FillToolbar

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorToolbar.cpp, строка 48 · function

```
void FConversationEditorToolbar::AddDebuggerToolbar::Local::FillToolbar(FToolBarBuilder & ToolbarBuilder,TWeakPtr<FConversationEditor> ConversationEditor)
```

AST · строки 48–83

```
50 Объявляет — TSharedPtr<FConversationEditor> ConversationEditorPtr = ConversationEditor.Pin();
52 Объявляет — const bool bCanShowDebugger = ConversationEditorPtr->IsDebuggerReady();
53 Если (bCanShowDebugger)
55   Объявляет — TSharedRef<SWidget> SelectionBox = SNew(SComboButton) .OnGetMenuContent(ConversationEditorPtr.Get(), &FConversationEditor::OnGetDebuggerActorsMenu ) .ButtonContent() [ SNew(STextBlock) .ToolTipText( LOCTEXT("SelectDebugActor", "Pick actor to debug") ) .Text(ConversationEditorPtr.Get(), &FConversationEditor::GetDebuggerActorDesc ) ];
64   Вызывает ToolbarBuilder.BeginSection("CachedState")
66   Вызывает ToolbarBuilder.AddToolBarButton(FConversationDebuggerCommands::Get().BackOver)
67   Вызывает ToolbarBuilder.AddToolBarButton(FConversationDebuggerCommands::Get().BackInto)
68   Вызывает ToolbarBuilder.AddToolBarButton(FConversationDebuggerCommands::Get().ForwardInto)
69   Вызывает ToolbarBuilder.AddToolBarButton(FConversationDebuggerCommands::Get().ForwardOver)
70   Вызывает ToolbarBuilder.AddToolBarButton(FConversationDebuggerCommands::Get().StepOut)
72   Вызывает ToolbarBuilder.EndSection()
73   Вызывает ToolbarBuilder.BeginSection("World")
75   Вызывает ToolbarBuilder.AddToolBarButton(FConversationDebuggerCommands::Get().PausePlaySession)
76   Вызывает ToolbarBuilder.AddToolBarButton(FConversationDebuggerCommands::Get().ResumePlaySession)
77   Вызывает ToolbarBuilder.AddToolBarButton(FConversationDebuggerCommands::Get().StopPlaySession)
78   Вызывает ToolbarBuilder.AddSeparator()
79   Вызывает ToolbarBuilder.AddWidget(SelectionBox)
81   Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-227568"></a>

## FConversationEditorToolbar::AddConversationEditorToolbar

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorToolbar.cpp, строка 94 · function

```
void FConversationEditorToolbar::AddConversationEditorToolbar(TSharedPtr<FExtender> Extender)
```

AST · строки 94–102

```
96 Вызывает check(ConversationEditor.IsValid())
97 Объявляет — TSharedPtr<FConversationEditor> ConversationEditorPtr = ConversationEditor.Pin();
99 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
100 Вызывает ToolbarExtender->AddToolBarExtension("Asset", EExtensionHook::After, ConversationEditorPtr->GetToolkitCommands(), FToolBarExtensionDelegate::CreateSP( this, &FConversationEditorToolbar::FillConversationEditorToolbar ))
101 Вызывает ConversationEditorPtr->AddToolbarExtender(ToolbarExtender)
```

<a id="sym-227569"></a>

## FConversationEditorToolbar::FillConversationEditorToolbar

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorToolbar.cpp, строка 104 · function

```
void FConversationEditorToolbar::FillConversationEditorToolbar(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 104–157

```
106 Вызывает check(ConversationEditor.IsValid())
107 Объявляет — TSharedPtr<FConversationEditor> ConversationEditorPtr = ConversationEditor.Pin();
109 Если (!ConversationEditorPtr->IsDebuggerReady() && ConversationEditorPtr->GetCurrentMode() == FConversationEditor::GraphViewMode)
117   Вызывает ToolbarBuilder.BeginSection("Conversation")
119   Вызывает ToolbarBuilder.AddComboButton( FUIAction( FExecuteAction(), FCanExecuteAction::CreateSP(ConversationEditorPtr.Get(), &FConversationEditor::CanCreateNewNodeClasses), FIsActionChecked() ), FOnGetContent::CreateSP(ConversationEditorPtr.Get(), &FConversationEditor::HandleCreateNewClassMenu, UConversationTaskNode::StaticClass()), LOCTEXT("NewTask_Label", "New Task"), LOCTEXT("NewTask_ToolTip", "Create a new task node Blueprint from a base class"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "BTEditor.Graph.NewTask") )
131   Вызывает ToolbarBuilder.AddComboButton( FUIAction( FExecuteAction(), FCanExecuteAction::CreateSP(ConversationEditorPtr.Get(), &FConversationEditor::CanCreateNewNodeClasses), FIsActionChecked() ), FOnGetContent::CreateSP(ConversationEditorPtr.Get(), &FConversationEditor::HandleCreateNewClassMenu, UConversationRequirementNode::StaticClass()), LOCTEXT("NewRequirement_Label", "New Requirement"), LOCTEXT("NewRequirement_ToolTip", "Create a new requirement node Blueprint from a base class"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "BTEditor.Graph.NewDecorator") )
143   Вызывает ToolbarBuilder.AddComboButton( FUIAction( FExecuteAction(), FCanExecuteAction::CreateSP(ConversationEditorPtr.Get(), &FConversationEditor::CanCreateNewNodeClasses), FIsActionChecked() ), FOnGetContent::CreateSP(ConversationEditorPtr.Get(), &FConversationEditor::HandleCreateNewClassMenu, UConversationSideEffectNode::StaticClass()), LOCTEXT("NewSideEffect_Label", "New Side Effect"), LOCTEXT("NewSideEffect_ToolTip", "Create a new side effect node Blueprint from a base class"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "BTEditor.Graph.NewService") )
155   Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-227570"></a>

## FConversationEditorToolbar::FConversationEditorToolbar

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorToolbar.h, строка 15 · function

```
FConversationEditorToolbar::FConversationEditorToolbar(TSharedPtr<FConversationEditor> InConversationEditor)
```

AST · строки 15–16

```
16 Инициализирует — : ConversationEditor(InConversationEditor)
16 Пустое тело функции.
```

<a id="sym-227571"></a>

## FConversationEditorToolbar::AddDebuggerToolbar

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorToolbar.h, строка 18 · prototype

```
void FConversationEditorToolbar::AddDebuggerToolbar(TSharedPtr<FExtender> Extender)
```

[Разбор связанной реализации](symbols-0228.md#sym-227566)

<a id="sym-227572"></a>

## FConversationEditorToolbar::AddConversationEditorToolbar

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorToolbar.h, строка 19 · prototype

```
void FConversationEditorToolbar::AddConversationEditorToolbar(TSharedPtr<FExtender> Extender)
```

[Разбор связанной реализации](symbols-0228.md#sym-227568)

<a id="sym-227573"></a>

## FConversationEditorToolbar::FillDebuggerToolbar

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorToolbar.h, строка 22 · prototype

```
void FConversationEditorToolbar::FillDebuggerToolbar(FToolBarBuilder & ToolbarBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-227574"></a>

## FConversationEditorToolbar::FillConversationEditorToolbar

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorToolbar.h, строка 23 · prototype

```
void FConversationEditorToolbar::FillConversationEditorToolbar(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0228.md#sym-227569)

<a id="sym-227575"></a>

## ConversationEditorUtils::GetSelectionForPropertyEditor

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorUtils.cpp, строка 6 · function

```
TArray<UObject * > ConversationEditorUtils::GetSelectionForPropertyEditor(const TSet<UObject * > & InSelection,FPropertySelectionInfo & OutSelectionInfo)
```

AST · строки 6–22

```
8 Объявляет — TArray<UObject*> Selection;
10 Перебор — for (UObject* SelectionEntry : InSelection)
12   Если (UConversationGraphNode* ConversationNode = Cast<UConversationGraphNode>(SelectionEntry))
14     Вызывает Selection.Add(ConversationNode->NodeInstance)
15     Переходит к следующей итерации — continue;
18   Вызывает Selection.Add(SelectionEntry)
21 Возвращает Selection
```

<a id="sym-227576"></a>

## ConversationEditorUtils::FPropertySelectionInfo::FPropertySelectionInfo

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorUtils.h, строка 11 · function

```
ConversationEditorUtils::FPropertySelectionInfo::FPropertySelectionInfo()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-227577"></a>

## ConversationEditorUtils::GetSelectionForPropertyEditor

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/ConversationEditorUtils.h, строка 17 · prototype

```
TArray<UObject * > ConversationEditorUtils::GetSelectionForPropertyEditor(const TSet<UObject * > & InSelection,FPropertySelectionInfo & OutSelectionInfo)
```

[Разбор связанной реализации](symbols-0228.md#sym-227575)

Комментарий исходника

```
Given a selection of nodes, return the instances that should be selected be selected for editing in the property panel
```

<a id="sym-227578"></a>

## FFindInConversationResult::FFindInConversationResult

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.cpp, строка 20 · function

```
FFindInConversationResult::FFindInConversationResult(const FString & InValue)
```

AST · строки 20–23

```
21 Инициализирует — : Value(InValue), GraphNode(NULL)
22 Пустое тело функции.
```

<a id="sym-227579"></a>

## FFindInConversationResult::FFindInConversationResult

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.cpp, строка 25 · function

```
FFindInConversationResult::FFindInConversationResult(const FString & InValue,TSharedPtr<FFindInConversationResult> & InParent,UEdGraphNode * InNode)
```

AST · строки 25–28

```
26 Инициализирует — : Value(InValue), GraphNode(InNode), Parent(InParent)
27 Пустое тело функции.
```

<a id="sym-227580"></a>

## FFindInConversationResult::SetNodeHighlight

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.cpp, строка 30 · function

```
void FFindInConversationResult::SetNodeHighlight(bool bHighlight)
```

AST · строки 30–40

```
31 Пустое тело функции.
```

<a id="sym-227581"></a>

## FFindInConversationResult::CreateIcon

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.cpp, строка 42 · function

```
TSharedRef<SWidget> FFindInConversationResult::CreateIcon() const
```

AST · строки 42–67

```
44 Объявляет — FSlateColor IconColor = FSlateColor::UseForeground();
45 Объявляет — const FSlateBrush* Brush = NULL;
47 Если (GraphNode.IsValid())
60   Записывает в Brush значение FAppStyle::GetBrush(TEXT("GraphEditor.FIB_Event"))
64 Возвращает SNew(SImage) .Image(Brush) .ColorAndOpacity(IconColor)
```

<a id="sym-227582"></a>

## FFindInConversationResult::OnClick

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.cpp, строка 69 · function

```
FReply FFindInConversationResult::OnClick(TWeakPtr<class FConversationEditor> ConversationEditorPtr,TSharedPtr<FFindInConversationResult> Root)
```

AST · строки 69–84

```
71 Если (ConversationEditorPtr.IsValid() && GraphNode.IsValid())
73   Если (Parent.IsValid() && Parent.HasSameObject(Root.Get()))
75     Вызывает ConversationEditorPtr.Pin()->JumpToNode(GraphNode.Get())
77   Иначе
79     Вызывает ConversationEditorPtr.Pin()->JumpToNode(Parent.Pin()->GraphNode.Get())
83 Возвращает FReply::Handled()
```

<a id="sym-227583"></a>

## FFindInConversationResult::GetNodeTypeText

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.cpp, строка 86 · function

```
FString FFindInConversationResult::GetNodeTypeText() const
```

AST · строки 86–103

```
88 Если (GraphNode.IsValid())
90   Объявляет — FString NodeClassName = GraphNode->GetClass()->GetName();
91   Объявляет — int32 Pos = NodeClassName.Find("_");
92   Если (Pos == INDEX_NONE)
94     Возвращает NodeClassName
96   Иначе
98     Возвращает NodeClassName.RightChop(Pos + 1)
102 Возвращает FString()
```

<a id="sym-227584"></a>

## FFindInConversationResult::GetCommentText

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.cpp, строка 105 · function

```
FString FFindInConversationResult::GetCommentText() const
```

AST · строки 105–113

```
107 Если (GraphNode.IsValid())
109   Возвращает GraphNode->NodeComment
112 Возвращает FString()
```

<a id="sym-227585"></a>

## SFindInConversation::Construct

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.cpp, строка 118 · function

```
void SFindInConversation::Construct(const FArguments & InArgs,TSharedPtr<FConversationEditor> InConversationEditor)
```

AST · строки 118–154

```
120 Записывает в ConversationEditorPtr значение InConversationEditor
122 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) [ SAssignNew(SearchTextField, SSearchBox) .HintText(LOCTEXT("ConversationSearchHint", "Enter text to find nodes...")) .OnTextChanged(this, &SFindInConversation::OnSearchTextChanged) .OnTextCommitted(this, &SFindInConversation::OnSearchTextCommitted) ] ] +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.f, 4.f, 0.f, 0.f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SAssignNew(TreeView, STreeViewType) .TreeItemsSource(&ItemsFound) .OnGenerateRow(this, &SFindInConversation::OnGenerateRow) .OnGetChildren(this, &SFindInConversation::OnGetChildren) .OnSelectionChanged(this, &SFindInConversation::OnTreeSelectionChanged) .SelectionMode(ESelectionMode::Multi) ] ] ]
```

<a id="sym-227586"></a>

## SFindInConversation::FocusForUse

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.cpp, строка 156 · function

```
void SFindInConversation::FocusForUse()
```

AST · строки 156–164

```
159 Объявляет — FWidgetPath FilterTextBoxWidgetPath;
160 Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked(SearchTextField.ToSharedRef(), FilterTextBoxWidgetPath)
163 Вызывает FSlateApplication::Get().SetKeyboardFocus(FilterTextBoxWidgetPath, EFocusCause::SetDirectly)
```

<a id="sym-227587"></a>

## SFindInConversation::OnSearchTextChanged

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.cpp, строка 166 · function

```
void SFindInConversation::OnSearchTextChanged(const FText & Text)
```

AST · строки 166–171

```
168 Записывает в SearchValue значение Text.ToString()
170 Вызывает InitiateSearch()
```

<a id="sym-227588"></a>

## SFindInConversation::OnSearchTextCommitted

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.cpp, строка 173 · function

```
void SFindInConversation::OnSearchTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

Передаёт управление OnSearchTextChanged с аргументами Text. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает OnSearchTextChanged(Text)
```

<a id="sym-227589"></a>

## SFindInConversation::InitiateSearch

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.cpp, строка 178 · function

```
void SFindInConversation::InitiateSearch()
```

AST · строки 178–207

```
180 Объявляет — TArray<FString> Tokens;
181 Вызывает SearchValue.ParseIntoArray(Tokens, TEXT(" "), true)
183 Цикл — for (auto It(ItemsFound.CreateIterator()); It; ++It)
185   Вызывает (*It).Get()->SetNodeHighlight(false)
186   Вызывает TreeView->SetItemExpansion(*It, false)
188 Вызывает ItemsFound.Empty()
189 Если (Tokens.Num() > 0)
191   Записывает в HighlightText значение FText::FromString(SearchValue)
192   Вызывает MatchTokens(Tokens)
196 Если (ItemsFound.Num() == 0)
198   Вызывает ItemsFound.Add(FSearchResult(new FFindInConversationResult(LOCTEXT("ConversationSearchNoResults", "No Results found").ToString())))
201 Вызывает TreeView->RequestTreeRefresh()
203 Цикл — for (auto It(ItemsFound.CreateIterator()); It; ++It)
205   Вызывает TreeView->SetItemExpansion(*It, true)
```

<a id="sym-227590"></a>

## SFindInConversation::MatchTokens

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.cpp, строка 209 · function

```
void SFindInConversation::MatchTokens(const TArray<FString> & Tokens)
```

AST · строки 209–253

```
211 Вызывает RootSearchResult.Reset()
213 Объявляет — TWeakPtr<SGraphEditor> FocusedGraphEditor = ConversationEditorPtr.Pin()->GetFocusedGraphPtr();
214 Объявляет — UEdGraph* Graph = NULL;
215 Если (FocusedGraphEditor.IsValid())
217   Записывает в Graph значение FocusedGraphEditor.Pin()->GetCurrentGraph()
220 Если (Graph == NULL)
222   Завершает вызов без значения
225 Записывает в RootSearchResult значение FSearchResult(new FFindInConversationResult(FString("ConversationRoot")))
227 Цикл — for (auto It(Graph->Nodes.CreateConstIterator()); It; ++It)
229   Объявляет — UEdGraphNode* Node = *It;
231   Объявляет — const FString NodeName = Node->GetNodeTitle(ENodeTitleType::ListView).ToString();
232   Объявляет — FSearchResult NodeResult(new FFindInConversationResult(NodeName, RootSearchResult, Node));
234   Объявляет — FString NodeSearchString = NodeName + Node->GetClass()->GetName() + Node->NodeComment;
235   Записывает в NodeSearchString значение NodeSearchString.Replace(TEXT(" "), TEXT(""))
237   Объявляет — bool bNodeMatchesSearch = StringMatchesSearchTokens(Tokens, NodeSearchString);
239   Если (UConversationGraphNode* ConversationNode = Cast<UConversationGraphNode>(Node))
241     Перебор — for (UAIGraphNode* SubNode : ConversationNode->SubNodes)
243       Вызывает MatchTokensInChild(Tokens, SubNode, NodeResult)
247   Если ((NodeResult->Children.Num() > 0) || bNodeMatchesSearch)
249     Вызывает NodeResult->SetNodeHighlight(true)
250     Вызывает ItemsFound.Add(NodeResult)
```

<a id="sym-227591"></a>

## SFindInConversation::MatchTokensInChild

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.cpp, строка 255 · function

```
void SFindInConversation::MatchTokensInChild(const TArray<FString> & Tokens,UEdGraphNode * Child,FSearchResult ParentNode)
```

AST · строки 255–270

```
257 Если (Child == NULL)
259   Завершает вызов без значения
262 Объявляет — FString ChildName = Child->GetNodeTitle(ENodeTitleType::ListView).ToString();
263 Объявляет — FString ChildSearchString = ChildName + Child->GetClass()->GetName() + Child->NodeComment;
264 Записывает в ChildSearchString значение ChildSearchString.Replace(TEXT(" "), TEXT(""))
265 Если (StringMatchesSearchTokens(Tokens, ChildSearchString))
267   Объявляет — FSearchResult DecoratorResult(new FFindInConversationResult(ChildName, ParentNode, Child));
268   Вызывает ParentNode->Children.Add(DecoratorResult)
```

<a id="sym-227592"></a>

## SFindInConversation::OnGenerateRow

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.cpp, строка 272 · function

```
TSharedRef<ITableRow> SFindInConversation::OnGenerateRow(FSearchResult InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 272–319

```
274 Возвращает SNew(STableRow< TSharedPtr<FFindInConversationResult> >, OwnerTable) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .WidthOverride(450.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ InItem->CreateIcon() ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(2, 0) [ SNew(STextBlock) .Text(FText::FromString(InItem->Value)) .HighlightText(HighlightText) ] ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(InItem->GetNodeTypeText())) .HighlightText(HighlightText) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(InItem->GetCommentText())) .ColorAndOpacity(FLinearColor::Yellow) .HighlightText(HighlightText) ] ]
```

<a id="sym-227593"></a>

## SFindInConversation::OnGetChildren

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.cpp, строка 321 · function

```
void SFindInConversation::OnGetChildren(FSearchResult InItem,TArray<FSearchResult> & OutChildren)
```

AST · строки 321–324

```
323 Обновляет OutChildren операцией += с InItem->Children
```

<a id="sym-227594"></a>

## SFindInConversation::OnTreeSelectionChanged

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.cpp, строка 326 · function

```
void SFindInConversation::OnTreeSelectionChanged(FSearchResult Item,ESelectInfo::Type)
```

AST · строки 326–332

```
328 Если (Item.IsValid())
330   Вызывает Item->OnClick(ConversationEditorPtr, RootSearchResult)
```

<a id="sym-227595"></a>

## SFindInConversation::StringMatchesSearchTokens

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.cpp, строка 334 · function

```
bool SFindInConversation::StringMatchesSearchTokens(const TArray<FString> & Tokens,const FString & ComparisonString)
```

AST · строки 334–349

```
336 Объявляет — bool bFoundAllTokens = true;
339 Цикл — for (auto TokIT(Tokens.CreateConstIterator()); TokIT; ++TokIT)
341   Объявляет — const FString& Token = *TokIT;
342   Если (!ComparisonString.Contains(Token))
344     Записывает в bFoundAllTokens значение false
345     Выходит из ближайшего цикла или switch — break;
348 Возвращает bFoundAllTokens
```

<a id="sym-227596"></a>

## FFindInConversationResult::FFindInConversationResult

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.h, строка 19 · prototype

```
FFindInConversationResult::FFindInConversationResult(const FString & InValue)
```

[Разбор связанной реализации](symbols-0228.md#sym-227578)

Комментарий исходника

```
Create a root (or only text) result
```

<a id="sym-227597"></a>

## FFindInConversationResult::FFindInConversationResult

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.h, строка 22 · prototype

```
FFindInConversationResult::FFindInConversationResult(const FString & InValue,TSharedPtr<FFindInConversationResult> & InParent,UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-0228.md#sym-227579)

Комментарий исходника

```
Create a BT node result
```

<a id="sym-227598"></a>

## FFindInConversationResult::OnClick

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.h, строка 25 · prototype

```
FReply FFindInConversationResult::OnClick(TWeakPtr<class FConversationEditor> ConversationEditor,TSharedPtr<FFindInConversationResult> Root)
```

[Разбор связанной реализации](symbols-0228.md#sym-227582)

Комментарий исходника

```
Called when user clicks on the search item
```

<a id="sym-227599"></a>

## FFindInConversationResult::CreateIcon

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.h, строка 28 · prototype

```
TSharedRef<SWidget> FFindInConversationResult::CreateIcon() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227581)

Комментарий исходника

```
Create an icon to represent the result
```

<a id="sym-227600"></a>

## FFindInConversationResult::GetCommentText

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.h, строка 31 · prototype

```
FString FFindInConversationResult::GetCommentText() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227584)

Комментарий исходника

```
Gets the comment on this node if any
```

<a id="sym-227601"></a>

## FFindInConversationResult::GetNodeTypeText

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.h, строка 34 · prototype

```
FString FFindInConversationResult::GetNodeTypeText() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227583)

Комментарий исходника

```
Gets the node type
```

<a id="sym-227602"></a>

## FFindInConversationResult::SetNodeHighlight

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.h, строка 37 · prototype

```
void FFindInConversationResult::SetNodeHighlight(bool bHighlight)
```

[Разбор связанной реализации](symbols-0228.md#sym-227580)

Комментарий исходника

```
Highlights conversation graph nodes
```

<a id="sym-227603"></a>

## SFindInConversation::SLATE_BEGIN_ARGS

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.h, строка 56 · function

```
SFindInConversation::SLATE_BEGIN_ARGS(SFindInConversation)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-227604"></a>

## SFindInConversation::SLATE_END_ARGS

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.h, строка 57 · prototype

```
SFindInConversation::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-227605"></a>

## SFindInConversation::FocusForUse

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.h, строка 62 · prototype

```
void SFindInConversation::FocusForUse()
```

[Разбор связанной реализации](symbols-0228.md#sym-227586)

Комментарий исходника

```
Focuses this widget's search box
```

<a id="sym-227606"></a>

## SFindInConversation::OnSearchTextChanged

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.h, строка 69 · prototype

```
void SFindInConversation::OnSearchTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-0228.md#sym-227587)

Комментарий исходника

```
Called when user changes the text they are searching for
```

<a id="sym-227607"></a>

## SFindInConversation::OnSearchTextCommitted

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.h, строка 72 · prototype

```
void SFindInConversation::OnSearchTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0228.md#sym-227588)

Комментарий исходника

```
Called when user commits text
```

<a id="sym-227608"></a>

## SFindInConversation::OnGetChildren

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.h, строка 75 · prototype

```
void SFindInConversation::OnGetChildren(FSearchResult InItem,TArray<FSearchResult> & OutChildren)
```

[Разбор связанной реализации](symbols-0228.md#sym-227593)

Комментарий исходника

```
Get the children of a row
```

<a id="sym-227609"></a>

## SFindInConversation::OnTreeSelectionChanged

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.h, строка 78 · prototype

```
void SFindInConversation::OnTreeSelectionChanged(FSearchResult Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0228.md#sym-227594)

Комментарий исходника

```
Called when user clicks on a new result
```

<a id="sym-227610"></a>

## SFindInConversation::OnGenerateRow

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.h, строка 81 · prototype

```
TSharedRef<ITableRow> SFindInConversation::OnGenerateRow(FSearchResult InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0228.md#sym-227592)

Комментарий исходника

```
Called when a new row is being generated
```

<a id="sym-227611"></a>

## SFindInConversation::InitiateSearch

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.h, строка 84 · prototype

```
void SFindInConversation::InitiateSearch()
```

[Разбор связанной реализации](symbols-0228.md#sym-227589)

Комментарий исходника

```
Begins the search based on the SearchValue
```

<a id="sym-227612"></a>

## SFindInConversation::MatchTokens

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.h, строка 87 · prototype

```
void SFindInConversation::MatchTokens(const TArray<FString> & Tokens)
```

[Разбор связанной реализации](symbols-0228.md#sym-227590)

Комментарий исходника

```
Find any results that contain all of the tokens
```

<a id="sym-227613"></a>

## SFindInConversation::MatchTokensInChild

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.h, строка 90 · prototype

```
void SFindInConversation::MatchTokensInChild(const TArray<FString> & Tokens,UEdGraphNode * Child,FSearchResult ParentNode)
```

[Разбор связанной реализации](symbols-0228.md#sym-227591)

Комментарий исходника

```
Find if child contains all of the tokens and add a result accordingly
```

<a id="sym-227614"></a>

## SFindInConversation::StringMatchesSearchTokens

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/FindInConversationGraph.h, строка 93 · prototype

```
bool SFindInConversation::StringMatchesSearchTokens(const TArray<FString> & Tokens,const FString & ComparisonString)
```

[Разбор связанной реализации](symbols-0228.md#sym-227595)

Комментарий исходника

```
Determines if a string matches the search tokens
```

<a id="sym-227615"></a>

## FTreeDiffResultItem::FTreeDiffResultItem

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.cpp, строка 37 · function

```
FTreeDiffResultItem::FTreeDiffResultItem(const FDiffSingleResult & InResult)
```

AST · строки 37–37

```
37 Инициализирует — : Result(InResult)
37 Пустое тело функции.
```

<a id="sym-227616"></a>

## FTreeDiffResultItem::GenerateWidget

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.cpp, строка 43 · function

```
TSharedRef<SWidget> FTreeDiffResultItem::GenerateWidget() const
```

AST · строки 43–57

```
45 Объявляет — FText ToolTip = Result.ToolTip;
46 Объявляет — FLinearColor Color = Result.GetDisplayColor();
47 Объявляет — FText Text = Result.DisplayString;
48 Если (Text.IsEmpty())
50   Записывает в Text значение LOCTEXT("DIF_UnknownDiff", "Unknown Diff")
51   Записывает в ToolTip значение LOCTEXT("DIF_Confused", "There is an unspecified difference")
53 Возвращает SNew(STextBlock) .ToolTipText(ToolTip) .ColorAndOpacity(Color) .Text(Text)
```

<a id="sym-227617"></a>

## FDiffListCommands::FDiffListCommands

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.cpp, строка 71 · function

```
FDiffListCommands::FDiffListCommands()
```

AST · строки 71–74

```
72 Инициализирует — : TCommands<FDiffListCommands>("DiffList", LOCTEXT("Diff", "Behavior Tree Diff"), NAME_None, FAppStyle::GetAppStyleSetName())
73 Пустое тело функции.
```

<a id="sym-227618"></a>

## FDiffListCommands::RegisterCommands

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.cpp, строка 77 · function

```
void FDiffListCommands::RegisterCommands()
```

AST · строки 77–81

```
79 Вызывает UI_COMMAND(Previous, "Prev", "Go to previous difference", EUserInterfaceActionType::Button, FInputChord(EKeys::F7, EModifierKey::Control))
80 Вызывает UI_COMMAND(Next, "Next", "Go to next difference", EUserInterfaceActionType::Button, FInputChord(EKeys::F7))
```

<a id="sym-227619"></a>

## SConversationDiff::Construct

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.cpp, строка 94 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SConversationDiff::Construct(const FArguments & InArgs)
```

AST · строки 94–186

```
96 Записывает в LastOtherPinTarget значение nullptr
98 Вызывает FDiffListCommands::Register()
100 Записывает в PanelOld.ConversationBank значение InArgs._OldBank
101 Записывает в PanelNew.ConversationBank значение InArgs._NewBank
103 Записывает в PanelOld.RevisionInfo значение InArgs._OldRevision
104 Записывает в PanelNew.RevisionInfo значение InArgs._NewRevision
106 Записывает в PanelOld.bShowAssetName значение InArgs._ShowAssetNames
107 Записывает в PanelNew.bShowAssetName значение InArgs._ShowAssetNames
109 Записывает в OpenInDefaults значение InArgs._OpenInDefaults
111 Объявляет — TSharedRef<SHorizontalBox> DefaultEmptyPanel = SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ConversationDiffGraphsToolTip", "Select Graph to Diff")) ];
120 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Content() [ SNew(SSplitter) +SSplitter::Slot() .Value(0.2f) [ SNew(SBorder) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ //open in p4dif tool SNew(SButton) .OnClicked(this, &SConversationDiff::OnOpenInDefaults) .Content() [ SNew(STextBlock) .Text(LOCTEXT("DiffConversationDefaults", "Default Diff")) ] ] +SVerticalBox::Slot() .FillHeight(1.f) [ GenerateDiffListWidget() ] ] ] +SSplitter::Slot() .Value(0.8f) [ // Diff Window SNew(SSplitter) +SSplitter::Slot() .Value(0.5f) [ // Left Diff SAssignNew(PanelOld.GraphEditorBorder, SBorder) .VAlign(VAlign_Fill) [ DefaultEmptyPanel ] ] +SSplitter::Slot() .Value(0.5f) [ // Right Diff SAssignNew(PanelNew.GraphEditorBorder, SBorder) .VAlign(VAlign_Fill) [ DefaultEmptyPanel ] ] ] ] ]
182 Объявляет — UEdGraph* OldGraph = PanelOld.ConversationBank? FConversationCompiler::GetGraphFromBank(PanelOld.ConversationBank, 0) : nullptr;
183 Объявляет — UEdGraph* NewGraph = PanelNew.ConversationBank? FConversationCompiler::GetGraphFromBank(PanelNew.ConversationBank, 0) : nullptr;
184 Вызывает PanelOld.GeneratePanel(OldGraph, NewGraph)
185 Вызывает PanelNew.GeneratePanel(NewGraph, OldGraph)
```

<a id="sym-227620"></a>

## SConversationDiff::OnOpenInDefaults

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.cpp, строка 189 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply SConversationDiff::OnOpenInDefaults()
```

AST · строки 189–193

```
191 Вызывает OpenInDefaults.ExecuteIfBound(PanelOld.ConversationBank, PanelNew.ConversationBank)
192 Возвращает FReply::Handled()
```

<a id="sym-227621"></a>

## SConversationDiff::GenerateDiffListWidget

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.cpp, строка 195 · function

```
TSharedRef<SWidget> SConversationDiff::GenerateDiffListWidget()
```

AST · строки 195–257

```
197 Вызывает BuildDiffSourceArray()
198 Если (DiffListSource.Num() > 0)
200   Вызывает Algo::SortBy(DiffListSource, [](const FSharedDiffOnGraph& Data) { return Data->Result.Diff; })
203   Объявляет — const FDiffListCommands& Commands = FDiffListCommands::Get();
204   Записывает в KeyCommands значение MakeShareable(new FUICommandList )
206   Вызывает KeyCommands->MapAction(Commands.Previous, FExecuteAction::CreateSP(this, &SConversationDiff::PrevDiff))
207   Вызывает KeyCommands->MapAction(Commands.Next, FExecuteAction::CreateSP(this, &SConversationDiff::NextDiff))
209   Объявляет — FToolBarBuilder ToolbarBuilder(KeyCommands.ToSharedRef(), FMultiBoxCustomization::None);
210   Вызывает ToolbarBuilder.AddToolBarButton(Commands.Previous, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "BlueprintDif.PrevDiff"))
211   Вызывает ToolbarBuilder.AddToolBarButton(Commands.Next, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "BlueprintDif.NextDiff"))
213   Объявляет — TSharedRef<SHorizontalBox> Result = SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) .MaxWidth(350.f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(0.f) .AutoHeight() [ ToolbarBuilder.MakeWidget() ] +SVerticalBox::Slot() .Padding(0.f) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("PropertyWindow.CategoryBackground")) .Padding(FMargin(2.0f)) .ForegroundColor(FAppStyle::GetColor("PropertyWindow.CategoryForeground")) .ToolTipText(LOCTEXT("BehvaiorTreeDifDifferencesToolTip", "List of differences found between revisions, click to select")) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("RevisionDifferences", "Revision Differences")) ] ] +SVerticalBox::Slot() .Padding(1.f) .FillHeight(1.f) [ SAssignNew(DiffList, SListViewType) .ListItemsSource(&DiffListSource) .OnGenerateRow(this, &SConversationDiff::OnGenerateRow) .SelectionMode(ESelectionMode::Single) .OnSelectionChanged(this, &SConversationDiff::OnSelectionChanged) ] ];
251   Возвращает Result
253 Иначе
255   Возвращает SNew(SBorder).Visibility(EVisibility::Hidden)
```

<a id="sym-227622"></a>

## SConversationDiff::GenerateDiffListWidget::__anonda31c0220102

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.cpp, строка 200 · function

```
SConversationDiff::GenerateDiffListWidget::__anonda31c0220102(const FSharedDiffOnGraph& Data)
```

Лямбда AST · строки 200–200

```
200 Захват лямбды — []
200 Возвращает Data->Result.Diff
```

<a id="sym-227623"></a>

## SConversationDiff::BuildDiffSourceArray

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.cpp, строка 259 · function

```
void SConversationDiff::BuildDiffSourceArray()
```

AST · строки 259–272

```
261 Объявляет — TArray<FDiffSingleResult> FoundDiffs;
263 Если (PanelOld.ConversationBank && PanelNew.ConversationBank)
265   Вызывает FGraphDiffControl::DiffGraphs(FConversationCompiler::GetGraphFromBank(PanelOld.ConversationBank, 0), FConversationCompiler::GetGraphFromBank(PanelNew.ConversationBank, 0), FoundDiffs)
267 Вызывает DiffListSource.Empty()
268 Цикл — for (auto DiffIt(FoundDiffs.CreateConstIterator()); DiffIt; ++DiffIt)
270   Вызывает DiffListSource.Add(FSharedDiffOnGraph(new FTreeDiffResultItem(*DiffIt)))
```

<a id="sym-227624"></a>

## SConversationDiff::NextDiff

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.cpp, строка 274 · function

```
void SConversationDiff::NextDiff()
```

AST · строки 274–278

```
276 Объявляет — int32 Index = (GetCurrentDiffIndex() + 1) % DiffListSource.Num();
277 Вызывает DiffList->SetSelection(DiffListSource[Index])
```

<a id="sym-227625"></a>

## SConversationDiff::PrevDiff

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.cpp, строка 280 · function

```
void SConversationDiff::PrevDiff()
```

AST · строки 280–292

```
282 Объявляет — int32 Index = GetCurrentDiffIndex();
283 Если (Index == 0)
285   Записывает в Index значение DiffListSource.Num() - 1
287 Иначе
289   Записывает в Index значение (Index - 1) % DiffListSource.Num()
291 Вызывает DiffList->SetSelection(DiffListSource[Index])
```

<a id="sym-227626"></a>

## SConversationDiff::GetCurrentDiffIndex

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.cpp, строка 294 · function

```
int32 SConversationDiff::GetCurrentDiffIndex()
```

AST · строки 294–309

```
296 Объявляет — auto Selected = DiffList->GetSelectedItems();
297 Если (Selected.Num() == 1)
299   Объявляет — int32 Index = 0;
300   Цикл — for(auto It(DiffListSource.CreateIterator());It;++It,Index++)
302     Если (*It == Selected[0])
304       Возвращает Index
308 Возвращает 0
```

<a id="sym-227627"></a>

## SConversationDiff::OnGenerateRow

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.cpp, строка 311 · function

```
TSharedRef<ITableRow> SConversationDiff::OnGenerateRow(FSharedDiffOnGraph Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 311–318

```
313 Возвращает SNew(STableRow< FSharedDiffOnGraph >, OwnerTable) .Content() [ Item->GenerateWidget() ]
```

<a id="sym-227628"></a>

## SConversationDiff::OnSelectionChanged

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.cpp, строка 320 · function

```
void SConversationDiff::OnSelectionChanged(FSharedDiffOnGraph Item,ESelectInfo::Type SelectionType)
```

AST · строки 320–389

```
322 Если (!Item.IsValid())
324   Завершает вызов без значения
328 Объявляет — FDiffSingleResult Result = Item->Result;
329 Если (Result.Pin1)
331   Вызывает PanelNew.GraphEditor.Pin()->ClearSelectionSet()
332   Вызывает PanelOld.GraphEditor.Pin()->ClearSelectionSet()
334   Объявляет — auto FocusPin = [this](UEdGraphPin* InPin) { if (InPin) { UEdGraph* NodeGraph = InPin->GetOwningNode()->GetGraph(); SGraphEditor* NodeGraphEditor = GetGraphEditorForGraph(NodeGraph); NodeGraphEditor->JumpToPin(InPin); } };
344   Вызывает FocusPin(Result.Pin1)
345   Вызывает FocusPin(Result.Pin2)
347 Иначе
347   Если (Result.Node1)
349     Вызывает PanelNew.GraphEditor.Pin()->ClearSelectionSet()
350     Вызывает PanelOld.GraphEditor.Pin()->ClearSelectionSet()
352     Объявляет — auto FocusNode = [this](UEdGraphNode* InNode) { if (InNode) { UEdGraph* NodeGraph = InNode->GetGraph(); SGraphEditor* NodeGraphEditor = GetGraphEditorForGraph(NodeGraph); UConversationGraphNode* BTNode = Cast<UConversationGraphNode>(InNode); if (BTNode && BTNode->bIsSubNode) { // This is a sub-node, we need to find our parent node in the graph // todo: work out why BTNode->ParentNode is always null TObjectPtr<UEdGraphNode>* ParentNodePtr = NodeGraph->Nodes.FindByPredicate([BTNode](UEdGraphNode* PotentialParentNode) -> bool { UConversationGraphNode* BTPotentialParentNode = Cast<UConversationGraphNode>(PotentialParentNode); return BTPotentialParentNode && (BTPotentialParentNode->SubNodes.Contains(BTNode)); }); // We need to call JumpToNode on the parent node, and then SetNodeSelection on the sub-node // as JumpToNode doesn't work for sub-nodes if (ParentNodePtr) { check(InNode->GetGraph() == (*ParentNodePtr)->GetGraph()); NodeGraphEditor->JumpToNode(*ParentNodePtr, false, false); } NodeGraphEditor->SetNodeSelection(InNode, true); } else { NodeGraphEditor->JumpToNode(InNode, false); } } };
386     Вызывает FocusNode(Result.Node1)
387     Вызывает FocusNode(Result.Node2)
```

<a id="sym-227629"></a>

## SConversationDiff::OnSelectionChanged::__anonda31c0220202

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.cpp, строка 335 · function

```
SConversationDiff::OnSelectionChanged::__anonda31c0220202(UEdGraphPin* InPin)
```

Лямбда AST · строки 335–342

```
334 Захват лямбды — [this]
336 Если (InPin)
338   Объявляет — UEdGraph* NodeGraph = InPin->GetOwningNode()->GetGraph();
339   Объявляет — SGraphEditor* NodeGraphEditor = GetGraphEditorForGraph(NodeGraph);
340   Вызывает NodeGraphEditor->JumpToPin(InPin)
```

<a id="sym-227630"></a>

## SConversationDiff::OnSelectionChanged::__anonda31c0220302

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.cpp, строка 353 · function

```
SConversationDiff::OnSelectionChanged::__anonda31c0220302(UEdGraphNode* InNode)
```

Лямбда AST · строки 353–384

```
352 Захват лямбды — [this]
354 Если (InNode)
356   Объявляет — UEdGraph* NodeGraph = InNode->GetGraph();
357   Объявляет — SGraphEditor* NodeGraphEditor = GetGraphEditorForGraph(NodeGraph);
359   Объявляет — UConversationGraphNode* BTNode = Cast<UConversationGraphNode>(InNode);
360   Если (BTNode && BTNode->bIsSubNode)
364     Объявляет — TObjectPtr<UEdGraphNode>* ParentNodePtr = NodeGraph->Nodes.FindByPredicate([BTNode](UEdGraphNode* PotentialParentNode) -> bool { UConversationGraphNode* BTPotentialParentNode = Cast<UConversationGraphNode>(PotentialParentNode); return BTPotentialParentNode && (BTPotentialParentNode->SubNodes.Contains(BTNode)); });
372     Если (ParentNodePtr)
374       Вызывает check(InNode->GetGraph() == (*ParentNodePtr)->GetGraph())
375       Вызывает NodeGraphEditor->JumpToNode(*ParentNodePtr, false, false)
377     Вызывает NodeGraphEditor->SetNodeSelection(InNode, true)
379   Иначе
381     Вызывает NodeGraphEditor->JumpToNode(InNode, false)
```

<a id="sym-227631"></a>

## SConversationDiff::OnSelectionChanged::__anonda31c0220302::__anonda31c0220402

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.cpp, строка 365 · function

```
bool SConversationDiff::OnSelectionChanged::__anonda31c0220302::__anonda31c0220402(UEdGraphNode* PotentialParentNode)
```

Лямбда AST · строки 365–368

```
364 Захват лямбды — [BTNode]
366 Объявляет — UConversationGraphNode* BTPotentialParentNode = Cast<UConversationGraphNode>(PotentialParentNode);
367 Возвращает BTPotentialParentNode && (BTPotentialParentNode->SubNodes.Contains(BTNode))
```

<a id="sym-227632"></a>

## SConversationDiff::GetGraphEditorForGraph

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.cpp, строка 391 · function

```
SGraphEditor * SConversationDiff::GetGraphEditorForGraph(UEdGraph * Graph) const
```

AST · строки 391–403

```
393 Если (PanelOld.GraphEditor.Pin()->GetCurrentGraph() == Graph)
395   Возвращает PanelOld.GraphEditor.Pin().Get()
397 Иначе
397   Если (PanelNew.GraphEditor.Pin()->GetCurrentGraph() == Graph)
399     Возвращает PanelNew.GraphEditor.Pin().Get()
401 Вызывает checkNoEntry()
402 Возвращает nullptr
```

<a id="sym-227633"></a>

## SConversationDiff::FConversationDiffPanel::FConversationDiffPanel

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.cpp, строка 409 · function

```
SConversationDiff::FConversationDiffPanel::FConversationDiffPanel()
```

Выполняет присваивание ConversationBank из nullptr. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 409–412

```
411 Записывает в ConversationBank значение nullptr
```

<a id="sym-227634"></a>

## SConversationDiff::FConversationDiffPanel::GeneratePanel

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.cpp, строка 414 · function

```
void SConversationDiff::FConversationDiffPanel::GeneratePanel(UEdGraph * Graph,UEdGraph * GraphToDiff)
```

Границы Ctags · строки 414–485

```
416 Объявляет — TSharedPtr<SWidget> Widget = SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock).Text( LOCTEXT("BTDifPanelNoGraphTip", "Graph does not exist in this revision")) ];
423 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>( "PropertyEditor" );
424 Объявляет — FDetailsViewArgs DetailsViewArgs;
425 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::ObjectsUseNameArea
426 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Hide
427 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView( DetailsViewArgs )
428 Вызывает DetailsView->SetObject(nullptr)
429 Вызывает DetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateRaw(this, &SConversationDiff::FConversationDiffPanel::IsPropertyEditable))
431 Если (Graph)
433   Объявляет — SGraphEditor::FGraphEditorEvents InEvents;
434   Записывает в InEvents.OnSelectionChanged значение SGraphEditor::FOnSelectionChanged::CreateRaw(this, &SConversationDiff::FConversationDiffPanel::OnSelectionChanged)
436   Объявляет — FGraphAppearanceInfo AppearanceInfo;
437   Записывает в AppearanceInfo.CornerText значение LOCTEXT("AppearanceCornerText_BehaviorDif", "DIFF")
439   Если (!GraphEditorCommands.IsValid())
441     Записывает в GraphEditorCommands значение MakeShareable(new FUICommandList())
443     Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateRaw(this, &FConversationDiffPanel::CopySelectedNodes), FCanExecuteAction::CreateRaw(this, &FConversationDiffPanel::CanCopyNodes))
448   Объявляет — auto Editor = SNew(SGraphEditor) .AdditionalCommands(GraphEditorCommands) .GraphToEdit(Graph) .GraphToDiff(GraphToDiff) .IsEditable(false) .TitleBar(SNew(SBorder).HAlign(HAlign_Center) [ SNew(STextBlock).Text(GetTitle()) ]) .Appearance(AppearanceInfo) .GraphEvents(InEvents);
460   Объявляет — const FSlateBrush* ContentAreaBrush = FAppStyle::GetBrush( "Docking.Tab", ".ContentAreaBrush" );
462   Объявляет — auto NewWidget = SNew(SSplitter) .Orientation(Orient_Vertical) +SSplitter::Slot() .Value(0.8f) [ Editor ] +SSplitter::Slot() .Value(0.2f) [ SNew( SBorder ) .Visibility( EVisibility::Visible ) .BorderImage( ContentAreaBrush ) [ DetailsView.ToSharedRef() ] ];
480   Записывает в GraphEditor значение Editor
481   Записывает в Widget значение NewWidget
484 Вызывает GraphEditorBorder->SetContent(Widget.ToSharedRef())
```

<a id="sym-227635"></a>

## SConversationDiff::FConversationDiffPanel::GetTitle

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.cpp, строка 487 · function

```
FText SConversationDiff::FConversationDiffPanel::GetTitle() const
```

Границы Ctags · строки 487–535

```
489 Объявляет — FText Title = LOCTEXT("CurrentRevision", "Current Revision");
492 Если (!RevisionInfo.Revision.IsEmpty())
495   Объявляет — const FText DateText = FText::AsDate(RevisionInfo.Date, EDateTimeStyle::Short);
496   Объявляет — const FText RevisionText = FText::FromString(RevisionInfo.Revision);
497   Объявляет — const FText ChangelistText = FText::AsNumber(RevisionInfo.Changelist, &FNumberFormattingOptions::DefaultNoGrouping());
499   Если (bShowAssetName && ConversationBank)
501     Объявляет — FString AssetName = ConversationBank->GetName();
502     Если (ISourceControlModule::Get().GetProvider().UsesChangelists())
504       Объявляет — FText LocalizedFormat = LOCTEXT("NamedRevisionDiffFmtUsesChangelists", "{0} - Revision {1}, CL {2}, {3}");
505       Записывает в Title значение FText::Format(LocalizedFormat, FText::FromString(AssetName), RevisionText, ChangelistText, DateText)
507     Иначе
509       Объявляет — FText LocalizedFormat = LOCTEXT("NamedRevisionDiffFmt", "{0} - Revision {1}, {2}");
510       Записывает в Title значение FText::Format(LocalizedFormat, FText::FromString(AssetName), RevisionText, DateText)
513   Иначе
515     Если (ISourceControlModule::Get().GetProvider().UsesChangelists())
517       Объявляет — FText LocalizedFormat = LOCTEXT("PreviousRevisionDifFmtUsesChangelists", "Revision {0}, CL {1}, {2}");
518       Записывает в Title значение FText::Format(LocalizedFormat, RevisionText, ChangelistText, DateText)
520     Иначе
522       Объявляет — FText LocalizedFormat = LOCTEXT("PreviousRevisionDifFmt", "Revision {0}, {2}");
523       Записывает в Title значение FText::Format(LocalizedFormat, RevisionText, DateText)
527 Иначе
527   Если (bShowAssetName && ConversationBank)
529     Объявляет — FString AssetName = ConversationBank->GetName();
530     Объявляет — FText LocalizedFormat = LOCTEXT("NamedCurrentRevisionFmt", "{0} - Current Revision");
531     Записывает в Title значение FText::Format(LocalizedFormat, FText::FromString(AssetName))
534 Возвращает Title
```

<a id="sym-227636"></a>

## SConversationDiff::FConversationDiffPanel::GetSelectedNodes

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.cpp, строка 537 · function

```
FGraphPanelSelectionSet SConversationDiff::FConversationDiffPanel::GetSelectedNodes() const
```

Границы Ctags · строки 537–546

```
539 Объявляет — FGraphPanelSelectionSet CurrentSelection;
540 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = GraphEditor.Pin();
541 Если (FocusedGraphEd.IsValid())
543   Записывает в CurrentSelection значение FocusedGraphEd->GetSelectedNodes()
545 Возвращает CurrentSelection
```

<a id="sym-227637"></a>

## SConversationDiff::FConversationDiffPanel::CopySelectedNodes

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.cpp, строка 548 · function

```
void SConversationDiff::FConversationDiffPanel::CopySelectedNodes()
```

Границы Ctags · строки 548–556

```
551 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
553 Объявляет — FString ExportedText;
554 Вызывает FEdGraphUtilities::ExportNodesToText(SelectedNodes, ExportedText)
555 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
```

<a id="sym-227638"></a>

## SConversationDiff::FConversationDiffPanel::CanCopyNodes

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.cpp, строка 558 · function

```
bool SConversationDiff::FConversationDiffPanel::CanCopyNodes() const
```

Границы Ctags · строки 558–571

```
561 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
562 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(SelectedNodes); SelectedIter; ++SelectedIter)
564   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter);
565   Если ((Node != nullptr) && Node->CanDuplicateNode())
567     Возвращает true
570 Возвращает false
```

<a id="sym-227639"></a>

## SConversationDiff::FConversationDiffPanel::OnSelectionChanged

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.cpp, строка 573 · function

```
void SConversationDiff::FConversationDiffPanel::OnSelectionChanged(const FGraphPanelSelectionSet & NewSelection)
```

Границы Ctags · строки 573–589

```
575 Объявляет — ConversationEditorUtils::FPropertySelectionInfo SelectionInfo;
576 Объявляет — TArray<UObject*> Selection = ConversationEditorUtils::GetSelectionForPropertyEditor(NewSelection, SelectionInfo);
578 Если (Selection.Num() == 1)
580   Если (DetailsView.IsValid())
582     Вызывает DetailsView->SetObjects(Selection)
585 Иначе
585   Если (DetailsView.IsValid())
587     Вызывает DetailsView->SetObject(nullptr)
```

<a id="sym-227640"></a>

## SConversationDiff::FConversationDiffPanel::IsPropertyEditable

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.cpp, строка 591 · function

```
bool SConversationDiff::FConversationDiffPanel::IsPropertyEditable()
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 591–594

```
593 Возвращает false
```

<a id="sym-227641"></a>

## SConversationDiff::DECLARE_DELEGATE_TwoParams

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.h, строка 25 · prototype

```
SConversationDiff::DECLARE_DELEGATE_TwoParams(FOpenInDefaults,UConversationDatabase *,UConversationDatabase *)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FOpenInDefaults,UConversationDatabase *,UConversationDatabase *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-227642"></a>

## SConversationDiff::SLATE_BEGIN_ARGS

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.h, строка 27 · function

```
SConversationDiff::SLATE_BEGIN_ARGS(SConversationDiff)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-227643"></a>

## SConversationDiff::SLATE_ARGUMENT

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.h, строка 28 · prototype

```
SConversationDiff::SLATE_ARGUMENT(UConversationDatabase *,OldBank)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-227644"></a>

## SConversationDiff::FConversationDiffPanel::FConversationDiffPanel

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.h, строка 44 · prototype

```
SConversationDiff::FConversationDiffPanel::FConversationDiffPanel()
```

[Разбор связанной реализации](symbols-0228.md#sym-227633)

Комментарий исходника

```
Constructor
```

<a id="sym-227645"></a>

## SConversationDiff::FConversationDiffPanel::GeneratePanel

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.h, строка 51 · prototype

```
void SConversationDiff::FConversationDiffPanel::GeneratePanel(UEdGraph * Graph,UEdGraph * GraphToDiff)
```

[Разбор связанной реализации](symbols-0228.md#sym-227634)

Комментарий исходника

```
Generates the slate for this panel
@param Graph        The Left side graph.
@param GraphToDiff  The right side graph to diff against
```

<a id="sym-227646"></a>

## SConversationDiff::FConversationDiffPanel::GetTitle

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.h, строка 57 · prototype

```
FText SConversationDiff::FConversationDiffPanel::GetTitle() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227635)

Комментарий исходника

```
Returns title for this panel
@return The Title
```

<a id="sym-227647"></a>

## SConversationDiff::FConversationDiffPanel::CopySelectedNodes

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.h, строка 62 · prototype

```
void SConversationDiff::FConversationDiffPanel::CopySelectedNodes()
```

[Разбор связанной реализации](symbols-0228.md#sym-227637)

Комментарий исходника

```
Called when user hits keyboard shortcut to copy nodes
```

<a id="sym-227648"></a>

## SConversationDiff::FConversationDiffPanel::OnSelectionChanged

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.h, строка 67 · prototype

```
void SConversationDiff::FConversationDiffPanel::OnSelectionChanged(const FGraphPanelSelectionSet & Selection)
```

[Разбор связанной реализации](symbols-0228.md#sym-227639)

Комментарий исходника

```
Called When graph node gains focus
```

<a id="sym-227649"></a>

## SConversationDiff::FConversationDiffPanel::IsPropertyEditable

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.h, строка 72 · prototype

```
bool SConversationDiff::FConversationDiffPanel::IsPropertyEditable()
```

[Разбор связанной реализации](symbols-0228.md#sym-227640)

Комментарий исходника

```
Delegate to say if a node property should be editable
```

<a id="sym-227650"></a>

## SConversationDiff::FConversationDiffPanel::GetSelectedNodes

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.h, строка 78 · prototype

```
FGraphPanelSelectionSet SConversationDiff::FConversationDiffPanel::GetSelectedNodes() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227636)

Комментарий исходника

```
Gets whatever nodes are selected in the Graph Editor
@return Gets the selected nodes in the graph
```

<a id="sym-227651"></a>

## SConversationDiff::FConversationDiffPanel::CanCopyNodes

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.h, строка 84 · prototype

```
bool SConversationDiff::FConversationDiffPanel::CanCopyNodes() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227638)

Комментарий исходника

```
Can user copy any of the selected nodes?
@return True if can copy
```

<a id="sym-227652"></a>

## SConversationDiff::OnOpenInDefaults

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.h, строка 119 · prototype

```
FReply SConversationDiff::OnOpenInDefaults()
```

Комментарий исходника

```
User clicks defaults view button to display defaults in remote diff tool
@return If its been handled
```

<a id="sym-227653"></a>

## SConversationDiff::GenerateDiffListWidget

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.h, строка 125 · prototype

```
TSharedRef<SWidget> SConversationDiff::GenerateDiffListWidget()
```

[Разбор связанной реализации](symbols-0228.md#sym-227621)

Комментарий исходника

```
Generate list of differences
@return The widget containing the Difference list
```

<a id="sym-227654"></a>

## SConversationDiff::BuildDiffSourceArray

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.h, строка 130 · prototype

```
void SConversationDiff::BuildDiffSourceArray()
```

[Разбор связанной реализации](symbols-0228.md#sym-227623)

Комментарий исходника

```
Build up the Diff Source Array
```

<a id="sym-227655"></a>

## SConversationDiff::NextDiff

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.h, строка 135 · prototype

```
void SConversationDiff::NextDiff()
```

[Разбор связанной реализации](symbols-0228.md#sym-227624)

Комментарий исходника

```
Go to Next Difference
```

<a id="sym-227656"></a>

## SConversationDiff::PrevDiff

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.h, строка 140 · prototype

```
void SConversationDiff::PrevDiff()
```

[Разбор связанной реализации](symbols-0228.md#sym-227625)

Комментарий исходника

```
Go to Previous Difference
```

<a id="sym-227657"></a>

## SConversationDiff::GetCurrentDiffIndex

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.h, строка 146 · prototype

```
int32 SConversationDiff::GetCurrentDiffIndex()
```

[Разбор связанной реализации](symbols-0228.md#sym-227626)

Комментарий исходника

```
Get current Index into the diff array
@return The Index
```

<a id="sym-227658"></a>

## SConversationDiff::OnSelectionChanged

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.h, строка 153 · prototype

```
void SConversationDiff::OnSelectionChanged(FSharedDiffOnGraph Item,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-0228.md#sym-227628)

Комментарий исходника

```
Called when difference selection is changed
@param Item The item that was selected
@param SelectionType The way it was selected
```

<a id="sym-227659"></a>

## SConversationDiff::OnGenerateRow

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.h, строка 161 · prototype

```
TSharedRef<ITableRow> SConversationDiff::OnGenerateRow(FSharedDiffOnGraph Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0228.md#sym-227627)

Комментарий исходника

```
Called when a new row is being generated
@param Item The item being generated
@param OwnerTable The table its going into
@return The Row that was inserted
```

<a id="sym-227660"></a>

## SConversationDiff::GetGraphEditorForGraph

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationDiff.h, строка 168 · prototype

```
SGraphEditor * SConversationDiff::GetGraphEditorForGraph(UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227632)

Комментарий исходника

```
Get the Slate graph editor of the supplied Graph
@param Graph The graph we want the Editor from
@return The Graph Editor
```

<a id="sym-227661"></a>

## FConversationTreeNode::FConversationTreeNode

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.cpp, строка 17 · function

```
FConversationTreeNode::FConversationTreeNode(UEdGraphNode * InNode,const TSharedPtr<const FConversationTreeNode> & InParent)
```

AST · строки 17–21

```
18 Инициализирует — : ParentPtr(InParent) , GraphNodePtr(InNode)
20 Пустое тело функции.
```

<a id="sym-227662"></a>

## FConversationTreeNode::CreateIcon

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.cpp, строка 23 · function

```
TSharedRef<SWidget> FConversationTreeNode::CreateIcon() const
```

AST · строки 23–48

```
25 Объявляет — FSlateColor IconColor = FSlateColor::UseForeground();
26 Объявляет — const FSlateBrush* Brush = nullptr;
28 Если (UEdGraphNode* GraphNode = GetGraphNode())
41   Записывает в Brush значение FAppStyle::GetBrush(TEXT("GraphEditor.FIB_Event"))
45 Возвращает SNew(SImage) .Image(Brush) .ColorAndOpacity(IconColor)
```

<a id="sym-227663"></a>

## FConversationTreeNode::OnClick

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.cpp, строка 50 · function

```
FReply FConversationTreeNode::OnClick(TWeakPtr<FConversationEditor> ConversationEditorPtr)
```

AST · строки 50–62

```
52 Если (ConversationEditorPtr.IsValid())
54   Если (UEdGraphNode* GraphNode = GetGraphNode())
56     Вызывает ConversationEditorPtr.Pin()->JumpToNode(GraphNode)
61 Возвращает FReply::Handled()
```

<a id="sym-227664"></a>

## FConversationTreeNode::GetNodeTypeText

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.cpp, строка 64 · function

```
FText FConversationTreeNode::GetNodeTypeText() const
```

AST · строки 64–72

```
66 Если (UEdGraphNode* GraphNode = GetGraphNode())
68   Возвращает GraphNode->GetClass()->GetDisplayNameText()
71 Возвращает FText::GetEmpty()
```

<a id="sym-227665"></a>

## FConversationTreeNode::GetCommentText

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.cpp, строка 74 · function

```
FString FConversationTreeNode::GetCommentText() const
```

AST · строки 74–82

```
76 Если (UEdGraphNode* GraphNode = GetGraphNode())
78   Возвращает GraphNode->NodeComment
81 Возвращает FString()
```

<a id="sym-227666"></a>

## FConversationTreeNode::GetText

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.cpp, строка 84 · function

```
FText FConversationTreeNode::GetText() const
```

AST · строки 84–92

```
86 Если (UEdGraphNode* GraphNode = GetGraphNode())
88   Возвращает GraphNode->GetNodeTitle(ENodeTitleType::ListView)
91 Возвращает FText::GetEmpty()
```

<a id="sym-227667"></a>

## FConversationTreeNode::GetChildren

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.cpp, строка 94 · function

```
const TArray<TSharedPtr<FConversationTreeNode>> & FConversationTreeNode::GetChildren() const
```

Границы Ctags · строки 94–118

```
96 Если (bChildrenDirty)
98   Записывает в bChildrenDirty значение false
100   Если (UConversationGraphNode* ConversationNode = Cast<UConversationGraphNode>(GetGraphNode()))
102     Перебор — for (UAIGraphNode* SubNode : ConversationNode->SubNodes)
104       Вызывает Children.Add(MakeShared<FConversationTreeNode>(SubNode, SharedThis(this)))
107     Если (UEdGraphPin* OutputPin = ConversationNode->GetOutputPin())
109       Перебор — for (UEdGraphPin* LinkedToPin : OutputPin->LinkedTo)
111         Вызывает Children.Add(MakeShared<FConversationTreeNode>(LinkedToPin->GetOwningNode(), SharedThis(this)))
117 Возвращает Children
```

<a id="sym-227668"></a>

## SConversationTreeEditor::Construct

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.cpp, строка 123 · function

```
void SConversationTreeEditor::Construct(const FArguments & InArgs,TSharedPtr<FConversationEditor> InConversationEditor)
```

AST · строки 123–154

```
125 Записывает в ConversationEditorPtr значение InConversationEditor
126 Вызывает InConversationEditor->FocusedGraphEditorChanged.AddSP(this, &SConversationTreeEditor::OnFocusedGraphChanged)
127 Объявляет — UConversationDatabase* ConversationAsset = InConversationEditor->GetConversationAsset();
128 Если (UConversationGraph* MyGraph = FConversationCompiler::GetGraphFromBank(ConversationAsset, 0))
130   Вызывает MyGraph->AddOnGraphChangedHandler(FOnGraphChanged::FDelegate::CreateSP(this, &SConversationTreeEditor::OnGraphChanged))
133 Вызывает BuildTree()
135 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SAssignNew(TreeView, STreeViewType) .TreeItemsSource(&RootNodes) .OnGenerateRow(this, &SConversationTreeEditor::OnGenerateRow) .OnGetChildren(this, &SConversationTreeEditor::OnGetChildren) .OnSelectionChanged(this, &SConversationTreeEditor::OnTreeSelectionChanged) .SelectionMode(ESelectionMode::Multi) ] ] ]
```

<a id="sym-227669"></a>

## SConversationTreeEditor::OnFocusedGraphChanged

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.cpp, строка 156 · function

```
void SConversationTreeEditor::OnFocusedGraphChanged()
```

Передаёт управление RefreshTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает RefreshTree()
```

<a id="sym-227670"></a>

## SConversationTreeEditor::OnGraphChanged

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.cpp, строка 161 · function

```
void SConversationTreeEditor::OnGraphChanged(const FEdGraphEditAction & Action)
```

Передаёт управление RefreshTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 161–164

```
163 Вызывает RefreshTree()
```

<a id="sym-227671"></a>

## SConversationTreeEditor::RefreshTree

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.cpp, строка 166 · function

```
void SConversationTreeEditor::RefreshTree()
```

AST · строки 166–176

```
168 Вызывает BuildTree()
170 Вызывает TreeView->RequestTreeRefresh()
172 Цикл — for (auto It(RootNodes.CreateIterator()); It; ++It)
174   Вызывает TreeView->SetItemExpansion(*It, true)
```

<a id="sym-227672"></a>

## SConversationTreeEditor::BuildTree

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.cpp, строка 178 · function

```
void SConversationTreeEditor::BuildTree()
```

AST · строки 178–201

```
180 Вызывает RootNodes.Empty()
182 Объявляет — TWeakPtr<SGraphEditor> FocusedGraphEditor = ConversationEditorPtr.Pin()->GetFocusedGraphPtr();
183 Объявляет — UEdGraph* Graph = nullptr;
184 Если (FocusedGraphEditor.IsValid())
186   Записывает в Graph значение FocusedGraphEditor.Pin()->GetCurrentGraph()
189 Если (Graph == nullptr)
191   Завершает вызов без значения
194 Перебор — for (UEdGraphNode* Node : Graph->Nodes)
196   Если (UConversationGraphNode_EntryPoint* RootNode = Cast<UConversationGraphNode_EntryPoint>(Node))
198     Вызывает RootNodes.Add(MakeShared<FConversationTreeNode>(RootNode, TSharedPtr<FConversationTreeNode>()))
```

<a id="sym-227673"></a>

## SConversationTreeEditor::OnGenerateRow

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.cpp, строка 203 · function

```
TSharedRef<ITableRow> SConversationTreeEditor::OnGenerateRow(TSharedPtr<FConversationTreeNode> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 203–247

```
205 Возвращает SNew(STableRow< TSharedPtr<FConversationTreeNode> >, OwnerTable) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .WidthOverride(450.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ InItem->CreateIcon() ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(2, 0) [ SNew(STextBlock) .Text(InItem->GetText()) ] ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InItem->GetNodeTypeText()) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(InItem->GetCommentText())) .ColorAndOpacity(FLinearColor::Yellow) ] ]
```

<a id="sym-227674"></a>

## SConversationTreeEditor::OnGetChildren

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.cpp, строка 249 · function

```
void SConversationTreeEditor::OnGetChildren(TSharedPtr<FConversationTreeNode> InItem,TArray<TSharedPtr<FConversationTreeNode>> & OutChildren)
```

AST · строки 249–252

```
251 Вызывает OutChildren.Append(InItem->GetChildren())
```

<a id="sym-227675"></a>

## SConversationTreeEditor::OnTreeSelectionChanged

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.cpp, строка 254 · function

```
void SConversationTreeEditor::OnTreeSelectionChanged(TSharedPtr<FConversationTreeNode> Item,ESelectInfo::Type)
```

AST · строки 254–260

```
256 Если (Item.IsValid())
258   Вызывает Item->OnClick(ConversationEditorPtr)
```

<a id="sym-227676"></a>

## FConversationTreeNode::FConversationTreeNode

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.h, строка 21 · prototype

```
FConversationTreeNode::FConversationTreeNode(UEdGraphNode * InNode,const TSharedPtr<const FConversationTreeNode> & InParent)
```

[Разбор связанной реализации](symbols-0228.md#sym-227661)

Комментарий исходника

```
Create a BT node result
```

<a id="sym-227677"></a>

## FConversationTreeNode::OnClick

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.h, строка 24 · prototype

```
FReply FConversationTreeNode::OnClick(TWeakPtr<FConversationEditor> ConversationEditor)
```

[Разбор связанной реализации](symbols-0228.md#sym-227663)

Комментарий исходника

```
Called when user clicks on the search item
```

<a id="sym-227678"></a>

## FConversationTreeNode::CreateIcon

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.h, строка 27 · prototype

```
TSharedRef<SWidget> FConversationTreeNode::CreateIcon() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227662)

Комментарий исходника

```
Create an icon to represent the result
```

<a id="sym-227679"></a>

## FConversationTreeNode::GetCommentText

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.h, строка 30 · prototype

```
FString FConversationTreeNode::GetCommentText() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227665)

Комментарий исходника

```
Gets the comment on this node if any
```

<a id="sym-227680"></a>

## FConversationTreeNode::GetNodeTypeText

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.h, строка 33 · prototype

```
FText FConversationTreeNode::GetNodeTypeText() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227664)

Комментарий исходника

```
Gets the node type
```

<a id="sym-227681"></a>

## FConversationTreeNode::GetText

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.h, строка 35 · prototype

```
FText FConversationTreeNode::GetText() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227666)

<a id="sym-227682"></a>

## FConversationTreeNode::GetGraphNode

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.h, строка 37 · function

```
UEdGraphNode * FConversationTreeNode::GetGraphNode() const
```

Возвращает результат GraphNodePtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает GraphNodePtr.Get()
```

<a id="sym-227683"></a>

## FConversationTreeNode::GetChildren

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.h, строка 39 · prototype

```
const TArray<TSharedPtr<FConversationTreeNode>> & FConversationTreeNode::GetChildren() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227667)

<a id="sym-227684"></a>

## SConversationTreeEditor::SLATE_BEGIN_ARGS

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.h, строка 58 · function

```
SConversationTreeEditor::SLATE_BEGIN_ARGS(SConversationTreeEditor)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-227685"></a>

## SConversationTreeEditor::SLATE_END_ARGS

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.h, строка 59 · prototype

```
SConversationTreeEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-227686"></a>

## SConversationTreeEditor::OnGetChildren

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.h, строка 67 · prototype

```
void SConversationTreeEditor::OnGetChildren(TSharedPtr<FConversationTreeNode> InItem,TArray<TSharedPtr<FConversationTreeNode>> & OutChildren)
```

[Разбор связанной реализации](symbols-0228.md#sym-227674)

Комментарий исходника

```
Get the children of a row
```

<a id="sym-227687"></a>

## SConversationTreeEditor::OnTreeSelectionChanged

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.h, строка 70 · prototype

```
void SConversationTreeEditor::OnTreeSelectionChanged(TSharedPtr<FConversationTreeNode> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0228.md#sym-227675)

Комментарий исходника

```
Called when user clicks on a new result
```

<a id="sym-227688"></a>

## SConversationTreeEditor::OnGenerateRow

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.h, строка 73 · prototype

```
TSharedRef<ITableRow> SConversationTreeEditor::OnGenerateRow(TSharedPtr<FConversationTreeNode> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0228.md#sym-227673)

Комментарий исходника

```
Called when a new row is being generated
```

<a id="sym-227689"></a>

## SConversationTreeEditor::OnFocusedGraphChanged

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.h, строка 75 · prototype

```
void SConversationTreeEditor::OnFocusedGraphChanged()
```

[Разбор связанной реализации](symbols-0228.md#sym-227669)

<a id="sym-227690"></a>

## SConversationTreeEditor::OnGraphChanged

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.h, строка 76 · prototype

```
void SConversationTreeEditor::OnGraphChanged(const FEdGraphEditAction & Action)
```

[Разбор связанной реализации](symbols-0228.md#sym-227670)

<a id="sym-227691"></a>

## SConversationTreeEditor::RefreshTree

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.h, строка 79 · prototype

```
void SConversationTreeEditor::RefreshTree()
```

[Разбор связанной реализации](symbols-0228.md#sym-227671)

Комментарий исходника

```
Begins the search based on the SearchValue
```

<a id="sym-227692"></a>

## SConversationTreeEditor::BuildTree

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Private/SConversationTreeEditor.h, строка 80 · prototype

```
void SConversationTreeEditor::BuildTree()
```

[Разбор связанной реализации](symbols-0228.md#sym-227672)

<a id="sym-227693"></a>

## FAssetTypeActions_ConversationDatabase::GetName

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Public/AssetTypeActions_ConversationDatabase.h, строка 15 · function

```
FText FAssetTypeActions_ConversationDatabase::GetName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_ConversationDatabase", "Conversation Bank". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_ConversationDatabase", "Conversation Bank")
```

<a id="sym-227694"></a>

## FAssetTypeActions_ConversationDatabase::GetTypeColor

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Public/AssetTypeActions_ConversationDatabase.h, строка 16 · function

```
FColor FAssetTypeActions_ConversationDatabase::GetTypeColor() const
```

Возвращает результат FColor с аргументами 149,70,255. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает FColor(149,70,255)
```

<a id="sym-227695"></a>

## FAssetTypeActions_ConversationDatabase::GetSupportedClass

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Public/AssetTypeActions_ConversationDatabase.h, строка 17 · prototype

```
UE_API UClass * FAssetTypeActions_ConversationDatabase::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227252)

<a id="sym-227696"></a>

## FAssetTypeActions_ConversationDatabase::OpenAssetEditor

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Public/AssetTypeActions_ConversationDatabase.h, строка 18 · prototype

```
UE_API void FAssetTypeActions_ConversationDatabase::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

[Разбор связанной реализации](symbols-0228.md#sym-227251)

<a id="sym-227697"></a>

## FAssetTypeActions_ConversationDatabase::GetCategories

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Public/AssetTypeActions_ConversationDatabase.h, строка 19 · prototype

```
UE_API uint32 FAssetTypeActions_ConversationDatabase::GetCategories()
```

[Разбор связанной реализации](symbols-0228.md#sym-227250)

<a id="sym-227698"></a>

## FAssetTypeActions_ConversationDatabase::PerformAssetDiff

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Public/AssetTypeActions_ConversationDatabase.h, строка 20 · prototype

```
UE_API void FAssetTypeActions_ConversationDatabase::PerformAssetDiff(UObject * Asset1,UObject * Asset2,const struct FRevisionInfo & OldRevision,const struct FRevisionInfo & NewRevision) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227253)

<a id="sym-227699"></a>

## FAssetTypeActions_ConversationDatabase::OpenInDefaults

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Public/AssetTypeActions_ConversationDatabase.h, строка 25 · prototype

```
UE_API void FAssetTypeActions_ConversationDatabase::OpenInDefaults(UConversationDatabase * OldBank,UConversationDatabase * NewBank) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227254)

Комментарий исходника

```
Called to open the Behavior Tree defaults view, this opens whatever text diff tool the user has
```

<a id="sym-227700"></a>

## FCommonConversationEditorModule::StartupModule

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Public/CommonConversationEditorModule.h, строка 16 · prototype

```
void FCommonConversationEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0228.md#sym-227255)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-227701"></a>

## FCommonConversationEditorModule::ShutdownModule

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/Public/CommonConversationEditorModule.h, строка 17 · prototype

```
void FCommonConversationEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0228.md#sym-227256)

<a id="sym-227702"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/CommonConversationGraphModule.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogCommonConversationGraph)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-227703"></a>

## FCommonConversationGraphModule::StartupModule

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/CommonConversationGraphModule.cpp, строка 19 · function

```
void FCommonConversationGraphModule::StartupModule()
```

AST · строки 19–30

```
21 Вызывает UPackage::PreSavePackageWithContextEvent.AddRaw(this, &FCommonConversationGraphModule::HandlePreSavePackage)
23 Ветка препроцессора — #if WITH_EDITOR
24   Вызывает FEditorDelegates::BeginPIE.AddRaw(this, &FCommonConversationGraphModule::HandleBeginPIE)
27 Объявляет — TArray<FCoreRedirect> Redirects;
28 Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Package, TEXT("/Script/CommonDialogueGraph"), TEXT("/Script/CommonConversationGraph"))
29 Вызывает FCoreRedirects::AddRedirectList(Redirects, TEXT("CommonConversationGraph"))
```

<a id="sym-227704"></a>

## FCommonConversationGraphModule::ShutdownModule

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/CommonConversationGraphModule.cpp, строка 32 · function

```
void FCommonConversationGraphModule::ShutdownModule()
```

AST · строки 32–42

```
37 Вызывает UPackage::PreSavePackageWithContextEvent.RemoveAll(this)
39 Ветка препроцессора — #if WITH_EDITOR
40   Вызывает FEditorDelegates::BeginPIE.RemoveAll(this)
```

<a id="sym-227705"></a>

## FCommonConversationGraphModule::HandlePreSavePackage

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/CommonConversationGraphModule.cpp, строка 44 · function

```
void FCommonConversationGraphModule::HandlePreSavePackage(UPackage * Package,FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 44–55

```
46 Объявляет — TArray<UObject*> Objects;
47 Вызывает GetObjectsWithPackage(Package, Objects, EGetObjectsFlags::None)
48 Перебор — for (UObject* RootPackageObject : Objects)
50   Если (UConversationDatabase* Database = Cast<UConversationDatabase>(RootPackageObject))
52     Вызывает FConversationCompiler::RebuildBank(Database)
```

<a id="sym-227706"></a>

## FCommonConversationGraphModule::HandleBeginPIE

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/CommonConversationGraphModule.cpp, строка 57 · function

```
void FCommonConversationGraphModule::HandleBeginPIE(bool bIsSimulating)
```

Передаёт управление FConversationCompiler::ScanAndRecompileOutOfDateCompiledConversations без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает FConversationCompiler::ScanAndRecompileOutOfDateCompiledConversations()
```

<a id="sym-227707"></a>

## UE::CommonConversationGraph::Private::GetNodeXLocation

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationCompiler.cpp, строка 42 · function

```
int32 UE::CommonConversationGraph::Private::GetNodeXLocation(const UEdGraphPin * Pin)
```

AST · строки 42–48

```
44 Вызывает check(Pin)
45 Объявляет — const UEdGraphNode* Node = Pin->GetOwningNode();
46 Вызывает check(Node)
47 Возвращает Node->NodePosX
```

<a id="sym-227708"></a>

## FUniqueNameGenerator::FUniqueNameGenerator

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationCompiler.cpp, строка 60 · function

```
FUniqueNameGenerator::FUniqueNameGenerator(const FString & InSeedName)
```

AST · строки 60–85

```
62 Объявляет — int32 CharIndex = InSeedName.Len() - 1;
63 Цикл с условием — while (CharIndex >= 0 && InSeedName[CharIndex] >= TEXT('0') && InSeedName[CharIndex] <= TEXT('9'))
65   Операция — --CharIndex
68 Если ((InSeedName.Len() > 0) && (CharIndex == -1))
71   Записывает в TrimmedBaseName значение InSeedName + TEXT("_")
72   Записывает в IntSuffix значение 2
74 Иначе
74   Если ((CharIndex >= 0) && (CharIndex < InSeedName.Len() - 1))
76     Объявляет — const FString TrailingInteger = InSeedName.RightChop(CharIndex + 1);
77     Записывает в TrailingIntegerLength значение TrailingInteger.Len()
78     Записывает в TrimmedBaseName значение InSeedName.Left(CharIndex + 1)
79     Записывает в IntSuffix значение FCString::Atoi(*TrailingInteger)
81   Иначе
83     Записывает в TrimmedBaseName значение InSeedName
```

<a id="sym-227709"></a>

## FUniqueNameGenerator::GenerateName

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationCompiler.cpp, строка 88 · function

```
FString FUniqueNameGenerator::GenerateName()
```

AST · строки 88–108

```
90 Объявляет — FString Result;
91 Если (IntSuffix < 1)
93   Записывает в Result значение TrimmedBaseName
95 Иначе
97   Объявляет — FString Suffix = FString::Printf(TEXT("%d"), IntSuffix);
98   Цикл с условием — while (Suffix.Len() < TrailingIntegerLength)
100     Записывает в Suffix значение TEXT("0") + Suffix
102   Записывает в Result значение FString::Printf(TEXT("%s%s"), *TrimmedBaseName, *Suffix)
105 Операция — IntSuffix++
107 Возвращает Result
```

<a id="sym-227710"></a>

## FUniqueNameGenerator::GenerateUniqueNameWithinOuter

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationCompiler.cpp, строка 111 · function

```
FName FUniqueNameGenerator::GenerateUniqueNameWithinOuter(UObject * Outer)
```

AST · строки 111–121

```
113 Цикл с условием — while (true)
115   Объявляет — FName TestName(*GenerateName());
116   Если (FindObjectWithOuter(Outer, nullptr, TestName) == nullptr)
118     Возвращает TestName
```

<a id="sym-227711"></a>

## FConversationEntryInfo::FConversationEntryInfo

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationCompiler.cpp, строка 131 · function

```
FConversationEntryInfo::FConversationEntryInfo(FGameplayTag InEntryTag,FString InEntryIdentifier)
```

AST · строки 131–135

```
133 Записывает в EntryTag значение InEntryTag
134 Записывает в EntryIdentifier значение InEntryIdentifier
```

<a id="sym-227712"></a>

## FConversationEntryInfo::operator ==

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationCompiler.cpp, строка 137 · function

```
bool FConversationEntryInfo::operator ==(const FConversationEntryInfo & Other) const
```

AST · строки 137–140

```
139 Возвращает EntryTag == Other.EntryTag && EntryIdentifier == Other.EntryIdentifier
```

<a id="sym-227713"></a>

## FConversationEntryInfo::operator !=

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationCompiler.cpp, строка 142 · function

```
bool FConversationEntryInfo::operator !=(const FConversationEntryInfo & Other) const
```

AST · строки 142–145

```
144 Возвращает EntryTag != Other.EntryTag || EntryIdentifier != Other.EntryIdentifier
```

<a id="sym-227714"></a>

## GetTypeHash

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationCompiler.cpp, строка 152 · function

```
uint32 GetTypeHash(const FConversationEntryInfo & EntryIdentifiersStruct)
```

AST · строки 152–155

```
154 Возвращает HashCombineFast(GetTypeHash(EntryIdentifiersStruct.EntryTag), GetTypeHash(EntryIdentifiersStruct.EntryIdentifier))
```

<a id="sym-227715"></a>

## FConversationCompiler::GetCompilerVersion

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationCompiler.cpp, строка 158 · function

```
int32 FConversationCompiler::GetCompilerVersion()
```

AST · строки 158–161

```
160 Возвращает (int32)EConversationCompilerVersion::LatestVersion
```

<a id="sym-227716"></a>

## FConversationCompiler::CreateNewGraph

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationCompiler.cpp, строка 163 · function

```
UConversationGraph * FConversationCompiler::CreateNewGraph(UConversationDatabase * ConversationAsset,FName GraphName)
```

AST · строки 163–173

```
165 Объявляет — UConversationGraph* NewGraph = CastChecked<UConversationGraph>(FBlueprintEditorUtils::CreateNewGraph(ConversationAsset, GraphName, UConversationGraph::StaticClass(), UConversationGraphSchema::StaticClass()));
167 Объявляет — const UEdGraphSchema* Schema = NewGraph->GetSchema();
168 Вызывает Schema->CreateDefaultNodesForGraph(*NewGraph)
170 Вызывает NewGraph->OnCreated()
172 Возвращает NewGraph
```

<a id="sym-227717"></a>

## FConversationCompiler::AddNewGraph

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationCompiler.cpp, строка 175 · function

```
UConversationGraph * FConversationCompiler::AddNewGraph(UConversationDatabase * ConversationAsset,const FString & DesiredName)
```

AST · строки 175–185

```
178 Объявляет — FUniqueNameGenerator NameGenerator(DesiredName);
179 Объявляет — const FName GraphName = NameGenerator.GenerateUniqueNameWithinOuter(ConversationAsset);
181 Вызывает check(ConversationAsset)
182 Объявляет — UConversationGraph* NewGraph = CreateNewGraph(ConversationAsset, GraphName);
183 Вызывает ConversationAsset->SourceGraphs.Add(NewGraph)
184 Возвращает NewGraph
```

<a id="sym-227718"></a>

## FConversationCompiler::GetNumGraphs

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationCompiler.cpp, строка 187 · function

```
int32 FConversationCompiler::GetNumGraphs(UConversationDatabase * ConversationAsset)
```

AST · строки 187–191

```
189 Вызывает check(ConversationAsset)
190 Возвращает ConversationAsset->SourceGraphs.Num()
```

<a id="sym-227719"></a>

## FConversationCompiler::GetGraphFromBank

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationCompiler.cpp, строка 193 · function

```
UConversationGraph * FConversationCompiler::GetGraphFromBank(UConversationDatabase * ConversationAsset,int32 Index)
```

AST · строки 193–197

```
195 Вызывает check(ConversationAsset)
196 Возвращает ConversationAsset->SourceGraphs.IsValidIndex(Index) ? CastChecked<UConversationGraph>(ConversationAsset->SourceGraphs[Index]) : nullptr
```

<a id="sym-227720"></a>

## FConversationCompiler::RebuildBank

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationCompiler.cpp, строка 199 · function

```
void FConversationCompiler::RebuildBank(UConversationDatabase * ConversationAsset)
```

AST · строки 199–379

```
201 Вызывает SCOPE_LOG_TIME_IN_SECONDS(TEXT("FConversationCompiler::RebuildBank"), nullptr)
203 Вызывает check(ConversationAsset)
205 Записывает в ConversationAsset->CompilerVersion значение GetCompilerVersion()
208 Объявляет — TArray<UConversationGraphNode*> AllGraphNodes;
209 Перебор — for (UEdGraph* Graph : ConversationAsset->SourceGraphs)
211   Вызывает Graph->GetNodesOfClass<UConversationGraphNode>(/*inout*/ AllGraphNodes)
215 Вызывает ConversationAsset->FullNodeMap.Reset()
216 Перебор — for (UConversationGraphNode* EdNode : AllGraphNodes)
218   Вызывает EdNode->ErrorMsg.Reset()
220   Если (EdNode->NodeInstance == nullptr)
222     Записывает в EdNode->ErrorMsg значение TEXT("Unknown Node")
223     Переходит к следующей итерации — continue;
226   Вызывает check(EdNode->GetRuntimeNode<UConversationNode>())
227   Вызывает check(EdNode->NodeGuid.IsValid())
230   Если (ConversationAsset->FullNodeMap.Contains(EdNode->NodeGuid))
232     Записывает в EdNode->ErrorMsg значение TEXT("Duplicate GUID")
234   Иначе
236     Вызывает ConversationAsset->FullNodeMap.Add(EdNode->NodeGuid, EdNode->GetRuntimeNode<UConversationNode>())
240   Если (UConversationGraphNode_Task* EdTaskNode = Cast<UConversationGraphNode_Task>(EdNode))
242     Объявляет — UConversationTaskNode* TaskNode = EdTaskNode->GetRuntimeNode<UConversationTaskNode>();
243     Вызывает TaskNode->SubNodes.Reset()
244     Перебор — for (UAIGraphNode* SubNode : EdTaskNode->SubNodes)
246       Объявляет — UConversationGraphNode* TypedSubNode = Cast<UConversationGraphNode>(SubNode);
247       Если (ensure(TypedSubNode))
249         Объявляет — UConversationSubNode* TaskSubNode = TypedSubNode->GetRuntimeNode<UConversationSubNode>();
250         Если (ensure(TaskSubNode))
252           Вызывает TaskNode->SubNodes.Add(TaskSubNode)
254         Иначе
256           Вызывает UE_LOGF(LogCommonConversationGraph, Warning, "Invalid TaskSubNode inside Conversation Asset %ls", *ConversationAsset->GetPrimaryAssetId().ToString())
259       Иначе
261         Вызывает UE_LOGF(LogCommonConversationGraph, Warning, "Invalid TypedSubNode inside Conversation Asset %ls", *ConversationAsset->GetPrimaryAssetId().ToString())
267   Если (UConversationNodeWithLinks* RuntimeNodeWithLinks = Cast<UConversationNodeWithLinks>(EdNode->NodeInstance))
269     Вызывает RuntimeNodeWithLinks->OutputConnections.Reset()
271     Объявляет — UEdGraphPin* OutputPin = EdNode->GetOutputPin();
272     Вызывает check(OutputPin)
274     Вызывает ForeachConnectedOutgoingConversationNodeSorted(OutputPin, [RuntimeNodeWithLinks](UConversationGraphNode* RemoteNode) { RuntimeNodeWithLinks->OutputConnections.Add(RemoteNode->NodeGuid); if (UConversationNodeWithLinks* ChildNodeWithLinks = Cast<UConversationNodeWithLinks>(RemoteNode->NodeInstance)) { // Tell child about its parent so calls to 'GetParentNode' work as expected // Could alternatively pass as FGuid and store similarly to 'output connections' (from RuntimeNodeWithLinks->GetNodeGuid()), // Users would need to call UConversationRegistry::GetRuntimeNodeFromGUID when they want the parent node in that case ChildNodeWithLinks->InitializeNode(RuntimeNodeWithLinks); } })
289 Вызывает ConversationAsset->EntryTags.Reset()
290 Объявляет — TMap<FConversationEntryInfo, TArray<FGuid>> EntryMap;
291 Объявляет — TArray<UConversationGraphNode_EntryPoint*> EntryGraphNodes;
292 Перебор — for (UConversationGraphNode* EdNode : AllGraphNodes)
294   Если (UConversationGraphNode_EntryPoint* EdEntryNode = Cast<UConversationGraphNode_EntryPoint>(EdNode))
296     Объявляет — UConversationEntryPointNode* EntryNode = EdEntryNode->GetRuntimeNode<UConversationEntryPointNode>();
297     Если (ensure(EntryNode))
299       Если (EntryNode->EntryTag.IsValid())
301         Вызывает EntryMap.FindOrAdd(FConversationEntryInfo(EntryNode->EntryTag, EntryNode->GetIdentifier())).Add(EdEntryNode->NodeGuid)
302         Вызывает EntryGraphNodes.Add(EdEntryNode)
304       Иначе
306         Записывает в EdEntryNode->ErrorMsg значение TEXT("No EntryTag set")
313 Перебор — for (const auto& KVP : EntryMap)
315   Объявляет — FConversationEntryList Entry;
316   Записывает в Entry.EntryTag значение KVP.Key.EntryTag
317   Записывает в Entry.EntryIdentifier значение KVP.Key.EntryIdentifier
318   Вызывает Entry.DestinationList.Append(KVP.Value)
320   Вызывает ConversationAsset->EntryTags.Add(Entry)
324 Объявляет — TSet<UConversationGraphNode*> ReachableNodeSet;
326 Объявляет — TArray<UConversationGraphNode*> ReachableStack;
327 Вызывает ReachableStack.Append(EntryGraphNodes)
329 Цикл с условием — while (ReachableStack.Num() > 0)
331   Объявляет — UConversationGraphNode* Candidate = ReachableStack.Pop();
333   Если (!ReachableNodeSet.Contains(Candidate) && !Candidate->HasErrors())
335     Вызывает ReachableNodeSet.Add(Candidate)
337     Если (UEdGraphPin* OutputPin = Candidate->GetOutputPin())
339       Вызывает ForeachConnectedOutgoingConversationNode(OutputPin, [&ReachableStack](UConversationGraphNode* RemoteNode) { ReachableStack.Add(RemoteNode); })
348 Вызывает ConversationAsset->ReachableNodeMap.Reset()
349 Вызывает ConversationAsset->InternalNodeIds.Reset()
350 Вызывает ConversationAsset->ExitTags.Reset()
351 Перебор — for (UConversationGraphNode* EdNode : ReachableNodeSet)
353   Объявляет — UConversationNode* NodeInstance = CastChecked<UConversationNode>(EdNode->NodeInstance);
354   Записывает в NodeInstance->Compiled_NodeGUID значение EdNode->NodeGuid
357   Вызывает ConversationAsset->ReachableNodeMap.Add(EdNode->NodeGuid, NodeInstance)
358   Вызывает ConversationAsset->InternalNodeIds.Add(EdNode->NodeGuid)
360   Если (UConversationLinkNode* ExitTagNode = Cast<UConversationLinkNode>(NodeInstance))
362     Вызывает ConversationAsset->ExitTags.AddTag(ExitTagNode->GetRemoteEntryTag())
```

<a id="sym-227721"></a>

## FConversationCompiler::RebuildBank::__anonb043519c0102

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationCompiler.cpp, строка 275 · function

```
FConversationCompiler::RebuildBank::__anonb043519c0102(UConversationGraphNode* RemoteNode)
```

Лямбда AST · строки 275–284

```
274 Захват лямбды — [RuntimeNodeWithLinks]
276 Вызывает RuntimeNodeWithLinks->OutputConnections.Add(RemoteNode->NodeGuid)
277 Если (UConversationNodeWithLinks* ChildNodeWithLinks = Cast<UConversationNodeWithLinks>(RemoteNode->NodeInstance))
282   Вызывает ChildNodeWithLinks->InitializeNode(RuntimeNodeWithLinks)
```

<a id="sym-227722"></a>

## FConversationCompiler::RebuildBank::__anonb043519c0202

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationCompiler.cpp, строка 339 · function

```
FConversationCompiler::RebuildBank::__anonb043519c0202(UConversationGraphNode* RemoteNode)
```

Лямбда AST · строки 339–341

```
339 Захват лямбды — [&ReachableStack]
340 Вызывает ReachableStack.Add(RemoteNode)
```

<a id="sym-227723"></a>

## FConversationCompiler::ForeachConnectedOutgoingConversationNode

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationCompiler.cpp, строка 381 · function

```
void FConversationCompiler::ForeachConnectedOutgoingConversationNode(UEdGraphPin * Pin,TFunctionRef<void (UConversationGraphNode *)> Predicate)
```

AST · строки 381–394

```
383 Перебор — for (UEdGraphPin* RemotePin : Pin->LinkedTo)
385   Если (UConversationGraphNode_Knot* Knot = Cast<UConversationGraphNode_Knot>(RemotePin->GetOwningNode()))
387     Вызывает ForeachConnectedOutgoingConversationNode(Knot->GetOutputPin(), Predicate)
389   Иначе
389     Если (UConversationGraphNode* RemoteNode = Cast<UConversationGraphNode>(RemotePin->GetOwningNode()))
391       Вызывает Predicate(RemoteNode)
```

<a id="sym-227724"></a>

## FConversationCompiler::ForeachConnectedOutgoingConversationNodeSorted

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationCompiler.cpp, строка 396 · function

```
void FConversationCompiler::ForeachConnectedOutgoingConversationNodeSorted(UEdGraphPin * Pin,TFunctionRef<void (UConversationGraphNode *)> Predicate)
```

AST · строки 396–412

```
398 Объявляет — TArray<UEdGraphPin*> SortedPins = Pin->LinkedTo;
399 Вызывает Algo::SortBy(SortedPins, UE::CommonConversationGraph::Private::GetNodeXLocation)
401 Перебор — for (UEdGraphPin* RemotePin : SortedPins)
403   Если (UConversationGraphNode_Knot* Knot = Cast<UConversationGraphNode_Knot>(RemotePin->GetOwningNode()))
405     Вызывает ForeachConnectedOutgoingConversationNode(Knot->GetOutputPin(), Predicate)
407   Иначе
407     Если (UConversationGraphNode* RemoteNode = Cast<UConversationGraphNode>(RemotePin->GetOwningNode()))
409       Вызывает Predicate(RemoteNode)
```

<a id="sym-227725"></a>

## FConversationCompiler::ScanAndRecompileOutOfDateCompiledConversations

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationCompiler.cpp, строка 414 · function

```
void FConversationCompiler::ScanAndRecompileOutOfDateCompiledConversations()
```

AST · строки 414–445

```
416 Объявляет — TArray<FAssetData> AllConversations;
417 Вызывает UAssetManager::Get().GetPrimaryAssetDataList(FPrimaryAssetType(UConversationDatabase::StaticClass()->GetFName()), AllConversations)
419 Объявляет — TArray<UPackage*> OutOfDateConversationPackages;
421 Перебор — for (FAssetData& ConversationAsset : AllConversations)
423   Объявляет — const int32 ConversationCompilerVersion = ConversationAsset.GetTagValueRef<int32>(GET_MEMBER_NAME_CHECKED(UConversationDatabase, CompilerVersion));
424   Если (ConversationCompilerVersion < GetCompilerVersion())
426     Если (UConversationDatabase* ConversationDB = Cast<UConversationDatabase>(ConversationAsset.GetAsset()))
428       Вызывает FConversationCompiler::RebuildBank(ConversationDB)
429       Вызывает OutOfDateConversationPackages.Add(ConversationDB->GetOutermost())
434 Если (OutOfDateConversationPackages.Num() > 0)
436   Объявляет — EAppReturnType::Type SaveConversations = FMessageDialog::Open(EAppMsgType::YesNo, FText::Format(LOCTEXT("ResaveConversations", "We found {0} conversations on an old version of the compiler that need to be resaved.\n\nSave?"), OutOfDateConversationPackages.Num()) );
440   Если (SaveConversations == EAppReturnType::Yes)
442     Вызывает FEditorFileUtils::PromptForCheckoutAndSave(OutOfDateConversationPackages, /*bCheckDirty*/false, /*bPromptToSave*/false)
```

<a id="sym-227726"></a>

## UConversationGraph::UConversationGraph

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraph.cpp, строка 14 · function

```
UConversationGraph::UConversationGraph(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–19

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в Schema значение UConversationGraphSchema::StaticClass()
18 Записывает в bLockUpdates значение false
```

<a id="sym-227727"></a>

## UConversationGraph::UpdateAsset

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraph.cpp, строка 21 · function

```
void UConversationGraph::UpdateAsset(int32 UpdateFlags)
```

AST · строки 21–45

```
23 Если (bLockUpdates)
25   Завершает вызов без значения
29 Перебор — for (UEdGraphNode* Node : Nodes)
31   Если (UAIGraphNode* AINode = Cast<UAIGraphNode>(Node))
33     Перебор — for (UAIGraphNode* SubNode : AINode->SubNodes)
35       Если (SubNode != nullptr)
37         Записывает в SubNode->ParentNode значение AINode
43 Объявляет — UConversationDatabase* ConversationAsset = CastChecked<UConversationDatabase>(GetOuter());
44 Вызывает FConversationCompiler::RebuildBank(ConversationAsset)
```

<a id="sym-227728"></a>

## FConversationGraphConnectionDrawingPolicy::FConversationGraphConnectionDrawingPolicy

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphConnectionDrawingPolicy.cpp, строка 8 · function

```
FConversationGraphConnectionDrawingPolicy::FConversationGraphConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

AST · строки 8–12

```
9 Инициализирует — : FConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, ZoomFactor, InClippingRect, InDrawElements) , GraphObj(InGraphObj)
11 Пустое тело функции.
```

<a id="sym-227729"></a>

## FConversationGraphConnectionDrawingPolicy::DetermineWiringStyle

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphConnectionDrawingPolicy.cpp, строка 14 · function

```
void FConversationGraphConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

AST · строки 14–69

```
16 Записывает в Params.AssociatedPin1 значение OutputPin
17 Записывает в Params.AssociatedPin2 значение InputPin
18 Записывает в Params.WireThickness значение 1.5f
20 Записывает в Params.WireColor значение ConversationEditorColors::Connection::Default
22 Объявляет — UConversationGraphNode* FromNode = OutputPin ? Cast<UConversationGraphNode>(OutputPin->GetOwningNode()) : NULL;
23 Объявляет — UConversationGraphNode* ToNode = InputPin ? Cast<UConversationGraphNode>(InputPin->GetOwningNode()) : NULL;
24 Если (ToNode && FromNode)
26   Ветка препроцессора — #ifdef TODO_CONVERSATION_EDITOR //@TODO: CONVERSATION: Find uses of TODO_CONVERSATION_EDITOR
27     Если ((ToNode->bDebuggerMarkCurrentlyActive && FromNode->bDebuggerMarkCurrentlyActive) || (ToNode->bDebuggerMarkPreviouslyActive && FromNode->bDebuggerMarkPreviouslyActive))
30       Записывает в Params.WireThickness значение 10.0f
31       Записывает в Params.bDrawBubbles значение true
33     Иначе
33       Если (FConversationDebugger::IsPlaySessionPaused())
35         Объявляет — UConversationGraphNode* FirstToNode = ToNode;
36         Объявляет — int32 FirstPathIdx = ToNode->DebuggerSearchPathIndex;
37         Цикл — for (int32 i = 0; i < ToNode->Decorators.Num(); i++)
39           Объявляет — UConversationGraphNode* TestNode = ToNode->Decorators[i];
40           Если (TestNode->DebuggerSearchPathIndex != INDEX_NONE && (TestNode->bDebuggerMarkSearchSucceeded || TestNode->bDebuggerMarkSearchFailed))
43             Если (TestNode->DebuggerSearchPathIndex < FirstPathIdx || FirstPathIdx == INDEX_NONE)
45               Записывает в FirstPathIdx значение TestNode->DebuggerSearchPathIndex
46               Записывает в FirstToNode значение TestNode
51         Если (FirstToNode->bDebuggerMarkSearchSucceeded || FirstToNode->bDebuggerMarkSearchFailed)
53           Записывает в Params.WireThickness значение 5.0f
54           Записывает в Params.WireColor значение FirstToNode->bDebuggerMarkSearchSucceeded ? ConversationEditorColors::Debugger::SearchSucceeded : ConversationEditorColors::Debugger::SearchFailed
58           Записывает в Params.bUserFlag1 значение true
64 Объявляет — const bool bDeemphasizeUnhoveredPins = HoveredPins.Num() > 0;
65 Если (bDeemphasizeUnhoveredPins)
67   Вызывает ApplyHoverDeemphasis(OutputPin, InputPin, /*inout*/ Params.WireThickness, /*inout*/ Params.WireColor)
```

<a id="sym-227730"></a>

## FConversationGraphConnectionDrawingPolicy::Draw

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphConnectionDrawingPolicy.cpp, строка 71 · function

```
void FConversationGraphConnectionDrawingPolicy::Draw(TMap<TSharedRef<SWidget>,FArrangedWidget> & InPinGeometries,FArrangedChildren & ArrangedNodes)
```

AST · строки 71–84

```
74 Вызывает NodeWidgetMap.Empty()
75 Цикл — for (int32 NodeIndex = 0; NodeIndex < ArrangedNodes.Num(); ++NodeIndex)
77   Объявляет — FArrangedWidget& CurWidget = ArrangedNodes[NodeIndex];
78   Объявляет — TSharedRef<SGraphNode> ChildNode = StaticCastSharedRef<SGraphNode>(CurWidget.Widget);
79   Вызывает NodeWidgetMap.Add(ChildNode->GetNodeObj(), NodeIndex)
83 Вызывает FConnectionDrawingPolicy::Draw(InPinGeometries, ArrangedNodes)
```

<a id="sym-227731"></a>

## FConversationGraphConnectionDrawingPolicy::DrawPreviewConnector

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphConnectionDrawingPolicy.cpp, строка 86 · function

```
void FConversationGraphConnectionDrawingPolicy::DrawPreviewConnector(const FGeometry & PinGeometry,const FVector2f & StartPoint,const FVector2f & EndPoint,UEdGraphPin * Pin)
```

AST · строки 86–99

```
88 Объявляет — FConnectionParams Params;
89 Вызывает DetermineWiringStyle(Pin, nullptr, /*inout*/ Params)
91 Если (Pin->Direction == EEdGraphPinDirection::EGPD_Output)
93   Вызывает DrawSplineWithArrow(FGeometryHelper::FindClosestPointOnGeom(PinGeometry, EndPoint), EndPoint, Params)
95 Иначе
97   Вызывает DrawSplineWithArrow(FGeometryHelper::FindClosestPointOnGeom(PinGeometry, StartPoint), StartPoint, Params)
```

<a id="sym-227732"></a>

## FConversationGraphConnectionDrawingPolicy::DrawSplineWithArrow

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphConnectionDrawingPolicy.cpp, строка 101 · function

```
void FConversationGraphConnectionDrawingPolicy::DrawSplineWithArrow(const FVector2f & StartAnchorPoint,const FVector2f & EndAnchorPoint,const FConnectionParams & Params)
```

AST · строки 101–108

```
104 Объявляет — const FVector2f& P0 = Params.bUserFlag1 ? EndAnchorPoint : StartAnchorPoint;
105 Объявляет — const FVector2f& P1 = Params.bUserFlag1 ? StartAnchorPoint : EndAnchorPoint;
107 Вызывает Internal_DrawLineWithArrow(P0, P1, Params)
```

<a id="sym-227733"></a>

## FConversationGraphConnectionDrawingPolicy::Internal_DrawLineWithArrow

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphConnectionDrawingPolicy.cpp, строка 110 · function

```
void FConversationGraphConnectionDrawingPolicy::Internal_DrawLineWithArrow(const FVector2f & StartAnchorPoint,const FVector2f & EndAnchorPoint,const FConnectionParams & Params)
```

AST · строки 110–143

```
113 Объявляет — const float LineSeparationAmount = 4.5f;
115 Объявляет — const FVector2f DeltaPos = EndAnchorPoint - StartAnchorPoint;
116 Объявляет — const FVector2f UnitDelta = DeltaPos.GetSafeNormal();
117 Объявляет — const FVector2f Normal = FVector2f(DeltaPos.Y, -DeltaPos.X).GetSafeNormal();
120 Объявляет — const FVector2f DirectionBias = Normal * LineSeparationAmount;
121 Объявляет — const FVector2f LengthBias = ArrowRadius.X * UnitDelta;
122 Объявляет — const FVector2f StartPoint = StartAnchorPoint + DirectionBias + LengthBias;
123 Объявляет — const FVector2f EndPoint = EndAnchorPoint + DirectionBias - LengthBias;
126 Вызывает DrawConnection(WireLayerID, StartPoint, EndPoint, Params)
129 Объявляет — const FVector2f ArrowDrawPos = EndPoint - ArrowRadius;
130 Объявляет — const float AngleInRadians = FMath::Atan2(DeltaPos.Y, DeltaPos.X);
132 Вызывает FSlateDrawElement::MakeRotatedBox( DrawElementsList, ArrowLayerID, FPaintGeometry(ArrowDrawPos, ArrowImage->ImageSize * ZoomFactor, ZoomFactor), ArrowImage, ESlateDrawEffect::None, AngleInRadians, TOptional<FVector2f>(), FSlateDrawElement::RelativeToElement, Params.WireColor )
```

<a id="sym-227734"></a>

## FConversationGraphConnectionDrawingPolicy::DrawSplineWithArrow

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphConnectionDrawingPolicy.cpp, строка 145 · function

```
void FConversationGraphConnectionDrawingPolicy::DrawSplineWithArrow(const FGeometry & StartGeom,const FGeometry & EndGeom,const FConnectionParams & Params)
```

AST · строки 145–157

```
148 Объявляет — const FVector2f StartCenter = FGeometryHelper::CenterOf(StartGeom);
149 Объявляет — const FVector2f EndCenter = FGeometryHelper::CenterOf(EndGeom);
150 Объявляет — const FVector2f SeedPoint = (StartCenter + EndCenter) * 0.5f;
153 Объявляет — const FVector2f StartAnchorPoint = FGeometryHelper::FindClosestPointOnGeom(StartGeom, SeedPoint);
154 Объявляет — const FVector2f EndAnchorPoint = FGeometryHelper::FindClosestPointOnGeom(EndGeom, SeedPoint);
156 Вызывает DrawSplineWithArrow(StartAnchorPoint, EndAnchorPoint, Params)
```

<a id="sym-227735"></a>

## FConversationGraphConnectionDrawingPolicy::ComputeSplineTangent

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphConnectionDrawingPolicy.cpp, строка 159 · function

```
FVector2f FConversationGraphConnectionDrawingPolicy::ComputeSplineTangent(const FVector2f & Start,const FVector2f & End) const
```

AST · строки 159–165

```
161 Объявляет — const FVector2f Delta = End - Start;
162 Объявляет — const FVector2f NormDelta = Delta.GetSafeNormal();
164 Возвращает NormDelta
```

<a id="sym-227736"></a>

## UConversationGraphNode::UConversationGraphNode

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode.cpp, строка 23 · function

```
UConversationGraphNode::UConversationGraphNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–26

```
24 Инициализирует — : Super(ObjectInitializer)
25 Пустое тело функции.
```

<a id="sym-227737"></a>

## UConversationGraphNode::CanCreateUnderSpecifiedSchema

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode.cpp, строка 28 · function

```
bool UConversationGraphNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * DesiredSchema) const
```

AST · строки 28–32

```
30 Вызывает check(DesiredSchema)
31 Возвращает DesiredSchema->GetClass()->IsChildOf(UConversationGraphSchema::StaticClass())
```

<a id="sym-227738"></a>

## UConversationGraphNode::FindDiffs

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode.cpp, строка 34 · function

```
void UConversationGraphNode::FindDiffs(UEdGraphNode * OtherNode,FDiffResults & Results)
```

AST · строки 34–115

```
36 Вызывает Super::FindDiffs(OtherNode, Results)
39 Ветка препроцессора — #if 0
40   Объявляет — UBehaviorTreeGraphNode* OtherBTGraphNode = Cast<UBehaviorTreeGraphNode>(OtherNode);
41   Если (OtherBTGraphNode)
43     Объявляет — auto DiffSubNodes = [&Results](const FText& NodeTypeDisplayName, const TArray<UBehaviorTreeGraphNode*>& LhsSubNodes, const TArray<UBehaviorTreeGraphNode*>& RhsSubNodes) { TArray<FGraphDiffControl::FNodeMatch> NodeMatches; TSet<const UEdGraphNode*> MatchedRhsNodes; FGraphDiffControl::FNodeDiffContext AdditiveDiffContext; AdditiveDiffContext.NodeTypeDisplayName = NodeTypeDisplayName; AdditiveDiffContext.bIsRootNode = false; // march through the all the nodes in the rhs and look for matches for (UEdGraphNode* RhsSubNode : RhsSubNodes) { FGraphDiffControl::FNodeMatch NodeMatch; NodeMatch.NewNode = RhsSubNode; // Do two passes, exact and soft for (UEdGraphNode* LhsSubNode : LhsSubNodes) { if (FGraphDiffControl::IsNodeMatch(LhsSubNode, RhsSubNode, true, &NodeMatches)) { NodeMatch.OldNode = LhsSubNode; break; } } if (NodeMatch.NewNode == nullptr) { for (UEdGraphNode* LhsSubNode : LhsSubNodes) { if (FGraphDiffControl::IsNodeMatch(LhsSubNode, RhsSubNode, false, &NodeMatches)) { NodeMatch.OldNode = LhsSubNode; break; } } } // if we found a corresponding node in the lhs graph, track it (so we can prevent future matches with the same nodes) if (NodeMatch.IsValid()) { NodeMatches.Add(NodeMatch); MatchedRhsNodes.Add(NodeMatch.OldNode); } NodeMatch.Diff(AdditiveDiffContext, Results); } FGraphDiffControl::FNodeDiffContext SubtractiveDiffContext = AdditiveDiffContext; SubtractiveDiffContext.DiffMode = FGraphDiffControl::EDiffMode::Subtractive; SubtractiveDiffContext.DiffFlags = FGraphDiffControl::EDiffFlags::NodeExistance; // go through the lhs nodes to catch ones that may have been missing from the rhs graph for (UEdGraphNode* LhsSubNode : LhsSubNodes) { // if this node has already been matched, move on if (!LhsSubNode || MatchedRhsNodes.Find(LhsSubNode)) { continue; } // There can't be a matching node in RhsGraph because it would have been found above FGraphDiffControl::FNodeMatch NodeMatch; NodeMatch.NewNode = LhsSubNode; NodeMatch.Diff(SubtractiveDiffContext, Results); } };
111     Вызывает DiffSubNodes(LOCTEXT("DecoratorDiffDisplayName", "Decorator"), Decorators, OtherBTGraphNode->Decorators)
112     Вызывает DiffSubNodes(LOCTEXT("ServiceDiffDisplayName", "Service"), Services, OtherBTGraphNode->Services)
```

<a id="sym-227739"></a>

## UConversationGraphNode::GetNameIcon

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode.cpp, строка 117 · function

```
FName UConversationGraphNode::GetNameIcon() const
```

AST · строки 117–125

```
119 Если (const UConversationNode* RuntimeNode = Cast<const UConversationNode>(NodeInstance))
121   Возвращает RuntimeNode->GetNodeIconName()
124 Возвращает FName("BTEditor.Graph.BTNode.Icon")
```

<a id="sym-227740"></a>

## UConversationGraphNode::IsOutBoundConnectionAllowed

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode.cpp, строка 127 · function

```
bool UConversationGraphNode::IsOutBoundConnectionAllowed(const UConversationGraphNode * OtherNode,FText & OutErrorMessage) const
```

AST · строки 127–143

```
129 Если (!OtherNode)
131   Возвращает false
134 Если (const UConversationNodeWithLinks* MyTaskNode = GetRuntimeNode<UConversationNodeWithLinks>())
136   Если (const UConversationNodeWithLinks* OtherTaskNode = OtherNode->GetRuntimeNode<UConversationNodeWithLinks>())
138     Возвращает MyTaskNode->IsOutBoundConnectionAllowed(OtherTaskNode, OutErrorMessage)
142 Возвращает true
```

<a id="sym-227741"></a>

## UConversationGraphNode::IsOutBoundConnectionAllowed

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode.cpp, строка 145 · function

```
bool UConversationGraphNode::IsOutBoundConnectionAllowed(const UConversationGraphNode_Knot * KnotNode,FText & OutErrorMessage) const
```

AST · строки 145–170

```
147 Если (!KnotNode)
149   Возвращает false
152 Если (const UConversationNodeWithLinks* MyTaskNode = GetRuntimeNode<UConversationNodeWithLinks>())
154   Объявляет — TArray<UConversationGraphNode*> GraphNodes;
155   Вызывает KnotNode->GatherAllOutBoundGraphNodes(GraphNodes)
157   Перебор — for (const UConversationGraphNode* OtherNode : GraphNodes)
159     Если (const UConversationNodeWithLinks* OtherTaskNode = OtherNode->GetRuntimeNode<UConversationNodeWithLinks>())
161       Если (!MyTaskNode->IsOutBoundConnectionAllowed(OtherTaskNode, OutErrorMessage))
163         Возвращает false
169 Возвращает true
```

<a id="sym-227742"></a>

## UConversationGraphNode::GetDescription

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode.cpp, строка 172 · function

```
FText UConversationGraphNode::GetDescription() const
```

AST · строки 172–187

```
174 Если (const UConversationNode* RuntimeNode = Cast<const UConversationNode>(NodeInstance))
176   Если (!RuntimeNode->ShowPropertyEditors())
178     Возвращает RuntimeNode->GetStaticDescription()
180   Иначе
182     Возвращает FText::GetEmpty()
186 Возвращает Super::GetDescription()
```

<a id="sym-227743"></a>

## UConversationGraphNode::GetNodeTitle

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode.cpp, строка 189 · function

```
FText UConversationGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 189–205

```
191 Если (const UConversationNode* RuntimeNode = Cast<const UConversationNode>(NodeInstance))
193   Возвращает RuntimeNode->GetDisplayNameText()
196 Если (!ClassData.GetClassName().IsEmpty())
198   Объявляет — FString StoredClassName = ClassData.GetClassName();
199   Вызывает StoredClassName.RemoveFromEnd(TEXT("_C"))
201   Возвращает FText::Format(NSLOCTEXT("ConversationGraph", "NodeClassError", "Class {0} not found, make sure it's saved!"), FText::FromString(StoredClassName))
204 Возвращает Super::GetNodeTitle(TitleType)
```

<a id="sym-227744"></a>

## UConversationGraphNode::GetNodeBodyTintColor

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode.cpp, строка 207 · function

```
FLinearColor UConversationGraphNode::GetNodeBodyTintColor() const
```

AST · строки 207–210

```
209 Возвращает ConversationEditorColors::NodeBody::Default
```

<a id="sym-227745"></a>

## UConversationGraphNode::GetJumpTargetForDoubleClick

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode.cpp, строка 212 · function

```
UObject * UConversationGraphNode::GetJumpTargetForDoubleClick() const
```

AST · строки 212–215

```
214 Возвращает (NodeInstance != nullptr) ? NodeInstance->GetClass() : nullptr
```

<a id="sym-227746"></a>

## UConversationGraphNode::CanJumpToDefinition

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode.cpp, строка 217 · function

```
bool UConversationGraphNode::CanJumpToDefinition() const
```

AST · строки 217–220

```
219 Возвращает GetJumpTargetForDoubleClick() != nullptr
```

<a id="sym-227747"></a>

## UConversationGraphNode::JumpToDefinition

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode.cpp, строка 222 · function

```
void UConversationGraphNode::JumpToDefinition() const
```

AST · строки 222–230

```
224 Если (UObject* HyperlinkTarget = GetJumpTargetForDoubleClick())
226   Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(HyperlinkTarget)
```

<a id="sym-227748"></a>

## UConversationGraphNode::RequestRebuildConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode.cpp, строка 232 · function

```
void UConversationGraphNode::RequestRebuildConversation()
```

AST · строки 232–235

```
234 Вызывает FConversationCompiler::RebuildBank(Cast<UConversationDatabase>(GetGraph()->GetOuter()))
```

<a id="sym-227749"></a>

## UConversationGraphNode::CreateVisualWidget

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode.cpp, строка 237 · function

```
TSharedPtr<SGraphNode> UConversationGraphNode::CreateVisualWidget()
```

Возвращает результат SNew с аргументами SConversationGraphNode, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает SNew(SConversationGraphNode, this)
```

<a id="sym-227750"></a>

## UConversationGraphNode_Choice::UConversationGraphNode_Choice

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Choice.cpp, строка 11 · function

```
UConversationGraphNode_Choice::UConversationGraphNode_Choice(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–15

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в bIsSubNode значение true
```

<a id="sym-227751"></a>

## UConversationGraphNode_Choice::AllocateDefaultPins

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Choice.cpp, строка 17 · function

```
void UConversationGraphNode_Choice::AllocateDefaultPins()
```

AST · строки 17–20

```
18 Пустое тело функции.
```

<a id="sym-227752"></a>

## UConversationGraphNode_Choice::GetNodeBodyTintColor

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Choice.cpp, строка 22 · function

```
FLinearColor UConversationGraphNode_Choice::GetNodeBodyTintColor() const
```

AST · строки 22–25

```
24 Возвращает ConversationEditorColors::NodeBody::ChoiceColor
```

<a id="sym-227753"></a>

## UConversationGraphNode_Choice::GetNodeTitle

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Choice.cpp, строка 27 · function

```
FText UConversationGraphNode_Choice::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 27–53

```
29 Если (NodeInstance)
31   Объявляет — UConversationChoiceNode* RuntimeNode = GetRuntimeNode<UConversationChoiceNode>();
32   Если (ensure(RuntimeNode))
34     Объявляет — const bool bIsDerivedType = RuntimeNode->GetClass() != UConversationChoiceNode::StaticClass();
36     Объявляет — FFormatNamedArguments Args;
37     Вызывает Args.Add(TEXT("ChoiceName"), RuntimeNode->DefaultChoiceDisplayText)
38     Ветка препроцессора — #if WITH_EDITOR
39       Вызывает Args.Add(TEXT("ChoiceClassName"), RuntimeNode->GetClass()->GetDisplayNameText())
40       Ветка препроцессора — #else
41         Вызывает Args.Add(TEXT("ChoiceClassName"), FText::FromName(RuntimeNode->GetClass()->GetDisplayNameText()))
44     Объявляет — const FText FormatString = (bIsDerivedType && !RuntimeNode->GetHideChoiceClassName()) ? LOCTEXT("UConversationGraphNode_Choice_GetNodeTitle_WithClass", "Choice \"{ChoiceName}\" ({ChoiceClassName})") : LOCTEXT("UConversationGraphNode_Choice_GetNodeTitle", "Choice \"{ChoiceName}\"");
48     Возвращает FText::Format(FormatString, Args)
52 Возвращает LOCTEXT("BrokenNode", "Broken Node")
```

<a id="sym-227754"></a>

## UConversationGraphNode_EntryPoint::UConversationGraphNode_EntryPoint

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_EntryPoint.cpp, строка 8 · function

```
UConversationGraphNode_EntryPoint::UConversationGraphNode_EntryPoint(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-227755"></a>

## UConversationGraphNode_EntryPoint::AllocateDefaultPins

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_EntryPoint.cpp, строка 12 · function

```
void UConversationGraphNode_EntryPoint::AllocateDefaultPins()
```

AST · строки 12–15

```
14 Вызывает CreatePin(EGPD_Output, UConversationGraphTypes::PinCategory_MultipleNodes, TEXT("Out"))
```

<a id="sym-227756"></a>

## UConversationGraphNode_EntryPoint::GetNameIcon

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_EntryPoint.cpp, строка 17 · function

```
FName UConversationGraphNode_EntryPoint::GetNameIcon() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Root.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает FName("BTEditor.Graph.BTNode.Root.Icon")
```

<a id="sym-227757"></a>

## UConversationGraphNode_Knot::UConversationGraphNode_Knot

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Knot.cpp, строка 18 · function

```
UConversationGraphNode_Knot::UConversationGraphNode_Knot(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–22

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в bCanRenameNode значение true
```

<a id="sym-227758"></a>

## UConversationGraphNode_Knot::AllocateDefaultPins

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Knot.cpp, строка 24 · function

```
void UConversationGraphNode_Knot::AllocateDefaultPins()
```

AST · строки 24–33

```
26 Объявляет — const FName InputPinName(TEXT("InputPin"));
27 Объявляет — const FName OutputPinName(TEXT("OutputPin"));
29 Объявляет — UEdGraphPin* MyInputPin = CreatePin(EGPD_Input, PC_Wildcard, InputPinName);
30 Записывает в MyInputPin->bDefaultValueIsIgnored значение true
32 Объявляет — UEdGraphPin* MyOutputPin = CreatePin(EGPD_Output, PC_Wildcard, OutputPinName);
```

<a id="sym-227759"></a>

## UConversationGraphNode_Knot::GetTooltipText

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Knot.cpp, строка 35 · function

```
FText UConversationGraphNode_Knot::GetTooltipText() const
```

AST · строки 35–39

```
38 Возвращает LOCTEXT("KnotTooltip", "Reroute Node (reroutes wires)")
```

<a id="sym-227760"></a>

## UConversationGraphNode_Knot::GetNodeTitle

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Knot.cpp, строка 41 · function

```
FText UConversationGraphNode_Knot::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 41–55

```
43 Если (TitleType == ENodeTitleType::EditableTitle)
45   Возвращает FText::FromString(NodeComment)
47 Иначе
47   Если (TitleType == ENodeTitleType::MenuTitle)
49     Возвращает LOCTEXT("KnotListTitle", "Add Reroute Node...")
51   Иначе
53     Возвращает LOCTEXT("KnotTitle", "Reroute Node")
```

<a id="sym-227761"></a>

## UConversationGraphNode_Knot::ShouldOverridePinNames

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Knot.cpp, строка 57 · function

```
bool UConversationGraphNode_Knot::ShouldOverridePinNames() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–60

```
59 Возвращает true
```

<a id="sym-227762"></a>

## UConversationGraphNode_Knot::GetPinNameOverride

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Knot.cpp, строка 62 · function

```
FText UConversationGraphNode_Knot::GetPinNameOverride(const UEdGraphPin & Pin) const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–66

```
65 Возвращает FText::GetEmpty()
```

<a id="sym-227763"></a>

## UConversationGraphNode_Knot::OnRenameNode

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Knot.cpp, строка 68 · function

```
void UConversationGraphNode_Knot::OnRenameNode(const FString & NewName)
```

Выполняет присваивание NodeComment из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–71

```
70 Записывает в NodeComment значение NewName
```

<a id="sym-227764"></a>

## UConversationGraphNode_Knot::CanSplitPin

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Knot.cpp, строка 73 · function

```
bool UConversationGraphNode_Knot::CanSplitPin(const UEdGraphPin * Pin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–76

```
75 Возвращает false
```

<a id="sym-227765"></a>

## UConversationGraphNode_Knot::MakeNameValidator

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Knot.cpp, строка 78 · function

```
TSharedPtr<class INameValidatorInterface> UConversationGraphNode_Knot::MakeNameValidator() const
```

AST · строки 78–82

```
81 Возвращает MakeShareable(new FDummyNameValidator(EValidatorResult::Ok))
```

<a id="sym-227766"></a>

## UConversationGraphNode_Knot::GetPassThroughPin

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Knot.cpp, строка 84 · function

```
UEdGraphPin * UConversationGraphNode_Knot::GetPassThroughPin(const UEdGraphPin * FromPin) const
```

AST · строки 84–92

```
86 Если (FromPin && Pins.Contains(FromPin))
88   Возвращает FromPin == Pins[0] ? Pins[1] : Pins[0]
91 Возвращает nullptr
```

<a id="sym-227767"></a>

## UConversationGraphNode_Knot::CreateVisualWidget

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Knot.cpp, строка 94 · function

```
TSharedPtr<SGraphNode> UConversationGraphNode_Knot::CreateVisualWidget()
```

Возвращает результат SNew с аргументами SGraphNodeKnot, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает SNew(SGraphNodeKnot, this)
```

<a id="sym-227768"></a>

## UConversationGraphNode_Knot::GatherAllInBoundGraphNodes

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Knot.cpp, строка 99 · function

```
void UConversationGraphNode_Knot::GatherAllInBoundGraphNodes(TArray<UConversationGraphNode * > & OutGraphNodes) const
```

AST · строки 99–103

```
101 Объявляет — TArray<const UConversationGraphNode_Knot*> VisitedKnots;
102 Вызывает GatherAllInBoundGraphNodes_Internal(OutGraphNodes, VisitedKnots)
```

<a id="sym-227769"></a>

## UConversationGraphNode_Knot::GatherAllOutBoundGraphNodes

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Knot.cpp, строка 105 · function

```
void UConversationGraphNode_Knot::GatherAllOutBoundGraphNodes(TArray<UConversationGraphNode * > & OutGraphNodes) const
```

AST · строки 105–109

```
107 Объявляет — TArray<const UConversationGraphNode_Knot*> VisitedKnots;
108 Вызывает GatherAllOutBoundGraphNodes_Internal(OutGraphNodes, VisitedKnots)
```

<a id="sym-227770"></a>

## UConversationGraphNode_Knot::IsOutBoundConnectionAllowed

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Knot.cpp, строка 111 · function

```
bool UConversationGraphNode_Knot::IsOutBoundConnectionAllowed(const UConversationGraphNode * OtherNode,FText & OutErrorMessage) const
```

AST · строки 111–136

```
113 Если (!OtherNode)
115   Возвращает false
118 Если (const UConversationNodeWithLinks* OtherTaskNode = OtherNode->GetRuntimeNode<UConversationNodeWithLinks>())
120   Объявляет — TArray<UConversationGraphNode*> GraphNodes;
121   Вызывает GatherAllInBoundGraphNodes(GraphNodes)
123   Перебор — for (const UConversationGraphNode* MyNode : GraphNodes)
125     Если (const UConversationNodeWithLinks* MyTaskNode = MyNode->GetRuntimeNode<UConversationNodeWithLinks>())
127       Если (!MyTaskNode->IsOutBoundConnectionAllowed(OtherTaskNode, OutErrorMessage))
129         Возвращает false
135 Возвращает true
```

<a id="sym-227771"></a>

## UConversationGraphNode_Knot::IsOutBoundConnectionAllowed

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Knot.cpp, строка 138 · function

```
bool UConversationGraphNode_Knot::IsOutBoundConnectionAllowed(const UConversationGraphNode_Knot * OtherKnotNode,FText & OutErrorMessage) const
```

AST · строки 138–171

```
140 Если (!OtherKnotNode)
142   Возвращает false
145 Объявляет — TArray<UConversationGraphNode*> InGraphNodes;
146 Вызывает GatherAllInBoundGraphNodes(InGraphNodes)
147 Вызывает OtherKnotNode->GatherAllInBoundGraphNodes(InGraphNodes)
149 Объявляет — TArray<UConversationGraphNode*> OutGraphNodes;
150 Вызывает GatherAllOutBoundGraphNodes(OutGraphNodes)
151 Вызывает OtherKnotNode->GatherAllOutBoundGraphNodes(OutGraphNodes)
153 Перебор — for (const UConversationGraphNode* MyNode : InGraphNodes)
155   Если (const UConversationNodeWithLinks* MyTaskNode = MyNode->GetRuntimeNode<UConversationNodeWithLinks>())
157     Перебор — for (const UConversationGraphNode* OtherNode : OutGraphNodes)
159       Если (const UConversationNodeWithLinks* OtherTaskNode = OtherNode->GetRuntimeNode<UConversationNodeWithLinks>())
161         Если (!MyTaskNode->IsOutBoundConnectionAllowed(OtherTaskNode, OutErrorMessage))
163           Возвращает false
170 Возвращает true
```

<a id="sym-227772"></a>

## UConversationGraphNode_Knot::GatherAllInBoundGraphNodes_Internal

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Knot.cpp, строка 173 · function

```
void UConversationGraphNode_Knot::GatherAllInBoundGraphNodes_Internal(TArray<UConversationGraphNode * > & OutGraphNodes,TArray<const UConversationGraphNode_Knot * > & VisitedKnots) const
```

AST · строки 173–192

```
175 Если (VisitedKnots.Contains(this))
177   Завершает вызов без значения
179 Вызывает VisitedKnots.Add(this)
181 Перебор — for (UEdGraphPin* LinkedPin : GetInputPin()->LinkedTo)
183   Если (UConversationGraphNode* GraphNode = Cast<UConversationGraphNode>(LinkedPin->GetOwningNode()))
185     Вызывает OutGraphNodes.Add(GraphNode)
187   Иначе
187     Если (UConversationGraphNode_Knot* GraphKnot = Cast<UConversationGraphNode_Knot>(LinkedPin->GetOwningNode()))
189       Вызывает GraphKnot->GatherAllInBoundGraphNodes_Internal(OutGraphNodes, VisitedKnots)
```

<a id="sym-227773"></a>

## UConversationGraphNode_Knot::GatherAllOutBoundGraphNodes_Internal

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Knot.cpp, строка 194 · function

```
void UConversationGraphNode_Knot::GatherAllOutBoundGraphNodes_Internal(TArray<UConversationGraphNode * > & OutGraphNodes,TArray<const UConversationGraphNode_Knot * > & VisitedKnots) const
```

AST · строки 194–213

```
196 Если (VisitedKnots.Contains(this))
198   Завершает вызов без значения
200 Вызывает VisitedKnots.Add(this)
202 Перебор — for (UEdGraphPin* LinkedPin : GetOutputPin()->LinkedTo)
204   Если (UConversationGraphNode* GraphNode = Cast<UConversationGraphNode>(LinkedPin->GetOwningNode()))
206     Вызывает OutGraphNodes.Add(GraphNode)
208   Иначе
208     Если (UConversationGraphNode_Knot* GraphKnot = Cast<UConversationGraphNode_Knot>(LinkedPin->GetOwningNode()))
210       Вызывает GraphKnot->GatherAllOutBoundGraphNodes_Internal(OutGraphNodes, VisitedKnots)
```

<a id="sym-227774"></a>

## UConversationGraphNode_Requirement::UConversationGraphNode_Requirement

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Requirement.cpp, строка 8 · function

```
UConversationGraphNode_Requirement::UConversationGraphNode_Requirement(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в bIsSubNode значение true
```

<a id="sym-227775"></a>

## UConversationGraphNode_Requirement::AllocateDefaultPins

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Requirement.cpp, строка 14 · function

```
void UConversationGraphNode_Requirement::AllocateDefaultPins()
```

AST · строки 14–17

```
15 Пустое тело функции.
```

<a id="sym-227776"></a>

## UConversationGraphNode_Requirement::GetNodeBodyTintColor

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Requirement.cpp, строка 19 · function

```
FLinearColor UConversationGraphNode_Requirement::GetNodeBodyTintColor() const
```

AST · строки 19–22

```
21 Возвращает ConversationEditorColors::NodeBody::RequirementColor
```

<a id="sym-227777"></a>

## UConversationGraphNode_SideEffect::UConversationGraphNode_SideEffect

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_SideEffect.cpp, строка 8 · function

```
UConversationGraphNode_SideEffect::UConversationGraphNode_SideEffect(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в bIsSubNode значение true
```

<a id="sym-227778"></a>

## UConversationGraphNode_SideEffect::AllocateDefaultPins

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_SideEffect.cpp, строка 14 · function

```
void UConversationGraphNode_SideEffect::AllocateDefaultPins()
```

AST · строки 14–17

```
15 Пустое тело функции.
```

<a id="sym-227779"></a>

## UConversationGraphNode_SideEffect::GetNodeBodyTintColor

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_SideEffect.cpp, строка 19 · function

```
FLinearColor UConversationGraphNode_SideEffect::GetNodeBodyTintColor() const
```

AST · строки 19–22

```
21 Возвращает ConversationEditorColors::NodeBody::SideEffectColor
```

<a id="sym-227780"></a>

## UConversationGraphNode_Task::UConversationGraphNode_Task

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Task.cpp, строка 16 · function

```
UConversationGraphNode_Task::UConversationGraphNode_Task(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-227781"></a>

## UConversationGraphNode_Task::AllocateDefaultPins

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Task.cpp, строка 20 · function

```
void UConversationGraphNode_Task::AllocateDefaultPins()
```

AST · строки 20–24

```
22 Вызывает CreatePin(EGPD_Input, UConversationGraphTypes::PinCategory_MultipleNodes, TEXT("In"))
23 Вызывает CreatePin(EGPD_Output, UConversationGraphTypes::PinCategory_MultipleNodes, TEXT("Out"))
```

<a id="sym-227782"></a>

## UConversationGraphNode_Task::GetNodeTitle

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Task.cpp, строка 26 · function

```
FText UConversationGraphNode_Task::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 26–34

```
28 Если (const UConversationNode* MyNode = Cast<UConversationNode>(NodeInstance))
30   Возвращает MyNode->GetDisplayNameText()
33 Возвращает Super::GetNodeTitle(TitleType)
```

<a id="sym-227783"></a>

## UConversationGraphNode_Task::GetNodeBodyTintColor

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Task.cpp, строка 36 · function

```
FLinearColor UConversationGraphNode_Task::GetNodeBodyTintColor() const
```

AST · строки 36–47

```
38 Объявляет — FLinearColor Result = FLinearColor::Red;
39 Если (NodeInstance)
41   Если (!GetRuntimeNode<UConversationTaskNode>()->GetNodeBodyColor(/*out*/ Result))
43     Записывает в Result значение Super::GetNodeBodyTintColor()
46 Возвращает Result
```

<a id="sym-227784"></a>

## UConversationGraphNode_Task::GetNodeContextMenuActions

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Task.cpp, строка 49 · function

```
void UConversationGraphNode_Task::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 49–120

```
51 Объявляет — TWeakObjectPtr<UConversationGraphNode> WeakThis(const_cast<UConversationGraphNode_Task*>(this));
53 Объявляет — auto CreateAddRequirementSubMenu = [WeakThis](FMenuBuilder& MenuBuilder, UEdGraph* Graph) { TSharedRef<SGraphEditorActionMenuAI> Menu = SNew(SGraphEditorActionMenuAI) .GraphObj(Graph) .GraphNode(WeakThis.Get()) .SubNodeFlags((int32)EConversationGraphSubNodeType::Requirement) .AutoExpandActionMenu(true); MenuBuilder.AddWidget(Menu, FText(), true); };
65 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("ConversationGraphNode_Task");
66 Объявляет — const UConversationGraphSchema* Schema = Context->Graph ? Cast<const UConversationGraphSchema>(Context->Graph->GetSchema()) : nullptr;
68 Если (!Schema || Schema->HasSubNodeClasses(int32(EConversationGraphSubNodeType::Requirement)))
70   Вызывает Section.AddSubMenu( "AddRequirement", LOCTEXT("AddRequirement", "Add Requirement..."), LOCTEXT("AddRequirementTooltip", "Adds a new requirement as a subnode"), FNewMenuDelegate::CreateLambda(CreateAddRequirementSubMenu, (UEdGraph*)Context->Graph))
78 Объявляет — auto CreateAddSideEffectSubMenu = [WeakThis](FMenuBuilder& MenuBuilder, UEdGraph* Graph) { TSharedRef<SGraphEditorActionMenuAI> Menu = SNew(SGraphEditorActionMenuAI) .GraphObj(Graph) .GraphNode(WeakThis.Get()) .SubNodeFlags((int32)EConversationGraphSubNodeType::SideEffect) .AutoExpandActionMenu(true); MenuBuilder.AddWidget(Menu, FText(), true); };
90 Если (!Schema || Schema->HasSubNodeClasses(int32(EConversationGraphSubNodeType::SideEffect)))
92   Вызывает Section.AddSubMenu( "AddSideEffect", LOCTEXT("AddSideEffect", "Add Side Effect..."), LOCTEXT("AddSideEffectTooltip", "Adds a new side effect as a subnode"), FNewMenuDelegate::CreateLambda(CreateAddSideEffectSubMenu, (UEdGraph*)Context->Graph))
100 Объявляет — auto CreateAddChoiceSubMenu = [WeakThis](FMenuBuilder& MenuBuilder, UEdGraph* Graph) { TSharedRef<SGraphEditorActionMenuAI> Menu = SNew(SGraphEditorActionMenuAI) .GraphObj(Graph) .GraphNode(WeakThis.Get()) .SubNodeFlags((int32)EConversationGraphSubNodeType::Choice) .AutoExpandActionMenu(true); MenuBuilder.AddWidget(Menu, FText(), true); };
112 Если (!Schema || Schema->HasSubNodeClasses(int32(EConversationGraphSubNodeType::Choice)))
114   Вызывает Section.AddSubMenu( "AddChoice", LOCTEXT("AddChoice", "Add Choice..."), LOCTEXT("AddChoiceTooltip", "Adds a new choice as a subnode"), FNewMenuDelegate::CreateLambda(CreateAddChoiceSubMenu, (UEdGraph*)Context->Graph))
```

<a id="sym-227785"></a>

## UConversationGraphNode_Task::GetNodeContextMenuActions::__anon6710e1eb0102

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Task.cpp, строка 54 · function

```
UConversationGraphNode_Task::GetNodeContextMenuActions::__anon6710e1eb0102(FMenuBuilder& MenuBuilder, UEdGraph* Graph)
```

Лямбда AST · строки 54–63

```
53 Захват лямбды — [WeakThis]
55 Объявляет — TSharedRef<SGraphEditorActionMenuAI> Menu = SNew(SGraphEditorActionMenuAI) .GraphObj(Graph) .GraphNode(WeakThis.Get()) .SubNodeFlags((int32)EConversationGraphSubNodeType::Requirement) .AutoExpandActionMenu(true);
62 Вызывает MenuBuilder.AddWidget(Menu, FText(), true)
```

<a id="sym-227786"></a>

## UConversationGraphNode_Task::GetNodeContextMenuActions::__anon6710e1eb0202

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Task.cpp, строка 79 · function

```
UConversationGraphNode_Task::GetNodeContextMenuActions::__anon6710e1eb0202(FMenuBuilder& MenuBuilder, UEdGraph* Graph)
```

Лямбда AST · строки 79–88

```
78 Захват лямбды — [WeakThis]
80 Объявляет — TSharedRef<SGraphEditorActionMenuAI> Menu = SNew(SGraphEditorActionMenuAI) .GraphObj(Graph) .GraphNode(WeakThis.Get()) .SubNodeFlags((int32)EConversationGraphSubNodeType::SideEffect) .AutoExpandActionMenu(true);
87 Вызывает MenuBuilder.AddWidget(Menu, FText(), true)
```

<a id="sym-227787"></a>

## UConversationGraphNode_Task::GetNodeContextMenuActions::__anon6710e1eb0302

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Task.cpp, строка 101 · function

```
UConversationGraphNode_Task::GetNodeContextMenuActions::__anon6710e1eb0302(FMenuBuilder& MenuBuilder, UEdGraph* Graph)
```

Лямбда AST · строки 101–110

```
100 Захват лямбды — [WeakThis]
102 Объявляет — TSharedRef<SGraphEditorActionMenuAI> Menu = SNew(SGraphEditorActionMenuAI) .GraphObj(Graph) .GraphNode(WeakThis.Get()) .SubNodeFlags((int32)EConversationGraphSubNodeType::Choice) .AutoExpandActionMenu(true);
109 Вызывает MenuBuilder.AddWidget(Menu, FText(), true)
```

<a id="sym-227788"></a>

## UConversationGraphNode_Task::ApplyAddRequirementMenu

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphNode_Task.cpp, строка 122 · function

```
void UConversationGraphNode_Task::ApplyAddRequirementMenu(FMenuBuilder & MenuBuilder,UEdGraph * Graph)
```

AST · строки 122–134

```
124 Объявляет — TWeakObjectPtr<UConversationGraphNode> WeakThis(const_cast<UConversationGraphNode_Task*>(this));
126 Объявляет — TSharedRef<SGraphEditorActionMenuAI> Menu = SNew(SGraphEditorActionMenuAI) .GraphObj(Graph) .GraphNode(WeakThis.Get()) .SubNodeFlags((int32)EConversationGraphSubNodeType::Requirement) .AutoExpandActionMenu(true);
133 Вызывает MenuBuilder.AddWidget(Menu, FText(), true)
```

<a id="sym-227789"></a>

## GetConversationClassCache

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphSchema.cpp, строка 55 · function

```
FGraphNodeClassHelper & GetConversationClassCache()
```

Границы Ctags · строки 55–69

```
57 Если (!ConversationClassCache.IsValid())
59   Записывает в ConversationClassCache значение MakeShareable(new FGraphNodeClassHelper(UConversationNode::StaticClass()))
60   Вызывает FGraphNodeClassHelper::AddObservedBlueprintClasses(UConversationTaskNode::StaticClass())
61   Вызывает FGraphNodeClassHelper::AddObservedBlueprintClasses(UConversationEntryPointNode::StaticClass())
62   Вызывает FGraphNodeClassHelper::AddObservedBlueprintClasses(UConversationSideEffectNode::StaticClass())
63   Вызывает FGraphNodeClassHelper::AddObservedBlueprintClasses(UConversationRequirementNode::StaticClass())
64   Вызывает FGraphNodeClassHelper::AddObservedBlueprintClasses(UConversationChoiceNode::StaticClass())
65   Вызывает ConversationClassCache->UpdateAvailableBlueprintClasses()
68 Возвращает *ConversationClassCache.Get()
```

<a id="sym-227790"></a>

## IsConnectionAllowed

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphSchema.cpp, строка 71 · function

```
bool IsConnectionAllowed(const UEdGraphPin * PinA,const UEdGraphPin * PinB,FText & OutErrorMessage)
```

AST · строки 71–128

```
73 Если (!PinA || !PinB)
75   Возвращает false
78 Объявляет — const UConversationGraphNode* PinAGraphNode = Cast<UConversationGraphNode>(PinA->GetOwningNode());
79 Объявляет — const UConversationGraphNode_Knot* PinAKnot = Cast<UConversationGraphNode_Knot>(PinA->GetOwningNode());
80 Объявляет — const UConversationGraphNode* PinBGraphNode = Cast<UConversationGraphNode>(PinB->GetOwningNode());
81 Объявляет — const UConversationGraphNode_Knot* PinBKnot = Cast<UConversationGraphNode_Knot>(PinB->GetOwningNode());
84 Если (PinAGraphNode && PinBGraphNode)
86   Если (PinA->Direction == EGPD_Output)
88     Возвращает PinAGraphNode->IsOutBoundConnectionAllowed(PinBGraphNode, OutErrorMessage)
90   Иначе
90     Если (PinB->Direction == EGPD_Output)
92       Возвращает PinBGraphNode->IsOutBoundConnectionAllowed(PinAGraphNode, OutErrorMessage)
96 Иначе
96   Если (PinAKnot && PinBKnot)
98     Возвращает PinAKnot->IsOutBoundConnectionAllowed(PinBKnot, OutErrorMessage)
101   Иначе
103     Если (PinA->Direction == EGPD_Output)
105       Если (PinAGraphNode && PinBKnot)
107         Возвращает PinAGraphNode->IsOutBoundConnectionAllowed(PinBKnot, OutErrorMessage)
109       Иначе
109         Если (PinAKnot && PinBGraphNode)
111           Возвращает PinAKnot->IsOutBoundConnectionAllowed(PinBGraphNode, OutErrorMessage)
114     Иначе
114       Если (PinB->Direction == EGPD_Output)
116         Если (PinBGraphNode && PinAKnot)
118           Возвращает PinBGraphNode->IsOutBoundConnectionAllowed(PinAKnot, OutErrorMessage)
120         Иначе
120           Если (PinBKnot && PinAGraphNode)
122             Возвращает PinBKnot->IsOutBoundConnectionAllowed(PinAGraphNode, OutErrorMessage)
127 Возвращает true
```

<a id="sym-227791"></a>

## FConversationGraphSchemaAction_AutoArrange::PerformAction

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphSchema.cpp, строка 133 · function

```
UEdGraphNode * FConversationGraphSchemaAction_AutoArrange::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 133–141

```
140 Возвращает nullptr
```

<a id="sym-227792"></a>

## UConversationGraphSchema::UConversationGraphSchema

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphSchema.cpp, строка 148 · function

```
UConversationGraphSchema::UConversationGraphSchema(const FObjectInitializer & ObjectInitializer)
```

AST · строки 148–150

```
148 Инициализирует — : Super(ObjectInitializer)
149 Пустое тело функции.
```

<a id="sym-227793"></a>

## UConversationGraphSchema::CreateDefaultNodesForGraph

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphSchema.cpp, строка 152 · function

```
void UConversationGraphSchema::CreateDefaultNodesForGraph(UEdGraph & Graph) const
```

AST · строки 152–159

```
153 Пустое тело функции.
```

<a id="sym-227794"></a>

## UConversationGraphSchema::GetGraphNodeContextActions

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphSchema.cpp, строка 161 · function

```
void UConversationGraphSchema::GetGraphNodeContextActions(FGraphContextMenuBuilder & ContextMenuBuilder,int32 SubNodeFlags) const
```

Передаёт управление Super::GetGraphNodeContextActions с аргументами ContextMenuBuilder, SubNodeFlags. Сам вызов записан как отдельная инструкция.

AST · строки 161–164

```
163 Вызывает Super::GetGraphNodeContextActions(ContextMenuBuilder, SubNodeFlags)
```

<a id="sym-227795"></a>

## UConversationGraphSchema::HasSubNodeClasses

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphSchema.cpp, строка 166 · function

```
bool UConversationGraphSchema::HasSubNodeClasses(int32 SubNodeFlags) const
```

AST · строки 166–172

```
168 Объявляет — TArray<FGraphNodeClassData> TempClassData;
169 Объявляет — UClass* TempClass = nullptr;
170 Вызывает GetSubNodeClasses(SubNodeFlags, TempClassData, TempClass)
171 Возвращает !TempClassData.IsEmpty()
```

<a id="sym-227796"></a>

## UConversationGraphSchema::GetSubNodeClasses

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphSchema.cpp, строка 174 · function

```
void UConversationGraphSchema::GetSubNodeClasses(int32 SubNodeFlags,TArray<FGraphNodeClassData> & ClassData,UClass * & GraphNodeClass) const
```

AST · строки 174–216

```
176 Объявляет — FGraphNodeClassHelper& ClassCache = GetConversationClassCache();
177 Объявляет — TArray<FGraphNodeClassData> TempClassData;
179 Выбор ветви — switch ((EConversationGraphSubNodeType)SubNodeFlags)
181   Ветка EConversationGraphSubNodeType::Requirement
182     Вызывает ClassCache.GatherClasses(UConversationRequirementNode::StaticClass(), /*out*/ TempClassData)
183     Записывает в GraphNodeClass значение UConversationGraphNode_Requirement::StaticClass()
184     Выходит из ближайшего цикла или switch — break;
185   Ветка EConversationGraphSubNodeType::SideEffect
186     Вызывает ClassCache.GatherClasses(UConversationSideEffectNode::StaticClass(), /*out*/ TempClassData)
187     Записывает в GraphNodeClass значение UConversationGraphNode_SideEffect::StaticClass()
188     Выходит из ближайшего цикла или switch — break;
189   Ветка EConversationGraphSubNodeType::Choice
190     Вызывает ClassCache.GatherClasses(UConversationChoiceNode::StaticClass(), /*out*/ TempClassData)
191     Записывает в GraphNodeClass значение UConversationGraphNode_Choice::StaticClass()
192     Выходит из ближайшего цикла или switch — break;
193   Ветка default
194     Вызывает unimplemented()
197 Перебор — for (FGraphNodeClassData& Class : TempClassData)
199   Объявляет — bool bIsAllowed = false;
202   Если (!Class.GetPackageName().IsEmpty())
204     Записывает в bIsAllowed значение FBlueprintActionDatabase::IsClassAllowed(FTopLevelAssetPath(FName(Class.GetPackageName()), FName(Class.GetClassName())), FBlueprintActionDatabase::EPermissionsContext::Node)
206   Иначе
208     Записывает в bIsAllowed значение FBlueprintActionDatabase::IsClassAllowed(Class.GetClass(), FBlueprintActionDatabase::EPermissionsContext::Node)
211   Если (bIsAllowed)
213     Вызывает ClassData.Add(std::move(Class))
```

<a id="sym-227797"></a>

## UConversationGraphSchema::AddConversationNodeOptions

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphSchema.cpp, строка 218 · function

```
void UConversationGraphSchema::AddConversationNodeOptions(const FString & CategoryName,FGraphContextMenuBuilder & ContextMenuBuilder,TSubclassOf<UConversationNode> RuntimeNodeType,TSubclassOf<UConversationGraphNode> EditorNodeType) const
```

AST · строки 218–252

```
220 Объявляет — FCategorizedGraphActionListBuilder ListBuilder(CategoryName);
222 Объявляет — TArray<FGraphNodeClassData> NodeClasses;
223 Вызывает GetConversationClassCache().GatherClasses(RuntimeNodeType, /*out*/ NodeClasses)
225 Перебор — for (FGraphNodeClassData& NodeClass : NodeClasses)
227   Объявляет — bool bIsAllowed = false;
230   Если (!NodeClass.GetPackageName().IsEmpty())
232     Записывает в bIsAllowed значение FBlueprintActionDatabase::IsClassAllowed(FTopLevelAssetPath(FName(NodeClass.GetPackageName()), FName(NodeClass.GetClassName())), FBlueprintActionDatabase::EPermissionsContext::Node)
234   Иначе
236     Записывает в bIsAllowed значение FBlueprintActionDatabase::IsClassAllowed(NodeClass.GetClass(), FBlueprintActionDatabase::EPermissionsContext::Node)
239   Если (bIsAllowed)
241     Объявляет — const FText NodeTypeName = FText::FromString(FName::NameToDisplayString(NodeClass.ToString(), false));
243     Объявляет — TSharedPtr<FAISchemaAction_NewNode> AddOpAction = UAIGraphSchema::AddNewNodeAction(ListBuilder, NodeClass.GetCategory(), NodeTypeName, FText::GetEmpty());
245     Объявляет — UConversationGraphNode* OpNode = NewObject<UConversationGraphNode>(ContextMenuBuilder.OwnerOfTemporaries, EditorNodeType);
246     Записывает в OpNode->ClassData значение NodeClass
247     Записывает в AddOpAction->NodeTemplate значение OpNode
251 Вызывает ContextMenuBuilder.Append(ListBuilder)
```

<a id="sym-227798"></a>

## UConversationGraphSchema::GetGraphContextActions

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphSchema.cpp, строка 254 · function

```
void UConversationGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

AST · строки 254–283

```
256 Объявляет — const FName PinCategory = ContextMenuBuilder.FromPin ? ContextMenuBuilder.FromPin->PinType.PinCategory : UConversationGraphTypes::PinCategory_MultipleNodes;
260 Объявляет — const bool bNoParent = (ContextMenuBuilder.FromPin == NULL);
261 Объявляет — const bool bOnlyTasks = (PinCategory == UConversationGraphTypes::PinCategory_SingleTask);
262 Объявляет — const bool bOnlyComposites = (PinCategory == UConversationGraphTypes::PinCategory_SingleComposite);
263 Объявляет — const bool bAllowComposites = bNoParent || !bOnlyTasks || bOnlyComposites;
264 Объявляет — const bool bAllowTasks = bNoParent || !bOnlyComposites || bOnlyTasks;
266 Объявляет — FGraphNodeClassHelper& ClassCache = GetConversationClassCache();
268 Если (bAllowTasks)
270   Вызывает AddConversationNodeOptions(TEXT("Tasks"), ContextMenuBuilder, UConversationTaskNode::StaticClass(), UConversationGraphNode_Task::StaticClass())
273 Если (bNoParent || (ContextMenuBuilder.FromPin && (ContextMenuBuilder.FromPin->Direction == EGPD_Input)))
275   Вызывает AddConversationNodeOptions(TEXT("Entry Point"), ContextMenuBuilder, UConversationEntryPointNode::StaticClass(), UConversationGraphNode_EntryPoint::StaticClass())
278 Если (bNoParent)
280   Объявляет — TSharedPtr<FConversationGraphSchemaAction_AutoArrange> Action( new FConversationGraphSchemaAction_AutoArrange(FText::GetEmpty(), LOCTEXT("AutoArrange", "Auto Arrange"), FText::GetEmpty(), 0) );
281   Вызывает ContextMenuBuilder.AddAction(Action)
```

<a id="sym-227799"></a>

## UConversationGraphSchema::GetContextMenuActions

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphSchema.cpp, строка 285 · function

```
void UConversationGraphSchema::GetContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

AST · строки 285–302

```
287 Если (Context->Node && !Context->Pin)
289   Объявляет — const UConversationGraphNode* ConversationGraphNode = Cast<const UConversationGraphNode>(Context->Node);
290   Если (ConversationGraphNode && ConversationGraphNode->CanPlaceBreakpoints())
292     Объявляет — FToolMenuSection& Section = Menu->AddSection("EdGraphSchemaBreakpoints", LOCTEXT("BreakpointsHeader", "Breakpoints"));
293     Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().ToggleBreakpoint)
294     Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().AddBreakpoint)
295     Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().RemoveBreakpoint)
296     Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().EnableBreakpoint)
297     Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().DisableBreakpoint)
301 Вызывает Super::GetContextMenuActions(Menu, Context)
```

<a id="sym-227800"></a>

## UConversationGraphSchema::CanCreateConnection

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphSchema.cpp, строка 304 · function

```
const FPinConnectionResponse UConversationGraphSchema::CanCreateConnection(const UEdGraphPin * PinA,const UEdGraphPin * PinB) const
```

AST · строки 304–514

```
306 Если (PinA == nullptr || PinB == nullptr)
308   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("PinNull", "One or Both of the pins was null"))
312 Если (PinA->GetOwningNode() == PinB->GetOwningNode())
314   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("PinErrorSameNode", "Both are on the same node"))
318 Если (!PinA->GetOwningNode())
320   Если (PinA->Direction == EGPD_Input)
322     Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("InputNodeTypeUnrecognized", "Input node type undefined"))
324   Иначе
324     Если (PinA->Direction == EGPD_Output)
326       Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("OutputNodeTypeUnrecognized", "Output node type undefined"))
328     Иначе
330       Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("NodeTypeUnrecognized", "Owning node type undefined"))
334 Если (!PinB->GetOwningNode())
336   Если (PinB->Direction == EGPD_Input)
338     Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("InputNodeTypeUnrecognized", "Input node type undefined"))
340   Иначе
340     Если (PinB->Direction == EGPD_Output)
342       Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("OutputNodeTypeUnrecognized", "Output node type undefined"))
344     Иначе
346       Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("NodeTypeUnrecognized", "Owning node type undefined"))
350 Объявляет — const bool bPinAIsSingleComposite = (PinA->PinType.PinCategory == UConversationGraphTypes::PinCategory_SingleComposite);
351 Объявляет — const bool bPinAIsSingleTask = (PinA->PinType.PinCategory == UConversationGraphTypes::PinCategory_SingleTask);
352 Объявляет — const bool bPinAIsSingleNode = (PinA->PinType.PinCategory == UConversationGraphTypes::PinCategory_SingleNode);
354 Объявляет — const bool bPinBIsSingleComposite = (PinB->PinType.PinCategory == UConversationGraphTypes::PinCategory_SingleComposite);
355 Объявляет — const bool bPinBIsSingleTask = (PinB->PinType.PinCategory == UConversationGraphTypes::PinCategory_SingleTask);
356 Объявляет — const bool bPinBIsSingleNode = (PinB->PinType.PinCategory == UConversationGraphTypes::PinCategory_SingleNode);
358 Объявляет — const bool bPinAIsTask = PinA->GetOwningNode()->IsA(UConversationGraphNode_Task::StaticClass());
359 Объявляет — const bool bPinAIsComposite = false;
361 Объявляет — const bool bPinBIsTask = PinB->GetOwningNode()->IsA(UConversationGraphNode_Task::StaticClass());
362 Объявляет — const bool bPinBIsComposite = false;
364 Если ((bPinAIsSingleComposite && !bPinBIsComposite) || (bPinBIsSingleComposite && !bPinAIsComposite))
366   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("PinErrorOnlyComposite", "Only composite nodes are allowed"))
369 Если ((bPinAIsSingleTask && !bPinBIsTask) || (bPinBIsSingleTask && !bPinAIsTask))
371   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("PinErrorOnlyTask", "Only task nodes are allowed"))
375 Если ((PinA->Direction == EGPD_Input) && (PinB->Direction == EGPD_Input))
377   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("PinErrorInput", "Can't connect input node to input node"))
379 Иначе
379   Если ((PinB->Direction == EGPD_Output) && (PinA->Direction == EGPD_Output))
381     Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("PinErrorOutput", "Can't connect output node to output node"))
384 Операция — class FNodeVisitorCycleChecker { public: /** Check whether a loop in the graph would be caused by linking the passed-in nodes */ bool CheckForLoop(UEdGraphNode* StartNode, UEdGraphNode* EndNode) { VisitedNodes.Add(EndNode); return TraverseInputNodesToRoot(StartNode); } private: /** * Helper function for CheckForLoop() * @param Node The node to start traversal at * @return true if we reached a root node (i.e. a node with no input pins), false if we encounter a node we have already seen */ bool TraverseInputNodesToRoot(UEdGraphNode* Node) { VisitedNodes.Add(Node); // Follow every input pin until we cant any more ('root') or we reach a node we have seen (cycle) for (int32 PinIndex = 0; PinIndex < Node->Pins.Num(); ++PinIndex) { UEdGraphPin* MyPin = Node->Pins[PinIndex]; if (MyPin->Direction == EGPD_Input) { for (int32 LinkedPinIndex = 0; LinkedPinIndex < MyPin->LinkedTo.Num(); ++LinkedPinIndex) { UEdGraphPin* OtherPin = MyPin->LinkedTo[LinkedPinIndex]; if (OtherPin) { UEdGraphNode* OtherNode = OtherPin->GetOwningNode(); if (VisitedNodes.Contains(OtherNode)) { return false; } else { return TraverseInputNodesToRoot(OtherNode); } } } } } return true; } TSet<UEdGraphNode*> VisitedNodes; }
436 Если (ConversationEditorCVar::CheckForCyclesCVar)
439   Объявляет — FNodeVisitorCycleChecker CycleChecker;
440   Если (!CycleChecker.CheckForLoop(PinA->GetOwningNode(), PinB->GetOwningNode()))
442     Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("PinErrorcycle", "Can't create a graph cycle"))
447 Объявляет — FText ErrorMessage;
448 Если (!IsConnectionAllowed(PinA, PinB, ErrorMessage))
450   Если (ErrorMessage.IsEmpty())
452     Записывает в ErrorMessage значение LOCTEXT("DefaultConnectionNotAllowed", "The connection between these nodes is not allowed")
454   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, MoveTemp(ErrorMessage))
457 Объявляет — const bool bPinASingleLink = bPinAIsSingleComposite || bPinAIsSingleTask || bPinAIsSingleNode;
458 Объявляет — const bool bPinBSingleLink = bPinBIsSingleComposite || bPinBIsSingleTask || bPinBIsSingleNode;
463 Если (PinB->Direction == EGPD_Input && PinB->LinkedTo.Num() > 0)
466   Если (bPinASingleLink)
469     Возвращает FPinConnectionResponse(CONNECT_RESPONSE_BREAK_OTHERS_AB, LOCTEXT("PinConnectReplace", "Replace connection"))
472 Иначе
472   Если (PinA->Direction == EGPD_Input && PinA->LinkedTo.Num() > 0)
475     Если (bPinBSingleLink)
478       Возвращает FPinConnectionResponse(CONNECT_RESPONSE_BREAK_OTHERS_AB, LOCTEXT("PinConnectReplace", "Replace connection"))
487 Если (ConversationEditorCVar::DisallowMultipleRerouteNodeOutputLinksCVar)
489   Если (PinA->GetOwningNode()->IsA(UConversationGraphNode_Knot::StaticClass()) && PinA->Direction == EGPD_Output)
491     Возвращает FPinConnectionResponse(CONNECT_RESPONSE_BREAK_OTHERS_A, LOCTEXT("PinRerouteOutputOverride", "Reroute node limited to 1 output link"))
494   Если (PinB->GetOwningNode()->IsA(UConversationGraphNode_Knot::StaticClass()) && PinB->Direction == EGPD_Output)
496     Возвращает FPinConnectionResponse(CONNECT_RESPONSE_BREAK_OTHERS_B, LOCTEXT("PinRerouteOutputOverride", "Reroute node limited to 1 output link"))
501 Если (bPinASingleLink && PinA->LinkedTo.Num() > 0)
504   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_BREAK_OTHERS_A, LOCTEXT("PinConnectReplace", "Replace connection"))
506 Иначе
506   Если (bPinBSingleLink && PinB->LinkedTo.Num() > 0)
510     Возвращает FPinConnectionResponse(CONNECT_RESPONSE_BREAK_OTHERS_B, LOCTEXT("PinConnectReplace", "Replace connection"))
513 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE, LOCTEXT("PinConnect", "Connect nodes"))
```

<a id="sym-227801"></a>

## UConversationGraphSchema::CanCreateConnection::FNodeVisitorCycleChecker::CheckForLoop

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphSchema.cpp, строка 388 · function

```
bool UConversationGraphSchema::CanCreateConnection::FNodeVisitorCycleChecker::CheckForLoop(UEdGraphNode * StartNode,UEdGraphNode * EndNode)
```

AST · строки 388–392

```
390 Вызывает VisitedNodes.Add(EndNode)
391 Возвращает TraverseInputNodesToRoot(StartNode)
```

<a id="sym-227802"></a>

## UConversationGraphSchema::CanCreateConnection::FNodeVisitorCycleChecker::TraverseInputNodesToRoot

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphSchema.cpp, строка 400 · function

```
bool UConversationGraphSchema::CanCreateConnection::FNodeVisitorCycleChecker::TraverseInputNodesToRoot(UEdGraphNode * Node)
```

AST · строки 400–431

```
402 Вызывает VisitedNodes.Add(Node)
405 Цикл — for (int32 PinIndex = 0; PinIndex < Node->Pins.Num(); ++PinIndex)
407   Объявляет — UEdGraphPin* MyPin = Node->Pins[PinIndex];
409   Если (MyPin->Direction == EGPD_Input)
411     Цикл — for (int32 LinkedPinIndex = 0; LinkedPinIndex < MyPin->LinkedTo.Num(); ++LinkedPinIndex)
413       Объявляет — UEdGraphPin* OtherPin = MyPin->LinkedTo[LinkedPinIndex];
414       Если (OtherPin)
416         Объявляет — UEdGraphNode* OtherNode = OtherPin->GetOwningNode();
417         Если (VisitedNodes.Contains(OtherNode))
419           Возвращает false
421         Иначе
423           Возвращает TraverseInputNodesToRoot(OtherNode)
430 Возвращает true
```

<a id="sym-227803"></a>

## UConversationGraphSchema::CanMergeNodes

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphSchema.cpp, строка 516 · function

```
const FPinConnectionResponse UConversationGraphSchema::CanMergeNodes(const UEdGraphNode * NodeA,const UEdGraphNode * NodeB) const
```

AST · строки 516–534

```
519 Если (NodeA == NodeB)
521   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT("Both are the same node"))
524 Объявляет — const bool bIsSubnode_A = Cast<UConversationGraphNode>(NodeA) && Cast<UConversationGraphNode>(NodeA)->IsSubNode();
525 Объявляет — const bool bIsSubnode_B = Cast<UConversationGraphNode>(NodeB) && Cast<UConversationGraphNode>(NodeB)->IsSubNode();
526 Объявляет — const bool bIsTask_B = NodeB->IsA(UConversationGraphNode_Task::StaticClass());
528 Если (bIsSubnode_A && (bIsSubnode_B || bIsTask_B))
530   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE, TEXT(""))
533 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT(""))
```

<a id="sym-227804"></a>

## UConversationGraphSchema::OnPinConnectionDoubleCicked

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphSchema.cpp, строка 536 · function

```
void UConversationGraphSchema::OnPinConnectionDoubleCicked(UEdGraphPin * PinA,UEdGraphPin * PinB,const FVector2f & GraphPosition) const
```

AST · строки 536–563

```
538 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateRerouteNodeOnWire", "Create Reroute Node"));
541 Объявляет — const FVector2f NodeSpacerSize(42.0f, 24.0f);
542 Объявляет — const FVector2f KnotTopLeft = GraphPosition - (NodeSpacerSize * 0.5f);
545 Объявляет — UEdGraph* OwningGraph = PinA->GetOwningNode()->GetGraph();
547 Если (ensure(OwningGraph))
549   Объявляет — FGraphNodeCreator<UConversationGraphNode_Knot> NodeCreator(*OwningGraph);
550   Объявляет — UConversationGraphNode_Knot* MyNode = NodeCreator.CreateNode();
551   Записывает в MyNode->NodePosX значение KnotTopLeft.X
552   Записывает в MyNode->NodePosY значение KnotTopLeft.Y
554   Вызывает NodeCreator.Finalize()
559   Вызывает PinA->BreakLinkTo(PinB)
560   Вызывает PinA->MakeLinkTo((PinA->Direction == EGPD_Output) ? CastChecked<UConversationGraphNode_Knot>(MyNode)->GetInputPin() : CastChecked<UConversationGraphNode_Knot>(MyNode)->GetOutputPin())
561   Вызывает PinB->MakeLinkTo((PinB->Direction == EGPD_Output) ? CastChecked<UConversationGraphNode_Knot>(MyNode)->GetInputPin() : CastChecked<UConversationGraphNode_Knot>(MyNode)->GetOutputPin())
```

<a id="sym-227805"></a>

## UConversationGraphSchema::GetPinTypeColor

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphSchema.cpp, строка 565 · function

```
FLinearColor UConversationGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

AST · строки 565–568

```
567 Возвращает FColor::White
```

<a id="sym-227806"></a>

## UConversationGraphSchema::CreateConnectionDrawingPolicy

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphSchema.cpp, строка 570 · function

```
class:FConnectionDrawingPolicy * UConversationGraphSchema::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

AST · строки 570–573

```
572 Возвращает new FConversationGraphConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, InZoomFactor, InClippingRect, InDrawElements, InGraphObj)
```

<a id="sym-227807"></a>

## UConversationGraphSchema::IsCacheVisualizationOutOfDate

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphSchema.cpp, строка 575 · function

```
bool UConversationGraphSchema::IsCacheVisualizationOutOfDate(int32 InVisualizationCacheID) const
```

Результат определяет оператор != для левого операнда CurrentCacheRefreshID и правого операнда InVisualizationCacheID.

AST · строки 575–578

```
577 Возвращает CurrentCacheRefreshID != InVisualizationCacheID
```

<a id="sym-227808"></a>

## UConversationGraphSchema::GetCurrentVisualizationCacheID

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphSchema.cpp, строка 580 · function

```
int32 UConversationGraphSchema::GetCurrentVisualizationCacheID() const
```

AST · строки 580–583

```
582 Возвращает CurrentCacheRefreshID
```

<a id="sym-227809"></a>

## UConversationGraphSchema::ForceVisualizationCacheClear

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphSchema.cpp, строка 585 · function

```
void UConversationGraphSchema::ForceVisualizationCacheClear() const
```

AST · строки 585–588

```
587 Операция — ++CurrentCacheRefreshID
```

<a id="sym-227810"></a>

## UConversationGraphTypes::UConversationGraphTypes

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/ConversationGraphTypes.cpp, строка 12 · function

```
UConversationGraphTypes::UConversationGraphTypes(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-227811"></a>

## SConversationPin::SLATE_BEGIN_ARGS

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 62 · function

```
SConversationPin::SLATE_BEGIN_ARGS(SConversationPin)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-227812"></a>

## SConversationPin::SLATE_END_ARGS

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 63 · prototype

```
SConversationPin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-227813"></a>

## SConversationPin::GetPinColor

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 68 · prototype

```
FSlateColor SConversationPin::GetPinColor() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227815)

Комментарий исходника

```
@return The color that we should use to draw this pin
```

<a id="sym-227814"></a>

## SConversationPin::Construct

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 71 · function

```
void SConversationPin::Construct(const FArguments & InArgs,UEdGraphPin * InPin)
```

AST · строки 71–74

```
73 Вызывает SGraphPinAI::Construct(SGraphPinAI::FArguments(), InPin)
```

<a id="sym-227815"></a>

## SConversationPin::GetPinColor

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 76 · function

```
FSlateColor SConversationPin::GetPinColor() const
```

AST · строки 76–85

```
78 Возвращает bIsDiffHighlighted ? ConversationEditorColors::Pin::Diff : IsHovered() ? ConversationEditorColors::Pin::Hover : (GraphPinObj->PinType.PinCategory == UConversationGraphTypes::PinCategory_SingleComposite) ? ConversationEditorColors::Pin::CompositeOnly : (GraphPinObj->PinType.PinCategory == UConversationGraphTypes::PinCategory_SingleTask) ? ConversationEditorColors::Pin::TaskOnly : (GraphPinObj->PinType.PinCategory == UConversationGraphTypes::PinCategory_SingleNode) ? ConversationEditorColors::Pin::SingleNode : ConversationEditorColors::Pin::Default
```

<a id="sym-227816"></a>

## SConversationIndex::DECLARE_DELEGATE_OneParam

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 92 · prototype

```
SConversationIndex::DECLARE_DELEGATE_OneParam(FOnHoverStateChanged,bool)
```

Явное объявление · строки 92–92

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnHoverStateChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-227817"></a>

## SConversationIndex::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 95 · prototype

```
SConversationIndex::DECLARE_DELEGATE_RetVal_OneParam(FSlateColor,FOnGetIndexColor,bool)
```

Явное объявление · строки 95–95

```
Объявляет одноадресный делегат. Аргументы объявления — (FSlateColor,FOnGetIndexColor,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-227818"></a>

## SConversationIndex::SLATE_BEGIN_ARGS

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 97 · function

```
SConversationIndex::SLATE_BEGIN_ARGS(SConversationIndex)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-227819"></a>

## SConversationIndex::SLATE_ATTRIBUTE

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 98 · function

```
SConversationIndex::SLATE_ATTRIBUTE(FText,Text)
```

Границы Ctags · строки 98–139

```
105 Записывает в OnHoverStateChangedEvent значение InArgs._OnHoverStateChanged
106 Записывает в OnGetIndexColorEvent значение InArgs._OnGetIndexColor
108 Объявляет — const FSlateBrush* IndexBrush = FAppStyle::GetBrush(TEXT("BTEditor.Graph.BTNode.Index"));
110 Операция — ChildSlot [ SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ // Add a dummy box here to make sure the widget doesnt get smaller than the brush SNew(SBox) .WidthOverride(IndexBrush->ImageSize.X) .HeightOverride(IndexBrush->ImageSize.Y) ] +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SBorder) .BorderImage(IndexBrush) .BorderBackgroundColor(this, &SConversationIndex::GetColor) .Padding(FMargin(4.0f, 0.0f, 4.0f, 1.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(InArgs._Text) .Font(FAppStyle::GetFontStyle("BTEditor.Graph.BTNode.IndexText")) ] ] ]
```

<a id="sym-227820"></a>

## SConversationIndex::OnMouseEnter

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 141 · function

```
void SConversationIndex::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 141–145

```
143 Вызывает OnHoverStateChangedEvent.ExecuteIfBound(true)
144 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
```

<a id="sym-227821"></a>

## SConversationIndex::OnMouseLeave

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 147 · function

```
void SConversationIndex::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 147–151

```
149 Вызывает OnHoverStateChangedEvent.ExecuteIfBound(false)
150 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
```

<a id="sym-227822"></a>

## SConversationIndex::GetColor

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 154 · function

```
FSlateColor SConversationIndex::GetColor() const
```

AST · строки 154–162

```
156 Если (OnGetIndexColorEvent.IsBound())
158   Возвращает OnGetIndexColorEvent.Execute(IsHovered())
161 Возвращает FSlateColor::UseForeground()
```

<a id="sym-227823"></a>

## SConversationGraphNode::Construct

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 175 · function

```
void SConversationGraphNode::Construct(const FArguments & InArgs,UConversationGraphNode * InNode)
```

AST · строки 175–182

```
177 Записывает в DebuggerStateDuration значение 0.0f
178 Записывает в DebuggerStateCounter значение INDEX_NONE
179 Записывает в bSuppressDebuggerTriggers значение false
181 Вызывает SGraphNodeAI::Construct(SGraphNodeAI::FArguments(), InNode)
```

<a id="sym-227824"></a>

## SConversationGraphNode::AddSubNodeWidget

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 184 · function

```
void SConversationGraphNode::AddSubNodeWidget(TSharedPtr<SGraphNode> NewSubNodeWidget,ESubNodeWidgetLocation Location)
```

AST · строки 184–204

```
186 Если (OwnerGraphPanelPtr.IsValid())
188   Вызывает NewSubNodeWidget->SetOwner(OwnerGraphPanelPtr.Pin().ToSharedRef())
189   Вызывает OwnerGraphPanelPtr.Pin()->AttachGraphEvents(NewSubNodeWidget)
191 Вызывает NewSubNodeWidget->UpdateGraphNode()
194 Объявляет — FSubNodeWidgetStuff& SubNodeAreaInfo = ChildNodeStuff.FindChecked(Location);
196 Операция — SubNodeAreaInfo.ChildNodeBox->AddSlot().AutoHeight() [ NewSubNodeWidget.ToSharedRef() ]
201 Вызывает SubNodeAreaInfo.ChildNodeWidgets.Add(NewSubNodeWidget)
203 Вызывает AddSubNode(NewSubNodeWidget)
```

<a id="sym-227825"></a>

## SConversationGraphNode::GetBorderBackgroundColor

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 206 · function

```
FSlateColor SConversationGraphNode::GetBorderBackgroundColor() const
```

AST · строки 206–231

```
208 Объявляет — UConversationGraphNode* ConversationGraphNode = Cast<UConversationGraphNode>(GraphNode);
209 Объявляет — UConversationGraphNode* ParentConversationGraphNode = ConversationGraphNode ? Cast<UConversationGraphNode>(ConversationGraphNode->ParentNode) : nullptr;
211 Объявляет — const bool bSelectedSubNode = ParentConversationGraphNode && GetOwnerPanel()->SelectionManager.SelectedNodes.Contains(GraphNode);
213 Если (bSelectedSubNode)
215   Возвращает ConversationEditorColors::NodeBorder::Selected
225 Если (!IsNodeReachable())
227   Возвращает ConversationEditorColors::NodeBorder::Disconnected
230 Возвращает ConversationEditorColors::NodeBorder::Inactive
```

<a id="sym-227826"></a>

## SConversationGraphNode::GetBackgroundColor

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 233 · function

```
FSlateColor SConversationGraphNode::GetBackgroundColor() const
```

AST · строки 233–245

```
235 Объявляет — UConversationGraphNode* ConversationNode = CastChecked<UConversationGraphNode>(GraphNode);
237 Объявляет — FLinearColor NodeColor = ConversationNode->GetNodeBodyTintColor();
239 Если (ConversationNode->HasErrors())
241   Записывает в NodeColor значение ConversationEditorColors::NodeBody::Error
244 Возвращает (FlashAlpha > 0.0f) ? FMath::Lerp(NodeColor, FlashColor, FlashAlpha) : NodeColor
```

<a id="sym-227827"></a>

## SConversationGraphNode::UpdateGraphNode

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 247 · function

```
void SConversationGraphNode::UpdateGraphNode()
```

AST · строки 247–579

```
249 Записывает в bDragMarkerVisible значение false
250 Вызывает InputPins.Empty()
251 Вызывает OutputPins.Empty()
254 Вызывает RightNodeBox.Reset()
255 Вызывает LeftNodeBox.Reset()
257 Вызывает SubNodes.Reset()
258 Вызывает OutputPinBox.Reset()
260 Вызывает ChildNodeStuff.Reset()
261 Записывает в ChildNodeStuff.Add(ESubNodeWidgetLocation::Above).ChildNodeBox значение SNew(SVerticalBox)
262 Записывает в ChildNodeStuff.Add(ESubNodeWidgetLocation::Below).ChildNodeBox значение SNew(SVerticalBox)
264 Объявляет — UConversationGraphNode* ConversationNode = Cast<UConversationGraphNode>(GraphNode);
266 Если (ConversationNode)
268   Перебор — for (UAIGraphNode* TestNode : ConversationNode->SubNodes)
270     Если (UConversationGraphNode_Requirement* RequirementNode = Cast<UConversationGraphNode_Requirement>(TestNode))
272       Объявляет — TSharedPtr<SGraphNode> NewNode = FNodeFactory::CreateNodeWidget(RequirementNode);
273       Вызывает AddSubNodeWidget(NewNode, ESubNodeWidgetLocation::Above)
277   Перебор — for (UAIGraphNode* TestNode : ConversationNode->SubNodes)
279     Если (UConversationGraphNode_Choice* ChoiceNode = Cast<UConversationGraphNode_Choice>(TestNode))
281       Объявляет — TSharedPtr<SGraphNode> NewNode = FNodeFactory::CreateNodeWidget(ChoiceNode);
282       Вызывает AddSubNodeWidget(NewNode, ESubNodeWidgetLocation::Above)
286   Перебор — for (UAIGraphNode* TestNode : ConversationNode->SubNodes)
288     Если (UConversationGraphNode_SideEffect* SideEffectNode = Cast<UConversationGraphNode_SideEffect>(TestNode))
290       Объявляет — TSharedPtr<SGraphNode> NewNode = FNodeFactory::CreateNodeWidget(SideEffectNode);
291       Вызывает AddSubNodeWidget(NewNode, ESubNodeWidgetLocation::Below)
296 Объявляет — TSharedPtr<SErrorText> ErrorText;
297 Объявляет — TSharedPtr<STextBlock> DescriptionText;
298 Объявляет — TSharedPtr<SNodeTitle> NodeTitle = SNew(SNodeTitle, GraphNode);
300 Объявляет — TWeakPtr<SNodeTitle> WeakNodeTitle = NodeTitle;
301 Объявляет — auto GetNodeTitlePlaceholderWidth = [WeakNodeTitle]() -> FOptionalSize { TSharedPtr<SNodeTitle> NodeTitlePin = WeakNodeTitle.Pin(); const float DesiredWidth = (NodeTitlePin.IsValid()) ? NodeTitlePin->GetTitleSize().X : 0.0f; return FMath::Max(75.0f, DesiredWidth); };
307 Объявляет — auto GetNodeTitlePlaceholderHeight = [WeakNodeTitle]() -> FOptionalSize { TSharedPtr<SNodeTitle> NodeTitlePin = WeakNodeTitle.Pin(); const float DesiredHeight = (NodeTitlePin.IsValid()) ? NodeTitlePin->GetTitleSize().Y : 0.0f; return FMath::Max(22.0f, DesiredHeight); };
314 Объявляет — const bool bIsEmbeddedNode = ConversationNode && ConversationNode->IsSubNode();
315 Объявляет — const FMargin NodePadding = bIsEmbeddedNode ? FMargin(2.0f) : FMargin(8.0f);
317 Если (bShowExecutionIndexInEditorMode)
319   Записывает в IndexOverlay значение SNew(SConversationIndex) .ToolTipText(this, &SConversationGraphNode::GetIndexTooltipText) .Visibility(this, &SConversationGraphNode::GetIndexVisibility) .Text(this, &SConversationGraphNode::GetIndexText) .OnHoverStateChanged(this, &SConversationGraphNode::OnIndexHoverStateChanged) .OnGetIndexColor(this, &SConversationGraphNode::GetIndexColor)
327 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
328 Объявляет — FPropertyRowGeneratorArgs Args;
329 Записывает в Args.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Hide
330 Записывает в Args.NotifyHook значение this
331 Записывает в PropertyRowGenerator значение PropertyEditorModule.CreatePropertyRowGenerator(Args)
333 Если (UConversationGraphNode* TaskGraphNode = Cast<UConversationGraphNode>(GraphNode))
335   Если (TaskGraphNode->NodeInstance)
337     Вызывает PropertyRowGenerator->SetObjects({ TaskGraphNode->NodeInstance })
341 Вызывает PropertyRowGenerator->OnRowsRefreshed().AddSP(this, &SConversationGraphNode::PropertyRowsRefreshed)
343 Операция — this->GetOrAddSlot( ENodeZone::Center ) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush( "Graph.StateNode.Body" ) ) .Padding(0.0f) .BorderBackgroundColor( this, &SConversationGraphNode::GetBorderBackgroundColor ) .OnMouseButtonDown(this, &SConversationGraphNode::OnMouseDown) [ SNew(SOverlay) // Pins and node details +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SVerticalBox) // INPUT PIN AREA +SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .MinDesiredHeight(NodePadding.Top) [ SAssignNew(LeftNodeBox, SVerticalBox) ] ] // STATE NAME AREA +SVerticalBox::Slot() .Padding(FMargin(NodePadding.Left, 0.0f, NodePadding.Right, 0.0f)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ ChildNodeStuff[ESubNodeWidgetLocation::Above].ChildNodeBox.ToSharedRef() ] +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(NodeBody, SBorder) .BorderImage( FAppStyle::GetBrush("BTEditor.Graph.BTNode.Body") ) .BorderBackgroundColor( this, &SConversationGraphNode::GetBackgroundColor ) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Visibility(EVisibility::SelfHitTestInvisible) [ SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ // POPUP ERROR MESSAGE SAssignNew(ErrorText, SErrorText ) .BackgroundColor( this, &SConversationGraphNode::GetErrorColor ) .ToolTipText( this, &SConversationGraphNode::GetErrorMsgToolTip ) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SLevelOfDetailBranchNode) .UseLowDetailSlot(this, &SConversationGraphNode::UseLowDetailNodeTitles) .LowDetail() [ SNew(SBox) .WidthOverride_Lambda(GetNodeTitlePlaceholderWidth) .HeightOverride_Lambda(GetNodeTitlePlaceholderHeight) ] .HighDetail() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &SConversationGraphNode::GetNameIcon) ] +SHorizontalBox::Slot() .Padding(FMargin(4.0f, 0.0f, 4.0f, 0.0f)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(InlineEditableText, SInlineEditableTextBlock) .Style( FAppStyle::Get(), "Graph.StateNode.NodeTitleInlineEditableText" ) .Text( NodeTitle.Get(), &SNodeTitle::GetHeadTitle ) .OnVerifyTextChanged(this, &SConversationGraphNode::OnVerifyNameTextChanged) .OnTextCommitted(this, &SConversationGraphNode::OnNameTextCommited) .IsReadOnly( this, &SConversationGraphNode::IsNameReadOnly ) .IsSelected(this, &SConversationGraphNode::IsSelectedExclusively) ] +SVerticalBox::Slot() .AutoHeight() [ NodeTitle.ToSharedRef() ] ] ] ] ] +SVerticalBox::Slot() .AutoHeight() [ // TASK REQUIREMENT MESSAGE SNew(STextBlock) .Visibility(this, &SConversationGraphNode::GetTaskRequirementsVisibility) .Text(LOCTEXT("TaskHasRequirements", "[Task Has Requirements]")) ] +SVerticalBox::Slot() .AutoHeight() [ // TASK CHOICES MESSAGE SNew(STextBlock) .Visibility(this, &SConversationGraphNode::GetTaskGeneratesChoicesVisibility) .Text(LOCTEXT("TaskHasDynamicChoices", "[Task Generates Choices]")) ] +SVerticalBox::Slot() .AutoHeight() [ // DESCRIPTION MESSAGE SAssignNew(DescriptionText, STextBlock ) .Visibility(this, &SConversationGraphNode::GetDescriptionVisibility) .Text(this, &SConversationGraphNode::GetDescription) ] +SVerticalBox::Slot() .Expose(PropertyDetailsSlot) .AutoHeight() [ SNullWidget::NullWidget ] ] ] ] +SVerticalBox::Slot() .AutoHeight() [ ChildNodeStuff[ESubNodeWidgetLocation::Below].ChildNodeBox.ToSharedRef() ] ] // OUTPUT PIN AREA +SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .MinDesiredHeight(NodePadding.Bottom) [ SAssignNew(RightNodeBox, SVerticalBox) +SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(20.0f,0.0f) .FillHeight(1.0f) [ SAssignNew(OutputPinBox, SHorizontalBox) ] ] ] ] // Drag marker overlay +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SBorder) .BorderBackgroundColor(ConversationEditorColors::Action::DragMarker) .ColorAndOpacity(ConversationEditorColors::Action::DragMarker) .BorderImage(FAppStyle::GetBrush("BTEditor.Graph.BTNode.Body")) .Visibility(this, &SConversationGraphNode::GetDragOverMarkerVisibility) [ SNew(SBox) .HeightOverride(4) ] ] // Blueprint indicator overlay +SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("BTEditor.Graph.BTNode.Blueprint"))) .Visibility(this, &SConversationGraphNode::GetBlueprintIconVisibility) ] ] ]
549 Объявляет — TSharedPtr<SCommentBubble> CommentBubble;
550 Объявляет — const FSlateColor CommentColor = GetDefault<UGraphEditorSettings>()->DefaultCommentNodeTitleColor;
552 Вызывает SAssignNew( CommentBubble, SCommentBubble ) .GraphNode( GraphNode ) .Text( this, &SGraphNode::GetNodeComment ) .OnTextCommitted( this, &SGraphNode::OnCommentTextCommitted ) .ColorAndOpacity( CommentColor ) .AllowPinning( true ) .EnableTitleBarBubble( true ) .EnableBubbleCtrls( true ) .GraphLOD( this, &SGraphNode::GetCurrentLOD ) .IsGraphNodeHovered( this, &SGraphNode::IsHovered )
563 Операция — GetOrAddSlot( ENodeZone::TopCenter ) .SlotOffset2f( TAttribute<FVector2f>( CommentBubble.Get(), &SCommentBubble::GetOffset2f )) .SlotSize2f( TAttribute<FVector2f>( CommentBubble.Get(), &SCommentBubble::GetSize2f )) .AllowScaling( TAttribute<bool>( CommentBubble.Get(), &SCommentBubble::IsScalingAllowed )) .VAlign( VAlign_Top ) [ CommentBubble.ToSharedRef() ]
572 Записывает в ErrorReporting значение ErrorText
574 Вызывает UpdateErrorInfo()
576 Вызывает PropertyRowsRefreshed()
578 Вызывает CreatePinWidgets()
```

<a id="sym-227828"></a>

## SConversationGraphNode::UpdateGraphNode::__anon330cbaac0202

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 302 · function

```
FOptionalSize SConversationGraphNode::UpdateGraphNode::__anon330cbaac0202()
```

Лямбда AST · строки 302–306

```
301 Захват лямбды — [WeakNodeTitle]
303 Объявляет — TSharedPtr<SNodeTitle> NodeTitlePin = WeakNodeTitle.Pin();
304 Объявляет — const float DesiredWidth = (NodeTitlePin.IsValid()) ? NodeTitlePin->GetTitleSize().X : 0.0f;
305 Возвращает FMath::Max(75.0f, DesiredWidth)
```

<a id="sym-227829"></a>

## SConversationGraphNode::UpdateGraphNode::__anon330cbaac0302

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 308 · function

```
FOptionalSize SConversationGraphNode::UpdateGraphNode::__anon330cbaac0302()
```

Лямбда AST · строки 308–312

```
307 Захват лямбды — [WeakNodeTitle]
309 Объявляет — TSharedPtr<SNodeTitle> NodeTitlePin = WeakNodeTitle.Pin();
310 Объявляет — const float DesiredHeight = (NodeTitlePin.IsValid()) ? NodeTitlePin->GetTitleSize().Y : 0.0f;
311 Возвращает FMath::Max(22.0f, DesiredHeight)
```

<a id="sym-227830"></a>

## SConversationGraphNode::Tick

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 581 · function

```
void SConversationGraphNode::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 581–671

```
583 Вызывает SGraphNode::Tick( AllottedGeometry, InCurrentTime, InDeltaTime )
584 Записывает в CachedPosition значение FVector2D(AllottedGeometry.AbsolutePosition / AllottedGeometry.Scale)
586 Объявляет — UConversationGraphNode* MyNode = Cast<UConversationGraphNode>(GraphNode);
597 Обновляет DebuggerStateDuration операцией += с InDeltaTime
599 Объявляет — UConversationGraphNode* BTGraphNode = Cast<UConversationGraphNode>(GraphNode);
600 Объявляет — float NewFlashAlpha = 0.0f;
601 Вызывает TriggerOffsets.Reset()
603 Ветка препроцессора — #if 0
604   Если (BTGraphNode && FConversationDebugger::IsPlaySessionPaused())
606     Объявляет — const float SearchPathDelay = 0.5f;
607     Объявляет — const float SearchPathBlink = 1.0f;
608     Объявляет — const float SearchPathBlinkFreq = 10.0f;
609     Объявляет — const float SearchPathKeepTime = 2.0f;
610     Объявляет — const float ActiveFlashDuration = 0.2f;
612     Объявляет — const bool bHasResult = BTGraphNode->bDebuggerMarkSearchSucceeded || BTGraphNode->bDebuggerMarkSearchFailed;
613     Объявляет — const bool bHasTriggers = !bSuppressDebuggerTriggers && (BTGraphNode->bDebuggerMarkSearchTrigger || BTGraphNode->bDebuggerMarkSearchFailedTrigger);
614     Если (bHasResult || bHasTriggers)
616       Объявляет — const float FlashStartTime = BTGraphNode->DebuggerSearchPathIndex * SearchPathDelay;
617       Объявляет — const float FlashStopTime = (BTGraphNode->DebuggerSearchPathSize * SearchPathDelay) + SearchPathKeepTime;
619       Объявляет — UConversationGraphNode_Decorator* BTGraph_Decorator = Cast<UConversationGraphNode_Decorator>(GraphNode);
620       Объявляет — UConversationGraphNode_CompositeDecorator* BTGraph_CompDecorator = Cast<UConversationGraphNode_CompositeDecorator>(GraphNode);
622       Записывает в bSuppressDebuggerColor значение (DebuggerStateDuration < FlashStopTime)
623       Если (bSuppressDebuggerColor)
625         Если (bHasResult && (BTGraph_Decorator || BTGraph_CompDecorator))
627           Записывает в NewFlashAlpha значение (DebuggerStateDuration > FlashStartTime + SearchPathBlink) ? 1.0f : (FMath::TruncToInt(DebuggerStateDuration * SearchPathBlinkFreq) % 2) ? 1.0f : 0.0f
633       Записывает в FlashColor значение BTGraphNode->bDebuggerMarkSearchSucceeded ? ConversationEditorColors::Debugger::SearchSucceeded : ConversationEditorColors::Debugger::SearchFailed
637     Иначе
637       Если (BTGraphNode->bDebuggerMarkFlashActive)
639         Записывает в NewFlashAlpha значение (DebuggerStateDuration < ActiveFlashDuration) ? FMath::Square(1.0f - (DebuggerStateDuration / ActiveFlashDuration)) : 0.0f
643         Записывает в FlashColor значение ConversationEditorColors::Debugger::TaskFlash
646     Если (bHasTriggers)
649       Цикл — for (int32 i = 0; i < DecoratorWidgets.Num(); i++)
651         Если (DecoratorWidgets[i].IsValid())
653           Объявляет — SConversationGraphNode* TestSNode = (SConversationGraphNode*)DecoratorWidgets[i].Get();
654           Объявляет — UConversationGraphNode* ChildNode = Cast<UConversationGraphNode>(TestSNode->GraphNode);
655           Если (ChildNode && (ChildNode->bDebuggerMarkSearchFailedTrigger || ChildNode->bDebuggerMarkSearchTrigger))
657             Вызывает TriggerOffsets.Add(FNodeBounds(TestSNode->GetCachedPosition() - CachedPosition, TestSNode->GetDesiredSize()))
663       Если (DecoratorWidgets.Num() == 0)
665         Вызывает TriggerOffsets.Add(FNodeBounds(FVector2D(0,0),GetDesiredSize()))
670 Записывает в FlashAlpha значение NewFlashAlpha
```

<a id="sym-227831"></a>

## SConversationGraphNode::OnMouseButtonDoubleClick

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 673 · function

```
FReply SConversationGraphNode::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат SGraphNode::OnMouseButtonDoubleClick с аргументами InMyGeometry, InMouseEvent . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 673–676

```
675 Возвращает SGraphNode::OnMouseButtonDoubleClick(InMyGeometry, InMouseEvent )
```

<a id="sym-227832"></a>

## SConversationGraphNode::GetPinTooltip

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 678 · function

```
FText SConversationGraphNode::GetPinTooltip(UEdGraphPin * GraphPinObj) const
```

AST · строки 678–695

```
680 Объявляет — FText HoverText = FText::GetEmpty();
682 Вызывает check(GraphPinObj != nullptr)
683 Объявляет — UEdGraphNode* OwningGraphNode = GraphPinObj->GetOwningNode();
684 Если (OwningGraphNode != nullptr)
686   Объявляет — FString HoverStr;
687   Вызывает OwningGraphNode->GetPinHoverText(*GraphPinObj, /*out*/HoverStr)
688   Если (!HoverStr.IsEmpty())
690     Записывает в HoverText значение FText::FromString(HoverStr)
694 Возвращает HoverText
```

<a id="sym-227833"></a>

## SConversationGraphNode::CreatePinWidgets

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 697 · function

```
void SConversationGraphNode::CreatePinWidgets()
```

AST · строки 697–712

```
699 Объявляет — UConversationGraphNode* StateNode = CastChecked<UConversationGraphNode>(GraphNode);
701 Цикл — for (int32 PinIdx = 0; PinIdx < StateNode->Pins.Num(); PinIdx++)
703   Объявляет — UEdGraphPin* MyPin = StateNode->Pins[PinIdx];
704   Если (!MyPin->bHidden)
706     Объявляет — TSharedPtr<SGraphPin> NewPin = SNew(SConversationPin, MyPin) .ToolTipText( this, &SConversationGraphNode::GetPinTooltip, MyPin);
709     Вызывает AddPin(NewPin.ToSharedRef())
```

<a id="sym-227834"></a>

## SConversationGraphNode::AddPin

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 714 · function

```
void SConversationGraphNode::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

AST · строки 714–763

```
716 Вызывает PinToAdd->SetOwner( SharedThis(this) )
718 Объявляет — const UEdGraphPin* PinObj = PinToAdd->GetPinObj();
719 Объявляет — const bool bAdvancedParameter = PinObj && PinObj->bAdvancedView;
720 Если (bAdvancedParameter)
722   Вызывает PinToAdd->SetVisibility( TAttribute<EVisibility>(PinToAdd, &SGraphPin::IsPinVisibleAsAdvanced) )
725 Если (PinToAdd->GetDirection() == EEdGraphPinDirection::EGPD_Input)
727   Операция — LeftNodeBox->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillHeight(1.0f) .Padding(20.0f,0.0f) [ PinToAdd ]
735   Вызывает InputPins.Add(PinToAdd)
737 Иначе
739   Объявляет — const bool bIsSingleTaskPin = PinObj && (PinObj->PinType.PinCategory == UConversationGraphTypes::PinCategory_SingleTask);
740   Если (bIsSingleTaskPin)
742     Операция — OutputPinBox->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillWidth(0.4f) .Padding(0,0,20.0f,0) [ PinToAdd ]
751   Иначе
753     Операция — OutputPinBox->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillWidth(1.0f) [ PinToAdd ]
761   Вызывает OutputPins.Add(PinToAdd)
```

<a id="sym-227835"></a>

## SConversationGraphNode::GetComplexTooltip

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 765 · function

```
TSharedPtr<SToolTip> SConversationGraphNode::GetComplexTooltip()
```

AST · строки 765–821

```
820 Возвращает IDocumentation::Get()->CreateToolTip(TAttribute<FText>(this, &SGraphNode::GetNodeTooltip), NULL, GraphNode->GetDocumentationLink(), GraphNode->GetDocumentationExcerptName())
```

<a id="sym-227836"></a>

## SConversationGraphNode::GetNameIcon

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 823 · function

```
const FSlateBrush * SConversationGraphNode::GetNameIcon() const
```

AST · строки 823–827

```
825 Объявляет — UConversationGraphNode* BTGraphNode = Cast<UConversationGraphNode>(GraphNode);
826 Возвращает BTGraphNode != nullptr ? FAppStyle::GetBrush(BTGraphNode->GetNameIcon()) : FAppStyle::GetBrush(TEXT("BTEditor.Graph.BTNode.Icon"))
```

<a id="sym-227837"></a>

## GetParentNode

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 829 · function

```
UConversationGraphNode * GetParentNode(UEdGraphNode * GraphNode)
```

AST · строки 829–852

```
831 Объявляет — UConversationGraphNode* BTGraphNode = Cast<UConversationGraphNode>(GraphNode);
832 Если (BTGraphNode->ParentNode != nullptr)
834   Записывает в BTGraphNode значение Cast<UConversationGraphNode>(BTGraphNode->ParentNode)
837 Объявляет — UEdGraphPin* MyInputPin = BTGraphNode->GetInputPin();
838 Объявляет — UEdGraphPin* MyParentOutputPin = nullptr;
839 Если (MyInputPin != nullptr && MyInputPin->LinkedTo.Num() > 0)
841   Записывает в MyParentOutputPin значение MyInputPin->LinkedTo[0]
842   Если (MyParentOutputPin != nullptr)
844     Если (MyParentOutputPin->GetOwningNode() != nullptr)
846       Возвращает CastChecked<UConversationGraphNode>(MyParentOutputPin->GetOwningNode())
851 Возвращает nullptr
```

<a id="sym-227838"></a>

## SConversationGraphNode::OnIndexHoverStateChanged

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 854 · function

```
void SConversationGraphNode::OnIndexHoverStateChanged(bool bHovered)
```

AST · строки 854–862

```
855 Пустое тело функции.
```

<a id="sym-227839"></a>

## SConversationGraphNode::GetIndexColor

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 864 · function

```
FSlateColor SConversationGraphNode::GetIndexColor(bool bHovered) const
```

AST · строки 864–873

```
866 Объявляет — UConversationGraphNode* ParentNode = GetParentNode(GraphNode);
867 Объявляет — const bool bHighlightHover = bHovered /*|| (ParentNode && ParentNode->bHighlightChildNodeIndices)*/;
869 Объявляет — static const FName HoveredColor("BTEditor.Graph.BTNode.Index.HoveredColor");
870 Объявляет — static const FName DefaultColor("BTEditor.Graph.BTNode.Index.Color");
872 Возвращает bHighlightHover ? FAppStyle::Get().GetSlateColor(HoveredColor) : FAppStyle::Get().GetSlateColor(DefaultColor)
```

<a id="sym-227840"></a>

## SConversationGraphNode::GetIndexVisibility

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 875 · function

```
EVisibility SConversationGraphNode::GetIndexVisibility() const
```

AST · строки 875–898

```
878 Если (!IsNodeReachable() || GraphNode->IsA(UConversationGraphNode_EntryPoint::StaticClass()))
880   Возвращает EVisibility::Collapsed
883 Объявляет — UConversationGraphNode* StateNode = CastChecked<UConversationGraphNode>(GraphNode);
884 Объявляет — UEdGraphPin* MyInputPin = StateNode->GetInputPin();
885 Объявляет — UEdGraphPin* MyParentOutputPin = NULL;
886 Если (MyInputPin != NULL && MyInputPin->LinkedTo.Num() > 0)
888   Записывает в MyParentOutputPin значение MyInputPin->LinkedTo[0]
892 Вызывает CA_SUPPRESS(6235)
893 Объявляет — const bool bCanShowIndex = (bShowExecutionIndexInEditorMode || GEditor->bIsSimulatingInEditor || GEditor->PlayWorld != NULL) || (MyParentOutputPin && MyParentOutputPin->LinkedTo.Num() > 1);
896 Объявляет — TSharedPtr<SGraphPanel> MyOwnerPanel = GetOwnerPanel();
897 Возвращает (bCanShowIndex && (!MyOwnerPanel.IsValid() || MyOwnerPanel->GetCurrentLOD() > EGraphRenderingLOD::LowDetail)) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-227841"></a>

## SConversationGraphNode::GetIndexText

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 900 · function

```
FText SConversationGraphNode::GetIndexText() const
```

AST · строки 900–936

```
902 Объявляет — UConversationGraphNode* StateNode = CastChecked<UConversationGraphNode>(GraphNode);
903 Объявляет — UEdGraphPin* MyInputPin = StateNode->GetInputPin();
904 Объявляет — UEdGraphPin* MyParentOutputPin = NULL;
905 Если (MyInputPin != NULL && MyInputPin->LinkedTo.Num() > 0)
907   Записывает в MyParentOutputPin значение MyInputPin->LinkedTo[0]
910 Объявляет — int32 Index = 0;
912 Вызывает CA_SUPPRESS(6235)
913 Если (bShowExecutionIndexInEditorMode || GEditor->bIsSimulatingInEditor || GEditor->PlayWorld != nullptr)
918   Записывает в Index значение -1
920 Иначе
923   Если (MyParentOutputPin != NULL)
925     Цикл — for (Index = 0; Index < MyParentOutputPin->LinkedTo.Num(); ++Index)
927       Если (MyParentOutputPin->LinkedTo[Index] == MyInputPin)
929         Выходит из ближайшего цикла или switch — break;
935 Возвращает FText::AsNumber(Index)
```

<a id="sym-227842"></a>

## SConversationGraphNode::GetIndexTooltipText

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 938 · function

```
FText SConversationGraphNode::GetIndexTooltipText() const
```

AST · строки 938–949

```
940 Вызывает CA_SUPPRESS(6235)
941 Если (bShowExecutionIndexInEditorMode || GEditor->bIsSimulatingInEditor || GEditor->PlayWorld != NULL)
943   Возвращает LOCTEXT("ExecutionIndexTooltip", "Execution index: this shows the order in which nodes are executed.")
945 Иначе
947   Возвращает LOCTEXT("ChildIndexTooltip", "Child index: this shows the order in which child nodes are executed.")
```

<a id="sym-227843"></a>

## SConversationGraphNode::GetBlueprintIconVisibility

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 951 · function

```
EVisibility SConversationGraphNode::GetBlueprintIconVisibility() const
```

AST · строки 951–959

```
953 Объявляет — UConversationGraphNode* BTGraphNode = Cast<UConversationGraphNode>(GraphNode);
954 Объявляет — const bool bCanShowIcon = (BTGraphNode != nullptr && BTGraphNode->UsesBlueprint());
957 Объявляет — TSharedPtr<SGraphPanel> MyOwnerPanel = GetOwnerPanel();
958 Возвращает (bCanShowIcon && (!MyOwnerPanel.IsValid() || MyOwnerPanel->GetCurrentLOD() > EGraphRenderingLOD::LowDetail)) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-227844"></a>

## SConversationGraphNode::GetOverlayBrushes

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 961 · function

```
void SConversationGraphNode::GetOverlayBrushes(bool bSelected,const FVector2f & WidgetSize,TArray<FOverlayBrushInfo> & Brushes) const
```

AST · строки 961–1021

```
963 Объявляет — UConversationGraphNode* ConversationGraphNode = CastChecked<UConversationGraphNode>(GraphNode);
```

<a id="sym-227845"></a>

## SConversationGraphNode::GetOverlayWidgets

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 1023 · function

```
TArray<FOverlayWidgetInfo> SConversationGraphNode::GetOverlayWidgets(bool bSelected,const FVector2f & WidgetSize) const
```

AST · строки 1023–1065

```
1025 Объявляет — TArray<FOverlayWidgetInfo> Widgets;
1027 Вызывает check(NodeBody.IsValid())
1029 Объявляет — FVector2f Origin(0.0f, 0.0f);
1032 Перебор — for (const TSharedPtr<SGraphNode>& ChildWidget : ChildNodeStuff.FindChecked(ESubNodeWidgetLocation::Above).ChildNodeWidgets)
1034   Объявляет — TArray<FOverlayWidgetInfo> OverlayWidgets = ChildWidget->GetOverlayWidgets(bSelected, WidgetSize);
1035   Перебор — for(auto& OverlayWidget : OverlayWidgets)
1037     Обновляет OverlayWidget.OverlayOffset.Y операцией += с Origin.Y
1039   Вызывает Widgets.Append(OverlayWidgets)
1040   Обновляет Origin.Y операцией += с ChildWidget->GetDesiredSize().Y
1043 Если (IndexOverlay.IsValid())
1045   Объявляет — FOverlayWidgetInfo Overlay(IndexOverlay);
1046   Записывает в Overlay.OverlayOffset значение FVector2f(WidgetSize.X - (IndexOverlay->GetDesiredSize().X * 0.5f), Origin.Y)
1047   Вызывает Widgets.Add(Overlay)
1050 Обновляет Origin.Y операцией += с NodeBody->GetDesiredSize().Y
1053 Перебор — for (const TSharedPtr<SGraphNode>& ChildWidget : ChildNodeStuff.FindChecked(ESubNodeWidgetLocation::Below).ChildNodeWidgets)
1055   Объявляет — TArray<FOverlayWidgetInfo> OverlayWidgets = ChildWidget->GetOverlayWidgets(bSelected, WidgetSize);
1056   Перебор — for (auto& OverlayWidget : OverlayWidgets)
1058     Обновляет OverlayWidget.OverlayOffset.Y операцией += с Origin.Y
1060   Вызывает Widgets.Append(OverlayWidgets)
1061   Обновляет Origin.Y операцией += с ChildWidget->GetDesiredSize().Y
1064 Возвращает Widgets
```

<a id="sym-227846"></a>

## SConversationGraphNode::GetNodeUnderMouse

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 1067 · function

```
TSharedRef<SGraphNode> SConversationGraphNode::GetNodeUnderMouse(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1067–1071

```
1069 Объявляет — TSharedPtr<SGraphNode> SubNode = GetSubNodeUnderCursor(MyGeometry, MouseEvent);
1070 Возвращает SubNode.IsValid() ? SubNode.ToSharedRef() : StaticCastSharedRef<SGraphNode>(AsShared())
```

<a id="sym-227847"></a>

## SConversationGraphNode::MoveTo

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 1073 · function

```
void SConversationGraphNode::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty)
```

AST · строки 1073–1097

```
1075 Вызывает SGraphNodeAI::MoveTo(NewPosition, NodeFilter, bMarkDirty)
1077 Объявляет — UConversationGraphNode* ConversationGraphNode = CastChecked<UConversationGraphNode>(GraphNode);
1078 Если (!ConversationGraphNode->IsSubNode())
```

<a id="sym-227848"></a>

## SConversationGraphNode::OnDrop

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 1099 · function

```
FReply SConversationGraphNode::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 1099–1109

```
1101 Объявляет — FReply Reply = SGraphNodeAI::OnDrop(MyGeometry, DragDropEvent);
1103 Если (ConversationEditorCVar::SelectWholeNodeOnDropCVar)
1105   Вызывает GetOwnerPanel()->SelectionManager.SelectSingleNode(GraphNode)
1108 Возвращает Reply
```

<a id="sym-227849"></a>

## SConversationGraphNode::IsNodeReachable

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 1111 · function

```
bool SConversationGraphNode::IsNodeReachable() const
```

AST · строки 1111–1119

```
1113 Объявляет — UConversationGraphNode* ConversationGraphNode = CastChecked<UConversationGraphNode>(GraphNode);
1114 Объявляет — UConversationGraphNode* ParentConversationGraphNode = Cast<UConversationGraphNode>(ConversationGraphNode->ParentNode);
1115 Объявляет — UConversationGraphNode* TopLevelGraphNode = ParentConversationGraphNode ? ParentConversationGraphNode : ConversationGraphNode;
1117 Объявляет — UConversationDatabase* ConversationAsset = Cast<UConversationDatabase>(ConversationGraphNode->GetGraph()->GetOuter());
1118 Возвращает ConversationAsset && ConversationAsset->IsNodeReachable(TopLevelGraphNode->NodeGuid)
```

<a id="sym-227850"></a>

## SConversationGraphNode::GetTaskRequirementsVisibility

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 1121 · function

```
EVisibility SConversationGraphNode::GetTaskRequirementsVisibility() const
```

AST · строки 1121–1135

```
1123 Если (UConversationGraphNode_Task* TaskGraphNode = Cast<UConversationGraphNode_Task>(GraphNode))
1125   Если (UConversationTaskNode* TaskNode = Cast<UConversationTaskNode>(TaskGraphNode->NodeInstance))
1127     Если (TaskNode->bHasRequirements)
1129       Возвращает EVisibility::Visible
1134 Возвращает EVisibility::Collapsed
```

<a id="sym-227851"></a>

## SConversationGraphNode::GetTaskGeneratesChoicesVisibility

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 1137 · function

```
EVisibility SConversationGraphNode::GetTaskGeneratesChoicesVisibility() const
```

AST · строки 1137–1151

```
1139 Если (UConversationGraphNode_Task* TaskGraphNode = Cast<UConversationGraphNode_Task>(GraphNode))
1141   Если (UConversationTaskNode* TaskNode = Cast<UConversationTaskNode>(TaskGraphNode->NodeInstance))
1143     Если (TaskNode->bHasDynamicChoices)
1145       Возвращает EVisibility::Visible
1150 Возвращает EVisibility::Collapsed
```

<a id="sym-227852"></a>

## SConversationGraphNode::NotifyPostChange

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 1153 · function

```
void SConversationGraphNode::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,class FEditPropertyChain * PropertyThatChanged)
```

AST · строки 1153–1161

```
1154 Пустое тело функции.
```

<a id="sym-227853"></a>

## SConversationGraphNode::PropertyRowsRefreshed

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.cpp, строка 1163 · function

```
void SConversationGraphNode::PropertyRowsRefreshed()
```

AST · строки 1163–1231

```
1165 Если (UConversationGraphNode* ConvGraphNode = Cast<UConversationGraphNode>(GraphNode))
1167   Если (UConversationNode* ConvNode = Cast<UConversationNode>(ConvGraphNode->NodeInstance))
1169     Если (!ConvNode->ShowPropertyEditors())
1171       Завершает вызов без значения
1176 Объявляет — TSharedPtr<SWidget> TimeWidget = nullptr;
1177 Объявляет — TSharedPtr<SWidget> ValueWidget = nullptr;
1179 Объявляет — TSharedRef<SGridPanel> GridPanel = SNew(SGridPanel) .FillColumn(0, 0.0f) .FillColumn(1, 1.0f);
1184 Объявляет — static const FName NAME_ExposeOnSpawn(TEXT("ExposeOnSpawn"));
1186 Объявляет — int32 GridRow = 0;
1187 Перебор — for (TSharedRef<IDetailTreeNode> RootNode : PropertyRowGenerator->GetRootTreeNodes())
1189   Объявляет — TArray<TSharedRef<IDetailTreeNode>> ChildNodes;
1190   Вызывает RootNode->GetChildren(ChildNodes)
1192   Перебор — for (TSharedRef<IDetailTreeNode> ChildNode : ChildNodes)
1194     Если (ChildNode->GetNodeType() == EDetailNodeType::Category)
1196       Переходит к следующей итерации — continue;
1199     Объявляет — TSharedPtr<IPropertyHandle> ChildNodePH = ChildNode->CreatePropertyHandle();
1201     Если (!ChildNodePH || !ChildNodePH->HasMetaData(NAME_ExposeOnSpawn))
1203       Переходит к следующей итерации — continue;
1209     Объявляет — FNodeWidgets NodeWidgets = ChildNode->CreateNodeWidgets();
1210     Если (NodeWidgets.NameWidget && NodeWidgets.ValueWidget)
1212       Операция — GridPanel->AddSlot(0, GridRow) [ NodeWidgets.NameWidget.ToSharedRef() ]
1217       Операция — GridPanel->AddSlot(1, GridRow) [ NodeWidgets.ValueWidget.ToSharedRef() ]
1222       Операция — GridRow++
1227 Операция — (*PropertyDetailsSlot) [ GridPanel ]
```

<a id="sym-227854"></a>

## SConversationGraphNode::SLATE_BEGIN_ARGS

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 38 · function

```
SConversationGraphNode::SLATE_BEGIN_ARGS(SConversationGraphNode)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-227855"></a>

## SConversationGraphNode::SLATE_END_ARGS

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 39 · prototype

```
SConversationGraphNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-227856"></a>

## SConversationGraphNode::UpdateGraphNode

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 44 · prototype

```
void SConversationGraphNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0228.md#sym-227827)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-227857"></a>

## SConversationGraphNode::CreatePinWidgets

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 45 · prototype

```
void SConversationGraphNode::CreatePinWidgets()
```

[Разбор связанной реализации](symbols-0228.md#sym-227833)

<a id="sym-227858"></a>

## SConversationGraphNode::AddPin

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 46 · prototype

```
void SConversationGraphNode::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

[Разбор связанной реализации](symbols-0228.md#sym-227834)

<a id="sym-227859"></a>

## SConversationGraphNode::GetComplexTooltip

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 47 · prototype

```
TSharedPtr<SToolTip> SConversationGraphNode::GetComplexTooltip()
```

[Разбор связанной реализации](symbols-0228.md#sym-227835)

<a id="sym-227860"></a>

## SConversationGraphNode::GetOverlayBrushes

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 48 · prototype

```
void SConversationGraphNode::GetOverlayBrushes(bool bSelected,const FVector2f & WidgetSize,TArray<FOverlayBrushInfo> & Brushes) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227844)

<a id="sym-227861"></a>

## SConversationGraphNode::GetOverlayWidgets

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 49 · prototype

```
TArray<FOverlayWidgetInfo> SConversationGraphNode::GetOverlayWidgets(bool bSelected,const FVector2f & WidgetSize) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227845)

<a id="sym-227862"></a>

## SConversationGraphNode::GetNodeUnderMouse

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 50 · prototype

```
TSharedRef<SGraphNode> SConversationGraphNode::GetNodeUnderMouse(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0228.md#sym-227846)

<a id="sym-227863"></a>

## SConversationGraphNode::MoveTo

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 51 · prototype

```
void SConversationGraphNode::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-0228.md#sym-227847)

<a id="sym-227864"></a>

## SConversationGraphNode::OnDrop

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 52 · prototype

```
FReply SConversationGraphNode::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0228.md#sym-227848)

<a id="sym-227865"></a>

## SConversationGraphNode::OnMouseButtonDoubleClick

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 56 · prototype

```
FReply SConversationGraphNode::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0228.md#sym-227831)

Комментарий исходника

```
handle double click
```

<a id="sym-227866"></a>

## SConversationGraphNode::Tick

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 65 · prototype

```
void SConversationGraphNode::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0228.md#sym-227830)

Комментарий исходника

```
Ticks this widget.  Override in derived classes, but always call the parent implementation.

@param  AllottedGeometry The space allotted for this widget
@param  InCurrentTime  Current absolute real time
@param  InDeltaTime  Real time passed since last tick
```

<a id="sym-227867"></a>

## SConversationGraphNode::AddSubNodeWidget

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 68 · prototype

```
void SConversationGraphNode::AddSubNodeWidget(TSharedPtr<SGraphNode> NewSubNodeWidget,ESubNodeWidgetLocation Location)
```

[Разбор связанной реализации](symbols-0228.md#sym-227824)

Комментарий исходника

```
adds a sub node widget inside current node
```

<a id="sym-227868"></a>

## SConversationGraphNode::GetCachedPosition

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 70 · function

```
FVector2D SConversationGraphNode::GetCachedPosition() const
```

AST · строки 70–70

```
70 Возвращает CachedPosition
```

<a id="sym-227869"></a>

## SConversationGraphNode::GetBorderBackgroundColor

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 102 · prototype

```
FSlateColor SConversationGraphNode::GetBorderBackgroundColor() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227825)

<a id="sym-227870"></a>

## SConversationGraphNode::GetBackgroundColor

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 103 · prototype

```
FSlateColor SConversationGraphNode::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227826)

<a id="sym-227871"></a>

## SConversationGraphNode::GetNameIcon

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 105 · prototype

```
const FSlateBrush * SConversationGraphNode::GetNameIcon() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227836)

<a id="sym-227872"></a>

## SConversationGraphNode::GetBlueprintIconVisibility

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 106 · prototype

```
EVisibility SConversationGraphNode::GetBlueprintIconVisibility() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227843)

<a id="sym-227873"></a>

## SConversationGraphNode::GetIndexVisibility

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 109 · prototype

```
EVisibility SConversationGraphNode::GetIndexVisibility() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227840)

Комментарий исходника

```
Get the visibility of the index overlay
```

<a id="sym-227874"></a>

## SConversationGraphNode::GetIndexText

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 112 · prototype

```
FText SConversationGraphNode::GetIndexText() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227841)

Комментарий исходника

```
Get the text to display in the index overlay
```

<a id="sym-227875"></a>

## SConversationGraphNode::GetIndexTooltipText

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 115 · prototype

```
FText SConversationGraphNode::GetIndexTooltipText() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227842)

Комментарий исходника

```
Get the tooltip for the index overlay
```

<a id="sym-227876"></a>

## SConversationGraphNode::GetIndexColor

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 118 · prototype

```
FSlateColor SConversationGraphNode::GetIndexColor(bool bHovered) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227839)

Комментарий исходника

```
Get the color to display for the index overlay. This changes on hover state of sibling nodes
```

<a id="sym-227877"></a>

## SConversationGraphNode::OnIndexHoverStateChanged

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 121 · prototype

```
void SConversationGraphNode::OnIndexHoverStateChanged(bool bHovered)
```

[Разбор связанной реализации](symbols-0228.md#sym-227838)

Комментарий исходника

```
Handle hover state changing for the index widget - we use this to highlight sibling nodes
```

<a id="sym-227878"></a>

## SConversationGraphNode::GetPinTooltip

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 123 · prototype

```
FText SConversationGraphNode::GetPinTooltip(UEdGraphPin * GraphPinObj) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227832)

<a id="sym-227879"></a>

## SConversationGraphNode::IsNodeReachable

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 125 · prototype

```
bool SConversationGraphNode::IsNodeReachable() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227849)

<a id="sym-227880"></a>

## SConversationGraphNode::GetTaskRequirementsVisibility

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 127 · prototype

```
EVisibility SConversationGraphNode::GetTaskRequirementsVisibility() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227850)

<a id="sym-227881"></a>

## SConversationGraphNode::GetTaskGeneratesChoicesVisibility

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 128 · prototype

```
EVisibility SConversationGraphNode::GetTaskGeneratesChoicesVisibility() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227851)

<a id="sym-227882"></a>

## SConversationGraphNode::PropertyRowsRefreshed

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 130 · prototype

```
void SConversationGraphNode::PropertyRowsRefreshed()
```

[Разбор связанной реализации](symbols-0228.md#sym-227853)

<a id="sym-227883"></a>

## SConversationGraphNode::NotifyPostChange

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Private/SConversationGraphNode.h, строка 132 · prototype

```
void SConversationGraphNode::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,class FEditPropertyChain * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0228.md#sym-227852)

<a id="sym-227884"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/CommonConversationGraphModule.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCommonConversationGraph,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-227885"></a>

## FCommonConversationGraphModule::StartupModule

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/CommonConversationGraphModule.h, строка 19 · prototype

```
void FCommonConversationGraphModule::StartupModule()
```

[Разбор связанной реализации](symbols-0228.md#sym-227703)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-227886"></a>

## FCommonConversationGraphModule::ShutdownModule

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/CommonConversationGraphModule.h, строка 20 · prototype

```
void FCommonConversationGraphModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0228.md#sym-227704)

<a id="sym-227887"></a>

## FCommonConversationGraphModule::HandlePreSavePackage

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/CommonConversationGraphModule.h, строка 23 · prototype

```
void FCommonConversationGraphModule::HandlePreSavePackage(UPackage * Package,FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0228.md#sym-227705)

<a id="sym-227888"></a>

## FCommonConversationGraphModule::HandleBeginPIE

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/CommonConversationGraphModule.h, строка 24 · prototype

```
void FCommonConversationGraphModule::HandleBeginPIE(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0228.md#sym-227706)

<a id="sym-227889"></a>

## FConversationCompiler::GetNumGraphs

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationCompiler.h, строка 21 · prototype

```
UE_API int32 FConversationCompiler::GetNumGraphs(UConversationDatabase * ConversationAsset)
```

[Разбор связанной реализации](symbols-0228.md#sym-227718)

<a id="sym-227890"></a>

## FConversationCompiler::GetGraphFromBank

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationCompiler.h, строка 22 · prototype

```
UE_API UConversationGraph * FConversationCompiler::GetGraphFromBank(UConversationDatabase * ConversationAsset,int32 Index)
```

[Разбор связанной реализации](symbols-0228.md#sym-227719)

<a id="sym-227891"></a>

## FConversationCompiler::RebuildBank

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationCompiler.h, строка 23 · prototype

```
UE_API void FConversationCompiler::RebuildBank(UConversationDatabase * ConversationAsset)
```

[Разбор связанной реализации](symbols-0228.md#sym-227720)

<a id="sym-227892"></a>

## FConversationCompiler::AddNewGraph

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationCompiler.h, строка 24 · prototype

```
UE_API UConversationGraph * FConversationCompiler::AddNewGraph(UConversationDatabase * ConversationAsset,const FString & DesiredName)
```

[Разбор связанной реализации](symbols-0228.md#sym-227717)

<a id="sym-227893"></a>

## FConversationCompiler::GetCompilerVersion

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationCompiler.h, строка 26 · prototype

```
UE_API int32 FConversationCompiler::GetCompilerVersion()
```

[Разбор связанной реализации](symbols-0228.md#sym-227715)

<a id="sym-227894"></a>

## FConversationCompiler::ScanAndRecompileOutOfDateCompiledConversations

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationCompiler.h, строка 28 · prototype

```
UE_API void FConversationCompiler::ScanAndRecompileOutOfDateCompiledConversations()
```

[Разбор связанной реализации](symbols-0228.md#sym-227725)

<a id="sym-227895"></a>

## FConversationCompiler::FConversationCompiler

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationCompiler.h, строка 31 · function

```
FConversationCompiler::FConversationCompiler()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-227896"></a>

## FConversationCompiler::CreateNewGraph

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationCompiler.h, строка 34 · prototype

```
UE_API UConversationGraph * FConversationCompiler::CreateNewGraph(UConversationDatabase * ConversationAsset,FName GraphName)
```

[Разбор связанной реализации](symbols-0228.md#sym-227716)

Комментарий исходника

```
Creates a new graph but does not add it
```

<a id="sym-227897"></a>

## FConversationCompiler::ForeachConnectedOutgoingConversationNode

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationCompiler.h, строка 37 · prototype

```
UE_API void FConversationCompiler::ForeachConnectedOutgoingConversationNode(UEdGraphPin * Pin,TFunctionRef<void (UConversationGraphNode *)> Predicate)
```

[Разбор связанной реализации](symbols-0228.md#sym-227723)

Комментарий исходника

```
Skips over knots.
```

<a id="sym-227898"></a>

## FConversationCompiler::ForeachConnectedOutgoingConversationNodeSorted

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationCompiler.h, строка 54 · prototype

```
UE_API void FConversationCompiler::ForeachConnectedOutgoingConversationNodeSorted(UEdGraphPin * Pin,TFunctionRef<void (UConversationGraphNode *)> Predicate)
```

[Разбор связанной реализации](symbols-0228.md#sym-227724)

Комментарий исходника

```
Functions similarly to ForeachConnectedOutgoingConversationNode but visits nodes based on their left to right order

Knots are visited in depth-first order such that a graph like the following results in the order A B C D

           *
          /|\
         / | \
        *  C  D
       / \
      /   \
     /     \
    /       \
   A         B
```

<a id="sym-227899"></a>

## UConversationGraph::UpdateAsset

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraph.h, строка 19 · prototype

```
UE_API void UConversationGraph::UpdateAsset(int32 UpdateFlags)
```

[Разбор связанной реализации](symbols-0228.md#sym-227727)

Комментарий исходника

```
UAIGraph interface
```

<a id="sym-227900"></a>

## FConversationGraphConnectionDrawingPolicy::FConversationGraphConnectionDrawingPolicy

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphConnectionDrawingPolicy.h, строка 17 · prototype

```
FConversationGraphConnectionDrawingPolicy::FConversationGraphConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

[Разбор связанной реализации](symbols-0228.md#sym-227728)

<a id="sym-227901"></a>

## FConversationGraphConnectionDrawingPolicy::DetermineWiringStyle

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphConnectionDrawingPolicy.h, строка 20 · prototype

```
void FConversationGraphConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-0228.md#sym-227729)

Комментарий исходника

```
FConnectionDrawingPolicy interface
```

<a id="sym-227902"></a>

## FConversationGraphConnectionDrawingPolicy::Draw

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphConnectionDrawingPolicy.h, строка 21 · prototype

```
void FConversationGraphConnectionDrawingPolicy::Draw(TMap<TSharedRef<SWidget>,FArrangedWidget> & PinGeometries,FArrangedChildren & ArrangedNodes)
```

[Разбор связанной реализации](symbols-0228.md#sym-227730)

<a id="sym-227903"></a>

## FConversationGraphConnectionDrawingPolicy::DrawSplineWithArrow

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphConnectionDrawingPolicy.h, строка 22 · prototype

```
void FConversationGraphConnectionDrawingPolicy::DrawSplineWithArrow(const FGeometry & StartGeom,const FGeometry & EndGeom,const FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-0228.md#sym-227734)

<a id="sym-227904"></a>

## FConversationGraphConnectionDrawingPolicy::DrawSplineWithArrow

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphConnectionDrawingPolicy.h, строка 23 · prototype

```
void FConversationGraphConnectionDrawingPolicy::DrawSplineWithArrow(const FVector2f & StartPoint,const FVector2f & EndPoint,const FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-0228.md#sym-227732)

<a id="sym-227905"></a>

## FConversationGraphConnectionDrawingPolicy::DrawPreviewConnector

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphConnectionDrawingPolicy.h, строка 24 · prototype

```
void FConversationGraphConnectionDrawingPolicy::DrawPreviewConnector(const FGeometry & PinGeometry,const FVector2f & StartPoint,const FVector2f & EndPoint,UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0228.md#sym-227731)

<a id="sym-227906"></a>

## FConversationGraphConnectionDrawingPolicy::ComputeSplineTangent

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphConnectionDrawingPolicy.h, строка 25 · prototype

```
FVector2f FConversationGraphConnectionDrawingPolicy::ComputeSplineTangent(const FVector2f & Start,const FVector2f & End) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227735)

<a id="sym-227907"></a>

## FConversationGraphConnectionDrawingPolicy::Internal_DrawLineWithArrow

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphConnectionDrawingPolicy.h, строка 29 · prototype

```
void FConversationGraphConnectionDrawingPolicy::Internal_DrawLineWithArrow(const FVector2f & StartAnchorPoint,const FVector2f & EndAnchorPoint,const FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-0228.md#sym-227733)

<a id="sym-227908"></a>

## UConversationGraphNode::CanCreateUnderSpecifiedSchema

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode.h, строка 22 · prototype

```
UE_API bool UConversationGraphNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * DesiredSchema) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227737)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-227909"></a>

## UConversationGraphNode::FindDiffs

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode.h, строка 23 · prototype

```
UE_API void UConversationGraphNode::FindDiffs(UEdGraphNode * OtherNode,FDiffResults & Results)
```

[Разбор связанной реализации](symbols-0228.md#sym-227738)

<a id="sym-227910"></a>

## UConversationGraphNode::GetNodeTitle

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode.h, строка 24 · prototype

```
UE_API FText UConversationGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227743)

<a id="sym-227911"></a>

## UConversationGraphNode::GetNodeBodyTintColor

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode.h, строка 25 · prototype

```
UE_API FLinearColor UConversationGraphNode::GetNodeBodyTintColor() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227744)

<a id="sym-227912"></a>

## UConversationGraphNode::GetJumpTargetForDoubleClick

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode.h, строка 26 · prototype

```
UE_API UObject * UConversationGraphNode::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227745)

<a id="sym-227913"></a>

## UConversationGraphNode::CanJumpToDefinition

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode.h, строка 27 · prototype

```
UE_API bool UConversationGraphNode::CanJumpToDefinition() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227746)

<a id="sym-227914"></a>

## UConversationGraphNode::JumpToDefinition

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode.h, строка 28 · prototype

```
UE_API void UConversationGraphNode::JumpToDefinition() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227747)

<a id="sym-227915"></a>

## UConversationGraphNode::CreateVisualWidget

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode.h, строка 29 · prototype

```
UE_API TSharedPtr<SGraphNode> UConversationGraphNode::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0228.md#sym-227749)

<a id="sym-227916"></a>

## UConversationGraphNode::GetDescription

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode.h, строка 32 · prototype

```
UE_API FText UConversationGraphNode::GetDescription() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227742)

<a id="sym-227917"></a>

## UConversationGraphNode::CanPlaceBreakpoints

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode.h, строка 35 · function

```
bool UConversationGraphNode::CanPlaceBreakpoints() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-227918"></a>

## UConversationGraphNode::GetNameIcon

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode.h, строка 38 · prototype

```
UE_API FName UConversationGraphNode::GetNameIcon() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227739)

Комментарий исходника

```
gets icon resource name for title bar
```

<a id="sym-227919"></a>

## UConversationGraphNode::IsOutBoundConnectionAllowed

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode.h, строка 40 · prototype

```
UE_API bool UConversationGraphNode::IsOutBoundConnectionAllowed(const UConversationGraphNode * OtherNode,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227740)

<a id="sym-227920"></a>

## UConversationGraphNode::IsOutBoundConnectionAllowed

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode.h, строка 41 · prototype

```
UE_API bool UConversationGraphNode::IsOutBoundConnectionAllowed(const UConversationGraphNode_Knot * KnotNode,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227741)

<a id="sym-227921"></a>

## UConversationGraphNode::GetRuntimeNode

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode.h, строка 44 · function

```
T * UConversationGraphNode::GetRuntimeNode() const
```

AST · строки 44–47

```
46 Возвращает Cast<T>(NodeInstance)
```

<a id="sym-227922"></a>

## UConversationGraphNode::RequestRebuildConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode.h, строка 50 · prototype

```
UE_API void UConversationGraphNode::RequestRebuildConversation()
```

[Разбор связанной реализации](symbols-0228.md#sym-227748)

<a id="sym-227923"></a>

## UConversationGraphNode_Choice::AllocateDefaultPins

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Choice.h, строка 15 · prototype

```
UE_API void UConversationGraphNode_Choice::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0228.md#sym-227751)

<a id="sym-227924"></a>

## UConversationGraphNode_Choice::GetNodeBodyTintColor

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Choice.h, строка 16 · prototype

```
UE_API FLinearColor UConversationGraphNode_Choice::GetNodeBodyTintColor() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227752)

<a id="sym-227925"></a>

## UConversationGraphNode_Choice::GetNodeTitle

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Choice.h, строка 17 · prototype

```
UE_API FText UConversationGraphNode_Choice::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227753)

<a id="sym-227926"></a>

## UConversationGraphNode_EntryPoint::AllocateDefaultPins

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_EntryPoint.h, строка 16 · prototype

```
UE_API void UConversationGraphNode_EntryPoint::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0228.md#sym-227755)

<a id="sym-227927"></a>

## UConversationGraphNode_EntryPoint::GetNameIcon

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_EntryPoint.h, строка 17 · prototype

```
UE_API FName UConversationGraphNode_EntryPoint::GetNameIcon() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227756)

<a id="sym-227928"></a>

## UConversationGraphNode_Knot::AllocateDefaultPins

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Knot.h, строка 18 · prototype

```
void UConversationGraphNode_Knot::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0228.md#sym-227758)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-227929"></a>

## UConversationGraphNode_Knot::GetTooltipText

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Knot.h, строка 19 · prototype

```
FText UConversationGraphNode_Knot::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227759)

<a id="sym-227930"></a>

## UConversationGraphNode_Knot::GetNodeTitle

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Knot.h, строка 20 · prototype

```
FText UConversationGraphNode_Knot::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227760)

<a id="sym-227931"></a>

## UConversationGraphNode_Knot::ShouldOverridePinNames

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Knot.h, строка 21 · prototype

```
bool UConversationGraphNode_Knot::ShouldOverridePinNames() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227761)

<a id="sym-227932"></a>

## UConversationGraphNode_Knot::GetPinNameOverride

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Knot.h, строка 22 · prototype

```
FText UConversationGraphNode_Knot::GetPinNameOverride(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227762)

<a id="sym-227933"></a>

## UConversationGraphNode_Knot::OnRenameNode

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Knot.h, строка 23 · prototype

```
void UConversationGraphNode_Knot::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-0228.md#sym-227763)

<a id="sym-227934"></a>

## UConversationGraphNode_Knot::MakeNameValidator

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Knot.h, строка 24 · prototype

```
TSharedPtr<class INameValidatorInterface> UConversationGraphNode_Knot::MakeNameValidator() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227765)

<a id="sym-227935"></a>

## UConversationGraphNode_Knot::CanSplitPin

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Knot.h, строка 25 · prototype

```
bool UConversationGraphNode_Knot::CanSplitPin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227764)

<a id="sym-227936"></a>

## UConversationGraphNode_Knot::IsCompilerRelevant

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Knot.h, строка 26 · function

```
bool UConversationGraphNode_Knot::IsCompilerRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-227937"></a>

## UConversationGraphNode_Knot::GetPassThroughPin

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Knot.h, строка 27 · prototype

```
UEdGraphPin * UConversationGraphNode_Knot::GetPassThroughPin(const UEdGraphPin * FromPin) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227766)

<a id="sym-227938"></a>

## UConversationGraphNode_Knot::CreateVisualWidget

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Knot.h, строка 28 · prototype

```
TSharedPtr<SGraphNode> UConversationGraphNode_Knot::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0228.md#sym-227767)

<a id="sym-227939"></a>

## UConversationGraphNode_Knot::ShouldDrawNodeAsControlPointOnly

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Knot.h, строка 29 · function

```
bool UConversationGraphNode_Knot::ShouldDrawNodeAsControlPointOnly(int32 & OutInputPinIndex,int32 & OutOutputPinIndex) const
```

AST · строки 29–29

```
29 Записывает в OutInputPinIndex значение 0
29 Записывает в OutOutputPinIndex значение 1
29 Возвращает true
```

<a id="sym-227940"></a>

## UConversationGraphNode_Knot::GetInputPin

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Knot.h, строка 32 · function

```
UEdGraphPin * UConversationGraphNode_Knot::GetInputPin() const
```

Возвращает результат индексирования Pins значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Pins.

AST · строки 32–35

```
34 Возвращает Pins[0]
```

<a id="sym-227941"></a>

## UConversationGraphNode_Knot::GetOutputPin

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Knot.h, строка 37 · function

```
UEdGraphPin * UConversationGraphNode_Knot::GetOutputPin() const
```

Возвращает результат индексирования Pins значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа Pins.

AST · строки 37–40

```
39 Возвращает Pins[1]
```

<a id="sym-227942"></a>

## UConversationGraphNode_Knot::GatherAllInBoundGraphNodes

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Knot.h, строка 42 · prototype

```
void UConversationGraphNode_Knot::GatherAllInBoundGraphNodes(TArray<UConversationGraphNode * > & OutGraphNodes) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227768)

<a id="sym-227943"></a>

## UConversationGraphNode_Knot::GatherAllOutBoundGraphNodes

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Knot.h, строка 43 · prototype

```
void UConversationGraphNode_Knot::GatherAllOutBoundGraphNodes(TArray<UConversationGraphNode * > & OutGraphNodes) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227769)

<a id="sym-227944"></a>

## UConversationGraphNode_Knot::IsOutBoundConnectionAllowed

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Knot.h, строка 45 · prototype

```
bool UConversationGraphNode_Knot::IsOutBoundConnectionAllowed(const UConversationGraphNode * OtherNode,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227770)

<a id="sym-227945"></a>

## UConversationGraphNode_Knot::IsOutBoundConnectionAllowed

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Knot.h, строка 46 · prototype

```
bool UConversationGraphNode_Knot::IsOutBoundConnectionAllowed(const UConversationGraphNode_Knot * OtherKnotNode,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227771)

<a id="sym-227946"></a>

## UConversationGraphNode_Knot::GatherAllInBoundGraphNodes_Internal

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Knot.h, строка 49 · prototype

```
void UConversationGraphNode_Knot::GatherAllInBoundGraphNodes_Internal(TArray<UConversationGraphNode * > & OutGraphNodes,TArray<const UConversationGraphNode_Knot * > & VisitedKnots) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227772)

<a id="sym-227947"></a>

## UConversationGraphNode_Knot::GatherAllOutBoundGraphNodes_Internal

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Knot.h, строка 50 · prototype

```
void UConversationGraphNode_Knot::GatherAllOutBoundGraphNodes_Internal(TArray<UConversationGraphNode * > & OutGraphNodes,TArray<const UConversationGraphNode_Knot * > & VisitedKnots) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227773)

<a id="sym-227948"></a>

## UConversationGraphNode_Requirement::AllocateDefaultPins

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Requirement.h, строка 15 · prototype

```
UE_API void UConversationGraphNode_Requirement::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0228.md#sym-227775)

<a id="sym-227949"></a>

## UConversationGraphNode_Requirement::GetNodeBodyTintColor

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Requirement.h, строка 16 · prototype

```
UE_API FLinearColor UConversationGraphNode_Requirement::GetNodeBodyTintColor() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227776)

<a id="sym-227950"></a>

## UConversationGraphNode_SideEffect::AllocateDefaultPins

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_SideEffect.h, строка 15 · prototype

```
UE_API void UConversationGraphNode_SideEffect::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0228.md#sym-227778)

<a id="sym-227951"></a>

## UConversationGraphNode_SideEffect::GetNodeBodyTintColor

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_SideEffect.h, строка 16 · prototype

```
UE_API FLinearColor UConversationGraphNode_SideEffect::GetNodeBodyTintColor() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227779)

<a id="sym-227952"></a>

## UConversationGraphNode_Task::AllocateDefaultPins

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Task.h, строка 23 · prototype

```
UE_API void UConversationGraphNode_Task::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0228.md#sym-227781)

<a id="sym-227953"></a>

## UConversationGraphNode_Task::GetNodeTitle

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Task.h, строка 24 · prototype

```
UE_API FText UConversationGraphNode_Task::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227782)

<a id="sym-227954"></a>

## UConversationGraphNode_Task::GetNodeBodyTintColor

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Task.h, строка 25 · prototype

```
UE_API FLinearColor UConversationGraphNode_Task::GetNodeBodyTintColor() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227783)

<a id="sym-227955"></a>

## UConversationGraphNode_Task::GetNodeContextMenuActions

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Task.h, строка 28 · prototype

```
UE_API void UConversationGraphNode_Task::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227784)

Комментарий исходника

```
Gets a list of actions that can be done to this particular node
```

<a id="sym-227956"></a>

## UConversationGraphNode_Task::ApplyAddRequirementMenu

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Task.h, строка 29 · prototype

```
UE_API void UConversationGraphNode_Task::ApplyAddRequirementMenu(FMenuBuilder & MenuBuilder,UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-0228.md#sym-227788)

<a id="sym-227957"></a>

## UConversationGraphNode_Task::CanPlaceBreakpoints

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphNode_Task.h, строка 31 · function

```
bool UConversationGraphNode_Task::CanPlaceBreakpoints() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-227958"></a>

## FConversationGraphSchemaAction_AutoArrange::GENERATED_USTRUCT_BODY

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphSchema.h, строка 27 · prototype

```
FConversationGraphSchemaAction_AutoArrange::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-227959"></a>

## FConversationGraphSchemaAction_AutoArrange::FConversationGraphSchemaAction_AutoArrange

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphSchema.h, строка 29 · function

```
FConversationGraphSchemaAction_AutoArrange::FConversationGraphSchemaAction_AutoArrange()
```

AST · строки 29–30

```
30 Инициализирует — : FEdGraphSchemaAction()
30 Пустое тело функции.
```

<a id="sym-227960"></a>

## FConversationGraphSchemaAction_AutoArrange::FConversationGraphSchemaAction_AutoArrange

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphSchema.h, строка 32 · function

```
FConversationGraphSchemaAction_AutoArrange::FConversationGraphSchemaAction_AutoArrange(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 32–34

```
33 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping)
34 Пустое тело функции.
```

<a id="sym-227961"></a>

## FConversationGraphSchemaAction_AutoArrange::PerformAction

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphSchema.h, строка 38 · prototype

```
UEdGraphNode * FConversationGraphSchemaAction_AutoArrange::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0228.md#sym-227791)

<a id="sym-227962"></a>

## UConversationGraphSchema::CreateDefaultNodesForGraph

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphSchema.h, строка 52 · prototype

```
UE_API void UConversationGraphSchema::CreateDefaultNodesForGraph(UEdGraph & Graph) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227793)

Комментарий исходника

```
~ Begin EdGraphSchema Interface
```

<a id="sym-227963"></a>

## UConversationGraphSchema::GetGraphContextActions

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphSchema.h, строка 53 · prototype

```
UE_API void UConversationGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227798)

<a id="sym-227964"></a>

## UConversationGraphSchema::GetContextMenuActions

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphSchema.h, строка 54 · prototype

```
UE_API void UConversationGraphSchema::GetContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227799)

<a id="sym-227965"></a>

## UConversationGraphSchema::CanCreateConnection

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphSchema.h, строка 55 · prototype

```
UE_API const FPinConnectionResponse UConversationGraphSchema::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227800)

<a id="sym-227966"></a>

## UConversationGraphSchema::CanMergeNodes

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphSchema.h, строка 56 · prototype

```
UE_API const FPinConnectionResponse UConversationGraphSchema::CanMergeNodes(const UEdGraphNode * A,const UEdGraphNode * B) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227803)

<a id="sym-227967"></a>

## UConversationGraphSchema::OnPinConnectionDoubleCicked

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphSchema.h, строка 57 · prototype

```
UE_API void UConversationGraphSchema::OnPinConnectionDoubleCicked(UEdGraphPin * PinA,UEdGraphPin * PinB,const FVector2f & GraphPosition) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227804)

<a id="sym-227968"></a>

## UConversationGraphSchema::GetPinTypeColor

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphSchema.h, строка 58 · prototype

```
UE_API FLinearColor UConversationGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227805)

<a id="sym-227969"></a>

## UConversationGraphSchema::CreateConnectionDrawingPolicy

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphSchema.h, строка 59 · prototype

```
UE_API class FConnectionDrawingPolicy * UConversationGraphSchema::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227806)

<a id="sym-227970"></a>

## UConversationGraphSchema::IsCacheVisualizationOutOfDate

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphSchema.h, строка 60 · prototype

```
UE_API bool UConversationGraphSchema::IsCacheVisualizationOutOfDate(int32 InVisualizationCacheID) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227807)

<a id="sym-227971"></a>

## UConversationGraphSchema::GetCurrentVisualizationCacheID

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphSchema.h, строка 61 · prototype

```
UE_API int32 UConversationGraphSchema::GetCurrentVisualizationCacheID() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227808)

<a id="sym-227972"></a>

## UConversationGraphSchema::ForceVisualizationCacheClear

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphSchema.h, строка 62 · prototype

```
UE_API void UConversationGraphSchema::ForceVisualizationCacheClear() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227809)

<a id="sym-227973"></a>

## UConversationGraphSchema::GetGraphNodeContextActions

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphSchema.h, строка 65 · prototype

```
UE_API void UConversationGraphSchema::GetGraphNodeContextActions(FGraphContextMenuBuilder & ContextMenuBuilder,int32 SubNodeFlags) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227794)

<a id="sym-227974"></a>

## UConversationGraphSchema::HasSubNodeClasses

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphSchema.h, строка 66 · prototype

```
UE_API bool UConversationGraphSchema::HasSubNodeClasses(int32 SubNodeFlags) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227795)

<a id="sym-227975"></a>

## UConversationGraphSchema::GetSubNodeClasses

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphSchema.h, строка 67 · prototype

```
UE_API void UConversationGraphSchema::GetSubNodeClasses(int32 SubNodeFlags,TArray<FGraphNodeClassData> & ClassData,UClass * & GraphNodeClass) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227796)

<a id="sym-227976"></a>

## UConversationGraphSchema::AddConversationNodeOptions

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphSchema.h, строка 70 · prototype

```
UE_API void UConversationGraphSchema::AddConversationNodeOptions(const FString & CategoryName,FGraphContextMenuBuilder & ContextMenuBuilder,TSubclassOf<UConversationNode> RuntimeNodeType,TSubclassOf<UConversationGraphNode> EditorNodeType) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227797)

<a id="sym-227977"></a>

## FCompareNodeXLocation::operator ()

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphTypes.h, строка 12 · function

```
bool FCompareNodeXLocation::operator ()(const UEdGraphPin & A,const UEdGraphPin & B) const
```

AST · строки 12–23

```
14 Объявляет — const UEdGraphNode* NodeA = A.GetOwningNode();
15 Объявляет — const UEdGraphNode* NodeB = B.GetOwningNode();
17 Если (NodeA->NodePosX == NodeB->NodePosX)
19   Возвращает NodeA->NodePosY < NodeB->NodePosY
22 Возвращает NodeA->NodePosX < NodeB->NodePosX
```

<a id="sym-227978"></a>

## FNodeBounds::FNodeBounds

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/Public/ConversationGraphTypes.h, строка 38 · function

```
FNodeBounds::FNodeBounds(FVector2D InPos,FVector2D InSize)
```

AST · строки 38–42

```
40 Записывает в Position значение InPos
41 Записывает в Size значение InSize
```

<a id="sym-227979"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/CommonConversationRuntimeModule.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogCommonConversationRuntime)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-227980"></a>

## FCommonConversationRuntimeModule::StartupModule

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/CommonConversationRuntimeModule.cpp, строка 14 · function

```
void FCommonConversationRuntimeModule::StartupModule()
```

AST · строки 14–25

```
16 Объявляет — TSharedPtr<IPlugin> ThisPlugin = IPluginManager::Get().FindPlugin(TEXT("CommonConversation"));
17 Вызывает check(ThisPlugin.IsValid())
19 Вызывает UGameplayTagsManager::Get().AddTagIniSearchPath(ThisPlugin->GetBaseDir() / TEXT("Config") / TEXT("Tags"))
22 Объявляет — TArray<FCoreRedirect> Redirects;
23 Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Package, TEXT("/Script/CommonDialogueRuntime"), TEXT("/Script/CommonConversationRuntime"))
24 Вызывает FCoreRedirects::AddRedirectList(Redirects, TEXT("CommonConversationRuntime"))
```

<a id="sym-227981"></a>

## FCommonConversationRuntimeModule::ShutdownModule

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/CommonConversationRuntimeModule.cpp, строка 27 · function

```
void FCommonConversationRuntimeModule::ShutdownModule()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-227982"></a>

## UConversationChoiceNode::GenerateChoice

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationChoiceNode.cpp, строка 8 · function

```
bool UConversationChoiceNode::GenerateChoice(const FConversationContext & Context,FClientConversationOptionEntry & ChoiceEntry) const
```

AST · строки 8–12

```
10 Вызывает FillChoice(Context, ChoiceEntry)
11 Возвращает true
```

<a id="sym-227983"></a>

## UConversationChoiceNode::FillChoice_Implementation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationChoiceNode.cpp, строка 14 · function

```
void UConversationChoiceNode::FillChoice_Implementation(const FConversationContext & Context,FClientConversationOptionEntry & ChoiceEntry) const
```

AST · строки 14–18

```
16 Записывает в ChoiceEntry.ChoiceText значение DefaultChoiceDisplayText
17 Записывает в ChoiceEntry.ChoiceTags значение ChoiceTags
```

<a id="sym-227984"></a>

## UConversationChoiceNode::NotifyChoicePickedByUser

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationChoiceNode.cpp, строка 20 · function

```
void UConversationChoiceNode::NotifyChoicePickedByUser(const FConversationContext & InContext,const FClientConversationOptionEntry & InClientChoice) const
```

AST · строки 20–23

```
21 Пустое тело функции.
```

<a id="sym-227985"></a>

## FConversationContext::CreateServerContext

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationContext.cpp, строка 13 · function

```
FConversationContext FConversationContext::CreateServerContext(UConversationInstance * InActiveConversation,const UConversationTaskNode * InTaskBeingConsidered)
```

AST · строки 13–25

```
15 Объявляет — UWorld* World = InActiveConversation->GetWorld();
17 Объявляет — FConversationContext Context;
18 Записывает в Context.ActiveConversation значение InActiveConversation
19 Записывает в Context.TaskBeingConsidered значение InTaskBeingConsidered
20 Записывает в Context.bServer_PRIVATE значение true
21 Записывает в Context.bClient_PRIVATE значение World->GetNetMode() != NM_DedicatedServer
22 Записывает в Context.ConversationRegistry значение UConversationRegistry::GetFromWorld(World)
24 Возвращает Context
```

<a id="sym-227986"></a>

## FConversationContext::CreateClientContext

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationContext.cpp, строка 27 · function

```
FConversationContext FConversationContext::CreateClientContext(UConversationParticipantComponent * InParticipantComponent,const UConversationTaskNode * InTaskBeingConsidered)
```

AST · строки 27–39

```
29 Объявляет — UWorld* World = InParticipantComponent->GetWorld();
31 Объявляет — FConversationContext Context;
32 Записывает в Context.ClientParticipant значение InParticipantComponent
33 Записывает в Context.TaskBeingConsidered значение InTaskBeingConsidered
34 Записывает в Context.bServer_PRIVATE значение false
35 Записывает в Context.bClient_PRIVATE значение true
36 Записывает в Context.ConversationRegistry значение UConversationRegistry::GetFromWorld(World)
38 Возвращает Context
```

<a id="sym-227987"></a>

## FConversationContext::CreateChildContext

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationContext.cpp, строка 41 · function

```
FConversationContext FConversationContext::CreateChildContext(const UConversationTaskNode * NewTaskBeingConsidered) const
```

AST · строки 41–47

```
43 Объявляет — FConversationContext Context = *this;
44 Записывает в Context.TaskBeingConsidered значение NewTaskBeingConsidered
46 Возвращает Context
```

<a id="sym-227988"></a>

## FConversationContext::CreateReturnScopeContext

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationContext.cpp, строка 49 · function

```
FConversationContext FConversationContext::CreateReturnScopeContext(const FConversationNodeHandle & NewReturnScope) const
```

AST · строки 49–55

```
51 Объявляет — FConversationContext Context = *this;
52 Вызывает Context.ReturnScopeStack.Add(NewReturnScope)
54 Возвращает Context
```

<a id="sym-227989"></a>

## FConversationContext::GetWorld

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationContext.cpp, строка 57 · function

```
UWorld * FConversationContext::GetWorld() const
```

AST · строки 57–75

```
59 Если (IsServerContext())
61   Если (ActiveConversation)
63     Возвращает ActiveConversation->GetWorld()
66 Иначе
68   Если (ensure(ClientParticipant))
70     Возвращает ClientParticipant->GetWorld()
74 Возвращает nullptr
```

<a id="sym-227990"></a>

## FConversationContext::GetCurrentNodeHandle

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationContext.cpp, строка 77 · function

```
FConversationNodeHandle FConversationContext::GetCurrentNodeHandle() const
```

AST · строки 77–95

```
79 Если (IsServerContext())
81   Если (ActiveConversation)
83     Возвращает ActiveConversation->GetCurrentNodeHandle()
86 Иначе
88   Если (ensure(ClientParticipant))
90     Возвращает ClientParticipant->GetCurrentNodeHandle()
94 Возвращает FConversationNodeHandle()
```

<a id="sym-227991"></a>

## FConversationContext::GetParticipantsCopy

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationContext.cpp, строка 97 · function

```
FConversationParticipants FConversationContext::GetParticipantsCopy() const
```

AST · строки 97–115

```
99 Если (IsServerContext())
101   Если (ActiveConversation)
103     Возвращает ActiveConversation->GetParticipantsCopy()
106 Иначе
108   Если (ensure(ClientParticipant))
110     Возвращает ClientParticipant->GetLastMessage().Participants
114 Возвращает FConversationParticipants()
```

<a id="sym-227992"></a>

## FConversationContext::GetParticipant

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationContext.cpp, строка 117 · function

```
const FConversationParticipantEntry * FConversationContext::GetParticipant(const FGameplayTag & ParticipantTag) const
```

AST · строки 117–138

```
119 Если (IsServerContext())
121   Если (ActiveConversation)
123     Если (const FConversationParticipantEntry* Participant = ActiveConversation->GetParticipant(ParticipantTag))
125       Возвращает Participant
129 Иначе
131   Если (ensure(ClientParticipant))
133     Возвращает ClientParticipant->GetParticipant(ParticipantTag)
137 Возвращает nullptr
```

<a id="sym-227993"></a>

## UConversationContextHelpers::GetConversationInstance

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationContext.cpp, строка 142 · function

```
UConversationInstance * UConversationContextHelpers::GetConversationInstance(const FConversationContext & Context)
```

AST · строки 142–151

```
144 Если (UConversationInstance* Conversation = Context.GetActiveConversation())
146   Возвращает Conversation
149 Вызывает LogRuntimeError(LOCTEXT("BadConversationContext", "Bad conversation context"))
150 Возвращает nullptr
```

<a id="sym-227994"></a>

## UConversationContextHelpers::GetConversationParticipant

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationContext.cpp, строка 153 · function

```
UConversationParticipantComponent * UConversationContextHelpers::GetConversationParticipant(const FConversationContext & Context,FGameplayTag ParticipantTag)
```

Возвращает результат Context.GetParticipantComponent с аргументами ParticipantTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает Context.GetParticipantComponent(ParticipantTag)
```

<a id="sym-227995"></a>

## UConversationContextHelpers::GetConversationParticipantActor

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationContext.cpp, строка 158 · function

```
AActor * UConversationContextHelpers::GetConversationParticipantActor(const FConversationContext & Context,FGameplayTag ParticipantTag)
```

Возвращает результат Context.GetParticipantActor с аргументами ParticipantTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает Context.GetParticipantActor(ParticipantTag)
```

<a id="sym-227996"></a>

## UConversationContextHelpers::GetCurrentConversationNodeHandle

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationContext.cpp, строка 163 · function

```
FConversationNodeHandle UConversationContextHelpers::GetCurrentConversationNodeHandle(const FConversationContext & Context)
```

AST · строки 163–171

```
165 Если (UConversationInstance* Conversation = GetConversationInstance(Context))
167   Возвращает Conversation->GetCurrentNodeHandle()
170 Возвращает FConversationNodeHandle()
```

<a id="sym-227997"></a>

## UConversationContextHelpers::MakeConversationParticipant

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationContext.cpp, строка 173 · function

```
void UConversationContextHelpers::MakeConversationParticipant(const FConversationContext & Context,AActor * ParticipantActor,FGameplayTag ParticipantTag)
```

AST · строки 173–193

```
175 Ветка препроцессора — #if WITH_SERVER_CODE
176   Если (ParticipantActor == nullptr)
178     Вызывает LogRuntimeError(LOCTEXT("MakeConversationParticipant_NoActor", "MakeConversationParticipant needs a valid participant actor"))
179     Завершает вызов без значения
182   Если (!ParticipantTag.IsValid())
184     Вызывает LogRuntimeError(LOCTEXT("MakeConversationParticipant_NoTag", "MakeConversationParticipant needs a valid participant tag"))
185     Завершает вызов без значения
188   Если (UConversationInstance* Conversation = GetConversationInstance(Context))
190     Вызывает Conversation->ServerAssignParticipant(ParticipantTag, ParticipantActor)
```

<a id="sym-227998"></a>

## UConversationContextHelpers::AdvanceConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationContext.cpp, строка 195 · function

```
FConversationTaskResult UConversationContextHelpers::AdvanceConversation(const FConversationContext & Context)
```

AST · строки 195–202

```
197 Ветка препроцессора — #if WITH_SERVER_CODE
198   Возвращает FConversationTaskResult::AdvanceConversation()
199   Ветка препроцессора — #else
200     Возвращает FConversationTaskResult()
```

<a id="sym-227999"></a>

## UConversationContextHelpers::AdvanceConversationWithChoice

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationContext.cpp, строка 204 · function

```
FConversationTaskResult UConversationContextHelpers::AdvanceConversationWithChoice(const FConversationContext & Context,const FAdvanceConversationRequest & InPickedChoice)
```

AST · строки 204–211

```
206 Ветка препроцессора — #if WITH_SERVER_CODE
207   Возвращает FConversationTaskResult::AdvanceConversationWithChoice(InPickedChoice)
208   Ветка препроцессора — #else
209     Возвращает FConversationTaskResult()
```

<a id="sym-228000"></a>

## UConversationContextHelpers::PauseConversationAndSendClientChoices

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationContext.cpp, строка 213 · function

```
FConversationTaskResult UConversationContextHelpers::PauseConversationAndSendClientChoices(const FConversationContext & Context,const FClientConversationMessage & Message)
```

AST · строки 213–220

```
215 Ветка препроцессора — #if WITH_SERVER_CODE
216   Возвращает FConversationTaskResult::PauseConversationAndSendClientChoices(Message)
217   Ветка препроцессора — #else
218     Возвращает FConversationTaskResult()
```

