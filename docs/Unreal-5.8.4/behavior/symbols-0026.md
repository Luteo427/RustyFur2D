# Записи 25001–26000

[По модулям](README.md) · [Предыдущий том](symbols-0025.md) · [Следующий том](symbols-0027.md)

<a id="sym-25001"></a>

## UPaperRuntimeSettings::UPaperRuntimeSettings

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRuntimeSettings.cpp, строка 10 · function

```
UPaperRuntimeSettings::UPaperRuntimeSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–16

```
11 Инициализирует — : Super(ObjectInitializer) , bEnableSpriteAtlasGroups(false) , bEnableTerrainSplineEditing(false) , bResizeSpriteDataToMatchTextures(true)
15 Пустое тело функции.
```

<a id="sym-25002"></a>

## UpdateGeometryToBeBoxPositionRelative

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 29 · function

```
void UpdateGeometryToBeBoxPositionRelative(FSpriteGeometryCollection & Geometry)
```

AST · строки 29–61

```
32 Объявляет — const bool bWasBoundingBox = (Geometry.GeometryType == ESpritePolygonMode::SourceBoundingBox) || (Geometry.GeometryType == ESpritePolygonMode::TightBoundingBox);
34 Если (bWasBoundingBox)
36   Перебор — for (FSpriteGeometryShape& Shape : Geometry.Shapes)
38     Записывает в Shape.ShapeType значение ESpriteShapeType::Box
41     Объявляет — const FVector2D AmountToSubtract = Shape.BoxPosition + Shape.BoxSize * 0.5f;
42     Обновляет Shape.BoxPosition операцией += с Shape.BoxSize * 0.5f
43     Перебор — for (FVector2D& Vertex : Shape.Vertices)
45       Обновляет Vertex операцией -= с AmountToSubtract
49 Иначе
51   Перебор — for (FSpriteGeometryShape& Shape : Geometry.Shapes)
53     Записывает в Shape.ShapeType значение ESpriteShapeType::Polygon
57     Записывает в Shape.BoxPosition значение FVector2D::ZeroVector
58     Записывает в Shape.BoxSize значение FVector2D::ZeroVector
```

<a id="sym-25003"></a>

## RemoveCollinearPoints

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 74 · function

```
void RemoveCollinearPoints(TArray<FIntPoint> & PointList)
```

AST · строки 74–102

```
76 Если (PointList.Num() < 3)
78   Завершает вызов без значения
82 Цикл — for (int32 VertexIndex = 1; VertexIndex <= PointList.Num() && PointList.Num() >= 3; )
84   Объявляет — const FVector2D A(PointList[VertexIndex-1]);
85   Объявляет — const FVector2D B(PointList[VertexIndex % PointList.Num()]);
86   Объявляет — const FVector2D C(PointList[(VertexIndex+1) % PointList.Num()]);
89   Объявляет — const float AreaABC = (A.X * (B.Y - C.Y)) + (B.X * (C.Y - A.Y)) + (C.X * (A.Y - B.Y));
91   Если (FMath::Abs(AreaABC) < KINDA_SMALL_NUMBER)
94     Вызывает PointList.RemoveAt(VertexIndex % PointList.Num())
96   Иначе
99     Операция — ++VertexIndex
```

<a id="sym-25004"></a>

## DotPoints

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 104 · function

```
float DotPoints(const FIntPoint & V1,const FIntPoint & V2)
```

AST · строки 104–107

```
106 Возвращает (V1.X * V2.X) + (V1.Y * V2.Y)
```

<a id="sym-25005"></a>

## FDouglasPeuckerSimplifier::FDouglasPeuckerSimplifier

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 111 · function

```
FDouglasPeuckerSimplifier::FDouglasPeuckerSimplifier(const TArray<FIntPoint> & InSourcePoints,float Epsilon)
```

AST · строки 111–117

```
112 Инициализирует — : SourcePoints(InSourcePoints) , EpsilonSquared(Epsilon * Epsilon) , NumRemoved(0)
116 Вызывает OmitPoints.AddZeroed(SourcePoints.Num())
```

<a id="sym-25006"></a>

## FDouglasPeuckerSimplifier::RemovePoints

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 125 · function

```
void FDouglasPeuckerSimplifier::RemovePoints(int32 Index1,int32 Index2)
```

AST · строки 125–132

```
127 Цикл — for (int32 Index = Index1 + 1; Index < Index2; ++Index)
129   Записывает в OmitPoints[Index] значение true
130   Операция — ++NumRemoved
```

<a id="sym-25007"></a>

## FDouglasPeuckerSimplifier::SimplifyPointsInner

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 134 · function

```
void FDouglasPeuckerSimplifier::SimplifyPointsInner(int Index1,int Index2)
```

AST · строки 134–177

```
136 Если (Index2 - Index1 < 2)
138   Завершает вызов без значения
142 Объявляет — const FVector V1(SourcePoints[Index1].X, 0.0f, SourcePoints[Index1].Y);
143 Объявляет — const FVector V2(SourcePoints[Index2].X, 0.0f, SourcePoints[Index2].Y);
144 Объявляет — const FVector V1V2 = V2 - V1;
145 Объявляет — const float LineScale = 1.0f / V1V2.SizeSquared();
147 Объявляет — float FarthestDistanceSquared = -1.0f;
148 Объявляет — int32 FarthestIndex = INDEX_NONE;
150 Цикл — for (int32 Index = Index1; Index < Index2; ++Index)
152   Объявляет — const FVector VTest(SourcePoints[Index].X, 0.0f, SourcePoints[Index].Y);
153   Объявляет — const FVector V1VTest = VTest - V1;
155   Объявляет — const float t = FMath::Clamp(FVector::DotProduct(V1VTest, V1V2) * LineScale, 0.0f, 1.0f);
156   Объявляет — const FVector ClosestPointOnV1V2 = V1 + t * V1V2;
158   Объявляет — const float DistanceToLineSquared = FVector::DistSquared(ClosestPointOnV1V2, VTest);
159   Если (DistanceToLineSquared > FarthestDistanceSquared)
161     Записывает в FarthestDistanceSquared значение DistanceToLineSquared
162     Записывает в FarthestIndex значение Index
166 Если (FarthestDistanceSquared > EpsilonSquared)
169   Вызывает SimplifyPointsInner(Index1, FarthestIndex)
170   Вызывает SimplifyPointsInner(FarthestIndex, Index2)
172 Иначе
175   Вызывает RemovePoints(Index1, Index2)
```

<a id="sym-25008"></a>

## FDouglasPeuckerSimplifier::Execute

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 179 · function

```
void FDouglasPeuckerSimplifier::Execute(TArray<FIntPoint> & Result)
```

AST · строки 179–191

```
181 Вызывает SimplifyPointsInner(0, SourcePoints.Num() - 1)
183 Вызывает Result.Empty(SourcePoints.Num() - NumRemoved)
184 Цикл — for (int32 Index = 0; Index < SourcePoints.Num(); ++Index)
186   Если (!OmitPoints[Index])
188     Вызывает Result.Add(SourcePoints[Index])
```

<a id="sym-25009"></a>

## BruteForceSimplifier

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 194 · function

```
void BruteForceSimplifier(TArray<FIntPoint> & Points,float Epsilon)
```

AST · строки 194–257

```
196 Объявляет — float FlatEdgeDistanceThreshold = (int)(Epsilon * Epsilon);
199 Цикл — for (int Pass = 0; Pass < 2; ++Pass)
201   Цикл — for (int I = 0; I < Points.Num() && Points.Num() > 3; ++I)
203     Объявляет — int StartRemoveIndex = (I + 1) % Points.Num();
204     Объявляет — int EndRemoveIndex = StartRemoveIndex;
205     Объявляет — FIntPoint& A = Points[I];
210     Цикл — for (int J = I; J < Points.Num(); ++J)
212       Объявляет — int IndexC = (J + 2) % Points.Num();
213       Объявляет — FIntPoint& C = Points[IndexC];
214       Объявляет — bool bSmallOffsetFailed = false;
216       Цикл — for (int K = I; K <= J && !bSmallOffsetFailed; ++K)
218         Объявляет — int IndexB = (K + 1) % Points.Num();
219         Объявляет — FIntPoint& B = Points[IndexB];
221         Объявляет — FVector2D CA = C - A;
222         Объявляет — FVector2D BA = B - A;
223         Объявляет — FVector2D Rejection_BA_CA = BA - (FVector2D::DotProduct(BA, CA) / FVector2D::DotProduct(CA, CA)) * CA;
224         Объявляет — float RejectionLengthSquared = Rejection_BA_CA.SizeSquared();
226         Если (RejectionLengthSquared > FlatEdgeDistanceThreshold || FVector2D::CrossProduct(CA, BA) < 0)
228           Записывает в bSmallOffsetFailed значение true
229           Выходит из ближайшего цикла или switch — break;
233       Если (bSmallOffsetFailed)
235         Выходит из ближайшего цикла или switch — break;
237       Иначе
239         Записывает в EndRemoveIndex значение (EndRemoveIndex + 1) % Points.Num()
244     Если (EndRemoveIndex > StartRemoveIndex)
246       Вызывает Points.RemoveAt(StartRemoveIndex, EndRemoveIndex - StartRemoveIndex)
248     Иначе
248       Если (EndRemoveIndex < StartRemoveIndex)
250         Вызывает Points.RemoveAt(StartRemoveIndex, Points.Num() - StartRemoveIndex)
251         Вызывает Points.RemoveAt(0, EndRemoveIndex)
253         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-25010"></a>

## SimplifyPoints

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 259 · function

```
void SimplifyPoints(TArray<FIntPoint> & Points,float Epsilon)
```

Передаёт управление BruteForceSimplifier с аргументами Points, Epsilon. Сам вызов записан как отдельная инструкция.

AST · строки 259–264

```
263 Вызывает BruteForceSimplifier(Points, Epsilon)
```

<a id="sym-25011"></a>

## FBoundaryImage::FBoundaryImage

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 282 · function

```
FBoundaryImage::FBoundaryImage(const FIntPoint & Pos,const FIntPoint & Size)
```

AST · строки 282–292

```
284 Записывает в OutOfBoundsValue значение 0
286 Записывает в X0 значение Pos.X - 1
287 Записывает в Y0 значение Pos.Y - 1
288 Записывает в Width значение Size.X + 2
289 Записывает в Height значение Size.Y + 2
291 Вызывает Pixels.AddZeroed(Width * Height)
```

<a id="sym-25012"></a>

## FBoundaryImage::GetIndex

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 294 · function

```
int32 FBoundaryImage::GetIndex(int32 X,int32 Y) const
```

AST · строки 294–307

```
296 Объявляет — const int32 LocalX = X - X0;
297 Объявляет — const int32 LocalY = Y - Y0;
299 Если ((LocalX >= 0) && (LocalX < Width) && (LocalY >= 0) && (LocalY < Height))
301   Возвращает LocalX + (LocalY * Width)
303 Иначе
305   Возвращает INDEX_NONE
```

<a id="sym-25013"></a>

## FBoundaryImage::GetPixel

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 309 · function

```
int8 FBoundaryImage::GetPixel(int32 X,int32 Y) const
```

AST · строки 309–320

```
311 Объявляет — const int32 Index = GetIndex(X, Y);
312 Если (Index != INDEX_NONE)
314   Возвращает Pixels[Index]
316 Иначе
318   Возвращает OutOfBoundsValue
```

<a id="sym-25014"></a>

## FBoundaryImage::SetPixel

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 322 · function

```
void FBoundaryImage::SetPixel(int32 X,int32 Y,int8 Value)
```

AST · строки 322–329

```
324 Объявляет — const int32 Index = GetIndex(X, Y);
325 Если (Index != INDEX_NONE)
327   Записывает в Pixels[Index] значение Value
```

<a id="sym-25015"></a>

## UPaperSprite::ExtractSourceRegionFromTexturePoint

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 332 · function

```
void UPaperSprite::ExtractSourceRegionFromTexturePoint(const FVector2D & SourcePoint)
```

AST · строки 332–356

```
334 Объявляет — FIntPoint SourceIntPoint(FMath::RoundToInt(SourcePoint.X), FMath::RoundToInt(SourcePoint.Y));
335 Объявляет — FIntPoint ClosestValidPoint;
337 Объявляет — FBitmap Bitmap(GetSourceTexture(), 0, 0);
338 Если (Bitmap.IsValid() && Bitmap.FoundClosestValidPoint(SourceIntPoint.X, SourceIntPoint.Y, 10, /*out*/ ClosestValidPoint))
340   Объявляет — FIntPoint Origin;
341   Объявляет — FIntPoint Dimension;
342   Если (Bitmap.HasConnectedRect(ClosestValidPoint.X, ClosestValidPoint.Y, false, /*out*/ Origin, /*out*/ Dimension))
344     Если (Dimension.X > 0 && Dimension.Y > 0)
347       Вызывает Modify()
349       Записывает в SourceUV значение FVector2D(Origin.X, Origin.Y)
350       Записывает в SourceDimension значение FVector2D(Dimension.X, Dimension.Y)
351       Вызывает PostEditChange()
352       Вызывает RefreshBakedData()
```

<a id="sym-25016"></a>

## FSpriteDrawCallRecord::BuildFromSprite

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 363 · function

```
void FSpriteDrawCallRecord::BuildFromSprite(const UPaperSprite * Sprite)
```

AST · строки 363–375

```
365 Если (Sprite != nullptr)
367   Записывает в Destination значение FVector::ZeroVector
368   Записывает в BaseTexture значение Sprite->GetBakedTexture()
369   Вызывает Sprite->GetBakedAdditionalSourceTextures(/*out*/ AdditionalTextures)
371   Записывает в Color значение FColor::White
373   Записывает в RenderVerts значение Sprite->BakedRenderData
```

<a id="sym-25017"></a>

## UPaperSprite::UPaperSprite

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 380 · function

```
UPaperSprite::UPaperSprite(const FObjectInitializer & ObjectInitializer)
```

AST · строки 380–408

```
381 Инициализирует — : Super(ObjectInitializer)
384 Записывает в SpriteCollisionDomain значение ESpriteCollisionMode::Use3DPhysics
386 Записывает в AlternateMaterialSplitIndex значение INDEX_NONE
388 Ветка препроцессора — #if WITH_EDITORONLY_DATA
389   Записывает в PivotMode значение ESpritePivotMode::Center_Center
390   Записывает в bSnapPivotToPixelGrid значение true
392   Записывает в CollisionGeometry.GeometryType значение ESpritePolygonMode::TightBoundingBox
393   Записывает в CollisionThickness значение 10.0f
395   Записывает в bTrimmedInSourceImage значение false
396   Записывает в bRotatedInSourceImage значение false
398   Вызывает SourceTextureDimension.Set(0, 0)
401 Записывает в PixelsPerUnrealUnit значение 2.56f
403 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> MaskedMaterialRef(TEXT("/Paper2D/MaskedUnlitSpriteMaterial"));
404 Записывает в DefaultMaterial значение MaskedMaterialRef.Object
406 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> OpaqueMaterialRef(TEXT("/Paper2D/OpaqueUnlitSpriteMaterial"));
407 Записывает в AlternateMaterial значение OpaqueMaterialRef.Object
```

<a id="sym-25018"></a>

## UPaperSprite::OnObjectReimported

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 412 · function

```
void UPaperSprite::OnObjectReimported(UTexture2D * Texture)
```

AST · строки 412–429

```
417 Если (Texture == GetSourceTexture())
419   Если (NeedRescaleSpriteData())
421     Вызывает RescaleSpriteData(GetSourceTexture())
422     Вызывает PostEditChange()
424   Иначе
424     Если (AtlasGroup != nullptr)
426       Вызывает AtlasGroup->PostEditChange()
```

<a id="sym-25019"></a>

## FSpriteReregisterContext::FSpriteReregisterContext

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 441 · function

```
FSpriteReregisterContext::FSpriteReregisterContext(UPaperSprite * TargetAsset)
```

AST · строки 441–472

```
444 Перебор — for (UPaperSpriteComponent* TestComponent : TObjectRange<UPaperSpriteComponent>())
446   Если (TestComponent->GetSprite() == TargetAsset)
448     Вызывает AddComponentToRefresh(TestComponent)
453 Перебор — for (UPaperFlipbookComponent* TestComponent : TObjectRange<UPaperFlipbookComponent>())
455   Если (UPaperFlipbook* Flipbook = TestComponent->GetFlipbook())
457     Если (Flipbook->ContainsSprite(TargetAsset))
459       Вызывает AddComponentToRefresh(TestComponent)
465 Перебор — for (UPaperGroupedSpriteComponent* TestComponent : TObjectRange<UPaperGroupedSpriteComponent>())
467   Если (TestComponent->ContainsSprite(TargetAsset))
469     Вызывает AddComponentToRefresh(TestComponent)
```

<a id="sym-25020"></a>

## FSpriteReregisterContext::AddComponentToRefresh

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 475 · function

```
void FSpriteReregisterContext::AddComponentToRefresh(UActorComponent * Component)
```

AST · строки 475–484

```
477 Если (ComponentContexts.Num() == 0)
480   Вызывает FlushRenderingCommands()
483 Вызывает ComponentContexts.Add(new FComponentReregisterContext(Component))
```

<a id="sym-25021"></a>

## UPaperSprite::PostEditChangeProperty

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 491 · function

```
void UPaperSprite::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 491–606

```
494 Объявляет — FSpriteReregisterContext ReregisterExistingComponents(this);
497 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
498 Объявляет — const FName MemberPropertyName = (PropertyChangedEvent.MemberProperty != nullptr) ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
500 Если (PixelsPerUnrealUnit <= 0.0f)
502   Записывает в PixelsPerUnrealUnit значение 1.0f
505 Если (CollisionGeometry.GeometryType == ESpritePolygonMode::Diced)
508   Записывает в CollisionGeometry.GeometryType значение ESpritePolygonMode::SourceBoundingBox
510 Записывает в RenderGeometry.PixelsPerSubdivisionX значение FMath::Max(RenderGeometry.PixelsPerSubdivisionX, 4)
511 Записывает в RenderGeometry.PixelsPerSubdivisionY значение FMath::Max(RenderGeometry.PixelsPerSubdivisionY, 4)
513 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UPaperSprite, SourceUV) || PropertyName == NAME_None)
515   Записывает в SourceUV.X значение FMath::Max(FMath::RoundToFloat(SourceUV.X), 0.0f)
516   Записывает в SourceUV.Y значение FMath::Max(FMath::RoundToFloat(SourceUV.Y), 0.0f)
519 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UPaperSprite, SourceDimension) || PropertyName == NAME_None)
521   Записывает в SourceDimension.X значение FMath::Max(FMath::RoundToFloat(SourceDimension.X), 0.0f)
522   Записывает в SourceDimension.Y значение FMath::Max(FMath::RoundToFloat(SourceDimension.Y), 0.0f)
526 Записывает в CustomPivotPoint значение GetPivotPosition()
528 Объявляет — bool bRebuilAtlas = false;
530 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPaperSprite, SourceTexture) || PropertyName == NAME_None)
532   Объявляет — const bool bResizeSprite = (SourceTexture != nullptr) && // If this is a brand new sprite that didn't have a texture set previously, act like we were factoried with the texture // If this sprite belongs to an AtlasGroup, then we should resize everything, since we want the entire new texture to be // added to the atlas, rather than a subuv. (SourceDimension.IsNearlyZero() || (AtlasGroup != nullptr));
539   Если (bResizeSprite)
542     Записывает в SourceUV значение FVector2D::ZeroVector
543     Записывает в SourceDimension значение FVector2D(SourceTexture->GetImportedSize())
544     Записывает в SourceTextureDimension значение SourceDimension
547   Записывает в bRebuilAtlas значение true
550 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPaperSprite, Sockets) || (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UPaperSprite, Sockets) && PropertyName == GET_MEMBER_NAME_CHECKED(FPaperSpriteSocket, SocketName)) || PropertyName == NAME_None)
554   Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
556     Вызывает ValidateSocketNames()
560 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPaperSprite, AtlasGroup))
562   Записывает в bRebuilAtlas значение true
567 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
569   Если (bRebuilAtlas)
571     Объявляет — TSoftObjectPtr<UPaperSpriteAtlas> AtlasGroupPath = AtlasGroup;
572     Если (PreviousAtlasGroup != AtlasGroupPath)
574       Объявляет — UPaperSpriteAtlas* PreviousAtlasGroupPtr = PreviousAtlasGroup.LoadSynchronous();
577       Если (PreviousAtlasGroupPtr != nullptr)
579         Вызывает PreviousAtlasGroupPtr->PostEditChange()
583       Записывает в PreviousAtlasGroup значение AtlasGroup
587     Если (AtlasGroup != nullptr)
589       Вызывает AtlasGroup->PostEditChange()
591     Иначе
593       Записывает в BakedSourceTexture значение nullptr
594       Записывает в BakedSourceUV значение FVector2D(0, 0)
595       Записывает в BakedSourceDimension значение FVector2D(0, 0)
600   Вызывает RefreshBakedData()
601   Вызывает RebuildCollisionData()
602   Вызывает RebuildRenderData()
605 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-25022"></a>

## UPaperSprite::RescaleSpriteData

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 608 · function

```
void UPaperSprite::RescaleSpriteData(UTexture2D * Texture)
```

AST · строки 608–700

```
610 Вызывает Texture->ConditionalPostLoad()
612 Объявляет — FVector2D PreviousTextureDimension = SourceTextureDimension;
613 Объявляет — FVector2D NewTextureDimension(Texture->GetImportedSize().X, Texture->GetImportedSize().Y);
617 Если (NewTextureDimension.X == 0 || NewTextureDimension.Y == 0 || PreviousTextureDimension.X == 0 || PreviousTextureDimension.Y == 0)
620   Завершает вызов без значения
623 Объявляет — const FVector2D& S = NewTextureDimension;
624 Объявляет — const FVector2D& D = PreviousTextureDimension;
626 Операция — struct Local { static float NoSnap(const float Value, const float Scale, const float Divisor) { return (Value * Scale) / Divisor; } static FVector2D RescaleNeverSnap(const FVector2D& Value, const FVector2D& Scale, const FVector2D& Divisor) { return FVector2D(NoSnap(Value.X, Scale.X, Divisor.X), NoSnap(Value.Y, Scale.Y, Divisor.Y)); } static FVector2D Rescale(const FVector2D& Value, const FVector2D& Scale, const FVector2D& Divisor) { // Never snap, want to be able to return to original values when rescaled back return RescaleNeverSnap(Value, Scale, Divisor); //return FVector2D(FMath::FloorToFloat(NoSnap(Value.X, Scale.X, Divisor.X)), FMath::FloorToFloat(NoSnap(Value.Y, Scale.Y, Divisor.Y))); } }
647 Объявляет — TArray<FVector2D> RescaledTextureSpaceSocketPositions;
648 Цикл — for (int32 SocketIndex = 0; SocketIndex < Sockets.Num(); ++SocketIndex)
650   Объявляет — FPaperSpriteSocket& Socket = Sockets[SocketIndex];
651   Объявляет — FVector Translation = Socket.LocalTransform.GetTranslation();
652   Объявляет — FVector2D TextureSpaceSocketPosition = ConvertPivotSpaceToTextureSpace(FVector2D(Translation.X, Translation.Z));
653   Вызывает RescaledTextureSpaceSocketPositions.Add(Local::RescaleNeverSnap(TextureSpaceSocketPosition, S, D))
656 Записывает в SourceUV значение Local::Rescale(SourceUV, S, D)
657 Записывает в SourceDimension значение Local::Rescale(SourceDimension, S, D)
658 Записывает в SourceImageDimensionBeforeTrimming значение Local::Rescale(SourceImageDimensionBeforeTrimming, S, D)
659 Записывает в SourceTextureDimension значение NewTextureDimension
661 Если (bSnapPivotToPixelGrid)
663   Записывает в CustomPivotPoint значение Local::Rescale(CustomPivotPoint, S, D)
665 Иначе
667   Записывает в CustomPivotPoint значение Local::RescaleNeverSnap(CustomPivotPoint, S, D)
670 Цикл — for (int32 GeometryIndex = 0; GeometryIndex < 2; ++GeometryIndex)
672   Объявляет — FSpriteGeometryCollection& Geometry = (GeometryIndex == 0) ? CollisionGeometry : RenderGeometry;
673   Перебор — for (FSpriteGeometryShape& Shape : Geometry.Shapes)
675     Записывает в Shape.BoxPosition значение Local::Rescale(Shape.BoxPosition, S, D)
676     Записывает в Shape.BoxSize значение Local::Rescale(Shape.BoxSize, S, D)
678     Перебор — for (FVector2D& Vertex : Shape.Vertices)
680       Объявляет — const FVector2D TextureSpaceVertex = Shape.ConvertShapeSpaceToTextureSpace(Vertex);
681       Объявляет — const FVector2D ScaledTSVertex = Local::Rescale(TextureSpaceVertex, S, D);
682       Записывает в Vertex значение Shape.ConvertTextureSpaceToShapeSpace(ScaledTSVertex)
688 Цикл — for (int32 SocketIndex = 0; SocketIndex < Sockets.Num(); ++SocketIndex)
690   Объявляет — const FVector2D PivotSpaceSocketPosition = ConvertTextureSpaceToPivotSpace(RescaledTextureSpaceSocketPositions[SocketIndex]);
692   Объявляет — FPaperSpriteSocket& Socket = Sockets[SocketIndex];
693   Объявляет — FVector Translation = Socket.LocalTransform.GetTranslation();
694   Записывает в Translation.X значение PivotSpaceSocketPosition.X
695   Записывает в Translation.Z значение PivotSpaceSocketPosition.Y
696   Вызывает Socket.LocalTransform.SetTranslation(Translation)
699 Вызывает RefreshBakedData()
```

<a id="sym-25023"></a>

## UPaperSprite::RescaleSpriteData::Local::NoSnap

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 628 · function

```
float UPaperSprite::RescaleSpriteData::Local::NoSnap(const float Value,const float Scale,const float Divisor)
```

AST · строки 628–631

```
630 Возвращает (Value * Scale) / Divisor
```

<a id="sym-25024"></a>

## UPaperSprite::RescaleSpriteData::Local::RescaleNeverSnap

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 633 · function

```
FVector2D UPaperSprite::RescaleSpriteData::Local::RescaleNeverSnap(const FVector2D & Value,const FVector2D & Scale,const FVector2D & Divisor)
```

AST · строки 633–636

```
635 Возвращает FVector2D(NoSnap(Value.X, Scale.X, Divisor.X), NoSnap(Value.Y, Scale.Y, Divisor.Y))
```

<a id="sym-25025"></a>

## UPaperSprite::RescaleSpriteData::Local::Rescale

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 638 · function

```
FVector2D UPaperSprite::RescaleSpriteData::Local::Rescale(const FVector2D & Value,const FVector2D & Scale,const FVector2D & Divisor)
```

Возвращает результат RescaleNeverSnap с аргументами Value, Scale, Divisor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 638–643

```
641 Возвращает RescaleNeverSnap(Value, Scale, Divisor)
```

<a id="sym-25026"></a>

## UPaperSprite::NeedRescaleSpriteData

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 702 · function

```
bool UPaperSprite::NeedRescaleSpriteData()
```

AST · строки 702–718

```
704 Объявляет — const bool bSupportsRescaling = GetDefault<UPaperRuntimeSettings>()->bResizeSpriteDataToMatchTextures;
706 Если (bSupportsRescaling)
708   Если (UTexture2D* Texture = GetSourceTexture())
710     Вызывает Texture->ConditionalPostLoad()
711     Объявляет — const FIntPoint TextureSize = Texture->GetImportedSize();
712     Объявляет — const bool bTextureSizeIsZero = (TextureSize.X == 0) || (TextureSize.Y == 0);
713     Возвращает !SourceTextureDimension.IsZero() && !bTextureSizeIsZero && ((TextureSize.X != SourceTextureDimension.X) || (TextureSize.Y != SourceTextureDimension.Y))
717 Возвращает false
```

<a id="sym-25027"></a>

## FPaperSpriteToBodySetupBuilder::FPaperSpriteToBodySetupBuilder

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 723 · function

```
FPaperSpriteToBodySetupBuilder::FPaperSpriteToBodySetupBuilder(UPaperSprite * InSprite,UBodySetup * InBodySetup)
```

AST · строки 723–730

```
724 Инициализирует — : FSpriteGeometryCollisionBuilderBase(InBodySetup) , MySprite(InSprite)
727 Записывает в UnrealUnitsPerPixel значение InSprite->GetUnrealUnitsPerPixel()
728 Записывает в CollisionThickness значение InSprite->GetCollisionThickness()
729 Записывает в CollisionDomain значение InSprite->GetSpriteCollisionDomain()
```

<a id="sym-25028"></a>

## FPaperSpriteToBodySetupBuilder::ConvertTextureSpaceToPivotSpace

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 734 · function

```
FVector2D FPaperSpriteToBodySetupBuilder::ConvertTextureSpaceToPivotSpace(const FVector2D & Input) const
```

Возвращает результат MySprite->ConvertTextureSpaceToPivotSpace с аргументами Input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 734–737

```
736 Возвращает MySprite->ConvertTextureSpaceToPivotSpace(Input)
```

<a id="sym-25029"></a>

## FPaperSpriteToBodySetupBuilder::ConvertTextureSpaceToPivotSpaceNoTranslation

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 739 · function

```
FVector2D FPaperSpriteToBodySetupBuilder::ConvertTextureSpaceToPivotSpaceNoTranslation(const FVector2D & Input) const
```

AST · строки 739–742

```
741 Возвращает MySprite->IsRotatedInSourceImage() ? FVector2D(Input.Y, Input.X) : Input
```

<a id="sym-25030"></a>

## UPaperSprite::RebuildCollisionData

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 749 · function

```
void UPaperSprite::RebuildCollisionData()
```

AST · строки 749–812

```
751 Объявляет — UBodySetup* OldBodySetup = BodySetup;
754 Выбор ветви — switch (SpriteCollisionDomain)
756   Ветка ESpriteCollisionMode::Use3DPhysics
757     Записывает в BodySetup значение NewObject<UBodySetup>(this)
758     Выходит из ближайшего цикла или switch — break;
759   Ветка ESpriteCollisionMode::None
760     Записывает в BodySetup значение nullptr
761     Вызывает CollisionGeometry.Reset()
762     Выходит из ближайшего цикла или switch — break;
765 Если (SpriteCollisionDomain != ESpriteCollisionMode::None)
767   Вызывает check(BodySetup)
768   Записывает в BodySetup->CollisionTraceFlag значение CTF_UseSimpleAsComplex
769   Выбор ветви — switch (CollisionGeometry.GeometryType)
771     Ветка ESpritePolygonMode::Diced
772     Ветка ESpritePolygonMode::SourceBoundingBox
774       Вызывает CreatePolygonFromBoundingBox(CollisionGeometry, /*bUseTightBounds=*/ false)
775       Выходит из ближайшего цикла или switch — break;
777     Ветка ESpritePolygonMode::TightBoundingBox
779       Вызывает CreatePolygonFromBoundingBox(CollisionGeometry, /*bUseTightBounds=*/ true)
780       Выходит из ближайшего цикла или switch — break;
782     Ветка ESpritePolygonMode::ShrinkWrapped
784       Вызывает BuildGeometryFromContours(CollisionGeometry)
785       Выходит из ближайшего цикла или switch — break;
787     Ветка ESpritePolygonMode::FullyCustom
789       Выходит из ближайшего цикла или switch — break;
790     Ветка default
791       Вызывает check(false)
792   Операция — ;
795   Вызывает CollisionGeometry.ConditionGeometry()
798   Объявляет — FPaperSpriteToBodySetupBuilder CollisionBuilder(this, BodySetup);
799   Вызывает CollisionBuilder.ProcessGeometry(CollisionGeometry)
800   Вызывает CollisionBuilder.Finalize()
803   Если (OldBodySetup != nullptr)
805     Вызывает BodySetup->DefaultInstance.CopyBodyInstancePropertiesFrom(&(OldBodySetup->DefaultInstance))
807   Иначе
809     Вызывает BodySetup->DefaultInstance.SetCollisionProfileName(UCollisionProfile::BlockAllDynamic_ProfileName)
```

<a id="sym-25031"></a>

## UPaperSprite::RebuildRenderData

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 814 · function

```
void UPaperSprite::RebuildRenderData()
```

AST · строки 814–949

```
816 Объявляет — FSpriteGeometryCollection AlternateGeometry;
818 Выбор ветви — switch (RenderGeometry.GeometryType)
820   Ветка ESpritePolygonMode::Diced
821   Ветка ESpritePolygonMode::SourceBoundingBox
822     Вызывает CreatePolygonFromBoundingBox(RenderGeometry, /*bUseTightBounds=*/ false)
823     Выходит из ближайшего цикла или switch — break;
825   Ветка ESpritePolygonMode::TightBoundingBox
826     Вызывает CreatePolygonFromBoundingBox(RenderGeometry, /*bUseTightBounds=*/ true)
827     Выходит из ближайшего цикла или switch — break;
829   Ветка ESpritePolygonMode::ShrinkWrapped
830     Вызывает BuildGeometryFromContours(RenderGeometry)
831     Выходит из ближайшего цикла или switch — break;
833   Ветка ESpritePolygonMode::FullyCustom
835     Выходит из ближайшего цикла или switch — break;
836   Ветка default
837     Вызывает check(false)
838 Операция — ;
841 Объявляет — UTexture2D* EffectiveTexture = GetBakedTexture();
843 Объявляет — FVector2D TextureSize(1.0f, 1.0f);
844 Если (EffectiveTexture)
846   Вызывает EffectiveTexture->ConditionalPostLoad()
847   Записывает в TextureSize значение FVector2D(EffectiveTexture->GetImportedSize())
849 Объявляет — const float InverseWidth = 1.0f / TextureSize.X;
850 Объявляет — const float InverseHeight = 1.0f / TextureSize.Y;
853 Объявляет — const FVector2D DeltaUV((BakedSourceTexture != nullptr) ? (BakedSourceUV - SourceUV) : FVector2D::ZeroVector);
855 Объявляет — const float UnitsPerPixel = GetUnrealUnitsPerPixel();
857 Если ((RenderGeometry.GeometryType == ESpritePolygonMode::Diced) && (EffectiveTexture != nullptr))
859   Объявляет — const int32 AlphaThresholdInt = FMath::Clamp<int32>(RenderGeometry.AlphaThreshold * 255, 0, 255);
860   Объявляет — FAlphaBitmap SourceBitmap(EffectiveTexture);
861   Вызывает SourceBitmap.ThresholdImageBothWays(AlphaThresholdInt, 255)
863   Объявляет — bool bSeparateOpaqueSections = true;
866   Вызывает RenderGeometry.Shapes.Empty()
868   Объявляет — const int32 X0 = (int32)SourceUV.X;
869   Объявляет — const int32 Y0 = (int32)SourceUV.Y;
870   Объявляет — const int32 X1 = (int32)(SourceUV.X + SourceDimension.X);
871   Объявляет — const int32 Y1 = (int32)(SourceUV.Y + SourceDimension.Y);
873   Цикл — for (int32 Y = Y0; Y < Y1; Y += RenderGeometry.PixelsPerSubdivisionY)
875     Объявляет — const int32 TileHeight = FMath::Min(RenderGeometry.PixelsPerSubdivisionY, Y1 - Y);
877     Цикл — for (int32 X = X0; X < X1; X += RenderGeometry.PixelsPerSubdivisionX)
879       Объявляет — const int32 TileWidth = FMath::Min(RenderGeometry.PixelsPerSubdivisionX, X1 - X);
881       Если (!SourceBitmap.IsRegionEmpty(X, Y, X + TileWidth - 1, Y + TileHeight - 1))
883         Объявляет — FIntPoint Origin(X, Y);
884         Объявляет — FIntPoint Dimension(TileWidth, TileHeight);
886         Вызывает SourceBitmap.TightenBounds(Origin, Dimension)
888         Объявляет — bool bOpaqueSection = false;
889         Если (bSeparateOpaqueSections)
891           Если (SourceBitmap.IsRegionEqual(Origin.X, Origin.Y, Origin.X + Dimension.X - 1, Origin.Y + Dimension.Y - 1, 255))
893             Записывает в bOpaqueSection значение true
897         Объявляет — const FVector2D BoxCenter = FVector2D(Origin) + (FVector2D(Dimension) * 0.5f);
898         Если (bOpaqueSection)
900           Вызывает AlternateGeometry.AddRectangleShape(BoxCenter, Dimension)
902         Иначе
904           Вызывает RenderGeometry.AddRectangleShape(BoxCenter, Dimension)
912 Объявляет — TArray<FVector2D> TriangluatedPoints;
913 Вызывает RenderGeometry.Triangulate(/*out*/ TriangluatedPoints, /*bIncludeBoxes=*/ true)
916 Если (AlternateGeometry.Shapes.Num() > 0)
918   Объявляет — TArray<FVector2D> AlternateTriangluatedPoints;
919   Вызывает AlternateGeometry.Triangulate(/*out*/ AlternateTriangluatedPoints, /*bIncludeBoxes=*/ true)
921   Записывает в AlternateMaterialSplitIndex значение TriangluatedPoints.Num()
922   Вызывает TriangluatedPoints.Append(AlternateTriangluatedPoints)
923   Вызывает RenderGeometry.Shapes.Append(AlternateGeometry.Shapes)
925 Иначе
927   Записывает в AlternateMaterialSplitIndex значение INDEX_NONE
931 Вызывает BakedRenderData.Empty(TriangluatedPoints.Num())
932 Цикл — for (int32 PointIndex = 0; PointIndex < TriangluatedPoints.Num(); ++PointIndex)
934   Объявляет — const FVector2D& SourcePos = TriangluatedPoints[PointIndex];
936   Объявляет — const FVector2D PivotSpacePos = ConvertTextureSpaceToPivotSpace(SourcePos);
937   Объявляет — const FVector2D UV(SourcePos + DeltaUV);
939   Операция — new (BakedRenderData) FVector4(PivotSpacePos.X * UnitsPerPixel, PivotSpacePos.Y * UnitsPerPixel, UV.X * InverseWidth, UV.Y * InverseHeight)
942 Вызывает check((BakedRenderData.Num() % 3) == 0)
945 Цикл — for (int32 SVT = 0; SVT < TriangluatedPoints.Num(); SVT += 3)
947   Вызывает Swap(BakedRenderData[SVT + 2], BakedRenderData[SVT + 0])
```

<a id="sym-25032"></a>

## UPaperSprite::FindTextureBoundingBox

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 951 · function

```
void UPaperSprite::FindTextureBoundingBox(float AlphaThreshold,FVector2D & OutBoxPosition,FVector2D & OutBoxSize)
```

AST · строки 951–999

```
954 Объявляет — int32 LeftBound = (int32)SourceUV.X;
955 Объявляет — int32 RightBound = (int32)(SourceUV.X + SourceDimension.X - 1);
957 Объявляет — int32 TopBound = (int32)SourceUV.Y;
958 Объявляет — int32 BottomBound = (int32)(SourceUV.Y + SourceDimension.Y - 1);
960 Объявляет — const int32 AlphaThresholdInt = FMath::Clamp<int32>(AlphaThreshold * 255, 0, 255);
961 Объявляет — FBitmap SourceBitmap(GetSourceTexture(), AlphaThresholdInt);
962 Если (SourceBitmap.IsValid())
965   Записывает в LeftBound значение FMath::Clamp(LeftBound, 0, SourceBitmap.Width-1)
966   Записывает в RightBound значение FMath::Clamp(RightBound, 0, SourceBitmap.Width-1)
967   Записывает в TopBound значение FMath::Clamp(TopBound, 0, SourceBitmap.Height-1)
968   Записывает в BottomBound значение FMath::Clamp(BottomBound, 0, SourceBitmap.Height-1)
971   Цикл с условием — while ((TopBound < BottomBound) && SourceBitmap.IsRowEmpty(LeftBound, RightBound, TopBound))
973     Операция — ++TopBound
977   Цикл с условием — while ((BottomBound > TopBound) && SourceBitmap.IsRowEmpty(LeftBound, RightBound, BottomBound))
979     Операция — --BottomBound
983   Цикл с условием — while ((LeftBound < RightBound) && SourceBitmap.IsColumnEmpty(LeftBound, TopBound, BottomBound))
985     Операция — ++LeftBound
989   Цикл с условием — while ((RightBound > LeftBound) && SourceBitmap.IsColumnEmpty(RightBound, TopBound, BottomBound))
991     Операция — --RightBound
995 Записывает в OutBoxSize.X значение RightBound - LeftBound + 1
996 Записывает в OutBoxSize.Y значение BottomBound - TopBound + 1
997 Записывает в OutBoxPosition.X значение LeftBound
998 Записывает в OutBoxPosition.Y значение TopBound
```

<a id="sym-25033"></a>

## GetDivisorFromDetail

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1003 · function

```
int32 GetDivisorFromDetail(const FIntPoint & Size,float Detail)
```

AST · строки 1003–1008

```
1007 Возвращает FMath::Lerp(8, 1, FMath::Clamp(Detail, 0.0f, 1.0f))
```

<a id="sym-25034"></a>

## UPaperSprite::BuildGeometryFromContours

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1010 · function

```
void UPaperSprite::BuildGeometryFromContours(FSpriteGeometryCollection & GeomOwner)
```

AST · строки 1010–1058

```
1013 Объявляет — FVector2D InitialBoxSizeFloat;
1014 Объявляет — FVector2D InitialBoxPosFloat;
1015 Вызывает FindTextureBoundingBox(GeomOwner.AlphaThreshold, /*out*/ InitialBoxPosFloat, /*out*/ InitialBoxSizeFloat)
1017 Объявляет — const FIntPoint InitialPos((int32)InitialBoxPosFloat.X, (int32)InitialBoxPosFloat.Y);
1018 Объявляет — const FIntPoint InitialSize((int32)InitialBoxSizeFloat.X, (int32)InitialBoxSizeFloat.Y);
1021 Объявляет — TArray< TArray<FIntPoint> > Contours;
1025 Вызывает FindContours(InitialPos, InitialSize, GeomOwner.AlphaThreshold, GeomOwner.DetailAmount, GetSourceTexture(), /*out*/ Contours)
1028 Вызывает GeomOwner.Shapes.Empty()
1029 Цикл — for (int32 ContourIndex = 0; ContourIndex < Contours.Num(); ++ContourIndex)
1031   Объявляет — TArray<FIntPoint>& Contour = Contours[ContourIndex];
1034   Объявляет — int Divisor = GetDivisorFromDetail(InitialSize, GeomOwner.DetailAmount);
1035   Вызывает SimplifyPoints(Contour, GeomOwner.SimplifyEpsilon * Divisor)
1037   Если (Contour.Num() > 0)
1039     Объявляет — FSpriteGeometryShape& NewShape = *new (GeomOwner.Shapes) FSpriteGeometryShape();
1040     Записывает в NewShape.ShapeType значение ESpriteShapeType::Polygon
1041     Вызывает NewShape.Vertices.Empty(Contour.Num())
1044     Цикл — for (int32 PointIndex = 0; PointIndex < Contour.Num(); ++PointIndex)
1046       Операция — new (NewShape.Vertices) FVector2D(NewShape.ConvertTextureSpaceToShapeSpace(Contour[PointIndex]))
1050     Объявляет — const FVector2D AverageCenterFloat = NewShape.GetPolygonCentroid();
1051     Объявляет — const FVector2D AverageCenterSnapped(FMath::RoundToInt(AverageCenterFloat.X), FMath::RoundToInt(AverageCenterFloat.Y));
1052     Вызывает NewShape.SetNewPivot(AverageCenterSnapped)
1055     Записывает в NewShape.bNegativeWinding значение !FGeomTools2D::IsPolygonWindingCCW(NewShape.Vertices)
```

<a id="sym-25035"></a>

## TraceContour

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1061 · function

```
void TraceContour(TArray<FIntPoint> & Result,const TArray<FIntPoint> & Points)
```

AST · строки 1061–1152

```
1063 Объявляет — const int PointCount = Points.Num();
1064 Если (PointCount < 2)
1066   Завершает вызов без значения
1069 Объявляет — int CurrentX = (int)Points[0].X;
1070 Объявляет — int CurrentY = (int)Points[0].Y;
1071 Объявляет — int CurrentDirection = 0;
1072 Объявляет — int FirstDx = (int)Points[1].X - CurrentX;
1073 Объявляет — int FirstDy = (int)Points[1].Y - CurrentY;
1075 Если (FirstDx == 1 && FirstDy == 0)
1075   Записывает в CurrentDirection значение 0
1076 Иначе
1076   Если (FirstDx == 1 && FirstDy == 1)
1076     Записывает в CurrentDirection значение 1
1077   Иначе
1077     Если (FirstDx == 0 && FirstDy == 1)
1077       Записывает в CurrentDirection значение 1
1078     Иначе
1078       Если (FirstDx == -1 && FirstDy == 1)
1078         Записывает в CurrentDirection значение 2
1079       Иначе
1079         Если (FirstDx == -1 && FirstDy == 0)
1079           Записывает в CurrentDirection значение 2
1080         Иначе
1080           Если (FirstDx == -1 && FirstDy == -1)
1080             Записывает в CurrentDirection значение 3
1081           Иначе
1081             Если (FirstDx == 0 && FirstDy == -1)
1081               Записывает в CurrentDirection значение 3
1082             Иначе
1082               Если (FirstDx == 1 && FirstDy == -1)
1082                 Записывает в CurrentDirection значение 0
1084 Объявляет — int CurrentPointIndex = 0;
1086 Объявляет — const int StartX = CurrentX;
1087 Объявляет — const int StartY = CurrentY;
1088 Объявляет — const int StartDirection = CurrentDirection;
1090 Объявляет — static const int DirectionDx[] = { 1, 0, -1, 0 };
1091 Объявляет — static const int DirectionDy[] = { 0, 1, 0, -1 };
1093 Объявляет — bool bFinished = false;
1094 Цикл с условием — while (!bFinished)
1096   Объявляет — const FIntPoint& NextPoint = Points[(CurrentPointIndex + 1) % PointCount];
1097   Объявляет — const int NextDx = (int)NextPoint.X - CurrentX;
1098   Объявляет — const int NextDy = (int)NextPoint.Y - CurrentY;
1100   Объявляет — int LeftDirection = (CurrentDirection + 3) % 4;
1101   Объявляет — int CurrentDx = DirectionDx[CurrentDirection];
1102   Объявляет — int CurrentDy = DirectionDy[CurrentDirection];
1103   Объявляет — int LeftDx = DirectionDx[LeftDirection];
1104   Объявляет — int LeftDy = DirectionDy[LeftDirection];
1105   Объявляет — bool bDidMove = true;
1106   Если (NextDx != 0 || NextDy != 0)
1108     Если (NextDx == LeftDx && NextDy == LeftDy)
1111       Записывает в CurrentDirection значение LeftDirection
1112       Обновляет CurrentX операцией += с LeftDx
1113       Обновляет CurrentY операцией += с LeftDy
1115     Иначе
1118       Вызывает Result.Add(FIntPoint((int)((float)CurrentX + 0.5f + (float)(CurrentDx + LeftDx) * 0.5f), (int)((float)CurrentY + 0.5f + (float)(CurrentDy + LeftDy) * 0.5f)))
1119       Если (NextDx == CurrentDx && NextDy == CurrentDy)
1122         Обновляет CurrentX операцией += с CurrentDx
1123         Обновляет CurrentY операцией += с CurrentDy
1125       Иначе
1125         Если (NextDx == CurrentDx + LeftDx && NextDy == CurrentDy + LeftDy)
1128           Обновляет CurrentX операцией += с CurrentDx
1129           Обновляет CurrentY операцией += с CurrentDy
1130           Записывает в CurrentDirection значение LeftDirection
1131           Обновляет CurrentX операцией += с LeftDx
1132           Обновляет CurrentY операцией += с LeftDy
1134         Иначе
1137           Записывает в CurrentDirection значение (CurrentDirection + 1) % 4
1138           Записывает в bDidMove значение false
1142   Если (bDidMove)
1144     Операция — ++CurrentPointIndex
1147   Если (CurrentX == StartX && CurrentY == StartY && CurrentDirection == StartDirection)
1149     Записывает в bFinished значение true
```

<a id="sym-25036"></a>

## UPaperSprite::FindContours

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1154 · function

```
void UPaperSprite::FindContours(const FIntPoint & ScanPos,const FIntPoint & ScanSize,float AlphaThreshold,float Detail,UTexture2D * Texture,TArray<TArray<FIntPoint>> & OutPoints)
```

AST · строки 1154–1333

```
1156 Вызывает OutPoints.Empty()
1158 Если ((ScanSize.X <= 0) || (ScanSize.Y <= 0))
1160   Завершает вызов без значения
1164 Объявляет — const int32 NeighborX[] = {-1, 0,+1,+1,+1, 0,-1,-1};
1165 Объявляет — const int32 NeighborY[] = {-1,-1,-1, 0,+1,+1,+1, 0};
1170 Объявляет — const int32 StateMutation[] = { 5, //from0 6, //from1 7, //from2 0, //from3 1, //from4 2, //from5 3, //from6 4, //from7 };
1181 Объявляет — int32 AlphaThresholdInt = FMath::Clamp<int32>(AlphaThreshold * 255, 0, 255);
1183 Объявляет — FBitmap FullSizeBitmap(Texture, AlphaThresholdInt);
1184 Если (FullSizeBitmap.IsValid())
1186   Объявляет — const int32 DownsampleAmount = GetDivisorFromDetail(ScanSize, Detail);
1188   Объявляет — FBitmap SourceBitmap((ScanSize.X + DownsampleAmount - 1) / DownsampleAmount, (ScanSize.Y + DownsampleAmount - 1) / DownsampleAmount, 0);
1189   Цикл — for (int32 Y = 0; Y < ScanSize.Y; ++Y)
1191     Цикл — for (int32 X = 0; X < ScanSize.X; ++X)
1193       Вызывает SourceBitmap.SetPixel(X / DownsampleAmount, Y / DownsampleAmount, SourceBitmap.GetPixel(X / DownsampleAmount, Y / DownsampleAmount) | FullSizeBitmap.GetPixel(ScanPos.X + X, ScanPos.Y + Y))
1197   Объявляет — const int32 LeftBound = 0;
1198   Объявляет — const int32 RightBound = SourceBitmap.Width - 1;
1199   Объявляет — const int32 TopBound = 0;
1200   Объявляет — const int32 BottomBound = SourceBitmap.Height - 1;
1205   Объявляет — FBoundaryImage BoundaryImage(FIntPoint(0, 0), FIntPoint(SourceBitmap.Width, SourceBitmap.Height));
1207   Объявляет — bool bInsideBoundary = false;
1209   Цикл — for (int32 Y = TopBound - 1; Y < BottomBound + 2; ++Y)
1211     Цикл — for (int32 X = LeftBound - 1; X < RightBound + 2; ++X)
1213       Объявляет — const bool bAlreadyTaggedAsBoundary = BoundaryImage.GetPixel(X, Y) > 0;
1214       Объявляет — const bool bPixelInsideBounds = (X >= LeftBound && X <= RightBound && Y >= TopBound && Y <= BottomBound);
1215       Объявляет — const bool bIsFilledPixel = bPixelInsideBounds && SourceBitmap.GetPixel(X, Y) != 0;
1217       Если (bInsideBoundary)
1219         Если (!bIsFilledPixel)
1222           Записывает в bInsideBoundary значение false
1225       Иначе
1227         Если (bAlreadyTaggedAsBoundary)
1230           Записывает в bInsideBoundary значение true
1232         Иначе
1232           Если (bIsFilledPixel)
1236             Объявляет — TArray<FIntPoint> Contour;
1239             Вызывает BoundaryImage.SetPixel(X, Y, 1)
1240             Операция — new (Contour) FIntPoint(X, Y)
1243             Объявляет — int32 NeighborPhase = 0;
1244             Объявляет — int32 PX = X;
1245             Объявляет — int32 PY = Y;
1247             Объявляет — int32 EnteredStartingSquareCount = 0;
1248             Объявляет — int32 SinglePixelCounter = 0;
1250             Цикл — for (;;)
1253               Объявляет — const int32 CX = PX + NeighborX[NeighborPhase];
1254               Объявляет — const int32 CY = PY + NeighborY[NeighborPhase];
1255               Объявляет — const bool bTestPixelInsideBounds = (CX >= LeftBound && CX <= RightBound && CY >= TopBound && CY <= BottomBound);
1256               Объявляет — const bool bTestPixelPasses = bTestPixelInsideBounds && SourceBitmap.GetPixel(CX, CY) != 0;
1261               Если (bTestPixelPasses)
1266                 Если ((CX == X) && (CY == Y))
1274                   Записывает в bInsideBoundary значение true
1275                   Выходит из ближайшего цикла или switch — break;
1279                 Вызывает BoundaryImage.SetPixel(CX, CY, NeighborPhase+1)
1280                 Операция — new (Contour) FIntPoint(CX, CY)
1282                 Записывает в PX значение CX
1283                 Записывает в PY значение CY
1284                 Записывает в NeighborPhase значение StateMutation[NeighborPhase]
1286                 Записывает в SinglePixelCounter значение 0
1289               Иначе
1291                 Записывает в NeighborPhase значение (NeighborPhase + 1) % 8
1293                 Операция — ++SinglePixelCounter
1294                 Если (SinglePixelCounter > 8)
1297                   Выходит из ближайшего цикла или switch — break;
1303             Объявляет — TArray<FIntPoint>& ContourPoly = *new (OutPoints)TArray<FIntPoint>();
1304             Вызывает TraceContour(/*out*/ContourPoly, Contour)
1307             Вызывает RemoveCollinearPoints(/*inout*/ ContourPoly)
1309             Если (!FGeomTools2D::IsPolygonWindingCCW(ContourPoly))
1312               Вызывает OutPoints.RemoveAt(OutPoints.Num() - 1)
1314             Иначе
1316               Цикл — for (int ContourPolyIndex = 0; ContourPolyIndex < ContourPoly.Num(); ++ContourPolyIndex)
1319                 Объявляет — FIntPoint RescaledPoint = ScanPos + ContourPoly[ContourPolyIndex] * DownsampleAmount;
1322                 Записывает в RescaledPoint.X значение FMath::Min(RescaledPoint.X, ScanPos.X + ScanSize.X)
1323                 Записывает в RescaledPoint.Y значение FMath::Min(RescaledPoint.Y, ScanPos.Y + ScanSize.Y)
1325                 Записывает в ContourPoly[ContourPolyIndex] значение RescaledPoint
```

<a id="sym-25037"></a>

## UPaperSprite::CreatePolygonFromBoundingBox

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1335 · function

```
void UPaperSprite::CreatePolygonFromBoundingBox(FSpriteGeometryCollection & GeomOwner,bool bUseTightBounds)
```

AST · строки 1335–1356

```
1337 Объявляет — FVector2D BoxSize;
1338 Объявляет — FVector2D BoxPosition;
1340 Если (bUseTightBounds)
1342   Вызывает FindTextureBoundingBox(GeomOwner.AlphaThreshold, /*out*/ BoxPosition, /*out*/ BoxSize)
1344 Иначе
1346   Записывает в BoxSize значение SourceDimension
1347   Записывает в BoxPosition значение SourceUV
1351 Обновляет BoxPosition операцией += с BoxSize * 0.5f
1354 Вызывает GeomOwner.Shapes.Empty()
1355 Вызывает GeomOwner.AddRectangleShape(BoxPosition, BoxSize)
```

<a id="sym-25038"></a>

## UPaperSprite::ExtractRectsFromTexture

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1358 · function

```
void UPaperSprite::ExtractRectsFromTexture(UTexture2D * Texture,TArray<FIntRect> & OutRects)
```

AST · строки 1358–1362

```
1360 Объявляет — FBitmap SpriteTextureBitmap(Texture, 0, 0);
1361 Вызывает SpriteTextureBitmap.ExtractRects(/*out*/ OutRects)
```

<a id="sym-25039"></a>

## UPaperSprite::RebuildData

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1364 · function

```
void UPaperSprite::RebuildData()
```

AST · строки 1364–1368

```
1366 Вызывает RebuildCollisionData()
1367 Вызывает RebuildRenderData()
```

<a id="sym-25040"></a>

## UPaperSprite::InitializeSprite

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1370 · function

```
void UPaperSprite::InitializeSprite(const FSpriteAssetInitParameters & InitParams,bool bRebuildData)
```

AST · строки 1370–1408

```
1372 Если (InitParams.bOverridePixelsPerUnrealUnit)
1374   Записывает в PixelsPerUnrealUnit значение InitParams.PixelsPerUnrealUnit
1377 Если (InitParams.DefaultMaterialOverride != nullptr)
1379   Записывает в DefaultMaterial значение InitParams.DefaultMaterialOverride
1382 Если (InitParams.AlternateMaterialOverride != nullptr)
1384   Записывает в AlternateMaterial значение InitParams.AlternateMaterialOverride
1387 Записывает в SourceTexture значение InitParams.Texture
1388 Если (SourceTexture != nullptr)
1390   Вызывает SourceTextureDimension.Set(SourceTexture->GetImportedSize().X, SourceTexture->GetImportedSize().Y)
1392 Иначе
1394   Вызывает SourceTextureDimension.Set(0, 0)
1396 Записывает в AdditionalSourceTextures значение InitParams.AdditionalTextures
1398 Записывает в SourceUV значение InitParams.Offset
1399 Записывает в SourceDimension значение InitParams.Dimension
1401 Если (bRebuildData)
1403   Вызывает RebuildData()
1406 Вызывает RefreshBakedData()
1407 Записывает в CustomPivotPoint значение GetPivotPosition()
```

<a id="sym-25041"></a>

## UPaperSprite::SetTrim

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1410 · function

```
void UPaperSprite::SetTrim(bool bTrimmed,const FVector2D & OriginInSourceImage,const FVector2D & SourceImageDimension,bool bRebuildData)
```

AST · строки 1410–1419

```
1412 Записывает в this->bTrimmedInSourceImage значение bTrimmed
1413 Записывает в this->OriginInSourceImageBeforeTrimming значение OriginInSourceImage
1414 Записывает в this->SourceImageDimensionBeforeTrimming значение SourceImageDimension
1415 Если (bRebuildData)
1417   Вызывает RebuildData()
```

<a id="sym-25042"></a>

## UPaperSprite::SetRotated

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1421 · function

```
void UPaperSprite::SetRotated(bool bRotated,bool bRebuildData)
```

AST · строки 1421–1428

```
1423 Записывает в this->bRotatedInSourceImage значение bRotated
1424 Если (bRebuildData)
1426   Вызывает RebuildData()
```

<a id="sym-25043"></a>

## UPaperSprite::SetPivotMode

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1430 · function

```
void UPaperSprite::SetPivotMode(ESpritePivotMode::Type InPivotMode,FVector2D InCustomTextureSpacePivot,bool bRebuildData)
```

AST · строки 1430–1438

```
1432 Записывает в PivotMode значение InPivotMode
1433 Записывает в CustomPivotPoint значение InCustomTextureSpacePivot
1434 Если (bRebuildData)
1436   Вызывает RebuildData()
```

<a id="sym-25044"></a>

## UPaperSprite::GetSourceTexture

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1442 · function

```
UTexture2D * UPaperSprite::GetSourceTexture() const
```

AST · строки 1442–1470

```
1445 Объявляет — UTexture2D* SourceTexturePtr = SourceTexture.Get();
1446 Если (SourceTextureCacheNeverSerialized && SourceTexturePtr == SourceTextureCacheNeverSerialized)
1448   Возвращает SourceTextureCacheNeverSerialized
1451 Если (SourceTexturePtr == nullptr)
1455   Объявляет — FCookLoadScope CookLoadScope(ECookLoadType::EditorOnly);
1456   Записывает в SourceTexturePtr значение SourceTexture.LoadSynchronous()
1461 Если (SourceTexturePtr)
1463   Вызывает SourceTexturePtr->ConditionalPreload()
1464   Вызывает SourceTexturePtr->ConditionalPostLoad()
1467 Записывает в SourceTextureCacheNeverSerialized значение SourceTexturePtr
1469 Возвращает SourceTexturePtr
```

<a id="sym-25045"></a>

## UPaperSprite::ConvertTextureSpaceToPivotSpace

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1474 · function

```
FVector2D UPaperSprite::ConvertTextureSpaceToPivotSpace(FVector2D Input) const
```

AST · строки 1474–1482

```
1476 Объявляет — const FVector2D Pivot = GetPivotPosition();
1478 Объявляет — const float X = Input.X - Pivot.X;
1479 Объявляет — const float Y = -Input.Y + Pivot.Y;
1481 Возвращает bRotatedInSourceImage ? FVector2D(-Y, X) : FVector2D(X, Y)
```

<a id="sym-25046"></a>

## UPaperSprite::ConvertPivotSpaceToTextureSpace

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1484 · function

```
FVector2D UPaperSprite::ConvertPivotSpaceToTextureSpace(FVector2D Input) const
```

AST · строки 1484–1498

```
1486 Объявляет — const FVector2D Pivot = GetPivotPosition();
1488 Если (bRotatedInSourceImage)
1490   Вызывает Swap(Input.X, Input.Y)
1491   Записывает в Input.Y значение -Input.Y
1494 Объявляет — const float X = Input.X + Pivot.X;
1495 Объявляет — const float Y = -Input.Y + Pivot.Y;
1497 Возвращает FVector2D(X, Y)
```

<a id="sym-25047"></a>

## UPaperSprite::ConvertTextureSpaceToPivotSpace

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1500 · function

```
FVector UPaperSprite::ConvertTextureSpaceToPivotSpace(FVector Input) const
```

AST · строки 1500–1508

```
1502 Объявляет — const FVector2D Pivot = GetPivotPosition();
1504 Объявляет — const float X = Input.X - Pivot.X;
1505 Объявляет — const float Z = -Input.Z + Pivot.Y;
1507 Возвращает FVector(X, Input.Y, Z)
```

<a id="sym-25048"></a>

## UPaperSprite::ConvertPivotSpaceToTextureSpace

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1510 · function

```
FVector UPaperSprite::ConvertPivotSpaceToTextureSpace(FVector Input) const
```

AST · строки 1510–1518

```
1512 Объявляет — const FVector2D Pivot = GetPivotPosition();
1514 Объявляет — const float X = Input.X + Pivot.X;
1515 Объявляет — const float Z = -Input.Z + Pivot.Y;
1517 Возвращает FVector(X, Input.Y, Z)
```

<a id="sym-25049"></a>

## UPaperSprite::ConvertTextureSpaceToWorldSpace

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1520 · function

```
FVector UPaperSprite::ConvertTextureSpaceToWorldSpace(const FVector2D & SourcePoint) const
```

AST · строки 1520–1526

```
1522 Объявляет — const float UnitsPerPixel = GetUnrealUnitsPerPixel();
1524 Объявляет — const FVector2D SourcePointInUU = ConvertTextureSpaceToPivotSpace(SourcePoint) * UnitsPerPixel;
1525 Возвращает (PaperAxisX * SourcePointInUU.X) + (PaperAxisY * SourcePointInUU.Y)
```

<a id="sym-25050"></a>

## UPaperSprite::ConvertWorldSpaceToTextureSpace

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1528 · function

```
FVector2D UPaperSprite::ConvertWorldSpaceToTextureSpace(const FVector & WorldPoint) const
```

AST · строки 1528–1537

```
1530 Объявляет — const FVector ProjectionX = WorldPoint.ProjectOnTo(PaperAxisX);
1531 Объявляет — const FVector ProjectionY = WorldPoint.ProjectOnTo(PaperAxisY);
1533 Объявляет — const float XValue = FMath::Sign(ProjectionX | PaperAxisX) * ProjectionX.Size() * PixelsPerUnrealUnit;
1534 Объявляет — const float YValue = FMath::Sign(ProjectionY | PaperAxisY) * ProjectionY.Size() * PixelsPerUnrealUnit;
1536 Возвращает ConvertPivotSpaceToTextureSpace(FVector2D(XValue, YValue))
```

<a id="sym-25051"></a>

## UPaperSprite::ConvertWorldSpaceDeltaToTextureSpace

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1539 · function

```
FVector2D UPaperSprite::ConvertWorldSpaceDeltaToTextureSpace(const FVector & WorldSpaceDelta,bool bIgnoreRotation) const
```

AST · строки 1539–1555

```
1541 Объявляет — const FVector ProjectionX = WorldSpaceDelta.ProjectOnTo(PaperAxisX);
1542 Объявляет — const FVector ProjectionY = WorldSpaceDelta.ProjectOnTo(PaperAxisY);
1544 Объявляет — float XValue = FMath::Sign(ProjectionX | PaperAxisX) * ProjectionX.Size() * PixelsPerUnrealUnit;
1545 Объявляет — float YValue = FMath::Sign(ProjectionY | PaperAxisY) * ProjectionY.Size() * PixelsPerUnrealUnit;
1548 Если (bRotatedInSourceImage && !bIgnoreRotation)
1550   Вызывает Swap(XValue, YValue)
1551   Записывает в XValue значение -XValue
1554 Возвращает FVector2D(XValue, YValue)
```

<a id="sym-25052"></a>

## UPaperSprite::GetPivotToWorld

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1557 · function

```
FTransform UPaperSprite::GetPivotToWorld() const
```

AST · строки 1557–1562

```
1559 Объявляет — const FVector Translation(0, 0, 0);
1560 Объявляет — const FVector Scale3D(GetUnrealUnitsPerPixel());
1561 Возвращает FTransform(FRotator::ZeroRotator, Translation, Scale3D)
```

<a id="sym-25053"></a>

## UPaperSprite::GetRawPivotPosition

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1564 · function

```
FVector2D UPaperSprite::GetRawPivotPosition() const
```

AST · строки 1564–1630

```
1566 Объявляет — FVector2D TopLeftUV = SourceUV;
1567 Объявляет — FVector2D Dimension = SourceDimension;
1569 Если (bTrimmedInSourceImage)
1571   Записывает в TopLeftUV значение SourceUV - OriginInSourceImageBeforeTrimming
1572   Записывает в Dimension значение SourceImageDimensionBeforeTrimming
1575 Если (bRotatedInSourceImage)
1577   Выбор ветви — switch (PivotMode)
1579     Ветка ESpritePivotMode::Top_Left
1580       Возвращает FVector2D(TopLeftUV.X + Dimension.X, TopLeftUV.Y)
1581     Ветка ESpritePivotMode::Top_Center
1582       Возвращает FVector2D(TopLeftUV.X + Dimension.X, TopLeftUV.Y + Dimension.Y * 0.5f)
1583     Ветка ESpritePivotMode::Top_Right
1584       Возвращает FVector2D(TopLeftUV.X + Dimension.X, TopLeftUV.Y + Dimension.Y)
1585     Ветка ESpritePivotMode::Center_Left
1586       Возвращает FVector2D(TopLeftUV.X + Dimension.X * 0.5f, TopLeftUV.Y)
1587     Ветка ESpritePivotMode::Center_Center
1588       Возвращает FVector2D(TopLeftUV.X + Dimension.X * 0.5f, TopLeftUV.Y + Dimension.Y * 0.5f)
1589     Ветка ESpritePivotMode::Center_Right
1590       Возвращает FVector2D(TopLeftUV.X + Dimension.X * 0.5f, TopLeftUV.Y + Dimension.Y)
1591     Ветка ESpritePivotMode::Bottom_Left
1592       Возвращает TopLeftUV
1593     Ветка ESpritePivotMode::Bottom_Center
1594       Возвращает FVector2D(TopLeftUV.X, TopLeftUV.Y + Dimension.Y * 0.5f)
1595     Ветка ESpritePivotMode::Bottom_Right
1596       Возвращает FVector2D(TopLeftUV.X, TopLeftUV.Y + Dimension.Y)
1597     Ветка default
1598     Ветка ESpritePivotMode::Custom
1599       Возвращает CustomPivotPoint
1600   Операция — ;
1602 Иначе
1604   Выбор ветви — switch (PivotMode)
1606     Ветка ESpritePivotMode::Top_Left
1607       Возвращает TopLeftUV
1608     Ветка ESpritePivotMode::Top_Center
1609       Возвращает FVector2D(TopLeftUV.X + Dimension.X * 0.5f, TopLeftUV.Y)
1610     Ветка ESpritePivotMode::Top_Right
1611       Возвращает FVector2D(TopLeftUV.X + Dimension.X, TopLeftUV.Y)
1612     Ветка ESpritePivotMode::Center_Left
1613       Возвращает FVector2D(TopLeftUV.X, TopLeftUV.Y + Dimension.Y * 0.5f)
1614     Ветка ESpritePivotMode::Center_Center
1615       Возвращает FVector2D(TopLeftUV.X + Dimension.X * 0.5f, TopLeftUV.Y + Dimension.Y * 0.5f)
1616     Ветка ESpritePivotMode::Center_Right
1617       Возвращает FVector2D(TopLeftUV.X + Dimension.X, TopLeftUV.Y + Dimension.Y * 0.5f)
1618     Ветка ESpritePivotMode::Bottom_Left
1619       Возвращает FVector2D(TopLeftUV.X, TopLeftUV.Y + Dimension.Y)
1620     Ветка ESpritePivotMode::Bottom_Center
1621       Возвращает FVector2D(TopLeftUV.X + Dimension.X * 0.5f, TopLeftUV.Y + Dimension.Y)
1622     Ветка ESpritePivotMode::Bottom_Right
1623       Возвращает TopLeftUV + Dimension
1625     Ветка default
1626     Ветка ESpritePivotMode::Custom
1627       Возвращает CustomPivotPoint
1628   Операция — ;
```

<a id="sym-25054"></a>

## UPaperSprite::GetPivotPosition

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1632 · function

```
FVector2D UPaperSprite::GetPivotPosition() const
```

AST · строки 1632–1643

```
1634 Объявляет — FVector2D RawPivot = GetRawPivotPosition();
1636 Если (bSnapPivotToPixelGrid)
1638   Записывает в RawPivot.X значение FMath::RoundToFloat(RawPivot.X)
1639   Записывает в RawPivot.Y значение FMath::RoundToFloat(RawPivot.Y)
1642 Возвращает RawPivot
```

<a id="sym-25055"></a>

## UPaperSprite::GetAssetRegistryTags

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1645 · function

```
void UPaperSprite::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 1645–1653

```
1647 Вызывает Super::GetAssetRegistryTags(Context)
1649 Если (AtlasGroup != nullptr)
1651   Вызывает Context.AddTag(FAssetRegistryTag(TEXT("AtlasGroupGUID"), AtlasGroup->AtlasGUID.ToString(EGuidFormats::Digits), FAssetRegistryTag::TT_Hidden))
```

<a id="sym-25056"></a>

## UPaperSprite::GetSlateAtlasData

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1657 · function

```
FSlateAtlasData UPaperSprite::GetSlateAtlasData() const
```

AST с фрагментами · строки 1657–1683

```
1659 Если (BakedSourceTexture)
1661   Объявляет — const FVector2D ImportedSize = FVector2D(BakedSourceTexture->GetImportedSize());
1663   Объявляет — const FVector2D StartUV = BakedSourceUV / ImportedSize;
1664   Объявляет — const FVector2D SizeUV = BakedSourceDimension / ImportedSize;
1666   Возвращает FSlateAtlasData(BakedSourceTexture, StartUV, SizeUV)
1668 Ветка препроцессора — #if WITH_EDITOR
1669   Вложенное определение — else if (UTexture2D* SourceTexturePtr = GetSourceTexture())
1679 Операция — else { return FSlateAtlasData(nullptr, FVector2D::ZeroVector, FVector2D::ZeroVector); }
```

<a id="sym-25057"></a>

## UPaperSprite::GetPhysicsTriMeshData

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1685 · function

```
bool UPaperSprite::GetPhysicsTriMeshData(FTriMeshCollisionData * OutCollisionData,bool InUseAllTriData)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1685–1689

```
1688 Возвращает false
```

<a id="sym-25058"></a>

## UPaperSprite::ContainsPhysicsTriMeshData

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1691 · function

```
bool UPaperSprite::ContainsPhysicsTriMeshData(bool InUseAllTriData) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1691–1695

```
1694 Возвращает false
```

<a id="sym-25059"></a>

## UPaperSprite::GetSourceTextureMemberName

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1698 · function

```
FName UPaperSprite::GetSourceTextureMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UPaperSprite, SourceTexture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1698–1701

```
1700 Возвращает GET_MEMBER_NAME_CHECKED(UPaperSprite, SourceTexture)
```

<a id="sym-25060"></a>

## UPaperSprite::GetRenderBounds

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1704 · function

```
FBoxSphereBounds UPaperSprite::GetRenderBounds() const
```

AST · строки 1704–1721

```
1706 Объявляет — FBox BoundingBox(ForceInit);
1708 Цикл — for (int32 VertexIndex = 0; VertexIndex < BakedRenderData.Num(); ++VertexIndex)
1710   Объявляет — const FVector4& VertXYUV = BakedRenderData[VertexIndex];
1711   Объявляет — const FVector Vert((PaperAxisX * VertXYUV.X) + (PaperAxisY * VertXYUV.Y));
1712   Обновляет BoundingBox операцией += с Vert
1716 Объявляет — const FVector HalfThicknessVector = 0.5f * PaperAxisZ;
1717 Обновляет BoundingBox операцией += с -HalfThicknessVector
1718 Обновляет BoundingBox операцией += с HalfThicknessVector
1720 Возвращает FBoxSphereBounds(BoundingBox)
```

<a id="sym-25061"></a>

## UPaperSprite::FindSocket

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1723 · function

```
FPaperSpriteSocket * UPaperSprite::FindSocket(FName SocketName)
```

AST · строки 1723–1735

```
1725 Цикл — for (int32 SocketIndex = 0; SocketIndex < Sockets.Num(); ++SocketIndex)
1727   Объявляет — FPaperSpriteSocket& Socket = Sockets[SocketIndex];
1728   Если (Socket.SocketName == SocketName)
1730     Возвращает &Socket
1734 Возвращает nullptr
```

<a id="sym-25062"></a>

## UPaperSprite::QuerySupportedSockets

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1737 · function

```
void UPaperSprite::QuerySupportedSockets(TArray<FComponentSocketDescription> & OutSockets) const
```

AST · строки 1737–1744

```
1739 Цикл — for (int32 SocketIndex = 0; SocketIndex < Sockets.Num(); ++SocketIndex)
1741   Объявляет — const FPaperSpriteSocket& Socket = Sockets[SocketIndex];
1742   Операция — new (OutSockets) FComponentSocketDescription(Socket.SocketName, EComponentSocketType::Socket)
```

<a id="sym-25063"></a>

## UPaperSprite::ValidateSocketNames

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1747 · function

```
void UPaperSprite::ValidateSocketNames()
```

AST · строки 1747–1789

```
1749 Объявляет — TSet<FName> SocketNames;
1750 Операция — struct Local { static FName GetUniqueName(const TSet<FName>& InSocketNames, FName Name) { int Counter = Name.GetNumber(); FName TestName; do { TestName = Name; TestName.SetNumber(++Counter); } while (InSocketNames.Contains(TestName)); return TestName; } }
1766 Объявляет — bool bHasChanged = false;
1767 Цикл — for (int32 SocketIndex = 0; SocketIndex < Sockets.Num(); ++SocketIndex)
1769   Объявляет — FPaperSpriteSocket& Socket = Sockets[SocketIndex];
1770   Если (Socket.SocketName.IsNone())
1772     Записывает в Socket.SocketName значение Local::GetUniqueName(SocketNames, FName(TEXT("Socket")))
1773     Записывает в bHasChanged значение true
1775   Иначе
1775     Если (SocketNames.Contains(Socket.SocketName))
1777       Записывает в Socket.SocketName значение Local::GetUniqueName(SocketNames, Socket.SocketName)
1778       Записывает в bHasChanged значение true
1782   Вызывает SocketNames.Add(Socket.SocketName)
1785 Если (bHasChanged)
1787   Вызывает PostEditChange()
```

<a id="sym-25064"></a>

## UPaperSprite::ValidateSocketNames::Local::GetUniqueName

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1752 · function

```
FName UPaperSprite::ValidateSocketNames::Local::GetUniqueName(const TSet<FName> & InSocketNames,FName Name)
```

AST · строки 1752–1763

```
1754 Объявляет — int Counter = Name.GetNumber();
1755 Объявляет — FName TestName;
1756 Тело цикла — do
1758   Записывает в TestName значение Name
1759   Вызывает TestName.SetNumber(++Counter)
1756 Условие продолжения — (InSocketNames.Contains(TestName))
1762 Возвращает TestName
```

<a id="sym-25065"></a>

## UPaperSprite::RemoveSocket

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1793 · function

```
void UPaperSprite::RemoveSocket(FName SocketNameToDelete)
```

AST · строки 1793–1796

```
1795 Вызывает Sockets.RemoveAll([=](const FPaperSpriteSocket& Socket){ return Socket.SocketName == SocketNameToDelete; })
```

<a id="sym-25066"></a>

## UPaperSprite::RemoveSocket::__anon4544f7ff0102

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1795 · function

```
UPaperSprite::RemoveSocket::__anon4544f7ff0102(const FPaperSpriteSocket& Socket)
```

Лямбда AST · строки 1795–1795

```
1795 Захват лямбды — [=]
1795 Возвращает Socket.SocketName == SocketNameToDelete
```

<a id="sym-25067"></a>

## UPaperSprite::Serialize

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1799 · function

```
void UPaperSprite::Serialize(FArchive & Ar)
```

AST · строки 1799–1810

```
1801 Вызывает Super::Serialize(Ar)
1803 Вызывает Ar.UsingCustomVersion(FPaperCustomVersion::GUID)
1805 Если (SpriteCollisionDomain == ESpriteCollisionMode::Use2DPhysics)
1807   Вызывает UE_LOGF(LogPaper2D, Warning, "PaperSprite '%ls' was using 2D physics which has been removed, it has been switched to 3D physics.", *GetPathName())
1808   Записывает в SpriteCollisionDomain значение ESpriteCollisionMode::Use3DPhysics
```

<a id="sym-25068"></a>

## UPaperSprite::PostLoad

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1812 · function

```
void UPaperSprite::PostLoad()
```

AST · строки 1812–1888

```
1814 Вызывает Super::PostLoad()
1816 Объявляет — const int32 PaperVer = GetLinkerCustomVersion(FPaperCustomVersion::GUID);
1818 Ветка препроцессора — #if !WITH_EDITORONLY_DATA
1819   Если (PaperVer < FPaperCustomVersion::LatestVersion)
1821     Вызывает UE_LOGF(LogPaper2D, Warning, "Stale UPaperSprite asset '%ls' with version %d detected in a cooked build (latest version is %d).  Please perform a full recook.", *GetPathName(), PaperVer, (int32)FPaperCustomVersion::LatestVersion)
1823   Ветка препроцессора — #else
1824     Если (UTexture2D* EffectiveTexture = GetBakedTexture())
1826       Вызывает EffectiveTexture->ConditionalPostLoad()
1829     Объявляет — bool bRebuildCollision = false;
1830     Объявляет — bool bRebuildRenderData = false;
1832     Если (PaperVer < FPaperCustomVersion::AddTransactionalToClasses)
1834       Вызывает SetFlags(RF_Transactional)
1837     Если (PaperVer < FPaperCustomVersion::RefactorPolygonStorageToSupportShapes)
1839       Вызывает UpdateGeometryToBeBoxPositionRelative(CollisionGeometry)
1840       Вызывает UpdateGeometryToBeBoxPositionRelative(RenderGeometry)
1843     Если (PaperVer < FPaperCustomVersion::AddPivotSnapToPixelGrid)
1845       Записывает в bSnapPivotToPixelGrid значение false
1848     Если (PaperVer < FPaperCustomVersion::FixTangentGenerationForFrontFace)
1850       Записывает в bRebuildRenderData значение true
1853     Если (PaperVer < FPaperCustomVersion::AddPixelsPerUnrealUnit)
1855       Записывает в PixelsPerUnrealUnit значение 1.0f
1856       Записывает в bRebuildCollision значение true
1857       Записывает в bRebuildRenderData значение true
1859     Иначе
1859       Если (PaperVer < FPaperCustomVersion::FixIncorrectCollisionOnSourceRotatedSprites)
1861         Записывает в bRebuildCollision значение true
1864     Если ((PaperVer < FPaperCustomVersion::AddDefaultCollisionProfileInSpriteAsset) && (BodySetup != nullptr))
1866       Вызывает BodySetup->DefaultInstance.SetCollisionProfileName(UCollisionProfile::BlockAllDynamic_ProfileName)
1869     Если ((PaperVer >= FPaperCustomVersion::AddSourceTextureSize) && NeedRescaleSpriteData())
1871       Вызывает RescaleSpriteData(GetSourceTexture())
1872       Записывает в bRebuildCollision значение true
1873       Записывает в bRebuildRenderData значение true
1876     Если (bRebuildCollision)
1878       Вызывает RebuildCollisionData()
1881     Если (bRebuildRenderData)
1883       Вызывает RebuildRenderData()
1886     Вызывает RefreshBakedData()
```

<a id="sym-25069"></a>

## UPaperSprite::RefreshBakedData

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1892 · function

```
void UPaperSprite::RefreshBakedData()
```

AST · строки 1892–1901

```
1895 Если (AtlasGroup == nullptr)
1897   Записывает в BakedSourceTexture значение GetSourceTexture()
1898   Записывает в BakedSourceUV значение SourceUV
1899   Записывает в BakedSourceDimension значение SourceDimension
```

<a id="sym-25070"></a>

## UPaperSprite::GetBakedTexture

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1904 · function

```
UTexture2D * UPaperSprite::GetBakedTexture() const
```

AST · строки 1904–1911

```
1906 Ветка препроцессора — #if WITH_EDITOR
1907   Возвращает (BakedSourceTexture != nullptr) ? ToRawPtr(BakedSourceTexture) : GetSourceTexture()
1908   Ветка препроцессора — #else
1909     Возвращает BakedSourceTexture
```

<a id="sym-25071"></a>

## UPaperSprite::GetBakedAdditionalSourceTextures

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1913 · function

```
void UPaperSprite::GetBakedAdditionalSourceTextures(FAdditionalSpriteTextureArray & OutTextureList) const
```

AST · строки 1913–1916

```
1915 Записывает в OutTextureList значение ToRawPtrTArrayUnsafe(AdditionalSourceTextures)
```

<a id="sym-25072"></a>

## UPaperSprite::GetMaterial

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1918 · function

```
UMaterialInterface * UPaperSprite::GetMaterial(int32 MaterialIndex) const
```

AST · строки 1918–1932

```
1920 Если (MaterialIndex == 0)
1922   Возвращает GetDefaultMaterial()
1924 Иначе
1924   Если (MaterialIndex == 1)
1926     Возвращает GetAlternateMaterial()
1928   Иначе
1930     Возвращает nullptr
```

<a id="sym-25073"></a>

## UPaperSprite::GetNumMaterials

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1934 · function

```
int32 UPaperSprite::GetNumMaterials() const
```

AST · строки 1934–1937

```
1936 Возвращает (AlternateMaterialSplitIndex != INDEX_NONE) ? 2 : 1
```

<a id="sym-25074"></a>

## FSpriteGeometryCollection::AddRectangleShape

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1942 · function

```
void FSpriteGeometryCollection::AddRectangleShape(FVector2D Position,FVector2D Size)
```

AST · строки 1942–1954

```
1944 Объявляет — const FVector2D HalfSize = Size * 0.5f;
1946 Объявляет — FSpriteGeometryShape& NewShape = *new (Shapes) FSpriteGeometryShape();
1947 Операция — new (NewShape.Vertices) FVector2D(-HalfSize.X, -HalfSize.Y)
1948 Операция — new (NewShape.Vertices) FVector2D(+HalfSize.X, -HalfSize.Y)
1949 Операция — new (NewShape.Vertices) FVector2D(+HalfSize.X, +HalfSize.Y)
1950 Операция — new (NewShape.Vertices) FVector2D(-HalfSize.X, +HalfSize.Y)
1951 Записывает в NewShape.ShapeType значение ESpriteShapeType::Box
1952 Записывает в NewShape.BoxSize значение Size
1953 Записывает в NewShape.BoxPosition значение Position
```

<a id="sym-25075"></a>

## FSpriteGeometryCollection::AddCircleShape

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1956 · function

```
void FSpriteGeometryCollection::AddCircleShape(FVector2D Position,FVector2D Size)
```

AST · строки 1956–1962

```
1958 Объявляет — FSpriteGeometryShape& NewShape = *new (Shapes) FSpriteGeometryShape();
1959 Записывает в NewShape.ShapeType значение ESpriteShapeType::Circle
1960 Записывает в NewShape.BoxSize значение Size
1961 Записывает в NewShape.BoxPosition значение Position
```

<a id="sym-25076"></a>

## FSpriteGeometryCollection::Reset

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1964 · function

```
void FSpriteGeometryCollection::Reset()
```

AST · строки 1964–1968

```
1966 Вызывает Shapes.Empty()
1967 Записывает в GeometryType значение ESpritePolygonMode::TightBoundingBox
```

<a id="sym-25077"></a>

## FSpriteGeometryCollection::Triangulate

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 1970 · function

```
void FSpriteGeometryCollection::Triangulate(TArray<FVector2D> & Target,bool bIncludeBoxes) const
```

AST · строки 1970–2036

```
1972 Вызывает Target.Empty()
1974 Объявляет — TArray<FVector2D> AllGeneratedTriangles;
1977 Объявляет — TArray<bool> PolygonsNegativeWinding;
1978 Объявляет — TArray<TArray<FVector2D> > ValidPolygonTriangles;
1979 Вызывает PolygonsNegativeWinding.Empty(Shapes.Num())
1980 Вызывает ValidPolygonTriangles.Empty(Shapes.Num())
1981 Объявляет — bool bSourcePolygonHasHoles = false;
1985 Цикл — for (int32 PolygonIndex = 0; PolygonIndex < Shapes.Num(); ++PolygonIndex)
1987   Объявляет — const FSpriteGeometryShape& SourcePolygon = Shapes[PolygonIndex];
1989   Если ((SourcePolygon.ShapeType == ESpriteShapeType::Polygon) || (bIncludeBoxes && (SourcePolygon.ShapeType == ESpriteShapeType::Box)))
1991     Если (SourcePolygon.Vertices.Num() >= 3)
1993       Объявляет — TArray<FVector2D> TextureSpaceVertices;
1994       Вызывает SourcePolygon.GetTextureSpaceVertices(/*out*/ TextureSpaceVertices)
1996       Объявляет — TArray<FVector2D>& FixedVertices = *new (ValidPolygonTriangles) TArray<FVector2D>();
1997       Вызывает FGeomTools2D::CorrectPolygonWinding(/*out*/ FixedVertices, TextureSpaceVertices, SourcePolygon.bNegativeWinding)
1998       Вызывает PolygonsNegativeWinding.Add(SourcePolygon.bNegativeWinding)
2001     Если (SourcePolygon.bNegativeWinding)
2003       Записывает в bSourcePolygonHasHoles значение true
2009 Если (!FGeomTools2D::ArePolygonsValid(ValidPolygonTriangles))
2011   Завершает вызов без значения
2015 Записывает в ValidPolygonTriangles значение FGeomTools2D::ReducePolygons(ValidPolygonTriangles, PolygonsNegativeWinding)
2018 Цикл — for (int32 PolygonIndex = 0; PolygonIndex < ValidPolygonTriangles.Num(); ++PolygonIndex)
2020   Объявляет — TArray<FVector2D> Generated2DTriangles;
2021   Если (FGeomTools2D::TriangulatePoly(Generated2DTriangles, ValidPolygonTriangles[PolygonIndex], bAvoidVertexMerging))
2023     Вызывает AllGeneratedTriangles.Append(Generated2DTriangles)
2028 Если (!bSourcePolygonHasHoles && !bAvoidVertexMerging && ((ValidPolygonTriangles.Num() > 1) && (AllGeneratedTriangles.Num() > 1)))
2030   Объявляет — TArray<FVector2D> TrianglesCopy = AllGeneratedTriangles;
2031   Вызывает AllGeneratedTriangles.Empty()
2032   Вызывает FGeomTools2D::RemoveRedundantTriangles(/*out*/ AllGeneratedTriangles, TrianglesCopy)
2035 Вызывает Target.Append(AllGeneratedTriangles)
```

<a id="sym-25078"></a>

## AreVectorsParallel

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 2038 · function

```
bool AreVectorsParallel(const FVector2D & Vector1,const FVector2D & Vector2,float Threshold=KINDA_SMALL_NUMBER)
```

AST · строки 2038–2044

```
2040 Объявляет — const float DotProduct = FVector2D::DotProduct(Vector1, Vector2);
2041 Объявляет — const float LengthProduct = Vector1.Size() * Vector2.Size();
2043 Возвращает FMath::IsNearlyEqual(FMath::Abs(DotProduct / LengthProduct), 1.0f, Threshold)
```

<a id="sym-25079"></a>

## AreVectorsPerpendicular

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 2046 · function

```
bool AreVectorsPerpendicular(const FVector2D & Vector1,const FVector2D & Vector2,float Threshold=KINDA_SMALL_NUMBER)
```

AST · строки 2046–2050

```
2048 Объявляет — const float DotProduct = FVector2D::DotProduct(Vector1, Vector2);
2049 Возвращает FMath::IsNearlyEqual(DotProduct, 0.0f, Threshold)
```

<a id="sym-25080"></a>

## FSpriteGeometryCollection::ConditionGeometry

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 2052 · function

```
bool FSpriteGeometryCollection::ConditionGeometry()
```

AST · строки 2052–2090

```
2054 Объявляет — bool bModifiedGeometry = false;
2056 Перебор — for (FSpriteGeometryShape& Shape : Shapes)
2058   Если ((Shape.ShapeType == ESpriteShapeType::Polygon) && (Shape.Vertices.Num() == 4))
2060     Объявляет — const FVector2D& A = Shape.Vertices[0];
2061     Объявляет — const FVector2D& B = Shape.Vertices[1];
2062     Объявляет — const FVector2D& C = Shape.Vertices[2];
2063     Объявляет — const FVector2D& D = Shape.Vertices[3];
2065     Объявляет — const FVector2D AB = B - A;
2066     Объявляет — const FVector2D BC = C - B;
2067     Объявляет — const FVector2D CD = D - C;
2068     Объявляет — const FVector2D DA = A - D;
2070     Если (AreVectorsPerpendicular(AB, BC) && AreVectorsPerpendicular(CD, DA) && AreVectorsParallel(AB, CD) && AreVectorsParallel(BC, DA))
2076       Объявляет — const bool bMeetsRotationConstraint = FMath::IsNearlyEqual(AB.Y, 0.0f);
2077       Если (bMeetsRotationConstraint)
2079         Объявляет — const FVector2D NewPivotTextureSpace = Shape.GetPolygonCentroid();
2080         Вызывает Shape.SetNewPivot(NewPivotTextureSpace)
2081         Записывает в Shape.BoxSize значение FVector2D(AB.Size(), DA.Size())
2082         Записывает в Shape.ShapeType значение ESpriteShapeType::Box
2083         Записывает в bModifiedGeometry значение true
2089 Возвращает bModifiedGeometry
```

<a id="sym-25081"></a>

## FSpriteGeometryCollisionBuilderBase::FSpriteGeometryCollisionBuilderBase

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 2095 · function

```
FSpriteGeometryCollisionBuilderBase::FSpriteGeometryCollisionBuilderBase(UBodySetup * InBodySetup)
```

AST · строки 2095–2103

```
2096 Инициализирует — : MyBodySetup(InBodySetup) , UnrealUnitsPerPixel(1.0f) , CollisionThickness(64.0f) , ZOffsetAmount(0.0f) , CollisionDomain(ESpriteCollisionMode::Use3DPhysics)
2102 Вызывает check(MyBodySetup)
```

<a id="sym-25082"></a>

## FSpriteGeometryCollisionBuilderBase::ProcessGeometry

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 2105 · function

```
void FSpriteGeometryCollisionBuilderBase::ProcessGeometry(const FSpriteGeometryCollection & InGeometry)
```

AST · строки 2105–2111

```
2108 Вызывает AddBoxCollisionShapesToBodySetup(InGeometry)
2109 Вызывает AddPolygonCollisionShapesToBodySetup(InGeometry)
2110 Вызывает AddCircleCollisionShapesToBodySetup(InGeometry)
```

<a id="sym-25083"></a>

## FSpriteGeometryCollisionBuilderBase::Finalize

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 2113 · function

```
void FSpriteGeometryCollisionBuilderBase::Finalize()
```

AST · строки 2113–2118

```
2116 Вызывает MyBodySetup->InvalidatePhysicsData()
2117 Вызывает MyBodySetup->CreatePhysicsMeshes()
```

<a id="sym-25084"></a>

## FSpriteGeometryCollisionBuilderBase::AddBoxCollisionShapesToBodySetup

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 2120 · function

```
void FSpriteGeometryCollisionBuilderBase::AddBoxCollisionShapesToBodySetup(const FSpriteGeometryCollection & InGeometry)
```

AST · строки 2120–2157

```
2123 Перебор — for (const FSpriteGeometryShape& Shape : InGeometry.Shapes)
2125   Если (Shape.ShapeType == ESpriteShapeType::Box)
2128     Объявляет — const FVector2D& BoxSizeInTextureSpace = Shape.BoxSize;
2129     Объявляет — const FVector2D CenterInTextureSpace = Shape.BoxPosition;
2130     Объявляет — const FVector2D CenterInPivotSpace = ConvertTextureSpaceToPivotSpace(CenterInTextureSpace);
2133     Объявляет — const FVector2D BoxSizeInPivotSpace = ConvertTextureSpaceToPivotSpaceNoTranslation(BoxSizeInTextureSpace);
2134     Объявляет — const FVector2D BoxSize2D = BoxSizeInPivotSpace * UnrealUnitsPerPixel;
2135     Объявляет — const FVector2D CenterInScaledSpace = CenterInPivotSpace * UnrealUnitsPerPixel;
2138     Выбор ветви — switch (CollisionDomain)
2140       Ветка ESpriteCollisionMode::Use3DPhysics
2142         Объявляет — const FVector BoxPos3D = (PaperAxisX * CenterInScaledSpace.X) + (PaperAxisY * CenterInScaledSpace.Y) + (PaperAxisZ * ZOffsetAmount);
2143         Объявляет — const FVector BoxSize3D = (PaperAxisX * BoxSize2D.X) + (PaperAxisY * BoxSize2D.Y) + (PaperAxisZ * CollisionThickness);
2146         Объявляет — FKBoxElem& Box = *new (MyBodySetup->AggGeom.BoxElems) FKBoxElem(FMath::Abs(BoxSize3D.X), FMath::Abs(BoxSize3D.Y), FMath::Abs(BoxSize3D.Z));
2147         Записывает в Box.Center значение BoxPos3D
2148         Записывает в Box.Rotation значение FRotator(Shape.Rotation, 0.0f, 0.0f)
2150         Выходит из ближайшего цикла или switch — break;
2151       Ветка default
2152         Вызывает check(false)
2153         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-25085"></a>

## FSpriteGeometryCollisionBuilderBase::AddPolygonCollisionShapesToBodySetup

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 2159 · function

```
void FSpriteGeometryCollisionBuilderBase::AddPolygonCollisionShapesToBodySetup(const FSpriteGeometryCollection & InGeometry)
```

AST · строки 2159–2205

```
2162 Объявляет — TArray<FVector2D> CollisionData;
2163 Вызывает InGeometry.Triangulate(/*out*/ CollisionData, /*bIncludeBoxes=*/ false)
2166 Перебор — for (FVector2D& Point : CollisionData)
2168   Записывает в Point значение ConvertTextureSpaceToPivotSpace(Point) * UnrealUnitsPerPixel
2175 Выбор ветви — switch (CollisionDomain)
2177   Ветка ESpriteCollisionMode::Use3DPhysics
2179     Объявляет — UBodySetup* BodySetup3D = MyBodySetup;
2181     Объявляет — const FVector HalfThicknessVector = PaperAxisZ * 0.5f * CollisionThickness;
2183     Объявляет — int32 RunningIndex = 0;
2184     Цикл — for (int32 TriIndex = 0; TriIndex < CollisionData.Num() / 3; ++TriIndex)
2186       Объявляет — FKConvexElem& ConvexTri = *new (BodySetup3D->AggGeom.ConvexElems) FKConvexElem();
2187       Вызывает ConvexTri.VertexData.Empty(6)
2188       Цикл — for (int32 Index = 0; Index < 3; ++Index)
2190         Объявляет — const FVector2D& Pos2D = CollisionData[RunningIndex++];
2192         Объявляет — const FVector Pos3D = (PaperAxisX * Pos2D.X) + (PaperAxisY * Pos2D.Y) + (PaperAxisZ * ZOffsetAmount);
2194         Операция — new (ConvexTri.VertexData) FVector(Pos3D - HalfThicknessVector)
2195         Операция — new (ConvexTri.VertexData) FVector(Pos3D + HalfThicknessVector)
2197       Вызывает ConvexTri.UpdateElemBox()
2200     Выходит из ближайшего цикла или switch — break;
2201   Ветка default
2202     Вызывает check(false)
2203     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-25086"></a>

## FSpriteGeometryCollisionBuilderBase::AddCircleCollisionShapesToBodySetup

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 2207 · function

```
void FSpriteGeometryCollisionBuilderBase::AddCircleCollisionShapesToBodySetup(const FSpriteGeometryCollection & InGeometry)
```

AST · строки 2207–2244

```
2210 Перебор — for (const FSpriteGeometryShape& Shape : InGeometry.Shapes)
2212   Если (Shape.ShapeType == ESpriteShapeType::Circle)
2215     Объявляет — const FVector2D& CircleSizeInTextureSpace = Shape.BoxSize;
2216     Объявляет — const FVector2D& CenterInTextureSpace = Shape.BoxPosition;
2217     Объявляет — const FVector2D CenterInPivotSpace = ConvertTextureSpaceToPivotSpace(CenterInTextureSpace);
2220     Объявляет — const FVector2D CircleSizeInPivotSpace = ConvertTextureSpaceToPivotSpaceNoTranslation(CircleSizeInTextureSpace);
2221     Объявляет — const FVector2D CircleSize2D = CircleSizeInPivotSpace * UnrealUnitsPerPixel;
2222     Объявляет — const FVector2D CenterInScaledSpace = CenterInPivotSpace * UnrealUnitsPerPixel;
2225     Объявляет — const float AverageDiameter = (FMath::Abs(CircleSize2D.X) + FMath::Abs(CircleSize2D.Y)) * 0.5f;
2226     Объявляет — const float AverageRadius = AverageDiameter * 0.5f;
2229     Выбор ветви — switch (CollisionDomain)
2231       Ветка ESpriteCollisionMode::Use3DPhysics
2234         Объявляет — FKSphereElem& Sphere = *new (MyBodySetup->AggGeom.SphereElems) FKSphereElem(AverageRadius);
2235         Записывает в Sphere.Center значение (PaperAxisX * CenterInScaledSpace.X) + (PaperAxisY * CenterInScaledSpace.Y) + (PaperAxisZ * ZOffsetAmount)
2237         Выходит из ближайшего цикла или switch — break;
2238       Ветка default
2239         Вызывает check(false)
2240         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-25087"></a>

## FSpriteGeometryCollisionBuilderBase::ConvertTextureSpaceToPivotSpace

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 2246 · function

```
FVector2D FSpriteGeometryCollisionBuilderBase::ConvertTextureSpaceToPivotSpace(const FVector2D & Input) const
```

AST · строки 2246–2249

```
2248 Возвращает Input
```

<a id="sym-25088"></a>

## FSpriteGeometryCollisionBuilderBase::ConvertTextureSpaceToPivotSpaceNoTranslation

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSprite.cpp, строка 2251 · function

```
FVector2D FSpriteGeometryCollisionBuilderBase::ConvertTextureSpaceToPivotSpaceNoTranslation(const FVector2D & Input) const
```

AST · строки 2251–2254

```
2253 Возвращает Input
```

<a id="sym-25089"></a>

## APaperSpriteActor::APaperSpriteActor

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteActor.cpp, строка 13 · function

```
APaperSpriteActor::APaperSpriteActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–21

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в RenderComponent значение CreateDefaultSubobject<UPaperSpriteComponent>(TEXT("RenderComponent"))
17 Вызывает RenderComponent->SetCollisionProfileName(UCollisionProfile::BlockAll_ProfileName)
18 Записывает в RenderComponent->Mobility значение EComponentMobility::Static
20 Записывает в RootComponent значение RenderComponent
```

<a id="sym-25090"></a>

## APaperSpriteActor::GetReferencedContentObjects

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteActor.cpp, строка 24 · function

```
bool APaperSpriteActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

AST · строки 24–33

```
26 Вызывает Super::GetReferencedContentObjects(Objects)
28 Если (UPaperSprite* SourceSprite = RenderComponent->GetSprite())
30   Вызывает Objects.Add(SourceSprite)
32 Возвращает true
```

<a id="sym-25091"></a>

## UPaperSpriteAtlas::UPaperSpriteAtlas

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteAtlas.cpp, строка 12 · function

```
UPaperSpriteAtlas::UPaperSpriteAtlas(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–25

```
13 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITORONLY_DATA , MaxWidth(2048) , MaxHeight(2048) , MipCount(1) , PaddingType(EPaperSpriteAtlasPadding::DilateBorder) , Padding(1) , CompressionSettings(TextureCompressionSettings::TC_Default) , Filter(TextureFilter::TF_Bilinear) , bRebuildAtlas(false)
24 Пустое тело функции.
```

<a id="sym-25092"></a>

## UPaperSpriteAtlas::GetAssetRegistryTags

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteAtlas.cpp, строка 27 · function

```
void UPaperSpriteAtlas::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 27–34

```
29 Вызывает Super::GetAssetRegistryTags(Context)
31 Ветка препроцессора — #if WITH_EDITORONLY_DATA
32   Вызывает Context.AddTag(FAssetRegistryTag(GET_MEMBER_NAME_CHECKED(UPaperSpriteAtlas, AtlasDescription), AtlasDescription, FAssetRegistryTag::TT_Hidden))
```

<a id="sym-25093"></a>

## UPaperSpriteAtlas::PostDuplicate

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteAtlas.cpp, строка 38 · function

```
void UPaperSpriteAtlas::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 38–42

```
40 Вызывает Super::PostDuplicate(bDuplicateForPIE)
41 Вызывает FPlatformMisc::CreateGuid(AtlasGUID)
```

<a id="sym-25094"></a>

## UPaperSpriteAtlas::PostInitProperties

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteAtlas.cpp, строка 44 · function

```
void UPaperSpriteAtlas::PostInitProperties()
```

AST · строки 44–48

```
46 Вызывает Super::PostInitProperties()
47 Вызывает FPlatformMisc::CreateGuid(AtlasGUID)
```

<a id="sym-25095"></a>

## UPaperSpriteBlueprintLibrary::MakeBrushFromSprite

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteBlueprintLibrary.cpp, строка 11 · function

```
FSlateBrush UPaperSpriteBlueprintLibrary::MakeBrushFromSprite(UPaperSprite * Sprite,int32 Width,int32 Height)
```

AST · строки 11–27

```
13 Если ( Sprite )
15   Объявляет — const FSlateAtlasData SpriteAtlasData = Sprite->GetSlateAtlasData();
16   Объявляет — const FVector2D SpriteSize = SpriteAtlasData.GetSourceDimensions();
18   Объявляет — FSlateBrush Brush;
19   Вызывает Brush.SetResourceObject(Sprite)
20   Записывает в Width значение ( Width > 0 ) ? Width : SpriteSize.X
21   Записывает в Height значение ( Height > 0 ) ? Height : SpriteSize.Y
22   Записывает в Brush.ImageSize значение FVector2D(Width, Height)
23   Возвращает Brush
26 Возвращает FSlateNoResource()
```

<a id="sym-25096"></a>

## UPaperSpriteComponent::UPaperSpriteComponent

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteComponent.cpp, строка 21 · function

```
UPaperSpriteComponent::UPaperSpriteComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–32

```
22 Инициализирует — : Super(ObjectInitializer)
24 Вызывает SetCollisionProfileName(UCollisionProfile::BlockAllDynamic_ProfileName)
26 Записывает в MaterialOverride_DEPRECATED значение nullptr
28 Записывает в SpriteColor значение FLinearColor::White
30 Записывает в CastShadow значение false
31 Записывает в bUseAsOccluder значение false
```

<a id="sym-25097"></a>

## UPaperSpriteComponent::PostEditChangeProperty

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteComponent.cpp, строка 35 · function

```
void UPaperSpriteComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 35–40

```
37 Вызывает FBodyInstanceEditorHelpers::EnsureConsistentMobilitySimulationSettingsOnPostEditChange(this, PropertyChangedEvent)
39 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-25098"></a>

## UPaperSpriteComponent::Serialize

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteComponent.cpp, строка 43 · function

```
void UPaperSpriteComponent::Serialize(FArchive & Ar)
```

AST · строки 43–48

```
45 Вызывает Super::Serialize(Ar)
47 Вызывает Ar.UsingCustomVersion(FPaperCustomVersion::GUID)
```

<a id="sym-25099"></a>

## UPaperSpriteComponent::PostLoad

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteComponent.cpp, строка 50 · function

```
void UPaperSpriteComponent::PostLoad()
```

AST · строки 50–69

```
52 Вызывает Super::PostLoad()
54 Объявляет — const int32 PaperVer = GetLinkerCustomVersion(FPaperCustomVersion::GUID);
56 Если (PaperVer < FPaperCustomVersion::ConvertPaperSpriteComponentToBeMeshComponent)
58   Если (MaterialOverride_DEPRECATED != nullptr)
60     Вызывает SetMaterial(0, MaterialOverride_DEPRECATED)
64 Если (PaperVer < FPaperCustomVersion::FixVertexColorSpace)
66   Объявляет — const FColor SRGBColor = SpriteColor.ToFColor(/*bSRGB=*/ true);
67   Записывает в SpriteColor значение SRGBColor.ReinterpretAsLinear()
```

<a id="sym-25100"></a>

## UPaperSpriteComponent::CreateSceneProxy

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteComponent.cpp, строка 71 · function

```
FPrimitiveSceneProxy * UPaperSpriteComponent::CreateSceneProxy()
```

AST · строки 71–88

```
73 Объявляет — FPaperSpriteSceneProxy* NewProxy = new FPaperSpriteSceneProxy(this);
74 Если (SourceSprite != nullptr)
76   Объявляет — FSpriteDrawCallRecord DrawCall;
77   Вызывает DrawCall.BuildFromSprite(SourceSprite)
78   Записывает в DrawCall.Color значение SpriteColor.ToFColor(/*bSRGB=*/ false)
80   Объявляет — FPaperSpriteSceneProxy* InSceneProxy = (FPaperSpriteSceneProxy*)NewProxy;
81   Вызывает ENQUEUE_RENDER_COMMAND(FCreatePaperSpriteProxy_SetSprite)( [InSceneProxy, DrawCall, SplitIndex = SourceSprite->AlternateMaterialSplitIndex](FRHICommandListImmediate& RHICmdList) { InSceneProxy->SetSprite_RenderThread(DrawCall, SplitIndex); })
87 Возвращает NewProxy
```

<a id="sym-25101"></a>

## UPaperSpriteComponent::CreateSceneProxy::__anon564d5c920102

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteComponent.cpp, строка 83 · function

```
UPaperSpriteComponent::CreateSceneProxy::__anon564d5c920102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — [InSceneProxy, DrawCall, SplitIndex = SourceSprite->AlternateMaterialSplitIndex]
84 Вызывает InSceneProxy->SetSprite_RenderThread(DrawCall, SplitIndex)
```

<a id="sym-25102"></a>

## UPaperSpriteComponent::CalcBounds

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteComponent.cpp, строка 90 · function

```
FBoxSphereBounds UPaperSpriteComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 90–117

```
92 Если (SourceSprite != nullptr)
95   Объявляет — FBoxSphereBounds NewBounds = SourceSprite->GetRenderBounds().TransformBy(LocalToWorld);
98   Если (UBodySetup* BodySetup = SourceSprite->BodySetup)
100     Объявляет — const FBox AggGeomBox = BodySetup->AggGeom.CalcAABB(LocalToWorld);
101     Если (AggGeomBox.IsValid)
103       Записывает в NewBounds значение Union(NewBounds,FBoxSphereBounds(AggGeomBox))
108   Обновляет NewBounds.BoxExtent операцией *= с BoundsScale
109   Обновляет NewBounds.SphereRadius операцией *= с BoundsScale
111   Возвращает NewBounds
113 Иначе
115   Возвращает FBoxSphereBounds(LocalToWorld.GetLocation(), FVector::ZeroVector, 0.f)
```

<a id="sym-25103"></a>

## UPaperSpriteComponent::SendRenderDynamicData_Concurrent

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteComponent.cpp, строка 119 · function

```
void UPaperSpriteComponent::SendRenderDynamicData_Concurrent()
```

AST · строки 119–135

```
121 Если (SceneProxy != nullptr)
123   Объявляет — FSpriteDrawCallRecord DrawCall;
124   Вызывает DrawCall.BuildFromSprite(SourceSprite)
125   Записывает в DrawCall.Color значение SpriteColor.ToFColor(/*bSRGB=*/ false)
126   Объявляет — const int32 SplitIndex = (SourceSprite != nullptr) ? SourceSprite->AlternateMaterialSplitIndex : INDEX_NONE;
128   Объявляет — FPaperSpriteSceneProxy* InSceneProxy = (FPaperSpriteSceneProxy*)SceneProxy;
129   Вызывает ENQUEUE_RENDER_COMMAND(FSendPaperSpriteComponentDynamicData)( [InSceneProxy, DrawCall, SplitIndex](FRHICommandListImmediate& RHICmdList) { InSceneProxy->SetSprite_RenderThread(DrawCall, SplitIndex); })
```

<a id="sym-25104"></a>

## UPaperSpriteComponent::SendRenderDynamicData_Concurrent::__anon564d5c920202

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteComponent.cpp, строка 131 · function

```
UPaperSpriteComponent::SendRenderDynamicData_Concurrent::__anon564d5c920202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — [InSceneProxy, DrawCall, SplitIndex]
132 Вызывает InSceneProxy->SetSprite_RenderThread(DrawCall, SplitIndex)
```

<a id="sym-25105"></a>

## UPaperSpriteComponent::HasAnySockets

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteComponent.cpp, строка 137 · function

```
bool UPaperSpriteComponent::HasAnySockets() const
```

AST · строки 137–145

```
139 Если (SourceSprite != nullptr)
141   Возвращает SourceSprite->HasAnySockets()
144 Возвращает false
```

<a id="sym-25106"></a>

## UPaperSpriteComponent::DoesSocketExist

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteComponent.cpp, строка 147 · function

```
bool UPaperSpriteComponent::DoesSocketExist(FName InSocketName) const
```

AST · строки 147–158

```
149 Если (SourceSprite != nullptr)
151   Если (FPaperSpriteSocket* Socket = SourceSprite->FindSocket(InSocketName))
153     Возвращает true
157 Возвращает false
```

<a id="sym-25107"></a>

## UPaperSpriteComponent::GetSocketTransform

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteComponent.cpp, строка 160 · function

```
FTransform UPaperSpriteComponent::GetSocketTransform(FName InSocketName,ERelativeTransformSpace TransformSpace) const
```

AST · строки 160–193

```
162 Если (SourceSprite != nullptr)
164   Если (FPaperSpriteSocket* Socket = SourceSprite->FindSocket(InSocketName))
166     Объявляет — FTransform SocketLocalTransform = Socket->LocalTransform;
167     Вызывает SocketLocalTransform.ScaleTranslation(SourceSprite->GetUnrealUnitsPerPixel())
169     Выбор ветви — switch (TransformSpace)
171       Ветка RTS_World
172         Возвращает SocketLocalTransform * GetComponentTransform()
174       Ветка RTS_Actor
175         Если (const AActor* Actor = GetOwner())
177           Объявляет — const FTransform SocketTransform = SocketLocalTransform * GetComponentTransform();
178           Возвращает SocketTransform.GetRelativeTransform(Actor->GetTransform())
180         Выходит из ближайшего цикла или switch — break;
182       Ветка RTS_Component
183       Ветка RTS_ParentBoneSpace
184         Возвращает SocketLocalTransform
186       Ветка default
187         Вызывает check(false)
192 Возвращает Super::GetSocketTransform(InSocketName, TransformSpace)
```

<a id="sym-25108"></a>

## UPaperSpriteComponent::QuerySupportedSockets

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteComponent.cpp, строка 195 · function

```
void UPaperSpriteComponent::QuerySupportedSockets(TArray<FComponentSocketDescription> & OutSockets) const
```

AST · строки 195–201

```
197 Если (SourceSprite != nullptr)
199   Возвращает SourceSprite->QuerySupportedSockets(OutSockets)
```

<a id="sym-25109"></a>

## UPaperSpriteComponent::GetBodySetup

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteComponent.cpp, строка 203 · function

```
UBodySetup * UPaperSpriteComponent::GetBodySetup()
```

AST · строки 203–206

```
205 Возвращает (SourceSprite != nullptr) ? SourceSprite->BodySetup : nullptr
```

<a id="sym-25110"></a>

## UPaperSpriteComponent::SetSprite

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteComponent.cpp, строка 208 · function

```
bool UPaperSpriteComponent::SetSprite(class UPaperSprite * NewSprite)
```

AST · строки 208–235

```
210 Если (NewSprite != SourceSprite)
213   Объявляет — AActor* ComponentOwner = GetOwner();
214   Если ((ComponentOwner == nullptr) || AreDynamicDataChangesAllowed())
216     Записывает в SourceSprite значение NewSprite
219     Вызывает MarkRenderStateDirty()
222     Вызывает RecreatePhysicsState()
225     Вызывает IStreamingManager::Get().NotifyPrimitiveUpdated(this)
228     Вызывает UpdateBounds()
230     Возвращает true
234 Возвращает false
```

<a id="sym-25111"></a>

## UPaperSpriteComponent::GetUsedTextures

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteComponent.cpp, строка 237 · function

```
void UPaperSpriteComponent::GetUsedTextures(TArray<UTexture * > & OutTextures,EMaterialQualityLevel::Type QualityLevel)
```

AST · строки 237–260

```
240 Если (SourceSprite != nullptr)
242   Если (UTexture* BakedTexture = SourceSprite->GetBakedTexture())
244     Вызывает OutTextures.AddUnique(BakedTexture)
247   Объявляет — FAdditionalSpriteTextureArray AdditionalTextureList;
248   Вызывает SourceSprite->GetBakedAdditionalSourceTextures(/*out*/ AdditionalTextureList)
249   Перебор — for (UTexture* AdditionalTexture : AdditionalTextureList)
251     Если (AdditionalTexture != nullptr)
253       Вызывает OutTextures.AddUnique(AdditionalTexture)
259 Вызывает Super::GetUsedTextures(OutTextures, QualityLevel)
```

<a id="sym-25112"></a>

## UPaperSpriteComponent::GetMaterial

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteComponent.cpp, строка 262 · function

```
UMaterialInterface * UPaperSpriteComponent::GetMaterial(int32 MaterialIndex) const
```

AST · строки 262–274

```
264 Если (OverrideMaterials.IsValidIndex(MaterialIndex) && (OverrideMaterials[MaterialIndex] != nullptr))
266   Возвращает OverrideMaterials[MaterialIndex]
268 Иначе
268   Если (SourceSprite != nullptr)
270     Возвращает SourceSprite->GetMaterial(MaterialIndex)
273 Возвращает nullptr
```

<a id="sym-25113"></a>

## UPaperSpriteComponent::GetUsedMaterials

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteComponent.cpp, строка 276 · function

```
void UPaperSpriteComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

Возвращает результат Super::GetUsedMaterials с аргументами OutMaterials, bGetDebugMaterials. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–279

```
278 Возвращает Super::GetUsedMaterials(OutMaterials, bGetDebugMaterials)
```

<a id="sym-25114"></a>

## UPaperSpriteComponent::GetStreamingRenderAssetInfo

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteComponent.cpp, строка 281 · function

```
void UPaperSpriteComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

Возвращает результат Super::GetStreamingRenderAssetInfo с аргументами LevelContext, OutStreamingRenderAssets. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–285

```
284 Возвращает Super::GetStreamingRenderAssetInfo(LevelContext, OutStreamingRenderAssets)
```

<a id="sym-25115"></a>

## UPaperSpriteComponent::GetNumMaterials

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteComponent.cpp, строка 287 · function

```
int32 UPaperSpriteComponent::GetNumMaterials() const
```

AST · строки 287–297

```
289 Если (SourceSprite != nullptr)
291   Возвращает FMath::Max<int32>(OverrideMaterials.Num(), SourceSprite->GetNumMaterials())
293 Иначе
295   Возвращает FMath::Max<int32>(OverrideMaterials.Num(), 1)
```

<a id="sym-25116"></a>

## UPaperSpriteComponent::GetSprite

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteComponent.cpp, строка 299 · function

```
UPaperSprite * UPaperSpriteComponent::GetSprite()
```

AST · строки 299–302

```
301 Возвращает SourceSprite
```

<a id="sym-25117"></a>

## UPaperSpriteComponent::SetSpriteColor

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteComponent.cpp, строка 304 · function

```
void UPaperSpriteComponent::SetSpriteColor(FLinearColor NewColor)
```

AST · строки 304–314

```
307 Если (AreDynamicDataChangesAllowed() && (SpriteColor != NewColor))
309   Записывает в SpriteColor значение NewColor
312   Вызывает MarkRenderDynamicDataDirty()
```

<a id="sym-25118"></a>

## UPaperSpriteComponent::GetWireframeColor

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteComponent.cpp, строка 316 · function

```
FLinearColor UPaperSpriteComponent::GetWireframeColor() const
```

AST · строки 316–333

```
318 Если (Mobility == EComponentMobility::Static)
320   Возвращает FColor(0, 255, 255, 255)
322 Иначе
324   Если (BodyInstance.bSimulatePhysics)
326     Возвращает FColor(0, 255, 128, 255)
328   Иначе
330     Возвращает FColor(255, 0, 255, 255)
```

<a id="sym-25119"></a>

## UPaperSpriteComponent::AdditionalStatObject

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteComponent.cpp, строка 335 · function

```
const UObject * UPaperSpriteComponent::AdditionalStatObject() const
```

AST · строки 335–338

```
337 Возвращает SourceSprite
```

<a id="sym-25120"></a>

## UPaperSpriteComponent::CheckForErrors

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteComponent.cpp, строка 341 · function

```
void UPaperSpriteComponent::CheckForErrors()
```

AST · строки 341–379

```
343 Вызывает Super::CheckForErrors()
345 Объявляет — AActor* Owner = GetOwner();
347 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < GetNumMaterials(); ++MaterialIndex)
349   Если (UMaterialInterface* Material = GetMaterial(MaterialIndex))
351     Если (!Material->IsTwoSided())
353       Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(Owner)) ->AddToken(FTextToken::Create(LOCTEXT("MapCheck_Message_PaperSpriteMaterialNotTwoSided", "The material applied to the sprite component is not marked as two-sided, which may cause lighting artifacts."))) ->AddToken(FUObjectToken::Create(Material)) ->AddToken(FMapErrorToken::Create(FName(TEXT("PaperSpriteMaterialNotTwoSided"))))
363 Если (IsCollisionEnabled() && (SourceSprite != nullptr) && (SourceSprite->BodySetup != nullptr) && (Owner != nullptr))
365   Объявляет — UBodySetup* BodySetup = SourceSprite->BodySetup;
368   Объявляет — const FVector& TotalScale3D = GetComponentTransform().GetScale3D();
369   Если (!TotalScale3D.IsUniform() && ((BodySetup->AggGeom.BoxElems.Num() > 0) || (BodySetup->AggGeom.SphylElems.Num() > 0) || (BodySetup->AggGeom.SphereElems.Num() > 0)))
371     Объявляет — FFormatNamedArguments Arguments;
372     Вызывает Arguments.Add(TEXT("SpriteName"), FText::FromString(SourceSprite->GetName()))
373     Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(Owner)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_Message_SimpleCollisionButNonUniformScaleSprite", "'{SpriteName}' has simple collision but is being scaled non-uniformly - collision creation will fail"), Arguments))) ->AddToken(FMapErrorToken::Create(FMapErrors::SimpleCollisionButNonUniformScale))
```

<a id="sym-25121"></a>

## UPaperSpriteComponent::SetTransientTextureOverride

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteComponent.cpp, строка 383 · function

```
void UPaperSpriteComponent::SetTransientTextureOverride(const UTexture * TextureToModifyOverrideFor,UTexture * OverrideTexture)
```

AST · строки 383–391

```
385 Объявляет — FPaperSpriteSceneProxy* InSceneProxy = (FPaperSpriteSceneProxy*)SceneProxy;
386 Вызывает ENQUEUE_RENDER_COMMAND(FSendPaperSpriteComponentDynamicData)( [InSceneProxy, TextureToModifyOverrideFor, OverrideTexture](FRHICommandListImmediate& RHICmdList) { InSceneProxy->SetTransientTextureOverride_RenderThread(TextureToModifyOverrideFor, OverrideTexture); })
```

<a id="sym-25122"></a>

## UPaperSpriteComponent::SetTransientTextureOverride::__anon564d5c920302

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteComponent.cpp, строка 388 · function

```
UPaperSpriteComponent::SetTransientTextureOverride::__anon564d5c920302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 388–390

```
387 Захват лямбды — [InSceneProxy, TextureToModifyOverrideFor, OverrideTexture]
389 Вызывает InSceneProxy->SetTransientTextureOverride_RenderThread(TextureToModifyOverrideFor, OverrideTexture)
```

<a id="sym-25123"></a>

## FPaperSpriteSceneProxy::FPaperSpriteSceneProxy

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteSceneProxy.cpp, строка 15 · function

```
FPaperSpriteSceneProxy::FPaperSpriteSceneProxy(UPaperSpriteComponent * InComponent)
```

AST · строки 15–20

```
16 Инициализирует — : FPaperRenderSceneProxy_SpriteBase(InComponent) , BodySetup(InComponent->GetBodySetup())
19 Вызывает SetWireframeColor(InComponent->GetWireframeColor())
```

<a id="sym-25124"></a>

## FPaperSpriteSceneProxy::GetTypeHash

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteSceneProxy.cpp, строка 22 · function

```
SIZE_T FPaperSpriteSceneProxy::GetTypeHash() const
```

AST · строки 22–26

```
24 Объявляет — static size_t UniquePointer;
25 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-25125"></a>

## FPaperSpriteSceneProxy::GetDynamicMeshElements

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteSceneProxy.cpp, строка 28 · function

```
void FPaperSpriteSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 28–83

```
30 Если (BodySetup != nullptr)
33   Если ((ViewFamily.EngineShowFlags.Collision /*@TODO: && bIsCollisionEnabled*/) && AllowDebugViewmodes())
35     Если (FMath::Abs(GetLocalToWorld().Determinant()) < SMALL_NUMBER)
41     Иначе
43       Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
45         Если (VisibilityMap & (1 << ViewIndex))
48           Объявляет — const UMaterial* LevelColorationMaterial = ViewFamily.EngineShowFlags.Lighting ? GEngine->ShadedLevelColorationLitMaterial : GEngine->ShadedLevelColorationUnlitMaterial;
51           Объявляет — auto CollisionMaterialInstance = new FColoredMaterialRenderProxy( LevelColorationMaterial->GetRenderProxy(), GetWireframeColor() );
56           Вызывает Collector.RegisterOneFrameMaterialProxy(CollisionMaterialInstance)
61           Объявляет — FTransform GeomTransform(GetLocalToWorld());
64           Объявляет — bool bDrawWireSelected = IsSelected();
65           Если (ViewFamily.EngineShowFlags.Collision)
67             Записывает в bDrawWireSelected значение true
71           Объявляет — const FColor CollisionColor = FColor(220,149,223,255);
73           Объявляет — const bool bUseSeparateColorPerHull = (Owner == nullptr);
74           Объявляет — const bool bDrawSolid = false;
75           Вызывает BodySetup->AggGeom.GetAggGeom(GeomTransform, GetSelectionColor(CollisionColor, bDrawWireSelected, IsHovered()).ToFColor(true), CollisionMaterialInstance, bUseSeparateColorPerHull, bDrawSolid, AlwaysHasVelocity(), ViewIndex, Collector)
82 Вызывает FPaperRenderSceneProxy::GetDynamicMeshElements(Views, ViewFamily, VisibilityMap, Collector)
```

<a id="sym-25126"></a>

## FPaperSpriteSceneProxy::GetTypeHash

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteSceneProxy.h, строка 17 · prototype

```
SIZE_T FPaperSpriteSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25124)

<a id="sym-25127"></a>

## FPaperSpriteSceneProxy::FPaperSpriteSceneProxy

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteSceneProxy.h, строка 19 · prototype

```
FPaperSpriteSceneProxy::FPaperSpriteSceneProxy(UPaperSpriteComponent * InComponent)
```

[Разбор связанной реализации](symbols-0026.md#sym-25123)

<a id="sym-25128"></a>

## FPaperSpriteSceneProxy::GetDynamicMeshElements

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteSceneProxy.h, строка 22 · prototype

```
void FPaperSpriteSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25125)

Комментарий исходника

```
FPrimitiveSceneProxy interface
```

<a id="sym-25129"></a>

## FPaperSpriteVertexBuffer::SetDynamicUsage

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteVertexBuffer.cpp, строка 10 · function

```
void FPaperSpriteVertexBuffer::SetDynamicUsage(bool bInDynamicUsage)
```

Выполняет присваивание bDynamicUsage из bInDynamicUsage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–13

```
12 Записывает в bDynamicUsage значение bInDynamicUsage
```

<a id="sym-25130"></a>

## FPaperSpriteVertexBuffer::CreateBuffers

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteVertexBuffer.cpp, строка 15 · function

```
void FPaperSpriteVertexBuffer::CreateBuffers(FRHICommandListBase & RHICmdList,int32 InNumVertices)
```

AST · строки 15–113

```
18 Если (NumAllocatedVertices > 0)
20   Вызывает ReleaseBuffers()
24 Объявляет — const EBufferUsageFlags Usage = BUF_ShaderResource | (bDynamicUsage ? BUF_Dynamic : BUF_Static);
25 Записывает в NumAllocatedVertices значение InNumVertices
27 Объявляет — uint32 PositionSize = NumAllocatedVertices * sizeof(FVector3f);
30 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("PaperSpritePositionBuffer"), PositionSize) .AddUsage(Usage) .DetermineInitialState();
35 Записывает в PositionBuffer.VertexBufferRHI значение RHICmdList.CreateBuffer(CreateDesc)
36 Если (RHISupportsManualVertexFetch(GMaxRHIShaderPlatform))
38   Записывает в PositionBufferSRV значение RHICmdList.CreateShaderResourceView( PositionBuffer.VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_FLOAT))
47 Объявляет — uint32 TangentSize = NumAllocatedVertices * 2 * sizeof(FPackedNormal);
50 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("PaperSpriteTangentBuffer"), TangentSize) .AddUsage(Usage) .DetermineInitialState();
55 Записывает в TangentBuffer.VertexBufferRHI значение RHICmdList.CreateBuffer(CreateDesc)
56 Если (RHISupportsManualVertexFetch(GMaxRHIShaderPlatform))
58   Записывает в TangentBufferSRV значение RHICmdList.CreateShaderResourceView( TangentBuffer.VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R8G8B8A8_SNORM))
66 Объявляет — uint32 TexCoordSize = NumAllocatedVertices * sizeof(FVector2f);
69 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("PaperSpriteTexCoordBuffer"), TexCoordSize) .AddUsage(Usage) .DetermineInitialState();
74 Записывает в TexCoordBuffer.VertexBufferRHI значение RHICmdList.CreateBuffer(CreateDesc)
75 Если (RHISupportsManualVertexFetch(GMaxRHIShaderPlatform))
77   Записывает в TexCoordBufferSRV значение RHICmdList.CreateShaderResourceView( TexCoordBuffer.VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_G32R32F))
85 Объявляет — uint32 ColorSize = NumAllocatedVertices * sizeof(FColor);
88 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("PaperSpriteColorBuffer"), ColorSize) .AddUsage(Usage) .DetermineInitialState();
93 Записывает в ColorBuffer.VertexBufferRHI значение RHICmdList.CreateBuffer(CreateDesc)
94 Если (RHISupportsManualVertexFetch(GMaxRHIShaderPlatform))
96   Записывает в ColorBufferSRV значение RHICmdList.CreateShaderResourceView( ColorBuffer.VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R8G8B8A8))
106 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateIndex<uint32>(TEXT("PaperSpriteIndexBuffer"), Vertices.Num()) .AddUsage(Usage) .DetermineInitialState();
111 Записывает в IndexBuffer.IndexBufferRHI значение RHICmdList.CreateBuffer(CreateDesc)
```

<a id="sym-25131"></a>

## FPaperSpriteVertexBuffer::ReleaseBuffers

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteVertexBuffer.cpp, строка 115 · function

```
void FPaperSpriteVertexBuffer::ReleaseBuffers()
```

AST · строки 115–129

```
117 Вызывает PositionBuffer.ReleaseRHI()
118 Вызывает TangentBuffer.ReleaseRHI()
119 Вызывает TexCoordBuffer.ReleaseRHI()
120 Вызывает ColorBuffer.ReleaseRHI()
121 Вызывает IndexBuffer.ReleaseRHI()
123 Вызывает TangentBufferSRV.SafeRelease()
124 Вызывает TexCoordBufferSRV.SafeRelease()
125 Вызывает ColorBufferSRV.SafeRelease()
126 Вызывает PositionBufferSRV.SafeRelease()
128 Записывает в NumAllocatedVertices значение 0
```

<a id="sym-25132"></a>

## FPaperSpriteVertexBuffer::CommitVertexData

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteVertexBuffer.cpp, строка 131 · function

```
void FPaperSpriteVertexBuffer::CommitVertexData(FRHICommandListBase & RHICmdList)
```

AST · строки 131–198

```
133 Если (Vertices.Num())
136   Если (NumAllocatedVertices != Vertices.Num())
138     Вызывает CreateBuffers(RHICmdList, Vertices.Num())
142   Объявляет — FVector3f* PositionBufferData = nullptr;
143   Объявляет — uint32 PositionSize = Vertices.Num() * sizeof(FVector3f);
145   Объявляет — void* Data = RHICmdList.LockBuffer(PositionBuffer.VertexBufferRHI, 0, PositionSize, RLM_WriteOnly);
146   Записывает в PositionBufferData значение static_cast<FVector3f*>(Data)
149   Объявляет — FPackedNormal* TangentBufferData = nullptr;
150   Объявляет — uint32 TangentSize = Vertices.Num() * 2 * sizeof(FPackedNormal);
152   Объявляет — void* Data = RHICmdList.LockBuffer(TangentBuffer.VertexBufferRHI, 0, TangentSize, RLM_WriteOnly);
153   Записывает в TangentBufferData значение static_cast<FPackedNormal*>(Data)
156   Объявляет — FVector2f* TexCoordBufferData = nullptr;
157   Объявляет — uint32 TexCoordSize = Vertices.Num() * sizeof(FVector2f);
159   Объявляет — void* Data = RHICmdList.LockBuffer(TexCoordBuffer.VertexBufferRHI, 0, TexCoordSize, RLM_WriteOnly);
160   Записывает в TexCoordBufferData значение static_cast<FVector2f*>(Data)
163   Объявляет — FColor* ColorBufferData = nullptr;
164   Объявляет — uint32 ColorSize = Vertices.Num() * sizeof(FColor);
166   Объявляет — void* Data = RHICmdList.LockBuffer(ColorBuffer.VertexBufferRHI, 0, ColorSize, RLM_WriteOnly);
167   Записывает в ColorBufferData значение static_cast<FColor*>(Data)
170   Объявляет — uint32* IndexBufferData = nullptr;
171   Объявляет — uint32 IndexSize = Vertices.Num() * sizeof(uint32);
173   Объявляет — void* Data = RHICmdList.LockBuffer(IndexBuffer.IndexBufferRHI, 0, IndexSize, RLM_WriteOnly);
174   Записывает в IndexBufferData значение static_cast<uint32*>(Data)
178   Цикл — for (int32 i = 0; i < Vertices.Num(); i++)
180     Записывает в PositionBufferData[i] значение (FVector3f)Vertices[i].Position
181     Записывает в TangentBufferData[2 * i + 0] значение Vertices[i].TangentX
182     Записывает в TangentBufferData[2 * i + 1] значение Vertices[i].TangentZ
183     Записывает в ColorBufferData[i] значение Vertices[i].Color
184     Записывает в TexCoordBufferData[i] значение Vertices[i].TextureCoordinate[0]
185     Записывает в IndexBufferData[i] значение i
189   Вызывает RHICmdList.UnlockBuffer(PositionBuffer.VertexBufferRHI)
190   Вызывает RHICmdList.UnlockBuffer(TangentBuffer.VertexBufferRHI)
191   Вызывает RHICmdList.UnlockBuffer(TexCoordBuffer.VertexBufferRHI)
192   Вызывает RHICmdList.UnlockBuffer(ColorBuffer.VertexBufferRHI)
193   Вызывает RHICmdList.UnlockBuffer(IndexBuffer.IndexBufferRHI)
196   Вызывает Vertices.Empty()
```

<a id="sym-25133"></a>

## FPaperSpriteVertexBuffer::InitRHI

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteVertexBuffer.cpp, строка 200 · function

```
void FPaperSpriteVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

Передаёт управление CommitVertexData с аргументами RHICmdList. Сам вызов записан как отдельная инструкция.

AST · строки 200–204

```
203 Вызывает CommitVertexData(RHICmdList)
```

<a id="sym-25134"></a>

## FPaperSpriteVertexBuffer::ReleaseRHI

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteVertexBuffer.cpp, строка 206 · function

```
void FPaperSpriteVertexBuffer::ReleaseRHI()
```

AST · строки 206–218

```
208 Вызывает PositionBuffer.ReleaseRHI()
209 Вызывает TangentBuffer.ReleaseRHI()
210 Вызывает TexCoordBuffer.ReleaseRHI()
211 Вызывает ColorBuffer.ReleaseRHI()
212 Вызывает IndexBuffer.ReleaseRHI()
214 Вызывает TangentBufferSRV.SafeRelease()
215 Вызывает TexCoordBufferSRV.SafeRelease()
216 Вызывает ColorBufferSRV.SafeRelease()
217 Вызывает PositionBufferSRV.SafeRelease()
```

<a id="sym-25135"></a>

## FPaperSpriteVertexBuffer::InitResource

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteVertexBuffer.cpp, строка 220 · function

```
void FPaperSpriteVertexBuffer::InitResource(FRHICommandListBase & RHICmdList)
```

AST · строки 220–228

```
222 Вызывает FRenderResource::InitResource(RHICmdList)
223 Вызывает PositionBuffer.InitResource(RHICmdList)
224 Вызывает TangentBuffer.InitResource(RHICmdList)
225 Вызывает TexCoordBuffer.InitResource(RHICmdList)
226 Вызывает ColorBuffer.InitResource(RHICmdList)
227 Вызывает IndexBuffer.InitResource(RHICmdList)
```

<a id="sym-25136"></a>

## FPaperSpriteVertexBuffer::ReleaseResource

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteVertexBuffer.cpp, строка 230 · function

```
void FPaperSpriteVertexBuffer::ReleaseResource()
```

AST · строки 230–238

```
232 Вызывает FRenderResource::ReleaseResource()
233 Вызывает PositionBuffer.ReleaseResource()
234 Вызывает TangentBuffer.ReleaseResource()
235 Вызывает TexCoordBuffer.ReleaseResource()
236 Вызывает ColorBuffer.ReleaseResource()
237 Вызывает IndexBuffer.ReleaseResource()
```

<a id="sym-25137"></a>

## FPaperSpriteVertexFactory::FPaperSpriteVertexFactory

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteVertexBuffer.cpp, строка 243 · function

```
FPaperSpriteVertexFactory::FPaperSpriteVertexFactory(ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 243–246

```
244 Инициализирует — : FLocalVertexFactory(FeatureLevel, "FPaperSpriteVertexFactory")
245 Пустое тело функции.
```

<a id="sym-25138"></a>

## FPaperSpriteVertexFactory::Init

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteVertexBuffer.cpp, строка 248 · function

```
void FPaperSpriteVertexFactory::Init(FRHICommandListBase & RHICmdList,const FPaperSpriteVertexBuffer * InVertexBuffer)
```

AST · строки 248–271

```
250 Объявляет — FLocalVertexFactory::FDataType VertexData;
251 Записывает в VertexData.NumTexCoords значение 1
254 Записывает в VertexData.LightMapCoordinateIndex значение 0
255 Записывает в VertexData.TangentsSRV значение InVertexBuffer->TangentBufferSRV
256 Записывает в VertexData.TextureCoordinatesSRV значение InVertexBuffer->TexCoordBufferSRV
257 Записывает в VertexData.ColorComponentsSRV значение InVertexBuffer->ColorBufferSRV
258 Записывает в VertexData.PositionComponentSRV значение InVertexBuffer->PositionBufferSRV
261 Записывает в VertexData.PositionComponent значение FVertexStreamComponent(&InVertexBuffer->PositionBuffer, 0, sizeof(FVector3f), VET_Float3, EVertexStreamUsage::Default)
262 Записывает в VertexData.TangentBasisComponents[0] значение FVertexStreamComponent(&InVertexBuffer->TangentBuffer, 0, 2 * sizeof(FPackedNormal), VET_PackedNormal, EVertexStreamUsage::ManualFetch)
263 Записывает в VertexData.TangentBasisComponents[1] значение FVertexStreamComponent(&InVertexBuffer->TangentBuffer, sizeof(FPackedNormal), 2 * sizeof(FPackedNormal), VET_PackedNormal, EVertexStreamUsage::ManualFetch)
264 Записывает в VertexData.ColorComponent значение FVertexStreamComponent(&InVertexBuffer->ColorBuffer, 0, sizeof(FColor), VET_Color, EVertexStreamUsage::ManualFetch)
265 Вызывает VertexData.TextureCoordinates.Add(FVertexStreamComponent(&InVertexBuffer->TexCoordBuffer, 0, sizeof(FVector2f), VET_Float2, EVertexStreamUsage::ManualFetch))
267 Вызывает SetData(RHICmdList, VertexData)
268 Записывает в VertexBuffer значение InVertexBuffer
270 Вызывает InitResource(RHICmdList)
```

<a id="sym-25139"></a>

## FPaperSpriteVertexBuffer::FPaperSpriteVertexBuffer

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteVertexBuffer.h, строка 39 · function

```
FPaperSpriteVertexBuffer::FPaperSpriteVertexBuffer()
```

AST · строки 39–42

```
40 Инициализирует — : bDynamicUsage(true) , NumAllocatedVertices(0)
42 Пустое тело функции.
```

<a id="sym-25140"></a>

## FPaperSpriteVertexBuffer::SetDynamicUsage

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteVertexBuffer.h, строка 45 · prototype

```
void FPaperSpriteVertexBuffer::SetDynamicUsage(bool bInDynamicUsage)
```

[Разбор связанной реализации](symbols-0026.md#sym-25129)

Комментарий исходника

```
Marks this buffer as dynamic, so it gets initialized as so.
```

<a id="sym-25141"></a>

## FPaperSpriteVertexBuffer::CreateBuffers

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteVertexBuffer.h, строка 48 · prototype

```
void FPaperSpriteVertexBuffer::CreateBuffers(FRHICommandListBase & RHICmdList,int32 NumVertices)
```

[Разбор связанной реализации](symbols-0026.md#sym-25130)

Комментарий исходника

```
Initializes the buffers with the given number of vertices to accommodate.
```

<a id="sym-25142"></a>

## FPaperSpriteVertexBuffer::ReleaseBuffers

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteVertexBuffer.h, строка 51 · prototype

```
void FPaperSpriteVertexBuffer::ReleaseBuffers()
```

[Разбор связанной реализации](symbols-0026.md#sym-25131)

Комментарий исходника

```
Clear all the buffers currently being used.
```

<a id="sym-25143"></a>

## FPaperSpriteVertexBuffer::CommitVertexData

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteVertexBuffer.h, строка 54 · prototype

```
void FPaperSpriteVertexBuffer::CommitVertexData(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0026.md#sym-25132)

Комментарий исходника

```
Moves all the PaperVertex data onto the RHI buffers.
```

<a id="sym-25144"></a>

## FPaperSpriteVertexBuffer::InitRHI

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteVertexBuffer.h, строка 57 · prototype

```
void FPaperSpriteVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0026.md#sym-25133)

Комментарий исходника

```
FRenderResource interface
```

<a id="sym-25145"></a>

## FPaperSpriteVertexBuffer::ReleaseRHI

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteVertexBuffer.h, строка 58 · prototype

```
void FPaperSpriteVertexBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0026.md#sym-25134)

<a id="sym-25146"></a>

## FPaperSpriteVertexBuffer::InitResource

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteVertexBuffer.h, строка 59 · prototype

```
void FPaperSpriteVertexBuffer::InitResource(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0026.md#sym-25135)

<a id="sym-25147"></a>

## FPaperSpriteVertexBuffer::ReleaseResource

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteVertexBuffer.h, строка 60 · prototype

```
void FPaperSpriteVertexBuffer::ReleaseResource()
```

[Разбор связанной реализации](symbols-0026.md#sym-25136)

<a id="sym-25148"></a>

## FPaperSpriteVertexBuffer::CommitRequiresBufferRecreation

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteVertexBuffer.h, строка 64 · function

```
bool FPaperSpriteVertexBuffer::CommitRequiresBufferRecreation() const
```

AST · строки 64–64

```
64 Возвращает NumAllocatedVertices != Vertices.Num()
```

<a id="sym-25149"></a>

## FPaperSpriteVertexBuffer::IsInitialized

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteVertexBuffer.h, строка 67 · function

```
bool FPaperSpriteVertexBuffer::IsInitialized() const
```

Результат определяет оператор > для левого операнда NumAllocatedVertices и правого операнда 0.

AST · строки 67–67

```
67 Возвращает NumAllocatedVertices > 0
```

<a id="sym-25150"></a>

## FPaperSpriteVertexBuffer::GetIndexPtr

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteVertexBuffer.h, строка 70 · function

```
const FIndexBuffer * FPaperSpriteVertexBuffer::GetIndexPtr() const
```

Применяет унарный оператор & к IndexBuffer и возвращает результат.

AST · строки 70–70

```
70 Возвращает &IndexBuffer
```

<a id="sym-25151"></a>

## FPaperSpriteVertexFactory::FPaperSpriteVertexFactory

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteVertexBuffer.h, строка 87 · prototype

```
FPaperSpriteVertexFactory::FPaperSpriteVertexFactory(ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-0026.md#sym-25137)

<a id="sym-25152"></a>

## FPaperSpriteVertexFactory::Init

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperSpriteVertexBuffer.h, строка 90 · prototype

```
void FPaperSpriteVertexFactory::Init(FRHICommandListBase & RHICmdList,const FPaperSpriteVertexBuffer * VertexBuffer)
```

[Разбор связанной реализации](symbols-0026.md#sym-25138)

Комментарий исходника

```
Initializes this factory with a given vertex buffer.
```

<a id="sym-25153"></a>

## FPaperTileLayerToBodySetupBuilder::FPaperTileLayerToBodySetupBuilder

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileLayer.cpp, строка 16 · function

```
FPaperTileLayerToBodySetupBuilder::FPaperTileLayerToBodySetupBuilder(UPaperTileMap * InTileMap,UBodySetup * InBodySetup,float InZOffset,float InThickness)
```

AST · строки 16–24

```
17 Инициализирует — : FSpriteGeometryCollisionBuilderBase(InBodySetup)
19 Записывает в UnrealUnitsPerPixel значение InTileMap->GetUnrealUnitsPerPixel()
20 Записывает в CollisionThickness значение InThickness
21 Записывает в CollisionDomain значение InTileMap->GetSpriteCollisionDomain()
22 Записывает в CurrentCellOffset значение FVector2D::ZeroVector
23 Записывает в ZOffsetAmount значение InZOffset
```

<a id="sym-25154"></a>

## FPaperTileLayerToBodySetupBuilder::SetCellOffset

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileLayer.cpp, строка 26 · function

```
void FPaperTileLayerToBodySetupBuilder::SetCellOffset(const FVector2D & NewOffset,const FTransform & NewTransform)
```

AST · строки 26–30

```
28 Записывает в CurrentCellOffset значение NewOffset
29 Записывает в MyTransform значение NewTransform
```

<a id="sym-25155"></a>

## FPaperTileLayerToBodySetupBuilder::ConvertTextureSpaceToPivotSpace

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileLayer.cpp, строка 34 · function

```
FVector2D FPaperTileLayerToBodySetupBuilder::ConvertTextureSpaceToPivotSpace(const FVector2D & Input) const
```

AST · строки 34–43

```
36 Объявляет — const FVector LocalPos3D = (Input.X * PaperAxisX) - (Input.Y * PaperAxisY);
37 Объявляет — const FVector RotatedLocalPos3D = MyTransform.TransformPosition(LocalPos3D);
39 Объявляет — const float OutputX = CurrentCellOffset.X + FVector::DotProduct(RotatedLocalPos3D, PaperAxisX);
40 Объявляет — const float OutputY = CurrentCellOffset.Y + FVector::DotProduct(RotatedLocalPos3D, PaperAxisY);
42 Возвращает FVector2D(OutputX, OutputY)
```

<a id="sym-25156"></a>

## FPaperTileLayerToBodySetupBuilder::ConvertTextureSpaceToPivotSpaceNoTranslation

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileLayer.cpp, строка 45 · function

```
FVector2D FPaperTileLayerToBodySetupBuilder::ConvertTextureSpaceToPivotSpaceNoTranslation(const FVector2D & Input) const
```

AST · строки 45–54

```
47 Объявляет — const FVector LocalPos3D = (Input.X * PaperAxisX) + (Input.Y * PaperAxisY);
48 Объявляет — const FVector RotatedLocalPos3D = MyTransform.TransformVector(LocalPos3D);
50 Объявляет — const float OutputX = FVector::DotProduct(RotatedLocalPos3D, PaperAxisX);
51 Объявляет — const float OutputY = FVector::DotProduct(RotatedLocalPos3D, PaperAxisY);
53 Возвращает FVector2D(OutputX, OutputY)
```

<a id="sym-25157"></a>

## UPaperTileLayer::UPaperTileLayer

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileLayer.cpp, строка 66 · function

```
UPaperTileLayer::UPaperTileLayer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 66–83

```
67 Инициализирует — : Super(ObjectInitializer) , LayerWidth(4) , LayerHeight(4) #if WITH_EDITORONLY_DATA , bHiddenInEditor(false) #endif , bHiddenInGame(false) , bLayerCollides(true) , bOverrideCollisionThickness(false) , bOverrideCollisionOffset(false) , CollisionThicknessOverride(50.0f) , CollisionOffsetOverride(0.0f) , LayerColor(FLinearColor::White)
82 Вызывает DestructiveAllocateMap(LayerWidth, LayerHeight)
```

<a id="sym-25158"></a>

## UPaperTileLayer::DestructiveAllocateMap

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileLayer.cpp, строка 85 · function

```
void UPaperTileLayer::DestructiveAllocateMap(int32 NewWidth,int32 NewHeight)
```

AST · строки 85–97

```
87 Вызывает check((NewWidth > 0) && (NewHeight > 0))
88 Записывает в LayerWidth значение NewWidth
89 Записывает в LayerHeight значение NewHeight
91 Объявляет — const int32 NumCells = NewWidth * NewHeight;
92 Вызывает AllocatedCells.Empty(NumCells)
93 Вызывает AllocatedCells.AddDefaulted(NumCells)
95 Записывает в AllocatedWidth значение NewWidth
96 Записывает в AllocatedHeight значение NewHeight
```

<a id="sym-25159"></a>

## UPaperTileLayer::ResizeMap

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileLayer.cpp, строка 99 · function

```
void UPaperTileLayer::ResizeMap(int32 NewWidth,int32 NewHeight)
```

AST · строки 99–107

```
101 Если ((LayerWidth != NewWidth) || (LayerHeight != NewHeight))
103   Записывает в LayerWidth значение NewWidth
104   Записывает в LayerHeight значение NewHeight
105   Вызывает ReallocateAndCopyMap()
```

<a id="sym-25160"></a>

## UPaperTileLayer::ReallocateAndCopyMap

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileLayer.cpp, строка 109 · function

```
void UPaperTileLayer::ReallocateAndCopyMap()
```

AST · строки 109–130

```
111 Объявляет — const int32 SavedWidth = AllocatedWidth;
112 Объявляет — const int32 SavedHeight = AllocatedHeight;
113 Объявляет — TArray<FPaperTileInfo> SavedDesignedMap(AllocatedCells);
115 Вызывает DestructiveAllocateMap(LayerWidth, LayerHeight)
117 Объявляет — const int32 CopyWidth = FMath::Min<int32>(LayerWidth, SavedWidth);
118 Объявляет — const int32 CopyHeight = FMath::Min<int32>(LayerHeight, SavedHeight);
120 Цикл — for (int32 Y = 0; Y < CopyHeight; ++Y)
122   Цикл — for (int32 X = 0; X < CopyWidth; ++X)
124     Объявляет — const int32 SrcIndex = Y*SavedWidth + X;
125     Объявляет — const int32 DstIndex = Y*LayerWidth + X;
127     Записывает в AllocatedCells[DstIndex] значение SavedDesignedMap[SrcIndex]
```

<a id="sym-25161"></a>

## UPaperTileLayer::PostEditChangeProperty

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileLayer.cpp, строка 134 · function

```
void UPaperTileLayer::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 134–155

```
136 Объявляет — FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
138 Если ((PropertyName == GET_MEMBER_NAME_CHECKED(UPaperTileLayer, LayerWidth)) || (PropertyName == GET_MEMBER_NAME_CHECKED(UPaperTileLayer, LayerHeight)))
141   Записывает в LayerWidth значение FMath::Max<int32>(1, LayerWidth)
142   Записывает в LayerHeight значение FMath::Max<int32>(1, LayerHeight)
145   Вызывает ReallocateAndCopyMap()
148 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
151 Если (UPaperTileMap* TileMap = Cast<UPaperTileMap>(GetOuter()))
153   Вызывает TileMap->PostEditChange()
```

<a id="sym-25162"></a>

## UPaperTileLayer::GetTileMap

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileLayer.cpp, строка 158 · function

```
UPaperTileMap * UPaperTileLayer::GetTileMap() const
```

AST · строки 158–161

```
160 Возвращает CastChecked<UPaperTileMap>(GetOuter())
```

<a id="sym-25163"></a>

## UPaperTileLayer::GetLayerIndex

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileLayer.cpp, строка 163 · function

```
int32 UPaperTileLayer::GetLayerIndex() const
```

AST · строки 163–166

```
165 Возвращает GetTileMap()->TileLayers.Find(const_cast<UPaperTileLayer*>(this))
```

<a id="sym-25164"></a>

## UPaperTileLayer::InBounds

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileLayer.cpp, строка 168 · function

```
bool UPaperTileLayer::InBounds(int32 X,int32 Y) const
```

AST · строки 168–171

```
170 Возвращает (X >= 0) && (X < LayerWidth) && (Y >= 0) && (Y < LayerHeight)
```

<a id="sym-25165"></a>

## UPaperTileLayer::GetCell

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileLayer.cpp, строка 173 · function

```
FPaperTileInfo UPaperTileLayer::GetCell(int32 X,int32 Y) const
```

AST · строки 173–176

```
175 Возвращает InBounds(X, Y) ? AllocatedCells[X + (Y*LayerWidth)] : FPaperTileInfo()
```

<a id="sym-25166"></a>

## UPaperTileLayer::SetCell

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileLayer.cpp, строка 178 · function

```
void UPaperTileLayer::SetCell(int32 X,int32 Y,const FPaperTileInfo & NewValue)
```

AST · строки 178–184

```
180 Если (InBounds(X, Y))
182   Записывает в AllocatedCells[X + (Y*LayerWidth)] значение NewValue
```

<a id="sym-25167"></a>

## UPaperTileLayer::AugmentBodySetup

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileLayer.cpp, строка 186 · function

```
void UPaperTileLayer::AugmentBodySetup(UBodySetup * ShapeBodySetup,float RenderSeparation)
```

AST · строки 186–254

```
188 Если (!bLayerCollides)
190   Завершает вызов без значения
193 Объявляет — UPaperTileMap* TileMap = GetTileMap();
194 Объявляет — const float TileWidth = TileMap->TileWidth;
195 Объявляет — const float TileHeight = TileMap->TileHeight;
197 Объявляет — const float EffectiveCollisionOffset = bOverrideCollisionOffset ? CollisionOffsetOverride : RenderSeparation;
198 Объявляет — const float EffectiveCollisionThickness = bOverrideCollisionThickness ? CollisionThicknessOverride : TileMap->GetCollisionThickness();
201 Объявляет — FPaperTileLayerToBodySetupBuilder CollisionBuilder(TileMap, ShapeBodySetup, EffectiveCollisionOffset, EffectiveCollisionThickness);
203 Цикл — for (int32 CellY = 0; CellY < LayerHeight; ++CellY)
205   Цикл — for (int32 CellX = 0; CellX < LayerWidth; ++CellX)
207     Объявляет — const FPaperTileInfo CellInfo = GetCell(CellX, CellY);
209     Если (CellInfo.IsValid())
211       Если (const FPaperTileMetadata* CellMetadata = CellInfo.TileSet->GetTileMetadata(CellInfo.GetTileIndex()))
213         Объявляет — const int32 Flags = CellInfo.GetFlagsAsIndex();
215         Объявляет — const FTransform& LocalTransform = GetTileTransform(Flags);
219         Объявляет — FVector ProjectionOffset;
220         Выбор ветви — switch (TileMap->ProjectionMode)
222           Ветка ETileMapProjectionMode::Orthogonal
223           Ветка default
224             Записывает в ProjectionOffset.X значение TileWidth * CellX
225             Записывает в ProjectionOffset.Y значение TileHeight * -CellY
226             Выходит из ближайшего цикла или switch — break;
228           Ветка ETileMapProjectionMode::IsometricDiamond
229             Записывает в ProjectionOffset.X значение (CellX * TileWidth * 0.5f) + -(CellY * TileWidth * 0.5f)
230             Записывает в ProjectionOffset.Y значение -(CellX * TileHeight * 0.5f) - (CellY * TileHeight * 0.5f)
231             Выходит из ближайшего цикла или switch — break;
233           Ветка ETileMapProjectionMode::IsometricStaggered
234           Ветка ETileMapProjectionMode::HexagonalStaggered
235             Записывает в ProjectionOffset.X значение (CellX * TileWidth) + CellY % 2 * (TileWidth * 0.5f)
236             Записывает в ProjectionOffset.Y значение -CellY * (TileHeight * 0.5f)
237             Выходит из ближайшего цикла или switch — break;
241         Объявляет — const FIntPoint TileSetSize = CellInfo.TileSet->GetTileSize();
242         Обновляет ProjectionOffset.X операцией += с (TileSetSize.X - TileWidth) * 0.5f
243         Обновляет ProjectionOffset.Y операцией += с (TileSetSize.Y - TileHeight) * 0.5f
245         Объявляет — const FVector2D CellOffset(ProjectionOffset.X, ProjectionOffset.Y);
247         Вызывает CollisionBuilder.SetCellOffset(CellOffset, LocalTransform)
249         Вызывает CollisionBuilder.ProcessGeometry(CellMetadata->CollisionData)
```

<a id="sym-25168"></a>

## UPaperTileLayer::GetLayerColor

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileLayer.cpp, строка 256 · function

```
FLinearColor UPaperTileLayer::GetLayerColor() const
```

AST · строки 256–259

```
258 Возвращает LayerColor
```

<a id="sym-25169"></a>

## UPaperTileLayer::SetLayerColor

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileLayer.cpp, строка 261 · function

```
void UPaperTileLayer::SetLayerColor(FLinearColor NewColor)
```

Выполняет присваивание LayerColor из NewColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 261–264

```
263 Записывает в LayerColor значение NewColor
```

<a id="sym-25170"></a>

## UPaperTileLayer::ConvertToTileSetPerCell

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileLayer.cpp, строка 266 · function

```
void UPaperTileLayer::ConvertToTileSetPerCell()
```

AST · строки 266–277

```
268 Вызывает AllocatedCells.Empty(AllocatedGrid_DEPRECATED.Num())
270 Объявляет — const int32 NumCells = AllocatedWidth * AllocatedHeight;
271 Цикл — for (int32 Index = 0; Index < NumCells; ++Index)
273   Объявляет — FPaperTileInfo* Info = new (AllocatedCells) FPaperTileInfo();
274   Записывает в Info->TileSet значение TileSet_DEPRECATED
275   Записывает в Info->PackedTileIndex значение AllocatedGrid_DEPRECATED[Index]
```

<a id="sym-25171"></a>

## UPaperTileLayer::UsesTileSet

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileLayer.cpp, строка 279 · function

```
bool UPaperTileLayer::UsesTileSet(UPaperTileSet * TileSet) const
```

AST · строки 279–293

```
281 Перебор — for (const FPaperTileInfo& TileInfo : AllocatedCells)
283   Если (TileInfo.TileSet == TileSet)
285     Если (TileInfo.IsValid())
287       Возвращает true
292 Возвращает false
```

<a id="sym-25172"></a>

## UPaperTileLayer::GetTileTransform

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileLayer.cpp, строка 295 · function

```
FTransform UPaperTileLayer::GetTileTransform(int32 FlagIndex)
```

AST · строки 295–330

```
300 Объявляет — const static FTransform TilePermutationTransforms[8] = { // 000 - normal FTransform::Identity, // 001 - diagonal FTransform(FRotator(90.0f, 0.0f, 0.0f), FVector::ZeroVector, -PaperAxisX.GetAbs() + PaperAxisY.GetAbs() + PaperAxisZ.GetAbs()), // 010 - flip Y FTransform(FRotator(-180.0f, 0.0f, 0.0f), FVector::ZeroVector, -PaperAxisX.GetAbs() + PaperAxisY.GetAbs() + PaperAxisZ.GetAbs()), // 011 - diagonal then flip Y (rotate 270 clockwise) FTransform(FRotator(90.0f, 0.0f, 0.0f)), // 100 - flip X FTransform(FRotator::ZeroRotator, FVector::ZeroVector, -PaperAxisX.GetAbs() + PaperAxisY.GetAbs() + PaperAxisZ.GetAbs()), // 101 - diagonal then flip X (clockwise 90) FTransform(FRotator(-90.0f, 0.0f, 0.0f)), // 110 - flip X and flip Y (rotate 180 either way) FTransform(FRotator(-180.0f, 0.0f, 0.0f)), // 111 - diagonal then flip X and Y FTransform(FRotator(-90.0f, 0.0f, 0.0f), FVector::ZeroVector, -PaperAxisX.GetAbs() + PaperAxisY.GetAbs() + PaperAxisZ.GetAbs()), };
328 Вызывает checkSlow((FlagIndex >= 0) && (FlagIndex < 8))
329 Возвращает TilePermutationTransforms[FlagIndex]
```

<a id="sym-25173"></a>

## UPaperTileLayer::GetNumOccupiedCells

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileLayer.cpp, строка 332 · function

```
int32 UPaperTileLayer::GetNumOccupiedCells() const
```

AST · строки 332–345

```
334 Объявляет — int32 NumOccupiedCells = 0;
336 Перебор — for (const FPaperTileInfo& TileInfo : AllocatedCells)
338   Если (TileInfo.IsValid())
340     Операция — ++NumOccupiedCells
344 Возвращает NumOccupiedCells
```

<a id="sym-25174"></a>

## UPaperTileMap::UPaperTileMap

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 28 · function

```
UPaperTileMap::UPaperTileMap(const FObjectInitializer & ObjectInitializer)
```

AST · строки 28–58

```
29 Инициализирует — : Super(ObjectInitializer)
31 Записывает в MapWidth значение 4
32 Записывает в MapHeight значение 4
33 Записывает в TileWidth значение 32
34 Записывает в TileHeight значение 32
35 Записывает в PixelsPerUnrealUnit значение 1.0f
36 Записывает в SeparationPerTileX значение 0.0f
37 Записывает в SeparationPerTileY значение 0.0f
38 Записывает в SeparationPerLayer значение 4.0f
39 Записывает в CollisionThickness значение 50.0f
40 Записывает в SpriteCollisionDomain значение ESpriteCollisionMode::Use3DPhysics
42 Ветка препроцессора — #if WITH_EDITORONLY_DATA
43   Записывает в SelectedLayerIndex значение INDEX_NONE
44   Записывает в BackgroundColor значение FColor(55, 55, 55)
45   Записывает в TileGridColor значение FLinearColor::Gray
46   Записывает в MultiTileGridColor значение FLinearColor::Red
47   Записывает в MultiTileGridWidth значение 0
48   Записывает в MultiTileGridHeight значение 0
49   Записывает в MultiTileGridOffsetX значение 0
50   Записывает в MultiTileGridOffsetY значение 0
51   Записывает в LayerGridColor значение FLinearColor::White
54 Записывает в LayerNameIndex значение 0
56 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> DefaultMaterial(TEXT("/Paper2D/MaskedUnlitSpriteMaterial"));
57 Записывает в Material значение DefaultMaterial.Object
```

<a id="sym-25175"></a>

## UPaperTileMap::PostInitProperties

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 60 · function

```
void UPaperTileMap::PostInitProperties()
```

AST · строки 60–69

```
62 Ветка препроцессора — #if WITH_EDITORONLY_DATA
63   Если (!HasAnyFlags(RF_ClassDefaultObject) && !(GetOuter() && GetOuter()->HasAnyFlags(RF_ClassDefaultObject|RF_ArchetypeObject)))
65     Записывает в AssetImportData значение NewObject<UAssetImportData>(this, TEXT("AssetImportData"))
68 Вызывает Super::PostInitProperties()
```

<a id="sym-25176"></a>

## UPaperTileMap::PreEditChange

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 72 · function

```
void UPaperTileMap::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 72–81

```
74 Если ((PropertyAboutToChange != nullptr) && (PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(UPaperTileMap, HexSideLength)))
77   Обновляет TileHeight операцией -= с HexSideLength
80 Вызывает Super::PreEditChange(PropertyAboutToChange)
```

<a id="sym-25177"></a>

## UPaperTileMap::Serialize

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 84 · function

```
void UPaperTileMap::Serialize(FArchive & Ar)
```

AST · строки 84–103

```
86 Вызывает Super::Serialize(Ar)
88 Вызывает Ar.UsingCustomVersion(FPaperCustomVersion::GUID)
90 Ветка препроцессора — #if WITH_EDITORONLY_DATA
91   Если (Ar.IsLoading() && (Ar.UEVer() < VER_UE4_ASSET_IMPORT_DATA_AS_JSON) && (AssetImportData == nullptr))
94     Записывает в AssetImportData значение NewObject<UAssetImportData>(this, TEXT("AssetImportData"))
98 Если (SpriteCollisionDomain == ESpriteCollisionMode::Use2DPhysics)
100   Вызывает UE_LOGF(LogPaper2D, Warning, "PaperTileMap '%ls' was using 2D physics which has been removed, it has been switched to 3D physics.", *GetPathName())
101   Записывает в SpriteCollisionDomain значение ESpriteCollisionMode::Use3DPhysics
```

<a id="sym-25178"></a>

## UPaperTileMap::PostLoad

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 105 · function

```
void UPaperTileMap::PostLoad()
```

AST · строки 105–128

```
107 Вызывает Super::PostLoad()
109 Объявляет — const int32 PaperVer = GetLinkerCustomVersion(FPaperCustomVersion::GUID);
112 Перебор — for (UPaperTileLayer* TileLayer : TileLayers)
114   Вызывает TileLayer->ConditionalPostLoad()
116   Вызывает TileLayer->ResizeMap(MapWidth, MapHeight)
118   Если (PaperVer < FPaperCustomVersion::FixVertexColorSpace)
120     Объявляет — const FColor SRGBColor = TileLayer->GetLayerColor().ToFColor(/*bSRGB=*/ true);
121     Вызывает TileLayer->SetLayerColor(SRGBColor.ReinterpretAsLinear())
125 Ветка препроцессора — #if WITH_EDITOR
126   Вызывает ValidateSelectedLayerIndex()
```

<a id="sym-25179"></a>

## FTileMapReregisterContext::FTileMapReregisterContext

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 137 · function

```
FTileMapReregisterContext::FTileMapReregisterContext(UPaperTileMap * TargetAsset)
```

AST · строки 137–150

```
140 Цикл — for (TObjectIterator<UPaperTileMapComponent> TileMapIt; TileMapIt; ++TileMapIt)
142   Если (UPaperTileMapComponent* TestComponent = *TileMapIt)
144     Если (TestComponent->TileMap == TargetAsset)
146       Вызывает AddComponentToRefresh(TestComponent)
```

<a id="sym-25180"></a>

## FTileMapReregisterContext::AddComponentToRefresh

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 153 · function

```
void FTileMapReregisterContext::AddComponentToRefresh(UActorComponent * Component)
```

AST · строки 153–162

```
155 Если (ComponentContexts.Num() == 0)
158   Вызывает FlushRenderingCommands()
161 Вызывает ComponentContexts.Add(new FComponentReregisterContext(Component))
```

<a id="sym-25181"></a>

## UPaperTileMap::PostEditChangeProperty

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 169 · function

```
void UPaperTileMap::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 169–224

```
171 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
174 Объявляет — FTileMapReregisterContext ReregisterTileMapComponents(this);
176 Вызывает ValidateSelectedLayerIndex()
178 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPaperTileMap, HexSideLength))
180   Записывает в HexSideLength значение FMath::Max<int32>(HexSideLength, 0)
183   Обновляет TileHeight операцией += с HexSideLength
186 Записывает в TileWidth значение FMath::Max(TileWidth, 1)
187 Записывает в TileHeight значение FMath::Max(TileHeight, 1)
188 Записывает в MapWidth значение FMath::Max(MapWidth, 1)
189 Записывает в MapHeight значение FMath::Max(MapHeight, 1)
191 Если (PixelsPerUnrealUnit <= 0.0f)
193   Записывает в PixelsPerUnrealUnit значение 1.0f
196 Если ((PropertyName == GET_MEMBER_NAME_CHECKED(UPaperTileMap, MapWidth)) || (PropertyName == GET_MEMBER_NAME_CHECKED(UPaperTileMap, MapHeight)))
198   Вызывает ResizeMap(MapWidth, MapHeight, /*bForceResize=*/ true)
200 Иначе
203   Перебор — for (UPaperTileLayer* TileLayer : TileLayers)
205     Если (TileLayer == nullptr)
207       Переходит к следующей итерации — continue;
210     Если ((TileLayer->GetLayerWidth() != MapWidth) || (TileLayer->GetLayerHeight() != MapHeight))
212       Вызывает TileLayer->Modify()
213       Вызывает TileLayer->ResizeMap(MapWidth, MapHeight)
218 Если (!IsTemplate())
220   Вызывает UpdateBodySetup()
223 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-25182"></a>

## UPaperTileMap::CanEditChange

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 226 · function

```
bool UPaperTileMap::CanEditChange(const FProperty * InProperty) const
```

AST · строки 226–240

```
228 Объявляет — bool bIsEditable = Super::CanEditChange(InProperty);
229 Если (bIsEditable && InProperty)
231   Объявляет — const FName PropertyName = InProperty->GetFName();
233   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPaperTileMap, HexSideLength))
235     Записывает в bIsEditable значение ProjectionMode == ETileMapProjectionMode::HexagonalStaggered
239 Возвращает bIsEditable
```

<a id="sym-25183"></a>

## UPaperTileMap::ValidateSelectedLayerIndex

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 242 · function

```
void UPaperTileMap::ValidateSelectedLayerIndex()
```

AST · строки 242–261

```
244 Если (!TileLayers.IsValidIndex(SelectedLayerIndex))
247   Записывает в SelectedLayerIndex значение INDEX_NONE
248   Цикл — for (int32 LayerIndex = 0; (LayerIndex < TileLayers.Num()) && (SelectedLayerIndex == INDEX_NONE); ++LayerIndex)
250     Если (TileLayers[LayerIndex] && TileLayers[LayerIndex]->ShouldRenderInEditor())
252       Записывает в SelectedLayerIndex значение LayerIndex
256   Если ((SelectedLayerIndex == INDEX_NONE) && (TileLayers.Num() > 0))
258     Записывает в SelectedLayerIndex значение 0
```

<a id="sym-25184"></a>

## UPaperTileMap::GetAssetRegistryTags

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 266 · function

```
void UPaperTileMap::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 266–274

```
268 Если (AssetImportData)
270   Вызывает Context.AddTag( FAssetRegistryTag(SourceFileTagName(), AssetImportData->GetSourceData().ToJson(), FAssetRegistryTag::TT_Hidden) )
273 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-25185"></a>

## UPaperTileMap::UpdateBodySetup

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 277 · function

```
void UPaperTileMap::UpdateBodySetup()
```

AST · строки 277–301

```
280 Выбор ветви — switch (SpriteCollisionDomain)
282   Ветка ESpriteCollisionMode::Use3DPhysics
283     Записывает в BodySetup значение NewObject<UBodySetup>(this)
284     Выходит из ближайшего цикла или switch — break;
285   Ветка ESpriteCollisionMode::None
286     Записывает в BodySetup значение nullptr
287     Завершает вызов без значения
290 Записывает в BodySetup->CollisionTraceFlag значение CTF_UseSimpleAsComplex
292 Цикл — for (int32 LayerIndex = 0; LayerIndex < TileLayers.Num(); ++LayerIndex)
294   Объявляет — const float ZSeparation = LayerIndex * SeparationPerLayer;
295   Вызывает TileLayers[LayerIndex]->AugmentBodySetup(BodySetup, ZSeparation)
299 Вызывает BodySetup->InvalidatePhysicsData()
300 Вызывает BodySetup->CreatePhysicsMeshes()
```

<a id="sym-25186"></a>

## UPaperTileMap::GetTileToLocalParameters

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 303 · function

```
void UPaperTileMap::GetTileToLocalParameters(FVector & OutCornerPosition,FVector & OutStepX,FVector & OutStepY,FVector & OutOffsetYFactor) const
```

AST · строки 303–332

```
305 Объявляет — const float UnrealUnitsPerPixel = GetUnrealUnitsPerPixel();
306 Объявляет — const float TileWidthInUU = TileWidth * UnrealUnitsPerPixel;
307 Объявляет — const float TileHeightInUU = TileHeight * UnrealUnitsPerPixel;
309 Выбор ветви — switch (ProjectionMode)
311   Ветка ETileMapProjectionMode::Orthogonal
312   Ветка default
313     Записывает в OutCornerPosition значение -(TileWidthInUU * PaperAxisX * 0.5f) + (TileHeightInUU * PaperAxisY * 0.5f)
314     Записывает в OutOffsetYFactor значение FVector::ZeroVector
315     Записывает в OutStepX значение PaperAxisX * TileWidthInUU
316     Записывает в OutStepY значение -PaperAxisY * TileHeightInUU
317     Выходит из ближайшего цикла или switch — break;
318   Ветка ETileMapProjectionMode::IsometricDiamond
319     Записывает в OutCornerPosition значение (TileHeightInUU * PaperAxisY * 0.5f)
320     Записывает в OutOffsetYFactor значение FVector::ZeroVector
321     Записывает в OutStepX значение (TileWidthInUU * PaperAxisX * 0.5f) - (TileHeightInUU * PaperAxisY * 0.5f)
322     Записывает в OutStepY значение (TileWidthInUU * PaperAxisX * -0.5f) - (TileHeightInUU * PaperAxisY * 0.5f)
323     Выходит из ближайшего цикла или switch — break;
324   Ветка ETileMapProjectionMode::HexagonalStaggered
325   Ветка ETileMapProjectionMode::IsometricStaggered
326     Записывает в OutCornerPosition значение -(TileWidthInUU * PaperAxisX * 0.5f) + (TileHeightInUU * PaperAxisY * 0.5f)
327     Записывает в OutOffsetYFactor значение 0.5f * TileWidthInUU * PaperAxisX
328     Записывает в OutStepX значение PaperAxisX * TileWidthInUU
329     Записывает в OutStepY значение 0.5f * -PaperAxisY * TileHeightInUU
330     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-25187"></a>

## UPaperTileMap::GetLocalToTileParameters

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 334 · function

```
void UPaperTileMap::GetLocalToTileParameters(FVector & OutCornerPosition,FVector & OutStepX,FVector & OutStepY,FVector & OutOffsetYFactor) const
```

AST · строки 334–363

```
336 Объявляет — const float UnrealUnitsPerPixel = GetUnrealUnitsPerPixel();
337 Объявляет — const float TileWidthInUU = TileWidth * UnrealUnitsPerPixel;
338 Объявляет — const float TileHeightInUU = TileHeight * UnrealUnitsPerPixel;
340 Выбор ветви — switch (ProjectionMode)
342   Ветка ETileMapProjectionMode::Orthogonal
343   Ветка default
344     Записывает в OutCornerPosition значение -(TileWidthInUU * PaperAxisX * 0.5f) + (TileHeightInUU * PaperAxisY * 0.5f)
345     Записывает в OutOffsetYFactor значение FVector::ZeroVector
346     Записывает в OutStepX значение PaperAxisX / TileWidthInUU
347     Записывает в OutStepY значение -PaperAxisY / TileHeightInUU
348     Выходит из ближайшего цикла или switch — break;
349   Ветка ETileMapProjectionMode::IsometricDiamond
350     Записывает в OutCornerPosition значение (TileHeightInUU * PaperAxisY * 0.5f)
351     Записывает в OutOffsetYFactor значение FVector::ZeroVector
352     Записывает в OutStepX значение (PaperAxisX / TileWidthInUU) - (PaperAxisY / TileHeightInUU)
353     Записывает в OutStepY значение (-PaperAxisX / TileWidthInUU) - (PaperAxisY / TileHeightInUU)
354     Выходит из ближайшего цикла или switch — break;
355   Ветка ETileMapProjectionMode::HexagonalStaggered
356   Ветка ETileMapProjectionMode::IsometricStaggered
357     Записывает в OutCornerPosition значение -(TileWidthInUU * PaperAxisX * 0.5f) + (TileHeightInUU * PaperAxisY * 0.5f)
358     Записывает в OutOffsetYFactor значение 0.5f * TileWidthInUU * PaperAxisX
359     Записывает в OutStepX значение PaperAxisX / TileWidthInUU
360     Записывает в OutStepY значение -PaperAxisY / TileHeightInUU
361     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-25188"></a>

## UPaperTileMap::GetTileCoordinatesFromLocalSpacePosition

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 365 · function

```
void UPaperTileMap::GetTileCoordinatesFromLocalSpacePosition(const FVector & Position,int32 & OutTileX,int32 & OutTileY) const
```

AST · строки 365–412

```
367 Объявляет — FVector CornerPosition;
368 Объявляет — FVector OffsetYFactor;
369 Объявляет — FVector ParameterAxisX;
370 Объявляет — FVector ParameterAxisY;
375 Вызывает GetLocalToTileParameters(/*out*/ CornerPosition, /*out*/ ParameterAxisX, /*out*/ ParameterAxisY, /*out*/ OffsetYFactor)
377 Объявляет — const FVector RelativePosition = Position - CornerPosition;
378 Объявляет — const float ProjectionSpaceXInTiles = FVector::DotProduct(RelativePosition, ParameterAxisX);
379 Объявляет — const float ProjectionSpaceYInTiles = FVector::DotProduct(RelativePosition, ParameterAxisY);
381 Объявляет — float X2 = ProjectionSpaceXInTiles;
382 Объявляет — float Y2 = ProjectionSpaceYInTiles;
384 Если ((ProjectionMode == ETileMapProjectionMode::IsometricStaggered) || (ProjectionMode == ETileMapProjectionMode::HexagonalStaggered))
386   Объявляет — const float px = FMath::Frac(ProjectionSpaceXInTiles);
387   Объявляет — const float py = FMath::Frac(ProjectionSpaceYInTiles);
390   Объявляет — const float h = 0.5f;
391   Объявляет — const float Det1 = -((px - h)*h - py*h);
392   Объявляет — const float Det2 = -(px - 1.0f)*h - (py - h)*h;
393   Объявляет — const float Det3 = -(-(px - h)*h + (py - 1.0f)*h);
394   Объявляет — const float Det4 = px*h + (py - h)*h;
396   Объявляет — const bool bOutsideTile = (Det1 < 0.0f) || (Det2 < 0.0f) || (Det3 < 0.0f) || (Det4 < 0.0f);
398   Если (bOutsideTile)
400     Записывает в X2 значение ProjectionSpaceXInTiles - ((px < 0.5f) ? 1.0f : 0.0f)
401     Записывает в Y2 значение FMath::FloorToFloat(ProjectionSpaceYInTiles)*2.0f + py + ((py < 0.5f) ? -1.0f : 1.0f)
403   Иначе
405     Записывает в X2 значение ProjectionSpaceXInTiles
406     Записывает в Y2 значение FMath::FloorToFloat(ProjectionSpaceYInTiles)*2.0f + py
410 Записывает в OutTileX значение FMath::FloorToInt(X2)
411 Записывает в OutTileY значение FMath::FloorToInt(Y2)
```

<a id="sym-25189"></a>

## UPaperTileMap::GetTilePositionInLocalSpace

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 414 · function

```
FVector UPaperTileMap::GetTilePositionInLocalSpace(float TileX,float TileY,int32 LayerIndex) const
```

AST · строки 414–448

```
416 Объявляет — FVector CornerPosition;
417 Объявляет — FVector OffsetYFactor;
418 Объявляет — FVector StepX;
419 Объявляет — FVector StepY;
421 Вызывает GetTileToLocalParameters(/*out*/ CornerPosition, /*out*/ StepX, /*out*/ StepY, /*out*/ OffsetYFactor)
423 Объявляет — FVector TotalOffset;
424 Выбор ветви — switch (ProjectionMode)
426   Ветка ETileMapProjectionMode::Orthogonal
427   Ветка default
428     Записывает в TotalOffset значение CornerPosition
429     Выходит из ближайшего цикла или switch — break;
430   Ветка ETileMapProjectionMode::IsometricDiamond
431     Записывает в TotalOffset значение CornerPosition
432     Выходит из ближайшего цикла или switch — break;
433   Ветка ETileMapProjectionMode::HexagonalStaggered
434   Ветка ETileMapProjectionMode::IsometricStaggered
435     Записывает в TotalOffset значение CornerPosition + ((int32)TileY & 1) * OffsetYFactor
436     Выходит из ближайшего цикла или switch — break;
439 Объявляет — const FVector PartialX = TileX * StepX;
440 Объявляет — const FVector PartialY = TileY * StepY;
442 Объявляет — const float TotalSeparation = (SeparationPerLayer * LayerIndex) + (SeparationPerTileX * TileX) + (SeparationPerTileY * TileY);
443 Объявляет — const FVector PartialZ = TotalSeparation * PaperAxisZ;
445 Объявляет — const FVector LocalPos(PartialX + PartialY + PartialZ + TotalOffset);
447 Возвращает LocalPos
```

<a id="sym-25190"></a>

## UPaperTileMap::GetTilePolygon

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 450 · function

```
void UPaperTileMap::GetTilePolygon(int32 TileX,int32 TileY,int32 LayerIndex,TArray<FVector> & LocalSpacePoints) const
```

AST · строки 450–511

```
452 Выбор ветви — switch (ProjectionMode)
454   Ветка ETileMapProjectionMode::Orthogonal
455   Ветка ETileMapProjectionMode::IsometricDiamond
456   Ветка default
457     Вызывает LocalSpacePoints.Add(GetTilePositionInLocalSpace(TileX, TileY, LayerIndex))
458     Вызывает LocalSpacePoints.Add(GetTilePositionInLocalSpace(TileX + 1, TileY, LayerIndex))
459     Вызывает LocalSpacePoints.Add(GetTilePositionInLocalSpace(TileX + 1, TileY + 1, LayerIndex))
460     Вызывает LocalSpacePoints.Add(GetTilePositionInLocalSpace(TileX, TileY + 1, LayerIndex))
461     Выходит из ближайшего цикла или switch — break;
463   Ветка ETileMapProjectionMode::IsometricStaggered
465     Объявляет — const float UnrealUnitsPerPixel = GetUnrealUnitsPerPixel();
466     Объявляет — const float TileWidthInUU = TileWidth * UnrealUnitsPerPixel;
467     Объявляет — const float TileHeightInUU = TileHeight * UnrealUnitsPerPixel;
469     Объявляет — const FVector RecenterOffset = PaperAxisX*TileWidthInUU*0.5f;
470     Объявляет — const FVector LSTM = GetTilePositionInLocalSpace(TileX, TileY, LayerIndex) + RecenterOffset;
472     Вызывает LocalSpacePoints.Add(LSTM)
473     Вызывает LocalSpacePoints.Add(LSTM + PaperAxisX*TileWidthInUU*0.5f - PaperAxisY*TileHeightInUU*0.5f)
474     Вызывает LocalSpacePoints.Add(LSTM - PaperAxisY*TileHeightInUU*1.0f)
475     Вызывает LocalSpacePoints.Add(LSTM - PaperAxisX*TileWidthInUU*0.5f - PaperAxisY*TileHeightInUU*0.5f)
477     Выходит из ближайшего цикла или switch — break;
479   Ветка ETileMapProjectionMode::HexagonalStaggered
481     Объявляет — const float UnrealUnitsPerPixel = GetUnrealUnitsPerPixel();
482     Объявляет — const float TileWidthInUU = TileWidth * UnrealUnitsPerPixel;
483     Объявляет — const float TileHeightInUU = TileHeight * UnrealUnitsPerPixel;
485     Объявляет — const FVector HalfWidth = PaperAxisX*TileWidthInUU*0.5f;
486     Объявляет — const FVector LSTM = GetTilePositionInLocalSpace(TileX, TileY, LayerIndex) + HalfWidth;
488     Объявляет — const float HexSideLengthInUU = HexSideLength * UnrealUnitsPerPixel;
489     Объявляет — const float HalfHexLength = HexSideLengthInUU*0.5f;
490     Объявляет — const FVector Top(LSTM - PaperAxisY*HalfHexLength);
492     Объявляет — const FVector StepTopSides = PaperAxisY*(TileHeightInUU*0.5f - HalfHexLength);
493     Объявляет — const FVector RightTop(LSTM + HalfWidth - StepTopSides);
494     Объявляет — const FVector LeftTop(LSTM - HalfWidth - StepTopSides);
496     Объявляет — const FVector StepBottomSides = PaperAxisY*(TileHeightInUU*0.5f + HalfHexLength);
497     Объявляет — const FVector RightBottom(LSTM + HalfWidth - StepBottomSides);
498     Объявляет — const FVector LeftBottom(LSTM - HalfWidth - StepBottomSides);
500     Объявляет — const FVector Bottom(LSTM - PaperAxisY*(TileHeightInUU - HalfHexLength));
502     Вызывает LocalSpacePoints.Add(Top)
503     Вызывает LocalSpacePoints.Add(RightTop)
504     Вызывает LocalSpacePoints.Add(RightBottom)
505     Вызывает LocalSpacePoints.Add(Bottom)
506     Вызывает LocalSpacePoints.Add(LeftBottom)
507     Вызывает LocalSpacePoints.Add(LeftTop)
509     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-25191"></a>

## UPaperTileMap::GetTileCenterInLocalSpace

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 513 · function

```
FVector UPaperTileMap::GetTileCenterInLocalSpace(float TileX,float TileY,int32 LayerIndex) const
```

AST · строки 513–545

```
515 Выбор ветви — switch (ProjectionMode)
517   Ветка ETileMapProjectionMode::Orthogonal
518   Ветка default
519     Возвращает GetTilePositionInLocalSpace(TileX + 0.5f, TileY + 0.5f, LayerIndex)
521   Ветка ETileMapProjectionMode::IsometricDiamond
522     Возвращает GetTilePositionInLocalSpace(TileX + 0.5f, TileY + 0.5f, LayerIndex)
524   Ветка ETileMapProjectionMode::IsometricStaggered
526     Объявляет — const float UnrealUnitsPerPixel = GetUnrealUnitsPerPixel();
527     Объявляет — const float TileWidthInUU = TileWidth * UnrealUnitsPerPixel;
528     Объявляет — const float TileHeightInUU = TileHeight * UnrealUnitsPerPixel;
530     Объявляет — const FVector RecenterOffset = PaperAxisX*TileWidthInUU*0.5f - PaperAxisY*TileHeightInUU*0.5f;
531     Возвращает GetTilePositionInLocalSpace(TileX, TileY, LayerIndex) + RecenterOffset
534   Ветка ETileMapProjectionMode::HexagonalStaggered
536     Объявляет — const float UnrealUnitsPerPixel = GetUnrealUnitsPerPixel();
537     Объявляет — const float TileWidthInUU = TileWidth * UnrealUnitsPerPixel;
538     Объявляет — const float TileHeightInUU = TileHeight * UnrealUnitsPerPixel;
539     Объявляет — const float HexSideLengthInUU = HexSideLength * UnrealUnitsPerPixel;
541     Объявляет — const FVector RecenterOffset = PaperAxisX*TileWidthInUU*0.5f - PaperAxisY*(TileHeightInUU)*0.5f;
542     Возвращает GetTilePositionInLocalSpace(TileX, TileY, LayerIndex) + RecenterOffset
```

<a id="sym-25192"></a>

## UPaperTileMap::SetCollisionThickness

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 547 · function

```
void UPaperTileMap::SetCollisionThickness(float Thickness)
```

Выполняет присваивание CollisionThickness из Thickness. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 547–550

```
549 Записывает в CollisionThickness значение Thickness
```

<a id="sym-25193"></a>

## UPaperTileMap::SetCollisionDomain

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 552 · function

```
void UPaperTileMap::SetCollisionDomain(ESpriteCollisionMode::Type Domain)
```

AST · строки 552–556

```
554 Записывает в SpriteCollisionDomain значение Domain
555 Вызывает UpdateBodySetup()
```

<a id="sym-25194"></a>

## UPaperTileMap::RebuildCollision

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 558 · function

```
void UPaperTileMap::RebuildCollision()
```

Передаёт управление UpdateBodySetup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 558–561

```
560 Вызывает UpdateBodySetup()
```

<a id="sym-25195"></a>

## UPaperTileMap::GetRenderBounds

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 563 · function

```
FBoxSphereBounds UPaperTileMap::GetRenderBounds() const
```

AST · строки 563–602

```
565 Объявляет — const float Depth = SeparationPerLayer * (TileLayers.Num() - 1);
566 Объявляет — const float HalfThickness = 2.0f;
568 Объявляет — const float UnrealUnitsPerPixel = GetUnrealUnitsPerPixel();
569 Объявляет — const float TileWidthInUU = TileWidth * UnrealUnitsPerPixel;
570 Объявляет — const float TileHeightInUU = TileHeight * UnrealUnitsPerPixel;
572 Выбор ветви — switch (ProjectionMode)
574   Ветка ETileMapProjectionMode::Orthogonal
575   Ветка default
577     Объявляет — const FVector BottomLeft((-0.5f) * TileWidthInUU, -HalfThickness - Depth, -(MapHeight - 0.5f) * TileHeightInUU);
578     Объявляет — const FVector Dimensions(MapWidth * TileWidthInUU, Depth + 2 * HalfThickness, MapHeight * TileHeightInUU);
580     Объявляет — const FBox Box(BottomLeft, BottomLeft + Dimensions);
581     Возвращает FBoxSphereBounds(Box)
583   Ветка ETileMapProjectionMode::IsometricDiamond
585     Объявляет — const FVector BottomLeft((-0.5f) * TileWidthInUU * MapWidth, -HalfThickness - Depth, -MapHeight * TileHeightInUU);
586     Объявляет — const FVector Dimensions(MapWidth * TileWidthInUU, Depth + 2 * HalfThickness, (MapHeight + 1) * TileHeightInUU);
588     Объявляет — const FBox Box(BottomLeft, BottomLeft + Dimensions);
589     Возвращает FBoxSphereBounds(Box)
591   Ветка ETileMapProjectionMode::HexagonalStaggered
592   Ветка ETileMapProjectionMode::IsometricStaggered
594     Объявляет — const int32 RoundedHalfHeight = (MapHeight + 1) / 2;
595     Объявляет — const FVector BottomLeft((-0.5f) * TileWidthInUU, -HalfThickness - Depth, -(RoundedHalfHeight) * TileHeightInUU);
596     Объявляет — const FVector Dimensions((MapWidth + 0.5f) * TileWidthInUU, Depth + 2 * HalfThickness, (RoundedHalfHeight + 1.0f) * TileHeightInUU);
598     Объявляет — const FBox Box(BottomLeft, BottomLeft + Dimensions);
599     Возвращает FBoxSphereBounds(Box)
```

<a id="sym-25196"></a>

## UPaperTileMap::AddNewLayer

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 604 · function

```
UPaperTileLayer * UPaperTileMap::AddNewLayer(int32 InsertionIndex)
```

AST · строки 604–624

```
607 Объявляет — UPaperTileLayer* NewLayer = NewObject<UPaperTileLayer>(this);
608 Вызывает NewLayer->SetFlags(RF_Transactional)
610 Вызывает NewLayer->DestructiveAllocateMap(MapWidth, MapHeight)
611 Записывает в NewLayer->LayerName значение GenerateNewLayerName(this)
614 Если (TileLayers.IsValidIndex(InsertionIndex))
616   Вызывает TileLayers.Insert(NewLayer, InsertionIndex)
618 Иначе
620   Вызывает TileLayers.Add(NewLayer)
623 Возвращает NewLayer
```

<a id="sym-25197"></a>

## UPaperTileMap::AddExistingLayer

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 626 · function

```
void UPaperTileMap::AddExistingLayer(UPaperTileLayer * NewLayer,int32 InsertionIndex)
```

AST · строки 626–655

```
628 Вызывает NewLayer->SetFlags(RF_Transactional)
629 Вызывает NewLayer->Modify()
632 Если (NewLayer->GetOuter() != this)
634   Вызывает NewLayer->Rename(nullptr, this)
638 Вызывает NewLayer->ResizeMap(MapWidth, MapHeight)
641 Если (IsLayerNameInUse(NewLayer->LayerName))
643   Записывает в NewLayer->LayerName значение GenerateNewLayerName(this)
647 Если (TileLayers.IsValidIndex(InsertionIndex))
649   Вызывает TileLayers.Insert(NewLayer, InsertionIndex)
651 Иначе
653   Вызывает TileLayers.Add(NewLayer)
```

<a id="sym-25198"></a>

## UPaperTileMap::GenerateNewLayerName

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 657 · function

```
FText UPaperTileMap::GenerateNewLayerName(UPaperTileMap * TileMap)
```

AST · строки 657–675

```
660 Объявляет — TSet<FString> ExistingNames;
661 Перебор — for (UPaperTileLayer* ExistingLayer : TileMap->TileLayers)
663   Вызывает ExistingNames.Add(ExistingLayer->LayerName.ToString())
667 Объявляет — FText TestLayerName;
668 Тело цикла — do
670   Операция — TileMap->LayerNameIndex++
671   Записывает в TestLayerName значение FText::Format(LOCTEXT("NewLayerNameFormatString", "Layer {0}"), FText::AsNumber(TileMap->LayerNameIndex, &FNumberFormattingOptions::DefaultNoGrouping()))
668 Условие продолжения — (ExistingNames.Contains(TestLayerName.ToString()))
674 Возвращает TestLayerName
```

<a id="sym-25199"></a>

## UPaperTileMap::IsLayerNameInUse

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 677 · function

```
bool UPaperTileMap::IsLayerNameInUse(const FText & LayerName) const
```

AST · строки 677–688

```
679 Перебор — for (UPaperTileLayer* ExistingLayer : TileLayers)
681   Если (ExistingLayer->LayerName.EqualToCaseIgnored(LayerName))
683     Возвращает true
687 Возвращает false
```

<a id="sym-25200"></a>

## UPaperTileMap::ResizeMap

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 690 · function

```
void UPaperTileMap::ResizeMap(int32 NewWidth,int32 NewHeight,bool bForceResize)
```

AST · строки 690–705

```
692 Если (bForceResize || (NewWidth != MapWidth) || (NewHeight != MapHeight))
694   Записывает в MapWidth значение FMath::Max(NewWidth, 1)
695   Записывает в MapHeight значение FMath::Max(NewHeight, 1)
698   Цикл — for (int32 LayerIndex = 0; LayerIndex < TileLayers.Num(); ++LayerIndex)
700     Объявляет — UPaperTileLayer* TileLayer = TileLayers[LayerIndex];
701     Вызывает TileLayer->Modify()
702     Вызывает TileLayer->ResizeMap(MapWidth, MapHeight)
```

<a id="sym-25201"></a>

## UPaperTileMap::InitializeNewEmptyTileMap

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 707 · function

```
void UPaperTileMap::InitializeNewEmptyTileMap(UPaperTileSet * InitialTileSet)
```

AST · строки 707–718

```
709 Если (InitialTileSet != nullptr)
711   Объявляет — const FIntPoint TileSetTileSize = InitialTileSet->GetTileSize();
712   Записывает в TileWidth значение TileSetTileSize.X
713   Записывает в TileHeight значение TileSetTileSize.Y
714   Записывает в SelectedTileSet значение InitialTileSet
717 Вызывает AddNewLayer()
```

<a id="sym-25202"></a>

## UPaperTileMap::CloneTileMap

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 720 · function

```
UPaperTileMap * UPaperTileMap::CloneTileMap(UObject * OuterForClone)
```

AST · строки 720–723

```
722 Возвращает CastChecked<UPaperTileMap>(StaticDuplicateObject(this, OuterForClone))
```

<a id="sym-25203"></a>

## UPaperTileMap::UsesTileSet

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMap.cpp, строка 725 · function

```
bool UPaperTileMap::UsesTileSet(UPaperTileSet * TileSet) const
```

AST · строки 725–736

```
727 Перебор — for (UPaperTileLayer* Layer : TileLayers)
729   Если (Layer->UsesTileSet(TileSet))
731     Возвращает true
735 Возвращает false
```

<a id="sym-25204"></a>

## APaperTileMapActor::APaperTileMapActor

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapActor.cpp, строка 11 · function

```
APaperTileMapActor::APaperTileMapActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–17

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в RenderComponent значение CreateDefaultSubobject<UPaperTileMapComponent>(TEXT("RenderComponent"))
16 Записывает в RootComponent значение RenderComponent
```

<a id="sym-25205"></a>

## APaperTileMapActor::GetReferencedContentObjects

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapActor.cpp, строка 20 · function

```
bool APaperTileMapActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

AST · строки 20–29

```
22 Вызывает Super::GetReferencedContentObjects(Objects)
24 Если (const UObject* Asset = RenderComponent->AdditionalStatObject())
26   Вызывает Objects.Add(const_cast<UObject*>(Asset))
28 Возвращает true
```

<a id="sym-25206"></a>

## UPaperTileMapComponent::UPaperTileMapComponent

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 24 · function

```
UPaperTileMapComponent::UPaperTileMapComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–56

```
25 Инициализирует — : Super(ObjectInitializer) , TileMapColor(FLinearColor::White) , UseSingleLayerIndex(0) , bUseSingleLayer(false)
30 Вызывает BodyInstance.SetCollisionEnabled(ECollisionEnabled::QueryAndPhysics)
32 Записывает в MapWidth_DEPRECATED значение 4
33 Записывает в MapHeight_DEPRECATED значение 4
34 Записывает в TileWidth_DEPRECATED значение 32
35 Записывает в TileHeight_DEPRECATED значение 32
37 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> DefaultMaterial(TEXT("/Paper2D/MaskedUnlitSpriteMaterial"));
38 Записывает в Material_DEPRECATED значение DefaultMaterial.Object
40 Записывает в CastShadow значение false
41 Записывает в bUseAsOccluder значение false
42 Записывает в bCanEverAffectNavigation значение true
44 Ветка препроцессора — #if WITH_EDITORONLY_DATA
45   Записывает в bShowPerTileGridWhenSelected значение true
46   Записывает в bShowPerTileGridWhenUnselected значение false
47   Записывает в bShowPerLayerGridWhenSelected значение true
48   Записывает в bShowPerLayerGridWhenUnselected значение false
49   Записывает в bShowOutlineWhenUnselected значение true
52 Ветка препроцессора — #if WITH_EDITOR
53   Записывает в NumBatches значение 0
54   Записывает в NumTriangles значение 0
```

<a id="sym-25207"></a>

## UPaperTileMapComponent::CreateSceneProxy

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 58 · function

```
FPrimitiveSceneProxy * UPaperTileMapComponent::CreateSceneProxy()
```

AST · строки 58–71

```
60 Вызывает SCOPE_CYCLE_COUNTER(STAT_PaperRender_TileMapRebuild)
62 Объявляет — TArray<FSpriteRenderSection>* Sections;
63 Объявляет — TArray<FDynamicMeshVertex>* Vertices;
64 Объявляет — FPaperTileMapRenderSceneProxy* Proxy = FPaperTileMapRenderSceneProxy::CreateTileMapProxy(this, /*out*/ Sections, /*out*/ Vertices);
66 Вызывает RebuildRenderData(*Sections, *Vertices)
68 Вызывает Proxy->FinishConstruction_GameThread()
70 Возвращает Proxy
```

<a id="sym-25208"></a>

## UPaperTileMapComponent::PostInitProperties

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 73 · function

```
void UPaperTileMapComponent::PostInitProperties()
```

AST · строки 73–84

```
75 Объявляет — EObjectFlags Flags = HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject) ? GetMaskedFlags(RF_PropagateToSubObjects) : RF_NoFlags;
79 Записывает в TileMap значение NewObject<UPaperTileMap>(this, TEXT("PaperTileMap_0"), Flags)
81 Вызывает TileMap->SetFlags(RF_Transactional)
83 Вызывает Super::PostInitProperties()
```

<a id="sym-25209"></a>

## UPaperTileMapComponent::CalcBounds

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 86 · function

```
FBoxSphereBounds UPaperTileMapComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 86–113

```
88 Если (TileMap != nullptr)
91   Объявляет — FBoxSphereBounds NewBounds = TileMap->GetRenderBounds().TransformBy(LocalToWorld);
94   Если (UBodySetup* BodySetup = TileMap->BodySetup)
96     Объявляет — const FBox AggGeomBox = BodySetup->AggGeom.CalcAABB(LocalToWorld);
97     Если (AggGeomBox.IsValid)
99       Записывает в NewBounds значение Union(NewBounds, FBoxSphereBounds(AggGeomBox))
104   Обновляет NewBounds.BoxExtent операцией *= с BoundsScale
105   Обновляет NewBounds.SphereRadius операцией *= с BoundsScale
107   Возвращает NewBounds
109 Иначе
111   Возвращает FBoxSphereBounds(LocalToWorld.GetLocation(), FVector::ZeroVector, 0.f)
```

<a id="sym-25210"></a>

## UPaperTileMapComponent::Serialize

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 115 · function

```
void UPaperTileMapComponent::Serialize(FArchive & Ar)
```

AST · строки 115–120

```
117 Вызывает Super::Serialize(Ar)
119 Вызывает Ar.UsingCustomVersion(FPaperCustomVersion::GUID)
```

<a id="sym-25211"></a>

## UPaperTileMapComponent::PostLoad

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 122 · function

```
void UPaperTileMapComponent::PostLoad()
```

AST · строки 122–160

```
124 Вызывает Super::PostLoad()
126 Объявляет — const int32 PaperVer = GetLinkerCustomVersion(FPaperCustomVersion::GUID);
128 Если (PaperVer < FPaperCustomVersion::MovedTileMapDataToSeparateClass)
131   Записывает в TileMap значение NewObject<UPaperTileMap>(this)
132   Вызывает TileMap->SetFlags(RF_Transactional)
133   Записывает в TileMap->MapWidth значение MapWidth_DEPRECATED
134   Записывает в TileMap->MapHeight значение MapHeight_DEPRECATED
135   Записывает в TileMap->TileWidth значение TileWidth_DEPRECATED
136   Записывает в TileMap->TileHeight значение TileHeight_DEPRECATED
137   Записывает в TileMap->PixelsPerUnrealUnit значение 1.0f
138   Записывает в TileMap->SelectedTileSet значение DefaultLayerTileSet_DEPRECATED
139   Записывает в TileMap->Material значение Material_DEPRECATED
140   Записывает в TileMap->TileLayers значение TileLayers_DEPRECATED
143   Перебор — for (UPaperTileLayer* Layer : TileMap->TileLayers)
145     Вызывает Layer->Rename(nullptr, TileMap, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
146     Вызывает Layer->ConvertToTileSetPerCell()
150   Записывает в DefaultLayerTileSet_DEPRECATED значение nullptr
151   Записывает в Material_DEPRECATED значение nullptr
152   Вызывает TileLayers_DEPRECATED.Empty()
155 Если (PaperVer < FPaperCustomVersion::FixVertexColorSpace)
157   Объявляет — const FColor SRGBColor = TileMapColor.ToFColor(/*bSRGB=*/ true);
158   Записывает в TileMapColor значение SRGBColor.ReinterpretAsLinear()
```

<a id="sym-25212"></a>

## UPaperTileMapComponent::PostEditChangeProperty

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 163 · function

```
void UPaperTileMapComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 163–178

```
165 Если (TileMap != nullptr)
167   Если (TileMap->TileLayers.Num() > 0)
169     Записывает в UseSingleLayerIndex значение FMath::Clamp(UseSingleLayerIndex, 0, TileMap->TileLayers.Num() - 1)
171   Иначе
173     Записывает в UseSingleLayerIndex значение 0
177 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-25213"></a>

## UPaperTileMapComponent::GetBodySetup

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 181 · function

```
UBodySetup * UPaperTileMapComponent::GetBodySetup()
```

AST · строки 181–184

```
183 Возвращает (TileMap != nullptr) ? TileMap->BodySetup : nullptr
```

<a id="sym-25214"></a>

## UPaperTileMapComponent::GetUsedTextures

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 186 · function

```
void UPaperTileMapComponent::GetUsedTextures(TArray<UTexture * > & OutTextures,EMaterialQualityLevel::Type QualityLevel)
```

AST · строки 186–212

```
189 Если (TileMap != nullptr)
191   Перебор — for (UPaperTileLayer* Layer : TileMap->TileLayers)
193     Цикл — for (int32 Y = 0; Y < TileMap->MapHeight; ++Y)
195       Цикл — for (int32 X = 0; X < TileMap->MapWidth; ++X)
197         Объявляет — FPaperTileInfo TileInfo = Layer->GetCell(X, Y);
198         Если (TileInfo.IsValid() && (TileInfo.TileSet != nullptr))
200           Если (UTexture2D* TileSheet = TileInfo.TileSet->GetTileSheetTexture())
202             Вызывает OutTextures.AddUnique(TileSheet)
211 Вызывает Super::GetUsedTextures(OutTextures, QualityLevel)
```

<a id="sym-25215"></a>

## UPaperTileMapComponent::GetMaterial

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 214 · function

```
UMaterialInterface * UPaperTileMapComponent::GetMaterial(int32 MaterialIndex) const
```

AST · строки 214–226

```
216 Если (OverrideMaterials.IsValidIndex(MaterialIndex) && (OverrideMaterials[MaterialIndex] != nullptr))
218   Возвращает OverrideMaterials[MaterialIndex]
220 Иначе
220   Если (TileMap != nullptr)
222     Возвращает TileMap->Material
225 Возвращает nullptr
```

<a id="sym-25216"></a>

## UPaperTileMapComponent::GetNumMaterials

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 228 · function

```
int32 UPaperTileMapComponent::GetNumMaterials() const
```

AST · строки 228–231

```
230 Возвращает FMath::Max<int32>(OverrideMaterials.Num(), 1)
```

<a id="sym-25217"></a>

## UPaperTileMapComponent::AdditionalStatObject

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 233 · function

```
const UObject * UPaperTileMapComponent::AdditionalStatObject() const
```

AST · строки 233–244

```
235 Если (TileMap != nullptr)
237   Если (TileMap->GetOuter() != this)
239     Возвращает TileMap
243 Возвращает nullptr
```

<a id="sym-25218"></a>

## UPaperTileMapComponent::RebuildRenderData

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 246 · function

```
void UPaperTileMapComponent::RebuildRenderData(TArray<FSpriteRenderSection> & Sections,TArray<FDynamicMeshVertex> & Vertices)
```

AST · строки 246–471

```
248 Если (TileMap == nullptr)
250   Завершает вызов без значения
255 Объявляет — const static uint8 PermutationTable[8][4] = { {0, 1, 2, 3}, // 000 - normal {2, 1, 0, 3}, // 001 - diagonal {3, 2, 1, 0}, // 010 - flip Y {3, 0, 1, 2}, // 011 - diagonal then flip Y {1, 0, 3, 2}, // 100 - flip X {1, 2, 3, 0}, // 101 - diagonal then flip X {2, 3, 0, 1}, // 110 - flip X and flip Y {0, 3, 2, 1} // 111 - diagonal then flip X and Y };
267 Объявляет — FVector CornerOffset;
268 Объявляет — FVector OffsetYFactor;
269 Объявляет — FVector StepPerTileX;
270 Объявляет — FVector StepPerTileY;
271 Вызывает TileMap->GetTileToLocalParameters(/*out*/ CornerOffset, /*out*/ StepPerTileX, /*out*/ StepPerTileY, /*out*/ OffsetYFactor)
273 Объявляет — UTexture2D* LastSourceTexture = nullptr;
274 Объявляет — FVector TileSetOffset = FVector::ZeroVector;
275 Объявляет — FVector2f InverseTextureSize(1.0f, 1.0f);
276 Объявляет — FVector2f SourceDimensionsUV(1.0f, 1.0f);
277 Объявляет — FVector2f TileSizeXY(0.0f, 0.0f);
279 Объявляет — const float UnrealUnitsPerPixel = TileMap->GetUnrealUnitsPerPixel();
283 Объявляет — int32 EstimatedNumVerts = 0;
285 Цикл — for (int32 Z = TileMap->TileLayers.Num() - 1; Z >= 0; --Z)
287   Объявляет — UPaperTileLayer* Layer = TileMap->TileLayers[Z];
289   Если ((Layer != nullptr) && (!bUseSingleLayer || (Z == UseSingleLayerIndex)))
291     Объявляет — const int32 NumOccupiedCells = Layer->GetNumOccupiedCells();
292     Обновляет EstimatedNumVerts операцией += с 6 * NumOccupiedCells
296 Вызывает Vertices.Empty(EstimatedNumVerts)
298 Объявляет — UMaterialInterface* TileMapMaterial = GetMaterial(0);
299 Если (TileMapMaterial == nullptr)
301   Записывает в TileMapMaterial значение UMaterial::GetDefaultMaterial(MD_Surface)
305 Цикл — for (int32 Z = TileMap->TileLayers.Num() - 1; Z >= 0; --Z)
307   Объявляет — UPaperTileLayer* Layer = TileMap->TileLayers[Z];
309   Если (Layer == nullptr)
311     Переходит к следующей итерации — continue;
314   Если (bUseSingleLayer)
316     Если (Z != UseSingleLayerIndex)
318       Переходит к следующей итерации — continue;
322   Объявляет — const FLinearColor DrawColorLinear = TileMapColor * Layer->GetLayerColor();
323   Объявляет — const FColor DrawColor(DrawColorLinear.ToFColor(/*bSRGB=*/ false));
325   Ветка препроцессора — #if WITH_EDITORONLY_DATA
326     Если (!Layer->ShouldRenderInEditor())
328       Переходит к следующей итерации — continue;
332   Объявляет — FSpriteRenderSection* CurrentBatch = nullptr;
333   Объявляет — FVector CurrentDestinationOrigin;
334   Объявляет — const FPaperTileInfo* CurrentCellPtr = Layer->PRIVATE_GetAllocatedCells();
335   Вызывает check(Layer->GetLayerWidth() == TileMap->MapWidth)
336   Вызывает check(Layer->GetLayerHeight() == TileMap->MapHeight)
339   Цикл — for (int32 Y = 0; Y < TileMap->MapHeight; ++Y)
342     Объявляет — FVector EffectiveTopLeftCorner;
344     Выбор ветви — switch (TileMap->ProjectionMode)
346       Ветка ETileMapProjectionMode::Orthogonal
347       Ветка default
348         Записывает в EffectiveTopLeftCorner значение CornerOffset
349         Выходит из ближайшего цикла или switch — break;
350       Ветка ETileMapProjectionMode::IsometricDiamond
351         Записывает в EffectiveTopLeftCorner значение CornerOffset - 0.5f * StepPerTileX + 0.5f * StepPerTileY
352         Выходит из ближайшего цикла или switch — break;
353       Ветка ETileMapProjectionMode::IsometricStaggered
354       Ветка ETileMapProjectionMode::HexagonalStaggered
355         Записывает в EffectiveTopLeftCorner значение CornerOffset + (Y & 1) * OffsetYFactor
356         Выходит из ближайшего цикла или switch — break;
359     Цикл — for (int32 X = 0; X < TileMap->MapWidth; ++X)
361       Объявляет — const FPaperTileInfo& TileInfo = *CurrentCellPtr++;
364       Объявляет — const float TotalSeparation = (TileMap->SeparationPerLayer * Z) + (TileMap->SeparationPerTileX * X) + (TileMap->SeparationPerTileY * Y);
365       Объявляет — FVector TopLeftCornerOfTile = (StepPerTileX * X) + (StepPerTileY * Y) + EffectiveTopLeftCorner;
366       Обновляет TopLeftCornerOfTile операцией += с TotalSeparation * PaperAxisZ
368       Объявляет — const int32 TileWidth = TileMap->TileWidth;
369       Объявляет — const int32 TileHeight = TileMap->TileHeight;
373       Объявляет — UTexture2D* SourceTexture = nullptr;
375       Объявляет — FVector2D SourceUVDbl = FVector2D::ZeroVector;
377       Если (TileInfo.TileSet == nullptr)
379         Переходит к следующей итерации — continue;
382       Если (!TileInfo.TileSet->GetTileUV(TileInfo.GetTileIndex(), /*out*/ SourceUVDbl))
384         Переходит к следующей итерации — continue;
387       Записывает в SourceTexture значение TileInfo.TileSet->GetTileSheetTexture()
388       Если (SourceTexture == nullptr)
390         Переходит к следующей итерации — continue;
393       Объявляет — FVector2f SourceUV = static_cast<FVector2f>(SourceUVDbl);
395       Если ((SourceTexture != LastSourceTexture) || (CurrentBatch == nullptr))
397         Записывает в CurrentBatch значение new (Sections) FSpriteRenderSection()
398         Записывает в CurrentBatch->BaseTexture значение SourceTexture
399         Записывает в CurrentBatch->AdditionalTextures значение TileInfo.TileSet->GetAdditionalTextures()
401         Записывает в CurrentBatch->Material значение TileMapMaterial
402         Записывает в CurrentBatch->VertexOffset значение Vertices.Num()
403         Записывает в CurrentDestinationOrigin значение TopLeftCornerOfTile.ProjectOnTo(PaperAxisZ)
406       Если (SourceTexture != LastSourceTexture)
408         Объявляет — const FVector2f TextureSize(SourceTexture->GetImportedSize());
409         Записывает в InverseTextureSize значение FVector2f(1.0f / TextureSize.X, 1.0f / TextureSize.Y)
411         Если (TileInfo.TileSet != nullptr)
413           Объявляет — const FIntPoint TileSetTileSize(TileInfo.TileSet->GetTileSize());
415           Записывает в SourceDimensionsUV значение FVector2f(TileSetTileSize.X * InverseTextureSize.X, TileSetTileSize.Y * InverseTextureSize.Y)
416           Записывает в TileSizeXY значение FVector2f(UnrealUnitsPerPixel * TileSetTileSize.X, UnrealUnitsPerPixel * TileSetTileSize.Y)
418           Объявляет — const FIntPoint TileSetDrawingOffset = TileInfo.TileSet->GetDrawingOffset();
419           Объявляет — const float HorizontalCellOffset = TileSetDrawingOffset.X * UnrealUnitsPerPixel;
420           Объявляет — const float VerticalCellOffset = (-TileSetDrawingOffset.Y - TileHeight + TileSetTileSize.Y) * UnrealUnitsPerPixel;
421           Записывает в TileSetOffset значение (HorizontalCellOffset * PaperAxisX) + (VerticalCellOffset * PaperAxisY)
423         Иначе
425           Записывает в SourceDimensionsUV значение FVector2f(TileWidth * InverseTextureSize.X, TileHeight * InverseTextureSize.Y)
426           Записывает в TileSizeXY значение FVector2f(UnrealUnitsPerPixel * TileWidth, UnrealUnitsPerPixel * TileHeight)
427           Записывает в TileSetOffset значение FVector::ZeroVector
429         Записывает в LastSourceTexture значение SourceTexture
431       Обновляет TopLeftCornerOfTile операцией += с TileSetOffset
433       Обновляет SourceUV.X операцией *= с InverseTextureSize.X
434       Обновляет SourceUV.Y операцией *= с InverseTextureSize.Y
436       Объявляет — const float WX0 = FVector::DotProduct(TopLeftCornerOfTile, PaperAxisX);
437       Объявляет — const float WY0 = FVector::DotProduct(TopLeftCornerOfTile, PaperAxisY);
439       Объявляет — const int32 Flags = TileInfo.GetFlagsAsIndex();
441       Объявляет — const FVector2f TileSizeWithFlip = TileInfo.HasFlag(EPaperTileFlags::FlipDiagonal) ? FVector2f(TileSizeXY.Y, TileSizeXY.X) : TileSizeXY;
442       Объявляет — const float UValues[4] = { SourceUV.X, SourceUV.X + SourceDimensionsUV.X, SourceUV.X + SourceDimensionsUV.X, SourceUV.X };
443       Объявляет — const float VValues[4] = { SourceUV.Y + SourceDimensionsUV.Y, SourceUV.Y + SourceDimensionsUV.Y, SourceUV.Y, SourceUV.Y };
445       Объявляет — const uint8 UVIndex0 = PermutationTable[Flags][0];
446       Объявляет — const uint8 UVIndex1 = PermutationTable[Flags][1];
447       Объявляет — const uint8 UVIndex2 = PermutationTable[Flags][2];
448       Объявляет — const uint8 UVIndex3 = PermutationTable[Flags][3];
450       Объявляет — const FVector4f BottomLeft(WX0, WY0 - TileSizeWithFlip.Y, UValues[UVIndex0], VValues[UVIndex0]);
451       Объявляет — const FVector4f BottomRight(WX0 + TileSizeWithFlip.X, WY0 - TileSizeWithFlip.Y, UValues[UVIndex1], VValues[UVIndex1]);
452       Объявляет — const FVector4f TopRight(WX0 + TileSizeWithFlip.X, WY0, UValues[UVIndex2], VValues[UVIndex2]);
453       Объявляет — const FVector4f TopLeft(WX0, WY0, UValues[UVIndex3], VValues[UVIndex3]);
455       Вызывает CurrentBatch->AddVertex(BottomRight.X, BottomRight.Y, BottomRight.Z, BottomRight.W, CurrentDestinationOrigin, DrawColor, Vertices)
456       Вызывает CurrentBatch->AddVertex(TopRight.X, TopRight.Y, TopRight.Z, TopRight.W, CurrentDestinationOrigin, DrawColor, Vertices)
457       Вызывает CurrentBatch->AddVertex(BottomLeft.X, BottomLeft.Y, BottomLeft.Z, BottomLeft.W, CurrentDestinationOrigin, DrawColor, Vertices)
459       Вызывает CurrentBatch->AddVertex(TopRight.X, TopRight.Y, TopRight.Z, TopRight.W, CurrentDestinationOrigin, DrawColor, Vertices)
460       Вызывает CurrentBatch->AddVertex(TopLeft.X, TopLeft.Y, TopLeft.Z, TopLeft.W, CurrentDestinationOrigin, DrawColor, Vertices)
461       Вызывает CurrentBatch->AddVertex(BottomLeft.X, BottomLeft.Y, BottomLeft.Z, BottomLeft.W, CurrentDestinationOrigin, DrawColor, Vertices)
467 Ветка препроцессора — #if WITH_EDITOR
468   Записывает в NumBatches значение Sections.Num()
469   Записывает в NumTriangles значение Vertices.Num() / 3
```

<a id="sym-25219"></a>

## UPaperTileMapComponent::CreateNewOwnedTileMap

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 473 · function

```
void UPaperTileMapComponent::CreateNewOwnedTileMap()
```

AST · строки 473–482

```
475 Объявляет — TGuardValue<TEnumAsByte<EComponentMobility::Type>> MobilitySaver(Mobility, EComponentMobility::Movable);
477 Объявляет — UPaperTileMap* NewTileMap = NewObject<UPaperTileMap>(this);
478 Вызывает NewTileMap->SetFlags(RF_Transactional)
479 Вызывает NewTileMap->InitializeNewEmptyTileMap()
481 Вызывает SetTileMap(NewTileMap)
```

<a id="sym-25220"></a>

## UPaperTileMapComponent::CreateNewTileMap

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 484 · function

```
void UPaperTileMapComponent::CreateNewTileMap(int32 MapWidth,int32 MapHeight,int32 TileWidth,int32 TileHeight,float PixelsPerUnrealUnit,bool bCreateLayer)
```

AST · строки 484–502

```
486 Объявляет — TGuardValue<TEnumAsByte<EComponentMobility::Type>> MobilitySaver(Mobility, EComponentMobility::Movable);
488 Объявляет — UPaperTileMap* NewTileMap = NewObject<UPaperTileMap>(this);
489 Вызывает NewTileMap->SetFlags(RF_Transactional)
490 Записывает в NewTileMap->MapWidth значение MapWidth
491 Записывает в NewTileMap->MapHeight значение MapHeight
492 Записывает в NewTileMap->TileWidth значение TileWidth
493 Записывает в NewTileMap->TileHeight значение TileHeight
494 Записывает в NewTileMap->PixelsPerUnrealUnit значение PixelsPerUnrealUnit
496 Если (bCreateLayer)
498   Вызывает NewTileMap->AddNewLayer()
501 Вызывает SetTileMap(NewTileMap)
```

<a id="sym-25221"></a>

## UPaperTileMapComponent::OwnsTileMap

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 504 · function

```
bool UPaperTileMapComponent::OwnsTileMap() const
```

AST · строки 504–507

```
506 Возвращает (TileMap != nullptr) && (TileMap->GetOuter() == this)
```

<a id="sym-25222"></a>

## UPaperTileMapComponent::SetTileMap

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 509 · function

```
bool UPaperTileMapComponent::SetTileMap(class UPaperTileMap * NewTileMap)
```

AST · строки 509–533

```
511 Если (NewTileMap != TileMap)
514   Объявляет — AActor* ComponentOwner = GetOwner();
515   Если ((ComponentOwner == nullptr) || AreDynamicDataChangesAllowed())
517     Записывает в TileMap значение NewTileMap
520     Вызывает MarkRenderStateDirty()
523     Вызывает RecreatePhysicsState()
526     Вызывает UpdateBounds()
528     Возвращает true
532 Возвращает false
```

<a id="sym-25223"></a>

## UPaperTileMapComponent::GetMapSize

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 535 · function

```
void UPaperTileMapComponent::GetMapSize(int32 & MapWidth,int32 & MapHeight,int32 & NumLayers)
```

AST · строки 535–549

```
537 Если (TileMap != nullptr)
539   Записывает в MapWidth значение TileMap->MapWidth
540   Записывает в MapHeight значение TileMap->MapHeight
541   Записывает в NumLayers значение TileMap->TileLayers.Num()
543 Иначе
545   Записывает в MapWidth значение 1
546   Записывает в MapHeight значение 1
547   Записывает в NumLayers значение 1
```

<a id="sym-25224"></a>

## UPaperTileMapComponent::GetTile

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 551 · function

```
FPaperTileInfo UPaperTileMapComponent::GetTile(int32 X,int32 Y,int32 Layer) const
```

AST · строки 551–563

```
553 Объявляет — FPaperTileInfo Result;
554 Если (TileMap != nullptr)
556   Если (TileMap->TileLayers.IsValidIndex(Layer))
558     Записывает в Result значение TileMap->TileLayers[Layer]->GetCell(X, Y)
562 Возвращает Result
```

<a id="sym-25225"></a>

## UPaperTileMapComponent::SetTile

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 565 · function

```
void UPaperTileMapComponent::SetTile(int32 X,int32 Y,int32 Layer,FPaperTileInfo NewValue)
```

AST · строки 565–580

```
567 Если (OwnsTileMap())
569   Если (TileMap->TileLayers.IsValidIndex(Layer))
571     Вызывает TileMap->TileLayers[Layer]->SetCell(X, Y, NewValue)
573     Вызывает MarkRenderStateDirty()
575   Иначе
577     Вызывает UE_LOGF(LogPaper2D, Warning, "Invalid layer index %d for %ls", Layer, *TileMap->GetPathName())
```

<a id="sym-25226"></a>

## UPaperTileMapComponent::ResizeMap

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 582 · function

```
void UPaperTileMapComponent::ResizeMap(int32 NewWidthInTiles,int32 NewHeightInTiles)
```

AST · строки 582–592

```
584 Если (OwnsTileMap())
586   Вызывает TileMap->ResizeMap(NewWidthInTiles, NewHeightInTiles)
588   Вызывает MarkRenderStateDirty()
589   Вызывает RecreatePhysicsState()
590   Вызывает UpdateBounds()
```

<a id="sym-25227"></a>

## UPaperTileMapComponent::AddNewLayer

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 594 · function

```
UPaperTileLayer * UPaperTileMapComponent::AddNewLayer()
```

AST · строки 594–608

```
596 Объявляет — UPaperTileLayer* Result = nullptr;
598 Если (OwnsTileMap())
600   Записывает в Result значение TileMap->AddNewLayer()
602   Вызывает MarkRenderStateDirty()
603   Вызывает RecreatePhysicsState()
604   Вызывает UpdateBounds()
607 Возвращает Result
```

<a id="sym-25228"></a>

## UPaperTileMapComponent::GetTileMapColor

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 610 · function

```
FLinearColor UPaperTileMapComponent::GetTileMapColor() const
```

AST · строки 610–613

```
612 Возвращает TileMapColor
```

<a id="sym-25229"></a>

## UPaperTileMapComponent::SetTileMapColor

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 615 · function

```
void UPaperTileMapComponent::SetTileMapColor(FLinearColor NewColor)
```

AST · строки 615–619

```
617 Записывает в TileMapColor значение NewColor
618 Вызывает MarkRenderStateDirty()
```

<a id="sym-25230"></a>

## UPaperTileMapComponent::GetLayerColor

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 621 · function

```
FLinearColor UPaperTileMapComponent::GetLayerColor(int32 Layer) const
```

AST · строки 621–631

```
623 Если ((TileMap != nullptr) && TileMap->TileLayers.IsValidIndex(Layer))
625   Возвращает TileMap->TileLayers[Layer]->GetLayerColor()
627 Иначе
629   Возвращает FLinearColor::White
```

<a id="sym-25231"></a>

## UPaperTileMapComponent::SetLayerColor

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 633 · function

```
void UPaperTileMapComponent::SetLayerColor(FLinearColor NewColor,int32 Layer)
```

AST · строки 633–643

```
635 Если (OwnsTileMap())
637   Если (TileMap->TileLayers.IsValidIndex(Layer))
639     Вызывает TileMap->TileLayers[Layer]->SetLayerColor(NewColor)
640     Вызывает MarkRenderStateDirty()
```

<a id="sym-25232"></a>

## UPaperTileMapComponent::GetWireframeColor

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 645 · function

```
FLinearColor UPaperTileMapComponent::GetWireframeColor() const
```

AST · строки 645–648

```
647 Возвращает TileMapColor
```

<a id="sym-25233"></a>

## UPaperTileMapComponent::MakeTileMapEditable

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 650 · function

```
void UPaperTileMapComponent::MakeTileMapEditable()
```

AST · строки 650–656

```
652 Если ((TileMap != nullptr) && !OwnsTileMap())
654   Вызывает SetTileMap(TileMap->CloneTileMap(this))
```

<a id="sym-25234"></a>

## UPaperTileMapComponent::GetRenderingStats

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 659 · function

```
void UPaperTileMapComponent::GetRenderingStats(int32 & OutNumTriangles,int32 & OutNumBatches) const
```

AST · строки 659–663

```
661 Записывает в OutNumBatches значение NumBatches
662 Записывает в OutNumTriangles значение NumTriangles
```

<a id="sym-25235"></a>

## UPaperTileMapComponent::GetTileCornerPosition

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 666 · function

```
FVector UPaperTileMapComponent::GetTileCornerPosition(int32 TileX,int32 TileY,int32 LayerIndex,bool bWorldSpace) const
```

AST · строки 666–680

```
668 Объявляет — FVector Result(ForceInitToZero);
670 Если (TileMap != nullptr)
672   Записывает в Result значение TileMap->GetTilePositionInLocalSpace(TileX, TileY, LayerIndex)
675 Если (bWorldSpace)
677   Записывает в Result значение GetComponentTransform().TransformPosition(Result)
679 Возвращает Result
```

<a id="sym-25236"></a>

## UPaperTileMapComponent::GetTileCenterPosition

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 682 · function

```
FVector UPaperTileMapComponent::GetTileCenterPosition(int32 TileX,int32 TileY,int32 LayerIndex,bool bWorldSpace) const
```

AST · строки 682–696

```
684 Объявляет — FVector Result(ForceInitToZero);
686 Если (TileMap != nullptr)
688   Записывает в Result значение TileMap->GetTileCenterInLocalSpace(TileX, TileY, LayerIndex)
691 Если (bWorldSpace)
693   Записывает в Result значение GetComponentTransform().TransformPosition(Result)
695 Возвращает Result
```

<a id="sym-25237"></a>

## UPaperTileMapComponent::GetTilePolygon

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 698 · function

```
void UPaperTileMapComponent::GetTilePolygon(int32 TileX,int32 TileY,TArray<FVector> & Points,int32 LayerIndex,bool bWorldSpace) const
```

AST · строки 698–715

```
700 Вызывает Points.Reset()
702 Если (TileMap != nullptr)
704   Вызывает TileMap->GetTilePolygon(TileX, TileY, LayerIndex, /*out*/ Points)
707 Если (bWorldSpace)
709   Объявляет — const FTransform& ComponentTransform = GetComponentTransform();
710   Перебор — for (FVector& Point : Points)
712     Записывает в Point значение ComponentTransform.TransformPosition(Point)
```

<a id="sym-25238"></a>

## UPaperTileMapComponent::SetDefaultCollisionThickness

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 717 · function

```
void UPaperTileMapComponent::SetDefaultCollisionThickness(float Thickness,bool bRebuildCollision)
```

AST · строки 717–728

```
719 Если (OwnsTileMap())
721   Вызывает TileMap->SetCollisionThickness(Thickness)
723   Если (bRebuildCollision)
725     Вызывает RebuildCollision()
```

<a id="sym-25239"></a>

## UPaperTileMapComponent::SetLayerCollision

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 730 · function

```
void UPaperTileMapComponent::SetLayerCollision(int32 Layer,bool bHasCollision,bool bOverrideThickness,float CustomThickness,bool bOverrideOffset,float CustomOffset,bool bRebuildCollision)
```

AST · строки 730–752

```
732 Если (OwnsTileMap())
734   Если (TileMap->TileLayers.IsValidIndex(Layer))
736     Объявляет — UPaperTileLayer* TileLayer = TileMap->TileLayers[Layer];
738     Вызывает TileLayer->SetLayerCollides(bHasCollision)
739     Вызывает TileLayer->SetLayerCollisionThickness(bOverrideThickness, CustomThickness)
740     Вызывает TileLayer->SetLayerCollisionOffset(bOverrideOffset, CustomThickness)
742     Если (bRebuildCollision)
744       Вызывает RebuildCollision()
747   Иначе
749     Вызывает UE_LOGF(LogPaper2D, Warning, "Invalid layer index %d for %ls", Layer, *GetPathNameSafe(TileMap))
```

<a id="sym-25240"></a>

## UPaperTileMapComponent::RebuildCollision

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapComponent.cpp, строка 754 · function

```
void UPaperTileMapComponent::RebuildCollision()
```

AST · строки 754–763

```
756 Если (OwnsTileMap())
758   Вызывает TileMap->RebuildCollision()
761 Вызывает RecreatePhysicsState()
762 Вызывает UpdateBounds()
```

<a id="sym-25241"></a>

## FPaperTileMapRenderSceneProxy::FPaperTileMapRenderSceneProxy

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapRenderSceneProxy.cpp, строка 21 · function

```
FPaperTileMapRenderSceneProxy::FPaperTileMapRenderSceneProxy(const UPaperTileMapComponent * InComponent)
```

AST · строки 21–47

```
22 Инициализирует — : FPaperRenderSceneProxy(InComponent) #if WITH_EDITOR , bShowPerTileGridWhenSelected(false) , bShowPerTileGridWhenUnselected(false) , bShowPerLayerGridWhenSelected(false) , bShowPerLayerGridWhenUnselected(false) , bShowOutlineWhenUnselected(false) #endif , TileMap(nullptr) , OnlyLayerIndex(InComponent->bUseSingleLayer ? InComponent->UseSingleLayerIndex : INDEX_NONE) , WireDepthBias(0.0001f)
34 Вызывает check(InComponent)
36 Вызывает SetWireframeColor(InComponent->GetWireframeColor())
37 Записывает в TileMap значение InComponent->TileMap
38 Записывает в MaterialRelevance значение InComponent->GetMaterialRelevance(GetScene().GetShaderPlatform())
40 Ветка препроцессора — #if WITH_EDITORONLY_DATA
41   Записывает в bShowPerTileGridWhenSelected значение InComponent->bShowPerTileGridWhenSelected
42   Записывает в bShowPerTileGridWhenUnselected значение InComponent->bShowPerTileGridWhenUnselected
43   Записывает в bShowPerLayerGridWhenSelected значение InComponent->bShowPerLayerGridWhenSelected
44   Записывает в bShowPerLayerGridWhenUnselected значение InComponent->bShowPerLayerGridWhenUnselected
45   Записывает в bShowOutlineWhenUnselected значение InComponent->bShowOutlineWhenUnselected
```

<a id="sym-25242"></a>

## FPaperTileMapRenderSceneProxy::GetTypeHash

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapRenderSceneProxy.cpp, строка 49 · function

```
SIZE_T FPaperTileMapRenderSceneProxy::GetTypeHash() const
```

AST · строки 49–53

```
51 Объявляет — static size_t UniquePointer;
52 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-25243"></a>

## FPaperTileMapRenderSceneProxy::CreateTileMapProxy

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapRenderSceneProxy.cpp, строка 55 · function

```
FPaperTileMapRenderSceneProxy * FPaperTileMapRenderSceneProxy::CreateTileMapProxy(const UPaperTileMapComponent * InComponent,TArray<FSpriteRenderSection> * & OutSections,TArray<FDynamicMeshVertex> * & OutVertices)
```

AST · строки 55–63

```
57 Объявляет — FPaperTileMapRenderSceneProxy* NewProxy = new FPaperTileMapRenderSceneProxy(InComponent);
59 Записывает в OutVertices значение &(NewProxy->Vertices)
60 Записывает в OutSections значение &(NewProxy->BatchedSections)
62 Возвращает NewProxy
```

<a id="sym-25244"></a>

## FPaperTileMapRenderSceneProxy::FinishConstruction_GameThread

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapRenderSceneProxy.cpp, строка 65 · function

```
void FPaperTileMapRenderSceneProxy::FinishConstruction_GameThread()
```

AST · строки 65–67

```
66 Пустое тело функции.
```

<a id="sym-25245"></a>

## FPaperTileMapRenderSceneProxy::DrawBoundsForLayer

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapRenderSceneProxy.cpp, строка 69 · function

```
void FPaperTileMapRenderSceneProxy::DrawBoundsForLayer(FPrimitiveDrawInterface * PDI,const FLinearColor & Color,int32 LayerIndex) const
```

AST · строки 69–81

```
71 Объявляет — const FMatrix& LocalToWorldMat = GetLocalToWorld();
72 Объявляет — const FVector TL(LocalToWorldMat.TransformPosition(TileMap->GetTilePositionInLocalSpace(0, 0, LayerIndex)));
73 Объявляет — const FVector TR(LocalToWorldMat.TransformPosition(TileMap->GetTilePositionInLocalSpace(TileMap->MapWidth, 0, LayerIndex)));
74 Объявляет — const FVector BL(LocalToWorldMat.TransformPosition(TileMap->GetTilePositionInLocalSpace(0, TileMap->MapHeight, LayerIndex)));
75 Объявляет — const FVector BR(LocalToWorldMat.TransformPosition(TileMap->GetTilePositionInLocalSpace(TileMap->MapWidth, TileMap->MapHeight, LayerIndex)));
77 Вызывает PDI->DrawLine(TL, TR, Color, SDPG_Foreground, 0.0f, WireDepthBias)
78 Вызывает PDI->DrawLine(TR, BR, Color, SDPG_Foreground, 0.0f, WireDepthBias)
79 Вызывает PDI->DrawLine(BR, BL, Color, SDPG_Foreground, 0.0f, WireDepthBias)
80 Вызывает PDI->DrawLine(BL, TL, Color, SDPG_Foreground, 0.0f, WireDepthBias)
```

<a id="sym-25246"></a>

## FPaperTileMapRenderSceneProxy::DrawNormalGridLines

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapRenderSceneProxy.cpp, строка 83 · function

```
void FPaperTileMapRenderSceneProxy::DrawNormalGridLines(FPrimitiveDrawInterface * PDI,const FLinearColor & PerTileColor,const FLinearColor & MultiTileColor,int32 MultiTileGridWidth,int32 MultiTileGridHeight,int32 MultiTileGridOffsetX,int32 MultiTileGridOffsetY,int32 LayerIndex) const
```

AST · строки 83–130

```
85 Объявляет — FLinearColor Color = PerTileColor;
86 Объявляет — const FMatrix& LocalToWorldMat = GetLocalToWorld();
87 Объявляет — const uint8 DPG = SDPG_Foreground;
90 Цикл — for (int32 Y = 0; Y <= TileMap->MapHeight; ++Y)
92   Объявляет — int32 X = 0;
93   Объявляет — const FVector Start(TileMap->GetTilePositionInLocalSpace(X, Y, LayerIndex));
95   Записывает в X значение TileMap->MapWidth
96   Объявляет — const FVector End(TileMap->GetTilePositionInLocalSpace(X, Y, LayerIndex));
98   Если (MultiTileGridHeight > 0 && int32(Y - MultiTileGridOffsetY) % int32(MultiTileGridHeight) == 0)
100     Записывает в Color значение MultiTileColor
102   Иначе
104     Записывает в Color значение PerTileColor
107   Вызывает PDI->DrawLine(LocalToWorldMat.TransformPosition(Start), LocalToWorldMat.TransformPosition(End), Color, DPG, 0.0f, WireDepthBias)
111 Цикл — for (int32 X = 0; X <= TileMap->MapWidth; ++X)
113   Объявляет — int32 Y = 0;
114   Объявляет — const FVector Start(TileMap->GetTilePositionInLocalSpace(X, Y, LayerIndex));
116   Записывает в Y значение TileMap->MapHeight
117   Объявляет — const FVector End(TileMap->GetTilePositionInLocalSpace(X, Y, LayerIndex));
119   Если (MultiTileGridWidth > 0 && int32(X - MultiTileGridOffsetX) % int32(MultiTileGridWidth) == 0)
121     Записывает в Color значение MultiTileColor
123   Иначе
125     Записывает в Color значение PerTileColor
128   Вызывает PDI->DrawLine(LocalToWorldMat.TransformPosition(Start), LocalToWorldMat.TransformPosition(End), Color, DPG, 0.0f, WireDepthBias)
```

<a id="sym-25247"></a>

## FPaperTileMapRenderSceneProxy::DrawStaggeredGridLines

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapRenderSceneProxy.cpp, строка 132 · function

```
void FPaperTileMapRenderSceneProxy::DrawStaggeredGridLines(FPrimitiveDrawInterface * PDI,const FLinearColor & PerTileColor,const FLinearColor & MultiTileColor,int32 MultiTileGridWidth,int32 MultiTileGridHeight,int32 MultiTileGridOffsetX,int32 MultiTileGridOffsetY,int32 LayerIndex) const
```

AST · строки 132–237

```
134 Объявляет — FLinearColor Color = PerTileColor;
135 Объявляет — TArray<FVector> Poly;
136 Вызывает Poly.Empty(4)
138 Объявляет — const FMatrix& LocalToWorldMat = GetLocalToWorld();
139 Объявляет — const uint8 DPG = SDPG_Foreground;
141 Объявляет — FVector CornerPosition;
142 Объявляет — FVector OffsetYFactor;
143 Объявляет — FVector StepX;
144 Объявляет — FVector StepY;
146 Вызывает TileMap->GetTileToLocalParameters(/*out*/ CornerPosition, /*out*/ StepX, /*out*/ StepY, /*out*/ OffsetYFactor)
148 Объявляет — const FVector PartialZ = (TileMap->SeparationPerLayer * LayerIndex) * PaperAxisZ;
149 Объявляет — const FVector TotalOffset = CornerPosition + PartialZ;
151 Объявляет — const bool bStaggerEven = false;
153 Объявляет — const FVector TopCenterStart = TotalOffset + StepX * 0.5f + (StepX * -0.5f) + StepY;
154 Цикл — for (int32 X = 0-((TileMap->MapHeight+1)/2); X < TileMap->MapWidth; ++X)
156   Объявляет — int32 XTop = FMath::Max(X, 0);
157   Объявляет — int32 YTop = FMath::Max(-2 * X, 0);
159   Если (X < 0)
161     Операция — XTop--
162     Операция — YTop--
166   Вызывает Poly.Reset()
167   Вызывает TileMap->GetTilePolygon(XTop, YTop, LayerIndex, Poly)
168   Объявляет — const FVector LSA = Poly[0];
171   Объявляет — int32 YBottom = TileMap->MapHeight - 1;
172   Объявляет — int32 XBottom = X + (TileMap->MapHeight + 1) / 2;
173   Объявляет — const int32 XExcess = FMath::Max(XBottom - TileMap->MapWidth, 0);
174   Обновляет XBottom операцией -= с XExcess
175   Обновляет YBottom операцией -= с XExcess * 2
177   Если (XBottom == TileMap->MapWidth)
179     Обновляет YBottom операцией -= с ((TileMap->MapHeight & 1) != 0) ? 0 : 1
183   Вызывает Poly.Reset()
184   Вызывает TileMap->GetTilePolygon(XBottom, YBottom, LayerIndex, Poly)
185   Объявляет — const FVector LSB = Poly[2];
187   Если (MultiTileGridHeight > 0 && int32(X - MultiTileGridOffsetY) % int32(MultiTileGridHeight) == 0)
189     Записывает в Color значение MultiTileColor
191   Иначе
193     Записывает в Color значение PerTileColor
196   Вызывает PDI->DrawLine(LocalToWorldMat.TransformPosition(LSA), LocalToWorldMat.TransformPosition(LSB), Color, DPG, 0.0f, WireDepthBias)
199 Цикл — for (int32 X = 0; X < TileMap->MapWidth + ((TileMap->MapHeight + 1) / 2) + 1; ++X)
201   Объявляет — const int32 XTop = FMath::Min(X, TileMap->MapWidth);
202   Объявляет — const int32 YTop = FMath::Max(2 * (X - TileMap->MapWidth), 0);
205   Вызывает Poly.Reset()
206   Вызывает TileMap->GetTilePolygon(XTop, YTop, LayerIndex, Poly)
207   Объявляет — const FVector LSA = Poly[0];
210   Объявляет — int32 YBottom = TileMap->MapHeight;
211   Объявляет — int32 XBottom = X - ((TileMap->MapHeight+1) / 2);
212   Объявляет — const int32 XExcess = FMath::Max(-XBottom, 0);
213   Обновляет XBottom операцией += с XExcess
214   Обновляет YBottom операцией -= с XExcess * 2
216   Если (XExcess > 0)
218     Обновляет YBottom операцией += с (TileMap->MapHeight & 1)
222   Вызывает Poly.Reset()
223   Вызывает TileMap->GetTilePolygon(XBottom, YBottom, LayerIndex, Poly)
224   Объявляет — const FVector LSB = Poly[3];
226   Если (MultiTileGridWidth > 0 && int32(X - MultiTileGridOffsetX) % int32(MultiTileGridWidth) == 0)
228     Записывает в Color значение MultiTileColor
230   Иначе
232     Записывает в Color значение PerTileColor
235   Вызывает PDI->DrawLine(LocalToWorldMat.TransformPosition(LSA), LocalToWorldMat.TransformPosition(LSB), Color, DPG, 0.0f, WireDepthBias)
```

<a id="sym-25248"></a>

## FPaperTileMapRenderSceneProxy::DrawHexagonalGridLines

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapRenderSceneProxy.cpp, строка 239 · function

```
void FPaperTileMapRenderSceneProxy::DrawHexagonalGridLines(FPrimitiveDrawInterface * PDI,const FLinearColor & PerTileColor,const FLinearColor & MultiTileColor,int32 MultiTileGridWidth,int32 MultiTileGridHeight,int32 MultiTileGridOffsetX,int32 MultiTileGridOffsetY,int32 LayerIndex) const
```

AST · строки 239–264

```
241 Объявляет — FLinearColor Color = FLinearColor::White;
243 Объявляет — const FMatrix& LocalToWorldMat = GetLocalToWorld();
244 Объявляет — const uint8 DPG = SDPG_Foreground;
246 Объявляет — TArray<FVector> Poly;
247 Вызывает Poly.Empty(6)
248 Цикл — for (int32 Y = 0; Y < TileMap->MapHeight; ++Y)
250   Цикл — for (int32 X = 0; X < TileMap->MapWidth; ++X)
252     Вызывает Poly.Reset()
253     Вызывает TileMap->GetTilePolygon(X, Y, LayerIndex, Poly)
255     Объявляет — FVector LastVertexWS = LocalToWorldMat.TransformPosition(Poly[5]);
256     Цикл — for (int32 VI = 0; VI < Poly.Num(); ++VI)
258       Объявляет — FVector ThisVertexWS = LocalToWorldMat.TransformPosition(Poly[VI]);
259       Вызывает PDI->DrawLine(LastVertexWS, ThisVertexWS, Color, DPG, 0.0f, WireDepthBias)
260       Записывает в LastVertexWS значение ThisVertexWS
```

<a id="sym-25249"></a>

## FPaperTileMapRenderSceneProxy::GetDynamicMeshElements

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapRenderSceneProxy.cpp, строка 266 · function

```
void FPaperTileMapRenderSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 266–442

```
268 Вызывает SCOPE_CYCLE_COUNTER(STAT_TileMap_GetDynamicMeshElements)
270 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
272   Вызывает SCOPE_CYCLE_COUNTER(STAT_TileMap_EditorWireDrawing)
274   Если (VisibilityMap & (1 << ViewIndex))
276     Объявляет — const FSceneView* View = Views[ViewIndex];
277     Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
281     Если (TileMap != nullptr)
283       Если ((View->Family->EngineShowFlags.Collision /*@TODO: && bIsCollisionEnabled*/) && AllowDebugViewmodes())
285         Если (UBodySetup* BodySetup = TileMap->BodySetup)
287           Если (FMath::Abs(GetLocalToWorld().Determinant()) < SMALL_NUMBER)
293           Иначе
296             Объявляет — const UMaterial* LevelColorationMaterial = View->Family->EngineShowFlags.Lighting ? GEngine->ShadedLevelColorationLitMaterial : GEngine->ShadedLevelColorationUnlitMaterial;
299             Объявляет — auto CollisionMaterialInstance = new FColoredMaterialRenderProxy( LevelColorationMaterial->GetRenderProxy(), GetWireframeColor() );
307             Объявляет — FTransform GeomTransform(GetLocalToWorld());
310             Объявляет — bool bDrawWireSelected = IsSelected();
311             Если (View->Family->EngineShowFlags.Collision)
313               Записывает в bDrawWireSelected значение true
317             Объявляет — FColor CollisionColor = FColor(157, 149, 223, 255);
319             Объявляет — const bool bPerHullColor = false;
320             Объявляет — const bool bDrawSimpleSolid = false;
321             Вызывает BodySetup->AggGeom.GetAggGeom(GeomTransform, GetSelectionColor(CollisionColor, bDrawWireSelected, IsHovered()).ToFColor(true), CollisionMaterialInstance, bPerHullColor, bDrawSimpleSolid, AlwaysHasVelocity(), ViewIndex, Collector)
327       Вызывает RenderBounds(PDI, View->Family->EngineShowFlags, GetBounds(), IsSelected())
329       Ветка препроцессора — #if WITH_EDITOR
330         Объявляет — const bool bShowAsSelected = IsSelected();
331         Объявляет — const bool bEffectivelySelected = bShowAsSelected || IsHovered();
333         Объявляет — const uint8 DPG = SDPG_Foreground;
337         Если (bEffectivelySelected)
339           Объявляет — const int32 SelectedLayerIndex = (OnlyLayerIndex != INDEX_NONE) ? OnlyLayerIndex : TileMap->SelectedLayerIndex;
342           Объявляет — const FLinearColor OverrideColor = GetSelectionColor(FLinearColor::White, bShowAsSelected, IsHovered(), /*bUseOverlayIntensity=*/ false);
344           Если (bShowPerLayerGridWhenSelected)
346             Если (OnlyLayerIndex == INDEX_NONE)
349               Цикл — for (int32 LayerIndex = 0; LayerIndex < TileMap->TileLayers.Num(); ++LayerIndex)
351                 Если ((LayerIndex != SelectedLayerIndex) || !bShowPerTileGridWhenSelected)
353                   Вызывает DrawBoundsForLayer(PDI, OverrideColor, LayerIndex)
357             Иначе
357               Если (!bShowPerTileGridWhenSelected)
359                 Вызывает DrawBoundsForLayer(PDI, OverrideColor, OnlyLayerIndex)
363           Если (bShowPerTileGridWhenSelected && (SelectedLayerIndex != INDEX_NONE))
365             Выбор ветви — switch (TileMap->ProjectionMode)
367               Ветка default
368               Ветка ETileMapProjectionMode::Orthogonal
369               Ветка ETileMapProjectionMode::IsometricDiamond
370                 Вызывает DrawNormalGridLines(PDI, OverrideColor, OverrideColor, 0, 0, 0, 0, SelectedLayerIndex)
371                 Выходит из ближайшего цикла или switch — break;
372               Ветка ETileMapProjectionMode::IsometricStaggered
373                 Вызывает DrawStaggeredGridLines(PDI, OverrideColor, OverrideColor, 0, 0, 0, 0, SelectedLayerIndex)
374                 Выходит из ближайшего цикла или switch — break;
375               Ветка ETileMapProjectionMode::HexagonalStaggered
376                 Вызывает DrawHexagonalGridLines(PDI, OverrideColor, OverrideColor, 0, 0, 0, 0, SelectedLayerIndex)
377                 Выходит из ближайшего цикла или switch — break;
381         Иначе
381           Если (View->Family->EngineShowFlags.Grid)
383             Объявляет — const int32 SelectedLayerIndex = (OnlyLayerIndex != INDEX_NONE) ? OnlyLayerIndex : TileMap->SelectedLayerIndex;
385             Если (bShowOutlineWhenUnselected)
388               Вызывает DrawBoundsForLayer(PDI, GetWireframeColor(), /*LayerIndex=*/ (OnlyLayerIndex != INDEX_NONE) ? OnlyLayerIndex : 0)
390             Если (bShowPerLayerGridWhenUnselected)
392               Объявляет — const FLinearColor LayerGridColor = TileMap->LayerGridColor;
394               Если (OnlyLayerIndex == INDEX_NONE)
397                 Цикл — for (int32 LayerIndex = 0; LayerIndex < TileMap->TileLayers.Num(); ++LayerIndex)
399                   Если ((LayerIndex != SelectedLayerIndex) || !bShowPerTileGridWhenUnselected)
401                     Вызывает DrawBoundsForLayer(PDI, LayerGridColor, LayerIndex)
405               Иначе
405                 Если (!bShowPerTileGridWhenUnselected)
407                   Вызывает DrawBoundsForLayer(PDI, LayerGridColor, OnlyLayerIndex)
410             Если (bShowPerTileGridWhenUnselected)
412               Объявляет — const FLinearColor TileGridColor = TileMap->TileGridColor;
413               Объявляет — const FLinearColor MultiTileGridColor = TileMap->MultiTileGridColor;
414               Объявляет — int32 MultiTileGridWidth = TileMap->MultiTileGridWidth;
415               Объявляет — int32 MultiTileGridHeight = TileMap->MultiTileGridHeight;
416               Объявляет — int32 MultiTileGridOffsetX = TileMap->MultiTileGridOffsetX;
417               Объявляет — int32 MultiTileGridOffsetY = TileMap->MultiTileGridOffsetY;
419               Выбор ветви — switch (TileMap->ProjectionMode)
421                 Ветка default
422                 Ветка ETileMapProjectionMode::Orthogonal
423                 Ветка ETileMapProjectionMode::IsometricDiamond
424                   Вызывает DrawNormalGridLines(PDI, TileGridColor, MultiTileGridColor, MultiTileGridWidth, MultiTileGridHeight, MultiTileGridOffsetX, MultiTileGridOffsetY, SelectedLayerIndex)
425                   Выходит из ближайшего цикла или switch — break;
426                 Ветка ETileMapProjectionMode::IsometricStaggered
427                   Вызывает DrawStaggeredGridLines(PDI, TileGridColor, MultiTileGridColor, MultiTileGridWidth, MultiTileGridHeight, MultiTileGridOffsetX, MultiTileGridOffsetY, SelectedLayerIndex)
428                   Выходит из ближайшего цикла или switch — break;
429                 Ветка ETileMapProjectionMode::HexagonalStaggered
430                   Вызывает DrawHexagonalGridLines(PDI, TileGridColor, MultiTileGridColor, MultiTileGridWidth, MultiTileGridHeight, MultiTileGridOffsetX, MultiTileGridOffsetY, SelectedLayerIndex)
431                   Выходит из ближайшего цикла или switch — break;
441 Вызывает FPaperRenderSceneProxy::GetDynamicMeshElements(Views, ViewFamily, VisibilityMap, Collector)
```

<a id="sym-25250"></a>

## FPaperTileMapRenderSceneProxy::GetTypeHash

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapRenderSceneProxy.h, строка 18 · prototype

```
SIZE_T FPaperTileMapRenderSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25242)

<a id="sym-25251"></a>

## FPaperTileMapRenderSceneProxy::GetDynamicMeshElements

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapRenderSceneProxy.h, строка 21 · prototype

```
void FPaperTileMapRenderSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25249)

Комментарий исходника

```
FPrimitiveSceneProxy interface.
```

<a id="sym-25252"></a>

## FPaperTileMapRenderSceneProxy::CreateTileMapProxy

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapRenderSceneProxy.h, строка 25 · prototype

```
FPaperTileMapRenderSceneProxy * FPaperTileMapRenderSceneProxy::CreateTileMapProxy(const UPaperTileMapComponent * InComponent,TArray<FSpriteRenderSection> * & OutSections,TArray<FDynamicMeshVertex> * & OutVertices)
```

[Разбор связанной реализации](symbols-0026.md#sym-25243)

Комментарий исходника

```
Construct a tile map scene proxy
```

<a id="sym-25253"></a>

## FPaperTileMapRenderSceneProxy::FinishConstruction_GameThread

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapRenderSceneProxy.h, строка 28 · prototype

```
void FPaperTileMapRenderSceneProxy::FinishConstruction_GameThread()
```

[Разбор связанной реализации](symbols-0026.md#sym-25244)

Комментарий исходника

```
Call this once the tile map sections/vertices are finished
```

<a id="sym-25254"></a>

## FPaperTileMapRenderSceneProxy::FPaperTileMapRenderSceneProxy

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapRenderSceneProxy.h, строка 31 · prototype

```
FPaperTileMapRenderSceneProxy::FPaperTileMapRenderSceneProxy(const UPaperTileMapComponent * InComponent)
```

[Разбор связанной реализации](symbols-0026.md#sym-25241)

<a id="sym-25255"></a>

## FPaperTileMapRenderSceneProxy::DrawBoundsForLayer

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapRenderSceneProxy.h, строка 33 · prototype

```
void FPaperTileMapRenderSceneProxy::DrawBoundsForLayer(FPrimitiveDrawInterface * PDI,const FLinearColor & Color,int32 LayerIndex) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25245)

<a id="sym-25256"></a>

## FPaperTileMapRenderSceneProxy::DrawNormalGridLines

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapRenderSceneProxy.h, строка 34 · prototype

```
void FPaperTileMapRenderSceneProxy::DrawNormalGridLines(FPrimitiveDrawInterface * PDI,const FLinearColor & PerTileColor,const FLinearColor & MultiTileColor,int32 MultiTileGridWidth,int32 MultiTileGridHeight,int32 MultiTileGridOffsetX,int32 MultiTileGridOffsetY,int32 LayerIndex) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25246)

<a id="sym-25257"></a>

## FPaperTileMapRenderSceneProxy::DrawStaggeredGridLines

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapRenderSceneProxy.h, строка 35 · prototype

```
void FPaperTileMapRenderSceneProxy::DrawStaggeredGridLines(FPrimitiveDrawInterface * PDI,const FLinearColor & PerTileColor,const FLinearColor & MultiTileColor,int32 MultiTileGridWidth,int32 MultiTileGridHeight,int32 MultiTileGridOffsetX,int32 MultiTileGridOffsetY,int32 LayerIndex) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25247)

<a id="sym-25258"></a>

## FPaperTileMapRenderSceneProxy::DrawHexagonalGridLines

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileMapRenderSceneProxy.h, строка 36 · prototype

```
void FPaperTileMapRenderSceneProxy::DrawHexagonalGridLines(FPrimitiveDrawInterface * PDI,const FLinearColor & PerTileColor,const FLinearColor & MultiTileColor,int32 MultiTileGridWidth,int32 MultiTileGridHeight,int32 MultiTileGridOffsetX,int32 MultiTileGridOffsetY,int32 LayerIndex) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25248)

<a id="sym-25259"></a>

## UPaperTileSet::UPaperTileSet

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileSet.cpp, строка 11 · function

```
UPaperTileSet::UPaperTileSet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–21

```
12 Инициализирует — : Super(ObjectInitializer) , TileSize(32, 32)
15 Записывает в TileWidth_DEPRECATED значение 32
16 Записывает в TileHeight_DEPRECATED значение 32
18 Ветка препроцессора — #if WITH_EDITORONLY_DATA
19   Записывает в BackgroundColor значение FColor(0, 0, 127)
```

<a id="sym-25260"></a>

## UPaperTileSet::GetTileCount

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileSet.cpp, строка 23 · function

```
int32 UPaperTileSet::GetTileCount() const
```

AST · строки 23–43

```
25 Если (TileSheet != nullptr)
27   Вызывает checkSlow((TileSize.X > 0) && (TileSize.Y > 0))
28   Объявляет — const FIntPoint TextureSize = TileSheet->GetImportedSize();
29   Объявляет — const int32 TextureWidth = TextureSize.X;
30   Объявляет — const int32 TextureHeight = TextureSize.Y;
32   Объявляет — const FIntPoint SumMargin = BorderMargin.GetDesiredSize();
34   Объявляет — const int32 CellsX = (TextureWidth - SumMargin.X + PerTileSpacing.X) / (TileSize.X + PerTileSpacing.X);
35   Объявляет — const int32 CellsY = (TextureHeight - SumMargin.Y + PerTileSpacing.Y) / (TileSize.Y + PerTileSpacing.Y);
37   Возвращает CellsX * CellsY
39 Иначе
41   Возвращает 0
```

<a id="sym-25261"></a>

## UPaperTileSet::GetTileCountX

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileSet.cpp, строка 45 · function

```
int32 UPaperTileSet::GetTileCountX() const
```

AST · строки 45–58

```
47 Если (TileSheet != nullptr)
49   Вызывает checkSlow(TileSize.X > 0)
50   Объявляет — const int32 TextureWidth = TileSheet->GetImportedSize().X;
51   Объявляет — const int32 CellsX = (TextureWidth - (BorderMargin.Left + BorderMargin.Right) + PerTileSpacing.X) / (TileSize.X + PerTileSpacing.X);
52   Возвращает CellsX
54 Иначе
56   Возвращает 0
```

<a id="sym-25262"></a>

## UPaperTileSet::GetTileCountY

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileSet.cpp, строка 60 · function

```
int32 UPaperTileSet::GetTileCountY() const
```

AST · строки 60–73

```
62 Если (TileSheet != nullptr)
64   Вызывает checkSlow(TileSize.Y > 0)
65   Объявляет — const int32 TextureHeight = TileSheet->GetImportedSize().Y;
66   Объявляет — const int32 CellsY = (TextureHeight - (BorderMargin.Top + BorderMargin.Bottom) + PerTileSpacing.Y) / (TileSize.Y + PerTileSpacing.Y);
67   Возвращает CellsY
69 Иначе
71   Возвращает 0
```

<a id="sym-25263"></a>

## UPaperTileSet::GetMutableTileMetadata

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileSet.cpp, строка 75 · function

```
FPaperTileMetadata * UPaperTileSet::GetMutableTileMetadata(int32 TileIndex)
```

AST · строки 75–85

```
77 Если (PerTileData.IsValidIndex(TileIndex))
79   Возвращает &(PerTileData[TileIndex])
81 Иначе
83   Возвращает nullptr
```

<a id="sym-25264"></a>

## UPaperTileSet::GetTileMetadata

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileSet.cpp, строка 87 · function

```
const FPaperTileMetadata * UPaperTileSet::GetTileMetadata(int32 TileIndex) const
```

AST · строки 87–97

```
89 Если (PerTileData.IsValidIndex(TileIndex))
91   Возвращает &(PerTileData[TileIndex])
93 Иначе
95   Возвращает nullptr
```

<a id="sym-25265"></a>

## UPaperTileSet::GetTileUV

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileSet.cpp, строка 99 · function

```
bool UPaperTileSet::GetTileUV(int32 TileIndex,FVector2D & Out_TileUV) const
```

AST · строки 99–116

```
101 Объявляет — const int32 NumCells = GetTileCount();
103 Если ((TileIndex < 0) || (TileIndex >= NumCells))
105   Возвращает false
107 Иначе
109   Объявляет — const int32 CellsX = GetTileCountX();
111   Объявляет — const FIntPoint XY(TileIndex % CellsX, TileIndex / CellsX);
113   Записывает в Out_TileUV значение GetTileUVFromTileXY(XY)
114   Возвращает true
```

<a id="sym-25266"></a>

## UPaperTileSet::GetTileUVFromTileXY

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileSet.cpp, строка 118 · function

```
FIntPoint UPaperTileSet::GetTileUVFromTileXY(const FIntPoint & TileXY) const
```

AST · строки 118–121

```
120 Возвращает FIntPoint(TileXY.X * (TileSize.X + PerTileSpacing.X) + BorderMargin.Left, TileXY.Y * (TileSize.Y + PerTileSpacing.Y) + BorderMargin.Top)
```

<a id="sym-25267"></a>

## UPaperTileSet::GetTileXYFromTextureUV

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileSet.cpp, строка 123 · function

```
FIntPoint UPaperTileSet::GetTileXYFromTextureUV(const FVector2D & TextureUV,bool bRoundUp) const
```

AST · строки 123–132

```
125 Объявляет — const float DividendX = TextureUV.X - BorderMargin.Left;
126 Объявляет — const float DividendY = TextureUV.Y - BorderMargin.Top;
127 Объявляет — const int32 DivisorX = TileSize.X + PerTileSpacing.X;
128 Объявляет — const int32 DivisorY = TileSize.Y + PerTileSpacing.Y;
129 Объявляет — const int32 X = bRoundUp ? FMath::DivideAndRoundUp<int32>(FMath::CeilToInt(DividendX), DivisorX) : FMath::DivideAndRoundDown<int32>(DividendX, DivisorX);
130 Объявляет — const int32 Y = bRoundUp ? FMath::DivideAndRoundUp<int32>(FMath::CeilToInt(DividendY), DivisorY) : FMath::DivideAndRoundDown<int32>(DividendY, DivisorY);
131 Возвращает FIntPoint(X, Y)
```

<a id="sym-25268"></a>

## UPaperTileSet::AddTerrainDescription

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileSet.cpp, строка 134 · function

```
bool UPaperTileSet::AddTerrainDescription(FPaperTileSetTerrain NewTerrain)
```

AST · строки 134–145

```
136 Если (Terrains.Num() < 254)
138   Вызывает Terrains.Add(NewTerrain)
139   Возвращает true
141 Иначе
143   Возвращает false
```

<a id="sym-25269"></a>

## UPaperTileSet::GetTerrainMembership

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileSet.cpp, строка 147 · function

```
int32 UPaperTileSet::GetTerrainMembership(const FPaperTileInfo & TileInfo) const
```

AST · строки 147–150

```
149 Возвращает INDEX_NONE
```

<a id="sym-25270"></a>

## UPaperTileSet::Serialize

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileSet.cpp, строка 152 · function

```
void UPaperTileSet::Serialize(FArchive & Ar)
```

AST · строки 152–157

```
154 Вызывает Super::Serialize(Ar)
156 Вызывает Ar.UsingCustomVersion(FPaperCustomVersion::GUID)
```

<a id="sym-25271"></a>

## UPaperTileSet::PostLoad

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileSet.cpp, строка 159 · function

```
void UPaperTileSet::PostLoad()
```

AST · строки 159–180

```
161 Объявляет — const int32 PaperVer = GetLinkerCustomVersion(FPaperCustomVersion::GUID);
163 Если (PaperVer < FPaperCustomVersion::AllowNonUniformPaddingInTileSets)
165   Записывает в BorderMargin значение FIntMargin(Margin_DEPRECATED)
166   Записывает в PerTileSpacing значение FIntPoint(Spacing_DEPRECATED, Spacing_DEPRECATED)
167   Записывает в TileSize значение FIntPoint(TileWidth_DEPRECATED, TileHeight_DEPRECATED)
170 Если (TileSheet != nullptr)
172   Вызывает TileSheet->ConditionalPostLoad()
174   Записывает в WidthInTiles значение GetTileCountX()
175   Записывает в HeightInTiles значение GetTileCountY()
176   Вызывает ReallocateAndCopyTileData()
179 Вызывает Super::PostLoad()
```

<a id="sym-25272"></a>

## UPaperTileSet::PostEditChangeProperty

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileSet.cpp, строка 188 · function

```
void UPaperTileSet::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 188–214

```
190 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
192 Записывает в BorderMargin.Left значение FMath::Max<int32>(BorderMargin.Left, 0)
193 Записывает в BorderMargin.Right значение FMath::Max<int32>(BorderMargin.Right, 0)
194 Записывает в BorderMargin.Top значение FMath::Max<int32>(BorderMargin.Top, 0)
195 Записывает в BorderMargin.Bottom значение FMath::Max<int32>(BorderMargin.Bottom, 0)
196 Записывает в PerTileSpacing.X значение FMath::Max<int32>(PerTileSpacing.X, 0)
197 Записывает в PerTileSpacing.Y значение FMath::Max<int32>(PerTileSpacing.Y, 0)
199 Записывает в TileSize.X значение FMath::Max<int32>(TileSize.X, 1)
200 Записывает в TileSize.Y значение FMath::Max<int32>(TileSize.Y, 1)
202 Записывает в WidthInTiles значение GetTileCountX()
203 Записывает в HeightInTiles значение GetTileCountY()
204 Вызывает ReallocateAndCopyTileData()
207 Если ((PropertyChangedEvent.ChangeType & EPropertyChangeType::Interactive) == 0)
210   Объявляет — TComponentReregisterContext<UPaperTileMapComponent> ReregisterAllTileMaps;
213 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-25273"></a>

## UPaperTileSet::DestructiveAllocateTileData

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileSet.cpp, строка 217 · function

```
void UPaperTileSet::DestructiveAllocateTileData(int32 NewWidth,int32 NewHeight)
```

AST · строки 217–228

```
219 Объявляет — const int32 NumCells = NewWidth * NewHeight;
220 Вызывает PerTileData.Empty(NumCells)
221 Цикл — for (int32 Index = 0; Index < NumCells; ++Index)
223   Вызывает PerTileData.Add(FPaperTileMetadata())
226 Записывает в AllocatedWidth значение NewWidth
227 Записывает в AllocatedHeight значение NewHeight
```

<a id="sym-25274"></a>

## UPaperTileSet::ReallocateAndCopyTileData

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileSet.cpp, строка 230 · function

```
void UPaperTileSet::ReallocateAndCopyTileData()
```

AST · строки 230–256

```
232 Если ((AllocatedWidth == WidthInTiles) && (AllocatedHeight == HeightInTiles))
234   Завершает вызов без значения
237 Объявляет — const int32 SavedWidth = AllocatedWidth;
238 Объявляет — const int32 SavedHeight = AllocatedHeight;
239 Объявляет — TArray<FPaperTileMetadata> SavedDesignedMap(PerTileData);
241 Вызывает DestructiveAllocateTileData(WidthInTiles, HeightInTiles)
243 Объявляет — const int32 CopyWidth = FMath::Min<int32>(WidthInTiles, SavedWidth);
244 Объявляет — const int32 CopyHeight = FMath::Min<int32>(HeightInTiles, SavedHeight);
246 Цикл — for (int32 Y = 0; Y < CopyHeight; ++Y)
248   Цикл — for (int32 X = 0; X < CopyWidth; ++X)
250     Объявляет — const int32 SrcIndex = Y*SavedWidth + X;
251     Объявляет — const int32 DstIndex = Y*WidthInTiles + X;
253     Записывает в PerTileData[DstIndex] значение SavedDesignedMap[SrcIndex]
```

<a id="sym-25275"></a>

## UPaperTileSet::GetTileUserData

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperTileSet.cpp, строка 258 · function

```
FName UPaperTileSet::GetTileUserData(int32 TileIndex) const
```

AST · строки 258–268

```
260 Если (const FPaperTileMetadata* Metadata = GetTileMetadata(TileIndex))
262   Возвращает Metadata->UserDataName
264 Иначе
266   Возвращает NAME_None
```

<a id="sym-25276"></a>

## UMaterialExpressionSpriteTextureSampler::UMaterialExpressionSpriteTextureSampler

Plugins/2D/Paper2D/Source/Paper2D/Private/Rendering/MaterialExpressionSpriteTextureSampler.cpp, строка 12 · function

```
UMaterialExpressionSpriteTextureSampler::UMaterialExpressionSpriteTextureSampler(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–18

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в ParameterName значение TEXT("SpriteTexture")
16 Записывает в bSampleAdditionalTextures значение false
17 Записывает в AdditionalSlotIndex значение 0
```

<a id="sym-25277"></a>

## UMaterialExpressionSpriteTextureSampler::GetCaption

Plugins/2D/Paper2D/Source/Paper2D/Private/Rendering/MaterialExpressionSpriteTextureSampler.cpp, строка 21 · function

```
void UMaterialExpressionSpriteTextureSampler::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 21–41

```
23 Вызывает OutCaptions.Add(TEXT("Paper2D Sprite"))
25 Если (!SlotDisplayName.IsEmpty())
27   Вызывает OutCaptions.Add(SlotDisplayName.ToString())
30 Если (bSampleAdditionalTextures)
32   Объявляет — FNumberFormattingOptions NoCommas;
33   Записывает в NoCommas.UseGrouping значение false
34   Объявляет — const FText SlotDesc = FText::Format(LOCTEXT("SpriteSamplerTitle_AdditionalSlot", "Additional Texture #{0}"), FText::AsNumber(AdditionalSlotIndex, &NoCommas));
35   Вызывает OutCaptions.Add(SlotDesc.ToString())
37 Иначе
39   Вызывает OutCaptions.Add(LOCTEXT("SpriteSamplerTitle_BasicSlot", "Source Texture").ToString())
```

<a id="sym-25278"></a>

## UMaterialExpressionSpriteTextureSampler::GetKeywords

Plugins/2D/Paper2D/Source/Paper2D/Private/Rendering/MaterialExpressionSpriteTextureSampler.cpp, строка 43 · function

```
FText UMaterialExpressionSpriteTextureSampler::GetKeywords() const
```

AST · строки 43–50

```
45 Объявляет — FText ParentKeywords = Super::GetKeywords();
47 Объявляет — FFormatNamedArguments Args;
48 Вызывает Args.Add(TEXT("ParentKeywords"), ParentKeywords)
49 Возвращает FText::Format(LOCTEXT("SpriteTextureSamplerKeywords", "{ParentKeywords} Paper2D Sprite"), Args)
```

<a id="sym-25279"></a>

## UMaterialExpressionSpriteTextureSampler::CanRenameNode

Plugins/2D/Paper2D/Source/Paper2D/Private/Rendering/MaterialExpressionSpriteTextureSampler.cpp, строка 52 · function

```
bool UMaterialExpressionSpriteTextureSampler::CanRenameNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–56

```
55 Возвращает false
```

<a id="sym-25280"></a>

## UMaterialExpressionSpriteTextureSampler::GetExpressionToolTip

Plugins/2D/Paper2D/Source/Paper2D/Private/Rendering/MaterialExpressionSpriteTextureSampler.cpp, строка 58 · function

```
void UMaterialExpressionSpriteTextureSampler::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 58–62

```
60 Объявляет — const FText MyTooltip = GetClass()->GetToolTipText(/*bShortTooltip=*/ true);
61 Вызывает OutToolTip.Add(MyTooltip.ToString())
```

<a id="sym-25281"></a>

## UMaterialExpressionSpriteTextureSampler::PostEditChangeProperty

Plugins/2D/Paper2D/Source/Paper2D/Private/Rendering/MaterialExpressionSpriteTextureSampler.cpp, строка 64 · function

```
void UMaterialExpressionSpriteTextureSampler::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 64–80

```
67 Записывает в AdditionalSlotIndex значение FMath::Clamp<int32>(AdditionalSlotIndex, 0, 127)
70 Если (bSampleAdditionalTextures)
72   Записывает в ParameterName значение FName(TEXT("SpriteAdditionalTexture"), AdditionalSlotIndex + 1)
74 Иначе
76   Записывает в ParameterName значение TEXT("SpriteTexture")
79 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-25282"></a>

## APaperTerrainActor::APaperTerrainActor

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainActor.cpp, строка 13 · function

```
APaperTerrainActor::APaperTerrainActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–24

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в DummyRoot значение CreateDefaultSubobject<USceneComponent>(TEXT("RootComponent"))
17 Записывает в SplineComponent значение CreateDefaultSubobject<UPaperTerrainSplineComponent>(TEXT("SplineComponent"))
18 Записывает в RenderComponent значение CreateDefaultSubobject<UPaperTerrainComponent>(TEXT("RenderComponent"))
20 Вызывает SplineComponent->SetupAttachment(DummyRoot)
21 Вызывает RenderComponent->SetupAttachment(DummyRoot)
22 Записывает в RenderComponent->AssociatedSpline значение SplineComponent
23 Записывает в RootComponent значение DummyRoot
```

<a id="sym-25283"></a>

## APaperTerrainActor::GetReferencedContentObjects

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainActor.cpp, строка 27 · function

```
bool APaperTerrainActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

AST · строки 27–36

```
29 Вызывает Super::GetReferencedContentObjects(Objects)
31 Если (RenderComponent->TerrainMaterial != nullptr)
33   Вызывает Objects.Add(RenderComponent->TerrainMaterial)
35 Возвращает true
```

<a id="sym-25284"></a>

## GetSpriteRenderDataBounds2D

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 24 · function

```
FBox2D GetSpriteRenderDataBounds2D(const TArray<FVector4> & Data)
```

AST · строки 24–33

```
26 Объявляет — FBox2D Bounds(ForceInit);
27 Перебор — for (const FVector4& XYUV : Data)
29   Обновляет Bounds операцией += с FVector2D(XYUV.X, XYUV.Y)
32 Возвращает Bounds
```

<a id="sym-25285"></a>

## FTerrainSpriteStamp::FTerrainSpriteStamp

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 38 · function

```
FTerrainSpriteStamp::FTerrainSpriteStamp(const UPaperSprite * InSprite,float InTime,bool bIsEndCap)
```

AST · строки 38–46

```
39 Инициализирует — : Sprite(InSprite) , Time(InTime) , Scale(1.0f) , bCanStretch(!bIsEndCap)
44 Объявляет — const FBox2D Bounds2D = GetSpriteRenderDataBounds2D(InSprite->BakedRenderData);
45 Записывает в NominalWidth значение FMath::Max<float>(Bounds2D.GetSize().X, 1.0f)
```

<a id="sym-25286"></a>

## FTerrainSegment::FTerrainSegment

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 49 · function

```
FTerrainSegment::FTerrainSegment()
```

AST · строки 49–52

```
49 Инициализирует — : Rule(nullptr)
50 Пустое тело функции.
```

<a id="sym-25287"></a>

## FTerrainSegment::RepositionStampsToFillSpace

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 54 · function

```
void FTerrainSegment::RepositionStampsToFillSpace()
```

AST · строки 54–57

```
55 Пустое тело функции.
```

<a id="sym-25288"></a>

## FPaperTerrainSceneProxy::GetTypeHash

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 65 · function

```
SIZE_T FPaperTerrainSceneProxy::GetTypeHash() const
```

AST · строки 65–69

```
67 Объявляет — static size_t UniquePointer;
68 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-25289"></a>

## FPaperTerrainSceneProxy::FPaperTerrainSceneProxy

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 71 · prototype

```
FPaperTerrainSceneProxy::FPaperTerrainSceneProxy(const UPaperTerrainComponent * InComponent,const TArray<FPaperTerrainSpriteGeometry> & InDrawingData)
```

[Разбор связанной реализации](symbols-0026.md#sym-25290)

<a id="sym-25290"></a>

## FPaperTerrainSceneProxy::FPaperTerrainSceneProxy

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 74 · function

```
FPaperTerrainSceneProxy::FPaperTerrainSceneProxy(const UPaperTerrainComponent * InComponent,const TArray<FPaperTerrainSpriteGeometry> & InDrawingData)
```

AST · строки 74–96

```
75 Инициализирует — : FPaperRenderSceneProxy(InComponent)
78 Вызывает BatchedSections.AddDefaulted(InDrawingData.Num())
79 Объявляет — FSpriteRenderSection* DstBatch = BatchedSections.GetData();
80 Перебор — for (const FPaperTerrainSpriteGeometry& SrcBatch : InDrawingData)
82   Записывает в DstBatch->Material значение SrcBatch.Material
83   Перебор — for (const FSpriteDrawCallRecord& SrcRecord : SrcBatch.Records)
85     Вызывает DstBatch->AddVerticesFromDrawCallRecord(SrcRecord, 0, SrcRecord.RenderVerts.Num(), Vertices)
87   Операция — ++DstBatch
91 Перебор — for (const FPaperTerrainSpriteGeometry& Batch : InDrawingData)
93   Объявляет — const UMaterialInterface* MaterialInterface = (Batch.Material != nullptr) ? Batch.Material : UMaterial::GetDefaultMaterial(MD_Surface);
94   Обновляет MaterialRelevance операцией |= с MaterialInterface->GetRelevance_Concurrent(GetScene().GetShaderPlatform())
```

<a id="sym-25291"></a>

## UPaperTerrainComponent::UPaperTerrainComponent

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 101 · function

```
UPaperTerrainComponent::UPaperTerrainComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 101–114

```
102 Инициализирует — : Super(ObjectInitializer) , bFilledSpline(true) , SegmentOverlapAmount(100.0f) , TerrainColor(FLinearColor::White) , ReparamStepsPerSegment(8) , SpriteCollisionDomain(ESpriteCollisionMode::Use3DPhysics) , CollisionThickness(200.0f)
110 Записывает в bCanEverAffectNavigation значение true
112 Объявляет — static ConstructorHelpers::FObjectFinder<UPaperTerrainMaterial> DefaultMaterialRef(TEXT("/Paper2D/DefaultPaperTerrainMaterial"));
113 Записывает в TerrainMaterial значение DefaultMaterialRef.Object
```

<a id="sym-25292"></a>

## UPaperTerrainComponent::AdditionalStatObject

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 116 · function

```
const UObject * UPaperTerrainComponent::AdditionalStatObject() const
```

AST · строки 116–119

```
118 Возвращает TerrainMaterial
```

<a id="sym-25293"></a>

## UPaperTerrainComponent::Serialize

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 121 · function

```
void UPaperTerrainComponent::Serialize(FArchive & Ar)
```

AST · строки 121–132

```
123 Вызывает Super::Serialize(Ar)
125 Вызывает Ar.UsingCustomVersion(FPaperCustomVersion::GUID)
127 Если (SpriteCollisionDomain == ESpriteCollisionMode::Use2DPhysics)
129   Вызывает UE_LOGF(LogPaper2D, Warning, "PaperTerrainComponent '%ls' was using 2D physics which has been removed, it has been switched to 3D physics.", *GetPathName())
130   Записывает в SpriteCollisionDomain значение ESpriteCollisionMode::Use3DPhysics
```

<a id="sym-25294"></a>

## UPaperTerrainComponent::PostLoad

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 134 · function

```
void UPaperTerrainComponent::PostLoad()
```

AST · строки 134–145

```
136 Вызывает Super::PostLoad()
138 Объявляет — const int32 PaperVer = GetLinkerCustomVersion(FPaperCustomVersion::GUID);
140 Если (PaperVer < FPaperCustomVersion::FixVertexColorSpace)
142   Объявляет — const FColor SRGBColor = TerrainColor.ToFColor(/*bSRGB=*/ true);
143   Записывает в TerrainColor значение SRGBColor.ReinterpretAsLinear()
```

<a id="sym-25295"></a>

## UPaperTerrainComponent::PostEditChangeProperty

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 148 · function

```
void UPaperTerrainComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 148–164

```
150 Если (PropertyChangedEvent.Property != nullptr)
152   Объявляет — const FName PropertyName(PropertyChangedEvent.Property->GetFName());
153   Если (PropertyName == GET_MEMBER_NAME_CHECKED(USplineComponent, ReparamStepsPerSegment))
155     Если (AssociatedSpline != nullptr)
157       Записывает в AssociatedSpline->ReparamStepsPerSegment значение ReparamStepsPerSegment
158       Вызывает AssociatedSpline->UpdateSpline()
163 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-25296"></a>

## UPaperTerrainComponent::OnRegister

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 167 · function

```
void UPaperTerrainComponent::OnRegister()
```

AST · строки 167–177

```
169 Вызывает Super::OnRegister()
171 Если (AssociatedSpline != nullptr)
173   Записывает в AssociatedSpline->OnSplineEdited значение FSimpleDelegate::CreateUObject(this, &UPaperTerrainComponent::OnSplineEdited)
176 Вызывает OnSplineEdited()
```

<a id="sym-25297"></a>

## UPaperTerrainComponent::OnUnregister

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 179 · function

```
void UPaperTerrainComponent::OnUnregister()
```

AST · строки 179–187

```
181 Вызывает Super::OnUnregister()
183 Если (AssociatedSpline != nullptr)
185   Вызывает AssociatedSpline->OnSplineEdited.Unbind()
```

<a id="sym-25298"></a>

## UPaperTerrainComponent::CreateSceneProxy

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 189 · function

```
FPrimitiveSceneProxy * UPaperTerrainComponent::CreateSceneProxy()
```

AST · строки 189–193

```
191 Объявляет — FPaperTerrainSceneProxy* NewProxy = new FPaperTerrainSceneProxy(this, GeneratedSpriteGeometry);
192 Возвращает NewProxy
```

<a id="sym-25299"></a>

## UPaperTerrainComponent::CalcBounds

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 195 · function

```
FBoxSphereBounds UPaperTerrainComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 195–240

```
198 Объявляет — FBoxSphereBounds LocalRenderBounds;
200 Объявляет — FBox BoundingBox(ForceInit);
202 Перебор — for (const FPaperTerrainSpriteGeometry& DrawCall : GeneratedSpriteGeometry)
204   Перебор — for (const FSpriteDrawCallRecord& Record : DrawCall.Records)
206     Перебор — for (const FVector4& VertXYUV : Record.RenderVerts)
208       Объявляет — const FVector Vert((PaperAxisX * VertXYUV.X) + (PaperAxisY * VertXYUV.Y));
209       Обновляет BoundingBox операцией += с Vert
215 Объявляет — const FVector HalfThicknessVector = 0.5f * PaperAxisZ;
216 Обновляет BoundingBox.Min операцией -= с HalfThicknessVector
217 Обновляет BoundingBox.Max операцией += с HalfThicknessVector
219 Записывает в LocalRenderBounds значение FBoxSphereBounds(BoundingBox)
223 Объявляет — FBoxSphereBounds NewBounds = LocalRenderBounds.TransformBy(LocalToWorld);
226 Если (CachedBodySetup != nullptr)
228   Объявляет — const FBox AggGeomBox = CachedBodySetup->AggGeom.CalcAABB(LocalToWorld);
229   Если (AggGeomBox.IsValid)
231     Записывает в NewBounds значение Union(NewBounds, FBoxSphereBounds(AggGeomBox))
236 Обновляет NewBounds.BoxExtent операцией *= с BoundsScale
237 Обновляет NewBounds.SphereRadius операцией *= с BoundsScale
239 Возвращает NewBounds
```

<a id="sym-25300"></a>

## UPaperTerrainComponent::GetBodySetup

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 242 · function

```
UBodySetup * UPaperTerrainComponent::GetBodySetup()
```

AST · строки 242–245

```
244 Возвращает CachedBodySetup
```

<a id="sym-25301"></a>

## UPaperTerrainComponent::GetTransformAtDistance

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 247 · function

```
FTransform UPaperTerrainComponent::GetTransformAtDistance(float InDistance) const
```

AST · строки 247–282

```
249 Объявляет — const float SplineLength = AssociatedSpline->GetSplineLength();
250 Записывает в InDistance значение FMath::Clamp<float>(InDistance, 0.0f, SplineLength)
252 Объявляет — const float Param = AssociatedSpline->GetInputKeyValueAtDistanceAlongSpline(InDistance);
253 Объявляет — const FVector Position3D = AssociatedSpline->GetLocationAtSplineInputKey(Param, ESplineCoordinateSpace::Local);
255 Объявляет — const FVector Tangent = AssociatedSpline->GetTangentAtSplineInputKey(Param, ESplineCoordinateSpace::Local).GetSafeNormal();
256 Объявляет — const FVector NormalEst = StaticCastPtr<const UPaperTerrainSplineComponent, UPaperTerrainSplineComponent>(AssociatedSpline)->GetSplinePointsPosition().EvalSecondDerivative(Param, FVector(0.0f, 1.0f, 0.0f)).GetSafeNormal();
257 Объявляет — const FVector Bitangent = FVector::CrossProduct(Tangent, NormalEst);
258 Объявляет — const FVector Normal = FVector::CrossProduct(Bitangent, Tangent);
259 Объявляет — const FVector Floop = FVector::CrossProduct(PaperAxisZ, Tangent);
261 Объявляет — FTransform LocalTransform(Tangent, PaperAxisZ, Floop, Position3D);
263 Записывает в LocalTransform значение FTransform(FRotator(0.0f, 180.0f, 0.0f), FVector::ZeroVector) * LocalTransform
265 Ветка препроцессора — #if PAPER_TERRAIN_DRAW_DEBUG
266   Объявляет — FTransform WorldTransform = LocalTransform * GetComponentToWorld();
268   Объявляет — const float Time = 2.5f;
270   Вызывает DrawDebugCoordinateSystem(GetWorld(), WorldTransform.GetLocation(), FRotator(WorldTransform.GetRotation()), 15.0f, true, Time, SDPG_Foreground)
281 Возвращает LocalTransform
```

<a id="sym-25302"></a>

## SimplifyPolygon

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 287 · function

```
void SimplifyPolygon(TArray<FVector2D> & SplinePolyVertices2D,TArray<float> & SplineEdgeOffsetAmounts,float FlatEdgeDistance=10)
```

AST · строки 287–363

```
289 Объявляет — const bool bHasSplineEdgeOffsets = SplineEdgeOffsetAmounts.Num() == SplinePolyVertices2D.Num();
290 Объявляет — const float FlatEdgeDistanceThreshold = FlatEdgeDistance * FlatEdgeDistance;
291 Цикл — for (int i = 0; i < SplinePolyVertices2D.Num() && SplinePolyVertices2D.Num() > 3; ++i)
293   Объявляет — int StartRemoveIndex = (i + 1) % SplinePolyVertices2D.Num();
294   Объявляет — int EndRemoveIndex = StartRemoveIndex;
295   Объявляет — FVector2D& A = SplinePolyVertices2D[i];
296   Объявляет — float SplineEdgeOffsetA = bHasSplineEdgeOffsets ? SplineEdgeOffsetAmounts[i] : 0;
302   Цикл — for (int j = i; j < SplinePolyVertices2D.Num(); ++j)
304     Объявляет — int IndexC = (j + 2) % SplinePolyVertices2D.Num();
305     Объявляет — FVector2D& C = SplinePolyVertices2D[IndexC];
306     Объявляет — float SplineEdgeOffsetC = bHasSplineEdgeOffsets ? SplineEdgeOffsetAmounts[IndexC] : 0;
307     Объявляет — bool bSmallOffsetFailed = SplineEdgeOffsetA != SplineEdgeOffsetC;
309     Цикл — for (int k = i; k <= j && !bSmallOffsetFailed; ++k)
311       Объявляет — int IndexB = (k + 1) % SplinePolyVertices2D.Num();
312       Объявляет — FVector2D& B = SplinePolyVertices2D[IndexB];
313       Объявляет — float SplineEdgeOffsetB = bHasSplineEdgeOffsets ? SplineEdgeOffsetAmounts[IndexB] : 0;
314       Если (SplineEdgeOffsetA != SplineEdgeOffsetB)
316         Записывает в bSmallOffsetFailed значение true
317         Выходит из ближайшего цикла или switch — break;
320       Объявляет — FVector2D CA = C - A;
321       Объявляет — FVector2D BA = B - A;
322       Объявляет — FVector2D Rejection_BA_CA = BA - (FVector2D::DotProduct(BA, CA) / FVector2D::DotProduct(CA, CA)) * CA;
323       Объявляет — float RejectionLengthSquared = Rejection_BA_CA.SizeSquared();
324       Если (RejectionLengthSquared > FlatEdgeDistanceThreshold)
326         Записывает в bSmallOffsetFailed значение true
327         Выходит из ближайшего цикла или switch — break;
331     Если (bSmallOffsetFailed)
333       Выходит из ближайшего цикла или switch — break;
335     Иначе
337       Записывает в EndRemoveIndex значение (EndRemoveIndex + 1) % SplinePolyVertices2D.Num()
342   Если (EndRemoveIndex > StartRemoveIndex)
344     Вызывает SplinePolyVertices2D.RemoveAt(StartRemoveIndex, EndRemoveIndex - StartRemoveIndex)
345     Если (bHasSplineEdgeOffsets)
347       Вызывает SplineEdgeOffsetAmounts.RemoveAt(StartRemoveIndex, EndRemoveIndex - StartRemoveIndex)
350   Иначе
350     Если (EndRemoveIndex < StartRemoveIndex)
352       Вызывает SplinePolyVertices2D.RemoveAt(StartRemoveIndex, SplinePolyVertices2D.Num() - StartRemoveIndex)
353       Вызывает SplinePolyVertices2D.RemoveAt(0, EndRemoveIndex)
354       Если (bHasSplineEdgeOffsets)
356         Вызывает SplineEdgeOffsetAmounts.RemoveAt(StartRemoveIndex, SplineEdgeOffsetAmounts.Num() - StartRemoveIndex)
357         Вызывает SplineEdgeOffsetAmounts.RemoveAt(0, EndRemoveIndex)
360       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-25303"></a>

## UPaperTerrainComponent::ConstrainSplinePointsToXZ

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 366 · function

```
void UPaperTerrainComponent::ConstrainSplinePointsToXZ()
```

AST · строки 366–394

```
368 Если (AssociatedSpline != nullptr)
370   Объявляет — bool bSplineChanged = false;
371   Объявляет — const int32 NumPoints = AssociatedSpline->GetNumberOfSplinePoints();
372   Цикл — for (int PointIndex = 0; PointIndex < NumPoints; ++PointIndex)
374     Объявляет — const FSplinePoint Point = AssociatedSpline->GetSplinePointAt(PointIndex, ESplineCoordinateSpace::Local);
376     Если (Point.ArriveTangent.Y != 0 || Point.LeaveTangent.Y != 0 || Point.Position.Y != 0)
378       Объявляет — FVector NewArriveTangent = Point.ArriveTangent;
378       Записывает в NewArriveTangent.Y значение 0
379       Объявляет — FVector NewLeaveTangent = Point.LeaveTangent;
379       Записывает в NewLeaveTangent.Y значение 0
380       Вызывает AssociatedSpline->SetTangentsAtSplinePoint(PointIndex, NewArriveTangent, NewLeaveTangent, ESplineCoordinateSpace::Local, false)
382       Объявляет — FVector NewPosition = Point.Position;
382       Записывает в NewPosition.Y значение 0
383       Вызывает AssociatedSpline->SetLocationAtSplinePoint(PointIndex, NewPosition, ESplineCoordinateSpace::Local, false)
385       Записывает в bSplineChanged значение true
389   Если (bSplineChanged)
391     Вызывает AssociatedSpline->UpdateSpline()
```

<a id="sym-25304"></a>

## UPaperTerrainComponent::OnSplineEdited

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 396 · function

```
void UPaperTerrainComponent::OnSplineEdited()
```

AST · строки 396–733

```
398 Вызывает ConstrainSplinePointsToXZ()
401 Если (SpriteCollisionDomain == ESpriteCollisionMode::Use3DPhysics)
403   Записывает в CachedBodySetup значение NewObject<UBodySetup>(this)
405 Иначе
407   Записывает в CachedBodySetup значение nullptr
410 Объявляет — const float SlopeAnalysisTimeRate = 10.0f;
411 Объявляет — const float FillRasterizationTimeRate = 100.0f;
413 Вызывает GeneratedSpriteGeometry.Empty()
415 Если ((AssociatedSpline != nullptr) && (TerrainMaterial != nullptr))
417   Если (AssociatedSpline->ReparamStepsPerSegment != ReparamStepsPerSegment)
419     Записывает в AssociatedSpline->ReparamStepsPerSegment значение ReparamStepsPerSegment
420     Вызывает AssociatedSpline->UpdateSpline()
423   Объявляет — FRandomStream RandomStream(RandomSeed);
425   Объявляет — float SplineLength = AssociatedSpline->GetSplineLength();
428   Операция — struct FTerrainRuleHelper { public: FTerrainRuleHelper(const FPaperTerrainMaterialRule* Rule) : StartWidth(0.0f) , EndWidth(0.0f) { for (const UPaperSprite* Sprite : Rule->Body) { if (Sprite != nullptr) { const float Width = GetSpriteRenderDataBounds2D(Sprite->BakedRenderData).GetSize().X; if (Width > 0.0f) { ValidBodies.Add(Sprite); ValidBodyWidths.Add(Width); } } } if (Rule->StartCap != nullptr) { const float Width = GetSpriteRenderDataBounds2D(Rule->StartCap->BakedRenderData).GetSize().X; if (Width > 0.0f) { StartWidth = Width; } } if (Rule->EndCap != nullptr) { const float Width = GetSpriteRenderDataBounds2D(Rule->EndCap->BakedRenderData).GetSize().X; if (Width > 0.0f) { EndWidth = Width; } } } float StartWidth; float EndWidth; TArray<const UPaperSprite*> ValidBodies; TArray<float> ValidBodyWidths; int32 GenerateBodyIndex(FRandomStream& InRandomStream) const { check(ValidBodies.Num() > 0); return InRandomStream.GetUnsignedInt() % ValidBodies.Num(); } }
481   Объявляет — TArray<FTerrainSegment> Segments;
483   Объявляет — FTerrainSegment* ActiveSegment = new (Segments) FTerrainSegment();
484   Записывает в ActiveSegment->StartTime значение 0.0f
485   Записывает в ActiveSegment->EndTime значение SplineLength
488   Объявляет — float CurrentTime = 0.0f;
489   Цикл с условием — while (CurrentTime < SplineLength)
491     Объявляет — const FTransform Frame(GetTransformAtDistance(CurrentTime));
492     Объявляет — const FVector UnitTangent = Frame.GetUnitAxis(EAxis::X);
493     Объявляет — const float RawSlopeAngleRadians = FMath::Atan2(FVector::DotProduct(UnitTangent, PaperAxisY), FVector::DotProduct(UnitTangent, PaperAxisX));
494     Объявляет — const float RawSlopeAngle = FMath::RadiansToDegrees(RawSlopeAngleRadians);
495     Объявляет — const float SlopeAngle = FMath::Fmod(FMath::UnwindDegrees(RawSlopeAngle) + 360.0f, 360.0f);
497     Объявляет — const FPaperTerrainMaterialRule* DesiredRule = (TerrainMaterial->Rules.Num() > 0) ? &(TerrainMaterial->Rules[0]) : nullptr;
498     Перебор — for (const FPaperTerrainMaterialRule& TestRule : TerrainMaterial->Rules)
500       Если ((SlopeAngle >= TestRule.MinimumAngle) && (SlopeAngle < TestRule.MaximumAngle))
502         Записывает в DesiredRule значение &TestRule
506     Если (ActiveSegment->Rule != DesiredRule)
508       Если (ActiveSegment->Rule == nullptr)
510         Записывает в ActiveSegment->Rule значение DesiredRule
512       Иначе
514         Записывает в ActiveSegment->EndTime значение CurrentTime
517         Если (ActiveSegment->EndTime < ActiveSegment->StartTime + 2.0f * SegmentOverlapAmount)
519           Вызывает Segments.Pop(EAllowShrinking::No)
522         Записывает в ActiveSegment значение new (Segments)FTerrainSegment()
523         Записывает в ActiveSegment->StartTime значение CurrentTime
524         Записывает в ActiveSegment->EndTime значение SplineLength
525         Записывает в ActiveSegment->Rule значение DesiredRule
529     Обновляет CurrentTime операцией += с SlopeAnalysisTimeRate
534   Перебор — for (FTerrainSegment& Segment : Segments)
536     Обновляет Segment.StartTime операцией -= с SegmentOverlapAmount
537     Обновляет Segment.EndTime операцией += с SegmentOverlapAmount
541   Перебор — for (FTerrainSegment& Segment : Segments)
543     Вызывает check(Segment.Rule)
544     Объявляет — FTerrainRuleHelper RuleHelper(Segment.Rule);
546     Объявляет — float RemainingSegStart = Segment.StartTime + RuleHelper.StartWidth;
547     Объявляет — float RemainingSegEnd = Segment.EndTime - RuleHelper.EndWidth;
548     Объявляет — const float BodyDistance = RemainingSegEnd - RemainingSegStart;
549     Объявляет — float DistanceBudget = BodyDistance;
551     Объявляет — bool bUseBodySegments = (DistanceBudget > 0.0f) && (RuleHelper.ValidBodies.Num() > 0);
554     Если (RuleHelper.StartWidth > 0.0f)
556       Операция — new (Segment.Stamps) FTerrainSpriteStamp(Segment.Rule->StartCap, Segment.StartTime + RuleHelper.StartWidth * 0.5f, /*bIsEndCap=*/ bUseBodySegments)
560     Если (bUseBodySegments)
562       Объявляет — int32 NumSegments = 0;
563       Объявляет — float Position = RemainingSegStart;
565       Цикл с условием — while (DistanceBudget > 0.0f)
567         Объявляет — const int32 BodyIndex = RuleHelper.GenerateBodyIndex(RandomStream);
568         Объявляет — const UPaperSprite* Sprite = RuleHelper.ValidBodies[BodyIndex];
569         Объявляет — const float Width = RuleHelper.ValidBodyWidths[BodyIndex];
571         Если ((NumSegments > 0) && ((Width * 0.5f) > DistanceBudget))
573           Выходит из ближайшего цикла или switch — break;
575         Операция — new (Segment.Stamps) FTerrainSpriteStamp(Sprite, Position + (Width * 0.5f), /*bIsEndCap=*/ false)
577         Обновляет DistanceBudget операцией -= с Width
578         Обновляет Position операцией += с Width
579         Операция — ++NumSegments
582       Объявляет — const float UsedSpace = (BodyDistance - DistanceBudget);
583       Объявляет — const float OverallScaleFactor = BodyDistance / UsedSpace;
586       Объявляет — float PositionCorrectionSum = 0.0f;
587       Цикл — for (int32 Index = 0; Index < NumSegments; ++Index)
589         Объявляет — FTerrainSpriteStamp& Stamp = Segment.Stamps[Index + (Segment.Stamps.Num() - NumSegments)];
591         Объявляет — const float WidthChange = (OverallScaleFactor - 1.0f) * Stamp.NominalWidth;
592         Объявляет — const float FirstGapIsSmallerFactor = (Index == 0) ? 0.5f : 1.0f;
593         Обновляет PositionCorrectionSum операцией += с WidthChange * FirstGapIsSmallerFactor
595         Записывает в Stamp.Scale значение OverallScaleFactor
596         Обновляет Stamp.Time операцией += с PositionCorrectionSum
599     Иначе
605     Если (RuleHelper.EndWidth > 0.0f)
607       Операция — new (Segment.Stamps) FTerrainSpriteStamp(Segment.Rule->EndCap, Segment.EndTime - RuleHelper.EndWidth * 0.5f, /*bIsEndCap=*/ bUseBodySegments)
612   Вызывает SpawnSegments(Segments, !bClosedSpline || (bClosedSpline && !bFilledSpline))
615   Если (bClosedSpline && bFilledSpline)
618     Объявляет — FBox2D SplineBounds(ForceInit);
619     Объявляет — TArray<FVector2D> SplinePolyVertices2D;
620     Объявляет — TArray<float> SplineEdgeOffsetAmounts;
622     Объявляет — float CurrentTime = 0.0f;
623     Цикл с условием — while (CurrentTime < SplineLength)
626       Объявляет — const float Param = AssociatedSpline->GetInputKeyValueAtDistanceAlongSpline(CurrentTime);
627       Объявляет — const FVector Position3D = AssociatedSpline->GetLocationAtSplineInputKey(Param, ESplineCoordinateSpace::Local);
628       Объявляет — const FVector2D Position2D = FVector2D(FVector::DotProduct(Position3D, PaperAxisX), FVector::DotProduct(Position3D, PaperAxisY));
630       Обновляет SplineBounds операцией += с Position2D
631       Вызывает SplinePolyVertices2D.Add(Position2D)
634       Объявляет — float CollisionOffset = 0;
635       Цикл — for (int SegmentIndex = 0; SegmentIndex < Segments.Num(); ++SegmentIndex)
637         Объявляет — FTerrainSegment& Segment = Segments[SegmentIndex];
638         Если (CurrentTime >= Segment.StartTime && CurrentTime <= Segment.EndTime)
640           Записывает в CollisionOffset значение (Segment.Rule != nullptr) ? (Segment.Rule->CollisionOffset * 0.25f) : 0
641           Выходит из ближайшего цикла или switch — break;
644       Вызывает SplineEdgeOffsetAmounts.Add(CollisionOffset)
646       Обновляет CurrentTime операцией += с FillRasterizationTimeRate
650     Вызывает SimplifyPolygon(SplinePolyVertices2D, SplineEdgeOffsetAmounts)
653     Объявляет — TArray<FVector2D> CorrectedSplineVertices;
654     Вызывает FGeomTools2D::CorrectPolygonWinding(CorrectedSplineVertices, SplinePolyVertices2D, false)
656     Объявляет — TArray<FVector2D> TriangulatedPolygonVertices;
657     Вызывает FGeomTools2D::TriangulatePoly(/*out*/TriangulatedPolygonVertices, CorrectedSplineVertices, false)
659     Вызывает GenerateCollisionDataFromPolygon(SplinePolyVertices2D, SplineEdgeOffsetAmounts, TriangulatedPolygonVertices)
661     Если (TerrainMaterial->InteriorFill != nullptr)
663       Объявляет — const UPaperSprite* FillSprite = TerrainMaterial->InteriorFill;
664       Объявляет — FPaperTerrainSpriteGeometry& MaterialBatch = *new (GeneratedSpriteGeometry)FPaperTerrainSpriteGeometry();
665       Записывает в MaterialBatch.Material значение FillSprite->GetDefaultMaterial()
667       Объявляет — FSpriteDrawCallRecord& FillDrawCall = *new (MaterialBatch.Records) FSpriteDrawCallRecord();
668       Вызывает FillDrawCall.BuildFromSprite(FillSprite)
669       Вызывает FillDrawCall.RenderVerts.Empty()
670       Записывает в FillDrawCall.Color значение TerrainColor.ToFColor(/*bSRGB=*/ false)
671       Записывает в FillDrawCall.Destination значение PaperAxisZ * 0.1f
673       Объявляет — const FVector2D TextureSize = GetSpriteRenderDataBounds2D(FillSprite->BakedRenderData).GetSize();
674       Объявляет — const FVector2D SplineSize = SplineBounds.GetSize();
676       Вызывает GenerateFillRenderDataFromPolygon(FillSprite, FillDrawCall, TextureSize, TriangulatedPolygonVertices)
679       Ветка препроцессора — #ifdef NOT_WORKING
680         Объявляет — const float StartingDivisionPointX = FMath::CeilToFloat(SplineBounds.Min.X / TextureSize.X);
681         Объявляет — const float StartingDivisionPointY = FMath::CeilToFloat(SplineBounds.Min.Y / TextureSize.Y);
683         Объявляет — FPoly VerticalRemainder = SplineAsPolygon;
684         Цикл — for (float Y = StartingDivisionPointY; VerticalRemainder.Vertices.Num() > 0; Y += TextureSize.Y)
686           Объявляет — FPoly Top;
687           Объявляет — FPoly Bottom;
688           Объявляет — const FVector SplitBaseOuter = (Y * PaperAxisY);
689           Вызывает VerticalRemainder.SplitWithPlane(SplitBaseOuter, -PaperAxisY, &Top, &Bottom, 1)
690           Записывает в VerticalRemainder значение Bottom
692           Объявляет — FPoly HorizontalRemainder = Top;
693           Цикл — for (float X = StartingDivisionPointX; HorizontalRemainder.Vertices.Num() > 0; X += TextureSize.X)
695             Объявляет — FPoly Left;
696             Объявляет — FPoly Right;
697             Объявляет — const FVector SplitBaseInner = (X * PaperAxisX) + (Y * PaperAxisY);
698             Вызывает HorizontalRemainder.SplitWithPlane(SplitBaseInner, -PaperAxisX, &Left, &Right, 1)
699             Записывает в HorizontalRemainder значение Right
702             Вызывает SpawnFromPoly(Segments, SplineEdgeOffsetAmounts, FillSprite, FillDrawCall, TextureSize, Left)
710   Ветка препроцессора — #if PAPER_TERRAIN_DRAW_DEBUG
712     Объявляет — const float Time = 5.0f;
714     Объявляет — FTransform WorldTransform = GetTransformAtDistance(0.0f) * GetComponentTransform();
715     Вызывает DrawDebugCoordinateSystem(GetWorld(), WorldTransform.GetLocation(), FRotator(WorldTransform.GetRotation()), 30.0f, true, Time, SDPG_Foreground)
718     Объявляет — FTransform WorldTransform = GetTransformAtDistance(SplineLength) * GetComponentTransform();
719     Вызывает DrawDebugCoordinateSystem(GetWorld(), WorldTransform.GetLocation(), FRotator(WorldTransform.GetRotation()), 30.0f, true, Time, SDPG_Foreground)
725 Если (CachedBodySetup != nullptr)
728   Вызывает CachedBodySetup->InvalidatePhysicsData()
729   Вызывает CachedBodySetup->CreatePhysicsMeshes()
732 Вызывает RecreateRenderState_Concurrent()
```

<a id="sym-25305"></a>

## UPaperTerrainComponent::OnSplineEdited::FTerrainRuleHelper::FTerrainRuleHelper

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 431 · function

```
UPaperTerrainComponent::OnSplineEdited::FTerrainRuleHelper::FTerrainRuleHelper(const FPaperTerrainMaterialRule * Rule)
```

AST · строки 431–465

```
432 Инициализирует — : StartWidth(0.0f) , EndWidth(0.0f)
435 Перебор — for (const UPaperSprite* Sprite : Rule->Body)
437   Если (Sprite != nullptr)
439     Объявляет — const float Width = GetSpriteRenderDataBounds2D(Sprite->BakedRenderData).GetSize().X;
440     Если (Width > 0.0f)
442       Вызывает ValidBodies.Add(Sprite)
443       Вызывает ValidBodyWidths.Add(Width)
448 Если (Rule->StartCap != nullptr)
450   Объявляет — const float Width = GetSpriteRenderDataBounds2D(Rule->StartCap->BakedRenderData).GetSize().X;
451   Если (Width > 0.0f)
453     Записывает в StartWidth значение Width
457 Если (Rule->EndCap != nullptr)
459   Объявляет — const float Width = GetSpriteRenderDataBounds2D(Rule->EndCap->BakedRenderData).GetSize().X;
460   Если (Width > 0.0f)
462     Записывает в EndWidth значение Width
```

<a id="sym-25306"></a>

## UPaperTerrainComponent::OnSplineEdited::FTerrainRuleHelper::GenerateBodyIndex

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 473 · function

```
int32 UPaperTerrainComponent::OnSplineEdited::FTerrainRuleHelper::GenerateBodyIndex(FRandomStream & InRandomStream) const
```

AST · строки 473–477

```
475 Вызывает check(ValidBodies.Num() > 0)
476 Возвращает InRandomStream.GetUnsignedInt() % ValidBodies.Num()
```

<a id="sym-25307"></a>

## UPaperTerrainComponent::SpawnSegments

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 737 · function

```
void UPaperTerrainComponent::SpawnSegments(const TArray<FTerrainSegment> & TerrainSegments,bool bGenerateSegmentColliders)
```

AST · строки 737–892

```
739 Ветка препроцессора — #ifdef USE_SIMPLIFIED_POLYGON_COLLIDERS_FOR_SEGMENTS
740   Объявляет — TArray<FVector2D> CollisionPolygonPoints;
744 Объявляет — FVector2D StartTangent;
746 Перебор — for (const FTerrainSegment& Segment : TerrainSegments)
748   Перебор — for (const FTerrainSpriteStamp& Stamp : Segment.Stamps)
750     Объявляет — const class UPaperSprite* NewSprite = Stamp.Sprite;
751     Объявляет — float Position = Stamp.Time;
752     Объявляет — float HorizontalScale = Stamp.Scale;
753     Объявляет — float NominalWidth = Stamp.NominalWidth;
754     Объявляет — const struct FPaperTerrainMaterialRule* Rule = Segment.Rule;
756     Если (bGenerateSegmentColliders && (Rule->bEnableCollision) && (CachedBodySetup != nullptr))
758       Объявляет — const FTransform LocalTransformAtCenter(GetTransformAtDistance(Position));
760       Ветка препроцессора — #ifdef USE_SIMPLIFIED_POLYGON_COLLIDERS_FOR_SEGMENTS
762         Объявляет — FVector2D BoxExtents( 0.5f * NominalWidth * HorizontalScale, 0.5f * FMath::Max<float>(1.0f, FMath::Abs<float>(Rule->CollisionOffset * 0.5f)) );
764         Объявляет — FVector BoxPoints[4];
765         Записывает в BoxPoints[0] значение LocalTransformAtCenter.TransformPosition(FVector(BoxExtents.X, 0, BoxExtents.Y))
766         Записывает в BoxPoints[1] значение LocalTransformAtCenter.TransformPosition(FVector(-BoxExtents.X, 0, BoxExtents.Y))
767         Записывает в BoxPoints[2] значение LocalTransformAtCenter.TransformPosition(FVector(-BoxExtents.X, 0, -BoxExtents.Y))
768         Записывает в BoxPoints[3] значение LocalTransformAtCenter.TransformPosition(FVector(BoxExtents.X, 0, -BoxExtents.Y))
770         Объявляет — FVector2D BoxPoints2D[4];
771         Записывает в BoxPoints2D[0] значение FVector2D(BoxPoints[0].X, BoxPoints[0].Z)
772         Записывает в BoxPoints2D[1] значение FVector2D(BoxPoints[1].X, BoxPoints[1].Z)
773         Записывает в BoxPoints2D[2] значение FVector2D(BoxPoints[2].X, BoxPoints[2].Z)
774         Записывает в BoxPoints2D[3] значение FVector2D(BoxPoints[3].X, BoxPoints[3].Z)
777         Если (CollisionPolygonPoints.Num() >= 4)
779           Объявляет — int InsertPoint = CollisionPolygonPoints.Num() / 2 - 1;
780           Объявляет — float LengthV0 = FVector2D::Distance(CollisionPolygonPoints[InsertPoint], BoxPoints2D[0]);
781           Объявляет — float LengthV1 = FVector2D::Distance(CollisionPolygonPoints[InsertPoint + 1], BoxPoints2D[3]);
783           Объявляет — FVector2D CurrentSegmentTangent = BoxPoints2D[1] - BoxPoints2D[0];
784           Вызывает CurrentSegmentTangent.Normalize()
786           Объявляет — bool bNewSegmentStraightEnough = FVector2D::DotProduct(CurrentSegmentTangent, StartTangent) > FMath::Acos(45.0f);
789           Объявляет — float MergeThreshold = 10;
790           Объявляет — bool bMergeIntoPolygon = LengthV0 < MergeThreshold && LengthV1 < MergeThreshold;
792           Если (bNewSegmentStraightEnough && bMergeIntoPolygon)
794             Вызывает CollisionPolygonPoints.Insert(BoxPoints2D[2], InsertPoint + 1)
795             Вызывает CollisionPolygonPoints.Insert(BoxPoints2D[1], InsertPoint + 1)
797           Иначе
799             Вызывает InsertConvexCollisionDataFromPolygon(CollisionPolygonPoints)
800             Вызывает CollisionPolygonPoints.Empty(0)
801             Вызывает CollisionPolygonPoints.Add(BoxPoints2D[0])
802             Вызывает CollisionPolygonPoints.Add(BoxPoints2D[1])
803             Вызывает CollisionPolygonPoints.Add(BoxPoints2D[2])
804             Вызывает CollisionPolygonPoints.Add(BoxPoints2D[3])
805             Записывает в StartTangent значение BoxPoints2D[1] - BoxPoints2D[0]
806             Вызывает StartTangent.Normalize()
809         Иначе
811           Вызывает CollisionPolygonPoints.Add(BoxPoints2D[0])
812           Вызывает CollisionPolygonPoints.Add(BoxPoints2D[1])
813           Вызывает CollisionPolygonPoints.Add(BoxPoints2D[2])
814           Вызывает CollisionPolygonPoints.Add(BoxPoints2D[3])
815           Записывает в StartTangent значение BoxPoints2D[1] - BoxPoints2D[0]
816           Вызывает StartTangent.Normalize()
818         Ветка препроцессора — #else
819           Объявляет — FKBoxElem Box;
831           Вызывает Box.SetTransform(LocalTransformAtCenter)
832           Записывает в Box.X значение NominalWidth * HorizontalScale
833           Записывает в Box.Y значение CollisionThickness
835           Записывает в Box.Z значение FMath::Max<float>(1.0f, FMath::Abs<float>(Rule->CollisionOffset * 0.5f))
837           Вызывает CachedBodySetup->AggGeom.BoxElems.Add(Box)
841     Если (NewSprite)
843       Объявляет — FPaperTerrainSpriteGeometry& MaterialBatch = *new (GeneratedSpriteGeometry) FPaperTerrainSpriteGeometry();
844       Записывает в MaterialBatch.Material значение NewSprite->GetDefaultMaterial()
845       Записывает в MaterialBatch.DrawOrder значение Rule->DrawOrder
847       Объявляет — FSpriteDrawCallRecord& Record = *new (MaterialBatch.Records) FSpriteDrawCallRecord();
848       Вызывает Record.BuildFromSprite(NewSprite)
849       Записывает в Record.Color значение TerrainColor.ToFColor(/*bSRGB=*/ false)
852       Объявляет — const FVector ForwardVector(1, 0, 0);
853       Объявляет — const FTransform LocalTransformAtBack(GetTransformAtDistance(Position - 0.5f * NominalWidth * HorizontalScale));
854       Объявляет — FVector StartForwardVector = LocalTransformAtBack.TransformVector(ForwardVector).GetSafeNormal();
855       Объявляет — const FTransform LocalTransformAtFront(GetTransformAtDistance(Position + 0.5f * NominalWidth * HorizontalScale));
856       Объявляет — FVector EndForwardVector = LocalTransformAtFront.TransformVector(ForwardVector).GetSafeNormal();
857       Объявляет — bool bIsSpriteBent = FVector::DotProduct(StartForwardVector, EndForwardVector) < 0.0f;
859       Перебор — for (FVector4& XYUV : Record.RenderVerts)
861         Объявляет — FTransform LocalTransformAtX(GetTransformAtDistance(Position + (XYUV.X * HorizontalScale)));
864         Если (bIsSpriteBent)
866           Вызывает LocalTransformAtX.SetRotation(LocalTransformAtFront.GetRotation())
869         Объявляет — const FVector SourceVector = (XYUV.Y * PaperAxisY);
870         Объявляет — const FVector NewVector = LocalTransformAtX.TransformPosition(SourceVector);
872         Объявляет — const float NewX = FVector::DotProduct(NewVector, PaperAxisX);
873         Объявляет — const float NewY = FVector::DotProduct(NewVector, PaperAxisY);
875         Записывает в XYUV.X значение NewX
876         Записывает в XYUV.Y значение NewY
883 Вызывает GeneratedSpriteGeometry.Sort([](const FPaperTerrainSpriteGeometry& A, const FPaperTerrainSpriteGeometry& B) { return B.DrawOrder > A.DrawOrder; })
885 Ветка препроцессора — #ifdef USE_SIMPLIFIED_POLYGON_COLLIDERS_FOR_SEGMENTS
887   Если (CollisionPolygonPoints.Num() > 0)
889     Вызывает InsertConvexCollisionDataFromPolygon(CollisionPolygonPoints)
```

<a id="sym-25308"></a>

## UPaperTerrainComponent::SpawnSegments::__anonaea6f4d40102

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 883 · function

```
UPaperTerrainComponent::SpawnSegments::__anonaea6f4d40102(const FPaperTerrainSpriteGeometry& A, const FPaperTerrainSpriteGeometry& B)
```

Лямбда AST · строки 883–883

```
883 Захват лямбды — []
883 Возвращает B.DrawOrder > A.DrawOrder
```

<a id="sym-25309"></a>

## CreateExtrudedConvexHull

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 896 · function

```
void CreateExtrudedConvexHull(TArray<FVector2D> & OutConvexHull,TArray<FVector2D> & SourcePoints,TArray<float> EdgeExtrudeAmount)
```

AST · строки 896–916

```
898 Объявляет — TArray<FVector2D> ExtrudedPoints;
899 Объявляет — int SourcePointsCount = SourcePoints.Num();
900 Цикл — for (int i = 0; i < SourcePointsCount; ++i)
902   Объявляет — FVector2D& A = SourcePoints[i];
903   Объявляет — FVector2D& B = SourcePoints[(i + 1) % SourcePointsCount];
904   Объявляет — FVector2D N(B.Y - A.Y, A.X - B.X);
905   Вызывает N.Normalize()
906   Объявляет — float extrude = EdgeExtrudeAmount[i];
909   Вызывает ExtrudedPoints.Add(A + N * extrude)
910   Вызывает ExtrudedPoints.Add(A - N * extrude)
911   Вызывает ExtrudedPoints.Add(B + N * extrude)
912   Вызывает ExtrudedPoints.Add(B - N * extrude)
915 Вызывает FGeomTools2D::GenerateConvexHullFromPoints(OutConvexHull, ExtrudedPoints)
```

<a id="sym-25310"></a>

## UPaperTerrainComponent::GenerateFillRenderDataFromPolygon

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 918 · function

```
void UPaperTerrainComponent::GenerateFillRenderDataFromPolygon(const class UPaperSprite * NewSprite,FSpriteDrawCallRecord & FillDrawCall,const FVector2D & TextureSize,const TArray<FVector2D> & TriangulatedPolygonVertices)
```

AST · строки 918–931

```
920 Объявляет — const FVector2D TextureSizeInUnits = TextureSize * NewSprite->GetUnrealUnitsPerPixel();
923 Если (TriangulatedPolygonVertices.Num() >= 3)
925   Цикл — for (int32 TriangleVertexIndex = 0; TriangleVertexIndex < TriangulatedPolygonVertices.Num(); ++TriangleVertexIndex)
927     Объявляет — const FVector2D& TriangleVertex = TriangulatedPolygonVertices[TriangleVertexIndex];
928     Операция — new (FillDrawCall.RenderVerts) FVector4(TriangleVertex.X, TriangleVertex.Y, TriangleVertex.X / TextureSizeInUnits.X, -TriangleVertex.Y / TextureSizeInUnits.Y)
```

<a id="sym-25311"></a>

## UPaperTerrainComponent::GenerateCollisionDataFromPolygon

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 933 · function

```
void UPaperTerrainComponent::GenerateCollisionDataFromPolygon(const TArray<FVector2D> & SplinePolyVertices2D,const TArray<float> & TerrainOffsets,const TArray<FVector2D> & TriangulatedPolygonVertices)
```

AST · строки 933–991

```
935 Если (CachedBodySetup != nullptr && TriangulatedPolygonVertices.Num() >= 3)
938   Объявляет — TArray<TArray<FVector2D>> ConvexHulls;
939   Вызывает FGeomTools2D::GenerateConvexPolygonsFromTriangles(ConvexHulls, TriangulatedPolygonVertices)
940   Объявляет — TArray<float> ConvexHullEdgeExtrusionAmount;
942   Перебор — for (TArray<FVector2D> ConvexHull : ConvexHulls)
944     Вызывает ConvexHullEdgeExtrusionAmount.Empty(ConvexHull.Num())
949     Цикл — for (int ConvexHullPoint = 0; ConvexHullPoint < ConvexHull.Num(); ++ConvexHullPoint)
951       Объявляет — const FVector2D& A = ConvexHull[ConvexHullPoint];
952       Объявляет — const FVector2D& B = ConvexHull[(ConvexHullPoint + 1) % ConvexHull.Num()];
953       Объявляет — bool bFound = false;
954       Цикл — for (int Vertex = 0; Vertex < SplinePolyVertices2D.Num(); ++Vertex)
957         Объявляет — int NextVertexIndex = (Vertex + 1) % SplinePolyVertices2D.Num();
958         Если ((A.Equals(SplinePolyVertices2D[Vertex], THRESH_POINTS_ARE_SAME) && B.Equals(SplinePolyVertices2D[NextVertexIndex], THRESH_POINTS_ARE_SAME)) || (B.Equals(SplinePolyVertices2D[Vertex], THRESH_POINTS_ARE_SAME) && A.Equals(SplinePolyVertices2D[NextVertexIndex], THRESH_POINTS_ARE_SAME)))
962           Вызывает ConvexHullEdgeExtrusionAmount.Add(TerrainOffsets[Vertex])
963           Записывает в bFound значение true
964           Выходит из ближайшего цикла или switch — break;
967       Если (!bFound)
970         Вызывает ConvexHullEdgeExtrusionAmount.Add(0)
974     Объявляет — TArray<FVector2D> ExtrudedConvexHull;
975     Вызывает CreateExtrudedConvexHull(ExtrudedConvexHull, ConvexHull, ConvexHullEdgeExtrusionAmount)
979     Объявляет — FKConvexElem Convex;
980     Цикл — for (int J = 0; J < ExtrudedConvexHull.Num(); ++J)
982       Объявляет — FVector2D& Vert = ExtrudedConvexHull[J];
983       Операция — new(Convex.VertexData) FVector(Vert.X, -0.5f * CollisionThickness, Vert.Y)
984       Операция — new(Convex.VertexData) FVector(Vert.X, 0.5f * CollisionThickness, Vert.Y)
986     Вызывает Convex.UpdateElemBox()
988     Вызывает CachedBodySetup->AggGeom.ConvexElems.Add(Convex)
```

<a id="sym-25312"></a>

## UPaperTerrainComponent::InsertConvexCollisionDataFromPolygon

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 993 · function

```
void UPaperTerrainComponent::InsertConvexCollisionDataFromPolygon(const TArray<FVector2D> & ClosedPolyVertices2D)
```

AST · строки 993–1037

```
995 Если (CachedBodySetup != nullptr && ClosedPolyVertices2D.Num() >= 3)
998   Объявляет — TArray<float> EmptyOffsetsList;
999   Объявляет — TArray<FVector2D> LocalPolyVertices = ClosedPolyVertices2D;
1002   Объявляет — float PolygonThickness = (ClosedPolyVertices2D[0] - ClosedPolyVertices2D[ClosedPolyVertices2D.Num() - 1]).Size();
1003   Объявляет — float SimplifyThreshold = PolygonThickness * 0.5f;
1004   Вызывает SimplifyPolygon(LocalPolyVertices, EmptyOffsetsList, SimplifyThreshold)
1007   Объявляет — TArray<FVector2D> CorrectedSplineVertices;
1008   Вызывает FGeomTools2D::CorrectPolygonWinding(CorrectedSplineVertices, LocalPolyVertices, false)
1010   Объявляет — TArray<FVector2D> TriangulatedPolygonVertices;
1011   Если (!FGeomTools2D::TriangulatePoly(/*out*/TriangulatedPolygonVertices, CorrectedSplineVertices, false))
1014     Вызывает CorrectedSplineVertices.Empty()
1015     Вызывает FGeomTools2D::CorrectPolygonWinding(/*out*/CorrectedSplineVertices, ClosedPolyVertices2D, false)
1016     Вызывает TriangulatedPolygonVertices.Empty()
1017     Вызывает FGeomTools2D::TriangulatePoly(/*out*/TriangulatedPolygonVertices, CorrectedSplineVertices, false)
1020   Объявляет — TArray<TArray<FVector2D>> ConvexHulls;
1021   Вызывает FGeomTools2D::GenerateConvexPolygonsFromTriangles(ConvexHulls, TriangulatedPolygonVertices)
1023   Перебор — for (TArray<FVector2D> ConvexHull : ConvexHulls)
1025     Объявляет — FKConvexElem Convex;
1026     Цикл — for (int J = 0; J < ConvexHull.Num(); ++J)
1028       Объявляет — FVector2D& Vert = ConvexHull[J];
1029       Операция — new(Convex.VertexData) FVector(Vert.X, -0.5f * CollisionThickness, Vert.Y)
1030       Операция — new(Convex.VertexData) FVector(Vert.X, 0.5f * CollisionThickness, Vert.Y)
1032     Вызывает Convex.UpdateElemBox()
1034     Вызывает CachedBodySetup->AggGeom.ConvexElems.Add(Convex)
```

<a id="sym-25313"></a>

## UPaperTerrainComponent::SetTerrainColor

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainComponent.cpp, строка 1039 · function

```
void UPaperTerrainComponent::SetTerrainColor(FLinearColor NewColor)
```

AST · строки 1039–1060

```
1042 Если (AreDynamicDataChangesAllowed() && (TerrainColor != NewColor))
1044   Записывает в TerrainColor значение NewColor
1046   Объявляет — const FColor TerrainColorQuantized = TerrainColor.ToFColor(/*bSRGB=*/ false);
1049   Перебор — for (FPaperTerrainSpriteGeometry& Batch : GeneratedSpriteGeometry)
1051     Перебор — for (FSpriteDrawCallRecord& DrawCall : Batch.Records)
1053       Записывает в DrawCall.Color значение TerrainColorQuantized
1058   Вызывает RecreateRenderState_Concurrent()
```

<a id="sym-25314"></a>

## UPaperTerrainMaterial::UPaperTerrainMaterial

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainMaterial.cpp, строка 12 · function

```
UPaperTerrainMaterial::UPaperTerrainMaterial(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–22

```
13 Инициализирует — : Super(ObjectInitializer)
16 Объявляет — FPaperTerrainMaterialRule& DefaultRule = *new (Rules) FPaperTerrainMaterialRule();
17 Записывает в DefaultRule.MinimumAngle значение 0.0f
18 Записывает в DefaultRule.MaximumAngle значение 360.0f
19 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20   Записывает в DefaultRule.Description значение LOCTEXT("TerrainDefaultRuleDesc", "Top")
```

<a id="sym-25315"></a>

## UPaperTerrainMaterial::PostEditChangeProperty

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainMaterial.cpp, строка 25 · function

```
void UPaperTerrainMaterial::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление Super::PostEditChangeProperty с аргументами PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 25–29

```
28 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-25316"></a>

## UPaperTerrainSplineComponent::UPaperTerrainSplineComponent

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainSplineComponent.cpp, строка 10 · function

```
UPaperTerrainSplineComponent::UPaperTerrainSplineComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-25317"></a>

## UPaperTerrainSplineComponent::PostEditChangeProperty

Plugins/2D/Paper2D/Source/Paper2D/Private/Terrain/PaperTerrainSplineComponent.cpp, строка 16 · function

```
void UPaperTerrainSplineComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 16–20

```
18 Вызывает OnSplineEdited.ExecuteIfBound()
19 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-25318"></a>

## UTileMapBlueprintLibrary::GetTileUserData

Plugins/2D/Paper2D/Source/Paper2D/Private/TileMapBlueprintLibrary.cpp, строка 11 · function

```
FName UTileMapBlueprintLibrary::GetTileUserData(FPaperTileInfo Tile)
```

AST · строки 11–21

```
13 Если (Tile.TileSet != nullptr)
15   Возвращает Tile.TileSet->GetTileUserData(Tile.GetTileIndex())
17 Иначе
19   Возвращает NAME_None
```

<a id="sym-25319"></a>

## UTileMapBlueprintLibrary::GetTileTransform

Plugins/2D/Paper2D/Source/Paper2D/Private/TileMapBlueprintLibrary.cpp, строка 23 · function

```
FTransform UTileMapBlueprintLibrary::GetTileTransform(FPaperTileInfo Tile)
```

AST · строки 23–26

```
25 Возвращает UPaperTileLayer::GetTileTransform(Tile.GetFlagsAsIndex())
```

<a id="sym-25320"></a>

## UTileMapBlueprintLibrary::BreakTile

Plugins/2D/Paper2D/Source/Paper2D/Private/TileMapBlueprintLibrary.cpp, строка 28 · function

```
void UTileMapBlueprintLibrary::BreakTile(FPaperTileInfo Tile,int32 & TileIndex,UPaperTileSet * & TileSet,bool & bFlipH,bool & bFlipV,bool & bFlipD)
```

AST · строки 28–35

```
30 Записывает в TileIndex значение Tile.GetTileIndex()
31 Записывает в TileSet значение Tile.TileSet
32 Записывает в bFlipH значение Tile.HasFlag(EPaperTileFlags::FlipHorizontal)
33 Записывает в bFlipV значение Tile.HasFlag(EPaperTileFlags::FlipVertical)
34 Записывает в bFlipD значение Tile.HasFlag(EPaperTileFlags::FlipDiagonal)
```

<a id="sym-25321"></a>

## UTileMapBlueprintLibrary::MakeTile

Plugins/2D/Paper2D/Source/Paper2D/Private/TileMapBlueprintLibrary.cpp, строка 37 · function

```
FPaperTileInfo UTileMapBlueprintLibrary::MakeTile(int32 TileIndex,UPaperTileSet * TileSet,bool bFlipH,bool bFlipV,bool bFlipD)
```

AST · строки 37–46

```
39 Объявляет — FPaperTileInfo Result;
40 Записывает в Result.TileSet значение TileSet
41 Записывает в Result.PackedTileIndex значение TileIndex
42 Вызывает Result.SetFlagValue(EPaperTileFlags::FlipHorizontal, bFlipH)
43 Вызывает Result.SetFlagValue(EPaperTileFlags::FlipVertical, bFlipV)
44 Вызывает Result.SetFlagValue(EPaperTileFlags::FlipDiagonal, bFlipD)
45 Возвращает Result
```

<a id="sym-25322"></a>

## FAlphaBitmap::FAlphaBitmap

Plugins/2D/Paper2D/Source/Paper2D/Public/AlphaBitmap.h, строка 12 · function

```
FAlphaBitmap::FAlphaBitmap(UTexture * SourceTexture,uint8 InDefaultValue=0)
```

AST · строки 12–18

```
13 Инициализирует — : Width(0) , Height(0) , DefaultValue(InDefaultValue)
17 Вызывает ExtractFromTexture(SourceTexture)
```

<a id="sym-25323"></a>

## FAlphaBitmap::ExtractFromTexture

Plugins/2D/Paper2D/Source/Paper2D/Public/AlphaBitmap.h, строка 20 · function

```
void FAlphaBitmap::ExtractFromTexture(UTexture * SourceTexture)
```

AST · строки 20–71

```
22 Ветка препроцессора — #if WITH_EDITORONLY_DATA
24   Объявляет — FTextureSource* TextureSource = nullptr;
25   Если ((SourceTexture != nullptr) && SourceTexture->Source.IsValid())
27     Выбор ветви — switch (SourceTexture->Source.GetFormat())
29       Ветка TSF_G8
30       Ветка TSF_BGRA8
31         Записывает в TextureSource значение &(SourceTexture->Source)
32         Выходит из ближайшего цикла или switch — break;
33       Ветка default
34         Выходит из ближайшего цикла или switch — break;
35     Операция — ;
38   Если (TextureSource != nullptr)
40     Объявляет — TArray64<uint8> TextureRawData;
41     Вызывает verify( TextureSource->GetMipData(TextureRawData, 0) )
42     Объявляет — int32 BytesPerPixel = TextureSource->GetBytesPerPixel();
43     Объявляет — ETextureSourceFormat PixelFormat = TextureSource->GetFormat();
44     Записывает в Width значение TextureSource->GetSizeX()
45     Записывает в Height значение TextureSource->GetSizeY()
46     Вызывает RawData.SetNumZeroed(Width * Height)
48     Цикл — for (int Y = 0; Y < Height; ++Y)
50       Цикл — for (int X = 0; X < Width; ++X)
52         Объявляет — int32 PixelByteOffset = (X + Y * Width) * BytesPerPixel;
53         Объявляет — const uint8* PixelPtr = TextureRawData.GetData() + PixelByteOffset;
54         Объявляет — FColor Color;
55         Если (PixelFormat == TSF_BGRA8)
57           Записывает в Color значение *((FColor*)PixelPtr)
59         Иначе
61           Вызывает checkSlow(PixelFormat == TSF_G8)
62           Объявляет — const uint8 Intensity = *PixelPtr;
63           Записывает в Color значение FColor(Intensity, Intensity, Intensity, Intensity)
66         Записывает в RawData[Y * Width + X] значение Color.A
```

<a id="sym-25324"></a>

## FAlphaBitmap::FAlphaBitmap

Plugins/2D/Paper2D/Source/Paper2D/Public/AlphaBitmap.h, строка 74 · function

```
FAlphaBitmap::FAlphaBitmap(int InWidth,int InHeight,int InDefaultValue=0)
```

AST · строки 74–81

```
75 Инициализирует — : Width(InWidth) , Height(InHeight) , DefaultValue(InDefaultValue)
79 Вызывает RawData.SetNumZeroed(Width * Height)
80 Вызывает ClearToDefaultValue()
```

<a id="sym-25325"></a>

## FAlphaBitmap::IsValid

Plugins/2D/Paper2D/Source/Paper2D/Public/AlphaBitmap.h, строка 83 · function

```
bool FAlphaBitmap::IsValid() const
```

AST · строки 83–86

```
85 Возвращает (Width != 0) && (Height != 0)
```

<a id="sym-25326"></a>

## FAlphaBitmap::GetPixel

Plugins/2D/Paper2D/Source/Paper2D/Public/AlphaBitmap.h, строка 88 · function

```
uint8 FAlphaBitmap::GetPixel(int X,int Y) const
```

AST · строки 88–98

```
90 Если ((X >= 0) && (X < Width) && (Y >= 0) && (Y < Height))
92   Возвращает RawData[Y * Width + X]
94 Иначе
96   Возвращает DefaultValue
```

<a id="sym-25327"></a>

## FAlphaBitmap::SetPixel

Plugins/2D/Paper2D/Source/Paper2D/Public/AlphaBitmap.h, строка 100 · function

```
void FAlphaBitmap::SetPixel(int X,int Y,uint8 Value)
```

AST · строки 100–106

```
102 Если ((X >= 0) && (X < Width) && (Y >= 0) && (Y < Height))
104   Записывает в RawData[Y * Width + X] значение Value
```

<a id="sym-25328"></a>

## FAlphaBitmap::ClearToDefaultValue

Plugins/2D/Paper2D/Source/Paper2D/Public/AlphaBitmap.h, строка 108 · function

```
void FAlphaBitmap::ClearToDefaultValue()
```

AST · строки 108–115

```
110 Объявляет — int RawDataCount = Width * Height;
111 Цикл — for (int RawDataIndex = 0; RawDataIndex < RawDataCount; ++RawDataIndex)
113   Записывает в RawData[RawDataIndex] значение DefaultValue
```

<a id="sym-25329"></a>

## FAlphaBitmap::IsColumnEqual

Plugins/2D/Paper2D/Source/Paper2D/Public/AlphaBitmap.h, строка 117 · function

```
bool FAlphaBitmap::IsColumnEqual(int X,int Y0,int Y1,int Target) const
```

AST · строки 117–127

```
119 Цикл — for (int Y = Y0; Y <= Y1; ++Y)
121   Если (GetPixel(X, Y) != Target)
123     Возвращает false
126 Возвращает true
```

<a id="sym-25330"></a>

## FAlphaBitmap::IsRowEqual

Plugins/2D/Paper2D/Source/Paper2D/Public/AlphaBitmap.h, строка 129 · function

```
bool FAlphaBitmap::IsRowEqual(int X0,int X1,int Y,int Target) const
```

AST · строки 129–139

```
131 Цикл — for (int X = X0; X <= X1; ++X)
133   Если (GetPixel(X, Y) != Target)
135     Возвращает false
138 Возвращает true
```

<a id="sym-25331"></a>

## FAlphaBitmap::IsRegionEqual

Plugins/2D/Paper2D/Source/Paper2D/Public/AlphaBitmap.h, строка 142 · function

```
bool FAlphaBitmap::IsRegionEqual(int32 X0,int32 Y0,int32 X1,int32 Y1,int32 Target) const
```

AST · строки 142–150

```
144 Объявляет — bool bEqual = true;
145 Цикл — for (int32 Y = Y0; (Y < Y1) && bEqual; ++Y)
147   Записывает в bEqual значение bEqual && IsRowEqual(X0, X1, Y, Target)
149 Возвращает bEqual
```

<a id="sym-25332"></a>

## FAlphaBitmap::IsColumnEmpty

Plugins/2D/Paper2D/Source/Paper2D/Public/AlphaBitmap.h, строка 152 · function

```
bool FAlphaBitmap::IsColumnEmpty(int X,int Y0,int Y1) const
```

Возвращает результат IsColumnEqual с аргументами X, Y0, Y1, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает IsColumnEqual(X, Y0, Y1, 0)
```

<a id="sym-25333"></a>

## FAlphaBitmap::IsRowEmpty

Plugins/2D/Paper2D/Source/Paper2D/Public/AlphaBitmap.h, строка 157 · function

```
bool FAlphaBitmap::IsRowEmpty(int X0,int X1,int Y) const
```

Возвращает результат IsRowEqual с аргументами X0, X1, Y, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает IsRowEqual(X0, X1, Y, 0)
```

<a id="sym-25334"></a>

## FAlphaBitmap::IsRegionEmpty

Plugins/2D/Paper2D/Source/Paper2D/Public/AlphaBitmap.h, строка 163 · function

```
bool FAlphaBitmap::IsRegionEmpty(int32 X0,int32 Y0,int32 X1,int32 Y1)
```

Возвращает результат IsRegionEqual с аргументами X0, Y0, X1, Y1, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает IsRegionEqual(X0, Y0, X1, Y1, 0)
```

<a id="sym-25335"></a>

## FAlphaBitmap::GetTightBounds

Plugins/2D/Paper2D/Source/Paper2D/Public/AlphaBitmap.h, строка 169 · function

```
void FAlphaBitmap::GetTightBounds(FIntPoint & OutOrigin,FIntPoint & OutDimension) const
```

AST · строки 169–176

```
171 Записывает в OutOrigin.X значение 0
172 Записывает в OutOrigin.Y значение 0
173 Записывает в OutDimension.X значение Width
174 Записывает в OutDimension.Y значение Height
175 Вызывает TightenBounds(OutOrigin, OutDimension)
```

<a id="sym-25336"></a>

## FAlphaBitmap::TightenBounds

Plugins/2D/Paper2D/Source/Paper2D/Public/AlphaBitmap.h, строка 179 · function

```
void FAlphaBitmap::TightenBounds(FIntPoint & InOutOrigin,FIntPoint & InOutDimension) const
```

AST · строки 179–207

```
181 Объявляет — int Top = InOutOrigin.Y;
182 Объявляет — int Bottom = InOutOrigin.Y + InOutDimension.Y - 1;
183 Объявляет — int Left = InOutOrigin.X;
184 Объявляет — int Right = InOutOrigin.X + InOutDimension.X - 1;
186 Цикл с условием — while (Top < Bottom && IsRowEmpty(Left, Right, Top))
188   Операция — ++Top
190 Цикл с условием — while (Bottom >= Top && IsRowEmpty(Left, Right, Bottom))
192   Операция — --Bottom
194 Цикл с условием — while (Left < Right && IsColumnEmpty(Left, Top, Bottom))
196   Операция — ++Left
198 Цикл с условием — while (Right >= Left && IsColumnEmpty(Right, Top, Bottom))
200   Операция — --Right
203 Записывает в InOutOrigin.X значение Left
204 Записывает в InOutOrigin.Y значение Top
205 Записывает в InOutDimension.X значение Right - Left + 1
206 Записывает в InOutDimension.Y значение Bottom - Top + 1
```

<a id="sym-25337"></a>

## FAlphaBitmap::DrawRectOutline

Plugins/2D/Paper2D/Source/Paper2D/Public/AlphaBitmap.h, строка 210 · function

```
void FAlphaBitmap::DrawRectOutline(int StartX,int StartY,int InWidth,int InHeight)
```

AST · строки 210–226

```
212 Объявляет — const int X0 = StartX;
213 Объявляет — const int Y0 = StartY;
214 Объявляет — const int X1 = StartX + InWidth - 1;
215 Объявляет — const int Y1 = StartY + InHeight - 1;
216 Цикл — for (int Y = Y0; Y <= Y1; ++Y)
218   Вызывает SetPixel(X0, Y, 1)
219   Вызывает SetPixel(X1, Y, 1)
221 Цикл — for (int X = X0; X <= X1; ++X)
223   Вызывает SetPixel(X, Y0, 1)
224   Вызывает SetPixel(X, Y1, 1)
```

<a id="sym-25338"></a>

## FAlphaBitmap::FillRect

Plugins/2D/Paper2D/Source/Paper2D/Public/AlphaBitmap.h, строка 228 · function

```
void FAlphaBitmap::FillRect(int StartX,int StartY,int InWidth,int InHeight)
```

AST · строки 228–241

```
230 Объявляет — const int X0 = StartX;
231 Объявляет — const int Y0 = StartY;
232 Объявляет — const int X1 = StartX + InWidth - 1;
233 Объявляет — const int Y1 = StartY + InHeight - 1;
234 Цикл — for (int Y = Y0; Y <= Y1; ++Y)
236   Цикл — for (int X = X0; X <= X1; ++X)
238     Вызывает SetPixel(X, Y, 1)
```

<a id="sym-25339"></a>

## FAlphaBitmap::FoundClosestValidPoint

Plugins/2D/Paper2D/Source/Paper2D/Public/AlphaBitmap.h, строка 244 · function

```
bool FAlphaBitmap::FoundClosestValidPoint(int StartX,int StartY,const int MaxAllowedSearchDistance,FIntPoint & OutHitPoint) const
```

AST · строки 244–296

```
247 Записывает в StartX значение FMath::Clamp(StartX, 0, Width - 1)
248 Записывает в StartY значение FMath::Clamp(StartY, 0, Height - 1)
249 Записывает в OutHitPoint.X значение StartX
250 Записывает в OutHitPoint.Y значение StartY
253 Объявляет — int RequiredSearchDistance = (FMath::Max(Width, Height) + 1) / 2;
254 Объявляет — int MaxSearchDistance = FMath::Min(RequiredSearchDistance, MaxAllowedSearchDistance);
255 Объявляет — int SearchDistance = 0;
256 Цикл с условием — while (SearchDistance < MaxSearchDistance)
258   Объявляет — int X0 = FMath::Max(StartX - SearchDistance, 0);
259   Объявляет — int X1 = FMath::Min(StartX + SearchDistance, Width - 1);
260   Объявляет — int Y0 = FMath::Max(StartY - SearchDistance, 0);
261   Объявляет — int Y1 = FMath::Min(StartY + SearchDistance, Height - 1);
263   Цикл — for (int Y = Y0; Y <= Y1; ++Y)
265     Если (GetPixel(X0, Y) != 0)
267       Записывает в OutHitPoint.X значение X0
268       Записывает в OutHitPoint.Y значение Y
269       Возвращает true
271     Если (GetPixel(X1, Y) != 0)
273       Записывает в OutHitPoint.X значение X1
274       Записывает в OutHitPoint.Y значение Y
275       Возвращает true
278   Цикл — for (int X = X0; X <= X1; ++X)
280     Если (GetPixel(X, Y0) != 0)
282       Записывает в OutHitPoint.X значение X
283       Записывает в OutHitPoint.Y значение Y0
284       Возвращает true
286     Если (GetPixel(X, Y1) != 0)
288       Записывает в OutHitPoint.X значение X
289       Записывает в OutHitPoint.Y значение Y1
290       Возвращает true
293   Обновляет SearchDistance операцией += с 1
295 Возвращает false
```

<a id="sym-25340"></a>

## FAlphaBitmap::ThresholdImage

Plugins/2D/Paper2D/Source/Paper2D/Public/AlphaBitmap.h, строка 298 · function

```
void FAlphaBitmap::ThresholdImage(int32 AlphaThreshold)
```

AST · строки 298–311

```
300 Перебор — for (uint8& Pixel : RawData)
302   Если (Pixel > AlphaThreshold)
304     Записывает в Pixel значение 1
306   Иначе
308     Записывает в Pixel значение DefaultValue
```

<a id="sym-25341"></a>

## FAlphaBitmap::ThresholdImageBothWays

Plugins/2D/Paper2D/Source/Paper2D/Public/AlphaBitmap.h, строка 314 · function

```
void FAlphaBitmap::ThresholdImageBothWays(int32 LowAlphaThreshold,int32 HighAlphaThreshold)
```

AST · строки 314–327

```
316 Перебор — for (uint8& Pixel : RawData)
318   Если (Pixel <= LowAlphaThreshold)
320     Записывает в Pixel значение 0
322   Иначе
322     Если (Pixel >= HighAlphaThreshold)
324       Записывает в Pixel значение 255
```

<a id="sym-25342"></a>

## FAlphaBitmap::AnalyzeImage

Plugins/2D/Paper2D/Source/Paper2D/Public/AlphaBitmap.h, строка 330 · function

```
void FAlphaBitmap::AnalyzeImage(int32 StartX,int32 StartY,int32 InWidth,int32 InHeight,bool & bOutHasZeros,bool & bOutHasIntermediateValues) const
```

AST · строки 330–356

```
332 Записывает в bOutHasZeros значение false
333 Записывает в bOutHasIntermediateValues значение false
335 Объявляет — const int32 X0 = StartX;
336 Объявляет — const int32 Y0 = StartY;
337 Объявляет — const int32 X1 = StartX + InWidth;
338 Объявляет — const int32 Y1 = StartY + InHeight;
339 Цикл — for (int Y = Y0; Y < Y1; ++Y)
341   Цикл — for (int X = X0; X < X1; ++X)
343     Объявляет — const uint8 Value = GetPixel(X, Y);
345     Если ((Value > 0) && (Value < 255))
347       Записывает в bOutHasIntermediateValues значение true
350     Если (Value == 0)
352       Записывает в bOutHasZeros значение true
```

<a id="sym-25343"></a>

## UMaterialExpressionSpriteTextureSampler::GetCaption

Plugins/2D/Paper2D/Source/Paper2D/Public/MaterialExpressionSpriteTextureSampler.h, строка 32 · prototype

```
UE_API void UMaterialExpressionSpriteTextureSampler::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25277)

<a id="sym-25344"></a>

## UMaterialExpressionSpriteTextureSampler::GetKeywords

Plugins/2D/Paper2D/Source/Paper2D/Public/MaterialExpressionSpriteTextureSampler.h, строка 33 · prototype

```
UE_API FText UMaterialExpressionSpriteTextureSampler::GetKeywords() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25278)

<a id="sym-25345"></a>

## UMaterialExpressionSpriteTextureSampler::CanRenameNode

Plugins/2D/Paper2D/Source/Paper2D/Public/MaterialExpressionSpriteTextureSampler.h, строка 34 · prototype

```
UE_API bool UMaterialExpressionSpriteTextureSampler::CanRenameNode() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25279)

<a id="sym-25346"></a>

## UMaterialExpressionSpriteTextureSampler::GetExpressionToolTip

Plugins/2D/Paper2D/Source/Paper2D/Public/MaterialExpressionSpriteTextureSampler.h, строка 35 · prototype

```
UE_API void UMaterialExpressionSpriteTextureSampler::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-0026.md#sym-25280)

<a id="sym-25347"></a>

## UMaterialExpressionSpriteTextureSampler::PostEditChangeProperty

Plugins/2D/Paper2D/Source/Paper2D/Public/MaterialExpressionSpriteTextureSampler.h, строка 36 · prototype

```
UE_API void UMaterialExpressionSpriteTextureSampler::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0026.md#sym-25281)

<a id="sym-25348"></a>

## UPaperFlipbookActorFactory::PostSpawnActor

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperFlipbookActorFactory.h, строка 17 · prototype

```
void UPaperFlipbookActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0027.md#sym-26049)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-25349"></a>

## UPaperFlipbookActorFactory::CanCreateActorFrom

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperFlipbookActorFactory.h, строка 18 · prototype

```
bool UPaperFlipbookActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0027.md#sym-26050)

<a id="sym-25350"></a>

## UPaperFlipbookFactory::FactoryCreateNew

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperFlipbookFactory.h, строка 23 · prototype

```
UE_API UObject * UPaperFlipbookFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0027.md#sym-26055)

Комментарий исходника

```
UFactory interface
```

<a id="sym-25351"></a>

## UPaperFlipbookThumbnailRenderer::Draw

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperFlipbookThumbnailRenderer.h, строка 17 · prototype

```
void UPaperFlipbookThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-0027.md#sym-26062)

Комментарий исходника

```
UThumbnailRenderer interface
```

<a id="sym-25352"></a>

## UPaperImporterSettings::UPaperImporterSettings

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperImporterSettings.h, строка 120 · prototype

```
UE_API UPaperImporterSettings::UPaperImporterSettings()
```

[Разбор связанной реализации](symbols-0027.md#sym-26063)

<a id="sym-25353"></a>

## UPaperImporterSettings::ShouldPickBestMaterialWhenCreatingTileMaps

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperImporterSettings.h, строка 123 · function

```
bool UPaperImporterSettings::ShouldPickBestMaterialWhenCreatingTileMaps() const
```

AST · строки 123–123

```
123 Возвращает bPickBestMaterialWhenCreatingTileMaps
```

<a id="sym-25354"></a>

## UPaperImporterSettings::RemoveSuffixFromBaseMapName

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperImporterSettings.h, строка 126 · prototype

```
UE_API FString UPaperImporterSettings::RemoveSuffixFromBaseMapName(const FString & InName) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26064)

Комментарий исходника

```
Removes the suffix from the specified name if it matches something in BaseMapTextureSuffixes
```

<a id="sym-25355"></a>

## UPaperImporterSettings::GenerateNormalMapNamesToTest

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperImporterSettings.h, строка 129 · prototype

```
UE_API void UPaperImporterSettings::GenerateNormalMapNamesToTest(const FString & InRoot,TArray<FString> & InOutNames) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26065)

Комментарий исходника

```
Generates names to test for a normal map using NormalMapTextureSuffixes
```

<a id="sym-25356"></a>

## UPaperImporterSettings::ApplyTextureSettings

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperImporterSettings.h, строка 132 · prototype

```
UE_API void UPaperImporterSettings::ApplyTextureSettings(UTexture2D * Texture) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26066)

Комментарий исходника

```
Applies the compression settings to the specified texture
```

<a id="sym-25357"></a>

## UPaperImporterSettings::ApplySettingsForSpriteInit

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperImporterSettings.h, строка 136 · prototype

```
UE_API void UPaperImporterSettings::ApplySettingsForSpriteInit(FSpriteAssetInitParameters & InitParams,ESpriteInitMaterialLightingMode LightingMode=ESpriteInitMaterialLightingMode::Automatic,ESpriteInitMaterialType MaterialTypeMode=ESpriteInitMaterialType::Automatic) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26068)

Комментарий исходника

```
Fills out the sprite init parameters with the default settings given the desired material type and lighting mode (which can both be automatic)
Note: This should be called after the texture has been set, as that will be analyzed if the lighting/material type flags are set to automatic
```

<a id="sym-25358"></a>

## UPaperImporterSettings::ApplySettingsForTileMapInit

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperImporterSettings.h, строка 139 · prototype

```
UE_API void UPaperImporterSettings::ApplySettingsForTileMapInit(UPaperTileMap * TileMap,UPaperTileSet * DefaultTileSet=nullptr,ESpriteInitMaterialLightingMode LightingMode=ESpriteInitMaterialLightingMode::Automatic,ESpriteInitMaterialType MaterialTypeMode=ESpriteInitMaterialType::Automatic,bool bCreateEmptyLayer=true) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26069)

Комментарий исходника

```
Fills out the tile map with the default settings given the desired material type and lighting mode (which can both be automatic)
```

<a id="sym-25359"></a>

## UPaperImporterSettings::AnalyzeTextureForDesiredMaterialType

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperImporterSettings.h, строка 144 · prototype

```
UE_API ESpriteInitMaterialType UPaperImporterSettings::AnalyzeTextureForDesiredMaterialType(UTexture * Texture,const FIntPoint & Offset,const FIntPoint & Dimensions) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26067)

Комментарий исходника

```
Analyzes the specified texture in the Offset..Offset+Dimensions region and returns the best kind of material
to represent the alpha content in the texture (typically masked or translucent, but can return opaque if bAnalysisCanUseOpaque is true
Note: Will return Automatic if the texture is null.
```

<a id="sym-25360"></a>

## UPaperImporterSettings::GetDefaultTranslucentMaterial

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperImporterSettings.h, строка 147 · prototype

```
UE_API UMaterialInterface * UPaperImporterSettings::GetDefaultTranslucentMaterial(bool bLit) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26070)

Комментарий исходника

```
Returns the default translucent material
```

<a id="sym-25361"></a>

## UPaperImporterSettings::GetDefaultOpaqueMaterial

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperImporterSettings.h, строка 150 · prototype

```
UE_API UMaterialInterface * UPaperImporterSettings::GetDefaultOpaqueMaterial(bool bLit) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26071)

Комментарий исходника

```
Returns the default opaque material
```

<a id="sym-25362"></a>

## UPaperImporterSettings::GetDefaultMaskedMaterial

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperImporterSettings.h, строка 153 · prototype

```
UE_API UMaterialInterface * UPaperImporterSettings::GetDefaultMaskedMaterial(bool bLit) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26072)

Комментарий исходника

```
Returns the default masked material
```

<a id="sym-25363"></a>

## UPaperImporterSettings::GetDefaultMaterial

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperImporterSettings.h, строка 157 · prototype

```
UE_API UMaterialInterface * UPaperImporterSettings::GetDefaultMaterial(ESpriteInitMaterialType MaterialType,bool bUseLitMaterial) const
```

[Разбор связанной реализации](symbols-0027.md#sym-26073)

Комментарий исходника

```
Returns the default material for the specified material type.
Input should be Masked, Opaque, or Translucent.  Automatic and LeaveAsIs will be treated like masked!
```

<a id="sym-25364"></a>

## UPaperImporterSettings::GetDefaultPixelsPerUnrealUnit

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperImporterSettings.h, строка 160 · function

```
float UPaperImporterSettings::GetDefaultPixelsPerUnrealUnit() const
```

AST · строки 160–160

```
160 Возвращает DefaultPixelsPerUnrealUnit
```

<a id="sym-25365"></a>

## UPaperSpriteActorFactory::PostSpawnActor

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperSpriteActorFactory.h, строка 17 · prototype

```
void UPaperSpriteActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0027.md#sym-26086)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-25366"></a>

## UPaperSpriteActorFactory::CanCreateActorFrom

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperSpriteActorFactory.h, строка 18 · prototype

```
bool UPaperSpriteActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0027.md#sym-26087)

<a id="sym-25367"></a>

## UPaperSpriteFactory::ConfigureProperties

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperSpriteFactory.h, строка 26 · prototype

```
bool UPaperSpriteFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0027.md#sym-26092)

Комментарий исходника

```
UFactory interface
```

<a id="sym-25368"></a>

## UPaperSpriteFactory::FactoryCreateNew

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperSpriteFactory.h, строка 27 · prototype

```
UObject * UPaperSpriteFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0027.md#sym-26093)

<a id="sym-25369"></a>

## UPaperSpriteThumbnailRenderer::Draw

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperSpriteThumbnailRenderer.h, строка 17 · prototype

```
void UPaperSpriteThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-0027.md#sym-26095)

Комментарий исходника

```
UThumbnailRenderer interface
```

<a id="sym-25370"></a>

## UPaperSpriteThumbnailRenderer::DrawFrame

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperSpriteThumbnailRenderer.h, строка 21 · prototype

```
void UPaperSpriteThumbnailRenderer::DrawFrame(class UPaperSprite * Sprite,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,FBoxSphereBounds * OverrideRenderBounds)
```

[Разбор связанной реализации](symbols-0027.md#sym-26097)

<a id="sym-25371"></a>

## UPaperSpriteThumbnailRenderer::DrawGrid

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperSpriteThumbnailRenderer.h, строка 23 · prototype

```
void UPaperSpriteThumbnailRenderer::DrawGrid(int32 X,int32 Y,uint32 Width,uint32 Height,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0027.md#sym-26096)

<a id="sym-25372"></a>

## UPaperTileMapFactory::FactoryCreateNew

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperTileMapFactory.h, строка 21 · prototype

```
UObject * UPaperTileMapFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0027.md#sym-26109)

Комментарий исходника

```
UFactory interface
```

<a id="sym-25373"></a>

## UPaperTileMapPromotionFactory::FactoryCreateNew

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperTileMapPromotionFactory.h, строка 22 · prototype

```
UObject * UPaperTileMapPromotionFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0027.md#sym-26111)

Комментарий исходника

```
UFactory interface
```

<a id="sym-25374"></a>

## UPaperTileSetFactory::FactoryCreateNew

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperTileSetFactory.h, строка 21 · prototype

```
UObject * UPaperTileSetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0027.md#sym-26113)

Комментарий исходника

```
UFactory interface
```

<a id="sym-25375"></a>

## UPaperTileSetThumbnailRenderer::Draw

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/PaperTileSetThumbnailRenderer.h, строка 17 · prototype

```
void UPaperTileSetThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-0027.md#sym-26115)

Комментарий исходника

```
UThumbnailRenderer interface
```

<a id="sym-25376"></a>

## UTerrainSplineActorFactory::PostSpawnActor

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/TerrainSplineActorFactory.h, строка 17 · prototype

```
void UTerrainSplineActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0027.md#sym-26481)

Комментарий исходника

```
UActorFactory interface
```

<a id="sym-25377"></a>

## UTerrainSplineActorFactory::CanCreateActorFrom

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/TerrainSplineActorFactory.h, строка 18 · prototype

```
bool UTerrainSplineActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0027.md#sym-26482)

<a id="sym-25378"></a>

## UTileMapActorFactory::PostSpawnActor

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/TileMapActorFactory.h, строка 17 · prototype

```
void UTileMapActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0027.md#sym-26729)

Комментарий исходника

```
UActorFactory interface
```

<a id="sym-25379"></a>

## UTileMapActorFactory::CanCreateActorFrom

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/TileMapActorFactory.h, строка 18 · prototype

```
bool UTileMapActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0027.md#sym-26730)

<a id="sym-25380"></a>

## FTileSetImportMapping::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/TileMapAssetImportData.h, строка 15 · prototype

```
FTileSetImportMapping::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-25381"></a>

## UTileMapAssetImportData::GetImportDataForTileMap

Plugins/2D/Paper2D/Source/Paper2DEditor/Classes/TileMapAssetImportData.h, строка 38 · prototype

```
UE_API UTileMapAssetImportData * UTileMapAssetImportData::GetImportDataForTileMap(class UPaperTileMap * TileMap)
```

[Разбор связанной реализации](symbols-0027.md#sym-26732)

<a id="sym-25382"></a>

## FAtlasAssetTypeActions::FAtlasAssetTypeActions

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/AtlasAssetTypeActions.cpp, строка 12 · function

```
FAtlasAssetTypeActions::FAtlasAssetTypeActions(EAssetTypeCategories::Type InAssetCategory)
```

AST · строки 12–15

```
13 Инициализирует — : MyAssetCategory(InAssetCategory)
14 Пустое тело функции.
```

<a id="sym-25383"></a>

## FAtlasAssetTypeActions::GetName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/AtlasAssetTypeActions.cpp, строка 17 · function

```
FText FAtlasAssetTypeActions::GetName() const
```

Возвращает результат LOCTEXT с аргументами "FAtlasAssetTypeActionsName", "Sprite Atlas Group". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает LOCTEXT("FAtlasAssetTypeActionsName", "Sprite Atlas Group")
```

<a id="sym-25384"></a>

## FAtlasAssetTypeActions::GetTypeColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/AtlasAssetTypeActions.cpp, строка 22 · function

```
FColor FAtlasAssetTypeActions::GetTypeColor() const
```

AST · строки 22–25

```
24 Возвращает FColor::Cyan
```

<a id="sym-25385"></a>

## FAtlasAssetTypeActions::GetSupportedClass

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/AtlasAssetTypeActions.cpp, строка 27 · function

```
UClass * FAtlasAssetTypeActions::GetSupportedClass() const
```

Возвращает результат UPaperSpriteAtlas::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает UPaperSpriteAtlas::StaticClass()
```

<a id="sym-25386"></a>

## FAtlasAssetTypeActions::OpenAssetEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/AtlasAssetTypeActions.cpp, строка 32 · function

```
void FAtlasAssetTypeActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor)
```

Передаёт управление FSimpleAssetEditor::CreateEditor с аргументами EToolkitMode::Standalone, EditWithinLevelEditor, InObjects. Сам вызов записан как отдельная инструкция.

AST · строки 32–36

```
35 Вызывает FSimpleAssetEditor::CreateEditor(EToolkitMode::Standalone, EditWithinLevelEditor, InObjects)
```

<a id="sym-25387"></a>

## FAtlasAssetTypeActions::GetCategories

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/AtlasAssetTypeActions.cpp, строка 38 · function

```
uint32 FAtlasAssetTypeActions::GetCategories()
```

AST · строки 38–41

```
40 Возвращает MyAssetCategory
```

<a id="sym-25388"></a>

## FAtlasAssetTypeActions::GetAssetDescription

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/AtlasAssetTypeActions.cpp, строка 43 · function

```
FText FAtlasAssetTypeActions::GetAssetDescription(const FAssetData & AssetData) const
```

AST · строки 43–53

```
45 Объявляет — FString Description = AssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UPaperSpriteAtlas, AtlasDescription));
46 Если (!Description.IsEmpty())
48   Вызывает Description.ReplaceInline(TEXT("\\n"), TEXT("\n"))
49   Возвращает FText::FromString(MoveTemp(Description))
52 Возвращает FText::GetEmpty()
```

<a id="sym-25389"></a>

## FAtlasAssetTypeActions::FAtlasAssetTypeActions

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/AtlasAssetTypeActions.h, строка 12 · prototype

```
FAtlasAssetTypeActions::FAtlasAssetTypeActions(EAssetTypeCategories::Type InAssetCategory)
```

[Разбор связанной реализации](symbols-0026.md#sym-25382)

<a id="sym-25390"></a>

## FAtlasAssetTypeActions::GetName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/AtlasAssetTypeActions.h, строка 15 · prototype

```
FText FAtlasAssetTypeActions::GetName() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25383)

Комментарий исходника

```
IAssetTypeActions interface
```

<a id="sym-25391"></a>

## FAtlasAssetTypeActions::GetTypeColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/AtlasAssetTypeActions.h, строка 16 · prototype

```
FColor FAtlasAssetTypeActions::GetTypeColor() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25384)

<a id="sym-25392"></a>

## FAtlasAssetTypeActions::GetSupportedClass

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/AtlasAssetTypeActions.h, строка 17 · prototype

```
UClass * FAtlasAssetTypeActions::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25385)

<a id="sym-25393"></a>

## FAtlasAssetTypeActions::OpenAssetEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/AtlasAssetTypeActions.h, строка 18 · prototype

```
void FAtlasAssetTypeActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

[Разбор связанной реализации](symbols-0026.md#sym-25386)

<a id="sym-25394"></a>

## FAtlasAssetTypeActions::GetCategories

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/AtlasAssetTypeActions.h, строка 19 · prototype

```
uint32 FAtlasAssetTypeActions::GetCategories()
```

[Разбор связанной реализации](symbols-0026.md#sym-25387)

<a id="sym-25395"></a>

## FAtlasAssetTypeActions::GetAssetDescription

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/AtlasAssetTypeActions.h, строка 20 · prototype

```
FText FAtlasAssetTypeActions::GetAssetDescription(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25388)

<a id="sym-25396"></a>

## FPaperAtlasGenerator::HandleAssetChangedEvent

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasGenerator.cpp, строка 17 · function

```
void FPaperAtlasGenerator::HandleAssetChangedEvent(UPaperSpriteAtlas * Atlas)
```

AST · строки 17–270

```
19 Объявляет — const int32 MaxAtlasDimension = 4096;
20 Операция — static_assert(MaxAtlasDimension < 16384, "PaperAtlasGenerator MaxAtlasDimension exceeds multiplier in sort key");
21 Записывает в Atlas->MaxWidth значение FMath::Clamp(Atlas->MaxWidth, 16, MaxAtlasDimension)
22 Записывает в Atlas->MaxHeight значение FMath::Clamp(Atlas->MaxHeight, 16, MaxAtlasDimension)
23 Записывает в Atlas->MipCount значение FPaperAtlasTextureHelpers::ClampMips(Atlas->MaxWidth, Atlas->MaxHeight, Atlas->MipCount)
25 Объявляет — bool bTestForAtlasImprovement = true;
28 Объявляет — bool bAtlasDimensionsChanged = Atlas->MaxWidth != Atlas->BuiltWidth || Atlas->MaxHeight != Atlas->BuiltHeight;
29 Если (bAtlasDimensionsChanged || Atlas->Padding != Atlas->BuiltPadding)
31   Записывает в Atlas->bRebuildAtlas значение true
35 Записывает в Atlas->BuiltWidth значение Atlas->MaxWidth
36 Записывает в Atlas->BuiltHeight значение Atlas->MaxHeight
37 Записывает в Atlas->BuiltPadding значение Atlas->Padding
40 Если (Atlas->bRebuildAtlas)
42   Вызывает Atlas->AtlasSlots.Empty()
43   Записывает в Atlas->NumIncrementalBuilds значение 0
44   Записывает в Atlas->bRebuildAtlas значение false
46 Иначе
49   Операция — Atlas->NumIncrementalBuilds++
53 Объявляет — TArray<UPaperSprite*> SpritesInPreviousAtlas;
54 Вызывает LoadAllReferencedSprites(Atlas, SpritesInPreviousAtlas)
57 Объявляет — TArray<UPaperSprite*> SpritesInNewAtlas;
58 Вызывает LoadAllSpritesWithAtlasGroupGUID(Atlas, SpritesInNewAtlas)
61 Объявляет — bool bWasTextureRemoved = false;
62 Перебор — for (UPaperSprite* OriginalSprite : SpritesInPreviousAtlas)
64   Если (!SpritesInNewAtlas.Contains(OriginalSprite))
66     Вызывает RemoveTextureSlotWithSprite(Atlas, OriginalSprite)
67     Записывает в bWasTextureRemoved значение true
71 Если (bWasTextureRemoved)
73   Вызывает MergeAdjacentRects(Atlas)
78 Вызывает SpritesInNewAtlas.StableSort([](UPaperSprite& A, UPaperSprite& B) { return A.GetPathName() > B.GetPathName(); } )
81 Операция — struct Local { static int32 SpriteSortValue(const UPaperSprite& Sprite) { const FVector2D SpriteSizeFloat = Sprite.GetSourceSize(); const FIntPoint SpriteSize(FMath::TruncToInt(SpriteSizeFloat.X), FMath::TruncToInt(SpriteSizeFloat.Y)); return SpriteSize.X * 16384 + SpriteSize.Y; // Sort wider textures first } }
90 Вызывает SpritesInNewAtlas.StableSort( [](UPaperSprite& A, UPaperSprite& B) { return Local::SpriteSortValue(A) > Local::SpriteSortValue(B); } )
93 Объявляет — TArray<FPaperSpriteAtlasSlot> ImprovementTestAtlas;
94 Перебор — for (UPaperSprite* Sprite : SpritesInNewAtlas)
96   Объявляет — const FVector2D SpriteSizeFloat = Sprite->GetSourceSize();
97   Объявляет — const FIntPoint SpriteSize(FMath::TruncToInt(SpriteSizeFloat.X), FMath::TruncToInt(SpriteSizeFloat.Y));
98   Объявляет — const FIntPoint PaddedSpriteSize(SpriteSize.X + Atlas->Padding * 2, SpriteSize.Y + Atlas->Padding * 2);
100   Если (Sprite->GetSourceTexture() == nullptr)
102     Вызывает UE_LOGF(LogPaper2DEditor, Error, "Sprite %ls has no source texture and cannot be packed", *(Sprite->GetPathName()))
103     Переходит к следующей итерации — continue;
108   Если ((PaddedSpriteSize.X > Atlas->MaxWidth) || (PaddedSpriteSize.Y > Atlas->MaxHeight))
111     Вызывает UE_LOGF(LogPaper2DEditor, Error, "Sprite %ls (%d x %d) can never fit into atlas %ls (%d x %d) due to maximum page size restrictions", *(Sprite->GetPathName()), SpriteSize.X, SpriteSize.Y, *(Atlas->GetPathName()), Atlas->MaxWidth, Atlas->MaxHeight)
118     Переходит к следующей итерации — continue;
121   Объявляет — bool bSpriteChanged = false;
122   Вызывает FindBestSlotForTexture(Atlas->AtlasSlots, Atlas->MaxWidth, Atlas->MaxHeight, Sprite, PaddedSpriteSize.X, PaddedSpriteSize.Y, bSpriteChanged)
123   Если (bSpriteChanged)
128   Если (bTestForAtlasImprovement)
131     Объявляет — bool bUnused = false;
132     Вызывает FindBestSlotForTexture(ImprovementTestAtlas, Atlas->MaxWidth, Atlas->MaxHeight, Sprite, PaddedSpriteSize.X, PaddedSpriteSize.Y, bSpriteChanged)
138 Если (bTestForAtlasImprovement)
140   Если (NumTexturesUsedInAtlasSlots(ImprovementTestAtlas) < NumTexturesUsedInAtlasSlots(Atlas->AtlasSlots))
142     Объявляет — const EAppReturnType::Type Choice = FMessageDialog::Open(EAppMsgType::YesNo, NSLOCTEXT("PaperEditor", "AtlasPackingImprovement", "Atlas packing can be improved significantly by repacking the entire atlas. This will require re-saving most or all sprites in this atlas.\nDo you want to do this now?"));
143     Если (Choice == EAppReturnType::Yes)
146       Записывает в Atlas->AtlasSlots значение ImprovementTestAtlas
152 Объявляет — TArray<UTexture*> RemappedAtlasTextures;
153 Объявляет — TArray<bool> RemappedAtlasForceDirty;
154 Объявляет — TArray<int32> AtlasLookupIndex;
155 Перебор — for (FPaperSpriteAtlasSlot& Slot : Atlas->AtlasSlots)
158   Цикл с условием — while (!AtlasLookupIndex.IsValidIndex(Slot.AtlasIndex))
160     Вызывает AtlasLookupIndex.Add(-1)
161     Вызывает RemappedAtlasForceDirty.Add(false)
164   Если (AtlasLookupIndex[Slot.AtlasIndex] == -1)
166     Записывает в AtlasLookupIndex[Slot.AtlasIndex] значение RemappedAtlasTextures.Num()
167     Если (Atlas->GeneratedTextures.IsValidIndex(Slot.AtlasIndex) && Atlas->GeneratedTextures[Slot.AtlasIndex] != nullptr)
169       Вызывает RemappedAtlasTextures.Add(Atlas->GeneratedTextures[Slot.AtlasIndex])
170       Вызывает RemappedAtlasForceDirty.Add(false)
172     Иначе
175       Вызывает RemappedAtlasTextures.Add(NewObject<UTexture2D>(Atlas, NAME_None, RF_Public))
176       Вызывает RemappedAtlasForceDirty.Add(true)
181   Записывает в Slot.AtlasIndex значение AtlasLookupIndex[Slot.AtlasIndex]
185 Цикл — for (int32 AtlasIndex = 0; AtlasIndex < RemappedAtlasTextures.Num(); ++AtlasIndex)
187   Объявляет — UTexture2D* AtlasTexture = Cast<UTexture2D>(RemappedAtlasTextures[AtlasIndex]);
188   Вызывает check(AtlasTexture)
192   Объявляет — const int32 AtlasWidth = Atlas->MaxWidth;
193   Объявляет — const int32 AtlasHeight = Atlas->MaxHeight;
194   Объявляет — const int32 BytesPerPixel = sizeof(FColor);
196   Объявляет — const bool bAtlasDirty = RemappedAtlasForceDirty[AtlasIndex] || (AtlasTexture->GetImportedSize() != FIntPoint(AtlasWidth, AtlasHeight));
198   Вызывает AtlasTexture->PreEditChange(nullptr)
200   Записывает в AtlasTexture->CompressionSettings значение Atlas->CompressionSettings
201   Записывает в AtlasTexture->Filter значение Atlas->Filter
202   Записывает в AtlasTexture->AddressX значение TextureAddress::TA_Clamp
203   Записывает в AtlasTexture->AddressY значение TextureAddress::TA_Clamp
204   Записывает в AtlasTexture->MipGenSettings значение TextureMipGenSettings::TMGS_LeaveExistingMips
207   Объявляет — TArray<uint8> AtlasTextureData;
208   Объявляет — int32 CurrentAtlasWidth = AtlasWidth;
209   Объявляет — int32 CurrentAtlasHeight = AtlasHeight;
210   Объявляет — int32 TotalPixels = 0;
211   Цикл — for (int32 MipIndex = 0; MipIndex < Atlas->MipCount; ++MipIndex)
213     Обновляет TotalPixels операцией += с CurrentAtlasHeight * CurrentAtlasWidth
215   Вызывает AtlasTextureData.AddZeroed(TotalPixels * BytesPerPixel)
218   Объявляет — TArray<FPaperSpriteAtlasSlot> SlotsForAtlas;
219   Перебор — for (FPaperSpriteAtlasSlot& Slot : Atlas->AtlasSlots)
221     Объявляет — UPaperSprite* SpriteBeingBuilt = Slot.SpriteRef.Get();
224     Если (Slot.AtlasIndex == AtlasIndex && SpriteBeingBuilt != nullptr)
226       Вызывает SlotsForAtlas.Add(Slot)
227       Вызывает FPaperAtlasTextureHelpers::CopySpriteToAtlasTextureData(AtlasTextureData, AtlasWidth, AtlasHeight, BytesPerPixel, Atlas->PaddingType, Atlas->Padding, SpriteBeingBuilt, Slot)
232   Если (Atlas->MipCount > 1)
234     Вызывает FPaperAtlasTextureHelpers::GenerateMipChainARGB(SlotsForAtlas, AtlasTextureData, Atlas->MipCount, AtlasWidth, AtlasHeight)
238   Вызывает AtlasTexture->Source.Init(AtlasWidth, AtlasHeight, /*NumSlices=*/ 1, Atlas->MipCount, ETextureSourceFormat::TSF_BGRA8, AtlasTextureData.GetData())
239   Вызывает AtlasTexture->PostEditChange()
243 Перебор — for (FPaperSpriteAtlasSlot& Slot : Atlas->AtlasSlots)
245   Объявляет — UPaperSprite* SpriteBeingBuilt = Slot.SpriteRef.Get();
246   Если (SpriteBeingBuilt)
248     Объявляет — UTexture2D* BakedSourceTexture = Cast<UTexture2D>(RemappedAtlasTextures[Slot.AtlasIndex]);
249     Объявляет — FVector2D BakedSourceUV = FVector2D(Slot.X + Atlas->Padding, Slot.Y + Atlas->Padding);
251     Если (SpriteBeingBuilt->BakedSourceTexture != BakedSourceTexture || SpriteBeingBuilt->BakedSourceUV != BakedSourceUV || bAtlasDimensionsChanged)
253       Вызывает SpriteBeingBuilt->Modify()
254       Записывает в SpriteBeingBuilt->BakedSourceTexture значение Cast<UTexture2D>(RemappedAtlasTextures[Slot.AtlasIndex])
255       Записывает в SpriteBeingBuilt->BakedSourceUV значение FVector2D(Slot.X + Atlas->Padding, Slot.Y + Atlas->Padding)
256       Записывает в SpriteBeingBuilt->BakedSourceDimension значение SpriteBeingBuilt->GetSourceSize()
257       Вызывает SpriteBeingBuilt->RebuildRenderData()
260       Вызывает SpriteBeingBuilt->PostEditChange()
266 Записывает в Atlas->GeneratedTextures значение RemappedAtlasTextures
269 Вызывает Atlas->MarkPackageDirty()
```

<a id="sym-25397"></a>

## FPaperAtlasGenerator::HandleAssetChangedEvent::__anon86cf14cd0102

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasGenerator.cpp, строка 78 · function

```
FPaperAtlasGenerator::HandleAssetChangedEvent::__anon86cf14cd0102(UPaperSprite& A, UPaperSprite& B)
```

Лямбда AST · строки 78–78

```
78 Захват лямбды — []
78 Возвращает A.GetPathName() > B.GetPathName()
```

<a id="sym-25398"></a>

## FPaperAtlasGenerator::HandleAssetChangedEvent::Local::SpriteSortValue

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasGenerator.cpp, строка 83 · function

```
int32 FPaperAtlasGenerator::HandleAssetChangedEvent::Local::SpriteSortValue(const UPaperSprite & Sprite)
```

AST · строки 83–88

```
85 Объявляет — const FVector2D SpriteSizeFloat = Sprite.GetSourceSize();
86 Объявляет — const FIntPoint SpriteSize(FMath::TruncToInt(SpriteSizeFloat.X), FMath::TruncToInt(SpriteSizeFloat.Y));
87 Возвращает SpriteSize.X * 16384 + SpriteSize.Y
```

<a id="sym-25399"></a>

## FPaperAtlasGenerator::HandleAssetChangedEvent::__anon86cf14cd0202

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasGenerator.cpp, строка 90 · function

```
FPaperAtlasGenerator::HandleAssetChangedEvent::__anon86cf14cd0202(UPaperSprite& A, UPaperSprite& B)
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — []
90 Возвращает Local::SpriteSortValue(A) > Local::SpriteSortValue(B)
```

<a id="sym-25400"></a>

## FPaperAtlasGenerator::HandleAssetChangedEvent

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasGenerator.h, строка 16 · prototype

```
void FPaperAtlasGenerator::HandleAssetChangedEvent(UPaperSpriteAtlas * Atlas)
```

[Разбор связанной реализации](symbols-0026.md#sym-25396)

<a id="sym-25401"></a>

## LoadAllReferencedSprites

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasHelpers.h, строка 14 · function

```
void LoadAllReferencedSprites(UPaperSpriteAtlas * AtlasGroup,TArray<UPaperSprite * > & AllSprites)
```

AST · строки 14–28

```
16 Перебор — for (FPaperSpriteAtlasSlot& Slot : AtlasGroup->AtlasSlots)
18   Объявляет — FSoftObjectPath SpriteStringRef = Slot.SpriteRef.ToSoftObjectPath();
19   Если (!SpriteStringRef.ToString().IsEmpty())
21     Объявляет — UPaperSprite* Sprite = Cast<UPaperSprite>(StaticLoadObject(UPaperSprite::StaticClass(), nullptr, *SpriteStringRef.ToString(), nullptr, LOAD_None, nullptr));
22     Если (Sprite != nullptr)
24       Вызывает AllSprites.Add(Sprite)
```

<a id="sym-25402"></a>

## LoadAllSpritesWithAtlasGroupGUID

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasHelpers.h, строка 31 · function

```
void LoadAllSpritesWithAtlasGroupGUID(UPaperSpriteAtlas * Atlas,TArray<UPaperSprite * > & SpritesInNewAtlas)
```

AST · строки 31–50

```
33 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
35 Объявляет — TArray<FAssetData> AssetList;
36 Объявляет — TMultiMap<FName, FString> TagsAndValues;
37 Вызывает TagsAndValues.Add(TEXT("AtlasGroupGUID"), Atlas->AtlasGUID.ToString(EGuidFormats::Digits))
38 Вызывает AssetRegistryModule.Get().GetAssetsByTagValues(TagsAndValues, AssetList)
40 Перебор — for (const FAssetData& SpriteRef : AssetList)
42   Если (UPaperSprite* Sprite = Cast<UPaperSprite>(SpriteRef.GetAsset()))
44     Если (Sprite->GetAtlasGroup() == Atlas)
46       Вызывает SpritesInNewAtlas.Add(Sprite)
```

<a id="sym-25403"></a>

## CreateEmptySlot

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasHelpers.h, строка 54 · function

```
int32 CreateEmptySlot(TArray<FPaperSpriteAtlasSlot> & Slots,int32 AtlasIndex,int32 X,int32 Y,int32 Width,int32 Height)
```

AST · строки 54–70

```
56 Если (Width > 0 && Height > 0)
58   Объявляет — FPaperSpriteAtlasSlot& NewSlot = Slots.AddDefaulted_GetRef();
59   Записывает в NewSlot.AtlasIndex значение AtlasIndex
60   Записывает в NewSlot.X значение X
61   Записывает в NewSlot.Y значение Y
62   Записывает в NewSlot.Width значение Width
63   Записывает в NewSlot.Height значение Height
64   Возвращает Slots.Num() - 1
66 Иначе
68   Возвращает -1
```

<a id="sym-25404"></a>

## InsertSpriteIntoSlot

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasHelpers.h, строка 74 · function

```
void InsertSpriteIntoSlot(TArray<FPaperSpriteAtlasSlot> & Slots,int SlotIndexToInsertInto,UPaperSprite * Sprite,int32 Width,int32 Height)
```

AST · строки 74–96

```
76 Объявляет — FPaperSpriteAtlasSlot& Slot = Slots[SlotIndexToInsertInto];
77 Объявляет — int32 RemainingWidth = Slot.Width - Width;
78 Объявляет — int32 RemainingHeight = Slot.Height - Height;
79 Объявляет — int32 OriginalSlotWidth = Slot.Width;
80 Объявляет — int32 OriginalSlotHeight = Slot.Height;
81 Записывает в Slot.SpriteRef значение Sprite
82 Записывает в Slot.Width значение Width
83 Записывает в Slot.Height значение Height
84 Вызывает check(RemainingWidth >= 0 && RemainingHeight >= 0)
86 Если (RemainingHeight <= RemainingWidth)
88   Вызывает CreateEmptySlot(Slots, Slot.AtlasIndex, Slot.X, Slot.Y + Height, Width, RemainingHeight)
89   Вызывает CreateEmptySlot(Slots, Slot.AtlasIndex, Slot.X + Width, Slot.Y, RemainingWidth, OriginalSlotHeight)
91 Иначе
93   Вызывает CreateEmptySlot(Slots, Slot.AtlasIndex, Slot.X, Slot.Y + Height, OriginalSlotWidth, RemainingHeight)
94   Вызывает CreateEmptySlot(Slots, Slot.AtlasIndex, Slot.X + Width, Slot.Y, RemainingWidth, Height)
```

<a id="sym-25405"></a>

## MergeAdjacentRects

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasHelpers.h, строка 98 · function

```
void MergeAdjacentRects(UPaperSpriteAtlas * AtlasGroup)
```

AST · строки 98–101

```
99 Пустое тело функции.
```

<a id="sym-25406"></a>

## RemoveTextureSlotWithSprite

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasHelpers.h, строка 103 · function

```
void RemoveTextureSlotWithSprite(UPaperSpriteAtlas * AtlasGroup,UPaperSprite * Sprite)
```

AST · строки 103–114

```
105 Объявляет — TArray<FPaperSpriteAtlasSlot>& AtlasSlots = AtlasGroup->AtlasSlots;
106 Цикл — for (int32 SlotIndex = 0; SlotIndex < AtlasSlots.Num(); ++SlotIndex)
108   Объявляет — FPaperSpriteAtlasSlot& AtlasSlot = AtlasSlots[SlotIndex];
109   Если (AtlasSlot.SpriteRef.Get() == Sprite)
111     Записывает в AtlasSlot.SpriteRef значение (UPaperSprite*)nullptr
```

<a id="sym-25407"></a>

## NumTexturesUsedInAtlasSlots

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasHelpers.h, строка 117 · function

```
int NumTexturesUsedInAtlasSlots(const TArray<FPaperSpriteAtlasSlot> & AtlasSlots)
```

AST · строки 117–126

```
119 Объявляет — TSet<int> TextureIndex;
120 Перебор — for (const FPaperSpriteAtlasSlot& Slot : AtlasSlots)
122   Вызывает TextureIndex.Add(Slot.AtlasIndex)
125 Возвращает TextureIndex.Num()
```

<a id="sym-25408"></a>

## FindBestSlotForTexture

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasHelpers.h, строка 130 · function

```
const FPaperSpriteAtlasSlot & FindBestSlotForTexture(TArray<FPaperSpriteAtlasSlot> & AtlasSlots,int32 AtlasWidth,int32 AtlasHeight,UPaperSprite * Sprite,int32 Width,int32 Height,bool & bOutSpriteChanged)
```

Границы Ctags · строки 130–217

```
132 Объявляет — int32 BestMatchIndex = -1;
133 Объявляет — int32 BestMatchScore = MAX_int32;
134 Объявляет — bool bImpossibleToFit = (Width > AtlasWidth || Height > AtlasHeight);
135 Записывает в bOutSpriteChanged значение false
138 Объявляет — TSoftObjectPtr<UPaperSprite> SpriteAssetRef = Sprite;
141 Цикл — for (int32 SlotIndex = 0; SlotIndex < AtlasSlots.Num(); ++SlotIndex)
143   Объявляет — FPaperSpriteAtlasSlot& AtlasSlot = AtlasSlots[SlotIndex];
144   Если (AtlasSlot.SpriteRef == SpriteAssetRef)
146     Если (Width <= AtlasSlot.Width && Height <= AtlasSlot.Height && !bImpossibleToFit)
150       Записывает в BestMatchIndex значение SlotIndex
151       Записывает в BestMatchScore значение -1.0f
154       Записывает в bOutSpriteChanged значение Width != AtlasSlot.Width || Height != AtlasSlot.Height
155       Выходит из ближайшего цикла или switch — break;
157     Иначе
161       Записывает в AtlasSlot.SpriteRef значение (UPaperSprite*)nullptr
162       Выходит из ближайшего цикла или switch — break;
168 Если (BestMatchIndex == -1 && !bImpossibleToFit)
170   Цикл — for (int32 SlotIndex = 0; SlotIndex < AtlasSlots.Num(); ++SlotIndex)
172     Объявляет — FPaperSpriteAtlasSlot& AtlasSlot = AtlasSlots[SlotIndex];
173     Если (Width <= AtlasSlot.Width && Height <= AtlasSlot.Height && AtlasSlot.SpriteRef.Get() == nullptr)
176       Объявляет — int32 RemainingWidth = AtlasSlot.Width - Width;
177       Объявляет — int32 RemainingHeight = AtlasSlot.Height - Height;
178       Объявляет — int32 CurrentScore = RemainingWidth * RemainingHeight;
179       Если (CurrentScore < BestMatchScore)
181         Записывает в BestMatchIndex значение SlotIndex
182         Записывает в BestMatchScore значение CurrentScore
189   Если (BestMatchIndex != -1)
191     Вызывает InsertSpriteIntoSlot(AtlasSlots, BestMatchIndex, Sprite, Width, Height)
192     Записывает в bOutSpriteChanged значение true
197 Если (BestMatchIndex == -1 && !bImpossibleToFit)
200   Объявляет — int32 LargestAtlasIndex = -1;
201   Цикл — for (int32 SlotIndex = 0; SlotIndex < AtlasSlots.Num(); ++SlotIndex)
203     Объявляет — const FPaperSpriteAtlasSlot& AtlasSlot = AtlasSlots[SlotIndex];
204     Записывает в LargestAtlasIndex значение FMath::Max(LargestAtlasIndex, AtlasSlot.AtlasIndex)
208   Записывает в BestMatchIndex значение CreateEmptySlot(AtlasSlots, LargestAtlasIndex + 1, 0, 0, AtlasWidth, AtlasHeight)
209   Вызывает check(BestMatchIndex != -1)
212   Вызывает InsertSpriteIntoSlot(AtlasSlots, BestMatchIndex, Sprite, Width, Height)
213   Записывает в bOutSpriteChanged значение true
216 Возвращает AtlasSlots[BestMatchIndex]
```

<a id="sym-25409"></a>

## FPaperAtlasTextureHelpers::CopyTextureData

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasTextureHelpers.cpp, строка 13 · function

```
void FPaperAtlasTextureHelpers::CopyTextureData(const uint8 * Source,uint8 * Dest,uint32 SizeX,uint32 SizeY,uint32 BytesPerPixel,uint32 SourceStride,uint32 DestStride)
```

AST · строки 13–25

```
15 Объявляет — const uint32 NumBytesPerRow = SizeX * BytesPerPixel;
17 Цикл — for (uint32 Y = 0; Y < SizeY; ++Y)
19   Вызывает FMemory::Memcpy( Dest + (DestStride * Y), Source + (SourceStride * Y), NumBytesPerRow )
```

<a id="sym-25410"></a>

## FPaperAtlasTextureHelpers::ReadSpriteTexture

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasTextureHelpers.cpp, строка 27 · function

```
bool FPaperAtlasTextureHelpers::ReadSpriteTexture(UTexture * SourceTexture,const FIntPoint & SourceXY,const FIntPoint & SourceSize,TArray<uint8> & TargetBuffer)
```

AST · строки 27–56

```
30 Объявляет — const int32 BytesPerPixel = 4;
31 Вызывает TargetBuffer.Empty()
32 Вызывает TargetBuffer.AddZeroed(SourceSize.X * SourceSize.Y * BytesPerPixel)
35 Вызывает check(SourceTexture)
36 Объявляет — FTextureSource& SourceData = SourceTexture->Source;
37 Объявляет — FImage SourceMip0;
38 Объявляет — const int32 MipIndex = 0;
39 Если (SourceData.GetMipImage(SourceMip0, MipIndex))
42   Вызывает SourceMip0.ChangeFormat(ERawImageFormat::BGRA8, EGammaSpace::sRGB)
44   Объявляет — uint32 BytesPerPixel = SourceMip0.GetBytesPerPixel();
45   Объявляет — const uint8* OffsetSource = SourceMip0.RawData.GetData() + (SourceXY.X + SourceXY.Y * SourceData.GetSizeX()) * BytesPerPixel;
46   Объявляет — uint8* OffsetDest = TargetBuffer.GetData();
47   Вызывает CopyTextureData(OffsetSource, OffsetDest, SourceSize.X, SourceSize.Y, BytesPerPixel, SourceData.GetSizeX() * BytesPerPixel, SourceSize.X * BytesPerPixel)
49 Иначе
51   Вызывает UE_LOGF(LogPaper2DEditor, Error, "Couldn't retrive the source texture of the Sprite texture %ls while building the atlas for the sprite.", *SourceTexture->GetName())
52   Возвращает false
55 Возвращает true
```

<a id="sym-25411"></a>

## FPaperAtlasTextureHelpers::PadSprite

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasTextureHelpers.cpp, строка 58 · function

```
void FPaperAtlasTextureHelpers::PadSprite(const FPaperSpriteAtlasSlot & Slot,EPaperSpriteAtlasPadding PaddingType,int32 Padding,const FIntPoint & SpriteSize,int32 AtlasWidth,int32 AtlasBytesPerPixel,TArray<uint8> & TextureData)
```

AST · строки 58–114

```
60 Операция — #define UE_PIXEL(PIXEL__X, PIXEL__Y) TextureData[((Slot.Y + (PIXEL__Y)) * AtlasWidth + (Slot.X + (PIXEL__X))) * AtlasBytesPerPixel + (PixelIndex)]
61 Если (PaddingType == EPaperSpriteAtlasPadding::DilateBorder)
63   Цикл — for (int32 X = 0; X < Padding; ++X)
65     Цикл — for (int32 Y = 0; Y < SpriteSize.Y + Padding * 2; ++Y)
67       Цикл — for (int32 PixelIndex = 0; PixelIndex < AtlasBytesPerPixel; ++PixelIndex)
69         Объявляет — const int32 ClampedY = Padding + FMath::Clamp(Y - Padding, 0, SpriteSize.Y - 1);
70         Записывает в UE_PIXEL(X, Y) значение UE_PIXEL(Padding, ClampedY)
71         Записывает в UE_PIXEL(Padding + SpriteSize.X + X, Y) значение UE_PIXEL(Padding + SpriteSize.X - 1, ClampedY)
75   Цикл — for (int32 Y = 0; Y < Padding; ++Y)
77     Цикл — for (int32 X = 0; X < SpriteSize.X + Padding * 2; ++X)
79       Цикл — for (int32 PixelIndex = 0; PixelIndex < AtlasBytesPerPixel; ++PixelIndex)
81         Объявляет — const int32 ClampedX = Padding + FMath::Clamp(X - Padding, 0, SpriteSize.X - 1);
82         Записывает в UE_PIXEL(X, Y) значение UE_PIXEL(ClampedX, Padding)
83         Записывает в UE_PIXEL(X, Padding + SpriteSize.Y + Y) значение UE_PIXEL(ClampedX, Padding + SpriteSize.Y - 1)
88 Иначе
88   Если (PaddingType == EPaperSpriteAtlasPadding::PadWithZero)
90     Цикл — for (int32 X = 0; X < Padding; ++X)
92       Цикл — for (int32 Y = 0; Y < SpriteSize.Y + Padding * 2; ++Y)
94         Цикл — for (int32 PixelIndex = 0; PixelIndex < AtlasBytesPerPixel; ++PixelIndex)
96           Вложенное определение — UE_PIXEL(X, Y) = 0;
97           Записывает в UE_PIXEL(Padding + SpriteSize.X + X, Y) значение 0
101     Цикл — for (int32 Y = 0; Y < Padding; ++Y)
103       Цикл — for (int32 X = 0; X < SpriteSize.X + Padding * 2; ++X)
105         Цикл — for (int32 PixelIndex = 0; PixelIndex < AtlasBytesPerPixel; ++PixelIndex)
107           Вложенное определение — UE_PIXEL(X, Y) = 0;
108           Записывает в UE_PIXEL(X, Padding + SpriteSize.Y + Y) значение 0
113 Операция — #undef UE_PIXEL
```

<a id="sym-25412"></a>

## FPaperAtlasTextureHelpers::CopySpriteToAtlasTextureData

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasTextureHelpers.cpp, строка 116 · function

```
void FPaperAtlasTextureHelpers::CopySpriteToAtlasTextureData(TArray<uint8> & TextureData,int32 AtlasWidth,int32 AtlasHeight,int32 AtlasBytesPerPixel,EPaperSpriteAtlasPadding PaddingType,int32 Padding,UPaperSprite * Sprite,const FPaperSpriteAtlasSlot & Slot)
```

AST · строки 116–126

```
118 Объявляет — const FVector2D SpriteSizeFloat = Sprite->GetSourceSize();
119 Объявляет — const FIntPoint SpriteSize(FMath::TruncToInt(Sprite->GetSourceSize().X), FMath::TruncToInt(Sprite->GetSourceSize().Y));
120 Объявляет — const FIntPoint SpriteXY(FMath::TruncToInt(Sprite->GetSourceUV().X), FMath::TruncToInt(Sprite->GetSourceUV().Y));
122 Объявляет — TArray<uint8> DummyBuffer;
123 Вызывает ReadSpriteTexture(Sprite->GetSourceTexture(), SpriteXY, SpriteSize, DummyBuffer)
125 Вызывает CopyTextureRegionToAtlasTextureData(TextureData, AtlasWidth, AtlasHeight, AtlasBytesPerPixel, PaddingType, Padding, DummyBuffer, SpriteSize, Slot)
```

<a id="sym-25413"></a>

## FPaperAtlasTextureHelpers::CopyTextureRegionToAtlasTextureData

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasTextureHelpers.cpp, строка 128 · function

```
void FPaperAtlasTextureHelpers::CopyTextureRegionToAtlasTextureData(TArray<uint8> & TextureData,int32 AtlasWidth,int32 AtlasHeight,int32 AtlasBytesPerPixel,EPaperSpriteAtlasPadding PaddingType,int32 Padding,TArray<uint8> & SourceData,const FIntPoint & SourceSize,const FPaperSpriteAtlasSlot & Slot)
```

AST · строки 128–144

```
131 Цикл — for (int32 Y = 0; Y < SourceSize.Y; ++Y)
133   Цикл — for (int32 X = 0; X < SourceSize.X; ++X)
135     Цикл — for (int32 PixelIndex = 0; PixelIndex < AtlasBytesPerPixel; ++PixelIndex)
137       Записывает в TextureData[((Slot.Y + Y + Padding) * AtlasWidth + (Slot.X + X + Padding)) * AtlasBytesPerPixel + PixelIndex] значение SourceData[(Y * SourceSize.X + X) * AtlasBytesPerPixel + PixelIndex]
143 Вызывает PadSprite(Slot, PaddingType, Padding, SourceSize, AtlasWidth, AtlasBytesPerPixel, TextureData)
```

<a id="sym-25414"></a>

## FPaperAtlasTextureHelpers::ClampMips

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasTextureHelpers.cpp, строка 146 · function

```
int32 FPaperAtlasTextureHelpers::ClampMips(int Width,int Height,int MipCount)
```

AST · строки 146–157

```
148 Объявляет — int32 NumMips = 1;
149 Цикл с условием — while (MipCount > 1 && (Width % 2) == 0 && (Height % 2) == 0)
151   Обновляет Width операцией /= с 2
152   Обновляет Height операцией /= с 2
153   Операция — MipCount--
154   Операция — NumMips++
156 Возвращает NumMips
```

<a id="sym-25415"></a>

## FPaperAtlasTextureHelpers::GenerateMipChainARGB

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasTextureHelpers.cpp, строка 159 · function

```
void FPaperAtlasTextureHelpers::GenerateMipChainARGB(const TArray<FPaperSpriteAtlasSlot> & Slots,TArray<uint8> & AtlasTextureData,int32 MipCount,int32 Width,int32 Height)
```

AST · строки 159–243

```
161 Объявляет — int32 SourceMipOffset = 0;
162 Объявляет — int32 SourceMipWidth = Width;
163 Объявляет — int32 SourceMipHeight = Height;
166 Объявляет — TArray<int8> MaskBitmap;
167 Вызывает MaskBitmap.AddZeroed(SourceMipWidth * SourceMipHeight)
168 Перебор — for (const FPaperSpriteAtlasSlot& Slot : Slots)
170   Цикл — for (int32 Y = 0; Y < Slot.Height; ++Y)
172     Цикл — for (int32 X = 0; X < Slot.Width; ++X)
174       Записывает в MaskBitmap[(Slot.Y + Y) * SourceMipWidth + (Slot.X + X)] значение 1
179 Объявляет — int32 BytesPerPixel = 4;
180 Вызывает check(BytesPerPixel == 4)
183 Объявляет — int32 TargetMipOffset = SourceMipWidth * SourceMipHeight * BytesPerPixel;
184 Объявляет — int32 TargetMipWidth = SourceMipWidth / 2;
185 Объявляет — int32 TargetMipHeight = SourceMipHeight / 2;
187 Цикл — for (int32 MipIndex = 1; MipIndex < MipCount; ++MipIndex)
189   Объявляет — int32 MipLevelSize = TargetMipHeight * TargetMipWidth * BytesPerPixel;
191   Цикл — for (int32 Y = 0; Y < TargetMipHeight; ++Y)
193     Цикл — for (int32 X = 0; X < TargetMipWidth; ++X)
195       Объявляет — int32 TotalChannelValues[4] = { 0, 0, 0, 0 };
196       Вызывает check(BytesPerPixel == 4)
198       Объявляет — int32 ValidPixelCount = 0;
199       Объявляет — int32 Mask0 = MaskBitmap[(Y * 2 + 0) * SourceMipWidth + (X * 2 + 0)];
200       Объявляет — int32 Mask1 = MaskBitmap[(Y * 2 + 0) * SourceMipWidth + (X * 2 + 1)];
201       Объявляет — int32 Mask2 = MaskBitmap[(Y * 2 + 1) * SourceMipWidth + (X * 2 + 0)];
202       Объявляет — int32 Mask3 = MaskBitmap[(Y * 2 + 1) * SourceMipWidth + (X * 2 + 1)];
203       Записывает в ValidPixelCount значение Mask0 + Mask1 + Mask2 + Mask3
205       Цикл — for (int32 PixelIndex = 0; PixelIndex < BytesPerPixel; ++PixelIndex)
207         Обновляет TotalChannelValues[PixelIndex] операцией += с AtlasTextureData[SourceMipOffset + ((Y * 2 + 0) * SourceMipWidth + (X * 2 + 0)) * BytesPerPixel + PixelIndex]
208         Обновляет TotalChannelValues[PixelIndex] операцией += с AtlasTextureData[SourceMipOffset + ((Y * 2 + 0) * SourceMipWidth + (X * 2 + 1)) * BytesPerPixel + PixelIndex]
209         Обновляет TotalChannelValues[PixelIndex] операцией += с AtlasTextureData[SourceMipOffset + ((Y * 2 + 1) * SourceMipWidth + (X * 2 + 0)) * BytesPerPixel + PixelIndex]
210         Обновляет TotalChannelValues[PixelIndex] операцией += с AtlasTextureData[SourceMipOffset + ((Y * 2 + 1) * SourceMipWidth + (X * 2 + 1)) * BytesPerPixel + PixelIndex]
213       Цикл — for (int32 PixelIndex = 0; PixelIndex < BytesPerPixel; ++PixelIndex)
215         Объявляет — uint8 TargetPixelValue = (ValidPixelCount > 0) ? (TotalChannelValues[PixelIndex] / ValidPixelCount) : 0;
216         Записывает в AtlasTextureData[TargetMipOffset + (Y * TargetMipWidth + X) * BytesPerPixel + PixelIndex] значение TargetPixelValue
222   Цикл — for (int32 Y = 0; Y < TargetMipHeight; ++Y)
224     Цикл — for (int32 X = 0; X < TargetMipWidth; ++X)
226       Объявляет — uint8 TargetPixelValue = 0;
227       Обновляет TargetPixelValue операцией |= с MaskBitmap[(Y * 2 + 0) * SourceMipWidth + (X * 2 + 0)]
228       Обновляет TargetPixelValue операцией |= с MaskBitmap[(Y * 2 + 0) * SourceMipWidth + (X * 2 + 1)]
229       Обновляет TargetPixelValue операцией |= с MaskBitmap[(Y * 2 + 1) * SourceMipWidth + (X * 2 + 0)]
230       Обновляет TargetPixelValue операцией |= с MaskBitmap[(Y * 2 + 1) * SourceMipWidth + (X * 2 + 1)]
231       Записывает в MaskBitmap[Y * TargetMipWidth + X] значение TargetPixelValue
236   Записывает в SourceMipOffset значение TargetMipOffset
237   Записывает в SourceMipWidth значение TargetMipWidth
238   Записывает в SourceMipHeight значение TargetMipHeight
239   Обновляет TargetMipOffset операцией += с MipLevelSize
240   Обновляет TargetMipWidth операцией /= с 2
241   Обновляет TargetMipHeight операцией /= с 2
```

<a id="sym-25416"></a>

## FPaperAtlasTextureHelpers::CopyTextureData

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasTextureHelpers.h, строка 16 · prototype

```
void FPaperAtlasTextureHelpers::CopyTextureData(const uint8 * Source,uint8 * Dest,uint32 SizeX,uint32 SizeY,uint32 BytesPerPixel,uint32 SourceStride,uint32 DestStride)
```

[Разбор связанной реализации](symbols-0026.md#sym-25409)

Комментарий исходника

```
Copy texture data from one 32bpp image to another
```

<a id="sym-25417"></a>

## FPaperAtlasTextureHelpers::ReadSpriteTexture

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasTextureHelpers.h, строка 19 · prototype

```
bool FPaperAtlasTextureHelpers::ReadSpriteTexture(UTexture * SourceTexture,const FIntPoint & SourceXY,const FIntPoint & SourceSize,TArray<uint8> & TargetBuffer)
```

[Разбор связанной реализации](symbols-0026.md#sym-25410)

Комментарий исходника

```
Read sprite data into the 4 bytes per pixel target array
```

<a id="sym-25418"></a>

## FPaperAtlasTextureHelpers::PadSprite

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasTextureHelpers.h, строка 22 · prototype

```
void FPaperAtlasTextureHelpers::PadSprite(const FPaperSpriteAtlasSlot & Slot,EPaperSpriteAtlasPadding PaddingType,int32 Padding,const FIntPoint & SpriteSize,int32 AtlasWidth,int32 AtlasBytesPerPixel,TArray<uint8> & TextureData)
```

[Разбор связанной реализации](symbols-0026.md#sym-25411)

Комментарий исходника

```
Fills the padding space with the correct values
```

<a id="sym-25419"></a>

## FPaperAtlasTextureHelpers::CopySpriteToAtlasTextureData

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasTextureHelpers.h, строка 25 · prototype

```
void FPaperAtlasTextureHelpers::CopySpriteToAtlasTextureData(TArray<uint8> & TextureData,int32 AtlasWidth,int32 AtlasHeight,int32 AtlasBytesPerPixel,EPaperSpriteAtlasPadding PaddingType,int32 Padding,UPaperSprite * Sprite,const FPaperSpriteAtlasSlot & Slot)
```

[Разбор связанной реализации](symbols-0026.md#sym-25412)

Комментарий исходника

```
Copies the sprite texture data at the position described by slot
```

<a id="sym-25420"></a>

## FPaperAtlasTextureHelpers::CopyTextureRegionToAtlasTextureData

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasTextureHelpers.h, строка 28 · prototype

```
void FPaperAtlasTextureHelpers::CopyTextureRegionToAtlasTextureData(TArray<uint8> & TextureData,int32 AtlasWidth,int32 AtlasHeight,int32 AtlasBytesPerPixel,EPaperSpriteAtlasPadding PaddingType,int32 Padding,TArray<uint8> & SourceData,const FIntPoint & SourceSize,const FPaperSpriteAtlasSlot & Slot)
```

[Разбор связанной реализации](symbols-0026.md#sym-25413)

Комментарий исходника

```
Copies the texture data at the position described by slot
```

<a id="sym-25421"></a>

## FPaperAtlasTextureHelpers::ClampMips

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasTextureHelpers.h, строка 30 · prototype

```
int32 FPaperAtlasTextureHelpers::ClampMips(int Width,int Height,int MipCount)
```

[Разбор связанной реализации](symbols-0026.md#sym-25414)

<a id="sym-25422"></a>

## FPaperAtlasTextureHelpers::GenerateMipChainARGB

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasTextureHelpers.h, строка 32 · prototype

```
void FPaperAtlasTextureHelpers::GenerateMipChainARGB(const TArray<FPaperSpriteAtlasSlot> & Slots,TArray<uint8> & AtlasTextureData,int32 MipCount,int32 Width,int32 Height)
```

[Разбор связанной реализации](symbols-0026.md#sym-25415)

<a id="sym-25423"></a>

## FPaperAtlasTextureHelpers::FPaperAtlasTextureHelpers

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperAtlasTextureHelpers.h, строка 35 · function

```
FPaperAtlasTextureHelpers::FPaperAtlasTextureHelpers()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-25424"></a>

## UPaperSpriteAtlasFactory::UPaperSpriteAtlasFactory

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperSpriteAtlasFactory.cpp, строка 12 · function

```
UPaperSpriteAtlasFactory::UPaperSpriteAtlasFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–20

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в SupportedClass значение UPaperSpriteAtlas::StaticClass()
17 Записывает в bCreateNew значение true
18 Записывает в bEditorImport значение false
19 Записывает в bEditAfterNew значение true
```

<a id="sym-25425"></a>

## UPaperSpriteAtlasFactory::FactoryCreateNew

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperSpriteAtlasFactory.cpp, строка 22 · function

```
UObject * UPaperSpriteAtlasFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 22–25

```
24 Возвращает NewObject<UObject>(InParent, SupportedClass, InName, Flags | RF_Transactional)
```

<a id="sym-25426"></a>

## UPaperSpriteAtlasFactory::CanCreateNew

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperSpriteAtlasFactory.cpp, строка 27 · function

```
bool UPaperSpriteAtlasFactory::CanCreateNew() const
```

AST · строки 27–30

```
29 Возвращает GetDefault<UPaperRuntimeSettings>()->bEnableSpriteAtlasGroups
```

<a id="sym-25427"></a>

## UPaperSpriteAtlasFactory::FactoryCreateNew

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperSpriteAtlasFactory.h, строка 14 · prototype

```
UObject * UPaperSpriteAtlasFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0026.md#sym-25425)

Комментарий исходника

```
UFactory interface
```

<a id="sym-25428"></a>

## UPaperSpriteAtlasFactory::CanCreateNew

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Atlasing/PaperSpriteAtlasFactory.h, строка 15 · prototype

```
bool UPaperSpriteAtlasFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25426)

<a id="sym-25429"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ContentBrowserExtensions/ContentBrowserExtensions.cpp, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPaperCBExtensions,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-25430"></a>

## DEFINE_LOG_CATEGORY

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ContentBrowserExtensions/ContentBrowserExtensions.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(LogPaperCBExtensions)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-25431"></a>

## FContentBrowserSelectedAssetExtensionBase::Execute

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ContentBrowserExtensions/ContentBrowserExtensions.cpp, строка 37 · function

```
void FContentBrowserSelectedAssetExtensionBase::Execute()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-25432"></a>

## FContentBrowserSelectedAssetExtensionBase::~FContentBrowserSelectedAssetExtensionBase

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ContentBrowserExtensions/ContentBrowserExtensions.cpp, строка 38 · function

```
FContentBrowserSelectedAssetExtensionBase::~FContentBrowserSelectedAssetExtensionBase()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-25433"></a>

## FCreateSpriteFromTextureExtension::FCreateSpriteFromTextureExtension

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ContentBrowserExtensions/ContentBrowserExtensions.cpp, строка 52 · function

```
FCreateSpriteFromTextureExtension::FCreateSpriteFromTextureExtension()
```

AST · строки 52–55

```
53 Инициализирует — : bExtractSprites(false)
54 Пустое тело функции.
```

<a id="sym-25434"></a>

## FCreateSpriteFromTextureExtension::CreateSpritesFromTextures

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ContentBrowserExtensions/ContentBrowserExtensions.cpp, строка 57 · function

```
void FCreateSpriteFromTextureExtension::CreateSpritesFromTextures(TArray<UTexture2D * > & Textures)
```

AST · строки 57–98

```
59 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
60 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
62 Объявляет — TArray<UObject*> ObjectsToSync;
64 Цикл — for (auto TextureIt = Textures.CreateConstIterator(); TextureIt; ++TextureIt)
66   Объявляет — UTexture2D* Texture = *TextureIt;
69   Объявляет — UPaperSpriteFactory* SpriteFactory = NewObject<UPaperSpriteFactory>();
70   Записывает в SpriteFactory->InitialTexture значение Texture
73   Объявляет — FString Name;
74   Объявляет — FString PackageName;
76   Если (!bExtractSprites)
79     Объявляет — const FString DefaultSuffix = TEXT("_Sprite");
80     Вызывает AssetToolsModule.Get().CreateUniqueAssetName(Texture->GetOutermost()->GetName(), DefaultSuffix, /*out*/ PackageName, /*out*/ Name)
81     Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(PackageName);
83     Если (UObject* NewAsset = AssetToolsModule.Get().CreateAsset(Name, PackagePath, UPaperSprite::StaticClass(), SpriteFactory))
85       Вызывает ObjectsToSync.Add(NewAsset)
88   Иначе
90     Вызывает SPaperExtractSpritesDialog::ShowWindow(Texture)
94 Если (ObjectsToSync.Num() > 0)
96   Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(ObjectsToSync)
```

<a id="sym-25435"></a>

## FCreateSpriteFromTextureExtension::Execute

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ContentBrowserExtensions/ContentBrowserExtensions.cpp, строка 100 · function

```
void FCreateSpriteFromTextureExtension::Execute()
```

AST · строки 100–114

```
103 Объявляет — TArray<UTexture2D*> Textures;
104 Цикл — for (auto AssetIt = SelectedAssets.CreateConstIterator(); AssetIt; ++AssetIt)
106   Объявляет — const FAssetData& AssetData = *AssetIt;
107   Если (UTexture2D* Texture = Cast<UTexture2D>(AssetData.GetAsset()))
109     Вызывает Textures.Add(Texture)
113 Вызывает CreateSpritesFromTextures(Textures)
```

<a id="sym-25436"></a>

## FConfigureTexturesForSpriteUsageExtension::Execute

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ContentBrowserExtensions/ContentBrowserExtensions.cpp, строка 119 · function

```
void FConfigureTexturesForSpriteUsageExtension::Execute()
```

AST · строки 119–130

```
122 Цикл — for (auto AssetIt = SelectedAssets.CreateConstIterator(); AssetIt; ++AssetIt)
124   Объявляет — const FAssetData& AssetData = *AssetIt;
125   Если (UTexture2D* Texture = Cast<UTexture2D>(AssetData.GetAsset()))
127     Вызывает GetDefault<UPaperImporterSettings>()->ApplyTextureSettings(Texture)
```

<a id="sym-25437"></a>

## FCreateTileSetFromTextureExtension::CreateTileSetsFromTextures

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ContentBrowserExtensions/ContentBrowserExtensions.cpp, строка 135 · function

```
void FCreateTileSetFromTextureExtension::CreateTileSetsFromTextures(TArray<UTexture2D * > & Textures)
```

AST · строки 135–168

```
137 Объявляет — const FString DefaultSuffix = TEXT("_TileSet");
139 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
140 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
142 Объявляет — TArray<UObject*> ObjectsToSync;
144 Цикл — for (auto TextureIt = Textures.CreateConstIterator(); TextureIt; ++TextureIt)
146   Объявляет — UTexture2D* Texture = *TextureIt;
149   Объявляет — UPaperTileSetFactory* TileSetFactory = NewObject<UPaperTileSetFactory>();
150   Записывает в TileSetFactory->InitialTexture значение Texture
153   Объявляет — FString Name;
154   Объявляет — FString PackageName;
155   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(Texture->GetOutermost()->GetName(), DefaultSuffix, /*out*/ PackageName, /*out*/ Name)
156   Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(PackageName);
158   Если (UObject* NewAsset = AssetToolsModule.Get().CreateAsset(Name, PackagePath, UPaperTileSet::StaticClass(), TileSetFactory))
160     Вызывает ObjectsToSync.Add(NewAsset)
164 Если (ObjectsToSync.Num() > 0)
166   Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(ObjectsToSync)
```

<a id="sym-25438"></a>

## FCreateTileSetFromTextureExtension::Execute

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ContentBrowserExtensions/ContentBrowserExtensions.cpp, строка 170 · function

```
void FCreateTileSetFromTextureExtension::Execute()
```

AST · строки 170–184

```
173 Объявляет — TArray<UTexture2D*> Textures;
174 Цикл — for (auto AssetIt = SelectedAssets.CreateConstIterator(); AssetIt; ++AssetIt)
176   Объявляет — const FAssetData& AssetData = *AssetIt;
177   Если (UTexture2D* Texture = Cast<UTexture2D>(AssetData.GetAsset()))
179     Вызывает Textures.Add(Texture)
183 Вызывает CreateTileSetsFromTextures(Textures)
```

<a id="sym-25439"></a>

## ENUM_CLASS_FLAGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ContentBrowserExtensions/ContentBrowserExtensions.cpp, строка 194 · prototype

```
ENUM_CLASS_FLAGS(ECanCreatePaper2DFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-25440"></a>

## FPaperContentBrowserExtensions_Impl::ExecuteSelectedContentFunctor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ContentBrowserExtensions/ContentBrowserExtensions.cpp, строка 202 · function

```
void FPaperContentBrowserExtensions_Impl::ExecuteSelectedContentFunctor(TSharedPtr<FContentBrowserSelectedAssetExtensionBase> SelectedAssetFunctor)
```

Передаёт управление SelectedAssetFunctor->Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает SelectedAssetFunctor->Execute()
```

<a id="sym-25441"></a>

## FPaperContentBrowserExtensions_Impl::CreateSpriteActionsSubMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ContentBrowserExtensions/ContentBrowserExtensions.cpp, строка 207 · function

```
void FPaperContentBrowserExtensions_Impl::CreateSpriteActionsSubMenu(FMenuBuilder & MenuBuilder,TArray<FAssetData> SelectedAssets,ECanCreatePaper2DFlags CanCreateFlags)
```

AST · строки 207–216

```
209 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("SpriteActionsSubMenuLabel", "Sprite Actions"), LOCTEXT("SpriteActionsSubMenuToolTip", "Sprite-related actions for this texture."), FNewMenuDelegate::CreateStatic(&FPaperContentBrowserExtensions_Impl::PopulateSpriteActionsMenu, SelectedAssets, CanCreateFlags), false, FSlateIcon(FPaperStyle::Get()->GetStyleSetName(), "ClassIcon.PaperSprite") )
```

<a id="sym-25442"></a>

## FPaperContentBrowserExtensions_Impl::PopulateSpriteActionsMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ContentBrowserExtensions/ContentBrowserExtensions.cpp, строка 218 · function

```
void FPaperContentBrowserExtensions_Impl::PopulateSpriteActionsMenu(FMenuBuilder & MenuBuilder,TArray<FAssetData> SelectedAssets,ECanCreatePaper2DFlags CanCreateFlags)
```

AST · строки 218–290

```
220 Объявляет — const FName PaperStyleSetName = FPaperStyle::Get()->GetStyleSetName();
222 Если (EnumHasAnyFlags(CanCreateFlags, ECanCreatePaper2DFlags::PaperSprite))
225   Объявляет — TSharedPtr<FCreateSpriteFromTextureExtension> SpriteCreatorFunctor = MakeShareable(new FCreateSpriteFromTextureExtension());
226   Записывает в SpriteCreatorFunctor->SelectedAssets значение SelectedAssets
228   Объявляет — FUIAction Action_CreateSpritesFromTextures( FExecuteAction::CreateStatic(&FPaperContentBrowserExtensions_Impl::ExecuteSelectedContentFunctor, StaticCastSharedPtr<FContentBrowserSelectedAssetExtensionBase>(SpriteCreatorFunctor)));
232   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CB_Extension_Texture_CreateSprite", "Create Sprite"), LOCTEXT("CB_Extension_Texture_CreateSprite_Tooltip", "Create sprites from selected textures"), FSlateIcon(PaperStyleSetName, "AssetActions.CreateSprite"), Action_CreateSpritesFromTextures, NAME_None, EUserInterfaceActionType::Button)
241   Объявляет — TSharedPtr<FCreateSpriteFromTextureExtension> SpriteExtractorFunctor = MakeShareable(new FCreateSpriteFromTextureExtension());
242   Записывает в SpriteExtractorFunctor->SelectedAssets значение SelectedAssets
243   Записывает в SpriteExtractorFunctor->bExtractSprites значение true
245   Объявляет — FUIAction Action_ExtractSpritesFromTextures( FExecuteAction::CreateStatic(&FPaperContentBrowserExtensions_Impl::ExecuteSelectedContentFunctor, StaticCastSharedPtr<FContentBrowserSelectedAssetExtensionBase>(SpriteExtractorFunctor)));
248   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CB_Extension_Texture_ExtractSprites", "Extract Sprites"), LOCTEXT("CB_Extension_Texture_ExtractSprites_Tooltip", "Extract sprites from selected textures"), FSlateIcon(PaperStyleSetName, "AssetActions.ExtractSprites"), Action_ExtractSpritesFromTextures, NAME_None, EUserInterfaceActionType::Button)
258 Объявляет — TSharedPtr<FConfigureTexturesForSpriteUsageExtension> TextureConfigFunctor = MakeShareable(new FConfigureTexturesForSpriteUsageExtension());
259 Записывает в TextureConfigFunctor->SelectedAssets значение SelectedAssets
261 Объявляет — FUIAction Action_ConfigureTexturesForSprites( FExecuteAction::CreateStatic(&FPaperContentBrowserExtensions_Impl::ExecuteSelectedContentFunctor, StaticCastSharedPtr<FContentBrowserSelectedAssetExtensionBase>(TextureConfigFunctor)));
264 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CB_Extension_Texture_ConfigureTextureForSprites", "Apply Paper2D Texture Settings"), LOCTEXT("CB_Extension_Texture_ConfigureTextureForSprites_Tooltip", "Sets compression settings and sampling modes to the defaults specified in the 'Paper2D - Import' project settings"), FSlateIcon(PaperStyleSetName, "AssetActions.ConfigureForRetroSprites"), Action_ConfigureTexturesForSprites, NAME_None, EUserInterfaceActionType::Button)
273 Если (EnumHasAnyFlags(CanCreateFlags, ECanCreatePaper2DFlags::PaperTileSet))
276   Объявляет — TSharedPtr<FCreateTileSetFromTextureExtension> TileSetCreatorFunctor = MakeShareable(new FCreateTileSetFromTextureExtension());
277   Записывает в TileSetCreatorFunctor->SelectedAssets значение SelectedAssets
279   Объявляет — FUIAction Action_CreateTileSetFromTextures( FExecuteAction::CreateStatic(&FPaperContentBrowserExtensions_Impl::ExecuteSelectedContentFunctor, StaticCastSharedPtr<FContentBrowserSelectedAssetExtensionBase>(TileSetCreatorFunctor)));
282   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CB_Extension_Texture_CreateTileSet", "Create Tile Set"), LOCTEXT("CB_Extension_Texture_CreateTileSet_Tooltip", "Create tile set from selected texture"), FSlateIcon(PaperStyleSetName, "AssetActions.CreateTileSet"), Action_CreateTileSetFromTextures, NAME_None, EUserInterfaceActionType::Button)
```

<a id="sym-25443"></a>

## FPaperContentBrowserExtensions_Impl::OnExtendContentBrowserAssetSelectionMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ContentBrowserExtensions/ContentBrowserExtensions.cpp, строка 292 · function

```
TSharedRef<FExtender> FPaperContentBrowserExtensions_Impl::OnExtendContentBrowserAssetSelectionMenu(const TArray<FAssetData> & SelectedAssets)
```

AST · строки 292–328

```
294 Объявляет — TSharedRef<FExtender> Extender(new FExtender());
297 Объявляет — bool bAnyTextures = false;
298 Цикл — for (auto AssetIt = SelectedAssets.CreateConstIterator(); AssetIt; ++AssetIt)
300   Объявляет — const FAssetData& Asset = *AssetIt;
301   Записывает в bAnyTextures значение bAnyTextures || (Asset.AssetClassPath == UTexture2D::StaticClass()->GetClassPathName())
304 Объявляет — ECanCreatePaper2DFlags CanCreateFlags= ECanCreatePaper2DFlags::None;
306 Если (CanCreatePaperSpriteAsset())
308   Вызывает EnumAddFlags(CanCreateFlags, ECanCreatePaper2DFlags::PaperSprite)
310 Объявляет — const bool bCanCreatePaperSprite = CanCreatePaperSpriteAsset();
312 Если (CanCreatePaperTileSetAsset())
314   Вызывает EnumAddFlags(CanCreateFlags, ECanCreatePaper2DFlags::PaperTileSet)
317 Если (bAnyTextures && CanCreateFlags != ECanCreatePaper2DFlags::None)
320   Вызывает Extender->AddMenuExtension( "GetAssetActions", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateStatic(&FPaperContentBrowserExtensions_Impl::CreateSpriteActionsSubMenu, SelectedAssets, CanCreateFlags))
327 Возвращает Extender
```

<a id="sym-25444"></a>

## FPaperContentBrowserExtensions_Impl::GetExtenderDelegates

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ContentBrowserExtensions/ContentBrowserExtensions.cpp, строка 330 · function

```
TArray<FContentBrowserMenuExtender_SelectedAssets> & FPaperContentBrowserExtensions_Impl::GetExtenderDelegates()
```

Границы Ctags · строки 330–334

```
332 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
333 Возвращает ContentBrowserModule.GetAllAssetViewContextMenuExtenders()
```

<a id="sym-25445"></a>

## FPaperContentBrowserExtensions_Impl::CanCreatePaperSpriteAsset

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ContentBrowserExtensions/ContentBrowserExtensions.cpp, строка 336 · function

```
bool FPaperContentBrowserExtensions_Impl::CanCreatePaperSpriteAsset()
```

AST · строки 336–339

```
338 Возвращает IAssetTools::Get().GetAssetClassPathPermissionList(EAssetClassAction::CreateAsset)->PassesFilter(UPaperSprite::StaticClass()->GetClassPathName().ToString())
```

<a id="sym-25446"></a>

## FPaperContentBrowserExtensions_Impl::CanCreatePaperTileSetAsset

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ContentBrowserExtensions/ContentBrowserExtensions.cpp, строка 341 · function

```
bool FPaperContentBrowserExtensions_Impl::CanCreatePaperTileSetAsset()
```

AST · строки 341–344

```
343 Возвращает IAssetTools::Get().GetAssetClassPathPermissionList(EAssetClassAction::CreateAsset)->PassesFilter(UPaperTileSet::StaticClass()->GetClassPathName().ToString())
```

<a id="sym-25447"></a>

## FPaperContentBrowserExtensions::InstallHooks

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ContentBrowserExtensions/ContentBrowserExtensions.cpp, строка 350 · function

```
void FPaperContentBrowserExtensions::InstallHooks()
```

AST · строки 350–357

```
352 Записывает в ContentBrowserExtenderDelegate значение FContentBrowserMenuExtender_SelectedAssets::CreateStatic(&FPaperContentBrowserExtensions_Impl::OnExtendContentBrowserAssetSelectionMenu)
354 Объявляет — TArray<FContentBrowserMenuExtender_SelectedAssets>& CBMenuExtenderDelegates = FPaperContentBrowserExtensions_Impl::GetExtenderDelegates();
355 Вызывает CBMenuExtenderDelegates.Add(ContentBrowserExtenderDelegate)
356 Записывает в ContentBrowserExtenderDelegateHandle значение CBMenuExtenderDelegates.Last().GetHandle()
```

<a id="sym-25448"></a>

## FPaperContentBrowserExtensions::RemoveHooks

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ContentBrowserExtensions/ContentBrowserExtensions.cpp, строка 359 · function

```
void FPaperContentBrowserExtensions::RemoveHooks()
```

AST · строки 359–363

```
361 Объявляет — TArray<FContentBrowserMenuExtender_SelectedAssets>& CBMenuExtenderDelegates = FPaperContentBrowserExtensions_Impl::GetExtenderDelegates();
362 Вызывает CBMenuExtenderDelegates.RemoveAll([](const FContentBrowserMenuExtender_SelectedAssets& Delegate){ return Delegate.GetHandle() == ContentBrowserExtenderDelegateHandle; })
```

<a id="sym-25449"></a>

## FPaperContentBrowserExtensions::RemoveHooks::__anon89558b640102

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ContentBrowserExtensions/ContentBrowserExtensions.cpp, строка 362 · function

```
FPaperContentBrowserExtensions::RemoveHooks::__anon89558b640102(const FContentBrowserMenuExtender_SelectedAssets& Delegate)
```

Лямбда AST · строки 362–362

```
362 Захват лямбды — []
362 Возвращает Delegate.GetHandle() == ContentBrowserExtenderDelegateHandle
```

<a id="sym-25450"></a>

## FPaperContentBrowserExtensions::InstallHooks

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ContentBrowserExtensions/ContentBrowserExtensions.h, строка 10 · prototype

```
void FPaperContentBrowserExtensions::InstallHooks()
```

[Разбор связанной реализации](symbols-0026.md#sym-25447)

<a id="sym-25451"></a>

## FPaperContentBrowserExtensions::RemoveHooks

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ContentBrowserExtensions/ContentBrowserExtensions.h, строка 11 · prototype

```
void FPaperContentBrowserExtensions::RemoveHooks()
```

[Разбор связанной реализации](symbols-0026.md#sym-25448)

<a id="sym-25452"></a>

## UPaperExtractSpritesSettings::UPaperExtractSpritesSettings

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/PaperExtractSpritesSettings.cpp, строка 7 · function

```
UPaperExtractSpritesSettings::UPaperExtractSpritesSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–13

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в OutlineColor значение FLinearColor::Yellow
11 Записывает в ViewportTextureTint значение FLinearColor::Gray
12 Записывает в BackgroundColor значение FLinearColor(0.1f, 0.1f, 0.1f)
```

<a id="sym-25453"></a>

## UPaperExtractSpriteGridSettings::UPaperExtractSpriteGridSettings

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/PaperExtractSpritesSettings.cpp, строка 15 · function

```
UPaperExtractSpriteGridSettings::UPaperExtractSpriteGridSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-25454"></a>

## UPaperExtractSpritesSettings::UPaperExtractSpritesSettings

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/PaperExtractSpritesSettings.h, строка 52 · prototype

```
UPaperExtractSpritesSettings::UPaperExtractSpritesSettings(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0026.md#sym-25452)

<a id="sym-25455"></a>

## UPaperExtractSpriteGridSettings::UPaperExtractSpriteGridSettings

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/PaperExtractSpritesSettings.h, строка 96 · prototype

```
UPaperExtractSpriteGridSettings::UPaperExtractSpriteGridSettings(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0026.md#sym-25453)

<a id="sym-25456"></a>

## FPaperExtractSpritesViewportClient::FPaperExtractSpritesViewportClient

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.cpp, строка 37 · function

```
FPaperExtractSpritesViewportClient::FPaperExtractSpritesViewportClient(UTexture2D * Texture,const TArray<FPaperExtractedSprite> & InExtractedSprites,const UPaperExtractSpritesSettings * InSettings)
```

AST · строки 37–42

```
38 Инициализирует — : TextureBeingExtracted(Texture) , ExtractedSprites(InExtractedSprites) , Settings(InSettings)
41 Пустое тело функции.
```

<a id="sym-25457"></a>

## FPaperExtractSpritesViewportClient::Draw

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.cpp, строка 45 · prototype

```
void FPaperExtractSpritesViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0026.md#sym-25460)

Комментарий исходника

```
FViewportClient interface
```

<a id="sym-25458"></a>

## FPaperExtractSpritesViewportClient::GetBackgroundColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.cpp, строка 46 · prototype

```
FLinearColor FPaperExtractSpritesViewportClient::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25461)

<a id="sym-25459"></a>

## FPaperExtractSpritesViewportClient::DrawRectangle

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.cpp, строка 55 · prototype

```
void FPaperExtractSpritesViewportClient::DrawRectangle(FCanvas * Canvas,const FLinearColor & Color,const FIntRect & Rect)
```

[Разбор связанной реализации](symbols-0026.md#sym-25462)

<a id="sym-25460"></a>

## FPaperExtractSpritesViewportClient::Draw

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.cpp, строка 58 · function

```
void FPaperExtractSpritesViewportClient::Draw(FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 58–89

```
61 Вызывает Canvas->Clear(GetBackgroundColor())
63 Если (UTexture2D* Texture = TextureBeingExtracted.Get())
65   Вызывает FTextureCompilingManager::Get().FinishCompilation({Texture})
67   Объявляет — const bool bUseTranslucentBlend = Texture->HasAlphaChannel();
70   Вызывает Texture->SetForceMipLevelsToBeResident(30.0f)
71   Вызывает Texture->WaitForStreaming()
73   Объявляет — FLinearColor TextureDrawColor = Settings->ViewportTextureTint;
75   Объявляет — const FLinearColor RectOutlineColor = Settings->OutlineColor;
77   Объявляет — const float XPos = -ZoomPos.X * ZoomAmount;
78   Объявляет — const float YPos = -ZoomPos.Y * ZoomAmount;
79   Объявляет — const float Width = Texture->GetSurfaceWidth() * ZoomAmount;
80   Объявляет — const float Height = Texture->GetSurfaceHeight() * ZoomAmount;
82   Вызывает Canvas->DrawTile(XPos, YPos, Width, Height, 0.0f, 0.0f, 1.0f, 1.0f, TextureDrawColor, Texture->GetResource(), bUseTranslucentBlend)
84   Перебор — for (FPaperExtractedSprite Sprite : ExtractedSprites)
86     Вызывает DrawRectangle(Canvas, RectOutlineColor, Sprite.Rect)
```

<a id="sym-25461"></a>

## FPaperExtractSpritesViewportClient::GetBackgroundColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.cpp, строка 91 · function

```
FLinearColor FPaperExtractSpritesViewportClient::GetBackgroundColor() const
```

AST · строки 91–101

```
93 Если (Settings != nullptr)
95   Возвращает Settings->BackgroundColor
97 Иначе
99   Возвращает FEditorViewportClient::GetBackgroundColor()
```

<a id="sym-25462"></a>

## FPaperExtractSpritesViewportClient::DrawRectangle

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.cpp, строка 104 · function

```
void FPaperExtractSpritesViewportClient::DrawRectangle(FCanvas * Canvas,const FLinearColor & Color,const FIntRect & Rect)
```

AST · строки 104–120

```
106 Объявляет — FVector2D TopLeft(-ZoomPos.X * ZoomAmount + Rect.Min.X * ZoomAmount, -ZoomPos.Y * ZoomAmount + Rect.Min.Y * ZoomAmount);
107 Объявляет — FVector2D BottomRight(-ZoomPos.X * ZoomAmount + Rect.Max.X * ZoomAmount, -ZoomPos.Y * ZoomAmount + Rect.Max.Y * ZoomAmount);
108 Объявляет — FVector2D RectVertices[4];
109 Записывает в RectVertices[0] значение FVector2D(TopLeft.X, TopLeft.Y)
110 Записывает в RectVertices[1] значение FVector2D(BottomRight.X, TopLeft.Y)
111 Записывает в RectVertices[2] значение FVector2D(BottomRight.X, BottomRight.Y)
112 Записывает в RectVertices[3] значение FVector2D(TopLeft.X, BottomRight.Y)
113 Цикл — for (int32 RectVertexIndex = 0; RectVertexIndex < 4; ++RectVertexIndex)
115   Объявляет — const int32 NextVertexIndex = (RectVertexIndex + 1) % 4;
116   Объявляет — FCanvasLineItem RectLine(RectVertices[RectVertexIndex], RectVertices[NextVertexIndex]);
117   Вызывает RectLine.SetColor(Color)
118   Вызывает Canvas->DrawItem(RectLine)
```

<a id="sym-25463"></a>

## SPaperExtractSpritesViewport::~SPaperExtractSpritesViewport

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.cpp, строка 125 · function

```
SPaperExtractSpritesViewport::~SPaperExtractSpritesViewport()
```

Выполняет присваивание TypedViewportClient из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–128

```
127 Записывает в TypedViewportClient значение nullptr
```

<a id="sym-25464"></a>

## SPaperExtractSpritesViewport::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.cpp, строка 130 · function

```
void SPaperExtractSpritesViewport::Construct(const FArguments & InArgs,UTexture2D * InTexture,const TArray<FPaperExtractedSprite> & ExtractedSprites,const UPaperExtractSpritesSettings * Settings,SPaperExtractSpritesDialog * InDialog)
```

AST · строки 130–145

```
132 Записывает в TexturePtr значение InTexture
133 Записывает в Dialog значение InDialog
135 Записывает в TypedViewportClient значение MakeShareable(new FPaperExtractSpritesViewportClient(InTexture, ExtractedSprites, Settings))
137 Вызывает SPaperEditorViewport::Construct( SPaperEditorViewport::FArguments(), TypedViewportClient.ToSharedRef())
142 Вызывает ViewportWidget->SetVisibility(EVisibility::HitTestInvisible)
144 Вызывает Invalidate()
```

<a id="sym-25465"></a>

## SPaperExtractSpritesViewport::GetTitleText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.cpp, строка 147 · function

```
FText SPaperExtractSpritesViewport::GetTitleText() const
```

AST · строки 147–150

```
149 Возвращает FText::FromString(TexturePtr->GetName())
```

<a id="sym-25466"></a>

## SPaperExtractSpritesDialog::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.cpp, строка 155 · function

```
void SPaperExtractSpritesDialog::Construct(const FArguments & InArgs,UTexture2D * InSourceTexture)
```

AST · строки 155–240

```
157 Записывает в SourceTexture значение InSourceTexture
158 Записывает в bDirtyExtractedSprites значение false
160 Записывает в ExtractSpriteSettings значение NewObject<UPaperExtractSpritesSettings>()
161 Вызывает ExtractSpriteSettings->AddToRoot()
162 Записывает в ExtractSpriteSettings->NamingTemplate значение "Sprite_{0}"
164 Записывает в ExtractSpriteGridSettings значение NewObject<UPaperExtractSpriteGridSettings>()
165 Вызывает ExtractSpriteGridSettings->AddToRoot()
166 Записывает в ExtractSpriteGridSettings->CellWidth значение InSourceTexture->GetImportedSize().X
167 Записывает в ExtractSpriteGridSettings->CellHeight значение InSourceTexture->GetImportedSize().Y
169 Вызывает PreviewExtractedSprites()
171 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
172 Объявляет — FDetailsViewArgs DetailsViewArgs;
173 Записывает в DetailsViewArgs.bAllowSearch значение false
174 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
175 Записывает в DetailsViewArgs.bHideSelectionTip значение true
176 Записывает в MainPropertyView значение EditModule.CreateDetailView(DetailsViewArgs)
177 Вызывает MainPropertyView->SetObject(ExtractSpriteSettings)
178 Вызывает MainPropertyView->OnFinishedChangingProperties().AddSP(this, &SPaperExtractSpritesDialog::OnFinishedChangingProperties)
180 Записывает в DetailsPropertyView значение EditModule.CreateDetailView(DetailsViewArgs)
181 Вызывает DetailsPropertyView->OnFinishedChangingProperties().AddSP(this, &SPaperExtractSpritesDialog::OnFinishedChangingProperties)
183 Вызывает SetDetailsViewForActiveMode()
185 Объявляет — TSharedRef<SPaperExtractSpritesViewport> Viewport = SNew(SPaperExtractSpritesViewport, SourceTexture, ExtractedSprites, ExtractSpriteSettings, this);
187 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(0.0f, 3.0f, 1.0f, 0.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ Viewport ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(2.0f) .AutoHeight() [ MainPropertyView.ToSharedRef() ] + SVerticalBox::Slot() .Padding(2.0f) .FillHeight(1.0f) [ DetailsPropertyView.ToSharedRef() ] + SVerticalBox::Slot() .Padding(FMargin(16)) .HAlign(HAlign_Right) .AutoHeight() [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) + SUniformGridPanel::Slot(0, 0) [ SNew(SPrimaryButton) .Text(LOCTEXT("PaperExtractSpritesExtractButton", "Extract...")) .OnClicked(this, &SPaperExtractSpritesDialog::ExtractClicked) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .Text(LOCTEXT("PaperExtractSpritesCancelButton", "Cancel")) .TextStyle(FAppStyle::Get(), "DialogButtonText") .HAlign(HAlign_Center) .OnClicked(this, &SPaperExtractSpritesDialog::CancelClicked) ] ] ] ] ]
```

<a id="sym-25467"></a>

## SPaperExtractSpritesDialog::~SPaperExtractSpritesDialog

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.cpp, строка 242 · function

```
SPaperExtractSpritesDialog::~SPaperExtractSpritesDialog()
```

AST · строки 242–253

```
244 Если (ExtractSpriteSettings && ExtractSpriteSettings->IsValidLowLevel())
246   Вызывает ExtractSpriteSettings->RemoveFromRoot()
249 Если (ExtractSpriteGridSettings && ExtractSpriteGridSettings->IsValidLowLevel())
251   Вызывает ExtractSpriteGridSettings->RemoveFromRoot()
```

<a id="sym-25468"></a>

## SPaperExtractSpritesDialog::ShowWindow

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.cpp, строка 255 · function

```
bool SPaperExtractSpritesDialog::ShowWindow(UTexture2D * SourceTexture)
```

AST · строки 255–280

```
257 Объявляет — const FText TitleText = NSLOCTEXT("Paper2D", "Paper2D_ExtractSprites", "Extract sprites");
259 Объявляет — TSharedRef<SWindow> ExtractSpritesWindow = SNew(SWindow) .Title(TitleText) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(1000.f, 700.f)) .AutoCenter(EAutoCenter::PreferredWorkArea) .SupportsMinimize(false);
266 Объявляет — TSharedRef<SPaperExtractSpritesDialog> PaperExtractSpritesDialog = SNew(SPaperExtractSpritesDialog, SourceTexture);
268 Вызывает ExtractSpritesWindow->SetContent(PaperExtractSpritesDialog)
269 Объявляет — TSharedPtr<SWindow> RootWindow = FGlobalTabmanager::Get()->GetRootWindow();
270 Если (RootWindow.IsValid())
272   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(ExtractSpritesWindow, RootWindow.ToSharedRef())
274 Иначе
276   Вызывает FSlateApplication::Get().AddWindow(ExtractSpritesWindow)
279 Возвращает false
```

<a id="sym-25469"></a>

## SPaperExtractSpritesDialog::PreviewExtractedSprites

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.cpp, строка 283 · function

```
void SPaperExtractSpritesDialog::PreviewExtractedSprites()
```

AST · строки 283–395

```
285 Объявляет — FString NamingTemplate = ExtractSpriteSettings->NamingTemplate;
286 Если (NamingTemplate.Find(TEXT("{0}")) == INDEX_NONE)
288   Вызывает NamingTemplate.Append(TEXT("_{0}"))
290 Объявляет — int32 ExtractedRectIndex = ExtractSpriteSettings->NamingStartIndex;
292 Объявляет — const FString DefaultSuffix = TEXT("Sprite");
293 Если (ExtractSpriteSettings->SpriteExtractMode == ESpriteExtractMode::Auto)
295   Вызывает ExtractedSprites.Empty()
298   Объявляет — TArray<FIntRect> ExtractedRects;
299   Вызывает UPaperSprite::ExtractRectsFromTexture(SourceTexture, /*out*/ ExtractedRects)
302   Операция — struct FRectangleSortHelper { FRectangleSortHelper(TArray<FIntRect>& InOutSprites) { // Sort by Y, then by X (top left corner), descending order (so we can use it as a stack from the top row down) TArray<FIntRect> SpritesLeft = InOutSprites; SpritesLeft.Sort([](const FIntRect& A, const FIntRect& B) { return (A.Min.Y == B.Min.Y) ? (A.Min.X > B.Min.X) : (A.Min.Y > B.Min.Y); }); InOutSprites.Reset(); // Start pulling sprites out, the first one in each row will dominate remaining ones and cause them to get labeled TArray<FIntRect> DominatedSprites; DominatedSprites.Empty(SpritesLeft.Num()); while (SpritesLeft.Num()) { FIntRect DominatingSprite = SpritesLeft.Pop(EAllowShrinking::No); DominatedSprites.Add(DominatingSprite); // Find the sprites that are dominated (intersect the infinite horizontal band described by the dominating sprite) for (int32 Index = 0; Index < SpritesLeft.Num();) { const FIntRect& CurElement = SpritesLeft[Index]; if ((CurElement.Min.Y <= DominatingSprite.Max.Y) && (CurElement.Max.Y >= DominatingSprite.Min.Y)) { DominatedSprites.Add(CurElement); SpritesLeft.RemoveAt(Index, /*Count=*/ 1, EAllowShrinking::No); } else { ++Index; } } // Sort the sprites in the band by X and add them to the result DominatedSprites.Sort([](const FIntRect& A, const FIntRect& B) { return (A.Min.X < B.Min.X); }); InOutSprites.Append(DominatedSprites); DominatedSprites.Reset(); } } }
341   Объявляет — FRectangleSortHelper RectSorter(ExtractedRects);
343   Перебор — for (FIntRect Rect : ExtractedRects)
345     Объявляет — FPaperExtractedSprite* Sprite = new(ExtractedSprites)FPaperExtractedSprite();
346     Записывает в Sprite->Rect значение Rect
347     Записывает в Sprite->Name значение NamingTemplate
348     Вызывает Sprite->Name.ReplaceInline(TEXT("{0}"), *FString::Printf(TEXT("%d"), ExtractedRectIndex))
350     Операция — ExtractedRectIndex++
353 Иначе
356   Вызывает ExtractedSprites.Empty()
357   Если (SourceTexture != nullptr)
359     Объявляет — const FIntPoint TextureSize(SourceTexture->GetImportedSize());
360     Объявляет — const int32 TextureWidth = TextureSize.X;
361     Объявляет — const int32 TextureHeight = TextureSize.Y;
363     Объявляет — const int32 EffectiveCellWidth = FMath::Clamp(ExtractSpriteGridSettings->CellWidth, 1, TextureWidth);
364     Объявляет — const int32 EffectiveCellHeight = FMath::Clamp(ExtractSpriteGridSettings->CellHeight, 1, TextureHeight);
366     Объявляет — int NumExtractedCellsY = 0;
367     Цикл — for (int32 Y = ExtractSpriteGridSettings->MarginY; Y + EffectiveCellHeight <= TextureHeight; Y += EffectiveCellHeight + ExtractSpriteGridSettings->SpacingY)
369       Объявляет — int NumExtractedCellsX = 0;
370       Цикл — for (int32 X = ExtractSpriteGridSettings->MarginX; X + EffectiveCellWidth <= TextureWidth; X += EffectiveCellWidth + ExtractSpriteGridSettings->SpacingX)
372         Объявляет — FPaperExtractedSprite* Sprite = new(ExtractedSprites)FPaperExtractedSprite();
373         Записывает в Sprite->Rect значение FIntRect(X, Y, X + EffectiveCellWidth, Y + EffectiveCellHeight)
375         Записывает в Sprite->Name значение NamingTemplate
376         Вызывает Sprite->Name.ReplaceInline(TEXT("{0}"), *FString::Printf(TEXT("%d"), ExtractedRectIndex))
378         Операция — ExtractedRectIndex++
380         Операция — ++NumExtractedCellsX
381         Если (ExtractSpriteGridSettings->NumCellsX > 0 && NumExtractedCellsX >= ExtractSpriteGridSettings->NumCellsX)
383           Выходит из ближайшего цикла или switch — break;
387       Операция — ++NumExtractedCellsY
388       Если (ExtractSpriteGridSettings->NumCellsY > 0 && NumExtractedCellsY >= ExtractSpriteGridSettings->NumCellsY)
390         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-25470"></a>

## SPaperExtractSpritesDialog::PreviewExtractedSprites::FRectangleSortHelper::FRectangleSortHelper

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.cpp, строка 304 · function

```
SPaperExtractSpritesDialog::PreviewExtractedSprites::FRectangleSortHelper::FRectangleSortHelper(TArray<FIntRect> & InOutSprites)
```

AST · строки 304–339

```
307 Объявляет — TArray<FIntRect> SpritesLeft = InOutSprites;
308 Вызывает SpritesLeft.Sort([](const FIntRect& A, const FIntRect& B) { return (A.Min.Y == B.Min.Y) ? (A.Min.X > B.Min.X) : (A.Min.Y > B.Min.Y); })
309 Вызывает InOutSprites.Reset()
312 Объявляет — TArray<FIntRect> DominatedSprites;
313 Вызывает DominatedSprites.Empty(SpritesLeft.Num())
314 Цикл с условием — while (SpritesLeft.Num())
316   Объявляет — FIntRect DominatingSprite = SpritesLeft.Pop(EAllowShrinking::No);
317   Вызывает DominatedSprites.Add(DominatingSprite)
320   Цикл — for (int32 Index = 0; Index < SpritesLeft.Num();)
322     Объявляет — const FIntRect& CurElement = SpritesLeft[Index];
323     Если ((CurElement.Min.Y <= DominatingSprite.Max.Y) && (CurElement.Max.Y >= DominatingSprite.Min.Y))
325       Вызывает DominatedSprites.Add(CurElement)
326       Вызывает SpritesLeft.RemoveAt(Index, /*Count=*/ 1, EAllowShrinking::No)
328     Иначе
330       Операция — ++Index
335   Вызывает DominatedSprites.Sort([](const FIntRect& A, const FIntRect& B) { return (A.Min.X < B.Min.X); })
336   Вызывает InOutSprites.Append(DominatedSprites)
337   Вызывает DominatedSprites.Reset()
```

<a id="sym-25471"></a>

## SPaperExtractSpritesDialog::PreviewExtractedSprites::FRectangleSortHelper::FRectangleSortHelper::__anond5182bcb0102

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.cpp, строка 308 · function

```
SPaperExtractSpritesDialog::PreviewExtractedSprites::FRectangleSortHelper::FRectangleSortHelper::__anond5182bcb0102(const FIntRect& A, const FIntRect& B)
```

Лямбда AST · строки 308–308

```
308 Захват лямбды — []
308 Возвращает (A.Min.Y == B.Min.Y) ? (A.Min.X > B.Min.X) : (A.Min.Y > B.Min.Y)
```

<a id="sym-25472"></a>

## SPaperExtractSpritesDialog::PreviewExtractedSprites::FRectangleSortHelper::FRectangleSortHelper::__anond5182bcb0202

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.cpp, строка 335 · function

```
SPaperExtractSpritesDialog::PreviewExtractedSprites::FRectangleSortHelper::FRectangleSortHelper::__anond5182bcb0202(const FIntRect& A, const FIntRect& B)
```

Лямбда AST · строки 335–335

```
335 Захват лямбды — []
335 Возвращает (A.Min.X < B.Min.X)
```

<a id="sym-25473"></a>

## SPaperExtractSpritesDialog::OnFinishedChangingProperties

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.cpp, строка 397 · function

```
void SPaperExtractSpritesDialog::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 397–420

```
399 Если (PropertyChangedEvent.Property != nullptr)
401   Объявляет — const FName PropertyName(PropertyChangedEvent.Property->GetFName());
403   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPaperExtractSpritesSettings, NamingTemplate) || PropertyName == GET_MEMBER_NAME_CHECKED(UPaperExtractSpritesSettings, NamingStartIndex))
406     Записывает в bDirtyExtractedSprites значение true
408   Иначе
408     Если (PropertyName != GET_MEMBER_NAME_CHECKED(UPaperExtractSpritesSettings, OutlineColor) && PropertyName != GET_MEMBER_NAME_CHECKED(UPaperExtractSpritesSettings, BackgroundColor) && PropertyName != GET_MEMBER_NAME_CHECKED(UPaperExtractSpritesSettings, ViewportTextureTint))
412       Вызывает PreviewExtractedSprites()
415   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPaperExtractSpritesSettings, SpriteExtractMode))
417     Вызывает SetDetailsViewForActiveMode()
```

<a id="sym-25474"></a>

## SPaperExtractSpritesDialog::ExtractClicked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.cpp, строка 422 · function

```
FReply SPaperExtractSpritesDialog::ExtractClicked()
```

AST · строки 422–434

```
424 Если (bDirtyExtractedSprites)
426   Записывает в bDirtyExtractedSprites значение false
427   Вызывает PreviewExtractedSprites()
430 Вызывает CreateExtractedSprites()
432 Вызывает CloseContainingWindow()
433 Возвращает FReply::Handled()
```

<a id="sym-25475"></a>

## SPaperExtractSpritesDialog::CancelClicked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.cpp, строка 436 · function

```
FReply SPaperExtractSpritesDialog::CancelClicked()
```

AST · строки 436–440

```
438 Вызывает CloseContainingWindow()
439 Возвращает FReply::Handled()
```

<a id="sym-25476"></a>

## SPaperExtractSpritesDialog::CloseContainingWindow

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.cpp, строка 442 · function

```
void SPaperExtractSpritesDialog::CloseContainingWindow()
```

AST · строки 442–449

```
444 Объявляет — TSharedPtr<SWindow> ContainingWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
445 Если (ContainingWindow.IsValid())
447   Вызывает ContainingWindow->RequestDestroyWindow()
```

<a id="sym-25477"></a>

## SPaperExtractSpritesDialog::CreateExtractedSprites

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.cpp, строка 451 · function

```
void SPaperExtractSpritesDialog::CreateExtractedSprites()
```

AST · строки 451–502

```
453 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
454 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
456 Объявляет — TArray<UObject*> ObjectsToSync;
459 Объявляет — UPaperSpriteFactory* SpriteFactory = NewObject<UPaperSpriteFactory>();
460 Записывает в SpriteFactory->InitialTexture значение SourceTexture
463 Объявляет — FString Name;
464 Объявляет — FString PackageName;
466 Объявляет — FScopedSlowTask Feedback(ExtractedSprites.Num(), NSLOCTEXT("Paper2D", "Paper2D_ExtractSpritesFromTexture", "Extracting Sprites From Texture"));
467 Вызывает Feedback.MakeDialog(true)
469 Перебор — for (const FPaperExtractedSprite& ExtractedSprite : ExtractedSprites)
471   Вызывает Feedback.EnterProgressFrame(1, NSLOCTEXT("Paper2D", "Paper2D_ExtractSpritesFromTexture", "Extracting Sprites From Texture"))
473   Записывает в SpriteFactory->bUseSourceRegion значение true
474   Объявляет — const FIntRect& ExtractedRect = ExtractedSprite.Rect;
475   Записывает в SpriteFactory->InitialSourceUV значение ExtractedRect.Min
476   Записывает в SpriteFactory->InitialSourceDimension значение FIntPoint(ExtractedRect.Width(), ExtractedRect.Height())
481   Объявляет — FString Suffix = TEXT("_");
482   Вызывает Suffix.Append(ExtractedSprite.Name)
484   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(SourceTexture->GetOutermost()->GetName(), Suffix, /*out*/ PackageName, /*out*/ Name)
485   Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(PackageName);
487   Если (UObject* NewAsset = AssetToolsModule.Get().CreateAsset(Name, PackagePath, UPaperSprite::StaticClass(), SpriteFactory))
489     Вызывает ObjectsToSync.Add(NewAsset)
492   Если (GWarn->ReceivedUserCancel())
494     Выходит из ближайшего цикла или switch — break;
498 Если (ObjectsToSync.Num() > 0)
500   Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(ObjectsToSync)
```

<a id="sym-25478"></a>

## SPaperExtractSpritesDialog::SetDetailsViewForActiveMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.cpp, строка 504 · function

```
void SPaperExtractSpritesDialog::SetDetailsViewForActiveMode()
```

AST · строки 504–514

```
506 Если (ExtractSpriteSettings->SpriteExtractMode == ESpriteExtractMode::Grid)
508   Вызывает DetailsPropertyView->SetObject(ExtractSpriteGridSettings)
510 Иначе
512   Вызывает DetailsPropertyView->SetObject(nullptr)
```

<a id="sym-25479"></a>

## SPaperExtractSpritesDialog::SLATE_BEGIN_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.h, строка 25 · function

```
SPaperExtractSpritesDialog::SLATE_BEGIN_ARGS(SPaperExtractSpritesDialog)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-25480"></a>

## SPaperExtractSpritesDialog::SLATE_END_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.h, строка 26 · prototype

```
SPaperExtractSpritesDialog::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-25481"></a>

## SPaperExtractSpritesDialog::~SPaperExtractSpritesDialog

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.h, строка 31 · prototype

```
SPaperExtractSpritesDialog::~SPaperExtractSpritesDialog()
```

[Разбор связанной реализации](symbols-0026.md#sym-25467)

<a id="sym-25482"></a>

## SPaperExtractSpritesDialog::ShowWindow

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.h, строка 34 · prototype

```
bool SPaperExtractSpritesDialog::ShowWindow(UTexture2D * SourceTexture)
```

[Разбор связанной реализации](symbols-0026.md#sym-25468)

Комментарий исходника

```
Show the dialog, returns true if successfully extracted sprites
```

<a id="sym-25483"></a>

## SPaperExtractSpritesDialog::ExtractClicked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.h, строка 38 · prototype

```
FReply SPaperExtractSpritesDialog::ExtractClicked()
```

[Разбор связанной реализации](symbols-0026.md#sym-25474)

Комментарий исходника

```
Handler for Extract button
```

<a id="sym-25484"></a>

## SPaperExtractSpritesDialog::CancelClicked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.h, строка 41 · prototype

```
FReply SPaperExtractSpritesDialog::CancelClicked()
```

[Разбор связанной реализации](symbols-0026.md#sym-25475)

Комментарий исходника

```
Handler for Cancel button
```

<a id="sym-25485"></a>

## SPaperExtractSpritesDialog::OnFinishedChangingProperties

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.h, строка 42 · prototype

```
void SPaperExtractSpritesDialog::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0026.md#sym-25473)

<a id="sym-25486"></a>

## SPaperExtractSpritesDialog::CloseContainingWindow

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.h, строка 43 · prototype

```
void SPaperExtractSpritesDialog::CloseContainingWindow()
```

[Разбор связанной реализации](symbols-0026.md#sym-25476)

<a id="sym-25487"></a>

## SPaperExtractSpritesDialog::PreviewExtractedSprites

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.h, строка 46 · prototype

```
void SPaperExtractSpritesDialog::PreviewExtractedSprites()
```

[Разбор связанной реализации](symbols-0026.md#sym-25469)

Комментарий исходника

```
Calculate a list of extracted sprite rects
```

<a id="sym-25488"></a>

## SPaperExtractSpritesDialog::CreateExtractedSprites

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.h, строка 49 · prototype

```
void SPaperExtractSpritesDialog::CreateExtractedSprites()
```

[Разбор связанной реализации](symbols-0026.md#sym-25477)

Комментарий исходника

```
Actually create extracted sprites
```

<a id="sym-25489"></a>

## SPaperExtractSpritesDialog::SetDetailsViewForActiveMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.h, строка 52 · prototype

```
void SPaperExtractSpritesDialog::SetDetailsViewForActiveMode()
```

[Разбор связанной реализации](symbols-0026.md#sym-25478)

Комментарий исходника

```
Sets the details panel appropriately for the currently selected panel
```

<a id="sym-25490"></a>

## SPaperExtractSpritesViewport::SLATE_BEGIN_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.h, строка 74 · function

```
SPaperExtractSpritesViewport::SLATE_BEGIN_ARGS(SPaperExtractSpritesViewport)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-25491"></a>

## SPaperExtractSpritesViewport::~SPaperExtractSpritesViewport

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.h, строка 77 · prototype

```
SLATE_END_ARGS () SPaperExtractSpritesViewport::~SPaperExtractSpritesViewport()
```

Реализация для этой записи пока не установлена.

<a id="sym-25492"></a>

## SPaperExtractSpritesViewport::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.h, строка 78 · prototype

```
void SPaperExtractSpritesViewport::Construct(const FArguments & InArgs,UTexture2D * Texture,const TArray<FPaperExtractedSprite> & ExtractedSprites,const class UPaperExtractSpritesSettings * Settings,class SPaperExtractSpritesDialog * InDialog)
```

[Разбор связанной реализации](symbols-0026.md#sym-25464)

<a id="sym-25493"></a>

## SPaperExtractSpritesViewport::GetTitleText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/ExtractSprites/SPaperExtractSpritesDialog.h, строка 82 · prototype

```
FText SPaperExtractSpritesViewport::GetTitleText() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25465)

Комментарий исходника

```
SPaperEditorViewport interface
```

<a id="sym-25494"></a>

## FFlipbookAssetTypeActions::FFlipbookAssetTypeActions

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookAssetTypeActions.cpp, строка 12 · function

```
FFlipbookAssetTypeActions::FFlipbookAssetTypeActions(EAssetTypeCategories::Type InAssetCategory)
```

AST · строки 12–15

```
13 Инициализирует — : MyAssetCategory(InAssetCategory)
14 Пустое тело функции.
```

<a id="sym-25495"></a>

## FFlipbookAssetTypeActions::GetName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookAssetTypeActions.cpp, строка 17 · function

```
FText FFlipbookAssetTypeActions::GetName() const
```

Возвращает результат LOCTEXT с аргументами "FFlipbookAssetTypeActionsName", "Paper Flipbook". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает LOCTEXT("FFlipbookAssetTypeActionsName", "Paper Flipbook")
```

<a id="sym-25496"></a>

## FFlipbookAssetTypeActions::GetTypeColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookAssetTypeActions.cpp, строка 22 · function

```
FColor FFlipbookAssetTypeActions::GetTypeColor() const
```

Возвращает результат FColor с аргументами 129, 196, 115. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает FColor(129, 196, 115)
```

<a id="sym-25497"></a>

## FFlipbookAssetTypeActions::GetSupportedClass

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookAssetTypeActions.cpp, строка 27 · function

```
UClass * FFlipbookAssetTypeActions::GetSupportedClass() const
```

Возвращает результат UPaperFlipbook::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает UPaperFlipbook::StaticClass()
```

<a id="sym-25498"></a>

## FFlipbookAssetTypeActions::OpenAssetEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookAssetTypeActions.cpp, строка 32 · function

```
void FFlipbookAssetTypeActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor)
```

AST · строки 32–44

```
34 Объявляет — const EToolkitMode::Type Mode = EditWithinLevelEditor.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
36 Цикл — for (auto ObjIt = InObjects.CreateConstIterator(); ObjIt; ++ObjIt)
38   Если (UPaperFlipbook* Flipbook = Cast<UPaperFlipbook>(*ObjIt))
40     Объявляет — TSharedRef<FFlipbookEditor> NewFlipbookEditor(new FFlipbookEditor());
41     Вызывает NewFlipbookEditor->InitFlipbookEditor(Mode, EditWithinLevelEditor, Flipbook)
```

<a id="sym-25499"></a>

## FFlipbookAssetTypeActions::GetCategories

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookAssetTypeActions.cpp, строка 46 · function

```
uint32 FFlipbookAssetTypeActions::GetCategories()
```

AST · строки 46–49

```
48 Возвращает MyAssetCategory
```

<a id="sym-25500"></a>

## FFlipbookAssetTypeActions::FFlipbookAssetTypeActions

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookAssetTypeActions.h, строка 10 · prototype

```
FFlipbookAssetTypeActions::FFlipbookAssetTypeActions(EAssetTypeCategories::Type InAssetCategory)
```

[Разбор связанной реализации](symbols-0026.md#sym-25494)

<a id="sym-25501"></a>

## FFlipbookAssetTypeActions::GetName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookAssetTypeActions.h, строка 13 · prototype

```
FText FFlipbookAssetTypeActions::GetName() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25495)

Комментарий исходника

```
IAssetTypeActions interface
```

<a id="sym-25502"></a>

## FFlipbookAssetTypeActions::GetTypeColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookAssetTypeActions.h, строка 14 · prototype

```
FColor FFlipbookAssetTypeActions::GetTypeColor() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25496)

<a id="sym-25503"></a>

## FFlipbookAssetTypeActions::GetSupportedClass

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookAssetTypeActions.h, строка 15 · prototype

```
UClass * FFlipbookAssetTypeActions::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25497)

<a id="sym-25504"></a>

## FFlipbookAssetTypeActions::OpenAssetEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookAssetTypeActions.h, строка 16 · prototype

```
void FFlipbookAssetTypeActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

[Разбор связанной реализации](symbols-0026.md#sym-25498)

<a id="sym-25505"></a>

## FFlipbookAssetTypeActions::GetCategories

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookAssetTypeActions.h, строка 17 · prototype

```
uint32 FFlipbookAssetTypeActions::GetCategories()
```

[Разбор связанной реализации](symbols-0026.md#sym-25499)

<a id="sym-25506"></a>

## FFlipbookComponentDetailsCustomization::MakeInstance

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookComponentDetailsCustomization.cpp, строка 11 · function

```
TSharedRef<IDetailCustomization> FFlipbookComponentDetailsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FFlipbookComponentDetailsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает MakeShareable(new FFlipbookComponentDetailsCustomization)
```

<a id="sym-25507"></a>

## FFlipbookComponentDetailsCustomization::CustomizeDetails

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookComponentDetailsCustomization.cpp, строка 16 · function

```
void FFlipbookComponentDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 16–20

```
19 Вызывает DetailBuilder.EditCategory("Sprite", FText::GetEmpty(), ECategoryPriority::Important)
```

<a id="sym-25508"></a>

## FFlipbookComponentDetailsCustomization::MakeInstance

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookComponentDetailsCustomization.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FFlipbookComponentDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0026.md#sym-25506)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-25509"></a>

## FFlipbookComponentDetailsCustomization::CustomizeDetails

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookComponentDetailsCustomization.h, строка 19 · prototype

```
void FFlipbookComponentDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0026.md#sym-25507)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-25510"></a>

## SFlipbookEditorViewport::SLATE_BEGIN_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 47 · function

```
SFlipbookEditorViewport::SLATE_BEGIN_ARGS(SFlipbookEditorViewport)
```

AST · строки 47–49

```
48 Инициализирует — : _FlipbookBeingEdited((UPaperFlipbook*)nullptr)
49 Пустое тело функции.
```

<a id="sym-25511"></a>

## SFlipbookEditorViewport::SLATE_ATTRIBUTE

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 51 · prototype

```
SFlipbookEditorViewport::SLATE_ATTRIBUTE(UPaperFlipbook *,FlipbookBeingEdited)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-25512"></a>

## SFlipbookEditorViewport::BindCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 58 · prototype

```
void SFlipbookEditorViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0026.md#sym-25522)

Комментарий исходника

```
SEditorViewport interface
```

<a id="sym-25513"></a>

## SFlipbookEditorViewport::MakeEditorViewportClient

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 59 · prototype

```
TSharedRef<FEditorViewportClient> SFlipbookEditorViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0026.md#sym-25523)

<a id="sym-25514"></a>

## SFlipbookEditorViewport::BuildViewportToolbar

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 60 · prototype

```
TSharedPtr<SWidget> SFlipbookEditorViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0026.md#sym-25524)

<a id="sym-25515"></a>

## SFlipbookEditorViewport::GetTransformToolbarVisibility

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 61 · prototype

```
EVisibility SFlipbookEditorViewport::GetTransformToolbarVisibility() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25525)

<a id="sym-25516"></a>

## SFlipbookEditorViewport::OnFocusViewportToSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 62 · prototype

```
void SFlipbookEditorViewport::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-0026.md#sym-25526)

<a id="sym-25517"></a>

## SFlipbookEditorViewport::GetViewportWidget

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 66 · prototype

```
TSharedRef<class SEditorViewport> SFlipbookEditorViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0026.md#sym-25527)

Комментарий исходника

```
ICommonEditorViewportToolbarInfoProvider interface
```

<a id="sym-25518"></a>

## SFlipbookEditorViewport::GetExtenders

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 67 · prototype

```
TSharedPtr<FExtender> SFlipbookEditorViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25528)

<a id="sym-25519"></a>

## SFlipbookEditorViewport::OnFloatingButtonClicked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 68 · prototype

```
void SFlipbookEditorViewport::OnFloatingButtonClicked()
```

[Разбор связанной реализации](symbols-0026.md#sym-25529)

<a id="sym-25520"></a>

## SFlipbookEditorViewport::GetPreviewComponent

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 71 · function

```
UPaperFlipbookComponent * SFlipbookEditorViewport::GetPreviewComponent() const
```

Возвращает результат EditorViewportClient->GetPreviewComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает EditorViewportClient->GetPreviewComponent()
```

<a id="sym-25521"></a>

## SFlipbookEditorViewport::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 83 · function

```
void SFlipbookEditorViewport::Construct(const FArguments & InArgs)
```

AST · строки 83–88

```
85 Записывает в FlipbookBeingEdited значение InArgs._FlipbookBeingEdited
87 Вызывает SEditorViewport::Construct(SEditorViewport::FArguments())
```

<a id="sym-25522"></a>

## SFlipbookEditorViewport::BindCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 90 · function

```
void SFlipbookEditorViewport::BindCommands()
```

AST · строки 90–127

```
92 Вызывает SEditorViewport::BindCommands()
94 Объявляет — const FFlipbookEditorCommands& Commands = FFlipbookEditorCommands::Get();
96 Объявляет — TSharedRef<FFlipbookEditorViewportClient> EditorViewportClientRef = EditorViewportClient.ToSharedRef();
98 Вызывает CommandList->MapAction( Commands.SetShowGrid, FExecuteAction::CreateSP( EditorViewportClientRef, &FEditorViewportClient::SetShowGrid ), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FEditorViewportClient::IsSetShowGridChecked ) )
104 Вызывает CommandList->MapAction( Commands.SetShowBounds, FExecuteAction::CreateSP( EditorViewportClientRef, &FEditorViewportClient::ToggleShowBounds ), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FEditorViewportClient::IsSetShowBoundsChecked ) )
110 Вызывает CommandList->MapAction( Commands.SetShowCollision, FExecuteAction::CreateSP( EditorViewportClientRef, &FEditorViewportClient::SetShowCollision ), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FEditorViewportClient::IsSetShowCollisionChecked ) )
116 Вызывает CommandList->MapAction( Commands.SetShowPivot, FExecuteAction::CreateSP( EditorViewportClientRef, &FFlipbookEditorViewportClient::ToggleShowPivot ), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FFlipbookEditorViewportClient::IsShowPivotChecked ) )
122 Вызывает CommandList->MapAction( Commands.SetShowSockets, FExecuteAction::CreateSP( EditorViewportClientRef, &FFlipbookEditorViewportClient::ToggleShowSockets ), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FFlipbookEditorViewportClient::IsShowSocketsChecked ) )
```

<a id="sym-25523"></a>

## SFlipbookEditorViewport::MakeEditorViewportClient

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 129 · function

```
TSharedRef<FEditorViewportClient> SFlipbookEditorViewport::MakeEditorViewportClient()
```

AST · строки 129–134

```
131 Записывает в EditorViewportClient значение MakeShareable(new FFlipbookEditorViewportClient(FlipbookBeingEdited))
133 Возвращает EditorViewportClient.ToSharedRef()
```

<a id="sym-25524"></a>

## SFlipbookEditorViewport::BuildViewportToolbar

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 136 · function

```
TSharedPtr<SWidget> SFlipbookEditorViewport::BuildViewportToolbar()
```

AST · строки 136–139

```
138 Возвращает SNew(SFlipbookEditorViewportToolbar, SharedThis(this))
```

<a id="sym-25525"></a>

## SFlipbookEditorViewport::GetTransformToolbarVisibility

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 141 · function

```
EVisibility SFlipbookEditorViewport::GetTransformToolbarVisibility() const
```

AST · строки 141–144

```
143 Возвращает EVisibility::Visible
```

<a id="sym-25526"></a>

## SFlipbookEditorViewport::OnFocusViewportToSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 146 · function

```
void SFlipbookEditorViewport::OnFocusViewportToSelection()
```

Передаёт управление EditorViewportClient->RequestFocusOnSelection с аргументами /*bInstant=*/ false. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает EditorViewportClient->RequestFocusOnSelection(/*bInstant=*/ false)
```

<a id="sym-25527"></a>

## SFlipbookEditorViewport::GetViewportWidget

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 151 · function

```
TSharedRef<class SEditorViewport> SFlipbookEditorViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает SharedThis(this)
```

<a id="sym-25528"></a>

## SFlipbookEditorViewport::GetExtenders

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 156 · function

```
TSharedPtr<FExtender> SFlipbookEditorViewport::GetExtenders() const
```

AST · строки 156–160

```
158 Объявляет — TSharedPtr<FExtender> Result(MakeShareable(new FExtender));
159 Возвращает Result
```

<a id="sym-25529"></a>

## SFlipbookEditorViewport::OnFloatingButtonClicked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 162 · function

```
void SFlipbookEditorViewport::OnFloatingButtonClicked()
```

AST · строки 162–164

```
163 Пустое тело функции.
```

<a id="sym-25530"></a>

## SFlipbookPropertiesTabBody::SLATE_BEGIN_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 172 · function

```
SFlipbookPropertiesTabBody::SLATE_BEGIN_ARGS(SFlipbookPropertiesTabBody)
```

AST · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-25531"></a>

## SFlipbookPropertiesTabBody::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 179 · function

```
void SFlipbookPropertiesTabBody::Construct(const FArguments & InArgs,TSharedPtr<FFlipbookEditor> InFlipbookEditor)
```

AST · строки 179–184

```
181 Записывает в FlipbookEditorPtr значение InFlipbookEditor
183 Вызывает SSingleObjectDetailsPanel::Construct(SSingleObjectDetailsPanel::FArguments().HostCommandList(InFlipbookEditor->GetToolkitCommands()).HostTabManager(InFlipbookEditor->GetTabManager()), /*bAutomaticallyObserveViaGetObjectToObserve=*/ true, /*bAllowSearch=*/ true)
```

<a id="sym-25532"></a>

## SFlipbookPropertiesTabBody::GetObjectToObserve

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 187 · function

```
UObject * SFlipbookPropertiesTabBody::GetObjectToObserve() const
```

AST · строки 187–190

```
189 Возвращает FlipbookEditorPtr.Pin()->GetFlipbookBeingEdited()
```

<a id="sym-25533"></a>

## SFlipbookPropertiesTabBody::PopulateSlot

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 192 · function

```
TSharedRef<SWidget> SFlipbookPropertiesTabBody::PopulateSlot(TSharedRef<SWidget> PropertyEditorWidget)
```

AST · строки 192–200

```
194 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1) [ PropertyEditorWidget ]
```

<a id="sym-25534"></a>

## FFlipbookEditor::FFlipbookEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 207 · function

```
FFlipbookEditor::FFlipbookEditor()
```

AST · строки 207–210

```
208 Инициализирует — : FlipbookBeingEdited(nullptr)
209 Пустое тело функции.
```

<a id="sym-25535"></a>

## FFlipbookEditor::SpawnTab_Viewport

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 212 · function

```
TSharedRef<SDockTab> FFlipbookEditor::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

AST · строки 212–270

```
214 Записывает в ViewInputMin значение 0.0f
215 Записывает в ViewInputMax значение GetTotalSequenceLength()
216 Записывает в LastObservedSequenceLength значение ViewInputMax
220 Объявляет — TSharedRef<SWidget> ScrubControl = SNew(SScrubControlPanel) .IsEnabled(true) .Value(this, &FFlipbookEditor::GetPlaybackPosition) .NumOfKeys(this, &FFlipbookEditor::GetTotalFrameCountPlusOne) .SequenceLength(this, &FFlipbookEditor::GetTotalSequenceLength) .OnValueChanged(this, &FFlipbookEditor::SetPlaybackPosition) // .OnBeginSliderMovement(this, &SAnimationScrubPanel::OnBeginSliderMovement) // .OnEndSliderMovement(this, &SAnimationScrubPanel::OnEndSliderMovement) .OnClickedForwardPlay(this, &FFlipbookEditor::OnClick_Forward) .OnClickedForwardStep(this, &FFlipbookEditor::OnClick_Forward_Step) .OnClickedForwardEnd(this, &FFlipbookEditor::OnClick_Forward_End) .OnClickedBackwardPlay(this, &FFlipbookEditor::OnClick_Backward) .OnClickedBackwardStep(this, &FFlipbookEditor::OnClick_Backward_Step) .OnClickedBackwardEnd(this, &FFlipbookEditor::OnClick_Backward_End) .OnClickedToggleLoop(this, &FFlipbookEditor::OnClick_ToggleLoop) .OnGetLooping(this, &FFlipbookEditor::IsLooping) .OnGetPlaybackMode(this, &FFlipbookEditor::GetPlaybackMode) .ViewInputMin(this, &FFlipbookEditor::GetViewRangeMin) .ViewInputMax(this, &FFlipbookEditor::GetViewRangeMax) .OnSetInputViewRange(this, &FFlipbookEditor::SetViewRange) .bAllowZoom(true) .IsRealtimeStreamingMode(false);
243 Возвращает SNew(SDockTab) .Label(LOCTEXT("ViewportTab_Title", "Viewport")) [ SNew(SVerticalBox) +SVerticalBox::Slot() [ ViewportPtr.ToSharedRef() ] +SVerticalBox::Slot() .Padding(0, 8, 0, 0) .AutoHeight() [ SNew(SFlipbookTimeline, GetToolkitCommands()) .FlipbookBeingEdited(this, &FFlipbookEditor::GetFlipbookBeingEdited) .OnSelectionChanged(this, &FFlipbookEditor::SetSelection) .PlayTime(this, &FFlipbookEditor::GetPlaybackPosition) ] +SVerticalBox::Slot() .Padding(0, 8, 0, 0) .AutoHeight() [ ScrubControl ] ]
```

<a id="sym-25536"></a>

## FFlipbookEditor::SpawnTab_Details

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 272 · function

```
TSharedRef<SDockTab> FFlipbookEditor::SpawnTab_Details(const FSpawnTabArgs & Args)
```

AST · строки 272–282

```
274 Объявляет — TSharedPtr<FFlipbookEditor> FlipbookEditorPtr = SharedThis(this);
277 Возвращает SNew(SDockTab) .Label(LOCTEXT("DetailsTab_Title", "Details")) [ SNew(SFlipbookPropertiesTabBody, FlipbookEditorPtr) ]
```

<a id="sym-25537"></a>

## FFlipbookEditor::RegisterTabSpawners

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 284 · function

```
void FFlipbookEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 284–300

```
286 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_FlipbookEditor", "Flipbook Editor"))
287 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
289 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
291 Вызывает InTabManager->RegisterTabSpawner(FFlipbookEditorTabs::ViewportID, FOnSpawnTab::CreateSP(this, &FFlipbookEditor::SpawnTab_Viewport)) .SetDisplayName( LOCTEXT("ViewportTab", "Viewport") ) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
296 Вызывает InTabManager->RegisterTabSpawner(FFlipbookEditorTabs::DetailsID, FOnSpawnTab::CreateSP(this, &FFlipbookEditor::SpawnTab_Details)) .SetDisplayName( LOCTEXT("DetailsTabLabel", "Details") ) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
```

<a id="sym-25538"></a>

## FFlipbookEditor::UnregisterTabSpawners

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 302 · function

```
void FFlipbookEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 302–308

```
304 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
306 Вызывает InTabManager->UnregisterTabSpawner(FFlipbookEditorTabs::ViewportID)
307 Вызывает InTabManager->UnregisterTabSpawner(FFlipbookEditorTabs::DetailsID)
```

<a id="sym-25539"></a>

## FFlipbookEditor::InitFlipbookEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 310 · function

```
void FFlipbookEditor::InitFlipbookEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,class UPaperFlipbook * InitFlipbook)
```

AST · строки 310–357

```
312 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseOtherEditors(InitFlipbook, this)
313 Записывает в FlipbookBeingEdited значение InitFlipbook
314 Записывает в CurrentSelectedKeyframe значение INDEX_NONE
316 Вызывает FFlipbookEditorCommands::Register()
318 Вызывает BindCommands()
320 Записывает в ViewportPtr значение SNew(SFlipbookEditorViewport) .FlipbookBeingEdited(this, &FFlipbookEditor::GetFlipbookBeingEdited)
324 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_FlipbookEditor_Layout_v2") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(0.9f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.8f) ->SetHideTabWell(true) ->AddTab(FFlipbookEditorTabs::ViewportID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab(FFlipbookEditorTabs::DetailsID, ETabState::OpenedTab) ) ) );
351 Вызывает InitAssetEditor(Mode, InitToolkitHost, FlipbookEditorAppName, StandaloneDefaultLayout, /*bCreateDefaultStandaloneMenu=*/ true, /*bCreateDefaultToolbar=*/ true, InitFlipbook)
354 Вызывает ExtendMenu()
355 Вызывает ExtendToolbar()
356 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-25540"></a>

## FFlipbookEditor::GetPreviewComponent

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 359 · function

```
UPaperFlipbookComponent * FFlipbookEditor::GetPreviewComponent() const
```

AST · строки 359–364

```
361 Объявляет — UPaperFlipbookComponent* PreviewComponent = ViewportPtr->GetPreviewComponent();
362 Вызывает check(PreviewComponent)
363 Возвращает PreviewComponent
```

<a id="sym-25541"></a>

## FFlipbookEditor::BindCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 366 · function

```
void FFlipbookEditor::BindCommands()
```

AST · строки 366–392

```
368 Объявляет — const FFlipbookEditorCommands& Commands = FFlipbookEditorCommands::Get();
370 Объявляет — const TSharedRef<FUICommandList>& UICommandList = GetToolkitCommands();
372 Вызывает UICommandList->MapAction(FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &FFlipbookEditor::DeleteSelection), FCanExecuteAction::CreateSP(this, &FFlipbookEditor::HasValidSelection))
376 Вызывает UICommandList->MapAction(FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &FFlipbookEditor::DuplicateSelection), FCanExecuteAction::CreateSP(this, &FFlipbookEditor::HasValidSelection))
380 Вызывает UICommandList->MapAction(Commands.AddNewFrame, FExecuteAction::CreateSP(this, &FFlipbookEditor::AddNewKeyFrameAtEnd), FCanExecuteAction())
383 Вызывает UICommandList->MapAction(Commands.AddNewFrameBefore, FExecuteAction::CreateSP(this, &FFlipbookEditor::AddNewKeyFrameBefore), FCanExecuteAction())
386 Вызывает UICommandList->MapAction(Commands.AddNewFrameAfter, FExecuteAction::CreateSP(this, &FFlipbookEditor::AddNewKeyFrameAfter), FCanExecuteAction())
390 Вызывает UICommandList->MapAction(Commands.AddKeyFrame, FExecuteAction::CreateSP(this, &FFlipbookEditor::AddKeyFrameAtCurrentTime))
```

<a id="sym-25542"></a>

## FFlipbookEditor::GetToolkitFName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 394 · function

```
FName FFlipbookEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "FlipbookEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–397

```
396 Возвращает FName("FlipbookEditor")
```

<a id="sym-25543"></a>

## FFlipbookEditor::GetBaseToolkitName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 399 · function

```
FText FFlipbookEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "FlipbookEditorAppLabel", "Flipbook Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–402

```
401 Возвращает LOCTEXT("FlipbookEditorAppLabel", "Flipbook Editor")
```

<a id="sym-25544"></a>

## FFlipbookEditor::GetToolkitName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 404 · function

```
FText FFlipbookEditor::GetToolkitName() const
```

AST · строки 404–407

```
406 Возвращает FText::FromString(FlipbookBeingEdited->GetName())
```

<a id="sym-25545"></a>

## FFlipbookEditor::GetToolkitToolTipText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 409 · function

```
FText FFlipbookEditor::GetToolkitToolTipText() const
```

Возвращает результат FAssetEditorToolkit::GetToolTipTextForObject с аргументами FlipbookBeingEdited. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–412

```
411 Возвращает FAssetEditorToolkit::GetToolTipTextForObject(FlipbookBeingEdited)
```

<a id="sym-25546"></a>

## FFlipbookEditor::GetWorldCentricTabPrefix

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 414 · function

```
FString FFlipbookEditor::GetWorldCentricTabPrefix() const
```

Возвращает результат TEXT с аргументами "FlipbookEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–417

```
416 Возвращает TEXT("FlipbookEditor")
```

<a id="sym-25547"></a>

## FFlipbookEditor::GetDocumentationLink

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 419 · function

```
FString FFlipbookEditor::GetDocumentationLink() const
```

Возвращает результат TEXT с аргументами "AnimatingObjects/Paper2D/Flipbooks". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–422

```
421 Возвращает TEXT("AnimatingObjects/Paper2D/Flipbooks")
```

<a id="sym-25548"></a>

## FFlipbookEditor::GetWorldCentricTabColorScale

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 424 · function

```
FLinearColor FFlipbookEditor::GetWorldCentricTabColorScale() const
```

AST · строки 424–427

```
426 Возвращает FLinearColor::White
```

<a id="sym-25549"></a>

## FFlipbookEditor::AddReferencedObjects

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 429 · function

```
void FFlipbookEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами FlipbookBeingEdited. Сам вызов записан как отдельная инструкция.

AST · строки 429–432

```
431 Вызывает Collector.AddReferencedObject(FlipbookBeingEdited)
```

<a id="sym-25550"></a>

## FFlipbookEditor::ExtendMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 434 · function

```
void FFlipbookEditor::ExtendMenu()
```

AST · строки 434–436

```
435 Пустое тело функции.
```

<a id="sym-25551"></a>

## FFlipbookEditor::ExtendToolbar

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 438 · function

```
void FFlipbookEditor::ExtendToolbar()
```

AST · строки 438–465

```
440 Операция — struct Local { static void FillToolbar(FToolBarBuilder& ToolbarBuilder) { ToolbarBuilder.BeginSection("Command"); { ToolbarBuilder.AddToolBarButton(FFlipbookEditorCommands::Get().AddKeyFrame); } ToolbarBuilder.EndSection(); } }
452 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
454 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, /*ViewportPtr->GetCommandList()*/ GetToolkitCommands(), FToolBarExtensionDelegate::CreateStatic( &Local::FillToolbar ) )
461 Вызывает AddToolbarExtender(ToolbarExtender)
463 Объявляет — IPaper2DEditorModule* Paper2DEditorModule = &FModuleManager::LoadModuleChecked<IPaper2DEditorModule>("Paper2DEditor");
464 Вызывает AddToolbarExtender(Paper2DEditorModule->GetFlipbookEditorToolBarExtensibilityManager()->GetAllExtenders())
```

<a id="sym-25552"></a>

## FFlipbookEditor::ExtendToolbar::Local::FillToolbar

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 442 · function

```
void FFlipbookEditor::ExtendToolbar::Local::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 442–449

```
444 Вызывает ToolbarBuilder.BeginSection("Command")
446 Вызывает ToolbarBuilder.AddToolBarButton(FFlipbookEditorCommands::Get().AddKeyFrame)
448 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-25553"></a>

## FFlipbookEditor::DeleteSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 467 · function

```
void FFlipbookEditor::DeleteSelection()
```

AST · строки 467–479

```
469 Если (FlipbookBeingEdited->IsValidKeyFrameIndex(CurrentSelectedKeyframe))
471   Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteKeyframeTransaction", "Delete Keyframe"));
472   Вызывает FlipbookBeingEdited->Modify()
474   Объявляет — FScopedFlipbookMutator EditLock(FlipbookBeingEdited);
475   Вызывает EditLock.KeyFrames.RemoveAt(CurrentSelectedKeyframe)
477   Записывает в CurrentSelectedKeyframe значение INDEX_NONE
```

<a id="sym-25554"></a>

## FFlipbookEditor::DuplicateSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 481 · function

```
void FFlipbookEditor::DuplicateSelection()
```

AST · строки 481–495

```
483 Если (FlipbookBeingEdited->IsValidKeyFrameIndex(CurrentSelectedKeyframe))
485   Объявляет — const FScopedTransaction Transaction(LOCTEXT("DuplicateKeyframeTransaction", "Duplicate Keyframe"));
486   Вызывает FlipbookBeingEdited->Modify()
488   Объявляет — FScopedFlipbookMutator EditLock(FlipbookBeingEdited);
490   Объявляет — FPaperFlipbookKeyFrame NewFrame = EditLock.KeyFrames[CurrentSelectedKeyframe];
491   Вызывает EditLock.KeyFrames.Insert(NewFrame, CurrentSelectedKeyframe)
493   Записывает в CurrentSelectedKeyframe значение INDEX_NONE
```

<a id="sym-25555"></a>

## FFlipbookEditor::AddKeyFrameAtCurrentTime

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 497 · function

```
void FFlipbookEditor::AddKeyFrameAtCurrentTime()
```

AST · строки 497–509

```
499 Объявляет — const FScopedTransaction Transaction(LOCTEXT("InsertKeyFrameTransaction", "Insert Key Frame"));
500 Вызывает FlipbookBeingEdited->Modify()
502 Объявляет — const float CurrentTime = GetPlaybackPosition();
503 Объявляет — const int32 KeyFrameIndex = FlipbookBeingEdited->GetKeyFrameIndexAtTime(CurrentTime);
504 Объявляет — const int32 ClampedIndex = FMath::Clamp<int32>(KeyFrameIndex, 0, FlipbookBeingEdited->GetNumFrames());
506 Объявляет — FScopedFlipbookMutator EditLock(FlipbookBeingEdited);
507 Объявляет — FPaperFlipbookKeyFrame NewFrame;
508 Вызывает EditLock.KeyFrames.Insert(NewFrame, ClampedIndex)
```

<a id="sym-25556"></a>

## FFlipbookEditor::AddNewKeyFrameAtEnd

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 511 · function

```
void FFlipbookEditor::AddNewKeyFrameAtEnd()
```

AST · строки 511–519

```
513 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddKeyFrameTransaction", "Add Key Frame"));
514 Вызывает FlipbookBeingEdited->Modify()
516 Объявляет — FScopedFlipbookMutator EditLock(FlipbookBeingEdited);
518 Объявляет — FPaperFlipbookKeyFrame& NewFrame = *new (EditLock.KeyFrames) FPaperFlipbookKeyFrame();
```

<a id="sym-25557"></a>

## FFlipbookEditor::AddNewKeyFrameBefore

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 521 · function

```
void FFlipbookEditor::AddNewKeyFrameBefore()
```

AST · строки 521–535

```
523 Если (FlipbookBeingEdited->IsValidKeyFrameIndex(CurrentSelectedKeyframe))
525   Объявляет — const FScopedTransaction Transaction(LOCTEXT("InsertKeyFrameBeforeTransaction", "Insert Key Frame Before"));
526   Вызывает FlipbookBeingEdited->Modify()
528   Объявляет — FScopedFlipbookMutator EditLock(FlipbookBeingEdited);
530   Объявляет — FPaperFlipbookKeyFrame NewFrame;
531   Вызывает EditLock.KeyFrames.Insert(NewFrame, CurrentSelectedKeyframe)
533   Записывает в CurrentSelectedKeyframe значение INDEX_NONE
```

<a id="sym-25558"></a>

## FFlipbookEditor::AddNewKeyFrameAfter

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 537 · function

```
void FFlipbookEditor::AddNewKeyFrameAfter()
```

AST · строки 537–551

```
539 Если (FlipbookBeingEdited->IsValidKeyFrameIndex(CurrentSelectedKeyframe))
541   Объявляет — const FScopedTransaction Transaction(LOCTEXT("InsertKeyFrameAfterTransaction", "Insert Key Frame After"));
542   Вызывает FlipbookBeingEdited->Modify()
544   Объявляет — FScopedFlipbookMutator EditLock(FlipbookBeingEdited);
546   Объявляет — FPaperFlipbookKeyFrame NewFrame;
547   Вызывает EditLock.KeyFrames.Insert(NewFrame, CurrentSelectedKeyframe + 1)
549   Записывает в CurrentSelectedKeyframe значение INDEX_NONE
```

<a id="sym-25559"></a>

## FFlipbookEditor::SetSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 554 · function

```
void FFlipbookEditor::SetSelection(int32 NewSelection)
```

Выполняет присваивание CurrentSelectedKeyframe из NewSelection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 554–557

```
556 Записывает в CurrentSelectedKeyframe значение NewSelection
```

<a id="sym-25560"></a>

## FFlipbookEditor::HasValidSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 559 · function

```
bool FFlipbookEditor::HasValidSelection() const
```

Возвращает результат FlipbookBeingEdited->IsValidKeyFrameIndex с аргументами CurrentSelectedKeyframe. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 559–562

```
561 Возвращает FlipbookBeingEdited->IsValidKeyFrameIndex(CurrentSelectedKeyframe)
```

<a id="sym-25561"></a>

## FFlipbookEditor::OnClick_Forward

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 564 · function

```
FReply FFlipbookEditor::OnClick_Forward()
```

AST · строки 564–588

```
566 Объявляет — UPaperFlipbookComponent* PreviewComponent = GetPreviewComponent();
568 Объявляет — const bool bIsReverse = PreviewComponent->IsReversing();
569 Объявляет — const bool bIsPlaying = PreviewComponent->IsPlaying();
571 Если (bIsReverse && bIsPlaying)
574   Вызывает PreviewComponent->Play()
576 Иначе
576   Если (bIsPlaying)
579     Вызывает PreviewComponent->Stop()
581   Иначе
584     Вызывает PreviewComponent->Play()
587 Возвращает FReply::Handled()
```

<a id="sym-25562"></a>

## FFlipbookEditor::OnClick_Forward_Step

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 590 · function

```
FReply FFlipbookEditor::OnClick_Forward_Step()
```

AST · строки 590–595

```
592 Вызывает GetPreviewComponent()->Stop()
593 Вызывает SetCurrentFrame(GetCurrentFrame() + 1)
594 Возвращает FReply::Handled()
```

<a id="sym-25563"></a>

## FFlipbookEditor::OnClick_Forward_End

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 597 · function

```
FReply FFlipbookEditor::OnClick_Forward_End()
```

AST · строки 597–603

```
599 Объявляет — UPaperFlipbookComponent* PreviewComponent = GetPreviewComponent();
600 Вызывает PreviewComponent->Stop()
601 Вызывает PreviewComponent->SetPlaybackPosition(PreviewComponent->GetFlipbookLength(), /*bFireEvents=*/ false)
602 Возвращает FReply::Handled()
```

<a id="sym-25564"></a>

## FFlipbookEditor::OnClick_Backward

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 605 · function

```
FReply FFlipbookEditor::OnClick_Backward()
```

AST · строки 605–629

```
607 Объявляет — UPaperFlipbookComponent* PreviewComponent = GetPreviewComponent();
609 Объявляет — const bool bIsReverse = PreviewComponent->IsReversing();
610 Объявляет — const bool bIsPlaying = PreviewComponent->IsPlaying();
612 Если (bIsReverse && bIsPlaying)
615   Вызывает PreviewComponent->Stop()
617 Иначе
617   Если (bIsPlaying)
620     Вызывает PreviewComponent->Reverse()
622   Иначе
625     Вызывает PreviewComponent->Reverse()
628 Возвращает FReply::Handled()
```

<a id="sym-25565"></a>

## FFlipbookEditor::OnClick_Backward_Step

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 631 · function

```
FReply FFlipbookEditor::OnClick_Backward_Step()
```

AST · строки 631–636

```
633 Вызывает GetPreviewComponent()->Stop()
634 Вызывает SetCurrentFrame(GetCurrentFrame() - 1)
635 Возвращает FReply::Handled()
```

<a id="sym-25566"></a>

## FFlipbookEditor::OnClick_Backward_End

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 638 · function

```
FReply FFlipbookEditor::OnClick_Backward_End()
```

AST · строки 638–644

```
640 Объявляет — UPaperFlipbookComponent* PreviewComponent = GetPreviewComponent();
641 Вызывает PreviewComponent->Stop()
642 Вызывает PreviewComponent->SetPlaybackPosition(0.0f, /*bFireEvents=*/ false)
643 Возвращает FReply::Handled()
```

<a id="sym-25567"></a>

## FFlipbookEditor::OnClick_ToggleLoop

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 646 · function

```
FReply FFlipbookEditor::OnClick_ToggleLoop()
```

AST · строки 646–651

```
648 Объявляет — UPaperFlipbookComponent* PreviewComponent = GetPreviewComponent();
649 Вызывает PreviewComponent->SetLooping(!PreviewComponent->IsLooping())
650 Возвращает FReply::Handled()
```

<a id="sym-25568"></a>

## FFlipbookEditor::GetPlaybackMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 653 · function

```
EPlaybackMode::Type FFlipbookEditor::GetPlaybackMode() const
```

AST · строки 653–664

```
655 Объявляет — UPaperFlipbookComponent* PreviewComponent = GetPreviewComponent();
656 Если (PreviewComponent->IsPlaying())
658   Возвращает PreviewComponent->IsReversing() ? EPlaybackMode::PlayingReverse : EPlaybackMode::PlayingForward
660 Иначе
662   Возвращает EPlaybackMode::Stopped
```

<a id="sym-25569"></a>

## FFlipbookEditor::GetTotalFrameCount

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 666 · function

```
uint32 FFlipbookEditor::GetTotalFrameCount() const
```

Возвращает результат FlipbookBeingEdited->GetNumFrames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 666–669

```
668 Возвращает FlipbookBeingEdited->GetNumFrames()
```

<a id="sym-25570"></a>

## FFlipbookEditor::GetTotalFrameCountPlusOne

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 671 · function

```
uint32 FFlipbookEditor::GetTotalFrameCountPlusOne() const
```

AST · строки 671–674

```
673 Возвращает FlipbookBeingEdited->GetNumFrames() + 1
```

<a id="sym-25571"></a>

## FFlipbookEditor::GetTotalSequenceLength

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 676 · function

```
float FFlipbookEditor::GetTotalSequenceLength() const
```

Возвращает результат FlipbookBeingEdited->GetTotalDuration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 676–679

```
678 Возвращает FlipbookBeingEdited->GetTotalDuration()
```

<a id="sym-25572"></a>

## FFlipbookEditor::GetPlaybackPosition

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 681 · function

```
float FFlipbookEditor::GetPlaybackPosition() const
```

AST · строки 681–684

```
683 Возвращает GetPreviewComponent()->GetPlaybackPosition()
```

<a id="sym-25573"></a>

## FFlipbookEditor::SetPlaybackPosition

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 686 · function

```
void FFlipbookEditor::SetPlaybackPosition(float NewTime)
```

AST · строки 686–691

```
688 Записывает в NewTime значение FMath::Clamp<float>(NewTime, 0.0f, GetTotalSequenceLength())
690 Вызывает GetPreviewComponent()->SetPlaybackPosition(NewTime, /*bFireEvents=*/ false)
```

<a id="sym-25574"></a>

## FFlipbookEditor::IsLooping

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 693 · function

```
bool FFlipbookEditor::IsLooping() const
```

AST · строки 693–696

```
695 Возвращает GetPreviewComponent()->IsLooping()
```

<a id="sym-25575"></a>

## FFlipbookEditor::GetViewRangeMin

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 698 · function

```
float FFlipbookEditor::GetViewRangeMin() const
```

AST · строки 698–701

```
700 Возвращает ViewInputMin
```

<a id="sym-25576"></a>

## FFlipbookEditor::GetViewRangeMax

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 703 · function

```
float FFlipbookEditor::GetViewRangeMax() const
```

AST · строки 703–716

```
707 Объявляет — const float SequenceLength = GetTotalSequenceLength();
708 Если (SequenceLength != LastObservedSequenceLength)
710   Записывает в LastObservedSequenceLength значение SequenceLength
711   Записывает в ViewInputMin значение 0.0f
712   Записывает в ViewInputMax значение SequenceLength
715 Возвращает ViewInputMax
```

<a id="sym-25577"></a>

## FFlipbookEditor::SetViewRange

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.cpp, строка 718 · function

```
void FFlipbookEditor::SetViewRange(float NewMin,float NewMax)
```

AST · строки 718–722

```
720 Записывает в ViewInputMin значение FMath::Max<float>(NewMin, 0.0f)
721 Записывает в ViewInputMax значение FMath::Min<float>(NewMax, GetTotalSequenceLength())
```

<a id="sym-25578"></a>

## FFlipbookEditor::FFlipbookEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 20 · prototype

```
FFlipbookEditor::FFlipbookEditor()
```

[Разбор связанной реализации](symbols-0026.md#sym-25534)

<a id="sym-25579"></a>

## FFlipbookEditor::RegisterTabSpawners

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 23 · prototype

```
void FFlipbookEditor::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0026.md#sym-25537)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-25580"></a>

## FFlipbookEditor::UnregisterTabSpawners

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 24 · prototype

```
void FFlipbookEditor::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0026.md#sym-25538)

<a id="sym-25581"></a>

## FFlipbookEditor::GetToolkitFName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 28 · prototype

```
FName FFlipbookEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25542)

Комментарий исходника

```
FAssetEditorToolkit
```

<a id="sym-25582"></a>

## FFlipbookEditor::GetBaseToolkitName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 29 · prototype

```
FText FFlipbookEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25543)

<a id="sym-25583"></a>

## FFlipbookEditor::GetToolkitName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 30 · prototype

```
FText FFlipbookEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25544)

<a id="sym-25584"></a>

## FFlipbookEditor::GetToolkitToolTipText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 31 · prototype

```
FText FFlipbookEditor::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25545)

<a id="sym-25585"></a>

## FFlipbookEditor::GetWorldCentricTabColorScale

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 32 · prototype

```
FLinearColor FFlipbookEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25548)

<a id="sym-25586"></a>

## FFlipbookEditor::GetWorldCentricTabPrefix

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 33 · prototype

```
FString FFlipbookEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25546)

<a id="sym-25587"></a>

## FFlipbookEditor::GetDocumentationLink

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 34 · prototype

```
FString FFlipbookEditor::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25547)

<a id="sym-25588"></a>

## FFlipbookEditor::AddReferencedObjects

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 38 · prototype

```
void FFlipbookEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0026.md#sym-25549)

Комментарий исходника

```
FSerializableObject interface
```

<a id="sym-25589"></a>

## FFlipbookEditor::GetReferencerName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 39 · function

```
FString FFlipbookEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FFlipbookEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает TEXT("FFlipbookEditor")
```

<a id="sym-25590"></a>

## FFlipbookEditor::InitFlipbookEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 46 · prototype

```
void FFlipbookEditor::InitFlipbookEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UPaperFlipbook * InitSprite)
```

[Разбор связанной реализации](symbols-0026.md#sym-25539)

<a id="sym-25591"></a>

## FFlipbookEditor::GetFlipbookBeingEdited

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 48 · function

```
UPaperFlipbook * FFlipbookEditor::GetFlipbookBeingEdited() const
```

AST · строки 48–48

```
48 Возвращает FlipbookBeingEdited
```

<a id="sym-25592"></a>

## FFlipbookEditor::GetPreviewComponent

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 50 · prototype

```
UPaperFlipbookComponent * FFlipbookEditor::GetPreviewComponent() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25540)

<a id="sym-25593"></a>

## FFlipbookEditor::GetFramesPerSecond

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 65 · function

```
float FFlipbookEditor::GetFramesPerSecond() const
```

Возвращает результат FlipbookBeingEdited->GetFramesPerSecond без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает FlipbookBeingEdited->GetFramesPerSecond()
```

<a id="sym-25594"></a>

## FFlipbookEditor::GetCurrentFrame

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 70 · function

```
int32 FFlipbookEditor::GetCurrentFrame() const
```

AST · строки 70–82

```
72 Объявляет — const int32 TotalLengthInFrames = GetTotalFrameCount();
74 Если (TotalLengthInFrames == 0)
76   Возвращает INDEX_NONE
78 Иначе
80   Возвращает FMath::Clamp<int32>((int32)(GetPlaybackPosition() * GetFramesPerSecond()), 0, TotalLengthInFrames)
```

<a id="sym-25595"></a>

## FFlipbookEditor::SetCurrentFrame

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 84 · function

```
void FFlipbookEditor::SetCurrentFrame(int32 NewIndex)
```

AST · строки 84–96

```
86 Объявляет — const int32 TotalLengthInFrames = GetTotalFrameCount();
87 Если (TotalLengthInFrames > 0)
89   Объявляет — int32 ClampedIndex = FMath::Clamp<int32>(NewIndex, 0, TotalLengthInFrames);
90   Вызывает SetPlaybackPosition(ClampedIndex / GetFramesPerSecond())
92 Иначе
94   Вызывает SetPlaybackPosition(0.0f)
```

<a id="sym-25596"></a>

## FFlipbookEditor::BindCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 99 · prototype

```
void FFlipbookEditor::BindCommands()
```

[Разбор связанной реализации](symbols-0026.md#sym-25541)

<a id="sym-25597"></a>

## FFlipbookEditor::ExtendMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 100 · prototype

```
void FFlipbookEditor::ExtendMenu()
```

[Разбор связанной реализации](symbols-0026.md#sym-25550)

<a id="sym-25598"></a>

## FFlipbookEditor::ExtendToolbar

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 101 · prototype

```
void FFlipbookEditor::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0026.md#sym-25551)

<a id="sym-25599"></a>

## FFlipbookEditor::SpawnTab_Viewport

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 103 · prototype

```
TSharedRef<SDockTab> FFlipbookEditor::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0026.md#sym-25535)

<a id="sym-25600"></a>

## FFlipbookEditor::SpawnTab_Details

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 104 · prototype

```
TSharedRef<SDockTab> FFlipbookEditor::SpawnTab_Details(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0026.md#sym-25536)

<a id="sym-25601"></a>

## FFlipbookEditor::DeleteSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 106 · prototype

```
void FFlipbookEditor::DeleteSelection()
```

[Разбор связанной реализации](symbols-0026.md#sym-25553)

<a id="sym-25602"></a>

## FFlipbookEditor::DuplicateSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 107 · prototype

```
void FFlipbookEditor::DuplicateSelection()
```

[Разбор связанной реализации](symbols-0026.md#sym-25554)

<a id="sym-25603"></a>

## FFlipbookEditor::SetSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 108 · prototype

```
void FFlipbookEditor::SetSelection(int32 NewSelection)
```

[Разбор связанной реализации](symbols-0026.md#sym-25559)

<a id="sym-25604"></a>

## FFlipbookEditor::HasValidSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 109 · prototype

```
bool FFlipbookEditor::HasValidSelection() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25560)

<a id="sym-25605"></a>

## FFlipbookEditor::AddKeyFrameAtCurrentTime

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 111 · prototype

```
void FFlipbookEditor::AddKeyFrameAtCurrentTime()
```

[Разбор связанной реализации](symbols-0026.md#sym-25555)

<a id="sym-25606"></a>

## FFlipbookEditor::AddNewKeyFrameAtEnd

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 112 · prototype

```
void FFlipbookEditor::AddNewKeyFrameAtEnd()
```

[Разбор связанной реализации](symbols-0026.md#sym-25556)

<a id="sym-25607"></a>

## FFlipbookEditor::AddNewKeyFrameBefore

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 113 · prototype

```
void FFlipbookEditor::AddNewKeyFrameBefore()
```

[Разбор связанной реализации](symbols-0026.md#sym-25557)

<a id="sym-25608"></a>

## FFlipbookEditor::AddNewKeyFrameAfter

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 114 · prototype

```
void FFlipbookEditor::AddNewKeyFrameAfter()
```

[Разбор связанной реализации](symbols-0026.md#sym-25558)

<a id="sym-25609"></a>

## FFlipbookEditor::OnClick_Forward

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 116 · prototype

```
FReply FFlipbookEditor::OnClick_Forward()
```

[Разбор связанной реализации](symbols-0026.md#sym-25561)

<a id="sym-25610"></a>

## FFlipbookEditor::OnClick_Forward_Step

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 117 · prototype

```
FReply FFlipbookEditor::OnClick_Forward_Step()
```

[Разбор связанной реализации](symbols-0026.md#sym-25562)

<a id="sym-25611"></a>

## FFlipbookEditor::OnClick_Forward_End

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 118 · prototype

```
FReply FFlipbookEditor::OnClick_Forward_End()
```

[Разбор связанной реализации](symbols-0026.md#sym-25563)

<a id="sym-25612"></a>

## FFlipbookEditor::OnClick_Backward

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 119 · prototype

```
FReply FFlipbookEditor::OnClick_Backward()
```

[Разбор связанной реализации](symbols-0026.md#sym-25564)

<a id="sym-25613"></a>

## FFlipbookEditor::OnClick_Backward_Step

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 120 · prototype

```
FReply FFlipbookEditor::OnClick_Backward_Step()
```

[Разбор связанной реализации](symbols-0026.md#sym-25565)

<a id="sym-25614"></a>

## FFlipbookEditor::OnClick_Backward_End

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 121 · prototype

```
FReply FFlipbookEditor::OnClick_Backward_End()
```

[Разбор связанной реализации](symbols-0026.md#sym-25566)

<a id="sym-25615"></a>

## FFlipbookEditor::OnClick_ToggleLoop

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 122 · prototype

```
FReply FFlipbookEditor::OnClick_ToggleLoop()
```

[Разбор связанной реализации](symbols-0026.md#sym-25567)

<a id="sym-25616"></a>

## FFlipbookEditor::GetTotalFrameCount

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 124 · prototype

```
uint32 FFlipbookEditor::GetTotalFrameCount() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25569)

<a id="sym-25617"></a>

## FFlipbookEditor::GetTotalFrameCountPlusOne

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 125 · prototype

```
uint32 FFlipbookEditor::GetTotalFrameCountPlusOne() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25570)

<a id="sym-25618"></a>

## FFlipbookEditor::GetTotalSequenceLength

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 126 · prototype

```
float FFlipbookEditor::GetTotalSequenceLength() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25571)

<a id="sym-25619"></a>

## FFlipbookEditor::GetPlaybackPosition

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 127 · prototype

```
float FFlipbookEditor::GetPlaybackPosition() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25572)

<a id="sym-25620"></a>

## FFlipbookEditor::SetPlaybackPosition

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 128 · prototype

```
void FFlipbookEditor::SetPlaybackPosition(float NewTime)
```

[Разбор связанной реализации](symbols-0026.md#sym-25573)

<a id="sym-25621"></a>

## FFlipbookEditor::IsLooping

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 129 · prototype

```
bool FFlipbookEditor::IsLooping() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25574)

<a id="sym-25622"></a>

## FFlipbookEditor::GetPlaybackMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 130 · prototype

```
EPlaybackMode::Type FFlipbookEditor::GetPlaybackMode() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25568)

<a id="sym-25623"></a>

## FFlipbookEditor::GetViewRangeMin

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 132 · prototype

```
float FFlipbookEditor::GetViewRangeMin() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25575)

<a id="sym-25624"></a>

## FFlipbookEditor::GetViewRangeMax

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 133 · prototype

```
float FFlipbookEditor::GetViewRangeMax() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25576)

<a id="sym-25625"></a>

## FFlipbookEditor::SetViewRange

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditor.h, строка 134 · prototype

```
void FFlipbookEditor::SetViewRange(float NewMin,float NewMax)
```

[Разбор связанной реализации](symbols-0026.md#sym-25577)

<a id="sym-25626"></a>

## FFlipbookEditorCommands::RegisterCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditorCommands.cpp, строка 10 · function

```
void FFlipbookEditorCommands::RegisterCommands()
```

AST · строки 10–28

```
12 Вызывает UI_COMMAND(AddKeyFrame, "Add Key Frame", "Inserts a new key frame at the current time", EUserInterfaceActionType::Button, FInputChord())
14 Вызывает UI_COMMAND(SetShowGrid, "Grid", "Displays the viewport grid.", EUserInterfaceActionType::ToggleButton, FInputChord())
15 Вызывает UI_COMMAND(SetShowBounds, "Bounds", "Toggles display of the bounds of the static mesh.", EUserInterfaceActionType::ToggleButton, FInputChord())
16 Вызывает UI_COMMAND(SetShowCollision, "Collision", "Toggles display of the simplified collision mesh of the static mesh, if one has been assigned.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::C, EModifierKey::Alt))
18 Вызывает UI_COMMAND(SetShowPivot, "Show Pivot", "Display the pivot location of the static mesh.", EUserInterfaceActionType::ToggleButton, FInputChord())
19 Вызывает UI_COMMAND(SetShowSockets, "Sockets", "Displays the flipbook sockets.", EUserInterfaceActionType::ToggleButton, FInputChord())
21 Вызывает UI_COMMAND(AddNewFrame, "Add Key Frame", "Adds a new key frame to the flipbook.", EUserInterfaceActionType::Button, FInputChord())
22 Вызывает UI_COMMAND(AddNewFrameBefore, "Insert Key Frame Before", "Adds a new key frame to the flipbook before the selection.", EUserInterfaceActionType::Button, FInputChord())
23 Вызывает UI_COMMAND(AddNewFrameAfter, "Insert Key Frame After", "Adds a new key frame to the flipbook after the selection.", EUserInterfaceActionType::Button, FInputChord())
25 Вызывает UI_COMMAND(PickNewSpriteFrame, "Pick New Sprite", "Picks a new sprite for this key frame.", EUserInterfaceActionType::Button, FInputChord())
26 Вызывает UI_COMMAND(EditSpriteFrame, "Edit Sprite", "Opens the sprite for this key frame in the Sprite Editor.", EUserInterfaceActionType::Button, FInputChord())
27 Вызывает UI_COMMAND(ShowInContentBrowser, "Show in Content Browser", "Shows the sprite for this key frame in the Content Browser.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-25627"></a>

## FFlipbookEditorCommands::FFlipbookEditorCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditorCommands.h, строка 12 · function

```
FFlipbookEditorCommands::FFlipbookEditorCommands()
```

AST · строки 12–20

```
13 Инициализирует — : TCommands<FFlipbookEditorCommands>( TEXT("FlipbookEditor"), // Context name for fast lookup NSLOCTEXT("Contexts", "FlipbookEditor", "Flipbook Editor"), // Localized context name for displaying NAME_None, // Parent FPaperStyle::Get()->GetStyleSetName() // Icon Style Set )
19 Пустое тело функции.
```

<a id="sym-25628"></a>

## FFlipbookEditorCommands::RegisterCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditorCommands.h, строка 23 · prototype

```
void FFlipbookEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0026.md#sym-25626)

Комментарий исходника

```
TCommand<> interface
```

<a id="sym-25629"></a>

## UFlipbookEditorSettings::UFlipbookEditorSettings

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditorSettings.cpp, строка 10 · function

```
UFlipbookEditorSettings::UFlipbookEditorSettings()
```

AST · строки 10–14

```
11 Инициализирует — : BackgroundColor(55, 55, 55) , bShowGridByDefault(false)
13 Пустое тело функции.
```

<a id="sym-25630"></a>

## UFlipbookEditorSettings::UFlipbookEditorSettings

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditorSettings.h, строка 14 · prototype

```
UFlipbookEditorSettings::UFlipbookEditorSettings()
```

[Разбор связанной реализации](symbols-0026.md#sym-25629)

<a id="sym-25631"></a>

## FFlipbookEditorViewportClient::FFlipbookEditorViewportClient

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditorViewportClient.cpp, строка 19 · function

```
FFlipbookEditorViewportClient::FFlipbookEditorViewportClient(const TAttribute<UPaperFlipbook * > & InFlipbookBeingEdited)
```

AST · строки 19–40

```
21 Записывает в FlipbookBeingEdited значение InFlipbookBeingEdited
22 Записывает в FlipbookBeingEditedLastFrame значение FlipbookBeingEdited.Get()
23 Записывает в PreviewScene значение &OwnedPreviewScene
25 Вызывает SetRealtime(true)
28 Записывает в AnimatedRenderComponent значение NewObject<UPaperFlipbookComponent>()
29 Вызывает AnimatedRenderComponent->SetCollisionProfileName(UCollisionProfile::BlockAll_ProfileName)
30 Вызывает AnimatedRenderComponent->SetFlipbook(FlipbookBeingEdited.Get())
31 Вызывает AnimatedRenderComponent->UpdateBounds()
32 Вызывает PreviewScene->AddComponent(AnimatedRenderComponent.Get(), FTransform::Identity)
34 Записывает в bShowPivot значение false
35 Записывает в bShowSockets значение true
36 Записывает в DrawHelper.bDrawGrid значение GetDefault<UFlipbookEditorSettings>()->bShowGridByDefault
38 Вызывает EngineShowFlags.DisableAdvancedFeatures()
39 Вызывает EngineShowFlags.SetCompositeEditorPrimitives(true)
```

<a id="sym-25632"></a>

## FFlipbookEditorViewportClient::DrawCanvas

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditorViewportClient.cpp, строка 42 · function

```
void FFlipbookEditorViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

AST · строки 42–68

```
44 Вызывает FEditorViewportClient::DrawCanvas(InViewport, View, Canvas)
46 Объявляет — const bool bIsHitTesting = Canvas.IsHitTesting();
47 Если (!bIsHitTesting)
49   Вызывает Canvas.SetHitProxy(nullptr)
52 Объявляет — int32 YPos = 42;
54 Объявляет — static const FText FlipbookHelpStr = LOCTEXT("FlipbookEditHelp", "Flipbook editor\n\nAdd keys using the toolbar or by drag-dropping sprite assets\nChange the timeline scale using Ctrl+MouseWheel\nEdit keys using the handles and right-click menu\nReorder keys by dragging and dropping");
58 Объявляет — FCanvasTextItem TextItem(FVector2D(6, YPos), FlipbookHelpStr, GEngine->GetSmallFont(), FLinearColor::White);
59 Вызывает TextItem.EnableShadow(FLinearColor::Black)
60 Вызывает TextItem.Draw(&Canvas)
61 Обновляет YPos операцией += с 36
64 Если (bShowSockets)
66   Вызывает FSocketEditingHelper::DrawSocketNames(nullptr, AnimatedRenderComponent.Get(), InViewport, View, Canvas)
```

<a id="sym-25633"></a>

## FFlipbookEditorViewportClient::Draw

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditorViewportClient.cpp, строка 70 · function

```
void FFlipbookEditorViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 70–83

```
72 Вызывает FEditorViewportClient::Draw(View, PDI)
74 Если (bShowPivot && AnimatedRenderComponent.IsValid())
76   Вызывает FUnrealEdUtils::DrawWidget(View, PDI, AnimatedRenderComponent->GetComponentTransform().ToMatrixWithScale(), 0, 0, EAxisList::Screen, EWidgetMovementMode::WMM_Translate)
79 Если (bShowSockets)
81   Вызывает FSocketEditingHelper::DrawSockets(nullptr, AnimatedRenderComponent.Get(), View, PDI)
```

<a id="sym-25634"></a>

## FFlipbookEditorViewportClient::GetDesiredFocusBounds

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditorViewportClient.cpp, строка 85 · function

```
FBox FFlipbookEditorViewportClient::GetDesiredFocusBounds() const
```

Возвращает результат AnimatedRenderComponent->Bounds.GetBox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает AnimatedRenderComponent->Bounds.GetBox()
```

<a id="sym-25635"></a>

## FFlipbookEditorViewportClient::Tick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditorViewportClient.cpp, строка 90 · function

```
void FFlipbookEditorViewportClient::Tick(float DeltaSeconds)
```

AST · строки 90–106

```
92 Если (AnimatedRenderComponent.IsValid())
94   Объявляет — UPaperFlipbook* Flipbook = FlipbookBeingEdited.Get();
95   Если (Flipbook != FlipbookBeingEditedLastFrame.Get())
97     Вызывает AnimatedRenderComponent->SetFlipbook(Flipbook)
98     Вызывает AnimatedRenderComponent->UpdateBounds()
99     Записывает в FlipbookBeingEditedLastFrame значение Flipbook
103 Вызывает FPaperEditorViewportClient::Tick(DeltaSeconds)
105 Вызывает OwnedPreviewScene.GetWorld()->Tick(LEVELTICK_All, DeltaSeconds)
```

<a id="sym-25636"></a>

## FFlipbookEditorViewportClient::InputKey

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditorViewportClient.cpp, строка 108 · function

```
bool FFlipbookEditorViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

AST · строки 108–114

```
110 Объявляет — bool bHandled = false;
113 Возвращает (bHandled) ? true : FEditorViewportClient::InputKey(EventArgs)
```

<a id="sym-25637"></a>

## FFlipbookEditorViewportClient::GetBackgroundColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditorViewportClient.cpp, строка 116 · function

```
FLinearColor FFlipbookEditorViewportClient::GetBackgroundColor() const
```

AST · строки 116–119

```
118 Возвращает GetDefault<UFlipbookEditorSettings>()->BackgroundColor
```

<a id="sym-25638"></a>

## FFlipbookEditorViewportClient::FFlipbookEditorViewportClient

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditorViewportClient.h, строка 18 · prototype

```
FFlipbookEditorViewportClient::FFlipbookEditorViewportClient(const TAttribute<class UPaperFlipbook * > & InFlipbookBeingEdited)
```

[Разбор связанной реализации](symbols-0026.md#sym-25631)

Комментарий исходника

```
Constructor
```

<a id="sym-25639"></a>

## FFlipbookEditorViewportClient::Draw

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditorViewportClient.h, строка 21 · prototype

```
void FFlipbookEditorViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0026.md#sym-25633)

Комментарий исходника

```
FViewportClient interface
```

<a id="sym-25640"></a>

## FFlipbookEditorViewportClient::DrawCanvas

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditorViewportClient.h, строка 22 · prototype

```
void FFlipbookEditorViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

[Разбор связанной реализации](symbols-0026.md#sym-25632)

<a id="sym-25641"></a>

## FFlipbookEditorViewportClient::Tick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditorViewportClient.h, строка 23 · prototype

```
void FFlipbookEditorViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0026.md#sym-25635)

<a id="sym-25642"></a>

## FFlipbookEditorViewportClient::InputKey

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditorViewportClient.h, строка 27 · prototype

```
bool FFlipbookEditorViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-0026.md#sym-25636)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-25643"></a>

## FFlipbookEditorViewportClient::GetBackgroundColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditorViewportClient.h, строка 28 · prototype

```
FLinearColor FFlipbookEditorViewportClient::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25637)

<a id="sym-25644"></a>

## FFlipbookEditorViewportClient::ToggleShowPivot

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditorViewportClient.h, строка 31 · function

```
void FFlipbookEditorViewportClient::ToggleShowPivot()
```

AST · строки 31–31

```
31 Записывает в bShowPivot значение !bShowPivot
31 Вызывает Invalidate()
```

<a id="sym-25645"></a>

## FFlipbookEditorViewportClient::IsShowPivotChecked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditorViewportClient.h, строка 32 · function

```
bool FFlipbookEditorViewportClient::IsShowPivotChecked() const
```

AST · строки 32–32

```
32 Возвращает bShowPivot
```

<a id="sym-25646"></a>

## FFlipbookEditorViewportClient::ToggleShowSockets

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditorViewportClient.h, строка 34 · function

```
void FFlipbookEditorViewportClient::ToggleShowSockets()
```

AST · строки 34–34

```
34 Записывает в bShowSockets значение !bShowSockets
34 Вызывает Invalidate()
```

<a id="sym-25647"></a>

## FFlipbookEditorViewportClient::IsShowSocketsChecked

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditorViewportClient.h, строка 35 · function

```
bool FFlipbookEditorViewportClient::IsShowSocketsChecked() const
```

AST · строки 35–35

```
35 Возвращает bShowSockets
```

<a id="sym-25648"></a>

## FFlipbookEditorViewportClient::GetPreviewComponent

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditorViewportClient.h, строка 37 · function

```
UPaperFlipbookComponent * FFlipbookEditorViewportClient::GetPreviewComponent() const
```

Возвращает результат AnimatedRenderComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает AnimatedRenderComponent.Get()
```

<a id="sym-25649"></a>

## FFlipbookEditorViewportClient::GetDesiredFocusBounds

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/FlipbookEditorViewportClient.h, строка 44 · prototype

```
FBox FFlipbookEditorViewportClient::GetDesiredFocusBounds() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25634)

Комментарий исходника

```
FPaperEditorViewportClient interface
```

<a id="sym-25650"></a>

## SFlipbookEditorViewportToolbar::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookEditorViewportToolbar.cpp, строка 13 · function

```
void SFlipbookEditorViewportToolbar::Construct(const FArguments & InArgs,TSharedPtr<class ICommonEditorViewportToolbarInfoProvider> InInfoProvider)
```

AST · строки 13–16

```
15 Вызывает SCommonEditorViewportToolbarBase::Construct(SCommonEditorViewportToolbarBase::FArguments(), InInfoProvider)
```

<a id="sym-25651"></a>

## SFlipbookEditorViewportToolbar::GenerateShowMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookEditorViewportToolbar.cpp, строка 18 · function

```
TSharedRef<SWidget> SFlipbookEditorViewportToolbar::GenerateShowMenu() const
```

AST · строки 18–41

```
20 Вызывает GetInfoProvider().OnFloatingButtonClicked()
22 Объявляет — TSharedRef<SEditorViewport> ViewportRef = GetInfoProvider().GetViewportWidget();
24 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
25 Объявляет — FMenuBuilder ShowMenuBuilder(bInShouldCloseWindowAfterMenuSelection, ViewportRef->GetCommandList());
27 Вызывает ShowMenuBuilder.AddMenuEntry(FFlipbookEditorCommands::Get().SetShowSockets)
28 Вызывает ShowMenuBuilder.AddMenuEntry(FFlipbookEditorCommands::Get().SetShowPivot)
30 Вызывает ShowMenuBuilder.AddMenuSeparator()
32 Вызывает ShowMenuBuilder.AddMenuEntry(FFlipbookEditorCommands::Get().SetShowGrid)
33 Вызывает ShowMenuBuilder.AddMenuEntry(FFlipbookEditorCommands::Get().SetShowBounds)
35 Вызывает ShowMenuBuilder.AddMenuSeparator()
37 Вызывает ShowMenuBuilder.AddMenuEntry(FFlipbookEditorCommands::Get().SetShowCollision)
40 Возвращает ShowMenuBuilder.MakeWidget()
```

<a id="sym-25652"></a>

## SFlipbookEditorViewportToolbar::SLATE_BEGIN_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookEditorViewportToolbar.h, строка 11 · function

```
SFlipbookEditorViewportToolbar::SLATE_BEGIN_ARGS(SFlipbookEditorViewportToolbar)
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-25653"></a>

## SFlipbookEditorViewportToolbar::SLATE_END_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookEditorViewportToolbar.h, строка 12 · prototype

```
SFlipbookEditorViewportToolbar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-25654"></a>

## SFlipbookEditorViewportToolbar::GenerateShowMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookEditorViewportToolbar.h, строка 17 · prototype

```
TSharedRef<SWidget> SFlipbookEditorViewportToolbar::GenerateShowMenu() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25651)

Комментарий исходника

```
SCommonEditorViewportToolbarBase interface
```

<a id="sym-25655"></a>

## SFlipbookTimeline::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.cpp, строка 26 · function

```
void SFlipbookTimeline::Construct(const FArguments & InArgs,TSharedPtr<FUICommandList> InCommandList)
```

AST · строки 26–107

```
28 Записывает в FlipbookBeingEdited значение InArgs._FlipbookBeingEdited
29 Записывает в PlayTime значение InArgs._PlayTime
30 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
31 Записывает в CommandList значение InCommandList
33 Записывает в SlateUnitsPerFrame значение 120.0f
35 Записывает в BackgroundPerFrameSlices значение SNew(SHorizontalBox)
37 Записывает в TimelineHeader значение SNew(STimelineHeader) .SlateUnitsPerFrame(this, &SFlipbookTimeline::GetSlateUnitsPerFrame) .FlipbookBeingEdited(FlipbookBeingEdited) .PlayTime(PlayTime)
42 Записывает в TimelineTrack значение SNew(SFlipbookTimelineTrack, CommandList) .SlateUnitsPerFrame(this, &SFlipbookTimeline::GetSlateUnitsPerFrame) .FlipbookBeingEdited(FlipbookBeingEdited) .OnSelectionChanged(OnSelectionChanged)
47 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SScrollBox) .Orientation(Orient_Horizontal) .ScrollBarAlwaysVisible(true) .OnUserScrolled(this, &SFlipbookTimeline::AnimationScrollBar_OnUserScrolled) +SScrollBox::Slot() [ SNew(SOverlay) // Per-frame background +SOverlay::Slot() .VAlign(VAlign_Fill) [ BackgroundPerFrameSlices.ToSharedRef() ] // Flipbook header and track +SOverlay::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0,0,0,2) [ TimelineHeader.ToSharedRef() ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .HeightOverride(FFlipbookUIConstants::FrameHeight) [ TimelineTrack.ToSharedRef() ] ] ] // Empty flipbook instructions + SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Visibility(this, &SFlipbookTimeline::NoFramesWarningVisibility) .Text(LOCTEXT("EmptyTimelineInstruction", "Right-click here or drop in sprites to add key frames")) ] ] ] ]
103 Объявляет — UPaperFlipbook* Flipbook = FlipbookBeingEdited.Get();
104 Записывает в NumKeyFramesFromLastRebuild значение (Flipbook != nullptr) ? Flipbook->GetNumKeyFrames() : 0
105 Записывает в NumFramesFromLastRebuild значение (Flipbook != nullptr) ? Flipbook->GetNumFrames() : 0
106 Вызывает RebuildPerFrameBG()
```

<a id="sym-25656"></a>

## SFlipbookTimeline::OnDragEnter

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.cpp, строка 109 · function

```
void SFlipbookTimeline::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 109–122

```
111 Вызывает SCompoundWidget::OnDragEnter(MyGeometry, DragDropEvent)
113 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
114 Если (!Operation.IsValid())
117 Иначе
117   Если (Operation->IsOfType<FFlipbookKeyFrameDragDropOp>())
119     Объявляет — const auto& FrameDragDropOp = StaticCastSharedPtr<FFlipbookKeyFrameDragDropOp>(Operation);
120     Вызывает FrameDragDropOp->SetCanDropHere(true)
```

<a id="sym-25657"></a>

## SFlipbookTimeline::OnDragLeave

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.cpp, строка 124 · function

```
void SFlipbookTimeline::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 124–137

```
126 Вызывает SCompoundWidget::OnDragLeave(DragDropEvent)
128 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
129 Если (!Operation.IsValid())
132 Иначе
132   Если (Operation->IsOfType<FFlipbookKeyFrameDragDropOp>())
134     Объявляет — const auto& FrameDragDropOp = StaticCastSharedPtr<FFlipbookKeyFrameDragDropOp>(Operation);
135     Вызывает FrameDragDropOp->SetCanDropHere(false)
```

<a id="sym-25658"></a>

## SFlipbookTimeline::OnDrop

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.cpp, строка 139 · function

```
FReply SFlipbookTimeline::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 139–164

```
141 Объявляет — bool bWasDropHandled = false;
143 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
144 Если (!Operation.IsValid())
147 Иначе
147   Если (Operation->IsOfType<FAssetDragDropOp>())
149     Объявляет — const auto& AssetDragDropOp = StaticCastSharedPtr<FAssetDragDropOp>(Operation);
150     Вызывает OnAssetsDropped(*AssetDragDropOp)
151     Записывает в bWasDropHandled значение true
153   Иначе
153     Если (Operation->IsOfType<FFlipbookKeyFrameDragDropOp>())
155       Объявляет — const auto& FrameDragDropOp = StaticCastSharedPtr<FFlipbookKeyFrameDragDropOp>(Operation);
156       Если (UPaperFlipbook* ThisFlipbook = FlipbookBeingEdited.Get())
158         Вызывает FrameDragDropOp->AppendToFlipbook(ThisFlipbook)
159         Записывает в bWasDropHandled значение true
163 Возвращает bWasDropHandled ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-25659"></a>

## SFlipbookTimeline::OnAssetsDropped

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.cpp, строка 166 · function

```
void SFlipbookTimeline::OnAssetsDropped(const class FAssetDragDropOp & DragDropOp)
```

AST · строки 166–202

```
169 Объявляет — TArray<FPaperFlipbookKeyFrame> NewFrames;
170 Перебор — for (const FAssetData& AssetData : DragDropOp.GetAssets())
172   Если (UObject* Object = AssetData.GetAsset())
174     Если (UPaperSprite* SpriteAsset = Cast<UPaperSprite>(Object))
177       Объявляет — FPaperFlipbookKeyFrame& NewFrame = *new (NewFrames) FPaperFlipbookKeyFrame();
178       Записывает в NewFrame.Sprite значение SpriteAsset
180     Иначе
180       Если (UPaperFlipbook* FlipbookAsset = Cast<UPaperFlipbook>(Object))
183         Цикл — for (int32 KeyIndex = 0; KeyIndex < FlipbookAsset->GetNumKeyFrames(); ++KeyIndex)
185           Объявляет — const FPaperFlipbookKeyFrame& OtherFlipbookFrame = FlipbookAsset->GetKeyFrameChecked(KeyIndex);
186           Объявляет — FPaperFlipbookKeyFrame& NewFrame = *new (NewFrames) FPaperFlipbookKeyFrame();
187           Записывает в NewFrame значение OtherFlipbookFrame
193 Объявляет — UPaperFlipbook* ThisFlipbook = FlipbookBeingEdited.Get();
194 Если (NewFrames.Num() && (ThisFlipbook != nullptr))
196   Объявляет — const FScopedTransaction Transaction(LOCTEXT("DroppedAssetOntoTimelineTransaction", "Insert assets as frames"));
197   Вызывает ThisFlipbook->Modify()
199   Объявляет — FScopedFlipbookMutator EditLock(ThisFlipbook);
200   Вызывает EditLock.KeyFrames.Append(NewFrames)
```

<a id="sym-25660"></a>

## SFlipbookTimeline::OnPaint

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.cpp, строка 204 · function

```
int32 SFlipbookTimeline::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 204–232

```
206 Записывает в LayerId значение SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
208 Объявляет — const float CurrentTimeSecs = PlayTime.Get();
209 Объявляет — UPaperFlipbook* Flipbook = FlipbookBeingEdited.Get();
210 Объявляет — const float TotalTimeSecs = (Flipbook != nullptr) ? Flipbook->GetTotalDuration() : 0.0f;
211 Объявляет — const int32 TotalNumFrames = (Flipbook != nullptr) ? Flipbook->GetNumFrames() : 0;
213 Объявляет — const float SlateTotalDistance = SlateUnitsPerFrame * TotalNumFrames;
214 Объявляет — const float CurrentTimeXPos = (((CurrentTimeSecs / TotalTimeSecs) * SlateTotalDistance) - AnimationScrollBarPosition) + FMath::Clamp((AllottedGeometry.GetLocalSize().X + AnimationScrollBarPosition) - SlateTotalDistance, 0.0f, AnimationScrollBarPosition);
217 Операция — ++LayerId
218 Объявляет — TArray<FVector2D> LinePoints;
219 Вызывает LinePoints.Add(FVector2D(CurrentTimeXPos, 0.f))
220 Вызывает LinePoints.Add(FVector2D(CurrentTimeXPos, AllottedGeometry.GetLocalSize().Y))
222 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, FLinearColor::Red )
231 Возвращает LayerId
```

<a id="sym-25661"></a>

## SFlipbookTimeline::OnMouseWheel

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.cpp, строка 234 · function

```
FReply SFlipbookTimeline::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 234–252

```
236 Если (MouseEvent.IsControlDown())
238   Объявляет — const float DirectionScale = 0.08f;
239   Объявляет — const float MinFrameSize = 16.0f;
240   Объявляет — const float Direction = MouseEvent.GetWheelDelta();
241   Объявляет — const float NewUnitsPerFrame = FMath::Max(MinFrameSize, SlateUnitsPerFrame * (1.0f + Direction * DirectionScale));
242   Записывает в SlateUnitsPerFrame значение NewUnitsPerFrame
244   Вызывает CheckForRebuild(/*bRebuildAll=*/ true)
246   Возвращает FReply::Handled()
248 Иначе
250   Возвращает FReply::Unhandled()
```

<a id="sym-25662"></a>

## SFlipbookTimeline::GenerateContextMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.cpp, строка 254 · function

```
TSharedRef<SWidget> SFlipbookTimeline::GenerateContextMenu()
```

AST · строки 254–267

```
256 Объявляет — FMenuBuilder MenuBuilder(true, CommandList);
257 Вызывает MenuBuilder.BeginSection("KeyframeActions", LOCTEXT("KeyframeActionsSectionHeader", "Keyframe Actions"))
262 Вызывает MenuBuilder.AddMenuEntry(FFlipbookEditorCommands::Get().AddNewFrame)
264 Вызывает MenuBuilder.EndSection()
266 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-25663"></a>

## SFlipbookTimeline::OnMouseButtonUp

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.cpp, строка 269 · function

```
FReply SFlipbookTimeline::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 269–283

```
271 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
273   Объявляет — TSharedRef<SWidget> MenuContents = GenerateContextMenu();
274   Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
275   Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuContents, MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
277   Возвращает FReply::Handled()
279 Иначе
281   Возвращает FReply::Unhandled()
```

<a id="sym-25664"></a>

## SFlipbookTimeline::Tick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.cpp, строка 285 · function

```
void SFlipbookTimeline::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление CheckForRebuild без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 285–288

```
287 Вызывает CheckForRebuild()
```

<a id="sym-25665"></a>

## SFlipbookTimeline::CheckForRebuild

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.cpp, строка 290 · function

```
void SFlipbookTimeline::CheckForRebuild(bool bRebuildAll)
```

AST · строки 290–308

```
292 Объявляет — UPaperFlipbook* Flipbook = FlipbookBeingEdited.Get();
294 Объявляет — const int32 NewNumKeyframes = (Flipbook != nullptr) ? Flipbook->GetNumKeyFrames() : 0;
295 Если ((NewNumKeyframes != NumKeyFramesFromLastRebuild) || bRebuildAll)
297   Записывает в NumKeyFramesFromLastRebuild значение NewNumKeyframes
298   Вызывает TimelineTrack->Rebuild()
301 Объявляет — const int32 NewNumFrames = (Flipbook != nullptr) ? Flipbook->GetNumFrames() : 0;
302 Если ((NewNumFrames != NumFramesFromLastRebuild) || bRebuildAll)
304   Записывает в NumFramesFromLastRebuild значение NewNumFrames
305   Вызывает TimelineHeader->Rebuild()
306   Вызывает RebuildPerFrameBG()
```

<a id="sym-25666"></a>

## SFlipbookTimeline::NoFramesWarningVisibility

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.cpp, строка 310 · function

```
EVisibility SFlipbookTimeline::NoFramesWarningVisibility() const
```

AST · строки 310–315

```
312 Объявляет — UPaperFlipbook* Flipbook = FlipbookBeingEdited.Get();
313 Объявляет — const int32 TotalNumFrames = (Flipbook != nullptr) ? Flipbook->GetNumFrames() : 0;
314 Возвращает (TotalNumFrames == 0) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-25667"></a>

## SFlipbookTimeline::RebuildPerFrameBG

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.cpp, строка 317 · function

```
void SFlipbookTimeline::RebuildPerFrameBG()
```

AST · строки 317–337

```
319 Объявляет — const FLinearColor BackgroundColors[2] = { FLinearColor(1.0f, 1.0f, 1.0f, 0.05f), FLinearColor(0.0f, 0.0f, 0.0f, 0.05f) };
321 Вызывает BackgroundPerFrameSlices->ClearChildren()
322 Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFramesFromLastRebuild; ++FrameIndex)
324   Объявляет — const FLinearColor& BackgroundColorForFrameIndex = BackgroundColors[FrameIndex & 1];
326   Операция — BackgroundPerFrameSlices->AddSlot() .AutoWidth() [ SNew(SBox) .WidthOverride(SlateUnitsPerFrame) [ SNew(SColorBlock) .Color(BackgroundColorForFrameIndex) ] ]
```

<a id="sym-25668"></a>

## SFlipbookTimeline::AnimationScrollBar_OnUserScrolled

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.cpp, строка 339 · function

```
void SFlipbookTimeline::AnimationScrollBar_OnUserScrolled(float ScrollOffset)
```

Выполняет присваивание AnimationScrollBarPosition из ScrollOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 339–342

```
341 Записывает в AnimationScrollBarPosition значение ScrollOffset
```

<a id="sym-25669"></a>

## DECLARE_DELEGATE_OneParam

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.h, строка 17 · prototype

```
DECLARE_DELEGATE_OneParam(FOnFlipbookKeyframeSelectionChanged,int32)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFlipbookKeyframeSelectionChanged,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-25670"></a>

## SFlipbookTimeline::SLATE_BEGIN_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.h, строка 22 · function

```
SFlipbookTimeline::SLATE_BEGIN_ARGS(SFlipbookTimeline)
```

AST · строки 22–25

```
23 Инициализирует — : _FlipbookBeingEdited(nullptr) , _PlayTime(0)
25 Пустое тело функции.
```

<a id="sym-25671"></a>

## SFlipbookTimeline::SLATE_ATTRIBUTE

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.h, строка 27 · prototype

```
SFlipbookTimeline::SLATE_ATTRIBUTE(class UPaperFlipbook *,FlipbookBeingEdited)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-25672"></a>

## SFlipbookTimeline::OnDragEnter

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.h, строка 35 · prototype

```
void SFlipbookTimeline::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0026.md#sym-25656)

Комментарий исходника

```
SWidget interface
```

<a id="sym-25673"></a>

## SFlipbookTimeline::OnDragLeave

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.h, строка 36 · prototype

```
void SFlipbookTimeline::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0026.md#sym-25657)

<a id="sym-25674"></a>

## SFlipbookTimeline::OnDrop

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.h, строка 37 · prototype

```
FReply SFlipbookTimeline::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0026.md#sym-25658)

<a id="sym-25675"></a>

## SFlipbookTimeline::OnPaint

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.h, строка 38 · prototype

```
int32 SFlipbookTimeline::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25660)

<a id="sym-25676"></a>

## SFlipbookTimeline::OnMouseWheel

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.h, строка 39 · prototype

```
FReply SFlipbookTimeline::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0026.md#sym-25661)

<a id="sym-25677"></a>

## SFlipbookTimeline::OnMouseButtonUp

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.h, строка 40 · prototype

```
FReply SFlipbookTimeline::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0026.md#sym-25663)

<a id="sym-25678"></a>

## SFlipbookTimeline::Tick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.h, строка 41 · prototype

```
void SFlipbookTimeline::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0026.md#sym-25664)

<a id="sym-25679"></a>

## SFlipbookTimeline::OnAssetsDropped

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.h, строка 45 · prototype

```
void SFlipbookTimeline::OnAssetsDropped(const class FAssetDragDropOp & DragDropOp)
```

[Разбор связанной реализации](symbols-0026.md#sym-25659)

<a id="sym-25680"></a>

## SFlipbookTimeline::RebuildPerFrameBG

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.h, строка 46 · prototype

```
void SFlipbookTimeline::RebuildPerFrameBG()
```

[Разбор связанной реализации](symbols-0026.md#sym-25667)

<a id="sym-25681"></a>

## SFlipbookTimeline::GenerateContextMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.h, строка 48 · prototype

```
TSharedRef<SWidget> SFlipbookTimeline::GenerateContextMenu()
```

[Разбор связанной реализации](symbols-0026.md#sym-25662)

<a id="sym-25682"></a>

## SFlipbookTimeline::NoFramesWarningVisibility

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.h, строка 49 · prototype

```
EVisibility SFlipbookTimeline::NoFramesWarningVisibility() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25666)

<a id="sym-25683"></a>

## SFlipbookTimeline::CheckForRebuild

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.h, строка 50 · prototype

```
void SFlipbookTimeline::CheckForRebuild(bool bRebuildAll=false)
```

[Разбор связанной реализации](symbols-0026.md#sym-25665)

<a id="sym-25684"></a>

## SFlipbookTimeline::GetSlateUnitsPerFrame

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.h, строка 52 · function

```
float SFlipbookTimeline::GetSlateUnitsPerFrame() const
```

AST · строки 52–52

```
52 Возвращает SlateUnitsPerFrame
```

<a id="sym-25685"></a>

## SFlipbookTimeline::AnimationScrollBar_OnUserScrolled

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTimeline.h, строка 54 · prototype

```
void SFlipbookTimeline::AnimationScrollBar_OnUserScrolled(float ScrollOffset)
```

[Разбор связанной реализации](symbols-0026.md#sym-25668)

<a id="sym-25686"></a>

## SFlipbookTrackHandle::SLATE_BEGIN_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTrackHandle.h, строка 17 · function

```
SFlipbookTrackHandle::SLATE_BEGIN_ARGS(SFlipbookTrackHandle)
```

AST · строки 17–21

```
18 Инициализирует — : _SlateUnitsPerFrame(1) , _FlipbookBeingEdited(nullptr) , _KeyFrameIdx(INDEX_NONE)
21 Пустое тело функции.
```

<a id="sym-25687"></a>

## SFlipbookTrackHandle::SLATE_ATTRIBUTE

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTrackHandle.h, строка 23 · function

```
SFlipbookTrackHandle::SLATE_ATTRIBUTE(float,SlateUnitsPerFrame)
```

Границы Ctags · строки 23–42

```
31 Записывает в SlateUnitsPerFrame значение InArgs._SlateUnitsPerFrame
32 Записывает в FlipbookBeingEdited значение InArgs._FlipbookBeingEdited
33 Записывает в KeyFrameIdx значение InArgs._KeyFrameIdx
35 Записывает в DistanceDragged значение 0
36 Записывает в bDragging значение false
37 Записывает в StartingFrameRun значение INDEX_NONE
39 Вызывает SImage::Construct( SImage::FArguments() .Image(FPaperStyle::Get()->GetBrush("FlipbookEditor.RegionGrabHandle")))
```

<a id="sym-25688"></a>

## SFlipbookTrackHandle::OnMouseButtonDown

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTrackHandle.h, строка 44 · function

```
FReply SFlipbookTrackHandle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 44–57

```
46 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
48   Записывает в DistanceDragged значение 0
49   Записывает в StartingFrameRun значение INDEX_NONE
50   Возвращает FReply::Handled().CaptureMouse(SharedThis(this)).UseHighPrecisionMouseMovement(SharedThis(this))
52 Иначе
55   Возвращает FReply::Unhandled()
```

<a id="sym-25689"></a>

## SFlipbookTrackHandle::OnMouseButtonUp

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTrackHandle.h, строка 59 · function

```
FReply SFlipbookTrackHandle::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 59–92

```
61 Если ((MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton) && this->HasMouseCapture())
63   Если (bDragging && (StartingFrameRun != INDEX_NONE))
65     Объявляет — UPaperFlipbook* Flipbook = FlipbookBeingEdited.Get();
66     Если (Flipbook && Flipbook->IsValidKeyFrameIndex(KeyFrameIdx))
68       Объявляет — const FPaperFlipbookKeyFrame& KeyFrame = Flipbook->GetKeyFrameChecked(KeyFrameIdx);
70       Если (KeyFrame.FrameRun != StartingFrameRun)
72         Вызывает Flipbook->MarkPackageDirty()
73         Вызывает Flipbook->PostEditChange()
78   Записывает в bDragging значение false
80   Объявляет — FIntPoint NewMousePos( (MyGeometry.AbsolutePosition.X + MyGeometry.GetLocalSize().X / 2) * MyGeometry.Scale, (MyGeometry.AbsolutePosition.Y + MyGeometry.GetLocalSize().Y / 2) * MyGeometry.Scale );
85   Возвращает FReply::Handled().ReleaseMouseCapture().SetMousePos(NewMousePos)
88 Иначе
90   Возвращает FReply::Unhandled()
```

<a id="sym-25690"></a>

## SFlipbookTrackHandle::OnMouseMove

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTrackHandle.h, строка 94 · function

```
FReply SFlipbookTrackHandle::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 94–129

```
96 Если (this->HasMouseCapture())
98   Объявляет — UPaperFlipbook* Flipbook = FlipbookBeingEdited.Get();
99   Если (Flipbook && Flipbook->IsValidKeyFrameIndex(KeyFrameIdx))
101     Обновляет DistanceDragged операцией += с MouseEvent.GetCursorDelta().X
103     Если (!bDragging)
105       Если (FMath::Abs(DistanceDragged) > FSlateApplication::Get().GetDragTriggerDistance())
107         Объявляет — const FPaperFlipbookKeyFrame& KeyFrame = Flipbook->GetKeyFrameChecked(KeyFrameIdx);
108         Записывает в StartingFrameRun значение KeyFrame.FrameRun
109         Записывает в bDragging значение true
112     Иначе
114       Объявляет — float LocalSlateUnitsPerFrame = SlateUnitsPerFrame.Get();
115       Если (LocalSlateUnitsPerFrame != 0)
117         Объявляет — FScopedFlipbookMutator EditLock(Flipbook);
118         Объявляет — FPaperFlipbookKeyFrame& KeyFrame = EditLock.KeyFrames[KeyFrameIdx];
119         Записывает в KeyFrame.FrameRun значение StartingFrameRun + (DistanceDragged / LocalSlateUnitsPerFrame)
120         Записывает в KeyFrame.FrameRun значение FMath::Max<int32>(1, KeyFrame.FrameRun)
125   Возвращает FReply::Handled()
128 Возвращает FReply::Unhandled()
```

<a id="sym-25691"></a>

## SFlipbookTrackHandle::OnCursorQuery

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/SFlipbookTrackHandle.h, строка 131 · function

```
FCursorReply SFlipbookTrackHandle::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

Возвращает результат FCursorReply::Cursor с аргументами bDragging ? EMouseCursor::None : EMouseCursor::ResizeLeftRight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает FCursorReply::Cursor(bDragging ? EMouseCursor::None : EMouseCursor::ResizeLeftRight)
```

<a id="sym-25692"></a>

## STimelineHeader::SLATE_BEGIN_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineHeader.h, строка 18 · function

```
STimelineHeader::SLATE_BEGIN_ARGS(STimelineHeader)
```

AST · строки 18–22

```
19 Инициализирует — : _SlateUnitsPerFrame(1) , _FlipbookBeingEdited((class UPaperFlipbook*)nullptr) , _PlayTime(0)
22 Пустое тело функции.
```

<a id="sym-25693"></a>

## STimelineHeader::SLATE_ATTRIBUTE

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineHeader.h, строка 24 · function

```
STimelineHeader::SLATE_ATTRIBUTE(float,SlateUnitsPerFrame)
```

Границы Ctags · строки 24–43

```
31 Записывает в SlateUnitsPerFrame значение InArgs._SlateUnitsPerFrame
32 Записывает в FlipbookBeingEdited значение InArgs._FlipbookBeingEdited
33 Записывает в PlayTime значение InArgs._PlayTime
35 Записывает в NumFramesFromLastRebuild значение 0
37 Операция — ChildSlot [ SAssignNew(MainBoxPtr, SHorizontalBox) ]
42 Вызывает Rebuild()
```

<a id="sym-25694"></a>

## STimelineHeader::Rebuild

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineHeader.h, строка 45 · function

```
void STimelineHeader::Rebuild()
```

AST · строки 45–75

```
47 Вызывает MainBoxPtr->ClearChildren()
49 Объявляет — UPaperFlipbook* Flipbook = FlipbookBeingEdited.Get();
50 Объявляет — const float LocalSlateUnitsPerFrame = SlateUnitsPerFrame.Get();
51 Если ((Flipbook != nullptr) && (LocalSlateUnitsPerFrame > 0))
53   Объявляет — const int32 NumFrames = Flipbook->GetNumFrames();
54   Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
56     Операция — MainBoxPtr->AddSlot() .AutoWidth() [ SNew(SBox) .WidthOverride(LocalSlateUnitsPerFrame) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(FText::AsNumber(FrameIndex)) ] ]
69   Записывает в NumFramesFromLastRebuild значение NumFrames
71 Иначе
73   Записывает в NumFramesFromLastRebuild значение 0
```

<a id="sym-25695"></a>

## SFlipbookKeyframeWidget::GenerateContextMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.cpp, строка 24 · function

```
TSharedRef<SWidget> SFlipbookKeyframeWidget::GenerateContextMenu()
```

AST · строки 24–67

```
26 Объявляет — const FFlipbookEditorCommands& Commands = FFlipbookEditorCommands::Get();
28 Вызывает OnSelectionChanged.ExecuteIfBound(FrameIndex)
30 Объявляет — FMenuBuilder MenuBuilder(true, CommandList);
32 Объявляет — FNumberFormattingOptions NoCommas;
33 Записывает в NoCommas.UseGrouping значение false
35 Объявляет — const FText KeyframeSectionTitle = FText::Format(LOCTEXT("KeyframeXActionsSectionHeader", "Keyframe #{0} Actions"), FText::AsNumber(FrameIndex, &NoCommas));
36 Вызывает MenuBuilder.BeginSection("KeyframeActions", KeyframeSectionTitle)
41 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Duplicate)
42 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
44 Вызывает MenuBuilder.AddMenuSeparator()
46 Вызывает MenuBuilder.AddMenuEntry(Commands.AddNewFrameBefore)
47 Вызывает MenuBuilder.AddMenuEntry(Commands.AddNewFrameAfter)
49 Вызывает MenuBuilder.EndSection()
53 Объявляет — TAttribute<FText> CurrentAssetTitle = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SFlipbookKeyframeWidget::GetKeyframeAssetName));
54 Вызывает MenuBuilder.BeginSection("KeyframeAssetActions", CurrentAssetTitle)
56 Вызывает MenuBuilder.AddMenuEntry(Commands.ShowInContentBrowser)
57 Вызывает MenuBuilder.AddMenuEntry(Commands.EditSpriteFrame)
59 Вызывает MenuBuilder.AddSubMenu( Commands.PickNewSpriteFrame->GetLabel(), Commands.PickNewSpriteFrame->GetDescription(), FNewMenuDelegate::CreateSP(this, &SFlipbookKeyframeWidget::OpenSpritePickerMenu))
64 Вызывает MenuBuilder.EndSection()
66 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-25696"></a>

## SFlipbookKeyframeWidget::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.cpp, строка 69 · function

```
void SFlipbookKeyframeWidget::Construct(const FArguments & InArgs,int32 InFrameIndex,TSharedPtr<FUICommandList> InCommandList)
```

AST · строки 69–127

```
71 Записывает в FrameIndex значение InFrameIndex
73 Объявляет — const FFlipbookEditorCommands& Commands = FFlipbookEditorCommands::Get();
74 Записывает в CommandList значение MakeShareable(new FUICommandList)
75 Вызывает CommandList->Append(InCommandList.ToSharedRef())
76 Вызывает CommandList->MapAction(Commands.ShowInContentBrowser, FExecuteAction::CreateSP(this, &SFlipbookKeyframeWidget::ShowInContentBrowser))
77 Вызывает CommandList->MapAction(Commands.EditSpriteFrame, FExecuteAction::CreateSP(this, &SFlipbookKeyframeWidget::EditKeyFrame))
79 Записывает в SlateUnitsPerFrame значение InArgs._SlateUnitsPerFrame
80 Записывает в FlipbookBeingEdited значение InArgs._FlipbookBeingEdited
81 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
84 Объявляет — const auto BorderColorDelegate = [](TAttribute<UPaperFlipbook*> ThisFlipbookPtr, int32 TestIndex) -> FSlateColor { UPaperFlipbook* FlipbookPtr = ThisFlipbookPtr.Get(); const bool bFrameValid = (FlipbookPtr != nullptr) && (FlipbookPtr->GetSpriteAtFrame(TestIndex) != nullptr); return bFrameValid ? FLinearColor::White : FLinearColor::Black; };
91 Операция — ChildSlot [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SBox) .Padding(FFlipbookUIConstants::FramePadding) .WidthOverride(this, &SFlipbookKeyframeWidget::GetFrameWidth) [ SNew(SBorder) .BorderImage(FPaperStyle::Get()->GetBrush("FlipbookEditor.RegionBody")) .BorderBackgroundColor_Static(BorderColorDelegate, FlipbookBeingEdited, FrameIndex) .OnMouseButtonUp(this, &SFlipbookKeyframeWidget::KeyframeOnMouseButtonUp) .ToolTipText(this, &SFlipbookKeyframeWidget::GetKeyframeTooltip) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FLinearColor::Black) .Text(this, &SFlipbookKeyframeWidget::GetKeyframeText) ] ] ] +SOverlay::Slot() .HAlign(HAlign_Right) [ SNew(SBox) .WidthOverride(FFlipbookUIConstants::HandleWidth) [ SNew(SFlipbookTrackHandle) .SlateUnitsPerFrame(SlateUnitsPerFrame) .FlipbookBeingEdited(FlipbookBeingEdited) .KeyFrameIdx(FrameIndex) ] ] ]
```

<a id="sym-25697"></a>

## SFlipbookKeyframeWidget::Construct::__anon2ea840020102

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.cpp, строка 85 · function

```
FSlateColor SFlipbookKeyframeWidget::Construct::__anon2ea840020102(TAttribute<UPaperFlipbook*> ThisFlipbookPtr, int32 TestIndex)
```

Лямбда AST · строки 85–89

```
84 Захват лямбды — []
86 Объявляет — UPaperFlipbook* FlipbookPtr = ThisFlipbookPtr.Get();
87 Объявляет — const bool bFrameValid = (FlipbookPtr != nullptr) && (FlipbookPtr->GetSpriteAtFrame(TestIndex) != nullptr);
88 Возвращает bFrameValid ? FLinearColor::White : FLinearColor::Black
```

<a id="sym-25698"></a>

## SFlipbookKeyframeWidget::OnMouseButtonDown

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.cpp, строка 129 · function

```
FReply SFlipbookKeyframeWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 129–137

```
131 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
133   Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
136 Возвращает FReply::Unhandled()
```

<a id="sym-25699"></a>

## SFlipbookKeyframeWidget::OnDragDetected

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.cpp, строка 139 · function

```
FReply SFlipbookKeyframeWidget::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 139–154

```
141 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
143   Объявляет — UPaperFlipbook* Flipbook = FlipbookBeingEdited.Get();
144   Если ((Flipbook != nullptr) && Flipbook->IsValidKeyFrameIndex(FrameIndex))
146     Объявляет — TSharedRef<FFlipbookKeyFrameDragDropOp> Operation = FFlipbookKeyFrameDragDropOp::New( GetFrameWidth().Get(), Flipbook, FrameIndex);
149     Возвращает FReply::Handled().BeginDragDrop(Operation)
153 Возвращает FReply::Unhandled()
```

<a id="sym-25700"></a>

## SFlipbookKeyframeWidget::OnDrop

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.cpp, строка 156 · function

```
FReply SFlipbookKeyframeWidget::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 156–185

```
158 Объявляет — bool bWasDropHandled = false;
160 Объявляет — UPaperFlipbook* Flipbook = FlipbookBeingEdited.Get();
161 Если ((Flipbook != nullptr) && Flipbook->IsValidKeyFrameIndex(FrameIndex))
164   Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
165   Если (!Operation.IsValid())
168   Иначе
168     Если (Operation->IsOfType<FAssetDragDropOp>())
170       Объявляет — const auto& AssetDragDropOp = StaticCastSharedPtr<FAssetDragDropOp>(Operation);
176     Иначе
176       Если (Operation->IsOfType<FFlipbookKeyFrameDragDropOp>())
178         Объявляет — const auto& FrameDragDropOp = StaticCastSharedPtr<FFlipbookKeyFrameDragDropOp>(Operation);
179         Вызывает FrameDragDropOp->InsertInFlipbook(Flipbook, FrameIndex)
180         Записывает в bWasDropHandled значение true
184 Возвращает bWasDropHandled ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-25701"></a>

## SFlipbookKeyframeWidget::KeyframeOnMouseButtonUp

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.cpp, строка 187 · function

```
FReply SFlipbookKeyframeWidget::KeyframeOnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 187–199

```
189 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
191   Объявляет — TSharedRef<SWidget> MenuContents = GenerateContextMenu();
192   Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
193   Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuContents, MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
195   Возвращает FReply::Handled()
198 Возвращает FReply::Unhandled()
```

<a id="sym-25702"></a>

## SFlipbookKeyframeWidget::GetKeyFrameData

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.cpp, строка 202 · function

```
const FPaperFlipbookKeyFrame * SFlipbookKeyframeWidget::GetKeyFrameData() const
```

AST · строки 202–211

```
204 Объявляет — UPaperFlipbook* Flipbook = FlipbookBeingEdited.Get();
205 Если ((Flipbook != nullptr) && Flipbook->IsValidKeyFrameIndex(FrameIndex))
207   Возвращает &(Flipbook->GetKeyFrameChecked(FrameIndex))
210 Возвращает nullptr
```

<a id="sym-25703"></a>

## SFlipbookKeyframeWidget::GetKeyframeAssetName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.cpp, строка 213 · function

```
FText SFlipbookKeyframeWidget::GetKeyframeAssetName() const
```

AST · строки 213–224

```
215 Если (const FPaperFlipbookKeyFrame* KeyFrame = GetKeyFrameData())
217   Объявляет — const FText SpriteLine = (KeyFrame->Sprite != nullptr) ? FText::FromString(KeyFrame->Sprite->GetName()) : LOCTEXT("NoSprite", "(none)");
218   Возвращает FText::Format(LOCTEXT("KeyFrameAssetName", "Current Asset: {0}"), SpriteLine)
220 Иначе
222   Возвращает LOCTEXT("KeyFrameAssetName_None", "Current Asset: (none)")
```

<a id="sym-25704"></a>

## SFlipbookKeyframeWidget::GetKeyframeText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.cpp, строка 226 · function

```
FText SFlipbookKeyframeWidget::GetKeyframeText() const
```

AST · строки 226–237

```
228 Если (const FPaperFlipbookKeyFrame* KeyFrame = GetKeyFrameData())
230   Если (KeyFrame->Sprite != nullptr)
232     Возвращает FText::AsCultureInvariant(KeyFrame->Sprite->GetName())
236 Возвращает FText::GetEmpty()
```

<a id="sym-25705"></a>

## SFlipbookKeyframeWidget::GetKeyframeTooltip

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.cpp, строка 239 · function

```
FText SFlipbookKeyframeWidget::GetKeyframeTooltip() const
```

AST · строки 239–257

```
241 Если (const FPaperFlipbookKeyFrame* KeyFrame = GetKeyFrameData())
243   Объявляет — const FText SpriteLine = (KeyFrame->Sprite != nullptr) ? FText::FromString(KeyFrame->Sprite->GetName()) : LOCTEXT("NoSprite", "(none)");
245   Объявляет — const FText FramesText = (KeyFrame->FrameRun == 1) ? LOCTEXT("SingularFrames", "frame") : LOCTEXT("PluralFrames", "frames");
247   Возвращает FText::Format(LOCTEXT("KeyFrameTooltip", "Sprite: {0}\nIndex: {1}\nDuration: {2} {3}"), SpriteLine, FText::AsNumber(FrameIndex), FText::AsNumber(KeyFrame->FrameRun), FramesText)
253 Иначе
255   Возвращает LOCTEXT("KeyFrameTooltip_Invalid", "Invalid key frame index")
```

<a id="sym-25706"></a>

## SFlipbookKeyframeWidget::GetFrameWidth

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.cpp, строка 259 · function

```
FOptionalSize SFlipbookKeyframeWidget::GetFrameWidth() const
```

AST · строки 259–269

```
261 Если (const FPaperFlipbookKeyFrame* KeyFrame = GetKeyFrameData())
263   Возвращает FMath::Max<float>(0, KeyFrame->FrameRun * SlateUnitsPerFrame.Get())
265 Иначе
267   Возвращает 1
```

<a id="sym-25707"></a>

## SFlipbookKeyframeWidget::OpenSpritePickerMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.cpp, строка 271 · function

```
void SFlipbookKeyframeWidget::OpenSpritePickerMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 271–293

```
273 Объявляет — const bool bAllowClear = true;
275 Объявляет — TArray<const UClass*> AllowedClasses;
276 Вызывает AllowedClasses.Add(UPaperSprite::StaticClass())
278 Объявляет — FAssetData CurrentAssetData;
279 Если (const FPaperFlipbookKeyFrame* KeyFrame = GetKeyFrameData())
281   Записывает в CurrentAssetData значение FAssetData(KeyFrame->Sprite)
284 Объявляет — TSharedRef<SWidget> AssetPickerWidget = PropertyCustomizationHelpers::MakeAssetPickerWithMenu(CurrentAssetData, bAllowClear, AllowedClasses, PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses(AllowedClasses), FOnShouldFilterAsset(), FOnAssetSelected::CreateSP(this, &SFlipbookKeyframeWidget::OnAssetSelected), FSimpleDelegate::CreateSP(this, &SFlipbookKeyframeWidget::CloseMenu));
292 Вызывает MenuBuilder.AddWidget(AssetPickerWidget, FText::GetEmpty(), /*bNoIndent=*/ true)
```

<a id="sym-25708"></a>

## SFlipbookKeyframeWidget::CloseMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.cpp, строка 295 · function

```
void SFlipbookKeyframeWidget::CloseMenu()
```

AST · строки 295–298

```
297 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-25709"></a>

## SFlipbookKeyframeWidget::OnAssetSelected

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.cpp, строка 300 · function

```
void SFlipbookKeyframeWidget::OnAssetSelected(const FAssetData & AssetData)
```

AST · строки 300–313

```
302 Если (UPaperFlipbook* Flipbook = FlipbookBeingEdited.Get())
304   Объявляет — FScopedFlipbookMutator EditLock(Flipbook);
306   Если (EditLock.KeyFrames.IsValidIndex(FrameIndex))
308     Объявляет — UPaperSprite* NewSprite = Cast<UPaperSprite>(AssetData.GetAsset());
310     Записывает в EditLock.KeyFrames[FrameIndex].Sprite значение NewSprite
```

<a id="sym-25710"></a>

## SFlipbookKeyframeWidget::ShowInContentBrowser

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.cpp, строка 315 · function

```
void SFlipbookKeyframeWidget::ShowInContentBrowser()
```

AST · строки 315–326

```
317 Если (const FPaperFlipbookKeyFrame* KeyFrame = GetKeyFrameData())
319   Если (KeyFrame->Sprite != nullptr)
321     Объявляет — TArray<UObject*> ObjectsToSync;
322     Вызывает ObjectsToSync.Add(KeyFrame->Sprite)
323     Вызывает GEditor->SyncBrowserToObjects(ObjectsToSync)
```

<a id="sym-25711"></a>

## SFlipbookKeyframeWidget::EditKeyFrame

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.cpp, строка 328 · function

```
void SFlipbookKeyframeWidget::EditKeyFrame()
```

AST · строки 328–337

```
330 Если (const FPaperFlipbookKeyFrame* KeyFrame = GetKeyFrameData())
332   Если (KeyFrame->Sprite != nullptr)
334     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(KeyFrame->Sprite)
```

<a id="sym-25712"></a>

## FFlipbookKeyFrameDragDropOp::GetDefaultDecorator

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.cpp, строка 342 · function

```
TSharedPtr<SWidget> FFlipbookKeyFrameDragDropOp::GetDefaultDecorator() const
```

AST · строки 342–361

```
344 Объявляет — const FLinearColor BorderColor = (KeyFrameData.Sprite != nullptr) ? FLinearColor::White : FLinearColor::Black;
346 Возвращает SNew(SBox) .WidthOverride(WidgetWidth - FFlipbookUIConstants::FramePadding.GetTotalSpaceAlong<Orient_Horizontal>()) .HeightOverride(FFlipbookUIConstants::FrameHeight - FFlipbookUIConstants::FramePadding.GetTotalSpaceAlong<Orient_Vertical>()) [ SNew(SBorder) .BorderImage(FPaperStyle::Get()->GetBrush("FlipbookEditor.RegionBody")) .BorderBackgroundColor(BorderColor) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FLinearColor::Black) .Text(BodyText) ] ]
```

<a id="sym-25713"></a>

## FFlipbookKeyFrameDragDropOp::OnDragged

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.cpp, строка 363 · function

```
void FFlipbookKeyFrameDragDropOp::OnDragged(const class FDragDropEvent & DragDropEvent)
```

AST · строки 363–369

```
365 Если (CursorDecoratorWindow.IsValid())
367   Вызывает CursorDecoratorWindow->MoveWindowTo(DragDropEvent.GetScreenSpacePosition())
```

<a id="sym-25714"></a>

## FFlipbookKeyFrameDragDropOp::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.cpp, строка 371 · function

```
void FFlipbookKeyFrameDragDropOp::Construct()
```

AST · строки 371–384

```
373 Записывает в MouseCursor значение EMouseCursor::GrabHandClosed
375 Если (UPaperFlipbook* Flipbook = SourceFlipbook.Get())
377   Если (UPaperSprite* Sprite = Flipbook->GetSpriteAtFrame(SourceFrameIndex))
379     Записывает в BodyText значение FText::AsCultureInvariant(Sprite->GetName())
383 Вызывает FDragDropOperation::Construct()
```

<a id="sym-25715"></a>

## FFlipbookKeyFrameDragDropOp::OnDrop

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.cpp, строка 386 · function

```
void FFlipbookKeyFrameDragDropOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

AST · строки 386–394

```
388 Если (!bDropWasHandled)
391   Вызывает InsertInFlipbook(SourceFlipbook.Get(), SourceFrameIndex)
392   Вызывает Transaction.Cancel()
```

<a id="sym-25716"></a>

## FFlipbookKeyFrameDragDropOp::AppendToFlipbook

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.cpp, строка 396 · function

```
void FFlipbookKeyFrameDragDropOp::AppendToFlipbook(UPaperFlipbook * DestinationFlipbook)
```

AST · строки 396–401

```
398 Вызывает DestinationFlipbook->Modify()
399 Объявляет — FScopedFlipbookMutator EditLock(DestinationFlipbook);
400 Вызывает EditLock.KeyFrames.Add(KeyFrameData)
```

<a id="sym-25717"></a>

## FFlipbookKeyFrameDragDropOp::InsertInFlipbook

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.cpp, строка 403 · function

```
void FFlipbookKeyFrameDragDropOp::InsertInFlipbook(UPaperFlipbook * DestinationFlipbook,int32 Index)
```

AST · строки 403–408

```
405 Вызывает DestinationFlipbook->Modify()
406 Объявляет — FScopedFlipbookMutator EditLock(DestinationFlipbook);
407 Вызывает EditLock.KeyFrames.Insert(KeyFrameData, Index)
```

<a id="sym-25718"></a>

## FFlipbookKeyFrameDragDropOp::New

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.cpp, строка 410 · function

```
TSharedRef<FFlipbookKeyFrameDragDropOp> FFlipbookKeyFrameDragDropOp::New(int32 InWidth,UPaperFlipbook * InFlipbook,int32 InFrameIndex)
```

AST · строки 410–428

```
413 Объявляет — TSharedRef<FFlipbookKeyFrameDragDropOp> Operation = MakeShareable(new FFlipbookKeyFrameDragDropOp);
414 Записывает в Operation->KeyFrameData значение InFlipbook->GetKeyFrameChecked(InFrameIndex)
415 Записывает в Operation->SourceFrameIndex значение InFrameIndex
416 Записывает в Operation->SourceFlipbook значение InFlipbook
417 Записывает в Operation->WidgetWidth значение InWidth
418 Вызывает Operation->Construct()
422 Вызывает InFlipbook->Modify()
423 Объявляет — FScopedFlipbookMutator EditLock(InFlipbook);
424 Вызывает EditLock.KeyFrames.RemoveAt(InFrameIndex)
427 Возвращает Operation
```

<a id="sym-25719"></a>

## FFlipbookKeyFrameDragDropOp::FFlipbookKeyFrameDragDropOp

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.cpp, строка 430 · function

```
FFlipbookKeyFrameDragDropOp::FFlipbookKeyFrameDragDropOp()
```

AST · строки 430–434

```
431 Инициализирует — : Transaction(LOCTEXT("MovedFramesInTimeline", "Reorder key frames"))
432 Пустое тело функции.
```

<a id="sym-25720"></a>

## SFlipbookTimelineTrack::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.cpp, строка 439 · function

```
void SFlipbookTimelineTrack::Construct(const FArguments & InArgs,TSharedPtr<FUICommandList> InCommandList)
```

AST · строки 439–452

```
441 Записывает в CommandList значение InCommandList
442 Записывает в SlateUnitsPerFrame значение InArgs._SlateUnitsPerFrame
443 Записывает в FlipbookBeingEdited значение InArgs._FlipbookBeingEdited
444 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
446 Операция — ChildSlot [ SAssignNew(MainBoxPtr, SHorizontalBox) ]
451 Вызывает Rebuild()
```

<a id="sym-25721"></a>

## SFlipbookTimelineTrack::Rebuild

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.cpp, строка 454 · function

```
void SFlipbookTimelineTrack::Rebuild()
```

AST · строки 454–473

```
456 Вызывает MainBoxPtr->ClearChildren()
459 Если (UPaperFlipbook* Flipbook = FlipbookBeingEdited.Get())
461   Цикл — for (int32 KeyFrameIdx = 0; KeyFrameIdx < Flipbook->GetNumKeyFrames(); ++KeyFrameIdx)
463     Операция — MainBoxPtr->AddSlot() .AutoWidth() [ SNew(SFlipbookKeyframeWidget, KeyFrameIdx, CommandList) .SlateUnitsPerFrame(this->SlateUnitsPerFrame) .FlipbookBeingEdited(this->FlipbookBeingEdited) .OnSelectionChanged(this->OnSelectionChanged) ]
```

<a id="sym-25722"></a>

## FFlipbookKeyFrameDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 28 · prototype

```
FFlipbookKeyFrameDragDropOp::DRAG_DROP_OPERATOR_TYPE(FFlipbookKeyFrameDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-25723"></a>

## FFlipbookKeyFrameDragDropOp::GetDefaultDecorator

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 38 · prototype

```
TSharedPtr<SWidget> FFlipbookKeyFrameDragDropOp::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25712)

Комментарий исходника

```
FDragDropOperation interface
```

<a id="sym-25724"></a>

## FFlipbookKeyFrameDragDropOp::OnDragged

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 39 · prototype

```
void FFlipbookKeyFrameDragDropOp::OnDragged(const class FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0026.md#sym-25713)

<a id="sym-25725"></a>

## FFlipbookKeyFrameDragDropOp::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 40 · prototype

```
void FFlipbookKeyFrameDragDropOp::Construct()
```

[Разбор связанной реализации](symbols-0026.md#sym-25714)

<a id="sym-25726"></a>

## FFlipbookKeyFrameDragDropOp::OnDrop

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 41 · prototype

```
void FFlipbookKeyFrameDragDropOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0026.md#sym-25715)

<a id="sym-25727"></a>

## FFlipbookKeyFrameDragDropOp::AppendToFlipbook

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 44 · prototype

```
void FFlipbookKeyFrameDragDropOp::AppendToFlipbook(UPaperFlipbook * DestinationFlipbook)
```

[Разбор связанной реализации](symbols-0026.md#sym-25716)

<a id="sym-25728"></a>

## FFlipbookKeyFrameDragDropOp::InsertInFlipbook

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 46 · prototype

```
void FFlipbookKeyFrameDragDropOp::InsertInFlipbook(UPaperFlipbook * DestinationFlipbook,int32 Index)
```

[Разбор связанной реализации](symbols-0026.md#sym-25717)

<a id="sym-25729"></a>

## FFlipbookKeyFrameDragDropOp::SetCanDropHere

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 48 · function

```
void FFlipbookKeyFrameDragDropOp::SetCanDropHere(bool bCanDropHere)
```

AST · строки 48–51

```
50 Записывает в MouseCursor значение bCanDropHere ? EMouseCursor::TextEditBeam : EMouseCursor::SlashedCircle
```

<a id="sym-25730"></a>

## FFlipbookKeyFrameDragDropOp::New

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 53 · prototype

```
TSharedRef<FFlipbookKeyFrameDragDropOp> FFlipbookKeyFrameDragDropOp::New(int32 InWidth,UPaperFlipbook * InFlipbook,int32 InFrameIndex)
```

[Разбор связанной реализации](symbols-0026.md#sym-25718)

<a id="sym-25731"></a>

## FFlipbookKeyFrameDragDropOp::FFlipbookKeyFrameDragDropOp

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 56 · prototype

```
FFlipbookKeyFrameDragDropOp::FFlipbookKeyFrameDragDropOp()
```

[Разбор связанной реализации](symbols-0026.md#sym-25719)

<a id="sym-25732"></a>

## SFlipbookKeyframeWidget::SLATE_BEGIN_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 65 · function

```
SFlipbookKeyframeWidget::SLATE_BEGIN_ARGS(SFlipbookKeyframeWidget)
```

AST · строки 65–68

```
66 Инициализирует — : _SlateUnitsPerFrame(1) , _FlipbookBeingEdited(nullptr)
68 Пустое тело функции.
```

<a id="sym-25733"></a>

## SFlipbookKeyframeWidget::SLATE_ATTRIBUTE

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 70 · prototype

```
SFlipbookKeyframeWidget::SLATE_ATTRIBUTE(float,SlateUnitsPerFrame)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-25734"></a>

## SFlipbookKeyframeWidget::OnMouseButtonDown

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 79 · prototype

```
FReply SFlipbookKeyframeWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0026.md#sym-25698)

Комментарий исходника

```
SWidget interface
```

<a id="sym-25735"></a>

## SFlipbookKeyframeWidget::OnDragDetected

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 80 · prototype

```
FReply SFlipbookKeyframeWidget::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0026.md#sym-25699)

<a id="sym-25736"></a>

## SFlipbookKeyframeWidget::OnDrop

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 81 · prototype

```
FReply SFlipbookKeyframeWidget::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0026.md#sym-25700)

<a id="sym-25737"></a>

## SFlipbookKeyframeWidget::KeyframeOnMouseButtonUp

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 85 · prototype

```
FReply SFlipbookKeyframeWidget::KeyframeOnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0026.md#sym-25701)

<a id="sym-25738"></a>

## SFlipbookKeyframeWidget::GetKeyframeAssetName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 87 · prototype

```
FText SFlipbookKeyframeWidget::GetKeyframeAssetName() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25703)

<a id="sym-25739"></a>

## SFlipbookKeyframeWidget::GetKeyframeText

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 88 · prototype

```
FText SFlipbookKeyframeWidget::GetKeyframeText() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25704)

<a id="sym-25740"></a>

## SFlipbookKeyframeWidget::GetKeyframeTooltip

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 89 · prototype

```
FText SFlipbookKeyframeWidget::GetKeyframeTooltip() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25705)

<a id="sym-25741"></a>

## SFlipbookKeyframeWidget::GenerateContextMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 91 · prototype

```
TSharedRef<SWidget> SFlipbookKeyframeWidget::GenerateContextMenu()
```

[Разбор связанной реализации](symbols-0026.md#sym-25695)

<a id="sym-25742"></a>

## SFlipbookKeyframeWidget::GetFrameWidth

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 93 · prototype

```
FOptionalSize SFlipbookKeyframeWidget::GetFrameWidth() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25706)

<a id="sym-25743"></a>

## SFlipbookKeyframeWidget::OpenSpritePickerMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 95 · prototype

```
void SFlipbookKeyframeWidget::OpenSpritePickerMenu(class FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0026.md#sym-25707)

<a id="sym-25744"></a>

## SFlipbookKeyframeWidget::OnAssetSelected

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 96 · prototype

```
void SFlipbookKeyframeWidget::OnAssetSelected(const struct FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0026.md#sym-25709)

<a id="sym-25745"></a>

## SFlipbookKeyframeWidget::CloseMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 97 · prototype

```
void SFlipbookKeyframeWidget::CloseMenu()
```

[Разбор связанной реализации](symbols-0026.md#sym-25708)

<a id="sym-25746"></a>

## SFlipbookKeyframeWidget::ShowInContentBrowser

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 98 · prototype

```
void SFlipbookKeyframeWidget::ShowInContentBrowser()
```

[Разбор связанной реализации](symbols-0026.md#sym-25710)

<a id="sym-25747"></a>

## SFlipbookKeyframeWidget::EditKeyFrame

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 99 · prototype

```
void SFlipbookKeyframeWidget::EditKeyFrame()
```

[Разбор связанной реализации](symbols-0026.md#sym-25711)

<a id="sym-25748"></a>

## SFlipbookKeyframeWidget::GetKeyFrameData

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 102 · prototype

```
const struct FPaperFlipbookKeyFrame * SFlipbookKeyframeWidget::GetKeyFrameData() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25702)

Комментарий исходника

```
Can return null
```

<a id="sym-25749"></a>

## SFlipbookTimelineTrack::SLATE_BEGIN_ARGS

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 118 · function

```
SFlipbookTimelineTrack::SLATE_BEGIN_ARGS(SFlipbookTimelineTrack)
```

AST · строки 118–121

```
119 Инициализирует — : _SlateUnitsPerFrame(1) , _FlipbookBeingEdited(nullptr)
121 Пустое тело функции.
```

<a id="sym-25750"></a>

## SFlipbookTimelineTrack::SLATE_ATTRIBUTE

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 123 · prototype

```
SFlipbookTimelineTrack::SLATE_ATTRIBUTE(float,SlateUnitsPerFrame)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-25751"></a>

## SFlipbookTimelineTrack::Rebuild

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/FlipbookEditor/STimelineTrack.h, строка 131 · prototype

```
void SFlipbookTimelineTrack::Rebuild()
```

[Разбор связанной реализации](symbols-0026.md#sym-25721)

<a id="sym-25752"></a>

## FGroupedSpriteComponentDetailsCustomization::MakeInstance

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/GroupedSprites/GroupedSpriteDetailsCustomization.cpp, строка 23 · function

```
TSharedRef<IDetailCustomization> FGroupedSpriteComponentDetailsCustomization::MakeInstance()
```

AST · строки 23–26

```
25 Возвращает MakeShareable(new FGroupedSpriteComponentDetailsCustomization())
```

<a id="sym-25753"></a>

## FGroupedSpriteComponentDetailsCustomization::FGroupedSpriteComponentDetailsCustomization

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/GroupedSprites/GroupedSpriteDetailsCustomization.cpp, строка 28 · function

```
FGroupedSpriteComponentDetailsCustomization::FGroupedSpriteComponentDetailsCustomization()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-25754"></a>

## FGroupedSpriteComponentDetailsCustomization::CustomizeDetails

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/GroupedSprites/GroupedSpriteDetailsCustomization.cpp, строка 32 · function

```
void FGroupedSpriteComponentDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 32–89

```
35 Объявляет — IDetailCategoryBuilder& SpriteCategory = DetailBuilder.EditCategory("Sprite", FText::GetEmpty(), ECategoryPriority::Important);
37 Вызывает ObjectsBeingCustomized.Empty()
38 Вызывает DetailBuilder.GetObjectsBeingCustomized(/*out*/ ObjectsBeingCustomized)
41 Объявляет — TSharedRef<SWrapBox> ButtonBox = SNew(SWrapBox).UseAllottedSize(true);
43 Объявляет — const float MinButtonSize = 100.0f;
44 Объявляет — const FMargin ButtonPadding(0.0f, 2.0f, 2.0f, 0.0f);
47 Операция — ButtonBox->AddSlot() .Padding(ButtonPadding) [ SNew(SBox) .MinDesiredWidth(MinButtonSize) [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Text(LOCTEXT("SplitSprites", "Split Sprites")) .ToolTipText(LOCTEXT("SplitSprites_Tooltip", "Splits all sprite instances into separate sprite actors or components")) .OnClicked(this, &FGroupedSpriteComponentDetailsCustomization::SplitSprites) ] ]
63 Операция — ButtonBox->AddSlot() .Padding(ButtonPadding) [ SNew(SBox) .MinDesiredWidth(MinButtonSize) [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Text(LOCTEXT("SortSprites", "Sort Sprites")) .ToolTipText(LOCTEXT("SortSprites_Tooltip", "Sorts all sprite instances according to the Translucency Sort Axis in the Rendering project settings")) .OnClicked(this, &FGroupedSpriteComponentDetailsCustomization::SortSprites) ] ]
79 Объявляет — FDetailWidgetRow& GroupActionsRow = SpriteCategory.AddCustomRow(LOCTEXT("GroupActionsSearchText", "Split Sort")) .WholeRowContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ ButtonBox ] ];
```

<a id="sym-25755"></a>

## FGroupedSpriteComponentDetailsCustomization::SplitSprites

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/GroupedSprites/GroupedSpriteDetailsCustomization.cpp, строка 91 · function

```
FReply FGroupedSpriteComponentDetailsCustomization::SplitSprites()
```

AST · строки 91–99

```
93 Объявляет — TArray<UObject*> StrongObjects;
94 Вызывает CopyFromWeakArray(StrongObjects, ObjectsBeingCustomized)
96 Вызывает FPaperGroupedSpriteUtilities::SplitSprites(StrongObjects)
98 Возвращает FReply::Handled()
```

<a id="sym-25756"></a>

## FGroupedSpriteComponentDetailsCustomization::SortSprites

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/GroupedSprites/GroupedSpriteDetailsCustomization.cpp, строка 101 · function

```
FReply FGroupedSpriteComponentDetailsCustomization::SortSprites()
```

AST · строки 101–122

```
103 Объявляет — TArray<UObject*> StrongObjects;
104 Вызывает CopyFromWeakArray(StrongObjects, ObjectsBeingCustomized)
106 Объявляет — TArray<UActorComponent*> ComponentList;
107 Объявляет — TArray<AActor*> IgnoredList;
108 Вызывает FPaperGroupedSpriteUtilities::BuildHarvestList(StrongObjects, UPaperGroupedSpriteComponent::StaticClass(), /*out*/ ComponentList, /*out*/ IgnoredList)
110 Объявляет — const FVector SortAxis = GetDefault<URendererSettings>()->TranslucentSortAxis;
112 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SortSpritesTransaction", "Sort instances in group"));
113 Перебор — for (UActorComponent* Component : ComponentList)
115   Объявляет — UPaperGroupedSpriteComponent* GroupedComponent = CastChecked<UPaperGroupedSpriteComponent>(Component);
116   Вызывает GroupedComponent->SortInstancesAlongAxis(SortAxis)
119 Вызывает GEditor->RedrawLevelEditingViewports(true)
121 Возвращает FReply::Handled()
```

<a id="sym-25757"></a>

## FGroupedSpriteComponentDetailsCustomization::MakeInstance

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/GroupedSprites/GroupedSpriteDetailsCustomization.h, строка 19 · prototype

```
TSharedRef<IDetailCustomization> FGroupedSpriteComponentDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0026.md#sym-25752)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-25758"></a>

## FGroupedSpriteComponentDetailsCustomization::CustomizeDetails

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/GroupedSprites/GroupedSpriteDetailsCustomization.h, строка 22 · prototype

```
void FGroupedSpriteComponentDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0026.md#sym-25754)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-25759"></a>

## FGroupedSpriteComponentDetailsCustomization::FGroupedSpriteComponentDetailsCustomization

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/GroupedSprites/GroupedSpriteDetailsCustomization.h, строка 26 · prototype

```
FGroupedSpriteComponentDetailsCustomization::FGroupedSpriteComponentDetailsCustomization()
```

[Разбор связанной реализации](symbols-0026.md#sym-25753)

<a id="sym-25760"></a>

## FGroupedSpriteComponentDetailsCustomization::SplitSprites

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/GroupedSprites/GroupedSpriteDetailsCustomization.h, строка 28 · prototype

```
FReply FGroupedSpriteComponentDetailsCustomization::SplitSprites()
```

[Разбор связанной реализации](symbols-0026.md#sym-25755)

<a id="sym-25761"></a>

## FGroupedSpriteComponentDetailsCustomization::SortSprites

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/GroupedSprites/GroupedSpriteDetailsCustomization.h, строка 29 · prototype

```
FReply FGroupedSpriteComponentDetailsCustomization::SortSprites()
```

[Разбор связанной реализации](symbols-0026.md#sym-25756)

<a id="sym-25762"></a>

## FPaperGroupedSpriteUtilities::BuildHarvestList

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/GroupedSprites/PaperGroupedSpriteUtilities.cpp, строка 21 · function

```
void FPaperGroupedSpriteUtilities::BuildHarvestList(const TArray<UObject * > & ObjectsToConsider,TSubclassOf<UActorComponent> HarvestClassType,TArray<UActorComponent * > & OutComponentsToHarvest,TArray<AActor * > & OutActorsToDelete)
```

AST · строки 21–60

```
24 Перебор — for (UObject* Object : ObjectsToConsider)
26   Если (Object == nullptr)
28     Переходит к следующей итерации — continue;
31   Если (AActor* SelectedActor = Cast<AActor>(Object))
33     Объявляет — bool bHadHarvestableComponents = false;
34     Перебор — for (UActorComponent* Component : SelectedActor->GetComponents())
36       Если (Component && Component->IsA(HarvestClassType) && !Component->IsEditorOnly())
38         Записывает в bHadHarvestableComponents значение true
39         Вызывает OutComponentsToHarvest.Add(Component)
43     Если (bHadHarvestableComponents)
45       Вызывает OutActorsToDelete.Add(SelectedActor)
48   Иначе
48     Если (UActorComponent* SelectedComponent = Cast<UActorComponent>(Object))
50       Если (SelectedComponent->IsA(HarvestClassType) && !SelectedComponent->IsEditorOnly())
52         Вызывает OutComponentsToHarvest.Add(SelectedComponent)
53         Если (AActor* SelectedComponentOwner = SelectedComponent->GetOwner())
55           Вызывает OutActorsToDelete.AddUnique(SelectedComponentOwner)
```

<a id="sym-25763"></a>

## FPaperGroupedSpriteUtilities::ComputeBoundsForComponents

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/GroupedSprites/PaperGroupedSpriteUtilities.cpp, строка 62 · function

```
FBox FPaperGroupedSpriteUtilities::ComputeBoundsForComponents(const TArray<UActorComponent * > & ComponentList)
```

AST · строки 62–75

```
64 Объявляет — FBox BoundsOfList(ForceInit);
66 Перебор — for (const UActorComponent* Component : ComponentList)
68   Если (const USceneComponent* SceneComponent = Cast<const USceneComponent>(Component))
70     Обновляет BoundsOfList операцией += с SceneComponent->Bounds.GetBox()
74 Возвращает BoundsOfList
```

<a id="sym-25764"></a>

## FPaperGroupedSpriteUtilities::SplitSprites

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/GroupedSprites/PaperGroupedSpriteUtilities.cpp, строка 77 · function

```
void FPaperGroupedSpriteUtilities::SplitSprites(const TArray<UObject * > & InObjectList)
```

AST · строки 77–160

```
79 Объявляет — TArray<UActorComponent*> ComponentsToHarvest;
80 Объявляет — TSubclassOf<UActorComponent> HarvestClassType = UPaperSpriteComponent::StaticClass();
81 Объявляет — TArray<AActor*> ActorsToDelete;
82 Объявляет — TArray<AActor*> ActorsCreated;
84 Вызывает FPaperGroupedSpriteUtilities::BuildHarvestList(InObjectList, UPaperGroupedSpriteComponent::StaticClass(), /*out*/ ComponentsToHarvest, /*out*/ ActorsToDelete)
86 Если (ComponentsToHarvest.Num() > 0)
88   Если (UWorld* World = ComponentsToHarvest[0]->GetWorld())
90     Объявляет — const FScopedTransaction Transaction(LOCTEXT("SplitSpritesTransation", "Split sprite instances"));
93     Перебор — for (UActorComponent* SourceComponent : ComponentsToHarvest)
95       Объявляет — UPaperGroupedSpriteComponent* SourceBatchComponent = CastChecked<UPaperGroupedSpriteComponent>(SourceComponent);
97       Перебор — for (const FSpriteInstanceData& InstanceData : SourceBatchComponent->GetPerInstanceSpriteData())
99         Если (InstanceData.SourceSprite != nullptr)
101           Объявляет — const FTransform InstanceTransform(FTransform(InstanceData.Transform) * SourceBatchComponent->GetComponentTransform());
103           Объявляет — FActorSpawnParameters SpawnParams;
104           Записывает в SpawnParams.bDeferConstruction значение true
105           Если (APaperSpriteActor* SpawnedActor = World->SpawnActor<APaperSpriteActor>(SpawnParams))
107             Объявляет — UPaperSpriteComponent* SpawnedSpriteComponent = SpawnedActor->GetRenderComponent();
110             Объявляет — FComponentReregisterContext ReregisterContext(SpawnedSpriteComponent);
112             Вызывает SpawnedSpriteComponent->Modify()
113             Вызывает SpawnedSpriteComponent->SetSpriteColor(InstanceData.VertexColor.ReinterpretAsLinear())
114             Вызывает SpawnedSpriteComponent->SetSprite(InstanceData.SourceSprite)
117             Объявляет — UMaterialInterface* InstanceMaterial = SourceBatchComponent->GetMaterial(InstanceData.MaterialIndex);
118             Если (InstanceMaterial != InstanceData.SourceSprite->GetMaterial(0))
120               Вызывает SpawnedSpriteComponent->SetMaterial(0, InstanceMaterial)
124             Вызывает UGameplayStatics::FinishSpawningActor(SpawnedActor, InstanceTransform)
125             Вызывает ActorsCreated.Add(SpawnedActor)
128             Вызывает FActorLabelUtilities::SetActorLabelUnique(SpawnedActor, InstanceData.SourceSprite->GetName())
135     Объявляет — ULayersSubsystem* Layers = GEditor->GetEditorSubsystem<ULayersSubsystem>();
136     Перебор — for (AActor* ActorToDelete : ActorsToDelete)
139       Вызывает GEditor->SelectActor(ActorToDelete, /*bSelected=*/ false, /*bNotify=*/ false)
140       Вызывает Layers->DisassociateActorFromLayers(ActorToDelete)
141       Вызывает World->EditorDestroyActor(ActorToDelete, /*bShouldModifyLevel=*/ true)
145     Вызывает GEditor->SelectNone(/*bNoteSelectionChange=*/ false, false, false)
146     Перебор — for (AActor* SpawnedActor : ActorsCreated)
148       Вызывает GEditor->SelectActor(SpawnedActor, /*bSelected=*/ true, /*bNotify=*/ true)
150     Вызывает GEditor->NoteSelectionChange()
152   Иначе
155     Вызывает UE_LOGF(LogPaper2DEditor, Warning, "Splitting sprites in the Blueprint editor is not currently supported")
159 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-25765"></a>

## FPaperGroupedSpriteUtilities::MergeSprites

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/GroupedSprites/PaperGroupedSpriteUtilities.cpp, строка 162 · function

```
void FPaperGroupedSpriteUtilities::MergeSprites(const TArray<UObject * > & InObjectList)
```

AST · строки 162–235

```
164 Объявляет — TArray<UActorComponent*> ComponentsToHarvest;
165 Объявляет — TSubclassOf<UActorComponent> HarvestClassType = UPaperSpriteComponent::StaticClass();
166 Объявляет — TArray<AActor*> ActorsToDelete;
168 Вызывает FPaperGroupedSpriteUtilities::BuildHarvestList(InObjectList, UPaperSpriteComponent::StaticClass(), /*out*/ ComponentsToHarvest, /*out*/ ActorsToDelete)
170 Если (ComponentsToHarvest.Num() > 0)
172   Если (UWorld* World = ComponentsToHarvest[0]->GetWorld())
174     Объявляет — const FBox ComponentBounds = ComputeBoundsForComponents(ComponentsToHarvest);
175     Объявляет — const FTransform MergedWorldTM(ComponentBounds.GetCenter());
177     Объявляет — FActorSpawnParameters SpawnParams;
178     Записывает в SpawnParams.bDeferConstruction значение true
180     Объявляет — const FScopedTransaction Transaction(LOCTEXT("MergeSpritesTransaction", "Merge sprite instances"));
182     Если (APaperGroupedSpriteActor* SpawnedActor = World->SpawnActor<APaperGroupedSpriteActor>(SpawnParams))
184       Вызывает SpawnedActor->Modify()
187       Объявляет — UPaperGroupedSpriteComponent* MergedSpriteComponent = SpawnedActor->GetRenderComponent();
188       Вызывает MergedSpriteComponent->Modify()
189       Объявляет — FComponentReregisterContext ReregisterContext(MergedSpriteComponent);
192       Перебор — for (UActorComponent* SourceComponent : ComponentsToHarvest)
194         Объявляет — UPaperSpriteComponent* SourceSpriteComponent = CastChecked<UPaperSpriteComponent>(SourceComponent);
196         Объявляет — UPaperSprite* Sprite = SourceSpriteComponent->GetSprite();
197         Объявляет — const FLinearColor SpriteColor = SourceSpriteComponent->GetSpriteColor();
198         Объявляет — const FTransform RelativeSpriteTransform = SourceSpriteComponent->GetComponentTransform().GetRelativeTransform(MergedWorldTM);
200         Объявляет — UMaterialInterface* OverrideMaterial = SourceSpriteComponent->GetMaterial(0);
201         Если ((Sprite == nullptr) || (OverrideMaterial == Sprite->GetMaterial(0)))
203           Записывает в OverrideMaterial значение nullptr
206         Вызывает MergedSpriteComponent->AddInstanceWithMaterial(RelativeSpriteTransform, Sprite, OverrideMaterial, /*bWorldSpace=*/ false, SpriteColor)
211       Вызывает UGameplayStatics::FinishSpawningActor(SpawnedActor, MergedWorldTM)
214       Объявляет — ULayersSubsystem* Layers = GEditor->GetEditorSubsystem<ULayersSubsystem>();
215       Перебор — for (AActor* ActorToDelete : ActorsToDelete)
218         Вызывает GEditor->SelectActor(ActorToDelete, /*bSelected=*/ false, /*bNotify=*/ false)
219         Вызывает Layers->DisassociateActorFromLayers(ActorToDelete)
220         Вызывает World->EditorDestroyActor(ActorToDelete, /*bShouldModifyLevel=*/ true)
224       Вызывает GEditor->SelectActor(SpawnedActor, /*bSelected=*/ true, /*bNotify=*/ true)
226     Иначе
229       Вызывает UE_LOGF(LogPaper2DEditor, Warning, "Merging sprites in the Blueprint editor is not currently supported")
234 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-25766"></a>

## FPaperGroupedSpriteUtilities::BuildHarvestList

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/GroupedSprites/PaperGroupedSpriteUtilities.h, строка 15 · prototype

```
void FPaperGroupedSpriteUtilities::BuildHarvestList(const TArray<UObject * > & ObjectsToConsider,TSubclassOf<UActorComponent> HarvestClassType,TArray<UActorComponent * > & OutComponentsToHarvest,TArray<AActor * > & OutActorsToDelete)
```

[Разбор связанной реализации](symbols-0026.md#sym-25762)

<a id="sym-25767"></a>

## FPaperGroupedSpriteUtilities::ComputeBoundsForComponents

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/GroupedSprites/PaperGroupedSpriteUtilities.h, строка 18 · prototype

```
FBox FPaperGroupedSpriteUtilities::ComputeBoundsForComponents(const TArray<UActorComponent * > & ComponentList)
```

[Разбор связанной реализации](symbols-0026.md#sym-25763)

Комментарий исходника

```
Computes the enclosing bounding box of the specified components (using their individual bounds)
```

<a id="sym-25768"></a>

## FPaperGroupedSpriteUtilities::SplitSprites

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/GroupedSprites/PaperGroupedSpriteUtilities.h, строка 20 · prototype

```
void FPaperGroupedSpriteUtilities::SplitSprites(const TArray<UObject * > & InObjectList)
```

[Разбор связанной реализации](symbols-0026.md#sym-25764)

<a id="sym-25769"></a>

## FPaperGroupedSpriteUtilities::MergeSprites

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/GroupedSprites/PaperGroupedSpriteUtilities.h, строка 22 · prototype

```
void FPaperGroupedSpriteUtilities::MergeSprites(const TArray<UObject * > & InObjectList)
```

[Разбор связанной реализации](symbols-0026.md#sym-25765)

<a id="sym-25770"></a>

## FPaperLevelEditorMenuExtensions_Impl::MergeSprites

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/LevelEditorMenuExtensions/Paper2DLevelEditorExtensions.cpp, строка 26 · function

```
void FPaperLevelEditorMenuExtensions_Impl::MergeSprites()
```

AST · строки 26–34

```
29 Объявляет — TArray<UObject*> SelectedActors;
30 Вызывает GEditor->GetSelectedActors()->GetSelectedObjects(AActor::StaticClass(), /*out*/ SelectedActors)
33 Вызывает FPaperGroupedSpriteUtilities::MergeSprites(SelectedActors)
```

<a id="sym-25771"></a>

## FPaperLevelEditorMenuExtensions_Impl::SplitSprites

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/LevelEditorMenuExtensions/Paper2DLevelEditorExtensions.cpp, строка 36 · function

```
void FPaperLevelEditorMenuExtensions_Impl::SplitSprites()
```

AST · строки 36–44

```
39 Объявляет — TArray<UObject*> SelectedActors;
40 Вызывает GEditor->GetSelectedActors()->GetSelectedObjects(AActor::StaticClass(), /*out*/ SelectedActors)
43 Вызывает FPaperGroupedSpriteUtilities::SplitSprites(SelectedActors)
```

<a id="sym-25772"></a>

## FPaperLevelEditorMenuExtensions_Impl::CreateSpriteActionsMenuEntries

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/LevelEditorMenuExtensions/Paper2DLevelEditorExtensions.cpp, строка 46 · function

```
void FPaperLevelEditorMenuExtensions_Impl::CreateSpriteActionsMenuEntries(FMenuBuilder & MenuBuilder,bool bCanMerge,bool bCanSplit)
```

AST · строки 46–77

```
48 Вызывает MenuBuilder.BeginSection("Paper2D", LOCTEXT("Paper2DLevelEditorHeading", "Paper2D"))
50 Если (bCanMerge)
52   Объявляет — FUIAction Action_MergeSprites(FExecuteAction::CreateStatic(&FPaperLevelEditorMenuExtensions_Impl::MergeSprites));
54   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MenuExtensionMergeSprites", "Merge Sprites"), LOCTEXT("MenuExtensionMergeSprites_Tooltip", "Replaces all of the selected actors that contain a sprite component with a single grouped sprite component"), FSlateIcon(), Action_MergeSprites, NAME_None, EUserInterfaceActionType::Button)
63 Если (bCanSplit)
65   Объявляет — FUIAction Action_SplitSprites(FExecuteAction::CreateStatic(&FPaperLevelEditorMenuExtensions_Impl::SplitSprites));
67   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MenuExtensionSplitSprites", "Split Sprites"), LOCTEXT("MenuExtensionSplitSprites_Tooltip", "Replaces all of the selected actors that contain a grouped sprite component with many individual sprite components, one per element"), FSlateIcon(), Action_SplitSprites, NAME_None, EUserInterfaceActionType::Button)
76 Вызывает MenuBuilder.EndSection()
```

<a id="sym-25773"></a>

## FPaperLevelEditorMenuExtensions_Impl::OnExtendLevelEditorMenu

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/LevelEditorMenuExtensions/Paper2DLevelEditorExtensions.cpp, строка 79 · function

```
TSharedRef<FExtender> FPaperLevelEditorMenuExtensions_Impl::OnExtendLevelEditorMenu(const TSharedRef<FUICommandList> CommandList,TArray<AActor * > SelectedActors)
```

AST · строки 79–119

```
81 Объявляет — TSharedRef<FExtender> Extender(new FExtender());
84 Объявляет — bool bCanMergeSprites = false;
85 Объявляет — bool bCanSplitSprites = false;
87 Перебор — for (AActor* Actor : SelectedActors)
89   Перебор — for (UActorComponent* Component : Actor->GetComponents())
91     Если (Component)
93       Если (Component->IsA(UPaperSpriteComponent::StaticClass()))
95         Записывает в bCanMergeSprites значение true
97       Иначе
97         Если (Component->IsA(UPaperGroupedSpriteComponent::StaticClass()))
99           Записывает в bCanSplitSprites значение true
106 Записывает в bCanMergeSprites значение bCanMergeSprites && (SelectedActors.Num() > 1)
108 Если (bCanMergeSprites || bCanSplitSprites)
111   Вызывает Extender->AddMenuExtension( "ActorTypeTools", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateStatic(&FPaperLevelEditorMenuExtensions_Impl::CreateSpriteActionsMenuEntries, /*bCanMerge=*/ bCanMergeSprites, /*bCanSplit=*/ bCanSplitSprites))
118 Возвращает Extender
```

<a id="sym-25774"></a>

## FPaperLevelEditorMenuExtensions::InstallHooks

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/LevelEditorMenuExtensions/Paper2DLevelEditorExtensions.cpp, строка 125 · function

```
void FPaperLevelEditorMenuExtensions::InstallHooks()
```

AST · строки 125–133

```
127 Записывает в LevelEditorMenuExtenderDelegate значение FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors::CreateStatic(&FPaperLevelEditorMenuExtensions_Impl::OnExtendLevelEditorMenu)
129 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().LoadModuleChecked<FLevelEditorModule>("LevelEditor");
130 Объявляет — auto& MenuExtenders = LevelEditorModule.GetAllLevelViewportContextMenuExtenders();
131 Вызывает MenuExtenders.Add(LevelEditorMenuExtenderDelegate)
132 Записывает в LevelEditorExtenderDelegateHandle значение MenuExtenders.Last().GetHandle()
```

<a id="sym-25775"></a>

## FPaperLevelEditorMenuExtensions::RemoveHooks

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/LevelEditorMenuExtensions/Paper2DLevelEditorExtensions.cpp, строка 135 · function

```
void FPaperLevelEditorMenuExtensions::RemoveHooks()
```

AST · строки 135–145

```
138 Если (FModuleManager::Get().IsModuleLoaded("LevelEditor"))
140   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
141   Вызывает LevelEditorModule.GetAllLevelViewportContextMenuExtenders().RemoveAll([&](const FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors& Delegate) { return Delegate.GetHandle() == LevelEditorExtenderDelegateHandle; })
```

<a id="sym-25776"></a>

## FPaperLevelEditorMenuExtensions::RemoveHooks::__anon11f5d1670102

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/LevelEditorMenuExtensions/Paper2DLevelEditorExtensions.cpp, строка 141 · function

```
FPaperLevelEditorMenuExtensions::RemoveHooks::__anon11f5d1670102(const FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors& Delegate)
```

Лямбда AST · строки 141–143

```
141 Захват лямбды — [&]
142 Возвращает Delegate.GetHandle() == LevelEditorExtenderDelegateHandle
```

<a id="sym-25777"></a>

## FPaperLevelEditorMenuExtensions::InstallHooks

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/LevelEditorMenuExtensions/Paper2DLevelEditorExtensions.h, строка 10 · prototype

```
void FPaperLevelEditorMenuExtensions::InstallHooks()
```

[Разбор связанной реализации](symbols-0026.md#sym-25774)

<a id="sym-25778"></a>

## FPaperLevelEditorMenuExtensions::RemoveHooks

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/LevelEditorMenuExtensions/Paper2DLevelEditorExtensions.h, строка 11 · prototype

```
void FPaperLevelEditorMenuExtensions::RemoveHooks()
```

[Разбор связанной реализации](symbols-0026.md#sym-25775)

<a id="sym-25779"></a>

## FMeshPaintSpriteAdapter::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.cpp, строка 12 · function

```
bool FMeshPaintSpriteAdapter::Construct(UMeshComponent * InComponent,int32 InMeshLODIndex)
```

AST · строки 12–16

```
14 Записывает в SpriteComponent значение CastChecked<UPaperSpriteComponent>(InComponent)
15 Возвращает SpriteComponent->GetSprite() != nullptr && Initialize()
```

<a id="sym-25780"></a>

## FMeshPaintSpriteAdapter::Initialize

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.cpp, строка 18 · function

```
bool FMeshPaintSpriteAdapter::Initialize()
```

AST · строки 18–39

```
20 Записывает в Sprite значение SpriteComponent->GetSprite()
21 Вызывает checkSlow(Sprite != nullptr)
22 Объявляет — const int32 NumTriangles = Sprite->BakedRenderData.Num() / 3;
23 Объявляет — const int32 NumIndices = NumTriangles * 3;
24 Объявляет — const int32 NumVertices = Sprite->BakedRenderData.Num();
26 Объявляет — const TArray<FVector4>& BakedPoints = Sprite->BakedRenderData;
27 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
29   Объявляет — const FVector4& XYUV = BakedPoints[VertexIndex];
30   Вызывает MeshVertices.Add(FVector(PaperAxisX * XYUV.X) + (PaperAxisY * XYUV.Y))
33 Цикл — for (int32 Index = 0; Index < NumIndices; ++Index)
35   Вызывает MeshIndices.Add(Index)
38 Возвращает MeshVertices.Num() > 0 && MeshIndices.Num() > 0
```

<a id="sym-25781"></a>

## FMeshPaintSpriteAdapter::LineTraceComponent

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.cpp, строка 41 · function

```
bool FMeshPaintSpriteAdapter::LineTraceComponent(struct FHitResult & OutHit,const FVector Start,const FVector End,const struct FCollisionQueryParams & Params) const
```

AST · строки 41–97

```
43 Объявляет — const FTransform& ComponentToWorld = SpriteComponent->GetComponentTransform();
46 Объявляет — const FBoxSphereBounds& Bounds = SpriteComponent->Bounds;
47 Если (FMath::PointDistToSegment(Bounds.Origin, Start, End) <= Bounds.SphereRadius)
49   Объявляет — const FVector LocalStart = ComponentToWorld.InverseTransformPosition(Start);
50   Объявляет — const FVector LocalEnd = ComponentToWorld.InverseTransformPosition(End);
52   Объявляет — FPlane LocalSpacePlane(FVector::ZeroVector, PaperAxisX, PaperAxisY);
54   Объявляет — FVector Intersection;
55   Если (FMath::SegmentPlaneIntersection(LocalStart, LocalEnd, LocalSpacePlane, /*out*/ Intersection))
57     Объявляет — const float LocalX = FVector::DotProduct(Intersection, PaperAxisX);
58     Объявляет — const float LocalY = FVector::DotProduct(Intersection, PaperAxisY);
59     Объявляет — const FVector LocalPoint(LocalX, LocalY, 0.0f);
61     Объявляет — const TArray<FVector4>& BakedPoints = Sprite->BakedRenderData;
62     Вызывает check((BakedPoints.Num() % 3) == 0)
64     Цикл — for (int32 VertexIndex = 0; VertexIndex < BakedPoints.Num(); VertexIndex += 3)
66       Объявляет — const FVector& A = BakedPoints[VertexIndex + 0];
67       Объявляет — const FVector& B = BakedPoints[VertexIndex + 1];
68       Объявляет — const FVector& C = BakedPoints[VertexIndex + 2];
69       Объявляет — const FVector Q = FMath::GetBaryCentric2D(LocalPoint, A, B, C);
71       Если ((Q.X >= 0.0f) && (Q.Y >= 0.0f) && (Q.Z >= 0.0f) && FMath::IsNearlyEqual(Q.X + Q.Y + Q.Z, 1.0f))
73         Объявляет — const FVector WorldIntersection = ComponentToWorld.TransformPosition(Intersection);
75         Объявляет — const FVector WorldNormalFront = ComponentToWorld.TransformVectorNoScale(PaperAxisZ);
76         Объявляет — const FVector WorldNormal = (LocalSpacePlane.PlaneDot(LocalStart) >= 0.0f) ? WorldNormalFront : -WorldNormalFront;
78         Записывает в OutHit.bBlockingHit значение true
79         Записывает в OutHit.Time значение (WorldIntersection - Start).Size() / (End - Start).Size()
80         Записывает в OutHit.Location значение WorldIntersection
81         Записывает в OutHit.Normal значение WorldNormal
82         Записывает в OutHit.ImpactPoint значение WorldIntersection
83         Записывает в OutHit.ImpactNormal значение WorldNormal
84         Записывает в OutHit.TraceStart значение Start
85         Записывает в OutHit.TraceEnd значение End
86         Записывает в OutHit.HitObjectHandle значение FActorInstanceHandle(SpriteComponent->GetOwner())
87         Записывает в OutHit.Component значение SpriteComponent
88         Записывает в OutHit.FaceIndex значение VertexIndex / 3
90         Возвращает true
96 Возвращает false
```

<a id="sym-25782"></a>

## FMeshPaintSpriteAdapter::SphereIntersectTriangles

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.cpp, строка 99 · function

```
TArray<uint32> FMeshPaintSpriteAdapter::SphereIntersectTriangles(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing) const
```

AST · строки 99–111

```
102 Объявляет — const uint32 NumTriangles = Sprite->BakedRenderData.Num() / 3;
103 Объявляет — TArray<uint32> OutTriangles;
104 Вызывает OutTriangles.Reserve(OutTriangles.Num() + NumTriangles)
105 Цикл — for (uint32 TriIndex = 0; TriIndex < NumTriangles; ++TriIndex)
107   Вызывает OutTriangles.Add(TriIndex)
110 Возвращает OutTriangles
```

<a id="sym-25783"></a>

## FMeshPaintSpriteAdapter::QueryPaintableTextures

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.cpp, строка 113 · function

```
void FMeshPaintSpriteAdapter::QueryPaintableTextures(int32 MaterialIndex,int32 & OutDefaultIndex,TArray<struct FPaintableTexture> & InOutTextureList)
```

AST · строки 113–142

```
116 Объявляет — int32 ForceIndex = INDEX_NONE;
117 Если (UTexture2D* SourceTexture = Sprite->GetBakedTexture())
119   Объявляет — FPaintableTexture PaintableTexture(SourceTexture, 0);
120   Записывает в ForceIndex значение InOutTextureList.AddUnique(PaintableTexture)
124 Объявляет — FAdditionalSpriteTextureArray AdditionalTextureList;
125 Вызывает Sprite->GetBakedAdditionalSourceTextures(/*out*/ AdditionalTextureList)
126 Перебор — for (UTexture* AdditionalTexture : AdditionalTextureList)
128   Если (AdditionalTexture != nullptr)
130     Объявляет — FPaintableTexture PaintableTexture(AdditionalTexture, 0);
131     Вызывает InOutTextureList.AddUnique(AdditionalTexture)
136 Вызывает DefaultQueryPaintableTextures(MaterialIndex, SpriteComponent, OutDefaultIndex, InOutTextureList)
138 Если (ForceIndex != INDEX_NONE)
140   Записывает в OutDefaultIndex значение ForceIndex
```

<a id="sym-25784"></a>

## FMeshPaintSpriteAdapter::ApplyOrRemoveTextureOverride

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.cpp, строка 144 · function

```
void FMeshPaintSpriteAdapter::ApplyOrRemoveTextureOverride(UTexture * SourceTexture,UTexture * OverrideTexture) const
```

AST · строки 144–151

```
147 Вызывает SpriteComponent->SetTransientTextureOverride(SourceTexture, OverrideTexture)
150 Вызывает DefaultApplyOrRemoveTextureOverride(SpriteComponent, SourceTexture, OverrideTexture)
```

<a id="sym-25785"></a>

## FMeshPaintSpriteAdapter::PreEdit

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.cpp, строка 153 · function

```
void FMeshPaintSpriteAdapter::PreEdit()
```

AST · строки 153–155

```
154 Пустое тело функции.
```

<a id="sym-25786"></a>

## FMeshPaintSpriteAdapter::PostEdit

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.cpp, строка 157 · function

```
void FMeshPaintSpriteAdapter::PostEdit()
```

AST · строки 157–159

```
158 Пустое тело функции.
```

<a id="sym-25787"></a>

## FMeshPaintSpriteAdapter::GetVertexColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.cpp, строка 161 · function

```
void FMeshPaintSpriteAdapter::GetVertexColor(int32 VertexIndex,FColor & OutColor,bool bInstance) const
```

Выполняет присваивание OutColor из FColor::White. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 161–165

```
164 Записывает в OutColor значение FColor::White
```

<a id="sym-25788"></a>

## FMeshPaintSpriteAdapter::SetVertexColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.cpp, строка 167 · function

```
void FMeshPaintSpriteAdapter::SetVertexColor(int32 VertexIndex,FColor Color,bool bInstance)
```

AST · строки 167–170

```
168 Пустое тело функции.
```

<a id="sym-25789"></a>

## FMeshPaintSpriteAdapter::GetTextureCoordinate

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.cpp, строка 172 · function

```
void FMeshPaintSpriteAdapter::GetTextureCoordinate(int32 VertexIndex,int32 ChannelIndex,FVector2D & OutTextureCoordinate) const
```

AST · строки 172–176

```
174 Записывает в OutTextureCoordinate.X значение Sprite->BakedRenderData[VertexIndex].Z
175 Записывает в OutTextureCoordinate.Y значение Sprite->BakedRenderData[VertexIndex].W
```

<a id="sym-25790"></a>

## FMeshPaintSpriteAdapter::GetVertexPosition

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.cpp, строка 178 · function

```
void FMeshPaintSpriteAdapter::GetVertexPosition(int32 VertexIndex,FVector & OutVertex) const
```

AST · строки 178–181

```
180 Записывает в OutVertex значение MeshVertices[VertexIndex]
```

<a id="sym-25791"></a>

## FMeshPaintSpriteAdapter::GetComponentToWorldMatrix

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.cpp, строка 183 · function

```
FMatrix FMeshPaintSpriteAdapter::GetComponentToWorldMatrix() const
```

AST · строки 183–186

```
185 Возвращает SpriteComponent->GetComponentToWorld().ToMatrixWithScale()
```

<a id="sym-25792"></a>

## FMeshPaintSpriteAdapter::GetInfluencedVertexIndices

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.cpp, строка 188 · function

```
void FMeshPaintSpriteAdapter::GetInfluencedVertexIndices(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing,TSet<int32> & InfluencedVertices) const
```

AST · строки 188–208

```
191 Объявляет — TArray<uint32> InfluencedTriangles = SphereIntersectTriangles( ComponentSpaceSquaredBrushRadius, ComponentSpaceBrushPosition, ComponentSpaceCameraPosition, bOnlyFrontFacing);
198 Объявляет — const int32 NumIndexBufferIndices = MeshIndices.Num();
199 Вызывает check(NumIndexBufferIndices % 3 == 0)
201 Вызывает InfluencedVertices.Reserve(InfluencedTriangles.Num())
202 Перебор — for (int32 InfluencedTriangle : InfluencedTriangles)
204   Вызывает InfluencedVertices.Add(MeshIndices[InfluencedTriangle * 3 + 0])
205   Вызывает InfluencedVertices.Add(MeshIndices[InfluencedTriangle * 3 + 1])
206   Вызывает InfluencedVertices.Add(MeshIndices[InfluencedTriangle * 3 + 2])
```

<a id="sym-25793"></a>

## FMeshPaintSpriteAdapter::SphereIntersectVertices

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.cpp, строка 210 · function

```
TArray<FVector> FMeshPaintSpriteAdapter::SphereIntersectVertices(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing) const
```

AST · строки 210–236

```
212 Объявляет — const TArray<uint32> IntersectedTriangles = SphereIntersectTriangles(ComponentSpaceSquaredBrushRadius, ComponentSpaceBrushPosition, ComponentSpaceCameraPosition, bOnlyFrontFacing);
215 Объявляет — TSet<int32> InfluencedVertices;
216 Вызывает InfluencedVertices.Reserve(IntersectedTriangles.Num())
217 Перебор — for (int32 IntersectedTriangle : IntersectedTriangles)
219   Вызывает InfluencedVertices.Add(MeshIndices[IntersectedTriangle * 3 + 0])
220   Вызывает InfluencedVertices.Add(MeshIndices[IntersectedTriangle * 3 + 1])
221   Вызывает InfluencedVertices.Add(MeshIndices[IntersectedTriangle * 3 + 2])
224 Объявляет — TArray<FVector> InRangeVertices;
225 Вызывает InRangeVertices.Empty(MeshVertices.Num())
226 Перебор — for (int32 VertexIndex : InfluencedVertices)
228   Объявляет — const FVector& Vertex = MeshVertices[VertexIndex];
229   Если (FVector::DistSquared(ComponentSpaceBrushPosition, Vertex) <= ComponentSpaceSquaredBrushRadius)
231     Вызывает InRangeVertices.Add(Vertex)
235 Возвращает InRangeVertices
```

<a id="sym-25794"></a>

## FMeshPaintSpriteAdapter::GetInfluencedVertexData

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.cpp, строка 238 · function

```
void FMeshPaintSpriteAdapter::GetInfluencedVertexData(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing,TArray<TPair<int32,FVector>> & OutData) const
```

AST · строки 238–262

```
241 Объявляет — TArray<uint32> InfluencedTriangles = SphereIntersectTriangles( ComponentSpaceSquaredBrushRadius, ComponentSpaceBrushPosition, ComponentSpaceCameraPosition, bOnlyFrontFacing);
248 Объявляет — const int32 NumIndexBufferIndices = MeshIndices.Num();
249 Вызывает check(NumIndexBufferIndices % 3 == 0)
251 Вызывает OutData.Reserve(InfluencedTriangles.Num() * 3)
252 Перебор — for(int32 InfluencedTriangle : InfluencedTriangles)
254   Цикл — for(int32 Index = 0; Index < 3; ++Index)
256     Вызывает OutData.AddDefaulted()
257     Объявляет — TPair<int32, FVector>& OutPair = OutData.Last();
258     Записывает в OutPair.Key значение MeshIndices[InfluencedTriangle * 3 + Index]
259     Записывает в OutPair.Value значение MeshVertices[OutPair.Key]
```

<a id="sym-25795"></a>

## FMeshPaintSpriteAdapterFactory::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.cpp, строка 267 · function

```
TSharedPtr<IMeshPaintGeometryAdapter> FMeshPaintSpriteAdapterFactory::Construct(class UMeshComponent * InComponent,int32 InMeshLODIndex) const
```

AST · строки 267–282

```
269 Если (UPaperSpriteComponent* SpriteComponent = Cast<UPaperSpriteComponent>(InComponent))
271   Если (SpriteComponent->GetSprite() != nullptr)
273     Объявляет — TSharedRef<FMeshPaintSpriteAdapter> Result = MakeShareable(new FMeshPaintSpriteAdapter());
274     Если (Result->Construct(InComponent, InMeshLODIndex))
276       Возвращает Result
281 Возвращает nullptr
```

<a id="sym-25796"></a>

## FMeshPaintSpriteAdapter::InitializeAdapterGlobals

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 20 · function

```
void FMeshPaintSpriteAdapter::InitializeAdapterGlobals()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-25797"></a>

## FMeshPaintSpriteAdapter::AddReferencedObjectsGlobals

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 21 · function

```
void FMeshPaintSpriteAdapter::AddReferencedObjectsGlobals(FReferenceCollector & Collector)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-25798"></a>

## FMeshPaintSpriteAdapter::CleanupGlobals

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 22 · function

```
void FMeshPaintSpriteAdapter::CleanupGlobals()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-25799"></a>

## FMeshPaintSpriteAdapter::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 24 · prototype

```
bool FMeshPaintSpriteAdapter::Construct(UMeshComponent * InComponent,int32 InMeshLODIndex)
```

[Разбор связанной реализации](symbols-0026.md#sym-25779)

<a id="sym-25800"></a>

## FMeshPaintSpriteAdapter::Initialize

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 25 · prototype

```
bool FMeshPaintSpriteAdapter::Initialize()
```

[Разбор связанной реализации](symbols-0026.md#sym-25780)

<a id="sym-25801"></a>

## FMeshPaintSpriteAdapter::OnAdded

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 26 · function

```
void FMeshPaintSpriteAdapter::OnAdded()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-25802"></a>

## FMeshPaintSpriteAdapter::OnRemoved

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 27 · function

```
void FMeshPaintSpriteAdapter::OnRemoved()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-25803"></a>

## FMeshPaintSpriteAdapter::IsValid

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 28 · function

```
bool FMeshPaintSpriteAdapter::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-25804"></a>

## FMeshPaintSpriteAdapter::SupportsTexturePaint

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 29 · function

```
bool FMeshPaintSpriteAdapter::SupportsTexturePaint() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-25805"></a>

## FMeshPaintSpriteAdapter::SupportsVertexPaint

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 30 · function

```
bool FMeshPaintSpriteAdapter::SupportsVertexPaint() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-25806"></a>

## FMeshPaintSpriteAdapter::LineTraceComponent

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 31 · prototype

```
bool FMeshPaintSpriteAdapter::LineTraceComponent(struct FHitResult & OutHit,const FVector Start,const FVector End,const struct FCollisionQueryParams & Params) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25781)

<a id="sym-25807"></a>

## FMeshPaintSpriteAdapter::SphereIntersectTriangles

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 32 · prototype

```
TArray<uint32> FMeshPaintSpriteAdapter::SphereIntersectTriangles(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25782)

<a id="sym-25808"></a>

## FMeshPaintSpriteAdapter::QueryPaintableTextures

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 33 · prototype

```
void FMeshPaintSpriteAdapter::QueryPaintableTextures(int32 MaterialIndex,int32 & OutDefaultIndex,TArray<struct FPaintableTexture> & InOutTextureList)
```

[Разбор связанной реализации](symbols-0026.md#sym-25783)

<a id="sym-25809"></a>

## FMeshPaintSpriteAdapter::ApplyOrRemoveTextureOverride

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 34 · prototype

```
void FMeshPaintSpriteAdapter::ApplyOrRemoveTextureOverride(UTexture * SourceTexture,UTexture * OverrideTexture) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25784)

<a id="sym-25810"></a>

## FMeshPaintSpriteAdapter::AddReferencedObjects

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 35 · function

```
void FMeshPaintSpriteAdapter::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-25811"></a>

## FMeshPaintSpriteAdapter::PreEdit

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 37 · prototype

```
void FMeshPaintSpriteAdapter::PreEdit()
```

[Разбор связанной реализации](symbols-0026.md#sym-25785)

<a id="sym-25812"></a>

## FMeshPaintSpriteAdapter::PostEdit

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 38 · prototype

```
void FMeshPaintSpriteAdapter::PostEdit()
```

[Разбор связанной реализации](symbols-0026.md#sym-25786)

<a id="sym-25813"></a>

## FMeshPaintSpriteAdapter::GetMeshVertices

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 40 · function

```
const TArray<FVector> & FMeshPaintSpriteAdapter::GetMeshVertices() const
```

Границы Ctags · строки 40–40

```
40 Возвращает MeshVertices
```

<a id="sym-25814"></a>

## FMeshPaintSpriteAdapter::GetMeshIndices

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 41 · function

```
const TArray<uint32> & FMeshPaintSpriteAdapter::GetMeshIndices() const
```

Границы Ctags · строки 41–41

```
41 Возвращает MeshIndices
```

<a id="sym-25815"></a>

## FMeshPaintSpriteAdapter::GetVertexPosition

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 42 · prototype

```
void FMeshPaintSpriteAdapter::GetVertexPosition(int32 VertexIndex,FVector & OutVertex) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25790)

<a id="sym-25816"></a>

## FMeshPaintSpriteAdapter::GetTextureCoordinate

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 43 · prototype

```
void FMeshPaintSpriteAdapter::GetTextureCoordinate(int32 VertexIndex,int32 ChannelIndex,FVector2D & OutTextureCoordinate) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25789)

<a id="sym-25817"></a>

## FMeshPaintSpriteAdapter::GetVertexColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 44 · prototype

```
void FMeshPaintSpriteAdapter::GetVertexColor(int32 VertexIndex,FColor & OutColor,bool bInstance=true) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25787)

<a id="sym-25818"></a>

## FMeshPaintSpriteAdapter::SetVertexColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 45 · prototype

```
void FMeshPaintSpriteAdapter::SetVertexColor(int32 VertexIndex,FColor Color,bool bInstance=true)
```

[Разбор связанной реализации](symbols-0026.md#sym-25788)

<a id="sym-25819"></a>

## FMeshPaintSpriteAdapter::GetComponentToWorldMatrix

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 46 · prototype

```
FMatrix FMeshPaintSpriteAdapter::GetComponentToWorldMatrix() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25791)

<a id="sym-25820"></a>

## FMeshPaintSpriteAdapter::GetInfluencedVertexIndices

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 48 · prototype

```
void FMeshPaintSpriteAdapter::GetInfluencedVertexIndices(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing,TSet<int32> & InfluencedVertices) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25792)

<a id="sym-25821"></a>

## FMeshPaintSpriteAdapter::GetInfluencedVertexData

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 49 · prototype

```
void FMeshPaintSpriteAdapter::GetInfluencedVertexData(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing,TArray<TPair<int32,FVector>> & OutData) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25794)

<a id="sym-25822"></a>

## FMeshPaintSpriteAdapter::SphereIntersectVertices

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 51 · prototype

```
TArray<FVector> FMeshPaintSpriteAdapter::SphereIntersectVertices(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25793)

<a id="sym-25823"></a>

## FMeshPaintSpriteAdapterFactory::Construct

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 68 · prototype

```
TSharedPtr<IMeshPaintGeometryAdapter> FMeshPaintSpriteAdapterFactory::Construct(UMeshComponent * InComponent,int32 InMeshLODIndex) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25795)

<a id="sym-25824"></a>

## FMeshPaintSpriteAdapterFactory::InitializeAdapterGlobals

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 69 · function

```
void FMeshPaintSpriteAdapterFactory::InitializeAdapterGlobals()
```

Передаёт управление FMeshPaintSpriteAdapter::InitializeAdapterGlobals без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–69

```
69 Вызывает FMeshPaintSpriteAdapter::InitializeAdapterGlobals()
```

<a id="sym-25825"></a>

## FMeshPaintSpriteAdapterFactory::AddReferencedObjectsGlobals

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 70 · function

```
void FMeshPaintSpriteAdapterFactory::AddReferencedObjectsGlobals(FReferenceCollector & Collector)
```

Передаёт управление FMeshPaintSpriteAdapter::AddReferencedObjectsGlobals с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 70–70

```
70 Вызывает FMeshPaintSpriteAdapter::AddReferencedObjectsGlobals(Collector)
```

<a id="sym-25826"></a>

## FMeshPaintSpriteAdapterFactory::CleanupGlobals

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/MeshPainting/MeshPaintSpriteAdapter.h, строка 71 · function

```
void FMeshPaintSpriteAdapterFactory::CleanupGlobals()
```

Передаёт управление FMeshPaintSpriteAdapter::CleanupGlobals без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 71–71

```
71 Вызывает FMeshPaintSpriteAdapter::CleanupGlobals()
```

<a id="sym-25827"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Paper2DEditorLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPaper2DEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-25828"></a>

## DEFINE_LOG_CATEGORY

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Paper2DEditorModule.cpp, строка 66 · prototype

```
DEFINE_LOG_CATEGORY(LogPaper2DEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-25829"></a>

## FPaper2DEditor::FPaper2DEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Paper2DEditorModule.cpp, строка 76 · function

```
FPaper2DEditor::FPaper2DEditor()
```

AST · строки 76–79

```
77 Инициализирует — : Paper2DAssetCategoryBit(EAssetTypeCategories::Misc)
78 Пустое тело функции.
```

<a id="sym-25830"></a>

## FPaper2DEditor::GetSpriteEditorMenuExtensibilityManager

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Paper2DEditorModule.cpp, строка 82 · function

```
TSharedPtr<FExtensibilityManager> FPaper2DEditor::GetSpriteEditorMenuExtensibilityManager()
```

AST · строки 82–82

```
82 Возвращает SpriteEditor_MenuExtensibilityManager
```

<a id="sym-25831"></a>

## FPaper2DEditor::GetSpriteEditorToolBarExtensibilityManager

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Paper2DEditorModule.cpp, строка 83 · function

```
TSharedPtr<FExtensibilityManager> FPaper2DEditor::GetSpriteEditorToolBarExtensibilityManager()
```

AST · строки 83–83

```
83 Возвращает SpriteEditor_ToolBarExtensibilityManager
```

<a id="sym-25832"></a>

## FPaper2DEditor::GetFlipbookEditorMenuExtensibilityManager

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Paper2DEditorModule.cpp, строка 85 · function

```
TSharedPtr<FExtensibilityManager> FPaper2DEditor::GetFlipbookEditorMenuExtensibilityManager()
```

AST · строки 85–85

```
85 Возвращает FlipbookEditor_MenuExtensibilityManager
```

<a id="sym-25833"></a>

## FPaper2DEditor::GetFlipbookEditorToolBarExtensibilityManager

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Paper2DEditorModule.cpp, строка 86 · function

```
TSharedPtr<FExtensibilityManager> FPaper2DEditor::GetFlipbookEditorToolBarExtensibilityManager()
```

AST · строки 86–86

```
86 Возвращает FlipbookEditor_ToolBarExtensibilityManager
```

<a id="sym-25834"></a>

## FPaper2DEditor::GetPaper2DAssetCategory

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Paper2DEditorModule.cpp, строка 87 · function

```
uint32 FPaper2DEditor::GetPaper2DAssetCategory() const
```

AST · строки 87–87

```
87 Возвращает Paper2DAssetCategoryBit
```

<a id="sym-25835"></a>

## FPaper2DEditor::StartupModule

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Paper2DEditorModule.cpp, строка 111 · function

```
void FPaper2DEditor::StartupModule()
```

AST · строки 111–114

```
113 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FPaper2DEditor::OnPostEngineInit)
```

<a id="sym-25836"></a>

## FPaper2DEditor::OnPostEngineInit

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Paper2DEditorModule.cpp, строка 116 · function

```
void FPaper2DEditor::OnPostEngineInit()
```

AST · строки 116–209

```
118 Записывает в SpriteEditor_MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
119 Записывает в SpriteEditor_ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
121 Записывает в FlipbookEditor_MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
122 Записывает в FlipbookEditor_ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
125 Вызывает FPaperStyle::Initialize()
128 Вызывает FPaperEditorCommands::Register()
131 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
133 Записывает в Paper2DAssetCategoryBit значение AssetTools.RegisterAdvancedAssetCategory(FName(TEXT("Paper2D")), LOCTEXT("Paper2DAssetCategory", "Paper2D"))
135 Вызывает RegisterAssetTypeAction(AssetTools, MakeShareable(new FSpriteAssetTypeActions(Paper2DAssetCategoryBit)))
136 Вызывает RegisterAssetTypeAction(AssetTools, MakeShareable(new FFlipbookAssetTypeActions(Paper2DAssetCategoryBit)))
137 Вызывает RegisterAssetTypeAction(AssetTools, MakeShareable(new FTileSetAssetTypeActions(Paper2DAssetCategoryBit)))
138 Вызывает RegisterAssetTypeAction(AssetTools, MakeShareable(new FTileMapAssetTypeActions(Paper2DAssetCategoryBit)))
139 Вызывает RegisterAssetTypeAction(AssetTools, MakeShareable(new FAtlasAssetTypeActions(Paper2DAssetCategoryBit)))
141 Записывает в PaperSpriteBroker значение MakeShareable(new FPaperSpriteAssetBroker)
142 Вызывает FComponentAssetBrokerage::RegisterBroker(PaperSpriteBroker, UPaperSpriteComponent::StaticClass(), true, true)
144 Записывает в PaperFlipbookBroker значение MakeShareable(new FPaperFlipbookAssetBroker)
145 Вызывает FComponentAssetBrokerage::RegisterBroker(PaperFlipbookBroker, UPaperFlipbookComponent::StaticClass(), true, true)
147 Записывает в PaperTileMapBroker значение MakeShareable(new FPaperTileMapAssetBroker)
148 Вызывает FComponentAssetBrokerage::RegisterBroker(PaperTileMapBroker, UPaperTileMapComponent::StaticClass(), true, true)
152 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
153 Вызывает PropertyModule.RegisterCustomClassLayout(UPaperTileMapComponent::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FPaperTileMapDetailsCustomization::MakeInstance))
154 Вызывает PropertyModule.RegisterCustomClassLayout(UPaperTileMap::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FPaperTileMapDetailsCustomization::MakeInstance))
155 Вызывает PropertyModule.RegisterCustomClassLayout(UPaperTileSet::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FTileSetDetailsCustomization::MakeInstance))
156 Вызывает PropertyModule.RegisterCustomClassLayout(UPaperSprite::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FSpriteDetailsCustomization::MakeInstance))
157 Вызывает PropertyModule.RegisterCustomClassLayout(UPaperSpriteComponent::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FSpriteComponentDetailsCustomization::MakeInstance))
158 Вызывает PropertyModule.RegisterCustomClassLayout(UPaperFlipbookComponent::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FFlipbookComponentDetailsCustomization::MakeInstance))
159 Вызывает PropertyModule.RegisterCustomClassLayout(UPaperGroupedSpriteComponent::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FGroupedSpriteComponentDetailsCustomization::MakeInstance))
164 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
168 Записывает в OnPropertyChangedDelegateHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &FPaper2DEditor::OnPropertyChanged)
171 Если (GEditor)
173   Записывает в OnAssetReimportDelegateHandle значение GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetReimport.AddRaw(this, &FPaper2DEditor::OnObjectReimported)
177 Вызывает UThumbnailManager::Get().RegisterCustomRenderer(UPaperSprite::StaticClass(), UPaperSpriteThumbnailRenderer::StaticClass())
178 Вызывает UThumbnailManager::Get().RegisterCustomRenderer(UPaperTileSet::StaticClass(), UPaperTileSetThumbnailRenderer::StaticClass())
179 Вызывает UThumbnailManager::Get().RegisterCustomRenderer(UPaperFlipbook::StaticClass(), UPaperFlipbookThumbnailRenderer::StaticClass())
183 Вызывает FEditorModeRegistry::Get().RegisterMode<FEdModeTileMap>( FEdModeTileMap::EM_TileMap, LOCTEXT("TileMapEditMode", "Tile Map Editor"), FSlateIcon(), false)
189 Вызывает FEditorModeRegistry::Get().RegisterMode<FSpriteGeometryEditMode>( FSpriteGeometryEditMode::EM_SpriteGeometry, LOCTEXT("SpriteGeometryEditMode", "Sprite Geometry Editor"), FSlateIcon(), false)
196 Если (!IsRunningCommandlet())
198   Вызывает FPaperContentBrowserExtensions::InstallHooks()
199   Вызывает FPaperLevelEditorMenuExtensions::InstallHooks()
202 Если (IMeshPaintModule* MeshPaintModule = FModuleManager::LoadModulePtr<IMeshPaintModule>("MeshPaint"))
204   Записывает в SpriteMeshPaintAdapterFactory значение MakeShareable(new FMeshPaintSpriteAdapterFactory())
205   Вызывает MeshPaintModule->RegisterGeometryAdapterFactory(SpriteMeshPaintAdapterFactory.ToSharedRef())
208 Вызывает RegisterSettings()
```

<a id="sym-25837"></a>

## FPaper2DEditor::ShutdownModule

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Paper2DEditorModule.cpp, строка 211 · function

```
void FPaper2DEditor::ShutdownModule()
```

AST · строки 211–278

```
213 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
215 Вызывает SpriteEditor_MenuExtensibilityManager.Reset()
216 Вызывает SpriteEditor_ToolBarExtensibilityManager.Reset()
218 Вызывает FlipbookEditor_MenuExtensibilityManager.Reset()
219 Вызывает FlipbookEditor_ToolBarExtensibilityManager.Reset()
221 Если (UObjectInitialized())
223   Вызывает UnregisterSettings()
226   Если (IMeshPaintModule* MeshPaintModule = FModuleManager::GetModulePtr<IMeshPaintModule>("MeshPaint"))
228     Вызывает MeshPaintModule->UnregisterGeometryAdapterFactory(SpriteMeshPaintAdapterFactory.ToSharedRef())
229     Вызывает SpriteMeshPaintAdapterFactory.Reset()
232   Вызывает FPaperLevelEditorMenuExtensions::RemoveHooks()
233   Вызывает FPaperContentBrowserExtensions::RemoveHooks()
235   Вызывает FComponentAssetBrokerage::UnregisterBroker(PaperTileMapBroker)
236   Вызывает FComponentAssetBrokerage::UnregisterBroker(PaperFlipbookBroker)
237   Вызывает FComponentAssetBrokerage::UnregisterBroker(PaperSpriteBroker)
240   Вызывает FEditorModeRegistry::Get().UnregisterMode(FSpriteGeometryEditMode::EM_SpriteGeometry)
241   Вызывает FEditorModeRegistry::Get().UnregisterMode(FEdModeTileMap::EM_TileMap)
244   Вызывает UThumbnailManager::Get().UnregisterCustomRenderer(UPaperSprite::StaticClass())
245   Вызывает UThumbnailManager::Get().UnregisterCustomRenderer(UPaperTileMap::StaticClass())
246   Вызывает UThumbnailManager::Get().UnregisterCustomRenderer(UPaperTileSet::StaticClass())
247   Вызывает UThumbnailManager::Get().UnregisterCustomRenderer(UPaperFlipbook::StaticClass())
250   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(OnPropertyChangedDelegateHandle)
253   Если (GEditor)
255     Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetReimport.Remove(OnAssetReimportDelegateHandle)
263 Если (FModuleManager::Get().IsModuleLoaded("AssetTools"))
265   Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
266   Цикл — for (int32 Index = 0; Index < CreatedAssetTypeActions.Num(); ++Index)
268     Вызывает AssetTools.UnregisterAssetTypeActions(CreatedAssetTypeActions[Index].ToSharedRef())
271 Вызывает CreatedAssetTypeActions.Empty()
274 Вызывает FPaperEditorCommands::Unregister()
277 Вызывает FPaperStyle::Shutdown()
```

<a id="sym-25838"></a>

## FPaper2DEditor::RegisterAssetTypeAction

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Paper2DEditorModule.cpp, строка 280 · function

```
void FPaper2DEditor::RegisterAssetTypeAction(IAssetTools & AssetTools,TSharedRef<IAssetTypeActions> Action)
```

AST · строки 280–284

```
282 Вызывает AssetTools.RegisterAssetTypeActions(Action)
283 Вызывает CreatedAssetTypeActions.Add(Action)
```

<a id="sym-25839"></a>

## FPaper2DEditor::OnPropertyChanged

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Paper2DEditorModule.cpp, строка 287 · function

```
void FPaper2DEditor::OnPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 287–297

```
289 Если (UPaperSpriteAtlas* Atlas = Cast<UPaperSpriteAtlas>(ObjectBeingModified))
291   Вызывает FPaperAtlasGenerator::HandleAssetChangedEvent(Atlas)
293 Иначе
293   Если (UPaperRuntimeSettings* Settings = Cast<UPaperRuntimeSettings>(ObjectBeingModified))
```

<a id="sym-25840"></a>

## FPaper2DEditor::OnObjectReimported

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Paper2DEditorModule.cpp, строка 299 · function

```
void FPaper2DEditor::OnObjectReimported(UObject * InObject)
```

AST · строки 299–346

```
301 Если (UTexture2D* Texture = Cast<UTexture2D>(InObject))
303   Если (GetDefault<UPaperRuntimeSettings>()->bResizeSpriteDataToMatchTextures)
306     Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
307     Вызывает AssetRegistry.WaitForCompletion()
308     Объявляет — TArray<FAssetData> AssetsData;
309     Объявляет — const bool bSearchSubClasses = true;
310     Вызывает AssetRegistry.GetAssetsByClass(UPaperSprite::StaticClass()->GetClassPathName(), AssetsData, bSearchSubClasses)
312     Объявляет — const FString TexturePath = Texture->GetPathName();
313     Объявляет — const FName SourceTextureMemberName = UPaperSprite::GetSourceTextureMemberName();
314     Перебор — for (const FAssetData& SpriteAssetData : AssetsData)
317       Если (!SpriteAssetData.HasAnyPackageFlags(PKG_Cooked))
319         Объявляет — FAssetTagValueRef AssetTagValue = SpriteAssetData.TagsAndValues.FindTag(SourceTextureMemberName);
320         Если (AssetTagValue.IsSet())
322           Объявляет — FAssetData SavedTextureAssetData = AssetRegistry.GetAssetByObjectPath(AssetTagValue.GetValue());
324           Объявляет — FSoftObjectPath TextureSourcePath;
325           Если (SavedTextureAssetData.IsRedirector())
327             Записывает в TextureSourcePath значение AssetRegistry.GetRedirectedObjectPath(SavedTextureAssetData.GetSoftObjectPath())
329           Иначе
331             Записывает в TextureSourcePath значение SavedTextureAssetData.GetSoftObjectPath()
334           Если (TextureSourcePath == TexturePath)
336             Если (UPaperSprite* PaperSprite = Cast<UPaperSprite>(SpriteAssetData.GetAsset()))
338               Вызывает PaperSprite->OnObjectReimported(Texture)
```

<a id="sym-25841"></a>

## FPaper2DEditor::RegisterSettings

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Paper2DEditorModule.cpp, строка 348 · function

```
void FPaper2DEditor::RegisterSettings()
```

AST · строки 348–382

```
350 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
352   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "Paper2D", LOCTEXT("RuntimeSettingsName", "Paper 2D"), LOCTEXT("RuntimeSettingsDescription", "Configure the Paper 2D plugin"), GetMutableDefault<UPaperRuntimeSettings>())
357   Вызывает SettingsModule->RegisterSettings("Editor", "ContentEditors", "SpriteEditor", LOCTEXT("SpriteEditorSettingsName", "Sprite Editor"), LOCTEXT("SpriteEditorSettingsDescription", "Configure the look and feel of the Sprite Editor."), GetMutableDefault<USpriteEditorSettings>())
362   Вызывает SettingsModule->RegisterSettings("Editor", "ContentEditors", "FlipbookEditor", LOCTEXT("FlipbookEditorSettingsName", "Flipbook Editor"), LOCTEXT("FlipbookEditorSettingsDescription", "Configure the look and feel of the Flipbook Editor."), GetMutableDefault<UFlipbookEditorSettings>())
367   Вызывает SettingsModule->RegisterSettings("Editor", "ContentEditors", "TileMapEditor", LOCTEXT("TileMapEditorSettingsName", "Tile Map Editor"), LOCTEXT("TileMapEditorSettingsDescription", "Configure the look and feel of the Tile Map Editor."), GetMutableDefault<UTileMapEditorSettings>())
372   Вызывает SettingsModule->RegisterSettings("Editor", "ContentEditors", "TileSetEditor", LOCTEXT("TileSetEditorSettingsName", "Tile Set Editor"), LOCTEXT("TileSetEditorSettingsDescription", "Configure the look and feel of the Tile Set Editor."), GetMutableDefault<UTileSetEditorSettings>())
377   Вызывает SettingsModule->RegisterSettings("Project", "Editor", "Paper2DImport", LOCTEXT("PaperImporterSettingsName", "Paper2D - Import"), LOCTEXT("PaperImporterSettingsDescription", "Configure how assets get imported or converted to sprites."), GetMutableDefault<UPaperImporterSettings>())
```

<a id="sym-25842"></a>

## FPaper2DEditor::UnregisterSettings

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Paper2DEditorModule.cpp, строка 384 · function

```
void FPaper2DEditor::UnregisterSettings()
```

AST · строки 384–395

```
386 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
388   Вызывает SettingsModule->UnregisterSettings("Project", "Editor", "Paper2DImport")
389   Вызывает SettingsModule->UnregisterSettings("Editor", "ContentEditors", "TileSetEditor")
390   Вызывает SettingsModule->UnregisterSettings("Editor", "ContentEditors", "TileMapEditor")
391   Вызывает SettingsModule->UnregisterSettings("Editor", "ContentEditors", "FlipbookEditor")
392   Вызывает SettingsModule->UnregisterSettings("Editor", "ContentEditors", "SpriteEditor")
393   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "Paper2D")
```

<a id="sym-25843"></a>

## IMPLEMENT_MODULE

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/Paper2DEditorModule.cpp, строка 400 · prototype

```
IMPLEMENT_MODULE(FPaper2DEditor,Paper2DEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-25844"></a>

## FPaperEditorCommands::RegisterCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorCommands.cpp, строка 10 · function

```
void FPaperEditorCommands::RegisterCommands()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-25845"></a>

## FPaperEditorCommands::FPaperEditorCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorCommands.h, строка 12 · function

```
FPaperEditorCommands::FPaperEditorCommands()
```

AST · строки 12–20

```
13 Инициализирует — : TCommands<FPaperEditorCommands>( TEXT("PaperEditor"), // Context name for fast lookup NSLOCTEXT("Contexts", "PaperEditor", "Paper2D Editor"), // Localized context name for displaying NAME_None, // Parent FPaperStyle::Get()->GetStyleSetName() // Icon Style Set )
19 Пустое тело функции.
```

<a id="sym-25846"></a>

## FPaperEditorCommands::RegisterCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorCommands.h, строка 23 · prototype

```
void FPaperEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0026.md#sym-25844)

Комментарий исходника

```
TCommand<> interface
```

<a id="sym-25847"></a>

## FSelectedItem::FSelectedItem

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/AssetEditorSelectedItem.h, строка 16 · function

```
FSelectedItem::FSelectedItem(FName InTypeName)
```

AST · строки 16–19

```
17 Инициализирует — : TypeName(InTypeName)
18 Пустое тело функции.
```

<a id="sym-25848"></a>

## FSelectedItem::IsA

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/AssetEditorSelectedItem.h, строка 24 · function

```
bool FSelectedItem::IsA(FName TestType) const
```

Результат определяет оператор == для левого операнда TestType и правого операнда TypeName.

AST · строки 24–27

```
26 Возвращает TestType == TypeName
```

<a id="sym-25849"></a>

## FSelectedItem::CastTo

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/AssetEditorSelectedItem.h, строка 30 · function

```
SelectedType * FSelectedItem::CastTo(FName TypeID)
```

AST · строки 30–33

```
32 Возвращает IsA(TypeID) ? (SelectedType*)this : (SelectedType*)nullptr
```

<a id="sym-25850"></a>

## FSelectedItem::GetTypeHash

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/AssetEditorSelectedItem.h, строка 35 · function

```
uint32 FSelectedItem::GetTypeHash() const
```

AST · строки 35–38

```
37 Возвращает 0
```

<a id="sym-25851"></a>

## FSelectedItem::Equals

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/AssetEditorSelectedItem.h, строка 40 · function

```
bool FSelectedItem::Equals(const FSelectedItem & OtherItem) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–43

```
42 Возвращает false
```

<a id="sym-25852"></a>

## FSelectedItem::ApplyDelta

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/AssetEditorSelectedItem.h, строка 45 · function

```
void FSelectedItem::ApplyDelta(const FVector2D & Delta,const FRotator & Rotation,const FVector & Scale3D,UE::Widget::EWidgetMode MoveMode)
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-25853"></a>

## FSelectedItem::GetWorldPos

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/AssetEditorSelectedItem.h, строка 49 · function

```
FVector FSelectedItem::GetWorldPos() const
```

AST · строки 49–52

```
51 Возвращает FVector::ZeroVector
```

<a id="sym-25854"></a>

## FSelectedItem::GetMouseCursor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/AssetEditorSelectedItem.h, строка 54 · function

```
EMouseCursor::Type FSelectedItem::GetMouseCursor() const
```

AST · строки 54–57

```
56 Возвращает EMouseCursor::Default
```

<a id="sym-25855"></a>

## FSelectedItem::IsBackgroundObject

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/AssetEditorSelectedItem.h, строка 60 · function

```
bool FSelectedItem::IsBackgroundObject() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–63

```
62 Возвращает false
```

<a id="sym-25856"></a>

## FSelectedItem::CanBeDeleted

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/AssetEditorSelectedItem.h, строка 66 · function

```
bool FSelectedItem::CanBeDeleted() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–69

```
68 Возвращает true
```

<a id="sym-25857"></a>

## FSelectedItem::DeleteThisItem

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/AssetEditorSelectedItem.h, строка 72 · function

```
void FSelectedItem::DeleteThisItem()
```

AST · строки 72–74

```
73 Пустое тело функции.
```

<a id="sym-25858"></a>

## FSelectedItem::~FSelectedItem

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/AssetEditorSelectedItem.h, строка 76 · prototype

```
FSelectedItem::~FSelectedItem()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-25859"></a>

## GetTypeHash

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/AssetEditorSelectedItem.h, строка 79 · function

```
uint32 GetTypeHash(const FSelectedItem & Item)
```

Возвращает результат Item.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает Item.GetTypeHash()
```

<a id="sym-25860"></a>

## operator ==

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/AssetEditorSelectedItem.h, строка 84 · function

```
bool operator ==(const FSelectedItem & V1,const FSelectedItem & V2)
```

Возвращает результат V1.Equals с аргументами V2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает V1.Equals(V2)
```

<a id="sym-25861"></a>

## HSpriteSelectableObjectHitProxy::DECLARE_HIT_PROXY

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/AssetEditorSelectedItem.h, строка 95 · prototype

```
HSpriteSelectableObjectHitProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-25862"></a>

## HSpriteSelectableObjectHitProxy::HSpriteSelectableObjectHitProxy

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/AssetEditorSelectedItem.h, строка 99 · function

```
HSpriteSelectableObjectHitProxy::HSpriteSelectableObjectHitProxy(TSharedPtr<FSelectedItem> InData)
```

AST · строки 99–103

```
100 Инициализирует — : HHitProxy(InData->IsBackgroundObject() ? HPP_World : HPP_UI) , Data(InData)
102 Пустое тело функции.
```

<a id="sym-25863"></a>

## HSpriteSelectableObjectHitProxy::AlwaysAllowsTranslucentPrimitives

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/AssetEditorSelectedItem.h, строка 106 · function

```
bool HSpriteSelectableObjectHitProxy::AlwaysAllowsTranslucentPrimitives() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–106

```
106 Возвращает true
```

<a id="sym-25864"></a>

## HSpriteSelectableObjectHitProxy::GetMouseCursor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/AssetEditorSelectedItem.h, строка 107 · function

```
EMouseCursor::Type HSpriteSelectableObjectHitProxy::GetMouseCursor()
```

Возвращает результат Data->GetMouseCursor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает Data->GetMouseCursor()
```

<a id="sym-25865"></a>

## IMPLEMENT_HIT_PROXY

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SocketEditing.cpp, строка 17 · prototype

```
IMPLEMENT_HIT_PROXY(HSpriteSelectableObjectHitProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-25866"></a>

## FSpriteSelectedSocket::FSpriteSelectedSocket

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SocketEditing.cpp, строка 24 · function

```
FSpriteSelectedSocket::FSpriteSelectedSocket()
```

AST · строки 24–27

```
25 Инициализирует — : FSelectedItem(SocketTypeID)
26 Пустое тело функции.
```

<a id="sym-25867"></a>

## FSpriteSelectedSocket::Equals

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SocketEditing.cpp, строка 29 · function

```
bool FSpriteSelectedSocket::Equals(const FSelectedItem & OtherItem) const
```

AST · строки 29–42

```
31 Если (OtherItem.IsA(FSpriteSelectedSocket::SocketTypeID))
33   Объявляет — const FSpriteSelectedSocket& S1 = *this;
34   Объявляет — const FSpriteSelectedSocket& S2 = *(FSpriteSelectedSocket*)(&OtherItem);
36   Возвращает (S1.SocketName == S2.SocketName) && (S1.PreviewComponentPtr == S2.PreviewComponentPtr)
38 Иначе
40   Возвращает false
```

<a id="sym-25868"></a>

## FSpriteSelectedSocket::ApplyDelta

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SocketEditing.cpp, строка 44 · function

```
void FSpriteSelectedSocket::ApplyDelta(const FVector2D & Delta,const FRotator & Rotation,const FVector & Scale3D,UE::Widget::EWidgetMode MoveMode)
```

AST · строки 44–92

```
46 Если (UPrimitiveComponent* PreviewComponent = PreviewComponentPtr.Get())
48   Объявляет — UObject* AssociatedAsset = const_cast<UObject*>(PreviewComponent->AdditionalStatObject());
49   Если (UPaperSprite* Sprite = Cast<UPaperSprite>(AssociatedAsset))
51     Если (FPaperSpriteSocket* Socket = Sprite->FindSocket(SocketName))
53       Объявляет — const bool bDoRotation = (MoveMode == UE::Widget::WM_Rotate) || (MoveMode == UE::Widget::WM_TranslateRotateZ);
54       Объявляет — const bool bDoTranslation = (MoveMode == UE::Widget::WM_Translate) || (MoveMode == UE::Widget::WM_TranslateRotateZ);
55       Объявляет — const bool bDoScale = MoveMode == UE::Widget::WM_Scale;
57       Если (bDoTranslation)
60         Объявляет — const FVector Delta3D_UU = (PaperAxisX * Delta.X) + (PaperAxisY * -Delta.Y);
61         Объявляет — const FVector Delta3D = Delta3D_UU * Sprite->GetPixelsPerUnrealUnit();
62         Вызывает Socket->LocalTransform.SetLocation(Socket->LocalTransform.GetLocation() + Delta3D)
65       Если (bDoRotation)
67         Объявляет — const FRotator CurrentRot = Socket->LocalTransform.GetRotation().Rotator();
68         Объявляет — FRotator SocketWinding;
69         Объявляет — FRotator SocketRotRemainder;
70         Вызывает CurrentRot.GetWindingAndRemainder(SocketWinding, SocketRotRemainder)
72         Объявляет — const FQuat ActorQ = SocketRotRemainder.Quaternion();
73         Объявляет — const FQuat DeltaQ = Rotation.Quaternion();
74         Объявляет — const FQuat ResultQ = DeltaQ * ActorQ;
75         Объявляет — const FRotator NewSocketRotRem = FRotator( ResultQ );
76         Объявляет — FRotator DeltaRot = NewSocketRotRem - SocketRotRemainder;
77         Вызывает DeltaRot.Normalize()
79         Объявляет — const FRotator NewRotation(CurrentRot + DeltaRot);
80         Вызывает Socket->LocalTransform.SetRotation(NewRotation.Quaternion())
83       Если (bDoScale)
85         Объявляет — const FVector4 LocalSpaceScaleOffset = Socket->LocalTransform.TransformVector(Scale3D);
87         Вызывает Socket->LocalTransform.SetScale3D(Socket->LocalTransform.GetScale3D() + LocalSpaceScaleOffset)
```

<a id="sym-25869"></a>

## FSpriteSelectedSocket::GetWorldPos

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SocketEditing.cpp, строка 94 · function

```
FVector FSpriteSelectedSocket::GetWorldPos() const
```

AST · строки 94–102

```
96 Если (UPrimitiveComponent* PreviewComponent = PreviewComponentPtr.Get())
98   Возвращает PreviewComponent->GetSocketLocation(SocketName)
101 Возвращает FVector::ZeroVector
```

<a id="sym-25870"></a>

## FSpriteSelectedSocket::DeleteThisItem

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SocketEditing.cpp, строка 104 · function

```
void FSpriteSelectedSocket::DeleteThisItem()
```

AST · строки 104–119

```
106 Если (UPrimitiveComponent* PreviewComponent = PreviewComponentPtr.Get())
108   Если (PreviewComponent->DoesSocketExist(SocketName))
110     Если (UPaperSpriteComponent* SpriteComponent = Cast<UPaperSpriteComponent>(PreviewComponent))
112       Если (UPaperSprite* SpriteAsset = SpriteComponent->GetSprite())
114         Вызывает SpriteAsset->RemoveSocket(SocketName)
```

<a id="sym-25871"></a>

## FSocketEditingHelper::DrawSockets

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SocketEditing.cpp, строка 124 · function

```
void FSocketEditingHelper::DrawSockets(FSpriteGeometryEditMode * GeometryEditMode,UPrimitiveComponent * PreviewComponent,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 124–159

```
126 Если (PreviewComponent != nullptr)
128   Объявляет — const bool bIsHitTesting = PDI->IsHitTesting();
130   Объявляет — const float DiamondSize = 5.0f;
131   Объявляет — const FColor UnselectedDiamondColor(255, 128, 128);
132   Объявляет — const FColor SelectedDiamondColor(FColor::White);
134   Объявляет — TArray<FComponentSocketDescription> SocketList;
135   Вызывает PreviewComponent->QuerySupportedSockets(/*out*/ SocketList)
137   Перебор — for (const FComponentSocketDescription& Socket : SocketList)
139     Если (bIsHitTesting)
141       Объявляет — TSharedPtr<FSpriteSelectedSocket> Data = MakeShareable(new FSpriteSelectedSocket);
142       Записывает в Data->PreviewComponentPtr значение PreviewComponent
143       Записывает в Data->SocketName значение Socket.Name
144       Вызывает PDI->SetHitProxy(new HSpriteSelectableObjectHitProxy(Data))
147     Объявляет — const bool bIsSelected = (GeometryEditMode != nullptr) && GeometryEditMode->IsSocketSelected(Socket.Name);
148     Объявляет — const FColor& DiamondColor = bIsSelected ? SelectedDiamondColor : UnselectedDiamondColor;
150     Объявляет — const FMatrix SocketTM = PreviewComponent->GetSocketTransform(Socket.Name, RTS_World).ToMatrixWithScale();
151     Вызывает DrawWireDiamond(PDI, SocketTM, DiamondSize, DiamondColor, SDPG_Foreground)
153     Если (bIsHitTesting)
155       Вызывает PDI->SetHitProxy(nullptr)
```

<a id="sym-25872"></a>

## FSocketEditingHelper::DrawSocketNames

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SocketEditing.cpp, строка 161 · function

```
void FSocketEditingHelper::DrawSocketNames(FSpriteGeometryEditMode * GeometryEditMode,UPrimitiveComponent * PreviewComponent,FViewport & Viewport,FSceneView & View,FCanvas & Canvas)
```

AST · строки 161–208

```
163 Если (PreviewComponent != nullptr)
165   Объявляет — const int32 HalfX = Viewport.GetSizeXY().X / 2;
166   Объявляет — const int32 HalfY = Viewport.GetSizeXY().Y / 2;
168   Объявляет — const FColor UnselectedSocketNameColor(255, 196, 196);
169   Объявляет — const FColor SelectedSocketNameColor(FColor::White);
171   Объявляет — TArray<FComponentSocketDescription> SocketList;
172   Вызывает PreviewComponent->QuerySupportedSockets(/*out*/ SocketList)
174   Перебор — for (const FComponentSocketDescription& Socket : SocketList)
176     Объявляет — const FVector SocketWorldPos = PreviewComponent->GetSocketLocation(Socket.Name);
178     Объявляет — const FPlane Proj = View.Project(SocketWorldPos);
179     Если (Proj.W > 0.f)
181       Объявляет — const int32 XPos = HalfX + (HalfX * Proj.X);
182       Объявляет — const int32 YPos = HalfY + (HalfY * (-Proj.Y));
184       Объявляет — const bool bIsSelected = (GeometryEditMode != nullptr) && GeometryEditMode->IsSocketSelected(Socket.Name);
185       Объявляет — const FColor& SocketColor = bIsSelected ? SelectedSocketNameColor : UnselectedSocketNameColor;
187       Объявляет — FCanvasTextItem Msg(FVector2D(XPos, YPos), FText::FromString(Socket.Name.ToString()), GEngine->GetMediumFont(), SocketColor);
188       Вызывает Msg.EnableShadow(FLinearColor::Black)
189       Вызывает Canvas.DrawItem(Msg)
```

<a id="sym-25873"></a>

## FSpriteSelectedSocket::FSpriteSelectedSocket

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SocketEditing.h, строка 26 · prototype

```
FSpriteSelectedSocket::FSpriteSelectedSocket()
```

[Разбор связанной реализации](symbols-0026.md#sym-25866)

<a id="sym-25874"></a>

## FSpriteSelectedSocket::Equals

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SocketEditing.h, строка 29 · prototype

```
bool FSpriteSelectedSocket::Equals(const FSelectedItem & OtherItem) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25867)

Комментарий исходника

```
FSelectedItem interface
```

<a id="sym-25875"></a>

## FSpriteSelectedSocket::ApplyDelta

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SocketEditing.h, строка 30 · prototype

```
void FSpriteSelectedSocket::ApplyDelta(const FVector2D & Delta,const FRotator & Rotation,const FVector & Scale3D,UE::Widget::EWidgetMode MoveMode)
```

[Разбор связанной реализации](symbols-0026.md#sym-25868)

<a id="sym-25876"></a>

## FSpriteSelectedSocket::GetWorldPos

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SocketEditing.h, строка 31 · prototype

```
FVector FSpriteSelectedSocket::GetWorldPos() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25869)

<a id="sym-25877"></a>

## FSpriteSelectedSocket::DeleteThisItem

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SocketEditing.h, строка 32 · prototype

```
void FSpriteSelectedSocket::DeleteThisItem()
```

[Разбор связанной реализации](symbols-0026.md#sym-25870)

<a id="sym-25878"></a>

## FSocketEditingHelper::DrawSockets

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SocketEditing.h, строка 42 · prototype

```
void FSocketEditingHelper::DrawSockets(class FSpriteGeometryEditMode * GeometryEditMode,UPrimitiveComponent * PreviewComponent,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0026.md#sym-25871)

<a id="sym-25879"></a>

## FSocketEditingHelper::DrawSocketNames

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SocketEditing.h, строка 43 · prototype

```
void FSocketEditingHelper::DrawSocketNames(class FSpriteGeometryEditMode * GeometryEditMode,UPrimitiveComponent * PreviewComponent,FViewport & Viewport,FSceneView & View,FCanvas & Canvas)
```

[Разбор связанной реализации](symbols-0026.md#sym-25872)

<a id="sym-25880"></a>

## FSpriteGeometryEditCommands::RegisterCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditCommands.cpp, строка 10 · function

```
void FSpriteGeometryEditCommands::RegisterCommands()
```

AST · строки 10–22

```
13 Вызывает UI_COMMAND(SetShowNormals, "Normals", "Toggles display of vertex normals in the Preview Pane.", EUserInterfaceActionType::ToggleButton, FInputChord())
16 Вызывает UI_COMMAND(DeleteSelection, "Delete", "Delete the selection.", EUserInterfaceActionType::Button, FInputChord(EKeys::Platform_Delete, EModifierKey::None))
17 Вызывает UI_COMMAND(SplitEdge, "Split", "Split edge.", EUserInterfaceActionType::Button, FInputChord(EKeys::Insert, EModifierKey::None))
18 Вызывает UI_COMMAND(AddBoxShape, "Add Box", "Adds a new box shape.", EUserInterfaceActionType::Button, FInputChord())
19 Вызывает UI_COMMAND(ToggleAddPolygonMode, "Add Polygon", "Adds a new polygon shape.", EUserInterfaceActionType::ToggleButton, FInputChord())
20 Вызывает UI_COMMAND(AddCircleShape, "Add Circle", "Adds a new circle shape.", EUserInterfaceActionType::Button, FInputChord())
21 Вызывает UI_COMMAND(SnapAllVertices, "Snap to pixel grid", "Snaps all vertices to the pixel grid.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-25881"></a>

## FSpriteGeometryEditCommands::FSpriteGeometryEditCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditCommands.h, строка 12 · function

```
FSpriteGeometryEditCommands::FSpriteGeometryEditCommands()
```

AST · строки 12–20

```
13 Инициализирует — : TCommands<FSpriteGeometryEditCommands>( TEXT("SpriteGeometryEditor"), // Context name for fast lookup NSLOCTEXT("Contexts", "SpriteGeometryEditor", "Sprite Geometry Editor"), // Localized context name for displaying NAME_None, // Parent FPaperStyle::Get()->GetStyleSetName() // Icon Style Set )
19 Пустое тело функции.
```

<a id="sym-25882"></a>

## FSpriteGeometryEditCommands::RegisterCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditCommands.h, строка 23 · prototype

```
void FSpriteGeometryEditCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0026.md#sym-25880)

Комментарий исходника

```
TCommand<> interface
```

<a id="sym-25883"></a>

## FSpriteGeometryEditMode::FSpriteGeometryEditMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.cpp, строка 24 · function

```
FSpriteGeometryEditMode::FSpriteGeometryEditMode()
```

AST · строки 24–37

```
25 Инициализирует — : BoundsForNewShapes(ForceInitToZero) , GeometryVertexColor(FLinearColor::White) , NegativeGeometryVertexColor(FLinearColor::White) , SpriteGeometryHelper(nullptr) , bIsMarqueeTracking(false) , MarqueeStartPos(ForceInitToZero) , MarqueeEndPos(ForceInitToZero)
33 Записывает в BoundsForNewShapes.Max значение FVector2D(20.0f, 20.0f)
35 Записывает в bDrawPivot значение false
36 Записывает в bDrawGrid значение false
```

<a id="sym-25884"></a>

## FSpriteGeometryEditMode::Initialize

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.cpp, строка 39 · function

```
void FSpriteGeometryEditMode::Initialize()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-25885"></a>

## FSpriteGeometryEditMode::DrawHUD

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.cpp, строка 43 · function

```
void FSpriteGeometryEditMode::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

AST · строки 43–54

```
45 Вызывает FEdMode::DrawHUD(ViewportClient, Viewport, View, Canvas)
47 Объявляет — int32 YPos = 42;
48 Вызывает SpriteGeometryHelper.DrawGeometry_CanvasPass(*Viewport, *View, *Canvas, /*inout*/ YPos, GeometryVertexColor, NegativeGeometryVertexColor)
50 Если (bIsMarqueeTracking)
52   Вызывает DrawMarquee(*Viewport, *View, *Canvas, MarqueeDrawColor)
```

<a id="sym-25886"></a>

## FSpriteGeometryEditMode::Render

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.cpp, строка 56 · function

```
void FSpriteGeometryEditMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 56–61

```
58 Вызывает FEdMode::Render(View, Viewport, PDI)
60 Вызывает SpriteGeometryHelper.DrawGeometry(*View, *PDI, GeometryVertexColor, NegativeGeometryVertexColor)
```

<a id="sym-25887"></a>

## FSpriteGeometryEditMode::HandleClick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.cpp, строка 63 · function

```
bool FSpriteGeometryEditMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

AST · строки 63–186

```
65 Объявляет — FViewport* Viewport = InViewportClient->Viewport;
67 Объявляет — const bool bIsCtrlKeyDown = Viewport->KeyState(EKeys::LeftControl) || Viewport->KeyState(EKeys::RightControl);
68 Объявляет — const bool bIsShiftKeyDown = Viewport->KeyState(EKeys::LeftShift) || Viewport->KeyState(EKeys::RightShift);
69 Объявляет — const bool bIsAltKeyDown = Viewport->KeyState(EKeys::LeftAlt) || Viewport->KeyState(EKeys::RightAlt);
70 Объявляет — bool bHandled = false;
72 Объявляет — const bool bAllowSelectVertex = !(IsEditingGeometry() && SpriteGeometryHelper.IsAddingPolygon()) && !bIsShiftKeyDown;
74 Объявляет — const bool bClearSelectionModifier = bIsCtrlKeyDown;
75 Объявляет — const bool bDeleteClickedVertex = bIsAltKeyDown;
76 Объявляет — const bool bInsertVertexModifier = bIsShiftKeyDown;
77 Объявляет — HSpriteSelectableObjectHitProxy* SelectedItemProxy = HitProxyCast<HSpriteSelectableObjectHitProxy>(HitProxy);
79 Если (bAllowSelectVertex && (SelectedItemProxy != nullptr))
81   Если (!bClearSelectionModifier)
83     Вызывает SpriteGeometryHelper.ClearSelectionSet()
86   Если (bDeleteClickedVertex)
89     Если (const FSpriteSelectedVertex* SelectedVertex = SelectedItemProxy->Data->CastTo<const FSpriteSelectedVertex>(FSelectionTypes::Vertex))
91       Вызывает SpriteGeometryHelper.ClearSelectionSet()
92       Вызывает SpriteGeometryHelper.AddPolygonVertexToSelection(SelectedVertex->ShapeIndex, SelectedVertex->VertexIndex)
93       Вызывает SpriteGeometryHelper.DeleteSelectedItems()
95     Иначе
95       Если (const FSpriteSelectedShape* SelectedShape = SelectedItemProxy->Data->CastTo<const FSpriteSelectedShape>(FSelectionTypes::GeometryShape))
97         Вызывает SpriteGeometryHelper.ClearSelectionSet()
98         Вызывает SpriteGeometryHelper.AddShapeToSelection(SelectedShape->ShapeIndex)
99         Вызывает SpriteGeometryHelper.DeleteSelectedItems()
102   Иначе
102     Если (Click.GetEvent() == EInputEvent::IE_DoubleClick)
105       Если (const FSpriteSelectedVertex* SelectedVertex = SelectedItemProxy->Data->CastTo<const FSpriteSelectedVertex>(FSelectionTypes::Vertex))
107         Вызывает SpriteGeometryHelper.ClearSelectionSet()
108         Вызывает SpriteGeometryHelper.AddShapeToSelection(SelectedVertex->ShapeIndex)
111     Иначе
114       Если (const FSpriteSelectedEdge* SelectedEdge = SelectedItemProxy->Data->CastTo<const FSpriteSelectedEdge>(FSelectionTypes::Edge))
117         Вызывает SpriteGeometryHelper.AddPolygonEdgeToSelection(SelectedEdge->ShapeIndex, SelectedEdge->VertexIndex)
119       Иначе
119         Если (const FSpriteSelectedVertex* SelectedVertex = SelectedItemProxy->Data->CastTo<const FSpriteSelectedVertex>(FSelectionTypes::Vertex))
121           Вызывает SpriteGeometryHelper.AddPolygonVertexToSelection(SelectedVertex->ShapeIndex, SelectedVertex->VertexIndex)
123         Иначе
123           Если (const FSpriteSelectedShape* SelectedShape = SelectedItemProxy->Data->CastTo<const FSpriteSelectedShape>(FSelectionTypes::GeometryShape))
125             Вызывает SpriteGeometryHelper.AddShapeToSelection(SelectedShape->ShapeIndex)
127           Иначе
129             Вызывает SpriteGeometryHelper.SelectItem(SelectedItemProxy->Data)
133   Записывает в bHandled значение true
147 Иначе
149   Если (IsEditingGeometry() && !SpriteGeometryHelper.IsAddingPolygon())
151     Объявляет — FSpriteGeometryCollection* Geometry = SpriteGeometryHelper.GetGeometryBeingEdited();
153     Если (bInsertVertexModifier)
155       Объявляет — const FPlane SpritePlane(PaperAxisX, FVector::ZeroVector, PaperAxisY);
156       Объявляет — const FVector WorldPoint = FMath::LinePlaneIntersection(Click.GetOrigin(), Click.GetOrigin() + Click.GetDirection(), SpritePlane);
157       Объявляет — const FVector2D SpriteSpaceClickPoint = SpriteGeometryHelper.GetEditorContext()->WorldSpaceToTextureSpace(WorldPoint);
160       Объявляет — bool bFoundShapeToAddTo = false;
161       Перебор — for (TSharedPtr<FSelectedItem> SelectedItemPtr : SpriteGeometryHelper.GetSelectionSet())
163         Если (const FSpriteSelectedVertex* SelectedVertex = SelectedItemPtr->CastTo<const FSpriteSelectedVertex>(FSelectionTypes::Vertex))
165           Вызывает SpriteGeometryHelper.AddPointToGeometry(SpriteSpaceClickPoint, SelectedVertex->ShapeIndex)
166           Записывает в bFoundShapeToAddTo значение true
167           Выходит из ближайшего цикла или switch — break;
171       Если (!bFoundShapeToAddTo)
173         Вызывает SpriteGeometryHelper.AddPointToGeometry(SpriteSpaceClickPoint)
175       Записывает в bHandled значение true
178   Иначе
178     Если (!IsEditingGeometry())
181       Вызывает SpriteGeometryHelper.ClearSelectionSet()
185 Возвращает bHandled ? true : FEdMode::HandleClick(InViewportClient, HitProxy, Click)
```

<a id="sym-25888"></a>

## FSpriteGeometryEditMode::InputKey

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.cpp, строка 188 · function

```
bool FSpriteGeometryEditMode::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

AST · строки 188–240

```
190 Объявляет — bool bHandled = false;
191 Объявляет — FInputEventState InputState(Viewport, Key, Event);
194 Если (IsEditingGeometry())
196   Если (SpriteGeometryHelper.IsAddingPolygon())
198     Если (Key == EKeys::LeftMouseButton)
200       Объявляет — const int32 HitX = Viewport->GetMouseX();
201       Объявляет — const int32 HitY = Viewport->GetMouseY();
204       Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues(Viewport, ViewportClient->GetScene(), ViewportClient->EngineShowFlags));
205       Объявляет — FSceneView* View = ViewportClient->CalcSceneView(&ViewFamily);
206       Объявляет — const FVector WorldPoint = View->PixelToWorld(HitX, HitY, 0);
207       Объявляет — const FVector2D TexturePoint = SpriteGeometryHelper.GetEditorContext()->WorldSpaceToTextureSpace(WorldPoint);
210       Объявляет — const bool bMakeSubtractiveIfAllowed = Viewport->KeyState(EKeys::LeftControl) || Viewport->KeyState(EKeys::RightControl);
211       Вызывает SpriteGeometryHelper.HandleAddPolygonClick(TexturePoint, bMakeSubtractiveIfAllowed, *View, Event)
213     Иначе
213       Если ((Key == EKeys::BackSpace) && (Event == IE_Pressed))
215         Вызывает SpriteGeometryHelper.DeleteLastVertexFromAddPolygonMode()
217       Иначе
217         Если (Key == EKeys::Enter)
219           Вызывает SpriteGeometryHelper.ResetAddPolygonMode()
221         Иначе
221           Если (Key == EKeys::Escape)
223             Вызывает SpriteGeometryHelper.AbandonAddPolygonMode()
226   Иначе
228     Если (ProcessMarquee(Viewport, Key, Event, true))
230       Объявляет — const bool bAddingToSelection = InputState.IsShiftButtonPressed();
231       Вызывает SelectVerticesInMarquee(ViewportClient, Viewport, bAddingToSelection)
239 Возвращает bHandled ? true : FEdMode::InputKey(ViewportClient, Viewport, Key, Event)
```

<a id="sym-25889"></a>

## FSpriteGeometryEditMode::Tick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.cpp, строка 242 · function

```
void FSpriteGeometryEditMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 242–252

```
244 Если (bIsMarqueeTracking)
246   Объявляет — const int32 HitX = ViewportClient->Viewport->GetMouseX();
247   Объявляет — const int32 HitY = ViewportClient->Viewport->GetMouseY();
248   Записывает в MarqueeEndPos значение FVector2D(HitX, HitY)
251 Вызывает FEdMode::Tick(ViewportClient, DeltaTime)
```

<a id="sym-25890"></a>

## FSpriteGeometryEditMode::ShouldDrawWidget

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.cpp, строка 254 · function

```
bool FSpriteGeometryEditMode::ShouldDrawWidget() const
```

Возвращает результат SpriteGeometryHelper.HasAnySelectedItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает SpriteGeometryHelper.HasAnySelectedItems()
```

<a id="sym-25891"></a>

## FSpriteGeometryEditMode::GetWidgetLocation

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.cpp, строка 259 · function

```
FVector FSpriteGeometryEditMode::GetWidgetLocation() const
```

AST · строки 259–274

```
261 Объявляет — FVector SummedPos(ForceInitToZero);
263 Если (SpriteGeometryHelper.HasAnySelectedItems())
266   Перебор — for (TSharedPtr<FSelectedItem> SelectedItem : SpriteGeometryHelper.GetSelectionSet())
268     Обновляет SummedPos операцией += с SelectedItem->GetWorldPos()
270   Возвращает (SummedPos / SpriteGeometryHelper.GetSelectionSet().Num())
273 Возвращает SummedPos
```

<a id="sym-25892"></a>

## FSpriteGeometryEditMode::InputDelta

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.cpp, строка 276 · function

```
bool FSpriteGeometryEditMode::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

AST · строки 276–305

```
278 Объявляет — bool bHandled = false;
280 Объявляет — const bool bManipulating = GetModeManager()->IsTracking();
281 Объявляет — EAxisList::Type CurrentAxis = GetCurrentWidgetAxis();
283 Если (bManipulating && (CurrentAxis != EAxisList::None))
285   Записывает в bHandled значение true
287   Объявляет — const UE::Widget::EWidgetMode MoveMode = GetModeManager()->GetWidgetMode();
290   Объявляет — const FVector2D Drag2D(FVector::DotProduct(InDrag, PaperAxisX), -FVector::DotProduct(InDrag, PaperAxisY));
293   Перебор — for (TSharedPtr<FSelectedItem> SelectedItem : SpriteGeometryHelper.GetSelectionSet())
295     Вызывает SelectedItem->ApplyDelta(Drag2D, InRot, InScale, MoveMode)
298   Если (SpriteGeometryHelper.HasAnySelectedItems())
300     Вызывает SpriteGeometryHelper.GetEditorContext()->MarkTransactionAsDirty()
304 Возвращает bHandled ? true : FEdMode::InputDelta(InViewportClient, InViewport, InDrag, InRot, InScale)
```

<a id="sym-25893"></a>

## FSpriteGeometryEditMode::SetEditorContext

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.cpp, строка 307 · function

```
void FSpriteGeometryEditMode::SetEditorContext(class ISpriteSelectionContext * InNewEditorContext)
```

Передаёт управление SpriteGeometryHelper.SetEditorContext с аргументами InNewEditorContext. Сам вызов записан как отдельная инструкция.

AST · строки 307–310

```
309 Вызывает SpriteGeometryHelper.SetEditorContext(InNewEditorContext)
```

<a id="sym-25894"></a>

## FSpriteGeometryEditMode::SetNewGeometryPreferredBounds

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.cpp, строка 312 · function

```
void FSpriteGeometryEditMode::SetNewGeometryPreferredBounds(FBox2D & NewDesiredBounds)
```

Выполняет присваивание BoundsForNewShapes из NewDesiredBounds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 312–315

```
314 Записывает в BoundsForNewShapes значение NewDesiredBounds
```

<a id="sym-25895"></a>

## FSpriteGeometryEditMode::SetGeometryColors

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.cpp, строка 317 · function

```
void FSpriteGeometryEditMode::SetGeometryColors(const FLinearColor & NewVertexColor,const FLinearColor & NewNegativeVertexColor)
```

AST · строки 317–321

```
319 Записывает в GeometryVertexColor значение NewVertexColor
320 Записывает в NegativeGeometryVertexColor значение NewNegativeVertexColor
```

<a id="sym-25896"></a>

## FSpriteGeometryEditMode::SetGeometryBeingEdited

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.cpp, строка 323 · function

```
void FSpriteGeometryEditMode::SetGeometryBeingEdited(FSpriteGeometryCollection * NewGeometryBeingEdited,bool bInAllowCircles,bool bInAllowSubtractivePolygons)
```

AST · строки 323–330

```
325 Если (SpriteGeometryHelper.GetGeometryBeingEdited() != NewGeometryBeingEdited)
327   Вызывает SpriteGeometryHelper.SetGeometryBeingEdited(NewGeometryBeingEdited, bInAllowCircles, bInAllowSubtractivePolygons)
329 Записывает в bIsMarqueeTracking значение false
```

<a id="sym-25897"></a>

## FSpriteGeometryEditMode::BindCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.cpp, строка 332 · function

```
void FSpriteGeometryEditMode::BindCommands(TSharedPtr<FUICommandList> CommandList)
```

AST · строки 332–372

```
334 Объявляет — const FSpriteGeometryEditCommands& Commands = FSpriteGeometryEditCommands::Get();
337 Вызывает CommandList->MapAction( Commands.SetShowNormals, FExecuteAction::CreateRaw(&SpriteGeometryHelper, &FSpriteGeometryEditingHelper::ToggleShowNormals), FCanExecuteAction(), FIsActionChecked::CreateRaw(&SpriteGeometryHelper, &FSpriteGeometryEditingHelper::IsShowNormalsEnabled))
344 Вызывает CommandList->MapAction( Commands.DeleteSelection, FExecuteAction::CreateRaw(&SpriteGeometryHelper, &FSpriteGeometryEditingHelper::DeleteSelectedItems), FCanExecuteAction::CreateRaw(&SpriteGeometryHelper, &FSpriteGeometryEditingHelper::CanDeleteSelection))
348 Вызывает CommandList->MapAction( Commands.AddBoxShape, FExecuteAction::CreateSP(this, &FSpriteGeometryEditMode::AddBoxShape), FCanExecuteAction::CreateRaw(&SpriteGeometryHelper, &FSpriteGeometryEditingHelper::CanAddBoxShape), FIsActionChecked(), FIsActionButtonVisible::CreateRaw(&SpriteGeometryHelper, &FSpriteGeometryEditingHelper::CanAddBoxShape))
354 Вызывает CommandList->MapAction( Commands.ToggleAddPolygonMode, FExecuteAction::CreateRaw(&SpriteGeometryHelper, &FSpriteGeometryEditingHelper::ToggleAddPolygonMode), FCanExecuteAction::CreateRaw(&SpriteGeometryHelper, &FSpriteGeometryEditingHelper::CanAddPolygon), FIsActionChecked::CreateRaw(&SpriteGeometryHelper, &FSpriteGeometryEditingHelper::IsAddingPolygon), FIsActionButtonVisible::CreateRaw(&SpriteGeometryHelper, &FSpriteGeometryEditingHelper::CanAddPolygon))
360 Вызывает CommandList->MapAction( Commands.AddCircleShape, FExecuteAction::CreateSP(this, &FSpriteGeometryEditMode::AddCircleShape), FCanExecuteAction::CreateRaw(&SpriteGeometryHelper, &FSpriteGeometryEditingHelper::CanAddCircleShape), FIsActionChecked(), FIsActionButtonVisible::CreateRaw(&SpriteGeometryHelper, &FSpriteGeometryEditingHelper::CanAddCircleShape))
366 Вызывает CommandList->MapAction( Commands.SnapAllVertices, FExecuteAction::CreateRaw(&SpriteGeometryHelper, &FSpriteGeometryEditingHelper::SnapAllVerticesToPixelGrid), FCanExecuteAction::CreateRaw(&SpriteGeometryHelper, &FSpriteGeometryEditingHelper::CanSnapVerticesToPixelGrid), FIsActionChecked(), FIsActionButtonVisible::CreateRaw(&SpriteGeometryHelper, &FSpriteGeometryEditingHelper::CanSnapVerticesToPixelGrid))
```

<a id="sym-25898"></a>

## FSpriteGeometryEditMode::AddBoxShape

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.cpp, строка 375 · function

```
void FSpriteGeometryEditMode::AddBoxShape()
```

AST · строки 375–378

```
377 Вызывает SpriteGeometryHelper.AddNewBoxShape(BoundsForNewShapes.GetCenter(), BoundsForNewShapes.GetSize())
```

<a id="sym-25899"></a>

## FSpriteGeometryEditMode::AddCircleShape

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.cpp, строка 380 · function

```
void FSpriteGeometryEditMode::AddCircleShape()
```

AST · строки 380–386

```
382 Объявляет — const float SmallerBoundingAxisSize = BoundsForNewShapes.GetSize().GetMin();
383 Объявляет — const float CircleRadius = SmallerBoundingAxisSize * 0.5f;
385 Вызывает SpriteGeometryHelper.AddNewCircleShape(BoundsForNewShapes.GetCenter(), CircleRadius)
```

<a id="sym-25900"></a>

## FSpriteGeometryEditMode::IsEditingGeometry

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.cpp, строка 388 · function

```
bool FSpriteGeometryEditMode::IsEditingGeometry() const
```

Возвращает результат SpriteGeometryHelper.IsEditingGeometry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–391

```
390 Возвращает SpriteGeometryHelper.IsEditingGeometry()
```

<a id="sym-25901"></a>

## FSpriteGeometryEditMode::SelectVerticesInMarquee

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.cpp, строка 393 · function

```
void FSpriteGeometryEditMode::SelectVerticesInMarquee(FEditorViewportClient * ViewportClient,FViewport * Viewport,bool bAddToSelection)
```

AST · строки 393–464

```
395 Если (!bAddToSelection)
397   Вызывает SpriteGeometryHelper.ClearSelectionSet()
402 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues(Viewport, ViewportClient->GetScene(), ViewportClient->EngineShowFlags));
403 Объявляет — FSceneView* View = ViewportClient->CalcSceneView(&ViewFamily);
404 Объявляет — const FVector StartPos = View->PixelToWorld(MarqueeStartPos.X, MarqueeStartPos.Y, 0);
405 Объявляет — const FVector EndPos = View->PixelToWorld(MarqueeEndPos.X, MarqueeEndPos.Y, 0);
408 Объявляет — FVector2D TextureSpaceStartPos = SpriteGeometryHelper.GetEditorContext()->WorldSpaceToTextureSpace(StartPos);
409 Объявляет — FVector2D TextureSpaceEndPos = SpriteGeometryHelper.GetEditorContext()->WorldSpaceToTextureSpace(EndPos);
411 Если (TextureSpaceStartPos.X > TextureSpaceEndPos.X)
413   Вызывает Swap(TextureSpaceStartPos.X, TextureSpaceEndPos.X)
415 Если (TextureSpaceStartPos.Y > TextureSpaceEndPos.Y)
417   Вызывает Swap(TextureSpaceStartPos.Y, TextureSpaceEndPos.Y)
420 Объявляет — const FBox2D QueryBounds(TextureSpaceStartPos, TextureSpaceEndPos);
423 Если (FSpriteGeometryCollection* Geometry = SpriteGeometryHelper.GetGeometryBeingEdited())
425   Цикл — for (int32 ShapeIndex = 0; ShapeIndex < Geometry->Shapes.Num(); ++ShapeIndex)
427     Объявляет — const FSpriteGeometryShape& Shape = Geometry->Shapes[ShapeIndex];
429     Объявляет — bool bSelectWholeShape = false;
431     Если ((Shape.ShapeType == ESpriteShapeType::Circle) || (Shape.ShapeType == ESpriteShapeType::Box))
434       Объявляет — const FBox2D ShapeBoxBounds(Shape.BoxPosition - Shape.BoxSize * 0.5f, Shape.BoxPosition + Shape.BoxSize * 0.5f);
435       Если (QueryBounds.IsInside(ShapeBoxBounds))
437         Записывает в bSelectWholeShape значение true
443     Если (bSelectWholeShape)
445       Вызывает SpriteGeometryHelper.AddShapeToSelection(ShapeIndex)
447     Иначе
450       Цикл — for (int32 VertexIndex = 0; VertexIndex < Shape.Vertices.Num(); ++VertexIndex)
452         Объявляет — const FVector2D TextureSpaceVertex = Shape.ConvertShapeSpaceToTextureSpace(Shape.Vertices[VertexIndex]);
453         Если (QueryBounds.IsInside(TextureSpaceVertex))
455           Вызывает SpriteGeometryHelper.AddPolygonVertexToSelection(ShapeIndex, VertexIndex)
```

<a id="sym-25902"></a>

## FSpriteGeometryEditMode::ProcessMarquee

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.cpp, строка 466 · function

```
bool FSpriteGeometryEditMode::ProcessMarquee(FViewport * Viewport,FKey Key,EInputEvent Event,bool bMarqueeStartModifierPressed)
```

AST · строки 466–499

```
468 Объявляет — bool bMarqueeReady = false;
470 Если (Key == EKeys::LeftMouseButton)
472   Объявляет — int32 HitX = Viewport->GetMouseX();
473   Объявляет — int32 HitY = Viewport->GetMouseY();
474   Если (Event == IE_Pressed && bMarqueeStartModifierPressed)
476     Объявляет — HHitProxy* HitResult = Viewport->GetHitProxy(HitX, HitY);
478     Если ((HitResult == nullptr) || (HitResult->Priority == HPP_World))
480       Записывает в bIsMarqueeTracking значение true
481       Записывает в MarqueeStartPos значение FVector2D(HitX, HitY)
482       Записывает в MarqueeEndPos значение MarqueeStartPos
485   Иначе
485     Если (bIsMarqueeTracking && (Event == IE_Released))
487       Записывает в MarqueeEndPos значение FVector2D(HitX, HitY)
488       Записывает в bIsMarqueeTracking значение false
489       Записывает в bMarqueeReady значение true
492 Иначе
492   Если (bIsMarqueeTracking && (Key == EKeys::Escape))
495     Записывает в bIsMarqueeTracking значение false
498 Возвращает bMarqueeReady
```

<a id="sym-25903"></a>

## FSpriteGeometryEditMode::IsSocketSelected

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.cpp, строка 501 · function

```
bool FSpriteGeometryEditMode::IsSocketSelected(FName SocketName) const
```

AST · строки 501–515

```
503 Перебор — for (TSharedPtr<FSelectedItem> SelectedItemPtr : SpriteGeometryHelper.GetSelectionSet())
505   Если (const FSpriteSelectedSocket* SelectedSocket = SelectedItemPtr->CastTo<const FSpriteSelectedSocket>(FSpriteSelectedSocket::SocketTypeID))
507     Если (SelectedSocket->SocketName == SocketName)
509       Возвращает true
514 Возвращает false
```

<a id="sym-25904"></a>

## FSpriteGeometryEditMode::DrawMarquee

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.cpp, строка 517 · function

```
void FSpriteGeometryEditMode::DrawMarquee(FViewport & InViewport,const FSceneView & View,FCanvas & Canvas,const FLinearColor & Color)
```

AST · строки 517–532

```
519 Объявляет — FVector2D MarqueeDelta = MarqueeEndPos - MarqueeStartPos;
520 Объявляет — FVector2D MarqueeVertices[4];
521 Записывает в MarqueeVertices[0] значение FVector2D(MarqueeStartPos.X, MarqueeStartPos.Y)
522 Записывает в MarqueeVertices[1] значение MarqueeVertices[0] + FVector2D(MarqueeDelta.X, 0)
523 Записывает в MarqueeVertices[2] значение MarqueeVertices[0] + FVector2D(MarqueeDelta.X, MarqueeDelta.Y)
524 Записывает в MarqueeVertices[3] значение MarqueeVertices[0] + FVector2D(0, MarqueeDelta.Y)
525 Цикл — for (int32 MarqueeVertexIndex = 0; MarqueeVertexIndex < 4; ++MarqueeVertexIndex)
527   Объявляет — const int32 NextVertexIndex = (MarqueeVertexIndex + 1) % 4;
528   Объявляет — FCanvasLineItem MarqueeLine(MarqueeVertices[MarqueeVertexIndex], MarqueeVertices[NextVertexIndex]);
529   Вызывает MarqueeLine.SetColor(Color)
530   Вызывает Canvas.DrawItem(MarqueeLine)
```

<a id="sym-25905"></a>

## FSpriteGeometryEditMode::DrawGeometryStats

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.cpp, строка 535 · function

```
void FSpriteGeometryEditMode::DrawGeometryStats(FViewport & InViewport,FSceneView & View,FCanvas & Canvas,const FSpriteGeometryCollection & Geometry,bool bIsRenderGeometry,int32 & YPos)
```

AST · строки 535–563

```
538 Объявляет — const FText GeometryName = bIsRenderGeometry ? LOCTEXT("RenderGeometry", "Render Geometry (source)") : LOCTEXT("CollisionGeometry", "Collision Geometry (source)");
540 Объявляет — FCanvasTextItem TextItem(FVector2D(6, YPos), GeometryName, GEngine->GetSmallFont(), FLinearColor::White);
541 Вызывает TextItem.EnableShadow(FLinearColor::Black)
543 Вызывает TextItem.Draw(&Canvas)
544 Обновляет TextItem.Position операцией += с FVector2D(6.0f, 18.0f)
547 Записывает в TextItem.Text значение FText::Format(LOCTEXT("PolygonCount", "Shapes: {0}"), FText::AsNumber(Geometry.Shapes.Num()))
548 Вызывает TextItem.Draw(&Canvas)
549 Обновляет TextItem.Position.Y операцией += с 18.0f
552 Объявляет — int32 NumVerts = 0;
553 Цикл — for (int32 PolyIndex = 0; PolyIndex < Geometry.Shapes.Num(); ++PolyIndex)
555   Обновляет NumVerts операцией += с Geometry.Shapes[PolyIndex].Vertices.Num()
558 Записывает в TextItem.Text значение FText::Format(LOCTEXT("VerticesCount", "Verts: {0}"), FText::AsNumber(NumVerts))
559 Вызывает TextItem.Draw(&Canvas)
560 Обновляет TextItem.Position.Y операцией += с 18.0f
562 Записывает в YPos значение (int32)TextItem.Position.Y
```

<a id="sym-25906"></a>

## FSpriteGeometryEditMode::DrawCollisionStats

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.cpp, строка 565 · function

```
void FSpriteGeometryEditMode::DrawCollisionStats(FViewport & InViewport,FSceneView & View,FCanvas & Canvas,class UBodySetup * BodySetup,int32 & YPos)
```

AST · строки 565–632

```
567 Объявляет — FCanvasTextItem TextItem(FVector2D(6, YPos), LOCTEXT("CollisionGeomBaked", "Collision Geometry (baked)"), GEngine->GetSmallFont(), FLinearColor::White);
568 Вызывает TextItem.EnableShadow(FLinearColor::Black)
570 Вызывает TextItem.Draw(&Canvas)
571 Обновляет TextItem.Position операцией += с FVector2D(6.0f, 18.0f)
574 Объявляет — const FKAggregateGeom& AggGeom3D = BodySetup->AggGeom;
576 Объявляет — int32 NumSpheres = AggGeom3D.SphereElems.Num();
577 Объявляет — int32 NumBoxes = AggGeom3D.BoxElems.Num();
578 Объявляет — int32 NumCapsules = AggGeom3D.SphylElems.Num();
579 Объявляет — int32 NumConvexElems = AggGeom3D.ConvexElems.Num();
580 Объявляет — int32 NumConvexVerts = 0;
581 Объявляет — bool bIs2D = false;
583 Перебор — for (const FKConvexElem& ConvexElement : AggGeom3D.ConvexElems)
585   Обновляет NumConvexVerts операцией += с ConvexElement.VertexData.Num()
588 Если (NumSpheres > 0)
590   Объявляет — static const FText SpherePrompt = LOCTEXT("SphereCount", "Spheres: {0}");
591   Объявляет — static const FText CirclePrompt = LOCTEXT("CircleCount", "Circles: {0}");
593   Записывает в TextItem.Text значение FText::Format(bIs2D ? CirclePrompt : SpherePrompt, FText::AsNumber(NumSpheres))
594   Вызывает TextItem.Draw(&Canvas)
595   Обновляет TextItem.Position.Y операцией += с 18.0f
598 Если (NumBoxes > 0)
600   Объявляет — static const FText BoxPrompt = LOCTEXT("BoxCount", "Boxes: {0}");
601   Записывает в TextItem.Text значение FText::Format(BoxPrompt, FText::AsNumber(NumBoxes))
602   Вызывает TextItem.Draw(&Canvas)
603   Обновляет TextItem.Position.Y операцией += с 18.0f
606 Если (NumCapsules > 0)
608   Объявляет — static const FText CapsulePrompt = LOCTEXT("CapsuleCount", "Capsules: {0}");
609   Записывает в TextItem.Text значение FText::Format(CapsulePrompt, FText::AsNumber(NumCapsules))
610   Вызывает TextItem.Draw(&Canvas)
611   Обновляет TextItem.Position.Y операцией += с 18.0f
614 Если (NumConvexElems > 0)
616   Объявляет — static const FText ConvexPrompt = LOCTEXT("ConvexCount", "Convex Shapes: {0} ({1} verts)");
617   Записывает в TextItem.Text значение FText::Format(ConvexPrompt, FText::AsNumber(NumConvexElems), FText::AsNumber(NumConvexVerts))
618   Вызывает TextItem.Draw(&Canvas)
619   Обновляет TextItem.Position.Y операцией += с 18.0f
622 Если ((NumConvexElems + NumCapsules + NumBoxes + NumSpheres) == 0)
624   Объявляет — static const FText NoShapesPrompt = LOCTEXT("NoCollisionDataWarning", "Warning: Collision is enabled but there are no shapes");
625   Записывает в TextItem.Text значение NoShapesPrompt
626   Вызывает TextItem.SetColor(FLinearColor::Yellow)
627   Вызывает TextItem.Draw(&Canvas)
628   Обновляет TextItem.Position.Y операцией += с 18.0f
631 Записывает в YPos значение (int32)TextItem.Position.Y
```

<a id="sym-25907"></a>

## FSpriteGeometryEditMode::UsesTransformWidget

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.cpp, строка 634 · function

```
bool FSpriteGeometryEditMode::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

AST · строки 634–644

```
636 Выбор ветви — switch(CheckMode)
638   Ветка UE::Widget::WM_None
639   Ветка UE::Widget::WM_Translate
640     Возвращает true
641   Ветка default
642     Возвращает false
```

<a id="sym-25908"></a>

## FSpriteGeometryEditMode::FSpriteGeometryEditMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.h, строка 27 · prototype

```
FSpriteGeometryEditMode::FSpriteGeometryEditMode()
```

[Разбор связанной реализации](symbols-0026.md#sym-25883)

<a id="sym-25909"></a>

## FSpriteGeometryEditMode::Initialize

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.h, строка 30 · prototype

```
void FSpriteGeometryEditMode::Initialize()
```

[Разбор связанной реализации](symbols-0026.md#sym-25884)

Комментарий исходника

```
FEdMode interface
```

<a id="sym-25910"></a>

## FSpriteGeometryEditMode::DrawHUD

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.h, строка 31 · prototype

```
void FSpriteGeometryEditMode::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0026.md#sym-25885)

<a id="sym-25911"></a>

## FSpriteGeometryEditMode::Render

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.h, строка 32 · prototype

```
void FSpriteGeometryEditMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0026.md#sym-25886)

<a id="sym-25912"></a>

## FSpriteGeometryEditMode::HandleClick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.h, строка 33 · prototype

```
bool FSpriteGeometryEditMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-0026.md#sym-25887)

<a id="sym-25913"></a>

## FSpriteGeometryEditMode::InputKey

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.h, строка 34 · prototype

```
bool FSpriteGeometryEditMode::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-0026.md#sym-25888)

<a id="sym-25914"></a>

## FSpriteGeometryEditMode::GetWidgetLocation

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.h, строка 35 · prototype

```
FVector FSpriteGeometryEditMode::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25891)

<a id="sym-25915"></a>

## FSpriteGeometryEditMode::InputDelta

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.h, строка 36 · prototype

```
bool FSpriteGeometryEditMode::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-0026.md#sym-25892)

<a id="sym-25916"></a>

## FSpriteGeometryEditMode::Tick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.h, строка 37 · prototype

```
void FSpriteGeometryEditMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-0026.md#sym-25889)

<a id="sym-25917"></a>

## FSpriteGeometryEditMode::ShouldDrawWidget

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.h, строка 38 · prototype

```
bool FSpriteGeometryEditMode::ShouldDrawWidget() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25890)

<a id="sym-25918"></a>

## FSpriteGeometryEditMode::SetEditorContext

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.h, строка 42 · prototype

```
void FSpriteGeometryEditMode::SetEditorContext(class ISpriteSelectionContext * InNewEditorContext)
```

[Разбор связанной реализации](symbols-0026.md#sym-25893)

Комментарий исходника

```
Changes the editor interface to point to the hosting editor; this is basically required
```

<a id="sym-25919"></a>

## FSpriteGeometryEditMode::SetNewGeometryPreferredBounds

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.h, строка 45 · prototype

```
void FSpriteGeometryEditMode::SetNewGeometryPreferredBounds(FBox2D & NewDesiredBounds)
```

[Разбор связанной реализации](symbols-0026.md#sym-25894)

Комментарий исходника

```
Sets the default bounds for newly created boxes/circles/etc...
```

<a id="sym-25920"></a>

## FSpriteGeometryEditMode::SetGeometryColors

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.h, строка 48 · prototype

```
void FSpriteGeometryEditMode::SetGeometryColors(const FLinearColor & NewVertexColor,const FLinearColor & NewNegativeVertexColor)
```

[Разбор связанной реализации](symbols-0026.md#sym-25895)

Комментарий исходника

```
Sets the draw color for geometry
```

<a id="sym-25921"></a>

## FSpriteGeometryEditMode::SetGeometryBeingEdited

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.h, строка 51 · prototype

```
void FSpriteGeometryEditMode::SetGeometryBeingEdited(FSpriteGeometryCollection * NewGeometryBeingEdited,bool bInAllowCircles,bool bInAllowSubtractivePolygons)
```

[Разбор связанной реализации](symbols-0026.md#sym-25896)

Комментарий исходника

```
Changes the geometry being edited (clears the selection set in the process)
```

<a id="sym-25922"></a>

## FSpriteGeometryEditMode::BindCommands

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.h, строка 53 · prototype

```
void FSpriteGeometryEditMode::BindCommands(TSharedPtr<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0026.md#sym-25897)

<a id="sym-25923"></a>

## FSpriteGeometryEditMode::GetMarqueeStartPos

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.h, строка 55 · function

```
FVector2D FSpriteGeometryEditMode::GetMarqueeStartPos() const
```

AST · строки 55–55

```
55 Возвращает MarqueeStartPos
```

<a id="sym-25924"></a>

## FSpriteGeometryEditMode::GetMarqueeEndPos

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.h, строка 56 · function

```
FVector2D FSpriteGeometryEditMode::GetMarqueeEndPos() const
```

AST · строки 56–56

```
56 Возвращает MarqueeEndPos
```

<a id="sym-25925"></a>

## FSpriteGeometryEditMode::ProcessMarquee

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.h, строка 57 · prototype

```
bool FSpriteGeometryEditMode::ProcessMarquee(FViewport * Viewport,FKey Key,EInputEvent Event,bool bMarqueeStartModifierPressed)
```

[Разбор связанной реализации](symbols-0026.md#sym-25902)

<a id="sym-25926"></a>

## FSpriteGeometryEditMode::IsSocketSelected

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.h, строка 60 · prototype

```
bool FSpriteGeometryEditMode::IsSocketSelected(FName SocketName) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25903)

Комментарий исходника

```
Returns true if the specified socket is selected
```

<a id="sym-25927"></a>

## FSpriteGeometryEditMode::DrawGeometryStats

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.h, строка 62 · prototype

```
void FSpriteGeometryEditMode::DrawGeometryStats(FViewport & InViewport,FSceneView & View,FCanvas & Canvas,const FSpriteGeometryCollection & Geometry,bool bIsRenderGeometry,int32 & YPos)
```

[Разбор связанной реализации](symbols-0026.md#sym-25905)

<a id="sym-25928"></a>

## FSpriteGeometryEditMode::DrawCollisionStats

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.h, строка 63 · prototype

```
void FSpriteGeometryEditMode::DrawCollisionStats(FViewport & InViewport,FSceneView & View,FCanvas & Canvas,class UBodySetup * BodySetup,int32 & YPos)
```

[Разбор связанной реализации](symbols-0026.md#sym-25906)

<a id="sym-25929"></a>

## FSpriteGeometryEditMode::UsesTransformWidget

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.h, строка 65 · prototype

```
bool FSpriteGeometryEditMode::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25907)

<a id="sym-25930"></a>

## FSpriteGeometryEditMode::AddBoxShape

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.h, строка 80 · prototype

```
void FSpriteGeometryEditMode::AddBoxShape()
```

[Разбор связанной реализации](symbols-0026.md#sym-25898)

<a id="sym-25931"></a>

## FSpriteGeometryEditMode::AddCircleShape

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.h, строка 81 · prototype

```
void FSpriteGeometryEditMode::AddCircleShape()
```

[Разбор связанной реализации](symbols-0026.md#sym-25899)

<a id="sym-25932"></a>

## FSpriteGeometryEditMode::IsEditingGeometry

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.h, строка 83 · prototype

```
bool FSpriteGeometryEditMode::IsEditingGeometry() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25900)

<a id="sym-25933"></a>

## FSpriteGeometryEditMode::SelectVerticesInMarquee

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.h, строка 85 · prototype

```
void FSpriteGeometryEditMode::SelectVerticesInMarquee(FEditorViewportClient * ViewportClient,FViewport * Viewport,bool bAddToSelection)
```

[Разбор связанной реализации](symbols-0026.md#sym-25901)

<a id="sym-25934"></a>

## FSpriteGeometryEditMode::DrawMarquee

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditMode.h, строка 87 · prototype

```
void FSpriteGeometryEditMode::DrawMarquee(FViewport & InViewport,const FSceneView & View,FCanvas & Canvas,const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-0026.md#sym-25904)

<a id="sym-25935"></a>

## SpriteEditingConstantsEX::GeometrySelectedColor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 30 · prototype

```
const FLinearColor SpriteEditingConstantsEX::GeometrySelectedColor(FLinearColor::White)
```

Реализация для этой записи пока не установлена.

<a id="sym-25936"></a>

## FSpriteSelectionHelper::ClearSelectionSet

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 39 · function

```
void FSpriteSelectionHelper::ClearSelectionSet()
```

Передаёт управление SelectedItemSet.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает SelectedItemSet.Empty()
```

<a id="sym-25937"></a>

## FSpriteSelectionHelper::SelectItem

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 44 · function

```
void FSpriteSelectionHelper::SelectItem(TSharedPtr<FSelectedItem> NewItem)
```

Передаёт управление SelectedItemSet.Add с аргументами NewItem. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает SelectedItemSet.Add(NewItem)
```

<a id="sym-25938"></a>

## FSpriteSelectionHelper::CanDeleteSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 49 · function

```
bool FSpriteSelectionHelper::CanDeleteSelection() const
```

AST · строки 49–52

```
51 Возвращает SelectedItemSet.Num() > 0
```

<a id="sym-25939"></a>

## FSpriteSelectedShape::FSpriteSelectedShape

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 57 · function

```
FSpriteSelectedShape::FSpriteSelectedShape(ISpriteSelectionContext * InEditorContext,FSpriteGeometryCollection & InGeometry,int32 InShapeIndex,bool bInIsBackground)
```

AST · строки 57–64

```
58 Инициализирует — : FSelectedItem(FSelectionTypes::GeometryShape) , EditorContext(InEditorContext) , Geometry(InGeometry) , ShapeIndex(InShapeIndex) , bIsBackground(bInIsBackground)
63 Пустое тело функции.
```

<a id="sym-25940"></a>

## FSpriteSelectedShape::GetTypeHash

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 66 · function

```
uint32 FSpriteSelectedShape::GetTypeHash() const
```

AST · строки 66–69

```
68 Возвращает (ShapeIndex * 311)
```

<a id="sym-25941"></a>

## FSpriteSelectedShape::GetMouseCursor

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 71 · function

```
EMouseCursor::Type FSpriteSelectedShape::GetMouseCursor() const
```

AST · строки 71–74

```
73 Возвращает EMouseCursor::GrabHand
```

<a id="sym-25942"></a>

## FSpriteSelectedShape::Equals

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 76 · function

```
bool FSpriteSelectedShape::Equals(const FSelectedItem & OtherItem) const
```

AST · строки 76–89

```
78 Если (OtherItem.IsA(FSelectionTypes::Vertex))
80   Объявляет — const FSpriteSelectedShape& V1 = *this;
81   Объявляет — const FSpriteSelectedShape& V2 = *(FSpriteSelectedShape*)(&OtherItem);
83   Возвращает (V1.ShapeIndex == V2.ShapeIndex) && (&(V1.Geometry) == &(V2.Geometry))
85 Иначе
87   Возвращает false
```

<a id="sym-25943"></a>

## FSpriteSelectedShape::IsBackgroundObject

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 91 · function

```
bool FSpriteSelectedShape::IsBackgroundObject() const
```

AST · строки 91–94

```
93 Возвращает bIsBackground
```

<a id="sym-25944"></a>

## FSpriteSelectedShape::ApplyDelta

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 96 · function

```
void FSpriteSelectedShape::ApplyDelta(const FVector2D & Delta,const FRotator & Rotation,const FVector & Scale3D,UE::Widget::EWidgetMode MoveMode)
```

AST · строки 96–161

```
98 Если (Geometry.Shapes.IsValidIndex(ShapeIndex))
100   Объявляет — FSpriteGeometryShape& Shape = Geometry.Shapes[ShapeIndex];
102   Объявляет — const bool bDoRotation = (MoveMode == UE::Widget::WM_Rotate) || (MoveMode == UE::Widget::WM_TranslateRotateZ);
103   Объявляет — const bool bDoTranslation = (MoveMode == UE::Widget::WM_Translate) || (MoveMode == UE::Widget::WM_TranslateRotateZ);
104   Объявляет — const bool bDoScale = MoveMode == UE::Widget::WM_Scale;
106   Если (bDoTranslation)
108     Объявляет — const FVector WorldSpaceDelta = (PaperAxisX * Delta.X) + (PaperAxisY * Delta.Y);
109     Объявляет — const FVector2D TextureSpaceDelta = EditorContext->SelectedItemConvertWorldSpaceDeltaToLocalSpace(WorldSpaceDelta);
111     Обновляет Shape.BoxPosition операцией += с TextureSpaceDelta
113     Записывает в Geometry.GeometryType значение ESpritePolygonMode::FullyCustom
116   Если (bDoScale)
118     Объявляет — const float ScaleDeltaX = FVector::DotProduct(Scale3D, PaperAxisX);
119     Объявляет — const float ScaleDeltaY = FVector::DotProduct(Scale3D, PaperAxisY);
121     Объявляет — const FVector2D OldSize = Shape.BoxSize;
122     Объявляет — const FVector2D NewSize(OldSize.X + ScaleDeltaX, OldSize.Y + ScaleDeltaY);
124     Если (!FMath::IsNearlyZero(NewSize.X, KINDA_SMALL_NUMBER) && !FMath::IsNearlyZero(NewSize.Y, KINDA_SMALL_NUMBER))
126       Объявляет — const FVector2D ScaleFactor(NewSize.X / OldSize.X, NewSize.Y / OldSize.Y);
127       Записывает в Shape.BoxSize значение NewSize
130       Перебор — for (FVector2D& Vertex : Shape.Vertices)
132         Обновляет Vertex.X операцией *= с ScaleFactor.X
133         Обновляет Vertex.Y операцией *= с ScaleFactor.Y
136       Записывает в Geometry.GeometryType значение ESpritePolygonMode::FullyCustom
140   Если (bDoRotation)
143     Объявляет — const FRotator CurrentRot(Shape.Rotation, 0.0f, 0.0f);
144     Объявляет — FRotator SocketWinding;
145     Объявляет — FRotator SocketRotRemainder;
146     Вызывает CurrentRot.GetWindingAndRemainder(SocketWinding, SocketRotRemainder)
148     Объявляет — const FQuat ActorQ = SocketRotRemainder.Quaternion();
149     Объявляет — const FQuat DeltaQ = Rotation.Quaternion();
150     Объявляет — const FQuat ResultQ = DeltaQ * ActorQ;
151     Объявляет — const FRotator NewSocketRotRem = FRotator(ResultQ);
152     Объявляет — FRotator DeltaRot = NewSocketRotRem - SocketRotRemainder;
153     Вызывает DeltaRot.Normalize()
155     Объявляет — const FRotator NewRotation(CurrentRot + DeltaRot);
157     Записывает в Shape.Rotation значение NewRotation.Pitch
158     Записывает в Geometry.GeometryType значение ESpritePolygonMode::FullyCustom
```

<a id="sym-25945"></a>

## FSpriteSelectedShape::GetWorldPos

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 163 · function

```
FVector FSpriteSelectedShape::GetWorldPos() const
```

AST · строки 163–188

```
165 Объявляет — FVector Result = FVector::ZeroVector;
167 Если (Geometry.Shapes.IsValidIndex(ShapeIndex))
169   Объявляет — const FSpriteGeometryShape& Shape = Geometry.Shapes[ShapeIndex];
171   Выбор ветви — switch (Shape.ShapeType)
173     Ветка ESpriteShapeType::Box
174     Ветка ESpriteShapeType::Circle
175       Записывает в Result значение EditorContext->TextureSpaceToWorldSpace(Shape.BoxPosition)
176       Выходит из ближайшего цикла или switch — break;
177     Ветка ESpriteShapeType::Polygon
180       Записывает в Result значение EditorContext->TextureSpaceToWorldSpace(Shape.GetPolygonCentroid())
181       Выходит из ближайшего цикла или switch — break;
182     Ветка default
183       Вызывает check(false)
187 Возвращает Result
```

<a id="sym-25946"></a>

## FSpriteGeometryEditingHelper::FSpriteGeometryEditingHelper

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 193 · function

```
FSpriteGeometryEditingHelper::FSpriteGeometryEditingHelper(ISpriteSelectionContext * InEditorContext)
```

AST · строки 193–203

```
194 Инициализирует — : EditorContext(InEditorContext) , GeometryBeingEdited(nullptr) , bIsAddingPolygon(false) , AddingPolygonIndex(INDEX_NONE) , bShowNormals(true) , bAllowSubtractivePolygons(false) , bAllowCircles(true)
202 Записывает в WidgetVertexColorMaterial значение (UMaterial*)StaticLoadObject(UMaterial::StaticClass(), NULL, TEXT("/Engine/EditorMaterials/WidgetVertexColorMaterial.WidgetVertexColorMaterial"), NULL, LOAD_None, NULL)
```

<a id="sym-25947"></a>

## FSpriteGeometryEditingHelper::ClearSelectionSet

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 205 · function

```
void FSpriteGeometryEditingHelper::ClearSelectionSet()
```

AST · строки 205–216

```
207 Вызывает FSpriteSelectionHelper::ClearSelectionSet()
208 Вызывает SelectedIDSet.Empty()
210 Если (bIsAddingPolygon)
212   Вызывает ResetAddPolygonMode()
215 Вызывает EditorContext->InvalidateViewportAndHitProxies()
```

<a id="sym-25948"></a>

## FSpriteGeometryEditingHelper::DeleteSelectedItems

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 218 · function

```
void FSpriteGeometryEditingHelper::DeleteSelectedItems()
```

AST · строки 218–314

```
221 Объявляет — TSet<FShapeVertexPair> CompositeIndicesSet;
222 Объявляет — TSet<int32> ShapesToDeleteSet;
224 Если (IsEditingGeometry())
226   Объявляет — FSpriteGeometryCollection& Geometry = GetGeometryChecked();
228   Перебор — for (TSharedPtr<FSelectedItem> SelectionIt : GetSelectionSet())
230     Если (const FSpriteSelectedVertex* SelectedVertex = SelectionIt->CastTo<const FSpriteSelectedVertex>(FSelectionTypes::Vertex))
232       Вызывает CompositeIndicesSet.Add(FShapeVertexPair(SelectedVertex->ShapeIndex, SelectedVertex->VertexIndex))
234       Если (SelectedVertex->IsA(FSelectionTypes::Edge))
236         Объявляет — const int32 NextIndex = (SelectedVertex->VertexIndex + 1) % Geometry.Shapes[SelectedVertex->ShapeIndex].Vertices.Num();
237         Вызывает CompositeIndicesSet.Add(FShapeVertexPair(SelectedVertex->ShapeIndex, NextIndex))
240     Иначе
240       Если (const FSpriteSelectedShape* SelectedShape = SelectionIt->CastTo<const FSpriteSelectedShape>(FSelectionTypes::GeometryShape))
242         Вызывает ShapesToDeleteSet.Add(SelectedShape->ShapeIndex)
248 Объявляет — bool bCanDeleteNonGeometry = false;
249 Перебор — for (const TSharedPtr<FSelectedItem>& SelectedItem : GetSelectionSet())
251   Если (SelectedItem->CanBeDeleted())
253     Записывает в bCanDeleteNonGeometry значение true
254     Выходит из ближайшего цикла или switch — break;
259 Объявляет — const bool bDeletingGeometry = (CompositeIndicesSet.Num() > 0) || (ShapesToDeleteSet.Num() > 0);
260 Если (bDeletingGeometry || bCanDeleteNonGeometry)
262   Вызывает EditorContext->BeginTransaction(LOCTEXT("DeleteSelectionTransaction", "Delete Selection"))
263   Вызывает EditorContext->MarkTransactionAsDirty()
265   Если (bDeletingGeometry)
267     Объявляет — FSpriteGeometryCollection& Geometry = GetGeometryChecked();
270     Объявляет — TArray<FShapeVertexPair> CompositeIndices = CompositeIndicesSet.Array();
271     Вызывает CompositeIndices.Sort([](const FShapeVertexPair& A, const FShapeVertexPair& B) { return (A.VertexIndex > B.VertexIndex); })
272     Перебор — for (const FShapeVertexPair& Composite : CompositeIndices)
274       Объявляет — const int32 ShapeIndex = Composite.ShapeIndex;
275       Объявляет — const int32 VertexIndex = Composite.VertexIndex;
276       Если (DeleteVertexInPolygonInternal(Geometry, ShapeIndex, VertexIndex))
278         Вызывает ShapesToDeleteSet.Add(ShapeIndex)
283     Если (ShapesToDeleteSet.Num() > 0)
286       Объявляет — TArray<int32> ShapesToDeleteIndicies = ShapesToDeleteSet.Array();
287       Вызывает ShapesToDeleteIndicies.Sort([](const int32& A, const int32& B) { return (A > B); })
288       Перебор — for (const int32 ShapeToDeleteIndex : ShapesToDeleteIndicies)
290         Вызывает Geometry.Shapes.RemoveAt(ShapeToDeleteIndex)
294     Записывает в Geometry.GeometryType значение ESpritePolygonMode::FullyCustom
298   Если (bCanDeleteNonGeometry)
300     Перебор — for (TSharedPtr<FSelectedItem> SelectedItem : GetSelectionSet())
302       Если (SelectedItem->CanBeDeleted())
304         Вызывает SelectedItem->DeleteThisItem()
309   Вызывает EditorContext->EndTransaction()
312 Вызывает ClearSelectionSet()
313 Вызывает ResetAddPolygonMode()
```

<a id="sym-25949"></a>

## FSpriteGeometryEditingHelper::DeleteSelectedItems::__anonee2cb0630102

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 271 · function

```
FSpriteGeometryEditingHelper::DeleteSelectedItems::__anonee2cb0630102(const FShapeVertexPair& A, const FShapeVertexPair& B)
```

Лямбда AST · строки 271–271

```
271 Захват лямбды — []
271 Возвращает (A.VertexIndex > B.VertexIndex)
```

<a id="sym-25950"></a>

## FSpriteGeometryEditingHelper::DeleteSelectedItems::__anonee2cb0630202

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 287 · function

```
FSpriteGeometryEditingHelper::DeleteSelectedItems::__anonee2cb0630202(const int32& A, const int32& B)
```

Лямбда AST · строки 287–287

```
287 Захват лямбды — []
287 Возвращает (A > B)
```

<a id="sym-25951"></a>

## FSpriteGeometryEditingHelper::AddReferencedObjects

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 316 · function

```
void FSpriteGeometryEditingHelper::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами WidgetVertexColorMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 316–319

```
318 Вызывает Collector.AddReferencedObject(WidgetVertexColorMaterial)
```

<a id="sym-25952"></a>

## FSpriteGeometryEditingHelper::SetEditorContext

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 321 · function

```
void FSpriteGeometryEditingHelper::SetEditorContext(class ISpriteSelectionContext * InNewEditorContext)
```

Выполняет присваивание EditorContext из InNewEditorContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 321–324

```
323 Записывает в EditorContext значение InNewEditorContext
```

<a id="sym-25953"></a>

## FSpriteGeometryEditingHelper::GetEditorContext

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 326 · function

```
class:ISpriteSelectionContext * FSpriteGeometryEditingHelper::GetEditorContext() const
```

AST · строки 326–329

```
328 Возвращает EditorContext
```

<a id="sym-25954"></a>

## FSpriteGeometryEditingHelper::DrawGeometry

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 331 · function

```
void FSpriteGeometryEditingHelper::DrawGeometry(const FSceneView & View,FPrimitiveDrawInterface & PDI,const FLinearColor & GeometryVertexColor,const FLinearColor & NegativeGeometryVertexColor)
```

AST · строки 331–411

```
333 Если (GeometryBeingEdited == nullptr)
335   Завершает вызов без значения
338 Объявляет — FSpriteGeometryCollection& Geometry = GetGeometryChecked();
339 Объявляет — const bool bIsHitTesting = PDI.IsHitTesting();
340 Объявляет — const float UnitsPerPixel = EditorContext->SelectedItemGetUnitsPerPixel();
343 Цикл — for (int32 ShapeIndex = 0; ShapeIndex < Geometry.Shapes.Num(); ++ShapeIndex)
345   Объявляет — const FSpriteGeometryShape& Shape = Geometry.Shapes[ShapeIndex];
347   Объявляет — const bool bIsShapeSelected = IsGeometrySelected(FShapeVertexPair(ShapeIndex, INDEX_NONE));
348   Объявляет — const FLinearColor LineColorRaw = Shape.bNegativeWinding ? NegativeGeometryVertexColor : GeometryVertexColor;
349   Объявляет — const FLinearColor VertexColor = Shape.bNegativeWinding ? NegativeGeometryVertexColor : GeometryVertexColor;
351   Объявляет — const FLinearColor LineColor = Shape.IsShapeValid() ? LineColorRaw : FMath::Lerp(LineColorRaw, FLinearColor::Red, 0.8f);
354   Если (bIsHitTesting)
356     Объявляет — TSharedPtr<FSpriteSelectedShape> Data = MakeShareable(new FSpriteSelectedShape(EditorContext, Geometry, ShapeIndex, /*bIsBackground=*/ true));
357     Вызывает PDI.SetHitProxy(new HSpriteSelectableObjectHitProxy(Data))
360   Объявляет — FColor BackgroundColor(( bIsShapeSelected ? SpriteEditingConstantsEX::GeometrySelectedColor : LineColor ).ToFColor(true));
361   Записывает в BackgroundColor.A значение 4
362   Объявляет — FMaterialRenderProxy* ShapeMaterialProxy = WidgetVertexColorMaterial->GetRenderProxy();
364   Если (Shape.ShapeType == ESpriteShapeType::Circle)
367     Объявляет — const FVector2D PixelSpaceRadius = Shape.BoxSize * 0.5f;
368     Объявляет — const float WorldSpaceRadius = PixelSpaceRadius.X * UnitsPerPixel;
370     Объявляет — const FVector CircleCenterWorldPos = EditorContext->TextureSpaceToWorldSpace(Shape.BoxPosition);
372     Вызывает DrawDisc(&PDI, CircleCenterWorldPos, PaperAxisX, PaperAxisY, BackgroundColor, WorldSpaceRadius, SpriteEditingConstantsEX::CircleShapeNumSides, ShapeMaterialProxy, SDPG_Foreground)
374   Иначе
376     Объявляет — TArray<FVector2D> SourceTextureSpaceVertices;
377     Вызывает Shape.GetTextureSpaceVertices(/*out*/ SourceTextureSpaceVertices)
379     Объявляет — TArray<FVector2D> TriangulatedPolygonVertices;
380     Вызывает FGeomTools2D::TriangulatePoly(/*out*/ TriangulatedPolygonVertices, SourceTextureSpaceVertices, /*bKeepColinearVertices=*/ true)
382     Если (((TriangulatedPolygonVertices.Num() % 3) == 0) && (TriangulatedPolygonVertices.Num() > 0))
384       Объявляет — FDynamicMeshBuilder MeshBuilder(View.GetFeatureLevel());
386       Объявляет — FDynamicMeshVertex MeshVertex;
387       Записывает в MeshVertex.Color значение BackgroundColor
388       Записывает в MeshVertex.TextureCoordinate[0] значение FVector2f::ZeroVector
389       Вызывает MeshVertex.SetTangents((FVector3f)PaperAxisX, (FVector3f)PaperAxisY, (FVector3f)PaperAxisZ)
391       Перебор — for (const FVector2D& SrcTriangleVertex : TriangulatedPolygonVertices)
393         Записывает в MeshVertex.Position значение (FVector3f)EditorContext->TextureSpaceToWorldSpace(SrcTriangleVertex)
394         Вызывает MeshBuilder.AddVertex(MeshVertex)
397       Цикл — for (int32 TriangleIndex = 0; TriangleIndex < TriangulatedPolygonVertices.Num(); TriangleIndex += 3)
399         Вызывает MeshBuilder.AddTriangle(TriangleIndex, TriangleIndex + 1, TriangleIndex + 2)
402       Вызывает MeshBuilder.Draw(&PDI, FMatrix::Identity, ShapeMaterialProxy, SDPG_Foreground)
406   Если (bIsHitTesting)
408     Вызывает PDI.SetHitProxy(nullptr)
```

<a id="sym-25955"></a>

## FSpriteGeometryEditingHelper::DrawGeometry_CanvasPass

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 413 · function

```
void FSpriteGeometryEditingHelper::DrawGeometry_CanvasPass(FViewport & InViewport,const FSceneView & View,FCanvas & Canvas,int32 & YPos,const FLinearColor & GeometryVertexColor,const FLinearColor & NegativeGeometryVertexColor)
```

AST · строки 413–644

```
415 Если (GeometryBeingEdited == nullptr)
417   Завершает вызов без значения
421 Объявляет — const FVector MousePositionWorldSpace = View.PixelToWorld(InViewport.GetMouseX(), InViewport.GetMouseY(), 0);
422 Объявляет — const FVector2D MousePositionTextureSpace = EditorContext->WorldSpaceToTextureSpace(MousePositionWorldSpace);
425 Объявляет — FSpriteGeometryCollection& Geometry = GetGeometryChecked();
429 Объявляет — static const FText GeomHelpStr = LOCTEXT("GeomEditHelp", "Shift + click to insert a vertex.\nSelect one or more vertices and press Delete to remove them.\nDouble click a vertex to select a polygon\n");
430 Объявляет — static const FText GeomClickAddPolygon_NoSubtractive = LOCTEXT("GeomClickAddPolygon_NoSubtractive", "Click to start creating a polygon\n");
431 Объявляет — static const FText GeomClickAddPolygon_AllowSubtractive = LOCTEXT("GeomClickAddPolygon_AllowSubtractive", "Click to start creating a polygon\nCtrl + Click to start creating a subtractive polygon\n");
432 Объявляет — static const FText GeomAddVerticesHelpStr = LOCTEXT("GeomClickAddVertices", "Click to add points to the polygon\nDouble-click to add a point and close the shape\nClick again on the first point or press Enter to close the shape\nPress Backspace to remove the last added point or Escape to remove the shape\n");
433 Объявляет — FLinearColor ToolTextColor = FLinearColor::White;
435 Объявляет — const FText* HelpStr;
436 Если (IsAddingPolygon())
438   Если (AddingPolygonIndex == INDEX_NONE)
440     Записывает в HelpStr значение bAllowSubtractivePolygons ? &GeomClickAddPolygon_AllowSubtractive : &GeomClickAddPolygon_NoSubtractive
442   Иначе
444     Записывает в HelpStr значение &GeomAddVerticesHelpStr
446   Записывает в ToolTextColor значение FLinearColor::Yellow
448 Иначе
450   Записывает в HelpStr значение &GeomHelpStr
453 Объявляет — FCanvasTextItem TextItem(FVector2D(6, YPos), *HelpStr, GEngine->GetSmallFont(), ToolTextColor);
454 Вызывает TextItem.EnableShadow(FLinearColor::Black)
455 Вызывает TextItem.Draw(&Canvas)
456 Обновляет YPos операцией += с 54
459 Объявляет — const bool bIsHitTesting = Canvas.IsHitTesting();
462 Цикл — for (int32 ShapeIndex = 0; ShapeIndex < Geometry.Shapes.Num(); ++ShapeIndex)
464   Объявляет — const FSpriteGeometryShape& Shape = Geometry.Shapes[ShapeIndex];
466   Объявляет — const bool bIsShapeSelected = IsGeometrySelected(FShapeVertexPair(ShapeIndex, INDEX_NONE));
467   Объявляет — const FLinearColor LineColorRaw = Shape.bNegativeWinding ? NegativeGeometryVertexColor : GeometryVertexColor;
468   Объявляет — const FLinearColor VertexColor = Shape.bNegativeWinding ? NegativeGeometryVertexColor : GeometryVertexColor;
470   Объявляет — const FLinearColor LineColor = Shape.IsShapeValid() ? LineColorRaw : FMath::Lerp(LineColorRaw, FLinearColor::Red, 0.8f);
473   Если (Shape.ShapeType == ESpriteShapeType::Circle)
475     Если (bIsHitTesting)
477       Объявляет — TSharedPtr<FSpriteSelectedShape> Data = MakeShareable(new FSpriteSelectedShape(EditorContext, Geometry, ShapeIndex, /*bIsBackground=*/ false));
478       Вызывает Canvas.SetHitProxy(new HSpriteSelectableObjectHitProxy(Data))
482     Объявляет — const float RadiusX = Shape.BoxSize.X * 0.5f;
483     Объявляет — const float RadiusY = Shape.BoxSize.Y * 0.5f;
485     Объявляет — const float AngleDelta = 2.0f * PI / SpriteEditingConstantsEX::CircleShapeNumSides;
487     Объявляет — const float LastX = Shape.BoxPosition.X + RadiusX;
488     Объявляет — const float LastY = Shape.BoxPosition.Y;
489     Объявляет — FVector2D LastVertexPos = TextureSpaceToScreenSpace(View, FVector2D(LastX, LastY));
492     Цикл — for (int32 SideIndex = 0; SideIndex < SpriteEditingConstantsEX::CircleShapeNumSides; SideIndex++)
494       Объявляет — const float X = Shape.BoxPosition.X + RadiusX * FMath::Cos(AngleDelta * (SideIndex + 1));
495       Объявляет — const float Y = Shape.BoxPosition.Y + RadiusY * FMath::Sin(AngleDelta * (SideIndex + 1));
496       Объявляет — const FVector2D ScreenPos = TextureSpaceToScreenSpace(View, FVector2D(X, Y));
498       Объявляет — FCanvasLineItem LineItem(LastVertexPos, ScreenPos);
499       Вызывает LineItem.SetColor(bIsShapeSelected ? SpriteEditingConstantsEX::GeometrySelectedColor : LineColor)
500       Записывает в LineItem.LineThickness значение SpriteEditingConstantsEX::GeometryBorderLineThickness
502       Вызывает Canvas.DrawItem(LineItem)
504       Записывает в LastVertexPos значение ScreenPos
508     Если (bIsHitTesting)
510       Вызывает Canvas.SetHitProxy(nullptr)
515   Цикл — for (int32 VertexIndex = 0; VertexIndex < Shape.Vertices.Num(); ++VertexIndex)
517     Объявляет — const int32 NextVertexIndex = (VertexIndex + 1) % Shape.Vertices.Num();
519     Объявляет — const FVector2D ScreenPos = TextureSpaceToScreenSpace(View, Shape.ConvertShapeSpaceToTextureSpace(Shape.Vertices[VertexIndex]));
520     Объявляет — const FVector2D NextScreenPos = TextureSpaceToScreenSpace(View, Shape.ConvertShapeSpaceToTextureSpace(Shape.Vertices[NextVertexIndex]));
522     Объявляет — const bool bIsThisVertexSelected = IsGeometrySelected(FShapeVertexPair(ShapeIndex, VertexIndex));
523     Объявляет — const bool bIsNextVertexSelected = IsGeometrySelected(FShapeVertexPair(ShapeIndex, NextVertexIndex));
525     Объявляет — const bool bIsEdgeSelected = bIsShapeSelected || (bIsThisVertexSelected && bIsNextVertexSelected);
528     Если (bShowNormals)
530       Объявляет — const FVector2D Direction = (NextScreenPos - ScreenPos).GetSafeNormal();
531       Объявляет — const FVector2D Normal = FVector2D(-Direction.Y, Direction.X);
533       Объявляет — const FVector2D Midpoint = (ScreenPos + NextScreenPos) * 0.5f;
534       Объявляет — const FVector2D NormalPoint = Midpoint - Normal * SpriteEditingConstantsEX::GeometryNormalLength;
535       Объявляет — FCanvasLineItem LineItem(Midpoint, NormalPoint);
536       Вызывает LineItem.SetColor(SpriteEditingConstantsEX::GeometryNormalColor)
538       Вызывает Canvas.DrawItem(LineItem)
543     Если (bIsHitTesting)
545       Объявляет — TSharedPtr<FSpriteSelectedEdge> Data = MakeShareable(new FSpriteSelectedEdge(EditorContext, Geometry, ShapeIndex, VertexIndex));
546       Вызывает Canvas.SetHitProxy(new HSpriteSelectableObjectHitProxy(Data))
549     Объявляет — FCanvasLineItem LineItem(ScreenPos, NextScreenPos);
550     Вызывает LineItem.SetColor(bIsEdgeSelected ? SpriteEditingConstantsEX::GeometrySelectedColor : LineColor)
551     Записывает в LineItem.LineThickness значение SpriteEditingConstantsEX::GeometryBorderLineThickness
552     Вызывает Canvas.DrawItem(LineItem)
554     Если (bIsHitTesting)
556       Вызывает Canvas.SetHitProxy(nullptr)
562   Цикл — for (int32 VertexIndex = 0; VertexIndex < Shape.Vertices.Num(); ++VertexIndex)
564     Объявляет — const FVector2D ScreenPos = TextureSpaceToScreenSpace(View, Shape.ConvertShapeSpaceToTextureSpace(Shape.Vertices[VertexIndex]));
565     Объявляет — const float X = ScreenPos.X;
566     Объявляет — const float Y = ScreenPos.Y;
568     Объявляет — const bool bIsVertexSelected = IsGeometrySelected(FShapeVertexPair(ShapeIndex, VertexIndex));
569     Объявляет — const bool bIsVertexLastAdded = IsAddingPolygon() && (AddingPolygonIndex == ShapeIndex) && (VertexIndex == Shape.Vertices.Num() - 1);
570     Объявляет — const bool bNeedHighlightVertex = bIsShapeSelected || bIsVertexSelected || bIsVertexLastAdded;
572     Если (bIsHitTesting)
574       Объявляет — TSharedPtr<FSpriteSelectedVertex> Data = MakeShareable(new FSpriteSelectedVertex(EditorContext, Geometry, ShapeIndex, VertexIndex));
575       Вызывает Canvas.SetHitProxy(new HSpriteSelectableObjectHitProxy(Data))
578     Объявляет — const float VertSize = SpriteEditingConstantsEX::GeometryVertexSize;
579     Вызывает Canvas.DrawTile(ScreenPos.X - VertSize*0.5f, ScreenPos.Y - VertSize*0.5f, VertSize, VertSize, 0.f, 0.f, 1.f, 1.f, bNeedHighlightVertex ? SpriteEditingConstantsEX::GeometrySelectedColor : VertexColor, GWhiteTexture)
581     Если (bIsHitTesting)
583       Вызывает Canvas.SetHitProxy(nullptr)
589 Если (IsAddingPolygon())
592   Объявляет — const FVector2D PotentialVertexScreenPos = TextureSpaceToScreenSpace(View, MousePositionTextureSpace);
594   Объявляет — bool bWillCloseByClicking = false;
595   Если (Geometry.Shapes.IsValidIndex(AddingPolygonIndex))
597     Объявляет — const FSpriteGeometryShape& Shape = Geometry.Shapes[AddingPolygonIndex];
599     Объявляет — const FLinearColor LineColorRaw = Shape.bNegativeWinding ? NegativeGeometryVertexColor : GeometryVertexColor;
600     Объявляет — const FLinearColor LineColorValidity = Shape.IsShapeValid() ? LineColorRaw : FMath::Lerp(LineColorRaw, FLinearColor::Red, 0.8f);
601     Объявляет — const FLinearColor LineColor = FMath::Lerp(LineColorValidity, SpriteEditingConstantsEX::GeometrySelectedColor, 0.2f);
603     Если (Shape.Vertices.Num() > 0)
607       Объявляет — const FVector2D LastScreenPos = TextureSpaceToScreenSpace(View, Shape.ConvertShapeSpaceToTextureSpace(Shape.Vertices[Shape.Vertices.Num() - 1]));
609       Объявляет — FCanvasLineItem LineItem(LastScreenPos, PotentialVertexScreenPos);
610       Вызывает LineItem.SetColor(LineColor)
611       Записывает в LineItem.LineThickness значение SpriteEditingConstantsEX::GeometryBorderLineThickness
612       Вызывает Canvas.DrawItem(LineItem)
616       Если (Shape.Vertices.Num() >= 2)
618         Объявляет — const FVector2D FirstScreenPos = TextureSpaceToScreenSpace(View, Shape.ConvertShapeSpaceToTextureSpace(Shape.Vertices[0]));
620         Объявляет — FCanvasLineItem LineItem(PotentialVertexScreenPos, FirstScreenPos);
621         Вызывает LineItem.SetColor(LineColor)
622         Записывает в LineItem.LineThickness значение SpriteEditingConstantsEX::GeometryBorderLineThickness
623         Вызывает Canvas.DrawItem(LineItem)
626         Записывает в bWillCloseByClicking значение (Shape.Vertices.Num() >= 3) && (FVector2D::Distance(FirstScreenPos, PotentialVertexScreenPos) < SpriteEditingConstantsEX::AddPolygonVertexWeldScreenSpaceDistance)
632   Объявляет — const float VertSize = SpriteEditingConstantsEX::GeometryVertexSize;
633   Вызывает Canvas.DrawTile(PotentialVertexScreenPos.X - VertSize*0.5f, PotentialVertexScreenPos.Y - VertSize*0.5f, VertSize, VertSize, 0.f, 0.f, 1.f, 1.f, SpriteEditingConstantsEX::GeometrySelectedColor, GWhiteTexture)
636   Объявляет — static const FText CloseButton(LOCTEXT("ClosePolygonPrompt", "Close"));
637   Объявляет — static const FText AddButton(LOCTEXT("AddVertexToPolygonPrompt", "+"));
639   Объявляет — const FText PromptText(bWillCloseByClicking ? CloseButton : AddButton);
640   Объявляет — FCanvasTextItem PromptTextItem(FVector2D(PotentialVertexScreenPos.X + VertSize, PotentialVertexScreenPos.Y - VertSize), PromptText, GEngine->GetSmallFont(), FLinearColor::White);
641   Вызывает PromptTextItem.EnableShadow(FLinearColor::Black)
642   Вызывает PromptTextItem.Draw(&Canvas)
```

<a id="sym-25956"></a>

## FSpriteGeometryEditingHelper::AddPointToGeometry

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 646 · function

```
void FSpriteGeometryEditingHelper::AddPointToGeometry(const FVector2D & TextureSpacePoint,const int32 SelectedPolygonIndex)
```

AST · строки 646–720

```
648 Объявляет — FSpriteGeometryCollection& Geometry = GetGeometryChecked();
650 Объявляет — int32 ClosestShapeIndex = INDEX_NONE;
651 Объявляет — int32 ClosestVertexInsertIndex = INDEX_NONE;
652 Объявляет — float ClosestDistanceSquared = MAX_FLT;
654 Объявляет — int32 StartPolygonIndex = 0;
655 Объявляет — int32 EndPolygonIndex = Geometry.Shapes.Num();
656 Если ((SelectedPolygonIndex >= 0) && (SelectedPolygonIndex < Geometry.Shapes.Num()))
658   Записывает в StartPolygonIndex значение SelectedPolygonIndex
659   Записывает в EndPolygonIndex значение SelectedPolygonIndex + 1
663 Цикл — for (int32 PolygonIndex = StartPolygonIndex; PolygonIndex < EndPolygonIndex; ++PolygonIndex)
665   Объявляет — FSpriteGeometryShape& Polygon = Geometry.Shapes[PolygonIndex];
666   Если (Polygon.Vertices.Num() >= 3)
668     Цикл — for (int32 VertexIndex = 0; VertexIndex < Polygon.Vertices.Num(); ++VertexIndex)
670       Объявляет — FVector2D ClosestPoint;
671       Объявляет — const FVector2D LineStart = Polygon.ConvertShapeSpaceToTextureSpace(Polygon.Vertices[VertexIndex]);
672       Объявляет — int32 NextVertexIndex = (VertexIndex + 1) % Polygon.Vertices.Num();
673       Объявляет — const FVector2D LineEnd = Polygon.ConvertShapeSpaceToTextureSpace(Polygon.Vertices[NextVertexIndex]);
674       Если (ClosestPointOnLine(TextureSpacePoint, LineStart, LineEnd, /*out*/ ClosestPoint))
676         Объявляет — const float CurrentDistanceSquared = FVector2D::DistSquared(ClosestPoint, TextureSpacePoint);
677         Если (CurrentDistanceSquared < ClosestDistanceSquared)
679           Записывает в ClosestShapeIndex значение PolygonIndex
680           Записывает в ClosestDistanceSquared значение CurrentDistanceSquared
681           Записывает в ClosestVertexInsertIndex значение NextVertexIndex
686   Иначе
689     Цикл — for (int32 VertexIndex = 0; VertexIndex < Polygon.Vertices.Num(); ++VertexIndex)
691       Объявляет — const FVector2D CurrentVertexTS = Polygon.ConvertShapeSpaceToTextureSpace(Polygon.Vertices[VertexIndex]);
692       Объявляет — const float CurrentDistanceSquared = FVector2D::DistSquared(CurrentVertexTS, TextureSpacePoint);
693       Если (CurrentDistanceSquared < ClosestDistanceSquared)
695         Записывает в ClosestShapeIndex значение PolygonIndex
696         Записывает в ClosestDistanceSquared значение CurrentDistanceSquared
697         Записывает в ClosestVertexInsertIndex значение VertexIndex + 1
703 Если ((ClosestVertexInsertIndex != INDEX_NONE) && (ClosestShapeIndex != INDEX_NONE))
705   Объявляет — FSpriteGeometryShape& Shape = Geometry.Shapes[ClosestShapeIndex];
706   Если (Shape.ShapeType != ESpriteShapeType::Circle)
708     Вызывает EditorContext->BeginTransaction(LOCTEXT("AddPolygonVertexTransaction", "Add Vertex to Polygon"))
709     Вызывает Shape.Vertices.Insert(Shape.ConvertTextureSpaceToShapeSpace(TextureSpacePoint), ClosestVertexInsertIndex)
710     Записывает в Shape.ShapeType значение ESpriteShapeType::Polygon
711     Записывает в Geometry.GeometryType значение ESpritePolygonMode::FullyCustom
712     Вызывает EditorContext->MarkTransactionAsDirty()
713     Вызывает EditorContext->EndTransaction()
716     Вызывает ClearSelectionSet()
717     Вызывает AddPolygonVertexToSelection(ClosestShapeIndex, ClosestVertexInsertIndex)
```

<a id="sym-25957"></a>

## FSpriteGeometryEditingHelper::SelectGeometry

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 722 · function

```
void FSpriteGeometryEditingHelper::SelectGeometry(const FShapeVertexPair & GeometyItem)
```

AST · строки 722–726

```
724 Вызывает SelectedIDSet.Add(GeometyItem)
725 Вызывает EditorContext->InvalidateViewportAndHitProxies()
```

<a id="sym-25958"></a>

## FSpriteGeometryEditingHelper::IsGeometrySelected

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 728 · function

```
bool FSpriteGeometryEditingHelper::IsGeometrySelected(const FShapeVertexPair & GeometyItem) const
```

Возвращает результат SelectedIDSet.Contains с аргументами GeometyItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 728–731

```
730 Возвращает SelectedIDSet.Contains(GeometyItem)
```

<a id="sym-25959"></a>

## FSpriteGeometryEditingHelper::AddShapeToSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 733 · function

```
void FSpriteGeometryEditingHelper::AddShapeToSelection(const int32 ShapeIndex)
```

AST · строки 733–748

```
735 Объявляет — FSpriteGeometryCollection& Geometry = GetGeometryChecked();
736 Если (Geometry.Shapes.IsValidIndex(ShapeIndex))
738   Если (!IsGeometrySelected(FShapeVertexPair(ShapeIndex, INDEX_NONE)))
740     Объявляет — FSpriteGeometryShape& Shape = Geometry.Shapes[ShapeIndex];
742     Объявляет — TSharedPtr<FSpriteSelectedShape> SelectedShape = MakeShareable(new FSpriteSelectedShape(EditorContext, Geometry, ShapeIndex));
744     Вызывает SelectItem(SelectedShape)
745     Вызывает SelectGeometry(FShapeVertexPair(ShapeIndex, INDEX_NONE))
```

<a id="sym-25960"></a>

## FSpriteGeometryEditingHelper::AddPolygonVertexToSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 750 · function

```
void FSpriteGeometryEditingHelper::AddPolygonVertexToSelection(const int32 ShapeIndex,const int32 VertexIndex)
```

AST · строки 750–767

```
752 Объявляет — FSpriteGeometryCollection& Geometry = GetGeometryChecked();
753 Если (Geometry.Shapes.IsValidIndex(ShapeIndex))
755   Объявляет — FSpriteGeometryShape& Shape = Geometry.Shapes[ShapeIndex];
756   Если (Shape.Vertices.IsValidIndex(VertexIndex))
758     Если (!IsGeometrySelected(FShapeVertexPair(ShapeIndex, VertexIndex)))
760       Объявляет — TSharedPtr<FSpriteSelectedVertex> Vertex = MakeShareable(new FSpriteSelectedVertex(EditorContext, Geometry, ShapeIndex, VertexIndex));
762       Вызывает SelectItem(Vertex)
763       Вызывает SelectGeometry(FShapeVertexPair(ShapeIndex, VertexIndex))
```

<a id="sym-25961"></a>

## FSpriteGeometryEditingHelper::AddPolygonEdgeToSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 769 · function

```
void FSpriteGeometryEditingHelper::AddPolygonEdgeToSelection(const int32 ShapeIndex,const int32 FirstVertexIndex)
```

AST · строки 769–780

```
771 Объявляет — FSpriteGeometryCollection& Geometry = GetGeometryChecked();
772 Если (Geometry.Shapes.IsValidIndex(ShapeIndex))
774   Объявляет — FSpriteGeometryShape& Shape = Geometry.Shapes[ShapeIndex];
775   Объявляет — const int32 NextVertexIndex = (FirstVertexIndex + 1) % Shape.Vertices.Num();
777   Вызывает AddPolygonVertexToSelection(ShapeIndex, FirstVertexIndex)
778   Вызывает AddPolygonVertexToSelection(ShapeIndex, NextVertexIndex)
```

<a id="sym-25962"></a>

## FSpriteGeometryEditingHelper::SetShowNormals

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 782 · function

```
void FSpriteGeometryEditingHelper::SetShowNormals(bool bShouldShowNormals)
```

AST · строки 782–786

```
784 Записывает в bShowNormals значение bShouldShowNormals
785 Вызывает EditorContext->InvalidateViewportAndHitProxies()
```

<a id="sym-25963"></a>

## FSpriteGeometryEditingHelper::ToggleShowNormals

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 788 · function

```
void FSpriteGeometryEditingHelper::ToggleShowNormals()
```

Передаёт управление SetShowNormals с аргументами !bShowNormals. Сам вызов записан как отдельная инструкция.

AST · строки 788–791

```
790 Вызывает SetShowNormals(!bShowNormals)
```

<a id="sym-25964"></a>

## FSpriteGeometryEditingHelper::SetGeometryBeingEdited

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 793 · function

```
void FSpriteGeometryEditingHelper::SetGeometryBeingEdited(FSpriteGeometryCollection * NewGeometryBeingEdited,bool bInAllowCircles,bool bInAllowSubtractivePolygons)
```

AST · строки 793–799

```
795 Вызывает ClearSelectionSet()
796 Записывает в GeometryBeingEdited значение NewGeometryBeingEdited
797 Записывает в bAllowCircles значение bInAllowCircles
798 Записывает в bAllowSubtractivePolygons значение bInAllowSubtractivePolygons
```

<a id="sym-25965"></a>

## FSpriteGeometryEditingHelper::GetGeometryBeingEdited

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 801 · function

```
FSpriteGeometryCollection * FSpriteGeometryEditingHelper::GetGeometryBeingEdited() const
```

AST · строки 801–804

```
803 Возвращает GeometryBeingEdited
```

<a id="sym-25966"></a>

## FSpriteGeometryEditingHelper::AddNewCircleShape

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 806 · function

```
void FSpriteGeometryEditingHelper::AddNewCircleShape(const FVector2D & CircleLocation,float Radius)
```

AST · строки 806–822

```
808 Объявляет — FSpriteGeometryCollection& Geometry = GetGeometryChecked();
809 Вызывает EditorContext->BeginTransaction(LOCTEXT("AddCircleShapeTransaction", "Add Circle Shape"))
812 Объявляет — const FVector2D CircleSize2D(Radius*2.0f, Radius*2.0f);
813 Вызывает Geometry.AddCircleShape(CircleLocation, CircleSize2D)
814 Записывает в Geometry.GeometryType значение ESpritePolygonMode::FullyCustom
817 Вызывает ClearSelectionSet()
818 Вызывает AddShapeToSelection(Geometry.Shapes.Num() - 1)
820 Вызывает EditorContext->MarkTransactionAsDirty()
821 Вызывает EditorContext->EndTransaction()
```

<a id="sym-25967"></a>

## FSpriteGeometryEditingHelper::AddNewBoxShape

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 824 · function

```
void FSpriteGeometryEditingHelper::AddNewBoxShape(const FVector2D & BoxLocation,const FVector2D & BoxSize)
```

AST · строки 824–839

```
826 Объявляет — FSpriteGeometryCollection& Geometry = GetGeometryChecked();
827 Вызывает EditorContext->BeginTransaction(LOCTEXT("AddBoxShapeTransaction", "Add Box Shape"))
830 Вызывает Geometry.AddRectangleShape(BoxLocation, BoxSize)
831 Записывает в Geometry.GeometryType значение ESpritePolygonMode::FullyCustom
834 Вызывает ClearSelectionSet()
835 Вызывает AddShapeToSelection(Geometry.Shapes.Num() - 1)
837 Вызывает EditorContext->MarkTransactionAsDirty()
838 Вызывает EditorContext->EndTransaction()
```

<a id="sym-25968"></a>

## FSpriteGeometryEditingHelper::ResetAddPolygonMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 841 · function

```
void FSpriteGeometryEditingHelper::ResetAddPolygonMode()
```

AST · строки 841–852

```
843 Если (bIsAddingPolygon)
845   Записывает в bIsAddingPolygon значение false
846   Если (AddingPolygonIndex != INDEX_NONE)
848     Вызывает ClearSelectionSet()
849     Вызывает AddShapeToSelection(AddingPolygonIndex)
```

<a id="sym-25969"></a>

## FSpriteGeometryEditingHelper::ToggleAddPolygonMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 854 · function

```
void FSpriteGeometryEditingHelper::ToggleAddPolygonMode()
```

AST · строки 854–868

```
856 Если (IsAddingPolygon())
858   Вызывает ResetAddPolygonMode()
860 Иначе
862   Вызывает ClearSelectionSet()
864   Записывает в bIsAddingPolygon значение true
865   Записывает в AddingPolygonIndex значение INDEX_NONE
866   Вызывает EditorContext->InvalidateViewportAndHitProxies()
```

<a id="sym-25970"></a>

## FSpriteGeometryEditingHelper::AbandonAddPolygonMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 870 · function

```
void FSpriteGeometryEditingHelper::AbandonAddPolygonMode()
```

AST · строки 870–887

```
872 Вызывает check(bIsAddingPolygon)
874 Объявляет — FSpriteGeometryCollection& Geometry = GetGeometryChecked();
876 Если ((AddingPolygonIndex != INDEX_NONE) && Geometry.Shapes.IsValidIndex(AddingPolygonIndex))
878   Вызывает EditorContext->BeginTransaction(LOCTEXT("DeletePolygonTransaction", "Delete Polygon"))
880   Вызывает Geometry.Shapes.RemoveAt(AddingPolygonIndex)
882   Вызывает EditorContext->MarkTransactionAsDirty()
883   Вызывает EditorContext->EndTransaction()
886 Вызывает ResetAddPolygonMode()
```

<a id="sym-25971"></a>

## FSpriteGeometryEditingHelper::SnapAllVerticesToPixelGrid

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 889 · function

```
void FSpriteGeometryEditingHelper::SnapAllVerticesToPixelGrid()
```

AST · строки 889–926

```
891 Объявляет — FSpriteGeometryCollection& Geometry = GetGeometryChecked();
893 Вызывает EditorContext->BeginTransaction(LOCTEXT("SnapAllVertsToPixelGridTransaction", "Snap All Verts to Pixel Grid"))
895 Перебор — for (FSpriteGeometryShape& Shape : Geometry.Shapes)
897   Вызывает EditorContext->MarkTransactionAsDirty()
899   Записывает в Shape.BoxPosition.X значение FMath::RoundToInt(Shape.BoxPosition.X)
900   Записывает в Shape.BoxPosition.Y значение FMath::RoundToInt(Shape.BoxPosition.Y)
902   Если ((Shape.ShapeType == ESpriteShapeType::Box) || (Shape.ShapeType == ESpriteShapeType::Circle))
905     Объявляет — const FVector2D OldHalfSize = Shape.BoxSize * 0.5f;
906     Объявляет — FVector2D TopLeft = Shape.BoxPosition - OldHalfSize;
907     Объявляет — FVector2D BottomRight = Shape.BoxPosition + OldHalfSize;
908     Записывает в TopLeft.X значение FMath::RoundToInt(TopLeft.X)
909     Записывает в TopLeft.Y значение FMath::RoundToInt(TopLeft.Y)
910     Записывает в BottomRight.X значение FMath::RoundToInt(BottomRight.X)
911     Записывает в BottomRight.Y значение FMath::RoundToInt(BottomRight.Y)
912     Записывает в Shape.BoxPosition значение (TopLeft + BottomRight) * 0.5f
913     Записывает в Shape.BoxSize значение BottomRight - TopLeft
916   Перебор — for (FVector2D& Vertex : Shape.Vertices)
918     Объявляет — FVector2D TextureSpaceVertex = Shape.ConvertShapeSpaceToTextureSpace(Vertex);
919     Записывает в TextureSpaceVertex.X значение FMath::RoundToInt(TextureSpaceVertex.X)
920     Записывает в TextureSpaceVertex.Y значение FMath::RoundToInt(TextureSpaceVertex.Y)
921     Записывает в Vertex значение Shape.ConvertTextureSpaceToShapeSpace(TextureSpaceVertex)
925 Вызывает EditorContext->EndTransaction()
```

<a id="sym-25972"></a>

## FSpriteGeometryEditingHelper::HandleAddPolygonClick

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 928 · function

```
void FSpriteGeometryEditingHelper::HandleAddPolygonClick(const FVector2D & TexturePoint,bool bWantsSubtractive,const FSceneView & View,EInputEvent Event)
```

AST · строки 928–1028

```
930 Объявляет — FSpriteGeometryCollection& Geometry = GetGeometryChecked();
933 Объявляет — bool bCloseShape = false;
934 Объявляет — bool bAddVertex = Event == IE_Pressed;
937 Если ((AddingPolygonIndex != INDEX_NONE) && Geometry.Shapes.IsValidIndex(AddingPolygonIndex))
939   Объявляет — const FSpriteGeometryShape& Shape = Geometry.Shapes[AddingPolygonIndex];
942   Если (Shape.Vertices.Num() >= 3)
944     Если (Event == IE_DoubleClick)
947       Записывает в bCloseShape значение true
949     Иначе
949       Если (Event == IE_Pressed)
952         Объявляет — const FVector2D ClickScreenPos = TextureSpaceToScreenSpace(View, TexturePoint);
953         Объявляет — const FVector2D StartingScreenPos = TextureSpaceToScreenSpace(View, Shape.ConvertShapeSpaceToTextureSpace(Shape.Vertices[0]));
954         Записывает в bCloseShape значение FVector2D::Distance(StartingScreenPos, ClickScreenPos) < SpriteEditingConstantsEX::AddPolygonVertexWeldScreenSpaceDistance
959   Если (bCloseShape)
961     Записывает в bAddVertex значение false
965   Если (bAddVertex)
967     Перебор — for (const FVector2D& ExistingShapeSpaceVertex : Shape.Vertices)
969       Объявляет — const FVector2D ExistingTextureSpaceVertex = Shape.ConvertShapeSpaceToTextureSpace(ExistingShapeSpaceVertex);
970       Объявляет — const float DistanceToExisting = FVector2D::Distance(ExistingTextureSpaceVertex, TexturePoint);
971       Если (DistanceToExisting < 0.25f)
973         Записывает в bAddVertex значение false
974         Выходит из ближайшего цикла или switch — break;
980 Если (bCloseShape)
982   Вызывает ResetAddPolygonMode()
984 Иначе
984   Если (bAddVertex)
986     Вызывает EditorContext->BeginTransaction(LOCTEXT("AddPolygonVertexTransaction", "Add Vertex to Polygon"))
988     Если (AddingPolygonIndex == INDEX_NONE)
990       Объявляет — FSpriteGeometryShape NewPolygon;
991       Записывает в NewPolygon.ShapeType значение ESpriteShapeType::Polygon
992       Записывает в NewPolygon.bNegativeWinding значение CanAddSubtractivePolygon() && bWantsSubtractive
994       Вызывает Geometry.Shapes.Add(NewPolygon)
995       Записывает в AddingPolygonIndex значение Geometry.Shapes.Num() - 1
998     Если (Geometry.Shapes.IsValidIndex(AddingPolygonIndex))
1000       Объявляет — FSpriteGeometryShape& Shape = Geometry.Shapes[AddingPolygonIndex];
1001       Записывает в Shape.ShapeType значение ESpriteShapeType::Polygon
1002       Вызывает Shape.Vertices.Add(Shape.ConvertTextureSpaceToShapeSpace(TexturePoint))
1006       Если (Shape.Vertices.Num() == 3)
1008         Объявляет — FVector2D& A = Shape.Vertices[0];
1009         Объявляет — FVector2D& B = Shape.Vertices[1];
1010         Объявляет — FVector2D& C = Shape.Vertices[2];
1012         Если (FVector2D::CrossProduct(B - A, C - A) < 0.0f)
1014           Вызывает Swap(B, C)
1018     Иначе
1020       Вызывает ResetAddPolygonMode()
1023     Записывает в Geometry.GeometryType значение ESpritePolygonMode::FullyCustom
1025     Вызывает EditorContext->MarkTransactionAsDirty()
1026     Вызывает EditorContext->EndTransaction()
```

<a id="sym-25973"></a>

## FSpriteGeometryEditingHelper::DeleteLastVertexFromAddPolygonMode

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 1030 · function

```
void FSpriteGeometryEditingHelper::DeleteLastVertexFromAddPolygonMode()
```

AST · строки 1030–1058

```
1032 Вызывает check(bIsAddingPolygon)
1034 Объявляет — FSpriteGeometryCollection& Geometry = GetGeometryChecked();
1036 Если ((AddingPolygonIndex != INDEX_NONE) && Geometry.Shapes.IsValidIndex(AddingPolygonIndex))
1038   Вызывает EditorContext->BeginTransaction(LOCTEXT("DeleteLastAddedPointTransaction", "Delete last added point"))
1040   Объявляет — FSpriteGeometryShape& Shape = Geometry.Shapes[AddingPolygonIndex];
1041   Если (Shape.Vertices.Num() > 0)
1043     Вызывает Shape.Vertices.Pop()
1045   Иначе
1047     Вызывает Geometry.Shapes.RemoveAt(AddingPolygonIndex)
1048     Записывает в AddingPolygonIndex значение INDEX_NONE
1051   Вызывает EditorContext->MarkTransactionAsDirty()
1052   Вызывает EditorContext->EndTransaction()
1054 Иначе
1056   Вызывает ResetAddPolygonMode()
```

<a id="sym-25974"></a>

## FSpriteGeometryEditingHelper::ClosestPointOnLine

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 1060 · function

```
bool FSpriteGeometryEditingHelper::ClosestPointOnLine(const FVector2D & Point,const FVector2D & LineStart,const FVector2D & LineEnd,FVector2D & OutClosestPoint)
```

AST · строки 1060–1078

```
1062 Объявляет — const FVector2D DL = LineEnd - LineStart;
1063 Объявляет — const FVector2D DP = Point - LineStart;
1064 Объявляет — const float DotL = FVector2D::DotProduct(DP, DL);
1065 Объявляет — const float DotP = FVector2D::DotProduct(DL, DL);
1066 Если (DotP > 0.0001f)
1068   Объявляет — float T = DotL / DotP;
1069   Если ((T >= -0.0001f) && (T <= 1.0001f))
1071     Записывает в T значение FMath::Clamp(T, 0.0f, 1.0f)
1072     Записывает в OutClosestPoint значение LineStart + T * DL
1073     Возвращает true
1077 Возвращает false
```

<a id="sym-25975"></a>

## FSpriteGeometryEditingHelper::DeleteVertexInPolygonInternal

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 1080 · function

```
bool FSpriteGeometryEditingHelper::DeleteVertexInPolygonInternal(FSpriteGeometryCollection & Geometry,const int32 ShapeIndex,const int32 VertexIndex)
```

AST · строки 1080–1100

```
1082 Если (Geometry.Shapes.IsValidIndex(ShapeIndex))
1084   Объявляет — FSpriteGeometryShape& Shape = Geometry.Shapes[ShapeIndex];
1085   Если (Shape.Vertices.IsValidIndex(VertexIndex))
1087     Записывает в Geometry.GeometryType значение ESpritePolygonMode::FullyCustom
1088     Записывает в Shape.ShapeType значение ESpriteShapeType::Polygon
1089     Вызывает Shape.Vertices.RemoveAt(VertexIndex)
1091     Если (Shape.Vertices.Num() == 0)
1094       Возвращает true
1099 Возвращает false
```

<a id="sym-25976"></a>

## FSpriteGeometryEditingHelper::TextureSpaceToScreenSpace

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.cpp, строка 1103 · function

```
FVector2D FSpriteGeometryEditingHelper::TextureSpaceToScreenSpace(const FSceneView & View,const FVector2D & SourcePoint) const
```

AST · строки 1103–1110

```
1105 Объявляет — const FVector WorldSpacePoint = EditorContext->TextureSpaceToWorldSpace(SourcePoint);
1107 Объявляет — FVector2D PixelLocation;
1108 Вызывает View.WorldToPixel(WorldSpacePoint, /*out*/ PixelLocation)
1109 Возвращает PixelLocation
```

<a id="sym-25977"></a>

## FShapeVertexPair::FShapeVertexPair

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 28 · function

```
FShapeVertexPair::FShapeVertexPair()
```

AST · строки 28–32

```
29 Инициализирует — : ShapeIndex(INDEX_NONE) , VertexIndex(INDEX_NONE)
31 Пустое тело функции.
```

<a id="sym-25978"></a>

## FShapeVertexPair::FShapeVertexPair

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 34 · function

```
FShapeVertexPair::FShapeVertexPair(int32 InShapeIndex,int32 InVertexIndex)
```

AST · строки 34–38

```
35 Инициализирует — : ShapeIndex(InShapeIndex) , VertexIndex(InVertexIndex)
37 Пустое тело функции.
```

<a id="sym-25979"></a>

## operator ==

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 41 · function

```
bool operator ==(const FShapeVertexPair & A,const FShapeVertexPair & B)
```

AST · строки 41–44

```
43 Возвращает (A.ShapeIndex == B.ShapeIndex) && (A.VertexIndex == B.VertexIndex)
```

<a id="sym-25980"></a>

## GetTypeHash

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 46 · function

```
uint32 GetTypeHash(const FShapeVertexPair & Item)
```

AST · строки 46–49

```
48 Возвращает Item.VertexIndex + (Item.ShapeIndex * 311)
```

<a id="sym-25981"></a>

## FSpriteSelectionHelper::HasAnySelectedItems

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 57 · function

```
bool FSpriteSelectionHelper::HasAnySelectedItems() const
```

AST · строки 57–60

```
59 Возвращает SelectedItemSet.Num() > 0
```

<a id="sym-25982"></a>

## FSpriteSelectionHelper::GetSelectionSet

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 62 · function

```
const TSet<TSharedPtr<FSelectedItem>> & FSpriteSelectionHelper::GetSelectionSet() const
```

Границы Ctags · строки 62–65

```
64 Возвращает SelectedItemSet
```

<a id="sym-25983"></a>

## FSpriteSelectionHelper::SelectItem

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 67 · prototype

```
void FSpriteSelectionHelper::SelectItem(TSharedPtr<FSelectedItem> NewItem)
```

[Разбор связанной реализации](symbols-0026.md#sym-25937)

<a id="sym-25984"></a>

## FSpriteSelectionHelper::ClearSelectionSet

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 69 · prototype

```
void FSpriteSelectionHelper::ClearSelectionSet()
```

[Разбор связанной реализации](symbols-0026.md#sym-25936)

<a id="sym-25985"></a>

## FSpriteSelectionHelper::CanDeleteSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 71 · prototype

```
bool FSpriteSelectionHelper::CanDeleteSelection() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25938)

<a id="sym-25986"></a>

## FSpriteSelectionHelper::~FSpriteSelectionHelper

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 73 · prototype

```
FSpriteSelectionHelper::~FSpriteSelectionHelper()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-25987"></a>

## FSpriteGeometryEditingHelper::FSpriteGeometryEditingHelper

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 86 · prototype

```
FSpriteGeometryEditingHelper::FSpriteGeometryEditingHelper(class ISpriteSelectionContext * InEditorContext)
```

[Разбор связанной реализации](symbols-0026.md#sym-25946)

<a id="sym-25988"></a>

## FSpriteGeometryEditingHelper::ClearSelectionSet

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 89 · prototype

```
void FSpriteGeometryEditingHelper::ClearSelectionSet()
```

[Разбор связанной реализации](symbols-0026.md#sym-25947)

Комментарий исходника

```
FSpriteSelectionHelper interface
```

<a id="sym-25989"></a>

## FSpriteGeometryEditingHelper::AddReferencedObjects

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 93 · prototype

```
void FSpriteGeometryEditingHelper::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0026.md#sym-25951)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-25990"></a>

## FSpriteGeometryEditingHelper::GetReferencerName

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 94 · function

```
FString FSpriteGeometryEditingHelper::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FSpriteGeometryEditingHelper". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает TEXT("FSpriteGeometryEditingHelper")
```

<a id="sym-25991"></a>

## FSpriteGeometryEditingHelper::DeleteSelectedItems

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 100 · prototype

```
void FSpriteGeometryEditingHelper::DeleteSelectedItems()
```

[Разбор связанной реализации](symbols-0026.md#sym-25948)

<a id="sym-25992"></a>

## FSpriteGeometryEditingHelper::SetEditorContext

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 101 · prototype

```
void FSpriteGeometryEditingHelper::SetEditorContext(class ISpriteSelectionContext * InNewEditorContext)
```

[Разбор связанной реализации](symbols-0026.md#sym-25952)

<a id="sym-25993"></a>

## FSpriteGeometryEditingHelper::GetEditorContext

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 102 · prototype

```
class:ISpriteSelectionContext * FSpriteGeometryEditingHelper::GetEditorContext() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25953)

<a id="sym-25994"></a>

## FSpriteGeometryEditingHelper::DrawGeometry

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 104 · prototype

```
void FSpriteGeometryEditingHelper::DrawGeometry(const FSceneView & View,FPrimitiveDrawInterface & PDI,const FLinearColor & GeometryVertexColor,const FLinearColor & NegativeGeometryVertexColor)
```

[Разбор связанной реализации](symbols-0026.md#sym-25954)

<a id="sym-25995"></a>

## FSpriteGeometryEditingHelper::DrawGeometry_CanvasPass

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 105 · prototype

```
void FSpriteGeometryEditingHelper::DrawGeometry_CanvasPass(FViewport & InViewport,const FSceneView & View,FCanvas & Canvas,int32 & YPos,const FLinearColor & GeometryVertexColor,const FLinearColor & NegativeGeometryVertexColor)
```

[Разбор связанной реализации](symbols-0026.md#sym-25955)

<a id="sym-25996"></a>

## FSpriteGeometryEditingHelper::AddPointToGeometry

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 109 · prototype

```
void FSpriteGeometryEditingHelper::AddPointToGeometry(const FVector2D & TextureSpacePoint,const int32 SelectedPolygonIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0026.md#sym-25956)

Комментарий исходника

```
Adds a point to the currently edited index
If SelectedPolygonIndex is set, only that polygon is considered
```

<a id="sym-25997"></a>

## FSpriteGeometryEditingHelper::SelectGeometry

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 111 · prototype

```
void FSpriteGeometryEditingHelper::SelectGeometry(const FShapeVertexPair & GeometyItem)
```

[Разбор связанной реализации](symbols-0026.md#sym-25957)

<a id="sym-25998"></a>

## FSpriteGeometryEditingHelper::IsGeometrySelected

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 112 · prototype

```
bool FSpriteGeometryEditingHelper::IsGeometrySelected(const FShapeVertexPair & GeometyItem) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25958)

<a id="sym-25999"></a>

## FSpriteGeometryEditingHelper::AddShapeToSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 115 · prototype

```
void FSpriteGeometryEditingHelper::AddShapeToSelection(const int32 ShapeIndex)
```

[Разбор связанной реализации](symbols-0026.md#sym-25959)

<a id="sym-26000"></a>

## FSpriteGeometryEditingHelper::AddPolygonVertexToSelection

Plugins/2D/Paper2D/Source/Paper2DEditor/Private/PaperEditorShared/SpriteGeometryEditing.h, строка 116 · prototype

```
void FSpriteGeometryEditingHelper::AddPolygonVertexToSelection(const int32 ShapeIndex,const int32 VertexIndex)
```

[Разбор связанной реализации](symbols-0026.md#sym-25960)

