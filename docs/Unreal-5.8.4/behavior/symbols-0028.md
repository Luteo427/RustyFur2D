# Записи 27001–28000

[По модулям](README.md) · [Предыдущий том](symbols-0027.md) · [Следующий том](symbols-0029.md)

<a id="sym-27001"></a>

## SSingleTileEditorViewport::~SSingleTileEditorViewport

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewport.h, строка 20 · prototype

```
SLATE_END_ARGS () SSingleTileEditorViewport::~SSingleTileEditorViewport()
```

Реализация для этой записи пока не установлена.

<a id="sym-27002"></a>

## SSingleTileEditorViewport::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewport.h, строка 22 · prototype

```
void SSingleTileEditorViewport::Construct(const FArguments & InArgs,TSharedPtr<FSingleTileEditorViewportClient> InViewportClient)
```

[Разбор связанной реализации](symbols-0027.md#sym-26991)

<a id="sym-27003"></a>

## SSingleTileEditorViewport::BuildViewportToolbar

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewport.h, строка 25 · prototype

```
TSharedPtr<SWidget> SSingleTileEditorViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0027.md#sym-26992)

Комментарий исходника

```
SEditorViewport interface
```

<a id="sym-27004"></a>

## SSingleTileEditorViewport::MakeEditorViewportClient

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewport.h, строка 26 · prototype

```
TSharedRef<FEditorViewportClient> SSingleTileEditorViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0027.md#sym-26993)

<a id="sym-27005"></a>

## SSingleTileEditorViewport::BindCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewport.h, строка 27 · prototype

```
void SSingleTileEditorViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0027.md#sym-26994)

<a id="sym-27006"></a>

## SSingleTileEditorViewport::OnFocusViewportToSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewport.h, строка 28 · prototype

```
void SSingleTileEditorViewport::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-0027.md#sym-26995)

<a id="sym-27007"></a>

## SSingleTileEditorViewport::GetViewportWidget

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewport.h, строка 32 · prototype

```
TSharedRef<SEditorViewport> SSingleTileEditorViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0027.md#sym-26996)

Комментарий исходника

```
ICommonEditorViewportToolbarInfoProvider interface
```

<a id="sym-27008"></a>

## SSingleTileEditorViewport::GetExtenders

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewport.h, строка 33 · prototype

```
TSharedPtr<FExtender> SSingleTileEditorViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26997)

<a id="sym-27009"></a>

## SSingleTileEditorViewport::OnFloatingButtonClicked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewport.h, строка 34 · prototype

```
void SSingleTileEditorViewport::OnFloatingButtonClicked()
```

[Разбор связанной реализации](symbols-0027.md#sym-26998)

<a id="sym-27010"></a>

## SSingleTileEditorViewport::GetTitleText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewport.h, строка 38 · prototype

```
FText SSingleTileEditorViewport::GetTitleText() const
```

[Разбор связанной реализации](symbols-0027.md#sym-26999)

<a id="sym-27011"></a>

## FSingleTileEditorViewportClient::FSingleTileEditorViewportClient

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 25 · function

```
FSingleTileEditorViewportClient::FSingleTileEditorViewportClient(UPaperTileSet * InTileSet)
```

AST · строки 25–56

```
26 Инициализирует — : TileSet(InTileSet) , TileBeingEditedIndex(INDEX_NONE) , bManipulating(false) , bManipulationDirtiedSomething(false) , bShowStats(false) , ScopedTransaction(nullptr)
34 Вызывает SetRealtime(true)
37 Вызывает Widget->SetUsesEditorModeTools(ModeTools.Get())
39 Записывает в DrawHelper.bDrawGrid значение GetDefault<UTileSetEditorSettings>()->bShowGridByDefault
40 Записывает в DrawHelper.bDrawPivot значение false
42 Записывает в PreviewScene значение &OwnedPreviewScene
43 Вызывает ((FAssetEditorModeManager*)ModeTools.Get())->SetPreviewScene(PreviewScene)
45 Вызывает EngineShowFlags.DisableAdvancedFeatures()
46 Вызывает EngineShowFlags.SetCompositeEditorPrimitives(true)
49 Записывает в PreviewTileSpriteComponent значение NewObject<UPaperSpriteComponent>()
51 Объявляет — FSoftObjectPath DefaultTranslucentMaterialName("/Paper2D/TranslucentUnlitSpriteMaterial.TranslucentUnlitSpriteMaterial");
52 Объявляет — UMaterialInterface* TranslucentMaterial = Cast<UMaterialInterface>(DefaultTranslucentMaterialName.TryLoad());
53 Вызывает PreviewTileSpriteComponent->SetMaterial(0, TranslucentMaterial)
55 Вызывает PreviewScene->AddComponent(PreviewTileSpriteComponent, FTransform::Identity)
```

<a id="sym-27012"></a>

## FSingleTileEditorViewportClient::GetDesiredFocusBounds

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 58 · function

```
FBox FSingleTileEditorViewportClient::GetDesiredFocusBounds() const
```

AST · строки 58–62

```
60 Объявляет — UPaperSpriteComponent* ComponentToFocusOn = PreviewTileSpriteComponent;
61 Возвращает ComponentToFocusOn->Bounds.GetBox()
```

<a id="sym-27013"></a>

## FSingleTileEditorViewportClient::Tick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 64 · function

```
void FSingleTileEditorViewportClient::Tick(float DeltaSeconds)
```

AST · строки 64–68

```
66 Вызывает FPaperEditorViewportClient::Tick(DeltaSeconds)
67 Вызывает OwnedPreviewScene.GetWorld()->Tick(LEVELTICK_All, DeltaSeconds)
```

<a id="sym-27014"></a>

## FSingleTileEditorViewportClient::GetBackgroundColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 70 · function

```
FLinearColor FSingleTileEditorViewportClient::GetBackgroundColor() const
```

Возвращает результат TileSet->GetBackgroundColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает TileSet->GetBackgroundColor()
```

<a id="sym-27015"></a>

## FSingleTileEditorViewportClient::TrackingStarted

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 75 · function

```
void FSingleTileEditorViewportClient::TrackingStarted(const struct FInputEventState & InInputState,bool bIsDragging,bool bNudge)
```

AST · строки 75–85

```
79 Объявляет — const bool bTrackingHandledExternally = ModeTools->StartTracking(this, Viewport);
81 Если (!bManipulating && bIsDragging && !bTrackingHandledExternally)
83   Вызывает HandleBeginTransform()
```

<a id="sym-27016"></a>

## FSingleTileEditorViewportClient::TrackingStopped

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 87 · function

```
void FSingleTileEditorViewportClient::TrackingStopped()
```

AST · строки 87–96

```
90 Объявляет — const bool bTransactingHandledByEditorMode = ModeTools->EndTracking(this, Viewport);
92 Если (bManipulating && !bTransactingHandledByEditorMode)
94   Вызывает HandleEndTransform()
```

<a id="sym-27017"></a>

## FSingleTileEditorViewportClient::BeginTransform

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 98 · function

```
bool FSingleTileEditorViewportClient::BeginTransform(const FGizmoState & InState)
```

Возвращает результат HandleBeginTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает HandleBeginTransform()
```

<a id="sym-27018"></a>

## FSingleTileEditorViewportClient::EndTransform

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 103 · function

```
bool FSingleTileEditorViewportClient::EndTransform(const FGizmoState & InState)
```

Возвращает результат HandleEndTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает HandleEndTransform()
```

<a id="sym-27019"></a>

## FSingleTileEditorViewportClient::OnTransformCanceled

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 108 · function

```
bool FSingleTileEditorViewportClient::OnTransformCanceled(const FGizmoState & InState)
```

Возвращает результат HandleCancelTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает HandleCancelTransform()
```

<a id="sym-27020"></a>

## FSingleTileEditorViewportClient::HandleBeginTransform

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 113 · function

```
bool FSingleTileEditorViewportClient::HandleBeginTransform()
```

AST · строки 113–123

```
115 Если (!bManipulating)
117   Вызывает BeginTransaction(LOCTEXT("ModificationInViewportTransaction", "Modification in Viewport"))
118   Записывает в bManipulating значение true
119   Записывает в bManipulationDirtiedSomething значение false
120   Возвращает true
122 Возвращает false
```

<a id="sym-27021"></a>

## FSingleTileEditorViewportClient::HandleEndTransform

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 125 · function

```
bool FSingleTileEditorViewportClient::HandleEndTransform()
```

AST · строки 125–134

```
127 Если (bManipulating)
129   Вызывает EndTransaction()
130   Записывает в bManipulating значение false
131   Возвращает true
133 Возвращает false
```

<a id="sym-27022"></a>

## FSingleTileEditorViewportClient::HandleCancelTransform

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 136 · function

```
bool FSingleTileEditorViewportClient::HandleCancelTransform()
```

AST · строки 136–143

```
138 Если (TileSet)
140   Вызывает TileSet->PostEditChange()
142 Возвращает true
```

<a id="sym-27023"></a>

## FSingleTileEditorViewportClient::DrawCanvas

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 145 · function

```
void FSingleTileEditorViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

AST · строки 145–182

```
147 Объявляет — const bool bIsHitTesting = Canvas.IsHitTesting();
148 Если (!bIsHitTesting)
150   Вызывает Canvas.SetHitProxy(nullptr)
153 Объявляет — int32 YPos = 42;
155 Если (TileBeingEditedIndex != INDEX_NONE)
158   Обновляет YPos операцией += с 60
160   Если (bShowStats)
162     Объявляет — bool bHasCollision = false;
163     Если (const FPaperTileMetadata* TileData = TileSet->GetTileMetadata(TileBeingEditedIndex))
165       Если (TileData->HasCollision())
167         Записывает в bHasCollision значение true
168         Вызывает FSpriteGeometryEditMode::DrawGeometryStats(InViewport, View, Canvas, TileData->CollisionData, false, /*inout*/ YPos)
172     Если (!bHasCollision)
174       Объявляет — FCanvasTextItem TextItem(FVector2D(6, YPos), LOCTEXT("NoCollisionDataMainScreen", "No collision data"), GEngine->GetSmallFont(), FLinearColor::White);
175       Вызывает TextItem.EnableShadow(FLinearColor::Black)
176       Вызывает TextItem.Draw(&Canvas)
181 Вызывает FEditorViewportClient::DrawCanvas(InViewport, View, Canvas)
```

<a id="sym-27024"></a>

## FSingleTileEditorViewportClient::SelectedItemConvertWorldSpaceDeltaToLocalSpace

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 184 · function

```
FVector2D FSingleTileEditorViewportClient::SelectedItemConvertWorldSpaceDeltaToLocalSpace(const FVector & WorldSpaceDelta) const
```

AST · строки 184–193

```
186 Объявляет — const FVector ProjectionX = WorldSpaceDelta.ProjectOnTo(PaperAxisX);
187 Объявляет — const FVector ProjectionY = WorldSpaceDelta.ProjectOnTo(PaperAxisY);
189 Объявляет — const float XValue = FMath::Sign(ProjectionX | PaperAxisX) * ProjectionX.Size();
190 Объявляет — const float YValue = FMath::Sign(ProjectionY | PaperAxisY) * ProjectionY.Size();
192 Возвращает FVector2D(XValue, YValue)
```

<a id="sym-27025"></a>

## FSingleTileEditorViewportClient::WorldSpaceToTextureSpace

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 195 · function

```
FVector2D FSingleTileEditorViewportClient::WorldSpaceToTextureSpace(const FVector & SourcePoint) const
```

AST · строки 195–204

```
197 Объявляет — const FVector ProjectionX = SourcePoint.ProjectOnTo(PaperAxisX);
198 Объявляет — const FVector ProjectionY = -SourcePoint.ProjectOnTo(PaperAxisY);
200 Объявляет — const float XValue = FMath::Sign(ProjectionX | PaperAxisX) * ProjectionX.Size();
201 Объявляет — const float YValue = FMath::Sign(ProjectionY | PaperAxisY) * ProjectionY.Size();
203 Возвращает FVector2D(XValue, YValue)
```

<a id="sym-27026"></a>

## FSingleTileEditorViewportClient::TextureSpaceToWorldSpace

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 206 · function

```
FVector FSingleTileEditorViewportClient::TextureSpaceToWorldSpace(const FVector2D & SourcePoint) const
```

AST · строки 206–209

```
208 Возвращает (SourcePoint.X * PaperAxisX) - (SourcePoint.Y * PaperAxisY)
```

<a id="sym-27027"></a>

## FSingleTileEditorViewportClient::SelectedItemGetUnitsPerPixel

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 211 · function

```
float FSingleTileEditorViewportClient::SelectedItemGetUnitsPerPixel() const
```

AST · строки 211–214

```
213 Возвращает 1.0f
```

<a id="sym-27028"></a>

## FSingleTileEditorViewportClient::BeginTransaction

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 216 · function

```
void FSingleTileEditorViewportClient::BeginTransaction(const FText & SessionName)
```

AST · строки 216–224

```
218 Если (ScopedTransaction == nullptr)
220   Записывает в ScopedTransaction значение new FScopedTransaction(SessionName)
222   Вызывает TileSet->Modify()
```

<a id="sym-27029"></a>

## FSingleTileEditorViewportClient::MarkTransactionAsDirty

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 226 · function

```
void FSingleTileEditorViewportClient::MarkTransactionAsDirty()
```

AST · строки 226–230

```
228 Записывает в bManipulationDirtiedSomething значение true
229 Вызывает Invalidate()
```

<a id="sym-27030"></a>

## FSingleTileEditorViewportClient::EndTransaction

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 232 · function

```
void FSingleTileEditorViewportClient::EndTransaction()
```

AST · строки 232–246

```
234 Если (bManipulationDirtiedSomething)
236   Вызывает TileSet->PostEditChange()
239 Записывает в bManipulationDirtiedSomething значение false
241 Если (ScopedTransaction != nullptr)
243   Операция — delete ScopedTransaction
244   Записывает в ScopedTransaction значение nullptr
```

<a id="sym-27031"></a>

## FSingleTileEditorViewportClient::InvalidateViewportAndHitProxies

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 248 · function

```
void FSingleTileEditorViewportClient::InvalidateViewportAndHitProxies()
```

Передаёт управление Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает Invalidate()
```

<a id="sym-27032"></a>

## FSingleTileEditorViewportClient::SetTileIndex

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 253 · function

```
void FSingleTileEditorViewportClient::SetTileIndex(int32 InTileIndex)
```

AST · строки 253–316

```
255 Объявляет — const int32 OldTileIndex = TileBeingEditedIndex;
256 Объявляет — const bool bNewIndexValid = (InTileIndex >= 0) && (InTileIndex < TileSet->GetTileCount());
257 Записывает в TileBeingEditedIndex значение bNewIndexValid ? InTileIndex : INDEX_NONE
259 Объявляет — FSpriteGeometryEditMode* GeometryEditMode = ModeTools->GetActiveModeTyped<FSpriteGeometryEditMode>(FSpriteGeometryEditMode::EM_SpriteGeometry);
260 Вызывает check(GeometryEditMode)
261 Объявляет — FSpriteGeometryCollection* GeomToEdit = nullptr;
263 Если (TileBeingEditedIndex != INDEX_NONE)
265   Если (FPaperTileMetadata* Metadata = TileSet->GetMutableTileMetadata(InTileIndex))
267     Записывает в GeomToEdit значение &(Metadata->CollisionData)
272 Вызывает GeometryEditMode->SetGeometryBeingEdited(GeomToEdit, /*bAllowCircles=*/ true, /*bAllowSubtractivePolygons=*/ false)
275 Объявляет — UPaperSprite* DummySprite = nullptr;
276 Если (TileBeingEditedIndex != INDEX_NONE)
278   Записывает в DummySprite значение NewObject<UPaperSprite>()
279   Записывает в DummySprite->SpriteCollisionDomain значение ESpriteCollisionMode::None
280   Записывает в DummySprite->PivotMode значение ESpritePivotMode::Center_Center
281   Записывает в DummySprite->CollisionGeometry.GeometryType значение ESpritePolygonMode::SourceBoundingBox
282   Записывает в DummySprite->RenderGeometry.GeometryType значение ESpritePolygonMode::SourceBoundingBox
284   Объявляет — FSpriteAssetInitParameters SpriteReinitParams;
286   Записывает в SpriteReinitParams.Texture значение TileSet->GetTileSheetTexture()
289   Объявляет — FVector2D UV;
290   Вызывает TileSet->GetTileUV(TileBeingEditedIndex, /*out*/ UV)
291   Записывает в SpriteReinitParams.Offset значение FIntPoint((int32)UV.X, (int32)(UV.Y))
292   Записывает в SpriteReinitParams.Dimension значение TileSet->GetTileSize()
293   Вызывает SpriteReinitParams.SetPixelsPerUnrealUnit(1.0f)
294   Вызывает DummySprite->InitializeSprite(SpriteReinitParams)
296 Вызывает PreviewTileSpriteComponent->SetSprite(DummySprite)
299 Объявляет — const FVector2D HalfTileSize(TileSet->GetTileSize().X * 0.5f, TileSet->GetTileSize().Y * 0.5f);
300 Объявляет — FBox2D DesiredBounds(ForceInitToZero);
301 Записывает в DesiredBounds.Min значение -HalfTileSize
302 Записывает в DesiredBounds.Max значение HalfTileSize
303 Вызывает GeometryEditMode->SetNewGeometryPreferredBounds(DesiredBounds)
306 Если ((TileBeingEditedIndex != INDEX_NONE) && (OldTileIndex == INDEX_NONE))
308   Вызывает RequestFocusOnSelection(/*bInstant=*/ true)
312 Вызывает OnSingleTileIndexChanged.Broadcast(TileBeingEditedIndex, OldTileIndex)
315 Вызывает Invalidate()
```

<a id="sym-27033"></a>

## FSingleTileEditorViewportClient::OnTileSelectionRegionChanged

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 318 · function

```
void FSingleTileEditorViewportClient::OnTileSelectionRegionChanged(const FIntPoint & TopLeft,const FIntPoint & Dimensions)
```

AST · строки 318–328

```
320 Объявляет — const int32 TopLeftIndex = (TileSet->GetTileCountX() * TopLeft.Y) + TopLeft.X;
321 Объявляет — const int32 SelectionArea = Dimensions.X * Dimensions.Y;
323 Если (SelectionArea > 0)
325   Объявляет — const int32 NewIndex = (SelectionArea == 1) ? TopLeftIndex : INDEX_NONE;
326   Вызывает SetTileIndex(NewIndex)
```

<a id="sym-27034"></a>

## FSingleTileEditorViewportClient::GetTileIndex

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 330 · function

```
int32 FSingleTileEditorViewportClient::GetTileIndex() const
```

AST · строки 330–333

```
332 Возвращает TileBeingEditedIndex
```

<a id="sym-27035"></a>

## FSingleTileEditorViewportClient::ActivateEditMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 335 · function

```
void FSingleTileEditorViewportClient::ActivateEditMode(TSharedPtr<FUICommandList> InCommandList)
```

AST · строки 335–349

```
338 Вызывает ModeTools->SetDefaultMode(FSpriteGeometryEditMode::EM_SpriteGeometry)
339 Вызывает ModeTools->ActivateDefaultMode()
340 Вызывает ModeTools->SetWidgetMode(UE::Widget::WM_Translate)
342 Объявляет — FSpriteGeometryEditMode* GeometryEditMode = ModeTools->GetActiveModeTyped<FSpriteGeometryEditMode>(FSpriteGeometryEditMode::EM_SpriteGeometry);
343 Вызывает check(GeometryEditMode)
344 Вызывает GeometryEditMode->SetEditorContext(this)
345 Вызывает GeometryEditMode->BindCommands(InCommandList /*SpriteEditorViewportPtr.Pin()->GetCommandList()*/)
347 Объявляет — const FLinearColor CollisionShapeColor(0.0f, 0.7f, 1.0f, 1.0f);
348 Вызывает GeometryEditMode->SetGeometryColors(CollisionShapeColor, FLinearColor::White)
```

<a id="sym-27036"></a>

## FSingleTileEditorViewportClient::ApplyCollisionGeometryEdits

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 351 · function

```
void FSingleTileEditorViewportClient::ApplyCollisionGeometryEdits()
```

AST · строки 351–396

```
353 Объявляет — bool bConditionedSomething = false;
356 Объявляет — const int32 NumTiles = TileSet->GetTileCount();
357 Цикл — for (int32 TileIndex = 0; TileIndex < NumTiles; ++TileIndex)
359   Если (TileSet->GetTileMetadata(TileIndex) != nullptr)
361     Объявляет — FPaperTileMetadata* TileData = TileSet->GetMutableTileMetadata(TileIndex);
362     Вызывает check(TileData)
364     Если (TileData->HasCollision())
366       Если (TileData->CollisionData.ConditionGeometry())
368         Записывает в bConditionedSomething значение true
374 Если (bConditionedSomething)
376   Вызывает TileSet->Modify()
379   Объявляет — const FText NotificationText = FText::Format(LOCTEXT("NeedToSaveTileSet", "Optimized collision on one or more tiles.\n'{0}' needs to be saved."), FText::AsCultureInvariant(TileSet->GetName()));
380   Объявляет — FNotificationInfo Info(NotificationText);
381   Записывает в Info.ExpireDuration значение 2.0f
382   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
386 Цикл — for (TObjectIterator<UPaperTileMap> TileMapIt; TileMapIt; ++TileMapIt)
388   Объявляет — UPaperTileMap* TileMap = *TileMapIt;
390   Если (TileMap->UsesTileSet(TileSet))
392     Вызывает TileMap->Modify()
393     Вызывает TileMap->PostEditChange()
```

<a id="sym-27037"></a>

## FSingleTileEditorViewportClient::ToggleShowStats

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 398 · function

```
void FSingleTileEditorViewportClient::ToggleShowStats()
```

AST · строки 398–402

```
400 Записывает в bShowStats значение !bShowStats
401 Вызывает Invalidate()
```

<a id="sym-27038"></a>

## FSingleTileEditorViewportClient::IsShowStatsChecked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.cpp, строка 404 · function

```
bool FSingleTileEditorViewportClient::IsShowStatsChecked() const
```

AST · строки 404–407

```
406 Возвращает bShowStats
```

<a id="sym-27039"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 18 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSingleTileIndexChanged,int32,int32)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSingleTileIndexChanged,int32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-27040"></a>

## FSingleTileEditorViewportClient::FSingleTileEditorViewportClient

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 26 · prototype

```
FSingleTileEditorViewportClient::FSingleTileEditorViewportClient(UPaperTileSet * InTileSet)
```

[Разбор связанной реализации](symbols-0028.md#sym-27011)

<a id="sym-27041"></a>

## FSingleTileEditorViewportClient::Tick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 29 · prototype

```
void FSingleTileEditorViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0028.md#sym-27013)

Комментарий исходника

```
FViewportClient interface
```

<a id="sym-27042"></a>

## FSingleTileEditorViewportClient::GetBackgroundColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 33 · prototype

```
FLinearColor FSingleTileEditorViewportClient::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27014)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-27043"></a>

## FSingleTileEditorViewportClient::TrackingStarted

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 34 · prototype

```
void FSingleTileEditorViewportClient::TrackingStarted(const FInputEventState & InInputState,bool bIsDragging,bool bNudge)
```

[Разбор связанной реализации](symbols-0028.md#sym-27015)

<a id="sym-27044"></a>

## FSingleTileEditorViewportClient::TrackingStopped

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 35 · prototype

```
void FSingleTileEditorViewportClient::TrackingStopped()
```

[Разбор связанной реализации](symbols-0028.md#sym-27016)

<a id="sym-27045"></a>

## FSingleTileEditorViewportClient::BeginTransform

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 36 · prototype

```
bool FSingleTileEditorViewportClient::BeginTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-0028.md#sym-27017)

<a id="sym-27046"></a>

## FSingleTileEditorViewportClient::EndTransform

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 37 · prototype

```
bool FSingleTileEditorViewportClient::EndTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-0028.md#sym-27018)

<a id="sym-27047"></a>

## FSingleTileEditorViewportClient::OnTransformCanceled

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 38 · prototype

```
bool FSingleTileEditorViewportClient::OnTransformCanceled(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-0028.md#sym-27019)

<a id="sym-27048"></a>

## FSingleTileEditorViewportClient::DrawCanvas

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 39 · prototype

```
void FSingleTileEditorViewportClient::DrawCanvas(FViewport & Viewport,FSceneView & View,FCanvas & Canvas)
```

[Разбор связанной реализации](symbols-0028.md#sym-27023)

<a id="sym-27049"></a>

## FSingleTileEditorViewportClient::SelectedItemConvertWorldSpaceDeltaToLocalSpace

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 43 · prototype

```
FVector2D FSingleTileEditorViewportClient::SelectedItemConvertWorldSpaceDeltaToLocalSpace(const FVector & WorldSpaceDelta) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27024)

Комментарий исходника

```
ISpriteSelectionContext interface
```

<a id="sym-27050"></a>

## FSingleTileEditorViewportClient::WorldSpaceToTextureSpace

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 44 · prototype

```
FVector2D FSingleTileEditorViewportClient::WorldSpaceToTextureSpace(const FVector & SourcePoint) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27025)

<a id="sym-27051"></a>

## FSingleTileEditorViewportClient::TextureSpaceToWorldSpace

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 45 · prototype

```
FVector FSingleTileEditorViewportClient::TextureSpaceToWorldSpace(const FVector2D & SourcePoint) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27026)

<a id="sym-27052"></a>

## FSingleTileEditorViewportClient::SelectedItemGetUnitsPerPixel

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 46 · prototype

```
float FSingleTileEditorViewportClient::SelectedItemGetUnitsPerPixel() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27027)

<a id="sym-27053"></a>

## FSingleTileEditorViewportClient::BeginTransaction

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 47 · prototype

```
void FSingleTileEditorViewportClient::BeginTransaction(const FText & SessionName)
```

[Разбор связанной реализации](symbols-0028.md#sym-27028)

<a id="sym-27054"></a>

## FSingleTileEditorViewportClient::MarkTransactionAsDirty

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 48 · prototype

```
void FSingleTileEditorViewportClient::MarkTransactionAsDirty()
```

[Разбор связанной реализации](symbols-0028.md#sym-27029)

<a id="sym-27055"></a>

## FSingleTileEditorViewportClient::EndTransaction

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 49 · prototype

```
void FSingleTileEditorViewportClient::EndTransaction()
```

[Разбор связанной реализации](symbols-0028.md#sym-27030)

<a id="sym-27056"></a>

## FSingleTileEditorViewportClient::InvalidateViewportAndHitProxies

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 50 · prototype

```
void FSingleTileEditorViewportClient::InvalidateViewportAndHitProxies()
```

[Разбор связанной реализации](symbols-0028.md#sym-27031)

<a id="sym-27057"></a>

## FSingleTileEditorViewportClient::SetTileIndex

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 53 · prototype

```
void FSingleTileEditorViewportClient::SetTileIndex(int32 InTileIndex)
```

[Разбор связанной реализации](symbols-0028.md#sym-27032)

<a id="sym-27058"></a>

## FSingleTileEditorViewportClient::GetTileIndex

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 54 · prototype

```
int32 FSingleTileEditorViewportClient::GetTileIndex() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27034)

<a id="sym-27059"></a>

## FSingleTileEditorViewportClient::OnTileSelectionRegionChanged

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 55 · prototype

```
void FSingleTileEditorViewportClient::OnTileSelectionRegionChanged(const FIntPoint & TopLeft,const FIntPoint & Dimensions)
```

[Разбор связанной реализации](symbols-0028.md#sym-27033)

<a id="sym-27060"></a>

## FSingleTileEditorViewportClient::ActivateEditMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 57 · prototype

```
void FSingleTileEditorViewportClient::ActivateEditMode(TSharedPtr<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0028.md#sym-27035)

<a id="sym-27061"></a>

## FSingleTileEditorViewportClient::ApplyCollisionGeometryEdits

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 59 · prototype

```
void FSingleTileEditorViewportClient::ApplyCollisionGeometryEdits()
```

[Разбор связанной реализации](symbols-0028.md#sym-27036)

<a id="sym-27062"></a>

## FSingleTileEditorViewportClient::ToggleShowStats

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 61 · prototype

```
void FSingleTileEditorViewportClient::ToggleShowStats()
```

[Разбор связанной реализации](symbols-0028.md#sym-27037)

<a id="sym-27063"></a>

## FSingleTileEditorViewportClient::IsShowStatsChecked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 62 · prototype

```
bool FSingleTileEditorViewportClient::IsShowStatsChecked() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27038)

<a id="sym-27064"></a>

## FSingleTileEditorViewportClient::GetOnSingleTileIndexChanged

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 65 · function

```
FOnSingleTileIndexChanged & FSingleTileEditorViewportClient::GetOnSingleTileIndexChanged()
```

Границы Ctags · строки 65–68

```
67 Возвращает OnSingleTileIndexChanged
```

<a id="sym-27065"></a>

## FSingleTileEditorViewportClient::GetDesiredFocusBounds

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 72 · prototype

```
FBox FSingleTileEditorViewportClient::GetDesiredFocusBounds() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27012)

Комментарий исходника

```
FPaperEditorViewportClient interface
```

<a id="sym-27066"></a>

## FSingleTileEditorViewportClient::HandleBeginTransform

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 106 · prototype

```
bool FSingleTileEditorViewportClient::HandleBeginTransform()
```

[Разбор связанной реализации](symbols-0028.md#sym-27020)

<a id="sym-27067"></a>

## FSingleTileEditorViewportClient::HandleEndTransform

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 107 · prototype

```
bool FSingleTileEditorViewportClient::HandleEndTransform()
```

[Разбор связанной реализации](symbols-0028.md#sym-27021)

<a id="sym-27068"></a>

## FSingleTileEditorViewportClient::HandleCancelTransform

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/SingleTileEditorViewportClient.h, строка 108 · prototype

```
bool FSingleTileEditorViewportClient::HandleCancelTransform()
```

[Разбор связанной реализации](symbols-0028.md#sym-27022)

<a id="sym-27069"></a>

## FTileSetDetailsCustomization::FTileSetDetailsCustomization

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetDetailsCustomization.cpp, строка 17 · function

```
FTileSetDetailsCustomization::FTileSetDetailsCustomization(bool bInIsEmbedded)
```

AST · строки 17–22

```
18 Инициализирует — : bIsEmbeddedInTileSetEditor(bInIsEmbedded) , SelectedSingleTileIndex(INDEX_NONE) , MyDetailLayout(nullptr)
21 Пустое тело функции.
```

<a id="sym-27070"></a>

## FTileSetDetailsCustomization::MakeInstance

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetDetailsCustomization.cpp, строка 24 · function

```
TSharedRef<IDetailCustomization> FTileSetDetailsCustomization::MakeInstance()
```

AST · строки 24–27

```
26 Возвращает MakeShareable(new FTileSetDetailsCustomization(/*bIsEmbedded=*/ false))
```

<a id="sym-27071"></a>

## FTileSetDetailsCustomization::MakeEmbeddedInstance

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetDetailsCustomization.cpp, строка 29 · function

```
TSharedRef<FTileSetDetailsCustomization> FTileSetDetailsCustomization::MakeEmbeddedInstance()
```

AST · строки 29–32

```
31 Возвращает MakeShareable(new FTileSetDetailsCustomization(/*bIsEmbedded=*/ true))
```

<a id="sym-27072"></a>

## FTileSetDetailsCustomization::CustomizeDetails

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetDetailsCustomization.cpp, строка 34 · function

```
void FTileSetDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 34–112

```
36 Записывает в MyDetailLayout значение &DetailLayout
38 Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : DetailLayout.GetSelectedObjects())
40   Если (UPaperTileSet* TileSet = Cast<UPaperTileSet>(SelectedObject.Get()))
42     Записывает в TileSetPtr значение TileSet
43     Выходит из ближайшего цикла или switch — break;
47 Объявляет — IDetailCategoryBuilder& TileSetCategory = DetailLayout.EditCategory("TileSet", FText::GetEmpty());
50 Вызывает TileSetCategory.HeaderContent ( SNew(SBox) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(FMargin(5.0f, 0.0f)) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("TinyText")) .Text(this, &FTileSetDetailsCustomization::GetCellDimensionHeaderText) .ColorAndOpacity(this, &FTileSetDetailsCustomization::GetCellDimensionHeaderColor) .ToolTipText(LOCTEXT("NumCellsTooltip", "Number of tile cells in this tile set")) ] ] )
70 Если (bIsEmbeddedInTileSetEditor)
73   Объявляет — const FName MetadataArrayName = UPaperTileSet::GetPerTilePropertyName();
74   Объявляет — TSharedPtr<IPropertyHandle> PerTileArrayProperty = DetailLayout.GetProperty(MetadataArrayName);
75   Вызывает DetailLayout.HideProperty(PerTileArrayProperty)
77   Вызывает PerTileArrayProperty->SetIgnoreValidation(true)
79   Если (SelectedSingleTileIndex != INDEX_NONE)
82     Объявляет — IDetailCategoryBuilder& SingleTileCategory = DetailLayout.EditCategory("SingleTileEditor", FText::GetEmpty());
84     Объявляет — uint32 NumChildren;
85     Если ((PerTileArrayProperty->GetNumChildren(/*out*/ NumChildren) == FPropertyAccess::Success) && ((uint32)SelectedSingleTileIndex < NumChildren))
87       Объявляет — TSharedPtr<IPropertyHandle> OneTileEntry = PerTileArrayProperty->GetChildHandle(SelectedSingleTileIndex);
88       Вызывает SingleTileCategory.AddProperty(OneTileEntry) .ShouldAutoExpand(true)
93     Объявляет — const FText TileIndexHeaderText = FText::Format(LOCTEXT("SingleTileSectionHeader", "Editing Tile #{0}"), FText::AsNumber(SelectedSingleTileIndex));
94     Вызывает SingleTileCategory.HeaderContent ( SNew(SBox) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(FMargin(5.0f, 0.0f)) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("TinyText")) .Text(TileIndexHeaderText) ] ] )
```

<a id="sym-27073"></a>

## FTileSetDetailsCustomization::GetCellDimensionHeaderText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetDetailsCustomization.cpp, строка 114 · function

```
FText FTileSetDetailsCustomization::GetCellDimensionHeaderText() const
```

AST · строки 114–144

```
116 Объявляет — FText Result;
118 Если (UPaperTileSet* TileSet = TileSetPtr.Get())
120   Объявляет — const int32 NumTilesX = TileSet->GetTileCountX();
121   Объявляет — const int32 NumTilesY = TileSet->GetTileCountY();
123   Если (TileSet->GetTileSheetTexture() == nullptr)
125     Записывает в Result значение LOCTEXT("NoTexture", "No Tile Sheet")
127   Иначе
127     Если (NumTilesX == 0)
129       Записывает в Result значение LOCTEXT("TextureTooNarrow", "Tile Sheet too narrow")
131     Иначе
131       Если (NumTilesY == 0)
133         Записывает в Result значение LOCTEXT("TextureTooShort", "Tile Sheet too short")
135       Иначе
137         Объявляет — const FText TextNumTilesX = FText::AsNumber(NumTilesX, &FNumberFormattingOptions::DefaultNoGrouping());
138         Объявляет — const FText TextNumTilesY = FText::AsNumber(NumTilesY, &FNumberFormattingOptions::DefaultNoGrouping());
139         Записывает в Result значение FText::Format(LOCTEXT("CellDimensions", "{0} x {1} tiles"), TextNumTilesX, TextNumTilesY)
143 Возвращает Result
```

<a id="sym-27074"></a>

## FTileSetDetailsCustomization::GetCellDimensionHeaderColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetDetailsCustomization.cpp, строка 146 · function

```
FSlateColor FTileSetDetailsCustomization::GetCellDimensionHeaderColor() const
```

AST · строки 146–157

```
148 Если (UPaperTileSet* TileSet = TileSetPtr.Get())
150   Если (TileSet->GetTileCount() == 0)
152     Возвращает FSlateColor(FLinearColor::Red)
156 Возвращает FSlateColor::UseForeground()
```

<a id="sym-27075"></a>

## FTileSetDetailsCustomization::OnTileIndexChanged

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetDetailsCustomization.cpp, строка 159 · function

```
void FTileSetDetailsCustomization::OnTileIndexChanged(int32 NewIndex,int32 OldIndex)
```

AST · строки 159–169

```
161 Записывает в SelectedSingleTileIndex значение NewIndex
162 Если (NewIndex != OldIndex)
164   Если (MyDetailLayout != nullptr)
166     Вызывает MyDetailLayout->ForceRefreshDetails()
```

<a id="sym-27076"></a>

## FTileSetDetailsCustomization::MakeInstance

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetDetailsCustomization.h, строка 19 · prototype

```
TSharedRef<IDetailCustomization> FTileSetDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0028.md#sym-27070)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-27077"></a>

## FTileSetDetailsCustomization::MakeEmbeddedInstance

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetDetailsCustomization.h, строка 22 · prototype

```
TSharedRef<FTileSetDetailsCustomization> FTileSetDetailsCustomization::MakeEmbeddedInstance()
```

[Разбор связанной реализации](symbols-0028.md#sym-27071)

Комментарий исходника

```
Makes a new instance of this detail layout class for use inside of the tile set editor (with a route to the tile being edited)
```

<a id="sym-27078"></a>

## FTileSetDetailsCustomization::CustomizeDetails

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetDetailsCustomization.h, строка 25 · prototype

```
void FTileSetDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0028.md#sym-27072)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-27079"></a>

## FTileSetDetailsCustomization::OnTileIndexChanged

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetDetailsCustomization.h, строка 29 · prototype

```
void FTileSetDetailsCustomization::OnTileIndexChanged(int32 NewIndex,int32 OldIndex)
```

[Разбор связанной реализации](symbols-0028.md#sym-27075)

Комментарий исходника

```
Called when the tile being edited index changes
```

<a id="sym-27080"></a>

## FTileSetDetailsCustomization::FTileSetDetailsCustomization

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetDetailsCustomization.h, строка 45 · prototype

```
FTileSetDetailsCustomization::FTileSetDetailsCustomization(bool bInIsEmbedded)
```

[Разбор связанной реализации](symbols-0028.md#sym-27069)

<a id="sym-27081"></a>

## FTileSetDetailsCustomization::GetCellDimensionHeaderText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetDetailsCustomization.h, строка 47 · prototype

```
FText FTileSetDetailsCustomization::GetCellDimensionHeaderText() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27073)

<a id="sym-27082"></a>

## FTileSetDetailsCustomization::GetCellDimensionHeaderColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetDetailsCustomization.h, строка 48 · prototype

```
FSlateColor FTileSetDetailsCustomization::GetCellDimensionHeaderColor() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27074)

<a id="sym-27083"></a>

## FTileSetEditorCommands::RegisterCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetEditorCommands.cpp, строка 10 · function

```
void FTileSetEditorCommands::RegisterCommands()
```

AST · строки 10–24

```
13 Вызывает UI_COMMAND(SetShowGrid, "Grid", "Display the grid.", EUserInterfaceActionType::ToggleButton, FInputChord())
14 Вызывает UI_COMMAND(SetShowTileStats, "Stats", "Display statistics about the tile being edited.", EUserInterfaceActionType::ToggleButton, FInputChord())
16 Вызывает UI_COMMAND(SetShowTilesWithCollision, "Colliding Tiles", "Toggles highlight of tiles that have custom collision geometry.", EUserInterfaceActionType::RadioButton, FInputChord())
17 Вызывает UI_COMMAND(SetShowTilesWithMetaData, "Metadata Tiles", "Toggles highlight of tiles that have custom metadata.", EUserInterfaceActionType::RadioButton, FInputChord())
20 Вызывает UI_COMMAND(ApplyCollisionEdits, "Refresh Maps", "Refreshes tile maps that use this tile set to ensure they have up-to-date collision geometry.", EUserInterfaceActionType::Button, FInputChord())
23 Вызывает UI_COMMAND(SwapTileSetEditorViewports, "Swap Views", "Switches the position of the 'single tile editor' and the 'tile selector' viewports.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-27084"></a>

## FTileSetEditorCommands::FTileSetEditorCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetEditorCommands.h, строка 12 · function

```
FTileSetEditorCommands::FTileSetEditorCommands()
```

AST · строки 12–20

```
13 Инициализирует — : TCommands<FTileSetEditorCommands>( TEXT("TileSetEditor"), // Context name for fast lookup NSLOCTEXT("Contexts", "TileSetEditor", "Tile Set Editor"), // Localized context name for displaying NAME_None, // Parent FPaperStyle::Get()->GetStyleSetName() // Icon Style Set )
19 Пустое тело функции.
```

<a id="sym-27085"></a>

## FTileSetEditorCommands::RegisterCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetEditorCommands.h, строка 23 · prototype

```
void FTileSetEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0028.md#sym-27083)

Комментарий исходника

```
TCommand<> interface
```

<a id="sym-27086"></a>

## UTileSetEditorSettings::UTileSetEditorSettings

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetEditorSettings.cpp, строка 10 · function

```
UTileSetEditorSettings::UTileSetEditorSettings()
```

AST · строки 10–17

```
11 Инициализирует — : DefaultBackgroundColor(0, 0, 127) , bShowGridByDefault(true) , ExtrusionAmount(2) , bPadToPowerOf2(true) , bFillWithTransparentBlack(true)
16 Пустое тело функции.
```

<a id="sym-27087"></a>

## UTileSetEditorSettings::UTileSetEditorSettings

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetEditorSettings.h, строка 14 · prototype

```
UTileSetEditorSettings::UTileSetEditorSettings()
```

[Разбор связанной реализации](symbols-0028.md#sym-27086)

<a id="sym-27088"></a>

## FTileSetEditorViewportClient::FTileSetEditorViewportClient

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetEditorViewportClient.cpp, строка 16 · function

```
FTileSetEditorViewportClient::FTileSetEditorViewportClient(UPaperTileSet * InTileSet)
```

AST · строки 16–23

```
17 Инициализирует — : TileSetBeingEdited(InTileSet) , bShowTilesWithCollision(false) , bShowTilesWithMetaData(false) , bHasValidPaintRectangle(false) , CurrentSelectedTileIndex(INDEX_NONE)
22 Пустое тело функции.
```

<a id="sym-27089"></a>

## FTileSetEditorViewportClient::Draw

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetEditorViewportClient.cpp, строка 25 · function

```
void FTileSetEditorViewportClient::Draw(FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 25–139

```
28 Вызывает Canvas->Clear(GetBackgroundColor())
31 Объявляет — UPaperTileSet* TileSet = TileSetBeingEdited.Get();
32 Если (TileSet == nullptr)
34   Завершает вызов без значения
37 Если (UTexture2D* Texture = TileSet->GetTileSheetTexture())
39   Вызывает FTextureCompilingManager::Get().FinishCompilation({ Texture })
41   Объявляет — const bool bUseTranslucentBlend = Texture->HasAlphaChannel();
44   Вызывает Texture->SetForceMipLevelsToBeResident(30.0f)
45   Вызывает Texture->WaitForStreaming()
47   Объявляет — FLinearColor TextureDrawColor = FLinearColor::White;
51   Объявляет — const float XPos = -ZoomPos.X * ZoomAmount;
52   Объявляет — const float YPos = -ZoomPos.Y * ZoomAmount;
53   Объявляет — const float Width = Texture->GetSurfaceWidth() * ZoomAmount;
54   Объявляет — const float Height = Texture->GetSurfaceHeight() * ZoomAmount;
56   Вызывает Canvas->DrawTile(XPos, YPos, Width, Height, 0.0f, 0.0f, 1.0f, 1.0f, TextureDrawColor, Texture->GetResource(), bUseTranslucentBlend)
60   Объявляет — const FLinearColor BorderRectangleColor(0.3f, 0.3f, 0.3f, 1.0f);
62   Объявляет — const FIntPoint TextureSize = Texture->GetImportedSize();
63   Объявляет — const FIntMargin BorderSize = TileSet->GetMargin();
64   Объявляет — const FIntRect TileSetRegion(BorderSize.Left, BorderSize.Top, TextureSize.X - BorderSize.Right, TextureSize.Y - BorderSize.Bottom);
66   Объявляет — const float X = (TileSetRegion.Min.X - ZoomPos.X) * ZoomAmount;
67   Объявляет — const float Y = (TileSetRegion.Min.Y - ZoomPos.Y) * ZoomAmount;
68   Объявляет — const float W = TileSetRegion.Width() * ZoomAmount;
69   Объявляет — const float H = TileSetRegion.Height() * ZoomAmount;
71   Объявляет — FCanvasBoxItem BoxItem(FVector2D(X, Y), FVector2D(W, H));
72   Вызывает BoxItem.SetColor(BorderRectangleColor)
73   Вызывает Canvas->DrawItem(BoxItem)
76   Если (bShowTilesWithCollision || bShowTilesWithMetaData)
79     Объявляет — const int32 NumTiles = TileSet->GetTileCount();
81     Объявляет — const FLinearColor CollisionOverlayColor(0.0f, 0.7f, 1.0f, 0.5f);
82     Объявляет — const FLinearColor MetaDataOverlayColor(1.0f, 0.2f, 0.0f, 0.5f);
83     Объявляет — const FLinearColor InfoOverlayColor = bShowTilesWithCollision ? CollisionOverlayColor : MetaDataOverlayColor;
85     Объявляет — const FIntPoint TileSetTileSize(TileSet->GetTileSize());
86     Объявляет — const float Width = (TileSetTileSize.X - 2) * ZoomAmount;
87     Объявляет — const float Height = (TileSetTileSize.Y - 2) * ZoomAmount;
89     Цикл — for (int32 TileIndex = 0; TileIndex < NumTiles; ++TileIndex)
91       Если (const FPaperTileMetadata* TileMetadata = TileSet->GetTileMetadata(TileIndex))
93         Объявляет — const bool bShowDueToCollision = TileMetadata->HasCollision() && bShowTilesWithCollision;
94         Объявляет — const bool bShowDueToMetaData = TileMetadata->HasMetaData() && bShowTilesWithMetaData;
96         Если (bShowDueToCollision || bShowDueToMetaData)
98           Объявляет — FVector2D TileUV;
99           Вызывает TileSet->GetTileUV(TileIndex, /*out*/ TileUV)
101           Объявляет — const float XPos = (TileUV.X + 1 - ZoomPos.X) * ZoomAmount;
102           Объявляет — const float YPos = (TileUV.Y + 1 - ZoomPos.Y) * ZoomAmount;
104           Вызывает Canvas->DrawTile(XPos, YPos, Width, Height, 0.0f, 0.0f, 1.0f, 1.0f, InfoOverlayColor, GWhiteTexture, /*bUseTranslucentBlend=*/ true)
112 Вызывает DrawSelectionRectangles(InViewport, Canvas)
114 Если (bHasValidPaintRectangle)
116   Объявляет — const FViewportSelectionRectangle& Rect = ValidPaintRectangle;
118   Объявляет — const float X = (Rect.TopLeft.X - ZoomPos.X) * ZoomAmount;
119   Объявляет — const float Y = (Rect.TopLeft.Y - ZoomPos.Y) * ZoomAmount;
120   Объявляет — const float W = Rect.Dimensions.X * ZoomAmount;
121   Объявляет — const float H = Rect.Dimensions.Y * ZoomAmount;
123   Объявляет — FCanvasBoxItem BoxItem(FVector2D(X, Y), FVector2D(W, H));
124   Вызывает BoxItem.SetColor(Rect.Color)
125   Вызывает Canvas->DrawItem(BoxItem)
128 Если (CurrentSelectedTileIndex != INDEX_NONE)
130   Объявляет — const FString TileIndexString = FString::Printf(TEXT("Tile# %d"), CurrentSelectedTileIndex);
132   Объявляет — int32 XL;
133   Объявляет — int32 YL;
134   Вызывает StringSize(GEngine->GetLargeFont(), XL, YL, *TileIndexString)
135   Объявляет — const float DrawX = 4.0f;
136   Объявляет — const float DrawY = FMath::FloorToFloat(InViewport->GetSizeXY().Y - YL - 4.0f);
137   Вызывает Canvas->DrawShadowedString(DrawX, DrawY, *TileIndexString, GEngine->GetLargeFont(), FLinearColor::White)
```

<a id="sym-27090"></a>

## FTileSetEditorViewportClient::GetBackgroundColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetEditorViewportClient.cpp, строка 141 · function

```
FLinearColor FTileSetEditorViewportClient::GetBackgroundColor() const
```

AST · строки 141–151

```
143 Если (UPaperTileSet* TileSet = TileSetBeingEdited.Get())
145   Возвращает TileSet->GetBackgroundColor()
147 Иначе
149   Возвращает FEditorViewportClient::GetBackgroundColor()
```

<a id="sym-27091"></a>

## FTileSetEditorViewportClient::ToggleShowTilesWithCollision

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetEditorViewportClient.cpp, строка 153 · function

```
void FTileSetEditorViewportClient::ToggleShowTilesWithCollision()
```

AST · строки 153–157

```
155 Записывает в bShowTilesWithCollision значение !bShowTilesWithCollision
156 Записывает в bShowTilesWithMetaData значение false
```

<a id="sym-27092"></a>

## FTileSetEditorViewportClient::IsShowTilesWithCollisionChecked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetEditorViewportClient.cpp, строка 159 · function

```
bool FTileSetEditorViewportClient::IsShowTilesWithCollisionChecked() const
```

AST · строки 159–162

```
161 Возвращает bShowTilesWithCollision
```

<a id="sym-27093"></a>

## FTileSetEditorViewportClient::ToggleShowTilesWithMetaData

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetEditorViewportClient.cpp, строка 164 · function

```
void FTileSetEditorViewportClient::ToggleShowTilesWithMetaData()
```

AST · строки 164–168

```
166 Записывает в bShowTilesWithMetaData значение !bShowTilesWithMetaData
167 Записывает в bShowTilesWithCollision значение false
```

<a id="sym-27094"></a>

## FTileSetEditorViewportClient::IsShowTilesWithMetaDataChecked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetEditorViewportClient.cpp, строка 170 · function

```
bool FTileSetEditorViewportClient::IsShowTilesWithMetaDataChecked() const
```

AST · строки 170–173

```
172 Возвращает bShowTilesWithMetaData
```

<a id="sym-27095"></a>

## FTileSetEditorViewportClient::FTileSetEditorViewportClient

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetEditorViewportClient.h, строка 16 · prototype

```
FTileSetEditorViewportClient::FTileSetEditorViewportClient(UPaperTileSet * InTileSet)
```

[Разбор связанной реализации](symbols-0028.md#sym-27088)

<a id="sym-27096"></a>

## FTileSetEditorViewportClient::Draw

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetEditorViewportClient.h, строка 19 · prototype

```
void FTileSetEditorViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0028.md#sym-27089)

Комментарий исходника

```
FViewportClient interface
```

<a id="sym-27097"></a>

## FTileSetEditorViewportClient::GetBackgroundColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetEditorViewportClient.h, строка 23 · prototype

```
FLinearColor FTileSetEditorViewportClient::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27090)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-27098"></a>

## FTileSetEditorViewportClient::ToggleShowTilesWithCollision

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetEditorViewportClient.h, строка 26 · prototype

```
void FTileSetEditorViewportClient::ToggleShowTilesWithCollision()
```

[Разбор связанной реализации](symbols-0028.md#sym-27091)

<a id="sym-27099"></a>

## FTileSetEditorViewportClient::IsShowTilesWithCollisionChecked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetEditorViewportClient.h, строка 27 · prototype

```
bool FTileSetEditorViewportClient::IsShowTilesWithCollisionChecked() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27092)

<a id="sym-27100"></a>

## FTileSetEditorViewportClient::ToggleShowTilesWithMetaData

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetEditorViewportClient.h, строка 29 · prototype

```
void FTileSetEditorViewportClient::ToggleShowTilesWithMetaData()
```

[Разбор связанной реализации](symbols-0028.md#sym-27093)

<a id="sym-27101"></a>

## FTileSetEditorViewportClient::IsShowTilesWithMetaDataChecked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetEditorViewportClient.h, строка 30 · prototype

```
bool FTileSetEditorViewportClient::IsShowTilesWithMetaDataChecked() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27094)

<a id="sym-27102"></a>

## STileSetSelectorViewport::~STileSetSelectorViewport

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetSelectorViewport.cpp, строка 16 · function

```
STileSetSelectorViewport::~STileSetSelectorViewport()
```

Выполняет присваивание TypedViewportClient из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–19

```
18 Записывает в TypedViewportClient значение nullptr
```

<a id="sym-27103"></a>

## STileSetSelectorViewport::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetSelectorViewport.cpp, строка 21 · function

```
void STileSetSelectorViewport::Construct(const FArguments & InArgs,UPaperTileSet * InTileSet,FEdModeTileMap * InTileMapEditor)
```

AST · строки 21–39

```
23 Записывает в bPendingZoom значение true
25 Записывает в SelectionTopLeft значение FIntPoint::ZeroValue
26 Записывает в SelectionDimensions значение FIntPoint::ZeroValue
28 Записывает в TileSetPtr значение InTileSet
29 Записывает в TileMapEditor значение InTileMapEditor
31 Записывает в TypedViewportClient значение MakeShareable(new FTileSetEditorViewportClient(InTileSet))
33 Вызывает SPaperEditorViewport::Construct( SPaperEditorViewport::FArguments().OnSelectionChanged(this, &STileSetSelectorViewport::OnSelectionChanged), TypedViewportClient.ToSharedRef())
38 Вызывает ViewportWidget->SetVisibility(EVisibility::HitTestInvisible)
```

<a id="sym-27104"></a>

## STileSetSelectorViewport::ChangeTileSet

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetSelectorViewport.cpp, строка 41 · function

```
void STileSetSelectorViewport::ChangeTileSet(UPaperTileSet * InTileSet)
```

AST · строки 41–52

```
43 Если (InTileSet != TileSetPtr.Get())
45   Записывает в TileSetPtr значение InTileSet
46   Записывает в TypedViewportClient->TileSetBeingEdited значение InTileSet
49   Вызывает RefreshSelectionRectangle()
50   Вызывает TypedViewportClient->Invalidate()
```

<a id="sym-27105"></a>

## STileSetSelectorViewport::GetTitleText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetSelectorViewport.cpp, строка 54 · function

```
FText STileSetSelectorViewport::GetTitleText() const
```

AST · строки 54–62

```
56 Если (UPaperTileSet* TileSet = TileSetPtr.Get())
58   Возвращает FText::FromString(TileSet->GetName())
61 Возвращает LOCTEXT("TileSetSelectorTitle", "Tile Set Selector")
```

<a id="sym-27106"></a>

## STileSetSelectorViewport::BindCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetSelectorViewport.cpp, строка 64 · function

```
void STileSetSelectorViewport::BindCommands()
```

AST · строки 64–84

```
66 Вызывает SPaperEditorViewport::BindCommands()
68 Вызывает FTileSetEditorCommands::Register()
69 Объявляет — const FTileSetEditorCommands& Commands = FTileSetEditorCommands::Get();
71 Объявляет — TSharedRef<FTileSetEditorViewportClient> EditorViewportClientRef = TypedViewportClient.ToSharedRef();
73 Вызывает CommandList->MapAction( Commands.SetShowTilesWithCollision, FExecuteAction::CreateSP(EditorViewportClientRef, &FTileSetEditorViewportClient::ToggleShowTilesWithCollision), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FTileSetEditorViewportClient::IsShowTilesWithCollisionChecked))
79 Вызывает CommandList->MapAction( Commands.SetShowTilesWithMetaData, FExecuteAction::CreateSP(EditorViewportClientRef, &FTileSetEditorViewportClient::ToggleShowTilesWithMetaData), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FTileSetEditorViewportClient::IsShowTilesWithMetaDataChecked))
```

<a id="sym-27107"></a>

## STileSetSelectorViewport::Tick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetSelectorViewport.cpp, строка 86 · function

```
void STileSetSelectorViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 86–95

```
88 Если (bPendingZoom && (SceneViewport->GetSize().GetMin() > 0))
90   Вызывает OnFocusViewportToSelection()
91   Записывает в bPendingZoom значение false
94 Вызывает SPaperEditorViewport::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-27108"></a>

## STileSetSelectorViewport::OnFocusViewportToSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetSelectorViewport.cpp, строка 97 · function

```
void STileSetSelectorViewport::OnFocusViewportToSelection()
```

AST · строки 97–123

```
102 Если (UPaperTileSet* TileSetBeingEdited = TileSetPtr.Get())
104   Объявляет — const FIntPoint ViewportSize = SceneViewport->GetSize();
105   Если (UTexture* Texture = TileSetBeingEdited->GetTileSheetTexture())
107     Объявляет — const FIntPoint TextureSize(Texture->Source.GetSizeX(), Texture->Source.GetSizeY());
109     Объявляет — const float CopiesInX = ViewportSize.X / (float)TextureSize.X;
110     Объявляет — const float CopiesInY = ViewportSize.Y / (float)TextureSize.Y;
112     Объявляет — const float NumCopies = FMath::Min<float>(CopiesInX, CopiesInY);
115     Записывает в ZoomLevel значение FindNearestZoomLevel(NumCopies, /*bRoundDown=*/ true)
118     Объявляет — const float ZoomAmount = GetZoomAmount();
119     Записывает в ViewOffset.X значение -(ViewportSize.X / ZoomAmount - TextureSize.X) * 0.5f
120     Записывает в ViewOffset.Y значение -(ViewportSize.Y / ZoomAmount - TextureSize.Y) * 0.5f
```

<a id="sym-27109"></a>

## STileSetSelectorViewport::OnSelectionChanged

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetSelectorViewport.cpp, строка 125 · function

```
void STileSetSelectorViewport::OnSelectionChanged(FMarqueeOperation InMarquee,bool bIsPreview)
```

AST · строки 125–177

```
127 Объявляет — UPaperTileSet* TileSetBeingEdited = TileSetPtr.Get();
128 Если (TileSetBeingEdited == nullptr)
130   Завершает вызов без значения
133 Объявляет — const FVector2D TopLeftUnrounded = InMarquee.Rect.GetUpperLeft();
134 Объявляет — const FVector2D BottomRightUnrounded = InMarquee.Rect.GetLowerRight();
135 Если ((TopLeftUnrounded != FVector2D::ZeroVector) || InMarquee.IsValid())
137   Объявляет — const int32 TileCountX = TileSetBeingEdited->GetTileCountX();
138   Объявляет — const int32 TileCountY = TileSetBeingEdited->GetTileCountY();
141   Объявляет — const FIntPoint TileTopLeft = TileSetBeingEdited->GetTileXYFromTextureUV(TopLeftUnrounded, false);
142   Записывает в SelectionTopLeft значение FIntPoint(FMath::Clamp<int32>(TileTopLeft.X, 0, TileCountX), FMath::Clamp<int32>(TileTopLeft.Y, 0, TileCountY))
145   Объявляет — const FIntPoint TileBottomRight = TileSetBeingEdited->GetTileXYFromTextureUV(BottomRightUnrounded, true);
146   Объявляет — const FIntPoint SelectionBottomRight(FMath::Clamp<int32>(TileBottomRight.X, 0, TileCountX), FMath::Clamp<int32>(TileBottomRight.Y, 0, TileCountY));
149   Записывает в SelectionDimensions значение SelectionBottomRight - SelectionTopLeft
151 Иначе
153   Записывает в SelectionTopLeft.X значение 0
154   Записывает в SelectionTopLeft.Y значение 0
155   Записывает в SelectionDimensions.X значение 0
156   Записывает в SelectionDimensions.Y значение 0
159 Вызывает OnTileSelectionChanged.Broadcast(SelectionTopLeft, SelectionDimensions)
161 Объявляет — const bool bHasSelection = (SelectionDimensions.X * SelectionDimensions.Y) > 0;
162 Если (bIsPreview && bHasSelection)
164   Если (TileMapEditor != nullptr)
166     Вызывает TileMapEditor->SetActivePaint(TileSetBeingEdited, SelectionTopLeft, SelectionDimensions)
169     Если (TileMapEditor->GetActiveTool() == ETileMapEditorTool::Eraser)
171       Вызывает TileMapEditor->SetActiveTool(ETileMapEditorTool::Paintbrush)
175   Вызывает RefreshSelectionRectangle()
```

<a id="sym-27110"></a>

## STileSetSelectorViewport::RefreshSelectionRectangle

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetSelectorViewport.cpp, строка 179 · function

```
void STileSetSelectorViewport::RefreshSelectionRectangle()
```

AST · строки 179–201

```
181 Если (FTileSetEditorViewportClient* ViewportClient = TypedViewportClient.Get())
183   Объявляет — UPaperTileSet* TileSetBeingEdited = TileSetPtr.Get();
185   Объявляет — const bool bHasSelection = (SelectionDimensions.X * SelectionDimensions.Y) > 0;
186   Записывает в ViewportClient->bHasValidPaintRectangle значение bHasSelection && (TileSetBeingEdited != nullptr)
188   Объявляет — const int32 TileIndex = (bHasSelection && (TileSetBeingEdited != nullptr)) ? (SelectionTopLeft.X + SelectionTopLeft.Y * TileSetBeingEdited->GetTileCountX()) : INDEX_NONE;
189   Записывает в ViewportClient->CurrentSelectedTileIndex значение TileIndex
191   Если (bHasSelection && (TileSetBeingEdited != nullptr))
193     Записывает в ViewportClient->ValidPaintRectangle.Color значение FLinearColor::White
195     Объявляет — const FIntPoint TopLeft = TileSetBeingEdited->GetTileUVFromTileXY(SelectionTopLeft);
196     Объявляет — const FIntPoint BottomRight = TileSetBeingEdited->GetTileUVFromTileXY(SelectionTopLeft + SelectionDimensions - FIntPoint(1,1)) + TileSetBeingEdited->GetTileSize();
197     Записывает в ViewportClient->ValidPaintRectangle.Dimensions значение BottomRight - TopLeft
198     Записывает в ViewportClient->ValidPaintRectangle.TopLeft значение TopLeft
```

<a id="sym-27111"></a>

## STileSetSelectorViewport::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetSelectorViewport.h, строка 17 · prototype

```
STileSetSelectorViewport::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnTileViewportSelectionChanged,const FIntPoint &,const FIntPoint &)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTileViewportSelectionChanged,const FIntPoint &,const FIntPoint &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-27112"></a>

## STileSetSelectorViewport::SLATE_BEGIN_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetSelectorViewport.h, строка 19 · function

```
STileSetSelectorViewport::SLATE_BEGIN_ARGS(STileSetSelectorViewport)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-27113"></a>

## STileSetSelectorViewport::~STileSetSelectorViewport

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetSelectorViewport.h, строка 22 · prototype

```
SLATE_END_ARGS () STileSetSelectorViewport::~STileSetSelectorViewport()
```

Реализация для этой записи пока не установлена.

<a id="sym-27114"></a>

## STileSetSelectorViewport::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetSelectorViewport.h, строка 24 · prototype

```
void STileSetSelectorViewport::Construct(const FArguments & InArgs,UPaperTileSet * InTileSet,class FEdModeTileMap * InTileMapEditor)
```

[Разбор связанной реализации](symbols-0028.md#sym-27103)

<a id="sym-27115"></a>

## STileSetSelectorViewport::ChangeTileSet

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetSelectorViewport.h, строка 26 · prototype

```
void STileSetSelectorViewport::ChangeTileSet(UPaperTileSet * InTileSet)
```

[Разбор связанной реализации](symbols-0028.md#sym-27104)

<a id="sym-27116"></a>

## STileSetSelectorViewport::GetTileSelectionChanged

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetSelectorViewport.h, строка 28 · function

```
FOnTileViewportSelectionChanged & STileSetSelectorViewport::GetTileSelectionChanged()
```

Границы Ctags · строки 28–31

```
30 Возвращает OnTileSelectionChanged
```

<a id="sym-27117"></a>

## STileSetSelectorViewport::RefreshSelectionRectangle

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetSelectorViewport.h, строка 33 · prototype

```
void STileSetSelectorViewport::RefreshSelectionRectangle()
```

[Разбор связанной реализации](symbols-0028.md#sym-27110)

<a id="sym-27118"></a>

## STileSetSelectorViewport::Tick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetSelectorViewport.h, строка 37 · prototype

```
void STileSetSelectorViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0028.md#sym-27107)

Комментарий исходника

```
SWidget interface
```

<a id="sym-27119"></a>

## STileSetSelectorViewport::GetTitleText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetSelectorViewport.h, строка 41 · prototype

```
FText STileSetSelectorViewport::GetTitleText() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27105)

Комментарий исходника

```
SPaperEditorViewport interface
```

<a id="sym-27120"></a>

## STileSetSelectorViewport::BindCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetSelectorViewport.h, строка 45 · prototype

```
void STileSetSelectorViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0028.md#sym-27106)

Комментарий исходника

```
SEditorViewport interface
```

<a id="sym-27121"></a>

## STileSetSelectorViewport::OnFocusViewportToSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetSelectorViewport.h, строка 46 · prototype

```
void STileSetSelectorViewport::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-0028.md#sym-27108)

<a id="sym-27122"></a>

## STileSetSelectorViewport::OnSelectionChanged

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSetSelectorViewport.h, строка 50 · prototype

```
void STileSetSelectorViewport::OnSelectionChanged(FMarqueeOperation Marquee,bool bIsPreview)
```

[Разбор связанной реализации](symbols-0028.md#sym-27109)

<a id="sym-27123"></a>

## UTileSheetPaddingFactory::UTileSheetPaddingFactory

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSheetPaddingFactory.cpp, строка 16 · function

```
UTileSheetPaddingFactory::UTileSheetPaddingFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–26

```
17 Инициализирует — : Super(ObjectInitializer)
19 Записывает в bCreateNew значение false
20 Записывает в bEditAfterNew значение true
21 Записывает в SupportedClass значение UTexture::StaticClass()
23 Записывает в ExtrusionAmount значение 2
24 Записывает в bPadToPowerOf2 значение true
25 Записывает в bFillWithTransparentBlack значение true
```

<a id="sym-27124"></a>

## UTileSheetPaddingFactory::FactoryCreateNew

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSheetPaddingFactory.cpp, строка 28 · function

```
UObject * UTileSheetPaddingFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 28–110

```
30 Вызывает check(SourceTileSet)
32 Объявляет — UTexture* SourceTexture = SourceTileSet->GetTileSheetTexture();
33 Вызывает check(SourceTexture)
35 Если (SourceTexture->Source.GetFormat() != TSF_BGRA8)
37   Вызывает UE_LOGF(LogPaper2DEditor, Error, "Tile sheet texture '%ls' is not BGRA8, cannot create a padded texture from it", *SourceTexture->GetName())
38   Возвращает nullptr
41 Объявляет — const int32 NumTilesX = SourceTileSet->GetTileCountX();
42 Объявляет — const int32 NumTilesY = SourceTileSet->GetTileCountY();
43 Объявляет — const FIntPoint TileSize = SourceTileSet->GetTileSize();
45 Если ((NumTilesX <= 0) || (NumTilesY <= 0))
47   Вызывает UE_LOGF(LogPaper2DEditor, Error, "Tile sheet texture '%ls' is too small to contain any tiles, cannot create a padded texture from it", *SourceTexture->GetName())
48   Возвращает nullptr
52 Объявляет — const uint32 NewMinTextureWidth = (uint32)(NumTilesX * (TileSize.X + 2 * ExtrusionAmount));
53 Объявляет — const uint32 NewMinTextureHeight = (uint32)(NumTilesY * (TileSize.Y + 2 * ExtrusionAmount));
55 Объявляет — const uint32 NewTextureWidth = bPadToPowerOf2 ? FMath::RoundUpToPowerOfTwo(NewMinTextureWidth) : NewMinTextureWidth;
56 Объявляет — const uint32 NewTextureHeight = bPadToPowerOf2 ? FMath::RoundUpToPowerOfTwo(NewMinTextureHeight) : NewMinTextureHeight;
58 Объявляет — UTexture2D* Result = NewObject<UTexture2D>(InParent, Name, Flags | RF_Transactional);
61 Записывает в Result->LODGroup значение SourceTexture->LODGroup
62 Записывает в Result->CompressionSettings значение SourceTexture->CompressionSettings
63 Записывает в Result->MipGenSettings значение bPadToPowerOf2 ? TMGS_FromTextureGroup : TMGS_NoMipmaps
64 Записывает в Result->DeferCompression значение true
66 Объявляет — const uint32 TextureDataSize = NewTextureWidth * NewTextureHeight * sizeof(FColor);
68 Объявляет — TArray<uint8> NewTextureData;
69 Вызывает NewTextureData.AddUninitialized(TextureDataSize)
70 Вызывает FMemory::Memset(NewTextureData.GetData(), bFillWithTransparentBlack ? 0x00 : 0xFF, TextureDataSize)
72 Цикл — for (int32 TileY = 0; TileY < NumTilesY; ++TileY)
74   Цикл — for (int32 TileX = 0; TileX < NumTilesX; ++TileX)
76     Объявляет — const FIntPoint TileUV = SourceTileSet->GetTileUVFromTileXY(FIntPoint(TileX, TileY));
78     Объявляет — TArray<uint8> DummyBuffer;
79     Вызывает FPaperAtlasTextureHelpers::ReadSpriteTexture(SourceTexture, TileUV, TileSize, DummyBuffer)
81     Объявляет — FPaperSpriteAtlasSlot Slot;
82     Записывает в Slot.X значение TileX * (TileSize.X + (2 * ExtrusionAmount))
83     Записывает в Slot.Y значение TileY * (TileSize.Y + (2 * ExtrusionAmount))
84     Записывает в Slot.Width значение TileSize.X
85     Записывает в Slot.Height значение TileSize.Y
86     Записывает в Slot.AtlasIndex значение 0
88     Вызывает FPaperAtlasTextureHelpers::CopyTextureRegionToAtlasTextureData(NewTextureData, NewTextureWidth, NewTextureHeight, sizeof(FColor), EPaperSpriteAtlasPadding::DilateBorder, ExtrusionAmount, DummyBuffer, TileSize, Slot)
92 Вызывает Result->Source.Init(NewTextureWidth, NewTextureHeight, 1, 1, TSF_BGRA8, NewTextureData.GetData())
94 Вызывает Result->UpdateResource()
95 Вызывает Result->PostEditChange()
98 Объявляет — const int32 ExcessWidth = (int32)(NewTextureWidth - NewMinTextureWidth);
99 Объявляет — const int32 ExcessHeight = (int32)(NewTextureHeight - NewMinTextureHeight);
100 Объявляет — FIntMargin BorderMargin(ExtrusionAmount, ExtrusionAmount, ExtrusionAmount + ExcessWidth, ExtrusionAmount + ExcessHeight);
103 Вызывает SourceTileSet->Modify()
104 Вызывает SourceTileSet->SetTileSheetTexture(Result)
105 Вызывает SourceTileSet->SetMargin(BorderMargin)
106 Вызывает SourceTileSet->SetPerTileSpacing(FIntPoint(2 * ExtrusionAmount, 2 * ExtrusionAmount))
107 Вызывает SourceTileSet->PostEditChange()
109 Возвращает Result
```

<a id="sym-27125"></a>

## UTileSheetPaddingFactory::FactoryCreateNew

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/TileSetEditor/TileSheetPaddingFactory.h, строка 37 · prototype

```
UObject * UTileSheetPaddingFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0028.md#sym-27124)

Комментарий исходника

```
UFactory interface
```

<a id="sym-27126"></a>

## IPaper2DEditorModule::GetSpriteEditorMenuExtensibilityManager

Plugins/2D/Paper2D/Source/Paper2DEditor/Public/Paper2DEditorModule.h, строка 16 · function

```
TSharedPtr<class FExtensibilityManager> IPaper2DEditorModule::GetSpriteEditorMenuExtensibilityManager()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 16–16

```
16 Возвращает nullptr
```

<a id="sym-27127"></a>

## IPaper2DEditorModule::GetSpriteEditorToolBarExtensibilityManager

Plugins/2D/Paper2D/Source/Paper2DEditor/Public/Paper2DEditorModule.h, строка 17 · function

```
TSharedPtr<class FExtensibilityManager> IPaper2DEditorModule::GetSpriteEditorToolBarExtensibilityManager()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 17–17

```
17 Возвращает nullptr
```

<a id="sym-27128"></a>

## IPaper2DEditorModule::GetFlipbookEditorMenuExtensibilityManager

Plugins/2D/Paper2D/Source/Paper2DEditor/Public/Paper2DEditorModule.h, строка 19 · function

```
TSharedPtr<class FExtensibilityManager> IPaper2DEditorModule::GetFlipbookEditorMenuExtensibilityManager()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 19–19

```
19 Возвращает nullptr
```

<a id="sym-27129"></a>

## IPaper2DEditorModule::GetFlipbookEditorToolBarExtensibilityManager

Plugins/2D/Paper2D/Source/Paper2DEditor/Public/Paper2DEditorModule.h, строка 20 · function

```
TSharedPtr<class FExtensibilityManager> IPaper2DEditorModule::GetFlipbookEditorToolBarExtensibilityManager()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 20–20

```
20 Возвращает nullptr
```

<a id="sym-27130"></a>

## IPaper2DEditorModule::GetPaper2DAssetCategory

Plugins/2D/Paper2D/Source/Paper2DEditor/Public/Paper2DEditorModule.h, строка 22 · prototype

```
uint32 IPaper2DEditorModule::GetPaper2DAssetCategory() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-27131"></a>

## FPaperFlipbookHelpers::ExtractFlipbooksFromSprites

Plugins/2D/Paper2D/Source/Paper2DEditor/Public/PaperFlipbookHelpers.h, строка 25 · prototype

```
UE_API void FPaperFlipbookHelpers::ExtractFlipbooksFromSprites(TMap<FString,TArray<UPaperSprite * >> & OutSpriteFlipbookMap,const TArray<UPaperSprite * > & Sprites,const TArray<FString> & SpriteNames)
```

[Разбор связанной реализации](symbols-0027.md#sym-26058)

Комментарий исходника

```
Try and best guess split up the sprites into multiple flipbooks based on names
Numbers are naturally sorted
Eg. Walk01, Walk02, Run01, Run02 -> Walk (Walk01, Walk02), Run (Run01, Run02) if autoGroup is true
All ungrouped sprites are stored in one flipbook
Expected input:
Sprites array contains valid sprites
SpriteNames contains an array of sprite names (parallel to Sprites)
or, an empty array if Sprite->GetName() is to be used.
```

<a id="sym-27132"></a>

## FPaperFlipbookHelpers::GetCleanerSpriteName

Plugins/2D/Paper2D/Source/Paper2DEditor/Public/PaperFlipbookHelpers.h, строка 29 · prototype

```
UE_API FString FPaperFlipbookHelpers::GetCleanerSpriteName(const FString & Name)
```

[Разбор связанной реализации](symbols-0027.md#sym-26056)

<a id="sym-27133"></a>

## FPaperFlipbookHelpers::ExtractSpriteNumber

Plugins/2D/Paper2D/Source/Paper2DEditor/Public/PaperFlipbookHelpers.h, строка 30 · prototype

```
UE_API bool FPaperFlipbookHelpers::ExtractSpriteNumber(const FString & String,FString & BareString,int32 & Number)
```

[Разбор связанной реализации](symbols-0027.md#sym-26057)

<a id="sym-27134"></a>

## FPaperFlipbookHelpers::FPaperFlipbookHelpers

Plugins/2D/Paper2D/Source/Paper2DEditor/Public/PaperFlipbookHelpers.h, строка 32 · function

```
FPaperFlipbookHelpers::FPaperFlipbookHelpers()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-27135"></a>

## FPaperJSONHelpers::ReadString

Plugins/2D/Paper2D/Source/Paper2DEditor/Public/PaperJSONHelpers.h, строка 19 · prototype

```
UE_API FString FPaperJSONHelpers::ReadString(TSharedPtr<class FJsonObject> Item,const FString & Key,const FString & DefaultValue)
```

[Разбор связанной реализации](symbols-0027.md#sym-26074)

Комментарий исходника

```
returns the value of Key in Item, or DefaultValue if the Key is missing or the wrong type
```

<a id="sym-27136"></a>

## FPaperJSONHelpers::ReadObject

Plugins/2D/Paper2D/Source/Paper2DEditor/Public/PaperJSONHelpers.h, строка 22 · prototype

```
UE_API TSharedPtr<class FJsonObject> FPaperJSONHelpers::ReadObject(TSharedPtr<class FJsonObject> Item,const FString & Key)
```

[Разбор связанной реализации](symbols-0027.md#sym-26075)

Комментарий исходника

```
Returns the object named Key or nullptr if it is missing or the wrong type
```

<a id="sym-27137"></a>

## FPaperJSONHelpers::ReadArray

Plugins/2D/Paper2D/Source/Paper2DEditor/Public/PaperJSONHelpers.h, строка 25 · prototype

```
UE_API const TArray<TSharedPtr<FJsonValue>> & FPaperJSONHelpers::ReadArray(TSharedPtr<class FJsonObject> Item,const FString & Key)
```

[Разбор связанной реализации](symbols-0027.md#sym-26076)

Комментарий исходника

```
Returns the array named Key or nullptr if it is missing or the wrong type
```

<a id="sym-27138"></a>

## FPaperJSONHelpers::ReadBoolean

Plugins/2D/Paper2D/Source/Paper2DEditor/Public/PaperJSONHelpers.h, строка 28 · prototype

```
UE_API bool FPaperJSONHelpers::ReadBoolean(const TSharedPtr<class FJsonObject> Item,const FString & Key,bool bDefaultIfMissing)
```

[Разбор связанной реализации](symbols-0027.md#sym-26077)

Комментарий исходника

```
Returns the bool named Key or bDefaultIfMissing if it is missing or the wrong type (note: no way to determine errors!)
```

<a id="sym-27139"></a>

## FPaperJSONHelpers::ReadFloatNoDefault

Plugins/2D/Paper2D/Source/Paper2DEditor/Public/PaperJSONHelpers.h, строка 31 · prototype

```
UE_API bool FPaperJSONHelpers::ReadFloatNoDefault(const TSharedPtr<class FJsonObject> Item,const FString & Key,float & Out_Value)
```

[Разбор связанной реализации](symbols-0027.md#sym-26078)

Комментарий исходника

```
Returns true if the field named Key is a Number, populating Out_Value, or false if it is missing or the wrong type (Out_Value is set to 0.0f on failure)
```

<a id="sym-27140"></a>

## FPaperJSONHelpers::ReadFloatNoDefault

Plugins/2D/Paper2D/Source/Paper2DEditor/Public/PaperJSONHelpers.h, строка 34 · prototype

```
UE_API bool FPaperJSONHelpers::ReadFloatNoDefault(const TSharedPtr<class FJsonObject> Item,const FString & Key,double & Out_Value)
```

[Разбор связанной реализации](symbols-0027.md#sym-26079)

Комментарий исходника

```
Returns true if the field named Key is a Number, populating Out_Value, or false if it is missing or the wrong type (Out_Value is set to 0.0f on failure)
```

<a id="sym-27141"></a>

## FPaperJSONHelpers::ReadIntegerNoDefault

Plugins/2D/Paper2D/Source/Paper2DEditor/Public/PaperJSONHelpers.h, строка 37 · prototype

```
UE_API bool FPaperJSONHelpers::ReadIntegerNoDefault(const TSharedPtr<class FJsonObject> Item,const FString & Key,int32 & Out_Value)
```

[Разбор связанной реализации](symbols-0027.md#sym-26080)

Комментарий исходника

```
Returns true if the field named Key is a Number (truncating it to an integer), populating Out_Value, or false if it is missing or the wrong type (Out_Value is set to 0 on failure)
```

<a id="sym-27142"></a>

## FPaperJSONHelpers::ReadRectangle

Plugins/2D/Paper2D/Source/Paper2DEditor/Public/PaperJSONHelpers.h, строка 40 · prototype

```
UE_API bool FPaperJSONHelpers::ReadRectangle(const TSharedPtr<class FJsonObject> Item,const FString & Key,FIntPoint & Out_XY,FIntPoint & Out_WH)
```

[Разбор связанной реализации](symbols-0027.md#sym-26081)

Комментарий исходника

```
Returns true if the object named Key is a struct containing four integers (x,y,w,h), populating XY and WH with the values)
```

<a id="sym-27143"></a>

## FPaperJSONHelpers::ReadSize

Plugins/2D/Paper2D/Source/Paper2DEditor/Public/PaperJSONHelpers.h, строка 43 · prototype

```
UE_API bool FPaperJSONHelpers::ReadSize(const TSharedPtr<class FJsonObject> Item,const FString & Key,FVector2D & Out_WH)
```

[Разбор связанной реализации](symbols-0027.md#sym-26082)

Комментарий исходника

```
Returns true if the object named Key is a struct containing two floats (w,h), populating WH with the values)
```

<a id="sym-27144"></a>

## FPaperJSONHelpers::ReadXY

Plugins/2D/Paper2D/Source/Paper2DEditor/Public/PaperJSONHelpers.h, строка 46 · prototype

```
UE_API bool FPaperJSONHelpers::ReadXY(const TSharedPtr<class FJsonObject> Item,const FString & Key,FVector2D & Out_WH)
```

[Разбор связанной реализации](symbols-0027.md#sym-26083)

Комментарий исходника

```
Returns true if the object named Key is a struct containing two floats (x,y), populating WH with the values)
```

<a id="sym-27145"></a>

## FPaperJSONHelpers::ReadIntPoint

Plugins/2D/Paper2D/Source/Paper2DEditor/Public/PaperJSONHelpers.h, строка 49 · prototype

```
UE_API bool FPaperJSONHelpers::ReadIntPoint(const TSharedPtr<class FJsonObject> Item,const FString & Key,FIntPoint & Out_XY)
```

[Разбор связанной реализации](symbols-0027.md#sym-26084)

Комментарий исходника

```
Returns true if the object named Key is a struct containing two floats (x,y), populating XY with the values)
```

<a id="sym-27146"></a>

## FPaperJSONHelpers::FPaperJSONHelpers

Plugins/2D/Paper2D/Source/Paper2DEditor/Public/PaperJSONHelpers.h, строка 52 · function

```
FPaperJSONHelpers::FPaperJSONHelpers()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-27147"></a>

## ParseJSON

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.cpp, строка 19 · function

```
TSharedPtr<FJsonObject> ParseJSON(const FString & FileContents,const FString & NameForErrors,bool bSilent)
```

AST · строки 19–49

```
22 Если (!FileContents.IsEmpty())
24   Объявляет — const TSharedRef< TJsonReader<> >& Reader = TJsonReaderFactory<>::Create(FileContents);
26   Объявляет — TSharedPtr<FJsonObject> SpriteDescriptorObject;
27   Если (FJsonSerializer::Deserialize(Reader, SpriteDescriptorObject) && SpriteDescriptorObject.IsValid())
30     Возвращает SpriteDescriptorObject
32   Иначе
34     Если (!bSilent)
36       Вызывает UE_LOGF(LogPaperSpriteSheetImporter, Warning, "Failed to parse sprite descriptor file '%ls'.  Error: '%ls'", *NameForErrors, *Reader->GetErrorMessage())
38     Возвращает nullptr
41 Иначе
43   Если (!bSilent)
45     Вызывает UE_LOGF(LogPaperSpriteSheetImporter, Warning, "Sprite descriptor file '%ls' was empty.  This sprite cannot be imported.", *NameForErrors)
47   Возвращает nullptr
```

<a id="sym-27148"></a>

## ParseJSON

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.cpp, строка 51 · function

```
TSharedPtr<FJsonObject> ParseJSON(FArchive * const Stream,const FString & NameForErrors,bool bSilent)
```

AST · строки 51–69

```
53 Объявляет — const TSharedRef< TJsonReader<> >& Reader = TJsonReaderFactory<>::Create(Stream);
55 Объявляет — TSharedPtr<FJsonObject> SpriteDescriptorObject;
56 Если (FJsonSerializer::Deserialize(Reader, SpriteDescriptorObject) && SpriteDescriptorObject.IsValid())
59   Возвращает SpriteDescriptorObject
61 Иначе
63   Если (!bSilent)
65     Вызывает UE_LOGF(LogPaperSpriteSheetImporter, Warning, "Failed to parse sprite descriptor file '%ls'.  Error: '%ls'", *NameForErrors, *Reader->GetErrorMessage())
67   Возвращает nullptr
```

<a id="sym-27149"></a>

## ParseMetaBlock

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.cpp, строка 71 · function

```
bool ParseMetaBlock(const FString & NameForErrors,TSharedPtr<FJsonObject> & SpriteDescriptorObject,FString & OutImage,bool bSilent)
```

AST · строки 71–135

```
73 Объявляет — bool bLoadedSuccessfully = true;
74 Объявляет — TSharedPtr<FJsonObject> MetaBlock = FPaperJSONHelpers::ReadObject(SpriteDescriptorObject, TEXT("meta"));
75 Если (MetaBlock.IsValid())
85   Объявляет — const FString AppName = FPaperJSONHelpers::ReadString(MetaBlock, TEXT("app"), TEXT(""));
86   Записывает в OutImage значение FPaperJSONHelpers::ReadString(MetaBlock, TEXT("image"), TEXT(""))
88   Объявляет — const FString FlashPrefix(TEXT("Adobe Flash"));
89   Объявляет — const FString TexturePackerPrefix(TEXT("http://www.codeandweb.com/texturepacker"));
91   Если (AppName.StartsWith(FlashPrefix) || AppName.StartsWith(TexturePackerPrefix))
94     Если (!bSilent)
96       Вызывает UE_LOGF(LogPaperSpriteSheetImporter, Log, "Parsing sprite sheet exported from '%ls'", *AppName)
99   Иначе
99     Если (!AppName.IsEmpty())
102       Если (!bSilent)
104         Вызывает UE_LOGF(LogPaperSpriteSheetImporter, Warning, "Unexpected 'app' named '%ls' while parsing sprite descriptor file '%ls'.  Parsing will continue but the format may not be fully supported", *AppName, *NameForErrors)
107     Иначе
110       Если (!bSilent)
112         Вызывает UE_LOGF(LogPaperSpriteSheetImporter, Warning, "Failed to parse sprite descriptor file '%ls'.  Expected 'app' key indicating the exporter (might not be a sprite sheet)", *NameForErrors)
114       Записывает в bLoadedSuccessfully значение false
117   Если (OutImage.IsEmpty())
119     Если (!bSilent)
121       Вызывает UE_LOGF(LogPaperSpriteSheetImporter, Warning, "Failed to parse sprite descriptor file '%ls'.  Expected valid 'image' tag", *NameForErrors)
123     Записывает в bLoadedSuccessfully значение false
126 Иначе
128   Если (!bSilent)
130     Вызывает UE_LOGF(LogPaperSpriteSheetImporter, Warning, "Failed to parse sprite descriptor file '%ls'.  Missing meta block", *NameForErrors)
132   Записывает в bLoadedSuccessfully значение false
134 Возвращает bLoadedSuccessfully
```

<a id="sym-27150"></a>

## ParseFrame

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.cpp, строка 137 · function

```
bool ParseFrame(TSharedPtr<FJsonObject> & FrameData,FSpriteFrame & OutFrame)
```

AST · строки 137–187

```
139 Объявляет — bool bReadFrameSuccessfully = true;
148 Записывает в OutFrame.bRotated значение FPaperJSONHelpers::ReadBoolean(FrameData, TEXT("rotated"), false)
149 Записывает в OutFrame.bTrimmed значение FPaperJSONHelpers::ReadBoolean(FrameData, TEXT("trimmed"), false)
151 Записывает в bReadFrameSuccessfully значение bReadFrameSuccessfully && FPaperJSONHelpers::ReadRectangle(FrameData, "frame", /*out*/ OutFrame.SpritePosInSheet, /*out*/ OutFrame.SpriteSizeInSheet)
153 Если (OutFrame.bTrimmed)
155   Записывает в bReadFrameSuccessfully значение bReadFrameSuccessfully && FPaperJSONHelpers::ReadSize(FrameData, "sourceSize", /*out*/ OutFrame.ImageSourceSize)
156   Записывает в bReadFrameSuccessfully значение bReadFrameSuccessfully && FPaperJSONHelpers::ReadRectangle(FrameData, "spriteSourceSize", /*out*/ OutFrame.SpriteSourcePos, /*out*/ OutFrame.SpriteSourceSize)
158 Иначе
160   Записывает в OutFrame.SpriteSourcePos значение FIntPoint::ZeroValue
161   Записывает в OutFrame.SpriteSourceSize значение OutFrame.SpriteSizeInSheet
162   Записывает в OutFrame.ImageSourceSize значение OutFrame.SpriteSizeInSheet
165 Если (!FPaperJSONHelpers::ReadXY(FrameData, "pivot", /*out*/ OutFrame.Pivot))
167   Записывает в OutFrame.Pivot.X значение 0.5f
168   Записывает в OutFrame.Pivot.Y значение 0.5f
172 Если (OutFrame.bRotated)
175   Записывает в OutFrame.SpriteSourcePos.Y значение OutFrame.ImageSourceSize.Y - OutFrame.SpriteSourcePos.Y - OutFrame.SpriteSizeInSheet.Y
179   Вызывает Swap(OutFrame.SpriteSizeInSheet.X, OutFrame.SpriteSizeInSheet.Y)
180   Вызывает Swap(OutFrame.ImageSourceSize.X, OutFrame.ImageSourceSize.Y)
182   Вызывает Swap(OutFrame.SpriteSourcePos.X, OutFrame.SpriteSourcePos.Y)
183   Вызывает Swap(OutFrame.SpriteSourceSize.X, OutFrame.SpriteSourceSize.Y)
186 Возвращает bReadFrameSuccessfully
```

<a id="sym-27151"></a>

## ParseFramesFromSpriteHash

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.cpp, строка 189 · function

```
bool ParseFramesFromSpriteHash(TSharedPtr<FJsonObject> ObjectBlock,TArray<FSpriteFrame> & OutSpriteFrames,TSet<FName> & FrameNames)
```

AST · строки 189–241

```
191 Вызывает GWarn->BeginSlowTask(NSLOCTEXT("Paper2D", "PaperJsonImporterFactory_ParsingSpriteFrame", "Parsing Sprite Frame"), true, true)
192 Объявляет — bool bLoadedSuccessfully = true;
195 Объявляет — int32 FrameCount = 0;
196 Цикл — for (auto FrameIt = ObjectBlock->Values.CreateIterator(); FrameIt; ++FrameIt)
198   Вызывает GWarn->StatusUpdate(FrameCount, ObjectBlock->Values.Num(), NSLOCTEXT("Paper2D", "PaperJsonImporterFactory_ParsingSpriteFrames", "Parsing Sprite Frames"))
200   Объявляет — bool bReadFrameSuccessfully = true;
202   Объявляет — FSpriteFrame Frame;
203   Записывает в Frame.FrameName значение FName(FrameIt.Key())
205   Если (FrameNames.Contains(Frame.FrameName))
207     Записывает в bReadFrameSuccessfully значение false
209   Иначе
211     Вызывает FrameNames.Add(Frame.FrameName)
214   Объявляет — TSharedPtr<FJsonValue> FrameDataAsValue = FrameIt.Value();
215   Объявляет — TSharedPtr<FJsonObject> FrameData;
216   Если (FrameDataAsValue->Type == EJson::Object)
218     Записывает в FrameData значение FrameDataAsValue->AsObject()
219     Записывает в bReadFrameSuccessfully значение bReadFrameSuccessfully && ParseFrame(FrameData, /*out*/Frame)
221   Иначе
223     Записывает в bReadFrameSuccessfully значение false
226   Если (bReadFrameSuccessfully)
228     Вызывает OutSpriteFrames.Add(Frame)
230   Иначе
232     Вызывает UE_LOGF(LogPaperSpriteSheetImporter, Warning, "Frame %ls is in an unexpected format", *Frame.FrameName.ToString())
233     Записывает в bLoadedSuccessfully значение false
236   Операция — FrameCount++
239 Вызывает GWarn->EndSlowTask()
240 Возвращает bLoadedSuccessfully
```

<a id="sym-27152"></a>

## ParseFramesFromSpriteArray

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.cpp, строка 243 · function

```
bool ParseFramesFromSpriteArray(const TArray<TSharedPtr<FJsonValue>> & ArrayBlock,TArray<FSpriteFrame> & OutSpriteFrames,TSet<FName> & FrameNames)
```

AST · строки 243–299

```
245 Вызывает GWarn->BeginSlowTask(NSLOCTEXT("Paper2D", "PaperJsonImporterFactory_ParsingSpriteFrame", "Parsing Sprite Frame"), true, true)
246 Объявляет — bool bLoadedSuccessfully = true;
249 Цикл — for (int32 FrameCount = 0; FrameCount < ArrayBlock.Num(); ++FrameCount)
251   Вызывает GWarn->StatusUpdate(FrameCount, ArrayBlock.Num(), NSLOCTEXT("Paper2D", "PaperJsonImporterFactory_ParsingSpriteFrames", "Parsing Sprite Frames"))
252   Объявляет — bool bReadFrameSuccessfully = true;
253   Объявляет — FSpriteFrame Frame;
255   Объявляет — const TSharedPtr<FJsonValue>& FrameDataAsValue = ArrayBlock[FrameCount];
256   Если (FrameDataAsValue->Type == EJson::Object)
258     Объявляет — TSharedPtr<FJsonObject> FrameData;
259     Записывает в FrameData значение FrameDataAsValue->AsObject()
261     Объявляет — FString FrameFilename = FPaperJSONHelpers::ReadString(FrameData, TEXT("filename"), TEXT(""));
262     Если (!FrameFilename.IsEmpty())
264       Записывает в Frame.FrameName значение FName(*FrameFilename)
265       Если (FrameNames.Contains(Frame.FrameName))
267         Записывает в bReadFrameSuccessfully значение false
269       Иначе
271         Вызывает FrameNames.Add(Frame.FrameName)
274       Записывает в bReadFrameSuccessfully значение bReadFrameSuccessfully && ParseFrame(FrameData, /*out*/Frame)
276     Иначе
278       Записывает в bReadFrameSuccessfully значение false
281   Иначе
283     Записывает в bReadFrameSuccessfully значение false
286   Если (bReadFrameSuccessfully)
288     Вызывает OutSpriteFrames.Add(Frame)
290   Иначе
292     Вызывает UE_LOGF(LogPaperSpriteSheetImporter, Warning, "Frame %ls is in an unexpected format", *Frame.FrameName.ToString())
293     Записывает в bLoadedSuccessfully значение false
297 Вызывает GWarn->EndSlowTask()
298 Возвращает bLoadedSuccessfully
```

<a id="sym-27153"></a>

## GetBestPivotType

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.cpp, строка 301 · function

```
ESpritePivotMode::Type GetBestPivotType(FVector2D JsonPivot)
```

AST · строки 301–344

```
304 Если (JsonPivot.X == 0 && JsonPivot.Y == 0)
306   Возвращает ESpritePivotMode::Top_Left
308 Иначе
308   Если (JsonPivot.X == 0.5f && JsonPivot.Y == 0)
310     Возвращает ESpritePivotMode::Top_Center
312   Иначе
312     Если (JsonPivot.X == 1.0f && JsonPivot.Y == 0)
314       Возвращает ESpritePivotMode::Top_Right
316     Иначе
316       Если (JsonPivot.X == 0 && JsonPivot.Y == 0.5f)
318         Возвращает ESpritePivotMode::Center_Left
320       Иначе
320         Если (JsonPivot.X == 0.5f && JsonPivot.Y == 0.5f)
322           Возвращает ESpritePivotMode::Center_Center
324         Иначе
324           Если (JsonPivot.X == 1.0f && JsonPivot.Y == 0.5f)
326             Возвращает ESpritePivotMode::Center_Right
328           Иначе
328             Если (JsonPivot.X == 0 && JsonPivot.Y == 1.0f)
330               Возвращает ESpritePivotMode::Bottom_Left
332             Иначе
332               Если (JsonPivot.X == 0.5f && JsonPivot.Y == 1.0f)
334                 Возвращает ESpritePivotMode::Bottom_Center
336               Иначе
336                 Если (JsonPivot.X == 1.0f && JsonPivot.Y == 1.0f)
338                   Возвращает ESpritePivotMode::Bottom_Right
340                 Иначе
342                   Возвращает ESpritePivotMode::Custom
```

<a id="sym-27154"></a>

## FPaperJsonSpriteSheetImporter::FPaperJsonSpriteSheetImporter

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.cpp, строка 349 · function

```
FPaperJsonSpriteSheetImporter::FPaperJsonSpriteSheetImporter()
```

AST · строки 349–356

```
350 Инициализирует — : ImageTexture(nullptr) , NormalMapTexture(nullptr) , bIsReimporting(false) , ExistingBaseTexture(nullptr) , ExistingNormalMapTexture(nullptr)
355 Пустое тело функции.
```

<a id="sym-27155"></a>

## FPaperJsonSpriteSheetImporter::SetReimportData

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.cpp, строка 358 · function

```
void FPaperJsonSpriteSheetImporter::SetReimportData(const TArray<FString> & ExistingSpriteNames,const TArray<TSoftObjectPtr<class UPaperSprite>> & ExistingSpriteSoftPtrs)
```

AST · строки 358–374

```
360 Вызывает check(ExistingSpriteNames.Num() == ExistingSpriteSoftPtrs.Num())
361 Если (ExistingSpriteNames.Num() == ExistingSpriteSoftPtrs.Num())
363   Цикл — for (int i = 0; i < ExistingSpriteSoftPtrs.Num(); ++i)
365     Объявляет — const TSoftObjectPtr<class UPaperSprite> SpriteSoftPtr = ExistingSpriteSoftPtrs[i];
366     Объявляет — UPaperSprite* LoadedSprite = SpriteSoftPtr.LoadSynchronous();
367     Если (LoadedSprite != nullptr)
369       Вызывает ExistingSprites.Add(ExistingSpriteNames[i], LoadedSprite)
373 Записывает в bIsReimporting значение true
```

<a id="sym-27156"></a>

## FPaperJsonSpriteSheetImporter::Import

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.cpp, строка 376 · function

```
bool FPaperJsonSpriteSheetImporter::Import(TSharedPtr<FJsonObject> SpriteDescriptorObject,const FString & NameForErrors,bool bSilent)
```

AST · строки 376–416

```
378 Объявляет — bool bLoadedSuccessfully = ParseMetaBlock(NameForErrors, SpriteDescriptorObject, /*out*/ ImageName, bSilent);
379 Если (bLoadedSuccessfully)
381   Объявляет — TSharedPtr<FJsonObject> ObjectFrameBlock = FPaperJSONHelpers::ReadObject(SpriteDescriptorObject, TEXT("frames"));
382   Объявляет — TSet<FName> FrameNames;
384   Если (ObjectFrameBlock.IsValid())
386     Записывает в bLoadedSuccessfully значение ParseFramesFromSpriteHash(ObjectFrameBlock, /*out*/Frames, /*inout*/FrameNames)
388   Иначе
391     Объявляет — TArray<TSharedPtr<FJsonValue>> ArrayBlock = FPaperJSONHelpers::ReadArray(SpriteDescriptorObject, TEXT("frames"));
392     Если (ArrayBlock.Num() > 0)
394       Записывает в bLoadedSuccessfully значение ParseFramesFromSpriteArray(ArrayBlock, /*out*/Frames, /*inout*/FrameNames)
396     Иначе
398       Если (!bSilent)
400         Вызывает UE_LOGF(LogPaperSpriteSheetImporter, Warning, "Failed to parse sprite descriptor file '%ls'.  Missing frames block", *NameForErrors)
402       Записывает в bLoadedSuccessfully значение false
406   Если (bLoadedSuccessfully && (Frames.Num() == 0))
408     Если (!bSilent)
410       Вызывает UE_LOGF(LogPaperSpriteSheetImporter, Warning, "Failed to parse sprite descriptor file '%ls'.  No frames loaded", *NameForErrors)
412     Записывает в bLoadedSuccessfully значение false
415 Возвращает bLoadedSuccessfully
```

<a id="sym-27157"></a>

## FPaperJsonSpriteSheetImporter::CanImportJSON

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.cpp, строка 418 · function

```
bool FPaperJsonSpriteSheetImporter::CanImportJSON(const FString & FileContents)
```

AST · строки 418–428

```
420 Объявляет — TSharedPtr<FJsonObject> SpriteDescriptorObject = ParseJSON(FileContents, FString(), /*bSilent=*/ true);
421 Если (SpriteDescriptorObject.IsValid())
423   Объявляет — FString Unused;
424   Возвращает ParseMetaBlock(FString(), SpriteDescriptorObject, /*out*/ Unused, /*bSilent=*/ true)
427 Возвращает false
```

<a id="sym-27158"></a>

## FPaperJsonSpriteSheetImporter::ImportFromString

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.cpp, строка 430 · function

```
bool FPaperJsonSpriteSheetImporter::ImportFromString(const FString & FileContents,const FString & NameForErrors,bool bSilent)
```

AST · строки 430–434

```
432 Объявляет — TSharedPtr<FJsonObject> SpriteDescriptorObject = ParseJSON(FileContents, NameForErrors, bSilent);
433 Возвращает SpriteDescriptorObject.IsValid() && Import(SpriteDescriptorObject, NameForErrors, bSilent)
```

<a id="sym-27159"></a>

## FPaperJsonSpriteSheetImporter::ImportFromArchive

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.cpp, строка 436 · function

```
bool FPaperJsonSpriteSheetImporter::ImportFromArchive(FArchive * Archive,const FString & NameForErrors,bool bSilent)
```

AST · строки 436–440

```
438 Объявляет — TSharedPtr<FJsonObject> SpriteDescriptorObject = ParseJSON(Archive, NameForErrors, bSilent);
439 Возвращает SpriteDescriptorObject.IsValid() && Import(SpriteDescriptorObject, NameForErrors, bSilent)
```

<a id="sym-27160"></a>

## FPaperJsonSpriteSheetImporter::ImportTextures

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.cpp, строка 442 · function

```
bool FPaperJsonSpriteSheetImporter::ImportTextures(const FString & LongPackagePath,const FString & SourcePath)
```

AST · строки 442–501

```
444 Объявляет — bool bLoadedSuccessfully = true;
445 Объявляет — const FString TargetSubPath = LongPackagePath / TEXT("Textures");
448 Объявляет — const FString SourceSheetImageFilename = FPaths::Combine(*SourcePath, *ImageName);
449 Записывает в ImageTexture значение ImportOrReimportTexture((bIsReimporting && (ExistingBaseTextureName == ImageName)) ? ExistingBaseTexture : nullptr, SourceSheetImageFilename, TargetSubPath)
450 Если (ImageTexture == nullptr)
452   Вызывает UE_LOGF(LogPaperSpriteSheetImporter, Warning, "Failed to import sprite sheet image '%ls'.", *SourceSheetImageFilename)
453   Записывает в bLoadedSuccessfully значение false
459 Если (bIsReimporting && (ExistingBaseTextureName == ImageName) && (ExistingNormalMapTexture != nullptr))
461   Если (FReimportManager::Instance()->Reimport(ExistingNormalMapTexture, /*bAskForNewFileIfMissing=*/ true))
463     Записывает в NormalMapTexture значение ExistingNormalMapTexture
464     Записывает в ComputedNormalMapName значение ExistingNormalMapTextureName
469 Если (NormalMapTexture == nullptr)
471   Объявляет — const UPaperImporterSettings* ImporterSettings = GetDefault<UPaperImporterSettings>();
474   Объявляет — const FString ImageNameNoExtension = FPaths::GetBaseFilename(ImageName);
475   Объявляет — const FString ImageTypeExtension = FPaths::GetExtension(ImageName, /*bIncludeDot=*/ true);
476   Объявляет — const FString NormalMapNameNoSuffix = ImporterSettings->RemoveSuffixFromBaseMapName(ImageNameNoExtension);
478   Объявляет — TArray<FString> NamesToTest;
479   Вызывает ImporterSettings->GenerateNormalMapNamesToTest(NormalMapNameNoSuffix, /*inout*/ NamesToTest)
480   Вызывает ImporterSettings->GenerateNormalMapNamesToTest(ImageNameNoExtension, /*inout*/ NamesToTest)
483   Перебор — for (const FString& NameToTestNoExtension : NamesToTest)
485     Объявляет — const FString NameToTest = NameToTestNoExtension + ImageTypeExtension;
486     Объявляет — const FString NormalMapSourceImageFilename = FPaths::Combine(*SourcePath, *NameToTest);
488     Если (FPaths::FileExists(NormalMapSourceImageFilename))
490       Записывает в NormalMapTexture значение ImportTexture(NormalMapSourceImageFilename, TargetSubPath)
491       Если (NormalMapTexture != nullptr)
493         Записывает в ComputedNormalMapName значение NameToTest
495       Выходит из ближайшего цикла или switch — break;
500 Возвращает bLoadedSuccessfully
```

<a id="sym-27161"></a>

## FPaperJsonSpriteSheetImporter::ImportOrReimportTexture

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.cpp, строка 503 · function

```
UTexture2D * FPaperJsonSpriteSheetImporter::ImportOrReimportTexture(UTexture2D * ExistingTexture,const FString & TextureSourcePath,const FString & DestinationAssetFolder)
```

AST · строки 503–523

```
505 Объявляет — UTexture2D* ResultTexture = nullptr;
508 Если (ExistingTexture != nullptr)
510   Если (FReimportManager::Instance()->Reimport(ExistingTexture, /*bAskForNewFileIfMissing=*/ true))
512     Записывает в ResultTexture значение ExistingTexture
517 Если (ResultTexture == nullptr)
519   Записывает в ResultTexture значение ImportTexture(TextureSourcePath, DestinationAssetFolder)
522 Возвращает ResultTexture
```

<a id="sym-27162"></a>

## FPaperJsonSpriteSheetImporter::ImportTexture

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.cpp, строка 525 · function

```
UTexture2D * FPaperJsonSpriteSheetImporter::ImportTexture(const FString & TextureSourcePath,const FString & DestinationAssetFolder)
```

AST · строки 525–542

```
527 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
529 Объявляет — TArray<FString> TextureFileNames;
530 Вызывает TextureFileNames.Add(TextureSourcePath)
531 Объявляет — TArray<UObject*> ImportedSheets = AssetToolsModule.Get().ImportAssets(TextureFileNames, DestinationAssetFolder);
533 Объявляет — UTexture2D* ImportedTexture = (ImportedSheets.Num() > 0) ? Cast<UTexture2D>(ImportedSheets[0]) : nullptr;
535 Если (ImportedTexture != nullptr)
538   Вызывает GetDefault<UPaperImporterSettings>()->ApplyTextureSettings(ImportedTexture)
541 Возвращает ImportedTexture
```

<a id="sym-27163"></a>

## FPaperJsonSpriteSheetImporter::FindExistingSprite

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.cpp, строка 544 · function

```
UPaperSprite * FPaperJsonSpriteSheetImporter::FindExistingSprite(const FString & Name)
```

Возвращает результат ExistingSprites.FindRef с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 544–547

```
546 Возвращает ExistingSprites.FindRef(Name)
```

<a id="sym-27164"></a>

## FPaperJsonSpriteSheetImporter::PerformImport

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.cpp, строка 549 · function

```
bool FPaperJsonSpriteSheetImporter::PerformImport(const FString & LongPackagePath,EObjectFlags Flags,UPaperSpriteSheet * SpriteSheet)
```

AST · строки 549–642

```
551 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
553 Вызывает GWarn->BeginSlowTask(NSLOCTEXT("Paper2D", "PaperJsonImporterFactory_ImportingSpriteFrame", "Importing Sprite Frame"), true, true)
554 Цикл — for (int32 FrameIndex = 0; FrameIndex < Frames.Num(); ++FrameIndex)
556   Вызывает GWarn->StatusUpdate(FrameIndex, Frames.Num(), NSLOCTEXT("Paper2D", "PaperJsonImporterFactory_ImportingSpriteFrames", "Importing Sprite Frames"))
559   Если (GWarn->ReceivedUserCancel())
561     Выходит из ближайшего цикла или switch — break;
564   Объявляет — const FSpriteFrame& Frame = Frames[FrameIndex];
567   Объявляет — const FString TargetSubPath = LongPackagePath + TEXT("/Frames");
569   Объявляет — UObject* OuterForFrame = nullptr;
572   Объявляет — UPaperSprite* TargetSprite = nullptr;
574   Если (bIsReimporting)
576     Записывает в TargetSprite значение FindExistingSprite(Frame.FrameName.ToString())
579   Если (TargetSprite == nullptr)
581     Объявляет — const FString SanitizedFrameName = ObjectTools::SanitizeObjectName(Frame.FrameName.ToString());
582     Объявляет — const FString TentativePackagePath = UPackageTools::SanitizePackageName(TargetSubPath + TEXT("/") + SanitizedFrameName);
583     Объявляет — FString DefaultSuffix;
584     Объявляет — FString AssetName;
585     Объявляет — FString PackageName;
586     Вызывает AssetToolsModule.Get().CreateUniqueAssetName(TentativePackagePath, DefaultSuffix, /*out*/ PackageName, /*out*/ AssetName)
589     Записывает в OuterForFrame значение CreatePackage(*PackageName)
592     Записывает в TargetSprite значение NewObject<UPaperSprite>(OuterForFrame, *AssetName, Flags)
593     Вызывает FAssetRegistryModule::AssetCreated(TargetSprite)
596   Вызывает TargetSprite->Modify()
597   Объявляет — FSpriteAssetInitParameters SpriteInitParams;
598   Записывает в SpriteInitParams.Texture значение ImageTexture
600   Если (NormalMapTexture != nullptr)
603     Вызывает SpriteInitParams.AdditionalTextures.Add(NormalMapTexture)
606   Записывает в SpriteInitParams.Offset значение Frame.SpritePosInSheet
607   Записывает в SpriteInitParams.Dimension значение Frame.SpriteSizeInSheet
609   Вызывает GetDefault<UPaperImporterSettings>()->ApplySettingsForSpriteInit(/*inout*/ SpriteInitParams, (NormalMapTexture != nullptr) ? ESpriteInitMaterialLightingMode::ForceLit : ESpriteInitMaterialLightingMode::Automatic)
611   Вызывает TargetSprite->InitializeSprite(SpriteInitParams, false)
613   Вызывает TargetSprite->SetRotated(Frame.bRotated, false)
614   Вызывает TargetSprite->SetTrim(Frame.bTrimmed, Frame.SpriteSourcePos, Frame.ImageSourceSize, false)
617   Объявляет — ESpritePivotMode::Type PivotType = GetBestPivotType(Frame.Pivot);
618   Объявляет — FVector2D TextureSpacePivotPoint = FVector2D::ZeroVector;
619   Если (PivotType == ESpritePivotMode::Custom)
621     Записывает в TextureSpacePivotPoint.X значение Frame.SpritePosInSheet.X - Frame.SpriteSourcePos.X + Frame.ImageSourceSize.X * Frame.Pivot.X
622     Записывает в TextureSpacePivotPoint.Y значение Frame.SpritePosInSheet.Y - Frame.SpriteSourcePos.Y + Frame.ImageSourceSize.Y * Frame.Pivot.Y
624   Вызывает TargetSprite->SetPivotMode(PivotType, TextureSpacePivotPoint, false)
626   Вызывает TargetSprite->RebuildData()
629   Вызывает SpriteSheet->SpriteNames.Add(Frame.FrameName.ToString())
630   Вызывает SpriteSheet->Sprites.Add(TargetSprite)
632   Вызывает TargetSprite->PostEditChange()
635 Записывает в SpriteSheet->TextureName значение ImageName
636 Записывает в SpriteSheet->Texture значение ImageTexture
637 Записывает в SpriteSheet->NormalMapTextureName значение ComputedNormalMapName
638 Записывает в SpriteSheet->NormalMapTexture значение NormalMapTexture
640 Вызывает GWarn->EndSlowTask()
641 Возвращает true
```

<a id="sym-27165"></a>

## FPaperJsonSpriteSheetImporter::FPaperJsonSpriteSheetImporter

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.h, строка 41 · prototype

```
FPaperJsonSpriteSheetImporter::FPaperJsonSpriteSheetImporter()
```

[Разбор связанной реализации](symbols-0028.md#sym-27154)

<a id="sym-27166"></a>

## FPaperJsonSpriteSheetImporter::CanImportJSON

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.h, строка 43 · prototype

```
bool FPaperJsonSpriteSheetImporter::CanImportJSON(const FString & FileContents)
```

[Разбор связанной реализации](symbols-0028.md#sym-27157)

<a id="sym-27167"></a>

## FPaperJsonSpriteSheetImporter::ImportFromString

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.h, строка 45 · prototype

```
bool FPaperJsonSpriteSheetImporter::ImportFromString(const FString & FileContents,const FString & NameForErrors,bool bSilent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27158)

<a id="sym-27168"></a>

## FPaperJsonSpriteSheetImporter::ImportFromArchive

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.h, строка 46 · prototype

```
bool FPaperJsonSpriteSheetImporter::ImportFromArchive(FArchive * Archive,const FString & NameForErrors,bool bSilent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27159)

<a id="sym-27169"></a>

## FPaperJsonSpriteSheetImporter::ImportTextures

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.h, строка 48 · prototype

```
bool FPaperJsonSpriteSheetImporter::ImportTextures(const FString & LongPackagePath,const FString & SourcePath)
```

[Разбор связанной реализации](symbols-0028.md#sym-27160)

<a id="sym-27170"></a>

## FPaperJsonSpriteSheetImporter::PerformImport

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.h, строка 50 · prototype

```
bool FPaperJsonSpriteSheetImporter::PerformImport(const FString & LongPackagePath,EObjectFlags Flags,UPaperSpriteSheet * SpriteSheet)
```

[Разбор связанной реализации](symbols-0028.md#sym-27164)

<a id="sym-27171"></a>

## FPaperJsonSpriteSheetImporter::SetReimportData

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.h, строка 52 · prototype

```
void FPaperJsonSpriteSheetImporter::SetReimportData(const TArray<FString> & ExistingSpriteNames,const TArray<TSoftObjectPtr<class UPaperSprite>> & ExistingSpriteSoftPtrs)
```

[Разбор связанной реализации](symbols-0028.md#sym-27155)

<a id="sym-27172"></a>

## FPaperJsonSpriteSheetImporter::ImportOrReimportTexture

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.h, строка 54 · prototype

```
UTexture2D * FPaperJsonSpriteSheetImporter::ImportOrReimportTexture(UTexture2D * ExistingTexture,const FString & TextureSourcePath,const FString & DestinationAssetFolder)
```

[Разбор связанной реализации](symbols-0028.md#sym-27161)

<a id="sym-27173"></a>

## FPaperJsonSpriteSheetImporter::ImportTexture

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.h, строка 55 · prototype

```
UTexture2D * FPaperJsonSpriteSheetImporter::ImportTexture(const FString & TextureSourcePath,const FString & DestinationAssetFolder)
```

[Разбор связанной реализации](symbols-0028.md#sym-27162)

<a id="sym-27174"></a>

## FPaperJsonSpriteSheetImporter::Import

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.h, строка 58 · prototype

```
bool FPaperJsonSpriteSheetImporter::Import(TSharedPtr<FJsonObject> SpriteDescriptorObject,const FString & NameForErrors,bool bSilent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27156)

<a id="sym-27175"></a>

## FPaperJsonSpriteSheetImporter::FindExistingSprite

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperJsonSpriteSheetImporter.h, строка 59 · prototype

```
UPaperSprite * FPaperJsonSpriteSheetImporter::FindExistingSprite(const FString & Name)
```

[Разбор связанной реализации](symbols-0028.md#sym-27163)

<a id="sym-27176"></a>

## UPaperSpriteSheet::UPaperSpriteSheet

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheet.cpp, строка 9 · function

```
UPaperSpriteSheet::UPaperSpriteSheet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–12

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-27177"></a>

## UPaperSpriteSheet::PostInitProperties

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheet.cpp, строка 14 · function

```
void UPaperSpriteSheet::PostInitProperties()
```

AST · строки 14–23

```
16 Ветка препроцессора — #if WITH_EDITORONLY_DATA
17   Если (!HasAnyFlags(RF_ClassDefaultObject))
19     Записывает в AssetImportData значение NewObject<UAssetImportData>(this, TEXT("AssetImportData"))
22 Вызывает Super::PostInitProperties()
```

<a id="sym-27178"></a>

## UPaperSpriteSheet::GetAssetRegistryTags

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheet.cpp, строка 26 · function

```
void UPaperSpriteSheet::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 26–34

```
28 Если (AssetImportData)
30   Вызывает Context.AddTag( FAssetRegistryTag(SourceFileTagName(), AssetImportData->GetSourceData().ToJson(), FAssetRegistryTag::TT_Hidden) )
33 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-27179"></a>

## UPaperSpriteSheet::Serialize

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheet.cpp, строка 35 · function

```
void UPaperSpriteSheet::Serialize(FArchive & Ar)
```

AST · строки 35–44

```
37 Вызывает Super::Serialize(Ar)
39 Если (Ar.IsLoading() && Ar.UEVer() < VER_UE4_ASSET_IMPORT_DATA_AS_JSON && !AssetImportData)
42   Записывает в AssetImportData значение NewObject<UAssetImportData>(this, TEXT("AssetImportData"))
```

<a id="sym-27180"></a>

## UPaperSpriteSheet::PostInitProperties

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheet.h, строка 44 · prototype

```
void UPaperSpriteSheet::PostInitProperties()
```

[Разбор связанной реализации](symbols-0028.md#sym-27177)

Комментарий исходника

```
UObject interface
```

<a id="sym-27181"></a>

## UPaperSpriteSheet::GetAssetRegistryTags

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheet.h, строка 45 · prototype

```
void UPaperSpriteSheet::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27178)

<a id="sym-27182"></a>

## UPaperSpriteSheet::Serialize

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheet.h, строка 46 · prototype

```
void UPaperSpriteSheet::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0028.md#sym-27179)

<a id="sym-27183"></a>

## FPaperSpriteSheetAssetTypeActions::GetName

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetAssetTypeActions.cpp, строка 21 · function

```
FText FPaperSpriteSheetAssetTypeActions::GetName() const
```

Возвращает результат LOCTEXT с аргументами "FSpriteSheetAssetTypeActionsName", "Sprite Sheet". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("FSpriteSheetAssetTypeActionsName", "Sprite Sheet")
```

<a id="sym-27184"></a>

## FPaperSpriteSheetAssetTypeActions::GetTypeColor

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetAssetTypeActions.cpp, строка 26 · function

```
FColor FPaperSpriteSheetAssetTypeActions::GetTypeColor() const
```

AST · строки 26–29

```
28 Возвращает FColor::Cyan
```

<a id="sym-27185"></a>

## FPaperSpriteSheetAssetTypeActions::GetSupportedClass

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetAssetTypeActions.cpp, строка 31 · function

```
UClass * FPaperSpriteSheetAssetTypeActions::GetSupportedClass() const
```

Возвращает результат UPaperSpriteSheet::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает UPaperSpriteSheet::StaticClass()
```

<a id="sym-27186"></a>

## FPaperSpriteSheetAssetTypeActions::GetCategories

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetAssetTypeActions.cpp, строка 36 · function

```
uint32 FPaperSpriteSheetAssetTypeActions::GetCategories()
```

AST · строки 36–39

```
38 Возвращает EAssetTypeCategories::Misc
```

<a id="sym-27187"></a>

## FPaperSpriteSheetAssetTypeActions::IsImportedAsset

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetAssetTypeActions.cpp, строка 41 · function

```
bool FPaperSpriteSheetAssetTypeActions::IsImportedAsset() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–44

```
43 Возвращает true
```

<a id="sym-27188"></a>

## FPaperSpriteSheetAssetTypeActions::GetResolvedSourceFilePaths

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetAssetTypeActions.cpp, строка 46 · function

```
void FPaperSpriteSheetAssetTypeActions::GetResolvedSourceFilePaths(const TArray<UObject * > & TypeAssets,TArray<FString> & OutSourceFilePaths) const
```

AST · строки 46–56

```
48 Перебор — for (auto& Asset : TypeAssets)
50   Объявляет — const auto SpriteSheet = CastChecked<UPaperSpriteSheet>(Asset);
51   Если (SpriteSheet->AssetImportData)
53     Вызывает SpriteSheet->AssetImportData->ExtractFilenames(OutSourceFilePaths)
```

<a id="sym-27189"></a>

## FPaperSpriteSheetAssetTypeActions::GetActions

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetAssetTypeActions.cpp, строка 58 · function

```
void FPaperSpriteSheetAssetTypeActions::GetActions(const TArray<UObject * > & InObjects,FToolMenuSection & Section)
```

AST · строки 58–72

```
60 Объявляет — auto SpriteSheetImports = GetTypedWeakObjectPtrs<UPaperSpriteSheet>(InObjects);
62 Вызывает Section.AddMenuEntry( "SpriteSheet_CreateFlipbooks", LOCTEXT("SpriteSheet_CreateFlipbooks", "Create Flipbooks"), LOCTEXT("SpriteSheet_CreateFlipbooksTooltip", "Creates flipbooks from sprites in this sprite sheet."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.PaperFlipbook"), FUIAction( FExecuteAction::CreateSP(this, &FPaperSpriteSheetAssetTypeActions::ExecuteCreateFlipbooks, SpriteSheetImports), FCanExecuteAction() ) )
```

<a id="sym-27190"></a>

## FPaperSpriteSheetAssetTypeActions::ExecuteCreateFlipbooks

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetAssetTypeActions.cpp, строка 76 · function

```
void FPaperSpriteSheetAssetTypeActions::ExecuteCreateFlipbooks(TArray<TWeakObjectPtr<UPaperSpriteSheet>> Objects)
```

AST · строки 76–164

```
78 Цикл — for (int SpriteSheetIndex = 0; SpriteSheetIndex < Objects.Num(); ++SpriteSheetIndex)
80   Объявляет — UPaperSpriteSheet* SpriteSheet = Objects[SpriteSheetIndex].Get();
81   Если (SpriteSheet != nullptr)
83     Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(SpriteSheet->GetOutermost()->GetPathName());
85     Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
86     Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
88     Вызывает check(SpriteSheet->SpriteNames.Num() == SpriteSheet->Sprites.Num())
89     Объявляет — bool useSpriteNames = (SpriteSheet->SpriteNames.Num() == SpriteSheet->Sprites.Num());
92     Объявляет — TMap<FString, TArray<UPaperSprite*> > SpriteFlipbookMap;
95     Объявляет — TArray<UPaperSprite*> Sprites;
96     Объявляет — TArray<FString> SpriteNames;
98     Цикл — for (int SpriteIndex = 0; SpriteIndex < SpriteSheet->Sprites.Num(); ++SpriteIndex)
100       Объявляет — TSoftObjectPtr<class UPaperSprite> SpriteSoftPtr = SpriteSheet->Sprites[SpriteIndex];
101       Объявляет — UPaperSprite* Sprite = SpriteSoftPtr.LoadSynchronous();
102       Если (Sprite != nullptr)
104         Объявляет — const FString SpriteName = useSpriteNames ? SpriteSheet->SpriteNames[SpriteIndex] : Sprite->GetName();
105         Вызывает Sprites.Add(Sprite)
106         Вызывает SpriteNames.Add(SpriteName)
110     Вызывает FPaperFlipbookHelpers::ExtractFlipbooksFromSprites(/*out*/ SpriteFlipbookMap, Sprites, SpriteNames)
114     Если (SpriteFlipbookMap.Num() > 0)
116       Объявляет — UPaperFlipbookFactory* FlipbookFactory = NewObject<UPaperFlipbookFactory>();
118       Вызывает GWarn->BeginSlowTask(NSLOCTEXT("Paper2D", "Paper2D_CreateFlipbooks", "Creating flipbooks from selection"), true, true)
120       Объявляет — int Progress = 0;
121       Объявляет — int TotalProgress = SpriteFlipbookMap.Num();
122       Объявляет — TArray<UObject*> ObjectsToSync;
123       Перебор — for (auto It : SpriteFlipbookMap)
125         Вызывает GWarn->UpdateProgress(Progress++, TotalProgress)
127         Объявляет — const FString& FlipbookName = It.Key;
128         Объявляет — TArray<UPaperSprite*>& Sprites = It.Value;
130         Объявляет — const FString TentativePackagePath = UPackageTools::SanitizePackageName(PackagePath + TEXT("/") + FlipbookName);
131         Объявляет — FString DefaultSuffix;
132         Объявляет — FString AssetName;
133         Объявляет — FString PackageName;
134         Вызывает AssetToolsModule.Get().CreateUniqueAssetName(TentativePackagePath, DefaultSuffix, /*out*/ PackageName, /*out*/ AssetName)
136         Вызывает FlipbookFactory->KeyFrames.Empty()
137         Цикл — for (int32 SpriteIndex = 0; SpriteIndex < Sprites.Num(); ++SpriteIndex)
139           Объявляет — FPaperFlipbookKeyFrame* KeyFrame = new (FlipbookFactory->KeyFrames) FPaperFlipbookKeyFrame();
140           Записывает в KeyFrame->Sprite значение Sprites[SpriteIndex]
141           Записывает в KeyFrame->FrameRun значение 1
144         Если (UObject* NewAsset = AssetToolsModule.Get().CreateAsset(AssetName, PackagePath, UPaperFlipbook::StaticClass(), FlipbookFactory))
146           Вызывает ObjectsToSync.Add(NewAsset)
149         Если (GWarn->ReceivedUserCancel())
151           Выходит из ближайшего цикла или switch — break;
155       Вызывает GWarn->EndSlowTask()
157       Если (ObjectsToSync.Num() > 0)
159         Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(ObjectsToSync)
```

<a id="sym-27191"></a>

## FPaperSpriteSheetAssetTypeActions::GetName

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetAssetTypeActions.h, строка 13 · prototype

```
FText FPaperSpriteSheetAssetTypeActions::GetName() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27183)

Комментарий исходника

```
IAssetTypeActions interface
```

<a id="sym-27192"></a>

## FPaperSpriteSheetAssetTypeActions::GetTypeColor

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetAssetTypeActions.h, строка 14 · prototype

```
FColor FPaperSpriteSheetAssetTypeActions::GetTypeColor() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27184)

<a id="sym-27193"></a>

## FPaperSpriteSheetAssetTypeActions::GetSupportedClass

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetAssetTypeActions.h, строка 15 · prototype

```
UClass * FPaperSpriteSheetAssetTypeActions::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27185)

<a id="sym-27194"></a>

## FPaperSpriteSheetAssetTypeActions::GetActions

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetAssetTypeActions.h, строка 16 · prototype

```
void FPaperSpriteSheetAssetTypeActions::GetActions(const TArray<UObject * > & InObjects,struct FToolMenuSection & Section)
```

[Разбор связанной реализации](symbols-0028.md#sym-27189)

<a id="sym-27195"></a>

## FPaperSpriteSheetAssetTypeActions::GetCategories

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetAssetTypeActions.h, строка 17 · prototype

```
uint32 FPaperSpriteSheetAssetTypeActions::GetCategories()
```

[Разбор связанной реализации](symbols-0028.md#sym-27186)

<a id="sym-27196"></a>

## FPaperSpriteSheetAssetTypeActions::IsImportedAsset

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetAssetTypeActions.h, строка 18 · prototype

```
bool FPaperSpriteSheetAssetTypeActions::IsImportedAsset() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27187)

<a id="sym-27197"></a>

## FPaperSpriteSheetAssetTypeActions::GetResolvedSourceFilePaths

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetAssetTypeActions.h, строка 19 · prototype

```
void FPaperSpriteSheetAssetTypeActions::GetResolvedSourceFilePaths(const TArray<UObject * > & TypeAssets,TArray<FString> & OutSourceFilePaths) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27188)

<a id="sym-27198"></a>

## FPaperSpriteSheetAssetTypeActions::ExecuteCreateFlipbooks

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetAssetTypeActions.h, строка 23 · prototype

```
void FPaperSpriteSheetAssetTypeActions::ExecuteCreateFlipbooks(TArray<TWeakObjectPtr<UPaperSpriteSheet>> Objects)
```

[Разбор связанной реализации](symbols-0028.md#sym-27190)

<a id="sym-27199"></a>

## UPaperSpriteSheetImportFactory::UPaperSpriteSheetImportFactory

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetImportFactory.cpp, строка 18 · function

```
UPaperSpriteSheetImportFactory::UPaperSpriteSheetImportFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–30

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в bCreateNew значение false
23 Записывает в SupportedClass значение UPaperSpriteSheet::StaticClass()
25 Записывает в bEditorImport значение true
26 Записывает в bText значение true
28 Вызывает Formats.Add(TEXT("json;Spritesheet JSON file"))
29 Вызывает Formats.Add(TEXT("paper2dsprites;Spritesheet JSON file"))
```

<a id="sym-27200"></a>

## UPaperSpriteSheetImportFactory::GetToolTip

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetImportFactory.cpp, строка 32 · function

```
FText UPaperSpriteSheetImportFactory::GetToolTip() const
```

Возвращает результат NSLOCTEXT с аргументами "Paper2D", "PaperJsonImporterFactoryDescription", "Sprite sheets exported from Adobe Flash or Texture Packer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает NSLOCTEXT("Paper2D", "PaperJsonImporterFactoryDescription", "Sprite sheets exported from Adobe Flash or Texture Packer")
```

<a id="sym-27201"></a>

## UPaperSpriteSheetImportFactory::FactoryCanImport

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetImportFactory.cpp, строка 37 · function

```
bool UPaperSpriteSheetImportFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 37–46

```
39 Объявляет — FString FileContent;
40 Если (FFileHelper::LoadFileToString(/*out*/ FileContent, *Filename))
42   Возвращает FPaperJsonSpriteSheetImporter::CanImportJSON(FileContent)
45 Возвращает false
```

<a id="sym-27202"></a>

## UPaperSpriteSheetImportFactory::FactoryCreateText

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetImportFactory.cpp, строка 48 · function

```
UObject * UPaperSpriteSheetImportFactory::FactoryCreateText(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const TCHAR * & Buffer,const TCHAR * BufferEnd,FFeedbackContext * Warn)
```

AST · строки 48–88

```
50 Обновляет Flags операцией |= с RF_Transactional
52 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, InClass, InParent, InName, Type)
54 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
56 Объявляет — const FString FactoryCurrentFilename = UFactory::GetCurrentFilename();
57 Объявляет — FString CurrentSourcePath;
58 Объявляет — FString FilenameNoExtension;
59 Объявляет — FString UnusedExtension;
60 Вызывает FPaths::Split(FactoryCurrentFilename, CurrentSourcePath, FilenameNoExtension, UnusedExtension)
64 Объявляет — const FString LongPackagePath = FPackageName::GetLongPackagePath(InParent->GetOutermost()->GetPathName());
65 Объявляет — UPaperSpriteSheet* Result = nullptr;
67 Объявляет — const FString NameForErrors(InName.ToString());
68 Объявляет — const FString FileContent = FString::ConstructFromPtrSize(Buffer, BufferEnd - Buffer);
70 Если (Importer.ImportFromString(FileContent, NameForErrors, /*bSilent=*/ false) && Importer.ImportTextures(LongPackagePath, CurrentSourcePath))
73   Объявляет — UPaperSpriteSheet* SpriteSheet = NewObject<UPaperSpriteSheet>(InParent, InName, Flags);
74   Если (Importer.PerformImport(LongPackagePath, Flags, SpriteSheet))
76     Вызывает SpriteSheet->AssetImportData->Update(FactoryCurrentFilename)
78     Записывает в Result значение SpriteSheet
82 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, Result)
85 Записывает в Importer значение FPaperJsonSpriteSheetImporter()
87 Возвращает Result
```

<a id="sym-27203"></a>

## UPaperSpriteSheetImportFactory::GetToolTip

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetImportFactory.h, строка 16 · prototype

```
FText UPaperSpriteSheetImportFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27200)

Комментарий исходника

```
UFactory interface
```

<a id="sym-27204"></a>

## UPaperSpriteSheetImportFactory::FactoryCanImport

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetImportFactory.h, строка 17 · prototype

```
bool UPaperSpriteSheetImportFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0028.md#sym-27201)

<a id="sym-27205"></a>

## UPaperSpriteSheetImportFactory::FactoryCreateText

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetImportFactory.h, строка 18 · prototype

```
UObject * UPaperSpriteSheetImportFactory::FactoryCreateText(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const TCHAR * & Buffer,const TCHAR * BufferEnd,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0028.md#sym-27202)

<a id="sym-27206"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetImporterLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPaperSpriteSheetImporter,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-27207"></a>

## FPaperSpriteSheetImporterModule::StartupModule

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetImporterModule.cpp, строка 13 · function

```
void FPaperSpriteSheetImporterModule::StartupModule()
```

AST · строки 13–20

```
16 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
18 Записывает в SpriteSheetImportAssetTypeActions значение MakeShareable(new FPaperSpriteSheetAssetTypeActions)
19 Вызывает AssetTools.RegisterAssetTypeActions(SpriteSheetImportAssetTypeActions.ToSharedRef())
```

<a id="sym-27208"></a>

## FPaperSpriteSheetImporterModule::ShutdownModule

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetImporterModule.cpp, строка 22 · function

```
void FPaperSpriteSheetImporterModule::ShutdownModule()
```

AST · строки 22–32

```
24 Если (FModuleManager::Get().IsModuleLoaded("AssetTools"))
26   Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
27   Если (SpriteSheetImportAssetTypeActions.IsValid())
29     Вызывает AssetTools.UnregisterAssetTypeActions(SpriteSheetImportAssetTypeActions.ToSharedRef())
```

<a id="sym-27209"></a>

## IMPLEMENT_MODULE

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetImporterModule.cpp, строка 40 · prototype

```
IMPLEMENT_MODULE(FPaperSpriteSheetImporterModule,PaperSpriteSheetImporter)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-27210"></a>

## DEFINE_LOG_CATEGORY

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetImporterModule.cpp, строка 41 · prototype

```
DEFINE_LOG_CATEGORY(LogPaperSpriteSheetImporter)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-27211"></a>

## UPaperSpriteSheetReimportFactory::UPaperSpriteSheetReimportFactory

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetReimportFactory.cpp, строка 17 · function

```
UPaperSpriteSheetReimportFactory::UPaperSpriteSheetReimportFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–23

```
18 Инициализирует — : Super(ObjectInitializer)
20 Записывает в SupportedClass значение UPaperSpriteSheet::StaticClass()
22 Записывает в bCreateNew значение false
```

<a id="sym-27212"></a>

## UPaperSpriteSheetReimportFactory::CanReimport

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetReimportFactory.cpp, строка 25 · function

```
bool UPaperSpriteSheetReimportFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

AST · строки 25–34

```
27 Объявляет — UPaperSpriteSheet* SpriteSheet = Cast<UPaperSpriteSheet>(Obj);
28 Если (SpriteSheet && SpriteSheet->AssetImportData)
30   Вызывает SpriteSheet->AssetImportData->ExtractFilenames(OutFilenames)
31   Возвращает true
33 Возвращает false
```

<a id="sym-27213"></a>

## UPaperSpriteSheetReimportFactory::SetReimportPaths

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetReimportFactory.cpp, строка 36 · function

```
void UPaperSpriteSheetReimportFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

AST · строки 36–43

```
38 Объявляет — UPaperSpriteSheet* SpriteSheet = Cast<UPaperSpriteSheet>(Obj);
39 Если (SpriteSheet && ensure(NewReimportPaths.Num() == 1))
41   Вызывает SpriteSheet->AssetImportData->UpdateFilenameOnly(NewReimportPaths[0])
```

<a id="sym-27214"></a>

## UPaperSpriteSheetReimportFactory::Reimport

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetReimportFactory.cpp, строка 45 · function

```
EReimportResult::Type UPaperSpriteSheetReimportFactory::Reimport(UObject * Obj)
```

AST · строки 45–103

```
47 Объявляет — UPaperSpriteSheet* SpriteSheet = Cast<UPaperSpriteSheet>(Obj);
48 Если (!SpriteSheet)
50   Возвращает EReimportResult::Failed
54 Объявляет — const FString Filename = SpriteSheet->AssetImportData->GetFirstFilename();
55 Если (!Filename.Len() || IFileManager::Get().FileSize(*Filename) == INDEX_NONE)
57   Возвращает EReimportResult::Failed
61 Вызывает Importer.SetReimportData(SpriteSheet->SpriteNames, SpriteSheet->Sprites)
62 Записывает в Importer.ExistingBaseTextureName значение SpriteSheet->TextureName
63 Записывает в Importer.ExistingBaseTexture значение SpriteSheet->Texture
64 Записывает в Importer.ExistingNormalMapTextureName значение SpriteSheet->NormalMapTextureName
65 Записывает в Importer.ExistingNormalMapTexture значение SpriteSheet->NormalMapTexture
68 Объявляет — EReimportResult::Type Result = EReimportResult::Failed;
69 Объявляет — bool OutCanceled = false;
71 Если (ImportObject(SpriteSheet->GetClass(), SpriteSheet->GetOuter(), *SpriteSheet->GetName(), RF_Public | RF_Standalone, Filename, nullptr, OutCanceled) != nullptr)
73   Вызывает UE_LOGF(LogPaperSpriteSheetImporter, Log, "Imported successfully")
75   Вызывает SpriteSheet->AssetImportData->Update(Filename)
78   Если (SpriteSheet->GetOuter())
80     Вызывает SpriteSheet->GetOuter()->MarkPackageDirty()
82   Иначе
84     Вызывает SpriteSheet->MarkPackageDirty()
86   Записывает в Result значение EReimportResult::Succeeded
88 Иначе
90   Если (OutCanceled)
92     Вызывает UE_LOGF(LogPaperSpriteSheetImporter, Warning, "-- import canceled")
94   Иначе
96     Вызывает UE_LOGF(LogPaperSpriteSheetImporter, Warning, "-- import failed")
99   Записывает в Result значение EReimportResult::Failed
102 Возвращает Result
```

<a id="sym-27215"></a>

## UPaperSpriteSheetReimportFactory::GetPriority

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetReimportFactory.cpp, строка 105 · function

```
int32 UPaperSpriteSheetReimportFactory::GetPriority() const
```

AST · строки 105–108

```
107 Возвращает ImportPriority
```

<a id="sym-27216"></a>

## UPaperSpriteSheetReimportFactory::CanReimport

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetReimportFactory.h, строка 16 · prototype

```
bool UPaperSpriteSheetReimportFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0028.md#sym-27212)

Комментарий исходника

```
~ Begin FReimportHandler Interface
```

<a id="sym-27217"></a>

## UPaperSpriteSheetReimportFactory::SetReimportPaths

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetReimportFactory.h, строка 17 · prototype

```
void UPaperSpriteSheetReimportFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-0028.md#sym-27213)

<a id="sym-27218"></a>

## UPaperSpriteSheetReimportFactory::Reimport

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetReimportFactory.h, строка 18 · prototype

```
EReimportResult::Type UPaperSpriteSheetReimportFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-0028.md#sym-27214)

<a id="sym-27219"></a>

## UPaperSpriteSheetReimportFactory::GetPriority

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/Private/PaperSpriteSheetReimportFactory.h, строка 19 · prototype

```
int32 UPaperSpriteSheetReimportFactory::GetPriority() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27215)

<a id="sym-27220"></a>

## UPaperTiledImporterFactory::GetToolTip

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 78 · prototype

```
FText UPaperTiledImporterFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27259)

Комментарий исходника

```
UFactory interface
```

<a id="sym-27221"></a>

## UPaperTiledImporterFactory::FactoryCanImport

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 79 · prototype

```
bool UPaperTiledImporterFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0028.md#sym-27260)

<a id="sym-27222"></a>

## UPaperTiledImporterFactory::FactoryCreateText

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 80 · prototype

```
UObject * UPaperTiledImporterFactory::FactoryCreateText(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const TCHAR * & Buffer,const TCHAR * BufferEnd,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0028.md#sym-27261)

<a id="sym-27223"></a>

## UPaperTiledImporterFactory::CanReimport

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 84 · prototype

```
bool UPaperTiledImporterFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0028.md#sym-27263)

Комментарий исходника

```
FReimportHandler interface
```

<a id="sym-27224"></a>

## UPaperTiledImporterFactory::SetReimportPaths

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 85 · prototype

```
void UPaperTiledImporterFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-0028.md#sym-27264)

<a id="sym-27225"></a>

## UPaperTiledImporterFactory::Reimport

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 86 · prototype

```
EReimportResult::Type UPaperTiledImporterFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-0028.md#sym-27265)

<a id="sym-27226"></a>

## UPaperTiledImporterFactory::GetPriority

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 87 · prototype

```
int32 UPaperTiledImporterFactory::GetPriority() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27266)

<a id="sym-27227"></a>

## UPaperTiledImporterFactory::ParseJSON

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 91 · prototype

```
TSharedPtr<FJsonObject> UPaperTiledImporterFactory::ParseJSON(const FString & FileContents,const FString & NameForErrors,bool bSilent=false)
```

[Разбор связанной реализации](symbols-0028.md#sym-27262)

<a id="sym-27228"></a>

## UPaperTiledImporterFactory::ParseGlobalInfoFromJSON

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 93 · prototype

```
void UPaperTiledImporterFactory::ParseGlobalInfoFromJSON(TSharedPtr<FJsonObject> Tree,struct FTileMapFromTiled & OutParsedInfo,const FString & NameForErrors,bool bSilent=false)
```

[Разбор связанной реализации](symbols-0028.md#sym-27269)

<a id="sym-27229"></a>

## UPaperTiledImporterFactory::CreateNewAsset

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 95 · prototype

```
UObject * UPaperTiledImporterFactory::CreateNewAsset(UClass * AssetClass,const FString & TargetPath,const FString & DesiredName,EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-0028.md#sym-27267)

<a id="sym-27230"></a>

## UPaperTiledImporterFactory::ImportTexture

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 96 · prototype

```
UTexture2D * UPaperTiledImporterFactory::ImportTexture(const FString & SourceFilename,const FString & TargetSubPath)
```

[Разбор связанной реализации](symbols-0028.md#sym-27268)

<a id="sym-27231"></a>

## UPaperTiledImporterFactory::FinalizeTileMap

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 98 · prototype

```
void UPaperTiledImporterFactory::FinalizeTileMap(FTileMapFromTiled & GlobalInfo,UPaperTileMap * TileMap)
```

[Разбор связанной реализации](symbols-0028.md#sym-27289)

<a id="sym-27232"></a>

## UPaperTiledImporterFactory::ConvertTileSets

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 100 · prototype

```
bool UPaperTiledImporterFactory::ConvertTileSets(FTileMapFromTiled & GlobalInfo,const FString & CurrentSourcePath,const FString & LongPackagePath,EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-0028.md#sym-27290)

<a id="sym-27233"></a>

## FTiledStringPair::FTiledStringPair

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 112 · function

```
FTiledStringPair::FTiledStringPair()
```

AST · строки 112–114

```
113 Пустое тело функции.
```

<a id="sym-27234"></a>

## FTiledStringPair::FTiledStringPair

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 116 · function

```
FTiledStringPair::FTiledStringPair(const FString & InKey,const FString & InValue)
```

AST · строки 116–120

```
117 Инициализирует — : Key(InKey) , Value(InValue)
119 Пустое тело функции.
```

<a id="sym-27235"></a>

## FTiledStringPair::ParsePropertyBag

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 122 · prototype

```
void FTiledStringPair::ParsePropertyBag(TArray<FTiledStringPair> & OutProperties,TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27284)

<a id="sym-27236"></a>

## FTiledObject::FTiledObject

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 176 · prototype

```
FTiledObject::FTiledObject()
```

[Разбор связанной реализации](symbols-0028.md#sym-27285)

<a id="sym-27237"></a>

## FTiledObject::ParseFromJSON

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 178 · prototype

```
bool FTiledObject::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent=false)
```

[Разбор связанной реализации](symbols-0028.md#sym-27286)

<a id="sym-27238"></a>

## FTiledObject::ParsePointArray

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 180 · prototype

```
bool FTiledObject::ParsePointArray(TArray<FVector2D> & OutPoints,const TArray<TSharedPtr<FJsonValue>> & InArray,const FString & NameForErrors,bool bSilent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27287)

<a id="sym-27239"></a>

## FTiledObject::AddToSpriteGeometryCollection

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 182 · prototype

```
void FTiledObject::AddToSpriteGeometryCollection(const FVector2D & Offset,const TArray<FTiledObject> & InObjects,FSpriteGeometryCollection & InOutShapes)
```

[Разбор связанной реализации](symbols-0028.md#sym-27288)

<a id="sym-27240"></a>

## FTileLayerFromTiled::FTileLayerFromTiled

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 231 · prototype

```
FTileLayerFromTiled::FTileLayerFromTiled()
```

[Разбор связанной реализации](symbols-0028.md#sym-27277)

<a id="sym-27241"></a>

## FTileLayerFromTiled::ParseFromJSON

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 233 · prototype

```
bool FTileLayerFromTiled::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent=false)
```

[Разбор связанной реализации](symbols-0028.md#sym-27278)

<a id="sym-27242"></a>

## FTileLayerFromTiled::IsValid

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 235 · prototype

```
bool FTileLayerFromTiled::IsValid() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27279)

<a id="sym-27243"></a>

## FTiledTerrain::FTiledTerrain

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 252 · prototype

```
FTiledTerrain::FTiledTerrain()
```

[Разбор связанной реализации](symbols-0028.md#sym-27280)

<a id="sym-27244"></a>

## FTiledTerrain::ParseFromJSON

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 254 · prototype

```
bool FTiledTerrain::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent=false)
```

[Разбор связанной реализации](symbols-0028.md#sym-27281)

<a id="sym-27245"></a>

## FTiledTileInfo::FTiledTileInfo

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 281 · prototype

```
FTiledTileInfo::FTiledTileInfo()
```

[Разбор связанной реализации](symbols-0028.md#sym-27282)

<a id="sym-27246"></a>

## FTiledTileInfo::ParseTileInfoFromJSON

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 283 · prototype

```
bool FTiledTileInfo::ParseTileInfoFromJSON(int32 TileIndex,TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent=false)
```

[Разбор связанной реализации](symbols-0028.md#sym-27283)

<a id="sym-27247"></a>

## FTileSetFromTiled::FTileSetFromTiled

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 332 · prototype

```
FTileSetFromTiled::FTileSetFromTiled()
```

[Разбор связанной реализации](symbols-0028.md#sym-27274)

<a id="sym-27248"></a>

## FTileSetFromTiled::ParseTileSetFromJSON

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 334 · prototype

```
void FTileSetFromTiled::ParseTileSetFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent=false)
```

[Разбор связанной реализации](symbols-0028.md#sym-27275)

<a id="sym-27249"></a>

## FTileSetFromTiled::IsValid

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 336 · prototype

```
bool FTileSetFromTiled::IsValid() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27276)

<a id="sym-27250"></a>

## FTileMapFromTiled::ConvertTileGIDToPaper2D

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 388 · prototype

```
FPaperTileInfo FTileMapFromTiled::ConvertTileGIDToPaper2D(uint32 GID) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27272)

<a id="sym-27251"></a>

## FTileMapFromTiled::GetOrientationType

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 389 · prototype

```
ETileMapProjectionMode::Type FTileMapFromTiled::GetOrientationType() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27273)

<a id="sym-27252"></a>

## FTileMapFromTiled::FTileMapFromTiled

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 391 · prototype

```
FTileMapFromTiled::FTileMapFromTiled()
```

[Разбор связанной реализации](symbols-0028.md#sym-27270)

<a id="sym-27253"></a>

## FTileMapFromTiled::IsValid

Plugins/2D/Paper2D/Source/PaperTiledImporter/Classes/PaperTiledImporterFactory.h, строка 392 · prototype

```
bool FTileMapFromTiled::IsValid() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27271)

<a id="sym-27254"></a>

## FRequiredScalarField::FRequiredScalarField

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 40 · function

```
FRequiredScalarField::FRequiredScalarField(ScalarType & InValue,const FString & InKey)
```

AST · строки 40–45

```
41 Инициализирует — : Value(InValue) , Key(InKey) , MinValue(1.0f)
44 Пустое тело функции.
```

<a id="sym-27255"></a>

## FRequiredScalarField::FRequiredScalarField

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 47 · function

```
FRequiredScalarField::FRequiredScalarField(ScalarType & InValue,const FString & InKey,ScalarType InMinValue)
```

AST · строки 47–52

```
48 Инициализирует — : Value(InValue) , Key(InKey) , MinValue(InMinValue)
51 Пустое тело функции.
```

<a id="sym-27256"></a>

## ParseScalarFields

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 61 · function

```
bool ParseScalarFields(FRequiredScalarField<ScalarType> * FieldArray,int32 ArrayCount,TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 61–87

```
63 Объявляет — bool bSuccessfullyParsed = true;
65 Цикл — for (int32 ArrayIndex = 0; ArrayIndex < ArrayCount; ++ArrayIndex)
67   Объявляет — const FRequiredScalarField<ScalarType>& Field = FieldArray[ArrayIndex];
69   Если (!Tree->TryGetNumberField(Field.Key, /*out*/ Field.Value))
71     Вызывает TILED_IMPORT_ERROR(TEXT("Failed to parse '%s'.  Missing '%s' property"), *NameForErrors, *Field.Key)
72     Записывает в bSuccessfullyParsed значение false
73     Записывает в Field.Value значение 0
75   Иначе
77     Если (Field.Value < Field.MinValue)
79       Вызывает TILED_IMPORT_ERROR(TEXT("Failed to parse '%s'.  Invalid value for '%s' (%d but must be at least %d)"), *NameForErrors, *Field.Key, int(Field.Value), int(Field.MinValue))
80       Записывает в bSuccessfullyParsed значение false
81       Записывает в Field.Value значение Field.MinValue
86 Возвращает bSuccessfullyParsed
```

<a id="sym-27257"></a>

## ParseIntegerFields

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 89 · function

```
bool ParseIntegerFields(FRequiredIntField * IntFieldArray,int32 ArrayCount,TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

Возвращает результат ParseScalarFields с аргументами IntFieldArray, ArrayCount, Tree, NameForErrors, bSilent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает ParseScalarFields(IntFieldArray, ArrayCount, Tree, NameForErrors, bSilent)
```

<a id="sym-27258"></a>

## UPaperTiledImporterFactory::UPaperTiledImporterFactory

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 97 · function

```
UPaperTiledImporterFactory::UPaperTiledImporterFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 97–108

```
98 Инициализирует — : Super(ObjectInitializer)
100 Записывает в bCreateNew значение false
102 Записывает в SupportedClass значение UPaperTileMap::StaticClass()
104 Записывает в bEditorImport значение true
105 Записывает в bText значение true
107 Вызывает Formats.Add(TEXT("json;Tiled JSON file"))
```

<a id="sym-27259"></a>

## UPaperTiledImporterFactory::GetToolTip

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 110 · function

```
FText UPaperTiledImporterFactory::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "PaperTiledImporterFactoryDescription", "Tile maps exported from Tiled". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает LOCTEXT("PaperTiledImporterFactoryDescription", "Tile maps exported from Tiled")
```

<a id="sym-27260"></a>

## UPaperTiledImporterFactory::FactoryCanImport

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 115 · function

```
bool UPaperTiledImporterFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 115–131

```
117 Объявляет — FString FileContent;
118 Если (FFileHelper::LoadFileToString(/*out*/ FileContent, *Filename))
120   Объявляет — TSharedPtr<FJsonObject> DescriptorObject = ParseJSON(FileContent, FString(), /*bSilent=*/ true);
121   Если (DescriptorObject.IsValid())
123     Объявляет — FTileMapFromTiled GlobalInfo;
124     Вызывает ParseGlobalInfoFromJSON(DescriptorObject, /*out*/ GlobalInfo, FString(), /*bSilent=*/ true)
126     Возвращает GlobalInfo.IsValid()
130 Возвращает false
```

<a id="sym-27261"></a>

## UPaperTiledImporterFactory::FactoryCreateText

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 133 · function

```
UObject * UPaperTiledImporterFactory::FactoryCreateText(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const TCHAR * & Buffer,const TCHAR * BufferEnd,FFeedbackContext * Warn)
```

AST · строки 133–293

```
135 Обновляет Flags операцией |= с RF_Transactional
137 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, InClass, InParent, InName, Type)
139 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
141 Объявляет — bool bLoadedSuccessfully = true;
143 Объявляет — FString CurrentSourcePath;
144 Объявляет — FString FilenameNoExtension;
145 Объявляет — FString UnusedExtension;
146 Вызывает FPaths::Split(UFactory::GetCurrentFilename(), CurrentSourcePath, FilenameNoExtension, UnusedExtension)
148 Объявляет — const FString LongPackagePath = FPackageName::GetLongPackagePath(InParent->GetOutermost()->GetPathName());
150 Объявляет — const FString NameForErrors(InName.ToString());
151 Объявляет — const FString FileContent = FString::ConstructFromPtrSize(Buffer, BufferEnd - Buffer);
152 Объявляет — TSharedPtr<FJsonObject> DescriptorObject = ParseJSON(FileContent, NameForErrors);
154 Объявляет — UPaperTileMap* Result = nullptr;
156 Объявляет — FTileMapFromTiled GlobalInfo;
157 Если (DescriptorObject.IsValid())
159   Вызывает ParseGlobalInfoFromJSON(DescriptorObject, /*out*/ GlobalInfo, NameForErrors)
162 Если (GlobalInfo.IsValid())
164   Если (GlobalInfo.FileVersion != 1)
166     Вызывает UE_LOGF(LogPaperTiledImporter, Warning, "JSON exported from Tiled in file '%ls' has an unknown version %d (expected version 1).  Parsing will continue but some things may not import correctly", *NameForErrors, GlobalInfo.FileVersion)
170   Объявляет — const TSharedPtr<FJsonObject>* PropertiesSubobject;
171   Если (DescriptorObject->TryGetObjectField(TEXT("properties"), /*out*/ PropertiesSubobject))
173     Вызывает FTiledStringPair::ParsePropertyBag(/*out*/ GlobalInfo.Properties, *PropertiesSubobject, NameForErrors, /*bSilent=*/ false)
177   Объявляет — const TArray<TSharedPtr<FJsonValue>>* TileSetDescriptors;
178   Если (DescriptorObject->TryGetArrayField(TEXT("tilesets"), /*out*/ TileSetDescriptors))
180     Перебор — for (TSharedPtr<FJsonValue> TileSetDescriptor : *TileSetDescriptors)
182       Объявляет — FTileSetFromTiled& TileSet = *new (GlobalInfo.TileSets) FTileSetFromTiled();
183       Вызывает TileSet.ParseTileSetFromJSON(TileSetDescriptor->AsObject(), NameForErrors)
184       Записывает в bLoadedSuccessfully значение bLoadedSuccessfully && TileSet.IsValid()
187   Иначе
189     Вызывает UE_LOGF(LogPaperTiledImporter, Warning, "JSON exported from Tiled in file '%ls' has no tile sets.", *NameForErrors)
190     Записывает в bLoadedSuccessfully значение false
194   Объявляет — const TArray<TSharedPtr<FJsonValue>>* LayerDescriptors;
195   Если (DescriptorObject->TryGetArrayField(TEXT("layers"), /*out*/ LayerDescriptors))
197     Перебор — for (TSharedPtr<FJsonValue> LayerDescriptor : *LayerDescriptors)
199       Объявляет — FTileLayerFromTiled& TileLayer = *new (GlobalInfo.Layers) FTileLayerFromTiled();
200       Вызывает TileLayer.ParseFromJSON(LayerDescriptor->AsObject(), NameForErrors)
201       Записывает в bLoadedSuccessfully значение bLoadedSuccessfully && TileLayer.IsValid()
204   Иначе
206     Вызывает UE_LOGF(LogPaperTiledImporter, Warning, "JSON exported from Tiled in file '%ls' has no layers.", *NameForErrors)
207     Записывает в bLoadedSuccessfully значение false
211   Записывает в Result значение NewObject<UPaperTileMap>(InParent, InName, Flags)
213   Вызывает Result->Modify()
214   Записывает в Result->MapWidth значение GlobalInfo.Width
215   Записывает в Result->MapHeight значение GlobalInfo.Height
216   Записывает в Result->TileWidth значение GlobalInfo.TileWidth
217   Записывает в Result->TileHeight значение GlobalInfo.TileHeight
218   Записывает в Result->SeparationPerTileX значение 0.0f
219   Записывает в Result->SeparationPerTileY значение 0.0f
220   Записывает в Result->SeparationPerLayer значение 1.0f
221   Записывает в Result->ProjectionMode значение GlobalInfo.GetOrientationType()
222   Записывает в Result->BackgroundColor значение GlobalInfo.BackgroundColor
223   Записывает в Result->HexSideLength значение GlobalInfo.HexSideLength
225   Если (GlobalInfo.Orientation == ETiledOrientation::Hexagonal)
227     Обновляет Result->TileHeight операцией += с GlobalInfo.HexSideLength
231   Объявляет — const bool bConvertedTileSetsSuccessfully = ConvertTileSets(GlobalInfo, CurrentSourcePath, LongPackagePath, Flags);
232   Записывает в bLoadedSuccessfully значение bLoadedSuccessfully && bConvertedTileSetsSuccessfully
235   Цикл — for (int32 LayerIndex = GlobalInfo.Layers.Num() - 1; LayerIndex >= 0; --LayerIndex)
237     Объявляет — const FTileLayerFromTiled& LayerData = GlobalInfo.Layers[LayerIndex];
239     Если (LayerData.IsValid())
241       Объявляет — UPaperTileLayer* NewLayer = NewObject<UPaperTileLayer>(Result);
242       Вызывает NewLayer->SetFlags(RF_Transactional)
244       Записывает в NewLayer->LayerName значение FText::FromString(LayerData.Name)
245       Вызывает NewLayer->SetShouldRenderInEditor(LayerData.bVisible)
247       Объявляет — FLinearColor LayerColor = FLinearColor::White;
248       Записывает в LayerColor.A значение FMath::Clamp<float>(LayerData.Opacity, 0.0f, 1.0f)
249       Вызывает NewLayer->SetLayerColor(LayerColor)
253       Вызывает NewLayer->DestructiveAllocateMap(LayerData.Width, LayerData.Height)
255       Объявляет — int32 SourceIndex = 0;
256       Цикл — for (int32 Y = 0; Y < LayerData.Height; ++Y)
258         Цикл — for (int32 X = 0; X < LayerData.Width; ++X)
260           Объявляет — const uint32 SourceTileGID = LayerData.TileIndices[SourceIndex++];
261           Объявляет — const FPaperTileInfo CellContents = GlobalInfo.ConvertTileGIDToPaper2D(SourceTileGID);
262           Вызывает NewLayer->SetCell(X, Y, CellContents)
266       Вызывает Result->TileLayers.Add(NewLayer)
271   Вызывает FinalizeTileMap(GlobalInfo, Result)
273   Вызывает Result->PostEditChange()
275 Иначе
278   Записывает в bLoadedSuccessfully значение false
281 Если (Result != nullptr)
284   Объявляет — UTileMapAssetImportData* ImportData = UTileMapAssetImportData::GetImportDataForTileMap(Result);
285   Вызывает ImportData->Update(CurrentFilename)
290 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, Result)
292 Возвращает Result
```

<a id="sym-27262"></a>

## UPaperTiledImporterFactory::ParseJSON

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 295 · function

```
TSharedPtr<FJsonObject> UPaperTiledImporterFactory::ParseJSON(const FString & FileContents,const FString & NameForErrors,bool bSilent)
```

AST · строки 295–326

```
298 Если (!FileContents.IsEmpty())
300   Объявляет — const TSharedRef< TJsonReader<> >& Reader = TJsonReaderFactory<>::Create(FileContents);
302   Объявляет — TSharedPtr<FJsonObject> DescriptorObject;
303   Если (FJsonSerializer::Deserialize(Reader, /*out*/ DescriptorObject) && DescriptorObject.IsValid())
306     Возвращает DescriptorObject
308   Иначе
310     Если (!bSilent)
313       Вызывает UE_LOGF(LogPaperTiledImporter, Warning, "Failed to parse tile map JSON file '%ls'.  Error: '%ls'", *NameForErrors, *Reader->GetErrorMessage())
315     Возвращает nullptr
318 Иначе
320   Если (!bSilent)
322     Вызывает UE_LOGF(LogPaperTiledImporter, Warning, "Tile map JSON file '%ls' was empty.  This tile map cannot be imported.", *NameForErrors)
324   Возвращает nullptr
```

<a id="sym-27263"></a>

## UPaperTiledImporterFactory::CanReimport

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 328 · function

```
bool UPaperTiledImporterFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

AST · строки 328–343

```
330 Если (UPaperTileMap* TileMap = Cast<UPaperTileMap>(Obj))
332   Если (TileMap->AssetImportData != nullptr)
334     Вызывает TileMap->AssetImportData->ExtractFilenames(OutFilenames)
336   Иначе
338     Вызывает OutFilenames.Add(FString())
340   Возвращает true
342 Возвращает false
```

<a id="sym-27264"></a>

## UPaperTiledImporterFactory::SetReimportPaths

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 345 · function

```
void UPaperTiledImporterFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

AST · строки 345–355

```
347 Если (UPaperTileMap* TileMap = Cast<UPaperTileMap>(Obj))
349   Если (ensure(NewReimportPaths.Num() == 1))
351     Объявляет — UTileMapAssetImportData* ImportData = UTileMapAssetImportData::GetImportDataForTileMap(TileMap);
352     Вызывает ImportData->UpdateFilenameOnly(NewReimportPaths[0])
```

<a id="sym-27265"></a>

## UPaperTiledImporterFactory::Reimport

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 357 · function

```
EReimportResult::Type UPaperTiledImporterFactory::Reimport(UObject * Obj)
```

AST · строки 357–365

```
359 Если (UPaperTileMap* TileMap = Cast<UPaperTileMap>(Obj))
362   Вызывает ensureMsgf(false, TEXT("Tile map reimport is not implemented yet"))
364 Возвращает EReimportResult::Failed
```

<a id="sym-27266"></a>

## UPaperTiledImporterFactory::GetPriority

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 367 · function

```
int32 UPaperTiledImporterFactory::GetPriority() const
```

AST · строки 367–370

```
369 Возвращает ImportPriority
```

<a id="sym-27267"></a>

## UPaperTiledImporterFactory::CreateNewAsset

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 373 · function

```
UObject * UPaperTiledImporterFactory::CreateNewAsset(UClass * AssetClass,const FString & TargetPath,const FString & DesiredName,EObjectFlags Flags)
```

AST · строки 373–392

```
375 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
378 Объявляет — const FString TentativePackagePath = UPackageTools::SanitizePackageName(TargetPath + TEXT("/") + DesiredName);
379 Объявляет — FString DefaultSuffix;
380 Объявляет — FString AssetName;
381 Объявляет — FString PackageName;
382 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(TentativePackagePath, DefaultSuffix, /*out*/ PackageName, /*out*/ AssetName)
385 Объявляет — UObject* OuterForAsset = CreatePackage(*PackageName);
388 Объявляет — UObject* NewAsset = NewObject<UObject>(OuterForAsset, AssetClass, *AssetName, Flags);
389 Вызывает FAssetRegistryModule::AssetCreated(NewAsset)
391 Возвращает NewAsset
```

<a id="sym-27268"></a>

## UPaperTiledImporterFactory::ImportTexture

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 394 · function

```
UTexture2D * UPaperTiledImporterFactory::ImportTexture(const FString & SourceFilename,const FString & TargetSubPath)
```

AST · строки 394–412

```
396 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
398 Объявляет — TArray<FString> FileNames;
399 Вызывает FileNames.Add(SourceFilename)
402 Объявляет — TArray<UObject*> ImportedAssets = AssetToolsModule.Get().ImportAssets(FileNames, TargetSubPath);
403 Объявляет — UTexture2D* ImportedTexture = (ImportedAssets.Num() > 0) ? Cast<UTexture2D>(ImportedAssets[0]) : nullptr;
405 Если (ImportedTexture != nullptr)
408   Вызывает GetDefault<UPaperImporterSettings>()->ApplyTextureSettings(ImportedTexture)
411 Возвращает ImportedTexture
```

<a id="sym-27269"></a>

## UPaperTiledImporterFactory::ParseGlobalInfoFromJSON

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 414 · function

```
void UPaperTiledImporterFactory::ParseGlobalInfoFromJSON(TSharedPtr<FJsonObject> Tree,FTileMapFromTiled & OutParsedInfo,const FString & NameForErrors,bool bSilent)
```

AST · строки 414–521

```
416 Объявляет — bool bSuccessfullyParsed = true;
419 Объявляет — FRequiredIntField IntFields[] = { FRequiredIntField( OutParsedInfo.FileVersion, TEXT("version") ), FRequiredIntField( OutParsedInfo.Width, TEXT("width") ), FRequiredIntField( OutParsedInfo.Height, TEXT("height") ), FRequiredIntField( OutParsedInfo.TileWidth, TEXT("tilewidth") ), FRequiredIntField( OutParsedInfo.TileHeight, TEXT("tileheight") ) };
426 Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && ParseIntegerFields(IntFields, UE_ARRAY_COUNT(IntFields), Tree, NameForErrors, bSilent)
429 Объявляет — FRequiredIntField OptionalIntFields[] = { FRequiredIntField(OutParsedInfo.HexSideLength, TEXT("hexsidelength"), 0) };
432 Вызывает ParseIntegerFields(OptionalIntFields, UE_ARRAY_COUNT(OptionalIntFields), Tree, NameForErrors, /*bSilent=*/ true)
435 Объявляет — const FString StaggerAxisStr = FPaperJSONHelpers::ReadString(Tree, TEXT("staggeraxis"), FString());
436 Если (StaggerAxisStr == TEXT("x"))
438   Записывает в OutParsedInfo.StaggerAxis значение ETiledStaggerAxis::X
440 Иначе
440   Если (StaggerAxisStr == TEXT("y"))
442     Записывает в OutParsedInfo.StaggerAxis значение ETiledStaggerAxis::Y
444   Иначе
444     Если (!StaggerAxisStr.IsEmpty())
446       Вызывает TILED_IMPORT_ERROR(TEXT("Failed to parse '%s'.  Invalid value for '%s' ('%s' but expected 'x' or 'y')"), *NameForErrors, TEXT("staggeraxis"), *StaggerAxisStr)
447       Записывает в bSuccessfullyParsed значение false
451 Объявляет — const FString StaggerIndexStr = FPaperJSONHelpers::ReadString(Tree, TEXT("staggerindex"), FString());
452 Если (StaggerIndexStr == TEXT("even"))
454   Записывает в OutParsedInfo.StaggerIndex значение ETiledStaggerIndex::Even
456 Иначе
456   Если (StaggerIndexStr == TEXT("odd"))
458     Записывает в OutParsedInfo.StaggerIndex значение ETiledStaggerIndex::Odd
460   Иначе
460     Если (!StaggerIndexStr.IsEmpty())
462       Вызывает TILED_IMPORT_ERROR(TEXT("Failed to parse '%s'.  Invalid value for '%s' ('%s' but expected 'x' or 'y')"), *NameForErrors, TEXT("staggerindex"), *StaggerIndexStr)
463       Записывает в bSuccessfullyParsed значение false
467 Объявляет — const FString RenderOrderStr = FPaperJSONHelpers::ReadString(Tree, TEXT("staggerindex"), FString());
468 Если (RenderOrderStr == TEXT("right-down"))
470   Записывает в OutParsedInfo.RenderOrder значение ETiledRenderOrder::RightDown
472 Иначе
472   Если (RenderOrderStr == TEXT("right-up"))
474     Записывает в OutParsedInfo.RenderOrder значение ETiledRenderOrder::RightUp
476   Иначе
476     Если (RenderOrderStr == TEXT("left-down"))
478       Записывает в OutParsedInfo.RenderOrder значение ETiledRenderOrder::LeftDown
480     Иначе
480       Если (RenderOrderStr == TEXT("left-up"))
482         Записывает в OutParsedInfo.RenderOrder значение ETiledRenderOrder::LeftUp
484       Иначе
484         Если (!RenderOrderStr.IsEmpty())
486           Вызывает TILED_IMPORT_ERROR(TEXT("Failed to parse '%s'.  Invalid value for '%s' ('%s' but expected 'right-down', 'right-up', 'left-down', or 'left-up')"), *NameForErrors, TEXT("renderorder"), *RenderOrderStr)
487           Записывает в bSuccessfullyParsed значение false
491 Объявляет — const FString ColorHexStr = FPaperJSONHelpers::ReadString(Tree, TEXT("backgroundcolor"), FString());
492 Если (!ColorHexStr.IsEmpty())
494   Записывает в OutParsedInfo.BackgroundColor значение FColor::FromHex(ColorHexStr)
498 Объявляет — const FString OrientationModeStr = FPaperJSONHelpers::ReadString(Tree, TEXT("orientation"), FString());
499 Если (OrientationModeStr == TEXT("orthogonal"))
501   Записывает в OutParsedInfo.Orientation значение ETiledOrientation::Orthogonal
503 Иначе
503   Если (OrientationModeStr == TEXT("isometric"))
505     Записывает в OutParsedInfo.Orientation значение ETiledOrientation::Isometric
507   Иначе
507     Если (OrientationModeStr == TEXT("staggered"))
509       Записывает в OutParsedInfo.Orientation значение ETiledOrientation::Staggered
511     Иначе
511       Если (OrientationModeStr == TEXT("hexagonal"))
513         Записывает в OutParsedInfo.Orientation значение ETiledOrientation::Hexagonal
515       Иначе
517         Вызывает TILED_IMPORT_ERROR(TEXT("Failed to parse '%s'.  Invalid value for '%s' ('%s' but expected 'orthogonal', 'isometric', 'staggered', or 'hexagonal')"), *NameForErrors, TEXT("orientation"), *OrientationModeStr)
518         Записывает в bSuccessfullyParsed значение false
519         Записывает в OutParsedInfo.Orientation значение ETiledOrientation::Unknown
```

<a id="sym-27270"></a>

## FTileMapFromTiled::FTileMapFromTiled

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 526 · function

```
FTileMapFromTiled::FTileMapFromTiled()
```

AST · строки 526–539

```
527 Инициализирует — : FileVersion(0) , Width(0) , Height(0) , TileWidth(0) , TileHeight(0) , Orientation(ETiledOrientation::Unknown) , HexSideLength(0) , StaggerAxis(ETiledStaggerAxis::Y) , StaggerIndex(ETiledStaggerIndex::Odd) , RenderOrder(ETiledRenderOrder::RightDown) , BackgroundColor(55, 55, 55)
538 Пустое тело функции.
```

<a id="sym-27271"></a>

## FTileMapFromTiled::IsValid

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 541 · function

```
bool FTileMapFromTiled::IsValid() const
```

AST · строки 541–544

```
543 Возвращает (FileVersion != 0) && (Width > 0) && (Height > 0) && (TileWidth > 0) && (TileHeight > 0) && (Orientation != ETiledOrientation::Unknown)
```

<a id="sym-27272"></a>

## FTileMapFromTiled::ConvertTileGIDToPaper2D

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 546 · function

```
FPaperTileInfo FTileMapFromTiled::ConvertTileGIDToPaper2D(uint32 GID) const
```

AST · строки 546–573

```
549 Объявляет — const uint32 Flags = GID >> 29;
550 Объявляет — const int32 TileIndex = (int32)(GID & ~(7U << 29));
552 Объявляет — FPaperTileInfo Result;
554 Цикл — for (int32 SetIndex = TileSets.Num() - 1; SetIndex >= 0; SetIndex--)
556   Объявляет — const int32 RelativeIndex = TileIndex - TileSets[SetIndex].FirstGID;
557   Если (RelativeIndex >= 0)
560     Если (UPaperTileSet* Set = CreatedTileSetAssets[SetIndex])
562       Записывает в Result.TileSet значение Set
563       Записывает в Result.PackedTileIndex значение RelativeIndex
564       Вызывает Result.SetFlagValue(EPaperTileFlags::FlipHorizontal, (Flags & 0x4) != 0)
565       Вызывает Result.SetFlagValue(EPaperTileFlags::FlipVertical, (Flags & 0x2) != 0)
566       Вызывает Result.SetFlagValue(EPaperTileFlags::FlipDiagonal, (Flags & 0x1) != 0)
568     Выходит из ближайшего цикла или switch — break;
572 Возвращает Result
```

<a id="sym-27273"></a>

## FTileMapFromTiled::GetOrientationType

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 575 · function

```
ETileMapProjectionMode::Type FTileMapFromTiled::GetOrientationType() const
```

AST · строки 575–589

```
577 Выбор ветви — switch (Orientation)
579   Ветка ETiledOrientation::Isometric
580     Возвращает ETileMapProjectionMode::IsometricDiamond
581   Ветка ETiledOrientation::Staggered
582     Возвращает ETileMapProjectionMode::IsometricStaggered
583   Ветка ETiledOrientation::Hexagonal
584     Возвращает ETileMapProjectionMode::HexagonalStaggered
585   Ветка ETiledOrientation::Orthogonal
586   Ветка default
587     Возвращает ETileMapProjectionMode::Orthogonal
588 Операция — ;
```

<a id="sym-27274"></a>

## FTileSetFromTiled::FTileSetFromTiled

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 594 · function

```
FTileSetFromTiled::FTileSetFromTiled()
```

AST · строки 594–607

```
595 Инициализирует — : FirstGID(INDEX_NONE) , ImageWidth(0) , ImageHeight(0) , bRemoveTransparentColor(false) , ImageTransparentColor(FColor::Magenta) , TileOffsetX(0) , TileOffsetY(0) , Margin(0) , Spacing(0) , TileWidth(0) , TileHeight(0)
606 Пустое тело функции.
```

<a id="sym-27275"></a>

## FTileSetFromTiled::ParseTileSetFromJSON

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 609 · function

```
void FTileSetFromTiled::ParseTileSetFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 609–722

```
611 Объявляет — bool bSuccessfullyParsed = true;
614 Объявляет — FRequiredIntField IntFields[] = { FRequiredIntField( FirstGID, TEXT("firstgid"), 1 ), FRequiredIntField( ImageWidth, TEXT("imagewidth"), 1 ), FRequiredIntField( ImageHeight, TEXT("imageheight"), 1 ), FRequiredIntField( Margin, TEXT("margin"), 0 ), FRequiredIntField( Spacing, TEXT("spacing"), 0 ), FRequiredIntField( TileWidth, TEXT("tilewidth"), 1 ), FRequiredIntField( TileHeight, TEXT("tileheight"), 1 ) };
624 Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && ParseIntegerFields(IntFields, UE_ARRAY_COUNT(IntFields), Tree, NameForErrors, bSilent)
627 Если (bSuccessfullyParsed)
629   Объявляет — FIntPoint TileOffsetTemp;
631   Если (Tree->HasField(TEXT("tileoffset")))
633     Если (FPaperJSONHelpers::ReadIntPoint(Tree, TEXT("tileoffset"), /*out*/ TileOffsetTemp))
635       Записывает в TileOffsetX значение TileOffsetTemp.X
636       Записывает в TileOffsetY значение TileOffsetTemp.Y
638     Иначе
640       Вызывает TILED_IMPORT_ERROR(TEXT("Failed to parse '%s'.  Invalid or missing value for '%s'"), *NameForErrors, TEXT("tileoffset"))
641       Записывает в bSuccessfullyParsed значение false
647 Записывает в Name значение FPaperJSONHelpers::ReadString(Tree, TEXT("name"), FString())
648 Если (Name.IsEmpty())
650   Вызывает TILED_IMPORT_WARNING(TEXT("Expected a non-empty name for each tile set in '%s', generating a new name"), *NameForErrors)
651   Записывает в Name значение FString::Printf(TEXT("TileSetStartingAt%d"), FirstGID)
655 Записывает в ImagePath значение FPaperJSONHelpers::ReadString(Tree, TEXT("image"), FString())
656 Если (ImagePath.IsEmpty())
658   Вызывает TILED_IMPORT_ERROR(TEXT("Failed to parse '%s'.  Invalid value for '%s' ('%s' but expected a path to an image)"), *NameForErrors, TEXT("image"), *ImagePath)
659   Записывает в bSuccessfullyParsed значение false
663 Объявляет — const FString TransparentColorStr = FPaperJSONHelpers::ReadString(Tree, TEXT("transparentcolor"), FString());
664 Если (!TransparentColorStr.IsEmpty())
666   Записывает в bRemoveTransparentColor значение true
667   Записывает в ImageTransparentColor значение FColor::FromHex(TransparentColorStr)
671 Объявляет — const TSharedPtr<FJsonObject>* PropertiesSubobject;
672 Если (Tree->TryGetObjectField(TEXT("properties"), /*out*/ PropertiesSubobject))
674   Вызывает FTiledStringPair::ParsePropertyBag(/*out*/ Properties, *PropertiesSubobject, NameForErrors, bSilent)
678 Объявляет — const TArray<TSharedPtr<FJsonValue>>* TerrainTypesArray;
679 Если (Tree->TryGetArrayField(TEXT("terrains"), /*out*/ TerrainTypesArray))
681   Вызывает TerrainTypes.Reserve(TerrainTypesArray->Num())
682   Перебор — for (TSharedPtr<FJsonValue> TerrainTypeSrc : *TerrainTypesArray)
684     Объявляет — FTiledTerrain NewTerrainType;
685     Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && NewTerrainType.ParseFromJSON(TerrainTypeSrc->AsObject(), NameForErrors, bSilent)
686     Вызывает TerrainTypes.Add(NewTerrainType)
691 Объявляет — const TSharedPtr<FJsonObject>* PerTileInfoSubobject;
692 Если (Tree->TryGetObjectField(TEXT("tiles"), /*out*/ PerTileInfoSubobject))
694   Перебор — for (const auto& TileInfoSrcPair : (*PerTileInfoSubobject)->Values)
696     Объявляет — const int32 TileIndex = FCString::Atoi(*TileInfoSrcPair.Key);
697     Объявляет — const TSharedPtr<FJsonObject> TileInfoSrc = TileInfoSrcPair.Value->AsObject();
699     Объявляет — FTiledTileInfo& TileInfo = PerTileData.FindOrAdd(TileIndex);
701     Вызывает TileInfo.ParseTileInfoFromJSON(TileIndex, TileInfoSrc, NameForErrors, bSilent)
706 Объявляет — const TSharedPtr<FJsonObject>* PerTilePropertiesSubobject;
707 Если (Tree->TryGetObjectField(TEXT("tiles"), /*out*/ PerTilePropertiesSubobject))
709   Перебор — for (const auto& TilePropsSrcPair : (*PerTilePropertiesSubobject)->Values)
711     Объявляет — const int32 TileIndex = FCString::Atoi(*TilePropsSrcPair.Key);
712     Объявляет — const TSharedPtr<FJsonObject> TilePropsSrc = TilePropsSrcPair.Value->AsObject();
714     Объявляет — FTiledTileInfo& TileInfo = PerTileData.FindOrAdd(TileIndex);
716     Вызывает FTiledStringPair::ParsePropertyBag(/*out*/ TileInfo.Properties, TilePropsSrc, NameForErrors, bSilent)
```

<a id="sym-27276"></a>

## FTileSetFromTiled::IsValid

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 724 · function

```
bool FTileSetFromTiled::IsValid() const
```

AST · строки 724–727

```
726 Возвращает (TileWidth > 0) && (TileHeight > 0) && (FirstGID > 0)
```

<a id="sym-27277"></a>

## FTileLayerFromTiled::FTileLayerFromTiled

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 732 · function

```
FTileLayerFromTiled::FTileLayerFromTiled()
```

AST · строки 732–743

```
733 Инициализирует — : Width(0) , Height(0) , Color(FColor::White) , ObjectDrawOrder(ETiledObjectLayerDrawOrder::TopDown) , Opacity(1.0f) , bVisible(true) , LayerType(ETiledLayerType::TileLayer) , OffsetX(0) , OffsetY(0)
742 Пустое тело функции.
```

<a id="sym-27278"></a>

## FTileLayerFromTiled::ParseFromJSON

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 745 · function

```
bool FTileLayerFromTiled::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 745–877

```
747 Объявляет — bool bSuccessfullyParsed = true;
750 Объявляет — FRequiredIntField IntFields[] = { FRequiredIntField( Width, TEXT("width"), 0 ), FRequiredIntField( Height, TEXT("height"), 0 ), FRequiredIntField( OffsetX, TEXT("x"), 0 ), FRequiredIntField( OffsetY, TEXT("y"), 0 ) };
757 Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && ParseIntegerFields(IntFields, UE_ARRAY_COUNT(IntFields), Tree, NameForErrors, bSilent)
759 Если (!Tree->TryGetBoolField(TEXT("visible"), /*out*/ bVisible))
761   Записывает в bVisible значение true
764 Если (!FPaperJSONHelpers::ReadFloatNoDefault(Tree, TEXT("opacity"), /*out*/ Opacity))
766   Записывает в Opacity значение 1.0f
769 Если (!Tree->TryGetStringField(TEXT("name"), /*out*/ Name))
771   Вызывает TILED_IMPORT_ERROR(TEXT("Failed to parse '%s'.  Expected a layer name"), *NameForErrors)
772   Записывает в bSuccessfullyParsed значение false
776 Объявляет — const FString LayerTypeStr = FPaperJSONHelpers::ReadString(Tree, TEXT("type"), FString());
777 Если (LayerTypeStr == TEXT("tilelayer"))
779   Если ((Width < 1) || (Height < 1))
781     Вызывает TILED_IMPORT_ERROR(TEXT("Failed to parse '%s'.  Tile layers should be at least 1x1"), *NameForErrors)
782     Записывает в bSuccessfullyParsed значение false
785   Записывает в LayerType значение ETiledLayerType::TileLayer
787 Иначе
787   Если (LayerTypeStr == TEXT("objectgroup"))
789     Записывает в LayerType значение ETiledLayerType::ObjectGroup
791   Иначе
791     Если (LayerTypeStr == TEXT("imagelayer"))
793       Записывает в LayerType значение ETiledLayerType::ImageLayer
795     Иначе
797       Вызывает TILED_IMPORT_ERROR(TEXT("Failed to parse '%s'.  Invalid value for '%s' ('%s' but expected 'tilelayer' or 'objectgroup')"), *NameForErrors, TEXT("type"), *LayerTypeStr)
798       Записывает в bSuccessfullyParsed значение false
802 Объявляет — const FString ObjectDrawOrderStr = FPaperJSONHelpers::ReadString(Tree, TEXT("draworder"), FString());
803 Если (ObjectDrawOrderStr == TEXT("index"))
805   Записывает в ObjectDrawOrder значение ETiledObjectLayerDrawOrder::Index
807 Иначе
807   Если (ObjectDrawOrderStr == TEXT("topdown"))
809     Записывает в ObjectDrawOrder значение ETiledObjectLayerDrawOrder::TopDown
811   Иначе
811     Если (!ObjectDrawOrderStr.IsEmpty())
813       Вызывает TILED_IMPORT_ERROR(TEXT("Failed to parse '%s'.  Invalid value for '%s' ('%s' but expected 'index' or 'topdown')"), *NameForErrors, TEXT("draworder"), *ObjectDrawOrderStr)
814       Записывает в bSuccessfullyParsed значение false
818 Объявляет — const TSharedPtr<FJsonObject>* PropertiesSubobject;
819 Если (Tree->TryGetObjectField(TEXT("properties"), /*out*/ PropertiesSubobject))
821   Вызывает FTiledStringPair::ParsePropertyBag(/*out*/ Properties, *PropertiesSubobject, NameForErrors, bSilent)
825 Если (LayerType == ETiledLayerType::TileLayer)
827   Объявляет — const TArray<TSharedPtr<FJsonValue>>* DataArray;
828   Если (Tree->TryGetArrayField(TEXT("data"), /*out*/ DataArray))
830     Вызывает TileIndices.Reserve(DataArray->Num())
831     Перебор — for (TSharedPtr<FJsonValue> TileEntry : *DataArray)
833       Объявляет — const double TileIndexAsDouble = TileEntry->AsNumber();
834       Объявляет — uint32 TileID = (uint32)TileIndexAsDouble;
835       Вызывает TileIndices.Add(TileID)
838   Иначе
840     Вызывает TILED_IMPORT_ERROR(TEXT("Failed to parse '%s'.  Missing tile data for layer '%s'"), *NameForErrors, *Name)
841     Записывает в bSuccessfullyParsed значение false
844 Иначе
844   Если (LayerType == ETiledLayerType::ObjectGroup)
846     Объявляет — const TArray<TSharedPtr<FJsonValue>>* ObjectArray;
847     Если (Tree->TryGetArrayField(TEXT("objects"), /*out*/ ObjectArray))
849       Вызывает Objects.Reserve(ObjectArray->Num())
850       Перебор — for (TSharedPtr<FJsonValue> ObjectEntry : *ObjectArray)
852         Объявляет — FTiledObject NewObject;
853         Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && NewObject.ParseFromJSON(ObjectEntry->AsObject(), NameForErrors, bSilent)
854         Вызывает Objects.Add(NewObject)
857     Иначе
859       Вызывает TILED_IMPORT_ERROR(TEXT("Failed to parse '%s'.  Missing object data for layer '%s'"), *NameForErrors, *Name)
860       Записывает в bSuccessfullyParsed значение false
863   Иначе
863     Если (LayerType == ETiledLayerType::ImageLayer)
865       Записывает в OverlayImagePath значение FPaperJSONHelpers::ReadString(Tree, TEXT("image"), FString())
867     Иначе
869       Если (bSuccessfullyParsed)
871         Вызывает TILED_IMPORT_ERROR(TEXT("Failed to parse '%s'.  Unknown layer type for layer '%s'"), *NameForErrors, *Name)
872         Записывает в bSuccessfullyParsed значение false
876 Возвращает bSuccessfullyParsed
```

<a id="sym-27279"></a>

## FTileLayerFromTiled::IsValid

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 879 · function

```
bool FTileLayerFromTiled::IsValid() const
```

AST · строки 879–882

```
881 Возвращает (Width > 0) && (Height > 0) && (TileIndices.Num() == (Width*Height))
```

<a id="sym-27280"></a>

## FTiledTerrain::FTiledTerrain

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 887 · function

```
FTiledTerrain::FTiledTerrain()
```

AST · строки 887–890

```
888 Инициализирует — : SolidTileLocalIndex(0)
889 Пустое тело функции.
```

<a id="sym-27281"></a>

## FTiledTerrain::ParseFromJSON

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 892 · function

```
bool FTiledTerrain::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 892–907

```
894 Если (!Tree->TryGetStringField(TEXT("name"), /*out*/ TerrainName))
896   Вызывает TILED_IMPORT_ERROR(TEXT("Failed to parse '%s'.  Terrain entry is missing the 'name' field"), *NameForErrors)
897   Возвращает false
900 Если (!Tree->TryGetNumberField(TEXT("tile"), /*out*/ SolidTileLocalIndex))
902   Вызывает TILED_IMPORT_ERROR(TEXT("Failed to parse '%s'.  Terrain entry is missing the 'tile' field"), *NameForErrors)
903   Возвращает false
906 Возвращает true
```

<a id="sym-27282"></a>

## FTiledTileInfo::FTiledTileInfo

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 912 · function

```
FTiledTileInfo::FTiledTileInfo()
```

AST · строки 912–919

```
913 Инициализирует — : Probability(1.0f)
915 Цикл — for (int32 Index = 0; Index < 4; ++Index)
917   Записывает в TerrainIndices[Index] значение INDEX_NONE
```

<a id="sym-27283"></a>

## FTiledTileInfo::ParseTileInfoFromJSON

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 921 · function

```
bool FTiledTileInfo::ParseTileInfoFromJSON(int32 TileIndex,TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 921–980

```
923 Объявляет — bool bSuccessfullyParsed = true;
926 Объявляет — const TArray<TSharedPtr<FJsonValue>>* TerrainMembershipArray;
927 Если (Tree->TryGetArrayField(TEXT("terrain"), /*out*/ TerrainMembershipArray))
929   Если (TerrainMembershipArray->Num() == 4)
931     Цикл — for (int32 Index = 0; Index < 4; ++Index)
933       Объявляет — TSharedPtr<FJsonValue> MembershipIndex = (*TerrainMembershipArray)[Index];
935       Если (!MembershipIndex->TryGetNumber(TerrainIndices[Index]))
937         Вызывает TILED_IMPORT_ERROR(TEXT("Failed to parse '%s'.  The 'terrain' array for tile %d should contain 4 indices into the terrain array"), *NameForErrors, TileIndex)
938         Записывает в bSuccessfullyParsed значение false
942   Иначе
944     Вызывает TILED_IMPORT_ERROR(TEXT("Failed to parse '%s'.  The 'terrain' array for tile %d should contain 4 entries but it contained %d entries"), *NameForErrors, TileIndex, TerrainMembershipArray->Num())
945     Записывает в bSuccessfullyParsed значение false
950 Объявляет — double DoubleProbability;
951 Если (Tree->TryGetNumberField(TEXT("probability"), /*out*/ DoubleProbability))
953   Записывает в Probability значение FMath::Clamp<float>((float)DoubleProbability, 0.0f, 1.0f)
958 Объявляет — const TSharedPtr<FJsonObject>* ObjectGroupSubobject;
959 Если (Tree->TryGetObjectField(TEXT("objectgroup"), /*out*/ ObjectGroupSubobject))
961   Объявляет — const TArray<TSharedPtr<FJsonValue>>* ObjectArray;
962   Если ((*ObjectGroupSubobject)->TryGetArrayField(TEXT("objects"), /*out*/ ObjectArray))
964     Вызывает Objects.Reserve(ObjectArray->Num())
965     Перебор — for (TSharedPtr<FJsonValue> ObjectEntry : *ObjectArray)
967       Объявляет — FTiledObject NewObject;
968       Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && NewObject.ParseFromJSON(ObjectEntry->AsObject(), NameForErrors, bSilent)
969       Вызывает Objects.Add(NewObject)
972   Иначе
974     Вызывает TILED_IMPORT_ERROR(TEXT("Failed to parse '%s'.  Expected an 'objects' entry inside 'objectgroup' for tile %d"), *NameForErrors, TileIndex)
975     Записывает в bSuccessfullyParsed значение false
979 Возвращает bSuccessfullyParsed
```

<a id="sym-27284"></a>

## FTiledStringPair::ParsePropertyBag

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 985 · function

```
void FTiledStringPair::ParsePropertyBag(TArray<FTiledStringPair> & OutProperties,TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 985–992

```
987 Вызывает OutProperties.Reserve(Tree->Values.Num())
988 Перебор — for (auto KV : Tree->Values)
990   Вызывает OutProperties.Add(FTiledStringPair(FString(KV.Key), KV.Value->AsString()))
```

<a id="sym-27285"></a>

## FTiledObject::FTiledObject

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 997 · function

```
FTiledObject::FTiledObject()
```

AST · строки 997–1008

```
998 Инициализирует — : TiledObjectType(ETiledObjectType::Box) , ID(0) , bVisible(true) , X(0.0) , Y(0.0) , Width(0.0) , Height(0.0) , RotationDegrees(0.0) , TileGID(0)
1007 Пустое тело функции.
```

<a id="sym-27286"></a>

## FTiledObject::ParseFromJSON

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 1010 · function

```
bool FTiledObject::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 1010–1084

```
1012 Объявляет — bool bSuccessfullyParsed = true;
1015 Объявляет — FRequiredDoubleField FloatFields[] = { FRequiredDoubleField(Width, TEXT("width"), 0.0), FRequiredDoubleField(Height, TEXT("height"), 0.0), FRequiredDoubleField(X, TEXT("x"), -MAX_FLT), FRequiredDoubleField(Y, TEXT("y"), -MAX_FLT), FRequiredDoubleField(RotationDegrees, TEXT("rotation"), -MAX_FLT) };
1023 Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && ParseScalarFields(FloatFields, UE_ARRAY_COUNT(FloatFields), Tree, NameForErrors, bSilent)
1025 Если (!Tree->TryGetBoolField(TEXT("visible"), /*out*/ bVisible))
1027   Записывает в bVisible значение true
1030 Если (!Tree->TryGetStringField(TEXT("name"), /*out*/ Name))
1032   Вызывает TILED_IMPORT_ERROR(TEXT("Failed to parse '%s'.  Expected an object name"), *NameForErrors)
1033   Записывает в bSuccessfullyParsed значение false
1036 Если (!Tree->TryGetStringField(TEXT("type"), /*out*/ UserType))
1038   Вызывает TILED_IMPORT_ERROR(TEXT("Failed to parse '%s'.  Expected an object type"), *NameForErrors)
1039   Записывает в bSuccessfullyParsed значение false
1042 Если (!Tree->TryGetNumberField(TEXT("id"), /*out*/ ID))
1044   Вызывает TILED_IMPORT_ERROR(TEXT("Failed to parse '%s'.  Expected an object ID"), *NameForErrors)
1045   Записывает в bSuccessfullyParsed значение false
1048 Объявляет — const TSharedPtr<FJsonObject>* PropertiesSubobject;
1049 Если (Tree->TryGetObjectField(TEXT("properties"), /*out*/ PropertiesSubobject))
1051   Вызывает FTiledStringPair::ParsePropertyBag(/*out*/ Properties, *PropertiesSubobject, NameForErrors, bSilent)
1055 Если (Tree->TryGetNumberField(TEXT("gid"), /*out*/ TileGID))
1057   Записывает в TiledObjectType значение ETiledObjectType::PlacedTile
1059 Иначе
1059   Если (Tree->HasField(TEXT("ellipse")))
1061     Записывает в TiledObjectType значение ETiledObjectType::Ellipse
1063   Иначе
1065     Объявляет — const TArray<TSharedPtr<FJsonValue>>* PointsArray;
1066     Если (Tree->TryGetArrayField(TEXT("polygon"), /*out*/ PointsArray))
1068       Записывает в TiledObjectType значение ETiledObjectType::Polygon
1069       Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && ParsePointArray(/*out*/ Points, *PointsArray, NameForErrors, bSilent)
1071     Иначе
1071       Если (Tree->TryGetArrayField(TEXT("polyline"), /*out*/ PointsArray))
1073         Записывает в TiledObjectType значение ETiledObjectType::Polyline
1074         Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && ParsePointArray(/*out*/ Points, *PointsArray, NameForErrors, bSilent)
1076       Иначе
1078         Записывает в TiledObjectType значение ETiledObjectType::Box
1083 Возвращает bSuccessfullyParsed
```

<a id="sym-27287"></a>

## FTiledObject::ParsePointArray

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 1086 · function

```
bool FTiledObject::ParsePointArray(TArray<FVector2D> & OutPoints,const TArray<TSharedPtr<FJsonValue>> & InArray,const FString & NameForErrors,bool bSilent)
```

AST · строки 1086–1107

```
1088 Объявляет — bool bSuccessfullyParsed = true;
1090 Вызывает OutPoints.Reserve(InArray.Num())
1091 Перебор — for (TSharedPtr<FJsonValue> ArrayElement : InArray)
1093   Объявляет — double X = 0.0;
1094   Объявляет — double Y = 0.0;
1096   Объявляет — FRequiredDoubleField FloatFields[] = { FRequiredDoubleField(X, TEXT("x"), -MAX_FLT), FRequiredDoubleField(Y, TEXT("y"), -MAX_FLT) };
1101   Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && ParseScalarFields(FloatFields, UE_ARRAY_COUNT(FloatFields), ArrayElement->AsObject(), NameForErrors, bSilent)
1103   Вызывает OutPoints.Add(FVector2D(X, Y))
1106 Возвращает bSuccessfullyParsed
```

<a id="sym-27288"></a>

## FTiledObject::AddToSpriteGeometryCollection

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 1109 · function

```
void FTiledObject::AddToSpriteGeometryCollection(const FVector2D & Offset,const TArray<FTiledObject> & InObjects,FSpriteGeometryCollection & InOutShapes)
```

AST · строки 1109–1156

```
1111 Перебор — for (const FTiledObject& SourceObject : InObjects)
1113   Объявляет — const FVector2D SourcePos = Offset + FVector2D(SourceObject.X, SourceObject.Y);
1114   Объявляет — const float SmallerWidthOrHeight = FMath::Min(SourceObject.Width, SourceObject.Height);
1116   Объявляет — bool bCreatedShape = false;
1117   Выбор ветви — switch (SourceObject.TiledObjectType)
1119     Ветка ETiledObjectType::Box
1120       Вызывает InOutShapes.AddRectangleShape(SourcePos, FVector2D(SourceObject.Width, SourceObject.Height))
1121       Записывает в bCreatedShape значение true
1122       Выходит из ближайшего цикла или switch — break;
1123     Ветка ETiledObjectType::Ellipse
1124       Вызывает InOutShapes.AddRectangleShape(SourcePos, FVector2D(SmallerWidthOrHeight, SmallerWidthOrHeight))
1125       Записывает в bCreatedShape значение true
1126       Выходит из ближайшего цикла или switch — break;
1127     Ветка ETiledObjectType::Polygon
1129       Объявляет — FSpriteGeometryShape NewShape;
1130       Записывает в NewShape.ShapeType значение ESpriteShapeType::Polygon
1131       Записывает в NewShape.BoxPosition значение SourcePos
1132       Записывает в NewShape.Vertices значение SourceObject.Points
1133       Вызывает InOutShapes.Shapes.Add(NewShape)
1134       Записывает в bCreatedShape значение true
1136       Выходит из ближайшего цикла или switch — break;
1137     Ветка ETiledObjectType::PlacedTile
1138       Вызывает UE_LOGF(LogPaperTiledImporter, Warning, "Ignoring Tiled Object of type PlacedTile")
1139       Выходит из ближайшего цикла или switch — break;
1140     Ветка ETiledObjectType::Polyline
1141       Вызывает UE_LOGF(LogPaperTiledImporter, Warning, "Ignoring Tiled Object of type Polyline")
1142       Выходит из ближайшего цикла или switch — break;
1143     Ветка default
1144       Вызывает ensureMsgf(false, TEXT("Unknown enumerant in ETiledObjectType"))
1145       Выходит из ближайшего цикла или switch — break;
1148   Если (bCreatedShape)
1150     Объявляет — const float RotationUnwound = FMath::Fmod(SourceObject.RotationDegrees, 360.0);
1151     Записывает в InOutShapes.Shapes.Last().Rotation значение RotationUnwound
1155 Вызывает InOutShapes.ConditionGeometry()
```

<a id="sym-27289"></a>

## UPaperTiledImporterFactory::FinalizeTileMap

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 1158 · function

```
void UPaperTiledImporterFactory::FinalizeTileMap(FTileMapFromTiled & GlobalInfo,UPaperTileMap * TileMap)
```

AST · строки 1158–1205

```
1160 Объявляет — const UPaperImporterSettings* ImporterSettings = GetDefault<UPaperImporterSettings>();
1163 Объявляет — UPaperTileSet* DefaultTileSet = (GlobalInfo.CreatedTileSetAssets.Num() > 0) ? GlobalInfo.CreatedTileSetAssets[0] : nullptr;
1164 Записывает в TileMap->SelectedTileSet значение DefaultTileSet
1167 Записывает в TileMap->PixelsPerUnrealUnit значение ImporterSettings->GetDefaultPixelsPerUnrealUnit()
1170 Объявляет — ESpriteInitMaterialType BestMaterial = ESpriteInitMaterialType::Masked;
1171 Если (ImporterSettings->ShouldPickBestMaterialWhenCreatingTileMaps())
1173   Записывает в BestMaterial значение ESpriteInitMaterialType::Automatic
1174   Перебор — for (UPaperTileSet* TileSet : GlobalInfo.CreatedTileSetAssets)
1176     Если ((TileSet != nullptr) && (TileSet->GetTileSheetTexture() != nullptr))
1178       Объявляет — ESpriteInitMaterialType TileSheetMaterial = ImporterSettings->AnalyzeTextureForDesiredMaterialType(TileSet->GetTileSheetTexture(), FIntPoint::ZeroValue, TileSet->GetTileSheetAuthoredSize());
1180       Выбор ветви — switch (TileSheetMaterial)
1182         Ветка ESpriteInitMaterialType::Opaque
1183         Ветка ESpriteInitMaterialType::Masked
1184           Записывает в BestMaterial значение ((BestMaterial == ESpriteInitMaterialType::Automatic) || (BestMaterial == ESpriteInitMaterialType::Opaque)) ? TileSheetMaterial : BestMaterial
1185           Выходит из ближайшего цикла или switch — break;
1186         Ветка ESpriteInitMaterialType::Translucent
1187           Записывает в BestMaterial значение TileSheetMaterial
1188           Выходит из ближайшего цикла или switch — break;
1194 Если (BestMaterial == ESpriteInitMaterialType::Automatic)
1197   Записывает в BestMaterial значение ESpriteInitMaterialType::Masked
1200 Если (BestMaterial != ESpriteInitMaterialType::LeaveAsIs)
1202   Объявляет — const bool bUseLitMaterial = false;
1203   Записывает в TileMap->Material значение ImporterSettings->GetDefaultMaterial(BestMaterial, bUseLitMaterial)
```

<a id="sym-27290"></a>

## UPaperTiledImporterFactory::ConvertTileSets

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterFactory.cpp, строка 1207 · function

```
bool UPaperTiledImporterFactory::ConvertTileSets(FTileMapFromTiled & GlobalInfo,const FString & CurrentSourcePath,const FString & LongPackagePath,EObjectFlags Flags)
```

AST · строки 1207–1301

```
1209 Объявляет — bool bLoadedSuccessfully = true;
1211 Перебор — for (const FTileSetFromTiled& TileSetData : GlobalInfo.TileSets)
1213   Если (TileSetData.IsValid())
1215     Объявляет — const FString TargetTileSetPath = LongPackagePath;
1216     Объявляет — const FString TargetTexturePath = LongPackagePath / TEXT("Textures");
1218     Объявляет — UPaperTileSet* TileSetAsset = CastChecked<UPaperTileSet>(CreateNewAsset(UPaperTileSet::StaticClass(), TargetTileSetPath, TileSetData.Name, Flags));
1219     Вызывает TileSetAsset->Modify()
1221     Вызывает TileSetAsset->SetTileSize(FIntPoint(TileSetData.TileWidth, TileSetData.TileHeight))
1222     Вызывает TileSetAsset->SetMargin(FIntMargin(TileSetData.Margin))
1223     Вызывает TileSetAsset->SetPerTileSpacing(FIntPoint(TileSetData.Spacing, TileSetData.Spacing))
1224     Вызывает TileSetAsset->SetDrawingOffset(FIntPoint(TileSetData.TileOffsetX, TileSetData.TileOffsetY))
1227     Объявляет — const FString SourceImageFilename = FPaths::Combine(*CurrentSourcePath, *TileSetData.ImagePath);
1229     Если (UTexture2D* ImportedTileSheetTexture = ImportTexture(SourceImageFilename, TargetTexturePath))
1231       Вызывает TileSetAsset->SetTileSheetTexture(ImportedTileSheetTexture)
1233     Иначе
1235       Вызывает UE_LOGF(LogPaperTiledImporter, Warning, "Failed to import tile set image '%ls' referenced from tile set '%ls'.", *TileSetData.ImagePath, *TileSetData.Name)
1236       Записывает в bLoadedSuccessfully значение false
1240     Объявляет — FPropertyChangedEvent InteractiveRebuildTileSet(nullptr, EPropertyChangeType::Interactive);
1241     Вызывает TileSetAsset->PostEditChangeProperty(InteractiveRebuildTileSet)
1244     Объявляет — const int32 MaxTerrainTypes = 0xFE;
1245     Объявляет — const uint8 NoTerrainMembershipIndex = 0xFF;
1246     Если (TileSetData.TerrainTypes.Num() > MaxTerrainTypes)
1248       Вызывает UE_LOGF(LogPaperTiledImporter, Warning, "Tile set '%ls' contains more than %d terrain types, ones above this will be ignored.", *TileSetData.Name, MaxTerrainTypes)
1250     Объявляет — const int32 NumTerrainsToCopy = FMath::Min<int32>(TileSetData.TerrainTypes.Num(), MaxTerrainTypes);
1251     Цикл — for (int32 TerrainIndex = 0; TerrainIndex < NumTerrainsToCopy; ++TerrainIndex)
1253       Объявляет — const FTiledTerrain& SourceTerrain = TileSetData.TerrainTypes[TerrainIndex];
1255       Объявляет — FPaperTileSetTerrain DestTerrain;
1256       Записывает в DestTerrain.TerrainName значение SourceTerrain.TerrainName
1257       Записывает в DestTerrain.CenterTileIndex значение SourceTerrain.SolidTileLocalIndex
1259       Вызывает TileSetAsset->AddTerrainDescription(DestTerrain)
1263     Объявляет — const int32 NumTilesCreated = TileSetAsset->GetTileCount();
1264     Перебор — for (const auto& KV : TileSetData.PerTileData)
1266       Объявляет — const int32 TileIndex = KV.Key;
1267       Объявляет — const FTiledTileInfo& SourceTileData = KV.Value;
1269       Если (FPaperTileMetadata* TargetTileData = TileSetAsset->GetMutableTileMetadata(TileIndex))
1272         Вызывает FTiledObject::AddToSpriteGeometryCollection(FVector2D::ZeroVector, SourceTileData.Objects, TargetTileData->CollisionData)
1275         Цикл — for (int32 Index = 0; Index < 4; ++Index)
1277           Объявляет — const int32 SourceTerrainIndex = SourceTileData.TerrainIndices[Index];
1279           Объявляет — const uint8 DestTerrainIndex = ((SourceTerrainIndex >= 0) && (SourceTerrainIndex < NumTerrainsToCopy)) ? (uint8)SourceTerrainIndex : NoTerrainMembershipIndex;
1280           Записывает в TargetTileData->TerrainMembership[Index] значение DestTerrainIndex
1288     Объявляет — FPropertyChangedEvent FinalRebuildTileSet(nullptr, EPropertyChangeType::ValueSet);
1289     Вызывает TileSetAsset->PostEditChangeProperty(FinalRebuildTileSet)
1292     Вызывает GlobalInfo.CreatedTileSetAssets.Add(TileSetAsset)
1294   Иначе
1296     Вызывает GlobalInfo.CreatedTileSetAssets.Add(nullptr)
1300 Возвращает bLoadedSuccessfully
```

<a id="sym-27291"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPaperTiledImporter,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-27292"></a>

## FPaperTiledImporterModule::StartupModule

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterModule.cpp, строка 12 · function

```
void FPaperTiledImporterModule::StartupModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-27293"></a>

## FPaperTiledImporterModule::ShutdownModule

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterModule.cpp, строка 16 · function

```
void FPaperTiledImporterModule::ShutdownModule()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-27294"></a>

## IMPLEMENT_MODULE

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterModule.cpp, строка 23 · prototype

```
IMPLEMENT_MODULE(FPaperTiledImporterModule,PaperTiledImporter)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-27295"></a>

## DEFINE_LOG_CATEGORY

Plugins/2D/Paper2D/Source/PaperTiledImporter/Private/PaperTiledImporterModule.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY(LogPaperTiledImporter)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-27296"></a>

## FPlanarConstraintSnapPolicy::FPlanarConstraintSnapPolicy

Plugins/2D/Paper2D/Source/SmartSnapping/Private/PlanarConstraintSnapPolicy.cpp, строка 8 · function

```
FPlanarConstraintSnapPolicy::FPlanarConstraintSnapPolicy()
```

AST · строки 8–15

```
11 Записывает в SnapPlane значение FPlane(0.0f, 1.0f, 0.0f, 0.0f)
12 Записывает в bIsEnabled значение false
```

<a id="sym-27297"></a>

## FPlanarConstraintSnapPolicy::SnapScale

Plugins/2D/Paper2D/Source/SmartSnapping/Private/PlanarConstraintSnapPolicy.cpp, строка 17 · function

```
void FPlanarConstraintSnapPolicy::SnapScale(FVector & Point,const FVector & GridBase)
```

AST · строки 17–20

```
18 Пустое тело функции.
```

<a id="sym-27298"></a>

## FPlanarConstraintSnapPolicy::SnapPointToGrid

Plugins/2D/Paper2D/Source/SmartSnapping/Private/PlanarConstraintSnapPolicy.cpp, строка 22 · function

```
void FPlanarConstraintSnapPolicy::SnapPointToGrid(FVector & Point,const FVector & GridBase)
```

AST · строки 22–29

```
24 Если (bIsEnabled)
27   Записывает в Point значение Point - (SnapPlane.PlaneDot(Point) * SnapPlane)
```

<a id="sym-27299"></a>

## FPlanarConstraintSnapPolicy::SnapRotatorToGrid

Plugins/2D/Paper2D/Source/SmartSnapping/Private/PlanarConstraintSnapPolicy.cpp, строка 31 · function

```
void FPlanarConstraintSnapPolicy::SnapRotatorToGrid(FRotator & Rotation)
```

AST · строки 31–34

```
32 Пустое тело функции.
```

<a id="sym-27300"></a>

## FPlanarConstraintSnapPolicy::ClearSnappingHelpers

Plugins/2D/Paper2D/Source/SmartSnapping/Private/PlanarConstraintSnapPolicy.cpp, строка 36 · function

```
void FPlanarConstraintSnapPolicy::ClearSnappingHelpers(bool bClearImmediately)
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-27301"></a>

## FPlanarConstraintSnapPolicy::DrawSnappingHelpers

Plugins/2D/Paper2D/Source/SmartSnapping/Private/PlanarConstraintSnapPolicy.cpp, строка 40 · function

```
void FPlanarConstraintSnapPolicy::DrawSnappingHelpers(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-27302"></a>

## FPlanarConstraintSnapPolicy::IsTranslationSnappingEnabled

Plugins/2D/Paper2D/Source/SmartSnapping/Private/PlanarConstraintSnapPolicy.cpp, строка 44 · function

```
bool FPlanarConstraintSnapPolicy::IsTranslationSnappingEnabled() const
```

Возвращает результат IsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает IsEnabled()
```

<a id="sym-27303"></a>

## FPlanarConstraintSnapPolicy::IsRotationSnappingEnabled

Plugins/2D/Paper2D/Source/SmartSnapping/Private/PlanarConstraintSnapPolicy.cpp, строка 49 · function

```
bool FPlanarConstraintSnapPolicy::IsRotationSnappingEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–52

```
51 Возвращает false
```

<a id="sym-27304"></a>

## FPlanarConstraintSnapPolicy::IsScaleSnappingEnabled

Plugins/2D/Paper2D/Source/SmartSnapping/Private/PlanarConstraintSnapPolicy.cpp, строка 54 · function

```
bool FPlanarConstraintSnapPolicy::IsScaleSnappingEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–57

```
56 Возвращает false
```

<a id="sym-27305"></a>

## FPlanarConstraintSnapPolicy::IsEnabled

Plugins/2D/Paper2D/Source/SmartSnapping/Private/PlanarConstraintSnapPolicy.cpp, строка 59 · function

```
bool FPlanarConstraintSnapPolicy::IsEnabled() const
```

AST · строки 59–62

```
61 Возвращает bIsEnabled
```

<a id="sym-27306"></a>

## FPlanarConstraintSnapPolicy::ToggleEnabled

Plugins/2D/Paper2D/Source/SmartSnapping/Private/PlanarConstraintSnapPolicy.cpp, строка 64 · function

```
void FPlanarConstraintSnapPolicy::ToggleEnabled()
```

AST · строки 64–68

```
66 Записывает в bIsEnabled значение !bIsEnabled
```

<a id="sym-27307"></a>

## FPlanarConstraintSnapPolicy::IsEnabled

Plugins/2D/Paper2D/Source/SmartSnapping/Private/PlanarConstraintSnapPolicy.h, строка 19 · prototype

```
bool FPlanarConstraintSnapPolicy::IsEnabled() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27305)

<a id="sym-27308"></a>

## FPlanarConstraintSnapPolicy::ToggleEnabled

Plugins/2D/Paper2D/Source/SmartSnapping/Private/PlanarConstraintSnapPolicy.h, строка 20 · prototype

```
void FPlanarConstraintSnapPolicy::ToggleEnabled()
```

[Разбор связанной реализации](symbols-0028.md#sym-27306)

<a id="sym-27309"></a>

## FPlanarConstraintSnapPolicy::FPlanarConstraintSnapPolicy

Plugins/2D/Paper2D/Source/SmartSnapping/Private/PlanarConstraintSnapPolicy.h, строка 25 · prototype

```
FPlanarConstraintSnapPolicy::FPlanarConstraintSnapPolicy()
```

[Разбор связанной реализации](symbols-0028.md#sym-27296)

<a id="sym-27310"></a>

## FPlanarConstraintSnapPolicy::SnapScale

Plugins/2D/Paper2D/Source/SmartSnapping/Private/PlanarConstraintSnapPolicy.h, строка 28 · prototype

```
void FPlanarConstraintSnapPolicy::SnapScale(FVector & Point,const FVector & GridBase)
```

[Разбор связанной реализации](symbols-0028.md#sym-27297)

Комментарий исходника

```
ISnappingPolicy interface
```

<a id="sym-27311"></a>

## FPlanarConstraintSnapPolicy::SnapPointToGrid

Plugins/2D/Paper2D/Source/SmartSnapping/Private/PlanarConstraintSnapPolicy.h, строка 29 · prototype

```
void FPlanarConstraintSnapPolicy::SnapPointToGrid(FVector & Point,const FVector & GridBase)
```

[Разбор связанной реализации](symbols-0028.md#sym-27298)

<a id="sym-27312"></a>

## FPlanarConstraintSnapPolicy::SnapRotatorToGrid

Plugins/2D/Paper2D/Source/SmartSnapping/Private/PlanarConstraintSnapPolicy.h, строка 30 · prototype

```
void FPlanarConstraintSnapPolicy::SnapRotatorToGrid(FRotator & Rotation)
```

[Разбор связанной реализации](symbols-0028.md#sym-27299)

<a id="sym-27313"></a>

## FPlanarConstraintSnapPolicy::ClearSnappingHelpers

Plugins/2D/Paper2D/Source/SmartSnapping/Private/PlanarConstraintSnapPolicy.h, строка 31 · prototype

```
void FPlanarConstraintSnapPolicy::ClearSnappingHelpers(bool bClearImmediately)
```

[Разбор связанной реализации](symbols-0028.md#sym-27300)

<a id="sym-27314"></a>

## FPlanarConstraintSnapPolicy::DrawSnappingHelpers

Plugins/2D/Paper2D/Source/SmartSnapping/Private/PlanarConstraintSnapPolicy.h, строка 32 · prototype

```
void FPlanarConstraintSnapPolicy::DrawSnappingHelpers(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0028.md#sym-27301)

<a id="sym-27315"></a>

## FPlanarConstraintSnapPolicy::IsTranslationSnappingEnabled

Plugins/2D/Paper2D/Source/SmartSnapping/Private/PlanarConstraintSnapPolicy.h, строка 33 · prototype

```
bool FPlanarConstraintSnapPolicy::IsTranslationSnappingEnabled() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27302)

<a id="sym-27316"></a>

## FPlanarConstraintSnapPolicy::IsRotationSnappingEnabled

Plugins/2D/Paper2D/Source/SmartSnapping/Private/PlanarConstraintSnapPolicy.h, строка 34 · prototype

```
bool FPlanarConstraintSnapPolicy::IsRotationSnappingEnabled() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27303)

<a id="sym-27317"></a>

## FPlanarConstraintSnapPolicy::IsScaleSnappingEnabled

Plugins/2D/Paper2D/Source/SmartSnapping/Private/PlanarConstraintSnapPolicy.h, строка 35 · prototype

```
bool FPlanarConstraintSnapPolicy::IsScaleSnappingEnabled() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27304)

<a id="sym-27318"></a>

## FSmartSnappingModule::StartupModule

Plugins/2D/Paper2D/Source/SmartSnapping/Private/SmartSnappingModule.cpp, строка 20 · function

```
void FSmartSnappingModule::StartupModule()
```

AST · строки 20–42

```
22 Если (!IsRunningCommandlet())
25   Записывает в PlanarPolicy значение MakeShareable(new FPlanarConstraintSnapPolicy)
27   Объявляет — IViewportSnappingModule& SnappingModule = FModuleManager::LoadModuleChecked<IViewportSnappingModule>("ViewportSnapping");
28   Вызывает SnappingModule.RegisterSnappingPolicy(PlanarPolicy)
34   Записывает в ViewMenuExtender значение FLevelEditorModule::FLevelEditorMenuExtender::CreateRaw(this, &FSmartSnappingModule::OnExtendLevelEditorViewMenu)
36   Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::LoadModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
37   Объявляет — auto& MenuExtenders = LevelEditor.GetAllLevelEditorToolbarViewMenuExtenders();
38   Вызывает MenuExtenders.Add(ViewMenuExtender)
39   Записывает в ViewMenuExtenderHandle значение MenuExtenders.Last().GetHandle()
```

<a id="sym-27319"></a>

## FSmartSnappingModule::ShutdownModule

Plugins/2D/Paper2D/Source/SmartSnapping/Private/SmartSnappingModule.cpp, строка 44 · function

```
void FSmartSnappingModule::ShutdownModule()
```

AST · строки 44–61

```
46 Если (UObjectInitialized() && !IsRunningCommandlet())
50   Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>( TEXT("LevelEditor") );
51   Вызывает LevelEditor.GetAllLevelEditorToolbarViewMenuExtenders().RemoveAll([this](const FLevelEditorModule::FLevelEditorMenuExtender& Extender) { return Extender.GetHandle() == ViewMenuExtenderHandle; })
57   Объявляет — IViewportSnappingModule& SnappingModule = FModuleManager::LoadModuleChecked<IViewportSnappingModule>("ViewportSnapping");
58   Вызывает SnappingModule.UnregisterSnappingPolicy(PlanarPolicy)
59   Вызывает PlanarPolicy.Reset()
```

<a id="sym-27320"></a>

## FSmartSnappingModule::ShutdownModule::__anon15b80ed60102

Plugins/2D/Paper2D/Source/SmartSnapping/Private/SmartSnappingModule.cpp, строка 51 · function

```
FSmartSnappingModule::ShutdownModule::__anon15b80ed60102(const FLevelEditorModule::FLevelEditorMenuExtender& Extender)
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — [this]
51 Возвращает Extender.GetHandle() == ViewMenuExtenderHandle
```

<a id="sym-27321"></a>

## FSmartSnappingModule::CreateSnappingOptionsMenu

Plugins/2D/Paper2D/Source/SmartSnapping/Private/SmartSnappingModule.cpp, строка 63 · function

```
void FSmartSnappingModule::CreateSnappingOptionsMenu(FMenuBuilder & Builder)
```

AST · строки 63–86

```
65 Объявляет — FUIAction Action_TogglePlanarSnap( FExecuteAction::CreateRaw(PlanarPolicy.Get(), &FPlanarConstraintSnapPolicy::ToggleEnabled), FCanExecuteAction(), FIsActionChecked::CreateRaw(PlanarPolicy.Get(), &FPlanarConstraintSnapPolicy::IsEnabled));
69 Вызывает Builder.AddMenuEntry( LOCTEXT("View_Extension_PlanarSnap_Enable", "Planar"), LOCTEXT( "View_Extension_PlanarSnap_Tooltip", "If Enabled, actors will snap to the nearest location on the constraint plane (NOTE: Only works correctly in perspective views right now!)" ), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ViewportToolbar.SnapPlanar"), Action_TogglePlanarSnap, NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-27322"></a>

## FSmartSnappingModule::OnExtendLevelEditorViewMenu

Plugins/2D/Paper2D/Source/SmartSnapping/Private/SmartSnappingModule.cpp, строка 88 · function

```
TSharedRef<FExtender> FSmartSnappingModule::OnExtendLevelEditorViewMenu(const TSharedRef<FUICommandList> CommandList)
```

AST · строки 88–99

```
90 Объявляет — TSharedRef<FExtender> Extender(new FExtender());
92 Вызывает Extender->AddMenuExtension( "Snapping", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateRaw(this, &FSmartSnappingModule::CreateSnappingOptionsMenu))
98 Возвращает Extender
```

<a id="sym-27323"></a>

## IMPLEMENT_MODULE

Plugins/2D/Paper2D/Source/SmartSnapping/Private/SmartSnappingModule.cpp, строка 104 · prototype

```
IMPLEMENT_MODULE(FSmartSnappingModule,SmartSnapping)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-27324"></a>

## UPaperSpriterImportData::UPaperSpriterImportData

Plugins/2D/Paper2D/Source/SpriterImporter/Private/PaperSpriterImportData.cpp, строка 9 · function

```
UPaperSpriterImportData::UPaperSpriterImportData(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–13

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-27325"></a>

## UPaperSpriterImportData::GetAssetRegistryTags

Plugins/2D/Paper2D/Source/SpriterImporter/Private/PaperSpriterImportData.cpp, строка 15 · function

```
void UPaperSpriterImportData::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 15–23

```
17 Если (AssetImportData != nullptr)
19   Вызывает Context.AddTag( FAssetRegistryTag(SourceFileTagName(), AssetImportData->GetSourceData().ToJson(), FAssetRegistryTag::TT_Hidden) )
22 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-27326"></a>

## UPaperSpriterImportData::GetAssetRegistryTags

Plugins/2D/Paper2D/Source/SpriterImporter/Private/PaperSpriterImportData.h, строка 43 · prototype

```
void UPaperSpriterImportData::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27325)

Комментарий исходника

```
Override to ensure we write out the asset import data
```

<a id="sym-27327"></a>

## FSpriterAuditTools::Get

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 53 · function

```
FSpriterAuditTools & FSpriterAuditTools::Get()
```

Границы Ctags · строки 53–57

```
55 Объявляет — static FSpriterAuditTools StaticInstance;
56 Возвращает StaticInstance
```

<a id="sym-27328"></a>

## FSpriterAuditTools::AuditKeys

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 59 · function

```
void FSpriterAuditTools::AuditKeys(const TSet<FString> & TestSet,const TSharedPtr<FJsonObject> Tree,const FString & ContextString)
```

AST · строки 59–71

```
61 Перебор — for (const auto& KVP : Tree->Values)
63   Если (!TestSet.Contains(KVP.Key))
65     Объявляет — const bool bSilent = false;
66     Вызывает SPRITER_IMPORT_WARNING(TEXT("Unexpected field '%s' in context '%s'.  Parsing will continue but not all information is being imported."), *KVP.Key, *ContextString)
67     Объявляет — static int32 A = 0;
68     Операция — ++A
```

<a id="sym-27329"></a>

## FSpriterAuditTools::FSpriterAuditTools

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 74 · function

```
FSpriterAuditTools::FSpriterAuditTools()
```

AST · строки 74–216

```
76 Вызывает KnownSpatialInfoKeys.Add(TEXT("x"))
77 Вызывает KnownSpatialInfoKeys.Add(TEXT("y"))
78 Вызывает KnownSpatialInfoKeys.Add(TEXT("angle"))
79 Вызывает KnownSpatialInfoKeys.Add(TEXT("scale_x"))
80 Вызывает KnownSpatialInfoKeys.Add(TEXT("scale_y"))
81 Вызывает KnownSpatialInfoKeys.Add(TEXT("r"))
82 Вызывает KnownSpatialInfoKeys.Add(TEXT("g"))
83 Вызывает KnownSpatialInfoKeys.Add(TEXT("b"))
84 Вызывает KnownSpatialInfoKeys.Add(TEXT("a"))
86 Вызывает KnownFileKeys.Add(TEXT("name"))
87 Вызывает KnownFileKeys.Add(TEXT("pivot_x"))
88 Вызывает KnownFileKeys.Add(TEXT("pivot_y"))
89 Вызывает KnownFileKeys.Add(TEXT("width"))
90 Вызывает KnownFileKeys.Add(TEXT("height"))
91 Вызывает KnownFileKeys.Add(TEXT("type"))
92 Вызывает KnownFileKeys.Add(TEXT("id"))
94 Вызывает KnownFolderKeys.Add(TEXT("name"))
95 Вызывает KnownFolderKeys.Add(TEXT("file"))
96 Вызывает KnownFolderKeys.Add(TEXT("id"))
98 Вызывает KnownMapInstructionKeys.Add(TEXT("file"))
99 Вызывает KnownMapInstructionKeys.Add(TEXT("folder"))
100 Вызывает KnownMapInstructionKeys.Add(TEXT("target_file"))
101 Вызывает KnownMapInstructionKeys.Add(TEXT("target_folder"))
103 Вызывает KnownTagLineKeyTagKeys.Add(TEXT("t"))
104 Вызывает KnownTagLineKeyTagKeys.Add(TEXT("id"))
106 Вызывает KnownTagLineKeyKeys.Add(TEXT("time"))
107 Вызывает KnownTagLineKeyKeys.Add(TEXT("tag"))
108 Вызывает KnownTagLineKeyKeys.Add(TEXT("id"))
110 Вызывает KnownTagLineKeys.Add(TEXT("key"))
112 Вызывает KnownValLineKeyKeys.Add(TEXT("time"))
113 Вызывает KnownValLineKeyKeys.Add(TEXT("val"))
114 Вызывает KnownValLineKeyKeys.Add(TEXT("id"))
116 Вызывает KnownValLineKeys.Add(TEXT("def"))
117 Вызывает KnownValLineKeys.Add(TEXT("key"))
118 Вызывает KnownValLineKeys.Add(TEXT("id"))
120 Вызывает KnownMetaKeys.Add(TEXT("tagline"))
121 Вызывает KnownMetaKeys.Add(TEXT("valline"))
123 Вызывает KnownRefKeys.Add(TEXT("key"))
124 Вызывает KnownRefKeys.Add(TEXT("parent"))
125 Вызывает KnownRefKeys.Add(TEXT("timeline"))
126 Вызывает KnownRefKeys.Add(TEXT("id"))
128 Вызывает KnownObjectRefKeys.Append(KnownRefKeys)
129 Вызывает KnownObjectRefKeys.Add(TEXT("z_index"))
131 Вызывает KnownMainlineKeyKeys.Add(TEXT("time"))
132 Вызывает KnownMainlineKeyKeys.Add(TEXT("bone_ref"))
133 Вызывает KnownMainlineKeyKeys.Add(TEXT("object_ref"))
134 Вызывает KnownMainlineKeyKeys.Add(TEXT("curve_type"))
135 Вызывает KnownMainlineKeyKeys.Add(TEXT("id"))
137 Вызывает KnownBasicTimelineKeyKeys.Add(TEXT("time"))
138 Вызывает KnownBasicTimelineKeyKeys.Add(TEXT("curve_type"))
139 Вызывает KnownBasicTimelineKeyKeys.Add(TEXT("c1"))
140 Вызывает KnownBasicTimelineKeyKeys.Add(TEXT("c2"))
141 Вызывает KnownBasicTimelineKeyKeys.Add(TEXT("spin"))
142 Вызывает KnownBasicTimelineKeyKeys.Add(TEXT("id"))
143 Вызывает KnownBasicTimelineKeyKeys.Add(TEXT("object"))
144 Вызывает KnownBasicTimelineKeyKeys.Add(TEXT("bone"))
146 Вызывает KnownTimelineBoneKeyKeys.Append(KnownSpatialInfoKeys)
148 Вызывает KnownTimelineObjectKeyKeys.Append(KnownSpatialInfoKeys)
149 Вызывает KnownTimelineObjectKeyKeys.Add(TEXT("file"))
150 Вызывает KnownTimelineObjectKeyKeys.Add(TEXT("folder"))
151 Вызывает KnownTimelineObjectKeyKeys.Add(TEXT("pivot_x"))
152 Вызывает KnownTimelineObjectKeyKeys.Add(TEXT("pivot_y"))
154 Вызывает KnownTimelineKeys.Add(TEXT("name"))
155 Вызывает KnownTimelineKeys.Add(TEXT("object_type"))
156 Вызывает KnownTimelineKeys.Add(TEXT("obj"))
157 Вызывает KnownTimelineKeys.Add(TEXT("key"))
158 Вызывает KnownTimelineKeys.Add(TEXT("meta"))
159 Вызывает KnownTimelineKeys.Add(TEXT("id"))
161 Вызывает KnownEventLineKeyKeys.Add(TEXT("time"))
162 Вызывает KnownEventLineKeyKeys.Add(TEXT("id"))
164 Вызывает KnownEventLineKeys.Add(TEXT("name"))
165 Вызывает KnownEventLineKeys.Add(TEXT("obj"))
166 Вызывает KnownEventLineKeys.Add(TEXT("key"))
167 Вызывает KnownEventLineKeys.Add(TEXT("id"))
169 Вызывает KnownAnimationKeys.Add(TEXT("name"))
170 Вызывает KnownAnimationKeys.Add(TEXT("length"))
171 Вызывает KnownAnimationKeys.Add(TEXT("interval"))
172 Вызывает KnownAnimationKeys.Add(TEXT("mainline"))
173 Вызывает KnownAnimationKeys.Add(TEXT("looping"))
174 Вызывает KnownAnimationKeys.Add(TEXT("timeline"))
176 Вызывает KnownAnimationKeys.Add(TEXT("eventline"))
177 Вызывает KnownAnimationKeys.Add(TEXT("gline"))
178 Вызывает KnownAnimationKeys.Add(TEXT("meta"))
179 Вызывает KnownAnimationKeys.Add(TEXT("id"))
181 Вызывает KnownCharacterMapKeys.Add(TEXT("name"))
182 Вызывает KnownCharacterMapKeys.Add(TEXT("map"))
183 Вызывает KnownCharacterMapKeys.Add(TEXT("id"))
185 Вызывает KnownVariableDefinitionKeys.Add(TEXT("name"))
186 Вызывает KnownVariableDefinitionKeys.Add(TEXT("default"))
187 Вызывает KnownVariableDefinitionKeys.Add(TEXT("type"))
188 Вызывает KnownVariableDefinitionKeys.Add(TEXT("id"))
190 Вызывает KnownObjInfoKeys.Add(TEXT("name"))
191 Вызывает KnownObjInfoKeys.Add(TEXT("type"))
192 Вызывает KnownObjInfoKeys.Add(TEXT("w"))
193 Вызывает KnownObjInfoKeys.Add(TEXT("h"))
194 Вызывает KnownObjInfoKeys.Add(TEXT("pivot_x"))
195 Вызывает KnownObjInfoKeys.Add(TEXT("pivot_y"))
196 Вызывает KnownObjInfoKeys.Add(TEXT("id"))
197 Вызывает KnownObjInfoKeys.Add(TEXT("frames"))
198 Вызывает KnownObjInfoKeys.Add(TEXT("var_defs"))
200 Вызывает KnownEntityKeys.Add(TEXT("name"))
201 Вызывает KnownEntityKeys.Add(TEXT("obj_info"))
202 Вызывает KnownEntityKeys.Add(TEXT("animation"))
203 Вызывает KnownEntityKeys.Add(TEXT("character_map"))
204 Вызывает KnownEntityKeys.Add(TEXT("id"))
205 Вызывает KnownEntityKeys.Add(TEXT("var_defs"))
207 Вызывает KnownSCONTagListKeys.Add(TEXT("name"))
208 Вызывает KnownSCONTagListKeys.Add(TEXT("id"))
210 Вызывает KnownSCONKeys.Add(TEXT("scon_version"))
211 Вызывает KnownSCONKeys.Add(TEXT("generator"))
212 Вызывает KnownSCONKeys.Add(TEXT("generator_version"))
213 Вызывает KnownSCONKeys.Add(TEXT("entity"))
214 Вызывает KnownSCONKeys.Add(TEXT("folder"))
215 Вызывает KnownSCONKeys.Add(TEXT("tag_list"))
```

<a id="sym-27330"></a>

## FSpriterEnumHelper::StringToObjectType

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 230 · function

```
ESpriterObjectType FSpriterEnumHelper::StringToObjectType(const FString & InString)
```

AST · строки 230–268

```
232 Если (InString == TEXT("sprite"))
234   Возвращает ESpriterObjectType::Sprite
236 Иначе
236   Если (InString == TEXT("bone"))
238     Возвращает ESpriterObjectType::Bone
240   Иначе
240     Если (InString == TEXT("box"))
242       Возвращает ESpriterObjectType::Box
244     Иначе
244       Если (InString == TEXT("point"))
246         Возвращает ESpriterObjectType::Point
248       Иначе
248         Если (InString == TEXT("sound"))
250           Возвращает ESpriterObjectType::Sound
252         Иначе
252           Если (InString == TEXT("entity"))
254             Возвращает ESpriterObjectType::Entity
256           Иначе
256             Если (InString == TEXT("variable"))
258               Возвращает ESpriterObjectType::Variable
260             Иначе
260               Если (InString == TEXT("event"))
262                 Возвращает ESpriterObjectType::Event
264               Иначе
266                 Возвращает ESpriterObjectType::INVALID
```

<a id="sym-27331"></a>

## FSpriterEnumHelper::StringToCurveType

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 270 · function

```
ESpriterCurveType FSpriterEnumHelper::StringToCurveType(const FString & InString)
```

AST · строки 270–292

```
272 Если (InString == TEXT("linear"))
274   Возвращает ESpriterCurveType::Linear
276 Иначе
276   Если (InString == TEXT("instant"))
278     Возвращает ESpriterCurveType::Instant
280   Иначе
280     Если (InString == TEXT("quadratic"))
282       Возвращает ESpriterCurveType::Quadratic
284     Иначе
284       Если (InString == TEXT("cubic"))
286         Возвращает ESpriterCurveType::Cubic
288       Иначе
290         Возвращает ESpriterCurveType::INVALID
```

<a id="sym-27332"></a>

## FSpriterEnumHelper::StringToVariableType

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 294 · function

```
ESpriterVariableType FSpriterEnumHelper::StringToVariableType(const FString & InString)
```

AST · строки 294–312

```
296 Если (InString == TEXT("float"))
298   Возвращает ESpriterVariableType::Float
300 Иначе
300   Если (InString == TEXT("int"))
302     Возвращает ESpriterVariableType::Integer
304   Иначе
304     Если (InString == TEXT("string"))
306       Возвращает ESpriterVariableType::String
308     Иначе
310       Возвращает ESpriterVariableType::INVALID
```

<a id="sym-27333"></a>

## FSpriterEnumHelper::StringToFileType

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 314 · function

```
ESpriterFileType FSpriterEnumHelper::StringToFileType(const FString & InString)
```

AST · строки 314–328

```
316 Если (InString == TEXT("sprite"))
318   Возвращает ESpriterFileType::Sprite
320 Иначе
320   Если (InString == TEXT("sound"))
322     Возвращает ESpriterFileType::Sound
324   Иначе
326     Возвращает ESpriterFileType::INVALID
```

<a id="sym-27334"></a>

## FSpriterSpatialInfo::FSpriterSpatialInfo

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 333 · function

```
FSpriterSpatialInfo::FSpriterSpatialInfo()
```

AST · строки 333–341

```
334 Инициализирует — : X(0.0f) , Y(0.0f) , AngleInDegrees(0.0f) , ScaleX(1.0f) , ScaleY(1.0f) , Color(FLinearColor::White)
340 Пустое тело функции.
```

<a id="sym-27335"></a>

## FSpriterSpatialInfo::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 343 · function

```
bool FSpriterSpatialInfo::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 343–362

```
345 Вызывает Tree->TryGetNumberField(TEXT("x"), /*out*/ X)
346 Вызывает Tree->TryGetNumberField(TEXT("y"), /*out*/ Y)
347 Вызывает Tree->TryGetNumberField(TEXT("angle"), /*out*/ AngleInDegrees)
348 Вызывает Tree->TryGetNumberField(TEXT("scale_x"), /*out*/ ScaleX)
349 Вызывает Tree->TryGetNumberField(TEXT("scale_y"), /*out*/ ScaleY)
351 Объявляет — double DR = 1.0;
352 Объявляет — double DG = 1.0;
353 Объявляет — double DB = 1.0;
354 Объявляет — double DA = 1.0;
355 Вызывает Tree->TryGetNumberField(TEXT("r"), /*out*/ DR)
356 Вызывает Tree->TryGetNumberField(TEXT("g"), /*out*/ DG)
357 Вызывает Tree->TryGetNumberField(TEXT("b"), /*out*/ DB)
358 Вызывает Tree->TryGetNumberField(TEXT("a"), /*out*/ DA)
359 Записывает в Color значение FLinearColor(DR, DG, DB, DA)
361 Возвращает true
```

<a id="sym-27336"></a>

## FSpriterSpatialInfo::ConvertToTransform

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 364 · function

```
FTransform FSpriterSpatialInfo::ConvertToTransform() const
```

AST · строки 364–372

```
366 Объявляет — FTransform Result;
367 Вызывает Result.SetTranslation((X * PaperAxisX) + (Y * PaperAxisY))
368 Вызывает Result.SetRotation(FRotator(AngleInDegrees, 0.0f, 0.0f).Quaternion())
369 Вызывает Result.SetScale3D((ScaleX * PaperAxisX) + (ScaleY * PaperAxisY) + (PaperAxisZ * 1.0f))
371 Возвращает Result
```

<a id="sym-27337"></a>

## FSpriterFile::FSpriterFile

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 377 · function

```
FSpriterFile::FSpriterFile()
```

AST · строки 377–384

```
378 Инициализирует — : PivotX(0.0f) , PivotY(1.0f) , Width(0) , Height(0) , FileType(ESpriterFileType::INVALID)
383 Пустое тело функции.
```

<a id="sym-27338"></a>

## FSpriterFile::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 386 · function

```
bool FSpriterFile::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 386–423

```
388 Объявляет — bool bSuccessfullyParsed = true;
391 Если (!Tree->TryGetStringField(TEXT("name"), /*out*/ Name))
393   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'name' field in the file object of '%s'."), *NameForErrors)
394   Записывает в Name значение TEXT("(missing file name)")
395   Записывает в bSuccessfullyParsed значение false
399 Объявляет — FString FileTypeAsString;
400 Если (Tree->TryGetStringField(TEXT("type"), /*out*/ FileTypeAsString))
402   Записывает в FileType значение FSpriterEnumHelper::StringToFileType(FileTypeAsString)
403   Если (FileType == ESpriterFileType::INVALID)
405     Вызывает SPRITER_IMPORT_ERROR(TEXT("Unknown value '%s' for 'type' in file '%s' in '%s'."), *FileTypeAsString, *Name, *NameForErrors)
406     Записывает в bSuccessfullyParsed значение false
409 Иначе
412   Записывает в FileType значение ESpriterFileType::Sprite
415 Вызывает Tree->TryGetNumberField(TEXT("pivot_x"), /*out*/ PivotX)
416 Вызывает Tree->TryGetNumberField(TEXT("pivot_y"), /*out*/ PivotY)
417 Вызывает Tree->TryGetNumberField(TEXT("width"), /*out*/ Width)
418 Вызывает Tree->TryGetNumberField(TEXT("height"), /*out*/ Height)
420 Вызывает UE_DO_SPRITER_AUDIT(KnownFileKeys, Tree, NameForErrors)
422 Возвращает bSuccessfullyParsed
```

<a id="sym-27339"></a>

## FSpriterFolder::FSpriterFolder

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 428 · function

```
FSpriterFolder::FSpriterFolder()
```

AST · строки 428–430

```
429 Пустое тело функции.
```

<a id="sym-27340"></a>

## FSpriterFolder::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 432 · function

```
bool FSpriterFolder::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 432–465

```
434 Объявляет — bool bSuccessfullyParsed = true;
437 Если (!Tree->TryGetStringField(TEXT("name"), /*out*/ Name))
439   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'name' field in the folder object of '%s'."), *NameForErrors)
440   Записывает в Name значение TEXT("(missing folder name)")
441   Записывает в bSuccessfullyParsed значение false
445 Объявляет — const TArray<TSharedPtr<FJsonValue>>* FileDescriptors;
446 Если (Tree->TryGetArrayField(TEXT("file"), /*out*/ FileDescriptors))
448   Объявляет — const FString LocalNameForErrors = FString::Printf(TEXT("%s folder '%s'"), *NameForErrors, *Name);
449   Перебор — for (TSharedPtr<FJsonValue> FileDescriptor : *FileDescriptors)
451     Объявляет — FSpriterFile& File = *new (Files) FSpriterFile();
452     Объявляет — const bool bParsedFileOK = File.ParseFromJSON(FileDescriptor->AsObject(), LocalNameForErrors, bSilent);
453     Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && bParsedFileOK
456 Иначе
458   Вызывает SPRITER_IMPORT_ERROR(TEXT("JSON exported from Spriter in file '%s' has no entities."), *NameForErrors)
459   Записывает в bSuccessfullyParsed значение false
462 Вызывает UE_DO_SPRITER_AUDIT(KnownFolderKeys, Tree, NameForErrors)
464 Возвращает bSuccessfullyParsed
```

<a id="sym-27341"></a>

## FSpriterMapInstruction::FSpriterMapInstruction

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 470 · function

```
FSpriterMapInstruction::FSpriterMapInstruction()
```

AST · строки 470–476

```
471 Инициализирует — : Folder(0) , File(0) , TargetFolder(INDEX_NONE) , TargetFile(INDEX_NONE)
475 Пустое тело функции.
```

<a id="sym-27342"></a>

## FSpriterMapInstruction::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 478 · function

```
bool FSpriterMapInstruction::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 478–502

```
480 Объявляет — bool bSuccessfullyParsed = true;
483 Если (!Tree->TryGetNumberField(TEXT("file"), /*out*/ File))
485   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'file' field in the map object of '%s'."), *NameForErrors)
486   Записывает в bSuccessfullyParsed значение false
489 Если (!Tree->TryGetNumberField(TEXT("folder"), /*out*/ Folder))
491   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'folder' field in the map object of '%s'."), *NameForErrors)
492   Записывает в bSuccessfullyParsed значение false
496 Вызывает Tree->TryGetNumberField(TEXT("target_file"), /*out*/ TargetFile)
497 Вызывает Tree->TryGetNumberField(TEXT("target_folder"), /*out*/ TargetFolder)
499 Вызывает UE_DO_SPRITER_AUDIT(KnownMapInstructionKeys, Tree, NameForErrors)
501 Возвращает bSuccessfullyParsed
```

<a id="sym-27343"></a>

## FSpriterTagLineKey::FSpriterTagLineKey

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 507 · function

```
FSpriterTagLineKey::FSpriterTagLineKey()
```

AST · строки 507–510

```
508 Инициализирует — : TimeInMS(0)
509 Пустое тело функции.
```

<a id="sym-27344"></a>

## FSpriterTagLineKey::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 512 · function

```
bool FSpriterTagLineKey::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 512–554

```
514 Объявляет — bool bSuccessfullyParsed = true;
517 Если (!Tree->TryGetNumberField(TEXT("time"), /*out*/ TimeInMS))
520   Записывает в TimeInMS значение 0
524 Объявляет — const TArray<TSharedPtr<FJsonValue>>* TagDescriptors;
525 Если (Tree->TryGetArrayField(TEXT("tag"), /*out*/ TagDescriptors))
527   Перебор — for (const TSharedPtr<FJsonValue> TagDescriptorUntyped : *TagDescriptors)
529     Объявляет — const TSharedPtr<FJsonObject> TagDescriptor = TagDescriptorUntyped->AsObject();
531     Объявляет — int32 NewTagIndex = INDEX_NONE;
532     Если (TagDescriptor->TryGetNumberField(TEXT("t"), /*out*/ NewTagIndex))
534       Вызывает Tags.Add(NewTagIndex)
536     Иначе
538       Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 't' field in the objects inside the tags array of '%s'."), *NameForErrors)
539       Записывает в bSuccessfullyParsed значение false
542     Вызывает UE_DO_SPRITER_AUDIT(KnownTagLineKeyTagKeys, TagDescriptor, NameForErrors)
545 Иначе
547   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'tag' field in the tag line key '%s'."), *NameForErrors)
548   Записывает в bSuccessfullyParsed значение false
551 Вызывает UE_DO_SPRITER_AUDIT(KnownTagLineKeyKeys, Tree, NameForErrors)
553 Возвращает bSuccessfullyParsed
```

<a id="sym-27345"></a>

## FSpriterTagLine::FSpriterTagLine

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 559 · function

```
FSpriterTagLine::FSpriterTagLine()
```

AST · строки 559–561

```
560 Пустое тело функции.
```

<a id="sym-27346"></a>

## FSpriterTagLine::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 563 · function

```
bool FSpriterTagLine::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 563–587

```
565 Объявляет — bool bSuccessfullyParsed = true;
568 Объявляет — const TArray<TSharedPtr<FJsonValue>>* KeyDescriptors;
569 Если (Tree->TryGetArrayField(TEXT("key"), /*out*/ KeyDescriptors))
571   Перебор — for (const TSharedPtr<FJsonValue> KeyDescriptor : *KeyDescriptors)
573     Объявляет — FSpriterTagLineKey& Key = *new (Keys) FSpriterTagLineKey();
574     Объявляет — const bool bParsedKeySuccessfully = Key.ParseFromJSON(KeyDescriptor->AsObject(), NameForErrors, bSilent);
575     Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && bParsedKeySuccessfully
578 Иначе
580   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'key' field in the tag line '%s'."), *NameForErrors)
581   Записывает в bSuccessfullyParsed значение false
584 Вызывает UE_DO_SPRITER_AUDIT(KnownTagLineKeys, Tree, NameForErrors)
586 Возвращает bSuccessfullyParsed
```

<a id="sym-27347"></a>

## FSpriterValLineKey::FSpriterValLineKey

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 592 · function

```
FSpriterValLineKey::FSpriterValLineKey()
```

AST · строки 592–597

```
593 Инициализирует — : TimeInMS(0) , bReadAsNumber(false) , ValueAsNumber(0.0)
596 Пустое тело функции.
```

<a id="sym-27348"></a>

## FSpriterValLineKey::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 599 · function

```
bool FSpriterValLineKey::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 599–638

```
601 Объявляет — bool bSuccessfullyParsed = true;
604 Если (!Tree->TryGetNumberField(TEXT("time"), /*out*/ TimeInMS))
607   Записывает в TimeInMS значение 0
610 Объявляет — const TSharedPtr<FJsonValue> ValField = Tree->TryGetField(TEXT("val"));
611 Если (ValField.IsValid())
613   Если (ValField->Type == EJson::String)
615     Записывает в bReadAsNumber значение false
616     Записывает в ValueAsString значение ValField->AsString()
618   Иначе
618     Если (ValField->Type == EJson::Number)
620       Записывает в bReadAsNumber значение true
621       Записывает в ValueAsNumber значение ValField->AsNumber()
623     Иначе
625       Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected the 'val' field to be a string or number in the val line key of '%s'."), *NameForErrors)
626       Записывает в bSuccessfullyParsed значение false
629 Иначе
631   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'val' field in the val line key of '%s'."), *NameForErrors)
632   Записывает в bSuccessfullyParsed значение false
635 Вызывает UE_DO_SPRITER_AUDIT(KnownValLineKeyKeys, Tree, NameForErrors)
637 Возвращает bSuccessfullyParsed
```

<a id="sym-27349"></a>

## FSpriterValLine::FSpriterValLine

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 643 · function

```
FSpriterValLine::FSpriterValLine()
```

AST · строки 643–646

```
644 Инициализирует — : DefinitionIndex(INDEX_NONE)
645 Пустое тело функции.
```

<a id="sym-27350"></a>

## FSpriterValLine::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 648 · function

```
bool FSpriterValLine::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 648–679

```
650 Объявляет — bool bSuccessfullyParsed = true;
653 Если (!Tree->TryGetNumberField(TEXT("def"), /*out*/ DefinitionIndex))
655   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'def' field in the val line of '%s'."), *NameForErrors)
656   Записывает в bSuccessfullyParsed значение false
660 Объявляет — const TArray<TSharedPtr<FJsonValue>>* KeyDescriptors;
661 Если (Tree->TryGetArrayField(TEXT("key"), /*out*/ KeyDescriptors))
663   Перебор — for (const TSharedPtr<FJsonValue> KeyDescriptor : *KeyDescriptors)
665     Объявляет — FSpriterValLineKey& Key = *new (Keys) FSpriterValLineKey();
666     Объявляет — const bool bParsedKeySuccessfully = Key.ParseFromJSON(KeyDescriptor->AsObject(), NameForErrors, bSilent);
667     Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && bParsedKeySuccessfully
670 Иначе
672   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'key' field in the val line '%s'."), *NameForErrors)
673   Записывает в bSuccessfullyParsed значение false
676 Вызывает UE_DO_SPRITER_AUDIT(KnownValLineKeys, Tree, NameForErrors)
678 Возвращает bSuccessfullyParsed
```

<a id="sym-27351"></a>

## FSpriterMeta::FSpriterMeta

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 684 · function

```
FSpriterMeta::FSpriterMeta()
```

AST · строки 684–686

```
685 Пустое тело функции.
```

<a id="sym-27352"></a>

## FSpriterMeta::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 688 · function

```
bool FSpriterMeta::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 688–719

```
690 Объявляет — bool bSuccessfullyParsed = true;
693 Объявляет — const TArray<TSharedPtr<FJsonValue>>* TagLineDescriptors;
694 Если (Tree->TryGetArrayField(TEXT("tagline"), /*out*/ TagLineDescriptors))
696   Перебор — for (const TSharedPtr<FJsonValue> TagLineDescriptor : *TagLineDescriptors)
698     Объявляет — FSpriterTagLine& TagLine = *new (TagLines) FSpriterTagLine();
699     Объявляет — const bool bParsedTagLineSuccessfully = TagLine.ParseFromJSON(TagLineDescriptor->AsObject(), NameForErrors, bSilent);
700     Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && bParsedTagLineSuccessfully
705 Объявляет — const TArray<TSharedPtr<FJsonValue>>* ValLineDescriptors;
706 Если (Tree->TryGetArrayField(TEXT("valline"), /*out*/ ValLineDescriptors))
708   Перебор — for (const TSharedPtr<FJsonValue> ValLineDescriptor : *ValLineDescriptors)
710     Объявляет — FSpriterValLine& ValLine = *new (ValLines) FSpriterValLine();
711     Объявляет — const bool bParsedValLineProperly = ValLine.ParseFromJSON(ValLineDescriptor->AsObject(), NameForErrors, bSilent);
712     Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && bParsedValLineProperly
716 Вызывает UE_DO_SPRITER_AUDIT(KnownMetaKeys, Tree, NameForErrors)
718 Возвращает bSuccessfullyParsed
```

<a id="sym-27353"></a>

## FSpriterRefCommon::FSpriterRefCommon

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 724 · function

```
FSpriterRefCommon::FSpriterRefCommon()
```

AST · строки 724–729

```
725 Инициализирует — : ParentIndex(INDEX_NONE) , TimelineIndex(INDEX_NONE) , KeyIndex(INDEX_NONE)
728 Пустое тело функции.
```

<a id="sym-27354"></a>

## FSpriterRefCommon::ParseCommonFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 731 · function

```
bool FSpriterRefCommon::ParseCommonFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 731–753

```
733 Объявляет — bool bSuccessfullyParsed = true;
735 Если (!Tree->TryGetNumberField(TEXT("key"), /*out*/ KeyIndex))
737   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'key' field in the ref object of '%s'."), *NameForErrors)
738   Записывает в bSuccessfullyParsed значение false
741 Если (!Tree->TryGetNumberField(TEXT("parent"), /*out*/ ParentIndex))
743   Записывает в ParentIndex значение INDEX_NONE
746 Если (!Tree->TryGetNumberField(TEXT("timeline"), /*out*/ TimelineIndex))
748   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'timeline' field in the ref object of '%s'."), *NameForErrors)
749   Записывает в bSuccessfullyParsed значение false
752 Возвращает bSuccessfullyParsed
```

<a id="sym-27355"></a>

## FSpriterRef::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 758 · function

```
bool FSpriterRef::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 758–765

```
760 Объявляет — const bool bSuccessfullyParsed = ParseCommonFromJSON(Tree, NameForErrors, bSilent);
762 Вызывает UE_DO_SPRITER_AUDIT(KnownRefKeys, Tree, NameForErrors)
764 Возвращает bSuccessfullyParsed
```

<a id="sym-27356"></a>

## FSpriterObjectRef::FSpriterObjectRef

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 770 · function

```
FSpriterObjectRef::FSpriterObjectRef()
```

AST · строки 770–773

```
771 Инициализирует — : ZIndex(0)
772 Пустое тело функции.
```

<a id="sym-27357"></a>

## FSpriterObjectRef::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 775 · function

```
bool FSpriterObjectRef::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 775–788

```
777 Объявляет — bool bSuccessfullyParsed = ParseCommonFromJSON(Tree, NameForErrors, bSilent);
779 Если (!Tree->TryGetNumberField(TEXT("z_index"), /*out*/ ZIndex))
781   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'z_index' field in the object ref object of '%s'."), *NameForErrors)
782   Записывает в bSuccessfullyParsed значение false
785 Вызывает UE_DO_SPRITER_AUDIT(KnownObjectRefKeys, Tree, NameForErrors)
787 Возвращает bSuccessfullyParsed
```

<a id="sym-27358"></a>

## FSpriterMainlineKey::FSpriterMainlineKey

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 793 · function

```
FSpriterMainlineKey::FSpriterMainlineKey()
```

AST · строки 793–797

```
794 Инициализирует — : TimeInMS(INDEX_NONE) , CurveType(ESpriterCurveType::INVALID)
796 Пустое тело функции.
```

<a id="sym-27359"></a>

## FSpriterMainlineKey::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 799 · function

```
bool FSpriterMainlineKey::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 799–864

```
801 Объявляет — bool bSuccessfullyParsed = true;
804 Если (!Tree->TryGetNumberField(TEXT("time"), /*out*/ TimeInMS))
807   Записывает в TimeInMS значение 0
811 Объявляет — const TArray<TSharedPtr<FJsonValue>>* BoneRefDescriptors;
812 Если (Tree->TryGetArrayField(TEXT("bone_ref"), /*out*/ BoneRefDescriptors))
814   Перебор — for (TSharedPtr<FJsonValue> BoneRefDescriptor : *BoneRefDescriptors)
816     Объявляет — FSpriterRef& BoneRef = *new (BoneRefs) FSpriterRef();
817     Объявляет — const bool bParsedBoneRefOK = BoneRef.ParseFromJSON(BoneRefDescriptor->AsObject(), NameForErrors, bSilent);
818     Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && bParsedBoneRefOK
821 Иначе
823   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'bone_ref' field in '%s'."), *NameForErrors)
824   Записывает в bSuccessfullyParsed значение false
828 Объявляет — FString CurveTypeAsString;
829 Если (Tree->TryGetStringField(TEXT("curve_type"), /*out*/ CurveTypeAsString))
831   Записывает в CurveType значение FSpriterEnumHelper::StringToCurveType(CurveTypeAsString)
832   Если (CurveType == ESpriterCurveType::INVALID)
834     Вызывает SPRITER_IMPORT_ERROR(TEXT("Unknown value '%s' for 'curve_type' in '%s'."), *CurveTypeAsString, *NameForErrors)
835     Записывает в bSuccessfullyParsed значение false
838 Иначе
841   Записывает в CurveType значение ESpriterCurveType::Linear
845 Объявляет — const TArray<TSharedPtr<FJsonValue>>* ObjectRefDescriptors;
846 Если (Tree->TryGetArrayField(TEXT("object_ref"), /*out*/ ObjectRefDescriptors))
848   Перебор — for (TSharedPtr<FJsonValue> ObjectRefDescriptor : *ObjectRefDescriptors)
850     Объявляет — FSpriterObjectRef& ObjectRef = *new (ObjectRefs) FSpriterObjectRef();
851     Объявляет — const bool bParsedObjectRefOK = ObjectRef.ParseFromJSON(ObjectRefDescriptor->AsObject(), NameForErrors, bSilent);
852     Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && bParsedObjectRefOK
855 Иначе
857   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'object_ref' field in '%s'."), *NameForErrors)
858   Записывает в bSuccessfullyParsed значение false
861 Вызывает UE_DO_SPRITER_AUDIT(KnownMainlineKeyKeys, Tree, NameForErrors)
863 Возвращает bSuccessfullyParsed
```

<a id="sym-27360"></a>

## FSpriterTimelineKey::FSpriterTimelineKey

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 869 · function

```
FSpriterTimelineKey::FSpriterTimelineKey()
```

AST · строки 869–876

```
870 Инициализирует — : TimeInMS(INDEX_NONE) , CurveType(ESpriterCurveType::INVALID) , C1(0.0) , C2(0.0) , Spin(1)
875 Пустое тело функции.
```

<a id="sym-27361"></a>

## FSpriterTimelineKey::ParseBasicsFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 878 · function

```
bool FSpriterTimelineKey::ParseBasicsFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 878–932

```
880 Объявляет — bool bSuccessfullyParsed = true;
883 Если (!Tree->TryGetNumberField(TEXT("time"), /*out*/ TimeInMS))
886   Записывает в TimeInMS значение 0
890 Объявляет — FString CurveTypeAsString;
891 Если (Tree->TryGetStringField(TEXT("curve_type"), /*out*/ CurveTypeAsString))
893   Записывает в CurveType значение FSpriterEnumHelper::StringToCurveType(CurveTypeAsString)
894   Если (CurveType == ESpriterCurveType::INVALID)
896     Вызывает SPRITER_IMPORT_ERROR(TEXT("Unknown value '%s' for 'curve_type' in '%s'."), *CurveTypeAsString, *NameForErrors)
897     Записывает в bSuccessfullyParsed значение false
900 Иначе
903   Записывает в CurveType значение ESpriterCurveType::Linear
907 Вызывает Tree->TryGetNumberField(TEXT("c1"), /*out*/ C1)
908 Если ((C1 < 0.0) || (C1 > 1.0))
910   Вызывает SPRITER_IMPORT_ERROR(TEXT("Unexpected value '%f' for 'c1' in '%s' (expected 0..1)."), C1, *NameForErrors)
911   Записывает в bSuccessfullyParsed значение false
914 Вызывает Tree->TryGetNumberField(TEXT("c2"), /*out*/ C2)
915 Если ((C2 < 0.0) || (C2 > 1.0))
917   Вызывает SPRITER_IMPORT_ERROR(TEXT("Unexpected value '%f' for 'c2' in '%s' (expected 0..1)."), C2, *NameForErrors)
918   Записывает в bSuccessfullyParsed значение false
922 Вызывает Tree->TryGetNumberField(TEXT("spin"), /*out*/ Spin)
923 Если ((Spin != 1) && (Spin != -1) & (Spin != 0))
925   Вызывает SPRITER_IMPORT_ERROR(TEXT("Unknown value '%d' for 'spin' in '%s' (expected -1, 0, or 1)."), Spin, *NameForErrors)
926   Записывает в bSuccessfullyParsed значение false
929 Вызывает UE_DO_SPRITER_AUDIT(KnownBasicTimelineKeyKeys, Tree, NameForErrors)
931 Возвращает bSuccessfullyParsed
```

<a id="sym-27362"></a>

## FSpriterFatTimelineKey::FSpriterFatTimelineKey

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 937 · function

```
FSpriterFatTimelineKey::FSpriterFatTimelineKey()
```

AST · строки 937–944

```
938 Инициализирует — : Folder(INDEX_NONE) , File(INDEX_NONE) , bUseDefaultPivot(true) , PivotX(0.0f) , PivotY(1.0f)
943 Пустое тело функции.
```

<a id="sym-27363"></a>

## FSpriterFatTimelineKey::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 946 · function

```
bool FSpriterFatTimelineKey::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent,const ESpriterObjectType ObjectType)
```

AST · строки 946–983

```
949 Объявляет — bool bSuccessfullyParsed = ParseBasicsFromJSON(Tree, NameForErrors, bSilent);
951 Если (ObjectType == ESpriterObjectType::Bone)
954   Объявляет — const TSharedPtr<FJsonObject>* BoneDescriptor;
955   Если (Tree->TryGetObjectField(TEXT("bone"), /*out*/ BoneDescriptor))
957     Объявляет — const bool bParsedBoneOK = ParseBoneFromJSON(*BoneDescriptor, NameForErrors, bSilent);
958     Записывает в bSuccessfullyParsed значение bSuccessfullyParsed & bParsedBoneOK
960   Иначе
962     Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'bone' field in '%s'."), *NameForErrors)
963     Записывает в bSuccessfullyParsed значение false
966 Иначе
969   Объявляет — const TSharedPtr<FJsonObject>* ObjectDescriptor;
970   Если (Tree->TryGetObjectField(TEXT("object"), /*out*/ ObjectDescriptor))
972     Объявляет — const bool bParsedObjectOK = ParseObjectFromJSON(*ObjectDescriptor, NameForErrors, bSilent, ObjectType);
973     Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && bParsedObjectOK
975   Иначе
977     Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'object' field in '%s'."), *NameForErrors)
978     Записывает в bSuccessfullyParsed значение false
982 Возвращает bSuccessfullyParsed
```

<a id="sym-27364"></a>

## FSpriterFatTimelineKey::ParseBoneFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 985 · function

```
bool FSpriterFatTimelineKey::ParseBoneFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 985–992

```
987 Объявляет — const bool bSuccessfullyParsed = Info.ParseFromJSON(Tree, NameForErrors, bSilent);
989 Вызывает UE_DO_SPRITER_AUDIT(KnownTimelineBoneKeyKeys, Tree, NameForErrors)
991 Возвращает bSuccessfullyParsed
```

<a id="sym-27365"></a>

## FSpriterFatTimelineKey::ParseObjectFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 994 · function

```
bool FSpriterFatTimelineKey::ParseObjectFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent,const ESpriterObjectType ObjectType)
```

AST · строки 994–1008

```
996 Объявляет — const bool bSuccessfullyParsed = Info.ParseFromJSON(Tree, NameForErrors, bSilent);
998 Вызывает Tree->TryGetNumberField(TEXT("file"), /*out*/ File)
999 Вызывает Tree->TryGetNumberField(TEXT("folder"), /*out*/ Folder)
1001 Объявляет — const bool bHasPivotX = Tree->TryGetNumberField(TEXT("pivot_x"), /*out*/ PivotX);
1002 Объявляет — const bool bHasPivotY = Tree->TryGetNumberField(TEXT("pivot_y"), /*out*/ PivotY);
1003 Записывает в bUseDefaultPivot значение !bHasPivotX && !bHasPivotY
1005 Вызывает UE_DO_SPRITER_AUDIT(KnownTimelineObjectKeyKeys, Tree, NameForErrors)
1007 Возвращает bSuccessfullyParsed
```

<a id="sym-27366"></a>

## FSpriterTimeline::FSpriterTimeline

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 1013 · function

```
FSpriterTimeline::FSpriterTimeline()
```

AST · строки 1013–1017

```
1014 Инициализирует — : ObjectIndex(INDEX_NONE) , ObjectType(ESpriterObjectType::INVALID)
1016 Пустое тело функции.
```

<a id="sym-27367"></a>

## FSpriterTimeline::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 1019 · function

```
bool FSpriterTimeline::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 1019–1083

```
1021 Объявляет — bool bSuccessfullyParsed = true;
1024 Если (!Tree->TryGetStringField(TEXT("name"), /*out*/ Name))
1026   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'name' field in the timeline object of '%s'."), *NameForErrors)
1027   Записывает в Name значение TEXT("(missing timeline name)")
1028   Записывает в bSuccessfullyParsed значение false
1030 Объявляет — const FString LocalNameForErrors = FString::Printf(TEXT("%s timeline '%s'"), *NameForErrors, *Name);
1033 Объявляет — FString ObjectTypeAsString;
1034 Если (Tree->TryGetStringField(TEXT("object_type"), /*out*/ ObjectTypeAsString))
1036   Записывает в ObjectType значение FSpriterEnumHelper::StringToObjectType(ObjectTypeAsString)
1037   Если (ObjectType == ESpriterObjectType::INVALID)
1039     Вызывает SPRITER_IMPORT_ERROR(TEXT("Unknown value '%s' for 'object_type' in '%s'."), *ObjectTypeAsString, *LocalNameForErrors)
1040     Записывает в bSuccessfullyParsed значение false
1043 Иначе
1046   Записывает в ObjectType значение ESpriterObjectType::Sprite
1050 Если (!Tree->TryGetNumberField(TEXT("obj"), /*out*/ ObjectIndex))
1052   Записывает в ObjectIndex значение INDEX_NONE
1056 Объявляет — const TArray<TSharedPtr<FJsonValue>>* TimelineKeyDescriptors;
1057 Если (Tree->TryGetArrayField(TEXT("key"), /*out*/ TimelineKeyDescriptors))
1059   Перебор — for (TSharedPtr<FJsonValue> TimelineKeyDescriptor : *TimelineKeyDescriptors)
1061     Объявляет — FSpriterFatTimelineKey& Key = *new (Keys) FSpriterFatTimelineKey();
1062     Объявляет — const bool bParsedKeyOK = Key.ParseFromJSON(TimelineKeyDescriptor->AsObject(), LocalNameForErrors, bSilent, ObjectType);
1063     Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && bParsedKeyOK
1066 Иначе
1068   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'key' field in '%s'."), *LocalNameForErrors)
1069   Записывает в bSuccessfullyParsed значение false
1073 Объявляет — const TSharedPtr<FJsonObject>* MetaDescriptor;
1074 Если (Tree->TryGetObjectField(TEXT("meta"), /*out*/ MetaDescriptor))
1076   Объявляет — const bool bParsedMetadataOK = Metadata.ParseFromJSON(*MetaDescriptor, NameForErrors, bSilent);
1077   Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && bParsedMetadataOK
1080 Вызывает UE_DO_SPRITER_AUDIT(KnownTimelineKeys, Tree, LocalNameForErrors)
1082 Возвращает bSuccessfullyParsed
```

<a id="sym-27368"></a>

## FSpriterEventLineKey::FSpriterEventLineKey

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 1088 · function

```
FSpriterEventLineKey::FSpriterEventLineKey()
```

AST · строки 1088–1091

```
1089 Инициализирует — : TimeInMS(0)
1090 Пустое тело функции.
```

<a id="sym-27369"></a>

## FSpriterEventLineKey::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 1093 · function

```
bool FSpriterEventLineKey::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 1093–1107

```
1095 Объявляет — bool bParsedSuccessfully = true;
1098 Если (!Tree->TryGetNumberField(TEXT("time"), /*out*/ TimeInMS))
1101   Записывает в TimeInMS значение 0
1104 Вызывает UE_DO_SPRITER_AUDIT(KnownEventLineKeyKeys, Tree, NameForErrors)
1106 Возвращает bParsedSuccessfully
```

<a id="sym-27370"></a>

## FSpriterEventLine::FSpriterEventLine

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 1112 · function

```
FSpriterEventLine::FSpriterEventLine()
```

AST · строки 1112–1115

```
1113 Инициализирует — : ObjectIndex(INDEX_NONE)
1114 Пустое тело функции.
```

<a id="sym-27371"></a>

## FSpriterEventLine::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 1117 · function

```
bool FSpriterEventLine::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 1117–1155

```
1119 Объявляет — bool bSuccessfullyParsed = true;
1122 Если (!Tree->TryGetStringField(TEXT("name"), /*out*/ Name))
1124   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'name' field in the event line of '%s'."), *NameForErrors)
1125   Записывает в Name значение TEXT("(missing event line name)")
1126   Записывает в bSuccessfullyParsed значение false
1128 Объявляет — const FString LocalNameForErrors = FString::Printf(TEXT("%s event line '%s'"), *NameForErrors, *Name);
1131 Если (!Tree->TryGetNumberField(TEXT("obj"), /*out*/ ObjectIndex))
1133   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'obj' field in '%s'."), *LocalNameForErrors)
1134   Записывает в bSuccessfullyParsed значение false
1138 Объявляет — const TArray<TSharedPtr<FJsonValue>>* KeyDescriptors;
1139 Если (Tree->TryGetArrayField(TEXT("key"), /*out*/ KeyDescriptors))
1141   Перебор — for (const TSharedPtr<FJsonValue> KeyDescriptor : *KeyDescriptors)
1143     Объявляет — FSpriterEventLineKey& Key = *new (Keys) FSpriterEventLineKey();
1144     Объявляет — const bool bParsedKeySuccessfully = Key.ParseFromJSON(KeyDescriptor->AsObject(), LocalNameForErrors, bSilent);
1145     Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && bParsedKeySuccessfully
1148 Иначе
1150   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'key' field in '%s'."), *LocalNameForErrors)
1151   Записывает в bSuccessfullyParsed значение false
1154 Возвращает bSuccessfullyParsed
```

<a id="sym-27372"></a>

## FSpriterAnimation::FSpriterAnimation

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 1160 · function

```
FSpriterAnimation::FSpriterAnimation()
```

AST · строки 1160–1165

```
1161 Инициализирует — : LengthInMS(INDEX_NONE) , IntervalInMS(INDEX_NONE) , bIsLooping(true)
1164 Пустое тело функции.
```

<a id="sym-27373"></a>

## FSpriterAnimation::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 1167 · function

```
bool FSpriterAnimation::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 1167–1268

```
1169 Объявляет — bool bSuccessfullyParsed = true;
1172 Если (!Tree->TryGetStringField(TEXT("name"), /*out*/ Name))
1174   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'name' field in the animation object of '%s'."), *NameForErrors)
1175   Записывает в Name значение TEXT("(missing animation name)")
1176   Записывает в bSuccessfullyParsed значение false
1178 Объявляет — const FString LocalNameForErrors = FString::Printf(TEXT("%s animation '%s'"), *NameForErrors, *Name);
1181 Если (!Tree->TryGetNumberField(TEXT("length"), /*out*/ LengthInMS))
1183   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'length' field in the animation object of '%s'."), *NameForErrors)
1184   Записывает в bSuccessfullyParsed значение false
1188 Вызывает Tree->TryGetNumberField(TEXT("interval"), /*out*/ IntervalInMS)
1191 Объявляет — const TSharedPtr<FJsonObject>* MainlineDescriptor;
1192 Если (Tree->TryGetObjectField(TEXT("mainline"), /*out*/ MainlineDescriptor))
1195   Объявляет — const TArray<TSharedPtr<FJsonValue>>* KeyDescriptors;
1196   Если ((*MainlineDescriptor)->TryGetArrayField(TEXT("key"), /*out*/ KeyDescriptors))
1198     Перебор — for (TSharedPtr<FJsonValue> KeyDescriptor : *KeyDescriptors)
1200       Объявляет — FSpriterMainlineKey& Key = *new (MainlineKeys) FSpriterMainlineKey();
1201       Объявляет — const bool bParsedKeyOK = Key.ParseFromJSON(KeyDescriptor->AsObject(), LocalNameForErrors, bSilent);
1202       Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && bParsedKeyOK
1205   Иначе
1207     Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'key' field in the 'mainline' object in '%s'."), *LocalNameForErrors)
1208     Записывает в bSuccessfullyParsed значение false
1213 Иначе
1215   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'mainline' field in '%s'."), *LocalNameForErrors)
1216   Записывает в bSuccessfullyParsed значение false
1220 Если (!Tree->TryGetBoolField(TEXT("looping"), /*out*/ bIsLooping))
1223   Записывает в bIsLooping значение true
1227 Объявляет — const TArray<TSharedPtr<FJsonValue>>* TimelineDescriptors;
1228 Если (Tree->TryGetArrayField(TEXT("timeline"), /*out*/ TimelineDescriptors))
1230   Перебор — for (TSharedPtr<FJsonValue> TimelineDescriptor : *TimelineDescriptors)
1232     Объявляет — FSpriterTimeline& Timeline = *new (Timelines) FSpriterTimeline();
1233     Объявляет — const bool bParsedTimelineSuccessfully = Timeline.ParseFromJSON(TimelineDescriptor->AsObject(), LocalNameForErrors, bSilent);
1234     Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && bParsedTimelineSuccessfully
1237 Иначе
1239   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'timeline' field in '%s'."), *LocalNameForErrors)
1240   Записывает в bSuccessfullyParsed значение false
1244 Объявляет — const TArray<TSharedPtr<FJsonValue>>* EventLineDescriptors;
1245 Если (Tree->TryGetArrayField(TEXT("eventline"), /*out*/ EventLineDescriptors))
1247   Перебор — for (const TSharedPtr<FJsonValue> EventLineDescriptor : *EventLineDescriptors)
1249     Объявляет — FSpriterEventLine& EventLine = *new (EventLines) FSpriterEventLine();
1250     Объявляет — const bool bParsedEventLineOK = EventLine.ParseFromJSON(EventLineDescriptor->AsObject(), LocalNameForErrors, bSilent);
1251     Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && bParsedEventLineOK
1256 Объявляет — const TSharedPtr<FJsonObject>* MetaDescriptor;
1257 Если (Tree->TryGetObjectField(TEXT("meta"), /*out*/ MetaDescriptor))
1259   Объявляет — const bool bParsedMetadataOK = Metadata.ParseFromJSON(*MetaDescriptor, NameForErrors, bSilent);
1260   Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && bParsedMetadataOK
1265 Вызывает UE_DO_SPRITER_AUDIT(KnownAnimationKeys, Tree, LocalNameForErrors)
1267 Возвращает bSuccessfullyParsed
```

<a id="sym-27374"></a>

## FSpriterCharacterMap::FSpriterCharacterMap

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 1273 · function

```
FSpriterCharacterMap::FSpriterCharacterMap()
```

AST · строки 1273–1275

```
1274 Пустое тело функции.
```

<a id="sym-27375"></a>

## FSpriterCharacterMap::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 1277 · function

```
bool FSpriterCharacterMap::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 1277–1310

```
1279 Объявляет — bool bSuccessfullyParsed = true;
1282 Если (!Tree->TryGetStringField(TEXT("name"), /*out*/ Name))
1284   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'name' field in the character_map object of '%s'."), *NameForErrors)
1285   Записывает в Name значение TEXT("(missing character_map name)")
1286   Записывает в bSuccessfullyParsed значение false
1288 Объявляет — const FString LocalNameForErrors = FString::Printf(TEXT("%s character map '%s'"), *NameForErrors, *Name);
1291 Объявляет — const TArray<TSharedPtr<FJsonValue>>* MapDescriptors;
1292 Если (Tree->TryGetArrayField(TEXT("map"), /*out*/ MapDescriptors))
1294   Перебор — for (TSharedPtr<FJsonValue> MapDescriptor : *MapDescriptors)
1296     Объявляет — FSpriterMapInstruction& Map = *new (Maps) FSpriterMapInstruction();
1297     Объявляет — const bool bParsedMapInstructionSuccessfully = Map.ParseFromJSON(MapDescriptor->AsObject(), LocalNameForErrors, bSilent);
1298     Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && bParsedMapInstructionSuccessfully
1301 Иначе
1303   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'map' field in '%s'."), *LocalNameForErrors)
1304   Записывает в bSuccessfullyParsed значение false
1307 Вызывает UE_DO_SPRITER_AUDIT(KnownCharacterMapKeys, Tree, LocalNameForErrors)
1309 Возвращает bSuccessfullyParsed
```

<a id="sym-27376"></a>

## FSpriterVariableDefinition::FSpriterVariableDefinition

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 1315 · function

```
FSpriterVariableDefinition::FSpriterVariableDefinition()
```

AST · строки 1315–1319

```
1316 Инициализирует — : VariableType(ESpriterVariableType::INVALID) , DefaultValueNumber(0.0)
1318 Пустое тело функции.
```

<a id="sym-27377"></a>

## FSpriterVariableDefinition::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 1321 · function

```
bool FSpriterVariableDefinition::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 1321–1372

```
1323 Объявляет — bool bSuccessfullyParsed = true;
1326 Если (!Tree->TryGetStringField(TEXT("name"), /*out*/ Name))
1328   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'name' field in the variable defintion of '%s'."), *NameForErrors)
1329   Записывает в Name значение TEXT("(missing variable name)")
1330   Записывает в bSuccessfullyParsed значение false
1332 Объявляет — const FString LocalNameForErrors = FString::Printf(TEXT("%s variable '%s'"), *NameForErrors, *Name);
1335 Объявляет — FString VariableTypeAsString;
1336 Если (Tree->TryGetStringField(TEXT("type"), /*out*/ VariableTypeAsString))
1338   Записывает в VariableType значение FSpriterEnumHelper::StringToVariableType(VariableTypeAsString)
1340 Если (VariableType == ESpriterVariableType::INVALID)
1342   Вызывает SPRITER_IMPORT_ERROR(TEXT("Unknown value '%s' for 'type' in '%s'."), *VariableTypeAsString, *LocalNameForErrors)
1343   Записывает в bSuccessfullyParsed значение false
1347 Если ((VariableType == ESpriterVariableType::Float) || (VariableType == ESpriterVariableType::Integer))
1349   Если (!Tree->TryGetNumberField(TEXT("default"), /*out*/ DefaultValueNumber))
1351     Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a number field named 'default' in '%s'."), *LocalNameForErrors)
1352     Записывает в bSuccessfullyParsed значение false
1355 Иначе
1355   Если (VariableType == ESpriterVariableType::String)
1357     Если (!Tree->TryGetStringField(TEXT("default"), /*out*/ DefaultValueString))
1359       Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a string field named 'default' in '%s'."), *LocalNameForErrors)
1360       Записывает в bSuccessfullyParsed значение false
1363   Иначе
1363     Если (VariableType != ESpriterVariableType::INVALID)
1365       Вызывает SPRITER_IMPORT_ERROR(TEXT("No handling for 'default' in '%s' for an unknown variable type (update this when a new type is added)."), *LocalNameForErrors)
1366       Записывает в bSuccessfullyParsed значение false
1369 Вызывает UE_DO_SPRITER_AUDIT(KnownVariableDefinitionKeys, Tree, LocalNameForErrors)
1371 Возвращает bSuccessfullyParsed
```

<a id="sym-27378"></a>

## FSpriterObjectInfo::FSpriterObjectInfo

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 1377 · function

```
FSpriterObjectInfo::FSpriterObjectInfo()
```

AST · строки 1377–1384

```
1378 Инициализирует — : Width(0.0) , Height(0.0) , PivotX(0.0) , PivotY(0.0) , ObjectType(ESpriterObjectType::INVALID)
1383 Пустое тело функции.
```

<a id="sym-27379"></a>

## FSpriterObjectInfo::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 1386 · function

```
bool FSpriterObjectInfo::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 1386–1438

```
1388 Объявляет — bool bSuccessfullyParsed = true;
1391 Объявляет — FString ObjectNameAsString;
1392 Если (!Tree->TryGetStringField(TEXT("name"), /*out*/ ObjectNameAsString))
1394   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'name' field in the object of '%s'."), *NameForErrors)
1395   Записывает в ObjectNameAsString значение TEXT("(missing object name)")
1396   Записывает в bSuccessfullyParsed значение false
1398 Записывает в ObjectName значение *ObjectNameAsString
1399 Объявляет — const FString LocalNameForErrors = FString::Printf(TEXT("%s object '%s'"), *NameForErrors, *ObjectNameAsString);
1402 Объявляет — FString ObjectTypeAsString;
1403 Если (Tree->TryGetStringField(TEXT("type"), /*out*/ ObjectTypeAsString))
1405   Записывает в ObjectType значение FSpriterEnumHelper::StringToObjectType(ObjectTypeAsString)
1407 Если (ObjectType == ESpriterObjectType::INVALID)
1409   Вызывает SPRITER_IMPORT_ERROR(TEXT("Unknown value '%s' for 'type' in '%s'."), *ObjectTypeAsString, *LocalNameForErrors)
1410   Записывает в bSuccessfullyParsed значение false
1414 Вызывает Tree->TryGetNumberField(TEXT("w"), /*out*/ Width)
1415 Вызывает Tree->TryGetNumberField(TEXT("h"), /*out*/ Height)
1418 Вызывает Tree->TryGetNumberField(TEXT("pivot_x"), /*out*/ PivotX)
1419 Вызывает Tree->TryGetNumberField(TEXT("pivot_y"), /*out*/ PivotY)
1424 Объявляет — const TArray<TSharedPtr<FJsonValue>>* VariableDefinitionDescriptors;
1425 Если (Tree->TryGetArrayField(TEXT("var_defs"), /*out*/ VariableDefinitionDescriptors))
1427   Перебор — for (TSharedPtr<FJsonValue> VariableDefinitionDescriptor : *VariableDefinitionDescriptors)
1429     Объявляет — FSpriterVariableDefinition& VariableDef = *new (VariableDefinitions)FSpriterVariableDefinition();
1430     Объявляет — const bool bParsedVariableDefOK = VariableDef.ParseFromJSON(VariableDefinitionDescriptor->AsObject(), LocalNameForErrors, bSilent);
1431     Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && bParsedVariableDefOK
1435 Вызывает UE_DO_SPRITER_AUDIT(KnownObjInfoKeys, Tree, LocalNameForErrors)
1437 Возвращает bSuccessfullyParsed
```

<a id="sym-27380"></a>

## FSpriterEntity::FSpriterEntity

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 1443 · function

```
FSpriterEntity::FSpriterEntity()
```

AST · строки 1443–1445

```
1444 Пустое тело функции.
```

<a id="sym-27381"></a>

## FSpriterEntity::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 1447 · function

```
bool FSpriterEntity::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

AST · строки 1447–1526

```
1449 Объявляет — bool bSuccessfullyParsed = true;
1452 Если (!Tree->TryGetStringField(TEXT("name"), /*out*/ Name))
1454   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'name' field in the entity object of '%s'."), *NameForErrors)
1455   Записывает в Name значение TEXT("(missing entity name)")
1456   Записывает в bSuccessfullyParsed значение false
1458 Объявляет — const FString LocalNameForErrors = FString::Printf(TEXT("%s entity '%s'"), *NameForErrors, *Name);
1461 Объявляет — const TArray<TSharedPtr<FJsonValue>>* ObjectDescriptors;
1462 Если (Tree->TryGetArrayField(TEXT("obj_info"), /*out*/ ObjectDescriptors))
1464   Перебор — for (TSharedPtr<FJsonValue> ObjectDescriptor : *ObjectDescriptors)
1466     Объявляет — FSpriterObjectInfo& ObjectInfo = *new (Objects) FSpriterObjectInfo();
1467     Объявляет — const bool bParsedObjectInfoOK = ObjectInfo.ParseFromJSON(ObjectDescriptor->AsObject(), LocalNameForErrors, bSilent);
1468     Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && bParsedObjectInfoOK
1471 Иначе
1473   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'obj_info' field in '%s'."), *LocalNameForErrors)
1474   Записывает в bSuccessfullyParsed значение false
1478 Объявляет — const TArray<TSharedPtr<FJsonValue>>* VariableDefinitionDescriptors;
1479 Если (Tree->TryGetArrayField(TEXT("var_defs"), /*out*/ VariableDefinitionDescriptors))
1481   Перебор — for (TSharedPtr<FJsonValue> VariableDefinitionDescriptor : *VariableDefinitionDescriptors)
1483     Объявляет — FSpriterVariableDefinition& VariableDef = *new (VariableDefinitions) FSpriterVariableDefinition();
1484     Объявляет — const bool bParsedVariableDefOK = VariableDef.ParseFromJSON(VariableDefinitionDescriptor->AsObject(), LocalNameForErrors, bSilent);
1485     Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && bParsedVariableDefOK
1490 Объявляет — const TArray<TSharedPtr<FJsonValue>>* AnimationDescriptors;
1491 Если (Tree->TryGetArrayField(TEXT("animation"), /*out*/ AnimationDescriptors))
1493   Перебор — for (TSharedPtr<FJsonValue> AnimationDescriptor : *AnimationDescriptors)
1495     Объявляет — FSpriterAnimation& Animation = *new (Animations) FSpriterAnimation();
1496     Объявляет — const bool bParsedAnimationOK = Animation.ParseFromJSON(AnimationDescriptor->AsObject(), LocalNameForErrors, bSilent);
1497     Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && bParsedAnimationOK
1500 Иначе
1502   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'animation' field in '%s'."), *LocalNameForErrors)
1503   Записывает в bSuccessfullyParsed значение false
1507 Объявляет — const TArray<TSharedPtr<FJsonValue>>* CharacterMapDescriptors;
1508 Если (Tree->TryGetArrayField(TEXT("character_map"), /*out*/ CharacterMapDescriptors))
1510   Перебор — for (TSharedPtr<FJsonValue> CharacterMapDescriptor : *CharacterMapDescriptors)
1512     Объявляет — FSpriterCharacterMap& CharacterMap = *new (CharacterMaps) FSpriterCharacterMap();
1513     Объявляет — const bool bParsedCharacterMapSuccessfully = CharacterMap.ParseFromJSON(CharacterMapDescriptor->AsObject(), LocalNameForErrors, bSilent);
1514     Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && bParsedCharacterMapSuccessfully
1517 Иначе
1519   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'character_map' field in '%s'."), *LocalNameForErrors)
1520   Записывает в bSuccessfullyParsed значение false
1523 Вызывает UE_DO_SPRITER_AUDIT(KnownEntityKeys, Tree, LocalNameForErrors)
1525 Возвращает bSuccessfullyParsed
```

<a id="sym-27382"></a>

## FSpriterSCON::FSpriterSCON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 1531 · function

```
FSpriterSCON::FSpriterSCON()
```

AST · строки 1531–1534

```
1532 Инициализирует — : bSuccessfullyParsed(false)
1533 Пустое тело функции.
```

<a id="sym-27383"></a>

## FSpriterSCON::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 1536 · function

```
void FSpriterSCON::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent,bool bPreparseOnly)
```

AST · строки 1536–1647

```
1538 Записывает в bSuccessfullyParsed значение true
1541 Если (!Tree->TryGetStringField(TEXT("scon_version"), /*out*/ SconVersion))
1543   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'scon_version' field in the top level object of '%s'."), *NameForErrors)
1544   Записывает в bSuccessfullyParsed значение false
1548 Если (!Tree->TryGetStringField(TEXT("generator"), /*out*/ Generator))
1551   Записывает в Generator значение FString()
1552   Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'generator' field in the top level object of '%s'."), *NameForErrors)
1553   Записывает в bSuccessfullyParsed значение false
1556 Если (!Tree->TryGetStringField(TEXT("generator_version"), /*out*/ GeneratorVersion))
1558   Записывает в GeneratorVersion значение TEXT("(missing generator_version)")
1562 Объявляет — const FString ExpectedSCONVersion(TEXT("1.0"));
1563 Если (SconVersion != ExpectedSCONVersion)
1566   Вызывает SPRITER_IMPORT_WARNING(TEXT("Unknown 'scon_version' '%s' (expected '%s') SCON file '%s'.  Parsing will continue but the format may not be fully supported"), *SconVersion, *ExpectedSCONVersion, *NameForErrors)
1570 Объявляет — const FString BrashMonkeySpriterGenerator(TEXT("BrashMonkey Spriter"));
1571 Если (Generator.StartsWith(BrashMonkeySpriterGenerator))
1574   Если (!bSilent)
1576     Вызывает UE_LOGF(LogSpriterImporter, Log, "Parsing Spriter character SCON v%ls exported from '%ls' '%ls'", *SconVersion, *Generator, *GeneratorVersion)
1579 Иначе
1579   Если (!Generator.IsEmpty())
1582     Вызывает SPRITER_IMPORT_WARNING(TEXT("Unexpected 'generator' named '%s' '%s' while parsing SCON v%s file '%s'.  Parsing will continue but the format may not be fully supported"), *Generator, *GeneratorVersion, *SconVersion, *NameForErrors)
1586 Если (!bPreparseOnly)
1589   Объявляет — const TArray<TSharedPtr<FJsonValue>>* EntityDescriptors;
1590   Если (Tree->TryGetArrayField(TEXT("entity"), /*out*/ EntityDescriptors))
1592     Перебор — for (TSharedPtr<FJsonValue> EntityDescriptor : *EntityDescriptors)
1594       Объявляет — FSpriterEntity& Entity = *new (Entities) FSpriterEntity();
1595       Объявляет — const bool bParsedEntityOK = Entity.ParseFromJSON(EntityDescriptor->AsObject(), NameForErrors, bSilent);
1596       Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && bParsedEntityOK
1599   Иначе
1601     Вызывает SPRITER_IMPORT_ERROR(TEXT("JSON exported from Spriter in file '%s' has no entities."), *NameForErrors)
1602     Записывает в bSuccessfullyParsed значение false
1606   Объявляет — const TArray<TSharedPtr<FJsonValue>>* FolderDescriptors;
1607   Если (Tree->TryGetArrayField(TEXT("folder"), /*out*/ FolderDescriptors))
1609     Перебор — for (TSharedPtr<FJsonValue> FolderDescriptor : *FolderDescriptors)
1611       Объявляет — FSpriterFolder& Folder = *new (Folders) FSpriterFolder();
1612       Объявляет — const bool bParsedFolderOK = Folder.ParseFromJSON(FolderDescriptor->AsObject(), NameForErrors, bSilent);
1613       Записывает в bSuccessfullyParsed значение bSuccessfullyParsed && bParsedFolderOK
1616   Иначе
1618     Вызывает SPRITER_IMPORT_ERROR(TEXT("JSON exported from Spriter in file '%s' has no folders."), *NameForErrors)
1619     Записывает в bSuccessfullyParsed значение false
1623   Объявляет — const TArray<TSharedPtr<FJsonValue>>* TagListDescriptors;
1624   Если (Tree->TryGetArrayField(TEXT("tag_list"), /*out*/ TagListDescriptors))
1626     Перебор — for (const TSharedPtr<FJsonValue> TagListDescriptorUntyped : *TagListDescriptors)
1628       Объявляет — const TSharedPtr<FJsonObject> TagListDescriptor = TagListDescriptorUntyped->AsObject();
1630       Объявляет — FString NewTag;
1631       Если (TagListDescriptor->TryGetStringField(TEXT("name"), /*out*/ NewTag))
1633         Вызывает Tags.Add(NewTag)
1635       Иначе
1637         Вызывает SPRITER_IMPORT_ERROR(TEXT("Expected a 'name' field in the tag object in file '%s'."), *NameForErrors)
1638         Записывает в bSuccessfullyParsed значение false
1641       Вызывает UE_DO_SPRITER_AUDIT(KnownSCONTagListKeys, TagListDescriptor, NameForErrors)
1646 Вызывает UE_DO_SPRITER_AUDIT(KnownSCONKeys, Tree, NameForErrors)
```

<a id="sym-27384"></a>

## FSpriterSCON::IsValid

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.cpp, строка 1649 · function

```
bool FSpriterSCON::IsValid() const
```

AST · строки 1649–1652

```
1651 Возвращает bSuccessfullyParsed
```

<a id="sym-27385"></a>

## FSpriterEnumHelper::StringToObjectType

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 60 · prototype

```
ESpriterObjectType FSpriterEnumHelper::StringToObjectType(const FString & InString)
```

[Разбор связанной реализации](symbols-0028.md#sym-27330)

<a id="sym-27386"></a>

## FSpriterEnumHelper::StringToCurveType

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 61 · prototype

```
ESpriterCurveType FSpriterEnumHelper::StringToCurveType(const FString & InString)
```

[Разбор связанной реализации](symbols-0028.md#sym-27331)

<a id="sym-27387"></a>

## FSpriterEnumHelper::StringToVariableType

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 62 · prototype

```
ESpriterVariableType FSpriterEnumHelper::StringToVariableType(const FString & InString)
```

[Разбор связанной реализации](symbols-0028.md#sym-27332)

<a id="sym-27388"></a>

## FSpriterEnumHelper::StringToFileType

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 63 · prototype

```
ESpriterFileType FSpriterEnumHelper::StringToFileType(const FString & InString)
```

[Разбор связанной реализации](symbols-0028.md#sym-27333)

<a id="sym-27389"></a>

## FSpriterEnumHelper::FSpriterEnumHelper

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 66 · function

```
FSpriterEnumHelper::FSpriterEnumHelper()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-27390"></a>

## FSpriterSpatialInfo::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 75 · prototype

```
FSpriterSpatialInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-27391"></a>

## FSpriterSpatialInfo::FSpriterSpatialInfo

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 97 · prototype

```
FSpriterSpatialInfo::FSpriterSpatialInfo()
```

[Разбор связанной реализации](symbols-0028.md#sym-27334)

<a id="sym-27392"></a>

## FSpriterSpatialInfo::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 99 · prototype

```
bool FSpriterSpatialInfo::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27335)

<a id="sym-27393"></a>

## FSpriterSpatialInfo::ConvertToTransform

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 101 · prototype

```
FTransform FSpriterSpatialInfo::ConvertToTransform() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27336)

<a id="sym-27394"></a>

## FSpriterFile::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 110 · prototype

```
FSpriterFile::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-27395"></a>

## FSpriterFile::FSpriterFile

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 131 · prototype

```
FSpriterFile::FSpriterFile()
```

[Разбор связанной реализации](symbols-0028.md#sym-27337)

<a id="sym-27396"></a>

## FSpriterFile::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 132 · prototype

```
bool FSpriterFile::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27338)

<a id="sym-27397"></a>

## FSpriterFolder::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 142 · prototype

```
FSpriterFolder::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-27398"></a>

## FSpriterFolder::FSpriterFolder

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 151 · prototype

```
FSpriterFolder::FSpriterFolder()
```

[Разбор связанной реализации](symbols-0028.md#sym-27339)

<a id="sym-27399"></a>

## FSpriterFolder::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 152 · prototype

```
bool FSpriterFolder::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27340)

<a id="sym-27400"></a>

## FSpriterMapInstruction::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 162 · prototype

```
FSpriterMapInstruction::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-27401"></a>

## FSpriterMapInstruction::FSpriterMapInstruction

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 177 · prototype

```
FSpriterMapInstruction::FSpriterMapInstruction()
```

[Разбор связанной реализации](symbols-0028.md#sym-27341)

<a id="sym-27402"></a>

## FSpriterMapInstruction::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 178 · prototype

```
bool FSpriterMapInstruction::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27342)

<a id="sym-27403"></a>

## FSpriterTagLineKey::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 188 · prototype

```
FSpriterTagLineKey::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-27404"></a>

## FSpriterTagLineKey::FSpriterTagLineKey

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 197 · prototype

```
FSpriterTagLineKey::FSpriterTagLineKey()
```

[Разбор связанной реализации](symbols-0028.md#sym-27343)

<a id="sym-27405"></a>

## FSpriterTagLineKey::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 198 · prototype

```
bool FSpriterTagLineKey::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27344)

<a id="sym-27406"></a>

## FSpriterTagLine::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 208 · prototype

```
FSpriterTagLine::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-27407"></a>

## FSpriterTagLine::FSpriterTagLine

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 214 · prototype

```
FSpriterTagLine::FSpriterTagLine()
```

[Разбор связанной реализации](symbols-0028.md#sym-27345)

<a id="sym-27408"></a>

## FSpriterTagLine::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 215 · prototype

```
bool FSpriterTagLine::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27346)

<a id="sym-27409"></a>

## FSpriterValLineKey::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 225 · prototype

```
FSpriterValLineKey::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-27410"></a>

## FSpriterValLineKey::FSpriterValLineKey

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 240 · prototype

```
FSpriterValLineKey::FSpriterValLineKey()
```

[Разбор связанной реализации](symbols-0028.md#sym-27347)

<a id="sym-27411"></a>

## FSpriterValLineKey::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 241 · prototype

```
bool FSpriterValLineKey::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27348)

<a id="sym-27412"></a>

## FSpriterValLine::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 251 · prototype

```
FSpriterValLine::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-27413"></a>

## FSpriterValLine::FSpriterValLine

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 260 · prototype

```
FSpriterValLine::FSpriterValLine()
```

[Разбор связанной реализации](symbols-0028.md#sym-27349)

<a id="sym-27414"></a>

## FSpriterValLine::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 261 · prototype

```
bool FSpriterValLine::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27350)

<a id="sym-27415"></a>

## FSpriterMeta::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 271 · prototype

```
FSpriterMeta::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-27416"></a>

## FSpriterMeta::FSpriterMeta

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 280 · prototype

```
FSpriterMeta::FSpriterMeta()
```

[Разбор связанной реализации](symbols-0028.md#sym-27351)

<a id="sym-27417"></a>

## FSpriterMeta::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 281 · prototype

```
bool FSpriterMeta::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27352)

<a id="sym-27418"></a>

## FSpriterRefCommon::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 291 · prototype

```
FSpriterRefCommon::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-27419"></a>

## FSpriterRefCommon::FSpriterRefCommon

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 303 · prototype

```
FSpriterRefCommon::FSpriterRefCommon()
```

[Разбор связанной реализации](symbols-0028.md#sym-27353)

<a id="sym-27420"></a>

## FSpriterRefCommon::ParseCommonFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 304 · prototype

```
bool FSpriterRefCommon::ParseCommonFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27354)

<a id="sym-27421"></a>

## FSpriterRef::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 314 · prototype

```
FSpriterRef::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-27422"></a>

## FSpriterObjectRef::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 326 · prototype

```
FSpriterObjectRef::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-27423"></a>

## FSpriterObjectRef::FSpriterObjectRef

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 332 · prototype

```
FSpriterObjectRef::FSpriterObjectRef()
```

[Разбор связанной реализации](symbols-0028.md#sym-27356)

<a id="sym-27424"></a>

## FSpriterObjectRef::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 333 · prototype

```
bool FSpriterObjectRef::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27357)

<a id="sym-27425"></a>

## FSpriterMainlineKey::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 343 · prototype

```
FSpriterMainlineKey::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-27426"></a>

## FSpriterMainlineKey::FSpriterMainlineKey

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 358 · prototype

```
FSpriterMainlineKey::FSpriterMainlineKey()
```

[Разбор связанной реализации](symbols-0028.md#sym-27358)

<a id="sym-27427"></a>

## FSpriterMainlineKey::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 359 · prototype

```
bool FSpriterMainlineKey::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27359)

<a id="sym-27428"></a>

## FSpriterTimelineKey::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 369 · prototype

```
FSpriterTimelineKey::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-27429"></a>

## FSpriterTimelineKey::FSpriterTimelineKey

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 387 · prototype

```
FSpriterTimelineKey::FSpriterTimelineKey()
```

[Разбор связанной реализации](symbols-0028.md#sym-27360)

<a id="sym-27430"></a>

## FSpriterTimelineKey::ParseBasicsFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 388 · prototype

```
bool FSpriterTimelineKey::ParseBasicsFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27361)

<a id="sym-27431"></a>

## FSpriterFatTimelineKey::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 397 · prototype

```
FSpriterFatTimelineKey::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-27432"></a>

## FSpriterFatTimelineKey::FSpriterFatTimelineKey

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 420 · prototype

```
FSpriterFatTimelineKey::FSpriterFatTimelineKey()
```

[Разбор связанной реализации](symbols-0028.md#sym-27362)

<a id="sym-27433"></a>

## FSpriterFatTimelineKey::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 422 · prototype

```
bool FSpriterFatTimelineKey::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent,const ESpriterObjectType ObjectType)
```

[Разбор связанной реализации](symbols-0028.md#sym-27363)

<a id="sym-27434"></a>

## FSpriterFatTimelineKey::ParseBoneFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 423 · prototype

```
bool FSpriterFatTimelineKey::ParseBoneFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27364)

<a id="sym-27435"></a>

## FSpriterFatTimelineKey::ParseObjectFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 424 · prototype

```
bool FSpriterFatTimelineKey::ParseObjectFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent,const ESpriterObjectType ObjectType)
```

[Разбор связанной реализации](symbols-0028.md#sym-27365)

<a id="sym-27436"></a>

## FSpriterTimeline::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 434 · prototype

```
FSpriterTimeline::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-27437"></a>

## FSpriterTimeline::FSpriterTimeline

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 452 · prototype

```
FSpriterTimeline::FSpriterTimeline()
```

[Разбор связанной реализации](symbols-0028.md#sym-27366)

<a id="sym-27438"></a>

## FSpriterTimeline::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 453 · prototype

```
bool FSpriterTimeline::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27367)

<a id="sym-27439"></a>

## FSpriterEventLineKey::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 463 · prototype

```
FSpriterEventLineKey::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-27440"></a>

## FSpriterEventLineKey::FSpriterEventLineKey

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 469 · prototype

```
FSpriterEventLineKey::FSpriterEventLineKey()
```

[Разбор связанной реализации](symbols-0028.md#sym-27368)

<a id="sym-27441"></a>

## FSpriterEventLineKey::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 470 · prototype

```
bool FSpriterEventLineKey::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27369)

<a id="sym-27442"></a>

## FSpriterEventLine::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 480 · prototype

```
FSpriterEventLine::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-27443"></a>

## FSpriterEventLine::FSpriterEventLine

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 492 · prototype

```
FSpriterEventLine::FSpriterEventLine()
```

[Разбор связанной реализации](symbols-0028.md#sym-27370)

<a id="sym-27444"></a>

## FSpriterEventLine::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 493 · prototype

```
bool FSpriterEventLine::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27371)

<a id="sym-27445"></a>

## FSpriterAnimation::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 503 · prototype

```
FSpriterAnimation::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-27446"></a>

## FSpriterAnimation::FSpriterAnimation

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 530 · prototype

```
FSpriterAnimation::FSpriterAnimation()
```

[Разбор связанной реализации](symbols-0028.md#sym-27372)

<a id="sym-27447"></a>

## FSpriterAnimation::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 531 · prototype

```
bool FSpriterAnimation::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27373)

<a id="sym-27448"></a>

## FSpriterCharacterMap::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 541 · prototype

```
FSpriterCharacterMap::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-27449"></a>

## FSpriterCharacterMap::FSpriterCharacterMap

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 550 · prototype

```
FSpriterCharacterMap::FSpriterCharacterMap()
```

[Разбор связанной реализации](symbols-0028.md#sym-27374)

<a id="sym-27450"></a>

## FSpriterCharacterMap::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 551 · prototype

```
bool FSpriterCharacterMap::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27375)

<a id="sym-27451"></a>

## FSpriterVariableDefinition::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 561 · prototype

```
FSpriterVariableDefinition::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-27452"></a>

## FSpriterVariableDefinition::FSpriterVariableDefinition

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 576 · prototype

```
FSpriterVariableDefinition::FSpriterVariableDefinition()
```

[Разбор связанной реализации](symbols-0028.md#sym-27376)

<a id="sym-27453"></a>

## FSpriterVariableDefinition::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 577 · prototype

```
bool FSpriterVariableDefinition::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27377)

<a id="sym-27454"></a>

## FSpriterObjectInfo::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 587 · prototype

```
FSpriterObjectInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-27455"></a>

## FSpriterObjectInfo::FSpriterObjectInfo

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 611 · prototype

```
FSpriterObjectInfo::FSpriterObjectInfo()
```

[Разбор связанной реализации](symbols-0028.md#sym-27378)

<a id="sym-27456"></a>

## FSpriterObjectInfo::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 612 · prototype

```
bool FSpriterObjectInfo::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27379)

<a id="sym-27457"></a>

## FSpriterEntity::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 622 · prototype

```
FSpriterEntity::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-27458"></a>

## FSpriterEntity::FSpriterEntity

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 640 · prototype

```
FSpriterEntity::FSpriterEntity()
```

[Разбор связанной реализации](symbols-0028.md#sym-27380)

<a id="sym-27459"></a>

## FSpriterEntity::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 641 · prototype

```
bool FSpriterEntity::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27381)

<a id="sym-27460"></a>

## FSpriterSCON::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 651 · prototype

```
FSpriterSCON::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-27461"></a>

## FSpriterSCON::FSpriterSCON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 677 · prototype

```
FSpriterSCON::FSpriterSCON()
```

[Разбор связанной реализации](symbols-0028.md#sym-27382)

<a id="sym-27462"></a>

## FSpriterSCON::ParseFromJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 679 · prototype

```
void FSpriterSCON::ParseFromJSON(TSharedPtr<FJsonObject> Tree,const FString & NameForErrors,bool bSilent,bool bPreparseOnly)
```

[Разбор связанной реализации](symbols-0028.md#sym-27383)

<a id="sym-27463"></a>

## FSpriterSCON::IsValid

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterDataModel.h, строка 681 · prototype

```
bool FSpriterSCON::IsValid() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27384)

<a id="sym-27464"></a>

## FBoneHierarchyBuilder::FBoneHierarchyBuilder

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterFactory.cpp, строка 30 · function

```
FBoneHierarchyBuilder::FBoneHierarchyBuilder()
```

AST · строки 30–33

```
31 Инициализирует — : bCreatedDummyRoot(false)
32 Пустое тело функции.
```

<a id="sym-27465"></a>

## FBoneHierarchyBuilder::ProcessBone

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterFactory.cpp, строка 35 · prototype

```
void FBoneHierarchyBuilder::ProcessBone(FName BoneName,int32 ExpectedParentIndex,const FTransform & InitialTransform,const FString & AnimationNameForErrors,int32 TimeForErrors)
```

[Разбор связанной реализации](symbols-0028.md#sym-27469)

<a id="sym-27466"></a>

## FBoneHierarchyBuilder::ProcessHierarchy

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterFactory.cpp, строка 36 · prototype

```
void FBoneHierarchyBuilder::ProcessHierarchy(const FSpriterEntity & Entity)
```

[Разбор связанной реализации](symbols-0028.md#sym-27470)

<a id="sym-27467"></a>

## FBoneHierarchyBuilder::CopyToRefSkeleton

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterFactory.cpp, строка 37 · prototype

```
void FBoneHierarchyBuilder::CopyToRefSkeleton(FReferenceSkeleton & RefSkeleton)
```

[Разбор связанной реализации](symbols-0028.md#sym-27468)

<a id="sym-27468"></a>

## FBoneHierarchyBuilder::CopyToRefSkeleton

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterFactory.cpp, строка 40 · function

```
void FBoneHierarchyBuilder::CopyToRefSkeleton(FReferenceSkeleton & RefSkeleton)
```

AST · строки 40–50

```
42 Цикл — for (int32 SourceBoneIndex = 0; SourceBoneIndex < AllBones.Num(); ++SourceBoneIndex)
44   Объявляет — const FName BoneName(AllBones[SourceBoneIndex]);
45   Объявляет — const int32 ParentIndex(ParentIndices[SourceBoneIndex]);
46   Объявляет — const FMeshBoneInfo BoneInfo(BoneName, BoneName.ToString(), ParentIndex);
47   Объявляет — const FTransform& Transform = Transforms[SourceBoneIndex];
48   Вызывает RefSkeleton.Add(BoneInfo, Transform)
```

<a id="sym-27469"></a>

## FBoneHierarchyBuilder::ProcessBone

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterFactory.cpp, строка 52 · function

```
void FBoneHierarchyBuilder::ProcessBone(FName BoneName,int32 ExpectedParentIndex,const FTransform & InitialTransform,const FString & AnimationNameForErrors,int32 TimeForErrors)
```

AST · строки 52–73

```
54 Объявляет — const int32 BoneNameAlreadyInsertedIndex = AllBones.Find(BoneName);
55 Если (BoneNameAlreadyInsertedIndex == INDEX_NONE)
57   Если (ExpectedParentIndex == INDEX_NONE)
59     Вызывает RootBones.Add(BoneName)
61   Вызывает AllBones.Add(BoneName)
62   Вызывает ParentIndices.Add(ExpectedParentIndex)
63   Вызывает Transforms.Add(InitialTransform)
65 Иначе
68   Если (ParentIndices[BoneNameAlreadyInsertedIndex] != ExpectedParentIndex)
70     Вызывает UE_LOGF(LogInit, Warning, "Bone hierarchy (for bone '%ls') in animation '%ls' was changed at time %d ms.  This change will be ignored and the animation will not play properly.", *BoneName.ToString(), *AnimationNameForErrors, TimeForErrors)
```

<a id="sym-27470"></a>

## FBoneHierarchyBuilder::ProcessHierarchy

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterFactory.cpp, строка 75 · function

```
void FBoneHierarchyBuilder::ProcessHierarchy(const FSpriterEntity & Entity)
```

AST · строки 75–124

```
79 Перебор — for (const FSpriterObjectInfo& ObjectInfo : Entity.Objects)
81   Если (ObjectInfo.ObjectType == ESpriterObjectType::Bone)
88 Перебор — for (const FSpriterAnimation& Animation : Entity.Animations)
90   Цикл — for (int32 MainKeyIndex = 0; MainKeyIndex < Animation.MainlineKeys.Num(); ++MainKeyIndex)
92     Объявляет — const FSpriterMainlineKey& MainKey = Animation.MainlineKeys[MainKeyIndex];
94     Цикл — for (int32 BoneRefIndex = 0; BoneRefIndex < MainKey.BoneRefs.Num(); ++BoneRefIndex)
96       Объявляет — const FSpriterRef& BoneRef = MainKey.BoneRefs[BoneRefIndex];
97       Вызывает ensure(BoneRef.ParentIndex < BoneRefIndex)
99       Объявляет — const FSpriterTimeline& AssociatedTimeline = Animation.Timelines[BoneRef.TimelineIndex];
101       Если (ensure(AssociatedTimeline.ObjectType == ESpriterObjectType::Bone))
103         Если (ensure(AssociatedTimeline.ObjectIndex != INDEX_NONE))
105           Объявляет — const FSpriterObjectInfo& AssociatedObject = Entity.Objects[AssociatedTimeline.ObjectIndex];
107           Объявляет — const FName BoneName(AssociatedObject.ObjectName);
109           Объявляет — const FSpriterFatTimelineKey& TimelineKey = AssociatedTimeline.Keys[BoneRef.KeyIndex];
110           Объявляет — const FTransform InitialTransform = TimelineKey.Info.ConvertToTransform();
112           Вызывает ProcessBone(BoneName, BoneRef.ParentIndex, InitialTransform, Animation.Name, MainKey.TimeInMS)
119 Если (RootBones.Num() > 1)
122   Вызывает UE_LOGF(LogSpriterImporter, Warning, "The spriter entity '%ls' has more than one root bone, which isn't handled correctly yet", *Entity.Name)
```

<a id="sym-27471"></a>

## ConvertNormalizedPivotPointToPivotMode

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterFactory.cpp, строка 128 · function

```
ESpritePivotMode::Type ConvertNormalizedPivotPointToPivotMode(double PivotX,double PivotY)
```

AST · строки 128–186

```
131 Объявляет — const bool bIsLeft = FMath::IsNearlyEqual(PivotX, 0.0);
132 Объявляет — const bool bIsCenterX = FMath::IsNearlyEqual(PivotX, 0.5);
133 Объявляет — const bool bIsRight = FMath::IsNearlyEqual(PivotX, 1.0);
134 Объявляет — const bool bIsTop = FMath::IsNearlyEqual(PivotY, 0.0);
135 Объявляет — const bool bIsCenterY = FMath::IsNearlyEqual(PivotY, 0.5);
136 Объявляет — const bool bIsBottom = FMath::IsNearlyEqual(PivotY, 1.0);
138 Объявляет — ESpritePivotMode::Type PivotMode = ESpritePivotMode::Custom;
139 Если (bIsLeft)
141   Если (bIsTop)
143     Записывает в PivotMode значение ESpritePivotMode::Top_Left
145   Иначе
145     Если (bIsCenterY)
147       Записывает в PivotMode значение ESpritePivotMode::Center_Left
149     Иначе
149       Если (bIsBottom)
151         Записывает в PivotMode значение ESpritePivotMode::Bottom_Left
154 Иначе
154   Если (bIsCenterX)
156     Если (bIsTop)
158       Записывает в PivotMode значение ESpritePivotMode::Top_Center
160     Иначе
160       Если (bIsCenterY)
162         Записывает в PivotMode значение ESpritePivotMode::Center_Center
164       Иначе
164         Если (bIsBottom)
166           Записывает в PivotMode значение ESpritePivotMode::Bottom_Center
169   Иначе
169     Если (bIsRight)
171       Если (bIsTop)
173         Записывает в PivotMode значение ESpritePivotMode::Top_Right
175       Иначе
175         Если (bIsCenterY)
177           Записывает в PivotMode значение ESpritePivotMode::Center_Right
179         Иначе
179           Если (bIsBottom)
181             Записывает в PivotMode значение ESpritePivotMode::Bottom_Right
185 Возвращает PivotMode
```

<a id="sym-27472"></a>

## USpriterImporterFactory::USpriterImporterFactory

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterFactory.cpp, строка 191 · function

```
USpriterImporterFactory::USpriterImporterFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 191–201

```
192 Инициализирует — : Super(ObjectInitializer)
194 Записывает в bCreateNew значение false
195 Записывает в SupportedClass значение UPaperSpriterImportData::StaticClass()
197 Записывает в bEditorImport значение true
198 Записывает в bText значение true
200 Вызывает Formats.Add(TEXT("scon;Spriter SCON file"))
```

<a id="sym-27473"></a>

## USpriterImporterFactory::GetToolTip

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterFactory.cpp, строка 203 · function

```
FText USpriterImporterFactory::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "SpriterImporterFactoryDescription", "Characters exported from Spriter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает LOCTEXT("SpriterImporterFactoryDescription", "Characters exported from Spriter")
```

<a id="sym-27474"></a>

## USpriterImporterFactory::FactoryCanImport

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterFactory.cpp, строка 208 · function

```
bool USpriterImporterFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 208–224

```
210 Объявляет — FString FileContent;
211 Если (FFileHelper::LoadFileToString(/*out*/ FileContent, *Filename))
213   Объявляет — TSharedPtr<FJsonObject> DescriptorObject = ParseJSON(FileContent, FString(), /*bSilent=*/ true);
214   Если (DescriptorObject.IsValid())
216     Объявляет — FSpriterSCON GlobalInfo;
217     Вызывает GlobalInfo.ParseFromJSON(DescriptorObject, Filename, /*bSilent=*/ true, /*bPreparseOnly=*/ true)
219     Возвращает GlobalInfo.IsValid()
223 Возвращает false
```

<a id="sym-27475"></a>

## USpriterImporterFactory::FactoryCreateText

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterFactory.cpp, строка 226 · function

```
UObject * USpriterImporterFactory::FactoryCreateText(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const TCHAR * & Buffer,const TCHAR * BufferEnd,FFeedbackContext * Warn)
```

AST с фрагментами · строки 226–575

```
228 Обновляет Flags операцией |= с RF_Transactional
230 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, InClass, InParent, InName, Type)
232 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
234 Объявляет — bool bLoadedSuccessfully = true;
236 Объявляет — const FString CurrentFilename = UFactory::GetCurrentFilename();
237 Объявляет — FString CurrentSourcePath;
238 Объявляет — FString FilenameNoExtension;
239 Объявляет — FString UnusedExtension;
240 Вызывает FPaths::Split(CurrentFilename, CurrentSourcePath, FilenameNoExtension, UnusedExtension)
242 Объявляет — const FString LongPackagePath = FPackageName::GetLongPackagePath(InParent->GetOutermost()->GetPathName());
244 Объявляет — const FString NameForErrors(InName.ToString());
245 Объявляет — const FString FileContent(BufferEnd - Buffer, Buffer);
246 Объявляет — TSharedPtr<FJsonObject> DescriptorObject = ParseJSON(FileContent, NameForErrors);
248 Объявляет — UPaperSpriterImportData* Result = nullptr;
251 Объявляет — FSpriterSCON DataModel;
252 Если (DescriptorObject.IsValid())
254   Вызывает DataModel.ParseFromJSON(DescriptorObject, NameForErrors, /*bSilent=*/ false, /*bPreParseOnly=*/ false)
258 Если (DataModel.IsValid())
260   Объявляет — const bool bSilent = false;
262   Записывает в Result значение NewObject<UPaperSpriterImportData>(InParent, InName, Flags)
263   Вызывает Result->Modify()
266   Записывает в Result->ImportedData значение DataModel
270   Перебор — for (const FSpriterFolder& Folder : DataModel.Folders)
272     Перебор — for (const FSpriterFile& File : Folder.Files)
274       Объявляет — const FString RelativeFilename = File.Name.Replace(TEXT("\\"), TEXT("/"), ESearchCase::CaseSensitive);
275       Объявляет — const FString SourceSpriterFilePath = FPaths::Combine(*CurrentSourcePath, *RelativeFilename);
277       Объявляет — FString RelativeDestPath;
278       Объявляет — FString JustFilename;
279       Объявляет — FString JustExtension;
280       Вызывает FPaths::Split(RelativeFilename, /*out*/ RelativeDestPath, /*out*/ JustFilename, /*out*/ JustExtension)
282       Если (File.FileType == ESpriterFileType::Sprite)
284         Объявляет — const FString TargetTexturePath = LongPackagePath / TEXT("Textures") / RelativeDestPath;
285         Объявляет — const FString TargetSpritePath = LongPackagePath / TEXT("Sprites") / RelativeDestPath;
288         Объявляет — UTexture2D* ImportedTexture = ImportTexture(SourceSpriterFilePath, TargetTexturePath);
290         Если (ImportTexture == nullptr)
292           Вызывает SPRITER_IMPORT_ERROR(TEXT("Failed to import texture '%s' while importing '%s'"), *SourceSpriterFilePath, *CurrentFilename)
296         Объявляет — UPaperSprite* ImportedSprite = CastChecked<UPaperSprite>(CreateNewAsset(UPaperSprite::StaticClass(), TargetSpritePath, JustFilename, Flags));
298         Объявляет — const ESpritePivotMode::Type PivotMode = ConvertNormalizedPivotPointToPivotMode(File.PivotX, File.PivotY);
299         Объявляет — const double PivotInPixelsX = File.Width * File.PivotX;
300         Объявляет — const double PivotInPixelsY = File.Height * File.PivotY;
302         Вызывает ImportedSprite->SetPivotMode(PivotMode, FVector2D((float)PivotInPixelsX, (float)PivotInPixelsY))
304         Объявляет — FSpriteAssetInitParameters SpriteInitParams;
305         Вызывает SpriteInitParams.SetTextureAndFill(ImportedTexture)
306         Вызывает GetDefault<UPaperImporterSettings>()->ApplySettingsForSpriteInit(SpriteInitParams)
307         Вызывает SpriteInitParams.SetPixelsPerUnrealUnit(1.0f)
308         Вызывает ImportedSprite->InitializeSprite(SpriteInitParams)
310       Иначе
310         Если (File.FileType == ESpriterFileType::Sound)
313           Объявляет — const FString TargetAssetPath = LongPackagePath / RelativeDestPath;
314           Объявляет — UObject* ImportedSound = ImportAsset(SourceSpriterFilePath, TargetAssetPath);
316         Иначе
316           Если (File.FileType != ESpriterFileType::INVALID)
318             Вызывает ensureMsgf(false, TEXT("Importer was not updated when a new entry was added to ESpriterFileType"))
326   Перебор — for (const FSpriterEntity& Entity : DataModel.Entities)
329     Объявляет — FBoneHierarchyBuilder HierarchyBuilder;
330     Вызывает HierarchyBuilder.ProcessHierarchy(Entity)
333     Объявляет — const FString TargetMeshName = Entity.Name + TEXT("_SkelMesh");
334     Объявляет — const FString TargetMeshPath = LongPackagePath;
335     Объявляет — USkeletalMesh* SkeletalMesh = CastChecked<USkeletalMesh>(CreateNewAsset(USkeletalMesh::StaticClass(), TargetMeshPath, TargetMeshName, Flags));
338     Объявляет — const FString TargetSkeletonName = Entity.Name + TEXT("_Skeleton");
339     Объявляет — const FString TargetSkeletonPath = LongPackagePath;
340     Объявляет — USkeleton* EntitySkeleton = CastChecked<USkeleton>(CreateNewAsset(USkeleton::StaticClass(), TargetSkeletonPath, TargetSkeletonName, Flags));
343     Объявляет — FSkeletalMeshModel* ImportedModel = SkeletalMesh->GetImportedModel();
344     Вызывает check(ImportedModel->LODModels.Num() == 0)
345     Вызывает ImportedModel->LODModels.Empty()
346     Вызывает ImportedModel->EmptyOriginalReductionSourceMeshData()
347     Объявляет — FSkeletalMeshLODModel& LODModel = *new (ImportedModel->LODModels) FSkeletalMeshLODModel();
349     Вызывает SkeletalMesh->ResetLODInfo()
350     Вызывает SkeletalMesh->AddLODInfo()
351     Записывает в SkeletalMesh->GetLODInfo(0)->LODHysteresis значение 0.02f
352     Объявляет — FSkeletalMeshOptimizationSettings Settings;
354     Записывает в SkeletalMesh->GetLODInfo(0)->ReductionSettings значение Settings
373     Записывает в LODModel.NumTexCoords значение 1
377     Объявляет — FReferenceSkeleton& RefSkeleton = SkeletalMesh->RefSkeleton;
378     Вызывает HierarchyBuilder.CopyToRefSkeleton(RefSkeleton)
379     Вызывает SkeletalMesh->CalculateRequiredBones(LODModel, RefSkeleton, /*BonesToRemove=*/ nullptr)
380     Вызывает SkeletalMesh->CalculateInvRefMatrices()
383     Вызывает EntitySkeleton->MergeAllBonesToBoneTree(SkeletalMesh)
386     Записывает в SkeletalMesh->Skeleton значение EntitySkeleton
387     Вызывает EntitySkeleton->SetPreviewMesh(SkeletalMesh)
390     Перебор — for (const FSpriterAnimation& Animation : Entity.Animations)
394       Объявляет — const FString TargetAnimationName = Animation.Name;
395       Объявляет — const FString TargetAnimationPath = LongPackagePath / TEXT("Animations");
396       Объявляет — UAnimSequence* AnimationAsset = CastChecked<UAnimSequence>(CreateNewAsset(UAnimSequence::StaticClass(), TargetAnimationPath, TargetAnimationName, Flags));
398       Вызывает AnimationAsset->SetSkeleton(EntitySkeleton)
401       Объявляет — const float DurationInSeconds = Animation.LengthInMS * 0.001f;
402       Записывает в AnimationAsset->SequenceLength значение FMath::Max<float>(DurationInSeconds, MINIMUM_ANIMATION_LENGTH)
404       Объявляет — const bool bSourceDataExists = (AnimationAsset->SourceRawAnimationData.Num() > 0);
405       Объявляет — TArray<struct FRawAnimSequenceTrack>& RawAnimationData = bSourceDataExists ? AnimationAsset->SourceRawAnimationData : AnimationAsset->RawAnimationData;
410       Объявляет — int32 TotalNumKeys = 0;
411       Перебор — for (const FSpriterTimeline& Timeline : Animation.Timelines)
413         Если (Timeline.ObjectType != ESpriterObjectType::Bone)
415           Переходит к следующей итерации — continue;
418         Объявляет — const FName BoneName = Entity.Objects[Timeline.ObjectIndex].ObjectName;
420         Объявляет — const int32 RefBoneIndex = EntitySkeleton->GetReferenceSkeleton().FindBoneIndex(BoneName);
421         Вызывает check(RefBoneIndex != INDEX_NONE)
423         Объявляет — FRawAnimSequenceTrack RawTrack;
424         Вызывает RawTrack.PosKeys.Empty()
425         Вызывает RawTrack.RotKeys.Empty()
426         Вызывает RawTrack.ScaleKeys.Empty()
428         Объявляет — int32 NumKeysForTrack = 0;
431         Объявляет — const float ResampleFPS = 30.0f;
432         Объявляет — int32 DesiredNumKeys = FMath::CeilToInt(ResampleFPS * DurationInSeconds);
433         Объявляет — const float TimePerKey = 1.0f / ResampleFPS;
435         Объявляет — float CurrentSampleTime = 0.0f;
436         Цикл — for (int32 FrameIndex = 0; FrameIndex < DesiredNumKeys; ++FrameIndex)
438           Объявляет — int32 LowerKeyIndex = 0;
439           Цикл — for (; LowerKeyIndex < Timeline.Keys.Num(); ++LowerKeyIndex)
441             Если (Timeline.Keys[LowerKeyIndex].TimeInMS * 0.001f > CurrentSampleTime)
443               Операция — --LowerKeyIndex
444               Выходит из ближайшего цикла или switch — break;
447           Если (LowerKeyIndex >= Timeline.Keys.Num())
449             Записывает в LowerKeyIndex значение Timeline.Keys.Num() - 1
452           Объявляет — int32 UpperKeyIndex = LowerKeyIndex + 1;
453           Объявляет — float UpperKeyTime = 0.0f;
454           Если (UpperKeyIndex >= Timeline.Keys.Num())
456             Записывает в UpperKeyTime значение DurationInSeconds
457             Если (Animation.bIsLooping)
459               Записывает в UpperKeyIndex значение 0
461             Иначе
463               Записывает в UpperKeyIndex значение Timeline.Keys.Num() - 1
466           Иначе
468             Записывает в UpperKeyTime значение Timeline.Keys[UpperKeyIndex].TimeInMS * 0.001f
471           Объявляет — const FSpriterFatTimelineKey& TimelineKey0 = Timeline.Keys[LowerKeyIndex];
472           Объявляет — const FSpriterFatTimelineKey& TimelineKey1 = Timeline.Keys[UpperKeyIndex];
473           Объявляет — const float LowerKeyTime = TimelineKey0.TimeInMS * 0.001f;
475           Объявляет — const FTransform LocalTransform0 = TimelineKey0.Info.ConvertToTransform();
476           Объявляет — const FTransform LocalTransform1 = TimelineKey1.Info.ConvertToTransform();
478           Объявляет — FTransform LocalTransform = LocalTransform0;
479           Если (LowerKeyIndex != UpperKeyIndex)
481             Объявляет — const float Alpha = (CurrentSampleTime - LowerKeyTime) / (UpperKeyTime - LowerKeyTime);
483             Вызывает LocalTransform.Blend(LocalTransform0, LocalTransform1, Alpha)
486           Вызывает RawTrack.ScaleKeys.Add(LocalTransform.GetScale3D())
487           Вызывает RawTrack.PosKeys.Add(LocalTransform.GetTranslation())
488           Вызывает RawTrack.RotKeys.Add(LocalTransform.GetRotation())
489           Операция — ++NumKeysForTrack
491           Обновляет CurrentSampleTime операцией += с TimePerKey
509         Вызывает RawAnimationData.Add(RawTrack)
510         Вызывает AnimationAsset->AnimationTrackNames.Add(BoneName)
513         Вызывает AnimationAsset->TrackToSkeletonMapTable.Add(FTrackToSkeletonMap(RefBoneIndex))
515         Записывает в TotalNumKeys значение FMath::Max(TotalNumKeys, NumKeysForTrack)
517       Записывает в AnimationAsset->NumFrames значение TotalNumKeys
519       Вызывает AnimationAsset->MarkRawDataAsModified()
523       Вызывает GWarn->BeginSlowTask(LOCTEXT("BeginCompressAnimation", "Compress Animation"), true)
524       Вызывает GWarn->StatusForceUpdate(1, 1, LOCTEXT("CompressAnimation", "Compressing Animation"))
526       Если (bSourceDataExists)
528         Вызывает AnimationAsset->BakeTrackCurvesToRawAnimation()
530       Иначе
533         Вызывает AnimationAsset->PostProcessSequence()
537       Вызывает GWarn->EndSlowTask()
555   Вызывает Result->PostEditChange()
557 Иначе
560   Записывает в bLoadedSuccessfully значение false
563 Если (Result != nullptr)
572 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, Result)
574 Возвращает Result
```

<a id="sym-27476"></a>

## USpriterImporterFactory::ParseJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterFactory.cpp, строка 577 · function

```
TSharedPtr<FJsonObject> USpriterImporterFactory::ParseJSON(const FString & FileContents,const FString & NameForErrors,bool bSilent)
```

AST · строки 577–608

```
580 Если (!FileContents.IsEmpty())
582   Объявляет — const TSharedRef< TJsonReader<> >& Reader = TJsonReaderFactory<>::Create(FileContents);
584   Объявляет — TSharedPtr<FJsonObject> DescriptorObject;
585   Если (FJsonSerializer::Deserialize(Reader, /*out*/ DescriptorObject) && DescriptorObject.IsValid())
588     Возвращает DescriptorObject
590   Иначе
592     Если (!bSilent)
595       Вызывает UE_LOGF(LogSpriterImporter, Warning, "Failed to parse Spriter SCON file '%ls'.  Error: '%ls'", *NameForErrors, *Reader->GetErrorMessage())
597     Возвращает nullptr
600 Иначе
602   Если (!bSilent)
604     Вызывает UE_LOGF(LogSpriterImporter, Warning, "Spriter SCON file '%ls' was empty.  This Spriter character cannot be imported.", *NameForErrors)
606   Возвращает nullptr
```

<a id="sym-27477"></a>

## USpriterImporterFactory::CreateNewAsset

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterFactory.cpp, строка 610 · function

```
UObject * USpriterImporterFactory::CreateNewAsset(UClass * AssetClass,const FString & TargetPath,const FString & DesiredName,EObjectFlags Flags)
```

AST · строки 610–630

```
612 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
615 Объявляет — const FString TentativePackagePath = UPackageTools::SanitizePackageName(TargetPath + TEXT("/") + DesiredName);
616 Объявляет — FString DefaultSuffix;
617 Объявляет — FString AssetName;
618 Объявляет — FString PackageName;
619 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(TentativePackagePath, DefaultSuffix, /*out*/ PackageName, /*out*/ AssetName)
622 Объявляет — UObject* OuterForAsset = CreatePackage(*PackageName);
625 Объявляет — UObject* NewAsset = NewObject<UObject>(OuterForAsset, AssetClass, *AssetName, Flags);
626 Вызывает FAssetRegistryModule::AssetCreated(NewAsset)
628 Вызывает NewAsset->Modify()
629 Возвращает NewAsset
```

<a id="sym-27478"></a>

## USpriterImporterFactory::ImportAsset

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterFactory.cpp, строка 632 · function

```
UObject * USpriterImporterFactory::ImportAsset(const FString & SourceFilename,const FString & TargetSubPath)
```

AST · строки 632–641

```
634 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
636 Объявляет — TArray<FString> FileNames;
637 Вызывает FileNames.Add(SourceFilename)
639 Объявляет — TArray<UObject*> ImportedAssets = AssetToolsModule.Get().ImportAssets(FileNames, TargetSubPath);
640 Возвращает (ImportedAssets.Num() > 0) ? ImportedAssets[0] : nullptr
```

<a id="sym-27479"></a>

## USpriterImporterFactory::ImportTexture

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterFactory.cpp, строка 644 · function

```
UTexture2D * USpriterImporterFactory::ImportTexture(const FString & SourceFilename,const FString & TargetSubPath)
```

AST · строки 644–655

```
646 Объявляет — UTexture2D* ImportedTexture = Cast<UTexture2D>(ImportAsset(SourceFilename, TargetSubPath));
648 Если (ImportedTexture != nullptr)
651   Вызывает GetDefault<UPaperImporterSettings>()->ApplyTextureSettings(ImportedTexture)
654 Возвращает ImportedTexture
```

<a id="sym-27480"></a>

## USpriterImporterFactory::GetToolTip

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterFactory.h, строка 16 · prototype

```
FText USpriterImporterFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27473)

Комментарий исходника

```
UFactory interface
```

<a id="sym-27481"></a>

## USpriterImporterFactory::FactoryCanImport

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterFactory.h, строка 17 · prototype

```
bool USpriterImporterFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0028.md#sym-27474)

<a id="sym-27482"></a>

## USpriterImporterFactory::FactoryCreateText

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterFactory.h, строка 18 · prototype

```
UObject * USpriterImporterFactory::FactoryCreateText(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const TCHAR * & Buffer,const TCHAR * BufferEnd,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0028.md#sym-27475)

<a id="sym-27483"></a>

## USpriterImporterFactory::ParseJSON

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterFactory.h, строка 22 · prototype

```
TSharedPtr<FJsonObject> USpriterImporterFactory::ParseJSON(const FString & FileContents,const FString & NameForErrors,bool bSilent=false)
```

[Разбор связанной реализации](symbols-0028.md#sym-27476)

<a id="sym-27484"></a>

## USpriterImporterFactory::CreateNewAsset

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterFactory.h, строка 24 · prototype

```
UObject * USpriterImporterFactory::CreateNewAsset(UClass * AssetClass,const FString & TargetPath,const FString & DesiredName,EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-0028.md#sym-27477)

<a id="sym-27485"></a>

## USpriterImporterFactory::ImportAsset

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterFactory.h, строка 25 · prototype

```
UObject * USpriterImporterFactory::ImportAsset(const FString & SourceFilename,const FString & TargetSubPath)
```

[Разбор связанной реализации](symbols-0028.md#sym-27478)

<a id="sym-27486"></a>

## USpriterImporterFactory::ImportTexture

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterFactory.h, строка 26 · prototype

```
UTexture2D * USpriterImporterFactory::ImportTexture(const FString & SourceFilename,const FString & TargetSubPath)
```

[Разбор связанной реализации](symbols-0028.md#sym-27479)

<a id="sym-27487"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSpriterImporter,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-27488"></a>

## DEFINE_LOG_CATEGORY

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterModule.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogSpriterImporter)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-27489"></a>

## FSpriterImporterModule::StartupModule

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterModule.cpp, строка 18 · function

```
void FSpriterImporterModule::StartupModule()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-27490"></a>

## FSpriterImporterModule::ShutdownModule

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterModule.cpp, строка 22 · function

```
void FSpriterImporterModule::ShutdownModule()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-27491"></a>

## IMPLEMENT_MODULE

Plugins/2D/Paper2D/Source/SpriterImporter/Private/SpriterImporterModule.cpp, строка 29 · prototype

```
IMPLEMENT_MODULE(FSpriterImporterModule,SpriterImporter)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-27492"></a>

## FAISupportModule::StartupModule

Plugins/AI/AISupport/Source/AISupportModule/Private/AISupportModule.cpp, строка 11 · prototype

```
void FAISupportModule::StartupModule()
```

Комментарий исходника

```
Begin IModuleInterface
```

<a id="sym-27493"></a>

## FAISupportModule::ShutdownModule

Plugins/AI/AISupport/Source/AISupportModule/Private/AISupportModule.cpp, строка 12 · prototype

```
void FAISupportModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0028.md#sym-27495)

<a id="sym-27494"></a>

## IMPLEMENT_MODULE

Plugins/AI/AISupport/Source/AISupportModule/Private/AISupportModule.cpp, строка 15 · function

```
IMPLEMENT_MODULE(FAISupportModule,AISupportModule)
```

Границы Ctags · строки 15–23

```
21 Объявляет — static int32 ForceLink = FAIResources::GetResourcesCount();
22 Операция — ForceLink++
```

<a id="sym-27495"></a>

## FAISupportModule::ShutdownModule

Plugins/AI/AISupport/Source/AISupportModule/Private/AISupportModule.cpp, строка 25 · function

```
void FAISupportModule::ShutdownModule()
```

AST · строки 25–28

```
26 Пустое тело функции.
```

<a id="sym-27496"></a>

## IAISupportModule::Get

Plugins/AI/AISupport/Source/AISupportModule/Public/AISupportModule.h, строка 21 · function

```
IAISupportModule & IAISupportModule::Get()
```

Границы Ctags · строки 21–24

```
23 Возвращает FModuleManager::LoadModuleChecked<IAISupportModule>("AISupportModule")
```

<a id="sym-27497"></a>

## IAISupportModule::IsAvailable

Plugins/AI/AISupport/Source/AISupportModule/Public/AISupportModule.h, строка 31 · function

```
bool IAISupportModule::IsAvailable()
```

AST · строки 31–34

```
33 Возвращает FModuleManager::Get().IsModuleLoaded("AISupportModule")
```

<a id="sym-27498"></a>

## UActorFactoryEnvironmentQuery::UActorFactoryEnvironmentQuery

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/ActorFactoryEnvironmentQuery.cpp, строка 13 · function

```
UActorFactoryEnvironmentQuery::UActorFactoryEnvironmentQuery()
```

AST · строки 13–17

```
15 Записывает в DisplayName значение LOCTEXT("EnvironmentQueryActorDisplayName", "Environment Query")
16 Записывает в NewActorClass значение AEQSTestingPawn::StaticClass()
```

<a id="sym-27499"></a>

## UActorFactoryEnvironmentQuery::PostSpawnActor

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/ActorFactoryEnvironmentQuery.cpp, строка 19 · function

```
void UActorFactoryEnvironmentQuery::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 19–29

```
21 Вызывает Super::PostSpawnActor(Asset, NewActor)
23 Объявляет — UEnvQuery* EnvQuery = CastChecked<UEnvQuery>(Asset);
24 Объявляет — AEQSTestingPawn* NewEQSTestingPawn = CastChecked<AEQSTestingPawn>(NewActor);
26 Записывает в NewEQSTestingPawn->QueryTemplate значение EnvQuery
27 Вызывает NewEQSTestingPawn->QueryTemplate->CollectQueryParams(*NewEQSTestingPawn, NewEQSTestingPawn->QueryConfig)
28 Вызывает NewEQSTestingPawn->RunEQSQuery()
```

<a id="sym-27500"></a>

## UActorFactoryEnvironmentQuery::CanCreateActorFrom

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/ActorFactoryEnvironmentQuery.cpp, строка 31 · function

```
bool UActorFactoryEnvironmentQuery::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 31–42

```
33 Если (!AssetData.IsValid() || !AssetData.GetClass()->IsChildOf(UEnvQuery::StaticClass()))
35   Записывает в OutErrorMsg значение LOCTEXT("NoEnvironmentQuery", "A valid environment query must be specified.")
36   Возвращает false
41 Возвращает true
```

<a id="sym-27501"></a>

## UActorFactoryEnvironmentQuery::GetAssetFromActorInstance

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/ActorFactoryEnvironmentQuery.cpp, строка 44 · function

```
UObject * UActorFactoryEnvironmentQuery::GetAssetFromActorInstance(AActor * ActorInstance)
```

AST · строки 44–47

```
46 Возвращает CastChecked<AEQSTestingPawn>(ActorInstance)->QueryTemplate
```

<a id="sym-27502"></a>

## UAssetDefinition_EnvironmentQuery::GetAssetDisplayName

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/AssetDefinition_EnvironmentQuery.cpp, строка 12 · function

```
FText UAssetDefinition_EnvironmentQuery::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetTypeActions_EnvironmentQuery", "Environment Query". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает LOCTEXT("AssetTypeActions_EnvironmentQuery", "Environment Query")
```

<a id="sym-27503"></a>

## UAssetDefinition_EnvironmentQuery::GetAssetColor

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/AssetDefinition_EnvironmentQuery.cpp, строка 17 · function

```
FLinearColor UAssetDefinition_EnvironmentQuery::GetAssetColor() const
```

Возвращает результат FColor с аргументами 201, 29, 85. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает FColor(201, 29, 85)
```

<a id="sym-27504"></a>

## UAssetDefinition_EnvironmentQuery::GetAssetClass

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/AssetDefinition_EnvironmentQuery.cpp, строка 22 · function

```
TSoftClassPtr<> UAssetDefinition_EnvironmentQuery::GetAssetClass() const
```

Возвращает результат UEnvQuery::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает UEnvQuery::StaticClass()
```

<a id="sym-27505"></a>

## UAssetDefinition_EnvironmentQuery::GetAssetCategories

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/AssetDefinition_EnvironmentQuery.cpp, строка 27 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_EnvironmentQuery::GetAssetCategories() const
```

AST · строки 27–31

```
29 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(EAssetCategoryPaths::AI, LOCTEXT("AssetDefinition_EnvironmentQuerySubMenu", "NPC"), ECategoryMenuType::Section) };
30 Возвращает Categories
```

<a id="sym-27506"></a>

## UAssetDefinition_EnvironmentQuery::OpenAssets

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/AssetDefinition_EnvironmentQuery.cpp, строка 33 · function

```
EAssetCommandResult UAssetDefinition_EnvironmentQuery::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 33–41

```
35 Объявляет — FEnvironmentQueryEditorModule& EnvironmentQueryEditorModule = FModuleManager::LoadModuleChecked<FEnvironmentQueryEditorModule>("EnvironmentQueryEditor");
36 Перебор — for (UEnvQuery* Query : OpenArgs.LoadObjects<UEnvQuery>())
38   Вызывает EnvironmentQueryEditorModule.CreateEnvironmentQueryEditor(EToolkitMode::Standalone, OpenArgs.ToolkitHost, Query)
40 Возвращает EAssetCommandResult::Handled
```

<a id="sym-27507"></a>

## UAssetDefinition_EnvironmentQuery::GetAssetDisplayName

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/AssetDefinition_EnvironmentQuery.h, строка 15 · prototype

```
FText UAssetDefinition_EnvironmentQuery::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27502)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-27508"></a>

## UAssetDefinition_EnvironmentQuery::GetAssetColor

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/AssetDefinition_EnvironmentQuery.h, строка 16 · prototype

```
FLinearColor UAssetDefinition_EnvironmentQuery::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27503)

<a id="sym-27509"></a>

## UAssetDefinition_EnvironmentQuery::GetAssetClass

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/AssetDefinition_EnvironmentQuery.h, строка 17 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_EnvironmentQuery::GetAssetClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-27510"></a>

## UAssetDefinition_EnvironmentQuery::GetAssetCategories

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/AssetDefinition_EnvironmentQuery.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_EnvironmentQuery::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27505)

<a id="sym-27511"></a>

## UAssetDefinition_EnvironmentQuery::OpenAssets

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/AssetDefinition_EnvironmentQuery.h, строка 19 · prototype

```
EAssetCommandResult UAssetDefinition_EnvironmentQuery::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27506)

<a id="sym-27512"></a>

## FEnvDirectionCustomization::MakeInstance

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvDirectionCustomization.cpp, строка 12 · function

```
TSharedRef<IPropertyTypeCustomization> FEnvDirectionCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FEnvDirectionCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает MakeShareable(new FEnvDirectionCustomization)
```

<a id="sym-27513"></a>

## FEnvDirectionCustomization::CustomizeHeader

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvDirectionCustomization.cpp, строка 17 · function

```
void FEnvDirectionCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 17–40

```
20 Операция — HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &FEnvDirectionCustomization::GetShortDescription) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
32 Записывает в ModeProp значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnvDirection,DirMode))
33 Если (ModeProp.IsValid())
35   Объявляет — FSimpleDelegate OnModeChangedDelegate = FSimpleDelegate::CreateSP(this, &FEnvDirectionCustomization::OnModeChanged);
36   Вызывает ModeProp->SetOnPropertyValueChanged(OnModeChangedDelegate)
39 Вызывает OnModeChanged()
```

<a id="sym-27514"></a>

## FEnvDirectionCustomization::CustomizeChildren

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvDirectionCustomization.cpp, строка 42 · function

```
void FEnvDirectionCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 42–57

```
44 Вызывает StructBuilder.AddProperty(ModeProp.ToSharedRef())
46 Объявляет — TSharedPtr<IPropertyHandle> PropFrom = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnvDirection,LineFrom));
47 Вызывает StructBuilder.AddProperty(PropFrom.ToSharedRef()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvDirectionCustomization::GetTwoPointsVisibility)))
50 Объявляет — TSharedPtr<IPropertyHandle> PropTo = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnvDirection,LineTo));
51 Вызывает StructBuilder.AddProperty(PropTo.ToSharedRef()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvDirectionCustomization::GetTwoPointsVisibility)))
54 Объявляет — TSharedPtr<IPropertyHandle> PropRot = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnvDirection,Rotation));
55 Вызывает StructBuilder.AddProperty(PropRot.ToSharedRef()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvDirectionCustomization::GetRotationVisibility)))
```

<a id="sym-27515"></a>

## FEnvDirectionCustomization::GetShortDescription

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvDirectionCustomization.cpp, строка 59 · function

```
FText FEnvDirectionCustomization::GetShortDescription() const
```

AST · строки 59–62

```
61 Возвращает bIsRotation ? LOCTEXT("DirectionShortDescRotatation", "context's rotation...") : LOCTEXT("DirectionShortDescBetweenTwoPoints", "between two contexts...")
```

<a id="sym-27516"></a>

## FEnvDirectionCustomization::GetTwoPointsVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvDirectionCustomization.cpp, строка 64 · function

```
EVisibility FEnvDirectionCustomization::GetTwoPointsVisibility() const
```

Выбирает возвращаемое выражение по условию bIsRotation. При истинном условии вычисляется EVisibility::Collapsed, при ложном — EVisibility::Visible.

AST · строки 64–67

```
66 Возвращает bIsRotation ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-27517"></a>

## FEnvDirectionCustomization::GetRotationVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvDirectionCustomization.cpp, строка 69 · function

```
EVisibility FEnvDirectionCustomization::GetRotationVisibility() const
```

Выбирает возвращаемое выражение по условию bIsRotation. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 69–72

```
71 Возвращает bIsRotation ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-27518"></a>

## FEnvDirectionCustomization::OnModeChanged

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvDirectionCustomization.cpp, строка 74 · function

```
void FEnvDirectionCustomization::OnModeChanged()
```

AST · строки 74–80

```
76 Объявляет — uint8 EnumValue = 0;
77 Вызывает ModeProp->GetValue(EnumValue)
79 Записывает в bIsRotation значение (EnumValue == EEnvDirection::Rotation)
```

<a id="sym-27519"></a>

## FEnvDirectionCustomization::CustomizeHeader

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvDirectionCustomization.h, строка 16 · prototype

```
void FEnvDirectionCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0028.md#sym-27513)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization Interface
```

<a id="sym-27520"></a>

## FEnvDirectionCustomization::CustomizeChildren

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvDirectionCustomization.h, строка 17 · prototype

```
void FEnvDirectionCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0028.md#sym-27514)

<a id="sym-27521"></a>

## FEnvDirectionCustomization::MakeInstance

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvDirectionCustomization.h, строка 20 · prototype

```
TSharedRef<IPropertyTypeCustomization> FEnvDirectionCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0028.md#sym-27512)

<a id="sym-27522"></a>

## FEnvDirectionCustomization::GetShortDescription

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvDirectionCustomization.h, строка 27 · prototype

```
FText FEnvDirectionCustomization::GetShortDescription() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27515)

<a id="sym-27523"></a>

## FEnvDirectionCustomization::GetTwoPointsVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvDirectionCustomization.h, строка 28 · prototype

```
EVisibility FEnvDirectionCustomization::GetTwoPointsVisibility() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27516)

<a id="sym-27524"></a>

## FEnvDirectionCustomization::GetRotationVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvDirectionCustomization.h, строка 29 · prototype

```
EVisibility FEnvDirectionCustomization::GetRotationVisibility() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27517)

<a id="sym-27525"></a>

## FEnvDirectionCustomization::OnModeChanged

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvDirectionCustomization.h, строка 30 · prototype

```
void FEnvDirectionCustomization::OnModeChanged()
```

[Разбор связанной реализации](symbols-0028.md#sym-27518)

<a id="sym-27526"></a>

## FEnvQueryTestDetails::MakeInstance

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 15 · function

```
TSharedRef<IDetailCustomization> FEnvQueryTestDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FEnvQueryTestDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает MakeShareable( new FEnvQueryTestDetails )
```

<a id="sym-27527"></a>

## FEnvQueryTestDetails::CustomizeDetails

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 21 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FEnvQueryTestDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 21–259

```
23 Записывает в AllowWriting значение false
25 Объявляет — TArray<TWeakObjectPtr<UObject> > EditedObjects;
26 Вызывает DetailLayout.GetObjectsBeingCustomized(EditedObjects)
27 Цикл — for (int32 i = 0; i < EditedObjects.Num(); i++)
29   Объявляет — const UEnvQueryTest* EditedTest = Cast<const UEnvQueryTest>(EditedObjects[i].Get());
30   Если (EditedTest)
32     Записывает в MyTest значение MakeWeakObjectPtr(const_cast<UEnvQueryTest*>(EditedTest))
33     Выходит из ближайшего цикла или switch — break;
38 Записывает в FilterTypeHandle значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UEnvQueryTest, FilterType))
39 Записывает в ScoreEquationHandle значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UEnvQueryTest, ScoringEquation))
40 Записывает в TestPurposeHandle значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UEnvQueryTest, TestPurpose))
41 Записывает в ScoreHandle значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UEnvQueryTest, ScoringFactor))
43 Записывает в ScoreNormalizationTypeHandle значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UEnvQueryTest, NormalizationType))
44 Записывает в ScoreReferenceValueHandle значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UEnvQueryTest, ReferenceValue))
45 Записывает в MultipleContextScoreOpHandle значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UEnvQueryTest, MultipleContextScoreOp))
46 Записывает в MultipleContextFilterOpHandle значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UEnvQueryTest, MultipleContextFilterOp))
48 Записывает в ClampMinTypeHandle значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UEnvQueryTest, ClampMinType))
49 Записывает в ClampMaxTypeHandle значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UEnvQueryTest, ClampMaxType))
51 Записывает в ScoreClampMinHandle значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UEnvQueryTest, ScoreClampMin))
52 Записывает в FloatValueMinHandle значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UEnvQueryTest, FloatValueMin))
54 Записывает в ScoreClampMaxHandle значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UEnvQueryTest, ScoreClampMax))
55 Записывает в FloatValueMaxHandle значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UEnvQueryTest, FloatValueMax))
58 Вызывает BuildFilterTestValues()
59 Вызывает BuildScoreEquationValues()
60 Вызывает BuildScoreClampingTypeValues(true, ClampMinTypeValues)
61 Вызывает BuildScoreClampingTypeValues(false, ClampMaxTypeValues)
63 Объявляет — IDetailCategoryBuilder& TestCategory = DetailLayout.EditCategory("Test");
64 Объявляет — IDetailPropertyRow& TestPurposeRow = TestCategory.AddProperty(TestPurposeHandle);
66 Объявляет — IDetailCategoryBuilder& FilterCategory = DetailLayout.EditCategory("Filter");
68 Объявляет — IDetailPropertyRow& FilterTypeRow = FilterCategory.AddProperty(FilterTypeHandle);
69 Операция — FilterTypeRow.CustomWidget() .NameContent() [ FilterTypeHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SComboButton) .OnGetMenuContent(this, &FEnvQueryTestDetails::OnGetFilterTestContent) .ContentPadding(FMargin( 2.0f, 2.0f )) .ButtonContent() [ SNew(STextBlock) .Text(this, &FEnvQueryTestDetails::GetCurrentFilterTestDesc) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
86 Вызывает FilterTypeRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvQueryTestDetails::GetFloatFilterVisibility)))
89 Объявляет — IDetailPropertyRow& FloatValueMinRow = FilterCategory.AddProperty(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UEnvQueryTest, FloatValueMin)));
90 Вызывает FloatValueMinRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvQueryTestDetails::GetVisibilityOfFloatValueMin)))
92 Объявляет — IDetailPropertyRow& FloatValueMaxRow = FilterCategory.AddProperty(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UEnvQueryTest, FloatValueMax)));
93 Вызывает FloatValueMaxRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvQueryTestDetails::GetVisibilityOfFloatValueMax)))
95 Объявляет — IDetailPropertyRow& BoolValueRow = FilterCategory.AddProperty(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UEnvQueryTest, BoolValue)));
96 Вызывает BoolValueRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvQueryTestDetails::GetBoolValueVisibility)))
98 Объявляет — IDetailPropertyRow& MultipleContextFilterOpRow = FilterCategory.AddProperty(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UEnvQueryTest, MultipleContextFilterOp)));
99 Вызывает MultipleContextFilterOpRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvQueryTestDetails::GetVisibilityForFiltering)))
102 Объявляет — IDetailGroup& HackToEnsureFilterCategoryIsVisible = FilterCategory.AddGroup("HackForVisibility", FText::GetEmpty());
103 Вызывает HackToEnsureFilterCategoryIsVisible.HeaderRow().Visibility(EVisibility::Hidden)
106 Объявляет — IDetailCategoryBuilder& ScoreCategory = DetailLayout.EditCategory("Score");
110 Объявляет — IDetailGroup& ClampingGroup = ScoreCategory.AddGroup("Clamping", LOCTEXT("ClampingLabel", "Clamping"));
111 Операция — ClampingGroup.HeaderRow() [ SNew(STextBlock) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvQueryTestDetails::GetClampingVisibility))) .Text(FText::FromString("Clamping")) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
120 Объявляет — IDetailPropertyRow& ClampMinTypeRow = ClampingGroup.AddPropertyRow(ClampMinTypeHandle.ToSharedRef());
121 Операция — ClampMinTypeRow.CustomWidget() .NameContent() [ ClampMinTypeHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SComboButton) .OnGetMenuContent(this, &FEnvQueryTestDetails::OnGetClampMinTypeContent) .ContentPadding(FMargin( 2.0f, 2.0f )) .ButtonContent() [ SNew(STextBlock) .Text(this, &FEnvQueryTestDetails::GetClampMinTypeDesc) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
138 Вызывает ClampMinTypeRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvQueryTestDetails::GetFloatScoreVisibility)))
141 Объявляет — IDetailPropertyRow& ScoreClampMinRow = ClampingGroup.AddPropertyRow(ScoreClampMinHandle.ToSharedRef());
142 Вызывает ScoreClampMinRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvQueryTestDetails::GetVisibilityOfScoreClampMinimum)))
145 Если (FloatValueMinHandle->IsValidHandle())
147   Объявляет — IDetailPropertyRow& FloatValueMinForClampingRow = ClampingGroup.AddPropertyRow(FloatValueMinHandle.ToSharedRef());
148   Вызывает FloatValueMinForClampingRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvQueryTestDetails::GetVisibilityOfValueMinForScoreClamping)))
149   Вызывает FloatValueMinForClampingRow.ToolTip(LOCTEXT("FloatFilterMinForClampingRowToolTip", "See Filter Thresholds under the Filter tab.  Values lower than this (before clamping) cause the item to be thrown out as invalid.  Values are normalized with this value as the minimum, so items with this value will have a normalized score of 0."))
150   Вызывает FloatValueMinForClampingRow.EditCondition(TAttribute<bool>(this, &FEnvQueryTestDetails::AllowWritingToFiltersFromScore), NULL)
153 Если (ClampMaxTypeHandle->IsValidHandle())
155   Объявляет — IDetailPropertyRow& ClampMaxTypeRow = ClampingGroup.AddPropertyRow(ClampMaxTypeHandle.ToSharedRef());
156   Операция — ClampMaxTypeRow.CustomWidget() .NameContent() [ ClampMaxTypeHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SComboButton) .OnGetMenuContent(this, &FEnvQueryTestDetails::OnGetClampMaxTypeContent) .ContentPadding(FMargin( 2.0f, 2.0f )) .ButtonContent() [ SNew(STextBlock) .Text(this, &FEnvQueryTestDetails::GetClampMaxTypeDesc) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
173   Вызывает ClampMaxTypeRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvQueryTestDetails::GetFloatScoreVisibility)))
177 Если (ScoreClampMaxHandle->IsValidHandle())
179   Объявляет — IDetailPropertyRow& ScoreClampMaxRow = ClampingGroup.AddPropertyRow(ScoreClampMaxHandle.ToSharedRef());
180   Вызывает ScoreClampMaxRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvQueryTestDetails::GetVisibilityOfScoreClampMaximum)))
183 Если (FloatValueMaxHandle->IsValidHandle())
186   Объявляет — IDetailPropertyRow& FloatValueMaxForClampingRow = ClampingGroup.AddPropertyRow(FloatValueMaxHandle.ToSharedRef());
187   Вызывает FloatValueMaxForClampingRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvQueryTestDetails::GetVisibilityOfValueMaxForScoreClamping)))
188   Вызывает FloatValueMaxForClampingRow.ToolTip(LOCTEXT("FloatFilterMaxForClampingRowToolTip", "See Filter Thresholds under the Filter tab.  Values higher than this (before normalization) cause the item to be thrown out as invalid.  Values are normalized with this value as the maximum, so items with this value will have a normalized score of 1."))
189   Вызывает FloatValueMaxForClampingRow.EditCondition(TAttribute<bool>(this, &FEnvQueryTestDetails::AllowWritingToFiltersFromScore), NULL)
195 Объявляет — IDetailPropertyRow& BoolScoreTestRow = ScoreCategory.AddProperty(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UEnvQueryTest, BoolValue)));
196 Вызывает BoolScoreTestRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvQueryTestDetails::GetBoolValueVisibilityForScoring)))
197 Вызывает BoolScoreTestRow.DisplayName(LOCTEXT("BoolMatchLabel", "Bool Match"))
198 Вызывает BoolScoreTestRow.ToolTip(LOCTEXT("BoolMatchToolTip", "Boolean value to match in order to grant score of 'ScoringFactor'.  Not matching this value will not change score."))
203 Объявляет — IDetailPropertyRow& ScoreEquationTypeRow = ScoreCategory.AddProperty(ScoreEquationHandle);
204 Операция — ScoreEquationTypeRow.CustomWidget() .NameContent() .VAlign(VAlign_Top) [ ScoreEquationHandle->CreatePropertyNameWidget() ] .ValueContent().MaxDesiredWidth(600) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) [ SNew(SComboButton) .OnGetMenuContent(this, &FEnvQueryTestDetails::OnGetEquationValuesContent) .ContentPadding(FMargin( 2.0f, 2.0f )) .ButtonContent() [ SNew(STextBlock) .Text(this, &FEnvQueryTestDetails::GetEquationValuesDesc) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] +SVerticalBox::Slot() .Padding(0, 2, 0, 0) .AutoHeight() [ SNew(STextBlock) .IsEnabled(false) .Text(this, &FEnvQueryTestDetails::GetScoreEquationInfo) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] ]
237 Вызывает ScoreEquationTypeRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvQueryTestDetails::GetFloatScoreVisibility)))
239 Объявляет — IDetailPropertyRow& ScoreFactorRow = ScoreCategory.AddProperty(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UEnvQueryTest, ScoringFactor)));
240 Вызывает ScoreFactorRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvQueryTestDetails::GetScoreVisibility)))
242 Объявляет — IDetailPropertyRow& ScoreNormalizationTypeRow = ScoreCategory.AddProperty(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UEnvQueryTest, NormalizationType)));
243 Вызывает ScoreNormalizationTypeRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvQueryTestDetails::GetFloatScoreVisibility)))
245 Объявляет — IDetailPropertyRow& ScoreReferenceValueRow = ScoreCategory.AddProperty(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UEnvQueryTest, ReferenceValue)));
246 Вызывает ScoreReferenceValueRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvQueryTestDetails::GetFloatScoreVisibility)))
248 Объявляет — IDetailPropertyRow& MultipleContextScoreOpRow = ScoreCategory.AddProperty(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UEnvQueryTest, MultipleContextScoreOp)));
249 Вызывает MultipleContextScoreOpRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvQueryTestDetails::GetScoreVisibility)))
252 Объявляет — IDetailCategoryBuilder& PreviewCategory = DetailLayout.EditCategory("Preview");
253 Операция — PreviewCategory.AddCustomRow(LOCTEXT("Preview", "Preview")).WholeRowWidget [ SAssignNew(PreviewWidget, STestFunctionWidget) ]
258 Записывает в PreviewWidget->DrawTestOb значение Cast<UEnvQueryTest>(MyTest.Get())
```

<a id="sym-27528"></a>

## FEnvQueryTestDetails::BuildFilterTestValues

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 262 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void FEnvQueryTestDetails::BuildFilterTestValues()
```

AST · строки 262–283

```
264 Объявляет — UEnum* TestConditionEnum = StaticEnum<EEnvTestFilterType::Type>();
265 Вызывает check(TestConditionEnum)
267 Вызывает FilterTestValues.Reset()
269 Объявляет — const UEnvQueryTest* EditedTest = Cast<const UEnvQueryTest>(MyTest.Get());
270 Если (EditedTest)
272   Если (EditedTest->GetWorkOnFloatValues())
274     Вызывает FilterTestValues.Add(FTextIntPair(TestConditionEnum->GetDisplayNameTextByValue(EEnvTestFilterType::Minimum), EEnvTestFilterType::Minimum))
275     Вызывает FilterTestValues.Add(FTextIntPair(TestConditionEnum->GetDisplayNameTextByValue(EEnvTestFilterType::Maximum), EEnvTestFilterType::Maximum))
276     Вызывает FilterTestValues.Add(FTextIntPair(TestConditionEnum->GetDisplayNameTextByValue(EEnvTestFilterType::Range), EEnvTestFilterType::Range))
278   Иначе
280     Вызывает FilterTestValues.Add(FTextIntPair(TestConditionEnum->GetDisplayNameTextByValue(EEnvTestFilterType::Match), EEnvTestFilterType::Match))
```

<a id="sym-27529"></a>

## FEnvQueryTestDetails::BuildScoreEquationValues

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 285 · function

```
void FEnvQueryTestDetails::BuildScoreEquationValues()
```

AST · строки 285–306

```
287 Объявляет — UEnum* TestScoreEquationEnum = StaticEnum<EEnvTestScoreEquation::Type>();
288 Вызывает check(TestScoreEquationEnum)
290 Вызывает ScoreEquationValues.Reset()
293 Вызывает ScoreEquationValues.Add(FTextIntPair(TestScoreEquationEnum->GetDisplayNameTextByValue(EEnvTestScoreEquation::Constant), EEnvTestScoreEquation::Constant))
295 Объявляет — const UEnvQueryTest* EditedTest = Cast<const UEnvQueryTest>(MyTest.Get());
296 Если (EditedTest)
298   Если (EditedTest->GetWorkOnFloatValues())
300     Вызывает ScoreEquationValues.Add(FTextIntPair(TestScoreEquationEnum->GetDisplayNameTextByValue(EEnvTestScoreEquation::Linear), EEnvTestScoreEquation::Linear))
301     Вызывает ScoreEquationValues.Add(FTextIntPair(TestScoreEquationEnum->GetDisplayNameTextByValue(EEnvTestScoreEquation::Square), EEnvTestScoreEquation::Square))
302     Вызывает ScoreEquationValues.Add(FTextIntPair(TestScoreEquationEnum->GetDisplayNameTextByValue(EEnvTestScoreEquation::InverseLinear), EEnvTestScoreEquation::InverseLinear))
303     Вызывает ScoreEquationValues.Add(FTextIntPair(TestScoreEquationEnum->GetDisplayNameTextByValue(EEnvTestScoreEquation::SquareRoot), EEnvTestScoreEquation::SquareRoot))
```

<a id="sym-27530"></a>

## FEnvQueryTestDetails::OnFilterTestChange

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 308 · function

```
void FEnvQueryTestDetails::OnFilterTestChange(int32 Index)
```

AST · строки 308–312

```
310 Объявляет — const uint8 EnumValue = IntCastChecked<uint8>(Index);
311 Вызывает FilterTypeHandle->SetValue(EnumValue)
```

<a id="sym-27531"></a>

## FEnvQueryTestDetails::OnScoreEquationChange

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 314 · function

```
void FEnvQueryTestDetails::OnScoreEquationChange(int32 Index)
```

AST · строки 314–318

```
316 Объявляет — const uint8 EnumValue = IntCastChecked<uint8>(Index);
317 Вызывает ScoreEquationHandle->SetValue(EnumValue)
```

<a id="sym-27532"></a>

## FEnvQueryTestDetails::BuildScoreClampingTypeValues

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 320 · function

```
void FEnvQueryTestDetails::BuildScoreClampingTypeValues(bool bBuildMinValues,TArray<FTextIntPair> & ClampTypeValues) const
```

AST · строки 320–349

```
322 Объявляет — UEnum* ScoringNormalizationEnum = StaticEnum<EEnvQueryTestClamping::Type>();
323 Вызывает check(ScoringNormalizationEnum)
325 Вызывает ClampTypeValues.Reset()
326 Вызывает ClampTypeValues.Add(FTextIntPair(ScoringNormalizationEnum->GetDisplayNameTextByValue(EEnvQueryTestClamping::None), EEnvQueryTestClamping::None))
327 Вызывает ClampTypeValues.Add(FTextIntPair(ScoringNormalizationEnum->GetDisplayNameTextByValue(EEnvQueryTestClamping::SpecifiedValue), EEnvQueryTestClamping::SpecifiedValue))
329 Если (IsFiltering())
331   Объявляет — bool bSupportFilterThreshold = false;
332   Если (bBuildMinValues)
334     Если (UsesFilterMin())
336       Записывает в bSupportFilterThreshold значение true
339   Иначе
339     Если (UsesFilterMax())
341       Записывает в bSupportFilterThreshold значение true
344   Если (bSupportFilterThreshold)
346     Вызывает ClampTypeValues.Add(FTextIntPair(ScoringNormalizationEnum->GetDisplayNameTextByValue(EEnvQueryTestClamping::FilterThreshold), EEnvQueryTestClamping::FilterThreshold))
```

<a id="sym-27533"></a>

## FEnvQueryTestDetails::OnClampMinTestChange

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 351 · function

```
void FEnvQueryTestDetails::OnClampMinTestChange(int32 Index)
```

AST · строки 351–356

```
353 Вызывает check(ClampMinTypeHandle.IsValid())
354 Объявляет — const uint8 EnumValue = IntCastChecked<uint8>(Index);
355 Вызывает ClampMinTypeHandle->SetValue(EnumValue)
```

<a id="sym-27534"></a>

## FEnvQueryTestDetails::OnClampMaxTestChange

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 358 · function

```
void FEnvQueryTestDetails::OnClampMaxTestChange(int32 Index)
```

AST · строки 358–363

```
360 Вызывает check(ClampMaxTypeHandle.IsValid())
361 Объявляет — const uint8 EnumValue = IntCastChecked<uint8>(Index);
362 Вызывает ClampMaxTypeHandle->SetValue(EnumValue)
```

<a id="sym-27535"></a>

## FEnvQueryTestDetails::OnGetClampMinTypeContent

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 365 · function

```
TSharedRef<SWidget> FEnvQueryTestDetails::OnGetClampMinTypeContent()
```

AST · строки 365–377

```
367 Вызывает BuildScoreClampingTypeValues(true, ClampMinTypeValues)
368 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
370 Цикл — for (int32 i = 0; i < ClampMinTypeValues.Num(); i++)
372   Объявляет — FUIAction ItemAction(FExecuteAction::CreateSP(this, &FEnvQueryTestDetails::OnClampMinTestChange, ClampMinTypeValues[i].Int));
373   Вызывает MenuBuilder.AddMenuEntry(ClampMinTypeValues[i].Text, TAttribute<FText>(), FSlateIcon(), ItemAction)
376 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-27536"></a>

## FEnvQueryTestDetails::OnGetClampMaxTypeContent

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 379 · function

```
TSharedRef<SWidget> FEnvQueryTestDetails::OnGetClampMaxTypeContent()
```

AST · строки 379–391

```
381 Вызывает BuildScoreClampingTypeValues(false, ClampMaxTypeValues)
382 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
384 Цикл — for (int32 i = 0; i < ClampMaxTypeValues.Num(); i++)
386   Объявляет — FUIAction ItemAction(FExecuteAction::CreateSP(this, &FEnvQueryTestDetails::OnClampMaxTestChange, ClampMaxTypeValues[i].Int));
387   Вызывает MenuBuilder.AddMenuEntry(ClampMaxTypeValues[i].Text, TAttribute<FText>(), FSlateIcon(), ItemAction)
390 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-27537"></a>

## FEnvQueryTestDetails::GetClampMinTypeDesc

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 393 · function

```
FText FEnvQueryTestDetails::GetClampMinTypeDesc() const
```

AST · строки 393–408

```
395 Вызывает check(ClampMinTypeHandle.IsValid())
396 Объявляет — uint8 EnumValue;
397 Вызывает ClampMinTypeHandle->GetValue(EnumValue)
399 Цикл — for (int32 i = 0; i < ClampMinTypeValues.Num(); i++)
401   Если (ClampMinTypeValues[i].Int == EnumValue)
403     Возвращает ClampMinTypeValues[i].Text
407 Возвращает FText::GetEmpty()
```

<a id="sym-27538"></a>

## FEnvQueryTestDetails::GetClampMaxTypeDesc

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 410 · function

```
FText FEnvQueryTestDetails::GetClampMaxTypeDesc() const
```

AST · строки 410–425

```
412 Вызывает check(ClampMaxTypeHandle.IsValid())
413 Объявляет — uint8 EnumValue;
414 Вызывает ClampMaxTypeHandle->GetValue(EnumValue)
416 Цикл — for (int32 i = 0; i < ClampMaxTypeValues.Num(); i++)
418   Если (ClampMaxTypeValues[i].Int == EnumValue)
420     Возвращает ClampMaxTypeValues[i].Text
424 Возвращает FText::GetEmpty()
```

<a id="sym-27539"></a>

## FEnvQueryTestDetails::GetEquationValuesDesc

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 427 · function

```
FText FEnvQueryTestDetails::GetEquationValuesDesc() const
```

AST · строки 427–442

```
429 Вызывает check(ScoreEquationHandle.IsValid())
430 Объявляет — uint8 EnumValue;
431 Вызывает ScoreEquationHandle->GetValue(EnumValue)
433 Цикл — for (int32 i = 0; i < ScoreEquationValues.Num(); i++)
435   Если (ScoreEquationValues[i].Int == EnumValue)
437     Возвращает ScoreEquationValues[i].Text
441 Возвращает FText::GetEmpty()
```

<a id="sym-27540"></a>

## FEnvQueryTestDetails::OnGetFilterTestContent

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 444 · function

```
TSharedRef<SWidget> FEnvQueryTestDetails::OnGetFilterTestContent()
```

AST · строки 444–456

```
446 Вызывает BuildFilterTestValues()
447 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
449 Цикл — for (int32 i = 0; i < FilterTestValues.Num(); i++)
451   Объявляет — FUIAction ItemAction(FExecuteAction::CreateSP(this, &FEnvQueryTestDetails::OnFilterTestChange, FilterTestValues[i].Int));
452   Вызывает MenuBuilder.AddMenuEntry(FilterTestValues[i].Text, TAttribute<FText>(), FSlateIcon(), ItemAction)
455 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-27541"></a>

## FEnvQueryTestDetails::GetCurrentFilterTestDesc

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 458 · function

```
FText FEnvQueryTestDetails::GetCurrentFilterTestDesc() const
```

AST · строки 458–472

```
460 Объявляет — uint8 EnumValue;
461 Вызывает FilterTypeHandle->GetValue(EnumValue)
463 Цикл — for (int32 i = 0; i < FilterTestValues.Num(); i++)
465   Если (FilterTestValues[i].Int == EnumValue)
467     Возвращает FilterTestValues[i].Text
471 Возвращает FText::GetEmpty()
```

<a id="sym-27542"></a>

## FEnvQueryTestDetails::OnGetEquationValuesContent

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 474 · function

```
TSharedRef<SWidget> FEnvQueryTestDetails::OnGetEquationValuesContent()
```

AST · строки 474–486

```
476 Вызывает BuildScoreEquationValues()
477 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
479 Цикл — for (int32 i = 0; i < ScoreEquationValues.Num(); i++)
481   Объявляет — FUIAction ItemAction(FExecuteAction::CreateSP(this, &FEnvQueryTestDetails::OnScoreEquationChange, ScoreEquationValues[i].Int));
482   Вызывает MenuBuilder.AddMenuEntry(ScoreEquationValues[i].Text, TAttribute<FText>(), FSlateIcon(), ItemAction)
485 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-27543"></a>

## FEnvQueryTestDetails::GetScoreEquationInfo

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 488 · function

```
FText FEnvQueryTestDetails::GetScoreEquationInfo() const
```

AST · строки 488–515

```
490 Объявляет — uint8 EnumValue;
491 Вызывает ScoreEquationHandle->GetValue(EnumValue)
493 Выбор ветви — switch (EnumValue)
495   Ветка EEnvTestScoreEquation::Linear
496     Возвращает LOCTEXT("Linear","Final score = ScoringFactor * NormalizedItemValue")
498   Ветка EEnvTestScoreEquation::Square
499     Возвращает LOCTEXT("Square","Final score = ScoringFactor * (NormalizedItemValue * NormalizedItemValue)\nBias towards items with big values.")
501   Ветка EEnvTestScoreEquation::InverseLinear
502     Возвращает LOCTEXT("Inverse","Final score = ScoringFactor * (1.0 - NormalizedItemValue)\nBias towards items with values close to zero.  (Linear, but flipped from 1 to 0 rather than 0 to 1.")
504   Ветка EEnvTestScoreEquation::SquareRoot
505     Возвращает LOCTEXT("Square root", "Final score = ScoringFactor * Sqrt(NormalizedItemValue)\nNon-linearly bias towards items with big values.")
507   Ветка EEnvTestScoreEquation::Constant
508     Возвращает LOCTEXT("Constant", "Final score (for values that 'pass') = ScoringFactor\nNOTE: In this case, the score is normally EITHER the ScoringFactor value or zero.\nThe score will be zero if the Normalized Test Value is zero (or if the test value is false for a boolean query).\nOtherwise, score will be the ScoringFactor.")
510   Ветка default
511     Выходит из ближайшего цикла или switch — break;
514 Возвращает FText::GetEmpty()
```

<a id="sym-27544"></a>

## FEnvQueryTestDetails::GetVisibilityOfValueMinForScoreClamping

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 517 · function

```
EVisibility FEnvQueryTestDetails::GetVisibilityOfValueMinForScoreClamping() const
```

AST · строки 517–529

```
519 Если (GetFloatScoreVisibility() == EVisibility::Visible)
521   Объявляет — const UEnvQueryTest* MyTestOb = Cast<const UEnvQueryTest>(MyTest.Get());
522   Если ((MyTestOb != NULL) && (MyTestOb->ClampMinType == EEnvQueryTestClamping::FilterThreshold))
524     Возвращает EVisibility::Visible
528 Возвращает EVisibility::Collapsed
```

<a id="sym-27545"></a>

## FEnvQueryTestDetails::GetVisibilityOfValueMaxForScoreClamping

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 531 · function

```
EVisibility FEnvQueryTestDetails::GetVisibilityOfValueMaxForScoreClamping() const
```

AST · строки 531–543

```
533 Если (GetFloatScoreVisibility() == EVisibility::Visible)
535   Объявляет — const UEnvQueryTest* MyTestOb = Cast<const UEnvQueryTest>(MyTest.Get());
536   Если ((MyTestOb != NULL) && (MyTestOb->ClampMaxType == EEnvQueryTestClamping::FilterThreshold))
538     Возвращает EVisibility::Visible
542 Возвращает EVisibility::Collapsed
```

<a id="sym-27546"></a>

## FEnvQueryTestDetails::GetVisibilityOfScoreClampMinimum

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 545 · function

```
EVisibility FEnvQueryTestDetails::GetVisibilityOfScoreClampMinimum() const
```

AST · строки 545–557

```
547 Если (GetFloatScoreVisibility() == EVisibility::Visible)
549   Объявляет — const UEnvQueryTest* MyTestOb = Cast<const UEnvQueryTest>(MyTest.Get());
550   Если ((MyTestOb != NULL) && (MyTestOb->ClampMinType == EEnvQueryTestClamping::SpecifiedValue))
552     Возвращает EVisibility::Visible
556 Возвращает EVisibility::Collapsed
```

<a id="sym-27547"></a>

## FEnvQueryTestDetails::GetVisibilityOfScoreClampMaximum

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 559 · function

```
EVisibility FEnvQueryTestDetails::GetVisibilityOfScoreClampMaximum() const
```

AST · строки 559–571

```
561 Если (GetFloatScoreVisibility() == EVisibility::Visible)
563   Объявляет — const UEnvQueryTest* MyTestOb = Cast<const UEnvQueryTest>(MyTest.Get());
564   Если ((MyTestOb != NULL) && (MyTestOb->ClampMaxType == EEnvQueryTestClamping::SpecifiedValue))
566     Возвращает EVisibility::Visible
570 Возвращает EVisibility::Collapsed
```

<a id="sym-27548"></a>

## FEnvQueryTestDetails::GetFloatTestVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 573 · function

```
EVisibility FEnvQueryTestDetails::GetFloatTestVisibility() const
```

AST · строки 573–582

```
575 Объявляет — const UEnvQueryTest* MyTestOb = Cast<const UEnvQueryTest>(MyTest.Get());
576 Если ((MyTestOb != NULL) && MyTestOb->GetWorkOnFloatValues())
578   Возвращает EVisibility::Visible
581 Возвращает EVisibility::Collapsed
```

<a id="sym-27549"></a>

## FEnvQueryTestDetails::IsFiltering

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 584 · function

```
bool FEnvQueryTestDetails::IsFiltering() const
```

AST · строки 584–593

```
586 Объявляет — const UEnvQueryTest* MyTestOb = Cast<const UEnvQueryTest>(MyTest.Get());
587 Если (MyTestOb == NULL)
589   Возвращает false
592 Возвращает MyTestOb->IsFiltering()
```

<a id="sym-27550"></a>

## FEnvQueryTestDetails::IsScoring

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 595 · function

```
bool FEnvQueryTestDetails::IsScoring() const
```

AST · строки 595–604

```
597 Объявляет — const UEnvQueryTest* MyTestOb = Cast<const UEnvQueryTest>(MyTest.Get());
598 Если (MyTestOb == NULL)
600   Возвращает false
603 Возвращает MyTestOb->IsScoring()
```

<a id="sym-27551"></a>

## FEnvQueryTestDetails::GetFloatFilterVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 606 · function

```
EVisibility FEnvQueryTestDetails::GetFloatFilterVisibility() const
```

AST · строки 606–618

```
608 Если (IsFiltering())
610   Объявляет — const UEnvQueryTest* MyTestOb = Cast<const UEnvQueryTest>(MyTest.Get());
611   Если (MyTestOb && MyTestOb->GetWorkOnFloatValues())
613     Возвращает EVisibility::Visible
617 Возвращает EVisibility::Collapsed
```

<a id="sym-27552"></a>

## FEnvQueryTestDetails::GetScoreVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 620 · function

```
EVisibility FEnvQueryTestDetails::GetScoreVisibility() const
```

AST · строки 620–628

```
622 Если (IsScoring())
624   Возвращает EVisibility::Visible
627 Возвращает EVisibility::Collapsed
```

<a id="sym-27553"></a>

## FEnvQueryTestDetails::GetClampingVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 630 · function

```
EVisibility FEnvQueryTestDetails::GetClampingVisibility() const
```

AST · строки 630–642

```
632 Если (IsScoring())
634   Объявляет — const UEnvQueryTest* MyTestOb = Cast<const UEnvQueryTest>(MyTest.Get());
635   Если (MyTestOb && MyTestOb->GetWorkOnFloatValues())
637     Возвращает EVisibility::Visible
641 Возвращает EVisibility::Collapsed
```

<a id="sym-27554"></a>

## FEnvQueryTestDetails::GetFloatScoreVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 644 · function

```
EVisibility FEnvQueryTestDetails::GetFloatScoreVisibility() const
```

AST · строки 644–656

```
646 Если (IsScoring())
648   Объявляет — const UEnvQueryTest* MyTestOb = Cast<const UEnvQueryTest>(MyTest.Get());
649   Если (MyTestOb && MyTestOb->GetWorkOnFloatValues())
651     Возвращает EVisibility::Visible
655 Возвращает EVisibility::Collapsed
```

<a id="sym-27555"></a>

## FEnvQueryTestDetails::UsesFilterMin

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 658 · function

```
bool FEnvQueryTestDetails::UsesFilterMin() const
```

AST · строки 658–665

```
660 Объявляет — uint8 EnumValue;
661 Вызывает check(FilterTypeHandle.IsValid())
662 Вызывает FilterTypeHandle->GetValue(EnumValue)
664 Возвращает ((EnumValue == EEnvTestFilterType::Minimum) || (EnumValue == EEnvTestFilterType::Range))
```

<a id="sym-27556"></a>

## FEnvQueryTestDetails::UsesFilterMax

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 667 · function

```
bool FEnvQueryTestDetails::UsesFilterMax() const
```

AST · строки 667–674

```
669 Объявляет — uint8 EnumValue;
670 Вызывает check(FilterTypeHandle.IsValid())
671 Вызывает FilterTypeHandle->GetValue(EnumValue)
673 Возвращает ((EnumValue == EEnvTestFilterType::Maximum) || (EnumValue == EEnvTestFilterType::Range))
```

<a id="sym-27557"></a>

## FEnvQueryTestDetails::GetVisibilityOfFloatValueMin

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 676 · function

```
EVisibility FEnvQueryTestDetails::GetVisibilityOfFloatValueMin() const
```

AST · строки 676–692

```
678 Если (IsFiltering())
680   Объявляет — uint8 EnumValue;
681   Вызывает FilterTypeHandle->GetValue(EnumValue)
683   Объявляет — const UEnvQueryTest* MyTestOb = Cast<const UEnvQueryTest>(MyTest.Get());
684   Если (MyTestOb && MyTestOb->GetWorkOnFloatValues() && ((EnumValue == EEnvTestFilterType::Minimum) || (EnumValue == EEnvTestFilterType::Range)))
687     Возвращает EVisibility::Visible
691 Возвращает EVisibility::Collapsed
```

<a id="sym-27558"></a>

## FEnvQueryTestDetails::GetVisibilityOfFloatValueMax

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 694 · function

```
EVisibility FEnvQueryTestDetails::GetVisibilityOfFloatValueMax() const
```

AST · строки 694–710

```
696 Если (IsFiltering())
698   Объявляет — uint8 EnumValue;
699   Вызывает FilterTypeHandle->GetValue(EnumValue)
701   Объявляет — const UEnvQueryTest* MyTestOb = Cast<const UEnvQueryTest>(MyTest.Get());
702   Если (MyTestOb && MyTestOb->GetWorkOnFloatValues() && ((EnumValue == EEnvTestFilterType::Maximum) || (EnumValue == EEnvTestFilterType::Range)))
705     Возвращает EVisibility::Visible
709 Возвращает EVisibility::Collapsed
```

<a id="sym-27559"></a>

## FEnvQueryTestDetails::IsMatchingBoolValue

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 712 · function

```
bool FEnvQueryTestDetails::IsMatchingBoolValue() const
```

AST · строки 712–731

```
716 Объявляет — const UEnvQueryTest* MyTestOb = Cast<const UEnvQueryTest>(MyTest.Get());
717 Если (MyTestOb && !MyTestOb->GetWorkOnFloatValues())
719   Если (FilterTypeHandle.IsValid())
721     Объявляет — uint8 EnumValue;
722     Вызывает FilterTypeHandle->GetValue(EnumValue)
723     Если (EnumValue == EEnvTestFilterType::Match)
725       Возвращает true
730 Возвращает false
```

<a id="sym-27560"></a>

## FEnvQueryTestDetails::GetVisibilityForFiltering

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 732 · function

```
EVisibility FEnvQueryTestDetails::GetVisibilityForFiltering() const
```

AST · строки 732–740

```
734 Если (IsFiltering())
736   Возвращает EVisibility::Visible
739 Возвращает EVisibility::Collapsed
```

<a id="sym-27561"></a>

## FEnvQueryTestDetails::GetBoolValueVisibilityForScoring

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 742 · function

```
EVisibility FEnvQueryTestDetails::GetBoolValueVisibilityForScoring() const
```

AST · строки 742–753

```
744 Если (!IsFiltering())
746   Если (IsMatchingBoolValue())
748     Возвращает EVisibility::Visible
752 Возвращает EVisibility::Collapsed
```

<a id="sym-27562"></a>

## FEnvQueryTestDetails::GetBoolValueVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 755 · function

```
EVisibility FEnvQueryTestDetails::GetBoolValueVisibility() const
```

AST · строки 755–766

```
757 Если (IsFiltering())
759   Если (IsMatchingBoolValue())
761     Возвращает EVisibility::Visible
765 Возвращает EVisibility::Collapsed
```

<a id="sym-27563"></a>

## FEnvQueryTestDetails::GetTestPreviewVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.cpp, строка 768 · function

```
EVisibility FEnvQueryTestDetails::GetTestPreviewVisibility() const
```

AST · строки 768–777

```
770 Объявляет — const UEnvQueryTest* MyTestOb = Cast<const UEnvQueryTest>(MyTest.Get());
771 Если ((MyTestOb != NULL) && MyTestOb->GetWorkOnFloatValues())
773   Возвращает EVisibility::Visible
776 Возвращает EVisibility::Collapsed
```

<a id="sym-27564"></a>

## FEnvQueryTestDetails::MakeInstance

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 20 · prototype

```
TSharedRef<IDetailCustomization> FEnvQueryTestDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0028.md#sym-27526)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-27565"></a>

## FEnvQueryTestDetails::CustomizeDetails

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 23 · prototype

```
void FEnvQueryTestDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-27566"></a>

## FEnvQueryTestDetails::FTextIntPair::FTextIntPair

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 33 · function

```
FEnvQueryTestDetails::FTextIntPair::FTextIntPair()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-27567"></a>

## FEnvQueryTestDetails::FTextIntPair::FTextIntPair

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 34 · function

```
FEnvQueryTestDetails::FTextIntPair::FTextIntPair(FText InText,int32 InInt)
```

AST · строки 34–34

```
34 Инициализирует — : Text(InText), Int(InInt)
34 Пустое тело функции.
```

<a id="sym-27568"></a>

## FEnvQueryTestDetails::IsFiltering

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 52 · prototype

```
bool FEnvQueryTestDetails::IsFiltering() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27549)

<a id="sym-27569"></a>

## FEnvQueryTestDetails::IsScoring

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 53 · prototype

```
bool FEnvQueryTestDetails::IsScoring() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27550)

<a id="sym-27570"></a>

## FEnvQueryTestDetails::UsesFilterMin

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 55 · prototype

```
bool FEnvQueryTestDetails::UsesFilterMin() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27555)

<a id="sym-27571"></a>

## FEnvQueryTestDetails::UsesFilterMax

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 56 · prototype

```
bool FEnvQueryTestDetails::UsesFilterMax() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27556)

<a id="sym-27572"></a>

## FEnvQueryTestDetails::GetCurrentFilterTestDesc

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 58 · prototype

```
FText FEnvQueryTestDetails::GetCurrentFilterTestDesc() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27541)

<a id="sym-27573"></a>

## FEnvQueryTestDetails::GetScoreEquationInfo

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 59 · prototype

```
FText FEnvQueryTestDetails::GetScoreEquationInfo() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27543)

<a id="sym-27574"></a>

## FEnvQueryTestDetails::GetScoreVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 61 · prototype

```
EVisibility FEnvQueryTestDetails::GetScoreVisibility() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27552)

<a id="sym-27575"></a>

## FEnvQueryTestDetails::GetClampingVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 62 · prototype

```
EVisibility FEnvQueryTestDetails::GetClampingVisibility() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27553)

<a id="sym-27576"></a>

## FEnvQueryTestDetails::OnGetFilterTestContent

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 64 · prototype

```
TSharedRef<SWidget> FEnvQueryTestDetails::OnGetFilterTestContent()
```

[Разбор связанной реализации](symbols-0028.md#sym-27540)

<a id="sym-27577"></a>

## FEnvQueryTestDetails::BuildFilterTestValues

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 65 · prototype

```
void FEnvQueryTestDetails::BuildFilterTestValues()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 58](symbols-0028.md#sym-27527) · [строка 446](symbols-0028.md#sym-27540)

<a id="sym-27578"></a>

## FEnvQueryTestDetails::BuildScoreEquationValues

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 67 · prototype

```
void FEnvQueryTestDetails::BuildScoreEquationValues()
```

[Разбор связанной реализации](symbols-0028.md#sym-27529)

<a id="sym-27579"></a>

## FEnvQueryTestDetails::OnGetEquationValuesContent

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 68 · prototype

```
TSharedRef<SWidget> FEnvQueryTestDetails::OnGetEquationValuesContent()
```

[Разбор связанной реализации](symbols-0028.md#sym-27542)

<a id="sym-27580"></a>

## FEnvQueryTestDetails::GetEquationValuesDesc

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 69 · prototype

```
FText FEnvQueryTestDetails::GetEquationValuesDesc() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27539)

<a id="sym-27581"></a>

## FEnvQueryTestDetails::OnScoreEquationChange

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 70 · prototype

```
void FEnvQueryTestDetails::OnScoreEquationChange(int32 Index)
```

[Разбор связанной реализации](symbols-0028.md#sym-27531)

<a id="sym-27582"></a>

## FEnvQueryTestDetails::OnFilterTestChange

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 72 · prototype

```
void FEnvQueryTestDetails::OnFilterTestChange(int32 Index)
```

[Разбор связанной реализации](symbols-0028.md#sym-27530)

<a id="sym-27583"></a>

## FEnvQueryTestDetails::OnClampMinTestChange

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 73 · prototype

```
void FEnvQueryTestDetails::OnClampMinTestChange(int32 Index)
```

[Разбор связанной реализации](symbols-0028.md#sym-27533)

<a id="sym-27584"></a>

## FEnvQueryTestDetails::OnClampMaxTestChange

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 74 · prototype

```
void FEnvQueryTestDetails::OnClampMaxTestChange(int32 Index)
```

[Разбор связанной реализации](symbols-0028.md#sym-27534)

<a id="sym-27585"></a>

## FEnvQueryTestDetails::OnGetClampMaxTypeContent

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 76 · prototype

```
TSharedRef<SWidget> FEnvQueryTestDetails::OnGetClampMaxTypeContent()
```

[Разбор связанной реализации](symbols-0028.md#sym-27536)

<a id="sym-27586"></a>

## FEnvQueryTestDetails::GetClampMaxTypeDesc

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 77 · prototype

```
FText FEnvQueryTestDetails::GetClampMaxTypeDesc() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27538)

<a id="sym-27587"></a>

## FEnvQueryTestDetails::OnGetClampMinTypeContent

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 79 · prototype

```
TSharedRef<SWidget> FEnvQueryTestDetails::OnGetClampMinTypeContent()
```

[Разбор связанной реализации](symbols-0028.md#sym-27535)

<a id="sym-27588"></a>

## FEnvQueryTestDetails::GetClampMinTypeDesc

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 80 · prototype

```
FText FEnvQueryTestDetails::GetClampMinTypeDesc() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27537)

<a id="sym-27589"></a>

## FEnvQueryTestDetails::IsMatchingBoolValue

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 82 · prototype

```
bool FEnvQueryTestDetails::IsMatchingBoolValue() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27559)

<a id="sym-27590"></a>

## FEnvQueryTestDetails::GetFloatTestVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 85 · prototype

```
EVisibility FEnvQueryTestDetails::GetFloatTestVisibility() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27548)

Комментарий исходника

```
Is this a float test at all?
```

<a id="sym-27591"></a>

## FEnvQueryTestDetails::GetFloatFilterVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 88 · prototype

```
EVisibility FEnvQueryTestDetails::GetFloatFilterVisibility() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27551)

Комментарий исходника

```
Is this a float test that is filtering?
```

<a id="sym-27592"></a>

## FEnvQueryTestDetails::GetFloatScoreVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 91 · prototype

```
EVisibility FEnvQueryTestDetails::GetFloatScoreVisibility() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27554)

Комментарий исходника

```
Is this a float test that is scoring?
```

<a id="sym-27593"></a>

## FEnvQueryTestDetails::GetTestPreviewVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 93 · prototype

```
EVisibility FEnvQueryTestDetails::GetTestPreviewVisibility() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27563)

<a id="sym-27594"></a>

## FEnvQueryTestDetails::GetVisibilityOfFloatValueMin

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 94 · prototype

```
EVisibility FEnvQueryTestDetails::GetVisibilityOfFloatValueMin() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27557)

<a id="sym-27595"></a>

## FEnvQueryTestDetails::GetVisibilityOfFloatValueMax

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 95 · prototype

```
EVisibility FEnvQueryTestDetails::GetVisibilityOfFloatValueMax() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27558)

<a id="sym-27596"></a>

## FEnvQueryTestDetails::GetVisibilityOfValueMinForScoreClamping

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 96 · prototype

```
EVisibility FEnvQueryTestDetails::GetVisibilityOfValueMinForScoreClamping() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27544)

<a id="sym-27597"></a>

## FEnvQueryTestDetails::GetVisibilityOfValueMaxForScoreClamping

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 97 · prototype

```
EVisibility FEnvQueryTestDetails::GetVisibilityOfValueMaxForScoreClamping() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27545)

<a id="sym-27598"></a>

## FEnvQueryTestDetails::GetVisibilityForFiltering

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 98 · prototype

```
EVisibility FEnvQueryTestDetails::GetVisibilityForFiltering() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27560)

<a id="sym-27599"></a>

## FEnvQueryTestDetails::GetBoolValueVisibilityForScoring

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 99 · prototype

```
EVisibility FEnvQueryTestDetails::GetBoolValueVisibilityForScoring() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27561)

<a id="sym-27600"></a>

## FEnvQueryTestDetails::GetBoolValueVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 100 · prototype

```
EVisibility FEnvQueryTestDetails::GetBoolValueVisibility() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27562)

<a id="sym-27601"></a>

## FEnvQueryTestDetails::GetVisibilityOfScoreClampMinimum

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 101 · prototype

```
EVisibility FEnvQueryTestDetails::GetVisibilityOfScoreClampMinimum() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27546)

<a id="sym-27602"></a>

## FEnvQueryTestDetails::GetVisibilityOfScoreClampMaximum

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 102 · prototype

```
EVisibility FEnvQueryTestDetails::GetVisibilityOfScoreClampMaximum() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27547)

<a id="sym-27603"></a>

## FEnvQueryTestDetails::BuildScoreClampingTypeValues

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 104 · prototype

```
void FEnvQueryTestDetails::BuildScoreClampingTypeValues(bool bBuildMinValues,TArray<FTextIntPair> & ClampTypeValues) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27532)

<a id="sym-27604"></a>

## FEnvQueryTestDetails::UpdateTestFunctionPreview

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 106 · prototype

```
void FEnvQueryTestDetails::UpdateTestFunctionPreview() const
```

Реализация для этой записи пока не установлена.

<a id="sym-27605"></a>

## FEnvQueryTestDetails::FillEquationSamples

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 107 · prototype

```
void FEnvQueryTestDetails::FillEquationSamples(uint8 EquationType,bool bInversed,TArray<float> & Samples) const
```

Реализация для этой записи пока не установлена.

<a id="sym-27606"></a>

## FEnvQueryTestDetails::AllowWritingToFiltersFromScore

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvQueryTestDetails.h, строка 120 · function

```
bool FEnvQueryTestDetails::AllowWritingToFiltersFromScore() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 120–120

```
120 Возвращает false
```

<a id="sym-27607"></a>

## FEnvTraceDataCustomization::MakeInstance

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.cpp, строка 14 · function

```
TSharedRef<IPropertyTypeCustomization> FEnvTraceDataCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FEnvTraceDataCustomization . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает MakeShareable( new FEnvTraceDataCustomization )
```

<a id="sym-27608"></a>

## FEnvTraceDataCustomization::CustomizeHeader

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.cpp, строка 20 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FEnvTraceDataCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 20–40

```
22 Операция — HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &FEnvTraceDataCustomization::GetShortDescription) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
34 Записывает в PropTraceMode значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnvTraceData,TraceMode))
35 Записывает в PropTraceShape значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnvTraceData,TraceShape))
36 Записывает в PropTraceChannel значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnvTraceData, TraceChannel))
37 Записывает в PropTraceChannelSerialized значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnvTraceData, SerializedChannel))
38 Записывает в PropTraceProfileName значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnvTraceData, TraceProfileName))
39 Вызывает CacheTraceModes(StructPropertyHandle)
```

<a id="sym-27609"></a>

## FEnvTraceDataCustomization::CustomizeChildren

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.cpp, строка 42 · function

```
void FEnvTraceDataCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 42–115

```
44 Если (TraceModes.Num() > 1)
46   Операция — StructBuilder.AddCustomRow(LOCTEXT("TraceMode", "Trace Mode")) .NameContent() [ PropTraceMode->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SComboButton) .OnGetMenuContent(this, &FEnvTraceDataCustomization::OnGetTraceModeContent) .ContentPadding(FMargin( 2.0f, 2.0f )) .ButtonContent() [ SNew(STextBlock) .Text(this, &FEnvTraceDataCustomization::GetCurrentTraceModeDesc) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
66 Объявляет — TSharedPtr<IPropertyHandle> PropNavFilter = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnvTraceData,NavigationFilter));
67 Вызывает StructBuilder.AddProperty(PropNavFilter.ToSharedRef()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvTraceDataCustomization::GetNavigationVisibility)))
71 Вызывает PropTraceChannel->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FEnvTraceDataCustomization::OnTraceChannelChanged))
72 Вызывает StructBuilder.AddProperty(PropTraceChannel.ToSharedRef()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvTraceDataCustomization::GetGeometryByChannelVisibility)))
75 Вызывает StructBuilder.AddProperty(PropTraceShape.ToSharedRef()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvTraceDataCustomization::GetGeometryVisibility)))
78 Вызывает StructBuilder.AddProperty(PropTraceProfileName.ToSharedRef()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvTraceDataCustomization::GetGeometryByProfileVisibility)))
82 Объявляет — TSharedPtr<IPropertyHandle> PropExtX = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnvTraceData,ExtentX));
83 Вызывает StructBuilder.AddProperty(PropExtX.ToSharedRef()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvTraceDataCustomization::GetExtentX)))
86 Объявляет — TSharedPtr<IPropertyHandle> PropExtY = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnvTraceData,ExtentY));
87 Вызывает StructBuilder.AddProperty(PropExtY.ToSharedRef()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvTraceDataCustomization::GetExtentY)))
90 Объявляет — TSharedPtr<IPropertyHandle> PropExtZ = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnvTraceData,ExtentZ));
91 Вызывает StructBuilder.AddProperty(PropExtZ.ToSharedRef()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvTraceDataCustomization::GetExtentZ)))
95 Объявляет — TSharedPtr<IPropertyHandle> PropHeightDown = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnvTraceData,ProjectDown));
96 Вызывает StructBuilder.AddProperty(PropHeightDown.ToSharedRef()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvTraceDataCustomization::GetProjectionVisibility)))
99 Объявляет — TSharedPtr<IPropertyHandle> PropHeightUp = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnvTraceData,ProjectUp));
100 Вызывает StructBuilder.AddProperty(PropHeightUp.ToSharedRef()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvTraceDataCustomization::GetProjectionVisibility)))
104 Объявляет — TSharedPtr<IPropertyHandle> PropPostProjectionVerticalOffset = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnvTraceData, PostProjectionVerticalOffset));
105 Вызывает StructBuilder.AddProperty(PropPostProjectionVerticalOffset.ToSharedRef()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvTraceDataCustomization::GetProjectionVisibility)))
108 Объявляет — TSharedPtr<IPropertyHandle> PropTraceComplex = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnvTraceData,bTraceComplex));
109 Вызывает StructBuilder.AddProperty(PropTraceComplex.ToSharedRef()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvTraceDataCustomization::GetGeometryVisibility)))
112 Объявляет — TSharedPtr<IPropertyHandle> PropOnlyBlocking = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnvTraceData,bOnlyBlockingHits));
113 Вызывает StructBuilder.AddProperty(PropOnlyBlocking.ToSharedRef()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FEnvTraceDataCustomization::GetGeometryVisibility)))
```

<a id="sym-27610"></a>

## FEnvTraceDataCustomization::CacheTraceModes

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.cpp, строка 118 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void FEnvTraceDataCustomization::CacheTraceModes(TSharedRef<class IPropertyHandle> StructPropertyHandle)
```

AST · строки 118–158

```
120 Объявляет — TSharedPtr<IPropertyHandle> PropCanNavMesh = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnvTraceData, bCanTraceOnNavMesh));
121 Объявляет — TSharedPtr<IPropertyHandle> PropCanGeometry = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnvTraceData, bCanTraceOnGeometry));
122 Объявляет — TSharedPtr<IPropertyHandle> PropCanDisable = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnvTraceData, bCanDisableTrace));
123 Объявляет — TSharedPtr<IPropertyHandle> PropCanProject = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnvTraceData, bCanProjectDown));
125 Объявляет — bool bCanNavMesh = false;
126 Объявляет — bool bCanGeometry = false;
127 Объявляет — bool bCanDisable = false;
128 Записывает в bCanShowProjection значение false
129 Вызывает PropCanNavMesh->GetValue(bCanNavMesh)
130 Вызывает PropCanGeometry->GetValue(bCanGeometry)
131 Вызывает PropCanDisable->GetValue(bCanDisable)
132 Вызывает PropCanProject->GetValue(bCanShowProjection)
134 Объявляет — static UEnum* TraceModeEnum = StaticEnum<EEnvQueryTrace::Type>();
135 Вызывает check(TraceModeEnum)
137 Вызывает TraceModes.Reset()
138 Если (bCanDisable)
140   Вызывает TraceModes.Add(FTextIntPair(TraceModeEnum->GetDisplayNameTextByValue(EEnvQueryTrace::None), EEnvQueryTrace::None))
142 Если (bCanNavMesh)
144   Вызывает TraceModes.Add(FTextIntPair(TraceModeEnum->GetDisplayNameTextByValue(EEnvQueryTrace::Navigation), EEnvQueryTrace::Navigation))
146 Если (bCanGeometry)
148   Вызывает TraceModes.Add(FTextIntPair(TraceModeEnum->GetDisplayNameTextByValue(EEnvQueryTrace::GeometryByChannel), EEnvQueryTrace::GeometryByChannel))
149   Вызывает TraceModes.Add(FTextIntPair(TraceModeEnum->GetDisplayNameTextByValue(EEnvQueryTrace::GeometryByProfile), EEnvQueryTrace::GeometryByProfile))
151 Если (bCanGeometry && bCanNavMesh && !bCanShowProjection)
153   Вызывает TraceModes.Add(FTextIntPair(TraceModeEnum->GetDisplayNameTextByValue(EEnvQueryTrace::NavigationOverLedges), EEnvQueryTrace::NavigationOverLedges))
156 Записывает в ActiveMode значение EEnvQueryTrace::None
157 Вызывает PropTraceMode->GetValue(ActiveMode)
```

<a id="sym-27611"></a>

## FEnvTraceDataCustomization::OnTraceChannelChanged

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.cpp, строка 160 · function

```
void FEnvTraceDataCustomization::OnTraceChannelChanged()
```

AST · строки 160–172

```
162 Объявляет — uint8 TraceChannelValue;
163 Объявляет — FPropertyAccess::Result Result = PropTraceChannel->GetValue(TraceChannelValue);
164 Если (Result == FPropertyAccess::Success)
166   Объявляет — ETraceTypeQuery TraceTypeValue = (ETraceTypeQuery)TraceChannelValue;
167   Объявляет — ECollisionChannel CollisionChannelValue = UEngineTypes::ConvertToCollisionChannel(TraceTypeValue);
169   Объявляет — uint8 SerializedChannelValue = IntCastChecked<uint8>((int)CollisionChannelValue);
170   Вызывает PropTraceChannelSerialized->SetValue(SerializedChannelValue)
```

<a id="sym-27612"></a>

## FEnvTraceDataCustomization::OnTraceModeChanged

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.cpp, строка 174 · function

```
void FEnvTraceDataCustomization::OnTraceModeChanged(int32 Index)
```

AST · строки 174–178

```
176 Записывает в ActiveMode значение IntCastChecked<uint8>(Index)
177 Вызывает PropTraceMode->SetValue(ActiveMode)
```

<a id="sym-27613"></a>

## FEnvTraceDataCustomization::OnGetTraceModeContent

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.cpp, строка 180 · function

```
TSharedRef<SWidget> FEnvTraceDataCustomization::OnGetTraceModeContent()
```

AST · строки 180–191

```
182 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
184 Цикл — for (int32 i = 0; i < TraceModes.Num(); i++)
186   Объявляет — FUIAction ItemAction( FExecuteAction::CreateSP( this, &FEnvTraceDataCustomization::OnTraceModeChanged, TraceModes[i].Int ) );
187   Вызывает MenuBuilder.AddMenuEntry( TraceModes[i].Text, TAttribute<FText>(), FSlateIcon(), ItemAction)
190 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-27614"></a>

## FEnvTraceDataCustomization::GetCurrentTraceModeDesc

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.cpp, строка 193 · function

```
FText FEnvTraceDataCustomization::GetCurrentTraceModeDesc() const
```

AST · строки 193–204

```
195 Цикл — for (int32 i = 0; i < TraceModes.Num(); i++)
197   Если (TraceModes[i].Int == ActiveMode)
199     Возвращает TraceModes[i].Text
203 Возвращает FText::GetEmpty()
```

<a id="sym-27615"></a>

## FEnvTraceDataCustomization::GetShortDescription

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.cpp, строка 206 · function

```
FText FEnvTraceDataCustomization::GetShortDescription() const
```

AST · строки 206–236

```
208 Объявляет — FText Desc = FText::GetEmpty();
210 Выбор ветви — switch (ActiveMode)
212   Ветка EEnvQueryTrace::GeometryByChannel
213     Записывает в Desc значение LOCTEXT("TraceGeomByChannel","geometry trace by channel")
214     Выходит из ближайшего цикла или switch — break;
216   Ветка EEnvQueryTrace::GeometryByProfile
217     Записывает в Desc значение LOCTEXT("TraceGeomByProfile", "geometry trace by profile")
218     Выходит из ближайшего цикла или switch — break;
220   Ветка EEnvQueryTrace::Navigation
221     Записывает в Desc значение LOCTEXT("TraceNav","navmesh trace")
222     Выходит из ближайшего цикла или switch — break;
224   Ветка EEnvQueryTrace::NavigationOverLedges
225     Записывает в Desc значение LOCTEXT("TraceNavAndGeo", "navmesh trace, ignore hitting ledges")
226     Выходит из ближайшего цикла или switch — break;
228   Ветка EEnvQueryTrace::None
229     Записывает в Desc значение LOCTEXT("TraceNone","trace disabled")
230     Выходит из ближайшего цикла или switch — break;
232   Ветка default
232     Выходит из ближайшего цикла или switch — break;
235 Возвращает Desc
```

<a id="sym-27616"></a>

## FEnvTraceDataCustomization::GetGeometryByChannelVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.cpp, строка 238 · function

```
EVisibility FEnvTraceDataCustomization::GetGeometryByChannelVisibility() const
```

AST · строки 238–241

```
240 Возвращает (ActiveMode == EEnvQueryTrace::GeometryByChannel || ActiveMode == EEnvQueryTrace::NavigationOverLedges) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-27617"></a>

## FEnvTraceDataCustomization::GetGeometryByProfileVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.cpp, строка 243 · function

```
EVisibility FEnvTraceDataCustomization::GetGeometryByProfileVisibility() const
```

AST · строки 243–246

```
245 Возвращает (ActiveMode == EEnvQueryTrace::GeometryByProfile) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-27618"></a>

## FEnvTraceDataCustomization::GetGeometryVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.cpp, строка 248 · function

```
EVisibility FEnvTraceDataCustomization::GetGeometryVisibility() const
```

AST · строки 248–251

```
250 Возвращает (ActiveMode == EEnvQueryTrace::GeometryByChannel || ActiveMode == EEnvQueryTrace::GeometryByProfile || ActiveMode == EEnvQueryTrace::NavigationOverLedges) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-27619"></a>

## FEnvTraceDataCustomization::GetNavigationVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.cpp, строка 253 · function

```
EVisibility FEnvTraceDataCustomization::GetNavigationVisibility() const
```

AST · строки 253–256

```
255 Возвращает (ActiveMode == EEnvQueryTrace::Navigation || ActiveMode == EEnvQueryTrace::NavigationOverLedges) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-27620"></a>

## FEnvTraceDataCustomization::GetProjectionVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.cpp, строка 258 · function

```
EVisibility FEnvTraceDataCustomization::GetProjectionVisibility() const
```

AST · строки 258–261

```
260 Возвращает (ActiveMode != EEnvQueryTrace::None) && bCanShowProjection ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-27621"></a>

## FEnvTraceDataCustomization::GetExtentX

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.cpp, строка 263 · function

```
EVisibility FEnvTraceDataCustomization::GetExtentX() const
```

AST · строки 263–279

```
265 Если (ActiveMode == EEnvQueryTrace::Navigation || (ActiveMode == EEnvQueryTrace::NavigationOverLedges && bCanShowProjection == false))
268   Возвращает EVisibility::Visible
270 Иначе
270   Если (ActiveMode == EEnvQueryTrace::GeometryByChannel || ActiveMode == EEnvQueryTrace::GeometryByProfile)
272     Объявляет — uint8 EnumValue;
273     Вызывает PropTraceShape->GetValue(EnumValue)
275     Возвращает (EnumValue != EEnvTraceShape::Line) ? EVisibility::Visible : EVisibility::Collapsed
278 Возвращает EVisibility::Collapsed
```

<a id="sym-27622"></a>

## FEnvTraceDataCustomization::GetExtentY

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.cpp, строка 281 · function

```
EVisibility FEnvTraceDataCustomization::GetExtentY() const
```

AST · строки 281–292

```
283 Если (ActiveMode == EEnvQueryTrace::GeometryByChannel || ActiveMode == EEnvQueryTrace::GeometryByProfile || (ActiveMode == EEnvQueryTrace::NavigationOverLedges && bCanShowProjection == false))
285   Объявляет — uint8 EnumValue;
286   Вызывает PropTraceShape->GetValue(EnumValue)
288   Возвращает (EnumValue == EEnvTraceShape::Box) ? EVisibility::Visible : EVisibility::Collapsed
291 Возвращает EVisibility::Collapsed
```

<a id="sym-27623"></a>

## FEnvTraceDataCustomization::GetExtentZ

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.cpp, строка 294 · function

```
EVisibility FEnvTraceDataCustomization::GetExtentZ() const
```

AST · строки 294–305

```
296 Если (ActiveMode == EEnvQueryTrace::GeometryByChannel || ActiveMode == EEnvQueryTrace::GeometryByProfile || (ActiveMode == EEnvQueryTrace::NavigationOverLedges && bCanShowProjection == false))
298   Объявляет — uint8 EnumValue;
299   Вызывает PropTraceShape->GetValue(EnumValue)
301   Возвращает (EnumValue == EEnvTraceShape::Box || EnumValue == EEnvTraceShape::Capsule) ? EVisibility::Visible : EVisibility::Collapsed
304 Возвращает EVisibility::Collapsed
```

<a id="sym-27624"></a>

## FEnvTraceDataCustomization::MakeInstance

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.h, строка 16 · prototype

```
TSharedRef<IPropertyTypeCustomization> FEnvTraceDataCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0028.md#sym-27607)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-27625"></a>

## FEnvTraceDataCustomization::CustomizeHeader

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.h, строка 19 · prototype

```
void FEnvTraceDataCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

Комментарий исходника

```
~ Begin IPropertyTypeCustomization Interface
```

<a id="sym-27626"></a>

## FEnvTraceDataCustomization::CustomizeChildren

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.h, строка 20 · prototype

```
void FEnvTraceDataCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0028.md#sym-27609)

<a id="sym-27627"></a>

## FEnvTraceDataCustomization::CacheTraceModes

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.h, строка 25 · prototype

```
void FEnvTraceDataCustomization::CacheTraceModes(TSharedRef<class IPropertyHandle> StructPropertyHandle)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 39](symbols-0028.md#sym-27608)

<a id="sym-27628"></a>

## FEnvTraceDataCustomization::FTextIntPair::FTextIntPair

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.h, строка 33 · function

```
FEnvTraceDataCustomization::FTextIntPair::FTextIntPair()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-27629"></a>

## FEnvTraceDataCustomization::FTextIntPair::FTextIntPair

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.h, строка 34 · function

```
FEnvTraceDataCustomization::FTextIntPair::FTextIntPair(FText InText,int32 InInt)
```

AST · строки 34–34

```
34 Инициализирует — : Text(InText), Int(InInt)
34 Пустое тело функции.
```

<a id="sym-27630"></a>

## FEnvTraceDataCustomization::OnTraceChannelChanged

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.h, строка 46 · prototype

```
void FEnvTraceDataCustomization::OnTraceChannelChanged()
```

[Разбор связанной реализации](symbols-0028.md#sym-27611)

<a id="sym-27631"></a>

## FEnvTraceDataCustomization::OnTraceProfileChanged

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.h, строка 47 · prototype

```
void FEnvTraceDataCustomization::OnTraceProfileChanged()
```

Реализация для этой записи пока не установлена.

<a id="sym-27632"></a>

## FEnvTraceDataCustomization::OnTraceModeChanged

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.h, строка 48 · prototype

```
void FEnvTraceDataCustomization::OnTraceModeChanged(int32 Index)
```

[Разбор связанной реализации](symbols-0028.md#sym-27612)

<a id="sym-27633"></a>

## FEnvTraceDataCustomization::OnGetTraceModeContent

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.h, строка 49 · prototype

```
TSharedRef<SWidget> FEnvTraceDataCustomization::OnGetTraceModeContent()
```

[Разбор связанной реализации](symbols-0028.md#sym-27613)

<a id="sym-27634"></a>

## FEnvTraceDataCustomization::GetCurrentTraceModeDesc

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.h, строка 50 · prototype

```
FText FEnvTraceDataCustomization::GetCurrentTraceModeDesc() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27614)

<a id="sym-27635"></a>

## FEnvTraceDataCustomization::GetShortDescription

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.h, строка 51 · prototype

```
FText FEnvTraceDataCustomization::GetShortDescription() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27615)

<a id="sym-27636"></a>

## FEnvTraceDataCustomization::GetGeometryByChannelVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.h, строка 53 · prototype

```
EVisibility FEnvTraceDataCustomization::GetGeometryByChannelVisibility() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27616)

<a id="sym-27637"></a>

## FEnvTraceDataCustomization::GetGeometryByProfileVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.h, строка 54 · prototype

```
EVisibility FEnvTraceDataCustomization::GetGeometryByProfileVisibility() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27617)

<a id="sym-27638"></a>

## FEnvTraceDataCustomization::GetGeometryVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.h, строка 55 · prototype

```
EVisibility FEnvTraceDataCustomization::GetGeometryVisibility() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27618)

<a id="sym-27639"></a>

## FEnvTraceDataCustomization::GetNavigationVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.h, строка 56 · prototype

```
EVisibility FEnvTraceDataCustomization::GetNavigationVisibility() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27619)

<a id="sym-27640"></a>

## FEnvTraceDataCustomization::GetProjectionVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.h, строка 57 · prototype

```
EVisibility FEnvTraceDataCustomization::GetProjectionVisibility() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27620)

<a id="sym-27641"></a>

## FEnvTraceDataCustomization::GetExtentX

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.h, строка 58 · prototype

```
EVisibility FEnvTraceDataCustomization::GetExtentX() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27621)

<a id="sym-27642"></a>

## FEnvTraceDataCustomization::GetExtentY

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.h, строка 59 · prototype

```
EVisibility FEnvTraceDataCustomization::GetExtentY() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27622)

<a id="sym-27643"></a>

## FEnvTraceDataCustomization::GetExtentZ

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/DetailCustomizations/EnvTraceDataCustomization.h, строка 60 · prototype

```
EVisibility FEnvTraceDataCustomization::GetExtentZ() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27623)

<a id="sym-27644"></a>

## UEdGraphSchema_EnvironmentQuery::UEdGraphSchema_EnvironmentQuery

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EdGraphSchema_EnvironmentQuery.cpp, строка 19 · function

```
UEdGraphSchema_EnvironmentQuery::UEdGraphSchema_EnvironmentQuery(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–22

```
20 Инициализирует — : Super(ObjectInitializer)
21 Пустое тело функции.
```

<a id="sym-27645"></a>

## UEdGraphSchema_EnvironmentQuery::CreateDefaultNodesForGraph

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EdGraphSchema_EnvironmentQuery.cpp, строка 24 · function

```
void UEdGraphSchema_EnvironmentQuery::CreateDefaultNodesForGraph(UEdGraph & Graph) const
```

AST · строки 24–30

```
26 Объявляет — FGraphNodeCreator<UEnvironmentQueryGraphNode_Root> NodeCreator(Graph);
27 Объявляет — UEnvironmentQueryGraphNode_Root* MyNode = NodeCreator.CreateNode();
28 Вызывает NodeCreator.Finalize()
29 Вызывает SetNodeMetaData(MyNode, FNodeMetadata::DefaultGraphNode)
```

<a id="sym-27646"></a>

## UEdGraphSchema_EnvironmentQuery::GetGraphContextActions

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EdGraphSchema_EnvironmentQuery.cpp, строка 32 · function

```
void UEdGraphSchema_EnvironmentQuery::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

AST · строки 32–59

```
34 Объявляет — UEnvironmentQueryGraphNode* ParentGraphNode = ContextMenuBuilder.FromPin ? Cast<UEnvironmentQueryGraphNode>(ContextMenuBuilder.FromPin->GetOuter()) : NULL;
35 Если (ParentGraphNode && !ParentGraphNode->IsA(UEnvironmentQueryGraphNode_Root::StaticClass()))
37   Завершает вызов без значения
40 Объявляет — FEnvironmentQueryEditorModule& EditorModule = FModuleManager::GetModuleChecked<FEnvironmentQueryEditorModule>(TEXT("EnvironmentQueryEditor"));
41 Объявляет — FGraphNodeClassHelper* ClassCache = EditorModule.GetClassCache().Get();
43 Объявляет — TArray<FGraphNodeClassData> NodeClasses;
44 Вызывает ClassCache->GatherClasses(UEnvQueryGenerator::StaticClass(), NodeClasses)
46 Объявляет — FCategorizedGraphActionListBuilder GeneratorsBuilder(TEXT("Generators"));
47 Перебор — for (const auto& NodeClass : NodeClasses)
49   Объявляет — const FText NodeTypeName = FText::FromString(FName::NameToDisplayString(NodeClass.ToString(), false));
51   Объявляет — UEnvironmentQueryGraphNode_Option* OpNode = NewObject<UEnvironmentQueryGraphNode_Option>(ContextMenuBuilder.OwnerOfTemporaries);
52   Записывает в OpNode->ClassData значение NodeClass
54   Объявляет — TSharedPtr<FAISchemaAction_NewNode> AddOpAction = AddNewNodeAction(GeneratorsBuilder, NodeClass.GetCategory(), NodeTypeName, FText::GetEmpty());
55   Записывает в AddOpAction->NodeTemplate значение OpNode
58 Вызывает ContextMenuBuilder.Append(GeneratorsBuilder)
```

<a id="sym-27647"></a>

## UEdGraphSchema_EnvironmentQuery::GetSubNodeClasses

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EdGraphSchema_EnvironmentQuery.cpp, строка 61 · function

```
void UEdGraphSchema_EnvironmentQuery::GetSubNodeClasses(int32 SubNodeFlags,TArray<FGraphNodeClassData> & ClassData,UClass * & GraphNodeClass) const
```

AST · строки 61–68

```
63 Объявляет — FEnvironmentQueryEditorModule& EditorModule = FModuleManager::GetModuleChecked<FEnvironmentQueryEditorModule>(TEXT("EnvironmentQueryEditor"));
64 Объявляет — FGraphNodeClassHelper* ClassCache = EditorModule.GetClassCache().Get();
66 Вызывает ClassCache->GatherClasses(UEnvQueryTest::StaticClass(), ClassData)
67 Записывает в GraphNodeClass значение UEnvironmentQueryGraphNode_Test::StaticClass()
```

<a id="sym-27648"></a>

## UEdGraphSchema_EnvironmentQuery::CanCreateConnection

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EdGraphSchema_EnvironmentQuery.cpp, строка 70 · function

```
const FPinConnectionResponse UEdGraphSchema_EnvironmentQuery::CanCreateConnection(const UEdGraphPin * PinA,const UEdGraphPin * PinB) const
```

AST · строки 70–109

```
73 Если (PinA->GetOwningNode() == PinB->GetOwningNode())
75   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT("Both are on the same node"))
78 Если ((PinA->Direction == EGPD_Input && PinA->LinkedTo.Num()>0) || (PinB->Direction == EGPD_Input && PinB->LinkedTo.Num()>0))
81   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT(""))
85 Объявляет — bool bDirectionsOK = false;
87 Если ((PinA->Direction == EGPD_Input) && (PinB->Direction == EGPD_Output))
89   Записывает в bDirectionsOK значение true
91 Иначе
91   Если ((PinB->Direction == EGPD_Input) && (PinA->Direction == EGPD_Output))
93     Записывает в bDirectionsOK значение true
96 Если (bDirectionsOK)
98   Если ( (PinA->Direction == EGPD_Input && PinA->LinkedTo.Num()>0) || (PinB->Direction == EGPD_Input && PinB->LinkedTo.Num()>0))
100     Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT("Already connected with other"))
103 Иначе
105   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT(""))
108 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE, TEXT(""))
```

<a id="sym-27649"></a>

## UEdGraphSchema_EnvironmentQuery::CanMergeNodes

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EdGraphSchema_EnvironmentQuery.cpp, строка 111 · function

```
const FPinConnectionResponse UEdGraphSchema_EnvironmentQuery::CanMergeNodes(const UEdGraphNode * NodeA,const UEdGraphNode * NodeB) const
```

AST · строки 111–130

```
114 Если (NodeA == NodeB)
116   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT("Both are the same node"))
119 Объявляет — const bool bNodeAIsTest = NodeA->IsA(UEnvironmentQueryGraphNode_Test::StaticClass());
120 Объявляет — const bool bNodeAIsOption = NodeA->IsA(UEnvironmentQueryGraphNode_Option::StaticClass());
121 Объявляет — const bool bNodeBIsTest = NodeB->IsA(UEnvironmentQueryGraphNode_Test::StaticClass());
122 Объявляет — const bool bNodeBIsOption = NodeB->IsA(UEnvironmentQueryGraphNode_Option::StaticClass());
124 Если (bNodeAIsTest && (bNodeBIsOption || bNodeBIsTest))
126   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE, TEXT(""))
129 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT(""))
```

<a id="sym-27650"></a>

## FEnvQueryCommands::FEnvQueryCommands

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.cpp, строка 43 · function

```
FEnvQueryCommands::FEnvQueryCommands()
```

AST · строки 43–45

```
43 Инициализирует — : TCommands<FEnvQueryCommands>("EnvQueryEditor.Profiler", LOCTEXT("Profiler", "Profiler"), NAME_None, FAppStyle::GetAppStyleSetName())
44 Пустое тело функции.
```

<a id="sym-27651"></a>

## FEnvQueryCommands::RegisterCommands

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.cpp, строка 51 · function

```
void FEnvQueryCommands::RegisterCommands()
```

AST · строки 51–55

```
53 Вызывает UI_COMMAND(LoadStats, "Load Stats", "Load EQS Profiler stats", EUserInterfaceActionType::Button, FInputChord())
54 Вызывает UI_COMMAND(SaveStats, "Save Stats", "Save EQS Profiler stats", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-27652"></a>

## FEnvironmentQueryEditor::RegisterTabSpawners

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.cpp, строка 58 · function

```
void FEnvironmentQueryEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 58–79

```
60 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_EnvironmentQueryEditor", "Environment Query Editor"))
61 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
63 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
65 Вызывает InTabManager->RegisterTabSpawner( EQSUpdateGraphTabId, FOnSpawnTab::CreateSP(this, &FEnvironmentQueryEditor::SpawnTab_UpdateGraph) ) .SetDisplayName( NSLOCTEXT("EnvironmentQueryEditor", "Graph", "Graph") ) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x"))
70 Вызывает InTabManager->RegisterTabSpawner( EQSPropertiesTabId, FOnSpawnTab::CreateSP(this, &FEnvironmentQueryEditor::SpawnTab_Properties) ) .SetDisplayName( NSLOCTEXT("EnvironmentQueryEditor", "PropertiesTab", "Details" ) ) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
75 Вызывает InTabManager->RegisterTabSpawner(EQSProfilerTabId, FOnSpawnTab::CreateSP(this, &FEnvironmentQueryEditor::SpawnTab_Profiler)) .SetDisplayName(NSLOCTEXT("EnvironmentQueryEditor", "ProfilerTab", "Profiler")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Profiler.EventGraph.ExpandHotPath"))
```

<a id="sym-27653"></a>

## FEnvironmentQueryEditor::UnregisterTabSpawners

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.cpp, строка 81 · function

```
void FEnvironmentQueryEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 81–88

```
83 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
85 Вызывает InTabManager->UnregisterTabSpawner(EQSPropertiesTabId)
86 Вызывает InTabManager->UnregisterTabSpawner(EQSUpdateGraphTabId)
87 Вызывает InTabManager->UnregisterTabSpawner(EQSProfilerTabId)
```

<a id="sym-27654"></a>

## FEnvironmentQueryEditor::InitEnvironmentQueryEditor

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.cpp, строка 90 · function

```
void FEnvironmentQueryEditor::InitEnvironmentQueryEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UEnvQuery * InScript)
```

AST · строки 90–139

```
92 Записывает в Query значение InScript
93 Вызывает check(Query != NULL)
95 Объявляет — TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout( "Standalone_EnvironmentQuery_Layout_v2" ) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) ->AddTab( EQSUpdateGraphTabId, ETabState::OpenedTab ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab( EQSPropertiesTabId, ETabState::OpenedTab ) ->AddTab( EQSProfilerTabId, ETabState::OpenedTab) ->SetForegroundTab(EQSPropertiesTabId) ) ) );
119 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
120 Объявляет — const bool bCreateDefaultToolbar = true;
121 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, FEnvironmentQueryEditorModule::EnvironmentQueryEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, Query )
123 Объявляет — FEnvironmentQueryEditorModule& EnvironmentQueryEditorModule = FModuleManager::LoadModuleChecked<FEnvironmentQueryEditorModule>( "EnvironmentQueryEditor" );
124 Вызывает AddMenuExtender(EnvironmentQueryEditorModule.GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
125 Вызывает AddToolbarExtender(EnvironmentQueryEditorModule.GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
127 Вызывает BindCommands()
128 Вызывает ExtendToolbar()
129 Вызывает RegenerateMenusAndToolbars()
132 Объявляет — TSharedPtr<SGraphEditor> UpdateGraphEditor = UpdateGraphEdPtr.Pin();
133 Если (UpdateGraphEditor.IsValid() && UpdateGraphEditor->GetCurrentGraph() != NULL)
136   Объявляет — UEnvironmentQueryGraph* EQSGraph = Cast<UEnvironmentQueryGraph>(UpdateGraphEditor->GetCurrentGraph());
137   Вызывает EQSGraph->UpdateAsset()
```

<a id="sym-27655"></a>

## FEnvironmentQueryEditor::GetToolkitFName

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.cpp, строка 141 · function

```
FName FEnvironmentQueryEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "Environment Query". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает FName("Environment Query")
```

<a id="sym-27656"></a>

## FEnvironmentQueryEditor::GetBaseToolkitName

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.cpp, строка 146 · function

```
FText FEnvironmentQueryEditor::GetBaseToolkitName() const
```

Возвращает результат NSLOCTEXT с аргументами "EnvironmentQueryEditor", "AppLabel", "EnvironmentQuery". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает NSLOCTEXT("EnvironmentQueryEditor", "AppLabel", "EnvironmentQuery")
```

<a id="sym-27657"></a>

## FEnvironmentQueryEditor::GetWorldCentricTabPrefix

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.cpp, строка 151 · function

```
FString FEnvironmentQueryEditor::GetWorldCentricTabPrefix() const
```

AST · строки 151–154

```
153 Возвращает NSLOCTEXT("EnvironmentQueryEditor", "WorldCentricTabPrefix", "EnvironmentQuery ").ToString()
```

<a id="sym-27658"></a>

## FEnvironmentQueryEditor::GetWorldCentricTabColorScale

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.cpp, строка 157 · function

```
FLinearColor FEnvironmentQueryEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами  0.0f, 0.0f, 0.2f, 0.5f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает FLinearColor( 0.0f, 0.0f, 0.2f, 0.5f )
```

<a id="sym-27659"></a>

## FEnvironmentQueryEditor::CreateGraphEditorWidget

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.cpp, строка 164 · function

```
TSharedRef<SGraphEditor> FEnvironmentQueryEditor::CreateGraphEditorWidget(UEdGraph * InGraph)
```

AST · строки 164–201

```
166 Вызывает check(InGraph != NULL)
169 Объявляет — FGraphAppearanceInfo AppearanceInfo;
170 Записывает в AppearanceInfo.CornerText значение NSLOCTEXT("EnvironmentQueryEditor", "AppearanceCornerText", "ENVIRONMENT QUERY")
172 Объявляет — SGraphEditor::FGraphEditorEvents InEvents;
173 Записывает в InEvents.OnSelectionChanged значение SGraphEditor::FOnSelectionChanged::CreateSP(this, &FEnvironmentQueryEditor::OnSelectedNodesChanged)
175 Вызывает CreateCommandList()
178 Объявляет — TSharedRef<SWidget> TitleBarWidget = SNew(SBorder) .BorderImage( FAppStyle::GetBrush( TEXT("Graph.TitleBackground") ) ) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .FillWidth(1.f) [ SNew(STextBlock) .Text(NSLOCTEXT("EnvironmentQueryEditor", "TheQueryGraphLabel", "Query Graph")) .TextStyle( FAppStyle::Get(), TEXT("GraphBreadcrumbButtonText") ) ] ];
195 Возвращает SNew(SGraphEditor) .AdditionalCommands(GraphEditorCommands) .Appearance(AppearanceInfo) .TitleBar(TitleBarWidget) .GraphToEdit(InGraph) .GraphEvents(InEvents)
```

<a id="sym-27660"></a>

## FEnvironmentQueryEditor::SpawnTab_UpdateGraph

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.cpp, строка 204 · function

```
TSharedRef<SDockTab> FEnvironmentQueryEditor::SpawnTab_UpdateGraph(const FSpawnTabArgs & Args)
```

AST · строки 204–235

```
206 Вызывает check( Args.GetTabId().TabType == EQSUpdateGraphTabId )
207 Объявляет — UEnvironmentQueryGraph* MyGraph = Cast<UEnvironmentQueryGraph>(Query->EdGraph);
208 Если (Query->EdGraph == NULL)
210   Записывает в MyGraph значение NewObject<UEnvironmentQueryGraph>(Query, NAME_None, RF_Transactional)
211   Записывает в Query->EdGraph значение MyGraph
214   Объявляет — const UEdGraphSchema* Schema = Query->EdGraph->GetSchema();
215   Вызывает Schema->CreateDefaultNodesForGraph(*Query->EdGraph)
217   Вызывает MyGraph->OnCreated()
219 Иначе
221   Вызывает MyGraph->OnLoaded()
224 Вызывает MyGraph->Initialize()
226 Объявляет — TSharedRef<SGraphEditor> UpdateGraphEditor = CreateGraphEditorWidget(Query->EdGraph);
227 Записывает в UpdateGraphEdPtr значение UpdateGraphEditor
229 Возвращает SNew(SDockTab) .Label( NSLOCTEXT("EnvironmentQueryEditor", "UpdateGraph", "Update Graph") ) .TabColorScale( GetTabColorScale() ) [ UpdateGraphEditor ]
```

<a id="sym-27661"></a>

## FEnvironmentQueryEditor::SpawnTab_Properties

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.cpp, строка 237 · function

```
TSharedRef<SDockTab> FEnvironmentQueryEditor::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

AST · строки 237–250

```
239 Вызывает check( Args.GetTabId() == EQSPropertiesTabId )
241 Вызывает CreateInternalWidgets()
243 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(NSLOCTEXT("EnvironmentQueryEditor", "PropertiesTab", "Details")) [ DetailsView.ToSharedRef() ];
249 Возвращает SpawnedTab
```

<a id="sym-27662"></a>

## FEnvironmentQueryEditor::SpawnTab_Profiler

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.cpp, строка 252 · function

```
TSharedRef<SDockTab> FEnvironmentQueryEditor::SpawnTab_Profiler(const FSpawnTabArgs & Args)
```

AST · строки 252–267

```
254 Вызывает check(Args.GetTabId() == EQSProfilerTabId)
256 Записывает в ProfilerView значение SNew(SEnvQueryProfiler) .OwnerQueryName(Query ? Query->GetFName() : NAME_None) .OnDataChanged(FSimpleDelegate::CreateSP(this, &FEnvironmentQueryEditor::OnStatsDataChange))
260 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(NSLOCTEXT("EnvironmentQueryEditor", "ProfilerTab", "Profiler")) [ ProfilerView.ToSharedRef() ];
266 Возвращает SpawnedTab
```

<a id="sym-27663"></a>

## FEnvironmentQueryEditor::OnSelectedNodesChanged

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.cpp, строка 269 · function

```
void FEnvironmentQueryEditor::OnSelectedNodesChanged(const TSet<class UObject * > & NewSelection)
```

AST · строки 269–317

```
271 Объявляет — TArray<UObject*> Selection;
273 Если (NewSelection.Num())
275   Цикл — for(TSet<class UObject*>::TConstIterator SetIt(NewSelection);SetIt;++SetIt)
277     Объявляет — UEnvironmentQueryGraphNode* GraphNode = Cast<UEnvironmentQueryGraphNode>(*SetIt);
278     Если (GraphNode)
280       Если (GraphNode->IsA(UEnvironmentQueryGraphNode_Root::StaticClass()))
282         Вызывает Selection.Add(GraphNode)
284       Иначе
284         Если (GraphNode->IsA(UEnvironmentQueryGraphNode_Option::StaticClass()))
286           Объявляет — UEnvQueryOption* QueryOption = Cast<UEnvQueryOption>(GraphNode->NodeInstance);
287           Если (QueryOption)
289             Вызывает Selection.Add(QueryOption->Generator)
292         Иначе
294           Вызывает Selection.Add(GraphNode->NodeInstance)
300 Объявляет — TSharedPtr<FTabManager> TabManagerPtr = GetTabManager();
301 Если (TabManagerPtr)
303   Вызывает TabManagerPtr->TryInvokeTab(EQSPropertiesTabId)
306 Если (DetailsView)
308   Если (Selection.Num() == 1)
310     Вызывает DetailsView->SetObjects(Selection)
312   Иначе
314     Вызывает DetailsView->SetObject(NULL)
```

<a id="sym-27664"></a>

## FEnvironmentQueryEditor::CreateInternalWidgets

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.cpp, строка 319 · function

```
void FEnvironmentQueryEditor::CreateInternalWidgets()
```

AST · строки 319–327

```
321 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>( "PropertyEditor" );
322 Объявляет — FDetailsViewArgs DetailsViewArgs;
323 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
324 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView( DetailsViewArgs )
325 Вызывает DetailsView->SetObject( nullptr )
326 Вызывает DetailsView->OnFinishedChangingProperties().AddSP(this, &FEnvironmentQueryEditor::OnFinishedChangingProperties)
```

<a id="sym-27665"></a>

## FEnvironmentQueryEditor::SaveAsset_Execute

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.cpp, строка 329 · function

```
void FEnvironmentQueryEditor::SaveAsset_Execute()
```

AST · строки 329–341

```
332 Объявляет — TSharedPtr<SGraphEditor> UpdateGraphEditor = UpdateGraphEdPtr.Pin();
333 Если (UpdateGraphEditor.IsValid() && UpdateGraphEditor->GetCurrentGraph() != NULL)
336   Объявляет — UEnvironmentQueryGraph* EdGraph = Cast<UEnvironmentQueryGraph>(UpdateGraphEditor->GetCurrentGraph());
337   Вызывает EdGraph->UpdateAsset()
340 Вызывает IEnvironmentQueryEditor::SaveAsset_Execute()
```

<a id="sym-27666"></a>

## FEnvironmentQueryEditor::BindCommands

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.cpp, строка 343 · function

```
void FEnvironmentQueryEditor::BindCommands()
```

AST · строки 343–354

```
345 Вызывает FEnvQueryCommands::Register()
347 Вызывает ToolkitCommands->MapAction(FEnvQueryCommands::Get().LoadStats, FExecuteAction::CreateSP(this, &FEnvironmentQueryEditor::OnLoadStats) )
351 Вызывает ToolkitCommands->MapAction(FEnvQueryCommands::Get().SaveStats, FExecuteAction::CreateSP(this, &FEnvironmentQueryEditor::OnSaveStats) )
```

<a id="sym-27667"></a>

## FEnvironmentQueryEditor::ExtendToolbar

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.cpp, строка 356 · function

```
void FEnvironmentQueryEditor::ExtendToolbar()
```

AST · строки 356–380

```
358 Операция — struct Local { static void FillToolbar(FToolBarBuilder& ToolbarBuilder) { ToolbarBuilder.BeginSection("Profiler"); { ToolbarBuilder.AddToolBarButton(FEnvQueryCommands::Get().LoadStats); ToolbarBuilder.AddToolBarButton(FEnvQueryCommands::Get().SaveStats); } ToolbarBuilder.EndSection(); } }
371 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
372 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, ToolkitCommands, FToolBarExtensionDelegate::CreateStatic(&Local::FillToolbar) )
379 Вызывает AddToolbarExtender(ToolbarExtender)
```

<a id="sym-27668"></a>

## FEnvironmentQueryEditor::ExtendToolbar::Local::FillToolbar

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.cpp, строка 360 · function

```
void FEnvironmentQueryEditor::ExtendToolbar::Local::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 360–368

```
362 Вызывает ToolbarBuilder.BeginSection("Profiler")
364 Вызывает ToolbarBuilder.AddToolBarButton(FEnvQueryCommands::Get().LoadStats)
365 Вызывает ToolbarBuilder.AddToolBarButton(FEnvQueryCommands::Get().SaveStats)
367 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-27669"></a>

## FEnvironmentQueryEditor::OnSaveStats

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.cpp, строка 382 · function

```
void FEnvironmentQueryEditor::OnSaveStats()
```

AST · строки 382–407

```
384 Объявляет — TArray<FString> SaveFilenames;
385 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
386 Объявляет — bool bSaved = false;
387 Если (DesktopPlatform)
389   Объявляет — const FString DefaultBrowsePath = FPaths::ProjectLogDir();
390   Записывает в bSaved значение DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("StatsSaveTitle", "Save EQS stats").ToString(), DefaultBrowsePath, TEXT(""), FEnvironmentQueryHelper::SaveFileTypes, EFileDialogFlags::None, SaveFilenames )
401 Ветка препроцессора — #if USE_EQS_DEBUGGER
402   Если (bSaved && SaveFilenames.Num() > 0 && SaveFilenames[0].IsEmpty() == false)
404     Вызывает FEQSDebugger::SaveStats(SaveFilenames[0])
```

<a id="sym-27670"></a>

## FEnvironmentQueryEditor::OnLoadStats

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.cpp, строка 409 · function

```
void FEnvironmentQueryEditor::OnLoadStats()
```

AST · строки 409–439

```
411 Объявляет — TArray<FString> OpenFilenames;
412 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
413 Объявляет — bool bOpened = false;
414 Если (DesktopPlatform)
416   Объявляет — const FString DefaultBrowsePath = FPaths::ProjectLogDir();
417   Записывает в bOpened значение DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("StatsLoadTitle", "Load EQS stats").ToString(), DefaultBrowsePath, TEXT(""), FEnvironmentQueryHelper::LoadFileTypes, EFileDialogFlags::None, OpenFilenames )
428 Ветка препроцессора — #if USE_EQS_DEBUGGER
429   Если (bOpened && OpenFilenames.Num() > 0 && OpenFilenames[0].IsEmpty() == false)
431     Вызывает FEQSDebugger::LoadStats(OpenFilenames[0])
433     Если (ProfilerView.IsValid())
435       Вызывает ProfilerView->ForceUpdate()
```

<a id="sym-27671"></a>

## FEnvironmentQueryEditor::OnFinishedChangingProperties

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.cpp, строка 441 · function

```
void FEnvironmentQueryEditor::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 441–461

```
443 Если (PropertyChangedEvent.Property)
445   Объявляет — FGraphPanelSelectionSet CurrentSelection = GetSelectedNodes();
446   Если (CurrentSelection.Num() == 1)
448     Цикл — for (FGraphPanelSelectionSet::TConstIterator It(CurrentSelection); It; ++It)
450       Объявляет — UEnvironmentQueryGraphNode_Test* TestNode = Cast<UEnvironmentQueryGraphNode_Test>(*It);
451       Объявляет — UEnvironmentQueryGraphNode_Option* ParentNode = TestNode ? Cast<UEnvironmentQueryGraphNode_Option>(TestNode->ParentNode) : nullptr;
453       Если (ParentNode)
455         Вызывает ParentNode->CalculateWeights()
456         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-27672"></a>

## FEnvironmentQueryEditor::OnStatsDataChange

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.cpp, строка 463 · function

```
void FEnvironmentQueryEditor::OnStatsDataChange()
```

AST · строки 463–482

```
465 Объявляет — TSharedPtr<SGraphEditor> UpdateGraphEditor = UpdateGraphEdPtr.Pin();
466 Объявляет — UEnvironmentQueryGraph* EdGraph = UpdateGraphEditor.IsValid() ? Cast<UEnvironmentQueryGraph>(UpdateGraphEditor->GetCurrentGraph()) : nullptr;
467 Если (EdGraph)
470   Вызывает EdGraph->ResetProfilerStats()
472   Ветка препроцессора — #if USE_EQS_DEBUGGER
473     Объявляет — const bool bShowOverlay = ProfilerView.IsValid() && (ProfilerView->GetShowDetailsState() == ECheckBoxState::Checked);
474     Объявляет — const FEQSDebugger::FStatsInfo* StatsInfo = bShowOverlay ? UEnvQueryManager::DebuggerStats.Find(ProfilerView->GetCurrentQueryKey()) : nullptr;
476     Если (StatsInfo && StatsInfo->TotalAvgCount)
478       Вызывает EdGraph->StoreProfilerStats(*StatsInfo)
```

<a id="sym-27673"></a>

## FEnvironmentQueryEditor::RegisterTabSpawners

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.h, строка 20 · prototype

```
void FEnvironmentQueryEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0028.md#sym-27652)

<a id="sym-27674"></a>

## FEnvironmentQueryEditor::UnregisterTabSpawners

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.h, строка 21 · prototype

```
void FEnvironmentQueryEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0028.md#sym-27653)

<a id="sym-27675"></a>

## FEnvironmentQueryEditor::InitEnvironmentQueryEditor

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.h, строка 23 · prototype

```
void FEnvironmentQueryEditor::InitEnvironmentQueryEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UEnvQuery * Script)
```

[Разбор связанной реализации](symbols-0028.md#sym-27654)

<a id="sym-27676"></a>

## FEnvironmentQueryEditor::GetToolkitFName

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.h, строка 26 · prototype

```
FName FEnvironmentQueryEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27655)

Комментарий исходника

```
~ Begin IToolkit Interface
```

<a id="sym-27677"></a>

## FEnvironmentQueryEditor::GetBaseToolkitName

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.h, строка 27 · prototype

```
FText FEnvironmentQueryEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27656)

<a id="sym-27678"></a>

## FEnvironmentQueryEditor::GetWorldCentricTabPrefix

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.h, строка 28 · prototype

```
FString FEnvironmentQueryEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27657)

<a id="sym-27679"></a>

## FEnvironmentQueryEditor::GetWorldCentricTabColorScale

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.h, строка 29 · prototype

```
FLinearColor FEnvironmentQueryEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27658)

<a id="sym-27680"></a>

## FEnvironmentQueryEditor::OnFinishedChangingProperties

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.h, строка 32 · prototype

```
void FEnvironmentQueryEditor::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0028.md#sym-27671)

<a id="sym-27681"></a>

## FEnvironmentQueryEditor::OnStatsDataChange

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.h, строка 33 · prototype

```
void FEnvironmentQueryEditor::OnStatsDataChange()
```

[Разбор связанной реализации](symbols-0028.md#sym-27672)

<a id="sym-27682"></a>

## FEnvironmentQueryEditor::SaveAsset_Execute

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.h, строка 37 · prototype

```
void FEnvironmentQueryEditor::SaveAsset_Execute()
```

[Разбор связанной реализации](symbols-0028.md#sym-27665)

Комментарий исходника

```
Called when "Save" is clicked for this asset
```

<a id="sym-27683"></a>

## FEnvironmentQueryEditor::ExtendToolbar

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.h, строка 38 · prototype

```
void FEnvironmentQueryEditor::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0028.md#sym-27667)

<a id="sym-27684"></a>

## FEnvironmentQueryEditor::BindCommands

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.h, строка 39 · prototype

```
void FEnvironmentQueryEditor::BindCommands()
```

[Разбор связанной реализации](symbols-0028.md#sym-27666)

<a id="sym-27685"></a>

## FEnvironmentQueryEditor::OnLoadStats

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.h, строка 41 · prototype

```
void FEnvironmentQueryEditor::OnLoadStats()
```

[Разбор связанной реализации](symbols-0028.md#sym-27670)

<a id="sym-27686"></a>

## FEnvironmentQueryEditor::OnSaveStats

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.h, строка 42 · prototype

```
void FEnvironmentQueryEditor::OnSaveStats()
```

[Разбор связанной реализации](symbols-0028.md#sym-27669)

<a id="sym-27687"></a>

## FEnvironmentQueryEditor::CreateGraphEditorWidget

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.h, строка 46 · prototype

```
TSharedRef<class SGraphEditor> FEnvironmentQueryEditor::CreateGraphEditorWidget(UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-0028.md#sym-27659)

Комментарий исходника

```
Create widget for graph editing
```

<a id="sym-27688"></a>

## FEnvironmentQueryEditor::CreateInternalWidgets

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.h, строка 49 · prototype

```
void FEnvironmentQueryEditor::CreateInternalWidgets()
```

[Разбор связанной реализации](symbols-0028.md#sym-27664)

Комментарий исходника

```
Creates all internal widgets for the tabs to point at
```

<a id="sym-27689"></a>

## FEnvironmentQueryEditor::OnSelectedNodesChanged

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.h, строка 52 · prototype

```
void FEnvironmentQueryEditor::OnSelectedNodesChanged(const TSet<class UObject * > & NewSelection)
```

[Разбор связанной реализации](symbols-0028.md#sym-27663)

Комментарий исходника

```
Called when the selection changes in the GraphEditor
```

<a id="sym-27690"></a>

## FEnvironmentQueryEditor::SpawnTab_UpdateGraph

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.h, строка 55 · prototype

```
TSharedRef<SDockTab> FEnvironmentQueryEditor::SpawnTab_UpdateGraph(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0028.md#sym-27660)

Комментарий исходника

```
Spawns the tab with the update graph inside
```

<a id="sym-27691"></a>

## FEnvironmentQueryEditor::SpawnTab_Properties

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.h, строка 56 · prototype

```
TSharedRef<SDockTab> FEnvironmentQueryEditor::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0028.md#sym-27661)

<a id="sym-27692"></a>

## FEnvironmentQueryEditor::SpawnTab_Profiler

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditor.h, строка 57 · prototype

```
TSharedRef<SDockTab> FEnvironmentQueryEditor::SpawnTab_Profiler(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0028.md#sym-27662)

<a id="sym-27693"></a>

## IMPLEMENT_MODULE

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditorModule.cpp, строка 19 · prototype

```
IMPLEMENT_MODULE(FEnvironmentQueryEditorModule,EnvironmentQueryEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-27694"></a>

## DEFINE_LOG_CATEGORY

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditorModule.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY(LogEnvironmentQueryEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-27695"></a>

## FGraphPanelNodeFactory_EnvironmentQuery::CreateNode

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditorModule.cpp, строка 26 · function

```
TSharedPtr<class SGraphNode> FGraphPanelNodeFactory_EnvironmentQuery::CreateNode(UEdGraphNode * Node) const
```

AST · строки 26–34

```
28 Если (UEnvironmentQueryGraphNode* EnvQueryNode = Cast<UEnvironmentQueryGraphNode>(Node))
30   Возвращает SNew(SGraphNode_EnvironmentQuery, EnvQueryNode)
33 Возвращает NULL
```

<a id="sym-27696"></a>

## FEnvironmentQueryEditorModule::StartupModule

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditorModule.cpp, строка 39 · function

```
void FEnvironmentQueryEditorModule::StartupModule()
```

AST · строки 39–53

```
41 Записывает в MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
42 Записывает в ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
44 Записывает в GraphPanelNodeFactory_EnvironmentQuery значение MakeShareable( new FGraphPanelNodeFactory_EnvironmentQuery() )
45 Вызывает FEdGraphUtilities::RegisterVisualNodeFactory(GraphPanelNodeFactory_EnvironmentQuery)
48 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
49 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( "EnvDirection", FOnGetPropertyTypeCustomizationInstance::CreateStatic( &FEnvDirectionCustomization::MakeInstance ) )
50 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( "EnvTraceData", FOnGetPropertyTypeCustomizationInstance::CreateStatic( &FEnvTraceDataCustomization::MakeInstance ) )
51 Вызывает PropertyModule.RegisterCustomClassLayout( "EnvQueryTest", FOnGetDetailCustomizationInstance::CreateStatic( &FEnvQueryTestDetails::MakeInstance ) )
52 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-27697"></a>

## FEnvironmentQueryEditorModule::ShutdownModule

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditorModule.cpp, строка 56 · function

```
void FEnvironmentQueryEditorModule::ShutdownModule()
```

AST · строки 56–83

```
58 Если (!UObjectInitialized())
60   Завершает вызов без значения
63 Вызывает ClassCache.Reset()
64 Вызывает MenuExtensibilityManager.Reset()
65 Вызывает ToolBarExtensibilityManager.Reset()
67 Если ( GraphPanelNodeFactory_EnvironmentQuery.IsValid() )
69   Вызывает FEdGraphUtilities::UnregisterVisualNodeFactory(GraphPanelNodeFactory_EnvironmentQuery)
70   Вызывает GraphPanelNodeFactory_EnvironmentQuery.Reset()
74 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
76   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
77   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout( "EnvDirection" )
78   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout( "EnvTraceData" )
80   Вызывает PropertyModule.UnregisterCustomClassLayout( "EnvQueryTest" )
81   Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-27698"></a>

## FEnvironmentQueryEditorModule::CreateEnvironmentQueryEditor

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryEditorModule.cpp, строка 86 · function

```
TSharedRef<IEnvironmentQueryEditor> FEnvironmentQueryEditorModule::CreateEnvironmentQueryEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UEnvQuery * Query)
```

AST · строки 86–98

```
88 Если (!ClassCache.IsValid())
90   Записывает в ClassCache значение MakeShareable(new FGraphNodeClassHelper(UEnvQueryNode::StaticClass()))
91   Вызывает FGraphNodeClassHelper::AddObservedBlueprintClasses(UEnvQueryGenerator_BlueprintBase::StaticClass())
92   Вызывает ClassCache->UpdateAvailableBlueprintClasses()
95 Объявляет — TSharedRef< FEnvironmentQueryEditor > NewEnvironmentQueryEditor( new FEnvironmentQueryEditor() );
96 Вызывает NewEnvironmentQueryEditor->InitEnvironmentQueryEditor(Mode, InitToolkitHost, Query)
97 Возвращает NewEnvironmentQueryEditor
```

<a id="sym-27699"></a>

## UEnvironmentQueryFactory::UEnvironmentQueryFactory

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryFactory.cpp, строка 8 · function

```
UEnvironmentQueryFactory::UEnvironmentQueryFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–14

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в SupportedClass значение UEnvQuery::StaticClass()
12 Записывает в bEditAfterNew значение true
13 Записывает в bCreateNew значение true
```

<a id="sym-27700"></a>

## UEnvironmentQueryFactory::FactoryCreateNew

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryFactory.cpp, строка 16 · function

```
UObject * UEnvironmentQueryFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 16–20

```
18 Вызывает check(Class->IsChildOf(UEnvQuery::StaticClass()))
19 Возвращает NewObject<UEnvQuery>(InParent, Class, Name, Flags)
```

<a id="sym-27701"></a>

## UEnvironmentQueryFactory::CanCreateNew

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryFactory.cpp, строка 22 · function

```
bool UEnvironmentQueryFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–26

```
25 Возвращает true
```

<a id="sym-27702"></a>

## UEnvironmentQueryGraph::UEnvironmentQueryGraph

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraph.cpp, строка 27 · function

```
UEnvironmentQueryGraph::UEnvironmentQueryGraph(const FObjectInitializer & ObjectInitializer)
```

AST · строки 27–30

```
27 Инициализирует — : Super(ObjectInitializer)
29 Записывает в Schema значение UEdGraphSchema_EnvironmentQuery::StaticClass()
```

<a id="sym-27703"></a>

## FCompareNodeXLocation::operator ()

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraph.cpp, строка 34 · function

```
bool FCompareNodeXLocation::operator ()(const UEdGraphPin & A,const UEdGraphPin & B) const
```

AST · строки 34–37

```
36 Возвращает A.GetOwningNode()->NodePosX < B.GetOwningNode()->NodePosX
```

<a id="sym-27704"></a>

## UEnvironmentQueryGraph::UpdateAsset

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraph.cpp, строка 40 · function

```
void UEnvironmentQueryGraph::UpdateAsset(int32 UpdateFlags)
```

AST · строки 40–166

```
42 Если (IsLocked())
44   Завершает вызов без значения
48 Объявляет — UEnvironmentQueryGraphNode_Root* RootNode = NULL;
49 Цикл — for (int32 Idx = 0; Idx < Nodes.Num(); Idx++)
51   Записывает в RootNode значение Cast<UEnvironmentQueryGraphNode_Root>(Nodes[Idx])
52   Если (RootNode != NULL)
54     Выходит из ближайшего цикла или switch — break;
58 Объявляет — UEnvQuery* Query = Cast<UEnvQuery>(GetOuter());
59 Вызывает Query->GetOptionsMutable().Reset()
60 Если (RootNode && RootNode->Pins.Num() > 0 && RootNode->Pins[0]->LinkedTo.Num() > 0)
62   Объявляет — UEdGraphPin* MyPin = RootNode->Pins[0];
65   Вызывает MyPin->LinkedTo.Sort(FCompareNodeXLocation())
67   Цикл — for (int32 Idx = 0; Idx < MyPin->LinkedTo.Num(); Idx++)
69     Объявляет — UEnvironmentQueryGraphNode_Option* OptionNode = Cast<UEnvironmentQueryGraphNode_Option>(MyPin->LinkedTo[Idx]->GetOwningNode());
70     Если (OptionNode)
72       Вызывает OptionNode->UpdateNodeData()
74       Объявляет — UEnvQueryOption* OptionInstance = Cast<UEnvQueryOption>(OptionNode->NodeInstance);
75       Если (OptionInstance && OptionInstance->Generator)
77         Вызывает OptionInstance->Tests.Reset()
79         Цикл — for (int32 TestIdx = 0; TestIdx < OptionNode->SubNodes.Num(); TestIdx++)
81           Объявляет — UAIGraphNode* SubNode = OptionNode->SubNodes[TestIdx];
82           Если (SubNode == nullptr)
84             Переходит к следующей итерации — continue;
87           Записывает в SubNode->ParentNode значение OptionNode
89           Объявляет — UEnvironmentQueryGraphNode_Test* TestNode = Cast<UEnvironmentQueryGraphNode_Test>(SubNode);
90           Если (TestNode && TestNode->bTestEnabled)
92             Объявляет — UEnvQueryTest* TestInstance = Cast<UEnvQueryTest>(TestNode->NodeInstance);
93             Если (TestInstance)
95               Записывает в TestInstance->TestOrder значение TestIdx
96               Вызывает OptionInstance->Tests.Add(TestInstance)
101         Вызывает Query->GetOptionsMutable().Add(OptionInstance)
105       Если (OptionInstance && OptionInstance->Generator == nullptr)
107         Объявляет — FString DebugMessage = FString::Printf(TEXT("[%s] UpdateAsset found option instance [pin:%d] without a generator! tests:%d"), FPlatformTime::StrTimestamp(), Idx, OptionNode->SubNodes.Num());
110         Вызывает RootNode->LogDebugMessage(DebugMessage)
112       Иначе
112         Если (OptionInstance == nullptr)
114           Объявляет — FString DebugMessage = FString::Printf(TEXT("[%s] UpdateAsset found option node [pin:%d] without an instance! tests:%d"), FPlatformTime::StrTimestamp(), Idx, OptionNode->SubNodes.Num());
117           Вызывает RootNode->LogDebugMessage(DebugMessage)
124 Вызывает RemoveOrphanedNodes()
127 Если (RootNode)
129   Цикл — for (int32 Idx = 0; Idx < Nodes.Num(); Idx++)
131     Объявляет — UEnvironmentQueryGraphNode_Option* OptionNode = Cast<UEnvironmentQueryGraphNode_Option>(Nodes[Idx]);
132     Если (OptionNode)
134       Объявляет — UEnvQueryOption* OptionInstance = Cast<UEnvQueryOption>(OptionNode->NodeInstance);
135       Если (OptionNode->NodeInstance == nullptr || OptionInstance == nullptr || OptionInstance->HasAnyFlags(RF_Transient))
137         Объявляет — FString DebugMessage = FString::Printf(TEXT("[%s] found corrupted node after RemoveOrphanedNodes! type:instance option:%s instance:%d transient:%d tests:%d"), FPlatformTime::StrTimestamp(), *GetNameSafe(OptionNode), OptionNode->NodeInstance ? (OptionInstance ? 1 : -1) : 0, OptionNode->NodeInstance ? (OptionNode->HasAnyFlags(RF_Transient) ? 1 : 0) : -1, OptionNode->SubNodes.Num());
144         Вызывает RootNode->LogDebugError(DebugMessage)
147       Если (OptionInstance && (OptionInstance->Generator == nullptr || OptionInstance->Generator->HasAnyFlags(RF_Transient)))
149         Объявляет — FString DebugMessage = FString::Printf(TEXT("[%s] found corrupted node after RemoveOrphanedNodes! type:generator option:%s instance:%d transient:%d tests:%d"), FPlatformTime::StrTimestamp(), *GetNameSafe(OptionNode), OptionNode->NodeInstance ? 1 : 0, OptionNode->NodeInstance ? (OptionNode->HasAnyFlags(RF_Transient) ? 1 : 0) : -1, OptionNode->SubNodes.Num());
156         Вызывает RootNode->LogDebugError(DebugMessage)
163 Ветка препроцессора — #if USE_EQS_DEBUGGER
164   Вызывает UEnvQueryManager::NotifyAssetUpdate(Query)
```

<a id="sym-27705"></a>

## UEnvironmentQueryGraph::Initialize

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraph.cpp, строка 168 · function

```
void UEnvironmentQueryGraph::Initialize()
```

AST · строки 168–176

```
170 Вызывает Super::Initialize()
172 Вызывает LockUpdates()
173 Вызывает SpawnMissingNodes()
174 Вызывает CalculateAllWeights()
175 Вызывает UnlockUpdates()
```

<a id="sym-27706"></a>

## UEnvironmentQueryGraph::OnLoaded

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraph.cpp, строка 178 · function

```
void UEnvironmentQueryGraph::OnLoaded()
```

AST · строки 178–182

```
180 Вызывает Super::OnLoaded()
181 Вызывает UpdateDeprecatedGeneratorClasses()
```

<a id="sym-27707"></a>

## UEnvironmentQueryGraph::CalculateAllWeights

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraph.cpp, строка 184 · function

```
void UEnvironmentQueryGraph::CalculateAllWeights()
```

AST · строки 184–194

```
186 Цикл — for (int32 Idx = 0; Idx < Nodes.Num(); Idx++)
188   Объявляет — UEnvironmentQueryGraphNode_Option* OptionNode = Cast<UEnvironmentQueryGraphNode_Option>(Nodes[Idx]);
189   Если (OptionNode)
191     Вызывает OptionNode->CalculateWeights()
```

<a id="sym-27708"></a>

## UEnvironmentQueryGraph::MarkVersion

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraph.cpp, строка 196 · function

```
void UEnvironmentQueryGraph::MarkVersion()
```

Выполняет присваивание GraphVersion из EQSGraphVersion::Latest. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 196–199

```
198 Записывает в GraphVersion значение EQSGraphVersion::Latest
```

<a id="sym-27709"></a>

## UEnvironmentQueryGraph::UpdateVersion

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraph.cpp, строка 201 · function

```
void UEnvironmentQueryGraph::UpdateVersion()
```

AST · строки 201–226

```
203 Если (GraphVersion == EQSGraphVersion::Latest)
205   Завершает вызов без значения
209 Если (GraphVersion < EQSGraphVersion::NestedNodes)
211   Вызывает UpdateVersion_NestedNodes()
214 Если (GraphVersion < EQSGraphVersion::CopyPasteOutersBug)
216   Вызывает UpdateVersion_FixupOuters()
219 Если (GraphVersion < EQSGraphVersion::BlueprintClasses)
221   Вызывает UpdateVersion_CollectClassData()
224 Записывает в GraphVersion значение EQSGraphVersion::Latest
225 Вызывает Modify()
```

<a id="sym-27710"></a>

## UEnvironmentQueryGraph::UpdateVersion_NestedNodes

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraph.cpp, строка 228 · function

```
void UEnvironmentQueryGraph::UpdateVersion_NestedNodes()
```

AST · строки 228–284

```
230 Цикл — for (int32 Idx = 0; Idx < Nodes.Num(); Idx++)
232   Объявляет — UEnvironmentQueryGraphNode_Option* OptionNode = Cast<UEnvironmentQueryGraphNode_Option>(Nodes[Idx]);
233   Если (OptionNode)
235     Объявляет — UEnvironmentQueryGraphNode* Node = OptionNode;
236     Цикл с условием — while (Node)
238       Объявляет — UEnvironmentQueryGraphNode* NextNode = NULL;
239       Цикл — for (int32 iPin = 0; iPin < Node->Pins.Num(); iPin++)
241         Объявляет — UEdGraphPin* TestPin = Node->Pins[iPin];
242         Если (TestPin && TestPin->Direction == EGPD_Output)
244           Цикл — for (int32 iLink = 0; iLink < TestPin->LinkedTo.Num(); iLink++)
246             Объявляет — UEdGraphPin* LinkedTo = TestPin->LinkedTo[iLink];
247             Объявляет — UEnvironmentQueryGraphNode_Test* LinkedTest = LinkedTo ? Cast<UEnvironmentQueryGraphNode_Test>(LinkedTo->GetOwningNode()) : NULL;
248             Если (LinkedTest)
250               Записывает в LinkedTest->ParentNode значение OptionNode
251               Вызывает OptionNode->SubNodes.Add(LinkedTest)
253               Записывает в NextNode значение LinkedTest
254               Выходит из ближайшего цикла или switch — break;
258           Выходит из ближайшего цикла или switch — break;
262       Записывает в Node значение NextNode
267 Цикл — for (int32 Idx = Nodes.Num() - 1; Idx >= 0; Idx--)
269   Объявляет — UEnvironmentQueryGraphNode_Test* TestNode = Cast<UEnvironmentQueryGraphNode_Test>(Nodes[Idx]);
270   Если (TestNode)
272     Вызывает TestNode->Pins.Empty()
273     Вызывает Nodes.RemoveAt(Idx)
274     Переходит к следующей итерации — continue;
277   Объявляет — UEnvironmentQueryGraphNode_Option* OptionNode = Cast<UEnvironmentQueryGraphNode_Option>(Nodes[Idx]);
278   Если (OptionNode && OptionNode->Pins.IsValidIndex(1))
280     Вызывает OptionNode->Pins[1]->MarkAsGarbage()
281     Вызывает OptionNode->Pins.RemoveAt(1)
```

<a id="sym-27711"></a>

## UEnvironmentQueryGraph::UpdateVersion_FixupOuters

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraph.cpp, строка 286 · function

```
void UEnvironmentQueryGraph::UpdateVersion_FixupOuters()
```

AST · строки 286–296

```
288 Цикл — for (int32 Idx = 0; Idx < Nodes.Num(); Idx++)
290   Объявляет — UEnvironmentQueryGraphNode* MyNode = Cast<UEnvironmentQueryGraphNode>(Nodes[Idx]);
291   Если (MyNode)
293     Вызывает MyNode->PostEditImport()
```

<a id="sym-27712"></a>

## UEnvironmentQueryGraph::UpdateVersion_CollectClassData

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraph.cpp, строка 298 · function

```
void UEnvironmentQueryGraph::UpdateVersion_CollectClassData()
```

Передаёт управление UpdateClassData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 298–301

```
300 Вызывает UpdateClassData()
```

<a id="sym-27713"></a>

## UEnvironmentQueryGraph::CollectAllNodeInstances

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraph.cpp, строка 303 · function

```
void UEnvironmentQueryGraph::CollectAllNodeInstances(TSet<UObject * > & NodeInstances)
```

AST · строки 303–316

```
305 Вызывает Super::CollectAllNodeInstances(NodeInstances)
307 Цикл — for (int32 Idx = 0; Idx < Nodes.Num(); Idx++)
309   Объявляет — UEnvironmentQueryGraphNode* MyNode = Cast<UEnvironmentQueryGraphNode>(Nodes[Idx]);
310   Объявляет — UEnvQueryOption* OptionInstance = MyNode ? Cast<UEnvQueryOption>(MyNode->NodeInstance) : nullptr;
311   Если (OptionInstance && OptionInstance->Generator)
313     Вызывает NodeInstances.Add(OptionInstance->Generator)
```

<a id="sym-27714"></a>

## UEnvironmentQueryGraph::OnNodeInstanceRemoved

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraph.cpp, строка 318 · function

```
void UEnvironmentQueryGraph::OnNodeInstanceRemoved(UObject * NodeInstance)
```

AST · строки 318–336

```
321 Цикл — for (int32 Idx = 0; Idx < Nodes.Num(); Idx++)
323   Объявляет — UEnvironmentQueryGraphNode_Root* RootNode = Cast<UEnvironmentQueryGraphNode_Root>(Nodes[Idx]);
324   Если (RootNode)
326     Объявляет — FString DebugMessage = FString::Printf(TEXT("[%s] RemoveInstance %s owner:%s wasTransient:%d"), FPlatformTime::StrTimestamp(), *GetNameSafe(NodeInstance), NodeInstance ? *GetNameSafe(NodeInstance->GetOuter()) : TEXT("??"), NodeInstance ? (NodeInstance->HasAnyFlags(RF_Transient) ? 1 : 0) : -1);
332     Вызывает RootNode->LogDebugMessage(DebugMessage)
```

<a id="sym-27715"></a>

## UEnvironmentQueryGraph::OnNodesPasted

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraph.cpp, строка 338 · function

```
void UEnvironmentQueryGraph::OnNodesPasted(const FString & ImportStr)
```

AST · строки 338–353

```
341 Цикл — for (int32 Idx = 0; Idx < Nodes.Num(); Idx++)
343   Объявляет — UEnvironmentQueryGraphNode_Root* RootNode = Cast<UEnvironmentQueryGraphNode_Root>(Nodes[Idx]);
344   Если (RootNode)
346     Объявляет — FString DebugMessage = FString::Printf(TEXT("[%s] PasteNodes\n\n%s"), FPlatformTime::StrTimestamp(), *ImportStr);
349     Вызывает RootNode->LogDebugMessage(DebugMessage)
```

<a id="sym-27716"></a>

## UEnvironmentQueryGraph::UpdateDeprecatedGeneratorClasses

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraph.cpp, строка 355 · function

```
void UEnvironmentQueryGraph::UpdateDeprecatedGeneratorClasses()
```

AST · строки 355–366

```
357 Цикл — for (int32 Idx = 0; Idx < Nodes.Num(); Idx++)
359   Объявляет — UEnvironmentQueryGraphNode* MyNode = Cast<UEnvironmentQueryGraphNode>(Nodes[Idx]);
360   Объявляет — UEnvQueryOption* OptionInstance = MyNode ? Cast<UEnvQueryOption>(MyNode->NodeInstance) : nullptr;
361   Если (OptionInstance && OptionInstance->Generator)
363     Записывает в MyNode->ErrorMessage значение FGraphNodeClassHelper::GetDeprecationMessage(OptionInstance->Generator->GetClass())
```

<a id="sym-27717"></a>

## UEnvironmentQueryGraph::SpawnMissingNodes

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraph.cpp, строка 368 · function

```
void UEnvironmentQueryGraph::SpawnMissingNodes()
```

AST · строки 368–447

```
370 Объявляет — UEnvQuery* QueryOwner = Cast<UEnvQuery>(GetOuter());
371 Если (QueryOwner == nullptr)
373   Завершает вызов без значения
376 Объявляет — TSet<UEnvQueryTest*> ExistingTests;
377 Объявляет — TSet<UEnvQueryOption*> ExistingNodes;
378 Объявляет — TArray<UEnvQueryOption*> OptionsCopy = QueryOwner->GetOptions();
380 Объявляет — UAIGraphNode* MyRootNode = nullptr;
381 Цикл — for (int32 Idx = 0; Idx < Nodes.Num(); Idx++)
383   Объявляет — UEnvironmentQueryGraphNode* MyNode = Cast<UEnvironmentQueryGraphNode>(Nodes[Idx]);
384   Объявляет — UEnvQueryOption* OptionInstance = MyNode ? Cast<UEnvQueryOption>(MyNode->NodeInstance) : nullptr;
385   Если (OptionInstance && OptionInstance->Generator)
387     Вызывает ExistingNodes.Add(OptionInstance)
389     Вызывает ExistingTests.Empty(ExistingTests.Num())
390     Цикл — for (int32 SubIdx = 0; SubIdx < MyNode->SubNodes.Num(); SubIdx++)
392       Объявляет — UEnvironmentQueryGraphNode* MySubNode = Cast<UEnvironmentQueryGraphNode>(MyNode->SubNodes[SubIdx]);
393       Объявляет — UEnvQueryTest* TestInstance = MySubNode ? Cast<UEnvQueryTest>(MySubNode->NodeInstance) : nullptr;
394       Если (TestInstance)
396         Вызывает ExistingTests.Add(TestInstance)
398       Иначе
400         Вызывает MyNode->RemoveSubNode(MySubNode)
401         Операция — SubIdx--
405     Вызывает SpawnMissingSubNodes(OptionInstance, ExistingTests, MyNode)
408   Объявляет — UEnvironmentQueryGraphNode_Root* RootNode = Cast<UEnvironmentQueryGraphNode_Root>(Nodes[Idx]);
409   Если (RootNode)
411     Записывает в MyRootNode значение RootNode
415 Объявляет — UEdGraphPin* RootOutPin = MyRootNode ? FindGraphNodePin(MyRootNode, EGPD_Output) : nullptr;
416 Вызывает ExistingTests.Empty(0)
418 Цикл — for (int32 Idx = 0; Idx < OptionsCopy.Num(); Idx++)
420   Объявляет — UEnvQueryOption* OptionInstance = OptionsCopy[Idx];
421   Если (ExistingNodes.Contains(OptionInstance) || OptionInstance == nullptr || OptionInstance->Generator == nullptr)
423     Переходит к следующей итерации — continue;
426   Объявляет — FGraphNodeCreator<UEnvironmentQueryGraphNode_Option> NodeBuilder(*this);
427   Объявляет — UEnvironmentQueryGraphNode_Option* MyNode = NodeBuilder.CreateNode();
428   Вызывает UAIGraphNode::UpdateNodeClassDataFrom(OptionInstance->Generator->GetClass(), MyNode->ClassData)
429   Записывает в MyNode->ErrorMessage значение MyNode->ClassData.GetDeprecatedMessage()
430   Вызывает NodeBuilder.Finalize()
432   Если (MyRootNode)
434     Записывает в MyNode->NodePosX значение MyRootNode->NodePosX + (Idx * 300)
435     Записывает в MyNode->NodePosY значение MyRootNode->NodePosY + 100
438   Записывает в MyNode->NodeInstance значение OptionInstance
439   Вызывает SpawnMissingSubNodes(OptionInstance, ExistingTests, MyNode)
441   Объявляет — UEdGraphPin* SpawnedInPin = FindGraphNodePin(MyNode, EGPD_Input);
442   Если (RootOutPin && SpawnedInPin)
444     Вызывает RootOutPin->MakeLinkTo(SpawnedInPin)
```

<a id="sym-27718"></a>

## UEnvironmentQueryGraph::SpawnMissingSubNodes

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraph.cpp, строка 449 · function

```
void UEnvironmentQueryGraph::SpawnMissingSubNodes(UEnvQueryOption * Option,TSet<UEnvQueryTest * > ExistingTests,UEnvironmentQueryGraphNode * OptionNode)
```

AST · строки 449–466

```
451 Объявляет — TArray<UEnvQueryTest*> TestsCopy = Option->Tests;
452 Цикл — for (int32 SubIdx = 0; SubIdx < TestsCopy.Num(); SubIdx++)
454   Если (ExistingTests.Contains(TestsCopy[SubIdx]) || (TestsCopy[SubIdx] == nullptr))
456     Переходит к следующей итерации — continue;
459   Объявляет — UEnvironmentQueryGraphNode_Test* TestNode = NewObject<UEnvironmentQueryGraphNode_Test>(this);
460   Записывает в TestNode->NodeInstance значение TestsCopy[SubIdx]
461   Вызывает TestNode->UpdateNodeClassData()
463   Вызывает OptionNode->AddSubNode(TestNode, this)
464   Записывает в TestNode->NodeInstance значение TestsCopy[SubIdx]
```

<a id="sym-27719"></a>

## UEnvironmentQueryGraph::ResetProfilerStats

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraph.cpp, строка 468 · function

```
void UEnvironmentQueryGraph::ResetProfilerStats()
```

AST · строки 468–490

```
470 Цикл — for (int32 Idx = 0; Idx < Nodes.Num(); Idx++)
472   Объявляет — UEnvironmentQueryGraphNode_Option* OptionNode = Cast<UEnvironmentQueryGraphNode_Option>(Nodes[Idx]);
473   Если (OptionNode)
475     Записывает в OptionNode->bStatShowOverlay значение false
476     Вызывает OptionNode->StatsPerGenerator.Reset()
477     Записывает в OptionNode->StatAvgPickRate значение 0.0f
479     Цикл — for (int32 TestIdx = 0; TestIdx < OptionNode->SubNodes.Num(); TestIdx++)
481       Объявляет — UEnvironmentQueryGraphNode_Test* TestNode = Cast<UEnvironmentQueryGraphNode_Test>(OptionNode->SubNodes[TestIdx]);
482       Если (TestNode)
484         Записывает в TestNode->bStatShowOverlay значение false
485         Записывает в TestNode->Stats значение FEnvionmentQueryNodeStats()
```

<a id="sym-27720"></a>

## GetOverlayStatsHelper

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraph.cpp, строка 494 · function

```
FEnvionmentQueryNodeStats GetOverlayStatsHelper(const FEQSDebugger::FStatsInfo & StatsInfo,int32 OptionIdx,int32 StepIdx)
```

AST · строки 494–507

```
496 Объявляет — FEnvionmentQueryNodeStats OverlayInfo;
497 Записывает в OverlayInfo.AvgTime значение 1000.0f * StatsInfo.TotalAvgData.OptionStats[OptionIdx].StepData[StepIdx].ExecutionTime / StatsInfo.TotalAvgCount
500 Если (StatsInfo.MostExpensive.OptionStats.IsValidIndex(OptionIdx) && StatsInfo.MostExpensive.OptionStats[OptionIdx].StepData.IsValidIndex(StepIdx))
502   Записывает в OverlayInfo.MaxTime значение StatsInfo.MostExpensive.OptionStats[OptionIdx].StepData[StepIdx].ExecutionTime * 1000.0f
503   Записывает в OverlayInfo.MaxNumProcessedItems значение StatsInfo.MostExpensive.OptionStats[OptionIdx].StepData[StepIdx].NumProcessedItems
506 Возвращает OverlayInfo
```

<a id="sym-27721"></a>

## UEnvironmentQueryGraph::StoreProfilerStats

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraph.cpp, строка 509 · function

```
void UEnvironmentQueryGraph::StoreProfilerStats(const FEQSDebugger::FStatsInfo & Stats)
```

AST · строки 509–596

```
511 Объявляет — TArray<float> OptionPickRate;
512 Цикл — for (int32 Idx = 0; Idx < Stats.TotalAvgData.OptionStats.Num(); Idx++)
514   Вызывает OptionPickRate.Add(1.0f * Stats.TotalAvgData.OptionStats[Idx].NumRuns / Stats.TotalAvgCount)
518 Объявляет — int32 AssetOptionIdx = 0;
519 Цикл — for (int32 NodeIdx = 0; NodeIdx < Nodes.Num(); NodeIdx++)
521   Объявляет — UEnvironmentQueryGraphNode_Root* RootNode = Cast<UEnvironmentQueryGraphNode_Root>(Nodes[NodeIdx]);
522   Если (RootNode)
524     Цикл — for (int32 PinIdx = 0; PinIdx < RootNode->Pins.Num(); PinIdx++)
526       Если (RootNode->Pins[PinIdx] && RootNode->Pins[PinIdx]->Direction == EEdGraphPinDirection::EGPD_Output)
528         Цикл — for (int32 LinkedPinIdx = 0; LinkedPinIdx < RootNode->Pins[PinIdx]->LinkedTo.Num(); LinkedPinIdx++)
530           Объявляет — UEdGraphPin* LinkedPin = RootNode->Pins[PinIdx]->LinkedTo[LinkedPinIdx];
531           Объявляет — UEnvironmentQueryGraphNode_Option* OptionNode = LinkedPin ? Cast<UEnvironmentQueryGraphNode_Option>(LinkedPin->GetOuter()) : nullptr;
533           Если (OptionNode)
535             Объявляет — int32 StatsOptionIdx = INDEX_NONE;
536             Цикл — for (int32 Idx = 0; Idx < Stats.TotalAvgData.OptionData.Num(); Idx++)
538               Если (Stats.TotalAvgData.OptionData[Idx].OptionIdx == AssetOptionIdx)
540                 Записывает в StatsOptionIdx значение Idx
541                 Выходит из ближайшего цикла или switch — break;
545             Если (StatsOptionIdx != INDEX_NONE)
549               Записывает в OptionNode->bStatShowOverlay значение true
550               Записывает в OptionNode->StatAvgPickRate значение OptionPickRate.IsValidIndex(StatsOptionIdx) ? OptionPickRate[StatsOptionIdx] : 0.0f
551               Вызывает OptionNode->StatsPerGenerator.Reset()
553               Если (Stats.TotalAvgData.OptionStats.IsValidIndex(StatsOptionIdx))
555                 Объявляет — const int32 NumGenerators = Stats.TotalAvgData.OptionData[StatsOptionIdx].NumGenerators;
556                 Цикл — for (int32 GenIdx = 0; GenIdx < NumGenerators; GenIdx++)
558                   Объявляет — const FEnvionmentQueryNodeStats OverlayStatsInfo = GetOverlayStatsHelper(Stats, StatsOptionIdx, GenIdx);
559                   Вызывает OptionNode->StatsPerGenerator.Add(OverlayStatsInfo)
562                 Цикл — for (int32 TestIdx = 0; TestIdx < OptionNode->SubNodes.Num(); TestIdx++)
564                   Объявляет — UEnvironmentQueryGraphNode_Test* TestNode = Cast<UEnvironmentQueryGraphNode_Test>(OptionNode->SubNodes[TestIdx]);
565                   Если (TestNode)
567                     Объявляет — int32 StatsStepIdx = INDEX_NONE;
568                     Цикл — for (int32 Idx = 0; Idx < Stats.TotalAvgData.OptionData[StatsOptionIdx].TestIndices.Num(); Idx++)
570                       Если (Stats.TotalAvgData.OptionData[StatsOptionIdx].TestIndices[Idx] == TestIdx)
572                         Записывает в StatsStepIdx значение Idx + NumGenerators
573                         Выходит из ближайшего цикла или switch — break;
577                     Если (StatsStepIdx != INDEX_NONE)
579                       Записывает в TestNode->bStatShowOverlay значение true
580                       Записывает в TestNode->Stats значение GetOverlayStatsHelper(Stats, StatsOptionIdx, StatsStepIdx)
587             Операция — AssetOptionIdx++
593     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-27722"></a>

## UEnvironmentQueryGraphNode::UEnvironmentQueryGraphNode

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraphNode.cpp, строка 9 · function

```
UEnvironmentQueryGraphNode::UEnvironmentQueryGraphNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-27723"></a>

## UEnvironmentQueryGraphNode::GetNodeTitle

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraphNode.cpp, строка 13 · function

```
FText UEnvironmentQueryGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает FText::GetEmpty()
```

<a id="sym-27724"></a>

## UEnvironmentQueryGraphNode::GetDescription

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraphNode.cpp, строка 18 · function

```
FText UEnvironmentQueryGraphNode::GetDescription() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает FText::GetEmpty()
```

<a id="sym-27725"></a>

## UEnvironmentQueryGraphNode::GetEnvironmentQueryGraph

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraphNode.cpp, строка 23 · function

```
UEnvironmentQueryGraph * UEnvironmentQueryGraphNode::GetEnvironmentQueryGraph()
```

AST · строки 23–26

```
25 Возвращает CastChecked<UEnvironmentQueryGraph>(GetGraph())
```

<a id="sym-27726"></a>

## UEnvironmentQueryGraphNode::CanCreateUnderSpecifiedSchema

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraphNode.cpp, строка 28 · function

```
bool UEnvironmentQueryGraphNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * DesiredSchema) const
```

AST · строки 28–31

```
30 Возвращает DesiredSchema->GetClass()->IsChildOf(UEdGraphSchema_EnvironmentQuery::StaticClass())
```

<a id="sym-27727"></a>

## UEnvironmentQueryGraphNode_Option::UEnvironmentQueryGraphNode_Option

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraphNode_Option.cpp, строка 18 · function

```
UEnvironmentQueryGraphNode_Option::UEnvironmentQueryGraphNode_Option(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–22

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в bStatShowOverlay значение false
```

<a id="sym-27728"></a>

## UEnvironmentQueryGraphNode_Option::AllocateDefaultPins

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraphNode_Option.cpp, строка 24 · function

```
void UEnvironmentQueryGraphNode_Option::AllocateDefaultPins()
```

AST · строки 24–27

```
26 Объявляет — UEdGraphPin* Inputs = CreatePin(EGPD_Input, TEXT("Transition"), TEXT("Out"));
```

<a id="sym-27729"></a>

## UEnvironmentQueryGraphNode_Option::PostPlacedNewNode

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraphNode_Option.cpp, строка 29 · function

```
void UEnvironmentQueryGraphNode_Option::PostPlacedNewNode()
```

AST · строки 29–49

```
31 Объявляет — UClass* NodeClass = ClassData.GetClass(true);
32 Если (NodeClass)
34   Объявляет — UEdGraph* MyGraph = GetGraph();
35   Объявляет — UObject* GraphOwner = MyGraph ? MyGraph->GetOuter() : nullptr;
36   Если (GraphOwner)
38     Объявляет — UEnvQueryOption* QueryOption = NewObject<UEnvQueryOption>(GraphOwner);
39     Записывает в QueryOption->Generator значение NewObject<UEnvQueryGenerator>(GraphOwner, NodeClass)
40     Вызывает QueryOption->Generator->UpdateNodeVersion()
42     Вызывает QueryOption->SetFlags(RF_Transactional)
43     Вызывает QueryOption->Generator->SetFlags(RF_Transactional)
45     Записывает в NodeInstance значение QueryOption
46     Вызывает InitializeInstance()
```

<a id="sym-27730"></a>

## UEnvironmentQueryGraphNode_Option::ResetNodeOwner

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraphNode_Option.cpp, строка 51 · function

```
void UEnvironmentQueryGraphNode_Option::ResetNodeOwner()
```

AST · строки 51–62

```
53 Вызывает Super::ResetNodeOwner()
55 Объявляет — UEnvQueryOption* OptionInstance = Cast<UEnvQueryOption>(NodeInstance);
56 Если (OptionInstance && OptionInstance->Generator)
58   Объявляет — UObject* GraphOwner = GetGraph() ? GetGraph()->GetOuter() : nullptr;
59   Вызывает OptionInstance->Generator->Rename(NULL, GraphOwner, REN_DontCreateRedirectors | REN_DoNotDirty)
60   Вызывает OptionInstance->Generator->ClearFlags(RF_Transient)
```

<a id="sym-27731"></a>

## UEnvironmentQueryGraphNode_Option::PrepareForCopying

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraphNode_Option.cpp, строка 64 · function

```
void UEnvironmentQueryGraphNode_Option::PrepareForCopying()
```

AST · строки 64–74

```
66 Вызывает Super::PrepareForCopying()
68 Объявляет — UEnvQueryOption* OptionInstance = Cast<UEnvQueryOption>(NodeInstance);
69 Если (OptionInstance && OptionInstance->Generator)
72   Вызывает OptionInstance->Generator->Rename(NULL, this, REN_DontCreateRedirectors | REN_DoNotDirty )
```

<a id="sym-27732"></a>

## UEnvironmentQueryGraphNode_Option::UpdateNodeClassData

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraphNode_Option.cpp, строка 76 · function

```
void UEnvironmentQueryGraphNode_Option::UpdateNodeClassData()
```

AST · строки 76–84

```
78 Объявляет — UEnvQueryOption* OptionInstance = Cast<UEnvQueryOption>(NodeInstance);
79 Если (OptionInstance && OptionInstance->Generator)
81   Вызывает UpdateNodeClassDataFrom(OptionInstance->Generator->GetClass(), ClassData)
82   Записывает в ErrorMessage значение ClassData.GetDeprecatedMessage()
```

<a id="sym-27733"></a>

## UEnvironmentQueryGraphNode_Option::GetNodeTitle

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraphNode_Option.cpp, строка 86 · function

```
FText UEnvironmentQueryGraphNode_Option::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 86–90

```
88 Объявляет — UEnvQueryOption* OptionInstance = Cast<UEnvQueryOption>(NodeInstance);
89 Возвращает OptionInstance ? OptionInstance->GetDescriptionTitle() : FText::GetEmpty()
```

<a id="sym-27734"></a>

## UEnvironmentQueryGraphNode_Option::GetDescription

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraphNode_Option.cpp, строка 92 · function

```
FText UEnvironmentQueryGraphNode_Option::GetDescription() const
```

AST · строки 92–96

```
94 Объявляет — UEnvQueryOption* OptionInstance = Cast<UEnvQueryOption>(NodeInstance);
95 Возвращает OptionInstance ? OptionInstance->GetDescriptionDetails() : FText::GetEmpty()
```

<a id="sym-27735"></a>

## UEnvironmentQueryGraphNode_Option::GetNodeContextMenuActions

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraphNode_Option.cpp, строка 98 · function

```
void UEnvironmentQueryGraphNode_Option::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 98–107

```
100 Объявляет — FToolMenuSection& Section = Menu->AddSection("EnvironmentQueryGraphNode");
101 Вызывает Section.AddSubMenu( "AddTest", LOCTEXT("AddTest", "Add Test..." ), LOCTEXT("AddTestTooltip", "Adds new test to generator" ), FNewToolMenuDelegate::CreateUObject( this, &UEnvironmentQueryGraphNode_Option::CreateAddTestSubMenu,(UEdGraph*)Context->Graph) )
```

<a id="sym-27736"></a>

## UEnvironmentQueryGraphNode_Option::CreateAddTestSubMenu

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraphNode_Option.cpp, строка 109 · function

```
void UEnvironmentQueryGraphNode_Option::CreateAddTestSubMenu(UToolMenu * Menu,UEdGraph * Graph) const
```

AST · строки 109–118

```
111 Объявляет — TSharedRef<SGraphEditorActionMenuAI> Widget = SNew(SGraphEditorActionMenuAI) .GraphObj( Graph ) .GraphNode((UEnvironmentQueryGraphNode_Option*)this) .AutoExpandActionMenu(true);
117 Вызывает Menu->AddMenuEntry("Section", FToolMenuEntry::InitWidget("Widget", Widget, FText(), true))
```

<a id="sym-27737"></a>

## UEnvironmentQueryGraphNode_Option::CalculateWeights

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraphNode_Option.cpp, строка 120 · function

```
void UEnvironmentQueryGraphNode_Option::CalculateWeights()
```

AST · строки 120–159

```
122 Объявляет — float MaxWeight = -1.0f;
123 Цикл — for (int32 Idx = 0; Idx < SubNodes.Num(); Idx++)
125   Объявляет — UEnvironmentQueryGraphNode_Test* TestNode = Cast<UEnvironmentQueryGraphNode_Test>(SubNodes[Idx]);
126   Если (TestNode == nullptr || !TestNode->bTestEnabled)
128     Переходит к следующей итерации — continue;
131   Объявляет — UEnvQueryTest* TestInstance = Cast<UEnvQueryTest>(TestNode->NodeInstance);
132   Если (TestInstance && !TestInstance->ScoringFactor.IsDynamic())
134     Записывает в MaxWeight значение FMath::Max(MaxWeight, FMath::Abs(TestInstance->ScoringFactor.DefaultValue))
138 Если (MaxWeight <= 0.0f)
140   Записывает в MaxWeight значение 1.0f
143 Цикл — for (int32 Idx = 0; Idx < SubNodes.Num(); Idx++)
145   Объявляет — UEnvironmentQueryGraphNode_Test* TestNode = Cast<UEnvironmentQueryGraphNode_Test>(SubNodes[Idx]);
146   Если (TestNode == NULL)
148     Переходит к следующей итерации — continue;
151   Объявляет — UEnvQueryTest* TestInstance = Cast<UEnvQueryTest>(TestNode->NodeInstance);
152   Объявляет — const bool bHasDynamic = TestInstance && TestNode->bTestEnabled && TestInstance->ScoringFactor.IsDynamic();
153   Объявляет — const float NewWeight = (TestInstance && TestNode->bTestEnabled) ? (TestInstance->ScoringFactor.IsDynamic() ? 1.0f : FMath::Clamp(FMath::Abs(TestInstance->ScoringFactor.DefaultValue) / MaxWeight, 0.0f, 1.0f)) : -1.0f;
157   Вызывает TestNode->SetDisplayedWeight(NewWeight, bHasDynamic)
```

<a id="sym-27738"></a>

## UEnvironmentQueryGraphNode_Option::UpdateNodeData

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraphNode_Option.cpp, строка 161 · function

```
void UEnvironmentQueryGraphNode_Option::UpdateNodeData()
```

AST · строки 161–171

```
163 Объявляет — UEnvQueryOption* OptionInstance = Cast<UEnvQueryOption>(NodeInstance);
164 Объявляет — UEnvQueryGenerator_Composite* CompositeGenerator = OptionInstance ? Cast<UEnvQueryGenerator_Composite>(OptionInstance->Generator) : nullptr;
165 Если (CompositeGenerator)
167   Вызывает CompositeGenerator->VerifyItemTypes()
169   Записывает в ErrorMessage значение CompositeGenerator->bHasMatchingItemType ? FString() : LOCTEXT("NestedGeneratorMismatch", "Nested generators must work on exactly the same item types!").ToString()
```

<a id="sym-27739"></a>

## UEnvironmentQueryGraphNode_Root::UEnvironmentQueryGraphNode_Root

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraphNode_Root.cpp, строка 7 · function

```
UEnvironmentQueryGraphNode_Root::UEnvironmentQueryGraphNode_Root(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
7 Инициализирует — : Super(ObjectInitializer)
9 Записывает в bIsReadOnly значение true
```

<a id="sym-27740"></a>

## UEnvironmentQueryGraphNode_Root::AllocateDefaultPins

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraphNode_Root.cpp, строка 12 · function

```
void UEnvironmentQueryGraphNode_Root::AllocateDefaultPins()
```

AST · строки 12–15

```
14 Объявляет — UEdGraphPin* Outputs = CreatePin(EGPD_Output, TEXT("Transition"), TEXT("In"));
```

<a id="sym-27741"></a>

## UEnvironmentQueryGraphNode_Root::GetNodeTitle

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraphNode_Root.cpp, строка 17 · function

```
FText UEnvironmentQueryGraphNode_Root::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат NSLOCTEXT с аргументами "EnvironmentQueryEditor", "Root", "ROOT". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает NSLOCTEXT("EnvironmentQueryEditor", "Root", "ROOT")
```

<a id="sym-27742"></a>

## UEnvironmentQueryGraphNode_Root::LogDebugMessage

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraphNode_Root.cpp, строка 22 · function

```
void UEnvironmentQueryGraphNode_Root::LogDebugMessage(const FString & Message)
```

AST · строки 22–34

```
24 Если (DebugMessages.Num() == 0)
26   Записывает в bHasDebugError значение false
30 Если (!bHasDebugError)
32   Вызывает DebugMessages.Add(Message)
```

<a id="sym-27743"></a>

## UEnvironmentQueryGraphNode_Root::LogDebugError

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraphNode_Root.cpp, строка 36 · function

```
void UEnvironmentQueryGraphNode_Root::LogDebugError(const FString & Message)
```

AST · строки 36–49

```
38 Если (DebugMessages.Num() == 0)
40   Записывает в bHasDebugError значение false
44 Если (!bHasDebugError)
46   Вызывает DebugMessages.Add(Message)
47   Записывает в bHasDebugError значение true
```

<a id="sym-27744"></a>

## UEnvironmentQueryGraphNode_Test::UEnvironmentQueryGraphNode_Test

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraphNode_Test.cpp, строка 9 · function

```
UEnvironmentQueryGraphNode_Test::UEnvironmentQueryGraphNode_Test(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–16

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в bIsSubNode значение true
12 Записывает в bTestEnabled значение true
13 Записывает в bHasNamedWeight значение false
14 Записывает в bStatShowOverlay значение false
15 Записывает в TestWeightPct значение -1.0f
```

<a id="sym-27745"></a>

## UEnvironmentQueryGraphNode_Test::InitializeInstance

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraphNode_Test.cpp, строка 18 · function

```
void UEnvironmentQueryGraphNode_Test::InitializeInstance()
```

AST · строки 18–31

```
20 Объявляет — UEnvQueryTest* TestInstance = Cast<UEnvQueryTest>(NodeInstance);
21 Если (TestInstance)
23   Вызывает TestInstance->UpdateNodeVersion()
26 Объявляет — UEnvironmentQueryGraphNode_Option* ParentOption = Cast<UEnvironmentQueryGraphNode_Option>(ParentNode);
27 Если (ParentOption)
29   Вызывает ParentOption->CalculateWeights()
```

<a id="sym-27746"></a>

## UEnvironmentQueryGraphNode_Test::GetNodeTitle

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraphNode_Test.cpp, строка 33 · function

```
FText UEnvironmentQueryGraphNode_Test::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 33–37

```
35 Объявляет — UEnvQueryTest* TestInstance = Cast<UEnvQueryTest>(NodeInstance);
36 Возвращает TestInstance ? TestInstance->GetDescriptionTitle() : FText::GetEmpty()
```

<a id="sym-27747"></a>

## UEnvironmentQueryGraphNode_Test::GetDescription

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraphNode_Test.cpp, строка 39 · function

```
FText UEnvironmentQueryGraphNode_Test::GetDescription() const
```

AST · строки 39–43

```
41 Объявляет — UEnvQueryTest* TestInstance = Cast<UEnvQueryTest>(NodeInstance);
42 Возвращает TestInstance ? TestInstance->GetDescriptionDetails() : FText::GetEmpty()
```

<a id="sym-27748"></a>

## UEnvironmentQueryGraphNode_Test::SetDisplayedWeight

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/EnvironmentQueryGraphNode_Test.cpp, строка 45 · function

```
void UEnvironmentQueryGraphNode_Test::SetDisplayedWeight(float Pct,bool bNamed)
```

AST · строки 45–54

```
47 Если (TestWeightPct != Pct || bHasNamedWeight != bNamed)
49   Вызывает Modify()
52 Записывает в TestWeightPct значение Pct
53 Записывает в bHasNamedWeight значение bNamed
```

<a id="sym-27749"></a>

## SEnvQueryLoadGraph::Construct

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryLoadGraph.cpp, строка 7 · function

```
void SEnvQueryLoadGraph::Construct(const FArguments & InArgs)
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-27750"></a>

## SEnvQueryLoadGraph::ComputeDesiredSize

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryLoadGraph.cpp, строка 12 · function

```
FVector2D SEnvQueryLoadGraph::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 128, 92. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает FVector2D(128, 92)
```

<a id="sym-27751"></a>

## SEnvQueryLoadGraph::OnPaint

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryLoadGraph.cpp, строка 17 · function

```
int32 SEnvQueryLoadGraph::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 17–94

```
20 Объявляет — bool bEnabled = ShouldBeEnabled(bParentEnabled);
21 Объявляет — ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
22 Объявляет — const FSlateBrush* TimelineAreaBrush = FAppStyle::GetBrush("Profiler.LineGraphArea");
23 Объявляет — const FSlateBrush* WhiteBrush = FAppStyle::GetBrush("WhiteTexture");
26 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2f(AllottedGeometry.GetLocalSize().X, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform()), TimelineAreaBrush, DrawEffects, TimelineAreaBrush->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
35 Операция — LayerId++
37 Ветка препроцессора — #if USE_EQS_DEBUGGER
38   Объявляет — const float PaddingH = 2.0f;
39   Объявляет — const float PaddingV = 5.0f;
41   Объявляет — const int32 NumSamples = (Stats.LastTickEntry >= Stats.FirstTickEntry) ? (Stats.LastTickEntry - Stats.FirstTickEntry) : 0;
42   Объявляет — const float GraphWidth = AllottedGeometry.GetLocalSize().X - (PaddingH * 2.0f);
43   Объявляет — const float GraphHeight = AllottedGeometry.GetLocalSize().Y - (PaddingV * 2.0f);
45   Объявляет — TArray<FVector2D> LinePoints;
46   Вызывает LinePoints.AddZeroed(2)
48   Если (GraphWidth > NumSamples)
51     Цикл — for (int32 Idx = 0; Idx < NumSamples; Idx++)
53       Объявляет — const float Pct = FMath::Min(1.0f, Stats.TickPct[Stats.FirstTickEntry + Idx] / 255.0f);
54       Объявляет — const FLinearColor LineColor = (Pct < 0.3f) ? FLinearColor::White : (Pct < 0.6f) ? FLinearColor::Yellow : FLinearColor::Red;
56       Записывает в LinePoints[0].X значение LinePoints[1].X = PaddingH + Idx
57       Записывает в LinePoints[0].Y значение AllottedGeometry.GetLocalSize().Y - PaddingV
58       Записывает в LinePoints[1].Y значение PaddingV + (1.0f - Pct) * GraphHeight
60       Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, DrawEffects, LineColor)
63   Иначе
66     Объявляет — const int32 NumSamplesPerLine = FMath::CeilToInt(NumSamples / GraphWidth);
67     Объявляет — const int32 NumLines = NumSamples / NumSamplesPerLine;
68     Объявляет — int32 SampleIdx = Stats.FirstTickEntry;
70     Цикл — for (int32 LineIdx = 0; LineIdx < NumLines; LineIdx++)
72       Объявляет — float Pct = 0.0f;
73       Цикл — for (int32 Idx = 0; Idx < NumSamplesPerLine; Idx++)
75         Объявляет — const float SamplePct = FMath::Min(1.0f, (SampleIdx < Stats.TickPct.Num()) ? Stats.TickPct[SampleIdx] / 255.0f : 0.0f);
76         Записывает в Pct значение FMath::Max(Pct, SamplePct)
77         Операция — SampleIdx++
80       Объявляет — const FLinearColor LineColor = (Pct < 0.3f) ? FLinearColor::White : (Pct < 0.6f) ? FLinearColor::Yellow : FLinearColor::Red;
82       Записывает в LinePoints[0].X значение LinePoints[1].X = PaddingH + LineIdx
83       Записывает в LinePoints[0].Y значение AllottedGeometry.GetLocalSize().Y - PaddingV
84       Записывает в LinePoints[1].Y значение PaddingV + (1.0f - Pct) * GraphHeight
86       Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, DrawEffects, LineColor)
90   Операция — LayerId++
93 Возвращает LayerId
```

<a id="sym-27752"></a>

## SEnvQueryLoadGraph::SLATE_BEGIN_ARGS

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryLoadGraph.h, строка 15 · function

```
SEnvQueryLoadGraph::SLATE_BEGIN_ARGS(SEnvQueryLoadGraph)
```

AST · строки 15–16

```
16 Пустое тело функции.
```

<a id="sym-27753"></a>

## SEnvQueryLoadGraph::SLATE_END_ARGS

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryLoadGraph.h, строка 17 · prototype

```
SEnvQueryLoadGraph::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-27754"></a>

## SEnvQueryLoadGraph::ComputeDesiredSize

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryLoadGraph.h, строка 20 · prototype

```
FVector2D SEnvQueryLoadGraph::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27750)

<a id="sym-27755"></a>

## SEnvQueryLoadGraph::OnPaint

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryLoadGraph.h, строка 21 · prototype

```
int32 SEnvQueryLoadGraph::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27751)

<a id="sym-27756"></a>

## SEnvQueryProfiler::Construct

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.cpp, строка 29 · function

```
void SEnvQueryProfiler::Construct(const FArguments & InArgs)
```

AST · строки 29–98

```
31 Вызывает check(InArgs._OwnerQueryName.IsValid())
32 Записывает в OwnerQueryName значение InArgs._OwnerQueryName
33 Записывает в OnDataChanged значение InArgs._OnDataChanged
34 Записывает в bShowDetails значение false
35 Записывает в MatchingQueryName значение NAME_None
37 Объявляет — TSharedPtr<SVerticalBox> VBox;
39 Операция — ChildSlot.Padding(5, 5, 5, 5) [ SAssignNew(VBox, SVerticalBox) ]
44 Операция — VBox->AddSlot().AutoHeight().Padding(0, 2) [ SNew(STextBlock) .Text(this, &SEnvQueryProfiler::GetHeaderDesc) ]
49 Операция — VBox->AddSlot().AutoHeight().Padding(0, 2, 0, 10) [ SNew(SCheckBox) .IsChecked(this, &SEnvQueryProfiler::GetShowDetailsState) .OnCheckStateChanged(this, &SEnvQueryProfiler::OnShowDetailsChanged) [ SNew(STextBlock) .Text(LOCTEXT("ProfilerDetailsOverlay","Show details for current query")) ] ]
60 Записывает в GraphView значение SNew(SEnvQueryLoadGraph).Visibility(this, &SEnvQueryProfiler::GetGraphViewVisibility)
61 Вызывает BuildStatData()
63 Операция — VBox->AddSlot().VAlign(VAlign_Top) [ SAssignNew(ListView, SListView< FEnvQueryProfilerStatDataPtr >) .ListItemsSource(&StatData) .OnGenerateRow(this, &SEnvQueryProfiler::OnGenerateRowForList) .OnMouseButtonDoubleClick(this, &SEnvQueryProfiler::OnItemDoubleClicked) .SelectionMode(ESelectionMode::None) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(FEnvQueryProfilerIds::ColName).DefaultLabel(LOCTEXT("ProfilerListColName", "Name")) + SHeaderRow::Column(FEnvQueryProfilerIds::ColMax).DefaultLabel(LOCTEXT("ProfilerListColMax", "Max (ms)")) .DefaultTooltip(LOCTEXT("ProfilerListColMaxTooltip", "Max run time (ms)")) .FixedWidth(60).HAlignCell(HAlign_Right).HAlignHeader(HAlign_Center).VAlignCell(VAlign_Center) + SHeaderRow::Column(FEnvQueryProfilerIds::ColAvg).DefaultLabel(LOCTEXT("ProfilerListColAvg", "Avg (ms)")) .DefaultTooltip(LOCTEXT("ProfilerListColAvgTooltip", "Average run time (ms)")) .FixedWidth(60).HAlignCell(HAlign_Right).HAlignHeader(HAlign_Center).VAlignCell(VAlign_Center) + SHeaderRow::Column(FEnvQueryProfilerIds::ColLoad).DefaultLabel(LOCTEXT("ProfilerListColLoad", "Load")) .DefaultTooltip(LOCTEXT("ProfilerListColLoadTooltip", "Average load of EQS tick")) .FixedWidth(60).HAlignCell(HAlign_Right).HAlignHeader(HAlign_Center).VAlignCell(VAlign_Center) + SHeaderRow::Column(FEnvQueryProfilerIds::ColCount).DefaultLabel(LOCTEXT("ProfilerListColCount", "Count")) .DefaultTooltip(LOCTEXT("ProfilerListColCountTooltip", "Number of execution records")) .FixedWidth(60).HAlignCell(HAlign_Right).HAlignHeader(HAlign_Center).VAlignCell(VAlign_Center) ) ]
89 Операция — VBox->AddSlot().AutoHeight().Padding(2) [ SNew(STextBlock).Text(this, &SEnvQueryProfiler::GetGraphViewTitle) ]
94 Операция — VBox->AddSlot().AutoHeight() [ GraphView.ToSharedRef() ]
```

<a id="sym-27757"></a>

## SEnvQueryProfiler::BuildStatData

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.cpp, строка 100 · function

```
void SEnvQueryProfiler::BuildStatData()
```

AST · строки 100–163

```
102 Вызывает StatData.Reset()
104 Ветка препроцессора — #if USE_EQS_DEBUGGER
106   Объявляет — const FString MatchPattern = OwnerQueryName.ToString() + FString("_");
108   Записывает в CachedGraphDesc значение LOCTEXT("ProfilerNoGraph", "Open query with recorded data to view tick load graph")
109   Записывает в MatchingQueryName значение NAME_None
111   Перебор — for (auto It : UEnvQueryManager::DebuggerStats)
113     Объявляет — const FEQSDebugger::FStatsInfo& StatRecord = It.Value;
115     Объявляет — FStatData NewInfo;
116     Записывает в NewInfo.QueryName значение It.Key
117     Записывает в NewInfo.WorstTime значение StatRecord.MostExpensiveDuration
118     Записывает в NewInfo.AverageTime значение (StatRecord.TotalAvgCount > 0) ? (StatRecord.TotalAvgDuration / StatRecord.TotalAvgCount) : 0.0f
119     Записывает в NewInfo.NumRuns значение FMath::Max(0, StatRecord.TotalAvgCount)
120     Записывает в NewInfo.bIsHighlighted значение It.Key.ToString().StartsWith(MatchPattern)
122     Если (NewInfo.bIsHighlighted)
124       Записывает в MatchingQueryName значение It.Key
126       Объявляет — const int32 NumSamples = FMath::Max(0, StatRecord.LastTickEntry - StatRecord.FirstTickEntry + 1);
127       Записывает в CachedGraphDesc значение FText::Format(LOCTEXT("ProfilerGraphTitle", "Load of EQS tick budget for query: {0} (last {1} frames)"), FText::FromName(It.Key), FText::AsNumber(NumSamples))
130       Если (GraphView.IsValid())
132         Записывает в GraphView->Stats значение StatRecord
136     Записывает в NewInfo.AverageLoad значение 0
137     Если (StatRecord.FirstTickEntry <= StatRecord.LastTickEntry)
139       Цикл — for (int32 Idx = StatRecord.FirstTickEntry; Idx <= StatRecord.LastTickEntry; Idx++)
141         Обновляет NewInfo.AverageLoad операцией += с StatRecord.TickPct[Idx] / 255.0f
144       Обновляет NewInfo.AverageLoad операцией /= с (StatRecord.LastTickEntry - StatRecord.FirstTickEntry + 1)
147     Вызывает StatData.Add(MakeShareable(new FStatData(NewInfo)))
150   Вызывает StatData.Sort([](const FEnvQueryProfilerStatDataPtr& A, const FEnvQueryProfilerStatDataPtr& B) { return (A->WorstTime > B->WorstTime); })
152   Если (StatData.Num() == 0)
154     Записывает в CachedHeaderDesc значение LOCTEXT("ProfilerHeaderNoData", "No data recorded, waiting for Play/Simulate in Editor game")
156   Иначе
158     Записывает в CachedHeaderDesc значение FText::Format(LOCTEXT("ProfilerHeader", "Number of recorded queries: {0}"), FText::AsNumber(StatData.Num()))
161   Записывает в TimeToNextUpdate значение 2.0f
```

<a id="sym-27758"></a>

## SEnvQueryProfiler::BuildStatData::__anon4e95c8010102

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.cpp, строка 150 · function

```
SEnvQueryProfiler::BuildStatData::__anon4e95c8010102(const FEnvQueryProfilerStatDataPtr& A, const FEnvQueryProfilerStatDataPtr& B)
```

Лямбда AST · строки 150–150

```
150 Захват лямбды — []
150 Возвращает (A->WorstTime > B->WorstTime)
```

<a id="sym-27759"></a>

## SEnvQueryProfiler::ForceUpdate

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.cpp, строка 165 · function

```
void SEnvQueryProfiler::ForceUpdate()
```

AST · строки 165–178

```
167 Вызывает BuildStatData()
169 Если (ListView.IsValid())
171   Вызывает ListView->RequestListRefresh()
174 Если (bShowDetails && (MatchingQueryName != NAME_None))
176   Вызывает OnDataChanged.ExecuteIfBound()
```

<a id="sym-27760"></a>

## SEnvQueryProfiler::Tick

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.cpp, строка 180 · function

```
void SEnvQueryProfiler::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 180–193

```
182 Объявляет — const bool bIsPlaySessionRunning = GUnrealEd->PlayWorld && !GUnrealEd->PlayWorld->bDebugPauseExecution;
183 Если (!bIsPlaySessionRunning)
185   Завершает вызов без значения
188 Обновляет TimeToNextUpdate операцией -= с InDeltaTime
189 Если (TimeToNextUpdate < 0.0f)
191   Вызывает ForceUpdate()
```

<a id="sym-27761"></a>

## FindQueryObjectByName

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.cpp, строка 195 · function

```
UObject * FindQueryObjectByName(FName StatName)
```

AST · строки 195–224

```
197 Объявляет — FString AssetPathName = StatName.ToString();
198 Объявляет — int32 SepIdx = INDEX_NONE;
199 Если (AssetPathName.FindLastChar(TEXT('_'), SepIdx))
201   Вызывает AssetPathName.LeftInline(SepIdx)
204 Объявляет — UObject* QueryOb = FindFirstObject<UObject>(*AssetPathName, EFindFirstObjectOptions::NativeFirst);
205 Если (QueryOb == nullptr)
207   Объявляет — TArray<FAssetData> Assets;
208   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
209   Вызывает AssetRegistry.GetAssetsByClass(UEnvQuery::StaticClass()->GetClassPathName(), Assets)
211   Объявляет — const FString MatchObjectName = FString(".") + AssetPathName;
212   Цикл — for (int32 Idx = 0; Idx < Assets.Num(); Idx++)
214     Объявляет — const FString AssetNameStr = Assets[Idx].GetObjectPathString();
215     Если (AssetNameStr.EndsWith(MatchObjectName))
217       Записывает в QueryOb значение Assets[Idx].GetAsset()
218       Выходит из ближайшего цикла или switch — break;
223 Возвращает QueryOb
```

<a id="sym-27762"></a>

## SEnvQueryProfiler::OnItemDoubleClicked

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.cpp, строка 226 · function

```
void SEnvQueryProfiler::OnItemDoubleClicked(TSharedPtr<SEnvQueryProfiler::FStatData,ESPMode::ThreadSafe> Item)
```

AST · строки 226–233

```
228 Объявляет — UObject* QueryOb = FindQueryObjectByName(Item->QueryName);
229 Если (QueryOb)
231   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(QueryOb)
```

<a id="sym-27763"></a>

## SEnvQueryProfiler::OnGenerateRowForList

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.cpp, строка 235 · function

```
TSharedRef<ITableRow> SEnvQueryProfiler::OnGenerateRowForList(FEnvQueryProfilerStatDataPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат SNew с аргументами SEnvQueryProfilerTableRow, OwnerTable, Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает SNew(SEnvQueryProfilerTableRow, OwnerTable, Item)
```

<a id="sym-27764"></a>

## SEnvQueryProfiler::GetShowDetailsState

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.cpp, строка 240 · function

```
ECheckBoxState SEnvQueryProfiler::GetShowDetailsState() const
```

Выбирает возвращаемое выражение по условию bShowDetails. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 240–243

```
242 Возвращает bShowDetails ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-27765"></a>

## SEnvQueryProfiler::OnShowDetailsChanged

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.cpp, строка 245 · function

```
void SEnvQueryProfiler::OnShowDetailsChanged(ECheckBoxState NewState)
```

AST · строки 245–249

```
247 Записывает в bShowDetails значение (NewState == ECheckBoxState::Checked)
248 Вызывает OnDataChanged.ExecuteIfBound()
```

<a id="sym-27766"></a>

## SEnvQueryProfiler::GetGraphViewVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.cpp, строка 251 · function

```
EVisibility SEnvQueryProfiler::GetGraphViewVisibility() const
```

AST · строки 251–254

```
253 Возвращает (MatchingQueryName != NAME_None) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-27767"></a>

## SEnvQueryProfilerTableRow::Construct

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.cpp, строка 256 · function

```
void SEnvQueryProfilerTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const FEnvQueryProfilerStatDataPtr InStatInfo)
```

AST · строки 256–262

```
258 Записывает в StatInfo значение InStatInfo
260 Вызывает SMultiColumnTableRow<FEnvQueryProfilerStatDataPtr>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
261 Вызывает SetBorderImage(TAttribute<const FSlateBrush*>(this, &SEnvQueryProfilerTableRow::GetBorder))
```

<a id="sym-27768"></a>

## SEnvQueryProfilerTableRow::GetBorder

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.cpp, строка 264 · function

```
const FSlateBrush * SEnvQueryProfilerTableRow::GetBorder() const
```

AST · строки 264–272

```
266 Если (StatInfo->bIsHighlighted)
268   Возвращает &Style->InactiveBrush
271 Возвращает STableRow<FEnvQueryProfilerStatDataPtr>::GetBorder()
```

<a id="sym-27769"></a>

## SEnvQueryProfilerTableRow::GenerateWidgetForColumn

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.cpp, строка 274 · function

```
TSharedRef<SWidget> SEnvQueryProfilerTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 274–326

```
276 Если (ColumnName == FEnvQueryProfilerIds::ColName)
278   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .Text(NSLOCTEXT("PropertyCustomizationHelpers", "BrowseButtonLabel", "Browse")) .ToolTipText(LOCTEXT("BrowseButtonToolTipText", "Browse to Asset in Content Browser")) .OnClicked(this, &SEnvQueryProfilerTableRow::OnBrowseClicked) .ContentPadding(4.0f) .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Search")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock).Text(FText::FromName(StatInfo->QueryName)) ]
302 Иначе
302   Если (ColumnName == FEnvQueryProfilerIds::ColMax)
304     Объявляет — FNumberFormattingOptions FmtOptions;
305     Вызывает FmtOptions.SetMaximumFractionalDigits(2)
307     Возвращает SNew(STextBlock).Text(FText::AsNumber(StatInfo->WorstTime * 1000.0f, &FmtOptions))
309   Иначе
309     Если (ColumnName == FEnvQueryProfilerIds::ColAvg)
311       Объявляет — FNumberFormattingOptions FmtOptions;
312       Вызывает FmtOptions.SetMaximumFractionalDigits(2)
314       Возвращает SNew(STextBlock).Text(FText::AsNumber(StatInfo->AverageTime * 1000.0f, &FmtOptions))
316     Иначе
316       Если (ColumnName == FEnvQueryProfilerIds::ColLoad)
318         Возвращает SNew(STextBlock).Text(FText::AsPercent(StatInfo->AverageLoad))
320       Иначе
320         Если (ColumnName == FEnvQueryProfilerIds::ColCount)
322           Возвращает SNew(STextBlock).Text(FText::AsNumber(StatInfo->NumRuns))
325 Возвращает SNullWidget::NullWidget
```

<a id="sym-27770"></a>

## SEnvQueryProfilerTableRow::OnBrowseClicked

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.cpp, строка 328 · function

```
FReply SEnvQueryProfilerTableRow::OnBrowseClicked()
```

AST · строки 328–339

```
330 Объявляет — UObject* QueryOb = FindQueryObjectByName(StatInfo->QueryName);
331 Если (QueryOb)
333   Объявляет — TArray<UObject*> Objects;
334   Вызывает Objects.Add(QueryOb)
335   Вызывает GEditor->SyncBrowserToObjects(Objects)
338 Возвращает FReply::Handled()
```

<a id="sym-27771"></a>

## SEnvQueryProfiler::SLATE_BEGIN_ARGS

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.h, строка 13 · function

```
SEnvQueryProfiler::SLATE_BEGIN_ARGS(SEnvQueryProfiler)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-27772"></a>

## SEnvQueryProfiler::Tick

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.h, строка 28 · prototype

```
void SEnvQueryProfiler::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0028.md#sym-27760)

<a id="sym-27773"></a>

## SEnvQueryProfiler::Construct

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.h, строка 30 · prototype

```
void SEnvQueryProfiler::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0028.md#sym-27756)

<a id="sym-27774"></a>

## SEnvQueryProfiler::BuildStatData

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.h, строка 31 · prototype

```
void SEnvQueryProfiler::BuildStatData()
```

[Разбор связанной реализации](symbols-0028.md#sym-27757)

<a id="sym-27775"></a>

## SEnvQueryProfiler::ForceUpdate

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.h, строка 32 · prototype

```
void SEnvQueryProfiler::ForceUpdate()
```

[Разбор связанной реализации](symbols-0028.md#sym-27759)

<a id="sym-27776"></a>

## SEnvQueryProfiler::OnGenerateRowForList

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.h, строка 34 · prototype

```
TSharedRef<ITableRow> SEnvQueryProfiler::OnGenerateRowForList(TSharedPtr<FStatData,ESPMode::ThreadSafe> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-27777"></a>

## SEnvQueryProfiler::GetHeaderDesc

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.h, строка 35 · function

```
FText SEnvQueryProfiler::GetHeaderDesc() const
```

AST · строки 35–35

```
35 Возвращает CachedHeaderDesc
```

<a id="sym-27778"></a>

## SEnvQueryProfiler::GetGraphViewTitle

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.h, строка 36 · function

```
FText SEnvQueryProfiler::GetGraphViewTitle() const
```

AST · строки 36–36

```
36 Возвращает CachedGraphDesc
```

<a id="sym-27779"></a>

## SEnvQueryProfiler::GetGraphViewVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.h, строка 37 · prototype

```
EVisibility SEnvQueryProfiler::GetGraphViewVisibility() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27766)

<a id="sym-27780"></a>

## SEnvQueryProfiler::GetShowDetailsState

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.h, строка 38 · prototype

```
ECheckBoxState SEnvQueryProfiler::GetShowDetailsState() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27764)

<a id="sym-27781"></a>

## SEnvQueryProfiler::OnShowDetailsChanged

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.h, строка 39 · prototype

```
void SEnvQueryProfiler::OnShowDetailsChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0028.md#sym-27765)

<a id="sym-27782"></a>

## SEnvQueryProfiler::OnItemDoubleClicked

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.h, строка 40 · prototype

```
void SEnvQueryProfiler::OnItemDoubleClicked(TSharedPtr<SEnvQueryProfiler::FStatData,ESPMode::ThreadSafe> Item)
```

[Разбор связанной реализации](symbols-0028.md#sym-27762)

<a id="sym-27783"></a>

## SEnvQueryProfiler::GetCurrentQueryKey

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.h, строка 42 · function

```
FName SEnvQueryProfiler::GetCurrentQueryKey() const
```

AST · строки 42–42

```
42 Возвращает MatchingQueryName
```

<a id="sym-27784"></a>

## SEnvQueryProfilerTableRow::SLATE_BEGIN_ARGS

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.h, строка 65 · function

```
SEnvQueryProfilerTableRow::SLATE_BEGIN_ARGS(SEnvQueryProfilerTableRow)
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-27785"></a>

## SEnvQueryProfilerTableRow::SLATE_END_ARGS

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.h, строка 66 · prototype

```
SEnvQueryProfilerTableRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-27786"></a>

## SEnvQueryProfilerTableRow::GenerateWidgetForColumn

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.h, строка 69 · prototype

```
TSharedRef<SWidget> SEnvQueryProfilerTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0028.md#sym-27769)

<a id="sym-27787"></a>

## SEnvQueryProfilerTableRow::GetBorder

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.h, строка 70 · prototype

```
const FSlateBrush * SEnvQueryProfilerTableRow::GetBorder() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27768)

<a id="sym-27788"></a>

## SEnvQueryProfilerTableRow::OnBrowseClicked

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SEnvQueryProfiler.h, строка 71 · prototype

```
FReply SEnvQueryProfilerTableRow::OnBrowseClicked()
```

[Разбор связанной реализации](symbols-0028.md#sym-27770)

<a id="sym-27789"></a>

## SEnvironmentQueryPin::SLATE_BEGIN_ARGS

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.cpp, строка 30 · function

```
SEnvironmentQueryPin::SLATE_BEGIN_ARGS(SEnvironmentQueryPin)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-27790"></a>

## SEnvironmentQueryPin::SLATE_END_ARGS

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.cpp, строка 31 · prototype

```
SEnvironmentQueryPin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-27791"></a>

## SEnvironmentQueryPin::GetPinColor

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.cpp, строка 35 · prototype

```
FSlateColor SEnvironmentQueryPin::GetPinColor() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27793)

<a id="sym-27792"></a>

## SEnvironmentQueryPin::Construct

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.cpp, строка 38 · function

```
void SEnvironmentQueryPin::Construct(const FArguments & InArgs,UEdGraphPin * InPin)
```

AST · строки 38–41

```
40 Вызывает SGraphPinAI::Construct(SGraphPinAI::FArguments(), InPin)
```

<a id="sym-27793"></a>

## SEnvironmentQueryPin::GetPinColor

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.cpp, строка 43 · function

```
FSlateColor SEnvironmentQueryPin::GetPinColor() const
```

AST · строки 43–47

```
45 Возвращает IsHovered() ? EnvironmentQueryColors::Pin::Hover : EnvironmentQueryColors::Pin::Default
```

<a id="sym-27794"></a>

## SGraphNode_EnvironmentQuery::Construct

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.cpp, строка 52 · function

```
void SGraphNode_EnvironmentQuery::Construct(const FArguments & InArgs,UEnvironmentQueryGraphNode * InNode)
```

AST · строки 52–55

```
54 Вызывает SGraphNodeAI::Construct(SGraphNodeAI::FArguments(), InNode)
```

<a id="sym-27795"></a>

## SGraphNode_EnvironmentQuery::AddSubNode

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.cpp, строка 57 · function

```
void SGraphNode_EnvironmentQuery::AddSubNode(TSharedPtr<SGraphNode> SubNodeWidget)
```

AST · строки 57–65

```
59 Вызывает SGraphNodeAI::AddSubNode(SubNodeWidget)
61 Операция — TestBox->AddSlot().AutoHeight() [ SubNodeWidget.ToSharedRef() ]
```

<a id="sym-27796"></a>

## SGraphNode_EnvironmentQuery::GetBorderBackgroundColor

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.cpp, строка 67 · function

```
FSlateColor SGraphNode_EnvironmentQuery::GetBorderBackgroundColor() const
```

AST · строки 67–74

```
69 Объявляет — UEnvironmentQueryGraphNode_Test* TestNode = Cast<UEnvironmentQueryGraphNode_Test>(GraphNode);
70 Объявляет — const bool bSelectedSubNode = TestNode && TestNode->ParentNode && GetOwnerPanel().IsValid() && GetOwnerPanel()->SelectionManager.SelectedNodes.Contains(GraphNode);
72 Возвращает bSelectedSubNode ? EnvironmentQueryColors::NodeBorder::Selected : EnvironmentQueryColors::NodeBorder::Default
```

<a id="sym-27797"></a>

## SGraphNode_EnvironmentQuery::GetBackgroundColor

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.cpp, строка 76 · function

```
FSlateColor SGraphNode_EnvironmentQuery::GetBackgroundColor() const
```

AST · строки 76–101

```
78 Объявляет — const UEnvironmentQueryGraphNode* MyNode = Cast<UEnvironmentQueryGraphNode>(GraphNode);
79 Объявляет — const UClass* MyClass = MyNode && MyNode->NodeInstance ? MyNode->NodeInstance->GetClass() : NULL;
81 Объявляет — FLinearColor NodeColor = EnvironmentQueryColors::NodeBody::Default;
82 Если (MyClass)
84   Если (MyClass->IsChildOf( UEnvQueryTest::StaticClass() ))
86     Объявляет — UEnvironmentQueryGraphNode_Test* MyTestNode = Cast<UEnvironmentQueryGraphNode_Test>(GraphNode);
87     Записывает в NodeColor значение (MyTestNode && MyTestNode->bTestEnabled) ? EnvironmentQueryColors::NodeBody::Test : EnvironmentQueryColors::NodeBody::TestInactive
89   Иначе
89     Если (MyClass->IsChildOf( UEnvQueryOption::StaticClass() ))
91       Записывает в NodeColor значение EnvironmentQueryColors::NodeBody::Generator
95 Если (!MyNode || MyNode->HasErrors())
97   Записывает в NodeColor значение EnvironmentQueryColors::NodeBody::Error
100 Возвращает NodeColor
```

<a id="sym-27798"></a>

## SGraphNode_EnvironmentQuery::UpdateGraphNode

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.cpp, строка 103 · function

```
void SGraphNode_EnvironmentQuery::UpdateGraphNode()
```

AST · строки 103–427

```
105 Если (TestBox.IsValid())
107   Вызывает TestBox->ClearChildren()
109 Иначе
111   Вызывает SAssignNew(TestBox,SVerticalBox)
114 Вызывает InputPins.Empty()
115 Вызывает OutputPins.Empty()
118 Вызывает RightNodeBox.Reset()
119 Вызывает LeftNodeBox.Reset()
120 Вызывает SubNodes.Reset()
122 Объявляет — const FMargin NodePadding = (Cast<UEnvironmentQueryGraphNode_Test>(GraphNode) != NULL) ? FMargin(2.0f) : FMargin(8.0f);
125 Объявляет — float TestPadding = 0.0f;
127 Объявляет — UEnvironmentQueryGraphNode_Option* OptionNode = Cast<UEnvironmentQueryGraphNode_Option>(GraphNode);
128 Если (OptionNode)
130   Цикл — for (int32 Idx = 0; Idx < OptionNode->SubNodes.Num(); Idx++)
132     Если (OptionNode->SubNodes[Idx])
134       Объявляет — TSharedPtr<SGraphNode> NewNode = FNodeFactory::CreateNodeWidget(OptionNode->SubNodes[Idx]);
135       Если (OwnerGraphPanelPtr.IsValid())
137         Вызывает NewNode->SetOwner(OwnerGraphPanelPtr.Pin().ToSharedRef())
138         Вызывает OwnerGraphPanelPtr.Pin()->AttachGraphEvents(NewNode)
140       Вызывает AddSubNode(NewNode)
141       Вызывает NewNode->UpdateGraphNode()
145   Если (SubNodes.Num() == 0)
147     Операция — TestBox->AddSlot().AutoHeight() [ SNew(STextBlock).Text(LOCTEXT("NoTests","Right click to add tests")) ]
153   Записывает в TestPadding значение 10.0f
156 Объявляет — const FSlateBrush* NodeTypeIcon = GetNameIcon();
158 Объявляет — FLinearColor TitleShadowColor(1.0f, 0.0f, 0.0f);
159 Объявляет — TSharedPtr<SErrorText> ErrorText;
160 Объявляет — TSharedPtr<STextBlock> DescriptionText;
161 Объявляет — TSharedPtr<SNodeTitle> NodeTitle = SNew(SNodeTitle, GraphNode);
163 Объявляет — TWeakPtr<SNodeTitle> WeakNodeTitle = NodeTitle;
164 Объявляет — auto GetNodeTitlePlaceholderWidth = [WeakNodeTitle]() -> FOptionalSize { TSharedPtr<SNodeTitle> NodeTitlePin = WeakNodeTitle.Pin(); const float DesiredWidth = (NodeTitlePin.IsValid()) ? NodeTitlePin->GetTitleSize().X : 0.0f; return FMath::Max(75.0f, DesiredWidth); };
170 Объявляет — auto GetNodeTitlePlaceholderHeight = [WeakNodeTitle]() -> FOptionalSize { TSharedPtr<SNodeTitle> NodeTitlePin = WeakNodeTitle.Pin(); const float DesiredHeight = (NodeTitlePin.IsValid()) ? NodeTitlePin->GetTitleSize().Y : 0.0f; return FMath::Max(22.0f, DesiredHeight); };
177 Операция — this->GetOrAddSlot( ENodeZone::Center ) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush( "Graph.StateNode.Body" ) ) .Padding(0) .BorderBackgroundColor( this, &SGraphNode_EnvironmentQuery::GetBorderBackgroundColor ) .OnMouseButtonDown(this, &SGraphNode_EnvironmentQuery::OnMouseDown) [ SNew(SOverlay) // Pins and node details +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SVerticalBox) // INPUT PIN AREA +SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .MinDesiredHeight(NodePadding.Top) [ SAssignNew(LeftNodeBox, SVerticalBox) ] ] // STATE NAME AREA +SVerticalBox::Slot() .Padding(FMargin(NodePadding.Left, 0.0f, NodePadding.Right, 0.0f)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SCheckBox) .Visibility(this, &SGraphNode_EnvironmentQuery::GetTestToggleVisibility) .IsChecked(this, &SGraphNode_EnvironmentQuery::IsTestToggleChecked) .OnCheckStateChanged(this, &SGraphNode_EnvironmentQuery::OnTestToggleChanged) .Padding(FMargin(0, 0, 4.0f, 0)) ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("Graph.StateNode.Body") ) .BorderBackgroundColor( this, &SGraphNode_EnvironmentQuery::GetBackgroundColor ) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Visibility(EVisibility::SelfHitTestInvisible) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0,0,0,2) [ SNew(SBox).HeightOverride(4.f) [ // weight bar SNew(SProgressBar) .FillColorAndOpacity(this, &SGraphNode_EnvironmentQuery::GetWeightProgressBarColor) .Visibility(this, &SGraphNode_EnvironmentQuery::GetWeightMarkerVisibility) .Percent(this, &SGraphNode_EnvironmentQuery::GetWeightProgressBarPercent) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ // POPUP ERROR MESSAGE SAssignNew(ErrorText, SErrorText ) .BackgroundColor( this, &SGraphNode_EnvironmentQuery::GetErrorColor ) .ToolTipText( this, &SGraphNode_EnvironmentQuery::GetErrorMsgToolTip ) ] +SHorizontalBox::Slot() .Padding(FMargin(4.0f, 0.0f, 4.0f, 0.0f)) [ SNew(SLevelOfDetailBranchNode) .UseLowDetailSlot(this, &SGraphNode_EnvironmentQuery::UseLowDetailNodeTitles) .LowDetail() [ SNew(SBox) .WidthOverride_Lambda(GetNodeTitlePlaceholderWidth) .HeightOverride_Lambda(GetNodeTitlePlaceholderHeight) ] .HighDetail() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(InlineEditableText, SInlineEditableTextBlock) .Style(FAppStyle::Get(), "Graph.StateNode.NodeTitleInlineEditableText") .Text(this, &SGraphNode_EnvironmentQuery::GetTitle) .OnVerifyTextChanged(this, &SGraphNode_EnvironmentQuery::OnVerifyNameTextChanged) .OnTextCommitted(this, &SGraphNode_EnvironmentQuery::OnNameTextCommited) .IsReadOnly(this, &SGraphNode_EnvironmentQuery::IsNameReadOnly ) .IsSelected(this, &SGraphNode_EnvironmentQuery::IsSelectedExclusively) ] +SVerticalBox::Slot() .AutoHeight() [ NodeTitle.ToSharedRef() ] ] ] ] +SVerticalBox::Slot() .AutoHeight() [ // DESCRIPTION MESSAGE SAssignNew(DescriptionText, STextBlock ) .Visibility(this, &SGraphNode_EnvironmentQuery::GetDescriptionVisibility) .Text(this, &SGraphNode_EnvironmentQuery::GetDescription) ] ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(0, TestPadding, 0, 0) [ TestBox.ToSharedRef() ] ] ] // OUTPUT PIN AREA +SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .MinDesiredHeight(NodePadding.Bottom) [ SAssignNew(RightNodeBox, SVerticalBox) ] ] // Profiler overlay: option + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderBackgroundColor(EnvironmentQueryColors::Action::Profiler) .Visibility(this, &SGraphNode_EnvironmentQuery::GetProfilerOptionVisibility) [ SNew(STextBlock) .Text(this, &SGraphNode_EnvironmentQuery::GetProfilerDescOption) ] ] ] // Drag marker overlay +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SBorder) .BorderBackgroundColor(EnvironmentQueryColors::Action::DragMarker) .ColorAndOpacity(EnvironmentQueryColors::Action::DragMarker) .BorderImage(FAppStyle::GetBrush("Graph.StateNode.Body")) .Visibility(this, &SGraphNode_EnvironmentQuery::GetDragOverMarkerVisibility) [ SNew(SBox) .HeightOverride(4) ] ] // Profiler overlay: test +SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) .Padding(10, 5) [ SNew(SBorder) .BorderBackgroundColor(EnvironmentQueryColors::Action::Profiler) .BorderImage(FAppStyle::GetBrush("Graph.StateNode.Body")) .Visibility(this, &SGraphNode_EnvironmentQuery::GetProfilerTestVisibility) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.StateNode.Body")) .BorderBackgroundColor(this, &SGraphNode_EnvironmentQuery::GetProfilerTestSlateColor) [ SNew(SBox) .WidthOverride(10.0f) ] ] +SHorizontalBox::Slot() .Padding(2, 0, 0, 0) [ SNew(SVerticalBox) +SVerticalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SGraphNode_EnvironmentQuery::GetProfilerDescAverage) ] +SVerticalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SGraphNode_EnvironmentQuery::GetProfilerDescWorst) ] ] ] ] ] ]
401 Объявляет — TSharedPtr<SCommentBubble> CommentBubble;
402 Объявляет — const FSlateColor CommentColor = GetDefault<UGraphEditorSettings>()->DefaultCommentNodeTitleColor;
404 Вызывает SAssignNew(CommentBubble, SCommentBubble) .GraphNode(GraphNode) .Text(this, &SGraphNode::GetNodeComment) .OnTextCommitted( this, &SGraphNode::OnCommentTextCommitted ) .ColorAndOpacity(CommentColor) .AllowPinning(true) .EnableTitleBarBubble(true) .EnableBubbleCtrls(true) .GraphLOD(this, &SGraphNode::GetCurrentLOD) .IsGraphNodeHovered(this, &SGraphNode::IsHovered)
415 Операция — GetOrAddSlot(ENodeZone::TopCenter) .SlotOffset2f(TAttribute<FVector2f>(CommentBubble.Get(), &SCommentBubble::GetOffset2f)) .SlotSize2f(TAttribute<FVector2f>(CommentBubble.Get(), &SCommentBubble::GetSize2f)) .AllowScaling(TAttribute<bool>(CommentBubble.Get(), &SCommentBubble::IsScalingAllowed)) .VAlign(VAlign_Top) [ CommentBubble.ToSharedRef() ]
424 Записывает в ErrorReporting значение ErrorText
425 Вызывает ErrorReporting->SetError(ErrorMsg)
426 Вызывает CreatePinWidgets()
```

<a id="sym-27799"></a>

## SGraphNode_EnvironmentQuery::UpdateGraphNode::__anon1c5c59c10102

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.cpp, строка 165 · function

```
FOptionalSize SGraphNode_EnvironmentQuery::UpdateGraphNode::__anon1c5c59c10102()
```

Лямбда AST · строки 165–169

```
164 Захват лямбды — [WeakNodeTitle]
166 Объявляет — TSharedPtr<SNodeTitle> NodeTitlePin = WeakNodeTitle.Pin();
167 Объявляет — const float DesiredWidth = (NodeTitlePin.IsValid()) ? NodeTitlePin->GetTitleSize().X : 0.0f;
168 Возвращает FMath::Max(75.0f, DesiredWidth)
```

<a id="sym-27800"></a>

## SGraphNode_EnvironmentQuery::UpdateGraphNode::__anon1c5c59c10202

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.cpp, строка 171 · function

```
FOptionalSize SGraphNode_EnvironmentQuery::UpdateGraphNode::__anon1c5c59c10202()
```

Лямбда AST · строки 171–175

```
170 Захват лямбды — [WeakNodeTitle]
172 Объявляет — TSharedPtr<SNodeTitle> NodeTitlePin = WeakNodeTitle.Pin();
173 Объявляет — const float DesiredHeight = (NodeTitlePin.IsValid()) ? NodeTitlePin->GetTitleSize().Y : 0.0f;
174 Возвращает FMath::Max(22.0f, DesiredHeight)
```

<a id="sym-27801"></a>

## SGraphNode_EnvironmentQuery::CreatePinWidgets

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.cpp, строка 429 · function

```
void SGraphNode_EnvironmentQuery::CreatePinWidgets()
```

AST · строки 429–448

```
431 Объявляет — UEnvironmentQueryGraphNode* StateNode = CastChecked<UEnvironmentQueryGraphNode>(GraphNode);
433 Объявляет — UEdGraphPin* CurPin = StateNode->GetOutputPin();
434 Если (CurPin && !CurPin->bHidden)
436   Объявляет — TSharedPtr<SGraphPin> NewPin = SNew(SEnvironmentQueryPin, CurPin);
438   Вызывает AddPin(NewPin.ToSharedRef())
441 Записывает в CurPin значение StateNode->GetInputPin()
442 Если (CurPin && !CurPin->bHidden)
444   Объявляет — TSharedPtr<SGraphPin> NewPin = SNew(SEnvironmentQueryPin, CurPin);
446   Вызывает AddPin(NewPin.ToSharedRef())
```

<a id="sym-27802"></a>

## SGraphNode_EnvironmentQuery::GetWeightMarkerVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.cpp, строка 450 · function

```
EVisibility SGraphNode_EnvironmentQuery::GetWeightMarkerVisibility() const
```

AST · строки 450–454

```
452 Объявляет — UEnvironmentQueryGraphNode_Test* MyTestNode = Cast<UEnvironmentQueryGraphNode_Test>(GraphNode);
453 Возвращает MyTestNode ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-27803"></a>

## SGraphNode_EnvironmentQuery::GetWeightProgressBarPercent

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.cpp, строка 456 · function

```
TOptional<float> SGraphNode_EnvironmentQuery::GetWeightProgressBarPercent() const
```

AST · строки 456–460

```
458 Объявляет — UEnvironmentQueryGraphNode_Test* MyTestNode = Cast<UEnvironmentQueryGraphNode_Test>(GraphNode);
459 Возвращает MyTestNode ? FMath::Max(0.0f, MyTestNode->TestWeightPct) : TOptional<float>()
```

<a id="sym-27804"></a>

## SGraphNode_EnvironmentQuery::GetWeightProgressBarColor

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.cpp, строка 462 · function

```
FSlateColor SGraphNode_EnvironmentQuery::GetWeightProgressBarColor() const
```

AST · строки 462–466

```
464 Объявляет — UEnvironmentQueryGraphNode_Test* MyTestNode = Cast<UEnvironmentQueryGraphNode_Test>(GraphNode);
465 Возвращает (MyTestNode && MyTestNode->bHasNamedWeight) ? EnvironmentQueryColors::Action::WeightNamed : EnvironmentQueryColors::Action::Weight
```

<a id="sym-27805"></a>

## SGraphNode_EnvironmentQuery::GetTestToggleVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.cpp, строка 468 · function

```
EVisibility SGraphNode_EnvironmentQuery::GetTestToggleVisibility() const
```

AST · строки 468–472

```
470 Объявляет — UEnvironmentQueryGraphNode_Test* MyTestNode = Cast<UEnvironmentQueryGraphNode_Test>(GraphNode);
471 Возвращает MyTestNode ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-27806"></a>

## SGraphNode_EnvironmentQuery::IsTestToggleChecked

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.cpp, строка 474 · function

```
ECheckBoxState SGraphNode_EnvironmentQuery::IsTestToggleChecked() const
```

AST · строки 474–478

```
476 Объявляет — UEnvironmentQueryGraphNode_Test* MyTestNode = Cast<UEnvironmentQueryGraphNode_Test>(GraphNode);
477 Возвращает MyTestNode && MyTestNode->bTestEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-27807"></a>

## SGraphNode_EnvironmentQuery::OnTestToggleChanged

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.cpp, строка 480 · function

```
void SGraphNode_EnvironmentQuery::OnTestToggleChanged(ECheckBoxState NewState)
```

AST · строки 480–499

```
482 Объявляет — UEnvironmentQueryGraphNode_Test* MyTestNode = Cast<UEnvironmentQueryGraphNode_Test>(GraphNode);
483 Если (MyTestNode)
485   Записывает в MyTestNode->bTestEnabled значение (NewState == ECheckBoxState::Checked)
487   Объявляет — UEnvironmentQueryGraphNode_Option* MyParentNode = Cast<UEnvironmentQueryGraphNode_Option>(MyTestNode->ParentNode);
488   Если (MyParentNode)
490     Вызывает MyParentNode->CalculateWeights()
493   Объявляет — UEnvironmentQueryGraph* MyGraph = Cast<UEnvironmentQueryGraph>(MyTestNode->GetGraph());
494   Если (MyGraph)
496     Вызывает MyGraph->UpdateAsset()
```

<a id="sym-27808"></a>

## SGraphNode_EnvironmentQuery::GetProfilerTestSlateColor

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.cpp, строка 501 · function

```
FSlateColor SGraphNode_EnvironmentQuery::GetProfilerTestSlateColor() const
```

AST · строки 501–512

```
503 Объявляет — UEnvironmentQueryGraphNode_Test* MyTestNode = Cast<UEnvironmentQueryGraphNode_Test>(GraphNode);
504 Если (MyTestNode)
506   Возвращает MyTestNode->Stats.AvgTime >= 5 ? FLinearColor::Red : MyTestNode->Stats.AvgTime >= 2 ? FLinearColor::Yellow : FLinearColor::Green
511 Возвращает FLinearColor::White
```

<a id="sym-27809"></a>

## SGraphNode_EnvironmentQuery::GetProfilerTestVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.cpp, строка 514 · function

```
EVisibility SGraphNode_EnvironmentQuery::GetProfilerTestVisibility() const
```

AST · строки 514–518

```
516 Объявляет — UEnvironmentQueryGraphNode_Test* MyTestNode = Cast<UEnvironmentQueryGraphNode_Test>(GraphNode);
517 Возвращает MyTestNode && MyTestNode->bStatShowOverlay ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-27810"></a>

## SGraphNode_EnvironmentQuery::GetProfilerOptionVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.cpp, строка 520 · function

```
EVisibility SGraphNode_EnvironmentQuery::GetProfilerOptionVisibility() const
```

AST · строки 520–524

```
522 Объявляет — UEnvironmentQueryGraphNode_Option* MyOptionNode = Cast<UEnvironmentQueryGraphNode_Option>(GraphNode);
523 Возвращает MyOptionNode && MyOptionNode->bStatShowOverlay ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-27811"></a>

## SGraphNode_EnvironmentQuery::GetProfilerDescAverage

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.cpp, строка 526 · function

```
FText SGraphNode_EnvironmentQuery::GetProfilerDescAverage() const
```

AST · строки 526–538

```
528 Объявляет — UEnvironmentQueryGraphNode_Test* MyTestNode = Cast<UEnvironmentQueryGraphNode_Test>(GraphNode);
529 Если (MyTestNode && MyTestNode->bStatShowOverlay)
531   Объявляет — FNumberFormattingOptions FmtOptions;
532   Вызывает FmtOptions.SetMaximumFractionalDigits(2)
534   Возвращает FText::Format(LOCTEXT("ProfilerOverlayAvg", "Average run: {0} ms"), FText::AsNumber(MyTestNode->Stats.AvgTime, &FmtOptions))
537 Возвращает FText::GetEmpty()
```

<a id="sym-27812"></a>

## SGraphNode_EnvironmentQuery::GetProfilerDescWorst

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.cpp, строка 540 · function

```
FText SGraphNode_EnvironmentQuery::GetProfilerDescWorst() const
```

AST · строки 540–552

```
542 Объявляет — UEnvironmentQueryGraphNode_Test* MyTestNode = Cast<UEnvironmentQueryGraphNode_Test>(GraphNode);
543 Если (MyTestNode && MyTestNode->bStatShowOverlay)
545   Объявляет — FNumberFormattingOptions FmtOptions;
546   Вызывает FmtOptions.SetMaximumFractionalDigits(2)
548   Возвращает FText::Format(LOCTEXT("ProfilerOverlayMax", "Worst run: {0} ms, {1} items"), FText::AsNumber(MyTestNode->Stats.MaxTime, &FmtOptions), FText::AsNumber(MyTestNode->Stats.MaxNumProcessedItems))
551 Возвращает FText::GetEmpty()
```

<a id="sym-27813"></a>

## SGraphNode_EnvironmentQuery::GetProfilerDescOption

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.cpp, строка 554 · function

```
FText SGraphNode_EnvironmentQuery::GetProfilerDescOption() const
```

AST · строки 554–581

```
556 Объявляет — UEnvironmentQueryGraphNode_Option* MyOptionNode = Cast<UEnvironmentQueryGraphNode_Option>(GraphNode);
557 Если (MyOptionNode && MyOptionNode->bStatShowOverlay)
559   Объявляет — FTextBuilder DescBuilder;
561   Объявляет — FNumberFormattingOptions FmtOptions;
562   Вызывает FmtOptions.SetMaximumFractionalDigits(2)
564   Цикл — for (int32 Idx = 0; Idx < MyOptionNode->StatsPerGenerator.Num(); Idx++)
566     Вызывает DescBuilder.AppendLineFormat(LOCTEXT("ProfilerOverlayGen", "Generator[{0}]"), Idx)
567     Вызывает DescBuilder.Indent()
569     Вызывает DescBuilder.AppendLineFormat(LOCTEXT("ProfilerOverlayAvg", "Average run: {0} ms"), FText::AsNumber(MyOptionNode->StatsPerGenerator[Idx].AvgTime, &FmtOptions))
570     Вызывает DescBuilder.AppendLineFormat(LOCTEXT("ProfilerOverlayMax", "Worst run: {0} ms, {1} items"), FText::AsNumber(MyOptionNode->StatsPerGenerator[Idx].MaxTime, &FmtOptions), FText::AsNumber(MyOptionNode->StatsPerGenerator[Idx].MaxNumProcessedItems))
572     Вызывает DescBuilder.Unindent()
575   Вызывает DescBuilder.AppendLine()
576   Вызывает DescBuilder.AppendLineFormat(LOCTEXT("ProfilerOverlayPickRate", "Pick rate: {0}"), FText::AsPercent(MyOptionNode->StatAvgPickRate))
577   Возвращает DescBuilder.ToText()
580 Возвращает FText::GetEmpty()
```

<a id="sym-27814"></a>

## SGraphNode_EnvironmentQuery::SLATE_BEGIN_ARGS

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.h, строка 13 · function

```
SGraphNode_EnvironmentQuery::SLATE_BEGIN_ARGS(SGraphNode_EnvironmentQuery)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-27815"></a>

## SGraphNode_EnvironmentQuery::SLATE_END_ARGS

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.h, строка 14 · prototype

```
SGraphNode_EnvironmentQuery::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-27816"></a>

## SGraphNode_EnvironmentQuery::UpdateGraphNode

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.h, строка 19 · prototype

```
void SGraphNode_EnvironmentQuery::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0028.md#sym-27798)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-27817"></a>

## SGraphNode_EnvironmentQuery::CreatePinWidgets

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.h, строка 20 · prototype

```
void SGraphNode_EnvironmentQuery::CreatePinWidgets()
```

[Разбор связанной реализации](symbols-0028.md#sym-27801)

<a id="sym-27818"></a>

## SGraphNode_EnvironmentQuery::AddSubNode

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.h, строка 24 · prototype

```
void SGraphNode_EnvironmentQuery::AddSubNode(TSharedPtr<SGraphNode> SubNodeWidget)
```

[Разбор связанной реализации](symbols-0028.md#sym-27795)

Комментарий исходника

```
adds decorator widget inside current node
```

<a id="sym-27819"></a>

## SGraphNode_EnvironmentQuery::GetWeightMarkerVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.h, строка 26 · prototype

```
EVisibility SGraphNode_EnvironmentQuery::GetWeightMarkerVisibility() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27802)

<a id="sym-27820"></a>

## SGraphNode_EnvironmentQuery::GetWeightProgressBarPercent

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.h, строка 27 · prototype

```
TOptional<float> SGraphNode_EnvironmentQuery::GetWeightProgressBarPercent() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27803)

<a id="sym-27821"></a>

## SGraphNode_EnvironmentQuery::GetWeightProgressBarColor

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.h, строка 28 · prototype

```
FSlateColor SGraphNode_EnvironmentQuery::GetWeightProgressBarColor() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27804)

<a id="sym-27822"></a>

## SGraphNode_EnvironmentQuery::GetTestToggleVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.h, строка 30 · prototype

```
EVisibility SGraphNode_EnvironmentQuery::GetTestToggleVisibility() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27805)

<a id="sym-27823"></a>

## SGraphNode_EnvironmentQuery::IsTestToggleChecked

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.h, строка 31 · prototype

```
ECheckBoxState SGraphNode_EnvironmentQuery::IsTestToggleChecked() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27806)

<a id="sym-27824"></a>

## SGraphNode_EnvironmentQuery::OnTestToggleChanged

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.h, строка 32 · prototype

```
void SGraphNode_EnvironmentQuery::OnTestToggleChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0028.md#sym-27807)

<a id="sym-27825"></a>

## SGraphNode_EnvironmentQuery::GetProfilerTestSlateColor

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.h, строка 34 · prototype

```
FSlateColor SGraphNode_EnvironmentQuery::GetProfilerTestSlateColor() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27808)

<a id="sym-27826"></a>

## SGraphNode_EnvironmentQuery::GetProfilerTestVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.h, строка 35 · prototype

```
EVisibility SGraphNode_EnvironmentQuery::GetProfilerTestVisibility() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27809)

<a id="sym-27827"></a>

## SGraphNode_EnvironmentQuery::GetProfilerOptionVisibility

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.h, строка 36 · prototype

```
EVisibility SGraphNode_EnvironmentQuery::GetProfilerOptionVisibility() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27810)

<a id="sym-27828"></a>

## SGraphNode_EnvironmentQuery::GetProfilerDescAverage

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.h, строка 37 · prototype

```
FText SGraphNode_EnvironmentQuery::GetProfilerDescAverage() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27811)

<a id="sym-27829"></a>

## SGraphNode_EnvironmentQuery::GetProfilerDescWorst

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.h, строка 38 · prototype

```
FText SGraphNode_EnvironmentQuery::GetProfilerDescWorst() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27812)

<a id="sym-27830"></a>

## SGraphNode_EnvironmentQuery::GetProfilerDescOption

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.h, строка 39 · prototype

```
FText SGraphNode_EnvironmentQuery::GetProfilerDescOption() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27813)

<a id="sym-27831"></a>

## SGraphNode_EnvironmentQuery::GetBorderBackgroundColor

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.h, строка 44 · prototype

```
FSlateColor SGraphNode_EnvironmentQuery::GetBorderBackgroundColor() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27796)

<a id="sym-27832"></a>

## SGraphNode_EnvironmentQuery::GetBackgroundColor

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/SGraphNode_EnvironmentQuery.h, строка 45 · prototype

```
FSlateColor SGraphNode_EnvironmentQuery::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27797)

<a id="sym-27833"></a>

## STestFunctionWidget::Construct

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/STestFunctionWidget.cpp, строка 8 · function

```
void STestFunctionWidget::Construct(const FArguments & InArgs)
```

AST · строки 8–11

```
9 Пустое тело функции.
```

<a id="sym-27834"></a>

## STestFunctionWidget::GetWidgetPosition

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/STestFunctionWidget.cpp, строка 13 · function

```
FVector2D STestFunctionWidget::GetWidgetPosition(float X,float Y,const FGeometry & Geom) const
```

AST · строки 13–16

```
15 Возвращает FVector2D((X*Geom.GetLocalSize().X), (Geom.GetLocalSize().Y - 1) - (Y*Geom.GetLocalSize().Y))
```

<a id="sym-27835"></a>

## STestFunctionWidget::OnPaint

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/STestFunctionWidget.cpp, строка 18 · function

```
int32 STestFunctionWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 18–189

```
21 Объявляет — bool bEnabled = ShouldBeEnabled(bParentEnabled);
22 Объявляет — ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
23 Объявляет — const FSlateBrush* TimelineAreaBrush = FAppStyle::GetBrush("Profiler.LineGraphArea");
24 Объявляет — const FSlateBrush* WhiteBrush = FAppStyle::GetBrush("WhiteTexture");
27 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(AllottedGeometry.GetLocalSize(), FSlateLayoutTransform()), TimelineAreaBrush, DrawEffects, TimelineAreaBrush->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
36 Операция — LayerId++
38 Объявляет — UEnvQueryTest* TestOb = DrawTestOb.Get();
39 Если (TestOb == nullptr)
41   Возвращает LayerId
44 Объявляет — const FEnvQueryTestScoringPreview& PreviewData = TestOb->PreviewData;
47 Если (PreviewData.bShowFilterLow)
49   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2f(FMath::TruncToFloat(PreviewData.FilterLow * AllottedGeometry.Size.X), AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(0.f, 0.f))), WhiteBrush, DrawEffects, WhiteBrush->GetTint(InWidgetStyle) * FLinearColor(1.0f, 0.0f, 0.0f, 0.4f) )
58   Операция — LayerId++
61 Если (PreviewData.bShowFilterHigh)
63   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(AllottedGeometry.GetLocalSize(), FSlateLayoutTransform(FVector2f(FMath::TruncToFloat(PreviewData.FilterHigh * AllottedGeometry.Size.X), 0.f))), WhiteBrush, DrawEffects, WhiteBrush->GetTint(InWidgetStyle) * FLinearColor(1.0f, 0.0f, 0.0f, 0.5f) )
72   Операция — LayerId++
76 Объявляет — TArray<FVector2D> AxisPoints;
77 Вызывает AxisPoints.Add(GetWidgetPosition(0, 1, AllottedGeometry))
78 Вызывает AxisPoints.Add(GetWidgetPosition(0, 0, AllottedGeometry))
79 Вызывает AxisPoints.Add(GetWidgetPosition(1, 0, AllottedGeometry))
81 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), AxisPoints, DrawEffects, WhiteBrush->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
90 Операция — LayerId++
93 Если (PreviewData.bShowClampMin)
95   Объявляет — TArray<FVector2D> ClampLine;
96   Вызывает ClampLine.Add(GetWidgetPosition(PreviewData.ClampMin, 0, AllottedGeometry))
97   Вызывает ClampLine.Add(GetWidgetPosition(PreviewData.ClampMin, 1, AllottedGeometry))
99   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), ClampLine, DrawEffects, WhiteBrush->GetTint(InWidgetStyle) * FLinearColor(1.0f, 1.0f, 0.0f, 1.0f) )
108   Операция — LayerId++
111 Если (PreviewData.bShowClampMax)
113   Объявляет — TArray<FVector2D> ClampLine;
114   Вызывает ClampLine.Add(GetWidgetPosition(PreviewData.ClampMax, 0, AllottedGeometry))
115   Вызывает ClampLine.Add(GetWidgetPosition(PreviewData.ClampMax, 1, AllottedGeometry))
117   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), ClampLine, DrawEffects, WhiteBrush->GetTint(InWidgetStyle) * FLinearColor(1.0f, 1.0f, 0.0f, 1.0f) )
126   Операция — LayerId++
129 Если (PreviewData.bShowFilterLow)
131   Объявляет — TArray<FVector2D> FilterLine;
132   Вызывает FilterLine.Add(GetWidgetPosition(PreviewData.FilterLow, 0, AllottedGeometry))
133   Вызывает FilterLine.Add(GetWidgetPosition(PreviewData.FilterLow, 1, AllottedGeometry))
135   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), FilterLine, DrawEffects, WhiteBrush->GetTint(InWidgetStyle) * FLinearColor(1.0f, 0.0f, 0.0f, 1.0f) )
144   Операция — LayerId++
147 Если (PreviewData.bShowFilterHigh)
149   Объявляет — TArray<FVector2D> FilterLine;
150   Вызывает FilterLine.Add(GetWidgetPosition(PreviewData.FilterHigh, 0, AllottedGeometry))
151   Вызывает FilterLine.Add(GetWidgetPosition(PreviewData.FilterHigh, 1, AllottedGeometry))
153   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), FilterLine, DrawEffects, WhiteBrush->GetTint(InWidgetStyle) * FLinearColor(1.0f, 0.0f, 0.0f, 1.0f) )
162   Операция — LayerId++
166 Объявляет — TArray<FVector2D> LinePoints;
168 Объявляет — const float DeltaX = (AllottedGeometry.Size.X / (PreviewData.Samples.Num() - 1));
169 Цикл — for (int32 Idx = 0; Idx < PreviewData.Samples.Num(); Idx++)
171   Объявляет — const float XPos = Idx * DeltaX;
172   Объявляет — const float YPos = (AllottedGeometry.Size.Y - 1) - (PreviewData.Samples[Idx] * AllottedGeometry.Size.Y);
174   Вызывает LinePoints.Add(FVector2D(FMath::TruncToFloat(XPos), FMath::TruncToFloat(YPos)))
177 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, DrawEffects, InWidgetStyle.GetColorAndOpacityTint() * FLinearColor(0.0f, 0.0f, 1.0f, 1.0f) )
186 Операция — LayerId++
188 Возвращает LayerId
```

<a id="sym-27836"></a>

## STestFunctionWidget::ComputeDesiredSize

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/STestFunctionWidget.cpp, строка 191 · function

```
FVector2D STestFunctionWidget::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 128, 92. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает FVector2D(128, 92)
```

<a id="sym-27837"></a>

## STestFunctionWidget::SLATE_BEGIN_ARGS

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/STestFunctionWidget.h, строка 19 · function

```
STestFunctionWidget::SLATE_BEGIN_ARGS(STestFunctionWidget)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-27838"></a>

## STestFunctionWidget::SLATE_END_ARGS

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/STestFunctionWidget.h, строка 22 · prototype

```
STestFunctionWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-27839"></a>

## STestFunctionWidget::ComputeDesiredSize

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/STestFunctionWidget.h, строка 25 · prototype

```
FVector2D STestFunctionWidget::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27836)

<a id="sym-27840"></a>

## STestFunctionWidget::OnPaint

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/STestFunctionWidget.h, строка 26 · prototype

```
int32 STestFunctionWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27835)

<a id="sym-27841"></a>

## STestFunctionWidget::GetWidgetPosition

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Private/STestFunctionWidget.h, строка 32 · prototype

```
FVector2D STestFunctionWidget::GetWidgetPosition(float X,float Y,const FGeometry & Geom) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27834)

<a id="sym-27842"></a>

## UActorFactoryEnvironmentQuery::UActorFactoryEnvironmentQuery

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/ActorFactoryEnvironmentQuery.h, строка 16 · prototype

```
UActorFactoryEnvironmentQuery::UActorFactoryEnvironmentQuery()
```

[Разбор связанной реализации](symbols-0028.md#sym-27498)

<a id="sym-27843"></a>

## UActorFactoryEnvironmentQuery::PostSpawnActor

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/ActorFactoryEnvironmentQuery.h, строка 20 · prototype

```
void UActorFactoryEnvironmentQuery::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0028.md#sym-27499)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-27844"></a>

## UActorFactoryEnvironmentQuery::CanCreateActorFrom

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/ActorFactoryEnvironmentQuery.h, строка 21 · prototype

```
bool UActorFactoryEnvironmentQuery::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0028.md#sym-27500)

<a id="sym-27845"></a>

## UActorFactoryEnvironmentQuery::GetAssetFromActorInstance

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/ActorFactoryEnvironmentQuery.h, строка 22 · prototype

```
UObject * UActorFactoryEnvironmentQuery::GetAssetFromActorInstance(AActor * ActorInstance)
```

[Разбор связанной реализации](symbols-0028.md#sym-27501)

<a id="sym-27846"></a>

## UEdGraphSchema_EnvironmentQuery::CreateDefaultNodesForGraph

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EdGraphSchema_EnvironmentQuery.h, строка 19 · prototype

```
void UEdGraphSchema_EnvironmentQuery::CreateDefaultNodesForGraph(UEdGraph & Graph) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27645)

Комментарий исходника

```
~ Begin EdGraphSchema Interface
```

<a id="sym-27847"></a>

## UEdGraphSchema_EnvironmentQuery::GetGraphContextActions

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EdGraphSchema_EnvironmentQuery.h, строка 20 · prototype

```
void UEdGraphSchema_EnvironmentQuery::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27646)

<a id="sym-27848"></a>

## UEdGraphSchema_EnvironmentQuery::CanCreateConnection

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EdGraphSchema_EnvironmentQuery.h, строка 21 · prototype

```
const FPinConnectionResponse UEdGraphSchema_EnvironmentQuery::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27648)

<a id="sym-27849"></a>

## UEdGraphSchema_EnvironmentQuery::CanMergeNodes

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EdGraphSchema_EnvironmentQuery.h, строка 22 · prototype

```
const FPinConnectionResponse UEdGraphSchema_EnvironmentQuery::CanMergeNodes(const UEdGraphNode * A,const UEdGraphNode * B) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27649)

<a id="sym-27850"></a>

## UEdGraphSchema_EnvironmentQuery::GetSubNodeClasses

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EdGraphSchema_EnvironmentQuery.h, строка 26 · prototype

```
void UEdGraphSchema_EnvironmentQuery::GetSubNodeClasses(int32 SubNodeFlags,TArray<FGraphNodeClassData> & ClassData,UClass * & GraphNodeClass) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27647)

Комментарий исходника

```
~ Begin UAIGraphSchema Interface
```

<a id="sym-27851"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryEditorModule.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogEnvironmentQueryEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-27852"></a>

## FEnvironmentQueryEditorModule::StartupModule

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryEditorModule.h, строка 18 · prototype

```
void FEnvironmentQueryEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0028.md#sym-27696)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-27853"></a>

## FEnvironmentQueryEditorModule::ShutdownModule

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryEditorModule.h, строка 19 · prototype

```
void FEnvironmentQueryEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0028.md#sym-27697)

<a id="sym-27854"></a>

## FEnvironmentQueryEditorModule::CreateEnvironmentQueryEditor

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryEditorModule.h, строка 22 · prototype

```
TSharedRef<IEnvironmentQueryEditor> FEnvironmentQueryEditorModule::CreateEnvironmentQueryEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,class UEnvQuery * Query)
```

[Разбор связанной реализации](symbols-0028.md#sym-27698)

Комментарий исходника

```
Creates an instance of EQS editor.  Only virtual so that it can be called across the DLL boundary.
```

<a id="sym-27855"></a>

## FEnvironmentQueryEditorModule::GetMenuExtensibilityManager

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryEditorModule.h, строка 25 · function

```
TSharedPtr<FExtensibilityManager> FEnvironmentQueryEditorModule::GetMenuExtensibilityManager()
```

AST · строки 25–25

```
25 Возвращает MenuExtensibilityManager
```

<a id="sym-27856"></a>

## FEnvironmentQueryEditorModule::GetToolBarExtensibilityManager

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryEditorModule.h, строка 26 · function

```
TSharedPtr<FExtensibilityManager> FEnvironmentQueryEditorModule::GetToolBarExtensibilityManager()
```

AST · строки 26–26

```
26 Возвращает ToolBarExtensibilityManager
```

<a id="sym-27857"></a>

## FEnvironmentQueryEditorModule::GetClassCache

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryEditorModule.h, строка 31 · function

```
TSharedPtr<FGraphNodeClassHelper> FEnvironmentQueryEditorModule::GetClassCache()
```

AST · строки 31–31

```
31 Возвращает ClassCache
```

<a id="sym-27858"></a>

## UEnvironmentQueryFactory::FactoryCreateNew

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryFactory.h, строка 14 · prototype

```
UObject * UEnvironmentQueryFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0028.md#sym-27700)

Комментарий исходника

```
UFactory interface
```

<a id="sym-27859"></a>

## UEnvironmentQueryFactory::CanCreateNew

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryFactory.h, строка 15 · prototype

```
bool UEnvironmentQueryFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27701)

<a id="sym-27860"></a>

## UEnvironmentQueryGraph::Initialize

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraph.h, строка 17 · prototype

```
void UEnvironmentQueryGraph::Initialize()
```

[Разбор связанной реализации](symbols-0028.md#sym-27705)

<a id="sym-27861"></a>

## UEnvironmentQueryGraph::OnLoaded

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraph.h, строка 18 · prototype

```
void UEnvironmentQueryGraph::OnLoaded()
```

[Разбор связанной реализации](symbols-0028.md#sym-27706)

<a id="sym-27862"></a>

## UEnvironmentQueryGraph::UpdateVersion

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraph.h, строка 19 · prototype

```
void UEnvironmentQueryGraph::UpdateVersion()
```

[Разбор связанной реализации](symbols-0028.md#sym-27709)

<a id="sym-27863"></a>

## UEnvironmentQueryGraph::MarkVersion

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraph.h, строка 20 · prototype

```
void UEnvironmentQueryGraph::MarkVersion()
```

[Разбор связанной реализации](symbols-0028.md#sym-27708)

<a id="sym-27864"></a>

## UEnvironmentQueryGraph::UpdateAsset

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraph.h, строка 21 · prototype

```
void UEnvironmentQueryGraph::UpdateAsset(int32 UpdateFlags=0)
```

[Разбор связанной реализации](symbols-0028.md#sym-27704)

<a id="sym-27865"></a>

## UEnvironmentQueryGraph::UpdateDeprecatedGeneratorClasses

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraph.h, строка 23 · prototype

```
void UEnvironmentQueryGraph::UpdateDeprecatedGeneratorClasses()
```

[Разбор связанной реализации](symbols-0028.md#sym-27716)

<a id="sym-27866"></a>

## UEnvironmentQueryGraph::SpawnMissingNodes

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraph.h, строка 24 · prototype

```
void UEnvironmentQueryGraph::SpawnMissingNodes()
```

[Разбор связанной реализации](symbols-0028.md#sym-27717)

<a id="sym-27867"></a>

## UEnvironmentQueryGraph::CalculateAllWeights

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraph.h, строка 25 · prototype

```
void UEnvironmentQueryGraph::CalculateAllWeights()
```

[Разбор связанной реализации](symbols-0028.md#sym-27707)

<a id="sym-27868"></a>

## UEnvironmentQueryGraph::CreateEnvQueryFromGraph

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraph.h, строка 26 · prototype

```
void UEnvironmentQueryGraph::CreateEnvQueryFromGraph(class UEnvironmentQueryGraphNode * RootEdNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-27869"></a>

## UEnvironmentQueryGraph::ResetProfilerStats

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraph.h, строка 28 · prototype

```
void UEnvironmentQueryGraph::ResetProfilerStats()
```

[Разбор связанной реализации](symbols-0028.md#sym-27719)

<a id="sym-27870"></a>

## UEnvironmentQueryGraph::StoreProfilerStats

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraph.h, строка 30 · prototype

```
void UEnvironmentQueryGraph::StoreProfilerStats(const FEQSDebugger::FStatsInfo & Stats)
```

[Разбор связанной реализации](symbols-0028.md#sym-27721)

<a id="sym-27871"></a>

## UEnvironmentQueryGraph::UpdateVersion_NestedNodes

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraph.h, строка 35 · prototype

```
void UEnvironmentQueryGraph::UpdateVersion_NestedNodes()
```

[Разбор связанной реализации](symbols-0028.md#sym-27710)

<a id="sym-27872"></a>

## UEnvironmentQueryGraph::UpdateVersion_FixupOuters

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraph.h, строка 36 · prototype

```
void UEnvironmentQueryGraph::UpdateVersion_FixupOuters()
```

[Разбор связанной реализации](symbols-0028.md#sym-27711)

<a id="sym-27873"></a>

## UEnvironmentQueryGraph::UpdateVersion_CollectClassData

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraph.h, строка 37 · prototype

```
void UEnvironmentQueryGraph::UpdateVersion_CollectClassData()
```

[Разбор связанной реализации](symbols-0028.md#sym-27712)

<a id="sym-27874"></a>

## UEnvironmentQueryGraph::CollectAllNodeInstances

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraph.h, строка 39 · prototype

```
void UEnvironmentQueryGraph::CollectAllNodeInstances(TSet<UObject * > & NodeInstances)
```

[Разбор связанной реализации](symbols-0028.md#sym-27713)

<a id="sym-27875"></a>

## UEnvironmentQueryGraph::OnNodeInstanceRemoved

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraph.h, строка 40 · prototype

```
void UEnvironmentQueryGraph::OnNodeInstanceRemoved(UObject * NodeInstance)
```

[Разбор связанной реализации](symbols-0028.md#sym-27714)

<a id="sym-27876"></a>

## UEnvironmentQueryGraph::OnNodesPasted

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraph.h, строка 41 · prototype

```
void UEnvironmentQueryGraph::OnNodesPasted(const FString & ImportStr)
```

[Разбор связанной реализации](symbols-0028.md#sym-27715)

<a id="sym-27877"></a>

## UEnvironmentQueryGraph::SpawnMissingSubNodes

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraph.h, строка 43 · prototype

```
void UEnvironmentQueryGraph::SpawnMissingSubNodes(UEnvQueryOption * Option,TSet<UEnvQueryTest * > ExistingTests,UEnvironmentQueryGraphNode * OptionNode)
```

[Разбор связанной реализации](symbols-0028.md#sym-27718)

<a id="sym-27878"></a>

## FEnvionmentQueryNodeStats::FEnvionmentQueryNodeStats

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraphNode.h, строка 18 · function

```
FEnvionmentQueryNodeStats::FEnvionmentQueryNodeStats()
```

AST · строки 18–18

```
18 Инициализирует — : MaxTime(0.0f), AvgTime(0.0f), MaxNumProcessedItems(0)
18 Пустое тело функции.
```

<a id="sym-27879"></a>

## UEnvironmentQueryGraphNode::GetEnvironmentQueryGraph

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraphNode.h, строка 26 · prototype

```
class:UEnvironmentQueryGraph * UEnvironmentQueryGraphNode::GetEnvironmentQueryGraph()
```

[Разбор связанной реализации](symbols-0028.md#sym-27725)

<a id="sym-27880"></a>

## UEnvironmentQueryGraphNode::GetNodeTitle

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraphNode.h, строка 28 · prototype

```
FText UEnvironmentQueryGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27723)

<a id="sym-27881"></a>

## UEnvironmentQueryGraphNode::GetDescription

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraphNode.h, строка 29 · prototype

```
FText UEnvironmentQueryGraphNode::GetDescription() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27724)

<a id="sym-27882"></a>

## UEnvironmentQueryGraphNode::CanCreateUnderSpecifiedSchema

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraphNode.h, строка 31 · prototype

```
bool UEnvironmentQueryGraphNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * DesiredSchema) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27726)

<a id="sym-27883"></a>

## UEnvironmentQueryGraphNode_Option::AllocateDefaultPins

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraphNode_Option.h, строка 19 · prototype

```
void UEnvironmentQueryGraphNode_Option::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0028.md#sym-27728)

<a id="sym-27884"></a>

## UEnvironmentQueryGraphNode_Option::PostPlacedNewNode

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraphNode_Option.h, строка 20 · prototype

```
void UEnvironmentQueryGraphNode_Option::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-0028.md#sym-27729)

<a id="sym-27885"></a>

## UEnvironmentQueryGraphNode_Option::GetNodeTitle

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraphNode_Option.h, строка 21 · prototype

```
FText UEnvironmentQueryGraphNode_Option::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27733)

<a id="sym-27886"></a>

## UEnvironmentQueryGraphNode_Option::GetDescription

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraphNode_Option.h, строка 22 · prototype

```
FText UEnvironmentQueryGraphNode_Option::GetDescription() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27734)

<a id="sym-27887"></a>

## UEnvironmentQueryGraphNode_Option::PrepareForCopying

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraphNode_Option.h, строка 24 · prototype

```
void UEnvironmentQueryGraphNode_Option::PrepareForCopying()
```

[Разбор связанной реализации](symbols-0028.md#sym-27731)

<a id="sym-27888"></a>

## UEnvironmentQueryGraphNode_Option::UpdateNodeClassData

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraphNode_Option.h, строка 25 · prototype

```
void UEnvironmentQueryGraphNode_Option::UpdateNodeClassData()
```

[Разбор связанной реализации](symbols-0028.md#sym-27732)

<a id="sym-27889"></a>

## UEnvironmentQueryGraphNode_Option::GetNodeContextMenuActions

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraphNode_Option.h, строка 27 · prototype

```
void UEnvironmentQueryGraphNode_Option::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27735)

<a id="sym-27890"></a>

## UEnvironmentQueryGraphNode_Option::CreateAddTestSubMenu

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraphNode_Option.h, строка 28 · prototype

```
void UEnvironmentQueryGraphNode_Option::CreateAddTestSubMenu(class UToolMenu * Menu,UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27736)

<a id="sym-27891"></a>

## UEnvironmentQueryGraphNode_Option::CalculateWeights

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraphNode_Option.h, строка 30 · prototype

```
void UEnvironmentQueryGraphNode_Option::CalculateWeights()
```

[Разбор связанной реализации](symbols-0028.md#sym-27737)

<a id="sym-27892"></a>

## UEnvironmentQueryGraphNode_Option::UpdateNodeData

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraphNode_Option.h, строка 31 · prototype

```
void UEnvironmentQueryGraphNode_Option::UpdateNodeData()
```

[Разбор связанной реализации](symbols-0028.md#sym-27738)

<a id="sym-27893"></a>

## UEnvironmentQueryGraphNode_Option::ResetNodeOwner

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraphNode_Option.h, строка 35 · prototype

```
void UEnvironmentQueryGraphNode_Option::ResetNodeOwner()
```

[Разбор связанной реализации](symbols-0028.md#sym-27730)

<a id="sym-27894"></a>

## UEnvironmentQueryGraphNode_Root::LogDebugMessage

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraphNode_Root.h, строка 18 · prototype

```
void UEnvironmentQueryGraphNode_Root::LogDebugMessage(const FString & Message)
```

[Разбор связанной реализации](symbols-0028.md#sym-27742)

<a id="sym-27895"></a>

## UEnvironmentQueryGraphNode_Root::LogDebugError

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraphNode_Root.h, строка 19 · prototype

```
void UEnvironmentQueryGraphNode_Root::LogDebugError(const FString & Message)
```

[Разбор связанной реализации](symbols-0028.md#sym-27743)

<a id="sym-27896"></a>

## UEnvironmentQueryGraphNode_Root::AllocateDefaultPins

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraphNode_Root.h, строка 21 · prototype

```
void UEnvironmentQueryGraphNode_Root::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0028.md#sym-27740)

<a id="sym-27897"></a>

## UEnvironmentQueryGraphNode_Root::GetNodeTitle

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraphNode_Root.h, строка 22 · prototype

```
FText UEnvironmentQueryGraphNode_Root::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27741)

<a id="sym-27898"></a>

## UEnvironmentQueryGraphNode_Root::HasErrors

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraphNode_Root.h, строка 23 · function

```
bool UEnvironmentQueryGraphNode_Root::HasErrors() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-27899"></a>

## UEnvironmentQueryGraphNode_Test::InitializeInstance

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraphNode_Test.h, строка 28 · prototype

```
void UEnvironmentQueryGraphNode_Test::InitializeInstance()
```

[Разбор связанной реализации](symbols-0028.md#sym-27745)

<a id="sym-27900"></a>

## UEnvironmentQueryGraphNode_Test::GetNodeTitle

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraphNode_Test.h, строка 29 · prototype

```
FText UEnvironmentQueryGraphNode_Test::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27746)

<a id="sym-27901"></a>

## UEnvironmentQueryGraphNode_Test::GetDescription

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraphNode_Test.h, строка 30 · prototype

```
FText UEnvironmentQueryGraphNode_Test::GetDescription() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27747)

<a id="sym-27902"></a>

## UEnvironmentQueryGraphNode_Test::SetDisplayedWeight

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/Public/EnvironmentQueryGraphNode_Test.h, строка 32 · prototype

```
void UEnvironmentQueryGraphNode_Test::SetDisplayedWeight(float Pct,bool bNamed)
```

[Разбор связанной реализации](symbols-0028.md#sym-27748)

<a id="sym-27903"></a>

## UHTNBrainComponent::UHTNBrainComponent

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/AI/HTNBrainComponent.cpp, строка 8 · function

```
UHTNBrainComponent::UHTNBrainComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-27904"></a>

## FGameplayDebuggerCategory_HTN::FGameplayDebuggerCategory_HTN

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/Debug/GameplayDebuggerCategory_HTN.cpp, строка 7 · function

```
FGameplayDebuggerCategory_HTN::FGameplayDebuggerCategory_HTN()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-27905"></a>

## FGameplayDebuggerCategory_HTN::MakeInstance

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/Debug/GameplayDebuggerCategory_HTN.cpp, строка 11 · function

```
TSharedRef<FGameplayDebuggerCategory> FGameplayDebuggerCategory_HTN::MakeInstance()
```

AST · строки 11–14

```
13 Возвращает MakeShareable(new FGameplayDebuggerCategory_HTN())
```

<a id="sym-27906"></a>

## FGameplayDebuggerCategory_HTN::CollectData

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/Debug/GameplayDebuggerCategory_HTN.cpp, строка 16 · function

```
void FGameplayDebuggerCategory_HTN::CollectData(APlayerController * OwnerPC,AActor * DebugActor)
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-27907"></a>

## FGameplayDebuggerCategory_HTN::DrawData

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/Debug/GameplayDebuggerCategory_HTN.cpp, строка 20 · function

```
void FGameplayDebuggerCategory_HTN::DrawData(APlayerController * OwnerPC,FGameplayDebuggerCanvasContext & CanvasContext)
```

AST · строки 20–23

```
21 Пустое тело функции.
```

<a id="sym-27908"></a>

## FHTNDebug::HTNWorldStateCheckToString

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/Debug/HTNDebug.cpp, строка 9 · function

```
FString FHTNDebug::HTNWorldStateCheckToString(const EHTNWorldStateCheck Value)
```

AST · строки 9–13

```
11 Объявляет — static const UEnum* EnumType = StaticEnum<EHTNWorldStateCheck>();
12 Возвращает EnumType->GetNameStringByIndex(static_cast<uint32>(Value))
```

<a id="sym-27909"></a>

## FHTNDebug::HTNWorldStateOperationToString

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/Debug/HTNDebug.cpp, строка 15 · function

```
FString FHTNDebug::HTNWorldStateOperationToString(const EHTNWorldStateOperation Value)
```

AST · строки 15–19

```
17 Объявляет — static const UEnum* EnumType = StaticEnum<EHTNWorldStateOperation>();
18 Возвращает EnumType->GetNameStringByIndex(static_cast<uint32>(Value))
```

<a id="sym-27910"></a>

## FHTNDebug::GetTaskName

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/Debug/HTNDebug.cpp, строка 21 · function

```
FName FHTNDebug::GetTaskName(const FHTNDomain & Domain,const FHTNPolicy::FTaskID TaskID)
```

Возвращает результат Domain.GetTaskName с аргументами TaskID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает Domain.GetTaskName(TaskID)
```

<a id="sym-27911"></a>

## FHTNDebug::GetTaskName

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/Debug/HTNDebug.cpp, строка 26 · function

```
FName FHTNDebug::GetTaskName(const FHTNBuilder_Domain & DomainBuilder,const FHTNPolicy::FTaskID TaskID)
```

Возвращает результат DomainBuilder.DomainInstance->GetTaskName с аргументами TaskID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает DomainBuilder.DomainInstance->GetTaskName(TaskID)
```

<a id="sym-27912"></a>

## FHTNDebug::GetDescription

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/Debug/HTNDebug.cpp, строка 31 · function

```
FString FHTNDebug::GetDescription(const FHTNDomain & Domain,const TArray<FHTNPolicy::FTaskID> & TaskIDs,const FString & Delimiter,const int32 CurrentTaskIndex)
```

AST · строки 31–56

```
33 Объявляет — FString Description;
34 Ветка препроцессора — #if WITH_HTN_DEBUG
35   Цикл — for (int32 TaskIndex = 0; TaskIndex < TaskIDs.Num(); ++TaskIndex)
37     Объявляет — const FHTNPolicy::FTaskID TaskID = TaskIDs[TaskIndex];
38     Обновляет Description операцией += с FString::Printf(TEXT("%s%s%s") , (CurrentTaskIndex == TaskIndex) ? TEXT("* ") : TEXT("") , *Domain.GetTaskName(TaskID).ToString() , *Delimiter )
44   Ветка препроцессора — #else
45     Цикл — for (int32 TaskIndex = 0; TaskIndex < TaskIDs.Num(); ++TaskIndex)
47       Объявляет — const FHTNPolicy::FTaskID TaskID = TaskIDs[TaskIndex];
48       Обновляет Description операцией += с FString::Printf(TEXT("%s%d%s") , (CurrentTaskIndex == TaskIndex) ? TEXT("* ") : TEXT("") , int32(TaskID) , *Delimiter )
55 Возвращает Description
```

<a id="sym-27913"></a>

## FHTNBuilder_Domain::FHTNBuilder_Domain

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNBuilder.cpp, строка 9 · function

```
FHTNBuilder_Domain::FHTNBuilder_Domain()
```

AST · строки 9–14

```
10 Инициализирует — : DomainInstance(new FHTNDomain()) , RootTaskName(NAME_None)
12 Пустое тело функции.
```

<a id="sym-27914"></a>

## FHTNBuilder_Domain::FHTNBuilder_Domain

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNBuilder.cpp, строка 16 · function

```
FHTNBuilder_Domain::FHTNBuilder_Domain(const TSharedPtr<FHTNDomain> & InDomain)
```

AST · строки 16–20

```
17 Инициализирует — : DomainInstance(InDomain)
18 Пустое тело функции.
```

<a id="sym-27915"></a>

## FHTNBuilder_Domain::AddCompositeTask

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNBuilder.cpp, строка 22 · function

```
FHTNBuilder_CompositeTask & FHTNBuilder_Domain::AddCompositeTask(const FName & TaskName)
```

Возвращает результат CompositeTasks.FindOrAdd с аргументами TaskName. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 22–25

```
24 Возвращает CompositeTasks.FindOrAdd(TaskName)
```

<a id="sym-27916"></a>

## FHTNBuilder_Domain::AddPrimitiveTask

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNBuilder.cpp, строка 27 · function

```
FHTNBuilder_PrimitiveTask & FHTNBuilder_Domain::AddPrimitiveTask(const FName & TaskName)
```

Возвращает результат PrimitiveTasks.FindOrAdd с аргументами TaskName. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 27–30

```
29 Возвращает PrimitiveTasks.FindOrAdd(TaskName)
```

<a id="sym-27917"></a>

## FHTNBuilder_Domain::FindPrimitiveTask

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNBuilder.cpp, строка 32 · function

```
FHTNBuilder_PrimitiveTask * FHTNBuilder_Domain::FindPrimitiveTask(const FName & TaskName)
```

Возвращает результат PrimitiveTasks.Find с аргументами TaskName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает PrimitiveTasks.Find(TaskName)
```

<a id="sym-27918"></a>

## FHTNBuilder_Domain::FindCompositeTask

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNBuilder.cpp, строка 37 · function

```
FHTNBuilder_CompositeTask * FHTNBuilder_Domain::FindCompositeTask(const FName & TaskName)
```

Возвращает результат CompositeTasks.Find с аргументами TaskName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает CompositeTasks.Find(TaskName)
```

<a id="sym-27919"></a>

## FHTNBuilder_Domain::Compile

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNBuilder.cpp, строка 42 · function

```
bool FHTNBuilder_Domain::Compile()
```

AST · строки 42–223

```
44 Объявляет — FHTNDomain& Domain = *DomainInstance;
45 Вызывает Domain.Reset()
48 Объявляет — uint32 MemoryRequired = 16;
49 Цикл — for (auto It = PrimitiveTasks.CreateConstIterator(); It; ++It)
51   Объявляет — const FHTNBuilder_PrimitiveTask& PrimitiveTaskBuilder = It->Value;
52   Обновляет MemoryRequired операцией += с sizeof(FHTNPrimitiveTask)
53   Обновляет MemoryRequired операцией += с sizeof(FHTNEffect)* PrimitiveTaskBuilder.Effects.Num()
56 Цикл — for (auto It = CompositeTasks.CreateIterator(); It; ++It)
58   Объявляет — FHTNBuilder_CompositeTask& CompositeTaskBuilder = It->Value;
59   Обновляет MemoryRequired операцией += с sizeof(FHTNCompositeTask)
60   Обновляет MemoryRequired операцией += с sizeof(FHTNMethod) * CompositeTaskBuilder.Methods.Num()
62   Перебор — for (/*const */FHTNBuilder_Method& Method : CompositeTaskBuilder.Methods)
64     Обновляет MemoryRequired операцией += с sizeof(FHTNPolicy::FTaskID) * Method.Tasks.Num()
65     Обновляет MemoryRequired операцией += с sizeof(FHTNCondition) * Method.Conditions.Num()
69 Объявляет — constexpr std::size_t MemoryAlignment = FMath::Max(FMath::Max3(alignof(FHTNPrimitiveTask), alignof(FHTNEffect), alignof(FHTNMethod)), FMath::Max(alignof(FHTNPolicy::FTaskID), alignof(FHTNCondition)));
72 Объявляет — uint8* CompiledData = static_cast<uint8*>(FMemory::Malloc(MemoryRequired, MemoryAlignment));
73 Объявляет — uint8* CurrentAddress = CompiledData;
75 Цикл — for (auto It = PrimitiveTasks.CreateConstIterator(); It; ++It)
77   Объявляет — const FHTNBuilder_PrimitiveTask& PrimitiveTaskBuilder = It->Value;
78   Объявляет — FHTNPrimitiveTask* Task = new(CurrentAddress) FHTNPrimitiveTask();
80   Вызывает Domain.TaskNameMap.Add(It->Key, (CurrentAddress - CompiledData) / sizeof(uint8))
82   Записывает в Task->ActionID значение IntCastChecked<FHTNPolicy::FActionID>(PrimitiveTaskBuilder.ActionID)
83   Записывает в Task->Parameter значение PrimitiveTaskBuilder.Parameter
84   Объявляет — const int32 EffectsNum = PrimitiveTaskBuilder.Effects.Num();
85   Записывает в Task->EffectsCount значение IntCastChecked<uint8>(EffectsNum)
87   Обновляет CurrentAddress операцией += с sizeof(FHTNPrimitiveTask)
89   Если (EffectsNum)
91     Записывает в Task->Effects значение (FHTNEffect*)CurrentAddress
92     Вызывает FMemory::Memcpy(Task->Effects, PrimitiveTaskBuilder.Effects.GetData(), EffectsNum * sizeof(FHTNEffect))
93     Обновляет CurrentAddress операцией += с sizeof(FHTNEffect) * EffectsNum
97 Записывает в Domain.FirstCompositeTaskID значение (CurrentAddress - CompiledData) / sizeof(uint8)
99 Цикл — for (auto It = CompositeTasks.CreateConstIterator(); It; ++It)
101   Объявляет — const FHTNBuilder_CompositeTask& CompositeTaskBuilder = It->Value;
102   Объявляет — FHTNCompositeTask* Task = new(CurrentAddress) FHTNCompositeTask();
104   Вызывает Domain.TaskNameMap.Add(It->Key, (CurrentAddress - CompiledData) / sizeof(uint8))
106   Объявляет — const int32 MethodsCount = CompositeTaskBuilder.Methods.Num();
107   Записывает в Task->MethodsCount значение IntCastChecked<uint8>(MethodsCount)
109   Обновляет CurrentAddress операцией += с sizeof(FHTNCompositeTask)
111   Если (MethodsCount > 0)
113     Записывает в Task->Methods значение (FHTNMethod*)CurrentAddress
115     Обновляет CurrentAddress операцией += с sizeof(FHTNMethod) * MethodsCount
117     Цикл — for (int32 MethodIndex = 0; MethodIndex < MethodsCount; ++MethodIndex)
119       Объявляет — const FHTNBuilder_Method& MethodBuilder = CompositeTaskBuilder.Methods[MethodIndex];
121       Объявляет — FHTNMethod* Method = new (&Task->Methods[MethodIndex]) FHTNMethod();
122       Записывает в Method->ConditionsCount значение IntCastChecked<uint8>(MethodBuilder.Conditions.Num())
123       Записывает в Method->TasksCount значение IntCastChecked<uint8>(MethodBuilder.Tasks.Num())
125       Если (Method->ConditionsCount > 0)
127         Записывает в Method->Conditions значение (FHTNCondition*)CurrentAddress
128         Вызывает FMemory::Memcpy(Method->Conditions, MethodBuilder.Conditions.GetData(), Method->ConditionsCount * sizeof(FHTNCondition))
129         Обновляет CurrentAddress операцией += с sizeof(FHTNCondition) * Method->ConditionsCount
132       Если (Method->TasksCount > 0)
134         Записывает в Method->Tasks значение (FHTNPolicy::FTaskID*)CurrentAddress
137         Обновляет CurrentAddress операцией += с sizeof(FHTNPolicy::FTaskID) * Method->TasksCount
149 Записывает в Domain.RawData значение CompiledData
150 Объявляет — uint32 MemoryUsed = (CurrentAddress - CompiledData) / sizeof(uint8);
152 Объявляет — bool bIssuesFound = false;
154 Цикл — for (auto It = CompositeTasks.CreateConstIterator(); It; ++It)
156   Если (bIssuesFound)
158     Выходит из ближайшего цикла или switch — break;
161   Объявляет — const FHTNBuilder_CompositeTask& CompositeTaskBuilder = It->Value;
162   Объявляет — const FHTNPolicy::FTaskID CompositeTaskID = Domain.FindTaskID(It->Key);
163   Объявляет — const FHTNCompositeTask& CompositeTask = Domain.GetCompositeTask(CompositeTaskID);
165   Цикл — for (int32 MethodIndex = 0; MethodIndex < CompositeTask.MethodsCount; ++MethodIndex)
167     Объявляет — const FHTNBuilder_Method& MethodBuilder = CompositeTaskBuilder.Methods[MethodIndex];
168     Объявляет — FHTNMethod& Method = CompositeTask.Methods[MethodIndex];
169     Цикл — for (int32 TaskIndex = 0; TaskIndex < Method.TasksCount; ++TaskIndex)
171       Объявляет — const FName TaskName = MethodBuilder.Tasks[TaskIndex];
172       Объявляет — FHTNPolicy::FTaskID TaskID = Domain.FindTaskID(TaskName);
173       Записывает в Method.Tasks[TaskIndex] значение TaskID
174       Записывает в bIssuesFound значение (TaskID == FHTNPolicy::InvalidTaskID)
175       Вызывает UE_CLOGF(bIssuesFound && !GIsAutomationTesting, LogHTNPlanner, Warning , "Task %ls of %ls[%d] not found! Make sure it's defined in your domain. Domain compilation aborted." , *TaskName.ToString(), *It->Key.ToString(), MethodIndex)
183 Если (bIssuesFound)
185   Вызывает Domain.ReleaseRawData()
186   Записывает в CompiledData значение nullptr
188 Иначе
188   Если (MemoryUsed > 0)
190     Вызывает Domain.TaskNameMap.Shrink()
192     Объявляет — FHTNPolicy::FTaskID* RootTaskID = Domain.TaskNameMap.Find(RootTaskName);
193     Если (RootTaskID)
195       Записывает в Domain.RootTaskID значение *RootTaskID
197     Иначе
199       Вызывает UE_CLOGF(!GIsAutomationTesting, LogHTNPlanner, Warning , "Unable to find root task under the name %ls. Falling back to the first compound task, or first primitive task" , *RootTaskName.ToString())
202       Если (Domain.FirstCompositeTaskID != FHTNPolicy::InvalidTaskID)
204         Записывает в Domain.RootTaskID значение Domain.FirstCompositeTaskID
206       Иначе
208         Записывает в Domain.RootTaskID значение 0
212     Ветка препроцессора — #if WITH_HTN_DEBUG
214       Цикл — for (auto It = Domain.TaskNameMap.CreateConstIterator(); It; ++It)
216         Вызывает Domain.TaskIDToName.Add(It->Value, It->Key)
218       Вызывает Domain.TaskIDToName.Shrink()
222 Возвращает (bIssuesFound == false)
```

<a id="sym-27920"></a>

## FHTNBuilder_Domain::Decompile

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNBuilder.cpp, строка 225 · function

```
void FHTNBuilder_Domain::Decompile()
```

AST · строки 225–288

```
227 Если (DomainInstance.IsValid() == false)
229   Завершает вызов без значения
232 Объявляет — const FHTNDomain& Domain = *DomainInstance;
233 Объявляет — TMap<FHTNPolicy::FTaskID, FName> IDToName;
236 Цикл — for (auto It = Domain.TaskNameMap.CreateConstIterator(); It; ++It)
238   Вызывает IDToName.Add(It->Value, It->Key)
240   Если (Domain.IsPrimitiveTask(It->Value))
242     Объявляет — const FHTNPrimitiveTask& PrimitiveTask = Domain.GetPrimitiveTask(It->Value);
243     Объявляет — FHTNBuilder_PrimitiveTask& TaskBuilder = AddPrimitiveTask(It->Key);
244     Записывает в TaskBuilder.ActionID значение PrimitiveTask.ActionID
245     Записывает в TaskBuilder.Parameter значение PrimitiveTask.Parameter
246     Цикл — for (int32 EffectIndex = 0; EffectIndex < PrimitiveTask.EffectsCount; ++EffectIndex)
248       Вызывает TaskBuilder.AddEffect(PrimitiveTask.Effects[EffectIndex])
251   Иначе
254     Вызывает AddCompositeTask(It->Key)
258 Цикл — for (auto It = CompositeTasks.CreateIterator(); It; ++It)
260   Объявляет — FHTNBuilder_CompositeTask& CompositeTaskBuilder = It->Value;
261   Объявляет — const FHTNPolicy::FTaskID TaskID = Domain.FindTaskID(It->Key);
262   Объявляет — const FHTNCompositeTask& CompositeTask = Domain.GetCompositeTask(TaskID);
264   Цикл — for (int32 MethodIndex = 0; MethodIndex < CompositeTask.MethodsCount; ++MethodIndex)
266     Объявляет — FHTNBuilder_Method& MethodBuilder = CompositeTaskBuilder.AddMethod();
267     Объявляет — FHTNMethod& Method = CompositeTask.Methods[MethodIndex];
269     Цикл — for (int32 ConditionIndex = 0; ConditionIndex < Method.ConditionsCount; ++ConditionIndex)
271       Вызывает MethodBuilder.Conditions.Add(Method.Conditions[ConditionIndex])
274     Цикл — for (int32 TaskIndex = 0; TaskIndex < Method.TasksCount; ++TaskIndex)
276       Объявляет — const FName* TaskName = IDToName.Find(Method.Tasks[TaskIndex]);
277       Если (TaskName)
279         Вызывает MethodBuilder.AddTask(*TaskName)
281       Иначе
```

<a id="sym-27921"></a>

## FHTNBuilder_Domain::GetDebugDescription

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNBuilder.cpp, строка 290 · function

```
FString FHTNBuilder_Domain::GetDebugDescription() const
```

AST · строки 290–340

```
292 Объявляет — FString Description;
293 Ветка препроцессора — #if WITH_HTN_DEBUG
294   Цикл — for (auto It = CompositeTasks.CreateConstIterator(); It; ++It)
296     Обновляет Description операцией += с FString::Printf(TEXT("%s:\n"), *It->Key.ToString())
297     Перебор — for (const FHTNBuilder_Method& Method : It->Value.Methods)
299       Если (Method.Conditions.Num() > 0)
301         Объявляет — FString ConditionsDesc = FString::Printf(TEXT("? %s"), *FHTNDebug::GetDescription(Method.Conditions[0]));
302         Цикл — for (int32 ConditionIndex = 1; ConditionIndex < Method.Conditions.Num(); ++ConditionIndex)
304           Обновляет ConditionsDesc операцией += с FString::Printf(TEXT(" AND %s"), *FHTNDebug::GetDescription(Method.Conditions[ConditionIndex]))
306         Обновляет Description операцией += с FString::Printf(TEXT("\t%s:\n"), *ConditionsDesc)
308       Иначе
310         Обновляет Description операцией += с TEXT("\t[conditionless]\n")
313       Перебор — for (const FName& TaskName : Method.Tasks)
315         Обновляет Description операцией += с FString::Printf(TEXT("\t\t%s\n"), *TaskName.ToString())
320   Цикл — for (auto It = PrimitiveTasks.CreateConstIterator(); It; ++It)
322     Обновляет Description операцией += с FString::Printf(TEXT("%s:\n"), *It->Key.ToString())
323     Обновляет Description операцией += с FString::Printf(TEXT("\tOp: %d param: %d\n"), It->Value.ActionID, It->Value.Parameter)
325     Если (It->Value.Effects.Num() > 0)
327       Цикл — for (int32 EffectIndex = 1; EffectIndex < It->Value.Effects.Num(); ++EffectIndex)
329         Обновляет Description операцией += с FString::Printf(TEXT("\t\t[%s]\n"), *FHTNDebug::GetDescription(It->Value.Effects[EffectIndex]))
332     Иначе
334       Обновляет Description операцией += с TEXT("\t\t[no effect]\n")
339 Возвращает Description
```

<a id="sym-27922"></a>

## DEFINE_LOG_CATEGORY

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogHTNPlanner)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-27923"></a>

## FHTNWorldState::FHTNWorldState

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 18 · function

```
FHTNWorldState::FHTNWorldState(const uint32 WorldStateSize)
```

AST · строки 18–24

```
20 Если (WorldStateSize)
22   Вызывает Values.AddZeroed(WorldStateSize)
```

<a id="sym-27924"></a>

## FHTNWorldState::~FHTNWorldState

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 26 · function

```
FHTNWorldState::~FHTNWorldState()
```

AST · строки 26–29

```
27 Пустое тело функции.
```

<a id="sym-27925"></a>

## FHTNWorldState::Reinit

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 31 · function

```
void FHTNWorldState::Reinit(const uint32 NewWorldStateSize)
```

AST · строки 31–35

```
33 Вызывает Values.Reset(NewWorldStateSize)
34 Вызывает Values.AddZeroed(NewWorldStateSize)
```

<a id="sym-27926"></a>

## FHTNWorldStateOperations::GetValue

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 40 · function

```
const FHTNPolicy::FWSValue FHTNWorldStateOperations::GetValue(TValues * Values,const TOperation & Operation)
```

Границы Ctags · строки 40–43

```
42 Возвращает Operation.IsRHSAbsolute() ? Operation.Value : Values[Operation.KeyRightHand]
```

<a id="sym-27927"></a>

## FHTNWorldStateOperations::CheckLess

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 45 · function

```
bool FHTNWorldStateOperations::CheckLess(const FHTNPolicy::FWSValue * Values,const FHTNCondition & Condition)
```

AST · строки 45–48

```
47 Возвращает Values[Condition.KeyLeftHand] < GetValue(Values, Condition)
```

<a id="sym-27928"></a>

## FHTNWorldStateOperations::CheckLessOrEqual

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 50 · function

```
bool FHTNWorldStateOperations::CheckLessOrEqual(const FHTNPolicy::FWSValue * Values,const FHTNCondition & Condition)
```

AST · строки 50–53

```
52 Возвращает Values[Condition.KeyLeftHand] <= GetValue(Values, Condition)
```

<a id="sym-27929"></a>

## FHTNWorldStateOperations::CheckEqual

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 55 · function

```
bool FHTNWorldStateOperations::CheckEqual(const FHTNPolicy::FWSValue * Values,const FHTNCondition & Condition)
```

AST · строки 55–58

```
57 Возвращает Values[Condition.KeyLeftHand] == GetValue(Values, Condition)
```

<a id="sym-27930"></a>

## FHTNWorldStateOperations::CheckNotEqual

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 60 · function

```
bool FHTNWorldStateOperations::CheckNotEqual(const FHTNPolicy::FWSValue * Values,const FHTNCondition & Condition)
```

AST · строки 60–63

```
62 Возвращает Values[Condition.KeyLeftHand] != GetValue(Values, Condition)
```

<a id="sym-27931"></a>

## FHTNWorldStateOperations::CheckGreaterOrEqual

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 65 · function

```
bool FHTNWorldStateOperations::CheckGreaterOrEqual(const FHTNPolicy::FWSValue * Values,const FHTNCondition & Condition)
```

AST · строки 65–68

```
67 Возвращает Values[Condition.KeyLeftHand] >= GetValue(Values, Condition)
```

<a id="sym-27932"></a>

## FHTNWorldStateOperations::CheckGreater

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 70 · function

```
bool FHTNWorldStateOperations::CheckGreater(const FHTNPolicy::FWSValue * Values,const FHTNCondition & Condition)
```

AST · строки 70–73

```
72 Возвращает Values[Condition.KeyLeftHand] > GetValue(Values, Condition)
```

<a id="sym-27933"></a>

## FHTNWorldStateOperations::CheckIsTrue

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 75 · function

```
bool FHTNWorldStateOperations::CheckIsTrue(const FHTNPolicy::FWSValue * Values,const FHTNCondition & Condition)
```

AST · строки 75–78

```
77 Возвращает Values[Condition.KeyLeftHand] != 0
```

<a id="sym-27934"></a>

## FHTNWorldStateOperations::OpSet

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 90 · function

```
void FHTNWorldStateOperations::OpSet(FHTNPolicy::FWSValue * Values,const FHTNEffect & Effect)
```

AST · строки 90–93

```
92 Записывает в Values[Effect.KeyLeftHand] значение GetValue(Values, Effect)
```

<a id="sym-27935"></a>

## FHTNWorldStateOperations::OpInc

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 95 · function

```
void FHTNWorldStateOperations::OpInc(FHTNPolicy::FWSValue * Values,const FHTNEffect & Effect)
```

AST · строки 95–98

```
97 Обновляет Values[Effect.KeyLeftHand] операцией += с GetValue(Values, Effect)
```

<a id="sym-27936"></a>

## FHTNWorldStateOperations::OpDec

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 100 · function

```
void FHTNWorldStateOperations::OpDec(FHTNPolicy::FWSValue * Values,const FHTNEffect & Effect)
```

AST · строки 100–103

```
102 Обновляет Values[Effect.KeyLeftHand] операцией -= с GetValue(Values, Effect)
```

<a id="sym-27937"></a>

## FHTNWorldStateOperations::FWSOperationsSetUp::FWSOperationsSetUp

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 114 · function

```
FHTNWorldStateOperations::FWSOperationsSetUp::FWSOperationsSetUp()
```

AST · строки 114–145

```
116 Вызывает OpFunctions.Reserve(uint8(EHTNWorldStateOperation::MAX))
117 Вызывает ensure(OpFunctions.Add(&OpSet) == int32(EHTNWorldStateOperation::Set))
118 Вызывает ensure(OpFunctions.Add(&OpInc) == int32(EHTNWorldStateOperation::Increase))
119 Вызывает ensure(OpFunctions.Add(&OpDec) == int32(EHTNWorldStateOperation::Decrease))
121 Вызывает CheckFunctions.Reserve(uint8(EHTNWorldStateCheck::MAX))
122 Вызывает ensure(CheckFunctions.Add(&CheckLess) == int32(EHTNWorldStateCheck::Less))
123 Вызывает ensure(CheckFunctions.Add(&CheckLessOrEqual) == int32(EHTNWorldStateCheck::LessOrEqual))
124 Вызывает ensure(CheckFunctions.Add(&CheckEqual) == int32(EHTNWorldStateCheck::Equal))
125 Вызывает ensure(CheckFunctions.Add(&CheckNotEqual) == int32(EHTNWorldStateCheck::NotEqual))
126 Вызывает ensure(CheckFunctions.Add(&CheckGreaterOrEqual) == int32(EHTNWorldStateCheck::GreaterOrEqual))
127 Вызывает ensure(CheckFunctions.Add(&CheckGreater) == int32(EHTNWorldStateCheck::Greater))
128 Вызывает ensure(CheckFunctions.Add(&CheckIsTrue) == int32(EHTNWorldStateCheck::IsTrue))
130 Ветка препроцессора — #if WITH_HTN_DEBUG
131   Вызывает OpNames.SetNum(uint8(EHTNWorldStateOperation::MAX))
132   Записывает в OpNames[int32(EHTNWorldStateOperation::Set)] значение TEXT("Set")
133   Записывает в OpNames[int32(EHTNWorldStateOperation::Increase)] значение TEXT("Increase")
134   Записывает в OpNames[int32(EHTNWorldStateOperation::Decrease)] значение TEXT("Decrease")
136   Вызывает CheckNames.SetNum(uint8(EHTNWorldStateCheck::MAX))
137   Записывает в CheckNames[int32(EHTNWorldStateCheck::Less)] значение TEXT("Less")
138   Записывает в CheckNames[int32(EHTNWorldStateCheck::LessOrEqual)] значение TEXT("LessOrEqual")
139   Записывает в CheckNames[int32(EHTNWorldStateCheck::Equal)] значение TEXT("Equal")
140   Записывает в CheckNames[int32(EHTNWorldStateCheck::NotEqual)] значение TEXT("NotEqual")
141   Записывает в CheckNames[int32(EHTNWorldStateCheck::GreaterOrEqual)] значение TEXT("GreaterOrEqual")
142   Записывает в CheckNames[int32(EHTNWorldStateCheck::Greater)] значение TEXT("Greater")
143   Записывает в CheckNames[int32(EHTNWorldStateCheck::IsTrue)] значение TEXT("IsTrue")
```

<a id="sym-27938"></a>

## FHTNWorldStateOperations::RegisterCustomCheckType

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 149 · function

```
FHTNPolicy::FWSOperationID FHTNWorldStateOperations::RegisterCustomCheckType(const FConditionFunctionPtr CustomConditionFunctionPtr,const FName & DebugName)
```

AST · строки 149–157

```
151 Объявляет — int32 OperationID = CheckFunctions.Add(CustomConditionFunctionPtr);
152 Вызывает ensure(OperationID != INDEX_NONE)
153 Ветка препроцессора — #if WITH_HTN_DEBUG
154   Вызывает ensure(OperationID == CheckNames.Add(DebugName))
156 Возвращает FHTNPolicy::FWSOperationID(OperationID)
```

<a id="sym-27939"></a>

## FHTNWorldStateOperations::RegisterCustomOperationType

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 159 · function

```
FHTNPolicy::FWSOperationID FHTNWorldStateOperations::RegisterCustomOperationType(const FOperationFunctionPtr CustomOperationFunctionPtr,const FName & DebugName)
```

AST · строки 159–167

```
161 Объявляет — int32 OperationID = OpFunctions.Add(CustomOperationFunctionPtr);
162 Вызывает ensure(OperationID != INDEX_NONE)
163 Ветка препроцессора — #if WITH_HTN_DEBUG
164   Вызывает ensure(OperationID == OpNames.Add(DebugName))
166 Возвращает FHTNPolicy::FWSOperationID(OperationID)
```

<a id="sym-27940"></a>

## FHTNDebug::GetDescription

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 173 · function

```
FString FHTNDebug::GetDescription(const FHTNCondition & Condition)
```

AST · строки 173–178

```
175 Возвращает Condition.IsRHSAbsolute() ? FString::Printf(TEXT("[%d] %s %d"), Condition.KeyLeftHand, *FHTNWorldStateOperations::CheckNames[Condition.Operation].ToString(), Condition.Value) : FString::Printf(TEXT("[%d] %s [%d]"), Condition.KeyLeftHand, *FHTNWorldStateOperations::CheckNames[Condition.Operation].ToString(), Condition.KeyRightHand)
```

<a id="sym-27941"></a>

## FHTNDebug::GetDescription

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 180 · function

```
FString FHTNDebug::GetDescription(const FHTNEffect & Effect)
```

AST · строки 180–185

```
182 Возвращает Effect.IsRHSAbsolute() ? FString::Printf(TEXT("[%d] %s %d"), Effect.KeyLeftHand, *FHTNWorldStateOperations::OpNames[Effect.Operation].ToString(), Effect.Value) : FString::Printf(TEXT("[%d] %s [%d]"), Effect.KeyLeftHand, *FHTNWorldStateOperations::OpNames[Effect.Operation].ToString(), Effect.KeyRightHand)
```

<a id="sym-27942"></a>

## FHTNWorldState::CheckCondition

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 189 · function

```
bool FHTNWorldState::CheckCondition(const FHTNCondition & Condition) const
```

AST · строки 189–192

```
191 Возвращает (*(FHTNWorldStateOperations::CheckFunctions[Condition.Operation]))(Values.GetData(), Condition)
```

<a id="sym-27943"></a>

## FHTNWorldState::ApplyEffect

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 194 · function

```
void FHTNWorldState::ApplyEffect(const FHTNEffect & Effect)
```

AST · строки 194–197

```
196 Вызывает (*(FHTNWorldStateOperations::OpFunctions[Effect.Operation]))(Values.GetData(), Effect)
```

<a id="sym-27944"></a>

## FHTNWorldState::GetValue

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 199 · function

```
bool FHTNWorldState::GetValue(const FHTNPolicy::FWSKey Key,FHTNPolicy::FWSValue & OutValue) const
```

AST · строки 199–208

```
201 Если (Key < FHTNPolicy::FWSKey(Values.Num()))
203   Записывает в OutValue значение Values[Key]
204   Возвращает true
207 Возвращает false
```

<a id="sym-27945"></a>

## FHTNWorldState::SetValue

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 210 · function

```
bool FHTNWorldState::SetValue(const FHTNPolicy::FWSKey Key,const FHTNPolicy::FWSValue InValue)
```

AST · строки 210–219

```
212 Если (Key < FHTNPolicy::FWSKey(Values.Num()))
214   Записывает в Values[Key] значение InValue
215   Возвращает true
218 Возвращает false
```

<a id="sym-27946"></a>

## FHTNCompositeTask::FindSatisfiedMethod

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 239 · function

```
int32 FHTNCompositeTask::FindSatisfiedMethod(const FHTNWorldState & WorldState,const int32 StartIndex) const
```

AST · строки 239–250

```
241 Цикл — for (int32 MethodIndex = StartIndex; MethodIndex < MethodsCount; ++MethodIndex)
243   Если (WorldState.CheckConditions(Methods[MethodIndex].Conditions, Methods[MethodIndex].ConditionsCount))
245     Возвращает MethodIndex
249 Возвращает INDEX_NONE
```

<a id="sym-27947"></a>

## FHTNDomain::FHTNDomain

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 255 · function

```
FHTNDomain::FHTNDomain()
```

AST · строки 255–260

```
257 Записывает в RawData значение nullptr
258 Записывает в FirstCompositeTaskID значение FHTNPolicy::InvalidTaskID
259 Записывает в RootTaskID значение FHTNPolicy::InvalidTaskID
```

<a id="sym-27948"></a>

## FHTNDomain::~FHTNDomain

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 262 · function

```
FHTNDomain::~FHTNDomain()
```

Передаёт управление ReleaseRawData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает ReleaseRawData()
```

<a id="sym-27949"></a>

## FHTNDomain::ReleaseRawData

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 267 · function

```
void FHTNDomain::ReleaseRawData()
```

AST · строки 267–274

```
269 Если (RawData)
271   Вызывает FMemory::Free(RawData)
272   Записывает в RawData значение nullptr
```

<a id="sym-27950"></a>

## FHTNDomain::Reset

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 276 · function

```
void FHTNDomain::Reset()
```

AST · строки 276–286

```
279 Вызывает ReleaseRawData()
280 Вызывает TaskNameMap.Reset()
281 Записывает в FirstCompositeTaskID значение FHTNPolicy::InvalidTaskID
282 Записывает в RootTaskID значение FHTNPolicy::InvalidTaskID
283 Ветка препроцессора — #if WITH_HTN_DEBUG
284   Вызывает TaskIDToName.Reset()
```

<a id="sym-27951"></a>

## FHTNDomain::FindTaskID

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 288 · function

```
FHTNPolicy::FTaskID FHTNDomain::FindTaskID(const FName & TaskName) const
```

AST · строки 288–292

```
290 Объявляет — const FHTNPolicy::FTaskID* TaskID = TaskNameMap.Find(TaskName);
291 Возвращает TaskID ? *TaskID : FHTNPolicy::InvalidTaskID
```

<a id="sym-27952"></a>

## FHTNDomain::GetTaskName

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNDomain.cpp, строка 294 · function

```
FName FHTNDomain::GetTaskName(const FHTNPolicy::FTaskID TaskID) const
```

AST · строки 294–302

```
296 Ветка препроцессора — #if WITH_HTN_DEBUG
297   Объявляет — const FName* Name = TaskIDToName.Find(TaskID);
298   Возвращает Name ? *Name : NAME_None
299   Ветка препроцессора — #else
300     Возвращает NAME_None
```

<a id="sym-27953"></a>

## FHTNPlanner::FHTNPlanner

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNPlanner.cpp, строка 17 · function

```
FHTNPlanner::FHTNPlanner()
```

AST · строки 17–20

```
18 Пустое тело функции.
```

<a id="sym-27954"></a>

## FHTNPlanner::GeneratePlan

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNPlanner.cpp, строка 22 · function

```
bool FHTNPlanner::GeneratePlan(const FHTNDomain & Domain,const FHTNWorldState & InitialWorldState,FHTNResult & Result,const FName & StartTaskName)
```

AST · строки 22–104

```
24 Вызывает SCOPE_CYCLE_COUNTER(STAT_HTN_Planning)
26 Объявляет — const FHTNPolicy::FTaskID StartTaskID = StartTaskName == NAME_None ? Domain.GetRootTaskID() : Domain.FindTaskID(StartTaskName);
28 Вызывает Result.Reset()
29 Вызывает Reset()
30 Операция — new(&CurrentState) FHTNRestorePoint(InitialWorldState)
32 Если (StartTaskID == FHTNPolicy::InvalidTaskID)
35   Вызывает UE_CLOGF(!GIsAutomationTesting, LogHTNPlanner, Warning, "Unable to find start task %ls. Make sure your Domain is compiled before using it for planning.", *StartTaskName.ToString())
36   Возвращает false
39 Вызывает TasksToProcess.Push(StartTaskID)
41 Объявляет — int32 NextMethod = 0;
43 Цикл с условием — while (TasksToProcess.Num() > 0)
47   Объявляет — const FHTNPolicy::FTaskID CurrentTaskID = TasksToProcess.Pop(EAllowShrinking::No);
49   Если (CurrentTaskID == FHTNPolicy::InvalidTaskID)
52     Выходит из ближайшего цикла или switch — break;
55   Если (Domain.IsCompositeTask(CurrentTaskID))
57     Объявляет — const FHTNCompositeTask& CompositeTask = Domain.GetCompositeTask(CurrentTaskID);
58     Объявляет — const int32 MethodIndex = CompositeTask.FindSatisfiedMethod(CurrentWorldState(), NextMethod);
60     Если (MethodIndex != INDEX_NONE)
62       Объявляет — const FHTNMethod& Method = CompositeTask.Methods[MethodIndex];
63       Вызывает RecordDecomposition(CurrentTaskID, MethodIndex)
68       Записывает в NextMethod значение 0
70       Цикл — for (int32 TaskIndex = Method.TasksCount - 1; TaskIndex >= 0; --TaskIndex)
72         Вызывает TasksToProcess.Push(Method.Tasks[TaskIndex])
75     Иначе
75       Если (CanRollBack())
77         Вызывает RestoreDecomposition()
78         Записывает в NextMethod значение GetMethodIndex() + 1
79         Вызывает TasksToProcess.Push(GetActiveTask())
82   Иначе
84     Объявляет — const FHTNPrimitiveTask& PrimitiveTask = Domain.GetPrimitiveTask(CurrentTaskID);
85     Вызывает CurrentWorldState().ApplyEffects(PrimitiveTask.Effects, PrimitiveTask.EffectsCount)
86     Вызывает AddToPlan(CurrentTaskID)
97 Объявляет — const bool bPlanningSuccessful = (TasksToProcess.Num() == 0);
98 Если (bPlanningSuccessful)
100   Вызывает Result.Set(Domain, GetPlan())
103 Возвращает bPlanningSuccessful
```

<a id="sym-27955"></a>

## FHTNResult::Set

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNPlanner.cpp, строка 109 · function

```
void FHTNResult::Set(const FHTNDomain & Domain,const TArray<FHTNPolicy::FTaskID> & TasksSequence)
```

AST · строки 109–120

```
111 Записывает в TaskIDs значение TasksSequence
112 Вызывает ActionsSequence.Reset()
113 Перебор — for (const FHTNPolicy::FTaskID TaskID : TasksSequence)
115   Если (ensure(TaskID != FHTNPolicy::InvalidTaskID && Domain.IsPrimitiveTask(TaskID)))
117     Вызывает ActionsSequence.Add(Domain.GetPrimitiveTask(TaskID))
```

<a id="sym-27956"></a>

## FHTNPlannerModule::StartupModule

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNPlannerModule.cpp, строка 19 · prototype

```
void FHTNPlannerModule::StartupModule()
```

Комментарий исходника

```
Begin IModuleInterface
```

<a id="sym-27957"></a>

## FHTNPlannerModule::ShutdownModule

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNPlannerModule.cpp, строка 20 · prototype

```
void FHTNPlannerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0028.md#sym-27959)

<a id="sym-27958"></a>

## IMPLEMENT_MODULE

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNPlannerModule.cpp, строка 23 · function

```
IMPLEMENT_MODULE(FHTNPlannerModule,HTNPlanner)
```

Границы Ctags · строки 23–32

```
27 Ветка препроцессора — #if WITH_GAMEPLAY_DEBUGGER
28   Объявляет — IGameplayDebugger& GameplayDebuggerModule = IGameplayDebugger::Get();
29   Вызывает GameplayDebuggerModule.RegisterCategory("HTN", IGameplayDebugger::FOnGetCategory::CreateStatic(&FGameplayDebuggerCategory_HTN::MakeInstance), EGameplayDebuggerCategoryState::EnabledInGameAndSimulate, 1)
30   Вызывает GameplayDebuggerModule.NotifyCategoriesChanged()
```

<a id="sym-27959"></a>

## FHTNPlannerModule::ShutdownModule

Plugins/AI/HTNPlanner/Source/HTNPlanner/Private/HTNPlannerModule.cpp, строка 34 · function

```
void FHTNPlannerModule::ShutdownModule()
```

AST · строки 34–47

```
39 Ветка препроцессора — #if WITH_GAMEPLAY_DEBUGGER
40   Если (IGameplayDebugger::IsAvailable())
42     Объявляет — IGameplayDebugger& GameplayDebuggerModule = IGameplayDebugger::Get();
43     Вызывает GameplayDebuggerModule.UnregisterCategory("HTN")
44     Вызывает GameplayDebuggerModule.NotifyCategoriesChanged()
```

<a id="sym-27960"></a>

## UHTNBrainComponent::UHTNBrainComponent

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/AI/HTNBrainComponent.h, строка 18 · prototype

```
UHTNBrainComponent::UHTNBrainComponent(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0028.md#sym-27903)

<a id="sym-27961"></a>

## FGameplayDebuggerCategory_HTN::FGameplayDebuggerCategory_HTN

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/Debug/GameplayDebuggerCategory_HTN.h, строка 15 · prototype

```
FGameplayDebuggerCategory_HTN::FGameplayDebuggerCategory_HTN()
```

[Разбор связанной реализации](symbols-0028.md#sym-27904)

<a id="sym-27962"></a>

## FGameplayDebuggerCategory_HTN::CollectData

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/Debug/GameplayDebuggerCategory_HTN.h, строка 17 · prototype

```
void FGameplayDebuggerCategory_HTN::CollectData(APlayerController * OwnerPC,AActor * DebugActor)
```

[Разбор связанной реализации](symbols-0028.md#sym-27906)

<a id="sym-27963"></a>

## FGameplayDebuggerCategory_HTN::DrawData

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/Debug/GameplayDebuggerCategory_HTN.h, строка 18 · prototype

```
void FGameplayDebuggerCategory_HTN::DrawData(APlayerController * OwnerPC,FGameplayDebuggerCanvasContext & CanvasContext)
```

[Разбор связанной реализации](symbols-0028.md#sym-27907)

<a id="sym-27964"></a>

## FGameplayDebuggerCategory_HTN::MakeInstance

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/Debug/GameplayDebuggerCategory_HTN.h, строка 20 · prototype

```
TSharedRef<FGameplayDebuggerCategory> FGameplayDebuggerCategory_HTN::MakeInstance()
```

[Разбор связанной реализации](symbols-0028.md#sym-27905)

<a id="sym-27965"></a>

## FHTNDebug::HTNWorldStateCheckToString

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/Debug/HTNDebug.h, строка 12 · prototype

```
FString FHTNDebug::HTNWorldStateCheckToString(const EHTNWorldStateCheck Value)
```

[Разбор связанной реализации](symbols-0028.md#sym-27908)

<a id="sym-27966"></a>

## FHTNDebug::HTNWorldStateOperationToString

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/Debug/HTNDebug.h, строка 13 · prototype

```
FString FHTNDebug::HTNWorldStateOperationToString(const EHTNWorldStateOperation Value)
```

[Разбор связанной реализации](symbols-0028.md#sym-27909)

<a id="sym-27967"></a>

## FHTNDebug::GetDescription

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/Debug/HTNDebug.h, строка 15 · prototype

```
FString FHTNDebug::GetDescription(const FHTNCondition & Condition)
```

[Разбор связанной реализации](symbols-0028.md#sym-27940)

<a id="sym-27968"></a>

## FHTNDebug::GetDescription

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/Debug/HTNDebug.h, строка 16 · prototype

```
FString FHTNDebug::GetDescription(const FHTNEffect & Effect)
```

[Разбор связанной реализации](symbols-0028.md#sym-27941)

<a id="sym-27969"></a>

## FHTNDebug::GetDescription

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/Debug/HTNDebug.h, строка 17 · prototype

```
FString FHTNDebug::GetDescription(const FHTNDomain & Domain,const TArray<FHTNPolicy::FTaskID> & TaskIDs,const FString & Delimiter=TEXT (", "),const int32 CurrentTaskIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0028.md#sym-27912)

<a id="sym-27970"></a>

## FHTNDebug::GetTaskName

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/Debug/HTNDebug.h, строка 19 · prototype

```
FName FHTNDebug::GetTaskName(const FHTNBuilder_Domain & DomainBuilder,const FHTNPolicy::FTaskID TaskID)
```

[Разбор связанной реализации](symbols-0028.md#sym-27911)

<a id="sym-27971"></a>

## FHTNDebug::GetTaskName

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/Debug/HTNDebug.h, строка 20 · prototype

```
FName FHTNDebug::GetTaskName(const FHTNDomain & Domain,const FHTNPolicy::FTaskID TaskID)
```

[Разбор связанной реализации](symbols-0028.md#sym-27910)

<a id="sym-27972"></a>

## FHTNBuilder_PrimitiveTask::SetOperator

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNBuilder.h, строка 14 · function

```
void FHTNBuilder_PrimitiveTask::SetOperator(const uint32 InActionID,const uint32 InParameter=0)
```

AST · строки 14–18

```
16 Записывает в ActionID значение InActionID
17 Записывает в Parameter значение InParameter
```

<a id="sym-27973"></a>

## FHTNBuilder_PrimitiveTask::SetOperator

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNBuilder.h, строка 21 · function

```
void FHTNBuilder_PrimitiveTask::SetOperator(const A InActionID,const B InParameter=B (0))
```

AST · строки 21–24

```
23 Вызывает SetOperator(uint32(InActionID), uint32(InParameter))
```

<a id="sym-27974"></a>

## FHTNBuilder_PrimitiveTask::AddEffect

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNBuilder.h, строка 26 · function

```
void FHTNBuilder_PrimitiveTask::AddEffect(const FHTNEffect & Effect)
```

Передаёт управление Effects.Add с аргументами Effect. Сам вызов записан как отдельная инструкция.

AST · строки 26–26

```
26 Вызывает Effects.Add(Effect)
```

<a id="sym-27975"></a>

## FHTNBuilder_Method::FHTNBuilder_Method

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNBuilder.h, строка 34 · function

```
FHTNBuilder_Method::FHTNBuilder_Method()
```

AST · строки 34–35

```
35 Пустое тело функции.
```

<a id="sym-27976"></a>

## FHTNBuilder_Method::FHTNBuilder_Method

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNBuilder.h, строка 36 · function

```
FHTNBuilder_Method::FHTNBuilder_Method(const FHTNCondition & InCondition)
```

AST · строки 36–42

```
38 Если (ensure(InCondition.IsValid()))
40   Вызывает Conditions.Add(InCondition)
```

<a id="sym-27977"></a>

## FHTNBuilder_Method::FHTNBuilder_Method

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNBuilder.h, строка 43 · function

```
FHTNBuilder_Method::FHTNBuilder_Method(const TArray<FHTNCondition> & InConditions)
```

AST · строки 43–45

```
44 Инициализирует — : Conditions(InConditions)
45 Пустое тело функции.
```

<a id="sym-27978"></a>

## FHTNBuilder_Method::AddTask

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNBuilder.h, строка 46 · function

```
void FHTNBuilder_Method::AddTask(const FName & TaskName)
```

Передаёт управление Tasks.Add с аргументами TaskName. Сам вызов записан как отдельная инструкция.

AST · строки 46–46

```
46 Вызывает Tasks.Add(TaskName)
```

<a id="sym-27979"></a>

## FHTNBuilder_CompositeTask::AddMethod

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNBuilder.h, строка 53 · function

```
FHTNBuilder_Method & FHTNBuilder_CompositeTask::AddMethod()
```

Границы Ctags · строки 53–56

```
55 Возвращает Methods[Methods.Add(FHTNBuilder_Method())]
```

<a id="sym-27980"></a>

## FHTNBuilder_CompositeTask::AddMethod

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNBuilder.h, строка 58 · function

```
FHTNBuilder_Method & FHTNBuilder_CompositeTask::AddMethod(const FHTNCondition & Condition)
```

Границы Ctags · строки 58–61

```
60 Возвращает Methods[Methods.Add(FHTNBuilder_Method(Condition))]
```

<a id="sym-27981"></a>

## FHTNBuilder_CompositeTask::AddMethod

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNBuilder.h, строка 63 · function

```
FHTNBuilder_Method & FHTNBuilder_CompositeTask::AddMethod(const TArray<FHTNCondition> & Conditions)
```

Границы Ctags · строки 63–66

```
65 Возвращает Methods[Methods.Add(FHTNBuilder_Method(Conditions))]
```

<a id="sym-27982"></a>

## FHTNBuilder_Domain::FHTNBuilder_Domain

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNBuilder.h, строка 73 · prototype

```
FHTNBuilder_Domain::FHTNBuilder_Domain()
```

[Разбор связанной реализации](symbols-0028.md#sym-27913)

<a id="sym-27983"></a>

## FHTNBuilder_Domain::FHTNBuilder_Domain

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNBuilder.h, строка 74 · prototype

```
FHTNBuilder_Domain::FHTNBuilder_Domain(const TSharedPtr<FHTNDomain> & InDomain)
```

[Разбор связанной реализации](symbols-0028.md#sym-27914)

<a id="sym-27984"></a>

## FHTNBuilder_Domain::SetRootName

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNBuilder.h, строка 76 · function

```
void FHTNBuilder_Domain::SetRootName(const FName InRootName)
```

Выполняет присваивание RootTaskName из InRootName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–76

```
76 Записывает в RootTaskName значение InRootName
```

<a id="sym-27985"></a>

## FHTNBuilder_Domain::AddCompositeTask

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNBuilder.h, строка 77 · prototype

```
FHTNBuilder_CompositeTask & FHTNBuilder_Domain::AddCompositeTask(const FName & TaskName)
```

[Разбор связанной реализации](symbols-0028.md#sym-27915)

<a id="sym-27986"></a>

## FHTNBuilder_Domain::AddPrimitiveTask

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNBuilder.h, строка 78 · prototype

```
FHTNBuilder_PrimitiveTask & FHTNBuilder_Domain::AddPrimitiveTask(const FName & TaskName)
```

[Разбор связанной реализации](symbols-0028.md#sym-27916)

<a id="sym-27987"></a>

## FHTNBuilder_Domain::FindCompositeTask

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNBuilder.h, строка 80 · prototype

```
FHTNBuilder_CompositeTask * FHTNBuilder_Domain::FindCompositeTask(const FName & TaskName)
```

[Разбор связанной реализации](symbols-0028.md#sym-27918)

<a id="sym-27988"></a>

## FHTNBuilder_Domain::FindPrimitiveTask

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNBuilder.h, строка 81 · prototype

```
FHTNBuilder_PrimitiveTask * FHTNBuilder_Domain::FindPrimitiveTask(const FName & TaskName)
```

[Разбор связанной реализации](symbols-0028.md#sym-27917)

<a id="sym-27989"></a>

## FHTNBuilder_Domain::GetRootAsCompositeTask

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNBuilder.h, строка 83 · function

```
FHTNBuilder_CompositeTask * FHTNBuilder_Domain::GetRootAsCompositeTask()
```

Возвращает результат FindCompositeTask с аргументами RootTaskName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает FindCompositeTask(RootTaskName)
```

<a id="sym-27990"></a>

## FHTNBuilder_Domain::GetRootAsPrimitiveTask

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNBuilder.h, строка 84 · function

```
FHTNBuilder_PrimitiveTask * FHTNBuilder_Domain::GetRootAsPrimitiveTask()
```

Возвращает результат FindPrimitiveTask с аргументами RootTaskName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает FindPrimitiveTask(RootTaskName)
```

<a id="sym-27991"></a>

## FHTNBuilder_Domain::Compile

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNBuilder.h, строка 89 · prototype

```
bool FHTNBuilder_Domain::Compile()
```

[Разбор связанной реализации](symbols-0028.md#sym-27919)

Комментарий исходника

```
Optimizes stored information. After the Domain is compiled
it's impossible to extend it
@return true if compilation was successful. False otherwise, look for warnings and errors in the log
```

<a id="sym-27992"></a>

## FHTNBuilder_Domain::Decompile

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNBuilder.h, строка 91 · prototype

```
void FHTNBuilder_Domain::Decompile()
```

[Разбор связанной реализации](symbols-0028.md#sym-27920)

Комментарий исходника

```
Using DomainInstance information populate this domain builder instance
```

<a id="sym-27993"></a>

## FHTNBuilder_Domain::GetDebugDescription

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNBuilder.h, строка 93 · prototype

```
FString FHTNBuilder_Domain::GetDebugDescription() const
```

[Разбор связанной реализации](symbols-0028.md#sym-27921)

<a id="sym-27994"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHTNPlanner,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-27995"></a>

## THTNWorldStateOperation::THTNWorldStateOperation

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 68 · function

```
THTNWorldStateOperation::THTNWorldStateOperation(const FHTNPolicy::FWSKey InKeyLeftHand=FHTNPolicy::InvalidWSKey,const FHTNPolicy::FWSOperationID InOperation=FHTNPolicy::InvalidWSOperation)
```

AST · строки 68–71

```
69 Инициализирует — : Operation(FHTNPolicy::FWSOperationID(InOperation)), KeyLeftHand(InKeyLeftHand), KeyRightHand(FHTNPolicy::InvalidWSKey), Value(FHTNPolicy::DefaultValue)
70 Пустое тело функции.
```

<a id="sym-27996"></a>

## THTNWorldStateOperation::THTNWorldStateOperation

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 73 · function

```
THTNWorldStateOperation::THTNWorldStateOperation(const FHTNPolicy::FWSKey InKeyLeftHand,const FOperationEnum InOperation)
```

AST · строки 73–76

```
74 Инициализирует — : THTNWorldStateOperation(InKeyLeftHand, FHTNPolicy::FWSOperationID(InOperation))
75 Пустое тело функции.
```

<a id="sym-27997"></a>

## THTNWorldStateOperation::THTNWorldStateOperation

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 79 · function

```
THTNWorldStateOperation::THTNWorldStateOperation(const TAlternativeKey InKeyLeftHand,const FOperationEnum InOperation=FOperationEnum::MAX)
```

AST · строки 79–82

```
80 Инициализирует — : THTNWorldStateOperation(FHTNPolicy::FWSKey(InKeyLeftHand), InOperation)
81 Пустое тело функции.
```

<a id="sym-27998"></a>

## THTNWorldStateOperation::SetRHSAsWSKey

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 84 · function

```
THTNWorldStateOperation<TOperationEnum> & THTNWorldStateOperation::SetRHSAsWSKey(const FHTNPolicy::FWSKey InKeyRightHand)
```

Границы Ctags · строки 84–88

```
86 Записывает в KeyRightHand значение InKeyRightHand
87 Возвращает *this
```

<a id="sym-27999"></a>

## THTNWorldStateOperation::SetRHSAsWSKey

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 91 · function

```
THTNWorldStateOperation<TOperationEnum> & THTNWorldStateOperation::SetRHSAsWSKey(const TAlternativeKey InKeyRightHand)
```

Границы Ctags · строки 91–94

```
93 Возвращает SetRHSAsWSKey(FHTNPolicy::FWSKey(InKeyRightHand))
```

<a id="sym-28000"></a>

## THTNWorldStateOperation::SetRHSAsValue

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 96 · function

```
THTNWorldStateOperation<TOperationEnum> & THTNWorldStateOperation::SetRHSAsValue(const FHTNPolicy::FWSValue InValue)
```

Границы Ctags · строки 96–100

```
98 Записывает в Value значение InValue
99 Возвращает *this
```

