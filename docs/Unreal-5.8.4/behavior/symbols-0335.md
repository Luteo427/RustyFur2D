# Записи 334001–335000

[По модулям](README.md) · [Предыдущий том](symbols-0334.md) · [Следующий том](symbols-0336.md)

<a id="sym-334001"></a>

## UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::DrawLineThick

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.h, строка 49 · prototype

```
void UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::DrawLineThick(int32 X0,int32 Y0,int32 X1,int32 Y1,const FColor & Color,int32 Thickness=2,float Alpha=0.6f)
```

[Разбор связанной реализации](symbols-0334.md#sym-333983)

Комментарий исходника

```
Thick line drawn as parallel offset single-pixel lines.
```

<a id="sym-334002"></a>

## UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::DrawDot

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.h, строка 52 · prototype

```
void UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::DrawDot(int32 CX,int32 CY,int32 Radius,const FColor & Color)
```

[Разбор связанной реализации](symbols-0334.md#sym-333984)

Комментарий исходника

```
Filled disc (grid intersection marker).
```

<a id="sym-334003"></a>

## UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::DrawChar

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.h, строка 55 · prototype

```
void UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::DrawChar(int32 X,int32 Y,TCHAR Ch,const FColor & Color,int32 Scale=2)
```

[Разбор связанной реализации](symbols-0334.md#sym-333989)

Комментарий исходника

```
Draw a single character at (X, Y) with nearest-neighbour scaling.
```

<a id="sym-334004"></a>

## UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::DrawString

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.h, строка 58 · prototype

```
void UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::DrawString(int32 X,int32 Y,const FString & Text,const FColor & Color,int32 Scale=2,bool bDrawBackground=true)
```

[Разбор связанной реализации](symbols-0334.md#sym-333990)

Комментарий исходника

```
Draw a string at (X, Y). When bDrawBackground is true, a semi-transparent black plate is drawn behind the text for readability.
```

<a id="sym-334005"></a>

## UE::ToolsetRegistry::BitmapAnnotation::GetGlyphWidth

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.h, строка 66 · prototype

```
int32 UE::ToolsetRegistry::BitmapAnnotation::GetGlyphWidth()
```

[Разбор связанной реализации](symbols-0334.md#sym-333985)

<a id="sym-334006"></a>

## UE::ToolsetRegistry::BitmapAnnotation::GetGlyphHeight

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.h, строка 67 · prototype

```
int32 UE::ToolsetRegistry::BitmapAnnotation::GetGlyphHeight()
```

[Разбор связанной реализации](symbols-0334.md#sym-333986)

<a id="sym-334007"></a>

## UE::ToolsetRegistry::BitmapAnnotation::GetGlyphAdvance

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.h, строка 70 · prototype

```
int32 UE::ToolsetRegistry::BitmapAnnotation::GetGlyphAdvance(int32 Scale)
```

[Разбор связанной реализации](symbols-0334.md#sym-333987)

Комментарий исходника

```
Width in pixels of one character cell (glyph width + 1px inter-char spacing), at the given integer scale.
```

<a id="sym-334008"></a>

## UE::ToolsetRegistry::BitmapAnnotation::MeasureString

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.h, строка 73 · prototype

```
int32 UE::ToolsetRegistry::BitmapAnnotation::MeasureString(const FString & Text,int32 Scale=2)
```

[Разбор связанной реализации](symbols-0334.md#sym-333988)

Комментарий исходника

```
Measured pixel width of a string at the given integer scale.
```

<a id="sym-334009"></a>

## UE::ToolsetRegistry::BitmapAnnotation::DrawWorldGrid

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.h, строка 113 · prototype

```
void UE::ToolsetRegistry::BitmapAnnotation::DrawWorldGrid(FBitmapCanvas & Canvas,const FMatrix & ViewProjectionMatrix,const FVector & CamLoc,const FVector & CamFwd,double GridSpacing,double GridExtent,double GridHeight,double MaxLabelDistance)
```

[Разбор связанной реализации](symbols-0334.md#sym-333993)

Комментарий исходника

```
Draw a multi-LOD projected world-space grid plus origin marker, axis legend,
and per-intersection coordinate labels (in meters) onto Canvas.

The grid is drawn in concentric LODs around the camera position so that the
close-up density is high without flooding the image with distant intersections.

@param Canvas              Target framebuffer.
@param ViewProjectionMatrix World-to-clip matrix matching the captured viewport.
@param CamLoc              Camera world-space location.
@param CamFwd              Camera forward direction (unit vector).
@param GridSpacing         World-space distance between grid lines (cm). Caller checks > 0 before invoking.
@param GridExtent          How far the grid extends from the origin in each axis (cm).
@param GridHeight          Height of the ground-plane grid in world space (Z, or "up" in LUF terms).
@param MaxLabelDistance    Maximum distance (cm) for coordinate labels at intersections.
```

<a id="sym-334010"></a>

## UE::ToolsetRegistry::BitmapAnnotation::DrawActorLabels

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.h, строка 134 · prototype

```
void UE::ToolsetRegistry::BitmapAnnotation::DrawActorLabels(FBitmapCanvas & Canvas,TArrayView<const FActorLabelCandidate> Candidates)
```

[Разбор связанной реализации](symbols-0334.md#sym-333995)

Комментарий исходника

```
Draw per-actor crosshair, label plate, and leader-line callouts onto Canvas.

Performs a simple greedy overlap-avoidance layout — labels are bumped vertically
in fixed steps to avoid colliding with already-placed labels. When a label can't
sit at its default position above the crosshair, a faint leader line connects
the label back to the crosshair.

Candidates should already be in the order the caller wants them placed
(typically nearest-to-camera first).
```

<a id="sym-334011"></a>

## UE::ToolsetRegistry::BitmapAnnotation::ProjectWorldToScreen

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.h, строка 142 · prototype

```
bool UE::ToolsetRegistry::BitmapAnnotation::ProjectWorldToScreen(const FVector & WorldPos,const FMatrix & ViewProjectionMatrix,FIntPoint Size,int32 & OutX,int32 & OutY)
```

[Разбор связанной реализации](symbols-0334.md#sym-333991)

Комментарий исходника

```
Project a world-space point to screen pixel coordinates.
Returns false if the point is behind the camera.
```

<a id="sym-334012"></a>

## UE::ToolsetRegistry::BitmapAnnotation::ProjectLineClipped

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.h, строка 152 · prototype

```
bool UE::ToolsetRegistry::BitmapAnnotation::ProjectLineClipped(const FVector & A,const FVector & B,const FMatrix & ViewProjectionMatrix,FIntPoint Size,int32 & OutX0,int32 & OutY0,int32 & OutX1,int32 & OutY1,const FVector & CamPos,const FVector & CamFwd)
```

[Разбор связанной реализации](symbols-0334.md#sym-333992)

Комментарий исходника

```
Project a line segment from A to B to screen space, clipping in world space against a
near plane just in front of the camera. World-space clipping (as opposed to clip-space
W clipping) preserves line straightness after projection.

Returns false if the segment is entirely behind the camera.
Output coordinates are clamped to a safe range to prevent Bresenham overflow.
```

<a id="sym-334013"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 63 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogEditorToolset,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-334014"></a>

## __anon57e8564c0111::FAssetThumbnailCapture::FAssetThumbnailCapture

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 72 · function

```
__anon57e8564c0111::FAssetThumbnailCapture::FAssetThumbnailCapture(const FString & InAssetPath)
```

AST · строки 72–77

```
72 Инициализирует — : AssetPath(InAssetPath), Result(NewObject<UToolCallAsyncResultImage>()), StartTime(FPlatformTime::Seconds())
76 Пустое тело функции.
```

<a id="sym-334015"></a>

## __anon57e8564c0111::FAssetThumbnailCapture::~FAssetThumbnailCapture

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 78 · prototype

```
__anon57e8564c0111::FAssetThumbnailCapture::~FAssetThumbnailCapture()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-334016"></a>

## __anon57e8564c0111::FAssetThumbnailCapture::Start

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 80 · function

```
TStrongObjectPtr<UToolCallAsyncResultImage> __anon57e8564c0111::FAssetThumbnailCapture::Start(const FString & InAssetPath)
```

AST · строки 80–83

```
82 Возвращает MakeShared<FAssetThumbnailCapture>(InAssetPath)->StartCapture()
```

<a id="sym-334017"></a>

## __anon57e8564c0111::FAssetThumbnailCapture::StartCapture

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 86 · function

```
TStrongObjectPtr<UToolCallAsyncResultImage> __anon57e8564c0111::FAssetThumbnailCapture::StartCapture()
```

AST · строки 86–100

```
89 Записывает в StreamableHandle значение UAssetManager::Get().GetStreamableManager().RequestAsyncLoad( FSoftObjectPath(AssetPath), FStreamableDelegate())
91 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda( [This = AsShared().ToSharedPtr()](float) mutable -> bool { bool bContinue = This->OnTick(); if (!bContinue) This.Reset(); return bContinue; }))
99 Возвращает Result
```

<a id="sym-334018"></a>

## __anon57e8564c0111::FAssetThumbnailCapture::StartCapture::__anon57e8564c0202

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 94 · function

```
__anon57e8564c0111::FAssetThumbnailCapture::StartCapture::__anon57e8564c0202(float)
```

Лямбда AST · строки 94–98

```
93 Захват лямбды — [This = AsShared().ToSharedPtr()]
95 Объявляет — bool bContinue = This->OnTick();
96 Если (!bContinue)
96   Вызывает This.Reset()
97 Возвращает bContinue
```

<a id="sym-334019"></a>

## __anon57e8564c0111::FAssetThumbnailCapture::OnTick

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 103 · function

```
bool __anon57e8564c0111::FAssetThumbnailCapture::OnTick()
```

AST · строки 103–199

```
105 Если (FPlatformTime::Seconds() - StartTime > 10.0)
107   Вызывает Result->SetError(FString::Printf(TEXT("Timed out loading asset: %s"), *AssetPath))
108   Возвращает false
112 Объявляет — TObjectPtr<UObject> Asset = FSoftObjectPath(AssetPath).ResolveObject();
113 Если (!Asset)
115   Возвращает true
120 Объявляет — const IInterface_AsyncCompilation* AsyncComp = Cast<IInterface_AsyncCompilation>(Asset);
122 Если (AsyncComp && AsyncComp->IsCompiling())
124   Возвращает true
129 Если (UMaterialInterface* MatInterface = Cast<UMaterialInterface>(Asset))
131   Если (MatInterface->IsCompiling())
133     Возвращает true
135   Если (UMaterial* Base = MatInterface->GetMaterial(); Base && Base->IsCompiling())
137     Возвращает true
141 Если (UTexture* Texture = Cast<UTexture>(Asset))
143   Если (!Texture->IsAsyncCacheComplete() || Texture->HasPendingInitOrStreaming())
145     Возвращает true
150 Вызывает StreamableHandle.Reset()
151 Вызывает TickerHandle.Reset()
152 Вызывает FlushRenderingCommands()
154 Объявляет — FObjectThumbnail NewThumbnail;
155 Вызывает ThumbnailTools::RenderThumbnail( Asset, ThumbnailTools::DefaultThumbnailSize, ThumbnailTools::DefaultThumbnailSize, ThumbnailTools::EThumbnailTextureFlushMode::NeverFlush, nullptr, &NewThumbnail)
163 Объявляет — const int32 Width = NewThumbnail.GetImageWidth();
164 Объявляет — const int32 Height = NewThumbnail.GetImageHeight();
165 Объявляет — const TArray<uint8>& ImageBytes = NewThumbnail.GetUncompressedImageData();
166 Объявляет — const int32 ExpectedBytes = Width * Height * 4;
168 Если (Width == 0 || Height == 0 || ImageBytes.Num() != ExpectedBytes)
170   Вызывает Result->SetError(FString::Printf( TEXT("Failed to render thumbnail for: %s"), *Asset->GetPathName()))
172   Возвращает false
179 Объявляет — TArray<FColor> Colors;
180 Вызывает Colors.SetNumUninitialized(Width * Height)
181 Вызывает FMemory::Memcpy(Colors.GetData(), ImageBytes.GetData(), ImageBytes.Num())
182 Перебор — for (FColor& Color : Colors)
184   Вызывает Swap(Color.R, Color.B)
185   Записывает в Color.A значение 255
188 Объявляет — FToolsetImage Image;
189 Если (Image.SetFromBitmap(Colors, FIntPoint(Width, Height), ERGBFormat::RGBA))
191   Вызывает Result->SetValue(Image)
193 Иначе
195   Вызывает Result->SetError(FString::Printf( TEXT("Failed to encode thumbnail for: %s"), *Asset->GetPathName()))
198 Возвращает false
```

<a id="sym-334020"></a>

## UEditorAppToolset::SearchCVars

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 211 · function

```
FString UEditorAppToolset::SearchCVars(const FString & Name)
```

AST · строки 211–228

```
213 Объявляет — TSharedPtr<FJsonObject> Results = MakeShared<FJsonObject>();
214 Объявляет — const auto OnConsoleVariable = [&Results](const TCHAR* Name, IConsoleObject* CVar) { if (TSharedPtr<FJsonObject> CVarJson = CVarToJson(CVar->AsVariable())) { Results->SetObjectField(Name, CVarJson); } };
221 Объявляет — IConsoleManager& ConsoleManager = IConsoleManager::Get();
222 Вызывает ConsoleManager.ForEachConsoleObjectThatContains(FConsoleObjectVisitor::CreateLambda(OnConsoleVariable), *Name)
223 Объявляет — FString JsonString;
224 Объявляет — TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&JsonString);
226 Вызывает FJsonSerializer::Serialize(Results.ToSharedRef(), JsonWriter)
227 Возвращает JsonString
```

<a id="sym-334021"></a>

## UEditorAppToolset::SearchCVars::__anon57e8564c0302

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 215 · function

```
UEditorAppToolset::SearchCVars::__anon57e8564c0302(const TCHAR* Name, IConsoleObject* CVar)
```

Лямбда AST · строки 215–220

```
214 Захват лямбды — [&Results]
216 Если (TSharedPtr<FJsonObject> CVarJson = CVarToJson(CVar->AsVariable()))
218   Вызывает Results->SetObjectField(Name, CVarJson)
```

<a id="sym-334022"></a>

## UEditorAppToolset::CVarToJson

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 230 · function

```
TSharedPtr<FJsonObject> UEditorAppToolset::CVarToJson(IConsoleObject * CVar)
```

AST · строки 230–267

```
232 Если (!CVar || !CVar->IsEnabled())
234   Возвращает nullptr
237 Объявляет — TSharedPtr<FJsonObject> CVarData = MakeShared<FJsonObject>();
238 Вызывает CVarData->SetStringField(FString(TEXT("help")), CVar->GetHelp())
239 Если (IConsoleVariable* Variable = CVar->AsVariable())
241   Если (Variable->IsVariableBool())
243     Вызывает CVarData->SetBoolField( FString(TEXT("value")), Variable->GetBool())
246   Иначе
246     Если (Variable->IsVariableInt())
248       Вызывает CVarData->SetNumberField( FString(TEXT("value")), Variable->GetInt())
251     Иначе
251       Если (Variable->IsVariableFloat())
253         Вызывает CVarData->SetNumberField( FString(TEXT("value")), Variable->GetFloat())
256       Иначе
256         Если (Variable->IsVariableString())
258           Вызывает CVarData->SetStringField( FString(TEXT("value")), Variable->GetString())
261         Иначе
263           Вызывает CVarData->SetStringField(TEXT("value"), Variable->GetDefaultValue())
266 Возвращает CVarData
```

<a id="sym-334023"></a>

## UEditorAppToolset::CaptureAssetImage

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 269 · function

```
UToolCallAsyncResultImage * UEditorAppToolset::CaptureAssetImage(const FString & AssetPath)
```

AST · строки 269–311

```
271 Объявляет — TObjectPtr<UToolCallAsyncResultImage> Result = NewObject<UToolCallAsyncResultImage>();
274 Объявляет — FString ObjectPath = AssetPath;
275 Если (!ObjectPath.Contains(TEXT(".")))
277   Объявляет — int32 LastSlash;
278   Если (ObjectPath.FindLastChar(TEXT('/'), LastSlash))
280     Обновляет ObjectPath операцией += с TEXT(".") + ObjectPath.RightChop(LastSlash + 1)
283 Объявляет — const FAssetData AssetData = IAssetRegistry::GetChecked().GetAssetByObjectPath(FSoftObjectPath(ObjectPath));
285 Если (!AssetData.IsValid())
287   Вызывает Result->SetError(FString::Printf(TEXT("Asset not found: %s"), *ObjectPath))
288   Возвращает Result.Get()
290 Иначе
290   Если (AssetData.IsInstanceOf<UWorld>())
292     Вызывает Result->SetError(FString::Printf( TEXT("CaptureAssetImage does not support levels; use CaptureViewport for the current level: %s"), *ObjectPath))
296   Иначе
296     Если (!AssetData.IsInstanceOf<UAnimationAsset>() && !AssetData.IsInstanceOf<USkeleton>() && !AssetData.IsInstanceOf<UStaticMesh>() && !AssetData.IsInstanceOf<USkeletalMesh>() && !AssetData.IsInstanceOf<UTexture>() && !AssetData.IsInstanceOf<UMaterialInterface>())
303       Вызывает Result->SetError(FString::Printf( TEXT("Asset type does not support image capture: %s"), *ObjectPath))
306     Иначе
308       Записывает в Result значение FAssetThumbnailCapture::Start(ObjectPath).Get()
310 Возвращает Result.Get()
```

<a id="sym-334024"></a>

## UEditorAppToolset::GetSelectedActors

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 313 · function

```
TArray<AActor * > UEditorAppToolset::GetSelectedActors()
```

AST · строки 313–329

```
315 Объявляет — TArray<AActor*> Result;
316 Если (!GEditor)
318   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Editor not found."))
319   Возвращает Result
321 Цикл — for (FSelectionIterator Iter(*GEditor->GetSelectedActors()); Iter; ++Iter)
323   Если (AActor* Actor = Cast<AActor>(*Iter))
325     Вызывает Result.Add(Actor)
328 Возвращает Result
```

<a id="sym-334025"></a>

## UEditorAppToolset::SelectActors

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 331 · function

```
void UEditorAppToolset::SelectActors(const TArray<AActor * > & Actors)
```

AST · строки 331–351

```
333 Если (!GEditor)
335   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Editor not found."))
336   Завершает вызов без значения
338 Объявляет — USelection* Selection = GEditor->GetSelectedActors();
339 Вызывает Selection->Modify()
340 Вызывает Selection->BeginBatchSelectOperation()
341 Вызывает GEditor->SelectNone(false, true, false)
342 Перебор — for (AActor* Actor : Actors)
344   Если (Actor)
346     Вызывает GEditor->SelectActor(Actor, true, false)
349 Вызывает Selection->EndBatchSelectOperation()
350 Вызывает GEditor->NoteSelectionChange()
```

<a id="sym-334026"></a>

## UEditorAppToolset::GetCameraTransform

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 353 · function

```
FTransform UEditorAppToolset::GetCameraTransform()
```

AST · строки 353–363

```
355 Если (!GCurrentLevelEditingViewportClient)
357   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("There is no current level camera."))
358   Возвращает FTransform::Identity
360 Возвращает FTransform( GCurrentLevelEditingViewportClient->GetViewRotation(), GCurrentLevelEditingViewportClient->GetViewLocation())
```

<a id="sym-334027"></a>

## UEditorAppToolset::SetCameraTransform

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 365 · function

```
void UEditorAppToolset::SetCameraTransform(const FTransform & Transform)
```

AST · строки 365–375

```
367 Если (!GCurrentLevelEditingViewportClient)
369   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("There is no current level camera."))
370   Завершает вызов без значения
372 Вызывает GCurrentLevelEditingViewportClient->SetViewLocationForOrbiting(Transform.GetLocation())
373 Вызывает GCurrentLevelEditingViewportClient->SetViewLocation(Transform.GetLocation())
374 Вызывает GCurrentLevelEditingViewportClient->SetViewRotation(Transform.Rotator())
```

<a id="sym-334028"></a>

## UEditorAppToolset::FocusOnActors

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 377 · function

```
void UEditorAppToolset::FocusOnActors(const TArray<AActor * > & Actors)
```

AST · строки 377–391

```
379 Если (!GEditor)
381   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Editor not found."))
382   Завершает вызов без значения
384 Если (GEditor->PlayWorld)
386   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("FocusOnActors is not supported during PIE."))
387   Завершает вызов без значения
390 Вызывает GEditor->MoveViewportCamerasToActor(Actors, true)
```

<a id="sym-334029"></a>

## UEditorAppToolset::GetVisibleActors

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 393 · function

```
TArray<AActor * > UEditorAppToolset::GetVisibleActors()
```

AST · строки 393–424

```
395 Объявляет — TArray<AActor*> Result;
396 Если (!GEditor || !GCurrentLevelEditingViewportClient || !GCurrentLevelEditingViewportClient->Viewport)
398   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Editor not found."))
399   Возвращает Result
401 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
402 Если (!World)
404   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("No world to query."))
405   Возвращает Result
407 Объявляет — FLevelEditorViewportClient* LevelVC = GCurrentLevelEditingViewportClient;
408 Объявляет — FSceneViewFamily ViewFamily(FSceneViewFamily::ConstructionValues( LevelVC->Viewport, LevelVC->GetScene(), LevelVC->EngineShowFlags) .SetRealtimeUpdate(LevelVC->IsRealtime()));
411 Объявляет — const TSharedPtr<FSceneView> SceneView = MakeShareable<>(LevelVC->CalcSceneView(&ViewFamily));
412 Цикл — for (TActorIterator<AActor> It(World); It; ++It)
414   Объявляет — const FBox Box = It->GetComponentsBoundingBox(/*bNonColliding=*/true);
415   Объявляет — const bool bInFrustum = Box.IsValid ? SceneView->ViewFrustum.IntersectBox(Box.GetCenter(), Box.GetExtent()) : SceneView->ViewFrustum.IntersectSphere(It->GetActorLocation(), 0.f);
418   Если (bInFrustum)
420     Вызывает Result.Add(*It)
423 Возвращает Result
```

<a id="sym-334030"></a>

## UEditorAppToolset::WorldPosToScreenCoords

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 426 · function

```
FVector2D UEditorAppToolset::WorldPosToScreenCoords(FVector Position)
```

AST · строки 426–448

```
428 Если (!GEditor)
430   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Editor not found."))
431   Возвращает FVector2D::ZeroVector
433 Объявляет — UUnrealEditorSubsystem* Subsystem = GEditor->GetEditorSubsystem<UUnrealEditorSubsystem>();
434 Вызывает check(Subsystem)
435 Объявляет — FVector2D ScreenCoords;
436 Если (!Subsystem->WorldToScreen(Position, ScreenCoords))
438   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Unable to convert position into screen space."))
439   Возвращает FVector2D::ZeroVector
441 Объявляет — FIntPoint Size;
442 Если (!Subsystem->GetLevelViewportSize(Size))
444   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Unable to retrieve viewport size."))
445   Возвращает FVector2D::ZeroVector
447 Возвращает FVector2D(ScreenCoords.X / Size.X, ScreenCoords.Y / Size.Y)
```

<a id="sym-334031"></a>

## UEditorAppToolset::ScreenCoordsToWorld

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 450 · function

```
FVector UEditorAppToolset::ScreenCoordsToWorld(FVector2D Coords,float TraceDistance)
```

AST · строки 450–502

```
452 Если (Coords.X < 0 || Coords.X > 1 || Coords.Y < 0 || Coords.Y > 1)
454   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Invalid viewport coords (%f, %f)."), Coords.X, Coords.Y))
456   Возвращает FVector::ZeroVector
458 Если (!GEditor)
460   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Editor not found."))
461   Возвращает FVector::ZeroVector
463 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
464 Если (!World)
466   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("No world to query."))
467   Возвращает FVector::ZeroVector
469 Объявляет — UUnrealEditorSubsystem* Subsystem = GEditor->GetEditorSubsystem<UUnrealEditorSubsystem>();
470 Вызывает check(Subsystem)
471 Объявляет — FIntPoint Size;
472 Если (!Subsystem->GetLevelViewportSize(Size))
474   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Unable to retrieve viewport size."))
475   Возвращает FVector::ZeroVector
477 Объявляет — FVector Origin, Direction;
478 Объявляет — const FVector2D PixelCoords(Coords.X * Size.X, Coords.Y * Size.Y);
479 Если (!Subsystem->ScreenToWorld(PixelCoords, Origin, Direction))
481   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Unable to convert screen coordinates into world space."))
482   Возвращает FVector::ZeroVector
484 Объявляет — FHitResult HitResult;
485 Объявляет — TArray<AActor*> ActorsToIgnore;
486 Объявляет — const bool bHit = UKismetSystemLibrary::LineTraceSingle( World, Origin, Origin + Direction * TraceDistance, ETraceTypeQuery::TraceTypeQuery1, true, ActorsToIgnore, EDrawDebugTrace::None, HitResult, true);
496 Если (!bHit)
498   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Unable to find a solid surface at the given screen coordinates."))
499   Возвращает FVector::ZeroVector
501 Возвращает HitResult.Location
```

<a id="sym-334032"></a>

## UEditorAppToolset::GetSelectedAssets

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 504 · function

```
TArray<FString> UEditorAppToolset::GetSelectedAssets()
```

AST · строки 504–516

```
506 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
508 Объявляет — TArray<FAssetData> AssetData;
509 Вызывает ContentBrowserModule.Get().GetAllSelectedAssets(AssetData)
510 Объявляет — TArray<FString> Result;
511 Перебор — for (const FAssetData& Data : AssetData)
513   Вызывает Result.Add(Data.PackageName.ToString())
515 Возвращает Result
```

<a id="sym-334033"></a>

## UEditorAppToolset::SelectAssets

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 518 · function

```
UToolCallAsyncResultVoid * UEditorAppToolset::SelectAssets(const TArray<FString> & AssetPaths)
```

AST · строки 518–577

```
520 Объявляет — UToolCallAsyncResultVoid* Result = NewObject<UToolCallAsyncResultVoid>();
522 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
523 Объявляет — TSet<FName> ExpectedPackages;
524 Перебор — for (const FString& Path : AssetPaths)
526   Объявляет — TArray<FAssetData> Found;
527   Вызывает AssetRegistry.GetAssetsByPackageName(FName(*Path), Found)
528   Если (Found.Num() > 0)
530     Вызывает ExpectedPackages.Add(Found[0].PackageName)
534 Вызывает UEditorAssetLibrary::SyncBrowserToObjects(AssetPaths)
538 Объявляет — TStrongObjectPtr<UToolCallAsyncResultVoid> StrongResult(Result);
539 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [StrongResult, ExpectedPackages, StartTime = FPlatformTime::Seconds()](float) mutable -> bool { FContentBrowserModule& CBModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser"); TArray<FAssetData> SelectedAssets; CBModule.Get().GetAllSelectedAssets(SelectedAssets); TSet<FName> SelectedPackages; for (const FAssetData& Data : SelectedAssets) { SelectedPackages.Add(Data.PackageName); } bool bAllSelected = true; for (const FName& Expected : ExpectedPackages) { if (!SelectedPackages.Contains(Expected)) { bAllSelected = false; break; } } if (bAllSelected) { StrongResult->SetCompleted(); StrongResult.Reset(); return false; } const float MaxSelectionTime = 5.f; if (FPlatformTime::Seconds() - StartTime > MaxSelectionTime) { StrongResult->SetError(TEXT("Timed out waiting for asset selection.")); StrongResult.Reset(); return false; } return true; // keep polling }))
576 Возвращает Result
```

<a id="sym-334034"></a>

## UEditorAppToolset::SelectAssets::__anon57e8564c0402

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 541 · function

```
UEditorAppToolset::SelectAssets::__anon57e8564c0402(float)
```

Лямбда AST · строки 541–574

```
540 Захват лямбды — [StrongResult, ExpectedPackages, StartTime = FPlatformTime::Seconds()]
542 Объявляет — FContentBrowserModule& CBModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
544 Объявляет — TArray<FAssetData> SelectedAssets;
545 Вызывает CBModule.Get().GetAllSelectedAssets(SelectedAssets)
546 Объявляет — TSet<FName> SelectedPackages;
547 Перебор — for (const FAssetData& Data : SelectedAssets)
549   Вызывает SelectedPackages.Add(Data.PackageName)
551 Объявляет — bool bAllSelected = true;
552 Перебор — for (const FName& Expected : ExpectedPackages)
554   Если (!SelectedPackages.Contains(Expected))
556     Записывает в bAllSelected значение false
557     Выходит из ближайшего цикла или switch — break;
560 Если (bAllSelected)
562   Вызывает StrongResult->SetCompleted()
563   Вызывает StrongResult.Reset()
564   Возвращает false
566 Объявляет — const float MaxSelectionTime = 5.f;
567 Если (FPlatformTime::Seconds() - StartTime > MaxSelectionTime)
569   Вызывает StrongResult->SetError(TEXT("Timed out waiting for asset selection."))
570   Вызывает StrongResult.Reset()
571   Возвращает false
573 Возвращает true
```

<a id="sym-334035"></a>

## UEditorAppToolset::GetContentBrowserPath

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 579 · function

```
FString UEditorAppToolset::GetContentBrowserPath()
```

AST · строки 579–585

```
581 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
583 Объявляет — const FContentBrowserItemPath CurrentPath = ContentBrowserModule.Get().GetCurrentPath();
584 Возвращает CurrentPath.HasInternalPath() ? CurrentPath.GetInternalPathString() : FString()
```

<a id="sym-334036"></a>

## UEditorAppToolset::SetContentBrowserPath

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 587 · function

```
void UEditorAppToolset::SetContentBrowserPath(const FString & Path)
```

AST · строки 587–599

```
589 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
591 Вызывает ContentBrowserModule.Get().SetSelectedPaths({Path})
592 Объявляет — const FString ResultPath = UEditorAppToolset::GetContentBrowserPath();
593 Если (ResultPath != Path)
595   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Failed to navigate content browser to '%s': ended up at '%s'."), *Path, *ResultPath))
```

<a id="sym-334037"></a>

## UEditorAppToolset::OpenEditorForAsset

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 601 · function

```
void UEditorAppToolset::OpenEditorForAsset(const FString & AssetPath)
```

AST · строки 601–622

```
603 Если (!GEditor)
605   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Editor not found."))
606   Завершает вызов без значения
608 Объявляет — UObject* Asset = StaticLoadObject(UObject::StaticClass(), nullptr, *AssetPath);
609 Если (!Asset)
611   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("%s is not a valid asset path."), *AssetPath))
613   Завершает вызов без значения
615 Объявляет — UAssetEditorSubsystem* Subsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
616 Вызывает check(Subsystem)
617 Если (!Subsystem->OpenEditorForAsset(Asset))
619   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("Failed to open editor for asset: %s"), *AssetPath))
```

<a id="sym-334038"></a>

## UEditorAppToolset::GetOpenAssets

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 624 · function

```
TArray<FString> UEditorAppToolset::GetOpenAssets()
```

AST · строки 624–642

```
626 Объявляет — TArray<FString> Result;
627 Если (!GEditor)
629   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Editor not found."))
630   Возвращает Result
632 Объявляет — UAssetEditorSubsystem* Subsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
633 Вызывает check(Subsystem)
634 Перебор — for (UObject* Asset : Subsystem->GetAllEditedAssets())
636   Если (Asset)
638     Вызывает Result.Add(FPackageName::ObjectPathToPackageName(Asset->GetPathName()))
641 Возвращает Result
```

<a id="sym-334039"></a>

## UEditorAppToolset::CaptureEditorImage

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 644 · function

```
FToolsetImage UEditorAppToolset::CaptureEditorImage()
```

AST · строки 644–742

```
648 Операция — struct FCapturedWindow { FSlateRect ScreenRect; TArray<FColor> Colors; FIntVector Size; }
655 Объявляет — TArray<TSharedRef<SWindow>> Windows;
656 Вызывает FSlateApplication::Get().GetAllVisibleWindowsOrdered(Windows)
658 Объявляет — TArray<FCapturedWindow> Captured;
659 Объявляет — float MinX = TNumericLimits<float>::Max();
660 Объявляет — float MinY = TNumericLimits<float>::Max();
661 Объявляет — float MaxX = TNumericLimits<float>::Lowest();
662 Объявляет — float MaxY = TNumericLimits<float>::Lowest();
664 Перебор — for (const TSharedRef<SWindow>& Window : Windows)
666   Объявляет — FCapturedWindow& Entry = Captured.AddDefaulted_GetRef();
667   Записывает в Entry.ScreenRect значение Window->GetRectInScreen()
668   Если (!FSlateApplication::Get().TakeScreenshot(Window, Entry.Colors, Entry.Size) || Entry.Colors.IsEmpty())
671     Вызывает Captured.Pop()
672     Переходит к следующей итерации — continue;
674   Записывает в MinX значение FMath::Min(MinX, Entry.ScreenRect.Left)
675   Записывает в MinY значение FMath::Min(MinY, Entry.ScreenRect.Top)
676   Записывает в MaxX значение FMath::Max(MaxX, Entry.ScreenRect.Left + Entry.Size.X)
677   Записывает в MaxY значение FMath::Max(MaxY, Entry.ScreenRect.Top + Entry.Size.Y)
680 Если (Captured.IsEmpty())
682   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Failed to capture any editor windows."))
683   Возвращает FToolsetImage{}
686 Объявляет — const FIntPoint TotalSize( FMath::Max(1, FMath::RoundToInt(MaxX - MinX)), FMath::Max(1, FMath::RoundToInt(MaxY - MinY)));
691 Объявляет — TArray<FColor> Canvas;
692 Вызывает Canvas.SetNumZeroed(TotalSize.X * TotalSize.Y)
693 Перебор — for (const FCapturedWindow& Win : Captured)
695   Объявляет — const int32 OffsetX = FMath::RoundToInt(Win.ScreenRect.Left - MinX);
696   Объявляет — const int32 OffsetY = FMath::RoundToInt(Win.ScreenRect.Top - MinY);
697   Цикл — for (int32 Row = 0; Row < Win.Size.Y; ++Row)
699     Объявляет — const int32 CanvasY = OffsetY + Row;
700     Если (CanvasY < 0 || CanvasY >= TotalSize.Y)
700       Переходит к следующей итерации — continue;
701     Объявляет — const int32 SrcX0 = FMath::Max(0, -OffsetX);
702     Объявляет — const int32 SrcX1 = FMath::Min(Win.Size.X, TotalSize.X - OffsetX);
703     Если (SrcX0 >= SrcX1)
703       Переходит к следующей итерации — continue;
704     Вызывает FMemory::Memcpy( &Canvas[CanvasY * TotalSize.X + OffsetX + SrcX0], &Win.Colors[Row * Win.Size.X + SrcX0], (SrcX1 - SrcX0) * sizeof(FColor))
711 Объявляет — FIntPoint Dimensions = TotalSize;
712 Объявляет — TArray<FColor> ScaledPixels;
713 Объявляет — const int32 MaxImageSize = 1280;
714 Если (Dimensions.X > MaxImageSize || Dimensions.Y > MaxImageSize)
716   Объявляет — const float Scale = (Dimensions.X >= Dimensions.Y) ? (float)MaxImageSize / Dimensions.X : (float)MaxImageSize / Dimensions.Y;
719   Объявляет — const FIntPoint Scaled( FMath::Max(1, (int32)(Dimensions.X * Scale)), FMath::Max(1, (int32)(Dimensions.Y * Scale)));
722   Вызывает ScaledPixels.SetNumUninitialized(Scaled.X * Scaled.Y)
723   Цикл — for (int32 Y = 0; Y < Scaled.Y; ++Y)
725     Цикл — for (int32 X = 0; X < Scaled.X; ++X)
727       Записывает в ScaledPixels[Y * Scaled.X + X] значение Canvas[(int32)(Y / Scale) * Dimensions.X + (int32)(X / Scale)]
731   Записывает в Dimensions значение Scaled
734 Объявляет — FToolsetImage Image;
735 Объявляет — const TArray<FColor>& Final = ScaledPixels.Num() > 0 ? ScaledPixels : Canvas;
736 Если (!Image.SetFromBitmap(Final, Dimensions))
738   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Failed to encode editor screenshot."))
739   Возвращает FToolsetImage{}
741 Возвращает Image
```

<a id="sym-334040"></a>

## __anon57e8564c0511::FPIEStartupWatcher::Start

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 753 · function

```
void __anon57e8564c0511::FPIEStartupWatcher::Start(TNotNull<UToolCallAsyncResultVoid * > InResult,double InWarmupSeconds,double InTimeoutSeconds)
```

AST · строки 753–783

```
755 Объявляет — TSharedRef<FPIEStartupWatcher> Watcher = MakeShared<FPIEStartupWatcher>();
756 Записывает в Watcher->Result значение TStrongObjectPtr<UToolCallAsyncResultVoid>(InResult)
757 Записывает в Watcher->WarmupSeconds значение InWarmupSeconds
758 Записывает в Watcher->TimeoutSeconds значение InTimeoutSeconds
759 Записывает в Watcher->RequestTime значение FPlatformTime::Seconds()
762 Записывает в Watcher->PIEStartedHandle значение UE::ToolsetRegistry::FDelegateHandleRaii::Create( FEditorDelegates::PostPIEStarted, FEditorDelegates::PostPIEStarted.AddLambda( [WeakWatcher = Watcher->AsWeak()](const bool /*bIsSimulating*/) mutable { if (TSharedPtr<FPIEStartupWatcher> Pinned = WeakWatcher.Pin()) { Pinned->PIEStartedTime = FPlatformTime::Seconds(); } }))
773 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [This = Watcher.ToSharedPtr()](float) mutable -> bool { bool bContinue = This->OnTick(); if (!bContinue) { This.Reset(); } return bContinue; }))
```

<a id="sym-334041"></a>

## __anon57e8564c0511::FPIEStartupWatcher::Start::__anon57e8564c0602

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 766 · function

```
__anon57e8564c0511::FPIEStartupWatcher::Start::__anon57e8564c0602(const bool )
```

Лямбда AST · строки 766–771

```
765 Захват лямбды — [WeakWatcher = Watcher->AsWeak()]
767 Если (TSharedPtr<FPIEStartupWatcher> Pinned = WeakWatcher.Pin())
769   Записывает в Pinned->PIEStartedTime значение FPlatformTime::Seconds()
```

<a id="sym-334042"></a>

## __anon57e8564c0511::FPIEStartupWatcher::Start::__anon57e8564c0702

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 775 · function

```
__anon57e8564c0511::FPIEStartupWatcher::Start::__anon57e8564c0702(float)
```

Лямбда AST · строки 775–782

```
774 Захват лямбды — [This = Watcher.ToSharedPtr()]
776 Объявляет — bool bContinue = This->OnTick();
777 Если (!bContinue)
779   Вызывает This.Reset()
781 Возвращает bContinue
```

<a id="sym-334043"></a>

## __anon57e8564c0511::FPIEStartupWatcher::OnTick

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 787 · function

```
bool __anon57e8564c0511::FPIEStartupWatcher::OnTick()
```

AST · строки 787–817

```
789 Объявляет — const double Now = FPlatformTime::Seconds();
791 Если (Now - RequestTime > TimeoutSeconds)
793   Вызывает Result->SetError(TEXT("Timed out waiting for PIE to start."))
794   Возвращает false
798 Если (!PIEStartedTime.IsSet())
800   Возвращает true
804 Если (!GEditor || !GEditor->PlayWorld)
806   Вызывает Result->SetError(TEXT("PIE ended before warmup completed."))
807   Возвращает false
810 Если (Now - PIEStartedTime.GetValue() < WarmupSeconds)
812   Возвращает true
815 Вызывает Result->SetCompleted()
816 Возвращает false
```

<a id="sym-334044"></a>

## __anon57e8564c0511::FPIEShutdownWatcher::Start

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 834 · function

```
void __anon57e8564c0511::FPIEShutdownWatcher::Start(TNotNull<UToolCallAsyncResultVoid * > InResult,double InTimeoutSeconds)
```

AST · строки 834–863

```
836 Объявляет — TSharedRef<FPIEShutdownWatcher> Watcher = MakeShared<FPIEShutdownWatcher>();
837 Записывает в Watcher->Result значение TStrongObjectPtr<UToolCallAsyncResultVoid>(InResult)
838 Записывает в Watcher->TimeoutSeconds значение InTimeoutSeconds
839 Записывает в Watcher->RequestTime значение FPlatformTime::Seconds()
842 Записывает в Watcher->ShutdownHandle значение UE::ToolsetRegistry::FDelegateHandleRaii::Create( FEditorDelegates::ShutdownPIE, FEditorDelegates::ShutdownPIE.AddLambda( [WeakWatcher = Watcher->AsWeak()](const bool /*bIsSimulating*/) mutable { if (TSharedPtr<FPIEShutdownWatcher> Pinned = WeakWatcher.Pin()) { Pinned->bShutdownFired = true; } }))
853 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [This = Watcher.ToSharedPtr()](float) mutable -> bool { bool bContinue = This->OnTick(); if (!bContinue) { This.Reset(); } return bContinue; }))
```

<a id="sym-334045"></a>

## __anon57e8564c0511::FPIEShutdownWatcher::Start::__anon57e8564c0802

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 846 · function

```
__anon57e8564c0511::FPIEShutdownWatcher::Start::__anon57e8564c0802(const bool )
```

Лямбда AST · строки 846–851

```
845 Захват лямбды — [WeakWatcher = Watcher->AsWeak()]
847 Если (TSharedPtr<FPIEShutdownWatcher> Pinned = WeakWatcher.Pin())
849   Записывает в Pinned->bShutdownFired значение true
```

<a id="sym-334046"></a>

## __anon57e8564c0511::FPIEShutdownWatcher::Start::__anon57e8564c0902

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 855 · function

```
__anon57e8564c0511::FPIEShutdownWatcher::Start::__anon57e8564c0902(float)
```

Лямбда AST · строки 855–862

```
854 Захват лямбды — [This = Watcher.ToSharedPtr()]
856 Объявляет — bool bContinue = This->OnTick();
857 Если (!bContinue)
859   Вызывает This.Reset()
861 Возвращает bContinue
```

<a id="sym-334047"></a>

## __anon57e8564c0511::FPIEShutdownWatcher::OnTick

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 867 · function

```
bool __anon57e8564c0511::FPIEShutdownWatcher::OnTick()
```

AST · строки 867–880

```
869 Если (bShutdownFired)
871   Вызывает Result->SetCompleted()
872   Возвращает false
874 Если (FPlatformTime::Seconds() - RequestTime > TimeoutSeconds)
876   Вызывает Result->SetError(TEXT("Timed out waiting for PIE to stop."))
877   Возвращает false
879 Возвращает true
```

<a id="sym-334048"></a>

## __anon57e8564c0511::StartPlaySession

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 895 · function

```
void __anon57e8564c0511::StartPlaySession(TNotNull<UToolCallAsyncResultVoid * > Result,const FPIESessionOptions & Options)
```

AST с фрагментами · строки 895–945

```
897 Вызывает FPIEStartupWatcher::Start(Result, /*WarmupSeconds=*/FMath::Max(0.f, Options.WarmupSeconds), /*TimeoutSeconds=*/30.0)
899 Объявляет — FRequestPlaySessionParams Params;
900 Записывает в Params.SessionDestination значение EPlaySessionDestinationType::InProcess
901 Записывает в Params.WorldType значение Options.bSimulate ? EPlaySessionWorldType::SimulateInEditor : EPlaySessionWorldType::PlayInEditor
906 Если (Options.StartTransform.IsSet())
908   Записывает в Params.StartLocation значение Options.StartTransform->GetLocation()
909   Записывает в Params.StartRotation значение Options.StartTransform->Rotator()
915 Объявляет — TSharedPtr<IAssetViewport> ActiveLevelViewport;
916 Если (FModuleManager::Get().IsModuleLoaded(TEXT("LevelEditor")))
918   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
920   Записывает в ActiveLevelViewport значение LevelEditorModule.GetFirstActiveViewport()
923 Выбор ветви — switch (Options.PlayMode.GetValue())
925   Ветка PlayMode_InEditorFloating
927     Выходит из ближайшего цикла или switch — break;
929   Ветка PlayMode_InNewProcess
930   Ветка PlayMode_InMobilePreview
931   Ветка PlayMode_InVR
932   Ветка PlayMode_QuickLaunch
933     Вызывает UE_LOG(LogEditorToolset, Warning, TEXT("Requested play mode is out-of-process and incompatible with ") TEXT("this tool (the watcher needs in-process PIE). Falling back to Play In Viewport."))
936   Ветка default
937     Если (ActiveLevelViewport.IsValid())
939       Записывает в Params.DestinationSlateViewport значение ActiveLevelViewport
941     Выходит из ближайшего цикла или switch — break;
944 Вызывает GEditor->RequestPlaySession(Params)
```

<a id="sym-334049"></a>

## UEditorAppToolset::StartPIE

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 948 · function

```
UToolCallAsyncResultVoid * UEditorAppToolset::StartPIE(const FPIESessionOptions & Options)
```

AST · строки 948–964

```
950 Объявляет — UToolCallAsyncResultVoid* Result = NewObject<UToolCallAsyncResultVoid>();
951 Если (!GEditor)
953   Вызывает Result->SetError(TEXT("Editor not found."))
954   Возвращает Result
956 Если (GEditor->PlayWorld)
958   Вызывает Result->SetError(TEXT("A play session is already running."))
959   Возвращает Result
962 Вызывает StartPlaySession(Result, Options)
963 Возвращает Result
```

<a id="sym-334050"></a>

## UEditorAppToolset::StopPIE

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 966 · function

```
UToolCallAsyncResultVoid * UEditorAppToolset::StopPIE()
```

AST · строки 966–983

```
968 Объявляет — UToolCallAsyncResultVoid* Result = NewObject<UToolCallAsyncResultVoid>();
969 Если (!GEditor)
971   Вызывает Result->SetError(TEXT("Editor not found."))
972   Возвращает Result
974 Если (!GEditor->PlayWorld)
976   Вызывает Result->SetError(TEXT("A play session is not currently running."))
977   Возвращает Result
980 Вызывает FPIEShutdownWatcher::Start(Result, /*TimeoutSeconds=*/30.0)
981 Вызывает GEditor->RequestEndPlayMap()
982 Возвращает Result
```

<a id="sym-334051"></a>

## UEditorAppToolset::IsPIERunning

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 985 · function

```
bool UEditorAppToolset::IsPIERunning()
```

AST · строки 985–988

```
987 Возвращает GEditor && GEditor->PlayWorld != nullptr
```

<a id="sym-334052"></a>

## __anon57e8564c0a11::GetAnnotationViewProjectionMatrix

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 1004 · function

```
TOptional<FMatrix> __anon57e8564c0a11::GetAnnotationViewProjectionMatrix(FEditorViewportClient * ViewportClient)
```

AST · строки 1004–1020

```
1006 Если (!ViewportClient || !ViewportClient->Viewport || !ViewportClient->GetScene())
1008   Возвращает {}
1011 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( ViewportClient->Viewport, ViewportClient->GetScene(), ViewportClient->EngineShowFlags));
1013 Объявляет — FSceneView* SceneView = ViewportClient->CalcSceneView(&ViewFamily);
1014 Если (!SceneView)
1016   Возвращает {}
1019 Возвращает SceneView->ViewMatrices.GetWorldToClip()
```

<a id="sym-334053"></a>

## __anon57e8564c0a11::IsManagementActor

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 1038 · function

```
bool __anon57e8564c0a11::IsManagementActor(AActor * Actor)
```

AST · строки 1038–1072

```
1040 Если (!Actor)
1042   Возвращает true
1045 Если (Actor->IsA<AInfo>())
1047   Возвращает true
1050 Объявляет — TArray<UPrimitiveComponent*> Primitives;
1051 Вызывает Actor->GetComponents<UPrimitiveComponent>(Primitives)
1052 Если (Primitives.IsEmpty())
1054   Возвращает true
1057 Объявляет — static const UClass* const ManagementClasses[] = { ALevelBounds::StaticClass(), ADefaultPhysicsVolume::StaticClass(), ASphereReflectionCapture::StaticClass(), AGroupActor::StaticClass(), ALevelScriptActor::StaticClass(), // Designer could attach a primitive; never user-meaningful regardless. };
1064 Перебор — for (const UClass* ManagementClass : ManagementClasses)
1066   Если (Actor->IsA(ManagementClass))
1068     Возвращает true
1071 Возвращает false
```

<a id="sym-334054"></a>

## UEditorAppToolset::CaptureViewport

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 1076 · function

```
FViewportCapture UEditorAppToolset::CaptureViewport(TOptional<FTransform> CaptureTransform,TOptional<FViewportAnnotationConfig> Annotations,bool bShowUI)
```

AST с фрагментами · строки 1076–1356

```
1081 Объявляет — using namespace UE::ToolsetRegistry::BitmapAnnotation;
1083 Объявляет — FViewportCapture Out;
1089 Объявляет — FEditorViewportClient* ViewportClient = GCurrentLevelEditingViewportClient;
1090 Если (!ViewportClient || !ViewportClient->Viewport)
1092   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("There is no current level camera."))
1093   Возвращает Out
1096 Объявляет — FViewport* Viewport = ViewportClient->Viewport;
1097 Объявляет — const FIntPoint Size = Viewport->GetSizeXY();
1098 Если (Size.X <= 0 || Size.Y <= 0)
1100   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Viewport has zero size."))
1101   Возвращает Out
1108 Объявляет — const FVector SavedLocation = ViewportClient->GetViewLocation();
1109 Объявляет — const FRotator SavedRotation = ViewportClient->GetViewRotation();
1110 Объявляет — const bool bSavedModeWidgets = ViewportClient->EngineShowFlags.ModeWidgets != 0;
1111 Объявляет — const bool bSavedSelectionOutline = ViewportClient->EngineShowFlags.SelectionOutline != 0;
1112 Объявляет — const bool bSavedSelection = ViewportClient->EngineShowFlags.Selection != 0;
1114 Объявляет — const bool bModifyTransform = CaptureTransform.IsSet();
1115 Объявляет — const bool bModifyShowFlags = !bShowUI;
1117 Если (bModifyTransform)
1119   Вызывает ViewportClient->SetViewLocation(CaptureTransform->GetLocation())
1120   Вызывает ViewportClient->SetViewRotation(CaptureTransform->Rotator())
1122 Если (bModifyShowFlags)
1124   Вызывает ViewportClient->EngineShowFlags.SetModeWidgets(false)
1125   Вызывает ViewportClient->EngineShowFlags.SetSelectionOutline(false)
1126   Вызывает ViewportClient->EngineShowFlags.SetSelection(false)
1129 Операция — ON_SCOPE_EXIT { if (bModifyTransform) { ViewportClient->SetViewLocation(SavedLocation); ViewportClient->SetViewRotation(SavedRotation); } if (bModifyShowFlags) { ViewportClient->EngineShowFlags.SetModeWidgets(bSavedModeWidgets); ViewportClient->EngineShowFlags.SetSelectionOutline(bSavedSelectionOutline); ViewportClient->EngineShowFlags.SetSelection(bSavedSelection); } }
1146 Если (bModifyTransform || bModifyShowFlags)
1148   Вызывает Viewport->Draw()
1151 Объявляет — TArray<FColor> Bitmap;
1152 Если (!GetViewportScreenShot(Viewport, Bitmap))
1154   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Failed to capture viewport framebuffer."))
1155   Возвращает Out
1160 Перебор — for (FColor& Pixel : Bitmap)
1162   Записывает в Pixel.A значение 255
1166 Записывает в Out.CameraLocation значение ViewportClient->GetViewLocation()
1167 Записывает в Out.CameraRotation значение ViewportClient->GetViewRotation()
1168 Записывает в Out.CameraFOV значение ViewportClient->ViewFOV
1171 Если (!Annotations.IsSet())
1173   Если (!Out.Image.SetFromBitmap(Bitmap, Size))
1175     Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Failed to encode viewport screenshot."))
1177   Возвращает Out
1180 Объявляет — const FViewportAnnotationConfig& Config = Annotations.GetValue();
1181 Записывает в Out.Grid.SpacingCm значение Config.GridSpacing
1182 Записывает в Out.Grid.ExtentCm значение Config.GridExtent
1183 Записывает в Out.Grid.Height значение Config.GridHeight
1187 Объявляет — FBitmapCanvas Canvas(Bitmap, Size);
1192 Объявляет — const TOptional<FMatrix> ViewProjOpt = GetAnnotationViewProjectionMatrix(ViewportClient);
1193 Если (!ViewProjOpt.IsSet())
1195   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Annotated viewport capture requires a renderable scene; none is available."))
1196   Возвращает Out
1198 Объявляет — const FMatrix& ViewProj = ViewProjOpt.GetValue();
1199 Объявляет — const FVector CamLoc = Out.CameraLocation;
1200 Объявляет — const FVector CamFwd = Out.CameraRotation.Vector();
1204 Если (Config.GridSpacing > 0.f)
1206   Вызывает DrawWorldGrid(Canvas, ViewProj, CamLoc, CamFwd, Config.GridSpacing, Config.GridExtent, Config.GridHeight, Config.MaxLabelDistance)
1212 Если (Config.MaxLabelDistance > 0.f)
1214   Объявляет — UWorld* World = GEditor ? GEditor->GetEditorWorldContext().World() : nullptr;
1215   Если (World)
1222     Операция — struct FActorEntry { FString Name; FString DisplayLabel; UClass* Class = nullptr; FVector WorldPos = FVector::ZeroVector; int32 ScreenX = 0; int32 ScreenY = 0; float Distance = 0.f; int32 TextScale = 1; }
1233     Объявляет — TArray<FActorEntry> Entries;
1235     Цикл — for (TActorIterator<AActor> It(World); It; ++It)
1237       Объявляет — AActor* Actor = *It;
1238       Если (!Actor || Actor->IsPendingKillPending() || Actor->IsHiddenEd())
1240         Переходит к следующей итерации — continue;
1242       Если (Actor->HasAnyFlags(RF_Transient))
1244         Переходит к следующей итерации — continue;
1247       Объявляет — UClass* ActorClass = Actor->GetClass();
1249       Если (Config.ClassFilter && !ActorClass->IsChildOf(Config.ClassFilter))
1251         Переходит к следующей итерации — continue;
1253       Если (IsManagementActor(Actor))
1255         Переходит к следующей итерации — continue;
1258       Объявляет — const FVector ActorLocation = Actor->GetActorLocation();
1259       Объявляет — const float Distance = FVector::Dist(CamLoc, ActorLocation);
1260       Если (Distance > Config.MaxLabelDistance)
1262         Переходит к следующей итерации — continue;
1265       Объявляет — int32 ScreenX, ScreenY;
1266       Если (!ProjectWorldToScreen(ActorLocation, ViewProj, Size, ScreenX, ScreenY))
1268         Переходит к следующей итерации — continue;
1271       Если (ScreenX < -100 || ScreenX >= Size.X + 100 || ScreenY < -50 || ScreenY >= Size.Y + 50)
1273         Переходит к следующей итерации — continue;
1279       Объявляет — const FString ActorName = Actor->GetName();
1280       Объявляет — FString DisplayLabel = Actor->GetActorLabel();
1281       Если (DisplayLabel.IsEmpty())
1283         Записывает в DisplayLabel значение ActorName
1285       Если (DisplayLabel.Len() > 30)
1287         Записывает в DisplayLabel значение DisplayLabel.Left(27) + TEXT("...")
1290       Объявляет — const FString PosStr = FString::Printf(TEXT(" @(%d,%d,%d)"), FMath::RoundToInt32(ActorLocation.X / 100.0), FMath::RoundToInt32(ActorLocation.Y / 100.0), FMath::RoundToInt32(ActorLocation.Z / 100.0));
1295       Объявляет — FActorEntry Entry;
1296       Записывает в Entry.Name значение ActorName
1297       Записывает в Entry.DisplayLabel значение DisplayLabel + PosStr
1298       Записывает в Entry.Class значение ActorClass
1299       Записывает в Entry.WorldPos значение ActorLocation
1300       Записывает в Entry.ScreenX значение ScreenX
1301       Записывает в Entry.ScreenY значение ScreenY
1302       Записывает в Entry.Distance значение Distance
1303       Записывает в Entry.TextScale значение (Distance < 2000.f) ? 2 : 1
1304       Вызывает Entries.Add(MoveTemp(Entry))
1308     Вызывает Entries.Sort([](const FActorEntry& A, const FActorEntry& B) { return A.Distance < B.Distance; })
1315     Если (Config.MaxLabels > 0 && Entries.Num() > Config.MaxLabels)
1317       Вызывает Entries.SetNum(Config.MaxLabels)
1321     Объявляет — TArray<FActorLabelCandidate> Candidates;
1322     Вызывает Candidates.Reserve(Entries.Num())
1323     Вызывает Out.LabeledActors.Reserve(Out.LabeledActors.Num() + Entries.Num())
1325     Перебор — for (const FActorEntry& Entry : Entries)
1327       Объявляет — FActorLabelCandidate Cand;
1328       Записывает в Cand.DisplayLabel значение Entry.DisplayLabel
1329       Записывает в Cand.ScreenX значение Entry.ScreenX
1330       Записывает в Cand.ScreenY значение Entry.ScreenY
1331       Записывает в Cand.TextScale значение Entry.TextScale
1332       Вызывает Candidates.Add(MoveTemp(Cand))
1334       Объявляет — FViewportLabel OutLabel;
1335       Записывает в OutLabel.Name значение Entry.Name
1336       Записывает в OutLabel.Label значение Entry.DisplayLabel
1337       Записывает в OutLabel.Class значение Entry.Class
1338       Записывает в OutLabel.ScreenPosition значение FIntPoint(Entry.ScreenX, Entry.ScreenY)
1339       Записывает в OutLabel.WorldLocation значение Entry.WorldPos
1340       Записывает в OutLabel.DistanceCm значение Entry.Distance
1341       Вызывает Out.LabeledActors.Add(MoveTemp(OutLabel))
1344     Вызывает DrawActorLabels(Canvas, Candidates)
1349 Если (!Out.Image.SetFromBitmap(Bitmap, Size))
1351   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Failed to encode annotated viewport screenshot."))
1352   Возвращает Out
1355 Возвращает Out
```

<a id="sym-334055"></a>

## UEditorAppToolset::CaptureViewport::__anon57e8564c0b02

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.cpp, строка 1309 · function

```
UEditorAppToolset::CaptureViewport::__anon57e8564c0b02(const FActorEntry& A, const FActorEntry& B)
```

Лямбда AST · строки 1309–1311

```
1308 Захват лямбды — []
1310 Возвращает A.Distance < B.Distance
```

<a id="sym-334056"></a>

## UEditorAppToolset::SearchCVars

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.h, строка 207 · prototype

```
FString UEditorAppToolset::SearchCVars(const FString & Name)
```

[Разбор связанной реализации](symbols-0335.md#sym-334020)

Комментарий исходника

```
Finds all console variables that contain a given name.
@param Name The partial or full name to search for.
@return A JSON dict with info about matching cvars.
```

<a id="sym-334057"></a>

## UEditorAppToolset::CaptureAssetImage

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.h, строка 216 · prototype

```
UToolCallAsyncResultImage * UEditorAppToolset::CaptureAssetImage(const FString & AssetPath)
```

[Разбор связанной реализации](symbols-0335.md#sym-334023)

Комментарий исходника

```
Renders a thumbnail for the specified asset (e.g. static meshes, skeletal meshes,
skeletons, animations, montages, materials, textures).
@param AssetPath The path to the asset, e.g. '/Game/Meshes/SM_Cube'.
@return An image of the asset.
```

<a id="sym-334058"></a>

## UEditorAppToolset::CaptureEditorImage

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.h, строка 223 · prototype

```
FToolsetImage UEditorAppToolset::CaptureEditorImage()
```

[Разбор связанной реализации](symbols-0335.md#sym-334039)

Комментарий исходника

```
Captures an image of the entire editor application as the user sees it.
@return An image of editor windows as they appear on the users' desktop.
```

<a id="sym-334059"></a>

## UEditorAppToolset::CaptureViewport

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.h, строка 246 · prototype

```
FViewportCapture UEditorAppToolset::CaptureViewport(TOptional<FTransform> CaptureTransform,TOptional<FViewportAnnotationConfig> Annotations,bool bShowUI=false)
```

[Разбор связанной реализации](symbols-0335.md#sym-334054)

Комментарий исходника

```
Captures the level viewport with optional annotations.

Annotations rendering overlays a projected 3D world-space grid plus
name + position labels on visible actors. The grid is drawn at a configurable
ground-plane Z and projected through the camera, with coordinate numbers at
intersections (shown in meters). Each labeled actor gets a crosshair at its
projected screen position with a leader-line callout placed to avoid overlap. This
gives a vision-capable agent spatial awareness: it can reference grid
coordinates to direct placement and identify scene contents by label.

@param CaptureTransform Optional pose to capture from. If unset, uses the viewport's
  current camera.
@param Annotations Optional annotation overlay configuration. Only use this when
  you need the information in order to perform spatial actions.
@param bShowUI If false (default), editor UI overlays such as transform gizmos and
  selection outlines are hidden in the captured image. Set true to capture exactly
  what's on screen, gizmos and all.
@return The captured image and associated metadata.
```

<a id="sym-334060"></a>

## UEditorAppToolset::GetSelectedActors

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.h, строка 256 · prototype

```
TArray<AActor * > UEditorAppToolset::GetSelectedActors()
```

[Разбор связанной реализации](symbols-0335.md#sym-334024)

Комментарий исходника

```
Gets the currently selected actors in the level editor.
@return A list of the currently selected actors.
```

<a id="sym-334061"></a>

## UEditorAppToolset::SelectActors

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.h, строка 263 · prototype

```
void UEditorAppToolset::SelectActors(const TArray<AActor * > & Actors)
```

[Разбор связанной реализации](symbols-0335.md#sym-334025)

Комментарий исходника

```
Selects the specified actors in the current scene.
@param Actors The actors to select.
```

<a id="sym-334062"></a>

## UEditorAppToolset::GetCameraTransform

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.h, строка 270 · prototype

```
FTransform UEditorAppToolset::GetCameraTransform()
```

[Разбор связанной реализации](symbols-0335.md#sym-334026)

Комментарий исходника

```
Returns the position and rotation of the level viewport camera.
@return The transform for the level viewport camera.
```

<a id="sym-334063"></a>

## UEditorAppToolset::SetCameraTransform

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.h, строка 277 · prototype

```
void UEditorAppToolset::SetCameraTransform(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0335.md#sym-334027)

Комментарий исходника

```
Sets the position and rotation of the level viewport camera.
@param Transform The transform to apply to the viewport camera.
```

<a id="sym-334064"></a>

## UEditorAppToolset::FocusOnActors

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.h, строка 285 · prototype

```
void UEditorAppToolset::FocusOnActors(const TArray<AActor * > & Actors)
```

[Разбор связанной реализации](symbols-0335.md#sym-334028)

Комментарий исходника

```
Repositions the level editor camera to focus on the specified actors.
Cannot be called while PIE is active.
@param Actors The actors to focus the level camera on.
```

<a id="sym-334065"></a>

## UEditorAppToolset::GetVisibleActors

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.h, строка 292 · prototype

```
TArray<AActor * > UEditorAppToolset::GetVisibleActors()
```

[Разбор связанной реализации](symbols-0335.md#sym-334029)

Комментарий исходника

```
Returns all actors in the current level whose bounds intersect the viewport frustum.
@return The actors that are at least partially in view.
```

<a id="sym-334066"></a>

## UEditorAppToolset::WorldPosToScreenCoords

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.h, строка 300 · prototype

```
FVector2D UEditorAppToolset::WorldPosToScreenCoords(FVector Position)
```

[Разбор связанной реализации](symbols-0335.md#sym-334030)

Комментарий исходника

```
Converts a world-space position into normalized screen space based on the editor viewport camera.
@param Position The world space position to convert.
@return The normalized screen-space coordinates for the position if it is in view.
```

<a id="sym-334067"></a>

## UEditorAppToolset::ScreenCoordsToWorld

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.h, строка 309 · prototype

```
FVector UEditorAppToolset::ScreenCoordsToWorld(FVector2D Coords,float TraceDistance=100000.f)
```

[Разбор связанной реализации](symbols-0335.md#sym-334031)

Комментарий исходника

```
Finds the world position of the nearest solid object at a given set of normalized view space coords.
@param Coords The normalized screen-space coordinates to trace from.
@param TraceDistance The maximum distance to trace within the scene.
@return The world-space coordinates of the intersection point.
```

<a id="sym-334068"></a>

## UEditorAppToolset::GetSelectedAssets

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.h, строка 316 · prototype

```
TArray<FString> UEditorAppToolset::GetSelectedAssets()
```

[Разбор связанной реализации](symbols-0335.md#sym-334032)

Комментарий исходника

```
Gets the list of assets selected in the content browser.
@return A list of package paths to the assets selected in the content browser.
```

<a id="sym-334069"></a>

## UEditorAppToolset::SelectAssets

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.h, строка 324 · prototype

```
UToolCallAsyncResultVoid * UEditorAppToolset::SelectAssets(const TArray<FString> & AssetPaths)
```

[Разбор связанной реализации](symbols-0335.md#sym-334033)

Комментарий исходника

```
Selects the specified assets in the content browser.
Completes once the content browser has applied the selection.
@param AssetPaths The package paths of the assets to select.
```

<a id="sym-334070"></a>

## UEditorAppToolset::GetContentBrowserPath

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.h, строка 331 · prototype

```
FString UEditorAppToolset::GetContentBrowserPath()
```

[Разбор связанной реализации](symbols-0335.md#sym-334035)

Комментарий исходника

```
Gets the current path of the active content browser.
@return The path to the folder currently shown in the content browser.
```

<a id="sym-334071"></a>

## UEditorAppToolset::SetContentBrowserPath

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.h, строка 338 · prototype

```
void UEditorAppToolset::SetContentBrowserPath(const FString & Path)
```

[Разбор связанной реализации](symbols-0335.md#sym-334036)

Комментарий исходника

```
Navigates the active content browser to the specified folder path.
@param Path The internal path to navigate to, e.g. '/Game/Meshes'.
```

<a id="sym-334072"></a>

## UEditorAppToolset::OpenEditorForAsset

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.h, строка 345 · prototype

```
void UEditorAppToolset::OpenEditorForAsset(const FString & AssetPath)
```

[Разбор связанной реализации](symbols-0335.md#sym-334037)

Комментарий исходника

```
Opens an asset editor for the specified asset.
@param AssetPath The path to the asset to open, e.g. '/Game/Meshes/SM_Cube'.
```

<a id="sym-334073"></a>

## UEditorAppToolset::GetOpenAssets

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.h, строка 352 · prototype

```
TArray<FString> UEditorAppToolset::GetOpenAssets()
```

[Разбор связанной реализации](symbols-0335.md#sym-334038)

Комментарий исходника

```
Gets the list of assets currently open in asset editors.
@return A list of package paths to the assets open in asset editors.
```

<a id="sym-334074"></a>

## UEditorAppToolset::StartPIE

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.h, строка 365 · prototype

```
UToolCallAsyncResultVoid * UEditorAppToolset::StartPIE(const FPIESessionOptions & Options)
```

[Разбор связанной реализации](symbols-0335.md#sym-334049)

Комментарий исходника

```
Starts a Play-In-Editor or Simulate-In-Editor session using the current level.
Completes after the engine fires PostPIEStarted (session fully started,
BeginPlay called) and Options.WarmupSeconds have elapsed, giving project-
specific initialization (services, authentication, plugin warmup) time to
settle before the agent inspects state or logs.
Raises an error if a play session is already running.
@param Options Session configuration: PIE vs Simulate, play mode, optional
  spawn transform override, warmup duration. See FPIESessionOptions.
```

<a id="sym-334075"></a>

## UEditorAppToolset::StopPIE

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.h, строка 372 · prototype

```
UToolCallAsyncResultVoid * UEditorAppToolset::StopPIE()
```

[Разбор связанной реализации](symbols-0335.md#sym-334050)

Комментарий исходника

```
Stops the currently running play session (PIE or Simulate).
Raises an error if no play session is running.
```

<a id="sym-334076"></a>

## UEditorAppToolset::IsPIERunning

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.h, строка 379 · prototype

```
bool UEditorAppToolset::IsPIERunning()
```

[Разбор связанной реализации](symbols-0335.md#sym-334051)

Комментарий исходника

```
Returns whether a Play In Editor session is currently running.
@return True if PIE is active, false otherwise.
```

<a id="sym-334077"></a>

## UEditorAppToolset::CVarToJson

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorAppToolset.h, строка 382 · prototype

```
TSharedPtr<FJsonObject> UEditorAppToolset::CVarToJson(IConsoleObject * CVar)
```

[Разбор связанной реализации](symbols-0335.md#sym-334022)

<a id="sym-334078"></a>

## FEditorToolsetModule::StartupModule

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorToolsetModule.cpp, строка 13 · function

```
void FEditorToolsetModule::StartupModule()
```

AST · строки 13–17

```
15 Вызывает UToolsetRegistry::RegisterToolsetClass(UEditorAppToolset::StaticClass())
16 Вызывает UToolsetRegistry::RegisterToolsetClass(ULogsToolset::StaticClass())
```

<a id="sym-334079"></a>

## FEditorToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/EditorToolsetModule.cpp, строка 19 · function

```
void FEditorToolsetModule::ShutdownModule()
```

AST · строки 19–23

```
21 Вызывает UToolsetRegistry::UnregisterToolsetClass(ULogsToolset::StaticClass())
22 Вызывает UToolsetRegistry::UnregisterToolsetClass(UEditorAppToolset::StaticClass())
```

<a id="sym-334080"></a>

## __anonde5f3d790111::__anonde5f3d790202

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/LogsToolset.cpp, строка 27 · function

```
__anonde5f3d790111::__anonde5f3d790202()
```

Лямбда AST · строки 27–34

```
26 Захват лямбды — []
28 Объявляет — TArray<FString> Result;
29 Цикл — for (int32 i = ELogVerbosity::NoLogging; i < ELogVerbosity::NumVerbosity; ++i)
31   Вызывает Result.Add(ToString(static_cast<ELogVerbosity::Type>(i)))
33 Возвращает Result
```

<a id="sym-334081"></a>

## __anonde5f3d790111::FLineCapture::Serialize

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/LogsToolset.cpp, строка 49 · function

```
void __anonde5f3d790111::FLineCapture::Serialize(const TCHAR * V,ELogVerbosity::Type,const FName &)
```

AST · строки 49–53

```
52 Вызывает Lines.Add(FString(V))
```

<a id="sym-334082"></a>

## ULogsToolset::GetLogEntries

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/LogsToolset.cpp, строка 57 · function

```
TArray<FString> ULogsToolset::GetLogEntries(const FString & Category,const FString & Pattern,int32 MaxEntries)
```

AST · строки 57–114

```
60 Если (!Category.IsEmpty())
62   Объявляет — const TArray<FString> Known = GetLogCategories(Category);
63   Объявляет — const bool bExists = Known.ContainsByPredicate([&Category](const FString& C) { return C.Equals(Category, ESearchCase::IgnoreCase); });
67   Если (!bExists)
69     Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("Log category '%s' not found."), *Category))
71     Возвращает {}
75 Объявляет — const FRegexPattern CategoryRegex(CategoryPatternStr);
76 Объявляет — TOptional<FRegexPattern> PatternRegex;
77 Если (!Pattern.IsEmpty())
79   Вызывает PatternRegex.Emplace(Pattern, ERegexPatternFlags::CaseInsensitive)
82 Объявляет — TArray<FString> Results;
84 Перебор — for (const FString& Line : ReadLogLines())
86   Если (!Category.IsEmpty())
88     Объявляет — FRegexMatcher Matcher(CategoryRegex, Line);
89     Если (!Matcher.FindNext() || !Matcher.GetCaptureGroup(1).Equals(Category, ESearchCase::IgnoreCase))
92       Переходит к следующей итерации — continue;
96   Если (PatternRegex.IsSet())
98     Объявляет — FRegexMatcher Matcher(*PatternRegex, Line);
99     Если (!Matcher.FindNext())
101       Переходит к следующей итерации — continue;
105   Вызывает Results.Add(Line)
108 Если (MaxEntries > 0 && Results.Num() > MaxEntries)
110   Вызывает Results.RemoveAt(0, Results.Num() - MaxEntries)
113 Возвращает Results
```

<a id="sym-334083"></a>

## ULogsToolset::GetLogEntries::__anonde5f3d790302

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/LogsToolset.cpp, строка 64 · function

```
ULogsToolset::GetLogEntries::__anonde5f3d790302(const FString& C)
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — [&Category]
65 Возвращает C.Equals(Category, ESearchCase::IgnoreCase)
```

<a id="sym-334084"></a>

## ULogsToolset::GetLogCategories

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/LogsToolset.cpp, строка 116 · function

```
TArray<FString> ULogsToolset::GetLogCategories(const FString & Filter)
```

AST · строки 116–143

```
124 Объявляет — FLineCapture Capture;
125 Объявляет — const FString Command = Filter.IsEmpty() ? TEXT("log list") : FString::Printf(TEXT("log list %s"), *Filter);
128 Вызывает FSelfRegisteringExec::StaticExec(nullptr, *Command, Capture)
130 Объявляет — TArray<FString> Categories;
131 Перебор — for (const FString& Line : Capture.Lines)
133   Объявляет — TArray<FString> Parts;
134   Вызывает Line.TrimEnd().ParseIntoArrayWS(Parts)
135   Если (Parts.Num() > 0)
137     Вызывает Categories.Add(Parts[0])
141 Вызывает Categories.Sort()
142 Возвращает Categories
```

<a id="sym-334085"></a>

## ULogsToolset::GetVerbosity

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/LogsToolset.cpp, строка 145 · function

```
FString ULogsToolset::GetVerbosity(const FString & Category)
```

AST · строки 145–172

```
147 Если (Category.IsEmpty())
149   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Category cannot be empty."))
150   Возвращает FString()
155 Объявляет — FLineCapture Capture;
156 Вызывает FSelfRegisteringExec::StaticExec( nullptr, *FString::Printf(TEXT("log list %s"), *Category), Capture)
159 Перебор — for (const FString& Line : Capture.Lines)
161   Объявляет — TArray<FString> Parts;
162   Вызывает Line.TrimEnd().ParseIntoArrayWS(Parts)
163   Если (Parts.Num() >= 2 && Parts[0].Equals(Category, ESearchCase::IgnoreCase))
165     Возвращает Parts[1]
169 Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("Log category '%s' not found."), *Category))
171 Возвращает FString()
```

<a id="sym-334086"></a>

## ULogsToolset::SetVerbosity

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/LogsToolset.cpp, строка 174 · function

```
void ULogsToolset::SetVerbosity(const FString & Category,const FString & Verbosity)
```

AST · строки 174–199

```
176 Если (Category.IsEmpty())
178   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Category cannot be empty."))
179   Завершает вызов без значения
182 Объявляет — const bool bValid = ValidVerbosities.ContainsByPredicate( [&Verbosity](const FString& V) { return V.Equals(Verbosity, ESearchCase::IgnoreCase); });
188 Если (!bValid)
190   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("'%s' is not a valid verbosity level. Use one of: %s"), *Verbosity, *FString::Join(ValidVerbosities, TEXT(", "))))
193   Завершает вызов без значения
196 Объявляет — FOutputDeviceNull Null;
197 Вызывает FSelfRegisteringExec::StaticExec( nullptr, *FString::Printf(TEXT("log %s %s"), *Category, *Verbosity), Null)
```

<a id="sym-334087"></a>

## ULogsToolset::SetVerbosity::__anonde5f3d790402

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/LogsToolset.cpp, строка 184 · function

```
ULogsToolset::SetVerbosity::__anonde5f3d790402(const FString& V)
```

Лямбда AST · строки 184–186

```
183 Захват лямбды — [&Verbosity]
185 Возвращает V.Equals(Verbosity, ESearchCase::IgnoreCase)
```

<a id="sym-334088"></a>

## ULogsToolset::GetLogFilePath

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/LogsToolset.cpp, строка 201 · function

```
FString ULogsToolset::GetLogFilePath()
```

AST · строки 201–213

```
203 Объявляет — const FString AbsLogPath = FPaths::ConvertRelativePathToFull( FPlatformOutputDevices::GetAbsoluteLogFilename());
205 Если (!AbsLogPath.IsEmpty() && IFileManager::Get().FileExists(*AbsLogPath))
207   Возвращает AbsLogPath
210 Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("Log file not found: %s"), *AbsLogPath))
212 Возвращает FString()
```

<a id="sym-334089"></a>

## ULogsToolset::ReadLogLines

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/LogsToolset.cpp, строка 215 · function

```
TArray<FString> ULogsToolset::ReadLogLines()
```

AST · строки 215–236

```
217 Объявляет — const FString LogFilePath = GetLogFilePath();
218 Если (LogFilePath.IsEmpty())
220   Возвращает {}
223 Объявляет — FString Content;
224 Если (!FFileHelper::LoadFileToString(Content, *LogFilePath, FFileHelper::EHashOptions::None, FILEREAD_AllowWrite))
227   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("Failed to read log file: %s"), *LogFilePath))
229   Возвращает {}
232 Объявляет — TArray<FString> Lines;
233 Вызывает Content.ParseIntoArrayLines(Lines, /*bCullEmpty=*/false)
234 Вызывает Lines.RemoveAll([](const FString& Line) { return Line.TrimEnd().IsEmpty(); })
235 Возвращает Lines
```

<a id="sym-334090"></a>

## ULogsToolset::ReadLogLines::__anonde5f3d790502

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/LogsToolset.cpp, строка 234 · function

```
ULogsToolset::ReadLogLines::__anonde5f3d790502(const FString& Line)
```

Лямбда AST · строки 234–234

```
234 Захват лямбды — []
234 Возвращает Line.TrimEnd().IsEmpty()
```

<a id="sym-334091"></a>

## ULogsToolset::GetLogEntries

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/LogsToolset.h, строка 29 · prototype

```
TArray<FString> ULogsToolset::GetLogEntries(const FString & Category=TEXT (""),const FString & Pattern=TEXT (""),int32 MaxEntries=1000)
```

[Разбор связанной реализации](symbols-0335.md#sym-334082)

Комментарий исходника

```
Returns log entries from the current session's log file.
@param Category If non-empty, only returns entries from this log category (e.g. "LogTemp").
@param Pattern If non-empty, only returns entries whose text matches this regular
  expression.
@param MaxEntries Maximum number of entries to return, taken from the end of the log.
  Pass 0 for no limit. Defaults to 1000.
@return A list of matching log entries in chronological order.
```

<a id="sym-334092"></a>

## ULogsToolset::GetLogCategories

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/LogsToolset.h, строка 39 · prototype

```
TArray<FString> ULogsToolset::GetLogCategories(const FString & Filter=TEXT (""))
```

[Разбор связанной реализации](symbols-0335.md#sym-334084)

Комментарий исходника

```
Returns a sorted list of registered log categories.
@param Filter If non-empty, only returns categories whose name contains this
  substring.
@return A sorted list of log category names (e.g. ["LogBlueprint", "LogTemp"]).
```

<a id="sym-334093"></a>

## ULogsToolset::GetVerbosity

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/LogsToolset.h, строка 49 · prototype

```
FString ULogsToolset::GetVerbosity(const FString & Category)
```

[Разбор связанной реализации](symbols-0335.md#sym-334085)

Комментарий исходника

```
Returns the current verbosity level for a log category.
@param Category The log category name, e.g. "LogTemp".
@return The verbosity level as a string: one of "NoLogging", "Fatal", "Error",
  "Warning", "Display", "Log", "Verbose", or "VeryVerbose". Raises a script error
  if the category is not found.
```

<a id="sym-334094"></a>

## ULogsToolset::SetVerbosity

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/LogsToolset.h, строка 58 · prototype

```
void ULogsToolset::SetVerbosity(const FString & Category,const FString & Verbosity)
```

[Разбор связанной реализации](symbols-0335.md#sym-334086)

Комментарий исходника

```
Sets the verbosity level for a log category.
@param Category The log category name, e.g. "LogTemp".
@param Verbosity The verbosity level: one of "NoLogging", "Fatal", "Error",
  "Warning", "Display", "Log", "Verbose", or "VeryVerbose".
```

<a id="sym-334095"></a>

## ULogsToolset::GetLogFilePath

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/LogsToolset.h, строка 61 · prototype

```
FString ULogsToolset::GetLogFilePath()
```

[Разбор связанной реализации](symbols-0335.md#sym-334088)

<a id="sym-334096"></a>

## ULogsToolset::ReadLogLines

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/LogsToolset.h, строка 62 · prototype

```
TArray<FString> ULogsToolset::ReadLogLines()
```

[Разбор связанной реализации](symbols-0335.md#sym-334089)

<a id="sym-334097"></a>

## __anonf3dcb50e0111::ParseJsonObject

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 32 · function

```
TSharedPtr<FJsonObject> __anonf3dcb50e0111::ParseJsonObject(const FString & JsonString)
```

AST · строки 32–42

```
34 Объявляет — TSharedPtr<FJsonObject> JsonObject;
35 Если (JsonString.IsEmpty())
37   Возвращает nullptr
39 Объявляет — const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(JsonString);
40 Вызывает FJsonSerializer::Deserialize(Reader, JsonObject)
41 Возвращает JsonObject
```

<a id="sym-334098"></a>

## __anonf3dcb50e0111::FCVarTestFixture::FCVarTestFixture

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 47 · function

```
__anonf3dcb50e0111::FCVarTestFixture::FCVarTestFixture(const CVarTypeT & InitialValue)
```

AST · строки 47–52

```
47 Инициализирует — : CVarNamespace(TEXT("toolset.")), CVarName(FString::Printf(TEXT("%stest.TestString"), *CVarNamespace)), CVar(*CVarName, InitialValue, TEXT("A test cvar."))
51 Пустое тело функции.
```

<a id="sym-334099"></a>

## __anonf3dcb50e0111::FCVarTestFixture::FindCVarJsonData

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 54 · function

```
TSharedPtr<FJsonObject> __anonf3dcb50e0111::FCVarTestFixture::FindCVarJsonData() const
```

AST · строки 54–65

```
56 Объявляет — TSharedPtr<FJsonObject> CVarJsonData = ParseJsonObject(UEditorAppToolset::SearchCVars(CVarNamespace));
58 Если (!CVarJsonData)
60   Возвращает nullptr
62 Объявляет — const TSharedPtr<FJsonObject>* CommandJson = nullptr;
63 Вызывает CVarJsonData->TryGetObjectField(CVarName, CommandJson)
64 Возвращает CommandJson ? *CommandJson : nullptr
```

<a id="sym-334100"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 75 · function

```
FEditorAppToolsetSpec,"AI.Toolsets.EditorToolset.EditorAppToolsetSpec",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter END_DEFINE_SPEC(FEditorAppToolsetSpec)
```

Границы Ctags с фрагментами · строки 75–632

```
79 Вызывает It(TEXT("Can find a bool cvar"), [this]() { FCVarTestFixture<bool> Fixture(true); TSharedPtr<FJsonObject> CommandJson = Fixture.FindCVarJsonData(); TestTrue("CVar", CommandJson.IsValid()); if (!CommandJson) { return; } TestEqual("CVar", CommandJson->GetStringField( FString(TEXT("help"))), Fixture.CVar->GetHelp()); bool Value = false; TestTrue("CVar", CommandJson->TryGetBoolField( FString(TEXT("value")), Value)); TestEqual("CVar", Value, Fixture.CVar->AsVariable()->GetBool()); })
96 Вызывает It(TEXT("Can find an int cvar"), [this]() { FCVarTestFixture<int> Fixture(5); TSharedPtr<FJsonObject> CommandJson = Fixture.FindCVarJsonData(); TestTrue("CVar", CommandJson.IsValid()); if (!CommandJson) { return; } TestEqual("CVar", CommandJson->GetStringField( FString(TEXT("help"))), Fixture.CVar->GetHelp()); int32 Value = 0; TestTrue("CVar", CommandJson->TryGetNumberField(FString(TEXT("value")), Value)); TestEqual("CVar", Value, Fixture.CVar->AsVariable()->GetInt()); })
112 Вызывает It(TEXT("Can find an float cvar"), [this]() { FCVarTestFixture<float> Fixture(5.0); TSharedPtr<FJsonObject> CommandJson = Fixture.FindCVarJsonData(); TestTrue("CVar", CommandJson.IsValid()); if (!CommandJson) { return; } TestEqual("CVar", CommandJson->GetStringField( FString(TEXT("help"))), Fixture.CVar->GetHelp()); float Value = 0; TestTrue("CVar", CommandJson->TryGetNumberField( FString(TEXT("value")), Value)); TestEqual("CVar", Value, Fixture.CVar->AsVariable()->GetFloat()); })
129 Вызывает It(TEXT("Can find an string cvar"), [this]() { FCVarTestFixture<FString> Fixture(TEXT("testy")); TSharedPtr<FJsonObject> CommandJson = Fixture.FindCVarJsonData(); TestTrue("CVar", CommandJson.IsValid()); if (!CommandJson) { return; } TestEqual("CVar", CommandJson->GetStringField( FString(TEXT("help"))), Fixture.CVar->GetHelp()); FString Value; TestTrue("CVar", CommandJson->TryGetStringField( FString(TEXT("value")), Value)); TestEqual("CVar", Value, Fixture.CVar->AsVariable()->GetString()); })
146 Вызывает It(TEXT("Can get default values from cvars"), [this]() { IConsoleManager& ConsoleManager = IConsoleManager::Get(); FString CVarName(TEXT("toolset.test.TestBit")); static uint8 Force0Mask[1] = { 0 }; static uint8 Force1Mask[1] = { 0 }; const uint32 BitNumber = 0; IConsoleVariable* CVar = ConsoleManager.RegisterConsoleVariableBitRef( *CVarName, TEXT("MyFlag"), BitNumber, Force0Mask, Force1Mask, TEXT("Test")); TestTrue("CVar", !UEditorAppToolset::SearchCVars(CVarName).IsEmpty()); ConsoleManager.UnregisterConsoleObject(CVar); })
160 Вызывает It(TEXT("Skips disabled cvar"), [this]() { FString CVarName(TEXT("toolset.test.TestDisabled")); TAutoConsoleVariable<bool> CVar(*CVarName, true, TEXT("A disabled cvar."), ECVF_Unregistered); FString CVarJsonString = UEditorAppToolset::SearchCVars(CVarName); TSharedPtr<FJsonObject> CVarJsonData = ParseJsonObject(CVarJsonString); TestTrue("CVar", CVarJsonData.IsValid()); TestEqual("CVar", CVarJsonData->Values.Num(), 0); })
172 Вызывает It(TEXT("CaptureAssetImage returns an error for a non-existent asset"), [this]() { UToolCallAsyncResultImage* Result = UEditorAppToolset::CaptureAssetImage( TEXT("/Game/NonExistent/DoesNotExist.DoesNotExist")); if (TestNotNull(TEXT("Result"), Result) || !Result) return; // Error is set synchronously before CaptureAssetImage returns. TestTrue("Complete", Result->bIsComplete); TestFalse("Error is set", Result->Error.IsEmpty()); })
182 Вызывает It(TEXT("CaptureAssetImage renders a thumbnail for a static mesh"), [this]() { if (!FApp::CanEverRender()) { // Rendering is disabled; skipping thumbnail test. return; } UToolCallAsyncResultImage* Result = UEditorAppToolset::CaptureAssetImage( TEXT("/Engine/BasicShapes/Cube.Cube")); if (!TestNotNull("Result", Result)) { return; } TStrongObjectPtr<UToolCallAsyncResultImage> StrongResult(Result); AddCommand(new FFunctionLatentCommand( [this, StrongResult]() mutable -> bool { if (!StrongResult->bIsComplete) { return false; // not done yet } TestTrue("No error", StrongResult->Error.IsEmpty()); TestFalse("Has image data", StrongResult->Value.Data.IsEmpty()); TestEqual("MIME type", StrongResult->Value.MimeType, FString(TEXT("image/png"))); return true; // done })); })
214 Вызывает It(TEXT("CaptureAssetImage errors when given the current level path"), [this]() { UWorld* EditorWorld = GEditor ? GEditor->GetEditorWorldContext().World() : nullptr; if (!EditorWorld) { AddInfo(TEXT("Skipped: no editor world available.")); return; } const FString CurrentLevelPath = EditorWorld->GetOutermost()->GetName(); UToolCallAsyncResultImage* Result = UEditorAppToolset::CaptureAssetImage(CurrentLevelPath); if (!TestNotNull("Result", Result)) { return; } // Error is set synchronously: levels are not supported by CaptureAssetImage. TestTrue("Complete", Result->bIsComplete); TestTrue( FString::Printf(TEXT("Error mentions CaptureViewport: '%s'"), *Result->Error), Result->Error.Contains(TEXT("CaptureViewport"))); })
237 Вызывает It(TEXT("CaptureEditorImage screenshots the entire editor window"), [this]() { if (GIsBuildMachine || !FApp::CanEverRender() || !GCurrentLevelEditingViewportClient) { AddInfo(TEXT("Skipped: requires an interactive level viewport (GCurrentLevelEditingViewportClient).")); return; } FToolsetImage Result = UEditorAppToolset::CaptureEditorImage(); TestFalse("Has image data", Result.Data.IsEmpty()); TestEqual("MIME type", Result.MimeType, FString(TEXT("image/png"))); })
250 Вызывает It(TEXT("CaptureViewport returns a PNG with no annotations when no config is provided"), [this]() { // Reads from the current level viewport client. Skip on build machines / headless // runs where GCurrentLevelEditingViewportClient is not set up. if (GIsBuildMachine || !FApp::CanEverRender() || !GCurrentLevelEditingViewportClient) { AddInfo(TEXT("Skipped: requires an interactive level viewport (GCurrentLevelEditingViewportClient).")); return; } FViewportCapture Result = UEditorAppToolset::CaptureViewport({}, {}); TestFalse("Has image data", Result.Image.Data.IsEmpty()); TestEqual("MIME type", Result.Image.MimeType, FString(TEXT("image/png"))); TestTrue("Camera FOV populated", Result.CameraFOV > 0.f); // Annotation fields stay at their defaults when no config was provided. TestEqual("Grid spacing default", Result.Grid.SpacingCm, 0.f); TestEqual("Grid extent default", Result.Grid.ExtentCm, 0.f); TestEqual("LabeledActors empty", Result.LabeledActors.Num(), 0); })
271 Вызывает It(TEXT("CaptureViewport echoes grid metadata when annotations are configured"), [this]() { // Reads from the current level viewport client. Skip on build machines / headless // runs where GCurrentLevelEditingViewportClient is not set up. if (GIsBuildMachine || !FApp::CanEverRender() || !GCurrentLevelEditingViewportClient) { AddInfo(TEXT("Skipped: requires an interactive level viewport (GCurrentLevelEditingViewportClient).")); return; } FViewportAnnotationConfig Config; Config.GridSpacing = 500.f; Config.GridExtent = 5000.f; Config.GridHeight = 0.f; Config.MaxLabelDistance = 5000.f; FViewportCapture Result = UEditorAppToolset::CaptureViewport({}, Config); TestFalse("Has image data", Result.Image.Data.IsEmpty()); TestEqual("MIME type", Result.Image.MimeType, FString(TEXT("image/png"))); // Grid parameters are echoed back unchanged. TestEqual("Grid spacing echoed", Result.Grid.SpacingCm, 500.f); TestEqual("Grid extent echoed", Result.Grid.ExtentCm, 5000.f); TestEqual("Grid Height echoed", Result.Grid.Height, 0.f); })
297 Вызывает It(TEXT("CaptureViewport with CaptureTransform reflects the requested pose and restores the viewport camera"), [this]() { // Reads from the current level viewport client. Skip on build machines / headless // runs where GCurrentLevelEditingViewportClient is not set up. if (GIsBuildMachine || !FApp::CanEverRender() || !GCurrentLevelEditingViewportClient) { AddInfo(TEXT("Skipped: requires an interactive level viewport (GCurrentLevelEditingViewportClient).")); return; } const FVector OriginalLocation = GCurrentLevelEditingViewportClient->GetViewLocation(); const FRotator OriginalRotation = GCurrentLevelEditingViewportClient->GetViewRotation(); const FVector RequestedLocation(1234.5f, -678.9f, 250.f); const FRotator RequestedRotation(-15.f, 45.f, 0.f); FViewportCapture Result = UEditorAppToolset::CaptureViewport( FTransform(RequestedRotation, RequestedLocation), {}); // The captured image reports the requested pose, not the original viewport pose. TestFalse("Has image data", Result.Image.Data.IsEmpty()); TestEqual("CameraLocation reflects requested pose", Result.CameraLocation, RequestedLocation); TestEqual("CameraRotation pitch reflects requested pose", Result.CameraRotation.Pitch, RequestedRotation.Pitch); TestEqual("CameraRotation yaw reflects requested pose", Result.CameraRotation.Yaw, RequestedRotation.Yaw); // The live viewport camera is restored on the way out. TestEqual("Live ViewLocation restored", GCurrentLevelEditingViewportClient->GetViewLocation(), OriginalLocation); const FRotator RestoredRotation = GCurrentLevelEditingViewportClient->GetViewRotation(); TestEqual("Live ViewRotation pitch restored", RestoredRotation.Pitch, OriginalRotation.Pitch); TestEqual("Live ViewRotation yaw restored", RestoredRotation.Yaw, OriginalRotation.Yaw); })
331 Вызывает It(TEXT("GetSelectedActors and SelectActors round-trip"), [this]() { UWorld* World = GEditor ? GEditor->GetEditorWorldContext().World() : nullptr; if (!World) { return; } TArray<AActor*> OriginalSelection = UEditorAppToolset::GetSelectedActors(); AActor* TempActor = World->SpawnActor<AActor>(AActor::StaticClass()); if (!TestNotNull("TempActor", TempActor)) return; ON_SCOPE_EXIT { UEditorAppToolset::SelectActors(OriginalSelection); TempActor->Destroy(); }
350 Вызывает UEditorAppToolset::SelectActors({TempActor})
351 Вызывает TestTrue("TempActor is selected", UEditorAppToolset::GetSelectedActors().Contains(TempActor))
```

<a id="sym-334101"></a>

## END_DEFINE_SPEC::__anonf3dcb50e0202

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 80 · function

```
END_DEFINE_SPEC::__anonf3dcb50e0202()
```

Лямбда AST · строки 80–94

```
79 Захват лямбды — [this]
81 Объявляет — FCVarTestFixture<bool> Fixture(true);
82 Объявляет — TSharedPtr<FJsonObject> CommandJson = Fixture.FindCVarJsonData();
83 Вызывает TestTrue("CVar", CommandJson.IsValid())
84 Если (!CommandJson)
86   Завершает вызов без значения
88 Вызывает TestEqual("CVar", CommandJson->GetStringField( FString(TEXT("help"))), Fixture.CVar->GetHelp())
90 Объявляет — bool Value = false;
91 Вызывает TestTrue("CVar", CommandJson->TryGetBoolField( FString(TEXT("value")), Value))
93 Вызывает TestEqual("CVar", Value, Fixture.CVar->AsVariable()->GetBool())
```

<a id="sym-334102"></a>

## END_DEFINE_SPEC::__anonf3dcb50e0302

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 97 · function

```
END_DEFINE_SPEC::__anonf3dcb50e0302()
```

Лямбда AST · строки 97–110

```
96 Захват лямбды — [this]
98 Объявляет — FCVarTestFixture<int> Fixture(5);
99 Объявляет — TSharedPtr<FJsonObject> CommandJson = Fixture.FindCVarJsonData();
100 Вызывает TestTrue("CVar", CommandJson.IsValid())
101 Если (!CommandJson)
103   Завершает вызов без значения
105 Вызывает TestEqual("CVar", CommandJson->GetStringField( FString(TEXT("help"))), Fixture.CVar->GetHelp())
107 Объявляет — int32 Value = 0;
108 Вызывает TestTrue("CVar", CommandJson->TryGetNumberField(FString(TEXT("value")), Value))
109 Вызывает TestEqual("CVar", Value, Fixture.CVar->AsVariable()->GetInt())
```

<a id="sym-334103"></a>

## END_DEFINE_SPEC::__anonf3dcb50e0402

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 113 · function

```
END_DEFINE_SPEC::__anonf3dcb50e0402()
```

Лямбда AST · строки 113–127

```
112 Захват лямбды — [this]
114 Объявляет — FCVarTestFixture<float> Fixture(5.0);
115 Объявляет — TSharedPtr<FJsonObject> CommandJson = Fixture.FindCVarJsonData();
116 Вызывает TestTrue("CVar", CommandJson.IsValid())
117 Если (!CommandJson)
119   Завершает вызов без значения
121 Вызывает TestEqual("CVar", CommandJson->GetStringField( FString(TEXT("help"))), Fixture.CVar->GetHelp())
123 Объявляет — float Value = 0;
124 Вызывает TestTrue("CVar", CommandJson->TryGetNumberField( FString(TEXT("value")), Value))
126 Вызывает TestEqual("CVar", Value, Fixture.CVar->AsVariable()->GetFloat())
```

<a id="sym-334104"></a>

## END_DEFINE_SPEC::__anonf3dcb50e0502

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 130 · function

```
END_DEFINE_SPEC::__anonf3dcb50e0502()
```

Лямбда AST · строки 130–144

```
129 Захват лямбды — [this]
131 Объявляет — FCVarTestFixture<FString> Fixture(TEXT("testy"));
132 Объявляет — TSharedPtr<FJsonObject> CommandJson = Fixture.FindCVarJsonData();
133 Вызывает TestTrue("CVar", CommandJson.IsValid())
134 Если (!CommandJson)
136   Завершает вызов без значения
138 Вызывает TestEqual("CVar", CommandJson->GetStringField( FString(TEXT("help"))), Fixture.CVar->GetHelp())
140 Объявляет — FString Value;
141 Вызывает TestTrue("CVar", CommandJson->TryGetStringField( FString(TEXT("value")), Value))
143 Вызывает TestEqual("CVar", Value, Fixture.CVar->AsVariable()->GetString())
```

<a id="sym-334105"></a>

## END_DEFINE_SPEC::__anonf3dcb50e0602

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 147 · function

```
END_DEFINE_SPEC::__anonf3dcb50e0602()
```

Лямбда AST · строки 147–157

```
146 Захват лямбды — [this]
148 Объявляет — IConsoleManager& ConsoleManager = IConsoleManager::Get();
149 Объявляет — FString CVarName(TEXT("toolset.test.TestBit"));
150 Объявляет — static uint8 Force0Mask[1] = { 0 };
151 Объявляет — static uint8 Force1Mask[1] = { 0 };
152 Объявляет — const uint32 BitNumber = 0;
153 Объявляет — IConsoleVariable* CVar = ConsoleManager.RegisterConsoleVariableBitRef( *CVarName, TEXT("MyFlag"), BitNumber, Force0Mask, Force1Mask, TEXT("Test"));
155 Вызывает TestTrue("CVar", !UEditorAppToolset::SearchCVars(CVarName).IsEmpty())
156 Вызывает ConsoleManager.UnregisterConsoleObject(CVar)
```

<a id="sym-334106"></a>

## END_DEFINE_SPEC::__anonf3dcb50e0702

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 161 · function

```
END_DEFINE_SPEC::__anonf3dcb50e0702()
```

Лямбда AST · строки 161–168

```
160 Захват лямбды — [this]
162 Объявляет — FString CVarName(TEXT("toolset.test.TestDisabled"));
163 Объявляет — TAutoConsoleVariable<bool> CVar(*CVarName, true, TEXT("A disabled cvar."), ECVF_Unregistered);
164 Объявляет — FString CVarJsonString = UEditorAppToolset::SearchCVars(CVarName);
165 Объявляет — TSharedPtr<FJsonObject> CVarJsonData = ParseJsonObject(CVarJsonString);
166 Вызывает TestTrue("CVar", CVarJsonData.IsValid())
167 Вызывает TestEqual("CVar", CVarJsonData->Values.Num(), 0)
```

<a id="sym-334107"></a>

## END_DEFINE_SPEC::__anonf3dcb50e0802

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 173 · function

```
END_DEFINE_SPEC::__anonf3dcb50e0802()
```

Лямбда AST · строки 173–180

```
172 Захват лямбды — [this]
174 Объявляет — UToolCallAsyncResultImage* Result = UEditorAppToolset::CaptureAssetImage( TEXT("/Game/NonExistent/DoesNotExist.DoesNotExist"));
176 Если (TestNotNull(TEXT("Result"), Result) || !Result)
176   Завершает вызов без значения
178 Вызывает TestTrue("Complete", Result->bIsComplete)
179 Вызывает TestFalse("Error is set", Result->Error.IsEmpty())
```

<a id="sym-334108"></a>

## END_DEFINE_SPEC::__anonf3dcb50e0902

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 183 · function

```
END_DEFINE_SPEC::__anonf3dcb50e0902()
```

Лямбда AST · строки 183–212

```
182 Захват лямбды — [this]
184 Если (!FApp::CanEverRender())
187   Завершает вызов без значения
190 Объявляет — UToolCallAsyncResultImage* Result = UEditorAppToolset::CaptureAssetImage( TEXT("/Engine/BasicShapes/Cube.Cube"));
192 Если (!TestNotNull("Result", Result))
194   Завершает вызов без значения
197 Объявляет — TStrongObjectPtr<UToolCallAsyncResultImage> StrongResult(Result);
199 Вызывает AddCommand(new FFunctionLatentCommand( [this, StrongResult]() mutable -> bool { if (!StrongResult->bIsComplete) { return false; // not done yet } TestTrue("No error", StrongResult->Error.IsEmpty()); TestFalse("Has image data", StrongResult->Value.Data.IsEmpty()); TestEqual("MIME type", StrongResult->Value.MimeType, FString(TEXT("image/png"))); return true; // done }))
```

<a id="sym-334109"></a>

## END_DEFINE_SPEC::__anonf3dcb50e0902::__anonf3dcb50e0a02

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 201 · function

```
END_DEFINE_SPEC::__anonf3dcb50e0902::__anonf3dcb50e0a02()
```

Лямбда AST · строки 201–211

```
200 Захват лямбды — [this, StrongResult]
202 Если (!StrongResult->bIsComplete)
204   Возвращает false
206 Вызывает TestTrue("No error", StrongResult->Error.IsEmpty())
207 Вызывает TestFalse("Has image data", StrongResult->Value.Data.IsEmpty())
208 Вызывает TestEqual("MIME type", StrongResult->Value.MimeType, FString(TEXT("image/png")))
210 Возвращает true
```

<a id="sym-334110"></a>

## END_DEFINE_SPEC::__anonf3dcb50e0b02

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 215 · function

```
END_DEFINE_SPEC::__anonf3dcb50e0b02()
```

Лямбда AST · строки 215–235

```
214 Захват лямбды — [this]
216 Объявляет — UWorld* EditorWorld = GEditor ? GEditor->GetEditorWorldContext().World() : nullptr;
217 Если (!EditorWorld)
219   Вызывает AddInfo(TEXT("Skipped: no editor world available."))
220   Завершает вызов без значения
223 Объявляет — const FString CurrentLevelPath = EditorWorld->GetOutermost()->GetName();
224 Объявляет — UToolCallAsyncResultImage* Result = UEditorAppToolset::CaptureAssetImage(CurrentLevelPath);
226 Если (!TestNotNull("Result", Result))
228   Завершает вызов без значения
231 Вызывает TestTrue("Complete", Result->bIsComplete)
232 Вызывает TestTrue( FString::Printf(TEXT("Error mentions CaptureViewport: '%s'"), *Result->Error), Result->Error.Contains(TEXT("CaptureViewport")))
```

<a id="sym-334111"></a>

## END_DEFINE_SPEC::__anonf3dcb50e0c02

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 238 · function

```
END_DEFINE_SPEC::__anonf3dcb50e0c02()
```

Лямбда AST · строки 238–248

```
237 Захват лямбды — [this]
239 Если (GIsBuildMachine || !FApp::CanEverRender() || !GCurrentLevelEditingViewportClient)
241   Вызывает AddInfo(TEXT("Skipped: requires an interactive level viewport (GCurrentLevelEditingViewportClient)."))
242   Завершает вызов без значения
245 Объявляет — FToolsetImage Result = UEditorAppToolset::CaptureEditorImage();
246 Вызывает TestFalse("Has image data", Result.Data.IsEmpty())
247 Вызывает TestEqual("MIME type", Result.MimeType, FString(TEXT("image/png")))
```

<a id="sym-334112"></a>

## END_DEFINE_SPEC::__anonf3dcb50e0d02

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 251 · function

```
END_DEFINE_SPEC::__anonf3dcb50e0d02()
```

Лямбда AST · строки 251–269

```
250 Захват лямбды — [this]
254 Если (GIsBuildMachine || !FApp::CanEverRender() || !GCurrentLevelEditingViewportClient)
256   Вызывает AddInfo(TEXT("Skipped: requires an interactive level viewport (GCurrentLevelEditingViewportClient)."))
257   Завершает вызов без значения
260 Объявляет — FViewportCapture Result = UEditorAppToolset::CaptureViewport({}, {});
262 Вызывает TestFalse("Has image data", Result.Image.Data.IsEmpty())
263 Вызывает TestEqual("MIME type", Result.Image.MimeType, FString(TEXT("image/png")))
264 Вызывает TestTrue("Camera FOV populated", Result.CameraFOV > 0.f)
266 Вызывает TestEqual("Grid spacing default", Result.Grid.SpacingCm, 0.f)
267 Вызывает TestEqual("Grid extent default", Result.Grid.ExtentCm, 0.f)
268 Вызывает TestEqual("LabeledActors empty", Result.LabeledActors.Num(), 0)
```

<a id="sym-334113"></a>

## END_DEFINE_SPEC::__anonf3dcb50e0e02

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 272 · function

```
END_DEFINE_SPEC::__anonf3dcb50e0e02()
```

Лямбда AST · строки 272–295

```
271 Захват лямбды — [this]
275 Если (GIsBuildMachine || !FApp::CanEverRender() || !GCurrentLevelEditingViewportClient)
277   Вызывает AddInfo(TEXT("Skipped: requires an interactive level viewport (GCurrentLevelEditingViewportClient)."))
278   Завершает вызов без значения
281 Объявляет — FViewportAnnotationConfig Config;
282 Записывает в Config.GridSpacing значение 500.f
283 Записывает в Config.GridExtent значение 5000.f
284 Записывает в Config.GridHeight значение 0.f
285 Записывает в Config.MaxLabelDistance значение 5000.f
287 Объявляет — FViewportCapture Result = UEditorAppToolset::CaptureViewport({}, Config);
289 Вызывает TestFalse("Has image data", Result.Image.Data.IsEmpty())
290 Вызывает TestEqual("MIME type", Result.Image.MimeType, FString(TEXT("image/png")))
292 Вызывает TestEqual("Grid spacing echoed", Result.Grid.SpacingCm, 500.f)
293 Вызывает TestEqual("Grid extent echoed", Result.Grid.ExtentCm, 5000.f)
294 Вызывает TestEqual("Grid Height echoed", Result.Grid.Height, 0.f)
```

<a id="sym-334114"></a>

## END_DEFINE_SPEC::__anonf3dcb50e0f02

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 298 · function

```
END_DEFINE_SPEC::__anonf3dcb50e0f02()
```

Лямбда AST · строки 298–327

```
297 Захват лямбды — [this]
301 Если (GIsBuildMachine || !FApp::CanEverRender() || !GCurrentLevelEditingViewportClient)
303   Вызывает AddInfo(TEXT("Skipped: requires an interactive level viewport (GCurrentLevelEditingViewportClient)."))
304   Завершает вызов без значения
307 Объявляет — const FVector OriginalLocation = GCurrentLevelEditingViewportClient->GetViewLocation();
308 Объявляет — const FRotator OriginalRotation = GCurrentLevelEditingViewportClient->GetViewRotation();
310 Объявляет — const FVector RequestedLocation(1234.5f, -678.9f, 250.f);
311 Объявляет — const FRotator RequestedRotation(-15.f, 45.f, 0.f);
313 Объявляет — FViewportCapture Result = UEditorAppToolset::CaptureViewport( FTransform(RequestedRotation, RequestedLocation), {});
317 Вызывает TestFalse("Has image data", Result.Image.Data.IsEmpty())
318 Вызывает TestEqual("CameraLocation reflects requested pose", Result.CameraLocation, RequestedLocation)
319 Вызывает TestEqual("CameraRotation pitch reflects requested pose", Result.CameraRotation.Pitch, RequestedRotation.Pitch)
320 Вызывает TestEqual("CameraRotation yaw reflects requested pose", Result.CameraRotation.Yaw, RequestedRotation.Yaw)
323 Вызывает TestEqual("Live ViewLocation restored", GCurrentLevelEditingViewportClient->GetViewLocation(), OriginalLocation)
324 Объявляет — const FRotator RestoredRotation = GCurrentLevelEditingViewportClient->GetViewRotation();
325 Вызывает TestEqual("Live ViewRotation pitch restored", RestoredRotation.Pitch, OriginalRotation.Pitch)
326 Вызывает TestEqual("Live ViewRotation yaw restored", RestoredRotation.Yaw, OriginalRotation.Yaw)
```

<a id="sym-334115"></a>

## END_DEFINE_SPEC::__anonf3dcb50e1002

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 332 · function

```
END_DEFINE_SPEC::__anonf3dcb50e1002()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-334115)

<a id="sym-334116"></a>

## END_DEFINE_SPEC::__anonf3dcb50e1102

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 358 · function

```
END_DEFINE_SPEC::__anonf3dcb50e1102()
```

Лямбда AST · строки 358–386

```
357 Захват лямбды — [this]
359 Объявляет — UUnrealEditorSubsystem* Subsystem = GEditor ? GEditor->GetEditorSubsystem<UUnrealEditorSubsystem>() : nullptr;
361 Если (!Subsystem)
363   Завершает вызов без значения
365 Объявляет — FVector OriginalLocation;
366 Объявляет — FRotator OriginalRotation;
367 Если (!Subsystem->GetLevelViewportCameraInfo(OriginalLocation, OriginalRotation))
370   Завершает вызов без значения
373 Объявляет — const FVector TestLocation(100.f, 200.f, 300.f);
374 Объявляет — const FRotator TestRotation(10.f, 20.f, 0.f);
375 Вызывает UEditorAppToolset::SetCameraTransform(FTransform(TestRotation, TestLocation))
377 Объявляет — FTransform Result = UEditorAppToolset::GetCameraTransform();
378 Вызывает TestEqual("Camera location X", Result.GetLocation().X, TestLocation.X)
379 Вызывает TestEqual("Camera location Y", Result.GetLocation().Y, TestLocation.Y)
380 Вызывает TestEqual("Camera location Z", Result.GetLocation().Z, TestLocation.Z)
381 Вызывает TestEqual("Camera rotation pitch", Result.Rotator().Pitch, TestRotation.Pitch)
382 Вызывает TestEqual("Camera rotation yaw", Result.Rotator().Yaw, TestRotation.Yaw)
385 Вызывает Subsystem->SetLevelViewportCameraInfo(OriginalLocation, OriginalRotation)
```

<a id="sym-334117"></a>

## END_DEFINE_SPEC::__anonf3dcb50e1202

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 389 · function

```
END_DEFINE_SPEC::__anonf3dcb50e1202()
```

Лямбда AST · строки 389–433

```
388 Захват лямбды — [this]
390 Если (!GEditor || GEditor->PlayWorld)
392   Завершает вызов без значения
394 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
395 Если (!World)
397   Завершает вызов без значения
399 Объявляет — UUnrealEditorSubsystem* Subsystem = GEditor->GetEditorSubsystem<UUnrealEditorSubsystem>();
401 Если (!Subsystem)
403   Завершает вызов без значения
405 Объявляет — FVector OriginalLocation;
406 Объявляет — FRotator OriginalRotation;
407 Если (!Subsystem->GetLevelViewportCameraInfo(OriginalLocation, OriginalRotation))
410   Завершает вызов без значения
413 Объявляет — AActor* TempActor = World->SpawnActor<AActor>(AActor::StaticClass());
414 Если (!TestNotNull("TempActor", TempActor))
414   Завершает вызов без значения
416 Вызывает UEditorAppToolset::FocusOnActors({TempActor})
418 Вызывает AddCommand(new FUntilCommand( [Subsystem, TempActor, OriginalLocation, OriginalRotation]() -> bool { if (!UEditorAppToolset::GetVisibleActors().Contains(TempActor)) return false; Subsystem->SetLevelViewportCameraInfo(OriginalLocation, OriginalRotation); TempActor->Destroy(); return true; }, [this, Subsystem, TempActor, OriginalLocation, OriginalRotation]() -> bool { AddError(TEXT("Timed out waiting for actor to become visible after FocusOnActors.")); Subsystem->SetLevelViewportCameraInfo(OriginalLocation, OriginalRotation); TempActor->Destroy(); return true; }))
```

<a id="sym-334118"></a>

## END_DEFINE_SPEC::__anonf3dcb50e1202::__anonf3dcb50e1302

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 420 · function

```
bool END_DEFINE_SPEC::__anonf3dcb50e1202::__anonf3dcb50e1302()
```

Лямбда AST · строки 420–425

```
419 Захват лямбды — [Subsystem, TempActor, OriginalLocation, OriginalRotation]
421 Если (!UEditorAppToolset::GetVisibleActors().Contains(TempActor))
421   Возвращает false
422 Вызывает Subsystem->SetLevelViewportCameraInfo(OriginalLocation, OriginalRotation)
423 Вызывает TempActor->Destroy()
424 Возвращает true
```

<a id="sym-334119"></a>

## END_DEFINE_SPEC::__anonf3dcb50e1202::__anonf3dcb50e1402

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 427 · function

```
bool END_DEFINE_SPEC::__anonf3dcb50e1202::__anonf3dcb50e1402()
```

Лямбда AST · строки 427–432

```
426 Захват лямбды — [this, Subsystem, TempActor, OriginalLocation, OriginalRotation]
428 Вызывает AddError(TEXT("Timed out waiting for actor to become visible after FocusOnActors."))
429 Вызывает Subsystem->SetLevelViewportCameraInfo(OriginalLocation, OriginalRotation)
430 Вызывает TempActor->Destroy()
431 Возвращает true
```

<a id="sym-334120"></a>

## END_DEFINE_SPEC::__anonf3dcb50e1502

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 438 · function

```
END_DEFINE_SPEC::__anonf3dcb50e1502()
```

Лямбда AST с фрагментами · строки 438–451

```
437 Захват лямбды — [this]
439 Объявляет — FString OriginalPath = UEditorAppToolset::GetContentBrowserPath();
441 Операция — ON_SCOPE_EXIT { if (!OriginalPath.IsEmpty()) { UEditorAppToolset::SetContentBrowserPath(OriginalPath); } }
449 Вызывает UEditorAppToolset::SetContentBrowserPath(TEXT("/Game"))
450 Вызывает TestEqual("Path is set", UEditorAppToolset::GetContentBrowserPath(), FString(TEXT("/Game")))
```

<a id="sym-334121"></a>

## END_DEFINE_SPEC::__anonf3dcb50e1602

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 454 · function

```
END_DEFINE_SPEC::__anonf3dcb50e1602()
```

Лямбда AST · строки 454–461

```
453 Захват лямбды — [this]
455 Объявляет — UE::ToolsetRegistry::FToolCallExceptionHandler Handler;
456 Вызывает Handler.CaptureErrorsIn([] { UEditorAppToolset::SetContentBrowserPath(TEXT("/InvalidPath/DoesNotExist")); })
460 Вызывает TestTrue("Script error raised", Handler.GetException().Contains(TEXT("Failed to navigate")))
```

<a id="sym-334122"></a>

## END_DEFINE_SPEC::__anonf3dcb50e1602::__anonf3dcb50e1702

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 457 · function

```
END_DEFINE_SPEC::__anonf3dcb50e1602::__anonf3dcb50e1702
```

Лямбда AST · строки 457–459

```
456 Захват лямбды — []
458 Вызывает UEditorAppToolset::SetContentBrowserPath(TEXT("/InvalidPath/DoesNotExist"))
```

<a id="sym-334123"></a>

## END_DEFINE_SPEC::__anonf3dcb50e1802

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 464 · function

```
END_DEFINE_SPEC::__anonf3dcb50e1802()
```

Лямбда AST · строки 464–504

```
463 Захват лямбды — [this]
465 Если (FApp::IsUnattended())
467   Вызывает AddInfo(TEXT("Skipping: content browser selection requires an active editor UI."))
468   Завершает вызов без значения
471 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
472 Вызывает AssetRegistry.WaitForCompletion()
473 Объявляет — TArray<FAssetData> GameAssets;
474 Вызывает AssetRegistry.GetAssetsByPath( TEXT("/Game"), GameAssets, /*bRecursive=*/true)
476 Если (GameAssets.IsEmpty())
479   Завершает вызов без значения
481 Объявляет — const FString TestAsset = GameAssets[0].PackageName.ToString();
482 Объявляет — TArray<FString> OriginalSelection = UEditorAppToolset::GetSelectedAssets();
484 Объявляет — UToolCallAsyncResultVoid* Result = UEditorAppToolset::SelectAssets({TestAsset});
485 Если (!TestNotNull(TEXT("Result"), Result))
485   Завершает вызов без значения
487 Объявляет — TStrongObjectPtr<UToolCallAsyncResultVoid> StrongResult(Result);
488 Вызывает AddCommand(new FFunctionLatentCommand( [this, StrongResult, TestAsset, OriginalSelection]() mutable -> bool { if (!StrongResult->bIsComplete) return false; TestEqual(TEXT("No error"), StrongResult->Error, TEXT("")); TArray<FString> SelectedAssets = UEditorAppToolset::GetSelectedAssets(); TestTrue( FString::Printf( TEXT("Asset '%s' is selected in [%s]"), *TestAsset, *FString::Join(SelectedAssets, TEXT(", "))), SelectedAssets.Contains(TestAsset)); UEditorAppToolset::SelectAssets(OriginalSelection); StrongResult.Reset(); return true; }))
```

<a id="sym-334124"></a>

## END_DEFINE_SPEC::__anonf3dcb50e1802::__anonf3dcb50e1902

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 490 · function

```
END_DEFINE_SPEC::__anonf3dcb50e1802::__anonf3dcb50e1902()
```

Лямбда AST · строки 490–503

```
489 Захват лямбды — [this, StrongResult, TestAsset, OriginalSelection]
491 Если (!StrongResult->bIsComplete)
491   Возвращает false
492 Вызывает TestEqual(TEXT("No error"), StrongResult->Error, TEXT(""))
493 Объявляет — TArray<FString> SelectedAssets = UEditorAppToolset::GetSelectedAssets();
494 Вызывает TestTrue( FString::Printf( TEXT("Asset '%s' is selected in [%s]"), *TestAsset, *FString::Join(SelectedAssets, TEXT(", "))), SelectedAssets.Contains(TestAsset))
500 Вызывает UEditorAppToolset::SelectAssets(OriginalSelection)
501 Вызывает StrongResult.Reset()
502 Возвращает true
```

<a id="sym-334125"></a>

## END_DEFINE_SPEC::__anonf3dcb50e1a02

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 507 · function

```
END_DEFINE_SPEC::__anonf3dcb50e1a02()
```

Лямбда AST с фрагментами · строки 507–529

```
506 Захват лямбды — [this]
508 Если (FApp::IsUnattended())
510   Вызывает AddInfo(TEXT("Skipping: opening asset editors requires an active editor UI."))
511   Завершает вызов без значения
515 Объявляет — const FString AssetPath = TEXT("/Engine/BasicShapes/Cube");
516 Объявляет — UObject* Asset = StaticLoadObject(UObject::StaticClass(), nullptr, TEXT("/Engine/BasicShapes/Cube.Cube"));
517 Если (!TestNotNull("Cube asset", Asset))
517   Завершает вызов без значения
519 Объявляет — UAssetEditorSubsystem* Subsystem = GEditor ? GEditor->GetEditorSubsystem<UAssetEditorSubsystem>() : nullptr;
521 Если (!TestNotNull("AssetEditorSubsystem", Subsystem))
521   Завершает вызов без значения
523 Вызывает Subsystem->OpenEditorForAsset(Asset)
525 Операция — ON_SCOPE_EXIT { Subsystem->CloseAllEditorsForAsset(Asset); }
527 Вызывает TestTrue("Cube is listed", UEditorAppToolset::GetOpenAssets().Contains(AssetPath))
```

<a id="sym-334126"></a>

## END_DEFINE_SPEC::__anonf3dcb50e1b02

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 532 · function

```
END_DEFINE_SPEC::__anonf3dcb50e1b02()
```

Лямбда AST · строки 532–544

```
531 Захват лямбды — [this]
533 Если (FApp::IsUnattended())
535   Вызывает AddInfo(TEXT("Skipping: opening asset editors requires an active editor UI."))
536   Завершает вызов без значения
538 Объявляет — UE::ToolsetRegistry::FToolCallExceptionHandler Handler;
539 Вызывает Handler.CaptureErrorsIn([] { UEditorAppToolset::OpenEditorForAsset(TEXT("/Game/NonExistent/DoesNotExist")); })
543 Вызывает TestTrue("Script error raised", Handler.GetException().Contains(TEXT("is not a valid asset path")))
```

<a id="sym-334127"></a>

## END_DEFINE_SPEC::__anonf3dcb50e1b02::__anonf3dcb50e1c02

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 540 · function

```
END_DEFINE_SPEC::__anonf3dcb50e1b02::__anonf3dcb50e1c02
```

Лямбда AST · строки 540–542

```
539 Захват лямбды — []
541 Вызывает UEditorAppToolset::OpenEditorForAsset(TEXT("/Game/NonExistent/DoesNotExist"))
```

<a id="sym-334128"></a>

## END_DEFINE_SPEC::__anonf3dcb50e1d02

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 549 · function

```
END_DEFINE_SPEC::__anonf3dcb50e1d02()
```

Лямбда AST · строки 549–555

```
548 Захват лямбды — [this]
550 Объявляет — FPIESessionOptions Options;
551 Записывает в Options.WarmupSeconds значение 0.1f
552 Вызывает UE::EditorToolset::Testing::RunPlaySessionTest(*this, [Options]() { return UEditorAppToolset::StartPIE(Options); }, []() { /* helper already asserts no error + IsPIERunning */ })
```

<a id="sym-334129"></a>

## END_DEFINE_SPEC::__anonf3dcb50e1d02::__anonf3dcb50e1e02

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 553 · function

```
END_DEFINE_SPEC::__anonf3dcb50e1d02::__anonf3dcb50e1e02()
```

Лямбда AST · строки 553–553

```
553 Захват лямбды — [Options]
553 Возвращает UEditorAppToolset::StartPIE(Options)
```

<a id="sym-334130"></a>

## END_DEFINE_SPEC::__anonf3dcb50e1d02::__anonf3dcb50e1f02

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 554 · function

```
END_DEFINE_SPEC::__anonf3dcb50e1d02::__anonf3dcb50e1f02()
```

Лямбда AST · строки 554–554

```
554 Захват лямбды — []
554 Пустое тело функции.
```

<a id="sym-334131"></a>

## END_DEFINE_SPEC::__anonf3dcb50e2002

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 558 · function

```
END_DEFINE_SPEC::__anonf3dcb50e2002()
```

Лямбда AST · строки 558–573

```
557 Захват лямбды — [this]
559 Если (UEditorAppToolset::IsPIERunning())
561   Вызывает AddInfo(TEXT("Skipped: PIE is already running from a prior test."))
562   Завершает вызов без значения
565 Объявляет — UToolCallAsyncResultVoid* Result = UEditorAppToolset::StopPIE();
566 Если (!TestNotNull("Result", Result))
568   Завершает вызов без значения
570 Вызывает TestTrue("Complete synchronously", Result->bIsComplete)
571 Вызывает TestTrue(FString::Printf(TEXT("Error mentions 'not currently running': '%s'"), *Result->Error), Result->Error.Contains(TEXT("not currently running")))
```

<a id="sym-334132"></a>

## END_DEFINE_SPEC::__anonf3dcb50e2102

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 576 · function

```
END_DEFINE_SPEC::__anonf3dcb50e2102()
```

Лямбда AST · строки 576–586

```
575 Захват лямбды — [this]
577 Объявляет — FPIESessionOptions Options;
578 Записывает в Options.bSimulate значение true
579 Записывает в Options.WarmupSeconds значение 0.1f
580 Вызывает UE::EditorToolset::Testing::RunPlaySessionTest(*this, [Options]() { return UEditorAppToolset::StartPIE(Options); }, [this]() { TestTrue("GEditor reports Simulate mode", GEditor && GEditor->IsSimulatingInEditor()); })
```

<a id="sym-334133"></a>

## END_DEFINE_SPEC::__anonf3dcb50e2102::__anonf3dcb50e2202

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 581 · function

```
END_DEFINE_SPEC::__anonf3dcb50e2102::__anonf3dcb50e2202()
```

Лямбда AST · строки 581–581

```
581 Захват лямбды — [Options]
581 Возвращает UEditorAppToolset::StartPIE(Options)
```

<a id="sym-334134"></a>

## END_DEFINE_SPEC::__anonf3dcb50e2102::__anonf3dcb50e2302

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 583 · function

```
END_DEFINE_SPEC::__anonf3dcb50e2102::__anonf3dcb50e2302()
```

Лямбда AST · строки 583–585

```
582 Захват лямбды — [this]
584 Вызывает TestTrue("GEditor reports Simulate mode", GEditor && GEditor->IsSimulatingInEditor())
```

<a id="sym-334135"></a>

## END_DEFINE_SPEC::__anonf3dcb50e2402

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 589 · function

```
END_DEFINE_SPEC::__anonf3dcb50e2402()
```

Лямбда AST · строки 589–631

```
588 Захват лямбды — [this]
590 Объявляет — const FVector ExpectedLocation(1234.5f, 6789.0f, 500.0f);
591 Объявляет — const FRotator ExpectedRotation(0.f, 90.f, 0.f);
592 Объявляет — const FTransform ExpectedTransform(ExpectedRotation, ExpectedLocation);
594 Объявляет — FPIESessionOptions Options;
595 Записывает в Options.StartTransform значение ExpectedTransform
596 Записывает в Options.WarmupSeconds значение 0.1f
598 Вызывает UE::EditorToolset::Testing::RunPlaySessionTest(*this, [Options]() { return UEditorAppToolset::StartPIE(Options); }, [this, ExpectedLocation]() { // Verify the pawn spawned at (or very near) the requested location. // XY drift shouldn't happen; Z may drift within ~0.1s of gravity. // Tolerance is deliberately generous to catch "transform ignored entirely" // without being fragile to physics settling. // Guard chain instead of chained ternaries to avoid PVS V623 (GEditor->PlayWorld // is TObjectPtr<UWorld>; ?: would construct/destruct a TObjectPtr temporary). APawn* Pawn = nullptr; if (GEditor && GEditor->PlayWorld) { if (APlayerController* PC = GEditor->PlayWorld->GetFirstPlayerController()) { Pawn = PC->GetPawn(); } } if (Pawn == nullptr) { AddInfo(TEXT("No player pawn spawned in this level; skipping location check.")); return; } const FVector Actual = Pawn->GetActorLocation(); const float HorizontalDist = FVector::Dist2D(Actual, ExpectedLocation); const float VerticalDist = FMath::Abs(Actual.Z - ExpectedLocation.Z); TestTrue(FString::Printf(TEXT("Pawn XY within 10cm of requested (actual=%s, expected=%s)"), *Actual.ToString(), *ExpectedLocation.ToString()), HorizontalDist < 10.f); TestTrue(TEXT("Pawn Z within 200cm of requested (gravity tolerance)"),VerticalDist < 200.f); })
```

<a id="sym-334136"></a>

## END_DEFINE_SPEC::__anonf3dcb50e2402::__anonf3dcb50e2502

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 599 · function

```
END_DEFINE_SPEC::__anonf3dcb50e2402::__anonf3dcb50e2502()
```

Лямбда AST · строки 599–599

```
599 Захват лямбды — [Options]
599 Возвращает UEditorAppToolset::StartPIE(Options)
```

<a id="sym-334137"></a>

## END_DEFINE_SPEC::__anonf3dcb50e2402::__anonf3dcb50e2602

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTest.cpp, строка 601 · function

```
END_DEFINE_SPEC::__anonf3dcb50e2402::__anonf3dcb50e2602()
```

Лямбда AST · строки 601–630

```
600 Захват лямбды — [this, ExpectedLocation]
608 Объявляет — APawn* Pawn = nullptr;
609 Если (GEditor && GEditor->PlayWorld)
611   Если (APlayerController* PC = GEditor->PlayWorld->GetFirstPlayerController())
613     Записывает в Pawn значение PC->GetPawn()
617 Если (Pawn == nullptr)
619   Вызывает AddInfo(TEXT("No player pawn spawned in this level; skipping location check."))
620   Завершает вызов без значения
623 Объявляет — const FVector Actual = Pawn->GetActorLocation();
624 Объявляет — const float HorizontalDist = FVector::Dist2D(Actual, ExpectedLocation);
625 Объявляет — const float VerticalDist = FMath::Abs(Actual.Z - ExpectedLocation.Z);
626 Вызывает TestTrue(FString::Printf(TEXT("Pawn XY within 10cm of requested (actual=%s, expected=%s)"), *Actual.ToString(), *ExpectedLocation.ToString()), HorizontalDist < 10.f)
629 Вызывает TestTrue(TEXT("Pawn Z within 200cm of requested (gravity tolerance)"),VerticalDist < 200.f)
```

<a id="sym-334138"></a>

## UE::EditorToolset::Testing::__anonb9d3630a0111::AwaitPlaySessionResult

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTestUtilities.cpp, строка 31 · function

```
void UE::EditorToolset::Testing::__anonb9d3630a0111::AwaitPlaySessionResult(FAutomationTestBase & Test,UToolCallAsyncResultVoid * Result,const TCHAR * ErrorContext,TFunction<void ()> && OnSuccess)
```

AST · строки 31–61

```
37 Объявляет — using UE::ToolsetRegistry::FJsonValueOrError;
38 Объявляет — TSharedRef<TFuture<FJsonValueOrError>> SharedFuture = MakeShared<TFuture<FJsonValueOrError>>( UToolCallAsyncResultFutureHandler::Create(Result)->GetValueAsJson());
42 Вызывает Test.AddCommand(new FFunctionLatentCommand( [&Test, SharedFuture, ErrorContext = FString(ErrorContext), OnSuccess = MoveTemp(OnSuccess)]() mutable -> bool { if (!SharedFuture->IsReady()) { return false; } FJsonValueOrError JsonResult = SharedFuture->Consume(); if (JsonResult.HasError()) { Test.AddError(FString::Printf( TEXT("%s error: %s"), *ErrorContext, *JsonResult.GetError())); return true; } OnSuccess(); return true; }))
```

<a id="sym-334139"></a>

## UE::EditorToolset::Testing::__anonb9d3630a0111::AwaitPlaySessionResult::__anonb9d3630a0202

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTestUtilities.cpp, строка 46 · function

```
UE::EditorToolset::Testing::__anonb9d3630a0111::AwaitPlaySessionResult::__anonb9d3630a0202()
```

Лямбда AST · строки 46–60

```
43 Захват лямбды — [&Test, SharedFuture, ErrorContext = FString(ErrorContext), OnSuccess = MoveTemp(OnSuccess)]
47 Если (!SharedFuture->IsReady())
49   Возвращает false
51 Объявляет — FJsonValueOrError JsonResult = SharedFuture->Consume();
52 Если (JsonResult.HasError())
54   Вызывает Test.AddError(FString::Printf( TEXT("%s error: %s"), *ErrorContext, *JsonResult.GetError()))
56   Возвращает true
58 Вызывает OnSuccess()
59 Возвращает true
```

<a id="sym-334140"></a>

## UE::EditorToolset::Testing::RunPlaySessionTest

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTestUtilities.cpp, строка 64 · function

```
void UE::EditorToolset::Testing::RunPlaySessionTest(FAutomationTestBase & Test,TFunction<UToolCallAsyncResultVoid * ()> StartSession,TFunction<void ()> Verify)
```

AST · строки 64–110

```
66 Если (!FApp::CanEverRender() || GIsBuildMachine)
68   Вызывает Test.AddInfo(TEXT("Skipped: no rendering available on this run."))
69   Завершает вызов без значения
71 Если (UEditorAppToolset::IsPIERunning())
73   Вызывает Test.AddInfo(TEXT("Skipped: PIE is already running from a prior test."))
74   Завершает вызов без значения
80 Вызывает FAutomationEditorCommonUtils::LoadMap(TestMapPath)
82 Объявляет — UToolCallAsyncResultVoid* StartResult = StartSession();
83 Если (!Test.TestNotNull("StartResult", StartResult))
85   Завершает вызов без значения
88 Вызывает AwaitPlaySessionResult(Test, StartResult, TEXT("StartPIE"), [&Test, Verify = MoveTemp(Verify)] { Test.TestTrue("Session is running after Start", UEditorAppToolset::IsPIERunning()); Verify(); })
95 Вызывает Test.AddCommand(new FFunctionLatentCommand( [&Test]() mutable -> bool { UToolCallAsyncResultVoid* StopResult = UEditorAppToolset::StopPIE(); if (!Test.TestNotNull("StopResult", StopResult)) { return true; } AwaitPlaySessionResult(Test, StopResult, TEXT("StopPIE"), [&Test] { Test.TestFalse("Session not running after Stop", UEditorAppToolset::IsPIERunning()); }); return true; }))
```

<a id="sym-334141"></a>

## UE::EditorToolset::Testing::RunPlaySessionTest::__anonb9d3630a0302

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTestUtilities.cpp, строка 90 · function

```
UE::EditorToolset::Testing::RunPlaySessionTest::__anonb9d3630a0302
```

Лямбда AST · строки 90–93

```
89 Захват лямбды — [&Test, Verify = MoveTemp(Verify)]
91 Вызывает Test.TestTrue("Session is running after Start", UEditorAppToolset::IsPIERunning())
92 Вызывает Verify()
```

<a id="sym-334142"></a>

## UE::EditorToolset::Testing::RunPlaySessionTest::__anonb9d3630a0402

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTestUtilities.cpp, строка 97 · function

```
UE::EditorToolset::Testing::RunPlaySessionTest::__anonb9d3630a0402()
```

Лямбда AST · строки 97–109

```
96 Захват лямбды — [&Test]
98 Объявляет — UToolCallAsyncResultVoid* StopResult = UEditorAppToolset::StopPIE();
99 Если (!Test.TestNotNull("StopResult", StopResult))
101   Возвращает true
103 Вызывает AwaitPlaySessionResult(Test, StopResult, TEXT("StopPIE"), [&Test] { Test.TestFalse("Session not running after Stop", UEditorAppToolset::IsPIERunning()); })
108 Возвращает true
```

<a id="sym-334143"></a>

## UE::EditorToolset::Testing::RunPlaySessionTest::__anonb9d3630a0402::__anonb9d3630a0502

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTestUtilities.cpp, строка 105 · function

```
UE::EditorToolset::Testing::RunPlaySessionTest::__anonb9d3630a0402::__anonb9d3630a0502
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — [&Test]
106 Вызывает Test.TestFalse("Session not running after Stop", UEditorAppToolset::IsPIERunning())
```

<a id="sym-334144"></a>

## UE::EditorToolset::Testing::RunPlaySessionTest

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/EditorAppToolsetTestUtilities.h, строка 30 · prototype

```
void UE::EditorToolset::Testing::RunPlaySessionTest(FAutomationTestBase & Test,TFunction<UToolCallAsyncResultVoid * ()> StartSession,TFunction<void ()> Verify)
```

[Разбор связанной реализации](symbols-0335.md#sym-334140)

Комментарий исходника

```
Drives a full play-session round-trip test against EditorAppToolset.
1. Skips via AddInfo when the environment can't support PIE
(!FApp::CanEverRender() || GIsBuildMachine, or PIE already running).
2. Loads /Engine/Maps/Templates/Template_Default so PIE runs against a
project-agnostic clean world (avoids picking up runtime BP errors from
whatever the dev had open).
3. Calls StartSession (expected to return an in-flight UToolCallAsyncResultVoid*
from StartPIE) and waits on the result via UToolCallAsyncResultFutureHandler;
on success asserts IsPIERunning() and calls Verify for test-specific checks.
4. Schedules a follow-up FFunctionLatentCommand that calls StopPIE and waits
for it to resolve, asserting no error and IsPIERunning() is false.
Errors at either start or stop are reported via AddError with a descriptive
prefix. The PIE watchers' internal 30 s timeouts are the only deadlines; the
framework's outer per-test timeout is the final safety net if a watcher
itself fails to fire.
```

<a id="sym-334145"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLogsToolsetTest,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-334146"></a>

## TestContains

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 21 · function

```
BEGIN_DEFINE_SPEC (FLogsToolsetSpec,"AI.Toolsets.EditorToolset.LogsToolset",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProductFilter|EAutomationTestFlags::CriticalPriority)bool TestContains(const FString & Context,const FString & ToSearch,const FString & ToFind,ESearchCase::Type Case=ESearchCase::CaseSensitive)
```

AST · строки 21–28

```
25 Возвращает TestTrue( FString::Printf(TEXT("%s: `%s` in `%s`"), *Context, *ToFind, *ToSearch), ToSearch.Contains(ToFind, Case))
```

<a id="sym-334147"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 29 · function

```
END_DEFINE_SPEC(FLogsToolsetSpec)
```

Границы Ctags · строки 29–263

```
35 Объявляет — using namespace UE::ToolsetRegistry;
37 Вызывает Describe(TEXT("GetLogCategories"), [this]() { It(TEXT("Returns a non-empty sorted list"), [this]() { UE_LOGF(LogLogsToolsetTest, Log, "GetLogCategories probe"); GLog->Flush(); TArray<FString> Categories = ULogsToolset::GetLogCategories(); TestGreaterThan(TEXT("Categories is non-empty"), Categories.Num(), 0); TArray<FString> Sorted = Categories; Sorted.Sort(); TestEqual(TEXT("Categories is sorted"), Categories, Sorted); }); It(TEXT("Includes the test log category"), [this]() { UE_LOGF(LogLogsToolsetTest, Log, "Category presence probe"); GLog->Flush(); TArray<FString> Categories = ULogsToolset::GetLogCategories(); TestTrue( FString::Printf( TEXT("LogLogsToolsetTest is present in [%s]"), *FString::Join(Categories, TEXT(", "))), Categories.Contains(TEXT("LogLogsToolsetTest"))); }); It(TEXT("Filter narrows results to matching categories"), [this]() { UE_LOGF(LogLogsToolsetTest, Log, "Filter probe"); GLog->Flush(); TArray<FString> Filtered = ULogsToolset::GetLogCategories(TEXT("LogLogsToolsetTest")); TestGreaterThan(TEXT("At least one result"), Filtered.Num(), 0); for (const FString& Category : Filtered) { TestContains( TEXT("Category contains filter string"), Category, TEXT("LogLogsToolsetTest"), ESearchCase::IgnoreCase); } }); })
81 Вызывает Describe(TEXT("GetLogEntries"), [this]() { It(TEXT("Returns a non-empty list with no filters"), [this]() { TArray<FString> Entries = ULogsToolset::GetLogEntries(TEXT(""), TEXT(""), 0); TestGreaterThan(TEXT("Entries is non-empty"), Entries.Num(), 0); }); It(TEXT("Filters by category"), [this]() { UE_LOGF(LogLogsToolsetTest, Log, "Category filter probe"); GLog->Flush(); TArray<FString> Entries = ULogsToolset::GetLogEntries( TEXT("LogLogsToolsetTest"), TEXT(""), 0); TestGreaterThan(TEXT("At least one entry"), Entries.Num(), 0); for (const FString& Entry : Entries) { TestContains( TEXT("Entry contains category prefix"), Entry, TEXT("]LogLogsToolsetTest:")); } }); It(TEXT("Filters by pattern"), [this]() { const FString Marker = FString::Printf( TEXT("LogsToolsetPatternMarker_%s"), *FGuid::NewGuid().ToString()); UE_LOGF(LogLogsToolsetTest, Log, "%ls", *Marker); GLog->Flush(); TArray<FString> Entries = ULogsToolset::GetLogEntries(TEXT(""), *Marker, 0); if (TestEqual(TEXT("Exactly one entry matches"), Entries.Num(), 1)) { TestContains(TEXT("Entry contains marker"), Entries[0], Marker); } }); It(TEXT("Pattern matching is case-insensitive"), [this]() { const FString Marker = FString::Printf( TEXT("LogsToolsetCaseMarker_%s"), *FGuid::NewGuid().ToString()); UE_LOGF(LogLogsToolsetTest, Log, "%ls", *Marker); GLog->Flush(); TArray<FString> Entries = ULogsToolset::GetLogEntries( TEXT(""), *Marker.ToLower(), 0); TestEqual(TEXT("Case-insensitive match finds entry"), Entries.Num(), 1); }); It(TEXT("Raises an error for an unknown category"), [this]() { FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn([this]() -> void { ULogsToolset::GetLogEntries( TEXT("LogThisCategoryDoesNotExist_XYZ123"), TEXT(""), 0); }); TestContains( TEXT("GetLogEntries with invalid category raises error"), *ExceptionHandler.GetException(), TEXT("not found")); }); It(TEXT("Respects MaxEntries limit"), [this]() { constexpr int32 Limit = 5; for (int32 i = 0; i < Limit * 2; ++i) { UE_LOGF(TestLogCategory, Verbose, "Log testing %d", i); } FString LogCategory = TestLogCategory.GetCategoryName().ToString(); TArray<FString> All = ULogsToolset::GetLogEntries(LogCategory, TEXT(""), 0); TArray<FString> Limited = ULogsToolset::GetLogEntries(LogCategory, TEXT(""), Limit); TestLessEqual(TEXT("At most MaxEntries returned"), Limited.Num(), Limit); if (All.Num() >= Limit) { TestEqual(TEXT("Returns the most recent entries"), Limited, TArray<FString>(All.GetData() + All.Num() - Limit, Limit)); } }); It(TEXT("Combines category and pattern filters"), [this]() { const FString Marker = FString::Printf( TEXT("LogsToolsetCombinedMarker_%s"), *FGuid::NewGuid().ToString()); UE_LOGF(LogLogsToolsetTest, Log, "%ls", *Marker); GLog->Flush(); TArray<FString> Entries = ULogsToolset::GetLogEntries( TEXT("LogLogsToolsetTest"), *Marker, 0); TestEqual(TEXT("Exactly one combined match"), Entries.Num(), 1); }); })
176 Вызывает Describe(TEXT("GetVerbosity"), [this]() { It(TEXT("Returns a verbosity string for a known category"), [this]() { UE_LOGF(LogLogsToolsetTest, Log, "GetVerbosity probe"); const FString Verbosity = ULogsToolset::GetVerbosity(TEXT("LogLogsToolsetTest")); TestNotEqual(TEXT("Verbosity is non-empty"), *Verbosity, TEXT("")); }); It(TEXT("Returns empty string for an unknown category"), [this]() { const FString Verbosity = ULogsToolset::GetVerbosity(TEXT("LogThisCategoryDoesNotExist_XYZ123")); TestEqual(TEXT("Returns empty string for unknown category"), Verbosity, TEXT("")); }); It(TEXT("Raises an error for an unknown category"), [this]() { FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn([this]() -> void { ULogsToolset::GetVerbosity(TEXT("LogThisCategoryDoesNotExist_XYZ123")); }); TestContains( TEXT("GetVerbosity raises error with an unknown category"), ExceptionHandler.GetException(), TEXT("not found")); }); It(TEXT("Raises an error for an empty category"), [this]() { FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn([this]() -> void { ULogsToolset::GetVerbosity(TEXT("")); }); TestContains( TEXT("GetVerbosity raises error with an empty category"), ExceptionHandler.GetException(), TEXT("Category cannot be empty")); }); })
217 Вызывает Describe(TEXT("SetVerbosity"), [this]() { It(TEXT("Can round-trip a verbosity change"), [this]() { const FString Category = TEXT("LogLogsToolsetTest"); const FString Original = ULogsToolset::GetVerbosity(Category); if (!TestNotEqual(TEXT("Category verbosity is readable"), *Original, TEXT(""))) { return; } ULogsToolset::SetVerbosity(Category, TEXT("Warning")); TestEqual(TEXT("Verbosity set to Warning"), ULogsToolset::GetVerbosity(Category), FString(TEXT("Warning"))); ULogsToolset::SetVerbosity(Category, Original); TestEqual(TEXT("Verbosity restored"), ULogsToolset::GetVerbosity(Category), Original); }); It(TEXT("Raises an error for an empty category"), [this]() { FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn([this]() -> void { ULogsToolset::SetVerbosity(TEXT(""), TEXT("Display")); }); TestContains( TEXT("SetVerbosity raises error with an empty category"), ExceptionHandler.GetException(), TEXT("Category cannot be empty")); }); It(TEXT("Raises an error for an invalid verbosity"), [this]() { FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn([this]() -> void { ULogsToolset::SetVerbosity( TestLogCategory.GetCategoryName().ToString(), TEXT("NotAVerbosity")); }); TestContains( TEXT("SetVerbosity raises error with an invalid category"), ExceptionHandler.GetException(), TEXT("is not a valid verbosity level")); }); })
```

<a id="sym-334148"></a>

## END_DEFINE_SPEC::__anon8e63117b0102

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 38 · function

```
END_DEFINE_SPEC::__anon8e63117b0102()
```

Лямбда AST · строки 38–79

```
37 Захват лямбды — [this]
39 Вызывает It(TEXT("Returns a non-empty sorted list"), [this]() { UE_LOGF(LogLogsToolsetTest, Log, "GetLogCategories probe"); GLog->Flush(); TArray<FString> Categories = ULogsToolset::GetLogCategories(); TestGreaterThan(TEXT("Categories is non-empty"), Categories.Num(), 0); TArray<FString> Sorted = Categories; Sorted.Sort(); TestEqual(TEXT("Categories is sorted"), Categories, Sorted); })
52 Вызывает It(TEXT("Includes the test log category"), [this]() { UE_LOGF(LogLogsToolsetTest, Log, "Category presence probe"); GLog->Flush(); TArray<FString> Categories = ULogsToolset::GetLogCategories(); TestTrue( FString::Printf( TEXT("LogLogsToolsetTest is present in [%s]"), *FString::Join(Categories, TEXT(", "))), Categories.Contains(TEXT("LogLogsToolsetTest"))); })
65 Вызывает It(TEXT("Filter narrows results to matching categories"), [this]() { UE_LOGF(LogLogsToolsetTest, Log, "Filter probe"); GLog->Flush(); TArray<FString> Filtered = ULogsToolset::GetLogCategories(TEXT("LogLogsToolsetTest")); TestGreaterThan(TEXT("At least one result"), Filtered.Num(), 0); for (const FString& Category : Filtered) { TestContains( TEXT("Category contains filter string"), Category, TEXT("LogLogsToolsetTest"), ESearchCase::IgnoreCase); } })
```

<a id="sym-334149"></a>

## END_DEFINE_SPEC::__anon8e63117b0102::__anon8e63117b0202

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 40 · function

```
END_DEFINE_SPEC::__anon8e63117b0102::__anon8e63117b0202()
```

Лямбда AST · строки 40–50

```
39 Захват лямбды — [this]
41 Вызывает UE_LOGF(LogLogsToolsetTest, Log, "GetLogCategories probe")
42 Вызывает GLog->Flush()
44 Объявляет — TArray<FString> Categories = ULogsToolset::GetLogCategories();
45 Вызывает TestGreaterThan(TEXT("Categories is non-empty"), Categories.Num(), 0)
47 Объявляет — TArray<FString> Sorted = Categories;
48 Вызывает Sorted.Sort()
49 Вызывает TestEqual(TEXT("Categories is sorted"), Categories, Sorted)
```

<a id="sym-334150"></a>

## END_DEFINE_SPEC::__anon8e63117b0102::__anon8e63117b0302

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 53 · function

```
END_DEFINE_SPEC::__anon8e63117b0102::__anon8e63117b0302()
```

Лямбда AST · строки 53–63

```
52 Захват лямбды — [this]
54 Вызывает UE_LOGF(LogLogsToolsetTest, Log, "Category presence probe")
55 Вызывает GLog->Flush()
57 Объявляет — TArray<FString> Categories = ULogsToolset::GetLogCategories();
58 Вызывает TestTrue( FString::Printf( TEXT("LogLogsToolsetTest is present in [%s]"), *FString::Join(Categories, TEXT(", "))), Categories.Contains(TEXT("LogLogsToolsetTest")))
```

<a id="sym-334151"></a>

## END_DEFINE_SPEC::__anon8e63117b0102::__anon8e63117b0402

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 66 · function

```
END_DEFINE_SPEC::__anon8e63117b0102::__anon8e63117b0402()
```

Лямбда AST · строки 66–78

```
65 Захват лямбды — [this]
67 Вызывает UE_LOGF(LogLogsToolsetTest, Log, "Filter probe")
68 Вызывает GLog->Flush()
70 Объявляет — TArray<FString> Filtered = ULogsToolset::GetLogCategories(TEXT("LogLogsToolsetTest"));
71 Вызывает TestGreaterThan(TEXT("At least one result"), Filtered.Num(), 0)
72 Перебор — for (const FString& Category : Filtered)
74   Вызывает TestContains( TEXT("Category contains filter string"), Category, TEXT("LogLogsToolsetTest"), ESearchCase::IgnoreCase)
```

<a id="sym-334152"></a>

## END_DEFINE_SPEC::__anon8e63117b0502

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 82 · function

```
END_DEFINE_SPEC::__anon8e63117b0502()
```

Лямбда AST · строки 82–174

```
81 Захват лямбды — [this]
83 Вызывает It(TEXT("Returns a non-empty list with no filters"), [this]() { TArray<FString> Entries = ULogsToolset::GetLogEntries(TEXT(""), TEXT(""), 0); TestGreaterThan(TEXT("Entries is non-empty"), Entries.Num(), 0); })
89 Вызывает It(TEXT("Filters by category"), [this]() { UE_LOGF(LogLogsToolsetTest, Log, "Category filter probe"); GLog->Flush(); TArray<FString> Entries = ULogsToolset::GetLogEntries( TEXT("LogLogsToolsetTest"), TEXT(""), 0); TestGreaterThan(TEXT("At least one entry"), Entries.Num(), 0); for (const FString& Entry : Entries) { TestContains( TEXT("Entry contains category prefix"), Entry, TEXT("]LogLogsToolsetTest:")); } })
104 Вызывает It(TEXT("Filters by pattern"), [this]() { const FString Marker = FString::Printf( TEXT("LogsToolsetPatternMarker_%s"), *FGuid::NewGuid().ToString()); UE_LOGF(LogLogsToolsetTest, Log, "%ls", *Marker); GLog->Flush(); TArray<FString> Entries = ULogsToolset::GetLogEntries(TEXT(""), *Marker, 0); if (TestEqual(TEXT("Exactly one entry matches"), Entries.Num(), 1)) { TestContains(TEXT("Entry contains marker"), Entries[0], Marker); } })
118 Вызывает It(TEXT("Pattern matching is case-insensitive"), [this]() { const FString Marker = FString::Printf( TEXT("LogsToolsetCaseMarker_%s"), *FGuid::NewGuid().ToString()); UE_LOGF(LogLogsToolsetTest, Log, "%ls", *Marker); GLog->Flush(); TArray<FString> Entries = ULogsToolset::GetLogEntries( TEXT(""), *Marker.ToLower(), 0); TestEqual(TEXT("Case-insensitive match finds entry"), Entries.Num(), 1); })
130 Вызывает It(TEXT("Raises an error for an unknown category"), [this]() { FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn([this]() -> void { ULogsToolset::GetLogEntries( TEXT("LogThisCategoryDoesNotExist_XYZ123"), TEXT(""), 0); }); TestContains( TEXT("GetLogEntries with invalid category raises error"), *ExceptionHandler.GetException(), TEXT("not found")); })
145 Вызывает It(TEXT("Respects MaxEntries limit"), [this]() { constexpr int32 Limit = 5; for (int32 i = 0; i < Limit * 2; ++i) { UE_LOGF(TestLogCategory, Verbose, "Log testing %d", i); } FString LogCategory = TestLogCategory.GetCategoryName().ToString(); TArray<FString> All = ULogsToolset::GetLogEntries(LogCategory, TEXT(""), 0); TArray<FString> Limited = ULogsToolset::GetLogEntries(LogCategory, TEXT(""), Limit); TestLessEqual(TEXT("At most MaxEntries returned"), Limited.Num(), Limit); if (All.Num() >= Limit) { TestEqual(TEXT("Returns the most recent entries"), Limited, TArray<FString>(All.GetData() + All.Num() - Limit, Limit)); } })
163 Вызывает It(TEXT("Combines category and pattern filters"), [this]() { const FString Marker = FString::Printf( TEXT("LogsToolsetCombinedMarker_%s"), *FGuid::NewGuid().ToString()); UE_LOGF(LogLogsToolsetTest, Log, "%ls", *Marker); GLog->Flush(); TArray<FString> Entries = ULogsToolset::GetLogEntries( TEXT("LogLogsToolsetTest"), *Marker, 0); TestEqual(TEXT("Exactly one combined match"), Entries.Num(), 1); })
```

<a id="sym-334153"></a>

## END_DEFINE_SPEC::__anon8e63117b0502::__anon8e63117b0602

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 84 · function

```
END_DEFINE_SPEC::__anon8e63117b0502::__anon8e63117b0602()
```

Лямбда AST · строки 84–87

```
83 Захват лямбды — [this]
85 Объявляет — TArray<FString> Entries = ULogsToolset::GetLogEntries(TEXT(""), TEXT(""), 0);
86 Вызывает TestGreaterThan(TEXT("Entries is non-empty"), Entries.Num(), 0)
```

<a id="sym-334154"></a>

## END_DEFINE_SPEC::__anon8e63117b0502::__anon8e63117b0702

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 90 · function

```
END_DEFINE_SPEC::__anon8e63117b0502::__anon8e63117b0702()
```

Лямбда AST · строки 90–102

```
89 Захват лямбды — [this]
91 Вызывает UE_LOGF(LogLogsToolsetTest, Log, "Category filter probe")
92 Вызывает GLog->Flush()
94 Объявляет — TArray<FString> Entries = ULogsToolset::GetLogEntries( TEXT("LogLogsToolsetTest"), TEXT(""), 0);
96 Вызывает TestGreaterThan(TEXT("At least one entry"), Entries.Num(), 0)
97 Перебор — for (const FString& Entry : Entries)
99   Вызывает TestContains( TEXT("Entry contains category prefix"), Entry, TEXT("]LogLogsToolsetTest:"))
```

<a id="sym-334155"></a>

## END_DEFINE_SPEC::__anon8e63117b0502::__anon8e63117b0802

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 105 · function

```
END_DEFINE_SPEC::__anon8e63117b0502::__anon8e63117b0802()
```

Лямбда AST · строки 105–116

```
104 Захват лямбды — [this]
106 Объявляет — const FString Marker = FString::Printf( TEXT("LogsToolsetPatternMarker_%s"), *FGuid::NewGuid().ToString());
108 Вызывает UE_LOGF(LogLogsToolsetTest, Log, "%ls", *Marker)
109 Вызывает GLog->Flush()
111 Объявляет — TArray<FString> Entries = ULogsToolset::GetLogEntries(TEXT(""), *Marker, 0);
112 Если (TestEqual(TEXT("Exactly one entry matches"), Entries.Num(), 1))
114   Вызывает TestContains(TEXT("Entry contains marker"), Entries[0], Marker)
```

<a id="sym-334156"></a>

## END_DEFINE_SPEC::__anon8e63117b0502::__anon8e63117b0902

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 119 · function

```
END_DEFINE_SPEC::__anon8e63117b0502::__anon8e63117b0902()
```

Лямбда AST · строки 119–128

```
118 Захват лямбды — [this]
120 Объявляет — const FString Marker = FString::Printf( TEXT("LogsToolsetCaseMarker_%s"), *FGuid::NewGuid().ToString());
122 Вызывает UE_LOGF(LogLogsToolsetTest, Log, "%ls", *Marker)
123 Вызывает GLog->Flush()
125 Объявляет — TArray<FString> Entries = ULogsToolset::GetLogEntries( TEXT(""), *Marker.ToLower(), 0);
127 Вызывает TestEqual(TEXT("Case-insensitive match finds entry"), Entries.Num(), 1)
```

<a id="sym-334157"></a>

## END_DEFINE_SPEC::__anon8e63117b0502::__anon8e63117b0a02

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 131 · function

```
END_DEFINE_SPEC::__anon8e63117b0502::__anon8e63117b0a02()
```

Лямбда AST · строки 131–143

```
130 Захват лямбды — [this]
132 Объявляет — FToolCallExceptionHandler ExceptionHandler;
133 Вызывает ExceptionHandler.CaptureErrorsIn([this]() -> void { ULogsToolset::GetLogEntries( TEXT("LogThisCategoryDoesNotExist_XYZ123"), TEXT(""), 0); })
140 Вызывает TestContains( TEXT("GetLogEntries with invalid category raises error"), *ExceptionHandler.GetException(), TEXT("not found"))
```

<a id="sym-334158"></a>

## END_DEFINE_SPEC::__anon8e63117b0502::__anon8e63117b0a02::__anon8e63117b0b02

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 134 · function

```
void END_DEFINE_SPEC::__anon8e63117b0502::__anon8e63117b0a02::__anon8e63117b0b02()
```

Лямбда AST · строки 134–139

```
133 Захват лямбды — [this]
135 Вызывает ULogsToolset::GetLogEntries( TEXT("LogThisCategoryDoesNotExist_XYZ123"), TEXT(""), 0)
```

<a id="sym-334159"></a>

## END_DEFINE_SPEC::__anon8e63117b0502::__anon8e63117b0c02

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 146 · function

```
END_DEFINE_SPEC::__anon8e63117b0502::__anon8e63117b0c02()
```

Лямбда AST · строки 146–161

```
145 Захват лямбды — [this]
147 Объявляет — constexpr int32 Limit = 5;
148 Цикл — for (int32 i = 0; i < Limit * 2; ++i)
150   Вызывает UE_LOGF(TestLogCategory, Verbose, "Log testing %d", i)
152 Объявляет — FString LogCategory = TestLogCategory.GetCategoryName().ToString();
153 Объявляет — TArray<FString> All = ULogsToolset::GetLogEntries(LogCategory, TEXT(""), 0);
154 Объявляет — TArray<FString> Limited = ULogsToolset::GetLogEntries(LogCategory, TEXT(""), Limit);
155 Вызывает TestLessEqual(TEXT("At most MaxEntries returned"), Limited.Num(), Limit)
156 Если (All.Num() >= Limit)
158   Вызывает TestEqual(TEXT("Returns the most recent entries"), Limited, TArray<FString>(All.GetData() + All.Num() - Limit, Limit))
```

<a id="sym-334160"></a>

## END_DEFINE_SPEC::__anon8e63117b0502::__anon8e63117b0d02

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 164 · function

```
END_DEFINE_SPEC::__anon8e63117b0502::__anon8e63117b0d02()
```

Лямбда AST · строки 164–173

```
163 Захват лямбды — [this]
165 Объявляет — const FString Marker = FString::Printf( TEXT("LogsToolsetCombinedMarker_%s"), *FGuid::NewGuid().ToString());
167 Вызывает UE_LOGF(LogLogsToolsetTest, Log, "%ls", *Marker)
168 Вызывает GLog->Flush()
170 Объявляет — TArray<FString> Entries = ULogsToolset::GetLogEntries( TEXT("LogLogsToolsetTest"), *Marker, 0);
172 Вызывает TestEqual(TEXT("Exactly one combined match"), Entries.Num(), 1)
```

<a id="sym-334161"></a>

## END_DEFINE_SPEC::__anon8e63117b0e02

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 177 · function

```
END_DEFINE_SPEC::__anon8e63117b0e02()
```

Лямбда AST · строки 177–215

```
176 Захват лямбды — [this]
178 Вызывает It(TEXT("Returns a verbosity string for a known category"), [this]() { UE_LOGF(LogLogsToolsetTest, Log, "GetVerbosity probe"); const FString Verbosity = ULogsToolset::GetVerbosity(TEXT("LogLogsToolsetTest")); TestNotEqual(TEXT("Verbosity is non-empty"), *Verbosity, TEXT("")); })
185 Вызывает It(TEXT("Returns empty string for an unknown category"), [this]() { const FString Verbosity = ULogsToolset::GetVerbosity(TEXT("LogThisCategoryDoesNotExist_XYZ123")); TestEqual(TEXT("Returns empty string for unknown category"), Verbosity, TEXT("")); })
192 Вызывает It(TEXT("Raises an error for an unknown category"), [this]() { FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn([this]() -> void { ULogsToolset::GetVerbosity(TEXT("LogThisCategoryDoesNotExist_XYZ123")); }); TestContains( TEXT("GetVerbosity raises error with an unknown category"), ExceptionHandler.GetException(), TEXT("not found")); })
204 Вызывает It(TEXT("Raises an error for an empty category"), [this]() { FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn([this]() -> void { ULogsToolset::GetVerbosity(TEXT("")); }); TestContains( TEXT("GetVerbosity raises error with an empty category"), ExceptionHandler.GetException(), TEXT("Category cannot be empty")); })
```

<a id="sym-334162"></a>

## END_DEFINE_SPEC::__anon8e63117b0e02::__anon8e63117b0f02

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 179 · function

```
END_DEFINE_SPEC::__anon8e63117b0e02::__anon8e63117b0f02()
```

Лямбда AST · строки 179–183

```
178 Захват лямбды — [this]
180 Вызывает UE_LOGF(LogLogsToolsetTest, Log, "GetVerbosity probe")
181 Объявляет — const FString Verbosity = ULogsToolset::GetVerbosity(TEXT("LogLogsToolsetTest"));
182 Вызывает TestNotEqual(TEXT("Verbosity is non-empty"), *Verbosity, TEXT(""))
```

<a id="sym-334163"></a>

## END_DEFINE_SPEC::__anon8e63117b0e02::__anon8e63117b1002

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 186 · function

```
END_DEFINE_SPEC::__anon8e63117b0e02::__anon8e63117b1002()
```

Лямбда AST · строки 186–190

```
185 Захват лямбды — [this]
187 Объявляет — const FString Verbosity = ULogsToolset::GetVerbosity(TEXT("LogThisCategoryDoesNotExist_XYZ123"));
189 Вызывает TestEqual(TEXT("Returns empty string for unknown category"), Verbosity, TEXT(""))
```

<a id="sym-334164"></a>

## END_DEFINE_SPEC::__anon8e63117b0e02::__anon8e63117b1102

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 193 · function

```
END_DEFINE_SPEC::__anon8e63117b0e02::__anon8e63117b1102()
```

Лямбда AST · строки 193–202

```
192 Захват лямбды — [this]
194 Объявляет — FToolCallExceptionHandler ExceptionHandler;
195 Вызывает ExceptionHandler.CaptureErrorsIn([this]() -> void { ULogsToolset::GetVerbosity(TEXT("LogThisCategoryDoesNotExist_XYZ123")); })
199 Вызывает TestContains( TEXT("GetVerbosity raises error with an unknown category"), ExceptionHandler.GetException(), TEXT("not found"))
```

<a id="sym-334165"></a>

## END_DEFINE_SPEC::__anon8e63117b0e02::__anon8e63117b1102::__anon8e63117b1202

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 196 · function

```
void END_DEFINE_SPEC::__anon8e63117b0e02::__anon8e63117b1102::__anon8e63117b1202()
```

Лямбда AST · строки 196–198

```
195 Захват лямбды — [this]
197 Вызывает ULogsToolset::GetVerbosity(TEXT("LogThisCategoryDoesNotExist_XYZ123"))
```

<a id="sym-334166"></a>

## END_DEFINE_SPEC::__anon8e63117b0e02::__anon8e63117b1302

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 205 · function

```
END_DEFINE_SPEC::__anon8e63117b0e02::__anon8e63117b1302()
```

Лямбда AST · строки 205–214

```
204 Захват лямбды — [this]
206 Объявляет — FToolCallExceptionHandler ExceptionHandler;
207 Вызывает ExceptionHandler.CaptureErrorsIn([this]() -> void { ULogsToolset::GetVerbosity(TEXT("")); })
211 Вызывает TestContains( TEXT("GetVerbosity raises error with an empty category"), ExceptionHandler.GetException(), TEXT("Category cannot be empty"))
```

<a id="sym-334167"></a>

## END_DEFINE_SPEC::__anon8e63117b0e02::__anon8e63117b1302::__anon8e63117b1402

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 208 · function

```
void END_DEFINE_SPEC::__anon8e63117b0e02::__anon8e63117b1302::__anon8e63117b1402()
```

Лямбда AST · строки 208–210

```
207 Захват лямбды — [this]
209 Вызывает ULogsToolset::GetVerbosity(TEXT(""))
```

<a id="sym-334168"></a>

## END_DEFINE_SPEC::__anon8e63117b1502

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 218 · function

```
END_DEFINE_SPEC::__anon8e63117b1502()
```

Лямбда AST · строки 218–262

```
217 Захват лямбды — [this]
219 Вызывает It(TEXT("Can round-trip a verbosity change"), [this]() { const FString Category = TEXT("LogLogsToolsetTest"); const FString Original = ULogsToolset::GetVerbosity(Category); if (!TestNotEqual(TEXT("Category verbosity is readable"), *Original, TEXT(""))) { return; } ULogsToolset::SetVerbosity(Category, TEXT("Warning")); TestEqual(TEXT("Verbosity set to Warning"), ULogsToolset::GetVerbosity(Category), FString(TEXT("Warning"))); ULogsToolset::SetVerbosity(Category, Original); TestEqual(TEXT("Verbosity restored"), ULogsToolset::GetVerbosity(Category), Original); })
237 Вызывает It(TEXT("Raises an error for an empty category"), [this]() { FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn([this]() -> void { ULogsToolset::SetVerbosity(TEXT(""), TEXT("Display")); }); TestContains( TEXT("SetVerbosity raises error with an empty category"), ExceptionHandler.GetException(), TEXT("Category cannot be empty")); })
249 Вызывает It(TEXT("Raises an error for an invalid verbosity"), [this]() { FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn([this]() -> void { ULogsToolset::SetVerbosity( TestLogCategory.GetCategoryName().ToString(), TEXT("NotAVerbosity")); }); TestContains( TEXT("SetVerbosity raises error with an invalid category"), ExceptionHandler.GetException(), TEXT("is not a valid verbosity level")); })
```

<a id="sym-334169"></a>

## END_DEFINE_SPEC::__anon8e63117b1502::__anon8e63117b1602

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 220 · function

```
END_DEFINE_SPEC::__anon8e63117b1502::__anon8e63117b1602()
```

Лямбда AST · строки 220–235

```
219 Захват лямбды — [this]
221 Объявляет — const FString Category = TEXT("LogLogsToolsetTest");
222 Объявляет — const FString Original = ULogsToolset::GetVerbosity(Category);
223 Если (!TestNotEqual(TEXT("Category verbosity is readable"), *Original, TEXT("")))
225   Завершает вызов без значения
228 Вызывает ULogsToolset::SetVerbosity(Category, TEXT("Warning"))
229 Вызывает TestEqual(TEXT("Verbosity set to Warning"), ULogsToolset::GetVerbosity(Category), FString(TEXT("Warning")))
232 Вызывает ULogsToolset::SetVerbosity(Category, Original)
233 Вызывает TestEqual(TEXT("Verbosity restored"), ULogsToolset::GetVerbosity(Category), Original)
```

<a id="sym-334170"></a>

## END_DEFINE_SPEC::__anon8e63117b1502::__anon8e63117b1702

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 238 · function

```
END_DEFINE_SPEC::__anon8e63117b1502::__anon8e63117b1702()
```

Лямбда AST · строки 238–247

```
237 Захват лямбды — [this]
239 Объявляет — FToolCallExceptionHandler ExceptionHandler;
240 Вызывает ExceptionHandler.CaptureErrorsIn([this]() -> void { ULogsToolset::SetVerbosity(TEXT(""), TEXT("Display")); })
244 Вызывает TestContains( TEXT("SetVerbosity raises error with an empty category"), ExceptionHandler.GetException(), TEXT("Category cannot be empty"))
```

<a id="sym-334171"></a>

## END_DEFINE_SPEC::__anon8e63117b1502::__anon8e63117b1702::__anon8e63117b1802

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 241 · function

```
void END_DEFINE_SPEC::__anon8e63117b1502::__anon8e63117b1702::__anon8e63117b1802()
```

Лямбда AST · строки 241–243

```
240 Захват лямбды — [this]
242 Вызывает ULogsToolset::SetVerbosity(TEXT(""), TEXT("Display"))
```

<a id="sym-334172"></a>

## END_DEFINE_SPEC::__anon8e63117b1502::__anon8e63117b1902

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 250 · function

```
END_DEFINE_SPEC::__anon8e63117b1502::__anon8e63117b1902()
```

Лямбда AST · строки 250–261

```
249 Захват лямбды — [this]
251 Объявляет — FToolCallExceptionHandler ExceptionHandler;
252 Вызывает ExceptionHandler.CaptureErrorsIn([this]() -> void { ULogsToolset::SetVerbosity( TestLogCategory.GetCategoryName().ToString(), TEXT("NotAVerbosity")); })
258 Вызывает TestContains( TEXT("SetVerbosity raises error with an invalid category"), ExceptionHandler.GetException(), TEXT("is not a valid verbosity level"))
```

<a id="sym-334173"></a>

## END_DEFINE_SPEC::__anon8e63117b1502::__anon8e63117b1902::__anon8e63117b1a02

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/Tests/LogsToolsetTest.cpp, строка 253 · function

```
void END_DEFINE_SPEC::__anon8e63117b1502::__anon8e63117b1902::__anon8e63117b1a02()
```

Лямбда AST · строки 253–257

```
252 Захват лямбды — [this]
254 Вызывает ULogsToolset::SetVerbosity( TestLogCategory.GetCategoryName().ToString(), TEXT("NotAVerbosity"))
```

<a id="sym-334174"></a>

## __anon4fcc6b5c0111::GetASCFromActor

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/AbilitySystemInspectorToolset.cpp, строка 22 · function

```
UAbilitySystemComponent * __anon4fcc6b5c0111::GetASCFromActor(AActor * Actor)
```

AST · строки 22–42

```
24 Если (!Actor)
26   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Actor is null."))
27   Возвращает nullptr
30 Объявляет — UAbilitySystemComponent* ASC = UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(Actor);
33 Если (!ASC)
35   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Actor '%s' does not have an AbilitySystemComponent."), *Actor->GetActorLabel()))
38   Возвращает nullptr
41 Возвращает ASC
```

<a id="sym-334175"></a>

## UAbilitySystemInspectorToolset::GetAttributeValues

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/AbilitySystemInspectorToolset.cpp, строка 45 · function

```
TArray<FRuntimeAttributeValue> UAbilitySystemInspectorToolset::GetAttributeValues(AActor * Actor)
```

AST · строки 45–95

```
47 Объявляет — UAbilitySystemComponent* ASC = GetASCFromActor(Actor);
48 Если (!ASC)
50   Возвращает {}
53 Объявляет — AActor* OwnerActor = ASC->GetOwner();
55 Объявляет — TArray<FRuntimeAttributeValue> Results;
57 Перебор — for (const UAttributeSet* Set : ASC->GetSpawnedAttributes())
59   Если (!Set)
61     Переходит к следующей итерации — continue;
64   Объявляет — UClass* SetClass = Set->GetClass();
65   Объявляет — const FString SetClassName = SetClass->GetName();
67   Объявляет — TArray<FGameplayAttribute> Attributes;
68   Вызывает UAttributeSet::GetAttributesFromSetClass(SetClass, Attributes)
70   Перебор — for (const FGameplayAttribute& Attr : Attributes)
72     Объявляет — bool bFoundBase = false;
73     Объявляет — bool bFoundCurrent = false;
74     Объявляет — const float BaseVal = UAbilitySystemBlueprintLibrary::GetFloatAttributeBase(OwnerActor, Attr, bFoundBase);
76     Объявляет — const float CurrentVal = UAbilitySystemBlueprintLibrary::GetFloatAttribute(OwnerActor, Attr, bFoundCurrent);
79     Объявляет — FRuntimeAttributeValue Info;
80     Записывает в Info.AttributeName значение Attr.GetName()
81     Записывает в Info.SetClassName значение SetClassName
82     Записывает в Info.FullName значение FString::Printf(TEXT("%s.%s"), *SetClassName, *Info.AttributeName)
83     Записывает в Info.BaseValue значение bFoundBase ? BaseVal : 0.f
84     Записывает в Info.CurrentValue значение bFoundCurrent ? CurrentVal : 0.f
85     Вызывает Results.Add(Info)
89 Вызывает Results.Sort([](const FRuntimeAttributeValue& A, const FRuntimeAttributeValue& B) { return A.FullName < B.FullName; })
94 Возвращает Results
```

<a id="sym-334176"></a>

## UAbilitySystemInspectorToolset::GetAttributeValues::__anon4fcc6b5c0202

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/AbilitySystemInspectorToolset.cpp, строка 90 · function

```
UAbilitySystemInspectorToolset::GetAttributeValues::__anon4fcc6b5c0202(const FRuntimeAttributeValue& A, const FRuntimeAttributeValue& B)
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — []
91 Возвращает A.FullName < B.FullName
```

<a id="sym-334177"></a>

## UAbilitySystemInspectorToolset::GetActiveEffects

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/AbilitySystemInspectorToolset.cpp, строка 97 · function

```
TArray<FActiveEffectInfo> UAbilitySystemInspectorToolset::GetActiveEffects(AActor * Actor)
```

AST · строки 97–146

```
99 Объявляет — UAbilitySystemComponent* ASC = GetASCFromActor(Actor);
100 Если (!ASC)
102   Возвращает {}
105 Объявляет — TArray<FActiveEffectInfo> Results;
107 Объявляет — const float WorldTime = ASC->GetWorld() ? ASC->GetWorld()->GetTimeSeconds() : 0.f;
109 Объявляет — const FActiveGameplayEffectsContainer& Container = ASC->GetActiveGameplayEffects();
110 Перебор — for (const FActiveGameplayEffect& ActiveEffect : &Container)
112   Если (ActiveEffect.IsPendingRemove)
114     Переходит к следующей итерации — continue;
117   Объявляет — const UGameplayEffect* GEDef = ActiveEffect.Spec.Def.Get();
119   Объявляет — FActiveEffectInfo Info;
120   Записывает в Info.EffectName значение GEDef ? GEDef->GetName() : TEXT("Unknown")
121   Записывает в Info.StackCount значение UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectStackCount(ActiveEffect.Handle)
123   Записывает в Info.TotalDuration значение ActiveEffect.GetDuration()
124   Записывает в Info.RemainingDuration значение ActiveEffect.GetTimeRemaining(WorldTime)
127   Если (GEDef)
129     Объявляет — const FGameplayTagContainer& GrantedTags = UAbilitySystemBlueprintLibrary::GetGameplayEffectGrantedTags(GEDef->GetClass());
131     Перебор — for (const FGameplayTag& Tag : GrantedTags)
133       Вызывает Info.GrantedTags.Add(Tag.ToString())
137   Вызывает Results.Add(Info)
140 Вызывает Results.Sort([](const FActiveEffectInfo& A, const FActiveEffectInfo& B) { return A.EffectName < B.EffectName; })
145 Возвращает Results
```

<a id="sym-334178"></a>

## UAbilitySystemInspectorToolset::GetActiveEffects::__anon4fcc6b5c0302

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/AbilitySystemInspectorToolset.cpp, строка 141 · function

```
UAbilitySystemInspectorToolset::GetActiveEffects::__anon4fcc6b5c0302(const FActiveEffectInfo& A, const FActiveEffectInfo& B)
```

Лямбда AST · строки 141–143

```
140 Захват лямбды — []
142 Возвращает A.EffectName < B.EffectName
```

<a id="sym-334179"></a>

## UAbilitySystemInspectorToolset::GetGrantedAbilities

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/AbilitySystemInspectorToolset.cpp, строка 148 · function

```
TArray<FGrantedAbilityInfo> UAbilitySystemInspectorToolset::GetGrantedAbilities(AActor * Actor)
```

AST · строки 148–173

```
150 Объявляет — UAbilitySystemComponent* ASC = GetASCFromActor(Actor);
151 Если (!ASC)
153   Возвращает {}
156 Объявляет — TArray<FGrantedAbilityInfo> Results;
158 Перебор — for (const FGameplayAbilitySpec& Spec : ASC->GetActivatableAbilities())
160   Объявляет — FGrantedAbilityInfo Info;
161   Записывает в Info.AbilityName значение Spec.Ability ? Spec.Ability->GetClass()->GetName() : TEXT("Unknown")
162   Записывает в Info.Level значение Spec.Level
163   Записывает в Info.bIsActive значение Spec.IsActive()
164   Вызывает Results.Add(Info)
167 Вызывает Results.Sort([](const FGrantedAbilityInfo& A, const FGrantedAbilityInfo& B) { return A.AbilityName < B.AbilityName; })
172 Возвращает Results
```

<a id="sym-334180"></a>

## UAbilitySystemInspectorToolset::GetGrantedAbilities::__anon4fcc6b5c0402

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/AbilitySystemInspectorToolset.cpp, строка 168 · function

```
UAbilitySystemInspectorToolset::GetGrantedAbilities::__anon4fcc6b5c0402(const FGrantedAbilityInfo& A, const FGrantedAbilityInfo& B)
```

Лямбда AST · строки 168–170

```
167 Захват лямбды — []
169 Возвращает A.AbilityName < B.AbilityName
```

<a id="sym-334181"></a>

## UAbilitySystemInspectorToolset::GetActiveTags

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/AbilitySystemInspectorToolset.cpp, строка 175 · function

```
TArray<FString> UAbilitySystemInspectorToolset::GetActiveTags(AActor * Actor)
```

AST · строки 175–191

```
177 Объявляет — UAbilitySystemComponent* ASC = GetASCFromActor(Actor);
178 Если (!ASC)
180   Возвращает {}
183 Объявляет — TArray<FString> TagStrings;
184 Перебор — for (const FGameplayTag& Tag : ASC->GetOwnedGameplayTags())
186   Вызывает TagStrings.Add(Tag.ToString())
189 Вызывает TagStrings.Sort()
190 Возвращает TagStrings
```

<a id="sym-334182"></a>

## UAbilitySystemInspectorToolset::GetAttributeValues

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/AbilitySystemInspectorToolset.h, строка 102 · prototype

```
TArray<FRuntimeAttributeValue> UAbilitySystemInspectorToolset::GetAttributeValues(AActor * Actor)
```

[Разбор связанной реализации](symbols-0335.md#sym-334175)

Комментарий исходника

```
Returns the current base and modified values of all gameplay attributes
on the actor's AbilitySystemComponent.
@param Actor  The target actor.
@return A list of attribute values sorted by full name.
  Raises a script error if Actor is null or has no ASC.
```

<a id="sym-334183"></a>

## UAbilitySystemInspectorToolset::GetActiveEffects

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/AbilitySystemInspectorToolset.h, строка 112 · prototype

```
TArray<FActiveEffectInfo> UAbilitySystemInspectorToolset::GetActiveEffects(AActor * Actor)
```

[Разбор связанной реализации](symbols-0335.md#sym-334177)

Комментарий исходника

```
Returns all gameplay effects currently active on the actor's
AbilitySystemComponent.
@param Actor  The target actor.
@return A list of active effect summaries sorted by effect name.
  Raises a script error if Actor is null or has no ASC.
```

<a id="sym-334184"></a>

## UAbilitySystemInspectorToolset::GetGrantedAbilities

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/AbilitySystemInspectorToolset.h, строка 121 · prototype

```
TArray<FGrantedAbilityInfo> UAbilitySystemInspectorToolset::GetGrantedAbilities(AActor * Actor)
```

[Разбор связанной реализации](symbols-0335.md#sym-334179)

Комментарий исходника

```
Returns all abilities granted to the actor's AbilitySystemComponent.
@param Actor  The target actor.
@return A list of granted ability summaries sorted by ability name.
  Raises a script error if Actor is null or has no ASC.
```

<a id="sym-334185"></a>

## UAbilitySystemInspectorToolset::GetActiveTags

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/AbilitySystemInspectorToolset.h, строка 131 · prototype

```
TArray<FString> UAbilitySystemInspectorToolset::GetActiveTags(AActor * Actor)
```

[Разбор связанной реализации](symbols-0335.md#sym-334181)

Комментарий исходника

```
Returns the gameplay tags currently owned by the actor's
AbilitySystemComponent (includes loose tags, effect-granted tags, etc.).
@param Actor  The target actor.
@return A sorted list of gameplay tag name strings.
  Raises a script error if Actor is null or has no ASC.
```

<a id="sym-334186"></a>

## __anon5a76ce920111::BuildClassInfo

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/AttributeSetToolset.cpp, строка 17 · function

```
FAttributeSetClassInfo __anon5a76ce920111::BuildClassInfo(UClass * Class)
```

AST · строки 17–44

```
19 Объявляет — FAttributeSetClassInfo Info;
20 Записывает в Info.ClassName значение Class->GetName()
23 Если (UBlueprintGeneratedClass* BPGC = Cast<UBlueprintGeneratedClass>(Class))
25   Если (UBlueprint* BP = Cast<UBlueprint>(BPGC->ClassGeneratedBy))
27     Записывает в Info.AssetPath значение BP->GetPathName()
31 Объявляет — TArray<FGameplayAttribute> Attributes;
32 Вызывает UAttributeSet::GetAttributesFromSetClass(Class, Attributes)
34 Перебор — for (const FGameplayAttribute& Attr : Attributes)
36   Объявляет — FGameplayAttributeInfo AttrInfo;
37   Записывает в AttrInfo.AttributeName значение Attr.GetName()
38   Записывает в AttrInfo.SetClassName значение Info.ClassName
39   Записывает в AttrInfo.FullName значение FString::Printf(TEXT("%s.%s"), *Info.ClassName, *AttrInfo.AttributeName)
40   Вызывает Info.Attributes.Add(AttrInfo)
43 Возвращает Info
```

<a id="sym-334187"></a>

## UAttributeSetToolset::FindAttributeSetClasses

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/AttributeSetToolset.cpp, строка 47 · function

```
TArray<FAttributeSetClassInfo> UAttributeSetToolset::FindAttributeSetClasses()
```

AST · строки 47–71

```
49 Объявляет — TArray<FAttributeSetClassInfo> Results;
52 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
54   Объявляет — UClass* Class = *ClassIt;
55   Если (!Class->IsChildOf(UAttributeSet::StaticClass()) || Class == UAttributeSet::StaticClass() || Class->HasAnyClassFlags(CLASS_Abstract))
59     Переходит к следующей итерации — continue;
62   Вызывает Results.Add(BuildClassInfo(Class))
65 Вызывает Results.Sort([](const FAttributeSetClassInfo& A, const FAttributeSetClassInfo& B) { return A.ClassName < B.ClassName; })
70 Возвращает Results
```

<a id="sym-334188"></a>

## UAttributeSetToolset::FindAttributeSetClasses::__anon5a76ce920202

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/AttributeSetToolset.cpp, строка 66 · function

```
UAttributeSetToolset::FindAttributeSetClasses::__anon5a76ce920202(const FAttributeSetClassInfo& A, const FAttributeSetClassInfo& B)
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — []
67 Возвращает A.ClassName < B.ClassName
```

<a id="sym-334189"></a>

## UAttributeSetToolset::ListAttributes

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/AttributeSetToolset.cpp, строка 73 · function

```
TArray<FGameplayAttributeInfo> UAttributeSetToolset::ListAttributes(const FString & ClassName)
```

AST · строки 73–110

```
76 Объявляет — UClass* FoundClass = nullptr;
77 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
79   Объявляет — UClass* Class = *ClassIt;
80   Если (Class->GetName() == ClassName && Class->IsChildOf(UAttributeSet::StaticClass()))
82     Записывает в FoundClass значение Class
83     Выходит из ближайшего цикла или switch — break;
87 Если (!FoundClass)
89   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("AttributeSet class '%s' not found. Use FindAttributeSetClasses to list available classes."), *ClassName))
92   Возвращает {}
95 Объявляет — TArray<FGameplayAttribute> Attributes;
96 Вызывает UAttributeSet::GetAttributesFromSetClass(FoundClass, Attributes)
98 Объявляет — TArray<FGameplayAttributeInfo> Results;
99 Вызывает Results.Reserve(Attributes.Num())
100 Перебор — for (const FGameplayAttribute& Attr : Attributes)
102   Объявляет — FGameplayAttributeInfo Info;
103   Записывает в Info.AttributeName значение Attr.GetName()
104   Записывает в Info.SetClassName значение ClassName
105   Записывает в Info.FullName значение FString::Printf(TEXT("%s.%s"), *ClassName, *Info.AttributeName)
106   Вызывает Results.Add(Info)
109 Возвращает Results
```

<a id="sym-334190"></a>

## UAttributeSetToolset::FindAttributeSetClasses

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/AttributeSetToolset.h, строка 61 · prototype

```
TArray<FAttributeSetClassInfo> UAttributeSetToolset::FindAttributeSetClasses()
```

[Разбор связанной реализации](symbols-0335.md#sym-334187)

Комментарий исходника

```
Returns all AttributeSet subclasses found in the project, including their attributes.
Covers both native C++ subclasses and Blueprint subclasses discovered via the asset registry.
@return A list of attribute set descriptors sorted by class name.
```

<a id="sym-334191"></a>

## UAttributeSetToolset::ListAttributes

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/AttributeSetToolset.h, строка 70 · prototype

```
TArray<FGameplayAttributeInfo> UAttributeSetToolset::ListAttributes(const FString & ClassName)
```

[Разбор связанной реализации](symbols-0335.md#sym-334189)

Комментарий исходника

```
Returns the gameplay attributes defined on a specific AttributeSet class.
@param ClassName The UClass name to look up, e.g. "UMyHealthSet".
  Raises a script error if the class is not found or is not an AttributeSet subclass.
@return A list of attribute descriptors defined on the class.
```

<a id="sym-334192"></a>

## FGASToolsetsModule::StartupModule

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/GASToolsets.cpp, строка 13 · function

```
void FGASToolsetsModule::StartupModule()
```

AST · строки 13–18

```
15 Вызывает UToolsetRegistry::RegisterToolsetClass(UGameplayCueToolset::StaticClass())
16 Вызывает UToolsetRegistry::RegisterToolsetClass(UAttributeSetToolset::StaticClass())
17 Вызывает UToolsetRegistry::RegisterToolsetClass(UAbilitySystemInspectorToolset::StaticClass())
```

<a id="sym-334193"></a>

## FGASToolsetsModule::ShutdownModule

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/GASToolsets.cpp, строка 20 · function

```
void FGASToolsetsModule::ShutdownModule()
```

AST · строки 20–28

```
22 Если (UObjectInitialized())
24   Вызывает UToolsetRegistry::UnregisterToolsetClass(UAbilitySystemInspectorToolset::StaticClass())
25   Вызывает UToolsetRegistry::UnregisterToolsetClass(UAttributeSetToolset::StaticClass())
26   Вызывает UToolsetRegistry::UnregisterToolsetClass(UGameplayCueToolset::StaticClass())
```

<a id="sym-334194"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/GASToolsets.cpp, строка 30 · prototype

```
IMPLEMENT_MODULE(FGASToolsetsModule,GASToolsets)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-334195"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/GASToolsets.cpp, строка 31 · prototype

```
DEFINE_LOG_CATEGORY(LogGASToolsets)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-334196"></a>

## __anond91c5a5f0111::CollectDescendantTagNames

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/GameplayCueToolset.cpp, строка 27 · function

```
TArray<FString> __anond91c5a5f0111::CollectDescendantTagNames(const TSharedPtr<FGameplayTagNode> & ParentNode)
```

AST · строки 27–41

```
29 Объявляет — TArray<FString> TagNames;
30 Объявляет — TArray<TSharedPtr<FGameplayTagNode>> Queue = ParentNode->GetChildTagNodes();
31 Цикл с условием — while (Queue.Num() > 0)
33   Объявляет — TSharedPtr<FGameplayTagNode> Node = Queue.Pop(EAllowShrinking::No);
34   Если (Node.IsValid())
36     Вызывает TagNames.Add(Node->GetCompleteTagName().ToString())
37     Вызывает Queue.Append(Node->GetChildTagNodes())
40 Возвращает TagNames
```

<a id="sym-334197"></a>

## __anond91c5a5f0111::CollectNotifyAssets

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/GameplayCueToolset.cpp, строка 43 · function

```
void __anond91c5a5f0111::CollectNotifyAssets(UClass * BaseClass,const FString & NotifyType,TArray<FGameplayCueNotifyInfo> & OutInfos)
```

AST · строки 43–72

```
47 Объявляет — IAssetRegistry& Registry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
50 Объявляет — FARFilter Filter;
51 Вызывает Filter.ClassPaths.Add(BaseClass->GetClassPathName())
52 Записывает в Filter.bRecursiveClasses значение true
53 Записывает в Filter.bRecursivePaths значение true
55 Объявляет — TArray<FAssetData> AssetDataList;
56 Вызывает Registry.GetAssets(Filter, AssetDataList)
58 Перебор — for (const FAssetData& Data : AssetDataList)
60   Объявляет — FString CueTagValue;
61   Если (!Data.GetTagValue(GameplayCueNameProperty, CueTagValue) || CueTagValue.IsEmpty())
63     Переходит к следующей итерации — continue;
66   Объявляет — FGameplayCueNotifyInfo& Info = OutInfos.AddDefaulted_GetRef();
67   Записывает в Info.CueTag значение CueTagValue
68   Записывает в Info.AssetPath значение Data.GetSoftObjectPath().ToString()
69   Записывает в Info.AssetName значение Data.AssetName.ToString()
70   Записывает в Info.NotifyType значение NotifyType
```

<a id="sym-334198"></a>

## UGameplayCueToolset::ListCues

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/GameplayCueToolset.cpp, строка 75 · function

```
TArray<FString> UGameplayCueToolset::ListCues(const FString & ParentTag)
```

AST · строки 75–95

```
77 Объявляет — UGameplayTagsManager& TagManager = UGameplayTagsManager::Get();
79 Объявляет — const FString& RootName = ParentTag.IsEmpty() ? GameplayCueRootTag : ParentTag;
80 Объявляет — TSharedPtr<FGameplayTagNode> RootNode = TagManager.FindTagNode(FName(*RootName));
82 Если (!RootNode.IsValid())
84   Если (!ParentTag.IsEmpty())
86     Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("Gameplay tag '%s' does not exist."), *ParentTag))
89   Возвращает {}
92 Объявляет — TArray<FString> TagNames = CollectDescendantTagNames(RootNode);
93 Вызывает TagNames.Sort()
94 Возвращает TagNames
```

<a id="sym-334199"></a>

## UGameplayCueToolset::GetCueInfo

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/GameplayCueToolset.cpp, строка 97 · function

```
FGameplayCueInfo UGameplayCueToolset::GetCueInfo(const FString & CueTag)
```

AST · строки 97–139

```
99 Объявляет — UGameplayTagsManager& TagManager = UGameplayTagsManager::Get();
100 Если (!TagManager.FindTagNode(FName(*CueTag)).IsValid())
102   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("Gameplay cue tag '%s' does not exist."), *CueTag))
104   Возвращает FGameplayCueInfo()
107 Объявляет — FGameplayCueInfo Info;
108 Записывает в Info.Tag значение CueTag
109 Записывает в Info.NotifyType значение TEXT("None")
111 Объявляет — IAssetRegistry& Registry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
114 Объявляет — const auto TryFindNotify = [&Registry, &CueTag, &Info](UClass* BaseClass, const FString& Type) -> bool { FARFilter Filter; Filter.ClassPaths.Add(BaseClass->GetClassPathName()); Filter.bRecursiveClasses = true; Filter.TagsAndValues.Add(GameplayCueNameProperty, CueTag); TArray<FAssetData> Results; Registry.GetAssets(Filter, Results); if (Results.Num() > 0) { Info.NotifyAssetPath = Results[0].GetSoftObjectPath().ToString(); Info.NotifyType = Type; return true; } return false; };
133 Если (!TryFindNotify(UGameplayCueNotify_Static::StaticClass(), TEXT("Static")))
135   Вызывает TryFindNotify(AGameplayCueNotify_Actor::StaticClass(), TEXT("Actor"))
138 Возвращает Info
```

<a id="sym-334200"></a>

## UGameplayCueToolset::GetCueInfo::__anond91c5a5f0202

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/GameplayCueToolset.cpp, строка 115 · function

```
bool UGameplayCueToolset::GetCueInfo::__anond91c5a5f0202(UClass* BaseClass, const FString& Type)
```

Лямбда AST · строки 115–131

```
114 Захват лямбды — [&Registry, &CueTag, &Info]
116 Объявляет — FARFilter Filter;
117 Вызывает Filter.ClassPaths.Add(BaseClass->GetClassPathName())
118 Записывает в Filter.bRecursiveClasses значение true
119 Вызывает Filter.TagsAndValues.Add(GameplayCueNameProperty, CueTag)
121 Объявляет — TArray<FAssetData> Results;
122 Вызывает Registry.GetAssets(Filter, Results)
124 Если (Results.Num() > 0)
126   Записывает в Info.NotifyAssetPath значение Results[0].GetSoftObjectPath().ToString()
127   Записывает в Info.NotifyType значение Type
128   Возвращает true
130 Возвращает false
```

<a id="sym-334201"></a>

## UGameplayCueToolset::ExecuteCueOnSelectedActor

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/GameplayCueToolset.cpp, строка 141 · function

```
bool UGameplayCueToolset::ExecuteCueOnSelectedActor(const FString & CueTag,float NormalizedMagnitude,FVector Location,FVector Normal)
```

AST · строки 141–183

```
144 Если (!GEditor)
146   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Editor not found."))
147   Возвращает false
150 Объявляет — AActor* TargetActor = nullptr;
151 Цикл — for (FSelectionIterator Iter(*GEditor->GetSelectedActors()); Iter; ++Iter)
153   Если (AActor* Actor = Cast<AActor>(*Iter))
155     Записывает в TargetActor значение Actor
156     Выходит из ближайшего цикла или switch — break;
160 Если (!TargetActor)
162   Вызывает UKismetSystemLibrary::RaiseScriptError( TEXT("No actor selected. Select an actor in the editor before executing the cue."))
164   Возвращает false
167 Объявляет — const FGameplayTag Tag = UGameplayTagsManager::Get().RequestGameplayTag(FName(*CueTag), false);
169 Если (!Tag.IsValid())
171   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("Gameplay cue tag '%s' does not exist."), *CueTag))
173   Возвращает false
176 Объявляет — FGameplayCueParameters Params;
177 Записывает в Params.NormalizedMagnitude значение NormalizedMagnitude
178 Записывает в Params.Location значение Location
179 Записывает в Params.Normal значение Normal
181 Вызывает UGameplayCueManager::ExecuteGameplayCue_NonReplicated(TargetActor, Tag, Params)
182 Возвращает true
```

<a id="sym-334202"></a>

## UGameplayCueToolset::FindCueNotifyAssets

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/GameplayCueToolset.cpp, строка 185 · function

```
TArray<FGameplayCueNotifyInfo> UGameplayCueToolset::FindCueNotifyAssets(const FString & ParentTag)
```

AST · строки 185–216

```
187 Объявляет — TArray<FGameplayCueNotifyInfo> Infos;
188 Вызывает CollectNotifyAssets(UGameplayCueNotify_Static::StaticClass(), TEXT("Static"), Infos)
189 Вызывает CollectNotifyAssets(AGameplayCueNotify_Actor::StaticClass(), TEXT("Actor"), Infos)
191 Если (!ParentTag.IsEmpty())
193   Объявляет — UGameplayTagsManager& TagManager = UGameplayTagsManager::Get();
194   Объявляет — const FGameplayTag FilterTag = TagManager.RequestGameplayTag(FName(*ParentTag), false);
195   Если (!FilterTag.IsValid())
197     Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("Parent tag '%s' does not exist."), *ParentTag))
199     Возвращает {}
202   Вызывает Infos.RemoveAll([&TagManager, FilterTag](const FGameplayCueNotifyInfo& Item) { const FGameplayTag ItemTag = TagManager.RequestGameplayTag(FName(*Item.CueTag), false); return !ItemTag.IsValid() || !ItemTag.MatchesTag(FilterTag); })
210 Вызывает Infos.Sort([](const FGameplayCueNotifyInfo& A, const FGameplayCueNotifyInfo& B) { return A.CueTag < B.CueTag; })
215 Возвращает Infos
```

<a id="sym-334203"></a>

## UGameplayCueToolset::FindCueNotifyAssets::__anond91c5a5f0302

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/GameplayCueToolset.cpp, строка 203 · function

```
UGameplayCueToolset::FindCueNotifyAssets::__anond91c5a5f0302(const FGameplayCueNotifyInfo& Item)
```

Лямбда AST · строки 203–207

```
202 Захват лямбды — [&TagManager, FilterTag]
204 Объявляет — const FGameplayTag ItemTag = TagManager.RequestGameplayTag(FName(*Item.CueTag), false);
206 Возвращает !ItemTag.IsValid() || !ItemTag.MatchesTag(FilterTag)
```

<a id="sym-334204"></a>

## UGameplayCueToolset::FindCueNotifyAssets::__anond91c5a5f0402

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/GameplayCueToolset.cpp, строка 211 · function

```
UGameplayCueToolset::FindCueNotifyAssets::__anond91c5a5f0402(const FGameplayCueNotifyInfo& A, const FGameplayCueNotifyInfo& B)
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — []
212 Возвращает A.CueTag < B.CueTag
```

<a id="sym-334205"></a>

## UGameplayCueToolset::CreateCueNotifyAsset

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/GameplayCueToolset.cpp, строка 218 · function

```
FString UGameplayCueToolset::CreateCueNotifyAsset(const FString & CueTag,const FString & PackagePath,const FString & AssetName,bool bIsActor)
```

AST · строки 218–287

```
222 Если (CueTag.IsEmpty())
224   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("CueTag cannot be empty."))
225   Возвращает FString()
227 Если (PackagePath.IsEmpty())
229   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("PackagePath cannot be empty."))
230   Возвращает FString()
232 Если (AssetName.IsEmpty())
234   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("AssetName cannot be empty."))
235   Возвращает FString()
238 Объявляет — const FGameplayTag Tag = UGameplayTagsManager::Get().RequestGameplayTag(FName(*CueTag), false);
240 Если (!Tag.IsValid())
242   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Gameplay cue tag '%s' does not exist. Add it first with AddCueTag."), *CueTag))
244   Возвращает FString()
247 Объявляет — const FString FullPackagePath = PackagePath / AssetName;
248 Объявляет — UPackage* Package = CreatePackage(*FullPackagePath);
249 Если (!Package)
251   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("Failed to create package at '%s'."), *FullPackagePath))
253   Возвращает FString()
256 Объявляет — UClass* NotifyClass = bIsActor ? AGameplayCueNotify_Actor::StaticClass() : UGameplayCueNotify_Static::StaticClass();
260 Объявляет — UBlueprint* NewBP = FKismetEditorUtilities::CreateBlueprint( NotifyClass, Package, FName(*AssetName), BPTYPE_Normal, UBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass(), FName("GameplayCueToolset"));
265 Если (!NewBP || !NewBP->GeneratedClass || !NewBP->GeneratedClass->GetDefaultObject())
267   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("Failed to create GameplayCueNotify Blueprint '%s'."), *AssetName))
269   Возвращает FString()
272 Если (!bIsActor)
274   Объявляет — UGameplayCueNotify_Static* CDO = Cast<UGameplayCueNotify_Static>(NewBP->GeneratedClass->GetDefaultObject());
275   Записывает в CDO->GameplayCueTag значение Tag
276   Записывает в CDO->GameplayCueName значение Tag.GetTagName()
278 Иначе
280   Объявляет — AGameplayCueNotify_Actor* CDO = Cast<AGameplayCueNotify_Actor>(NewBP->GeneratedClass->GetDefaultObject());
281   Записывает в CDO->GameplayCueTag значение Tag
282   Записывает в CDO->GameplayCueName значение Tag.GetTagName()
285 Вызывает NewBP->MarkPackageDirty()
286 Возвращает NewBP->GetPathName()
```

<a id="sym-334206"></a>

## UGameplayCueToolset::AddCueTag

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/GameplayCueToolset.cpp, строка 289 · function

```
bool UGameplayCueToolset::AddCueTag(const FString & CueTag,const FString & Comment)
```

AST · строки 289–315

```
291 Если (CueTag.IsEmpty())
293   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("CueTag cannot be empty."))
294   Возвращает false
297 Если (!CueTag.StartsWith(GameplayCueRootTag + TEXT(".")))
299   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Gameplay cue tags must begin with '%s.' (got '%s')."), *GameplayCueRootTag, *CueTag))
302   Возвращает false
305 Объявляет — IGameplayTagsEditorModule& EditorModule = FModuleManager::LoadModuleChecked<IGameplayTagsEditorModule>("GameplayTagsEditor");
308 Объявляет — const bool bSuccess = EditorModule.AddNewGameplayTagToINI(CueTag, Comment, NAME_None);
309 Если (!bSuccess)
311   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("Failed to add gameplay cue tag '%s'."), *CueTag))
314 Возвращает bSuccess
```

<a id="sym-334207"></a>

## UGameplayCueToolset::RemoveCueTag

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/GameplayCueToolset.cpp, строка 317 · function

```
bool UGameplayCueToolset::RemoveCueTag(const FString & CueTag)
```

AST · строки 317–339

```
319 Объявляет — UGameplayTagsManager& TagManager = UGameplayTagsManager::Get();
320 Объявляет — TSharedPtr<FGameplayTagNode> TagNode = TagManager.FindTagNode(FName(*CueTag));
322 Если (!TagNode.IsValid())
324   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("Gameplay cue tag '%s' does not exist."), *CueTag))
326   Возвращает false
329 Объявляет — IGameplayTagsEditorModule& EditorModule = FModuleManager::LoadModuleChecked<IGameplayTagsEditorModule>("GameplayTagsEditor");
332 Объявляет — const bool bSuccess = EditorModule.DeleteTagFromINI(TagNode);
333 Если (!bSuccess)
335   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("Failed to remove gameplay cue tag '%s'."), *CueTag))
338 Возвращает bSuccess
```

<a id="sym-334208"></a>

## UGameplayCueToolset::FindCueTagsWithoutNotifies

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/GameplayCueToolset.cpp, строка 341 · function

```
TArray<FString> UGameplayCueToolset::FindCueTagsWithoutNotifies()
```

AST · строки 341–367

```
343 Объявляет — TArray<FString> AllCueTags = ListCues(FString());
344 Если (AllCueTags.IsEmpty())
346   Возвращает {}
349 Объявляет — TArray<FGameplayCueNotifyInfo> AllNotifies = FindCueNotifyAssets(FString());
350 Объявляет — TSet<FString> TagsWithNotifies;
351 Перебор — for (const FGameplayCueNotifyInfo& Info : AllNotifies)
353   Вызывает TagsWithNotifies.Add(Info.CueTag)
356 Объявляет — TArray<FString> Unimplemented;
357 Перебор — for (const FString& Tag : AllCueTags)
359   Если (!TagsWithNotifies.Contains(Tag))
361     Вызывает Unimplemented.Add(Tag)
365 Вызывает Unimplemented.Sort()
366 Возвращает Unimplemented
```

<a id="sym-334209"></a>

## UGameplayCueToolset::ListCues

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/GameplayCueToolset.h, строка 68 · prototype

```
TArray<FString> UGameplayCueToolset::ListCues(const FString & ParentTag)
```

[Разбор связанной реализации](symbols-0335.md#sym-334198)

Комментарий исходника

```
Returns gameplay cue tags registered in the project.
@param ParentTag If non-empty, only cues descending from this tag are returned.
  For example, passing "GameplayCue.Character" returns all cues under that namespace.
  Pass an empty string to return all tags under the "GameplayCue" root.
@return A sorted list of fully-qualified gameplay cue tag names.
```

<a id="sym-334210"></a>

## UGameplayCueToolset::GetCueInfo

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/GameplayCueToolset.h, строка 77 · prototype

```
FGameplayCueInfo UGameplayCueToolset::GetCueInfo(const FString & CueTag)
```

[Разбор связанной реализации](symbols-0335.md#sym-334199)

Комментарий исходника

```
Returns information about a specific gameplay cue, including its notify asset.
@param CueTag The fully-qualified gameplay cue tag, e.g. "GameplayCue.Character.Death".
@return The cue's notify asset path and type ("Static", "Actor", or "None").
  Raises a script error if the tag does not exist.
```

<a id="sym-334211"></a>

## UGameplayCueToolset::ExecuteCueOnSelectedActor

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/GameplayCueToolset.h, строка 91 · prototype

```
bool UGameplayCueToolset::ExecuteCueOnSelectedActor(const FString & CueTag,float NormalizedMagnitude,FVector Location,FVector Normal)
```

[Разбор связанной реализации](symbols-0335.md#sym-334201)

Комментарий исходника

```
Executes a gameplay cue non-replicated on the currently selected actor in the editor.
Useful for previewing cue effects without network replication.
Requires a PIE session or a configured GameplayCueManager to produce visible results.
@param CueTag The fully-qualified tag of the cue to execute, e.g. "GameplayCue.Character.Death".
@param NormalizedMagnitude A normalized (0.0-1.0) magnitude value passed to the cue.
@param Location World-space location parameter passed to the cue.
@param Normal World-space direction parameter passed to the cue.
@return True if the cue was dispatched. Raises a script error if no actor is selected
  or the tag does not exist.
```

<a id="sym-334212"></a>

## UGameplayCueToolset::FindCueNotifyAssets

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/GameplayCueToolset.h, строка 101 · prototype

```
TArray<FGameplayCueNotifyInfo> UGameplayCueToolset::FindCueNotifyAssets(const FString & ParentTag)
```

[Разбор связанной реализации](symbols-0335.md#sym-334202)

Комментарий исходника

```
Returns all GameplayCueNotify assets found in the project via the asset registry.
@param ParentTag If non-empty, only notifies whose cue tag descends from this tag are returned.
  Pass an empty string to return all notify assets in the project.
@return A list of notify descriptors, sorted by cue tag.
```

<a id="sym-334213"></a>

## UGameplayCueToolset::CreateCueNotifyAsset

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/GameplayCueToolset.h, строка 115 · prototype

```
FString UGameplayCueToolset::CreateCueNotifyAsset(const FString & CueTag,const FString & PackagePath,const FString & AssetName,bool bIsActor)
```

[Разбор связанной реализации](symbols-0335.md#sym-334205)

Комментарий исходника

```
Creates a new GameplayCueNotify Blueprint asset at the specified content browser location.
This should ONLY be called after getting explicit direction or permission from the user.
@param CueTag The gameplay cue tag the notify should respond to.
  The tag must already exist; create it first with AddCueTag if needed.
@param PackagePath The content browser folder for the asset, e.g. "/Game/Effects/Cues".
@param AssetName The file name for the new asset, e.g. "GCN_CharacterDeath".
@param bIsActor If true, creates a GameplayCueNotify_Actor (spawned actor in the world).
  If false, creates a GameplayCueNotify_Static (instant effect, no spawned actor).
@return The object path of the created asset, or an empty string on failure.
```

<a id="sym-334214"></a>

## UGameplayCueToolset::AddCueTag

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/GameplayCueToolset.h, строка 128 · prototype

```
bool UGameplayCueToolset::AddCueTag(const FString & CueTag,const FString & Comment)
```

[Разбор связанной реализации](symbols-0335.md#sym-334206)

Комментарий исходника

```
Adds a new gameplay cue tag to the project.
This should ONLY be called after getting explicit direction or permission from the user.
@param CueTag The fully-qualified tag to add. Must begin with "GameplayCue."
  (e.g. "GameplayCue.Character.Death").
@param Comment An optional developer comment describing the cue's purpose.
@return True if the tag was added successfully.
```

<a id="sym-334215"></a>

## UGameplayCueToolset::RemoveCueTag

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/GameplayCueToolset.h, строка 137 · prototype

```
bool UGameplayCueToolset::RemoveCueTag(const FString & CueTag)
```

[Разбор связанной реализации](symbols-0335.md#sym-334207)

Комментарий исходника

```
Removes a gameplay cue tag from the project.
This should ONLY be called after getting explicit direction or permission from the user.
@param CueTag The fully-qualified cue tag to remove (e.g. "GameplayCue.Character.Death").
@return True if the tag was removed successfully.
```

<a id="sym-334216"></a>

## UGameplayCueToolset::FindCueTagsWithoutNotifies

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/GameplayCueToolset.h, строка 145 · prototype

```
TArray<FString> UGameplayCueToolset::FindCueTagsWithoutNotifies()
```

[Разбор связанной реализации](symbols-0335.md#sym-334208)

Комментарий исходника

```
Returns gameplay cue tags that have no corresponding GameplayCueNotify asset in the project.
Tags without notifies produce no visible effect when triggered at runtime.
@return A sorted list of gameplay cue tag names with no associated notify assets.
```

<a id="sym-334217"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AbilitySystemInspectorToolsetTest.cpp, строка 17 · function

```
END_DEFINE_SPEC(FAbilitySystemInspectorToolsetSpec)
```

Границы Ctags · строки 17–230

```
24 Вызывает Describe(TEXT("With a null actor"), [this]() { It(TEXT("GetAttributeValues returns empty"), [this]() { TArray<FRuntimeAttributeValue> Values = UAbilitySystemInspectorToolset::GetAttributeValues(nullptr); TestEqual(TEXT("Empty"), Values.Num(), 0); }); It(TEXT("GetActiveEffects returns empty"), [this]() { TArray<FActiveEffectInfo> Effects = UAbilitySystemInspectorToolset::GetActiveEffects(nullptr); TestEqual(TEXT("Empty"), Effects.Num(), 0); }); It(TEXT("GetGrantedAbilities returns empty"), [this]() { TArray<FGrantedAbilityInfo> Abilities = UAbilitySystemInspectorToolset::GetGrantedAbilities(nullptr); TestEqual(TEXT("Empty"), Abilities.Num(), 0); }); It(TEXT("GetActiveTags returns empty"), [this]() { TArray<FString> Tags = UAbilitySystemInspectorToolset::GetActiveTags(nullptr); TestEqual(TEXT("Empty"), Tags.Num(), 0); }); })
57 Вызывает Describe(TEXT("With an actor that has no AbilitySystemComponent"), [this]() { BeforeEach([this]() { if (!GEditor) return; UWorld* World = GEditor->GetEditorWorldContext().World(); if (!World) return; FActorSpawnParameters Params; Params.ObjectFlags = RF_Transient; TestActor = World->SpawnActor<AActor>(AActor::StaticClass(), FTransform::Identity, Params); }); AfterEach([this]() { if (TestActor) { TestActor->Destroy(); TestActor = nullptr; } }); It(TEXT("GetAttributeValues returns empty"), [this]() { if (!TestNotNull(TEXT("TestActor"), TestActor)) return; TArray<FRuntimeAttributeValue> Values = UAbilitySystemInspectorToolset::GetAttributeValues(TestActor); TestEqual(TEXT("Empty"), Values.Num(), 0); }); It(TEXT("GetActiveEffects returns empty"), [this]() { if (!TestNotNull(TEXT("TestActor"), TestActor)) return; TArray<FActiveEffectInfo> Effects = UAbilitySystemInspectorToolset::GetActiveEffects(TestActor); TestEqual(TEXT("Empty"), Effects.Num(), 0); }); It(TEXT("GetGrantedAbilities returns empty"), [this]() { if (!TestNotNull(TEXT("TestActor"), TestActor)) return; TArray<FGrantedAbilityInfo> Abilities = UAbilitySystemInspectorToolset::GetGrantedAbilities(TestActor); TestEqual(TEXT("Empty"), Abilities.Num(), 0); }); It(TEXT("GetActiveTags returns empty"), [this]() { if (!TestNotNull(TEXT("TestActor"), TestActor)) return; TArray<FString> Tags = UAbilitySystemInspectorToolset::GetActiveTags(TestActor); TestEqual(TEXT("Empty"), Tags.Num(), 0); }); })
116 Вызывает Describe(TEXT("With an actor that has an AbilitySystemComponent"), [this]() { BeforeEach([this]() { if (!GEditor) return; UWorld* World = GEditor->GetEditorWorldContext().World(); if (!World) return; FActorSpawnParameters Params; Params.ObjectFlags = RF_Transient; TestActor = World->SpawnActor<AGASToolsetsTestActor>( AGASToolsetsTestActor::StaticClass(), FTransform::Identity, Params); if (AGASToolsetsTestActor* GASActor = Cast<AGASToolsetsTestActor>(TestActor)) { GASActor->AbilitySystemComponent->InitStats( UGASToolsetsTestAttributeSet::StaticClass(), nullptr); } }); AfterEach([this]() { if (TestActor) { TestActor->Destroy(); TestActor = nullptr; } }); // --- GetAttributeValues -------------------------------------------------- It(TEXT("GetAttributeValues returns one entry per attribute"), [this]() { if (!TestNotNull(TEXT("TestActor"), TestActor)) return; TArray<FRuntimeAttributeValue> Values = UAbilitySystemInspectorToolset::GetAttributeValues(TestActor); TestEqual(TEXT("Two attributes"), Values.Num(), 2); }); It(TEXT("GetAttributeValues includes Health and MaxHealth"), [this]() { if (!TestNotNull(TEXT("TestActor"), TestActor)) return; TArray<FRuntimeAttributeValue> Values = UAbilitySystemInspectorToolset::GetAttributeValues(TestActor); const bool bHasHealth = Values.ContainsByPredicate( [](const FRuntimeAttributeValue& V) { return V.AttributeName == TEXT("Health"); }); const bool bHasMaxHealth = Values.ContainsByPredicate( [](const FRuntimeAttributeValue& V) { return V.AttributeName == TEXT("MaxHealth"); }); TestTrue(TEXT("Has Health"), bHasHealth); TestTrue(TEXT("Has MaxHealth"), bHasMaxHealth); }); It(TEXT("GetAttributeValues populates SetClassName and FullName"), [this]() { if (!TestNotNull(TEXT("TestActor"), TestActor)) return; TArray<FRuntimeAttributeValue> Values = UAbilitySystemInspectorToolset::GetAttributeValues(TestActor); if (!TestTrue(TEXT("Has values"), Values.Num() > 0)) return; for (const FRuntimeAttributeValue& Value : Values) { TestEqual(TEXT("SetClassName"), Value.SetClassName, TEXT("GASToolsetsTestAttributeSet")); TestEqual(TEXT("FullName"), Value.FullName, FString::Printf(TEXT("GASToolsetsTestAttributeSet.%s"), *Value.AttributeName)); } }); It(TEXT("GetAttributeValues results are sorted by FullName"), [this]() { if (!TestNotNull(TEXT("TestActor"), TestActor)) return; TArray<FRuntimeAttributeValue> Values = UAbilitySystemInspectorToolset::GetAttributeValues(TestActor); for (int32 i = 1; i < Values.Num(); ++i) { TestTrue(TEXT("Sorted"), Values[i - 1].FullName <= Values[i].FullName); } }); // --- Baseline empty results for other tools ------------------------------ It(TEXT("GetActiveEffects returns empty with no active effects"), [this]() { if (!TestNotNull(TEXT("TestActor"), TestActor)) return; TArray<FActiveEffectInfo> Effects = UAbilitySystemInspectorToolset::GetActiveEffects(TestActor); TestEqual(TEXT("No effects"), Effects.Num(), 0); }); It(TEXT("GetGrantedAbilities returns empty with no granted abilities"), [this]() { if (!TestNotNull(TEXT("TestActor"), TestActor)) return; TArray<FGrantedAbilityInfo> Abilities = UAbilitySystemInspectorToolset::GetGrantedAbilities(TestActor); TestEqual(TEXT("No abilities"), Abilities.Num(), 0); }); It(TEXT("GetActiveTags returns empty with no tags"), [this]() { if (!TestNotNull(TEXT("TestActor"), TestActor)) return; TArray<FString> Tags = UAbilitySystemInspectorToolset::GetActiveTags(TestActor); TestEqual(TEXT("No tags"), Tags.Num(), 0); }); })
```

<a id="sym-334218"></a>

## END_DEFINE_SPEC::__anon3e1ddfde0102

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AbilitySystemInspectorToolsetTest.cpp, строка 25 · function

```
END_DEFINE_SPEC::__anon3e1ddfde0102()
```

Лямбда AST · строки 25–52

```
24 Захват лямбды — [this]
26 Вызывает It(TEXT("GetAttributeValues returns empty"), [this]() { TArray<FRuntimeAttributeValue> Values = UAbilitySystemInspectorToolset::GetAttributeValues(nullptr); TestEqual(TEXT("Empty"), Values.Num(), 0); })
33 Вызывает It(TEXT("GetActiveEffects returns empty"), [this]() { TArray<FActiveEffectInfo> Effects = UAbilitySystemInspectorToolset::GetActiveEffects(nullptr); TestEqual(TEXT("Empty"), Effects.Num(), 0); })
40 Вызывает It(TEXT("GetGrantedAbilities returns empty"), [this]() { TArray<FGrantedAbilityInfo> Abilities = UAbilitySystemInspectorToolset::GetGrantedAbilities(nullptr); TestEqual(TEXT("Empty"), Abilities.Num(), 0); })
47 Вызывает It(TEXT("GetActiveTags returns empty"), [this]() { TArray<FString> Tags = UAbilitySystemInspectorToolset::GetActiveTags(nullptr); TestEqual(TEXT("Empty"), Tags.Num(), 0); })
```

<a id="sym-334219"></a>

## END_DEFINE_SPEC::__anon3e1ddfde0102::__anon3e1ddfde0202

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AbilitySystemInspectorToolsetTest.cpp, строка 27 · function

```
END_DEFINE_SPEC::__anon3e1ddfde0102::__anon3e1ddfde0202()
```

Лямбда AST · строки 27–31

```
26 Захват лямбды — [this]
28 Объявляет — TArray<FRuntimeAttributeValue> Values = UAbilitySystemInspectorToolset::GetAttributeValues(nullptr);
30 Вызывает TestEqual(TEXT("Empty"), Values.Num(), 0)
```

<a id="sym-334220"></a>

## END_DEFINE_SPEC::__anon3e1ddfde0102::__anon3e1ddfde0302

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AbilitySystemInspectorToolsetTest.cpp, строка 34 · function

```
END_DEFINE_SPEC::__anon3e1ddfde0102::__anon3e1ddfde0302()
```

Лямбда AST · строки 34–38

```
33 Захват лямбды — [this]
35 Объявляет — TArray<FActiveEffectInfo> Effects = UAbilitySystemInspectorToolset::GetActiveEffects(nullptr);
37 Вызывает TestEqual(TEXT("Empty"), Effects.Num(), 0)
```

<a id="sym-334221"></a>

## END_DEFINE_SPEC::__anon3e1ddfde0102::__anon3e1ddfde0402

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AbilitySystemInspectorToolsetTest.cpp, строка 41 · function

```
END_DEFINE_SPEC::__anon3e1ddfde0102::__anon3e1ddfde0402()
```

Лямбда AST · строки 41–45

```
40 Захват лямбды — [this]
42 Объявляет — TArray<FGrantedAbilityInfo> Abilities = UAbilitySystemInspectorToolset::GetGrantedAbilities(nullptr);
44 Вызывает TestEqual(TEXT("Empty"), Abilities.Num(), 0)
```

<a id="sym-334222"></a>

## END_DEFINE_SPEC::__anon3e1ddfde0102::__anon3e1ddfde0502

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AbilitySystemInspectorToolsetTest.cpp, строка 48 · function

```
END_DEFINE_SPEC::__anon3e1ddfde0102::__anon3e1ddfde0502()
```

Лямбда AST · строки 48–51

```
47 Захват лямбды — [this]
49 Объявляет — TArray<FString> Tags = UAbilitySystemInspectorToolset::GetActiveTags(nullptr);
50 Вызывает TestEqual(TEXT("Empty"), Tags.Num(), 0)
```

<a id="sym-334223"></a>

## END_DEFINE_SPEC::__anon3e1ddfde0602

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AbilitySystemInspectorToolsetTest.cpp, строка 58 · function

```
END_DEFINE_SPEC::__anon3e1ddfde0602()
```

Лямбда AST · строки 58–111

```
57 Захват лямбды — [this]
59 Вызывает BeforeEach([this]() { if (!GEditor) return; UWorld* World = GEditor->GetEditorWorldContext().World(); if (!World) return; FActorSpawnParameters Params; Params.ObjectFlags = RF_Transient; TestActor = World->SpawnActor<AActor>(AActor::StaticClass(), FTransform::Identity, Params); })
72 Вызывает AfterEach([this]() { if (TestActor) { TestActor->Destroy(); TestActor = nullptr; } })
81 Вызывает It(TEXT("GetAttributeValues returns empty"), [this]() { if (!TestNotNull(TEXT("TestActor"), TestActor)) return; TArray<FRuntimeAttributeValue> Values = UAbilitySystemInspectorToolset::GetAttributeValues(TestActor); TestEqual(TEXT("Empty"), Values.Num(), 0); })
89 Вызывает It(TEXT("GetActiveEffects returns empty"), [this]() { if (!TestNotNull(TEXT("TestActor"), TestActor)) return; TArray<FActiveEffectInfo> Effects = UAbilitySystemInspectorToolset::GetActiveEffects(TestActor); TestEqual(TEXT("Empty"), Effects.Num(), 0); })
97 Вызывает It(TEXT("GetGrantedAbilities returns empty"), [this]() { if (!TestNotNull(TEXT("TestActor"), TestActor)) return; TArray<FGrantedAbilityInfo> Abilities = UAbilitySystemInspectorToolset::GetGrantedAbilities(TestActor); TestEqual(TEXT("Empty"), Abilities.Num(), 0); })
105 Вызывает It(TEXT("GetActiveTags returns empty"), [this]() { if (!TestNotNull(TEXT("TestActor"), TestActor)) return; TArray<FString> Tags = UAbilitySystemInspectorToolset::GetActiveTags(TestActor); TestEqual(TEXT("Empty"), Tags.Num(), 0); })
```

<a id="sym-334224"></a>

## END_DEFINE_SPEC::__anon3e1ddfde0602::__anon3e1ddfde0702

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AbilitySystemInspectorToolsetTest.cpp, строка 60 · function

```
END_DEFINE_SPEC::__anon3e1ddfde0602::__anon3e1ddfde0702()
```

Лямбда AST · строки 60–70

```
59 Захват лямбды — [this]
61 Если (!GEditor)
61   Завершает вызов без значения
63 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
64 Если (!World)
64   Завершает вызов без значения
66 Объявляет — FActorSpawnParameters Params;
67 Записывает в Params.ObjectFlags значение RF_Transient
68 Записывает в TestActor значение World->SpawnActor<AActor>(AActor::StaticClass(), FTransform::Identity, Params)
```

<a id="sym-334225"></a>

## END_DEFINE_SPEC::__anon3e1ddfde0602::__anon3e1ddfde0802

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AbilitySystemInspectorToolsetTest.cpp, строка 73 · function

```
END_DEFINE_SPEC::__anon3e1ddfde0602::__anon3e1ddfde0802()
```

Лямбда AST · строки 73–79

```
72 Захват лямбды — [this]
74 Если (TestActor)
76   Вызывает TestActor->Destroy()
77   Записывает в TestActor значение nullptr
```

<a id="sym-334226"></a>

## END_DEFINE_SPEC::__anon3e1ddfde0602::__anon3e1ddfde0902

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AbilitySystemInspectorToolsetTest.cpp, строка 82 · function

```
END_DEFINE_SPEC::__anon3e1ddfde0602::__anon3e1ddfde0902()
```

Лямбда AST · строки 82–87

```
81 Захват лямбды — [this]
83 Если (!TestNotNull(TEXT("TestActor"), TestActor))
83   Завершает вызов без значения
84 Объявляет — TArray<FRuntimeAttributeValue> Values = UAbilitySystemInspectorToolset::GetAttributeValues(TestActor);
86 Вызывает TestEqual(TEXT("Empty"), Values.Num(), 0)
```

<a id="sym-334227"></a>

## END_DEFINE_SPEC::__anon3e1ddfde0602::__anon3e1ddfde0a02

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AbilitySystemInspectorToolsetTest.cpp, строка 90 · function

```
END_DEFINE_SPEC::__anon3e1ddfde0602::__anon3e1ddfde0a02()
```

Лямбда AST · строки 90–95

```
89 Захват лямбды — [this]
91 Если (!TestNotNull(TEXT("TestActor"), TestActor))
91   Завершает вызов без значения
92 Объявляет — TArray<FActiveEffectInfo> Effects = UAbilitySystemInspectorToolset::GetActiveEffects(TestActor);
94 Вызывает TestEqual(TEXT("Empty"), Effects.Num(), 0)
```

<a id="sym-334228"></a>

## END_DEFINE_SPEC::__anon3e1ddfde0602::__anon3e1ddfde0b02

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AbilitySystemInspectorToolsetTest.cpp, строка 98 · function

```
END_DEFINE_SPEC::__anon3e1ddfde0602::__anon3e1ddfde0b02()
```

Лямбда AST · строки 98–103

```
97 Захват лямбды — [this]
99 Если (!TestNotNull(TEXT("TestActor"), TestActor))
99   Завершает вызов без значения
100 Объявляет — TArray<FGrantedAbilityInfo> Abilities = UAbilitySystemInspectorToolset::GetGrantedAbilities(TestActor);
102 Вызывает TestEqual(TEXT("Empty"), Abilities.Num(), 0)
```

<a id="sym-334229"></a>

## END_DEFINE_SPEC::__anon3e1ddfde0602::__anon3e1ddfde0c02

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AbilitySystemInspectorToolsetTest.cpp, строка 106 · function

```
END_DEFINE_SPEC::__anon3e1ddfde0602::__anon3e1ddfde0c02()
```

Лямбда AST · строки 106–110

```
105 Захват лямбды — [this]
107 Если (!TestNotNull(TEXT("TestActor"), TestActor))
107   Завершает вызов без значения
108 Объявляет — TArray<FString> Tags = UAbilitySystemInspectorToolset::GetActiveTags(TestActor);
109 Вызывает TestEqual(TEXT("Empty"), Tags.Num(), 0)
```

<a id="sym-334230"></a>

## END_DEFINE_SPEC::__anon3e1ddfde0d02

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AbilitySystemInspectorToolsetTest.cpp, строка 117 · function

```
END_DEFINE_SPEC::__anon3e1ddfde0d02()
```

Лямбда AST · строки 117–229

```
116 Захват лямбды — [this]
118 Вызывает BeforeEach([this]() { if (!GEditor) return; UWorld* World = GEditor->GetEditorWorldContext().World(); if (!World) return; FActorSpawnParameters Params; Params.ObjectFlags = RF_Transient; TestActor = World->SpawnActor<AGASToolsetsTestActor>( AGASToolsetsTestActor::StaticClass(), FTransform::Identity, Params); if (AGASToolsetsTestActor* GASActor = Cast<AGASToolsetsTestActor>(TestActor)) { GASActor->AbilitySystemComponent->InitStats( UGASToolsetsTestAttributeSet::StaticClass(), nullptr); } })
137 Вызывает AfterEach([this]() { if (TestActor) { TestActor->Destroy(); TestActor = nullptr; } })
148 Вызывает It(TEXT("GetAttributeValues returns one entry per attribute"), [this]() { if (!TestNotNull(TEXT("TestActor"), TestActor)) return; TArray<FRuntimeAttributeValue> Values = UAbilitySystemInspectorToolset::GetAttributeValues(TestActor); TestEqual(TEXT("Two attributes"), Values.Num(), 2); })
156 Вызывает It(TEXT("GetAttributeValues includes Health and MaxHealth"), [this]() { if (!TestNotNull(TEXT("TestActor"), TestActor)) return; TArray<FRuntimeAttributeValue> Values = UAbilitySystemInspectorToolset::GetAttributeValues(TestActor); const bool bHasHealth = Values.ContainsByPredicate( [](const FRuntimeAttributeValue& V) { return V.AttributeName == TEXT("Health"); }); const bool bHasMaxHealth = Values.ContainsByPredicate( [](const FRuntimeAttributeValue& V) { return V.AttributeName == TEXT("MaxHealth"); }); TestTrue(TEXT("Has Health"), bHasHealth); TestTrue(TEXT("Has MaxHealth"), bHasMaxHealth); })
177 Вызывает It(TEXT("GetAttributeValues populates SetClassName and FullName"), [this]() { if (!TestNotNull(TEXT("TestActor"), TestActor)) return; TArray<FRuntimeAttributeValue> Values = UAbilitySystemInspectorToolset::GetAttributeValues(TestActor); if (!TestTrue(TEXT("Has values"), Values.Num() > 0)) return; for (const FRuntimeAttributeValue& Value : Values) { TestEqual(TEXT("SetClassName"), Value.SetClassName, TEXT("GASToolsetsTestAttributeSet")); TestEqual(TEXT("FullName"), Value.FullName, FString::Printf(TEXT("GASToolsetsTestAttributeSet.%s"), *Value.AttributeName)); } })
194 Вызывает It(TEXT("GetAttributeValues results are sorted by FullName"), [this]() { if (!TestNotNull(TEXT("TestActor"), TestActor)) return; TArray<FRuntimeAttributeValue> Values = UAbilitySystemInspectorToolset::GetAttributeValues(TestActor); for (int32 i = 1; i < Values.Num(); ++i) { TestTrue(TEXT("Sorted"), Values[i - 1].FullName <= Values[i].FullName); } })
207 Вызывает It(TEXT("GetActiveEffects returns empty with no active effects"), [this]() { if (!TestNotNull(TEXT("TestActor"), TestActor)) return; TArray<FActiveEffectInfo> Effects = UAbilitySystemInspectorToolset::GetActiveEffects(TestActor); TestEqual(TEXT("No effects"), Effects.Num(), 0); })
215 Вызывает It(TEXT("GetGrantedAbilities returns empty with no granted abilities"), [this]() { if (!TestNotNull(TEXT("TestActor"), TestActor)) return; TArray<FGrantedAbilityInfo> Abilities = UAbilitySystemInspectorToolset::GetGrantedAbilities(TestActor); TestEqual(TEXT("No abilities"), Abilities.Num(), 0); })
223 Вызывает It(TEXT("GetActiveTags returns empty with no tags"), [this]() { if (!TestNotNull(TEXT("TestActor"), TestActor)) return; TArray<FString> Tags = UAbilitySystemInspectorToolset::GetActiveTags(TestActor); TestEqual(TEXT("No tags"), Tags.Num(), 0); })
```

<a id="sym-334231"></a>

## END_DEFINE_SPEC::__anon3e1ddfde0d02::__anon3e1ddfde0e02

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AbilitySystemInspectorToolsetTest.cpp, строка 119 · function

```
END_DEFINE_SPEC::__anon3e1ddfde0d02::__anon3e1ddfde0e02()
```

Лямбда AST · строки 119–135

```
118 Захват лямбды — [this]
120 Если (!GEditor)
120   Завершает вызов без значения
122 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
123 Если (!World)
123   Завершает вызов без значения
125 Объявляет — FActorSpawnParameters Params;
126 Записывает в Params.ObjectFlags значение RF_Transient
127 Записывает в TestActor значение World->SpawnActor<AGASToolsetsTestActor>( AGASToolsetsTestActor::StaticClass(), FTransform::Identity, Params)
130 Если (AGASToolsetsTestActor* GASActor = Cast<AGASToolsetsTestActor>(TestActor))
132   Вызывает GASActor->AbilitySystemComponent->InitStats( UGASToolsetsTestAttributeSet::StaticClass(), nullptr)
```

<a id="sym-334232"></a>

## END_DEFINE_SPEC::__anon3e1ddfde0d02::__anon3e1ddfde0f02

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AbilitySystemInspectorToolsetTest.cpp, строка 138 · function

```
END_DEFINE_SPEC::__anon3e1ddfde0d02::__anon3e1ddfde0f02()
```

Лямбда AST · строки 138–144

```
137 Захват лямбды — [this]
139 Если (TestActor)
141   Вызывает TestActor->Destroy()
142   Записывает в TestActor значение nullptr
```

<a id="sym-334233"></a>

## END_DEFINE_SPEC::__anon3e1ddfde0d02::__anon3e1ddfde1002

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AbilitySystemInspectorToolsetTest.cpp, строка 149 · function

```
END_DEFINE_SPEC::__anon3e1ddfde0d02::__anon3e1ddfde1002()
```

Лямбда AST · строки 149–154

```
148 Захват лямбды — [this]
150 Если (!TestNotNull(TEXT("TestActor"), TestActor))
150   Завершает вызов без значения
151 Объявляет — TArray<FRuntimeAttributeValue> Values = UAbilitySystemInspectorToolset::GetAttributeValues(TestActor);
153 Вызывает TestEqual(TEXT("Two attributes"), Values.Num(), 2)
```

<a id="sym-334234"></a>

## END_DEFINE_SPEC::__anon3e1ddfde0d02::__anon3e1ddfde1102

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AbilitySystemInspectorToolsetTest.cpp, строка 157 · function

```
END_DEFINE_SPEC::__anon3e1ddfde0d02::__anon3e1ddfde1102()
```

Лямбда AST · строки 157–175

```
156 Захват лямбды — [this]
158 Если (!TestNotNull(TEXT("TestActor"), TestActor))
158   Завершает вызов без значения
159 Объявляет — TArray<FRuntimeAttributeValue> Values = UAbilitySystemInspectorToolset::GetAttributeValues(TestActor);
162 Объявляет — const bool bHasHealth = Values.ContainsByPredicate( [](const FRuntimeAttributeValue& V) { return V.AttributeName == TEXT("Health"); });
167 Объявляет — const bool bHasMaxHealth = Values.ContainsByPredicate( [](const FRuntimeAttributeValue& V) { return V.AttributeName == TEXT("MaxHealth"); });
173 Вызывает TestTrue(TEXT("Has Health"), bHasHealth)
174 Вызывает TestTrue(TEXT("Has MaxHealth"), bHasMaxHealth)
```

<a id="sym-334235"></a>

## END_DEFINE_SPEC::__anon3e1ddfde0d02::__anon3e1ddfde1102::__anon3e1ddfde1202

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AbilitySystemInspectorToolsetTest.cpp, строка 164 · function

```
END_DEFINE_SPEC::__anon3e1ddfde0d02::__anon3e1ddfde1102::__anon3e1ddfde1202(const FRuntimeAttributeValue& V)
```

Лямбда AST · строки 164–166

```
163 Захват лямбды — []
165 Возвращает V.AttributeName == TEXT("Health")
```

<a id="sym-334236"></a>

## END_DEFINE_SPEC::__anon3e1ddfde0d02::__anon3e1ddfde1102::__anon3e1ddfde1302

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AbilitySystemInspectorToolsetTest.cpp, строка 169 · function

```
END_DEFINE_SPEC::__anon3e1ddfde0d02::__anon3e1ddfde1102::__anon3e1ddfde1302(const FRuntimeAttributeValue& V)
```

Лямбда AST · строки 169–171

```
168 Захват лямбды — []
170 Возвращает V.AttributeName == TEXT("MaxHealth")
```

<a id="sym-334237"></a>

## END_DEFINE_SPEC::__anon3e1ddfde0d02::__anon3e1ddfde1402

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AbilitySystemInspectorToolsetTest.cpp, строка 178 · function

```
END_DEFINE_SPEC::__anon3e1ddfde0d02::__anon3e1ddfde1402()
```

Лямбда AST · строки 178–192

```
177 Захват лямбды — [this]
179 Если (!TestNotNull(TEXT("TestActor"), TestActor))
179   Завершает вызов без значения
180 Объявляет — TArray<FRuntimeAttributeValue> Values = UAbilitySystemInspectorToolset::GetAttributeValues(TestActor);
182 Если (!TestTrue(TEXT("Has values"), Values.Num() > 0))
182   Завершает вызов без значения
184 Перебор — for (const FRuntimeAttributeValue& Value : Values)
186   Вызывает TestEqual(TEXT("SetClassName"), Value.SetClassName, TEXT("GASToolsetsTestAttributeSet"))
188   Вызывает TestEqual(TEXT("FullName"), Value.FullName, FString::Printf(TEXT("GASToolsetsTestAttributeSet.%s"), *Value.AttributeName))
```

<a id="sym-334238"></a>

## END_DEFINE_SPEC::__anon3e1ddfde0d02::__anon3e1ddfde1502

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AbilitySystemInspectorToolsetTest.cpp, строка 195 · function

```
END_DEFINE_SPEC::__anon3e1ddfde0d02::__anon3e1ddfde1502()
```

Лямбда AST · строки 195–203

```
194 Захват лямбды — [this]
196 Если (!TestNotNull(TEXT("TestActor"), TestActor))
196   Завершает вызов без значения
197 Объявляет — TArray<FRuntimeAttributeValue> Values = UAbilitySystemInspectorToolset::GetAttributeValues(TestActor);
199 Цикл — for (int32 i = 1; i < Values.Num(); ++i)
201   Вызывает TestTrue(TEXT("Sorted"), Values[i - 1].FullName <= Values[i].FullName)
```

<a id="sym-334239"></a>

## END_DEFINE_SPEC::__anon3e1ddfde0d02::__anon3e1ddfde1602

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AbilitySystemInspectorToolsetTest.cpp, строка 208 · function

```
END_DEFINE_SPEC::__anon3e1ddfde0d02::__anon3e1ddfde1602()
```

Лямбда AST · строки 208–213

```
207 Захват лямбды — [this]
209 Если (!TestNotNull(TEXT("TestActor"), TestActor))
209   Завершает вызов без значения
210 Объявляет — TArray<FActiveEffectInfo> Effects = UAbilitySystemInspectorToolset::GetActiveEffects(TestActor);
212 Вызывает TestEqual(TEXT("No effects"), Effects.Num(), 0)
```

<a id="sym-334240"></a>

## END_DEFINE_SPEC::__anon3e1ddfde0d02::__anon3e1ddfde1702

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AbilitySystemInspectorToolsetTest.cpp, строка 216 · function

```
END_DEFINE_SPEC::__anon3e1ddfde0d02::__anon3e1ddfde1702()
```

Лямбда AST · строки 216–221

```
215 Захват лямбды — [this]
217 Если (!TestNotNull(TEXT("TestActor"), TestActor))
217   Завершает вызов без значения
218 Объявляет — TArray<FGrantedAbilityInfo> Abilities = UAbilitySystemInspectorToolset::GetGrantedAbilities(TestActor);
220 Вызывает TestEqual(TEXT("No abilities"), Abilities.Num(), 0)
```

<a id="sym-334241"></a>

## END_DEFINE_SPEC::__anon3e1ddfde0d02::__anon3e1ddfde1802

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AbilitySystemInspectorToolsetTest.cpp, строка 224 · function

```
END_DEFINE_SPEC::__anon3e1ddfde0d02::__anon3e1ddfde1802()
```

Лямбда AST · строки 224–228

```
223 Захват лямбды — [this]
225 Если (!TestNotNull(TEXT("TestActor"), TestActor))
225   Завершает вызов без значения
226 Объявляет — TArray<FString> Tags = UAbilitySystemInspectorToolset::GetActiveTags(TestActor);
227 Вызывает TestEqual(TEXT("No tags"), Tags.Num(), 0)
```

<a id="sym-334242"></a>

## AGASToolsetsTestActor::AGASToolsetsTestActor

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AbilitySystemInspectorToolsetTest.h, строка 20 · function

```
AGASToolsetsTestActor::AGASToolsetsTestActor()
```

AST · строки 20–24

```
22 Записывает в AbilitySystemComponent значение CreateDefaultSubobject<UAbilitySystemComponent>(TEXT("AbilitySystemComponent"))
```

<a id="sym-334243"></a>

## AGASToolsetsTestActor::GetAbilitySystemComponent

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AbilitySystemInspectorToolsetTest.h, строка 26 · function

```
UAbilitySystemComponent * AGASToolsetsTestActor::GetAbilitySystemComponent() const
```

AST · строки 26–29

```
28 Возвращает AbilitySystemComponent
```

<a id="sym-334244"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AttributeSetToolsetTest.cpp, строка 12 · function

```
FAttributeSetToolsetSpec,"AI.Toolsets.GASToolsets.AttributeSetToolset",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter END_DEFINE_SPEC(FAttributeSetToolsetSpec)
```

Границы Ctags · строки 12–136

```
16 Вызывает Describe(TEXT("FindAttributeSetClasses"), [this]() { It(TEXT("Returns at least one class"), [this]() { TArray<FAttributeSetClassInfo> Classes = UAttributeSetToolset::FindAttributeSetClasses(); TestTrue(TEXT("At least one class found"), Classes.Num() > 0); }); It(TEXT("Includes the test attribute set class"), [this]() { TArray<FAttributeSetClassInfo> Classes = UAttributeSetToolset::FindAttributeSetClasses(); const FAttributeSetClassInfo* Found = Classes.FindByPredicate( [](const FAttributeSetClassInfo& Info) { return Info.ClassName == TEXT("GASToolsetsTestAttributeSet"); }); TestNotNull(TEXT("Test class present"), Found); }); It(TEXT("Reports correct attribute count for the test class"), [this]() { TArray<FAttributeSetClassInfo> Classes = UAttributeSetToolset::FindAttributeSetClasses(); const FAttributeSetClassInfo* Found = Classes.FindByPredicate( [](const FAttributeSetClassInfo& Info) { return Info.ClassName == TEXT("GASToolsetsTestAttributeSet"); }); if (!TestNotNull(TEXT("Test class present"), Found)) return; TestEqual(TEXT("Two attributes"), Found->Attributes.Num(), 2); }); It(TEXT("Populates FullName and SetClassName on each attribute"), [this]() { TArray<FAttributeSetClassInfo> Classes = UAttributeSetToolset::FindAttributeSetClasses(); const FAttributeSetClassInfo* Found = Classes.FindByPredicate( [](const FAttributeSetClassInfo& Info) { return Info.ClassName == TEXT("GASToolsetsTestAttributeSet"); }); if (!TestNotNull(TEXT("Test class present"), Found)) return; for (const FGameplayAttributeInfo& Attr : Found->Attributes) { TestFalse(TEXT("AttributeName is not empty"), Attr.AttributeName.IsEmpty()); TestEqual(TEXT("SetClassName matches class"), Attr.SetClassName, TEXT("GASToolsetsTestAttributeSet")); TestTrue(TEXT("FullName starts with class name"), Attr.FullName.StartsWith(TEXT("GASToolsetsTestAttributeSet."))); } }); It(TEXT("Results are sorted by class name"), [this]() { TArray<FAttributeSetClassInfo> Classes = UAttributeSetToolset::FindAttributeSetClasses(); for (int32 i = 1; i < Classes.Num(); ++i) { TestTrue(TEXT("Classes are sorted"), Classes[i - 1].ClassName <= Classes[i].ClassName); } }); It(TEXT("Does not include the abstract UAttributeSet base class"), [this]() { TArray<FAttributeSetClassInfo> Classes = UAttributeSetToolset::FindAttributeSetClasses(); const bool bContainsBase = Classes.ContainsByPredicate( [](const FAttributeSetClassInfo& Info) { return Info.ClassName == TEXT("AttributeSet"); }); TestFalse(TEXT("Base class excluded"), bContainsBase); }); })
90 Вызывает Describe(TEXT("ListAttributes"), [this]() { It(TEXT("Returns the correct number of attributes for a valid class"), [this]() { TArray<FGameplayAttributeInfo> Attrs = UAttributeSetToolset::ListAttributes(TEXT("GASToolsetsTestAttributeSet")); TestEqual(TEXT("Two attributes"), Attrs.Num(), 2); }); It(TEXT("Includes Health and MaxHealth attributes"), [this]() { TArray<FGameplayAttributeInfo> Attrs = UAttributeSetToolset::ListAttributes(TEXT("GASToolsetsTestAttributeSet")); const bool bHasHealth = Attrs.ContainsByPredicate( [](const FGameplayAttributeInfo& Info) { return Info.AttributeName == TEXT("Health"); }); const bool bHasMaxHealth = Attrs.ContainsByPredicate( [](const FGameplayAttributeInfo& Info) { return Info.AttributeName == TEXT("MaxHealth"); }); TestTrue(TEXT("Has Health"), bHasHealth); TestTrue(TEXT("Has MaxHealth"), bHasMaxHealth); }); It(TEXT("FullName is formatted as SetClass.AttributeName"), [this]() { TArray<FGameplayAttributeInfo> Attrs = UAttributeSetToolset::ListAttributes(TEXT("GASToolsetsTestAttributeSet")); if (!TestTrue(TEXT("Has attributes"), Attrs.Num() > 0)) return; for (const FGameplayAttributeInfo& Attr : Attrs) { const FString ExpectedFullName = FString::Printf(TEXT("GASToolsetsTestAttributeSet.%s"), *Attr.AttributeName); TestEqual(TEXT("FullName format"), Attr.FullName, ExpectedFullName); TestEqual(TEXT("SetClassName"), Attr.SetClassName, TEXT("GASToolsetsTestAttributeSet")); } }); })
```

<a id="sym-334245"></a>

## END_DEFINE_SPEC::__anonda0ad3940102

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AttributeSetToolsetTest.cpp, строка 17 · function

```
END_DEFINE_SPEC::__anonda0ad3940102()
```

Лямбда AST · строки 17–88

```
16 Захват лямбды — [this]
18 Вызывает It(TEXT("Returns at least one class"), [this]() { TArray<FAttributeSetClassInfo> Classes = UAttributeSetToolset::FindAttributeSetClasses(); TestTrue(TEXT("At least one class found"), Classes.Num() > 0); })
24 Вызывает It(TEXT("Includes the test attribute set class"), [this]() { TArray<FAttributeSetClassInfo> Classes = UAttributeSetToolset::FindAttributeSetClasses(); const FAttributeSetClassInfo* Found = Classes.FindByPredicate( [](const FAttributeSetClassInfo& Info) { return Info.ClassName == TEXT("GASToolsetsTestAttributeSet"); }); TestNotNull(TEXT("Test class present"), Found); })
35 Вызывает It(TEXT("Reports correct attribute count for the test class"), [this]() { TArray<FAttributeSetClassInfo> Classes = UAttributeSetToolset::FindAttributeSetClasses(); const FAttributeSetClassInfo* Found = Classes.FindByPredicate( [](const FAttributeSetClassInfo& Info) { return Info.ClassName == TEXT("GASToolsetsTestAttributeSet"); }); if (!TestNotNull(TEXT("Test class present"), Found)) return; TestEqual(TEXT("Two attributes"), Found->Attributes.Num(), 2); })
48 Вызывает It(TEXT("Populates FullName and SetClassName on each attribute"), [this]() { TArray<FAttributeSetClassInfo> Classes = UAttributeSetToolset::FindAttributeSetClasses(); const FAttributeSetClassInfo* Found = Classes.FindByPredicate( [](const FAttributeSetClassInfo& Info) { return Info.ClassName == TEXT("GASToolsetsTestAttributeSet"); }); if (!TestNotNull(TEXT("Test class present"), Found)) return; for (const FGameplayAttributeInfo& Attr : Found->Attributes) { TestFalse(TEXT("AttributeName is not empty"), Attr.AttributeName.IsEmpty()); TestEqual(TEXT("SetClassName matches class"), Attr.SetClassName, TEXT("GASToolsetsTestAttributeSet")); TestTrue(TEXT("FullName starts with class name"), Attr.FullName.StartsWith(TEXT("GASToolsetsTestAttributeSet."))); } })
68 Вызывает It(TEXT("Results are sorted by class name"), [this]() { TArray<FAttributeSetClassInfo> Classes = UAttributeSetToolset::FindAttributeSetClasses(); for (int32 i = 1; i < Classes.Num(); ++i) { TestTrue(TEXT("Classes are sorted"), Classes[i - 1].ClassName <= Classes[i].ClassName); } })
78 Вызывает It(TEXT("Does not include the abstract UAttributeSet base class"), [this]() { TArray<FAttributeSetClassInfo> Classes = UAttributeSetToolset::FindAttributeSetClasses(); const bool bContainsBase = Classes.ContainsByPredicate( [](const FAttributeSetClassInfo& Info) { return Info.ClassName == TEXT("AttributeSet"); }); TestFalse(TEXT("Base class excluded"), bContainsBase); })
```

<a id="sym-334246"></a>

## END_DEFINE_SPEC::__anonda0ad3940102::__anonda0ad3940202

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AttributeSetToolsetTest.cpp, строка 19 · function

```
END_DEFINE_SPEC::__anonda0ad3940102::__anonda0ad3940202()
```

Лямбда AST · строки 19–22

```
18 Захват лямбды — [this]
20 Объявляет — TArray<FAttributeSetClassInfo> Classes = UAttributeSetToolset::FindAttributeSetClasses();
21 Вызывает TestTrue(TEXT("At least one class found"), Classes.Num() > 0)
```

<a id="sym-334247"></a>

## END_DEFINE_SPEC::__anonda0ad3940102::__anonda0ad3940302

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AttributeSetToolsetTest.cpp, строка 25 · function

```
END_DEFINE_SPEC::__anonda0ad3940102::__anonda0ad3940302()
```

Лямбда AST · строки 25–33

```
24 Захват лямбды — [this]
26 Объявляет — TArray<FAttributeSetClassInfo> Classes = UAttributeSetToolset::FindAttributeSetClasses();
27 Объявляет — const FAttributeSetClassInfo* Found = Classes.FindByPredicate( [](const FAttributeSetClassInfo& Info) { return Info.ClassName == TEXT("GASToolsetsTestAttributeSet"); });
32 Вызывает TestNotNull(TEXT("Test class present"), Found)
```

<a id="sym-334248"></a>

## END_DEFINE_SPEC::__anonda0ad3940102::__anonda0ad3940302::__anonda0ad3940402

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AttributeSetToolsetTest.cpp, строка 29 · function

```
END_DEFINE_SPEC::__anonda0ad3940102::__anonda0ad3940302::__anonda0ad3940402(const FAttributeSetClassInfo& Info)
```

Лямбда AST · строки 29–31

```
28 Захват лямбды — []
30 Возвращает Info.ClassName == TEXT("GASToolsetsTestAttributeSet")
```

<a id="sym-334249"></a>

## END_DEFINE_SPEC::__anonda0ad3940102::__anonda0ad3940502

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AttributeSetToolsetTest.cpp, строка 36 · function

```
END_DEFINE_SPEC::__anonda0ad3940102::__anonda0ad3940502()
```

Лямбда AST · строки 36–46

```
35 Захват лямбды — [this]
37 Объявляет — TArray<FAttributeSetClassInfo> Classes = UAttributeSetToolset::FindAttributeSetClasses();
38 Объявляет — const FAttributeSetClassInfo* Found = Classes.FindByPredicate( [](const FAttributeSetClassInfo& Info) { return Info.ClassName == TEXT("GASToolsetsTestAttributeSet"); });
43 Если (!TestNotNull(TEXT("Test class present"), Found))
43   Завершает вызов без значения
45 Вызывает TestEqual(TEXT("Two attributes"), Found->Attributes.Num(), 2)
```

<a id="sym-334250"></a>

## END_DEFINE_SPEC::__anonda0ad3940102::__anonda0ad3940502::__anonda0ad3940602

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AttributeSetToolsetTest.cpp, строка 40 · function

```
END_DEFINE_SPEC::__anonda0ad3940102::__anonda0ad3940502::__anonda0ad3940602(const FAttributeSetClassInfo& Info)
```

Лямбда AST · строки 40–42

```
39 Захват лямбды — []
41 Возвращает Info.ClassName == TEXT("GASToolsetsTestAttributeSet")
```

<a id="sym-334251"></a>

## END_DEFINE_SPEC::__anonda0ad3940102::__anonda0ad3940702

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AttributeSetToolsetTest.cpp, строка 49 · function

```
END_DEFINE_SPEC::__anonda0ad3940102::__anonda0ad3940702()
```

Лямбда AST · строки 49–66

```
48 Захват лямбды — [this]
50 Объявляет — TArray<FAttributeSetClassInfo> Classes = UAttributeSetToolset::FindAttributeSetClasses();
51 Объявляет — const FAttributeSetClassInfo* Found = Classes.FindByPredicate( [](const FAttributeSetClassInfo& Info) { return Info.ClassName == TEXT("GASToolsetsTestAttributeSet"); });
56 Если (!TestNotNull(TEXT("Test class present"), Found))
56   Завершает вызов без значения
58 Перебор — for (const FGameplayAttributeInfo& Attr : Found->Attributes)
60   Вызывает TestFalse(TEXT("AttributeName is not empty"), Attr.AttributeName.IsEmpty())
61   Вызывает TestEqual(TEXT("SetClassName matches class"), Attr.SetClassName, TEXT("GASToolsetsTestAttributeSet"))
63   Вызывает TestTrue(TEXT("FullName starts with class name"), Attr.FullName.StartsWith(TEXT("GASToolsetsTestAttributeSet.")))
```

<a id="sym-334252"></a>

## END_DEFINE_SPEC::__anonda0ad3940102::__anonda0ad3940702::__anonda0ad3940802

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AttributeSetToolsetTest.cpp, строка 53 · function

```
END_DEFINE_SPEC::__anonda0ad3940102::__anonda0ad3940702::__anonda0ad3940802(const FAttributeSetClassInfo& Info)
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — []
54 Возвращает Info.ClassName == TEXT("GASToolsetsTestAttributeSet")
```

<a id="sym-334253"></a>

## END_DEFINE_SPEC::__anonda0ad3940102::__anonda0ad3940902

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AttributeSetToolsetTest.cpp, строка 69 · function

```
END_DEFINE_SPEC::__anonda0ad3940102::__anonda0ad3940902()
```

Лямбда AST · строки 69–76

```
68 Захват лямбды — [this]
70 Объявляет — TArray<FAttributeSetClassInfo> Classes = UAttributeSetToolset::FindAttributeSetClasses();
71 Цикл — for (int32 i = 1; i < Classes.Num(); ++i)
73   Вызывает TestTrue(TEXT("Classes are sorted"), Classes[i - 1].ClassName <= Classes[i].ClassName)
```

<a id="sym-334254"></a>

## END_DEFINE_SPEC::__anonda0ad3940102::__anonda0ad3940a02

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AttributeSetToolsetTest.cpp, строка 79 · function

```
END_DEFINE_SPEC::__anonda0ad3940102::__anonda0ad3940a02()
```

Лямбда AST · строки 79–87

```
78 Захват лямбды — [this]
80 Объявляет — TArray<FAttributeSetClassInfo> Classes = UAttributeSetToolset::FindAttributeSetClasses();
81 Объявляет — const bool bContainsBase = Classes.ContainsByPredicate( [](const FAttributeSetClassInfo& Info) { return Info.ClassName == TEXT("AttributeSet"); });
86 Вызывает TestFalse(TEXT("Base class excluded"), bContainsBase)
```

<a id="sym-334255"></a>

## END_DEFINE_SPEC::__anonda0ad3940102::__anonda0ad3940a02::__anonda0ad3940b02

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AttributeSetToolsetTest.cpp, строка 83 · function

```
END_DEFINE_SPEC::__anonda0ad3940102::__anonda0ad3940a02::__anonda0ad3940b02(const FAttributeSetClassInfo& Info)
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — []
84 Возвращает Info.ClassName == TEXT("AttributeSet")
```

<a id="sym-334256"></a>

## END_DEFINE_SPEC::__anonda0ad3940c02

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AttributeSetToolsetTest.cpp, строка 91 · function

```
END_DEFINE_SPEC::__anonda0ad3940c02()
```

Лямбда AST · строки 91–135

```
90 Захват лямбды — [this]
92 Вызывает It(TEXT("Returns the correct number of attributes for a valid class"), [this]() { TArray<FGameplayAttributeInfo> Attrs = UAttributeSetToolset::ListAttributes(TEXT("GASToolsetsTestAttributeSet")); TestEqual(TEXT("Two attributes"), Attrs.Num(), 2); })
99 Вызывает It(TEXT("Includes Health and MaxHealth attributes"), [this]() { TArray<FGameplayAttributeInfo> Attrs = UAttributeSetToolset::ListAttributes(TEXT("GASToolsetsTestAttributeSet")); const bool bHasHealth = Attrs.ContainsByPredicate( [](const FGameplayAttributeInfo& Info) { return Info.AttributeName == TEXT("Health"); }); const bool bHasMaxHealth = Attrs.ContainsByPredicate( [](const FGameplayAttributeInfo& Info) { return Info.AttributeName == TEXT("MaxHealth"); }); TestTrue(TEXT("Has Health"), bHasHealth); TestTrue(TEXT("Has MaxHealth"), bHasMaxHealth); })
119 Вызывает It(TEXT("FullName is formatted as SetClass.AttributeName"), [this]() { TArray<FGameplayAttributeInfo> Attrs = UAttributeSetToolset::ListAttributes(TEXT("GASToolsetsTestAttributeSet")); if (!TestTrue(TEXT("Has attributes"), Attrs.Num() > 0)) return; for (const FGameplayAttributeInfo& Attr : Attrs) { const FString ExpectedFullName = FString::Printf(TEXT("GASToolsetsTestAttributeSet.%s"), *Attr.AttributeName); TestEqual(TEXT("FullName format"), Attr.FullName, ExpectedFullName); TestEqual(TEXT("SetClassName"), Attr.SetClassName, TEXT("GASToolsetsTestAttributeSet")); } })
```

<a id="sym-334257"></a>

## END_DEFINE_SPEC::__anonda0ad3940c02::__anonda0ad3940d02

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AttributeSetToolsetTest.cpp, строка 93 · function

```
END_DEFINE_SPEC::__anonda0ad3940c02::__anonda0ad3940d02()
```

Лямбда AST · строки 93–97

```
92 Захват лямбды — [this]
94 Объявляет — TArray<FGameplayAttributeInfo> Attrs = UAttributeSetToolset::ListAttributes(TEXT("GASToolsetsTestAttributeSet"));
96 Вызывает TestEqual(TEXT("Two attributes"), Attrs.Num(), 2)
```

<a id="sym-334258"></a>

## END_DEFINE_SPEC::__anonda0ad3940c02::__anonda0ad3940e02

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AttributeSetToolsetTest.cpp, строка 100 · function

```
END_DEFINE_SPEC::__anonda0ad3940c02::__anonda0ad3940e02()
```

Лямбда AST · строки 100–117

```
99 Захват лямбды — [this]
101 Объявляет — TArray<FGameplayAttributeInfo> Attrs = UAttributeSetToolset::ListAttributes(TEXT("GASToolsetsTestAttributeSet"));
104 Объявляет — const bool bHasHealth = Attrs.ContainsByPredicate( [](const FGameplayAttributeInfo& Info) { return Info.AttributeName == TEXT("Health"); });
109 Объявляет — const bool bHasMaxHealth = Attrs.ContainsByPredicate( [](const FGameplayAttributeInfo& Info) { return Info.AttributeName == TEXT("MaxHealth"); });
115 Вызывает TestTrue(TEXT("Has Health"), bHasHealth)
116 Вызывает TestTrue(TEXT("Has MaxHealth"), bHasMaxHealth)
```

<a id="sym-334259"></a>

## END_DEFINE_SPEC::__anonda0ad3940c02::__anonda0ad3940e02::__anonda0ad3940f02

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AttributeSetToolsetTest.cpp, строка 106 · function

```
END_DEFINE_SPEC::__anonda0ad3940c02::__anonda0ad3940e02::__anonda0ad3940f02(const FGameplayAttributeInfo& Info)
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — []
107 Возвращает Info.AttributeName == TEXT("Health")
```

<a id="sym-334260"></a>

## END_DEFINE_SPEC::__anonda0ad3940c02::__anonda0ad3940e02::__anonda0ad3941002

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AttributeSetToolsetTest.cpp, строка 111 · function

```
END_DEFINE_SPEC::__anonda0ad3940c02::__anonda0ad3940e02::__anonda0ad3941002(const FGameplayAttributeInfo& Info)
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — []
112 Возвращает Info.AttributeName == TEXT("MaxHealth")
```

<a id="sym-334261"></a>

## END_DEFINE_SPEC::__anonda0ad3940c02::__anonda0ad3941102

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Private/Tests/AttributeSetToolsetTest.cpp, строка 120 · function

```
END_DEFINE_SPEC::__anonda0ad3940c02::__anonda0ad3941102()
```

Лямбда AST · строки 120–133

```
119 Захват лямбды — [this]
121 Объявляет — TArray<FGameplayAttributeInfo> Attrs = UAttributeSetToolset::ListAttributes(TEXT("GASToolsetsTestAttributeSet"));
123 Если (!TestTrue(TEXT("Has attributes"), Attrs.Num() > 0))
123   Завершает вызов без значения
125 Перебор — for (const FGameplayAttributeInfo& Attr : Attrs)
127   Объявляет — const FString ExpectedFullName = FString::Printf(TEXT("GASToolsetsTestAttributeSet.%s"), *Attr.AttributeName);
129   Вызывает TestEqual(TEXT("FullName format"), Attr.FullName, ExpectedFullName)
130   Вызывает TestEqual(TEXT("SetClassName"), Attr.SetClassName, TEXT("GASToolsetsTestAttributeSet"))
```

<a id="sym-334262"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Public/GASToolsets.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGASToolsets,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-334263"></a>

## FGASToolsetsModule::StartupModule

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Public/GASToolsets.h, строка 14 · prototype

```
void FGASToolsetsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0335.md#sym-334192)

<a id="sym-334264"></a>

## FGASToolsetsModule::ShutdownModule

Plugins/Experimental/Toolsets/GASToolsets/Source/GASToolsets/Public/GASToolsets.h, строка 15 · prototype

```
void FGASToolsetsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0335.md#sym-334193)

<a id="sym-334265"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/GameFeaturesToolset.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogGameFeaturesToolset)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-334266"></a>

## UE::GameFeaturesToolset::Private::ToGFPState

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/GameFeaturesToolset.cpp, строка 21 · function

```
EPluginToolsetGFPState UE::GameFeaturesToolset::Private::ToGFPState(EGameFeaturePluginState State)
```

AST · строки 21–39

```
24 Выбор ветви — switch (State)
26   Ветка EGameFeaturePluginState::Uninitialized
27     Возвращает EPluginToolsetGFPState::Uninitialized
28   Ветка EGameFeaturePluginState::Installed
29     Возвращает EPluginToolsetGFPState::Installed
30   Ветка EGameFeaturePluginState::Registered
31     Возвращает EPluginToolsetGFPState::Registered
32   Ветка EGameFeaturePluginState::Loaded
33     Возвращает EPluginToolsetGFPState::Loaded
34   Ветка EGameFeaturePluginState::Active
35     Возвращает EPluginToolsetGFPState::Active
36   Ветка default
37     Возвращает EPluginToolsetGFPState::Unknown
```

<a id="sym-334267"></a>

## UE::GameFeaturesToolset::Private::RaiseError

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/GameFeaturesToolset.cpp, строка 41 · function

```
void UE::GameFeaturesToolset::Private::RaiseError(const FString & Message)
```

AST · строки 41–46

```
43 Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf( TEXT("GameFeaturesToolset: %s"), *Message))
```

<a id="sym-334268"></a>

## UE::GameFeaturesToolset::Private::GetGameFeaturesSubsystem

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/GameFeaturesToolset.cpp, строка 48 · function

```
UGameFeaturesSubsystem * UE::GameFeaturesToolset::Private::GetGameFeaturesSubsystem()
```

AST · строки 48–58

```
50 Объявляет — UGameFeaturesSubsystem* Subsystem = GEngine ? GEngine->GetEngineSubsystem<UGameFeaturesSubsystem>() : nullptr;
52 Если (!Subsystem)
54   Вызывает RaiseError(TEXT("GameFeaturesSubsystem not available. Ensure GameFeatures " "plugin is enabled."))
57 Возвращает Subsystem
```

<a id="sym-334269"></a>

## UE::GameFeaturesToolset::Private::ResolvePluginURLOrRaise

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/GameFeaturesToolset.cpp, строка 61 · function

```
FString UE::GameFeaturesToolset::Private::ResolvePluginURLOrRaise(const FString & PluginName,UGameFeaturesSubsystem * & OutSubsystem)
```

AST · строки 61–78

```
64 Записывает в OutSubsystem значение GetGameFeaturesSubsystem()
65 Если (!OutSubsystem)
67   Возвращает FString()
70 Объявляет — FString PluginURL;
71 Если (!OutSubsystem->GetPluginURLByName(PluginName, PluginURL))
73   Вызывает RaiseError(FString::Printf(TEXT("GFP not found: %s"), *PluginName))
74   Возвращает FString()
77 Возвращает PluginURL
```

<a id="sym-334270"></a>

## UGameFeaturesToolset::ListEnabledGameFeaturePlugins

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/GameFeaturesToolset.cpp, строка 81 · function

```
TArray<FString> UGameFeaturesToolset::ListEnabledGameFeaturePlugins()
```

AST · строки 81–93

```
83 Объявляет — TArray<FString> Names;
84 Перебор — for (const TSharedRef<IPlugin>& Plugin : IPluginManager::Get().GetEnabledPlugins())
86   Если (UGameFeaturesSubsystem::IsGameFeaturePlugin(Plugin))
88     Вызывает Names.Add(Plugin->GetName())
91 Вызывает Names.Sort()
92 Возвращает Names
```

<a id="sym-334271"></a>

## UGameFeaturesToolset::ListDiscoveredGameFeaturePlugins

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/GameFeaturesToolset.cpp, строка 95 · function

```
TArray<FString> UGameFeaturesToolset::ListDiscoveredGameFeaturePlugins()
```

AST · строки 95–107

```
97 Объявляет — TArray<FString> Names;
98 Перебор — for (const TSharedRef<IPlugin>& Plugin : IPluginManager::Get().GetDiscoveredPlugins())
100   Если (UGameFeaturesSubsystem::IsGameFeaturePlugin(Plugin))
102     Вызывает Names.Add(Plugin->GetName())
105 Вызывает Names.Sort()
106 Возвращает Names
```

<a id="sym-334272"></a>

## UGameFeaturesToolset::IsGameFeaturePlugin

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/GameFeaturesToolset.cpp, строка 109 · function

```
bool UGameFeaturesToolset::IsGameFeaturePlugin(const FString & PluginName)
```

AST · строки 109–119

```
111 Объявляет — using namespace UE::GameFeaturesToolset::Private;
112 Объявляет — TSharedPtr<IPlugin> FoundPlugin = IPluginManager::Get().FindPlugin(PluginName);
113 Если (!FoundPlugin)
115   Вызывает RaiseError(FString::Printf(TEXT("Could not find a plugin with name '%s'"), *PluginName))
116   Возвращает false
118 Возвращает UGameFeaturesSubsystem::IsGameFeaturePlugin(FoundPlugin)
```

<a id="sym-334273"></a>

## UGameFeaturesToolset::IsGameFeatureActive

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/GameFeaturesToolset.cpp, строка 121 · function

```
bool UGameFeaturesToolset::IsGameFeatureActive(const FString & PluginName)
```

AST · строки 121–134

```
123 Объявляет — using namespace UE::GameFeaturesToolset::Private;
125 Объявляет — UGameFeaturesSubsystem* Subsystem = nullptr;
126 Объявляет — FString PluginURL = ResolvePluginURLOrRaise(PluginName, Subsystem);
127 Если (PluginURL.IsEmpty())
129   Возвращает false
131 Вызывает check(Subsystem)
132 Объявляет — EGameFeaturePluginState State = Subsystem->GetPluginState(PluginURL);
133 Возвращает State == EGameFeaturePluginState::Active
```

<a id="sym-334274"></a>

## UGameFeaturesToolset::GetGameFeatureState

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/GameFeaturesToolset.cpp, строка 137 · function

```
EPluginToolsetGFPState UGameFeaturesToolset::GetGameFeatureState(const FString & PluginName)
```

AST · строки 137–151

```
139 Объявляет — using namespace UE::GameFeaturesToolset::Private;
141 Объявляет — UGameFeaturesSubsystem* Subsystem = nullptr;
142 Объявляет — FString PluginURL = ResolvePluginURLOrRaise(PluginName, Subsystem);
143 Если (PluginURL.IsEmpty())
145   Возвращает EPluginToolsetGFPState::Unknown
147 Вызывает check(Subsystem)
149 Объявляет — EGameFeaturePluginState State = Subsystem->GetPluginState(PluginURL);
150 Возвращает ToGFPState(State)
```

<a id="sym-334275"></a>

## UGameFeaturesToolset::RequestActivateGameFeature

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/GameFeaturesToolset.cpp, строка 153 · function

```
bool UGameFeaturesToolset::RequestActivateGameFeature(const FString & PluginName)
```

AST · строки 153–180

```
155 Объявляет — using namespace UE::GameFeaturesToolset::Private;
156 Объявляет — UGameFeaturesSubsystem* Subsystem = nullptr;
157 Объявляет — FString PluginURL = ResolvePluginURLOrRaise(PluginName, Subsystem);
158 Если (PluginURL.IsEmpty())
160   Возвращает false
162 Вызывает check(Subsystem)
164 Вызывает Subsystem->LoadAndActivateGameFeaturePlugin( PluginURL, FGameFeaturePluginLoadComplete::CreateLambda( [PluginName]( const UE::GameFeatures::FResult& Result) { if (Result.HasError()) { UE_LOG(LogGameFeaturesToolset, Error, TEXT("Activate GFP '%s' failed: %s"), *PluginName, *Result.GetError()); } }))
179 Возвращает true
```

<a id="sym-334276"></a>

## UGameFeaturesToolset::RequestActivateGameFeature::__anon0e9ef0010102

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/GameFeaturesToolset.cpp, строка 169 · function

```
UGameFeaturesToolset::RequestActivateGameFeature::__anon0e9ef0010102( const UE::GameFeatures::FResult& Result)
```

Лямбда AST · строки 169–177

```
167 Захват лямбды — [PluginName]
170 Если (Result.HasError())
172   Вызывает UE_LOG(LogGameFeaturesToolset, Error, TEXT("Activate GFP '%s' failed: %s"), *PluginName, *Result.GetError())
```

<a id="sym-334277"></a>

## UGameFeaturesToolset::RequestDeactivateGameFeature

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/GameFeaturesToolset.cpp, строка 182 · function

```
bool UGameFeaturesToolset::RequestDeactivateGameFeature(const FString & PluginName)
```

AST · строки 182–211

```
185 Объявляет — using namespace UE::GameFeaturesToolset::Private;
186 Объявляет — UGameFeaturesSubsystem* Subsystem = nullptr;
187 Объявляет — FString PluginURL = ResolvePluginURLOrRaise(PluginName, Subsystem);
188 Если (PluginURL.IsEmpty())
190   Возвращает false
192 Вызывает check(Subsystem)
194 Вызывает Subsystem->DeactivateGameFeaturePlugin( PluginURL, FGameFeaturePluginDeactivateComplete:: CreateLambda( [PluginName]( const UE::GameFeatures::FResult& Result) { if (Result.HasError()) { UE_LOG(LogGameFeaturesToolset, Error, TEXT("Deactivate GFP '%s' failed: %s"), *PluginName, *Result.GetError()); } }))
210 Возвращает true
```

<a id="sym-334278"></a>

## UGameFeaturesToolset::RequestDeactivateGameFeature::__anon0e9ef0010202

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/GameFeaturesToolset.cpp, строка 200 · function

```
UGameFeaturesToolset::RequestDeactivateGameFeature::__anon0e9ef0010202( const UE::GameFeatures::FResult& Result)
```

Лямбда AST · строки 200–208

```
198 Захват лямбды — [PluginName]
201 Если (Result.HasError())
203   Вызывает UE_LOG(LogGameFeaturesToolset, Error, TEXT("Deactivate GFP '%s' failed: %s"), *PluginName, *Result.GetError())
```

<a id="sym-334279"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/GameFeaturesToolset.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGameFeaturesToolset,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-334280"></a>

## UGameFeaturesToolset::ListEnabledGameFeaturePlugins

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/GameFeaturesToolset.h, строка 41 · prototype

```
TArray<FString> UGameFeaturesToolset::ListEnabledGameFeaturePlugins()
```

[Разбор связанной реализации](symbols-0335.md#sym-334270)

Комментарий исходника

```
Lists all enabled Game Feature Plugins  sorted by name. Enabled plugins are the only plugins
known by the Game Features system beyond identifying if a plugin is a Game Feature Plugin.
Use the Plugins toolset to do general plugin enable/disable tasks.
@return Sorted names of all enabled Game Feature Plugins.
```

<a id="sym-334281"></a>

## UGameFeaturesToolset::ListDiscoveredGameFeaturePlugins

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/GameFeaturesToolset.h, строка 51 · prototype

```
TArray<FString> UGameFeaturesToolset::ListDiscoveredGameFeaturePlugins()
```

[Разбор связанной реализации](symbols-0335.md#sym-334271)

Комментарий исходника

```
Lists all discovered Game Feature Plugins sorted by name. This includes enabled and disabled 
plugins. Only enabled plugins are known by the Game Features system beyond identifying if a
plugin is a Game Feature Plugin.
Use the Plugins toolset to do general plugin enable/disable tasks.
@return Sorted names of all discovered Game Feature Plugins.
```

<a id="sym-334282"></a>

## UGameFeaturesToolset::IsGameFeaturePlugin

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/GameFeaturesToolset.h, строка 60 · prototype

```
bool UGameFeaturesToolset::IsGameFeaturePlugin(const FString & PluginName)
```

[Разбор связанной реализации](symbols-0335.md#sym-334272)

Комментарий исходника

```
Return whether or not a plugin is a Game Feature Plugin. Will error if no plugin of this
name can be found by the Plugin Manager.
@param PluginName Name of the plugin
@return True if the plugin is a Game Feature Plugin
```

<a id="sym-334283"></a>

## UGameFeaturesToolset::IsGameFeatureActive

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/GameFeaturesToolset.h, строка 70 · prototype

```
bool UGameFeaturesToolset::IsGameFeatureActive(const FString & PluginName)
```

[Разбор связанной реализации](symbols-0335.md#sym-334273)

Комментарий исходника

```
Checks whether a Game Feature Plugin is active. Raises an error if the subsystem is unavailable
or the plugin is not found.
Use GetGameFeatureState if you need the current state when the plugin is not active.
@param PluginName Name of the Game Feature Plugin.
@return True if the Game Feature Plugin is active.
```

<a id="sym-334284"></a>

## UGameFeaturesToolset::GetGameFeatureState

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/GameFeaturesToolset.h, строка 79 · prototype

```
EPluginToolsetGFPState UGameFeaturesToolset::GetGameFeatureState(const FString & PluginName)
```

[Разбор связанной реализации](symbols-0335.md#sym-334274)

Комментарий исходника

```
Gets the current state of a Game Feature Plugin.
@param PluginName Name of the Game Feature Plugin.
@return Simplified state enum. Raises an error if the subsystem is unavailable or the
        plugin is not found.
```

<a id="sym-334285"></a>

## UGameFeaturesToolset::RequestActivateGameFeature

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/GameFeaturesToolset.h, строка 91 · prototype

```
bool UGameFeaturesToolset::RequestActivateGameFeature(const FString & PluginName)
```

[Разбор связанной реализации](symbols-0335.md#sym-334275)

Комментарий исходника

```
Requests activation of a Game Feature Plugin.
Returns true if the activation request was submitted successfully. The actual activation
happens asynchronously -- poll GetGameFeatureState() or IsGameFeatureActive()
to confirm completion. Raises an error if the subsystem is unavailable
or the plugin is not found.
@param PluginName Name of the GFP.
@return True if the request was submitted.
```

<a id="sym-334286"></a>

## UGameFeaturesToolset::RequestDeactivateGameFeature

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/GameFeaturesToolset.h, строка 102 · prototype

```
bool UGameFeaturesToolset::RequestDeactivateGameFeature(const FString & PluginName)
```

[Разбор связанной реализации](symbols-0335.md#sym-334277)

Комментарий исходника

```
Requests deactivation of a Game Feature Plugin.
Returns true if the deactivation request was submitted successfully. The actual deactivation
happens asynchronously -- poll GetGameFeatureState() to confirm completion.
Raises an error if the subsystem is unavailable or the plugin is not found.
@param PluginName Name of the GFP.
@return True if the request was submitted.
```

<a id="sym-334287"></a>

## FGameFeaturesToolsetModule::StartupModule

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/Module.cpp, строка 11 · function

```
void FGameFeaturesToolsetModule::StartupModule()
```

AST · строки 11–14

```
13 Вызывает UToolsetRegistry::RegisterToolsetClass(UGameFeaturesToolset::StaticClass())
```

<a id="sym-334288"></a>

## FGameFeaturesToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/Module.cpp, строка 16 · function

```
void FGameFeaturesToolsetModule::ShutdownModule()
```

AST · строки 16–19

```
18 Вызывает UToolsetRegistry::UnregisterToolsetClass(UGameFeaturesToolset::StaticClass())
```

<a id="sym-334289"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/Module.cpp, строка 22 · prototype

```
IMPLEMENT_MODULE(FGameFeaturesToolsetModule,GameFeaturesToolset)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-334290"></a>

## ExpectNoException

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/Tests/GameFeatureToolsetTest.cpp, строка 26 · function

```
BEGIN_DEFINE_SPEC (FGameFeaturesToolsetSpec,"AI.Toolsets.GameFeatureToolset.GameFeaturesToolsetSpec",TestFlags)void ExpectNoException()
```

AST · строки 26–31

```
28 Вызывает check(ExceptionHandler.IsValid())
29 Вызывает TestEqual(TEXT("Error"), *ExceptionHandler->GetException(), TEXT(""))
30 Вызывает ExceptionHandler.Reset()
```

<a id="sym-334291"></a>

## ExpectExceptionContains

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/Tests/GameFeatureToolsetTest.cpp, строка 35 · function

```
void ExpectExceptionContains(const FString & ErrorMessage)
```

AST · строки 35–42

```
37 Вызывает check(ExceptionHandler.IsValid())
38 Вызывает TestTrue( *FString::Printf(TEXT("Error contains '%s'"), *ErrorMessage), ExceptionHandler->GetException().Contains(ErrorMessage))
41 Вызывает ExceptionHandler.Reset()
```

<a id="sym-334292"></a>

## ExpectException

Plugins/Experimental/Toolsets/GameFeaturesToolset/Source/GameFeaturesToolset/Private/Tests/GameFeatureToolsetTest.cpp, строка 45 · function

```
void ExpectException()
```

AST · строки 45–50

```
47 Вызывает check(ExceptionHandler.IsValid())
48 Вызывает TestNotEqual(TEXT("Has Error"), *ExceptionHandler->GetException(), TEXT(""))
49 Вызывает ExceptionHandler.Reset()
```

<a id="sym-334293"></a>

## __anon7a17580b0111::CollectDescendantTagNames

Plugins/Experimental/Toolsets/GameplayTagsToolset/Source/GameplayTagsToolset/Private/GameplayTagsToolset/GameplayTagsToolset.cpp, строка 15 · function

```
TArray<FString> __anon7a17580b0111::CollectDescendantTagNames(const TSharedPtr<FGameplayTagNode> & ParentNode)
```

AST · строки 15–29

```
17 Объявляет — TArray<FString> TagNames;
18 Объявляет — TArray<TSharedPtr<FGameplayTagNode>> NodesToTraverse = ParentNode->GetChildTagNodes();
19 Цикл с условием — while (NodesToTraverse.Num() > 0)
21   Объявляет — TSharedPtr<FGameplayTagNode> Node = NodesToTraverse.Pop(EAllowShrinking::No);
22   Если (Node.IsValid())
24     Вызывает TagNames.Add(Node->GetCompleteTagName().ToString())
25     Вызывает NodesToTraverse.Append(Node->GetChildTagNodes())
28 Возвращает TagNames
```

<a id="sym-334294"></a>

## __anon7a17580b0111::GetModule

Plugins/Experimental/Toolsets/GameplayTagsToolset/Source/GameplayTagsToolset/Private/GameplayTagsToolset/GameplayTagsToolset.cpp, строка 31 · function

```
IGameplayTagsEditorModule & __anon7a17580b0111::GetModule()
```

Границы Ctags · строки 31–35

```
33 Возвращает FModuleManager::LoadModuleChecked<IGameplayTagsEditorModule>( TEXT("GameplayTagsEditor"))
```

<a id="sym-334295"></a>

## UGameplayTagsToolset::ListTags

Plugins/Experimental/Toolsets/GameplayTagsToolset/Source/GameplayTagsToolset/Private/GameplayTagsToolset/GameplayTagsToolset.cpp, строка 38 · function

```
TArray<FString> UGameplayTagsToolset::ListTags(const FString & ParentTag)
```

AST · строки 38–63

```
40 Объявляет — UGameplayTagsManager& TagManager = UGameplayTagsManager::Get();
41 Объявляет — TArray<FString> TagNames;
43 Если (ParentTag.IsEmpty())
45   Объявляет — FGameplayTagContainer AllTags;
46   Вызывает TagManager.RequestAllGameplayTags(AllTags, false)
47   Перебор — for (const FGameplayTag& Tag : AllTags)
49     Вызывает TagNames.Add(Tag.GetTagName().ToString())
52 Иначе
54   Объявляет — TSharedPtr<FGameplayTagNode> ParentNode = TagManager.FindTagNode(FName(*ParentTag));
55   Если (ParentNode.IsValid())
57     Записывает в TagNames значение CollectDescendantTagNames(ParentNode)
61 Вызывает TagNames.Sort()
62 Возвращает TagNames
```

<a id="sym-334296"></a>

## UGameplayTagsToolset::GetTagInfo

Plugins/Experimental/Toolsets/GameplayTagsToolset/Source/GameplayTagsToolset/Private/GameplayTagsToolset/GameplayTagsToolset.cpp, строка 65 · function

```
FGameplayTagInfo UGameplayTagsToolset::GetTagInfo(const FString & TagName)
```

AST · строки 65–91

```
67 Объявляет — TSharedPtr<FGameplayTagNode> TagNode = UGameplayTagsManager::Get().FindTagNode(FName(*TagName));
70 Если (!TagNode.IsValid())
72   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("Gameplay tag '%s' does not exist."), *TagName))
74   Возвращает FGameplayTagInfo()
77 Объявляет — FGameplayTagInfo Info;
78 Ветка препроцессора — #if WITH_EDITORONLY_DATA
79   Записывает в Info.Comment значение TagNode->GetDevComment()
80   Записывает в Info.Source значение TagNode->GetFirstSourceName().ToString()
83 Перебор — for (const TSharedPtr<FGameplayTagNode>& Child : TagNode->GetChildTagNodes())
85   Если (Child.IsValid())
87     Вызывает Info.Children.Add(Child->GetCompleteTagName().ToString())
90 Возвращает Info
```

<a id="sym-334297"></a>

## UGameplayTagsToolset::AddTag

Plugins/Experimental/Toolsets/GameplayTagsToolset/Source/GameplayTagsToolset/Private/GameplayTagsToolset/GameplayTagsToolset.cpp, строка 93 · function

```
void UGameplayTagsToolset::AddTag(const FString & TagName,const FString & Comment,const FString & TagSource)
```

AST · строки 93–108

```
96 Если (TagName.IsEmpty())
98   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Tag name cannot be empty."))
99   Завершает вызов без значения
102 Объявляет — const FName SourceName = TagSource.IsEmpty() ? NAME_None : FName(*TagSource);
103 Если (!GetModule().AddNewGameplayTagToINI(TagName, Comment, SourceName))
105   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("Failed to add gameplay tag '%s'."), *TagName))
```

<a id="sym-334298"></a>

## UGameplayTagsToolset::RemoveTag

Plugins/Experimental/Toolsets/GameplayTagsToolset/Source/GameplayTagsToolset/Private/GameplayTagsToolset/GameplayTagsToolset.cpp, строка 110 · function

```
void UGameplayTagsToolset::RemoveTag(const FString & TagName)
```

AST · строки 110–125

```
112 Объявляет — TSharedPtr<FGameplayTagNode> TagNode = UGameplayTagsManager::Get().FindTagNode(FName(*TagName));
114 Если (!TagNode.IsValid())
116   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("Gameplay tag '%s' does not exist."), *TagName))
118   Завершает вызов без значения
120 Если (!GetModule().DeleteTagFromINI(TagNode))
122   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("Failed to remove gameplay tag '%s'."), *TagName))
```

<a id="sym-334299"></a>

## UGameplayTagsToolset::RenameTag

Plugins/Experimental/Toolsets/GameplayTagsToolset/Source/GameplayTagsToolset/Private/GameplayTagsToolset/GameplayTagsToolset.cpp, строка 127 · function

```
void UGameplayTagsToolset::RenameTag(const FString & OldTagName,const FString & NewTagName)
```

AST · строки 127–147

```
129 Если (OldTagName.IsEmpty() || NewTagName.IsEmpty())
131   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Tag names cannot be empty."))
132   Завершает вызов без значения
135 Если (!UGameplayTagsManager::Get().FindTagNode(FName(*OldTagName)).IsValid())
137   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("Gameplay tag '%s' does not exist."), *OldTagName))
139   Завершает вызов без значения
142 Если (!GetModule().RenameTagInINI(OldTagName, NewTagName))
144   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Failed to rename gameplay tag '%s' to '%s'."), *OldTagName, *NewTagName))
```

<a id="sym-334300"></a>

## UGameplayTagsToolset::FindReferencersByTag

Plugins/Experimental/Toolsets/GameplayTagsToolset/Source/GameplayTagsToolset/Private/GameplayTagsToolset/GameplayTagsToolset.cpp, строка 149 · function

```
TArray<FString> UGameplayTagsToolset::FindReferencersByTag(const FString & TagName)
```

AST · строки 149–178

```
151 Если (TagName.IsEmpty())
153   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Tag name cannot be empty."))
154   Возвращает TArray<FString>()
157 Объявляет — const FGameplayTag Tag = UGameplayTagsManager::Get().RequestGameplayTag(FName(*TagName), false);
158 Если (!Tag.IsValid())
160   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("Gameplay tag '%s' does not exist."), *TagName))
162   Возвращает TArray<FString>()
165 Объявляет — const FAssetIdentifier TagIdentifier(FGameplayTag::StaticStruct(), Tag.GetTagName());
167 Объявляет — TArray<FAssetIdentifier> Referencers;
168 Вызывает IAssetRegistry::Get()->GetReferencers(TagIdentifier, Referencers, UE::AssetRegistry::EDependencyCategory::SearchableName)
171 Объявляет — TArray<FString> Result;
172 Вызывает Result.Reserve(Referencers.Num())
173 Перебор — for (const FAssetIdentifier& Id : Referencers)
175   Вызывает Result.Add(Id.PackageName.ToString())
177 Возвращает Result
```

<a id="sym-334301"></a>

## UGameplayTagsToolset::ListTags

Plugins/Experimental/Toolsets/GameplayTagsToolset/Source/GameplayTagsToolset/Private/GameplayTagsToolset/GameplayTagsToolset.h, строка 45 · prototype

```
TArray<FString> UGameplayTagsToolset::ListTags(const FString & ParentTag)
```

[Разбор связанной реализации](symbols-0335.md#sym-334295)

Комментарий исходника

```
Returns gameplay tags registered in the project.
@param ParentTag If non-empty, only tags that are descendants of this tag are returned.
  For example, passing "Character.State" returns "Character.State.Dead",
  "Character.State.Stunned", etc. Pass an empty string to return all tags.
@return A sorted list of fully-qualified tag names.
```

<a id="sym-334302"></a>

## UGameplayTagsToolset::GetTagInfo

Plugins/Experimental/Toolsets/GameplayTagsToolset/Source/GameplayTagsToolset/Private/GameplayTagsToolset/GameplayTagsToolset.h, строка 54 · prototype

```
FGameplayTagInfo UGameplayTagsToolset::GetTagInfo(const FString & TagName)
```

[Разбор связанной реализации](symbols-0335.md#sym-334296)

Комментарий исходника

```
Returns detailed information about a specific gameplay tag.
@param TagName The fully-qualified name of the tag, e.g. "Character.State.Dead".
@return The tag's developer comment, source INI file, and immediate children.
  Raises a script error if the tag does not exist.
```

<a id="sym-334303"></a>

## UGameplayTagsToolset::AddTag

Plugins/Experimental/Toolsets/GameplayTagsToolset/Source/GameplayTagsToolset/Private/GameplayTagsToolset/GameplayTagsToolset.h, строка 64 · prototype

```
void UGameplayTagsToolset::AddTag(const FString & TagName,const FString & Comment,const FString & TagSource)
```

[Разбор связанной реализации](symbols-0335.md#sym-334297)

Комментарий исходника

```
Adds a new gameplay tag to the project.
This should ONLY be called after getting explicit direction or permission from the user.
@param TagName The fully-qualified name of the tag to add, e.g. "Character.State.Dead".
@param Comment An optional developer comment describing the tag's purpose.
@param TagSource The INI source to add the tag to. Uses the default source if empty.
```

<a id="sym-334304"></a>

## UGameplayTagsToolset::RemoveTag

Plugins/Experimental/Toolsets/GameplayTagsToolset/Source/GameplayTagsToolset/Private/GameplayTagsToolset/GameplayTagsToolset.h, строка 72 · prototype

```
void UGameplayTagsToolset::RemoveTag(const FString & TagName)
```

[Разбор связанной реализации](symbols-0335.md#sym-334298)

Комментарий исходника

```
Removes a gameplay tag from the project.
This should ONLY be called after getting explicit direction or permission from the user.
@param TagName The fully-qualified name of the tag to remove, e.g. "Character.State.Dead".
```

<a id="sym-334305"></a>

## UGameplayTagsToolset::RenameTag

Plugins/Experimental/Toolsets/GameplayTagsToolset/Source/GameplayTagsToolset/Private/GameplayTagsToolset/GameplayTagsToolset.h, строка 81 · prototype

```
void UGameplayTagsToolset::RenameTag(const FString & OldTagName,const FString & NewTagName)
```

[Разбор связанной реализации](symbols-0335.md#sym-334299)

Комментарий исходника

```
Renames a gameplay tag, updating all references in the project.
This should ONLY be called after getting explicit direction or permission from the user.
@param OldTagName The fully-qualified name of the tag to rename.
@param NewTagName The new fully-qualified name for the tag.
```

<a id="sym-334306"></a>

## UGameplayTagsToolset::FindReferencersByTag

Plugins/Experimental/Toolsets/GameplayTagsToolset/Source/GameplayTagsToolset/Private/GameplayTagsToolset/GameplayTagsToolset.h, строка 89 · prototype

```
TArray<FString> UGameplayTagsToolset::FindReferencersByTag(const FString & TagName)
```

[Разбор связанной реализации](symbols-0335.md#sym-334300)

Комментарий исходника

```
Returns assets that reference a gameplay tag.
@param TagName The fully-qualified gameplay tag to search for, e.g. "Character.State.Dead".
@return A list of package paths that reference the tag.
```

<a id="sym-334307"></a>

## FGameplayTagsToolsetModule::StartupModule

Plugins/Experimental/Toolsets/GameplayTagsToolset/Source/GameplayTagsToolset/Private/GameplayTagsToolset/Module.cpp, строка 14 · function

```
void FGameplayTagsToolsetModule::StartupModule()
```

AST · строки 14–17

```
16 Вызывает UToolsetRegistry::RegisterToolsetClass(UGameplayTagsToolset::StaticClass())
```

<a id="sym-334308"></a>

## FGameplayTagsToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/GameplayTagsToolset/Source/GameplayTagsToolset/Private/GameplayTagsToolset/Module.cpp, строка 19 · function

```
void FGameplayTagsToolsetModule::ShutdownModule()
```

AST · строки 19–22

```
21 Вызывает UToolsetRegistry::UnregisterToolsetClass(UGameplayTagsToolset::StaticClass())
```

<a id="sym-334309"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Toolsets/GameplayTagsToolset/Source/GameplayTagsToolset/Private/GameplayTagsToolset/Module.cpp, строка 25 · prototype

```
IMPLEMENT_MODULE(FGameplayTagsToolsetModule,GameplayTagsToolset)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-334310"></a>

## ExpectNoException

Plugins/Experimental/Toolsets/GameplayTagsToolset/Source/GameplayTagsToolset/Private/GameplayTagsToolset/Tests/GameplayTagToolsetTest.cpp, строка 36 · function

```
BEGIN_DEFINE_SPEC (FGameplayTagsToolsetSpec,"AI.Toolsets.GameplayTagsToolset.GameplayTagsToolsetSpec",TestFlags)void ExpectNoException()
```

AST · строки 36–41

```
38 Вызывает check(ExceptionHandler.IsValid())
39 Вызывает TestEqual(TEXT("Error"), *ExceptionHandler->GetException(), TEXT(""))
40 Вызывает ExceptionHandler.Reset()
```

<a id="sym-334311"></a>

## ExpectExceptionContains

Plugins/Experimental/Toolsets/GameplayTagsToolset/Source/GameplayTagsToolset/Private/GameplayTagsToolset/Tests/GameplayTagToolsetTest.cpp, строка 45 · function

```
void ExpectExceptionContains(const FString & ErrorMessage)
```

AST · строки 45–52

```
47 Вызывает check(ExceptionHandler.IsValid())
48 Вызывает TestTrue( *FString::Printf(TEXT("Error contains '%s'"), *ErrorMessage), ExceptionHandler->GetException().Contains(ErrorMessage))
51 Вызывает ExceptionHandler.Reset()
```

<a id="sym-334312"></a>

## ExpectException

Plugins/Experimental/Toolsets/GameplayTagsToolset/Source/GameplayTagsToolset/Private/GameplayTagsToolset/Tests/GameplayTagToolsetTest.cpp, строка 55 · function

```
void ExpectException()
```

AST · строки 55–60

```
57 Вызывает check(ExceptionHandler.IsValid())
58 Вызывает TestNotEqual(TEXT("Has Error"), *ExceptionHandler->GetException(), TEXT(""))
59 Вызывает ExceptionHandler.Reset()
```

<a id="sym-334313"></a>

## AddTestTag

Plugins/Experimental/Toolsets/GameplayTagsToolset/Source/GameplayTagsToolset/Private/GameplayTagsToolset/Tests/GameplayTagToolsetTest.cpp, строка 64 · function

```
FString AddTestTag(const FString & TagNamePostfix,const FString & Comment=DefaultTagComment)
```

AST · строки 64–77

```
68 Вызывает check(ExceptionHandler)
69 Объявляет — FString TagName = TestTagName + TagNamePostfix;
70 Вызывает ExceptionHandler->CaptureErrorsIn( [this, &TagName, &Comment]() { UGameplayTagsToolset::AddTag(TagName, Comment, TestTagSourceName.ToString()); })
75 Вызывает AddedTagNames.Add(TagName)
76 Возвращает TagName
```

<a id="sym-334314"></a>

## AddTestTag::__anon7bdd011a0402

Plugins/Experimental/Toolsets/GameplayTagsToolset/Source/GameplayTagsToolset/Private/GameplayTagsToolset/Tests/GameplayTagToolsetTest.cpp, строка 72 · function

```
AddTestTag::__anon7bdd011a0402()
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — [this, &TagName, &Comment]
73 Вызывает UGameplayTagsToolset::AddTag(TagName, Comment, TestTagSourceName.ToString())
```

<a id="sym-334315"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/Toolsets/LiveCodingToolset/Source/LiveCodingToolset/Private/LiveCodingToolset.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLiveCodingToolset,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-334316"></a>

## __anon3570dd420111::FLiveCodingOutputCollector::Serialize

Plugins/Experimental/Toolsets/LiveCodingToolset/Source/LiveCodingToolset/Private/LiveCodingToolset.cpp, строка 28 · function

```
void __anon3570dd420111::FLiveCodingOutputCollector::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category)
```

AST · строки 28–41

```
30 Объявляет — static const FName LiveCodingCategory(TEXT("LogLiveCoding"));
31 Если (Category != LiveCodingCategory)
33   Завершает вызов без значения
35 Объявляет — FScopeLock Lock(&OutputCriticalSection);
36 Если (!Output.IsEmpty())
38   Обновляет Output операцией += с TEXT("\n")
40 Обновляет Output операцией += с V
```

<a id="sym-334317"></a>

## __anon3570dd420111::FLiveCodingOutputCollector::CanBeUsedOnAnyThread

Plugins/Experimental/Toolsets/LiveCodingToolset/Source/LiveCodingToolset/Private/LiveCodingToolset.cpp, строка 43 · function

```
bool __anon3570dd420111::FLiveCodingOutputCollector::CanBeUsedOnAnyThread() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-334318"></a>

## __anon3570dd420111::FLiveCodingOutputCollector::ConsumeOutput

Plugins/Experimental/Toolsets/LiveCodingToolset/Source/LiveCodingToolset/Private/LiveCodingToolset.cpp, строка 45 · function

```
FString __anon3570dd420111::FLiveCodingOutputCollector::ConsumeOutput()
```

AST · строки 45–49

```
47 Объявляет — FScopeLock Lock(&OutputCriticalSection);
48 Возвращает MoveTemp(Output)
```

<a id="sym-334319"></a>

## __anon3570dd420111::CompileResultToString

Plugins/Experimental/Toolsets/LiveCodingToolset/Source/LiveCodingToolset/Private/LiveCodingToolset.cpp, строка 56 · function

```
FString __anon3570dd420111::CompileResultToString(ELiveCodingCompileResult Result)
```

AST · строки 56–69

```
58 Выбор ветви — switch (Result)
60   Ветка ELiveCodingCompileResult::Success
60     Возвращает TEXT("Success")
61   Ветка ELiveCodingCompileResult::NoChanges
61     Возвращает TEXT("NoChanges")
62   Ветка ELiveCodingCompileResult::Failure
62     Возвращает TEXT("Failure")
63   Ветка ELiveCodingCompileResult::CompileStillActive
63     Возвращает TEXT("CompileStillActive")
64   Ветка ELiveCodingCompileResult::NotStarted
64     Возвращает TEXT("NotStarted")
65   Ветка ELiveCodingCompileResult::Cancelled
65     Возвращает TEXT("Cancelled")
66   Ветка ELiveCodingCompileResult::InProgress
66     Возвращает TEXT("InProgress")
67   Ветка default
67     Возвращает TEXT("Unknown")
```

<a id="sym-334320"></a>

## __anon3570dd420111::GetUBTLogPath

Plugins/Experimental/Toolsets/LiveCodingToolset/Source/LiveCodingToolset/Private/LiveCodingToolset.cpp, строка 71 · function

```
FString __anon3570dd420111::GetUBTLogPath()
```

AST · строки 71–74

```
73 Возвращает FPaths::Combine(FPaths::EngineDir(), TEXT("Programs"), TEXT("UnrealBuildTool"), TEXT("Log.txt"))
```

<a id="sym-334321"></a>

## __anon3570dd420111::ExtractDiagnostics

Plugins/Experimental/Toolsets/LiveCodingToolset/Source/LiveCodingToolset/Private/LiveCodingToolset.cpp, строка 77 · function

```
FString __anon3570dd420111::ExtractDiagnostics(const FString & LogText)
```

AST · строки 77–96

```
79 Объявляет — FString Diagnostics;
80 Объявляет — TArray<FString> Lines;
81 Вызывает LogText.ParseIntoArrayLines(Lines)
83 Перебор — for (const FString& Line : Lines)
85   Если (Line.Contains(TEXT("): error ")) || Line.Contains(TEXT("): warning ")) || Line.Contains(TEXT("): fatal error ")))
87     Если (!Diagnostics.IsEmpty())
89       Обновляет Diagnostics операцией += с TEXT("\n")
91     Обновляет Diagnostics операцией += с Line
95 Возвращает Diagnostics
```

<a id="sym-334322"></a>

## ULiveCodingToolset::CompileLiveCoding

Plugins/Experimental/Toolsets/LiveCodingToolset/Source/LiveCodingToolset/Private/LiveCodingToolset.cpp, строка 101 · function

```
FString ULiveCodingToolset::CompileLiveCoding()
```

AST · строки 101–178

```
103 Ветка препроцессора — #if WITH_LIVE_CODING
104   Вызывает UE_LOG(LogLiveCodingToolset, Log, TEXT("CompileLiveCoding: entry"))
106   Объявляет — ILiveCodingModule* LiveCoding = FModuleManager::GetModulePtr<ILiveCodingModule>(LIVE_CODING_MODULE_NAME);
107   Если (!LiveCoding)
109     Вызывает UE_LOG(LogLiveCodingToolset, Warning, TEXT("CompileLiveCoding: Live Coding module is not loaded"))
110     Возвращает TEXT("Error: Live Coding module is not loaded. Ensure Live Coding is enabled in Editor Preferences.")
112   Если (!LiveCoding->IsEnabledForSession())
114     Вызывает UE_LOG(LogLiveCodingToolset, Warning, TEXT("CompileLiveCoding: Live Coding is not enabled for this session"))
115     Возвращает TEXT("Error: Live Coding is not enabled for this session. Enable it in Editor Preferences.")
123   Объявляет — const FString UBTLogPath = GetUBTLogPath();
124   Объявляет — const FDateTime UBTLogTimestampBeforeCompile = IFileManager::Get().GetTimeStamp(*UBTLogPath);
128   Объявляет — FLiveCodingOutputCollector OutputCollector;
129   Вызывает GLog->AddOutputDevice(&OutputCollector)
131   Объявляет — ELiveCodingCompileResult Result = ELiveCodingCompileResult::NotStarted;
132   Объявляет — const bool bStarted = LiveCoding->Compile(ELiveCodingCompileFlags::WaitForCompletion, &Result);
134   Вызывает GLog->RemoveOutputDevice(&OutputCollector)
136   Объявляет — FString ResultString;
137   Если (!bStarted)
139     Записывает в ResultString значение TEXT("Result: CompileNotStarted")
141   Иначе
143     Записывает в ResultString значение FString::Printf(TEXT("Result: %s"), *CompileResultToString(Result))
146   Вызывает UE_LOG(LogLiveCodingToolset, Log, TEXT("CompileLiveCoding: %s"), *ResultString)
148   Объявляет — const FString CapturedOutput = OutputCollector.ConsumeOutput();
149   Если (!CapturedOutput.IsEmpty())
151     Обновляет ResultString операцией += с TEXT("\n\nCompile Output:\n")
152     Обновляет ResultString операцией += с CapturedOutput
158   Объявляет — const FDateTime UBTLogTimestampAfterCompile = IFileManager::Get().GetTimeStamp(*UBTLogPath);
159   Если (UBTLogTimestampAfterCompile != FDateTime::MinValue() && UBTLogTimestampAfterCompile != UBTLogTimestampBeforeCompile)
161     Объявляет — FString LogContent;
162     Если (FFileHelper::LoadFileToString(LogContent, *UBTLogPath))
164       Объявляет — const FString Diagnostics = ExtractDiagnostics(LogContent);
165       Если (!Diagnostics.IsEmpty())
167         Обновляет ResultString операцией += с TEXT("\n\nCompiler Diagnostics:\n")
168         Обновляет ResultString операцией += с Diagnostics
173   Возвращает ResultString
174   Ветка препроцессора — #else
175     Вызывает UE_LOG(LogLiveCodingToolset, Warning, TEXT("CompileLiveCoding: Live Coding is not available in this build configuration"))
176     Возвращает TEXT("Error: Live Coding is not available in this build configuration.")
```

<a id="sym-334323"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Toolsets/LiveCodingToolset/Source/LiveCodingToolset/Private/LiveCodingToolsetModule.cpp, строка 7 · function

```
IMPLEMENT_MODULE(FLiveCodingToolsetModule,LiveCodingToolset)
```

Границы Ctags · строки 7–11

```
10 Пустое тело функции.
```

<a id="sym-334324"></a>

## FLiveCodingToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/LiveCodingToolset/Source/LiveCodingToolset/Private/LiveCodingToolsetModule.cpp, строка 13 · function

```
void FLiveCodingToolsetModule::ShutdownModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-334325"></a>

## OnEnableLiveCodingToolsetChanged

Plugins/Experimental/Toolsets/LiveCodingToolset/Source/LiveCodingToolset/Private/LiveCodingToolsetSubsystem.cpp, строка 13 · function

```
void OnEnableLiveCodingToolsetChanged(IConsoleVariable * Variable)
```

AST · строки 13–24

```
15 Если (GEditor == nullptr)
17   Завершает вызов без значения
20 Если (ULiveCodingToolsetSubsystem* Subsystem = GEditor->GetEditorSubsystem<ULiveCodingToolsetSubsystem>())
22   Вызывает Subsystem->SetToolsetEnabled(Variable->GetBool())
```

<a id="sym-334326"></a>

## ULiveCodingToolsetSubsystem::Initialize

Plugins/Experimental/Toolsets/LiveCodingToolset/Source/LiveCodingToolset/Private/LiveCodingToolsetSubsystem.cpp, строка 33 · function

```
void ULiveCodingToolsetSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 33–40

```
35 Вызывает Super::Initialize(Collection)
38 Вызывает Collection.InitializeDependency<UToolsetRegistrySubsystem>()
39 Вызывает SetToolsetEnabled(bEnableLiveCodingToolset)
```

<a id="sym-334327"></a>

## ULiveCodingToolsetSubsystem::Deinitialize

Plugins/Experimental/Toolsets/LiveCodingToolset/Source/LiveCodingToolset/Private/LiveCodingToolsetSubsystem.cpp, строка 42 · function

```
void ULiveCodingToolsetSubsystem::Deinitialize()
```

AST · строки 42–46

```
44 Вызывает SetToolsetEnabled(false)
45 Вызывает Super::Deinitialize()
```

<a id="sym-334328"></a>

## ULiveCodingToolsetSubsystem::SetToolsetEnabled

Plugins/Experimental/Toolsets/LiveCodingToolset/Source/LiveCodingToolset/Private/LiveCodingToolsetSubsystem.cpp, строка 48 · function

```
void ULiveCodingToolsetSubsystem::SetToolsetEnabled(bool bEnabled)
```

AST · строки 48–60

```
50 Если (bEnabled && !bToolsetRegistered)
52   Вызывает UToolsetRegistry::RegisterToolsetClass(ULiveCodingToolset::StaticClass())
53   Записывает в bToolsetRegistered значение true
55 Иначе
55   Если (!bEnabled && bToolsetRegistered)
57     Вызывает UToolsetRegistry::UnregisterToolsetClass(ULiveCodingToolset::StaticClass())
58     Записывает в bToolsetRegistered значение false
```

<a id="sym-334329"></a>

## ULiveCodingToolset::CompileLiveCoding

Plugins/Experimental/Toolsets/LiveCodingToolset/Source/LiveCodingToolset/Public/LiveCodingToolset.h, строка 27 · prototype

```
FString ULiveCodingToolset::CompileLiveCoding()
```

[Разбор связанной реализации](symbols-0335.md#sym-334322)

Комментарий исходника

```
Triggers a Live Coding compile and waits for the result.
Live Coding must be enabled in Editor Preferences.
@return The compile result status followed by any compiler output (errors, warnings, etc).
```

<a id="sym-334330"></a>

## FLiveCodingToolsetModule::StartupModule

Plugins/Experimental/Toolsets/LiveCodingToolset/Source/LiveCodingToolset/Public/LiveCodingToolsetModule.h, строка 11 · prototype

```
void FLiveCodingToolsetModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-334331"></a>

## FLiveCodingToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/LiveCodingToolset/Source/LiveCodingToolset/Public/LiveCodingToolsetModule.h, строка 13 · prototype

```
void FLiveCodingToolsetModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0335.md#sym-334324)

<a id="sym-334332"></a>

## ULiveCodingToolsetSubsystem::Initialize

Plugins/Experimental/Toolsets/LiveCodingToolset/Source/LiveCodingToolset/Public/LiveCodingToolsetSubsystem.h, строка 22 · prototype

```
void ULiveCodingToolsetSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0335.md#sym-334326)

<a id="sym-334333"></a>

## ULiveCodingToolsetSubsystem::Deinitialize

Plugins/Experimental/Toolsets/LiveCodingToolset/Source/LiveCodingToolset/Public/LiveCodingToolsetSubsystem.h, строка 24 · prototype

```
void ULiveCodingToolsetSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0335.md#sym-334327)

<a id="sym-334334"></a>

## ULiveCodingToolsetSubsystem::SetToolsetEnabled

Plugins/Experimental/Toolsets/LiveCodingToolset/Source/LiveCodingToolset/Public/LiveCodingToolsetSubsystem.h, строка 27 · prototype

```
void ULiveCodingToolsetSubsystem::SetToolsetEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0335.md#sym-334328)

Комментарий исходника

```
Register or unregister the toolset with UToolsetRegistry at runtime.
```

<a id="sym-334335"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/LiveCodingToolset/Source/LiveCodingToolsetTests/Private/LiveCodingToolsetTests.cpp, строка 12 · function

```
TEST_METHOD(Subsystem_IsAvailable)
```

AST · строки 12–16

```
14 Объявляет — ULiveCodingToolsetSubsystem* Subsystem = GEditor->GetEditorSubsystem<ULiveCodingToolsetSubsystem>();
15 Вызывает ASSERT_THAT(IsNotNull(Subsystem))
```

<a id="sym-334336"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/LiveCodingToolset/Source/LiveCodingToolsetTests/Private/LiveCodingToolsetTests.cpp, строка 18 · function

```
TEST_METHOD(Subsystem_RegistersToolsetByDefault)
```

AST · строки 18–23

```
22 Вызывает ASSERT_THAT(IsTrue(UToolsetRegistry::IsToolsetClassRegistered(ULiveCodingToolset::StaticClass())))
```

<a id="sym-334337"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/LiveCodingToolset/Source/LiveCodingToolsetTests/Private/LiveCodingToolsetTests.cpp, строка 25 · function

```
TEST_METHOD(CompileLiveCoding_ReturnsNonEmptyString)
```

AST · строки 25–32

```
30 Объявляет — const FString Result = ULiveCodingToolset::CompileLiveCoding();
31 Вызывает ASSERT_THAT(IsFalse(Result.IsEmpty()))
```

<a id="sym-334338"></a>

## __anonebe7808b0111::SHA256_ROTR

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 34 · function

```
uint32 __anonebe7808b0111::SHA256_ROTR(uint32 x,uint32 n)
```

AST · строки 34–34

```
34 Возвращает (x >> n) | (x << (32u - n))
```

<a id="sym-334339"></a>

## __anonebe7808b0111::ComputeSHA256

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 36 · function

```
void __anonebe7808b0111::ComputeSHA256(const uint8 * Msg,uint32 MsgLen,uint8 OutHash[32])
```

AST · строки 36–101

```
38 Объявляет — static const uint32 K[64] = { 0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5, 0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174, 0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da, 0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967, 0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85, 0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070, 0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3, 0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2 };
49 Объявляет — uint32 H[8] = { 0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a, 0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19 };
54 Объявляет — const uint32 PaddedLen = ((MsgLen + 9 + 63) / 64) * 64;
55 Объявляет — TArray<uint8> Padded;
56 Вызывает Padded.SetNumZeroed(PaddedLen)
57 Вызывает FMemory::Memcpy(Padded.GetData(), Msg, MsgLen)
58 Записывает в Padded[MsgLen] значение 0x80
59 Объявляет — const uint64 BitLen = (uint64)MsgLen * 8;
60 Цикл — for (int32 i = 0; i < 8; ++i)
62   Записывает в Padded[PaddedLen - 8 + i] значение (uint8)(BitLen >> (56 - i * 8))
65 Цикл — for (uint32 Off = 0; Off < PaddedLen; Off += 64)
67   Объявляет — uint32 W[64];
68   Цикл — for (int32 i = 0; i < 16; ++i)
70     Записывает в W[i] значение ((uint32)Padded[Off+i*4]<<24)|((uint32)Padded[Off+i*4+1]<<16) |((uint32)Padded[Off+i*4+2]<<8)|(uint32)Padded[Off+i*4+3]
73   Цикл — for (int32 i = 16; i < 64; ++i)
75     Объявляет — const uint32 s0 = SHA256_ROTR(W[i-15],7)^SHA256_ROTR(W[i-15],18)^(W[i-15]>>3);
76     Объявляет — const uint32 s1 = SHA256_ROTR(W[i-2],17)^SHA256_ROTR(W[i-2],19)^(W[i-2]>>10);
77     Записывает в W[i] значение W[i-16] + s0 + W[i-7] + s1
79   Объявляет — uint32 a=H[0],b=H[1],c=H[2],d=H[3],e=H[4],f=H[5],g=H[6],h=H[7];
80   Цикл — for (int32 i = 0; i < 64; ++i)
82     Объявляет — const uint32 S1 = SHA256_ROTR(e,6)^SHA256_ROTR(e,11)^SHA256_ROTR(e,25);
83     Объявляет — const uint32 Ch = (e&f)^(~e&g);
84     Объявляет — const uint32 T1 = h + S1 + Ch + K[i] + W[i];
85     Объявляет — const uint32 S0 = SHA256_ROTR(a,2)^SHA256_ROTR(a,13)^SHA256_ROTR(a,22);
86     Объявляет — const uint32 Maj = (a&b)^(a&c)^(b&c);
87     Объявляет — const uint32 T2 = S0 + Maj;
88     Записывает в h значение g
88     Записывает в g значение f
88     Записывает в f значение e
88     Записывает в e значение d+T1
88     Записывает в d значение c
88     Записывает в c значение b
88     Записывает в b значение a
88     Записывает в a значение T1+T2
90   Обновляет H[0] операцией += с a
90   Обновляет H[1] операцией += с b
90   Обновляет H[2] операцией += с c
90   Обновляет H[3] операцией += с d
91   Обновляет H[4] операцией += с e
91   Обновляет H[5] операцией += с f
91   Обновляет H[6] операцией += с g
91   Обновляет H[7] операцией += с h
94 Цикл — for (int32 i = 0; i < 8; ++i)
96   Записывает в OutHash[i*4] значение (uint8)(H[i]>>24)
97   Записывает в OutHash[i*4+1] значение (uint8)(H[i]>>16)
98   Записывает в OutHash[i*4+2] значение (uint8)(H[i]>>8)
99   Записывает в OutHash[i*4+3] значение (uint8)(H[i])
```

<a id="sym-334340"></a>

## UE::ToolsetRegistry::FMCPClientToolset::FMCPClientToolset

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 111 · function

```
UE::ToolsetRegistry::FMCPClientToolset::FMCPClientToolset(FPrivateToken,FConfig InConfig)
```

AST · строки 111–121

```
112 Инициализирует — : Config(MoveTemp(InConfig))
116 Вызывает Config.ServerUrl.TrimStartAndEndInline()
117 Вызывает Config.ApiKey.TrimStartAndEndInline()
118 Вызывает Config.Description.TrimStartAndEndInline()
119 Вызывает Config.OAuthClientId.TrimStartAndEndInline()
120 Вызывает Config.OAuthScope.TrimStartAndEndInline()
```

<a id="sym-334341"></a>

## UE::ToolsetRegistry::FMCPClientToolset::~FMCPClientToolset

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 123 · function

```
UE::ToolsetRegistry::FMCPClientToolset::~FMCPClientToolset()
```

AST · строки 123–154

```
126 Если (CreatePromise.IsValid())
128   Вызывает CreatePromise->SetValue( MakeError(FString::Printf(TEXT("MCP toolset '%s' was destroyed before handshake completed"), *Config.Name)))
131   Вызывает CreatePromise.Reset()
135 Вызывает FTSTicker::GetCoreTicker().RemoveTicker(OAuthTimeoutHandle)
136 Если (OAuthRouter.IsValid())
138   Если (OAuthRouteHandle.IsValid())
140     Вызывает OAuthRouter->UnbindRoute(OAuthRouteHandle)
142   Вызывает OAuthRouter.Reset()
145 Вызывает FTSTicker::GetCoreTicker().RemoveTicker(SSETickerHandle)
146 Вызывает SSEStreamState.Reset()
148 Если (SSERequest.IsValid())
150   Вызывает SSERequest->CancelRequest()
151   Вызывает SSERequest.Reset()
153 Вызывает RejectAllPendingRequests()
```

<a id="sym-334342"></a>

## UE::ToolsetRegistry::FMCPClientToolset::Create

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 160 · function

```
TFuture<TValueOrError<TSharedPtr<FMCPClientToolset>,FString>> UE::ToolsetRegistry::FMCPClientToolset::Create(FConfig Config)
```

AST · строки 160–184

```
162 Объявляет — TSharedPtr<FMCPClientToolset> Toolset = MakeShared<FMCPClientToolset>(FPrivateToken{}, MoveTemp(Config));
164 Объявляет — auto Promise = MakeShared<TPromise<TValueOrError<TSharedPtr<FMCPClientToolset>, FString>>>();
165 Объявляет — TFuture<TValueOrError<TSharedPtr<FMCPClientToolset>, FString>> Future = Promise->GetFuture();
167 Записывает в Toolset->CreatePromise значение Promise
168 Записывает в Toolset->Self значение Toolset
170 Если (Toolset->Config.bOAuth)
172   Вызывает Toolset->StartOAuthFlow()
174 Иначе
174   Если (Toolset->Config.bStreamableHTTP)
176     Вызывает Toolset->StartStreamableHTTPHandshake()
178   Иначе
180     Вызывает Toolset->StartSSEConnection()
183 Возвращает Future
```

<a id="sym-334343"></a>

## UE::ToolsetRegistry::FMCPClientToolset::GetToolsetName

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 190 · function

```
FString UE::ToolsetRegistry::FMCPClientToolset::GetToolsetName() const
```

AST · строки 190–193

```
192 Возвращает Config.Name
```

<a id="sym-334344"></a>

## UE::ToolsetRegistry::FMCPClientToolset::GetToolsetVersion

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 195 · function

```
FString UE::ToolsetRegistry::FMCPClientToolset::GetToolsetVersion() const
```

AST · строки 195–198

```
197 Возвращает ServerVersion.IsEmpty() ? TEXT("1.0") : ServerVersion
```

<a id="sym-334345"></a>

## UE::ToolsetRegistry::FMCPClientToolset::GetToolsetDescription

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 200 · function

```
FString UE::ToolsetRegistry::FMCPClientToolset::GetToolsetDescription() const
```

AST · строки 200–203

```
202 Возвращает Config.Description
```

<a id="sym-334346"></a>

## UE::ToolsetRegistry::FMCPClientToolset::GetJsonSchemaInternal

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 205 · function

```
FString UE::ToolsetRegistry::FMCPClientToolset::GetJsonSchemaInternal() const
```

AST · строки 205–208

```
207 Возвращает CachedSchemaJson
```

<a id="sym-334347"></a>

## UE::ToolsetRegistry::FMCPClientToolset::ExecuteToolInternal

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 210 · function

```
TFuture<TValueOrError<FString,FString>> UE::ToolsetRegistry::FMCPClientToolset::ExecuteToolInternal(const FString & ToolName,const FString & JsonInput)
```

AST · строки 210–262

```
214 Объявляет — TSharedPtr<FJsonObject> InputJson;
215 Если (!JsonInput.IsEmpty())
217   Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(JsonInput);
218   Вызывает FJsonSerializer::Deserialize(Reader, InputJson)
220 Если (!InputJson.IsValid())
222   Записывает в InputJson значение MakeShared<FJsonObject>()
226 Объявляет — TSharedPtr<FJsonObject> Params = MakeShared<FJsonObject>();
227 Вызывает Params->SetStringField(TEXT("name"), ToolName)
228 Вызывает Params->SetObjectField(TEXT("arguments"), InputJson)
230 Возвращает SendRequest(TEXT("tools/call"), Params) .Next([WeakThis = AsWeak()](TSharedPtr<FJsonObject> Response) -> TValueOrError<FString, FString> { TSharedPtr<FMCPClientToolset> StrongThis = WeakThis.Pin(); if (!StrongThis.IsValid()) { return MakeError(FString(TEXT("MCP toolset was destroyed before tools/call completed"))); } if (!Response.IsValid()) { return MakeError(FString(TEXT("tools/call failed: no response received"))); } // JSON-RPC error object const TSharedPtr<FJsonObject>* ErrorObj = nullptr; if (Response->TryGetObjectField(TEXT("error"), ErrorObj) && ErrorObj) { FString ErrorMsg; (*ErrorObj)->TryGetStringField(TEXT("message"), ErrorMsg); return MakeError(ErrorMsg.IsEmpty() ? FString(TEXT("Unknown MCP error")) : ErrorMsg); } // Extract result const TSharedPtr<FJsonObject>* ResultObj = nullptr; if (Response->TryGetObjectField(TEXT("result"), ResultObj) && ResultObj) { return MakeValue(StrongThis->MCPResultToString(*ResultObj)); } return MakeError(FString(TEXT("tools/call: response contained no result"))); })
```

<a id="sym-334348"></a>

## UE::ToolsetRegistry::FMCPClientToolset::ExecuteToolInternal::__anonebe7808b0202

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 232 · function

```
TValueOrError<FString,FString> UE::ToolsetRegistry::FMCPClientToolset::ExecuteToolInternal::__anonebe7808b0202(TSharedPtr<FJsonObject> Response)
```

Лямбда AST · строки 232–261

```
231 Захват лямбды — [WeakThis = AsWeak()]
233 Объявляет — TSharedPtr<FMCPClientToolset> StrongThis = WeakThis.Pin();
234 Если (!StrongThis.IsValid())
236   Возвращает MakeError(FString(TEXT("MCP toolset was destroyed before tools/call completed")))
239 Если (!Response.IsValid())
241   Возвращает MakeError(FString(TEXT("tools/call failed: no response received")))
245 Объявляет — const TSharedPtr<FJsonObject>* ErrorObj = nullptr;
246 Если (Response->TryGetObjectField(TEXT("error"), ErrorObj) && ErrorObj)
248   Объявляет — FString ErrorMsg;
249   Вызывает (*ErrorObj)->TryGetStringField(TEXT("message"), ErrorMsg)
250   Возвращает MakeError(ErrorMsg.IsEmpty() ? FString(TEXT("Unknown MCP error")) : ErrorMsg)
254 Объявляет — const TSharedPtr<FJsonObject>* ResultObj = nullptr;
255 Если (Response->TryGetObjectField(TEXT("result"), ResultObj) && ResultObj)
257   Возвращает MakeValue(StrongThis->MCPResultToString(*ResultObj))
260 Возвращает MakeError(FString(TEXT("tools/call: response contained no result")))
```

<a id="sym-334349"></a>

## UE::ToolsetRegistry::FMCPClientToolset::GetAuthHeader

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 268 · function

```
FString UE::ToolsetRegistry::FMCPClientToolset::GetAuthHeader() const
```

AST · строки 268–279

```
270 Если (!AccessToken.IsEmpty())
272   Возвращает TEXT("Bearer ") + AccessToken
274 Если (!Config.ApiKey.IsEmpty())
276   Возвращает TEXT("Bearer ") + Config.ApiKey
278 Возвращает FString()
```

<a id="sym-334350"></a>

## UE::ToolsetRegistry::FMCPClientToolset::StartSSEConnection

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 285 · function

```
void UE::ToolsetRegistry::FMCPClientToolset::StartSSEConnection()
```

AST · строки 285–348

```
287 Объявляет — const FString SSEUrl = Config.ServerUrl + TEXT("/sse");
288 Вызывает UE_LOGF(LogMCPClientToolset, Log, "MCPClientToolset '%ls': connecting to %ls", *Config.Name, *SSEUrl)
290 Записывает в SSERequest значение FHttpModule::Get().CreateRequest()
291 Вызывает SSERequest->SetURL(SSEUrl)
292 Вызывает SSERequest->SetVerb(TEXT("GET"))
293 Вызывает SSERequest->SetHeader(TEXT("Accept"), TEXT("text/event-stream"))
294 Вызывает SSERequest->SetHeader(TEXT("Cache-Control"), TEXT("no-cache"))
295 Вызывает SSERequest->SetHeader(TEXT("Connection"), TEXT("keep-alive"))
296 Вызывает SSERequest->SetHeader(TEXT("Accept-Encoding"), TEXT("identity"))
298 Объявляет — const FString AuthHeader = GetAuthHeader();
299 Если (!AuthHeader.IsEmpty())
301   Вызывает SSERequest->SetHeader(TEXT("Authorization"), AuthHeader)
311 Записывает в SSEStreamState значение MakeShared<FSSEStreamState, ESPMode::ThreadSafe>()
315 Объявляет — TSharedPtr<FSSEStreamState, ESPMode::ThreadSafe> CapturedState = SSEStreamState;
316 Объявляет — const bool bStreamSet = SSERequest->SetResponseBodyReceiveStreamDelegateV2( FHttpRequestStreamDelegateV2::CreateLambda( [CapturedState](void* Ptr, int64& InOutLength) { if (CapturedState.IsValid() && InOutLength > 0) { TArray<uint8> Chunk; Chunk.Append(static_cast<const uint8*>(Ptr), static_cast<int32>(InOutLength)); CapturedState->Queue.Enqueue(MoveTemp(Chunk)); } }));
327 Если (!bStreamSet)
329   Вызывает UE_LOGF(LogMCPClientToolset, Warning, "MCPClientToolset '%ls': SetResponseBodyReceiveStreamDelegateV2 failed — SSE streaming unavailable", *Config.Name)
335 Записывает в SSETickerHandle значение FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateSP(AsShared(), &FMCPClientToolset::OnSSETick))
338 Вызывает SSERequest->OnProcessRequestComplete().BindLambda( [WeakThis = AsWeak()](FHttpRequestPtr Request, FHttpResponsePtr Response, bool bConnectedSuccessfully) { if (TSharedPtr<FMCPClientToolset> StrongThis = WeakThis.Pin()) { StrongThis->OnSSEComplete(Request, Response, bConnectedSuccessfully); } })
347 Вызывает SSERequest->ProcessRequest()
```

<a id="sym-334351"></a>

## UE::ToolsetRegistry::FMCPClientToolset::StartSSEConnection::__anonebe7808b0302

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 319 · function

```
UE::ToolsetRegistry::FMCPClientToolset::StartSSEConnection::__anonebe7808b0302(void* Ptr, int64& InOutLength)
```

Лямбда AST · строки 319–326

```
318 Захват лямбды — [CapturedState]
320 Если (CapturedState.IsValid() && InOutLength > 0)
322   Объявляет — TArray<uint8> Chunk;
323   Вызывает Chunk.Append(static_cast<const uint8*>(Ptr), static_cast<int32>(InOutLength))
324   Вызывает CapturedState->Queue.Enqueue(MoveTemp(Chunk))
```

<a id="sym-334352"></a>

## UE::ToolsetRegistry::FMCPClientToolset::StartSSEConnection::__anonebe7808b0402

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 340 · function

```
UE::ToolsetRegistry::FMCPClientToolset::StartSSEConnection::__anonebe7808b0402(FHttpRequestPtr Request, FHttpResponsePtr Response, bool bConnectedSuccessfully)
```

Лямбда AST · строки 340–345

```
339 Захват лямбды — [WeakThis = AsWeak()]
341 Если (TSharedPtr<FMCPClientToolset> StrongThis = WeakThis.Pin())
343   Вызывает StrongThis->OnSSEComplete(Request, Response, bConnectedSuccessfully)
```

<a id="sym-334353"></a>

## UE::ToolsetRegistry::FMCPClientToolset::OnSSETick

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 350 · function

```
bool UE::ToolsetRegistry::FMCPClientToolset::OnSSETick(float)
```

AST · строки 350–370

```
352 Если (!SSEStreamState.IsValid())
354   Возвращает false
358 Объявляет — TArray<uint8> Chunk;
359 Цикл с условием — while (SSEStreamState->Queue.Dequeue(Chunk))
361   Если (Chunk.Num() > 0)
363     Вызывает Chunk.Add(0)
364     Обновляет SSEBuffer операцией += с UTF8_TO_TCHAR(reinterpret_cast<const ANSICHAR*>(Chunk.GetData()))
365     Вызывает FlushSSEBuffer()
369 Возвращает true
```

<a id="sym-334354"></a>

## UE::ToolsetRegistry::FMCPClientToolset::OnSSEComplete

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 372 · function

```
void UE::ToolsetRegistry::FMCPClientToolset::OnSSEComplete(FHttpRequestPtr,FHttpResponsePtr Response,bool bConnectedSuccessfully)
```

AST · строки 372–417

```
375 Объявляет — const int32 ResponseCode = (Response.IsValid()) ? Response->GetResponseCode() : 0;
378 Вызывает FTSTicker::GetCoreTicker().RemoveTicker(SSETickerHandle)
380 Вызывает UE_LOGF(LogMCPClientToolset, Log, "MCPClientToolset '%ls': SSE request ended — connected=%d HTTP=%d", *Config.Name, bConnectedSuccessfully ? 1 : 0, ResponseCode)
386 Если (SSEStreamState.IsValid())
388   Объявляет — TArray<uint8> Chunk;
389   Цикл с условием — while (SSEStreamState->Queue.Dequeue(Chunk))
391     Если (Chunk.Num() > 0)
393       Вызывает Chunk.Add(0)
394       Обновляет SSEBuffer операцией += с UTF8_TO_TCHAR(reinterpret_cast<const ANSICHAR*>(Chunk.GetData()))
395       Вызывает FlushSSEBuffer()
398   Вызывает SSEStreamState.Reset()
403 Вызывает RejectAllPendingRequests()
408 Если (CreatePromise.IsValid())
410   Вызывает CreatePromise->SetValue( MakeError(FString::Printf( TEXT("SSE connection to '%s' closed before handshake completed (HTTP %d)"), *Config.Name, ResponseCode)))
414   Вызывает CreatePromise.Reset()
416 Вызывает Self.Reset()
```

<a id="sym-334355"></a>

## UE::ToolsetRegistry::FMCPClientToolset::FlushSSEBuffer

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 423 · function

```
void UE::ToolsetRegistry::FMCPClientToolset::FlushSSEBuffer()
```

AST · строки 423–479

```
427 Цикл с условием — while (true)
430   Объявляет — const int32 LFIdx = SSEBuffer.Find(TEXT("\n\n"), ESearchCase::CaseSensitive);
431   Объявляет — const int32 CRLFIdx = SSEBuffer.Find(TEXT("\r\n\r\n"), ESearchCase::CaseSensitive);
433   Объявляет — int32 DelimIdx = INDEX_NONE;
434   Объявляет — int32 DelimLength = 0;
436   Если (LFIdx != INDEX_NONE && (CRLFIdx == INDEX_NONE || LFIdx <= CRLFIdx))
438     Записывает в DelimIdx значение LFIdx
439     Записывает в DelimLength значение 2
441   Иначе
441     Если (CRLFIdx != INDEX_NONE)
443       Записывает в DelimIdx значение CRLFIdx
444       Записывает в DelimLength значение 4
447   Если (DelimIdx == INDEX_NONE)
449     Выходит из ближайшего цикла или switch — break;
452   Объявляет — const FString EventBlock = SSEBuffer.Left(DelimIdx);
453   Записывает в SSEBuffer значение SSEBuffer.Mid(DelimIdx + DelimLength)
455   Объявляет — FString EventType = TEXT("message");
456   Объявляет — FString EventData;
458   Объявляет — TArray<FString> Lines;
459   Вызывает EventBlock.ParseIntoArrayLines(Lines, /*bCullEmpty=*/false)
461   Перебор — for (const FString& Line : Lines)
463     Если (Line.StartsWith(TEXT("event:"), ESearchCase::CaseSensitive))
465       Записывает в EventType значение Line.Mid(6).TrimStartAndEnd()
467     Иначе
467       Если (Line.StartsWith(TEXT("data:"), ESearchCase::CaseSensitive))
469         Записывает в EventData значение Line.Mid(5).TrimStartAndEnd()
474   Если (!EventData.IsEmpty())
476     Вызывает DispatchSSEEvent(EventType, EventData)
```

<a id="sym-334356"></a>

## UE::ToolsetRegistry::FMCPClientToolset::DispatchSSEEvent

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 481 · function

```
void UE::ToolsetRegistry::FMCPClientToolset::DispatchSSEEvent(const FString & EventType,const FString & Data)
```

AST · строки 481–678

```
483 Если (EventType == TEXT("endpoint"))
487   Объявляет — FString Base = Config.ServerUrl;
488   Если (Base.EndsWith(TEXT("/")))
490     Записывает в Base значение Base.LeftChop(1)
493   Если (Data.StartsWith(TEXT("/")))
497     Объявляет — const int32 SchemeDelim = Base.Find(TEXT("://"), ESearchCase::CaseSensitive);
498     Если (SchemeDelim != INDEX_NONE)
500       Объявляет — const int32 AfterScheme = SchemeDelim + 3;
501       Объявляет — const int32 PathStart = Base.Find(TEXT("/"), ESearchCase::CaseSensitive, ESearchDir::FromStart, AfterScheme);
503       Записывает в MessageEndpointUrl значение (PathStart != INDEX_NONE) ? Base.Left(PathStart) + Data : Base + Data
507     Иначе
509       Записывает в MessageEndpointUrl значение Base + Data
512   Иначе
514     Записывает в MessageEndpointUrl значение Data
517   Вызывает UE_LOGF(LogMCPClientToolset, Log, "MCPClientToolset '%ls': message endpoint = %ls", *Config.Name, *MessageEndpointUrl)
521   Объявляет — TSharedPtr<FJsonObject> InitParams = MakeShared<FJsonObject>();
522   Вызывает InitParams->SetStringField(TEXT("protocolVersion"), TEXT("2024-11-05"))
523   Вызывает InitParams->SetObjectField(TEXT("capabilities"), MakeShared<FJsonObject>())
525   Объявляет — TSharedPtr<FJsonObject> ClientInfo = MakeShared<FJsonObject>();
526   Вызывает ClientInfo->SetStringField(TEXT("name"), TEXT("UE-ToolsetRegistry"))
527   Вызывает ClientInfo->SetStringField(TEXT("version"), TEXT("1.0"))
528   Вызывает InitParams->SetObjectField(TEXT("clientInfo"), ClientInfo)
530   Вызывает SendRequest(TEXT("initialize"), InitParams) .Next([WeakThis = AsWeak()](TSharedPtr<FJsonObject> InitResponse) { TSharedPtr<FMCPClientToolset> StrongThis = WeakThis.Pin(); if (!StrongThis.IsValid()) { return; } if (!InitResponse.IsValid()) { if (StrongThis->CreatePromise.IsValid()) { StrongThis->CreatePromise->SetValue( MakeError(FString::Printf(TEXT("MCP initialize failed for '%s'"), *StrongThis->Config.Name))); StrongThis->CreatePromise.Reset(); } StrongThis->Self.Reset(); return; } // Cache server version from result.serverInfo { const TSharedPtr<FJsonObject>* ResultObj = nullptr; if (InitResponse->TryGetObjectField(TEXT("result"), ResultObj) && ResultObj) { const TSharedPtr<FJsonObject>* ServerInfoObj = nullptr; if ((*ResultObj)->TryGetObjectField(TEXT("serverInfo"), ServerInfoObj) && ServerInfoObj) { (*ServerInfoObj)->TryGetStringField(TEXT("version"), StrongThis->ServerVersion); } } } // ---- Step 3: send notifications/initialized (fire-and-forget) ---- { TSharedPtr<IHttpRequest, ESPMode::ThreadSafe> NotifRequest = FHttpModule::Get().CreateRequest(); NotifRequest->SetURL(StrongThis->MessageEndpointUrl); NotifRequest->SetVerb(TEXT("POST")); NotifRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json")); const FString AuthHdr = StrongThis->GetAuthHeader(); if (!AuthHdr.IsEmpty()) { NotifRequest->SetHeader(TEXT("Authorization"), AuthHdr); } TSharedPtr<FJsonObject> Notif = MakeShared<FJsonObject>(); Notif->SetStringField(TEXT("jsonrpc"), TEXT("2.0")); Notif->SetStringField(TEXT("method"), TEXT("notifications/initialized")); FString NotifBody; TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&NotifBody); FJsonSerializer::Serialize(Notif.ToSharedRef(), Writer); NotifRequest->SetContentAsString(NotifBody); NotifRequest->ProcessRequest(); } // ---- Step 4: send tools/list ---- StrongThis->SendRequest(TEXT("tools/list"), nullptr) .Next([WeakThis](TSharedPtr<FJsonObject> ToolsResponse) { TSharedPtr<FMCPClientToolset> StrongThis2 = WeakThis.Pin(); if (!StrongThis2.IsValid()) { return; } if (!ToolsResponse.IsValid()) { if (StrongThis2->CreatePromise.IsValid()) { StrongThis2->CreatePromise->SetValue( MakeError(FString::Printf(TEXT("MCP tools/list failed for '%s'"), *StrongThis2->Config.Name))); StrongThis2->CreatePromise.Reset(); } StrongThis2->Self.Reset(); return; } // Extract tools array from result TArray<TSharedPtr<FJsonValue>> Tools; { const TSharedPtr<FJsonObject>* ResultObj = nullptr; if (ToolsResponse->TryGetObjectField(TEXT("result"), ResultObj) && ResultObj) { const TArray<TSharedPtr<FJsonValue>>* ToolsArray = nullptr; if ((*ResultObj)->TryGetArrayField(TEXT("tools"), ToolsArray) && ToolsArray) { Tools = *ToolsArray; } } } // ---- Step 5: build schema and resolve Create() ---- StrongThis2->CachedSchemaJson = StrongThis2->BuildSchemaFromMCPTools(Tools); UE_LOGF(LogMCPClientToolset, Log, "MCPClientToolset '%ls': registered %d tool(s)", *StrongThis2->Config.Name, Tools.Num()); if (StrongThis2->CreatePromise.IsValid()) { StrongThis2->CreatePromise->SetValue(MakeValue(StrongThis2)); StrongThis2->CreatePromise.Reset(); } StrongThis2->Self.Reset(); }); })
641 Иначе
641   Если (EventType == TEXT("message"))
644     Объявляет — TSharedPtr<FJsonObject> JsonResponse;
645     Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Data);
646     Если (!FJsonSerializer::Deserialize(Reader, JsonResponse) || !JsonResponse.IsValid())
648       Вызывает UE_LOGF(LogMCPClientToolset, Warning, "MCPClientToolset '%ls': failed to parse SSE message JSON", *Config.Name)
650       Завершает вызов без значения
654     Объявляет — int32 RequestId = -1;
656     Объявляет — double IdDouble = 0.0;
657     Если (JsonResponse->TryGetNumberField(TEXT("id"), IdDouble))
659       Записывает в RequestId значение static_cast<int32>(IdDouble)
661     Иначе
663       Объявляет — FString IdStr;
664       Если (JsonResponse->TryGetStringField(TEXT("id"), IdStr))
666         Записывает в RequestId значение FCString::Atoi(*IdStr)
671     Если (TSharedPtr<TPromise<TSharedPtr<FJsonObject>>>* PromisePtr = PendingRequests.Find(RequestId))
673       Вызывает (*PromisePtr)->SetValue(JsonResponse)
674       Вызывает PendingRequests.Remove(RequestId)
```

<a id="sym-334357"></a>

## UE::ToolsetRegistry::FMCPClientToolset::DispatchSSEEvent::__anonebe7808b0502

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 532 · function

```
UE::ToolsetRegistry::FMCPClientToolset::DispatchSSEEvent::__anonebe7808b0502(TSharedPtr<FJsonObject> InitResponse)
```

Лямбда AST · строки 532–639

```
531 Захват лямбды — [WeakThis = AsWeak()]
533 Объявляет — TSharedPtr<FMCPClientToolset> StrongThis = WeakThis.Pin();
534 Если (!StrongThis.IsValid())
536   Завершает вызов без значения
539 Если (!InitResponse.IsValid())
541   Если (StrongThis->CreatePromise.IsValid())
543     Вызывает StrongThis->CreatePromise->SetValue( MakeError(FString::Printf(TEXT("MCP initialize failed for '%s'"), *StrongThis->Config.Name)))
545     Вызывает StrongThis->CreatePromise.Reset()
547   Вызывает StrongThis->Self.Reset()
548   Завершает вызов без значения
553 Объявляет — const TSharedPtr<FJsonObject>* ResultObj = nullptr;
554 Если (InitResponse->TryGetObjectField(TEXT("result"), ResultObj) && ResultObj)
556   Объявляет — const TSharedPtr<FJsonObject>* ServerInfoObj = nullptr;
557   Если ((*ResultObj)->TryGetObjectField(TEXT("serverInfo"), ServerInfoObj) && ServerInfoObj)
559     Вызывает (*ServerInfoObj)->TryGetStringField(TEXT("version"), StrongThis->ServerVersion)
566 Объявляет — TSharedPtr<IHttpRequest, ESPMode::ThreadSafe> NotifRequest = FHttpModule::Get().CreateRequest();
567 Вызывает NotifRequest->SetURL(StrongThis->MessageEndpointUrl)
568 Вызывает NotifRequest->SetVerb(TEXT("POST"))
569 Вызывает NotifRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json"))
571 Объявляет — const FString AuthHdr = StrongThis->GetAuthHeader();
572 Если (!AuthHdr.IsEmpty())
574   Вызывает NotifRequest->SetHeader(TEXT("Authorization"), AuthHdr)
577 Объявляет — TSharedPtr<FJsonObject> Notif = MakeShared<FJsonObject>();
578 Вызывает Notif->SetStringField(TEXT("jsonrpc"), TEXT("2.0"))
579 Вызывает Notif->SetStringField(TEXT("method"), TEXT("notifications/initialized"))
581 Объявляет — FString NotifBody;
582 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&NotifBody);
583 Вызывает FJsonSerializer::Serialize(Notif.ToSharedRef(), Writer)
585 Вызывает NotifRequest->SetContentAsString(NotifBody)
586 Вызывает NotifRequest->ProcessRequest()
590 Вызывает StrongThis->SendRequest(TEXT("tools/list"), nullptr) .Next([WeakThis](TSharedPtr<FJsonObject> ToolsResponse) { TSharedPtr<FMCPClientToolset> StrongThis2 = WeakThis.Pin(); if (!StrongThis2.IsValid()) { return; } if (!ToolsResponse.IsValid()) { if (StrongThis2->CreatePromise.IsValid()) { StrongThis2->CreatePromise->SetValue( MakeError(FString::Printf(TEXT("MCP tools/list failed for '%s'"), *StrongThis2->Config.Name))); StrongThis2->CreatePromise.Reset(); } StrongThis2->Self.Reset(); return; } // Extract tools array from result TArray<TSharedPtr<FJsonValue>> Tools; { const TSharedPtr<FJsonObject>* ResultObj = nullptr; if (ToolsResponse->TryGetObjectField(TEXT("result"), ResultObj) && ResultObj) { const TArray<TSharedPtr<FJsonValue>>* ToolsArray = nullptr; if ((*ResultObj)->TryGetArrayField(TEXT("tools"), ToolsArray) && ToolsArray) { Tools = *ToolsArray; } } } // ---- Step 5: build schema and resolve Create() ---- StrongThis2->CachedSchemaJson = StrongThis2->BuildSchemaFromMCPTools(Tools); UE_LOGF(LogMCPClientToolset, Log, "MCPClientToolset '%ls': registered %d tool(s)", *StrongThis2->Config.Name, Tools.Num()); if (StrongThis2->CreatePromise.IsValid()) { StrongThis2->CreatePromise->SetValue(MakeValue(StrongThis2)); StrongThis2->CreatePromise.Reset(); } StrongThis2->Self.Reset(); })
```

<a id="sym-334358"></a>

## UE::ToolsetRegistry::FMCPClientToolset::DispatchSSEEvent::__anonebe7808b0502::__anonebe7808b0602

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 592 · function

```
UE::ToolsetRegistry::FMCPClientToolset::DispatchSSEEvent::__anonebe7808b0502::__anonebe7808b0602(TSharedPtr<FJsonObject> ToolsResponse)
```

Лямбда AST · строки 592–638

```
591 Захват лямбды — [WeakThis]
593 Объявляет — TSharedPtr<FMCPClientToolset> StrongThis2 = WeakThis.Pin();
594 Если (!StrongThis2.IsValid())
596   Завершает вызов без значения
599 Если (!ToolsResponse.IsValid())
601   Если (StrongThis2->CreatePromise.IsValid())
603     Вызывает StrongThis2->CreatePromise->SetValue( MakeError(FString::Printf(TEXT("MCP tools/list failed for '%s'"), *StrongThis2->Config.Name)))
605     Вызывает StrongThis2->CreatePromise.Reset()
607   Вызывает StrongThis2->Self.Reset()
608   Завершает вызов без значения
612 Объявляет — TArray<TSharedPtr<FJsonValue>> Tools;
614 Объявляет — const TSharedPtr<FJsonObject>* ResultObj = nullptr;
615 Если (ToolsResponse->TryGetObjectField(TEXT("result"), ResultObj) && ResultObj)
617   Объявляет — const TArray<TSharedPtr<FJsonValue>>* ToolsArray = nullptr;
618   Если ((*ResultObj)->TryGetArrayField(TEXT("tools"), ToolsArray) && ToolsArray)
620     Записывает в Tools значение *ToolsArray
626 Записывает в StrongThis2->CachedSchemaJson значение StrongThis2->BuildSchemaFromMCPTools(Tools)
628 Вызывает UE_LOGF(LogMCPClientToolset, Log, "MCPClientToolset '%ls': registered %d tool(s)", *StrongThis2->Config.Name, Tools.Num())
632 Если (StrongThis2->CreatePromise.IsValid())
634   Вызывает StrongThis2->CreatePromise->SetValue(MakeValue(StrongThis2))
635   Вызывает StrongThis2->CreatePromise.Reset()
637 Вызывает StrongThis2->Self.Reset()
```

<a id="sym-334359"></a>

## UE::ToolsetRegistry::FMCPClientToolset::SendRequest

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 684 · function

```
TFuture<TSharedPtr<FJsonObject>> UE::ToolsetRegistry::FMCPClientToolset::SendRequest(const FString & Method,TSharedPtr<FJsonObject> Params)
```

AST · строки 684–768

```
688 Если (Config.bStreamableHTTP)
690   Возвращает SendStreamableHTTPRequest(Method, Params)
694 Объявляет — auto Promise = MakeShared<TPromise<TSharedPtr<FJsonObject>>>();
695 Объявляет — TFuture<TSharedPtr<FJsonObject>> Future = Promise->GetFuture();
697 Если (MessageEndpointUrl.IsEmpty())
699   Вызывает UE_LOGF(LogMCPClientToolset, Warning, "MCPClientToolset '%ls': SendRequest called before endpoint is known (method=%ls)", *Config.Name, *Method)
702   Вызывает Promise->SetValue(nullptr)
703   Возвращает Future
706 Объявляет — const int32 RequestId = NextRequestId++;
709 Объявляет — TSharedPtr<FJsonObject> JsonRpc = MakeShared<FJsonObject>();
710 Вызывает JsonRpc->SetStringField(TEXT("jsonrpc"), TEXT("2.0"))
711 Вызывает JsonRpc->SetNumberField(TEXT("id"), RequestId)
712 Вызывает JsonRpc->SetStringField(TEXT("method"), Method)
713 Если (Params.IsValid())
715   Вызывает JsonRpc->SetObjectField(TEXT("params"), Params)
718 Объявляет — FString RequestBody;
720 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&RequestBody);
721 Вызывает FJsonSerializer::Serialize(JsonRpc.ToSharedRef(), Writer)
725 Вызывает PendingRequests.Add(RequestId, Promise)
728 Объявляет — TSharedPtr<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
729 Вызывает HttpRequest->SetURL(MessageEndpointUrl)
730 Вызывает HttpRequest->SetVerb(TEXT("POST"))
731 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json"))
733 Объявляет — const FString AuthHdr = GetAuthHeader();
734 Если (!AuthHdr.IsEmpty())
736   Вызывает HttpRequest->SetHeader(TEXT("Authorization"), AuthHdr)
738 Вызывает HttpRequest->SetContentAsString(RequestBody)
742 Объявляет — const int32 CapturedId = RequestId;
744 Вызывает HttpRequest->OnProcessRequestComplete().BindLambda( [WeakThis = AsWeak(), CapturedId](FHttpRequestPtr /*Req*/, FHttpResponsePtr Response, bool bSuccess) { // A 202 Accepted means the server queued the request; response via SSE. // Anything else (or a network failure) is a hard error. const bool bAccepted = bSuccess && Response.IsValid() && (Response->GetResponseCode() == 202 || EHttpResponseCodes::IsOk(Response->GetResponseCode())); if (!bAccepted) { if (TSharedPtr<FMCPClientToolset> StrongThis = WeakThis.Pin()) { if (TSharedPtr<TPromise<TSharedPtr<FJsonObject>>>* PromisePtr = StrongThis->PendingRequests.Find(CapturedId)) { (*PromisePtr)->SetValue(nullptr); StrongThis->PendingRequests.Remove(CapturedId); } } } })
766 Вызывает HttpRequest->ProcessRequest()
767 Возвращает Future
```

<a id="sym-334360"></a>

## UE::ToolsetRegistry::FMCPClientToolset::SendRequest::__anonebe7808b0702

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 746 · function

```
UE::ToolsetRegistry::FMCPClientToolset::SendRequest::__anonebe7808b0702(FHttpRequestPtr , FHttpResponsePtr Response, bool bSuccess)
```

Лямбда AST · строки 746–764

```
745 Захват лямбды — [WeakThis = AsWeak(), CapturedId]
749 Объявляет — const bool bAccepted = bSuccess && Response.IsValid() && (Response->GetResponseCode() == 202 || EHttpResponseCodes::IsOk(Response->GetResponseCode()));
752 Если (!bAccepted)
754   Если (TSharedPtr<FMCPClientToolset> StrongThis = WeakThis.Pin())
756     Если (TSharedPtr<TPromise<TSharedPtr<FJsonObject>>>* PromisePtr = StrongThis->PendingRequests.Find(CapturedId))
759       Вызывает (*PromisePtr)->SetValue(nullptr)
760       Вызывает StrongThis->PendingRequests.Remove(CapturedId)
```

<a id="sym-334361"></a>

## UE::ToolsetRegistry::FMCPClientToolset::BuildSchemaFromMCPTools

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 770 · function

```
FString UE::ToolsetRegistry::FMCPClientToolset::BuildSchemaFromMCPTools(const TArray<TSharedPtr<FJsonValue>> & Tools)
```

AST · строки 770–828

```
774 Объявляет — TSharedPtr<FJsonObject> Schema = MakeShared<FJsonObject>();
775 Вызывает Schema->SetStringField(TEXT("name"), Config.Name)
776 Вызывает Schema->SetStringField(TEXT("description"), Config.Description.IsEmpty() ? Config.Name : Config.Description)
777 Вызывает Schema->SetStringField(TEXT("version"), TEXT("1.0"))
779 Объявляет — TArray<TSharedPtr<FJsonValue>> ToolsArray;
780 Перебор — for (const TSharedPtr<FJsonValue>& ToolValue : Tools)
782   Объявляет — const TSharedPtr<FJsonObject>* ToolObj = nullptr;
783   Если (!ToolValue.IsValid() || !ToolValue->TryGetObject(ToolObj) || !ToolObj)
785     Переходит к следующей итерации — continue;
790   Объявляет — TSharedPtr<FJsonObject> Tool = MakeShared<FJsonObject>();
791   Записывает в Tool->Values значение (*ToolObj)->Values
795   Объявляет — FString UnqualifiedName;
796   Если (Tool->TryGetStringField(TEXT("name"), UnqualifiedName))
798     Вызывает Tool->SetStringField(TEXT("name"), Config.Name + TEXT(".") + UnqualifiedName)
802   Вызывает Tool->Values.Remove(TEXT("execution"))
805   Объявляет — static const TCHAR* SchemaFields[] = { TEXT("inputSchema"), TEXT("outputSchema") };
806   Перебор — for (const TCHAR* FieldName : SchemaFields)
808     Объявляет — const TSharedPtr<FJsonObject>* SchemaPtr = nullptr;
809     Если (Tool->TryGetObjectField(FieldName, SchemaPtr) && SchemaPtr)
811       Объявляет — TSharedPtr<FJsonObject> Sanitized = MakeShared<FJsonObject>();
812       Записывает в Sanitized->Values значение (*SchemaPtr)->Values
813       Вызывает Sanitized->Values.Remove(TEXT("title"))
814       Вызывает Sanitized->Values.Remove(TEXT("$schema"))
815       Вызывает Sanitized->Values.Remove(TEXT("additionalProperties"))
816       Вызывает Tool->SetObjectField(FieldName, Sanitized)
820   Вызывает ToolsArray.Add(MakeShared<FJsonValueObject>(Tool))
822 Вызывает Schema->SetArrayField(TEXT("tools"), ToolsArray)
824 Объявляет — FString SchemaStr;
825 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&SchemaStr);
826 Вызывает FJsonSerializer::Serialize(Schema.ToSharedRef(), Writer)
827 Возвращает SchemaStr
```

<a id="sym-334362"></a>

## UE::ToolsetRegistry::FMCPClientToolset::MCPResultToString

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 830 · function

```
FString UE::ToolsetRegistry::FMCPClientToolset::MCPResultToString(TSharedPtr<FJsonObject> Result)
```

AST · строки 830–880

```
835 Если (!Result.IsValid())
837   Возвращает TEXT("{}")
841 Объявляет — const TArray<TSharedPtr<FJsonValue>>* ContentArray = nullptr;
842 Если (!Result->TryGetArrayField(TEXT("content"), ContentArray) || !ContentArray)
845   Объявляет — FString FallbackStr;
846   Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&FallbackStr);
847   Вызывает FJsonSerializer::Serialize(Result.ToSharedRef(), Writer)
848   Возвращает FallbackStr
851 Объявляет — TArray<FString> TextParts;
852 Перебор — for (const TSharedPtr<FJsonValue>& Item : *ContentArray)
854   Объявляет — const TSharedPtr<FJsonObject>* ItemObj = nullptr;
855   Если (!Item.IsValid() || !Item->TryGetObject(ItemObj) || !ItemObj)
857     Переходит к следующей итерации — continue;
860   Объявляет — FString Type;
861   Вызывает (*ItemObj)->TryGetStringField(TEXT("type"), Type)
862   Если (Type == TEXT("text"))
864     Объявляет — FString Text;
865     Если ((*ItemObj)->TryGetStringField(TEXT("text"), Text))
867       Вызывает TextParts.Add(Text)
873 Объявляет — TSharedPtr<FJsonObject> Response = MakeShared<FJsonObject>();
874 Вызывает Response->SetStringField(TEXT("text"), FString::Join(TextParts, TEXT("\n")))
876 Объявляет — FString ResponseStr;
877 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&ResponseStr);
878 Вызывает FJsonSerializer::Serialize(Response.ToSharedRef(), Writer)
879 Возвращает ResponseStr
```

<a id="sym-334363"></a>

## UE::ToolsetRegistry::FMCPClientToolset::RejectAllPendingRequests

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 882 · function

```
void UE::ToolsetRegistry::FMCPClientToolset::RejectAllPendingRequests()
```

AST · строки 882–892

```
884 Перебор — for (auto& Pair : PendingRequests)
886   Если (Pair.Value.IsValid())
888     Вызывает Pair.Value->SetValue(nullptr)
891 Вызывает PendingRequests.Empty()
```

<a id="sym-334364"></a>

## UE::ToolsetRegistry::FMCPClientToolset::StartStreamableHTTPHandshake

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 898 · function

```
void UE::ToolsetRegistry::FMCPClientToolset::StartStreamableHTTPHandshake()
```

AST · строки 898–1026

```
900 Вызывает UE_LOGF(LogMCPClientToolset, Log, "MCPClientToolset '%ls': starting Streamable HTTP handshake at %ls", *Config.Name, *Config.ServerUrl)
904 Объявляет — TSharedPtr<FJsonObject> InitParams = MakeShared<FJsonObject>();
905 Вызывает InitParams->SetStringField(TEXT("protocolVersion"), TEXT("2024-11-05"))
906 Вызывает InitParams->SetObjectField(TEXT("capabilities"), MakeShared<FJsonObject>())
908 Объявляет — TSharedPtr<FJsonObject> ClientInfo = MakeShared<FJsonObject>();
909 Вызывает ClientInfo->SetStringField(TEXT("name"), TEXT("UE-ToolsetRegistry"))
910 Вызывает ClientInfo->SetStringField(TEXT("version"), TEXT("1.0"))
911 Вызывает InitParams->SetObjectField(TEXT("clientInfo"), ClientInfo)
913 Вызывает SendStreamableHTTPRequest(TEXT("initialize"), InitParams) .Next([WeakThis = AsWeak()](TSharedPtr<FJsonObject> InitResponse) { TSharedPtr<FMCPClientToolset> StrongThis = WeakThis.Pin(); if (!StrongThis.IsValid()) { return; } if (!InitResponse.IsValid()) { if (StrongThis->CreatePromise.IsValid()) { StrongThis->CreatePromise->SetValue( MakeError(FString::Printf(TEXT("MCP initialize failed for '%s'"), *StrongThis->Config.Name))); StrongThis->CreatePromise.Reset(); } StrongThis->Self.Reset(); return; } // Cache server version from result.serverInfo { const TSharedPtr<FJsonObject>* ResultObj = nullptr; if (InitResponse->TryGetObjectField(TEXT("result"), ResultObj) && ResultObj) { const TSharedPtr<FJsonObject>* ServerInfoObj = nullptr; if ((*ResultObj)->TryGetObjectField(TEXT("serverInfo"), ServerInfoObj) && ServerInfoObj) { (*ServerInfoObj)->TryGetStringField(TEXT("version"), StrongThis->ServerVersion); } } } // Fire-and-forget: notifications/initialized { TSharedPtr<FJsonObject> Notif = MakeShared<FJsonObject>(); Notif->SetStringField(TEXT("jsonrpc"), TEXT("2.0")); Notif->SetStringField(TEXT("method"), TEXT("notifications/initialized")); FString NotifBody; TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&NotifBody); FJsonSerializer::Serialize(Notif.ToSharedRef(), Writer); TSharedPtr<IHttpRequest, ESPMode::ThreadSafe> NotifRequest = FHttpModule::Get().CreateRequest(); NotifRequest->SetURL(StrongThis->Config.ServerUrl); NotifRequest->SetVerb(TEXT("POST")); NotifRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json")); NotifRequest->SetHeader(TEXT("Accept"), TEXT("application/json, text/event-stream")); const FString AuthHdr = StrongThis->GetAuthHeader(); if (!AuthHdr.IsEmpty()) { NotifRequest->SetHeader(TEXT("Authorization"), AuthHdr); } if (!StrongThis->StreamableSessionId.IsEmpty()) { NotifRequest->SetHeader(TEXT("Mcp-Session-Id"), StrongThis->StreamableSessionId); } NotifRequest->SetContentAsString(NotifBody); NotifRequest->ProcessRequest(); } // tools/list StrongThis->SendStreamableHTTPRequest(TEXT("tools/list"), nullptr) .Next([WeakThis](TSharedPtr<FJsonObject> ToolsResponse) { TSharedPtr<FMCPClientToolset> StrongThis2 = WeakThis.Pin(); if (!StrongThis2.IsValid()) { return; } if (!ToolsResponse.IsValid()) { if (StrongThis2->CreatePromise.IsValid()) { StrongThis2->CreatePromise->SetValue( MakeError(FString::Printf(TEXT("MCP tools/list failed for '%s'"), *StrongThis2->Config.Name))); StrongThis2->CreatePromise.Reset(); } StrongThis2->Self.Reset(); return; } // Extract tools array from result TArray<TSharedPtr<FJsonValue>> Tools; { const TSharedPtr<FJsonObject>* ResultObj = nullptr; if (ToolsResponse->TryGetObjectField(TEXT("result"), ResultObj) && ResultObj) { const TArray<TSharedPtr<FJsonValue>>* ToolsArray = nullptr; if ((*ResultObj)->TryGetArrayField(TEXT("tools"), ToolsArray) && ToolsArray) { Tools = *ToolsArray; } } } StrongThis2->CachedSchemaJson = StrongThis2->BuildSchemaFromMCPTools(Tools); UE_LOGF(LogMCPClientToolset, Log, "MCPClientToolset '%ls': registered %d tool(s)", *StrongThis2->Config.Name, Tools.Num()); if (StrongThis2->CreatePromise.IsValid()) { StrongThis2->CreatePromise->SetValue(MakeValue(StrongThis2)); StrongThis2->CreatePromise.Reset(); } StrongThis2->Self.Reset(); }); })
```

<a id="sym-334365"></a>

## UE::ToolsetRegistry::FMCPClientToolset::StartStreamableHTTPHandshake::__anonebe7808b0802

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 915 · function

```
UE::ToolsetRegistry::FMCPClientToolset::StartStreamableHTTPHandshake::__anonebe7808b0802(TSharedPtr<FJsonObject> InitResponse)
```

Лямбда AST · строки 915–1025

```
914 Захват лямбды — [WeakThis = AsWeak()]
916 Объявляет — TSharedPtr<FMCPClientToolset> StrongThis = WeakThis.Pin();
917 Если (!StrongThis.IsValid())
919   Завершает вызов без значения
922 Если (!InitResponse.IsValid())
924   Если (StrongThis->CreatePromise.IsValid())
926     Вызывает StrongThis->CreatePromise->SetValue( MakeError(FString::Printf(TEXT("MCP initialize failed for '%s'"), *StrongThis->Config.Name)))
928     Вызывает StrongThis->CreatePromise.Reset()
930   Вызывает StrongThis->Self.Reset()
931   Завершает вызов без значения
936 Объявляет — const TSharedPtr<FJsonObject>* ResultObj = nullptr;
937 Если (InitResponse->TryGetObjectField(TEXT("result"), ResultObj) && ResultObj)
939   Объявляет — const TSharedPtr<FJsonObject>* ServerInfoObj = nullptr;
940   Если ((*ResultObj)->TryGetObjectField(TEXT("serverInfo"), ServerInfoObj) && ServerInfoObj)
942     Вызывает (*ServerInfoObj)->TryGetStringField(TEXT("version"), StrongThis->ServerVersion)
949 Объявляет — TSharedPtr<FJsonObject> Notif = MakeShared<FJsonObject>();
950 Вызывает Notif->SetStringField(TEXT("jsonrpc"), TEXT("2.0"))
951 Вызывает Notif->SetStringField(TEXT("method"), TEXT("notifications/initialized"))
953 Объявляет — FString NotifBody;
954 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&NotifBody);
955 Вызывает FJsonSerializer::Serialize(Notif.ToSharedRef(), Writer)
957 Объявляет — TSharedPtr<IHttpRequest, ESPMode::ThreadSafe> NotifRequest = FHttpModule::Get().CreateRequest();
958 Вызывает NotifRequest->SetURL(StrongThis->Config.ServerUrl)
959 Вызывает NotifRequest->SetVerb(TEXT("POST"))
960 Вызывает NotifRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json"))
961 Вызывает NotifRequest->SetHeader(TEXT("Accept"), TEXT("application/json, text/event-stream"))
963 Объявляет — const FString AuthHdr = StrongThis->GetAuthHeader();
964 Если (!AuthHdr.IsEmpty())
966   Вызывает NotifRequest->SetHeader(TEXT("Authorization"), AuthHdr)
968 Если (!StrongThis->StreamableSessionId.IsEmpty())
970   Вызывает NotifRequest->SetHeader(TEXT("Mcp-Session-Id"), StrongThis->StreamableSessionId)
972 Вызывает NotifRequest->SetContentAsString(NotifBody)
973 Вызывает NotifRequest->ProcessRequest()
977 Вызывает StrongThis->SendStreamableHTTPRequest(TEXT("tools/list"), nullptr) .Next([WeakThis](TSharedPtr<FJsonObject> ToolsResponse) { TSharedPtr<FMCPClientToolset> StrongThis2 = WeakThis.Pin(); if (!StrongThis2.IsValid()) { return; } if (!ToolsResponse.IsValid()) { if (StrongThis2->CreatePromise.IsValid()) { StrongThis2->CreatePromise->SetValue( MakeError(FString::Printf(TEXT("MCP tools/list failed for '%s'"), *StrongThis2->Config.Name))); StrongThis2->CreatePromise.Reset(); } StrongThis2->Self.Reset(); return; } // Extract tools array from result TArray<TSharedPtr<FJsonValue>> Tools; { const TSharedPtr<FJsonObject>* ResultObj = nullptr; if (ToolsResponse->TryGetObjectField(TEXT("result"), ResultObj) && ResultObj) { const TArray<TSharedPtr<FJsonValue>>* ToolsArray = nullptr; if ((*ResultObj)->TryGetArrayField(TEXT("tools"), ToolsArray) && ToolsArray) { Tools = *ToolsArray; } } } StrongThis2->CachedSchemaJson = StrongThis2->BuildSchemaFromMCPTools(Tools); UE_LOGF(LogMCPClientToolset, Log, "MCPClientToolset '%ls': registered %d tool(s)", *StrongThis2->Config.Name, Tools.Num()); if (StrongThis2->CreatePromise.IsValid()) { StrongThis2->CreatePromise->SetValue(MakeValue(StrongThis2)); StrongThis2->CreatePromise.Reset(); } StrongThis2->Self.Reset(); })
```

<a id="sym-334366"></a>

## UE::ToolsetRegistry::FMCPClientToolset::StartStreamableHTTPHandshake::__anonebe7808b0802::__anonebe7808b0902

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 979 · function

```
UE::ToolsetRegistry::FMCPClientToolset::StartStreamableHTTPHandshake::__anonebe7808b0802::__anonebe7808b0902(TSharedPtr<FJsonObject> ToolsResponse)
```

Лямбда AST · строки 979–1024

```
978 Захват лямбды — [WeakThis]
980 Объявляет — TSharedPtr<FMCPClientToolset> StrongThis2 = WeakThis.Pin();
981 Если (!StrongThis2.IsValid())
983   Завершает вызов без значения
986 Если (!ToolsResponse.IsValid())
988   Если (StrongThis2->CreatePromise.IsValid())
990     Вызывает StrongThis2->CreatePromise->SetValue( MakeError(FString::Printf(TEXT("MCP tools/list failed for '%s'"), *StrongThis2->Config.Name)))
992     Вызывает StrongThis2->CreatePromise.Reset()
994   Вызывает StrongThis2->Self.Reset()
995   Завершает вызов без значения
999 Объявляет — TArray<TSharedPtr<FJsonValue>> Tools;
1001 Объявляет — const TSharedPtr<FJsonObject>* ResultObj = nullptr;
1002 Если (ToolsResponse->TryGetObjectField(TEXT("result"), ResultObj) && ResultObj)
1004   Объявляет — const TArray<TSharedPtr<FJsonValue>>* ToolsArray = nullptr;
1005   Если ((*ResultObj)->TryGetArrayField(TEXT("tools"), ToolsArray) && ToolsArray)
1007     Записывает в Tools значение *ToolsArray
1012 Записывает в StrongThis2->CachedSchemaJson значение StrongThis2->BuildSchemaFromMCPTools(Tools)
1014 Вызывает UE_LOGF(LogMCPClientToolset, Log, "MCPClientToolset '%ls': registered %d tool(s)", *StrongThis2->Config.Name, Tools.Num())
1018 Если (StrongThis2->CreatePromise.IsValid())
1020   Вызывает StrongThis2->CreatePromise->SetValue(MakeValue(StrongThis2))
1021   Вызывает StrongThis2->CreatePromise.Reset()
1023 Вызывает StrongThis2->Self.Reset()
```

<a id="sym-334367"></a>

## UE::ToolsetRegistry::FMCPClientToolset::SendStreamableHTTPRequest

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 1028 · function

```
TFuture<TSharedPtr<FJsonObject>> UE::ToolsetRegistry::FMCPClientToolset::SendStreamableHTTPRequest(const FString & Method,TSharedPtr<FJsonObject> Params)
```

AST · строки 1028–1249

```
1031 Объявляет — auto Promise = MakeShared<TPromise<TSharedPtr<FJsonObject>>>();
1032 Объявляет — TFuture<TSharedPtr<FJsonObject>> Future = Promise->GetFuture();
1034 Объявляет — const int32 RequestId = NextRequestId++;
1037 Объявляет — TSharedPtr<FJsonObject> JsonRpc = MakeShared<FJsonObject>();
1038 Вызывает JsonRpc->SetStringField(TEXT("jsonrpc"), TEXT("2.0"))
1039 Вызывает JsonRpc->SetNumberField(TEXT("id"), RequestId)
1040 Вызывает JsonRpc->SetStringField(TEXT("method"), Method)
1041 Если (Params.IsValid())
1043   Вызывает JsonRpc->SetObjectField(TEXT("params"), Params)
1046 Объявляет — FString RequestBody;
1048 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&RequestBody);
1049 Вызывает FJsonSerializer::Serialize(JsonRpc.ToSharedRef(), Writer)
1052 Вызывает PendingRequests.Add(RequestId, Promise)
1055 Объявляет — TSharedPtr<FSSEStreamState, ESPMode::ThreadSafe> StreamState = MakeShared<FSSEStreamState, ESPMode::ThreadSafe>();
1058 Вызывает UE_LOGF(LogMCPClientToolset, Log, "MCPClientToolset '%ls': SendStreamableHTTPRequest URL='%ls' len=%d method=%ls", *Config.Name, *Config.ServerUrl, Config.ServerUrl.Len(), *Method)
1061 Объявляет — TSharedPtr<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
1062 Вызывает HttpRequest->SetURL(Config.ServerUrl)
1063 Вызывает HttpRequest->SetVerb(TEXT("POST"))
1064 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json"))
1065 Вызывает HttpRequest->SetHeader(TEXT("Accept"), TEXT("application/json, text/event-stream"))
1067 Объявляет — const FString AuthHdr = GetAuthHeader();
1068 Если (!AuthHdr.IsEmpty())
1070   Вызывает HttpRequest->SetHeader(TEXT("Authorization"), AuthHdr)
1072 Если (!StreamableSessionId.IsEmpty())
1074   Вызывает HttpRequest->SetHeader(TEXT("Mcp-Session-Id"), StreamableSessionId)
1076 Вызывает HttpRequest->SetContentAsString(RequestBody)
1079 Объявляет — TSharedPtr<FSSEStreamState, ESPMode::ThreadSafe> CapturedStreamState = StreamState;
1080 Вызывает HttpRequest->SetResponseBodyReceiveStreamDelegateV2( FHttpRequestStreamDelegateV2::CreateLambda( [CapturedStreamState](void* Ptr, int64& InOutLength) { if (CapturedStreamState.IsValid() && InOutLength > 0) { TArray<uint8> Chunk; Chunk.Append(static_cast<const uint8*>(Ptr), static_cast<int32>(InOutLength)); CapturedStreamState->Queue.Enqueue(MoveTemp(Chunk)); } }))
1092 Объявляет — const int32 CapturedId = RequestId;
1094 Вызывает HttpRequest->OnProcessRequestComplete().BindLambda( [WeakThis = AsWeak(), CapturedStreamState, CapturedId] (FHttpRequestPtr /*Req*/, FHttpResponsePtr Response, bool bSuccess) { TSharedPtr<FMCPClientToolset> StrongThis = WeakThis.Pin(); if (!StrongThis.IsValid()) { return; } // Drain the SPSC queue into a single buffer TArray<uint8> AllBytes; if (CapturedStreamState.IsValid()) { TArray<uint8> Chunk; while (CapturedStreamState->Queue.Dequeue(Chunk)) { AllBytes.Append(Chunk); } } // Handle failure if (!bSuccess || !Response.IsValid() || !EHttpResponseCodes::IsOk(Response->GetResponseCode())) { if (TSharedPtr<TPromise<TSharedPtr<FJsonObject>>>* PromisePtr = StrongThis->PendingRequests.Find(CapturedId)) { (*PromisePtr)->SetValue(nullptr); StrongThis->PendingRequests.Remove(CapturedId); } return; } // Capture session ID from the first successful response if (StrongThis->StreamableSessionId.IsEmpty()) { FString SessionId = Response->GetHeader(TEXT("Mcp-Session-Id")); if (SessionId.IsEmpty()) { SessionId = Response->GetHeader(TEXT("mcp-session-id")); } if (!SessionId.IsEmpty()) { StrongThis->StreamableSessionId = SessionId; } } const FString ContentType = Response->GetHeader(TEXT("Content-Type")); TSharedPtr<FJsonObject> ParsedResponse; if (ContentType.Contains(TEXT("application/json"))) { if (AllBytes.Num() > 0) { AllBytes.Add(0); // null-terminate for UTF8_TO_TCHAR const FString JsonStr = UTF8_TO_TCHAR(reinterpret_cast<const ANSICHAR*>(AllBytes.GetData())); TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(JsonStr); FJsonSerializer::Deserialize(Reader, ParsedResponse); } } else { // text/event-stream — parse SSE events inline to find our response if (AllBytes.Num() > 0) { AllBytes.Add(0); FString Buffer = UTF8_TO_TCHAR(reinterpret_cast<const ANSICHAR*>(AllBytes.GetData())); while (true) { const int32 LFIdx = Buffer.Find(TEXT("\n\n"), ESearchCase::CaseSensitive); const int32 CRLFIdx = Buffer.Find(TEXT("\r\n\r\n"), ESearchCase::CaseSensitive); int32 DelimIdx = INDEX_NONE; int32 DelimLength = 0; if (LFIdx != INDEX_NONE && (CRLFIdx == INDEX_NONE || LFIdx <= CRLFIdx)) { DelimIdx = LFIdx; DelimLength = 2; } else if (CRLFIdx != INDEX_NONE) { DelimIdx = CRLFIdx; DelimLength = 4; } if (DelimIdx == INDEX_NONE) { break; } const FString EventBlock = Buffer.Left(DelimIdx); Buffer = Buffer.Mid(DelimIdx + DelimLength); FString EventType = TEXT("message"); FString EventData; TArray<FString> Lines; EventBlock.ParseIntoArrayLines(Lines, /*bCullEmpty=*/false); for (const FString& Line : Lines) { if (Line.StartsWith(TEXT("event:"), ESearchCase::CaseSensitive)) { EventType = Line.Mid(6).TrimStartAndEnd(); } else if (Line.StartsWith(TEXT("data:"), ESearchCase::CaseSensitive)) { EventData = Line.Mid(5).TrimStartAndEnd(); } } if (EventType == TEXT("message") && !EventData.IsEmpty()) { TSharedPtr<FJsonObject> EventJson; TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(EventData); if (FJsonSerializer::Deserialize(Reader, EventJson) && EventJson.IsValid()) { int32 EventId = -1; double IdDouble = -1.0; if (EventJson->TryGetNumberField(TEXT("id"), IdDouble)) { EventId = static_cast<int32>(IdDouble); } else { FString IdStr; if (EventJson->TryGetStringField(TEXT("id"), IdStr)) { EventId = FCString::Atoi(*IdStr); } } if (EventId == CapturedId) { ParsedResponse = EventJson; break; } } } } } } if (TSharedPtr<TPromise<TSharedPtr<FJsonObject>>>* PromisePtr = StrongThis->PendingRequests.Find(CapturedId)) { (*PromisePtr)->SetValue(ParsedResponse); StrongThis->PendingRequests.Remove(CapturedId); } })
1247 Вызывает HttpRequest->ProcessRequest()
1248 Возвращает Future
```

<a id="sym-334368"></a>

## UE::ToolsetRegistry::FMCPClientToolset::SendStreamableHTTPRequest::__anonebe7808b0a02

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 1083 · function

```
UE::ToolsetRegistry::FMCPClientToolset::SendStreamableHTTPRequest::__anonebe7808b0a02(void* Ptr, int64& InOutLength)
```

Лямбда AST · строки 1083–1090

```
1082 Захват лямбды — [CapturedStreamState]
1084 Если (CapturedStreamState.IsValid() && InOutLength > 0)
1086   Объявляет — TArray<uint8> Chunk;
1087   Вызывает Chunk.Append(static_cast<const uint8*>(Ptr), static_cast<int32>(InOutLength))
1088   Вызывает CapturedStreamState->Queue.Enqueue(MoveTemp(Chunk))
```

<a id="sym-334369"></a>

## UE::ToolsetRegistry::FMCPClientToolset::SendStreamableHTTPRequest::__anonebe7808b0b02

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 1097 · function

```
UE::ToolsetRegistry::FMCPClientToolset::SendStreamableHTTPRequest::__anonebe7808b0b02(FHttpRequestPtr , FHttpResponsePtr Response, bool bSuccess)
```

Лямбда AST · строки 1097–1245

```
1095 Захват лямбды — [WeakThis = AsWeak(), CapturedStreamState, CapturedId]
1098 Объявляет — TSharedPtr<FMCPClientToolset> StrongThis = WeakThis.Pin();
1099 Если (!StrongThis.IsValid())
1101   Завершает вызов без значения
1105 Объявляет — TArray<uint8> AllBytes;
1106 Если (CapturedStreamState.IsValid())
1108   Объявляет — TArray<uint8> Chunk;
1109   Цикл с условием — while (CapturedStreamState->Queue.Dequeue(Chunk))
1111     Вызывает AllBytes.Append(Chunk)
1116 Если (!bSuccess || !Response.IsValid() || !EHttpResponseCodes::IsOk(Response->GetResponseCode()))
1118   Если (TSharedPtr<TPromise<TSharedPtr<FJsonObject>>>* PromisePtr = StrongThis->PendingRequests.Find(CapturedId))
1121     Вызывает (*PromisePtr)->SetValue(nullptr)
1122     Вызывает StrongThis->PendingRequests.Remove(CapturedId)
1124   Завершает вызов без значения
1128 Если (StrongThis->StreamableSessionId.IsEmpty())
1130   Объявляет — FString SessionId = Response->GetHeader(TEXT("Mcp-Session-Id"));
1131   Если (SessionId.IsEmpty())
1133     Записывает в SessionId значение Response->GetHeader(TEXT("mcp-session-id"))
1135   Если (!SessionId.IsEmpty())
1137     Записывает в StrongThis->StreamableSessionId значение SessionId
1141 Объявляет — const FString ContentType = Response->GetHeader(TEXT("Content-Type"));
1142 Объявляет — TSharedPtr<FJsonObject> ParsedResponse;
1144 Если (ContentType.Contains(TEXT("application/json")))
1146   Если (AllBytes.Num() > 0)
1148     Вызывает AllBytes.Add(0)
1149     Объявляет — const FString JsonStr = UTF8_TO_TCHAR(reinterpret_cast<const ANSICHAR*>(AllBytes.GetData()));
1150     Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(JsonStr);
1151     Вызывает FJsonSerializer::Deserialize(Reader, ParsedResponse)
1154 Иначе
1157   Если (AllBytes.Num() > 0)
1159     Вызывает AllBytes.Add(0)
1160     Объявляет — FString Buffer = UTF8_TO_TCHAR(reinterpret_cast<const ANSICHAR*>(AllBytes.GetData()));
1162     Цикл с условием — while (true)
1164       Объявляет — const int32 LFIdx = Buffer.Find(TEXT("\n\n"), ESearchCase::CaseSensitive);
1165       Объявляет — const int32 CRLFIdx = Buffer.Find(TEXT("\r\n\r\n"), ESearchCase::CaseSensitive);
1167       Объявляет — int32 DelimIdx = INDEX_NONE;
1168       Объявляет — int32 DelimLength = 0;
1170       Если (LFIdx != INDEX_NONE && (CRLFIdx == INDEX_NONE || LFIdx <= CRLFIdx))
1172         Записывает в DelimIdx значение LFIdx
1173         Записывает в DelimLength значение 2
1175       Иначе
1175         Если (CRLFIdx != INDEX_NONE)
1177           Записывает в DelimIdx значение CRLFIdx
1178           Записывает в DelimLength значение 4
1181       Если (DelimIdx == INDEX_NONE)
1183         Выходит из ближайшего цикла или switch — break;
1186       Объявляет — const FString EventBlock = Buffer.Left(DelimIdx);
1187       Записывает в Buffer значение Buffer.Mid(DelimIdx + DelimLength)
1189       Объявляет — FString EventType = TEXT("message");
1190       Объявляет — FString EventData;
1192       Объявляет — TArray<FString> Lines;
1193       Вызывает EventBlock.ParseIntoArrayLines(Lines, /*bCullEmpty=*/false)
1195       Перебор — for (const FString& Line : Lines)
1197         Если (Line.StartsWith(TEXT("event:"), ESearchCase::CaseSensitive))
1199           Записывает в EventType значение Line.Mid(6).TrimStartAndEnd()
1201         Иначе
1201           Если (Line.StartsWith(TEXT("data:"), ESearchCase::CaseSensitive))
1203             Записывает в EventData значение Line.Mid(5).TrimStartAndEnd()
1207       Если (EventType == TEXT("message") && !EventData.IsEmpty())
1209         Объявляет — TSharedPtr<FJsonObject> EventJson;
1210         Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(EventData);
1211         Если (FJsonSerializer::Deserialize(Reader, EventJson) && EventJson.IsValid())
1213           Объявляет — int32 EventId = -1;
1214           Объявляет — double IdDouble = -1.0;
1215           Если (EventJson->TryGetNumberField(TEXT("id"), IdDouble))
1217             Записывает в EventId значение static_cast<int32>(IdDouble)
1219           Иначе
1221             Объявляет — FString IdStr;
1222             Если (EventJson->TryGetStringField(TEXT("id"), IdStr))
1224               Записывает в EventId значение FCString::Atoi(*IdStr)
1228           Если (EventId == CapturedId)
1230             Записывает в ParsedResponse значение EventJson
1231             Выходит из ближайшего цикла или switch — break;
1239 Если (TSharedPtr<TPromise<TSharedPtr<FJsonObject>>>* PromisePtr = StrongThis->PendingRequests.Find(CapturedId))
1242   Вызывает (*PromisePtr)->SetValue(ParsedResponse)
1243   Вызывает StrongThis->PendingRequests.Remove(CapturedId)
```

<a id="sym-334370"></a>

## UE::ToolsetRegistry::FMCPClientToolset::StartOAuthFlow

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 1255 · function

```
void UE::ToolsetRegistry::FMCPClientToolset::StartOAuthFlow()
```

AST · строки 1255–1292

```
1257 Записывает в OAuthState значение EOAuthState::Discovering
1261 Объявляет — FString Origin = Config.ServerUrl;
1263 Объявляет — const int32 SchemeEnd = Origin.Find(TEXT("://"), ESearchCase::CaseSensitive);
1264 Если (SchemeEnd != INDEX_NONE)
1266   Объявляет — const int32 PathStart = Origin.Find(TEXT("/"), ESearchCase::CaseSensitive, ESearchDir::FromStart, SchemeEnd + 3);
1268   Если (PathStart != INDEX_NONE)
1270     Записывает в Origin значение Origin.Left(PathStart)
1274 Объявляет — const FString DiscoveryUrl = Origin + TEXT("/.well-known/oauth-authorization-server");
1275 Вызывает UE_LOGF(LogMCPClientToolset, Log, "MCPClientToolset '%ls': starting OAuth 2.0 discovery at %ls", *Config.Name, *DiscoveryUrl)
1279 Объявляет — TSharedPtr<IHttpRequest, ESPMode::ThreadSafe> Request = FHttpModule::Get().CreateRequest();
1280 Вызывает Request->SetURL(DiscoveryUrl)
1281 Вызывает Request->SetVerb(TEXT("GET"))
1283 Вызывает Request->OnProcessRequestComplete().BindLambda( [WeakThis = AsWeak()](FHttpRequestPtr Req, FHttpResponsePtr Response, bool bSuccess) { if (TSharedPtr<FMCPClientToolset> StrongThis = WeakThis.Pin()) { StrongThis->OnOAuthDiscoveryComplete(Req, Response, bSuccess); } })
1291 Вызывает Request->ProcessRequest()
```

<a id="sym-334371"></a>

## UE::ToolsetRegistry::FMCPClientToolset::StartOAuthFlow::__anonebe7808b0c02

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 1285 · function

```
UE::ToolsetRegistry::FMCPClientToolset::StartOAuthFlow::__anonebe7808b0c02(FHttpRequestPtr Req, FHttpResponsePtr Response, bool bSuccess)
```

Лямбда AST · строки 1285–1290

```
1284 Захват лямбды — [WeakThis = AsWeak()]
1286 Если (TSharedPtr<FMCPClientToolset> StrongThis = WeakThis.Pin())
1288   Вызывает StrongThis->OnOAuthDiscoveryComplete(Req, Response, bSuccess)
```

<a id="sym-334372"></a>

## UE::ToolsetRegistry::FMCPClientToolset::OnOAuthDiscoveryComplete

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 1294 · function

```
void UE::ToolsetRegistry::FMCPClientToolset::OnOAuthDiscoveryComplete(FHttpRequestPtr,FHttpResponsePtr Response,bool bSuccess)
```

AST · строки 1294–1370

```
1297 Если (!bSuccess || !Response.IsValid() || !EHttpResponseCodes::IsOk(Response->GetResponseCode()))
1299   Вызывает FailOAuth(FString::Printf(TEXT("OAuth discovery request failed for '%s'"), *Config.Name))
1300   Завершает вызов без значения
1303 Объявляет — TSharedPtr<FJsonObject> Json;
1304 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Response->GetContentAsString());
1305 Если (!FJsonSerializer::Deserialize(Reader, Json) || !Json.IsValid())
1307   Вызывает FailOAuth(FString::Printf(TEXT("OAuth discovery JSON parse failed for '%s'"), *Config.Name))
1308   Завершает вызов без значения
1311 Если (!Json->TryGetStringField(TEXT("authorization_endpoint"), OAuthAuthEndpoint) || !Json->TryGetStringField(TEXT("token_endpoint"), OAuthTokenEndpoint))
1314   Вызывает FailOAuth(FString::Printf(TEXT("OAuth discovery missing endpoints for '%s'"), *Config.Name))
1315   Завершает вызов без значения
1319 Вызывает Json->TryGetStringField(TEXT("registration_endpoint"), OAuthRegistrationEndpoint)
1322 Вызывает LoadTokensFromConfig()
1325 Если (!AccessToken.IsEmpty())
1327   Вызывает UE_LOGF(LogMCPClientToolset, Log, "MCPClientToolset '%ls': using cached OAuth access token", *Config.Name)
1329   Записывает в OAuthState значение EOAuthState::Complete
1330   Если (Config.bStreamableHTTP)
1331     Вызывает StartStreamableHTTPHandshake()
1332   Иначе
1333     Вызывает StartSSEConnection()
1334   Завершает вызов без значения
1338 Если (!RefreshToken.IsEmpty())
1340   Вызывает TryRefreshToken()
1341   Завершает вызов без значения
1345 Вызывает AllocateOAuthPort()
1346 Если (OAuthLocalPort == 0)
1348   Вызывает FailOAuth(TEXT("No available local port for OAuth callback listener"))
1349   Завершает вызов без значения
1354 Если (Config.OAuthClientId.IsEmpty())
1356   Если (!OAuthRegistrationEndpoint.IsEmpty())
1358     Вызывает RegisterOAuthClient()
1360   Иначе
1362     Вызывает FailOAuth(FString::Printf( TEXT("OAuth client ID not set and server '%s' does not advertise a registration endpoint"), *Config.Name))
1366   Завершает вызов без значения
1369 Вызывает LaunchOAuthBrowser()
```

<a id="sym-334373"></a>

## UE::ToolsetRegistry::FMCPClientToolset::RegisterOAuthClient

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 1372 · function

```
void UE::ToolsetRegistry::FMCPClientToolset::RegisterOAuthClient()
```

AST · строки 1372–1415

```
1374 Объявляет — const FString RedirectUri = FString::Printf(TEXT("http://localhost:%d/callback"), OAuthLocalPort);
1376 Объявляет — TSharedPtr<FJsonObject> RegBody = MakeShared<FJsonObject>();
1377 Вызывает RegBody->SetStringField(TEXT("client_name"), TEXT("UE-ToolsetRegistry"))
1378 Вызывает RegBody->SetStringField(TEXT("token_endpoint_auth_method"), TEXT("none"))
1380 Объявляет — TArray<TSharedPtr<FJsonValue>> RedirectUris;
1381 Вызывает RedirectUris.Add(MakeShared<FJsonValueString>(RedirectUri))
1382 Вызывает RegBody->SetArrayField(TEXT("redirect_uris"), RedirectUris)
1384 Объявляет — TArray<TSharedPtr<FJsonValue>> GrantTypes;
1385 Вызывает GrantTypes.Add(MakeShared<FJsonValueString>(TEXT("authorization_code")))
1386 Вызывает RegBody->SetArrayField(TEXT("grant_types"), GrantTypes)
1388 Объявляет — TArray<TSharedPtr<FJsonValue>> ResponseTypes;
1389 Вызывает ResponseTypes.Add(MakeShared<FJsonValueString>(TEXT("code")))
1390 Вызывает RegBody->SetArrayField(TEXT("response_types"), ResponseTypes)
1392 Объявляет — FString RegBodyStr;
1393 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&RegBodyStr);
1394 Вызывает FJsonSerializer::Serialize(RegBody.ToSharedRef(), Writer)
1396 Вызывает UE_LOGF(LogMCPClientToolset, Log, "MCPClientToolset '%ls': registering OAuth client at %ls", *Config.Name, *OAuthRegistrationEndpoint)
1400 Объявляет — TSharedPtr<IHttpRequest, ESPMode::ThreadSafe> Request = FHttpModule::Get().CreateRequest();
1401 Вызывает Request->SetURL(OAuthRegistrationEndpoint)
1402 Вызывает Request->SetVerb(TEXT("POST"))
1403 Вызывает Request->SetHeader(TEXT("Content-Type"), TEXT("application/json"))
1404 Вызывает Request->SetContentAsString(RegBodyStr)
1406 Вызывает Request->OnProcessRequestComplete().BindLambda( [WeakThis = AsWeak()](FHttpRequestPtr Req, FHttpResponsePtr Response, bool bSuccess) { if (TSharedPtr<FMCPClientToolset> StrongThis = WeakThis.Pin()) { StrongThis->OnOAuthClientRegistered(Req, Response, bSuccess); } })
1414 Вызывает Request->ProcessRequest()
```

<a id="sym-334374"></a>

## UE::ToolsetRegistry::FMCPClientToolset::RegisterOAuthClient::__anonebe7808b0d02

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 1408 · function

```
UE::ToolsetRegistry::FMCPClientToolset::RegisterOAuthClient::__anonebe7808b0d02(FHttpRequestPtr Req, FHttpResponsePtr Response, bool bSuccess)
```

Лямбда AST · строки 1408–1413

```
1407 Захват лямбды — [WeakThis = AsWeak()]
1409 Если (TSharedPtr<FMCPClientToolset> StrongThis = WeakThis.Pin())
1411   Вызывает StrongThis->OnOAuthClientRegistered(Req, Response, bSuccess)
```

<a id="sym-334375"></a>

## UE::ToolsetRegistry::FMCPClientToolset::OnOAuthClientRegistered

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 1417 · function

```
void UE::ToolsetRegistry::FMCPClientToolset::OnOAuthClientRegistered(FHttpRequestPtr,FHttpResponsePtr Response,bool bSuccess)
```

AST · строки 1417–1450

```
1420 Если (!bSuccess || !Response.IsValid() || !EHttpResponseCodes::IsOk(Response->GetResponseCode()))
1422   Вызывает FailOAuth(FString::Printf(TEXT("OAuth dynamic client registration failed for '%s'"), *Config.Name))
1423   Завершает вызов без значения
1426 Объявляет — TSharedPtr<FJsonObject> Json;
1427 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Response->GetContentAsString());
1428 Если (!FJsonSerializer::Deserialize(Reader, Json) || !Json.IsValid())
1430   Вызывает FailOAuth(FString::Printf(TEXT("OAuth registration response parse failed for '%s'"), *Config.Name))
1431   Завершает вызов без значения
1434 Объявляет — FString NewClientId;
1435 Если (!Json->TryGetStringField(TEXT("client_id"), NewClientId) || NewClientId.IsEmpty())
1437   Вызывает FailOAuth(FString::Printf(TEXT("OAuth registration response missing client_id for '%s'"), *Config.Name))
1438   Завершает вызов без значения
1441 Записывает в Config.OAuthClientId значение NewClientId
1442 Вызывает UE_LOGF(LogMCPClientToolset, Log, "MCPClientToolset '%ls': dynamic client registration succeeded (client_id=%ls)", *Config.Name, *Config.OAuthClientId)
1447 Вызывает SaveTokensToConfig()
1449 Вызывает LaunchOAuthBrowser()
```

<a id="sym-334376"></a>

## UE::ToolsetRegistry::FMCPClientToolset::LaunchOAuthBrowser

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 1452 · function

```
void UE::ToolsetRegistry::FMCPClientToolset::LaunchOAuthBrowser()
```

AST · строки 1452–1527

```
1455 Объявляет — static const TCHAR Charset[] = TEXT("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~");
1457 Объявляет — constexpr int32 CharsetLen = UE_ARRAY_COUNT(Charset) - 1;
1459 Вызывает OAuthCodeVerifier.Reset()
1460 Вызывает OAuthCodeVerifier.Reserve(43)
1461 Цикл — for (int32 i = 0; i < 43; ++i)
1463   Обновляет OAuthCodeVerifier операцией += с Charset[FMath::RandRange(0, CharsetLen - 1)]
1467 Объявляет — uint8 HashBytes[32];
1469 Объявляет — FTCHARToUTF8 Utf8(*OAuthCodeVerifier);
1470 Вызывает ComputeSHA256(reinterpret_cast<const uint8*>(Utf8.Get()), static_cast<uint32>(Utf8.Length()), HashBytes)
1474 Объявляет — FString CodeChallenge;
1476 Объявляет — TArray<uint8> HashArray(HashBytes, 32);
1477 Записывает в CodeChallenge значение FBase64::Encode(HashArray, EBase64Mode::UrlSafe)
1478 Цикл с условием — while (CodeChallenge.EndsWith(TEXT("=")))
1480   Вызывает CodeChallenge.LeftChopInline(1)
1485 Записывает в OAuthCSRFState значение FGuid::NewGuid().ToString(EGuidFormats::Digits).Left(16).ToLower()
1489 Записывает в OAuthRouteHandle значение OAuthRouter->BindRoute( FHttpPath(TEXT("/callback")), EHttpServerRequestVerbs::VERB_GET, FHttpRequestHandler::CreateLambda( [WeakThis = AsWeak()](const FHttpServerRequest& Request, const FHttpResultCallback& OnComplete) -> bool { if (TSharedPtr<FMCPClientToolset> StrongThis = WeakThis.Pin()) { return StrongThis->HandleOAuthCallback(Request, OnComplete); } return false; }))
1502 Вызывает FHttpServerModule::Get().StartAllListeners()
1503 Записывает в OAuthState значение EOAuthState::WaitingForCode
1506 Объявляет — const FString RedirectUri = FString::Printf(TEXT("http://localhost:%d/callback"), OAuthLocalPort);
1507 Объявляет — const FString AuthUrl = FString::Printf( TEXT("%s?response_type=code&client_id=%s&redirect_uri=%s&scope=%s&state=%s&code_challenge=%s&code_challenge_method=S256"), *OAuthAuthEndpoint, *FPlatformHttp::UrlEncode(Config.OAuthClientId), *FPlatformHttp::UrlEncode(RedirectUri), *FPlatformHttp::UrlEncode(Config.OAuthScope), *OAuthCSRFState, *CodeChallenge);
1517 Вызывает FPlatformProcess::LaunchURL(*AuthUrl, nullptr, nullptr)
1519 Вызывает UE_LOGF(LogMCPClientToolset, Log, "MCPClientToolset '%ls': browser opened — waiting for user authorization at http://localhost:%d/callback", *Config.Name, OAuthLocalPort)
1524 Записывает в OAuthTimeoutHandle значение FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateSP(AsShared(), &FMCPClientToolset::OnOAuthTimeout), 300.0f)
```

<a id="sym-334377"></a>

## UE::ToolsetRegistry::FMCPClientToolset::LaunchOAuthBrowser::__anonebe7808b0e02

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 1494 · function

```
bool UE::ToolsetRegistry::FMCPClientToolset::LaunchOAuthBrowser::__anonebe7808b0e02(const FHttpServerRequest& Request, const FHttpResultCallback& OnComplete)
```

Лямбда AST · строки 1494–1500

```
1493 Захват лямбды — [WeakThis = AsWeak()]
1495 Если (TSharedPtr<FMCPClientToolset> StrongThis = WeakThis.Pin())
1497   Возвращает StrongThis->HandleOAuthCallback(Request, OnComplete)
1499 Возвращает false
```

<a id="sym-334378"></a>

## UE::ToolsetRegistry::FMCPClientToolset::HandleOAuthCallback

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 1529 · function

```
bool UE::ToolsetRegistry::FMCPClientToolset::HandleOAuthCallback(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 1529–1578

```
1533 Объявляет — const FString* CodePtr = Request.QueryParams.Find(TEXT("code"));
1534 Объявляет — const FString* StatePtr = Request.QueryParams.Find(TEXT("state"));
1536 Если (!CodePtr || CodePtr->IsEmpty() || !StatePtr || StatePtr->IsEmpty())
1538   Объявляет — TUniquePtr<FHttpServerResponse> ErrorResp = FHttpServerResponse::Create(FString(TEXT("Missing code or state parameter")), TEXT("text/plain"));
1540   Записывает в ErrorResp->Code значение EHttpServerResponseCodes::BadRequest
1541   Вызывает OnComplete(MoveTemp(ErrorResp))
1542   Вызывает FailOAuth(FString::Printf(TEXT("OAuth callback missing parameters for '%s'"), *Config.Name))
1543   Возвращает true
1546 Если (*StatePtr != OAuthCSRFState)
1548   Объявляет — TUniquePtr<FHttpServerResponse> ErrorResp = FHttpServerResponse::Create(FString(TEXT("OAuth state mismatch")), TEXT("text/plain"));
1550   Записывает в ErrorResp->Code значение EHttpServerResponseCodes::BadRequest
1551   Вызывает OnComplete(MoveTemp(ErrorResp))
1552   Вызывает FailOAuth(FString::Printf(TEXT("OAuth state mismatch for '%s'"), *Config.Name))
1553   Возвращает true
1557 Объявляет — TUniquePtr<FHttpServerResponse> SuccessResp = FHttpServerResponse::Create( FString(TEXT("<html><body><h1>Authorization complete</h1><p>You may close this tab.</p></body></html>")), TEXT("text/html"));
1560 Вызывает OnComplete(MoveTemp(SuccessResp))
1564 Если (OAuthRouter.IsValid())
1566   Если (OAuthRouteHandle.IsValid())
1568     Вызывает OAuthRouter->UnbindRoute(OAuthRouteHandle)
1570   Вызывает OAuthRouter.Reset()
1572 Вызывает FTSTicker::GetCoreTicker().RemoveTicker(OAuthTimeoutHandle)
1575 Объявляет — const FString Code = *CodePtr;
1576 Вызывает ExchangeOAuthCode(Code)
1577 Возвращает true
```

<a id="sym-334379"></a>

## UE::ToolsetRegistry::FMCPClientToolset::ExchangeOAuthCode

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 1580 · function

```
void UE::ToolsetRegistry::FMCPClientToolset::ExchangeOAuthCode(const FString & Code)
```

AST · строки 1580–1608

```
1582 Записывает в OAuthState значение EOAuthState::Exchanging
1584 Объявляет — const FString RedirectUri = FString::Printf(TEXT("http://localhost:%d/callback"), OAuthLocalPort);
1586 Объявляет — const FString PostBody = FString::Printf( TEXT("grant_type=authorization_code&code=%s&redirect_uri=%s&client_id=%s&code_verifier=%s"), *FPlatformHttp::UrlEncode(Code), *FPlatformHttp::UrlEncode(RedirectUri), *FPlatformHttp::UrlEncode(Config.OAuthClientId), *FPlatformHttp::UrlEncode(OAuthCodeVerifier));
1593 Объявляет — TSharedPtr<IHttpRequest, ESPMode::ThreadSafe> Request = FHttpModule::Get().CreateRequest();
1594 Вызывает Request->SetURL(OAuthTokenEndpoint)
1595 Вызывает Request->SetVerb(TEXT("POST"))
1596 Вызывает Request->SetHeader(TEXT("Content-Type"), TEXT("application/x-www-form-urlencoded"))
1597 Вызывает Request->SetContentAsString(PostBody)
1599 Вызывает Request->OnProcessRequestComplete().BindLambda( [WeakThis = AsWeak()](FHttpRequestPtr Req, FHttpResponsePtr Response, bool bSuccess) { if (TSharedPtr<FMCPClientToolset> StrongThis = WeakThis.Pin()) { StrongThis->OnOAuthTokenExchangeComplete(Req, Response, bSuccess); } })
1607 Вызывает Request->ProcessRequest()
```

<a id="sym-334380"></a>

## UE::ToolsetRegistry::FMCPClientToolset::ExchangeOAuthCode::__anonebe7808b0f02

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 1601 · function

```
UE::ToolsetRegistry::FMCPClientToolset::ExchangeOAuthCode::__anonebe7808b0f02(FHttpRequestPtr Req, FHttpResponsePtr Response, bool bSuccess)
```

Лямбда AST · строки 1601–1606

```
1600 Захват лямбды — [WeakThis = AsWeak()]
1602 Если (TSharedPtr<FMCPClientToolset> StrongThis = WeakThis.Pin())
1604   Вызывает StrongThis->OnOAuthTokenExchangeComplete(Req, Response, bSuccess)
```

<a id="sym-334381"></a>

## UE::ToolsetRegistry::FMCPClientToolset::OnOAuthTokenExchangeComplete

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 1610 · function

```
void UE::ToolsetRegistry::FMCPClientToolset::OnOAuthTokenExchangeComplete(FHttpRequestPtr,FHttpResponsePtr Response,bool bSuccess)
```

AST · строки 1610–1664

```
1613 Если (!bSuccess || !Response.IsValid() || !EHttpResponseCodes::IsOk(Response->GetResponseCode()))
1615   Вызывает FailOAuth(FString::Printf(TEXT("OAuth token exchange failed for '%s'"), *Config.Name))
1616   Завершает вызов без значения
1619 Объявляет — TSharedPtr<FJsonObject> Json;
1620 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Response->GetContentAsString());
1621 Если (!FJsonSerializer::Deserialize(Reader, Json) || !Json.IsValid())
1623   Вызывает FailOAuth(FString::Printf(TEXT("OAuth token JSON parse failed for '%s'"), *Config.Name))
1624   Завершает вызов без значения
1627 Объявляет — FString NewAccessToken;
1628 Если (!Json->TryGetStringField(TEXT("access_token"), NewAccessToken) || NewAccessToken.IsEmpty())
1630   Вызывает FailOAuth(FString::Printf(TEXT("OAuth response missing access_token for '%s'"), *Config.Name))
1631   Завершает вызов без значения
1634 Записывает в AccessToken значение NewAccessToken.TrimStartAndEnd()
1635 Записывает в OAuthState значение EOAuthState::Complete
1637 Объявляет — FString NewRefreshToken;
1638 Если (Json->TryGetStringField(TEXT("refresh_token"), NewRefreshToken) && !NewRefreshToken.IsEmpty())
1640   Записывает в RefreshToken значение NewRefreshToken.TrimStartAndEnd()
1643 Объявляет — int32 ExpiresIn = 0;
1644 Если (Json->TryGetNumberField(TEXT("expires_in"), ExpiresIn) && ExpiresIn > 0)
1647   Записывает в TokenExpiresAt значение FDateTime::UtcNow() + FTimespan::FromSeconds(ExpiresIn - 60)
1650 Вызывает SaveTokensToConfig()
1652 Вызывает UE_LOGF(LogMCPClientToolset, Log, "MCPClientToolset '%ls': OAuth token obtained", *Config.Name)
1656 Если (Config.bStreamableHTTP)
1658   Вызывает StartStreamableHTTPHandshake()
1660 Иначе
1662   Вызывает StartSSEConnection()
```

<a id="sym-334382"></a>

## UE::ToolsetRegistry::FMCPClientToolset::OnOAuthTimeout

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 1666 · function

```
bool UE::ToolsetRegistry::FMCPClientToolset::OnOAuthTimeout(float)
```

AST · строки 1666–1670

```
1668 Вызывает FailOAuth(FString::Printf(TEXT("OAuth authorization timed out for '%s'"), *Config.Name))
1669 Возвращает false
```

<a id="sym-334383"></a>

## UE::ToolsetRegistry::FMCPClientToolset::AllocateOAuthPort

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 1672 · function

```
void UE::ToolsetRegistry::FMCPClientToolset::AllocateOAuthPort()
```

AST · строки 1672–1684

```
1674 Цикл — for (int32 Port = 49152; Port <= 49162; ++Port)
1676   Объявляет — TSharedPtr<IHttpRouter> Router = FHttpServerModule::Get().GetHttpRouter(Port);
1677   Если (Router.IsValid())
1679     Записывает в OAuthRouter значение Router
1680     Записывает в OAuthLocalPort значение Port
1681     Завершает вызов без значения
```

<a id="sym-334384"></a>

## UE::ToolsetRegistry::GetOAuthConfigSection

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 1690 · function

```
FString UE::ToolsetRegistry::GetOAuthConfigSection(const FString & ServerName)
```

AST · строки 1690–1701

```
1692 Объявляет — FString Sanitized = ServerName;
1693 Перебор — for (TCHAR& Ch : Sanitized)
1695   Если (!FChar::IsAlnum(Ch))
1697     Записывает в Ch значение TEXT('_')
1700 Возвращает TEXT("MCPClientToolset_OAuth_") + Sanitized
```

<a id="sym-334385"></a>

## UE::ToolsetRegistry::FMCPClientToolset::SaveTokensToConfig

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 1703 · function

```
void UE::ToolsetRegistry::FMCPClientToolset::SaveTokensToConfig()
```

AST · строки 1703–1717

```
1705 Если (!GConfig)
1707   Завершает вызов без значения
1709 Объявляет — const FString Section = GetOAuthConfigSection(Config.Name);
1712 Вызывает GConfig->SetString(*Section, TEXT("ClientId"), *Config.OAuthClientId, GEditorPerProjectIni)
1713 Вызывает GConfig->SetString(*Section, TEXT("AccessToken"), *AccessToken, GEditorPerProjectIni)
1714 Вызывает GConfig->SetString(*Section, TEXT("RefreshToken"), *RefreshToken, GEditorPerProjectIni)
1715 Вызывает GConfig->SetString(*Section, TEXT("ExpiresAt"), *TokenExpiresAt.ToString(), GEditorPerProjectIni)
1716 Вызывает GConfig->Flush(false, GEditorPerProjectIni)
```

<a id="sym-334386"></a>

## UE::ToolsetRegistry::FMCPClientToolset::LoadTokensFromConfig

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 1719 · function

```
void UE::ToolsetRegistry::FMCPClientToolset::LoadTokensFromConfig()
```

AST · строки 1719–1750

```
1721 Если (!GConfig)
1723   Завершает вызов без значения
1725 Объявляет — const FString Section = GetOAuthConfigSection(Config.Name);
1728 Если (Config.OAuthClientId.IsEmpty())
1730   Объявляет — FString CachedClientId;
1731   Вызывает GConfig->GetString(*Section, TEXT("ClientId"), CachedClientId, GEditorPerProjectIni)
1732   Записывает в Config.OAuthClientId значение CachedClientId
1735 Объявляет — FString StoredAccessToken;
1736 Вызывает GConfig->GetString(*Section, TEXT("AccessToken"), StoredAccessToken, GEditorPerProjectIni)
1737 Вызывает GConfig->GetString(*Section, TEXT("RefreshToken"), RefreshToken, GEditorPerProjectIni)
1739 Объявляет — FString ExpiresAtStr;
1740 Если (GConfig->GetString(*Section, TEXT("ExpiresAt"), ExpiresAtStr, GEditorPerProjectIni))
1742   Вызывает FDateTime::Parse(ExpiresAtStr, TokenExpiresAt)
1746 Если (!StoredAccessToken.IsEmpty() && FDateTime::UtcNow() < TokenExpiresAt)
1748   Записывает в AccessToken значение StoredAccessToken
```

<a id="sym-334387"></a>

## UE::ToolsetRegistry::FMCPClientToolset::TryRefreshToken

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 1756 · function

```
void UE::ToolsetRegistry::FMCPClientToolset::TryRefreshToken()
```

AST · строки 1756–1781

```
1758 Вызывает UE_LOGF(LogMCPClientToolset, Log, "MCPClientToolset '%ls': attempting silent OAuth token refresh", *Config.Name)
1761 Объявляет — const FString Body = FString::Printf( TEXT("grant_type=refresh_token&refresh_token=%s&client_id=%s"), *FPlatformHttp::UrlEncode(RefreshToken), *FPlatformHttp::UrlEncode(Config.OAuthClientId));
1766 Объявляет — TSharedPtr<IHttpRequest, ESPMode::ThreadSafe> Request = FHttpModule::Get().CreateRequest();
1767 Вызывает Request->SetURL(OAuthTokenEndpoint)
1768 Вызывает Request->SetVerb(TEXT("POST"))
1769 Вызывает Request->SetHeader(TEXT("Content-Type"), TEXT("application/x-www-form-urlencoded"))
1770 Вызывает Request->SetContentAsString(Body)
1772 Вызывает Request->OnProcessRequestComplete().BindLambda( [WeakThis = AsWeak()](FHttpRequestPtr Req, FHttpResponsePtr Response, bool bSuccess) { if (TSharedPtr<FMCPClientToolset> StrongThis = WeakThis.Pin()) { StrongThis->OnRefreshTokenComplete(Req, Response, bSuccess); } })
1780 Вызывает Request->ProcessRequest()
```

<a id="sym-334388"></a>

## UE::ToolsetRegistry::FMCPClientToolset::TryRefreshToken::__anonebe7808b1002

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 1774 · function

```
UE::ToolsetRegistry::FMCPClientToolset::TryRefreshToken::__anonebe7808b1002(FHttpRequestPtr Req, FHttpResponsePtr Response, bool bSuccess)
```

Лямбда AST · строки 1774–1779

```
1773 Захват лямбды — [WeakThis = AsWeak()]
1775 Если (TSharedPtr<FMCPClientToolset> StrongThis = WeakThis.Pin())
1777   Вызывает StrongThis->OnRefreshTokenComplete(Req, Response, bSuccess)
```

<a id="sym-334389"></a>

## UE::ToolsetRegistry::FMCPClientToolset::OnRefreshTokenComplete

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 1783 · function

```
void UE::ToolsetRegistry::FMCPClientToolset::OnRefreshTokenComplete(FHttpRequestPtr,FHttpResponsePtr Response,bool bSuccess)
```

AST · строки 1783–1867

```
1787 Объявляет — auto FallBackToBrowser = [this]() { RefreshToken.Reset(); SaveTokensToConfig(); AllocateOAuthPort(); if (OAuthLocalPort == 0) { FailOAuth(TEXT("No available local port for OAuth callback listener")); return; } if (Config.OAuthClientId.IsEmpty()) { if (!OAuthRegistrationEndpoint.IsEmpty()) RegisterOAuthClient(); else FailOAuth(FString::Printf( TEXT("OAuth client ID not set and server '%s' does not advertise a registration endpoint"), *Config.Name)); } else { LaunchOAuthBrowser(); } };
1813 Если (!bSuccess || !Response.IsValid() || !EHttpResponseCodes::IsOk(Response->GetResponseCode()))
1815   Вызывает UE_LOGF(LogMCPClientToolset, Log, "MCPClientToolset '%ls': token refresh failed (HTTP %d), falling back to browser login", *Config.Name, Response.IsValid() ? Response->GetResponseCode() : 0)
1818   Вызывает FallBackToBrowser()
1819   Завершает вызов без значения
1822 Объявляет — TSharedPtr<FJsonObject> Json;
1823 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Response->GetContentAsString());
1824 Если (!FJsonSerializer::Deserialize(Reader, Json) || !Json.IsValid())
1826   Вызывает UE_LOGF(LogMCPClientToolset, Log, "MCPClientToolset '%ls': token refresh response parse failed, falling back to browser login", *Config.Name)
1829   Вызывает FallBackToBrowser()
1830   Завершает вызов без значения
1833 Объявляет — FString NewAccessToken;
1834 Если (!Json->TryGetStringField(TEXT("access_token"), NewAccessToken) || NewAccessToken.IsEmpty())
1836   Вызывает UE_LOGF(LogMCPClientToolset, Log, "MCPClientToolset '%ls': token refresh response missing access_token, falling back to browser login", *Config.Name)
1839   Вызывает FallBackToBrowser()
1840   Завершает вызов без значения
1843 Записывает в AccessToken значение NewAccessToken.TrimStartAndEnd()
1844 Записывает в OAuthState значение EOAuthState::Complete
1846 Объявляет — FString NewRefreshToken;
1847 Если (Json->TryGetStringField(TEXT("refresh_token"), NewRefreshToken) && !NewRefreshToken.IsEmpty())
1849   Записывает в RefreshToken значение NewRefreshToken.TrimStartAndEnd()
1852 Объявляет — int32 ExpiresIn = 0;
1853 Если (Json->TryGetNumberField(TEXT("expires_in"), ExpiresIn) && ExpiresIn > 0)
1855   Записывает в TokenExpiresAt значение FDateTime::UtcNow() + FTimespan::FromSeconds(ExpiresIn - 60)
1858 Вызывает SaveTokensToConfig()
1860 Вызывает UE_LOGF(LogMCPClientToolset, Log, "MCPClientToolset '%ls': OAuth token refreshed silently", *Config.Name)
1863 Если (Config.bStreamableHTTP)
1864   Вызывает StartStreamableHTTPHandshake()
1865 Иначе
1866   Вызывает StartSSEConnection()
```

<a id="sym-334390"></a>

## UE::ToolsetRegistry::FMCPClientToolset::OnRefreshTokenComplete::__anonebe7808b1102

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 1788 · function

```
UE::ToolsetRegistry::FMCPClientToolset::OnRefreshTokenComplete::__anonebe7808b1102()
```

Лямбда AST · строки 1788–1811

```
1787 Захват лямбды — [this]
1789 Вызывает RefreshToken.Reset()
1790 Вызывает SaveTokensToConfig()
1792 Вызывает AllocateOAuthPort()
1793 Если (OAuthLocalPort == 0)
1795   Вызывает FailOAuth(TEXT("No available local port for OAuth callback listener"))
1796   Завершает вызов без значения
1798 Если (Config.OAuthClientId.IsEmpty())
1800   Если (!OAuthRegistrationEndpoint.IsEmpty())
1801     Вызывает RegisterOAuthClient()
1802   Иначе
1803     Вызывает FailOAuth(FString::Printf( TEXT("OAuth client ID not set and server '%s' does not advertise a registration endpoint"), *Config.Name))
1807 Иначе
1809   Вызывает LaunchOAuthBrowser()
```

<a id="sym-334391"></a>

## UE::ToolsetRegistry::FMCPClientToolset::FailOAuth

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolset.cpp, строка 1869 · function

```
void UE::ToolsetRegistry::FMCPClientToolset::FailOAuth(const FString & Reason)
```

AST · строки 1869–1893

```
1871 Вызывает UE_LOGF(LogMCPClientToolset, Warning, "MCPClientToolset: OAuth failed — %ls", *Reason)
1874 Вызывает FTSTicker::GetCoreTicker().RemoveTicker(OAuthTimeoutHandle)
1876 Если (OAuthRouter.IsValid())
1878   Если (OAuthRouteHandle.IsValid())
1880     Вызывает OAuthRouter->UnbindRoute(OAuthRouteHandle)
1882   Вызывает OAuthRouter.Reset()
1885 Записывает в OAuthState значение EOAuthState::Idle
1887 Если (CreatePromise.IsValid())
1889   Вызывает CreatePromise->SetValue(MakeError(Reason))
1890   Вызывает CreatePromise.Reset()
1892 Вызывает Self.Reset()
```

<a id="sym-334392"></a>

## UMCPClientToolsetSubsystem::Initialize

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolsetSubsystem.cpp, строка 11 · function

```
void UMCPClientToolsetSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 11–76

```
13 Вызывает Super::Initialize(Collection)
16 Вызывает Collection.InitializeDependency<UToolsetRegistrySubsystem>()
18 Объявляет — const UMCPToolsetSettings* Settings = GetDefault<UMCPToolsetSettings>();
19 Если (!Settings)
21   Завершает вызов без значения
24 Перебор — for (const FMCPServerConfig& ServerConfig : Settings->MCPServers)
26   Если (!ServerConfig.bEnabled || ServerConfig.Name.IsEmpty() || ServerConfig.ServerUrl.IsEmpty())
28     Переходит к следующей итерации — continue;
31   Объявляет — UE::ToolsetRegistry::FMCPClientToolset::FConfig MCPConfig;
32   Записывает в MCPConfig.Name значение ServerConfig.Name
33   Записывает в MCPConfig.Description значение ServerConfig.Description
34   Записывает в MCPConfig.ServerUrl значение ServerConfig.ServerUrl
35   Записывает в MCPConfig.ApiKey значение ServerConfig.ApiKey
36   Записывает в MCPConfig.bStreamableHTTP значение (ServerConfig.Transport == EMCPTransport::StreamableHTTP)
37   Записывает в MCPConfig.bOAuth значение (ServerConfig.Auth == EMCPAuth::OAuth2)
38   Записывает в MCPConfig.OAuthClientId значение ServerConfig.OAuthClientId
39   Записывает в MCPConfig.OAuthScope значение ServerConfig.OAuthScope
41   Объявляет — TWeakObjectPtr<UMCPClientToolsetSubsystem> WeakThis(this);
43   Вызывает UE::ToolsetRegistry::FMCPClientToolset::Create(MCPConfig) .Next([WeakThis](TValueOrError<TSharedPtr<UE::ToolsetRegistry::FMCPClientToolset>, FString> Result) { UMCPClientToolsetSubsystem* StrongThis = WeakThis.Get(); if (!StrongThis) { return; } if (Result.HasError()) { UE_LOGF(LogMCPClientToolset, Warning, "MCPClientToolset: failed to connect — %ls", *Result.GetError()); return; } TSharedPtr<UE::ToolsetRegistry::FMCPClientToolset> Toolset = Result.GetValue(); auto RegistryResult = UToolsetRegistrySubsystem::Get(); if (RegistryResult.HasError()) { UE_LOGF(LogMCPClientToolset, Warning, "MCPClientToolset: could not register '%ls' — %ls", *Toolset->GetToolsetName(), *RegistryResult.GetError()); return; } StrongThis->Toolsets.Add(Toolset); RegistryResult.GetValue()->ToolsetRegistry.RegisterToolset(Toolset); UE_LOGF(LogMCPClientToolset, Log, "MCPClientToolset: registered '%ls'", *Toolset->GetToolsetName()); })
```

<a id="sym-334393"></a>

## UMCPClientToolsetSubsystem::Initialize::__anon6a2afd1a0102

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolsetSubsystem.cpp, строка 45 · function

```
UMCPClientToolsetSubsystem::Initialize::__anon6a2afd1a0102(TValueOrError<TSharedPtr<UE::ToolsetRegistry::FMCPClientToolset>, FString> Result)
```

Лямбда AST · строки 45–74

```
44 Захват лямбды — [WeakThis]
46 Объявляет — UMCPClientToolsetSubsystem* StrongThis = WeakThis.Get();
47 Если (!StrongThis)
49   Завершает вызов без значения
52 Если (Result.HasError())
54   Вызывает UE_LOGF(LogMCPClientToolset, Warning, "MCPClientToolset: failed to connect — %ls", *Result.GetError())
56   Завершает вызов без значения
59 Объявляет — TSharedPtr<UE::ToolsetRegistry::FMCPClientToolset> Toolset = Result.GetValue();
61 Объявляет — auto RegistryResult = UToolsetRegistrySubsystem::Get();
62 Если (RegistryResult.HasError())
64   Вызывает UE_LOGF(LogMCPClientToolset, Warning, "MCPClientToolset: could not register '%ls' — %ls", *Toolset->GetToolsetName(), *RegistryResult.GetError())
67   Завершает вызов без значения
70 Вызывает StrongThis->Toolsets.Add(Toolset)
71 Вызывает RegistryResult.GetValue()->ToolsetRegistry.RegisterToolset(Toolset)
72 Вызывает UE_LOGF(LogMCPClientToolset, Log, "MCPClientToolset: registered '%ls'", *Toolset->GetToolsetName())
```

<a id="sym-334394"></a>

## UMCPClientToolsetSubsystem::Deinitialize

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPClientToolsetSubsystem.cpp, строка 78 · function

```
void UMCPClientToolsetSubsystem::Deinitialize()
```

AST · строки 78–94

```
80 Объявляет — auto RegistryResult = UToolsetRegistrySubsystem::Get();
81 Если (RegistryResult.HasValue())
83   Перебор — for (TSharedPtr<UE::ToolsetRegistry::FMCPClientToolset>& Toolset : Toolsets)
85     Если (Toolset.IsValid())
87       Вызывает RegistryResult.GetValue()->ToolsetRegistry.UnregisterToolset(Toolset)
91 Вызывает Toolsets.Empty()
93 Вызывает Super::Deinitialize()
```

<a id="sym-334395"></a>

## UMCPToolsetSettings::UMCPToolsetSettings

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/MCPToolsetSettings.cpp, строка 5 · function

```
UMCPToolsetSettings::UMCPToolsetSettings()
```

AST · строки 5–9

```
7 Записывает в CategoryName значение TEXT("Plugins")
8 Записывает в SectionName значение TEXT("MCP Toolset Servers")
```

<a id="sym-334396"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/Module.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogMCPClientToolset)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-334397"></a>

## FMCPClientToolsetModule::StartupModule

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/Module.cpp, строка 9 · function

```
void FMCPClientToolsetModule::StartupModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-334398"></a>

## FMCPClientToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/Module.cpp, строка 13 · function

```
void FMCPClientToolsetModule::ShutdownModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-334399"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/Module.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMCPClientToolset,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-334400"></a>

## FMCPClientToolsetModule::StartupModule

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/Module.h, строка 13 · prototype

```
void FMCPClientToolsetModule::StartupModule()
```

[Разбор связанной реализации](symbols-0335.md#sym-334397)

<a id="sym-334401"></a>

## FMCPClientToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Private/MCPClientToolset/Module.h, строка 14 · prototype

```
void FMCPClientToolsetModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0335.md#sym-334398)

<a id="sym-334402"></a>

## UE::ToolsetRegistry::FMCPClientToolset::FPrivateToken::FPrivateToken

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 73 · prototype

```
UE::ToolsetRegistry::FMCPClientToolset::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-334403"></a>

## UE::ToolsetRegistry::FMCPClientToolset::FMCPClientToolset

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 74 · prototype

```
UE_API UE::ToolsetRegistry::FMCPClientToolset::FMCPClientToolset(FPrivateToken,FConfig InConfig)
```

[Разбор связанной реализации](symbols-0335.md#sym-334340)

<a id="sym-334404"></a>

## UE::ToolsetRegistry::FMCPClientToolset::~FMCPClientToolset

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 75 · prototype

```
UE_API UE::ToolsetRegistry::FMCPClientToolset::~FMCPClientToolset()
```

[Разбор связанной реализации](symbols-0335.md#sym-334341)

<a id="sym-334405"></a>

## UE::ToolsetRegistry::FMCPClientToolset::Create

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 81 · prototype

```
UE_API TFuture<TValueOrError<TSharedPtr<FMCPClientToolset>,FString>> UE::ToolsetRegistry::FMCPClientToolset::Create(FConfig Config)
```

[Разбор связанной реализации](symbols-0335.md#sym-334342)

Комментарий исходника

```
Async factory. Runs the appropriate startup sequence (OAuth → handshake, or direct
handshake), then resolves the future with the ready toolset or an error string.
```

<a id="sym-334406"></a>

## UE::ToolsetRegistry::FMCPClientToolset::ExecuteToolInternal

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 84 · prototype

```
UE_API TFuture<TValueOrError<FString,FString>> UE::ToolsetRegistry::FMCPClientToolset::ExecuteToolInternal(const FString & ToolName,const FString & JsonInput)
```

[Разбор связанной реализации](symbols-0335.md#sym-334347)

Комментарий исходника

```
FToolset interface
```

<a id="sym-334407"></a>

## UE::ToolsetRegistry::FMCPClientToolset::GetJsonSchemaInternal

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 86 · prototype

```
UE_API FString UE::ToolsetRegistry::FMCPClientToolset::GetJsonSchemaInternal() const
```

[Разбор связанной реализации](symbols-0335.md#sym-334346)

<a id="sym-334408"></a>

## UE::ToolsetRegistry::FMCPClientToolset::GetToolsetName

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 87 · prototype

```
UE_API FString UE::ToolsetRegistry::FMCPClientToolset::GetToolsetName() const
```

[Разбор связанной реализации](symbols-0335.md#sym-334343)

<a id="sym-334409"></a>

## UE::ToolsetRegistry::FMCPClientToolset::GetToolsetVersion

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 88 · prototype

```
UE_API FString UE::ToolsetRegistry::FMCPClientToolset::GetToolsetVersion() const
```

[Разбор связанной реализации](symbols-0335.md#sym-334344)

<a id="sym-334410"></a>

## UE::ToolsetRegistry::FMCPClientToolset::GetToolsetDescription

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 89 · prototype

```
UE_API FString UE::ToolsetRegistry::FMCPClientToolset::GetToolsetDescription() const
```

[Разбор связанной реализации](symbols-0335.md#sym-334345)

<a id="sym-334411"></a>

## UE::ToolsetRegistry::FMCPClientToolset::StartSSEConnection

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 93 · prototype

```
void UE::ToolsetRegistry::FMCPClientToolset::StartSSEConnection()
```

[Разбор связанной реализации](symbols-0335.md#sym-334350)

Комментарий исходника

```
---- SSE connection ----
```

<a id="sym-334412"></a>

## UE::ToolsetRegistry::FMCPClientToolset::OnSSETick

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 94 · prototype

```
bool UE::ToolsetRegistry::FMCPClientToolset::OnSSETick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0335.md#sym-334353)

<a id="sym-334413"></a>

## UE::ToolsetRegistry::FMCPClientToolset::OnSSEComplete

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 95 · prototype

```
void UE::ToolsetRegistry::FMCPClientToolset::OnSSEComplete(FHttpRequestPtr Request,FHttpResponsePtr Response,bool bConnectedSuccessfully)
```

[Разбор связанной реализации](symbols-0335.md#sym-334354)

<a id="sym-334414"></a>

## UE::ToolsetRegistry::FMCPClientToolset::FlushSSEBuffer

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 96 · prototype

```
void UE::ToolsetRegistry::FMCPClientToolset::FlushSSEBuffer()
```

[Разбор связанной реализации](symbols-0335.md#sym-334355)

<a id="sym-334415"></a>

## UE::ToolsetRegistry::FMCPClientToolset::DispatchSSEEvent

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 97 · prototype

```
void UE::ToolsetRegistry::FMCPClientToolset::DispatchSSEEvent(const FString & EventType,const FString & Data)
```

[Разбор связанной реализации](symbols-0335.md#sym-334356)

<a id="sym-334416"></a>

## UE::ToolsetRegistry::FMCPClientToolset::SendRequest

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 100 · prototype

```
TFuture<TSharedPtr<FJsonObject>> UE::ToolsetRegistry::FMCPClientToolset::SendRequest(const FString & Method,TSharedPtr<FJsonObject> Params)
```

[Разбор связанной реализации](symbols-0335.md#sym-334359)

Комментарий исходника

```
---- JSON-RPC helpers ----
```

<a id="sym-334417"></a>

## UE::ToolsetRegistry::FMCPClientToolset::BuildSchemaFromMCPTools

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 101 · prototype

```
FString UE::ToolsetRegistry::FMCPClientToolset::BuildSchemaFromMCPTools(const TArray<TSharedPtr<FJsonValue>> & Tools)
```

[Разбор связанной реализации](symbols-0335.md#sym-334361)

<a id="sym-334418"></a>

## UE::ToolsetRegistry::FMCPClientToolset::MCPResultToString

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 102 · prototype

```
FString UE::ToolsetRegistry::FMCPClientToolset::MCPResultToString(TSharedPtr<FJsonObject> Result)
```

[Разбор связанной реализации](symbols-0335.md#sym-334362)

<a id="sym-334419"></a>

## UE::ToolsetRegistry::FMCPClientToolset::RejectAllPendingRequests

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 103 · prototype

```
void UE::ToolsetRegistry::FMCPClientToolset::RejectAllPendingRequests()
```

[Разбор связанной реализации](symbols-0335.md#sym-334363)

<a id="sym-334420"></a>

## UE::ToolsetRegistry::FMCPClientToolset::GetAuthHeader

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 106 · prototype

```
FString UE::ToolsetRegistry::FMCPClientToolset::GetAuthHeader() const
```

[Разбор связанной реализации](symbols-0335.md#sym-334349)

Комментарий исходника

```
---- Unified auth header (OAuth token > static API key > empty) ----
```

<a id="sym-334421"></a>

## UE::ToolsetRegistry::FMCPClientToolset::StartStreamableHTTPHandshake

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 109 · prototype

```
void UE::ToolsetRegistry::FMCPClientToolset::StartStreamableHTTPHandshake()
```

[Разбор связанной реализации](symbols-0335.md#sym-334364)

Комментарий исходника

```
---- Streamable HTTP transport ----
```

<a id="sym-334422"></a>

## UE::ToolsetRegistry::FMCPClientToolset::SendStreamableHTTPRequest

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 110 · prototype

```
TFuture<TSharedPtr<FJsonObject>> UE::ToolsetRegistry::FMCPClientToolset::SendStreamableHTTPRequest(const FString & Method,TSharedPtr<FJsonObject> Params)
```

[Разбор связанной реализации](symbols-0335.md#sym-334367)

<a id="sym-334423"></a>

## UE::ToolsetRegistry::FMCPClientToolset::StartOAuthFlow

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 114 · prototype

```
void UE::ToolsetRegistry::FMCPClientToolset::StartOAuthFlow()
```

[Разбор связанной реализации](symbols-0335.md#sym-334370)

Комментарий исходника

```
---- OAuth 2.0 Authorization Code + PKCE ----
```

<a id="sym-334424"></a>

## UE::ToolsetRegistry::FMCPClientToolset::OnOAuthDiscoveryComplete

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 115 · prototype

```
void UE::ToolsetRegistry::FMCPClientToolset::OnOAuthDiscoveryComplete(FHttpRequestPtr Req,FHttpResponsePtr Resp,bool bSuccess)
```

[Разбор связанной реализации](symbols-0335.md#sym-334372)

<a id="sym-334425"></a>

## UE::ToolsetRegistry::FMCPClientToolset::AllocateOAuthPort

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 116 · prototype

```
void UE::ToolsetRegistry::FMCPClientToolset::AllocateOAuthPort()
```

[Разбор связанной реализации](symbols-0335.md#sym-334383)

<a id="sym-334426"></a>

## UE::ToolsetRegistry::FMCPClientToolset::RegisterOAuthClient

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 117 · prototype

```
void UE::ToolsetRegistry::FMCPClientToolset::RegisterOAuthClient()
```

[Разбор связанной реализации](symbols-0335.md#sym-334373)

<a id="sym-334427"></a>

## UE::ToolsetRegistry::FMCPClientToolset::OnOAuthClientRegistered

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 118 · prototype

```
void UE::ToolsetRegistry::FMCPClientToolset::OnOAuthClientRegistered(FHttpRequestPtr Req,FHttpResponsePtr Resp,bool bSuccess)
```

[Разбор связанной реализации](symbols-0335.md#sym-334375)

<a id="sym-334428"></a>

## UE::ToolsetRegistry::FMCPClientToolset::LaunchOAuthBrowser

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 119 · prototype

```
void UE::ToolsetRegistry::FMCPClientToolset::LaunchOAuthBrowser()
```

[Разбор связанной реализации](symbols-0335.md#sym-334376)

<a id="sym-334429"></a>

## UE::ToolsetRegistry::FMCPClientToolset::HandleOAuthCallback

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 120 · prototype

```
bool UE::ToolsetRegistry::FMCPClientToolset::HandleOAuthCallback(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0335.md#sym-334378)

<a id="sym-334430"></a>

## UE::ToolsetRegistry::FMCPClientToolset::ExchangeOAuthCode

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 121 · prototype

```
void UE::ToolsetRegistry::FMCPClientToolset::ExchangeOAuthCode(const FString & Code)
```

[Разбор связанной реализации](symbols-0335.md#sym-334379)

<a id="sym-334431"></a>

## UE::ToolsetRegistry::FMCPClientToolset::OnOAuthTokenExchangeComplete

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 122 · prototype

```
void UE::ToolsetRegistry::FMCPClientToolset::OnOAuthTokenExchangeComplete(FHttpRequestPtr Req,FHttpResponsePtr Resp,bool bSuccess)
```

[Разбор связанной реализации](symbols-0335.md#sym-334381)

<a id="sym-334432"></a>

## UE::ToolsetRegistry::FMCPClientToolset::OnOAuthTimeout

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 123 · prototype

```
bool UE::ToolsetRegistry::FMCPClientToolset::OnOAuthTimeout(float DeltaTime)
```

[Разбор связанной реализации](symbols-0335.md#sym-334382)

<a id="sym-334433"></a>

## UE::ToolsetRegistry::FMCPClientToolset::FailOAuth

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 124 · prototype

```
void UE::ToolsetRegistry::FMCPClientToolset::FailOAuth(const FString & Reason)
```

[Разбор связанной реализации](symbols-0335.md#sym-334391)

<a id="sym-334434"></a>

## UE::ToolsetRegistry::FMCPClientToolset::TryRefreshToken

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 125 · prototype

```
void UE::ToolsetRegistry::FMCPClientToolset::TryRefreshToken()
```

[Разбор связанной реализации](symbols-0335.md#sym-334387)

<a id="sym-334435"></a>

## UE::ToolsetRegistry::FMCPClientToolset::OnRefreshTokenComplete

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 126 · prototype

```
void UE::ToolsetRegistry::FMCPClientToolset::OnRefreshTokenComplete(FHttpRequestPtr Req,FHttpResponsePtr Resp,bool bSuccess)
```

[Разбор связанной реализации](symbols-0335.md#sym-334389)

<a id="sym-334436"></a>

## UE::ToolsetRegistry::FMCPClientToolset::SaveTokensToConfig

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 127 · prototype

```
void UE::ToolsetRegistry::FMCPClientToolset::SaveTokensToConfig()
```

[Разбор связанной реализации](symbols-0335.md#sym-334385)

<a id="sym-334437"></a>

## UE::ToolsetRegistry::FMCPClientToolset::LoadTokensFromConfig

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolset.h, строка 128 · prototype

```
void UE::ToolsetRegistry::FMCPClientToolset::LoadTokensFromConfig()
```

[Разбор связанной реализации](symbols-0335.md#sym-334386)

<a id="sym-334438"></a>

## UMCPClientToolsetSubsystem::Initialize

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolsetSubsystem.h, строка 23 · prototype

```
void UMCPClientToolsetSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0335.md#sym-334392)

<a id="sym-334439"></a>

## UMCPClientToolsetSubsystem::Deinitialize

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPClientToolsetSubsystem.h, строка 24 · prototype

```
void UMCPClientToolsetSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0335.md#sym-334394)

<a id="sym-334440"></a>

## UMCPToolsetSettings::UMCPToolsetSettings

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPToolsetSettings.h, строка 79 · prototype

```
UMCPToolsetSettings::UMCPToolsetSettings()
```

[Разбор связанной реализации](symbols-0335.md#sym-334395)

<a id="sym-334441"></a>

## UMCPToolsetSettings::GetContainerName

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPToolsetSettings.h, строка 85 · function

```
FName UMCPToolsetSettings::GetContainerName() const
```

Возвращает результат FName с аргументами "Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает FName("Editor")
```

<a id="sym-334442"></a>

## UMCPToolsetSettings::GetCategoryName

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPToolsetSettings.h, строка 86 · function

```
FName UMCPToolsetSettings::GetCategoryName() const
```

Возвращает результат FName с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает FName("Plugins")
```

<a id="sym-334443"></a>

## UMCPToolsetSettings::GetSectionName

Plugins/Experimental/Toolsets/MCPClientToolset/Source/MCPClientToolset/Public/MCPClientToolset/MCPToolsetSettings.h, строка 87 · function

```
FName UMCPToolsetSettings::GetSectionName() const
```

Возвращает результат FName с аргументами "MCP Toolset Servers". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает FName("MCP Toolset Servers")
```

<a id="sym-334444"></a>

## __anon4b8e77470111::GetWidgetView

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/MVVMToolset.cpp, строка 35 · function

```
UMVVMBlueprintView * __anon4b8e77470111::GetWidgetView(UWidgetBlueprint * WidgetBlueprint)
```

AST · строки 35–59

```
37 Если (!IsValid(WidgetBlueprint))
39   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Failed to get MVVM view for invalid widget blueprint."))
40   Возвращает nullptr
43 Объявляет — UMVVMEditorSubsystem* MVVMEditorSubsystem = GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>();
44 Если (!IsValid(MVVMEditorSubsystem))
46   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Failed to get MVVM View for widget %s. UMVVMEditorSubsystem not loaded."), *WidgetBlueprint->GetName()))
47   Возвращает nullptr
51 Объявляет — UMVVMBlueprintView* View = MVVMEditorSubsystem->RequestView(WidgetBlueprint);
52 Если (!IsValid(View))
54   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Failed to get MVVM view for widget blueprint '%s'. UMVVMWidgetBlueprintExtension_View missing Blueprint View instance"), *WidgetBlueprint->GetName()))
55   Возвращает nullptr
58 Возвращает View
```

<a id="sym-334445"></a>

## __anon4b8e77470111::FindPropertyFromPath

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/MVVMToolset.cpp, строка 61 · function

```
FProperty * __anon4b8e77470111::FindPropertyFromPath(UStruct * InStruct,const FString & Path)
```

AST · строки 61–97

```
63 Объявляет — TArray<FString> Segments;
64 Вызывает Path.ParseIntoArray(Segments, TEXT("."))
66 Объявляет — UStruct* CurrentStruct = InStruct;
67 Объявляет — FProperty* Found = nullptr;
69 Перебор — for (const FString& Segment : Segments)
71   Если (!CurrentStruct)
73     Возвращает nullptr
76   Записывает в Found значение CurrentStruct->FindPropertyByName(FName(*Segment))
77   Если (!Found)
79     Возвращает nullptr
82   Если (FStructProperty* StructProp = CastField<FStructProperty>(Found))
84     Записывает в CurrentStruct значение StructProp->Struct
86   Иначе
86     Если (FObjectProperty* ObjProp = CastField<FObjectProperty>(Found))
88       Записывает в CurrentStruct значение ObjProp->PropertyClass
90     Иначе
92       Записывает в CurrentStruct значение nullptr
96 Возвращает Found
```

<a id="sym-334446"></a>

## __anon4b8e77470111::GetPropertyPath

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/MVVMToolset.cpp, строка 99 · function

```
FMVVMBlueprintPropertyPath __anon4b8e77470111::GetPropertyPath(UWidgetBlueprint * WidgetBlueprint,UObject * Context,const FString & PropertyPath,FString & OutError)
```

AST · строки 99–181

```
101 Если (WidgetBlueprint == nullptr)
103   Записывает в OutError значение FString::Printf(TEXT("Null WidgetBlueprint."))
104   Возвращает FMVVMBlueprintPropertyPath()
107 Если (Context == nullptr)
109   Объявляет — FProperty* Property = FindPropertyFromPath(WidgetBlueprint->GeneratedClass, PropertyPath);
110   Если (Property == nullptr)
112     Записывает в OutError значение FString::Printf(TEXT("Invalid property path '%s'. Property does not exist in '%s'"), *PropertyPath, *WidgetBlueprint->GetName())
113     Возвращает FMVVMBlueprintPropertyPath()
117   Объявляет — FMVVMBlueprintPropertyPath BlueprintPropertyPath;
118   Вызывает BlueprintPropertyPath.SetSelfContext()
119   Вызывает BlueprintPropertyPath.AppendPropertyPath(WidgetBlueprint, UE::MVVM::FMVVMConstFieldVariant(Property))
120   Возвращает BlueprintPropertyPath
123 Если (UWidget* Widget = Cast<UWidget>(Context))
125   Объявляет — FProperty* Property = FindPropertyFromPath(Widget->GetClass(), PropertyPath);
126   Если (Property == nullptr)
128     Записывает в OutError значение FString::Printf(TEXT("Invalid property path '%s'. Property does not exist in '%s'"), *PropertyPath, *Widget->GetName())
129     Возвращает FMVVMBlueprintPropertyPath()
133   Объявляет — FMVVMBlueprintPropertyPath BlueprintPropertyPath;
134   Вызывает BlueprintPropertyPath.SetWidgetName(Widget->GetFName())
135   Вызывает BlueprintPropertyPath.AppendPropertyPath(WidgetBlueprint, UE::MVVM::FMVVMConstFieldVariant(Property))
136   Возвращает BlueprintPropertyPath
139 Если (UClass* ViewModelClass = Cast<UClass>(Context))
141   Объявляет — FProperty* Property = FindPropertyFromPath(ViewModelClass, PropertyPath);
142   Если (Property == nullptr)
144     Записывает в OutError значение FString::Printf(TEXT("Invalid property path '%s'. Property does not exist in '%s'"), *PropertyPath, *ViewModelClass->GetName())
145     Возвращает FMVVMBlueprintPropertyPath()
149   Объявляет — UMVVMBlueprintView* View = GetWidgetView(WidgetBlueprint);
150   Если (!IsValid(View))
152     Записывает в OutError значение FString::Printf(TEXT("Invalid MVVM View."))
153     Возвращает FMVVMBlueprintPropertyPath()
156   Объявляет — FGuid ViewModelId;
157   Перебор — for (const FMVVMBlueprintViewModelContext& ViewModelContext : View->GetViewModels())
159     Если (Context == ViewModelContext.GetViewModelClass())
161       Записывает в ViewModelId значение ViewModelContext.GetViewModelId()
162       Выходит из ближайшего цикла или switch — break;
166   Если (!ViewModelId.IsValid())
168     Записывает в OutError значение FString::Printf(TEXT("ViewModel class '%s' not on widget blueprint %s."), *ViewModelClass->GetName(), *WidgetBlueprint->GetName())
169     Возвращает FMVVMBlueprintPropertyPath()
172   Объявляет — FMVVMBlueprintPropertyPath BlueprintPropertyPath;
173   Вызывает BlueprintPropertyPath.SetViewModelId(ViewModelId)
174   Вызывает BlueprintPropertyPath.AppendPropertyPath(WidgetBlueprint, UE::MVVM::FMVVMConstFieldVariant(Property))
175   Возвращает BlueprintPropertyPath
179 Записывает в OutError значение FString::Printf(TEXT("Invalid Context '%s'. Must derive UWidget, UClass or be null."), *Context->GetName())
180 Возвращает FMVVMBlueprintPropertyPath()
```

<a id="sym-334447"></a>

## __anon4b8e77470111::TryAutoConvertBindingFromSourceToDestination

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/MVVMToolset.cpp, строка 183 · function

```
void __anon4b8e77470111::TryAutoConvertBindingFromSourceToDestination(UWidgetBlueprint * WidgetBlueprint,FMVVMBlueprintViewBinding & Binding,FName ConversionName)
```

AST · строки 183–272

```
185 Объявляет — const FMVVMBlueprintPropertyPath SourcePath = Binding.SourcePath;
186 Объявляет — const FMVVMBlueprintPropertyPath DestinationPath = Binding.DestinationPath;
188 Если (!SourcePath.IsValid() || !DestinationPath.IsValid())
190   Завершает вызов без значения
193 Объявляет — const FProperty* SourceProperty = nullptr;
194 Объявляет — const FProperty* DestinationProperty = nullptr;
196 Объявляет — const TArray<UE::MVVM::FMVVMConstFieldVariant> SourceFields = SourcePath.GetCompleteFields(WidgetBlueprint);
197 Если (SourceFields.Num() > 0 && SourceFields.Last().IsProperty())
199   Записывает в SourceProperty значение SourceFields.Last().GetProperty()
202 Объявляет — const TArray<UE::MVVM::FMVVMConstFieldVariant> DestinationFields = DestinationPath.GetCompleteFields(WidgetBlueprint);
203 Если (DestinationFields.Num() > 0 && DestinationFields.Last().IsProperty())
205   Записывает в DestinationProperty значение DestinationFields.Last().GetProperty()
208 Если (SourceProperty == nullptr || DestinationProperty == nullptr)
211   Завершает вызов без значения
214 Если (UE::MVVM::BindingHelper::ArePropertiesCompatible(SourceProperty, DestinationProperty))
217   Завершает вызов без значения
220 Объявляет — UMVVMEditorSubsystem* MVVMEditorSubsystem = GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>();
221 Если (!IsValid(MVVMEditorSubsystem))
223   Завершает вызов без значения
226 Объявляет — UE::MVVM::FConversionFunctionValue SourceConversionFunction;
227 Объявляет — FMVVMBlueprintPinId SourceArgumentPin;
229 Объявляет — const TArray<UE::MVVM::FConversionFunctionValue> ConversionFunctions = MVVMEditorSubsystem->GetConversionFunctions(WidgetBlueprint, SourceProperty, DestinationProperty);
230 Если (!ConversionName.IsNone())
232   Перебор — for (const UE::MVVM::FConversionFunctionValue& ConversionFunction : ConversionFunctions)
234     Если (ConversionName == ConversionFunction.GetFName())
236       Объявляет — const TArray<FMVVMBlueprintPinId> ArgumentPins = MVVMEditorSubsystem->GetConversionFunctionPins(WidgetBlueprint, ConversionFunction, SourceProperty);
237       Если (!ArgumentPins.IsEmpty())
239         Записывает в SourceArgumentPin значение ArgumentPins[0]
241       Записывает в SourceConversionFunction значение ConversionFunction
242       Выходит из ближайшего цикла или switch — break;
246 Иначе
248   Перебор — for (const UE::MVVM::FConversionFunctionValue& ConversionFunction : ConversionFunctions)
251     Объявляет — const TArray<FMVVMBlueprintPinId> ArgumentPins = MVVMEditorSubsystem->GetConversionFunctionPins(WidgetBlueprint, ConversionFunction, SourceProperty);
252     Если (!ArgumentPins.IsEmpty())
254       Записывает в SourceConversionFunction значение ConversionFunction
255       Записывает в SourceArgumentPin значение ArgumentPins[0]
256       Выходит из ближайшего цикла или switch — break;
262 Объявляет — FMVVMBlueprintFunctionReference FunctionReference = SourceConversionFunction.IsFunction() ? FMVVMBlueprintFunctionReference(WidgetBlueprint, SourceConversionFunction.GetFunction()) : FMVVMBlueprintFunctionReference(SourceConversionFunction.GetNode());
266 Вызывает MVVMEditorSubsystem->SetSourceToDestinationConversionFunction(WidgetBlueprint, Binding, FunctionReference)
268 Если (SourceArgumentPin.IsValid())
270   Вызывает MVVMEditorSubsystem->SetPathForConversionFunctionArgument(WidgetBlueprint, Binding, SourceArgumentPin, SourcePath, true)
```

<a id="sym-334448"></a>

## UMVVMToolset::CreateViewModel

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/MVVMToolset.cpp, строка 275 · function

```
UBlueprint * UMVVMToolset::CreateViewModel(const FString & ViewModelName,const FString & PackagePath,UClass * ParentClass)
```

AST · строки 275–322

```
277 Если (ParentClass == nullptr)
279   Записывает в ParentClass значение UMVVMViewModelBase::StaticClass()
282 Если (!ParentClass || !ParentClass->IsChildOf(UMVVMViewModelBase::StaticClass()))
284   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Failed to create ViewModel '%s'. ParentClassName '%s' does not refer to a UMVVMViewModelBase subclass."), *ViewModelName, ParentClass ? *ParentClass->GetName() : TEXT("null")))
285   Возвращает nullptr
288 Объявляет — const FString FullPackageName = PackagePath / ViewModelName;
289 Объявляет — FText PackageNameError;
290 Если (!FPackageName::IsValidLongPackageName(FullPackageName, false, &PackageNameError))
292   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Failed to create ViewModel '%s'. Invalid package path '%s'. %s"), *ViewModelName, *FullPackageName, *(PackageNameError.ToString())))
293   Возвращает nullptr
296 Если (FPackageName::DoesPackageExist(FullPackageName))
298   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Failed to create ViewModel '%s'. An asset already exists at '%s'."), *ViewModelName, *FullPackageName))
299   Возвращает nullptr
302 Объявляет — UPackage* Package = CreatePackage(*FullPackageName);
303 Если (!IsValid(Package))
305   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Failed to create ViewModel '%s'. Failed to create package at '%s'."), *ViewModelName, *FullPackageName))
306   Возвращает nullptr
309 Объявляет — UBlueprintFactory* Factory = NewObject<UBlueprintFactory>();
310 Записывает в Factory->ParentClass значение ParentClass
311 Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(Factory->FactoryCreateNew(UBlueprint::StaticClass(), Package, FName(*ViewModelName), RF_Public | RF_Standalone, nullptr, GWarn));
312 Если (!IsValid(Blueprint))
314   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Failed to create ViewModel '%s'. Blueprint '%s' could not be created."), *ViewModelName, *ParentClass->GetName()))
315   Вызывает Package->MarkAsGarbage()
316   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
317   Возвращает nullptr
320 Вызывает FAssetRegistryModule::AssetCreated(Blueprint)
321 Возвращает Blueprint
```

<a id="sym-334449"></a>

## UMVVMToolset::AddViewModelProperty

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/MVVMToolset.cpp, строка 324 · function

```
bool UMVVMToolset::AddViewModelProperty(UBlueprint * ViewModel,const FString & PropertyName,const FString & PropertyType,const FString & DefaultValue)
```

AST · строки 324–374

```
326 Если (!IsValid(ViewModel))
328   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Failed to add ViewModel property '%s'. Invalid ViewModel."), *PropertyName))
329   Возвращает false
332 Объявляет — FKismetNameValidator Validator(ViewModel);
333 Объявляет — EValidatorResult Result = Validator.IsValid(PropertyName);
334 Если (Result != EValidatorResult::Ok)
336   Объявляет — const FString ErrorMessage = FKismetNameValidator::GetErrorString(PropertyName, Result);
337   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Failed to add ViewModel property '%s' on ViewModel '%s'. %s"), *PropertyName, *ViewModel->GetPathName(), *ErrorMessage))
338   Возвращает false
341 Объявляет — FName PinTypeCategory = *PropertyType;
342 Объявляет — FName PinTypeSubCategory = NAME_None;
345 Если (PropertyType == UEdGraphSchema_K2::PC_Float || PropertyType == UEdGraphSchema_K2::PC_Double)
347   Записывает в PinTypeCategory значение UEdGraphSchema_K2::PC_Real
348   Записывает в PinTypeSubCategory значение *PropertyType
351 Объявляет — FEdGraphPinType PinType = UBlueprintEditorLibrary::GetBasicTypeByName(PinTypeCategory);
352 Если (!PinTypeSubCategory.IsNone())
354   Записывает в PinType.PinSubCategory значение PinTypeSubCategory
358 Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Int && PropertyType != UEdGraphSchema_K2::PC_Int)
360   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Failed to add ViewModel property '%s' on ViewModel '%s'. Unsupported property type '%s'"), *PropertyName, *ViewModel->GetPathName(), *PropertyType))
361   Возвращает false
364 Если (!FBlueprintEditorUtils::AddMemberVariable(ViewModel, *PropertyName, PinType, DefaultValue))
366   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Failed to add ViewModel property '%s' on ViewModel '%s'."), *PropertyName, *ViewModel->GetPathName()))
367   Возвращает false
371 Вызывает FBlueprintEditorUtils::SetBlueprintVariableMetaData(ViewModel, *PropertyName, nullptr, FBlueprintMetadata::MD_FieldNotify, TEXT(""))
372 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(ViewModel)
373 Возвращает true
```

<a id="sym-334450"></a>

## UMVVMToolset::ListViewModels

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/MVVMToolset.cpp, строка 376 · function

```
TArray<UClass * > UMVVMToolset::ListViewModels(const FString & SearchPath)
```

AST · строки 376–401

```
379 Объявляет — TArray<UClass*> Results;
380 Вызывает GetDerivedClasses(UMVVMViewModelBase::StaticClass(), Results, /*bRecursive=*/true)
384 Объявляет — FARFilter Filter;
385 Вызывает Filter.ClassPaths.Add(UMVVMViewModelBase::StaticClass()->GetClassPathName())
386 Записывает в Filter.bRecursiveClasses значение true
388 Если (!SearchPath.IsEmpty())
390   Вызывает Filter.PackagePaths.Add(FName(*SearchPath))
393 Объявляет — TArray<FAssetData> AssetList;
394 Вызывает UAssetRegistryHelpers::GetBlueprintAssets(Filter, AssetList)
395 Перебор — for (const FAssetData& AssetData : AssetList)
397   Вызывает Results.Add(AssetData.GetClass())
400 Возвращает Results
```

<a id="sym-334451"></a>

## UMVVMToolset::ListWidgetViewModels

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/MVVMToolset.cpp, строка 403 · function

```
TArray<UClass * > UMVVMToolset::ListWidgetViewModels(UWidgetBlueprint * WidgetBlueprint)
```

AST · строки 403–421

```
405 Объявляет — UMVVMBlueprintView* View = GetWidgetView(WidgetBlueprint);
406 Если (!IsValid(View))
408   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Failed to set list ViewModels used by widget '%s'. Invalid MVVM View."), *WidgetBlueprint->GetPathName()))
409   Возвращает TArray<UClass*>()
412 Объявляет — TArray<UClass*> Results;
413 Перебор — for(const FMVVMBlueprintViewModelContext& ViewModelContext : View->GetViewModels())
415   Если (UClass* Class = ViewModelContext.GetViewModelClass())
417     Вызывает Results.Add(Class)
420 Возвращает Results
```

<a id="sym-334452"></a>

## UMVVMToolset::AddViewModelToWidget

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/MVVMToolset.cpp, строка 423 · function

```
void UMVVMToolset::AddViewModelToWidget(UWidgetBlueprint * WidgetBlueprint,UClass * ViewModelClass)
```

AST · строки 423–440

```
425 Объявляет — UMVVMBlueprintView* View = GetWidgetView(WidgetBlueprint);
426 Если (!IsValid(View))
428   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Failed to add ViewModel to widget '%s'. Invalid MVVM View."), *WidgetBlueprint->GetPathName()))
429   Завершает вызов без значения
432 Объявляет — UMVVMEditorSubsystem* MVVMEditorSubsystem = GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>();
433 Если (!IsValid(MVVMEditorSubsystem))
435   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Failed to remove binding. UMVVMEditorSubsystem not loaded.")))
436   Завершает вызов без значения
439 Вызывает MVVMEditorSubsystem->AddViewModel(WidgetBlueprint, ViewModelClass)
```

<a id="sym-334453"></a>

## UMVVMToolset::ListWidgetViewBindings

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/MVVMToolset.cpp, строка 442 · function

```
TArray<FMVVMBlueprintViewBinding> UMVVMToolset::ListWidgetViewBindings(UWidgetBlueprint * WidgetBlueprint)
```

AST · строки 442–452

```
444 Объявляет — UMVVMBlueprintView* View = GetWidgetView(WidgetBlueprint);
445 Если (!IsValid(View))
447   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Failed to get View for widget '%s'."), *WidgetBlueprint->GetPathName()))
448   Возвращает TArray<FMVVMBlueprintViewBinding>()
451 Возвращает TArray<FMVVMBlueprintViewBinding>(View->GetBindings())
```

<a id="sym-334454"></a>

## UMVVMToolset::RemoveWidgetViewBinding

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/MVVMToolset.cpp, строка 454 · function

```
bool UMVVMToolset::RemoveWidgetViewBinding(UWidgetBlueprint * WidgetBlueprint,const FGuid & BindingId)
```

AST · строки 454–480

```
456 Объявляет — UMVVMEditorSubsystem* MVVMEditorSubsystem = GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>();
457 Если (!IsValid(MVVMEditorSubsystem))
459   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Failed to remove binding. UMVVMEditorSubsystem not loaded.")))
460   Возвращает false
463 Объявляет — FString ErrorMessage;
464 Объявляет — UMVVMBlueprintView* View = GetWidgetView(WidgetBlueprint);
465 Если (!IsValid(View))
467   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Failed to remove binding. Invalid MVVM View")))
468   Возвращает false
471 Объявляет — FMVVMBlueprintViewBinding* Binding = View->GetBinding(BindingId);
472 Если (Binding == nullptr)
474   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Failed to remove binding. Invalid BindingId '%s'."), *BindingId.ToString()))
475   Возвращает false
478 Вызывает MVVMEditorSubsystem->RemoveBinding(WidgetBlueprint, *Binding)
479 Возвращает View->GetBinding(BindingId) == nullptr
```

<a id="sym-334455"></a>

## UMVVMToolset::CreateViewBinding

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/MVVMToolset.cpp, строка 482 · function

```
FGuid UMVVMToolset::CreateViewBinding(UWidgetBlueprint * WidgetBlueprint,UObject * SourceContext,const FString & SourcePropertyPath,UObject * DestinationContext,const FString & DestinationPropertyPath,FName ConversionName)
```

AST · строки 482–519

```
484 Объявляет — FString Error;
485 Объявляет — const FMVVMBlueprintPropertyPath SourcePath = GetPropertyPath(WidgetBlueprint, SourceContext, SourcePropertyPath, Error);
486 Если (!SourcePath.IsValid())
488   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Failed to create view binding. %s"), *Error))
489   Возвращает FGuid()
492 Объявляет — const FMVVMBlueprintPropertyPath DestinationPath = GetPropertyPath(WidgetBlueprint, DestinationContext, DestinationPropertyPath, Error);
493 Если (!DestinationPath.IsValid())
495   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Failed to create view binding. %s"), *Error))
496   Возвращает FGuid()
499 Объявляет — UMVVMEditorSubsystem* MVVMEditorSubsystem = GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>();
500 Если (!IsValid(MVVMEditorSubsystem))
502   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Failed to create binding. UMVVMEditorSubsystem not loaded.")))
503   Возвращает FGuid()
506 Объявляет — UMVVMBlueprintView* View = GetWidgetView(WidgetBlueprint);
507 Если (!IsValid(View))
509   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Failed to create binding. Missing View.")))
510   Возвращает FGuid()
513 Объявляет — FMVVMBlueprintViewBinding& NewBinding = MVVMEditorSubsystem->AddBinding(WidgetBlueprint);
514 Вызывает MVVMEditorSubsystem->SetSourcePathForBinding(WidgetBlueprint, NewBinding, SourcePath)
515 Вызывает MVVMEditorSubsystem->SetDestinationPathForBinding(WidgetBlueprint, NewBinding, DestinationPath, false)
517 Вызывает TryAutoConvertBindingFromSourceToDestination(WidgetBlueprint, NewBinding, ConversionName)
518 Возвращает NewBinding.BindingId
```

<a id="sym-334456"></a>

## UMVVMToolset::ListConversionFunctions

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/MVVMToolset.cpp, строка 521 · function

```
TArray<FMVVMViewConversionFunctionDescription> UMVVMToolset::ListConversionFunctions(UWidgetBlueprint * WidgetBlueprint)
```

AST · строки 521–538

```
523 Объявляет — UMVVMEditorSubsystem* MVVMEditorSubsystem = GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>();
524 Если (!IsValid(MVVMEditorSubsystem))
526   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Failed to get available conversion functions for widget %s. UMVVMEditorSubsystem not loaded."), *WidgetBlueprint->GetName()))
527   Возвращает TArray<FMVVMViewConversionFunctionDescription>()
530 Объявляет — TArray<FMVVMViewConversionFunctionDescription> Results;
531 Перебор — for (const UE::MVVM::FConversionFunctionValue& ConversionFunction : MVVMEditorSubsystem->GetConversionFunctions(WidgetBlueprint, nullptr, nullptr))
533   Объявляет — FMVVMViewConversionFunctionDescription& Description = Results.Emplace_GetRef();
534   Записывает в Description.ConversionFunction значение ConversionFunction.GetFunction()
535   Записывает в Description.ConversionNode значение ConversionFunction.GetNode()
537 Возвращает Results
```

<a id="sym-334457"></a>

## UMVVMToolset::CreateViewModel

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/MVVMToolset.h, строка 43 · prototype

```
UBlueprint * UMVVMToolset::CreateViewModel(const FString & ViewModelName,const FString & PackagePath,UClass * ParentClass)
```

[Разбор связанной реализации](symbols-0335.md#sym-334448)

Комментарий исходника

```
Creates a new ViewModel asset

@param ViewModelName - Desired ViewModel asset name. 
@param PackagePath - Target path in which the asset should reside
@param ParentClass - Class of which the ViewModel should derive. Must derive UMVVMViewModelBase 
@return newly created ViewModel blueprint.
```

<a id="sym-334458"></a>

## UMVVMToolset::AddViewModelProperty

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/MVVMToolset.h, строка 55 · prototype

```
bool UMVVMToolset::AddViewModelProperty(UBlueprint * ViewModel,const FString & PropertyName,const FString & PropertyType,const FString & DefaultValue)
```

[Разбор связанной реализации](symbols-0335.md#sym-334449)

Комментарий исходника

```
Add a property to an existing ViewModel

@param ViewModel - ViewModel asset to use. 
@param PropertyName - Desired name of the new property 
@param PropertyType - Desired type of the new property. Corresponds with PinType
@param DefaultValue - If a default property is desired, string representation of the value
@return True if property was succesfully added.
```

<a id="sym-334459"></a>

## UMVVMToolset::ListViewModels

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/MVVMToolset.h, строка 64 · prototype

```
TArray<UClass * > UMVVMToolset::ListViewModels(const FString & SearchPath)
```

[Разбор связанной реализации](symbols-0335.md#sym-334450)

Комментарий исходника

```
List all ViewModel under the search path

@param SearchPath - Mount point search path for ViewModel assets
@return List of ViewModel classes.
```

<a id="sym-334460"></a>

## UMVVMToolset::ListWidgetViewModels

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/MVVMToolset.h, строка 73 · prototype

```
TArray<UClass * > UMVVMToolset::ListWidgetViewModels(UWidgetBlueprint * WidgetBlueprint)
```

[Разбор связанной реализации](symbols-0335.md#sym-334451)

Комментарий исходника

```
List all ViewModel on the WidgetBlueprint

@param WidgetBlueprint - WidgetBlueprint to use
@return List of ViewModel classes.
```

<a id="sym-334461"></a>

## UMVVMToolset::AddViewModelToWidget

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/MVVMToolset.h, строка 82 · prototype

```
void UMVVMToolset::AddViewModelToWidget(UWidgetBlueprint * WidgetBlueprint,UClass * ViewModelClass)
```

[Разбор связанной реализации](symbols-0335.md#sym-334452)

Комментарий исходника

```
Adds a ViewModel to the WidgetBlueprint

@param WidgetBlueprint - WidgetBlueprint to use
@param ViewModelClass - ViewModel class to use.
```

<a id="sym-334462"></a>

## UMVVMToolset::ListWidgetViewBindings

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/MVVMToolset.h, строка 91 · prototype

```
TArray<FMVVMBlueprintViewBinding> UMVVMToolset::ListWidgetViewBindings(UWidgetBlueprint * WidgetBlueprint)
```

[Разбор связанной реализации](symbols-0335.md#sym-334453)

Комментарий исходника

```
List all view bindings on the WidgetBlueprint

@param WidgetBlueprint - WidgetBlueprint to use
@return List of FMVVMBlueprintViewBinding that describe each available view binding.
```

<a id="sym-334463"></a>

## UMVVMToolset::RemoveWidgetViewBinding

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/MVVMToolset.h, строка 100 · prototype

```
bool UMVVMToolset::RemoveWidgetViewBinding(UWidgetBlueprint * WidgetBlueprint,const FGuid & BindingID)
```

[Разбор связанной реализации](symbols-0335.md#sym-334454)

Комментарий исходника

```
Removes View Binding on the WidgetBlueprint

@param WidgetBlueprint - WidgetBlueprint to use
@return True if binding was removed.
```

<a id="sym-334464"></a>

## UMVVMToolset::CreateViewBinding

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/MVVMToolset.h, строка 123 · prototype

```
FGuid UMVVMToolset::CreateViewBinding(UWidgetBlueprint * WidgetBlueprint,UObject * SourceContext,const FString & SourcePropertyPath,UObject * DestinationContext,const FString & DestinationPropertyPath,FName ConversionName)
```

[Разбор связанной реализации](symbols-0335.md#sym-334455)

Комментарий исходника

```
Creates a View Binding from the SourceProperty to the Destination property. 
If there is a type mismatch, an existing conversion function will try to be used.

@param WidgetBlueprint - WidgetBlueprint to use
@param SourceContext - Source object that contains the source property. 
Can be the following:
- UWidget: source property is from a widget in the widget blueprint's widgettree
- UClass: source property is from a widget blueprint's ViewModel 
- Null: source property is from the widget blueprint
@param SourcePropertyPath - Property to read data from. Contains a dot '.' separated path to the field (path.subfield)
@param DestinationContext - Destination object that contains the destination property. 
Can be the following:
- UWidget: destination property is from a widget in the widget blueprint's widgettree
- UClass: destination property is from a widget blueprint's ViewModel 
- Null: destination property is from the widget blueprint
@param DestinationPropertyPath - Property to write data to. Contains a dot '.' separated path to the field (path.subfield)
@param ConversionName - Optional parameter, name of a conversion function to use if needed. If none is provided, this will be inferred.
@return Valid FGuid if the binding was created
```

<a id="sym-334465"></a>

## UMVVMToolset::ListConversionFunctions

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/MVVMToolset.h, строка 131 · prototype

```
TArray<FMVVMViewConversionFunctionDescription> UMVVMToolset::ListConversionFunctions(UWidgetBlueprint * WidgetBlueprint)
```

[Разбор связанной реализации](symbols-0335.md#sym-334456)

Комментарий исходника

```
List Available Conversion functions for a WidgetBlueprint that bind a Source Property to a Destination Property
@param WidgetBlueprint - WidgetBlueprint to use
@return the FMVVMViewConversionFunctionDescription for available conversion functions.
```

<a id="sym-334466"></a>

## FMVVMToolsetModule::StartupModule

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/MVVMToolsetModule.cpp, строка 14 · function

```
void FMVVMToolsetModule::StartupModule()
```

AST · строки 14–17

```
16 Вызывает UToolsetRegistry::RegisterToolsetClass(UMVVMToolset::StaticClass())
```

<a id="sym-334467"></a>

## FMVVMToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/MVVMToolsetModule.cpp, строка 19 · function

```
void FMVVMToolsetModule::ShutdownModule()
```

AST · строки 19–22

```
21 Вызывает UToolsetRegistry::UnregisterToolsetClass(UMVVMToolset::StaticClass())
```

<a id="sym-334468"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/MVVMToolsetModule.cpp, строка 25 · prototype

```
IMPLEMENT_MODULE(FMVVMToolsetModule,MVVMToolset)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-334469"></a>

## MVVMToolSetTest::RegisterTestMountPoint

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMTestFlags.h, строка 27 · function

```
void MVVMToolSetTest::RegisterTestMountPoint()
```

AST · строки 27–30

```
29 Вызывает FPackageName::RegisterMountPoint(*TestMountPoint, FPaths::AutomationTransientDir())
```

<a id="sym-334470"></a>

## MVVMToolSetTest::UnregisterTestMountPoint

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMTestFlags.h, строка 32 · function

```
void MVVMToolSetTest::UnregisterTestMountPoint()
```

AST · строки 32–39

```
34 Вызывает FPackageName::UnRegisterMountPoint(*TestMountPoint, FPaths::AutomationTransientDir())
35 Если (GEngine)
37   Вызывает GEngine->ForceGarbageCollection(true)
```

<a id="sym-334471"></a>

## MVVMToolSetTest::CreateTestWidgetBlueprintWithMVVM

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMTestFlags.h, строка 41 · function

```
UWidgetBlueprint * MVVMToolSetTest::CreateTestWidgetBlueprintWithMVVM(const FString & Name)
```

AST · строки 41–60

```
43 Объявляет — const FString FullPackageName = TestMountPoint + Name;
44 Объявляет — UPackage* Package = CreatePackage(*FullPackageName);
45 Если (!IsValid(Package))
47   Возвращает nullptr
50 Объявляет — UWidgetBlueprintFactory* Factory = NewObject<UWidgetBlueprintFactory>();
51 Записывает в Factory->ParentClass значение UUserWidget::StaticClass()
52 Объявляет — UWidgetBlueprint* WidgetBlueprint = Cast<UWidgetBlueprint>(Factory->FactoryCreateNew(UWidgetBlueprint::StaticClass(), Package, FName(*Name), RF_Public | RF_Standalone, nullptr, GWarn));
53 Если (!IsValid(WidgetBlueprint))
55   Возвращает nullptr
58 Вызывает FAssetRegistryModule::AssetCreated(WidgetBlueprint)
59 Возвращает WidgetBlueprint
```

<a id="sym-334472"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 17 · function

```
END_DEFINE_SPEC(FMVVMTest_WorkingPath)
```

Границы Ctags · строки 17–405

```
21 Вызывает BeforeEach([this]() { MVVMToolSetTest::RegisterTestMountPoint(); FString ViewModelName = FString::Printf(TEXT("VM_WorkingPath_%d"), TestCounter); ViewModel = UMVVMToolset::CreateViewModel(ViewModelName, MVVMToolSetTest::TestMountPoint, nullptr); FString WidgetBlueprintName = FString::Printf(TEXT("WWidgetBlueprint_WorkingPath_%d"), TestCounter++); WidgetBlueprint = MVVMToolSetTest::CreateTestWidgetBlueprintWithMVVM(WidgetBlueprintName); if (IsValid(WidgetBlueprint) && IsValid(ViewModel)) { UMVVMToolset::AddViewModelToWidget(WidgetBlueprint, ViewModel->SkeletonGeneratedClass); } if (IsValid(ViewModel)) { //Assumed ViewModel variables UMVVMToolset::AddViewModelProperty(ViewModel, TEXT("Health"), TEXT("float"), TEXT("")); } })
41 Вызывает AfterEach([this]() { WidgetBlueprint = nullptr; ViewModel = nullptr; MVVMToolSetTest::UnregisterTestMountPoint(); })
50 Вызывает It("CreateViewModel returns non-null blueprint", [this]() { TestNotNull(TEXT("ViewModel created"), ViewModel); })
55 Вызывает It("CreateViewModel with native parent class succeeds", [this]() { FString Name = FString::Printf(TEXT("VM_CustomParent_%d"), TestCounter); UBlueprint* CustomViewModel = UMVVMToolset::CreateViewModel(Name, MVVMToolSetTest::TestMountPoint, UMVVMTestBaseViewModel::StaticClass()); TestNotNull(TEXT("ViewModel created with custom parent"), CustomViewModel); })
64 Вызывает It("AddViewModelProperty returns true for a valid float property", [this]() { TestNotNull(TEXT("ViewModel valid"), ViewModel); if (!IsValid(ViewModel)) { AddInfo(TEXT("Skipped: [Invalid Test ViewModel Blueprint]")); return; } bool bAdded = UMVVMToolset::AddViewModelProperty(ViewModel, TEXT("Stamina"), TEXT("float"), TEXT("")); TestTrue(TEXT("Property added"), bAdded); })
77 Вызывает It("AddViewModelProperty returns true for a valid bool property with default value", [this]() { TestNotNull(TEXT("ViewModel valid"), ViewModel); if (!IsValid(ViewModel)) { AddInfo(TEXT("Skipped: [Invalid Test ViewModel Blueprint]")); return; } bool bAdded = UMVVMToolset::AddViewModelProperty(ViewModel, TEXT("bIsAlive"), TEXT("bool"), TEXT("true")); TestTrue(TEXT("Bool property added"), bAdded); })
90 Вызывает It("AddViewModelProperty adds multiple distinct properties", [this]() { TestNotNull(TEXT("ViewModel valid"), ViewModel); if (!IsValid(ViewModel)) { AddInfo(TEXT("Skipped: [Invalid Test ViewModel Blueprint]")); return; } bool bFirst = UMVVMToolset::AddViewModelProperty(ViewModel, TEXT("Stamina"), TEXT("float"), TEXT("")); bool bSecond = UMVVMToolset::AddViewModelProperty(ViewModel, TEXT("Shield"), TEXT("float"), TEXT("")); TestTrue(TEXT("First property added"), bFirst); TestTrue(TEXT("Second property added"), bSecond); })
107 Вызывает It("ListViewModels includes the created ViewModel", [this]() { TArray<UClass*> ViewModels = UMVVMToolset::ListViewModels(MVVMToolSetTest::TestMountPoint); TestTrue(TEXT("At least one ViewModel found"), ViewModels.Num() > 0); })
113 Вызывает It("ListViewModels with empty search path returns all ViewModels", [this]() { TArray<UClass*> ViewModels = UMVVMToolset::ListViewModels(TEXT("")); TestTrue(TEXT("Non-empty result with empty search path"), ViewModels.Num() > 0); })
119 Вызывает It("ListViewModels with returns native ViewModels", [this]() { TArray<UClass*> ViewModels = UMVVMToolset::ListViewModels(TEXT("")); TestTrue(TEXT("Native ViewModel class in results"), ViewModels.Contains(UMVVMTestBaseViewModel::StaticClass())); })
127 Вызывает It("CreateTestWidgetBlueprintWithMVVM produces a valid blueprint", [this]() { TestNotNull(TEXT("Widget WidgetBlueprint created"), WidgetBlueprint); })
134 Вызывает It("AddViewModelToWidget makes the ViewModel visible via ListWidgetViewModels", [this]() { TestNotNull(TEXT("WidgetBlueprint valid"), WidgetBlueprint); if (!IsValid(WidgetBlueprint)) { AddInfo(TEXT("Skipped: [Invalid Test Widget Blueprint]")); return; } // BeforeEach already called AddViewModelToWidget — verify it registered TArray<UClass*> ViewModels = UMVVMToolset::ListWidgetViewModels(WidgetBlueprint); TestTrue(TEXT("ViewModel visible on widget"), ViewModels.Num() > 0); })
148 Вызывает It("AddViewModelToWidget makes native ViewModel visible via ListWidgetViewModels", [this]() { FString FreshName = FString::Printf(TEXT("WWidgetBlueprint_NoVM_%d"), TestCounter); UWidgetBlueprint* FreshWidget = MVVMToolSetTest::CreateTestWidgetBlueprintWithMVVM(FreshName); TestNotNull(TEXT("Fresh widget created"), FreshWidget); if (!IsValid(FreshWidget)) { AddInfo(TEXT("Skipped: [Could not create fresh widget]")); return; } UMVVMToolset::AddViewModelToWidget(FreshWidget, UMVVMTestBaseViewModel::StaticClass()); TArray<UClass*> ViewModels = UMVVMToolset::ListWidgetViewModels(FreshWidget); TestTrue(TEXT("Native ViewModel on fresh widget"), ViewModels.Contains(UMVVMTestBaseViewModel::StaticClass())); })
168 Вызывает It("ListWidgetViewModels returns empty for widget with no ViewModels assigned", [this]() { FString FreshName = FString::Printf(TEXT("WWidgetBlueprint_NoVM_%d"), TestCounter); UWidgetBlueprint* FreshWidget = MVVMToolSetTest::CreateTestWidgetBlueprintWithMVVM(FreshName); TestNotNull(TEXT("Fresh widget created"), FreshWidget); if (!IsValid(FreshWidget)) { AddInfo(TEXT("Skipped: [Could not create fresh widget]")); return; } TArray<UClass*> ViewModels = UMVVMToolset::ListWidgetViewModels(FreshWidget); TestEqual(TEXT("No ViewModels on fresh widget"), ViewModels.Num(), 0); })
185 Вызывает It("ListWidgetViewBindings returns empty array on fresh blueprint", [this]() { TestNotNull(TEXT("WidgetBlueprint valid"), WidgetBlueprint); if (!IsValid(WidgetBlueprint)) { AddInfo(TEXT("Skipped: [Invalid Test Widget Blueprint]")); return; } TArray<FMVVMBlueprintViewBinding> Bindings = UMVVMToolset::ListWidgetViewBindings(WidgetBlueprint); TestEqual(TEXT("No bindings on fresh blueprint"), Bindings.Num(), 0); })
200 Вызывает It("CreateViewBinding returns a valid GUID", [this]() { TestNotNull(TEXT("WidgetBlueprint valid"), WidgetBlueprint); TestNotNull(TEXT("ViewModel valid"), ViewModel); if (!IsValid(WidgetBlueprint) || !IsValid(ViewModel) || !IsValid(ViewModel->SkeletonGeneratedClass)) { AddInfo(TEXT("Skipped: [Invalid test fixtures]")); return; } FString VM2Name = FString::Printf(TEXT("VM_BindDest_%d"), TestCounter); UBlueprint* ViewModel2 = UMVVMToolset::CreateViewModel(VM2Name, MVVMToolSetTest::TestMountPoint, nullptr); if (!IsValid(ViewModel2) || !IsValid(ViewModel2->SkeletonGeneratedClass)) { AddInfo(TEXT("Skipped: [Could not create second ViewModel]")); return; } UMVVMToolset::AddViewModelProperty(ViewModel2, TEXT("Health"), TEXT("float"), TEXT("")); UMVVMToolset::AddViewModelToWidget(WidgetBlueprint, ViewModel2->SkeletonGeneratedClass); FGuid BindingId = UMVVMToolset::CreateViewBinding( WidgetBlueprint, ViewModel->SkeletonGeneratedClass, TEXT("Health"), ViewModel2->SkeletonGeneratedClass, TEXT("Health"), NAME_None); TestTrue(TEXT("Binding GUID is valid"), BindingId.IsValid()); })
229 Вызывает It("CreateViewBinding adds a binding visible via ListWidgetViewBindings", [this]() { TestNotNull(TEXT("WidgetBlueprint valid"), WidgetBlueprint); TestNotNull(TEXT("ViewModel valid"), ViewModel); if (!IsValid(WidgetBlueprint) || !IsValid(ViewModel) || !IsValid(ViewModel->SkeletonGeneratedClass)) { AddInfo(TEXT("Skipped: [Invalid test fixtures]")); return; } FString VM2Name = FString::Printf(TEXT("VM_BindDestList_%d"), TestCounter); UBlueprint* ViewModel2 = UMVVMToolset::CreateViewModel(VM2Name, MVVMToolSetTest::TestMountPoint, nullptr); if (!IsValid(ViewModel2) || !IsValid(ViewModel2->SkeletonGeneratedClass)) { AddInfo(TEXT("Skipped: [Could not create second ViewModel]")); return; } UMVVMToolset::AddViewModelProperty(ViewModel2, TEXT("Health"), TEXT("float"), TEXT("")); UMVVMToolset::AddViewModelToWidget(WidgetBlueprint, ViewModel2->SkeletonGeneratedClass); UMVVMToolset::CreateViewBinding( WidgetBlueprint, ViewModel->SkeletonGeneratedClass, TEXT("Health"), ViewModel2->SkeletonGeneratedClass, TEXT("Health"), NAME_None); TArray<FMVVMBlueprintViewBinding> Bindings = UMVVMToolset::ListWidgetViewBindings(WidgetBlueprint); TestEqual(TEXT("One binding exists after create"), Bindings.Num(), 1); })
259 Вызывает It("CreateViewBinding ID matches what ListWidgetViewBindings reports", [this]() { TestNotNull(TEXT("WidgetBlueprint valid"), WidgetBlueprint); TestNotNull(TEXT("ViewModel valid"), ViewModel); if (!IsValid(WidgetBlueprint) || !IsValid(ViewModel) || !IsValid(ViewModel->SkeletonGeneratedClass)) { AddInfo(TEXT("Skipped: [Invalid test fixtures]")); return; } FString VM2Name = FString::Printf(TEXT("VM_BindIdCheck_%d"), TestCounter); UBlueprint* ViewModel2 = UMVVMToolset::CreateViewModel(VM2Name, MVVMToolSetTest::TestMountPoint, nullptr); if (!IsValid(ViewModel2) || !IsValid(ViewModel2->SkeletonGeneratedClass)) { AddInfo(TEXT("Skipped: [Could not create second ViewModel]")); return; } UMVVMToolset::AddViewModelProperty(ViewModel2, TEXT("Health"), TEXT("float"), TEXT("")); UMVVMToolset::AddViewModelToWidget(WidgetBlueprint, ViewModel2->SkeletonGeneratedClass); FGuid CreatedId = UMVVMToolset::CreateViewBinding( WidgetBlueprint, ViewModel->SkeletonGeneratedClass, TEXT("Health"), ViewModel2->SkeletonGeneratedClass, TEXT("Health"), NAME_None); TArray<FMVVMBlueprintViewBinding> Bindings = UMVVMToolset::ListWidgetViewBindings(WidgetBlueprint); TestEqual(TEXT("One binding"), Bindings.Num(), 1); if (Bindings.Num() > 0) { TestEqual(TEXT("Binding IDs match"), Bindings[0].BindingId, CreatedId); } })
293 Вызывает It("Multiple CreateViewBinding calls each produce a unique binding", [this]() { TestNotNull(TEXT("WidgetBlueprint valid"), WidgetBlueprint); TestNotNull(TEXT("ViewModel valid"), ViewModel); if (!IsValid(WidgetBlueprint) || !IsValid(ViewModel) || !IsValid(ViewModel->SkeletonGeneratedClass)) { AddInfo(TEXT("Skipped: [Invalid test fixtures]")); return; } FString VM2Name = FString::Printf(TEXT("VM_BindUniq_%d"), TestCounter); UBlueprint* ViewModel2 = UMVVMToolset::CreateViewModel(VM2Name, MVVMToolSetTest::TestMountPoint, nullptr); if (!IsValid(ViewModel2) || !IsValid(ViewModel2->SkeletonGeneratedClass)) { AddInfo(TEXT("Skipped: [Could not create second ViewModel]")); return; } UMVVMToolset::AddViewModelProperty(ViewModel2, TEXT("Health"), TEXT("float"), TEXT("")); UMVVMToolset::AddViewModelToWidget(WidgetBlueprint, ViewModel2->SkeletonGeneratedClass); FGuid IdA = UMVVMToolset::CreateViewBinding( WidgetBlueprint, ViewModel->SkeletonGeneratedClass, TEXT("Health"), ViewModel2->SkeletonGeneratedClass, TEXT("Health"), NAME_None); FGuid IdB = UMVVMToolset::CreateViewBinding( WidgetBlueprint, ViewModel->SkeletonGeneratedClass, TEXT("Health"), ViewModel2->SkeletonGeneratedClass, TEXT("Health"), NAME_None); TestNotEqual(TEXT("Binding IDs are unique"), IdA, IdB); TArray<FMVVMBlueprintViewBinding> Bindings = UMVVMToolset::ListWidgetViewBindings(WidgetBlueprint); TestEqual(TEXT("Two bindings exist"), Bindings.Num(), 2); })
332 Вызывает It("RemoveWidgetViewBinding returns true and removes the binding", [this]() { TestNotNull(TEXT("WidgetBlueprint valid"), WidgetBlueprint); TestNotNull(TEXT("ViewModel valid"), ViewModel); if (!IsValid(WidgetBlueprint) || !IsValid(ViewModel) || !IsValid(ViewModel->SkeletonGeneratedClass)) { AddInfo(TEXT("Skipped: [Invalid test fixtures]")); return; } FString VM2Name = FString::Printf(TEXT("VM_RemoveTest_%d"), TestCounter); UBlueprint* ViewModel2 = UMVVMToolset::CreateViewModel(VM2Name, MVVMToolSetTest::TestMountPoint, nullptr); if (!IsValid(ViewModel2) || !IsValid(ViewModel2->SkeletonGeneratedClass)) { AddInfo(TEXT("Skipped: [Could not create second ViewModel]")); return; } UMVVMToolset::AddViewModelProperty(ViewModel2, TEXT("Health"), TEXT("float"), TEXT("")); UMVVMToolset::AddViewModelToWidget(WidgetBlueprint, ViewModel2->SkeletonGeneratedClass); FGuid BindingId = UMVVMToolset::CreateViewBinding( WidgetBlueprint, ViewModel->SkeletonGeneratedClass, TEXT("Health"), ViewModel2->SkeletonGeneratedClass, TEXT("Health"), NAME_None); bool bRemoved = UMVVMToolset::RemoveWidgetViewBinding(WidgetBlueprint, BindingId); TestTrue(TEXT("Remove returned true"), bRemoved); TArray<FMVVMBlueprintViewBinding> Bindings = UMVVMToolset::ListWidgetViewBindings(WidgetBlueprint); TestEqual(TEXT("Binding list is empty after remove"), Bindings.Num(), 0); })
365 Вызывает It("RemoveWidgetViewBinding removes only the targeted binding", [this]() { TestNotNull(TEXT("WidgetBlueprint valid"), WidgetBlueprint); TestNotNull(TEXT("ViewModel valid"), ViewModel); if (!IsValid(WidgetBlueprint) || !IsValid(ViewModel) || !IsValid(ViewModel->SkeletonGeneratedClass)) { AddInfo(TEXT("Skipped: [Invalid test fixtures]")); return; } FString VM2Name = FString::Printf(TEXT("VM_RemoveSelective_%d"), TestCounter); UBlueprint* ViewModel2 = UMVVMToolset::CreateViewModel(VM2Name, MVVMToolSetTest::TestMountPoint, nullptr); if (!IsValid(ViewModel2) || !IsValid(ViewModel2->SkeletonGeneratedClass)) { AddInfo(TEXT("Skipped: [Could not create second ViewModel]")); return; } UMVVMToolset::AddViewModelProperty(ViewModel2, TEXT("Health"), TEXT("float"), TEXT("")); UMVVMToolset::AddViewModelToWidget(WidgetBlueprint, ViewModel2->SkeletonGeneratedClass); FGuid IdA = UMVVMToolset::CreateViewBinding( WidgetBlueprint, ViewModel->SkeletonGeneratedClass, TEXT("Health"), ViewModel2->SkeletonGeneratedClass, TEXT("Health"), NAME_None); FGuid IdB = UMVVMToolset::CreateViewBinding( WidgetBlueprint, ViewModel->SkeletonGeneratedClass, TEXT("Health"), ViewModel2->SkeletonGeneratedClass, TEXT("Health"), NAME_None); UMVVMToolset::RemoveWidgetViewBinding(WidgetBlueprint, IdA); TArray<FMVVMBlueprintViewBinding> Bindings = UMVVMToolset::ListWidgetViewBindings(WidgetBlueprint); TestEqual(TEXT("One binding remains"), Bindings.Num(), 1); if (Bindings.Num() > 0) { TestEqual(TEXT("Remaining binding is IdB"), Bindings[0].BindingId, IdB); } })
```

<a id="sym-334473"></a>

## END_DEFINE_SPEC::__anon85dd13e90102

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 22 · function

```
END_DEFINE_SPEC::__anon85dd13e90102()
```

Лямбда AST · строки 22–39

```
21 Захват лямбды — [this]
23 Вызывает MVVMToolSetTest::RegisterTestMountPoint()
24 Объявляет — FString ViewModelName = FString::Printf(TEXT("VM_WorkingPath_%d"), TestCounter);
25 Записывает в ViewModel значение UMVVMToolset::CreateViewModel(ViewModelName, MVVMToolSetTest::TestMountPoint, nullptr)
26 Объявляет — FString WidgetBlueprintName = FString::Printf(TEXT("WWidgetBlueprint_WorkingPath_%d"), TestCounter++);
27 Записывает в WidgetBlueprint значение MVVMToolSetTest::CreateTestWidgetBlueprintWithMVVM(WidgetBlueprintName)
29 Если (IsValid(WidgetBlueprint) && IsValid(ViewModel))
31   Вызывает UMVVMToolset::AddViewModelToWidget(WidgetBlueprint, ViewModel->SkeletonGeneratedClass)
34 Если (IsValid(ViewModel))
37   Вызывает UMVVMToolset::AddViewModelProperty(ViewModel, TEXT("Health"), TEXT("float"), TEXT(""))
```

<a id="sym-334474"></a>

## END_DEFINE_SPEC::__anon85dd13e90202

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 42 · function

```
END_DEFINE_SPEC::__anon85dd13e90202()
```

Лямбда AST · строки 42–46

```
41 Захват лямбды — [this]
43 Записывает в WidgetBlueprint значение nullptr
44 Записывает в ViewModel значение nullptr
45 Вызывает MVVMToolSetTest::UnregisterTestMountPoint()
```

<a id="sym-334475"></a>

## END_DEFINE_SPEC::__anon85dd13e90302

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 51 · function

```
END_DEFINE_SPEC::__anon85dd13e90302()
```

Лямбда AST · строки 51–53

```
50 Захват лямбды — [this]
52 Вызывает TestNotNull(TEXT("ViewModel created"), ViewModel)
```

<a id="sym-334476"></a>

## END_DEFINE_SPEC::__anon85dd13e90402

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 56 · function

```
END_DEFINE_SPEC::__anon85dd13e90402()
```

Лямбда AST · строки 56–60

```
55 Захват лямбды — [this]
57 Объявляет — FString Name = FString::Printf(TEXT("VM_CustomParent_%d"), TestCounter);
58 Объявляет — UBlueprint* CustomViewModel = UMVVMToolset::CreateViewModel(Name, MVVMToolSetTest::TestMountPoint, UMVVMTestBaseViewModel::StaticClass());
59 Вызывает TestNotNull(TEXT("ViewModel created with custom parent"), CustomViewModel)
```

<a id="sym-334477"></a>

## END_DEFINE_SPEC::__anon85dd13e90502

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 65 · function

```
END_DEFINE_SPEC::__anon85dd13e90502()
```

Лямбда AST · строки 65–75

```
64 Захват лямбды — [this]
66 Вызывает TestNotNull(TEXT("ViewModel valid"), ViewModel)
67 Если (!IsValid(ViewModel))
69   Вызывает AddInfo(TEXT("Skipped: [Invalid Test ViewModel Blueprint]"))
70   Завершает вызов без значения
73 Объявляет — bool bAdded = UMVVMToolset::AddViewModelProperty(ViewModel, TEXT("Stamina"), TEXT("float"), TEXT(""));
74 Вызывает TestTrue(TEXT("Property added"), bAdded)
```

<a id="sym-334478"></a>

## END_DEFINE_SPEC::__anon85dd13e90602

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 78 · function

```
END_DEFINE_SPEC::__anon85dd13e90602()
```

Лямбда AST · строки 78–88

```
77 Захват лямбды — [this]
79 Вызывает TestNotNull(TEXT("ViewModel valid"), ViewModel)
80 Если (!IsValid(ViewModel))
82   Вызывает AddInfo(TEXT("Skipped: [Invalid Test ViewModel Blueprint]"))
83   Завершает вызов без значения
86 Объявляет — bool bAdded = UMVVMToolset::AddViewModelProperty(ViewModel, TEXT("bIsAlive"), TEXT("bool"), TEXT("true"));
87 Вызывает TestTrue(TEXT("Bool property added"), bAdded)
```

<a id="sym-334479"></a>

## END_DEFINE_SPEC::__anon85dd13e90702

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 91 · function

```
END_DEFINE_SPEC::__anon85dd13e90702()
```

Лямбда AST · строки 91–103

```
90 Захват лямбды — [this]
92 Вызывает TestNotNull(TEXT("ViewModel valid"), ViewModel)
93 Если (!IsValid(ViewModel))
95   Вызывает AddInfo(TEXT("Skipped: [Invalid Test ViewModel Blueprint]"))
96   Завершает вызов без значения
99 Объявляет — bool bFirst = UMVVMToolset::AddViewModelProperty(ViewModel, TEXT("Stamina"), TEXT("float"), TEXT(""));
100 Объявляет — bool bSecond = UMVVMToolset::AddViewModelProperty(ViewModel, TEXT("Shield"), TEXT("float"), TEXT(""));
101 Вызывает TestTrue(TEXT("First property added"), bFirst)
102 Вызывает TestTrue(TEXT("Second property added"), bSecond)
```

<a id="sym-334480"></a>

## END_DEFINE_SPEC::__anon85dd13e90802

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 108 · function

```
END_DEFINE_SPEC::__anon85dd13e90802()
```

Лямбда AST · строки 108–111

```
107 Захват лямбды — [this]
109 Объявляет — TArray<UClass*> ViewModels = UMVVMToolset::ListViewModels(MVVMToolSetTest::TestMountPoint);
110 Вызывает TestTrue(TEXT("At least one ViewModel found"), ViewModels.Num() > 0)
```

<a id="sym-334481"></a>

## END_DEFINE_SPEC::__anon85dd13e90902

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 114 · function

```
END_DEFINE_SPEC::__anon85dd13e90902()
```

Лямбда AST · строки 114–117

```
113 Захват лямбды — [this]
115 Объявляет — TArray<UClass*> ViewModels = UMVVMToolset::ListViewModels(TEXT(""));
116 Вызывает TestTrue(TEXT("Non-empty result with empty search path"), ViewModels.Num() > 0)
```

<a id="sym-334482"></a>

## END_DEFINE_SPEC::__anon85dd13e90a02

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 120 · function

```
END_DEFINE_SPEC::__anon85dd13e90a02()
```

Лямбда AST · строки 120–123

```
119 Захват лямбды — [this]
121 Объявляет — TArray<UClass*> ViewModels = UMVVMToolset::ListViewModels(TEXT(""));
122 Вызывает TestTrue(TEXT("Native ViewModel class in results"), ViewModels.Contains(UMVVMTestBaseViewModel::StaticClass()))
```

<a id="sym-334483"></a>

## END_DEFINE_SPEC::__anon85dd13e90b02

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 128 · function

```
END_DEFINE_SPEC::__anon85dd13e90b02()
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — [this]
129 Вызывает TestNotNull(TEXT("Widget WidgetBlueprint created"), WidgetBlueprint)
```

<a id="sym-334484"></a>

## END_DEFINE_SPEC::__anon85dd13e90c02

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 135 · function

```
END_DEFINE_SPEC::__anon85dd13e90c02()
```

Лямбда AST · строки 135–146

```
134 Захват лямбды — [this]
136 Вызывает TestNotNull(TEXT("WidgetBlueprint valid"), WidgetBlueprint)
137 Если (!IsValid(WidgetBlueprint))
139   Вызывает AddInfo(TEXT("Skipped: [Invalid Test Widget Blueprint]"))
140   Завершает вызов без значения
144 Объявляет — TArray<UClass*> ViewModels = UMVVMToolset::ListWidgetViewModels(WidgetBlueprint);
145 Вызывает TestTrue(TEXT("ViewModel visible on widget"), ViewModels.Num() > 0)
```

<a id="sym-334485"></a>

## END_DEFINE_SPEC::__anon85dd13e90d02

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 149 · function

```
END_DEFINE_SPEC::__anon85dd13e90d02()
```

Лямбда AST · строки 149–163

```
148 Захват лямбды — [this]
150 Объявляет — FString FreshName = FString::Printf(TEXT("WWidgetBlueprint_NoVM_%d"), TestCounter);
151 Объявляет — UWidgetBlueprint* FreshWidget = MVVMToolSetTest::CreateTestWidgetBlueprintWithMVVM(FreshName);
152 Вызывает TestNotNull(TEXT("Fresh widget created"), FreshWidget)
153 Если (!IsValid(FreshWidget))
155   Вызывает AddInfo(TEXT("Skipped: [Could not create fresh widget]"))
156   Завершает вызов без значения
159 Вызывает UMVVMToolset::AddViewModelToWidget(FreshWidget, UMVVMTestBaseViewModel::StaticClass())
161 Объявляет — TArray<UClass*> ViewModels = UMVVMToolset::ListWidgetViewModels(FreshWidget);
162 Вызывает TestTrue(TEXT("Native ViewModel on fresh widget"), ViewModels.Contains(UMVVMTestBaseViewModel::StaticClass()))
```

<a id="sym-334486"></a>

## END_DEFINE_SPEC::__anon85dd13e90e02

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 169 · function

```
END_DEFINE_SPEC::__anon85dd13e90e02()
```

Лямбда AST · строки 169–181

```
168 Захват лямбды — [this]
170 Объявляет — FString FreshName = FString::Printf(TEXT("WWidgetBlueprint_NoVM_%d"), TestCounter);
171 Объявляет — UWidgetBlueprint* FreshWidget = MVVMToolSetTest::CreateTestWidgetBlueprintWithMVVM(FreshName);
172 Вызывает TestNotNull(TEXT("Fresh widget created"), FreshWidget)
173 Если (!IsValid(FreshWidget))
175   Вызывает AddInfo(TEXT("Skipped: [Could not create fresh widget]"))
176   Завершает вызов без значения
179 Объявляет — TArray<UClass*> ViewModels = UMVVMToolset::ListWidgetViewModels(FreshWidget);
180 Вызывает TestEqual(TEXT("No ViewModels on fresh widget"), ViewModels.Num(), 0)
```

<a id="sym-334487"></a>

## END_DEFINE_SPEC::__anon85dd13e90f02

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 186 · function

```
END_DEFINE_SPEC::__anon85dd13e90f02()
```

Лямбда AST · строки 186–196

```
185 Захват лямбды — [this]
187 Вызывает TestNotNull(TEXT("WidgetBlueprint valid"), WidgetBlueprint)
188 Если (!IsValid(WidgetBlueprint))
190   Вызывает AddInfo(TEXT("Skipped: [Invalid Test Widget Blueprint]"))
191   Завершает вызов без значения
194 Объявляет — TArray<FMVVMBlueprintViewBinding> Bindings = UMVVMToolset::ListWidgetViewBindings(WidgetBlueprint);
195 Вызывает TestEqual(TEXT("No bindings on fresh blueprint"), Bindings.Num(), 0)
```

<a id="sym-334488"></a>

## END_DEFINE_SPEC::__anon85dd13e91002

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 201 · function

```
END_DEFINE_SPEC::__anon85dd13e91002()
```

Лямбда AST · строки 201–227

```
200 Захват лямбды — [this]
202 Вызывает TestNotNull(TEXT("WidgetBlueprint valid"), WidgetBlueprint)
203 Вызывает TestNotNull(TEXT("ViewModel valid"), ViewModel)
204 Если (!IsValid(WidgetBlueprint) || !IsValid(ViewModel) || !IsValid(ViewModel->SkeletonGeneratedClass))
206   Вызывает AddInfo(TEXT("Skipped: [Invalid test fixtures]"))
207   Завершает вызов без значения
210 Объявляет — FString VM2Name = FString::Printf(TEXT("VM_BindDest_%d"), TestCounter);
211 Объявляет — UBlueprint* ViewModel2 = UMVVMToolset::CreateViewModel(VM2Name, MVVMToolSetTest::TestMountPoint, nullptr);
212 Если (!IsValid(ViewModel2) || !IsValid(ViewModel2->SkeletonGeneratedClass))
214   Вызывает AddInfo(TEXT("Skipped: [Could not create second ViewModel]"))
215   Завершает вызов без значения
218 Вызывает UMVVMToolset::AddViewModelProperty(ViewModel2, TEXT("Health"), TEXT("float"), TEXT(""))
219 Вызывает UMVVMToolset::AddViewModelToWidget(WidgetBlueprint, ViewModel2->SkeletonGeneratedClass)
221 Объявляет — FGuid BindingId = UMVVMToolset::CreateViewBinding( WidgetBlueprint, ViewModel->SkeletonGeneratedClass, TEXT("Health"), ViewModel2->SkeletonGeneratedClass, TEXT("Health"), NAME_None);
226 Вызывает TestTrue(TEXT("Binding GUID is valid"), BindingId.IsValid())
```

<a id="sym-334489"></a>

## END_DEFINE_SPEC::__anon85dd13e91102

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 230 · function

```
END_DEFINE_SPEC::__anon85dd13e91102()
```

Лямбда AST · строки 230–257

```
229 Захват лямбды — [this]
231 Вызывает TestNotNull(TEXT("WidgetBlueprint valid"), WidgetBlueprint)
232 Вызывает TestNotNull(TEXT("ViewModel valid"), ViewModel)
233 Если (!IsValid(WidgetBlueprint) || !IsValid(ViewModel) || !IsValid(ViewModel->SkeletonGeneratedClass))
235   Вызывает AddInfo(TEXT("Skipped: [Invalid test fixtures]"))
236   Завершает вызов без значения
239 Объявляет — FString VM2Name = FString::Printf(TEXT("VM_BindDestList_%d"), TestCounter);
240 Объявляет — UBlueprint* ViewModel2 = UMVVMToolset::CreateViewModel(VM2Name, MVVMToolSetTest::TestMountPoint, nullptr);
241 Если (!IsValid(ViewModel2) || !IsValid(ViewModel2->SkeletonGeneratedClass))
243   Вызывает AddInfo(TEXT("Skipped: [Could not create second ViewModel]"))
244   Завершает вызов без значения
246 Вызывает UMVVMToolset::AddViewModelProperty(ViewModel2, TEXT("Health"), TEXT("float"), TEXT(""))
247 Вызывает UMVVMToolset::AddViewModelToWidget(WidgetBlueprint, ViewModel2->SkeletonGeneratedClass)
249 Вызывает UMVVMToolset::CreateViewBinding( WidgetBlueprint, ViewModel->SkeletonGeneratedClass, TEXT("Health"), ViewModel2->SkeletonGeneratedClass, TEXT("Health"), NAME_None)
255 Объявляет — TArray<FMVVMBlueprintViewBinding> Bindings = UMVVMToolset::ListWidgetViewBindings(WidgetBlueprint);
256 Вызывает TestEqual(TEXT("One binding exists after create"), Bindings.Num(), 1)
```

<a id="sym-334490"></a>

## END_DEFINE_SPEC::__anon85dd13e91202

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 260 · function

```
END_DEFINE_SPEC::__anon85dd13e91202()
```

Лямбда AST · строки 260–291

```
259 Захват лямбды — [this]
261 Вызывает TestNotNull(TEXT("WidgetBlueprint valid"), WidgetBlueprint)
262 Вызывает TestNotNull(TEXT("ViewModel valid"), ViewModel)
263 Если (!IsValid(WidgetBlueprint) || !IsValid(ViewModel) || !IsValid(ViewModel->SkeletonGeneratedClass))
265   Вызывает AddInfo(TEXT("Skipped: [Invalid test fixtures]"))
266   Завершает вызов без значения
269 Объявляет — FString VM2Name = FString::Printf(TEXT("VM_BindIdCheck_%d"), TestCounter);
270 Объявляет — UBlueprint* ViewModel2 = UMVVMToolset::CreateViewModel(VM2Name, MVVMToolSetTest::TestMountPoint, nullptr);
271 Если (!IsValid(ViewModel2) || !IsValid(ViewModel2->SkeletonGeneratedClass))
273   Вызывает AddInfo(TEXT("Skipped: [Could not create second ViewModel]"))
274   Завершает вызов без значения
276 Вызывает UMVVMToolset::AddViewModelProperty(ViewModel2, TEXT("Health"), TEXT("float"), TEXT(""))
277 Вызывает UMVVMToolset::AddViewModelToWidget(WidgetBlueprint, ViewModel2->SkeletonGeneratedClass)
279 Объявляет — FGuid CreatedId = UMVVMToolset::CreateViewBinding( WidgetBlueprint, ViewModel->SkeletonGeneratedClass, TEXT("Health"), ViewModel2->SkeletonGeneratedClass, TEXT("Health"), NAME_None);
285 Объявляет — TArray<FMVVMBlueprintViewBinding> Bindings = UMVVMToolset::ListWidgetViewBindings(WidgetBlueprint);
286 Вызывает TestEqual(TEXT("One binding"), Bindings.Num(), 1)
287 Если (Bindings.Num() > 0)
289   Вызывает TestEqual(TEXT("Binding IDs match"), Bindings[0].BindingId, CreatedId)
```

<a id="sym-334491"></a>

## END_DEFINE_SPEC::__anon85dd13e91302

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 294 · function

```
END_DEFINE_SPEC::__anon85dd13e91302()
```

Лямбда AST · строки 294–328

```
293 Захват лямбды — [this]
295 Вызывает TestNotNull(TEXT("WidgetBlueprint valid"), WidgetBlueprint)
296 Вызывает TestNotNull(TEXT("ViewModel valid"), ViewModel)
297 Если (!IsValid(WidgetBlueprint) || !IsValid(ViewModel) || !IsValid(ViewModel->SkeletonGeneratedClass))
299   Вызывает AddInfo(TEXT("Skipped: [Invalid test fixtures]"))
300   Завершает вызов без значения
303 Объявляет — FString VM2Name = FString::Printf(TEXT("VM_BindUniq_%d"), TestCounter);
304 Объявляет — UBlueprint* ViewModel2 = UMVVMToolset::CreateViewModel(VM2Name, MVVMToolSetTest::TestMountPoint, nullptr);
305 Если (!IsValid(ViewModel2) || !IsValid(ViewModel2->SkeletonGeneratedClass))
307   Вызывает AddInfo(TEXT("Skipped: [Could not create second ViewModel]"))
308   Завершает вызов без значения
310 Вызывает UMVVMToolset::AddViewModelProperty(ViewModel2, TEXT("Health"), TEXT("float"), TEXT(""))
311 Вызывает UMVVMToolset::AddViewModelToWidget(WidgetBlueprint, ViewModel2->SkeletonGeneratedClass)
313 Объявляет — FGuid IdA = UMVVMToolset::CreateViewBinding( WidgetBlueprint, ViewModel->SkeletonGeneratedClass, TEXT("Health"), ViewModel2->SkeletonGeneratedClass, TEXT("Health"), NAME_None);
318 Объявляет — FGuid IdB = UMVVMToolset::CreateViewBinding( WidgetBlueprint, ViewModel->SkeletonGeneratedClass, TEXT("Health"), ViewModel2->SkeletonGeneratedClass, TEXT("Health"), NAME_None);
324 Вызывает TestNotEqual(TEXT("Binding IDs are unique"), IdA, IdB)
326 Объявляет — TArray<FMVVMBlueprintViewBinding> Bindings = UMVVMToolset::ListWidgetViewBindings(WidgetBlueprint);
327 Вызывает TestEqual(TEXT("Two bindings exist"), Bindings.Num(), 2)
```

<a id="sym-334492"></a>

## END_DEFINE_SPEC::__anon85dd13e91402

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 333 · function

```
END_DEFINE_SPEC::__anon85dd13e91402()
```

Лямбда AST · строки 333–363

```
332 Захват лямбды — [this]
334 Вызывает TestNotNull(TEXT("WidgetBlueprint valid"), WidgetBlueprint)
335 Вызывает TestNotNull(TEXT("ViewModel valid"), ViewModel)
336 Если (!IsValid(WidgetBlueprint) || !IsValid(ViewModel) || !IsValid(ViewModel->SkeletonGeneratedClass))
338   Вызывает AddInfo(TEXT("Skipped: [Invalid test fixtures]"))
339   Завершает вызов без значения
342 Объявляет — FString VM2Name = FString::Printf(TEXT("VM_RemoveTest_%d"), TestCounter);
343 Объявляет — UBlueprint* ViewModel2 = UMVVMToolset::CreateViewModel(VM2Name, MVVMToolSetTest::TestMountPoint, nullptr);
344 Если (!IsValid(ViewModel2) || !IsValid(ViewModel2->SkeletonGeneratedClass))
346   Вызывает AddInfo(TEXT("Skipped: [Could not create second ViewModel]"))
347   Завершает вызов без значения
349 Вызывает UMVVMToolset::AddViewModelProperty(ViewModel2, TEXT("Health"), TEXT("float"), TEXT(""))
350 Вызывает UMVVMToolset::AddViewModelToWidget(WidgetBlueprint, ViewModel2->SkeletonGeneratedClass)
352 Объявляет — FGuid BindingId = UMVVMToolset::CreateViewBinding( WidgetBlueprint, ViewModel->SkeletonGeneratedClass, TEXT("Health"), ViewModel2->SkeletonGeneratedClass, TEXT("Health"), NAME_None);
358 Объявляет — bool bRemoved = UMVVMToolset::RemoveWidgetViewBinding(WidgetBlueprint, BindingId);
359 Вызывает TestTrue(TEXT("Remove returned true"), bRemoved)
361 Объявляет — TArray<FMVVMBlueprintViewBinding> Bindings = UMVVMToolset::ListWidgetViewBindings(WidgetBlueprint);
362 Вызывает TestEqual(TEXT("Binding list is empty after remove"), Bindings.Num(), 0)
```

<a id="sym-334493"></a>

## END_DEFINE_SPEC::__anon85dd13e91502

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 366 · function

```
END_DEFINE_SPEC::__anon85dd13e91502()
```

Лямбда AST · строки 366–404

```
365 Захват лямбды — [this]
367 Вызывает TestNotNull(TEXT("WidgetBlueprint valid"), WidgetBlueprint)
368 Вызывает TestNotNull(TEXT("ViewModel valid"), ViewModel)
369 Если (!IsValid(WidgetBlueprint) || !IsValid(ViewModel) || !IsValid(ViewModel->SkeletonGeneratedClass))
371   Вызывает AddInfo(TEXT("Skipped: [Invalid test fixtures]"))
372   Завершает вызов без значения
375 Объявляет — FString VM2Name = FString::Printf(TEXT("VM_RemoveSelective_%d"), TestCounter);
376 Объявляет — UBlueprint* ViewModel2 = UMVVMToolset::CreateViewModel(VM2Name, MVVMToolSetTest::TestMountPoint, nullptr);
377 Если (!IsValid(ViewModel2) || !IsValid(ViewModel2->SkeletonGeneratedClass))
379   Вызывает AddInfo(TEXT("Skipped: [Could not create second ViewModel]"))
380   Завершает вызов без значения
382 Вызывает UMVVMToolset::AddViewModelProperty(ViewModel2, TEXT("Health"), TEXT("float"), TEXT(""))
383 Вызывает UMVVMToolset::AddViewModelToWidget(WidgetBlueprint, ViewModel2->SkeletonGeneratedClass)
385 Объявляет — FGuid IdA = UMVVMToolset::CreateViewBinding( WidgetBlueprint, ViewModel->SkeletonGeneratedClass, TEXT("Health"), ViewModel2->SkeletonGeneratedClass, TEXT("Health"), NAME_None);
390 Объявляет — FGuid IdB = UMVVMToolset::CreateViewBinding( WidgetBlueprint, ViewModel->SkeletonGeneratedClass, TEXT("Health"), ViewModel2->SkeletonGeneratedClass, TEXT("Health"), NAME_None);
396 Вызывает UMVVMToolset::RemoveWidgetViewBinding(WidgetBlueprint, IdA)
398 Объявляет — TArray<FMVVMBlueprintViewBinding> Bindings = UMVVMToolset::ListWidgetViewBindings(WidgetBlueprint);
399 Вызывает TestEqual(TEXT("One binding remains"), Bindings.Num(), 1)
400 Если (Bindings.Num() > 0)
402   Вызывает TestEqual(TEXT("Remaining binding is IdB"), Bindings[0].BindingId, IdB)
```

<a id="sym-334494"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 414 · function

```
END_DEFINE_SPEC(FMVVMTest_Errors)
```

Границы Ctags · строки 414–574

```
418 Вызывает BeforeEach([this]() { MVVMToolSetTest::RegisterTestMountPoint(); })
423 Вызывает AfterEach([this]() { MVVMToolSetTest::UnregisterTestMountPoint(); })
430 Вызывает It("CreateViewModel with invalid package path returns null", [this]() { UBlueprint* BadVM = UMVVMToolset::CreateViewModel(TEXT("VM_Bad"), TEXT("not_a_valid/path!"), nullptr); TestNull(TEXT("Null on invalid path"), BadVM); })
436 Вызывает It("CreateViewModel with non-ViewModel parent class returns null", [this]() { UBlueprint* BadVM = UMVVMToolset::CreateViewModel(TEXT("VM_BadParent"), MVVMToolSetTest::TestMountPoint, UObject::StaticClass()); TestNull(TEXT("Null on incompatible parent"), BadVM); })
444 Вызывает It("AddViewModelProperty with null ViewModel returns false", [this]() { bool bAdded = UMVVMToolset::AddViewModelProperty(nullptr, TEXT("Prop"), TEXT("float"), TEXT("")); TestFalse(TEXT("False on null ViewModel"), bAdded); })
450 Вызывает It("AddViewModelProperty with invalid type string returns false", [this]() { FString ViewModelName = FString::Printf(TEXT("VM_InvalidType_%d"), TestCounter++); UBlueprint* ViewModel = UMVVMToolset::CreateViewModel(ViewModelName, MVVMToolSetTest::TestMountPoint, nullptr); if (!IsValid(ViewModel)) { AddInfo(TEXT("Skipped: [Invalid Test ViewModel Blueprint]")); return; } bool bAdded = UMVVMToolset::AddViewModelProperty(ViewModel, TEXT("Prop"), TEXT("not_a_valid_type"), TEXT("")); TestFalse(TEXT("False on invalid type string"), bAdded); })
464 Вызывает It("AddViewModelProperty with duplicate name returns false", [this]() { FString ViewModelName = FString::Printf(TEXT("VM_Duplicate_Property_%d"), TestCounter++); UBlueprint* ViewModel = UMVVMToolset::CreateViewModel(ViewModelName, MVVMToolSetTest::TestMountPoint, nullptr); if (!IsValid(ViewModel)) { AddInfo(TEXT("Skipped: [Invalid Test ViewModel Blueprint]")); return; } UMVVMToolset::AddViewModelProperty(ViewModel, TEXT("Health"), TEXT("float"), TEXT("")); bool bDuplicate = UMVVMToolset::AddViewModelProperty(ViewModel, TEXT("Health"), TEXT("float"), TEXT("")); TestFalse(TEXT("Duplicate property name rejected"), bDuplicate); })
481 Вызывает It("AddViewModelToWidget with null widget does not crash", [this]() { FString ViewModelName = FString::Printf(TEXT("VM_NullWidget_%d"), TestCounter++); UBlueprint* ViewModel = UMVVMToolset::CreateViewModel(ViewModelName, MVVMToolSetTest::TestMountPoint, nullptr); if (!IsValid(ViewModel)) { AddInfo(TEXT("Skipped: [Invalid Test ViewModel Blueprint]")); return; } UMVVMToolset::AddViewModelToWidget(nullptr, ViewModel->SkeletonGeneratedClass); // No assert — just verifying no crash. ListWidgetViewModels(nullptr) handled separately. TestTrue(TEXT("No crash on null widget"), true); })
496 Вызывает It("AddViewModelToWidget with null class does not crash", [this]() { FString WidgetBlueprintName = FString::Printf(TEXT("WWidgetBlueprint_NullClass_%d"), TestCounter++); UWidgetBlueprint* LocalWidgetBlueprint = MVVMToolSetTest::CreateTestWidgetBlueprintWithMVVM(WidgetBlueprintName); TestNotNull(TEXT("WidgetBlueprint created"), LocalWidgetBlueprint); if (!IsValid(LocalWidgetBlueprint)) { return; } UMVVMToolset::AddViewModelToWidget(LocalWidgetBlueprint, nullptr); TArray<UClass*> ViewModels = UMVVMToolset::ListWidgetViewModels(LocalWidgetBlueprint); TestEqual(TEXT("No ViewModel added with null class"), ViewModels.Num(), 0); })
513 Вызывает It("ListWidgetViewModels with null widget returns empty array", [this]() { TArray<UClass*> ViewModels = UMVVMToolset::ListWidgetViewModels(nullptr); TestEqual(TEXT("Empty on null widget"), ViewModels.Num(), 0); })
521 Вызывает It("ListWidgetViewBindings with null widget returns empty array", [this]() { TArray<FMVVMBlueprintViewBinding> Bindings = UMVVMToolset::ListWidgetViewBindings(nullptr); TestEqual(TEXT("Empty on null widget"), Bindings.Num(), 0); })
529 Вызывает It("CreateViewBinding with null widget returns invalid GUID", [this]() { FGuid BindingId = UMVVMToolset::CreateViewBinding(nullptr, nullptr, TEXT("Health"), nullptr, TEXT("Health"), NAME_None); TestFalse(TEXT("Invalid GUID on null widget"), BindingId.IsValid()); })
535 Вызывает It("CreateViewBinding with unresolvable property path returns invalid GUID", [this]() { FString WidgetBlueprintName = FString::Printf(TEXT("WWidgetBlueprint_BadPath_%d"), TestCounter++); UWidgetBlueprint* LocalWidgetBlueprint = MVVMToolSetTest::CreateTestWidgetBlueprintWithMVVM(WidgetBlueprintName); TestNotNull(TEXT("WidgetBlueprint created"), LocalWidgetBlueprint); if (!IsValid(LocalWidgetBlueprint)) { return; } FGuid BindingId = UMVVMToolset::CreateViewBinding( LocalWidgetBlueprint, nullptr, TEXT("__NoSuchProperty"), nullptr, TEXT("__NoSuchProperty"), NAME_None); TestFalse(TEXT("Invalid GUID on unresolvable path"), BindingId.IsValid()); })
555 Вызывает It("RemoveWidgetViewBinding with bogus binding ID returns false", [this]() { FString WidgetBlueprintName = FString::Printf(TEXT("WWidgetBlueprint_RemoveErr_%d"), TestCounter++); UWidgetBlueprint* LocalWidgetBlueprint = MVVMToolSetTest::CreateTestWidgetBlueprintWithMVVM(WidgetBlueprintName); TestNotNull(TEXT("WidgetBlueprint created"), LocalWidgetBlueprint); if (!IsValid(LocalWidgetBlueprint)) { return; } bool bRemoved = UMVVMToolset::RemoveWidgetViewBinding(LocalWidgetBlueprint, FGuid::NewGuid()); TestFalse(TEXT("False on bogus binding ID"), bRemoved); })
569 Вызывает It("RemoveWidgetViewBinding with null widget returns false", [this]() { bool bRemoved = UMVVMToolset::RemoveWidgetViewBinding(nullptr, FGuid::NewGuid()); TestFalse(TEXT("False on null widget"), bRemoved); })
```

<a id="sym-334495"></a>

## END_DEFINE_SPEC::__anon85dd13e91602

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 419 · function

```
END_DEFINE_SPEC::__anon85dd13e91602()
```

Лямбда AST · строки 419–421

```
418 Захват лямбды — [this]
420 Вызывает MVVMToolSetTest::RegisterTestMountPoint()
```

<a id="sym-334496"></a>

## END_DEFINE_SPEC::__anon85dd13e91702

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 424 · function

```
END_DEFINE_SPEC::__anon85dd13e91702()
```

Лямбда AST · строки 424–426

```
423 Захват лямбды — [this]
425 Вызывает MVVMToolSetTest::UnregisterTestMountPoint()
```

<a id="sym-334497"></a>

## END_DEFINE_SPEC::__anon85dd13e91802

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 431 · function

```
END_DEFINE_SPEC::__anon85dd13e91802()
```

Лямбда AST · строки 431–434

```
430 Захват лямбды — [this]
432 Объявляет — UBlueprint* BadVM = UMVVMToolset::CreateViewModel(TEXT("VM_Bad"), TEXT("not_a_valid/path!"), nullptr);
433 Вызывает TestNull(TEXT("Null on invalid path"), BadVM)
```

<a id="sym-334498"></a>

## END_DEFINE_SPEC::__anon85dd13e91902

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 437 · function

```
END_DEFINE_SPEC::__anon85dd13e91902()
```

Лямбда AST · строки 437–440

```
436 Захват лямбды — [this]
438 Объявляет — UBlueprint* BadVM = UMVVMToolset::CreateViewModel(TEXT("VM_BadParent"), MVVMToolSetTest::TestMountPoint, UObject::StaticClass());
439 Вызывает TestNull(TEXT("Null on incompatible parent"), BadVM)
```

<a id="sym-334499"></a>

## END_DEFINE_SPEC::__anon85dd13e91a02

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 445 · function

```
END_DEFINE_SPEC::__anon85dd13e91a02()
```

Лямбда AST · строки 445–448

```
444 Захват лямбды — [this]
446 Объявляет — bool bAdded = UMVVMToolset::AddViewModelProperty(nullptr, TEXT("Prop"), TEXT("float"), TEXT(""));
447 Вызывает TestFalse(TEXT("False on null ViewModel"), bAdded)
```

<a id="sym-334500"></a>

## END_DEFINE_SPEC::__anon85dd13e91b02

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 451 · function

```
END_DEFINE_SPEC::__anon85dd13e91b02()
```

Лямбда AST · строки 451–462

```
450 Захват лямбды — [this]
452 Объявляет — FString ViewModelName = FString::Printf(TEXT("VM_InvalidType_%d"), TestCounter++);
453 Объявляет — UBlueprint* ViewModel = UMVVMToolset::CreateViewModel(ViewModelName, MVVMToolSetTest::TestMountPoint, nullptr);
454 Если (!IsValid(ViewModel))
456   Вызывает AddInfo(TEXT("Skipped: [Invalid Test ViewModel Blueprint]"))
457   Завершает вызов без значения
460 Объявляет — bool bAdded = UMVVMToolset::AddViewModelProperty(ViewModel, TEXT("Prop"), TEXT("not_a_valid_type"), TEXT(""));
461 Вызывает TestFalse(TEXT("False on invalid type string"), bAdded)
```

<a id="sym-334501"></a>

## END_DEFINE_SPEC::__anon85dd13e91c02

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 465 · function

```
END_DEFINE_SPEC::__anon85dd13e91c02()
```

Лямбда AST · строки 465–477

```
464 Захват лямбды — [this]
466 Объявляет — FString ViewModelName = FString::Printf(TEXT("VM_Duplicate_Property_%d"), TestCounter++);
467 Объявляет — UBlueprint* ViewModel = UMVVMToolset::CreateViewModel(ViewModelName, MVVMToolSetTest::TestMountPoint, nullptr);
468 Если (!IsValid(ViewModel))
470   Вызывает AddInfo(TEXT("Skipped: [Invalid Test ViewModel Blueprint]"))
471   Завершает вызов без значения
474 Вызывает UMVVMToolset::AddViewModelProperty(ViewModel, TEXT("Health"), TEXT("float"), TEXT(""))
475 Объявляет — bool bDuplicate = UMVVMToolset::AddViewModelProperty(ViewModel, TEXT("Health"), TEXT("float"), TEXT(""));
476 Вызывает TestFalse(TEXT("Duplicate property name rejected"), bDuplicate)
```

<a id="sym-334502"></a>

## END_DEFINE_SPEC::__anon85dd13e91d02

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 482 · function

```
END_DEFINE_SPEC::__anon85dd13e91d02()
```

Лямбда AST · строки 482–494

```
481 Захват лямбды — [this]
483 Объявляет — FString ViewModelName = FString::Printf(TEXT("VM_NullWidget_%d"), TestCounter++);
484 Объявляет — UBlueprint* ViewModel = UMVVMToolset::CreateViewModel(ViewModelName, MVVMToolSetTest::TestMountPoint, nullptr);
485 Если (!IsValid(ViewModel))
487   Вызывает AddInfo(TEXT("Skipped: [Invalid Test ViewModel Blueprint]"))
488   Завершает вызов без значения
491 Вызывает UMVVMToolset::AddViewModelToWidget(nullptr, ViewModel->SkeletonGeneratedClass)
493 Вызывает TestTrue(TEXT("No crash on null widget"), true)
```

<a id="sym-334503"></a>

## END_DEFINE_SPEC::__anon85dd13e91e02

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 497 · function

```
END_DEFINE_SPEC::__anon85dd13e91e02()
```

Лямбда AST · строки 497–509

```
496 Захват лямбды — [this]
498 Объявляет — FString WidgetBlueprintName = FString::Printf(TEXT("WWidgetBlueprint_NullClass_%d"), TestCounter++);
499 Объявляет — UWidgetBlueprint* LocalWidgetBlueprint = MVVMToolSetTest::CreateTestWidgetBlueprintWithMVVM(WidgetBlueprintName);
500 Вызывает TestNotNull(TEXT("WidgetBlueprint created"), LocalWidgetBlueprint)
501 Если (!IsValid(LocalWidgetBlueprint))
503   Завершает вызов без значения
506 Вызывает UMVVMToolset::AddViewModelToWidget(LocalWidgetBlueprint, nullptr)
507 Объявляет — TArray<UClass*> ViewModels = UMVVMToolset::ListWidgetViewModels(LocalWidgetBlueprint);
508 Вызывает TestEqual(TEXT("No ViewModel added with null class"), ViewModels.Num(), 0)
```

<a id="sym-334504"></a>

## END_DEFINE_SPEC::__anon85dd13e91f02

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 514 · function

```
END_DEFINE_SPEC::__anon85dd13e91f02()
```

Лямбда AST · строки 514–517

```
513 Захват лямбды — [this]
515 Объявляет — TArray<UClass*> ViewModels = UMVVMToolset::ListWidgetViewModels(nullptr);
516 Вызывает TestEqual(TEXT("Empty on null widget"), ViewModels.Num(), 0)
```

<a id="sym-334505"></a>

## END_DEFINE_SPEC::__anon85dd13e92002

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 522 · function

```
END_DEFINE_SPEC::__anon85dd13e92002()
```

Лямбда AST · строки 522–525

```
521 Захват лямбды — [this]
523 Объявляет — TArray<FMVVMBlueprintViewBinding> Bindings = UMVVMToolset::ListWidgetViewBindings(nullptr);
524 Вызывает TestEqual(TEXT("Empty on null widget"), Bindings.Num(), 0)
```

<a id="sym-334506"></a>

## END_DEFINE_SPEC::__anon85dd13e92102

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 530 · function

```
END_DEFINE_SPEC::__anon85dd13e92102()
```

Лямбда AST · строки 530–533

```
529 Захват лямбды — [this]
531 Объявляет — FGuid BindingId = UMVVMToolset::CreateViewBinding(nullptr, nullptr, TEXT("Health"), nullptr, TEXT("Health"), NAME_None);
532 Вызывает TestFalse(TEXT("Invalid GUID on null widget"), BindingId.IsValid())
```

<a id="sym-334507"></a>

## END_DEFINE_SPEC::__anon85dd13e92202

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 536 · function

```
END_DEFINE_SPEC::__anon85dd13e92202()
```

Лямбда AST · строки 536–551

```
535 Захват лямбды — [this]
537 Объявляет — FString WidgetBlueprintName = FString::Printf(TEXT("WWidgetBlueprint_BadPath_%d"), TestCounter++);
538 Объявляет — UWidgetBlueprint* LocalWidgetBlueprint = MVVMToolSetTest::CreateTestWidgetBlueprintWithMVVM(WidgetBlueprintName);
539 Вызывает TestNotNull(TEXT("WidgetBlueprint created"), LocalWidgetBlueprint)
540 Если (!IsValid(LocalWidgetBlueprint))
542   Завершает вызов без значения
545 Объявляет — FGuid BindingId = UMVVMToolset::CreateViewBinding( LocalWidgetBlueprint, nullptr, TEXT("__NoSuchProperty"), nullptr, TEXT("__NoSuchProperty"), NAME_None);
550 Вызывает TestFalse(TEXT("Invalid GUID on unresolvable path"), BindingId.IsValid())
```

<a id="sym-334508"></a>

## END_DEFINE_SPEC::__anon85dd13e92302

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 556 · function

```
END_DEFINE_SPEC::__anon85dd13e92302()
```

Лямбда AST · строки 556–567

```
555 Захват лямбды — [this]
557 Объявляет — FString WidgetBlueprintName = FString::Printf(TEXT("WWidgetBlueprint_RemoveErr_%d"), TestCounter++);
558 Объявляет — UWidgetBlueprint* LocalWidgetBlueprint = MVVMToolSetTest::CreateTestWidgetBlueprintWithMVVM(WidgetBlueprintName);
559 Вызывает TestNotNull(TEXT("WidgetBlueprint created"), LocalWidgetBlueprint)
560 Если (!IsValid(LocalWidgetBlueprint))
562   Завершает вызов без значения
565 Объявляет — bool bRemoved = UMVVMToolset::RemoveWidgetViewBinding(LocalWidgetBlueprint, FGuid::NewGuid());
566 Вызывает TestFalse(TEXT("False on bogus binding ID"), bRemoved)
```

<a id="sym-334509"></a>

## END_DEFINE_SPEC::__anon85dd13e92402

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 570 · function

```
END_DEFINE_SPEC::__anon85dd13e92402()
```

Лямбда AST · строки 570–573

```
569 Захват лямбды — [this]
571 Объявляет — bool bRemoved = UMVVMToolset::RemoveWidgetViewBinding(nullptr, FGuid::NewGuid());
572 Вызывает TestFalse(TEXT("False on null widget"), bRemoved)
```

<a id="sym-334510"></a>

## FMVVMTest_Registration::RunTest

Plugins/Experimental/Toolsets/MVVMToolset/Source/MVVMToolset/Private/MVVMToolset/Tests/MVVMToolSetTest.cpp, строка 585 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMVVMTest_Registration,"AI.Toolsets.MVVM.Registration.ToolsetRegistered",MVVMToolSetTest::Flags)bool FMVVMTest_Registration::RunTest(const FString &)
```

AST · строки 585–590

```
587 Объявляет — FString Schemas = UToolsetRegistry::GetAllToolsetJsonSchemas();
588 Вызывает TestTrue(TEXT("MVVMToolset in registry"), Schemas.Contains(TEXT("MVVMToolset")))
589 Возвращает true
```

<a id="sym-334511"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Toolsets/MetaHumanGenerator/Source/Private/MetaHumanGenerator.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogMetaHumanGenerator)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-334512"></a>

## FMetaHumanGeneratorModule::StartupModule

Plugins/Experimental/Toolsets/MetaHumanGenerator/Source/Private/MetaHumanGenerator.cpp, строка 11 · function

```
void FMetaHumanGeneratorModule::StartupModule()
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-334513"></a>

## FMetaHumanGeneratorModule::ShutdownModule

Plugins/Experimental/Toolsets/MetaHumanGenerator/Source/Private/MetaHumanGenerator.cpp, строка 12 · function

```
void FMetaHumanGeneratorModule::ShutdownModule()
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-334514"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Toolsets/MetaHumanGenerator/Source/Private/MetaHumanGenerator.cpp, строка 14 · function

```
IMPLEMENT_MODULE(FMetaHumanGeneratorModule,MetaHumanGenerator)
```

Границы Ctags · строки 14–46

```
18 Если (!InCharacter)
20   Вызывает UE_LOG(LogMetaHumanGenerator, Error, TEXT("ResetNeckToBody: Invalid character (nullptr)"))
21   Завершает вызов без значения
24 Если (!GEditor)
26   Вызывает UE_LOG(LogMetaHumanGenerator, Error, TEXT("ResetNeckToBody: Editor is not available"))
27   Завершает вызов без значения
30 Объявляет — UMetaHumanCharacterEditorSubsystem *Subsystem = GEditor->GetEditorSubsystem<UMetaHumanCharacterEditorSubsystem>();
31 Если (!Subsystem)
33   Вызывает UE_LOG(LogMetaHumanGenerator, Error, TEXT("ResetNeckToBody: MetaHumanCharacterEditorSubsystem not available"))
34   Завершает вызов без значения
37 Объявляет — TSharedPtr<FMetaHumanCharacterIdentity::FState> NewState = Subsystem->CopyFaceState(InCharacter);
38 Если (!NewState)
40   Вызывает UE_LOG(LogMetaHumanGenerator, Error, TEXT("ResetNeckToBody: Failed to copy face state for character %s"), *InCharacter->GetName())
41   Завершает вызов без значения
44 Вызывает NewState->ResetNeckRegion()
45 Вызывает Subsystem->ApplyFaceState(InCharacter, NewState.ToSharedRef())
```

<a id="sym-334515"></a>

## UMetaHumanGeneratorSubsystemWrapper::IsOptionalContentInstalled

Plugins/Experimental/Toolsets/MetaHumanGenerator/Source/Private/MetaHumanGenerator.cpp, строка 48 · function

```
bool UMetaHumanGeneratorSubsystemWrapper::IsOptionalContentInstalled()
```

Возвращает результат FMetaHumanCharacterEditorModule::IsOptionalMetaHumanContentInstalled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает FMetaHumanCharacterEditorModule::IsOptionalMetaHumanContentInstalled()
```

<a id="sym-334516"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Toolsets/MetaHumanGenerator/Source/Public/MetaHumanGenerator.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMetaHumanGenerator,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-334517"></a>

## FMetaHumanGeneratorModule::StartupModule

Plugins/Experimental/Toolsets/MetaHumanGenerator/Source/Public/MetaHumanGenerator.h, строка 18 · prototype

```
void FMetaHumanGeneratorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0335.md#sym-334512)

<a id="sym-334518"></a>

## FMetaHumanGeneratorModule::ShutdownModule

Plugins/Experimental/Toolsets/MetaHumanGenerator/Source/Public/MetaHumanGenerator.h, строка 19 · prototype

```
void FMetaHumanGeneratorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0335.md#sym-334513)

<a id="sym-334519"></a>

## UMetaHumanGeneratorSubsystemWrapper::ResetNeckToBody

Plugins/Experimental/Toolsets/MetaHumanGenerator/Source/Public/MetaHumanGenerator.h, строка 29 · prototype

```
void UMetaHumanGeneratorSubsystemWrapper::ResetNeckToBody(UMetaHumanCharacter * InCharacter)
```

Реализация для этой записи пока не установлена.

<a id="sym-334520"></a>

## UMetaHumanGeneratorSubsystemWrapper::IsOptionalContentInstalled

Plugins/Experimental/Toolsets/MetaHumanGenerator/Source/Public/MetaHumanGenerator.h, строка 33 · prototype

```
bool UMetaHumanGeneratorSubsystemWrapper::IsOptionalContentInstalled()
```

[Разбор связанной реализации](symbols-0335.md#sym-334515)

<a id="sym-334521"></a>

## UNiagaraToolset::Error

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset.cpp, строка 11 · function

```
void UNiagaraToolset::Error(FText Error)
```

AST · строки 11–14

```
13 Вызывает UKismetSystemLibrary::RaiseScriptError(Error.ToString())
```

<a id="sym-334522"></a>

## UNiagaraToolset::Error

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset.cpp, строка 16 · function

```
void UNiagaraToolset::Error(FString Error)
```

Передаёт управление UKismetSystemLibrary::RaiseScriptError с аргументами Error. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает UKismetSystemLibrary::RaiseScriptError(Error)
```

<a id="sym-334523"></a>

## UNiagaraToolset::Error

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset.cpp, строка 21 · function

```
void UNiagaraToolset::Error(TArrayView<FText> Errors)
```

AST · строки 21–27

```
23 Перебор — for (FText& Err : Errors)
25   Вызывает UKismetSystemLibrary::RaiseScriptError(Err.ToString())
```

<a id="sym-334524"></a>

## UNiagaraToolset::ValidateSystem

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset.cpp, строка 29 · function

```
bool UNiagaraToolset::ValidateSystem(UNiagaraSystem * System)
```

AST · строки 29–37

```
31 Если (System == nullptr)
33   Вызывает Error(LOCTEXT("NullSystem", "System was null"))
34   Возвращает false
36 Возвращает true
```

<a id="sym-334525"></a>

## UNiagaraToolset::ValidateComponent

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset.cpp, строка 39 · function

```
bool UNiagaraToolset::ValidateComponent(UNiagaraComponent * Component)
```

AST · строки 39–47

```
41 Если (Component == nullptr)
43   Вызывает Error(LOCTEXT("NullComponent", "Component was null"))
44   Возвращает false
46 Возвращает true
```

<a id="sym-334526"></a>

## UNiagaraToolset::ValidateSystem

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset.h, строка 26 · prototype

```
bool UNiagaraToolset::ValidateSystem(UNiagaraSystem * System)
```

[Разбор связанной реализации](symbols-0335.md#sym-334524)

Комментарий исходника

```
Validates that a NiagaraSystem pointer is valid, raising a script error if not
```

<a id="sym-334527"></a>

## UNiagaraToolset::ValidateComponent

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset.h, строка 29 · prototype

```
bool UNiagaraToolset::ValidateComponent(UNiagaraComponent * Component)
```

[Разбор связанной реализации](symbols-0335.md#sym-334525)

Комментарий исходника

```
Validates that a NiagaraComponent pointer is valid, raising a script error if not
```

<a id="sym-334528"></a>

## UNiagaraToolset::Error

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset.h, строка 32 · prototype

```
void UNiagaraToolset::Error(FText Error)
```

[Разбор связанной реализации](symbols-0335.md#sym-334521)

Комментарий исходника

```
Reports a localized error message to the user via script error system
```

<a id="sym-334529"></a>

## UNiagaraToolset::Error

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset.h, строка 35 · prototype

```
void UNiagaraToolset::Error(FString Error)
```

[Разбор связанной реализации](symbols-0335.md#sym-334522)

Комментарий исходника

```
Reports an error message string to the user via script error system
```

<a id="sym-334530"></a>

## UNiagaraToolset::Error

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset.h, строка 38 · prototype

```
void UNiagaraToolset::Error(TArrayView<FText> Errors)
```

[Разбор связанной реализации](symbols-0335.md#sym-334523)

Комментарий исходника

```
Reports multiple error messages to the user via script error system
```

<a id="sym-334531"></a>

## UNiagaraToolset::Error

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset.h, строка 42 · function

```
void UNiagaraToolset::Error(const TCHAR * Fmt,ArgTypes &&...InArgs)
```

AST · строки 42–46

```
44 Объявляет — FStringFormatOrderedArguments Args = { FStringFormatArg(Forward<ArgTypes>(InArgs))... };
45 Вызывает Error(FString::Format(Fmt, Args))
```

<a id="sym-334532"></a>

## FToolsetNiagaraTypeDefinitionConverter::GetName

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.cpp, строка 21 · function

```
FString FToolsetNiagaraTypeDefinitionConverter::GetName() const
```

AST · строки 21–25

```
23 Объявляет — static FString Name(TEXT("ToolsetNiagaraTypeDefinition"));
24 Возвращает Name
```

<a id="sym-334533"></a>

## FToolsetNiagaraTypeDefinitionConverter::CanConvertProperty

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.cpp, строка 27 · function

```
bool FToolsetNiagaraTypeDefinitionConverter::CanConvertProperty(TNotNull<const FProperty * > Property)
```

AST · строки 27–37

```
29 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
31   Если (const UScriptStruct* ScriptStruct = StructProperty->Struct)
33     Возвращает ScriptStruct == FNiagaraTypeDefinition::StaticStruct()
36 Возвращает false
```

<a id="sym-334534"></a>

## FToolsetNiagaraTypeDefinitionConverter::PropertyToJsonSchema

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.cpp, строка 39 · function

```
TSharedPtr<FJsonObject> FToolsetNiagaraTypeDefinitionConverter::PropertyToJsonSchema(TNotNull<const FProperty * > Property)
```

AST · строки 39–42

```
41 Возвращает ToolsetStructToJsonSchema(FToolsetNiagaraTypeDefinition::StaticStruct())
```

<a id="sym-334535"></a>

## FToolsetNiagaraTypeDefinitionConverter::PropertyToDefault

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.cpp, строка 44 · function

```
TSharedPtr<FJsonValue> FToolsetNiagaraTypeDefinitionConverter::PropertyToDefault(TNotNull<const FProperty * > Property,const FString & DefaultString)
```

AST · строки 44–48

```
47 Возвращает MakeShared<FJsonValueNull>()
```

<a id="sym-334536"></a>

## FToolsetNiagaraTypeDefinitionConverter::PropertyToJsonData

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.cpp, строка 50 · function

```
TSharedPtr<FJsonValue> FToolsetNiagaraTypeDefinitionConverter::PropertyToJsonData(TNotNull<FProperty * > Property,const void * Value)
```

AST · строки 50–68

```
52 Объявляет — const FNiagaraTypeDefinition* InData = (const FNiagaraTypeDefinition*)Value;
53 Если (InData == nullptr)
55   Возвращает nullptr
58 Объявляет — FToolsetNiagaraTypeDefinition ToolsetTypeDef;
59 Записывает в ToolsetTypeDef.ClassStructOrEnum значение InData->ClassStructOrEnum
61 Если (TSharedPtr<FJsonObject> JsonObject = ToolsetStructToJsonData( FToolsetNiagaraTypeDefinition::StaticStruct(), &ToolsetTypeDef))
64   Возвращает MakeShared<FJsonValueObject>(JsonObject)
67 Возвращает MakeShared<FJsonValueNull>()
```

<a id="sym-334537"></a>

## FToolsetNiagaraTypeDefinitionConverter::JsonDataToProperty

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.cpp, строка 70 · function

```
bool FToolsetNiagaraTypeDefinitionConverter::JsonDataToProperty(const TSharedPtr<FJsonValue> & JsonValue,TNotNull<FProperty * > Property,void * OutValue,UObject * Outer)
```

AST · строки 70–108

```
72 Объявляет — TSharedPtr<FJsonObject> JsonObject = JsonValue.IsValid() ? JsonValue->AsObject() : nullptr;
73 Если (!JsonObject)
75   Возвращает false
78 Объявляет — FNiagaraTypeDefinition* OutData = (FNiagaraTypeDefinition*)OutValue;
79 Если (OutData == nullptr)
81   Возвращает false
84 Объявляет — FToolsetNiagaraTypeDefinition ToolsetType;
85 Если (ToolsetJsonDataToStruct( JsonObject.ToSharedRef(), FToolsetNiagaraTypeDefinition::StaticStruct(), &ToolsetType))
90   Если (UScriptStruct* ScriptStruct = Cast<UScriptStruct>(ToolsetType.ClassStructOrEnum))
92     Записывает в *OutData значение FNiagaraTypeDefinition(ScriptStruct, FNiagaraTypeDefinition::EAllowUnfriendlyStruct::Allow)
94   Иначе
94     Если (ToolsetType.ClassStructOrEnum && (ToolsetType.ClassStructOrEnum->IsA<UClass>() || ToolsetType.ClassStructOrEnum->IsA<UEnum>()))
96       Записывает в *OutData значение FNiagaraTypeDefinition(ToolsetType.ClassStructOrEnum)
98     Иначе
100       Записывает в *OutData значение FNiagaraTypeDefinition()
101       Возвращает false
103   Возвращает true
106 Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Failed to convert JSON to FNiagaraTypeDefinition for Property %s."), *Property->GetName()))
107 Возвращает false
```

<a id="sym-334538"></a>

## FToolsetNiagaraInstancedValueConverter::GetName

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.cpp, строка 115 · function

```
FString FToolsetNiagaraInstancedValueConverter::GetName() const
```

AST · строки 115–119

```
117 Объявляет — static FString Name(TEXT("NiagaraInstancedValueConverter"));
118 Возвращает Name
```

<a id="sym-334539"></a>

## FToolsetNiagaraInstancedValueConverter::CanConvertProperty

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.cpp, строка 121 · function

```
bool FToolsetNiagaraInstancedValueConverter::CanConvertProperty(TNotNull<const FProperty * > Property)
```

AST · строки 121–131

```
123 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
125   Если (const UScriptStruct* ScriptStruct = StructProperty->Struct)
127     Возвращает ScriptStruct->IsChildOf(FNiagaraExt_InstancedValue::StaticStruct())
130 Возвращает false
```

<a id="sym-334540"></a>

## FToolsetNiagaraInstancedValueConverter::DerivedFrom

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.cpp, строка 133 · function

```
bool FToolsetNiagaraInstancedValueConverter::DerivedFrom(const UScriptStruct * Struct,const UScriptStruct * Base) const
```

AST · строки 133–150

```
135 Если (!Struct || !Base)
137   Возвращает false
140 Объявляет — const UScriptStruct* CurrentStruct = Struct;
141 Цикл с условием — while (CurrentStruct)
143   Если (CurrentStruct == Base)
145     Возвращает true
147   Записывает в CurrentStruct значение Cast<UScriptStruct>(CurrentStruct->GetSuperStruct())
149 Возвращает false
```

<a id="sym-334541"></a>

## FToolsetNiagaraInstancedValueConverter::GetStructDescription

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.cpp, строка 152 · function

```
FString FToolsetNiagaraInstancedValueConverter::GetStructDescription(const UScriptStruct * Struct) const
```

AST · строки 152–165

```
154 Если (!Struct)
156   Возвращает TEXT("")
159 Объявляет — FString Description = Struct->GetMetaData(TEXT("ToolTip"));
160 Если (Description.IsEmpty())
162   Записывает в Description значение FString::Printf(TEXT("Type: %s"), *Struct->GetName())
164 Возвращает Description
```

<a id="sym-334542"></a>

## FToolsetNiagaraInstancedValueConverter::GetValidStructTypes

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.cpp, строка 167 · function

```
void FToolsetNiagaraInstancedValueConverter::GetValidStructTypes(const FStructProperty * StructProperty,TArray<const UScriptStruct * > & OutStructs)
```

AST · строки 167–249

```
170 Если (!StructProperty)
172   Завершает вызов без значения
175 Объявляет — const UScriptStruct* ScriptStruct = StructProperty->Struct;
177 Объявляет — FString BaseStructsMeta = StructProperty->GetMetaData(UE::StructUtils::Metadata::BaseStructName);
178 Если (BaseStructsMeta.IsEmpty())
180   Записывает в BaseStructsMeta значение ScriptStruct->GetMetaData(UE::StructUtils::Metadata::BaseStructName)
183 Если (BaseStructsMeta.IsEmpty())
185   Завершает вызов без значения
188 Объявляет — TArray<const UScriptStruct*>* CachedTypes = DerivedTypesCache.Find(BaseStructsMeta);
189 Если (CachedTypes)
191   Вызывает OutStructs.Append(*CachedTypes)
192   Завершает вызов без значения
196 Объявляет — TArray<FString> BaseStructPaths;
197 Вызывает BaseStructsMeta.ParseIntoArray(BaseStructPaths, TEXT(","), true)
199 Объявляет — TArray<UScriptStruct*> BaseStructs;
200 Перебор — for (FString& BaseStructPath : BaseStructPaths)
202   Вызывает BaseStructPath.TrimStartAndEndInline()
203   Объявляет — UScriptStruct* BaseStruct = FindObject<UScriptStruct>(nullptr, *BaseStructPath);
204   Если (BaseStruct == nullptr)
206     Записывает в BaseStruct значение LoadObject<UScriptStruct>(nullptr, *BaseStructPath)
210   Если (BaseStruct && BaseStruct->HasMetaData(TEXT("EDAIncludeStructsInSchema")))
212     Вызывает BaseStructs.Add(BaseStruct)
216 Если (BaseStructs.Num() == 0)
218   Завершает вызов без значения
222 Объявляет — TArray<const UScriptStruct*> DiscoveredTypes;
224 Цикл — for (TObjectIterator<UScriptStruct> It; It; ++It)
226   Объявляет — const UScriptStruct* PossibleChildStruct = *It;
229   Если (PossibleChildStruct->HasMetaData(TEXT("ExcludeBaseStruct")))
231     Переходит к следующей итерации — continue;
234   Перебор — for (const UScriptStruct* Base : BaseStructs)
236     Если (DerivedFrom(PossibleChildStruct, Base))
238       Вызывает DiscoveredTypes.AddUnique(PossibleChildStruct)
239       Выходит из ближайшего цикла или switch — break;
245 Вызывает DerivedTypesCache.Add(BaseStructsMeta, DiscoveredTypes)
248 Вызывает OutStructs.Append(DiscoveredTypes)
```

<a id="sym-334543"></a>

## FToolsetNiagaraInstancedValueConverter::GetAdditionalTypes

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.cpp, строка 251 · function

```
void FToolsetNiagaraInstancedValueConverter::GetAdditionalTypes(const FStructProperty * StructProperty,TArray<const UScriptStruct * > & OutStructs)
```

AST · строки 251–291

```
254 Если (!StructProperty)
256   Завершает вызов без значения
259 Объявляет — const UScriptStruct* ScriptStruct = StructProperty->Struct;
261 Объявляет — FString AdditionalTypesMeta = StructProperty->GetMetaData(TEXT("AdditionalTypes"));
262 Если (AdditionalTypesMeta.IsEmpty() && ScriptStruct)
264   Записывает в AdditionalTypesMeta значение ScriptStruct->GetMetaData(TEXT("AdditionalTypes"))
267 Если (AdditionalTypesMeta.IsEmpty())
269   Завершает вызов без значения
273 Объявляет — TArray<FString> AdditionalTypePaths;
274 Вызывает AdditionalTypesMeta.ParseIntoArray(AdditionalTypePaths, TEXT(","), true)
276 Перебор — for (FString& TypePath : AdditionalTypePaths)
278   Вызывает TypePath.TrimStartAndEndInline()
280   Объявляет — const UScriptStruct* AdditionalStruct = FindObject<UScriptStruct>(nullptr, *TypePath);
281   Если (AdditionalStruct == nullptr)
283     Записывает в AdditionalStruct значение LoadObject<UScriptStruct>(nullptr, *TypePath)
286   Если (AdditionalStruct)
288     Вызывает OutStructs.AddUnique(AdditionalStruct)
```

<a id="sym-334544"></a>

## FToolsetNiagaraInstancedValueConverter::BuildOneOfSchema

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.cpp, строка 293 · function

```
TSharedPtr<FJsonObject> FToolsetNiagaraInstancedValueConverter::BuildOneOfSchema(const TArray<const UScriptStruct * > & AllowedTypes,const FString & Description,int32 SpecializedTypeCount)
```

AST · строки 293–344

```
296 Объявляет — TSharedPtr<FJsonObject> Schema = MakeShared<FJsonObject>();
297 Объявляет — TArray<TSharedPtr<FJsonValue>> OneOfArray;
299 Перебор — for (const UScriptStruct* StructType : AllowedTypes)
301   Объявляет — TSharedPtr<FJsonObject> TypeSchema;
303   Если (ExpansionStack.Contains(StructType))
308     Записывает в TypeSchema значение MakeRecursiveStubSchema(StructType)
310   Иначе
312     Вызывает ExpansionStack.Push(StructType)
313     Записывает в TypeSchema значение ToolsetStructToJsonSchema(StructType)
314     Вызывает ExpansionStack.Pop()
317   Если (TypeSchema.IsValid())
319     Вызывает TypeSchema->SetStringField(TEXT("title"), StructType->GetPathName())
321     Объявляет — FString StructDescription = GetStructDescription(StructType);
322     Если (!StructDescription.IsEmpty() && !TypeSchema->HasField(TEXT("description")))
324       Вызывает TypeSchema->SetStringField(TEXT("description"), StructDescription)
327     Вызывает OneOfArray.Add(MakeShared<FJsonValueObject>(TypeSchema))
331 Вызывает Schema->SetArrayField(TEXT("oneOf"), OneOfArray)
333 Объявляет — FString EnhancedDescription = Description;
334 Если (SpecializedTypeCount > 0 && SpecializedTypeCount < AllowedTypes.Num())
336   Обновляет EnhancedDescription операцией += с FString::Printf( TEXT(" The first %d type(s) are specialized types for this context. Additional types may also be valid depending on usage."), SpecializedTypeCount )
341 Вызывает Schema->SetStringField(TEXT("description"), EnhancedDescription)
343 Возвращает Schema
```

<a id="sym-334545"></a>

## FToolsetNiagaraInstancedValueConverter::MakeRecursiveStubSchema

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.cpp, строка 346 · function

```
TSharedPtr<FJsonObject> FToolsetNiagaraInstancedValueConverter::MakeRecursiveStubSchema(const UScriptStruct * Struct) const
```

AST · строки 346–382

```
348 Объявляет — TSharedPtr<FJsonObject> Stub = MakeShared<FJsonObject>();
349 Вызывает Stub->SetStringField(TEXT("type"), TEXT("object"))
351 Если (!Struct)
353   Вызывает Stub->SetStringField(TEXT("description"), TEXT("Recursive reference — same shape repeats to arbitrary depth."))
354   Возвращает Stub
359 Объявляет — TArray<FString> FieldNames;
360 Цикл — for (TFieldIterator<FProperty> It(Struct); It; ++It)
362   Вызывает FieldNames.Add(It->GetName())
365 Объявляет — const FString StructName = Struct->GetName();
366 Объявляет — FString Description;
367 Если (FieldNames.Num() > 0)
369   Записывает в Description значение FString::Printf( TEXT("Recursive reference to %s — same shape repeats to arbitrary depth. Fields: %s."), *StructName, *FString::Join(FieldNames, TEXT(", ")))
373 Иначе
375   Записывает в Description значение FString::Printf( TEXT("Recursive reference to %s — same shape repeats to arbitrary depth."), *StructName)
380 Вызывает Stub->SetStringField(TEXT("description"), Description)
381 Возвращает Stub
```

<a id="sym-334546"></a>

## FToolsetNiagaraInstancedValueConverter::PropertyToJsonSchema

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.cpp, строка 384 · function

```
TSharedPtr<FJsonObject> FToolsetNiagaraInstancedValueConverter::PropertyToJsonSchema(TNotNull<const FProperty * > Property)
```

AST · строки 384–424

```
386 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Property);
387 Вызывает check(StructProperty)
388 Объявляет — const UScriptStruct* ScriptStruct = StructProperty->Struct;
389 Вызывает check(ScriptStruct && ScriptStruct->IsChildOf(FNiagaraExt_InstancedValue::StaticStruct()))
391 Объявляет — TSharedPtr<FJsonObject> Schema = ToolsetStructToJsonSchema(FNiagaraToolsetInstancedValue::StaticStruct());
393 Объявляет — const TSharedPtr<FJsonObject>* PropertiesObj = nullptr;
394 Если (Schema->TryGetObjectField(TEXT("properties"), PropertiesObj))
396   Объявляет — TArray<const UScriptStruct*> AllowedTypes;
399   Вызывает GetValidStructTypes(StructProperty, AllowedTypes)
400   Объявляет — int32 SpecializedTypeCount = AllowedTypes.Num();
403   Вызывает GetAdditionalTypes(StructProperty, AllowedTypes)
405   Если (AllowedTypes.Num() == 0)
407     Объявляет — TSharedPtr<FJsonObject> FallbackSchema = MakeShared<FJsonObject>();
408     Вызывает FallbackSchema->SetStringField(TEXT("type"), TEXT("object"))
409     Вызывает FallbackSchema->SetStringField(TEXT("description"), TEXT("Instance of a struct. No specific types defined - check BaseStruct or AdditionalTypes metadata."))
410     Вызывает (*PropertiesObj)->SetObjectField(TEXT("value"), FallbackSchema)
412   Иначе
414     Объявляет — FString Description = FString::Printf( TEXT("Value can be one of %d types defined by Struct."), AllowedTypes.Num());
418     Объявляет — TSharedPtr<FJsonObject> ValueSchema = BuildOneOfSchema(AllowedTypes, Description, SpecializedTypeCount);
419     Вызывает (*PropertiesObj)->SetObjectField(TEXT("value"), ValueSchema)
423 Возвращает Schema
```

<a id="sym-334547"></a>

## FToolsetNiagaraInstancedValueConverter::PropertyToDefault

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.cpp, строка 426 · function

```
TSharedPtr<FJsonValue> FToolsetNiagaraInstancedValueConverter::PropertyToDefault(TNotNull<const FProperty * > Property,const FString & DefaultString)
```

AST · строки 426–431

```
429 Объявляет — TSharedPtr<FJsonObject> DefaultObject = MakeShared<FJsonObject>();
430 Возвращает MakeShared<FJsonValueObject>(DefaultObject)
```

<a id="sym-334548"></a>

## FToolsetNiagaraInstancedValueConverter::PropertyToJsonData

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.cpp, строка 433 · function

```
TSharedPtr<FJsonValue> FToolsetNiagaraInstancedValueConverter::PropertyToJsonData(TNotNull<FProperty * > Property,const void * Value)
```

AST · строки 433–459

```
436 Объявляет — const FNiagaraExt_InstancedValue* InData = static_cast<const FNiagaraExt_InstancedValue*>(Value);
437 Если (InData == nullptr || !InData->IsValid())
439   Возвращает nullptr
442 Объявляет — FNiagaraToolsetInstancedValue ToolsetInst;
443 Записывает в ToolsetInst.Struct значение InData->GetScriptStruct()
445 Если (TSharedPtr<FJsonObject> OutJson = ToolsetStructToJsonData( FNiagaraToolsetInstancedValue::StaticStruct(), &ToolsetInst))
448   Если (TSharedPtr<FJsonObject> ValueObj = ToolsetStructToJsonData( InData->GetScriptStruct(), InData->GetMemory()))
451     Вызывает OutJson->SetObjectField(TEXT("value"), ValueObj)
452     Возвращает MakeShared<FJsonValueObject>(OutJson)
456 Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Failed to convert FNiagaraExt_InstancedValue to JSON for Property %s."), *Property->GetName()))
458 Возвращает MakeShared<FJsonValueNull>()
```

<a id="sym-334549"></a>

## FToolsetNiagaraInstancedValueConverter::JsonDataToProperty

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.cpp, строка 461 · function

```
bool FToolsetNiagaraInstancedValueConverter::JsonDataToProperty(const TSharedPtr<FJsonValue> & JsonValue,TNotNull<FProperty * > Property,void * OutValue,UObject * Outer)
```

AST · строки 461–498

```
464 Объявляет — TSharedPtr<FJsonObject> JsonObject = JsonValue.IsValid() ? JsonValue->AsObject() : nullptr;
465 Если (!JsonObject)
467   Возвращает false
470 Объявляет — FNiagaraExt_InstancedValue* OutData = static_cast<FNiagaraExt_InstancedValue*>(OutValue);
471 Если (OutData == nullptr)
473   Возвращает false
476 Объявляет — FNiagaraToolsetInstancedValue ToolsetInstStruct;
477 Если (ToolsetJsonDataToStruct(JsonObject.ToSharedRef(), FNiagaraToolsetInstancedValue::StaticStruct(), &ToolsetInstStruct))
479   Если (ToolsetInstStruct.Struct == nullptr)
481     Возвращает false
484   Объявляет — const TSharedPtr<FJsonObject>* ValueObject = nullptr;
485   Если (JsonObject->TryGetObjectField(TEXT("value"), ValueObject))
487     Вызывает OutData->InitializeAs(ToolsetInstStruct.Struct)
488     Если (ToolsetJsonDataToStruct(ValueObject->ToSharedRef(), OutData->GetScriptStruct(), OutData->GetMutableMemory()))
490       Возвращает true
495 Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Failed to convert JSON to FNiagaraExt_InstancedValue for Property %s."), *Property->GetName()))
497 Возвращает false
```

<a id="sym-334550"></a>

## FToolsetNiagaraTypeDefinitionConverter::GetName

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.h, строка 34 · prototype

```
FString FToolsetNiagaraTypeDefinitionConverter::GetName() const
```

[Разбор связанной реализации](symbols-0335.md#sym-334532)

<a id="sym-334551"></a>

## FToolsetNiagaraTypeDefinitionConverter::CanConvertProperty

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.h, строка 35 · prototype

```
bool FToolsetNiagaraTypeDefinitionConverter::CanConvertProperty(TNotNull<const FProperty * > Property)
```

[Разбор связанной реализации](symbols-0335.md#sym-334533)

<a id="sym-334552"></a>

## FToolsetNiagaraTypeDefinitionConverter::PropertyToJsonSchema

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.h, строка 36 · prototype

```
TSharedPtr<FJsonObject> FToolsetNiagaraTypeDefinitionConverter::PropertyToJsonSchema(TNotNull<const FProperty * > Property)
```

[Разбор связанной реализации](symbols-0335.md#sym-334534)

<a id="sym-334553"></a>

## FToolsetNiagaraTypeDefinitionConverter::PropertyToDefault

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.h, строка 37 · prototype

```
TSharedPtr<FJsonValue> FToolsetNiagaraTypeDefinitionConverter::PropertyToDefault(TNotNull<const FProperty * > Property,const FString & DefaultString)
```

[Разбор связанной реализации](symbols-0335.md#sym-334535)

<a id="sym-334554"></a>

## FToolsetNiagaraTypeDefinitionConverter::PropertyToJsonData

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.h, строка 38 · prototype

```
TSharedPtr<FJsonValue> FToolsetNiagaraTypeDefinitionConverter::PropertyToJsonData(TNotNull<FProperty * > Property,const void * Value)
```

[Разбор связанной реализации](symbols-0335.md#sym-334536)

<a id="sym-334555"></a>

## FToolsetNiagaraTypeDefinitionConverter::JsonDataToProperty

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.h, строка 39 · prototype

```
bool FToolsetNiagaraTypeDefinitionConverter::JsonDataToProperty(const TSharedPtr<FJsonValue> & JsonValue,TNotNull<FProperty * > Property,void * OutValue,UObject * Outer)
```

[Разбор связанной реализации](symbols-0335.md#sym-334537)

<a id="sym-334556"></a>

## FToolsetNiagaraInstancedValueConverter::GetName

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.h, строка 85 · prototype

```
FString FToolsetNiagaraInstancedValueConverter::GetName() const
```

[Разбор связанной реализации](symbols-0335.md#sym-334538)

<a id="sym-334557"></a>

## FToolsetNiagaraInstancedValueConverter::CanConvertProperty

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.h, строка 86 · prototype

```
bool FToolsetNiagaraInstancedValueConverter::CanConvertProperty(TNotNull<const FProperty * > Property)
```

[Разбор связанной реализации](symbols-0335.md#sym-334539)

<a id="sym-334558"></a>

## FToolsetNiagaraInstancedValueConverter::PropertyToJsonSchema

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.h, строка 87 · prototype

```
TSharedPtr<FJsonObject> FToolsetNiagaraInstancedValueConverter::PropertyToJsonSchema(TNotNull<const FProperty * > Property)
```

[Разбор связанной реализации](symbols-0335.md#sym-334546)

<a id="sym-334559"></a>

## FToolsetNiagaraInstancedValueConverter::PropertyToDefault

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.h, строка 88 · prototype

```
TSharedPtr<FJsonValue> FToolsetNiagaraInstancedValueConverter::PropertyToDefault(TNotNull<const FProperty * > Property,const FString & DefaultString)
```

[Разбор связанной реализации](symbols-0335.md#sym-334547)

<a id="sym-334560"></a>

## FToolsetNiagaraInstancedValueConverter::PropertyToJsonData

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.h, строка 89 · prototype

```
TSharedPtr<FJsonValue> FToolsetNiagaraInstancedValueConverter::PropertyToJsonData(TNotNull<FProperty * > Property,const void * Value)
```

[Разбор связанной реализации](symbols-0335.md#sym-334548)

<a id="sym-334561"></a>

## FToolsetNiagaraInstancedValueConverter::JsonDataToProperty

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.h, строка 90 · prototype

```
bool FToolsetNiagaraInstancedValueConverter::JsonDataToProperty(const TSharedPtr<FJsonValue> & JsonValue,TNotNull<FProperty * > Property,void * OutValue,UObject * Outer)
```

[Разбор связанной реализации](symbols-0335.md#sym-334549)

<a id="sym-334562"></a>

## FToolsetNiagaraInstancedValueConverter::GetValidStructTypes

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.h, строка 94 · prototype

```
void FToolsetNiagaraInstancedValueConverter::GetValidStructTypes(const FStructProperty * StructProperty,TArray<const UScriptStruct * > & OutStructs)
```

[Разбор связанной реализации](symbols-0335.md#sym-334542)

Комментарий исходника

```
Discovers all valid struct types using BaseStruct metadata (auto-discovers derived types)
```

<a id="sym-334563"></a>

## FToolsetNiagaraInstancedValueConverter::DerivedFrom

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.h, строка 97 · prototype

```
bool FToolsetNiagaraInstancedValueConverter::DerivedFrom(const UScriptStruct * Struct,const UScriptStruct * Base) const
```

[Разбор связанной реализации](symbols-0335.md#sym-334540)

Комментарий исходника

```
Checks if a struct derives from a base struct
```

<a id="sym-334564"></a>

## FToolsetNiagaraInstancedValueConverter::GetAdditionalTypes

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.h, строка 100 · prototype

```
void FToolsetNiagaraInstancedValueConverter::GetAdditionalTypes(const FStructProperty * StructProperty,TArray<const UScriptStruct * > & OutStructs)
```

[Разбор связанной реализации](symbols-0335.md#sym-334543)

Комментарий исходника

```
Gets additional types to include based on AdditionalTypes metadata
```

<a id="sym-334565"></a>

## FToolsetNiagaraInstancedValueConverter::GetStructDescription

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.h, строка 103 · prototype

```
FString FToolsetNiagaraInstancedValueConverter::GetStructDescription(const UScriptStruct * Struct) const
```

[Разбор связанной реализации](symbols-0335.md#sym-334541)

Комментарий исходника

```
Extracts description from struct metadata to provide context in JSON schema
```

<a id="sym-334566"></a>

## FToolsetNiagaraInstancedValueConverter::BuildOneOfSchema

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.h, строка 106 · prototype

```
TSharedPtr<FJsonObject> FToolsetNiagaraInstancedValueConverter::BuildOneOfSchema(const TArray<const UScriptStruct * > & AllowedTypes,const FString & Description,int32 SpecializedTypeCount)
```

[Разбор связанной реализации](symbols-0335.md#sym-334544)

Комментарий исходника

```
Builds a oneOf JSON schema with descriptions for each allowed type
```

<a id="sym-334567"></a>

## FToolsetNiagaraInstancedValueConverter::MakeRecursiveStubSchema

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetJsonConverters.h, строка 111 · prototype

```
TSharedPtr<FJsonObject> FToolsetNiagaraInstancedValueConverter::MakeRecursiveStubSchema(const UScriptStruct * Struct) const
```

[Разбор связанной реализации](symbols-0335.md#sym-334545)

Комментарий исходника

```
Builds a terminal inline schema used at recursion boundaries. Avoids $ref so the schema
stays consumable by validators without cross-reference support. The stub carries the
struct's path in `title` and a human-readable field inventory in `description`.
```

<a id="sym-334568"></a>

## UNiagaraToolset_Assets::GetAssetDiscoveryInfo

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Assets.cpp, строка 14 · function

```
TArray<FNiagaraToolsetAssetDiscoveryGroup> UNiagaraToolset_Assets::GetAssetDiscoveryInfo()
```

AST · строки 14–23

```
16 Объявляет — const UNiagaraToolsetsSettings* Settings = GetDefault<UNiagaraToolsetsSettings>();
17 Если (Settings)
19   Возвращает Settings->AssetDiscoveryGroups
22 Возвращает TArray<FNiagaraToolsetAssetDiscoveryGroup>()
```

<a id="sym-334569"></a>

## __anon5697bbc70111::ShortForm

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Assets.cpp, строка 46 · function

```
FString __anon5697bbc70111::ShortForm(const FString & In)
```

AST · строки 46–54

```
48 Объявляет — int32 Pos = INDEX_NONE;
49 Если (In.FindLastChar(TEXT(':'), Pos))
51   Возвращает In.RightChop(Pos + 1)
53 Возвращает In
```

<a id="sym-334570"></a>

## __anon5697bbc70111::EnumShortName

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Assets.cpp, строка 57 · function

```
FString __anon5697bbc70111::EnumShortName(TEnum Value)
```

AST · строки 57–61

```
59 Объявляет — const UEnum* EnumObj = StaticEnum<TEnum>();
60 Возвращает EnumObj ? ShortForm(EnumObj->GetNameStringByValue(static_cast<int64>(Value))) : FString()
```

<a id="sym-334571"></a>

## __anon5697bbc70111::ParseEnumTag

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Assets.cpp, строка 64 · function

```
int64 __anon5697bbc70111::ParseEnumTag(const FString & TagValue)
```

AST · строки 64–85

```
66 Объявляет — const UEnum* EnumObj = StaticEnum<TEnum>();
67 Если (!EnumObj || TagValue.IsEmpty())
69   Возвращает INDEX_NONE
72 Объявляет — int64 Val = EnumObj->GetValueByNameString(TagValue);
73 Если (Val != INDEX_NONE)
75   Возвращает Val
77 Объявляет — const FString Short = ShortForm(TagValue);
78 Записывает в Val значение EnumObj->GetValueByNameString(Short)
79 Если (Val != INDEX_NONE)
81   Возвращает Val
83 Объявляет — const FString Qualified = FString::Printf(TEXT("%s::%s"), *EnumObj->GetName(), *Short);
84 Возвращает EnumObj->GetValueByNameString(Qualified)
```

<a id="sym-334572"></a>

## UNiagaraToolset_Assets::FindNiagaraScripts

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Assets.cpp, строка 88 · function

```
TArray<FAssetData> UNiagaraToolset_Assets::FindNiagaraScripts(FString FolderPath,FString Name,TArray<ENiagaraScriptUsage> Usages,TArray<ENiagaraScriptLibraryVisibility> Visibilities,int32 ModuleUsageBitmask,bool bRecursive,bool bIncludeDeprecated)
```

AST · строки 88–194

```
97 Объявляет — IAssetRegistry& AR = IAssetRegistry::GetChecked();
98 Объявляет — const FTopLevelAssetPath ScriptClass = UNiagaraScript::StaticClass()->GetClassPathName();
100 Объявляет — TArray<FAssetData> Found;
101 Если (!FolderPath.IsEmpty())
103   Объявляет — FARFilter Filter;
104   Вызывает Filter.ClassPaths.Add(ScriptClass)
105   Вызывает Filter.PackagePaths.Add(*FolderPath)
106   Записывает в Filter.bRecursivePaths значение bRecursive
107   Вызывает AR.GetAssets(Filter, Found)
109 Иначе
111   Вызывает AR.GetAssetsByClass(ScriptClass, Found, /*bSearchSubClasses=*/false)
114 Объявляет — TSet<FString> AllowedUsages;
115 Вызывает AllowedUsages.Reserve(Usages.Num())
116 Перебор — for (ENiagaraScriptUsage U : Usages)
118   Вызывает AllowedUsages.Add(EnumShortName(U))
121 Объявляет — TSet<FString> AllowedVisibilities;
122 Если (Visibilities.IsEmpty())
124   Вызывает AllowedVisibilities.Add(EnumShortName(ENiagaraScriptLibraryVisibility::Library))
126 Иначе
128   Вызывает AllowedVisibilities.Reserve(Visibilities.Num())
129   Перебор — for (ENiagaraScriptLibraryVisibility V : Visibilities)
131     Вызывает AllowedVisibilities.Add(EnumShortName(V))
135 Объявляет — const FString ModuleUsageName = EnumShortName(ENiagaraScriptUsage::Module);
136 Объявляет — const FString NameLower = Name.ToLower();
138 Объявляет — TArray<FAssetData> Results;
139 Вызывает Results.Reserve(Found.Num())
141 Перебор — for (const FAssetData& Asset : Found)
143   Если (!NameLower.IsEmpty() && !Asset.AssetName.ToString().ToLower().Contains(NameLower))
145     Переходит к следующей итерации — continue;
148   Объявляет — FString AssetUsage;
149   Вызывает Asset.GetTagValue(TagUsage, AssetUsage)
150   Записывает в AssetUsage значение ShortForm(AssetUsage)
152   Если (AllowedUsages.Num() > 0 && !AllowedUsages.Contains(AssetUsage))
154     Переходит к следующей итерации — continue;
157   Объявляет — FString AssetVisibility;
158   Вызывает Asset.GetTagValue(TagVisibility, AssetVisibility)
159   Записывает в AssetVisibility значение ShortForm(AssetVisibility)
161   Если (!AllowedVisibilities.Contains(AssetVisibility))
163     Переходит к следующей итерации — continue;
166   Если (!bIncludeDeprecated)
168     Объявляет — int32 AssetDeprecated = 0;
169     Вызывает Asset.GetTagValue(TagDeprecated, AssetDeprecated)
170     Если (AssetDeprecated != 0)
172       Переходит к следующей итерации — continue;
176   Если (ModuleUsageBitmask != 0)
178     Если (AssetUsage != ModuleUsageName)
180       Переходит к следующей итерации — continue;
182     Объявляет — int32 AssetBitmask = 0;
183     Вызывает Asset.GetTagValue(TagModuleUsageBitmask, AssetBitmask)
184     Если ((AssetBitmask & ModuleUsageBitmask) == 0)
186       Переходит к следующей итерации — continue;
190   Вызывает Results.Add(Asset)
193 Возвращает Results
```

<a id="sym-334573"></a>

## UNiagaraToolset_Assets::GetNiagaraScriptDigest

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Assets.cpp, строка 196 · function

```
FNiagaraExt_ScriptDigest UNiagaraToolset_Assets::GetNiagaraScriptDigest(FString ObjectPath)
```

AST · строки 196–266

```
198 Объявляет — FNiagaraExt_ScriptDigest Digest;
200 Если (ObjectPath.IsEmpty())
202   Вызывает Error(LOCTEXT("EmptyObjectPath", "ObjectPath must not be empty."))
203   Возвращает Digest
206 Объявляет — IAssetRegistry& AR = IAssetRegistry::GetChecked();
207 Объявляет — const FAssetData Asset = AR.GetAssetByObjectPath(FSoftObjectPath(ObjectPath));
209 Если (!Asset.IsValid())
211   Вызывает Error(FText::Format(LOCTEXT("AssetNotFound", "No asset found at path '{0}'."), FText::FromString(ObjectPath)))
213   Возвращает Digest
216 Если (Asset.AssetClassPath != UNiagaraScript::StaticClass()->GetClassPathName())
218   Вызывает Error(FText::Format(LOCTEXT("NotAScript", "Asset at path '{0}' is not a UNiagaraScript (got '{1}')."), FText::FromString(ObjectPath), FText::FromString(Asset.AssetClassPath.ToString())))
221   Возвращает Digest
224 Записывает в Digest.ObjectPath значение Asset.GetSoftObjectPath().ToString()
225 Записывает в Digest.PackageName значение Asset.PackageName.ToString()
226 Записывает в Digest.AssetName значение Asset.AssetName.ToString()
228 Объявляет — FString UsageStr;
229 Если (Asset.GetTagValue(TagUsage, UsageStr))
231   Объявляет — const int64 Val = ParseEnumTag<ENiagaraScriptUsage>(UsageStr);
232   Если (Val != INDEX_NONE)
234     Записывает в Digest.Usage значение static_cast<ENiagaraScriptUsage>(Val)
238 Объявляет — FString VisibilityStr;
239 Если (Asset.GetTagValue(TagVisibility, VisibilityStr))
241   Объявляет — const int64 Val = ParseEnumTag<ENiagaraScriptLibraryVisibility>(VisibilityStr);
242   Если (Val != INDEX_NONE)
244     Записывает в Digest.LibraryVisibility значение static_cast<ENiagaraScriptLibraryVisibility>(Val)
248 Вызывает Asset.GetTagValue(TagModuleUsageBitmask, Digest.ModuleUsageBitmask)
249 Вызывает Asset.GetTagValue(TagCategory, Digest.Category)
250 Вызывает Asset.GetTagValue(TagDescription, Digest.Description)
251 Вызывает Asset.GetTagValue(TagKeywords, Digest.Keywords)
253 Объявляет — int32 DeprecatedInt = 0;
254 Если (Asset.GetTagValue(TagDeprecated, DeprecatedInt))
256   Записывает в Digest.bDeprecated значение DeprecatedInt != 0
259 Объявляет — int32 SuggestedInt = 0;
260 Если (Asset.GetTagValue(TagSuggested, SuggestedInt))
262   Записывает в Digest.bSuggested значение SuggestedInt != 0
265 Возвращает Digest
```

<a id="sym-334574"></a>

## UNiagaraToolset_Assets::GetAssetDiscoveryInfo

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Assets.h, строка 119 · prototype

```
TArray<FNiagaraToolsetAssetDiscoveryGroup> UNiagaraToolset_Assets::GetAssetDiscoveryInfo()
```

[Разбор связанной реализации](symbols-0335.md#sym-334568)

Комментарий исходника

```
Returns the project's configured asset discovery groups.
Each group describes a content directory's purpose and paths.

@return Configured asset discovery groups, or an empty array if none are configured in NiagaraToolsetsSettings.
```

<a id="sym-334575"></a>

## UNiagaraToolset_Assets::FindNiagaraScripts

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Assets.h, строка 140 · prototype

```
TArray<FAssetData> UNiagaraToolset_Assets::FindNiagaraScripts(FString FolderPath,FString Name,TArray<ENiagaraScriptUsage> Usages,TArray<ENiagaraScriptLibraryVisibility> Visibilities,int32 ModuleUsageBitmask,bool bRecursive,bool bIncludeDeprecated)
```

[Разбор связанной реализации](symbols-0335.md#sym-334572)

Комментарий исходника

```
Searches for UNiagaraScript assets matching the given filters.

Reads filterable metadata from asset registry tags only - no LoadObject required.

Tags reflect the exposed (published) version of versioned scripts; this
function does not need a version filter and there is no way to discover
non-exposed versions through the asset registry.

@param FolderPath The folder to search within. Pass an empty string to search the entire project.
@param Name If non-empty, only return assets whose name contains this substring (case-insensitive).
@param Usages If non-empty, only return assets whose Usage matches one of the listed values. Empty array = all usages allowed.
@param Visibilities If non-empty, only return assets whose LibraryVisibility matches one of the listed values. Empty array defaults to {Library} (the editor's "Exposed") - explicit override required to surface Unexposed or Hidden scripts.
@param ModuleUsageBitmask If non-zero, restricts results to Module scripts whose ModuleUsageBitmask shares at least one bit with this argument (any-match). Non-Module scripts are excluded when this is non-zero. Pass 0 to disable the bitmask gate.
@param bRecursive Whether to search subfolders. Ignored when FolderPath is empty (whole-project scan is always exhaustive).
@param bIncludeDeprecated If false (default usage), assets whose exposed version has bDeprecated=true are excluded. Pass true only when the caller explicitly wants to surface deprecated assets (e.g. searching for the canonical replacement of a known deprecated module).
@return Array of AssetData entries for matching scripts. Use GetNiagaraScriptDigest to decode tag metadata for any row.
```

<a id="sym-334576"></a>

## UNiagaraToolset_Assets::GetNiagaraScriptDigest

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Assets.h, строка 161 · prototype

```
FNiagaraExt_ScriptDigest UNiagaraToolset_Assets::GetNiagaraScriptDigest(FString ObjectPath)
```

[Разбор связанной реализации](symbols-0335.md#sym-334573)

Комментарий исходника

```
Returns the decoded asset-registry tag metadata for a Niagara script asset.

Looks up the asset by object path in the asset registry and reads its tags;
no LoadObject is performed. Returned fields reflect the exposed (published)
version when the script uses FVersionedNiagaraScriptData versioning - the
registry never carries non-exposed-version metadata.

@param ObjectPath Full object path of the script (e.g. "/Niagara/Modules/Spawn/Initialize Particle.Initialize Particle").
@return Decoded digest. If the path is invalid or not a UNiagaraScript, an error is raised and a default-initialized digest is returned.
```

<a id="sym-334577"></a>

## UNiagaraToolset_Blueprint::CreateNewBPAsset_Internal

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Blueprint.cpp, строка 36 · function

```
UBlueprint * UNiagaraToolset_Blueprint::CreateNewBPAsset_Internal(const FString & NewAssetPath,UClass * ParentClass)
```

AST · строки 36–75

```
38 Если (ParentClass == nullptr)
40   Возвращает nullptr
44 Объявляет — FString PackageName;
45 Объявляет — FString AssetName = FPackageName::GetLongPackageAssetName(NewAssetPath);
48 Если (AssetName.Len() == 0)
50   Записывает в PackageName значение FPackageName::GetLongPackagePath(NewAssetPath)
51   Объявляет — FString BasePath = PackageName + TEXT("/") + LOCTEXT("BlueprintName_Default", "NewBlueprint").ToString();
52   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
53   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(BasePath, TEXT(""), PackageName, AssetName)
55 Иначе
57   Записывает в PackageName значение NewAssetPath
60 Если (FPackageName::IsValidLongPackageName(PackageName))
63   Если (UPackage* NewAssetPackage = CreatePackage(*PackageName))
65     Если (UBlueprint* NewBP = FKismetEditorUtilities::CreateBlueprint(ParentClass, NewAssetPackage, *AssetName, BPTYPE_Normal, UBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass(), TEXT("ConstructNiagaraSystemBPWrapper")))
67       Вызывает FAssetRegistryModule::AssetCreated(NewBP)
68       Вызывает NewAssetPackage->MarkPackageDirty()
69       Возвращает NewBP
74 Возвращает nullptr
```

<a id="sym-334578"></a>

## UNiagaraToolset_Blueprint::GetConstructionScriptGraph

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Blueprint.cpp, строка 77 · function

```
UEdGraph * UNiagaraToolset_Blueprint::GetConstructionScriptGraph(UBlueprint * BP)
```

AST · строки 77–85

```
79 Объявляет — UEdGraph* Graph = FBlueprintEditorUtils::FindUserConstructionScript(BP);
80 Если (!Graph)
82   Записывает в Graph значение FKismetEditorUtilities::CreateUserConstructionScript(BP)
84 Возвращает Graph
```

<a id="sym-334579"></a>

## UNiagaraToolset_Blueprint::AddComponent_Internal

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Blueprint.cpp, строка 87 · function

```
UActorComponent * UNiagaraToolset_Blueprint::AddComponent_Internal(UBlueprint * BP,TSubclassOf<UActorComponent> ComponentClass,FString ComponentName)
```

AST · строки 87–116

```
89 Если (BP == nullptr || ComponentClass == nullptr)
91   Возвращает nullptr
94 Если (ComponentName.IsEmpty())
96   Записывает в ComponentName значение ComponentClass->GetName()
99 Если (USimpleConstructionScript* ConstructionScript = BP->SimpleConstructionScript)
101   Объявляет — USCS_Node* DefaultRootNode = ConstructionScript->GetDefaultSceneRootNode();
102   Объявляет — USCS_Node* CompNode = ConstructionScript->CreateNode(ComponentClass, *ComponentName);
103   Если (DefaultRootNode)
105     Вызывает DefaultRootNode->AddChildNode(CompNode)
107   Иначе
109     Вызывает ConstructionScript->AddNode(CompNode)
112   Возвращает CompNode->ComponentTemplate
114 Возвращает nullptr
```

<a id="sym-334580"></a>

## UNiagaraToolset_Blueprint::AddVariable_Internal

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Blueprint.cpp, строка 118 · function

```
bool UNiagaraToolset_Blueprint::AddVariable_Internal(UBlueprint * Blueprint,FName Name,FEdGraphPinType Type,FString Tooltip,FString DefaultValue)
```

AST · строки 118–137

```
120 Объявляет — bool bResult = FBlueprintEditorUtils::AddMemberVariable(Blueprint, Name, Type, DefaultValue);
121 Если (bResult)
123   Вызывает FBlueprintEditorUtils::SetBlueprintVariableMetaData(Blueprint, Name, nullptr, FBlueprintMetadata::MD_Tooltip, Tooltip)
124   Вызывает FBlueprintEditorUtils::SetBlueprintVariableMetaData(Blueprint, Name, nullptr, FBlueprintMetadata::MD_ExposeOnSpawn, TEXT("true"))
126   Если (uint64* PropFlagPtr = FBlueprintEditorUtils::GetBlueprintVariablePropertyFlags(Blueprint, Name))
128     Обновляет *PropFlagPtr операцией &= с ~CPF_DisableEditOnInstance
129     Обновляет *PropFlagPtr операцией |= с CPF_Edit
130     Обновляет *PropFlagPtr операцией |= с CPF_BlueprintVisible
133   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
136 Возвращает bResult
```

<a id="sym-334581"></a>

## UNiagaraToolset_Blueprint::ConstructNiagaraBPWrapperFromComponent

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Blueprint.cpp, строка 140 · function

```
UBlueprint * UNiagaraToolset_Blueprint::ConstructNiagaraBPWrapperFromComponent(const FString & NewAssetPath,UNiagaraComponent * Component,UClass * ParentClass)
```

AST · строки 140–168

```
142 Если (ParentClass)
144   Если (ParentClass->IsChildOf(AActor::StaticClass()) == false)
146     Вызывает Error(TEXT("Parent class is not a child of AActor"))
147     Возвращает nullptr
150 Иначе
152   Вызывает Error(TEXT("Invalid ParentClassPath"))
153   Возвращает nullptr
156 Объявляет — UBlueprint* NewBP = nullptr;
157 Объявляет — UNiagaraSystem* System = Component->GetAsset();
158 Если (System)
160   Записывает в NewBP значение ConstructBPWrapper_Internal(NewAssetPath, System, Component, ParentClass)
162 Иначе
164   Вызывает Error(TEXT("Component has no set Niagara System Asset."))
167 Возвращает NewBP
```

<a id="sym-334582"></a>

## UNiagaraToolset_Blueprint::ConstructNiagaraBPWrapperFromSystem

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Blueprint.cpp, строка 170 · function

```
UBlueprint * UNiagaraToolset_Blueprint::ConstructNiagaraBPWrapperFromSystem(const FString & NewAssetPath,UNiagaraSystem * System,UClass * ParentClass)
```

AST · строки 170–188

```
172 Если (ParentClass)
174   Если (ParentClass->IsChildOf(AActor::StaticClass()) == false)
176     Вызывает Error(TEXT("Parent class is not a child of AActor"))
177     Возвращает nullptr
180 Иначе
182   Вызывает Error(TEXT("Invalid ParentClassPath"))
183   Возвращает nullptr
186 Объявляет — UBlueprint* NewBP = ConstructBPWrapper_Internal(NewAssetPath, System, nullptr, ParentClass);
187 Возвращает NewBP
```

<a id="sym-334583"></a>

## UNiagaraToolset_Blueprint::ConstructBPWrapper_Internal

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Blueprint.cpp, строка 191 · function

```
UBlueprint * UNiagaraToolset_Blueprint::ConstructBPWrapper_Internal(const FString & NewAssetPath,UNiagaraSystem * System,UNiagaraComponent * SourceComponent,UClass * ParentClass)
```

AST · строки 191–409

```
194 Если (System == nullptr || ParentClass == nullptr)
196   Возвращает nullptr
199 Объявляет — UBlueprint* NewBP = CreateNewBPAsset_Internal(NewAssetPath, ParentClass);
200 Если (NewBP == nullptr || NewBP->SkeletonGeneratedClass == nullptr)
202   Вызывает Error(TEXT("Failed to create new Niagara Blueprint."))
203   Возвращает nullptr
206 Объявляет — UEdGraph* Graph = GetConstructionScriptGraph(NewBP);
207 Если (Graph == nullptr)
209   Вызывает Error(TEXT("Failed to find construction script."))
210   Возвращает nullptr
213 Объявляет — FString NiagaraCompName(TEXT("Niagara"));
214 Объявляет — UActorComponent* NewComp = AddComponent_Internal(NewBP, UNiagaraComponent::StaticClass(), NiagaraCompName);
215 Объявляет — UNiagaraComponent* NiagaraComp = Cast<UNiagaraComponent>(NewComp);
216 Если (NiagaraComp == nullptr)
218   Вызывает Error(TEXT("Failed to create new Niagara Component."))
219   Возвращает nullptr
222 Вызывает NiagaraComp->SetAsset(System)
224 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
225 Объявляет — const UEdGraphSchema_Niagara* NiagaraSchema = GetDefault<UEdGraphSchema_Niagara>();
228 Объявляет — TArray<UK2Node_FunctionEntry*> Entries;
229 Вызывает Graph->GetNodesOfClass(Entries)
230 Объявляет — UK2Node_FunctionEntry* ScriptEntry = Entries.Num() > 0 ? Entries[0] : nullptr;
231 Если (ScriptEntry == nullptr)
233   Вызывает Error(TEXT("Unknown Error creating Blueprint. Could not find Entry node."))
234   Возвращает nullptr
236 Объявляет — UEdGraphPin* ThenPin = ScriptEntry->FindPin(UEdGraphSchema_K2::PN_Then, EGPD_Output);
238 Объявляет — int32 NodePosX = ScriptEntry->NodePosX;
239 Объявляет — int32 NodePosY = ScriptEntry->NodePosY;
243 Объявляет — FNiagaraExternalEditContext Context(System);
244 Объявляет — FNiagaraExt_UserVariables UserVariables;
245 Вызывает UNiagaraExternalEditUtilities::GetUserVariables(System, UserVariables, Context)
246 Вызывает Error(Context.Errors)
248 Перебор — for (const FNiagaraExt_UserVariable& UserVariable : UserVariables.UserVariables)
250   Если (ThenPin == nullptr)
252     Вызывает Error(TEXT("Failed to find Then Pin to connect variables."))
253     Выходит из ближайшего цикла или switch — break;
256   Объявляет — FName VarName = UserVariable.Name;
257   Объявляет — FNiagaraTypeDefinition VarType = UserVariable.Type;
258   Объявляет — FNiagaraVariableBase NiagaraVar(VarType, VarName);
259   Объявляет — FNiagaraVariant DefaultValueVariant;
260   Если (SourceComponent)
262     Вызывает SourceComponent->GetVariable_InternalUseOnly(NiagaraVar, DefaultValueVariant)
266   Если (DefaultValueVariant.IsValid(VarType) == false)
268     Вызывает UserVariable.DefaultValue.Get(DefaultValueVariant, Context)
271   Вызывает Error(Context.Errors)
274   Объявляет — FString DefaultValue;
275   Вызывает NiagaraSchema->TryGetPinDefaultValueFromNiagaraVariant(NiagaraVar, DefaultValueVariant, DefaultValue)
276   Объявляет — FEdGraphPinType PinType = FNiagaraBlueprintUtil::TypeDefinitionToBlueprintType(VarType);
277   Если (!AddVariable_Internal(NewBP, VarName, PinType, UserVariable.Description.ToString(), DefaultValue))
279     Вызывает Error(TEXT("Could not add variable for Niagara User Parameter: {0}"), *UserVariable.Name.ToString())
280     Переходит к следующей итерации — continue;
283   Обновляет NodePosX операцией += с 600
286   Объявляет — UFunction* SetVariableFunc = GetSetVariablesFunctionForType(VarType);
287   Если (!SetVariableFunc)
289     Вызывает Error(TEXT("Could not find SetVariable function for type: {0}"), *VarType.GetNameText().ToString())
290     Переходит к следующей итерации — continue;
294   Объявляет — FGraphNodeCreator<UK2Node_CallFunction> NodeCreator(*Graph);
295   Объявляет — UK2Node_CallFunction* SetVariablesCallNode = NodeCreator.CreateNode();
296   Записывает в SetVariablesCallNode->NodePosX значение NodePosX
297   Записывает в SetVariablesCallNode->NodePosY значение NodePosY
298   Вызывает SetVariablesCallNode->SetFromFunction(SetVariableFunc)
299   Вызывает NodeCreator.Finalize()
303   Объявляет — UEdGraphPin* FuncCallSelfPin = K2Schema->FindSelfPin(*SetVariablesCallNode, EGPD_Input);
304   Объявляет — UEdGraphPin* FuncCallVariableNamePin = SetVariablesCallNode->FindPin(TEXT("InVariableName"), EGPD_Input);
305   Объявляет — UEdGraphPin* FuncCallValuePin = SetVariablesCallNode->FindPin(TEXT("InValue"), EGPD_Input);
306   Объявляет — UEdGraphPin* FuncCallExecPin = K2Schema->FindExecutionPin(*SetVariablesCallNode, EGPD_Input);
307   Объявляет — UEdGraphPin* FuncCallThenPin = K2Schema->FindExecutionPin(*SetVariablesCallNode, EGPD_Output);
310   Если (FuncCallValuePin == nullptr)
312     Объявляет — bool bMultipleError = false;
313     Перебор — for (UEdGraphPin* Pin : SetVariablesCallNode->Pins)
315       Если (Pin == FuncCallSelfPin || Pin == FuncCallVariableNamePin || Pin == FuncCallExecPin || Pin == FuncCallThenPin)
317         Переходит к следующей итерации — continue;
320       Объявляет — UEdGraphPin* MatchedPin = nullptr;
321       Если (Pin->PinType == PinType)
323         Записывает в MatchedPin значение Pin
325       Иначе
325         Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Object && Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Object)
328           Объявляет — UClass* SrcClass = Cast<UClass>(PinType.PinSubCategoryObject);
329           Объявляет — UClass* DstClass = Cast<UClass>(Pin->PinType.PinSubCategoryObject);
330           Если (SrcClass && DstClass && SrcClass->IsChildOf(DstClass))
332             Записывает в MatchedPin значение Pin
336       Если (MatchedPin)
338         Если (FuncCallValuePin)
340           Записывает в bMultipleError значение true
341           Выходит из ближайшего цикла или switch — break;
343         Записывает в FuncCallValuePin значение MatchedPin
349     Если (bMultipleError)
351       Записывает в FuncCallValuePin значение nullptr
355   Если (!FuncCallSelfPin || !FuncCallVariableNamePin || !FuncCallValuePin || !FuncCallExecPin || !FuncCallThenPin)
357     Вызывает Error(TEXT("Failed to create Set Variables Node for User Variable: {0}"), *UserVariable.Name.ToString())
358     Переходит к следующей итерации — continue;
362   Объявляет — FGraphNodeCreator<UK2Node_VariableGet> VarGetNodeCreator(*Graph);
363   Объявляет — UK2Node_VariableGet* VarGetNode = VarGetNodeCreator.CreateNode();
364   Записывает в VarGetNode->NodePosX значение NodePosX - 200
365   Записывает в VarGetNode->NodePosY значение NodePosY + 300
367   Вызывает UEdGraphSchema_K2::ConfigureVarNode(VarGetNode, VarName, NewBP->SkeletonGeneratedClass, NewBP)
368   Вызывает VarGetNodeCreator.Finalize()
371   Объявляет — UEdGraphPin* VarNodeValuePin = VarGetNode->GetValuePin();
372   Если (VarNodeValuePin == nullptr)
374     Вызывает Error(TEXT("Failed to create Get BP Variable node for User Variable: {0}"), *UserVariable.Name.ToString())
375     Переходит к следующей итерации — continue;
379   Объявляет — FGraphNodeCreator<UK2Node_VariableGet> CompGetNodeCreator(*Graph);
380   Объявляет — UK2Node_VariableGet* CompGetNode = CompGetNodeCreator.CreateNode();
381   Записывает в CompGetNode->NodePosX значение NodePosX - 200
382   Записывает в CompGetNode->NodePosY значение NodePosY + 150
384   Вызывает UEdGraphSchema_K2::ConfigureVarNode(CompGetNode, *NiagaraCompName, NewBP->SkeletonGeneratedClass, NewBP)
385   Вызывает CompGetNodeCreator.Finalize()
388   Объявляет — UEdGraphPin* CompNodeValuePin = CompGetNode->GetValuePin();
389   Если (CompNodeValuePin == nullptr)
391     Вызывает Error(TEXT("Failed to create Get BP Component node for User Variable: {0}"), *UserVariable.Name.ToString())
392     Переходит к следующей итерации — continue;
396   Вызывает K2Schema->TryCreateConnection(CompNodeValuePin, FuncCallSelfPin)
397   Вызывает K2Schema->TrySetDefaultValue(*FuncCallVariableNamePin, UserVariable.Name.ToString())
398   Вызывает K2Schema->TryCreateConnection(VarNodeValuePin, FuncCallValuePin)
399   Вызывает K2Schema->TryCreateConnection(ThenPin, FuncCallExecPin)
402   Записывает в ThenPin значение FuncCallThenPin
405 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(NewBP)
406 Вызывает FKismetEditorUtilities::CompileBlueprint(NewBP, EBlueprintCompileOptions::SkipGarbageCollection)
408 Возвращает NewBP
```

<a id="sym-334584"></a>

## UNiagaraToolset_Blueprint::GetSetVariablesFunctionForType

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Blueprint.cpp, строка 411 · function

```
UFunction * UNiagaraToolset_Blueprint::GetSetVariablesFunctionForType(const FNiagaraTypeDefinition & TypeDef)
```

AST · строки 411–462

```
413 Если (TypeDef == FNiagaraTypeHelper::GetDoubleDef() || TypeDef == FNiagaraTypeDefinition::GetFloatDef() || TypeDef == FNiagaraTypeDefinition::GetHalfDef())
415   Возвращает UNiagaraComponent::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraComponent, SetVariableFloat))
417 Если (TypeDef == FNiagaraTypeHelper::GetVector2DDef() || TypeDef == FNiagaraTypeDefinition::GetVec2Def())
419   Возвращает UNiagaraComponent::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraComponent, SetVariableVec2))
421 Если (TypeDef == FNiagaraTypeDefinition::GetPositionDef())
423   Возвращает UNiagaraComponent::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraComponent, SetVariablePosition))
425 Если (TypeDef == FNiagaraTypeHelper::GetVectorDef() || TypeDef == FNiagaraTypeDefinition::GetVec3Def())
427   Возвращает UNiagaraComponent::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraComponent, SetVariableVec3))
429 Если (TypeDef == FNiagaraTypeHelper::GetVector4Def() || TypeDef == FNiagaraTypeDefinition::GetVec4Def())
431   Возвращает UNiagaraComponent::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraComponent, SetVariableVec4))
433 Если (TypeDef == FNiagaraTypeHelper::GetQuatDef() || TypeDef == FNiagaraTypeDefinition::GetQuatDef())
435   Возвращает UNiagaraComponent::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraComponent, SetVariableQuat))
437 Если (TypeDef == FNiagaraTypeDefinition::GetColorDef())
439   Возвращает UNiagaraComponent::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraComponent, SetVariableLinearColor))
441 Если (TypeDef == FNiagaraTypeDefinition::GetIntDef())
443   Возвращает UNiagaraComponent::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraComponent, SetVariableInt))
445 Если (TypeDef == FNiagaraTypeDefinition::GetBoolDef())
447   Возвращает UNiagaraComponent::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraComponent, SetVariableBool))
449 Если (TypeDef == FNiagaraTypeDefinition::GetUMaterialDef())
451   Возвращает UNiagaraComponent::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraComponent, SetVariableMaterial))
453 Если (TypeDef.IsEnum())
455   Возвращает UNiagaraComponent::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraComponent, SetVariableInt))
457 Если (TypeDef.IsUObject())
459   Возвращает UNiagaraComponent::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraComponent, SetVariableObject))
461 Возвращает nullptr
```

<a id="sym-334585"></a>

## UNiagaraToolset_Blueprint::ConstructNiagaraBPWrapperFromSystem

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Blueprint.h, строка 46 · prototype

```
UBlueprint * UNiagaraToolset_Blueprint::ConstructNiagaraBPWrapperFromSystem(const FString & NewAssetPath,UNiagaraSystem * System,UClass * ParentClass)
```

[Разбор связанной реализации](symbols-0335.md#sym-334582)

Комментарий исходника

```
Creates a Blueprint actor wrapper around a Niagara System.
This generates a new Blueprint actor with a Niagara component configured to use the specified system.

Naming convention: NS_MyEffect -> B_MyEffect

@param NewAssetPath Full path for the new Blueprint asset (prefer same directory as System)
@param System The Niagara System to wrap in the Blueprint
@param ParentClass The parent Actor class for the Blueprint (e.g., AActor)
@return The newly created Blueprint actor asset
```

<a id="sym-334586"></a>

## UNiagaraToolset_Blueprint::ConstructNiagaraBPWrapperFromComponent

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Blueprint.h, строка 60 · prototype

```
UBlueprint * UNiagaraToolset_Blueprint::ConstructNiagaraBPWrapperFromComponent(const FString & NewAssetPath,UNiagaraComponent * Component,UClass * ParentClass)
```

[Разбор связанной реализации](symbols-0335.md#sym-334581)

Комментарий исходника

```
Creates a Blueprint actor wrapper from a Niagara Component.
This generates a new Blueprint actor and preserves all component property values and user variable overrides.

Naming convention: NS_MyEffect -> B_MyEffect

@param NewAssetPath Full path for the new Blueprint asset (prefer same directory as System)
@param Component The Niagara Component with configured properties and overrides to preserve
@param ParentClass The parent Actor class for the Blueprint (e.g., AActor)
@return The newly created Blueprint actor asset
```

<a id="sym-334587"></a>

## UNiagaraToolset_Blueprint::ConstructBPWrapper_Internal

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Blueprint.h, строка 66 · prototype

```
UBlueprint * UNiagaraToolset_Blueprint::ConstructBPWrapper_Internal(const FString & NewAssetPath,UNiagaraSystem * System,UNiagaraComponent * Component,UClass * ParentClass)
```

[Разбор связанной реализации](symbols-0335.md#sym-334583)

Комментарий исходника

```
Internal: Shared logic for Blueprint wrapper construction
```

<a id="sym-334588"></a>

## UNiagaraToolset_Blueprint::GetSetVariablesFunctionForType

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Blueprint.h, строка 69 · prototype

```
UFunction * UNiagaraToolset_Blueprint::GetSetVariablesFunctionForType(const FNiagaraTypeDefinition & TypeDef)
```

[Разбор связанной реализации](symbols-0335.md#sym-334584)

Комментарий исходника

```
Internal: Gets the appropriate SetVariable function for a Niagara type
```

<a id="sym-334589"></a>

## UNiagaraToolset_Blueprint::CreateNewBPAsset_Internal

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Blueprint.h, строка 72 · prototype

```
UBlueprint * UNiagaraToolset_Blueprint::CreateNewBPAsset_Internal(const FString & NewAssetPath,UClass * ParentClass)
```

[Разбор связанной реализации](symbols-0335.md#sym-334577)

Комментарий исходника

```
Internal: Creates a new Blueprint asset
```

<a id="sym-334590"></a>

## UNiagaraToolset_Blueprint::GetConstructionScriptGraph

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Blueprint.h, строка 75 · prototype

```
UEdGraph * UNiagaraToolset_Blueprint::GetConstructionScriptGraph(UBlueprint * BP)
```

[Разбор связанной реализации](symbols-0335.md#sym-334578)

Комментарий исходника

```
Internal: Gets the construction script graph from a Blueprint
```

<a id="sym-334591"></a>

## UNiagaraToolset_Blueprint::AddComponent_Internal

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Blueprint.h, строка 78 · prototype

```
UActorComponent * UNiagaraToolset_Blueprint::AddComponent_Internal(UBlueprint * BP,TSubclassOf<UActorComponent> ComponentClass,FString ComponentName)
```

[Разбор связанной реализации](symbols-0335.md#sym-334579)

Комментарий исходника

```
Internal: Adds a component to a Blueprint
```

<a id="sym-334592"></a>

## UNiagaraToolset_Blueprint::AddVariable_Internal

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Blueprint.h, строка 81 · prototype

```
bool UNiagaraToolset_Blueprint::AddVariable_Internal(UBlueprint * Blueprint,FName Name,FEdGraphPinType Type,FString Tooltip,FString DefaultValue)
```

[Разбор связанной реализации](symbols-0335.md#sym-334580)

Комментарий исходника

```
Internal: Adds a variable to a Blueprint
```

<a id="sym-334593"></a>

## UNiagaraToolset_Component::SetSystem

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Component.cpp, строка 23 · function

```
void UNiagaraToolset_Component::SetSystem(UNiagaraComponent * NiagaraComponent,UNiagaraSystem * System,bool bResetExistingOverrideParameters)
```

AST · строки 23–35

```
25 Если (!ValidateSystem(System))
25   Завершает вызов без значения
26 Если (!ValidateComponent(NiagaraComponent))
26   Завершает вызов без значения
28 Если (System == NiagaraComponent->GetAsset())
30   Вызывает Error(LOCTEXT("SetSameSystem", "New Niagara System is the same as the existing System."))
31   Завершает вызов без значения
34 Вызывает NiagaraComponent->SetAsset(System, bResetExistingOverrideParameters)
```

<a id="sym-334594"></a>

## UNiagaraToolset_Component::GetUserVariables

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Component.cpp, строка 37 · function

```
TArray<FNiagaraExt_VariableInst> UNiagaraToolset_Component::GetUserVariables(UNiagaraComponent * NiagaraComponent)
```

AST · строки 37–62

```
39 Объявляет — TArray<FNiagaraExt_VariableInst> VarInstArray;
40 Если (NiagaraComponent == nullptr)
42   Вызывает Error(LOCTEXT("NullComponent", "Component was nullptr but it is required."))
43   Возвращает VarInstArray
46 Объявляет — const FNiagaraUserRedirectionParameterStore& UserParamStore = NiagaraComponent->GetOverrideParameters();
47 Объявляет — TArray<FNiagaraVariable> UserVariables;
48 Вызывает UserParamStore.GetUserParameters(UserVariables)
50 Вызывает VarInstArray.Reserve(UserVariables.Num())
52 Перебор — for (const FNiagaraVariable& Var : UserVariables)
54   Объявляет — FText ErrorText;
55   Объявляет — FNiagaraExt_VariableInst& VarInst = VarInstArray.AddDefaulted_GetRef();
56   Записывает в VarInst.Name значение Var.GetName()
57   Записывает в VarInst.Type значение Var.GetType()
58   Вызывает VarInst.Value.Set(Var.GetType(), NiagaraComponent->GetCurrentParameterValue(Var))
61 Возвращает VarInstArray
```

<a id="sym-334595"></a>

## UNiagaraToolset_Component::SetVariable

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Component.cpp, строка 64 · function

```
void UNiagaraToolset_Component::SetVariable(UNiagaraComponent * NiagaraComponent,FNiagaraExt_VariableInst Variable)
```

AST · строки 64–88

```
66 Если (NiagaraComponent == nullptr)
68   Вызывает Error(LOCTEXT("NullComponent", "Component was nullptr but it is required."))
69   Завершает вызов без значения
72 Объявляет — FNiagaraExternalEditContext Context;
73 Объявляет — FNiagaraVariant Variant;
74 Вызывает Variable.Value.Get(Variant, Context)
75 Вызывает Error(Context.Errors)
76 Если (Context.HasErrors())
78   Завершает вызов без значения
81 Объявляет — FNiagaraExt_VariableInst VarInst;
82 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetVariable", "AI Assistant Setting a User Variable for a NiagaraComponent."));
83 Вызывает NiagaraComponent->Modify()
84 Вызывает NiagaraComponent->SetVariable_InternalUseOnly(FNiagaraVariableBase(Variable.Type, Variable.Name), Variant)
86 Объявляет — FPropertyChangedEvent PropertyChangedEvent(nullptr, EPropertyChangeType::ValueSet);
87 Вызывает NiagaraComponent->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-334596"></a>

## UNiagaraToolset_Component::GetVariable

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Component.cpp, строка 90 · function

```
FNiagaraExt_VariableInst UNiagaraToolset_Component::GetVariable(UNiagaraComponent * NiagaraComponent,FNiagaraExt_Variable Var)
```

AST · строки 90–107

```
92 Объявляет — FNiagaraExt_VariableInst VarInst;
93 Если (NiagaraComponent == nullptr)
95   Вызывает Error(LOCTEXT("NullComponent", "Component was nullptr but it is required."))
96   Возвращает VarInst
99 Записывает в VarInst.Name значение Var.Name
100 Записывает в VarInst.Type значение Var.Type
101 Объявляет — FNiagaraVariableBase Variable(Var.Type, Var.Name);
103 Объявляет — FNiagaraVariant Variant;
104 Вызывает NiagaraComponent->GetVariable_InternalUseOnly(Variable, Variant)
105 Вызывает VarInst.Value.Set(Var.Type, Variant)
106 Возвращает VarInst
```

<a id="sym-334597"></a>

## UNiagaraToolset_Component::SetSystem

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Component.h, строка 38 · prototype

```
void UNiagaraToolset_Component::SetSystem(UNiagaraComponent * NiagaraComponent,UNiagaraSystem * System,bool bResetExistingOverrideParameters)
```

[Разбор связанной реализации](symbols-0335.md#sym-334593)

Комментарий исходника

```
Sets the Niagara System for a component.
Use this instead of setting the Asset property directly to ensure proper initialization.

@param NiagaraComponent The Niagara component to set the system on
@param System The Niagara system asset to assign to the component
@param bResetExistingOverrideParameters If true, reset all user variables to system defaults; if false, preserve matching overrides
```

<a id="sym-334598"></a>

## UNiagaraToolset_Component::GetUserVariables

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Component.h, строка 48 · prototype

```
TArray<FNiagaraExt_VariableInst> UNiagaraToolset_Component::GetUserVariables(UNiagaraComponent * Component)
```

[Разбор связанной реализации](symbols-0335.md#sym-334594)

Комментарий исходника

```
Returns all user variable values currently set on the component.
This retrieves the current values of all user-exposed parameters that can be overridden at the component level.

@param Component The Niagara component to retrieve user variables from
@return Array of user variable instances with their current values
```

<a id="sym-334599"></a>

## UNiagaraToolset_Component::SetVariable

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Component.h, строка 58 · prototype

```
void UNiagaraToolset_Component::SetVariable(UNiagaraComponent * Component,FNiagaraExt_VariableInst Variable)
```

[Разбор связанной реализации](symbols-0335.md#sym-334595)

Комментарий исходника

```
Sets the value of a user variable on the component.
This overrides the default value of a user-exposed parameter on a specific component instance.

@param Component The Niagara component to set the variable on
@param Variable The variable instance containing the name and new value to set
```

<a id="sym-334600"></a>

## UNiagaraToolset_Component::GetVariable

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Component.h, строка 69 · prototype

```
FNiagaraExt_VariableInst UNiagaraToolset_Component::GetVariable(UNiagaraComponent * Component,FNiagaraExt_Variable Var)
```

[Разбор связанной реализации](symbols-0335.md#sym-334596)

Комментарий исходника

```
Gets the current value of a specific user variable on the component.
This retrieves the current value of a user-exposed parameter, including any component-level overrides.

@param Component The Niagara component to retrieve the variable from
@param Var The variable definition (name and type) to look up
@return The variable instance containing the current value
```

<a id="sym-334601"></a>

## UNiagaraToolset_Info::UEnum_Info

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Info.cpp, строка 21 · function

```
FString UNiagaraToolset_Info::UEnum_Info(UEnum * Enum)
```

AST · строки 21–48

```
23 Если (Enum)
25   Объявляет — TSharedPtr<FJsonObject> JsonObj = MakeShared<FJsonObject>();
26   Вызывает JsonObj->SetStringField(TEXT("Name"), Enum->GetName())
28   Объявляет — TArray<TSharedPtr<FJsonValue>> EnumValuesArray;
29   Цикл — for (int32 i = 0; i < Enum->NumEnums(); ++i)
31     Объявляет — TSharedPtr<FJsonObject> EnumValueObj = MakeShared<FJsonObject>();
32     Вызывает EnumValueObj->SetStringField(TEXT("Name"), Enum->GetNameStringByIndex(i))
33     Вызывает EnumValueObj->SetNumberField(TEXT("Value"), Enum->GetValueByIndex(i))
34     Вызывает EnumValueObj->SetStringField(TEXT("DisplayName"), Enum->GetDisplayNameTextByIndex(i).ToString())
35     Вызывает EnumValueObj->SetStringField(TEXT("Description"), Enum->GetToolTipTextByIndex(i).ToString())
36     Вызывает EnumValuesArray.Add(MakeShared<FJsonValueObject>(EnumValueObj))
39   Вызывает JsonObj->SetArrayField(TEXT("Values"), EnumValuesArray)
41   Объявляет — FString EnumJsonStr;
42   Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&EnumJsonStr);
43   Вызывает FJsonSerializer::Serialize(JsonObj.ToSharedRef(), Writer)
44   Возвращает EnumJsonStr
47 Возвращает TEXT("{}")
```

<a id="sym-334602"></a>

## UNiagaraToolset_Info::UEnum_Info

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_Info.h, строка 36 · prototype

```
FString UNiagaraToolset_Info::UEnum_Info(UEnum * Enum)
```

[Разбор связанной реализации](symbols-0335.md#sym-334601)

Комментарий исходника

```
Returns information about a UEnum and all its values.
ALWAYS call this when working with a UEnum type to see valid values.
```

<a id="sym-334603"></a>

## UNiagaraToolset_System::GetAvailableDynamicInputs

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 34 · function

```
TArray<UNiagaraScript * > UNiagaraToolset_System::GetAvailableDynamicInputs(const FNiagaraTypeDefinition & Type)
```

AST · строки 34–41

```
36 Объявляет — TArray<UNiagaraScript*> Ret;
37 Объявляет — FNiagaraExternalEditContext Context;
38 Вызывает UNiagaraExternalEditUtilities::GetAvailableDynamicInputs(Type, Ret, Context)
39 Вызывает Error(Context.Errors)
40 Возвращает Ret
```

<a id="sym-334604"></a>

## UNiagaraToolset_System::CreateNiagaraSystem

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 43 · function

```
UNiagaraSystem * UNiagaraToolset_System::CreateNiagaraSystem(FString AssetName,FString AssetPath,UNiagaraSystem * TemplateSystem)
```

AST · строки 43–58

```
45 Объявляет — const FString PackageName = (AssetPath / AssetName);
46 Если (!FPackageName::IsValidLongPackageName(PackageName))
48   Вызывает Error(TEXT("Asset Path and Asset Name do not form a valid package name."))
49   Возвращает nullptr
52 Объявляет — FNiagaraExternalEditContext Context;
53 Объявляет — UNiagaraSystem* NewSystem = UNiagaraExternalEditUtilities::CreateNiagaraSystem(AssetName, AssetPath, TemplateSystem, Context);
55 Вызывает Error(Context.Errors)
57 Возвращает NewSystem
```

<a id="sym-334605"></a>

## UNiagaraToolset_System::GetSystemSchema

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 61 · function

```
FNiagaraExt_SystemSchema UNiagaraToolset_System::GetSystemSchema()
```

AST · строки 61–66

```
63 Объявляет — FNiagaraExt_SystemSchema Schema;
64 Вызывает UNiagaraExternalEditUtilities::GetSystemSchema(Schema)
65 Возвращает Schema
```

<a id="sym-334606"></a>

## UNiagaraToolset_System::GetEmitterSchema

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 68 · function

```
FNiagaraExt_EmitterSchema UNiagaraToolset_System::GetEmitterSchema()
```

AST · строки 68–73

```
70 Объявляет — FNiagaraExt_EmitterSchema Schema;
71 Вызывает UNiagaraExternalEditUtilities::GetEmitterSchema(Schema)
72 Возвращает Schema
```

<a id="sym-334607"></a>

## UNiagaraToolset_System::GetRendererSchema

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 75 · function

```
FNiagaraExt_RendererSchema UNiagaraToolset_System::GetRendererSchema(TSubclassOf<UNiagaraRendererProperties> RendererClass)
```

AST · строки 75–80

```
77 Объявляет — FNiagaraExt_RendererSchema Schema;
78 Вызывает UNiagaraExternalEditUtilities::GetRendererSchema(RendererClass, Schema)
79 Возвращает Schema
```

<a id="sym-334608"></a>

## UNiagaraToolset_System::GetDataInterfaceSchema

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 82 · function

```
FNiagaraExt_DataInterfaceSchema UNiagaraToolset_System::GetDataInterfaceSchema(TSubclassOf<UNiagaraDataInterface> DataInterfaceClass)
```

AST · строки 82–87

```
84 Объявляет — FNiagaraExt_DataInterfaceSchema Schema;
85 Вызывает UNiagaraExternalEditUtilities::GetDataInterfaceSchema(DataInterfaceClass, Schema)
86 Возвращает Schema
```

<a id="sym-334609"></a>

## UNiagaraToolset_System::GetStackInputSchema

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 89 · function

```
FNiagaraExt_StackInputSchema UNiagaraToolset_System::GetStackInputSchema(const FNiagaraExt_StackItemReference & InputReference)
```

AST · строки 89–96

```
91 Объявляет — FNiagaraExternalEditContext Context(InputReference);
92 Объявляет — FNiagaraExt_StackInputSchema Schema;
93 Вызывает UNiagaraExternalEditUtilities::GetStackInputSchema(InputReference, Schema, Context)
94 Вызывает Error(Context.Errors)
95 Возвращает Schema
```

<a id="sym-334610"></a>

## UNiagaraToolset_System::GetModuleSchema

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 98 · function

```
FNiagaraExt_ModuleSchema UNiagaraToolset_System::GetModuleSchema(const FNiagaraExt_StackItemReference & ModuleReference)
```

AST · строки 98–105

```
100 Объявляет — FNiagaraExternalEditContext Context(ModuleReference);
101 Объявляет — FNiagaraExt_ModuleSchema Schema;
102 Вызывает UNiagaraExternalEditUtilities::GetModuleSchema(ModuleReference, Schema, Context)
103 Вызывает Error(Context.Errors)
104 Возвращает Schema
```

<a id="sym-334611"></a>

## UNiagaraToolset_System::GetDynamicInputSchema

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 107 · function

```
FNiagaraExt_DynamicInputSchema UNiagaraToolset_System::GetDynamicInputSchema(const FNiagaraExt_StackItemReference & DynamicInputReference)
```

AST · строки 107–114

```
109 Объявляет — FNiagaraExternalEditContext Context(DynamicInputReference);
110 Объявляет — FNiagaraExt_DynamicInputSchema Schema;
111 Вызывает UNiagaraExternalEditUtilities::GetDynamicInputSchema(DynamicInputReference, Schema, Context)
112 Вызывает Error(Context.Errors)
113 Возвращает Schema
```

<a id="sym-334612"></a>

## UNiagaraToolset_System::GetModuleSchemaFromAsset

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 116 · function

```
FNiagaraExt_ModuleSchema UNiagaraToolset_System::GetModuleSchemaFromAsset(const UNiagaraScript * ModuleAsset)
```

AST · строки 116–123

```
118 Объявляет — FNiagaraExternalEditContext Context;
119 Объявляет — FNiagaraExt_ModuleSchema Schema;
120 Вызывает UNiagaraExternalEditUtilities::GetModuleSchema(ModuleAsset, Schema, Context)
121 Вызывает Error(Context.Errors)
122 Возвращает Schema
```

<a id="sym-334613"></a>

## UNiagaraToolset_System::GetDynamicInputSchemaFromAsset

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 125 · function

```
FNiagaraExt_DynamicInputSchema UNiagaraToolset_System::GetDynamicInputSchemaFromAsset(const UNiagaraScript * DynamicInputAsset)
```

AST · строки 125–132

```
127 Объявляет — FNiagaraExternalEditContext Context;
128 Объявляет — FNiagaraExt_DynamicInputSchema Schema;
129 Вызывает UNiagaraExternalEditUtilities::GetDynamicInputSchema(DynamicInputAsset, Schema, Context)
130 Вызывает Error(Context.Errors)
131 Возвращает Schema
```

<a id="sym-334614"></a>

## UNiagaraToolset_System::GetSystemSummary

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 137 · function

```
FNiagaraExt_SystemSummary UNiagaraToolset_System::GetSystemSummary(UNiagaraSystem * System)
```

AST · строки 137–144

```
139 Объявляет — FNiagaraExternalEditContext Context(System);
140 Объявляет — FNiagaraExt_SystemSummary Summary;
141 Вызывает UNiagaraExternalEditUtilities::GetSystemSummary(System, Summary, Context)
142 Вызывает Error(Context.Errors)
143 Возвращает Summary
```

<a id="sym-334615"></a>

## UNiagaraToolset_System::GetEmitterSummary

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 146 · function

```
FNiagaraExt_EmitterSummary UNiagaraToolset_System::GetEmitterSummary(const FNiagaraExt_StackItemReference & EmitterRef)
```

AST · строки 146–153

```
148 Объявляет — FNiagaraExternalEditContext Context(EmitterRef);
149 Объявляет — FNiagaraExt_EmitterSummary Summary;
150 Вызывает UNiagaraExternalEditUtilities::GetEmitterSummary(EmitterRef, Summary, Context)
151 Вызывает Error(Context.Errors)
152 Возвращает Summary
```

<a id="sym-334616"></a>

## UNiagaraToolset_System::GetEmitterTopology

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 158 · function

```
FNiagaraExt_EmitterTopology UNiagaraToolset_System::GetEmitterTopology(const FNiagaraExt_StackItemReference & EmitterRef)
```

AST · строки 158–165

```
160 Объявляет — FNiagaraExternalEditContext Context(EmitterRef);
161 Объявляет — FNiagaraExt_EmitterTopology Topology;
162 Вызывает UNiagaraExternalEditUtilities::GetEmitterTopology(EmitterRef, Topology, Context)
163 Вызывает Error(Context.Errors)
164 Возвращает Topology
```

<a id="sym-334617"></a>

## UNiagaraToolset_System::GetScriptStackTopology

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 167 · function

```
FNiagaraExt_ScriptStackTopology UNiagaraToolset_System::GetScriptStackTopology(const FNiagaraExt_StackItemReference & ScriptRef)
```

AST · строки 167–174

```
169 Объявляет — FNiagaraExternalEditContext Context(ScriptRef);
170 Объявляет — FNiagaraExt_ScriptStackTopology Topology;
171 Вызывает UNiagaraExternalEditUtilities::GetScriptStackTopology(ScriptRef, Topology, Context)
172 Вызывает Error(Context.Errors)
173 Возвращает Topology
```

<a id="sym-334618"></a>

## UNiagaraToolset_System::GetModuleTopology

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 176 · function

```
FNiagaraExt_ModuleTopology UNiagaraToolset_System::GetModuleTopology(const FNiagaraExt_StackItemReference & ModuleRef)
```

AST · строки 176–183

```
178 Объявляет — FNiagaraExternalEditContext Context(ModuleRef);
179 Объявляет — FNiagaraExt_ModuleTopology Topology;
180 Вызывает UNiagaraExternalEditUtilities::GetModuleTopology(ModuleRef, Topology, Context)
181 Вызывает Error(Context.Errors)
182 Возвращает Topology
```

<a id="sym-334619"></a>

## UNiagaraToolset_System::GetStackInputTopology

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 185 · function

```
FNiagaraExt_StackInputTopology UNiagaraToolset_System::GetStackInputTopology(const FNiagaraExt_StackItemReference & StackInputRef)
```

AST · строки 185–192

```
187 Объявляет — FNiagaraExternalEditContext Context(StackInputRef);
188 Объявляет — FNiagaraExt_StackInputTopology Topology;
189 Вызывает UNiagaraExternalEditUtilities::GetStackInputTopology(StackInputRef, Topology, Context)
190 Вызывает Error(Context.Errors)
191 Возвращает Topology
```

<a id="sym-334620"></a>

## UNiagaraToolset_System::GetUserVariables

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 197 · function

```
FNiagaraExt_UserVariables UNiagaraToolset_System::GetUserVariables(UNiagaraSystem * System)
```

AST · строки 197–204

```
199 Объявляет — FNiagaraExternalEditContext Context(System);
200 Объявляет — FNiagaraExt_UserVariables Variables;
201 Вызывает UNiagaraExternalEditUtilities::GetUserVariables(System, Variables, Context)
202 Вызывает Error(Context.Errors)
203 Возвращает Variables
```

<a id="sym-334621"></a>

## UNiagaraToolset_System::GetSystemData

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 206 · function

```
FNiagaraExt_SystemData UNiagaraToolset_System::GetSystemData(UNiagaraSystem * System)
```

AST · строки 206–213

```
208 Объявляет — FNiagaraExternalEditContext Context(System);
209 Объявляет — FNiagaraExt_SystemData Data;
210 Вызывает UNiagaraExternalEditUtilities::GetSystemData(System, Data, Context)
211 Вызывает Error(Context.Errors)
212 Возвращает Data
```

<a id="sym-334622"></a>

## UNiagaraToolset_System::GetEmitterData

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 215 · function

```
FNiagaraExt_EmitterData UNiagaraToolset_System::GetEmitterData(const FNiagaraExt_StackItemReference & EmitterRef)
```

AST · строки 215–222

```
217 Объявляет — FNiagaraExternalEditContext Context(EmitterRef);
218 Объявляет — FNiagaraExt_EmitterData Data;
219 Вызывает UNiagaraExternalEditUtilities::GetEmitterData(EmitterRef, Data, Context)
220 Вызывает Error(Context.Errors)
221 Возвращает Data
```

<a id="sym-334623"></a>

## UNiagaraToolset_System::GetRendererData

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 224 · function

```
FNiagaraExt_RendererData UNiagaraToolset_System::GetRendererData(const FNiagaraExt_StackItemReference & RendererRef)
```

AST · строки 224–231

```
226 Объявляет — FNiagaraExternalEditContext Context(RendererRef);
227 Объявляет — FNiagaraExt_RendererData Data;
228 Вызывает UNiagaraExternalEditUtilities::GetRendererData(RendererRef, Data, Context)
229 Вызывает Error(Context.Errors)
230 Возвращает Data
```

<a id="sym-334624"></a>

## UNiagaraToolset_System::GetStackInputData

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 233 · function

```
FNiagaraExt_StackInputValue UNiagaraToolset_System::GetStackInputData(const FNiagaraExt_StackItemReference & StackInputRef)
```

AST · строки 233–240

```
235 Объявляет — FNiagaraExternalEditContext Context(StackInputRef);
236 Объявляет — FNiagaraExt_StackInputValue Data;
237 Вызывает UNiagaraExternalEditUtilities::GetStackInputData(StackInputRef, Data, Context)
238 Вызывает Error(Context.Errors)
239 Возвращает Data
```

<a id="sym-334625"></a>

## UNiagaraToolset_System::GetEmitterInputValues

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 242 · function

```
TArray<FNiagaraExt_ModuleInputValues> UNiagaraToolset_System::GetEmitterInputValues(const FNiagaraExt_StackItemReference & EmitterRef)
```

AST · строки 242–249

```
244 Объявляет — FNiagaraExternalEditContext Context(EmitterRef);
245 Объявляет — TArray<FNiagaraExt_ModuleInputValues> Values;
246 Вызывает UNiagaraExternalEditUtilities::GetEmitterInputValues(EmitterRef, Values, Context)
247 Вызывает Error(Context.Errors)
248 Возвращает Values
```

<a id="sym-334626"></a>

## UNiagaraToolset_System::GetScriptStackInputValues

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 251 · function

```
TArray<FNiagaraExt_ModuleInputValues> UNiagaraToolset_System::GetScriptStackInputValues(const FNiagaraExt_StackItemReference & ScriptRef)
```

AST · строки 251–258

```
253 Объявляет — FNiagaraExternalEditContext Context(ScriptRef);
254 Объявляет — TArray<FNiagaraExt_ModuleInputValues> Values;
255 Вызывает UNiagaraExternalEditUtilities::GetScriptStackInputValues(ScriptRef, Values, Context)
256 Вызывает Error(Context.Errors)
257 Возвращает Values
```

<a id="sym-334627"></a>

## UNiagaraToolset_System::GetModuleInputValues

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 260 · function

```
FNiagaraExt_ModuleInputValues UNiagaraToolset_System::GetModuleInputValues(const FNiagaraExt_StackItemReference & ModuleRef)
```

AST · строки 260–267

```
262 Объявляет — FNiagaraExternalEditContext Context(ModuleRef);
263 Объявляет — FNiagaraExt_ModuleInputValues Values;
264 Вызывает UNiagaraExternalEditUtilities::GetModuleInputValues(ModuleRef, Values, Context)
265 Вызывает Error(Context.Errors)
266 Возвращает Values
```

<a id="sym-334628"></a>

## UNiagaraToolset_System::GetDynamicInputChain

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 269 · function

```
FNiagaraExt_DynamicInputChainRef UNiagaraToolset_System::GetDynamicInputChain(const FNiagaraExt_StackItemReference & StackInputRef)
```

AST · строки 269–276

```
271 Объявляет — FNiagaraExternalEditContext Context(StackInputRef);
272 Объявляет — FNiagaraExt_DynamicInputChainRef Chain;
273 Вызывает UNiagaraExternalEditUtilities::GetDynamicInputChain(StackInputRef, Chain, Context)
274 Вызывает Error(Context.Errors)
275 Возвращает Chain
```

<a id="sym-334629"></a>

## UNiagaraToolset_System::GetSystemDependencies

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 278 · function

```
FNiagaraExt_SystemDependencies UNiagaraToolset_System::GetSystemDependencies(UNiagaraSystem * System)
```

AST · строки 278–285

```
280 Объявляет — FNiagaraExternalEditContext Context(System);
281 Объявляет — FNiagaraExt_SystemDependencies Dependencies;
282 Вызывает UNiagaraExternalEditUtilities::GetSystemDependencies(System, Dependencies, Context)
283 Вызывает Error(Context.Errors)
284 Возвращает Dependencies
```

<a id="sym-334630"></a>

## UNiagaraToolset_System::SetSystemData

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 289 · function

```
void UNiagaraToolset_System::SetSystemData(UNiagaraSystem * System,const FNiagaraExt_SystemData & SystemData)
```

AST · строки 289–294

```
291 Объявляет — FNiagaraExternalEditContext Context(System);
292 Вызывает UNiagaraExternalEditUtilities::SetSystemData(System, SystemData, Context)
293 Вызывает Error(Context.Errors)
```

<a id="sym-334631"></a>

## UNiagaraToolset_System::SetEmitterData

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 296 · function

```
void UNiagaraToolset_System::SetEmitterData(const FNiagaraExt_StackItemReference & Emitter,const FNiagaraExt_EmitterData & EmitterData)
```

AST · строки 296–301

```
298 Объявляет — FNiagaraExternalEditContext Context(Emitter);
299 Вызывает UNiagaraExternalEditUtilities::SetEmitterData(Emitter, EmitterData, Context)
300 Вызывает Error(Context.Errors)
```

<a id="sym-334632"></a>

## UNiagaraToolset_System::SetRendererData

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 303 · function

```
void UNiagaraToolset_System::SetRendererData(const FNiagaraExt_StackItemReference & Renderer,const FNiagaraExt_RendererData & RendererData)
```

AST · строки 303–308

```
305 Объявляет — FNiagaraExternalEditContext Context(Renderer);
306 Вызывает UNiagaraExternalEditUtilities::SetRendererData(Renderer, RendererData, Context)
307 Вызывает Error(Context.Errors)
```

<a id="sym-334633"></a>

## UNiagaraToolset_System::AddEmitter

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 310 · function

```
FNiagaraExt_EmitterTopology UNiagaraToolset_System::AddEmitter(UNiagaraSystem * System,UNiagaraEmitter * TemplateEmitter,FName EmitterName)
```

AST · строки 310–317

```
312 Объявляет — FNiagaraExternalEditContext Context(System);
313 Объявляет — FNiagaraExt_EmitterTopology Topology;
314 Вызывает UNiagaraExternalEditUtilities::AddEmitter(TemplateEmitter, EmitterName, Topology, Context)
315 Вызывает Error(Context.Errors)
316 Возвращает Topology
```

<a id="sym-334634"></a>

## UNiagaraToolset_System::RemoveEmitter

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 319 · function

```
void UNiagaraToolset_System::RemoveEmitter(const FNiagaraExt_StackItemReference & EmitterToRemove)
```

AST · строки 319–324

```
321 Объявляет — FNiagaraExternalEditContext Context(EmitterToRemove);
322 Вызывает UNiagaraExternalEditUtilities::RemoveEmitter(EmitterToRemove, Context)
323 Вызывает Error(Context.Errors)
```

<a id="sym-334635"></a>

## UNiagaraToolset_System::AddRenderer

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 326 · function

```
FNiagaraExt_RendererRef UNiagaraToolset_System::AddRenderer(const FNiagaraExt_StackItemReference & NewRendererLocation,const TSubclassOf<UNiagaraRendererProperties> RendererClass)
```

AST · строки 326–333

```
328 Объявляет — FNiagaraExternalEditContext Context(NewRendererLocation);
329 Объявляет — FNiagaraExt_RendererRef Ref;
330 Вызывает UNiagaraExternalEditUtilities::AddRenderer(NewRendererLocation, RendererClass, Ref, Context)
331 Вызывает Error(Context.Errors)
332 Возвращает Ref
```

<a id="sym-334636"></a>

## UNiagaraToolset_System::RemoveRenderer

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 335 · function

```
void UNiagaraToolset_System::RemoveRenderer(const FNiagaraExt_StackItemReference & RendererToRemove)
```

AST · строки 335–340

```
337 Объявляет — FNiagaraExternalEditContext Context(RendererToRemove);
338 Вызывает UNiagaraExternalEditUtilities::RemoveRenderer(RendererToRemove, Context)
339 Вызывает Error(Context.Errors)
```

<a id="sym-334637"></a>

## UNiagaraToolset_System::AddModule

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 342 · function

```
FNiagaraExt_ModuleTopology UNiagaraToolset_System::AddModule(const FNiagaraExt_StackItemReference & ModuleLocationRef,const UNiagaraScript * ModuleAsset)
```

AST · строки 342–349

```
344 Объявляет — FNiagaraExternalEditContext Context(ModuleLocationRef);
345 Объявляет — FNiagaraExt_ModuleTopology Topology;
346 Вызывает UNiagaraExternalEditUtilities::AddModule(ModuleLocationRef, ModuleAsset, Topology, Context)
347 Вызывает Error(Context.Errors)
348 Возвращает Topology
```

<a id="sym-334638"></a>

## UNiagaraToolset_System::RemoveModule

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 351 · function

```
void UNiagaraToolset_System::RemoveModule(const FNiagaraExt_StackItemReference & ModuleToRemove)
```

AST · строки 351–356

```
353 Объявляет — FNiagaraExternalEditContext Context(ModuleToRemove);
354 Вызывает UNiagaraExternalEditUtilities::RemoveModule(ModuleToRemove, Context)
355 Вызывает Error(Context.Errors)
```

<a id="sym-334639"></a>

## UNiagaraToolset_System::SetModuleEnabled

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 358 · function

```
void UNiagaraToolset_System::SetModuleEnabled(const FNiagaraExt_StackItemReference & ModuleRef,bool bEnabled)
```

AST · строки 358–363

```
360 Объявляет — FNiagaraExternalEditContext Context(ModuleRef);
361 Вызывает UNiagaraExternalEditUtilities::SetModuleEnabled(ModuleRef, bEnabled, Context)
362 Вызывает Error(Context.Errors)
```

<a id="sym-334640"></a>

## UNiagaraToolset_System::AddSetParametersModule

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 365 · function

```
FNiagaraExt_ModuleTopology UNiagaraToolset_System::AddSetParametersModule(const FNiagaraExt_StackItemReference & ModuleLocationRef,const TArray<FNiagaraExt_SetParameterEntry> & Parameters)
```

AST · строки 365–372

```
367 Объявляет — FNiagaraExternalEditContext Context(ModuleLocationRef);
368 Объявляет — FNiagaraExt_ModuleTopology Topology;
369 Вызывает UNiagaraExternalEditUtilities::AddSetParametersModule(ModuleLocationRef, Parameters, Topology, Context)
370 Вызывает Error(Context.Errors)
371 Возвращает Topology
```

<a id="sym-334641"></a>

## UNiagaraToolset_System::AddSetParameterEntry

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 374 · function

```
FNiagaraExt_ModuleTopology UNiagaraToolset_System::AddSetParameterEntry(const FNiagaraExt_StackItemReference & ModuleRef,const FNiagaraExt_SetParameterEntry & Entry)
```

AST · строки 374–381

```
376 Объявляет — FNiagaraExternalEditContext Context(ModuleRef);
377 Объявляет — FNiagaraExt_ModuleTopology Topology;
378 Вызывает UNiagaraExternalEditUtilities::AddSetParameterEntry(ModuleRef, Entry, Topology, Context)
379 Вызывает Error(Context.Errors)
380 Возвращает Topology
```

<a id="sym-334642"></a>

## UNiagaraToolset_System::RemoveSetParameterEntry

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 383 · function

```
void UNiagaraToolset_System::RemoveSetParameterEntry(const FNiagaraExt_StackItemReference & ModuleRef,FName ParameterName)
```

AST · строки 383–388

```
385 Объявляет — FNiagaraExternalEditContext Context(ModuleRef);
386 Вызывает UNiagaraExternalEditUtilities::RemoveSetParameterEntry(ModuleRef, ParameterName, Context)
387 Вызывает Error(Context.Errors)
```

<a id="sym-334643"></a>

## UNiagaraToolset_System::AddUserVariables

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 390 · function

```
void UNiagaraToolset_System::AddUserVariables(UNiagaraSystem * System,const TArray<FNiagaraExt_UserVariable> & VariablesToAdd)
```

AST · строки 390–422

```
392 Объявляет — FNiagaraExternalEditContext Context(System);
393 Перебор — for (const FNiagaraExt_UserVariable& VarToAdd : VariablesToAdd)
395   Если (!VarToAdd.DefaultValue.IsValid())
397     Объявляет — const int32 TypeSize = VarToAdd.Type.GetSize();
398     Если (TypeSize > 0)
400       Объявляет — FNiagaraExt_UserVariable VarWithDefault = VarToAdd;
401       Объявляет — TArray<uint8> ZeroBytes;
402       Вызывает ZeroBytes.SetNumZeroed(TypeSize)
403       Объявляет — FNiagaraVariant ZeroVariant;
404       Вызывает ZeroVariant.SetBytes(ZeroBytes.GetData(), TypeSize)
405       Вызывает VarWithDefault.DefaultValue.Set(VarToAdd.Type, ZeroVariant)
406       Вызывает UNiagaraExternalEditUtilities::AddUserVariable(System, VarWithDefault, Context)
408     Иначе
410       Вызывает Context.Error(FText::Format( LOCTEXT("AddUserVariables_ZeroSizeType", "Cannot add user variable '{0}': type '{1}' has no fixed size (object or interface type) and no default value was provided. Specify an explicit default value."), FText::FromName(VarToAdd.Name), FText::FromString(VarToAdd.Type.GetName())))
416   Иначе
418     Вызывает UNiagaraExternalEditUtilities::AddUserVariable(System, VarToAdd, Context)
421 Вызывает Error(Context.Errors)
```

<a id="sym-334644"></a>

## UNiagaraToolset_System::RemoveUserVariables

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 424 · function

```
void UNiagaraToolset_System::RemoveUserVariables(UNiagaraSystem * System,const TArray<FNiagaraExt_Variable> & VariablesToRemove)
```

AST · строки 424–432

```
426 Объявляет — FNiagaraExternalEditContext Context(System);
427 Перебор — for(auto& VarToRemove : VariablesToRemove)
429   Вызывает UNiagaraExternalEditUtilities::RemoveUserVariable(System, VarToRemove, Context)
431 Вызывает Error(Context.Errors)
```

<a id="sym-334645"></a>

## UNiagaraToolset_System::SetStackInputData

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 434 · function

```
FNiagaraExt_StackInputValue UNiagaraToolset_System::SetStackInputData(const FNiagaraExt_StackItemReference & InputItemRef,const FNiagaraExt_StackInputValue & InputData)
```

AST · строки 434–442

```
436 Объявляет — FNiagaraExternalEditContext Context(InputItemRef);
437 Вызывает UNiagaraExternalEditUtilities::SetStackInputData(InputItemRef, InputData, Context)
438 Вызывает Error(Context.Errors)
439 Объявляет — FNiagaraExt_StackInputValue Result;
440 Вызывает UNiagaraExternalEditUtilities::GetStackInputData(InputItemRef, Result, Context)
441 Возвращает Result
```

<a id="sym-334646"></a>

## __anonb98030f90111::FormatContextErrors

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 451 · function

```
FString __anonb98030f90111::FormatContextErrors(const TArray<FText> & Errors)
```

AST · строки 451–464

```
453 Если (Errors.IsEmpty())
455   Возвращает FString()
457 Объявляет — TArray<FString> Lines;
458 Вызывает Lines.Reserve(Errors.Num())
459 Перебор — for (const FText& Err : Errors)
461   Вызывает Lines.Add(Err.ToString())
463 Возвращает FString::Join(Lines, TEXT("\n"))
```

<a id="sym-334647"></a>

## __anonb98030f90111::RunWhenCompileComplete

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 475 · function

```
void __anonb98030f90111::RunWhenCompileComplete(UNiagaraSystem * System,TFunction<void (UNiagaraSystem *,const FString &)> && OnDone)
```

AST · строки 475–522

```
479 Если (System == nullptr)
481   Вызывает OnDone(nullptr, TEXT("System is null."))
482   Завершает вызов без значения
485 Объявляет — const bool bBusy = System->HasActiveCompilations() || System->HasOutstandingCompilationRequests(/*bIncludingGPUShaders=*/false);
487 Если (!bBusy)
489   Вызывает OnDone(System, FString())
490   Завершает вызов без значения
493 Объявляет — TWeakObjectPtr<UNiagaraSystem> WeakSystem(System);
495 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [WeakSystem, OnDone = MoveTemp(OnDone), StartTime = FPlatformTime::Seconds()](float) mutable -> bool { UNiagaraSystem* LiveSystem = WeakSystem.Get(); if (LiveSystem == nullptr) { OnDone(nullptr, TEXT("System was destroyed before compile completed.")); return false; } if (LiveSystem->HasActiveCompilations() || LiveSystem->HasOutstandingCompilationRequests(/*bIncludingGPUShaders=*/false)) { const double Timeout = NiagaraToolsetCompileWaitTimeoutSeconds; if (FPlatformTime::Seconds() - StartTime > Timeout) { OnDone(LiveSystem, FString::Printf( TEXT("Timed out after %.0f seconds waiting for Niagara System compile to complete."), Timeout)); return false; } return true; } OnDone(LiveSystem, FString()); return false; }))
```

<a id="sym-334648"></a>

## __anonb98030f90111::RunWhenCompileComplete::__anonb98030f90202

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 497 · function

```
__anonb98030f90111::RunWhenCompileComplete::__anonb98030f90202(float)
```

Лямбда AST · строки 497–521

```
496 Захват лямбды — [WeakSystem, OnDone = MoveTemp(OnDone), StartTime = FPlatformTime::Seconds()]
498 Объявляет — UNiagaraSystem* LiveSystem = WeakSystem.Get();
499 Если (LiveSystem == nullptr)
501   Вызывает OnDone(nullptr, TEXT("System was destroyed before compile completed."))
502   Возвращает false
505 Если (LiveSystem->HasActiveCompilations() || LiveSystem->HasOutstandingCompilationRequests(/*bIncludingGPUShaders=*/false))
508   Объявляет — const double Timeout = NiagaraToolsetCompileWaitTimeoutSeconds;
509   Если (FPlatformTime::Seconds() - StartTime > Timeout)
511     Вызывает OnDone(LiveSystem, FString::Printf( TEXT("Timed out after %.0f seconds waiting for Niagara System compile to complete."), Timeout))
514     Возвращает false
516   Возвращает true
519 Вызывает OnDone(LiveSystem, FString())
520 Возвращает false
```

<a id="sym-334649"></a>

## __anonb98030f90111::CollectStackIssuesForAsync

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 526 · function

```
void __anonb98030f90111::CollectStackIssuesForAsync(UNiagaraSystem * System,FNiagaraExt_StackIssues & OutIssues,FString & OutErrorText)
```

AST · строки 526–531

```
528 Объявляет — FNiagaraExternalEditContext Context(System);
529 Вызывает UNiagaraExternalEditUtilities::GetStackIssues(System, OutIssues, Context)
530 Записывает в OutErrorText значение FormatContextErrors(Context.Errors)
```

<a id="sym-334650"></a>

## __anonb98030f90111::CollectCompileStateForAsync

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 536 · function

```
void __anonb98030f90111::CollectCompileStateForAsync(UNiagaraSystem * System,FNiagaraExt_SystemCompileState & OutState,FString & OutErrorText)
```

AST · строки 536–541

```
538 Объявляет — FNiagaraExternalEditContext Context(System);
539 Вызывает UNiagaraExternalEditUtilities::GetSystemCompileState(System, OutState, Context)
540 Записывает в OutErrorText значение FormatContextErrors(Context.Errors)
```

<a id="sym-334651"></a>

## UNiagaraToolset_System::GetSystemCompileState

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 544 · function

```
UNiagaraToolset_AsyncSystemCompileState * UNiagaraToolset_System::GetSystemCompileState(UNiagaraSystem * System)
```

AST · строки 544–578

```
546 Объявляет — UNiagaraToolset_AsyncSystemCompileState* Result = NewObject<UNiagaraToolset_AsyncSystemCompileState>();
548 Если (System == nullptr)
550   Вызывает Result->SetError(TEXT("System is null."))
551   Возвращает Result
554 Объявляет — TStrongObjectPtr<UNiagaraToolset_AsyncSystemCompileState> StrongResult(Result);
556 Вызывает RunWhenCompileComplete(System, [StrongResult = MoveTemp(StrongResult)](UNiagaraSystem* LiveSystem, const FString& Error) mutable { if (!Error.IsEmpty()) { StrongResult->SetError(Error); return; } FNiagaraExt_SystemCompileState State; FString ErrorText; CollectCompileStateForAsync(LiveSystem, State, ErrorText); if (!ErrorText.IsEmpty()) { StrongResult->SetError(ErrorText); return; } StrongResult->SetValue(State); })
577 Возвращает Result
```

<a id="sym-334652"></a>

## UNiagaraToolset_System::GetSystemCompileState::__anonb98030f90302

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 558 · function

```
UNiagaraToolset_System::GetSystemCompileState::__anonb98030f90302(UNiagaraSystem* LiveSystem, const FString& Error)
```

Лямбда AST · строки 558–575

```
557 Захват лямбды — [StrongResult = MoveTemp(StrongResult)]
559 Если (!Error.IsEmpty())
561   Вызывает StrongResult->SetError(Error)
562   Завершает вызов без значения
565 Объявляет — FNiagaraExt_SystemCompileState State;
566 Объявляет — FString ErrorText;
567 Вызывает CollectCompileStateForAsync(LiveSystem, State, ErrorText)
569 Если (!ErrorText.IsEmpty())
571   Вызывает StrongResult->SetError(ErrorText)
572   Завершает вызов без значения
574 Вызывает StrongResult->SetValue(State)
```

<a id="sym-334653"></a>

## UNiagaraToolset_System::GetStackIssues

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 580 · function

```
UNiagaraToolset_AsyncStackIssues * UNiagaraToolset_System::GetStackIssues(UNiagaraSystem * System)
```

AST · строки 580–614

```
582 Объявляет — UNiagaraToolset_AsyncStackIssues* Result = NewObject<UNiagaraToolset_AsyncStackIssues>();
584 Если (System == nullptr)
586   Вызывает Result->SetError(TEXT("System is null."))
587   Возвращает Result
590 Объявляет — TStrongObjectPtr<UNiagaraToolset_AsyncStackIssues> StrongResult(Result);
592 Вызывает RunWhenCompileComplete(System, [StrongResult = MoveTemp(StrongResult)](UNiagaraSystem* LiveSystem, const FString& Error) mutable { if (!Error.IsEmpty()) { StrongResult->SetError(Error); return; } FNiagaraExt_StackIssues Issues; FString ErrorText; CollectStackIssuesForAsync(LiveSystem, Issues, ErrorText); if (!ErrorText.IsEmpty()) { StrongResult->SetError(ErrorText); return; } StrongResult->SetValue(Issues); })
613 Возвращает Result
```

<a id="sym-334654"></a>

## UNiagaraToolset_System::GetStackIssues::__anonb98030f90402

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 594 · function

```
UNiagaraToolset_System::GetStackIssues::__anonb98030f90402(UNiagaraSystem* LiveSystem, const FString& Error)
```

Лямбда AST · строки 594–611

```
593 Захват лямбды — [StrongResult = MoveTemp(StrongResult)]
595 Если (!Error.IsEmpty())
597   Вызывает StrongResult->SetError(Error)
598   Завершает вызов без значения
601 Объявляет — FNiagaraExt_StackIssues Issues;
602 Объявляет — FString ErrorText;
603 Вызывает CollectStackIssuesForAsync(LiveSystem, Issues, ErrorText)
605 Если (!ErrorText.IsEmpty())
607   Вызывает StrongResult->SetError(ErrorText)
608   Завершает вызов без значения
610 Вызывает StrongResult->SetValue(Issues)
```

<a id="sym-334655"></a>

## UNiagaraToolset_System::ApplyStackIssueFix

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 616 · function

```
UNiagaraToolset_AsyncApplyStackIssueFixResult * UNiagaraToolset_System::ApplyStackIssueFix(UNiagaraSystem * System,FString IssueId,FString FixId)
```

AST · строки 616–687

```
618 Объявляет — UNiagaraToolset_AsyncApplyStackIssueFixResult* Result = NewObject<UNiagaraToolset_AsyncApplyStackIssueFixResult>();
620 Если (System == nullptr)
622   Вызывает Result->SetError(TEXT("System is null."))
623   Возвращает Result
626 Объявляет — TStrongObjectPtr<UNiagaraToolset_AsyncApplyStackIssueFixResult> StrongResult(Result);
630 Вызывает RunWhenCompileComplete(System, [StrongResult, IssueId = MoveTemp(IssueId), FixId = MoveTemp(FixId)](UNiagaraSystem* LiveSystem, const FString& Error) mutable { if (!Error.IsEmpty()) { StrongResult->SetError(Error); return; } // Apply — engine utility fills bApplied + AppliedFixDescription. FNiagaraExt_ApplyStackIssueFixResult ApplyResult; FString ApplyErrorText; { FNiagaraExternalEditContext Context(LiveSystem); UNiagaraExternalEditUtilities::ApplyStackIssueFix(LiveSystem, IssueId, FixId, ApplyResult, Context); ApplyErrorText = FormatContextErrors(Context.Errors); } if (!ApplyErrorText.IsEmpty()) { // Issue-not-found, ambiguous, Link-style, unbound delegate — all report via // Context.Errors and leave bApplied == false. Surface the error text on the // async result. StrongResult->SetError(ApplyErrorText); return; } // Step 2: wait for the compile (if any) that the fix just kicked off, then // collect PostFixIssues into the composite toolset result. RunWhenCompileComplete(LiveSystem, [StrongResult = MoveTemp(StrongResult), ApplyResult = MoveTemp(ApplyResult)](UNiagaraSystem* PostFixSystem, const FString& PostError) mutable { if (!PostError.IsEmpty()) { StrongResult->SetError(PostError); return; } FNiagaraToolset_ApplyStackIssueFixResult Composite; Composite.ApplyResult = MoveTemp(ApplyResult); FString IssuesErrorText; CollectStackIssuesForAsync(PostFixSystem, Composite.PostFixIssues, IssuesErrorText); if (!IssuesErrorText.IsEmpty()) { // Fix itself ran (Composite.ApplyResult.bApplied is true) but the post-fix // collection failed. Surface the error so the tool call sees why. StrongResult->SetError(IssuesErrorText); return; } StrongResult->SetValue(Composite); }); })
686 Возвращает Result
```

<a id="sym-334656"></a>

## UNiagaraToolset_System::ApplyStackIssueFix::__anonb98030f90502

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 632 · function

```
UNiagaraToolset_System::ApplyStackIssueFix::__anonb98030f90502(UNiagaraSystem* LiveSystem, const FString& Error)
```

Лямбда AST · строки 632–684

```
631 Захват лямбды — [StrongResult, IssueId = MoveTemp(IssueId), FixId = MoveTemp(FixId)]
633 Если (!Error.IsEmpty())
635   Вызывает StrongResult->SetError(Error)
636   Завершает вызов без значения
640 Объявляет — FNiagaraExt_ApplyStackIssueFixResult ApplyResult;
641 Объявляет — FString ApplyErrorText;
643 Объявляет — FNiagaraExternalEditContext Context(LiveSystem);
644 Вызывает UNiagaraExternalEditUtilities::ApplyStackIssueFix(LiveSystem, IssueId, FixId, ApplyResult, Context)
645 Записывает в ApplyErrorText значение FormatContextErrors(Context.Errors)
648 Если (!ApplyErrorText.IsEmpty())
653   Вызывает StrongResult->SetError(ApplyErrorText)
654   Завершает вызов без значения
659 Вызывает RunWhenCompileComplete(LiveSystem, [StrongResult = MoveTemp(StrongResult), ApplyResult = MoveTemp(ApplyResult)](UNiagaraSystem* PostFixSystem, const FString& PostError) mutable { if (!PostError.IsEmpty()) { StrongResult->SetError(PostError); return; } FNiagaraToolset_ApplyStackIssueFixResult Composite; Composite.ApplyResult = MoveTemp(ApplyResult); FString IssuesErrorText; CollectStackIssuesForAsync(PostFixSystem, Composite.PostFixIssues, IssuesErrorText); if (!IssuesErrorText.IsEmpty()) { // Fix itself ran (Composite.ApplyResult.bApplied is true) but the post-fix // collection failed. Surface the error so the tool call sees why. StrongResult->SetError(IssuesErrorText); return; } StrongResult->SetValue(Composite); })
```

<a id="sym-334657"></a>

## UNiagaraToolset_System::ApplyStackIssueFix::__anonb98030f90502::__anonb98030f90602

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.cpp, строка 661 · function

```
UNiagaraToolset_System::ApplyStackIssueFix::__anonb98030f90502::__anonb98030f90602(UNiagaraSystem* PostFixSystem, const FString& PostError)
```

Лямбда AST · строки 661–683

```
660 Захват лямбды — [StrongResult = MoveTemp(StrongResult), ApplyResult = MoveTemp(ApplyResult)]
662 Если (!PostError.IsEmpty())
664   Вызывает StrongResult->SetError(PostError)
665   Завершает вызов без значения
668 Объявляет — FNiagaraToolset_ApplyStackIssueFixResult Composite;
669 Записывает в Composite.ApplyResult значение MoveTemp(ApplyResult)
671 Объявляет — FString IssuesErrorText;
672 Вызывает CollectStackIssuesForAsync(PostFixSystem, Composite.PostFixIssues, IssuesErrorText)
674 Если (!IssuesErrorText.IsEmpty())
678   Вызывает StrongResult->SetError(IssuesErrorText)
679   Завершает вызов без значения
682 Вызывает StrongResult->SetValue(Composite)
```

<a id="sym-334658"></a>

## UNiagaraToolset_AsyncSystemCompileState::SetValue

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 17 · function

```
bool UNiagaraToolset_AsyncSystemCompileState::SetValue(const FNiagaraExt_SystemCompileState & InValue)
```

AST · строки 17–20

```
19 Возвращает MaybeBroadcastSuccessfulCompletion(FNiagaraExt_SystemCompileState(InValue), Value)
```

<a id="sym-334659"></a>

## UNiagaraToolset_AsyncStackIssues::SetValue

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 33 · function

```
bool UNiagaraToolset_AsyncStackIssues::SetValue(const FNiagaraExt_StackIssues & InValue)
```

AST · строки 33–36

```
35 Возвращает MaybeBroadcastSuccessfulCompletion(FNiagaraExt_StackIssues(InValue), Value)
```

<a id="sym-334660"></a>

## UNiagaraToolset_AsyncApplyStackIssueFixResult::SetValue

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 63 · function

```
bool UNiagaraToolset_AsyncApplyStackIssueFixResult::SetValue(const FNiagaraToolset_ApplyStackIssueFixResult & InValue)
```

AST · строки 63–66

```
65 Возвращает MaybeBroadcastSuccessfulCompletion(FNiagaraToolset_ApplyStackIssueFixResult(InValue), Value)
```

<a id="sym-334661"></a>

## UNiagaraToolset_System::GetAvailableDynamicInputs

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 101 · prototype

```
TArray<UNiagaraScript * > UNiagaraToolset_System::GetAvailableDynamicInputs(const FNiagaraTypeDefinition & Type)
```

[Разбор связанной реализации](symbols-0335.md#sym-334603)

Комментарий исходника

```
Returns all available Dynamic Input Module assets compatible with the given type.
Dynamic inputs provide procedural value generation for module parameters.

@param Type The Niagara type definition to find compatible dynamic inputs for
@return Array of dynamic input script assets that can be used with the specified type
```

<a id="sym-334662"></a>

## UNiagaraToolset_System::CreateNiagaraSystem

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 113 · prototype

```
UNiagaraSystem * UNiagaraToolset_System::CreateNiagaraSystem(FString AssetName,FString AssetPath,UNiagaraSystem * TemplateSystem)
```

[Разбор связанной реализации](symbols-0335.md#sym-334604)

Комментарий исходника

```
Creates a new Niagara System asset.
The new system will be based on the template system, inheriting its configuration and emitters.

@param AssetName Name of the new asset (without path or extension)
@param AssetPath Directory path where the new asset will be created
@param TemplateSystem Template system to base the new system on (required)
@return The newly created Niagara System asset if successful, nullptr otherwise
```

<a id="sym-334663"></a>

## UNiagaraToolset_System::GetSystemSchema

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 126 · prototype

```
FNiagaraExt_SystemSchema UNiagaraToolset_System::GetSystemSchema()
```

[Разбор связанной реализации](symbols-0335.md#sym-334605)

Комментарий исходника

```
Returns property schema for Niagara System.
Describes all available properties and their types that can be set on a Niagara System.

@return Schema describing all system-level properties
```

<a id="sym-334664"></a>

## UNiagaraToolset_System::GetEmitterSchema

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 135 · prototype

```
FNiagaraExt_EmitterSchema UNiagaraToolset_System::GetEmitterSchema()
```

[Разбор связанной реализации](symbols-0335.md#sym-334606)

Комментарий исходника

```
Returns property schema for Niagara Emitter.
Describes all available properties and their types that can be set on a Niagara Emitter.

@return Schema describing all emitter-level properties
```

<a id="sym-334665"></a>

## UNiagaraToolset_System::GetRendererSchema

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 145 · prototype

```
FNiagaraExt_RendererSchema UNiagaraToolset_System::GetRendererSchema(TSubclassOf<UNiagaraRendererProperties> RendererClass)
```

[Разбор связанной реализации](symbols-0335.md#sym-334607)

Комментарий исходника

```
Returns property schema for a specific Renderer class.
Describes all available properties and their types for the given renderer type.

@param RendererClass The renderer class to get the schema for (e.g., UNiagaraSpriteRendererProperties)
@return Schema describing all properties for the specified renderer class
```

<a id="sym-334666"></a>

## UNiagaraToolset_System::GetDataInterfaceSchema

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 155 · prototype

```
FNiagaraExt_DataInterfaceSchema UNiagaraToolset_System::GetDataInterfaceSchema(TSubclassOf<UNiagaraDataInterface> DataInterfaceClass)
```

[Разбор связанной реализации](symbols-0335.md#sym-334608)

Комментарий исходника

```
Returns property schema for a specific Data Interface class.
Describes all available properties and their types for the given data interface type.

@param DataInterfaceClass The data interface class to get the schema for
@return Schema describing all properties for the specified data interface class
```

<a id="sym-334667"></a>

## UNiagaraToolset_System::GetStackInputSchema

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 165 · prototype

```
FNiagaraExt_StackInputSchema UNiagaraToolset_System::GetStackInputSchema(const FNiagaraExt_StackItemReference & InputReference)
```

[Разбор связанной реализации](symbols-0335.md#sym-334609)

Комментарий исходника

```
Returns schema for a single module input in the stack.
Describes the type, metadata, and configuration options for a specific input parameter.

@param InputReference Reference to the stack input to get the schema for
@return Schema describing the input's type and available configuration
```

<a id="sym-334668"></a>

## UNiagaraToolset_System::GetModuleSchema

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 175 · prototype

```
FNiagaraExt_ModuleSchema UNiagaraToolset_System::GetModuleSchema(const FNiagaraExt_StackItemReference & ModuleReference)
```

[Разбор связанной реализации](symbols-0335.md#sym-334610)

Комментарий исходника

```
Returns schema for a module and all its inputs.
Call this after seeing a module in topology to understand what inputs it exposes.

@param ModuleReference Reference to the module to get the schema for
@return Schema describing the module's inputs and their types
```

<a id="sym-334669"></a>

## UNiagaraToolset_System::GetDynamicInputSchema

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 185 · prototype

```
FNiagaraExt_DynamicInputSchema UNiagaraToolset_System::GetDynamicInputSchema(const FNiagaraExt_StackItemReference & DynamicInputReference)
```

[Разбор связанной реализации](symbols-0335.md#sym-334611)

Комментарий исходника

```
Returns schema for a dynamic input module in the stack.
Describes the inputs and configuration for a procedural value generator.

@param DynamicInputReference Reference to the dynamic input to get the schema for
@return Schema describing the dynamic input's parameters and their types
```

<a id="sym-334670"></a>

## UNiagaraToolset_System::GetModuleSchemaFromAsset

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 195 · prototype

```
FNiagaraExt_ModuleSchema UNiagaraToolset_System::GetModuleSchemaFromAsset(const UNiagaraScript * ModuleAsset)
```

[Разбор связанной реализации](symbols-0335.md#sym-334612)

Комментарий исходника

```
Returns schema for a module asset.
Standalone function that doesn't require a system context - useful for browsing available modules.

@param ModuleAsset The module script asset to get the schema for
@return Schema describing the module's inputs and their types
```

<a id="sym-334671"></a>

## UNiagaraToolset_System::GetDynamicInputSchemaFromAsset

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 205 · prototype

```
FNiagaraExt_DynamicInputSchema UNiagaraToolset_System::GetDynamicInputSchemaFromAsset(const UNiagaraScript * DynamicInputAsset)
```

[Разбор связанной реализации](symbols-0335.md#sym-334613)

Комментарий исходника

```
Returns schema for a dynamic input asset.
Standalone function that doesn't require a system context - useful for browsing available dynamic inputs.

@param DynamicInputAsset The dynamic input script asset to get the schema for
@return Schema describing the dynamic input's parameters and their types
```

<a id="sym-334672"></a>

## UNiagaraToolset_System::GetSystemSummary

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 218 · prototype

```
FNiagaraExt_SystemSummary UNiagaraToolset_System::GetSystemSummary(UNiagaraSystem * System)
```

[Разбор связанной реализации](symbols-0335.md#sym-334614)

Комментарий исходника

```
Returns lightweight system metadata: name, user variables, and one summary entry per emitter.
Use this for first contact with an unfamiliar system. For full structural detail call GetEmitterTopology per emitter.

@param System The Niagara System to summarise.
@return Summary containing system name, user variables, and per-emitter metadata.
```

<a id="sym-334673"></a>

## UNiagaraToolset_System::GetEmitterSummary

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 228 · prototype

```
FNiagaraExt_EmitterSummary UNiagaraToolset_System::GetEmitterSummary(const FNiagaraExt_StackItemReference & EmitterRef)
```

[Разбор связанной реализации](symbols-0335.md#sym-334615)

Комментарий исходника

```
Returns lightweight emitter metadata: name, enabled state, sim target, renderer classes.
Use this when you only need to check metadata without walking the full emitter structure.

@param EmitterRef Reference to the emitter to summarise.
@return Summary containing emitter name, enabled, sim target, de-duplicated renderer classes.
```

<a id="sym-334674"></a>

## UNiagaraToolset_System::GetEmitterTopology

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 247 · prototype

```
FNiagaraExt_EmitterTopology UNiagaraToolset_System::GetEmitterTopology(const FNiagaraExt_StackItemReference & EmitterRef)
```

[Разбор связанной реализации](symbols-0335.md#sym-334616)

Комментарий исходника

```
Returns full emitter topology: four script stacks with all modules and inputs, renderer references.
All fields always populated. The returned topology carries no input values; call GetEmitterInputValues in parallel.
Note: mutation endpoints (AddEmitter, AddModule) also return topology structs — input values require a separate data call.

@param EmitterRef Reference to the emitter to describe.
@return Emitter topology with all four script stacks and renderer references fully walked.
```

<a id="sym-334675"></a>

## UNiagaraToolset_System::GetScriptStackTopology

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 257 · prototype

```
FNiagaraExt_ScriptStackTopology UNiagaraToolset_System::GetScriptStackTopology(const FNiagaraExt_StackItemReference & ScriptRef)
```

[Разбор связанной реализации](symbols-0335.md#sym-334617)

Комментарий исходника

```
Returns script stack topology: all modules and their inputs in execution order.
All fields always populated.

@param ScriptRef Reference to the script stack to describe.
@return Script stack topology with all modules and inputs fully walked.
```

<a id="sym-334676"></a>

## UNiagaraToolset_System::GetModuleTopology

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 267 · prototype

```
FNiagaraExt_ModuleTopology UNiagaraToolset_System::GetModuleTopology(const FNiagaraExt_StackItemReference & ModuleRef)
```

[Разбор связанной реализации](symbols-0335.md#sym-334618)

Комментарий исходника

```
Returns module topology: metadata and all inputs (name/type/visibility only, no values).
All fields always populated.

@param ModuleRef Reference to the module to describe.
@return Module topology with all inputs in walk order.
```

<a id="sym-334677"></a>

## UNiagaraToolset_System::GetStackInputTopology

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 277 · prototype

```
FNiagaraExt_StackInputTopology UNiagaraToolset_System::GetStackInputTopology(const FNiagaraExt_StackItemReference & StackInputRef)
```

[Разбор связанной реализации](symbols-0335.md#sym-334619)

Комментарий исходника

```
Returns stack input topology: name, type, visibility, editability. No value payload.
For the resolved value call GetStackInputData. For a dynamic-input chain call GetDynamicInputChain.

@param StackInputRef Reference to the stack input to describe.
@return Input topology with structural metadata only.
```

<a id="sym-334678"></a>

## UNiagaraToolset_System::GetUserVariables

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 290 · prototype

```
FNiagaraExt_UserVariables UNiagaraToolset_System::GetUserVariables(UNiagaraSystem * System)
```

[Разбор связанной реализации](symbols-0335.md#sym-334620)

Комментарий исходника

```
Returns all user variables defined on the system.
User variables are parameters exposed for external control and can be overridden per component instance.

@param System The Niagara System to retrieve user variables from
@return Collection of all user variables with their names, types, and default values
```

<a id="sym-334679"></a>

## UNiagaraToolset_System::GetSystemData

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 300 · prototype

```
FNiagaraExt_SystemData UNiagaraToolset_System::GetSystemData(UNiagaraSystem * System)
```

[Разбор связанной реализации](symbols-0335.md#sym-334621)

Комментарий исходника

```
Returns system property values.
Retrieves the current values of all configurable system-level properties.

@param System The Niagara System to retrieve data from
@return Data structure containing all system property values
```

<a id="sym-334680"></a>

## UNiagaraToolset_System::GetEmitterData

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 315 · prototype

```
FNiagaraExt_EmitterData UNiagaraToolset_System::GetEmitterData(const FNiagaraExt_StackItemReference & EmitterRef)
```

[Разбор связанной реализации](symbols-0335.md#sym-334622)

Комментарий исходника

```
Returns emitter property values as a single JSON-string blob in PropertyValues.
The blob contains the full FVersionedNiagaraEmitterData (SimTarget, bLocalSpace, RandomSeed,
FixedBounds, etc.) — fields use C++ PascalCase, must be parsed to read individual values.

For typed access to common metadata (SimTarget, EmitterName, bEnabled, RendererClasses) prefer
GetEmitterSummary — it returns those as named fields directly and avoids a JSON parse step.
Use this endpoint when you need the full property set or a less-common field.

@param EmitterRef Reference to the emitter to retrieve data from
@return Data structure with PropertyValues set to a JSON blob of all emitter properties
```

<a id="sym-334681"></a>

## UNiagaraToolset_System::GetRendererData

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 325 · prototype

```
FNiagaraExt_RendererData UNiagaraToolset_System::GetRendererData(const FNiagaraExt_StackItemReference & RendererRef)
```

[Разбор связанной реализации](symbols-0335.md#sym-334623)

Комментарий исходника

```
Returns renderer property values.
Retrieves the current values of all configurable renderer properties.

@param RendererRef Reference to the renderer to retrieve data from
@return Data structure containing all renderer property values
```

<a id="sym-334682"></a>

## UNiagaraToolset_System::GetStackInputData

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 335 · prototype

```
FNiagaraExt_StackInputValue UNiagaraToolset_System::GetStackInputData(const FNiagaraExt_StackItemReference & StackInputRef)
```

[Разбор связанной реализации](symbols-0335.md#sym-334624)

Комментарий исходника

```
Returns the value of a stack module input.
Retrieves the current value and configuration for a specific module input parameter.

@param StackInputRef Reference to the stack input to retrieve data from
@return The current value and configuration of the input
```

<a id="sym-334683"></a>

## UNiagaraToolset_System::GetEmitterInputValues

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 346 · prototype

```
TArray<FNiagaraExt_ModuleInputValues> UNiagaraToolset_System::GetEmitterInputValues(const FNiagaraExt_StackItemReference & EmitterRef)
```

[Разбор связанной реализации](symbols-0335.md#sym-334625)

Комментарий исходника

```
Returns all resolved input values for every module across all four emitter script stacks.
One FNiagaraExt_ModuleInputValues entry per module, each carrying all its resolved input values.
Call this in parallel with GetEmitterTopology to get both structure and values in two passes.

@param EmitterRef Reference to the emitter to retrieve input values from
@return Array of per-module input value bundles across all four script stacks
```

<a id="sym-334684"></a>

## UNiagaraToolset_System::GetScriptStackInputValues

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 356 · prototype

```
TArray<FNiagaraExt_ModuleInputValues> UNiagaraToolset_System::GetScriptStackInputValues(const FNiagaraExt_StackItemReference & ScriptRef)
```

[Разбор связанной реализации](symbols-0335.md#sym-334626)

Комментарий исходника

```
Returns all resolved input values for every module in the given script stack.
One FNiagaraExt_ModuleInputValues entry per module.

@param ScriptRef Reference to the script stack
@return Array of per-module input value bundles in execution order
```

<a id="sym-334685"></a>

## UNiagaraToolset_System::GetModuleInputValues

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 366 · prototype

```
FNiagaraExt_ModuleInputValues UNiagaraToolset_System::GetModuleInputValues(const FNiagaraExt_StackItemReference & ModuleRef)
```

[Разбор связанной реализации](symbols-0335.md#sym-334627)

Комментарий исходника

```
Returns resolved input values for a single module.
Use when you need values for one specific module without walking the whole emitter.

@param ModuleRef Reference to the module
@return Input value bundle for the module
```

<a id="sym-334686"></a>

## UNiagaraToolset_System::GetDynamicInputChain

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 381 · prototype

```
FNiagaraExt_DynamicInputChainRef UNiagaraToolset_System::GetDynamicInputChain(const FNiagaraExt_StackItemReference & StackInputRef)
```

[Разбор связанной реализации](symbols-0335.md#sym-334628)

Комментарий исходника

```
Returns the full recursive chain for a dynamic input: topology metadata and resolved values at every level.
The starting input must have value mode Dynamic; an error is surfaced otherwise.
The schema expands one full level and emits a typed recursion stub at deeper levels;
the wire format recurses to arbitrary depth matching the underlying chain.

@param StackInputRef Reference to the dynamic input to traverse
@return Recursive chain of entries, each carrying topology metadata and a resolved Value payload
```

<a id="sym-334687"></a>

## UNiagaraToolset_System::GetSystemDependencies

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 395 · prototype

```
FNiagaraExt_SystemDependencies UNiagaraToolset_System::GetSystemDependencies(UNiagaraSystem * System)
```

[Разбор связанной реализации](symbols-0335.md#sym-334629)

Комментарий исходника

```
Returns the four Used* sets (renderers, data interfaces, modules, dynamic inputs)
gathered across all emitters and system scripts.
These sets are not included in topology structs; call this endpoint separately when needed.

@param System The Niagara System to scan
@return Dependency rollup with four distinct asset sets
```

<a id="sym-334688"></a>

## UNiagaraToolset_System::SetSystemData

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 408 · prototype

```
void UNiagaraToolset_System::SetSystemData(UNiagaraSystem * System,const FNiagaraExt_SystemData & SystemData)
```

[Разбор связанной реализации](symbols-0335.md#sym-334630)

Комментарий исходника

```
Sets property values on a Niagara System.
Applies new values to system-level properties based on the provided data structure.

@param System The Niagara System to modify
@param SystemData Data structure containing the property values to set
```

<a id="sym-334689"></a>

## UNiagaraToolset_System::SetEmitterData

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 418 · prototype

```
void UNiagaraToolset_System::SetEmitterData(const FNiagaraExt_StackItemReference & Emitter,const FNiagaraExt_EmitterData & EmitterData)
```

[Разбор связанной реализации](symbols-0335.md#sym-334631)

Комментарий исходника

```
Sets property values on a Niagara Emitter.
Applies new values to emitter-level properties based on the provided data structure.

@param Emitter Reference to the emitter to modify
@param EmitterData Data structure containing the property values to set
```

<a id="sym-334690"></a>

## UNiagaraToolset_System::SetRendererData

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 430 · prototype

```
void UNiagaraToolset_System::SetRendererData(const FNiagaraExt_StackItemReference & Renderer,const FNiagaraExt_RendererData & RendererData)
```

[Разбор связанной реализации](symbols-0335.md#sym-334632)

Комментарий исходника

```
Sets property values on a Niagara Renderer.
Applies new values to renderer properties based on the provided data structure.
Payload shape varies with the concrete renderer class; call GetRendererSchema for the
renderer's class to inspect valid properties before writing.

@param Renderer Reference to the renderer to modify
@param RendererData Data structure containing the property values to set
```

<a id="sym-334691"></a>

## UNiagaraToolset_System::AddUserVariables

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 440 · prototype

```
void UNiagaraToolset_System::AddUserVariables(UNiagaraSystem * System,const TArray<FNiagaraExt_UserVariable> & VariablesToAdd)
```

[Разбор связанной реализации](symbols-0335.md#sym-334643)

Комментарий исходника

```
Adds or updates user variables on a system.
If a variable with the same name already exists, it will be replaced with the new definition.

@param System The Niagara System to add variables to
@param VariablesToAdd Array of user variables to add or update
```

<a id="sym-334692"></a>

## UNiagaraToolset_System::RemoveUserVariables

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 450 · prototype

```
void UNiagaraToolset_System::RemoveUserVariables(UNiagaraSystem * System,const TArray<FNiagaraExt_Variable> & VariablesToRemove)
```

[Разбор связанной реализации](symbols-0335.md#sym-334644)

Комментарий исходника

```
Removes user variables from a system.
Deletes the specified user variables from the system's user parameter collection.

@param System The Niagara System to remove variables from
@param VariablesToRemove Array of variable definitions identifying which variables to remove
```

<a id="sym-334693"></a>

## UNiagaraToolset_System::AddEmitter

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 463 · prototype

```
FNiagaraExt_EmitterTopology UNiagaraToolset_System::AddEmitter(UNiagaraSystem * System,UNiagaraEmitter * TemplateEmitter,FName EmitterName)
```

[Разбор связанной реализации](symbols-0335.md#sym-334633)

Комментарий исходника

```
Adds an emitter to a Niagara System.
The new emitter will be based on the template emitter, inheriting its configuration and modules.
Returns the full emitter topology (no input values — call GetEmitterInputValues for values).

@param System The Niagara System to add the emitter to
@param TemplateEmitter The emitter asset to use as a template for the new emitter
@param EmitterName Name for the new emitter instance
@return Topology of the newly added emitter with all scripts and modules walked
```

<a id="sym-334694"></a>

## UNiagaraToolset_System::RemoveEmitter

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 472 · prototype

```
void UNiagaraToolset_System::RemoveEmitter(const FNiagaraExt_StackItemReference & EmitterToRemove)
```

[Разбор связанной реализации](symbols-0335.md#sym-334634)

Комментарий исходника

```
Removes an emitter from a system.
Deletes the specified emitter and all its associated scripts, modules, and renderers.

@param EmitterToRemove Reference to the emitter to remove from the system
```

<a id="sym-334695"></a>

## UNiagaraToolset_System::AddRenderer

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 485 · prototype

```
FNiagaraExt_RendererRef UNiagaraToolset_System::AddRenderer(const FNiagaraExt_StackItemReference & NewRendererLocation,const TSubclassOf<UNiagaraRendererProperties> RendererClass)
```

[Разбор связанной реализации](symbols-0335.md#sym-334635)

Комментарий исходника

```
Adds a renderer to an emitter.
Creates a new renderer of the specified type and adds it to the emitter's renderer list.
Returns an FNiagaraExt_RendererRef with the new renderer's Index and RendererClass,
usable directly with SetRendererData / GetRendererData without a follow-up topology call.

@param NewRendererLocation Reference specifying which emitter to add the renderer to
@param RendererClass The class of renderer to create (e.g., UNiagaraSpriteRendererProperties)
@return Renderer reference (Index + RendererClass) for the newly added renderer.
```

<a id="sym-334696"></a>

## UNiagaraToolset_System::RemoveRenderer

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 494 · prototype

```
void UNiagaraToolset_System::RemoveRenderer(const FNiagaraExt_StackItemReference & RendererToRemove)
```

[Разбор связанной реализации](symbols-0335.md#sym-334636)

Комментарий исходника

```
Removes a renderer from an emitter.
Deletes the specified renderer from the emitter's renderer list.

@param RendererToRemove Reference to the renderer to remove
```

<a id="sym-334697"></a>

## UNiagaraToolset_System::AddModule

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 506 · prototype

```
FNiagaraExt_ModuleTopology UNiagaraToolset_System::AddModule(const FNiagaraExt_StackItemReference & ModuleLocationRef,const UNiagaraScript * ModuleAsset)
```

[Разбор связанной реализации](symbols-0335.md#sym-334637)

Комментарий исходника

```
Adds a module to a script stack.
The module will be inserted into the specified script's execution stack.
Returns the module topology with all inputs walked (no input values — call GetModuleInputValues for values).

@param ModuleLocationRef Reference specifying where to add the module
@param ModuleAsset The module script asset to add to the stack
@return Topology of the newly added module with all inputs populated
```

<a id="sym-334698"></a>

## UNiagaraToolset_System::RemoveModule

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 515 · prototype

```
void UNiagaraToolset_System::RemoveModule(const FNiagaraExt_StackItemReference & ModuleToRemove)
```

[Разбор связанной реализации](symbols-0335.md#sym-334638)

Комментарий исходника

```
Removes a module from a script stack.
Deletes the specified module and all its inputs from the script's execution stack.

@param ModuleToRemove Reference to the module to remove from the stack
```

<a id="sym-334699"></a>

## UNiagaraToolset_System::SetModuleEnabled

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 525 · prototype

```
void UNiagaraToolset_System::SetModuleEnabled(const FNiagaraExt_StackItemReference & ModuleRef,bool bEnabled)
```

[Разбор связанной реализации](symbols-0335.md#sym-334639)

Комментарий исходника

```
Sets whether a module is enabled.
Disabled modules remain in the stack but don't execute. Current state is visible in module topology.

@param ModuleRef Reference to the module to enable or disable
@param bEnabled True to enable the module, false to disable it
```

<a id="sym-334700"></a>

## UNiagaraToolset_System::AddSetParametersModule

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 538 · prototype

```
FNiagaraExt_ModuleTopology UNiagaraToolset_System::AddSetParametersModule(const FNiagaraExt_StackItemReference & ModuleLocationRef,const TArray<FNiagaraExt_SetParameterEntry> & Parameters)
```

[Разбор связанной реализации](symbols-0335.md#sym-334640)

Комментарий исходника

```
Adds a SetParameters module to a script stack.
Unlike AddModule which requires a script asset, a SetParameters module dynamically assigns
values to named parameters and generates its own internal script. Use this when you need
to set one or more particle/emitter/system parameters directly in the stack.

@param ModuleLocationRef Reference specifying where to add the module
@param Parameters Array of parameter entries, each with a variable (name + type) and an optional default value string
@return Topology of the newly added module, including all its inputs
```

<a id="sym-334701"></a>

## UNiagaraToolset_System::AddSetParameterEntry

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 550 · prototype

```
FNiagaraExt_ModuleTopology UNiagaraToolset_System::AddSetParameterEntry(const FNiagaraExt_StackItemReference & ModuleRef,const FNiagaraExt_SetParameterEntry & Entry)
```

[Разбор связанной реализации](symbols-0335.md#sym-334641)

Комментарий исходника

```
Adds a single parameter to an existing SetParameters module.
The module referenced by ModuleRef must be a SetParameters (UNiagaraNodeAssignment) module.
Use bIsSetParametersModule in the module topology to confirm before calling.

@param ModuleRef Reference to the existing SetParameters module
@param Entry The parameter to add (variable name, type, and optional default value string)
@return Updated topology of the module after the parameter is added
```

<a id="sym-334702"></a>

## UNiagaraToolset_System::RemoveSetParameterEntry

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 561 · prototype

```
void UNiagaraToolset_System::RemoveSetParameterEntry(const FNiagaraExt_StackItemReference & ModuleRef,FName ParameterName)
```

[Разбор связанной реализации](symbols-0335.md#sym-334642)

Комментарий исходника

```
Removes a parameter from an existing SetParameters module by name.
The module referenced by ModuleRef must be a SetParameters (UNiagaraNodeAssignment) module.
Use bIsSetParametersModule in the module topology to confirm before calling.

@param ModuleRef Reference to the existing SetParameters module
@param ParameterName Name of the parameter to remove
```

<a id="sym-334703"></a>

## UNiagaraToolset_System::SetStackInputData

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 572 · prototype

```
FNiagaraExt_StackInputValue UNiagaraToolset_System::SetStackInputData(const FNiagaraExt_StackItemReference & StackInputRef,const FNiagaraExt_StackInputValue & InputData)
```

[Разбор связанной реализации](symbols-0335.md#sym-334645)

Комментарий исходника

```
Sets the value of a stack module input and returns the resulting stored value.
Updates the value and configuration for a specific module input parameter.

@param StackInputRef Reference to the stack input to modify
@param InputData The new value and configuration to apply to the input
@return The value now stored on the input after the operation
```

<a id="sym-334704"></a>

## UNiagaraToolset_System::GetSystemCompileState

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 584 · prototype

```
UNiagaraToolset_AsyncSystemCompileState * UNiagaraToolset_System::GetSystemCompileState(UNiagaraSystem * System)
```

[Разбор связанной реализации](symbols-0335.md#sym-334651)

Комментарий исходника

```
Returns the current compile state of a Niagara System: aggregate status, per-script compile
events, and summary flags. Waits for any in-flight compile to complete before collecting.
@param System The Niagara System to query.
@return Async result whose Value carries aggregate and per-script compile state.
```

<a id="sym-334705"></a>

## UNiagaraToolset_System::GetStackIssues

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 593 · prototype

```
UNiagaraToolset_AsyncStackIssues * UNiagaraToolset_System::GetStackIssues(UNiagaraSystem * System)
```

[Разбор связанной реализации](symbols-0335.md#sym-334653)

Комментарий исходника

```
Returns all stack issues (errors, warnings, info) from the Niagara module stack, including
dismissed ones. Waits for any in-flight compile to complete before collecting.
@param System The Niagara System to query.
@return Async result whose Value carries all stack issues across the system and its emitters.
```

<a id="sym-334706"></a>

## UNiagaraToolset_System::ApplyStackIssueFix

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolset_System.h, строка 605 · prototype

```
UNiagaraToolset_AsyncApplyStackIssueFixResult * UNiagaraToolset_System::ApplyStackIssueFix(UNiagaraSystem * System,FString IssueId,FString FixId)
```

[Разбор связанной реализации](symbols-0335.md#sym-334655)

Комментарий исходника

```
Applies a Fix-style stack issue fix identified by IssueId and FixId. Link-style fixes are
rejected. The fix is undoable via the editor undo stack. Applying a fix may trigger a
recompile; the result waits for that compile to complete so post-fix state is valid.
@param System  The Niagara System to apply the fix to.
@param IssueId IssueId from a prior FNiagaraExt_StackIssue.
@param FixId   FixId from a prior FNiagaraExt_StackIssueFix.
@return Async result carrying the fix outcome and a post-fix stack-issues snapshot.
```

<a id="sym-334707"></a>

## FNiagaraToolsetsModule::StartupModule

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetsModule.cpp, строка 23 · function

```
void FNiagaraToolsetsModule::StartupModule()
```

AST · строки 23–29

```
25 Вызывает FCoreDelegates::OnAllModuleLoadingPhasesComplete.AddRaw(this, &FNiagaraToolsetsModule::OnAllModuleLoadingPhasesComplete)
26 Вызывает FCoreDelegates::OnPreExit.AddRaw(this, &FNiagaraToolsetsModule::OnPreExit)
28 Вызывает RegisterToolsets()
```

<a id="sym-334708"></a>

## FNiagaraToolsetsModule::ShutdownModule

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetsModule.cpp, строка 31 · function

```
void FNiagaraToolsetsModule::ShutdownModule()
```

AST · строки 31–37

```
33 Вызывает FCoreDelegates::OnAllModuleLoadingPhasesComplete.RemoveAll(this)
34 Вызывает FCoreDelegates::OnPreExit.RemoveAll(this)
36 Вызывает UnregisterToolsets()
```

<a id="sym-334709"></a>

## FNiagaraToolsetsModule::OnAllModuleLoadingPhasesComplete

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetsModule.cpp, строка 39 · function

```
void FNiagaraToolsetsModule::OnAllModuleLoadingPhasesComplete()
```

Передаёт управление RegisterToolsets без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает RegisterToolsets()
```

<a id="sym-334710"></a>

## FNiagaraToolsetsModule::OnPreExit

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetsModule.cpp, строка 44 · function

```
void FNiagaraToolsetsModule::OnPreExit()
```

Передаёт управление UnregisterToolsets без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает UnregisterToolsets()
```

<a id="sym-334711"></a>

## FNiagaraToolsetsModule::RegisterToolsets

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetsModule.cpp, строка 49 · function

```
void FNiagaraToolsetsModule::RegisterToolsets()
```

AST · строки 49–92

```
51 Если (!bToolsetsRegistered)
53   Объявляет — auto ToolsetRegistrySubsystem = UToolsetRegistrySubsystem::Get();
54   Если (ToolsetRegistrySubsystem.HasError())
56     Завершает вызов без значения
59   Записывает в bToolsetsRegistered значение true
63   Записывает в InstancedValueConverter значение MakeShared<FToolsetNiagaraInstancedValueConverter>()
64   Вызывает ToolsetRegistrySubsystem.GetValue()->ToolsetRegistry.RegisterConverter(InstancedValueConverter)
66   Записывает в TypeDefConverter значение MakeShared<FToolsetNiagaraTypeDefinitionConverter>()
67   Вызывает ToolsetRegistrySubsystem.GetValue()->ToolsetRegistry.RegisterConverter(TypeDefConverter)
69   Вызывает UToolsetRegistry::RegisterToolsetClass(UNiagaraToolset_Info::StaticClass())
70   Вызывает UToolsetRegistry::RegisterToolsetClass(UNiagaraToolset_Component::StaticClass())
71   Вызывает UToolsetRegistry::RegisterToolsetClass(UNiagaraToolset_Blueprint::StaticClass())
72   Вызывает UToolsetRegistry::RegisterToolsetClass(UNiagaraToolset_System::StaticClass())
73   Вызывает UToolsetRegistry::RegisterToolsetClass(UNiagaraToolset_Assets::StaticClass())
77   Объявляет — FNiagaraExternalEditPropertyProvider Provider;
78   Записывает в Provider.ListStructProperties значение [](const UStruct* Struct, bool bUserVisibleOnly) { return UToolsetLibrary::ListStructProperties(Struct, bUserVisibleOnly); }
82   Записывает в Provider.GetObjectProperties значение [](const UObject* Object, const TArray<FName>& PropertyNames) { return UToolsetLibrary::GetObjectProperties(Object, PropertyNames); }
86   Записывает в Provider.SetObjectProperties значение [](UObject* Object, const FString& PropertiesJson) { return UToolsetLibrary::SetObjectProperties(Object, PropertiesJson, EBypassContainerCheck::Yes); }
90   Вызывает UNiagaraExternalEditUtilities::SetPropertyProvider(Provider)
```

<a id="sym-334712"></a>

## FNiagaraToolsetsModule::RegisterToolsets::__anon0484a52e0102

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetsModule.cpp, строка 79 · function

```
FNiagaraToolsetsModule::RegisterToolsets::__anon0484a52e0102(const UStruct* Struct, bool bUserVisibleOnly)
```

Лямбда AST · строки 79–81

```
78 Захват лямбды — []
80 Возвращает UToolsetLibrary::ListStructProperties(Struct, bUserVisibleOnly)
```

<a id="sym-334713"></a>

## FNiagaraToolsetsModule::RegisterToolsets::__anon0484a52e0202

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetsModule.cpp, строка 83 · function

```
FNiagaraToolsetsModule::RegisterToolsets::__anon0484a52e0202(const UObject* Object, const TArray<FName>& PropertyNames)
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — []
84 Возвращает UToolsetLibrary::GetObjectProperties(Object, PropertyNames)
```

<a id="sym-334714"></a>

## FNiagaraToolsetsModule::RegisterToolsets::__anon0484a52e0302

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetsModule.cpp, строка 87 · function

```
FNiagaraToolsetsModule::RegisterToolsets::__anon0484a52e0302(UObject* Object, const FString& PropertiesJson)
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — []
88 Возвращает UToolsetLibrary::SetObjectProperties(Object, PropertiesJson, EBypassContainerCheck::Yes)
```

<a id="sym-334715"></a>

## FNiagaraToolsetsModule::UnregisterToolsets

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetsModule.cpp, строка 94 · function

```
void FNiagaraToolsetsModule::UnregisterToolsets()
```

AST · строки 94–127

```
96 Если (bToolsetsRegistered)
98   Записывает в bToolsetsRegistered значение false
100   Вызывает UNiagaraExternalEditUtilities::ResetPropertyProvider()
102   Вызывает UToolsetRegistry::UnregisterToolsetClass(UNiagaraToolset_Info::StaticClass())
103   Вызывает UToolsetRegistry::UnregisterToolsetClass(UNiagaraToolset_Component::StaticClass())
104   Вызывает UToolsetRegistry::UnregisterToolsetClass(UNiagaraToolset_Blueprint::StaticClass())
105   Вызывает UToolsetRegistry::UnregisterToolsetClass(UNiagaraToolset_System::StaticClass())
106   Вызывает UToolsetRegistry::UnregisterToolsetClass(UNiagaraToolset_Assets::StaticClass())
108   Объявляет — auto ToolsetRegistrySubsystem = UToolsetRegistrySubsystem::Get();
109   Если (ToolsetRegistrySubsystem.HasError())
112     Завершает вызов без значения
115   Если (InstancedValueConverter)
117     Вызывает ToolsetRegistrySubsystem.GetValue()->ToolsetRegistry.UnregisterConverter(InstancedValueConverter)
119   Записывает в InstancedValueConverter значение nullptr
121   Если (TypeDefConverter)
123     Вызывает ToolsetRegistrySubsystem.GetValue()->ToolsetRegistry.UnregisterConverter(TypeDefConverter)
125   Записывает в TypeDefConverter значение nullptr
```

<a id="sym-334716"></a>

## FNiagaraToolsetsModule::StartupModule

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetsModule.h, строка 17 · prototype

```
void FNiagaraToolsetsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0335.md#sym-334707)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-334717"></a>

## FNiagaraToolsetsModule::ShutdownModule

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetsModule.h, строка 18 · prototype

```
void FNiagaraToolsetsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0335.md#sym-334708)

<a id="sym-334718"></a>

## FNiagaraToolsetsModule::OnAllModuleLoadingPhasesComplete

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetsModule.h, строка 23 · prototype

```
void FNiagaraToolsetsModule::OnAllModuleLoadingPhasesComplete()
```

[Разбор связанной реализации](symbols-0335.md#sym-334709)

Комментарий исходника

```
Called after modules are loaded so we can register with the AI Assistant.
```

<a id="sym-334719"></a>

## FNiagaraToolsetsModule::OnPreExit

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetsModule.h, строка 26 · prototype

```
void FNiagaraToolsetsModule::OnPreExit()
```

[Разбор связанной реализации](symbols-0335.md#sym-334710)

Комментарий исходника

```
Called before engine exit so we can unregister with the AI Assistant.
```

<a id="sym-334720"></a>

## FNiagaraToolsetsModule::RegisterToolsets

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetsModule.h, строка 28 · prototype

```
void FNiagaraToolsetsModule::RegisterToolsets()
```

[Разбор связанной реализации](symbols-0335.md#sym-334711)

<a id="sym-334721"></a>

## FNiagaraToolsetsModule::UnregisterToolsets

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetsModule.h, строка 29 · prototype

```
void FNiagaraToolsetsModule::UnregisterToolsets()
```

[Разбор связанной реализации](symbols-0335.md#sym-334715)

<a id="sym-334722"></a>

## UNiagaraToolsetsSettings::GetCategoryName

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetsSettings.cpp, строка 7 · function

```
FName UNiagaraToolsetsSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает TEXT("Plugins")
```

<a id="sym-334723"></a>

## UNiagaraToolsetsSettings::GetSectionText

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetsSettings.cpp, строка 12 · function

```
FText UNiagaraToolsetsSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "NiagaraToolsetsPlugin", "NiagaraToolsetsSection", "Niagara Toolsets". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает NSLOCTEXT("NiagaraToolsetsPlugin", "NiagaraToolsetsSection", "Niagara Toolsets")
```

<a id="sym-334724"></a>

## UNiagaraToolsetsSettings::GetCategoryName

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetsSettings.h, строка 19 · prototype

```
FName UNiagaraToolsetsSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0335.md#sym-334722)

Комментарий исходника

```
Begin UDeveloperSettings Interface
```

<a id="sym-334725"></a>

## UNiagaraToolsetsSettings::GetSectionText

Plugins/Experimental/Toolsets/NiagaraToolsets/Source/NiagaraToolsets/Private/NiagaraToolsetsSettings.h, строка 20 · prototype

```
FText UNiagaraToolsetsSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0335.md#sym-334723)

<a id="sym-334726"></a>

## __anon50f7d9cc0111::AsSelector

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGAttributePropertySelectorConverter.cpp, строка 13 · function

```
const FPCGAttributePropertySelector * __anon50f7d9cc0111::AsSelector(const void * Value)
```

AST · строки 13–16

```
15 Возвращает static_cast<const FPCGAttributePropertySelector*>(Value)
```

<a id="sym-334727"></a>

## __anon50f7d9cc0111::AsSelector

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGAttributePropertySelectorConverter.cpp, строка 18 · function

```
FPCGAttributePropertySelector * __anon50f7d9cc0111::AsSelector(void * Value)
```

AST · строки 18–21

```
20 Возвращает static_cast<FPCGAttributePropertySelector*>(Value)
```

<a id="sym-334728"></a>

## __anon50f7d9cc0111::IsSelectorStruct

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGAttributePropertySelectorConverter.cpp, строка 23 · function

```
bool __anon50f7d9cc0111::IsSelectorStruct(const UStruct * Struct)
```

AST · строки 23–34

```
25 Цикл — for (const UStruct* Current = Struct; Current; Current = Current->GetSuperStruct())
27   Если (Current == FPCGAttributePropertySelector::StaticStruct())
29     Возвращает true
33 Возвращает false
```

<a id="sym-334729"></a>

## UE::PCGToolset::FPCGAttributePropertySelectorConverter::GetName

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGAttributePropertySelectorConverter.cpp, строка 39 · function

```
FString UE::PCGToolset::FPCGAttributePropertySelectorConverter::GetName() const
```

AST · строки 39–43

```
41 Объявляет — static FString Name(TEXT("PCGAttributePropertySelectorConverter"));
42 Возвращает Name
```

<a id="sym-334730"></a>

## UE::PCGToolset::FPCGAttributePropertySelectorConverter::CanConvertProperty

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGAttributePropertySelectorConverter.cpp, строка 45 · function

```
bool UE::PCGToolset::FPCGAttributePropertySelectorConverter::CanConvertProperty(TNotNull<const FProperty * > Property)
```

AST · строки 45–53

```
47 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
49   Возвращает IsSelectorStruct(StructProperty->Struct)
52 Возвращает false
```

<a id="sym-334731"></a>

## UE::PCGToolset::FPCGAttributePropertySelectorConverter::PropertyToJsonSchema

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGAttributePropertySelectorConverter.cpp, строка 55 · function

```
TSharedPtr<FJsonObject> UE::PCGToolset::FPCGAttributePropertySelectorConverter::PropertyToJsonSchema(TNotNull<const FProperty * > Property)
```

AST с фрагментами · строки 55–65

```
57 Объявляет — TSharedRef<FJsonObject> Out = MakeShared<FJsonObject>();
58 Вызывает Out->SetStringField(TEXT("type"), TEXT("string"))
59 Вызывает Out->SetStringField(TEXT("title"), TEXT("PCGAttributePropertySelector"))
60 Вызывает Out->SetStringField( TEXT("description"), TEXT("PCG attribute/property selector in DSL form. ") TEXT("Examples: '$Density', 'MyAttr', '@Elements.MyAttr', 'MyAttr.X.Y'"))
64 Возвращает Out
```

<a id="sym-334732"></a>

## UE::PCGToolset::FPCGAttributePropertySelectorConverter::PropertyToDefault

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGAttributePropertySelectorConverter.cpp, строка 67 · function

```
TSharedPtr<FJsonValue> UE::PCGToolset::FPCGAttributePropertySelectorConverter::PropertyToDefault(TNotNull<const FProperty * > Property,const FString & DefaultString)
```

AST · строки 67–103

```
69 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Property);
70 Если (!StructProperty)
72   Возвращает MakeShared<FJsonValueString>(DefaultString)
79 Объявляет — TArray<uint8> Storage;
80 Вызывает Storage.SetNumZeroed(StructProperty->Struct->GetStructureSize())
81 Вызывает StructProperty->Struct->InitializeStruct(Storage.GetData())
83 Объявляет — FPCGAttributePropertySelector* Selector = AsSelector(Storage.GetData());
85 Если (!DefaultString.IsEmpty())
89   Объявляет — FStringOutputDevice SilentErrors;
90   Объявляет — const TCHAR* Consumed = Property->ImportText_Direct( *DefaultString, Storage.GetData(), nullptr, PPF_None, &SilentErrors);
92   Если (!Consumed)
94     Вызывает Selector->Update(FStringView(DefaultString))
98 Объявляет — FString Canonical = Selector->ToString();
100 Вызывает StructProperty->Struct->DestroyStruct(Storage.GetData())
102 Возвращает MakeShared<FJsonValueString>(MoveTemp(Canonical))
```

<a id="sym-334733"></a>

## UE::PCGToolset::FPCGAttributePropertySelectorConverter::PropertyToJsonData

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGAttributePropertySelectorConverter.cpp, строка 105 · function

```
TSharedPtr<FJsonValue> UE::PCGToolset::FPCGAttributePropertySelectorConverter::PropertyToJsonData(TNotNull<FProperty * > Property,const void * Value)
```

AST · строки 105–109

```
107 Объявляет — const FPCGAttributePropertySelector* Selector = AsSelector(Value);
108 Возвращает MakeShared<FJsonValueString>(Selector->ToString())
```

<a id="sym-334734"></a>

## UE::PCGToolset::FPCGAttributePropertySelectorConverter::JsonDataToProperty

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGAttributePropertySelectorConverter.cpp, строка 111 · function

```
bool UE::PCGToolset::FPCGAttributePropertySelectorConverter::JsonDataToProperty(const TSharedPtr<FJsonValue> & JsonValue,TNotNull<FProperty * > Property,void * OutValue,UObject * Outer)
```

AST · строки 111–122

```
113 Объявляет — FString Str;
114 Если (!JsonValue.IsValid() || !JsonValue->TryGetString(Str))
116   Возвращает false
119 Объявляет — FPCGAttributePropertySelector* Selector = AsSelector(OutValue);
120 Вызывает Selector->Update(FStringView(Str))
121 Возвращает true
```

<a id="sym-334735"></a>

## UE::PCGToolset::FPCGAttributePropertySelectorConverter::GetName

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGAttributePropertySelectorConverter.h, строка 16 · prototype

```
FString UE::PCGToolset::FPCGAttributePropertySelectorConverter::GetName() const
```

[Разбор связанной реализации](symbols-0335.md#sym-334729)

<a id="sym-334736"></a>

## UE::PCGToolset::FPCGAttributePropertySelectorConverter::CanConvertProperty

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGAttributePropertySelectorConverter.h, строка 17 · prototype

```
bool UE::PCGToolset::FPCGAttributePropertySelectorConverter::CanConvertProperty(TNotNull<const FProperty * > Property)
```

[Разбор связанной реализации](symbols-0335.md#sym-334730)

<a id="sym-334737"></a>

## UE::PCGToolset::FPCGAttributePropertySelectorConverter::PropertyToJsonSchema

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGAttributePropertySelectorConverter.h, строка 18 · prototype

```
TSharedPtr<FJsonObject> UE::PCGToolset::FPCGAttributePropertySelectorConverter::PropertyToJsonSchema(TNotNull<const FProperty * > Property)
```

[Разбор связанной реализации](symbols-0335.md#sym-334731)

<a id="sym-334738"></a>

## UE::PCGToolset::FPCGAttributePropertySelectorConverter::PropertyToDefault

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGAttributePropertySelectorConverter.h, строка 19 · prototype

```
TSharedPtr<FJsonValue> UE::PCGToolset::FPCGAttributePropertySelectorConverter::PropertyToDefault(TNotNull<const FProperty * > Property,const FString & DefaultString)
```

[Разбор связанной реализации](symbols-0335.md#sym-334732)

<a id="sym-334739"></a>

## UE::PCGToolset::FPCGAttributePropertySelectorConverter::PropertyToJsonData

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGAttributePropertySelectorConverter.h, строка 20 · prototype

```
TSharedPtr<FJsonValue> UE::PCGToolset::FPCGAttributePropertySelectorConverter::PropertyToJsonData(TNotNull<FProperty * > Property,const void * Value)
```

[Разбор связанной реализации](symbols-0335.md#sym-334733)

<a id="sym-334740"></a>

## UE::PCGToolset::FPCGAttributePropertySelectorConverter::JsonDataToProperty

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGAttributePropertySelectorConverter.h, строка 21 · prototype

```
bool UE::PCGToolset::FPCGAttributePropertySelectorConverter::JsonDataToProperty(const TSharedPtr<FJsonValue> & JsonValue,TNotNull<FProperty * > Property,void * OutValue,UObject * Outer)
```

[Разбор связанной реализации](symbols-0335.md#sym-334734)

<a id="sym-334741"></a>

## UPCGSpatialToolset::RunPCGInstantGraph

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGSpatialToolset.cpp, строка 17 · function

```
UPCGExecuteGraphInstanceAsyncResult * UPCGSpatialToolset::RunPCGInstantGraph(UPCGGraph * Graph,const TMap<FString,FString> & Params)
```

AST · строки 17–156

```
19 Объявляет — UPCGExecuteGraphInstanceAsyncResult* AsyncResult = NewObject<UPCGExecuteGraphInstanceAsyncResult>();
21 Если (!ensure(IsInGameThread()))
23   Вызывает AsyncResult->SetError(TEXT("Error: This needs to be run from the game thread."))
24   Возвращает AsyncResult
27 Если (!Graph)
29   Вызывает AsyncResult->SetError(TEXT("Error: Graph is null"))
30   Возвращает AsyncResult
33 Объявляет — UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld();
34 Если (!PCGSubsystem)
36   Вызывает AsyncResult->SetError(TEXT("Error: Failed to get PCGSubsystem for current world"))
37   Возвращает AsyncResult
48 Объявляет — UPCGGraphInstance* GraphInstance = NewObject<UPCGGraphInstance>(PCGSubsystem, MakeUniqueObjectName(PCGSubsystem, UPCGGraphInstance::StaticClass(), Graph->GetFName()), RF_Transient);
49 Если (!GraphInstance)
51   Вызывает AsyncResult->SetError(TEXT("Error: Failed to create graph instance"))
52   Возвращает AsyncResult
55 Вызывает GraphInstance->SetGraph(Graph)
57 Объявляет — const FString GraphName = Graph->GetFName().ToString();
58 Объявляет — const FInstancedPropertyBag* PropertyBag = GraphInstance->GetUserParametersStruct();
59 Если (!PropertyBag)
61   Вызывает AsyncResult->SetError(FString::Printf(TEXT("Error: Failed to get property bag for graph '%s'"), *GraphName))
62   Возвращает AsyncResult
65 Объявляет — TArray<FPCGNodeExecutionMessage> WarningMessages;
66 Объявляет — TSharedPtr<FJsonObject> ValidParams = MakeShared<FJsonObject>();
67 Перебор — for (const TPair<FString, FString>& Param : Params)
69   Объявляет — const FName ParamName(*Param.Key);
70   Если (!PropertyBag->FindPropertyDescByName(ParamName))
72     Объявляет — FPCGNodeExecutionMessage& Warning = WarningMessages.AddDefaulted_GetRef();
73     Записывает в Warning.Message значение FString::Printf(TEXT("Warning: Parameter '%s' not found on graph '%s'"), *Param.Key, *GraphName)
74     Записывает в Warning.Severity значение PCGToolsetLibrary::Graph::VerbosityToString(ELogVerbosity::Warning)
75     Переходит к следующей итерации — continue;
78   Объявляет — TSharedPtr<FJsonValue> JsonValue;
79   Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Param.Value);
80   Если (!FJsonSerializer::Deserialize(Reader, JsonValue) || !JsonValue.IsValid())
82     Записывает в JsonValue значение MakeShared<FJsonValueString>(Param.Value)
85   Вызывает ValidParams->SetField(Param.Key, JsonValue)
88 Если (ValidParams->Values.Num() > 0)
90   Вызывает PCGToolsetLibrary::Graph::SetGraphInstanceParams(GraphInstance, PCGToolsetLibrary::Json::ToJsonString(ValidParams))
93 Объявляет — FPCGDefaultWorldObjectExecutionSourceParams ExecutionParams;
94 Записывает в ExecutionParams.GraphInterface значение GraphInstance
95 Записывает в ExecutionParams.WorldObject значение PCGSubsystem
96 Записывает в ExecutionParams.bFireAndForgetExecution значение true
97 Записывает в ExecutionParams.GenerationCallback значение FPCGOnEditorGenerationDone::CreateLambda( [WarningMessages, AsyncResult = TStrongObjectPtr(AsyncResult)]( IPCGGraphExecutionSource* ExecutionSource, EPCGGenerationStatus Status) { ensure(IsInGameThread()); TArray<FPCGNodeExecutionMessage> Messages = WarningMessages; const PCGUtils::FExtraCapture& Capture = ExecutionSource->GetExecutionState().GetExtraCapture(); const TMap<TWeakObjectPtr<const UPCGNode>, TArray<PCGUtils::FCapturedMessage>>& NodeToMessageMap = Capture.GetCapturedMessages(); for (const TPair<TWeakObjectPtr<const UPCGNode>, TArray<PCGUtils::FCapturedMessage>>& Pair : NodeToMessageMap) { const UPCGNode* Node = Pair.Key.Get(); if (!Node) { continue; } const FString NodeName = Node->GetFName().ToString(); for (const PCGUtils::FCapturedMessage& CapturedMessage : Pair.Value) { FPCGNodeExecutionMessage& Entry = Messages.AddDefaulted_GetRef(); Entry.Message = CapturedMessage.Message; Entry.Severity = PCGToolsetLibrary::Graph::VerbosityToString(CapturedMessage.Verbosity); Entry.ReporterNode = NodeName; } } if (Status == EPCGGenerationStatus::Completed) { AsyncResult->SetValue(MoveTemp(Messages)); } else if (Messages.IsEmpty()) { AsyncResult->SetError(TEXT("Error: Graph execution aborted. Unknown Issue")); } else { TArray<TSharedPtr<FJsonValue>> MessageJsonValues; MessageJsonValues.Reserve(Messages.Num()); for (const FPCGNodeExecutionMessage& Msg : Messages) { TSharedPtr<FJsonObject> MessageJson = MakeShared<FJsonObject>(); MessageJson->SetStringField(TEXT("message"), Msg.Message); MessageJson->SetStringField(TEXT("severity"), Msg.Severity); MessageJson->SetStringField(TEXT("reporter_node"), Msg.ReporterNode); MessageJsonValues.Add(MakeShared<FJsonValueObject>(MoveTemp(MessageJson))); } AsyncResult->SetError(FString::Printf(TEXT("Error: Graph execution aborted. ErrorMessages: '%s'"), *PCGToolsetLibrary::Json::ToJsonString(MessageJsonValues))); } } )
149 Объявляет — UPCGDefaultWorldObjectExecutionSource* ExecutionSource = IPCGBaseSubsystem::CreateExecutionSource<UPCGDefaultWorldObjectExecutionSource>(ExecutionParams);
150 Если (!ExecutionSource)
152   Вызывает AsyncResult->SetError(TEXT("Error: Failed to create execution source"))
155 Возвращает AsyncResult
```

<a id="sym-334742"></a>

## UPCGSpatialToolset::RunPCGInstantGraph::__anon075bfb320102

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGSpatialToolset.cpp, строка 100 · function

```
UPCGSpatialToolset::RunPCGInstantGraph::__anon075bfb320102( IPCGGraphExecutionSource* ExecutionSource, EPCGGenerationStatus Status)
```

Лямбда AST · строки 100–146

```
98 Захват лямбды — [WarningMessages, AsyncResult = TStrongObjectPtr(AsyncResult)]
101 Вызывает ensure(IsInGameThread())
102 Объявляет — TArray<FPCGNodeExecutionMessage> Messages = WarningMessages;
104 Объявляет — const PCGUtils::FExtraCapture& Capture = ExecutionSource->GetExecutionState().GetExtraCapture();
105 Объявляет — const TMap<TWeakObjectPtr<const UPCGNode>, TArray<PCGUtils::FCapturedMessage>>& NodeToMessageMap = Capture.GetCapturedMessages();
106 Перебор — for (const TPair<TWeakObjectPtr<const UPCGNode>, TArray<PCGUtils::FCapturedMessage>>& Pair : NodeToMessageMap)
108   Объявляет — const UPCGNode* Node = Pair.Key.Get();
109   Если (!Node)
111     Переходит к следующей итерации — continue;
113   Объявляет — const FString NodeName = Node->GetFName().ToString();
114   Перебор — for (const PCGUtils::FCapturedMessage& CapturedMessage : Pair.Value)
116     Объявляет — FPCGNodeExecutionMessage& Entry = Messages.AddDefaulted_GetRef();
117     Записывает в Entry.Message значение CapturedMessage.Message
118     Записывает в Entry.Severity значение PCGToolsetLibrary::Graph::VerbosityToString(CapturedMessage.Verbosity)
119     Записывает в Entry.ReporterNode значение NodeName
123 Если (Status == EPCGGenerationStatus::Completed)
125   Вызывает AsyncResult->SetValue(MoveTemp(Messages))
127 Иначе
127   Если (Messages.IsEmpty())
129     Вызывает AsyncResult->SetError(TEXT("Error: Graph execution aborted. Unknown Issue"))
131   Иначе
133     Объявляет — TArray<TSharedPtr<FJsonValue>> MessageJsonValues;
134     Вызывает MessageJsonValues.Reserve(Messages.Num())
135     Перебор — for (const FPCGNodeExecutionMessage& Msg : Messages)
137       Объявляет — TSharedPtr<FJsonObject> MessageJson = MakeShared<FJsonObject>();
138       Вызывает MessageJson->SetStringField(TEXT("message"), Msg.Message)
139       Вызывает MessageJson->SetStringField(TEXT("severity"), Msg.Severity)
140       Вызывает MessageJson->SetStringField(TEXT("reporter_node"), Msg.ReporterNode)
141       Вызывает MessageJsonValues.Add(MakeShared<FJsonValueObject>(MoveTemp(MessageJson)))
143     Вызывает AsyncResult->SetError(FString::Printf(TEXT("Error: Graph execution aborted. ErrorMessages: '%s'"), *PCGToolsetLibrary::Json::ToJsonString(MessageJsonValues)))
```

<a id="sym-334743"></a>

## PCGToolset::GetNodesBoundBox

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 38 · function

```
FIntRect PCGToolset::GetNodesBoundBox(const TArray<UPCGNode * > & Nodes)
```

AST · строки 38–57

```
40 Объявляет — const FIntPoint NodeSafeSize(200, 100);
41 Объявляет — TArray<FIntRect> NodeBoxes;
42 Вызывает Algo::Transform(Nodes, NodeBoxes, [&NodeSafeSize](const UPCGNode* Node) -> FIntRect { FIntPoint NodePos{Node->PositionX, Node->PositionY}; return FIntRect(NodePos, NodePos + NodeSafeSize); })
48 Объявляет — FIntRect CommentBox = NodeBoxes[0];
49 Перебор — for (const FIntRect& NodeBox : NodeBoxes)
51   Вызывает CommentBox.Union(NodeBox)
54 Вызывает CommentBox.InflateRect(50)
56 Возвращает CommentBox
```

<a id="sym-334744"></a>

## PCGToolset::GetNodesBoundBox::__anonef2e46a40102

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 43 · function

```
FIntRect PCGToolset::GetNodesBoundBox::__anonef2e46a40102(const UPCGNode* Node)
```

Лямбда AST · строки 43–46

```
42 Захват лямбды — [&NodeSafeSize]
44 Объявляет — FIntPoint NodePos{Node->PositionX, Node->PositionY};
45 Возвращает FIntRect(NodePos, NodePos + NodeSafeSize)
```

<a id="sym-334745"></a>

## PCGToolset::SafeRenameNode

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 59 · function

```
bool PCGToolset::SafeRenameNode(UPCGNode * Node,const FString & NewName)
```

AST · строки 59–63

```
62 Возвращает Node->Rename(*NewName, nullptr, REN_Test) && Node->Rename(*NewName)
```

<a id="sym-334746"></a>

## PCGToolset::TryAddConversionNodes

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 65 · function

```
TOptional<TArray<UPCGNode * >> PCGToolset::TryAddConversionNodes(UPCGGraph * Graph,UPCGPin * OutPin,UPCGPin * InPin)
```

AST · строки 65–95

```
67 Вызывает check(Graph && OutPin && InPin)
68 Объявляет — const FPCGDataTypeRegistry& Registry = FPCGModule::GetConstDataTypeRegistry();
69 Объявляет — const FPCGDataTypeIdentifier UpstreamTypes = OutPin->GetCurrentTypesID();
70 Объявляет — const FPCGDataTypeIdentifier DownstreamTypes = InPin->GetCurrentTypesID();
72 Перебор — for (const FPCGDataTypeBaseId& Id : UpstreamTypes.GetIds())
74   Если (const FPCGDataTypeInfo* Info = Registry.GetTypeInfo(Id))
76     Если (TOptional<TArray<UPCGNode*>> Nodes = Info->AddConversionNodesTo(UpstreamTypes, DownstreamTypes, Graph, OutPin, InPin))
78       Возвращает Nodes
83 Перебор — for (const FPCGDataTypeBaseId& Id : DownstreamTypes.GetIds())
85   Если (const FPCGDataTypeInfo* Info = Registry.GetTypeInfo(Id))
87     Если (TOptional<TArray<UPCGNode*>> Nodes = Info->AddConversionNodesFrom(UpstreamTypes, DownstreamTypes, Graph, OutPin, InPin))
89       Возвращает Nodes
94 Возвращает {}
```

<a id="sym-334747"></a>

## UPCGToolset::CreateGraph

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 99 · function

```
UPCGGraph * UPCGToolset::CreateGraph(const FString & Name,const FString & Path)
```

AST · строки 99–125

```
101 Если (Name.IsEmpty())
103   Вызывает UKismetSystemLibrary::RaiseScriptError("Name parameter must be provided")
104   Возвращает nullptr
107 Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
108 Объявляет — FString GraphUniqueAssetName;
109 Объявляет — FString GraphPackageNameToUse;
110 Объявляет — const FString FullPath = Path / Name;
111 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(FullPath, FString(), GraphPackageNameToUse, GraphUniqueAssetName)
112 Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(GraphPackageNameToUse);
114 Объявляет — UObject* NewAsset = AssetToolsModule.Get().CreateAsset(GraphUniqueAssetName, PackagePath, UPCGGraph::StaticClass(), nullptr);
115 Объявляет — UPCGGraph* Graph = Cast<UPCGGraph>(NewAsset);
117 Если (!Graph)
119   Вызывает UKismetSystemLibrary::RaiseScriptError("Could not create PCG Graph")
120   Возвращает nullptr
123 Объявляет — [[maybe_unused]] bool bDummy = Graph->MarkPackageDirty();
124 Возвращает Graph
```

<a id="sym-334748"></a>

## UPCGToolset::GetGraphStructure

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 128 · function

```
FPCGGraphStructure UPCGToolset::GetGraphStructure(const UPCGGraph * Graph)
```

AST · строки 128–143

```
130 Объявляет — using namespace PCGToolsetLibrary;
131 Если (!Graph)
133   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Graph not found")
134   Возвращает {}
137 Объявляет — FPCGGraphStructure Result;
138 Записывает в Result.Name значение Graph->GetFName().ToString()
139 Записывает в Result.Description значение Graph->Description.ToString()
140 Записывает в Result.Nodes значение Graph::GetGraphNodesInfo(Graph)
141 Записывает в Result.Edges значение Graph::GetGraphEdges(Graph)
142 Возвращает Result
```

<a id="sym-334749"></a>

## UPCGToolset::SetGraphParams

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 145 · function

```
bool UPCGToolset::SetGraphParams(UPCGGraph * Graph,const TArray<FPCGParamDefinition> & Params)
```

AST · строки 145–198

```
147 Объявляет — using namespace PCGToolsetLibrary;
148 Если (!Graph)
150   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Graph not found")
151   Возвращает false
154 Объявляет — TArray<FPropertyBagPropertyDesc> NewDescs;
155 Объявляет — FString DefaultValueFields;
156 Перебор — for (const FPCGParamDefinition& Param : Params)
158   Объявляет — FPropertyBagPropertyDesc NewDesc = PCGPropertyHelpers::CreatePropertyBagDescWithMetadataType(Param.Name, Param.Type);
159   Вызывает NewDesc.SetMetaData(TEXT("ToolTip"), Param.Description)
160   Записывает в NewDesc.ContainerTypes значение FPropertyBagContainerTypes{Param.ContainerType}
161   Вызывает NewDescs.Add(NewDesc)
165   Если (Param.DefaultValueJson.IsEmpty())
167     Переходит к следующей итерации — continue;
170   Если (!DefaultValueFields.IsEmpty())
172     Обновляет DefaultValueFields операцией += с TEXT(",")
175   Обновляет DefaultValueFields операцией += с FString::Printf(TEXT("\"%s\":%s"), *Param.Name.ToString(), *Param.DefaultValueJson)
178 Объявляет — EPropertyBagAlterationResult Result = Graph->AddUserParameters(NewDescs);
179 Если (Result != EPropertyBagAlterationResult::Success)
181   Объявляет — FString ResultValue = StaticEnum<EPropertyBagAlterationResult>()->GetNameStringByValue(static_cast<int64>(Result));
182   Объявляет — FString ErrorMessage = FString::Format(TEXT("Error: Adding parameters failed due to -> {0}"), {ResultValue});
183   Вызывает UKismetSystemLibrary::RaiseScriptError(ErrorMessage)
184   Возвращает false
187 Объявляет — bool bSuccess = true;
188 Если (!DefaultValueFields.IsEmpty())
191   Объявляет — const FString FullJson = FString::Printf(TEXT("{\"UserParameters\":{%s}}"), *DefaultValueFields);
192   Записывает в bSuccess значение UToolsetLibrary::SetObjectProperties(Graph, FullJson, EBypassContainerCheck::Yes)
195 Вызывает Graph->OnGraphParametersChanged(EPCGGraphParameterEvent::MultiplePropertiesAdded, NAME_None)
197 Возвращает bSuccess
```

<a id="sym-334750"></a>

## UPCGToolset::RemoveGraphParams

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 200 · function

```
bool UPCGToolset::RemoveGraphParams(UPCGGraph * Graph,const TArray<FName> & ParamNames)
```

AST · строки 200–226

```
202 Если (!Graph)
204   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Graph not found")
205   Возвращает false
208 Объявляет — FInstancedPropertyBag* PropertyBag = Graph->GetMutableUserParametersStruct_Unsafe();
209 Если (!PropertyBag)
211   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Graph has no user parameters bag")
212   Возвращает false
215 Объявляет — EPropertyBagAlterationResult Result = PropertyBag->RemovePropertiesByName(ParamNames);
216 Если (Result != EPropertyBagAlterationResult::Success)
218   Объявляет — FString ResultValue = StaticEnum<EPropertyBagAlterationResult>()->GetNameStringByValue(static_cast<int64>(Result));
219   Объявляет — FString ErrorMessage = FString::Format(TEXT("Error: Removing parameters failed due to -> {0}"), {ResultValue});
220   Вызывает UKismetSystemLibrary::RaiseScriptError(ErrorMessage)
221   Возвращает false
224 Вызывает Graph->OnGraphParametersChanged(EPCGGraphParameterEvent::RemovedUsed, NAME_None)
225 Возвращает true
```

<a id="sym-334751"></a>

## UPCGToolset::GetGraphSchema

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 228 · function

```
FPCGGraphSchema UPCGToolset::GetGraphSchema(const UPCGGraph * Graph)
```

AST · строки 228–249

```
230 Объявляет — using namespace PCGToolsetLibrary;
231 Если (!Graph)
233   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Graph not found")
234   Возвращает {}
237 Объявляет — FPCGGraphSchema Result;
238 Записывает в Result.Name значение Graph->GetFName().ToString()
240 Объявляет — FInstancedPropertyBag FilteredBag = Graph::GetGraphParams(Graph);
241 Если (const UPropertyBag* BagStruct = FilteredBag.GetPropertyBagStruct())
243   Записывает в Result.GraphParamsSchema значение UToolsetLibrary::ListStructProperties(const_cast<UPropertyBag*>(BagStruct), /*bUserVisiblePropertiesOnly=*/false)
246 Записывает в Result.InputPins значение Graph::GetNodePinsSchema(Graph->GetInputNode()->OutputPinProperties())
247 Записывает в Result.OutputPins значение Graph::GetNodePinsSchema(Graph->GetOutputNode()->InputPinProperties())
248 Возвращает Result
```

<a id="sym-334752"></a>

## UPCGToolset::GetGraphDescription

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 251 · function

```
FString UPCGToolset::GetGraphDescription(const UPCGGraph * Graph)
```

AST · строки 251–259

```
253 Если (!Graph)
255   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Graph not found")
256   Возвращает {}
258 Возвращает Graph->Description.ToString()
```

<a id="sym-334753"></a>

## UPCGToolset::SetGraphDescription

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 261 · function

```
bool UPCGToolset::SetGraphDescription(UPCGGraph * Graph,const FString & Description)
```

AST · строки 261–274

```
263 Если (!Graph)
265   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Graph not found")
266   Возвращает false
269 Объявляет — FScopedTransaction Transaction(INVTEXT("SetGraphDescriptionToolCall"));
270 Вызывает Graph->Modify()
271 Записывает в Graph->Description значение FText::FromString(Description)
272 Объявляет — [[maybe_unused]] bool bDummy = Graph->MarkPackageDirty();
273 Возвращает true
```

<a id="sym-334754"></a>

## UPCGToolset::ListGraphInstances

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 277 · function

```
TArray<FPCGGraphInstanceInfo> UPCGToolset::ListGraphInstances()
```

AST · строки 277–303

```
279 Объявляет — TArray<FPCGGraphInstanceInfo> Result;
280 Объявляет — const UWorld* World = GEditor ? GEditor->GetEditorWorldContext(true).World() : nullptr;
281 Если (!World)
283   Возвращает Result
286 Цикл — for (TActorIterator<APCGVolume> It(World); It; ++It)
288   Объявляет — APCGVolume* PCGVolume = *It;
289   Если (!PCGVolume || !PCGVolume->PCGComponent)
291     Переходит к следующей итерации — continue;
294   Если (UPCGGraphInstance* GraphInstance = PCGVolume->PCGComponent->GetGraphInstance())
296     Объявляет — FPCGGraphInstanceInfo Info;
297     Записывает в Info.Actor значение PCGVolume
298     Записывает в Info.Graph значение PCGVolume->PCGComponent->GetGraph()
299     Вызывает Result.Add(Info)
302 Возвращает Result
```

<a id="sym-334755"></a>

## UPCGToolset::SpawnGraphInstance

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 305 · function

```
FPCGGraphInstanceInfo UPCGToolset::SpawnGraphInstance(UPCGGraph * Graph,const FString & Name,const FTransform & Transform,const FString & JsonParams)
```

AST · строки 305–377

```
307 Объявляет — using namespace PCGToolsetLibrary;
308 Если (!Graph)
310   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Graph not found")
311   Возвращает {}
314 Объявляет — UWorld* World = GEditor ? GEditor->GetEditorWorldContext(true).World() : nullptr;
315 Если (!World)
317   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: EditorWorldContext not found")
318   Возвращает {}
321 Объявляет — FActorSpawnParameters ActorSpawnParams;
322 Объявляет — const FName ActorName(Name);
323 Записывает в ActorSpawnParams.Name значение MakeUniqueObjectName(World, APCGVolume::StaticClass(), ActorName, EUniqueObjectNameOptions::UniversallyUnique)
324 Записывает в ActorSpawnParams.InitialActorLabel значение Name
326 Объявляет — APCGVolume* PCGVolume = World->SpawnActor<APCGVolume>(Transform.GetLocation(), Transform.Rotator(), ActorSpawnParams);
327 Если (!PCGVolume)
329   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Spawning PCGVolume in the world failed")
330   Возвращает {}
333 Вызывает PCGVolume->SetActorScale3D(Transform.GetScale3D())
334 Вызывает PCGVolume->SetActorLabel(Name)
339 Объявляет — UCubeBuilder* CubeBuilder = NewObject<UCubeBuilder>(GetTransientPackage());
340 Записывает в CubeBuilder->X значение 200.f
341 Записывает в CubeBuilder->Y значение 200.f
342 Записывает в CubeBuilder->Z значение 200.f
343 Записывает в CubeBuilder->Hollow значение false
345 Вызывает UActorFactory::CreateBrushForVolumeActor(PCGVolume, CubeBuilder)
346 Если (UBrushComponent* BrushComp = PCGVolume->GetBrushComponent())
348   Вызывает BrushComp->ReregisterComponent()
349   Вызывает BrushComp->SetCollisionEnabled(ECollisionEnabled::NoCollision)
350   Вызывает BrushComp->SetCanEverAffectNavigation(false)
354 Объявляет — UPCGComponent* Component = PCGVolume->PCGComponent;
355 Если (!Component)
357   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Could not find PCG Component on PCGVolume")
358   Вызывает PCGVolume->Destroy()
359   Возвращает {}
362 Вызывает Component->SetGraph(Graph)
365 Если (!JsonParams.IsEmpty())
367   Если (!Graph::SetGraphInstanceParams(Component->GetGraphInstance(), JsonParams))
369     Вызывает UKismetSystemLibrary::RaiseScriptError("Warning: Graph instance was spawned, but there was an error when setting graph params")
373 Объявляет — FPCGGraphInstanceInfo GraphInstanceInfo;
374 Записывает в GraphInstanceInfo.Actor значение PCGVolume
375 Записывает в GraphInstanceInfo.Graph значение Graph
376 Возвращает GraphInstanceInfo
```

<a id="sym-334756"></a>

## UPCGToolset::GetGraphInstanceParams

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 380 · function

```
FInstancedPropertyBag UPCGToolset::GetGraphInstanceParams(const APCGVolume * PCGVolume)
```

AST · строки 380–396

```
382 Объявляет — using namespace PCGToolsetLibrary;
383 Если (!PCGVolume || !PCGVolume->PCGComponent || !PCGVolume->PCGComponent->GetGraphInstance())
385   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: PCGVolume is invalid"))
386   Возвращает {}
389 Объявляет — const FInstancedPropertyBag& PropertyBag = PCGVolume->PCGComponent->GetGraphInstance()->ParametersOverrides.Parameters;
390 Если (!PropertyBag.IsValid())
392   Возвращает {}
395 Возвращает Graph::BuildFilteredBag(PropertyBag)
```

<a id="sym-334757"></a>

## UPCGToolset::SetGraphInstanceParams

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 398 · function

```
bool UPCGToolset::SetGraphInstanceParams(const APCGVolume * PCGVolume,const FString & JsonParams)
```

AST · строки 398–421

```
400 Объявляет — using namespace PCGToolsetLibrary;
401 Если (!PCGVolume)
403   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: PCGVolume not found")
404   Возвращает false
407 Если (!PCGVolume->PCGComponent)
409   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: PCGVolume has no PCG component")
410   Возвращает false
413 Объявляет — UPCGGraphInstance* InOutGraphInstance = PCGVolume->PCGComponent->GetGraphInstance();
414 Если (!InOutGraphInstance)
416   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: The graph instance on the PCG Volume is invalid")
417   Возвращает false
420 Возвращает Graph::SetGraphInstanceParams(InOutGraphInstance, JsonParams)
```

<a id="sym-334758"></a>

## UPCGToolset::ResetGraphInstanceParams

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 423 · function

```
bool UPCGToolset::ResetGraphInstanceParams(const APCGVolume * PCGVolume,const TArray<FName> & ParamNames)
```

AST · строки 423–453

```
425 Если (!PCGVolume || !PCGVolume->PCGComponent || !PCGVolume->PCGComponent->GetGraphInstance())
427   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: PCGVolume is invalid"))
428   Возвращает false
431 Объявляет — UPCGGraphInstance* GraphInstance = PCGVolume->PCGComponent->GetGraphInstance();
432 Объявляет — FInstancedPropertyBag& Parameters = GraphInstance->ParametersOverrides.Parameters;
434 Объявляет — TArray<FString> NotFound;
435 Перебор — for (const FName& ParamName : ParamNames)
437   Если (const FPropertyBagPropertyDesc* Param = Parameters.FindPropertyDescByName(ParamName))
439     Вызывает GraphInstance->UpdatePropertyOverride(Param->CachedProperty, false)
441   Иначе
443     Вызывает NotFound.Add(ParamName.ToString())
447 Если (!NotFound.IsEmpty())
449   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("ResetGraphInstanceParams: the following parameters were not found: %s"), *FString::Join(NotFound, TEXT(", "))))
450   Возвращает false
452 Возвращает true
```

<a id="sym-334759"></a>

## UPCGToolset::ListNativeNodes

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 456 · function

```
TArray<FString> UPCGToolset::ListNativeNodes(const bool bCommonOnly)
```

AST · строки 456–473

```
458 Объявляет — using namespace PCGToolsetLibrary;
459 Объявляет — TArray<FString> Nodes;
461 Объявляет — const TMap<FName, UPCGSettings*>& NodeNameToSettingsMap = Graph::GetNodeNameToSettingsMap();
462 Перебор — for (const auto& [Name, Settings] : NodeNameToSettingsMap)
464   Если (bCommonOnly && !Constants::CommonNativeNodes.Contains(Name.ToString()))
466     Переходит к следующей итерации — continue;
469   Вызывает Nodes.Add(Name.ToString())
472 Возвращает Nodes
```

<a id="sym-334760"></a>

## UPCGToolset::ListAvailableSubgraphs

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 475 · function

```
TArray<FString> UPCGToolset::ListAvailableSubgraphs()
```

AST · строки 475–484

```
477 Объявляет — using namespace PCGToolsetLibrary;
478 Возвращает Graph::FindGraphPaths(Constants::GetSubgraphDirectories(), [](const FString& PathName) { return !PathName.Contains(TEXT("Subgraphs/")) && !PathName.Contains(TEXT("Shared/")) && !PathName.Contains(TEXT("_Template_")); })
```

<a id="sym-334761"></a>

## UPCGToolset::ListAvailableSubgraphs::__anonef2e46a40202

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 479 · function

```
UPCGToolset::ListAvailableSubgraphs::__anonef2e46a40202(const FString& PathName)
```

Лямбда AST · строки 479–483

```
478 Захват лямбды — []
480 Возвращает !PathName.Contains(TEXT("Subgraphs/")) && !PathName.Contains(TEXT("Shared/")) && !PathName.Contains(TEXT("_Template_"))
```

<a id="sym-334762"></a>

## UPCGToolset::GetNativeNodeSchema

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 487 · function

```
FPCGNativeNodeSchema UPCGToolset::GetNativeNodeSchema(const FString & NodeName)
```

AST · строки 487–527

```
489 Объявляет — using namespace PCGToolsetLibrary;
490 Если (NodeName.IsEmpty())
492   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: NodeName is empty")
493   Возвращает {}
496 Объявляет — const TMap<FName, UPCGSettings*>& NodeNameToSettingsMap = Graph::GetNodeNameToSettingsMap();
498 Объявляет — UPCGSettings* const* SettingsPtr = NodeNameToSettingsMap.Find(FName(NodeName));
499 Если (SettingsPtr == nullptr || *SettingsPtr == nullptr)
501   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Error: NodeName %s is not in available nodes"), *NodeName))
502   Возвращает {}
505 Объявляет — UPCGSettings* Settings = *SettingsPtr;
506 Объявляет — FPCGNativeNodeSchema Result;
507 Записывает в Result.Name значение NodeName
508 Записывает в Result.Description значение Settings->GetNodeTooltipText().ToString()
510 Объявляет — TArray<FProperty*> NodeProperties = Graph::GetNodePropertiesFromSettings(Settings->GetClass());
511 Объявляет — TArray<FPropertyBagPropertyDesc> Descs;
512 Перебор — for (FProperty* Property : NodeProperties)
514   Вызывает Descs.Emplace(Property->GetFName(), Property)
517 Объявляет — FInstancedPropertyBag SchemaBag;
518 Вызывает SchemaBag.AddProperties(Descs)
519 Если (const UPropertyBag* BagStruct = SchemaBag.GetPropertyBagStruct())
521   Записывает в Result.PropertiesSchema значение UToolsetLibrary::ListStructProperties(const_cast<UPropertyBag*>(BagStruct), /*bUserVisiblePropertiesOnly=*/false)
524 Записывает в Result.InputPins значение Graph::GetNodePinsSchema(Settings->InputPinProperties())
525 Записывает в Result.OutputPins значение Graph::GetNodePinsSchema(Settings->OutputPinProperties())
526 Возвращает Result
```

<a id="sym-334763"></a>

## UPCGToolset::AddNode

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 529 · function

```
UPCGNode * UPCGToolset::AddNode(UPCGGraph * Graph,const FString & NativeNodeType,const FString & NodeName,const FString & JsonParams,const FString & NodeTitle,const FString & NodeComment,const int32 XPositionIdx,const int32 YPositionIdx)
```

AST · строки 529–607

```
539 Объявляет — PCGUtils::FScopedCallOutputDevice OutputDevice;
540 Объявляет — PCGUtils::FScopedCall ScopedCall(nullptr, nullptr, OutputDevice);
542 Объявляет — using namespace PCGToolsetLibrary;
543 Если (!Graph)
545   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Graph not found")
546   Возвращает nullptr
549 Объявляет — const TMap<FName, UPCGSettings*>& AvailableNodes = Graph::GetNodeNameToSettingsMap();
550 Объявляет — UPCGSettings* const* FoundSettings = AvailableNodes.Find(FName(NativeNodeType));
552 Если (!FoundSettings)
554   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Format(TEXT("Error: Node type '{0}' does not exist"), {NativeNodeType}))
555   Возвращает nullptr
558 Объявляет — FScopedTransaction Transaction(INVTEXT("AddGraphNodeToolCall"));
559 Вызывает Graph->Modify()
561 Объявляет — UPCGSettings* DefaultSettings = nullptr;
562 Объявляет — UPCGNode* CreatedNode = Graph->AddNodeOfType((*FoundSettings)->GetClass(), DefaultSettings);
563 Если (!CreatedNode)
565   Вызывает Transaction.Cancel()
566   Вызывает Graph::RaiseScopedErrors(ScopedCall)
567   Объявляет — FString ErrorMessage = FString::Format(TEXT("Unable to create node with type '{0}'."), {NativeNodeType});
568   Вызывает UKismetSystemLibrary::RaiseScriptError(ErrorMessage)
569   Возвращает nullptr
572 Объявляет — auto OnErrorCleanup = [&]() { Graph::RaiseScopedErrors(ScopedCall); Transaction.Cancel(); Graph->RemoveNode(CreatedNode); };
579 Записывает в CreatedNode->NodeTitle значение FName(NodeTitle)
580 Записывает в CreatedNode->NodeComment значение NodeComment
581 Записывает в CreatedNode->bCommentBubblePinned значение false
582 Записывает в CreatedNode->bCommentBubbleVisible значение !NodeComment.IsEmpty()
584 Если (!PCGToolset::SafeRenameNode(CreatedNode, NodeName))
586   Вызывает OnErrorCleanup()
587   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Format(TEXT("Could not name node to '{0}' (name may already be in use)"), {NodeName}))
588   Возвращает nullptr
591 Если (!JsonParams.IsEmpty())
593   Если (!UToolsetLibrary::SetObjectProperties(CreatedNode->GetSettings(), JsonParams, EBypassContainerCheck::Yes))
595     Вызывает OnErrorCleanup()
596     Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Failed to set graph params. Node not added."))
597     Возвращает nullptr
601 Вызывает CreatedNode->SetNodePosition(XPositionIdx, YPositionIdx)
603 Объявляет — [[maybe_unused]] bool bDummy = Graph->MarkPackageDirty();
604 Вызывает Graph->ForceNotificationForEditor(EPCGChangeType::ExternalModification)
606 Возвращает CreatedNode
```

<a id="sym-334764"></a>

## UPCGToolset::AddNode::__anonef2e46a40302

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 573 · function

```
UPCGToolset::AddNode::__anonef2e46a40302()
```

Лямбда AST · строки 573–577

```
572 Захват лямбды — [&]
574 Вызывает Graph::RaiseScopedErrors(ScopedCall)
575 Вызывает Transaction.Cancel()
576 Вызывает Graph->RemoveNode(CreatedNode)
```

<a id="sym-334765"></a>

## UPCGToolset::AddSubgraphNode

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 609 · function

```
UPCGNode * UPCGToolset::AddSubgraphNode(UPCGGraph * Graph,UPCGGraph * SubGraphForNode,const FString & NodeName,const FString & JsonParams,const FString & NodeTitle,const FString & NodeComment,const int32 XPositionIdx,const int32 YPositionIdx)
```

AST · строки 609–695

```
619 Объявляет — using namespace PCGToolsetLibrary;
621 Объявляет — PCGUtils::FScopedCallOutputDevice OutputDevice;
622 Объявляет — PCGUtils::FScopedCall ScopedCall(nullptr, nullptr, OutputDevice);
624 Если (!Graph)
626   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Graph not found")
627   Возвращает nullptr
630 Если (!SubGraphForNode)
632   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: No PCGGraph asset for subgraph")
633   Возвращает nullptr
636 Объявляет — FScopedTransaction Transaction(INVTEXT("AddGraphNodeToolCall"));
637 Вызывает Graph->Modify()
639 Объявляет — UPCGSubgraphSettings* SubgraphSettings = nullptr;
640 Объявляет — UPCGNode* CreatedNode = Graph->AddNodeOfType(SubgraphSettings);
641 Если (!CreatedNode)
643   Вызывает Graph::RaiseScopedErrors(ScopedCall)
644   Вызывает Transaction.Cancel()
645   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Unable to create subgraph node."))
646   Возвращает nullptr
649 Объявляет — auto OnErrorCleanup = [&]() { Graph::RaiseScopedErrors(ScopedCall); Transaction.Cancel(); Graph->RemoveNode(CreatedNode); };
656 Записывает в CreatedNode->NodeTitle значение FName(NodeTitle)
657 Записывает в CreatedNode->NodeComment значение NodeComment
658 Записывает в CreatedNode->bCommentBubblePinned значение false
659 Записывает в CreatedNode->bCommentBubbleVisible значение !NodeComment.IsEmpty()
661 Если (!PCGToolset::SafeRenameNode(CreatedNode, NodeName))
663   Вызывает OnErrorCleanup()
664   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Format(TEXT("Could not name node to '{0}' (name may already be in use)"), {NodeName}))
665   Возвращает nullptr
668 Вызывает SubgraphSettings->SetSubgraph(SubGraphForNode)
670 Объявляет — UPCGGraphInterface* SubgraphInterface = SubgraphSettings->GetSubgraphInterface();
671 Если (!ensure(SubgraphInterface && SubgraphInterface->IsInstance()))
673   Вызывает OnErrorCleanup()
674   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Subgraph failed to be instantiated"))
675   Возвращает nullptr
678 Если (!JsonParams.IsEmpty())
680   Объявляет — UPCGGraphInstance* SubgraphInstance = Cast<UPCGGraphInstance>(SubgraphInterface);
681   Если (!Graph::SetGraphInstanceParams(SubgraphInstance, JsonParams))
683     Вызывает OnErrorCleanup()
684     Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Failed to set graph params. Node not added."))
685     Возвращает nullptr
689 Вызывает CreatedNode->SetNodePosition(XPositionIdx, YPositionIdx)
691 Объявляет — [[maybe_unused]] bool bDummy = Graph->MarkPackageDirty();
692 Вызывает Graph->ForceNotificationForEditor(EPCGChangeType::ExternalModification)
694 Возвращает CreatedNode
```

<a id="sym-334766"></a>

## UPCGToolset::AddSubgraphNode::__anonef2e46a40402

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 650 · function

```
UPCGToolset::AddSubgraphNode::__anonef2e46a40402()
```

Лямбда AST · строки 650–654

```
649 Захват лямбды — [&]
651 Вызывает Graph::RaiseScopedErrors(ScopedCall)
652 Вызывает Transaction.Cancel()
653 Вызывает Graph->RemoveNode(CreatedNode)
```

<a id="sym-334767"></a>

## UPCGToolset::UpdateNode

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 697 · function

```
bool UPCGToolset::UpdateNode(UPCGNode * Node,const FString & JsonParams,const FString & NodeTitle)
```

AST · строки 697–765

```
699 Объявляет — using namespace PCGToolsetLibrary;
701 Объявляет — PCGUtils::FScopedCallOutputDevice OutputDevice;
702 Объявляет — PCGUtils::FScopedCall ScopedCall(nullptr, nullptr, OutputDevice);
704 Если (!Node)
706   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Node not found")
707   Возвращает false
710 Если (!Node->GetSettings())
712   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Node does not have valid settings")
713   Возвращает false
716 Объявляет — FScopedTransaction Transaction(INVTEXT("EditGraphNodeToolCall"));
717 Вызывает Node->Modify()
719 Если (!NodeTitle.IsEmpty())
721   Записывает в Node->NodeTitle значение FName(NodeTitle)
724 Объявляет — bool bSuccess = true;
725 Если (!JsonParams.IsEmpty())
727   Если (UPCGSubgraphSettings* SubgraphSettings = Cast<UPCGSubgraphSettings>(Node->GetSettings()))
729     Объявляет — UPCGGraphInterface* SubgraphInterface = SubgraphSettings->GetSubgraphInterface();
730     Если (!ensure(SubgraphInterface && SubgraphInterface->IsInstance()))
732       Вызывает Transaction.Cancel()
733       Вызывает Graph::RaiseScopedErrors(ScopedCall)
734       Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Format(TEXT("Subgraph must be instantiated: {0}"), {Node->GetName()}))
735       Возвращает false
738     Объявляет — UPCGGraphInstance* SubgraphInstance = Cast<UPCGGraphInstance>(SubgraphInterface);
739     Вызывает SubgraphInstance->Modify()
742     Если (!Graph::SetGraphInstanceParams(SubgraphInstance, JsonParams))
744       Вызывает Graph::RaiseScopedErrors(ScopedCall)
745       Вызывает Transaction.Cancel()
746       Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Format(TEXT("Could not set params on node '{0}'."), {Node->GetName()}))
747       Возвращает false
750   Иначе
750     Если (!UToolsetLibrary::SetObjectProperties(Node->GetSettings(), JsonParams, EBypassContainerCheck::Yes))
752       Вызывает Graph::RaiseScopedErrors(ScopedCall)
753       Вызывает Transaction.Cancel()
754       Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Format(TEXT("Could not set params on node '{0}'."), {Node->GetName()}))
755       Возвращает false
759 Если (UPCGGraph* Graph = Node->GetGraph())
761   Объявляет — [[maybe_unused]] bool bDummy = Graph->MarkPackageDirty();
762   Вызывает Graph->ForceNotificationForEditor(EPCGChangeType::ExternalModification)
764 Возвращает bSuccess
```

<a id="sym-334768"></a>

## UPCGToolset::SetNodeComment

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 767 · function

```
bool UPCGToolset::SetNodeComment(UPCGNode * Node,const FString & NodeComment)
```

AST · строки 767–795

```
769 Если (!Node)
771   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Node not found")
772   Возвращает false
775 Объявляет — const bool bBubbleVisible = !NodeComment.IsEmpty();
777 Если (Node->NodeComment == NodeComment && bBubbleVisible == Node->bCommentBubbleVisible)
780   Возвращает true
783 Объявляет — FScopedTransaction Transaction(INVTEXT("SetNodeComment"));
784 Вызывает Node->Modify()
785 Записывает в Node->NodeComment значение NodeComment
786 Записывает в Node->bCommentBubbleVisible значение bBubbleVisible
788 Если (UPCGGraph* Graph = Node->GetGraph())
790   Объявляет — [[maybe_unused]] bool bDummy = Graph->MarkPackageDirty();
791   Вызывает Graph->ForceNotificationForEditor(EPCGChangeType::ExternalModification)
794 Возвращает true
```

<a id="sym-334769"></a>

## UPCGToolset::GetNodeInfo

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 797 · function

```
FPCGNodeInfo UPCGToolset::GetNodeInfo(const UPCGNode * Node)
```

AST · строки 797–807

```
799 Объявляет — using namespace PCGToolsetLibrary;
800 Если (!Node)
802   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Node not found")
803   Возвращает {}
806 Возвращает Graph::GetNodeInfo(Node)
```

<a id="sym-334770"></a>

## UPCGToolset::RepositionNode

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 809 · function

```
bool UPCGToolset::RepositionNode(UPCGNode * Node,const int32 XPositionIdx,const int32 YPositionIdx)
```

AST · строки 809–819

```
811 Если (!Node)
813   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Node not found")
814   Возвращает false
817 Вызывает Node->SetNodePosition(XPositionIdx, YPositionIdx)
818 Возвращает true
```

<a id="sym-334771"></a>

## UPCGToolset::RemoveNode

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 821 · function

```
bool UPCGToolset::RemoveNode(UPCGGraph * Graph,UPCGNode * Node)
```

AST · строки 821–846

```
823 Если (!Graph)
825   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Graph not found")
826   Возвращает false
829 Если (!Node)
831   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Node not found")
832   Возвращает false
836 Если (Node->GetGraph() != Graph)
838   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Node should belong to the Graph")
839   Возвращает false
842 Объявляет — FScopedTransaction Transaction(INVTEXT("RemoveGraphNodeToolCall"));
843 Вызывает Graph->RemoveNode(Node)
844 Вызывает Graph->ForceNotificationForEditor(EPCGChangeType::ExternalModification)
845 Возвращает true
```

<a id="sym-334772"></a>

## UPCGToolset::ConnectNodePins

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 848 · function

```
TArray<UPCGNode * > UPCGToolset::ConnectNodePins(UPCGNode * FromNode,const FString & FromPinLabel,UPCGNode * ToNode,const FString & ToPinLabel)
```

AST · строки 848–954

```
850 Объявляет — using namespace PCGToolsetLibrary;
851 Если (!FromNode)
853   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: FromNode not found")
854   Возвращает {}
857 Если (!ToNode)
859   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: ToNode not found")
860   Возвращает {}
863 Если (ToNode->GetGraph() != FromNode->GetGraph())
865   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Both nodes should belong to the same graph")
866   Возвращает {}
869 Объявляет — UPCGGraph* Graph = FromNode->GetGraph();
870 Если (!Graph)
872   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Target graph is invalid")
873   Возвращает {}
877 Объявляет — UPCGPin* OutPin = FromNode->GetOutputPin(FName(FromPinLabel));
878 Если (!OutPin)
880   Объявляет — FString ErrorMessage = FString::Format(TEXT("[Add Graph Edge] From node '{0}' does not have an output pin named '{1}' within graph '{2}'"), {FromNode->GetName(), FromPinLabel, Graph->GetName()});
881   Вызывает UKismetSystemLibrary::RaiseScriptError(ErrorMessage)
882   Возвращает {}
885 Объявляет — UPCGPin* InPin = ToNode->GetInputPin(FName(ToPinLabel));
886 Если (!InPin)
888   Объявляет — FString ErrorMessage = FString::Format(TEXT("[Add Graph Edge] To node '{0}' does not have an input pin named '{1}' within graph '{2}'"), {ToNode->GetName(), ToPinLabel, Graph->GetName()});
889   Вызывает UKismetSystemLibrary::RaiseScriptError(ErrorMessage)
890   Возвращает {}
893 Объявляет — FScopedTransaction Transaction(INVTEXT("ConnectNodePinsToolCall"));
894 Вызывает Graph->Modify()
896 Объявляет — const EPCGDataTypeCompatibilityResult Compatibility = OutPin->GetCompatibilityWithOtherPin(InPin);
897 Объявляет — TArray<UPCGNode*> AddedNodes;
899 Выбор ветви — switch (Compatibility)
901   Ветка EPCGDataTypeCompatibilityResult::RequireFilter
903     Объявляет — UPCGNode* ConversionPCGNode = FPCGSubgraphHelpers::SpawnNodeAndConnect(Graph, OutPin, InPin, UPCGFilterByTypeSettings::StaticClass(), [InPin](UPCGSettings* NodeSettings) { UPCGFilterByTypeSettings* Settings = CastChecked<UPCGFilterByTypeSettings>(NodeSettings); Settings->TargetType = InPin->Properties.AllowedTypes; return true; });
911     Если (!ConversionPCGNode)
913       Вызывает Transaction.Cancel()
914       Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Format( TEXT("[Add Graph Edge] Output pin '{0}' on node '{1}' is incompatible with input pin '{2}' on node '{3}' within graph '{4}' And filter node failed to be added."), {FromPinLabel, FromNode->GetName(), ToPinLabel, ToNode->GetName(), Graph->GetName()}))
917       Возвращает {}
920     Вызывает AddedNodes.Add(ConversionPCGNode)
921     Выходит из ближайшего цикла или switch — break;
924   Ветка EPCGDataTypeCompatibilityResult::RequireConversion
926     Объявляет — TOptional<TArray<UPCGNode*>> Nodes = PCGToolset::TryAddConversionNodes(Graph, OutPin, InPin);
927     Если (!Nodes)
929       Вызывает Transaction.Cancel()
930       Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Format( TEXT("[Add Graph Edge] Output pin '{0}' on node '{1}' is incompatible with input pin '{2}' on node '{3}' within graph '{4}' And conversion node failed to be added."), {FromPinLabel, FromNode->GetName(), ToPinLabel, ToNode->GetName(), Graph->GetName()}))
933       Возвращает {}
936     Записывает в AddedNodes значение MoveTemp(*Nodes)
937     Выходит из ближайшего цикла или switch — break;
940   Ветка EPCGDataTypeCompatibilityResult::Compatible
941     Вызывает Graph->AddLabeledEdge(FromNode, FName(FromPinLabel), ToNode, FName(ToPinLabel))
942     Выходит из ближайшего цикла или switch — break;
944   Ветка default
945     Вызывает Transaction.Cancel()
946     Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Format( TEXT("[Add Graph Edge] Output pin '{0}' on node '{1}' is incompatible with input pin '{2}' on node '{3}' within graph '{4}'."), {FromPinLabel, FromNode->GetName(), ToPinLabel, ToNode->GetName(), Graph->GetName()}))
949     Возвращает {}
952 Вызывает Graph->ForceNotificationForEditor(EPCGChangeType::ExternalModification)
953 Возвращает AddedNodes
```

<a id="sym-334773"></a>

## UPCGToolset::ConnectNodePins::__anonef2e46a40502

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 905 · function

```
UPCGToolset::ConnectNodePins::__anonef2e46a40502(UPCGSettings* NodeSettings)
```

Лямбда AST · строки 905–909

```
904 Захват лямбды — [InPin]
906 Объявляет — UPCGFilterByTypeSettings* Settings = CastChecked<UPCGFilterByTypeSettings>(NodeSettings);
907 Записывает в Settings->TargetType значение InPin->Properties.AllowedTypes
908 Возвращает true
```

<a id="sym-334774"></a>

## UPCGToolset::DisconnectNodePins

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 956 · function

```
bool UPCGToolset::DisconnectNodePins(UPCGNode * FromNode,const FString & FromPinLabel,UPCGNode * ToNode,const FString & ToPinLabel)
```

AST · строки 956–1014

```
958 Если (!FromNode)
960   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: FromNode not found")
961   Возвращает false
964 Если (!ToNode)
966   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: ToNode not found")
967   Возвращает false
970 Если (ToNode->GetGraph() != FromNode->GetGraph())
972   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Both nodes should belong to the same graph")
973   Возвращает false
976 Объявляет — UPCGGraph* Graph = FromNode->GetGraph();
977 Если (!Graph)
979   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Target graph is invalid")
980   Возвращает false
984 Объявляет — UPCGPin* OutPin = FromNode->GetOutputPin(FName(FromPinLabel));
985 Если (!OutPin)
987   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Format( TEXT("[Disconnect Node Pins] From node '{0}' does not have an output pin named '{1}' within graph '{2}'"), { FromNode->GetName(), FromPinLabel, Graph->GetName() }))
990   Возвращает false
993 Объявляет — UPCGPin* InPin = ToNode->GetInputPin(FName(ToPinLabel));
994 Если (!InPin)
996   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Format( TEXT("[Disconnect Node Pins] To node '{0}' does not have an input pin named '{1}' within graph '{2}'"), { ToNode->GetName(), ToPinLabel, Graph->GetName() }))
999   Возвращает false
1002 Объявляет — FScopedTransaction Transaction(INVTEXT("DisconnectNodePinsToolCall"));
1003 Вызывает Graph->Modify()
1004 Если (!Graph->RemoveEdge(FromNode, FName(FromPinLabel), ToNode, FName(ToPinLabel)))
1006   Вызывает Transaction.Cancel()
1007   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Format( TEXT("Unable to remove edge '{0}' on node '{1}' to edge '{2}' on node '{3}' in graph '{4}'"), { *FromPinLabel, *FromNode->GetName(), *ToPinLabel, *ToNode->GetName(), *Graph->GetName() }))
1010   Возвращает false
1013 Возвращает true
```

<a id="sym-334775"></a>

## UPCGToolset::GetNodeDataView

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 1016 · function

```
FString UPCGToolset::GetNodeDataView(const APCGVolume * PCGVolume,const UPCGNode * Node,const FString & PinLabel,const FString & AttributeName,const int32 StartIndex,const int32 EndIndex)
```

AST · строки 1016–1253

```
1024 Объявляет — using namespace PCGToolsetLibrary;
1026 Если (!PCGVolume)
1028   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: PCGVolume not found")
1029   Возвращает {}
1032 Если (!Node)
1034   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: No Node found at that path")
1035   Возвращает {}
1038 Объявляет — UPCGComponent* Component = PCGVolume->PCGComponent;
1039 Если (!Component)
1041   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: No PCG Component found")
1042   Возвращает {}
1045 Объявляет — const UPCGGraph* Graph = Cast<UPCGGraph>(Node->GetOuter());
1046 Если (!Graph)
1048   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: No graph found on the PCG Component")
1049   Возвращает {}
1052 Объявляет — const bool bIsInputNode = (Node == Graph->GetInputNode());
1053 Объявляет — const bool bIsOutputNode = (Node == Graph->GetOutputNode());
1054 Объявляет — const bool bIsInputOutputNode = bIsInputNode || bIsOutputNode;
1055 Объявляет — bool bFoundInGraph = false;
1056 Если (!bIsInputOutputNode)
1058   Вызывает Graph->ForEachNodeRecursively([&](UPCGNode* GraphNode) { if (GraphNode == Node) { bFoundInGraph = true; return false; } return true; })
1070 Если (!bIsInputOutputNode && !bFoundInGraph)
1072   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Node does not belong to this graph instance")
1073   Возвращает {}
1076 Если (EndIndex < -1)
1078   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Error: EndIndex (%d) is invalid. Use -1 for all elements or a non-negative value."), EndIndex))
1079   Возвращает {}
1083 Объявляет — const UPCGPin* OutputPin = Node->GetOutputPin(FName(PinLabel));
1084 Если (!OutputPin)
1086   Объявляет — FString AvailablePins = FString::JoinBy(Node->GetOutputPins(), TEXT(", "), [](const UPCGPin* Pin) { return Pin->Properties.Label.ToString(); });
1088   Объявляет — FString ErrorMessage = FString::Printf( TEXT("Error: Node '%s' has no output pin '%s'. Available: %s"), *Node->GetFName().ToString(), *PinLabel, *AvailablePins);
1092   Вызывает UKismetSystemLibrary::RaiseScriptError(ErrorMessage)
1093   Возвращает {}
1097 Объявляет — FPCGGraphExecutionInspection& Inspection = Component->GetExecutionState().GetInspection();
1098 Если (!Inspection.IsInspecting())
1100   Вызывает Inspection.EnableInspection()
1103 Операция — using FNodeExecData = FPCGGraphExecutionInspection::FNodeExecutedNotificationData;
1105 Объявляет — const TSet<FNodeExecData> NodeStacks = Inspection.GetExecutedNodeStacks(Node);
1107 Если (NodeStacks.IsEmpty())
1109   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("No execution data for node '%s'. Inspection is now enabled - execute the graph instance via ExecuteGraphInstance and call this tool again."), *Node->GetFName().ToString()))
1112   Возвращает {}
1117 Если (NodeStacks.Num() > 1)
1119   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Node '%s' was executed %d times (inside a loop or instantiated multiple times). Per-iteration data retrieval is not yet supported."), *Node->GetFName().ToString(), NodeStacks.Num()))
1122   Возвращает {}
1126 Объявляет — FPCGStack QueryStack = NodeStacks.CreateConstIterator()->Stack;
1127 Объявляет — TArray<FPCGStackFrame>& StackFrames = QueryStack.GetStackFramesMutable();
1128 Вызывает StackFrames.Reserve(StackFrames.Num() + 2)
1129 Вызывает StackFrames.Emplace(Node)
1130 Вызывает StackFrames.Emplace(OutputPin)
1132 Объявляет — TSharedPtr<FPCGInspectionData> InspectionData = Inspection.GetInspectionDataPtr(QueryStack);
1133 Если (!InspectionData || !InspectionData->Data)
1135   Объявляет — FString ErrorMessage = FString::Printf(TEXT("Node '%s' was executed but produced no data on pin '%s'."), *Node->GetFName().ToString(), *PinLabel);
1136   Вызывает UKismetSystemLibrary::RaiseScriptError(ErrorMessage)
1137   Возвращает {}
1140 Объявляет — const FPCGDataCollection& DataCollection = *InspectionData->Data;
1141 Если (DataCollection.TaggedData.IsEmpty())
1143   Объявляет — FString ErrorMessage = FString::Printf(TEXT("Node '%s' was executed but produced no data on pin '%s'."), *Node->GetFName().ToString(), *PinLabel);
1144   Вызывает UKismetSystemLibrary::RaiseScriptError(ErrorMessage)
1145   Возвращает {}
1149 Объявляет — FInstancedStruct Params;
1150 Вызывает Params.InitializeAs<FPCGDataViewJsonParameters>()
1151 Объявляет — FPCGDataViewJsonParameters& JsonParams = Params.GetMutable<FPCGDataViewJsonParameters>();
1152 Записывает в JsonParams.AttributeLayout значение EPCGDataViewAttributeLayout::ByElement
1153 Записывает в JsonParams.bPrettyJson значение false
1155 Объявляет — const UPCGDataViewJsonConverter* Converter = GetDefault<UPCGDataViewJsonConverter>();
1157 Объявляет — TArray<FString> SerializedItems;
1158 Перебор — for (const FPCGTaggedData& TaggedData : DataCollection.TaggedData)
1160   Объявляет — const UPCGData* Data = TaggedData.Data.Get();
1161   Если (!Data)
1163     Переходит к следующей итерации — continue;
1166   Объявляет — FPCGDataView DataView;
1167   Если (const UPCGDataViewData* DataViewData = Cast<UPCGDataViewData>(Data))
1169     Записывает в DataView значение DataViewData->GetDataView()
1171   Иначе
1173     Записывает в DataView.ViewedData значение Data
1177   Если (AttributeName.IsEmpty())
1179     Записывает в DataView.Selection.bAllAttributes значение true
1181   Иначе
1183     Записывает в DataView.Selection.bAllAttributes значение false
1184     Вызывает DataView.Selection.Attributes.Reset()
1185     Вызывает DataView.Selection.Attributes.Add(FPCGAttributePropertySelector::CreateSelectorFromString<FPCGAttributePropertySelector>(AttributeName))
1189   Объявляет — TValueOrError<FString, FText> JsonResult = Converter->SerializeToString(DataView, Params);
1190   Если (JsonResult.HasError())
1192     Вызывает UKismetSystemLibrary::RaiseScriptError(JsonResult.GetError().ToString())
1193     Возвращает {}
1196   Объявляет — FString JsonString = JsonResult.StealValue();
1200   Если (StartIndex != 0 || EndIndex != -1)
1202     Объявляет — TSharedPtr<FJsonObject> JsonObject = Json::ParseJson(JsonString);
1203     Если (JsonObject)
1205       Объявляет — const int32 NumElements = PCGHelpers::GetNumberOfElements(Data);
1207       Если (StartIndex < 0 || StartIndex >= NumElements)
1209         Объявляет — FString ErrorMessage = FString::Printf(TEXT("Error: StartIndex (%d) out of bounds. Data has %d elements."), StartIndex, NumElements);
1210         Вызывает UKismetSystemLibrary::RaiseScriptError(ErrorMessage)
1211         Возвращает {}
1214       Объявляет — const int32 EffectiveEnd = (EndIndex == -1) ? NumElements : FMath::Min(EndIndex, NumElements);
1217       Цикл — for (int32 i = 0; i < NumElements; ++i)
1219         Если (i < StartIndex || i >= EffectiveEnd)
1221           Вызывает JsonObject->RemoveField(FString::Printf(TEXT("element_%d"), i))
1225       Вызывает JsonObject->SetNumberField(TEXT("totalElements"), NumElements)
1226       Записывает в JsonString значение Json::ToJsonString(JsonObject)
1228     Иначе
1230       Объявляет — FString ErrorMessage = FString::Printf(TEXT("Error: Failed to parse serialized JSON for range filtering (StartIndex=%d, EndIndex=%d)."), StartIndex, EndIndex);
1231       Вызывает UKismetSystemLibrary::RaiseScriptError(ErrorMessage)
1232       Возвращает {}
1236   Вызывает SerializedItems.Add(MoveTemp(JsonString))
1239 Если (SerializedItems.IsEmpty())
1241   Объявляет — FString ErrorMessage = FString::Printf(TEXT("Node '%s' was executed but had no qualified data on pin '%s'."), *Node->GetFName().ToString(), *PinLabel);
1242   Вызывает UKismetSystemLibrary::RaiseScriptError(ErrorMessage)
1243   Возвращает {}
1247 Если (SerializedItems.Num() == 1)
1249   Возвращает SerializedItems[0]
1252 Возвращает FString::Printf(TEXT("[%s]"), *FString::Join(SerializedItems, TEXT(",")))
```

<a id="sym-334776"></a>

## UPCGToolset::GetNodeDataView::__anonef2e46a40602

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 1059 · function

```
UPCGToolset::GetNodeDataView::__anonef2e46a40602(UPCGNode* GraphNode)
```

Лямбда AST · строки 1059–1067

```
1058 Захват лямбды — [&]
1060 Если (GraphNode == Node)
1062   Записывает в bFoundInGraph значение true
1063   Возвращает false
1066 Возвращает true
```

<a id="sym-334777"></a>

## UPCGToolset::GetNodeDataView::__anonef2e46a40702

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 1086 · function

```
UPCGToolset::GetNodeDataView::__anonef2e46a40702(const UPCGPin* Pin)
```

Лямбда AST · строки 1086–1086

```
1086 Захват лямбды — []
1086 Возвращает Pin->Properties.Label.ToString()
```

<a id="sym-334778"></a>

## UPCGToolset::AddCommentBox

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 1256 · function

```
FString UPCGToolset::AddCommentBox(UPCGGraph * Graph,const TArray<UPCGNode * > & Nodes,const FString & Comment,FLinearColor Color)
```

AST · строки 1256–1303

```
1258 Объявляет — using namespace PCGToolsetLibrary;
1259 Если (!Graph)
1261   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Graph not found")
1262   Возвращает {}
1265 Если (Nodes.IsEmpty())
1267   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: No nodes to put in comment box")
1268   Возвращает {}
1271 Если (Algo::AnyOf(Nodes, [](const UPCGNode* Node){ return Node == nullptr; }))
1273   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Nodes cannot contain null object.")
1274   Возвращает {}
1278 Если (!Algo::AllOf(Nodes, [Graph](UPCGNode* Node) { return Node->GetGraph() == Graph; }))
1280   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Nodes should all belong to the Graph")
1281   Возвращает {}
1284 Объявляет — FIntRect CommentBox = PCGToolset::GetNodesBoundBox(Nodes);
1286 Объявляет — TArray<FPCGGraphCommentNodeData> CommentNodes = Graph->GetCommentNodes();
1287 Объявляет — FPCGGraphCommentNodeData& CommentAdded = CommentNodes.Emplace_GetRef( CommentBox.Min.X, CommentBox.Min.Y, CommentBox.Width(), CommentBox.Height(), Comment, Color);
1294 Записывает в CommentAdded.GUID значение FGuid::NewGuid()
1296 Объявляет — FScopedTransaction Transaction(INVTEXT("AddCommentBoxToolCall"));
1297 Вызывает Graph->Modify()
1298 Вызывает Graph->SetCommentNodes(CommentNodes)
1299 Объявляет — [[maybe_unused]] bool bDummy = Graph->MarkPackageDirty();
1300 Вызывает Graph->ForceNotificationForEditor(EPCGChangeType::ExternalModification)
1302 Возвращает CommentAdded.GUID.ToString()
```

<a id="sym-334779"></a>

## UPCGToolset::AddCommentBox::__anonef2e46a40802

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 1271 · function

```
UPCGToolset::AddCommentBox::__anonef2e46a40802(const UPCGNode* Node)
```

Лямбда AST · строки 1271–1271

```
1271 Захват лямбды — []
1271 Возвращает Node == nullptr
```

<a id="sym-334780"></a>

## UPCGToolset::AddCommentBox::__anonef2e46a40902

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 1278 · function

```
UPCGToolset::AddCommentBox::__anonef2e46a40902(UPCGNode* Node)
```

Лямбда AST · строки 1278–1278

```
1278 Захват лямбды — [Graph]
1278 Возвращает Node->GetGraph() == Graph
```

<a id="sym-334781"></a>

## UPCGToolset::UpdateCommentBox

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 1305 · function

```
bool UPCGToolset::UpdateCommentBox(UPCGGraph * Graph,const FString & CommentId,const TArray<UPCGNode * > & Nodes,const FString & Comment,FLinearColor Color)
```

AST · строки 1305–1362

```
1308 Объявляет — using namespace PCGToolsetLibrary;
1309 Если (!Graph)
1311   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Graph not found")
1312   Возвращает false
1315 Объявляет — TArray<FPCGGraphCommentNodeData> CommentNodes = Graph->GetCommentNodes();
1316 Объявляет — FPCGGraphCommentNodeData* FoundComment = CommentNodes.FindByPredicate([&CommentId](const FPCGGraphCommentNodeData& Comment) { return Comment.GUID.ToString() == CommentId; });
1321 Если (!FoundComment)
1323   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: No Comment with the given id.")
1324   Возвращает false
1327 Если (!Nodes.IsEmpty())
1329   Если (Algo::AnyOf(Nodes, [](const UPCGNode* Node) { return Node == nullptr; }))
1331     Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Nodes cannot contain null object.")
1332     Возвращает false
1336   Если (!Algo::AllOf(Nodes, [Graph](UPCGNode* Node) { return Node->GetGraph() == Graph; }))
1338     Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Nodes should all belong to the Graph")
1339     Возвращает false
1342   Объявляет — const FIntRect CommentBox = PCGToolset::GetNodesBoundBox(Nodes);
1344   Записывает в FoundComment->NodePosX значение CommentBox.Min.X
1345   Записывает в FoundComment->NodePosY значение CommentBox.Min.Y
1346   Записывает в FoundComment->NodeWidth значение CommentBox.Width()
1347   Записывает в FoundComment->NodeHeight значение CommentBox.Height()
1350 Записывает в FoundComment->CommentColor значение Color
1351 Если (!Comment.IsEmpty())
1353   Записывает в FoundComment->NodeComment значение Comment
1356 Объявляет — FScopedTransaction Transaction(INVTEXT("UpdateCommentBoxToolCall"));
1357 Вызывает Graph->Modify()
1358 Вызывает Graph->SetCommentNodes(CommentNodes)
1359 Объявляет — [[maybe_unused]] bool bDummy = Graph->MarkPackageDirty();
1360 Вызывает Graph->ForceNotificationForEditor(EPCGChangeType::ExternalModification)
1361 Возвращает true
```

<a id="sym-334782"></a>

## UPCGToolset::UpdateCommentBox::__anonef2e46a40a02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 1317 · function

```
UPCGToolset::UpdateCommentBox::__anonef2e46a40a02(const FPCGGraphCommentNodeData& Comment)
```

Лямбда AST · строки 1317–1319

```
1316 Захват лямбды — [&CommentId]
1318 Возвращает Comment.GUID.ToString() == CommentId
```

<a id="sym-334783"></a>

## UPCGToolset::UpdateCommentBox::__anonef2e46a40b02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 1329 · function

```
UPCGToolset::UpdateCommentBox::__anonef2e46a40b02(const UPCGNode* Node)
```

Лямбда AST · строки 1329–1329

```
1329 Захват лямбды — []
1329 Возвращает Node == nullptr
```

<a id="sym-334784"></a>

## UPCGToolset::UpdateCommentBox::__anonef2e46a40c02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 1336 · function

```
UPCGToolset::UpdateCommentBox::__anonef2e46a40c02(UPCGNode* Node)
```

Лямбда AST · строки 1336–1336

```
1336 Захват лямбды — [Graph]
1336 Возвращает Node->GetGraph() == Graph
```

<a id="sym-334785"></a>

## UPCGToolset::RemoveCommentBox

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 1364 · function

```
bool UPCGToolset::RemoveCommentBox(UPCGGraph * Graph,const FString & CommentId)
```

AST · строки 1364–1390

```
1366 Если (!Graph)
1368   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: Graph not found")
1369   Возвращает false
1372 Объявляет — TArray<FPCGGraphCommentNodeData> CommentNodes = Graph->GetCommentNodes();
1373 Объявляет — const int32 NbRemoved = CommentNodes.RemoveAll([&CommentId](const FPCGGraphCommentNodeData& Comment) { return Comment.GUID.ToString() == CommentId; });
1378 Если (NbRemoved == 0)
1380   Вызывает UKismetSystemLibrary::RaiseScriptError("Error: No Comment with the given id.")
1381   Возвращает false
1384 Объявляет — FScopedTransaction Transaction(INVTEXT("RemoveCommentBoxToolCall"));
1385 Вызывает Graph->Modify()
1386 Вызывает Graph->SetCommentNodes(CommentNodes)
1387 Объявляет — [[maybe_unused]] bool bDummy = Graph->MarkPackageDirty();
1388 Вызывает Graph->ForceNotificationForEditor(EPCGChangeType::ExternalModification)
1389 Возвращает true
```

<a id="sym-334786"></a>

## UPCGToolset::RemoveCommentBox::__anonef2e46a40d02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolset.cpp, строка 1374 · function

```
UPCGToolset::RemoveCommentBox::__anonef2e46a40d02(const FPCGGraphCommentNodeData& Comment)
```

Лямбда AST · строки 1374–1376

```
1373 Захват лямбды — [&CommentId]
1375 Возвращает Comment.GUID.ToString() == CommentId
```

<a id="sym-334787"></a>

## UPCGToolsetAsync::Private::TriggerSelectionUpdate

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetAsync.cpp, строка 23 · function

```
void UPCGToolsetAsync::Private::TriggerSelectionUpdate()
```

AST · строки 23–34

```
25 Если (GEditor && GEditor->GetEditorSubsystem<ULevelEditorSubsystem>())
29   Если (UTypedElementSelectionSet* SelectionSet = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>()->GetSelectionSet())
31     Вызывает SelectionSet->OnChanged().Broadcast(SelectionSet)
```

<a id="sym-334788"></a>

## UPCGToolset::ExecuteGraphInstance

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetAsync.cpp, строка 37 · function

```
UPCGExecuteGraphInstanceAsyncResult * UPCGToolset::ExecuteGraphInstance(const APCGVolume * PCGVolume)
```

AST · строки 37–100

```
39 Объявляет — UPCGExecuteGraphInstanceAsyncResult* AsyncResult = NewObject<UPCGExecuteGraphInstanceAsyncResult>();
41 Если (!PCGVolume)
43   Вызывает AsyncResult->SetError(TEXT("Error: PCGVolume is null"))
44   Возвращает AsyncResult
47 Объявляет — UPCGComponent* Component = PCGVolume->PCGComponent;
48 Если (!Component)
50   Вызывает AsyncResult->SetError(TEXT("Error: No PCG Component found"))
51   Возвращает AsyncResult
54 Объявляет — FPCGTaskId TaskId = Component->GenerateLocalGetTaskId(/*bForce=*/true);
56 Если (TaskId != InvalidPCGTaskId)
58   Если (UPCGSubsystem* PCGSubsystem = Component->GetSubsystem())
60     Вызывает PCGSubsystem->ScheduleGeneric([Component = TWeakObjectPtr<UPCGComponent>(Component), AsyncResult = TStrongObjectPtr(AsyncResult)]() { if (!Component.IsValid()) { AsyncResult->SetError(TEXT("PCG Component was no longer valid.")); return true; } const PCGUtils::FExtraCapture& Capture = Component->GetExecutionState().GetExtraCapture(); const TMap<TWeakObjectPtr<const UPCGNode>, TArray<PCGUtils::FCapturedMessage>>& NodeToMessageMap = Capture.GetCapturedMessages(); TArray<FPCGNodeExecutionMessage> Messages; for (const TPair<TWeakObjectPtr<const UPCGNode>, TArray<PCGUtils::FCapturedMessage>>& Pair : NodeToMessageMap) { const UPCGNode* Node = Pair.Key.Get(); if (!Node) { continue; } const FString NodeName = Node->GetFName().ToString(); for (const PCGUtils::FCapturedMessage& CapturedMessage : Pair.Value) { FPCGNodeExecutionMessage& Entry = Messages.AddDefaulted_GetRef(); Entry.Message = CapturedMessage.Message; Entry.Severity = PCGToolsetLibrary::Graph::VerbosityToString(CapturedMessage.Verbosity); Entry.ReporterNode = NodeName; } } AsyncResult->SetValue(MoveTemp(Messages)); return true; }, Component, {TaskId})
94     Возвращает AsyncResult
98 Вызывает AsyncResult->SetError(FString::Format(TEXT("Failed to call Execute on instance {0}."), { PCGVolume->GetName() }))
99 Возвращает AsyncResult
```

<a id="sym-334789"></a>

## UPCGToolset::ExecuteGraphInstance::__anon842df7220102

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetAsync.cpp, строка 61 · function

```
UPCGToolset::ExecuteGraphInstance::__anon842df7220102()
```

Лямбда AST · строки 61–92

```
60 Захват лямбды — [Component = TWeakObjectPtr<UPCGComponent>(Component), AsyncResult = TStrongObjectPtr(AsyncResult)]
62 Если (!Component.IsValid())
64   Вызывает AsyncResult->SetError(TEXT("PCG Component was no longer valid."))
65   Возвращает true
68 Объявляет — const PCGUtils::FExtraCapture& Capture = Component->GetExecutionState().GetExtraCapture();
69 Объявляет — const TMap<TWeakObjectPtr<const UPCGNode>, TArray<PCGUtils::FCapturedMessage>>& NodeToMessageMap = Capture.GetCapturedMessages();
71 Объявляет — TArray<FPCGNodeExecutionMessage> Messages;
72 Перебор — for (const TPair<TWeakObjectPtr<const UPCGNode>, TArray<PCGUtils::FCapturedMessage>>& Pair : NodeToMessageMap)
74   Объявляет — const UPCGNode* Node = Pair.Key.Get();
75   Если (!Node)
77     Переходит к следующей итерации — continue;
80   Объявляет — const FString NodeName = Node->GetFName().ToString();
81   Перебор — for (const PCGUtils::FCapturedMessage& CapturedMessage : Pair.Value)
83     Объявляет — FPCGNodeExecutionMessage& Entry = Messages.AddDefaulted_GetRef();
84     Записывает в Entry.Message значение CapturedMessage.Message
85     Записывает в Entry.Severity значение PCGToolsetLibrary::Graph::VerbosityToString(CapturedMessage.Verbosity)
86     Записывает в Entry.ReporterNode значение NodeName
90 Вызывает AsyncResult->SetValue(MoveTemp(Messages))
91 Возвращает true
```

<a id="sym-334790"></a>

## UPCGToolset::ExecuteGraphInstance::__anon842df7220202

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetAsync.cpp, строка 92 · function

```
UPCGToolset::ExecuteGraphInstance::__anon842df7220202()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-334790)

<a id="sym-334791"></a>

## UPCGToolset::DrawSpline

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetAsync.cpp, строка 102 · function

```
UToolCallAsyncResultVoid * UPCGToolset::DrawSpline(const FString & ActorLabel,const FString & ActorTag,bool bRedraw,bool bClosedSpline)
```

AST · строки 102–295

```
104 Объявляет — const FEditorModeID EM_PCGEditorModeId = TEXT("EM_PCGEditorMode");
105 Вызывает ensure(IsInGameThread())
107 Объявляет — PCGUtils::FScopedCallOutputDevice OutputDevice;
108 Объявляет — PCGUtils::FScopedCall ScopedCall(nullptr, nullptr, OutputDevice);
110 Объявляет — UEditorActorSubsystem* EditorActorSubsystem = GEditor ? GEditor->GetEditorSubsystem<UEditorActorSubsystem>() : nullptr;
112 Если (!GEditor || !EditorActorSubsystem)
114   Объявляет — UToolCallAsyncResultVoid* ReturnValue = NewObject<UToolCallAsyncResultVoid>();
115   Вызывает ReturnValue->SetError(TEXT("Redraw: Invalid engine state (unable to retrieve editor or editor actor subsystem)."))
116   Возвращает ReturnValue
119 Если (bRedraw)
121   Объявляет — TArray<AActor*> AllActors = EditorActorSubsystem->GetAllLevelActors();
122   Объявляет — AActor** FoundActor = AllActors.FindByPredicate([&ActorLabel](AActor* Actor) { return Actor->GetActorLabel() == ActorLabel; });
123   Если (!FoundActor)
125     Объявляет — UToolCallAsyncResultVoid* ReturnValue = NewObject<UToolCallAsyncResultVoid>();
126     Вызывает ReturnValue->SetError(TEXT("Redraw: Actor not found."))
127     Возвращает ReturnValue
130   Вызывает EditorActorSubsystem->SetSelectedLevelActors({*FoundActor})
132 Иначе
134   Вызывает EditorActorSubsystem->SelectNothing()
137 Объявляет — IConsoleObject* EnableToolConsoleObject = IConsoleManager::Get().FindConsoleObject((TEXT("pcg.EnableTool")));
138 Объявляет — IConsoleCommand* EnableToolCommand = EnableToolConsoleObject ? EnableToolConsoleObject->AsCommand() : nullptr;
139 Объявляет — FString ToolName = bClosedSpline ? "SplineSurfaceTool" : "SplineTool";
140 Объявляет — const TArray<FString> EnableToolArgs = {ToolName};
142 Если (EnableToolCommand)
144   Если (IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get())
148     Объявляет — UWorld* EditorWorld = GEditor ? GEditor->GetEditorWorldContext(true).World() : nullptr;
149     Если (!EnableToolCommand->Execute(EnableToolArgs, EditorWorld, OutputDevice))
151       Объявляет — UToolCallAsyncResultVoid* ReturnValue = NewObject<UToolCallAsyncResultVoid>();
152       Вызывает ReturnValue->SetError(TEXT("Fail to enable draw mode."))
153       Возвращает ReturnValue
156     Объявляет — TSharedPtr<FDelegateHandle> ToolEndedDelegateHandle = MakeShared<FDelegateHandle>();
157     Объявляет — TSharedPtr<FDelegateHandle> ToolStartedDelegateHandle = MakeShared<FDelegateHandle>();
158     Объявляет — FEditorModeTools& ModeTools = GLevelEditorModeTools();
160     Объявляет — UEdMode* EditorMode = ModeTools.GetActiveScriptableMode(EM_PCGEditorModeId);
161     Объявляет — UInteractiveToolManager* ToolManager = EditorMode ? EditorMode->GetToolManager() : nullptr;
163     Если (!ToolManager)
165       Объявляет — UToolCallAsyncResultVoid* ReturnValue = NewObject<UToolCallAsyncResultVoid>();
166       Вызывает ReturnValue->SetError(TEXT("Fail to enable draw mode."))
167       Возвращает ReturnValue
170     Объявляет — UInteractiveToolManager::FToolManagerToolStartedSignature& OnEditorModeToolStarted = ToolManager->OnToolStarted;
171     Объявляет — UInteractiveToolManager::FToolManagerToolCancelledSignature& OnEditorModeToolEnded = ToolManager->OnToolEndedWithStatus;
174     Объявляет — FGuid NewActorGuidName = FGuid::NewGuid();
175     Объявляет — FString TemporaryUniqueActorLabel = "TempDrawSplineActor_" + NewActorGuidName.ToString();
177     Объявляет — TObjectPtr<UToolCallAsyncResultVoid> AsyncResult = NewObject<UToolCallAsyncResultVoid>();
178     Объявляет — auto ToolEndedLambda = [ AsyncResult = TStrongObjectPtr(AsyncResult.Get()), ActorLabel = ActorLabel, TemporaryUniqueActorLabel, bRedraw, ActorTag = ActorTag, ToolEndedDelegateHandle = ToolEndedDelegateHandle, &OnEditorModeToolEnded] (UInteractiveToolManager* ToolManager, UInteractiveTool* InTool, EToolShutdownType ShutdownReason) { ensure(IsInGameThread()); if (ToolEndedDelegateHandle && ToolEndedDelegateHandle->IsValid()) { ToolEndedDelegateHandle->Reset(); OnEditorModeToolEnded.Remove(*ToolEndedDelegateHandle); } if (ShutdownReason != EToolShutdownType::Cancel) { UEditorActorSubsystem* EditorActorSubsystem = GEditor ? GEditor->GetEditorSubsystem<UEditorActorSubsystem>() : nullptr; TArray<AActor*> AllActors; if (EditorActorSubsystem) { AllActors = EditorActorSubsystem->GetAllLevelActors(); } const FString& ActorLabelToSearch = bRedraw ? ActorLabel : TemporaryUniqueActorLabel; if (AActor** FoundActorPtr = AllActors.FindByPredicate([&ActorLabelToSearch](const AActor* Actor) { return Actor->GetActorLabel() == ActorLabelToSearch; })) { check(*FoundActorPtr); AActor* Actor = *FoundActorPtr; if (UPCGComponent* PCGComponent = Actor->FindComponentByClass<UPCGComponent>()) { Actor->RemoveOwnedComponent(PCGComponent); PCGComponent->DestroyComponent(); } if (!bRedraw) { Actor->SetActorLabel(ActorLabel); } if (!Actor->Tags.Contains(ActorTag)) { Actor->Tags.Add(FName(ActorTag)); } AsyncResult->SetCompleted(); } else { const FString ErrorMessage = FString::Format(TEXT("Cannot tag new actor as it is not in the level: '{0}'."), {ActorLabelToSearch}); AsyncResult->SetError(ErrorMessage); } } else { AsyncResult->SetError(TEXT("Tool mode was cancelled by the user.")); } // Restore to default mode anyway at the end. GLevelEditorModeTools().ActivateMode(FEditorModeID("EM_Default")); // Trigger a selection update to make sure drawn splines are still properly visible UPCGToolsetAsync::Private::TriggerSelectionUpdate(); };
246     Объявляет — auto ToolStartedLambda = [ ToolEndedLambda, AsyncResult = TStrongObjectPtr(AsyncResult.Get()), ToolEndedDelegateHandle = ToolEndedDelegateHandle, ToolStartedDelegateHandle = ToolStartedDelegateHandle, &OnEditorModeToolStarted, &OnEditorModeToolEnded, ActorLabel=TemporaryUniqueActorLabel] (UInteractiveToolManager* ToolManager, UInteractiveTool* InTool) { PCGUtils::FScopedCallOutputDevice OutputDevice; PCGUtils::FScopedCall ScopedCall(nullptr, nullptr, OutputDevice); ensure(IsInGameThread()); if (ToolStartedDelegateHandle && ToolStartedDelegateHandle->IsValid()) { ToolStartedDelegateHandle->Reset(); OnEditorModeToolStarted.Remove(*ToolStartedDelegateHandle); } // Make sure the next sequence event is caught. *ToolEndedDelegateHandle = OnEditorModeToolEnded.AddLambda(ToolEndedLambda); IConsoleObject* SetToolSettingsConsoleObject = IConsoleManager::Get().FindConsoleObject((TEXT("pcg.tool.SetGraph"))); IConsoleCommand* SetToolSettingsCommand = SetToolSettingsConsoleObject ? SetToolSettingsConsoleObject->AsCommand() : nullptr; const FString EmptyGraphPath{}; const TArray<FString> SetToolSettingsArgs = {EmptyGraphPath, ActorLabel}; UWorld* EditorWorld = GEditor ? GEditor->GetEditorWorldContext(true).World() : nullptr; if (!SetToolSettingsCommand || !SetToolSettingsCommand->Execute(SetToolSettingsArgs, EditorWorld, OutputDevice)) { AsyncResult->SetError(TEXT("Fail to set draw tool settings.")); } };
280     Записывает в *ToolStartedDelegateHandle значение OnEditorModeToolStarted.AddLambda(ToolStartedLambda)
282     Возвращает AsyncResult
284   Иначе
286     Объявляет — UToolCallAsyncResultVoid* ReturnValue = NewObject<UToolCallAsyncResultVoid>();
287     Вызывает ReturnValue->SetError(TEXT("Fail to get PCGEditorModule."))
288     Возвращает ReturnValue
292 Объявляет — UToolCallAsyncResultVoid* ReturnValue = NewObject<UToolCallAsyncResultVoid>();
293 Вызывает ReturnValue->SetError(TEXT("Unknown error."))
294 Возвращает ReturnValue
```

<a id="sym-334792"></a>

## UPCGToolset::DrawSpline::__anon842df7220302

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetAsync.cpp, строка 122 · function

```
UPCGToolset::DrawSpline::__anon842df7220302(AActor* Actor)
```

Лямбда AST · строки 122–122

```
122 Захват лямбды — [&ActorLabel]
122 Возвращает Actor->GetActorLabel() == ActorLabel
```

<a id="sym-334793"></a>

## UPCGToolset::DrawSpline::__anon842df7220402

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetAsync.cpp, строка 187 · function

```
UPCGToolset::DrawSpline::__anon842df7220402(UInteractiveToolManager* ToolManager, UInteractiveTool* InTool, EToolShutdownType ShutdownReason)
```

Лямбда AST · строки 187–244

```
178 Захват лямбды — [ AsyncResult = TStrongObjectPtr(AsyncResult.Get()), ActorLabel = ActorLabel, TemporaryUniqueActorLabel, bRedraw, ActorTag = ActorTag, ToolEndedDelegateHandle = ToolEndedDelegateHandle, &OnEditorModeToolEnded]
188 Вызывает ensure(IsInGameThread())
189 Если (ToolEndedDelegateHandle && ToolEndedDelegateHandle->IsValid())
191   Вызывает ToolEndedDelegateHandle->Reset()
192   Вызывает OnEditorModeToolEnded.Remove(*ToolEndedDelegateHandle)
195 Если (ShutdownReason != EToolShutdownType::Cancel)
197   Объявляет — UEditorActorSubsystem* EditorActorSubsystem = GEditor ? GEditor->GetEditorSubsystem<UEditorActorSubsystem>() : nullptr;
199   Объявляет — TArray<AActor*> AllActors;
200   Если (EditorActorSubsystem)
202     Записывает в AllActors значение EditorActorSubsystem->GetAllLevelActors()
205   Объявляет — const FString& ActorLabelToSearch = bRedraw ? ActorLabel : TemporaryUniqueActorLabel;
206   Если (AActor** FoundActorPtr = AllActors.FindByPredicate([&ActorLabelToSearch](const AActor* Actor) { return Actor->GetActorLabel() == ActorLabelToSearch; }))
208     Вызывает check(*FoundActorPtr)
209     Объявляет — AActor* Actor = *FoundActorPtr;
210     Если (UPCGComponent* PCGComponent = Actor->FindComponentByClass<UPCGComponent>())
212       Вызывает Actor->RemoveOwnedComponent(PCGComponent)
213       Вызывает PCGComponent->DestroyComponent()
216     Если (!bRedraw)
218       Вызывает Actor->SetActorLabel(ActorLabel)
221     Если (!Actor->Tags.Contains(ActorTag))
223       Вызывает Actor->Tags.Add(FName(ActorTag))
226     Вызывает AsyncResult->SetCompleted()
228   Иначе
230     Объявляет — const FString ErrorMessage = FString::Format(TEXT("Cannot tag new actor as it is not in the level: '{0}'."), {ActorLabelToSearch});
231     Вызывает AsyncResult->SetError(ErrorMessage)
234 Иначе
236   Вызывает AsyncResult->SetError(TEXT("Tool mode was cancelled by the user."))
240 Вызывает GLevelEditorModeTools().ActivateMode(FEditorModeID("EM_Default"))
243 Вызывает UPCGToolsetAsync::Private::TriggerSelectionUpdate()
```

<a id="sym-334794"></a>

## UPCGToolset::DrawSpline::__anon842df7220402::__anon842df7220502

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetAsync.cpp, строка 206 · function

```
UPCGToolset::DrawSpline::__anon842df7220402::__anon842df7220502(const AActor* Actor)
```

Лямбда AST · строки 206–206

```
206 Захват лямбды — [&ActorLabelToSearch]
206 Возвращает Actor->GetActorLabel() == ActorLabelToSearch
```

<a id="sym-334795"></a>

## UPCGToolset::DrawSpline::__anon842df7220602

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetAsync.cpp, строка 255 · function

```
UPCGToolset::DrawSpline::__anon842df7220602(UInteractiveToolManager* ToolManager, UInteractiveTool* InTool)
```

Лямбда AST · строки 255–279

```
246 Захват лямбды — [ ToolEndedLambda, AsyncResult = TStrongObjectPtr(AsyncResult.Get()), ToolEndedDelegateHandle = ToolEndedDelegateHandle, ToolStartedDelegateHandle = ToolStartedDelegateHandle, &OnEditorModeToolStarted, &OnEditorModeToolEnded, ActorLabel=TemporaryUniqueActorLabel]
256 Объявляет — PCGUtils::FScopedCallOutputDevice OutputDevice;
257 Объявляет — PCGUtils::FScopedCall ScopedCall(nullptr, nullptr, OutputDevice);
259 Вызывает ensure(IsInGameThread())
260 Если (ToolStartedDelegateHandle && ToolStartedDelegateHandle->IsValid())
262   Вызывает ToolStartedDelegateHandle->Reset()
263   Вызывает OnEditorModeToolStarted.Remove(*ToolStartedDelegateHandle)
267 Записывает в *ToolEndedDelegateHandle значение OnEditorModeToolEnded.AddLambda(ToolEndedLambda)
269 Объявляет — IConsoleObject* SetToolSettingsConsoleObject = IConsoleManager::Get().FindConsoleObject((TEXT("pcg.tool.SetGraph")));
271 Объявляет — IConsoleCommand* SetToolSettingsCommand = SetToolSettingsConsoleObject ? SetToolSettingsConsoleObject->AsCommand() : nullptr;
272 Объявляет — const FString EmptyGraphPath{};
273 Объявляет — const TArray<FString> SetToolSettingsArgs = {EmptyGraphPath, ActorLabel};
274 Объявляет — UWorld* EditorWorld = GEditor ? GEditor->GetEditorWorldContext(true).World() : nullptr;
275 Если (!SetToolSettingsCommand || !SetToolSettingsCommand->Execute(SetToolSettingsArgs, EditorWorld, OutputDevice))
277   Вызывает AsyncResult->SetError(TEXT("Fail to set draw tool settings."))
```

<a id="sym-334796"></a>

## PCGToolsetLibrary::Json::ParseJson

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetLibraryCore.cpp, строка 25 · function

```
TSharedPtr<FJsonObject> PCGToolsetLibrary::Json::ParseJson(const FString & JsonString)
```

Границы Ctags · строки 25–31

```
27 Объявляет — TSharedPtr<FJsonObject> JsonObject;
28 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(JsonString);
29 Вызывает FJsonSerializer::Deserialize(Reader, JsonObject)
30 Возвращает JsonObject
```

<a id="sym-334797"></a>

## PCGToolsetLibrary::Json::ToJsonString

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetLibraryCore.cpp, строка 33 · function

```
FString PCGToolsetLibrary::Json::ToJsonString(const TSharedPtr<FJsonObject> & JsonObject)
```

Границы Ctags · строки 33–39

```
35 Объявляет — FString Output;
36 Объявляет — TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> Writer = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&Output);
37 Вызывает FJsonSerializer::Serialize(JsonObject.ToSharedRef(), Writer)
38 Возвращает Output
```

<a id="sym-334798"></a>

## PCGToolsetLibrary::Json::ToJsonString

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetLibraryCore.cpp, строка 41 · function

```
FString PCGToolsetLibrary::Json::ToJsonString(const TArray<TSharedPtr<FJsonValue>> & JsonArray)
```

Границы Ctags · строки 41–47

```
43 Объявляет — FString Output;
44 Объявляет — TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> Writer = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&Output);
45 Вызывает FJsonSerializer::Serialize(JsonArray, Writer)
46 Возвращает Output
```

<a id="sym-334799"></a>

## __anon78ff3aa20111::BuildOverrideBag

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetLibraryCore.cpp, строка 54 · function

```
FInstancedPropertyBag __anon78ff3aa20111::BuildOverrideBag(TArrayView<FProperty * > Properties,const void * OverrideContainer,const void * DefaultContainer)
```

AST · строки 54–98

```
56 Объявляет — TArray<FProperty*> Overridden;
57 Объявляет — TArray<FPropertyBagPropertyDesc> Descs;
58 Перебор — for (FProperty* Property : Properties)
60   Объявляет — const void* OverridePtr = Property->ContainerPtrToValuePtr<void>(OverrideContainer);
61   Объявляет — const void* DefaultPtr = Property->ContainerPtrToValuePtr<void>(DefaultContainer);
62   Если (Property->Identical(OverridePtr, DefaultPtr))
64     Переходит к следующей итерации — continue;
67   Вызывает Overridden.Add(Property)
68   Вызывает Descs.Emplace(Property->GetFName(), Property)
71 Объявляет — FInstancedPropertyBag Result;
72 Если (Descs.IsEmpty())
74   Возвращает Result
77 Вызывает Result.AddProperties(Descs)
78 Если (!Result.GetPropertyBagStruct())
80   Возвращает {}
83 Объявляет — uint8* ResultMemory = Result.GetMutableValue().GetMemory();
84 Перебор — for (FProperty* SourceProperty : Overridden)
86   Объявляет — const FPropertyBagPropertyDesc* ResultDesc = Result.FindPropertyDescByName(SourceProperty->GetFName());
87   Если (!ResultDesc || !ResultDesc->CachedProperty)
89     Переходит к следующей итерации — continue;
92   Объявляет — const void* SourcePtr = SourceProperty->ContainerPtrToValuePtr<void>(OverrideContainer);
93   Объявляет — void* DestPtr = ResultDesc->CachedProperty->ContainerPtrToValuePtr<void>(ResultMemory);
94   Вызывает SourceProperty->CopyCompleteValue(DestPtr, SourcePtr)
97 Возвращает Result
```

<a id="sym-334800"></a>

## PCGToolsetLibrary::Graph::BuildFilteredBag

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetLibraryCore.cpp, строка 102 · function

```
FInstancedPropertyBag PCGToolsetLibrary::Graph::BuildFilteredBag(const FInstancedPropertyBag & SourceBag)
```

Границы Ctags · строки 102–135

```
104 Объявляет — const UPropertyBag* BagStruct = SourceBag.GetPropertyBagStruct();
105 Если (!BagStruct)
107   Возвращает {}
110 Объявляет — TArray<FPropertyBagPropertyDesc> FilteredDescs;
111 Перебор — for (const FPropertyBagPropertyDesc& Desc : BagStruct->GetPropertyDescs())
113   Если (!Desc.CachedProperty)
115     Переходит к следующей итерации — continue;
118   Если (IsPrimitiveInternalParam(Desc.CachedProperty))
120     Переходит к следующей итерации — continue;
123   Вызывает FilteredDescs.Add(Desc)
126 Если (FilteredDescs.IsEmpty())
128   Возвращает {}
131 Объявляет — FInstancedPropertyBag Result;
132 Вызывает Result.AddProperties(FilteredDescs)
133 Вызывает Result.CopyMatchingValuesByName(SourceBag)
134 Возвращает Result
```

<a id="sym-334801"></a>

## PCGToolsetLibrary::Graph::EnablePropertyOverrides

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetLibraryCore.cpp, строка 137 · function

```
void PCGToolsetLibrary::Graph::EnablePropertyOverrides(UPCGGraphInstance * GraphInstance,const TSharedPtr<FJsonObject> & JsonKeys)
```

Границы Ctags · строки 137–158

```
139 Если (!GraphInstance || !JsonKeys.IsValid())
141   Завершает вызов без значения
144 Объявляет — FInstancedPropertyBag* Parameters = GraphInstance->GetMutableUserParametersStruct_Unsafe();
145 Если (!Parameters)
147   Завершает вызов без значения
150 Перебор — for (const auto& Pair : JsonKeys->Values)
152   Объявляет — const FName ParamName(*FString(Pair.Key).TrimStartAndEnd());
153   Если (const FPropertyBagPropertyDesc* PropertyDesc = Parameters->FindPropertyDescByName(ParamName))
155     Вызывает GraphInstance->UpdatePropertyOverride(PropertyDesc->CachedProperty, true)
```

<a id="sym-334802"></a>

## PCGToolsetLibrary::Graph::IsPrimitiveInternalParam

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetLibraryCore.cpp, строка 160 · function

```
bool PCGToolsetLibrary::Graph::IsPrimitiveInternalParam(const FProperty * Property)
```

Границы Ctags · строки 160–163

```
162 Возвращает Constants::PrimitiveInternalParamNames.Contains(Property->GetAuthoredName())
```

<a id="sym-334803"></a>

## PCGToolsetLibrary::Graph::RaiseScopedErrors

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetLibraryCore.cpp, строка 165 · function

```
void PCGToolsetLibrary::Graph::RaiseScopedErrors(const PCGUtils::FScopedCall & ScopedCall)
```

Границы Ctags · строки 165–176

```
168 Объявляет — TArray<PCGUtils::FCapturedMessage> CapturedMessagesCopy = ScopedCall.CapturedMessages;
169 Перебор — for (const PCGUtils::FCapturedMessage& Message : CapturedMessagesCopy)
171   Если (Message.Verbosity == ELogVerbosity::Error || Message.Verbosity == ELogVerbosity::Warning)
173     Вызывает UKismetSystemLibrary::RaiseScriptError(Message.Message)
```

<a id="sym-334804"></a>

## PCGToolsetLibrary::Graph::VerbosityToString

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetLibraryCore.cpp, строка 178 · function

```
FString PCGToolsetLibrary::Graph::VerbosityToString(ELogVerbosity::Type Verbosity)
```

Границы Ctags · строки 178–189

```
180 Выбор ветви — switch (Verbosity)
182   Ветка ELogVerbosity::Error
183     Возвращает TEXT("Error")
184   Ветка ELogVerbosity::Warning
185     Возвращает TEXT("Warning")
186   Ветка default
187     Возвращает TEXT("Feedback")
```

<a id="sym-334805"></a>

## PCGToolsetLibrary::Graph::GetGraphParams

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetLibraryCore.cpp, строка 192 · function

```
FInstancedPropertyBag PCGToolsetLibrary::Graph::GetGraphParams(const UPCGGraph * Graph)
```

Границы Ctags · строки 192–202

```
194 Объявляет — const FInstancedPropertyBag* PropertyBag = Graph ? Graph->GetUserParametersStruct() : nullptr;
196 Если (!PropertyBag || !PropertyBag->IsValid())
198   Возвращает {}
201 Возвращает BuildFilteredBag(*PropertyBag)
```

<a id="sym-334806"></a>

## PCGToolsetLibrary::Graph::GetSubgraphNodeParamOverrides

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetLibraryCore.cpp, строка 204 · function

```
FInstancedPropertyBag PCGToolsetLibrary::Graph::GetSubgraphNodeParamOverrides(const UPCGSubgraphSettings * SubgraphSettings,const UPCGGraph * Subgraph)
```

Границы Ctags · строки 204–252

```
206 Если (!SubgraphSettings)
208   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: Invalid subgraph settings"))
209   Возвращает {}
212 Объявляет — const TObjectPtr<UPCGGraphInstance> SubgraphInstance = SubgraphSettings->SubgraphInstance;
213 Если (!SubgraphInstance)
215   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: Subgraph node has no subgraph instance"))
216   Возвращает {}
219 Объявляет — const FInstancedPropertyBag* DefaultBag = Subgraph ? Subgraph->GetUserParametersStruct() : nullptr;
220 Объявляет — const FInstancedPropertyBag* OverridesBag = SubgraphInstance->GetUserParametersStruct();
221 Если (!DefaultBag || !DefaultBag->IsValid() || !OverridesBag || !OverridesBag->IsValid())
223   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: Unable to retrieve subgraph node param overrides"))
224   Возвращает {}
227 Объявляет — const TConstArrayView<FPropertyBagPropertyDesc> DefaultDescs = DefaultBag->GetPropertyBagStruct()->GetPropertyDescs();
228 Объявляет — const TConstArrayView<FPropertyBagPropertyDesc> OverrideDescs = OverridesBag->GetPropertyBagStruct()->GetPropertyDescs();
229 Если (DefaultDescs.Num() != OverrideDescs.Num())
231   Возвращает {}
234 Объявляет — TArray<FProperty*> OverrideProperties;
235 Цикл — for (int32 i = 0; i < OverrideDescs.Num(); ++i)
237   Если (OverrideDescs[i].Name != DefaultDescs[i].Name)
239     Возвращает {}
242   Объявляет — FProperty* Property = const_cast<FProperty*>(OverrideDescs[i].CachedProperty);
243   Если (!Property || IsPrimitiveInternalParam(Property))
245     Переходит к следующей итерации — continue;
248   Вызывает OverrideProperties.Add(Property)
251 Возвращает BuildOverrideBag(OverrideProperties, OverridesBag->GetValue().GetMemory(), DefaultBag->GetValue().GetMemory())
```

<a id="sym-334807"></a>

## PCGToolsetLibrary::Graph::SetGraphInstanceParams

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetLibraryCore.cpp, строка 254 · function

```
bool PCGToolsetLibrary::Graph::SetGraphInstanceParams(UPCGGraphInstance * GraphInstance,const FString & JsonParams)
```

Границы Ctags · строки 254–278

```
256 Если (!GraphInstance)
258   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: GraphInstance is null"))
259   Возвращает false
262 Объявляет — TSharedPtr<FJsonObject> ParsedJson = Json::ParseJson(JsonParams);
263 Если (!ParsedJson.IsValid())
265   Возвращает false
268 Вызывает EnablePropertyOverrides(GraphInstance, ParsedJson)
272 Объявляет — TSharedPtr<FJsonObject> Overrides = MakeShared<FJsonObject>();
273 Вызывает Overrides->SetObjectField(TEXT("Parameters"), ParsedJson)
274 Объявляет — TSharedPtr<FJsonObject> Wrapped = MakeShared<FJsonObject>();
275 Вызывает Wrapped->SetObjectField(TEXT("ParametersOverrides"), Overrides)
277 Возвращает UToolsetLibrary::SetObjectProperties(GraphInstance, Json::ToJsonString(Wrapped), EBypassContainerCheck::Yes)
```

<a id="sym-334808"></a>

## PCGToolsetLibrary::Graph::GetNodeInfo

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetLibraryCore.cpp, строка 280 · function

```
FPCGNodeInfo PCGToolsetLibrary::Graph::GetNodeInfo(const UPCGNode * Node)
```

Границы Ctags · строки 280–320

```
282 Объявляет — FPCGNodeInfo Info;
283 Если (!Node || !Node->GetSettings())
285   Возвращает Info
288 Объявляет — UPCGSettings* Settings = Node->GetSettings();
289 Если (Settings->IsA<UPCGSubgraphSettings>())
291   Объявляет — UPCGSubgraphSettings* SubgraphSettings = Cast<UPCGSubgraphSettings>(Settings);
292   Объявляет — const UPCGGraph* Subgraph = SubgraphSettings->GetSubgraph();
293   Если (Subgraph)
295     Записывает в Info.NodeType значение FString::Format(TEXT("Subgraph({0})"), {Subgraph->GetFName().ToString()})
296     Записывает в Info.ParamOverrides значение GetSubgraphNodeParamOverrides(SubgraphSettings, Subgraph)
298   Иначе
300     Записывает в Info.NodeType значение TEXT("Subgraph")
303 Иначе
305   Записывает в Info.NodeType значение Node->GetDefaultTitle().ToString()
306   Объявляет — UClass* SettingsClass = Settings->GetClass();
307   Объявляет — TArray<FProperty*> Properties = GetNodePropertiesFromSettings(SettingsClass);
308   Объявляет — const UPCGSettings* DefaultSettings = GetRealDefaultObject(SettingsClass);
309   Записывает в Info.ParamOverrides значение BuildOverrideBag(Properties, Settings, DefaultSettings)
312 Записывает в Info.Name значение Node->GetFName().ToString()
313 Записывает в Info.Path значение Node->GetPathName()
314 Записывает в Info.Position значение FString::Format(TEXT("({0}, {1})"), {Node->PositionX, Node->PositionY})
315 Записывает в Info.Title значение Node->GetNodeTitle(EPCGNodeTitleType::ListView).ToString()
316 Записывает в Info.bEnabled значение Node->GetSettingsInterface()->bEnabled
317 Записывает в Info.Comment значение Node->NodeComment
319 Возвращает Info
```

<a id="sym-334809"></a>

## PCGToolsetLibrary::Graph::GetGraphNodesInfo

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetLibraryCore.cpp, строка 323 · function

```
TArray<FPCGNodeInfo> PCGToolsetLibrary::Graph::GetGraphNodesInfo(const UPCGGraph * Graph)
```

Границы Ctags · строки 323–343

```
325 Объявляет — TArray<FPCGNodeInfo> Nodes;
326 Если (!Graph)
328   Возвращает Nodes
331 Объявляет — TArray<UPCGNode*> GraphNodes = Graph->GetNodes();
332 Вызывает GraphNodes.Add(Graph->GetInputNode())
333 Вызывает GraphNodes.Add(Graph->GetOutputNode())
334 Перебор — for (UPCGNode* GraphNode : GraphNodes)
336   Если (GraphNode && GraphNode->GetSettings())
338     Вызывает Nodes.Add(GetNodeInfo(GraphNode))
342 Возвращает Nodes
```

<a id="sym-334810"></a>

## PCGToolsetLibrary::Graph::GetNodePropertiesFromSettings

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetLibraryCore.cpp, строка 346 · function

```
TArray<FProperty * > PCGToolsetLibrary::Graph::GetNodePropertiesFromSettings(TSubclassOf<UPCGSettings> InSettingsClass)
```

Границы Ctags с фрагментами · строки 346–377

```
348 Объявляет — TArray<FProperty*> Properties;
350 Объявляет — const UStruct* StopClass = UPCGSettings::StaticClass();
351 Цикл — for (const UStruct* CurClass = InSettingsClass; CurClass != nullptr && (StopClass == nullptr || CurClass != StopClass); CurClass = CurClass->GetSuperStruct())
353   Цикл — for (TFieldIterator<FProperty> InputIt(CurClass, EFieldIteratorFlags::ExcludeSuper, EFieldIteratorFlags::ExcludeDeprecated); InputIt; ++InputIt)
355     Объявляет — FProperty* Property = *InputIt;
356     Если (!Property)
358       Переходит к следующей итерации — continue;
361     Если (IsPrimitiveInternalParam(Property))
363       Вызывает UE_LOG(LogPCGToolset, Log, TEXT("Skipping internal primitive param %s"), *Property->GetFName().ToString())
364       Переходит к следующей итерации — continue;
367     Если (!Property->HasAnyPropertyFlags(CPF_Edit) || Property->HasAnyPropertyFlags(CPF_AdvancedDisplay) || Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPCGSettings, Seed))
369       Вызывает UE_LOG(LogPCGToolset, Log, TEXT("Skipping property %s for node settings %s"), *Property->GetFName().ToString(), *InSettingsClass->GetAuthoredName())
373     Вызывает Properties.Add(Property)
376 Возвращает Properties
```

<a id="sym-334811"></a>

## PCGToolsetLibrary::Graph::GetNodeNameToSettingsMap

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetLibraryCore.cpp, строка 379 · function

```
const TMap<FName,UPCGSettings * > & PCGToolsetLibrary::Graph::GetNodeNameToSettingsMap()
```

Границы Ctags · строки 379–414

```
381 Вызывает ensure(IsInGameThread())
382 Объявляет — static TMap<FName, UPCGSettings*> NodeNameToSettingsMap;
384 Если (NodeNameToSettingsMap.IsEmpty())
386   Объявляет — TArray<UClass*> PCGSettingsClasses;
387   Вызывает GetDerivedClasses(UPCGSettings::StaticClass(), PCGSettingsClasses, true)
388   Объявляет — TMap<FName, TSubclassOf<UPCGSettings>> SettingsMap;
389   Объявляет — UPackage* PCGPackage = FindPackage(nullptr, TEXT("/Script/PCG"));
391   Перебор — for (UClass* PCGSettingClass : PCGSettingsClasses)
393     Если (PCGSettingClass->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_Hidden))
395       Переходит к следующей итерации — continue;
398     Если (!PCGSettingClass->IsInPackage(PCGPackage))
400       Переходит к следующей итерации — continue;
403     Объявляет — UPCGSettings* PCGSettings = GetRealDefaultObject(PCGSettingClass);
404     Если (!PCGSettings || !PCGSettings->bExposeToLibrary)
406       Переходит к следующей итерации — continue;
409     Вызывает NodeNameToSettingsMap.Add(FName(*PCGSettings->GetDefaultNodeTitle().ToString()), PCGSettings)
413 Возвращает NodeNameToSettingsMap
```

<a id="sym-334812"></a>

## PCGToolsetLibrary::Graph::GetNodePinsSchema

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetLibraryCore.cpp, строка 417 · function

```
TArray<FPCGPinInfo> PCGToolsetLibrary::Graph::GetNodePinsSchema(const TArray<FPCGPinProperties> & PinProperties)
```

Границы Ctags · строки 417–430

```
419 Объявляет — TArray<FPCGPinInfo> PinInfos;
420 Вызывает Algo::Transform(PinProperties, PinInfos, [](const FPCGPinProperties& Property) { FPCGPinInfo Info; Info.Name = Property.Label.ToString(); Info.Type = Property.AllowedTypes.ToDisplayText().ToString(); Info.Description = Property.Tooltip.ToString(); return Info; })
429 Возвращает PinInfos
```

<a id="sym-334813"></a>

## PCGToolsetLibrary::Graph::GetNodePinsSchema::__anon78ff3aa20202

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetLibraryCore.cpp, строка 421 · function

```
PCGToolsetLibrary::Graph::GetNodePinsSchema::__anon78ff3aa20202(const FPCGPinProperties& Property)
```

Лямбда AST · строки 421–427

```
420 Захват лямбды — []
422 Объявляет — FPCGPinInfo Info;
423 Записывает в Info.Name значение Property.Label.ToString()
424 Записывает в Info.Type значение Property.AllowedTypes.ToDisplayText().ToString()
425 Записывает в Info.Description значение Property.Tooltip.ToString()
426 Возвращает Info
```

<a id="sym-334814"></a>

## PCGToolsetLibrary::Graph::GetGraphEdges

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetLibraryCore.cpp, строка 433 · function

```
TArray<FPCGEdgeInfo> PCGToolsetLibrary::Graph::GetGraphEdges(const UPCGGraph * Graph)
```

Границы Ctags с фрагментами · строки 433–454

```
435 Если (!Graph)
437   Возвращает {}
440 Объявляет — const TArray<UPCGEdge*> Edges = Graph->GetAllEdges();
441 Объявляет — TArray<FPCGEdgeInfo> EdgeInfos;
442 Вызывает Algo::Transform(Edges, EdgeInfos, [](const UPCGEdge* Edge) { check(Edge) FPCGEdgeInfo Info; Info.SrcNode = Edge->GetInputNode()->GetFName().ToString(); Info.SrcPin = Edge->GetInputPinLabel().ToString(); Info.DestNode = Edge->GetOutputNode()->GetFName().ToString(); Info.DestPin = Edge->GetOutputPinLabel().ToString(); return Info; })
453 Возвращает EdgeInfos
```

<a id="sym-334815"></a>

## PCGToolsetLibrary::Graph::GetGraphEdges::__anon78ff3aa20302

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetLibraryCore.cpp, строка 443 · function

```
PCGToolsetLibrary::Graph::GetGraphEdges::__anon78ff3aa20302(const UPCGEdge* Edge)
```

Лямбда AST с фрагментами · строки 443–451

```
442 Захват лямбды — []
444 Вызывает check(Edge)
445 Объявляет — FPCGEdgeInfo Info;
446 Записывает в Info.SrcNode значение Edge->GetInputNode()->GetFName().ToString()
447 Записывает в Info.SrcPin значение Edge->GetInputPinLabel().ToString()
448 Записывает в Info.DestNode значение Edge->GetOutputNode()->GetFName().ToString()
449 Записывает в Info.DestPin значение Edge->GetOutputPinLabel().ToString()
450 Возвращает Info
```

<a id="sym-334816"></a>

## PCGToolsetLibrary::Graph::GetRealDefaultObject

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetLibraryCore.cpp, строка 457 · function

```
UPCGSettings * PCGToolsetLibrary::Graph::GetRealDefaultObject(UClass * PCGSettingClass)
```

Границы Ctags · строки 457–473

```
459 Если (!PCGSettingClass)
461   Возвращает nullptr
465 Объявляет — static TMap<UClass*, TStrongObjectPtr<UPCGSettings>> DefaultObjectMap;
466 Объявляет — TStrongObjectPtr<UPCGSettings>& FoundDefaultObject = DefaultObjectMap.FindOrAdd(PCGSettingClass);
467 Если (FoundDefaultObject == nullptr)
469   Вызывает FoundDefaultObject.Reset(NewObject<UPCGSettings>(GetTransientPackage(), PCGSettingClass))
472 Возвращает FoundDefaultObject.Get()
```

<a id="sym-334817"></a>

## PCGToolsetLibrary::Constants::GetSubgraphDirectories

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetLibraryCore.cpp, строка 476 · function

```
TSet<FName> PCGToolsetLibrary::Constants::GetSubgraphDirectories()
```

Границы Ctags · строки 476–486

```
478 Объявляет — const UPCGToolsetSettings* Settings = GetDefault<UPCGToolsetSettings>();
479 Объявляет — TSet<FName> Directories;
480 Перебор — for (const FDirectoryPath& DirPath : Settings->SubgraphDirectories)
482   Вызывает Directories.Add(FName(*DirPath.Path))
485 Возвращает Directories
```

<a id="sym-334818"></a>

## PCGToolsetLibrary::Constants::GetExamplesDirectories

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetLibraryCore.cpp, строка 488 · function

```
TSet<FName> PCGToolsetLibrary::Constants::GetExamplesDirectories()
```

Границы Ctags · строки 488–498

```
490 Объявляет — const UPCGToolsetSettings* Settings = GetDefault<UPCGToolsetSettings>();
491 Объявляет — TSet<FName> Directories;
492 Перебор — for (const FDirectoryPath& DirPath : Settings->ExampleGraphDirectories)
494   Вызывает Directories.Add(FName(*DirPath.Path))
497 Возвращает Directories
```

<a id="sym-334819"></a>

## PCGToolsetLibrary::Constants::GetInstantGraphDirectories

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetLibraryCore.cpp, строка 500 · function

```
TSet<FName> PCGToolsetLibrary::Constants::GetInstantGraphDirectories()
```

Границы Ctags · строки 500–510

```
502 Объявляет — const UPCGToolsetSettings* Settings = GetDefault<UPCGToolsetSettings>();
503 Объявляет — TSet<FName> Directories;
504 Перебор — for (const FDirectoryPath& DirPath : Settings->InstantGraphDirectories)
506   Вызывает Directories.Add(FName(*DirPath.Path))
509 Возвращает Directories
```

<a id="sym-334820"></a>

## PCGToolsetLibrary::Graph::FindGraphPaths

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetLibraryCore.cpp, строка 513 · function

```
TArray<FString> PCGToolsetLibrary::Graph::FindGraphPaths(const TSet<FName> & PackagePaths,TFunctionRef<bool (const FString &)> PathPredicate)
```

Границы Ctags · строки 513–555

```
515 Объявляет — FARFilter Filter;
516 Записывает в Filter.bRecursiveClasses значение true
517 Записывает в Filter.bRecursivePaths значение true
518 Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
519 Перебор — for (const FName Directory : PackagePaths)
521   Вызывает Filter.PackagePaths.Add(Directory)
524 Вызывает Filter.ClassPaths.Add(UPCGGraphInterface::StaticClass()->GetClassPathName())
526 Объявляет — const IAssetRegistry& Registry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
527 Объявляет — TArray<FAssetData> AssetData;
528 Вызывает Registry.GetAssets(Filter, AssetData)
530 Объявляет — TArray<FString> Paths;
531 Перебор — for (const FAssetData& Data : AssetData)
533   Если (Data.IsRedirector())
535     Переходит к следующей итерации — continue;
539   Объявляет — bool bIsTemplate = false;
540   Вызывает Data.GetTagValue(GET_MEMBER_NAME_CHECKED(UPCGGraph, bIsTemplate), bIsTemplate)
541   Если (bIsTemplate)
543     Переходит к следующей итерации — continue;
546   Объявляет — const FString PathName = Data.GetSoftObjectPath().ToString();
547   Если (!PathPredicate(PathName))
549     Переходит к следующей итерации — continue;
552   Вызывает Paths.Add(PathName)
554 Возвращает Paths
```

<a id="sym-334821"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetModule.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogPCGToolset)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-334822"></a>

## FPCGToolsetModule::StartupModule

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetModule.cpp, строка 18 · function

```
void FPCGToolsetModule::StartupModule()
```

AST · строки 18–29

```
20 Вызывает UToolsetRegistry::RegisterToolsetClass(UPCGToolset::StaticClass())
21 Вызывает UToolsetRegistry::RegisterToolsetClass(UPCGSpatialToolset::StaticClass())
23 Записывает в SelectorConverter значение MakeShared<UE::PCGToolset::FPCGAttributePropertySelectorConverter>()
24 Объявляет — TValueOrError<TObjectPtr<UToolsetRegistrySubsystem>, FString> Subsystem = UToolsetRegistrySubsystem::Get(TEXT("PCGToolset"));
25 Если (Subsystem.HasValue())
27   Вызывает Subsystem.GetValue()->ToolsetRegistry.RegisterConverter(SelectorConverter)
```

<a id="sym-334823"></a>

## FPCGToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetModule.cpp, строка 31 · function

```
void FPCGToolsetModule::ShutdownModule()
```

AST · строки 31–46

```
33 Если (SelectorConverter.IsValid())
35   Объявляет — TValueOrError<TObjectPtr<UToolsetRegistrySubsystem>, FString> Subsystem = UToolsetRegistrySubsystem::Get();
36   Если (Subsystem.HasValue())
38     Вызывает Subsystem.GetValue()->ToolsetRegistry.UnregisterConverter(SelectorConverter)
41   Вызывает SelectorConverter.Reset()
44 Вызывает UToolsetRegistry::UnregisterToolsetClass(UPCGToolset::StaticClass())
45 Вызывает UToolsetRegistry::UnregisterToolsetClass(UPCGSpatialToolset::StaticClass())
```

<a id="sym-334824"></a>

## UPCGToolsetSettings::UPCGToolsetSettings

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetSettings.cpp, строка 7 · function

```
UPCGToolsetSettings::UPCGToolsetSettings()
```

AST · строки 7–13

```
10 Вызывает SubgraphDirectories.Add(FDirectoryPath{TEXT("/PCGPrimitives/Primitives")})
11 Вызывает ExampleGraphDirectories.Add(FDirectoryPath{TEXT("/PCGPrimitives/Examples")})
12 Вызывает InstantGraphDirectories.Add(FDirectoryPath{TEXT("/PCGPrimitives/Instants")})
```

<a id="sym-334825"></a>

## UPCGToolsetSettings::GetCategoryName

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetSettings.cpp, строка 15 · function

```
FName UPCGToolsetSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает TEXT("Plugins")
```

<a id="sym-334826"></a>

## UPCGToolsetSettings::GetSectionText

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetSettings.cpp, строка 21 · function

```
FText UPCGToolsetSettings::GetSectionText() const
```

Возвращает результат LOCTEXT с аргументами "SectionText", "PCG Toolset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("SectionText", "PCG Toolset")
```

<a id="sym-334827"></a>

## UPCGToolsetSettings::GetSectionDescription

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/PCGToolsetSettings.cpp, строка 26 · function

```
FText UPCGToolsetSettings::GetSectionDescription() const
```

Возвращает результат LOCTEXT с аргументами "SectionDescription", "Configure AI-assisted PCG graph generation settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("SectionDescription", "Configure AI-assisted PCG graph generation settings")
```

<a id="sym-334828"></a>

## SelectorTestHelpers::GetSelectorProperty

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGAttributePropertySelectorConverterTest.cpp, строка 16 · function

```
FStructProperty * SelectorTestHelpers::GetSelectorProperty()
```

AST · строки 16–20

```
18 Возвращает CastField<FStructProperty>( FPCGAttributeSelectorTestHolder::StaticStruct()->FindPropertyByName(TEXT("Selector")))
```

<a id="sym-334829"></a>

## SelectorTestHelpers::GetPlainStringProperty

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGAttributePropertySelectorConverterTest.cpp, строка 22 · function

```
FProperty * SelectorTestHelpers::GetPlainStringProperty()
```

AST · строки 22–25

```
24 Возвращает FPCGAttributeSelectorTestHolder::StaticStruct()->FindPropertyByName(TEXT("PlainString"))
```

<a id="sym-334830"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGAttributePropertySelectorConverterTest.cpp, строка 34 · function

```
END_DEFINE_SPEC(FPCGAttributePropertySelectorConverterSpec)
```

Границы Ctags · строки 34–149

```
38 Вызывает Describe(TEXT("Round-trip"), [this]() { It(TEXT("preserves DSL selectors through PropertyToJsonData and JsonDataToProperty"), [this]() { const TArray<FString> Cases = { TEXT("$Density"), TEXT("MyAttr"), TEXT("MyAttr.X.Y"), TEXT("@Elements.MyAttr"), }; FStructProperty* SelectorProp = SelectorTestHelpers::GetSelectorProperty(); if (!TestNotNull(TEXT("Selector property reflected"), SelectorProp)) { return; } for (const FString& Input : Cases) { FPCGAttributeSelectorTestHolder Source; Source.Selector.Update(FStringView(Input)); const FString SourceCanonical = Source.Selector.ToString(); const TSharedPtr<FJsonValue> Json = Converter.PropertyToJsonData( SelectorProp, SelectorProp->ContainerPtrToValuePtr<void>(&Source)); if (!TestTrue(TEXT("PropertyToJsonData returned a value"), Json.IsValid())) { continue; } FString JsonString; TestTrue(TEXT("JSON value is a string"), Json->TryGetString(JsonString)); TestEqual(*FString::Printf(TEXT("Serialized form for '%s'"), *Input), JsonString, SourceCanonical); FPCGAttributeSelectorTestHolder Sink; const bool bParsed = Converter.JsonDataToProperty( Json, SelectorProp, SelectorProp->ContainerPtrToValuePtr<void>(&Sink), nullptr); TestTrue(*FString::Printf(TEXT("JsonDataToProperty parsed '%s'"), *Input), bParsed); TestEqual(*FString::Printf(TEXT("Round-tripped '%s'"), *Input), Sink.Selector.ToString(), SourceCanonical); } }); })
83 Вызывает Describe(TEXT("Schema and CanConvertProperty"), [this]() { It(TEXT("emits a string schema with DSL examples"), [this]() { FStructProperty* SelectorProp = SelectorTestHelpers::GetSelectorProperty(); if (!TestNotNull(TEXT("Selector property reflected"), SelectorProp)) { return; } const TSharedPtr<FJsonObject> Schema = Converter.PropertyToJsonSchema(SelectorProp); if (!TestTrue(TEXT("Schema returned"), Schema.IsValid())) { return; } TestEqual(TEXT("Schema type"), Schema->GetStringField(TEXT("type")), TEXT("string")); FString Description; TestTrue(TEXT("Schema has a description"), Schema->TryGetStringField(TEXT("description"), Description)); TestTrue(TEXT("Description hints at '$' qualifier"), Description.Contains(TEXT("$"))); TestTrue(TEXT("Description hints at '@' qualifier"), Description.Contains(TEXT("@"))); }); It(TEXT("matches selector struct properties and ignores plain strings"), [this]() { FStructProperty* SelectorProp = SelectorTestHelpers::GetSelectorProperty(); FProperty* StringProp = SelectorTestHelpers::GetPlainStringProperty(); if (!TestNotNull(TEXT("Selector property reflected"), SelectorProp) || !TestNotNull(TEXT("String property reflected"), StringProp)) { return; } TestTrue(TEXT("CanConvertProperty(selector)"), Converter.CanConvertProperty(SelectorProp)); TestFalse(TEXT("CanConvertProperty(FString)"), Converter.CanConvertProperty(StringProp)); }); })
123 Вызывает Describe(TEXT("JsonDataToProperty rejects malformed input"), [this]() { It(TEXT("returns false on non-string JSON values"), [this]() { FStructProperty* SelectorProp = SelectorTestHelpers::GetSelectorProperty(); if (!TestNotNull(TEXT("Selector property reflected"), SelectorProp)) { return; } struct FCase { const TCHAR* Label; TSharedPtr<FJsonValue> Value; }; const TArray<FCase> Cases = { { TEXT("null"), TSharedPtr<FJsonValue>() }, { TEXT("object"), MakeShared<FJsonValueObject>(MakeShared<FJsonObject>()) }, { TEXT("array"), MakeShared<FJsonValueArray>(TArray<TSharedPtr<FJsonValue>>()) }, }; for (const FCase& Case : Cases) { FPCGAttributeSelectorTestHolder Sink; const bool bParsed = Converter.JsonDataToProperty( Case.Value, SelectorProp, SelectorProp->ContainerPtrToValuePtr<void>(&Sink), nullptr); TestFalse(*FString::Printf(TEXT("Rejects %s value"), Case.Label), bParsed); } }); })
```

<a id="sym-334831"></a>

## END_DEFINE_SPEC::__anond585624e0102

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGAttributePropertySelectorConverterTest.cpp, строка 39 · function

```
END_DEFINE_SPEC::__anond585624e0102()
```

Лямбда AST · строки 39–81

```
38 Захват лямбды — [this]
40 Вызывает It(TEXT("preserves DSL selectors through PropertyToJsonData and JsonDataToProperty"), [this]() { const TArray<FString> Cases = { TEXT("$Density"), TEXT("MyAttr"), TEXT("MyAttr.X.Y"), TEXT("@Elements.MyAttr"), }; FStructProperty* SelectorProp = SelectorTestHelpers::GetSelectorProperty(); if (!TestNotNull(TEXT("Selector property reflected"), SelectorProp)) { return; } for (const FString& Input : Cases) { FPCGAttributeSelectorTestHolder Source; Source.Selector.Update(FStringView(Input)); const FString SourceCanonical = Source.Selector.ToString(); const TSharedPtr<FJsonValue> Json = Converter.PropertyToJsonData( SelectorProp, SelectorProp->ContainerPtrToValuePtr<void>(&Source)); if (!TestTrue(TEXT("PropertyToJsonData returned a value"), Json.IsValid())) { continue; } FString JsonString; TestTrue(TEXT("JSON value is a string"), Json->TryGetString(JsonString)); TestEqual(*FString::Printf(TEXT("Serialized form for '%s'"), *Input), JsonString, SourceCanonical); FPCGAttributeSelectorTestHolder Sink; const bool bParsed = Converter.JsonDataToProperty( Json, SelectorProp, SelectorProp->ContainerPtrToValuePtr<void>(&Sink), nullptr); TestTrue(*FString::Printf(TEXT("JsonDataToProperty parsed '%s'"), *Input), bParsed); TestEqual(*FString::Printf(TEXT("Round-tripped '%s'"), *Input), Sink.Selector.ToString(), SourceCanonical); } })
```

<a id="sym-334832"></a>

## END_DEFINE_SPEC::__anond585624e0102::__anond585624e0202

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGAttributePropertySelectorConverterTest.cpp, строка 41 · function

```
END_DEFINE_SPEC::__anond585624e0102::__anond585624e0202()
```

Лямбда AST · строки 41–80

```
40 Захват лямбды — [this]
42 Объявляет — const TArray<FString> Cases = { TEXT("$Density"), TEXT("MyAttr"), TEXT("MyAttr.X.Y"), TEXT("@Elements.MyAttr"), };
49 Объявляет — FStructProperty* SelectorProp = SelectorTestHelpers::GetSelectorProperty();
50 Если (!TestNotNull(TEXT("Selector property reflected"), SelectorProp))
52   Завершает вызов без значения
55 Перебор — for (const FString& Input : Cases)
57   Объявляет — FPCGAttributeSelectorTestHolder Source;
58   Вызывает Source.Selector.Update(FStringView(Input))
59   Объявляет — const FString SourceCanonical = Source.Selector.ToString();
61   Объявляет — const TSharedPtr<FJsonValue> Json = Converter.PropertyToJsonData( SelectorProp, SelectorProp->ContainerPtrToValuePtr<void>(&Source));
63   Если (!TestTrue(TEXT("PropertyToJsonData returned a value"), Json.IsValid()))
65     Переходит к следующей итерации — continue;
68   Объявляет — FString JsonString;
69   Вызывает TestTrue(TEXT("JSON value is a string"), Json->TryGetString(JsonString))
70   Вызывает TestEqual(*FString::Printf(TEXT("Serialized form for '%s'"), *Input), JsonString, SourceCanonical)
73   Объявляет — FPCGAttributeSelectorTestHolder Sink;
74   Объявляет — const bool bParsed = Converter.JsonDataToProperty( Json, SelectorProp, SelectorProp->ContainerPtrToValuePtr<void>(&Sink), nullptr);
76   Вызывает TestTrue(*FString::Printf(TEXT("JsonDataToProperty parsed '%s'"), *Input), bParsed)
77   Вызывает TestEqual(*FString::Printf(TEXT("Round-tripped '%s'"), *Input), Sink.Selector.ToString(), SourceCanonical)
```

<a id="sym-334833"></a>

## END_DEFINE_SPEC::__anond585624e0302

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGAttributePropertySelectorConverterTest.cpp, строка 84 · function

```
END_DEFINE_SPEC::__anond585624e0302()
```

Лямбда AST · строки 84–121

```
83 Захват лямбды — [this]
85 Вызывает It(TEXT("emits a string schema with DSL examples"), [this]() { FStructProperty* SelectorProp = SelectorTestHelpers::GetSelectorProperty(); if (!TestNotNull(TEXT("Selector property reflected"), SelectorProp)) { return; } const TSharedPtr<FJsonObject> Schema = Converter.PropertyToJsonSchema(SelectorProp); if (!TestTrue(TEXT("Schema returned"), Schema.IsValid())) { return; } TestEqual(TEXT("Schema type"), Schema->GetStringField(TEXT("type")), TEXT("string")); FString Description; TestTrue(TEXT("Schema has a description"), Schema->TryGetStringField(TEXT("description"), Description)); TestTrue(TEXT("Description hints at '$' qualifier"), Description.Contains(TEXT("$"))); TestTrue(TEXT("Description hints at '@' qualifier"), Description.Contains(TEXT("@"))); })
108 Вызывает It(TEXT("matches selector struct properties and ignores plain strings"), [this]() { FStructProperty* SelectorProp = SelectorTestHelpers::GetSelectorProperty(); FProperty* StringProp = SelectorTestHelpers::GetPlainStringProperty(); if (!TestNotNull(TEXT("Selector property reflected"), SelectorProp) || !TestNotNull(TEXT("String property reflected"), StringProp)) { return; } TestTrue(TEXT("CanConvertProperty(selector)"), Converter.CanConvertProperty(SelectorProp)); TestFalse(TEXT("CanConvertProperty(FString)"), Converter.CanConvertProperty(StringProp)); })
```

<a id="sym-334834"></a>

## END_DEFINE_SPEC::__anond585624e0302::__anond585624e0402

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGAttributePropertySelectorConverterTest.cpp, строка 86 · function

```
END_DEFINE_SPEC::__anond585624e0302::__anond585624e0402()
```

Лямбда AST · строки 86–106

```
85 Захват лямбды — [this]
87 Объявляет — FStructProperty* SelectorProp = SelectorTestHelpers::GetSelectorProperty();
88 Если (!TestNotNull(TEXT("Selector property reflected"), SelectorProp))
90   Завершает вызов без значения
93 Объявляет — const TSharedPtr<FJsonObject> Schema = Converter.PropertyToJsonSchema(SelectorProp);
94 Если (!TestTrue(TEXT("Schema returned"), Schema.IsValid()))
96   Завершает вызов без значения
99 Вызывает TestEqual(TEXT("Schema type"), Schema->GetStringField(TEXT("type")), TEXT("string"))
101 Объявляет — FString Description;
102 Вызывает TestTrue(TEXT("Schema has a description"), Schema->TryGetStringField(TEXT("description"), Description))
104 Вызывает TestTrue(TEXT("Description hints at '$' qualifier"), Description.Contains(TEXT("$")))
105 Вызывает TestTrue(TEXT("Description hints at '@' qualifier"), Description.Contains(TEXT("@")))
```

<a id="sym-334835"></a>

## END_DEFINE_SPEC::__anond585624e0302::__anond585624e0502

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGAttributePropertySelectorConverterTest.cpp, строка 109 · function

```
END_DEFINE_SPEC::__anond585624e0302::__anond585624e0502()
```

Лямбда AST · строки 109–120

```
108 Захват лямбды — [this]
110 Объявляет — FStructProperty* SelectorProp = SelectorTestHelpers::GetSelectorProperty();
111 Объявляет — FProperty* StringProp = SelectorTestHelpers::GetPlainStringProperty();
112 Если (!TestNotNull(TEXT("Selector property reflected"), SelectorProp) || !TestNotNull(TEXT("String property reflected"), StringProp))
115   Завершает вызов без значения
118 Вызывает TestTrue(TEXT("CanConvertProperty(selector)"), Converter.CanConvertProperty(SelectorProp))
119 Вызывает TestFalse(TEXT("CanConvertProperty(FString)"), Converter.CanConvertProperty(StringProp))
```

<a id="sym-334836"></a>

## END_DEFINE_SPEC::__anond585624e0602

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGAttributePropertySelectorConverterTest.cpp, строка 124 · function

```
END_DEFINE_SPEC::__anond585624e0602()
```

Лямбда AST · строки 124–148

```
123 Захват лямбды — [this]
125 Вызывает It(TEXT("returns false on non-string JSON values"), [this]() { FStructProperty* SelectorProp = SelectorTestHelpers::GetSelectorProperty(); if (!TestNotNull(TEXT("Selector property reflected"), SelectorProp)) { return; } struct FCase { const TCHAR* Label; TSharedPtr<FJsonValue> Value; }; const TArray<FCase> Cases = { { TEXT("null"), TSharedPtr<FJsonValue>() }, { TEXT("object"), MakeShared<FJsonValueObject>(MakeShared<FJsonObject>()) }, { TEXT("array"), MakeShared<FJsonValueArray>(TArray<TSharedPtr<FJsonValue>>()) }, }; for (const FCase& Case : Cases) { FPCGAttributeSelectorTestHolder Sink; const bool bParsed = Converter.JsonDataToProperty( Case.Value, SelectorProp, SelectorProp->ContainerPtrToValuePtr<void>(&Sink), nullptr); TestFalse(*FString::Printf(TEXT("Rejects %s value"), Case.Label), bParsed); } })
```

<a id="sym-334837"></a>

## END_DEFINE_SPEC::__anond585624e0602::__anond585624e0702

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGAttributePropertySelectorConverterTest.cpp, строка 126 · function

```
END_DEFINE_SPEC::__anond585624e0602::__anond585624e0702()
```

Лямбда AST · строки 126–147

```
125 Захват лямбды — [this]
127 Объявляет — FStructProperty* SelectorProp = SelectorTestHelpers::GetSelectorProperty();
128 Если (!TestNotNull(TEXT("Selector property reflected"), SelectorProp))
130   Завершает вызов без значения
133 Операция — struct FCase { const TCHAR* Label; TSharedPtr<FJsonValue> Value; }
134 Объявляет — const TArray<FCase> Cases = { { TEXT("null"), TSharedPtr<FJsonValue>() }, { TEXT("object"), MakeShared<FJsonValueObject>(MakeShared<FJsonObject>()) }, { TEXT("array"), MakeShared<FJsonValueArray>(TArray<TSharedPtr<FJsonValue>>()) }, };
140 Перебор — for (const FCase& Case : Cases)
142   Объявляет — FPCGAttributeSelectorTestHolder Sink;
143   Объявляет — const bool bParsed = Converter.JsonDataToProperty( Case.Value, SelectorProp, SelectorProp->ContainerPtrToValuePtr<void>(&Sink), nullptr);
145   Вызывает TestFalse(*FString::Printf(TEXT("Rejects %s value"), Case.Label), bParsed)
```

<a id="sym-334838"></a>

## PCG_TEST_EXCEPTION_HELPERS

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetCommentBoxTest.cpp, строка 15 · prototype

```
FPCGToolsetCommentBoxSpec,"AI.Toolsets.PCGToolset.CommentBox",PCGToolsetTest::Flags PCG_TEST_EXCEPTION_HELPERS()
```

[Одноимённые определения макроса](macros.md#macro-1639)

<a id="sym-334839"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetCommentBoxTest.cpp, строка 19 · function

```
END_DEFINE_SPEC(FPCGToolsetCommentBoxSpec)
```

Границы Ctags · строки 19–143

```
23 Вызывает BeforeEach([this]() { ExceptionHandler = MakeUnique<UE::ToolsetRegistry::FToolCallExceptionHandler>(); Graph.Reset(PCGToolsetTest::MakeTransientGraph()); UPCGSettings* IgnoredDefaults = nullptr; SeedNode.Reset(Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredDefaults)); })
31 Вызывает AfterEach([this]() { Graph.Reset(); SeedNode.Reset(); if (ExceptionHandler.IsValid()) { ExpectNoException(); } })
41 Вызывает Describe(TEXT("AddCommentBox"), [this]() { It(TEXT("returns a guid that exists on the graph"), [this]() { FString CommentId; ExceptionHandler->CaptureErrorsIn([&]() { CommentId = UPCGToolset::AddCommentBox(Graph.Get(), {SeedNode.Get()}, TEXT("first")); }); TestFalse(TEXT("AddCommentBox returned an id"), CommentId.IsEmpty()); const TArray<FPCGGraphCommentNodeData>& Comments = Graph->GetCommentNodes(); const bool bFound = Comments.ContainsByPredicate( [&](const FPCGGraphCommentNodeData& C) { return C.GUID.ToString() == CommentId; }); TestTrue(TEXT("Graph contains the new comment box"), bFound); }); })
59 Вызывает Describe(TEXT("UpdateCommentBox"), [this]() { It(TEXT("changes the comment text"), [this]() { FString CommentId; ExceptionHandler->CaptureErrorsIn([&]() { CommentId = UPCGToolset::AddCommentBox(Graph.Get(), {SeedNode.Get()}, TEXT("old")); }); if (!TestFalse(TEXT("AddCommentBox returned an id"), CommentId.IsEmpty())) { return; } bool bUpdated = false; ExceptionHandler->CaptureErrorsIn([&]() { bUpdated = UPCGToolset::UpdateCommentBox(Graph.Get(), CommentId, {}, TEXT("new")); }); TestTrue(TEXT("UpdateCommentBox succeeded"), bUpdated); const TArray<FPCGGraphCommentNodeData>& Comments = Graph->GetCommentNodes(); const FPCGGraphCommentNodeData* Found = Comments.FindByPredicate( [&](const FPCGGraphCommentNodeData& C) { return C.GUID.ToString() == CommentId; }); if (TestNotNull(TEXT("Comment still on graph"), Found)) { TestEqual(TEXT("Comment text"), Found->NodeComment, TEXT("new")); } }); It(TEXT("rejects a non-existent comment id"), [this]() { AddExpectedErrorPlain(TEXT("No Comment with the given id")); bool bUpdated = true; ExceptionHandler->CaptureErrorsIn([&]() { bUpdated = UPCGToolset::UpdateCommentBox(Graph.Get(), TEXT("00000000-0000-0000-0000-000000000000"), {}, TEXT("new")); }); TestFalse(TEXT("UpdateCommentBox rejects unknown id"), bUpdated); ExpectExceptionContains(TEXT("No Comment with the given id")); }); })
103 Вызывает Describe(TEXT("RemoveCommentBox"), [this]() { It(TEXT("removes a comment box from the graph"), [this]() { FString CommentId; ExceptionHandler->CaptureErrorsIn([&]() { CommentId = UPCGToolset::AddCommentBox(Graph.Get(), {SeedNode.Get()}, TEXT("doomed")); }); if (!TestFalse(TEXT("AddCommentBox returned an id"), CommentId.IsEmpty())) { return; } bool bRemoved = false; ExceptionHandler->CaptureErrorsIn([&]() { bRemoved = UPCGToolset::RemoveCommentBox(Graph.Get(), CommentId); }); TestTrue(TEXT("RemoveCommentBox succeeded"), bRemoved); const TArray<FPCGGraphCommentNodeData>& Comments = Graph->GetCommentNodes(); const bool bStillThere = Comments.ContainsByPredicate( [&](const FPCGGraphCommentNodeData& C) { return C.GUID.ToString() == CommentId; }); TestFalse(TEXT("Comment removed from graph"), bStillThere); }); It(TEXT("rejects a non-existent comment id"), [this]() { AddExpectedErrorPlain(TEXT("No Comment with the given id")); bool bRemoved = true; ExceptionHandler->CaptureErrorsIn([&]() { bRemoved = UPCGToolset::RemoveCommentBox(Graph.Get(), TEXT("00000000-0000-0000-0000-000000000000")); }); TestFalse(TEXT("RemoveCommentBox rejects unknown id"), bRemoved); ExpectExceptionContains(TEXT("No Comment with the given id")); }); })
```

<a id="sym-334840"></a>

## END_DEFINE_SPEC::__anond6b7be220102

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetCommentBoxTest.cpp, строка 24 · function

```
END_DEFINE_SPEC::__anond6b7be220102()
```

Лямбда AST · строки 24–29

```
23 Захват лямбды — [this]
25 Записывает в ExceptionHandler значение MakeUnique<UE::ToolsetRegistry::FToolCallExceptionHandler>()
26 Вызывает Graph.Reset(PCGToolsetTest::MakeTransientGraph())
27 Объявляет — UPCGSettings* IgnoredDefaults = nullptr;
28 Вызывает SeedNode.Reset(Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredDefaults))
```

<a id="sym-334841"></a>

## END_DEFINE_SPEC::__anond6b7be220202

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetCommentBoxTest.cpp, строка 32 · function

```
END_DEFINE_SPEC::__anond6b7be220202()
```

Лямбда AST · строки 32–39

```
31 Захват лямбды — [this]
33 Вызывает Graph.Reset()
34 Вызывает SeedNode.Reset()
35 Если (ExceptionHandler.IsValid())
37   Вызывает ExpectNoException()
```

<a id="sym-334842"></a>

## END_DEFINE_SPEC::__anond6b7be220302

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetCommentBoxTest.cpp, строка 42 · function

```
END_DEFINE_SPEC::__anond6b7be220302()
```

Лямбда AST · строки 42–57

```
41 Захват лямбды — [this]
43 Вызывает It(TEXT("returns a guid that exists on the graph"), [this]() { FString CommentId; ExceptionHandler->CaptureErrorsIn([&]() { CommentId = UPCGToolset::AddCommentBox(Graph.Get(), {SeedNode.Get()}, TEXT("first")); }); TestFalse(TEXT("AddCommentBox returned an id"), CommentId.IsEmpty()); const TArray<FPCGGraphCommentNodeData>& Comments = Graph->GetCommentNodes(); const bool bFound = Comments.ContainsByPredicate( [&](const FPCGGraphCommentNodeData& C) { return C.GUID.ToString() == CommentId; }); TestTrue(TEXT("Graph contains the new comment box"), bFound); })
```

<a id="sym-334843"></a>

## END_DEFINE_SPEC::__anond6b7be220302::__anond6b7be220402

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetCommentBoxTest.cpp, строка 44 · function

```
END_DEFINE_SPEC::__anond6b7be220302::__anond6b7be220402()
```

Лямбда AST · строки 44–56

```
43 Захват лямбды — [this]
45 Объявляет — FString CommentId;
46 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { CommentId = UPCGToolset::AddCommentBox(Graph.Get(), {SeedNode.Get()}, TEXT("first")); })
50 Вызывает TestFalse(TEXT("AddCommentBox returned an id"), CommentId.IsEmpty())
52 Объявляет — const TArray<FPCGGraphCommentNodeData>& Comments = Graph->GetCommentNodes();
53 Объявляет — const bool bFound = Comments.ContainsByPredicate( [&](const FPCGGraphCommentNodeData& C) { return C.GUID.ToString() == CommentId; });
55 Вызывает TestTrue(TEXT("Graph contains the new comment box"), bFound)
```

<a id="sym-334844"></a>

## END_DEFINE_SPEC::__anond6b7be220302::__anond6b7be220402::__anond6b7be220502

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetCommentBoxTest.cpp, строка 47 · function

```
END_DEFINE_SPEC::__anond6b7be220302::__anond6b7be220402::__anond6b7be220502()
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [&]
48 Записывает в CommentId значение UPCGToolset::AddCommentBox(Graph.Get(), {SeedNode.Get()}, TEXT("first"))
```

<a id="sym-334845"></a>

## END_DEFINE_SPEC::__anond6b7be220302::__anond6b7be220402::__anond6b7be220602

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetCommentBoxTest.cpp, строка 54 · function

```
END_DEFINE_SPEC::__anond6b7be220302::__anond6b7be220402::__anond6b7be220602(const FPCGGraphCommentNodeData& C)
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — [&]
54 Возвращает C.GUID.ToString() == CommentId
```

<a id="sym-334846"></a>

## END_DEFINE_SPEC::__anond6b7be220702

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetCommentBoxTest.cpp, строка 60 · function

```
END_DEFINE_SPEC::__anond6b7be220702()
```

Лямбда AST · строки 60–101

```
59 Захват лямбды — [this]
61 Вызывает It(TEXT("changes the comment text"), [this]() { FString CommentId; ExceptionHandler->CaptureErrorsIn([&]() { CommentId = UPCGToolset::AddCommentBox(Graph.Get(), {SeedNode.Get()}, TEXT("old")); }); if (!TestFalse(TEXT("AddCommentBox returned an id"), CommentId.IsEmpty())) { return; } bool bUpdated = false; ExceptionHandler->CaptureErrorsIn([&]() { bUpdated = UPCGToolset::UpdateCommentBox(Graph.Get(), CommentId, {}, TEXT("new")); }); TestTrue(TEXT("UpdateCommentBox succeeded"), bUpdated); const TArray<FPCGGraphCommentNodeData>& Comments = Graph->GetCommentNodes(); const FPCGGraphCommentNodeData* Found = Comments.FindByPredicate( [&](const FPCGGraphCommentNodeData& C) { return C.GUID.ToString() == CommentId; }); if (TestNotNull(TEXT("Comment still on graph"), Found)) { TestEqual(TEXT("Comment text"), Found->NodeComment, TEXT("new")); } })
89 Вызывает It(TEXT("rejects a non-existent comment id"), [this]() { AddExpectedErrorPlain(TEXT("No Comment with the given id")); bool bUpdated = true; ExceptionHandler->CaptureErrorsIn([&]() { bUpdated = UPCGToolset::UpdateCommentBox(Graph.Get(), TEXT("00000000-0000-0000-0000-000000000000"), {}, TEXT("new")); }); TestFalse(TEXT("UpdateCommentBox rejects unknown id"), bUpdated); ExpectExceptionContains(TEXT("No Comment with the given id")); })
```

<a id="sym-334847"></a>

## END_DEFINE_SPEC::__anond6b7be220702::__anond6b7be220802

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetCommentBoxTest.cpp, строка 62 · function

```
END_DEFINE_SPEC::__anond6b7be220702::__anond6b7be220802()
```

Лямбда AST · строки 62–87

```
61 Захват лямбды — [this]
63 Объявляет — FString CommentId;
64 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { CommentId = UPCGToolset::AddCommentBox(Graph.Get(), {SeedNode.Get()}, TEXT("old")); })
68 Если (!TestFalse(TEXT("AddCommentBox returned an id"), CommentId.IsEmpty()))
70   Завершает вызов без значения
73 Объявляет — bool bUpdated = false;
74 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { bUpdated = UPCGToolset::UpdateCommentBox(Graph.Get(), CommentId, {}, TEXT("new")); })
78 Вызывает TestTrue(TEXT("UpdateCommentBox succeeded"), bUpdated)
80 Объявляет — const TArray<FPCGGraphCommentNodeData>& Comments = Graph->GetCommentNodes();
81 Объявляет — const FPCGGraphCommentNodeData* Found = Comments.FindByPredicate( [&](const FPCGGraphCommentNodeData& C) { return C.GUID.ToString() == CommentId; });
83 Если (TestNotNull(TEXT("Comment still on graph"), Found))
85   Вызывает TestEqual(TEXT("Comment text"), Found->NodeComment, TEXT("new"))
```

<a id="sym-334848"></a>

## END_DEFINE_SPEC::__anond6b7be220702::__anond6b7be220802::__anond6b7be220902

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetCommentBoxTest.cpp, строка 65 · function

```
END_DEFINE_SPEC::__anond6b7be220702::__anond6b7be220802::__anond6b7be220902()
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — [&]
66 Записывает в CommentId значение UPCGToolset::AddCommentBox(Graph.Get(), {SeedNode.Get()}, TEXT("old"))
```

<a id="sym-334849"></a>

## END_DEFINE_SPEC::__anond6b7be220702::__anond6b7be220802::__anond6b7be220a02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetCommentBoxTest.cpp, строка 75 · function

```
END_DEFINE_SPEC::__anond6b7be220702::__anond6b7be220802::__anond6b7be220a02()
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [&]
76 Записывает в bUpdated значение UPCGToolset::UpdateCommentBox(Graph.Get(), CommentId, {}, TEXT("new"))
```

<a id="sym-334850"></a>

## END_DEFINE_SPEC::__anond6b7be220702::__anond6b7be220802::__anond6b7be220b02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetCommentBoxTest.cpp, строка 82 · function

```
END_DEFINE_SPEC::__anond6b7be220702::__anond6b7be220802::__anond6b7be220b02(const FPCGGraphCommentNodeData& C)
```

Лямбда AST · строки 82–82

```
82 Захват лямбды — [&]
82 Возвращает C.GUID.ToString() == CommentId
```

<a id="sym-334851"></a>

## END_DEFINE_SPEC::__anond6b7be220702::__anond6b7be220c02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetCommentBoxTest.cpp, строка 90 · function

```
END_DEFINE_SPEC::__anond6b7be220702::__anond6b7be220c02()
```

Лямбда AST · строки 90–100

```
89 Захват лямбды — [this]
91 Вызывает AddExpectedErrorPlain(TEXT("No Comment with the given id"))
92 Объявляет — bool bUpdated = true;
93 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { bUpdated = UPCGToolset::UpdateCommentBox(Graph.Get(), TEXT("00000000-0000-0000-0000-000000000000"), {}, TEXT("new")); })
98 Вызывает TestFalse(TEXT("UpdateCommentBox rejects unknown id"), bUpdated)
99 Вызывает ExpectExceptionContains(TEXT("No Comment with the given id"))
```

<a id="sym-334852"></a>

## END_DEFINE_SPEC::__anond6b7be220702::__anond6b7be220c02::__anond6b7be220d02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetCommentBoxTest.cpp, строка 94 · function

```
END_DEFINE_SPEC::__anond6b7be220702::__anond6b7be220c02::__anond6b7be220d02()
```

Лямбда AST · строки 94–97

```
93 Захват лямбды — [&]
95 Записывает в bUpdated значение UPCGToolset::UpdateCommentBox(Graph.Get(), TEXT("00000000-0000-0000-0000-000000000000"), {}, TEXT("new"))
```

<a id="sym-334853"></a>

## END_DEFINE_SPEC::__anond6b7be220e02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetCommentBoxTest.cpp, строка 104 · function

```
END_DEFINE_SPEC::__anond6b7be220e02()
```

Лямбда AST · строки 104–142

```
103 Захват лямбды — [this]
105 Вызывает It(TEXT("removes a comment box from the graph"), [this]() { FString CommentId; ExceptionHandler->CaptureErrorsIn([&]() { CommentId = UPCGToolset::AddCommentBox(Graph.Get(), {SeedNode.Get()}, TEXT("doomed")); }); if (!TestFalse(TEXT("AddCommentBox returned an id"), CommentId.IsEmpty())) { return; } bool bRemoved = false; ExceptionHandler->CaptureErrorsIn([&]() { bRemoved = UPCGToolset::RemoveCommentBox(Graph.Get(), CommentId); }); TestTrue(TEXT("RemoveCommentBox succeeded"), bRemoved); const TArray<FPCGGraphCommentNodeData>& Comments = Graph->GetCommentNodes(); const bool bStillThere = Comments.ContainsByPredicate( [&](const FPCGGraphCommentNodeData& C) { return C.GUID.ToString() == CommentId; }); TestFalse(TEXT("Comment removed from graph"), bStillThere); })
130 Вызывает It(TEXT("rejects a non-existent comment id"), [this]() { AddExpectedErrorPlain(TEXT("No Comment with the given id")); bool bRemoved = true; ExceptionHandler->CaptureErrorsIn([&]() { bRemoved = UPCGToolset::RemoveCommentBox(Graph.Get(), TEXT("00000000-0000-0000-0000-000000000000")); }); TestFalse(TEXT("RemoveCommentBox rejects unknown id"), bRemoved); ExpectExceptionContains(TEXT("No Comment with the given id")); })
```

<a id="sym-334854"></a>

## END_DEFINE_SPEC::__anond6b7be220e02::__anond6b7be220f02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetCommentBoxTest.cpp, строка 106 · function

```
END_DEFINE_SPEC::__anond6b7be220e02::__anond6b7be220f02()
```

Лямбда AST · строки 106–128

```
105 Захват лямбды — [this]
107 Объявляет — FString CommentId;
108 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { CommentId = UPCGToolset::AddCommentBox(Graph.Get(), {SeedNode.Get()}, TEXT("doomed")); })
112 Если (!TestFalse(TEXT("AddCommentBox returned an id"), CommentId.IsEmpty()))
114   Завершает вызов без значения
117 Объявляет — bool bRemoved = false;
118 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { bRemoved = UPCGToolset::RemoveCommentBox(Graph.Get(), CommentId); })
122 Вызывает TestTrue(TEXT("RemoveCommentBox succeeded"), bRemoved)
124 Объявляет — const TArray<FPCGGraphCommentNodeData>& Comments = Graph->GetCommentNodes();
125 Объявляет — const bool bStillThere = Comments.ContainsByPredicate( [&](const FPCGGraphCommentNodeData& C) { return C.GUID.ToString() == CommentId; });
127 Вызывает TestFalse(TEXT("Comment removed from graph"), bStillThere)
```

<a id="sym-334855"></a>

## END_DEFINE_SPEC::__anond6b7be220e02::__anond6b7be220f02::__anond6b7be221002

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetCommentBoxTest.cpp, строка 109 · function

```
END_DEFINE_SPEC::__anond6b7be220e02::__anond6b7be220f02::__anond6b7be221002()
```

Лямбда AST · строки 109–111

```
108 Захват лямбды — [&]
110 Записывает в CommentId значение UPCGToolset::AddCommentBox(Graph.Get(), {SeedNode.Get()}, TEXT("doomed"))
```

<a id="sym-334856"></a>

## END_DEFINE_SPEC::__anond6b7be220e02::__anond6b7be220f02::__anond6b7be221102

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetCommentBoxTest.cpp, строка 119 · function

```
END_DEFINE_SPEC::__anond6b7be220e02::__anond6b7be220f02::__anond6b7be221102()
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [&]
120 Записывает в bRemoved значение UPCGToolset::RemoveCommentBox(Graph.Get(), CommentId)
```

<a id="sym-334857"></a>

## END_DEFINE_SPEC::__anond6b7be220e02::__anond6b7be220f02::__anond6b7be221202

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetCommentBoxTest.cpp, строка 126 · function

```
END_DEFINE_SPEC::__anond6b7be220e02::__anond6b7be220f02::__anond6b7be221202(const FPCGGraphCommentNodeData& C)
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — [&]
126 Возвращает C.GUID.ToString() == CommentId
```

<a id="sym-334858"></a>

## END_DEFINE_SPEC::__anond6b7be220e02::__anond6b7be221302

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetCommentBoxTest.cpp, строка 131 · function

```
END_DEFINE_SPEC::__anond6b7be220e02::__anond6b7be221302()
```

Лямбда AST · строки 131–141

```
130 Захват лямбды — [this]
132 Вызывает AddExpectedErrorPlain(TEXT("No Comment with the given id"))
133 Объявляет — bool bRemoved = true;
134 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { bRemoved = UPCGToolset::RemoveCommentBox(Graph.Get(), TEXT("00000000-0000-0000-0000-000000000000")); })
139 Вызывает TestFalse(TEXT("RemoveCommentBox rejects unknown id"), bRemoved)
140 Вызывает ExpectExceptionContains(TEXT("No Comment with the given id"))
```

<a id="sym-334859"></a>

## END_DEFINE_SPEC::__anond6b7be220e02::__anond6b7be221302::__anond6b7be221402

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetCommentBoxTest.cpp, строка 135 · function

```
END_DEFINE_SPEC::__anond6b7be220e02::__anond6b7be221302::__anond6b7be221402()
```

Лямбда AST · строки 135–138

```
134 Захват лямбды — [&]
136 Записывает в bRemoved значение UPCGToolset::RemoveCommentBox(Graph.Get(), TEXT("00000000-0000-0000-0000-000000000000"))
```

<a id="sym-334860"></a>

## ExecutionTestHelpers::WaitForAsyncResult

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetExecutionTest.cpp, строка 26 · function

```
bool ExecutionTestHelpers::WaitForAsyncResult(UToolCallAsyncResult * Result,UWorld * World,double TimeoutSec=30.0)
```

AST · строки 26–47

```
28 Если (!Result)
30   Возвращает false
32 Объявляет — const double StartTime = FPlatformTime::Seconds();
33 Объявляет — constexpr float DeltaTime = 1.0f / 30.0f;
34 Цикл с условием — while (!Result->bIsComplete)
36   Вызывает FTSTicker::GetCoreTicker().Tick(DeltaTime)
37   Если (World)
39     Вызывает World->Tick(LEVELTICK_All, DeltaTime)
41   Если (FPlatformTime::Seconds() - StartTime > TimeoutSec)
43     Возвращает false
46 Возвращает true
```

<a id="sym-334861"></a>

## ExecutionTestHelpers::CountElementKeys

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetExecutionTest.cpp, строка 52 · function

```
int32 ExecutionTestHelpers::CountElementKeys(const FString & Json)
```

AST · строки 52–64

```
54 Объявляет — int32 Count = 0;
55 Объявляет — int32 SearchIdx = 0;
56 Объявляет — const FString Marker = TEXT("\"element_");
57 Цикл с условием — while ((SearchIdx = Json.Find(Marker, ESearchCase::CaseSensitive, ESearchDir::FromStart, SearchIdx)) != INDEX_NONE)
60   Операция — ++Count
61   Обновляет SearchIdx операцией += с Marker.Len()
63 Возвращает Count
```

<a id="sym-334862"></a>

## PCG_TEST_EXCEPTION_HELPERS

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetExecutionTest.cpp, строка 69 · prototype

```
FPCGToolsetExecutionSpec,"AI.Toolsets.PCGToolset.Execution",PCGToolsetTest::Flags PCG_TEST_EXCEPTION_HELPERS()
```

[Одноимённые определения макроса](macros.md#macro-1639)

<a id="sym-334863"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetExecutionTest.cpp, строка 76 · function

```
END_DEFINE_SPEC(FPCGToolsetExecutionSpec)
```

Границы Ctags · строки 76–301

```
80 Вызывает BeforeEach([this]() { ExceptionHandler = MakeUnique<UE::ToolsetRegistry::FToolCallExceptionHandler>(); World.Reset(GEditor ? GEditor->GetEditorWorldContext(/*bEnsureIsGWorld=*/true).World() : nullptr); if (!World) { return; } // Destroy() is async, so leftovers from prior runs can still be in the world here. for (TActorIterator<APCGVolume> It(World.Get()); It; ++It) { It->Destroy(); } Graph.Reset(NewObject<UPCGGraph>(GetTransientPackage())); /* CreatePointsGrid -> AttributeNoise -> Output. Extents are half-widths * (PointCount = 2*GridExtents/CellSize per axis), so this yields 2x2x1 = 4 points. * AttributeNoise preserves point count, so we can pin that invariant downstream. */ UPCGSettings* GridSettingsObj = nullptr; GridNode.Reset(Graph->AddNodeOfType(UPCGCreatePointsGridSettings::StaticClass(), GridSettingsObj)); if (UPCGCreatePointsGridSettings* GridSettings = Cast<UPCGCreatePointsGridSettings>(GridSettingsObj)) { GridSettings->GridExtents = FVector(100.0, 100.0, 50.0); GridSettings->CellSize = FVector(100.0, 100.0, 100.0); GridSettings->bCullPointsOutsideVolume = false; } UPCGSettings* NoiseSettingsObj = nullptr; NoiseNode.Reset(Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), NoiseSettingsObj)); Graph->AddLabeledEdge(GridNode.Get(), PCGPinConstants::DefaultOutputLabel, NoiseNode.Get(), PCGPinConstants::DefaultInputLabel); /* OutputNode mirrors the graph's external interface — its input pin uses * DefaultOutputLabel, not DefaultInputLabel. */ Graph->AddLabeledEdge(NoiseNode.Get(), PCGPinConstants::DefaultOutputLabel, Graph->GetOutputNode(), PCGPinConstants::DefaultOutputLabel); Volume.Reset(World->SpawnActor<APCGVolume>()); if (Volume && Volume->PCGComponent) { Volume->PCGComponent->SetGraphLocal(Graph.Get()); } })
128 Вызывает AfterEach([this]() { if (Volume) { Volume->Destroy(); Volume.Reset(); } GridNode.Reset(); NoiseNode.Reset(); Graph.Reset(); World.Reset(); if (ExceptionHandler.IsValid()) { ExpectNoException(); } })
145 Вызывает Describe(TEXT("ExecuteGraphInstance"), [this]() { It(TEXT("runs the volume's graph to completion"), [this]() { if (!TestNotNull(TEXT("World"), World.Get()) || !TestNotNull(TEXT("Volume"), Volume.Get())) { return; } UPCGExecuteGraphInstanceAsyncResult* Result = nullptr; ExceptionHandler->CaptureErrorsIn([&]() { Result = UPCGToolset::ExecuteGraphInstance(Volume.Get()); }); if (!TestNotNull(TEXT("AsyncResult"), Result) || !Result) { return; } TestTrue(TEXT("Async completed within timeout"), ExecutionTestHelpers::WaitForAsyncResult(Result, World.Get())); TestTrue(TEXT("Result marked complete"), Result->bIsComplete); TestEqual(TEXT("Result error empty"), Result->Error, FString()); }); It(TEXT("populates Value with captured node-level warnings"), [this]() { if (!TestNotNull(TEXT("World"), World.Get()) || !TestNotNull(TEXT("Volume"), Volume.Get()) || !TestNotNull(TEXT("GridNode"), GridNode.Get())) { return; } /* Force the "CellSize must not be less than 0" branch — logs a Warning and returns * success, so the captured message lands in Result->Value. */ if (UPCGCreatePointsGridSettings* GridSettings = Cast<UPCGCreatePointsGridSettings>(GridNode->GetSettings())) { GridSettings->CellSize = FVector(-1.0, -1.0, -1.0); } /* We expect a LogPCG warning from CreatePointsGrid, and AddExpectedError alone won't
			 * suppress it cleanly: UE_LOG(Warning) routes through GWarn (the automation message
			 * filter), which downgrades matching messages to Verbose before forwarding them to
			 * GLog — and PCG's capture device drops anything above Warning, leaving Result->Value * empty. So we detach GWarn for the PCG execution so the warning reaches GLog at * original verbosity (capture works) while the test-event suppression at AddEvent * still consults AddExpectedError and keeps the runner output clean. */ FFeedbackContext* SavedGWarn = GWarn; GWarn = nullptr; UPCGExecuteGraphInstanceAsyncResult* Result = UPCGToolset::ExecuteGraphInstance(Volume.Get()); const bool bCompleted = (Result != nullptr) && ExecutionTestHelpers::WaitForAsyncResult(Result, World.Get()); GWarn = SavedGWarn; if (!TestNotNull(TEXT("AsyncResult"), Result) || !Result) { return; } if (!TestTrue(TEXT("Async completed"), bCompleted)) { return; } TestEqual(TEXT("Result error empty (warnings, not failure)"), Result->Error, FString()); TestTrue(TEXT("At least one node-level message captured"), Result->Value.Num() > 0); const bool bHasWarning = Result->Value.ContainsByPredicate( [](const FPCGNodeExecutionMessage& Msg) { return Msg.Severity == TEXT("Warning"); }); TestTrue(TEXT("Captured at least one Warning entry"), bHasWarning); }); It(TEXT("returns a failed AsyncResult when called with a null volume"), [this]() { // BeforeEach's spawned volume is unused here — we deliberately probe the null path. UPCGExecuteGraphInstanceAsyncResult* Result = nullptr; ExceptionHandler->CaptureErrorsIn([&]() { Result = UPCGToolset::ExecuteGraphInstance(nullptr); }); if (!TestNotNull(TEXT("AsyncResult"), Result) || !Result) { return; } /* SetError runs synchronously on the game thread, so completion + Error are populated * before ExecuteGraphInstance returns. No wait needed. */ TestTrue(TEXT("Result marked complete"), Result->bIsComplete); TestFalse(TEXT("Result error populated"), Result->Error.IsEmpty()); TestTrue(TEXT("Error message mentions PCGVolume"), Result->Error.Contains(TEXT("PCGVolume"))); }); })
241 Вызывает Describe(TEXT("GetNodeDataView"), [this]() { It(TEXT("reflects the upstream point count after execution"), [this]() { if (!TestNotNull(TEXT("World"), World.Get()) || !TestNotNull(TEXT("Volume"), Volume.Get()) || !TestNotNull(TEXT("NoiseNode"), NoiseNode.Get())) { return; } /* GetNodeDataView auto-enables inspection on its first call, so an execute-before- * inspection run captures no per-node data. Enable up-front, then a single * execute-then-query is enough. */ Volume->PCGComponent->GetExecutionState().GetInspection().EnableInspection(); UPCGExecuteGraphInstanceAsyncResult* Result = UPCGToolset::ExecuteGraphInstance(Volume.Get()); if (!TestNotNull(TEXT("AsyncResult"), Result)) { return; } if (!TestTrue(TEXT("Async completed"), ExecutionTestHelpers::WaitForAsyncResult(Result, World.Get()))) { return; } FString DataView; ExceptionHandler->CaptureErrorsIn([&]() { DataView = UPCGToolset::GetNodeDataView(Volume.Get(), NoiseNode.Get(), TEXT("Out"), /*AttributeName=*/TEXT(""), /*StartIndex=*/0, /*EndIndex=*/-1); }); TestFalse(TEXT("DataView non-empty"), DataView.IsEmpty()); TestEqual(TEXT("DataView contains exactly 4 element entries"), ExecutionTestHelpers::CountElementKeys(DataView), 4); }); It(TEXT("errors when no execution data is available"), [this]() { if (!TestNotNull(TEXT("Volume"), Volume.Get()) || !TestNotNull(TEXT("NoiseNode"), NoiseNode.Get())) { return; } AddExpectedErrorPlain(TEXT("No execution data")); /* No execution before this call. Pin the error path so a future refactor that * silently swallows it is caught. */ FString DataView; ExceptionHandler->CaptureErrorsIn([&]() { DataView = UPCGToolset::GetNodeDataView(Volume.Get(), NoiseNode.Get(), TEXT("Out")); }); TestTrue(TEXT("DataView empty on error"), DataView.IsEmpty()); ExpectExceptionContains(TEXT("No execution data")); }); })
```

<a id="sym-334864"></a>

## END_DEFINE_SPEC::__anonc5cb357a0102

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetExecutionTest.cpp, строка 81 · function

```
END_DEFINE_SPEC::__anonc5cb357a0102()
```

Лямбда AST · строки 81–126

```
80 Захват лямбды — [this]
82 Записывает в ExceptionHandler значение MakeUnique<UE::ToolsetRegistry::FToolCallExceptionHandler>()
83 Вызывает World.Reset(GEditor ? GEditor->GetEditorWorldContext(/*bEnsureIsGWorld=*/true).World() : nullptr)
84 Если (!World)
86   Завершает вызов без значения
90 Цикл — for (TActorIterator<APCGVolume> It(World.Get()); It; ++It)
92   Вызывает It->Destroy()
95 Вызывает Graph.Reset(NewObject<UPCGGraph>(GetTransientPackage()))
101 Объявляет — UPCGSettings* GridSettingsObj = nullptr;
102 Вызывает GridNode.Reset(Graph->AddNodeOfType(UPCGCreatePointsGridSettings::StaticClass(), GridSettingsObj))
103 Если (UPCGCreatePointsGridSettings* GridSettings = Cast<UPCGCreatePointsGridSettings>(GridSettingsObj))
105   Записывает в GridSettings->GridExtents значение FVector(100.0, 100.0, 50.0)
106   Записывает в GridSettings->CellSize значение FVector(100.0, 100.0, 100.0)
107   Записывает в GridSettings->bCullPointsOutsideVolume значение false
110 Объявляет — UPCGSettings* NoiseSettingsObj = nullptr;
111 Вызывает NoiseNode.Reset(Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), NoiseSettingsObj))
113 Вызывает Graph->AddLabeledEdge(GridNode.Get(), PCGPinConstants::DefaultOutputLabel, NoiseNode.Get(), PCGPinConstants::DefaultInputLabel)
118 Вызывает Graph->AddLabeledEdge(NoiseNode.Get(), PCGPinConstants::DefaultOutputLabel, Graph->GetOutputNode(), PCGPinConstants::DefaultOutputLabel)
121 Вызывает Volume.Reset(World->SpawnActor<APCGVolume>())
122 Если (Volume && Volume->PCGComponent)
124   Вызывает Volume->PCGComponent->SetGraphLocal(Graph.Get())
```

<a id="sym-334865"></a>

## END_DEFINE_SPEC::__anonc5cb357a0202

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetExecutionTest.cpp, строка 129 · function

```
END_DEFINE_SPEC::__anonc5cb357a0202()
```

Лямбда AST · строки 129–143

```
128 Захват лямбды — [this]
130 Если (Volume)
132   Вызывает Volume->Destroy()
133   Вызывает Volume.Reset()
135 Вызывает GridNode.Reset()
136 Вызывает NoiseNode.Reset()
137 Вызывает Graph.Reset()
138 Вызывает World.Reset()
139 Если (ExceptionHandler.IsValid())
141   Вызывает ExpectNoException()
```

<a id="sym-334866"></a>

## END_DEFINE_SPEC::__anonc5cb357a0302

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetExecutionTest.cpp, строка 146 · function

```
END_DEFINE_SPEC::__anonc5cb357a0302()
```

Лямбда AST · строки 146–239

```
145 Захват лямбды — [this]
147 Вызывает It(TEXT("runs the volume's graph to completion"), [this]() { if (!TestNotNull(TEXT("World"), World.Get()) || !TestNotNull(TEXT("Volume"), Volume.Get())) { return; } UPCGExecuteGraphInstanceAsyncResult* Result = nullptr; ExceptionHandler->CaptureErrorsIn([&]() { Result = UPCGToolset::ExecuteGraphInstance(Volume.Get()); }); if (!TestNotNull(TEXT("AsyncResult"), Result) || !Result) { return; } TestTrue(TEXT("Async completed within timeout"), ExecutionTestHelpers::WaitForAsyncResult(Result, World.Get())); TestTrue(TEXT("Result marked complete"), Result->bIsComplete); TestEqual(TEXT("Result error empty"), Result->Error, FString()); })
169 Вызывает It(TEXT("populates Value with captured node-level warnings"), [this]() { if (!TestNotNull(TEXT("World"), World.Get()) || !TestNotNull(TEXT("Volume"), Volume.Get()) || !TestNotNull(TEXT("GridNode"), GridNode.Get())) { return; } /* Force the "CellSize must not be less than 0" branch — logs a Warning and returns * success, so the captured message lands in Result->Value. */ if (UPCGCreatePointsGridSettings* GridSettings = Cast<UPCGCreatePointsGridSettings>(GridNode->GetSettings())) { GridSettings->CellSize = FVector(-1.0, -1.0, -1.0); } /* We expect a LogPCG warning from CreatePointsGrid, and AddExpectedError alone won't
			 * suppress it cleanly: UE_LOG(Warning) routes through GWarn (the automation message
			 * filter), which downgrades matching messages to Verbose before forwarding them to
			 * GLog — and PCG's capture device drops anything above Warning, leaving Result->Value * empty. So we detach GWarn for the PCG execution so the warning reaches GLog at * original verbosity (capture works) while the test-event suppression at AddEvent * still consults AddExpectedError and keeps the runner output clean. */ FFeedbackContext* SavedGWarn = GWarn; GWarn = nullptr; UPCGExecuteGraphInstanceAsyncResult* Result = UPCGToolset::ExecuteGraphInstance(Volume.Get()); const bool bCompleted = (Result != nullptr) && ExecutionTestHelpers::WaitForAsyncResult(Result, World.Get()); GWarn = SavedGWarn; if (!TestNotNull(TEXT("AsyncResult"), Result) || !Result) { return; } if (!TestTrue(TEXT("Async completed"), bCompleted)) { return; } TestEqual(TEXT("Result error empty (warnings, not failure)"), Result->Error, FString()); TestTrue(TEXT("At least one node-level message captured"), Result->Value.Num() > 0); const bool bHasWarning = Result->Value.ContainsByPredicate( [](const FPCGNodeExecutionMessage& Msg) { return Msg.Severity == TEXT("Warning"); }); TestTrue(TEXT("Captured at least one Warning entry"), bHasWarning); })
218 Вызывает It(TEXT("returns a failed AsyncResult when called with a null volume"), [this]() { // BeforeEach's spawned volume is unused here — we deliberately probe the null path. UPCGExecuteGraphInstanceAsyncResult* Result = nullptr; ExceptionHandler->CaptureErrorsIn([&]() { Result = UPCGToolset::ExecuteGraphInstance(nullptr); }); if (!TestNotNull(TEXT("AsyncResult"), Result) || !Result) { return; } /* SetError runs synchronously on the game thread, so completion + Error are populated * before ExecuteGraphInstance returns. No wait needed. */ TestTrue(TEXT("Result marked complete"), Result->bIsComplete); TestFalse(TEXT("Result error populated"), Result->Error.IsEmpty()); TestTrue(TEXT("Error message mentions PCGVolume"), Result->Error.Contains(TEXT("PCGVolume"))); })
```

<a id="sym-334867"></a>

## END_DEFINE_SPEC::__anonc5cb357a0302::__anonc5cb357a0402

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetExecutionTest.cpp, строка 148 · function

```
END_DEFINE_SPEC::__anonc5cb357a0302::__anonc5cb357a0402()
```

Лямбда AST · строки 148–167

```
147 Захват лямбды — [this]
149 Если (!TestNotNull(TEXT("World"), World.Get()) || !TestNotNull(TEXT("Volume"), Volume.Get()))
151   Завершает вызов без значения
154 Объявляет — UPCGExecuteGraphInstanceAsyncResult* Result = nullptr;
155 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { Result = UPCGToolset::ExecuteGraphInstance(Volume.Get()); })
159 Если (!TestNotNull(TEXT("AsyncResult"), Result) || !Result)
161   Завершает вызов без значения
164 Вызывает TestTrue(TEXT("Async completed within timeout"), ExecutionTestHelpers::WaitForAsyncResult(Result, World.Get()))
165 Вызывает TestTrue(TEXT("Result marked complete"), Result->bIsComplete)
166 Вызывает TestEqual(TEXT("Result error empty"), Result->Error, FString())
```

<a id="sym-334868"></a>

## END_DEFINE_SPEC::__anonc5cb357a0302::__anonc5cb357a0402::__anonc5cb357a0502

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetExecutionTest.cpp, строка 156 · function

```
END_DEFINE_SPEC::__anonc5cb357a0302::__anonc5cb357a0402::__anonc5cb357a0502()
```

Лямбда AST · строки 156–158

```
155 Захват лямбды — [&]
157 Записывает в Result значение UPCGToolset::ExecuteGraphInstance(Volume.Get())
```

<a id="sym-334869"></a>

## END_DEFINE_SPEC::__anonc5cb357a0302::__anonc5cb357a0602

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetExecutionTest.cpp, строка 170 · function

```
END_DEFINE_SPEC::__anonc5cb357a0302::__anonc5cb357a0602()
```

Лямбда AST · строки 170–216

```
169 Захват лямбды — [this]
171 Если (!TestNotNull(TEXT("World"), World.Get()) || !TestNotNull(TEXT("Volume"), Volume.Get()) || !TestNotNull(TEXT("GridNode"), GridNode.Get()))
175   Завершает вызов без значения
181 Если (UPCGCreatePointsGridSettings* GridSettings = Cast<UPCGCreatePointsGridSettings>(GridNode->GetSettings()))
184   Записывает в GridSettings->CellSize значение FVector(-1.0, -1.0, -1.0)
195 Объявляет — FFeedbackContext* SavedGWarn = GWarn;
196 Записывает в GWarn значение nullptr
197 Объявляет — UPCGExecuteGraphInstanceAsyncResult* Result = UPCGToolset::ExecuteGraphInstance(Volume.Get());
198 Объявляет — const bool bCompleted = (Result != nullptr) && ExecutionTestHelpers::WaitForAsyncResult(Result, World.Get());
199 Записывает в GWarn значение SavedGWarn
201 Если (!TestNotNull(TEXT("AsyncResult"), Result) || !Result)
203   Завершает вызов без значения
205 Если (!TestTrue(TEXT("Async completed"), bCompleted))
207   Завершает вызов без значения
210 Вызывает TestEqual(TEXT("Result error empty (warnings, not failure)"), Result->Error, FString())
211 Вызывает TestTrue(TEXT("At least one node-level message captured"), Result->Value.Num() > 0)
213 Объявляет — const bool bHasWarning = Result->Value.ContainsByPredicate( [](const FPCGNodeExecutionMessage& Msg) { return Msg.Severity == TEXT("Warning"); });
215 Вызывает TestTrue(TEXT("Captured at least one Warning entry"), bHasWarning)
```

<a id="sym-334870"></a>

## END_DEFINE_SPEC::__anonc5cb357a0302::__anonc5cb357a0602::__anonc5cb357a0702

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetExecutionTest.cpp, строка 214 · function

```
END_DEFINE_SPEC::__anonc5cb357a0302::__anonc5cb357a0602::__anonc5cb357a0702(const FPCGNodeExecutionMessage& Msg)
```

Лямбда AST · строки 214–214

```
214 Захват лямбды — []
214 Возвращает Msg.Severity == TEXT("Warning")
```

<a id="sym-334871"></a>

## END_DEFINE_SPEC::__anonc5cb357a0302::__anonc5cb357a0802

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetExecutionTest.cpp, строка 219 · function

```
END_DEFINE_SPEC::__anonc5cb357a0302::__anonc5cb357a0802()
```

Лямбда AST · строки 219–238

```
218 Захват лямбды — [this]
221 Объявляет — UPCGExecuteGraphInstanceAsyncResult* Result = nullptr;
222 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { Result = UPCGToolset::ExecuteGraphInstance(nullptr); })
226 Если (!TestNotNull(TEXT("AsyncResult"), Result) || !Result)
228   Завершает вызов без значения
234 Вызывает TestTrue(TEXT("Result marked complete"), Result->bIsComplete)
235 Вызывает TestFalse(TEXT("Result error populated"), Result->Error.IsEmpty())
236 Вызывает TestTrue(TEXT("Error message mentions PCGVolume"), Result->Error.Contains(TEXT("PCGVolume")))
```

<a id="sym-334872"></a>

## END_DEFINE_SPEC::__anonc5cb357a0302::__anonc5cb357a0802::__anonc5cb357a0902

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetExecutionTest.cpp, строка 223 · function

```
END_DEFINE_SPEC::__anonc5cb357a0302::__anonc5cb357a0802::__anonc5cb357a0902()
```

Лямбда AST · строки 223–225

```
222 Захват лямбды — [&]
224 Записывает в Result значение UPCGToolset::ExecuteGraphInstance(nullptr)
```

<a id="sym-334873"></a>

## END_DEFINE_SPEC::__anonc5cb357a0a02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetExecutionTest.cpp, строка 242 · function

```
END_DEFINE_SPEC::__anonc5cb357a0a02()
```

Лямбда AST · строки 242–300

```
241 Захват лямбды — [this]
243 Вызывает It(TEXT("reflects the upstream point count after execution"), [this]() { if (!TestNotNull(TEXT("World"), World.Get()) || !TestNotNull(TEXT("Volume"), Volume.Get()) || !TestNotNull(TEXT("NoiseNode"), NoiseNode.Get())) { return; } /* GetNodeDataView auto-enables inspection on its first call, so an execute-before- * inspection run captures no per-node data. Enable up-front, then a single * execute-then-query is enough. */ Volume->PCGComponent->GetExecutionState().GetInspection().EnableInspection(); UPCGExecuteGraphInstanceAsyncResult* Result = UPCGToolset::ExecuteGraphInstance(Volume.Get()); if (!TestNotNull(TEXT("AsyncResult"), Result)) { return; } if (!TestTrue(TEXT("Async completed"), ExecutionTestHelpers::WaitForAsyncResult(Result, World.Get()))) { return; } FString DataView; ExceptionHandler->CaptureErrorsIn([&]() { DataView = UPCGToolset::GetNodeDataView(Volume.Get(), NoiseNode.Get(), TEXT("Out"), /*AttributeName=*/TEXT(""), /*StartIndex=*/0, /*EndIndex=*/-1); }); TestFalse(TEXT("DataView non-empty"), DataView.IsEmpty()); TestEqual(TEXT("DataView contains exactly 4 element entries"), ExecutionTestHelpers::CountElementKeys(DataView), 4); })
280 Вызывает It(TEXT("errors when no execution data is available"), [this]() { if (!TestNotNull(TEXT("Volume"), Volume.Get()) || !TestNotNull(TEXT("NoiseNode"), NoiseNode.Get())) { return; } AddExpectedErrorPlain(TEXT("No execution data")); /* No execution before this call. Pin the error path so a future refactor that * silently swallows it is caught. */ FString DataView; ExceptionHandler->CaptureErrorsIn([&]() { DataView = UPCGToolset::GetNodeDataView(Volume.Get(), NoiseNode.Get(), TEXT("Out")); }); TestTrue(TEXT("DataView empty on error"), DataView.IsEmpty()); ExpectExceptionContains(TEXT("No execution data")); })
```

<a id="sym-334874"></a>

## END_DEFINE_SPEC::__anonc5cb357a0a02::__anonc5cb357a0b02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetExecutionTest.cpp, строка 244 · function

```
END_DEFINE_SPEC::__anonc5cb357a0a02::__anonc5cb357a0b02()
```

Лямбда AST · строки 244–278

```
243 Захват лямбды — [this]
245 Если (!TestNotNull(TEXT("World"), World.Get()) || !TestNotNull(TEXT("Volume"), Volume.Get()) || !TestNotNull(TEXT("NoiseNode"), NoiseNode.Get()))
249   Завершает вызов без значения
256 Вызывает Volume->PCGComponent->GetExecutionState().GetInspection().EnableInspection()
258 Объявляет — UPCGExecuteGraphInstanceAsyncResult* Result = UPCGToolset::ExecuteGraphInstance(Volume.Get());
259 Если (!TestNotNull(TEXT("AsyncResult"), Result))
261   Завершает вызов без значения
263 Если (!TestTrue(TEXT("Async completed"), ExecutionTestHelpers::WaitForAsyncResult(Result, World.Get())))
265   Завершает вызов без значения
268 Объявляет — FString DataView;
269 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { DataView = UPCGToolset::GetNodeDataView(Volume.Get(), NoiseNode.Get(), TEXT("Out"), /*AttributeName=*/TEXT(""), /*StartIndex=*/0, /*EndIndex=*/-1); })
275 Вызывает TestFalse(TEXT("DataView non-empty"), DataView.IsEmpty())
276 Вызывает TestEqual(TEXT("DataView contains exactly 4 element entries"), ExecutionTestHelpers::CountElementKeys(DataView), 4)
```

<a id="sym-334875"></a>

## END_DEFINE_SPEC::__anonc5cb357a0a02::__anonc5cb357a0b02::__anonc5cb357a0c02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetExecutionTest.cpp, строка 270 · function

```
END_DEFINE_SPEC::__anonc5cb357a0a02::__anonc5cb357a0b02::__anonc5cb357a0c02()
```

Лямбда AST · строки 270–273

```
269 Захват лямбды — [&]
271 Записывает в DataView значение UPCGToolset::GetNodeDataView(Volume.Get(), NoiseNode.Get(), TEXT("Out"), /*AttributeName=*/TEXT(""), /*StartIndex=*/0, /*EndIndex=*/-1)
```

<a id="sym-334876"></a>

## END_DEFINE_SPEC::__anonc5cb357a0a02::__anonc5cb357a0d02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetExecutionTest.cpp, строка 281 · function

```
END_DEFINE_SPEC::__anonc5cb357a0a02::__anonc5cb357a0d02()
```

Лямбда AST · строки 281–299

```
280 Захват лямбды — [this]
282 Если (!TestNotNull(TEXT("Volume"), Volume.Get()) || !TestNotNull(TEXT("NoiseNode"), NoiseNode.Get()))
284   Завершает вызов без значения
286 Вызывает AddExpectedErrorPlain(TEXT("No execution data"))
291 Объявляет — FString DataView;
292 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { DataView = UPCGToolset::GetNodeDataView(Volume.Get(), NoiseNode.Get(), TEXT("Out")); })
297 Вызывает TestTrue(TEXT("DataView empty on error"), DataView.IsEmpty())
298 Вызывает ExpectExceptionContains(TEXT("No execution data"))
```

<a id="sym-334877"></a>

## END_DEFINE_SPEC::__anonc5cb357a0a02::__anonc5cb357a0d02::__anonc5cb357a0e02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetExecutionTest.cpp, строка 293 · function

```
END_DEFINE_SPEC::__anonc5cb357a0a02::__anonc5cb357a0d02::__anonc5cb357a0e02()
```

Лямбда AST · строки 293–295

```
292 Захват лямбды — [&]
294 Записывает в DataView значение UPCGToolset::GetNodeDataView(Volume.Get(), NoiseNode.Get(), TEXT("Out"))
```

<a id="sym-334878"></a>

## GraphInstanceTestHelpers::AddFloatUserParam

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 20 · function

```
void GraphInstanceTestHelpers::AddFloatUserParam(UPCGGraph * Graph,FName Name)
```

AST · строки 20–24

```
22 Объявляет — FPropertyBagPropertyDesc Desc(Name, EPropertyBagPropertyType::Float);
23 Вызывает Graph->AddUserParameters({Desc})
```

<a id="sym-334879"></a>

## GraphInstanceTestHelpers::FindParamProperty

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 26 · function

```
const FProperty * GraphInstanceTestHelpers::FindParamProperty(UPCGGraphInstance * Instance,FName Name)
```

AST · строки 26–31

```
28 Объявляет — const FInstancedPropertyBag& Bag = Instance->ParametersOverrides.Parameters;
29 Объявляет — const FPropertyBagPropertyDesc* Desc = Bag.FindPropertyDescByName(Name);
30 Возвращает Desc ? Desc->CachedProperty : nullptr
```

<a id="sym-334880"></a>

## PCG_TEST_EXCEPTION_HELPERS

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 36 · prototype

```
FPCGToolsetGraphInstanceSpec,"AI.Toolsets.PCGToolset.GraphInstance",PCGToolsetTest::Flags PCG_TEST_EXCEPTION_HELPERS()
```

[Одноимённые определения макроса](macros.md#macro-1639)

<a id="sym-334881"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 42 · function

```
END_DEFINE_SPEC(FPCGToolsetGraphInstanceSpec)
```

Границы Ctags · строки 42–333

```
46 Вызывает BeforeEach([this]() { ExceptionHandler = MakeUnique<UE::ToolsetRegistry::FToolCallExceptionHandler>(); World.Reset(GEditor ? GEditor->GetEditorWorldContext(/*bEnsureIsGWorld=*/true).World() : nullptr); if (!World) { return; } /* Editor-world Destroy() is async, so leftovers from a prior run can still be * discoverable here and break ListGraphInstances assertions or collide with names. */ for (TActorIterator<APCGVolume> It(World.Get()); It; ++It) { It->Destroy(); } Graph.Reset(NewObject<UPCGGraph>(GetTransientPackage())); Volume.Reset(World->SpawnActor<APCGVolume>()); if (Volume && Volume->PCGComponent) { Volume->PCGComponent->SetGraphLocal(Graph.Get()); } })
69 Вызывает AfterEach([this]() { if (SpawnedVolume) { SpawnedVolume->Destroy(); SpawnedVolume.Reset(); } if (Volume) { Volume->Destroy(); Volume.Reset(); } Graph.Reset(); World.Reset(); if (ExceptionHandler.IsValid()) { ExpectNoException(); } })
89 Вызывает Describe(TEXT("ListGraphInstances"), [this]() { It(TEXT("discovers the spawned APCGVolume"), [this]() { if (!TestNotNull(TEXT("World"), World.Get()) || !TestNotNull(TEXT("Volume"), Volume.Get())) { return; } TArray<FPCGGraphInstanceInfo> Instances; ExceptionHandler->CaptureErrorsIn([&]() { Instances = UPCGToolset::ListGraphInstances(); }); const FPCGGraphInstanceInfo* Found = Instances.FindByPredicate( [this](const FPCGGraphInstanceInfo& Info) { return Info.Actor == Volume.Get(); }); if (TestNotNull(TEXT("Volume listed"), Found)) { TestEqual(TEXT("Reported graph"), Found->Graph.Get(), Graph.Get()); } }); })
113 Вызывает Describe(TEXT("SpawnGraphInstance"), [this]() { It(TEXT("spawns a PCGVolume backed by the requested graph"), [this]() { if (!TestNotNull(TEXT("World"), World.Get())) { return; } FPCGGraphInstanceInfo Info; ExceptionHandler->CaptureErrorsIn([&]() { Info = UPCGToolset::SpawnGraphInstance( Graph.Get(), TEXT("AutoSpawnVol"), FTransform::Identity, FString()); }); SpawnedVolume.Reset(Info.Actor); // claim for cleanup in AfterEach if (!TestNotNull(TEXT("Spawned actor"), SpawnedVolume.Get())) { return; } TestEqual(TEXT("Reported graph"), Info.Graph.Get(), Graph.Get()); // Discoverable via the world iterator that ListGraphInstances itself uses. bool bFoundInWorld = false; for (TActorIterator<APCGVolume> It(World.Get()); It; ++It) { if (*It == SpawnedVolume.Get()) { bFoundInWorld = true; break; } } TestTrue(TEXT("Spawned actor in editor world"), bFoundInWorld); }); })
150 Вызывает Describe(TEXT("GetGraphInstanceParams"), [this]() { It(TEXT("returns the override bag with the graph's user parameters"), [this]() { if (!TestNotNull(TEXT("Volume"), Volume.Get())) { return; } GraphInstanceTestHelpers::AddFloatUserParam(Graph.Get(), FName(TEXT("Density"))); Volume->PCGComponent->SetGraphLocal(Graph.Get()); // refresh instance bag FInstancedPropertyBag Result; ExceptionHandler->CaptureErrorsIn([&]() { Result = UPCGToolset::GetGraphInstanceParams(Volume.Get()); }); TestNotNull(TEXT("Density present"), Result.FindPropertyDescByName(FName(TEXT("Density")))); }); })
171 Вызывает Describe(TEXT("SetGraphInstanceParams"), [this]() { It(TEXT("writes JSON overrides into the graph instance bag"), [this]() { if (!TestNotNull(TEXT("Volume"), Volume.Get())) { return; } GraphInstanceTestHelpers::AddFloatUserParam(Graph.Get(), FName(TEXT("Density"))); Volume->PCGComponent->SetGraphLocal(Graph.Get()); bool bSuccess = false; ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::SetGraphInstanceParams(Volume.Get(), TEXT("{\"Density\": 0.42}")); }); TestTrue(TEXT("SetGraphInstanceParams succeeded"), bSuccess); UPCGGraphInstance* Instance = Volume->PCGComponent->GetGraphInstance(); if (!TestNotNull(TEXT("Graph instance"), Instance)) { return; } const FProperty* DensityProp = GraphInstanceTestHelpers::FindParamProperty(Instance, FName(TEXT("Density"))); if (TestNotNull(TEXT("Density property reflected"), DensityProp)) { TestTrue(TEXT("Density marked overridden"), Instance->IsPropertyOverridden(DensityProp)); } const TValueOrError<float, EPropertyBagResult> Value = Instance->ParametersOverrides.Parameters.GetValueFloat(FName(TEXT("Density"))); if (TestTrue(TEXT("Density read back ok"), Value.IsValid())) { TestEqual(TEXT("Density value"), Value.GetValue(), 0.42f); } }); It(TEXT("fails quietly on malformed JSON"), [this]() { if (!TestNotNull(TEXT("Volume"), Volume.Get())) { return; } GraphInstanceTestHelpers::AddFloatUserParam(Graph.Get(), FName(TEXT("Density"))); Volume->PCGComponent->SetGraphLocal(Graph.Get()); /* SetGraphInstanceParams returns false on bad JSON without raising. Pin this * fail-safe-quiet contract so a future unguarded raise would surface here. */ bool bSuccess = true; ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::SetGraphInstanceParams(Volume.Get(), TEXT("{broken: json")); }); TestFalse(TEXT("SetGraphInstanceParams returns false on bad JSON"), bSuccess); ExpectNoException(); UPCGGraphInstance* Instance = Volume->PCGComponent->GetGraphInstance(); if (TestNotNull(TEXT("Graph instance"), Instance)) { const FProperty* DensityProp = GraphInstanceTestHelpers::FindParamProperty(Instance, FName(TEXT("Density"))); if (TestNotNull(TEXT("Density property reflected"), DensityProp)) { TestFalse(TEXT("Density not marked overridden after failed parse"), Instance->IsPropertyOverridden(DensityProp)); } } }); It(TEXT("ignores valid JSON that names a non-existent param"), [this]() { if (!TestNotNull(TEXT("Volume"), Volume.Get())) { return; } GraphInstanceTestHelpers::AddFloatUserParam(Graph.Get(), FName(TEXT("Density"))); Volume->PCGComponent->SetGraphLocal(Graph.Get()); /* Unknown keys are silently skipped, and the property bag's deserializer tolerates * unknown fields. Pin the invariant the AI agent relies on: an unknown param name * does NOT spuriously mark a real param as overridden, and the call still returns true. */ bool bSuccess = false; ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::SetGraphInstanceParams(Volume.Get(), TEXT("{\"Ghost\": 99}")); }); TestTrue(TEXT("SetGraphInstanceParams returns true on tolerated unknown key"), bSuccess); UPCGGraphInstance* Instance = Volume->PCGComponent->GetGraphInstance(); if (!TestNotNull(TEXT("Graph instance"), Instance)) { return; } const FProperty* DensityProp = GraphInstanceTestHelpers::FindParamProperty(Instance, FName(TEXT("Density"))); if (TestNotNull(TEXT("Density property reflected"), DensityProp)) { TestFalse(TEXT("Density not marked overridden by unknown-key write"), Instance->IsPropertyOverridden(DensityProp)); } TestNull(TEXT("Ghost did not get added to the bag"), Instance->ParametersOverrides.Parameters.FindPropertyDescByName(FName(TEXT("Ghost")))); }); })
277 Вызывает Describe(TEXT("ResetGraphInstanceParams"), [this]() { It(TEXT("clears a previously-set override"), [this]() { if (!TestNotNull(TEXT("Volume"), Volume.Get())) { return; } GraphInstanceTestHelpers::AddFloatUserParam(Graph.Get(), FName(TEXT("Density"))); Volume->PCGComponent->SetGraphLocal(Graph.Get()); ExceptionHandler->CaptureErrorsIn([&]() { UPCGToolset::SetGraphInstanceParams(Volume.Get(), TEXT("{\"Density\": 0.42}")); }); bool bReset = false; ExceptionHandler->CaptureErrorsIn([&]() { bReset = UPCGToolset::ResetGraphInstanceParams(Volume.Get(), {FName(TEXT("Density"))}); }); TestTrue(TEXT("ResetGraphInstanceParams succeeded"), bReset); UPCGGraphInstance* Instance = Volume->PCGComponent->GetGraphInstance(); if (!TestNotNull(TEXT("Graph instance"), Instance)) { return; } const FProperty* DensityProp = GraphInstanceTestHelpers::FindParamProperty(Instance, FName(TEXT("Density"))); if (TestNotNull(TEXT("Density property reflected"), DensityProp)) { TestFalse(TEXT("Density no longer overridden"), Instance->IsPropertyOverridden(DensityProp)); } }); It(TEXT("reports param names that don't exist on the instance"), [this]() { if (!TestNotNull(TEXT("Volume"), Volume.Get())) { return; } AddExpectedErrorPlain(TEXT("the following parameters were not found")); GraphInstanceTestHelpers::AddFloatUserParam(Graph.Get(), FName(TEXT("Density"))); Volume->PCGComponent->SetGraphLocal(Graph.Get()); bool bReset = true; ExceptionHandler->CaptureErrorsIn([&]() { bReset = UPCGToolset::ResetGraphInstanceParams(Volume.Get(), {FName(TEXT("Density")), FName(TEXT("Ghost"))}); }); TestFalse(TEXT("ResetGraphInstanceParams rejects mixed valid/invalid"), bReset); ExpectExceptionContains(TEXT("Ghost")); }); })
```

<a id="sym-334882"></a>

## END_DEFINE_SPEC::__anoneb4c19ad0102

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 47 · function

```
END_DEFINE_SPEC::__anoneb4c19ad0102()
```

Лямбда AST · строки 47–67

```
46 Захват лямбды — [this]
48 Записывает в ExceptionHandler значение MakeUnique<UE::ToolsetRegistry::FToolCallExceptionHandler>()
49 Вызывает World.Reset(GEditor ? GEditor->GetEditorWorldContext(/*bEnsureIsGWorld=*/true).World() : nullptr)
50 Если (!World)
52   Завершает вызов без значения
57 Цикл — for (TActorIterator<APCGVolume> It(World.Get()); It; ++It)
59   Вызывает It->Destroy()
61 Вызывает Graph.Reset(NewObject<UPCGGraph>(GetTransientPackage()))
62 Вызывает Volume.Reset(World->SpawnActor<APCGVolume>())
63 Если (Volume && Volume->PCGComponent)
65   Вызывает Volume->PCGComponent->SetGraphLocal(Graph.Get())
```

<a id="sym-334883"></a>

## END_DEFINE_SPEC::__anoneb4c19ad0202

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 70 · function

```
END_DEFINE_SPEC::__anoneb4c19ad0202()
```

Лямбда AST · строки 70–87

```
69 Захват лямбды — [this]
71 Если (SpawnedVolume)
73   Вызывает SpawnedVolume->Destroy()
74   Вызывает SpawnedVolume.Reset()
76 Если (Volume)
78   Вызывает Volume->Destroy()
79   Вызывает Volume.Reset()
81 Вызывает Graph.Reset()
82 Вызывает World.Reset()
83 Если (ExceptionHandler.IsValid())
85   Вызывает ExpectNoException()
```

<a id="sym-334884"></a>

## END_DEFINE_SPEC::__anoneb4c19ad0302

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 90 · function

```
END_DEFINE_SPEC::__anoneb4c19ad0302()
```

Лямбда AST · строки 90–111

```
89 Захват лямбды — [this]
91 Вызывает It(TEXT("discovers the spawned APCGVolume"), [this]() { if (!TestNotNull(TEXT("World"), World.Get()) || !TestNotNull(TEXT("Volume"), Volume.Get())) { return; } TArray<FPCGGraphInstanceInfo> Instances; ExceptionHandler->CaptureErrorsIn([&]() { Instances = UPCGToolset::ListGraphInstances(); }); const FPCGGraphInstanceInfo* Found = Instances.FindByPredicate( [this](const FPCGGraphInstanceInfo& Info) { return Info.Actor == Volume.Get(); }); if (TestNotNull(TEXT("Volume listed"), Found)) { TestEqual(TEXT("Reported graph"), Found->Graph.Get(), Graph.Get()); } })
```

<a id="sym-334885"></a>

## END_DEFINE_SPEC::__anoneb4c19ad0302::__anoneb4c19ad0402

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 92 · function

```
END_DEFINE_SPEC::__anoneb4c19ad0302::__anoneb4c19ad0402()
```

Лямбда AST · строки 92–110

```
91 Захват лямбды — [this]
93 Если (!TestNotNull(TEXT("World"), World.Get()) || !TestNotNull(TEXT("Volume"), Volume.Get()))
95   Завершает вызов без значения
98 Объявляет — TArray<FPCGGraphInstanceInfo> Instances;
99 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { Instances = UPCGToolset::ListGraphInstances(); })
104 Объявляет — const FPCGGraphInstanceInfo* Found = Instances.FindByPredicate( [this](const FPCGGraphInstanceInfo& Info) { return Info.Actor == Volume.Get(); });
106 Если (TestNotNull(TEXT("Volume listed"), Found))
108   Вызывает TestEqual(TEXT("Reported graph"), Found->Graph.Get(), Graph.Get())
```

<a id="sym-334886"></a>

## END_DEFINE_SPEC::__anoneb4c19ad0302::__anoneb4c19ad0402::__anoneb4c19ad0502

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 100 · function

```
END_DEFINE_SPEC::__anoneb4c19ad0302::__anoneb4c19ad0402::__anoneb4c19ad0502()
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — [&]
101 Записывает в Instances значение UPCGToolset::ListGraphInstances()
```

<a id="sym-334887"></a>

## END_DEFINE_SPEC::__anoneb4c19ad0302::__anoneb4c19ad0402::__anoneb4c19ad0602

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 105 · function

```
END_DEFINE_SPEC::__anoneb4c19ad0302::__anoneb4c19ad0402::__anoneb4c19ad0602(const FPCGGraphInstanceInfo& Info)
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — [this]
105 Возвращает Info.Actor == Volume.Get()
```

<a id="sym-334888"></a>

## END_DEFINE_SPEC::__anoneb4c19ad0702

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 114 · function

```
END_DEFINE_SPEC::__anoneb4c19ad0702()
```

Лямбда AST · строки 114–148

```
113 Захват лямбды — [this]
115 Вызывает It(TEXT("spawns a PCGVolume backed by the requested graph"), [this]() { if (!TestNotNull(TEXT("World"), World.Get())) { return; } FPCGGraphInstanceInfo Info; ExceptionHandler->CaptureErrorsIn([&]() { Info = UPCGToolset::SpawnGraphInstance( Graph.Get(), TEXT("AutoSpawnVol"), FTransform::Identity, FString()); }); SpawnedVolume.Reset(Info.Actor); // claim for cleanup in AfterEach if (!TestNotNull(TEXT("Spawned actor"), SpawnedVolume.Get())) { return; } TestEqual(TEXT("Reported graph"), Info.Graph.Get(), Graph.Get()); // Discoverable via the world iterator that ListGraphInstances itself uses. bool bFoundInWorld = false; for (TActorIterator<APCGVolume> It(World.Get()); It; ++It) { if (*It == SpawnedVolume.Get()) { bFoundInWorld = true; break; } } TestTrue(TEXT("Spawned actor in editor world"), bFoundInWorld); })
```

<a id="sym-334889"></a>

## END_DEFINE_SPEC::__anoneb4c19ad0702::__anoneb4c19ad0802

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 116 · function

```
END_DEFINE_SPEC::__anoneb4c19ad0702::__anoneb4c19ad0802()
```

Лямбда AST · строки 116–147

```
115 Захват лямбды — [this]
117 Если (!TestNotNull(TEXT("World"), World.Get()))
119   Завершает вызов без значения
122 Объявляет — FPCGGraphInstanceInfo Info;
123 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { Info = UPCGToolset::SpawnGraphInstance( Graph.Get(), TEXT("AutoSpawnVol"), FTransform::Identity, FString()); })
128 Вызывает SpawnedVolume.Reset(Info.Actor)
130 Если (!TestNotNull(TEXT("Spawned actor"), SpawnedVolume.Get()))
132   Завершает вызов без значения
134 Вызывает TestEqual(TEXT("Reported graph"), Info.Graph.Get(), Graph.Get())
137 Объявляет — bool bFoundInWorld = false;
138 Цикл — for (TActorIterator<APCGVolume> It(World.Get()); It; ++It)
140   Если (*It == SpawnedVolume.Get())
142     Записывает в bFoundInWorld значение true
143     Выходит из ближайшего цикла или switch — break;
146 Вызывает TestTrue(TEXT("Spawned actor in editor world"), bFoundInWorld)
```

<a id="sym-334890"></a>

## END_DEFINE_SPEC::__anoneb4c19ad0702::__anoneb4c19ad0802::__anoneb4c19ad0902

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 124 · function

```
END_DEFINE_SPEC::__anoneb4c19ad0702::__anoneb4c19ad0802::__anoneb4c19ad0902()
```

Лямбда AST · строки 124–127

```
123 Захват лямбды — [&]
125 Записывает в Info значение UPCGToolset::SpawnGraphInstance( Graph.Get(), TEXT("AutoSpawnVol"), FTransform::Identity, FString())
```

<a id="sym-334891"></a>

## END_DEFINE_SPEC::__anoneb4c19ad0a02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 151 · function

```
END_DEFINE_SPEC::__anoneb4c19ad0a02()
```

Лямбда AST · строки 151–169

```
150 Захват лямбды — [this]
152 Вызывает It(TEXT("returns the override bag with the graph's user parameters"), [this]() { if (!TestNotNull(TEXT("Volume"), Volume.Get())) { return; } GraphInstanceTestHelpers::AddFloatUserParam(Graph.Get(), FName(TEXT("Density"))); Volume->PCGComponent->SetGraphLocal(Graph.Get()); // refresh instance bag FInstancedPropertyBag Result; ExceptionHandler->CaptureErrorsIn([&]() { Result = UPCGToolset::GetGraphInstanceParams(Volume.Get()); }); TestNotNull(TEXT("Density present"), Result.FindPropertyDescByName(FName(TEXT("Density")))); })
```

<a id="sym-334892"></a>

## END_DEFINE_SPEC::__anoneb4c19ad0a02::__anoneb4c19ad0b02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 153 · function

```
END_DEFINE_SPEC::__anoneb4c19ad0a02::__anoneb4c19ad0b02()
```

Лямбда AST · строки 153–168

```
152 Захват лямбды — [this]
154 Если (!TestNotNull(TEXT("Volume"), Volume.Get()))
156   Завершает вызов без значения
158 Вызывает GraphInstanceTestHelpers::AddFloatUserParam(Graph.Get(), FName(TEXT("Density")))
159 Вызывает Volume->PCGComponent->SetGraphLocal(Graph.Get())
161 Объявляет — FInstancedPropertyBag Result;
162 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { Result = UPCGToolset::GetGraphInstanceParams(Volume.Get()); })
166 Вызывает TestNotNull(TEXT("Density present"), Result.FindPropertyDescByName(FName(TEXT("Density"))))
```

<a id="sym-334893"></a>

## END_DEFINE_SPEC::__anoneb4c19ad0a02::__anoneb4c19ad0b02::__anoneb4c19ad0c02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 163 · function

```
END_DEFINE_SPEC::__anoneb4c19ad0a02::__anoneb4c19ad0b02::__anoneb4c19ad0c02()
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — [&]
164 Записывает в Result значение UPCGToolset::GetGraphInstanceParams(Volume.Get())
```

<a id="sym-334894"></a>

## END_DEFINE_SPEC::__anoneb4c19ad0d02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 172 · function

```
END_DEFINE_SPEC::__anoneb4c19ad0d02()
```

Лямбда AST · строки 172–275

```
171 Захват лямбды — [this]
173 Вызывает It(TEXT("writes JSON overrides into the graph instance bag"), [this]() { if (!TestNotNull(TEXT("Volume"), Volume.Get())) { return; } GraphInstanceTestHelpers::AddFloatUserParam(Graph.Get(), FName(TEXT("Density"))); Volume->PCGComponent->SetGraphLocal(Graph.Get()); bool bSuccess = false; ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::SetGraphInstanceParams(Volume.Get(), TEXT("{\"Density\": 0.42}")); }); TestTrue(TEXT("SetGraphInstanceParams succeeded"), bSuccess); UPCGGraphInstance* Instance = Volume->PCGComponent->GetGraphInstance(); if (!TestNotNull(TEXT("Graph instance"), Instance)) { return; } const FProperty* DensityProp = GraphInstanceTestHelpers::FindParamProperty(Instance, FName(TEXT("Density"))); if (TestNotNull(TEXT("Density property reflected"), DensityProp)) { TestTrue(TEXT("Density marked overridden"), Instance->IsPropertyOverridden(DensityProp)); } const TValueOrError<float, EPropertyBagResult> Value = Instance->ParametersOverrides.Parameters.GetValueFloat(FName(TEXT("Density"))); if (TestTrue(TEXT("Density read back ok"), Value.IsValid())) { TestEqual(TEXT("Density value"), Value.GetValue(), 0.42f); } })
209 Вызывает It(TEXT("fails quietly on malformed JSON"), [this]() { if (!TestNotNull(TEXT("Volume"), Volume.Get())) { return; } GraphInstanceTestHelpers::AddFloatUserParam(Graph.Get(), FName(TEXT("Density"))); Volume->PCGComponent->SetGraphLocal(Graph.Get()); /* SetGraphInstanceParams returns false on bad JSON without raising. Pin this * fail-safe-quiet contract so a future unguarded raise would surface here. */ bool bSuccess = true; ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::SetGraphInstanceParams(Volume.Get(), TEXT("{broken: json")); }); TestFalse(TEXT("SetGraphInstanceParams returns false on bad JSON"), bSuccess); ExpectNoException(); UPCGGraphInstance* Instance = Volume->PCGComponent->GetGraphInstance(); if (TestNotNull(TEXT("Graph instance"), Instance)) { const FProperty* DensityProp = GraphInstanceTestHelpers::FindParamProperty(Instance, FName(TEXT("Density"))); if (TestNotNull(TEXT("Density property reflected"), DensityProp)) { TestFalse(TEXT("Density not marked overridden after failed parse"), Instance->IsPropertyOverridden(DensityProp)); } } })
241 Вызывает It(TEXT("ignores valid JSON that names a non-existent param"), [this]() { if (!TestNotNull(TEXT("Volume"), Volume.Get())) { return; } GraphInstanceTestHelpers::AddFloatUserParam(Graph.Get(), FName(TEXT("Density"))); Volume->PCGComponent->SetGraphLocal(Graph.Get()); /* Unknown keys are silently skipped, and the property bag's deserializer tolerates * unknown fields. Pin the invariant the AI agent relies on: an unknown param name * does NOT spuriously mark a real param as overridden, and the call still returns true. */ bool bSuccess = false; ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::SetGraphInstanceParams(Volume.Get(), TEXT("{\"Ghost\": 99}")); }); TestTrue(TEXT("SetGraphInstanceParams returns true on tolerated unknown key"), bSuccess); UPCGGraphInstance* Instance = Volume->PCGComponent->GetGraphInstance(); if (!TestNotNull(TEXT("Graph instance"), Instance)) { return; } const FProperty* DensityProp = GraphInstanceTestHelpers::FindParamProperty(Instance, FName(TEXT("Density"))); if (TestNotNull(TEXT("Density property reflected"), DensityProp)) { TestFalse(TEXT("Density not marked overridden by unknown-key write"), Instance->IsPropertyOverridden(DensityProp)); } TestNull(TEXT("Ghost did not get added to the bag"), Instance->ParametersOverrides.Parameters.FindPropertyDescByName(FName(TEXT("Ghost")))); })
```

<a id="sym-334895"></a>

## END_DEFINE_SPEC::__anoneb4c19ad0d02::__anoneb4c19ad0e02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 174 · function

```
END_DEFINE_SPEC::__anoneb4c19ad0d02::__anoneb4c19ad0e02()
```

Лямбда AST · строки 174–207

```
173 Захват лямбды — [this]
175 Если (!TestNotNull(TEXT("Volume"), Volume.Get()))
177   Завершает вызов без значения
179 Вызывает GraphInstanceTestHelpers::AddFloatUserParam(Graph.Get(), FName(TEXT("Density")))
180 Вызывает Volume->PCGComponent->SetGraphLocal(Graph.Get())
182 Объявляет — bool bSuccess = false;
183 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::SetGraphInstanceParams(Volume.Get(), TEXT("{\"Density\": 0.42}")); })
187 Вызывает TestTrue(TEXT("SetGraphInstanceParams succeeded"), bSuccess)
189 Объявляет — UPCGGraphInstance* Instance = Volume->PCGComponent->GetGraphInstance();
190 Если (!TestNotNull(TEXT("Graph instance"), Instance))
192   Завершает вызов без значения
194 Объявляет — const FProperty* DensityProp = GraphInstanceTestHelpers::FindParamProperty(Instance, FName(TEXT("Density")));
195 Если (TestNotNull(TEXT("Density property reflected"), DensityProp))
197   Вызывает TestTrue(TEXT("Density marked overridden"), Instance->IsPropertyOverridden(DensityProp))
201 Объявляет — const TValueOrError<float, EPropertyBagResult> Value = Instance->ParametersOverrides.Parameters.GetValueFloat(FName(TEXT("Density")));
203 Если (TestTrue(TEXT("Density read back ok"), Value.IsValid()))
205   Вызывает TestEqual(TEXT("Density value"), Value.GetValue(), 0.42f)
```

<a id="sym-334896"></a>

## END_DEFINE_SPEC::__anoneb4c19ad0d02::__anoneb4c19ad0e02::__anoneb4c19ad0f02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 184 · function

```
END_DEFINE_SPEC::__anoneb4c19ad0d02::__anoneb4c19ad0e02::__anoneb4c19ad0f02()
```

Лямбда AST · строки 184–186

```
183 Захват лямбды — [&]
185 Записывает в bSuccess значение UPCGToolset::SetGraphInstanceParams(Volume.Get(), TEXT("{\"Density\": 0.42}"))
```

<a id="sym-334897"></a>

## END_DEFINE_SPEC::__anoneb4c19ad0d02::__anoneb4c19ad1002

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 210 · function

```
END_DEFINE_SPEC::__anoneb4c19ad0d02::__anoneb4c19ad1002()
```

Лямбда AST · строки 210–239

```
209 Захват лямбды — [this]
211 Если (!TestNotNull(TEXT("Volume"), Volume.Get()))
213   Завершает вызов без значения
215 Вызывает GraphInstanceTestHelpers::AddFloatUserParam(Graph.Get(), FName(TEXT("Density")))
216 Вызывает Volume->PCGComponent->SetGraphLocal(Graph.Get())
221 Объявляет — bool bSuccess = true;
222 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::SetGraphInstanceParams(Volume.Get(), TEXT("{broken: json")); })
226 Вызывает TestFalse(TEXT("SetGraphInstanceParams returns false on bad JSON"), bSuccess)
227 Вызывает ExpectNoException()
229 Объявляет — UPCGGraphInstance* Instance = Volume->PCGComponent->GetGraphInstance();
230 Если (TestNotNull(TEXT("Graph instance"), Instance))
232   Объявляет — const FProperty* DensityProp = GraphInstanceTestHelpers::FindParamProperty(Instance, FName(TEXT("Density")));
233   Если (TestNotNull(TEXT("Density property reflected"), DensityProp))
235     Вызывает TestFalse(TEXT("Density not marked overridden after failed parse"), Instance->IsPropertyOverridden(DensityProp))
```

<a id="sym-334898"></a>

## END_DEFINE_SPEC::__anoneb4c19ad0d02::__anoneb4c19ad1002::__anoneb4c19ad1102

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 223 · function

```
END_DEFINE_SPEC::__anoneb4c19ad0d02::__anoneb4c19ad1002::__anoneb4c19ad1102()
```

Лямбда AST · строки 223–225

```
222 Захват лямбды — [&]
224 Записывает в bSuccess значение UPCGToolset::SetGraphInstanceParams(Volume.Get(), TEXT("{broken: json"))
```

<a id="sym-334899"></a>

## END_DEFINE_SPEC::__anoneb4c19ad0d02::__anoneb4c19ad1202

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 242 · function

```
END_DEFINE_SPEC::__anoneb4c19ad0d02::__anoneb4c19ad1202()
```

Лямбда AST · строки 242–274

```
241 Захват лямбды — [this]
243 Если (!TestNotNull(TEXT("Volume"), Volume.Get()))
245   Завершает вызов без значения
247 Вызывает GraphInstanceTestHelpers::AddFloatUserParam(Graph.Get(), FName(TEXT("Density")))
248 Вызывает Volume->PCGComponent->SetGraphLocal(Graph.Get())
254 Объявляет — bool bSuccess = false;
255 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::SetGraphInstanceParams(Volume.Get(), TEXT("{\"Ghost\": 99}")); })
259 Вызывает TestTrue(TEXT("SetGraphInstanceParams returns true on tolerated unknown key"), bSuccess)
261 Объявляет — UPCGGraphInstance* Instance = Volume->PCGComponent->GetGraphInstance();
262 Если (!TestNotNull(TEXT("Graph instance"), Instance))
264   Завершает вызов без значения
266 Объявляет — const FProperty* DensityProp = GraphInstanceTestHelpers::FindParamProperty(Instance, FName(TEXT("Density")));
267 Если (TestNotNull(TEXT("Density property reflected"), DensityProp))
269   Вызывает TestFalse(TEXT("Density not marked overridden by unknown-key write"), Instance->IsPropertyOverridden(DensityProp))
272 Вызывает TestNull(TEXT("Ghost did not get added to the bag"), Instance->ParametersOverrides.Parameters.FindPropertyDescByName(FName(TEXT("Ghost"))))
```

<a id="sym-334900"></a>

## END_DEFINE_SPEC::__anoneb4c19ad0d02::__anoneb4c19ad1202::__anoneb4c19ad1302

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 256 · function

```
END_DEFINE_SPEC::__anoneb4c19ad0d02::__anoneb4c19ad1202::__anoneb4c19ad1302()
```

Лямбда AST · строки 256–258

```
255 Захват лямбды — [&]
257 Записывает в bSuccess значение UPCGToolset::SetGraphInstanceParams(Volume.Get(), TEXT("{\"Ghost\": 99}"))
```

<a id="sym-334901"></a>

## END_DEFINE_SPEC::__anoneb4c19ad1402

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 278 · function

```
END_DEFINE_SPEC::__anoneb4c19ad1402()
```

Лямбда AST · строки 278–332

```
277 Захват лямбды — [this]
279 Вызывает It(TEXT("clears a previously-set override"), [this]() { if (!TestNotNull(TEXT("Volume"), Volume.Get())) { return; } GraphInstanceTestHelpers::AddFloatUserParam(Graph.Get(), FName(TEXT("Density"))); Volume->PCGComponent->SetGraphLocal(Graph.Get()); ExceptionHandler->CaptureErrorsIn([&]() { UPCGToolset::SetGraphInstanceParams(Volume.Get(), TEXT("{\"Density\": 0.42}")); }); bool bReset = false; ExceptionHandler->CaptureErrorsIn([&]() { bReset = UPCGToolset::ResetGraphInstanceParams(Volume.Get(), {FName(TEXT("Density"))}); }); TestTrue(TEXT("ResetGraphInstanceParams succeeded"), bReset); UPCGGraphInstance* Instance = Volume->PCGComponent->GetGraphInstance(); if (!TestNotNull(TEXT("Graph instance"), Instance)) { return; } const FProperty* DensityProp = GraphInstanceTestHelpers::FindParamProperty(Instance, FName(TEXT("Density"))); if (TestNotNull(TEXT("Density property reflected"), DensityProp)) { TestFalse(TEXT("Density no longer overridden"), Instance->IsPropertyOverridden(DensityProp)); } })
313 Вызывает It(TEXT("reports param names that don't exist on the instance"), [this]() { if (!TestNotNull(TEXT("Volume"), Volume.Get())) { return; } AddExpectedErrorPlain(TEXT("the following parameters were not found")); GraphInstanceTestHelpers::AddFloatUserParam(Graph.Get(), FName(TEXT("Density"))); Volume->PCGComponent->SetGraphLocal(Graph.Get()); bool bReset = true; ExceptionHandler->CaptureErrorsIn([&]() { bReset = UPCGToolset::ResetGraphInstanceParams(Volume.Get(), {FName(TEXT("Density")), FName(TEXT("Ghost"))}); }); TestFalse(TEXT("ResetGraphInstanceParams rejects mixed valid/invalid"), bReset); ExpectExceptionContains(TEXT("Ghost")); })
```

<a id="sym-334902"></a>

## END_DEFINE_SPEC::__anoneb4c19ad1402::__anoneb4c19ad1502

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 280 · function

```
END_DEFINE_SPEC::__anoneb4c19ad1402::__anoneb4c19ad1502()
```

Лямбда AST · строки 280–311

```
279 Захват лямбды — [this]
281 Если (!TestNotNull(TEXT("Volume"), Volume.Get()))
283   Завершает вызов без значения
285 Вызывает GraphInstanceTestHelpers::AddFloatUserParam(Graph.Get(), FName(TEXT("Density")))
286 Вызывает Volume->PCGComponent->SetGraphLocal(Graph.Get())
288 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { UPCGToolset::SetGraphInstanceParams(Volume.Get(), TEXT("{\"Density\": 0.42}")); })
293 Объявляет — bool bReset = false;
294 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { bReset = UPCGToolset::ResetGraphInstanceParams(Volume.Get(), {FName(TEXT("Density"))}); })
298 Вызывает TestTrue(TEXT("ResetGraphInstanceParams succeeded"), bReset)
300 Объявляет — UPCGGraphInstance* Instance = Volume->PCGComponent->GetGraphInstance();
301 Если (!TestNotNull(TEXT("Graph instance"), Instance))
303   Завершает вызов без значения
305 Объявляет — const FProperty* DensityProp = GraphInstanceTestHelpers::FindParamProperty(Instance, FName(TEXT("Density")));
306 Если (TestNotNull(TEXT("Density property reflected"), DensityProp))
308   Вызывает TestFalse(TEXT("Density no longer overridden"), Instance->IsPropertyOverridden(DensityProp))
```

<a id="sym-334903"></a>

## END_DEFINE_SPEC::__anoneb4c19ad1402::__anoneb4c19ad1502::__anoneb4c19ad1602

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 289 · function

```
END_DEFINE_SPEC::__anoneb4c19ad1402::__anoneb4c19ad1502::__anoneb4c19ad1602()
```

Лямбда AST · строки 289–291

```
288 Захват лямбды — [&]
290 Вызывает UPCGToolset::SetGraphInstanceParams(Volume.Get(), TEXT("{\"Density\": 0.42}"))
```

<a id="sym-334904"></a>

## END_DEFINE_SPEC::__anoneb4c19ad1402::__anoneb4c19ad1502::__anoneb4c19ad1702

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 295 · function

```
END_DEFINE_SPEC::__anoneb4c19ad1402::__anoneb4c19ad1502::__anoneb4c19ad1702()
```

Лямбда AST · строки 295–297

```
294 Захват лямбды — [&]
296 Записывает в bReset значение UPCGToolset::ResetGraphInstanceParams(Volume.Get(), {FName(TEXT("Density"))})
```

<a id="sym-334905"></a>

## END_DEFINE_SPEC::__anoneb4c19ad1402::__anoneb4c19ad1802

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 314 · function

```
END_DEFINE_SPEC::__anoneb4c19ad1402::__anoneb4c19ad1802()
```

Лямбда AST · строки 314–331

```
313 Захват лямбды — [this]
315 Если (!TestNotNull(TEXT("Volume"), Volume.Get()))
317   Завершает вызов без значения
319 Вызывает AddExpectedErrorPlain(TEXT("the following parameters were not found"))
320 Вызывает GraphInstanceTestHelpers::AddFloatUserParam(Graph.Get(), FName(TEXT("Density")))
321 Вызывает Volume->PCGComponent->SetGraphLocal(Graph.Get())
323 Объявляет — bool bReset = true;
324 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { bReset = UPCGToolset::ResetGraphInstanceParams(Volume.Get(), {FName(TEXT("Density")), FName(TEXT("Ghost"))}); })
329 Вызывает TestFalse(TEXT("ResetGraphInstanceParams rejects mixed valid/invalid"), bReset)
330 Вызывает ExpectExceptionContains(TEXT("Ghost"))
```

<a id="sym-334906"></a>

## END_DEFINE_SPEC::__anoneb4c19ad1402::__anoneb4c19ad1802::__anoneb4c19ad1902

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphInstanceTest.cpp, строка 325 · function

```
END_DEFINE_SPEC::__anoneb4c19ad1402::__anoneb4c19ad1802::__anoneb4c19ad1902()
```

Лямбда AST · строки 325–328

```
324 Захват лямбды — [&]
326 Записывает в bReset значение UPCGToolset::ResetGraphInstanceParams(Volume.Get(), {FName(TEXT("Density")), FName(TEXT("Ghost"))})
```

<a id="sym-334907"></a>

## PCG_TEST_EXCEPTION_HELPERS

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 20 · function

```
FPCGToolsetGraphSpec,"AI.Toolsets.PCGToolset.Graph",PCGToolsetTest::Flags PCG_TEST_EXCEPTION_HELPERS()
```

Границы Ctags · строки 20–255

```
25 Вызывает BeforeEach([this]() { ExceptionHandler = MakeUnique<UE::ToolsetRegistry::FToolCallExceptionHandler>(); })
30 Вызывает AfterEach([this]() { if (ExceptionHandler.IsValid()) { ExpectNoException(); } })
38 Вызывает Describe(TEXT("CreateGraph"), [this]() { It(TEXT("creates a saved asset at the requested path"), [this]() { PCGToolsetTest::FAssetSandbox Sandbox; UPCGGraph* Graph = nullptr; ExceptionHandler->CaptureErrorsIn([&]() { Graph = UPCGToolset::CreateGraph( TEXT("AutoTestCreate"), PCGToolsetTest::FAssetSandbox::GetDefaultPath()); }); if (TestNotNull(TEXT("Graph created"), Graph)) { Sandbox.Track(Graph); TestEqual(TEXT("Asset name"), Graph->GetName(), TEXT("AutoTestCreate")); } }); })
57 Вызывает Describe(TEXT("GetGraphStructure"), [this]() { It(TEXT("reflects nodes and edges added through the PCG graph API"), [this]() { UPCGGraph* Graph = PCGToolsetTest::MakeTransientGraph(TEXT("StructureGraph")); Graph->Description = FText::FromString(TEXT("test desc")); UPCGSettings* IgnoredA = nullptr; UPCGSettings* IgnoredB = nullptr; UPCGNode* NodeA = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredA); UPCGNode* NodeB = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredB); if (!TestNotNull(TEXT("NodeA added"), NodeA) || !TestNotNull(TEXT("NodeB added"), NodeB)) { return; } NodeA->Rename(TEXT("NodeA")); NodeB->Rename(TEXT("NodeB")); const TArray<FPCGPinProperties> Outputs = NodeA->OutputPinProperties(); const TArray<FPCGPinProperties> Inputs = NodeB->InputPinProperties(); if (!TestTrue(TEXT("NodeA has output pins"), Outputs.Num() > 0) || !TestTrue(TEXT("NodeB has input pins"), Inputs.Num() > 0)) { return; } const FName OutLabel = Outputs[0].Label; const FName InLabel = Inputs[0].Label; /* AddLabeledEdge's bool return reports "broke incompatible edges", not success — * verify by inspecting the destination pin instead. */ Graph->AddLabeledEdge(NodeA, OutLabel, NodeB, InLabel); const UPCGPin* DestPin = NodeB->GetInputPin(InLabel); if (!TestTrue(TEXT("Destination pin connected"), DestPin && DestPin->IsConnected())) { return; } FPCGGraphStructure Structure; ExceptionHandler->CaptureErrorsIn([&]() { Structure = UPCGToolset::GetGraphStructure(Graph); }); TestEqual(TEXT("Name"), Structure.Name, TEXT("StructureGraph")); TestEqual(TEXT("Description"), Structure.Description, TEXT("test desc")); // Two user nodes plus the synthetic Input/Output nodes. TestEqual(TEXT("Nodes count"), Structure.Nodes.Num(), 4); const auto HasNode = [&](const FString& Name) { return Structure.Nodes.ContainsByPredicate( [&](const FPCGNodeInfo& Info) { return Info.Name == Name; }); }; TestTrue(TEXT("NodeA reported"), HasNode(TEXT("NodeA"))); TestTrue(TEXT("NodeB reported"), HasNode(TEXT("NodeB"))); TestEqual(TEXT("Edge count"), Structure.Edges.Num(), 1); if (Structure.Edges.Num() == 1) { const FPCGEdgeInfo& Edge = Structure.Edges[0]; TestEqual(TEXT("Edge.SrcNode"), Edge.SrcNode, TEXT("NodeA")); TestEqual(TEXT("Edge.DestNode"), Edge.DestNode, TEXT("NodeB")); TestEqual(TEXT("Edge.SrcPin"), Edge.SrcPin, OutLabel.ToString()); TestEqual(TEXT("Edge.DestPin"), Edge.DestPin, InLabel.ToString()); } }); })
125 Вызывает Describe(TEXT("SetGraphParams"), [this]() { It(TEXT("adds a parameter to the graph's user-parameters bag"), [this]() { UPCGGraph* Graph = PCGToolsetTest::MakeTransientGraph(); FPCGParamDefinition Density; Density.Name = TEXT("Density"); Density.Type = EPCGMetadataTypes::Float; Density.Description = TEXT("density factor"); bool bSuccess = false; ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::SetGraphParams(Graph, {Density}); }); TestTrue(TEXT("SetGraphParams succeeded"), bSuccess); const FInstancedPropertyBag* Bag = Graph->GetUserParametersStruct(); if (TestNotNull(TEXT("Graph has a user-parameters bag"), Bag)) { TestNotNull(TEXT("Density param exists in bag"), Bag->FindPropertyDescByName(FName(TEXT("Density")))); } }); })
153 Вызывает Describe(TEXT("RemoveGraphParams"), [this]() { It(TEXT("removes a parameter from the graph's user-parameters bag"), [this]() { UPCGGraph* Graph = PCGToolsetTest::MakeTransientGraph(); FPCGParamDefinition Density; Density.Name = TEXT("Density"); Density.Type = EPCGMetadataTypes::Float; ExceptionHandler->CaptureErrorsIn([&]() { UPCGToolset::SetGraphParams(Graph, {Density}); }); bool bRemoved = false; ExceptionHandler->CaptureErrorsIn([&]() { bRemoved = UPCGToolset::RemoveGraphParams(Graph, {FName(TEXT("Density"))}); }); TestTrue(TEXT("RemoveGraphParams succeeded"), bRemoved); const FInstancedPropertyBag* Bag = Graph->GetUserParametersStruct(); if (TestNotNull(TEXT("Graph has a user-parameters bag"), Bag)) { TestNull(TEXT("Density param removed from bag"), Bag->FindPropertyDescByName(FName(TEXT("Density")))); } }); })
184 Вызывает Describe(TEXT("GetGraphSchema"), [this]() { It(TEXT("returns the graph name"), [this]() { UPCGGraph* Graph = PCGToolsetTest::MakeTransientGraph(TEXT("SchemaGraph")); FPCGGraphSchema Schema; ExceptionHandler->CaptureErrorsIn([&]() { Schema = UPCGToolset::GetGraphSchema(Graph); }); TestEqual(TEXT("Name"), Schema.Name, TEXT("SchemaGraph")); }); })
199 Вызывает Describe(TEXT("GetGraphDescription"), [this]() { It(TEXT("returns the graph's description"), [this]() { UPCGGraph* Graph = PCGToolsetTest::MakeTransientGraph(); Graph->Description = FText::FromString(TEXT("hello-desc")); FString Description; ExceptionHandler->CaptureErrorsIn([&]() { Description = UPCGToolset::GetGraphDescription(Graph); }); TestEqual(TEXT("Description"), Description, TEXT("hello-desc")); }); })
215 Вызывает Describe(TEXT("SetGraphDescription"), [this]() { It(TEXT("updates the graph description"), [this]() { UPCGGraph* Graph = PCGToolsetTest::MakeTransientGraph(); bool bSuccess = false; ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::SetGraphDescription(Graph, TEXT("hello")); }); TestTrue(TEXT("SetGraphDescription succeeded"), bSuccess); TestEqual(TEXT("Description applied"), Graph->Description.ToString(), TEXT("hello")); }); })
231 Вызывает Describe(TEXT("ListAvailableSubgraphs"), [this]() { It(TEXT("returns paths that resolve to UPCGGraph assets"), [this]() { TArray<FString> Subgraphs; ExceptionHandler->CaptureErrorsIn([&]() { Subgraphs = UPCGToolset::ListAvailableSubgraphs(); }); /* In a bare test environment the list is often empty; the loop earns its keep * when subgraphs are configured (CI with content, project-level test). */ const IAssetRegistry& Registry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get(); const FTopLevelAssetPath GraphClass = UPCGGraph::StaticClass()->GetClassPathName(); for (const FString& Path : Subgraphs) { const FAssetData Data = Registry.GetAssetByObjectPath(FSoftObjectPath(Path)); TestEqual(*FString::Printf(TEXT("'%s' asset class"), *Path), Data.AssetClassPath, GraphClass); } }); })
```

<a id="sym-334908"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80102

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 26 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80102()
```

Лямбда AST · строки 26–28

```
25 Захват лямбды — [this]
27 Записывает в ExceptionHandler значение MakeUnique<UE::ToolsetRegistry::FToolCallExceptionHandler>()
```

<a id="sym-334909"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80202

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 31 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80202()
```

Лямбда AST · строки 31–36

```
30 Захват лямбды — [this]
32 Если (ExceptionHandler.IsValid())
34   Вызывает ExpectNoException()
```

<a id="sym-334910"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80302

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 39 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80302()
```

Лямбда AST · строки 39–55

```
38 Захват лямбды — [this]
40 Вызывает It(TEXT("creates a saved asset at the requested path"), [this]() { PCGToolsetTest::FAssetSandbox Sandbox; UPCGGraph* Graph = nullptr; ExceptionHandler->CaptureErrorsIn([&]() { Graph = UPCGToolset::CreateGraph( TEXT("AutoTestCreate"), PCGToolsetTest::FAssetSandbox::GetDefaultPath()); }); if (TestNotNull(TEXT("Graph created"), Graph)) { Sandbox.Track(Graph); TestEqual(TEXT("Asset name"), Graph->GetName(), TEXT("AutoTestCreate")); } })
```

<a id="sym-334911"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80302::__anon477b21f80402

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 41 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80302::__anon477b21f80402()
```

Лямбда AST · строки 41–54

```
40 Захват лямбды — [this]
42 Объявляет — PCGToolsetTest::FAssetSandbox Sandbox;
43 Объявляет — UPCGGraph* Graph = nullptr;
44 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { Graph = UPCGToolset::CreateGraph( TEXT("AutoTestCreate"), PCGToolsetTest::FAssetSandbox::GetDefaultPath()); })
49 Если (TestNotNull(TEXT("Graph created"), Graph))
51   Вызывает Sandbox.Track(Graph)
52   Вызывает TestEqual(TEXT("Asset name"), Graph->GetName(), TEXT("AutoTestCreate"))
```

<a id="sym-334912"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80302::__anon477b21f80402::__anon477b21f80502

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 45 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80302::__anon477b21f80402::__anon477b21f80502()
```

Лямбда AST · строки 45–48

```
44 Захват лямбды — [&]
46 Записывает в Graph значение UPCGToolset::CreateGraph( TEXT("AutoTestCreate"), PCGToolsetTest::FAssetSandbox::GetDefaultPath())
```

<a id="sym-334913"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80602

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 58 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80602()
```

Лямбда AST · строки 58–123

```
57 Захват лямбды — [this]
59 Вызывает It(TEXT("reflects nodes and edges added through the PCG graph API"), [this]() { UPCGGraph* Graph = PCGToolsetTest::MakeTransientGraph(TEXT("StructureGraph")); Graph->Description = FText::FromString(TEXT("test desc")); UPCGSettings* IgnoredA = nullptr; UPCGSettings* IgnoredB = nullptr; UPCGNode* NodeA = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredA); UPCGNode* NodeB = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredB); if (!TestNotNull(TEXT("NodeA added"), NodeA) || !TestNotNull(TEXT("NodeB added"), NodeB)) { return; } NodeA->Rename(TEXT("NodeA")); NodeB->Rename(TEXT("NodeB")); const TArray<FPCGPinProperties> Outputs = NodeA->OutputPinProperties(); const TArray<FPCGPinProperties> Inputs = NodeB->InputPinProperties(); if (!TestTrue(TEXT("NodeA has output pins"), Outputs.Num() > 0) || !TestTrue(TEXT("NodeB has input pins"), Inputs.Num() > 0)) { return; } const FName OutLabel = Outputs[0].Label; const FName InLabel = Inputs[0].Label; /* AddLabeledEdge's bool return reports "broke incompatible edges", not success — * verify by inspecting the destination pin instead. */ Graph->AddLabeledEdge(NodeA, OutLabel, NodeB, InLabel); const UPCGPin* DestPin = NodeB->GetInputPin(InLabel); if (!TestTrue(TEXT("Destination pin connected"), DestPin && DestPin->IsConnected())) { return; } FPCGGraphStructure Structure; ExceptionHandler->CaptureErrorsIn([&]() { Structure = UPCGToolset::GetGraphStructure(Graph); }); TestEqual(TEXT("Name"), Structure.Name, TEXT("StructureGraph")); TestEqual(TEXT("Description"), Structure.Description, TEXT("test desc")); // Two user nodes plus the synthetic Input/Output nodes. TestEqual(TEXT("Nodes count"), Structure.Nodes.Num(), 4); const auto HasNode = [&](const FString& Name) { return Structure.Nodes.ContainsByPredicate( [&](const FPCGNodeInfo& Info) { return Info.Name == Name; }); }; TestTrue(TEXT("NodeA reported"), HasNode(TEXT("NodeA"))); TestTrue(TEXT("NodeB reported"), HasNode(TEXT("NodeB"))); TestEqual(TEXT("Edge count"), Structure.Edges.Num(), 1); if (Structure.Edges.Num() == 1) { const FPCGEdgeInfo& Edge = Structure.Edges[0]; TestEqual(TEXT("Edge.SrcNode"), Edge.SrcNode, TEXT("NodeA")); TestEqual(TEXT("Edge.DestNode"), Edge.DestNode, TEXT("NodeB")); TestEqual(TEXT("Edge.SrcPin"), Edge.SrcPin, OutLabel.ToString()); TestEqual(TEXT("Edge.DestPin"), Edge.DestPin, InLabel.ToString()); } })
```

<a id="sym-334914"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80602::__anon477b21f80702

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 60 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80602::__anon477b21f80702()
```

Лямбда AST · строки 60–122

```
59 Захват лямбды — [this]
61 Объявляет — UPCGGraph* Graph = PCGToolsetTest::MakeTransientGraph(TEXT("StructureGraph"));
62 Записывает в Graph->Description значение FText::FromString(TEXT("test desc"))
64 Объявляет — UPCGSettings* IgnoredA = nullptr;
65 Объявляет — UPCGSettings* IgnoredB = nullptr;
66 Объявляет — UPCGNode* NodeA = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredA);
67 Объявляет — UPCGNode* NodeB = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredB);
68 Если (!TestNotNull(TEXT("NodeA added"), NodeA) || !TestNotNull(TEXT("NodeB added"), NodeB))
70   Завершает вызов без значения
72 Вызывает NodeA->Rename(TEXT("NodeA"))
73 Вызывает NodeB->Rename(TEXT("NodeB"))
75 Объявляет — const TArray<FPCGPinProperties> Outputs = NodeA->OutputPinProperties();
76 Объявляет — const TArray<FPCGPinProperties> Inputs = NodeB->InputPinProperties();
77 Если (!TestTrue(TEXT("NodeA has output pins"), Outputs.Num() > 0) || !TestTrue(TEXT("NodeB has input pins"), Inputs.Num() > 0))
80   Завершает вызов без значения
82 Объявляет — const FName OutLabel = Outputs[0].Label;
83 Объявляет — const FName InLabel = Inputs[0].Label;
87 Вызывает Graph->AddLabeledEdge(NodeA, OutLabel, NodeB, InLabel)
88 Объявляет — const UPCGPin* DestPin = NodeB->GetInputPin(InLabel);
89 Если (!TestTrue(TEXT("Destination pin connected"), DestPin && DestPin->IsConnected()))
91   Завершает вызов без значения
94 Объявляет — FPCGGraphStructure Structure;
95 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { Structure = UPCGToolset::GetGraphStructure(Graph); })
100 Вызывает TestEqual(TEXT("Name"), Structure.Name, TEXT("StructureGraph"))
101 Вызывает TestEqual(TEXT("Description"), Structure.Description, TEXT("test desc"))
104 Вызывает TestEqual(TEXT("Nodes count"), Structure.Nodes.Num(), 4)
105 Объявляет — const auto HasNode = [&](const FString& Name) { return Structure.Nodes.ContainsByPredicate( [&](const FPCGNodeInfo& Info) { return Info.Name == Name; }); };
110 Вызывает TestTrue(TEXT("NodeA reported"), HasNode(TEXT("NodeA")))
111 Вызывает TestTrue(TEXT("NodeB reported"), HasNode(TEXT("NodeB")))
113 Вызывает TestEqual(TEXT("Edge count"), Structure.Edges.Num(), 1)
114 Если (Structure.Edges.Num() == 1)
116   Объявляет — const FPCGEdgeInfo& Edge = Structure.Edges[0];
117   Вызывает TestEqual(TEXT("Edge.SrcNode"), Edge.SrcNode, TEXT("NodeA"))
118   Вызывает TestEqual(TEXT("Edge.DestNode"), Edge.DestNode, TEXT("NodeB"))
119   Вызывает TestEqual(TEXT("Edge.SrcPin"), Edge.SrcPin, OutLabel.ToString())
120   Вызывает TestEqual(TEXT("Edge.DestPin"), Edge.DestPin, InLabel.ToString())
```

<a id="sym-334915"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80602::__anon477b21f80702::__anon477b21f80802

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 96 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80602::__anon477b21f80702::__anon477b21f80802()
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — [&]
97 Записывает в Structure значение UPCGToolset::GetGraphStructure(Graph)
```

<a id="sym-334916"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80602::__anon477b21f80702::__anon477b21f80902

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 106 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80602::__anon477b21f80702::__anon477b21f80902(const FString& Name)
```

Лямбда AST · строки 106–109

```
105 Захват лямбды — [&]
107 Возвращает Structure.Nodes.ContainsByPredicate( [&](const FPCGNodeInfo& Info) { return Info.Name == Name; })
```

<a id="sym-334917"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80602::__anon477b21f80702::__anon477b21f80902::__anon477b21f80a02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 108 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80602::__anon477b21f80702::__anon477b21f80902::__anon477b21f80a02(const FPCGNodeInfo& Info)
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — [&]
108 Возвращает Info.Name == Name
```

<a id="sym-334918"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80b02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 126 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80b02()
```

Лямбда AST · строки 126–151

```
125 Захват лямбды — [this]
127 Вызывает It(TEXT("adds a parameter to the graph's user-parameters bag"), [this]() { UPCGGraph* Graph = PCGToolsetTest::MakeTransientGraph(); FPCGParamDefinition Density; Density.Name = TEXT("Density"); Density.Type = EPCGMetadataTypes::Float; Density.Description = TEXT("density factor"); bool bSuccess = false; ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::SetGraphParams(Graph, {Density}); }); TestTrue(TEXT("SetGraphParams succeeded"), bSuccess); const FInstancedPropertyBag* Bag = Graph->GetUserParametersStruct(); if (TestNotNull(TEXT("Graph has a user-parameters bag"), Bag)) { TestNotNull(TEXT("Density param exists in bag"), Bag->FindPropertyDescByName(FName(TEXT("Density")))); } })
```

<a id="sym-334919"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80b02::__anon477b21f80c02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 128 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80b02::__anon477b21f80c02()
```

Лямбда AST · строки 128–149

```
127 Захват лямбды — [this]
129 Объявляет — UPCGGraph* Graph = PCGToolsetTest::MakeTransientGraph();
131 Объявляет — FPCGParamDefinition Density;
132 Записывает в Density.Name значение TEXT("Density")
133 Записывает в Density.Type значение EPCGMetadataTypes::Float
134 Записывает в Density.Description значение TEXT("density factor")
136 Объявляет — bool bSuccess = false;
137 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::SetGraphParams(Graph, {Density}); })
141 Вызывает TestTrue(TEXT("SetGraphParams succeeded"), bSuccess)
143 Объявляет — const FInstancedPropertyBag* Bag = Graph->GetUserParametersStruct();
144 Если (TestNotNull(TEXT("Graph has a user-parameters bag"), Bag))
146   Вызывает TestNotNull(TEXT("Density param exists in bag"), Bag->FindPropertyDescByName(FName(TEXT("Density"))))
```

<a id="sym-334920"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80b02::__anon477b21f80c02::__anon477b21f80d02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 138 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80b02::__anon477b21f80c02::__anon477b21f80d02()
```

Лямбда AST · строки 138–140

```
137 Захват лямбды — [&]
139 Записывает в bSuccess значение UPCGToolset::SetGraphParams(Graph, {Density})
```

<a id="sym-334921"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80e02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 154 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80e02()
```

Лямбда AST · строки 154–182

```
153 Захват лямбды — [this]
155 Вызывает It(TEXT("removes a parameter from the graph's user-parameters bag"), [this]() { UPCGGraph* Graph = PCGToolsetTest::MakeTransientGraph(); FPCGParamDefinition Density; Density.Name = TEXT("Density"); Density.Type = EPCGMetadataTypes::Float; ExceptionHandler->CaptureErrorsIn([&]() { UPCGToolset::SetGraphParams(Graph, {Density}); }); bool bRemoved = false; ExceptionHandler->CaptureErrorsIn([&]() { bRemoved = UPCGToolset::RemoveGraphParams(Graph, {FName(TEXT("Density"))}); }); TestTrue(TEXT("RemoveGraphParams succeeded"), bRemoved); const FInstancedPropertyBag* Bag = Graph->GetUserParametersStruct(); if (TestNotNull(TEXT("Graph has a user-parameters bag"), Bag)) { TestNull(TEXT("Density param removed from bag"), Bag->FindPropertyDescByName(FName(TEXT("Density")))); } })
```

<a id="sym-334922"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80e02::__anon477b21f80f02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 156 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80e02::__anon477b21f80f02()
```

Лямбда AST · строки 156–180

```
155 Захват лямбды — [this]
157 Объявляет — UPCGGraph* Graph = PCGToolsetTest::MakeTransientGraph();
159 Объявляет — FPCGParamDefinition Density;
160 Записывает в Density.Name значение TEXT("Density")
161 Записывает в Density.Type значение EPCGMetadataTypes::Float
162 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { UPCGToolset::SetGraphParams(Graph, {Density}); })
167 Объявляет — bool bRemoved = false;
168 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { bRemoved = UPCGToolset::RemoveGraphParams(Graph, {FName(TEXT("Density"))}); })
172 Вызывает TestTrue(TEXT("RemoveGraphParams succeeded"), bRemoved)
174 Объявляет — const FInstancedPropertyBag* Bag = Graph->GetUserParametersStruct();
175 Если (TestNotNull(TEXT("Graph has a user-parameters bag"), Bag))
177   Вызывает TestNull(TEXT("Density param removed from bag"), Bag->FindPropertyDescByName(FName(TEXT("Density"))))
```

<a id="sym-334923"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80e02::__anon477b21f80f02::__anon477b21f81002

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 163 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80e02::__anon477b21f80f02::__anon477b21f81002()
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — [&]
164 Вызывает UPCGToolset::SetGraphParams(Graph, {Density})
```

<a id="sym-334924"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80e02::__anon477b21f80f02::__anon477b21f81102

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 169 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f80e02::__anon477b21f80f02::__anon477b21f81102()
```

Лямбда AST · строки 169–171

```
168 Захват лямбды — [&]
170 Записывает в bRemoved значение UPCGToolset::RemoveGraphParams(Graph, {FName(TEXT("Density"))})
```

<a id="sym-334925"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f81202

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 185 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f81202()
```

Лямбда AST · строки 185–197

```
184 Захват лямбды — [this]
186 Вызывает It(TEXT("returns the graph name"), [this]() { UPCGGraph* Graph = PCGToolsetTest::MakeTransientGraph(TEXT("SchemaGraph")); FPCGGraphSchema Schema; ExceptionHandler->CaptureErrorsIn([&]() { Schema = UPCGToolset::GetGraphSchema(Graph); }); TestEqual(TEXT("Name"), Schema.Name, TEXT("SchemaGraph")); })
```

<a id="sym-334926"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f81202::__anon477b21f81302

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 187 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f81202::__anon477b21f81302()
```

Лямбда AST · строки 187–196

```
186 Захват лямбды — [this]
188 Объявляет — UPCGGraph* Graph = PCGToolsetTest::MakeTransientGraph(TEXT("SchemaGraph"));
190 Объявляет — FPCGGraphSchema Schema;
191 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { Schema = UPCGToolset::GetGraphSchema(Graph); })
195 Вызывает TestEqual(TEXT("Name"), Schema.Name, TEXT("SchemaGraph"))
```

<a id="sym-334927"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f81202::__anon477b21f81302::__anon477b21f81402

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 192 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f81202::__anon477b21f81302::__anon477b21f81402()
```

Лямбда AST · строки 192–194

```
191 Захват лямбды — [&]
193 Записывает в Schema значение UPCGToolset::GetGraphSchema(Graph)
```

<a id="sym-334928"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f81502

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 200 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f81502()
```

Лямбда AST · строки 200–213

```
199 Захват лямбды — [this]
201 Вызывает It(TEXT("returns the graph's description"), [this]() { UPCGGraph* Graph = PCGToolsetTest::MakeTransientGraph(); Graph->Description = FText::FromString(TEXT("hello-desc")); FString Description; ExceptionHandler->CaptureErrorsIn([&]() { Description = UPCGToolset::GetGraphDescription(Graph); }); TestEqual(TEXT("Description"), Description, TEXT("hello-desc")); })
```

<a id="sym-334929"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f81502::__anon477b21f81602

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 202 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f81502::__anon477b21f81602()
```

Лямбда AST · строки 202–212

```
201 Захват лямбды — [this]
203 Объявляет — UPCGGraph* Graph = PCGToolsetTest::MakeTransientGraph();
204 Записывает в Graph->Description значение FText::FromString(TEXT("hello-desc"))
206 Объявляет — FString Description;
207 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { Description = UPCGToolset::GetGraphDescription(Graph); })
211 Вызывает TestEqual(TEXT("Description"), Description, TEXT("hello-desc"))
```

<a id="sym-334930"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f81502::__anon477b21f81602::__anon477b21f81702

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 208 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f81502::__anon477b21f81602::__anon477b21f81702()
```

Лямбда AST · строки 208–210

```
207 Захват лямбды — [&]
209 Записывает в Description значение UPCGToolset::GetGraphDescription(Graph)
```

<a id="sym-334931"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f81802

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 216 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f81802()
```

Лямбда AST · строки 216–229

```
215 Захват лямбды — [this]
217 Вызывает It(TEXT("updates the graph description"), [this]() { UPCGGraph* Graph = PCGToolsetTest::MakeTransientGraph(); bool bSuccess = false; ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::SetGraphDescription(Graph, TEXT("hello")); }); TestTrue(TEXT("SetGraphDescription succeeded"), bSuccess); TestEqual(TEXT("Description applied"), Graph->Description.ToString(), TEXT("hello")); })
```

<a id="sym-334932"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f81802::__anon477b21f81902

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 218 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f81802::__anon477b21f81902()
```

Лямбда AST · строки 218–228

```
217 Захват лямбды — [this]
219 Объявляет — UPCGGraph* Graph = PCGToolsetTest::MakeTransientGraph();
221 Объявляет — bool bSuccess = false;
222 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::SetGraphDescription(Graph, TEXT("hello")); })
226 Вызывает TestTrue(TEXT("SetGraphDescription succeeded"), bSuccess)
227 Вызывает TestEqual(TEXT("Description applied"), Graph->Description.ToString(), TEXT("hello"))
```

<a id="sym-334933"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f81802::__anon477b21f81902::__anon477b21f81a02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 223 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f81802::__anon477b21f81902::__anon477b21f81a02()
```

Лямбда AST · строки 223–225

```
222 Захват лямбды — [&]
224 Записывает в bSuccess значение UPCGToolset::SetGraphDescription(Graph, TEXT("hello"))
```

<a id="sym-334934"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f81b02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 232 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f81b02()
```

Лямбда AST · строки 232–254

```
231 Захват лямбды — [this]
233 Вызывает It(TEXT("returns paths that resolve to UPCGGraph assets"), [this]() { TArray<FString> Subgraphs; ExceptionHandler->CaptureErrorsIn([&]() { Subgraphs = UPCGToolset::ListAvailableSubgraphs(); }); /* In a bare test environment the list is often empty; the loop earns its keep * when subgraphs are configured (CI with content, project-level test). */ const IAssetRegistry& Registry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get(); const FTopLevelAssetPath GraphClass = UPCGGraph::StaticClass()->GetClassPathName(); for (const FString& Path : Subgraphs) { const FAssetData Data = Registry.GetAssetByObjectPath(FSoftObjectPath(Path)); TestEqual(*FString::Printf(TEXT("'%s' asset class"), *Path), Data.AssetClassPath, GraphClass); } })
```

<a id="sym-334935"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f81b02::__anon477b21f81c02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 234 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f81b02::__anon477b21f81c02()
```

Лямбда AST · строки 234–253

```
233 Захват лямбды — [this]
235 Объявляет — TArray<FString> Subgraphs;
236 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { Subgraphs = UPCGToolset::ListAvailableSubgraphs(); })
244 Объявляет — const IAssetRegistry& Registry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
246 Объявляет — const FTopLevelAssetPath GraphClass = UPCGGraph::StaticClass()->GetClassPathName();
247 Перебор — for (const FString& Path : Subgraphs)
249   Объявляет — const FAssetData Data = Registry.GetAssetByObjectPath(FSoftObjectPath(Path));
250   Вызывает TestEqual(*FString::Printf(TEXT("'%s' asset class"), *Path), Data.AssetClassPath, GraphClass)
```

<a id="sym-334936"></a>

## PCG_TEST_EXCEPTION_HELPERS::__anon477b21f81b02::__anon477b21f81c02::__anon477b21f81d02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetGraphTest.cpp, строка 237 · function

```
PCG_TEST_EXCEPTION_HELPERS::__anon477b21f81b02::__anon477b21f81c02::__anon477b21f81d02()
```

Лямбда AST · строки 237–239

```
236 Захват лямбды — [&]
238 Записывает в Subgraphs значение UPCGToolset::ListAvailableSubgraphs()
```

<a id="sym-334937"></a>

## PCG_TEST_EXCEPTION_HELPERS

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 23 · prototype

```
FPCGToolsetNodesSpec,"AI.Toolsets.PCGToolset.Nodes",PCGToolsetTest::Flags PCG_TEST_EXCEPTION_HELPERS()
```

[Одноимённые определения макроса](macros.md#macro-1639)

<a id="sym-334938"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 26 · function

```
END_DEFINE_SPEC(FPCGToolsetNodesSpec)
```

Границы Ctags · строки 26–417

```
30 Вызывает BeforeEach([this]() { ExceptionHandler = MakeUnique<UE::ToolsetRegistry::FToolCallExceptionHandler>(); Graph.Reset(PCGToolsetTest::MakeTransientGraph()); })
36 Вызывает AfterEach([this]() { Graph.Reset(); if (ExceptionHandler.IsValid()) { ExpectNoException(); } })
45 Вызывает Describe(TEXT("AddNode"), [this]() { It(TEXT("adds a node of the requested native type and applies JsonParams"), [this]() { UPCGNode* Node = nullptr; ExceptionHandler->CaptureErrorsIn([&]() { Node = UPCGToolset::AddNode(Graph.Get(), NodesTestHelpers::TestNodeType, TEXT("N1"), TEXT("{\"NoiseMin\": 0.25, \"NoiseMax\": 0.75}")); }); if (!TestNotNull(TEXT("Node added"), Node)) { return; } TestTrue(TEXT("Graph contains node"), Graph->GetNodes().Contains(Node)); const UPCGAttributeNoiseSettings* Settings = Cast<UPCGAttributeNoiseSettings>(Node->GetSettings()); if (TestNotNull(TEXT("Attribute Noise settings"), Settings)) { TestEqual(TEXT("NoiseMin applied"), Settings->NoiseMin, 0.25f); TestEqual(TEXT("NoiseMax applied"), Settings->NoiseMax, 0.75f); } }); It(TEXT("rejects an unknown native type"), [this]() { AddExpectedErrorPlain(TEXT("does not exist")); UPCGNode* Node = nullptr; ExceptionHandler->CaptureErrorsIn([&]() { Node = UPCGToolset::AddNode(Graph.Get(), TEXT("NotARealNode"), TEXT("N1")); }); TestNull(TEXT("Unknown type yields no node"), Node); ExpectExceptionContains(TEXT("does not exist")); }); })
83 Вызывает Describe(TEXT("AddSubgraphNode"), [this]() { It(TEXT("wraps another UPCGGraph as a subgraph node"), [this]() { UPCGGraph* Sub = PCGToolsetTest::MakeTransientGraph(TEXT("SubGraph")); UPCGNode* Node = nullptr; ExceptionHandler->CaptureErrorsIn([&]() { Node = UPCGToolset::AddSubgraphNode(Graph.Get(), Sub, TEXT("S1")); }); if (TestNotNull(TEXT("Subgraph node added"), Node)) { TestTrue(TEXT("Graph contains subgraph node"), Graph->GetNodes().Contains(Node)); } }); })
100 Вызывает Describe(TEXT("UpdateNode"), [this]() { It(TEXT("updates the node title and applies JsonParams"), [this]() { UPCGSettings* IgnoredDefaults = nullptr; UPCGNode* Node = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredDefaults); if (!TestNotNull(TEXT("Seed node"), Node)) { return; } bool bSuccess = false; ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::UpdateNode(Node, TEXT("{\"NoiseMin\": 0.1, \"bClampResult\": true}"), TEXT("New Title")); }); TestTrue(TEXT("UpdateNode succeeded"), bSuccess); TestEqual(TEXT("Title applied"), Node->NodeTitle, FName(TEXT("New Title"))); const UPCGAttributeNoiseSettings* Settings = Cast<UPCGAttributeNoiseSettings>(Node->GetSettings()); if (TestNotNull(TEXT("Attribute Noise settings"), Settings)) { TestEqual(TEXT("NoiseMin applied"), Settings->NoiseMin, 0.1f); TestTrue(TEXT("bClampResult applied"), Settings->bClampResult); } }); It(TEXT("rejects malformed JsonParams"), [this]() { AddExpectedErrorPlain(TEXT("Could not set params on node")); UPCGSettings* IgnoredDefaults = nullptr; UPCGNode* Node = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredDefaults); if (!TestNotNull(TEXT("Seed node"), Node)) { return; } bool bSuccess = true; ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::UpdateNode(Node, TEXT("{not json"), TEXT("")); }); TestFalse(TEXT("UpdateNode rejects malformed JSON"), bSuccess); ExpectException(); }); It(TEXT("rejects valid JSON that names a non-existent setting"), [this]() { /* Two errors fire: SetObjectProperties raises naming the unknown key, then * UpdateNode wraps with its own "Could not set params on node" message. */ AddExpectedErrorPlain(TEXT("could not be set")); AddExpectedErrorPlain(TEXT("Could not set params on node")); UPCGSettings* IgnoredDefaults = nullptr; UPCGNode* Node = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredDefaults); if (!TestNotNull(TEXT("Seed node"), Node)) { return; } bool bSuccess = true; ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::UpdateNode(Node, TEXT("{\"NotARealSetting\": 42}"), TEXT("")); }); TestFalse(TEXT("UpdateNode rejects unknown setting name"), bSuccess); ExpectExceptionContains(TEXT("NotARealSetting")); }); })
173 Вызывает Describe(TEXT("SetNodeComment"), [this]() { It(TEXT("sets the comment text on the node"), [this]() { UPCGSettings* IgnoredDefaults = nullptr; UPCGNode* Node = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredDefaults); if (!TestNotNull(TEXT("Seed node"), Node)) { return; } bool bSuccess = false; ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::SetNodeComment(Node, TEXT("hi")); }); TestTrue(TEXT("SetNodeComment succeeded"), bSuccess); TestEqual(TEXT("Comment applied"), Node->NodeComment, TEXT("hi")); }); })
194 Вызывает Describe(TEXT("GetNodeInfo"), [this]() { It(TEXT("returns the node's name"), [this]() { UPCGSettings* IgnoredDefaults = nullptr; UPCGNode* Node = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredDefaults); if (!TestNotNull(TEXT("Seed node"), Node)) { return; } Node->Rename(TEXT("N1")); FPCGNodeInfo Info; ExceptionHandler->CaptureErrorsIn([&]() { Info = UPCGToolset::GetNodeInfo(Node); }); TestEqual(TEXT("Node name"), Info.Name, TEXT("N1")); }); })
215 Вызывает Describe(TEXT("RepositionNode"), [this]() { It(TEXT("updates the node position"), [this]() { UPCGSettings* IgnoredDefaults = nullptr; UPCGNode* Node = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredDefaults); if (!TestNotNull(TEXT("Seed node"), Node)) { return; } bool bSuccess = false; ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::RepositionNode(Node, 7, 11); }); TestTrue(TEXT("RepositionNode succeeded"), bSuccess); int32 X = 0, Y = 0; Node->GetNodePosition(X, Y); TestEqual(TEXT("Position X"), X, 7); TestEqual(TEXT("Position Y"), Y, 11); }); })
240 Вызывает Describe(TEXT("RemoveNode"), [this]() { It(TEXT("removes the node from the graph"), [this]() { UPCGSettings* IgnoredDefaults = nullptr; UPCGNode* Node = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredDefaults); if (!TestNotNull(TEXT("Seed node"), Node)) { return; } bool bRemoved = false; ExceptionHandler->CaptureErrorsIn([&]() { bRemoved = UPCGToolset::RemoveNode(Graph.Get(), Node); }); TestTrue(TEXT("RemoveNode succeeded"), bRemoved); TestFalse(TEXT("Graph no longer contains the node"), Graph->GetNodes().Contains(Node)); }); It(TEXT("rejects a node from a different graph"), [this]() { AddExpectedErrorPlain(TEXT("should belong to the Graph")); UPCGGraph* OtherGraph = PCGToolsetTest::MakeTransientGraph(); UPCGSettings* IgnoredDefaults = nullptr; UPCGNode* Foreign = OtherGraph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredDefaults); if (!TestNotNull(TEXT("Foreign node added"), Foreign)) { return; } bool bRemoved = true; ExceptionHandler->CaptureErrorsIn([&]() { bRemoved = UPCGToolset::RemoveNode(Graph.Get(), Foreign); }); TestFalse(TEXT("RemoveNode rejects cross-graph node"), bRemoved); ExpectExceptionContains(TEXT("should belong to the Graph")); TestTrue(TEXT("Foreign node still on its own graph"), OtherGraph->GetNodes().Contains(Foreign)); }); })
283 Вызывает Describe(TEXT("ConnectNodePins / DisconnectNodePins"), [this]() { It(TEXT("connects then disconnects a self-compatible node pair"), [this]() { UPCGSettings* IgnoredA = nullptr; UPCGSettings* IgnoredB = nullptr; UPCGNode* From = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredA); UPCGNode* To = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredB); if (!TestNotNull(TEXT("From added"), From) || !TestNotNull(TEXT("To added"), To)) { return; } TArray<FPCGPinProperties> Outputs = From->OutputPinProperties(); TArray<FPCGPinProperties> Inputs = To->InputPinProperties(); if (!TestTrue(TEXT("From has output pins"), Outputs.Num() > 0) || !TestTrue(TEXT("To has input pins"), Inputs.Num() > 0)) { return; } const FString OutLabel = Outputs[0].Label.ToString(); const FString InLabel = Inputs[0].Label.ToString(); ExceptionHandler->CaptureErrorsIn([&]() { UPCGToolset::ConnectNodePins(From, OutLabel, To, InLabel); }); const UPCGPin* DestPin = To->GetInputPin(Inputs[0].Label); TestTrue(TEXT("Destination pin reports connected after Connect"), DestPin && DestPin->IsConnected()); bool bDisconnected = false; ExceptionHandler->CaptureErrorsIn([&]() { bDisconnected = UPCGToolset::DisconnectNodePins(From, OutLabel, To, InLabel); }); TestTrue(TEXT("DisconnectNodePins succeeded"), bDisconnected); TestFalse(TEXT("Destination pin no longer connected after Disconnect"), DestPin && DestPin->IsConnected()); }); It(TEXT("rejects connecting nodes that live on different graphs"), [this]() { AddExpectedErrorPlain(TEXT("should belong to the same graph")); UPCGGraph* OtherGraph = PCGToolsetTest::MakeTransientGraph(); UPCGSettings* IgnoredA = nullptr; UPCGSettings* IgnoredB = nullptr; UPCGNode* From = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredA); UPCGNode* To = OtherGraph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredB); if (!TestNotNull(TEXT("From added"), From) || !TestNotNull(TEXT("To added"), To)) { return; } TArray<UPCGNode*> Added; ExceptionHandler->CaptureErrorsIn([&]() { Added = UPCGToolset::ConnectNodePins(From, From->OutputPinProperties()[0].Label.ToString(), To, To->InputPinProperties()[0].Label.ToString()); }); TestEqual(TEXT("ConnectNodePins returns no nodes"), Added.Num(), 0); ExpectExceptionContains(TEXT("should belong to the same graph")); }); })
350 Вызывает Describe(TEXT("ListNativeNodes"), [this]() { It(TEXT("returns names that resolve to non-null PCG settings classes"), [this]() { TArray<FString> Nodes; ExceptionHandler->CaptureErrorsIn([&]() { Nodes = UPCGToolset::ListNativeNodes(/*bCommonOnly=*/true); }); const TMap<FName, UPCGSettings*>& Map = PCGToolsetLibrary::Graph::GetNodeNameToSettingsMap(); for (const FString& Name : Nodes) { UPCGSettings* const* Found = Map.Find(FName(*Name)); if (TestNotNull(*FString::Printf(TEXT("'%s' present in node map"), *Name), Found)) { TestNotNull(*FString::Printf(TEXT("'%s' settings non-null"), *Name), *Found); } } }); It(TEXT("with bCommonOnly=false returns the entire registry"), [this]() { TArray<FString> Common, All; ExceptionHandler->CaptureErrorsIn([&]() { Common = UPCGToolset::ListNativeNodes(/*bCommonOnly=*/true); All = UPCGToolset::ListNativeNodes(/*bCommonOnly=*/false); }); const TMap<FName, UPCGSettings*>& Map = PCGToolsetLibrary::Graph::GetNodeNameToSettingsMap(); TestEqual(TEXT("All-list size matches registry size"), All.Num(), Map.Num()); TestTrue(TEXT("All-list strictly larger than common-list"), All.Num() > Common.Num()); for (const FString& Name : Common) { TestTrue(*FString::Printf(TEXT("Common node '%s' also in full list"), *Name), All.Contains(Name)); } }); })
393 Вызывает Describe(TEXT("GetNativeNodeSchema"), [this]() { It(TEXT("returns the requested node's name"), [this]() { FPCGNativeNodeSchema Schema; ExceptionHandler->CaptureErrorsIn([&]() { Schema = UPCGToolset::GetNativeNodeSchema(NodesTestHelpers::TestNodeType); }); TestEqual(TEXT("Schema name"), Schema.Name, FString(NodesTestHelpers::TestNodeType)); }); It(TEXT("rejects an unknown node type"), [this]() { AddExpectedErrorPlain(TEXT("not in available nodes")); FPCGNativeNodeSchema Schema; ExceptionHandler->CaptureErrorsIn([&]() { Schema = UPCGToolset::GetNativeNodeSchema(TEXT("NotARealNode")); }); TestEqual(TEXT("Unknown name yields empty schema"), Schema.Name, FString()); ExpectExceptionContains(TEXT("not in available nodes")); }); })
```

<a id="sym-334939"></a>

## END_DEFINE_SPEC::__anon45350abf0102

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 31 · function

```
END_DEFINE_SPEC::__anon45350abf0102()
```

Лямбда AST · строки 31–34

```
30 Захват лямбды — [this]
32 Записывает в ExceptionHandler значение MakeUnique<UE::ToolsetRegistry::FToolCallExceptionHandler>()
33 Вызывает Graph.Reset(PCGToolsetTest::MakeTransientGraph())
```

<a id="sym-334940"></a>

## END_DEFINE_SPEC::__anon45350abf0202

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 37 · function

```
END_DEFINE_SPEC::__anon45350abf0202()
```

Лямбда AST · строки 37–43

```
36 Захват лямбды — [this]
38 Вызывает Graph.Reset()
39 Если (ExceptionHandler.IsValid())
41   Вызывает ExpectNoException()
```

<a id="sym-334941"></a>

## END_DEFINE_SPEC::__anon45350abf0302

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 46 · function

```
END_DEFINE_SPEC::__anon45350abf0302()
```

Лямбда AST · строки 46–81

```
45 Захват лямбды — [this]
47 Вызывает It(TEXT("adds a node of the requested native type and applies JsonParams"), [this]() { UPCGNode* Node = nullptr; ExceptionHandler->CaptureErrorsIn([&]() { Node = UPCGToolset::AddNode(Graph.Get(), NodesTestHelpers::TestNodeType, TEXT("N1"), TEXT("{\"NoiseMin\": 0.25, \"NoiseMax\": 0.75}")); }); if (!TestNotNull(TEXT("Node added"), Node)) { return; } TestTrue(TEXT("Graph contains node"), Graph->GetNodes().Contains(Node)); const UPCGAttributeNoiseSettings* Settings = Cast<UPCGAttributeNoiseSettings>(Node->GetSettings()); if (TestNotNull(TEXT("Attribute Noise settings"), Settings)) { TestEqual(TEXT("NoiseMin applied"), Settings->NoiseMin, 0.25f); TestEqual(TEXT("NoiseMax applied"), Settings->NoiseMax, 0.75f); } })
70 Вызывает It(TEXT("rejects an unknown native type"), [this]() { AddExpectedErrorPlain(TEXT("does not exist")); UPCGNode* Node = nullptr; ExceptionHandler->CaptureErrorsIn([&]() { Node = UPCGToolset::AddNode(Graph.Get(), TEXT("NotARealNode"), TEXT("N1")); }); TestNull(TEXT("Unknown type yields no node"), Node); ExpectExceptionContains(TEXT("does not exist")); })
```

<a id="sym-334942"></a>

## END_DEFINE_SPEC::__anon45350abf0302::__anon45350abf0402

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 48 · function

```
END_DEFINE_SPEC::__anon45350abf0302::__anon45350abf0402()
```

Лямбда AST · строки 48–68

```
47 Захват лямбды — [this]
49 Объявляет — UPCGNode* Node = nullptr;
50 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { Node = UPCGToolset::AddNode(Graph.Get(), NodesTestHelpers::TestNodeType, TEXT("N1"), TEXT("{\"NoiseMin\": 0.25, \"NoiseMax\": 0.75}")); })
55 Если (!TestNotNull(TEXT("Node added"), Node))
57   Завершает вызов без значения
59 Вызывает TestTrue(TEXT("Graph contains node"), Graph->GetNodes().Contains(Node))
61 Объявляет — const UPCGAttributeNoiseSettings* Settings = Cast<UPCGAttributeNoiseSettings>(Node->GetSettings());
63 Если (TestNotNull(TEXT("Attribute Noise settings"), Settings))
65   Вызывает TestEqual(TEXT("NoiseMin applied"), Settings->NoiseMin, 0.25f)
66   Вызывает TestEqual(TEXT("NoiseMax applied"), Settings->NoiseMax, 0.75f)
```

<a id="sym-334943"></a>

## END_DEFINE_SPEC::__anon45350abf0302::__anon45350abf0402::__anon45350abf0502

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 51 · function

```
END_DEFINE_SPEC::__anon45350abf0302::__anon45350abf0402::__anon45350abf0502()
```

Лямбда AST · строки 51–54

```
50 Захват лямбды — [&]
52 Записывает в Node значение UPCGToolset::AddNode(Graph.Get(), NodesTestHelpers::TestNodeType, TEXT("N1"), TEXT("{\"NoiseMin\": 0.25, \"NoiseMax\": 0.75}"))
```

<a id="sym-334944"></a>

## END_DEFINE_SPEC::__anon45350abf0302::__anon45350abf0602

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 71 · function

```
END_DEFINE_SPEC::__anon45350abf0302::__anon45350abf0602()
```

Лямбда AST · строки 71–80

```
70 Захват лямбды — [this]
72 Вызывает AddExpectedErrorPlain(TEXT("does not exist"))
73 Объявляет — UPCGNode* Node = nullptr;
74 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { Node = UPCGToolset::AddNode(Graph.Get(), TEXT("NotARealNode"), TEXT("N1")); })
78 Вызывает TestNull(TEXT("Unknown type yields no node"), Node)
79 Вызывает ExpectExceptionContains(TEXT("does not exist"))
```

<a id="sym-334945"></a>

## END_DEFINE_SPEC::__anon45350abf0302::__anon45350abf0602::__anon45350abf0702

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 75 · function

```
END_DEFINE_SPEC::__anon45350abf0302::__anon45350abf0602::__anon45350abf0702()
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [&]
76 Записывает в Node значение UPCGToolset::AddNode(Graph.Get(), TEXT("NotARealNode"), TEXT("N1"))
```

<a id="sym-334946"></a>

## END_DEFINE_SPEC::__anon45350abf0802

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 84 · function

```
END_DEFINE_SPEC::__anon45350abf0802()
```

Лямбда AST · строки 84–98

```
83 Захват лямбды — [this]
85 Вызывает It(TEXT("wraps another UPCGGraph as a subgraph node"), [this]() { UPCGGraph* Sub = PCGToolsetTest::MakeTransientGraph(TEXT("SubGraph")); UPCGNode* Node = nullptr; ExceptionHandler->CaptureErrorsIn([&]() { Node = UPCGToolset::AddSubgraphNode(Graph.Get(), Sub, TEXT("S1")); }); if (TestNotNull(TEXT("Subgraph node added"), Node)) { TestTrue(TEXT("Graph contains subgraph node"), Graph->GetNodes().Contains(Node)); } })
```

<a id="sym-334947"></a>

## END_DEFINE_SPEC::__anon45350abf0802::__anon45350abf0902

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 86 · function

```
END_DEFINE_SPEC::__anon45350abf0802::__anon45350abf0902()
```

Лямбда AST · строки 86–97

```
85 Захват лямбды — [this]
87 Объявляет — UPCGGraph* Sub = PCGToolsetTest::MakeTransientGraph(TEXT("SubGraph"));
88 Объявляет — UPCGNode* Node = nullptr;
89 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { Node = UPCGToolset::AddSubgraphNode(Graph.Get(), Sub, TEXT("S1")); })
93 Если (TestNotNull(TEXT("Subgraph node added"), Node))
95   Вызывает TestTrue(TEXT("Graph contains subgraph node"), Graph->GetNodes().Contains(Node))
```

<a id="sym-334948"></a>

## END_DEFINE_SPEC::__anon45350abf0802::__anon45350abf0902::__anon45350abf0a02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 90 · function

```
END_DEFINE_SPEC::__anon45350abf0802::__anon45350abf0902::__anon45350abf0a02()
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [&]
91 Записывает в Node значение UPCGToolset::AddSubgraphNode(Graph.Get(), Sub, TEXT("S1"))
```

<a id="sym-334949"></a>

## END_DEFINE_SPEC::__anon45350abf0b02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 101 · function

```
END_DEFINE_SPEC::__anon45350abf0b02()
```

Лямбда AST · строки 101–171

```
100 Захват лямбды — [this]
102 Вызывает It(TEXT("updates the node title and applies JsonParams"), [this]() { UPCGSettings* IgnoredDefaults = nullptr; UPCGNode* Node = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredDefaults); if (!TestNotNull(TEXT("Seed node"), Node)) { return; } bool bSuccess = false; ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::UpdateNode(Node, TEXT("{\"NoiseMin\": 0.1, \"bClampResult\": true}"), TEXT("New Title")); }); TestTrue(TEXT("UpdateNode succeeded"), bSuccess); TestEqual(TEXT("Title applied"), Node->NodeTitle, FName(TEXT("New Title"))); const UPCGAttributeNoiseSettings* Settings = Cast<UPCGAttributeNoiseSettings>(Node->GetSettings()); if (TestNotNull(TEXT("Attribute Noise settings"), Settings)) { TestEqual(TEXT("NoiseMin applied"), Settings->NoiseMin, 0.1f); TestTrue(TEXT("bClampResult applied"), Settings->bClampResult); } })
129 Вызывает It(TEXT("rejects malformed JsonParams"), [this]() { AddExpectedErrorPlain(TEXT("Could not set params on node")); UPCGSettings* IgnoredDefaults = nullptr; UPCGNode* Node = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredDefaults); if (!TestNotNull(TEXT("Seed node"), Node)) { return; } bool bSuccess = true; ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::UpdateNode(Node, TEXT("{not json"), TEXT("")); }); TestFalse(TEXT("UpdateNode rejects malformed JSON"), bSuccess); ExpectException(); })
148 Вызывает It(TEXT("rejects valid JSON that names a non-existent setting"), [this]() { /* Two errors fire: SetObjectProperties raises naming the unknown key, then * UpdateNode wraps with its own "Could not set params on node" message. */ AddExpectedErrorPlain(TEXT("could not be set")); AddExpectedErrorPlain(TEXT("Could not set params on node")); UPCGSettings* IgnoredDefaults = nullptr; UPCGNode* Node = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredDefaults); if (!TestNotNull(TEXT("Seed node"), Node)) { return; } bool bSuccess = true; ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::UpdateNode(Node, TEXT("{\"NotARealSetting\": 42}"), TEXT("")); }); TestFalse(TEXT("UpdateNode rejects unknown setting name"), bSuccess); ExpectExceptionContains(TEXT("NotARealSetting")); })
```

<a id="sym-334950"></a>

## END_DEFINE_SPEC::__anon45350abf0b02::__anon45350abf0c02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 103 · function

```
END_DEFINE_SPEC::__anon45350abf0b02::__anon45350abf0c02()
```

Лямбда AST · строки 103–127

```
102 Захват лямбды — [this]
104 Объявляет — UPCGSettings* IgnoredDefaults = nullptr;
105 Объявляет — UPCGNode* Node = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredDefaults);
106 Если (!TestNotNull(TEXT("Seed node"), Node))
108   Завершает вызов без значения
111 Объявляет — bool bSuccess = false;
112 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::UpdateNode(Node, TEXT("{\"NoiseMin\": 0.1, \"bClampResult\": true}"), TEXT("New Title")); })
117 Вызывает TestTrue(TEXT("UpdateNode succeeded"), bSuccess)
118 Вызывает TestEqual(TEXT("Title applied"), Node->NodeTitle, FName(TEXT("New Title")))
120 Объявляет — const UPCGAttributeNoiseSettings* Settings = Cast<UPCGAttributeNoiseSettings>(Node->GetSettings());
122 Если (TestNotNull(TEXT("Attribute Noise settings"), Settings))
124   Вызывает TestEqual(TEXT("NoiseMin applied"), Settings->NoiseMin, 0.1f)
125   Вызывает TestTrue(TEXT("bClampResult applied"), Settings->bClampResult)
```

<a id="sym-334951"></a>

## END_DEFINE_SPEC::__anon45350abf0b02::__anon45350abf0c02::__anon45350abf0d02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 113 · function

```
END_DEFINE_SPEC::__anon45350abf0b02::__anon45350abf0c02::__anon45350abf0d02()
```

Лямбда AST · строки 113–116

```
112 Захват лямбды — [&]
114 Записывает в bSuccess значение UPCGToolset::UpdateNode(Node, TEXT("{\"NoiseMin\": 0.1, \"bClampResult\": true}"), TEXT("New Title"))
```

<a id="sym-334952"></a>

## END_DEFINE_SPEC::__anon45350abf0b02::__anon45350abf0e02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 130 · function

```
END_DEFINE_SPEC::__anon45350abf0b02::__anon45350abf0e02()
```

Лямбда AST · строки 130–146

```
129 Захват лямбды — [this]
131 Вызывает AddExpectedErrorPlain(TEXT("Could not set params on node"))
132 Объявляет — UPCGSettings* IgnoredDefaults = nullptr;
133 Объявляет — UPCGNode* Node = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredDefaults);
134 Если (!TestNotNull(TEXT("Seed node"), Node))
136   Завершает вызов без значения
139 Объявляет — bool bSuccess = true;
140 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::UpdateNode(Node, TEXT("{not json"), TEXT("")); })
144 Вызывает TestFalse(TEXT("UpdateNode rejects malformed JSON"), bSuccess)
145 Вызывает ExpectException()
```

<a id="sym-334953"></a>

## END_DEFINE_SPEC::__anon45350abf0b02::__anon45350abf0e02::__anon45350abf0f02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 141 · function

```
END_DEFINE_SPEC::__anon45350abf0b02::__anon45350abf0e02::__anon45350abf0f02()
```

Лямбда AST · строки 141–143

```
140 Захват лямбды — [&]
142 Записывает в bSuccess значение UPCGToolset::UpdateNode(Node, TEXT("{not json"), TEXT(""))
```

<a id="sym-334954"></a>

## END_DEFINE_SPEC::__anon45350abf0b02::__anon45350abf1002

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 149 · function

```
END_DEFINE_SPEC::__anon45350abf0b02::__anon45350abf1002()
```

Лямбда AST · строки 149–170

```
148 Захват лямбды — [this]
153 Вызывает AddExpectedErrorPlain(TEXT("could not be set"))
154 Вызывает AddExpectedErrorPlain(TEXT("Could not set params on node"))
155 Объявляет — UPCGSettings* IgnoredDefaults = nullptr;
156 Объявляет — UPCGNode* Node = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredDefaults);
157 Если (!TestNotNull(TEXT("Seed node"), Node))
159   Завершает вызов без значения
162 Объявляет — bool bSuccess = true;
163 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::UpdateNode(Node, TEXT("{\"NotARealSetting\": 42}"), TEXT("")); })
168 Вызывает TestFalse(TEXT("UpdateNode rejects unknown setting name"), bSuccess)
169 Вызывает ExpectExceptionContains(TEXT("NotARealSetting"))
```

<a id="sym-334955"></a>

## END_DEFINE_SPEC::__anon45350abf0b02::__anon45350abf1002::__anon45350abf1102

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 164 · function

```
END_DEFINE_SPEC::__anon45350abf0b02::__anon45350abf1002::__anon45350abf1102()
```

Лямбда AST · строки 164–167

```
163 Захват лямбды — [&]
165 Записывает в bSuccess значение UPCGToolset::UpdateNode(Node, TEXT("{\"NotARealSetting\": 42}"), TEXT(""))
```

<a id="sym-334956"></a>

## END_DEFINE_SPEC::__anon45350abf1202

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 174 · function

```
END_DEFINE_SPEC::__anon45350abf1202()
```

Лямбда AST · строки 174–192

```
173 Захват лямбды — [this]
175 Вызывает It(TEXT("sets the comment text on the node"), [this]() { UPCGSettings* IgnoredDefaults = nullptr; UPCGNode* Node = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredDefaults); if (!TestNotNull(TEXT("Seed node"), Node)) { return; } bool bSuccess = false; ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::SetNodeComment(Node, TEXT("hi")); }); TestTrue(TEXT("SetNodeComment succeeded"), bSuccess); TestEqual(TEXT("Comment applied"), Node->NodeComment, TEXT("hi")); })
```

<a id="sym-334957"></a>

## END_DEFINE_SPEC::__anon45350abf1202::__anon45350abf1302

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 176 · function

```
END_DEFINE_SPEC::__anon45350abf1202::__anon45350abf1302()
```

Лямбда AST · строки 176–191

```
175 Захват лямбды — [this]
177 Объявляет — UPCGSettings* IgnoredDefaults = nullptr;
178 Объявляет — UPCGNode* Node = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredDefaults);
179 Если (!TestNotNull(TEXT("Seed node"), Node))
181   Завершает вызов без значения
184 Объявляет — bool bSuccess = false;
185 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::SetNodeComment(Node, TEXT("hi")); })
189 Вызывает TestTrue(TEXT("SetNodeComment succeeded"), bSuccess)
190 Вызывает TestEqual(TEXT("Comment applied"), Node->NodeComment, TEXT("hi"))
```

<a id="sym-334958"></a>

## END_DEFINE_SPEC::__anon45350abf1202::__anon45350abf1302::__anon45350abf1402

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 186 · function

```
END_DEFINE_SPEC::__anon45350abf1202::__anon45350abf1302::__anon45350abf1402()
```

Лямбда AST · строки 186–188

```
185 Захват лямбды — [&]
187 Записывает в bSuccess значение UPCGToolset::SetNodeComment(Node, TEXT("hi"))
```

<a id="sym-334959"></a>

## END_DEFINE_SPEC::__anon45350abf1502

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 195 · function

```
END_DEFINE_SPEC::__anon45350abf1502()
```

Лямбда AST · строки 195–213

```
194 Захват лямбды — [this]
196 Вызывает It(TEXT("returns the node's name"), [this]() { UPCGSettings* IgnoredDefaults = nullptr; UPCGNode* Node = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredDefaults); if (!TestNotNull(TEXT("Seed node"), Node)) { return; } Node->Rename(TEXT("N1")); FPCGNodeInfo Info; ExceptionHandler->CaptureErrorsIn([&]() { Info = UPCGToolset::GetNodeInfo(Node); }); TestEqual(TEXT("Node name"), Info.Name, TEXT("N1")); })
```

<a id="sym-334960"></a>

## END_DEFINE_SPEC::__anon45350abf1502::__anon45350abf1602

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 197 · function

```
END_DEFINE_SPEC::__anon45350abf1502::__anon45350abf1602()
```

Лямбда AST · строки 197–212

```
196 Захват лямбды — [this]
198 Объявляет — UPCGSettings* IgnoredDefaults = nullptr;
199 Объявляет — UPCGNode* Node = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredDefaults);
200 Если (!TestNotNull(TEXT("Seed node"), Node))
202   Завершает вызов без значения
204 Вызывает Node->Rename(TEXT("N1"))
206 Объявляет — FPCGNodeInfo Info;
207 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { Info = UPCGToolset::GetNodeInfo(Node); })
211 Вызывает TestEqual(TEXT("Node name"), Info.Name, TEXT("N1"))
```

<a id="sym-334961"></a>

## END_DEFINE_SPEC::__anon45350abf1502::__anon45350abf1602::__anon45350abf1702

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 208 · function

```
END_DEFINE_SPEC::__anon45350abf1502::__anon45350abf1602::__anon45350abf1702()
```

Лямбда AST · строки 208–210

```
207 Захват лямбды — [&]
209 Записывает в Info значение UPCGToolset::GetNodeInfo(Node)
```

<a id="sym-334962"></a>

## END_DEFINE_SPEC::__anon45350abf1802

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 216 · function

```
END_DEFINE_SPEC::__anon45350abf1802()
```

Лямбда AST · строки 216–238

```
215 Захват лямбды — [this]
217 Вызывает It(TEXT("updates the node position"), [this]() { UPCGSettings* IgnoredDefaults = nullptr; UPCGNode* Node = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredDefaults); if (!TestNotNull(TEXT("Seed node"), Node)) { return; } bool bSuccess = false; ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::RepositionNode(Node, 7, 11); }); TestTrue(TEXT("RepositionNode succeeded"), bSuccess); int32 X = 0, Y = 0; Node->GetNodePosition(X, Y); TestEqual(TEXT("Position X"), X, 7); TestEqual(TEXT("Position Y"), Y, 11); })
```

<a id="sym-334963"></a>

## END_DEFINE_SPEC::__anon45350abf1802::__anon45350abf1902

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 218 · function

```
END_DEFINE_SPEC::__anon45350abf1802::__anon45350abf1902()
```

Лямбда AST · строки 218–237

```
217 Захват лямбды — [this]
219 Объявляет — UPCGSettings* IgnoredDefaults = nullptr;
220 Объявляет — UPCGNode* Node = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredDefaults);
221 Если (!TestNotNull(TEXT("Seed node"), Node))
223   Завершает вызов без значения
226 Объявляет — bool bSuccess = false;
227 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { bSuccess = UPCGToolset::RepositionNode(Node, 7, 11); })
231 Вызывает TestTrue(TEXT("RepositionNode succeeded"), bSuccess)
233 Объявляет — int32 X = 0, Y = 0;
234 Вызывает Node->GetNodePosition(X, Y)
235 Вызывает TestEqual(TEXT("Position X"), X, 7)
236 Вызывает TestEqual(TEXT("Position Y"), Y, 11)
```

<a id="sym-334964"></a>

## END_DEFINE_SPEC::__anon45350abf1802::__anon45350abf1902::__anon45350abf1a02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 228 · function

```
END_DEFINE_SPEC::__anon45350abf1802::__anon45350abf1902::__anon45350abf1a02()
```

Лямбда AST · строки 228–230

```
227 Захват лямбды — [&]
229 Записывает в bSuccess значение UPCGToolset::RepositionNode(Node, 7, 11)
```

<a id="sym-334965"></a>

## END_DEFINE_SPEC::__anon45350abf1b02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 241 · function

```
END_DEFINE_SPEC::__anon45350abf1b02()
```

Лямбда AST · строки 241–281

```
240 Захват лямбды — [this]
242 Вызывает It(TEXT("removes the node from the graph"), [this]() { UPCGSettings* IgnoredDefaults = nullptr; UPCGNode* Node = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredDefaults); if (!TestNotNull(TEXT("Seed node"), Node)) { return; } bool bRemoved = false; ExceptionHandler->CaptureErrorsIn([&]() { bRemoved = UPCGToolset::RemoveNode(Graph.Get(), Node); }); TestTrue(TEXT("RemoveNode succeeded"), bRemoved); TestFalse(TEXT("Graph no longer contains the node"), Graph->GetNodes().Contains(Node)); })
260 Вызывает It(TEXT("rejects a node from a different graph"), [this]() { AddExpectedErrorPlain(TEXT("should belong to the Graph")); UPCGGraph* OtherGraph = PCGToolsetTest::MakeTransientGraph(); UPCGSettings* IgnoredDefaults = nullptr; UPCGNode* Foreign = OtherGraph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredDefaults); if (!TestNotNull(TEXT("Foreign node added"), Foreign)) { return; } bool bRemoved = true; ExceptionHandler->CaptureErrorsIn([&]() { bRemoved = UPCGToolset::RemoveNode(Graph.Get(), Foreign); }); TestFalse(TEXT("RemoveNode rejects cross-graph node"), bRemoved); ExpectExceptionContains(TEXT("should belong to the Graph")); TestTrue(TEXT("Foreign node still on its own graph"), OtherGraph->GetNodes().Contains(Foreign)); })
```

<a id="sym-334966"></a>

## END_DEFINE_SPEC::__anon45350abf1b02::__anon45350abf1c02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 243 · function

```
END_DEFINE_SPEC::__anon45350abf1b02::__anon45350abf1c02()
```

Лямбда AST · строки 243–258

```
242 Захват лямбды — [this]
244 Объявляет — UPCGSettings* IgnoredDefaults = nullptr;
245 Объявляет — UPCGNode* Node = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredDefaults);
246 Если (!TestNotNull(TEXT("Seed node"), Node))
248   Завершает вызов без значения
251 Объявляет — bool bRemoved = false;
252 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { bRemoved = UPCGToolset::RemoveNode(Graph.Get(), Node); })
256 Вызывает TestTrue(TEXT("RemoveNode succeeded"), bRemoved)
257 Вызывает TestFalse(TEXT("Graph no longer contains the node"), Graph->GetNodes().Contains(Node))
```

<a id="sym-334967"></a>

## END_DEFINE_SPEC::__anon45350abf1b02::__anon45350abf1c02::__anon45350abf1d02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 253 · function

```
END_DEFINE_SPEC::__anon45350abf1b02::__anon45350abf1c02::__anon45350abf1d02()
```

Лямбда AST · строки 253–255

```
252 Захват лямбды — [&]
254 Записывает в bRemoved значение UPCGToolset::RemoveNode(Graph.Get(), Node)
```

<a id="sym-334968"></a>

## END_DEFINE_SPEC::__anon45350abf1b02::__anon45350abf1e02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 261 · function

```
END_DEFINE_SPEC::__anon45350abf1b02::__anon45350abf1e02()
```

Лямбда AST · строки 261–280

```
260 Захват лямбды — [this]
262 Вызывает AddExpectedErrorPlain(TEXT("should belong to the Graph"))
263 Объявляет — UPCGGraph* OtherGraph = PCGToolsetTest::MakeTransientGraph();
264 Объявляет — UPCGSettings* IgnoredDefaults = nullptr;
265 Объявляет — UPCGNode* Foreign = OtherGraph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredDefaults);
266 Если (!TestNotNull(TEXT("Foreign node added"), Foreign))
268   Завершает вызов без значения
271 Объявляет — bool bRemoved = true;
272 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { bRemoved = UPCGToolset::RemoveNode(Graph.Get(), Foreign); })
276 Вызывает TestFalse(TEXT("RemoveNode rejects cross-graph node"), bRemoved)
277 Вызывает ExpectExceptionContains(TEXT("should belong to the Graph"))
278 Вызывает TestTrue(TEXT("Foreign node still on its own graph"), OtherGraph->GetNodes().Contains(Foreign))
```

<a id="sym-334969"></a>

## END_DEFINE_SPEC::__anon45350abf1b02::__anon45350abf1e02::__anon45350abf1f02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 273 · function

```
END_DEFINE_SPEC::__anon45350abf1b02::__anon45350abf1e02::__anon45350abf1f02()
```

Лямбда AST · строки 273–275

```
272 Захват лямбды — [&]
274 Записывает в bRemoved значение UPCGToolset::RemoveNode(Graph.Get(), Foreign)
```

<a id="sym-334970"></a>

## END_DEFINE_SPEC::__anon45350abf2002

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 284 · function

```
END_DEFINE_SPEC::__anon45350abf2002()
```

Лямбда AST · строки 284–348

```
283 Захват лямбды — [this]
285 Вызывает It(TEXT("connects then disconnects a self-compatible node pair"), [this]() { UPCGSettings* IgnoredA = nullptr; UPCGSettings* IgnoredB = nullptr; UPCGNode* From = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredA); UPCGNode* To = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredB); if (!TestNotNull(TEXT("From added"), From) || !TestNotNull(TEXT("To added"), To)) { return; } TArray<FPCGPinProperties> Outputs = From->OutputPinProperties(); TArray<FPCGPinProperties> Inputs = To->InputPinProperties(); if (!TestTrue(TEXT("From has output pins"), Outputs.Num() > 0) || !TestTrue(TEXT("To has input pins"), Inputs.Num() > 0)) { return; } const FString OutLabel = Outputs[0].Label.ToString(); const FString InLabel = Inputs[0].Label.ToString(); ExceptionHandler->CaptureErrorsIn([&]() { UPCGToolset::ConnectNodePins(From, OutLabel, To, InLabel); }); const UPCGPin* DestPin = To->GetInputPin(Inputs[0].Label); TestTrue(TEXT("Destination pin reports connected after Connect"), DestPin && DestPin->IsConnected()); bool bDisconnected = false; ExceptionHandler->CaptureErrorsIn([&]() { bDisconnected = UPCGToolset::DisconnectNodePins(From, OutLabel, To, InLabel); }); TestTrue(TEXT("DisconnectNodePins succeeded"), bDisconnected); TestFalse(TEXT("Destination pin no longer connected after Disconnect"), DestPin && DestPin->IsConnected()); })
325 Вызывает It(TEXT("rejects connecting nodes that live on different graphs"), [this]() { AddExpectedErrorPlain(TEXT("should belong to the same graph")); UPCGGraph* OtherGraph = PCGToolsetTest::MakeTransientGraph(); UPCGSettings* IgnoredA = nullptr; UPCGSettings* IgnoredB = nullptr; UPCGNode* From = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredA); UPCGNode* To = OtherGraph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredB); if (!TestNotNull(TEXT("From added"), From) || !TestNotNull(TEXT("To added"), To)) { return; } TArray<UPCGNode*> Added; ExceptionHandler->CaptureErrorsIn([&]() { Added = UPCGToolset::ConnectNodePins(From, From->OutputPinProperties()[0].Label.ToString(), To, To->InputPinProperties()[0].Label.ToString()); }); TestEqual(TEXT("ConnectNodePins returns no nodes"), Added.Num(), 0); ExpectExceptionContains(TEXT("should belong to the same graph")); })
```

<a id="sym-334971"></a>

## END_DEFINE_SPEC::__anon45350abf2002::__anon45350abf2102

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 286 · function

```
END_DEFINE_SPEC::__anon45350abf2002::__anon45350abf2102()
```

Лямбда AST · строки 286–323

```
285 Захват лямбды — [this]
287 Объявляет — UPCGSettings* IgnoredA = nullptr;
288 Объявляет — UPCGSettings* IgnoredB = nullptr;
289 Объявляет — UPCGNode* From = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredA);
290 Объявляет — UPCGNode* To = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredB);
291 Если (!TestNotNull(TEXT("From added"), From) || !TestNotNull(TEXT("To added"), To))
293   Завершает вызов без значения
296 Объявляет — TArray<FPCGPinProperties> Outputs = From->OutputPinProperties();
297 Объявляет — TArray<FPCGPinProperties> Inputs = To->InputPinProperties();
298 Если (!TestTrue(TEXT("From has output pins"), Outputs.Num() > 0) || !TestTrue(TEXT("To has input pins"), Inputs.Num() > 0))
301   Завершает вызов без значения
303 Объявляет — const FString OutLabel = Outputs[0].Label.ToString();
304 Объявляет — const FString InLabel = Inputs[0].Label.ToString();
306 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { UPCGToolset::ConnectNodePins(From, OutLabel, To, InLabel); })
311 Объявляет — const UPCGPin* DestPin = To->GetInputPin(Inputs[0].Label);
312 Вызывает TestTrue(TEXT("Destination pin reports connected after Connect"), DestPin && DestPin->IsConnected())
315 Объявляет — bool bDisconnected = false;
316 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { bDisconnected = UPCGToolset::DisconnectNodePins(From, OutLabel, To, InLabel); })
320 Вызывает TestTrue(TEXT("DisconnectNodePins succeeded"), bDisconnected)
321 Вызывает TestFalse(TEXT("Destination pin no longer connected after Disconnect"), DestPin && DestPin->IsConnected())
```

<a id="sym-334972"></a>

## END_DEFINE_SPEC::__anon45350abf2002::__anon45350abf2102::__anon45350abf2202

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 307 · function

```
END_DEFINE_SPEC::__anon45350abf2002::__anon45350abf2102::__anon45350abf2202()
```

Лямбда AST · строки 307–309

```
306 Захват лямбды — [&]
308 Вызывает UPCGToolset::ConnectNodePins(From, OutLabel, To, InLabel)
```

<a id="sym-334973"></a>

## END_DEFINE_SPEC::__anon45350abf2002::__anon45350abf2102::__anon45350abf2302

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 317 · function

```
END_DEFINE_SPEC::__anon45350abf2002::__anon45350abf2102::__anon45350abf2302()
```

Лямбда AST · строки 317–319

```
316 Захват лямбды — [&]
318 Записывает в bDisconnected значение UPCGToolset::DisconnectNodePins(From, OutLabel, To, InLabel)
```

<a id="sym-334974"></a>

## END_DEFINE_SPEC::__anon45350abf2002::__anon45350abf2402

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 326 · function

```
END_DEFINE_SPEC::__anon45350abf2002::__anon45350abf2402()
```

Лямбда AST · строки 326–347

```
325 Захват лямбды — [this]
327 Вызывает AddExpectedErrorPlain(TEXT("should belong to the same graph"))
328 Объявляет — UPCGGraph* OtherGraph = PCGToolsetTest::MakeTransientGraph();
329 Объявляет — UPCGSettings* IgnoredA = nullptr;
330 Объявляет — UPCGSettings* IgnoredB = nullptr;
331 Объявляет — UPCGNode* From = Graph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredA);
332 Объявляет — UPCGNode* To = OtherGraph->AddNodeOfType(UPCGAttributeNoiseSettings::StaticClass(), IgnoredB);
333 Если (!TestNotNull(TEXT("From added"), From) || !TestNotNull(TEXT("To added"), To))
335   Завершает вызов без значения
338 Объявляет — TArray<UPCGNode*> Added;
339 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { Added = UPCGToolset::ConnectNodePins(From, From->OutputPinProperties()[0].Label.ToString(), To, To->InputPinProperties()[0].Label.ToString()); })
345 Вызывает TestEqual(TEXT("ConnectNodePins returns no nodes"), Added.Num(), 0)
346 Вызывает ExpectExceptionContains(TEXT("should belong to the same graph"))
```

<a id="sym-334975"></a>

## END_DEFINE_SPEC::__anon45350abf2002::__anon45350abf2402::__anon45350abf2502

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 340 · function

```
END_DEFINE_SPEC::__anon45350abf2002::__anon45350abf2402::__anon45350abf2502()
```

Лямбда AST · строки 340–344

```
339 Захват лямбды — [&]
341 Записывает в Added значение UPCGToolset::ConnectNodePins(From, From->OutputPinProperties()[0].Label.ToString(), To, To->InputPinProperties()[0].Label.ToString())
```

<a id="sym-334976"></a>

## END_DEFINE_SPEC::__anon45350abf2602

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 351 · function

```
END_DEFINE_SPEC::__anon45350abf2602()
```

Лямбда AST · строки 351–391

```
350 Захват лямбды — [this]
352 Вызывает It(TEXT("returns names that resolve to non-null PCG settings classes"), [this]() { TArray<FString> Nodes; ExceptionHandler->CaptureErrorsIn([&]() { Nodes = UPCGToolset::ListNativeNodes(/*bCommonOnly=*/true); }); const TMap<FName, UPCGSettings*>& Map = PCGToolsetLibrary::Graph::GetNodeNameToSettingsMap(); for (const FString& Name : Nodes) { UPCGSettings* const* Found = Map.Find(FName(*Name)); if (TestNotNull(*FString::Printf(TEXT("'%s' present in node map"), *Name), Found)) { TestNotNull(*FString::Printf(TEXT("'%s' settings non-null"), *Name), *Found); } } })
372 Вызывает It(TEXT("with bCommonOnly=false returns the entire registry"), [this]() { TArray<FString> Common, All; ExceptionHandler->CaptureErrorsIn([&]() { Common = UPCGToolset::ListNativeNodes(/*bCommonOnly=*/true); All = UPCGToolset::ListNativeNodes(/*bCommonOnly=*/false); }); const TMap<FName, UPCGSettings*>& Map = PCGToolsetLibrary::Graph::GetNodeNameToSettingsMap(); TestEqual(TEXT("All-list size matches registry size"), All.Num(), Map.Num()); TestTrue(TEXT("All-list strictly larger than common-list"), All.Num() > Common.Num()); for (const FString& Name : Common) { TestTrue(*FString::Printf(TEXT("Common node '%s' also in full list"), *Name), All.Contains(Name)); } })
```

<a id="sym-334977"></a>

## END_DEFINE_SPEC::__anon45350abf2602::__anon45350abf2702

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 353 · function

```
END_DEFINE_SPEC::__anon45350abf2602::__anon45350abf2702()
```

Лямбда AST · строки 353–370

```
352 Захват лямбды — [this]
354 Объявляет — TArray<FString> Nodes;
355 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { Nodes = UPCGToolset::ListNativeNodes(/*bCommonOnly=*/true); })
360 Объявляет — const TMap<FName, UPCGSettings*>& Map = PCGToolsetLibrary::Graph::GetNodeNameToSettingsMap();
362 Перебор — for (const FString& Name : Nodes)
364   Объявляет — UPCGSettings* const* Found = Map.Find(FName(*Name));
365   Если (TestNotNull(*FString::Printf(TEXT("'%s' present in node map"), *Name), Found))
367     Вызывает TestNotNull(*FString::Printf(TEXT("'%s' settings non-null"), *Name), *Found)
```

<a id="sym-334978"></a>

## END_DEFINE_SPEC::__anon45350abf2602::__anon45350abf2702::__anon45350abf2802

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 356 · function

```
END_DEFINE_SPEC::__anon45350abf2602::__anon45350abf2702::__anon45350abf2802()
```

Лямбда AST · строки 356–358

```
355 Захват лямбды — [&]
357 Записывает в Nodes значение UPCGToolset::ListNativeNodes(/*bCommonOnly=*/true)
```

<a id="sym-334979"></a>

## END_DEFINE_SPEC::__anon45350abf2602::__anon45350abf2902

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 373 · function

```
END_DEFINE_SPEC::__anon45350abf2602::__anon45350abf2902()
```

Лямбда AST · строки 373–390

```
372 Захват лямбды — [this]
374 Объявляет — TArray<FString> Common, All;
375 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { Common = UPCGToolset::ListNativeNodes(/*bCommonOnly=*/true); All = UPCGToolset::ListNativeNodes(/*bCommonOnly=*/false); })
381 Объявляет — const TMap<FName, UPCGSettings*>& Map = PCGToolsetLibrary::Graph::GetNodeNameToSettingsMap();
383 Вызывает TestEqual(TEXT("All-list size matches registry size"), All.Num(), Map.Num())
384 Вызывает TestTrue(TEXT("All-list strictly larger than common-list"), All.Num() > Common.Num())
385 Перебор — for (const FString& Name : Common)
387   Вызывает TestTrue(*FString::Printf(TEXT("Common node '%s' also in full list"), *Name), All.Contains(Name))
```

<a id="sym-334980"></a>

## END_DEFINE_SPEC::__anon45350abf2602::__anon45350abf2902::__anon45350abf2a02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 376 · function

```
END_DEFINE_SPEC::__anon45350abf2602::__anon45350abf2902::__anon45350abf2a02()
```

Лямбда AST · строки 376–379

```
375 Захват лямбды — [&]
377 Записывает в Common значение UPCGToolset::ListNativeNodes(/*bCommonOnly=*/true)
378 Записывает в All значение UPCGToolset::ListNativeNodes(/*bCommonOnly=*/false)
```

<a id="sym-334981"></a>

## END_DEFINE_SPEC::__anon45350abf2b02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 394 · function

```
END_DEFINE_SPEC::__anon45350abf2b02()
```

Лямбда AST · строки 394–416

```
393 Захват лямбды — [this]
395 Вызывает It(TEXT("returns the requested node's name"), [this]() { FPCGNativeNodeSchema Schema; ExceptionHandler->CaptureErrorsIn([&]() { Schema = UPCGToolset::GetNativeNodeSchema(NodesTestHelpers::TestNodeType); }); TestEqual(TEXT("Schema name"), Schema.Name, FString(NodesTestHelpers::TestNodeType)); })
405 Вызывает It(TEXT("rejects an unknown node type"), [this]() { AddExpectedErrorPlain(TEXT("not in available nodes")); FPCGNativeNodeSchema Schema; ExceptionHandler->CaptureErrorsIn([&]() { Schema = UPCGToolset::GetNativeNodeSchema(TEXT("NotARealNode")); }); TestEqual(TEXT("Unknown name yields empty schema"), Schema.Name, FString()); ExpectExceptionContains(TEXT("not in available nodes")); })
```

<a id="sym-334982"></a>

## END_DEFINE_SPEC::__anon45350abf2b02::__anon45350abf2c02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 396 · function

```
END_DEFINE_SPEC::__anon45350abf2b02::__anon45350abf2c02()
```

Лямбда AST · строки 396–403

```
395 Захват лямбды — [this]
397 Объявляет — FPCGNativeNodeSchema Schema;
398 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { Schema = UPCGToolset::GetNativeNodeSchema(NodesTestHelpers::TestNodeType); })
402 Вызывает TestEqual(TEXT("Schema name"), Schema.Name, FString(NodesTestHelpers::TestNodeType))
```

<a id="sym-334983"></a>

## END_DEFINE_SPEC::__anon45350abf2b02::__anon45350abf2c02::__anon45350abf2d02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 399 · function

```
END_DEFINE_SPEC::__anon45350abf2b02::__anon45350abf2c02::__anon45350abf2d02()
```

Лямбда AST · строки 399–401

```
398 Захват лямбды — [&]
400 Записывает в Schema значение UPCGToolset::GetNativeNodeSchema(NodesTestHelpers::TestNodeType)
```

<a id="sym-334984"></a>

## END_DEFINE_SPEC::__anon45350abf2b02::__anon45350abf2e02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 406 · function

```
END_DEFINE_SPEC::__anon45350abf2b02::__anon45350abf2e02()
```

Лямбда AST · строки 406–415

```
405 Захват лямбды — [this]
407 Вызывает AddExpectedErrorPlain(TEXT("not in available nodes"))
408 Объявляет — FPCGNativeNodeSchema Schema;
409 Вызывает ExceptionHandler->CaptureErrorsIn([&]() { Schema = UPCGToolset::GetNativeNodeSchema(TEXT("NotARealNode")); })
413 Вызывает TestEqual(TEXT("Unknown name yields empty schema"), Schema.Name, FString())
414 Вызывает ExpectExceptionContains(TEXT("not in available nodes"))
```

<a id="sym-334985"></a>

## END_DEFINE_SPEC::__anon45350abf2b02::__anon45350abf2e02::__anon45350abf2f02

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetNodesTest.cpp, строка 410 · function

```
END_DEFINE_SPEC::__anon45350abf2b02::__anon45350abf2e02::__anon45350abf2f02()
```

Лямбда AST · строки 410–412

```
409 Захват лямбды — [&]
411 Записывает в Schema значение UPCGToolset::GetNativeNodeSchema(TEXT("NotARealNode"))
```

<a id="sym-334986"></a>

## PCGToolsetTest::MakeTransientGraph

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetTestFixture.h, строка 25 · function

```
UPCGGraph * PCGToolsetTest::MakeTransientGraph(const FName Name=NAME_None)
```

AST · строки 25–28

```
27 Возвращает NewObject<UPCGGraph>(GetTransientPackage(), Name)
```

<a id="sym-334987"></a>

## PCGToolsetTest::FAssetSandbox::GetMountPoint

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetTestFixture.h, строка 37 · function

```
const TCHAR * PCGToolsetTest::FAssetSandbox::GetMountPoint()
```

Возвращает результат TEXT с аргументами "/Automation/". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает TEXT("/Automation/")
```

<a id="sym-334988"></a>

## PCGToolsetTest::FAssetSandbox::GetDefaultPath

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetTestFixture.h, строка 38 · function

```
const TCHAR * PCGToolsetTest::FAssetSandbox::GetDefaultPath()
```

Возвращает результат TEXT с аргументами "/Automation/PCG". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает TEXT("/Automation/PCG")
```

<a id="sym-334989"></a>

## PCGToolsetTest::FAssetSandbox::FAssetSandbox

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetTestFixture.h, строка 40 · function

```
PCGToolsetTest::FAssetSandbox::FAssetSandbox()
```

AST · строки 40–50

```
42 Записывает в MountDir значение FPaths::AutomationTransientDir() / TEXT("PCG")
47 Вызывает IFileManager::Get().DeleteDirectory(*MountDir, /*RequireExists=*/false, /*Tree=*/true)
48 Вызывает IFileManager::Get().MakeDirectory(*MountDir, /*Tree=*/true)
49 Вызывает FPackageName::RegisterMountPoint(GetMountPoint(), MountDir)
```

<a id="sym-334990"></a>

## PCGToolsetTest::FAssetSandbox::~FAssetSandbox

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetTestFixture.h, строка 52 · function

```
PCGToolsetTest::FAssetSandbox::~FAssetSandbox()
```

AST · строки 52–59

```
54 Перебор — for (const FString& Path : Created)
56   Вызывает UEditorAssetLibrary::DeleteAsset(Path)
58 Вызывает FPackageName::UnRegisterMountPoint(GetMountPoint(), MountDir)
```

<a id="sym-334991"></a>

## PCGToolsetTest::FAssetSandbox::FAssetSandbox

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetTestFixture.h, строка 61 · prototype

```
PCGToolsetTest::FAssetSandbox::FAssetSandbox(const FAssetSandbox &)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-334992"></a>

## PCGToolsetTest::FAssetSandbox::operator =

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetTestFixture.h, строка 62 · prototype

```
FAssetSandbox & PCGToolsetTest::FAssetSandbox::operator =(const FAssetSandbox &)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-334993"></a>

## PCGToolsetTest::FAssetSandbox::Track

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Private/Tests/PCGToolsetTestFixture.h, строка 67 · function

```
void PCGToolsetTest::FAssetSandbox::Track(const UObject * Asset)
```

AST · строки 67–73

```
69 Если (Asset && Asset->GetPackage())
71   Вызывает Created.Add(Asset->GetPackage()->GetName())
```

<a id="sym-334994"></a>

## UPCGSpatialToolset::RunPCGInstantGraph

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGSpatialToolset.h, строка 25 · prototype

```
UPCGExecuteGraphInstanceAsyncResult * UPCGSpatialToolset::RunPCGInstantGraph(UPCGGraph * Graph,const TMap<FString,FString> & Params)
```

[Разбор связанной реализации](symbols-0335.md#sym-334741)

Комментарий исходника

```
Runs an instant PCG graph with the specified parameters in fire-and-forget mode
(Should be called directly: Not callable in a python context execution context)

@param Graph - The PCG graph to execute
@param Params - Key-value parameters to pass to the graph
@return Array of per-node execution messages emitted while running the graph (empty on success with no issues).
```

<a id="sym-334995"></a>

## UPCGToolset::CreateGraph

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 30 · prototype

```
UPCGGraph * UPCGToolset::CreateGraph(const FString & Name,const FString & Path=TEXT ("/Game/PCG"))
```

[Разбор связанной реализации](symbols-0335.md#sym-334747)

Комментарий исходника

```
Creates a new saved PCG graph asset.

@param Name - Name for the new PCG graph asset (e.g., "PCG_ForestScatter")
@param Path - Content folder path where the asset should be created. Defaults to "/Game/PCG"
@return The created PCG graph
```

<a id="sym-334996"></a>

## UPCGToolset::GetGraphStructure

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 41 · prototype

```
FPCGGraphStructure UPCGToolset::GetGraphStructure(const UPCGGraph * Graph)
```

[Разбор связанной реализации](symbols-0335.md#sym-334748)

Комментарий исходника

```
Returns the complete structure of a PCG graph including all nodes,
connections, exposed parameters, and comment boxes.

@param Graph - Graph to inspect
@return FPCGGraphStructure with graph name, description, nodes, and edges
```

<a id="sym-334997"></a>

## UPCGToolset::SetGraphParams

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 51 · prototype

```
bool UPCGToolset::SetGraphParams(UPCGGraph * Graph,const TArray<FPCGParamDefinition> & Params)
```

[Разбор связанной реализации](symbols-0335.md#sym-334749)

Комментарий исходника

```
Adds one or more graph user parameters to a specific PCG graph, such that they will be overridable in per graph instance.

@param Graph - Graph to add graph parameter to
@param Params - TArray<FPCGParamDefinition> An array of UStruct for Name, Type, Description, ContainerType (optional) and DefaultValueJson (optional). If user explicitly want special default values the DefaultValueJson MUST be set, otherwise OMIT DefaultValueJson for standard UE default values!
@return boolean representing success/failed
```

<a id="sym-334998"></a>

## UPCGToolset::RemoveGraphParams

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 61 · prototype

```
bool UPCGToolset::RemoveGraphParams(UPCGGraph * Graph,const TArray<FName> & ParamNames)
```

[Разбор связанной реализации](symbols-0335.md#sym-334750)

Комментарий исходника

```
Removes graph parameters to a specific PCG graph, such that they are not overridable anymore.

@param Graph - Graph to remove graph parameter(s) from
@param ParamNames - An array of existing param names that will be removed.
@return boolean representing success/failed
```

<a id="sym-334999"></a>

## UPCGToolset::GetGraphSchema

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 70 · prototype

```
FPCGGraphSchema UPCGToolset::GetGraphSchema(const UPCGGraph * Graph)
```

[Разбор связанной реализации](symbols-0335.md#sym-334751)

Комментарий исходника

```
Returns the schema for a PCG Graph's graph parameters

@param Graph - Graph to get the graph parameters of.
@return FPCGGraphSchema with graph name, params schema (JSON), input/output pins
```

<a id="sym-335000"></a>

## UPCGToolset::GetGraphDescription

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 79 · prototype

```
FString UPCGToolset::GetGraphDescription(const UPCGGraph * Graph)
```

[Разбор связанной реализации](symbols-0335.md#sym-334752)

Комментарий исходника

```
Returns the description of a PCG graph.

@param Graph - Graph to get the description of.
@return The graph's description text, or empty string if the graph has no description set.
```

