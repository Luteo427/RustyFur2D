# Записи 172001–173000

[По модулям](README.md) · [Предыдущий том](symbols-0172.md) · [Следующий том](symbols-0174.md)

<a id="sym-172001"></a>

## UGeomModifier_Pen::OnApply

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 1287 · function

```
bool UGeomModifier_Pen::OnApply()
```

AST · строки 1287–1293

```
1289 Вызывает Apply()
1291 Записывает в bPendingPivotOffsetUpdate значение true
1292 Возвращает true
```

<a id="sym-172002"></a>

## UGeomModifier_Pen::Apply

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 1295 · function

```
void UGeomModifier_Pen::Apply()
```

AST · строки 1295–1512

```
1297 Если ( ShapeVertices.Num() > 2 )
1299   Объявляет — FEdModeGeometry* GeomMode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
1300   Объявляет — ABrush* ResultingBrush = GeomMode->GetWorld()->GetDefaultBrush();
1301   Объявляет — ABrush* BuilderBrush = GeomMode->GetWorld()->GetDefaultBrush();
1306   Цикл — for( int32 v = 0 ; v < ShapeVertices.Num() ; ++v )
1308     Объявляет — FVector* vtx = &ShapeVertices[v];
1310     Выбор ветви — switch( GLastKeyLevelEditingViewportClient->ViewportType )
1312       Ветка LVT_OrthoXY
1313         Записывает в vtx->Z значение BuilderBrush->GetActorLocation().Z
1314         Выходит из ближайшего цикла или switch — break;
1316       Ветка LVT_OrthoXZ
1317         Записывает в vtx->Y значение BuilderBrush->GetActorLocation().Y
1318         Выходит из ближайшего цикла или switch — break;
1320       Ветка LVT_OrthoYZ
1321         Записывает в vtx->X значение BuilderBrush->GetActorLocation().X
1322         Выходит из ближайшего цикла или switch — break;
1327   Объявляет — FBox WorldBounds(ShapeVertices.GetData(), ShapeVertices.Num());
1328   Объявляет — FVector BaseLocation = WorldBounds.GetCenter();
1331   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "BrushSet", "Brush Set") );
1334   Если ( bCreateBrushShape )
1337     Записывает в ResultingBrush значение BuilderBrush->GetWorld()->SpawnActor<ABrushShape>(BaseLocation, FRotator::ZeroRotator)
1339     Вызывает ResultingBrush->PreEditChange(NULL)
1341     Вызывает FBSPOps::csgCopyBrush( ResultingBrush, BuilderBrush, PF_DefaultFlags, BuilderBrush->GetFlags(), true, true, true )
1342     Вызывает ResultingBrush->PostEditChange()
1345   Иначе
1347     Записывает в ResultingBrush значение FBSPOps::csgAddOperation( BuilderBrush, PF_DefaultFlags, Brush_Add )
1348     Если (ResultingBrush == nullptr)
1350       Завершает вызов без значения
1353     Если (ResultingBrush->GetBrushBuilder())
1355       Вызывает FActorLabelUtilities::SetActorLabelUnique(ResultingBrush, FText::Format(NSLOCTEXT("BSPBrushOps", "BrushName", "{0} Brush"), FText::FromString(ResultingBrush->GetBrushBuilder()->GetClass()->GetDescription())).ToString())
1360   Вызывает FlushRenderingCommands()
1362   Вызывает ResultingBrush->SetActorLocation(BaseLocation, false)
1363   Вызывает ResultingBrush->SetPivotOffset(FVector::ZeroVector)
1364   Вызывает ResultingBrush->SetFlags( RF_Transactional )
1365   Вызывает ResultingBrush->Brush->Polys->Element.Empty()
1368   Вызывает ResultingBrush->SetHidden(false)
1369   Записывает в ResultingBrush->bHiddenEdLayer значение false
1370   Вызывает ResultingBrush->SetIsTemporarilyHiddenInEditor( false )
1372   Объявляет — FPoly Poly;
1373   Вызывает Poly.Init()
1374   Записывает в Poly.Base значение (FVector3f)BaseLocation
1376   Цикл — for( int32 v = 0 ; v < ShapeVertices.Num() ; ++v )
1378     Операция — new(Poly.Vertices) FVector3f( ShapeVertices[v] - BaseLocation )
1381   Если ( Poly.Finalize( ResultingBrush, 1 ) == 0 )
1385     Объявляет — TArray<FPoly> Triangles;
1386     Вызывает Poly.Triangulate( ResultingBrush, Triangles )
1388     Объявляет — TArray<FPoly> Polygons = Triangles;
1392     Если ( bCreateConvexPolygons )
1394       Вызывает FPoly::OptimizeIntoConvexPolys( ResultingBrush, Polygons )
1400     Если ( !bCreateBrushShape && bAutoExtrude && ExtrudeDepth > 0 )
1403       Объявляет — FVector HalfDelta;
1407       Цикл — for( int32 p = 0 ; p < Polygons.Num() ; ++p )
1409         Объявляет — FPoly poly = Polygons[p];
1411         Если (p == 0)
1413           Записывает в HalfDelta значение 0.5f * (FVector)poly.Normal * ExtrudeDepth
1416         Если ( poly.Finalize( ResultingBrush, 0 ) == 0 )
1418           Цикл — for( int32 v = 0 ; v < poly.Vertices.Num() ; ++v )
1421             Объявляет — FVector3f* vtx = &poly.Vertices[v];
1422             Обновляет *vtx операцией += с (FVector3f)HalfDelta
1425           Операция — new(ResultingBrush->Brush->Polys->Element)FPoly( poly )
1428         Вызывает poly.Reverse()
1430         Если ( poly.Finalize( ResultingBrush, 0 ) == 0 )
1432           Цикл — for( int32 v = 0 ; v < poly.Vertices.Num() ; ++v )
1434             Объявляет — FVector3f* vtx = &poly.Vertices[v];
1435             Обновляет *vtx операцией -= с 2.0f * (FVector3f)HalfDelta
1438           Операция — new(ResultingBrush->Brush->Polys->Element)FPoly( poly )
1444       Если ( Polygons.Num() > 0 )
1446         Цикл — for( int32 v = 0 ; v < ShapeVertices.Num() ; ++v )
1448           Объявляет — FVector vtx0 = ShapeVertices[v] + HalfDelta;
1449           Объявляет — FVector vtx1 = ShapeVertices[(v+1)%ShapeVertices.Num()] + HalfDelta;
1450           Объявляет — FVector vtx2 = vtx1 - 2.0f * HalfDelta;
1451           Объявляет — FVector vtx3 = vtx0 - 2.0f * HalfDelta;
1453           Объявляет — FPoly SidePoly;
1454           Вызывает SidePoly.Init()
1456           Вызывает SidePoly.Vertices.Add( FVector3f(vtx1 - BaseLocation) )
1457           Вызывает SidePoly.Vertices.Add( FVector3f(vtx0 - BaseLocation) )
1458           Вызывает SidePoly.Vertices.Add( FVector3f(vtx3 - BaseLocation) )
1459           Вызывает SidePoly.Vertices.Add( FVector3f(vtx2 - BaseLocation) )
1461           Если ( SidePoly.Finalize( ResultingBrush, 1 ) == 0 )
1463             Операция — new(ResultingBrush->Brush->Polys->Element)FPoly( SidePoly )
1468     Иначе
1471       Цикл — for( int32 p = 0 ; p < Polygons.Num() ; ++p )
1473         Если ( Polygons[p].Finalize( ResultingBrush, 0 ) == 0 )
1475           Операция — new(ResultingBrush->Brush->Polys->Element)FPoly(Polygons[p])
1483   Вызывает ResultingBrush->Brush->BuildBound()
1485   Вызывает ResultingBrush->ReregisterAllComponents()
1487   Вызывает ShapeVertices.Empty()
1489   Объявляет — FEdModeGeometry* mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
1491   Вызывает mode->FinalizeSourceData()
1492   Вызывает mode->GetFromSource()
1494   Вызывает GEditor->SelectNone( true, true )
1495   Вызывает GEditor->SelectActor( ResultingBrush, true, true )
1504   Вызывает ABrush::SetNeedRebuild(ResultingBrush->GetLevel())
1506   Вызывает FBSPOps::RebuildBrush( ResultingBrush->Brush )
1508   Вызывает GEditor->RebuildAlteredBSP()
1510   Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-172003"></a>

## DoLineSegmentsIntersect

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 1543 · function

```
bool DoLineSegmentsIntersect(const FVector2D & Segment1Start,const FVector2D & Segment1End,const FVector2D & Segment2Start,const FVector2D & Segment2End)
```

AST · строки 1543–1561

```
1545 Объявляет — const FVector2D Segment1Dir = Segment1End - Segment1Start;
1546 Объявляет — const FVector2D Segment2Dir = Segment2End - Segment2Start;
1548 Объявляет — const double Determinant = FVector2D::CrossProduct(Segment1Dir, Segment2Dir);
1549 Если (!FMath::IsNearlyZero(Determinant))
1551   Объявляет — const FVector2D SegmentStartDelta = Segment2Start - Segment1Start;
1552   Объявляет — const double OneOverDet = 1.0 / Determinant;
1553   Объявляет — const double Seg1Intersection = FVector2D::CrossProduct(SegmentStartDelta, Segment2Dir) * OneOverDet;
1554   Объявляет — const double Seg2Intersection = FVector2D::CrossProduct(SegmentStartDelta, Segment1Dir) * OneOverDet;
1556   Объявляет — const double Epsilon = 1/128.0f;
1557   Возвращает (Seg1Intersection > Epsilon && Seg1Intersection < 1.0 - Epsilon && Seg2Intersection > Epsilon && Seg2Intersection < 1.0 - Epsilon)
1560 Возвращает false
```

<a id="sym-172004"></a>

## DoesFinalLineIntersectWithShape

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 1570 · function

```
bool DoesFinalLineIntersectWithShape(const TArray<FVector> & Vertices,const FVector & EndVertex)
```

AST · строки 1570–1641

```
1573 Если (Vertices.Num() < 2)
1575   Возвращает false
1582 Объявляет — const FVector& Segment1Start = Vertices[Vertices.Num() - 1];
1583 Объявляет — const FVector& Segment1End = EndVertex;
1585 Объявляет — const FVector Segment1Dir = Segment1End - Segment1Start;
1586 Объявляет — const double Segment1Len = Segment1Dir.Size();
1587 Если (FMath::IsNearlyZero(Segment1Len))
1590   Возвращает false
1594 Объявляет — const FVector ProjectedXAxis = Segment1Dir / Segment1Len;
1596 Цикл — for (int32 Index = 0; Index < Vertices.Num() - 1; Index++)
1599   Объявляет — const FVector& Segment2Start = Vertices[Index];
1600   Объявляет — const FVector& Segment2End = Vertices[Index + 1];
1601   Объявляет — const FVector Segment2Dir = Segment2End - Segment2Start;
1603   Объявляет — const FVector SegmentStartDelta = Segment2Start - Segment1Start;
1606   Объявляет — FVector PlaneNormal = FVector::CrossProduct(Segment1Dir, Segment2Dir);
1609   Объявляет — const bool bIsCoplanar = FMath::IsNearlyZero(FVector::DotProduct(SegmentStartDelta, PlaneNormal));
1610   Если (!bIsCoplanar)
1613     Возвращает false
1618   Объявляет — const bool bParallel = (FMath::IsNearlyZero(PlaneNormal.SizeSquared()));
1619   Если (bParallel)
1621     Записывает в PlaneNormal значение FVector::CrossProduct(Segment1Dir, SegmentStartDelta)
1625   Объявляет — const FVector ProjectedYAxis = FVector::CrossProduct(PlaneNormal.GetSafeNormal(), ProjectedXAxis);
1628   Объявляет — const FVector2D ProjectedSegment1Start(0.0, 0.0);
1629   Объявляет — const FVector2D ProjectedSegment1End(Segment1Len, 0.0);
1630   Объявляет — const FVector2D ProjectedSegment2Start(FVector::DotProduct(ProjectedXAxis, SegmentStartDelta), FVector::DotProduct(ProjectedYAxis, SegmentStartDelta));
1631   Объявляет — const FVector2D ProjectedSegment2End(FVector::DotProduct(ProjectedXAxis, Segment2End - Segment1Start), FVector::DotProduct(ProjectedYAxis, Segment2End - Segment1Start));
1634   Если (DoLineSegmentsIntersect(ProjectedSegment1Start, ProjectedSegment1End, ProjectedSegment2Start, ProjectedSegment2End))
1636     Возвращает true
1640 Возвращает false
```

<a id="sym-172005"></a>

## UGeomModifier_Pen::InputKey

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 1647 · function

```
bool UGeomModifier_Pen::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

AST · строки 1647–1711

```
1649 Объявляет — bool bResult = false;
1650 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1651   Если ( ViewportClient->IsOrtho() && Event == IE_Pressed )
1653     Объявляет — const bool bCtrlDown = Viewport->KeyState(EKeys::LeftControl) || Viewport->KeyState(EKeys::RightControl);
1654     Объявляет — const bool bShiftDown = Viewport->KeyState(EKeys::LeftShift) || Viewport->KeyState(EKeys::RightShift);
1655     Объявляет — const bool bAltDown = Viewport->KeyState(EKeys::LeftAlt) || Viewport->KeyState(EKeys::RightAlt);
1659     Если ( (bCtrlDown && !bShiftDown && !bAltDown && Key == EKeys::RightMouseButton) || Key == EKeys::SpaceBar )
1662       Если ( ShapeVertices.Num() && ViewportClient != UsingViewportClient )
1664         Вызывает FMessageDialog::Open( EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "GeomModifierPen_Warning_AddingVertexInWrongViewport", "Vertices can only be added to one viewport at a time." ) )
1665         Возвращает true
1667       Если ( ShapeVertices.Num() && MouseWorldSpacePos.Equals( ShapeVertices[0] ) )
1669         Если (!DoesFinalLineIntersectWithShape(ShapeVertices, ShapeVertices[0]))
1671           Вызывает Apply()
1672           Записывает в bResult значение true
1675       Иначе
1677         Если (!DoesFinalLineIntersectWithShape(ShapeVertices, MouseWorldSpacePos))
1679           Записывает в UsingViewportClient значение ViewportClient
1680           Вызывает ShapeVertices.Add( MouseWorldSpacePos )
1681           Записывает в bResult значение true
1685     Иначе
1685       Если ( Key == EKeys::Escape || Key == EKeys::BackSpace )
1687         Если ( ShapeVertices.Num() )
1689           Вызывает ShapeVertices.RemoveAt( ShapeVertices.Num() - 1 )
1692         Записывает в bResult значение true
1694       Иначе
1694         Если ( Key == EKeys::Enter )
1696           Если (ShapeVertices.Num() > 0 && !DoesFinalLineIntersectWithShape(ShapeVertices, ShapeVertices[0]))
1698             Вызывает Apply()
1699             Записывает в bResult значение true
1704   Если ( bResult )
1706     Вызывает GEditor->RedrawLevelEditingViewports( true )
1710 Возвращает bResult
```

<a id="sym-172006"></a>

## UGeomModifier_Pen::Render

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 1713 · function

```
void UGeomModifier_Pen::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 1713–1770

```
1715 Объявляет — FEdModeGeometry* mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
1716 Объявляет — FModeTool_GeometryModify* tool = (FModeTool_GeometryModify*)mode->GetCurrentTool();
1717 Если ( tool->GetCurrentModifier() != this )
1719   Завершает вызов без значения
1724 Если ( !((FEditorViewportClient*)(Viewport->GetClient()))->IsOrtho() )
1726   Завершает вызов без значения
1729 Объявляет — FLinearColor Color = bCreateBrushShape ? GEngine->C_BrushShape : GEngine->C_BrushWire;
1733 Если ( ShapeVertices.Num() > 1 )
1735   Цикл — for( int32 v = 0 ; v < ShapeVertices.Num() - 1 ; ++v )
1737     Вызывает PDI->DrawLine( ShapeVertices[v], ShapeVertices[ v+1 ], Color, SDPG_Foreground )
1743 Цикл — for( int32 v = 0 ; v < ShapeVertices.Num() ; ++v )
1745   Вызывает PDI->DrawPoint( ShapeVertices[v], Color, 6.f, SDPG_Foreground )
1748 Если ( ShapeVertices.Num() )
1750   Если (!DoesFinalLineIntersectWithShape(ShapeVertices, MouseWorldSpacePos))
1753     Вызывает DrawDashedLine(PDI, ShapeVertices[ShapeVertices.Num() - 1], MouseWorldSpacePos, FLinearColor(1, 0.5f, 0), GEditor->GetGridSize(), SDPG_Foreground)
1757 Если ( ShapeVertices.Num() > 2 )
1759   Если (!DoesFinalLineIntersectWithShape(ShapeVertices, ShapeVertices[0]))
1762     Вызывает DrawDashedLine(PDI, ShapeVertices[ShapeVertices.Num() - 1], ShapeVertices[0], FLinearColor(.5, 0, 0), GEditor->GetGridSize(), SDPG_Foreground)
1768 Объявляет — int32 BoxSz = static_cast<int32>( FMath::Max( GEditor->GetGridSize() / 2, 1.f ) );
1769 Вызывает DrawWireBox(PDI, FBox::BuildAABB( MouseWorldSpacePos, FVector(BoxSz,BoxSz,BoxSz) ), FLinearColor(1,1,1), SDPG_Foreground)
```

<a id="sym-172007"></a>

## UGeomModifier_Pen::DrawHUD

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 1772 · function

```
void UGeomModifier_Pen::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

AST · строки 1772–1774

```
1773 Пустое тело функции.
```

<a id="sym-172008"></a>

## UGeomModifier_Pen::Tick

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 1776 · function

```
void UGeomModifier_Pen::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 1776–1794

```
1778 Если ( GCurrentLevelEditingViewportClient == ViewportClient )
1780   Объявляет — FVector NewMouseWorldSpacePos = ComputeWorldSpaceMousePos(ViewportClient);
1782   Если ( GetDefault<ULevelEditorViewportSettings>()->GridEnabled )
1784     Записывает в NewMouseWorldSpacePos значение NewMouseWorldSpacePos.GridSnap( GEditor->GetGridSize() )
1788   Если ( NewMouseWorldSpacePos != MouseWorldSpacePos )
1790     Записывает в MouseWorldSpacePos значение NewMouseWorldSpacePos
1791     Вызывает GEditor->RedrawLevelEditingViewports( true )
```

<a id="sym-172009"></a>

## GeometryClipping::BuildGiantAlignedBrush

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 1810 · function

```
void GeometryClipping::BuildGiantAlignedBrush(ABrush & OutGiantBrush,const FPlane & InPlane)
```

AST · строки 1810–1902

```
1812 Вызывает OutGiantBrush.SetActorLocation(FVector::ZeroVector, false)
1813 Вызывает OutGiantBrush.SetPivotOffset(FVector::ZeroVector)
1815 Вызывает verify( OutGiantBrush.Brush )
1816 Вызывает verify( OutGiantBrush.Brush->Polys )
1818 Вызывает OutGiantBrush.Brush->Polys->Element.Empty()
1821 Объявляет — FVector3f vtxs[8];
1823 Объявляет — FPlane FlippedPlane = InPlane.Flip();
1824 Объявляет — FPoly TempPoly = FPoly::BuildInfiniteFPoly( FlippedPlane );
1825 Вызывает TempPoly.Finalize(&OutGiantBrush,0)
1826 Записывает в vtxs[0] значение TempPoly.Vertices[0]
1827 Записывает в vtxs[1] значение TempPoly.Vertices[1]
1828 Записывает в vtxs[2] значение TempPoly.Vertices[2]
1829 Записывает в vtxs[3] значение TempPoly.Vertices[3]
1831 Записывает в FlippedPlane значение FlippedPlane.Flip()
1832 Объявляет — FPoly TempPoly2 = FPoly::BuildInfiniteFPoly( FlippedPlane );
1833 Записывает в vtxs[4] значение FVector3f(TempPoly2.Vertices[0] + (TempPoly2.Normal * -(UE_OLD_WORLD_MAX)))
1833 Записывает в vtxs[5] значение FVector3f(TempPoly2.Vertices[1] + (TempPoly2.Normal * -(UE_OLD_WORLD_MAX)))
1834 Записывает в vtxs[6] значение FVector3f(TempPoly2.Vertices[2] + (TempPoly2.Normal * -(UE_OLD_WORLD_MAX)))
1834 Записывает в vtxs[7] значение FVector3f(TempPoly2.Vertices[3] + (TempPoly2.Normal * -(UE_OLD_WORLD_MAX)))
1837 Объявляет — FPoly newPoly;
1840 Вызывает newPoly.Init()
1841 Записывает в newPoly.Base значение vtxs[0]
1842 Вызывает newPoly.Vertices.Add( vtxs[0] )
1843 Вызывает newPoly.Vertices.Add( vtxs[1] )
1844 Вызывает newPoly.Vertices.Add( vtxs[2] )
1845 Вызывает newPoly.Vertices.Add( vtxs[3] )
1846 Вызывает newPoly.Finalize(&OutGiantBrush,0)
1847 Операция — new(OutGiantBrush.Brush->Polys->Element)FPoly(newPoly)
1850 Вызывает newPoly.Init()
1851 Записывает в newPoly.Base значение vtxs[4]
1852 Вызывает newPoly.Vertices.Add( vtxs[4] )
1853 Вызывает newPoly.Vertices.Add( vtxs[5] )
1854 Вызывает newPoly.Vertices.Add( vtxs[6] )
1855 Вызывает newPoly.Vertices.Add( vtxs[7] )
1856 Вызывает newPoly.Finalize(&OutGiantBrush,0)
1857 Операция — new(OutGiantBrush.Brush->Polys->Element)FPoly(newPoly)
1861 Вызывает newPoly.Init()
1862 Записывает в newPoly.Base значение vtxs[1]
1863 Вызывает newPoly.Vertices.Add( vtxs[1] )
1864 Вызывает newPoly.Vertices.Add( vtxs[0] )
1865 Вызывает newPoly.Vertices.Add( vtxs[7] )
1866 Вызывает newPoly.Vertices.Add( vtxs[6] )
1867 Вызывает newPoly.Finalize(&OutGiantBrush,0)
1868 Операция — new(OutGiantBrush.Brush->Polys->Element)FPoly(newPoly)
1871 Вызывает newPoly.Init()
1872 Записывает в newPoly.Base значение vtxs[2]
1873 Вызывает newPoly.Vertices.Add( vtxs[2] )
1874 Вызывает newPoly.Vertices.Add( vtxs[1] )
1875 Вызывает newPoly.Vertices.Add( vtxs[6] )
1876 Вызывает newPoly.Vertices.Add( vtxs[5] )
1877 Вызывает newPoly.Finalize(&OutGiantBrush,0)
1878 Операция — new(OutGiantBrush.Brush->Polys->Element)FPoly(newPoly)
1881 Вызывает newPoly.Init()
1882 Записывает в newPoly.Base значение vtxs[3]
1883 Вызывает newPoly.Vertices.Add( vtxs[3] )
1884 Вызывает newPoly.Vertices.Add( vtxs[2] )
1885 Вызывает newPoly.Vertices.Add( vtxs[5] )
1886 Вызывает newPoly.Vertices.Add( vtxs[4] )
1887 Вызывает newPoly.Finalize(&OutGiantBrush,0)
1888 Операция — new(OutGiantBrush.Brush->Polys->Element)FPoly(newPoly)
1891 Вызывает newPoly.Init()
1892 Записывает в newPoly.Base значение vtxs[0]
1893 Вызывает newPoly.Vertices.Add( vtxs[0] )
1894 Вызывает newPoly.Vertices.Add( vtxs[3] )
1895 Вызывает newPoly.Vertices.Add( vtxs[4] )
1896 Вызывает newPoly.Vertices.Add( vtxs[7] )
1897 Вызывает newPoly.Finalize(&OutGiantBrush,0)
1898 Операция — new(OutGiantBrush.Brush->Polys->Element)FPoly(newPoly)
1901 Вызывает OutGiantBrush.Brush->BuildBound()
```

<a id="sym-172010"></a>

## GeometryClipping::ClipBrushAgainstPlane

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 1912 · function

```
ABrush * GeometryClipping::ClipBrushAgainstPlane(const FPlane & InPlane,ABrush * InBrush)
```

AST · строки 1912–2076

```
1914 Объявляет — UWorld* World = InBrush->GetWorld();
1915 Объявляет — ULevel* BrushLevel = InBrush->GetLevel();
1918 Объявляет — ABrush* ClippedBrush = NULL;
1922 Если ( !FActorEditorUtils::IsABuilderBrush(InBrush) )
1926   Вызывает GEditor->SelectNone( false, true )
1927   Вызывает GEditor->SelectActor( InBrush, true, false, false )
1930   Вызывает GEditor->edactDuplicateSelected( BrushLevel, false )
1934   Записывает в ClippedBrush значение GEditor->GetSelectedActors()->GetTop<ABrush>()
1938 Иначе
1941   Объявляет — FActorSpawnParameters SpawnInfo;
1942   Записывает в SpawnInfo.OverrideLevel значение BrushLevel
1943   Записывает в SpawnInfo.Template значение InBrush
1944   Записывает в ClippedBrush значение World->SpawnActor<ABrush>( InBrush->GetClass(), SpawnInfo )
1945   Вызывает check( ClippedBrush )
1949 Если ( !ClippedBrush )
1951   Возвращает NULL
1956 Вызывает check( ClippedBrush->GetClass() == InBrush->GetClass() )
1958 Записывает в ClippedBrush->Brush значение NewObject<UModel>(ClippedBrush, NAME_None, RF_Transactional)
1959 Вызывает ClippedBrush->Brush->Initialize(nullptr)
1960 Записывает в ClippedBrush->GetBrushComponent()->Brush значение ClippedBrush->Brush
1962 Вызывает GeometryClipping::BuildGiantAlignedBrush( *ClippedBrush, InPlane )
1964 Записывает в ClippedBrush->BrushType значение InBrush->BrushType
1965 Вызывает ClippedBrush->SetFlags( InBrush->GetFlags() )
1966 Записывает в ClippedBrush->PolyFlags значение InBrush->PolyFlags
1969 Вызывает FBSPOps::bspBuild( InBrush->Brush, FBSPOps::BSP_Optimal, 15, 70, 1, 0 )
1970 Вызывает FBSPOps::bspRefresh( InBrush->Brush, true )
1971 Вызывает FBSPOps::bspBuildBounds( InBrush->Brush )
1976 Вызывает ClippedBrush->Modify(false)
1977 Вызывает InBrush->Brush->Modify(false)
1978 Вызывает GEditor->bspBrushCSG( ClippedBrush, InBrush->Brush, 0, Brush_MAX, CSG_Intersect, false, false, true )
1979 Вызывает FBSPOps::bspUnlinkPolys( ClippedBrush->Brush )
1983 Цикл — for( int32 p = 0 ; p < ClippedBrush->Brush->Polys->Element.Num() ; ++p )
1985   Объявляет — FPoly* P = &ClippedBrush->Brush->Polys->Element[p];
1987   Если ( P->Finalize( ClippedBrush, 1 ) == 0 )
1989     Если ( !FPlane( (FVector)P->Vertices[0], (FVector)P->Normal ).Equals( InPlane, 0.01f ) )
1991       Вызывает ClippedBrush->Brush->Polys->Element.RemoveAt( p )
1992       Записывает в p значение -1
1999 Вызывает FPoly::OptimizeIntoConvexPolys( ClippedBrush, ClippedBrush->Brush->Polys->Element )
2003 Объявляет — FVector PlaneBase = FVector( InPlane.X, InPlane.Y, InPlane.Z ) * InPlane.W;
2005 Цикл — for( int32 p = 0 ; p < InBrush->Brush->Polys->Element.Num() ; ++p )
2007   Объявляет — FPoly Poly = InBrush->Brush->Polys->Element[p];
2009   Объявляет — FPoly front, back;
2011   Объявляет — int32 res = Poly.SplitWithPlane( (FVector3f)PlaneBase, (FVector3f)InPlane.GetSafeNormal(), &front, &back, true );
2013   Выбор ветви — switch( res )
2015     Ветка SP_Back
2016       Вызывает ClippedBrush->Brush->Polys->Element.Add( Poly )
2017       Выходит из ближайшего цикла или switch — break;
2019     Ветка SP_Split
2020       Вызывает ClippedBrush->Brush->Polys->Element.Add( back )
2021       Выходит из ближайшего цикла или switch — break;
2027 Вызывает ClippedBrush->CopyPosRotScaleFrom( InBrush )
2028 Записывает в ClippedBrush->PolyFlags значение InBrush->PolyFlags
2031 Цикл — for( int32 poly = 0 ; poly < ClippedBrush->Brush->Polys->Element.Num() ; poly++ )
2033   Объявляет — FPoly* Poly = &(ClippedBrush->Brush->Polys->Element[poly]);
2034   Записывает в Poly->iLink значение poly
2035   Записывает в Poly->Normal значение FVector3f::ZeroVector
2036   Вызывает Poly->Finalize(ClippedBrush,0)
2040 Цикл — for( int32 poly = 0 ; poly < ClippedBrush->Brush->Polys->Element.Num() ; poly++ )
2042   Объявляет — FPoly* Poly = &(ClippedBrush->Brush->Polys->Element[poly]);
2043   Обновляет Poly->PolyFlags операцией &= с ~PF_EdCut
2044   Обновляет Poly->PolyFlags операцией &= с ~PF_EdProcessed
2048 Объявляет — ABrush* BuilderBrush = World->GetDefaultBrush();
2049 Если ( InBrush == BuilderBrush )
2054   Вызывает BuilderBrush->Modify(false)
2055   Вызывает FBSPOps::csgCopyBrush( BuilderBrush, ClippedBrush, BuilderBrush->PolyFlags, BuilderBrush->GetFlags(), 0, true )
2056   Объявляет — ULayersSubsystem* Layers = GEditor->GetEditorSubsystem<ULayersSubsystem>();
2057   Вызывает Layers->DisassociateActorFromLayers( ClippedBrush )
2058   Вызывает World->EditorDestroyActor( ClippedBrush, false )
2062 Иначе
2065   Объявляет — const int32 ClippedBrushIndex = BrushLevel->Actors.Num() - 1;
2066   Вызывает check( BrushLevel->Actors[ClippedBrushIndex] == ClippedBrush )
2067   Вызывает BrushLevel->Actors.RemoveAt(ClippedBrushIndex)
2070   Объявляет — const int32 OldBrushIndex = BrushLevel->Actors.Find( InBrush );
2071   Вызывает check( OldBrushIndex != INDEX_NONE )
2072   Вызывает BrushLevel->Actors.Insert( ClippedBrush, OldBrushIndex+1 )
2075 Возвращает ClippedBrush
```

<a id="sym-172011"></a>

## UGeomModifier_Clip::UGeomModifier_Clip

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 2079 · function

```
UGeomModifier_Clip::UGeomModifier_Clip(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2079–2087

```
2080 Инициализирует — : Super(ObjectInitializer)
2082 Записывает в Description значение NSLOCTEXT("UnrealEd", "Clip", "Clip")
2083 Записывает в Tooltip значение NSLOCTEXT("UnrealEd.GeomModifier_Clip", "Tooltip", "Given a dividing plane, cut the geometry into two pieces, optionally discarding one of them. This operation only works in an orthographic viewport.  Define the vertices of the dividing plane with the space bar, and press Enter to apply.")
2084 Записывает в bFlipNormal значение false
2085 Записывает в bSplit значение false
2086 Записывает в ToolbarIconName значение TEXT("GeometryMode.ClipTool")
```

<a id="sym-172012"></a>

## UGeomModifier_Clip::WasActivated

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 2089 · function

```
void UGeomModifier_Clip::WasActivated()
```

Передаёт управление ClipMarkers.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2089–2092

```
2091 Вызывает ClipMarkers.Empty()
```

<a id="sym-172013"></a>

## UGeomModifier_Clip::SupportsCurrentSelection

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 2094 · function

```
bool UGeomModifier_Clip::SupportsCurrentSelection()
```

AST · строки 2094–2103

```
2096 Если ( !Super::SupportsCurrentSelection() )
2098   Возвращает false
2101 Объявляет — FEdModeGeometry* Mode = (FEdModeGeometry*) GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
2102 Возвращает Mode != nullptr && (Mode->GetSelectionState() ? false : true)
```

<a id="sym-172014"></a>

## UGeomModifier_Clip::OnApply

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 2105 · function

```
bool UGeomModifier_Clip::OnApply()
```

AST · строки 2105–2113

```
2107 Вызывает ApplyClip( bSplit, bFlipNormal )
2109 Вызывает GEditor->RebuildAlteredBSP()
2111 Записывает в bPendingPivotOffsetUpdate значение true
2112 Возвращает true
```

<a id="sym-172015"></a>

## UGeomModifier_Clip::ApplyClip

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 2115 · function

```
void UGeomModifier_Clip::ApplyClip(bool InSplit,bool InFlipNormal)
```

AST · строки 2115–2286

```
2117 Если ( !GLastKeyLevelEditingViewportClient )
2119   Завершает вызов без значения
2123 Объявляет — TArray<ABrush*> Brushes;
2124 Цикл — for ( FSelectionIterator It( GEditor->GetSelectedActorIterator() ) ; It ; ++It )
2126   Объявляет — AActor* Actor = static_cast<AActor*>( *It );
2127   Вызывает checkSlow( Actor->IsA(AActor::StaticClass()) )
2129   Объявляет — ABrush* Brush = Cast< ABrush >( Actor );
2130   Если ( Brush )
2132     Вызывает Brushes.Add( Brush )
2137 Если ( Brushes.Num() == 0 )
2139   Завершает вызов без значения
2143 Если ( ClipMarkers.Num() != 2 )
2145   Вызывает GeomError( NSLOCTEXT("UnrealEd", "Error_NotEnoughClipMarkers", "You haven't placed enough clip markers to perform this operation.").ToString() )
2146   Завершает вызов без значения
2150 Если ( !GLastKeyLevelEditingViewportClient->IsOrtho() )
2152   Вызывает GeomError( NSLOCTEXT("UnrealEd", "Error_BrushClipViewportNotOrthographic", "The focus needs to be in an orthographic viewport for brush clipping to work.").ToString() )
2153   Завершает вызов без значения
2158 Объявляет — const FVector vtx1 = ClipMarkers[0];
2159 Объявляет — const FVector vtx2 = ClipMarkers[1];
2160 Объявляет — FVector vtx3;
2164 Записывает в vtx3 значение vtx1
2166 Выбор ветви — switch( GLastKeyLevelEditingViewportClient->ViewportType )
2168   Ветка LVT_OrthoXY
2169     Обновляет vtx3.Z операцией -= с 64
2170     Выходит из ближайшего цикла или switch — break;
2172   Ветка LVT_OrthoXZ
2173     Обновляет vtx3.Y операцией -= с 64
2174     Выходит из ближайшего цикла или switch — break;
2176   Ветка LVT_OrthoYZ
2177     Обновляет vtx3.X операцией -= с 64
2178     Выходит из ближайшего цикла или switch — break;
2183 Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "BrushClip", "Brush Clip") );
2185 Вызывает GEditor->SelectNone( false, true )
2188 Объявляет — TArray<ABrush*> NewBrushes;
2189 Объявляет — TArray<ABrush*> OldBrushes;
2191 Цикл — for ( int32 BrushIndex = 0 ; BrushIndex < Brushes.Num() ; ++BrushIndex )
2193   Объявляет — ABrush* SrcBrush = Brushes[ BrushIndex ];
2196   Объявляет — const FTransform ToBrushWorld( SrcBrush->ActorToWorld() );
2197   Объявляет — const FVector LocalVtx1( ToBrushWorld.InverseTransformPosition( vtx1 ) );
2198   Объявляет — const FVector LocalVtx2( ToBrushWorld.InverseTransformPosition( vtx2 ) );
2199   Объявляет — const FVector LocalVtx3( ToBrushWorld.InverseTransformPosition( vtx3 ) );
2201   Объявляет — FVector PlaneNormal( (LocalVtx2 - LocalVtx1) ^ (LocalVtx3 - LocalVtx1) );
2202   Если ( PlaneNormal.SizeSquared() < THRESH_ZERO_NORM_SQUARED )
2204     Вызывает GeomError( NSLOCTEXT("UnrealEd", "Error_ClipUnableToComputeNormal", "Unable to compute normal for brush clip!").ToString() )
2205     Переходит к следующей итерации — continue;
2207   Вызывает PlaneNormal.Normalize()
2209   Объявляет — FPlane ClippingPlane( LocalVtx1, PlaneNormal );
2210   Если ( InFlipNormal )
2212     Записывает в ClippingPlane значение ClippingPlane.Flip()
2216   Объявляет — const bool bIsBuilderBrush = FActorEditorUtils::IsABuilderBrush(SrcBrush);
2219   Объявляет — bool bCreatedBrush = false;
2220   Объявляет — ABrush* NewBrush = GeometryClipping::ClipBrushAgainstPlane( ClippingPlane, SrcBrush );
2221   Если ( NewBrush )
2224     Если ( !bIsBuilderBrush )
2226       Вызывает NewBrushes.Add( NewBrush )
2228     Иначе
2230       Вызывает NewBrushes.Add( SrcBrush )
2232     Записывает в bCreatedBrush значение true
2236   Если ( InSplit )
2239     Если ( !bIsBuilderBrush || !bCreatedBrush )
2242       Объявляет — ABrush* NewBrush2 = GeometryClipping::ClipBrushAgainstPlane( ClippingPlane.Flip(), SrcBrush );
2243       Если ( NewBrush2 )
2247         Записывает в bCreatedBrush значение true
2253   Если ( !bIsBuilderBrush )
2255     Вызывает OldBrushes.Add( SrcBrush )
2261 Вызывает GEditor->SelectNone( false, true )
2264 Объявляет — ULayersSubsystem* Layers = GEditor->GetEditorSubsystem<ULayersSubsystem>();
2265 Цикл — for ( int32 BrushIndex = 0 ; BrushIndex < OldBrushes.Num() ; ++BrushIndex )
2267   Объявляет — ABrush* OldBrush = OldBrushes[ BrushIndex ];
2268   Вызывает Layers->DisassociateActorFromLayers( OldBrush )
2269   Вызывает OldBrush->GetWorld()->EditorDestroyActor( OldBrush, true )
2273 Цикл — for ( int32 BrushIndex = 0 ; BrushIndex < NewBrushes.Num() ; ++BrushIndex )
2275   Объявляет — ABrush* NewBrush = NewBrushes[ BrushIndex ];
2276   Вызывает GEditor->SelectActor( NewBrush, true, false )
2280 Вызывает GEditor->NoteSelectionChange()
2283 Объявляет — FEdModeGeometry* Mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
2284 Вызывает Mode->FinalizeSourceData()
2285 Вызывает Mode->GetFromSource()
```

<a id="sym-172016"></a>

## UGeomModifier_Clip::InputKey

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 2288 · function

```
bool UGeomModifier_Clip::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

AST · строки 2288–2354

```
2290 Объявляет — bool bResult = false;
2292 Если ( ViewportClient->IsOrtho() && Event == IE_Pressed )
2294   Объявляет — const bool bCtrlDown = Viewport->KeyState(EKeys::LeftControl) || Viewport->KeyState(EKeys::RightControl);
2295   Объявляет — const bool bShiftDown = Viewport->KeyState(EKeys::LeftShift) || Viewport->KeyState(EKeys::RightShift);
2296   Объявляет — const bool bAltDown = Viewport->KeyState(EKeys::LeftAlt) || Viewport->KeyState(EKeys::RightAlt);
2298   Если ( (bCtrlDown && !bShiftDown && !bAltDown && Key == EKeys::RightMouseButton) || Key == EKeys::SpaceBar )
2302     Если ( ClipMarkers.Num() == 2 )
2304       Объявляет — const FVector* Pos = &ClipMarkers[1];
2306       Если ( Pos->Equals( SnappedMouseWorldSpacePos ) )
2308         Вызывает OnApply()
2309         Возвращает true
2315     Если ( ClipMarkers.Num() > 1 )
2317       Вызывает ClipMarkers.Empty()
2320     Вызывает ClipMarkers.Add( SnappedMouseWorldSpacePos )
2321     Записывает в bResult значение true
2323   Иначе
2323     Если ( Key == EKeys::Escape || Key == EKeys::BackSpace )
2325       Если ( ClipMarkers.Num() )
2327         Вызывает ClipMarkers.RemoveAt( ClipMarkers.Num() - 1 )
2330       Записывает в bResult значение true
2332     Иначе
2332       Если ( Key == EKeys::Enter )
2337         Если ( ClipMarkers.Num() == 1 )
2339           Вызывает ClipMarkers.Add( SnappedMouseWorldSpacePos )
2342         Вызывает ApplyClip( bAltDown, bShiftDown )
2344         Записывает в bResult значение true
2348 Если ( bResult )
2350   Вызывает GEditor->RedrawLevelEditingViewports( true )
2353 Возвращает bResult
```

<a id="sym-172017"></a>

## UGeomModifier_Clip::Render

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 2356 · function

```
void UGeomModifier_Clip::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 2356–2445

```
2358 Объявляет — FEdModeGeometry* mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
2359 Объявляет — FModeTool_GeometryModify* tool = (FModeTool_GeometryModify*)mode->GetCurrentTool();
2360 Если ( tool->GetCurrentModifier() != this )
2362   Завершает вызов без значения
2367 Если ( !((FEditorViewportClient*)(Viewport->GetClient()))->IsOrtho() )
2369   Завершает вызов без значения
2374 Цикл — for( int32 x = 0 ; x < ClipMarkers.Num() ; ++x )
2376   Объявляет — FVector* vtx = &ClipMarkers[x];
2378   Вызывает PDI->DrawPoint( *vtx, FLinearColor(1,0,0), 6.f, SDPG_Foreground )
2384 Если ( ClipMarkers.Num() )
2386   Объявляет — FVector LineStart = ClipMarkers[0];
2387   Объявляет — FVector LineEnd = (ClipMarkers.Num() == 2) ? ClipMarkers[1] : SnappedMouseWorldSpacePos;
2389   Если ( ClipMarkers.Num() == 1 )
2391     Вызывает DrawDashedLine( PDI, LineStart, LineEnd, FLinearColor(1,.5,0), GEditor->GetGridSize(), SDPG_Foreground )
2393   Иначе
2395     Вызывает PDI->DrawLine( LineStart, LineEnd, FLinearColor(1,0,0), SDPG_Foreground )
2398   Объявляет — FVector vtx1, vtx2, vtx3;
2399   Объявляет — FPoly NormalPoly;
2401   Записывает в vtx1 значение LineStart
2402   Записывает в vtx2 значение LineEnd
2404   Записывает в vtx3 значение vtx1
2406   Объявляет — const FEditorViewportClient* ViewportClient = static_cast<FEditorViewportClient*>( Viewport->GetClient() );
2407   Выбор ветви — switch( ViewportClient->ViewportType )
2409     Ветка LVT_OrthoXY
2410       Обновляет vtx3.Z операцией -= с 64
2411       Выходит из ближайшего цикла или switch — break;
2412     Ветка LVT_OrthoXZ
2413       Обновляет vtx3.Y операцией -= с 64
2414       Выходит из ближайшего цикла или switch — break;
2415     Ветка LVT_OrthoYZ
2416       Обновляет vtx3.X операцией -= с 64
2417       Выходит из ближайшего цикла или switch — break;
2420   Вызывает NormalPoly.Vertices.Add( (FVector3f)vtx1 )
2421   Вызывает NormalPoly.Vertices.Add( (FVector3f)vtx2 )
2422   Вызывает NormalPoly.Vertices.Add( (FVector3f)vtx3 )
2424   Если ( !NormalPoly.CalcNormal(1) )
2426     Объявляет — FVector Start = ( vtx1 + vtx2 ) / 2.;
2428     Объявляет — double NormalLength = (vtx2 - vtx1).Size() / 2.;
2430     Если ( ClipMarkers.Num() == 1 )
2432       Вызывает DrawDashedLine( PDI, Start, Start + (FVector)NormalPoly.Normal * NormalLength, FLinearColor(1,.5,0), GEditor->GetGridSize(), SDPG_Foreground )
2434     Иначе
2436       Вызывает PDI->DrawLine( Start, Start + (FVector)NormalPoly.Normal * NormalLength, FLinearColor(1,0,0), SDPG_Foreground )
2443 Объявляет — int32 BoxSz = static_cast<int32>( FMath::Max( GEditor->GetGridSize() / 2, 1.f ) );
2444 Вызывает DrawWireBox(PDI, FBox::BuildAABB( SnappedMouseWorldSpacePos, FVector(BoxSz,BoxSz,BoxSz) ), FLinearColor(1,1,1), SDPG_Foreground)
```

<a id="sym-172018"></a>

## UGeomModifier_Clip::DrawHUD

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 2447 · function

```
void UGeomModifier_Clip::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

AST · строки 2447–2449

```
2448 Пустое тело функции.
```

<a id="sym-172019"></a>

## UGeomModifier_Clip::Tick

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 2451 · function

```
void UGeomModifier_Clip::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 2451–2465

```
2453 Если ( GCurrentLevelEditingViewportClient == ViewportClient )
2456   Объявляет — FVector NewSnappedMouseWorldSpacePos = ComputeWorldSpaceMousePos(ViewportClient).GridSnap( GEditor->GetGridSize() );
2459   Если ( NewSnappedMouseWorldSpacePos != SnappedMouseWorldSpacePos )
2461     Записывает в SnappedMouseWorldSpacePos значение NewSnappedMouseWorldSpacePos
2462     Вызывает GEditor->RedrawLevelEditingViewports( true )
```

<a id="sym-172020"></a>

## UGeomModifier_Delete::UGeomModifier_Delete

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 2468 · function

```
UGeomModifier_Delete::UGeomModifier_Delete(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2468–2475

```
2469 Инициализирует — : Super(ObjectInitializer)
2471 Записывает в Description значение NSLOCTEXT("UnrealEd", "Delete", "Delete")
2472 Записывает в Tooltip значение NSLOCTEXT("UnrealEd.GeomModifier_Delete", "Tooltip", "Deletes the selected geometry elements (vertices, edges or polygons).")
2473 Записывает в bPushButton значение true
2474 Записывает в bAppearsInToolbar значение false
```

<a id="sym-172021"></a>

## UGeomModifier_Delete::SupportsCurrentSelection

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 2478 · function

```
bool UGeomModifier_Delete::SupportsCurrentSelection()
```

AST · строки 2478–2482

```
2480 Объявляет — FEdModeGeometry* Mode = (FEdModeGeometry*) GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
2481 Возвращает Mode != nullptr && (Mode->HavePolygonsSelected() || Mode->HaveVerticesSelected())
```

<a id="sym-172022"></a>

## UGeomModifier_Delete::OnApply

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 2485 · function

```
bool UGeomModifier_Delete::OnApply()
```

AST · строки 2485–2554

```
2487 Объявляет — FEdModeGeometry* mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
2488 Объявляет — bool bHandled = false;
2490 Цикл — for( FEdModeGeometry::TGeomObjectIterator Itor( mode->GeomObjectItor() ) ; Itor ; ++Itor )
2492   Объявляет — FGeomObjectPtr go = *Itor;
2496   Цикл — for( int32 p = 0 ; p < go->PolyPool.Num() ; ++p )
2498     Объявляет — FGeomPoly* gp = &go->PolyPool[p];
2500     Если ( gp->IsSelected() )
2502       Обновляет gp->GetParentObject()->GetActualBrush()->Brush->Polys->Element[ gp->ActualPolyIndex ].PolyFlags операцией |= с PF_GeomMarked
2503       Записывает в bHandled значение 1
2507   Цикл — for( int32 p = 0 ; p < go->GetActualBrush()->Brush->Polys->Element.Num() ; ++p )
2509     Если ( (go->GetActualBrush()->Brush->Polys->Element[ p ].PolyFlags&PF_GeomMarked) > 0 )
2511       Вызывает go->GetActualBrush()->Brush->Polys->Element.RemoveAt( p )
2512       Записывает в p значение -1
2518   Цикл — for( int32 v = 0 ; v < go->VertexPool.Num() ; ++v )
2520     Объявляет — FGeomVertex* gv = &go->VertexPool[v];
2522     Если ( gv->IsSelected() )
2524       Цикл — for( int32 x = 0 ; x < gv->GetParentObject()->GetActualBrush()->Brush->Polys->Element.Num() ; ++x )
2526         Объявляет — FPoly* Poly = &gv->GetParentObject()->GetActualBrush()->Brush->Polys->Element[x];
2527         Вызывает Poly->RemoveVertex( (FVector)*gv )
2528         Записывает в bHandled значение 1
2533   Вызывает go->GetActualBrush()->SavedSelections.Empty()
2536 Вызывает mode->FinalizeSourceData()
2537 Вызывает mode->GetFromSource()
2539 Вызывает GEditor->RebuildAlteredBSP()
2542 Объявляет — AActor* SelectedActor = Cast<AActor>(GEditor->GetSelectedActors()->GetBottom(AActor::StaticClass()));
2544 Вызывает GEditor->GetSelectedActors()->Modify()
2546 Если (SelectedActor)
2548   Объявляет — FEditorModeTools& Tools = GLevelEditorModeTools();
2549   Вызывает Tools.SetPivotLocation( SelectedActor->GetActorLocation() , false )
2552 Записывает в bPendingPivotOffsetUpdate значение true
2553 Возвращает bHandled
```

<a id="sym-172023"></a>

## UGeomModifier_Create::UGeomModifier_Create

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 2556 · function

```
UGeomModifier_Create::UGeomModifier_Create(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2556–2562

```
2557 Инициализирует — : Super(ObjectInitializer)
2559 Записывает в Description значение NSLOCTEXT("UnrealEd", "Create", "Create")
2560 Записывает в Tooltip значение NSLOCTEXT("UnrealEd.GeomModifier_Create", "Tooltip", "Creates a new polygon from the selected vertices. The vertices must be selected in clockwise order to create a poly with an outward facing normal.")
2561 Записывает в bPushButton значение true
```

<a id="sym-172024"></a>

## UGeomModifier_Create::SupportsCurrentSelection

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 2564 · function

```
bool UGeomModifier_Create::SupportsCurrentSelection()
```

AST · строки 2564–2568

```
2566 Объявляет — FEdModeGeometry* Mode = (FEdModeGeometry*) GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
2567 Возвращает Mode != nullptr && Mode->HaveVerticesSelected()
```

<a id="sym-172025"></a>

## UGeomModifier_Create::OnApply

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 2570 · function

```
bool UGeomModifier_Create::OnApply()
```

AST · строки 2570–2620

```
2572 Объявляет — FEdModeGeometry* mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
2574 Цикл — for( FEdModeGeometry::TGeomObjectIterator Itor( mode->GeomObjectItor() ) ; Itor ; ++Itor )
2576   Объявляет — FGeomObjectPtr go = *Itor;
2578   Вызывает go->CompileSelectionOrder()
2582   Объявляет — TArray<FGeomVertex*> Verts;
2583   Цикл — for( int32 x = 0 ; x < go->SelectionOrder.Num() ; ++x )
2585     Объявляет — FGeomBase* obj = go->SelectionOrder[x];
2586     Если ( obj->IsVertex() )
2588       Вызывает Verts.Add( (FGeomVertex*)obj )
2592   Если ( Verts.Num() > 2 )
2596     Объявляет — FPoly* NewPoly = new( go->GetActualBrush()->Brush->Polys->Element )FPoly();
2598     Вызывает NewPoly->Init()
2600     Цикл — for( int32 x = 0 ; x < Verts.Num() ; ++x )
2602       Объявляет — FGeomVertex* gv = Verts[x];
2604       Операция — new(NewPoly->Vertices) FVector3f(*gv)
2607     Записывает в NewPoly->Normal значение FVector3f::ZeroVector
2608     Записывает в NewPoly->Base значение *Verts[0]
2609     Записывает в NewPoly->PolyFlags значение PF_DefaultFlags
2613 Вызывает mode->FinalizeSourceData()
2614 Вызывает mode->GetFromSource()
2616 Вызывает GEditor->RebuildAlteredBSP()
2618 Записывает в bPendingPivotOffsetUpdate значение true
2619 Возвращает true
```

<a id="sym-172026"></a>

## UGeomModifier_Flip::UGeomModifier_Flip

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 2622 · function

```
UGeomModifier_Flip::UGeomModifier_Flip(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2622–2629

```
2623 Инициализирует — : Super(ObjectInitializer)
2625 Записывает в Description значение NSLOCTEXT("UnrealEd", "Flip", "Flip")
2626 Записывает в Tooltip значение NSLOCTEXT("UnrealEd.GeomModifier_Flip", "Tooltip", "Flips the normal of the selected polygon so that it faces the other way.")
2627 Записывает в bPushButton значение true
2628 Записывает в ToolbarIconName значение TEXT("GeometryMode.FlipTool")
```

<a id="sym-172027"></a>

## UGeomModifier_Flip::SupportsCurrentSelection

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 2631 · function

```
bool UGeomModifier_Flip::SupportsCurrentSelection()
```

AST · строки 2631–2641

```
2633 Если ( !Super::SupportsCurrentSelection() )
2635   Возвращает false
2639 Объявляет — FEdModeGeometry* Mode = (FEdModeGeometry*) GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
2640 Возвращает Mode != nullptr && (!Mode->HaveEdgesSelected() && !Mode->HaveVerticesSelected())
```

<a id="sym-172028"></a>

## UGeomModifier_Flip::OnApply

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 2643 · function

```
bool UGeomModifier_Flip::OnApply()
```

AST · строки 2643–2671

```
2645 Объявляет — FEdModeGeometry* mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
2646 Объявляет — bool bHavePolygonsSelected = mode->HavePolygonsSelected();
2648 Цикл — for( FEdModeGeometry::TGeomObjectIterator Itor( mode->GeomObjectItor() ) ; Itor ; ++Itor )
2650   Объявляет — FGeomObjectPtr go = *Itor;
2652   Цикл — for( int32 p = 0 ; p < go->PolyPool.Num() ; ++p )
2654     Объявляет — FGeomPoly* gp = &go->PolyPool[p];
2656     Если ( gp->IsSelected() || !bHavePolygonsSelected )
2658       Объявляет — FPoly* Poly = &go->GetActualBrush()->Brush->Polys->Element[ gp->ActualPolyIndex ];
2659       Вызывает Poly->Reverse()
2664 Вызывает mode->FinalizeSourceData()
2665 Вызывает mode->GetFromSource()
2667 Вызывает GEditor->RebuildAlteredBSP()
2669 Записывает в bPendingPivotOffsetUpdate значение true
2670 Возвращает true
```

<a id="sym-172029"></a>

## UGeomModifier_Split::UGeomModifier_Split

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 2673 · function

```
UGeomModifier_Split::UGeomModifier_Split(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2673–2680

```
2674 Инициализирует — : Super(ObjectInitializer)
2676 Записывает в Description значение NSLOCTEXT("UnrealEd", "Split", "Split")
2677 Записывает в Tooltip значение NSLOCTEXT("UnrealEd.GeomModifier_Pen", "Split_Tooltip", "Create blocking volumes or freeform geometry by creating a series of anchor points.  Note, you must be in a 2D viewport with focus to use the pen tool.  Create at least 3 anchor points in an orthographic viewport using the spacebar to commit an anchor point.  Complete the shape by creating an anchor on top of the first one.  Use bAutoExtrude with ExtrudeDepth to create a 3D shape.")
2678 Записывает в bPushButton значение true
2679 Записывает в ToolbarIconName значение TEXT("GeometryMode.SplitTool")
```

<a id="sym-172030"></a>

## UGeomModifier_Split::SupportsCurrentSelection

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 2682 · function

```
bool UGeomModifier_Split::SupportsCurrentSelection()
```

AST · строки 2682–2706

```
2684 Объявляет — FEdModeGeometry* Mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
2687 Если (Mode == nullptr || Mode->CountObjectsSelected() != 1 )
2689   Возвращает false
2692 Объявляет — int32 NumPolygonsSelected = Mode->CountSelectedPolygons();
2693 Объявляет — int32 NumEdgesSelected = Mode->CountSelectedEdges();
2694 Объявляет — int32 NumVerticesSelected = Mode->CountSelectedVertices();
2696 Если ((NumPolygonsSelected == 1 && NumEdgesSelected == 1 && NumVerticesSelected == 0) // Splitting a face at an edge mid point (scalpel) || (NumPolygonsSelected == 0 && NumEdgesSelected > 0 && NumVerticesSelected == 0) // Splitting a brush at an edge mid point (ring cut) || (NumPolygonsSelected == 1 && NumEdgesSelected == 0 && NumVerticesSelected == 2) // Splitting a polygon across 2 vertices || (NumPolygonsSelected == 0 && NumEdgesSelected == 0 && NumVerticesSelected == 2) // Splitting a brush across 2 vertices )
2702   Возвращает true
2705 Возвращает false
```

<a id="sym-172031"></a>

## UGeomModifier_Split::OnApply

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 2708 · function

```
bool UGeomModifier_Split::OnApply()
```

AST · строки 2708–3042

```
2710 Объявляет — FEdModeGeometry* mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
2714 Объявляет — FGeomObjectPtr GeomObject = NULL;
2715 Если (FEdModeGeometry::TGeomObjectIterator Itor( mode->GeomObjectItor() ) ; Itor)
2717   Записывает в GeomObject значение *Itor
2720 Если ( !GeomObject.IsValid() )
2722   Возвращает false
2727 Объявляет — int32 NumPolygonsSelected = mode->CountSelectedPolygons();
2728 Объявляет — int32 NumEdgesSelected = mode->CountSelectedEdges();
2729 Объявляет — int32 NumVerticesSelected = mode->CountSelectedVertices();
2731 Если ( NumPolygonsSelected == 1 && NumEdgesSelected == 1 && NumVerticesSelected == 0 )
2738   Объявляет — TArray<FGeomEdge*> Edges;
2739   Вызывает mode->GetSelectedEdges( Edges )
2740   Вызывает check( Edges.Num() == 1 )
2742   Объявляет — FGeomEdge* SelectedEdge = Edges[0];
2746   Объявляет — FGeomVertex* Vertex0 = &GeomObject->VertexPool[ SelectedEdge->VertexIndices[0] ];
2747   Объявляет — FGeomVertex* Vertex1 = &GeomObject->VertexPool[ SelectedEdge->VertexIndices[1] ];
2749   Объявляет — const FVector3f Vtx0 = *Vertex0->GetActualVertex( Vertex0->ActualVertexIndices[0] );
2750   Объявляет — const FVector3f Vtx1 = *Vertex1->GetActualVertex( Vertex1->ActualVertexIndices[0] );
2753   Объявляет — TArray<FGeomPoly*> Polygons;
2754   Вызывает mode->GetSelectedPolygons( Polygons )
2755   Вызывает check( Polygons.Num() == 1 )
2757   Объявляет — FGeomPoly* Polygon = Polygons[0];
2758   Объявляет — FPoly* SelectedPoly = Polygon->GetActualPoly();
2761   Объявляет — ABrush* Brush = GeomObject->GetActualBrush();
2769   Если ( !SelectedPoly->Vertices.Contains( Vtx0 ) || !SelectedPoly->Vertices.Contains( Vtx1 ) )
2771     Вызывает GeomError( NSLOCTEXT("UnrealEd", "Error_SelectedEdgeMustBelongToSelectedPoly", "The edge used for splitting must be part of the selected polygon.").ToString() )
2772     Возвращает false
2778   Объявляет — const FVector3f PlaneNormal( (Vtx1 - Vtx0).GetSafeNormal() );
2779   Объявляет — const FVector3f PlaneBase = 0.5f*(Vtx1 + Vtx0);
2783   Объявляет — FPoly Front, Back;
2784   Вызывает Front.Init()
2785   Вызывает Back.Init()
2787   Объявляет — int32 Res = SelectedPoly->SplitWithPlane( PlaneBase, PlaneNormal, &Front, &Back, 1 );
2789   Если ( Res == SP_Split )
2791     Объявляет — TArray<FPoly> NewPolygons;
2793     Вызывает NewPolygons.Add( Front )
2794     Вызывает NewPolygons.Add( Back )
2798     Объявляет — FPlane4f CuttingPlane( PlaneBase, PlaneNormal );
2800     Цикл — for( int32 p = 0 ; p < Brush->Brush->Polys->Element.Num() ; ++p )
2802       Объявляет — FPoly* P = &Brush->Brush->Polys->Element[p];
2804       Если ( P != SelectedPoly )
2806         Цикл — for( int32 v = 0 ; v < P->Vertices.Num() ; ++v )
2808           Объявляет — FVector3f* v0 = &P->Vertices[v];
2809           Объявляет — FVector3f* v1 = &P->Vertices[ (v + 1) % P->Vertices.Num() ];
2813           Если ( ( CuttingPlane.PlaneDot( *v0 ) < 0.0f ) != ( CuttingPlane.PlaneDot( *v1 ) < 0.0f ) )
2815             Объявляет — FVector3f Intersection = FMath::LinePlaneIntersection( *v0, *v1, CuttingPlane );
2820             Если ( SelectedPoly->OnPlane( (FVector)Intersection ) )
2822               Вызывает P->Vertices.Insert( Intersection, (v+1) % P->Vertices.Num() )
2823               Выходит из ближайшего цикла или switch — break;
2828         Вызывает NewPolygons.Add( *P )
2833     Записывает в Brush->Brush->Polys->Element значение NewPolygons
2836 Иначе
2836   Если ( NumPolygonsSelected == 0 && NumEdgesSelected > 0 && NumVerticesSelected == 0 )
2843     Объявляет — TArray<FGeomEdge*> Edges;
2844     Вызывает mode->GetSelectedEdges( Edges )
2845     Вызывает check( Edges.Num() > 0 )
2847     Объявляет — FGeomEdge* Edge = Edges[0];
2851     Объявляет — FGeomVertex* Vertex0 = &GeomObject->VertexPool[ Edge->VertexIndices[0] ];
2852     Объявляет — FGeomVertex* Vertex1 = &GeomObject->VertexPool[ Edge->VertexIndices[1] ];
2854     Объявляет — const FVector v0 = (FVector)*Vertex0->GetActualVertex( Vertex0->ActualVertexIndices[0] );
2855     Объявляет — const FVector v1 = (FVector)*Vertex1->GetActualVertex( Vertex1->ActualVertexIndices[0] );
2856     Объявляет — const FVector PlaneNormal( (v1 - v0).GetSafeNormal() );
2857     Объявляет — const FVector PlaneBase = 0.5f*(v1 + v0);
2859     Объявляет — ABrush* Brush = GeomObject->GetActualBrush();
2863     Объявляет — TArray<FPoly> NewPolygons;
2867     Цикл — for( int32 p = 0 ; p < Brush->Brush->Polys->Element.Num() ; ++p )
2869       Объявляет — FPoly* Poly = &Brush->Brush->Polys->Element[p];
2871       Объявляет — FPoly Front, Back;
2872       Вызывает Front.Init()
2873       Вызывает Back.Init()
2875       Объявляет — int32 Res = Poly->SplitWithPlane( (FVector3f)PlaneBase, (FVector3f)PlaneNormal, &Front, &Back, 1 );
2876       Выбор ветви — switch( Res )
2878         Ветка SP_Split
2879           Вызывает NewPolygons.Add( Front )
2880           Вызывает NewPolygons.Add( Back )
2881           Выходит из ближайшего цикла или switch — break;
2883         Ветка default
2884           Вызывает NewPolygons.Add( *Poly )
2885           Выходит из ближайшего цикла или switch — break;
2890     Записывает в Brush->Brush->Polys->Element значение NewPolygons
2892   Иначе
2892     Если ( NumPolygonsSelected == 1 && NumEdgesSelected == 0 && NumVerticesSelected == 2 )
2899       Объявляет — TArray<FGeomVertex*> Verts;
2900       Вызывает mode->GetSelectedVertices( Verts )
2901       Вызывает check( Verts.Num() == 2 )
2903       Объявляет — FGeomVertex* Vertex0 = Verts[0];
2904       Объявляет — FGeomVertex* Vertex1 = Verts[1];
2906       Объявляет — const FVector v0 = (FVector)*Vertex0->GetActualVertex( Vertex0->ActualVertexIndices[0] );
2907       Объявляет — const FVector v1 = (FVector)*Vertex1->GetActualVertex( Vertex1->ActualVertexIndices[0] );
2910       Объявляет — TArray<FGeomPoly*> Polys;
2911       Вызывает mode->GetSelectedPolygons( Polys )
2912       Вызывает check( Polys.Num() == 1 )
2914       Объявляет — FGeomPoly* SelectedPoly = Polys[0];
2915       Объявляет — FPoly* Poly = SelectedPoly->GetActualPoly();
2923       Если ( !SelectedPoly->GetActualPoly()->Vertices.Contains( (FVector3f)v0 ) || !SelectedPoly->GetActualPoly()->Vertices.Contains( (FVector3f)v1 ) )
2925         Вызывает GeomError( NSLOCTEXT("UnrealEd", "Error_SelectedVerticesMustBelongToSelectedPoly", "The vertices used for splitting must be part of the selected polygon.").ToString() )
2926         Возвращает false
2932       Объявляет — FVector v2 = v0 + (SelectedPoly->GetNormal() * 64.0f);
2934       Объявляет — const FPlane PlaneNormal( v0, v1, v2 );
2935       Объявляет — const FVector PlaneBase = 0.5f*(v1 + v0);
2937       Объявляет — ABrush* Brush = GeomObject->GetActualBrush();
2941       Объявляет — TArray<FPoly> NewPolygons;
2945       Цикл — for( int32 p = 0 ; p < Brush->Brush->Polys->Element.Num() ; ++p )
2947         Объявляет — FPoly* P = &Brush->Brush->Polys->Element[p];
2949         Если ( P == Poly )
2951           Объявляет — FPoly Front, Back;
2952           Вызывает Front.Init()
2953           Вызывает Back.Init()
2955           Объявляет — int32 Res = P->SplitWithPlane( (FVector3f)PlaneBase, (FVector3f)PlaneNormal, &Front, &Back, 1 );
2956           Выбор ветви — switch( Res )
2958             Ветка SP_Split
2959               Вызывает NewPolygons.Add( Front )
2960               Вызывает NewPolygons.Add( Back )
2961               Выходит из ближайшего цикла или switch — break;
2963             Ветка default
2964               Вызывает NewPolygons.Add( *P )
2965               Выходит из ближайшего цикла или switch — break;
2968         Иначе
2970           Вызывает NewPolygons.Add( *P )
2975       Записывает в Brush->Brush->Polys->Element значение NewPolygons
2977     Иначе
2977       Если ( NumPolygonsSelected == 0 && NumEdgesSelected == 0 && NumVerticesSelected == 2 )
2984         Объявляет — TArray<FGeomVertex*> Verts;
2985         Вызывает mode->GetSelectedVertices( Verts )
2986         Вызывает check( Verts.Num() == 2 )
2990         Объявляет — FGeomVertex* Vertex0 = Verts[0];
2991         Объявляет — FGeomVertex* Vertex1 = Verts[1];
2993         Объявляет — const FVector v0 = (FVector)*Vertex0->GetActualVertex( Vertex0->ActualVertexIndices[0] );
2994         Объявляет — const FVector v1 = (FVector)*Vertex1->GetActualVertex( Vertex1->ActualVertexIndices[0] );
2996         Объявляет — FVector v2 = ((Vertex0->GetNormal() + Vertex1->GetNormal()) / 2.0f) * 64.f;
2998         Объявляет — const FPlane PlaneNormal( v0, v1, v2 );
2999         Объявляет — const FVector PlaneBase = 0.5f*(v1 + v0);
3001         Объявляет — ABrush* Brush = GeomObject->GetActualBrush();
3005         Объявляет — TArray<FPoly> NewPolygons;
3009         Цикл — for( int32 p = 0 ; p < Brush->Brush->Polys->Element.Num() ; ++p )
3011           Объявляет — FPoly* Poly = &Brush->Brush->Polys->Element[p];
3013           Объявляет — FPoly Front, Back;
3014           Вызывает Front.Init()
3015           Вызывает Back.Init()
3017           Объявляет — int32 Res = Poly->SplitWithPlane( (FVector3f)PlaneBase, (FVector3f)PlaneNormal, &Front, &Back, 1 );
3018           Выбор ветви — switch( Res )
3020             Ветка SP_Split
3021               Вызывает NewPolygons.Add( Front )
3022               Вызывает NewPolygons.Add( Back )
3023               Выходит из ближайшего цикла или switch — break;
3025             Ветка default
3026               Вызывает NewPolygons.Add( *Poly )
3027               Выходит из ближайшего цикла или switch — break;
3032         Записывает в Brush->Brush->Polys->Element значение NewPolygons
3035 Вызывает mode->FinalizeSourceData()
3036 Вызывает mode->GetFromSource()
3038 Вызывает GEditor->RebuildAlteredBSP()
3040 Записывает в bPendingPivotOffsetUpdate значение true
3041 Возвращает true
```

<a id="sym-172032"></a>

## UGeomModifier_Triangulate::UGeomModifier_Triangulate

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 3044 · function

```
UGeomModifier_Triangulate::UGeomModifier_Triangulate(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3044–3052

```
3045 Инициализирует — : Super(ObjectInitializer)
3047 Записывает в Description значение NSLOCTEXT("UnrealEd", "Triangulate", "Triangulate")
3048 Записывает в Tooltip значение NSLOCTEXT("UnrealEd.GeomModifier_Triangulate", "Tooltip", "Break the selected polygons down into triangles.")
3049 Записывает в bPushButton значение true
3051 Записывает в ToolbarIconName значение TEXT("GeometryMode.TriangulateTool")
```

<a id="sym-172033"></a>

## UGeomModifier_Triangulate::SupportsCurrentSelection

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 3054 · function

```
bool UGeomModifier_Triangulate::SupportsCurrentSelection()
```

AST · строки 3054–3063

```
3056 Если ( !Super::SupportsCurrentSelection() )
3058   Возвращает false
3061 Объявляет — FEdModeGeometry* Mode = (FEdModeGeometry*) GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
3062 Возвращает Mode != nullptr && (!Mode->HaveEdgesSelected() && !Mode->HaveVerticesSelected())
```

<a id="sym-172034"></a>

## UGeomModifier_Triangulate::OnApply

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 3065 · function

```
bool UGeomModifier_Triangulate::OnApply()
```

AST · строки 3065–3121

```
3067 Объявляет — FEdModeGeometry* mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
3068 Объявляет — bool bHavePolygonsSelected = mode->HavePolygonsSelected();
3073 Цикл — for( FEdModeGeometry::TGeomObjectIterator Itor( mode->GeomObjectItor() ) ; Itor ; ++Itor )
3075   Объявляет — FGeomObjectPtr go = *Itor;
3077   Объявляет — TArray<FPoly> PolyList;
3079   Цикл — for( int32 p = 0 ; p < go->PolyPool.Num() ; ++p )
3081     Объявляет — FGeomPoly* gp = &go->PolyPool[p];
3083     Если ( gp->IsSelected() || !bHavePolygonsSelected )
3085       Обновляет gp->GetParentObject()->GetActualBrush()->Brush->Polys->Element[ gp->ActualPolyIndex ].PolyFlags операцией |= с PF_GeomMarked
3086       Вызывает PolyList.Add( gp->GetParentObject()->GetActualBrush()->Brush->Polys->Element[ gp->ActualPolyIndex ] )
3092   Цикл — for( int32 p = 0 ; p < go->GetActualBrush()->Brush->Polys->Element.Num() ; ++p )
3094     Если ( (go->GetActualBrush()->Brush->Polys->Element[ p ].PolyFlags&PF_GeomMarked) > 0 )
3096       Вызывает go->GetActualBrush()->Brush->Polys->Element.RemoveAt( p )
3097       Записывает в p значение -1
3103   Цикл — for( int32 p = 0 ; p < PolyList.Num() ; ++p )
3105     Объявляет — TArray<FPoly> Triangles;
3106     Вызывает PolyList[p].Triangulate( go->GetActualBrush(), Triangles )
3108     Цикл — for( int32 t = 0 ; t < Triangles.Num() ; ++t )
3110       Вызывает go->GetActualBrush()->Brush->Polys->Element.Add( Triangles[t] )
3115 Вызывает mode->FinalizeSourceData()
3116 Вызывает mode->GetFromSource()
3118 Вызывает GEditor->RebuildAlteredBSP()
3120 Возвращает true
```

<a id="sym-172035"></a>

## UGeomModifier_Optimize::UGeomModifier_Optimize

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 3123 · function

```
UGeomModifier_Optimize::UGeomModifier_Optimize(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3123–3130

```
3124 Инициализирует — : Super(ObjectInitializer)
3126 Записывает в Description значение NSLOCTEXT("UnrealEd", "Optimize", "Optimize")
3127 Записывает в Tooltip значение NSLOCTEXT("UnrealEd.GeomModifier_Optimize", "Tooltip", "Optimizes the selected geometry by merging together any polygons which can be formed into a single convex polygon.")
3128 Записывает в bPushButton значение true
3129 Записывает в ToolbarIconName значение TEXT("GeometryMode.OptimizeTool")
```

<a id="sym-172036"></a>

## UGeomModifier_Optimize::OnApply

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 3132 · function

```
bool UGeomModifier_Optimize::OnApply()
```

AST · строки 3132–3206

```
3135 Вызывает Super::OnApply()
3137 Объявляет — FEdModeGeometry* mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
3139 Объявляет — TArray<FPoly> Polygons;
3141 Если ( mode->HavePolygonsSelected() )
3143   Цикл — for( FEdModeGeometry::TGeomObjectIterator Itor( mode->GeomObjectItor() ) ; Itor ; ++Itor )
3145     Объявляет — FGeomObjectPtr go = *Itor;
3146     Объявляет — ABrush* ActualBrush = go->GetActualBrush();
3149     Цикл — for( int32 p = 0 ; p < go->PolyPool.Num() ; ++p )
3151       Объявляет — FGeomPoly* gp = &go->PolyPool[p];
3153       Если ( gp->IsSelected() )
3155         Обновляет ActualBrush->Brush->Polys->Element[ gp->ActualPolyIndex ].PolyFlags операцией |= с PF_GeomMarked
3156         Вызывает Polygons.Add( ActualBrush->Brush->Polys->Element[ gp->ActualPolyIndex ] )
3162     Цикл — for( int32 p = 0 ; p < go->GetActualBrush()->Brush->Polys->Element.Num() ; ++p )
3164       Если ( (ActualBrush->Brush->Polys->Element[ p ].PolyFlags&PF_GeomMarked) > 0 )
3166         Вызывает ActualBrush->Brush->Polys->Element.RemoveAt( p )
3167         Записывает в p значение -1
3173     Вызывает FPoly::OptimizeIntoConvexPolys( ActualBrush, Polygons )
3177     Цикл — for( int32 p = 0 ; p < Polygons.Num() ; ++p )
3179       Объявляет — FPoly Poly = Polygons[p];
3181       Обновляет Poly.PolyFlags операцией &= с ~PF_GeomMarked
3183       Вызывает ActualBrush->Brush->Polys->Element.Add( Poly )
3187 Иначе
3189   Цикл — for( FEdModeGeometry::TGeomObjectIterator Itor( mode->GeomObjectItor() ) ; Itor ; ++Itor )
3191     Объявляет — FGeomObjectPtr go = *Itor;
3192     Объявляет — ABrush* ActualBrush = go->GetActualBrush();
3196     Вызывает FPoly::OptimizeIntoConvexPolys( ActualBrush, ActualBrush->Brush->Polys->Element )
3200 Вызывает mode->FinalizeSourceData()
3201 Вызывает mode->GetFromSource()
3203 Вызывает GEditor->RebuildAlteredBSP()
3205 Возвращает true
```

<a id="sym-172037"></a>

## UGeomModifier_Turn::UGeomModifier_Turn

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 3208 · function

```
UGeomModifier_Turn::UGeomModifier_Turn(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3208–3216

```
3209 Инициализирует — : Super(ObjectInitializer)
3211 Записывает в Description значение NSLOCTEXT("UnrealEd", "Turn", "Turn")
3212 Записывает в Tooltip значение NSLOCTEXT("UnrealEd.GeomModifier_Turn", "Tooltip", "Given a selected edge common to two triangles, turn the edge so that it is connected to the previously unconnected vertices.")
3213 Записывает в bPushButton значение true
3215 Записывает в ToolbarIconName значение TEXT("GeometryMode.TurnTool")
```

<a id="sym-172038"></a>

## UGeomModifier_Turn::SupportsCurrentSelection

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 3218 · function

```
bool UGeomModifier_Turn::SupportsCurrentSelection()
```

AST · строки 3218–3222

```
3220 Объявляет — FEdModeGeometry* Mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
3221 Возвращает Mode != nullptr && Mode->HaveEdgesSelected()
```

<a id="sym-172039"></a>

## UGeomModifier_Turn::OnApply

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 3224 · function

```
bool UGeomModifier_Turn::OnApply()
```

AST · строки 3224–3375

```
3226 Объявляет — FEdModeGeometry* mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
3230 Цикл — for( FEdModeGeometry::TGeomObjectIterator Itor( mode->GeomObjectItor() ) ; Itor ; ++Itor )
3232   Объявляет — FGeomObjectPtr go = *Itor;
3234   Объявляет — TArray<FGeomEdge> Edges;
3235   Вызывает go->CompileUniqueEdgeArray( &Edges )
3239   Цикл — for( int32 e = 0 ; e < Edges.Num() ; ++e )
3241     Объявляет — FGeomEdge* ge = &Edges[e];
3243     Цикл — for( int32 p = 0 ; p < ge->ParentPolyIndices.Num() ; ++p )
3245       Объявляет — FGeomPoly* gp = &go->PolyPool[ ge->ParentPolyIndices[p] ];
3246       Объявляет — FPoly* Poly = gp->GetActualPoly();
3248       Если ( Poly->Vertices.Num() != 3 )
3250         Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("Error_PolygonsOnEdgeToTurnMustBeTriangles", "The polygons on each side of the edge you want to turn must be triangles."));
3251         Записывает в NotificationInfo.ExpireDuration значение 3.0f
3252         Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
3253         Вызывает EndTrans()
3254         Возвращает 0
3261   Цикл — for( int32 e = 0 ; e < Edges.Num() ; ++e )
3263     Объявляет — FGeomEdge* ge = &Edges[e];
3265     Объявляет — TArray<FVector> Quad;
3270     Если ( ge->ParentPolyIndices.Num() == 2 )
3272       Объявляет — FGeomPoly* gp = &go->PolyPool[ ge->ParentPolyIndices[0] ];
3273       Объявляет — FPoly* Poly = gp->GetActualPoly();
3274       Объявляет — FPoly SavePoly0 = *Poly;
3276       Объявляет — int32 idx0 = Poly->GetVertexIndex( go->VertexPool[ ge->VertexIndices[0] ] );
3277       Объявляет — int32 idx1 = Poly->GetVertexIndex( go->VertexPool[ ge->VertexIndices[1] ] );
3278       Объявляет — int32 idx2 = INDEX_NONE;
3280       Если ( idx0 + idx1 == 1 )
3282         Записывает в idx2 значение 2
3284       Иначе
3284         Если ( idx0 + idx1 == 3 )
3286           Записывает в idx2 значение 0
3288         Иначе
3290           Записывает в idx2 значение 1
3293       Вызывает Quad.Add( (FVector)Poly->Vertices[idx0] )
3294       Вызывает Quad.Add( (FVector)Poly->Vertices[idx2] )
3295       Вызывает Quad.Add( (FVector)Poly->Vertices[idx1] )
3297       Записывает в gp значение &go->PolyPool[ ge->ParentPolyIndices[1] ]
3298       Записывает в Poly значение gp->GetActualPoly()
3299       Объявляет — FPoly SavePoly1 = *Poly;
3301       Цикл — for( int32 v = 0 ; v < Poly->Vertices.Num() ; ++v )
3303         Вызывает Quad.AddUnique( (FVector)Poly->Vertices[v] )
3307       Если (Quad.Num() == 3)
3309         Переходит к следующей итерации — continue;
3314       Объявляет — FPoly* NewPoly;
3316       Записывает в NewPoly значение new( gp->GetParentObject()->GetActualBrush()->Brush->Polys->Element )FPoly()
3318       Вызывает NewPoly->Init()
3319       Операция — new(NewPoly->Vertices) FVector3f(Quad[2])
3320       Операция — new(NewPoly->Vertices) FVector3f(Quad[1])
3321       Операция — new(NewPoly->Vertices) FVector3f(Quad[3])
3323       Записывает в NewPoly->Base значение SavePoly0.Base
3324       Записывает в NewPoly->Material значение SavePoly0.Material
3325       Записывает в NewPoly->PolyFlags значение SavePoly0.PolyFlags
3326       Записывает в NewPoly->TextureU значение SavePoly0.TextureU
3327       Записывает в NewPoly->TextureV значение SavePoly0.TextureV
3328       Записывает в NewPoly->Normal значение FVector3f::ZeroVector
3329       Вызывает NewPoly->Finalize(go->GetActualBrush(),1)
3331       Записывает в NewPoly значение new( gp->GetParentObject()->GetActualBrush()->Brush->Polys->Element )FPoly()
3333       Вызывает NewPoly->Init()
3334       Операция — new(NewPoly->Vertices) FVector3f(Quad[3])
3335       Операция — new(NewPoly->Vertices) FVector3f(Quad[1])
3336       Операция — new(NewPoly->Vertices) FVector3f(Quad[0])
3338       Записывает в NewPoly->Base значение SavePoly1.Base
3339       Записывает в NewPoly->Material значение SavePoly1.Material
3340       Записывает в NewPoly->PolyFlags значение SavePoly1.PolyFlags
3341       Записывает в NewPoly->TextureU значение SavePoly1.TextureU
3342       Записывает в NewPoly->TextureV значение SavePoly1.TextureV
3343       Записывает в NewPoly->Normal значение FVector3f::ZeroVector
3344       Вызывает NewPoly->Finalize(go->GetActualBrush(),1)
3348       Цикл — for( int32 p = 0 ; p < ge->ParentPolyIndices.Num() ; ++p )
3350         Объявляет — FGeomPoly* GeomPoly = &go->PolyPool[ ge->ParentPolyIndices[p] ];
3352         Обновляет go->GetActualBrush()->Brush->Polys->Element[GeomPoly->ActualPolyIndex].PolyFlags операцией |= с PF_GeomMarked
3359   Цикл — for( int32 p = 0 ; p < go->GetActualBrush()->Brush->Polys->Element.Num() ; ++p )
3361     Если ( (go->GetActualBrush()->Brush->Polys->Element[ p ].PolyFlags&PF_GeomMarked) > 0 )
3363       Вызывает go->GetActualBrush()->Brush->Polys->Element.RemoveAt( p )
3364       Записывает в p значение -1
3369 Вызывает mode->FinalizeSourceData()
3370 Вызывает mode->GetFromSource()
3372 Вызывает GEditor->RebuildAlteredBSP()
3374 Возвращает true
```

<a id="sym-172040"></a>

## UGeomModifier_Weld::UGeomModifier_Weld

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 3377 · function

```
UGeomModifier_Weld::UGeomModifier_Weld(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3377–3384

```
3378 Инициализирует — : Super(ObjectInitializer)
3380 Записывает в Description значение NSLOCTEXT("UnrealEd", "Weld", "Weld")
3381 Записывает в Tooltip значение NSLOCTEXT("UnrealEd.GeomModifier_Weld", "Tooltip", "Merge all selected vertices to the first selected vertex.")
3382 Записывает в bPushButton значение true
3383 Записывает в ToolbarIconName значение TEXT("GeometryMode.WeldTool")
```

<a id="sym-172041"></a>

## UGeomModifier_Weld::SupportsCurrentSelection

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 3387 · function

```
bool UGeomModifier_Weld::SupportsCurrentSelection()
```

AST · строки 3387–3391

```
3389 Объявляет — FEdModeGeometry* Mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
3390 Возвращает Mode != nullptr && (Mode->HaveVerticesSelected() && !Mode->HaveEdgesSelected() && !Mode->HavePolygonsSelected())
```

<a id="sym-172042"></a>

## UGeomModifier_Weld::OnApply

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 3393 · function

```
bool UGeomModifier_Weld::OnApply()
```

AST · строки 3393–3454

```
3395 Объявляет — FEdModeGeometry* mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
3399 Цикл — for( FEdModeGeometry::TGeomObjectIterator Itor( mode->GeomObjectItor() ) ; Itor ; ++Itor )
3401   Объявляет — FGeomObjectPtr go = *Itor;
3403   Вызывает go->CompileSelectionOrder()
3405   Если ( go->SelectionOrder.Num() > 1 )
3408     Объявляет — FGeomVertex* FirstSel = (FGeomVertex*)go->SelectionOrder[0];
3411     Цикл — for( int32 v = 1 ; v < go->SelectionOrder.Num() ; ++v )
3413       Объявляет — FGeomVertex* gv = (FGeomVertex*)go->SelectionOrder[v];
3415       Если ( gv->IsSelected() )
3417         Записывает в gv->X значение FirstSel->X
3418         Записывает в gv->Y значение FirstSel->Y
3419         Записывает в gv->Z значение FirstSel->Z
3423     Вызывает go->SendToSource()
3428 Вызывает mode->FinalizeSourceData()
3429 Вызывает mode->GetFromSource()
3432 Вызывает GEditor->RebuildAlteredBSP()
3435 Цикл — for( FEdModeGeometry::TGeomObjectIterator Itor( mode->GeomObjectItor() ) ; Itor ; ++Itor )
3437   Объявляет — FGeomObjectPtr go = *Itor;
3438   Вызывает go->CompileSelectionOrder()
3440   Объявляет — ABrush* Actor = go->GetActualBrush();
3442   Вызывает StoreCurrentGeomSelections( Actor->SavedSelections , go )
3444   Вызывает go->SelectNone()
3445   Объявляет — int32 res = go->SetPivotFromSelectionArray( Actor->SavedSelections );
3446   Если ( res == INDEX_NONE )
3448     Объявляет — FEditorModeTools& Tools = GLevelEditorModeTools();
3449     Вызывает Tools.SetPivotLocation( Actor->GetActorLocation() , false )
3451   Вызывает go->ForceLastSelectionIndex( res )
3453 Возвращает true
```

<a id="sym-172043"></a>

## FGeomBase::FGeomBase

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 23 · prototype

```
FGeomBase::FGeomBase()
```

[Разбор связанной реализации](symbols-0172.md#sym-171782)

<a id="sym-172044"></a>

## FGeomBase::~FGeomBase

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 24 · prototype

```
FGeomBase::~FGeomBase()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-172045"></a>

## FGeomBase::Select

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 27 · prototype

```
void FGeomBase::Select(bool InSelect=1)
```

[Разбор связанной реализации](symbols-0172.md#sym-171783)

Комментарий исходника

```
Does nothing if not in geometry mode.
```

<a id="sym-172046"></a>

## FGeomBase::IsSelected

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 29 · function

```
bool FGeomBase::IsSelected() const
```

Результат определяет оператор > для левого операнда SelectionIndex и правого операнда INDEX_NONE.

AST · строки 29–29

```
29 Возвращает SelectionIndex > INDEX_NONE
```

<a id="sym-172047"></a>

## FGeomBase::GetSelectionIndex

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 30 · function

```
int32 FGeomBase::GetSelectionIndex() const
```

AST · строки 30–30

```
30 Возвращает SelectionIndex
```

<a id="sym-172048"></a>

## FGeomBase::ForceSelectionIndex

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 36 · function

```
void FGeomBase::ForceSelectionIndex(int32 InSelectionIndex)
```

Выполняет присваивание SelectionIndex из InSelectionIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в SelectionIndex значение InSelectionIndex
```

<a id="sym-172049"></a>

## FGeomBase::GetMidPoint

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 39 · prototype

```
FVector FGeomBase::GetMidPoint() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-172050"></a>

## FGeomBase::GetWidgetLocation

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 42 · function

```
FVector FGeomBase::GetWidgetLocation()
```

AST · строки 42–42

```
42 Возвращает FVector::ZeroVector
```

<a id="sym-172051"></a>

## FGeomBase::GetWidgetRotation

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 45 · function

```
FRotator FGeomBase::GetWidgetRotation() const
```

Возвращает результат Normal.Rotation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает Normal.Rotation()
```

<a id="sym-172052"></a>

## FGeomBase::GetParentObject

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 48 · prototype

```
FGeomObjectPtr FGeomBase::GetParentObject()
```

[Разбор связанной реализации](symbols-0172.md#sym-171784)

Комментарий исходника

```
@{
```

<a id="sym-172053"></a>

## FGeomBase::GetParentObject

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 49 · prototype

```
const FGeomObjectPtr FGeomBase::GetParentObject() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171785)

<a id="sym-172054"></a>

## FGeomBase::IsVertex

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 53 · function

```
bool FGeomBase::IsVertex() const
```

AST · строки 53–53

```
53 Возвращает 0
```

<a id="sym-172055"></a>

## FGeomBase::GetNormal

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 56 · function

```
const FVector & FGeomBase::GetNormal() const
```

Границы Ctags · строки 56–56

```
56 Возвращает Normal
```

<a id="sym-172056"></a>

## FGeomBase::GetMid

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 57 · function

```
const FVector & FGeomBase::GetMid() const
```

Границы Ctags · строки 57–57

```
57 Возвращает Mid
```

<a id="sym-172057"></a>

## FGeomBase::GetParentObjectIndex

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 59 · function

```
int32 FGeomBase::GetParentObjectIndex() const
```

AST · строки 59–59

```
59 Возвращает ParentObjectIndex
```

<a id="sym-172058"></a>

## FGeomBase::SetNormal

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 63 · function

```
void FGeomBase::SetNormal(const FVector & InNormal)
```

Выполняет присваивание Normal из InNormal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–63

```
63 Записывает в Normal значение InNormal
```

<a id="sym-172059"></a>

## FGeomBase::SetMid

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 64 · function

```
void FGeomBase::SetMid(const FVector & InMid)
```

Выполняет присваивание Mid из InMid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–64

```
64 Записывает в Mid значение InMid
```

<a id="sym-172060"></a>

## FGeomBase::SetParentObjectIndex

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 66 · function

```
void FGeomBase::SetParentObjectIndex(int32 InParentObjectIndex)
```

Выполняет присваивание ParentObjectIndex из InParentObjectIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–66

```
66 Записывает в ParentObjectIndex значение InParentObjectIndex
```

<a id="sym-172061"></a>

## FPolyVertexIndex::FPolyVertexIndex

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 91 · function

```
FPolyVertexIndex::FPolyVertexIndex()
```

AST · строки 91–94

```
93 Записывает в PolyIndex значение VertexIndex = INDEX_NONE
```

<a id="sym-172062"></a>

## FPolyVertexIndex::FPolyVertexIndex

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 95 · function

```
FPolyVertexIndex::FPolyVertexIndex(int32 InPolyIndex,int32 InVertexIndex)
```

AST · строки 95–99

```
97 Записывает в PolyIndex значение InPolyIndex
98 Записывает в VertexIndex значение InVertexIndex
```

<a id="sym-172063"></a>

## FPolyVertexIndex::operator ==

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 103 · function

```
bool FPolyVertexIndex::operator ==(const FPolyVertexIndex & In) const
```

AST · строки 103–112

```
105 Если ( In.PolyIndex != PolyIndex || In.VertexIndex != VertexIndex )
108   Возвращает 0
111 Возвращает 1
```

<a id="sym-172064"></a>

## FGeomVertex::FGeomVertex

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 123 · prototype

```
FGeomVertex::FGeomVertex()
```

[Разбор связанной реализации](symbols-0172.md#sym-171788)

<a id="sym-172065"></a>

## FGeomVertex::GetWidgetLocation

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 125 · prototype

```
FVector FGeomVertex::GetWidgetLocation()
```

[Разбор связанной реализации](symbols-0172.md#sym-171789)

<a id="sym-172066"></a>

## FGeomVertex::GetWidgetRotation

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 127 · prototype

```
FRotator FGeomVertex::GetWidgetRotation() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171792)

<a id="sym-172067"></a>

## FGeomVertex::GetMidPoint

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 129 · prototype

```
FVector FGeomVertex::GetMidPoint() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171790)

<a id="sym-172068"></a>

## FGeomVertex::IsVertex

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 131 · function

```
bool FGeomVertex::IsVertex() const
```

AST · строки 131–131

```
131 Возвращает 1
```

<a id="sym-172069"></a>

## FGeomVertex::GetActualVertex

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 135 · prototype

```
FVector3f * FGeomVertex::GetActualVertex(FPolyVertexIndex & InPVI)
```

[Разбор связанной реализации](symbols-0172.md#sym-171791)

<a id="sym-172070"></a>

## FGeomVertex::operator =

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 144 · function

```
FGeomVertex & FGeomVertex::operator =(const FVector3f & In)
```

Границы Ctags · строки 144–150

```
146 Записывает в X значение In.X
147 Записывает в Y значение In.Y
148 Записывает в Z значение In.Z
149 Возвращает *this
```

<a id="sym-172071"></a>

## FGeomEdge::FGeomEdge

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 161 · prototype

```
FGeomEdge::FGeomEdge()
```

[Разбор связанной реализации](symbols-0172.md#sym-171793)

<a id="sym-172072"></a>

## FGeomEdge::GetWidgetLocation

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 163 · prototype

```
FVector FGeomEdge::GetWidgetLocation()
```

[Разбор связанной реализации](symbols-0172.md#sym-171795)

<a id="sym-172073"></a>

## FGeomEdge::GetMidPoint

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 165 · prototype

```
FVector FGeomEdge::GetMidPoint() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171796)

<a id="sym-172074"></a>

## FGeomEdge::IsSameEdge

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 168 · prototype

```
bool FGeomEdge::IsSameEdge(const FGeomEdge & InEdge) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171794)

Комментарий исходника

```
Returns true if InEdge matches this edge, independant of winding.
```

<a id="sym-172075"></a>

## FGeomPoly::FGeomPoly

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 188 · prototype

```
FGeomPoly::FGeomPoly()
```

[Разбор связанной реализации](symbols-0172.md#sym-171797)

<a id="sym-172076"></a>

## FGeomPoly::GetWidgetLocation

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 190 · prototype

```
FVector FGeomPoly::GetWidgetLocation()
```

[Разбор связанной реализации](symbols-0172.md#sym-171798)

<a id="sym-172077"></a>

## FGeomPoly::GetMidPoint

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 192 · prototype

```
FVector FGeomPoly::GetMidPoint() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171799)

<a id="sym-172078"></a>

## FGeomPoly::GetActualPoly

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 199 · prototype

```
FPoly * FGeomPoly::GetActualPoly()
```

[Разбор связанной реализации](symbols-0172.md#sym-171800)

<a id="sym-172079"></a>

## FGeomPoly::operator ==

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 204 · function

```
bool FGeomPoly::operator ==(const FGeomPoly & In) const
```

AST · строки 204–222

```
206 Если ( In.ActualPolyIndex != ActualPolyIndex || In.ParentObjectIndex != ParentObjectIndex || In.EdgeIndices.Num() != EdgeIndices.Num() )
210   Возвращает 0
213 Цикл — for( int32 x = 0 ; x < EdgeIndices.Num() ; ++x )
215   Если ( EdgeIndices[x] != In.EdgeIndices[x] )
217     Возвращает 0
221 Возвращает 1
```

<a id="sym-172080"></a>

## FGeomObject::FGeomObject

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 233 · prototype

```
FGeomObject::FGeomObject()
```

[Разбор связанной реализации](symbols-0172.md#sym-171801)

<a id="sym-172081"></a>

## FGeomObject::GetMidPoint

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 235 · prototype

```
FVector FGeomObject::GetMidPoint() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171811)

<a id="sym-172082"></a>

## FGeomObject::GetActualBrush

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 239 · function

```
ABrush * FGeomObject::GetActualBrush()
```

AST · строки 239–239

```
239 Возвращает ActualBrush
```

<a id="sym-172083"></a>

## FGeomObject::GetActualBrush

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 240 · function

```
const ABrush * FGeomObject::GetActualBrush() const
```

AST · строки 240–240

```
240 Возвращает ActualBrush
```

<a id="sym-172084"></a>

## FGeomObject::DirtySelectionOrder

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 259 · function

```
void FGeomObject::DirtySelectionOrder()
```

Выполняет присваивание bSelectionOrderDirty из 1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 259–259

```
259 Записывает в bSelectionOrderDirty значение 1
```

<a id="sym-172085"></a>

## FGeomObject::CompileSelectionOrder

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 268 · prototype

```
void FGeomObject::CompileSelectionOrder()
```

[Разбор связанной реализации](symbols-0172.md#sym-171815)

<a id="sym-172086"></a>

## FGeomObject::CompileUniqueEdgeArray

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 283 · prototype

```
void FGeomObject::CompileUniqueEdgeArray(TArray<FGeomEdge> * InEdges)
```

[Разбор связанной реализации](symbols-0172.md#sym-171816)

Комментарий исходника

```
Compiles a list of unique edges.  This runs through the edge pool
and only adds edges into the pool that aren't already there (the
difference being that this routine counts edges that share the same
vertices, but are wound backwards to each other, as being equal).

@param	InEdges		The edge array to fill up.
```

<a id="sym-172087"></a>

## FGeomObject::ComputeData

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 286 · prototype

```
void FGeomObject::ComputeData()
```

[Разбор связанной реализации](symbols-0172.md#sym-171809)

Комментарий исходника

```
Tells the object to recompute all of it's internal data.
```

<a id="sym-172088"></a>

## FGeomObject::ClearData

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 289 · prototype

```
void FGeomObject::ClearData()
```

[Разбор связанной реализации](symbols-0172.md#sym-171810)

Комментарий исходника

```
Erases all current data for this object.
```

<a id="sym-172089"></a>

## FGeomObject::GetWidgetLocation

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 291 · prototype

```
FVector FGeomObject::GetWidgetLocation()
```

[Разбор связанной реализации](symbols-0172.md#sym-171802)

<a id="sym-172090"></a>

## FGeomObject::AddVertexToPool

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 292 · prototype

```
int32 FGeomObject::AddVertexToPool(int32 InObjectIndex,int32 InParentPolyIndex,int32 InPolyIndex,int32 InVertexIndex)
```

[Разбор связанной реализации](symbols-0172.md#sym-171803)

<a id="sym-172091"></a>

## FGeomObject::AddEdgeToPool

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 293 · prototype

```
int32 FGeomObject::AddEdgeToPool(FGeomPoly * InPoly,int32 InParentPolyIndex,int32 InVectorIdxA,int32 InVectorIdxB)
```

[Разбор связанной реализации](symbols-0172.md#sym-171804)

<a id="sym-172092"></a>

## FGeomObject::GetFromSource

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 294 · prototype

```
void FGeomObject::GetFromSource()
```

[Разбор связанной реализации](symbols-0172.md#sym-171805)

<a id="sym-172093"></a>

## FGeomObject::SendToSource

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 295 · prototype

```
void FGeomObject::SendToSource()
```

[Разбор связанной реализации](symbols-0172.md#sym-171807)

<a id="sym-172094"></a>

## FGeomObject::FinalizeSourceData

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 296 · prototype

```
bool FGeomObject::FinalizeSourceData()
```

[Разбор связанной реализации](symbols-0172.md#sym-171808)

<a id="sym-172095"></a>

## FGeomObject::GetObjectIndex

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 297 · prototype

```
int32 FGeomObject::GetObjectIndex()
```

[Разбор связанной реализации](symbols-0172.md#sym-171806)

<a id="sym-172096"></a>

## FGeomObject::SelectNone

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 299 · prototype

```
void FGeomObject::SelectNone()
```

[Разбор связанной реализации](symbols-0172.md#sym-171813)

<a id="sym-172097"></a>

## FGeomObject::GetNewSelectionIndex

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 300 · prototype

```
int32 FGeomObject::GetNewSelectionIndex()
```

[Разбор связанной реализации](symbols-0172.md#sym-171812)

<a id="sym-172098"></a>

## FGeomObject::ForceLastSelectionIndex

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 306 · function

```
void FGeomObject::ForceLastSelectionIndex(int32 InLastSelectionIndex)
```

Выполняет присваивание LastSelectionIndex из InLastSelectionIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 306–306

```
306 Записывает в LastSelectionIndex значение InLastSelectionIndex
```

<a id="sym-172099"></a>

## FGeomObject::AddReferencedObjects

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 308 · prototype

```
void FGeomObject::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0172.md#sym-171817)

<a id="sym-172100"></a>

## FGeomObject::GetReferencerName

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 309 · prototype

```
FString FGeomObject::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171818)

<a id="sym-172101"></a>

## FGeomObject::SetPivotFromSelectionArray

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 316 · prototype

```
int32 FGeomObject::SetPivotFromSelectionArray(TArray<struct FGeomSelection> & SelectionArray)
```

[Разбор связанной реализации](symbols-0172.md#sym-171786)

Комментарий исходника

```
Set the pivot position based on the 'highest' selected object (vertex/edge/poly) in the given selection array
@param SelectionArray - The array of selections
@return The index of the array entry used for setting the pivot. Returns INDEX_NONE if pivot not set
```

<a id="sym-172102"></a>

## FGeomObject::UpdateFromSelectionArray

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 321 · prototype

```
void FGeomObject::UpdateFromSelectionArray(TArray<struct FGeomSelection> & SelectionArray)
```

[Разбор связанной реализации](symbols-0172.md#sym-171787)

Комментарий исходника

```
Update the selection state based on the passed in array
```

<a id="sym-172103"></a>

## HGeomPolyProxy::DECLARE_HIT_PROXY

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 339 · prototype

```
HGeomPolyProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-172104"></a>

## HGeomPolyProxy::HGeomPolyProxy

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 344 · function

```
HGeomPolyProxy::HGeomPolyProxy(FGeomObjectPtr InGeomObject,int32 InPolyIndex)
```

AST · строки 344–348

```
344 Инициализирует — : HHitProxy(HPP_UI), GeomObjectWeakPtr(InGeomObject), PolyIndex(InPolyIndex)
348 Пустое тело функции.
```

<a id="sym-172105"></a>

## HGeomPolyProxy::GetGeomObject

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 350 · function

```
FGeomObject * HGeomPolyProxy::GetGeomObject()
```

AST · строки 350–350

```
350 Возвращает GeomObjectWeakPtr.IsValid() ? GeomObjectWeakPtr.Pin().Get() : nullptr
```

<a id="sym-172106"></a>

## HGeomPolyProxy::GetMouseCursor

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 352 · function

```
EMouseCursor::Type HGeomPolyProxy::GetMouseCursor()
```

AST · строки 352–355

```
354 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-172107"></a>

## HGeomPolyProxy::AlwaysAllowsTranslucentPrimitives

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 365 · function

```
bool HGeomPolyProxy::AlwaysAllowsTranslucentPrimitives() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 365–368

```
367 Возвращает true
```

<a id="sym-172108"></a>

## HGeomEdgeProxy::DECLARE_HIT_PROXY

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 376 · prototype

```
HGeomEdgeProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-172109"></a>

## HGeomEdgeProxy::HGeomEdgeProxy

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 382 · function

```
HGeomEdgeProxy::HGeomEdgeProxy(FGeomObjectPtr InGeomObject,int32 InEdgeIndex)
```

AST · строки 382–386

```
382 Инициализирует — : HHitProxy(HPP_UI), GeomObjectWeakPtr(InGeomObject), EdgeIndex(InEdgeIndex)
386 Пустое тело функции.
```

<a id="sym-172110"></a>

## HGeomEdgeProxy::GetGeomObject

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 388 · function

```
FGeomObject * HGeomEdgeProxy::GetGeomObject()
```

AST · строки 388–388

```
388 Возвращает GeomObjectWeakPtr.IsValid() ? GeomObjectWeakPtr.Pin().Get() : nullptr
```

<a id="sym-172111"></a>

## HGeomEdgeProxy::GetMouseCursor

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 390 · function

```
EMouseCursor::Type HGeomEdgeProxy::GetMouseCursor()
```

AST · строки 390–393

```
392 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-172112"></a>

## HGeomEdgeProxy::AlwaysAllowsTranslucentPrimitives

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 403 · function

```
bool HGeomEdgeProxy::AlwaysAllowsTranslucentPrimitives() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 403–406

```
405 Возвращает true
```

<a id="sym-172113"></a>

## HGeomVertexProxy::DECLARE_HIT_PROXY

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 416 · prototype

```
HGeomVertexProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-172114"></a>

## HGeomVertexProxy::HGeomVertexProxy

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 421 · function

```
HGeomVertexProxy::HGeomVertexProxy(FGeomObjectPtr InGeomObject,int32 InVertexIndex)
```

AST · строки 421–425

```
421 Инициализирует — : HHitProxy(HPP_UI), GeomObjectWeakPtr(InGeomObject), VertexIndex(InVertexIndex)
425 Пустое тело функции.
```

<a id="sym-172115"></a>

## HGeomVertexProxy::GetGeomObject

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 427 · function

```
FGeomObject * HGeomVertexProxy::GetGeomObject()
```

AST · строки 427–427

```
427 Возвращает GeomObjectWeakPtr.IsValid() ? GeomObjectWeakPtr.Pin().Get() : nullptr
```

<a id="sym-172116"></a>

## HGeomVertexProxy::GetMouseCursor

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 429 · function

```
EMouseCursor::Type HGeomVertexProxy::GetMouseCursor()
```

AST · строки 429–432

```
431 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-172117"></a>

## HGeomVertexProxy::AlwaysAllowsTranslucentPrimitives

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/EditorGeometry.h, строка 442 · function

```
bool HGeomVertexProxy::AlwaysAllowsTranslucentPrimitives() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 442–445

```
444 Возвращает true
```

<a id="sym-172118"></a>

## FEdModeGeometry::FEdModeGeometry

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 37 · prototype

```
FEdModeGeometry::FEdModeGeometry()
```

[Разбор связанной реализации](symbols-0172.md#sym-171820)

<a id="sym-172119"></a>

## FEdModeGeometry::Create

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 53 · prototype

```
TSharedRef<FEdModeGeometry> FEdModeGeometry::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-172120"></a>

## FEdModeGeometry::~FEdModeGeometry

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 54 · prototype

```
FEdModeGeometry::~FEdModeGeometry()
```

[Разбор связанной реализации](symbols-0172.md#sym-171821)

<a id="sym-172121"></a>

## FEdModeGeometry::Render

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 57 · prototype

```
void FEdModeGeometry::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0172.md#sym-171822)

Комментарий исходника

```
FEdMode interface
```

<a id="sym-172122"></a>

## FEdModeGeometry::ShowModeWidgets

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 58 · prototype

```
bool FEdModeGeometry::ShowModeWidgets() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171823)

<a id="sym-172123"></a>

## FEdModeGeometry::UsesToolkits

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 59 · prototype

```
bool FEdModeGeometry::UsesToolkits() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171827)

<a id="sym-172124"></a>

## FEdModeGeometry::ShouldDrawBrushWireframe

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 60 · prototype

```
bool FEdModeGeometry::ShouldDrawBrushWireframe(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171824)

<a id="sym-172125"></a>

## FEdModeGeometry::GetCustomDrawingCoordinateSystem

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 61 · prototype

```
bool FEdModeGeometry::GetCustomDrawingCoordinateSystem(FMatrix & InMatrix,void * InData)
```

[Разбор связанной реализации](symbols-0172.md#sym-171825)

<a id="sym-172126"></a>

## FEdModeGeometry::GetCustomInputCoordinateSystem

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 62 · prototype

```
bool FEdModeGeometry::GetCustomInputCoordinateSystem(FMatrix & InMatrix,void * InData)
```

[Разбор связанной реализации](symbols-0172.md#sym-171826)

<a id="sym-172127"></a>

## FEdModeGeometry::Enter

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 63 · prototype

```
void FEdModeGeometry::Enter()
```

[Разбор связанной реализации](symbols-0172.md#sym-171828)

<a id="sym-172128"></a>

## FEdModeGeometry::Exit

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 64 · prototype

```
void FEdModeGeometry::Exit()
```

[Разбор связанной реализации](symbols-0172.md#sym-171829)

<a id="sym-172129"></a>

## FEdModeGeometry::ActorSelectionChangeNotify

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 65 · prototype

```
void FEdModeGeometry::ActorSelectionChangeNotify()
```

[Разбор связанной реализации](symbols-0172.md#sym-171830)

<a id="sym-172130"></a>

## FEdModeGeometry::MapChangeNotify

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 66 · prototype

```
void FEdModeGeometry::MapChangeNotify()
```

[Разбор связанной реализации](symbols-0172.md#sym-171831)

<a id="sym-172131"></a>

## FEdModeGeometry::SelectionChanged

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 67 · prototype

```
void FEdModeGeometry::SelectionChanged()
```

[Разбор связанной реализации](symbols-0172.md#sym-171848)

<a id="sym-172132"></a>

## FEdModeGeometry::GetWidgetLocation

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 68 · prototype

```
FVector FEdModeGeometry::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171844)

<a id="sym-172133"></a>

## FEdModeGeometry::IsCompatibleWith

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 69 · prototype

```
bool FEdModeGeometry::IsCompatibleWith(FEditorModeID OtherModeID) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171845)

<a id="sym-172134"></a>

## FEdModeGeometry::ComputeBoundingBoxForViewportFocus

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 70 · prototype

```
bool FEdModeGeometry::ComputeBoundingBoxForViewportFocus(AActor * Actor,UPrimitiveComponent * PrimitiveComponent,FBox & InOutBox) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171846)

<a id="sym-172135"></a>

## FEdModeGeometry::AddReferencedObjects

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 74 · prototype

```
void FEdModeGeometry::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0172.md#sym-171832)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-172136"></a>

## FEdModeGeometry::GeometrySelectNone

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 77 · prototype

```
void FEdModeGeometry::GeometrySelectNone(bool bStoreSelection,bool bResetPivot)
```

[Разбор связанной реализации](symbols-0172.md#sym-171847)

<a id="sym-172137"></a>

## FEdModeGeometry::CountObjectsSelected

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 82 · prototype

```
int32 FEdModeGeometry::CountObjectsSelected()
```

[Разбор связанной реализации](symbols-0172.md#sym-171833)

Комментарий исходника

```
Returns the number of objects that are selected.
```

<a id="sym-172138"></a>

## FEdModeGeometry::CountSelectedPolygons

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 87 · prototype

```
int32 FEdModeGeometry::CountSelectedPolygons()
```

[Разбор связанной реализации](symbols-0172.md#sym-171834)

Комментарий исходника

```
Returns the number of polygons that are selected.
```

<a id="sym-172139"></a>

## FEdModeGeometry::GetSelectedPolygons

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 94 · prototype

```
void FEdModeGeometry::GetSelectedPolygons(TArray<FGeomPoly * > & InPolygons) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171835)

Комментарий исходника

```
Returns the polygons that are selected.

@param	InPolygons	An array to fill with the selected polygons.
```

<a id="sym-172140"></a>

## FEdModeGeometry::HavePolygonsSelected

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 99 · prototype

```
bool FEdModeGeometry::HavePolygonsSelected()
```

[Разбор связанной реализации](symbols-0172.md#sym-171836)

Комментарий исходника

```
Returns true if the user has polygons selected.
```

<a id="sym-172141"></a>

## FEdModeGeometry::CountSelectedEdges

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 104 · prototype

```
int32 FEdModeGeometry::CountSelectedEdges()
```

[Разбор связанной реализации](symbols-0172.md#sym-171837)

Комментарий исходника

```
Returns the number of edges that are selected.
```

<a id="sym-172142"></a>

## FEdModeGeometry::GetSelectedEdges

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 111 · prototype

```
void FEdModeGeometry::GetSelectedEdges(TArray<FGeomEdge * > & InEdges) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171839)

Комментарий исходника

```
Returns the edges that are selected.

@param	InEdges	An array to fill with the selected edges.
```

<a id="sym-172143"></a>

## FEdModeGeometry::HaveEdgesSelected

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 116 · prototype

```
bool FEdModeGeometry::HaveEdgesSelected()
```

[Разбор связанной реализации](symbols-0172.md#sym-171838)

Комментарий исходника

```
Returns true if the user has edges selected.
```

<a id="sym-172144"></a>

## FEdModeGeometry::CountSelectedVertices

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 121 · prototype

```
int32 FEdModeGeometry::CountSelectedVertices()
```

[Разбор связанной реализации](symbols-0172.md#sym-171840)

Комментарий исходника

```
Returns the number of vertices that are selected.
```

<a id="sym-172145"></a>

## FEdModeGeometry::HaveVerticesSelected

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 126 · prototype

```
bool FEdModeGeometry::HaveVerticesSelected()
```

[Разбор связанной реализации](symbols-0172.md#sym-171841)

Комментарий исходника

```
Returns true if the user has vertices selected.
```

<a id="sym-172146"></a>

## FEdModeGeometry::GetSelectedVertices

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 131 · prototype

```
void FEdModeGeometry::GetSelectedVertices(TArray<FGeomVertex * > & InVerts) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171842)

Комментарий исходника

```
Fills an array with all selected vertices.
```

<a id="sym-172147"></a>

## FEdModeGeometry::GetSelectionState

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 138 · prototype

```
int32 FEdModeGeometry::GetSelectionState()
```

[Разбор связанной реализации](symbols-0172.md#sym-171843)

Комментарий исходника

```
Utility function that allow you to poll and see if certain sub elements are currently selected.

Returns a combination of the flags in EGeomSelectionStatus.
```

<a id="sym-172148"></a>

## FEdModeGeometry::CacheSelectedData

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 145 · prototype

```
bool FEdModeGeometry::CacheSelectedData(TArray<HGeomMidPoints> & raGeomData,const FGeomObject & rGeomObject) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171852)

Комментарий исходника

```
Cache all the selected geometry on the object, and add to the array if any is found

Return true if new object has been added to the array.
```

<a id="sym-172149"></a>

## FEdModeGeometry::FindFromCache

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 152 · prototype

```
bool FEdModeGeometry::FindFromCache(TArray<HGeomMidPoints> & raGeomData,FGeomObject & rGeomObject,TArray<FGeomBase * > & raSelectedGeom) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171853)

Комментарий исходника

```
Attempt to find all the new geometry using the cached data, and cache those new ones out

Return true everything was found (or there was nothing to find)
```

<a id="sym-172150"></a>

## FEdModeGeometry::SelectCachedData

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 159 · prototype

```
bool FEdModeGeometry::SelectCachedData(TArray<FGeomBase * > & raSelectedGeom) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171854)

Комментарий исходника

```
Select all the verts/edges/polys that were found

Return true if successful
```

<a id="sym-172151"></a>

## FEdModeGeometry::GetFromSource

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 164 · prototype

```
void FEdModeGeometry::GetFromSource()
```

[Разбор связанной реализации](symbols-0172.md#sym-171855)

Комментарий исходника

```
Compiles geometry mode information from the selected brushes.
```

<a id="sym-172152"></a>

## FEdModeGeometry::SendToSource

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 169 · prototype

```
void FEdModeGeometry::SendToSource()
```

[Разбор связанной реализации](symbols-0172.md#sym-171856)

Комментарий исходника

```
Changes the source brushes to match the current geometry data.
```

<a id="sym-172153"></a>

## FEdModeGeometry::FinalizeSourceData

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 170 · prototype

```
bool FEdModeGeometry::FinalizeSourceData()
```

[Разбор связанной реализации](symbols-0172.md#sym-171857)

<a id="sym-172154"></a>

## FEdModeGeometry::PostUndo

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 171 · prototype

```
void FEdModeGeometry::PostUndo()
```

[Разбор связанной реализации](symbols-0172.md#sym-171858)

<a id="sym-172155"></a>

## FEdModeGeometry::ExecDelete

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 172 · prototype

```
bool FEdModeGeometry::ExecDelete()
```

[Разбор связанной реализации](symbols-0172.md#sym-171859)

<a id="sym-172156"></a>

## FEdModeGeometry::UpdateInternalData

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 173 · prototype

```
void FEdModeGeometry::UpdateInternalData()
```

[Разбор связанной реализации](symbols-0172.md#sym-171860)

<a id="sym-172157"></a>

## FEdModeGeometry::RenderPoly

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 175 · prototype

```
void FEdModeGeometry::RenderPoly(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0172.md#sym-171849)

<a id="sym-172158"></a>

## FEdModeGeometry::RenderEdge

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 176 · prototype

```
void FEdModeGeometry::RenderEdge(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0172.md#sym-171850)

<a id="sym-172159"></a>

## FEdModeGeometry::RenderVertex

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 177 · prototype

```
void FEdModeGeometry::RenderVertex(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0172.md#sym-171851)

<a id="sym-172160"></a>

## FEdModeGeometry::ShowModifierWindow

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 179 · prototype

```
void FEdModeGeometry::ShowModifierWindow(bool bShouldShow)
```

Реализация для этой записи пока не установлена.

<a id="sym-172161"></a>

## FEdModeGeometry::GeomObjectItor

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 186 · function

```
TGeomObjectIterator FEdModeGeometry::GeomObjectItor()
```

Возвращает результат TGeomObjectIterator с аргументами  GeomObjects . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–186

```
186 Возвращает TGeomObjectIterator( GeomObjects )
```

<a id="sym-172162"></a>

## FEdModeGeometry::GeomObjectConstItor

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 187 · function

```
TGeomObjectConstIterator FEdModeGeometry::GeomObjectConstItor() const
```

Возвращает результат TGeomObjectConstIterator с аргументами  GeomObjects . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–187

```
187 Возвращает TGeomObjectConstIterator( GeomObjects )
```

<a id="sym-172163"></a>

## FEdModeGeometry::GetGeomObject

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 190 · function

```
FGeomObjectPtr FEdModeGeometry::GetGeomObject(int32 Index)
```

AST · строки 190–190

```
190 Возвращает GeomObjects[ Index ]
```

<a id="sym-172164"></a>

## FEdModeGeometry::GetGeomObject

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 191 · function

```
const FGeomObjectPtr FEdModeGeometry::GetGeomObject(int32 Index) const
```

AST · строки 191–191

```
191 Возвращает GeomObjects[ Index ]
```

<a id="sym-172165"></a>

## FModeTool_GeometryModify::FModeTool_GeometryModify

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 214 · prototype

```
FModeTool_GeometryModify::FModeTool_GeometryModify()
```

[Разбор связанной реализации](symbols-0172.md#sym-171864)

<a id="sym-172166"></a>

## FModeTool_GeometryModify::GetName

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 216 · function

```
FString FModeTool_GeometryModify::GetName() const
```

Возвращает результат TEXT с аргументами "Modifier". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–216

```
216 Возвращает TEXT("Modifier")
```

<a id="sym-172167"></a>

## FModeTool_GeometryModify::SetCurrentModifier

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 218 · prototype

```
void FModeTool_GeometryModify::SetCurrentModifier(UGeomModifier * InModifier)
```

[Разбор связанной реализации](symbols-0172.md#sym-171861)

<a id="sym-172168"></a>

## FModeTool_GeometryModify::GetCurrentModifier

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 219 · prototype

```
UGeomModifier * FModeTool_GeometryModify::GetCurrentModifier() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171862)

<a id="sym-172169"></a>

## FModeTool_GeometryModify::GetNumModifiers

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 221 · prototype

```
int32 FModeTool_GeometryModify::GetNumModifiers() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171863)

<a id="sym-172170"></a>

## FModeTool_GeometryModify::InputDelta

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 226 · prototype

```
bool FModeTool_GeometryModify::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-0172.md#sym-171869)

Комментарий исходника

```
@return		true if the delta was handled by this editor mode tool.
```

<a id="sym-172171"></a>

## FModeTool_GeometryModify::StartModify

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 228 · prototype

```
bool FModeTool_GeometryModify::StartModify()
```

[Разбор связанной реализации](symbols-0172.md#sym-171870)

<a id="sym-172172"></a>

## FModeTool_GeometryModify::EndModify

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 229 · prototype

```
bool FModeTool_GeometryModify::EndModify()
```

[Разбор связанной реализации](symbols-0172.md#sym-171871)

<a id="sym-172173"></a>

## FModeTool_GeometryModify::StartTrans

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 231 · prototype

```
void FModeTool_GeometryModify::StartTrans()
```

[Разбор связанной реализации](symbols-0172.md#sym-171872)

<a id="sym-172174"></a>

## FModeTool_GeometryModify::EndTrans

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 232 · prototype

```
void FModeTool_GeometryModify::EndTrans()
```

[Разбор связанной реализации](symbols-0172.md#sym-171873)

<a id="sym-172175"></a>

## FModeTool_GeometryModify::SelectNone

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 234 · prototype

```
void FModeTool_GeometryModify::SelectNone()
```

[Разбор связанной реализации](symbols-0172.md#sym-171865)

<a id="sym-172176"></a>

## FModeTool_GeometryModify::BoxSelect

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 235 · prototype

```
bool FModeTool_GeometryModify::BoxSelect(FBox & InBox,bool InSelect=true)
```

[Разбор связанной реализации](symbols-0172.md#sym-171866)

<a id="sym-172177"></a>

## FModeTool_GeometryModify::FrustumSelect

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 236 · prototype

```
bool FModeTool_GeometryModify::FrustumSelect(const FConvexVolume & InFrustum,FEditorViewportClient * InViewportClient,bool InSelect=true)
```

[Разбор связанной реализации](symbols-0172.md#sym-171867)

<a id="sym-172178"></a>

## FModeTool_GeometryModify::ModifierIterator

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 243 · function

```
TModifierIterator FModeTool_GeometryModify::ModifierIterator()
```

Возвращает результат TModifierIterator с аргументами  Modifiers . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–243

```
243 Возвращает TModifierIterator( Modifiers )
```

<a id="sym-172179"></a>

## FModeTool_GeometryModify::ModifierConstIterator

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 244 · function

```
TModifierConstIterator FModeTool_GeometryModify::ModifierConstIterator() const
```

Возвращает результат TModifierConstIterator с аргументами  Modifiers . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–244

```
244 Возвращает TModifierConstIterator( Modifiers )
```

<a id="sym-172180"></a>

## FModeTool_GeometryModify::GetModifier

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 247 · function

```
UGeomModifier * FModeTool_GeometryModify::GetModifier(int32 Index)
```

AST · строки 247–247

```
247 Возвращает Modifiers[ Index ]
```

<a id="sym-172181"></a>

## FModeTool_GeometryModify::GetModifier

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 248 · function

```
const UGeomModifier * FModeTool_GeometryModify::GetModifier(int32 Index) const
```

AST · строки 248–248

```
248 Возвращает Modifiers[ Index ]
```

<a id="sym-172182"></a>

## FModeTool_GeometryModify::Tick

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 251 · prototype

```
void FModeTool_GeometryModify::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-0172.md#sym-171868)

<a id="sym-172183"></a>

## FModeTool_GeometryModify::InputKey

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 254 · prototype

```
bool FModeTool_GeometryModify::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-0172.md#sym-171874)

Комментарий исходника

```
@return		true if the key was handled by this editor mode tool.
```

<a id="sym-172184"></a>

## FModeTool_GeometryModify::Render

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 256 · prototype

```
void FModeTool_GeometryModify::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0172.md#sym-171876)

<a id="sym-172185"></a>

## FModeTool_GeometryModify::DrawHUD

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 257 · prototype

```
void FModeTool_GeometryModify::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0172.md#sym-171875)

<a id="sym-172186"></a>

## FModeTool_GeometryModify::StoreAllCurrentGeomSelections

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryEdMode.h, строка 262 · prototype

```
void FModeTool_GeometryModify::StoreAllCurrentGeomSelections()
```

[Разбор связанной реализации](symbols-0172.md#sym-171877)

Комментарий исходника

```
Store the current geom selections for all geom objects
```

<a id="sym-172187"></a>

## FGeometryModeModule::StartupModule

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryModeModule.h, строка 26 · prototype

```
void FGeometryModeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0172.md#sym-171940)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-172188"></a>

## FGeometryModeModule::ShutdownModule

Plugins/Editor/GeometryMode/Source/GeometryMode/Public/GeometryModeModule.h, строка 27 · prototype

```
void FGeometryModeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0172.md#sym-171941)

<a id="sym-172189"></a>

## IMPLEMENT_MODULE

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Private/TextureAlignEdMode.cpp, строка 15 · prototype

```
IMPLEMENT_MODULE(FTextureAlignModeModule,TextureAlignMode)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-172190"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Private/TextureAlignEdMode.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTextureAlignMode,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-172191"></a>

## FTextureAlignModeModule::StartupModule

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Private/TextureAlignEdMode.cpp, строка 20 · function

```
void FTextureAlignModeModule::StartupModule()
```

AST · строки 20–26

```
22 Вызывает FEditorModeRegistry::Get().RegisterMode<FEdModeTexture>( FGeometryEditingModes::EM_TextureAlign, NSLOCTEXT("EditorModes", "TextureAlignmentMode", "Texture Alignment") )
```

<a id="sym-172192"></a>

## FTextureAlignModeModule::ShutdownModule

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Private/TextureAlignEdMode.cpp, строка 28 · function

```
void FTextureAlignModeModule::ShutdownModule()
```

AST · строки 28–31

```
30 Вызывает FEditorModeRegistry::Get().UnregisterMode(FGeometryEditingModes::EM_TextureAlign)
```

<a id="sym-172193"></a>

## FEdModeTexture::FEdModeTexture

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Private/TextureAlignEdMode.cpp, строка 37 · function

```
FEdModeTexture::FEdModeTexture()
```

AST · строки 37–43

```
38 Инициализирует — : ScopedTransaction( NULL ) , TrackingWorld( NULL )
41 Вызывает Tools.Add( new FModeTool_Texture() )
42 Вызывает SetCurrentTool( MT_Texture )
```

<a id="sym-172194"></a>

## FEdModeTexture::~FEdModeTexture

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Private/TextureAlignEdMode.cpp, строка 45 · function

```
FEdModeTexture::~FEdModeTexture()
```

Передаёт управление check с аргументами  !ScopedTransaction . Сам вызов записан как отдельная инструкция.

AST · строки 45–49

```
48 Вызывает check( !ScopedTransaction )
```

<a id="sym-172195"></a>

## FEdModeTexture::Enter

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Private/TextureAlignEdMode.cpp, строка 51 · function

```
void FEdModeTexture::Enter()
```

AST · строки 51–58

```
53 Вызывает FEdMode::Enter()
55 Объявляет — const bool bGetRawValue = true;
56 Записывает в SaveCoordSystem значение GLevelEditorModeTools().GetCoordSystem(bGetRawValue)
57 Вызывает GLevelEditorModeTools().SetCoordSystem(COORD_Local)
```

<a id="sym-172196"></a>

## FEdModeTexture::Exit

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Private/TextureAlignEdMode.cpp, строка 60 · function

```
void FEdModeTexture::Exit()
```

AST · строки 60–72

```
62 Если ( ScopedTransaction != NULL )
64   Операция — delete ScopedTransaction
65   Записывает в ScopedTransaction значение NULL
68 Вызывает FEdMode::Exit()
70 Вызывает GLevelEditorModeTools().SetCoordSystem(SaveCoordSystem)
71 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-172197"></a>

## FEdModeTexture::GetWidgetLocation

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Private/TextureAlignEdMode.cpp, строка 74 · function

```
FVector FEdModeTexture::GetWidgetLocation() const
```

AST · строки 74–88

```
76 Цикл — for ( TSelectedSurfaceIterator<> It(GetWorld()) ; It ; ++It )
78   Объявляет — FBspSurf* Surf = *It;
79   Объявляет — ABrush* BrushActor = ( ABrush* )Surf->Actor;
80   Если ( BrushActor )
82     Объявляет — FPoly* poly = &BrushActor->Brush->Polys->Element[ Surf->iBrushPoly ];
83     Возвращает BrushActor->ActorToWorld().TransformPosition( poly->GetMidPoint() )
87 Возвращает FEdMode::GetWidgetLocation()
```

<a id="sym-172198"></a>

## FEdModeTexture::ShouldDrawWidget

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Private/TextureAlignEdMode.cpp, строка 90 · function

```
bool FEdModeTexture::ShouldDrawWidget() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 90–93

```
92 Возвращает true
```

<a id="sym-172199"></a>

## FEdModeTexture::GetCustomDrawingCoordinateSystem

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Private/TextureAlignEdMode.cpp, строка 95 · function

```
bool FEdModeTexture::GetCustomDrawingCoordinateSystem(FMatrix & InMatrix,void * InData)
```

AST · строки 95–127

```
98 Вызывает GLevelEditorModeTools().SetCoordSystem(COORD_Local)
100 Объявляет — FPoly* poly = NULL;
102 Цикл — for ( TSelectedSurfaceIterator<> It(GetWorld()) ; It ; ++It )
104   Объявляет — FBspSurf* Surf = *It;
105   Объявляет — ABrush* BrushActor = ( ABrush* )Surf->Actor;
106   Если ( BrushActor )
108     Записывает в poly значение &BrushActor->Brush->Polys->Element[ Surf->iBrushPoly ]
109     Выходит из ближайшего цикла или switch — break;
113 Если ( !poly )
115   Возвращает false
118 Записывает в InMatrix значение FMatrix::Identity
120 Вызывает InMatrix.SetAxis( 2, (FVector)poly->Normal )
121 Вызывает InMatrix.SetAxis( 0, (FVector)poly->TextureU )
122 Вызывает InMatrix.SetAxis( 1, (FVector)poly->TextureV )
124 Вызывает InMatrix.RemoveScaling()
126 Возвращает true
```

<a id="sym-172200"></a>

## FEdModeTexture::GetCustomInputCoordinateSystem

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Private/TextureAlignEdMode.cpp, строка 129 · function

```
bool FEdModeTexture::GetCustomInputCoordinateSystem(FMatrix & InMatrix,void * InData)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 129–132

```
131 Возвращает false
```

<a id="sym-172201"></a>

## FEdModeTexture::GetWidgetAxisToDraw

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Private/TextureAlignEdMode.cpp, строка 134 · function

```
EAxisList::Type FEdModeTexture::GetWidgetAxisToDraw(UE::Widget::EWidgetMode InWidgetMode) const
```

AST · строки 134–147

```
136 Выбор ветви — switch( InWidgetMode )
138   Ветка UE::Widget::WM_Translate
139   Ветка UE::Widget::WM_Scale
140     Возвращает EAxisList::XY
142   Ветка UE::Widget::WM_Rotate
143     Возвращает EAxisList::Z
146 Возвращает EAxisList::XYZ
```

<a id="sym-172202"></a>

## FEdModeTexture::StartTracking

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Private/TextureAlignEdMode.cpp, строка 149 · function

```
bool FEdModeTexture::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 149–169

```
152 Объявляет — bool BaseRtn = FEdMode::StartTracking(InViewportClient, InViewport);
155 Если ( ScopedTransaction )
157   Вызывает EndTracking(InViewportClient, InViewport)
160 Записывает в ScopedTransaction значение new FScopedTransaction( NSLOCTEXT("UnrealEd", "TextureManipulation", "Texture Manipulation") )
162 Цикл — for( FConstLevelIterator Iterator = GetWorld()->GetLevelIterator(); Iterator; ++Iterator )
164   Объявляет — UModel* Model = (*Iterator)->Model;
165   Вызывает Model->ModifySelectedSurfs( true )
168 Возвращает BaseRtn
```

<a id="sym-172203"></a>

## FEdModeTexture::EndTracking

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Private/TextureAlignEdMode.cpp, строка 171 · function

```
bool FEdModeTexture::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 171–189

```
174 Если ( ScopedTransaction != NULL )
176   Операция — delete ScopedTransaction
177   Записывает в ScopedTransaction значение NULL
180 Если ( TrackingWorld )
182   Вызывает TrackingWorld->MarkPackageDirty()
183   Вызывает ULevel::LevelDirtiedEvent.Broadcast()
184   Записывает в TrackingWorld значение NULL
188 Возвращает FEdMode::EndTracking(InViewportClient, InViewport)
```

<a id="sym-172204"></a>

## FEdModeTexture::IsCompatibleWith

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Private/TextureAlignEdMode.cpp, строка 191 · function

```
bool FEdModeTexture::IsCompatibleWith(FEditorModeID OtherModeID) const
```

Результат определяет оператор == для левого операнда OtherModeID и правого операнда FGeometryEditingModes::EM_Bsp.

AST · строки 191–194

```
193 Возвращает OtherModeID == FGeometryEditingModes::EM_Bsp
```

<a id="sym-172205"></a>

## FModeTool_Texture::FModeTool_Texture

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Private/TextureAlignEdMode.cpp, строка 203 · function

```
FModeTool_Texture::FModeTool_Texture()
```

AST · строки 203–208

```
205 Записывает в ID значение MT_Texture
206 Записывает в bUseWidget значение 1
207 Записывает в PreviousInputDrag значение FVector::ZeroVector
```

<a id="sym-172206"></a>

## FModeTool_Texture::InputDelta

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Private/TextureAlignEdMode.cpp, строка 213 · function

```
bool FModeTool_Texture::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

AST · строки 213–309

```
215 Если ( InViewportClient->GetCurrentWidgetAxis() == EAxisList::None )
217   Возвращает false
221 Объявляет — FVector deltaDrag = InDrag;
222 Если (true == InViewportClient->IsPerspective())
225   Обновляет deltaDrag операцией -= с PreviousInputDrag
227 Записывает в PreviousInputDrag значение InDrag
229 Если ( !deltaDrag.IsZero() )
232   Цикл — for( FConstLevelIterator Iterator = InViewportClient->GetWorld()->GetLevelIterator(); Iterator; ++Iterator )
234     Объявляет — UModel* Model = (*Iterator)->Model;
235     Цикл — for(int32 SurfaceIndex = 0;SurfaceIndex < Model->Surfs.Num();SurfaceIndex++)
237       Объявляет — FBspSurf& Surf = Model->Surfs[SurfaceIndex];
239       Если (Surf.PolyFlags & PF_Selected)
241         Объявляет — const FVector3f Base = Model->Points[Surf.pBase];
242         Записывает в Surf.pBase значение Model->Points.Add(Base)
245     Объявляет — FMatrix Mat = GLevelEditorModeTools().GetCustomDrawingCoordinateSystem();
246     Объявляет — FVector UVW = Mat.InverseTransformVector( deltaDrag );
247     Объявляет — const int32 X = static_cast<int32>(UVW.X);
248     Объявляет — const int32 Y = static_cast<int32>(UVW.Y);
249     Объявляет — constexpr int32 Z = 0;
250     Вызывает GEditor->polyTexPan( Model, X, Y, Z )
254 Если ( !InRot.IsZero() )
256   Объявляет — const FRotationMatrix RotationMatrix( InRot );
259   Цикл — for ( TSelectedSurfaceIterator<> It(InViewportClient->GetWorld()) ; It ; ++It )
261     Объявляет — FBspSurf* Surf = *It;
262     Объявляет — UModel* Model = It.GetModel();
264     Объявляет — FVector TextureU = (FVector)Model->Vectors[Surf->vTextureU];
265     Объявляет — FVector TextureV = (FVector)Model->Vectors[Surf->vTextureV];
267     Записывает в TextureU значение RotationMatrix.TransformPosition( TextureU )
268     Записывает в TextureV значение RotationMatrix.TransformPosition( TextureV )
270     Записывает в Surf->vTextureU значение Model->Vectors.Add((FVector3f)TextureU)
271     Записывает в Surf->vTextureV значение Model->Vectors.Add((FVector3f)TextureV)
273     Объявляет — const bool bUpdateTexCoords = true;
274     Объявляет — const bool bOnlyRefreshSurfaceMaterials = true;
275     Вызывает GEditor->polyUpdateBrush(Model, It.GetSurfaceIndex(), bUpdateTexCoords, bOnlyRefreshSurfaceMaterials)
279 Если ( !InScale.IsZero() )
281   Объявляет — float ScaleU = static_cast<float>( InScale.X / GEditor->GetGridSize() );
282   Объявляет — float ScaleV = static_cast<float>( InScale.Y / GEditor->GetGridSize() );
284   Записывает в ScaleU значение 1.f - (ScaleU / 100.f)
285   Записывает в ScaleV значение 1.f - (ScaleV / 100.f)
288   Цикл — for( FConstLevelIterator Iterator = InViewportClient->GetWorld()->GetLevelIterator(); Iterator; ++Iterator )
290     Объявляет — UModel* Model = (*Iterator)->Model;
291     Цикл — for(int32 SurfaceIndex = 0;SurfaceIndex < Model->Surfs.Num();SurfaceIndex++)
293       Объявляет — FBspSurf& Surf = Model->Surfs[SurfaceIndex];
294       Если (Surf.PolyFlags & PF_Selected)
296         Объявляет — const FVector3f TextureU = Model->Vectors[Surf.vTextureU];
297         Объявляет — const FVector3f TextureV = Model->Vectors[Surf.vTextureV];
299         Записывает в Surf.vTextureU значение Model->Vectors.Add(TextureU)
300         Записывает в Surf.vTextureV значение Model->Vectors.Add(TextureV)
303     Вызывает GEditor->polyTexScale( Model, ScaleU, 0.f, 0.f, ScaleV, false )
308 Возвращает true
```

<a id="sym-172207"></a>

## FTextureAlignMode::GetToolkitFName

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Private/TextureAlignMode.cpp, строка 11 · function

```
FName FTextureAlignMode::GetToolkitFName() const
```

Возвращает результат FName с аргументами "TextureAlignMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает FName("TextureAlignMode")
```

<a id="sym-172208"></a>

## FTextureAlignMode::GetBaseToolkitName

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Private/TextureAlignMode.cpp, строка 16 · function

```
FText FTextureAlignMode::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "ToolkitName", "Texture Align Mode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает LOCTEXT("ToolkitName", "Texture Align Mode")
```

<a id="sym-172209"></a>

## FTextureAlignMode::GetEditorMode

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Private/TextureAlignMode.cpp, строка 21 · function

```
class:FEdMode * FTextureAlignMode::GetEditorMode() const
```

AST · строки 21–24

```
23 Возвращает (FEdModeTexture*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_TextureAlign)
```

<a id="sym-172210"></a>

## FTextureAlignModeModule::StartupModule

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Public/TextureAlignEdMode.h, строка 25 · prototype

```
void FTextureAlignModeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0173.md#sym-172191)

Комментарий исходника

```
Called right after the module's DLL has been loaded and the module object has been created
```

<a id="sym-172211"></a>

## FTextureAlignModeModule::ShutdownModule

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Public/TextureAlignEdMode.h, строка 30 · prototype

```
void FTextureAlignModeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0173.md#sym-172192)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-172212"></a>

## FEdModeTexture::FEdModeTexture

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Public/TextureAlignEdMode.h, строка 38 · prototype

```
FEdModeTexture::FEdModeTexture()
```

[Разбор связанной реализации](symbols-0173.md#sym-172193)

<a id="sym-172213"></a>

## FEdModeTexture::~FEdModeTexture

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Public/TextureAlignEdMode.h, строка 39 · prototype

```
FEdModeTexture::~FEdModeTexture()
```

[Разбор связанной реализации](symbols-0173.md#sym-172194)

<a id="sym-172214"></a>

## FEdModeTexture::Enter

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Public/TextureAlignEdMode.h, строка 44 · prototype

```
void FEdModeTexture::Enter()
```

[Разбор связанной реализации](symbols-0173.md#sym-172195)

<a id="sym-172215"></a>

## FEdModeTexture::Exit

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Public/TextureAlignEdMode.h, строка 45 · prototype

```
void FEdModeTexture::Exit()
```

[Разбор связанной реализации](symbols-0173.md#sym-172196)

<a id="sym-172216"></a>

## FEdModeTexture::GetWidgetLocation

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Public/TextureAlignEdMode.h, строка 46 · prototype

```
FVector FEdModeTexture::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172197)

<a id="sym-172217"></a>

## FEdModeTexture::ShouldDrawWidget

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Public/TextureAlignEdMode.h, строка 47 · prototype

```
bool FEdModeTexture::ShouldDrawWidget() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172198)

<a id="sym-172218"></a>

## FEdModeTexture::GetCustomDrawingCoordinateSystem

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Public/TextureAlignEdMode.h, строка 48 · prototype

```
bool FEdModeTexture::GetCustomDrawingCoordinateSystem(FMatrix & InMatrix,void * InData)
```

[Разбор связанной реализации](symbols-0173.md#sym-172199)

<a id="sym-172219"></a>

## FEdModeTexture::GetCustomInputCoordinateSystem

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Public/TextureAlignEdMode.h, строка 49 · prototype

```
bool FEdModeTexture::GetCustomInputCoordinateSystem(FMatrix & InMatrix,void * InData)
```

[Разбор связанной реализации](symbols-0173.md#sym-172200)

<a id="sym-172220"></a>

## FEdModeTexture::GetWidgetAxisToDraw

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Public/TextureAlignEdMode.h, строка 50 · prototype

```
EAxisList::Type FEdModeTexture::GetWidgetAxisToDraw(UE::Widget::EWidgetMode InWidgetMode) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172201)

<a id="sym-172221"></a>

## FEdModeTexture::StartTracking

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Public/TextureAlignEdMode.h, строка 51 · prototype

```
bool FEdModeTexture::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0173.md#sym-172202)

<a id="sym-172222"></a>

## FEdModeTexture::EndTracking

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Public/TextureAlignEdMode.h, строка 52 · prototype

```
bool FEdModeTexture::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0173.md#sym-172203)

<a id="sym-172223"></a>

## FEdModeTexture::AllowWidgetMove

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Public/TextureAlignEdMode.h, строка 53 · function

```
bool FEdModeTexture::AllowWidgetMove()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-172224"></a>

## FEdModeTexture::IsCompatibleWith

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Public/TextureAlignEdMode.h, строка 54 · prototype

```
bool FEdModeTexture::IsCompatibleWith(FEditorModeID OtherModeID) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172204)

<a id="sym-172225"></a>

## FModeTool_Texture::FModeTool_Texture

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Public/TextureAlignEdMode.h, строка 69 · prototype

```
FModeTool_Texture::FModeTool_Texture()
```

[Разбор связанной реализации](symbols-0173.md#sym-172205)

<a id="sym-172226"></a>

## FModeTool_Texture::InputDelta

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Public/TextureAlignEdMode.h, строка 71 · prototype

```
bool FModeTool_Texture::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-0173.md#sym-172206)

<a id="sym-172227"></a>

## FModeTool_Texture::StartModify

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Public/TextureAlignEdMode.h, строка 74 · function

```
bool FModeTool_Texture::StartModify()
```

AST · строки 74–74

```
74 Записывает в PreviousInputDrag значение FVector::ZeroVector
74 Возвращает true
```

<a id="sym-172228"></a>

## FModeTool_Texture::EndModify

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Public/TextureAlignEdMode.h, строка 75 · function

```
bool FModeTool_Texture::EndModify()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–75

```
75 Возвращает true
```

<a id="sym-172229"></a>

## FTextureAlignMode::GetToolkitFName

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Public/TextureAlignMode.h, строка 14 · prototype

```
FName FTextureAlignMode::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172207)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-172230"></a>

## FTextureAlignMode::GetBaseToolkitName

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Public/TextureAlignMode.h, строка 15 · prototype

```
FText FTextureAlignMode::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172208)

<a id="sym-172231"></a>

## FTextureAlignMode::GetEditorMode

Plugins/Editor/GeometryMode/Source/TextureAlignMode/Public/TextureAlignMode.h, строка 16 · prototype

```
class:FEdMode * FTextureAlignMode::GetEditorMode() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172209)

<a id="sym-172232"></a>

## FClassTypeActions_EditorTutorial::GetSupportedClass

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/ClassTypeActions_EditorTutorial.cpp, строка 17 · function

```
UClass * FClassTypeActions_EditorTutorial::GetSupportedClass() const
```

Возвращает результат UEditorTutorial::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает UEditorTutorial::StaticClass()
```

<a id="sym-172233"></a>

## FClassTypeActions_EditorTutorial::GetThumbnailOverlay

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/ClassTypeActions_EditorTutorial.cpp, строка 22 · function

```
TSharedPtr<SWidget> FClassTypeActions_EditorTutorial::GetThumbnailOverlay(const FAssetData & AssetData) const
```

AST · строки 22–56

```
24 Объявляет — const FString FullTutorialAssetPath = AssetData.GetObjectPathString();
25 Объявляет — auto OnLaunchTutorialClicked = [FullTutorialAssetPath]() -> FReply { if (IIntroTutorials::IsAvailable()) { IIntroTutorials& IntroTutorials = IIntroTutorials::Get(); IntroTutorials.LaunchTutorial(FullTutorialAssetPath); } return FReply::Handled(); };
35 Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(FMargin(2)) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("Blueprint_LaunchTutorialToolTip", "Launch this tutorial.")) .Cursor(EMouseCursor::Default) // The outer widget can specify a DragHand cursor, so we need to override that here .ForegroundColor(FSlateColor::UseForeground()) .OnClicked_Lambda(OnLaunchTutorialClicked) [ SNew(SBox) .MinDesiredWidth(16) .MinDesiredHeight(16) [ SNew(SImage) .Image(FEditorTutorialStyle::Get().GetBrush("Tutorials.Browser.PlayButton.Image")) ] ] ]
```

<a id="sym-172234"></a>

## FClassTypeActions_EditorTutorial::GetThumbnailOverlay::__anon628d4e740102

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/ClassTypeActions_EditorTutorial.cpp, строка 26 · function

```
FReply FClassTypeActions_EditorTutorial::GetThumbnailOverlay::__anon628d4e740102()
```

Лямбда AST · строки 26–33

```
25 Захват лямбды — [FullTutorialAssetPath]
27 Если (IIntroTutorials::IsAvailable())
29   Объявляет — IIntroTutorials& IntroTutorials = IIntroTutorials::Get();
30   Вызывает IntroTutorials.LaunchTutorial(FullTutorialAssetPath)
32 Возвращает FReply::Handled()
```

<a id="sym-172235"></a>

## FClassTypeActions_EditorTutorial::GetSupportedClass

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/ClassTypeActions_EditorTutorial.h, строка 15 · prototype

```
UClass * FClassTypeActions_EditorTutorial::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172232)

Комментарий исходника

```
IClassTypeActions Implementation
```

<a id="sym-172236"></a>

## FClassTypeActions_EditorTutorial::GetThumbnailOverlay

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/ClassTypeActions_EditorTutorial.h, строка 16 · prototype

```
TSharedPtr<class SWidget> FClassTypeActions_EditorTutorial::GetThumbnailOverlay(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172233)

<a id="sym-172237"></a>

## __anonfe467eac0111::GatherEditorTutorialForLocalization

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorial.cpp, строка 22 · function

```
void __anonfe467eac0111::GatherEditorTutorialForLocalization(const UObject * const Object,FPropertyLocalizationDataGatherer & PropertyLocalizationDataGatherer,const EPropertyLocalizationGathererTextFlags GatherTextFlags)
```

AST · строки 22–28

```
24 Объявляет — const UEditorTutorial* const EditorTutorial = CastChecked<UEditorTutorial>(Object);
27 Вызывает PropertyLocalizationDataGatherer.GatherLocalizationDataFromObject(EditorTutorial, GatherTextFlags | EPropertyLocalizationGathererTextFlags::ForceEditorOnly)
```

<a id="sym-172238"></a>

## UEditorTutorial::UEditorTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorial.cpp, строка 32 · function

```
UEditorTutorial::UEditorTutorial(const FObjectInitializer & ObjectInitializer)
```

AST · строки 32–38

```
33 Инициализирует — : Super(ObjectInitializer)
35 Ветка препроцессора — #if WITH_EDITORONLY_DATA
36   Объявляет — static const FAutoRegisterLocalizationDataGatheringCallback AutomaticRegistrationOfLocalizationGatherer(UEditorTutorial::StaticClass(), &GatherEditorTutorialForLocalization);
```

<a id="sym-172239"></a>

## UEditorTutorial::GetWorld

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorial.cpp, строка 40 · function

```
UWorld * UEditorTutorial::GetWorld() const
```

AST · строки 40–49

```
42 Ветка препроцессора — #if WITH_EDITOR
43   Если (GIsEditor)
45     Возвращает GWorld
48 Возвращает GEngine->GetWorldContexts()[0].World()
```

<a id="sym-172240"></a>

## UEditorTutorial::GoToNextTutorialStage

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorial.cpp, строка 51 · function

```
void UEditorTutorial::GoToNextTutorialStage()
```

AST · строки 51–55

```
53 Объявляет — FIntroTutorials& IntroTutorials = FModuleManager::GetModuleChecked<FIntroTutorials>(TEXT("IntroTutorials"));
54 Вызывает IntroTutorials.GoToNextStage(nullptr)
```

<a id="sym-172241"></a>

## UEditorTutorial::GoToPreviousTutorialStage

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorial.cpp, строка 58 · function

```
void UEditorTutorial::GoToPreviousTutorialStage()
```

AST · строки 58–62

```
60 Объявляет — FIntroTutorials& IntroTutorials = FModuleManager::GetModuleChecked<FIntroTutorials>(TEXT("IntroTutorials"));
61 Вызывает IntroTutorials.GoToPreviousStage()
```

<a id="sym-172242"></a>

## UEditorTutorial::BeginTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorial.cpp, строка 65 · function

```
void UEditorTutorial::BeginTutorial(UEditorTutorial * TutorialToStart,bool bRestart)
```

AST · строки 65–69

```
67 Объявляет — FIntroTutorials& IntroTutorials = FModuleManager::GetModuleChecked<FIntroTutorials>(TEXT("IntroTutorials"));
68 Вызывает IntroTutorials.LaunchTutorial(TutorialToStart, bRestart ? IIntroTutorials::ETutorialStartType::TST_RESTART : IIntroTutorials::ETutorialStartType::TST_CONTINUE)
```

<a id="sym-172243"></a>

## UEditorTutorial::HandleTutorialStageStarted

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorial.cpp, строка 72 · function

```
void UEditorTutorial::HandleTutorialStageStarted(FName StageName)
```

AST · строки 72–76

```
74 Объявляет — FEditorScriptExecutionGuard ScriptGuard;
75 Вызывает OnTutorialStageStarted(StageName)
```

<a id="sym-172244"></a>

## UEditorTutorial::HandleTutorialStageEnded

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorial.cpp, строка 79 · function

```
void UEditorTutorial::HandleTutorialStageEnded(FName StageName)
```

AST · строки 79–83

```
81 Объявляет — FEditorScriptExecutionGuard ScriptGuard;
82 Вызывает OnTutorialStageEnded(StageName)
```

<a id="sym-172245"></a>

## UEditorTutorial::HandleTutorialLaunched

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorial.cpp, строка 86 · function

```
void UEditorTutorial::HandleTutorialLaunched()
```

AST · строки 86–92

```
88 Объявляет — FIntroTutorials& IntroTutorials = FModuleManager::GetModuleChecked<FIntroTutorials>(TEXT("IntroTutorials"));
89 Вызывает IntroTutorials.DismissTutorialBrowser()
90 Объявляет — FEditorScriptExecutionGuard ScriptGuard;
91 Вызывает OnTutorialLaunched()
```

<a id="sym-172246"></a>

## UEditorTutorial::HandleTutorialClosed

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorial.cpp, строка 95 · function

```
void UEditorTutorial::HandleTutorialClosed()
```

AST · строки 95–99

```
97 Объявляет — FEditorScriptExecutionGuard ScriptGuard;
98 Вызывает OnTutorialClosed()
```

<a id="sym-172247"></a>

## UEditorTutorial::OpenAsset

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorial.cpp, строка 102 · function

```
void UEditorTutorial::OpenAsset(UObject * Asset)
```

AST · строки 102–108

```
104 Если (ensureAsRuntimeWarning(Asset != nullptr))
106   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Asset)
```

<a id="sym-172248"></a>

## UEditorTutorial::GetActorReference

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorial.cpp, строка 110 · function

```
AActor * UEditorTutorial::GetActorReference(FString PathToActor)
```

AST · строки 110–117

```
112 Ветка препроцессора — #if WITH_EDITOR
113   Возвращает Cast<AActor>(StaticFindObject(AActor::StaticClass(), GEditor->GetEditorWorldContext().World(), *PathToActor, EFindObjectFlags::None))
114   Ветка препроцессора — #else
115     Возвращает nullptr
```

<a id="sym-172249"></a>

## UEditorTutorial::SetEngineFolderVisibilty

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorial.cpp, строка 119 · function

```
void UEditorTutorial::SetEngineFolderVisibilty(bool bNewVisibility)
```

AST · строки 119–136

```
121 Объявляет — bool bDisplayEngine = GetDefault<UContentBrowserSettings>()->GetDisplayEngineFolder();
123 Если (bDisplayEngine == bNewVisibility)
125   Завершает вызов без значения
127 Если (bNewVisibility)
129   Вызывает GetMutableDefault<UContentBrowserSettings>()->SetDisplayEngineFolder(true)
131 Иначе
133   Вызывает GetMutableDefault<UContentBrowserSettings>()->SetDisplayEngineFolder(false)
135 Вызывает GetMutableDefault<UContentBrowserSettings>()->PostEditChange()
```

<a id="sym-172250"></a>

## UEditorTutorial::GetEngineFolderVisibilty

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorial.cpp, строка 138 · function

```
bool UEditorTutorial::GetEngineFolderVisibilty()
```

AST · строки 138–141

```
140 Возвращает GetDefault<UContentBrowserSettings>()->GetDisplayEngineFolder()
```

<a id="sym-172251"></a>

## FEditorTutorialDetailsCustomization::MakeInstance

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialDetailsCustomization.cpp, строка 18 · function

```
TSharedRef<IDetailCustomization> FEditorTutorialDetailsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FEditorTutorialDetailsCustomization . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает MakeShareable( new FEditorTutorialDetailsCustomization )
```

<a id="sym-172252"></a>

## FEditorTutorialDetailsCustomization::CustomizeDetails

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialDetailsCustomization.cpp, строка 23 · function

```
void FEditorTutorialDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 23–53

```
25 Операция — struct Local { static FReply OnLaunchClicked(UEditorTutorial* Tutorial) { FLevelEditorModule& LevelEditorModule = FModuleManager::Get().GetModuleChecked<FLevelEditorModule>("LevelEditor"); IIntroTutorials& IntroTutorials = FModuleManager::Get().GetModuleChecked<IIntroTutorials>("IntroTutorials"); IntroTutorials.LaunchTutorial(Tutorial, IIntroTutorials::ETutorialStartType::TST_RESTART, LevelEditorModule.GetLevelEditorTab()->GetParentWindow()); return FReply::Handled(); } }
36 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
37 Вызывает DetailLayout.GetObjectsBeingCustomized(Objects)
38 Вызывает check(Objects.Num() > 0)
39 Объявляет — UEditorTutorial* Tutorial = CastChecked<UEditorTutorial>(Objects[0].Get());
41 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailLayout.EditCategory(TEXT("Testing"), LOCTEXT("TestingSection", "Testing"), ECategoryPriority::Important);
43 Операция — CategoryBuilder.AddCustomRow(LOCTEXT("LaunchButtonLabel", "Launch")) .WholeRowContent() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SButton) .OnClicked(FOnClicked::CreateStatic(&Local::OnLaunchClicked, Tutorial)) .Text(LOCTEXT("LaunchButtonLabel", "Launch")) .ToolTipText(LOCTEXT("LaunchButtonTooltip", "Test this tutorial.")) ]
```

<a id="sym-172253"></a>

## FEditorTutorialDetailsCustomization::CustomizeDetails::Local::OnLaunchClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialDetailsCustomization.cpp, строка 27 · function

```
FReply FEditorTutorialDetailsCustomization::CustomizeDetails::Local::OnLaunchClicked(UEditorTutorial * Tutorial)
```

AST · строки 27–33

```
29 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().GetModuleChecked<FLevelEditorModule>("LevelEditor");
30 Объявляет — IIntroTutorials& IntroTutorials = FModuleManager::Get().GetModuleChecked<IIntroTutorials>("IntroTutorials");
31 Вызывает IntroTutorials.LaunchTutorial(Tutorial, IIntroTutorials::ETutorialStartType::TST_RESTART, LevelEditorModule.GetLevelEditorTab()->GetParentWindow())
32 Возвращает FReply::Handled()
```

<a id="sym-172254"></a>

## FEditorTutorialDetailsCustomization::MakeInstance

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialDetailsCustomization.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FEditorTutorialDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0173.md#sym-172251)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-172255"></a>

## FEditorTutorialDetailsCustomization::CustomizeDetails

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialDetailsCustomization.h, строка 17 · prototype

```
void FEditorTutorialDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0173.md#sym-172252)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-172256"></a>

## UEditorTutorialFactory::UEditorTutorialFactory

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialFactory.cpp, строка 12 · function

```
UEditorTutorialFactory::UEditorTutorialFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–18

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в bCreateNew значение true
16 Записывает в bEditAfterNew значение true
17 Записывает в SupportedClass значение UBlueprint::StaticClass()
```

<a id="sym-172257"></a>

## UEditorTutorialFactory::FactoryCreateNew

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialFactory.cpp, строка 20 · function

```
UObject * UEditorTutorialFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 20–23

```
22 Возвращает FKismetEditorUtilities::CreateBlueprint(UEditorTutorial::StaticClass(), InParent, Name, BPTYPE_Normal, UBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass(), NAME_None)
```

<a id="sym-172258"></a>

## UEditorTutorialFactory::GetMenuCategories

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialFactory.cpp, строка 25 · function

```
uint32 UEditorTutorialFactory::GetMenuCategories() const
```

AST · строки 25–28

```
27 Возвращает EAssetTypeCategories::Misc
```

<a id="sym-172259"></a>

## UEditorTutorialFactory::GetDisplayName

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialFactory.cpp, строка 30 · function

```
FText UEditorTutorialFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TutorialMenuEntry", "Tutorial Blueprint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает LOCTEXT("TutorialMenuEntry", "Tutorial Blueprint")
```

<a id="sym-172260"></a>

## UEditorTutorialFactory::FactoryCreateNew

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialFactory.h, строка 16 · prototype

```
UObject * UEditorTutorialFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0173.md#sym-172257)

Комментарий исходника

```
UFactory Interface
```

<a id="sym-172261"></a>

## UEditorTutorialFactory::GetMenuCategories

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialFactory.h, строка 17 · prototype

```
uint32 UEditorTutorialFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172258)

<a id="sym-172262"></a>

## UEditorTutorialFactory::GetDisplayName

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialFactory.h, строка 18 · prototype

```
FText UEditorTutorialFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172259)

<a id="sym-172263"></a>

## UEditorTutorialImportFactory::UEditorTutorialImportFactory

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialImportFactory.cpp, строка 14 · function

```
UEditorTutorialImportFactory::UEditorTutorialImportFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–22

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в bEditorImport значение true
18 Записывает в bEditAfterNew значение true
19 Записывает в bText значение false
20 Записывает в SupportedClass значение UBlueprint::StaticClass()
21 Вызывает Formats.Add(TEXT("udn;UDN documentation files"))
```

<a id="sym-172264"></a>

## UEditorTutorialImportFactory::FactoryCanImport

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialImportFactory.cpp, строка 24 · function

```
bool UEditorTutorialImportFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 24–31

```
26 Объявляет — const FString DocDir = FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / TEXT("Documentation/Source"));
27 Объявляет — FString NewPath = FPaths::ConvertRelativePathToFull(FPaths::GetPath(Filename));
28 Вызывает FPaths::NormalizeFilename(NewPath)
30 Возвращает (NewPath.StartsWith(DocDir))
```

<a id="sym-172265"></a>

## GetDocumentationPath

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialImportFactory.cpp, строка 33 · function

```
bool GetDocumentationPath(FString & InOutFilePath)
```

AST · строки 33–46

```
35 Объявляет — const FString DocDir = FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / TEXT("Documentation/Source"));
36 Объявляет — FString NewPath = FPaths::ConvertRelativePathToFull(FPaths::GetPath(InOutFilePath));
37 Вызывает FPaths::NormalizeFilename(NewPath)
39 Если (NewPath.StartsWith(DocDir))
41   Записывает в InOutFilePath значение NewPath.RightChop(DocDir.Len())
42   Возвращает true
45 Возвращает false
```

<a id="sym-172266"></a>

## UEditorTutorialImportFactory::FactoryCreateBinary

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialImportFactory.cpp, строка 48 · function

```
UObject * UEditorTutorialImportFactory::FactoryCreateBinary(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn)
```

AST · строки 48–63

```
50 Объявляет — UBlueprint* NewBlueprint = FKismetEditorUtilities::CreateBlueprint(UEditorTutorial::StaticClass(), InParent, InName, BPTYPE_Normal, UBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass(), NAME_None);
52 Объявляет — FString PathToImport = GetCurrentFilename();
53 Если (GetDocumentationPath(PathToImport))
55   Объявляет — UEditorTutorial* EditorTutorial = CastChecked<UEditorTutorial>(NewBlueprint->GeneratedClass->GetDefaultObject());
56   Если (Import(EditorTutorial, PathToImport))
58     Записывает в EditorTutorial->ImportPath значение GetCurrentFilename()
62 Возвращает NewBlueprint
```

<a id="sym-172267"></a>

## UEditorTutorialImportFactory::CanReimport

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialImportFactory.cpp, строка 65 · function

```
bool UEditorTutorialImportFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

AST · строки 65–79

```
67 Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(Obj);
68 Если (Blueprint != nullptr && Blueprint->GeneratedClass)
70   Объявляет — UEditorTutorial* EditorTutorial = Cast<UEditorTutorial>(Blueprint->GeneratedClass->GetDefaultObject());
71   Если (EditorTutorial != nullptr)
73     Вызывает OutFilenames.Add(EditorTutorial->ImportPath)
74     Возвращает true
78 Возвращает false
```

<a id="sym-172268"></a>

## UEditorTutorialImportFactory::SetReimportPaths

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialImportFactory.cpp, строка 81 · function

```
void UEditorTutorialImportFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

AST · строки 81–98

```
83 Если (NewReimportPaths.Num() > 0)
85   Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(Obj);
86   Если (Blueprint != nullptr)
88     Объявляет — UEditorTutorial* EditorTutorial = Cast<UEditorTutorial>(Blueprint->GeneratedClass->GetDefaultObject());
89     Если (EditorTutorial != nullptr)
91       Если (FactoryCanImport(NewReimportPaths[0]))
93         Записывает в EditorTutorial->ImportPath значение NewReimportPaths[0]
```

<a id="sym-172269"></a>

## UEditorTutorialImportFactory::Reimport

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialImportFactory.cpp, строка 100 · function

```
EReimportResult::Type UEditorTutorialImportFactory::Reimport(UObject * Obj)
```

AST · строки 100–117

```
102 Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(Obj);
103 Если (Blueprint != nullptr)
105   Объявляет — UEditorTutorial* EditorTutorial = Cast<UEditorTutorial>(Blueprint->GeneratedClass->GetDefaultObject());
106   Если (EditorTutorial != nullptr)
108     Объявляет — FString PathToImport = EditorTutorial->ImportPath;
109     Если (GetDocumentationPath(PathToImport))
111       Возвращает Import(EditorTutorial, PathToImport) ? EReimportResult::Succeeded : EReimportResult::Failed
116 Возвращает EReimportResult::Failed
```

<a id="sym-172270"></a>

## UEditorTutorialImportFactory::GetPriority

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialImportFactory.cpp, строка 119 · function

```
int32 UEditorTutorialImportFactory::GetPriority() const
```

AST · строки 119–122

```
121 Возвращает ImportPriority
```

<a id="sym-172271"></a>

## UEditorTutorialImportFactory::Import

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialImportFactory.cpp, строка 124 · function

```
bool UEditorTutorialImportFactory::Import(UEditorTutorial * InTutorialToImportTo,const FString & InImportPath)
```

AST · строки 124–172

```
126 Если (!InImportPath.IsEmpty() && InTutorialToImportTo != nullptr && IDocumentation::Get()->PageExists(InImportPath))
128   Объявляет — FDocumentationStyle DocumentationStyle;
129   Вызывает DocumentationStyle .ContentStyle(TEXT("Tutorials.Content.Text")) .BoldContentStyle(TEXT("Tutorials.Content.TextBold")) .NumberedContentStyle(TEXT("Tutorials.Content.Text")) .Header1Style(TEXT("Tutorials.Content.HeaderText1")) .Header2Style(TEXT("Tutorials.Content.HeaderText2")) .HyperlinkStyle(TEXT("Tutorials.Content.Hyperlink")) .HyperlinkTextStyle(TEXT("Tutorials.Content.HyperlinkText")) .SeparatorStyle(TEXT("Tutorials.Separator"))
139   Объявляет — TSharedRef<IDocumentationPage> Page = IDocumentation::Get()->GetPage(InImportPath, TSharedPtr<FParserConfiguration>(), DocumentationStyle);
140   Вызывает InTutorialToImportTo->Modify()
141   Записывает в InTutorialToImportTo->Title значение Page->GetTitle()
142   Вызывает InTutorialToImportTo->Stages.Empty()
144   Объявляет — TArray<FExcerpt> Excerpts;
145   Вызывает Page->GetExcerpts(Excerpts)
146   Перебор — for(auto& Excerpt : Excerpts)
148     Вызывает Page->GetExcerptContent(Excerpt)
150     Если (Excerpt.RichText.Len() > 0)
152       Объявляет — FTutorialStage& Stage = InTutorialToImportTo->Stages[InTutorialToImportTo->Stages.Add(FTutorialStage())];
153       Записывает в Stage.Name значение *Excerpt.Name
154       Записывает в Stage.Content.Type значение ETutorialContent::RichText
156       Объявляет — FString RichText;
157       Объявляет — FString* TitleStringPtr = Excerpt.Variables.Find(TEXT("StageTitle"));
158       Если (TitleStringPtr != nullptr)
160         Обновляет RichText операцией += с FString::Printf(TEXT("<TextStyle Style=\"Tutorials.Content.HeaderText2\">%s</>\n\n"), **TitleStringPtr)
162       Обновляет RichText операцией += с Excerpt.RichText
164       Записывает в Stage.Content.Text значение FText::FromString(RichText)
168   Возвращает true
171 Возвращает false
```

<a id="sym-172272"></a>

## UEditorTutorialImportFactory::FactoryCanImport

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialImportFactory.h, строка 19 · prototype

```
bool UEditorTutorialImportFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0173.md#sym-172264)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-172273"></a>

## UEditorTutorialImportFactory::FactoryCreateBinary

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialImportFactory.h, строка 20 · prototype

```
UObject * UEditorTutorialImportFactory::FactoryCreateBinary(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0173.md#sym-172266)

<a id="sym-172274"></a>

## UEditorTutorialImportFactory::CanReimport

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialImportFactory.h, строка 24 · prototype

```
bool UEditorTutorialImportFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0173.md#sym-172267)

Комментарий исходника

```
~ Begin FReimportHandler Interface
```

<a id="sym-172275"></a>

## UEditorTutorialImportFactory::SetReimportPaths

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialImportFactory.h, строка 25 · prototype

```
void UEditorTutorialImportFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-0173.md#sym-172268)

<a id="sym-172276"></a>

## UEditorTutorialImportFactory::Reimport

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialImportFactory.h, строка 26 · prototype

```
EReimportResult::Type UEditorTutorialImportFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-0173.md#sym-172269)

<a id="sym-172277"></a>

## UEditorTutorialImportFactory::GetPriority

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialImportFactory.h, строка 27 · prototype

```
int32 UEditorTutorialImportFactory::GetPriority() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172270)

<a id="sym-172278"></a>

## UEditorTutorialImportFactory::Import

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialImportFactory.h, строка 32 · prototype

```
bool UEditorTutorialImportFactory::Import(UEditorTutorial * InTutorialToImportTo,const FString & InImportPath)
```

[Разбор связанной реализации](symbols-0173.md#sym-172271)

Комментарий исходника

```
Import the tutorial from file
```

<a id="sym-172279"></a>

## UEditorTutorialSettings::UEditorTutorialSettings

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialSettings.cpp, строка 6 · function

```
UEditorTutorialSettings::UEditorTutorialSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 6–10

```
7 Инициализирует — : Super(ObjectInitializer)
8 Пустое тело функции.
```

<a id="sym-172280"></a>

## UEditorTutorialSettings::FindTutorialInfoForContext

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialSettings.cpp, строка 12 · function

```
void UEditorTutorialSettings::FindTutorialInfoForContext(FName InContext,UEditorTutorial * & OutAttractTutorial,UEditorTutorial * & OutLaunchTutorial,FString & OutBrowserFilter) const
```

AST · строки 12–37

```
14 Перебор — for (const auto& Context : TutorialContexts)
16   Если (Context.Context == InContext)
18     Записывает в OutBrowserFilter значение Context.BrowserFilter
20     Вызывает Context.LaunchTutorial.TryLoad()
21     Объявляет — TSubclassOf<UEditorTutorial> LaunchTutorialClass = Context.LaunchTutorial.ResolveClass();
22     Если (LaunchTutorialClass != nullptr)
24       Записывает в OutLaunchTutorial значение LaunchTutorialClass->GetDefaultObject<UEditorTutorial>()
27     Вызывает Context.AttractTutorial.TryLoad()
28     Объявляет — TSubclassOf<UEditorTutorial> AttractTutorialClass = Context.AttractTutorial.ResolveClass();
29     Если (AttractTutorialClass != nullptr)
31       Записывает в OutAttractTutorial значение AttractTutorialClass->GetDefaultObject<UEditorTutorial>()
34     Завершает вызов без значения
```

<a id="sym-172281"></a>

## FTutorialContext::GENERATED_USTRUCT_BODY

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialSettings.h, строка 16 · prototype

```
FTutorialContext::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-172282"></a>

## UEditorTutorialSettings::FindTutorialInfoForContext

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialSettings.h, строка 58 · prototype

```
void UEditorTutorialSettings::FindTutorialInfoForContext(FName InContext,UEditorTutorial * & OutAttractTutorial,UEditorTutorial * & OutLaunchTutorial,FString & OutBrowserFilter) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172280)

Комментарий исходника

```
Get the tutorial info for the specified context
```

<a id="sym-172283"></a>

## FEditorTutorialStyle::Instance

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialStyle.cpp, строка 11 · prototype

```
TUniquePtr<FEditorTutorialStyle> FEditorTutorialStyle::Instance(nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-172284"></a>

## FEditorTutorialStyle::GetStyleSetName

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialStyle.cpp, строка 13 · function

```
const FName & FEditorTutorialStyle::GetStyleSetName() const
```

Границы Ctags · строки 13–16

```
15 Возвращает StyleName
```

<a id="sym-172285"></a>

## FEditorTutorialStyle::Get

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialStyle.cpp, строка 18 · function

```
const FEditorTutorialStyle & FEditorTutorialStyle::Get()
```

Границы Ctags · строки 18–25

```
20 Если (!Instance.IsValid())
22   Записывает в Instance значение TUniquePtr<FEditorTutorialStyle>(new FEditorTutorialStyle)
24 Возвращает *(Instance.Get())
```

<a id="sym-172286"></a>

## FEditorTutorialStyle::Shutdown

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialStyle.cpp, строка 27 · function

```
void FEditorTutorialStyle::Shutdown()
```

Передаёт управление Instance.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает Instance.Reset()
```

<a id="sym-172287"></a>

## FEditorTutorialStyle::FEditorTutorialStyle

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialStyle.cpp, строка 32 · function

```
FEditorTutorialStyle::FEditorTutorialStyle()
```

AST · строки 32–350

```
33 Инициализирует — : FSlateStyleSet(StyleName)
35 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Editor/GuidedTutorials/Content/Editor/Slate"))
37 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
38 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
39 Объявляет — const FVector2D Icon32x32(32.0f, 32.0f);
40 Объявляет — const FVector2D Icon128x128(128.0f, 128.0f);
42 Вызывает Set("Tutorials.MenuIcon", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Tutorials", Icon16x16))
44 Объявляет — const FLinearColor TutorialButtonColor = FLinearColor(0.15f, 0.15f, 0.15f, 1.0f);
45 Объявляет — const FLinearColor TutorialSelectionColor = FLinearColor(0.19f, 0.33f, 0.72f);
46 Объявляет — const FLinearColor TutorialNavigationButtonColor = FLinearColor(0.0f, 0.59f, 0.14f, 1.0f);
47 Объявляет — const FLinearColor TutorialNavigationButtonHoverColor = FLinearColor(0.2f, 0.79f, 0.34f, 1.0f);
48 Объявляет — const FLinearColor TutorialNavigationBackButtonColor = TutorialNavigationButtonColor;
49 Объявляет — const FLinearColor TutorialNavigationBackButtonHoverColor = TutorialNavigationButtonHoverColor;
51 Объявляет — const FTextBlockStyle TutorialText = FTextBlockStyle(FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("Documentation.Text")) .SetColorAndOpacity(FLinearColor::Black) .SetHighlightColor(TutorialSelectionColor);
55 Объявляет — const FTextBlockStyle TutorialHeaderText = FTextBlockStyle(FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("Documentation.Header.Text")) .SetColorAndOpacity(FLinearColor::Black) .SetHighlightColor(TutorialSelectionColor);
59 Вызывает Set("Tutorials.Border", new BOX_BRUSH("Tutorials/OverlayFrame", FMargin(18.0f / 64.0f), FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)))
60 Вызывает Set("Tutorials.Shadow", new BOX_BRUSH("Tutorials/TutorialShadow", FVector2D(256.0f, 256.0f), FMargin(114.0f / 256.0f)))
62 Вызывает Set("Tutorials.Highlight.Border", new BOX_BRUSH("Tutorials/TutorialBorder", FVector2D(64.0f, 64.0f), FMargin(25.0f / 64.0f)))
64 Объявляет — const FTextBlockStyle TutorialBrowserText = FTextBlockStyle(TutorialText) .SetColorAndOpacity(FSlateColor::UseForeground()) .SetHighlightColor(TutorialSelectionColor);
68 Вызывает Set("Tutorials.Browser.Text", TutorialBrowserText)
70 Вызывает Set("Tutorials.Browser.WelcomeHeader", FTextBlockStyle(TutorialBrowserText) .SetFontSize(20))
73 Вызывает Set("Tutorials.Browser.SummaryHeader", FTextBlockStyle(TutorialBrowserText) .SetFontSize(16))
76 Вызывает Set("Tutorials.Browser.SummaryText", FTextBlockStyle(TutorialBrowserText) .SetFontSize(10))
79 Вызывает Set("Tutorials.Browser.HighlightTextColor", TutorialSelectionColor)
81 Вызывает Set("Tutorials.Browser.Button", FButtonStyle() .SetNormal(CORE_BOX_BRUSH("Common/ButtonHoverHint", FMargin(4 / 16.0f), FLinearColor(0.05f, 0.05f, 0.05f, 1))) .SetHovered(CORE_BOX_BRUSH("Common/ButtonHoverHint", FMargin(4 / 16.0f), FLinearColor(0.07f, 0.07f, 0.07f, 1))) .SetPressed(CORE_BOX_BRUSH("Common/ButtonHoverHint", FMargin(4 / 16.0f), FLinearColor(0.08f, 0.08f, 0.08f, 1))) .SetNormalPadding(FMargin(0, 0, 0, 1)) .SetPressedPadding(FMargin(0, 1, 0, 0)))
88 Вызывает Set("Tutorials.Browser.BackButton", FButtonStyle() .SetNormal(CORE_BOX_BRUSH("Common/ButtonHoverHint", FMargin(4 / 16.0f), FLinearColor(1.0f, 1.0f, 1.0f, 0.0f))) .SetHovered(CORE_BOX_BRUSH("Common/ButtonHoverHint", FMargin(4 / 16.0f), FLinearColor(1.0f, 1.0f, 1.0f, 0.05f))) .SetPressed(CORE_BOX_BRUSH("Common/ButtonHoverHint", FMargin(4 / 16.0f), FLinearColor(1.0f, 1.0f, 1.0f, 0.05f))) .SetNormalPadding(FMargin(0, 0, 0, 1)) .SetPressedPadding(FMargin(0, 1, 0, 0)))
95 Вызывает Set("Tutorials.Content.Button", FButtonStyle() .SetNormal(CORE_BOX_BRUSH("Common/ButtonHoverHint", FMargin(4 / 16.0f), FLinearColor(0, 0, 0, 0))) .SetHovered(CORE_BOX_BRUSH("Common/ButtonHoverHint", FMargin(4 / 16.0f), FLinearColor(1, 1, 1, 1))) .SetPressed(CORE_BOX_BRUSH("Common/ButtonHoverHint", FMargin(4 / 16.0f), FLinearColor(1, 1, 1, 1))) .SetNormalPadding(FMargin(0, 0, 0, 1)) .SetPressedPadding(FMargin(0, 1, 0, 0)))
102 Вызывает Set("Tutorials.Content.NavigationButtonWrapper", FButtonStyle() .SetNormal(FSlateNoResource()) .SetHovered(FSlateNoResource()) .SetPressed(FSlateNoResource()) .SetNormalPadding(FMargin(0, 0, 0, 1)) .SetPressedPadding(FMargin(0, 1, 0, 0)))
109 Вызывает Set("Tutorials.Content.NavigationButton", FButtonStyle() .SetNormal(CORE_BOX_BRUSH("Common/ButtonHoverHint", FMargin(4 / 16.0f), TutorialNavigationButtonColor)) .SetHovered(CORE_BOX_BRUSH("Common/ButtonHoverHint", FMargin(4 / 16.0f), TutorialNavigationButtonHoverColor)) .SetPressed(CORE_BOX_BRUSH("Common/ButtonHoverHint", FMargin(4 / 16.0f), TutorialNavigationButtonHoverColor)) .SetNormalPadding(FMargin(0, 0, 0, 1)) .SetPressedPadding(FMargin(0, 1, 0, 0)))
116 Вызывает Set("Tutorials.Content.NavigationBackButton", FButtonStyle() .SetNormal(CORE_BOX_BRUSH("Common/ButtonHoverHint", FMargin(4 / 16.0f), TutorialNavigationBackButtonColor)) .SetHovered(CORE_BOX_BRUSH("Common/ButtonHoverHint", FMargin(4 / 16.0f), TutorialNavigationBackButtonHoverColor)) .SetPressed(CORE_BOX_BRUSH("Common/ButtonHoverHint", FMargin(4 / 16.0f), TutorialNavigationBackButtonHoverColor)) .SetNormalPadding(FMargin(0, 0, 0, 1)) .SetPressedPadding(FMargin(0, 1, 0, 0)))
123 Вызывает Set("Tutorials.Content.NavigationText", FTextBlockStyle(TutorialText))
125 Вызывает Set("Tutorials.Content.Color", FLinearColor(1.0f, 1.0f, 1.0f, 0.9f))
126 Вызывает Set("Tutorials.Content.Color.Hovered", FLinearColor(1.0f, 1.0f, 1.0f, 1.0f))
128 Вызывает Set("Tutorials.Browser.CategoryArrow", new IMAGE_BRUSH("Tutorials/BrowserCategoryArrow", FVector2D(24.0f, 24.0f), FSlateColor::UseForeground()))
129 Вызывает Set("Tutorials.Browser.DefaultTutorialIcon", new IMAGE_BRUSH("Tutorials/DefaultTutorialIcon_40x", FVector2D(40.0f, 40.0f), FLinearColor::White))
130 Вызывает Set("Tutorials.Browser.DefaultCategoryIcon", new IMAGE_BRUSH("Tutorials/DefaultCategoryIcon_40x", FVector2D(40.0f, 40.0f), FLinearColor::White))
132 Вызывает Set("Tutorials.Browser.BackButton.Image", new IMAGE_BRUSH("Tutorials/BrowserBack", FVector2D(32.0f, 32.0f), FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)))
133 Вызывает Set("Tutorials.Browser.PlayButton.Image", new IMAGE_BRUSH("Tutorials/BrowserPlay", FVector2D(32.0f, 32.0f), FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)))
134 Вызывает Set("Tutorials.Browser.RestartButton", new IMAGE_BRUSH("Tutorials/BrowserRestart", FVector2D(16.0f, 16.0f), FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)))
136 Вызывает Set("Tutorials.Browser.Completed", new IMAGE_BRUSH("Tutorials/TutorialCompleted", Icon32x32))
137 Вызывает Set("Tutorials.Browser.Breadcrumb", new IMAGE_BRUSH("Tutorials/Breadcrumb", Icon8x8, FLinearColor::White))
138 Вызывает Set("Tutorials.Browser.PathText", FTextBlockStyle(TutorialBrowserText) .SetFontSize(9))
141 Вызывает Set("Tutorials.Navigation.Button", FButtonStyle() .SetNormal(CORE_BOX_BRUSH("Common/ButtonHoverHint", FMargin(4 / 16.0f), FLinearColor(0, 0, 0, 0))) .SetHovered(CORE_BOX_BRUSH("Common/ButtonHoverHint", FMargin(4 / 16.0f), FLinearColor(0, 0, 0, 0))) .SetPressed(CORE_BOX_BRUSH("Common/ButtonHoverHint", FMargin(4 / 16.0f), FLinearColor(0, 0, 0, 0))) .SetNormalPadding(FMargin(0, 0, 0, 1)) .SetPressedPadding(FMargin(0, 1, 0, 0)))
148 Вызывает Set("Tutorials.Navigation.NextButton", new IMAGE_BRUSH("Tutorials/NavigationNext", Icon32x32))
149 Вызывает Set("Tutorials.Navigation.HomeButton", new IMAGE_BRUSH("Tutorials/NavigationHome", Icon32x32))
150 Вызывает Set("Tutorials.Navigation.BackButton", new IMAGE_BRUSH("Tutorials/NavigationBack", Icon32x32))
152 Вызывает Set("Tutorials.WidgetContent", FTextBlockStyle(TutorialText) .SetFontSize(10))
155 Вызывает Set("Tutorials.ButtonColor", TutorialButtonColor)
156 Вызывает Set("Tutorials.ButtonHighlightColor", TutorialSelectionColor)
157 Вызывает Set("Tutorials.ButtonDisabledColor", FAppStyle::Get().GetSlateColor("SelectionColor_Inactive"))
159 Вызывает Set("Tutorials.ContentAreaBackground", new BOX_BRUSH("Tutorials/TutorialContentBackground", FMargin(4 / 16.0f)))
160 Вызывает Set("Tutorials.HomeContentAreaBackground", new BOX_BRUSH("Tutorials/TutorialHomeContentBackground", FMargin(4 / 16.0f)))
161 Вызывает Set("Tutorials.ContentAreaFrame", new BOX_BRUSH("Tutorials/ContentAreaFrame", FMargin(26.0f / 64.0f)))
162 Вызывает Set("Tutorials.CurrentExcerpt", new IMAGE_BRUSH("Tutorials/CurrentExcerpt", FVector2D(24.0f, 24.0f), TutorialSelectionColor))
163 Вызывает Set("Tutorials.Home", new IMAGE_BRUSH("Tutorials/HomeButton", FVector2D(32.0f, 32.0f)))
164 Вызывает Set("Tutorials.Back", new IMAGE_BRUSH("Tutorials/BackButton", FVector2D(24.0f, 24.0f)))
165 Вызывает Set("Tutorials.Next", new IMAGE_BRUSH("Tutorials/NextButton", FVector2D(24.0f, 24.0f)))
167 Вызывает Set("Tutorials.PageHeader", FTextBlockStyle(TutorialHeaderText) .SetFontSize(22))
170 Вызывает Set("Tutorials.CurrentExcerpt", FTextBlockStyle(TutorialHeaderText) .SetFontSize(16))
173 Вызывает Set("Tutorials.NavigationButtons", FTextBlockStyle(TutorialHeaderText) .SetFontSize(16))
177 Вызывает Set("Tutorials.Content", FTextBlockStyle(TutorialText) .SetColorAndOpacity(FSlateColor::UseForeground()))
179 Вызывает Set("Tutorials.Hyperlink.Text", FTextBlockStyle(FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("Documentation.Hyperlink.Text")))
180 Вызывает Set("Tutorials.NumberedContent", FTextBlockStyle(TutorialText))
181 Вызывает Set("Tutorials.BoldContent", FTextBlockStyle(TutorialText) .SetTypefaceFontName(TEXT("Bold")))
184 Вызывает Set("Tutorials.Header1", FTextBlockStyle(TutorialHeaderText) .SetFontSize(32))
187 Вызывает Set("Tutorials.Header2", FTextBlockStyle(TutorialHeaderText) .SetFontSize(24))
190 Вызывает Set("Tutorials.Hyperlink.Button", FButtonStyle(FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Documentation.Hyperlink.Button")) .SetNormal(CORE_BORDER_BRUSH("Old/HyperlinkDotted", FMargin(0, 0, 0, 3 / 16.0f), FLinearColor::Black)) .SetHovered(CORE_BORDER_BRUSH("Old/HyperlinkUnderline", FMargin(0, 0, 0, 3 / 16.0f), FLinearColor::Black)))
194 Вызывает Set("Tutorials.Separator", new CORE_BOX_BRUSH("Common/Separator", 1 / 4.0f, FLinearColor::Black))
196 Вызывает Set("Tutorials.ProgressBar", FProgressBarStyle() .SetBackgroundImage(CORE_BOX_BRUSH("Common/ProgressBar_Background", FMargin(5.f / 12.f))) .SetFillImage(CORE_BOX_BRUSH("Common/ProgressBar_NeutralFill", FMargin(5.f / 12.f))) .SetMarqueeImage(CORE_IMAGE_BRUSH("Common/ProgressBar_Marquee", FVector2D(20, 12), FLinearColor::White, ESlateBrushTileType::Horizontal)) )
204 Объявляет — const FTextBlockStyle RichTextNormal = FTextBlockStyle() .SetFont(DEFAULT_FONT("Regular", 11)) .SetColorAndOpacity(FSlateColor::UseForeground()) .SetShadowOffset(FVector2D::ZeroVector) .SetShadowColorAndOpacity(FLinearColor::Black) .SetHighlightColor(FLinearColor(0.02f, 0.3f, 0.0f)) .SetHighlightShape(BOX_BRUSH("Common/TextBlockHighlightShape", FMargin(3.f / 8.f)));
211 Вызывает Set("Tutorials.Content.Text", RichTextNormal)
213 Вызывает Set("Tutorials.Content.TextBold", FTextBlockStyle(RichTextNormal) .SetFont(DEFAULT_FONT("Bold", 11)))
216 Вызывает Set("Tutorials.Content.HeaderText1", FTextBlockStyle(RichTextNormal) .SetFontSize(20))
219 Вызывает Set("Tutorials.Content.HeaderText2", FTextBlockStyle(RichTextNormal) .SetFontSize(16))
223 Объявляет — const FButtonStyle RichTextHyperlinkButton = FButtonStyle() .SetNormal(CORE_BORDER_BRUSH("Old/HyperlinkDotted", FMargin(0, 0, 0, 3 / 16.0f), FLinearColor::Blue)) .SetPressed(FSlateNoResource()) .SetHovered(CORE_BORDER_BRUSH("Old/HyperlinkUnderline", FMargin(0, 0, 0, 3 / 16.0f), FLinearColor::Blue));
228 Объявляет — const FTextBlockStyle RichTextHyperlinkText = FTextBlockStyle(RichTextNormal) .SetColorAndOpacity(FLinearColor::Blue);
231 Вызывает Set("Tutorials.Content.HyperlinkText", RichTextHyperlinkText)
234 Вызывает Set("TutorialEditableText.Editor.HyperlinkText", RichTextHyperlinkText)
236 Объявляет — const FHyperlinkStyle RichTextHyperlink = FHyperlinkStyle() .SetUnderlineStyle(RichTextHyperlinkButton) .SetTextStyle(RichTextHyperlinkText) .SetPadding(FMargin(0.0f));
240 Вызывает Set("Tutorials.Content.Hyperlink", RichTextHyperlink)
242 Вызывает Set("Tutorials.Content.ExternalLink", new IMAGE_BRUSH("Tutorials/ExternalLink", Icon16x16, FLinearColor::Blue))
245 Вызывает Set("TutorialEditableText.Editor.Hyperlink", RichTextHyperlink)
251 Объявляет — const FLinearColor NormalColor(FColor(0xffeff3f3));
252 Объявляет — const FLinearColor SelectedColor(FColor(0xffdbe4d5));
253 Объявляет — const FLinearColor HoverColor(FColor(0xffdbe4e4));
254 Объявляет — const FLinearColor DisabledColor(FColor(0xaaaaaa));
255 Объявляет — const FLinearColor TextColor(FColor(0xff2c3e50));
257 Вызывает Set("TutorialEditableText.RoundedBackground", new BOX_BRUSH("Common/RoundedSelection_16x", 4.0f / 16.0f, FLinearColor(FColor(0xffeff3f3))))
259 Вызывает Set("TutorialEditableText.Toolbar.HyperlinkImage", new IMAGE_BRUSH("Tutorials/hyperlink", Icon16x16, TextColor))
260 Вызывает Set("TutorialEditableText.Toolbar.ImageImage", new IMAGE_BRUSH("Tutorials/Image", Icon16x16, TextColor))
262 Вызывает Set("TutorialEditableText.Toolbar.TextColor", TextColor)
264 Вызывает Set("TutorialEditableText.Toolbar.Text", FTextBlockStyle(FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) .SetFont(DEFAULT_FONT("Regular", 10)) .SetColorAndOpacity(TextColor) )
269 Вызывает Set("TutorialEditableText.Toolbar.BoldText", FTextBlockStyle(FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) .SetFont(DEFAULT_FONT("Bold", 10)) .SetColorAndOpacity(TextColor) )
274 Вызывает Set("TutorialEditableText.Toolbar.ItalicText", FTextBlockStyle(FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) .SetFont(DEFAULT_FONT("Italic", 10)) .SetColorAndOpacity(TextColor) )
279 Вызывает Set("TutorialEditableText.Toolbar.Checkbox", FCheckBoxStyle() .SetCheckBoxType(ESlateCheckBoxType::CheckBox) .SetUncheckedImage(IMAGE_BRUSH("Common/CheckBox", Icon16x16, FLinearColor::White)) .SetUncheckedHoveredImage(IMAGE_BRUSH("Common/CheckBox", Icon16x16, HoverColor)) .SetUncheckedPressedImage(IMAGE_BRUSH("Common/CheckBox_Hovered", Icon16x16, HoverColor)) .SetCheckedImage(IMAGE_BRUSH("Common/CheckBox_Checked_Hovered", Icon16x16, FLinearColor::White)) .SetCheckedHoveredImage(IMAGE_BRUSH("Common/CheckBox_Checked_Hovered", Icon16x16, HoverColor)) .SetCheckedPressedImage(IMAGE_BRUSH("Common/CheckBox_Checked", Icon16x16, HoverColor)) .SetUndeterminedImage(IMAGE_BRUSH("Common/CheckBox_Undetermined", Icon16x16, FLinearColor::White)) .SetUndeterminedHoveredImage(IMAGE_BRUSH("Common/CheckBox_Undetermined_Hovered", Icon16x16, HoverColor)) .SetUndeterminedPressedImage(IMAGE_BRUSH("Common/CheckBox_Undetermined_Hovered", Icon16x16, FLinearColor::White)) )
292 Вызывает Set("TutorialEditableText.Toolbar.ToggleButtonCheckbox", FCheckBoxStyle() .SetCheckBoxType(ESlateCheckBoxType::ToggleButton) .SetUncheckedImage(BOX_BRUSH("Tutorials/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), NormalColor)) .SetUncheckedHoveredImage(BOX_BRUSH("Tutorials/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), HoverColor)) .SetUncheckedPressedImage(BOX_BRUSH("Tutorials/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), HoverColor)) .SetCheckedImage(BOX_BRUSH("Tutorials/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), SelectedColor)) .SetCheckedHoveredImage(BOX_BRUSH("Tutorials/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), HoverColor)) .SetCheckedPressedImage(BOX_BRUSH("Tutorials/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), HoverColor)) )
302 Объявляет — const FButtonStyle TutorialButton = FButtonStyle() .SetNormal(BOX_BRUSH("Tutorials/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), NormalColor)) .SetHovered(BOX_BRUSH("Tutorials/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), HoverColor)) .SetPressed(BOX_BRUSH("Tutorials/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), SelectedColor)) .SetNormalPadding(FMargin(2, 2, 2, 2)) .SetPressedPadding(FMargin(2, 3, 2, 1));
308 Вызывает Set("TutorialEditableText.Toolbar.Button", TutorialButton)
310 Объявляет — const FComboButtonStyle ComboButton = FComboButtonStyle() .SetButtonStyle(FButtonStyle()) .SetDownArrowImage(IMAGE_BRUSH("Common/ComboArrow", Icon8x8)) .SetMenuBorderBrush(BOX_BRUSH("Tutorials/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), NormalColor)) .SetMenuBorderPadding(FMargin(0.0f));
315 Вызывает Set("TutorialEditableText.Toolbar.ComboButton", ComboButton)
318 Объявляет — const FButtonStyle ComboBoxButton = FButtonStyle() .SetNormal(BOX_BRUSH("Tutorials/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), FLinearColor::White)) .SetHovered(BOX_BRUSH("Tutorials/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), FLinearColor::White)) .SetPressed(BOX_BRUSH("Tutorials/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), FLinearColor::White)) .SetNormalPadding(FMargin(2, 2, 2, 2)) .SetPressedPadding(FMargin(2, 3, 2, 1));
325 Объявляет — const FComboButtonStyle ComboBoxComboButton = FComboButtonStyle(ComboButton) .SetButtonStyle(ComboBoxButton) .SetMenuBorderPadding(FMargin(1.0));
329 Вызывает Set("TutorialEditableText.Toolbar.ComboBox", FComboBoxStyle() .SetComboButtonStyle(ComboBoxComboButton) )
335 Вызывает Set("TutorialLaunch.Button", FButtonStyle() .SetNormalPadding(0) .SetPressedPadding(0) .SetNormal(IMAGE_BRUSH("Tutorials/TutorialButton_Default_16x", Icon16x16)) .SetHovered(IMAGE_BRUSH("Tutorials/TutorialButton_Hovered_16x", Icon16x16)) .SetPressed(IMAGE_BRUSH("Tutorials/TutorialButton_Pressed_16x", Icon16x16)) )
343 Вызывает Set("TutorialLaunch.Circle", new IMAGE_BRUSH("Tutorials/Circle_128x", Icon128x128, FLinearColor::White))
344 Вызывает Set("TutorialLaunch.Circle.Color", FLinearColor::Green)
346 Вызывает Set("ClassIcon.EditorTutorial", new IMAGE_BRUSH_SVG("AssetIcons/EditorTutorial_16", Icon16x16))
347 Вызывает Set("ClassThumbnail.EditorTutorial", new IMAGE_BRUSH_SVG("AssetIcons/EditorTutorial_64", Icon16x16))
349 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-172288"></a>

## FEditorTutorialStyle::~FEditorTutorialStyle

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialStyle.cpp, строка 352 · function

```
FEditorTutorialStyle::~FEditorTutorialStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 352–355

```
354 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-172289"></a>

## FEditorTutorialStyle::GetStyleSetName

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialStyle.h, строка 12 · prototype

```
const FName & FEditorTutorialStyle::GetStyleSetName() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172284)

<a id="sym-172290"></a>

## FEditorTutorialStyle::Get

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialStyle.h, строка 14 · prototype

```
const FEditorTutorialStyle & FEditorTutorialStyle::Get()
```

[Разбор связанной реализации](symbols-0173.md#sym-172285)

<a id="sym-172291"></a>

## FEditorTutorialStyle::Shutdown

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialStyle.h, строка 15 · prototype

```
void FEditorTutorialStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0173.md#sym-172286)

<a id="sym-172292"></a>

## FEditorTutorialStyle::~FEditorTutorialStyle

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialStyle.h, строка 17 · prototype

```
FEditorTutorialStyle::~FEditorTutorialStyle()
```

[Разбор связанной реализации](symbols-0173.md#sym-172288)

<a id="sym-172293"></a>

## FEditorTutorialStyle::FEditorTutorialStyle

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/EditorTutorialStyle.h, строка 20 · prototype

```
FEditorTutorialStyle::FEditorTutorialStyle()
```

[Разбор связанной реализации](symbols-0173.md#sym-172287)

<a id="sym-172294"></a>

## IMPLEMENT_MODULE

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 45 · function

```
IMPLEMENT_MODULE(FIntroTutorials,IntroTutorials)
```

Границы Ctags · строки 45–55

```
52 Записывает в bDisableTutorials значение true
54 Записывает в bDesireResettingTutorialSeenFlagOnLoad значение FParse::Param(FCommandLine::Get(), TEXT("ResetTutorials"))
```

<a id="sym-172295"></a>

## FIntroTutorials::AnalyticsEventNameFromTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 57 · function

```
FString FIntroTutorials::AnalyticsEventNameFromTutorial(UEditorTutorial * Tutorial)
```

AST · строки 57–66

```
59 Объявляет — FString TutorialPath = Tutorial->GetOutermost()->GetFName().ToString();
62 Объявляет — FString RightStr;
63 Вызывает TutorialPath.Split( TEXT("/"), NULL, &RightStr, ESearchCase::IgnoreCase, ESearchDir::FromEnd )
65 Возвращает RightStr
```

<a id="sym-172296"></a>

## FIntroTutorials::AddSummonBlueprintTutorialsMenuExtender

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 68 · function

```
TSharedRef<FExtender> FIntroTutorials::AddSummonBlueprintTutorialsMenuExtender(const TSharedRef<FUICommandList> CommandList,const TArray<UObject * > EditingObjects) const
```

AST · строки 68–85

```
70 Объявляет — UObject* PrimaryObject = nullptr;
71 Если (EditingObjects.Num() > 0)
73   Записывает в PrimaryObject значение EditingObjects[0]
76 Объявляет — TSharedRef<FExtender> Extender(new FExtender());
78 Вызывает Extender->AddMenuExtension( "HelpBrowse", EExtensionHook::After, CommandList, FMenuExtensionDelegate::CreateRaw(const_cast<FIntroTutorials*>(this), &FIntroTutorials::AddSummonBlueprintTutorialsMenuExtension, PrimaryObject))
84 Возвращает Extender
```

<a id="sym-172297"></a>

## FIntroTutorials::StartupModule

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 87 · function

```
void FIntroTutorials::StartupModule()
```

AST · строки 87–167

```
89 Вызывает FEditorTutorialStyle::Get()
92 Объявляет — const bool bCommandlet = IsRunningCommandlet();
93 Объявляет — const bool bUnattended = FApp::IsUnattended();
94 Объявляет — const bool bCanEverRender = FApp::CanEverRender();
96 Если (!bDisableTutorials && !bCommandlet && !bUnattended && bCanEverRender)
99   Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
100   Вызывает MainFrameModule.OnMainFrameCreationFinished().AddRaw(this, &FIntroTutorials::MainFrameLoad)
101   Вызывает MainFrameModule.OnMainFrameSDKNotInstalled().AddRaw(this, &FIntroTutorials::HandleSDKNotInstalled)
102   Вызывает MainFrameModule.OnMainFrameRequestResource().AddRaw(this, &FIntroTutorials::HandleRequestResource)
105   Вызывает RegisterSummonTutorialsMenuEntries()
108   Объявляет — FBlueprintEditorModule& BPEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>( "Kismet" );
109   Вызывает BPEditorModule.GetMenuExtensibilityManager()->GetExtenderDelegates().Add(FAssetEditorExtender::CreateRaw(this, &FIntroTutorials::AddSummonBlueprintTutorialsMenuExtender))
112   Вызывает FGameProjectGenerationModule::Get().OnAddCodeToProjectDialogOpened().AddRaw(this, &FIntroTutorials::OnAddCodeToProjectDialogOpened)
117   Вызывает FSourceCodeNavigation::AccessOnCompilerNotFound().AddRaw( this, &FIntroTutorials::HandleCompilerNotFound )
120   Если (bDesireResettingTutorialSeenFlagOnLoad)
122     Вызывает GetMutableDefault<UTutorialStateSettings>()->ClearProgress()
127   Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
128   Объявляет — TSharedRef<IClassTypeActions> EditorTutorialClassActions = MakeShareable(new FClassTypeActions_EditorTutorial());
129   Вызывает RegisteredClassTypeActions.Add(EditorTutorialClassActions)
130   Вызывает AssetTools.RegisterClassTypeActions(EditorTutorialClassActions)
135 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
137 Если (SettingsModule != nullptr)
139   Вызывает SettingsModule->RegisterSettings("Editor", "General", "Tutorials", LOCTEXT("EditorTutorialSettingsName", "Tutorials"), LOCTEXT("EditorTutorialSettingsDescription", "Control what tutorials are available in the Editor."), GetMutableDefault<UEditorTutorialSettings>() )
145   Вызывает SettingsModule->RegisterSettings("Project", "Engine", "Tutorials", LOCTEXT("TutorialSettingsName", "Tutorials"), LOCTEXT("TutorialSettingsDescription", "Control what tutorials are available in this project."), GetMutableDefault<UTutorialSettings>() )
153 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
154 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout("TutorialContent", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FTutorialContentCustomization::MakeInstance))
155 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout("TutorialContentAnchor", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FTutorialContentAnchorCustomization::MakeInstance))
156 Вызывает PropertyEditorModule.RegisterCustomClassLayout("EditorTutorial", FOnGetDetailCustomizationInstance::CreateStatic(&FEditorTutorialDetailsCustomization::MakeInstance))
158 Объявляет — UCurveFloat* ContentIntroCurveAsset = LoadObject<UCurveFloat>(nullptr, TEXT("/Engine/Tutorial/ContentIntroCurve.ContentIntroCurve"));
159 Если (ContentIntroCurveAsset)
161   Вызывает ContentIntroCurveAsset->AddToRoot()
162   Записывает в ContentIntroCurve значение ContentIntroCurveAsset
165 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(TEXT("TutorialsBrowser"), FOnSpawnTab::CreateRaw(this, &FIntroTutorials::SpawnTutorialsBrowserTab)) .SetMenuType(ETabSpawnerMenuType::Hidden)
```

<a id="sym-172298"></a>

## FIntroTutorials::ShutdownModule

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 169 · function

```
void FIntroTutorials::ShutdownModule()
```

AST · строки 169–228

```
171 Вызывает UToolMenus::UnregisterOwner(this)
173 Если (!bDisableTutorials && !IsRunningCommandlet())
175   Вызывает FSourceCodeNavigation::AccessOnCompilerNotFound().RemoveAll( this )
177   Объявляет — FAssetToolsModule* AssetToolsModule = FModuleManager::GetModulePtr<FAssetToolsModule>("AssetTools");
178   Если (AssetToolsModule)
180     Объявляет — IAssetTools& AssetTools = AssetToolsModule->Get();
181     Перебор — for(const auto& RegisteredClassTypeAction : RegisteredClassTypeActions)
183       Вызывает AssetTools.UnregisterClassTypeActions(RegisteredClassTypeAction)
188 Если (BlueprintEditorExtender.IsValid() && FModuleManager::Get().IsModuleLoaded("Kismet"))
190   Объявляет — FBlueprintEditorModule& BPEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>("Kismet");
191   Вызывает BPEditorModule.GetMenuExtensibilityManager()->RemoveExtender(BlueprintEditorExtender)
193 Если (MainMenuExtender.IsValid() && FModuleManager::Get().IsModuleLoaded("LevelEditor"))
195   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>( "LevelEditor" );
196   Вызывает LevelEditorModule.GetMenuExtensibilityManager()->RemoveExtender(MainMenuExtender)
198 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
200   Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
201   Вызывает MainFrameModule.OnMainFrameCreationFinished().RemoveAll(this)
204 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
205 Если (SettingsModule != nullptr)
207   Вызывает SettingsModule->UnregisterSettings("Editor", "General", "Tutorials")
208   Вызывает SettingsModule->UnregisterSettings("Project", "Engine", "Tutorials")
211 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
213   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
214   Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout("TutorialContent")
215   Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout("TutorialWidgetReference")
216   Вызывает PropertyEditorModule.UnregisterCustomClassLayout("EditorTutorial")
219 Если (ContentIntroCurve.IsValid())
221   Вызывает ContentIntroCurve.Get()->RemoveFromRoot()
222   Записывает в ContentIntroCurve значение nullptr
225 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(TEXT("TutorialsBrowser"))
227 Вызывает FEditorTutorialStyle::Shutdown()
```

<a id="sym-172299"></a>

## FIntroTutorials::RegisterSummonTutorialsMenuEntries

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 230 · function

```
void FIntroTutorials::RegisterSummonTutorialsMenuEntries()
```

AST · строки 230–242

```
232 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
233 Объявляет — UToolMenu* HelpMenu = UToolMenus::Get()->ExtendMenu("LevelEditor.MainMenu.Help");
234 Объявляет — FToolMenuSection& Section = HelpMenu->AddSection("Tutorials", LOCTEXT("TutorialsLabel", "Tutorials"), FToolMenuInsert("HelpBrowse", EToolMenuInsertType::After));
235 Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry( "Tutorials", LOCTEXT("TutorialsMenuEntryTitle", "Tutorials"), LOCTEXT("TutorialsMenuEntryToolTip", "Opens up introductory tutorials covering the basics of using the Unreal Engine Editor."), FSlateIcon(FEditorTutorialStyle::Get().GetStyleSetName(), "Tutorials.MenuIcon"), FUIAction(FExecuteAction::CreateRaw(this, &FIntroTutorials::SummonTutorialHome)) ))
```

<a id="sym-172300"></a>

## FIntroTutorials::AddSummonBlueprintTutorialsMenuExtension

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 244 · function

```
void FIntroTutorials::AddSummonBlueprintTutorialsMenuExtension(FMenuBuilder & MenuBuilder,UObject * PrimaryObject)
```

AST · строки 244–269

```
246 Вызывает MenuBuilder.BeginSection("Tutorials", LOCTEXT("TutorialsLabel", "Tutorials"))
247 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("BlueprintMenuEntryTitle", "Blueprint Overview"), LOCTEXT("BlueprintMenuEntryToolTip", "Opens up an introductory overview of Blueprints."), FSlateIcon(FEditorTutorialStyle::Get().GetStyleSetName(), "Tutorials.MenuIcon"), FUIAction(FExecuteAction::CreateRaw(this, &FIntroTutorials::SummonBlueprintTutorialHome, PrimaryObject, true)))
253 Если (PrimaryObject != nullptr)
255   Объявляет — UBlueprint* BP = Cast<UBlueprint>(PrimaryObject);
256   Если (BP != nullptr)
258     Объявляет — UEnum* Enum = StaticEnum<EBlueprintType>();
259     Вызывает check(Enum)
260     Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("BlueprintTutorialsMenuEntryTitle", "{0} Tutorial"), Enum->GetDisplayNameTextByValue(BP->BlueprintType)), LOCTEXT("BlueprintTutorialsMenuEntryToolTip", "Opens up an introductory tutorial covering this particular part of the Blueprint editor."), FSlateIcon(FEditorTutorialStyle::Get().GetStyleSetName(), "Tutorials.MenuIcon"), FUIAction(FExecuteAction::CreateRaw(this, &FIntroTutorials::SummonBlueprintTutorialHome, PrimaryObject, false)))
268 Вызывает MenuBuilder.EndSection()
```

<a id="sym-172301"></a>

## FIntroTutorials::MainFrameLoad

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 271 · function

```
void FIntroTutorials::MainFrameLoad(TSharedPtr<SWindow> InRootWindow,bool bIsRunningStartupDialog)
```

AST · строки 271–287

```
273 Если (!bIsRunningStartupDialog)
276   Если (InRootWindow.IsValid() && !TutorialRoot.IsValid())
278     Операция — InRootWindow->AddOverlaySlot() [ SAssignNew(TutorialRoot, STutorialRoot) ]
285   Вызывает MaybeOpenWelcomeTutorial()
```

<a id="sym-172302"></a>

## FIntroTutorials::SummonTutorialHome

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 289 · function

```
void FIntroTutorials::SummonTutorialHome()
```

Передаёт управление SummonTutorialBrowser без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 289–292

```
291 Вызывает SummonTutorialBrowser()
```

<a id="sym-172303"></a>

## FIntroTutorials::SummonBlueprintTutorialHome

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 294 · function

```
void FIntroTutorials::SummonBlueprintTutorialHome(UObject * Asset,bool bForceWelcome)
```

AST · строки 294–323

```
296 Объявляет — UBlueprint* BP = CastChecked<UBlueprint>(Asset);
298 Объявляет — FName Context("BlueprintOverview");
299 Если (!bForceWelcome)
301   Записывает в Context значение FBlueprintEditor::GetContextFromBlueprintType(BP->BlueprintType)
304 Объявляет — UEditorTutorial* AttractTutorial = nullptr;
305 Объявляет — UEditorTutorial* LaunchTutorial = nullptr;
306 Объявляет — FString BrowserFilter;
307 Вызывает GetDefault<UEditorTutorialSettings>()->FindTutorialInfoForContext(Context, AttractTutorial, LaunchTutorial, BrowserFilter)
309 Объявляет — FIntroTutorials& IntroTutorials = FModuleManager::GetModuleChecked<FIntroTutorials>(TEXT("IntroTutorials"));
311 Если (LaunchTutorial != nullptr)
313   Объявляет — TSharedPtr<SWindow> ContextWindow;
314   Объявляет — TSharedPtr< IToolkit > Toolkit = FToolkitManager::Get().FindEditorForAsset(Asset);
315   Если (ensure(Toolkit.IsValid()))
317     Записывает в ContextWindow значение FSlateApplication::Get().FindWidgetWindow(Toolkit->GetToolkitHost()->GetParentWidget())
318     Вызывает check(ContextWindow.IsValid())
321   Вызывает IntroTutorials.LaunchTutorial(LaunchTutorial, IIntroTutorials::ETutorialStartType::TST_RESTART, ContextWindow)
```

<a id="sym-172304"></a>

## FIntroTutorials::MaybeOpenWelcomeTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 325 · function

```
bool FIntroTutorials::MaybeOpenWelcomeTutorial()
```

AST · строки 325–359

```
327 Если (FParse::Param(FCommandLine::Get(), TEXT("TestTutorialAlerts")) || !FEngineBuildSettings::IsInternalBuild())
330   Объявляет — TSubclassOf<UEditorTutorial> EditorStartupTutorialClass = LoadClass<UEditorTutorial>(NULL, *GetDefault<UEditorTutorialSettings>()->StartupTutorial.ToString(), NULL, LOAD_None, NULL);
331   Если (EditorStartupTutorialClass != nullptr)
333     Объявляет — UEditorTutorial* Tutorial = EditorStartupTutorialClass->GetDefaultObject<UEditorTutorial>();
334     Если (!GetDefault<UTutorialStateSettings>()->HaveSeenTutorial(Tutorial))
336       Вызывает LaunchTutorial(Tutorial)
337       Возвращает true
342   Объявляет — const FString ProjectStartupTutorialPathStr = GetDefault<UTutorialSettings>()->StartupTutorial.ToString();
343   Если (!ProjectStartupTutorialPathStr.IsEmpty())
345     Объявляет — TSubclassOf<UEditorTutorial> ProjectStartupTutorialClass = LoadClass<UEditorTutorial>(NULL, *ProjectStartupTutorialPathStr, NULL, LOAD_None, NULL);
346     Если (ProjectStartupTutorialClass != nullptr)
348       Объявляет — UEditorTutorial* Tutorial = ProjectStartupTutorialClass->GetDefaultObject<UEditorTutorial>();
349       Если (!GetDefault<UTutorialStateSettings>()->HaveSeenTutorial(Tutorial))
351         Вызывает LaunchTutorial(Tutorial)
352         Возвращает true
358 Возвращает false
```

<a id="sym-172305"></a>

## FIntroTutorials::OnAddCodeToProjectDialogOpened

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 361 · function

```
void FIntroTutorials::OnAddCodeToProjectDialogOpened()
```

AST · строки 361–365

```
362 Пустое тело функции.
```

<a id="sym-172306"></a>

## FIntroTutorials::OnNewProjectDialogOpened

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 367 · function

```
void FIntroTutorials::OnNewProjectDialogOpened()
```

AST · строки 367–371

```
368 Пустое тело функции.
```

<a id="sym-172307"></a>

## FIntroTutorials::HandleCompilerNotFound

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 373 · function

```
void FIntroTutorials::HandleCompilerNotFound()
```

AST · строки 373–382

```
375 Ветка препроцессора — #if PLATFORM_WINDOWS
376   Вызывает LaunchTutorialByName( TEXT( "/Engine/Tutorial/Installation/InstallingVisualStudioTutorial.InstallingVisualStudioTutorial" ) )
377   Ветка препроцессора — #elif PLATFORM_MAC
378     Вызывает LaunchTutorialByName( TEXT( "/Engine/Tutorial/Installation/InstallingXCodeTutorial.InstallingXCodeTutorial" ) )
379     Ветка препроцессора — #else
380       Вызывает STUBBED("FIntroTutorials::HandleCompilerNotFound")
```

<a id="sym-172308"></a>

## FIntroTutorials::HandleSDKNotInstalled

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 384 · function

```
void FIntroTutorials::HandleSDKNotInstalled(const FString & PlatformName,const FString & InTutorialAsset)
```

AST · строки 384–394

```
386 Если (FPackageName::IsValidLongPackageName(InTutorialAsset, true))
388   Объявляет — UBlueprint* Blueprint = LoadObject<UBlueprint>(nullptr, *InTutorialAsset);
389   Если (Blueprint)
391     Вызывает LaunchTutorialByName(InTutorialAsset)
```

<a id="sym-172309"></a>

## FIntroTutorials::HandleRequestResource

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 396 · function

```
void FIntroTutorials::HandleRequestResource(const FString & Category,const FString & InTutorialAsset)
```

AST · строки 396–409

```
398 Если (Category == "Tutorial")
400   Если (FPackageName::IsValidLongPackageName(InTutorialAsset, true))
402     Объявляет — UBlueprint* Blueprint = LoadObject<UBlueprint>(nullptr, *InTutorialAsset);
403     Если (Blueprint)
405       Вызывает LaunchTutorialByName(InTutorialAsset)
```

<a id="sym-172310"></a>

## FIntroTutorials::GetHomeButtonVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 411 · function

```
EVisibility FIntroTutorials::GetHomeButtonVisibility() const
```

AST · строки 411–419

```
413 Если (CurrentObjectClass != nullptr)
415   Возвращает CurrentObjectClass->IsChildOf(UBlueprint::StaticClass()) ? EVisibility::Hidden : EVisibility::Visible
418 Возвращает EVisibility::Visible
```

<a id="sym-172311"></a>

## FIntroTutorials::OnIsPicking

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 421 · function

```
FOnIsPicking & FIntroTutorials::OnIsPicking()
```

Границы Ctags · строки 421–424

```
423 Возвращает OnIsPickingDelegate
```

<a id="sym-172312"></a>

## FIntroTutorials::OnValidatePickingCandidate

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 426 · function

```
FOnValidatePickingCandidate & FIntroTutorials::OnValidatePickingCandidate()
```

Границы Ctags · строки 426–429

```
428 Возвращает OnValidatePickingCandidateDelegate
```

<a id="sym-172313"></a>

## FIntroTutorials::SummonTutorialBrowser

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 431 · function

```
void FIntroTutorials::SummonTutorialBrowser()
```

AST · строки 431–438

```
433 Если (TutorialRoot.IsValid())
435   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>( TEXT("LevelEditor") );
436   Записывает в TutorialBrowserDockTab значение LevelEditorModule.GetLevelEditorTabManager()->TryInvokeTab(FTabId("TutorialsBrowser"))
```

<a id="sym-172314"></a>

## FIntroTutorials::DismissTutorialBrowser

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 440 · function

```
void FIntroTutorials::DismissTutorialBrowser()
```

AST · строки 440–447

```
442 Если (TutorialBrowserDockTab.IsValid() && TutorialBrowserDockTab.Pin().IsValid())
444   Вызывает TutorialBrowserDockTab.Pin()->RequestCloseTab()
445   Записывает в TutorialBrowserDockTab значение nullptr
```

<a id="sym-172315"></a>

## FIntroTutorials::AttachWidget

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 449 · function

```
void FIntroTutorials::AttachWidget(TSharedPtr<SWidget> Widget)
```

AST · строки 449–455

```
451 Если (TutorialRoot.IsValid())
453   Вызывает TutorialRoot->AttachWidget(Widget)
```

<a id="sym-172316"></a>

## FIntroTutorials::DetachWidget

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 457 · function

```
void FIntroTutorials::DetachWidget()
```

AST · строки 457–463

```
459 Если (TutorialRoot.IsValid())
461   Вызывает TutorialRoot->DetachWidget()
```

<a id="sym-172317"></a>

## FIntroTutorials::LaunchTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 465 · function

```
void FIntroTutorials::LaunchTutorial(const FString & TutorialAssetName,TSharedPtr<SWindow> InNavigationWindow)
```

Передаёт управление LaunchTutorialByName с аргументами TutorialAssetName, true, InNavigationWindow. Сам вызов записан как отдельная инструкция.

AST · строки 465–468

```
467 Вызывает LaunchTutorialByName(TutorialAssetName, true, InNavigationWindow)
```

<a id="sym-172318"></a>

## FIntroTutorials::LaunchTutorialByName

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 470 · function

```
void FIntroTutorials::LaunchTutorialByName(const FString & InAssetPath,bool bInRestart,TWeakPtr<SWindow> InNavigationWindow,FSimpleDelegate OnTutorialClosed,FSimpleDelegate OnTutorialExited)
```

AST · строки 470–478

```
472 Объявляет — UBlueprint* Blueprint = LoadObject<UBlueprint>(nullptr, *InAssetPath);
473 Если (Blueprint && Blueprint->GeneratedClass)
475   Объявляет — UEditorTutorial* TutorialObject = NewObject<UEditorTutorial>(GetTransientPackage(), Blueprint->GeneratedClass);
476   Вызывает LaunchTutorial(TutorialObject, bInRestart ? IIntroTutorials::ETutorialStartType::TST_RESTART : IIntroTutorials::ETutorialStartType::TST_CONTINUE, InNavigationWindow, OnTutorialClosed, OnTutorialExited)
```

<a id="sym-172319"></a>

## FIntroTutorials::LaunchTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 480 · function

```
void FIntroTutorials::LaunchTutorial(UEditorTutorial * InTutorial,ETutorialStartType InStartType,TWeakPtr<SWindow> InNavigationWindow,FSimpleDelegate OnTutorialClosed,FSimpleDelegate OnTutorialExited)
```

AST · строки 480–493

```
482 Если (TutorialRoot.IsValid())
484   Если (!InNavigationWindow.IsValid())
486     Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
487     Записывает в InNavigationWindow значение MainFrameModule.GetParentWindow()
491   Вызывает TutorialRoot->LaunchTutorial(InTutorial, InStartType, InNavigationWindow, OnTutorialClosed, OnTutorialExited)
```

<a id="sym-172320"></a>

## FIntroTutorials::CloseAllTutorialContent

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 495 · function

```
void FIntroTutorials::CloseAllTutorialContent()
```

AST · строки 495–501

```
497 Если (TutorialRoot.IsValid())
499   Вызывает TutorialRoot->CloseAllTutorialContent()
```

<a id="sym-172321"></a>

## FIntroTutorials::GoToPreviousStage

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 503 · function

```
void FIntroTutorials::GoToPreviousStage()
```

AST · строки 503–509

```
505 Если (TutorialRoot.IsValid())
507   Вызывает TutorialRoot->GoToPreviousStage()
```

<a id="sym-172322"></a>

## FIntroTutorials::GoToNextStage

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 511 · function

```
void FIntroTutorials::GoToNextStage(TWeakPtr<SWindow> InNavigationWindow)
```

AST · строки 511–517

```
513 Если (TutorialRoot.IsValid())
515   Вызывает TutorialRoot->GoToNextStage(InNavigationWindow)
```

<a id="sym-172323"></a>

## FIntroTutorials::CreateTutorialsWidget

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 519 · function

```
TSharedRef<SWidget> FIntroTutorials::CreateTutorialsWidget(FName InContext,TWeakPtr<SWindow> InContextWindow) const
```

AST · строки 519–531

```
521 Если (FGlobalTabmanager::Get()->GetTabPermissionList()->PassesFilter(TEXT("TutorialsBrowser")))
523   Возвращает SNew(STutorialButton) .Context(InContext) .ContextWindow(InContextWindow)
527 Иначе
529   Возвращает SNullWidget::NullWidget
```

<a id="sym-172324"></a>

## FIntroTutorials::CreateTutorialsLoadingWidget

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 533 · function

```
TSharedPtr<SWidget> FIntroTutorials::CreateTutorialsLoadingWidget(TWeakPtr<SWindow> InContextWindow) const
```

AST · строки 533–537

```
535 Возвращает SNew(STutorialLoading) .ContextWindow(InContextWindow)
```

<a id="sym-172325"></a>

## FIntroTutorials::GetIntroCurveValue

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 539 · function

```
float FIntroTutorials::GetIntroCurveValue(float InTime)
```

AST · строки 539–547

```
541 Если (ContentIntroCurve.IsValid())
543   Возвращает ContentIntroCurve.Get()->GetFloatValue(InTime)
546 Возвращает 1.0f
```

<a id="sym-172326"></a>

## FIntroTutorials::SpawnTutorialsBrowserTab

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 549 · function

```
TSharedRef<SDockTab> FIntroTutorials::SpawnTutorialsBrowserTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 549–565

```
551 Объявляет — TAttribute<FText> Label = LOCTEXT("TutorialsBrowserTabLabel", "Tutorials");
553 Объявляет — TSharedRef<SDockTab> NewTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Label(Label) .ToolTip(IDocumentation::Get()->CreateToolTip(Label, nullptr, "Shared/TutorialsBrowser", "Tab"));
558 Объявляет — TSharedRef<STutorialsBrowser> TutorialsBrowser = SNew(STutorialsBrowser) .ExternalCategories(ExternalCategories) .OnLaunchTutorial(FOnLaunchTutorial::CreateRaw(this, &FIntroTutorials::LaunchTutorial));
562 Вызывает NewTab->SetContent(TutorialsBrowser)
564 Возвращает NewTab
```

<a id="sym-172327"></a>

## FIntroTutorials::RegisterCategory

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.cpp, строка 567 · function

```
void FIntroTutorials::RegisterCategory(FTutorialCategory NewCategory)
```

Передаёт управление ExternalCategories.Add с аргументами NewCategory. Сам вызов записан как отдельная инструкция.

AST · строки 567–570

```
569 Вызывает ExternalCategories.Add(NewCategory)
```

<a id="sym-172328"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 22 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnIsPicking,FName &)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnIsPicking,FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-172329"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 25 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(bool,FOnValidatePickingCandidate,TSharedRef<SWidget>,FName &,bool &)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnValidatePickingCandidate,TSharedRef<SWidget>,FName &,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-172330"></a>

## FIntroTutorials::FIntroTutorials

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 36 · prototype

```
FIntroTutorials::FIntroTutorials()
```

Комментарий исходника

```
ctor
```

<a id="sym-172331"></a>

## FIntroTutorials::OnIsPicking

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 39 · prototype

```
FOnIsPicking & FIntroTutorials::OnIsPicking()
```

[Разбор связанной реализации](symbols-0173.md#sym-172311)

Комментарий исходника

```
Get the delegate used to check for whether we are picking widgets
```

<a id="sym-172332"></a>

## FIntroTutorials::OnValidatePickingCandidate

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 42 · prototype

```
FOnValidatePickingCandidate & FIntroTutorials::OnValidatePickingCandidate()
```

[Разбор связанной реализации](symbols-0173.md#sym-172312)

Комментарий исходника

```
Get the delegate used to validate the given widget for pickings
```

<a id="sym-172333"></a>

## FIntroTutorials::GoToPreviousStage

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 44 · prototype

```
void FIntroTutorials::GoToPreviousStage()
```

[Разбор связанной реализации](symbols-0173.md#sym-172321)

<a id="sym-172334"></a>

## FIntroTutorials::GoToNextStage

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 46 · prototype

```
void FIntroTutorials::GoToNextStage(TWeakPtr<SWindow> InNavigationWindow)
```

[Разбор связанной реализации](symbols-0173.md#sym-172322)

<a id="sym-172335"></a>

## FIntroTutorials::GetIntroCurveValue

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 48 · prototype

```
float FIntroTutorials::GetIntroCurveValue(float InTime)
```

[Разбор связанной реализации](symbols-0173.md#sym-172325)

<a id="sym-172336"></a>

## FIntroTutorials::SummonTutorialBrowser

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 50 · prototype

```
void FIntroTutorials::SummonTutorialBrowser()
```

[Разбор связанной реализации](symbols-0173.md#sym-172313)

<a id="sym-172337"></a>

## FIntroTutorials::DismissTutorialBrowser

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 52 · prototype

```
void FIntroTutorials::DismissTutorialBrowser()
```

[Разбор связанной реализации](symbols-0173.md#sym-172314)

<a id="sym-172338"></a>

## FIntroTutorials::AttachWidget

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 54 · prototype

```
void FIntroTutorials::AttachWidget(TSharedPtr<SWidget> Widget)
```

[Разбор связанной реализации](symbols-0173.md#sym-172315)

<a id="sym-172339"></a>

## FIntroTutorials::DetachWidget

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 56 · prototype

```
void FIntroTutorials::DetachWidget()
```

[Разбор связанной реализации](symbols-0173.md#sym-172316)

<a id="sym-172340"></a>

## FIntroTutorials::AnalyticsEventNameFromTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 58 · prototype

```
FString FIntroTutorials::AnalyticsEventNameFromTutorial(UEditorTutorial * Tutorial)
```

[Разбор связанной реализации](symbols-0173.md#sym-172295)

<a id="sym-172341"></a>

## FIntroTutorials::StartupModule

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 63 · prototype

```
void FIntroTutorials::StartupModule()
```

[Разбор связанной реализации](symbols-0173.md#sym-172297)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-172342"></a>

## FIntroTutorials::ShutdownModule

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 64 · prototype

```
void FIntroTutorials::ShutdownModule()
```

[Разбор связанной реализации](symbols-0173.md#sym-172298)

<a id="sym-172343"></a>

## FIntroTutorials::RegisterSummonTutorialsMenuEntries

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 67 · prototype

```
void FIntroTutorials::RegisterSummonTutorialsMenuEntries()
```

[Разбор связанной реализации](symbols-0173.md#sym-172299)

Комментарий исходника

```
Register the menu for summoning the tutorial
```

<a id="sym-172344"></a>

## FIntroTutorials::AddSummonBlueprintTutorialsMenuExtender

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 70 · prototype

```
TSharedRef<FExtender> FIntroTutorials::AddSummonBlueprintTutorialsMenuExtender(const TSharedRef<FUICommandList> CommandList,const TArray<UObject * > EditingObjects) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172296)

Комментарий исходника

```
Add a menu extender to summon context-sensitive Blueprints page
```

<a id="sym-172345"></a>

## FIntroTutorials::AddSummonBlueprintTutorialsMenuExtension

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 73 · prototype

```
void FIntroTutorials::AddSummonBlueprintTutorialsMenuExtension(FMenuBuilder & MenuBuilder,UObject * PrimaryObject)
```

[Разбор связанной реализации](symbols-0173.md#sym-172300)

Комментарий исходника

```
Add a menu entry to summon context-sensitive Blueprints page
```

<a id="sym-172346"></a>

## FIntroTutorials::MainFrameLoad

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 76 · prototype

```
void FIntroTutorials::MainFrameLoad(TSharedPtr<SWindow> InRootWindow,bool bIsRunningStartupDialog)
```

[Разбор связанной реализации](symbols-0173.md#sym-172301)

Комментарий исходника

```
Event to be called when the main frame is loaded
```

<a id="sym-172347"></a>

## FIntroTutorials::SummonTutorialHome

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 79 · prototype

```
void FIntroTutorials::SummonTutorialHome()
```

[Разбор связанной реализации](symbols-0173.md#sym-172302)

Комментарий исходника

```
Summon tutorial home page to front
```

<a id="sym-172348"></a>

## FIntroTutorials::SummonBlueprintTutorialHome

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 82 · prototype

```
void FIntroTutorials::SummonBlueprintTutorialHome(UObject * Asset,bool bForceWelcome)
```

[Разбор связанной реализации](symbols-0173.md#sym-172303)

Комментарий исходника

```
Summon blueprint tutorial home page to front
```

<a id="sym-172349"></a>

## FIntroTutorials::OnTutorialWindowClosed

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 85 · prototype

```
void FIntroTutorials::OnTutorialWindowClosed(const TSharedRef<SWindow> & Window)
```

Комментарий исходника

```
Event to be called when Tutorial window is closed.
```

<a id="sym-172350"></a>

## FIntroTutorials::OnTutorialDismissed

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 88 · prototype

```
void FIntroTutorials::OnTutorialDismissed() const
```

Комментарий исходника

```
Called when tutorial is dismissed, either when finished or aborted.
```

<a id="sym-172351"></a>

## FIntroTutorials::OnAssetEditorOpened

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 91 · prototype

```
void FIntroTutorials::OnAssetEditorOpened(UObject * Asset)
```

Комментарий исходника

```
Event to be called when any asset editor is opened
```

<a id="sym-172352"></a>

## FIntroTutorials::OnAddCodeToProjectDialogOpened

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 94 · prototype

```
void FIntroTutorials::OnAddCodeToProjectDialogOpened()
```

[Разбор связанной реализации](symbols-0173.md#sym-172305)

Комментарий исходника

```
Events to call when editor changes state in various ways
```

<a id="sym-172353"></a>

## FIntroTutorials::OnNewProjectDialogOpened

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 95 · prototype

```
void FIntroTutorials::OnNewProjectDialogOpened()
```

[Разбор связанной реализации](symbols-0173.md#sym-172306)

<a id="sym-172354"></a>

## FIntroTutorials::HandleCompilerNotFound

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 98 · prototype

```
void FIntroTutorials::HandleCompilerNotFound()
```

[Разбор связанной реализации](symbols-0173.md#sym-172307)

Комментарий исходника

```
Events to call when opening the compiler fails
```

<a id="sym-172355"></a>

## FIntroTutorials::HandleSDKNotInstalled

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 101 · prototype

```
void FIntroTutorials::HandleSDKNotInstalled(const FString & PlatformName,const FString & InTutorialAsset)
```

[Разбор связанной реализации](symbols-0173.md#sym-172308)

Комментарий исходника

```
Events to call when SDK isn't installed
```

<a id="sym-172356"></a>

## FIntroTutorials::HandleRequestResource

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 104 · prototype

```
void FIntroTutorials::HandleRequestResource(const FString & Category,const FString & InTutorialName)
```

[Разбор связанной реализации](symbols-0173.md#sym-172309)

Комментарий исходника

```
Handles calls to MainFrameRequestResource that specify a tutorial asset and "Tutorial" category.
```

<a id="sym-172357"></a>

## FIntroTutorials::MaybeOpenWelcomeTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 106 · prototype

```
bool FIntroTutorials::MaybeOpenWelcomeTutorial()
```

[Разбор связанной реализации](symbols-0173.md#sym-172304)

<a id="sym-172358"></a>

## FIntroTutorials::ResetWelcomeTutorials

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 107 · prototype

```
void FIntroTutorials::ResetWelcomeTutorials() const
```

Реализация для этой записи пока не установлена.

<a id="sym-172359"></a>

## FIntroTutorials::GetHomeButtonVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 110 · prototype

```
EVisibility FIntroTutorials::GetHomeButtonVisibility() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172310)

Комментарий исходника

```
Delegate for home button visibility
```

<a id="sym-172360"></a>

## FIntroTutorials::LaunchTutorialByName

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 113 · prototype

```
void FIntroTutorials::LaunchTutorialByName(const FString & InAssetPath,bool bRestart=true,TWeakPtr<SWindow> InNavigationWindow=nullptr,FSimpleDelegate OnTutorialClosed=FSimpleDelegate (),FSimpleDelegate OnTutorialExited=FSimpleDelegate ())
```

[Разбор связанной реализации](symbols-0173.md#sym-172318)

Комментарий исходника

```
Internal helper to launch a tutorial from a path
```

<a id="sym-172361"></a>

## FIntroTutorials::SpawnTutorialsBrowserTab

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 116 · prototype

```
TSharedRef<SDockTab> FIntroTutorials::SpawnTutorialsBrowserTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0173.md#sym-172326)

Комментарий исходника

```
Spawn a tab for browsing tutorials
```

<a id="sym-172362"></a>

## FIntroTutorials::LaunchTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 124 · prototype

```
void FIntroTutorials::LaunchTutorial(const FString & TutorialAssetName,TSharedPtr<SWindow> InNavigationWindow=nullptr)
```

[Разбор связанной реализации](symbols-0173.md#sym-172317)

Комментарий исходника

```
IIntroTutorials interface
```

<a id="sym-172363"></a>

## FIntroTutorials::LaunchTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 125 · prototype

```
void FIntroTutorials::LaunchTutorial(UEditorTutorial * Tutorial,IIntroTutorials::ETutorialStartType InStartType=IIntroTutorials::ETutorialStartType::TST_RESTART,TWeakPtr<SWindow> InNavigationWindow=nullptr,FSimpleDelegate OnTutorialClosed=FSimpleDelegate (),FSimpleDelegate OnTutorialExited=FSimpleDelegate ())
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 336](symbols-0173.md#sym-172304) · [строка 476](symbols-0173.md#sym-172318)

<a id="sym-172364"></a>

## FIntroTutorials::CloseAllTutorialContent

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 126 · prototype

```
void FIntroTutorials::CloseAllTutorialContent()
```

[Разбор связанной реализации](symbols-0173.md#sym-172320)

<a id="sym-172365"></a>

## FIntroTutorials::CreateTutorialsWidget

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 127 · prototype

```
TSharedRef<SWidget> FIntroTutorials::CreateTutorialsWidget(FName InContext,TWeakPtr<SWindow> InContextWindow=nullptr) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172323)

<a id="sym-172366"></a>

## FIntroTutorials::CreateTutorialsLoadingWidget

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 128 · prototype

```
TSharedPtr<SWidget> FIntroTutorials::CreateTutorialsLoadingWidget(TWeakPtr<SWindow> InContextWindow=nullptr) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172324)

<a id="sym-172367"></a>

## FIntroTutorials::RegisterCategory

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/IntroTutorials.h, строка 129 · prototype

```
void FIntroTutorials::RegisterCategory(FTutorialCategory NewCategory)
```

[Разбор связанной реализации](symbols-0173.md#sym-172327)

<a id="sym-172368"></a>

## SEditorTutorials::Construct

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.cpp, строка 9 · function

```
void SEditorTutorials::Construct(const FArguments & InArgs)
```

AST · строки 9–30

```
11 Записывает в bIsNavigationWindow значение false
12 Записывает в ParentWindow значение InArgs._ParentWindow
13 Записывает в OnNextClicked значение InArgs._OnNextClicked
14 Записывает в OnBackClicked значение InArgs._OnBackClicked
15 Записывает в OnHomeClicked значение InArgs._OnHomeClicked
16 Записывает в OnCloseClicked значение InArgs._OnCloseClicked
17 Записывает в OnGetCurrentTutorial значение InArgs._OnGetCurrentTutorial
18 Записывает в OnGetCurrentTutorialStage значение InArgs._OnGetCurrentTutorialStage
19 Записывает в OnWidgetWasDrawn значение InArgs._OnWidgetWasDrawn
20 Записывает в OnWasWidgetDrawn значение InArgs._OnWasWidgetDrawn
22 Записывает в ContentBox значение SNew(SHorizontalBox)
24 Операция — ChildSlot [ ContentBox.ToSharedRef() ]
29 Вызывает RebuildCurrentContent()
```

<a id="sym-172369"></a>

## SEditorTutorials::LaunchTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.cpp, строка 32 · function

```
void SEditorTutorials::LaunchTutorial(bool bInIsNavigationWindow,FSimpleDelegate InOnTutorialClosed,FSimpleDelegate InOnTutorialExited)
```

AST · строки 32–39

```
34 Записывает в bIsNavigationWindow значение bInIsNavigationWindow
35 Записывает в OnTutorialClosed значение InOnTutorialClosed
36 Записывает в OnTutorialExited значение InOnTutorialExited
38 Вызывает RebuildCurrentContent()
```

<a id="sym-172370"></a>

## SEditorTutorials::HideContent

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.cpp, строка 41 · function

```
void SEditorTutorials::HideContent()
```

AST · строки 41–47

```
43 Вызывает HandleHomeClicked()
44 Записывает в bIsNavigationWindow значение false
46 Вызывает RebuildCurrentContent()
```

<a id="sym-172371"></a>

## SEditorTutorials::IsNavigationVisible

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.cpp, строка 49 · function

```
bool SEditorTutorials::IsNavigationVisible() const
```

AST · строки 49–52

```
51 Возвращает bIsNavigationWindow
```

<a id="sym-172372"></a>

## SEditorTutorials::GetBrowserVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.cpp, строка 54 · function

```
EVisibility SEditorTutorials::GetBrowserVisibility() const
```

AST · строки 54–57

```
56 Возвращает OnGetCurrentTutorial.Execute() == nullptr ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-172373"></a>

## SEditorTutorials::GetNavigationVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.cpp, строка 59 · function

```
EVisibility SEditorTutorials::GetNavigationVisibility() const
```

AST · строки 59–62

```
61 Возвращает EVisibility::Collapsed
```

<a id="sym-172374"></a>

## SEditorTutorials::HandleCloseClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.cpp, строка 64 · function

```
void SEditorTutorials::HandleCloseClicked()
```

AST · строки 64–72

```
66 Вызывает OnCloseClicked.ExecuteIfBound()
67 Вызывает OnTutorialClosed.ExecuteIfBound()
69 Вызывает OverlayContent.Reset()
70 Вызывает ContentBox->ClearChildren()
71 Вызывает OnTutorialExited.ExecuteIfBound()
```

<a id="sym-172375"></a>

## SEditorTutorials::HandleBackClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.cpp, строка 74 · function

```
void SEditorTutorials::HandleBackClicked()
```

Передаёт управление OnBackClicked.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–78

```
77 Вызывает OnBackClicked.ExecuteIfBound()
```

<a id="sym-172376"></a>

## SEditorTutorials::HandleHomeClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.cpp, строка 80 · function

```
void SEditorTutorials::HandleHomeClicked()
```

AST · строки 80–88

```
82 Вызывает OnHomeClicked.ExecuteIfBound()
83 Вызывает ContentBox->ClearChildren()
84 Вызывает OnTutorialExited.ExecuteIfBound()
86 Объявляет — FIntroTutorials& IntroTutorials = FModuleManager::GetModuleChecked<FIntroTutorials>(TEXT("IntroTutorials"));
87 Вызывает IntroTutorials.SummonTutorialBrowser()
```

<a id="sym-172377"></a>

## SEditorTutorials::HandleNextClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.cpp, строка 90 · function

```
void SEditorTutorials::HandleNextClicked()
```

Передаёт управление OnNextClicked.ExecuteIfBound с аргументами ParentWindow. Сам вызов записан как отдельная инструкция.

AST · строки 90–94

```
93 Вызывает OnNextClicked.ExecuteIfBound(ParentWindow)
```

<a id="sym-172378"></a>

## SEditorTutorials::IsBackButtonEnabled

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.cpp, строка 96 · function

```
bool SEditorTutorials::IsBackButtonEnabled() const
```

AST · строки 96–104

```
98 Объявляет — UEditorTutorial* CurrentTutorial = OnGetCurrentTutorial.Execute();
99 Объявляет — int32 CurrentTutorialStage = OnGetCurrentTutorialStage.Execute();
101 Объявляет — const bool bStepsPassed = (CurrentTutorial != nullptr) && (CurrentTutorialStage > 0);
102 Объявляет — const bool bPreviousTutorialAvailable = (CurrentTutorial != nullptr) && (CurrentTutorialStage == 0) && (CurrentTutorial->PreviousTutorial != nullptr);
103 Возвращает bStepsPassed || bPreviousTutorialAvailable
```

<a id="sym-172379"></a>

## SEditorTutorials::IsHomeButtonEnabled

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.cpp, строка 106 · function

```
bool SEditorTutorials::IsHomeButtonEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–109

```
108 Возвращает true
```

<a id="sym-172380"></a>

## SEditorTutorials::IsNextButtonEnabled

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.cpp, строка 111 · function

```
bool SEditorTutorials::IsNextButtonEnabled() const
```

AST · строки 111–119

```
113 Объявляет — UEditorTutorial* CurrentTutorial = OnGetCurrentTutorial.Execute();
114 Объявляет — int32 CurrentTutorialStage = OnGetCurrentTutorialStage.Execute();
116 Объявляет — const bool bStepsRemaining = (CurrentTutorial != nullptr) && (CurrentTutorialStage + 1 < CurrentTutorial->Stages.Num());
117 Объявляет — const bool bNextTutorialAvailable = (CurrentTutorial != nullptr) && (CurrentTutorialStage + 1 >= CurrentTutorial->Stages.Num()) && (CurrentTutorial->NextTutorial != nullptr);
118 Возвращает bStepsRemaining || bNextTutorialAvailable
```

<a id="sym-172381"></a>

## SEditorTutorials::GetProgress

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.cpp, строка 121 · function

```
float SEditorTutorials::GetProgress() const
```

AST · строки 121–127

```
123 Объявляет — UEditorTutorial* CurrentTutorial = OnGetCurrentTutorial.Execute();
124 Объявляет — int32 CurrentTutorialStage = OnGetCurrentTutorialStage.Execute();
126 Возвращает (CurrentTutorial != nullptr && CurrentTutorial->Stages.Num() > 0) ? (float)(CurrentTutorialStage + 1) / (float)CurrentTutorial->Stages.Num() : 0.0f
```

<a id="sym-172382"></a>

## SEditorTutorials::RebuildCurrentContent

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.cpp, строка 129 · function

```
void SEditorTutorials::RebuildCurrentContent()
```

AST · строки 129–167

```
131 Объявляет — UEditorTutorial* CurrentTutorial = OnGetCurrentTutorial.Execute();
132 Объявляет — int32 CurrentTutorialStage = OnGetCurrentTutorialStage.Execute();
134 Записывает в OverlayContent значение nullptr
135 Вызывает ContentBox->ClearChildren()
136 Если (CurrentTutorial != nullptr && CurrentTutorialStage < CurrentTutorial->Stages.Num())
138   Операция — ContentBox->AddSlot() [ SAssignNew(OverlayContent, STutorialOverlay, CurrentTutorial, &CurrentTutorial->Stages[CurrentTutorialStage]) .OnClosed(FSimpleDelegate::CreateSP(this, &SEditorTutorials::HandleCloseClicked)) .IsStandalone(CurrentTutorial->bIsStandalone) .ParentWindow(ParentWindow) .AllowNonWidgetContent(bIsNavigationWindow) .OnBackClicked(FSimpleDelegate::CreateSP(this, &SEditorTutorials::HandleBackClicked)) .OnHomeClicked(FSimpleDelegate::CreateSP(this, &SEditorTutorials::HandleHomeClicked)) .OnNextClicked(FSimpleDelegate::CreateSP(this, &SEditorTutorials::HandleNextClicked)) .IsBackEnabled(this, &SEditorTutorials::IsBackButtonEnabled) .IsHomeEnabled(this, &SEditorTutorials::IsHomeButtonEnabled) .IsNextEnabled(this, &SEditorTutorials::IsNextButtonEnabled) .OnWidgetWasDrawn(OnWidgetWasDrawn) .OnWasWidgetDrawn(OnWasWidgetDrawn) ]
155 Иначе
158   Операция — ContentBox->AddSlot() [ SAssignNew(OverlayContent, STutorialOverlay, nullptr, nullptr) .OnClosed(FSimpleDelegate::CreateSP(this, &SEditorTutorials::HandleCloseClicked)) .IsStandalone(false) .ParentWindow(ParentWindow) .AllowNonWidgetContent(false) ]
```

<a id="sym-172383"></a>

## SEditorTutorials::GetParentWindow

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.cpp, строка 169 · function

```
TSharedPtr<SWindow> SEditorTutorials::GetParentWindow() const
```

AST · строки 169–172

```
171 Возвращает ParentWindow.IsValid() ? ParentWindow.Pin() : TSharedPtr<SWindow>()
```

<a id="sym-172384"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.h, строка 16 · prototype

```
DECLARE_DELEGATE_OneParam(FOnNextClicked,TWeakPtr<SWindow>)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNextClicked,TWeakPtr<SWindow>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-172385"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.h, строка 19 · prototype

```
DECLARE_DELEGATE_RetVal(UEditorTutorial *,FOnGetCurrentTutorial)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (UEditorTutorial *,FOnGetCurrentTutorial). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-172386"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.h, строка 22 · prototype

```
DECLARE_DELEGATE_RetVal(int32,FOnGetCurrentTutorialStage)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (int32,FOnGetCurrentTutorialStage). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-172387"></a>

## SEditorTutorials::SLATE_BEGIN_ARGS

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.h, строка 29 · function

```
SEditorTutorials::SLATE_BEGIN_ARGS(SEditorTutorials)
```

Выполняет присваивание _Visibility из EVisibility::SelfHitTestInvisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–32

```
31 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-172388"></a>

## SEditorTutorials::SLATE_EVENT

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.h, строка 34 · prototype

```
SEditorTutorials::SLATE_EVENT(FSimpleDelegate,OnCloseClicked)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-172389"></a>

## SEditorTutorials::LaunchTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.h, строка 50 · prototype

```
void SEditorTutorials::LaunchTutorial(bool bInIsNavigationWindow,FSimpleDelegate InOnTutorialClosed,FSimpleDelegate InOnTutorialExited)
```

[Разбор связанной реализации](symbols-0173.md#sym-172369)

Комментарий исходника

```
Launch a tutorial - will interrogate parent to get the tutorial data to display
```

<a id="sym-172390"></a>

## SEditorTutorials::HideContent

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.h, строка 53 · prototype

```
void SEditorTutorials::HideContent()
```

[Разбор связанной реализации](symbols-0173.md#sym-172370)

Комментарий исходника

```
hide the tutorials browser in this window
```

<a id="sym-172391"></a>

## SEditorTutorials::GetParentWindow

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.h, строка 56 · prototype

```
TSharedPtr<SWindow> SEditorTutorials::GetParentWindow() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172383)

Комментарий исходника

```
Get parent window for this widget
```

<a id="sym-172392"></a>

## SEditorTutorials::RebuildCurrentContent

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.h, строка 59 · prototype

```
void SEditorTutorials::RebuildCurrentContent()
```

[Разбор связанной реализации](symbols-0173.md#sym-172382)

Комментарий исходника

```
Rebuild content according to the current tutorial state
```

<a id="sym-172393"></a>

## SEditorTutorials::IsNavigationVisible

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.h, строка 62 · prototype

```
bool SEditorTutorials::IsNavigationVisible() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172371)

Комментарий исходника

```
@return whether the navigation controls are currently visible
```

<a id="sym-172394"></a>

## SEditorTutorials::GetBrowserVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.h, строка 66 · prototype

```
EVisibility SEditorTutorials::GetBrowserVisibility() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172372)

Комментарий исходника

```
Handle whether we should display the browser
```

<a id="sym-172395"></a>

## SEditorTutorials::GetNavigationVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.h, строка 69 · prototype

```
EVisibility SEditorTutorials::GetNavigationVisibility() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172373)

Комментарий исходника

```
Handle whether we should display the navigation buttons
```

<a id="sym-172396"></a>

## SEditorTutorials::HandleCloseClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.h, строка 72 · prototype

```
void SEditorTutorials::HandleCloseClicked()
```

[Разбор связанной реализации](symbols-0173.md#sym-172374)

Комментарий исходника

```
Handle hitting the close button on the browser or a standalone widget
```

<a id="sym-172397"></a>

## SEditorTutorials::HandleHomeClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.h, строка 75 · prototype

```
void SEditorTutorials::HandleHomeClicked()
```

[Разбор связанной реализации](symbols-0173.md#sym-172376)

Комментарий исходника

```
Handle hitting the home button in the navigation window
```

<a id="sym-172398"></a>

## SEditorTutorials::HandleBackClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.h, строка 78 · prototype

```
void SEditorTutorials::HandleBackClicked()
```

[Разбор связанной реализации](symbols-0173.md#sym-172375)

Комментарий исходника

```
Handle hitting the back button in the navigation window
```

<a id="sym-172399"></a>

## SEditorTutorials::HandleNextClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.h, строка 81 · prototype

```
void SEditorTutorials::HandleNextClicked()
```

[Разбор связанной реализации](symbols-0173.md#sym-172377)

Комментарий исходника

```
Handle hitting the next button in the navigation window
```

<a id="sym-172400"></a>

## SEditorTutorials::IsBackButtonEnabled

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.h, строка 84 · prototype

```
bool SEditorTutorials::IsBackButtonEnabled() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172378)

Комментарий исходника

```
Get enabled state of the back button
```

<a id="sym-172401"></a>

## SEditorTutorials::IsHomeButtonEnabled

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.h, строка 87 · prototype

```
bool SEditorTutorials::IsHomeButtonEnabled() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172379)

Комментарий исходника

```
Get enabled state of the home button
```

<a id="sym-172402"></a>

## SEditorTutorials::IsNextButtonEnabled

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.h, строка 90 · prototype

```
bool SEditorTutorials::IsNextButtonEnabled() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172380)

Комментарий исходника

```
Get enabled state of the next button
```

<a id="sym-172403"></a>

## SEditorTutorials::GetProgress

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/SEditorTutorials.h, строка 93 · prototype

```
float SEditorTutorials::GetProgress() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172381)

Комментарий исходника

```
Get the current progress to display in the progress bar
```

<a id="sym-172404"></a>

## STutorialButton::Construct

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.cpp, строка 35 · function

```
void STutorialButton::Construct(const FArguments & InArgs)
```

AST · строки 35–68

```
37 Записывает в Context значение InArgs._Context
38 Записывает в ContextWindow значение InArgs._ContextWindow
40 Записывает в bTestAlerts значение FParse::Param(FCommandLine::Get(), TEXT("TestTutorialAlerts"))
42 Записывает в bPendingClickAction значение false
43 Записывает в bTutorialAvailable значение false
44 Записывает в bTutorialCompleted значение false
45 Записывает в bTutorialDismissed значение false
46 Записывает в AlertStartTime значение 0.0f
48 Вызывает PulseAnimation.AddCurve(0.0f, TutorialButtonConstants::PulseAnimationLength, ECurveEaseFunction::Linear)
49 Вызывает RegisterActiveTimer( 0.f, FWidgetActiveTimerDelegate::CreateSP( this, &STutorialButton::OpenTutorialPostConstruct ) )
51 Объявляет — IIntroTutorials& IntroTutorials = FModuleManager::LoadModuleChecked<IIntroTutorials>(TEXT("IntroTutorials"));
52 Записывает в LoadingWidget значение IntroTutorials.CreateTutorialsLoadingWidget(ContextWindow)
54 Операция — ChildSlot [ SNew(SButton) .AddMetaData<FTagMetaData>(*FString::Printf(TEXT("%s.TutorialLaunchButton"), *Context.ToString())) .ButtonStyle(FEditorTutorialStyle::Get(), "TutorialLaunch.Button") .ToolTipText(this, &STutorialButton::GetButtonToolTip) .OnClicked(this, &STutorialButton::HandleButtonClicked) .ContentPadding(0.0f) [ SNew(SBox) .WidthOverride(16) .HeightOverride(16) ] ]
```

<a id="sym-172405"></a>

## STutorialButton::OpenTutorialPostConstruct

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.cpp, строка 70 · function

```
EActiveTimerReturnType STutorialButton::OpenTutorialPostConstruct(double InCurrentTime,float InDeltaTime)
```

AST · строки 70–96

```
73 Вызывает PulseAnimation.Play(this->AsShared(), true)
75 Вызывает RefreshStatus()
77 Если (bTutorialAvailable && CachedAttractTutorial != nullptr && !bTutorialDismissed && !bTutorialCompleted && !GetMutableDefault<UTutorialStateSettings>()->AreAllTutorialsDismissed())
80   Объявляет — FIntroTutorials& IntroTutorials = FModuleManager::GetModuleChecked<FIntroTutorials>( TEXT( "IntroTutorials" ) );
81   Объявляет — const bool bRestart = true;
82   Вызывает IntroTutorials.LaunchTutorial(CachedAttractTutorial, bRestart ? IIntroTutorials::ETutorialStartType::TST_RESTART : IIntroTutorials::ETutorialStartType::TST_CONTINUE, ContextWindow)
85 Если ( ShouldShowAlert() )
87   Записывает в AlertStartTime значение FPlatformTime::Seconds()
90 Если ( CachedLaunchTutorial != nullptr )
92   Записывает в TutorialTitle значение CachedLaunchTutorial->Title
95 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-172406"></a>

## GetAnimationValues

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.cpp, строка 98 · function

```
void GetAnimationValues(float InAnimationProgress,float & OutAlphaFactor0,float & OutPulseFactor0,float & OutAlphaFactor1,float & OutPulseFactor1)
```

AST · строки 98–108

```
100 Записывает в InAnimationProgress значение FMath::Fmod(InAnimationProgress * 2.0f, 1.0f)
102 Записывает в OutAlphaFactor0 значение FMath::Square(1.0f - InAnimationProgress)
103 Записывает в OutPulseFactor0 значение 1.0f - FMath::Square(1.0f - InAnimationProgress)
105 Объявляет — float OffsetProgress = FMath::Fmod(InAnimationProgress + 0.25f, 1.0f);
106 Записывает в OutAlphaFactor1 значение FMath::Square(1.0f - OffsetProgress)
107 Записывает в OutPulseFactor1 значение 1.0f - FMath::Square(1.0f - OffsetProgress)
```

<a id="sym-172407"></a>

## STutorialButton::OnPaint

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.cpp, строка 110 · function

```
int32 STutorialButton::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 110–155

```
112 Записывает в LayerId значение SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled) + 1000
114 Если ( PulseAnimation.IsPlaying() )
116   Объявляет — float AlphaFactor0 = 0.0f;
117   Объявляет — float AlphaFactor1 = 0.0f;
118   Объявляет — float PulseFactor0 = 0.0f;
119   Объявляет — float PulseFactor1 = 0.0f;
120   Вызывает GetAnimationValues(PulseAnimation.GetLerp(), AlphaFactor0, PulseFactor0, AlphaFactor1, PulseFactor1)
122   Объявляет — const FSlateBrush* PulseBrush = FEditorTutorialStyle::Get().GetBrush(TEXT("TutorialLaunch.Circle"));
123   Объявляет — const FLinearColor PulseColor = FEditorTutorialStyle::Get().GetColor(TEXT("TutorialLaunch.Circle.Color"));
126   Объявляет — const FVector2D WindowSize = OutDrawElements.GetPaintWindow()->GetSizeInScreen();
127   Объявляет — FSlateRect WindowClippingRect(0.0f, 0.0f, WindowSize.X, WindowSize.Y);
130   Объявляет — FVector2D PulseOffset = FVector2D(PulseFactor0 * TutorialButtonConstants::MaxPulseOffset, PulseFactor0 * TutorialButtonConstants::MaxPulseOffset);
132   Объявляет — FVector2D BorderPosition = (FVector2D(AllottedGeometry.AbsolutePosition) - ((FVector2D(PulseBrush->Margin.Left, PulseBrush->Margin.Top) * PulseBrush->ImageSize * AllottedGeometry.Scale) + PulseOffset));
133   Объявляет — FVector2D BorderSize = ((AllottedGeometry.GetLocalSize() * AllottedGeometry.Scale) + (PulseOffset * 2.0f) + (FVector2D(PulseBrush->Margin.Right * 2.0f, PulseBrush->Margin.Bottom * 2.0f) * PulseBrush->ImageSize * AllottedGeometry.Scale));
135   Объявляет — FPaintGeometry BorderGeometry(BorderPosition, BorderSize, AllottedGeometry.Scale);
138   Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId++, BorderGeometry, PulseBrush, ESlateDrawEffect::None, FLinearColor(PulseColor.R, PulseColor.G, PulseColor.B, AlphaFactor0))
142   Объявляет — FVector2D PulseOffset = FVector2D(PulseFactor1 * TutorialButtonConstants::MaxPulseOffset, PulseFactor1 * TutorialButtonConstants::MaxPulseOffset);
144   Объявляет — FVector2D BorderPosition = (FVector2D(AllottedGeometry.AbsolutePosition) - ((FVector2D(PulseBrush->Margin.Left, PulseBrush->Margin.Top) * PulseBrush->ImageSize * AllottedGeometry.Scale) + PulseOffset));
145   Объявляет — FVector2D BorderSize = ((AllottedGeometry.Size * AllottedGeometry.Scale) + (PulseOffset * 2.0f) + (FVector2D(PulseBrush->Margin.Right * 2.0f, PulseBrush->Margin.Bottom * 2.0f) * PulseBrush->ImageSize * AllottedGeometry.Scale));
147   Объявляет — FPaintGeometry BorderGeometry(BorderPosition, BorderSize, AllottedGeometry.Scale);
150   Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId++, BorderGeometry, PulseBrush, ESlateDrawEffect::None, FLinearColor(PulseColor.R, PulseColor.G, PulseColor.B, AlphaFactor1))
154 Возвращает LayerId
```

<a id="sym-172408"></a>

## STutorialButton::HandleButtonClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.cpp, строка 157 · function

```
FReply STutorialButton::HandleButtonClicked()
```

AST · строки 157–182

```
159 Если (bPendingClickAction)
162   Возвращает FReply::Handled()
165 Вызывает RefreshStatus()
167 Если (FEngineAnalytics::IsAvailable())
169   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
170   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Context"), Context.ToString()))
171   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("TimeSinceAlertStarted"), (AlertStartTime != 0.0f && ShouldShowAlert()) ? (FPlatformTime::Seconds() - AlertStartTime) : -1.0f))
172   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("LaunchedBrowser"), ShouldLaunchBrowser()))
174   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Rocket.Tutorials.ClickedContextButton"), EventAttributes)
177 Записывает в bPendingClickAction значение true
178 Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &STutorialButton::HandleButtonClicked_AssetRegistryChecker))
179 Объявляет — FIntroTutorials& IntroTutorials = FModuleManager::GetModuleChecked<FIntroTutorials>(TEXT("IntroTutorials"));
180 Вызывает IntroTutorials.AttachWidget(LoadingWidget)
181 Возвращает FReply::Handled()
```

<a id="sym-172409"></a>

## STutorialButton::HandleButtonClicked_AssetRegistryChecker

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.cpp, строка 184 · function

```
EActiveTimerReturnType STutorialButton::HandleButtonClicked_AssetRegistryChecker(double InCurrentTime,float InDeltaTime)
```

AST · строки 184–225

```
187 Объявляет — FAssetRegistryModule& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
188 Объявляет — bool IsStillLoading = AssetRegistry.Get().IsLoadingAssets();
189 Если (IsStillLoading)
192   Возвращает EActiveTimerReturnType::Continue
196 Если (ShouldLaunchBrowser())
198   Вызывает RefreshStatus()
202 Объявляет — FIntroTutorials& IntroTutorials = FModuleManager::GetModuleChecked<FIntroTutorials>(TEXT("IntroTutorials"));
203 Вызывает IntroTutorials.DetachWidget()
204 Если (ShouldLaunchBrowser())
206   Вызывает IntroTutorials.SummonTutorialBrowser()
208 Иначе
208   Если (CachedLaunchTutorial != nullptr)
211     Объявляет — auto Delegate = FSimpleDelegate::CreateSP(this, &STutorialButton::HandleTutorialExited);
213     Вызывает IntroTutorials.LaunchTutorial(CachedLaunchTutorial, IIntroTutorials::ETutorialStartType::TST_RESTART, ContextWindow, Delegate, Delegate)
217     Объявляет — const bool bDismissAcrossSessions = true;
218     Вызывает GetMutableDefault<UTutorialStateSettings>()->DismissTutorial(CachedLaunchTutorial, bDismissAcrossSessions)
219     Вызывает GetMutableDefault<UTutorialStateSettings>()->SaveProgress()
220     Записывает в bTutorialDismissed значение true
223 Записывает в bPendingClickAction значение false
224 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-172410"></a>

## STutorialButton::OnMouseButtonDown

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.cpp, строка 227 · function

```
FReply STutorialButton::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 227–284

```
229 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
231   Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
232   Объявляет — FMenuBuilder MenuBuilder(bInShouldCloseWindowAfterMenuSelection, nullptr);
234   Объявляет — const bool bShouldShowAlert = ShouldShowAlert();
235   Объявляет — const bool bAreAllTutorialsDismissed = GetMutableDefault<UTutorialStateSettings>()->AreAllTutorialsDismissed();
237   Если (bShouldShowAlert || !bAreAllTutorialsDismissed)
239     Если (bShouldShowAlert)
241       Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DismissReminder", "Don't Remind Me Again"), LOCTEXT("DismissReminderTooltip", "Selecting this option will prevent the tutorial blip from being displayed again, even if you choose not to complete the tutorial."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &STutorialButton::DismissAlert)) )
249     Если (!bAreAllTutorialsDismissed)
251       Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DismissAllReminders", "Dismiss All Tutorial Reminders"), LOCTEXT("DismissAllRemindersTooltip", "Selecting this option will prevent all tutorial blips from being displayed."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &STutorialButton::DismissAllAlerts)) )
259     Вызывает MenuBuilder.AddMenuSeparator()
262   Если (bTutorialAvailable)
264     Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("LaunchTutorialPattern", "Start Tutorial: {0}"), TutorialTitle), FText::Format(LOCTEXT("TutorialLaunchToolTip", "Click to begin the '{0}' tutorial"), TutorialTitle), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &STutorialButton::LaunchTutorial)) )
272   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("LaunchBrowser", "Show Available Tutorials"), LOCTEXT("LaunchBrowserTooltip", "Display the tutorials browser"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &STutorialButton::LaunchBrowser)) )
279   Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
281   Вызывает FSlateApplication::Get().PushMenu(SharedThis(this), WidgetPath, MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect::ContextMenu)
283 Возвращает FReply::Handled()
```

<a id="sym-172411"></a>

## STutorialButton::DismissAlert

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.cpp, строка 286 · function

```
void STutorialButton::DismissAlert()
```

AST · строки 286–315

```
288 Вызывает RefreshStatus()
290 Если ( FEngineAnalytics::IsAvailable() )
292   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
293   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Context"), Context.ToString()))
294   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("TimeSinceAlertStarted"), (AlertStartTime != 0.0f && ShouldShowAlert()) ? (FPlatformTime::Seconds() - AlertStartTime) : -1.0f))
296   Вызывает FEngineAnalytics::GetProvider().RecordEvent( TEXT("Rocket.Tutorials.DismissedTutorialAlert"), EventAttributes )
300 Объявляет — const bool bDismissAcrossSessions = true;
301 Если (CachedAttractTutorial != nullptr)
303   Вызывает GetMutableDefault<UTutorialStateSettings>()->DismissTutorial(CachedAttractTutorial, bDismissAcrossSessions)
304   Записывает в CachedAttractTutorial значение nullptr
306 Если ( CachedLaunchTutorial != nullptr)
308   Вызывает GetMutableDefault<UTutorialStateSettings>()->DismissTutorial(CachedLaunchTutorial, bDismissAcrossSessions)
309   Записывает в CachedLaunchTutorial значение nullptr
311 Вызывает GetMutableDefault<UTutorialStateSettings>()->SaveProgress()
312 Записывает в bTutorialDismissed значение true
314 Вызывает RefreshStatus()
```

<a id="sym-172412"></a>

## STutorialButton::DismissAllAlerts

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.cpp, строка 317 · function

```
void STutorialButton::DismissAllAlerts()
```

AST · строки 317–321

```
319 Вызывает GetMutableDefault<UTutorialStateSettings>()->DismissAllTutorials()
320 Вызывает DismissAlert()
```

<a id="sym-172413"></a>

## STutorialButton::LaunchTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.cpp, строка 323 · function

```
void STutorialButton::LaunchTutorial()
```

Передаёт управление HandleButtonClicked без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 323–326

```
325 Вызывает HandleButtonClicked()
```

<a id="sym-172414"></a>

## STutorialButton::LaunchBrowser

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.cpp, строка 328 · function

```
void STutorialButton::LaunchBrowser()
```

AST · строки 328–334

```
330 Вызывает RefreshStatus()
332 Объявляет — FIntroTutorials& IntroTutorials = FModuleManager::GetModuleChecked<FIntroTutorials>(TEXT("IntroTutorials"));
333 Вызывает IntroTutorials.SummonTutorialBrowser()
```

<a id="sym-172415"></a>

## STutorialButton::ShouldLaunchBrowser

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.cpp, строка 336 · function

```
bool STutorialButton::ShouldLaunchBrowser() const
```

AST · строки 336–339

```
338 Возвращает (!bTutorialAvailable || bTutorialCompleted || bTutorialDismissed)
```

<a id="sym-172416"></a>

## STutorialButton::ShouldShowAlert

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.cpp, строка 341 · function

```
bool STutorialButton::ShouldShowAlert() const
```

AST · строки 341–348

```
343 Если (!GIsDemoMode && (bTestAlerts || !FEngineBuildSettings::IsInternalBuild()) && bTutorialAvailable && !(bTutorialCompleted || bTutorialDismissed))
345   Возвращает (!GetMutableDefault<UEditorTutorialSettings>()->bDisableAllTutorialAlerts && !GetMutableDefault<UTutorialStateSettings>()->AreAllTutorialsDismissed())
347 Возвращает false
```

<a id="sym-172417"></a>

## STutorialButton::GetButtonToolTip

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.cpp, строка 350 · function

```
FText STutorialButton::GetButtonToolTip() const
```

AST · строки 350–362

```
352 Если (ShouldLaunchBrowser())
354   Возвращает LOCTEXT("TutorialLaunchBrowserToolTip", "Show Available Tutorials...")
356 Иначе
356   Если (bTutorialAvailable)
358     Возвращает FText::Format(LOCTEXT("TutorialLaunchToolTipPattern", "Click to begin the '{0}' tutorial, or right click for more options"), TutorialTitle)
361 Возвращает LOCTEXT("TutorialToolTip", "Take Tutorial")
```

<a id="sym-172418"></a>

## STutorialButton::RefreshStatus

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.cpp, строка 364 · function

```
void STutorialButton::RefreshStatus()
```

AST · строки 364–384

```
366 Записывает в CachedAttractTutorial значение nullptr
367 Записывает в CachedLaunchTutorial значение nullptr
368 Записывает в CachedBrowserFilter значение TEXT("")
369 Вызывает GetDefault<UEditorTutorialSettings>()->FindTutorialInfoForContext(Context, CachedAttractTutorial, CachedLaunchTutorial, CachedBrowserFilter)
371 Записывает в bTutorialAvailable значение (CachedLaunchTutorial != nullptr)
372 Записывает в bTutorialCompleted значение (CachedLaunchTutorial != nullptr) && GetDefault<UTutorialStateSettings>()->HaveCompletedTutorial(CachedLaunchTutorial)
373 Записывает в bTutorialDismissed значение ((CachedAttractTutorial != nullptr) && GetDefault<UTutorialStateSettings>()->IsTutorialDismissed(CachedAttractTutorial)) || ((CachedLaunchTutorial != nullptr) && GetDefault<UTutorialStateSettings>()->IsTutorialDismissed(CachedLaunchTutorial))
376 Если (ShouldShowAlert())
378   Вызывает PulseAnimation.Resume()
380 Иначе
382   Вызывает PulseAnimation.Pause()
```

<a id="sym-172419"></a>

## STutorialButton::HandleTutorialExited

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.cpp, строка 386 · function

```
void STutorialButton::HandleTutorialExited()
```

Передаёт управление RefreshStatus без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 386–389

```
388 Вызывает RefreshStatus()
```

<a id="sym-172420"></a>

## STutorialButton::SLATE_BEGIN_ARGS

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.h, строка 18 · function

```
STutorialButton::SLATE_BEGIN_ARGS(STutorialButton)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-172421"></a>

## STutorialButton::SLATE_ARGUMENT

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.h, строка 20 · prototype

```
STutorialButton::SLATE_ARGUMENT(FName,Context)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-172422"></a>

## STutorialButton::OnPaint

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.h, строка 29 · prototype

```
int32 STutorialButton::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172407)

<a id="sym-172423"></a>

## STutorialButton::OnMouseButtonDown

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.h, строка 30 · prototype

```
FReply STutorialButton::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0173.md#sym-172410)

<a id="sym-172424"></a>

## STutorialButton::OpenTutorialPostConstruct

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.h, строка 34 · prototype

```
EActiveTimerReturnType STutorialButton::OpenTutorialPostConstruct(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0173.md#sym-172405)

Комментарий исходника

```
Opens the tutorial post-construct
```

<a id="sym-172425"></a>

## STutorialButton::HandleButtonClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.h, строка 37 · prototype

```
FReply STutorialButton::HandleButtonClicked()
```

[Разбор связанной реализации](symbols-0173.md#sym-172408)

Комментарий исходника

```
Handle clicking the tutorial button
```

<a id="sym-172426"></a>

## STutorialButton::HandleButtonClicked_AssetRegistryChecker

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.h, строка 40 · prototype

```
EActiveTimerReturnType STutorialButton::HandleButtonClicked_AssetRegistryChecker(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0173.md#sym-172409)

Комментарий исходника

```
After the initial click is processed, go here, wait for the asset registry to load, and complete the action once we're ready
```

<a id="sym-172427"></a>

## STutorialButton::DismissAlert

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.h, строка 43 · prototype

```
void STutorialButton::DismissAlert()
```

[Разбор связанной реализации](symbols-0173.md#sym-172411)

Комментарий исходника

```
Dismiss the pulsing alert
```

<a id="sym-172428"></a>

## STutorialButton::DismissAllAlerts

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.h, строка 46 · prototype

```
void STutorialButton::DismissAllAlerts()
```

[Разбор связанной реализации](symbols-0173.md#sym-172412)

Комментарий исходника

```
Dismiss all pulsing alerts
```

<a id="sym-172429"></a>

## STutorialButton::LaunchBrowser

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.h, строка 49 · prototype

```
void STutorialButton::LaunchBrowser()
```

[Разбор связанной реализации](symbols-0173.md#sym-172414)

Комментарий исходника

```
Launch the tutorials browser
```

<a id="sym-172430"></a>

## STutorialButton::ShouldLaunchBrowser

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.h, строка 52 · prototype

```
bool STutorialButton::ShouldLaunchBrowser() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172415)

Комментарий исходника

```
Check whether we should launch the browser in this context
```

<a id="sym-172431"></a>

## STutorialButton::ShouldShowAlert

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.h, строка 55 · prototype

```
bool STutorialButton::ShouldShowAlert() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172416)

Комментарий исходника

```
Check whether we should show the alert in this context
```

<a id="sym-172432"></a>

## STutorialButton::GetButtonToolTip

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.h, строка 58 · prototype

```
FText STutorialButton::GetButtonToolTip() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172417)

Комментарий исходника

```
Get the tooltip for the tutorials button
```

<a id="sym-172433"></a>

## STutorialButton::LaunchTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.h, строка 61 · prototype

```
void STutorialButton::LaunchTutorial()
```

[Разбор связанной реализации](symbols-0173.md#sym-172413)

Комментарий исходника

```
Launch tutorial from the context menu
```

<a id="sym-172434"></a>

## STutorialButton::RefreshStatus

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.h, строка 64 · prototype

```
void STutorialButton::RefreshStatus()
```

[Разбор связанной реализации](symbols-0173.md#sym-172418)

Комментарий исходника

```
Refresh internal status of flags, tutorials, filters etc.
```

<a id="sym-172435"></a>

## STutorialButton::HandleTutorialExited

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialButton.h, строка 67 · prototype

```
void STutorialButton::HandleTutorialExited()
```

[Разбор связанной реализации](symbols-0173.md#sym-172419)

Комментарий исходника

```
Handle tutorial exiting/finishing
```

<a id="sym-172436"></a>

## STutorialContent::Construct

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 53 · function

```
void STutorialContent::Construct(const FArguments & InArgs,UEditorTutorial * InTutorial,const FTutorialContent & InContent)
```

AST · строки 53–245

```
55 Записывает в bIsVisible значение Anchor.Type == ETutorialAnchorIdentifier::None
57 Записывает в Tutorial значение InTutorial
59 Записывает в VerticalAlignment значение InArgs._VAlign
60 Записывает в HorizontalAlignment значение InArgs._HAlign
61 Записывает в WidgetOffset значение InArgs._Offset
62 Записывает в bIsStandalone значение InArgs._IsStandalone
63 Записывает в OnClosed значение InArgs._OnClosed
64 Записывает в OnNextClicked значение InArgs._OnNextClicked
65 Записывает в OnHomeClicked значение InArgs._OnHomeClicked
66 Записывает в OnBackClicked значение InArgs._OnBackClicked
67 Записывает в IsBackEnabled значение InArgs._IsBackEnabled
68 Записывает в IsHomeEnabled значение InArgs._IsHomeEnabled
69 Записывает в IsNextEnabled значение InArgs._IsNextEnabled
70 Записывает в Anchor значение InArgs._Anchor
71 Записывает в bAllowNonWidgetContent значение InArgs._AllowNonWidgetContent
72 Записывает в OnWasWidgetDrawn значение InArgs._OnWasWidgetDrawn
73 Записывает в NextButtonText значение InArgs._NextButtonText
74 Записывает в BackButtonText значение InArgs._BackButtonText
76 Вызывает BorderIntroAnimation.AddCurve(0.0f, TutorialConstants::BorderIntroAnimationLength, ECurveEaseFunction::CubicOut)
77 Вызывает BorderPulseAnimation.AddCurve(0.0f, TutorialConstants::BorderPulseAnimationLength, ECurveEaseFunction::Linear)
78 Вызывает BorderIntroAnimation.Play(this->AsShared())
81 Вызывает BorderPulseAnimation.Play(this->AsShared(), true)
82 Вызывает BorderPulseAnimation.Pause()
84 Вызывает ContentIntroAnimation.AddCurve(0.0f, TutorialConstants::ContentIntroAnimationLength, ECurveEaseFunction::Linear)
85 Вызывает ContentIntroAnimation.Play(this->AsShared())
87 Если (InContent.Text.IsEmpty() == true)
89   Операция — ChildSlot [ SAssignNew(ContentWidget, SBorder) .Visibility(EVisibility::SelfHitTestInvisible) ]
94   Завершает вызов без значения
97 Операция — ChildSlot [ SNew(SFxWidget) .Visibility(EVisibility::SelfHitTestInvisible) .RenderScale(this, &STutorialContent::GetAnimatedZoom) .RenderScaleOrigin(FVector2D(0.5f, 0.5f)) [ SNew(SOverlay) .Visibility(this, &STutorialContent::GetVisibility) +SOverlay::Slot() [ SAssignNew(ContentWidget, SBorder) // Add more padding if the content is to be displayed centrally (i.e. not on a widget) .Padding(bIsStandalone ? TutorialConstants::BorderSizeStandalone : TutorialConstants::BorderSize) .Visibility(EVisibility::SelfHitTestInvisible) .BorderImage(FEditorTutorialStyle::Get().GetBrush("Tutorials.Border")) .BorderBackgroundColor(this, &STutorialContent::GetBackgroundColor) .ForegroundColor(FAppStyle::Get().GetSlateColor("InvertedForeground")) [ SNew(SFxWidget) .RenderScale(this, &STutorialContent::GetInverseAnimatedZoom) .RenderScaleOrigin(FVector2D(0.5f, 0.5f)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .MaxWidth(600.0f) .VAlign(VAlign_Center) [ GenerateContentWidget(InContent, DocumentationPage, TAttribute<FText>(), false, InArgs._WrapTextAt) ] ] ] ] ] +SOverlay::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Right) .Padding(16.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Top) .Padding(2.0f) [ SNew(SComboButton) .ToolTipText(LOCTEXT("MoreOptionsTooltip", "More Options")) .Visibility(this, &STutorialContent::GetMenuButtonVisibility) .ButtonStyle(&FEditorTutorialStyle::Get().GetWidgetStyle<FButtonStyle>("Tutorials.Content.Button")) .ContentPadding(0.0f) .OnGetMenuContent(FOnGetContent::CreateSP(this, &STutorialContent::HandleGetMenuContent)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Top) .Padding(0.0f) [ SNew(SButton) .ToolTipText(LOCTEXT("QuitStandaloneTooltip", "Close this Message")) .OnClicked(this, &STutorialContent::OnCloseButtonClicked) .Visibility(this, &STutorialContent::GetCloseButtonVisibility) .ButtonStyle(&FEditorTutorialStyle::Get().GetWidgetStyle<FButtonStyle>("Tutorials.Content.Button")) .ContentPadding(0.0f) [ SNew(SImage) .Image(FAppStyle::GetBrush("Symbols.X")) .ColorAndOpacity(FLinearColor(0.0f, 0.0f, 0.0f, 1.0f)) ] ] ] + SOverlay::Slot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Left) .Padding(12.0f) [ SAssignNew(BackButton, SButton) .ToolTipText(this, &STutorialContent::GetBackButtonTooltip) .OnClicked(this, &STutorialContent::HandleBackButtonClicked) .Visibility(this, &STutorialContent::GetBackButtonVisibility) .ButtonStyle(&FEditorTutorialStyle::Get().GetWidgetStyle<FButtonStyle>("Tutorials.Content.NavigationButtonWrapper")) .ContentPadding(0.0f) [ SNew(SBox) .Padding(8.0f) [ SNew(SBorder) .BorderImage(this, &STutorialContent::GetBackButtonBorder) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(this, &STutorialContent::GetBackButtonBrush) .ColorAndOpacity(FLinearColor::White) ] ] ] ] ] + SOverlay::Slot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) .Padding(12.0f) [ SAssignNew(NextButton, SButton) .ToolTipText(this, &STutorialContent::GetNextButtonTooltip) .OnClicked(this, &STutorialContent::HandleNextClicked) .Visibility(this, &STutorialContent::GetMenuButtonVisibility) .ButtonStyle(&FEditorTutorialStyle::Get().GetWidgetStyle<FButtonStyle>("Tutorials.Content.NavigationButtonWrapper")) .ContentPadding(0.0f) [ SNew(SBox) .Padding(8.0f) [ SNew(SBorder) .BorderImage(this, &STutorialContent::GetNextButtonBorder) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(this, &STutorialContent::GetNextButtonLabel) .TextStyle(FEditorTutorialStyle::Get(), "Tutorials.Content.NavigationText") .ColorAndOpacity(FLinearColor::White) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(this, &STutorialContent::GetNextButtonBrush) .ColorAndOpacity(FLinearColor::White) ] ] ] ] ] ] ]
```

<a id="sym-172437"></a>

## STutorialContent::GetAnimationValues

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 265 · function

```
void STutorialContent::GetAnimationValues(float & OutAlphaFactor,float & OutPulseFactor,FLinearColor & OutShadowTint,FLinearColor & OutBorderTint) const
```

AST · строки 265–282

```
267 Если (BorderIntroAnimation.IsPlaying())
269   Записывает в OutAlphaFactor значение BorderIntroAnimation.GetLerp()
270   Записывает в OutPulseFactor значение ( 1.0f - OutAlphaFactor ) * 50.0f
271   Записывает в OutShadowTint значение FLinearColor(1.0f, 1.0f, 0.0f, OutAlphaFactor)
272   Записывает в OutBorderTint значение FLinearColor(1.0f, 1.0f, 0.0f, OutAlphaFactor * OutAlphaFactor)
274 Иначе
276   Объявляет — float PulseAnimationProgress = BorderPulseAnimation.GetLerp();
277   Записывает в OutAlphaFactor значение 1.0f - ( 0.5f + ( FMath::Cos(2.0f * PI * PulseAnimationProgress) * 0.5f ) )
278   Записывает в OutPulseFactor значение 0.5f + ( FMath::Cos(2.0f * PI * PulseAnimationProgress) * 0.5f )
279   Записывает в OutShadowTint значение FLinearColor(1.0f, 1.0f, 0.0f, 1.0f)
280   Записывает в OutBorderTint значение FLinearColor(1.0f, 1.0f, 0.0f, TutorialConstants::MinBorderOpacity + ( ( 1.0f - TutorialConstants::MinBorderOpacity ) * OutAlphaFactor ))
```

<a id="sym-172438"></a>

## STutorialContent::OnPaint

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 284 · function

```
int32 STutorialContent::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 284–324

```
286 Записывает в CachedContentGeometry значение AllottedGeometry
287 Вызывает CachedContentGeometry.AppendTransform(FSlateLayoutTransform(OutDrawElements.GetPaintWindow()->GetPositionInScreen()))
289 Если (bIsVisible && Anchor.Type != ETutorialAnchorIdentifier::None && Anchor.bDrawHighlight)
291   Объявляет — float AlphaFactor;
292   Объявляет — float PulseFactor;
293   Объявляет — FLinearColor ShadowTint;
294   Объявляет — FLinearColor BorderTint;
295   Вызывает GetAnimationValues(AlphaFactor, PulseFactor, ShadowTint, BorderTint)
297   Объявляет — const FSlateBrush* ShadowBrush = FEditorTutorialStyle::Get().GetBrush(TEXT("Tutorials.Shadow"));
298   Объявляет — const FSlateBrush* BorderBrush = FEditorTutorialStyle::Get().GetBrush(TEXT("Tutorials.Highlight.Border"));
300   Объявляет — const FGeometry& WidgetGeometry = CachedGeometry;
301   Объявляет — const FVector2D WindowSize = OutDrawElements.GetPaintWindow()->GetSizeInScreen();
304   Объявляет — FSlateRect WindowClippingRect(0.0f, 0.0f, WindowSize.X, WindowSize.Y);
306   Объявляет — FPaintGeometry ShadowGeometry((FVector2D(WidgetGeometry.AbsolutePosition) - FVector2D(ShadowBrush->Margin.Left, ShadowBrush->Margin.Top) * ShadowBrush->ImageSize * WidgetGeometry.Scale * TutorialConstants::ShadowScale), ((WidgetGeometry.GetLocalSize() * WidgetGeometry.Scale) + (FVector2D(ShadowBrush->Margin.Right * 2.0f, ShadowBrush->Margin.Bottom * 2.0f) * ShadowBrush->ImageSize * WidgetGeometry.Scale * TutorialConstants::ShadowScale)), WidgetGeometry.Scale * TutorialConstants::ShadowScale);
310   Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId++, ShadowGeometry, ShadowBrush, ESlateDrawEffect::None, ShadowTint)
312   Объявляет — FVector2D PulseOffset = FVector2D(PulseFactor * TutorialConstants::MaxBorderOffset, PulseFactor * TutorialConstants::MaxBorderOffset);
314   Объявляет — FVector2D BorderPosition = (FVector2D(WidgetGeometry.AbsolutePosition) - ((FVector2D(BorderBrush->Margin.Left, BorderBrush->Margin.Top) * BorderBrush->ImageSize * WidgetGeometry.Scale) + PulseOffset));
315   Объявляет — FVector2D BorderSize = ((WidgetGeometry.Size * WidgetGeometry.Scale) + (PulseOffset * 2.0f) + (FVector2D(BorderBrush->Margin.Right * 2.0f, BorderBrush->Margin.Bottom * 2.0f) * BorderBrush->ImageSize * WidgetGeometry.Scale));
317   Объявляет — FPaintGeometry BorderGeometry(BorderPosition, BorderSize, WidgetGeometry.Scale);
320   Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId++, BorderGeometry, BorderBrush, ESlateDrawEffect::None, BorderTint)
323 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-172439"></a>

## STutorialContent::OnMouseButtonUp

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 326 · function

```
FReply STutorialContent::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 326–337

```
328 Если (!bIsStandalone && MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
330   Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
332   Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, HandleGetMenuContent(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
333   Возвращает FReply::Handled()
336 Возвращает FReply::Unhandled()
```

<a id="sym-172440"></a>

## GetStageTitle

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 340 · function

```
TSharedRef<SWidget> GetStageTitle(const FExcerpt & InExcerpt,int32 InCurrentExcerptIndex)
```

AST · строки 340–363

```
343 Объявляет — FString VariableName(TEXT("StageTitle"));
344 Объявляет — const FString* VariableValue = InExcerpt.Variables.Find(VariableName);
345 Если (VariableValue != NULL)
347   Возвращает SNew(STextBlock) .Text(FText::FromString(*VariableValue)) .TextStyle(FEditorTutorialStyle::Get(), "Tutorials.CurrentExcerpt")
353 Записывает в VariableName значение FString::Printf(TEXT("StageTitle%d"), InCurrentExcerptIndex + 1)
354 Записывает в VariableValue значение InExcerpt.Variables.Find(VariableName)
355 Если (VariableValue != NULL)
357   Возвращает SNew(STextBlock) .Text(FText::FromString(*VariableValue)) .TextStyle(FEditorTutorialStyle::Get(), "Tutorials.CurrentExcerpt")
362 Возвращает SNullWidget::NullWidget
```

<a id="sym-172441"></a>

## STutorialContent::GenerateContentWidget

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 365 · function

```
TSharedRef<SWidget> STutorialContent::GenerateContentWidget(const FTutorialContent & InContent,TSharedPtr<IDocumentationPage> & OutDocumentationPage,const TAttribute<FText> & InHighlightText,bool bAutoWrapText,float WrapTextAt)
```

AST · строки 365–449

```
368 Объявляет — static FDocumentationStyle DocumentationStyle;
369 Вызывает DocumentationStyle .ContentStyle(TEXT("Tutorials.Content.Text")) .BoldContentStyle(TEXT("Tutorials.Content.TextBold")) .NumberedContentStyle(TEXT("Tutorials.Content.Text")) .Header1Style(TEXT("Tutorials.Content.HeaderText1")) .Header2Style(TEXT("Tutorials.Content.HeaderText2")) .HyperlinkStyle(TEXT("Tutorials.Content.Hyperlink")) .HyperlinkTextStyle(TEXT("Tutorials.Content.HyperlinkText")) .SeparatorStyle(TEXT("Tutorials.Separator"))
379 Записывает в OutDocumentationPage значение nullptr
381 Выбор ветви — switch(InContent.Type)
383   Ветка ETutorialContent::Text
385     Объявляет — TSharedRef<STextBlock> TextBlock = SNew(STextBlock) .Visibility(EVisibility::SelfHitTestInvisible) .AutoWrapText(bAutoWrapText) .Text(InContent.Text) .TextStyle(FEditorTutorialStyle::Get(), "Tutorials.Content") .HighlightText(InHighlightText) .HighlightColor(FEditorTutorialStyle::Get().GetColor("Tutorials.Browser.HighlightTextColor"));
393     Если (!bAutoWrapText)
395       Вызывает TextBlock->SetWrapTextAt(WrapTextAt)
398     Возвращает TextBlock
401   Ветка ETutorialContent::UDNExcerpt
402     Если (IDocumentation::Get()->PageExists(InContent.Content))
404       Записывает в OutDocumentationPage значение IDocumentation::Get()->GetPage(InContent.Content, TSharedPtr<FParserConfiguration>(), DocumentationStyle)
405       Объявляет — FExcerpt Excerpt;
406       Если (OutDocumentationPage->GetExcerpt(InContent.ExcerptName, Excerpt) && OutDocumentationPage->GetExcerptContent(Excerpt))
408         Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .HAlign(HAlign_Left) .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 5.0f) [ GetStageTitle(Excerpt, 0) ] +SVerticalBox::Slot() .HAlign(HAlign_Fill) .AutoHeight() [ Excerpt.Content.ToSharedRef() ]
424     Выходит из ближайшего цикла или switch — break;
426   Ветка ETutorialContent::RichText
428     Объявляет — TArray< TSharedRef< class ITextDecorator > > Decorators;
429     Объявляет — const bool bForEditing = false;
430     Вызывает FTutorialText::GetRichTextDecorators(bForEditing, Decorators)
432     Объявляет — TSharedRef<SRichTextBlock> TextBlock = SNew(SRichTextBlock) .Visibility(EVisibility::SelfHitTestInvisible) .TextStyle(FEditorTutorialStyle::Get(), "Tutorials.Content.Text") .DecoratorStyleSet(&FAppStyle::Get()) .Decorators(Decorators) .Text(InContent.Text) .AutoWrapText(bAutoWrapText) .WrapTextAt(WrapTextAt) .Margin(4) .LineHeightPercentage(1.1f) .HighlightText(InHighlightText);
444     Возвращает TextBlock
448 Возвращает SNullWidget::NullWidget
```

<a id="sym-172442"></a>

## STutorialContent::GetPosition

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 452 · function

```
FVector2D STutorialContent::GetPosition() const
```

AST · строки 452–516

```
454 Объявляет — bool bNonVisibleWidgetBound = bAllowNonWidgetContent && !bIsVisible && Anchor.Type == ETutorialAnchorIdentifier::NamedWidget;
455 Если (bNonVisibleWidgetBound)
457   Если (OnWasWidgetDrawn.IsBound())
459     Обновляет bNonVisibleWidgetBound операцией &= с !OnWasWidgetDrawn.Execute(Anchor.WrapperIdentifier)
463 Если (bNonVisibleWidgetBound)
466   Возвращает FVector2D((CachedWindowSize.X * 0.5f) - (ContentWidget->GetDesiredSize().X * 0.5f), (CachedWindowSize.Y * 0.5f) - (ContentWidget->GetDesiredSize().Y * 0.5f))
469 Иначе
471   Объявляет — float XOffset = 0.0f;
472   Выбор ветви — switch(HorizontalAlignment.Get())
474     Ветка HAlign_Left
475       Записывает в XOffset значение -(ContentWidget->GetDesiredSize().X - ContentOffset)
476       Выходит из ближайшего цикла или switch — break;
477     Ветка default
478     Ветка HAlign_Fill
479     Ветка HAlign_Center
480       Записывает в XOffset значение (CachedGeometry.GetLocalSize().X * 0.5f) - (ContentWidget->GetDesiredSize().X * 0.5f)
481       Выходит из ближайшего цикла или switch — break;
482     Ветка HAlign_Right
483       Записывает в XOffset значение CachedGeometry.GetLocalSize().X - ContentOffset
484       Выходит из ближайшего цикла или switch — break;
487   Обновляет XOffset операцией += с WidgetOffset.Get().X
489   Объявляет — float YOffset = 0.0f;
490   Выбор ветви — switch(VerticalAlignment.Get())
492     Ветка VAlign_Top
493       Записывает в YOffset значение -(ContentWidget->GetDesiredSize().Y - ContentOffset)
494       Выходит из ближайшего цикла или switch — break;
495     Ветка default
496     Ветка VAlign_Fill
497     Ветка VAlign_Center
498       Записывает в YOffset значение (CachedGeometry.GetLocalSize().Y * 0.5f) - (ContentWidget->GetDesiredSize().Y * 0.5f)
499       Выходит из ближайшего цикла или switch — break;
500     Ветка VAlign_Bottom
501       Записывает в YOffset значение (CachedGeometry.GetLocalSize().Y - ContentOffset)
502       Выходит из ближайшего цикла или switch — break;
505   Обновляет YOffset операцией += с WidgetOffset.Get().Y
508   Объявляет — float WidgetX = CachedGeometry.GetAbsolutePosition().X;
509   Объявляет — float WidgetY = CachedGeometry.GetAbsolutePosition().Y;
510   Объявляет — float DPIScale = FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(WidgetX, WidgetY);
511   Объявляет — FVector2D BaseOffset = FVector2D(WidgetX / DPIScale + XOffset, WidgetY / DPIScale + YOffset);
512   Записывает в BaseOffset.X значение FMath::Clamp(BaseOffset.X, 0.0f, CachedWindowSize.X - ContentWidget->GetDesiredSize().X)
513   Записывает в BaseOffset.Y значение FMath::Clamp(BaseOffset.Y, 0.0f, CachedWindowSize.Y - ContentWidget->GetDesiredSize().Y)
514   Возвращает BaseOffset
```

<a id="sym-172443"></a>

## STutorialContent::GetSize

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 518 · function

```
FVector2D STutorialContent::GetSize() const
```

Возвращает результат ContentWidget->GetDesiredSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–521

```
520 Возвращает ContentWidget->GetDesiredSize()
```

<a id="sym-172444"></a>

## STutorialContent::OnCloseButtonClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 523 · function

```
FReply STutorialContent::OnCloseButtonClicked()
```

AST · строки 523–528

```
525 Вызывает OnClosed.ExecuteIfBound()
527 Возвращает FReply::Handled()
```

<a id="sym-172445"></a>

## STutorialContent::GetCloseButtonVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 530 · function

```
EVisibility STutorialContent::GetCloseButtonVisibility() const
```

Выбирает возвращаемое выражение по условию bIsStandalone. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 530–533

```
532 Возвращает bIsStandalone ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-172446"></a>

## STutorialContent::GetMenuButtonVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 535 · function

```
EVisibility STutorialContent::GetMenuButtonVisibility() const
```

AST · строки 535–538

```
537 Возвращает !bIsStandalone ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-172447"></a>

## STutorialContent::HandlePaintNamedWidget

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 540 · function

```
void STutorialContent::HandlePaintNamedWidget(TSharedRef<SWidget> InWidget,const FGeometry & InGeometry)
```

AST · строки 540–561

```
542 Выбор ветви — switch(Anchor.Type)
544   Ветка ETutorialAnchorIdentifier::NamedWidget
546     Объявляет — TSharedPtr<FTagMetaData> WidgetMetaData = InWidget->GetMetaData<FTagMetaData>();
547     Если ( Anchor.WrapperIdentifier == InWidget->GetTag() || (WidgetMetaData.IsValid() && WidgetMetaData->Tag == Anchor.WrapperIdentifier))
550       Записывает в bIsVisible значение true
551       Записывает в CachedGeometry значение InGeometry
553       Если (!BorderPulseAnimation.IsPlaying() && Anchor.bDrawHighlight)
555         Вызывает BorderPulseAnimation.Resume()
559     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-172448"></a>

## STutorialContent::HandleResetNamedWidget

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 563 · function

```
void STutorialContent::HandleResetNamedWidget()
```

AST · строки 563–567

```
565 Вызывает BorderPulseAnimation.Pause()
566 Записывает в bIsVisible значение false
```

<a id="sym-172449"></a>

## STutorialContent::HandleCacheWindowSize

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 569 · function

```
void STutorialContent::HandleCacheWindowSize(const FVector2D & InWindowSize)
```

Выполняет присваивание CachedWindowSize из InWindowSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 569–572

```
571 Записывает в CachedWindowSize значение InWindowSize
```

<a id="sym-172450"></a>

## STutorialContent::GetVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 574 · function

```
EVisibility STutorialContent::GetVisibility() const
```

AST · строки 574–590

```
576 Объявляет — const bool bVisibleWidgetBound = bIsVisible && Anchor.Type == ETutorialAnchorIdentifier::NamedWidget;
577 Объявляет — const bool bNonWidgetBound = Anchor.Type == ETutorialAnchorIdentifier::None;
580 Объявляет — bool bNonVisibleWidgetBound = bAllowNonWidgetContent && !bIsVisible && Anchor.Type == ETutorialAnchorIdentifier::NamedWidget;
581 Если (bNonVisibleWidgetBound)
583   Если (OnWasWidgetDrawn.IsBound())
585     Обновляет bNonVisibleWidgetBound операцией &= с !OnWasWidgetDrawn.Execute(Anchor.WrapperIdentifier)
589 Возвращает (bVisibleWidgetBound || bNonWidgetBound || bNonVisibleWidgetBound) ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-172451"></a>

## STutorialContent::GetBackgroundColor

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 592 · function

```
FSlateColor STutorialContent::GetBackgroundColor() const
```

AST · строки 592–597

```
595 Объявляет — const FVector2D CursorPos = FSlateApplication::Get().GetCursorPos();
596 Возвращает CachedContentGeometry.IsUnderLocation(CursorPos) ? FEditorTutorialStyle::Get().GetColor("Tutorials.Content.Color.Hovered") : FEditorTutorialStyle::Get().GetColor("Tutorials.Content.Color")
```

<a id="sym-172452"></a>

## STutorialContent::GetAnimatedZoom

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 599 · function

```
float STutorialContent::GetAnimatedZoom() const
```

AST · строки 599–610

```
601 Если (ContentIntroAnimation.IsPlaying() && FSlateApplication::Get().IsRunningAtTargetFrameRate())
603   Объявляет — FIntroTutorials& IntroTutorials = FModuleManager::GetModuleChecked<FIntroTutorials>(TEXT("IntroTutorials"));
604   Возвращает 0.75f + (0.25f * IntroTutorials.GetIntroCurveValue(ContentIntroAnimation.GetLerp()))
606 Иначе
608   Возвращает 1.0f
```

<a id="sym-172453"></a>

## STutorialContent::GetInverseAnimatedZoom

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 612 · function

```
float STutorialContent::GetInverseAnimatedZoom() const
```

AST · строки 612–615

```
614 Возвращает 1.0f / GetAnimatedZoom()
```

<a id="sym-172454"></a>

## STutorialContent::HandleGetMenuContent

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 617 · function

```
TSharedRef<SWidget> STutorialContent::HandleGetMenuContent()
```

AST · строки 617–686

```
619 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
620 Объявляет — FMenuBuilder MenuBuilder(bInShouldCloseWindowAfterMenuSelection, TSharedPtr<const FUICommandList>());
622 Вызывает MenuBuilder.BeginSection(TEXT("Tutorial Options"))
624 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ExitLabel", "Exit"), LOCTEXT("ExitTooltip", "Quit this tutorial. You can find it again in the tutorials browser, reached from the Help menu."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STutorialContent::HandleExitSelected), FCanExecuteAction() ) )
634 Если (IsNextEnabled.Get())
636   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NextLabel", "Next"), GetNextButtonTooltip(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STutorialContent::HandleNextSelected), FCanExecuteAction() ) )
647 Если (IsBackEnabled.Get())
649   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("BackLabel", "Back"), LOCTEXT("BackTooltip", "Go back to the previous stage of this tutorial."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STutorialContent::HandleBackSelected), FCanExecuteAction() ) )
659   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RestartLabel", "Restart"), LOCTEXT("RestartTooltip", "Start this tutorial again from the beginning."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STutorialContent::HandleRestartSelected), FCanExecuteAction() ) )
670 Если (IsHomeEnabled.Get())
672   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenBrowserLabel", "More Tutorials..."), LOCTEXT("OpenBrowserTooltip", "Open the tutorial browser to find more tutorials."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STutorialContent::HandleBrowseSelected), FCanExecuteAction() ) )
683 Вызывает MenuBuilder.EndSection()
685 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-172455"></a>

## STutorialContent::HandleExitSelected

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 688 · function

```
void STutorialContent::HandleExitSelected()
```

Передаёт управление OnClosed.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 688–691

```
690 Вызывает OnClosed.ExecuteIfBound()
```

<a id="sym-172456"></a>

## STutorialContent::HandleNextSelected

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 693 · function

```
void STutorialContent::HandleNextSelected()
```

Передаёт управление OnNextClicked.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 693–696

```
695 Вызывает OnNextClicked.ExecuteIfBound()
```

<a id="sym-172457"></a>

## STutorialContent::HandleBackSelected

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 698 · function

```
void STutorialContent::HandleBackSelected()
```

Передаёт управление OnBackClicked.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 698–701

```
700 Вызывает OnBackClicked.ExecuteIfBound()
```

<a id="sym-172458"></a>

## STutorialContent::HandleRestartSelected

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 703 · function

```
void STutorialContent::HandleRestartSelected()
```

AST · строки 703–718

```
705 Если (Tutorial.IsValid())
707   Объявляет — FIntroTutorials& IntroTutorials = FModuleManager::GetModuleChecked<FIntroTutorials>(TEXT("IntroTutorials"));
708   Вызывает IntroTutorials.LaunchTutorial(Tutorial.Get(), IIntroTutorials::ETutorialStartType::TST_RESTART, FSlateApplication::Get().FindWidgetWindow(AsShared()))
710   Если ( FEngineAnalytics::IsAvailable() && Tutorial.IsValid() )
712     Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
713     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("TutorialAsset"), FIntroTutorials::AnalyticsEventNameFromTutorial(Tutorial.Get())))
715     Вызывает FEngineAnalytics::GetProvider().RecordEvent( TEXT("Rocket.Tutorials.Restarted"), EventAttributes )
```

<a id="sym-172459"></a>

## STutorialContent::HandleBrowseSelected

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 720 · function

```
void STutorialContent::HandleBrowseSelected()
```

AST · строки 720–731

```
722 Если ( FEngineAnalytics::IsAvailable() && Tutorial.IsValid())
724   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
725   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("FromTutorial"), FIntroTutorials::AnalyticsEventNameFromTutorial(Tutorial.Get())))
727   Вызывает FEngineAnalytics::GetProvider().RecordEvent( TEXT("Rocket.Tutorials.OpenedBrowser"), EventAttributes )
730 Вызывает OnHomeClicked.ExecuteIfBound()
```

<a id="sym-172460"></a>

## STutorialContent::HandleNextClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 733 · function

```
FReply STutorialContent::HandleNextClicked()
```

AST · строки 733–745

```
735 Если (IsNextEnabled.Get())
737   Вызывает OnNextClicked.ExecuteIfBound()
739 Иначе
741   Вызывает OnHomeClicked.ExecuteIfBound()
744 Возвращает FReply::Handled()
```

<a id="sym-172461"></a>

## STutorialContent::HandleBackButtonClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 747 · function

```
FReply STutorialContent::HandleBackButtonClicked()
```

AST · строки 747–755

```
749 Если (IsBackEnabled.Get())
751   Вызывает OnBackClicked.ExecuteIfBound()
754 Возвращает FReply::Handled()
```

<a id="sym-172462"></a>

## STutorialContent::GetNextButtonBrush

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 757 · function

```
const FSlateBrush * STutorialContent::GetNextButtonBrush() const
```

AST · строки 757–767

```
759 Если (IsNextEnabled.Get())
761   Возвращает FEditorTutorialStyle::Get().GetBrush("Tutorials.Navigation.NextButton")
763 Иначе
765   Возвращает FEditorTutorialStyle::Get().GetBrush("Tutorials.Navigation.HomeButton")
```

<a id="sym-172463"></a>

## STutorialContent::GetNextButtonTooltip

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 769 · function

```
FText STutorialContent::GetNextButtonTooltip() const
```

AST · строки 769–779

```
771 Если (IsNextEnabled.Get())
773   Возвращает LOCTEXT("NextButtonTooltip", "Go to the next stage of this tutorial.")
775 Иначе
777   Возвращает LOCTEXT("HomeButtonTooltip", "This tutorial is complete. Open the tutorial browser to find more tutorials.")
```

<a id="sym-172464"></a>

## STutorialContent::GetNextButtonLabel

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 781 · function

```
FText STutorialContent::GetNextButtonLabel() const
```

AST · строки 781–798

```
783 Если (!NextButtonText.Get().IsEmpty())
785   Возвращает NextButtonText.Get()
787 Иначе
789   Если (IsNextEnabled.Get())
791     Возвращает LOCTEXT("DefaultNextButtonLabel", "Next")
793   Иначе
795     Возвращает LOCTEXT("DefaultHomeButtonLabel", "Home")
```

<a id="sym-172465"></a>

## STutorialContent::GetNextButtonBorder

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 800 · function

```
const FSlateBrush * STutorialContent::GetNextButtonBorder() const
```

AST · строки 800–803

```
802 Возвращает NextButton->IsHovered() ? &FEditorTutorialStyle::Get().GetWidgetStyle<FButtonStyle>("Tutorials.Content.NavigationButton").Hovered : &FEditorTutorialStyle::Get().GetWidgetStyle<FButtonStyle>("Tutorials.Content.NavigationButton").Normal
```

<a id="sym-172466"></a>

## STutorialContent::GetBackButtonBrush

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 805 · function

```
const FSlateBrush * STutorialContent::GetBackButtonBrush() const
```

AST · строки 805–812

```
807 Если (IsBackEnabled.Get())
809   Возвращает FEditorTutorialStyle::Get().GetBrush("Tutorials.Navigation.BackButton")
811 Возвращает FAppStyle::GetDefaultBrush()
```

<a id="sym-172467"></a>

## STutorialContent::GetBackButtonVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 814 · function

```
EVisibility STutorialContent::GetBackButtonVisibility() const
```

AST · строки 814–817

```
816 Возвращает IsBackEnabled.Get() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-172468"></a>

## STutorialContent::GetBackButtonTooltip

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 819 · function

```
FText STutorialContent::GetBackButtonTooltip() const
```

AST · строки 819–826

```
821 Если (IsBackEnabled.Get())
823   Возвращает LOCTEXT("BackButtonTooltip", "Go to the previous stage of this tutorial.")
825 Возвращает FText::GetEmpty()
```

<a id="sym-172469"></a>

## STutorialContent::GetBackButtonLabel

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 828 · function

```
FText STutorialContent::GetBackButtonLabel() const
```

AST · строки 828–843

```
830 Если (!BackButtonText.Get().IsEmpty())
832   Возвращает BackButtonText.Get()
834 Иначе
836   Если (IsBackEnabled.Get())
838     Возвращает LOCTEXT("DefaultBackButtonLabel", "Back")
842 Возвращает FText::GetEmpty()
```

<a id="sym-172470"></a>

## STutorialContent::GetBackButtonBorder

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 845 · function

```
const FSlateBrush * STutorialContent::GetBackButtonBorder() const
```

AST · строки 845–848

```
847 Возвращает BackButton->IsHovered() ? &FEditorTutorialStyle::Get().GetWidgetStyle<FButtonStyle>("Tutorials.Content.NavigationBackButton").Hovered : &FEditorTutorialStyle::Get().GetWidgetStyle<FButtonStyle>("Tutorials.Content.NavigationBackButton").Normal
```

<a id="sym-172471"></a>

## STutorialContent::OnMouseButtonDown

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 850 · function

```
FReply STutorialContent::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 850–871

```
853 Если ( MouseEvent.GetEffectingButton() == EKeys::ThumbMouseButton)
855   Если (IsBackEnabled.Get())
857     Вызывает OnBackClicked.ExecuteIfBound()
858     Возвращает FReply::Handled()
861 Иначе
861   Если ( MouseEvent.GetEffectingButton() == EKeys::ThumbMouseButton2)
863     Если (IsNextEnabled.Get())
865       Вызывает OnNextClicked.ExecuteIfBound()
866       Возвращает FReply::Handled()
870 Возвращает FReply::Unhandled()
```

<a id="sym-172472"></a>

## STutorialContent::OnMouseButtonDoubleClick

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.cpp, строка 873 · function

```
FReply STutorialContent::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 873–894

```
876 Если ( InMouseEvent.GetEffectingButton() == EKeys::ThumbMouseButton)
878   Если (IsBackEnabled.Get())
880     Вызывает OnBackClicked.ExecuteIfBound()
881     Возвращает FReply::Handled()
884 Иначе
884   Если ( InMouseEvent.GetEffectingButton() == EKeys::ThumbMouseButton2)
886     Если (IsNextEnabled.Get())
888       Вызывает OnNextClicked.ExecuteIfBound()
889       Возвращает FReply::Handled()
893 Возвращает FReply::Unhandled()
```

<a id="sym-172473"></a>

## STutorialContent::SLATE_BEGIN_ARGS

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 28 · function

```
STutorialContent::SLATE_BEGIN_ARGS(STutorialContent)
```

AST · строки 28–32

```
30 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
31 Записывает в _IsStandalone значение false
```

<a id="sym-172474"></a>

## STutorialContent::SLATE_ATTRIBUTE

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 35 · prototype

```
STutorialContent::SLATE_ATTRIBUTE(EVerticalAlignment,VAlign)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Alignment of content relative to widget, note "Fill" is not supported
```

<a id="sym-172475"></a>

## STutorialContent::OnPaint

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 90 · prototype

```
int32 STutorialContent::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172438)

Комментарий исходника

```
SWidget implementation
```

<a id="sym-172476"></a>

## STutorialContent::OnMouseButtonUp

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 91 · prototype

```
FReply STutorialContent::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0173.md#sym-172439)

<a id="sym-172477"></a>

## STutorialContent::OnMouseButtonDown

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 92 · prototype

```
FReply STutorialContent::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0173.md#sym-172471)

<a id="sym-172478"></a>

## STutorialContent::OnMouseButtonDoubleClick

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 93 · prototype

```
FReply STutorialContent::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0173.md#sym-172472)

<a id="sym-172479"></a>

## STutorialContent::GenerateContentWidget

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 96 · prototype

```
TSharedRef<SWidget> STutorialContent::GenerateContentWidget(const FTutorialContent & InContent,TSharedPtr<IDocumentationPage> & OutDocumentationPage,const TAttribute<FText> & InHighlightText=TAttribute<FText> (),bool bAutoWrapText=true,float WrapTextAt=0.0f)
```

[Разбор связанной реализации](symbols-0173.md#sym-172441)

Комментарий исходника

```
Helper function to generate widgets from an FTutorialContent struct
```

<a id="sym-172480"></a>

## STutorialContent::GetPosition

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 99 · prototype

```
FVector2D STutorialContent::GetPosition() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172442)

Комментарий исходника

```
Handle repositioning the widget
```

<a id="sym-172481"></a>

## STutorialContent::GetSize

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 102 · prototype

```
FVector2D STutorialContent::GetSize() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172443)

Комментарий исходника

```
Handle resizing the widget
```

<a id="sym-172482"></a>

## STutorialContent::HandlePaintNamedWidget

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 105 · prototype

```
void STutorialContent::HandlePaintNamedWidget(TSharedRef<SWidget> InWidget,const FGeometry & InGeometry)
```

[Разбор связанной реализации](symbols-0173.md#sym-172447)

Комментарий исходника

```
Delegate handler called back from the overlay paint routines to flag whether we should paint as well (i.e. if this widget content is highlighted for the current stage)
```

<a id="sym-172483"></a>

## STutorialContent::HandleResetNamedWidget

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 108 · prototype

```
void STutorialContent::HandleResetNamedWidget()
```

[Разбор связанной реализации](symbols-0173.md#sym-172448)

Комментарий исходника

```
Called back from the overlay paint routines to reset the flag we check for painting with
```

<a id="sym-172484"></a>

## STutorialContent::HandleCacheWindowSize

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 111 · prototype

```
void STutorialContent::HandleCacheWindowSize(const FVector2D & InWindowSize)
```

[Разбор связанной реализации](symbols-0173.md#sym-172449)

Комментарий исходника

```
Handle caching window size - called back from overlay paint routine
```

<a id="sym-172485"></a>

## STutorialContent::GetVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 116 · prototype

```
EVisibility STutorialContent::GetVisibility() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172450)

Комментарий исходника

```
Get the visibility of this content
```

<a id="sym-172486"></a>

## STutorialContent::OnCloseButtonClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 119 · prototype

```
FReply STutorialContent::OnCloseButtonClicked()
```

[Разбор связанной реализации](symbols-0173.md#sym-172444)

Комментарий исходника

```
Handle close button clicked - forward to delegate
```

<a id="sym-172487"></a>

## STutorialContent::GetCloseButtonVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 122 · prototype

```
EVisibility STutorialContent::GetCloseButtonVisibility() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172445)

Комментарий исходника

```
Get close button visibility - varies depending on whether we are standalone or not
```

<a id="sym-172488"></a>

## STutorialContent::GetMenuButtonVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 125 · prototype

```
EVisibility STutorialContent::GetMenuButtonVisibility() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172446)

Комментарий исходника

```
Get menu button visibility - varies depending on whether we are standalone or not
```

<a id="sym-172489"></a>

## STutorialContent::GetBackgroundColor

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 128 · prototype

```
FSlateColor STutorialContent::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172451)

Комментарий исходника

```
Alter the background color depending on hover state
```

<a id="sym-172490"></a>

## STutorialContent::GetAnimatedZoom

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 131 · prototype

```
float STutorialContent::GetAnimatedZoom() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172452)

Комментарий исходника

```
Get zoom level padding for content (animated for intro)
```

<a id="sym-172491"></a>

## STutorialContent::GetInverseAnimatedZoom

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 134 · prototype

```
float STutorialContent::GetInverseAnimatedZoom() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172453)

Комментарий исходника

```
Get inverse zoom level padding for content - needed because rich text content doesnt scale well
```

<a id="sym-172492"></a>

## STutorialContent::HandleGetMenuContent

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 137 · prototype

```
TSharedRef<SWidget> STutorialContent::HandleGetMenuContent()
```

[Разбор связанной реализации](symbols-0173.md#sym-172454)

Комментарий исходника

```
Get the content for the navigation menu
```

<a id="sym-172493"></a>

## STutorialContent::HandleExitSelected

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 140 · prototype

```
void STutorialContent::HandleExitSelected()
```

[Разбор связанной реализации](symbols-0173.md#sym-172455)

Комментарий исходника

```
Delegate handler for exiting the tutorial
```

<a id="sym-172494"></a>

## STutorialContent::HandleBackSelected

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 143 · prototype

```
void STutorialContent::HandleBackSelected()
```

[Разбор связанной реализации](symbols-0173.md#sym-172457)

Комментарий исходника

```
Delegate handler for going to the previous stage of the tutorial (From dropdown menu)
```

<a id="sym-172495"></a>

## STutorialContent::HandleNextSelected

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 146 · prototype

```
void STutorialContent::HandleNextSelected()
```

[Разбор связанной реализации](symbols-0173.md#sym-172456)

Комментарий исходника

```
Delegate handler for going to the next stage of the tutorial (From dropdown menu)
```

<a id="sym-172496"></a>

## STutorialContent::HandleRestartSelected

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 149 · prototype

```
void STutorialContent::HandleRestartSelected()
```

[Разбор связанной реализации](symbols-0173.md#sym-172458)

Комментарий исходника

```
Delegate handler for restarting the tutorial
```

<a id="sym-172497"></a>

## STutorialContent::HandleBrowseSelected

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 152 · prototype

```
void STutorialContent::HandleBrowseSelected()
```

[Разбор связанной реализации](symbols-0173.md#sym-172459)

Комментарий исходника

```
Delegate handler for exiting the tutorial to the browser
```

<a id="sym-172498"></a>

## STutorialContent::HandleNextClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 155 · prototype

```
FReply STutorialContent::HandleNextClicked()
```

[Разбор связанной реализации](symbols-0173.md#sym-172460)

Комментарий исходника

```
Delegate handler for going to the next stage of the tutorial (From button)
```

<a id="sym-172499"></a>

## STutorialContent::HandleBackButtonClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 158 · prototype

```
FReply STutorialContent::HandleBackButtonClicked()
```

[Разбор связанной реализации](symbols-0173.md#sym-172461)

Комментарий исходника

```
Delegate handler for going to the previous stage of the tutorial (From button)
```

<a id="sym-172500"></a>

## STutorialContent::GetNextButtonBrush

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 161 · prototype

```
const FSlateBrush * STutorialContent::GetNextButtonBrush() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172462)

Комментарий исходника

```
Delegate handler allowing us to change the brush of the 'next' button depending on context
```

<a id="sym-172501"></a>

## STutorialContent::GetNextButtonTooltip

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 164 · prototype

```
FText STutorialContent::GetNextButtonTooltip() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172463)

Комментарий исходника

```
Delegate handler allowing us to change the tootlip of the 'next' button depending on context
```

<a id="sym-172502"></a>

## STutorialContent::GetNextButtonLabel

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 167 · prototype

```
FText STutorialContent::GetNextButtonLabel() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172464)

Комментарий исходника

```
Change next button color based on hover state
```

<a id="sym-172503"></a>

## STutorialContent::GetNextButtonBorder

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 170 · prototype

```
const FSlateBrush * STutorialContent::GetNextButtonBorder() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172465)

Комментарий исходника

```
We need to override the border ourselves, rather than let the button handle it, as we are using a larger apparent hitbox
```

<a id="sym-172504"></a>

## STutorialContent::GetAnimationValues

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 173 · prototype

```
void STutorialContent::GetAnimationValues(float & OutAlphaFactor,float & OutPulseFactor,FLinearColor & OutShadowTint,FLinearColor & OutBorderTint) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172437)

Комментарий исходника

```
Helper to determine the proper animation values for the border pulse
```

<a id="sym-172505"></a>

## STutorialContent::GetBackButtonBrush

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 176 · prototype

```
const FSlateBrush * STutorialContent::GetBackButtonBrush() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172466)

Комментарий исходника

```
Delegate handler allowing us to change the brush of the 'back' button depending on context
```

<a id="sym-172506"></a>

## STutorialContent::GetBackButtonTooltip

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 179 · prototype

```
FText STutorialContent::GetBackButtonTooltip() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172468)

Комментарий исходника

```
Delegate handler allowing us to change the tootlip of the 'back' button depending on context
```

<a id="sym-172507"></a>

## STutorialContent::GetBackButtonLabel

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 182 · prototype

```
FText STutorialContent::GetBackButtonLabel() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172469)

Комментарий исходника

```
Change back button color based on hover state
```

<a id="sym-172508"></a>

## STutorialContent::GetBackButtonBorder

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 185 · prototype

```
const FSlateBrush * STutorialContent::GetBackButtonBorder() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172470)

Комментарий исходника

```
We need to override the border ourselves, rather than let the button handle it, as we are using a larger apparent hitbox
```

<a id="sym-172509"></a>

## STutorialContent::GetBackButtonVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialContent.h, строка 188 · prototype

```
EVisibility STutorialContent::GetBackButtonVisibility() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172467)

Комментарий исходника

```
Get the visibilty of the back button
```

<a id="sym-172510"></a>

## STutorialEditableText::Construct

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.cpp, строка 25 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void STutorialEditableText::Construct(const FArguments & InArgs)
```

AST · строки 25–273

```
27 Записывает в OnTextChanged значение InArgs._OnTextChanged
28 Записывает в OnTextCommitted значение InArgs._OnTextCommitted
30 Записывает в bNewHyperlink значение true
33 Вызывает StylesAndNames.Add(MakeShareable(new FTextStyleAndName(TEXT("Tutorials.Content.Text"), LOCTEXT("NormalTextDesc", "Normal"))))
34 Вызывает StylesAndNames.Add(MakeShareable(new FTextStyleAndName(TEXT("Tutorials.Content.TextBold"), LOCTEXT("BoldTextDesc", "Bold"))))
35 Вызывает StylesAndNames.Add(MakeShareable(new FTextStyleAndName(TEXT("Tutorials.Content.HeaderText2"), LOCTEXT("Header2TextDesc", "Header 2"))))
36 Вызывает StylesAndNames.Add(MakeShareable(new FTextStyleAndName(TEXT("Tutorials.Content.HeaderText1"), LOCTEXT("Header1TextDesc", "Header 1"))))
37 Записывает в ActiveStyle значение StylesAndNames[0]
39 Записывает в HyperlinkStyle значение MakeShareable(new FTextStyleAndName(TEXT("Tutorials.Content.HyperlinkText"), LOCTEXT("HyperlinkTextDesc", "Hyperlink")))
40 Вызывает StylesAndNames.Add(HyperlinkStyle)
42 Объявляет — TSharedRef<FRichTextLayoutMarshaller> RichTextMarshaller = FRichTextLayoutMarshaller::Create( TArray<TSharedRef<ITextDecorator>>(), &FAppStyle::Get() );
48 Объявляет — TArray<TSharedRef<class ITextDecorator>> Decorators;
49 Объявляет — const bool bForEditing = true;
50 Вызывает FTutorialText::GetRichTextDecorators(bForEditing, Decorators)
52 Перебор — for(auto& Decorator : Decorators)
54   Вызывает RichTextMarshaller->AppendInlineDecorator(Decorator)
57 Записывает в CurrentHyperlinkType значение FTutorialText::GetHyperLinkDescs()[0]
59 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) [ SAssignNew(RichEditableTextBox, SMultiLineEditableTextBox) .Font(FEditorTutorialStyle::Get().GetWidgetStyle<FTextBlockStyle>("Tutorials.Content.Text").Font) .Text(InArgs._Text) .OnTextChanged(this, &STutorialEditableText::HandleRichEditableTextChanged) .OnTextCommitted(this, &STutorialEditableText::HandleRichEditableTextCommitted) .OnCursorMoved(this, &STutorialEditableText::HandleRichEditableTextCursorMoved) .Marshaller(RichTextMarshaller) .ClearTextSelectionOnFocusLoss(false) .AutoWrapText(true) .Margin(4) .LineHeightPercentage(1.1f) ] +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 0.0f, 0.0f, 4.0f)) [ SNew(SBorder) .Visibility(this, &STutorialEditableText::GetToolbarVisibility) .BorderImage(FEditorTutorialStyle::Get().GetBrush("TutorialEditableText.RoundedBackground")) .Padding(FMargin(4)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(FontComboBox, SComboBox<TSharedPtr<FTextStyleAndName>>) .ComboBoxStyle(FEditorTutorialStyle::Get(), "TutorialEditableText.Toolbar.ComboBox") .OptionsSource(&StylesAndNames) .OnSelectionChanged(this, &STutorialEditableText::OnActiveStyleChanged) .OnGenerateWidget(this, &STutorialEditableText::GenerateStyleComboEntry) .ContentPadding(0.0f) .InitiallySelectedItem(nullptr) [ SNew(SBox) .Padding(FMargin(0.0f, 0.0f, 2.0f, 0.0f)) .MinDesiredWidth(100.0f) [ SNew(STextBlock) .Text(this, &STutorialEditableText::GetActiveStyleName) ] ] ] +SHorizontalBox::Slot() .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .AutoWidth() [ SAssignNew(HyperlinkComboButton, SComboButton) .ToolTipText(LOCTEXT("HyperlinkButtonTooltip", "Insert or Edit Hyperlink")) .ComboButtonStyle(FEditorTutorialStyle::Get(), "TutorialEditableText.Toolbar.ComboButton") .OnComboBoxOpened(this, &STutorialEditableText::HandleHyperlinkComboOpened) .IsEnabled(this, &STutorialEditableText::IsHyperlinkComboEnabled) .ContentPadding(1.0f) .ButtonContent() [ SNew(SImage) .Image(FEditorTutorialStyle::Get().GetBrush("TutorialEditableText.Toolbar.HyperlinkImage")) ] .MenuContent() [ SNew(SGridPanel) .FillColumn(1, 1.0f) +SGridPanel::Slot(0, 0) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(2.0f)) [ SNew(STextBlock) .TextStyle(FEditorTutorialStyle::Get(), "TutorialEditableText.Toolbar.Text") .Text(LOCTEXT("HyperlinkNameLabel", "Name:")) ] +SGridPanel::Slot(1, 0) .Padding(FMargin(2.0f)) [ SNew(SBox) .WidthOverride(300) [ SAssignNew(HyperlinkNameTextBlock, STextBlock) .TextStyle(FEditorTutorialStyle::Get(), "TutorialEditableText.Toolbar.Text") ] ] +SGridPanel::Slot(0, 1) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(2.0f)) [ SNew(STextBlock) .TextStyle(FEditorTutorialStyle::Get(), "TutorialEditableText.Toolbar.Text") .Text(LOCTEXT("HyperlinkURLLabel", "URL:")) ] +SGridPanel::Slot(1, 1) .Padding(FMargin(2.0f)) [ SNew(SBox) .WidthOverride(300) [ SAssignNew(HyperlinkURLTextBox, SEditableTextBox) ] ] +SGridPanel::Slot(0, 2) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(2.0f)) [ SNew(STextBlock) .TextStyle(FEditorTutorialStyle::Get(), "TutorialEditableText.Toolbar.Text") .Text(LOCTEXT("HyperlinkTypeLabel", "Type:")) ] +SGridPanel::Slot(1, 2) .Padding(FMargin(2.0f)) .VAlign(VAlign_Center) .ColumnSpan(2) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SComboBox<TSharedPtr<FHyperlinkTypeDesc>>) .OptionsSource(&FTutorialText::GetHyperLinkDescs()) .ComboBoxStyle(FEditorTutorialStyle::Get(), "TutorialEditableText.Toolbar.ComboBox") .OnSelectionChanged(this, &STutorialEditableText::OnActiveHyperlinkChanged) .OnGenerateWidget(this, &STutorialEditableText::GenerateHyperlinkComboEntry) .ContentPadding(0.0f) .InitiallySelectedItem(FTutorialText::GetHyperLinkDescs()[0]) .Content() [ SNew(SBox) .Padding(FMargin(0.0f, 0.0f, 2.0f, 0.0f)) .MinDesiredWidth(100.0f) [ SNew(STextBlock) .TextStyle(FEditorTutorialStyle::Get(), "TutorialEditableText.Toolbar.Text") .Text(this, &STutorialEditableText::GetActiveHyperlinkName) .ToolTipText(this, &STutorialEditableText::GetActiveHyperlinkTooltip) ] ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("OpenAssetTooltip", "Should this link open the asset or just highlight it in the content browser?")) .Visibility(this, &STutorialEditableText::GetOpenAssetVisibility) .IsChecked(this, &STutorialEditableText::IsOpenAssetChecked) .OnCheckStateChanged(this, &STutorialEditableText::HandleOpenAssetCheckStateChanged) [ SNew(STextBlock) .TextStyle(FEditorTutorialStyle::Get(), "TutorialEditableText.Toolbar.Text") .Text(LOCTEXT("OpenAssetLabel", "Open Asset")) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(UDNExcerptTextBox, SEditableTextBox) .HintText(LOCTEXT("ExcerptHint", "Excerpt")) .ToolTipText(LOCTEXT("ExcerptAssetTooltip", "Enter the excerpt that should be used for this link's rich tooltip")) .Visibility(this, &STutorialEditableText::GetExcerptVisibility) ] +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SButton) .ButtonStyle(FEditorTutorialStyle::Get(), "TutorialEditableText.Toolbar.Button") .OnClicked(this, &STutorialEditableText::HandleInsertHyperLinkClicked) [ SNew(STextBlock) .TextStyle(FEditorTutorialStyle::Get(), "TutorialEditableText.Toolbar.Text") .Text(this, &STutorialEditableText::GetHyperlinkButtonText) ] ] ] ] ] +SHorizontalBox::Slot() .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .AutoWidth() [ SNew(SButton) .ToolTipText(LOCTEXT("ImageButtonTooltip", "Insert Image")) .ButtonStyle(FEditorTutorialStyle::Get(), "TutorialEditableText.Toolbar.Button") .OnClicked(this, &STutorialEditableText::HandleImageButtonClicked) .ContentPadding(1.0f) .Content() [ SNew(SImage) .Image(FEditorTutorialStyle::Get().GetBrush("TutorialEditableText.Toolbar.ImageImage")) ] ] ] ] ]
```

<a id="sym-172511"></a>

## STutorialEditableText::HandleRichEditableTextChanged

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.cpp, строка 276 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void STutorialEditableText::HandleRichEditableTextChanged(const FText & Text)
```

Передаёт управление OnTextChanged.ExecuteIfBound с аргументами Text. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает OnTextChanged.ExecuteIfBound(Text)
```

<a id="sym-172512"></a>

## STutorialEditableText::HandleRichEditableTextCommitted

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.cpp, строка 281 · function

```
void STutorialEditableText::HandleRichEditableTextCommitted(const FText & Text,ETextCommit::Type Type)
```

Передаёт управление OnTextCommitted.ExecuteIfBound с аргументами Text, Type. Сам вызов записан как отдельная инструкция.

AST · строки 281–284

```
283 Вызывает OnTextCommitted.ExecuteIfBound(Text, Type)
```

<a id="sym-172513"></a>

## AreRunsTheSame

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.cpp, строка 286 · function

```
bool AreRunsTheSame(const TArray<TSharedRef<const IRun>> & Runs)
```

AST · строки 286–315

```
288 Если (Runs.Num() == 0)
290   Возвращает false
293 Объявляет — TSharedRef<const IRun> FirstRun = Runs[0];
294 Перебор — for(const auto& Run : Runs)
296   Если (Run != FirstRun)
298     Если (Run->GetRunInfo().Name != FirstRun->GetRunInfo().Name)
300       Возвращает false
303     Перебор — for(const auto& MetaData : FirstRun->GetRunInfo().MetaData)
305       Объявляет — const FString* FoundMetaData = Run->GetRunInfo().MetaData.Find(MetaData.Key);
306       Если (FoundMetaData == nullptr || *FoundMetaData != MetaData.Value)
308         Возвращает false
314 Возвращает true
```

<a id="sym-172514"></a>

## STutorialEditableText::GetCurrentRun

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.cpp, строка 317 · function

```
TSharedPtr<const IRun> STutorialEditableText::GetCurrentRun() const
```

AST · строки 317–333

```
319 Если (!RichEditableTextBox->GetSelectedText().IsEmpty())
321   Объявляет — const TArray<TSharedRef<const IRun>> Runs = RichEditableTextBox->GetSelectedRuns();
322   Если (Runs.Num() == 1 || AreRunsTheSame(Runs))
324     Возвращает Runs[0]
327 Иначе
329   Возвращает RichEditableTextBox->GetRunUnderCursor()
332 Возвращает TSharedPtr<const IRun>()
```

<a id="sym-172515"></a>

## STutorialEditableText::HandleRichEditableTextCursorMoved

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.cpp, строка 335 · function

```
void STutorialEditableText::HandleRichEditableTextCursorMoved(const FTextLocation & NewCursorPosition)
```

AST · строки 335–366

```
337 Объявляет — TSharedPtr<const IRun> Run = GetCurrentRun();
339 Если (Run.IsValid())
341   Если (Run->GetRunInfo().Name == TEXT("TextStyle"))
343     Записывает в ActiveStyle значение StylesAndNames[0]
345     Объявляет — FName StyleName = FTextStyleAndName::GetStyleFromRunInfo(Run->GetRunInfo());
346     Перебор — for(const auto& StyleAndName : StylesAndNames)
348       Если (StyleAndName->Style == StyleName)
350         Записывает в ActiveStyle значение StyleAndName
351         Выходит из ближайшего цикла или switch — break;
355   Иначе
355     Если (Run->GetRunInfo().Name == TEXT("a"))
357       Записывает в ActiveStyle значение HyperlinkStyle
360   Вызывает FontComboBox->SetSelectedItem(ActiveStyle)
362 Иначе
364   Вызывает FontComboBox->SetSelectedItem(nullptr)
```

<a id="sym-172516"></a>

## STutorialEditableText::GetActiveStyleName

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.cpp, строка 368 · function

```
FText STutorialEditableText::GetActiveStyleName() const
```

AST · строки 368–371

```
370 Возвращает ActiveStyle.IsValid() ? ActiveStyle->DisplayName : FText()
```

<a id="sym-172517"></a>

## STutorialEditableText::OnActiveStyleChanged

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.cpp, строка 373 · function

```
void STutorialEditableText::OnActiveStyleChanged(TSharedPtr<FTextStyleAndName> NewValue,ESelectInfo::Type SelectionType)
```

AST · строки 373–389

```
375 Записывает в ActiveStyle значение NewValue
376 Если (SelectionType != ESelectInfo::Direct)
379   Если (NewValue == HyperlinkStyle)
381     Вызывает HandleHyperlinkComboOpened()
382     Вызывает HyperlinkComboButton->SetIsOpen(true)
384   Иначе
386     Вызывает StyleSelectedText()
```

<a id="sym-172518"></a>

## STutorialEditableText::GenerateStyleComboEntry

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.cpp, строка 391 · function

```
TSharedRef<SWidget> STutorialEditableText::GenerateStyleComboEntry(TSharedPtr<FTextStyleAndName> SourceEntry)
```

AST · строки 391–401

```
393 Возвращает SNew(SBorder) .BorderImage( FAppStyle::Get().GetBrush( "NoBorder" ) ) .ForegroundColor(FAppStyle::Get().GetSlateColor("InvertedForeground")) [ SNew(STextBlock) .Text(SourceEntry->DisplayName) .TextStyle(&FEditorTutorialStyle::Get().GetWidgetStyle<FTextBlockStyle>(SourceEntry->Style)) ]
```

<a id="sym-172519"></a>

## STutorialEditableText::StyleSelectedText

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.cpp, строка 403 · function

```
void STutorialEditableText::StyleSelectedText()
```

AST · строки 403–414

```
407 Если (ActiveStyle.IsValid())
409   Объявляет — const FRunInfo RunInfo = ActiveStyle->CreateRunInfo();
410   Объявляет — const FTextBlockStyle TextBlockStyle = ActiveStyle->CreateTextBlockStyle();
411   Вызывает RichEditableTextBox->ApplyToSelection(RunInfo, TextBlockStyle)
412   Вызывает FSlateApplication::Get().SetKeyboardFocus(RichEditableTextBox, EFocusCause::SetDirectly)
```

<a id="sym-172520"></a>

## STutorialEditableText::GetHyperlinkTypeFromId

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.cpp, строка 416 · function

```
TSharedPtr<FHyperlinkTypeDesc> STutorialEditableText::GetHyperlinkTypeFromId(const FString & InId) const
```

AST · строки 416–428

```
418 Объявляет — TSharedPtr<FHyperlinkTypeDesc> FoundType;
419 Перебор — for(const auto& Desc : FTutorialText::GetHyperLinkDescs())
421   Если (Desc->Id == InId)
423     Возвращает Desc
427 Возвращает FoundType
```

<a id="sym-172521"></a>

## STutorialEditableText::HandleHyperlinkComboOpened

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.cpp, строка 430 · function

```
void STutorialEditableText::HandleHyperlinkComboOpened()
```

AST · строки 430–463

```
432 Вызывает HyperlinkURLTextBox->SetText(FText())
433 Вызывает HyperlinkNameTextBlock->SetText(FText())
436 Объявляет — FString SelectedText = RichEditableTextBox->GetSelectedText().ToString();
437 Если (SelectedText.Len() > 0)
439   Цикл — for(int32 SelectedTextIndex = 0; SelectedTextIndex < SelectedText.Len(); ++SelectedTextIndex)
441     Если (FChar::IsLinebreak(SelectedText[SelectedTextIndex]))
443       Вызывает SelectedText.LeftInline(SelectedTextIndex, EAllowShrinking::No)
444       Выходит из ближайшего цикла или switch — break;
447   Вызывает HyperlinkNameTextBlock->SetText(FText::FromString(SelectedText))
450 Объявляет — TSharedPtr<const IRun> Run = GetCurrentRun();
451 Если (Run.IsValid() && Run->GetRunInfo().Name == TEXT("a"))
453   Объявляет — const FString* const URLUnderCursor = Run->GetRunInfo().MetaData.Find(TEXT("href"));
454   Вызывает HyperlinkURLTextBox->SetText((URLUnderCursor) ? FText::FromString(*URLUnderCursor) : FText())
456   Объявляет — const FString* const IdUnderCursor = Run->GetRunInfo().MetaData.Find(TEXT("id"));
457   Записывает в CurrentHyperlinkType значение IdUnderCursor ? GetHyperlinkTypeFromId(*IdUnderCursor) : FTutorialText::GetHyperLinkDescs()[0]
459   Объявляет — FString RunText;
460   Вызывает Run->AppendTextTo(RunText)
461   Вызывает HyperlinkNameTextBlock->SetText(FText::FromString(RunText))
```

<a id="sym-172522"></a>

## STutorialEditableText::IsHyperlinkComboEnabled

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.cpp, строка 465 · function

```
bool STutorialEditableText::IsHyperlinkComboEnabled() const
```

Результат определяет оператор == для левого операнда ActiveStyle и правого операнда HyperlinkStyle.

AST · строки 465–468

```
467 Возвращает ActiveStyle == HyperlinkStyle
```

<a id="sym-172523"></a>

## STutorialEditableText::HandleInsertHyperLinkClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.cpp, строка 470 · function

```
FReply STutorialEditableText::HandleInsertHyperLinkClicked()
```

AST · строки 470–511

```
472 Вызывает HyperlinkComboButton->SetIsOpen(false)
474 Объявляет — const FText& Name = HyperlinkNameTextBlock->GetText();
475 Если (!Name.IsEmpty())
477   Объявляет — const FText& URL = HyperlinkURLTextBox->GetText();
480   Объявляет — FRunInfo RunInfo(TEXT("a"));
481   Вызывает RunInfo.MetaData.Add(TEXT("id"), CurrentHyperlinkType->Id)
482   Вызывает RunInfo.MetaData.Add(TEXT("href"), URL.ToString())
483   Вызывает RunInfo.MetaData.Add(TEXT("style"), TEXT("Tutorials.Content.Hyperlink"))
485   Если (CurrentHyperlinkType->Type == EHyperlinkType::Asset)
487     Вызывает RunInfo.MetaData.Add(TEXT("action"), bOpenAsset ? TEXT("edit") : TEXT("select"))
489   Иначе
489     Если (CurrentHyperlinkType->Type == EHyperlinkType::UDN && !UDNExcerptTextBox->GetText().IsEmpty())
491       Вызывает RunInfo.MetaData.Add(TEXT("excerpt"), UDNExcerptTextBox->GetText().ToString())
495   Объявляет — TSharedRef<FSlateHyperlinkRun> HyperlinkRun = FSlateHyperlinkRun::Create( RunInfo, MakeShareable(new FString(Name.ToString())), FEditorTutorialStyle::Get().GetWidgetStyle<FHyperlinkStyle>(FName(TEXT("Tutorials.Content.Hyperlink"))), CurrentHyperlinkType->OnClickedDelegate, CurrentHyperlinkType->TooltipDelegate, CurrentHyperlinkType->TooltipTextDelegate );
507   Вызывает RichEditableTextBox->InsertRunAtCursor(HyperlinkRun)
510 Возвращает FReply::Handled()
```

<a id="sym-172524"></a>

## STutorialEditableText::GetToolbarVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.cpp, строка 513 · function

```
EVisibility STutorialEditableText::GetToolbarVisibility() const
```

AST · строки 513–516

```
515 Возвращает FontComboBox->IsOpen() || HyperlinkComboButton->IsOpen() || HasKeyboardFocus() || HasFocusedDescendants() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-172525"></a>

## STutorialEditableText::GetHyperlinkButtonText

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.cpp, строка 518 · function

```
FText STutorialEditableText::GetHyperlinkButtonText() const
```

AST · строки 518–521

```
520 Возвращает bNewHyperlink ? LOCTEXT("HyperlinkInsertLabel", "Insert Hyperlink") : LOCTEXT("HyperlinkSetLabel", "Set Hyperlink")
```

<a id="sym-172526"></a>

## STutorialEditableText::OnActiveHyperlinkChanged

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.cpp, строка 523 · function

```
void STutorialEditableText::OnActiveHyperlinkChanged(TSharedPtr<FHyperlinkTypeDesc> NewValue,ESelectInfo::Type SelectionType)
```

Выполняет присваивание CurrentHyperlinkType из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 523–526

```
525 Записывает в CurrentHyperlinkType значение NewValue
```

<a id="sym-172527"></a>

## STutorialEditableText::GenerateHyperlinkComboEntry

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.cpp, строка 528 · function

```
TSharedRef<SWidget> STutorialEditableText::GenerateHyperlinkComboEntry(TSharedPtr<FHyperlinkTypeDesc> SourceEntry)
```

AST · строки 528–539

```
530 Возвращает SNew(SBorder) .BorderImage( FAppStyle::Get().GetBrush( "NoBorder" ) ) .ForegroundColor(FAppStyle::Get().GetSlateColor("InvertedForeground")) [ SNew(STextBlock) .Text(SourceEntry->Text) .ToolTipText(SourceEntry->TooltipText) .TextStyle(&FEditorTutorialStyle::Get().GetWidgetStyle<FTextBlockStyle>("TutorialEditableText.Toolbar.Text")) ]
```

<a id="sym-172528"></a>

## STutorialEditableText::GetActiveHyperlinkName

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.cpp, строка 541 · function

```
FText STutorialEditableText::GetActiveHyperlinkName() const
```

AST · строки 541–549

```
543 Если (CurrentHyperlinkType.IsValid())
545   Возвращает CurrentHyperlinkType->Text
548 Возвращает FText()
```

<a id="sym-172529"></a>

## STutorialEditableText::GetActiveHyperlinkTooltip

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.cpp, строка 551 · function

```
FText STutorialEditableText::GetActiveHyperlinkTooltip() const
```

AST · строки 551–559

```
553 Если (CurrentHyperlinkType.IsValid())
555   Возвращает CurrentHyperlinkType->TooltipText
558 Возвращает FText()
```

<a id="sym-172530"></a>

## STutorialEditableText::GetOpenAssetVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.cpp, строка 561 · function

```
EVisibility STutorialEditableText::GetOpenAssetVisibility() const
```

AST · строки 561–564

```
563 Возвращает CurrentHyperlinkType.IsValid() && CurrentHyperlinkType->Type == EHyperlinkType::Asset ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-172531"></a>

## STutorialEditableText::HandleOpenAssetCheckStateChanged

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.cpp, строка 566 · function

```
void STutorialEditableText::HandleOpenAssetCheckStateChanged(ECheckBoxState InCheckState)
```

AST · строки 566–569

```
568 Записывает в bOpenAsset значение !bOpenAsset
```

<a id="sym-172532"></a>

## STutorialEditableText::IsOpenAssetChecked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.cpp, строка 571 · function

```
ECheckBoxState STutorialEditableText::IsOpenAssetChecked() const
```

Выбирает возвращаемое выражение по условию bOpenAsset. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 571–574

```
573 Возвращает bOpenAsset ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-172533"></a>

## STutorialEditableText::GetExcerptVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.cpp, строка 576 · function

```
EVisibility STutorialEditableText::GetExcerptVisibility() const
```

AST · строки 576–579

```
578 Возвращает CurrentHyperlinkType.IsValid() && CurrentHyperlinkType->Type == EHyperlinkType::UDN ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-172534"></a>

## STutorialEditableText::HandleImageButtonClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.cpp, строка 581 · function

```
FReply STutorialEditableText::HandleImageButtonClicked()
```

AST · строки 581–626

```
583 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
584 Если ( DesktopPlatform )
586   Объявляет — TArray<FString> OutFiles;
587   Объявляет — const FString Extension(TEXT("png"));
588   Объявляет — const FString Filter = FString::Printf(TEXT("%s files (*.%s)|*.%s"), *Extension, *Extension, *Extension);
589   Объявляет — const FString DefaultPath = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_IMPORT);
591   Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
592   Объявляет — void* ParentWindowHandle = (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid()) ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr;
594   Если (DesktopPlatform->OpenFileDialog(ParentWindowHandle, FText::Format(LOCTEXT("ImagePickerDialogTitle", "Choose a {0} file"), FText::FromString(Extension)).ToString(), DefaultPath, TEXT(""), Filter, EFileDialogFlags::None, OutFiles))
596     Вызывает check(OutFiles.Num() == 1)
598     Объявляет — FRunInfo RunInfo(TEXT("img"));
602     Объявляет — FString ContentPath;
603     Если (FPackageName::TryConvertFilenameToLongPackageName(OutFiles[0], ContentPath))
605       Вызывает RunInfo.MetaData.Add(TEXT("src"), ContentPath)
607     Иначе
609       Вызывает RunInfo.MetaData.Add(TEXT("src"), OutFiles[0])
612     Объявляет — TSharedRef<FSlateImageRun> ImageRun = FSlateImageRun::Create( RunInfo, MakeShareable(new FString(TEXT("\x200B"))), // Zero-Width Breaking Space FName(*FTutorialImageDecorator::GetPathToImage(OutFiles[0])), 0 );
619     Вызывает RichEditableTextBox->InsertRunAtCursor(ImageRun)
621     Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::GENERIC_IMPORT, FPaths::GetPath(OutFiles[0]))
625 Возвращает FReply::Handled()
```

<a id="sym-172535"></a>

## STutorialEditableText::SLATE_BEGIN_ARGS

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.h, строка 23 · function

```
STutorialEditableText::SLATE_BEGIN_ARGS(STutorialEditableText)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-172536"></a>

## STutorialEditableText::SLATE_ATTRIBUTE

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.h, строка 25 · prototype

```
STutorialEditableText::SLATE_ATTRIBUTE(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-172537"></a>

## STutorialEditableText::SupportsKeyboardFocus

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.h, строка 40 · function

```
bool STutorialEditableText::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-172538"></a>

## STutorialEditableText::GetCurrentRun

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.h, строка 44 · prototype

```
TSharedPtr<const IRun> STutorialEditableText::GetCurrentRun() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172514)

<a id="sym-172539"></a>

## STutorialEditableText::HandleRichEditableTextChanged

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.h, строка 46 · prototype

```
void STutorialEditableText::HandleRichEditableTextChanged(const FText & Text)
```

Реализация для этой записи пока не установлена.

<a id="sym-172540"></a>

## STutorialEditableText::HandleRichEditableTextCommitted

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.h, строка 48 · prototype

```
void STutorialEditableText::HandleRichEditableTextCommitted(const FText & Text,ETextCommit::Type Type)
```

[Разбор связанной реализации](symbols-0173.md#sym-172512)

<a id="sym-172541"></a>

## STutorialEditableText::HandleRichEditableTextCursorMoved

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.h, строка 50 · prototype

```
void STutorialEditableText::HandleRichEditableTextCursorMoved(const FTextLocation & NewCursorPosition)
```

[Разбор связанной реализации](symbols-0173.md#sym-172515)

<a id="sym-172542"></a>

## STutorialEditableText::GetActiveStyleName

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.h, строка 52 · prototype

```
FText STutorialEditableText::GetActiveStyleName() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172516)

<a id="sym-172543"></a>

## STutorialEditableText::OnActiveStyleChanged

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.h, строка 54 · prototype

```
void STutorialEditableText::OnActiveStyleChanged(TSharedPtr<struct FTextStyleAndName> NewValue,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0173.md#sym-172517)

<a id="sym-172544"></a>

## STutorialEditableText::GenerateStyleComboEntry

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.h, строка 56 · prototype

```
TSharedRef<SWidget> STutorialEditableText::GenerateStyleComboEntry(TSharedPtr<struct FTextStyleAndName> SourceEntry)
```

[Разбор связанной реализации](symbols-0173.md#sym-172518)

<a id="sym-172545"></a>

## STutorialEditableText::StyleSelectedText

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.h, строка 58 · prototype

```
void STutorialEditableText::StyleSelectedText()
```

[Разбор связанной реализации](symbols-0173.md#sym-172519)

<a id="sym-172546"></a>

## STutorialEditableText::HandleHyperlinkComboOpened

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.h, строка 60 · prototype

```
void STutorialEditableText::HandleHyperlinkComboOpened()
```

[Разбор связанной реализации](symbols-0173.md#sym-172521)

<a id="sym-172547"></a>

## STutorialEditableText::IsHyperlinkComboEnabled

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.h, строка 62 · prototype

```
bool STutorialEditableText::IsHyperlinkComboEnabled() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172522)

<a id="sym-172548"></a>

## STutorialEditableText::HandleInsertHyperLinkClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.h, строка 64 · prototype

```
FReply STutorialEditableText::HandleInsertHyperLinkClicked()
```

[Разбор связанной реализации](symbols-0173.md#sym-172523)

<a id="sym-172549"></a>

## STutorialEditableText::GetToolbarVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.h, строка 66 · prototype

```
EVisibility STutorialEditableText::GetToolbarVisibility() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172524)

<a id="sym-172550"></a>

## STutorialEditableText::GetHyperlinkButtonText

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.h, строка 68 · prototype

```
FText STutorialEditableText::GetHyperlinkButtonText() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172525)

<a id="sym-172551"></a>

## STutorialEditableText::OnActiveHyperlinkChanged

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.h, строка 70 · prototype

```
void STutorialEditableText::OnActiveHyperlinkChanged(TSharedPtr<struct FHyperlinkTypeDesc> NewValue,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-0173.md#sym-172526)

<a id="sym-172552"></a>

## STutorialEditableText::GenerateHyperlinkComboEntry

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.h, строка 72 · prototype

```
TSharedRef<SWidget> STutorialEditableText::GenerateHyperlinkComboEntry(TSharedPtr<struct FHyperlinkTypeDesc> SourceEntry)
```

[Разбор связанной реализации](symbols-0173.md#sym-172527)

<a id="sym-172553"></a>

## STutorialEditableText::GetActiveHyperlinkName

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.h, строка 74 · prototype

```
FText STutorialEditableText::GetActiveHyperlinkName() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172528)

<a id="sym-172554"></a>

## STutorialEditableText::GetActiveHyperlinkTooltip

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.h, строка 76 · prototype

```
FText STutorialEditableText::GetActiveHyperlinkTooltip() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172529)

<a id="sym-172555"></a>

## STutorialEditableText::GetHyperlinkTypeFromId

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.h, строка 78 · prototype

```
TSharedPtr<FHyperlinkTypeDesc> STutorialEditableText::GetHyperlinkTypeFromId(const FString & InId) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172520)

<a id="sym-172556"></a>

## STutorialEditableText::GetOpenAssetVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.h, строка 80 · prototype

```
EVisibility STutorialEditableText::GetOpenAssetVisibility() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172530)

<a id="sym-172557"></a>

## STutorialEditableText::HandleOpenAssetCheckStateChanged

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.h, строка 82 · prototype

```
void STutorialEditableText::HandleOpenAssetCheckStateChanged(ECheckBoxState InCheckState)
```

[Разбор связанной реализации](symbols-0173.md#sym-172531)

<a id="sym-172558"></a>

## STutorialEditableText::IsOpenAssetChecked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.h, строка 84 · prototype

```
ECheckBoxState STutorialEditableText::IsOpenAssetChecked() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172532)

<a id="sym-172559"></a>

## STutorialEditableText::GetExcerptVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.h, строка 86 · prototype

```
EVisibility STutorialEditableText::GetExcerptVisibility() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172533)

<a id="sym-172560"></a>

## STutorialEditableText::HandleImageButtonClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialEditableText.h, строка 88 · prototype

```
FReply STutorialEditableText::HandleImageButtonClicked()
```

[Разбор связанной реализации](symbols-0173.md#sym-172534)

<a id="sym-172561"></a>

## STutorialLoading::Construct

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialLoading.cpp, строка 15 · function

```
void STutorialLoading::Construct(const FArguments & InArgs)
```

AST · строки 15–48

```
17 Записывает в ContextWindow значение InArgs._ContextWindow
19 Операция — ChildSlot .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SBorder) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Center) [ SNew(SCircularThrobber) ] + SVerticalBox::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Center) [ SNew(STextBlock) .ShadowColorAndOpacity(FLinearColor::Black) .ColorAndOpacity(FLinearColor::White) .ShadowOffset(FIntPoint(-1, 1)) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 16)) .Text(LOCTEXT("LoadingContentTut", "Loading Tutorial Content")) ] ] ]
```

<a id="sym-172562"></a>

## STutorialLoading::SLATE_BEGIN_ARGS

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialLoading.h, строка 13 · function

```
STutorialLoading::SLATE_BEGIN_ARGS(STutorialLoading)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-172563"></a>

## STutorialLoading::Construct

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialLoading.h, строка 22 · prototype

```
void STutorialLoading::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0173.md#sym-172561)

Комментарий исходника

```
Widget constructor
```

<a id="sym-172564"></a>

## STutorialNavigation::Construct

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialNavigation.cpp, строка 13 · function

```
void STutorialNavigation::Construct(const FArguments & InArgs)
```

AST · строки 13–90

```
15 Записывает в OnBackClicked значение InArgs._OnBackClicked
16 Записывает в OnHomeClicked значение InArgs._OnHomeClicked
17 Записывает в OnNextClicked значение InArgs._OnNextClicked
18 Записывает в IsBackEnabled значение InArgs._IsBackEnabled
19 Записывает в IsHomeEnabled значение InArgs._IsHomeEnabled
20 Записывает в IsNextEnabled значение InArgs._IsNextEnabled
21 Записывает в OnGetProgress значение InArgs._OnGetProgress
23 Операция — ChildSlot [ SNew(SBorder) .Padding(24.0f) .BorderImage(FEditorTutorialStyle::Get().GetBrush("Tutorials.Border")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() [ SNew(SButton) .OnClicked(this, &STutorialNavigation::OnBackButtonClicked) .IsEnabled(InArgs._IsBackEnabled) .ButtonStyle(&FEditorTutorialStyle::Get().GetWidgetStyle<FButtonStyle>("Tutorials.Content.Button")) .Content() [ SNew(SImage) .Image(FEditorTutorialStyle::Get().GetBrush("Tutorials.Back")) .ColorAndOpacity(this, &STutorialNavigation::GetBackButtonColor) ] ] +SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() [ SNew(SButton) .OnClicked(this, &STutorialNavigation::OnHomeButtonClicked) .IsEnabled(InArgs._IsHomeEnabled) .ButtonStyle(&FEditorTutorialStyle::Get().GetWidgetStyle<FButtonStyle>("Tutorials.Content.Button")) .Content() [ SNew(SImage) .Image(FEditorTutorialStyle::Get().GetBrush("Tutorials.Home")) .ColorAndOpacity(this, &STutorialNavigation::GetHomeButtonColor) ] ] +SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() [ SNew(SButton) .OnClicked(this, &STutorialNavigation::OnNextButtonClicked) .IsEnabled(InArgs._IsNextEnabled) .ButtonStyle(&FEditorTutorialStyle::Get().GetWidgetStyle<FButtonStyle>("Tutorials.Content.Button")) .Content() [ SNew(SImage) .Image(FEditorTutorialStyle::Get().GetBrush("Tutorials.Next")) .ColorAndOpacity(this, &STutorialNavigation::GetNextButtonColor) ] ] ] +SVerticalBox::Slot() .AutoHeight() .MaxHeight(4.0f) .Padding(0.0f, 2.0f) [ SNew(SProgressBar) .Percent(this, &STutorialNavigation::GetPercentComplete) ] ] ]
```

<a id="sym-172565"></a>

## STutorialNavigation::OnBackButtonClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialNavigation.cpp, строка 92 · function

```
FReply STutorialNavigation::OnBackButtonClicked()
```

AST · строки 92–96

```
94 Вызывает OnBackClicked.ExecuteIfBound()
95 Возвращает FReply::Handled()
```

<a id="sym-172566"></a>

## STutorialNavigation::GetBackButtonColor

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialNavigation.cpp, строка 98 · function

```
FSlateColor STutorialNavigation::GetBackButtonColor() const
```

AST · строки 98–101

```
100 Возвращает IsBackEnabled.Get() ? FLinearColor(0.0f, 0.0f, 0.0f, 1.0f) : FLinearColor(1.0f, 1.0f, 1.0f, 0.25f)
```

<a id="sym-172567"></a>

## STutorialNavigation::OnHomeButtonClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialNavigation.cpp, строка 103 · function

```
FReply STutorialNavigation::OnHomeButtonClicked()
```

AST · строки 103–107

```
105 Вызывает OnHomeClicked.ExecuteIfBound()
106 Возвращает FReply::Handled()
```

<a id="sym-172568"></a>

## STutorialNavigation::GetHomeButtonColor

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialNavigation.cpp, строка 109 · function

```
FSlateColor STutorialNavigation::GetHomeButtonColor() const
```

AST · строки 109–112

```
111 Возвращает IsHomeEnabled.Get() ? FLinearColor(0.0f, 0.0f, 0.0f, 1.0f) : FLinearColor(1.0f, 1.0f, 1.0f, 0.25f)
```

<a id="sym-172569"></a>

## STutorialNavigation::OnNextButtonClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialNavigation.cpp, строка 114 · function

```
FReply STutorialNavigation::OnNextButtonClicked()
```

AST · строки 114–118

```
116 Вызывает OnNextClicked.ExecuteIfBound()
117 Возвращает FReply::Handled()
```

<a id="sym-172570"></a>

## STutorialNavigation::GetNextButtonColor

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialNavigation.cpp, строка 120 · function

```
FSlateColor STutorialNavigation::GetNextButtonColor() const
```

AST · строки 120–123

```
122 Возвращает IsNextEnabled.Get() ? FLinearColor(0.0f, 0.0f, 0.0f, 1.0f) : FLinearColor(1.0f, 1.0f, 1.0f, 0.25f)
```

<a id="sym-172571"></a>

## STutorialNavigation::GetPercentComplete

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialNavigation.cpp, строка 125 · function

```
TOptional<float> STutorialNavigation::GetPercentComplete() const
```

Возвращает результат OnGetProgress.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает OnGetProgress.Get()
```

<a id="sym-172572"></a>

## STutorialNavigation::SLATE_BEGIN_ARGS

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialNavigation.h, строка 19 · function

```
STutorialNavigation::SLATE_BEGIN_ARGS(STutorialNavigation)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-172573"></a>

## STutorialNavigation::SLATE_ARGUMENT

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialNavigation.h, строка 21 · prototype

```
STutorialNavigation::SLATE_ARGUMENT(FSimpleDelegate,OnBackClicked)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-172574"></a>

## STutorialNavigation::OnBackButtonClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialNavigation.h, строка 36 · prototype

```
FReply STutorialNavigation::OnBackButtonClicked()
```

[Разбор связанной реализации](symbols-0173.md#sym-172565)

Комментарий исходника

```
Handle back button being clicked
```

<a id="sym-172575"></a>

## STutorialNavigation::GetBackButtonColor

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialNavigation.h, строка 39 · prototype

```
FSlateColor STutorialNavigation::GetBackButtonColor() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172566)

Комментарий исходника

```
Handle back button color - used to dim the button when disabled
```

<a id="sym-172576"></a>

## STutorialNavigation::OnHomeButtonClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialNavigation.h, строка 42 · prototype

```
FReply STutorialNavigation::OnHomeButtonClicked()
```

[Разбор связанной реализации](symbols-0173.md#sym-172567)

Комментарий исходника

```
Handle home button being clicked
```

<a id="sym-172577"></a>

## STutorialNavigation::GetHomeButtonColor

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialNavigation.h, строка 45 · prototype

```
FSlateColor STutorialNavigation::GetHomeButtonColor() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172568)

Комментарий исходника

```
Handle home button color - used to dim the button when disabled
```

<a id="sym-172578"></a>

## STutorialNavigation::OnNextButtonClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialNavigation.h, строка 48 · prototype

```
FReply STutorialNavigation::OnNextButtonClicked()
```

[Разбор связанной реализации](symbols-0173.md#sym-172569)

Комментарий исходника

```
Handle next button being clicked
```

<a id="sym-172579"></a>

## STutorialNavigation::GetNextButtonColor

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialNavigation.h, строка 51 · prototype

```
FSlateColor STutorialNavigation::GetNextButtonColor() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172570)

Комментарий исходника

```
Handle next button color - used to dim the button when disabled
```

<a id="sym-172580"></a>

## STutorialNavigation::GetPercentComplete

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialNavigation.h, строка 54 · prototype

```
TOptional<float> STutorialNavigation::GetPercentComplete() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172571)

Комментарий исходника

```
Handle display of the progress bar
```

<a id="sym-172581"></a>

## STutorialOverlay::Construct

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialOverlay.cpp, строка 26 · function

```
void STutorialOverlay::Construct(const FArguments & InArgs,UEditorTutorial * InTutorial,FTutorialStage * const InStage)
```

AST · строки 26–116

```
28 Записывает в ParentWindow значение InArgs._ParentWindow
29 Записывает в bIsStandalone значение InArgs._IsStandalone
30 Записывает в OnClosed значение InArgs._OnClosed
31 Записывает в bHasValidContent значение InStage != nullptr
32 Записывает в OnWidgetWasDrawn значение InArgs._OnWidgetWasDrawn
34 Объявляет — TSharedPtr<SOverlay> Overlay;
36 Операция — ChildSlot [ SAssignNew(Overlay, SOverlay) +SOverlay::Slot() [ SAssignNew(OverlayCanvas, SCanvas) ] ]
45 Если (InStage != nullptr)
48   Если (InArgs._AllowNonWidgetContent && InStage->Content.Type != ETutorialContent::None)
50     Операция — Overlay->AddSlot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STutorialContent, InTutorial, InStage->Content) .OnClosed(InArgs._OnClosed) .OnNextClicked(InArgs._OnNextClicked) .OnHomeClicked(InArgs._OnHomeClicked) .OnBackClicked(InArgs._OnBackClicked) .IsBackEnabled(InArgs._IsBackEnabled) .IsHomeEnabled(InArgs._IsHomeEnabled) .IsNextEnabled(InArgs._IsNextEnabled) .IsStandalone(InArgs._IsStandalone) .WrapTextAt(600.0f) .NextButtonText(InStage->NextButtonText) .BackButtonText(InStage->BackButtonText) ] ]
73   Если (InStage->WidgetContent.Num() > 0)
75     Объявляет — FIntroTutorials& IntroTutorials = FModuleManager::Get().GetModuleChecked<FIntroTutorials>("IntroTutorials");
78     Перебор — for (const FTutorialWidgetContent& WidgetContent : InStage->WidgetContent)
80       Если (WidgetContent.Content.Type != ETutorialContent::None)
82         Объявляет — TSharedPtr<STutorialContent> ContentWidget = SNew(STutorialContent, InTutorial, WidgetContent.Content) .HAlign(WidgetContent.HorizontalAlignment) .VAlign(WidgetContent.VerticalAlignment) .Offset(WidgetContent.Offset) .IsStandalone(bIsStandalone) .OnClosed(InArgs._OnClosed) .OnNextClicked(InArgs._OnNextClicked) .OnHomeClicked(InArgs._OnHomeClicked) .OnBackClicked(InArgs._OnBackClicked) .IsBackEnabled(InArgs._IsBackEnabled) .IsHomeEnabled(InArgs._IsHomeEnabled) .IsNextEnabled(InArgs._IsNextEnabled) .WrapTextAt(WidgetContent.ContentWidth) .Anchor(WidgetContent.WidgetAnchor) .AllowNonWidgetContent(InArgs._AllowNonWidgetContent) .OnWasWidgetDrawn(InArgs._OnWasWidgetDrawn);
100         Вызывает PerformWidgetInteractions(InTutorial, WidgetContent)
102         Операция — OverlayCanvas->AddSlot() .Position(TAttribute<FVector2D>::Create(TAttribute<FVector2D>::FGetter::CreateSP(ContentWidget.Get(), &STutorialContent::GetPosition))) .Size(TAttribute<FVector2D>::Create(TAttribute<FVector2D>::FGetter::CreateSP(ContentWidget.Get(), &STutorialContent::GetSize))) [ ContentWidget.ToSharedRef() ]
109         Вызывает OnPaintNamedWidget.AddSP(ContentWidget.Get(), &STutorialContent::HandlePaintNamedWidget)
110         Вызывает OnResetNamedWidget.AddSP(ContentWidget.Get(), &STutorialContent::HandleResetNamedWidget)
111         Вызывает OnCacheWindowSize.AddSP(ContentWidget.Get(), &STutorialContent::HandleCacheWindowSize)
```

<a id="sym-172582"></a>

## STutorialOverlay::OnPaint

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialOverlay.cpp, строка 118 · function

```
int32 STutorialOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 118–140

```
120 Если (ParentWindow.IsValid())
122   Объявляет — bool bIsPicking = false;
123   Объявляет — FName WidgetNameToHighlight = NAME_None;
124   Объявляет — FIntroTutorials& IntroTutorials = FModuleManager::Get().GetModuleChecked<FIntroTutorials>(IntroTutorialsModuleName);
125   Если (IntroTutorials.OnIsPicking().IsBound())
127     Записывает в bIsPicking значение IntroTutorials.OnIsPicking().Execute(WidgetNameToHighlight)
130   Если (bIsPicking || bHasValidContent)
132     Объявляет — TSharedPtr<SWindow> PinnedWindow = ParentWindow.Pin();
133     Вызывает OnResetNamedWidget.Broadcast()
134     Вызывает OnCacheWindowSize.Broadcast(PinnedWindow->GetWindowGeometryInWindow().GetLocalSize())
135     Записывает в LayerId значение TraverseWidgets(PinnedWindow.ToSharedRef(), PinnedWindow->GetWindowGeometryInWindow(), MyCullingRect, OutDrawElements, LayerId)
139 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-172583"></a>

## STutorialOverlay::TraverseWidgets

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialOverlay.cpp, строка 142 · function

```
int32 STutorialOverlay::TraverseWidgets(TSharedRef<SWidget> InWidget,const FGeometry & InGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 142–184

```
144 Объявляет — bool bIsPicking = false;
145 Объявляет — bool bShouldHighlight = false;
146 Объявляет — bool bShouldDraw = false;
147 Объявляет — FName WidgetNameToHighlight = NAME_None;
148 Объявляет — FIntroTutorials& IntroTutorials = FModuleManager::Get().GetModuleChecked<FIntroTutorials>(IntroTutorialsModuleName);
149 Если (IntroTutorials.OnValidatePickingCandidate().IsBound())
151   Записывает в bIsPicking значение IntroTutorials.OnValidatePickingCandidate().Execute(InWidget,WidgetNameToHighlight,bShouldHighlight)
155 Объявляет — TSharedPtr<FTagMetaData> WidgetMetaData = InWidget->GetMetaData<FTagMetaData>();
156 Объявляет — const FName WidgetTag = (WidgetMetaData.IsValid() && WidgetMetaData->Tag.IsValid()) ? WidgetMetaData->Tag : InWidget->GetTag();
157 Если (WidgetTag != NAME_None || WidgetMetaData.IsValid())
160   Вызывает OnPaintNamedWidget.Broadcast(InWidget, InGeometry)
161   Вызывает OnWidgetWasDrawn.ExecuteIfBound(WidgetTag)
165 Если (bIsPicking == true)
168   Если (WidgetNameToHighlight != NAME_None )
170     Объявляет — const FLinearColor Color = bIsPicking && bShouldHighlight ? FLinearColor::Green : FLinearColor::White;
171     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId++, InGeometry.ToPaintGeometry(), FAppStyle::Get().GetBrush(TEXT("Debug.Border")), ESlateDrawEffect::None, Color)
175 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
176 Вызывает InWidget->ArrangeChildren(InGeometry, ArrangedChildren)
177 Цикл — for(int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num(); ChildIndex++)
179   Объявляет — const FArrangedWidget& ArrangedWidget = ArrangedChildren[ChildIndex];
180   Записывает в LayerId значение TraverseWidgets(ArrangedWidget.Widget, ArrangedWidget.Geometry, MyCullingRect, OutDrawElements, LayerId)
183 Возвращает LayerId
```

<a id="sym-172584"></a>

## STutorialOverlay::PerformWidgetInteractions

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialOverlay.cpp, строка 186 · function

```
void STutorialOverlay::PerformWidgetInteractions(UEditorTutorial * InTutorial,const FTutorialWidgetContent & WidgetContent)
```

AST · строки 186–192

```
189 Вызывает OpenBrowserForWidgetAnchor(InTutorial, WidgetContent)
191 Вызывает FocusOnAnyBlueprintNodes(WidgetContent)
```

<a id="sym-172585"></a>

## STutorialOverlay::OpenBrowserForWidgetAnchor

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialOverlay.cpp, строка 194 · function

```
void STutorialOverlay::OpenBrowserForWidgetAnchor(UEditorTutorial * InTutorial,const FTutorialWidgetContent & WidgetContent)
```

AST · строки 194–250

```
196 Если (!WidgetContent.WidgetAnchor.TabToFocusOrOpen.IsEmpty())
198   Объявляет — IAssetEditorInstance* AssetEditor = nullptr;
201   Если (WidgetContent.WidgetAnchor.OuterName.Len() > 0)
204     Объявляет — int32 Space = WidgetContent.WidgetAnchor.OuterName.Find(TEXT(" "));
205     Объявляет — FString Name = WidgetContent.WidgetAnchor.OuterName.RightChop(Space + 1);
206     Объявляет — TArray<FString> AssetPaths;
207     Вызывает AssetPaths.Add(Name)
208     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorsForAssets(AssetPaths)
209     Объявляет — UObject* Blueprint = FindFirstObject<UObject>(*Name, EFindFirstObjectOptions::EnsureIfAmbiguous);
212     Если (Blueprint != nullptr)
214       Объявляет — IAssetEditorInstance* PotentialAssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(Blueprint, false);
215       Если (PotentialAssetEditor != nullptr)
217         Записывает в AssetEditor значение PotentialAssetEditor
223   Если (AssetEditor == nullptr)
226     Объявляет — UObject* AssetObject = InTutorial->AssetToUse.ResolveObject();
227     Если (AssetObject != nullptr)
229       Объявляет — IAssetEditorInstance* PotentialAssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(AssetObject, false);
230       Если (PotentialAssetEditor != nullptr)
232         Записывает в AssetEditor значение PotentialAssetEditor
238   Если (AssetEditor != nullptr)
240     Вызывает AssetEditor->InvokeTab(FTabId(*WidgetContent.WidgetAnchor.TabToFocusOrOpen))
242   Иначе
245     Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
246     Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
247     Вызывает LevelEditorTabManager->TryInvokeTab(FName(*WidgetContent.WidgetAnchor.TabToFocusOrOpen))
```

<a id="sym-172586"></a>

## STutorialOverlay::FocusOnAnyBlueprintNodes

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialOverlay.cpp, строка 252 · function

```
void STutorialOverlay::FocusOnAnyBlueprintNodes(const FTutorialWidgetContent & WidgetContent)
```

AST · строки 252–311

```
254 Если (WidgetContent.bAutoFocus == false)
256   Завершает вызов без значения
259 Объявляет — const FString Name = WidgetContent.WidgetAnchor.OuterName;
260 Объявляет — const FString ObjectPath = WidgetContent.WidgetAnchor.WrapperIdentifier.ToString();
261 Объявляет — int32 NameIndex;
262 Вызывает Name.FindLastChar(TEXT('.'), NameIndex)
263 Объявляет — FString BlueprintName = Name.RightChop(NameIndex + 1);
264 Объявляет — UBlueprint* Blueprint = FindFirstObject<UBlueprint>(*BlueprintName, EFindFirstObjectOptions::EnsureIfAmbiguous);
266 Если (Blueprint != nullptr)
269   Объявляет — FGuid NodeGuid;
270   Вызывает FGuid::Parse(WidgetContent.WidgetAnchor.GUIDString, NodeGuid)
271   Объявляет — UEdGraphNode* OutNode = NULL;
272   Если (UEdGraphNode* GraphNode = FBlueprintEditorUtils::GetNodeByGUID(Blueprint, NodeGuid))
274     Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(GraphNode, false)
277 Иначе
277   Если ( !ObjectPath.IsEmpty() )
280     Вызывает UE_CLOGF(FPackageName::IsShortPackageName(ObjectPath), LogClass, Warning, "FocusOnAnyBlueprintNodes expects path names for WrapperIdentifier, got short name instead: \"%ls\"", *ObjectPath)
281     Объявляет — UObject* FocusObject = FindObject<UObject>(nullptr, *ObjectPath);
283     Если ( FocusObject == nullptr )
285       Записывает в FocusObject значение LoadObject<UObject>(nullptr, *ObjectPath, nullptr, LOAD_FindIfFail)
288     Объявляет — UObjectRedirector* Redir = dynamic_cast<UObjectRedirector*>(FocusObject);
289     Если (Redir)
291       Записывает в FocusObject значение Redir->DestinationObject
295     Если (!FocusObject)
297       Объявляет — const FString RedirectedObjectName = FLinkerLoad::FindNewPathNameForClass(ObjectPath, false);
298       Если (!RedirectedObjectName.IsEmpty())
300         Записывает в FocusObject значение UClass::TryFindTypeSlow<UClass>(RedirectedObjectName)
304     Если (FocusObject)
306       Объявляет — TArray< UObject* > Objects;
307       Вызывает Objects.Add(FocusObject)
308       Вызывает GEditor->SyncBrowserToObjects(Objects)
```

<a id="sym-172587"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialOverlay.h, строка 20 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPaintNamedWidget,TSharedRef<SWidget>,const FGeometry &)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPaintNamedWidget,TSharedRef<SWidget>,const FGeometry &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-172588"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialOverlay.h, строка 23 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnCacheWindowSize,const FVector2D &)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCacheWindowSize,const FVector2D &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-172589"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialOverlay.h, строка 26 · prototype

```
DECLARE_DELEGATE_OneParam(FOnWidgetWasDrawn,const FName &)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnWidgetWasDrawn,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-172590"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialOverlay.h, строка 27 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnWasWidgetDrawn,const FName &)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnWasWidgetDrawn,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-172591"></a>

## STutorialOverlay::SLATE_BEGIN_ARGS

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialOverlay.h, строка 35 · function

```
STutorialOverlay::SLATE_BEGIN_ARGS(STutorialOverlay)
```

Выполняет присваивание _Visibility из EVisibility::SelfHitTestInvisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-172592"></a>

## STutorialOverlay::SLATE_ARGUMENT

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialOverlay.h, строка 41 · prototype

```
STutorialOverlay::SLATE_ARGUMENT(TWeakPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The window this content is displayed over
```

<a id="sym-172593"></a>

## STutorialOverlay::OnPaint

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialOverlay.h, строка 68 · prototype

```
int32 STutorialOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172582)

Комментарий исходника

```
SWidget implementation
```

<a id="sym-172594"></a>

## STutorialOverlay::TraverseWidgets

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialOverlay.h, строка 72 · prototype

```
int32 STutorialOverlay::TraverseWidgets(TSharedRef<SWidget> InWidget,const FGeometry & InGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172583)

Комментарий исходника

```
Recursive function used to re-generate widget geometry and forward the geometry of named widgets onto their respective content
```

<a id="sym-172595"></a>

## STutorialOverlay::OpenBrowserForWidgetAnchor

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialOverlay.h, строка 75 · prototype

```
void STutorialOverlay::OpenBrowserForWidgetAnchor(UEditorTutorial * InTutorial,const FTutorialWidgetContent & WidgetContent)
```

[Разбор связанной реализации](symbols-0173.md#sym-172585)

Комментарий исходника

```
Opens the browser that the given widget requires if it is not already.
```

<a id="sym-172596"></a>

## STutorialOverlay::FocusOnAnyBlueprintNodes

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialOverlay.h, строка 78 · prototype

```
void STutorialOverlay::FocusOnAnyBlueprintNodes(const FTutorialWidgetContent & WidgetContent)
```

[Разбор связанной реализации](symbols-0173.md#sym-172586)

Комментарий исходника

```
Focus on the blueprint node if an anchor widget references one
```

<a id="sym-172597"></a>

## STutorialOverlay::PerformWidgetInteractions

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialOverlay.h, строка 81 · prototype

```
void STutorialOverlay::PerformWidgetInteractions(UEditorTutorial * InTutorial,const FTutorialWidgetContent & WidgetContent)
```

[Разбор связанной реализации](symbols-0173.md#sym-172584)

Комментарий исходника

```
Do any interaction stuff for a widget - open browser, scroll to node etc
```

<a id="sym-172598"></a>

## STutorialRoot::Construct

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.cpp, строка 25 · function

```
void STutorialRoot::Construct(const FArguments & InArgs)
```

AST · строки 25–35

```
27 Записывает в CurrentTutorial значение nullptr
28 Записывает в CurrentTutorialStage значение 0
29 Записывает в CurrentTutorialStartTime значение FPlatformTime::Seconds()
31 Операция — ChildSlot [ SNullWidget::NullWidget ]
```

<a id="sym-172599"></a>

## STutorialRoot::AttachWidget

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.cpp, строка 37 · function

```
void STutorialRoot::AttachWidget(TSharedPtr<SWidget> Widget)
```

AST · строки 37–42

```
40 Вызывает checkSlow(ChildSlot.GetWidget() == SNullWidget::NullWidget)
41 Вызывает ChildSlot.AttachWidget(Widget.ToSharedRef())
```

<a id="sym-172600"></a>

## STutorialRoot::DetachWidget

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.cpp, строка 44 · function

```
void STutorialRoot::DetachWidget()
```

Передаёт управление ChildSlot.DetachWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает ChildSlot.DetachWidget()
```

<a id="sym-172601"></a>

## STutorialRoot::MaybeAddOverlay

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.cpp, строка 49 · function

```
void STutorialRoot::MaybeAddOverlay(TSharedRef<SWindow> InWindow)
```

AST · строки 49–90

```
51 Если (InWindow->HasOverlay())
54   Объявляет — TWeakPtr<SEditorTutorials>* FoundWidget = TutorialWidgets.Find(InWindow);
55   Если (FoundWidget == nullptr)
57     Объявляет — TSharedPtr<SEditorTutorials> TutorialWidget = nullptr;
58     Операция — InWindow->AddOverlaySlot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SAssignNew(TutorialWidget, SEditorTutorials) .ParentWindow(InWindow) .OnNextClicked(FOnNextClicked::CreateSP(this, &STutorialRoot::HandleNextClicked)) .OnBackClicked(FSimpleDelegate::CreateSP(this, &STutorialRoot::HandleBackClicked)) .OnHomeClicked(FSimpleDelegate::CreateSP(this, &STutorialRoot::HandleHomeClicked)) .OnCloseClicked(FSimpleDelegate::CreateSP(this, &STutorialRoot::HandleCloseClicked)) .OnGetCurrentTutorial(FOnGetCurrentTutorial::CreateSP(this, &STutorialRoot::HandleGetCurrentTutorial)) .OnGetCurrentTutorialStage(FOnGetCurrentTutorialStage::CreateSP(this, &STutorialRoot::HandleGetCurrentTutorialStage)) .OnLaunchTutorial(FOnLaunchTutorial::CreateSP(this, &STutorialRoot::LaunchTutorial)) .OnWasWidgetDrawn(FOnWasWidgetDrawn::CreateSP(this, &STutorialRoot::WasWidgetDrawn)) .OnWidgetWasDrawn(FOnWidgetWasDrawn::CreateSP(this, &STutorialRoot::WidgetWasDrawn)) ] ]
79     Записывает в FoundWidget значение &TutorialWidgets.Add(InWindow, TutorialWidget)
81     Вызывает FoundWidget->Pin()->RebuildCurrentContent()
85 Объявляет — TArray<TSharedRef<SWindow>> ChildWindows = InWindow->GetChildWindows();
86 Перебор — for(auto& ChildWindow : ChildWindows)
88   Вызывает MaybeAddOverlay(ChildWindow)
```

<a id="sym-172602"></a>

## STutorialRoot::Tick

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.cpp, строка 92 · function

```
void STutorialRoot::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 92–104

```
94 Объявляет — TArray<TSharedRef<SWindow>> Windows = FSlateApplication::Get().GetInteractiveTopLevelWindows();
95 Перебор — for(auto& Window : Windows)
97   Вызывает MaybeAddOverlay(Window)
101 Вызывает PreviouslyDrawnWidgets.Empty(PreviouslyDrawnWidgets.Max())
102 Вызывает PreviouslyDrawnWidgets.Append(MoveTemp(DrawnWidgets))
103 Вызывает DrawnWidgets.Empty(DrawnWidgets.Max())
```

<a id="sym-172603"></a>

## STutorialRoot::LaunchTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.cpp, строка 106 · function

```
void STutorialRoot::LaunchTutorial(UEditorTutorial * InTutorial,IIntroTutorials::ETutorialStartType InStartType,TWeakPtr<SWindow> InNavigationWindow,FSimpleDelegate InOnTutorialClosed,FSimpleDelegate InOnTutorialExited)
```

AST · строки 106–187

```
108 Если (InTutorial != nullptr)
110   Записывает в CurrentTutorial значение InTutorial
113   Если (GetDefault<UTutorialStateSettings>()->HaveCompletedTutorial(CurrentTutorial) && (InStartType == IIntroTutorials::ETutorialStartType::TST_CONTINUE))
115     Записывает в InStartType значение IIntroTutorials::ETutorialStartType::TST_RESTART
118   Объявляет — bool bHaveSeenTutorial = false;
119   Выбор ветви — switch (InStartType)
121     Ветка IIntroTutorials::ETutorialStartType::TST_RESTART
122       Записывает в CurrentTutorialStage значение 0
123       Выходит из ближайшего цикла или switch — break;
124     Ветка IIntroTutorials::ETutorialStartType::TST_LASTSTAGE
125       Записывает в CurrentTutorialStage значение FMath::Max(0, (CurrentTutorial->Stages.Num() - 1))
126       Выходит из ближайшего цикла или switch — break;
127     Ветка default
128     Ветка IIntroTutorials::ETutorialStartType::TST_CONTINUE
129       Записывает в CurrentTutorialStage значение GetDefault<UTutorialStateSettings>()->GetProgress(CurrentTutorial, bHaveSeenTutorial)
130       Выходит из ближайшего цикла или switch — break;
134   Если (InTutorial->AssetToUse.IsValid())
136     Объявляет — TArray<FString> AssetPaths;
137     Вызывает AssetPaths.Add(InTutorial->AssetToUse.ToString())
138     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorsForAssets(AssetPaths)
140     Объявляет — UObject* Asset = InTutorial->AssetToUse.ResolveObject();
141     Если (Asset != nullptr)
143       Объявляет — TSharedPtr<IToolkit> Toolkit = FToolkitManager::Get().FindEditorForAsset( Asset );
144       Если (Toolkit.IsValid())
146         Записывает в InNavigationWindow значение FSlateApplication::Get().FindWidgetWindow(Toolkit->GetToolkitHost()->GetParentWidget())
149         Если (InNavigationWindow.IsValid())
151           Вызывает MaybeAddOverlay(InNavigationWindow.Pin().ToSharedRef())
157   Записывает в CurrentTutorialStartTime значение FPlatformTime::Seconds()
160   Перебор — for(auto& TutorialWidget : TutorialWidgets)
162     Если (TutorialWidget.Value.IsValid())
164       Объявляет — bool bIsNavigationWindow = false;
165       Если (!InNavigationWindow.IsValid())
167         Записывает в bIsNavigationWindow значение TutorialWidget.Value.Pin()->IsNavigationVisible()
169       Иначе
171         Записывает в bIsNavigationWindow значение (TutorialWidget.Value.Pin()->GetParentWindow() == InNavigationWindow.Pin())
173       Вызывает TutorialWidget.Value.Pin()->LaunchTutorial(bIsNavigationWindow, InOnTutorialClosed, InOnTutorialExited)
177   Если (CurrentTutorial != nullptr)
179     Вызывает CurrentTutorial->HandleTutorialLaunched()
182   Если (CurrentTutorial != nullptr && CurrentTutorialStage < CurrentTutorial->Stages.Num())
184     Вызывает CurrentTutorial->HandleTutorialStageStarted(CurrentTutorial->Stages[CurrentTutorialStage].Name)
```

<a id="sym-172604"></a>

## STutorialRoot::CloseAllTutorialContent

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.cpp, строка 189 · function

```
void STutorialRoot::CloseAllTutorialContent()
```

AST · строки 189–198

```
191 Перебор — for (auto& TutorialWidget : TutorialWidgets)
193   Если (TutorialWidget.Value.IsValid())
195     Вызывает TutorialWidget.Value.Pin()->HideContent()
```

<a id="sym-172605"></a>

## STutorialRoot::HandleNextClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.cpp, строка 200 · function

```
void STutorialRoot::HandleNextClicked(TWeakPtr<SWindow> InNavigationWindow)
```

Передаёт управление GoToNextStage с аргументами InNavigationWindow. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает GoToNextStage(InNavigationWindow)
```

<a id="sym-172606"></a>

## STutorialRoot::HandleBackClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.cpp, строка 205 · function

```
void STutorialRoot::HandleBackClicked()
```

AST · строки 205–226

```
207 Если ( FEngineAnalytics::IsAvailable() && CurrentTutorial != nullptr)
209   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
210   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Context.Tutorial"), FIntroTutorials::AnalyticsEventNameFromTutorial(CurrentTutorial)))
211   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Context.StageIndex"), CurrentTutorialStage))
213   Вызывает FEngineAnalytics::GetProvider().RecordEvent( TEXT("Rocket.Tutorials.ClickedBackButton"), EventAttributes )
216 Вызывает GoToPreviousStage()
218 Перебор — for(auto& TutorialWidget : TutorialWidgets)
220   Если (TutorialWidget.Value.IsValid())
222     Объявляет — TSharedPtr<SEditorTutorials> PinnedTutorialWidget = TutorialWidget.Value.Pin();
223     Вызывает PinnedTutorialWidget->RebuildCurrentContent()
```

<a id="sym-172607"></a>

## STutorialRoot::HandleHomeClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.cpp, строка 228 · function

```
void STutorialRoot::HandleHomeClicked()
```

AST · строки 228–264

```
230 Если (CurrentTutorial != nullptr)
232   Вызывает CurrentTutorial->HandleTutorialClosed()
233   Вызывает GetMutableDefault<UTutorialStateSettings>()->RecordProgress(CurrentTutorial, CurrentTutorialStage)
234   Вызывает GetMutableDefault<UTutorialStateSettings>()->SaveProgress()
238 Если ( FEngineAnalytics::IsAvailable() && CurrentTutorial != nullptr && CurrentTutorialStage < CurrentTutorial->Stages.Num() )
240   Объявляет — FString const CurrentExcerptTitle = CurrentTutorial->Stages[CurrentTutorialStage].Name.ToString();
241   Объявляет — int32 const CurrentExcerptIndex = CurrentTutorialStage;
242   Объявляет — float const CurrentPageElapsedTime = (float)(FPlatformTime::Seconds() - CurrentTutorialStartTime);
244   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
245   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("LastStageIndex"), CurrentExcerptIndex))
246   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("LastStageTitle"), CurrentExcerptTitle))
247   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("TimeSpentInTutorial"), CurrentPageElapsedTime))
248   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("TutorialAsset"), FIntroTutorials::AnalyticsEventNameFromTutorial(CurrentTutorial)))
250   Вызывает FEngineAnalytics::GetProvider().RecordEvent( TEXT("Rocket.Tutorials.Home"), EventAttributes )
253 Записывает в CurrentTutorial значение nullptr
254 Записывает в CurrentTutorialStage значение 0
256 Перебор — for(auto& TutorialWidget : TutorialWidgets)
258   Если (TutorialWidget.Value.IsValid())
260     Объявляет — TSharedPtr<SEditorTutorials> PinnedTutorialWidget = TutorialWidget.Value.Pin();
261     Вызывает PinnedTutorialWidget->RebuildCurrentContent()
```

<a id="sym-172608"></a>

## STutorialRoot::HandleGetCurrentTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.cpp, строка 266 · function

```
UEditorTutorial * STutorialRoot::HandleGetCurrentTutorial()
```

AST · строки 266–269

```
268 Возвращает CurrentTutorial
```

<a id="sym-172609"></a>

## STutorialRoot::HandleGetCurrentTutorialStage

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.cpp, строка 271 · function

```
int32 STutorialRoot::HandleGetCurrentTutorialStage()
```

AST · строки 271–274

```
273 Возвращает CurrentTutorialStage
```

<a id="sym-172610"></a>

## STutorialRoot::AddReferencedObjects

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.cpp, строка 276 · function

```
void STutorialRoot::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 276–282

```
278 Если (CurrentTutorial != nullptr)
280   Вызывает Collector.AddReferencedObject(CurrentTutorial)
```

<a id="sym-172611"></a>

## STutorialRoot::GoToPreviousStage

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.cpp, строка 284 · function

```
void STutorialRoot::GoToPreviousStage()
```

AST · строки 284–348

```
286 Если (CurrentTutorial != nullptr)
288   Объявляет — UEditorTutorial* OldTutorial = CurrentTutorial;
289   Объявляет — int32 OldTutorialStage = CurrentTutorialStage;
290   Если (CurrentTutorialStage < CurrentTutorial->Stages.Num())
292     Вызывает CurrentTutorial->HandleTutorialStageEnded(CurrentTutorial->Stages[CurrentTutorialStage].Name)
295   Объявляет — FString PlatformName = UGameplayStatics::GetPlatformName();
296   Цикл — for (--CurrentTutorialStage; CurrentTutorialStage >= 0; --CurrentTutorialStage)
298     Объявляет — bool bPlatformFoundInList = false;
299     Перебор — for (FString PlatformToTest : CurrentTutorial->Stages[CurrentTutorialStage].PlatformsToTest)
301       Если (!PlatformName.Compare(PlatformToTest, ESearchCase::IgnoreCase))
303         Записывает в bPlatformFoundInList значение true
304         Выходит из ближайшего цикла или switch — break;
307     Если (bPlatformFoundInList != CurrentTutorial->Stages[CurrentTutorialStage].bInvertPlatformTest)
310       Переходит к следующей итерации — continue;
313     Вызывает GetMutableDefault<UTutorialStateSettings>()->RecordProgress(CurrentTutorial, CurrentTutorialStage)
314     Выходит из ближайшего цикла или switch — break;
316   Если (CurrentTutorialStage < 0)
319     Записывает в CurrentTutorialStage значение 0
320     Если (FName(*CurrentTutorial->PreviousTutorial.ToString()) != NAME_None)
322       Объявляет — TSubclassOf<UEditorTutorial> PreviousTutorialClass = LoadClass<UEditorTutorial>(NULL, *CurrentTutorial->PreviousTutorial.ToString(), NULL, LOAD_None, NULL);
323       Если (PreviousTutorialClass != nullptr)
325         Вызывает LaunchTutorial(PreviousTutorialClass->GetDefaultObject<UEditorTutorial>(), IIntroTutorials::ETutorialStartType::TST_LASTSTAGE, nullptr, FSimpleDelegate(), FSimpleDelegate())
327       Иначе
329         Вызывает FSlateNotificationManager::Get().AddNotification(FNotificationInfo(FText::Format(LOCTEXT("PreviousTutorialNotFound", "Could not start previous tutorial {0}"), FText::FromString(CurrentTutorial->PreviousTutorial.ToString()))))
334   Если (CurrentTutorial != nullptr && CurrentTutorialStage < CurrentTutorial->Stages.Num() && (CurrentTutorial != OldTutorial || CurrentTutorialStage != OldTutorialStage))
336     Вызывает CurrentTutorial->HandleTutorialStageStarted(CurrentTutorial->Stages[CurrentTutorialStage].Name)
340 Перебор — for (auto& TutorialWidget : TutorialWidgets)
342   Если (TutorialWidget.Value.IsValid())
344     Объявляет — TSharedPtr<SEditorTutorials> PinnedTutorialWidget = TutorialWidget.Value.Pin();
345     Вызывает PinnedTutorialWidget->RebuildCurrentContent()
```

<a id="sym-172612"></a>

## STutorialRoot::GoToNextStage

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.cpp, строка 350 · function

```
void STutorialRoot::GoToNextStage(TWeakPtr<SWindow> InNavigationWindow)
```

AST · строки 350–414

```
352 Если (CurrentTutorial != nullptr)
354   Объявляет — UEditorTutorial* OldTutorial = CurrentTutorial;
355   Объявляет — int32 OldTutorialStage = CurrentTutorialStage;
356   Если (CurrentTutorialStage < CurrentTutorial->Stages.Num())
358     Вызывает CurrentTutorial->HandleTutorialStageEnded(CurrentTutorial->Stages[CurrentTutorialStage].Name)
361   Объявляет — FString PlatformName = UGameplayStatics::GetPlatformName();
362   Цикл — for (++CurrentTutorialStage; CurrentTutorialStage < CurrentTutorial->Stages.Num(); ++CurrentTutorialStage)
364     Объявляет — bool bPlatformFoundInList = false;
365     Перебор — for (FString PlatformToTest : CurrentTutorial->Stages[CurrentTutorialStage].PlatformsToTest)
367       Если (!PlatformName.Compare(PlatformToTest, ESearchCase::IgnoreCase))
369         Записывает в bPlatformFoundInList значение true
370         Выходит из ближайшего цикла или switch — break;
373     Если (bPlatformFoundInList != CurrentTutorial->Stages[CurrentTutorialStage].bInvertPlatformTest)
376       Переходит к следующей итерации — continue;
379     Вызывает GetMutableDefault<UTutorialStateSettings>()->RecordProgress(CurrentTutorial, CurrentTutorialStage)
380     Выходит из ближайшего цикла или switch — break;
382   Если (CurrentTutorialStage >= CurrentTutorial->Stages.Num())
385     Записывает в CurrentTutorialStage значение CurrentTutorial->Stages.Num() - 1
386     Если (FName(*CurrentTutorial->NextTutorial.ToString()) != NAME_None)
388       Объявляет — TSubclassOf<UEditorTutorial> NextTutorialClass = LoadClass<UEditorTutorial>(NULL, *CurrentTutorial->NextTutorial.ToString(), NULL, LOAD_None, NULL);
389       Если (NextTutorialClass != nullptr)
391         Вызывает LaunchTutorial(NextTutorialClass->GetDefaultObject<UEditorTutorial>(), IIntroTutorials::ETutorialStartType::TST_RESTART, InNavigationWindow, FSimpleDelegate(), FSimpleDelegate())
393       Иначе
395         Вызывает FSlateNotificationManager::Get().AddNotification(FNotificationInfo(FText::Format(LOCTEXT("NextTutorialNotFound", "Could not start next tutorial {0}"), FText::FromString(CurrentTutorial->NextTutorial.ToString()))))
400   Если (CurrentTutorial != nullptr && CurrentTutorialStage < CurrentTutorial->Stages.Num() && (CurrentTutorial != OldTutorial || CurrentTutorialStage != OldTutorialStage))
402     Вызывает CurrentTutorial->HandleTutorialStageStarted(CurrentTutorial->Stages[CurrentTutorialStage].Name)
406 Перебор — for(auto& TutorialWidget : TutorialWidgets)
408   Если (TutorialWidget.Value.IsValid())
410     Объявляет — TSharedPtr<SEditorTutorials> PinnedTutorialWidget = TutorialWidget.Value.Pin();
411     Вызывает PinnedTutorialWidget->RebuildCurrentContent()
```

<a id="sym-172613"></a>

## STutorialRoot::HandleCloseClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.cpp, строка 416 · function

```
void STutorialRoot::HandleCloseClicked()
```

AST · строки 416–454

```
418 Если (CurrentTutorial != nullptr)
420   Вызывает CurrentTutorial->HandleTutorialClosed()
422   Объявляет — bool bHaveSeenTutorial = false;
423   Записывает в CurrentTutorialStage значение GetDefault<UTutorialStateSettings>()->GetProgress(CurrentTutorial, bHaveSeenTutorial)
424   Вызывает GetMutableDefault<UTutorialStateSettings>()->RecordProgress(CurrentTutorial, CurrentTutorialStage)
425   Вызывает GetMutableDefault<UTutorialStateSettings>()->SaveProgress()
429 Если ( FEngineAnalytics::IsAvailable() && CurrentTutorial != nullptr && CurrentTutorialStage < CurrentTutorial->Stages.Num() )
431   Объявляет — UEditorTutorial* AttractTutorial = nullptr;
432   Объявляет — UEditorTutorial* LaunchTutorial = nullptr;
433   Объявляет — FString BrowserFilter;
434   Вызывает GetDefault<UEditorTutorialSettings>()->FindTutorialInfoForContext(TEXT("LevelEditor"), AttractTutorial, LaunchTutorial, BrowserFilter)
437   Объявляет — bool const bClosedInitialAttract = (CurrentTutorial == AttractTutorial);
439   Объявляет — FString const CurrentExcerptTitle = bClosedInitialAttract ? TEXT("InitialAttract") : CurrentTutorial->Stages[CurrentTutorialStage].Name.ToString();
440   Объявляет — int32 const CurrentExcerptIndex = bClosedInitialAttract ? -1 : CurrentTutorialStage;
441   Объявляет — float const CurrentPageElapsedTime = bClosedInitialAttract ? 0.f : (float)(FPlatformTime::Seconds() - CurrentTutorialStartTime);
443   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
444   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("LastStageIndex"), CurrentExcerptIndex))
445   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("LastStageTitle"), CurrentExcerptTitle))
446   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("TimeSpentInTutorial"), CurrentPageElapsedTime))
447   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("TutorialAsset"), FIntroTutorials::AnalyticsEventNameFromTutorial(CurrentTutorial)))
449   Вызывает FEngineAnalytics::GetProvider().RecordEvent( TEXT("Rocket.Tutorials.Closed"), EventAttributes )
453 Записывает в CurrentTutorial значение nullptr
```

<a id="sym-172614"></a>

## STutorialRoot::WasWidgetDrawn

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.cpp, строка 456 · function

```
bool STutorialRoot::WasWidgetDrawn(const FName & InName) const
```

AST · строки 456–467

```
458 Перебор — for(const auto& WidgetName : PreviouslyDrawnWidgets)
460   Если (InName == WidgetName)
462     Возвращает true
466 Возвращает false
```

<a id="sym-172615"></a>

## STutorialRoot::WidgetWasDrawn

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.cpp, строка 469 · function

```
void STutorialRoot::WidgetWasDrawn(const FName & InName)
```

Передаёт управление DrawnWidgets.Add с аргументами InName. Сам вызов записан как отдельная инструкция.

AST · строки 469–472

```
471 Вызывает DrawnWidgets.Add(InName)
```

<a id="sym-172616"></a>

## STutorialRoot::SLATE_BEGIN_ARGS

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.h, строка 23 · function

```
STutorialRoot::SLATE_BEGIN_ARGS(STutorialRoot)
```

Выполняет присваивание _Visibility из EVisibility::HitTestInvisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–26

```
25 Записывает в _Visibility значение EVisibility::HitTestInvisible
```

<a id="sym-172617"></a>

## STutorialRoot::SLATE_END_ARGS

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.h, строка 28 · prototype

```
STutorialRoot::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-172618"></a>

## STutorialRoot::Tick

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.h, строка 33 · prototype

```
void STutorialRoot::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0173.md#sym-172602)

Комментарий исходника

```
SWidget implementation
```

<a id="sym-172619"></a>

## STutorialRoot::AddReferencedObjects

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.h, строка 36 · prototype

```
void STutorialRoot::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0173.md#sym-172610)

Комментарий исходника

```
FGCObject implementation
```

<a id="sym-172620"></a>

## STutorialRoot::GetReferencerName

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.h, строка 37 · function

```
FString STutorialRoot::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "STutorialRoot". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает TEXT("STutorialRoot")
```

<a id="sym-172621"></a>

## STutorialRoot::LaunchTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.h, строка 43 · prototype

```
void STutorialRoot::LaunchTutorial(UEditorTutorial * InTutorial,IIntroTutorials::ETutorialStartType InStartType,TWeakPtr<SWindow> InNavigationWindow,FSimpleDelegate InOnTutorialClosed,FSimpleDelegate InOnTutorialExited)
```

[Разбор связанной реализации](symbols-0173.md#sym-172603)

Комментарий исходника

```
Launch the specified tutorial from the specified window
```

<a id="sym-172622"></a>

## STutorialRoot::CloseAllTutorialContent

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.h, строка 46 · prototype

```
void STutorialRoot::CloseAllTutorialContent()
```

[Разбор связанной реализации](symbols-0173.md#sym-172604)

Комментарий исходника

```
Close all tutorial content
```

<a id="sym-172623"></a>

## STutorialRoot::ReloadTutorials

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.h, строка 49 · prototype

```
void STutorialRoot::ReloadTutorials()
```

Комментарий исходника

```
Reload tutorials that we know about
```

<a id="sym-172624"></a>

## STutorialRoot::GoToPreviousStage

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.h, строка 52 · prototype

```
void STutorialRoot::GoToPreviousStage()
```

[Разбор связанной реализации](symbols-0173.md#sym-172611)

Комментарий исходника

```
Got to the previous stage in the current tutorial
```

<a id="sym-172625"></a>

## STutorialRoot::GoToNextStage

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.h, строка 55 · prototype

```
void STutorialRoot::GoToNextStage(TWeakPtr<SWindow> InNavigationWindow)
```

[Разбор связанной реализации](symbols-0173.md#sym-172612)

Комментарий исходника

```
Got to the next stage in the current tutorial
```

<a id="sym-172626"></a>

## STutorialRoot::WasWidgetDrawn

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.h, строка 58 · prototype

```
bool STutorialRoot::WasWidgetDrawn(const FName & InName) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172614)

Комментарий исходника

```
Has this named widget been raw anywhere this frame?
```

<a id="sym-172627"></a>

## STutorialRoot::WidgetWasDrawn

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.h, строка 61 · prototype

```
void STutorialRoot::WidgetWasDrawn(const FName & InName)
```

[Разбор связанной реализации](symbols-0173.md#sym-172615)

Комментарий исходника

```
Register that this widget was drawn this frame
```

<a id="sym-172628"></a>

## STutorialRoot::AttachWidget

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.h, строка 64 · prototype

```
void STutorialRoot::AttachWidget(TSharedPtr<SWidget> Widget)
```

[Разбор связанной реализации](symbols-0173.md#sym-172599)

Комментарий исходника

```
This is currently used for the "loading" widget
```

<a id="sym-172629"></a>

## STutorialRoot::DetachWidget

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.h, строка 67 · prototype

```
void STutorialRoot::DetachWidget()
```

[Разбор связанной реализации](symbols-0173.md#sym-172600)

Комментарий исходника

```
This is currently used for the "loading" widget
```

<a id="sym-172630"></a>

## STutorialRoot::HandleNextClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.h, строка 71 · prototype

```
void STutorialRoot::HandleNextClicked(TWeakPtr<SWindow> InNavigationWindow)
```

[Разбор связанной реализации](symbols-0173.md#sym-172605)

Комментарий исходника

```
Handle when the next button is clicked
```

<a id="sym-172631"></a>

## STutorialRoot::HandleBackClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.h, строка 74 · prototype

```
void STutorialRoot::HandleBackClicked()
```

[Разбор связанной реализации](symbols-0173.md#sym-172606)

Комментарий исходника

```
Handle when the back button is clicked
```

<a id="sym-172632"></a>

## STutorialRoot::HandleHomeClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.h, строка 77 · prototype

```
void STutorialRoot::HandleHomeClicked()
```

[Разбор связанной реализации](symbols-0173.md#sym-172607)

Комментарий исходника

```
Handle when the home button is clickeds
```

<a id="sym-172633"></a>

## STutorialRoot::HandleCloseClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.h, строка 80 · prototype

```
void STutorialRoot::HandleCloseClicked()
```

[Разбор связанной реализации](symbols-0173.md#sym-172613)

Комментарий исходника

```
Handle when the close button is clicked
```

<a id="sym-172634"></a>

## STutorialRoot::HandleGetCurrentTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.h, строка 83 · prototype

```
UEditorTutorial * STutorialRoot::HandleGetCurrentTutorial()
```

[Разбор связанной реализации](symbols-0173.md#sym-172608)

Комментарий исходника

```
Handle retrieving the current tutorial
```

<a id="sym-172635"></a>

## STutorialRoot::HandleGetCurrentTutorialStage

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.h, строка 86 · prototype

```
int32 STutorialRoot::HandleGetCurrentTutorialStage()
```

[Разбор связанной реализации](symbols-0173.md#sym-172609)

Комментарий исходника

```
Handle retrieving the current tutorial stage
```

<a id="sym-172636"></a>

## STutorialRoot::MaybeAddOverlay

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialRoot.h, строка 89 · prototype

```
void STutorialRoot::MaybeAddOverlay(TSharedRef<SWindow> InWindow)
```

[Разбор связанной реализации](symbols-0173.md#sym-172601)

Комментарий исходника

```
Function called on Tick() to check active windows for whether they need an overlay adding
```

<a id="sym-172637"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 36 · prototype

```
DECLARE_DELEGATE_OneParam(FOnCategorySelected,const FString &)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCategorySelected,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-172638"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 38 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTutorials,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-172639"></a>

## FTutorialListEntry_Category::FTutorialListEntry_Category

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 50 · function

```
FTutorialListEntry_Category::FTutorialListEntry_Category(FOnCategorySelected InOnCategorySelected)
```

AST · строки 50–53

```
51 Инициализирует — : OnCategorySelected(InOnCategorySelected) , SlateBrush(nullptr)
53 Пустое тело функции.
```

<a id="sym-172640"></a>

## FTutorialListEntry_Category::FTutorialListEntry_Category

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 55 · function

```
FTutorialListEntry_Category::FTutorialListEntry_Category(const FTutorialCategory & InCategory,FOnCategorySelected InOnCategorySelected,const TAttribute<FText> & InHighlightText)
```

AST · строки 55–97

```
56 Инициализирует — : Category(InCategory) , OnCategorySelected(InOnCategorySelected) , HighlightText(InHighlightText) , SlateBrush(nullptr)
61 Если (!Category.Identifier.IsEmpty())
63   Объявляет — int32 Index = INDEX_NONE;
64   Если (Category.Identifier.FindLastChar(TEXT('.'), Index))
66     Записывает в CategoryName значение Category.Identifier.RightChop(Index + 1)
68   Иначе
70     Записывает в CategoryName значение Category.Identifier
74 Если (Category.Texture.IsValid())
76   Объявляет — UTexture2D* Texture = LoadObject<UTexture2D>(nullptr, *Category.Texture.ToString());
77   Если (Texture != nullptr)
79     Объявляет — FIntPoint TextureSize = Texture->GetImportedSize();
80     Записывает в DynamicBrush значение FDeferredCleanupSlateBrush::CreateBrush(Texture, FVector2D((float)TextureSize.X, (float)TextureSize.Y))
81     Записывает в SlateBrush значение DynamicBrush->GetSlateBrush()
85 Если (SlateBrush == nullptr)
87   Если (Category.Icon.Len() > 0)
89     Записывает в SlateBrush значение FAppStyle::Get().GetBrush(FName(*Category.Icon))
93 Если (SlateBrush == nullptr)
95   Записывает в SlateBrush значение FEditorTutorialStyle::Get().GetBrush("Tutorials.Browser.DefaultTutorialIcon")
```

<a id="sym-172641"></a>

## FTutorialListEntry_Category::~FTutorialListEntry_Category

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 99 · function

```
FTutorialListEntry_Category::~FTutorialListEntry_Category()
```

AST · строки 99–101

```
100 Пустое тело функции.
```

<a id="sym-172642"></a>

## FTutorialListEntry_Category::OnGenerateTutorialRow

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 103 · function

```
TSharedRef<ITableRow> FTutorialListEntry_Category::OnGenerateTutorialRow(const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 103–185

```
105 Возвращает SNew(STableRow<TSharedPtr<ITutorialListEntry>>, OwnerTable) [ SNew(SBox) .Padding(FMargin(0.0f, 2.0f)) [ SNew(SButton) .OnClicked(this, &FTutorialListEntry_Category::OnClicked) .ButtonStyle(&FEditorTutorialStyle::Get().GetWidgetStyle<FButtonStyle>("Tutorials.Browser.Button")) .ForegroundColor(FSlateColor::UseForeground()) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(8.0f) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SBox) .WidthOverride(64.0f) .HeightOverride(64.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(SlateBrush) ] ] + SOverlay::Slot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) [ SNew(SImage) .ToolTipText(LOCTEXT("CompletedCategoryCheckToolTip", "This category has been completed")) .Visibility(this, &FTutorialListEntry_Category::GetCompletedVisibility) .Image(FEditorTutorialStyle::Get().GetBrush("Tutorials.Browser.Completed")) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(GetTitleText()) .TextStyle(&FEditorTutorialStyle::Get().GetWidgetStyle<FTextBlockStyle>("Tutorials.Browser.SummaryHeader")) .HighlightText(HighlightText) .HighlightColor(FEditorTutorialStyle::Get().GetColor("Tutorials.Browser.HighlightTextColor")) .HighlightShape(FAppStyle::Get().GetBrush("TextBlock.HighlightShape")) ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(STextBlock) .AutoWrapText(true) .Text(Category.Description) .TextStyle(&FEditorTutorialStyle::Get().GetWidgetStyle<FTextBlockStyle>("Tutorials.Browser.SummaryText")) .HighlightText(HighlightText) .HighlightColor(FEditorTutorialStyle::Get().GetColor("Tutorials.Browser.HighlightTextColor")) .HighlightShape(FAppStyle::Get().GetBrush("TextBlock.HighlightShape")) ] ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SImage) .Visibility(this, &FTutorialListEntry_Category::OnGetArrowVisibility) .Image(FEditorTutorialStyle::Get().GetBrush("Tutorials.Browser.CategoryArrow")) ] ] ] ]
```

<a id="sym-172643"></a>

## FTutorialListEntry_Category::PassesFilter

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 187 · function

```
bool FTutorialListEntry_Category::PassesFilter(const FString & InCategoryFilter,const FString & InFilter) const
```

AST · строки 187–193

```
189 Объявляет — const FString Title = !Category.Title.IsEmpty() ? Category.Title.ToString() : CategoryName;
190 Объявляет — const bool bPassesFilter = InFilter.IsEmpty() || (Title.Contains(InFilter) || Category.Description.ToString().Contains(InFilter));
191 Объявляет — const bool bPassesCategory = InCategoryFilter.IsEmpty() || Category.Identifier.StartsWith(InCategoryFilter);
192 Возвращает bPassesFilter && bPassesCategory
```

<a id="sym-172644"></a>

## FTutorialListEntry_Category::GetSortOrder

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 195 · function

```
int32 FTutorialListEntry_Category::GetSortOrder() const
```

AST · строки 195–198

```
197 Возвращает Category.SortOrder
```

<a id="sym-172645"></a>

## FTutorialListEntry_Category::GetTitleText

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 200 · function

```
FText FTutorialListEntry_Category::GetTitleText() const
```

AST · строки 200–203

```
202 Возвращает !Category.Title.IsEmpty() ? Category.Title : FText::FromString(CategoryName)
```

<a id="sym-172646"></a>

## FTutorialListEntry_Category::SortAgainst

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 205 · function

```
bool FTutorialListEntry_Category::SortAgainst(TSharedRef<ITutorialListEntry> OtherEntry) const
```

AST · строки 205–208

```
207 Возвращает (GetSortOrder() == OtherEntry->GetSortOrder()) ? (GetTitleText().CompareTo(OtherEntry->GetTitleText()) < 0) : (GetSortOrder() < OtherEntry->GetSortOrder())
```

<a id="sym-172647"></a>

## FTutorialListEntry_Category::AddSubCategory

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 210 · function

```
void FTutorialListEntry_Category::AddSubCategory(TSharedPtr<FTutorialListEntry_Category> InSubCategory)
```

Передаёт управление SubCategories.Add с аргументами InSubCategory. Сам вызов записан как отдельная инструкция.

AST · строки 210–213

```
212 Вызывает SubCategories.Add(InSubCategory)
```

<a id="sym-172648"></a>

## FTutorialListEntry_Category::AddTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 215 · prototype

```
void FTutorialListEntry_Category::AddTutorial(TSharedPtr<FTutorialListEntry_Tutorial> InTutorial)
```

[Разбор связанной реализации](symbols-0173.md#sym-172669)

<a id="sym-172649"></a>

## FTutorialListEntry_Category::OnClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 217 · function

```
FReply FTutorialListEntry_Category::OnClicked() const
```

AST · строки 217–224

```
219 Если (SubCategories.Num() > 0 || Tutorials.Num() > 0)
221   Вызывает OnCategorySelected.ExecuteIfBound(Category.Identifier)
223 Возвращает FReply::Handled()
```

<a id="sym-172650"></a>

## FTutorialListEntry_Category::OnGetArrowVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 226 · function

```
EVisibility FTutorialListEntry_Category::OnGetArrowVisibility() const
```

AST · строки 226–229

```
228 Возвращает (SubCategories.Num() > 0 || Tutorials.Num() > 0) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-172651"></a>

## FTutorialListEntry_Category::GetCompletedVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 231 · function

```
EVisibility FTutorialListEntry_Category::GetCompletedVisibility() const
```

AST · строки 231–248

```
233 Цикл — for (int32 i = 0; i < Tutorials.Num(); ++i)
235   Если (Tutorials[i].IsValid() && (Tutorials[i]->GetCompletedVisibility() != EVisibility::Visible))
237     Возвращает EVisibility::Hidden
240 Цикл — for (int32 i = 0; i < SubCategories.Num(); ++i)
242   Если (SubCategories[i].IsValid() && (SubCategories[i]->GetCompletedVisibility() != EVisibility::Visible))
244     Возвращает EVisibility::Hidden
247 Возвращает EVisibility::Visible
```

<a id="sym-172652"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 279 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnTutorialSelected,UEditorTutorial *,bool)
```

Явное объявление · строки 279–279

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTutorialSelected,UEditorTutorial *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-172653"></a>

## FTutorialListEntry_Tutorial::FTutorialListEntry_Tutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 284 · function

```
FTutorialListEntry_Tutorial::FTutorialListEntry_Tutorial(UEditorTutorial * InTutorial,FOnTutorialSelected InOnTutorialSelected,const TAttribute<FText> & InHighlightText)
```

AST · строки 284–306

```
285 Инициализирует — : Tutorial(InTutorial) , OnTutorialSelected(InOnTutorialSelected) , HighlightText(InHighlightText) , SlateBrush(nullptr) , LastUpdateTime(0.0f)
291 Если (Tutorial->Texture != nullptr)
293   Объявляет — FIntPoint TextureSize = Tutorial->Texture->GetImportedSize();
294   Записывает в DynamicBrush значение FDeferredCleanupSlateBrush::CreateBrush(Tutorial->Texture, FVector2D((float)TextureSize.X, (float)TextureSize.Y))
295   Записывает в SlateBrush значение DynamicBrush->GetSlateBrush()
297 Иначе
297   Если (Tutorial->Icon.Len() > 0)
299     Записывает в SlateBrush значение FAppStyle::Get().GetBrush(FName(*Tutorial->Icon))
302 Если (SlateBrush == nullptr)
304   Записывает в SlateBrush значение FEditorTutorialStyle::Get().GetBrush("Tutorials.Browser.DefaultTutorialIcon")
```

<a id="sym-172654"></a>

## FTutorialListEntry_Tutorial::~FTutorialListEntry_Tutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 308 · function

```
FTutorialListEntry_Tutorial::~FTutorialListEntry_Tutorial()
```

AST · строки 308–310

```
309 Пустое тело функции.
```

<a id="sym-172655"></a>

## FTutorialListEntry_Tutorial::OnGenerateTutorialRow

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 312 · function

```
TSharedRef<ITableRow> FTutorialListEntry_Tutorial::OnGenerateTutorialRow(const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 312–418

```
314 Вызывает CacheProgress()
316 Возвращает SNew(STableRow<TSharedPtr<ITutorialListEntry>>, OwnerTable) [ SNew(SBox) .Padding(FMargin(0.0f, 2.0f)) [ SAssignNew(LaunchButton, SButton) .OnClicked(this, &FTutorialListEntry_Tutorial::OnClicked, false) .ButtonStyle(&FEditorTutorialStyle::Get().GetWidgetStyle<FButtonStyle>("Tutorials.Browser.Button")) .ForegroundColor(FSlateColor::UseForeground()) .Content() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(8.0f) [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SBox) .WidthOverride(64.0f) .HeightOverride(64.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(SlateBrush) ] ] +SOverlay::Slot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) [ SNew(SImage) .ToolTipText(LOCTEXT("CompletedTutorialCheckToolTip", "This tutorial has been completed")) .Visibility(this, &FTutorialListEntry_Tutorial::GetCompletedVisibility) .Image(FEditorTutorialStyle::Get().GetBrush("Tutorials.Browser.Completed")) ] ] +SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text(GetTitleText()) .TextStyle(&FEditorTutorialStyle::Get().GetWidgetStyle<FTextBlockStyle>("Tutorials.Browser.SummaryHeader")) .HighlightText(HighlightText) .HighlightColor(FEditorTutorialStyle::Get().GetColor("Tutorials.Browser.HighlightTextColor")) .HighlightShape(FAppStyle::Get().GetBrush("TextBlock.HighlightShape")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ToolTipText(LOCTEXT("RestartButtonToolTip", "Start this tutorial from the beginning")) .Visibility(this, &FTutorialListEntry_Tutorial::GetRestartVisibility) .OnClicked(this, &FTutorialListEntry_Tutorial::OnClicked, true) .ButtonStyle(&FEditorTutorialStyle::Get().GetWidgetStyle<FButtonStyle>("Tutorials.Browser.Button")) .Content() [ SNew(SImage) .Image(FEditorTutorialStyle::Get().GetBrush("Tutorials.Browser.RestartButton")) ] ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .Visibility(this, &FTutorialListEntry_Tutorial::GetProgressVisibility) .HeightOverride(3.0f) [ SNew(SProgressBar) .Percent(this, &FTutorialListEntry_Tutorial::GetProgress) ] ] +SVerticalBox::Slot() .FillHeight(1.0f) [ STutorialContent::GenerateContentWidget(Tutorial->SummaryContent, DocumentationPage, HighlightText) ] ] ] ] ] ]
```

<a id="sym-172656"></a>

## FTutorialListEntry_Tutorial::PassesFilter

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 420 · function

```
bool FTutorialListEntry_Tutorial::PassesFilter(const FString & InCategoryFilter,const FString & InFilter) const
```

AST · строки 420–426

```
422 Объявляет — const bool bPassesFilter = InFilter.IsEmpty() || (Tutorial->Title.ToString().Contains(InFilter) || Tutorial->SummaryContent.Text.ToString().Contains(InFilter));
423 Объявляет — const bool bPassesCategory = InCategoryFilter.IsEmpty() || Tutorial->Category.StartsWith(InCategoryFilter);
425 Возвращает bPassesFilter && bPassesCategory
```

<a id="sym-172657"></a>

## FTutorialListEntry_Tutorial::GetTitleText

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 428 · function

```
FText FTutorialListEntry_Tutorial::GetTitleText() const
```

AST · строки 428–431

```
430 Возвращает Tutorial->Title
```

<a id="sym-172658"></a>

## FTutorialListEntry_Tutorial::GetSortOrder

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 433 · function

```
int32 FTutorialListEntry_Tutorial::GetSortOrder() const
```

AST · строки 433–436

```
435 Возвращает Tutorial->SortOrder
```

<a id="sym-172659"></a>

## FTutorialListEntry_Tutorial::SortAgainst

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 438 · function

```
bool FTutorialListEntry_Tutorial::SortAgainst(TSharedRef<ITutorialListEntry> OtherEntry) const
```

AST · строки 438–441

```
440 Возвращает (GetSortOrder() == OtherEntry->GetSortOrder()) ? (GetTitleText().CompareTo(OtherEntry->GetTitleText()) < 0) : (GetSortOrder() < OtherEntry->GetSortOrder())
```

<a id="sym-172660"></a>

## FTutorialListEntry_Tutorial::OnClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 443 · function

```
FReply FTutorialListEntry_Tutorial::OnClicked(bool bRestart) const
```

AST · строки 443–448

```
445 Вызывает OnTutorialSelected.ExecuteIfBound(Tutorial, bRestart)
447 Возвращает FReply::Handled()
```

<a id="sym-172661"></a>

## FTutorialListEntry_Tutorial::GetProgress

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 450 · function

```
TOptional<float> FTutorialListEntry_Tutorial::GetProgress() const
```

AST · строки 450–454

```
452 Вызывает CacheProgress()
453 Возвращает Progress
```

<a id="sym-172662"></a>

## FTutorialListEntry_Tutorial::GetProgressVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 456 · function

```
EVisibility FTutorialListEntry_Tutorial::GetProgressVisibility() const
```

AST · строки 456–465

```
458 Если (LaunchButton->IsHovered())
460   Вызывает CacheProgress()
461   Возвращает LaunchButton->IsHovered() && bHaveSeenTutorial ? EVisibility::Visible : EVisibility::Hidden
464 Возвращает EVisibility::Hidden
```

<a id="sym-172663"></a>

## FTutorialListEntry_Tutorial::GetRestartVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 467 · function

```
EVisibility FTutorialListEntry_Tutorial::GetRestartVisibility() const
```

AST · строки 467–476

```
469 Если (LaunchButton->IsHovered())
471   Вызывает CacheProgress()
472   Возвращает LaunchButton->IsHovered() && bHaveSeenTutorial ? EVisibility::Visible : EVisibility::Collapsed
475 Возвращает EVisibility::Collapsed
```

<a id="sym-172664"></a>

## FTutorialListEntry_Tutorial::GetCompletedVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 478 · function

```
EVisibility FTutorialListEntry_Tutorial::GetCompletedVisibility() const
```

AST · строки 478–482

```
480 Вызывает CacheProgress()
481 Возвращает bHaveCompletedTutorial ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-172665"></a>

## FTutorialListEntry_Tutorial::CacheProgress

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 484 · function

```
void FTutorialListEntry_Tutorial::CacheProgress() const
```

AST · строки 484–495

```
486 Если (FPlatformTime::Seconds() - LastUpdateTime > TutorialBrowserConstants::ProgressUpdateInterval)
488   Записывает в bHaveCompletedTutorial значение GetDefault<UTutorialStateSettings>()->HaveCompletedTutorial(Tutorial)
489   Записывает в bHaveSeenTutorial значение false
490   Объявляет — const int32 CurrentStage = GetDefault<UTutorialStateSettings>()->GetProgress(Tutorial, bHaveSeenTutorial);
491   Записывает в Progress значение (Tutorial->Stages.Num() > 0) ? (float)(CurrentStage + 1) / (float)Tutorial->Stages.Num() : 0.0f
493   Записывает в LastUpdateTime значение FPlatformTime::Seconds()
```

<a id="sym-172666"></a>

## FTutorialListEntry_Tutorial::AddReferencedObjects

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 498 · function

```
void FTutorialListEntry_Tutorial::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Tutorial. Сам вызов записан как отдельная инструкция.

AST · строки 498–501

```
500 Вызывает Collector.AddReferencedObject(Tutorial)
```

<a id="sym-172667"></a>

## FTutorialListEntry_Tutorial::GetReferencerName

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 502 · function

```
FString FTutorialListEntry_Tutorial::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FTutorialListEntry_Tutorial". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 502–505

```
504 Возвращает TEXT("FTutorialListEntry_Tutorial")
```

<a id="sym-172668"></a>

## STutorialsBrowser::Construct

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 545 · function

```
void STutorialsBrowser::Construct(const FArguments & InArgs)
```

AST · строки 545–632

```
547 Записывает в bNeedsRefresh значение false
548 Записывает в RefreshTimer значение TutorialBrowserConstants::RefreshTimerInterval
550 Записывает в OnClosed значение InArgs._OnClosed
551 Записывает в OnLaunchTutorial значение InArgs._OnLaunchTutorial
552 Записывает в ParentWindow значение InArgs._ParentWindow
553 Записывает в ExternalCategories значение InArgs._ExternalCategories
555 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
556 Вызывает AssetRegistryModule.Get().OnAssetAdded().AddSP(this, &STutorialsBrowser::HandleAssetAdded)
558 Вызывает RegisterActiveTimer( TutorialBrowserConstants::RefreshTimerInterval, FWidgetActiveTimerDelegate::CreateSP( this, &STutorialsBrowser::TriggerReloadTutorials ) )
560 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(5.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .OnClicked(this, &STutorialsBrowser::OnBackButtonClicked) .IsEnabled(this, &STutorialsBrowser::IsBackButtonEnabled) .ButtonStyle(&FEditorTutorialStyle::Get().GetWidgetStyle<FButtonStyle>("Tutorials.Browser.BackButton")) .ForegroundColor(FSlateColor::UseForeground()) .Content() [ SNew(SImage) .Image(FEditorTutorialStyle::Get().GetBrush("Tutorials.Browser.BackButton.Image")) ] ] +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 1.0f) [ SAssignNew(BreadcrumbTrail, SBreadcrumbTrail<TSharedPtr<ITutorialListEntry>>) .ButtonContentPadding(FMargin(1.0f, 1.0f)) .DelimiterImage(FEditorTutorialStyle::Get().GetBrush("Tutorials.Browser.Breadcrumb")) .TextStyle(FEditorTutorialStyle::Get(), "Tutorials.Browser.PathText") .ShowLeadingDelimiter( true ) .OnCrumbClicked(this, &STutorialsBrowser::OnBreadcrumbClicked) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 1.0f) [ SNew(SSearchBox) .OnTextChanged(this, &STutorialsBrowser::OnSearchTextChanged) ] ] ] ] +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 3.0f, 0.0f, 0.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(TutorialList, SListView<TSharedPtr<ITutorialListEntry>>) .ListItemsSource(&FilteredEntries) .OnGenerateRow(this, &STutorialsBrowser::OnGenerateTutorialRow) .SelectionMode(ESelectionMode::None) ] ] ]
629 Вызывает ReloadTutorials()
631 Вызывает RebuildCrumbs()
```

<a id="sym-172669"></a>

## FTutorialListEntry_Category::AddTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 634 · function

```
void FTutorialListEntry_Category::AddTutorial(TSharedPtr<FTutorialListEntry_Tutorial> InTutorial)
```

Передаёт управление Tutorials.Add с аргументами InTutorial. Сам вызов записан как отдельная инструкция.

AST · строки 634–637

```
636 Вызывает Tutorials.Add(InTutorial)
```

<a id="sym-172670"></a>

## STutorialsBrowser::TriggerReloadTutorials

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 639 · function

```
EActiveTimerReturnType STutorialsBrowser::TriggerReloadTutorials(double InCurrentTime,float InDeltaTime)
```

AST · строки 639–648

```
641 Если (bNeedsRefresh)
643   Записывает в bNeedsRefresh значение false
644   Вызывает ReloadTutorials()
647 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-172671"></a>

## STutorialsBrowser::SetFilter

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 650 · function

```
void STutorialsBrowser::SetFilter(const FString & InFilter)
```

AST · строки 650–654

```
652 Записывает в CategoryFilter значение InFilter
653 Вызывает ReloadTutorials()
```

<a id="sym-172672"></a>

## STutorialsBrowser::OnGenerateTutorialRow

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 656 · function

```
TSharedRef<ITableRow> STutorialsBrowser::OnGenerateTutorialRow(TSharedPtr<ITutorialListEntry> InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

Возвращает результат InItem->OnGenerateTutorialRow с аргументами OwnerTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 656–659

```
658 Возвращает InItem->OnGenerateTutorialRow(OwnerTable)
```

<a id="sym-172673"></a>

## STutorialsBrowser::RebuildCategories

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 661 · function

```
TSharedPtr<FTutorialListEntry_Category> STutorialsBrowser::RebuildCategories()
```

AST · строки 661–746

```
663 Объявляет — TArray<TSharedPtr<FTutorialListEntry_Category>> Categories;
666 Объявляет — TSharedPtr<FTutorialListEntry_Category> RootCategory = MakeShareable(new FTutorialListEntry_Category(FOnCategorySelected::CreateSP(this, &STutorialsBrowser::OnCategorySelected)));
667 Вызывает Categories.Add(RootCategory)
670 Перебор — for (const auto& TutorialCategory : ExternalCategories)
672   Вызывает Categories.Add(MakeShareable(new FTutorialListEntry_Category(TutorialCategory, FOnCategorySelected::CreateSP(this, &STutorialsBrowser::OnCategorySelected), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &STutorialsBrowser::GetSearchText)))))
676 Перебор — for(const auto& TutorialCategory : GetDefault<UTutorialSettings>()->Categories)
678   Вызывает Categories.Add(MakeShareable(new FTutorialListEntry_Category(TutorialCategory, FOnCategorySelected::CreateSP(this, &STutorialsBrowser::OnCategorySelected), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &STutorialsBrowser::GetSearchText)))))
681 Перебор — for(const auto& TutorialCategory : GetDefault<UEditorTutorialSettings>()->Categories)
683   Вызывает Categories.Add(MakeShareable(new FTutorialListEntry_Category(TutorialCategory, FOnCategorySelected::CreateSP(this, &STutorialsBrowser::OnCategorySelected), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &STutorialsBrowser::GetSearchText)))))
686 Перебор — for(auto& Category : Categories)
689   Объявляет — TSharedPtr<FTutorialListEntry_Category> ParentCategory = RootCategory;
690   Объявляет — const FString& CategoryPath = Category->Category.Identifier;
694   Объявляет — TArray< FString > SplitCategories;
695   Вызывает CategoryPath.ParseIntoArray( SplitCategories, TEXT( "." ), true /* bCullEmpty */ )
697   Объявляет — FString CurrentCategoryPath;
700   Перебор — for(const auto& SplitCategory : SplitCategories)
703     Объявляет — TSharedPtr<FTutorialListEntry_Category> FoundCategory = NULL;
704     Объявляет — TArray< TSharedPtr<ITutorialListEntry> >& TestCategoryList = ParentCategory.IsValid() ? ParentCategory->SubCategories : RootCategory->SubCategories;
705     Перебор — for(auto& TestCategory : TestCategoryList)
707       Если ( StaticCastSharedPtr<FTutorialListEntry_Category>(TestCategory)->CategoryName == SplitCategory )
710         Записывает в FoundCategory значение StaticCastSharedPtr<FTutorialListEntry_Category>(TestCategory)
711         Выходит из ближайшего цикла или switch — break;
715     Если (!CurrentCategoryPath.IsEmpty())
717       Обновляет CurrentCategoryPath операцией += с TEXT(".")
720     Обновляет CurrentCategoryPath операцией += с SplitCategory
722     Если ( !FoundCategory.IsValid() )
725       Если (CategoryPath == CurrentCategoryPath)
727         Записывает в FoundCategory значение Category
729       Иначе
731         Объявляет — FTutorialCategory InterveningCategory;
732         Записывает в InterveningCategory.Identifier значение CurrentCategoryPath
733         Записывает в FoundCategory значение MakeShareable(new FTutorialListEntry_Category(InterveningCategory, FOnCategorySelected::CreateSP(this, &STutorialsBrowser::OnCategorySelected), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &STutorialsBrowser::GetSearchText))))
736       Записывает в FoundCategory->ParentCategory значение ParentCategory
737       Вызывает TestCategoryList.Add( FoundCategory )
741     Записывает в ParentCategory значение FoundCategory
745 Возвращает RootCategory
```

<a id="sym-172674"></a>

## STutorialsBrowser::RebuildTutorials

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 748 · function

```
void STutorialsBrowser::RebuildTutorials(TSharedPtr<FTutorialListEntry_Category> InRootCategory)
```

AST · строки 748–860

```
750 Объявляет — TArray<TSharedPtr<FTutorialListEntry_Tutorial>> Tutorials;
753 Объявляет — FAssetRegistryModule& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
756 Объявляет — FARFilter Filter;
757 Вызывает Filter.ClassPaths.Add(UBlueprint::StaticClass()->GetClassPathName())
758 Записывает в Filter.bRecursiveClasses значение true
759 Вызывает Filter.TagsAndValues.Add(FBlueprintTags::NativeParentClassPath, FObjectPropertyBase::GetExportPath(UEditorTutorial::StaticClass()))
760 Вызывает Filter.TagsAndValues.Add(FBlueprintTags::ParentClassPath, FObjectPropertyBase::GetExportPath(UEditorTutorial::StaticClass()))
762 Объявляет — TArray<FAssetData> AssetData;
763 Вызывает AssetRegistry.Get().GetAssets(Filter, AssetData)
765 Объявляет — TArray<FString> DeletedTabs;
766 Вызывает DeletedTabs.Add("LevelEditorToolBox")
768 Перебор — for (const auto& TutorialAsset : AssetData)
770   Объявляет — UBlueprint* Blueprint = LoadObject<UBlueprint>(nullptr, *TutorialAsset.GetObjectPathString());
771   Если (Blueprint && Blueprint->GeneratedClass && Blueprint->BlueprintType == BPTYPE_Normal)
773     Объявляет — UEditorTutorial* Tutorial = NewObject<UEditorTutorial>(GetTransientPackage(), Blueprint->GeneratedClass);
776     Если (!Tutorial->bHideInBrowser)
778       Объявляет — bool bUsesDeletedTab = false;
779       Перебор — for (const FTutorialStage& Stage : Tutorial->Stages)
781         Перебор — for (const FTutorialWidgetContent& TutorialWidgetContent : Stage.WidgetContent)
783           Если (DeletedTabs.Contains(TutorialWidgetContent.WidgetAnchor.TabToFocusOrOpen))
785             Записывает в bUsesDeletedTab значение true
786             Вызывает UE_LOGF(LogTutorials, Warning, "Tutorial uses deleted tab: %ls, tutorial: %ls", *TutorialWidgetContent.WidgetAnchor.TabToFocusOrOpen, *Blueprint->GetFullName())
787             Выходит из ближайшего цикла или switch — break;
791         Если (bUsesDeletedTab)
793           Выходит из ближайшего цикла или switch — break;
797       Если (!bUsesDeletedTab)
799         Вызывает Tutorials.Add(MakeShareable(new FTutorialListEntry_Tutorial(Tutorial, FOnTutorialSelected::CreateSP(this, &STutorialsBrowser::OnTutorialSelected), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &STutorialsBrowser::GetSearchText)))))
806 Перебор — for(const auto& Tutorial : Tutorials)
809   Объявляет — TSharedPtr<FTutorialListEntry_Category> CategoryForTutorial = InRootCategory;
810   Объявляет — const FString& CategoryPath = Tutorial->Tutorial->Category;
814   Объявляет — TArray< FString > SplitCategories;
815   Вызывает CategoryPath.ParseIntoArray( SplitCategories, TEXT( "." ), true /* bCullEmpty */ )
817   Объявляет — FString CurrentCategoryPath;
820   Перебор — for(const auto& SplitCategory : SplitCategories)
823     Объявляет — TSharedPtr<FTutorialListEntry_Category> FoundCategory = NULL;
824     Объявляет — TArray< TSharedPtr<ITutorialListEntry> >& TestCategoryList = CategoryForTutorial.IsValid() ? CategoryForTutorial->SubCategories : InRootCategory->SubCategories;
825     Перебор — for(auto& TestCategory : TestCategoryList)
827       Если ( StaticCastSharedPtr<FTutorialListEntry_Category>(TestCategory)->CategoryName == SplitCategory )
830         Записывает в FoundCategory значение StaticCastSharedPtr<FTutorialListEntry_Category>(TestCategory)
831         Выходит из ближайшего цикла или switch — break;
835     Если (!CurrentCategoryPath.IsEmpty())
837       Обновляет CurrentCategoryPath операцией += с TEXT(".")
840     Обновляет CurrentCategoryPath операцией += с SplitCategory
842     Если ( !FoundCategory.IsValid() )
845       Объявляет — FTutorialCategory InterveningCategory;
846       Записывает в InterveningCategory.Identifier значение CurrentCategoryPath
848       Записывает в FoundCategory значение MakeShareable(new FTutorialListEntry_Category(InterveningCategory, FOnCategorySelected::CreateSP(this, &STutorialsBrowser::OnCategorySelected), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &STutorialsBrowser::GetSearchText))))
849       Записывает в FoundCategory->ParentCategory значение CategoryForTutorial
850       Вызывает TestCategoryList.Add( FoundCategory )
854     Записывает в CategoryForTutorial значение FoundCategory
857   Записывает в Tutorial->ParentCategory значение CategoryForTutorial
858   Вызывает CategoryForTutorial->AddTutorial( Tutorial )
```

<a id="sym-172675"></a>

## STutorialsBrowser::ReloadTutorials

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 862 · function

```
void STutorialsBrowser::ReloadTutorials()
```

AST · строки 862–870

```
864 Объявляет — TSharedPtr<FTutorialListEntry_Category> RootCategory = RebuildCategories();
865 Вызывает RebuildTutorials(RootCategory)
866 Записывает в RootEntry значение RootCategory
869 Вызывает FilterTutorials()
```

<a id="sym-172676"></a>

## STutorialsBrowser::OnCloseButtonClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 872 · function

```
FReply STutorialsBrowser::OnCloseButtonClicked()
```

AST · строки 872–876

```
874 Вызывает OnClosed.ExecuteIfBound()
875 Возвращает FReply::Handled()
```

<a id="sym-172677"></a>

## STutorialsBrowser::OnBackButtonClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 878 · function

```
FReply STutorialsBrowser::OnBackButtonClicked()
```

AST · строки 878–894

```
880 Объявляет — TSharedPtr<FTutorialListEntry_Category> CurrentCategory = FindCategory_Recursive(RootEntry);
881 Если (CurrentCategory.IsValid() && CurrentCategory->ParentCategory.IsValid())
883   Объявляет — TSharedPtr<FTutorialListEntry_Category> PinnedParentCategory = StaticCastSharedPtr<FTutorialListEntry_Category>(CurrentCategory->ParentCategory.Pin());
884   Если (PinnedParentCategory.IsValid())
886     Записывает в NavigationFilter значение PinnedParentCategory->Category.Identifier
887     Вызывает FilterTutorials()
891 Вызывает RebuildCrumbs()
893 Возвращает FReply::Handled()
```

<a id="sym-172678"></a>

## STutorialsBrowser::IsBackButtonEnabled

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 896 · function

```
bool STutorialsBrowser::IsBackButtonEnabled() const
```

AST · строки 896–904

```
898 Если (CurrentCategoryPtr.IsValid())
900   Возвращает CurrentCategoryPtr.Pin()->ParentCategory.IsValid()
903 Возвращает false
```

<a id="sym-172679"></a>

## STutorialsBrowser::OnTutorialSelected

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 906 · function

```
void STutorialsBrowser::OnTutorialSelected(UEditorTutorial * InTutorial,bool bRestart)
```

AST · строки 906–926

```
908 Если (InTutorial != nullptr)
910   Если (FEngineAnalytics::IsAvailable())
912     Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
913     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Restarted"), bRestart))
914     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("TutorialAsset"), FIntroTutorials::AnalyticsEventNameFromTutorial(InTutorial)))
916     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Rocket.Tutorials.LaunchedFromBrowser"), EventAttributes)
919   Если (OnLaunchTutorial.IsBound())
921     Объявляет — FIntroTutorials& IntroTutorials = FModuleManager::GetModuleChecked<FIntroTutorials>(TEXT("IntroTutorials"));
922     Вызывает IntroTutorials.DismissTutorialBrowser()
925 Вызывает OnLaunchTutorial.ExecuteIfBound(InTutorial, bRestart ? IIntroTutorials::ETutorialStartType::TST_RESTART : IIntroTutorials::ETutorialStartType::TST_CONTINUE, ParentWindow, FSimpleDelegate(), FSimpleDelegate())
```

<a id="sym-172680"></a>

## STutorialsBrowser::OnCategorySelected

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 928 · function

```
void STutorialsBrowser::OnCategorySelected(const FString & InCategory)
```

AST · строки 928–934

```
930 Записывает в NavigationFilter значение InCategory
931 Вызывает FilterTutorials()
933 Вызывает RebuildCrumbs()
```

<a id="sym-172681"></a>

## STutorialsBrowser::FilterTutorials

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 936 · function

```
void STutorialsBrowser::FilterTutorials()
```

AST · строки 936–1014

```
938 Вызывает FilteredEntries.Empty()
940 Если (SearchFilter.IsEmpty())
942   Объявляет — TSharedPtr<FTutorialListEntry_Category> CurrentCategory = FindCategory_Recursive(RootEntry);
944   Если (CurrentCategory.IsValid())
946     Перебор — for(const auto& SubCategory : CurrentCategory->SubCategories)
948       Если (SubCategory->PassesFilter(CategoryFilter, SearchFilter.ToString()))
950         Вызывает FilteredEntries.Add(SubCategory)
954     Перебор — for(const auto& Tutorial : CurrentCategory->Tutorials)
956       Если (Tutorial->PassesFilter(CategoryFilter, SearchFilter.ToString()))
958         Вызывает FilteredEntries.Add(Tutorial)
962     Записывает в CurrentCategoryPtr значение CurrentCategory
965 Иначе
967   Операция — struct Local { static void AddSubCategory_Recursive(const FString& InCategoryFilter, const FString& InSearchFilter, TSharedPtr<FTutorialListEntry_Category> InCategory, TArray<TSharedPtr<ITutorialListEntry>>& InOutFilteredEntries) { if(InCategory.IsValid()) { for(const auto& SubCategory : InCategory->SubCategories) { if(SubCategory->PassesFilter(InCategoryFilter, InSearchFilter)) { InOutFilteredEntries.Add(SubCategory); } AddSubCategory_Recursive(InCategoryFilter, InSearchFilter, StaticCastSharedPtr<FTutorialListEntry_Category>(SubCategory), InOutFilteredEntries); } for(const auto& Tutorial : InCategory->Tutorials) { if(Tutorial->PassesFilter(InCategoryFilter, InSearchFilter)) { InOutFilteredEntries.Add(Tutorial); } } } }; }
994   Объявляет — TSharedPtr<FTutorialListEntry_Category> CurrentCategory = FindCategory_Recursive(RootEntry);
995   Если (CurrentCategory.IsValid())
997     Вызывает Local::AddSubCategory_Recursive(CategoryFilter, SearchFilter.ToString(), CurrentCategory, FilteredEntries)
998     Записывает в CurrentCategoryPtr значение CurrentCategory
1002 Вызывает FilteredEntries.Sort( [](TSharedPtr<ITutorialListEntry> EntryA, TSharedPtr<ITutorialListEntry> EntryB)->bool { if(EntryA.IsValid() && EntryB.IsValid()) { return EntryA->SortAgainst(EntryB.ToSharedRef()); } return false; } )
1013 Вызывает TutorialList->RequestListRefresh()
```

<a id="sym-172682"></a>

## STutorialsBrowser::FilterTutorials::Local::AddSubCategory_Recursive

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 969 · function

```
void STutorialsBrowser::FilterTutorials::Local::AddSubCategory_Recursive(const FString & InCategoryFilter,const FString & InSearchFilter,TSharedPtr<FTutorialListEntry_Category> InCategory,TArray<TSharedPtr<ITutorialListEntry>> & InOutFilteredEntries)
```

AST · строки 969–991

```
971 Если (InCategory.IsValid())
973   Перебор — for(const auto& SubCategory : InCategory->SubCategories)
975     Если (SubCategory->PassesFilter(InCategoryFilter, InSearchFilter))
977       Вызывает InOutFilteredEntries.Add(SubCategory)
980     Вызывает AddSubCategory_Recursive(InCategoryFilter, InSearchFilter, StaticCastSharedPtr<FTutorialListEntry_Category>(SubCategory), InOutFilteredEntries)
983   Перебор — for(const auto& Tutorial : InCategory->Tutorials)
985     Если (Tutorial->PassesFilter(InCategoryFilter, InSearchFilter))
987       Вызывает InOutFilteredEntries.Add(Tutorial)
```

<a id="sym-172683"></a>

## STutorialsBrowser::FilterTutorials::__anon55e627ef0102

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 1004 · function

```
bool STutorialsBrowser::FilterTutorials::__anon55e627ef0102(TSharedPtr<ITutorialListEntry> EntryA, TSharedPtr<ITutorialListEntry> EntryB)
```

Лямбда AST · строки 1004–1010

```
1003 Захват лямбды — []
1005 Если (EntryA.IsValid() && EntryB.IsValid())
1007   Возвращает EntryA->SortAgainst(EntryB.ToSharedRef())
1009 Возвращает false
```

<a id="sym-172684"></a>

## STutorialsBrowser::FindCategory_Recursive

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 1016 · function

```
TSharedPtr<FTutorialListEntry_Category> STutorialsBrowser::FindCategory_Recursive(TSharedPtr<FTutorialListEntry_Category> InCategory) const
```

AST · строки 1016–1036

```
1018 Если (InCategory.IsValid())
1020   Если (InCategory->Category.Identifier == NavigationFilter)
1022     Возвращает InCategory
1025   Перебор — for(const auto& Category : InCategory->SubCategories)
1027     Объявляет — TSharedPtr<FTutorialListEntry_Category> TestCategory = FindCategory_Recursive(StaticCastSharedPtr<FTutorialListEntry_Category>(Category));
1028     Если (TestCategory.IsValid())
1030       Возвращает TestCategory
1035 Возвращает TSharedPtr<FTutorialListEntry_Category>()
```

<a id="sym-172685"></a>

## STutorialsBrowser::OnSearchTextChanged

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 1038 · function

```
void STutorialsBrowser::OnSearchTextChanged(const FText & InText)
```

AST · строки 1038–1042

```
1040 Записывает в SearchFilter значение InText
1041 Вызывает FilterTutorials()
```

<a id="sym-172686"></a>

## STutorialsBrowser::GetSearchText

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 1044 · function

```
FText STutorialsBrowser::GetSearchText() const
```

AST · строки 1044–1047

```
1046 Возвращает SearchFilter
```

<a id="sym-172687"></a>

## STutorialsBrowser::OnBreadcrumbClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 1049 · function

```
void STutorialsBrowser::OnBreadcrumbClicked(const TSharedPtr<ITutorialListEntry> & InEntry)
```

AST · строки 1049–1065

```
1051 Объявляет — TSharedPtr<ITutorialListEntry> ClickedEntry = InEntry;
1053 Если (ClickedEntry.IsValid())
1055   Записывает в NavigationFilter значение StaticCastSharedPtr<FTutorialListEntry_Category>(ClickedEntry)->Category.Identifier
1057 Иначе
1059   Вызывает NavigationFilter.Empty()
1062 Вызывает RebuildCrumbs()
1064 Вызывает FilterTutorials()
```

<a id="sym-172688"></a>

## STutorialsBrowser::RebuildCrumbs

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 1067 · function

```
void STutorialsBrowser::RebuildCrumbs()
```

AST · строки 1067–1103

```
1069 Вызывает BreadcrumbTrail->ClearCrumbs()
1072 Объявляет — TArray<TSharedPtr<FTutorialListEntry_Category>> Entries;
1073 Объявляет — TSharedPtr<FTutorialListEntry_Category> CurrentCategory = FindCategory_Recursive(RootEntry);
1074 Если (CurrentCategory.IsValid())
1076   Объявляет — TSharedPtr<FTutorialListEntry_Category> Category = StaticCastSharedPtr<FTutorialListEntry_Category>(CurrentCategory);
1077   Цикл с условием — while(Category.IsValid())
1079     Вызывает Entries.Add(Category)
1080     Если (Category->ParentCategory.IsValid())
1082       Записывает в Category значение StaticCastSharedPtr<FTutorialListEntry_Category>(Category->ParentCategory.Pin())
1084     Иначе
1086       Выходит из ближайшего цикла или switch — break;
1091 Цикл — for(int32 Index = Entries.Num() - 1; Index >= 0; Index--)
1093   Объявляет — TSharedPtr<FTutorialListEntry_Category> Entry = Entries[Index];
1094   Если (RootEntry == Entry)
1096     Вызывает BreadcrumbTrail->PushCrumb(LOCTEXT("PathRoot", "Tutorials"), TSharedPtr<ITutorialListEntry>())
1098   Иначе
1100     Вызывает BreadcrumbTrail->PushCrumb(Entry->GetTitleText(), Entry)
```

<a id="sym-172689"></a>

## STutorialsBrowser::HandleAssetAdded

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.cpp, строка 1105 · function

```
void STutorialsBrowser::HandleAssetAdded(const FAssetData & InAssetData)
```

AST · строки 1105–1119

```
1107 Если (InAssetData.AssetClassPath == UBlueprint::StaticClass()->GetClassPathName())
1109   Объявляет — const FString ParentClassPath = InAssetData.GetTagValueRef<FString>("ParentClass");
1110   Если (!ParentClassPath.IsEmpty())
1112     Объявляет — UClass* ParentClass = FindObject<UClass>(nullptr, *ParentClassPath);
1113     Если (ParentClass == UEditorTutorial::StaticClass())
1115       Записывает в bNeedsRefresh значение true
```

<a id="sym-172690"></a>

## DECLARE_DELEGATE_FiveParams

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.h, строка 21 · prototype

```
DECLARE_DELEGATE_FiveParams(FOnLaunchTutorial,UEditorTutorial *,IIntroTutorials::ETutorialStartType,TWeakPtr<SWindow>,FSimpleDelegate,FSimpleDelegate)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLaunchTutorial,UEditorTutorial *,IIntroTutorials::ETutorialStartType,TWeakPtr<SWindow>,FSimpleDelegate,FSimpleDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:84  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-172691"></a>

## ITutorialListEntry::OnGenerateTutorialRow

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.h, строка 27 · prototype

```
TSharedRef<ITableRow> ITutorialListEntry::OnGenerateTutorialRow(const TSharedRef<STableViewBase> & OwnerTable) const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-172692"></a>

## ITutorialListEntry::PassesFilter

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.h, строка 30 · prototype

```
bool ITutorialListEntry::PassesFilter(const FString & InCategoryFilter,const FString & InFilter) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-172693"></a>

## ITutorialListEntry::GetTitleText

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.h, строка 33 · prototype

```
FText ITutorialListEntry::GetTitleText() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-172694"></a>

## ITutorialListEntry::GetSortOrder

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.h, строка 36 · prototype

```
int32 ITutorialListEntry::GetSortOrder() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-172695"></a>

## ITutorialListEntry::SortAgainst

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.h, строка 42 · prototype

```
bool ITutorialListEntry::SortAgainst(TSharedRef<ITutorialListEntry> OtherEntry) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-172696"></a>

## ITutorialListEntry::GetCompletedVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.h, строка 45 · prototype

```
EVisibility ITutorialListEntry::GetCompletedVisibility() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-172697"></a>

## STutorialsBrowser::SLATE_BEGIN_ARGS

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.h, строка 55 · function

```
STutorialsBrowser::SLATE_BEGIN_ARGS(STutorialsBrowser)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-172698"></a>

## STutorialsBrowser::SLATE_ARGUMENT

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.h, строка 57 · prototype

```
STutorialsBrowser::SLATE_ARGUMENT(FSimpleDelegate,OnClosed)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-172699"></a>

## STutorialsBrowser::SetFilter

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.h, строка 67 · prototype

```
void STutorialsBrowser::SetFilter(const FString & InFilter)
```

[Разбор связанной реализации](symbols-0173.md#sym-172671)

Комментарий исходника

```
Set the current filter string. Filters are used to only show the specified category of tutorials (e.g. only Blueprint tutorials)
```

<a id="sym-172700"></a>

## STutorialsBrowser::ReloadTutorials

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.h, строка 70 · prototype

```
void STutorialsBrowser::ReloadTutorials()
```

[Разбор связанной реализации](symbols-0173.md#sym-172675)

Комментарий исходника

```
Reload all tutorials that we know about
```

<a id="sym-172701"></a>

## STutorialsBrowser::OnGenerateTutorialRow

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.h, строка 74 · prototype

```
TSharedRef<ITableRow> STutorialsBrowser::OnGenerateTutorialRow(TSharedPtr<ITutorialListEntry> InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172672)

Комментарий исходника

```
Handle generating a table row in the browser
```

<a id="sym-172702"></a>

## STutorialsBrowser::OnCloseButtonClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.h, строка 77 · prototype

```
FReply STutorialsBrowser::OnCloseButtonClicked()
```

[Разбор связанной реализации](symbols-0173.md#sym-172676)

Комментарий исходника

```
Handle closing the browser
```

<a id="sym-172703"></a>

## STutorialsBrowser::OnBackButtonClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.h, строка 80 · prototype

```
FReply STutorialsBrowser::OnBackButtonClicked()
```

[Разбор связанной реализации](symbols-0173.md#sym-172677)

Комментарий исходника

```
Handle traversing back up the browser hierarchy
```

<a id="sym-172704"></a>

## STutorialsBrowser::IsBackButtonEnabled

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.h, строка 83 · prototype

```
bool STutorialsBrowser::IsBackButtonEnabled() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172678)

Комментарий исходника

```
Handle whether the back button can be clicked
```

<a id="sym-172705"></a>

## STutorialsBrowser::OnTutorialSelected

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.h, строка 86 · prototype

```
void STutorialsBrowser::OnTutorialSelected(UEditorTutorial * InTutorial,bool bRestart)
```

[Разбор связанной реализации](symbols-0173.md#sym-172679)

Комментарий исходника

```
Delegate handler fired when a tutorial is selected form the browser
```

<a id="sym-172706"></a>

## STutorialsBrowser::OnCategorySelected

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.h, строка 89 · prototype

```
void STutorialsBrowser::OnCategorySelected(const FString & InCategory)
```

[Разбор связанной реализации](symbols-0173.md#sym-172680)

Комментарий исходника

```
Delegate handler fired when a category is selected form the browser
```

<a id="sym-172707"></a>

## STutorialsBrowser::FilterTutorials

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.h, строка 92 · prototype

```
void STutorialsBrowser::FilterTutorials()
```

[Разбор связанной реализации](symbols-0173.md#sym-172681)

Комментарий исходника

```
Filter displayed tutorials - regenerates the displayed items
```

<a id="sym-172708"></a>

## STutorialsBrowser::RebuildCategories

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.h, строка 95 · prototype

```
TSharedPtr<FTutorialListEntry_Category> STutorialsBrowser::RebuildCategories()
```

[Разбор связанной реализации](symbols-0173.md#sym-172673)

Комментарий исходника

```
Rebuild the displayed categories
```

<a id="sym-172709"></a>

## STutorialsBrowser::RebuildTutorials

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.h, строка 98 · prototype

```
void STutorialsBrowser::RebuildTutorials(TSharedPtr<FTutorialListEntry_Category> InRootCategory)
```

[Разбор связанной реализации](symbols-0173.md#sym-172674)

Комментарий исходника

```
Rebuild the displayed tutorials
```

<a id="sym-172710"></a>

## STutorialsBrowser::FindCategory_Recursive

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.h, строка 101 · prototype

```
TSharedPtr<FTutorialListEntry_Category> STutorialsBrowser::FindCategory_Recursive(TSharedPtr<FTutorialListEntry_Category> InCategory) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172684)

Комментарий исходника

```
Recursive helper function used to find a category given the current NavigationFilter
```

<a id="sym-172711"></a>

## STutorialsBrowser::OnSearchTextChanged

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.h, строка 104 · prototype

```
void STutorialsBrowser::OnSearchTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-0173.md#sym-172685)

Комментарий исходника

```
Handle rebuilding the browser display when the filter text changes
```

<a id="sym-172712"></a>

## STutorialsBrowser::GetSearchText

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.h, строка 107 · prototype

```
FText STutorialsBrowser::GetSearchText() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172686)

Комментарий исходника

```
Supplies the text to display in the filter box
```

<a id="sym-172713"></a>

## STutorialsBrowser::OnBreadcrumbClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.h, строка 110 · prototype

```
void STutorialsBrowser::OnBreadcrumbClicked(const TSharedPtr<ITutorialListEntry> & InEntry)
```

[Разбор связанной реализации](symbols-0173.md#sym-172687)

Комментарий исходника

```
Handle clicking the breadcrumb trail
```

<a id="sym-172714"></a>

## STutorialsBrowser::RebuildCrumbs

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.h, строка 113 · prototype

```
void STutorialsBrowser::RebuildCrumbs()
```

[Разбор связанной реализации](symbols-0173.md#sym-172688)

Комментарий исходника

```
Rebuild the breadcrumb trail according to the current category
```

<a id="sym-172715"></a>

## STutorialsBrowser::HandleAssetAdded

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.h, строка 116 · prototype

```
void STutorialsBrowser::HandleAssetAdded(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0173.md#sym-172689)

Комментарий исходника

```
Handle an asset being added - rebuild our list if required
```

<a id="sym-172716"></a>

## STutorialsBrowser::TriggerReloadTutorials

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/STutorialsBrowser.h, строка 121 · prototype

```
EActiveTimerReturnType STutorialsBrowser::TriggerReloadTutorials(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0173.md#sym-172670)

Комментарий исходника

```
Triggers a reload of the tutorials
```

<a id="sym-172717"></a>

## FTutorialHyperlinkDecorator::Create

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialHyperlinkDecorator.cpp, строка 8 · function

```
TSharedRef<FTutorialHyperlinkDecorator> FTutorialHyperlinkDecorator::Create(FString Id,const FSlateHyperlinkRun::FOnClick & NavigateDelegate,const FSlateHyperlinkRun::FOnGetTooltipText & InToolTipTextDelegate,const FSlateHyperlinkRun::FOnGenerateTooltip & InToolTipDelegate)
```

AST · строки 8–11

```
10 Возвращает MakeShareable( new FTutorialHyperlinkDecorator( Id, NavigateDelegate, InToolTipTextDelegate, InToolTipDelegate ) )
```

<a id="sym-172718"></a>

## FTutorialHyperlinkDecorator::FTutorialHyperlinkDecorator

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialHyperlinkDecorator.cpp, строка 13 · function

```
FTutorialHyperlinkDecorator::FTutorialHyperlinkDecorator(FString InId,const FSlateHyperlinkRun::FOnClick & InNavigateDelegate,const FSlateHyperlinkRun::FOnGetTooltipText & InToolTipTextDelegate,const FSlateHyperlinkRun::FOnGenerateTooltip & InToolTipDelegate)
```

AST · строки 13–16

```
14 Инициализирует — : FHyperlinkDecorator(InId, InNavigateDelegate, InToolTipTextDelegate, InToolTipDelegate)
15 Пустое тело функции.
```

<a id="sym-172719"></a>

## FTutorialHyperlinkDecorator::Create

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialHyperlinkDecorator.cpp, строка 18 · function

```
TSharedRef<ISlateRun> FTutorialHyperlinkDecorator::Create(const TSharedRef<class FTextLayout> & TextLayout,const FTextRunParseResults & RunParseResult,const FString & OriginalText,const TSharedRef<FString> & InOutModelText,const ISlateStyle * Style)
```

AST · строки 18–46

```
20 Объявляет — FString StyleName = TEXT("Hyperlink");
22 Объявляет — const FTextRange* const MetaDataStyleNameRange = RunParseResult.MetaData.Find( TEXT("style") );
23 Если ( MetaDataStyleNameRange != NULL )
25   Объявляет — const FString MetaDataStyleName = OriginalText.Mid(MetaDataStyleNameRange->BeginIndex, MetaDataStyleNameRange->EndIndex - MetaDataStyleNameRange->BeginIndex);
26   Записывает в StyleName значение *MetaDataStyleName
29 Объявляет — FTextRange ModelRange;
30 Записывает в ModelRange.BeginIndex значение InOutModelText->Len()
31 Обновляет *InOutModelText операцией += с OriginalText.Mid(RunParseResult.ContentRange.BeginIndex, RunParseResult.ContentRange.EndIndex - RunParseResult.ContentRange.BeginIndex)
32 Записывает в ModelRange.EndIndex значение InOutModelText->Len()
34 Если ( !Style->HasWidgetStyle<FHyperlinkStyle>( FName( *StyleName ) ) )
36   Записывает в Style значение &FEditorTutorialStyle::Get()
39 Объявляет — FRunInfo RunInfo( RunParseResult.Name );
40 Перебор — for(const TPair<FString, FTextRange>& Pair : RunParseResult.MetaData)
42   Вызывает RunInfo.MetaData.Add(Pair.Key, OriginalText.Mid( Pair.Value.BeginIndex, Pair.Value.EndIndex - Pair.Value.BeginIndex))
45 Возвращает FTutorialHyperlinkRun::Create( RunInfo, InOutModelText, Style->GetWidgetStyle<FHyperlinkStyle>( FName( *StyleName ) ), NavigateDelegate, ToolTipDelegate, ToolTipTextDelegate, ModelRange )
```

<a id="sym-172720"></a>

## FTutorialHyperlinkDecorator::Create

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialHyperlinkDecorator.h, строка 15 · prototype

```
TSharedRef<FTutorialHyperlinkDecorator> FTutorialHyperlinkDecorator::Create(FString InId,const FSlateHyperlinkRun::FOnClick & InNavigateDelegate,const FSlateHyperlinkRun::FOnGetTooltipText & InToolTipTextDelegate,const FSlateHyperlinkRun::FOnGenerateTooltip & InToolTipDelegate)
```

[Разбор связанной реализации](symbols-0173.md#sym-172717)

<a id="sym-172721"></a>

## FTutorialHyperlinkDecorator::Create

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialHyperlinkDecorator.h, строка 19 · prototype

```
TSharedRef<ISlateRun> FTutorialHyperlinkDecorator::Create(const TSharedRef<class FTextLayout> & TextLayout,const FTextRunParseResults & RunParseResult,const FString & OriginalText,const TSharedRef<FString> & InOutModelText,const ISlateStyle * Style)
```

[Разбор связанной реализации](symbols-0173.md#sym-172719)

<a id="sym-172722"></a>

## FTutorialHyperlinkDecorator::FTutorialHyperlinkDecorator

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialHyperlinkDecorator.h, строка 23 · prototype

```
FTutorialHyperlinkDecorator::FTutorialHyperlinkDecorator(FString InId,const FSlateHyperlinkRun::FOnClick & InNavigateDelegate,const FSlateHyperlinkRun::FOnGetTooltipText & InToolTipTextDelegate,const FSlateHyperlinkRun::FOnGenerateTooltip & InToolTipDelegate)
```

[Разбор связанной реализации](symbols-0173.md#sym-172718)

<a id="sym-172723"></a>

## FTutorialHyperlinkRun::Create

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialHyperlinkRun.cpp, строка 12 · function

```
TSharedRef<FTutorialHyperlinkRun> FTutorialHyperlinkRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FHyperlinkStyle & InStyle,FOnClick NavigateDelegate,FOnGenerateTooltip InTooltipDelegate,FOnGetTooltipText InTooltipTextDelegate)
```

AST · строки 12–15

```
14 Возвращает MakeShareable( new FTutorialHyperlinkRun( InRunInfo, InText, InStyle, NavigateDelegate, InTooltipDelegate, InTooltipTextDelegate ) )
```

<a id="sym-172724"></a>

## FTutorialHyperlinkRun::Create

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialHyperlinkRun.cpp, строка 17 · function

```
TSharedRef<FTutorialHyperlinkRun> FTutorialHyperlinkRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FHyperlinkStyle & InStyle,FOnClick NavigateDelegate,FOnGenerateTooltip InTooltipDelegate,FOnGetTooltipText InTooltipTextDelegate,const FTextRange & InRange)
```

AST · строки 17–20

```
19 Возвращает MakeShareable( new FTutorialHyperlinkRun( InRunInfo, InText, InStyle, NavigateDelegate, InTooltipDelegate, InTooltipTextDelegate, InRange ) )
```

<a id="sym-172725"></a>

## FTutorialHyperlinkRun::Measure

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialHyperlinkRun.cpp, строка 22 · function

```
FVector2D FTutorialHyperlinkRun::Measure(int32 StartIndex,int32 EndIndex,float Scale,const FRunTextContext & TextContext) const
```

AST · строки 22–32

```
24 Объявляет — FVector2D Measurement = FSlateHyperlinkRun::Measure(StartIndex, EndIndex, Scale, TextContext);
26 Если (bIsBrowserLink && EndIndex == Range.EndIndex)
28   Обновляет Measurement.X операцией += с LinkBrush->ImageSize.X
31 Возвращает Measurement
```

<a id="sym-172726"></a>

## FTutorialHyperlinkRun::CreateBlock

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialHyperlinkRun.cpp, строка 34 · function

```
TSharedRef<ILayoutBlock> FTutorialHyperlinkRun::CreateBlock(int32 StartIndex,int32 EndIndex,FVector2D Size,const FLayoutBlockTextContext & TextContext,const TSharedPtr<IRunRenderer> & Renderer)
```

AST · строки 34–89

```
36 Объявляет — FText ToolTipText;
37 Объявляет — TSharedPtr<IToolTip> ToolTip;
39 Если (TooltipDelegate.IsBound())
41   Записывает в ToolTip значение TooltipDelegate.Execute(RunInfo.MetaData)
43 Иначе
45   Объявляет — const FString* Url = RunInfo.MetaData.Find(TEXT("href"));
46   Если (TooltipTextDelegate.IsBound())
48     Записывает в ToolTipText значение TooltipTextDelegate.Execute(RunInfo.MetaData)
50   Иначе
50     Если (Url != nullptr)
52       Записывает в ToolTipText значение FText::FromString(*Url)
56 Объявляет — TSharedRef<SHorizontalBox> Widget = SNew(SHorizontalBox) .ToolTipText(ToolTipText) .ToolTip(ToolTip) +SHorizontalBox::Slot() .AutoWidth() [ SNew( SRichTextHyperlink, ViewModel ) .Style( &Style ) .Text( FText::FromString( FString::ConstructFromPtrSize( **Text + StartIndex, EndIndex - StartIndex ) ) ) .ToolTip( ToolTip ) .ToolTipText( ToolTipText ) .OnNavigate( this, &FTutorialHyperlinkRun::OnNavigate ) .TextShapingMethod( TextContext.TextShapingMethod ) ];
72 Если (bIsBrowserLink && EndIndex == Range.EndIndex)
74   Операция — Widget->AddSlot() .AutoWidth() [ SNew(SImage) .Image(LinkBrush) ]
84 Вызывает Widget->SlatePrepass()
86 Вызывает Children.Add( Widget )
88 Возвращает FWidgetLayoutBlock::Create( SharedThis( this ), Widget, FTextRange( StartIndex, EndIndex ), Size, TextContext, Renderer )
```

<a id="sym-172727"></a>

## FTutorialHyperlinkRun::FTutorialHyperlinkRun

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialHyperlinkRun.cpp, строка 91 · function

```
FTutorialHyperlinkRun::FTutorialHyperlinkRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FHyperlinkStyle & InStyle,FOnClick InNavigateDelegate,FOnGenerateTooltip InTooltipDelegate,FOnGetTooltipText InTooltipTextDelegate)
```

AST · строки 91–97

```
92 Инициализирует — : FSlateHyperlinkRun(InRunInfo, InText, InStyle, InNavigateDelegate, InTooltipDelegate, InTooltipTextDelegate) , bIsBrowserLink(CheckIsBrowserLink()) , LinkBrush(FEditorTutorialStyle::Get().GetBrush("Tutorials.Content.ExternalLink"))
95 Пустое тело функции.
```

<a id="sym-172728"></a>

## FTutorialHyperlinkRun::FTutorialHyperlinkRun

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialHyperlinkRun.cpp, строка 99 · function

```
FTutorialHyperlinkRun::FTutorialHyperlinkRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FHyperlinkStyle & InStyle,FOnClick InNavigateDelegate,FOnGenerateTooltip InTooltipDelegate,FOnGetTooltipText InTooltipTextDelegate,const FTextRange & InRange)
```

AST · строки 99–105

```
100 Инициализирует — : FSlateHyperlinkRun(InRunInfo, InText, InStyle, InNavigateDelegate, InTooltipDelegate, InTooltipTextDelegate,InRange) , bIsBrowserLink(CheckIsBrowserLink()) , LinkBrush(FEditorTutorialStyle::Get().GetBrush("Tutorials.Content.ExternalLink"))
103 Пустое тело функции.
```

<a id="sym-172729"></a>

## FTutorialHyperlinkRun::FTutorialHyperlinkRun

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialHyperlinkRun.cpp, строка 107 · function

```
FTutorialHyperlinkRun::FTutorialHyperlinkRun(const FTutorialHyperlinkRun & Run)
```

AST · строки 107–113

```
108 Инициализирует — : FSlateHyperlinkRun(Run) , bIsBrowserLink(Run.bIsBrowserLink) , LinkBrush(Run.LinkBrush)
111 Пустое тело функции.
```

<a id="sym-172730"></a>

## FTutorialHyperlinkRun::CheckIsBrowserLink

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialHyperlinkRun.cpp, строка 115 · function

```
bool FTutorialHyperlinkRun::CheckIsBrowserLink() const
```

AST · строки 115–119

```
117 Объявляет — const FString* IdMetaData = RunInfo.MetaData.Find(TEXT("id"));
118 Возвращает (IdMetaData != nullptr && (*IdMetaData == TEXT("browser") || *IdMetaData == TEXT("udn")))
```

<a id="sym-172731"></a>

## FTutorialHyperlinkRun::Create

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialHyperlinkRun.h, строка 12 · prototype

```
TSharedRef<FTutorialHyperlinkRun> FTutorialHyperlinkRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FHyperlinkStyle & InStyle,FOnClick NavigateDelegate,FOnGenerateTooltip InTooltipDelegate,FOnGetTooltipText InTooltipTextDelegate)
```

[Разбор связанной реализации](symbols-0173.md#sym-172723)

<a id="sym-172732"></a>

## FTutorialHyperlinkRun::Create

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialHyperlinkRun.h, строка 14 · prototype

```
TSharedRef<FTutorialHyperlinkRun> FTutorialHyperlinkRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FHyperlinkStyle & InStyle,FOnClick NavigateDelegate,FOnGenerateTooltip InTooltipDelegate,FOnGetTooltipText InTooltipTextDelegate,const FTextRange & InRange)
```

[Разбор связанной реализации](symbols-0173.md#sym-172724)

<a id="sym-172733"></a>

## FTutorialHyperlinkRun::~FTutorialHyperlinkRun

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialHyperlinkRun.h, строка 18 · function

```
FTutorialHyperlinkRun::~FTutorialHyperlinkRun()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-172734"></a>

## FTutorialHyperlinkRun::Measure

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialHyperlinkRun.h, строка 21 · prototype

```
FVector2D FTutorialHyperlinkRun::Measure(int32 StartIndex,int32 EndIndex,float Scale,const FRunTextContext & TextContext) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172725)

Комментарий исходника

```
FSlateHyperlinkRun implementation
```

<a id="sym-172735"></a>

## FTutorialHyperlinkRun::CreateBlock

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialHyperlinkRun.h, строка 22 · prototype

```
TSharedRef<ILayoutBlock> FTutorialHyperlinkRun::CreateBlock(int32 StartIndex,int32 EndIndex,FVector2D Size,const FLayoutBlockTextContext & TextContext,const TSharedPtr<IRunRenderer> & Renderer)
```

[Разбор связанной реализации](symbols-0173.md#sym-172726)

<a id="sym-172736"></a>

## FTutorialHyperlinkRun::FTutorialHyperlinkRun

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialHyperlinkRun.h, строка 26 · prototype

```
FTutorialHyperlinkRun::FTutorialHyperlinkRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FHyperlinkStyle & InStyle,FOnClick InNavigateDelegate,FOnGenerateTooltip InTooltipDelegate,FOnGetTooltipText InTooltipTextDelegate)
```

[Разбор связанной реализации](symbols-0173.md#sym-172727)

<a id="sym-172737"></a>

## FTutorialHyperlinkRun::FTutorialHyperlinkRun

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialHyperlinkRun.h, строка 28 · prototype

```
FTutorialHyperlinkRun::FTutorialHyperlinkRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FHyperlinkStyle & InStyle,FOnClick InNavigateDelegate,FOnGenerateTooltip InTooltipDelegate,FOnGetTooltipText InTooltipTextDelegate,const FTextRange & InRange)
```

[Разбор связанной реализации](symbols-0173.md#sym-172728)

<a id="sym-172738"></a>

## FTutorialHyperlinkRun::FTutorialHyperlinkRun

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialHyperlinkRun.h, строка 30 · prototype

```
FTutorialHyperlinkRun::FTutorialHyperlinkRun(const FTutorialHyperlinkRun & Run)
```

[Разбор связанной реализации](symbols-0173.md#sym-172729)

<a id="sym-172739"></a>

## FTutorialHyperlinkRun::CheckIsBrowserLink

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialHyperlinkRun.h, строка 34 · prototype

```
bool FTutorialHyperlinkRun::CheckIsBrowserLink() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172730)

Комментарий исходника

```
check whether our metadata makes us a browser link
```

<a id="sym-172740"></a>

## FTutorialImageDecorator::Create

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialImageDecorator.cpp, строка 10 · function

```
TSharedRef<FTutorialImageDecorator> FTutorialImageDecorator::Create()
```

AST · строки 10–13

```
12 Возвращает MakeShareable( new FTutorialImageDecorator() )
```

<a id="sym-172741"></a>

## FTutorialImageDecorator::FTutorialImageDecorator

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialImageDecorator.cpp, строка 15 · function

```
FTutorialImageDecorator::FTutorialImageDecorator()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-172742"></a>

## FTutorialImageDecorator::Supports

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialImageDecorator.cpp, строка 19 · function

```
bool FTutorialImageDecorator::Supports(const FTextRunParseResults & RunParseResult,const FString & Text) const
```

AST · строки 19–22

```
21 Возвращает ( RunParseResult.Name == TEXT("img") )
```

<a id="sym-172743"></a>

## FTutorialImageDecorator::Create

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialImageDecorator.cpp, строка 24 · function

```
TSharedRef<ISlateRun> FTutorialImageDecorator::Create(const TSharedRef<class FTextLayout> & TextLayout,const FTextRunParseResults & RunParseResult,const FString & OriginalText,const TSharedRef<FString> & InOutModelText,const ISlateStyle * Style)
```

AST · строки 24–48

```
26 Объявляет — const FTextRange* const BrushNameRange = RunParseResult.MetaData.Find( TEXT("src") );
28 Объявляет — FTextRange ModelRange;
29 Записывает в ModelRange.BeginIndex значение InOutModelText->Len()
30 Обновляет *InOutModelText операцией += с TEXT('\x200B')
31 Записывает в ModelRange.EndIndex значение InOutModelText->Len()
33 Объявляет — FRunInfo RunInfo( RunParseResult.Name );
34 Перебор — for(const TPair<FString, FTextRange>& Pair : RunParseResult.MetaData)
36   Вызывает RunInfo.MetaData.Add(Pair.Key, OriginalText.Mid( Pair.Value.BeginIndex, Pair.Value.EndIndex - Pair.Value.BeginIndex))
39 Если ( BrushNameRange != NULL )
41   Объявляет — const FString BrushNameString = OriginalText.Mid(BrushNameRange->BeginIndex, BrushNameRange->EndIndex - BrushNameRange->BeginIndex);
43   Возвращает FSlateImageRun::Create( RunInfo, InOutModelText, *GetPathToImage(BrushNameString), 0, ModelRange )
46 Объявляет — const FInlineTextImageStyle& ImageStyle = FInlineTextImageStyle::GetDefault();
47 Возвращает FSlateImageRun::Create( RunInfo, InOutModelText, &ImageStyle.Image, ImageStyle.Baseline, ModelRange )
```

<a id="sym-172744"></a>

## FTutorialImageDecorator::GetPathToImage

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialImageDecorator.cpp, строка 50 · function

```
FString FTutorialImageDecorator::GetPathToImage(const FString & InSrcMetaData)
```

AST · строки 50–70

```
53 Объявляет — FString FullPath;
54 Если (FPackageName::IsValidLongPackageName(InSrcMetaData))
56   Записывает в FullPath значение FPackageName::LongPackageNameToFilename(InSrcMetaData)
57   Если (FPaths::GetExtension(FullPath).Len() == 0)
59     Обновляет FullPath операцией += с TEXT(".png")
62 Иначе
65   Записывает в FullPath значение InSrcMetaData
66   Вызывает FPaths::MakePathRelativeTo(FullPath, FPlatformProcess::BaseDir())
69 Возвращает FullPath
```

<a id="sym-172745"></a>

## FTutorialImageDecorator::Create

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialImageDecorator.h, строка 14 · prototype

```
TSharedRef<FTutorialImageDecorator> FTutorialImageDecorator::Create()
```

[Разбор связанной реализации](symbols-0173.md#sym-172740)

<a id="sym-172746"></a>

## FTutorialImageDecorator::~FTutorialImageDecorator

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialImageDecorator.h, строка 15 · function

```
FTutorialImageDecorator::~FTutorialImageDecorator()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-172747"></a>

## FTutorialImageDecorator::Supports

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialImageDecorator.h, строка 19 · prototype

```
bool FTutorialImageDecorator::Supports(const FTextRunParseResults & RunParseResult,const FString & Text) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172742)

<a id="sym-172748"></a>

## FTutorialImageDecorator::Create

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialImageDecorator.h, строка 21 · prototype

```
TSharedRef<ISlateRun> FTutorialImageDecorator::Create(const TSharedRef<class FTextLayout> & TextLayout,const FTextRunParseResults & RunParseResult,const FString & OriginalText,const TSharedRef<FString> & InOutModelText,const ISlateStyle * Style)
```

[Разбор связанной реализации](symbols-0173.md#sym-172743)

<a id="sym-172749"></a>

## FTutorialImageDecorator::GetPathToImage

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialImageDecorator.h, строка 23 · prototype

```
FString FTutorialImageDecorator::GetPathToImage(const FString & InSrcMetaData)
```

[Разбор связанной реализации](symbols-0173.md#sym-172744)

<a id="sym-172750"></a>

## FTutorialImageDecorator::FTutorialImageDecorator

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialImageDecorator.h, строка 27 · prototype

```
FTutorialImageDecorator::FTutorialImageDecorator()
```

[Разбор связанной реализации](symbols-0173.md#sym-172741)

<a id="sym-172751"></a>

## UTutorialSettings::UTutorialSettings

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialSettings.cpp, строка 5 · function

```
UTutorialSettings::UTutorialSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 5–8

```
6 Инициализирует — : Super(ObjectInitializer)
7 Пустое тело функции.
```

<a id="sym-172752"></a>

## UTutorialStateSettings::UTutorialStateSettings

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStateSettings.cpp, строка 8 · function

```
UTutorialStateSettings::UTutorialStateSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в bDismissedAllTutorials значение false
```

<a id="sym-172753"></a>

## UTutorialStateSettings::PostInitProperties

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStateSettings.cpp, строка 14 · function

```
void UTutorialStateSettings::PostInitProperties()
```

AST · строки 14–30

```
16 Вызывает Super::PostInitProperties()
18 Перебор — for(const auto& Progress : TutorialsProgress)
20   Если (FPackageName::IsValidObjectPath(*Progress.Tutorial.ToString()))
22     Объявляет — TSubclassOf<UEditorTutorial> TutorialClass = LoadClass<UEditorTutorial>(NULL, *Progress.Tutorial.ToString(), NULL, LOAD_None, NULL);
23     Если (TutorialClass != nullptr)
25       Объявляет — UEditorTutorial* Tutorial = TutorialClass->GetDefaultObject<UEditorTutorial>();
26       Вызывает ProgressMap.Add(Tutorial, Progress)
```

<a id="sym-172754"></a>

## UTutorialStateSettings::GetProgress

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStateSettings.cpp, строка 32 · function

```
int32 UTutorialStateSettings::GetProgress(UEditorTutorial * InTutorial,bool & bOutHaveSeenTutorial) const
```

AST · строки 32–43

```
34 Объявляет — const FTutorialProgress* FoundProgress = ProgressMap.Find(InTutorial);
35 Если (FoundProgress != nullptr)
37   Записывает в bOutHaveSeenTutorial значение true
38   Возвращает FoundProgress->CurrentStage
41 Записывает в bOutHaveSeenTutorial значение false
42 Возвращает 0
```

<a id="sym-172755"></a>

## UTutorialStateSettings::HaveSeenTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStateSettings.cpp, строка 45 · function

```
bool UTutorialStateSettings::HaveSeenTutorial(UEditorTutorial * InTutorial) const
```

AST · строки 45–48

```
47 Возвращает ProgressMap.Find(InTutorial) != nullptr
```

<a id="sym-172756"></a>

## UTutorialStateSettings::HaveCompletedTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStateSettings.cpp, строка 50 · function

```
bool UTutorialStateSettings::HaveCompletedTutorial(UEditorTutorial * InTutorial) const
```

AST · строки 50–58

```
52 Объявляет — const FTutorialProgress* FoundProgress = ProgressMap.Find(InTutorial);
53 Если (FoundProgress != nullptr)
55   Возвращает FoundProgress->CurrentStage >= InTutorial->Stages.Num() - 1
57 Возвращает false
```

<a id="sym-172757"></a>

## UTutorialStateSettings::RecordProgress

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStateSettings.cpp, строка 60 · function

```
void UTutorialStateSettings::RecordProgress(UEditorTutorial * InTutorial,int32 CurrentStage)
```

AST · строки 60–80

```
62 Если (InTutorial != nullptr)
64   Объявляет — FTutorialProgress* FoundProgress = ProgressMap.Find(InTutorial);
65   Если (FoundProgress != nullptr)
67     Записывает в FoundProgress->CurrentStage значение FMath::Max(FoundProgress->CurrentStage, CurrentStage)
69   Иначе
71     Объявляет — FTutorialProgress Progress;
72     Записывает в Progress.Tutorial значение FSoftClassPath(InTutorial->GetClass())
73     Записывает в Progress.CurrentStage значение CurrentStage
74     Записывает в Progress.bUserDismissed значение false
75     Записывает в Progress.bUserDismissedThisSession значение false
77     Вызывает ProgressMap.Add(InTutorial, Progress)
```

<a id="sym-172758"></a>

## UTutorialStateSettings::DismissTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStateSettings.cpp, строка 82 · function

```
void UTutorialStateSettings::DismissTutorial(UEditorTutorial * InTutorial,bool bDismissAcrossSessions)
```

AST · строки 82–103

```
84 Если (InTutorial != nullptr)
86   Объявляет — FTutorialProgress* FoundProgress = ProgressMap.Find(InTutorial);
87   Если (FoundProgress != nullptr)
89     Записывает в FoundProgress->bUserDismissed значение bDismissAcrossSessions
90     Записывает в FoundProgress->bUserDismissedThisSession значение true
92   Иначе
94     Объявляет — FTutorialProgress Progress;
95     Записывает в Progress.Tutorial значение FSoftClassPath(InTutorial->GetClass())
96     Записывает в Progress.CurrentStage значение 0
97     Записывает в Progress.bUserDismissed значение bDismissAcrossSessions
98     Записывает в Progress.bUserDismissedThisSession значение true
100     Вызывает ProgressMap.Add(InTutorial, Progress)
```

<a id="sym-172759"></a>

## UTutorialStateSettings::IsTutorialDismissed

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStateSettings.cpp, строка 105 · function

```
bool UTutorialStateSettings::IsTutorialDismissed(UEditorTutorial * InTutorial) const
```

AST · строки 105–118

```
107 Если (GetMutableDefault<UTutorialStateSettings>()->AreAllTutorialsDismissed())
109   Возвращает true
112 Объявляет — const FTutorialProgress* FoundProgress = ProgressMap.Find(InTutorial);
113 Если (FoundProgress != nullptr)
115   Возвращает FoundProgress->bUserDismissed || FoundProgress->bUserDismissedThisSession
117 Возвращает false
```

<a id="sym-172760"></a>

## UTutorialStateSettings::DismissAllTutorials

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStateSettings.cpp, строка 120 · function

```
void UTutorialStateSettings::DismissAllTutorials()
```

Выполняет присваивание bDismissedAllTutorials из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–123

```
122 Записывает в bDismissedAllTutorials значение true
```

<a id="sym-172761"></a>

## UTutorialStateSettings::AreAllTutorialsDismissed

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStateSettings.cpp, строка 125 · function

```
bool UTutorialStateSettings::AreAllTutorialsDismissed()
```

AST · строки 125–128

```
127 Возвращает bDismissedAllTutorials
```

<a id="sym-172762"></a>

## UTutorialStateSettings::SaveProgress

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStateSettings.cpp, строка 130 · function

```
void UTutorialStateSettings::SaveProgress()
```

AST · строки 130–140

```
132 Вызывает TutorialsProgress.Empty()
134 Перебор — for(const auto& ProgressMapEntry : ProgressMap)
136   Вызывает TutorialsProgress.Add(ProgressMapEntry.Value)
139 Вызывает SaveConfig()
```

<a id="sym-172763"></a>

## UTutorialStateSettings::ClearProgress

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStateSettings.cpp, строка 142 · function

```
void UTutorialStateSettings::ClearProgress()
```

AST · строки 142–149

```
144 Вызывает ProgressMap.Empty()
145 Вызывает TutorialsProgress.Empty()
146 Записывает в bDismissedAllTutorials значение false
148 Вызывает SaveConfig()
```

<a id="sym-172764"></a>

## FTutorialProgress::FTutorialProgress

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStateSettings.h, строка 19 · function

```
GENERATED_USTRUCT_BODY () FTutorialProgress::FTutorialProgress()
```

AST · строки 19–24

```
20 Инициализирует — : CurrentStage(0) , bUserDismissed(false) , bUserDismissedThisSession(false)
23 Пустое тело функции.
```

<a id="sym-172765"></a>

## UTutorialStateSettings::PostInitProperties

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStateSettings.h, строка 49 · prototype

```
void UTutorialStateSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0173.md#sym-172753)

Комментарий исходника

```
UObject interface
```

<a id="sym-172766"></a>

## UTutorialStateSettings::ClearProgress

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStateSettings.h, строка 52 · prototype

```
void UTutorialStateSettings::ClearProgress()
```

[Разбор связанной реализации](symbols-0173.md#sym-172763)

Комментарий исходника

```
Reset the progress and completion sate of all tutorials
```

<a id="sym-172767"></a>

## UTutorialStateSettings::GetProgress

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStateSettings.h, строка 55 · prototype

```
int32 UTutorialStateSettings::GetProgress(UEditorTutorial * InTutorial,bool & bOutHaveSeenTutorial) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172754)

Комментарий исходника

```
Get the recorded progress of the pass-in tutorial
```

<a id="sym-172768"></a>

## UTutorialStateSettings::HaveSeenTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStateSettings.h, строка 58 · prototype

```
bool UTutorialStateSettings::HaveSeenTutorial(UEditorTutorial * InTutorial) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172755)

Комментарий исходника

```
Check if we have seen the passed-in tutorial before
```

<a id="sym-172769"></a>

## UTutorialStateSettings::HaveCompletedTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStateSettings.h, строка 61 · prototype

```
bool UTutorialStateSettings::HaveCompletedTutorial(UEditorTutorial * InTutorial) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172756)

Комментарий исходника

```
Check if completed the passed in tutorial (i.e. seen all of its stages)
```

<a id="sym-172770"></a>

## UTutorialStateSettings::DismissTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStateSettings.h, строка 64 · prototype

```
void UTutorialStateSettings::DismissTutorial(UEditorTutorial * InTutorial,bool bDismissAcrossSessions)
```

[Разбор связанной реализации](symbols-0173.md#sym-172758)

Комментарий исходника

```
Flag a tutorial as dismissed
```

<a id="sym-172771"></a>

## UTutorialStateSettings::IsTutorialDismissed

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStateSettings.h, строка 67 · prototype

```
bool UTutorialStateSettings::IsTutorialDismissed(UEditorTutorial * InTutorial) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172759)

Комментарий исходника

```
Check if a tutorial has been dismissed
```

<a id="sym-172772"></a>

## UTutorialStateSettings::RecordProgress

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStateSettings.h, строка 70 · prototype

```
void UTutorialStateSettings::RecordProgress(UEditorTutorial * InTutorial,int32 CurrentStage)
```

[Разбор связанной реализации](symbols-0173.md#sym-172757)

Комментарий исходника

```
Record the progress of the passed-in tutorial
```

<a id="sym-172773"></a>

## UTutorialStateSettings::SaveProgress

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStateSettings.h, строка 73 · prototype

```
void UTutorialStateSettings::SaveProgress()
```

[Разбор связанной реализации](symbols-0173.md#sym-172762)

Комментарий исходника

```
Save the progress of all our tutorials
```

<a id="sym-172774"></a>

## UTutorialStateSettings::DismissAllTutorials

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStateSettings.h, строка 76 · prototype

```
void UTutorialStateSettings::DismissAllTutorials()
```

[Разбор связанной реализации](symbols-0173.md#sym-172760)

Комментарий исходника

```
Dismiss all tutorials, used by right-click option on scholar cap button (STutorialButton)
```

<a id="sym-172775"></a>

## UTutorialStateSettings::AreAllTutorialsDismissed

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStateSettings.h, строка 79 · prototype

```
bool UTutorialStateSettings::AreAllTutorialsDismissed()
```

[Разбор связанной реализации](symbols-0173.md#sym-172761)

Комментарий исходника

```
Returns true if user has dismissed tutorials
```

<a id="sym-172776"></a>

## FTutorialContentCustomization::MakeInstance

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 33 · function

```
TSharedRef<IPropertyTypeCustomization> FTutorialContentCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FTutorialContentCustomization . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает MakeShareable( new FTutorialContentCustomization )
```

<a id="sym-172777"></a>

## FTutorialContentCustomization::CustomizeHeader

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 38 · function

```
void FTutorialContentCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 38–190

```
40 Объявляет — TSharedPtr<IPropertyHandle> TypeProperty = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTutorialContent, Type));
41 Объявляет — TSharedPtr<IPropertyHandle> ContentProperty = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTutorialContent, Content));
42 Объявляет — TSharedPtr<IPropertyHandle> ExcerptNameProperty = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTutorialContent, ExcerptName));
43 Объявляет — TSharedPtr<IPropertyHandle> TextProperty = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTutorialContent, Text));
46 Операция — struct Local { static EVisibility GetContentVisibility(TSharedPtr<IPropertyHandle> InPropertyHandle) { check(InPropertyHandle.IsValid()); uint8 Value = 0; if(InPropertyHandle->GetValue(Value) == FPropertyAccess::Success) { const ETutorialContent::Type EnumValue = (ETutorialContent::Type)Value; return (EnumValue == ETutorialContent::UDNExcerpt) ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; } static EVisibility GetExcerptNameVisibility(TSharedPtr<IPropertyHandle> InPropertyHandle) { check(InPropertyHandle.IsValid()); uint8 Value = 0; if(InPropertyHandle->GetValue(Value) == FPropertyAccess::Success) { const ETutorialContent::Type EnumValue = (ETutorialContent::Type)Value; return (EnumValue == ETutorialContent::UDNExcerpt) ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; } static EVisibility GetTextVisibility(TSharedPtr<IPropertyHandle> InPropertyHandle) { check(InPropertyHandle.IsValid()); uint8 Value = 0; if(InPropertyHandle->GetValue(Value) == FPropertyAccess::Success) { const ETutorialContent::Type EnumValue = (ETutorialContent::Type)Value; return (EnumValue == ETutorialContent::Text) ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; } static EVisibility GetRichTextVisibility(TSharedPtr<IPropertyHandle> InPropertyHandle) { check(InPropertyHandle.IsValid()); uint8 Value = 0; if(InPropertyHandle->GetValue(Value) == FPropertyAccess::Success) { const ETutorialContent::Type EnumValue = (ETutorialContent::Type)Value; return (EnumValue == ETutorialContent::RichText) ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; } static FText GetValueAsText(TSharedPtr<IPropertyHandle> InPropertyHandle) { FText Text; if( InPropertyHandle->GetValueAsFormattedText( Text ) == FPropertyAccess::MultipleValues ) { Text = NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values"); } return Text; } static void OnTextCommitted( const FText& NewText, ETextCommit::Type /*CommitInfo*/, TSharedPtr<IPropertyHandle> InPropertyHandle ) { InPropertyHandle->SetValueFromFormattedString( NewText.ToString() ); } static void OnTextChanged( const FText& NewText, TSharedPtr<IPropertyHandle> InPropertyHandle ) { InPropertyHandle->SetValueFromFormattedString( NewText.ToString() ); } }
127 Операция — HeaderRow .NameContent() [ ContentProperty->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(250.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f) [ TypeProperty->CreatePropertyValueWidget() ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f) [ SNew(SHorizontalBox) .Visibility_Static(&Local::GetContentVisibility, TypeProperty) +SHorizontalBox::Slot() [ ContentProperty->CreatePropertyValueWidget() ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f) [ SNew(SHorizontalBox) .Visibility_Static(&Local::GetExcerptNameVisibility, TypeProperty) +SHorizontalBox::Slot() [ ExcerptNameProperty->CreatePropertyValueWidget() ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f) [ SNew(SHorizontalBox) .Visibility_Static(&Local::GetTextVisibility, TypeProperty) +SHorizontalBox::Slot() [ TextProperty->CreatePropertyValueWidget() ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f) [ SNew(SHorizontalBox) .Visibility_Static(&Local::GetRichTextVisibility, TypeProperty) +SHorizontalBox::Slot() [ SNew(STutorialEditableText) .Text_Static(&Local::GetValueAsText, TextProperty) .OnTextCommitted(FOnTextCommitted::CreateStatic(&Local::OnTextCommitted, TextProperty)) .OnTextChanged(FOnTextChanged::CreateStatic(&Local::OnTextChanged, TextProperty)) ] ] ]
```

<a id="sym-172778"></a>

## FTutorialContentCustomization::CustomizeHeader::Local::GetContentVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 48 · function

```
EVisibility FTutorialContentCustomization::CustomizeHeader::Local::GetContentVisibility(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 48–60

```
50 Вызывает check(InPropertyHandle.IsValid())
52 Объявляет — uint8 Value = 0;
53 Если (InPropertyHandle->GetValue(Value) == FPropertyAccess::Success)
55   Объявляет — const ETutorialContent::Type EnumValue = (ETutorialContent::Type)Value;
56   Возвращает (EnumValue == ETutorialContent::UDNExcerpt) ? EVisibility::Visible : EVisibility::Collapsed
59 Возвращает EVisibility::Collapsed
```

<a id="sym-172779"></a>

## FTutorialContentCustomization::CustomizeHeader::Local::GetExcerptNameVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 62 · function

```
EVisibility FTutorialContentCustomization::CustomizeHeader::Local::GetExcerptNameVisibility(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 62–74

```
64 Вызывает check(InPropertyHandle.IsValid())
66 Объявляет — uint8 Value = 0;
67 Если (InPropertyHandle->GetValue(Value) == FPropertyAccess::Success)
69   Объявляет — const ETutorialContent::Type EnumValue = (ETutorialContent::Type)Value;
70   Возвращает (EnumValue == ETutorialContent::UDNExcerpt) ? EVisibility::Visible : EVisibility::Collapsed
73 Возвращает EVisibility::Collapsed
```

<a id="sym-172780"></a>

## FTutorialContentCustomization::CustomizeHeader::Local::GetTextVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 76 · function

```
EVisibility FTutorialContentCustomization::CustomizeHeader::Local::GetTextVisibility(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 76–88

```
78 Вызывает check(InPropertyHandle.IsValid())
80 Объявляет — uint8 Value = 0;
81 Если (InPropertyHandle->GetValue(Value) == FPropertyAccess::Success)
83   Объявляет — const ETutorialContent::Type EnumValue = (ETutorialContent::Type)Value;
84   Возвращает (EnumValue == ETutorialContent::Text) ? EVisibility::Visible : EVisibility::Collapsed
87 Возвращает EVisibility::Collapsed
```

<a id="sym-172781"></a>

## FTutorialContentCustomization::CustomizeHeader::Local::GetRichTextVisibility

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 90 · function

```
EVisibility FTutorialContentCustomization::CustomizeHeader::Local::GetRichTextVisibility(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 90–102

```
92 Вызывает check(InPropertyHandle.IsValid())
94 Объявляет — uint8 Value = 0;
95 Если (InPropertyHandle->GetValue(Value) == FPropertyAccess::Success)
97   Объявляет — const ETutorialContent::Type EnumValue = (ETutorialContent::Type)Value;
98   Возвращает (EnumValue == ETutorialContent::RichText) ? EVisibility::Visible : EVisibility::Collapsed
101 Возвращает EVisibility::Collapsed
```

<a id="sym-172782"></a>

## FTutorialContentCustomization::CustomizeHeader::Local::GetValueAsText

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 104 · function

```
FText FTutorialContentCustomization::CustomizeHeader::Local::GetValueAsText(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 104–114

```
106 Объявляет — FText Text;
108 Если ( InPropertyHandle->GetValueAsFormattedText( Text ) == FPropertyAccess::MultipleValues )
110   Записывает в Text значение NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")
113 Возвращает Text
```

<a id="sym-172783"></a>

## FTutorialContentCustomization::CustomizeHeader::Local::OnTextCommitted

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 116 · function

```
void FTutorialContentCustomization::CustomizeHeader::Local::OnTextCommitted(const FText & NewText,ETextCommit::Type,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 116–119

```
118 Вызывает InPropertyHandle->SetValueFromFormattedString( NewText.ToString() )
```

<a id="sym-172784"></a>

## FTutorialContentCustomization::CustomizeHeader::Local::OnTextChanged

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 121 · function

```
void FTutorialContentCustomization::CustomizeHeader::Local::OnTextChanged(const FText & NewText,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 121–124

```
123 Вызывает InPropertyHandle->SetValueFromFormattedString( NewText.ToString() )
```

<a id="sym-172785"></a>

## FTutorialContentCustomization::CustomizeChildren

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 192 · function

```
void FTutorialContentCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 192–195

```
193 Пустое тело функции.
```

<a id="sym-172786"></a>

## SWidgetPickerFloatingWindow::SLATE_BEGIN_ARGS

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 200 · function

```
SWidgetPickerFloatingWindow::SLATE_BEGIN_ARGS(SWidgetPickerFloatingWindow)
```

AST · строки 200–200

```
200 Пустое тело функции.
```

<a id="sym-172787"></a>

## SWidgetPickerFloatingWindow::SLATE_ARGUMENT

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 202 · function

```
SWidgetPickerFloatingWindow::SLATE_ARGUMENT(TWeakPtr<SWindow>,ParentWindow)
```

Границы Ctags · строки 202–222

```
210 Записывает в StructPropertyHandle значение InStructPropertyHandle
211 Записывает в PickPropertyHandle значение InPickPropertyHandle
213 Записывает в ParentWindow значение InArgs._ParentWindow
214 Записывает в SpecificWidgetType значение InArgs._SpecificWidgetType
215 Записывает в FriendlyNameProperty значение InArgs._FriendlyNameProperty
217 Операция — ChildSlot [ SNew(SToolTip) .Text(this, &SWidgetPickerFloatingWindow::GetPickerStatusText) ]
```

<a id="sym-172788"></a>

## SWidgetPickerFloatingWindow::GetPickedWidgetName

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 225 · function

```
FName SWidgetPickerFloatingWindow::GetPickedWidgetName()
```

AST · строки 225–228

```
227 Возвращает PickedWidgetName
```

<a id="sym-172789"></a>

## SWidgetPickerFloatingWindow::GetPickableNameForWidget

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 237 · function

```
FName SWidgetPickerFloatingWindow::GetPickableNameForWidget(TSharedRef<SWidget> InWidget) const
```

AST · строки 237–267

```
239 Объявляет — FName PickableName;
240 Если (InWidget->GetTag() != NAME_None)
242   Записывает в PickableName значение InWidget->GetTag()
244 Иначе
247   Объявляет — TSharedPtr<FTagMetaData> WidgetMetaData = InWidget->GetMetaData<FTagMetaData>();
248   Если (WidgetMetaData.IsValid())
250     Записывает в PickableName значение WidgetMetaData->Tag
252   Иначе
252     Если (SpecificWidgetType != NAME_None)
254       Объявляет — FName TheType = InWidget->GetType();
255       Если (TheType == SpecificWidgetType)
257         Если (SpecificWidgetType == FName("SDockTab"))
259           Объявляет — TSharedRef<SDockTab> DockTab = StaticCastSharedRef<SDockTab>(InWidget);
260           Объявляет — FString TabIdent = DockTab.Get().GetLayoutIdentifier().ToString();
261           Записывает в PickableName значение FName(*TabIdent)
266 Возвращает PickableName
```

<a id="sym-172790"></a>

## SWidgetPickerFloatingWindow::Tick

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 270 · function

```
void SWidgetPickerFloatingWindow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 270–296

```
272 Записывает в PickedWidgetName значение NAME_None
273 Вызывает PickedAllMetaData.Reset()
275 Объявляет — FWidgetPath Path = FSlateApplication::Get().LocateWindowUnderMouse(FSlateApplication::Get().GetCursorPos(), FSlateApplication::Get().GetInteractiveTopLevelWindows(), true);
277 Цикл — for(int32 PathIndex = Path.Widgets.Num() - 1; PathIndex >= 0; PathIndex--)
279   Объявляет — TSharedRef<SWidget> PathWidget = Path.Widgets[PathIndex].Widget;
281   Записывает в PickedWidgetName значение GetPickableNameForWidget(PathWidget)
282   Если (PickedWidgetName != NAME_None)
284     Записывает в PickedAllMetaData значение PathWidget->GetAllMetaData<FTagMetaData>()
285     Выходит из ближайшего цикла или switch — break;
290 Вызывает FSlateApplication::Get().SetKeyboardFocus(SharedThis(this), EFocusCause::SetDirectly)
291 Если (ParentWindow.IsValid())
294   Вызывает ParentWindow.Pin()->MoveWindowTo(FSlateApplication::Get().GetCursorPos() + FSlateApplication::Get().GetCursorSize())
```

<a id="sym-172791"></a>

## SWidgetPickerFloatingWindow::GetPickerStatusText

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 298 · function

```
FText SWidgetPickerFloatingWindow::GetPickerStatusText() const
```

AST · строки 298–301

```
300 Возвращает FText::Format(LOCTEXT("TootipHint", "{0} (Esc to pick)"), FText::FromName(PickedWidgetName))
```

<a id="sym-172792"></a>

## SWidgetPickerFloatingWindow::OnKeyDown

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 303 · function

```
FReply SWidgetPickerFloatingWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 303–380

```
305 Если (InKeyEvent.GetKey() == EKeys::Escape)
307   Если ( InKeyEvent.IsLeftControlDown() == false )
310     Вызывает check(PickPropertyHandle.IsValid())
311     Вызывает PickPropertyHandle->SetValue(PickedWidgetName)
313     Объявляет — TSharedPtr<IPropertyHandle> TypeProperty = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTutorialContentAnchor, Type));
314     Вызывает TypeProperty->SetValue((uint8)ETutorialAnchorIdentifier::NamedWidget)
316     Объявляет — FString FriendlyNameToSet = PickedWidgetName.ToString();
319     Вызывает StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTutorialContentAnchor, GUIDString))->SetValue(FString())
320     Вызывает StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTutorialContentAnchor, OuterName))->SetValue(FString())
321     Вызывает StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTutorialContentAnchor, TabToFocusOrOpen))->SetValue(FString())
324     Если ((SpecificWidgetType.IsValid() == true) && (SpecificWidgetType != NAME_None))
326       Если (SpecificWidgetType == FName("SDockTab"))
328         Вызывает StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTutorialContentAnchor, TabToFocusOrOpen))->SetValue(PickedWidgetName)
332     Перебор — for (const auto& MetaDataEntry : PickedAllMetaData)
334       Если (MetaDataEntry->IsOfType<FGraphNodeMetaData>())
336         Объявляет — TSharedRef<FGraphNodeMetaData> GraphNodeMeta = StaticCastSharedRef<FGraphNodeMetaData>(MetaDataEntry);
337         Вызывает StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTutorialContentAnchor, GUIDString))->SetValue(GraphNodeMeta->GUID.ToString())
338         Вызывает StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTutorialContentAnchor, OuterName))->SetValue(GraphNodeMeta->OuterName)
339         Вызывает StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTutorialContentAnchor, FriendlyName))->SetValue(GraphNodeMeta->FriendlyName)
341       Иначе
341         Если (MetaDataEntry->IsOfType<FTutorialMetaData>())
343           Объявляет — TSharedRef<FTutorialMetaData> TutorialMeta = StaticCastSharedRef<FTutorialMetaData>(MetaDataEntry);
344           Записывает в FriendlyNameToSet значение TutorialMeta->FriendlyName
347           Если ((SpecificWidgetType.IsValid() == true) && (SpecificWidgetType != NAME_None))
349             Вызывает StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTutorialContentAnchor, TabToFocusOrOpen))->SetValue(TutorialMeta->TabTypeToOpen)
352         Иначе
354           Объявляет — TSharedRef<FTagMetaData> GraphNodeMeta = StaticCastSharedRef<FTagMetaData>(MetaDataEntry);
355           Записывает в FriendlyNameToSet значение GraphNodeMeta->Tag.ToString()
359       Если (FriendlyNameProperty.IsValid())
361         Вызывает FriendlyNameProperty->SetValue(FriendlyNameToSet)
367   Записывает в PickedWidgetName значение NAME_None
368   Вызывает PickedAllMetaData.Reset()
370   Если (ParentWindow.IsValid())
372     Вызывает FSlateApplication::Get().RequestDestroyWindow(ParentWindow.Pin().ToSharedRef())
373     Вызывает ParentWindow.Reset()
376   Возвращает FReply::Handled()
379 Возвращает FReply::Unhandled()
```

<a id="sym-172793"></a>

## SWidgetPickerFloatingWindow::SupportsKeyboardFocus

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 383 · function

```
bool SWidgetPickerFloatingWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 383–386

```
385 Возвращает true
```

<a id="sym-172794"></a>

## SWidgetPicker::SLATE_BEGIN_ARGS

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 415 · function

```
SWidgetPicker::SLATE_BEGIN_ARGS(SWidgetPicker)
```

AST · строки 415–415

```
415 Пустое тело функции.
```

<a id="sym-172795"></a>

## SWidgetPicker::SLATE_ARGUMENT

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 417 · function

```
SWidgetPicker::SLATE_ARGUMENT(FName,SpecificWidgetType)
```

Границы Ctags · строки 417–432

```
426 Если (PickerWindow.IsValid() && FSlateApplication::IsInitialized())
428   Вызывает FSlateApplication::Get().RequestDestroyWindow(PickerWindow.Pin().ToSharedRef())
429   Вызывает PickerWindow.Reset()
430   Вызывает PickerWidget.Reset()
```

<a id="sym-172796"></a>

## SWidgetPicker::Construct

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 434 · function

```
void SWidgetPicker::Construct(const FArguments & InArgs,TSharedRef<class IPropertyHandle> InStructPropertyHandle,TSharedRef<class IPropertyHandle> InPickPropertyHandle,IPropertyTypeCustomizationUtils * InStructCustomizationUtils)
```

AST · строки 434–470

```
436 Записывает в StructPropertyHandle значение InStructPropertyHandle
437 Записывает в PickPropertyHandle значение InPickPropertyHandle
439 Записывает в SpecificWidgetType значение InArgs._SpecificWidgetType
440 Записывает в FriendlyNameProperty значение InArgs._FriendlyNameProperty
442 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SWidgetPicker::HandlePickerStatusText) .Font(InStructCustomizationUtils->GetRegularFont()) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "HoverHintOnly" ) .OnClicked( this, &SWidgetPicker::OnClicked ) .ContentPadding(4.0f) .ForegroundColor( FSlateColor::UseForeground() ) .IsFocusable(false) [ SNew( SImage ) .Image( FAppStyle::GetBrush("Icons.EyeDropper") ) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ] ]
```

<a id="sym-172797"></a>

## SWidgetPicker::OnClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 473 · function

```
FReply SWidgetPicker::OnClicked()
```

AST · строки 473–505

```
476 Если (!PickerWindow.IsValid())
478   Объявляет — TSharedRef<SWindow> NewWindow = SWindow::MakeCursorDecorator();
479   Вызывает NewWindow->MoveWindowTo(FSlateApplication::Get().GetCursorPos())
480   Записывает в PickerWindow значение NewWindow
482   Вызывает NewWindow->SetContent( SAssignNew(PickerWidget, SWidgetPickerFloatingWindow, StructPropertyHandle.ToSharedRef(), PickPropertyHandle.ToSharedRef()) .ParentWindow(NewWindow) .SpecificWidgetType(SpecificWidgetType) .FriendlyNameProperty(FriendlyNameProperty) )
489   Объявляет — TSharedPtr<SWindow> RootWindow = FGlobalTabmanager::Get()->GetRootWindow();
490   Если (RootWindow.IsValid())
492     Вызывает FSlateApplication::Get().AddWindowAsNativeChild(NewWindow, RootWindow.ToSharedRef())
494   Иначе
496     Вызывает FSlateApplication::Get().AddWindow(NewWindow)
499   Объявляет — FIntroTutorials& IntroTutorials = FModuleManager::Get().GetModuleChecked<FIntroTutorials>("IntroTutorials");
500   Вызывает IntroTutorials.OnIsPicking().BindSP(this, &SWidgetPicker::OnIsPicking)
501   Вызывает IntroTutorials.OnValidatePickingCandidate().BindSP(this, &SWidgetPicker::OnValidatePickingCandidate)
504 Возвращает FReply::Handled()
```

<a id="sym-172798"></a>

## SWidgetPicker::HandlePickerStatusText

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 507 · function

```
FText SWidgetPicker::HandlePickerStatusText() const
```

AST · строки 507–527

```
509 Если (PickPropertyHandle.IsValid())
511   Объявляет — FString WidgetValue;
512   Вызывает PickPropertyHandle->GetValue(WidgetValue)
514   Если (FriendlyNameProperty.IsValid())
516     Объявляет — FString FriendlyName;
517     Вызывает FriendlyNameProperty->GetValue(FriendlyName)
518     Если (FriendlyName.IsEmpty() == false)
520       Записывает в WidgetValue значение FriendlyName
524   Возвращает FText::FromString(WidgetValue)
526 Возвращает FText()
```

<a id="sym-172799"></a>

## SWidgetPicker::MakeFriendlyStringFromName

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 529 · function

```
FText SWidgetPicker::MakeFriendlyStringFromName(const FString & WidgetName) const
```

AST · строки 529–544

```
532 Если (WidgetName == "None")
534   Возвращает FText::FromName(*WidgetName)
537 Объявляет — FString FriendlyName;
538 Вызывает StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTutorialContentAnchor, FriendlyName))->GetValue(FriendlyName)
539 Если (FriendlyName.IsEmpty()==false)
541   Возвращает FText::FromName(*FriendlyName)
543 Возвращает FText::FromName(*WidgetName)
```

<a id="sym-172800"></a>

## SWidgetPicker::OnIsPicking

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 546 · function

```
bool SWidgetPicker::OnIsPicking(FName & OutWidgetNameToHighlight) const
```

AST · строки 546–555

```
548 Если (PickerWidget.IsValid())
550   Записывает в OutWidgetNameToHighlight значение PickerWidget.Pin()->GetPickedWidgetName()
551   Возвращает true
554 Возвращает false
```

<a id="sym-172801"></a>

## SWidgetPicker::OnValidatePickingCandidate

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 557 · function

```
bool SWidgetPicker::OnValidatePickingCandidate(TSharedRef<SWidget> InWidget,FName & OutWidgetNameToHighlight,bool & bOutShouldHighlight) const
```

AST · строки 557–588

```
559 Объявляет — bool bIsPicking = false;
560 Записывает в bOutShouldHighlight значение false
561 Объявляет — TSharedPtr<FTagMetaData> WidgetMetaData = InWidget->GetMetaData<FTagMetaData>();
562 Объявляет — const FName WidgetTag = (WidgetMetaData.IsValid() && WidgetMetaData->Tag.IsValid()) ? WidgetMetaData->Tag : InWidget->GetTag();
563 Если (PickerWidget.IsValid())
566   Если ((WidgetTag != NAME_None) )
568     Записывает в bIsPicking значение true
570   Если (SpecificWidgetType != NAME_None)
572     Записывает в bIsPicking значение InWidget->GetType() == SpecificWidgetType
576   Если (bIsPicking == true)
578     Записывает в OutWidgetNameToHighlight значение PickerWidget.Pin()->GetPickedWidgetName()
579     Объявляет — FName InPickableName = PickerWidget.Pin()->GetPickableNameForWidget(InWidget);
581     Если (InPickableName == OutWidgetNameToHighlight)
583       Записывает в bOutShouldHighlight значение true
587 Возвращает bIsPicking
```

<a id="sym-172802"></a>

## FTutorialContentAnchorCustomization::MakeInstance

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 610 · function

```
TSharedRef<IPropertyTypeCustomization> FTutorialContentAnchorCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FTutorialContentAnchorCustomization . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 610–613

```
612 Возвращает MakeShareable( new FTutorialContentAnchorCustomization )
```

<a id="sym-172803"></a>

## FTutorialContentAnchorCustomization::CustomizeHeader

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 615 · function

```
void FTutorialContentAnchorCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 615–671

```
617 Объявляет — TSharedPtr<IPropertyHandle> DrawHighlightProperty = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTutorialContentAnchor, bDrawHighlight));
618 Объявляет — TSharedPtr<IPropertyHandle> WidgetNameProperty = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTutorialContentAnchor, WrapperIdentifier));
619 Объявляет — TSharedPtr<IPropertyHandle> TabToFocusProperty = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTutorialContentAnchor, TabToFocusOrOpen));
620 Объявляет — TSharedPtr<IPropertyHandle> FriendlyNameProperty = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTutorialContentAnchor, FriendlyName));
622 Операция — HeaderRow .NameContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f) [ InStructPropertyHandle->CreatePropertyNameWidget() ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f) [ DrawHighlightProperty->CreatePropertyNameWidget() ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f) [ TabToFocusProperty->CreatePropertyNameWidget() ] ] .ValueContent() .MinDesiredWidth(250.0f) .MaxDesiredWidth(500.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f) [ SNew(SWidgetPicker, InStructPropertyHandle, WidgetNameProperty.ToSharedRef(), &StructCustomizationUtils) .FriendlyNameProperty(FriendlyNameProperty) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f) [ DrawHighlightProperty->CreatePropertyValueWidget() ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f) [ SNew(SWidgetPicker, InStructPropertyHandle, TabToFocusProperty.ToSharedRef(), &StructCustomizationUtils) .SpecificWidgetType("SDockTab") ] ]
```

<a id="sym-172804"></a>

## FTutorialContentAnchorCustomization::CustomizeChildren

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.cpp, строка 673 · function

```
void FTutorialContentAnchorCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 673–676

```
674 Пустое тело функции.
```

<a id="sym-172805"></a>

## FTutorialContentCustomization::MakeInstance

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.h, строка 12 · prototype

```
TSharedRef<IPropertyTypeCustomization> FTutorialContentCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0173.md#sym-172776)

<a id="sym-172806"></a>

## FTutorialContentCustomization::CustomizeHeader

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.h, строка 15 · prototype

```
void FTutorialContentCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0173.md#sym-172777)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-172807"></a>

## FTutorialContentCustomization::CustomizeChildren

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.h, строка 16 · prototype

```
void FTutorialContentCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0173.md#sym-172785)

<a id="sym-172808"></a>

## FTutorialContentAnchorCustomization::MakeInstance

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.h, строка 23 · prototype

```
TSharedRef<IPropertyTypeCustomization> FTutorialContentAnchorCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0173.md#sym-172802)

<a id="sym-172809"></a>

## FTutorialContentAnchorCustomization::CustomizeHeader

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.h, строка 26 · prototype

```
void FTutorialContentAnchorCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0173.md#sym-172803)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-172810"></a>

## FTutorialContentAnchorCustomization::CustomizeChildren

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialStructCustomization.h, строка 27 · prototype

```
void FTutorialContentAnchorCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0173.md#sym-172804)

<a id="sym-172811"></a>

## FTextStyleDecorator::Create

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.cpp, строка 42 · function

```
TSharedRef<FTextStyleDecorator> FTextStyleDecorator::Create()
```

AST · строки 42–45

```
44 Возвращает MakeShareable(new FTextStyleDecorator())
```

<a id="sym-172812"></a>

## FTextStyleDecorator::~FTextStyleDecorator

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.cpp, строка 47 · function

```
FTextStyleDecorator::~FTextStyleDecorator()
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-172813"></a>

## FTextStyleDecorator::Supports

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.cpp, строка 51 · function

```
bool FTextStyleDecorator::Supports(const FTextRunParseResults & RunParseResult,const FString & Text) const
```

AST · строки 51–54

```
53 Возвращает (RunParseResult.Name == TEXT("TextStyle"))
```

<a id="sym-172814"></a>

## FTextStyleDecorator::Create

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.cpp, строка 56 · function

```
TSharedRef<ISlateRun> FTextStyleDecorator::Create(const TSharedRef<class FTextLayout> & TextLayout,const FTextRunParseResults & RunParseResult,const FString & OriginalText,const TSharedRef<FString> & InOutModelText,const ISlateStyle * Style)
```

AST · строки 56–70

```
58 Объявляет — FRunInfo RunInfo(RunParseResult.Name);
59 Перебор — for(const TPair<FString, FTextRange>& Pair : RunParseResult.MetaData)
61   Вызывает RunInfo.MetaData.Add(Pair.Key, OriginalText.Mid(Pair.Value.BeginIndex, Pair.Value.EndIndex - Pair.Value.BeginIndex))
64 Объявляет — FTextRange ModelRange;
65 Записывает в ModelRange.BeginIndex значение InOutModelText->Len()
66 Обновляет *InOutModelText операцией += с OriginalText.Mid(RunParseResult.ContentRange.BeginIndex, RunParseResult.ContentRange.EndIndex - RunParseResult.ContentRange.BeginIndex)
67 Записывает в ModelRange.EndIndex значение InOutModelText->Len()
69 Возвращает FSlateTextRun::Create(RunInfo, InOutModelText, FTextStyleAndName::CreateTextBlockStyle(RunInfo), ModelRange)
```

<a id="sym-172815"></a>

## OnBrowserLinkClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.cpp, строка 74 · function

```
void OnBrowserLinkClicked(const FSlateHyperlinkRun::FMetadata & Metadata)
```

AST · строки 74–89

```
76 Объявляет — const FString* Url = Metadata.Find(TEXT("href"));
77 Если (Url)
79   Если ( FEngineAnalytics::IsAvailable() )
81     Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
82     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("BrowserLink"), *Url))
84     Вызывает FEngineAnalytics::GetProvider().RecordEvent( TEXT("Rocket.Tutorials.BrowserLinkClicked"), EventAttributes )
87   Вызывает FPlatformProcess::LaunchURL(**Url, nullptr, nullptr)
```

<a id="sym-172816"></a>

## OnDocLinkClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.cpp, строка 91 · function

```
void OnDocLinkClicked(const FSlateHyperlinkRun::FMetadata & Metadata)
```

AST · строки 91–106

```
93 Объявляет — const FString* Url = Metadata.Find(TEXT("href"));
94 Если (Url)
96   Если ( FEngineAnalytics::IsAvailable() )
98     Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
99     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("DocLink"), *Url))
101     Вызывает FEngineAnalytics::GetProvider().RecordEvent( TEXT("Rocket.Tutorials.DocLinkClicked"), EventAttributes )
104   Вызывает IDocumentation::Get()->Open(*Url, FDocumentationSourceInfo(TEXT("tutorials")))
```

<a id="sym-172817"></a>

## ParseTutorialLink

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.cpp, строка 108 · function

```
void ParseTutorialLink(const FString & InternalLink)
```

AST · строки 108–125

```
110 Объявляет — UBlueprint* Blueprint = LoadObject<UBlueprint>(nullptr, *InternalLink);
111 Если (Blueprint && Blueprint->GeneratedClass)
113   Объявляет — FIntroTutorials& IntroTutorials = FModuleManager::GetModuleChecked<FIntroTutorials>(TEXT("IntroTutorials"));
114   Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
115   Вызывает IntroTutorials.LaunchTutorial(Blueprint->GeneratedClass->GetDefaultObject<UEditorTutorial>(), IIntroTutorials::ETutorialStartType::TST_RESTART, MainFrameModule.GetParentWindow())
117   Если ( FEngineAnalytics::IsAvailable() )
119     Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
120     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("TutorialLink"), InternalLink))
122     Вызывает FEngineAnalytics::GetProvider().RecordEvent( TEXT("Rocket.Tutorials.TutorialLinkClicked"), EventAttributes )
```

<a id="sym-172818"></a>

## OnTutorialLinkClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.cpp, строка 127 · function

```
void OnTutorialLinkClicked(const FSlateHyperlinkRun::FMetadata & Metadata)
```

AST · строки 127–134

```
129 Объявляет — const FString* Url = Metadata.Find(TEXT("href"));
130 Если (Url)
132   Вызывает ParseTutorialLink(*Url)
```

<a id="sym-172819"></a>

## ParseCodeLink

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.cpp, строка 136 · function

```
void ParseCodeLink(const FString & InternalLink)
```

AST · строки 136–195

```
139 Объявляет — static const FString ProjectSpecifier(TEXT("[PROJECTPATH]"));
140 Объявляет — static const FString ProjectPathSpecifier(TEXT("[PROJECT]"));
141 Объявляет — static const FString EnginePathSpecifier(TEXT("[ENGINEPATH]"));
143 Объявляет — FString Path;
144 Объявляет — int32 Line = 0;
145 Объявляет — int32 Col = 0;
147 Объявляет — TArray<FString> Tokens;
148 Вызывает InternalLink.ParseIntoArray(Tokens, TEXT(","), 0)
149 Объявляет — int32 TokenStringsCount = Tokens.Num();
150 Если (TokenStringsCount > 0)
152   Записывает в Path значение Tokens[0]
154 Если (TokenStringsCount > 1)
156   Вызывает TTypeFromString<int32>::FromString(Line, *Tokens[1])
158 Если (TokenStringsCount > 2)
160   Вызывает TTypeFromString<int32>::FromString(Col, *Tokens[2])
163 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
164 Объявляет — ISourceCodeAccessor& SourceCodeAccessor = SourceCodeAccessModule.GetAccessor();
166 Если (Path.Contains(EnginePathSpecifier) == true)
169   Вызывает Path.ReplaceInline(*EnginePathSpecifier, *FPaths::EngineDir())
172 Если (Path.Contains(ProjectSpecifier) == true)
175   Вызывает Path.ReplaceInline(*ProjectSpecifier, FApp::GetProjectName())
178 Если (Path.Contains(ProjectPathSpecifier) == true)
181   Вызывает Path.ReplaceInline(*ProjectPathSpecifier, *FPaths::GetProjectFilePath())
184 Записывает в Path значение FPaths::ConvertRelativePathToFull(Path)
186 Вызывает SourceCodeAccessor.OpenFileAtLine(Path, Line, Col)
188 Если ( FEngineAnalytics::IsAvailable() )
190   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
191   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("CodeLink"), InternalLink))
193   Вызывает FEngineAnalytics::GetProvider().RecordEvent( TEXT("Rocket.Tutorials.CodeLinkClicked"), EventAttributes )
```

<a id="sym-172820"></a>

## OnCodeLinkClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.cpp, строка 197 · function

```
void OnCodeLinkClicked(const FSlateHyperlinkRun::FMetadata & Metadata)
```

AST · строки 197–204

```
199 Объявляет — const FString* Url = Metadata.Find(TEXT("href"));
200 Если (Url)
202   Вызывает ParseCodeLink(*Url)
```

<a id="sym-172821"></a>

## ParseAssetLink

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.cpp, строка 206 · function

```
void ParseAssetLink(const FString & InternalLink,const FString * Action)
```

AST · строки 206–231

```
208 Объявляет — UObject* RequiredObject = LoadObject<UObject>(nullptr, *InternalLink);
209 Если (RequiredObject != nullptr)
211   Если (Action && *Action == TEXT("select"))
213     Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
214     Объявляет — TArray<UObject*> AssetToBrowse;
215     Вызывает AssetToBrowse.Add(RequiredObject)
216     Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(AssetToBrowse)
218   Иначе
220     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(RequiredObject)
223   Если ( FEngineAnalytics::IsAvailable() )
225     Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
226     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("AssetLink"), InternalLink))
228     Вызывает FEngineAnalytics::GetProvider().RecordEvent( TEXT("Rocket.Tutorials.AssetLinkClicked"), EventAttributes )
```

<a id="sym-172822"></a>

## OnAssetLinkClicked

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.cpp, строка 233 · function

```
void OnAssetLinkClicked(const FSlateHyperlinkRun::FMetadata & Metadata)
```

AST · строки 233–241

```
235 Объявляет — const FString* Url = Metadata.Find(TEXT("href"));
236 Объявляет — const FString* Action = Metadata.Find(TEXT("action"));
237 Если (Url)
239   Вызывает ParseAssetLink(*Url, Action)
```

<a id="sym-172823"></a>

## OnGenerateDocTooltip

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.cpp, строка 243 · function

```
TSharedRef<IToolTip> OnGenerateDocTooltip(const FSlateHyperlinkRun::FMetadata & Metadata)
```

AST · строки 243–276

```
245 Объявляет — FText DisplayText;
246 Объявляет — const FString* Url = Metadata.Find(TEXT("href"));
247 Если (Url != nullptr)
249   Записывает в DisplayText значение FText::Format(LOCTEXT("DocLinkPattern", "View Documentation: {0}"), FText::FromString(*Url))
251 Иначе
253   Записывает в DisplayText значение LOCTEXT("UnknownLink", "Empty Hyperlink")
256 Объявляет — FString UrlString;
257 Если (Url != nullptr)
259   Записывает в UrlString значение *Url
263 Если (UrlString.Len() > 0 && !UrlString.StartsWith(TEXT("Shared")))
265   Записывает в UrlString значение FString(TEXT("Shared")) / UrlString
268 Объявляет — FString ExcerptString;
269 Объявляет — const FString* Excerpt = Metadata.Find(TEXT("excerpt"));
270 Если (Excerpt != nullptr)
272   Записывает в ExcerptString значение *Excerpt
275 Возвращает IDocumentation::Get()->CreateToolTip(DisplayText, nullptr, UrlString, ExcerptString)
```

<a id="sym-172824"></a>

## OnGetAssetTooltipText

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.cpp, строка 278 · function

```
FText OnGetAssetTooltipText(const FSlateHyperlinkRun::FMetadata & Metadata)
```

AST · строки 278–288

```
280 Объявляет — const FString* Url = Metadata.Find(TEXT("href"));
281 Если (Url != nullptr)
283   Объявляет — const FString* Action = Metadata.Find(TEXT("action"));
284   Возвращает FText::Format(LOCTEXT("AssetLinkPattern", "{0} asset: {1}"), (Action == nullptr || *Action == TEXT("select")) ? LOCTEXT("AssetOpenDesc", "Open") : LOCTEXT("AssetFindDesc", "Find"), FText::FromString(*Url))
287 Возвращает LOCTEXT("InvalidAssetLink", "Invalid Asset Link")
```

<a id="sym-172825"></a>

## OnGetCodeTooltipText

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.cpp, строка 290 · function

```
FText OnGetCodeTooltipText(const FSlateHyperlinkRun::FMetadata & Metadata)
```

AST · строки 290–300

```
292 Объявляет — const FString* Url = Metadata.Find(TEXT("href"));
293 Если (Url != nullptr)
295   Объявляет — const bool bUseShortIDEName = true;
296   Возвращает FText::Format(LOCTEXT("CodeLinkPattern", "Open code in {0}: {1}"), FSourceCodeNavigation::GetSelectedSourceCodeIDE(), FText::FromString(*Url))
299 Возвращает LOCTEXT("InvalidCodeLink", "Invalid Code Link")
```

<a id="sym-172826"></a>

## OnGetTutorialTooltipText

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.cpp, строка 302 · function

```
FText OnGetTutorialTooltipText(const FSlateHyperlinkRun::FMetadata & Metadata)
```

AST · строки 302–311

```
304 Объявляет — const FString* Url = Metadata.Find(TEXT("href"));
305 Если (Url != nullptr)
307   Возвращает FText::Format(LOCTEXT("TutorialLinkPattern", "Open tutorial: {0}"), FText::FromString(*Url))
310 Возвращает LOCTEXT("InvalidTutorialLink", "Invalid Tutorial Link")
```

<a id="sym-172827"></a>

## FTutorialText::GetRichTextDecorators

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.cpp, строка 313 · function

```
void FTutorialText::GetRichTextDecorators(bool bForEditing,TArray<TSharedRef<class ITextDecorator>> & OutDecorators)
```

AST · строки 313–334

```
315 Вызывает Initialize()
317 Если (bForEditing)
319   Перебор — for(const auto& HyperlinkDesc : HyperlinkDescs)
321     Вызывает OutDecorators.Add(FHyperlinkDecorator::Create(HyperlinkDesc->Id, HyperlinkDesc->OnClickedDelegate, HyperlinkDesc->TooltipTextDelegate, HyperlinkDesc->TooltipDelegate))
324 Иначе
326   Перебор — for(const auto& HyperlinkDesc : HyperlinkDescs)
328     Вызывает OutDecorators.Add(FTutorialHyperlinkDecorator::Create(HyperlinkDesc->Id, HyperlinkDesc->OnClickedDelegate, HyperlinkDesc->TooltipTextDelegate, HyperlinkDesc->TooltipDelegate))
332 Вызывает OutDecorators.Add(FTextStyleDecorator::Create())
333 Вызывает OutDecorators.Add(FTutorialImageDecorator::Create())
```

<a id="sym-172828"></a>

## FTutorialText::Initialize

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.cpp, строка 336 · function

```
void FTutorialText::Initialize()
```

AST · строки 336–382

```
338 Если (HyperlinkDescs.Num() == 0)
340   Записывает в HyperlinkDescs значение { MakeShareable(new FHyperlinkTypeDesc( EHyperlinkType::Browser, LOCTEXT("BrowserLinkTypeLabel", "URL"), LOCTEXT("BrowserLinkTypeTooltip", "A link that opens a browser window (e.g. http://www.unrealengine.com)"), TEXT("browser"), FSlateHyperlinkRun::FOnClick::CreateStatic(&OnBrowserLinkClicked))), MakeShareable(new FHyperlinkTypeDesc( EHyperlinkType::UDN, LOCTEXT("UDNLinkTypeLabel", "UDN"), LOCTEXT("UDNLinkTypeTooltip", "A link that opens some UDN documentation (e.g. /Engine/Blueprints/UserGuide/Types/ClassBlueprint)"), TEXT("udn"), FSlateHyperlinkRun::FOnClick::CreateStatic(&OnDocLinkClicked), FSlateHyperlinkRun::FOnGetTooltipText(), FSlateHyperlinkRun::FOnGenerateTooltip::CreateStatic(&OnGenerateDocTooltip))), MakeShareable(new FHyperlinkTypeDesc( EHyperlinkType::Asset, LOCTEXT("AssetLinkTypeLabel", "Asset"), LOCTEXT("AssetLinkTypeTooltip", "A link that opens an asset (e.g. /Game/StaticMeshes/SphereMesh.SphereMesh)"), TEXT("asset"), FSlateHyperlinkRun::FOnClick::CreateStatic(&OnAssetLinkClicked), FSlateHyperlinkRun::FOnGetTooltipText::CreateStatic(&OnGetAssetTooltipText))), MakeShareable(new FHyperlinkTypeDesc( EHyperlinkType::Code, LOCTEXT("CodeLinkTypeLabel", "Code"), LOCTEXT("CodeLinkTypeTooltip", "A link that opens code in your selected IDE.\nFor example: [PROJECTPATH]/Private/SourceFile.cpp,1,1.\nThe numbers correspond to line number and column number.\nYou can use [PROJECT], [PROJECTPATH] and [ENGINEPATH] tags to make paths."), TEXT("code"), FSlateHyperlinkRun::FOnClick::CreateStatic(&OnCodeLinkClicked), FSlateHyperlinkRun::FOnGetTooltipText::CreateStatic(&OnGetCodeTooltipText))), MakeShareable(new FHyperlinkTypeDesc( EHyperlinkType::Tutorial, LOCTEXT("TutorialLinkTypeLabel", "Tutorial"), LOCTEXT("TutorialLinkTypeTooltip", "A type of asset link that opens another tutorial, e.g. /Game/Tutorials/StaticMeshTutorial.StaticMeshTutorial"), TEXT("tutorial"), FSlateHyperlinkRun::FOnClick::CreateStatic(&OnTutorialLinkClicked), FSlateHyperlinkRun::FOnGetTooltipText::CreateStatic(&OnGetTutorialTooltipText))) }
```

<a id="sym-172829"></a>

## FTutorialText::GetHyperLinkDescs

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.cpp, строка 384 · function

```
const TArray<TSharedPtr<FHyperlinkTypeDesc>> & FTutorialText::GetHyperLinkDescs()
```

Границы Ctags · строки 384–389

```
386 Вызывает Initialize()
388 Возвращает HyperlinkDescs
```

<a id="sym-172830"></a>

## FHyperlinkTypeDesc::FHyperlinkTypeDesc

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.h, строка 27 · function

```
FHyperlinkTypeDesc::FHyperlinkTypeDesc(EHyperlinkType::Type InType,const FText & InText,const FText & InTooltipText,const FString & InId,FSlateHyperlinkRun::FOnClick InOnClickedDelegate,FSlateHyperlinkRun::FOnGetTooltipText InTooltipTextDelegate=FSlateHyperlinkRun::FOnGetTooltipText (),FSlateHyperlinkRun::FOnGenerateTooltip InTooltipDelegate=FSlateHyperlinkRun::FOnGenerateTooltip ())
```

AST · строки 27–36

```
28 Инициализирует — : Type(InType) , Id(InId) , Text(InText) , TooltipText(InTooltipText) , OnClickedDelegate(InOnClickedDelegate) , TooltipTextDelegate(InTooltipTextDelegate) , TooltipDelegate(InTooltipDelegate)
35 Пустое тело функции.
```

<a id="sym-172831"></a>

## FTextStyleAndName::FTextStyleAndName

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.h, строка 76 · function

```
FTextStyleAndName::FTextStyleAndName(FName InStyle,FText InDisplayName)
```

AST · строки 76–79

```
77 Инициализирует — : Style(InStyle) , DisplayName(InDisplayName)
79 Пустое тело функции.
```

<a id="sym-172832"></a>

## FTextStyleAndName::CreateRunInfo

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.h, строка 81 · function

```
FRunInfo FTextStyleAndName::CreateRunInfo() const
```

AST · строки 81–86

```
83 Объявляет — FRunInfo RunInfo(TEXT("TextStyle"));
84 Вызывает RunInfo.MetaData.Add(TEXT("Style"), Style.ToString())
85 Возвращает RunInfo
```

<a id="sym-172833"></a>

## FTextStyleAndName::GetStyleFromRunInfo

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.h, строка 88 · function

```
FName FTextStyleAndName::GetStyleFromRunInfo(const FRunInfo & InRunInfo)
```

AST · строки 88–151

```
90 Объявляет — const FString* const StyleString = InRunInfo.MetaData.Find(TEXT("Style"));
91 Если (StyleString)
93   Возвращает **StyleString
95 Иначе
99   Объявляет — int32 FontSize = 11;
100   Объявляет — const FString* const FontSizeString = InRunInfo.MetaData.Find(TEXT("FontSize"));
101   Если (FontSizeString)
103     Записывает в FontSize значение static_cast<uint8>(FPlatformString::Atoi(**FontSizeString))
106   Если (FontSize > 24)
108     Возвращает TEXT("Tutorials.Content.HeaderText2")
110   Иначе
110     Если (FontSize > 11 && FontSize <= 24)
112       Возвращает TEXT("Tutorials.Content.HeaderText1")
114     Иначе
116       Объявляет — EFontStyle::Flags FontStyle = EFontStyle::Regular;
117       Объявляет — const FString* const FontStyleString = InRunInfo.MetaData.Find(TEXT("FontStyle"));
118       Если (FontStyleString)
120         Если (*FontStyleString == TEXT("Bold"))
122           Записывает в FontStyle значение EFontStyle::Bold
124         Иначе
124           Если (*FontStyleString == TEXT("Italic"))
126             Записывает в FontStyle значение EFontStyle::Italic
128           Иначе
128             Если (*FontStyleString == TEXT("BoldItalic"))
130               Записывает в FontStyle значение EFontStyle::Bold | EFontStyle::Italic
134       Объявляет — FLinearColor FontColor = FLinearColor::Black;
135       Объявляет — const FString* const FontColorString = InRunInfo.MetaData.Find(TEXT("FontColor"));
136       Если (FontColorString && !FontColor.InitFromString(*FontColorString))
138         Записывает в FontColor значение FLinearColor::Black
141       Если (FontStyle != EFontStyle::Regular || FontColor != FLinearColor::Black)
143         Возвращает TEXT("Tutorials.Content.TextBold")
145       Иначе
147         Возвращает TEXT("Tutorials.Content.Text")
```

<a id="sym-172834"></a>

## FTextStyleAndName::CreateTextBlockStyle

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.h, строка 153 · function

```
FTextBlockStyle FTextStyleAndName::CreateTextBlockStyle() const
```

AST · строки 153–156

```
155 Возвращает FEditorTutorialStyle::Get().GetWidgetStyle<FTextBlockStyle>(Style)
```

<a id="sym-172835"></a>

## FTextStyleAndName::CreateTextBlockStyle

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.h, строка 158 · function

```
FTextBlockStyle FTextStyleAndName::CreateTextBlockStyle(const FRunInfo & InRunInfo)
```

AST · строки 158–161

```
160 Возвращает FEditorTutorialStyle::Get().GetWidgetStyle<FTextBlockStyle>(GetStyleFromRunInfo(InRunInfo))
```

<a id="sym-172836"></a>

## FTutorialText::GetRichTextDecorators

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.h, строка 176 · prototype

```
void FTutorialText::GetRichTextDecorators(bool bForEditing,TArray<TSharedRef<class ITextDecorator>> & OutDecorators)
```

[Разбор связанной реализации](symbols-0173.md#sym-172827)

<a id="sym-172837"></a>

## FTutorialText::GetHyperLinkDescs

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.h, строка 178 · prototype

```
const TArray<TSharedPtr<FHyperlinkTypeDesc>> & FTutorialText::GetHyperLinkDescs()
```

[Разбор связанной реализации](symbols-0173.md#sym-172829)

<a id="sym-172838"></a>

## FTutorialText::Initialize

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Private/TutorialText.h, строка 181 · prototype

```
void FTutorialText::Initialize()
```

[Разбор связанной реализации](symbols-0173.md#sym-172828)

<a id="sym-172839"></a>

## FTutorialCategory::GENERATED_USTRUCT_BODY

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/EditorTutorial.h, строка 57 · prototype

```
FTutorialCategory::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-172840"></a>

## FTutorialContent::FTutorialContent

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/EditorTutorial.h, строка 90 · function

```
GENERATED_USTRUCT_BODY () FTutorialContent::FTutorialContent()
```

Выполняет присваивание Type из ETutorialContent::RichText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–93

```
92 Записывает в Type значение ETutorialContent::RichText
```

<a id="sym-172841"></a>

## FTutorialContentAnchor::FTutorialContentAnchor

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/EditorTutorial.h, строка 118 · function

```
GENERATED_USTRUCT_BODY () FTutorialContentAnchor::FTutorialContentAnchor()
```

AST · строки 118–122

```
120 Записывает в Type значение ETutorialAnchorIdentifier::None
121 Записывает в bDrawHighlight значение true
```

<a id="sym-172842"></a>

## FTutorialWidgetContent::FTutorialWidgetContent

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/EditorTutorial.h, строка 163 · function

```
GENERATED_USTRUCT_BODY () FTutorialWidgetContent::FTutorialWidgetContent()
```

AST · строки 163–170

```
165 Записывает в ContentWidth значение 350.0f
166 Записывает в HorizontalAlignment значение HAlign_Center
167 Записывает в VerticalAlignment значение VAlign_Bottom
168 Записывает в Offset значение FVector2D::ZeroVector
169 Записывает в bAutoFocus значение false
```

<a id="sym-172843"></a>

## FTutorialStage::GENERATED_USTRUCT_BODY

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/EditorTutorial.h, строка 203 · prototype

```
FTutorialStage::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-172844"></a>

## UEditorTutorial::GetActorReference

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/EditorTutorial.h, строка 282 · prototype

```
AActor * UEditorTutorial::GetActorReference(FString PathToActor)
```

[Разбор связанной реализации](symbols-0173.md#sym-172248)

Комментарий исходника

```
Attempts to find the actor specified by PathToActor in the current editor world
@param	PathToActor	The path to the actor (e.g. PersistentLevel.PlayerStart)
@return	A reference to the actor, or none if it wasn't found
```

<a id="sym-172845"></a>

## UEditorTutorial::GetWorld

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/EditorTutorial.h, строка 301 · prototype

```
UWorld * UEditorTutorial::GetWorld() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172239)

Комментарий исходника

```
UObject implementation
```

<a id="sym-172846"></a>

## UEditorTutorial::HandleTutorialStageStarted

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/EditorTutorial.h, строка 309 · prototype

```
void UEditorTutorial::HandleTutorialStageStarted(FName StageName)
```

[Разбор связанной реализации](symbols-0173.md#sym-172243)

Комментарий исходника

```
Called when a tutorial stage is started
```

<a id="sym-172847"></a>

## UEditorTutorial::HandleTutorialStageEnded

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/EditorTutorial.h, строка 312 · prototype

```
void UEditorTutorial::HandleTutorialStageEnded(FName StageName)
```

[Разбор связанной реализации](symbols-0173.md#sym-172244)

Комментарий исходника

```
Called when a tutorial stage ends
```

<a id="sym-172848"></a>

## UEditorTutorial::HandleTickCurrentStage

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/EditorTutorial.h, строка 315 · prototype

```
void UEditorTutorial::HandleTickCurrentStage(FName StageName)
```

Комментарий исходника

```
Called each tick so the Blueprint can optionally complete or skip stages
```

<a id="sym-172849"></a>

## UEditorTutorial::HandleTutorialLaunched

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/EditorTutorial.h, строка 318 · prototype

```
void UEditorTutorial::HandleTutorialLaunched()
```

[Разбор связанной реализации](symbols-0173.md#sym-172245)

Комментарий исходника

```
Called when a tutorial is launched
```

<a id="sym-172850"></a>

## UEditorTutorial::HandleTutorialClosed

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/EditorTutorial.h, строка 321 · prototype

```
void UEditorTutorial::HandleTutorialClosed()
```

[Разбор связанной реализации](symbols-0173.md#sym-172246)

Комментарий исходника

```
Called when a tutorial is closed
```

<a id="sym-172851"></a>

## UEditorTutorial::OnTutorialStageStarted

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/EditorTutorial.h, строка 326 · prototype

```
void UEditorTutorial::OnTutorialStageStarted(FName StageName)
```

Явное объявление · строки 326–326

```
326 Объявляет событие UEditorTutorial::OnTutorialStageStarted для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-172852"></a>

## UEditorTutorial::OnTutorialStageEnded

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/EditorTutorial.h, строка 330 · prototype

```
void UEditorTutorial::OnTutorialStageEnded(FName StageName)
```

Явное объявление · строки 330–330

```
330 Объявляет событие UEditorTutorial::OnTutorialStageEnded для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-172853"></a>

## UEditorTutorial::OnTutorialLaunched

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/EditorTutorial.h, строка 334 · prototype

```
void UEditorTutorial::OnTutorialLaunched()
```

Явное объявление · строки 334–334

```
334 Объявляет событие UEditorTutorial::OnTutorialLaunched для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-172854"></a>

## UEditorTutorial::OnTutorialClosed

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/EditorTutorial.h, строка 338 · prototype

```
void UEditorTutorial::OnTutorialClosed()
```

Явное объявление · строки 338–338

```
338 Объявляет событие UEditorTutorial::OnTutorialClosed для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-172855"></a>

## UEditorTutorial::GoToNextTutorialStage

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/EditorTutorial.h, строка 342 · prototype

```
void UEditorTutorial::GoToNextTutorialStage()
```

[Разбор связанной реализации](symbols-0173.md#sym-172240)

Комментарий исходника

```
Advance to the next stage of a tutorial
```

<a id="sym-172856"></a>

## UEditorTutorial::GoToPreviousTutorialStage

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/EditorTutorial.h, строка 346 · prototype

```
void UEditorTutorial::GoToPreviousTutorialStage()
```

[Разбор связанной реализации](symbols-0173.md#sym-172241)

Комментарий исходника

```
Advance to the previous stage of a tutorial
```

<a id="sym-172857"></a>

## UEditorTutorial::BeginTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/EditorTutorial.h, строка 350 · prototype

```
void UEditorTutorial::BeginTutorial(UEditorTutorial * TutorialToStart,bool bRestart)
```

[Разбор связанной реализации](symbols-0173.md#sym-172242)

Комментарий исходника

```
Begin a tutorial. Note that this will end the current tutorial that is in progress, if any
```

<a id="sym-172858"></a>

## UEditorTutorial::OpenAsset

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/EditorTutorial.h, строка 357 · prototype

```
void UEditorTutorial::OpenAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-0173.md#sym-172247)

Комментарий исходника

```
Open an asset for use by a tutorial
@param	Asset	The asset to open
```

<a id="sym-172859"></a>

## UEditorTutorial::SetEngineFolderVisibilty

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/EditorTutorial.h, строка 363 · prototype

```
void UEditorTutorial::SetEngineFolderVisibilty(bool bNewVisibility)
```

[Разбор связанной реализации](symbols-0173.md#sym-172249)

Комментарий исходника

```
Sets the visibility of the engine folder in the content browser
```

<a id="sym-172860"></a>

## UEditorTutorial::GetEngineFolderVisibilty

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/EditorTutorial.h, строка 369 · prototype

```
bool UEditorTutorial::GetEngineFolderVisibilty()
```

[Разбор связанной реализации](symbols-0173.md#sym-172250)

Комментарий исходника

```
Returns the visibility of the engine folder in the content browser
```

<a id="sym-172861"></a>

## IIntroTutorials::Get

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/IIntroTutorials.h, строка 29 · function

```
IIntroTutorials & IIntroTutorials::Get()
```

Границы Ctags · строки 29–33

```
31 Объявляет — static const FName ModuleName = "IntroTutorials";
32 Возвращает FModuleManager::LoadModuleChecked< IIntroTutorials >( ModuleName )
```

<a id="sym-172862"></a>

## IIntroTutorials::IsAvailable

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/IIntroTutorials.h, строка 40 · function

```
bool IIntroTutorials::IsAvailable()
```

AST · строки 40–44

```
42 Объявляет — static const FName ModuleName = "IntroTutorials";
43 Возвращает FModuleManager::Get().IsModuleLoaded( ModuleName )
```

<a id="sym-172863"></a>

## IIntroTutorials::LaunchTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/IIntroTutorials.h, строка 51 · prototype

```
void IIntroTutorials::LaunchTutorial(const FString & TutorialAssetName,TSharedPtr<SWindow> InNavigationWindow=nullptr)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-172864"></a>

## IIntroTutorials::LaunchTutorial

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/IIntroTutorials.h, строка 71 · prototype

```
void IIntroTutorials::LaunchTutorial(UEditorTutorial * Tutorial,IIntroTutorials::ETutorialStartType InStartType=TST_RESTART,TWeakPtr<SWindow> InNavigationWindow=nullptr,FSimpleDelegate OnTutorialClosed=FSimpleDelegate (),FSimpleDelegate OnTutorialExited=FSimpleDelegate ())
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-172865"></a>

## IIntroTutorials::CloseAllTutorialContent

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/IIntroTutorials.h, строка 76 · prototype

```
void IIntroTutorials::CloseAllTutorialContent()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-172866"></a>

## IIntroTutorials::CreateTutorialsWidget

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/IIntroTutorials.h, строка 84 · prototype

```
TSharedRef<SWidget> IIntroTutorials::CreateTutorialsWidget(FName InContext,TWeakPtr<SWindow> InContextWindow=nullptr) const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-172867"></a>

## IIntroTutorials::CreateTutorialsLoadingWidget

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/IIntroTutorials.h, строка 91 · prototype

```
TSharedPtr<SWidget> IIntroTutorials::CreateTutorialsLoadingWidget(TWeakPtr<SWindow> InContextWindow=nullptr) const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-172868"></a>

## IIntroTutorials::RegisterCategory

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/Public/IIntroTutorials.h, строка 98 · prototype

```
void IIntroTutorials::RegisterCategory(FTutorialCategory NewCategory)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-172869"></a>

## UE::ImageWidgets::Sample::Private::IsValid

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.cpp, строка 18 · function

```
bool UE::ImageWidgets::Sample::Private::IsValid(const FGuid & Guid)
```

Результат определяет оператор != для левого операнда Guid.A и правого операнда 0.

AST · строки 18–21

```
20 Возвращает Guid.A != 0
```

<a id="sym-172870"></a>

## UE::ImageWidgets::Sample::Private::Invalidate

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.cpp, строка 23 · function

```
void UE::ImageWidgets::Sample::Private::Invalidate(FGuid & Guid)
```

Выполняет присваивание Guid.A из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–26

```
25 Записывает в Guid.A значение 0
```

<a id="sym-172871"></a>

## UE::ImageWidgets::Sample::Private::GetIndex

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.cpp, строка 28 · function

```
int32 UE::ImageWidgets::Sample::Private::GetIndex(const FGuid & Guid)
```

AST · строки 28–31

```
30 Возвращает Guid.B
```

<a id="sym-172872"></a>

## UE::ImageWidgets::Sample::FColorViewer::GetCurrentImageInfo

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.cpp, строка 34 · function

```
IImageViewer::FImageInfo UE::ImageWidgets::Sample::FColorViewer::GetCurrentImageInfo() const
```

AST · строки 34–41

```
36 Если (ColorIndexIsValid(SelectedColorIndex) && ColorGuidIsValid(Colors[SelectedColorIndex].Guid))
38   Возвращает {Colors[SelectedColorIndex].Guid, ImageSize, 0, true}
40 Возвращает {Private::InvalidGuid, FIntPoint::ZeroValue, 0, false}
```

<a id="sym-172873"></a>

## UE::ImageWidgets::Sample::FColorViewer::DrawCurrentImage

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.cpp, строка 43 · function

```
void UE::ImageWidgets::Sample::FColorViewer::DrawCurrentImage(FViewport * Viewport,FCanvas * Canvas,const FDrawProperties & Properties)
```

AST · строки 43–54

```
45 Если (Properties.ABComparison.IsActive())
47   Вызывает DrawImage(Properties.ABComparison.GuidA.B, Canvas, Properties.Placement, {0.0, 0.0}, {Properties.ABComparison.Threshold, 1.0})
48   Вызывает DrawImage(Properties.ABComparison.GuidB.B, Canvas, Properties.Placement, {Properties.ABComparison.Threshold, 0.0}, {1.0, 1.0})
50 Иначе
52   Вызывает DrawImage(SelectedColorIndex, Canvas, Properties.Placement, {0.0, 0.0}, {1.0, 1.0})
```

<a id="sym-172874"></a>

## UE::ImageWidgets::Sample::FColorViewer::GetCurrentImagePixelColor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.cpp, строка 56 · function

```
TOptional<TVariant<FColor,FLinearColor>> UE::ImageWidgets::Sample::FColorViewer::GetCurrentImagePixelColor(FIntPoint PixelCoords,int32 MipLevel) const
```

AST · строки 56–65

```
58 Если (ColorIndexIsValid(SelectedColorIndex) && ColorGuidIsValid(Colors[SelectedColorIndex].Guid))
62   Возвращает TVariant<FColor, FLinearColor>(TInPlaceType<FColor>(), Colors[SelectedColorIndex].Color)
64 Возвращает {}
```

<a id="sym-172875"></a>

## UE::ImageWidgets::Sample::FColorViewer::OnImageSelected

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.cpp, строка 67 · function

```
void UE::ImageWidgets::Sample::FColorViewer::OnImageSelected(const FGuid & Guid)
```

AST · строки 67–73

```
69 Если (ColorGuidIsValid(Guid))
71   Записывает в SelectedColorIndex значение Private::GetIndex(Guid)
```

<a id="sym-172876"></a>

## UE::ImageWidgets::Sample::FColorViewer::IsValidImage

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.cpp, строка 75 · function

```
bool UE::ImageWidgets::Sample::FColorViewer::IsValidImage(const FGuid & Guid) const
```

Возвращает результат ColorGuidIsValid с аргументами Guid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает ColorGuidIsValid(Guid)
```

<a id="sym-172877"></a>

## UE::ImageWidgets::Sample::FColorViewer::GetImageName

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.cpp, строка 80 · function

```
FText UE::ImageWidgets::Sample::FColorViewer::GetImageName(const FGuid & Guid) const
```

AST · строки 80–89

```
82 Если (ColorGuidIsValid(Guid))
84   Объявляет — const FColor& Color = Colors[Private::GetIndex(Guid)].Color;
85   Объявляет — const FString HexColor = FString::Printf(TEXT("#%02X%02X%02X"), Color.R, Color.G, Color.B);
86   Возвращает FText::FromString(HexColor)
88 Возвращает {}
```

<a id="sym-172878"></a>

## UE::ImageWidgets::Sample::FColorViewer::AddColor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.cpp, строка 91 · function

```
const FColorViewer::FColorItem * UE::ImageWidgets::Sample::FColorViewer::AddColor()
```

AST · строки 91–100

```
93 Вызывает Colors.Add({FGuid(1, Colors.Num(), 0, 0), {}, FDateTime::Now()})
95 Записывает в SelectedColorIndex значение Colors.Num() - 1
97 Вызывает RandomizeColor()
99 Возвращает &Colors[SelectedColorIndex]
```

<a id="sym-172879"></a>

## UE::ImageWidgets::Sample::FColorViewer::RemoveColor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.cpp, строка 102 · function

```
void UE::ImageWidgets::Sample::FColorViewer::RemoveColor(const FGuid & Guid)
```

AST · строки 102–115

```
104 Если (ColorGuidIsValid(Guid))
106   Объявляет — const int32 Index = Private::GetIndex(Guid);
108   Вызывает Private::Invalidate(Colors[Index].Guid)
110   Если (SelectedColorIndex == Index)
112     Записывает в SelectedColorIndex значение INDEX_NONE
```

<a id="sym-172880"></a>

## UE::ImageWidgets::Sample::FColorViewer::RandomizeColor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.cpp, строка 117 · function

```
const FColorViewer::FColorItem * UE::ImageWidgets::Sample::FColorViewer::RandomizeColor()
```

AST · строки 117–132

```
119 Если (ColorIndexIsValid(SelectedColorIndex))
121   Объявляет — auto Random = [] { return static_cast<uint8>(FMath::RandRange(0, 255)); };
126   Записывает в Colors[SelectedColorIndex].Color значение {Random(), Random(), Random()}
128   Возвращает &Colors[SelectedColorIndex]
131 Возвращает nullptr
```

<a id="sym-172881"></a>

## UE::ImageWidgets::Sample::FColorViewer::RandomizeColor::__anona526acac0102

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.cpp, строка 122 · function

```
UE::ImageWidgets::Sample::FColorViewer::RandomizeColor::__anona526acac0102
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — []
123 Возвращает static_cast<uint8>(FMath::RandRange(0, 255))
```

<a id="sym-172882"></a>

## UE::ImageWidgets::Sample::FColorViewer::GetToneMapping

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.cpp, строка 134 · function

```
FToneMapping::EMode UE::ImageWidgets::Sample::FColorViewer::GetToneMapping() const
```

AST · строки 134–137

```
136 Возвращает ToneMapping.Mode
```

<a id="sym-172883"></a>

## UE::ImageWidgets::Sample::FColorViewer::SetToneMapping

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.cpp, строка 139 · function

```
void UE::ImageWidgets::Sample::FColorViewer::SetToneMapping(FToneMapping::EMode Mode)
```

Выполняет присваивание ToneMapping.Mode из Mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–142

```
141 Записывает в ToneMapping.Mode значение Mode
```

<a id="sym-172884"></a>

## UE::ImageWidgets::Sample::FColorViewer::GetDefaultToneMappedColor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.cpp, строка 144 · function

```
FLinearColor UE::ImageWidgets::Sample::FColorViewer::GetDefaultToneMappedColor(const FColor & Color) const
```

Возвращает результат ToneMapping.GetToneMappedColor с аргументами Color. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает ToneMapping.GetToneMappedColor(Color)
```

<a id="sym-172885"></a>

## UE::ImageWidgets::Sample::FColorViewer::ColorIndexIsValid

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.cpp, строка 149 · function

```
bool UE::ImageWidgets::Sample::FColorViewer::ColorIndexIsValid(int32 Index) const
```

AST · строки 149–152

```
151 Возвращает 0 <= Index && Index < Colors.Num()
```

<a id="sym-172886"></a>

## UE::ImageWidgets::Sample::FColorViewer::ColorGuidIsValid

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.cpp, строка 154 · function

```
bool UE::ImageWidgets::Sample::FColorViewer::ColorGuidIsValid(const FGuid & Guid) const
```

AST · строки 154–157

```
156 Возвращает Guid.A != 0 && ColorIndexIsValid(Guid.B) && Colors[Guid.B].Guid == Guid
```

<a id="sym-172887"></a>

## UE::ImageWidgets::Sample::FColorViewer::DrawImage

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.cpp, строка 159 · function

```
void UE::ImageWidgets::Sample::FColorViewer::DrawImage(int32 Index,FCanvas * Canvas,const FDrawProperties::FPlacement & Placement,const FVector2d & UV0,const FVector2d & UV1) const
```

AST · строки 159–175

```
161 Если (ColorIndexIsValid(Index))
164   Объявляет — const FLinearColor ToneMappedColor = ToneMapping.GetToneMappedColor(Colors[Index].Color);
167   Объявляет — const FVector2d Offset = Placement.Offset + Placement.Size * UV0;
168   Объявляет — const FVector2d Size = Placement.Size * (UV1 - UV0);
172   Объявляет — FCanvasTileItem Tile(Offset, Size, ToneMappedColor);
173   Вызывает Canvas->DrawItem(Tile)
```

<a id="sym-172888"></a>

## UE::ImageWidgets::Sample::FToneMapping::FToneMapping

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.h, строка 19 · function

```
UE::ImageWidgets::Sample::FToneMapping::FToneMapping(EMode Mode)
```

AST · строки 19–22

```
20 Инициализирует — : Mode(Mode)
21 Пустое тело функции.
```

<a id="sym-172889"></a>

## UE::ImageWidgets::Sample::FToneMapping::GetToneMappedColor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.h, строка 24 · function

```
FLinearColor UE::ImageWidgets::Sample::FToneMapping::GetToneMappedColor(const FLinearColor & Color) const
```

AST · строки 24–32

```
26 Если (Mode == EMode::Lum)
28   Объявляет — const float Luminance = 0.3f * Color.R + 0.59f * Color.G + 0.11f * Color.B;
29   Возвращает FLinearColor(Luminance, Luminance, Luminance)
31 Возвращает Color
```

<a id="sym-172890"></a>

## UE::ImageWidgets::Sample::FColorViewer::GetCurrentImageInfo

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.h, строка 60 · prototype

```
FImageInfo UE::ImageWidgets::Sample::FColorViewer::GetCurrentImageInfo() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172872)

Комментарий исходника

```
IImageViewer overrides - begin
```

<a id="sym-172891"></a>

## UE::ImageWidgets::Sample::FColorViewer::DrawCurrentImage

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.h, строка 61 · prototype

```
void UE::ImageWidgets::Sample::FColorViewer::DrawCurrentImage(FViewport * Viewport,FCanvas * Canvas,const FDrawProperties & Properties)
```

[Разбор связанной реализации](symbols-0173.md#sym-172873)

<a id="sym-172892"></a>

## UE::ImageWidgets::Sample::FColorViewer::GetCurrentImagePixelColor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.h, строка 62 · prototype

```
TOptional<TVariant<FColor,FLinearColor>> UE::ImageWidgets::Sample::FColorViewer::GetCurrentImagePixelColor(FIntPoint PixelCoords,int32 MipLevel) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172874)

<a id="sym-172893"></a>

## UE::ImageWidgets::Sample::FColorViewer::OnImageSelected

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.h, строка 63 · prototype

```
void UE::ImageWidgets::Sample::FColorViewer::OnImageSelected(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-0173.md#sym-172875)

<a id="sym-172894"></a>

## UE::ImageWidgets::Sample::FColorViewer::IsValidImage

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.h, строка 64 · prototype

```
bool UE::ImageWidgets::Sample::FColorViewer::IsValidImage(const FGuid & Guid) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172876)

<a id="sym-172895"></a>

## UE::ImageWidgets::Sample::FColorViewer::GetImageName

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.h, строка 65 · prototype

```
FText UE::ImageWidgets::Sample::FColorViewer::GetImageName(const FGuid & Guid) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172877)

<a id="sym-172896"></a>

## UE::ImageWidgets::Sample::FColorViewer::AddColor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.h, строка 69 · prototype

```
const FColorItem * UE::ImageWidgets::Sample::FColorViewer::AddColor()
```

Комментарий исходника

```
Adds a color item.
```

<a id="sym-172897"></a>

## UE::ImageWidgets::Sample::FColorViewer::RemoveColor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.h, строка 72 · prototype

```
void UE::ImageWidgets::Sample::FColorViewer::RemoveColor(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-0173.md#sym-172879)

Комментарий исходника

```
Removes a color item.
```

<a id="sym-172898"></a>

## UE::ImageWidgets::Sample::FColorViewer::RandomizeColor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.h, строка 75 · prototype

```
const FColorItem * UE::ImageWidgets::Sample::FColorViewer::RandomizeColor()
```

Комментарий исходника

```
Sets a random color as the current "image" as a simple proxy for the image content changing and/or users choosing different images to display.
```

<a id="sym-172899"></a>

## UE::ImageWidgets::Sample::FColorViewer::GetToneMapping

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.h, строка 78 · prototype

```
FToneMapping::EMode UE::ImageWidgets::Sample::FColorViewer::GetToneMapping() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172882)

Комментарий исходника

```
Access to tone mapping data. This is effectively used by the viewport toolbar extensions as well as when drawing the image.
```

<a id="sym-172900"></a>

## UE::ImageWidgets::Sample::FColorViewer::SetToneMapping

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.h, строка 79 · prototype

```
void UE::ImageWidgets::Sample::FColorViewer::SetToneMapping(FToneMapping::EMode Mode)
```

[Разбор связанной реализации](symbols-0173.md#sym-172883)

<a id="sym-172901"></a>

## UE::ImageWidgets::Sample::FColorViewer::GetDefaultToneMappedColor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.h, строка 82 · prototype

```
FLinearColor UE::ImageWidgets::Sample::FColorViewer::GetDefaultToneMappedColor(const FColor & Color) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172884)

Комментарий исходника

```
Apply default tone mapping to a given color. This is used to generate the catalog thumbnail.
```

<a id="sym-172902"></a>

## UE::ImageWidgets::Sample::FColorViewer::ColorIndexIsValid

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.h, строка 90 · prototype

```
bool UE::ImageWidgets::Sample::FColorViewer::ColorIndexIsValid(int32 Index) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172885)

Комментарий исходника

```
Checks if a given index is a valid image.
```

<a id="sym-172903"></a>

## UE::ImageWidgets::Sample::FColorViewer::ColorGuidIsValid

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.h, строка 93 · prototype

```
bool UE::ImageWidgets::Sample::FColorViewer::ColorGuidIsValid(const FGuid & Guid) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172886)

Комментарий исходника

```
Checks if a given guid is a valid image.
```

<a id="sym-172904"></a>

## UE::ImageWidgets::Sample::FColorViewer::DrawImage

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewer.h, строка 96 · prototype

```
void UE::ImageWidgets::Sample::FColorViewer::DrawImage(int32 Index,FCanvas * Canvas,const FDrawProperties::FPlacement & Placement,const FVector2d & UV0,const FVector2d & UV1) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172887)

Комментарий исходника

```
Draws the color image with the given index. The UVs determine if all or only a part of the image is drawn, i.e. for AB comparisons.
```

<a id="sym-172905"></a>

## UE::ImageWidgets::Sample::FColorViewerCommands::FColorViewerCommands

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerCommands.cpp, строка 14 · function

```
UE::ImageWidgets::Sample::FColorViewerCommands::FColorViewerCommands()
```

AST · строки 14–17

```
15 Инициализирует — : TCommands("ColorViewer", LOCTEXT("ContextDescription", "Color Viewer"), NAME_None, FColorViewerStyle::Get().GetStyleSetName())
16 Пустое тело функции.
```

<a id="sym-172906"></a>

## UE::ImageWidgets::Sample::FColorViewerCommands::RegisterCommands

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerCommands.cpp, строка 19 · function

```
void UE::ImageWidgets::Sample::FColorViewerCommands::RegisterCommands()
```

AST · строки 19–26

```
21 Вызывает UI_COMMAND(AddColor, "Add", "Add color to catalog", EUserInterfaceActionType::Button, FInputChord(EKeys::A))
22 Вызывает UI_COMMAND(RandomizeColor, "Randomize", "Set random color", EUserInterfaceActionType::Button, FInputChord(EKeys::R))
24 Вызывает UI_COMMAND(ToneMappingRGB, "RGB", "Show full color", EUserInterfaceActionType::ToggleButton, FInputChord())
25 Вызывает UI_COMMAND(ToneMappingLum, "Lum", "Show luminance only", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-172907"></a>

## UE::ImageWidgets::Sample::FColorViewerCommands::FColorViewerCommands

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerCommands.h, строка 18 · prototype

```
UE::ImageWidgets::Sample::FColorViewerCommands::FColorViewerCommands()
```

[Разбор связанной реализации](symbols-0173.md#sym-172905)

<a id="sym-172908"></a>

## UE::ImageWidgets::Sample::FColorViewerCommands::RegisterCommands

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerCommands.h, строка 20 · prototype

```
void UE::ImageWidgets::Sample::FColorViewerCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0173.md#sym-172906)

<a id="sym-172909"></a>

## UE::ImageWidgets::Sample::FColorViewerStyle::FColorViewerStyle

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerStyle.cpp, строка 17 · function

```
UE::ImageWidgets::Sample::FColorViewerStyle::FColorViewerStyle()
```

AST · строки 17–29

```
18 Инициализирует — : FSlateStyleSet(StyleName)
20 Объявляет — const FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("ImageWidgets"))->GetContentDir();
22 Объявляет — const FVector2f IconSizeToolbar(16.0f, 16.0f);
25 Вызывает Set("ToneMappingRGB", new FSlateImageBrush(ContentDir / TEXT("Icons/ToneMappingRGB") + TEXT(".png"), IconSizeToolbar))
26 Вызывает Set("ToneMappingLum", new FSlateImageBrush(ContentDir / TEXT("Icons/ToneMappingLum") + TEXT(".png"), IconSizeToolbar))
28 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-172910"></a>

## UE::ImageWidgets::Sample::FColorViewerStyle::~FColorViewerStyle

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerStyle.cpp, строка 31 · function

```
UE::ImageWidgets::Sample::FColorViewerStyle::~FColorViewerStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-172911"></a>

## UE::ImageWidgets::Sample::FColorViewerStyle::Get

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerStyle.cpp, строка 36 · function

```
FColorViewerStyle & UE::ImageWidgets::Sample::FColorViewerStyle::Get()
```

Границы Ctags · строки 36–40

```
38 Объявляет — static FColorViewerStyle Instance;
39 Возвращает Instance
```

<a id="sym-172912"></a>

## UE::ImageWidgets::Sample::FColorViewerStyle::Get

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerStyle.h, строка 19 · prototype

```
FColorViewerStyle & UE::ImageWidgets::Sample::FColorViewerStyle::Get()
```

[Разбор связанной реализации](symbols-0173.md#sym-172911)

<a id="sym-172913"></a>

## UE::ImageWidgets::Sample::FColorViewerStyle::FColorViewerStyle

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerStyle.h, строка 22 · prototype

```
UE::ImageWidgets::Sample::FColorViewerStyle::FColorViewerStyle()
```

[Разбор связанной реализации](symbols-0173.md#sym-172909)

<a id="sym-172914"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::Construct

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.cpp, строка 17 · function

```
void UE::ImageWidgets::Sample::SColorViewerWidget::Construct(const FArguments &)
```

AST · строки 17–78

```
19 Записывает в ColorViewer значение MakeShared<FColorViewer>()
21 Записывает в GroupColors значение FName("Colors")
22 Записывает в GroupFavorites значение FName("Favorites")
24 Вызывает BindCommands()
27 Объявляет — const TSharedPtr<FExtender> ToolbarExtender = MakeShared<FExtender>();
28 Вызывает ToolbarExtender->AddToolBarExtension("ToolbarCenter", EExtensionHook::Before, CommandList, FToolBarExtensionDelegate::CreateSP(this, &SColorViewerWidget::AddColorButtons))
30 Вызывает ToolbarExtender->AddToolBarExtension("ToolbarRight", EExtensionHook::After, CommandList, FToolBarExtensionDelegate::CreateSP(this, &SColorViewerWidget::AddToneMappingButtons))
34 Операция — ChildSlot .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SAssignNew(Splitter, SSplitter) .PhysicalSplitterHandleSize(2.0f) + SSplitter::Slot() .Value(0.2f) [ SAssignNew(Catalog, ImageWidgets::SImageCatalog) .DefaultGroupName(GroupColors) .DefaultGroupHeading(LOCTEXT("Colors", "Colors")) .OnItemSelected_Lambda([&ColorViewer = ColorViewer, &Viewport = Viewport](const FGuid& ImageGuid) { if (ColorViewer) { ColorViewer->OnImageSelected(ImageGuid); } if (Viewport) { Viewport->RequestRedraw(); } }) .OnGetGroupContextMenu(this, &SColorViewerWidget::GetGroupContextMenu) .OnGetItemsContextMenu(this, &SColorViewerWidget::GetItemsContextMenu) ] + SSplitter::Slot() .Value(0.8f) [ SAssignNew(Viewport, ImageWidgets::SImageViewport, ColorViewer.ToSharedRef()) .ToolbarExtender(ToolbarExtender) .DrawSettings(SImageViewport::FDrawSettings{ .ClearColor = FLinearColor::Black, .bBorderEnabled = true, .BorderThickness = 1.0, .BorderColor = FVector3f(0.2f), .bBackgroundColorEnabled = false, .bBackgroundCheckerEnabled = false }) .bABComparisonEnabled(true) ] ]
77 Вызывает Catalog->AddGroup(GroupFavorites, LOCTEXT("Favorites", "Favorites"), GroupColors)
```

<a id="sym-172915"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::Construct::__anoncf3954100102

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.cpp, строка 47 · function

```
UE::ImageWidgets::Sample::SColorViewerWidget::Construct::__anoncf3954100102(const FGuid& ImageGuid)
```

Лямбда AST · строки 47–56

```
46 Захват лямбды — [&ColorViewer = ColorViewer, &Viewport = Viewport]
48 Если (ColorViewer)
50   Вызывает ColorViewer->OnImageSelected(ImageGuid)
52 Если (Viewport)
54   Вызывает Viewport->RequestRedraw()
```

<a id="sym-172916"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::OnKeyDown

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.cpp, строка 80 · function

```
FReply UE::ImageWidgets::Sample::SColorViewerWidget::OnKeyDown(const FGeometry & Geometry,const FKeyEvent & KeyEvent)
```

AST · строки 80–89

```
83 Если (CommandList->ProcessCommandBindings(KeyEvent))
85   Возвращает FReply::Handled()
88 Возвращает FReply::Unhandled()
```

<a id="sym-172917"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::AddColorButtons

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.cpp, строка 91 · function

```
void UE::ImageWidgets::Sample::SColorViewerWidget::AddColorButtons(FToolBarBuilder & ToolbarBuilder) const
```

AST · строки 91–100

```
93 Объявляет — const FSlateIcon AddColorIcon(FAppStyle::GetAppStyleSetName(), "FontEditor.Button_Add");
94 Вызывает ToolbarBuilder.AddToolBarButton(FColorViewerCommands::Get().AddColor, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(AddColorIcon))
97 Объявляет — const FSlateIcon RandomizeColorIcon(FAppStyle::GetAppStyleSetName(), "FontEditor.Update");
98 Вызывает ToolbarBuilder.AddToolBarButton(FColorViewerCommands::Get().RandomizeColor, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(RandomizeColorIcon))
```

<a id="sym-172918"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::AddToneMappingButtons

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.cpp, строка 102 · function

```
void UE::ImageWidgets::Sample::SColorViewerWidget::AddToneMappingButtons(FToolBarBuilder & ToolbarBuilder) const
```

AST · строки 102–118

```
104 Вызывает ToolbarBuilder.AddSeparator()
106 Вызывает ToolbarBuilder.BeginBlockGroup()
108 Объявляет — const FName& StyleSetName = FColorViewerStyle::Get().GetStyleSetName();
109 Объявляет — const FColorViewerCommands& Commands = FColorViewerCommands::Get();
111 Объявляет — const FSlateIcon RGBIcon(StyleSetName, "ToneMappingRGB");
112 Объявляет — const FSlateIcon LumIcon(StyleSetName, "ToneMappingLum");
114 Вызывает ToolbarBuilder.AddToolBarButton(Commands.ToneMappingRGB, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(RGBIcon))
115 Вызывает ToolbarBuilder.AddToolBarButton(Commands.ToneMappingLum, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(LumIcon))
117 Вызывает ToolbarBuilder.EndBlockGroup()
```

<a id="sym-172919"></a>

## UE::ImageWidgets::Sample::GetColorItemMetaData

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.cpp, строка 120 · function

```
TTuple<FText,FText,FText> UE::ImageWidgets::Sample::GetColorItemMetaData(const FColorViewer & ColorViewer,const FColorViewer::FColorItem * ColorItem)
```

AST · строки 120–131

```
122 Объявляет — const FText Name = ColorViewer.GetImageName(ColorItem->Guid);
124 Объявляет — const FText Info = FText::Format( LOCTEXT("ColorEntryInfoLabel", "{0}"), FText::AsTime(ColorItem->DateTime, EDateTimeStyle::Short, FText::GetInvariantTimeZone()));
127 Объявляет — const FText ToolTip = FText::Format( LOCTEXT("ColorEntryToolTip", "R {0}, G {1}, B {2}"), {ColorItem->Color.R, ColorItem->Color.G, ColorItem->Color.B});
130 Возвращает {Name, Info, ToolTip}
```

<a id="sym-172920"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::AddColor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.cpp, строка 133 · function

```
void UE::ImageWidgets::Sample::SColorViewerWidget::AddColor()
```

AST · строки 133–144

```
135 Если (const FColorViewer::FColorItem* ColorItem = ColorViewer->AddColor())
137   Объявляет — auto [Name, Info, ToolTip] = GetColorItemMetaData(*ColorViewer, ColorItem);
138   Объявляет — const FLinearColor ToneMappedColor = ColorViewer->GetDefaultToneMappedColor(ColorItem->Color);
140   Вызывает Catalog->AddItem(MakeShared<FImageCatalogItemData>(ColorItem->Guid, FSlateColorBrush(ToneMappedColor), Name, Info, ToolTip))
141   Вызывает Catalog->ClearSelection()
142   Вызывает Catalog->SelectItem(ColorItem->Guid)
```

<a id="sym-172921"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::RandomizeColor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.cpp, строка 146 · function

```
void UE::ImageWidgets::Sample::SColorViewerWidget::RandomizeColor()
```

AST · строки 146–155

```
148 Если (const FColorViewer::FColorItem* ColorItem = ColorViewer->RandomizeColor())
150   Объявляет — const auto [Name, Info, ToolTip] = GetColorItemMetaData(*ColorViewer, ColorItem);
151   Объявляет — const FLinearColor ToneMappedColor = ColorViewer->GetDefaultToneMappedColor(ColorItem->Color);
153   Вызывает Catalog->UpdateItem({ColorItem->Guid, FSlateColorBrush(ToneMappedColor), Name, Info, ToolTip})
```

<a id="sym-172922"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::RandomizeColorEnabled

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.cpp, строка 157 · function

```
bool UE::ImageWidgets::Sample::SColorViewerWidget::RandomizeColorEnabled() const
```

AST · строки 157–172

```
159 Объявляет — const IImageViewer::FImageInfo Info = ColorViewer->GetCurrentImageInfo();
160 Если (Info.bIsValid)
162   Если (const TOptional<FName> GroupName = Catalog->GetItemGroupName(Info.Guid))
164     Если (*GroupName == GroupColors)
166       Возвращает true
171 Возвращает false
```

<a id="sym-172923"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::GetGroupContextMenu

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.cpp, строка 174 · function

```
TSharedPtr<SWidget> UE::ImageWidgets::Sample::SColorViewerWidget::GetGroupContextMenu(FName GroupName) const
```

AST · строки 174–206

```
176 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
178 Объявляет — const int32 NumItems = Catalog->NumItems(GroupName);
179 Если (NumItems > 0)
181   Вызывает MenuBuilder.AddMenuEntry( NumItems == 1 ? FText::Format(LOCTEXT("DeleteGroupItem", "Delete single item in group"), NumItems) : FText::Format(LOCTEXT("DeleteAllGroupItems", "Delete all {0} items in group"), NumItems), LOCTEXT("DeleteGroupItems", "Deletes all items in this group."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Delete"), FUIAction(FExecuteAction::CreateLambda( [GroupName, Catalog = Catalog, ColorViewer = ColorViewer] { if (Catalog && ColorViewer) { for (int32 Index = Catalog->NumItems(GroupName) - 1; Index >= 0; --Index) { const TOptional<FGuid> Guid = Catalog->GetItemGuidAt(Index, GroupName); if (Guid.IsSet()) { Catalog->RemoveItem(Guid.GetValue()); ColorViewer->RemoveColor(Guid.GetValue()); } } } })))
205 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-172924"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::GetGroupContextMenu::__anoncf3954100202

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.cpp, строка 189 · function

```
UE::ImageWidgets::Sample::SColorViewerWidget::GetGroupContextMenu::__anoncf3954100202
```

Лямбда AST · строки 189–202

```
188 Захват лямбды — [GroupName, Catalog = Catalog, ColorViewer = ColorViewer]
190 Если (Catalog && ColorViewer)
192   Цикл — for (int32 Index = Catalog->NumItems(GroupName) - 1; Index >= 0; --Index)
194     Объявляет — const TOptional<FGuid> Guid = Catalog->GetItemGuidAt(Index, GroupName);
195     Если (Guid.IsSet())
197       Вызывает Catalog->RemoveItem(Guid.GetValue())
198       Вызывает ColorViewer->RemoveColor(Guid.GetValue())
```

<a id="sym-172925"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::GetItemsContextMenu

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.cpp, строка 208 · function

```
TSharedPtr<SWidget> UE::ImageWidgets::Sample::SColorViewerWidget::GetItemsContextMenu(const TArray<FGuid> & Guids) const
```

AST · строки 208–293

```
210 Вызывает checkSlow(!Guids.IsEmpty())
212 Объявляет — auto IsFavorite = [&Catalog = Catalog, &GroupFavorites = GroupFavorites](const FGuid& Guid) { const TOptional<FName> GroupName = Catalog->GetItemGroupName(Guid); return GroupName && *GroupName == GroupFavorites; };
218 Объявляет — const bool bHaveFavorites = Algo::AnyOf(Guids, IsFavorite);
219 Объявляет — const bool bHaveNonFavorites = !Algo::AllOf(Guids, IsFavorite);
221 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
223 Если (bHaveNonFavorites)
225   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddFavorite", "Add To Favorites"), LOCTEXT("AddFavoriteTooltip", "Adds the selected color(s) to the list of favorites."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Pinned"), FUIAction( FExecuteAction::CreateLambda( [Guids, Catalog = Catalog, GroupFavorites = GroupFavorites, GroupColors = GroupColors] { if (Catalog) { for (const FGuid& Guid : Guids) { const auto GroupName = Catalog->GetItemGroupName(Guid); if (GroupName && *GroupName == GroupColors) { Catalog->MoveItem(Guid, GroupFavorites); } Catalog->SelectItem(Guid); } } })))
248 Если (bHaveFavorites)
250   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveFavorite", "Remove from Favorites"), LOCTEXT("RemoveFavoriteTooltip", "Removes the selected color(s) from the list of favorites."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Unpinned"), FUIAction( FExecuteAction::CreateLambda( [Guids, Catalog = Catalog, GroupFavorites = GroupFavorites, GroupColors = GroupColors] { if (Catalog) { for (const FGuid& Guid : Guids) { const auto GroupName = Catalog->GetItemGroupName(Guid); if (GroupName && *GroupName == GroupFavorites) { Catalog->MoveItem(Guid, GroupColors); } Catalog->SelectItem(Guid); } } })))
273 Вызывает MenuBuilder.AddSeparator()
275 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteColors", "Delete"), LOCTEXT("DeleteColorsTooltip", "Deletes the selected color(s) from the catalog."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Delete"), FUIAction(FExecuteAction::CreateLambda( [Guids, Catalog = Catalog, ColorViewer = ColorViewer] { if (Catalog && ColorViewer) { for (const FGuid& Guid : Guids) { Catalog->RemoveItem(Guid); ColorViewer->RemoveColor(Guid); } } })))
292 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-172926"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::GetItemsContextMenu::__anoncf3954100302

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.cpp, строка 213 · function

```
UE::ImageWidgets::Sample::SColorViewerWidget::GetItemsContextMenu::__anoncf3954100302(const FGuid& Guid)
```

Лямбда AST · строки 213–216

```
212 Захват лямбды — [&Catalog = Catalog, &GroupFavorites = GroupFavorites]
214 Объявляет — const TOptional<FName> GroupName = Catalog->GetItemGroupName(Guid);
215 Возвращает GroupName && *GroupName == GroupFavorites
```

<a id="sym-172927"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::GetItemsContextMenu::__anoncf3954100402

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.cpp, строка 232 · function

```
UE::ImageWidgets::Sample::SColorViewerWidget::GetItemsContextMenu::__anoncf3954100402
```

Лямбда AST · строки 232–245

```
231 Захват лямбды — [Guids, Catalog = Catalog, GroupFavorites = GroupFavorites, GroupColors = GroupColors]
233 Если (Catalog)
235   Перебор — for (const FGuid& Guid : Guids)
237     Объявляет — const auto GroupName = Catalog->GetItemGroupName(Guid);
238     Если (GroupName && *GroupName == GroupColors)
240       Вызывает Catalog->MoveItem(Guid, GroupFavorites)
242     Вызывает Catalog->SelectItem(Guid)
```

<a id="sym-172928"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::GetItemsContextMenu::__anoncf3954100502

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.cpp, строка 257 · function

```
UE::ImageWidgets::Sample::SColorViewerWidget::GetItemsContextMenu::__anoncf3954100502
```

Лямбда AST · строки 257–270

```
256 Захват лямбды — [Guids, Catalog = Catalog, GroupFavorites = GroupFavorites, GroupColors = GroupColors]
258 Если (Catalog)
260   Перебор — for (const FGuid& Guid : Guids)
262     Объявляет — const auto GroupName = Catalog->GetItemGroupName(Guid);
263     Если (GroupName && *GroupName == GroupFavorites)
265       Вызывает Catalog->MoveItem(Guid, GroupColors)
267     Вызывает Catalog->SelectItem(Guid)
```

<a id="sym-172929"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::GetItemsContextMenu::__anoncf3954100602

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.cpp, строка 281 · function

```
UE::ImageWidgets::Sample::SColorViewerWidget::GetItemsContextMenu::__anoncf3954100602
```

Лямбда AST · строки 281–290

```
280 Захват лямбды — [Guids, Catalog = Catalog, ColorViewer = ColorViewer]
282 Если (Catalog && ColorViewer)
284   Перебор — for (const FGuid& Guid : Guids)
286     Вызывает Catalog->RemoveItem(Guid)
287     Вызывает ColorViewer->RemoveColor(Guid)
```

<a id="sym-172930"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::BindCommands

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.cpp, строка 295 · function

```
void UE::ImageWidgets::Sample::SColorViewerWidget::BindCommands()
```

AST · строки 295–331

```
297 Объявляет — const FColorViewerCommands& Commands = FColorViewerCommands::Get();
299 Записывает в CommandList значение MakeShared<FUICommandList>()
301 Вызывает CommandList->MapAction( Commands.AddColor, FExecuteAction::CreateSP(this, &SColorViewerWidget::AddColor) )
306 Вызывает CommandList->MapAction( Commands.RandomizeColor, FExecuteAction::CreateSP(this, &SColorViewerWidget::RandomizeColor), FCanExecuteAction::CreateSP(this, &SColorViewerWidget::RandomizeColorEnabled) )
312 Вызывает CommandList->MapAction( Commands.ToneMappingRGB, FExecuteAction::CreateSP(ColorViewer.ToSharedRef(), &FColorViewer::SetToneMapping, FToneMapping::EMode::RGB), FCanExecuteAction(), FIsActionChecked::CreateLambda([ColorViewer = ColorViewer] { return ColorViewer->GetToneMapping() == FToneMapping::EMode::RGB; }) )
322 Вызывает CommandList->MapAction( Commands.ToneMappingLum, FExecuteAction::CreateSP(ColorViewer.ToSharedRef(), &FColorViewer::SetToneMapping, FToneMapping::EMode::Lum), FCanExecuteAction(), FIsActionChecked::CreateLambda([ColorViewer = ColorViewer] { return ColorViewer->GetToneMapping() == FToneMapping::EMode::Lum; }) )
```

<a id="sym-172931"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::BindCommands::__anoncf3954100702

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.cpp, строка 317 · function

```
UE::ImageWidgets::Sample::SColorViewerWidget::BindCommands::__anoncf3954100702
```

Лямбда AST · строки 317–319

```
316 Захват лямбды — [ColorViewer = ColorViewer]
318 Возвращает ColorViewer->GetToneMapping() == FToneMapping::EMode::RGB
```

<a id="sym-172932"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::BindCommands::__anoncf3954100802

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.cpp, строка 327 · function

```
UE::ImageWidgets::Sample::SColorViewerWidget::BindCommands::__anoncf3954100802
```

Лямбда AST · строки 327–329

```
326 Захват лямбды — [ColorViewer = ColorViewer]
328 Возвращает ColorViewer->GetToneMapping() == FToneMapping::EMode::Lum
```

<a id="sym-172933"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::SLATE_BEGIN_ARGS

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.h, строка 21 · function

```
UE::ImageWidgets::Sample::SColorViewerWidget::SLATE_BEGIN_ARGS(SColorViewerWidget)
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-172934"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::SLATE_END_ARGS

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.h, строка 25 · prototype

```
UE::ImageWidgets::Sample::SColorViewerWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-172935"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::OnKeyDown

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.h, строка 31 · prototype

```
FReply UE::ImageWidgets::Sample::SColorViewerWidget::OnKeyDown(const FGeometry & Geometry,const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-0173.md#sym-172916)

Комментарий исходника

```
Forwards key presses to the command bindings.
```

<a id="sym-172936"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::BindCommands

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.h, строка 35 · prototype

```
void UE::ImageWidgets::Sample::SColorViewerWidget::BindCommands()
```

[Разбор связанной реализации](symbols-0173.md#sym-172930)

Комментарий исходника

```
Binds all the commands.
```

<a id="sym-172937"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::AddColorButtons

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.h, строка 38 · prototype

```
void UE::ImageWidgets::Sample::SColorViewerWidget::AddColorButtons(FToolBarBuilder & ToolbarBuilder) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172917)

Комментарий исходника

```
Functions for adding buttons as viewport toolbar extensions.
```

<a id="sym-172938"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::AddToneMappingButtons

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.h, строка 39 · prototype

```
void UE::ImageWidgets::Sample::SColorViewerWidget::AddToneMappingButtons(FToolBarBuilder & ToolbarBuilder) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172918)

<a id="sym-172939"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::AddColor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.h, строка 42 · prototype

```
void UE::ImageWidgets::Sample::SColorViewerWidget::AddColor()
```

[Разбор связанной реализации](symbols-0173.md#sym-172920)

Комментарий исходника

```
Add a new color entry to the catalog.
```

<a id="sym-172940"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::RandomizeColor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.h, строка 45 · prototype

```
void UE::ImageWidgets::Sample::SColorViewerWidget::RandomizeColor()
```

[Разбор связанной реализации](symbols-0173.md#sym-172921)

Комментарий исходника

```
Choose a random color for the current entry.
```

<a id="sym-172941"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::RandomizeColorEnabled

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.h, строка 48 · prototype

```
bool UE::ImageWidgets::Sample::SColorViewerWidget::RandomizeColorEnabled() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172922)

Комментарий исходника

```
Checks if the Randomize Color action is available.
```

<a id="sym-172942"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::GetGroupContextMenu

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.h, строка 51 · prototype

```
TSharedPtr<SWidget> UE::ImageWidgets::Sample::SColorViewerWidget::GetGroupContextMenu(FName GroupName) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172923)

Комментарий исходника

```
Creates a context menu for a group.
```

<a id="sym-172943"></a>

## UE::ImageWidgets::Sample::SColorViewerWidget::GetItemsContextMenu

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ColorViewerSample/ColorViewerWidget.h, строка 54 · prototype

```
TSharedPtr<SWidget> UE::ImageWidgets::Sample::SColorViewerWidget::GetItemsContextMenu(const TArray<FGuid> & Guids) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172925)

Комментарий исходника

```
Creates a context menu for a set of selected guids.
```

<a id="sym-172944"></a>

## UE::ImageWidgets::FImageABComparison::DECLARE_DELEGATE_RetVal

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageABComparison.h, строка 17 · function

```
UE::ImageWidgets::FImageABComparison::DECLARE_DELEGATE_RetVal(FGuid,FGetCurrentImageGuid)
```

Границы Ctags · строки 17–29

```
26 Вызывает check(ImageIsValid.IsBound())
27 Вызывает check(GetCurrentImageGuid.IsBound())
28 Вызывает check(GetImageName.IsBound())
```

<a id="sym-172945"></a>

## UE::ImageWidgets::FImageABComparison::CanSetABComparison

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageABComparison.h, строка 37 · function

```
bool UE::ImageWidgets::FImageABComparison::CanSetABComparison(EAorB AorB) const
```

AST · строки 37–45

```
39 Объявляет — const FGuid CurrentGuid = GetCurrentImageGuid.Execute();
40 Объявляет — const bool bGuidIsValidAndCurrentGuid = Guids[static_cast<int32>(AorB)].IsValid() && Guids[static_cast<int32>(AorB)] == CurrentGuid;
41 Объявляет — const bool bViewerHasValidImage = ImageIsValid.Execute(CurrentGuid);
42 Объявляет — const bool bGuidIsDisabledAndOtherGuidIsNotCurrentGuid = !Guids[static_cast<int32>(AorB)].IsValid() && Guids[!static_cast<bool>(AorB)] != CurrentGuid;
44 Возвращает bGuidIsValidAndCurrentGuid || (bViewerHasValidImage && bGuidIsDisabledAndOtherGuidIsNotCurrentGuid)
```

<a id="sym-172946"></a>

## UE::ImageWidgets::FImageABComparison::SetABComparison

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageABComparison.h, строка 47 · function

```
void UE::ImageWidgets::FImageABComparison::SetABComparison(EAorB AorB,const FGuid & Guid)
```

AST · строки 47–50

```
49 Записывает в Guids[static_cast<int32>(AorB)] значение Guid
```

<a id="sym-172947"></a>

## UE::ImageWidgets::FImageABComparison::ABComparisonIsSet

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageABComparison.h, строка 52 · function

```
bool UE::ImageWidgets::FImageABComparison::ABComparisonIsSet(EAorB AorB) const
```

AST · строки 52–55

```
54 Возвращает Guids[static_cast<int32>(AorB)].IsValid()
```

<a id="sym-172948"></a>

## UE::ImageWidgets::FImageABComparison::IsActive

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageABComparison.h, строка 57 · function

```
bool UE::ImageWidgets::FImageABComparison::IsActive() const
```

AST · строки 57–60

```
59 Возвращает Guids[static_cast<int32>(EAorB::A)].IsValid() && Guids[static_cast<int32>(EAorB::B)].IsValid()
```

<a id="sym-172949"></a>

## UE::ImageWidgets::FImageABComparison::GetGuidA

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageABComparison.h, строка 62 · function

```
const FGuid & UE::ImageWidgets::FImageABComparison::GetGuidA() const
```

Границы Ctags · строки 62–65

```
64 Возвращает Guids[static_cast<int32>(EAorB::A)]
```

<a id="sym-172950"></a>

## UE::ImageWidgets::FImageABComparison::GetGuidB

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageABComparison.h, строка 67 · function

```
const FGuid & UE::ImageWidgets::FImageABComparison::GetGuidB() const
```

Границы Ctags · строки 67–70

```
69 Возвращает Guids[static_cast<int32>(EAorB::B)]
```

<a id="sym-172951"></a>

## UE::ImageWidgets::FImageABComparison::GetName

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageABComparison.h, строка 72 · function

```
FText UE::ImageWidgets::FImageABComparison::GetName(EAorB AorB) const
```

AST · строки 72–75

```
74 Возвращает Guids[static_cast<int32>(AorB)].IsValid() ? GetImageName.Execute(Guids[static_cast<int32>(AorB)]) : FText()
```

<a id="sym-172952"></a>

## UE::ImageWidgets::CreateCheckerTexture

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.cpp, строка 19 · function

```
UTexture2D * UE::ImageWidgets::CreateCheckerTexture(const FColor & Color1,const FColor & Color2,const int32 CheckerSize)
```

AST · строки 19–83

```
21 Объявляет — constexpr EPixelFormat Format = PF_B8G8R8A8;
22 Объявляет — const int32 TextureSize = FMath::Min<int32>(FMath::RoundUpToPowerOfTwo(FMath::Max(GPixelFormats[PF_B8G8R8A8].BlockSizeX, CheckerSize)) * 2, 4096);
24 Объявляет — UTexture2D* CheckerTexture = UTexture2D::CreateTransient(TextureSize, TextureSize, Format);
25 Вызывает check(CheckerTexture != nullptr)
27 Вызывает UE_LOGF(LogImageWidgets, Verbose, "Creating background checker texture '%ls' with Color1=%ls, Color2=%ls, and Size=%d.", *CheckerTexture->GetName(), *Color1.ToHex(), *Color2.ToHex(), CheckerSize)
32 Записывает в CheckerTexture->LODGroup значение TEXTUREGROUP_Pixels2D
34 Объявляет — TIndirectArray<FTexture2DMipMap>& Mips = CheckerTexture->GetPlatformData()->Mips;
35 Объявляет — int32 MipSize = TextureSize;
36 Цикл с условием — while (MipSize >= GPixelFormats[Format].BlockSizeX)
38   Объявляет — const int32 MipIndex = MipSize == TextureSize ? 0 : Mips.Add(new FTexture2DMipMap(MipSize, MipSize, 1));
40   Объявляет — FByteBulkData& MipBulkData = Mips[MipIndex].BulkData;
42   Объявляет — FColor *const MipColorData = [&MipBulkData, MipIndex, MipSize] { FColor* ColorData = static_cast<FColor*>(MipBulkData.Lock(LOCK_READ_WRITE)); if (MipIndex > 0) { const int64 NumBlocks = MipSize / GPixelFormats[Format].BlockSizeX; const int64 NumBytes = NumBlocks * NumBlocks * GPixelFormats[Format].BlockBytes; ColorData = reinterpret_cast<FColor*>(MipBulkData.Realloc(NumBytes)); } return ColorData; }();
55   Если (MipSize > 1)
57     Объявляет — const int32 MipCheckerSize = MipSize / 2;
58     Цикл — for (int32 Y = 0; Y < MipSize; ++Y)
60       Объявляет — const bool bTop = Y < MipCheckerSize;
61       Цикл — for (int32 X = 0; X < MipSize; ++X)
63         Объявляет — const bool bLeft = X < MipCheckerSize;
64         Записывает в MipColorData[X + Y * MipSize] значение bTop == bLeft ? Color1 : Color2
68   Иначе
70     Записывает в *MipColorData значение FColor((static_cast<uint16>(Color1.R) + Color2.R) / 2, (static_cast<uint16>(Color1.G) + Color2.G) / 2, (static_cast<uint16>(Color1.B) + Color2.B) / 2)
75   Вызывает MipBulkData.Unlock()
77   Обновляет MipSize операцией /= с 2
80 Вызывает CheckerTexture->UpdateResource()
82 Возвращает CheckerTexture
```

<a id="sym-172953"></a>

## UE::ImageWidgets::CreateCheckerTexture::__anon3a9448db0102

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.cpp, строка 43 · function

```
UE::ImageWidgets::CreateCheckerTexture::__anon3a9448db0102
```

Лямбда AST · строки 43–53

```
42 Захват лямбды — [&MipBulkData, MipIndex, MipSize]
44 Объявляет — FColor* ColorData = static_cast<FColor*>(MipBulkData.Lock(LOCK_READ_WRITE));
45 Если (MipIndex > 0)
47   Объявляет — const int64 NumBlocks = MipSize / GPixelFormats[Format].BlockSizeX;
48   Объявляет — const int64 NumBytes = NumBlocks * NumBlocks * GPixelFormats[Format].BlockBytes;
50   Записывает в ColorData значение reinterpret_cast<FColor*>(MipBulkData.Realloc(NumBytes))
52 Возвращает ColorData
```

<a id="sym-172954"></a>

## UE::ImageWidgets::DestroyCheckerTexture

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.cpp, строка 85 · function

```
void UE::ImageWidgets::DestroyCheckerTexture(TStrongObjectPtr<UTexture2D> & CheckerTexture)
```

AST · строки 85–99

```
87 Если (CheckerTexture)
89   Вызывает UE_LOGF(LogImageWidgets, Verbose, "Destroying background checker texture '%ls'.", *CheckerTexture->GetName())
91   Если (CheckerTexture->GetResource())
93     Вызывает CheckerTexture->ReleaseResource()
95   Вызывает CheckerTexture->MarkAsGarbage()
97   Записывает в CheckerTexture значение nullptr
```

<a id="sym-172955"></a>

## UE::ImageWidgets::FImageViewportClient::FImageViewportClient

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.cpp, строка 101 · function

```
UE::ImageWidgets::FImageViewportClient::FImageViewportClient(const TWeakPtr<SEditorViewport> & InEditorViewport,FGetImageSize && InGetImageSize,FDrawImage && InDrawImage,FGetDrawSettings && InGetDrawSettings,FGetLayoutAndDPIScaleFactor && InGetLayoutAndDPIScaleFactor,FGetLayoutScaleFactor && InGetLayoutScaleFactor,const FImageABComparison * InABComparison,const SImageViewport::FControllerSettings & InControllerSettings)
```

AST · строки 101–124

```
105 Инициализирует — : FEditorViewportClient(nullptr, nullptr, InEditorViewport) , GetImageSize(MoveTemp(InGetImageSize)) , DrawImage(MoveTemp(InDrawImage)) , GetDrawSettings(MoveTemp(InGetDrawSettings)) , GetLayoutAndDPIScaleFactor(MoveTemp(InGetLayoutAndDPIScaleFactor)) , GetLayoutScaleFactor(MoveTemp(InGetLayoutScaleFactor)) , OnInputKey(InControllerSettings.OnInputKey) , ABComparison(InABComparison) , Controller(static_cast<FImageViewportController::EZoomMode>(InControllerSettings.DefaultZoomMode)) , bZoomOnResize(InControllerSettings.bZoomOnResize)
116 Вызывает check(GetImageSize.IsBound())
117 Вызывает check(DrawImage.IsBound())
118 Вызывает check(GetDrawSettings.IsBound())
119 Вызывает check(GetLayoutAndDPIScaleFactor.IsBound())
120 Вызывает check(GetLayoutScaleFactor.IsBound())
121 Вызывает check(ABComparison)
123 Вызывает SetRealtime(true)
```

<a id="sym-172956"></a>

## UE::ImageWidgets::FImageViewportClient::~FImageViewportClient

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.cpp, строка 126 · function

```
UE::ImageWidgets::FImageViewportClient::~FImageViewportClient()
```

AST · строки 126–132

```
128 Если (CheckerTexture)
130   Вызывает DestroyCheckerTexture(CheckerTexture)
```

<a id="sym-172957"></a>

## UE::ImageWidgets::FImageViewportClient::Draw

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.cpp, строка 134 · function

```
void UE::ImageWidgets::FImageViewportClient::Draw(FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 134–270

```
136 Объявляет — const SImageViewport::FDrawSettings DrawSettings = GetDrawSettings.Execute();
137 Вызывает CreateOrDestroyCheckerTextureIfSettingsChanged(DrawSettings)
139 Вызывает Canvas->Clear(DrawSettings.ClearColor)
141 Объявляет — const FIntPoint ImageSize = GetImageSize.Execute();
142 Если (ImageSize.X <= 0 || ImageSize.Y <= 0)
144   Завершает вызов без значения
147 Объявляет — const float LayoutAndDPIScale = GetLayoutAndDPIScaleFactor.Execute();
151 Объявляет — const FVector2d ScaledSize = FVector2d(InViewport->GetSizeXY()) / LayoutAndDPIScale;
152 Если (ScaledSize != CachedScaledViewportSize)
154   Если (CachedScaledViewportSize != FVector2d::ZeroVector)
156     Объявляет — const FImageViewportController::FZoomSettings OldZoomSettings = Controller.GetZoom();
157     Объявляет — const FVector2d OldPan = Controller.GetPan(FVector2d::Zero());
159     Если (OldZoomSettings.Mode != FImageViewportController::EZoomMode::Custom)
162       Вызывает Controller.SetZoom(OldZoomSettings.Mode, OldZoomSettings.Zoom, ImageSize, ScaledSize)
164     Иначе
164       Если (bZoomOnResize)
167         Объявляет — const double OldFillZoom = (CachedScaledViewportSize / FVector2d(ImageSize)).GetMin();
168         Объявляет — const double NewFillZoom = (ScaledSize / FVector2d(ImageSize)).GetMin();
169         Если (OldFillZoom > SMALL_NUMBER)
171           Вызывает Controller.SetZoom(FImageViewportController::EZoomMode::Custom, OldZoomSettings.Zoom * (NewFillZoom / OldFillZoom), ImageSize, ScaledSize)
178     Объявляет — const double NewZoom = Controller.GetZoom().Zoom;
179     Объявляет — const double PanScale = OldZoomSettings.Zoom > SMALL_NUMBER ? NewZoom / OldZoomSettings.Zoom : 1.0;
180     Объявляет — const FVector2d NewPan = OldPan * PanScale;
181     Объявляет — const FVector2d CurrentPan = Controller.GetPan(FVector2d::Zero());
182     Вызывает Controller.Pan(NewPan - CurrentPan)
185   Записывает в CachedScaledViewportSize значение ScaledSize
189 Объявляет — const float LayoutScale = GetLayoutScaleFactor.Execute();
192 Объявляет — const FVector2d ScaledViewportSize = FVector2d(InViewport->GetSizeXY()) / LayoutAndDPIScale;
193 Записывает в CachedPlacement значение GetPlacementProperties(ImageSize, ScaledViewportSize)
194 Записывает в bCachedPlacementIsValid значение true
196 Объявляет — const IImageViewer::FDrawProperties::FMip MipProperties = GetMipProperties();
199 Объявляет — const FVector2d DrawOffset = CachedPlacement.Offset * LayoutScale;
200 Объявляет — const FVector2d DrawSize = CachedPlacement.Size * LayoutScale;
203 Если (DrawSettings.bBorderEnabled)
205   Объявляет — FCanvasBoxItem Border(DrawOffset - DrawSettings.BorderThickness / 2.0, DrawSize + DrawSettings.BorderThickness);
206   Записывает в Border.LineThickness значение DrawSettings.BorderThickness
207   Вызывает Border.SetColor(DrawSettings.BorderColor)
208   Вызывает Canvas->DrawItem(Border)
212 Если (DrawSettings.bBackgroundColorEnabled || DrawSettings.bBackgroundCheckerEnabled)
214   Объявляет — FCanvasTileItem Background(DrawOffset, DrawSize, DrawSettings.BackgroundColor);
216   Объявляет — TRefCountPtr<FBatchedElementTexture2DPreviewParameters> BatchedElementParameters;
218   Если (DrawSettings.bBackgroundCheckerEnabled)
220     Если (ensure(CheckerTexture != nullptr))
222       Вызывает Background.SetColor(FLinearColor::White)
223       Записывает в Background.Texture значение CheckerTexture->GetResource()
225       Записывает в Background.UV1 значение FVector2D(ImageSize) / CheckerTexture->GetSizeX()
227       Записывает в BatchedElementParameters значение new FBatchedElementTexture2DPreviewParameters( -1, 0, 0, false, false, false, false, false, false)
229       Записывает в Background.BatchedElementParameters значение BatchedElementParameters.GetReference()
233   Вызывает Canvas->DrawItem(Background)
236 Объявляет — const double ABComparisonDividerX = [this, LayoutScale, &ImageSize] { if (bDraggingABComparisonDivider) { FIntPoint MousePos; Viewport->GetMousePos(MousePos); // Mouse pos is in RT pixel space; convert to unzoomed placement space FVector2d DividerPos = FVector2d(MousePos) / LayoutScale - CachedPlacement.Offset; DividerPos /= CachedPlacement.ZoomFactor; return DividerPos.X / ImageSize.X; } return ABComparisonDivider; }();
252 Объявляет — const IImageViewer::FDrawProperties::FABComparison ABComparisonProperties = [this, &ABComparisonDividerX]() -> IImageViewer::FDrawProperties::FABComparison { return {ABComparison->GetGuidA(), ABComparison->GetGuidB(), FMath::Clamp(ABComparisonDividerX, 0.0, 1.0)}; }();
258 Объявляет — const IImageViewer::FDrawProperties::FPlacement DrawPlacement{DrawOffset, DrawSize, CachedPlacement.ZoomFactor * LayoutScale};
259 Вызывает DrawImage.Execute(InViewport, Canvas, {DrawPlacement, MipProperties, ABComparisonProperties})
261 Если (ABComparison->IsActive())
263   Объявляет — const FVector2D LineStart(DrawOffset.X + DrawSize.X * ABComparisonDividerX, 0);
264   Объявляет — const FVector2D LineEnd(DrawOffset.X + DrawSize.X * ABComparisonDividerX, InViewport->GetSizeXY().Y);
265   Объявляет — FCanvasLineItem Line(LineStart, LineEnd);
266   Записывает в Line.LineThickness значение 2.0f
267   Вызывает Line.SetColor({0.5f, 0.5f, 0.5f, 1.0f})
268   Вызывает Canvas->DrawItem(Line)
```

<a id="sym-172958"></a>

## UE::ImageWidgets::FImageViewportClient::Draw::__anon3a9448db0202

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.cpp, строка 237 · function

```
UE::ImageWidgets::FImageViewportClient::Draw::__anon3a9448db0202
```

Лямбда AST · строки 237–250

```
236 Захват лямбды — [this, LayoutScale, &ImageSize]
238 Если (bDraggingABComparisonDivider)
240   Объявляет — FIntPoint MousePos;
241   Вызывает Viewport->GetMousePos(MousePos)
244   Объявляет — FVector2d DividerPos = FVector2d(MousePos) / LayoutScale - CachedPlacement.Offset;
245   Обновляет DividerPos операцией /= с CachedPlacement.ZoomFactor
247   Возвращает DividerPos.X / ImageSize.X
249 Возвращает ABComparisonDivider
```

<a id="sym-172959"></a>

## UE::ImageWidgets::FImageViewportClient::Draw::__anon3a9448db0302

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.cpp, строка 253 · function

```
IImageViewer::FDrawProperties::FABComparison UE::ImageWidgets::FImageViewportClient::Draw::__anon3a9448db0302()
```

Лямбда AST · строки 253–255

```
252 Захват лямбды — [this, &ABComparisonDividerX]
254 Возвращает {ABComparison->GetGuidA(), ABComparison->GetGuidB(), FMath::Clamp(ABComparisonDividerX, 0.0, 1.0)}
```

<a id="sym-172960"></a>

## UE::ImageWidgets::FImageViewportClient::GetCursor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.cpp, строка 272 · function

```
EMouseCursor::Type UE::ImageWidgets::FImageViewportClient::GetCursor(FViewport * InViewport,int32 X,int32 Y)
```

AST · строки 272–294

```
274 Если (bDragging)
276   Записывает в CachedMouseX значение X
277   Записывает в CachedMouseY значение Y
278   Возвращает EMouseCursor::GrabHandClosed
281 Если (bDraggingABComparisonDivider || MouseIsOverABComparisonDivider({X, Y}))
283   Возвращает EMouseCursor::ResizeLeftRight
286 Объявляет — const auto [PixelCoordsValid, PixelCoords] = GetPixelCoordinatesUnderCursor();
287 Объявляет — const FIntPoint ImageSize = GetImageSize.Execute();
288 Если (PixelCoordsValid && 0 <= PixelCoords.X && 0 <= PixelCoords.Y && PixelCoords.X < ImageSize.X && PixelCoords.Y < ImageSize.Y)
290   Возвращает EMouseCursor::Crosshairs
293 Возвращает EMouseCursor::Default
```

<a id="sym-172961"></a>

## UE::ImageWidgets::FImageViewportClient::InputKey

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.cpp, строка 296 · function

```
bool UE::ImageWidgets::FImageViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

AST · строки 296–337

```
298 Если (EventArgs.Event == IE_Pressed)
300   Если (EventArgs.Key == EKeys::MouseScrollUp || EventArgs.Key == EKeys::Add)
302     Объявляет — const auto [PixelCoordsValid, PixelCoords] = GetPixelCoordinatesUnderCursor();
303     Если (PixelCoordsValid)
305       Вызывает Controller.ZoomIn(PixelCoords, GetImageSize.Execute())
307     Возвращает true
310   Если (EventArgs.Key == EKeys::MouseScrollDown || EventArgs.Key == EKeys::Subtract)
312     Объявляет — const auto [PixelCoordsValid, PixelCoords] = GetPixelCoordinatesUnderCursor();
313     Если (PixelCoordsValid)
315       Вызывает Controller.ZoomOut(PixelCoords, GetImageSize.Execute())
317     Возвращает true
320   Если (EventArgs.Key == EKeys::F)
322     Вызывает Controller.Reset(GetImageSize.Execute(), GetScaledViewportSize())
324     Возвращает true
328 Если (OnInputKey.IsBound())
330   Если (OnInputKey.Execute(EventArgs))
332     Возвращает true
336 Возвращает FEditorViewportClient::InputKey(EventArgs)
```

<a id="sym-172962"></a>

## UE::ImageWidgets::FImageViewportClient::TrackingStarted

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.cpp, строка 339 · function

```
void UE::ImageWidgets::FImageViewportClient::TrackingStarted(const FInputEventState & InputState,bool bIsDraggingWidget,bool bNudge)
```

AST · строки 339–361

```
341 Если (!bIsDraggingWidget)
343   Объявляет — FIntPoint MousePos;
344   Вызывает InputState.GetViewport()->GetMousePos(MousePos)
346   Если (InputState.IsLeftMouseButtonPressed() && MouseIsOverABComparisonDivider(MousePos))
348     Записывает в bDraggingABComparisonDivider значение true
349     Завершает вызов без значения
352   Если (InputState.IsRightMouseButtonPressed())
354     Записывает в bDragging значение true
355     Записывает в DraggingStart значение MousePos
356     Завершает вызов без значения
360 Вызывает FEditorViewportClient::TrackingStarted(InputState, bIsDraggingWidget, bNudge)
```

<a id="sym-172963"></a>

## UE::ImageWidgets::FImageViewportClient::TrackingStopped

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.cpp, строка 363 · function

```
void UE::ImageWidgets::FImageViewportClient::TrackingStopped()
```

AST · строки 363–399

```
365 Если (bDraggingABComparisonDivider)
367   Записывает в bDraggingABComparisonDivider значение false
369   Объявляет — FIntPoint DraggingEnd;
370   Вызывает Viewport->GetMousePos(DraggingEnd)
372   Объявляет — const float LayoutScale = GetLayoutScaleFactor.Execute();
375   Объявляет — FVector2d DraggingEndPos = FVector2d(DraggingEnd) / LayoutScale - CachedPlacement.Offset;
376   Обновляет DraggingEndPos операцией /= с CachedPlacement.ZoomFactor
378   Объявляет — const FIntPoint ImageSize = GetImageSize.Execute();
379   Если (ImageSize.X > 0)
381     Записывает в ABComparisonDivider значение DraggingEndPos.X / ImageSize.X
385 Если (bDragging)
387   Записывает в bDragging значение false
389   Объявляет — FIntPoint DraggingEnd;
390   Вызывает Viewport->GetMousePos(DraggingEnd)
393   Вызывает Controller.Pan(FVector2d(DraggingEnd - DraggingStart) / GetLayoutAndDPIScaleFactor.Execute())
396 Записывает в RequiredCursorVisibiltyAndAppearance.bDontResetCursor значение true
398 Вызывает FEditorViewportClient::TrackingStopped()
```

<a id="sym-172964"></a>

## UE::ImageWidgets::FImageViewportClient::GetMipLevel

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.cpp, строка 401 · function

```
int32 UE::ImageWidgets::FImageViewportClient::GetMipLevel() const
```

AST · строки 401–404

```
403 Возвращает MipLevel
```

<a id="sym-172965"></a>

## UE::ImageWidgets::FImageViewportClient::SetMipLevel

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.cpp, строка 406 · function

```
void UE::ImageWidgets::FImageViewportClient::SetMipLevel(int32 InMipLevel)
```

Выполняет присваивание MipLevel из InMipLevel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 406–409

```
408 Записывает в MipLevel значение InMipLevel
```

<a id="sym-172966"></a>

## UE::ImageWidgets::FImageViewportClient::ResetController

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.cpp, строка 411 · function

```
void UE::ImageWidgets::FImageViewportClient::ResetController(FIntPoint ImageSize)
```

AST · строки 411–414

```
413 Вызывает Controller.Reset(ImageSize, GetScaledViewportSize())
```

<a id="sym-172967"></a>

## UE::ImageWidgets::FImageViewportClient::ResetZoom

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.cpp, строка 416 · function

```
void UE::ImageWidgets::FImageViewportClient::ResetZoom(FIntPoint ImageSize)
```

AST · строки 416–420

```
418 Объявляет — const FImageViewportController::FZoomSettings ZoomSettings = Controller.GetZoom();
419 Вызывает Controller.SetZoom(ZoomSettings.Mode, ZoomSettings.Zoom, ImageSize, GetScaledViewportSize())
```

<a id="sym-172968"></a>

## UE::ImageWidgets::FImageViewportClient::GetZoom

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.cpp, строка 422 · function

```
FImageViewportController::FZoomSettings UE::ImageWidgets::FImageViewportClient::GetZoom() const
```

AST · строки 422–427

```
424 Объявляет — FImageViewportController::FZoomSettings ZoomSettings = Controller.GetZoom();
425 Обновляет ZoomSettings.Zoom операцией *= с GetLayoutAndDPIScaleFactor.Execute()
426 Возвращает ZoomSettings
```

<a id="sym-172969"></a>

## UE::ImageWidgets::FImageViewportClient::SetZoom

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.cpp, строка 429 · function

```
void UE::ImageWidgets::FImageViewportClient::SetZoom(FImageViewportController::EZoomMode Mode,double Zoom)
```

AST · строки 429–432

```
431 Вызывает Controller.SetZoom(Mode, Zoom, GetImageSize.Execute(), GetScaledViewportSize())
```

<a id="sym-172970"></a>

## UE::ImageWidgets::FImageViewportClient::GetPixelCoordinatesUnderCursor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.cpp, строка 434 · function

```
TPair<bool,FVector2d> UE::ImageWidgets::FImageViewportClient::GetPixelCoordinatesUnderCursor() const
```

AST · строки 434–451

```
436 Если (!bCachedPlacementIsValid || CurrentMousePos == FIntPoint{-1, -1})
438   Возвращает {false, FVector2d::Zero()}
441 Объявляет — const float LayoutAndDPIScale = GetLayoutAndDPIScaleFactor.Execute();
444 Объявляет — const FVector2d MousePos((CurrentMousePos.X + 0.5) / LayoutAndDPIScale, (CurrentMousePos.Y + 0.5) / LayoutAndDPIScale);
445 Объявляет — const FVector2d CurrentDrag = GetCurrentDrag();
447 Объявляет — FVector2d CursorPos = FVector2d(MousePos) - CachedPlacement.Offset + CurrentDrag;
448 Обновляет CursorPos операцией /= с CachedPlacement.ZoomFactor
450 Возвращает {true, CursorPos}
```

<a id="sym-172971"></a>

## UE::ImageWidgets::FImageViewportClient::GetCurrentDrag

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.cpp, строка 453 · function

```
FVector2d UE::ImageWidgets::FImageViewportClient::GetCurrentDrag() const
```

AST · строки 453–464

```
455 Если (bDragging)
457   Объявляет — FIntPoint DraggingEnd;
458   Вызывает Viewport->GetMousePos(DraggingEnd)
461   Возвращает FVector2d(DraggingEnd - DraggingStart) / GetLayoutAndDPIScaleFactor.Execute()
463 Возвращает FVector2d::Zero()
```

<a id="sym-172972"></a>

## UE::ImageWidgets::FImageViewportClient::GetPlacementProperties

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.cpp, строка 466 · function

```
IImageViewer::FDrawProperties::FPlacement UE::ImageWidgets::FImageViewportClient::GetPlacementProperties(const FIntPoint ImageSize,const FVector2d ScaledViewportSize) const
```

AST · строки 466–478

```
469 Объявляет — const FVector2d CurrentDrag = GetCurrentDrag();
470 Объявляет — const FVector2d Pan = Controller.GetPan(CurrentDrag);
472 Объявляет — const double ZoomFactor = Controller.GetZoom().Zoom;
474 Объявляет — const FVector2d TileSize = FVector2d(ImageSize) * ZoomFactor;
475 Объявляет — const FVector2d TileOffset = (ScaledViewportSize - TileSize) / 2 + Pan;
477 Возвращает {TileOffset, TileSize, ZoomFactor}
```

<a id="sym-172973"></a>

## UE::ImageWidgets::FImageViewportClient::GetMipProperties

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.cpp, строка 480 · function

```
IImageViewer::FDrawProperties::FMip UE::ImageWidgets::FImageViewportClient::GetMipProperties() const
```

AST · строки 480–487

```
482 Объявляет — const double ZoomFactor = Controller.GetZoom().Zoom;
483 Объявляет — const float MipFactor = 1.0f / FMath::Pow(2.0f, MipLevel);
484 Объявляет — const float EffectiveMipLevel = ZoomFactor < MipFactor ? -1.0f : MipLevel;
486 Возвращает {EffectiveMipLevel}
```

<a id="sym-172974"></a>

## UE::ImageWidgets::FImageViewportClient::CreateOrDestroyCheckerTextureIfSettingsChanged

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.cpp, строка 489 · function

```
void UE::ImageWidgets::FImageViewportClient::CreateOrDestroyCheckerTextureIfSettingsChanged(const SImageViewport::FDrawSettings & DrawSettings)
```

AST · строки 489–511

```
491 Объявляет — const FCheckerTextureSettings NewCheckerTextureSettings{ DrawSettings.bBackgroundCheckerEnabled, DrawSettings.BackgroundCheckerColor1, DrawSettings.BackgroundCheckerColor2, DrawSettings.BackgroundCheckerSize };
495 Если (CachedCheckerTextureSettings != NewCheckerTextureSettings)
497   Если (CheckerTexture)
499     Вызывает DestroyCheckerTexture(CheckerTexture)
502   Если (NewCheckerTextureSettings.bEnabled)
504     Записывает в CheckerTexture значение TStrongObjectPtr<UTexture2D>(CreateCheckerTexture(NewCheckerTextureSettings.Color1.ToFColorSRGB(), NewCheckerTextureSettings.Color2.ToFColorSRGB(), NewCheckerTextureSettings.CheckerSize))
509   Записывает в CachedCheckerTextureSettings значение NewCheckerTextureSettings
```

<a id="sym-172975"></a>

## UE::ImageWidgets::FImageViewportClient::GetScaledViewportSize

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.cpp, строка 513 · function

```
FVector2d UE::ImageWidgets::FImageViewportClient::GetScaledViewportSize() const
```

AST · строки 513–517

```
516 Возвращает FVector2d(Viewport->GetSizeXY()) / GetLayoutAndDPIScaleFactor.Execute()
```

<a id="sym-172976"></a>

## UE::ImageWidgets::FImageViewportClient::MouseIsOverABComparisonDivider

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.cpp, строка 519 · function

```
bool UE::ImageWidgets::FImageViewportClient::MouseIsOverABComparisonDivider(const FIntPoint MousePos) const
```

AST · строки 519–526

```
522 Объявляет — const float LayoutScale = GetLayoutScaleFactor.Execute();
523 Объявляет — const double ABComparisonDividerPosition = (CachedPlacement.Offset.X + CachedPlacement.Size.X * ABComparisonDivider) * LayoutScale;
524 Объявляет — const double HitMargin = FMath::Max(4.0, 2.0 * LayoutScale);
525 Возвращает ABComparisonDividerPosition - HitMargin <= MousePos.X && MousePos.X <= ABComparisonDividerPosition + HitMargin
```

<a id="sym-172977"></a>

## UE::ImageWidgets::FImageViewportClient::FImageViewportClient

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.h, строка 26 · prototype

```
UE::ImageWidgets::FImageViewportClient::FImageViewportClient(const TWeakPtr<SEditorViewport> & InEditorViewport,FGetImageSize && InGetImageSize,FDrawImage && InDrawImage,FGetDrawSettings && InGetDrawSettings,FGetLayoutAndDPIScaleFactor && InGetLayoutAndDPIScaleFactor,FGetLayoutScaleFactor && InGetLayoutScaleFactor,const FImageABComparison * InABComparison,const SImageViewport::FControllerSettings & InControllerSettings)
```

[Разбор связанной реализации](symbols-0173.md#sym-172955)

<a id="sym-172978"></a>

## UE::ImageWidgets::FImageViewportClient::Draw

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.h, строка 32 · prototype

```
void UE::ImageWidgets::FImageViewportClient::Draw(FViewport * InViewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0173.md#sym-172957)

<a id="sym-172979"></a>

## UE::ImageWidgets::FImageViewportClient::GetCursor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.h, строка 35 · prototype

```
EMouseCursor::Type UE::ImageWidgets::FImageViewportClient::GetCursor(FViewport * InViewport,int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-0173.md#sym-172960)

Комментарий исходника

```
FEditorViewportClient overrides - begin
```

<a id="sym-172980"></a>

## UE::ImageWidgets::FImageViewportClient::InputKey

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.h, строка 36 · prototype

```
bool UE::ImageWidgets::FImageViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-0173.md#sym-172961)

<a id="sym-172981"></a>

## UE::ImageWidgets::FImageViewportClient::TrackingStarted

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.h, строка 37 · prototype

```
void UE::ImageWidgets::FImageViewportClient::TrackingStarted(const FInputEventState & InputState,bool bIsDraggingWidget,bool bNudge)
```

[Разбор связанной реализации](symbols-0173.md#sym-172962)

<a id="sym-172982"></a>

## UE::ImageWidgets::FImageViewportClient::TrackingStopped

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.h, строка 38 · prototype

```
void UE::ImageWidgets::FImageViewportClient::TrackingStopped()
```

[Разбор связанной реализации](symbols-0173.md#sym-172963)

<a id="sym-172983"></a>

## UE::ImageWidgets::FImageViewportClient::GetMipLevel

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.h, строка 41 · prototype

```
int32 UE::ImageWidgets::FImageViewportClient::GetMipLevel() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172964)

<a id="sym-172984"></a>

## UE::ImageWidgets::FImageViewportClient::SetMipLevel

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.h, строка 42 · prototype

```
void UE::ImageWidgets::FImageViewportClient::SetMipLevel(int32 InMipLevel)
```

[Разбор связанной реализации](symbols-0173.md#sym-172965)

<a id="sym-172985"></a>

## UE::ImageWidgets::FImageViewportClient::GetZoom

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.h, строка 43 · prototype

```
FImageViewportController::FZoomSettings UE::ImageWidgets::FImageViewportClient::GetZoom() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172968)

<a id="sym-172986"></a>

## UE::ImageWidgets::FImageViewportClient::SetZoom

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.h, строка 44 · prototype

```
void UE::ImageWidgets::FImageViewportClient::SetZoom(FImageViewportController::EZoomMode Mode,double Zoom)
```

[Разбор связанной реализации](symbols-0173.md#sym-172969)

<a id="sym-172987"></a>

## UE::ImageWidgets::FImageViewportClient::ResetController

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.h, строка 45 · prototype

```
void UE::ImageWidgets::FImageViewportClient::ResetController(FIntPoint ImageSize)
```

[Разбор связанной реализации](symbols-0173.md#sym-172966)

<a id="sym-172988"></a>

## UE::ImageWidgets::FImageViewportClient::ResetZoom

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.h, строка 46 · prototype

```
void UE::ImageWidgets::FImageViewportClient::ResetZoom(FIntPoint ImageSize)
```

[Разбор связанной реализации](symbols-0173.md#sym-172967)

<a id="sym-172989"></a>

## UE::ImageWidgets::FImageViewportClient::GetPixelCoordinatesUnderCursor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.h, строка 48 · prototype

```
TPair<bool,FVector2d> UE::ImageWidgets::FImageViewportClient::GetPixelCoordinatesUnderCursor() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172970)

<a id="sym-172990"></a>

## UE::ImageWidgets::FImageViewportClient::FCheckerTextureSettings::operator ==

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.h, строка 53 · prototype

```
bool UE::ImageWidgets::FImageViewportClient::FCheckerTextureSettings::operator ==(const FCheckerTextureSettings &) const
```

Явное объявление · строки 53–53

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-172991"></a>

## UE::ImageWidgets::FImageViewportClient::GetCurrentDrag

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.h, строка 61 · prototype

```
FVector2d UE::ImageWidgets::FImageViewportClient::GetCurrentDrag() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172971)

<a id="sym-172992"></a>

## UE::ImageWidgets::FImageViewportClient::GetPlacementProperties

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.h, строка 62 · prototype

```
IImageViewer::FDrawProperties::FPlacement UE::ImageWidgets::FImageViewportClient::GetPlacementProperties(FIntPoint ImageSize,FVector2d ScaledViewportSize) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172972)

<a id="sym-172993"></a>

## UE::ImageWidgets::FImageViewportClient::GetMipProperties

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.h, строка 63 · prototype

```
IImageViewer::FDrawProperties::FMip UE::ImageWidgets::FImageViewportClient::GetMipProperties() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172973)

<a id="sym-172994"></a>

## UE::ImageWidgets::FImageViewportClient::CreateOrDestroyCheckerTextureIfSettingsChanged

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.h, строка 65 · prototype

```
void UE::ImageWidgets::FImageViewportClient::CreateOrDestroyCheckerTextureIfSettingsChanged(const SImageViewport::FDrawSettings & DrawSettings)
```

[Разбор связанной реализации](symbols-0173.md#sym-172974)

<a id="sym-172995"></a>

## UE::ImageWidgets::FImageViewportClient::MouseIsOverABComparisonDivider

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.h, строка 66 · prototype

```
bool UE::ImageWidgets::FImageViewportClient::MouseIsOverABComparisonDivider(FIntPoint MousePos) const
```

[Разбор связанной реализации](symbols-0173.md#sym-172976)

<a id="sym-172996"></a>

## UE::ImageWidgets::FImageViewportClient::GetScaledViewportSize

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportClient.h, строка 68 · prototype

```
FVector2d UE::ImageWidgets::FImageViewportClient::GetScaledViewportSize() const
```

[Разбор связанной реализации](symbols-0173.md#sym-172975)

<a id="sym-172997"></a>

## UE::ImageWidgets::ImageViewportController_Local::GetZoomLevels

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportController.cpp, строка 9 · function

```
const TArray<double> & UE::ImageWidgets::ImageViewportController_Local::GetZoomLevels()
```

Границы Ctags · строки 9–34

```
11 Объявляет — constexpr double ZoomMin = 1.0 / 64;
12 Объявляет — constexpr double ZoomMax = 64.0;
13 Объявляет — constexpr int32 ZoomStepsToDouble = 8;
14 Объявляет — constexpr double ZoomPowerIncrement = 1.0 / ZoomStepsToDouble;
16 Объявляет — static TArray<double> ZoomLevels = [] { const int32 ZoomMinPower = FMath::RoundToInt32(FMath::Log2(ZoomMin)); const int32 ZoomMaxPower = FMath::RoundToInt32(FMath::Log2(ZoomMax)); const int32 Num = (ZoomMaxPower - ZoomMinPower) * ZoomStepsToDouble + 1; TArray<double> Result; Result.Reserve(Num); for (double Power = ZoomMinPower; Power <= ZoomMaxPower; Power += ZoomPowerIncrement) { Result.Add(FMath::Pow(2.0, Power)); } return Result; }();
33 Возвращает ZoomLevels
```

<a id="sym-172998"></a>

## UE::ImageWidgets::ImageViewportController_Local::GetZoomLevels::__anondb4fece00102

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportController.cpp, строка 17 · function

```
UE::ImageWidgets::ImageViewportController_Local::GetZoomLevels::__anondb4fece00102
```

Лямбда AST · строки 17–31

```
16 Захват лямбды — []
18 Объявляет — const int32 ZoomMinPower = FMath::RoundToInt32(FMath::Log2(ZoomMin));
19 Объявляет — const int32 ZoomMaxPower = FMath::RoundToInt32(FMath::Log2(ZoomMax));
20 Объявляет — const int32 Num = (ZoomMaxPower - ZoomMinPower) * ZoomStepsToDouble + 1;
22 Объявляет — TArray<double> Result;
23 Вызывает Result.Reserve(Num)
25 Цикл — for (double Power = ZoomMinPower; Power <= ZoomMaxPower; Power += ZoomPowerIncrement)
27   Вызывает Result.Add(FMath::Pow(2.0, Power))
30 Возвращает Result
```

<a id="sym-172999"></a>

## UE::ImageWidgets::ImageViewportController_Local::ZoomIn

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportController.cpp, строка 36 · function

```
double UE::ImageWidgets::ImageViewportController_Local::ZoomIn(const double CurrentZoom)
```

AST · строки 36–52

```
38 Объявляет — const TArray<double>& ZoomLevels = GetZoomLevels();
39 Объявляет — const int32 Index = Algo::LowerBound(ZoomLevels, CurrentZoom);
41 Если (Index >= ZoomLevels.Num())
43   Возвращает ZoomLevels.Last()
46 Если (CurrentZoom < ZoomLevels[Index])
48   Возвращает ZoomLevels[Index]
51 Возвращает ZoomLevels[FMath::Min(Index + 1, ZoomLevels.Num() - 1)]
```

<a id="sym-173000"></a>

## UE::ImageWidgets::ImageViewportController_Local::ZoomOut

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportController.cpp, строка 54 · function

```
double UE::ImageWidgets::ImageViewportController_Local::ZoomOut(const double CurrentZoom)
```

AST · строки 54–70

```
56 Объявляет — const TArray<double>& ZoomLevels = GetZoomLevels();
57 Объявляет — const int32 Index = Algo::LowerBound(ZoomLevels, CurrentZoom);
59 Если (Index >= ZoomLevels.Num())
61   Возвращает ZoomLevels.Last()
64 Если (CurrentZoom > ZoomLevels[Index])
66   Возвращает ZoomLevels[Index]
69 Возвращает ZoomLevels[FMath::Max(0, Index - 1)]
```

