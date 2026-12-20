# Записи 1436001–1437000

[По модулям](README.md) · [Предыдущий том](symbols-1436.md) · [Следующий том](symbols-1438.md)

<a id="sym-1436001"></a>

## UE::Geometry::FMarchingCubes::initialize_cell_values_nohash

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 461 · function

```
void UE::Geometry::FMarchingCubes::initialize_cell_values_nohash(FGridCell & Cell,bool Shift)
```

AST · строки 461–477

```
463 Если (Shift)
465   Записывает в Cell.f[1] значение corner_value_nohash(Cell.i[1])
466   Записывает в Cell.f[2] значение corner_value_nohash(Cell.i[2])
467   Записывает в Cell.f[5] значение corner_value_nohash(Cell.i[5])
468   Записывает в Cell.f[6] значение corner_value_nohash(Cell.i[6])
470 Иначе
472   Цикл — for (int i = 0; i < 8; ++i)
474     Записывает в Cell.f[i] значение corner_value_nohash(Cell.i[i])
```

<a id="sym-1436002"></a>

## UE::Geometry::FMarchingCubes::initialize_cell

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 484 · function

```
void UE::Geometry::FMarchingCubes::initialize_cell(FGridCell & Cell,const FVector3i & Idx)
```

AST · строки 484–503

```
486 Записывает в Cell.i[0] значение FVector3i(Idx.X + 0, Idx.Y + 0, Idx.Z + 0)
487 Записывает в Cell.i[1] значение FVector3i(Idx.X + 1, Idx.Y + 0, Idx.Z + 0)
488 Записывает в Cell.i[2] значение FVector3i(Idx.X + 1, Idx.Y + 0, Idx.Z + 1)
489 Записывает в Cell.i[3] значение FVector3i(Idx.X + 0, Idx.Y + 0, Idx.Z + 1)
490 Записывает в Cell.i[4] значение FVector3i(Idx.X + 0, Idx.Y + 1, Idx.Z + 0)
491 Записывает в Cell.i[5] значение FVector3i(Idx.X + 1, Idx.Y + 1, Idx.Z + 0)
492 Записывает в Cell.i[6] значение FVector3i(Idx.X + 1, Idx.Y + 1, Idx.Z + 1)
493 Записывает в Cell.i[7] значение FVector3i(Idx.X + 0, Idx.Y + 1, Idx.Z + 1)
495 Если (bEnableValueCaching)
497   Вызывает initialize_cell_values_grid(Cell, false)
499 Иначе
501   Вызывает initialize_cell_values_nohash(Cell, false)
```

<a id="sym-1436003"></a>

## UE::Geometry::FMarchingCubes::shift_cell_x

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 509 · function

```
void UE::Geometry::FMarchingCubes::shift_cell_x(FGridCell & Cell,int XIdx)
```

AST · строки 509–527

```
511 Записывает в Cell.f[0] значение Cell.f[1]
512 Записывает в Cell.f[3] значение Cell.f[2]
513 Записывает в Cell.f[4] значение Cell.f[5]
514 Записывает в Cell.f[7] значение Cell.f[6]
516 Записывает в Cell.i[0].X значение XIdx
516 Записывает в Cell.i[1].X значение XIdx+1
516 Записывает в Cell.i[2].X значение XIdx+1
516 Записывает в Cell.i[3].X значение XIdx
517 Записывает в Cell.i[4].X значение XIdx
517 Записывает в Cell.i[5].X значение XIdx+1
517 Записывает в Cell.i[6].X значение XIdx+1
517 Записывает в Cell.i[7].X значение XIdx
519 Если (bEnableValueCaching)
521   Вызывает initialize_cell_values_grid(Cell, true)
523 Иначе
525   Вызывает initialize_cell_values_nohash(Cell, true)
```

<a id="sym-1436004"></a>

## UE::Geometry::FMarchingCubes::InitHashTables

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 530 · function

```
void UE::Geometry::FMarchingCubes::InitHashTables()
```

AST · строки 530–536

```
532 Вызывает EdgeVertexSections.Reset()
533 Вызывает EdgeVertexSections.SetNum((int32)NumEdgeVertexSections)
534 Вызывает EdgeVertexSectionLocks.Reset()
535 Вызывает EdgeVertexSectionLocks.SetNum((int32)NumEdgeVertexSections)
```

<a id="sym-1436005"></a>

## UE::Geometry::FMarchingCubes::generate_parallel

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 545 · function

```
void UE::Geometry::FMarchingCubes::generate_parallel()
```

AST · строки 545–574

```
547 Записывает в parallel_mesh_access значение true
550 Вызывает ParallelFor(CellDimensions.Z, [this](int32 ZIdx) { FGridCell Cell; int vertTArray[12]; for (int yi = 0; yi < CellDimensions.Y; ++yi) { if (CancelF()) { return; } // compute full cell at x=0, then slide along x row, which saves half of value computes FVector3i Idx(0, yi, ZIdx); initialize_cell(Cell, Idx); polygonize_cell(Cell, vertTArray); for (int XIdx = 1; XIdx < CellDimensions.X; ++XIdx) { shift_cell_x(Cell, XIdx); polygonize_cell(Cell, vertTArray); } } })
573 Записывает в parallel_mesh_access значение false
```

<a id="sym-1436006"></a>

## UE::Geometry::FMarchingCubes::generate_parallel::__anon8a4ad8040202

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 551 · function

```
UE::Geometry::FMarchingCubes::generate_parallel::__anon8a4ad8040202(int32 ZIdx)
```

Лямбда AST · строки 551–570

```
550 Захват лямбды — [this]
552 Объявляет — FGridCell Cell;
553 Объявляет — int vertTArray[12];
554 Цикл — for (int yi = 0; yi < CellDimensions.Y; ++yi)
556   Если (CancelF())
558     Завершает вызов без значения
561   Объявляет — FVector3i Idx(0, yi, ZIdx);
562   Вызывает initialize_cell(Cell, Idx)
563   Вызывает polygonize_cell(Cell, vertTArray)
564   Цикл — for (int XIdx = 1; XIdx < CellDimensions.X; ++XIdx)
566     Вызывает shift_cell_x(Cell, XIdx)
567     Вызывает polygonize_cell(Cell, vertTArray)
```

<a id="sym-1436007"></a>

## UE::Geometry::FMarchingCubes::generate_basic

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 582 · function

```
void UE::Geometry::FMarchingCubes::generate_basic()
```

AST · строки 582–607

```
584 Объявляет — FGridCell Cell;
585 Объявляет — int vertTArray[12];
587 Цикл — for (int ZIdx = 0; ZIdx < CellDimensions.Z; ++ZIdx)
589   Цикл — for (int yi = 0; yi < CellDimensions.Y; ++yi)
591     Если (CancelF())
593       Завершает вызов без значения
596     Объявляет — FVector3i Idx(0, yi, ZIdx);
597     Вызывает initialize_cell(Cell, Idx)
598     Вызывает polygonize_cell(Cell, vertTArray)
599     Цикл — for (int XIdx = 1; XIdx < CellDimensions.X; ++XIdx)
601       Вызывает shift_cell_x(Cell, XIdx)
602       Вызывает polygonize_cell(Cell, vertTArray)
```

<a id="sym-1436008"></a>

## UE::Geometry::FMarchingCubes::generate_continuation

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 615 · function

```
void UE::Geometry::FMarchingCubes::generate_continuation(TArrayView<const FVector3d> Seeds)
```

AST · строки 615–658

```
617 Объявляет — FGridCell Cell;
618 Объявляет — int vertTArray[12];
620 Вызывает BlockedDoneCells.Reset(CellDimensions.X, CellDimensions.Y, CellDimensions.Z, 0)
622 Объявляет — TArray<FVector3i> stack;
624 Перебор — for (FVector3d seed : Seeds)
626   Объявляет — FVector3i seed_idx = cell_index(seed);
627   Если (!BlockedDoneCells.IsValidIndex(seed_idx) || BlockedDoneCells.GetValue(seed_idx.X, seed_idx.Y, seed_idx.Z) == 1)
629     Переходит к следующей итерации — continue;
631   Вызывает stack.Add(seed_idx)
632   Вызывает BlockedDoneCells.SetValue(seed_idx.X, seed_idx.Y, seed_idx.Z, 1)
634   Цикл с условием — while ( stack.Num() > 0 )
636     Объявляет — FVector3i Idx = stack[stack.Num()-1];
637     Вызывает stack.RemoveAt(stack.Num()-1)
638     Если (CancelF())
640       Завершает вызов без значения
643     Вызывает initialize_cell(Cell, Idx)
644     Если ( polygonize_cell(Cell, vertTArray) )
646       Перебор — for ( FVector3i o : IndexUtil::GridOffsets6 )
648         Объявляет — FVector3i nbr_idx = Idx + o;
649         Если (GridBounds.Contains(nbr_idx) && BlockedDoneCells.GetValue(nbr_idx.X, nbr_idx.Y, nbr_idx.Z) == 0)
651           Вызывает stack.Add(nbr_idx)
652           Вызывает BlockedDoneCells.SetValue(nbr_idx.X, nbr_idx.Y, nbr_idx.Z, 1)
```

<a id="sym-1436009"></a>

## UE::Geometry::FMarchingCubes::generate_continuation_parallel

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 666 · function

```
void UE::Geometry::FMarchingCubes::generate_continuation_parallel(TArrayView<const FVector3d> Seeds)
```

AST · строки 666–765

```
684 Записывает в parallel_mesh_access значение true
687 Объявляет — static constexpr int MaxNeighboursPerActiveCell = 100;
690 Объявляет — TArray<FVector3i> ActiveCells;
693 Перебор — for (FVector3d Seed : Seeds)
695   Объявляет — FVector3i seed_idx = cell_index(Seed);
696   Если ( BlockedDoneCells.IsValidIndex(seed_idx) && set_cell_if_not_done(seed_idx) )
698     Вызывает ActiveCells.Add(seed_idx)
703 Объявляет — TArray<FVector3i> NewActiveCells;
704 Объявляет — FCriticalSection NewActiveCellsLock;
706 Цикл с условием — while (ActiveCells.Num() > 0)
709   Вызывает ParallelFor(ActiveCells.Num(), [&](int32 Idx) { FVector3i InitialCellIndex = ActiveCells[Idx]; if (CancelF()) { return; } FGridCell TempCell; int TempArray[12]; // we will process up to MaxNeighboursPerActiveCell new cells in each ParallelFor iteration TArray<FVector3i, TInlineAllocator<64>> LocalStack; LocalStack.Add(InitialCellIndex); int32 CellsProcessed = 0; while (LocalStack.Num() > 0 && CellsProcessed++ < MaxNeighboursPerActiveCell) { FVector3i CellIndex = LocalStack.Pop(EAllowShrinking::No); initialize_cell(TempCell, CellIndex); if (polygonize_cell(TempCell, TempArray)) { // found crossing for (FVector3i GridOffset : IndexUtil::GridOffsets6) { FVector3i NbrCellIndex = CellIndex + GridOffset; if (GridBounds.Contains(NbrCellIndex)) { if (set_cell_if_not_done(NbrCellIndex) == true) { LocalStack.Add(NbrCellIndex); } } } } } // if stack is not empty, ie hit MaxNeighboursPerActiveCell, add remaining cells to next-pass Active list if (LocalStack.Num() > 0) { NewActiveCellsLock.Lock(); NewActiveCells.Append(LocalStack); NewActiveCellsLock.Unlock(); } })
757   Вызывает ActiveCells.Reset()
758   Если (NewActiveCells.Num() > 0)
760     Вызывает Swap(ActiveCells, NewActiveCells)
764 Записывает в parallel_mesh_access значение false
```

<a id="sym-1436010"></a>

## UE::Geometry::FMarchingCubes::generate_continuation_parallel::__anon8a4ad8040302

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 710 · function

```
UE::Geometry::FMarchingCubes::generate_continuation_parallel::__anon8a4ad8040302(int32 Idx)
```

Лямбда AST · строки 710–755

```
709 Захват лямбды — [&]
711 Объявляет — FVector3i InitialCellIndex = ActiveCells[Idx];
712 Если (CancelF())
714   Завершает вызов без значения
717 Объявляет — FGridCell TempCell;
718 Объявляет — int TempArray[12];
721 Объявляет — TArray<FVector3i, TInlineAllocator<64>> LocalStack;
722 Вызывает LocalStack.Add(InitialCellIndex)
723 Объявляет — int32 CellsProcessed = 0;
725 Цикл с условием — while (LocalStack.Num() > 0 && CellsProcessed++ < MaxNeighboursPerActiveCell)
727   Объявляет — FVector3i CellIndex = LocalStack.Pop(EAllowShrinking::No);
729   Вызывает initialize_cell(TempCell, CellIndex)
730   Если (polygonize_cell(TempCell, TempArray))
733     Перебор — for (FVector3i GridOffset : IndexUtil::GridOffsets6)
735       Объявляет — FVector3i NbrCellIndex = CellIndex + GridOffset;
736       Если (GridBounds.Contains(NbrCellIndex))
738         Если (set_cell_if_not_done(NbrCellIndex) == true)
740           Вызывает LocalStack.Add(NbrCellIndex)
748 Если (LocalStack.Num() > 0)
750   Вызывает NewActiveCellsLock.Lock()
751   Вызывает NewActiveCells.Append(LocalStack)
752   Вызывает NewActiveCellsLock.Unlock()
```

<a id="sym-1436011"></a>

## UE::Geometry::FMarchingCubes::set_cell_if_not_done

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 770 · function

```
bool UE::Geometry::FMarchingCubes::set_cell_if_not_done(const FVector3i & Idx)
```

AST · строки 770–784

```
772 Объявляет — bool was_set = false;
774 Вызывает BlockedDoneCells.ProcessValueThreadSafe(Idx.X, Idx.Y, Idx.Z, [&](int& CellValue) { if (CellValue == 0) { CellValue = 1; was_set = true; } })
783 Возвращает was_set
```

<a id="sym-1436012"></a>

## UE::Geometry::FMarchingCubes::set_cell_if_not_done::__anon8a4ad8040402

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 775 · function

```
UE::Geometry::FMarchingCubes::set_cell_if_not_done::__anon8a4ad8040402(int& CellValue)
```

Лямбда AST · строки 775–781

```
774 Захват лямбды — [&]
776 Если (CellValue == 0)
778   Записывает в CellValue значение 1
779   Записывает в was_set значение true
```

<a id="sym-1436013"></a>

## UE::Geometry::FMarchingCubes::polygonize_cell

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 793 · function

```
bool UE::Geometry::FMarchingCubes::polygonize_cell(FGridCell & Cell,int VertIndexArray[])
```

AST · строки 793–855

```
799 Объявляет — int cubeindex = 0, Shift = 1;
800 Цикл — for (int i = 0; i < 8; ++i)
802   Если (Cell.f[i] < IsoValue)
804     Обновляет cubeindex операцией |= с Shift
806   Обновляет Shift операцией <<= с 1
810 Если (EdgeTable[cubeindex] == 0)
812   Возвращает false
818 Записывает в Shift значение 1
819 Объявляет — TVector<double> pa = TVector<double>::Zero(), pb = TVector<double>::Zero();
820 Цикл — for (int i = 0; i <= 11; i++)
822   Если ((EdgeTable[cubeindex] & Shift) != 0)
824     Объявляет — int a = EdgeIndices[i][0], b = EdgeIndices[i][1];
825     Записывает в VertIndexArray[i] значение edge_vertex_id(Cell.i[a], Cell.i[b], Cell.f[a], Cell.f[b])
827   Обновляет Shift операцией <<= с 1
830 Объявляет — int64 CellHash = corner_hash(Cell.i[0]);
834 Объявляет — int tri_count = 0;
835 Цикл — for (uint64 tris = TriTable[cubeindex]; tris != 0; tris >>= 12)
837   Объявляет — int ta = int(tris & 0xf);
838   Объявляет — int tb = int((tris >> 4) & 0xf);
839   Объявляет — int tc = int((tris >> 8) & 0xf);
840   Объявляет — int a = VertIndexArray[ta], b = VertIndexArray[tb], c = VertIndexArray[tc];
845   Если (!ensure(a != b && a != c && b != c))
847     Переходит к следующей итерации — continue;
850   Вызывает append_triangle(a, b, c, CellHash)
851   Операция — tri_count++
854 Возвращает (tri_count > 0)
```

<a id="sym-1436014"></a>

## UE::Geometry::FMarchingCubes::GetVertexSectionIndex

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 868 · function

```
int UE::Geometry::FMarchingCubes::GetVertexSectionIndex(int64 hash)
```

AST · строки 868–871

```
870 Возвращает (int32)(hash % (NumVertexSections - 1))
```

<a id="sym-1436015"></a>

## UE::Geometry::FMarchingCubes::append_vertex

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 876 · function

```
int UE::Geometry::FMarchingCubes::append_vertex(TVector<double> V,int64 CellHash)
```

AST · строки 876–892

```
878 Объявляет — int SectionIndex = GetVertexSectionIndex(CellHash);
879 Объявляет — int32 NewIndex = VertexCounter++;
881 Если (parallel_mesh_access)
883   Объявляет — FScopeLock Lock(&VertexSectionLocks[SectionIndex]);
884   Вызывает VertexSectionLists[SectionIndex].Add(FIndexedVertex{ NewIndex, V })
886 Иначе
888   Вызывает VertexSectionLists[SectionIndex].Add(FIndexedVertex{ NewIndex, V })
891 Возвращает NewIndex
```

<a id="sym-1436016"></a>

## UE::Geometry::FMarchingCubes::GetTriangleSectionIndex

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 898 · function

```
int UE::Geometry::FMarchingCubes::GetTriangleSectionIndex(int64 hash)
```

AST · строки 898–901

```
900 Возвращает (int32)(hash % (NumTriangleSections - 1))
```

<a id="sym-1436017"></a>

## UE::Geometry::FMarchingCubes::append_triangle

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 906 · function

```
void UE::Geometry::FMarchingCubes::append_triangle(int A,int B,int C,int64 CellHash)
```

AST · строки 906–918

```
908 Объявляет — int SectionIndex = GetTriangleSectionIndex(CellHash);
909 Если (parallel_mesh_access)
911   Объявляет — FScopeLock Lock(&TriangleSectionLocks[SectionIndex]);
912   Вызывает TriangleSectionLists[SectionIndex].Add(FIndex3i(A, B, C))
914 Иначе
916   Вызывает TriangleSectionLists[SectionIndex].Add(FIndex3i(A, B, C))
```

<a id="sym-1436018"></a>

## UE::Geometry::FMarchingCubes::ResetMesh

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 924 · function

```
void UE::Geometry::FMarchingCubes::ResetMesh()
```

AST · строки 924–934

```
926 Вызывает VertexSectionLocks.SetNum((int32)NumVertexSections)
927 Вызывает VertexSectionLists.Reset()
928 Вызывает VertexSectionLists.SetNum((int32)NumVertexSections)
929 Записывает в VertexCounter значение 0
931 Вызывает TriangleSectionLocks.SetNum((int32)NumTriangleSections)
932 Вызывает TriangleSectionLists.Reset()
933 Вызывает TriangleSectionLists.SetNum((int32)NumTriangleSections)
```

<a id="sym-1436019"></a>

## UE::Geometry::FMarchingCubes::BuildMesh

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 940 · function

```
void UE::Geometry::FMarchingCubes::BuildMesh()
```

AST · строки 940–966

```
942 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Geometry_MCMesh_BuildMesh)
944 Объявляет — int32 NumVertices = VertexCounter;
945 Объявляет — TArray<FVector3d> VertexBuffer;
946 Вызывает VertexBuffer.SetNum(NumVertices)
947 Перебор — for (const TArray<FIndexedVertex>& VertexList : VertexSectionLists)
949   Перебор — for (FIndexedVertex Vtx : VertexList)
951     Записывает в VertexBuffer[Vtx.Index] значение Vtx.Position
954 Цикл — for (int32 k = 0; k < NumVertices; ++k)
956   Объявляет — int32 vid = AppendVertex(VertexBuffer[k]);
959 Перебор — for (const TArray<FIndex3i>& TriangleList : TriangleSectionLists)
961   Перебор — for (FIndex3i Tri : TriangleList)
963     Вызывает AppendTriangle(Tri.A, Tri.B, Tri.C)
```

<a id="sym-1436020"></a>

## UE::Geometry::FMarchingCubes::find_iso

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 973 · function

```
void UE::Geometry::FMarchingCubes::find_iso(const TVector<double> & P1,const TVector<double> & P2,double ValP1,double ValP2,TVector<double> & PIso)
```

AST · строки 973–1057

```
982 Объявляет — const double dt = 0.999999;
983 Если (FMath::Abs(ValP1 - ValP2) < 0.00001)
985   Записывает в PIso значение (P1 + P2) * 0.5
986   Завершает вызов без значения
988 Если (FMath::Abs(IsoValue - ValP1) < 0.00001)
990   Записывает в PIso значение dt * P1 + (1.0 - dt) * P2
991   Завершает вызов без значения
993 Если (FMath::Abs(IsoValue - ValP2) < 0.00001)
995   Записывает в PIso значение (dt) * P2 + (1.0 - dt) * P1
996   Завершает вызов без значения
1001 Объявляет — TVector<double> a = P1, b = P2;
1002 Объявляет — double fa = ValP1, fb = ValP2;
1003 Если (ValP2 < ValP1)
1005   Записывает в a значение P2
1005   Записывает в b значение P1
1006   Записывает в fb значение ValP1
1006   Записывает в fa значение ValP2
1010 Если (RootMode == ERootfindingModes::Bisection)
1012   Цикл — for (int k = 0; k < RootModeSteps; ++k)
1014     Записывает в PIso.X значение (a.X + b.X) * 0.5
1014     Записывает в PIso.Y значение (a.Y + b.Y) * 0.5
1014     Записывает в PIso.Z значение (a.Z + b.Z) * 0.5
1015     Объявляет — double mid_f = Implicit(PIso);
1016     Если (mid_f < IsoValue)
1018       Записывает в a значение PIso
1018       Записывает в fa значение mid_f
1020     Иначе
1022       Записывает в b значение PIso
1022       Записывает в fb значение mid_f
1025   Записывает в PIso значение Lerp(a, b, 0.5)
1028 Иначе
1030   Объявляет — double mu = 0;
1031   Если (RootMode == ERootfindingModes::LerpSteps)
1033     Цикл — for (int k = 0; k < RootModeSteps; ++k)
1035       Записывает в mu значение FMathd::Clamp((IsoValue - fa) / (fb - fa), 0.0, 1.0)
1036       Записывает в PIso.X значение a.X + mu * (b.X - a.X)
1037       Записывает в PIso.Y значение a.Y + mu * (b.Y - a.Y)
1038       Записывает в PIso.Z значение a.Z + mu * (b.Z - a.Z)
1039       Объявляет — double mid_f = Implicit(PIso);
1040       Если (mid_f < IsoValue)
1042         Записывает в a значение PIso
1042         Записывает в fa значение mid_f
1044       Иначе
1046         Записывает в b значение PIso
1046         Записывает в fb значение mid_f
1052   Записывает в mu значение FMathd::Clamp((IsoValue - fa) / (fb - fa), 0.0, 1.0)
1053   Записывает в PIso.X значение a.X + mu * (b.X - a.X)
1054   Записывает в PIso.Y значение a.Y + mu * (b.Y - a.Y)
1055   Записывает в PIso.Z значение a.Z + mu * (b.Z - a.Z)
```

<a id="sym-1436021"></a>

## UE::Geometry::FMeshShapeGenerator::~FMeshShapeGenerator

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 48 · prototype

```
UE::Geometry::FMeshShapeGenerator::~FMeshShapeGenerator()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1436022"></a>

## UE::Geometry::FMeshShapeGenerator::Generate

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 54 · prototype

```
FMeshShapeGenerator & UE::Geometry::FMeshShapeGenerator::Generate()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1436023"></a>

## UE::Geometry::FMeshShapeGenerator::HasAttributes

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 56 · function

```
bool UE::Geometry::FMeshShapeGenerator::HasAttributes() const
```

AST · строки 56–59

```
58 Возвращает UVs.Num() > 0 || Normals.Num() > 0
```

<a id="sym-1436024"></a>

## UE::Geometry::FMeshShapeGenerator::ResetAttributes

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 63 · function

```
void UE::Geometry::FMeshShapeGenerator::ResetAttributes(bool bResetPolygonIDs=false)
```

AST · строки 63–75

```
65 Вызывает UVs.Reset()
66 Вызывает UVParentVertex.Reset()
67 Вызывает Normals.Reset()
68 Вызывает NormalParentVertex.Reset()
69 Вызывает TriangleUVs.Reset()
70 Вызывает TriangleNormals.Reset()
71 Если (bResetPolygonIDs)
73   Вызывает TrianglePolygonIDs.Reset()
```

<a id="sym-1436025"></a>

## UE::Geometry::FMeshShapeGenerator::Reset

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 78 · function

```
void UE::Geometry::FMeshShapeGenerator::Reset()
```

AST · строки 78–89

```
80 Вызывает Vertices.Reset()
81 Вызывает UVs.Reset()
82 Вызывает UVParentVertex.Reset()
83 Вызывает Normals.Reset()
84 Вызывает NormalParentVertex.Reset()
85 Вызывает Triangles.Reset()
86 Вызывает TriangleUVs.Reset()
87 Вызывает TriangleNormals.Reset()
88 Вызывает TrianglePolygonIDs.Reset()
```

<a id="sym-1436026"></a>

## UE::Geometry::FMeshShapeGenerator::SetBufferSizes

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 95 · function

```
void UE::Geometry::FMeshShapeGenerator::SetBufferSizes(int NumVertices,int NumTriangles,int NumUVs,int NumNormals)
```

AST · строки 95–118

```
97 Если (NumVertices > 0)
99   Вызывает Vertices.SetNum(NumVertices)
101 Если (NumTriangles > 0)
103   Вызывает Triangles.SetNum(NumTriangles)
104   Вызывает TriangleUVs.SetNum(NumTriangles)
105   Вызывает TriangleNormals.SetNum(NumTriangles)
106   Вызывает TrianglePolygonIDs.SetNum(NumTriangles)
108 Если (NumUVs > 0)
110   Вызывает UVs.SetNum(NumUVs)
111   Вызывает UVParentVertex.SetNum(NumUVs)
113 Если (NumNormals > 0)
115   Вызывает Normals.SetNum(NumNormals)
116   Вызывает NormalParentVertex.SetNum(NumNormals)
```

<a id="sym-1436027"></a>

## UE::Geometry::FMeshShapeGenerator::ExtendBufferSizes

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 122 · function

```
void UE::Geometry::FMeshShapeGenerator::ExtendBufferSizes(int AddVertices,int AddTriangles,int AddUVs,int AddNormals)
```

AST · строки 122–149

```
124 Если (AddVertices > 0)
126   Объявляет — int NumVertices = Vertices.Num() + AddVertices;
127   Вызывает Vertices.SetNum(NumVertices)
129 Если (AddTriangles > 0)
131   Объявляет — int NumTriangles = Triangles.Num() + AddTriangles;
132   Вызывает Triangles.SetNum(NumTriangles)
133   Вызывает TriangleUVs.SetNum(NumTriangles)
134   Вызывает TriangleNormals.SetNum(NumTriangles)
135   Вызывает TrianglePolygonIDs.SetNum(NumTriangles)
137 Если (AddUVs > 0)
139   Объявляет — int NumUVs = UVs.Num() + AddUVs;
140   Вызывает UVs.SetNum(NumUVs)
141   Вызывает UVParentVertex.SetNum(NumUVs)
143 Если (AddNormals > 0)
145   Объявляет — int NumNormals = Normals.Num() + AddNormals;
146   Вызывает Normals.SetNum(NumNormals)
147   Вызывает NormalParentVertex.SetNum(NumNormals)
```

<a id="sym-1436028"></a>

## UE::Geometry::FMeshShapeGenerator::SetVertex

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 153 · function

```
void UE::Geometry::FMeshShapeGenerator::SetVertex(int Index,const FVector3d & Position)
```

AST · строки 153–156

```
155 Записывает в Vertices[Index] значение Position
```

<a id="sym-1436029"></a>

## UE::Geometry::FMeshShapeGenerator::AppendVertex

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 158 · function

```
int UE::Geometry::FMeshShapeGenerator::AppendVertex(const FVector3d & Position)
```

AST · строки 158–162

```
160 Вызывает Vertices.Add(Position)
161 Возвращает Vertices.Num()-1
```

<a id="sym-1436030"></a>

## UE::Geometry::FMeshShapeGenerator::SetUV

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 165 · function

```
void UE::Geometry::FMeshShapeGenerator::SetUV(int Index,const FVector2f & UV,int ParentVertex)
```

AST · строки 165–169

```
167 Записывает в UVs[Index] значение UV
168 Записывает в UVParentVertex[Index] значение ParentVertex
```

<a id="sym-1436031"></a>

## UE::Geometry::FMeshShapeGenerator::AppendUV

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 170 · function

```
int UE::Geometry::FMeshShapeGenerator::AppendUV(const FVector2f & UV,int ParentVertex)
```

AST · строки 170–175

```
172 Вызывает UVs.Add(UV)
173 Вызывает UVParentVertex.Add(ParentVertex)
174 Возвращает UVs.Num() - 1
```

<a id="sym-1436032"></a>

## UE::Geometry::FMeshShapeGenerator::SetNormal

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 178 · function

```
void UE::Geometry::FMeshShapeGenerator::SetNormal(int Index,const FVector3f & Normal,int ParentVertex)
```

AST · строки 178–182

```
180 Записывает в Normals[Index] значение Normal
181 Записывает в NormalParentVertex[Index] значение ParentVertex
```

<a id="sym-1436033"></a>

## UE::Geometry::FMeshShapeGenerator::AppendNormal

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 183 · function

```
int UE::Geometry::FMeshShapeGenerator::AppendNormal(const FVector3f & Normal,int ParentVertex)
```

AST · строки 183–188

```
185 Вызывает Normals.Add(Normal)
186 Вызывает NormalParentVertex.Add(ParentVertex)
187 Возвращает Normals.Num() - 1
```

<a id="sym-1436034"></a>

## UE::Geometry::FMeshShapeGenerator::SetTriangle

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 191 · function

```
void UE::Geometry::FMeshShapeGenerator::SetTriangle(int Index,const FIndex3i & Tri)
```

AST · строки 191–194

```
193 Записывает в Triangles[Index] значение bReverseOrientation ? FIndex3i(Tri.C, Tri.B, Tri.A) : Tri
```

<a id="sym-1436035"></a>

## UE::Geometry::FMeshShapeGenerator::SetTriangle

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 195 · function

```
void UE::Geometry::FMeshShapeGenerator::SetTriangle(int Index,int A,int B,int C)
```

AST · строки 195–198

```
197 Записывает в Triangles[Index] значение bReverseOrientation ? FIndex3i(C, B, A) : FIndex3i(A, B, C)
```

<a id="sym-1436036"></a>

## UE::Geometry::FMeshShapeGenerator::SetTriangle

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 199 · function

```
void UE::Geometry::FMeshShapeGenerator::SetTriangle(int Index,int A,int B,int C,bool bClockwiseOverride)
```

AST · строки 199–202

```
201 Записывает в Triangles[Index] значение (bReverseOrientation != bClockwiseOverride) ? FIndex3i(C, B, A) : FIndex3i(A, B, C)
```

<a id="sym-1436037"></a>

## UE::Geometry::FMeshShapeGenerator::AppendTriangle

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 205 · function

```
int UE::Geometry::FMeshShapeGenerator::AppendTriangle(int A,int B,int C)
```

AST · строки 205–212

```
207 Вызывает Triangles.Add( bReverseOrientation ? FIndex3i(C, B, A) : FIndex3i(A, B, C) )
208 Вызывает TriangleUVs.SetNum(Triangles.Num())
209 Вызывает TriangleNormals.SetNum(Triangles.Num())
210 Вызывает TrianglePolygonIDs.SetNum(Triangles.Num())
211 Возвращает Triangles.Num() - 1
```

<a id="sym-1436038"></a>

## UE::Geometry::FMeshShapeGenerator::SetTriangleUVs

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 215 · function

```
void UE::Geometry::FMeshShapeGenerator::SetTriangleUVs(int Index,const FIndex3i & Tri)
```

AST · строки 215–218

```
217 Записывает в TriangleUVs[Index] значение bReverseOrientation ? FIndex3i(Tri.C, Tri.B, Tri.A) : Tri
```

<a id="sym-1436039"></a>

## UE::Geometry::FMeshShapeGenerator::SetTriangleUVs

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 219 · function

```
void UE::Geometry::FMeshShapeGenerator::SetTriangleUVs(int Index,int A,int B,int C)
```

AST · строки 219–222

```
221 Записывает в TriangleUVs[Index] значение bReverseOrientation ? FIndex3i(C, B, A) : FIndex3i(A, B, C)
```

<a id="sym-1436040"></a>

## UE::Geometry::FMeshShapeGenerator::SetTriangleUVs

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 223 · function

```
void UE::Geometry::FMeshShapeGenerator::SetTriangleUVs(int Index,int A,int B,int C,bool bClockwiseOverride)
```

AST · строки 223–226

```
225 Записывает в TriangleUVs[Index] значение (bReverseOrientation != bClockwiseOverride) ? FIndex3i(C, B, A) : FIndex3i(A, B, C)
```

<a id="sym-1436041"></a>

## UE::Geometry::FMeshShapeGenerator::SetTriangleNormals

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 229 · function

```
void UE::Geometry::FMeshShapeGenerator::SetTriangleNormals(int Index,const FIndex3i & Tri)
```

AST · строки 229–232

```
231 Записывает в TriangleNormals[Index] значение bReverseOrientation ? FIndex3i(Tri.C, Tri.B, Tri.A) : Tri
```

<a id="sym-1436042"></a>

## UE::Geometry::FMeshShapeGenerator::SetTriangleNormals

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 233 · function

```
void UE::Geometry::FMeshShapeGenerator::SetTriangleNormals(int Index,int A,int B,int C)
```

AST · строки 233–236

```
235 Записывает в TriangleNormals[Index] значение bReverseOrientation ? FIndex3i(C, B, A) : FIndex3i(A, B, C)
```

<a id="sym-1436043"></a>

## UE::Geometry::FMeshShapeGenerator::SetTriangleNormals

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 237 · function

```
void UE::Geometry::FMeshShapeGenerator::SetTriangleNormals(int Index,int A,int B,int C,bool bClockwiseOverride)
```

AST · строки 237–240

```
239 Записывает в TriangleNormals[Index] значение (bReverseOrientation != bClockwiseOverride) ? FIndex3i(C, B, A) : FIndex3i(A, B, C)
```

<a id="sym-1436044"></a>

## UE::Geometry::FMeshShapeGenerator::SetTrianglePolygon

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 242 · function

```
void UE::Geometry::FMeshShapeGenerator::SetTrianglePolygon(int Index,int PolygonID)
```

AST · строки 242–245

```
244 Записывает в TrianglePolygonIDs[Index] значение PolygonID
```

<a id="sym-1436045"></a>

## UE::Geometry::FMeshShapeGenerator::SetTriangleWithMatchedUVNormal

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 251 · function

```
void UE::Geometry::FMeshShapeGenerator::SetTriangleWithMatchedUVNormal(int Index,int A,int B,int C)
```

AST · строки 251–256

```
253 Вызывает SetTriangle(Index, A, B, C)
254 Вызывает SetTriangleNormals(Index, A, B, C)
255 Вызывает SetTriangleUVs(Index, A, B, C)
```

<a id="sym-1436046"></a>

## UE::Geometry::FMeshShapeGenerator::BilinearInterp

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 259 · function

```
FVector3d UE::Geometry::FMeshShapeGenerator::BilinearInterp(const FVector3d & v00,const FVector3d & v10,const FVector3d & v11,const FVector3d & v01,double tx,double ty)
```

AST · строки 259–264

```
261 Объявляет — FVector3d a = Lerp(v00, v01, ty);
262 Объявляет — FVector3d b = Lerp(v10, v11, ty);
263 Возвращает Lerp(a, b, tx)
```

<a id="sym-1436047"></a>

## UE::Geometry::FMeshShapeGenerator::BilinearInterp

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 266 · function

```
FVector2d UE::Geometry::FMeshShapeGenerator::BilinearInterp(const FVector2d & v00,const FVector2d & v10,const FVector2d & v11,const FVector2d & v01,double tx,double ty)
```

AST · строки 266–271

```
268 Объявляет — FVector2d a = Lerp(v00, v01, ty);
269 Объявляет — FVector2d b = Lerp(v10, v11, ty);
270 Возвращает Lerp(a, b, tx)
```

<a id="sym-1436048"></a>

## UE::Geometry::FMeshShapeGenerator::BilinearInterp

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 273 · function

```
FVector2f UE::Geometry::FMeshShapeGenerator::BilinearInterp(const FVector2f & v00,const FVector2f & v10,const FVector2f & v11,const FVector2f & v01,float tx,float ty)
```

AST · строки 273–278

```
275 Объявляет — FVector2f a = Lerp(v00, v01, ty);
276 Объявляет — FVector2f b = Lerp(v10, v11, ty);
277 Возвращает Lerp(a, b, tx)
```

<a id="sym-1436049"></a>

## UE::Geometry::FMeshShapeGenerator::LinearInterp

Source/Runtime/GeometryCore/Public/Generators/MeshShapeGenerator.h, строка 281 · function

```
FVector3i UE::Geometry::FMeshShapeGenerator::LinearInterp(const FVector3i & a,const FVector3i & b,double t)
```

AST · строки 281–285

```
283 Объявляет — FVector3d c = Lerp((FVector3d)a, (FVector3d)b, t);
284 Возвращает FVector3i((int)round(c.X), (int)round(c.Y), (int)round(c.Z))
```

<a id="sym-1436050"></a>

## UE::Geometry::FMinimalBoxMeshGenerator::Generate

Source/Runtime/GeometryCore/Public/Generators/MinimalBoxMeshGenerator.h, строка 29 · function

```
FMeshShapeGenerator & UE::Geometry::FMinimalBoxMeshGenerator::Generate()
```

Границы Ctags · строки 29–85

```
32 Вызывает SetBufferSizes(8, 12, 24, 24)
35 Цикл — for (int i = 0; i < 8; ++i)
37   Записывает в Vertices[i] значение Box.GetCorner(i)
40 Объявляет — double MaxDimension = MaxAbsElement(2.0*Box.Extents);
41 Объявляет — float UVScale = (bScaleUVByAspectRatio) ? (1.0f / (float)MaxDimension) : 1.0f;
43 Объявляет — int TriIndex = 0;
44 Объявляет — int AttribIndex = 0;
45 Цикл — for (int fi = 0; fi < 6; ++fi)
47   Объявляет — int NormalAxisIdx = IndexUtil::BoxFaceNormals[fi];
48   Объявляет — FVector3f FaceNormal = (FVector3f)((double)FMath::Sign(NormalAxisIdx) * Box.GetAxis(FMath::Abs(NormalAxisIdx) - 1));
50   Объявляет — double FaceWidth = Distance(Vertices[IndexUtil::BoxFaces[fi][0]], Vertices[IndexUtil::BoxFaces[fi][1]]);
51   Объявляет — double FaceHeight = Distance(Vertices[IndexUtil::BoxFaces[fi][1]], Vertices[IndexUtil::BoxFaces[fi][2]]);
52   Объявляет — double WidthUVScale = FaceWidth * UVScale;
53   Объявляет — double HeightUVScale = FaceHeight * UVScale;
55   Объявляет — int ElementIndices[4];
57   Цикл — for (int j = 0; j < 4; ++j)
59     Записывает в Normals[AttribIndex] значение FaceNormal
60     Объявляет — FVector2i CornerUV = IndexUtil::BoxFacesUV[j];
61     Записывает в UVs[AttribIndex] значение FVector2f(float(WidthUVScale*CornerUV.X), float(HeightUVScale*CornerUV.Y))
62     Записывает в ElementIndices[j] значение AttribIndex
63     Операция — AttribIndex++
67   Вызывает SetTriangle(TriIndex, IndexUtil::BoxFaces[fi][0], IndexUtil::BoxFaces[fi][1], IndexUtil::BoxFaces[fi][2])
69   Вызывает SetTrianglePolygon(TriIndex, fi)
70   Вызывает SetTriangleUVs(TriIndex, ElementIndices[0], ElementIndices[1], ElementIndices[2])
71   Вызывает SetTriangleNormals(TriIndex, ElementIndices[0], ElementIndices[1], ElementIndices[2])
72   Операция — TriIndex++
74   Вызывает SetTriangle(TriIndex, IndexUtil::BoxFaces[fi][0], IndexUtil::BoxFaces[fi][2], IndexUtil::BoxFaces[fi][3])
76   Вызывает SetTrianglePolygon(TriIndex, fi)
77   Вызывает SetTriangleUVs(TriIndex, ElementIndices[0], ElementIndices[2], ElementIndices[3])
78   Вызывает SetTriangleNormals(TriIndex, ElementIndices[0], ElementIndices[2], ElementIndices[3])
79   Операция — TriIndex++
84 Возвращает *this
```

<a id="sym-1436051"></a>

## UE::Geometry::FPlanarPolygonMeshGenerator::FPlanarPolygonMeshGenerator

Source/Runtime/GeometryCore/Public/Generators/PlanarPolygonMeshGenerator.h, строка 35 · prototype

```
UE::Geometry::FPlanarPolygonMeshGenerator::FPlanarPolygonMeshGenerator()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433504)

<a id="sym-1436052"></a>

## UE::Geometry::FPlanarPolygonMeshGenerator::~FPlanarPolygonMeshGenerator

Source/Runtime/GeometryCore/Public/Generators/PlanarPolygonMeshGenerator.h, строка 36 · prototype

```
UE::Geometry::FPlanarPolygonMeshGenerator::~FPlanarPolygonMeshGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1436053"></a>

## UE::Geometry::FPlanarPolygonMeshGenerator::SetPolygon

Source/Runtime/GeometryCore/Public/Generators/PlanarPolygonMeshGenerator.h, строка 39 · prototype

```
void UE::Geometry::FPlanarPolygonMeshGenerator::SetPolygon(const TArray<FVector2D> & PolygonVerts)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433506)

Комментарий исходника

```
Initialize the polygon from an array of 2D vertices
```

<a id="sym-1436054"></a>

## UE::Geometry::FPlanarPolygonMeshGenerator::Generate

Source/Runtime/GeometryCore/Public/Generators/PlanarPolygonMeshGenerator.h, строка 42 · prototype

```
FMeshShapeGenerator & UE::Geometry::FPlanarPolygonMeshGenerator::Generate()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433507)

Комментарий исходника

```
Generate the triangulation
```

<a id="sym-1436055"></a>

## UE::Geometry::FPlanarPolygonMeshGenerator::MakeVertex

Source/Runtime/GeometryCore/Public/Generators/PlanarPolygonMeshGenerator.h, строка 46 · function

```
FVector3d UE::Geometry::FPlanarPolygonMeshGenerator::MakeVertex(double x,double y)
```

AST · строки 46–52

```
48 Объявляет — FVector3d v(0, 0, 0);
49 Записывает в v[IndicesMap.A] значение x
50 Записывает в v[IndicesMap.B] значение y
51 Возвращает v
```

<a id="sym-1436056"></a>

## UE::Geometry::FPolygonEdgeMeshGenerator::FPolygonEdgeMeshGenerator

Source/Runtime/GeometryCore/Public/Generators/PolygonEdgeMeshGenerator.h, строка 60 · prototype

```
UE::Geometry::FPolygonEdgeMeshGenerator::FPolygonEdgeMeshGenerator(const TArray<FFrame3d> & InPolygon,bool bInClosed,const TArray<double> & InOffsetScaleFactors,double InWidth=1.0,FVector3d InNormal=FVector3d::UnitZ (),bool bInRoundedCorners=false,double InCornerRadius=0.0,bool bInLimitCornerRadius=false,int InNumArcVertices=3)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433517)

<a id="sym-1436057"></a>

## UE::Geometry::FPolygonEdgeMeshGenerator::~FPolygonEdgeMeshGenerator

Source/Runtime/GeometryCore/Public/Generators/PolygonEdgeMeshGenerator.h, строка 70 · prototype

```
UE::Geometry::FPolygonEdgeMeshGenerator::~FPolygonEdgeMeshGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1436058"></a>

## UE::Geometry::FPolygonEdgeMeshGenerator::Generate

Source/Runtime/GeometryCore/Public/Generators/PolygonEdgeMeshGenerator.h, строка 74 · prototype

```
FMeshShapeGenerator & UE::Geometry::FPolygonEdgeMeshGenerator::Generate()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433520)

Комментарий исходника

```
Generate triangulation
TODO: Enable more subdivisions along the width and length dimensions if requested
```

<a id="sym-1436059"></a>

## UE::Geometry::FPolygonEdgeMeshGenerator::CurvePath

Source/Runtime/GeometryCore/Public/Generators/PolygonEdgeMeshGenerator.h, строка 78 · prototype

```
void UE::Geometry::FPolygonEdgeMeshGenerator::CurvePath(const TArray<FVector3d> & InPath,const TArray<bool> & InteriorAngleFlag,const TArray<double> & MaxCornerRadii,const TArray<double> & OtherSideMaxCornerRadii,const FFrame3d & PolygonFrame,TArray<FVector3d> & OutPath) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433519)

<a id="sym-1436060"></a>

## UE::Geometry::FRectangleMeshGenerator::FRectangleMeshGenerator

Source/Runtime/GeometryCore/Public/Generators/RectangleMeshGenerator.h, строка 48 · prototype

```
UE::Geometry::FRectangleMeshGenerator::FRectangleMeshGenerator()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433521)

<a id="sym-1436061"></a>

## UE::Geometry::FRectangleMeshGenerator::Generate

Source/Runtime/GeometryCore/Public/Generators/RectangleMeshGenerator.h, строка 51 · prototype

```
FMeshShapeGenerator & UE::Geometry::FRectangleMeshGenerator::Generate()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433522)

Комментарий исходника

```
Generate the mesh
```

<a id="sym-1436062"></a>

## UE::Geometry::FRectangleMeshGenerator::MakeVertex

Source/Runtime/GeometryCore/Public/Generators/RectangleMeshGenerator.h, строка 54 · function

```
FVector3d UE::Geometry::FRectangleMeshGenerator::MakeVertex(int CornerIndex,double x,double y)
```

AST · строки 54–60

```
56 Объявляет — FVector3d v(0, 0, 0);
57 Записывает в v[IndicesMap.A] значение x
58 Записывает в v[IndicesMap.B] значение y
59 Возвращает Origin + v
```

<a id="sym-1436063"></a>

## UE::Geometry::ENUM_CLASS_FLAGS

Source/Runtime/GeometryCore/Public/Generators/RectangleMeshGenerator.h, строка 73 · prototype

```
UE::Geometry::ENUM_CLASS_FLAGS(ERoundedRectangleCorner)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1436064"></a>

## UE::Geometry::FRoundedRectangleMeshGenerator::SideInCorners

Source/Runtime/GeometryCore/Public/Generators/RectangleMeshGenerator.h, строка 90 · function

```
bool UE::Geometry::FRoundedRectangleMeshGenerator::SideInCorners(int SideX,int SideY,ERoundedRectangleCorner Corners)
```

AST · строки 90–94

```
92 Объявляет — int SideInCorners = int(Corners)&((SideY ? 4 : 1) * (SideX ? 2 : 1));
93 Возвращает SideInCorners != 0
```

<a id="sym-1436065"></a>

## UE::Geometry::FRoundedRectangleMeshGenerator::NumSharpCorners

Source/Runtime/GeometryCore/Public/Generators/RectangleMeshGenerator.h, строка 96 · function

```
int UE::Geometry::FRoundedRectangleMeshGenerator::NumSharpCorners(ERoundedRectangleCorner SharpFlags)
```

AST · строки 96–106

```
98 Объявляет — int NumSharp = 0;
99 Объявляет — int FlagsValue = (int)SharpFlags;
100 Цикл с условием — while (FlagsValue)
102   Обновляет FlagsValue операцией &= с (FlagsValue - 1)
103   Операция — NumSharp++
105 Возвращает NumSharp
```

<a id="sym-1436066"></a>

## UE::Geometry::FRoundedRectangleMeshGenerator::FRoundedRectangleMeshGenerator

Source/Runtime/GeometryCore/Public/Generators/RectangleMeshGenerator.h, строка 109 · prototype

```
UE::Geometry::FRoundedRectangleMeshGenerator::FRoundedRectangleMeshGenerator()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433523)

<a id="sym-1436067"></a>

## UE::Geometry::FRoundedRectangleMeshGenerator::Generate

Source/Runtime/GeometryCore/Public/Generators/RectangleMeshGenerator.h, строка 112 · prototype

```
FMeshShapeGenerator & UE::Geometry::FRoundedRectangleMeshGenerator::Generate()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433524)

Комментарий исходника

```
Generate the mesh
```

<a id="sym-1436068"></a>

## UE::Geometry::FRevolvePlanarPathGenerator::GenerateMesh

Source/Runtime/GeometryCore/Public/Generators/RevolveGenerator.h, строка 100 · prototype

```
FDynamicMesh3 UE::Geometry::FRevolvePlanarPathGenerator::GenerateMesh()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433528)

Комментарий исходника

```
Generate the mesh
```

<a id="sym-1436069"></a>

## UE::Geometry::FRevolvePlanarPolygonGenerator::GenerateMesh

Source/Runtime/GeometryCore/Public/Generators/RevolveGenerator.h, строка 118 · prototype

```
FDynamicMesh3 UE::Geometry::FRevolvePlanarPolygonGenerator::GenerateMesh()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433529)

Комментарий исходника

```
Generate the mesh
```

<a id="sym-1436070"></a>

## UE::Geometry::FSpiralRevolvePlanarPolygonGenerator::GenerateMesh

Source/Runtime/GeometryCore/Public/Generators/RevolveGenerator.h, строка 139 · prototype

```
FDynamicMesh3 UE::Geometry::FSpiralRevolvePlanarPolygonGenerator::GenerateMesh()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433530)

Комментарий исходника

```
Generate the mesh
```

<a id="sym-1436071"></a>

## UE::Geometry::FSphereGenerator::SphericalToCartesian

Source/Runtime/GeometryCore/Public/Generators/SphereGenerator.h, строка 30 · function

```
FVector3d UE::Geometry::FSphereGenerator::SphericalToCartesian(double r,double theta,double phi)
```

AST · строки 30–38

```
32 Объявляет — double Sphi = sin(phi);
33 Объявляет — double Cphi = cos(phi);
34 Объявляет — double Ctheta = cos(theta);
35 Объявляет — double Stheta = sin(theta);
37 Возвращает FVector3d(r * Ctheta * Sphi, r * Stheta * Sphi, r * Cphi)
```

<a id="sym-1436072"></a>

## UE::Geometry::FSphereGenerator::GenerateVertices

Source/Runtime/GeometryCore/Public/Generators/SphereGenerator.h, строка 40 · function

```
void UE::Geometry::FSphereGenerator::GenerateVertices()
```

AST · строки 40–71

```
42 Объявляет — auto SetVertex = [this](int32 VtxIdx, FVector3d Pos, FVector3f Normal ) { Vertices[VtxIdx] = Pos; Normals[VtxIdx] = Normal; NormalParentVertex[VtxIdx] = VtxIdx; };
50 Объявляет — const double Dphi = FMathd::Pi / double(NumPhi - 1);
51 Объявляет — const double Dtheta = FMathd::TwoPi / double(NumTheta);
53 Объявляет — int32 p,t;
54 Объявляет — double Phi, Theta;
55 Объявляет — int32 VtxIdx = 0;
58 Цикл — for (p = 1, Phi = Dphi; p < NumPhi - 1; ++p, Phi += Dphi) // NB: this skips the poles.
60   Цикл — for (t = 0, Theta = 0; t < NumTheta; ++t, ++VtxIdx, Theta += Dtheta)
62     Объявляет — FVector3d Normal = SphericalToCartesian(1., Theta, Phi);
63     Вызывает SetVertex(VtxIdx, Normal * Radius, FVector3f(Normal))
67 Вызывает SetVertex(VtxIdx++, FVector3d::UnitZ() * Radius, FVector3f::UnitZ())
69 Вызывает SetVertex(VtxIdx++, -FVector3d::UnitZ() * Radius, -FVector3f::UnitZ())
```

<a id="sym-1436073"></a>

## UE::Geometry::FSphereGenerator::GenerateVertices::__anon165285f70102

Source/Runtime/GeometryCore/Public/Generators/SphereGenerator.h, строка 44 · function

```
UE::Geometry::FSphereGenerator::GenerateVertices::__anon165285f70102(int32 VtxIdx, FVector3d Pos, FVector3f Normal )
```

Лямбда AST · строки 44–48

```
42 Захват лямбды — [this]
45 Записывает в Vertices[VtxIdx] значение Pos
46 Записывает в Normals[VtxIdx] значение Normal
47 Записывает в NormalParentVertex[VtxIdx] значение VtxIdx
```

<a id="sym-1436074"></a>

## UE::Geometry::FSphereGenerator::GenerateUVVertices

Source/Runtime/GeometryCore/Public/Generators/SphereGenerator.h, строка 73 · function

```
void UE::Geometry::FSphereGenerator::GenerateUVVertices()
```

AST · строки 73–105

```
76 Объявляет — const float DUVphi = 1.f / float(NumPhi - 1);
77 Объявляет — const float DUVtheta = -1.f / float(NumTheta);
79 Объявляет — int32 UVIdx = 0;
80 Объявляет — int32 p,t;
81 Объявляет — float UVPhi, UVTheta;
82 Цикл — for ( p = 1, UVPhi = DUVphi; p < NumPhi - 1; ++p, UVPhi += DUVphi)
84   Цикл — for (t = 0, UVTheta = 1; t < NumTheta; ++t, ++UVIdx, UVTheta += DUVtheta)
86     Записывает в UVs[UVIdx] значение FVector2f(UVTheta, UVPhi)
87     Записывает в UVParentVertex[UVIdx] значение (p - 1) * NumTheta + t
89   Записывает в UVs[UVIdx] значение FVector2f(UVTheta, UVPhi)
90   Записывает в UVParentVertex[UVIdx] значение (p - 1) * NumTheta
91   Операция — ++UVIdx
93 Объявляет — int32 NorthPoleVtxIdx = (NumPhi - 2) * NumTheta;
94 Цикл — for (t = 0, UVTheta = 1 + DUVtheta; t < NumTheta; ++t, ++UVIdx, UVTheta += DUVtheta)
96   Записывает в UVs[UVIdx] значение FVector2f(UVTheta, 0.0)
97   Записывает в UVParentVertex[UVIdx] значение NorthPoleVtxIdx
99 Объявляет — int32 SouthPoleVtxIdx = NorthPoleVtxIdx + 1;
100 Цикл — for (t = 0, UVTheta = 1 + DUVtheta; t < NumTheta; ++t, ++UVIdx, UVTheta += DUVtheta)
102   Записывает в UVs[UVIdx] значение FVector2f(UVTheta, 1.0)
103   Записывает в UVParentVertex[UVIdx] значение SouthPoleVtxIdx
```

<a id="sym-1436075"></a>

## UE::Geometry::FSphereGenerator::OutputTriangle

Source/Runtime/GeometryCore/Public/Generators/SphereGenerator.h, строка 108 · function

```
void UE::Geometry::FSphereGenerator::OutputTriangle(int TriIdx,int PolyIdx,CornerIndices Corners,CornerIndices UVCorners)
```

AST · строки 108–114

```
110 Вызывает SetTriangle(TriIdx, Corners.X, Corners.Y, Corners.Z)
111 Вызывает SetTrianglePolygon(TriIdx, PolyIdx)
112 Вызывает SetTriangleUVs(TriIdx, UVCorners.X, UVCorners.Y, UVCorners.Z)
113 Вызывает SetTriangleNormals(TriIdx, Corners.X, Corners.Y, Corners.Z)
```

<a id="sym-1436076"></a>

## UE::Geometry::FSphereGenerator::OutputEquatorialTriangles

Source/Runtime/GeometryCore/Public/Generators/SphereGenerator.h, строка 116 · function

```
void UE::Geometry::FSphereGenerator::OutputEquatorialTriangles()
```

AST · строки 116–154

```
118 Объявляет — int32 TriIdx = 0, PolyIdx = 0;
121 Объявляет — int32 Corners[4] = { 0, 1, NumTheta + 1, NumTheta};
122 Объявляет — int32 UVCorners[4] = { 0, 1, NumTheta + 2, NumTheta + 1};
123 Цикл — for (int32 p = 1; p < NumPhi - 2; ++p)
125   Цикл — for (int32 t = 0; t < NumTheta - 1; ++t)
128     Вызывает OutputTriangle(TriIdx++, PolyIdx, {Corners[0], Corners[1], Corners[2]}, {UVCorners[0], UVCorners[1], UVCorners[2]})
131     Вызывает OutputTriangle(TriIdx++, PolyIdx, {Corners[2], Corners[3], Corners[0]}, {UVCorners[2], UVCorners[3], UVCorners[0]})
134     Перебор — for (auto& i : Corners)
134       Операция — ++i
135     Перебор — for (auto& i : UVCorners)
135       Операция — ++i
136     Если (bPolygroupPerQuad)
138       Операция — PolyIdx++
141   Вызывает OutputTriangle(TriIdx++, PolyIdx, {Corners[0], Corners[1] - NumTheta, Corners[2] - NumTheta}, {UVCorners[0] , UVCorners[1], UVCorners[2] })
144   Вызывает OutputTriangle(TriIdx++, PolyIdx, {Corners[2] - NumTheta, Corners[3], Corners[0]}, {UVCorners[2], UVCorners[3], UVCorners[0]})
147   Перебор — for (auto& i : Corners)
147     Операция — ++i
148   Перебор — for (auto& i : UVCorners)
148     Обновляет i операцией += с 2
149   Если (bPolygroupPerQuad)
151     Операция — PolyIdx++
```

<a id="sym-1436077"></a>

## UE::Geometry::FSphereGenerator::OutputPolarTriangles

Source/Runtime/GeometryCore/Public/Generators/SphereGenerator.h, строка 156 · function

```
void UE::Geometry::FSphereGenerator::OutputPolarTriangles()
```

AST · строки 156–194

```
158 Объявляет — const int32 NumEquatorialVtx = (NumPhi - 2) * NumTheta;
159 Объявляет — const int32 NumEquatorialUVVtx = (NumPhi - 2) * (NumTheta + 1);
160 Объявляет — const int32 NorthPoleVtxIdx = NumEquatorialVtx;
161 Объявляет — const int32 SouthPoleVtxIdx = NumEquatorialVtx + 1;
162 Объявляет — int32 PolyIdx = NumTheta * (NumPhi - 3);
163 Объявляет — int32 TriIdx = PolyIdx * 2;
164 Если (bPolygroupPerQuad == false)
166   Записывает в PolyIdx значение 0
170 Цикл — for (int32 t = 0; t < NumTheta; ++t)
172   Вызывает OutputTriangle(TriIdx++, PolyIdx, {t, NorthPoleVtxIdx, (t + 1) % NumTheta}, {t, NumEquatorialUVVtx + t, t + 1})
175   Если (bPolygroupPerQuad)
177     Операция — PolyIdx++
182 Объявляет — const int32 Offset = NumEquatorialVtx - NumTheta;
183 Объявляет — const int32 OffsetUV = NumEquatorialUVVtx - (NumTheta + 1);
184 Цикл — for (int32 t = 0; t < NumTheta; ++t)
186   Вызывает OutputTriangle(TriIdx++, PolyIdx, {t + Offset, ((t + 1) % NumTheta) + Offset, SouthPoleVtxIdx}, {t + OffsetUV, t + 1 + OffsetUV , NumEquatorialUVVtx + NumTheta + t})
189   Если (bPolygroupPerQuad)
191     Операция — PolyIdx++
```

<a id="sym-1436078"></a>

## UE::Geometry::FSphereGenerator::Generate

Source/Runtime/GeometryCore/Public/Generators/SphereGenerator.h, строка 197 · function

```
FMeshShapeGenerator & UE::Geometry::FSphereGenerator::Generate()
```

Границы Ctags · строки 197–212

```
200 Записывает в NumPhi значение FMath::Max(NumPhi, 3)
201 Записывает в NumTheta значение FMath::Max(NumTheta, 3)
202 Объявляет — const int32 NumVertices = (NumPhi - 2) * NumTheta + 2;
203 Объявляет — const int32 NumUVs = (NumPhi - 2) * (NumTheta + 1) + (2 * NumTheta);
204 Объявляет — const int32 NumTris = (NumPhi - 2) * NumTheta * 2;
205 Вызывает SetBufferSizes(NumVertices, NumTris, NumUVs, NumVertices)
207 Вызывает GenerateVertices()
208 Вызывает GenerateUVVertices()
209 Вызывает OutputEquatorialTriangles()
210 Вызывает OutputPolarTriangles()
211 Возвращает *this
```

<a id="sym-1436079"></a>

## UE::Geometry::FStairGenerator::Generate

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 53 · prototype

```
FMeshShapeGenerator & UE::Geometry::FStairGenerator::Generate()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433532)

Комментарий исходника

```
Generate the mesh
```

<a id="sym-1436080"></a>

## UE::Geometry::FStairGenerator::GenerateSolidStairs

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 57 · prototype

```
FMeshShapeGenerator & UE::Geometry::FStairGenerator::GenerateSolidStairs()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433533)

Комментарий исходника

```
Generate solid style stairs
```

<a id="sym-1436081"></a>

## UE::Geometry::FStairGenerator::GenerateFloatingStairs

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 60 · prototype

```
FMeshShapeGenerator & UE::Geometry::FStairGenerator::GenerateFloatingStairs()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433535)

Комментарий исходника

```
Generate floating style stairs
```

<a id="sym-1436082"></a>

## UE::Geometry::FStairGenerator::FaceToSide

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 68 · prototype

```
ESide UE::Geometry::FStairGenerator::FaceToSide(int FaceId)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433537)

Комментарий исходника

```
Helper to identify the side based on the face index.

This method is only valid after the face description array has been
initialized.
```

<a id="sym-1436083"></a>

## UE::Geometry::FStairGenerator::ResetData

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 108 · prototype

```
void UE::Geometry::FStairGenerator::ResetData()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433538)

Комментарий исходника

```
Reset state data on the generator
```

<a id="sym-1436084"></a>

## UE::Geometry::FStairGenerator::GenerateVertex

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 128 · prototype

```
FVector3d UE::Geometry::FStairGenerator::GenerateVertex(ESide Side,int VertexColumn,int VertexRow)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1436085"></a>

## UE::Geometry::FStairGenerator::GenerateNormal

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 139 · prototype

```
FVector3f UE::Geometry::FStairGenerator::GenerateNormal(ESide Side,int VertexId)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1436086"></a>

## UE::Geometry::FStairGenerator::GenerateUV

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 156 · prototype

```
FVector2f UE::Geometry::FStairGenerator::GenerateUV(ESide Side,int Step,int VertexId,float UVScale)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1436087"></a>

## UE::Geometry::FStairGenerator::GetMaxDimension

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 162 · prototype

```
float UE::Geometry::FStairGenerator::GetMaxDimension()
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1436088"></a>

## UE::Geometry::FLinearStairGenerator::FLinearStairGenerator

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 175 · function

```
UE::Geometry::FLinearStairGenerator::FLinearStairGenerator()
```

Выполняет присваивание StairStyle из EStairStyle::Solid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–178

```
177 Записывает в StairStyle значение EStairStyle::Solid
```

<a id="sym-1436089"></a>

## UE::Geometry::FLinearStairGenerator::~FLinearStairGenerator

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 179 · prototype

```
UE::Geometry::FLinearStairGenerator::~FLinearStairGenerator()
```

Явное объявление · строки 179–179

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1436090"></a>

## UE::Geometry::FLinearStairGenerator::GenerateVertex

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 185 · prototype

```
FVector3d UE::Geometry::FLinearStairGenerator::GenerateVertex(ESide Side,int VertexColumn,int VertexRow)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433539)

<a id="sym-1436091"></a>

## UE::Geometry::FLinearStairGenerator::GenerateNormal

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 186 · prototype

```
FVector3f UE::Geometry::FLinearStairGenerator::GenerateNormal(ESide Side,int VertexId)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433540)

<a id="sym-1436092"></a>

## UE::Geometry::FLinearStairGenerator::GenerateUV

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 187 · prototype

```
FVector2f UE::Geometry::FLinearStairGenerator::GenerateUV(ESide Side,int Step,int VertexId,float UVScale)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433541)

<a id="sym-1436093"></a>

## UE::Geometry::FLinearStairGenerator::GetMaxDimension

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 188 · prototype

```
float UE::Geometry::FLinearStairGenerator::GetMaxDimension()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433542)

<a id="sym-1436094"></a>

## UE::Geometry::FFloatingStairGenerator::FFloatingStairGenerator

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 197 · function

```
UE::Geometry::FFloatingStairGenerator::FFloatingStairGenerator()
```

Выполняет присваивание StairStyle из EStairStyle::Floating. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 197–200

```
199 Записывает в StairStyle значение EStairStyle::Floating
```

<a id="sym-1436095"></a>

## UE::Geometry::FFloatingStairGenerator::~FFloatingStairGenerator

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 201 · prototype

```
UE::Geometry::FFloatingStairGenerator::~FFloatingStairGenerator()
```

Явное объявление · строки 201–201

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1436096"></a>

## UE::Geometry::FFloatingStairGenerator::GenerateVertex

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 207 · prototype

```
FVector3d UE::Geometry::FFloatingStairGenerator::GenerateVertex(ESide Side,int VertexColumn,int VertexRow)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433543)

<a id="sym-1436097"></a>

## UE::Geometry::FFloatingStairGenerator::GenerateUV

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 208 · prototype

```
FVector2f UE::Geometry::FFloatingStairGenerator::GenerateUV(ESide Side,int Step,int VertexId,float UVScale)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433544)

<a id="sym-1436098"></a>

## UE::Geometry::FCurvedStairGenerator::FCurvedStairGenerator

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 224 · function

```
UE::Geometry::FCurvedStairGenerator::FCurvedStairGenerator()
```

Выполняет присваивание StairStyle из EStairStyle::Solid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 224–227

```
226 Записывает в StairStyle значение EStairStyle::Solid
```

<a id="sym-1436099"></a>

## UE::Geometry::FCurvedStairGenerator::~FCurvedStairGenerator

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 228 · prototype

```
UE::Geometry::FCurvedStairGenerator::~FCurvedStairGenerator()
```

Явное объявление · строки 228–228

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1436100"></a>

## UE::Geometry::FCurvedStairGenerator::ResetData

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 242 · prototype

```
void UE::Geometry::FCurvedStairGenerator::ResetData()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433545)

<a id="sym-1436101"></a>

## UE::Geometry::FCurvedStairGenerator::GenerateVertex

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 243 · prototype

```
FVector3d UE::Geometry::FCurvedStairGenerator::GenerateVertex(ESide Side,int VertexColumn,int VertexRow)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433546)

<a id="sym-1436102"></a>

## UE::Geometry::FCurvedStairGenerator::GenerateNormal

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 244 · prototype

```
FVector3f UE::Geometry::FCurvedStairGenerator::GenerateNormal(ESide Side,int VertexId)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433547)

<a id="sym-1436103"></a>

## UE::Geometry::FCurvedStairGenerator::GenerateUV

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 245 · prototype

```
FVector2f UE::Geometry::FCurvedStairGenerator::GenerateUV(ESide Side,int Step,int VertexId,float UVScale)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433548)

<a id="sym-1436104"></a>

## UE::Geometry::FCurvedStairGenerator::GetMaxDimension

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 246 · prototype

```
float UE::Geometry::FCurvedStairGenerator::GetMaxDimension()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433549)

<a id="sym-1436105"></a>

## UE::Geometry::FSpiralStairGenerator::FSpiralStairGenerator

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 256 · function

```
UE::Geometry::FSpiralStairGenerator::FSpiralStairGenerator()
```

Выполняет присваивание StairStyle из EStairStyle::Floating. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 256–259

```
258 Записывает в StairStyle значение EStairStyle::Floating
```

<a id="sym-1436106"></a>

## UE::Geometry::FSpiralStairGenerator::~FSpiralStairGenerator

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 260 · prototype

```
UE::Geometry::FSpiralStairGenerator::~FSpiralStairGenerator()
```

Явное объявление · строки 260–260

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1436107"></a>

## UE::Geometry::FSpiralStairGenerator::GenerateVertex

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 266 · prototype

```
FVector3d UE::Geometry::FSpiralStairGenerator::GenerateVertex(ESide Side,int VertexColumn,int VertexRow)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433550)

<a id="sym-1436108"></a>

## UE::Geometry::FSpiralStairGenerator::GenerateUV

Source/Runtime/GeometryCore/Public/Generators/StairGenerator.h, строка 267 · prototype

```
FVector2f UE::Geometry::FSpiralStairGenerator::GenerateUV(ESide Side,int Step,int VertexId,float UVScale)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433551)

<a id="sym-1436109"></a>

## UE::Geometry::FSweepGeneratorBase::~FSweepGeneratorBase

Source/Runtime/GeometryCore/Public/Generators/SweepGenerator.h, строка 40 · prototype

```
UE::Geometry::FSweepGeneratorBase::~FSweepGeneratorBase()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1436110"></a>

## UE::Geometry::FSweepGeneratorBase::ConstructMeshTopology

Source/Runtime/GeometryCore/Public/Generators/SweepGenerator.h, строка 55 · prototype

```
void UE::Geometry::FSweepGeneratorBase::ConstructMeshTopology(const FPolygon2d & CrossSection,const TArrayView<const int32> & UVSections,const TArrayView<const int32> & NormalSections,const TArrayView<const int32> & SharpNormalsAlongLength,bool bEvenlySpaceUVs,const TArrayView<const FVector3d> & Path,int32 NumCrossSections,bool bLoop,const ECapType Caps[2],FVector2f SectionsUVScale,FVector2f CapUVScale,FVector2f CapUVOffset,const TArrayView<const float> & CustomCrossSectionTexCoord={},const TArrayView<const float> & CustomPathTexCoord={})
```

[Разбор связанной реализации](symbols-1434.md#sym-1433552)

Комментарий исходника

```
Shared logic for creating vertex buffers and triangulations across all sweep primitives
Note: Does not set vertex positions or normals; a separate call must do that.
```

<a id="sym-1436111"></a>

## UE::Geometry::FVerticalCylinderGeneratorBase::ComputeSegLengths

Source/Runtime/GeometryCore/Public/Generators/SweepGenerator.h, строка 82 · prototype

```
float UE::Geometry::FVerticalCylinderGeneratorBase::ComputeSegLengths(const TArrayView<float> & Radii,const TArrayView<float> & Heights,TArray<float> & AlongPercents)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433553)

<a id="sym-1436112"></a>

## UE::Geometry::FVerticalCylinderGeneratorBase::GenerateVerticalCircleSweep

Source/Runtime/GeometryCore/Public/Generators/SweepGenerator.h, строка 84 · prototype

```
bool UE::Geometry::FVerticalCylinderGeneratorBase::GenerateVerticalCircleSweep(const TArrayView<float> & Radii,const TArrayView<float> & Heights,const TArrayView<int> & SharpNormalsAlongLength)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433554)

<a id="sym-1436113"></a>

## UE::Geometry::FCylinderGenerator::Generate

Source/Runtime/GeometryCore/Public/Generators/SweepGenerator.h, строка 99 · prototype

```
FMeshShapeGenerator & UE::Geometry::FCylinderGenerator::Generate()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433555)

Комментарий исходника

```
Generate the mesh
```

<a id="sym-1436114"></a>

## UE::Geometry::FArrowGenerator::DistributeAdditionalLengthSamples

Source/Runtime/GeometryCore/Public/Generators/SweepGenerator.h, строка 116 · function

```
void UE::Geometry::FArrowGenerator::DistributeAdditionalLengthSamples(int TargetSamples)
```

AST · строки 116–126

```
118 Объявляет — TArray<float> AlongPercents;
119 Объявляет — TArray<float> Radii{ StickRadius, StickRadius, HeadBaseRadius, HeadTipRadius };
120 Объявляет — TArray<float> Heights{ 0, StickLength, StickLength, StickLength + HeadLength };
121 Объявляет — float LenAlong = ComputeSegLengths(Radii, Heights, AlongPercents);
122 Цикл — for (int Idx = 0; Idx < 3; Idx++)
124   Записывает в AdditionalLengthSamples[Idx] значение (int)(.5f+AlongPercents[Idx + 1] * float(TargetSamples))
```

<a id="sym-1436115"></a>

## UE::Geometry::FArrowGenerator::Generate

Source/Runtime/GeometryCore/Public/Generators/SweepGenerator.h, строка 130 · prototype

```
FMeshShapeGenerator & UE::Geometry::FArrowGenerator::Generate()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433556)

Комментарий исходника

```
Generate the mesh
```

<a id="sym-1436116"></a>

## UE::Geometry::FGeneralizedCylinderGenerator::EnableMitering

Source/Runtime/GeometryCore/Public/Generators/SweepGenerator.h, строка 170 · function

```
void UE::Geometry::FGeneralizedCylinderGenerator::EnableMitering(double InMiterLimit=10)
```

AST · строки 170–174

```
172 Записывает в MiterLimit значение InMiterLimit
173 Записывает в bAlignFramesToSampledTangents значение true
```

<a id="sym-1436117"></a>

## UE::Geometry::FGeneralizedCylinderGenerator::SetMiterLimitByAngle

Source/Runtime/GeometryCore/Public/Generators/SweepGenerator.h, строка 178 · function

```
void UE::Geometry::FGeneralizedCylinderGenerator::SetMiterLimitByAngle(double MiterAngleLimitInDeg)
```

AST · строки 178–182

```
180 Записывает в MiterAngleLimitInDeg значение FMath::Clamp(MiterAngleLimitInDeg, 0, 180 - FMathd::ZeroTolerance)
181 Записывает в MiterLimit значение 1.0/FMath::Sin(MiterAngleLimitInDeg * FMathd::DegToRad * .5)
```

<a id="sym-1436118"></a>

## UE::Geometry::FGeneralizedCylinderGenerator::Generate

Source/Runtime/GeometryCore/Public/Generators/SweepGenerator.h, строка 221 · prototype

```
FMeshShapeGenerator & UE::Geometry::FGeneralizedCylinderGenerator::Generate()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433558)

Комментарий исходника

```
Generate the mesh
```

<a id="sym-1436119"></a>

## UE::Geometry::FProfileSweepGenerator::Generate

Source/Runtime/GeometryCore/Public/Generators/SweepGenerator.h, строка 319 · prototype

```
FMeshShapeGenerator & UE::Geometry::FProfileSweepGenerator::Generate()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433565)

Комментарий исходника

```
Generate the mesh
```

<a id="sym-1436120"></a>

## UE::Geometry::FProfileSweepGenerator::InitializeUvBuffer

Source/Runtime/GeometryCore/Public/Generators/SweepGenerator.h, строка 333 · prototype

```
void UE::Geometry::FProfileSweepGenerator::InitializeUvBuffer(const TArray<int32> & VertPositionOffsets,int32 & NumUvRowsOut,int32 & NumUvColumnsOut)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433569)

<a id="sym-1436121"></a>

## UE::Geometry::FProfileSweepGenerator::AdjustNormalsForTriangle

Source/Runtime/GeometryCore/Public/Generators/SweepGenerator.h, строка 335 · prototype

```
void UE::Geometry::FProfileSweepGenerator::AdjustNormalsForTriangle(int32 TriIndex,int32 FirstIndex,int32 SecondIndex,int32 ThirdIndex,TArray<FVector3d> & WeightedNormals)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433563)

<a id="sym-1436122"></a>

## UE::Geometry::FProfileSweepGenerator::AdjustNormalsForTriangle

Source/Runtime/GeometryCore/Public/Generators/SweepGenerator.h, строка 337 · prototype

```
void UE::Geometry::FProfileSweepGenerator::AdjustNormalsForTriangle(int32 TriIndex,int32 FirstIndex,int32 SecondIndex,int32 ThirdIndex,TArray<FVector3d> & WeightedNormals,const FVector3d & AbNormalized)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433564)

<a id="sym-1436123"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/GeometryCore/Public/GeometryBase.h, строка 36 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGeometry,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1436124"></a>

## FGeometryCoreModule::StartupModule

Source/Runtime/GeometryCore/Public/GeometryCoreModule.h, строка 14 · prototype

```
void FGeometryCoreModule::StartupModule()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433573)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-1436125"></a>

## FGeometryCoreModule::ShutdownModule

Source/Runtime/GeometryCore/Public/GeometryCoreModule.h, строка 15 · prototype

```
void FGeometryCoreModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433574)

<a id="sym-1436126"></a>

## FGeometryCoreModule::RegisterSplineTypes

Source/Runtime/GeometryCore/Public/GeometryCoreModule.h, строка 19 · prototype

```
void FGeometryCoreModule::RegisterSplineTypes() const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433575)

<a id="sym-1436127"></a>

## UE::Geometry::TIndexMap::TIndexMap

Source/Runtime/GeometryCore/Public/GeometryTypes.h, строка 105 · function

```
UE::Geometry::TIndexMap::TIndexMap()
```

AST · строки 105–108

```
107 Записывает в bWantForward значение bWantReverse = true
```

<a id="sym-1436128"></a>

## UE::Geometry::TIndexMap::Reset

Source/Runtime/GeometryCore/Public/GeometryTypes.h, строка 110 · function

```
void UE::Geometry::TIndexMap::Reset()
```

AST · строки 110–114

```
112 Вызывает ForwardMap.Reset()
113 Вызывает ReverseMap.Reset()
```

<a id="sym-1436129"></a>

## UE::Geometry::TIndexMap::UnmappedID

Source/Runtime/GeometryCore/Public/GeometryTypes.h, строка 117 · function

```
IntType UE::Geometry::TIndexMap::UnmappedID() const
```

AST · строки 117–117

```
117 Возвращает (IntType)-1
```

<a id="sym-1436130"></a>

## UE::Geometry::TIndexMap::GetForwardMap

Source/Runtime/GeometryCore/Public/GeometryTypes.h, строка 119 · function

```
TMap<IntType,IntType> & UE::Geometry::TIndexMap::GetForwardMap()
```

Границы Ctags · строки 119–119

```
119 Возвращает ForwardMap
```

<a id="sym-1436131"></a>

## UE::Geometry::TIndexMap::GetForwardMap

Source/Runtime/GeometryCore/Public/GeometryTypes.h, строка 120 · function

```
const TMap<IntType,IntType> & UE::Geometry::TIndexMap::GetForwardMap() const
```

Границы Ctags · строки 120–120

```
120 Возвращает ForwardMap
```

<a id="sym-1436132"></a>

## UE::Geometry::TIndexMap::GetReverseMap

Source/Runtime/GeometryCore/Public/GeometryTypes.h, строка 122 · function

```
TMap<IntType,IntType> & UE::Geometry::TIndexMap::GetReverseMap()
```

Границы Ctags · строки 122–122

```
122 Возвращает ReverseMap
```

<a id="sym-1436133"></a>

## UE::Geometry::TIndexMap::GetReverseMap

Source/Runtime/GeometryCore/Public/GeometryTypes.h, строка 123 · function

```
const TMap<IntType,IntType> & UE::Geometry::TIndexMap::GetReverseMap() const
```

Границы Ctags · строки 123–123

```
123 Возвращает ReverseMap
```

<a id="sym-1436134"></a>

## UE::Geometry::TIndexMap::Add

Source/Runtime/GeometryCore/Public/GeometryTypes.h, строка 126 · function

```
void UE::Geometry::TIndexMap::Add(IntType FromID,IntType ToID)
```

AST · строки 126–131

```
128 Вызывает checkSlow(FromID >= 0 && ToID >= 0)
129 Вызывает ForwardMap.Add(FromID, ToID)
130 Вызывает ReverseMap.Add(ToID, FromID)
```

<a id="sym-1436135"></a>

## UE::Geometry::TIndexMap::ContainsFrom

Source/Runtime/GeometryCore/Public/GeometryTypes.h, строка 134 · function

```
bool UE::Geometry::TIndexMap::ContainsFrom(IntType FromID) const
```

AST · строки 134–139

```
136 Вызывает checkSlow(FromID >= 0)
137 Вызывает check(bWantForward)
138 Возвращает ForwardMap.Contains(FromID)
```

<a id="sym-1436136"></a>

## UE::Geometry::TIndexMap::ContainsTo

Source/Runtime/GeometryCore/Public/GeometryTypes.h, строка 142 · function

```
bool UE::Geometry::TIndexMap::ContainsTo(IntType ToID) const
```

AST · строки 142–147

```
144 Вызывает checkSlow(ToID >= 0)
145 Вызывает check(bWantReverse)
146 Возвращает ReverseMap.Contains(ToID)
```

<a id="sym-1436137"></a>

## UE::Geometry::TIndexMap::GetTo

Source/Runtime/GeometryCore/Public/GeometryTypes.h, строка 151 · function

```
IntType UE::Geometry::TIndexMap::GetTo(IntType FromID) const
```

AST · строки 151–157

```
153 Вызывает checkSlow(FromID >= 0)
154 Вызывает check(bWantForward)
155 Объявляет — const IntType* FoundVal = ForwardMap.Find(FromID);
156 Возвращает (FoundVal == nullptr) ? UnmappedID() : *FoundVal
```

<a id="sym-1436138"></a>

## UE::Geometry::TIndexMap::GetFrom

Source/Runtime/GeometryCore/Public/GeometryTypes.h, строка 160 · function

```
IntType UE::Geometry::TIndexMap::GetFrom(IntType ToID) const
```

AST · строки 160–166

```
162 Вызывает checkSlow(ToID >= 0)
163 Вызывает check(bWantReverse)
164 Объявляет — const IntType* FoundVal = ReverseMap.Find(ToID);
165 Возвращает (FoundVal == nullptr) ? UnmappedID() : *FoundVal
```

<a id="sym-1436139"></a>

## UE::Geometry::TIndexMap::FindTo

Source/Runtime/GeometryCore/Public/GeometryTypes.h, строка 169 · function

```
const IntType * UE::Geometry::TIndexMap::FindTo(IntType FromID) const
```

AST · строки 169–174

```
171 Вызывает checkSlow(FromID >= 0)
172 Вызывает check(bWantForward)
173 Возвращает ForwardMap.Find(FromID)
```

<a id="sym-1436140"></a>

## UE::Geometry::TIndexMap::FindFrom

Source/Runtime/GeometryCore/Public/GeometryTypes.h, строка 177 · function

```
const IntType * UE::Geometry::TIndexMap::FindFrom(IntType ToID) const
```

AST · строки 177–182

```
179 Вызывает checkSlow(ToID >= 0)
180 Вызывает check(bWantReverse)
181 Возвращает ReverseMap.Find(ToID)
```

<a id="sym-1436141"></a>

## UE::Geometry::TIndexMap::Reserve

Source/Runtime/GeometryCore/Public/GeometryTypes.h, строка 185 · function

```
void UE::Geometry::TIndexMap::Reserve(int NumElements)
```

AST · строки 185–196

```
187 Вызывает checkSlow(NumElements >= 0)
188 Если (bWantForward)
190   Вызывает ForwardMap.Reserve(NumElements)
192 Если (bWantReverse)
194   Вызывает ReverseMap.Reserve(NumElements)
```

<a id="sym-1436142"></a>

## UE::Geometry::TIndexMap::GetAllocatedSize

Source/Runtime/GeometryCore/Public/GeometryTypes.h, строка 198 · function

```
SIZE_T UE::Geometry::TIndexMap::GetAllocatedSize() const
```

AST · строки 198–201

```
200 Возвращает ForwardMap.GetAllocatedSize() + ReverseMap.GetAllocatedSize()
```

<a id="sym-1436143"></a>

## UE::Geometry::THalfspace3::THalfspace3

Source/Runtime/GeometryCore/Public/HalfspaceTypes.h, строка 29 · prototype

```
UE::Geometry::THalfspace3::THalfspace3()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1436144"></a>

## UE::Geometry::THalfspace3::THalfspace3

Source/Runtime/GeometryCore/Public/HalfspaceTypes.h, строка 31 · function

```
UE::Geometry::THalfspace3::THalfspace3(const TVector<T> & PlaneNormalIn,T ConstantIn)
```

AST · строки 31–32

```
32 Инициализирует — : Normal(PlaneNormalIn), Constant(ConstantIn)
32 Пустое тело функции.
```

<a id="sym-1436145"></a>

## UE::Geometry::THalfspace3::THalfspace3

Source/Runtime/GeometryCore/Public/HalfspaceTypes.h, строка 34 · function

```
UE::Geometry::THalfspace3::THalfspace3(T NormalX,T NormalY,T NormalZ,T ConstantIn)
```

AST · строки 34–35

```
35 Инициализирует — : Normal(NormalX,NormalY,NormalZ), Constant(ConstantIn)
35 Пустое тело функции.
```

<a id="sym-1436146"></a>

## UE::Geometry::THalfspace3::THalfspace3

Source/Runtime/GeometryCore/Public/HalfspaceTypes.h, строка 39 · function

```
UE::Geometry::THalfspace3::THalfspace3(const TVector<T> & PlaneNormalIn,const TVector<T> & PlanePoint)
```

AST · строки 39–40

```
40 Инициализирует — : Normal(PlaneNormalIn), Constant(Normal.Dot(PlanePoint))
40 Пустое тело функции.
```

<a id="sym-1436147"></a>

## UE::Geometry::THalfspace3::THalfspace3

Source/Runtime/GeometryCore/Public/HalfspaceTypes.h, строка 43 · function

```
UE::Geometry::THalfspace3::THalfspace3(const TVector<T> & P0,const TVector<T> & P1,const TVector<T> & P2)
```

AST · строки 43–47

```
45 Записывает в Normal значение VectorUtil::Normal(P0, P1, P2)
46 Записывает в Constant значение Normal.Dot(P0)
```

<a id="sym-1436148"></a>

## UE::Geometry::THalfspace3::Contains

Source/Runtime/GeometryCore/Public/HalfspaceTypes.h, строка 51 · function

```
bool UE::Geometry::THalfspace3::Contains(const TVector<T> & Point) const
```

AST · строки 51–54

```
53 Возвращает (Normal.Dot(Point) - Constant) >= 0
```

<a id="sym-1436149"></a>

## UE::Geometry::FBCSplineFilter::FBCSplineFilter

Source/Runtime/GeometryCore/Public/Image/BCSplineFilter.h, строка 39 · prototype

```
UE::Geometry::FBCSplineFilter::FBCSplineFilter(const float RadiusIn)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436152)

<a id="sym-1436150"></a>

## UE::Geometry::FBCSplineFilter::GetWeight

Source/Runtime/GeometryCore/Public/Image/BCSplineFilter.h, строка 44 · prototype

```
float UE::Geometry::FBCSplineFilter::GetWeight(const FVector2d & Dist) const
```

[Разбор связанной реализации](symbols-1437.md#sym-1436154)

Комментарий исходника

```
@return The filter weight given a 2D distance vector
 @note   Works on general 2D point sets i.e., does not assume Cartesian/pixel grids
```

<a id="sym-1436151"></a>

## UE::Geometry::FBCSplineFilter::IsInFilterRegion

Source/Runtime/GeometryCore/Public/Image/BCSplineFilter.h, строка 47 · prototype

```
bool UE::Geometry::FBCSplineFilter::IsInFilterRegion(const FVector2d & Dist) const
```

[Разбор связанной реализации](symbols-1437.md#sym-1436156)

Комментарий исходника

```
@return true if the given 2D distance vector is in the region where the filter is defined and false otherwise
```

<a id="sym-1436152"></a>

## UE::Geometry::FBCSplineFilter::FBCSplineFilter

Source/Runtime/GeometryCore/Public/Image/BCSplineFilter.h, строка 51 · function

```
UE::Geometry::FBCSplineFilter::FBCSplineFilter(const float RadiusIn)
```

AST · строки 51–86

```
52 Инициализирует — : InvRadius(1.f/RadiusIn)
54 Объявляет — auto ComputeCoeffs = [this](const float& B, const float& C) { // x < 1: 1/6 * ((12 - 9B - 6C)x^3 + (-18 + 12B + 6C)x^2 + (6 - 2B)) Coeff1[0] = (12.0f - 9.0f * B - 6.0f * C) / 6.0f; Coeff1[1] = (-18.0f + 12.0f * B + 6.0f * C) / 6.0f; Coeff1[2] = (6.0f - 2.0f * B) / 6.0f; // 1 <= x < 2: 1/6 * ((-B - 6C)x^3 + (6B + 30C)x^2 + (-12B - 48C)x + (8B + 24C)) Coeff2[0] = (-B - 6.0f * C) / 6.0f; Coeff2[1] = (6.0f * B + 30.0f * C) / 6.0f; Coeff2[2] = (-12.0f * B - 48.0f * C) / 6.0f; Coeff2[3] = (8.0f * B + 24.0f * C) / 6.0f; };
68 Если (SplineType == EBCSplineType::BSpline)
70   Объявляет — const float B = 1.0f;
71   Объявляет — const float C = 0.0f;
72   Вызывает ComputeCoeffs(B, C)
74 Иначе
74   Если (SplineType == EBCSplineType::CatmullRom)
76     Объявляет — const float B = 0.0f;
77     Объявляет — const float C = 0.5f;
78     Вызывает ComputeCoeffs(B, C)
80   Иначе
80     Если (SplineType == EBCSplineType::MitchellNetravali)
82       Объявляет — const float B = 1.0f / 3.0f;
83       Объявляет — const float C = B;
84       Вызывает ComputeCoeffs(B, C)
```

<a id="sym-1436153"></a>

## UE::Geometry::FBCSplineFilter::FBCSplineFilter::__anon2fd203280102

Source/Runtime/GeometryCore/Public/Image/BCSplineFilter.h, строка 55 · function

```
UE::Geometry::FBCSplineFilter::FBCSplineFilter::__anon2fd203280102(const float& B, const float& C)
```

Лямбда AST · строки 55–66

```
54 Захват лямбды — [this]
57 Записывает в Coeff1[0] значение (12.0f - 9.0f * B - 6.0f * C) / 6.0f
58 Записывает в Coeff1[1] значение (-18.0f + 12.0f * B + 6.0f * C) / 6.0f
59 Записывает в Coeff1[2] значение (6.0f - 2.0f * B) / 6.0f
62 Записывает в Coeff2[0] значение (-B - 6.0f * C) / 6.0f
63 Записывает в Coeff2[1] значение (6.0f * B + 30.0f * C) / 6.0f
64 Записывает в Coeff2[2] значение (-12.0f * B - 48.0f * C) / 6.0f
65 Записывает в Coeff2[3] значение (8.0f * B + 24.0f * C) / 6.0f
```

<a id="sym-1436154"></a>

## UE::Geometry::FBCSplineFilter::GetWeight

Source/Runtime/GeometryCore/Public/Image/BCSplineFilter.h, строка 89 · function

```
float UE::Geometry::FBCSplineFilter::GetWeight(const FVector2d & Dist) const
```

AST · строки 89–120

```
91 Объявляет — auto ComputeWeight = [this](float X) -> float { // Scale the filter kernel f(X) in the X-direction by making the substitution f(X/Radius) const float AbsX = FMathf::Abs(X * InvRadius); const float AbsX2 = AbsX * AbsX; const float AbsX3 = AbsX * AbsX2; float Weight = 0.0f; if(AbsX < 1.0f) { Weight = Coeff1[0] * AbsX3 + Coeff1[1] * AbsX2 + Coeff1[2]; } else if(AbsX < 2.0f) { Weight = Coeff2[0] * AbsX3 + Coeff2[1] * AbsX2 + Coeff2[2] * AbsX + Coeff2[3]; } return Weight; };
110 Если (bIsRadial)
112   Возвращает ComputeWeight((float)Dist.Length())
114 Иначе
116   Объявляет — const float WeightX = ComputeWeight((float)Dist.X);
117   Объявляет — const float WeightY = ComputeWeight((float)Dist.Y);
118   Возвращает WeightX * WeightY
```

<a id="sym-1436155"></a>

## UE::Geometry::FBCSplineFilter::GetWeight::__anon2fd203280202

Source/Runtime/GeometryCore/Public/Image/BCSplineFilter.h, строка 92 · function

```
float UE::Geometry::FBCSplineFilter::GetWeight::__anon2fd203280202(float X)
```

Лямбда AST · строки 92–108

```
91 Захват лямбды — [this]
94 Объявляет — const float AbsX = FMathf::Abs(X * InvRadius);
95 Объявляет — const float AbsX2 = AbsX * AbsX;
96 Объявляет — const float AbsX3 = AbsX * AbsX2;
98 Объявляет — float Weight = 0.0f;
99 Если (AbsX < 1.0f)
101   Записывает в Weight значение Coeff1[0] * AbsX3 + Coeff1[1] * AbsX2 + Coeff1[2]
103 Иначе
103   Если (AbsX < 2.0f)
105     Записывает в Weight значение Coeff2[0] * AbsX3 + Coeff2[1] * AbsX2 + Coeff2[2] * AbsX + Coeff2[3]
107 Возвращает Weight
```

<a id="sym-1436156"></a>

## UE::Geometry::FBCSplineFilter::IsInFilterRegion

Source/Runtime/GeometryCore/Public/Image/BCSplineFilter.h, строка 123 · function

```
bool UE::Geometry::FBCSplineFilter::IsInFilterRegion(const FVector2d & Dist) const
```

AST · строки 123–130

```
125 Если (bIsRadial)
127   Возвращает (FMathf::Abs((float)Dist.Length() * InvRadius) < 2.0f)
129 Возвращает (FMathf::Abs((float)Dist.X * InvRadius) < 2.0f) && (FMathf::Abs((float)Dist.Y * InvRadius) < 2.0f)
```

<a id="sym-1436157"></a>

## UE::Geometry::FBoxFilter::FBoxFilter

Source/Runtime/GeometryCore/Public/Image/BoxFilter.h, строка 19 · function

```
UE::Geometry::FBoxFilter::FBoxFilter(const float RadiusIn)
```

AST · строки 19–22

```
20 Инициализирует — : Radius(RadiusIn)
21 Пустое тело функции.
```

<a id="sym-1436158"></a>

## UE::Geometry::FBoxFilter::GetWeight

Source/Runtime/GeometryCore/Public/Image/BoxFilter.h, строка 27 · function

```
float UE::Geometry::FBoxFilter::GetWeight(const FVector2d & Dist) const
```

AST · строки 27–31

```
30 Возвращает -Radius <= Dist.X && Dist.X < Radius && -Radius <= Dist.Y && Dist.Y < Radius
```

<a id="sym-1436159"></a>

## UE::Geometry::FBoxFilter::IsInFilterRegion

Source/Runtime/GeometryCore/Public/Image/BoxFilter.h, строка 34 · function

```
bool UE::Geometry::FBoxFilter::IsInFilterRegion(const FVector2d & Dist) const
```

AST · строки 34–37

```
36 Возвращает -Radius <= Dist.X && Dist.X < Radius && -Radius <= Dist.Y && Dist.Y < Radius
```

<a id="sym-1436160"></a>

## UE::Geometry::FDisplacementMap::~FDisplacementMap

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 30 · prototype

```
UE::Geometry::FDisplacementMap::~FDisplacementMap()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1436161"></a>

## UE::Geometry::FDisplacementMap::FDisplacementMap

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 32 · prototype

```
UE::Geometry::FDisplacementMap::FDisplacementMap()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433577)

<a id="sym-1436162"></a>

## UE::Geometry::FDisplacementMap::FDisplacementMap

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 34 · prototype

```
UE::Geometry::FDisplacementMap::FDisplacementMap(const FDisplacementMap &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1436163"></a>

## UE::Geometry::FDisplacementMap::FDisplacementMap

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 35 · prototype

```
UE::Geometry::FDisplacementMap::FDisplacementMap(FDisplacementMap &&)
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1436164"></a>

## UE::Geometry::FDisplacementMap::operator =

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 37 · prototype

```
FDisplacementMap & UE::Geometry::FDisplacementMap::operator =(const FDisplacementMap &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1436165"></a>

## UE::Geometry::FDisplacementMap::operator =

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 38 · prototype

```
FDisplacementMap & UE::Geometry::FDisplacementMap::operator =(FDisplacementMap &&)
```

Явное объявление · строки 38–38

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1436166"></a>

## UE::Geometry::FDisplacementMap::FDisplacementMap

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 47 · prototype

```
UE::Geometry::FDisplacementMap::FDisplacementMap(TArray64<uint8> && InSourceData,ETextureSourceFormat InSourceFormat,const int32 InSizeX,const int32 InSizeY,float InMagnitude,float InCenter,TextureAddress InAddressX,TextureAddress InAddressY)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433578)

Комментарий исходника

```
Claims ownership of raw input source-data. 

The size of this data must match SizeX * SizeY * GetBytesPerPixel(Format)
SizeX and SizeY must be <= GetMaxResolution()
```

<a id="sym-1436167"></a>

## UE::Geometry::FDisplacementMap::FDisplacementMap

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 64 · prototype

```
UE::Geometry::FDisplacementMap::FDisplacementMap(TArrayView64<const uint8> InSourceDataView,ETextureSourceFormat InSourceFormat,const int32 InSizeX,const int32 InSizeY,float InMagnitude,float InCenter,TextureAddress InAddressX,TextureAddress InAddressY)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433579)

Комментарий исходника

```
Reference input data through view. 

The size of view data must match SizeX * SizeY * GetBytesPerPixel(Format)
SizeX and SizeY must be <= GetMaxResolution()
```

<a id="sym-1436168"></a>

## UE::Geometry::FDisplacementMap::Sample

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 75 · prototype

```
float UE::Geometry::FDisplacementMap::Sample(FVector2f UV) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433583)

Комментарий исходника

```
Bilinear filtered
```

<a id="sym-1436169"></a>

## UE::Geometry::FDisplacementMap::Sample

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 78 · prototype

```
FVector2f UE::Geometry::FDisplacementMap::Sample(FVector2f MinUV,FVector2f MaxUV) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433584)

Комментарий исходника

```
Bounds over UV-rectangle (approximate, but conservative)
```

<a id="sym-1436170"></a>

## UE::Geometry::FDisplacementMap::SampleHierarchical

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 82 · prototype

```
FVector2f UE::Geometry::FDisplacementMap::SampleHierarchical(FVector2f MinUV,FVector2f MaxUV,uint32 MaxRefinements) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433585)

Комментарий исходника

```
Bounds over UV-rectangle (hierarchical traversal, increased refinements lead to tighter bounds,
but significantly more expensive for large numbers of refinements)
```

<a id="sym-1436171"></a>

## UE::Geometry::FDisplacementMap::WarpSample

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 86 · prototype

```
FVector2f UE::Geometry::FDisplacementMap::WarpSample(const FVector2f & UV) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433590)

Комментарий исходника

```
hierarchical sample warping for perfect importance sampling according to probability density represented by image (not required to be normalized).
[ Clarberg, et al., "Wavelet importance sampling: efficiently evaluating products of complex functions" ]
```

<a id="sym-1436172"></a>

## UE::Geometry::FDisplacementMap::SampleEWA

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 94 · prototype

```
float UE::Geometry::FDisplacementMap::SampleEWA(FVector2f UV,FVector2f Axis0,FVector2f Axis1) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433586)

Комментарий исходника

```
Filtered with elliptic weighted averaging

\param Axis0 major axis
\param Axis1 minor axis
```

<a id="sym-1436173"></a>

## UE::Geometry::FDisplacementMap::Sample

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 96 · prototype

```
float UE::Geometry::FDisplacementMap::Sample(int32 x,int32 y) const
```

[Разбор связанной реализации](symbols-1437.md#sym-1436187)

<a id="sym-1436174"></a>

## UE::Geometry::FDisplacementMap::Sample

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 97 · prototype

```
FVector2f UE::Geometry::FDisplacementMap::Sample(int32 x,int32 y,uint32 Level) const
```

[Разбор связанной реализации](symbols-1437.md#sym-1436188)

<a id="sym-1436175"></a>

## UE::Geometry::FDisplacementMap::Load

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 99 · prototype

```
float UE::Geometry::FDisplacementMap::Load(int32 x,int32 y) const
```

[Разбор связанной реализации](symbols-1437.md#sym-1436189)

<a id="sym-1436176"></a>

## UE::Geometry::FDisplacementMap::Load

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 101 · prototype

```
FVector2f UE::Geometry::FDisplacementMap::Load(int32 x,int32 y,uint32 Level) const
```

[Разбор связанной реализации](symbols-1437.md#sym-1436190)

<a id="sym-1436177"></a>

## UE::Geometry::FDisplacementMap::LoadFiltered

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 103 · prototype

```
float UE::Geometry::FDisplacementMap::LoadFiltered(int32 x,int32 y,uint32 Level) const
```

[Разбор связанной реализации](symbols-1437.md#sym-1436191)

<a id="sym-1436178"></a>

## UE::Geometry::FDisplacementMap::GetSizeX

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 105 · function

```
int32 UE::Geometry::FDisplacementMap::GetSizeX() const
```

AST · строки 105–108

```
107 Возвращает SizeX
```

<a id="sym-1436179"></a>

## UE::Geometry::FDisplacementMap::GetSizeY

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 110 · function

```
int32 UE::Geometry::FDisplacementMap::GetSizeY() const
```

AST · строки 110–113

```
112 Возвращает SizeY
```

<a id="sym-1436180"></a>

## UE::Geometry::FDisplacementMap::IsSupportedSourceFormat

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 115 · function

```
bool UE::Geometry::FDisplacementMap::IsSupportedSourceFormat(const ETextureSourceFormat SourceFormat)
```

AST · строки 115–118

```
117 Возвращает GetBytesPerPixel(SourceFormat) != 0
```

<a id="sym-1436181"></a>

## UE::Geometry::FDisplacementMap::GetBytesPerPixel

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 121 · prototype

```
int32 UE::Geometry::FDisplacementMap::GetBytesPerPixel(const ETextureSourceFormat SourceFormat)
```

Комментарий исходника

```
returns, iff SourceFormat is not supported
```

<a id="sym-1436182"></a>

## UE::Geometry::FDisplacementMap::GetMaxResolution

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 123 · function

```
int32 UE::Geometry::FDisplacementMap::GetMaxResolution()
```

AST · строки 123–126

```
125 Возвращает MAX_RESOLUTION
```

<a id="sym-1436183"></a>

## UE::Geometry::FDisplacementMap::Init

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 130 · prototype

```
void UE::Geometry::FDisplacementMap::Init()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433581)

<a id="sym-1436184"></a>

## UE::Geometry::FDisplacementMap::InitDefault

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 133 · prototype

```
void UE::Geometry::FDisplacementMap::InitDefault()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433582)

Комментарий исходника

```
create 1x1 black default map
```

<a id="sym-1436185"></a>

## UE::Geometry::FDisplacementMap::EWA

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 136 · prototype

```
float UE::Geometry::FDisplacementMap::EWA(uint32 Level,FVector2f UV,FVector2f Axis0,FVector2f Axis1) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433587)

Комментарий исходника

```
per-level EWA
```

<a id="sym-1436186"></a>

## UE::Geometry::FDisplacementMap::Address

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 139 · prototype

```
void UE::Geometry::FDisplacementMap::Address(int32 & x,int32 & y) const
```

[Разбор связанной реализации](symbols-1437.md#sym-1436192)

Комментарий исходника

```
map coordinates back to [0, SizeX) x [0, SizeY)
```

<a id="sym-1436187"></a>

## UE::Geometry::FDisplacementMap::Sample

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 150 · function

```
float UE::Geometry::FDisplacementMap::Sample(int32 x,int32 y) const
```

AST · строки 150–159

```
152 Вызывает Address( x, y )
154 Объявляет — float Displacement = Load( x, y );
155 Обновляет Displacement операцией -= с Center
156 Обновляет Displacement операцией *= с Magnitude
158 Возвращает Displacement
```

<a id="sym-1436188"></a>

## UE::Geometry::FDisplacementMap::Sample

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 161 · function

```
FVector2f UE::Geometry::FDisplacementMap::Sample(int32 x,int32 y,uint32 Level) const
```

AST · строки 161–173

```
163 Вызывает Address( x, y )
165 Обновляет x операцией >>= с Level
166 Обновляет y операцией >>= с Level
168 Объявляет — FVector2f Displacement = Load( x, y, Level );
169 Обновляет Displacement операцией -= с FVector2f( Center )
170 Обновляет Displacement операцией *= с Magnitude
172 Возвращает Displacement
```

<a id="sym-1436189"></a>

## UE::Geometry::FDisplacementMap::Load

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 175 · function

```
float UE::Geometry::FDisplacementMap::Load(int32 x,int32 y) const
```

AST · строки 175–211

```
177 Вызывает checkSlow(x < SizeX && x >= 0 && y < SizeY && y >= 0)
178 Объявляет — const uint8* PixelPtr = &SourceData[ int32( x + (int32)y * SizeX ) * BytesPerPixel ];
180 Если ( SourceFormat == TSF_BGRA8 )
182   Возвращает float( PixelPtr[2] ) / 255.0f
184 Иначе
184   Если ( SourceFormat == TSF_RGBA16 )
186     Вызывает checkSlow( BytesPerPixel == sizeof(uint16) * 4 )
187     Возвращает float( *(uint16*)PixelPtr ) / 65535.0f
189   Иначе
189     Если ( SourceFormat == TSF_RGBA16F || SourceFormat == TSF_R16F )
191       Объявляет — FFloat16 HalfValue = *(FFloat16*)PixelPtr;
192       Возвращает HalfValue
194     Иначе
194       Если ( SourceFormat == TSF_G8 )
196         Возвращает float( PixelPtr[0] ) / 255.0f
198       Иначе
198         Если ( SourceFormat == TSF_G16 )
200           Возвращает float( *(uint16*)PixelPtr ) / 65535.0f
202         Иначе
202           Если ( SourceFormat == TSF_RGBA32F || SourceFormat == TSF_R32F )
204             Возвращает *(float*)PixelPtr
206           Иначе
208             Вызывает checkf( 0, TEXT("Displacement map format not supported") )
209             Возвращает 0.0f
```

<a id="sym-1436190"></a>

## UE::Geometry::FDisplacementMap::Load

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 213 · function

```
FVector2f UE::Geometry::FDisplacementMap::Load(int32 x,int32 y,uint32 Level) const
```

AST · строки 213–221

```
215 Вызывает checkSlow( Level > 0 )
217 Объявляет — uint32 MipSizeX = ( ( SizeX - 1 ) >> Level ) + 1;
218 Объявляет — uint32 MipSizeY = ( ( SizeY - 1 ) >> Level ) + 1;
220 Возвращает MipData[ Level - 1 ][ x + y * MipSizeX ]
```

<a id="sym-1436191"></a>

## UE::Geometry::FDisplacementMap::LoadFiltered

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 224 · function

```
float UE::Geometry::FDisplacementMap::LoadFiltered(int32 x,int32 y,uint32 Level) const
```

AST · строки 224–237

```
226 Вызывает checkSlow( Level >= 0 )
228 Если ( Level == 0 )
230   Возвращает Load( x, y )
233 Объявляет — uint32 MipSizeX = ( ( SizeX - 1 ) >> Level ) + 1;
234 Объявляет — uint32 MipSizeY = ( ( SizeY - 1 ) >> Level ) + 1;
236 Возвращает MipDataFiltered[ Level - 1 ][ x + y * MipSizeX ]
```

<a id="sym-1436192"></a>

## UE::Geometry::FDisplacementMap::Address

Source/Runtime/GeometryCore/Public/Image/DisplacementMap.h, строка 239 · function

```
void UE::Geometry::FDisplacementMap::Address(int32 & x,int32 & y) const
```

AST · строки 239–260

```
241 Если (AddressX == TA_Clamp)
243   Записывает в x значение FMath::Clamp(x, 0, SizeX - 1)
245 Иначе
247   Записывает в x значение x % SizeX
248   Обновляет x операцией += с x < 0 ? SizeX : 0
251 Если (AddressY == TA_Clamp)
253   Записывает в y значение FMath::Clamp(y, 0, SizeY - 1)
255 Иначе
257   Записывает в y значение y % SizeY
258   Обновляет y операцией += с y < 0 ? SizeY : 0
```

<a id="sym-1436193"></a>

## UE::Geometry::HeatEquationImplicitAOS

Source/Runtime/GeometryCore/Public/Image/ImageBlur.h, строка 22 · function

```
void UE::Geometry::HeatEquationImplicitAOS(TSampledScalarField2<RealType,RealType> & Field,const RealType SigmaX,const RealType SigmaY)
```

AST · строки 22–101

```
24 Объявляет — const int32 Width = Field.Width();
25 Объявляет — const int32 Height = Field.Height();
27 Объявляет — const RealType TauX = RealType(0.5) * SigmaX * SigmaX;
28 Объявляет — const RealType TauY = RealType(0.5) * SigmaY * SigmaY;
30 Операция — struct FTaskContext { TArray<RealType> Rhs; TArray<RealType> Solution; }
36 Объявляет — TArray<FTaskContext> TaskContexts;
40 Объявляет — TArray<RealType> A, B, C;
41 Вызывает A.Init(-TauY, Height)
42 Вызывает B.Init(1. + 2. * TauY, Height)
43 Вызывает C.Init(-TauY, Height)
45 Обновляет C[0] операцией *= с 2.
46 Обновляет A[Height-1] операцией *= с 2.
48 Объявляет — TTridiagonalSolver<RealType> Solver(A, B, C);
50 Вызывает ParallelForWithTaskContext(TEXT("HeatEquationImplicitAOS.Columns"), TaskContexts, Width, 32, [&](FTaskContext& TaskContext, int32 X) { TaskContext.Rhs.SetNum(Height); TaskContext.Solution.SetNum(Height); for (int32 Y=0; Y<Height; ++Y) { TaskContext.Rhs[Y] = Field.GridValues.At(X, Y); } Solver.Solve(TaskContext.Rhs, TaskContext.Solution); for (int32 Y=0; Y<Height; ++Y) { Field.GridValues.At(X, Y) = TaskContext.Solution[Y]; } })
71 Объявляет — TArray<RealType> A, B, C;
72 Объявляет — TArray<RealType> RowRhs, RowX;
74 Вызывает A.Init(-TauX, Width)
75 Вызывает B.Init(1. + 2. * TauX, Width)
76 Вызывает C.Init(-TauX, Width)
78 Обновляет C[0] операцией *= с 2.
79 Обновляет A[Width-1] операцией *= с 2.
81 Объявляет — TTridiagonalSolver<RealType> Solver(A, B, C);
83 Вызывает ParallelForWithTaskContext(TEXT("HeatEquationImplicitAOS.Rows"), TaskContexts, Height, 32, [&](FTaskContext& TaskContext, int32 Y) { TaskContext.Rhs.SetNum(Width); TaskContext.Solution.SetNum(Width); for (int32 X=0; X<Width; ++X) { TaskContext.Rhs[X] = Field.GridValues.At(X, Y); } Solver.Solve(TaskContext.Rhs, TaskContext.Solution); for (int32 X=0; X<Width; ++X) { Field.GridValues.At(X, Y) = TaskContext.Solution[X]; } })
```

<a id="sym-1436194"></a>

## UE::Geometry::HeatEquationImplicitAOS::__anon0d8e2bea0102

Source/Runtime/GeometryCore/Public/Image/ImageBlur.h, строка 51 · function

```
UE::Geometry::HeatEquationImplicitAOS::__anon0d8e2bea0102(FTaskContext& TaskContext, int32 X)
```

Лямбда AST · строки 51–66

```
50 Захват лямбды — [&]
52 Вызывает TaskContext.Rhs.SetNum(Height)
53 Вызывает TaskContext.Solution.SetNum(Height)
55 Цикл — for (int32 Y=0; Y<Height; ++Y)
57   Записывает в TaskContext.Rhs[Y] значение Field.GridValues.At(X, Y)
60 Вызывает Solver.Solve(TaskContext.Rhs, TaskContext.Solution)
62 Цикл — for (int32 Y=0; Y<Height; ++Y)
64   Записывает в Field.GridValues.At(X, Y) значение TaskContext.Solution[Y]
```

<a id="sym-1436195"></a>

## UE::Geometry::HeatEquationImplicitAOS::__anon0d8e2bea0202

Source/Runtime/GeometryCore/Public/Image/ImageBlur.h, строка 84 · function

```
UE::Geometry::HeatEquationImplicitAOS::__anon0d8e2bea0202(FTaskContext& TaskContext, int32 Y)
```

Лямбда AST · строки 84–99

```
83 Захват лямбды — [&]
85 Вызывает TaskContext.Rhs.SetNum(Width)
86 Вызывает TaskContext.Solution.SetNum(Width)
88 Цикл — for (int32 X=0; X<Width; ++X)
90   Записывает в TaskContext.Rhs[X] значение Field.GridValues.At(X, Y)
93 Вызывает Solver.Solve(TaskContext.Rhs, TaskContext.Solution)
95 Цикл — for (int32 X=0; X<Width; ++X)
97   Записывает в Field.GridValues.At(X, Y) значение TaskContext.Solution[X]
```

<a id="sym-1436196"></a>

## UE::Geometry::TImageBuilder::SetDimensions

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 33 · function

```
void UE::Geometry::TImageBuilder::SetDimensions(FImageDimensions DimensionsIn)
```

AST · строки 33–37

```
35 Записывает в Dimensions значение DimensionsIn
36 Вызывает Image.Resize(Dimensions.GetWidth(), Dimensions.GetHeight(), EAllowShrinking::Yes)
```

<a id="sym-1436197"></a>

## UE::Geometry::TImageBuilder::GetDimensions

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 39 · function

```
const FImageDimensions & UE::Geometry::TImageBuilder::GetDimensions() const
```

Границы Ctags · строки 39–42

```
41 Возвращает Dimensions
```

<a id="sym-1436198"></a>

## UE::Geometry::TImageBuilder::Clear

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 47 · function

```
void UE::Geometry::TImageBuilder::Clear(const PixelType & ClearValue)
```

Передаёт управление Image.Assign с аргументами ClearValue. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает Image.Assign(ClearValue)
```

<a id="sym-1436199"></a>

## UE::Geometry::TImageBuilder::ContainsPixel

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 55 · function

```
bool UE::Geometry::TImageBuilder::ContainsPixel(int32 X,int32 Y) const
```

AST · строки 55–58

```
57 Возвращает X >= 0 && Y >= 0 && X < Dimensions.GetWidth() && Y < Dimensions.GetHeight()
```

<a id="sym-1436200"></a>

## UE::Geometry::TImageBuilder::ContainsPixel

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 63 · function

```
bool UE::Geometry::TImageBuilder::ContainsPixel(const FVector2i & ImageCoords) const
```

AST · строки 63–67

```
65 Возвращает ImageCoords.X >= 0 && ImageCoords.Y >= 0 && ImageCoords.X < Dimensions.GetWidth() && ImageCoords.Y < Dimensions.GetHeight()
```

<a id="sym-1436201"></a>

## UE::Geometry::TImageBuilder::GetPixel

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 72 · function

```
PixelType & UE::Geometry::TImageBuilder::GetPixel(int32 X,int32 Y)
```

Границы Ctags · строки 72–76

```
74 Объявляет — int64 LinearIndex = Dimensions.GetIndex(FVector2i(X, Y));
75 Возвращает Image[LinearIndex]
```

<a id="sym-1436202"></a>

## UE::Geometry::TImageBuilder::GetPixel

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 81 · function

```
PixelType & UE::Geometry::TImageBuilder::GetPixel(const FVector2i & ImageCoords)
```

Границы Ctags · строки 81–85

```
83 Объявляет — int64 LinearIndex = Dimensions.GetIndex(ImageCoords);
84 Возвращает Image[LinearIndex]
```

<a id="sym-1436203"></a>

## UE::Geometry::TImageBuilder::GetPixel

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 90 · function

```
PixelType & UE::Geometry::TImageBuilder::GetPixel(int64 LinearIndex)
```

Возвращает результат индексирования Image значением LinearIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Image.

Границы Ctags · строки 90–93

```
92 Возвращает Image[LinearIndex]
```

<a id="sym-1436204"></a>

## UE::Geometry::TImageBuilder::GetPixel

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 98 · function

```
const PixelType & UE::Geometry::TImageBuilder::GetPixel(int32 X,int32 Y) const
```

Границы Ctags · строки 98–102

```
100 Объявляет — int64 LinearIndex = Dimensions.GetIndex(FVector2i(X,Y));
101 Возвращает Image[LinearIndex]
```

<a id="sym-1436205"></a>

## UE::Geometry::TImageBuilder::GetPixel

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 107 · function

```
const PixelType & UE::Geometry::TImageBuilder::GetPixel(const FVector2i & ImageCoords) const
```

Границы Ctags · строки 107–111

```
109 Объявляет — int64 LinearIndex = Dimensions.GetIndex(ImageCoords);
110 Возвращает Image[LinearIndex]
```

<a id="sym-1436206"></a>

## UE::Geometry::TImageBuilder::GetPixel

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 116 · function

```
const PixelType & UE::Geometry::TImageBuilder::GetPixel(int64 LinearIndex) const
```

Возвращает результат индексирования Image значением LinearIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Image.

Границы Ctags · строки 116–119

```
118 Возвращает Image[LinearIndex]
```

<a id="sym-1436207"></a>

## UE::Geometry::TImageBuilder::GetImageBuffer

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 121 · function

```
TArrayView64<PixelType> UE::Geometry::TImageBuilder::GetImageBuffer()
```

AST · строки 121–125

```
123 Объявляет — TArray64<PixelType>& Buffer = Image.GridValues();
124 Возвращает TArrayView64<PixelType>(Buffer.GetData(), Buffer.Num())
```

<a id="sym-1436208"></a>

## UE::Geometry::TImageBuilder::GetImageBuffer

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 127 · function

```
TConstArrayView64<PixelType> UE::Geometry::TImageBuilder::GetImageBuffer() const
```

AST · строки 127–131

```
129 Объявляет — const TArray64<PixelType>& Buffer = Image.GridValues();
130 Возвращает TConstArrayView64<PixelType>(Buffer.GetData(), Buffer.Num())
```

<a id="sym-1436209"></a>

## UE::Geometry::TImageBuilder::SetPixel

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 136 · function

```
void UE::Geometry::TImageBuilder::SetPixel(int32 X,int32 Y,const PixelType & NewValue)
```

AST · строки 136–140

```
138 Объявляет — int64 LinearIndex = Dimensions.GetIndex(FVector2i(X,Y));
139 Записывает в Image[LinearIndex] значение NewValue
```

<a id="sym-1436210"></a>

## UE::Geometry::TImageBuilder::SetPixel

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 145 · function

```
void UE::Geometry::TImageBuilder::SetPixel(const FVector2i & ImageCoords,const PixelType & NewValue)
```

AST · строки 145–149

```
147 Объявляет — int64 LinearIndex = Dimensions.GetIndex(ImageCoords);
148 Записывает в Image[LinearIndex] значение NewValue
```

<a id="sym-1436211"></a>

## UE::Geometry::TImageBuilder::SetPixel

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 155 · function

```
void UE::Geometry::TImageBuilder::SetPixel(int64 LinearIndex,const PixelType & NewValue)
```

AST · строки 155–158

```
157 Записывает в Image[LinearIndex] значение NewValue
```

<a id="sym-1436212"></a>

## UE::Geometry::TImageBuilder::CopyPixel

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 164 · function

```
void UE::Geometry::TImageBuilder::CopyPixel(int64 FromLinearIndex,int64 ToLinearIndex)
```

AST · строки 164–167

```
166 Записывает в Image[ToLinearIndex] значение Image[FromLinearIndex]
```

<a id="sym-1436213"></a>

## UE::Geometry::TImageBuilder::Convert

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 174 · function

```
void UE::Geometry::TImageBuilder::Convert(TFunctionRef<OtherType (const PixelType &)> ConvertFunc,TImageBuilder<OtherType> & ConvertedImageOut) const
```

AST · строки 174–183

```
177 Вызывает ConvertedImageOut.SetDimensions(Dimensions)
178 Объявляет — int64 NumPixels = Dimensions.Num();
179 Цикл — for (int64 k = 0; k < NumPixels; ++k)
181   Вызывает ConvertedImageOut.SetPixel(k, ConvertFunc(Image[k]))
```

<a id="sym-1436214"></a>

## UE::Geometry::TImageBuilder::BilinearSample

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 191 · function

```
PixelType UE::Geometry::TImageBuilder::BilinearSample(const FVector2d & PixelCoords,const PixelType & InvalidValue) const
```

AST · строки 191–236

```
193 Объявляет — const FVector2i Max = FVector2i(Dimensions.GetWidth(), Dimensions.GetHeight());
194 Если (PixelCoords.X < 0.0 || PixelCoords.X > Max.X || PixelCoords.Y < 0.0 || PixelCoords.Y > Max.Y)
196   Возвращает InvalidValue
200 Объявляет — const FVector2d XY0d(FMathd::Floor(PixelCoords.X - 0.5), FMathd::Floor(PixelCoords.Y - 0.5));
201 Объявляет — const FVector2d XY1d(FMathd::Floor(PixelCoords.X + 0.5), FMathd::Floor(PixelCoords.Y + 0.5));
202 Объявляет — FVector2i XY0 = FVector2i(XY0d);
203 Объявляет — FVector2i XY1 = FVector2i(XY1d);
209 Объявляет — const FVector2d A = PixelCoords - FVector2d(0.5) - XY0d;
210 Объявляет — const FVector2d OneMinusA = FVector2d::One() - A;
212 Если (TilingMethod == EImageTilingMethod::Wrap)
214   Записывает в XY0.X значение XY0.X < 0 ? XY0.X + Max.X : XY0.X
215   Записывает в XY0.Y значение XY0.Y < 0 ? XY0.Y + Max.Y : XY0.Y
216   Записывает в XY1.X значение XY1.X >= Max.X ? 0 : XY1.X
217   Записывает в XY1.Y значение XY1.Y >= Max.Y ? 0 : XY1.Y
219 Иначе
221   Записывает в XY0.X значение FMath::Max(0, XY0.X)
222   Записывает в XY0.Y значение FMath::Max(0, XY0.Y)
223   Записывает в XY1.X значение FMath::Min(Max.X - 1, XY1.X)
224   Записывает в XY1.Y значение FMath::Min(Max.Y - 1, XY1.Y)
227 Объявляет — PixelType V00 = GetPixel(XY0);
228 Объявляет — PixelType V10 = GetPixel(FVector2i(XY1.X, XY0.Y));
229 Объявляет — PixelType V01 = GetPixel(FVector2i(XY0.X, XY1.Y));
230 Объявляет — PixelType V11 = GetPixel(XY1);
232 Возвращает V00 * static_cast<ScalarType>(OneMinusA.X * OneMinusA.Y) + V01 * static_cast<ScalarType>(OneMinusA.X * A.Y) + V10 * static_cast<ScalarType>(A.X * OneMinusA.Y) + V11 * static_cast<ScalarType>(A.X * A.Y)
```

<a id="sym-1436215"></a>

## UE::Geometry::TImageBuilder::BilinearSampleUV

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 243 · function

```
PixelType UE::Geometry::TImageBuilder::BilinearSampleUV(const FVector2d & UVCoords,const PixelType & InvalidValue) const
```

AST · строки 243–252

```
245 Объявляет — const FVector2d UV = GetTiledUV<TilingMethod>(UVCoords);
247 Объявляет — FVector2d PixelCoords( UV.X * (double)Dimensions.GetWidth(), UV.Y * (double)Dimensions.GetHeight());
251 Возвращает BilinearSample<ScalarType, TilingMethod>(PixelCoords, InvalidValue)
```

<a id="sym-1436216"></a>

## UE::Geometry::TImageBuilder::NearestSampleUV

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 258 · function

```
PixelType UE::Geometry::TImageBuilder::NearestSampleUV(const FVector2d & UVCoords) const
```

AST · строки 258–264

```
260 Объявляет — const FVector2d UV = GetTiledUV<TilingMethod>(UVCoords);
261 Объявляет — const int X = (int)(UV.X * (double)Dimensions.GetWidth());
262 Объявляет — const int Y = (int)(UV.Y * (double)Dimensions.GetHeight());
263 Возвращает GetPixel(X, Y)
```

<a id="sym-1436217"></a>

## UE::Geometry::TImageBuilder::IsConstantValue

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 270 · function

```
bool UE::Geometry::TImageBuilder::IsConstantValue() const
```

AST · строки 270–285

```
272 Объявляет — int64 Num = Dimensions.Num();
273 Если (Num >= 1)
275   Объявляет — PixelType InitialValue = Image[0];
276   Цикл — for (int64 k = 1; k < Num; ++k)
278     Если (Image[k] != InitialValue)
280       Возвращает false
284 Возвращает true
```

<a id="sym-1436218"></a>

## UE::Geometry::TImageBuilder::FastDownsample

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 294 · function

```
TImageBuilder<PixelType> UE::Geometry::TImageBuilder::FastDownsample(int32 SubSteps,const PixelType & ZeroValue,TFunctionRef<PixelType (PixelType,int)> AverageFunc) const
```

AST · строки 294–337

```
299 Объявляет — TImageBuilder<PixelType> DownsampleImage;
300 Объявляет — int32 Width = Dimensions.GetWidth();
301 Объявляет — int32 Height = Dimensions.GetHeight();
304 Если (ensure((Width % SubSteps == 0) && (Height % SubSteps == 0)) == false)
306   Записывает в DownsampleImage значение *this
307   Возвращает DownsampleImage
310 Объявляет — int32 SubWidth = Width / SubSteps;
311 Объявляет — int32 SubHeight = Height / SubSteps;
313 Объявляет — FImageDimensions SubDimensions(SubWidth, SubHeight);
314 Вызывает DownsampleImage.SetDimensions(SubDimensions)
316 Вызывает ParallelFor(SubHeight, [&](int32 yi) { int32 baseyi = yi * SubSteps; for (int32 xi = 0; xi < SubWidth; ++xi) { int32 basexi = xi * SubSteps; PixelType AccumBasePixels = ZeroValue; for (int32 dy = 0; dy < SubSteps; ++dy) { for (int32 dx = 0; dx < SubSteps; ++dx) { AccumBasePixels += GetPixel(basexi + dx, baseyi + dy); } } PixelType SubPixel = AverageFunc(AccumBasePixels, SubSteps * SubSteps); DownsampleImage.SetPixel(xi, yi, SubPixel); } })
336 Возвращает DownsampleImage
```

<a id="sym-1436219"></a>

## UE::Geometry::TImageBuilder::FastDownsample::__anon8b4abc1c0102

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 317 · function

```
UE::Geometry::TImageBuilder::FastDownsample::__anon8b4abc1c0102(int32 yi)
```

Лямбда AST · строки 317–334

```
316 Захват лямбды — [&]
318 Объявляет — int32 baseyi = yi * SubSteps;
319 Цикл — for (int32 xi = 0; xi < SubWidth; ++xi)
321   Объявляет — int32 basexi = xi * SubSteps;
323   Объявляет — PixelType AccumBasePixels = ZeroValue;
324   Цикл — for (int32 dy = 0; dy < SubSteps; ++dy)
326     Цикл — for (int32 dx = 0; dx < SubSteps; ++dx)
328       Обновляет AccumBasePixels операцией += с GetPixel(basexi + dx, baseyi + dy)
331   Объявляет — PixelType SubPixel = AverageFunc(AccumBasePixels, SubSteps * SubSteps);
332   Вызывает DownsampleImage.SetPixel(xi, yi, SubPixel)
```

<a id="sym-1436220"></a>

## UE::Geometry::TImageBuilder::GetTiledUV

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 341 · function

```
FVector2d UE::Geometry::TImageBuilder::GetTiledUV(const FVector2d & UVCoords)
```

AST · строки 341–354

```
343 Объявляет — FVector2d UV(UVCoords);
344 Если (TilingMethod == EImageTilingMethod::Wrap)
346   Записывает в UV значение UV - FVector2d(FMathd::Floor(UV.X), FMathd::Floor(UV.Y))
348 Иначе
350   Записывает в UV.X значение FMathd::Clamp(UV.X, 0.0, 1.0)
351   Записывает в UV.Y значение FMathd::Clamp(UV.Y, 0.0, 1.0)
353 Возвращает UV
```

<a id="sym-1436221"></a>

## UE::Geometry::FImageAdapter::FImageAdapter

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 377 · function

```
UE::Geometry::FImageAdapter::FImageAdapter(TImageBuilder<float> * Image)
```

AST · строки 377–381

```
379 Записывает в ImageType значение EImageType::Float1
380 Записывает в Image1f значение Image
```

<a id="sym-1436222"></a>

## UE::Geometry::FImageAdapter::FImageAdapter

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 383 · function

```
UE::Geometry::FImageAdapter::FImageAdapter(TImageBuilder<FVector3f> * Image)
```

AST · строки 383–387

```
385 Записывает в ImageType значение EImageType::Float3
386 Записывает в Image3f значение Image
```

<a id="sym-1436223"></a>

## UE::Geometry::FImageAdapter::FImageAdapter

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 389 · function

```
UE::Geometry::FImageAdapter::FImageAdapter(TImageBuilder<FVector4f> * Image)
```

AST · строки 389–393

```
391 Записывает в ImageType значение EImageType::Float4
392 Записывает в Image4f значение Image
```

<a id="sym-1436224"></a>

## UE::Geometry::FImageAdapter::SetDimensions

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 395 · function

```
void UE::Geometry::FImageAdapter::SetDimensions(FImageDimensions Dimensions)
```

AST · строки 395–406

```
397 Выбор ветви — switch (ImageType)
399   Ветка EImageType::Float1
400     Вызывает Image1f->SetDimensions(Dimensions)
400     Выходит из ближайшего цикла или switch — break;
401   Ветка EImageType::Float3
402     Вызывает Image3f->SetDimensions(Dimensions)
402     Выходит из ближайшего цикла или switch — break;
403   Ветка EImageType::Float4
404     Вызывает Image4f->SetDimensions(Dimensions)
404     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1436225"></a>

## UE::Geometry::FImageAdapter::GetDimensions

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 408 · function

```
FImageDimensions UE::Geometry::FImageAdapter::GetDimensions() const
```

AST · строки 408–420

```
410 Выбор ветви — switch (ImageType)
412   Ветка EImageType::Float1
413     Возвращает Image1f->GetDimensions()
414   Ветка EImageType::Float3
415     Возвращает Image3f->GetDimensions()
416   Ветка EImageType::Float4
417     Возвращает Image4f->GetDimensions()
419 Возвращает FImageDimensions()
```

<a id="sym-1436226"></a>

## UE::Geometry::FImageAdapter::SetPixel

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 422 · function

```
void UE::Geometry::FImageAdapter::SetPixel(const FVector2i & PixelCoords,const FVector4f & FloatPixel)
```

AST · строки 422–436

```
424 Выбор ветви — switch (ImageType)
426   Ветка EImageType::Float1
427     Вызывает Image1f->SetPixel(PixelCoords, FloatPixel.X)
428     Выходит из ближайшего цикла или switch — break;
429   Ветка EImageType::Float3
430     Вызывает Image3f->SetPixel(PixelCoords, FVector3f(FloatPixel.X, FloatPixel.Y, FloatPixel.Z))
431     Выходит из ближайшего цикла или switch — break;
432   Ветка EImageType::Float4
433     Вызывает Image4f->SetPixel(PixelCoords, FloatPixel)
434     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1436227"></a>

## UE::Geometry::FImageAdapter::SetPixel

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 438 · function

```
void UE::Geometry::FImageAdapter::SetPixel(const FVector2i & PixelCoords,const FLinearColor & FloatPixel)
```

AST · строки 438–452

```
440 Выбор ветви — switch (ImageType)
442   Ветка EImageType::Float1
443     Вызывает Image1f->SetPixel(PixelCoords, FloatPixel.R)
444     Выходит из ближайшего цикла или switch — break;
445   Ветка EImageType::Float3
446     Вызывает Image3f->SetPixel(PixelCoords, FVector3f(FloatPixel.R, FloatPixel.G, FloatPixel.B))
447     Выходит из ближайшего цикла или switch — break;
448   Ветка EImageType::Float4
449     Вызывает Image4f->SetPixel(PixelCoords, FVector4f(FloatPixel.R, FloatPixel.G, FloatPixel.B, FloatPixel.A))
450     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1436228"></a>

## UE::Geometry::FImageAdapter::GetPixel

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 454 · function

```
FVector4f UE::Geometry::FImageAdapter::GetPixel(int64 LinearIndex) const
```

AST · строки 454–472

```
456 Выбор ветви — switch (ImageType)
458   Ветка EImageType::Float1
460     Объявляет — float Value = Image1f->GetPixel(LinearIndex);
461     Возвращает FVector4f(Value, Value, Value, 1.0f)
463   Ветка EImageType::Float3
465     Объявляет — FVector3f Value = Image3f->GetPixel(LinearIndex);
466     Возвращает FVector4f(Value.X, Value.Y, Value.Z, 1.0f)
468   Ветка EImageType::Float4
469     Возвращает Image4f->GetPixel(LinearIndex)
471 Возвращает FVector4f::One()
```

<a id="sym-1436229"></a>

## UE::Geometry::FImageAdapter::GetPixel

Source/Runtime/GeometryCore/Public/Image/ImageBuilder.h, строка 474 · function

```
FVector4f UE::Geometry::FImageAdapter::GetPixel(const FVector2i & PixelCoords) const
```

AST · строки 474–492

```
476 Выбор ветви — switch (ImageType)
478   Ветка EImageType::Float1
480     Объявляет — float Value = Image1f->GetPixel(PixelCoords);
481     Возвращает FVector4f(Value, Value, Value, 1.0f)
483   Ветка EImageType::Float3
485     Объявляет — FVector3f Value = Image3f->GetPixel(PixelCoords);
486     Возвращает FVector4f(Value.X, Value.Y, Value.Z, 1.0f)
488   Ветка EImageType::Float4
489     Возвращает Image4f->GetPixel(PixelCoords)
491 Возвращает FVector4f::One()
```

<a id="sym-1436230"></a>

## UE::Geometry::FImageDimensions::FImageDimensions

Source/Runtime/GeometryCore/Public/Image/ImageDimensions.h, строка 24 · function

```
UE::Geometry::FImageDimensions::FImageDimensions(int32 WidthIn=0,int32 HeightIn=0)
```

Передаёт управление SetDimensions с аргументами WidthIn, HeightIn. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает SetDimensions(WidthIn, HeightIn)
```

<a id="sym-1436231"></a>

## UE::Geometry::FImageDimensions::SetDimensions

Source/Runtime/GeometryCore/Public/Image/ImageDimensions.h, строка 30 · function

```
void UE::Geometry::FImageDimensions::SetDimensions(int32 WidthIn,int32 HeightIn)
```

AST · строки 30–35

```
32 Вызывает check(WidthIn >= 0 && HeightIn >= 0)
33 Записывает в Width значение WidthIn
34 Записывает в Height значение HeightIn
```

<a id="sym-1436232"></a>

## UE::Geometry::FImageDimensions::GetWidth

Source/Runtime/GeometryCore/Public/Image/ImageDimensions.h, строка 38 · function

```
int32 UE::Geometry::FImageDimensions::GetWidth() const
```

AST · строки 38–38

```
38 Возвращает Width
```

<a id="sym-1436233"></a>

## UE::Geometry::FImageDimensions::GetHeight

Source/Runtime/GeometryCore/Public/Image/ImageDimensions.h, строка 40 · function

```
int32 UE::Geometry::FImageDimensions::GetHeight() const
```

AST · строки 40–40

```
40 Возвращает Height
```

<a id="sym-1436234"></a>

## UE::Geometry::FImageDimensions::Num

Source/Runtime/GeometryCore/Public/Image/ImageDimensions.h, строка 42 · function

```
int64 UE::Geometry::FImageDimensions::Num() const
```

AST · строки 42–42

```
42 Возвращает (int64)Width * (int64)Height
```

<a id="sym-1436235"></a>

## UE::Geometry::FImageDimensions::IsSquare

Source/Runtime/GeometryCore/Public/Image/ImageDimensions.h, строка 45 · function

```
bool UE::Geometry::FImageDimensions::IsSquare() const
```

Результат определяет оператор == для левого операнда Width и правого операнда Height.

AST · строки 45–45

```
45 Возвращает Width == Height
```

<a id="sym-1436236"></a>

## UE::Geometry::FImageDimensions::IsValidCoords

Source/Runtime/GeometryCore/Public/Image/ImageDimensions.h, строка 48 · function

```
bool UE::Geometry::FImageDimensions::IsValidCoords(const FVector2i & Coords) const
```

AST · строки 48–51

```
50 Возвращает (Coords.X >= 0 && Coords.X < Width && Coords.Y >= 0 && Coords.Y < Height)
```

<a id="sym-1436237"></a>

## UE::Geometry::FImageDimensions::Clamp

Source/Runtime/GeometryCore/Public/Image/ImageDimensions.h, строка 54 · function

```
void UE::Geometry::FImageDimensions::Clamp(int32 & X,int32 & Y) const
```

AST · строки 54–58

```
56 Записывает в X значение FMath::Clamp(X, 0, Width - 1)
57 Записывает в Y значение FMath::Clamp(Y, 0, Height - 1)
```

<a id="sym-1436238"></a>

## UE::Geometry::FImageDimensions::Clamp

Source/Runtime/GeometryCore/Public/Image/ImageDimensions.h, строка 61 · function

```
void UE::Geometry::FImageDimensions::Clamp(FVector2i & Coords) const
```

AST · строки 61–65

```
63 Записывает в Coords.X значение FMath::Clamp(Coords.X, 0, Width - 1)
64 Записывает в Coords.Y значение FMath::Clamp(Coords.Y, 0, Height - 1)
```

<a id="sym-1436239"></a>

## UE::Geometry::FImageDimensions::GetIndex

Source/Runtime/GeometryCore/Public/Image/ImageDimensions.h, строка 68 · function

```
int64 UE::Geometry::FImageDimensions::GetIndex(int32 X,int32 Y) const
```

AST · строки 68–71

```
70 Возвращает (int64) Y * Width + X
```

<a id="sym-1436240"></a>

## UE::Geometry::FImageDimensions::GetIndex

Source/Runtime/GeometryCore/Public/Image/ImageDimensions.h, строка 74 · function

```
int64 UE::Geometry::FImageDimensions::GetIndex(const FVector2i & Coords) const
```

AST · строки 74–78

```
76 Вызывает checkSlow(IsValidCoords(Coords))
77 Возвращает ((int64)Coords.Y * (int64)Width) + (int64)Coords.X
```

<a id="sym-1436241"></a>

## UE::Geometry::FImageDimensions::GetIndexMirrored

Source/Runtime/GeometryCore/Public/Image/ImageDimensions.h, строка 81 · function

```
int64 UE::Geometry::FImageDimensions::GetIndexMirrored(const FVector2i & Coords,bool bFlipX,bool bFlipY) const
```

AST · строки 81–87

```
83 Вызывает checkSlow(IsValidCoords(Coords))
84 Объявляет — int64 UseX = (bFlipX) ? (Width - 1 - Coords.X) : Coords.X;
85 Объявляет — int64 UseY = (bFlipY) ? (Height - 1 - Coords.Y) : Coords.Y;
86 Возвращает (UseY * (int64)Width) + UseX
```

<a id="sym-1436242"></a>

## UE::Geometry::FImageDimensions::GetCoords

Source/Runtime/GeometryCore/Public/Image/ImageDimensions.h, строка 90 · function

```
FVector2i UE::Geometry::FImageDimensions::GetCoords(int64 LinearIndex) const
```

AST · строки 90–94

```
92 Вызывает checkSlow(LinearIndex >= 0 && LinearIndex < Num())
93 Возвращает FVector2i((int32)(LinearIndex % (int64)Width), (int32)(LinearIndex / (int64)Width))
```

<a id="sym-1436243"></a>

## UE::Geometry::FImageDimensions::GetTexelSize

Source/Runtime/GeometryCore/Public/Image/ImageDimensions.h, строка 97 · function

```
FVector2d UE::Geometry::FImageDimensions::GetTexelSize() const
```

AST · строки 97–100

```
99 Возвращает FVector2d(1.0 / (double)Width, 1.0 / (double)Height)
```

<a id="sym-1436244"></a>

## UE::Geometry::FImageDimensions::GetTexelUV

Source/Runtime/GeometryCore/Public/Image/ImageDimensions.h, строка 103 · function

```
FVector2d UE::Geometry::FImageDimensions::GetTexelUV(const FVector2i & Coords) const
```

AST · строки 103–108

```
105 Возвращает FVector2d( ((double)Coords.X + 0.5) / (double)Width, ((double)Coords.Y + 0.5) / (double)Height)
```

<a id="sym-1436245"></a>

## UE::Geometry::FImageDimensions::GetTexelUV

Source/Runtime/GeometryCore/Public/Image/ImageDimensions.h, строка 111 · function

```
FVector2d UE::Geometry::FImageDimensions::GetTexelUV(int64 LinearIndex) const
```

AST · строки 111–114

```
113 Возвращает GetTexelUV(GetCoords(LinearIndex))
```

<a id="sym-1436246"></a>

## UE::Geometry::FImageDimensions::GetTexelDistance

Source/Runtime/GeometryCore/Public/Image/ImageDimensions.h, строка 117 · function

```
FVector2d UE::Geometry::FImageDimensions::GetTexelDistance(const FVector2d & P,const FVector2d Q) const
```

AST · строки 117–123

```
119 Объявляет — FVector2d TexelDistance = P - Q;
120 Обновляет TexelDistance.X операцией *= с Width
121 Обновляет TexelDistance.Y операцией *= с Height
122 Возвращает TexelDistance
```

<a id="sym-1436247"></a>

## UE::Geometry::FImageDimensions::PixelToCoords

Source/Runtime/GeometryCore/Public/Image/ImageDimensions.h, строка 126 · function

```
FVector2i UE::Geometry::FImageDimensions::PixelToCoords(const FVector2d & PixelPosition) const
```

AST · строки 126–131

```
128 Объявляет — int32 X = FMath::Clamp((int32)PixelPosition.X, 0, Width - 1);
129 Объявляет — int32 Y = FMath::Clamp((int32)PixelPosition.Y, 0, Height - 1);
130 Возвращает FVector2i(X, Y)
```

<a id="sym-1436248"></a>

## UE::Geometry::FImageDimensions::UVToCoords

Source/Runtime/GeometryCore/Public/Image/ImageDimensions.h, строка 134 · function

```
FVector2i UE::Geometry::FImageDimensions::UVToCoords(const FVector2d & UVPosition) const
```

AST · строки 134–139

```
136 Объявляет — double PixelX = (UVPosition.X * (double)Width /*- 0.5*/);
137 Объявляет — double PixelY = (UVPosition.Y * (double)Height /*- 0.5*/);
138 Возвращает PixelToCoords(FVector2d(PixelX, PixelY))
```

<a id="sym-1436249"></a>

## UE::Geometry::FImageDimensions::operator ==

Source/Runtime/GeometryCore/Public/Image/ImageDimensions.h, строка 141 · function

```
bool UE::Geometry::FImageDimensions::operator ==(const FImageDimensions & Other) const
```

AST · строки 141–144

```
143 Возвращает Width == Other.Width && Height == Other.Height
```

<a id="sym-1436250"></a>

## UE::Geometry::FImageDimensions::operator !=

Source/Runtime/GeometryCore/Public/Image/ImageDimensions.h, строка 146 · function

```
bool UE::Geometry::FImageDimensions::operator !=(const FImageDimensions & Other) const
```

AST · строки 146–149

```
148 Возвращает !(*this == Other)
```

<a id="sym-1436251"></a>

## UE::Geometry::TMarchingPixelInfill::ComputeInfill

Source/Runtime/GeometryCore/Public/Image/ImageInfilling.h, строка 41 · function

```
void UE::Geometry::TMarchingPixelInfill::ComputeInfill(TImageBuilder<PixelType> & Image,const TArray<FVector2i> & MissingPixels,PixelType MissingValue,TFunctionRef<PixelType (PixelType SumOfNbrValues,int NbrCount)> NormalizeFunc)
```

AST · строки 41–131

```
47 Вызывает InfillSequence.Reset()
48 Вызывает InfillSequence.Add(0)
51 Цикл — for (int32 k = 0; k < MissingPixels.Num(); ++k)
53   Вызывает Image.SetPixel(MissingPixels[k], MissingValue)
58 Объявляет — FIndexPriorityQueue ActiveSetQueue(MissingPixels.Num());
59 Объявляет — TMap<FVector2i, int32> PixelToIndexMap;
60 Цикл — for (int32 k = 0; k < MissingPixels.Num(); ++k)
62   Объявляет — int32 Count = 0;
63   Объявляет — FVector2i CenterCoords = MissingPixels[k];
64   Цикл — for (int32 j = 0; j < 8; ++j)
66     Объявляет — FVector2i NbrCoords = CenterCoords + IndexUtil::GridOffsets8[j];
67     Если ( Image.ContainsPixel(NbrCoords) && Image.GetPixel(NbrCoords) != MissingValue)
69       Операция — Count++
72   Вызывает ActiveSetQueue.Insert(k, float(8 - Count))
73   Вызывает PixelToIndexMap.Add(CenterCoords, k)
77 Цикл с условием — while (ActiveSetQueue.GetCount() > 0)
79   Объявляет — int32 Index = ActiveSetQueue.Dequeue();
80   Объявляет — FVector2i CenterCoords = MissingPixels[Index];
82   Объявляет — int32 CountIdx = InfillSequence.Num();
83   Вызывает InfillSequence.Add(1)
84   Вызывает InfillSequence.Add(CenterCoords.X)
85   Вызывает InfillSequence.Add(CenterCoords.Y)
86   Операция — InfillSequence[0]++
89   Объявляет — PixelType ValidNbrAvg = PixelType::Zero();
90   Объявляет — int32 ValidCount = 0;
91   Цикл — for (int32 j = 0; j < 8; ++j)
93     Объявляет — FVector2i NbrCoords = CenterCoords + IndexUtil::GridOffsets8[j];
94     Если (Image.ContainsPixel(NbrCoords))
96       Объявляет — PixelType PixelColor = Image.GetPixel(NbrCoords);
97       Если (PixelColor != MissingValue)
99         Обновляет ValidNbrAvg операцией += с PixelColor
100         Операция — ++ValidCount
101         Вызывает InfillSequence.Add(NbrCoords.X)
102         Вызывает InfillSequence.Add(NbrCoords.Y)
103         Операция — InfillSequence[CountIdx]++
108   Если (ValidCount > 0)
111     Объявляет — PixelType InfillValue = NormalizeFunc(ValidNbrAvg, ValidCount);
112     Вызывает Image.SetPixel(CenterCoords, InfillValue)
116     Цикл — for (int32 j = 0; j < 8; ++j)
118       Объявляет — FVector2i NbrCoords = CenterCoords + IndexUtil::GridOffsets8[j];
119       Если (Image.ContainsPixel(NbrCoords) && Image.GetPixel(NbrCoords) == MissingValue)
121         Объявляет — const int32* FoundIndex = PixelToIndexMap.Find(NbrCoords);
122         Если (FoundIndex != nullptr && ActiveSetQueue.Contains(*FoundIndex))
124           Объявляет — float CurPriority = ActiveSetQueue.GetPriority(*FoundIndex);
125           Вызывает ActiveSetQueue.Update(*FoundIndex, CurPriority - 1.0f)
```

<a id="sym-1436252"></a>

## UE::Geometry::TMarchingPixelInfill::ApplyInfill

Source/Runtime/GeometryCore/Public/Image/ImageInfilling.h, строка 139 · function

```
void UE::Geometry::TMarchingPixelInfill::ApplyInfill(TImageBuilder<OtherPixelType> & Image,TFunctionRef<OtherPixelType (OtherPixelType SumOfNbrValues,int NbrCount)> NormalizeFunc) const
```

AST · строки 139–167

```
143 Объявляет — int32 InfillPixels = InfillSequence[0];
144 Объявляет — int32 i = 1;
145 Цикл — for (int32 pi = 0; pi < InfillPixels; ++pi)
147   Объявляет — int32 PixelCount = InfillSequence[i++];
148   Объявляет — FVector2i CenterCoords;
149   Записывает в CenterCoords.X значение InfillSequence[i++]
150   Записывает в CenterCoords.Y значение InfillSequence[i++]
151   Если (PixelCount > 1)
153     Объявляет — OtherPixelType NbrSum = OtherPixelType::Zero();
154     Объявляет — int32 NbrCount = 0;
155     Цикл — for (int32 j = 1; j < PixelCount; ++j)
157       Объявляет — FVector2i NbrCoords;
158       Записывает в NbrCoords.X значение InfillSequence[i++]
159       Записывает в NbrCoords.Y значение InfillSequence[i++]
160       Обновляет NbrSum операцией += с Image.GetPixel(NbrCoords)
161       Операция — NbrCount++
163     Объявляет — OtherPixelType InfillValue = NormalizeFunc(NbrSum, NbrCount);
164     Вызывает Image.SetPixel(CenterCoords, InfillValue)
```

<a id="sym-1436253"></a>

## UE::Geometry::TMarchingPixelInfill::ApplyInfill

Source/Runtime/GeometryCore/Public/Image/ImageInfilling.h, строка 174 · function

```
void UE::Geometry::TMarchingPixelInfill::ApplyInfill(TImageBuilder<PixelType> & Image,TFunctionRef<PixelType (PixelType SumOfNbrValues,int NbrCount)> NormalizeFunc) const
```

AST · строки 174–179

```
178 Вызывает ApplyInfill<PixelType>(Image, NormalizeFunc)
```

<a id="sym-1436254"></a>

## UE::Geometry::FImageOccupancyMap::Initialize

Source/Runtime/GeometryCore/Public/Image/ImageOccupancyMap.h, строка 98 · function

```
void UE::Geometry::FImageOccupancyMap::Initialize(FImageDimensions DimensionsIn,int32 SamplesPerPixel=1)
```

AST · строки 98–104

```
100 Вызывает check(DimensionsIn.IsSquare())
101 Записывает в Dimensions значение DimensionsIn
102 Записывает в Tile значение FImageTile(FVector2i(0,0), FVector2i(Dimensions.GetWidth(), Dimensions.GetHeight()))
103 Вызывает InitializePixelSampler(SamplesPerPixel)
```

<a id="sym-1436255"></a>

## UE::Geometry::FImageOccupancyMap::Initialize

Source/Runtime/GeometryCore/Public/Image/ImageOccupancyMap.h, строка 106 · function

```
void UE::Geometry::FImageOccupancyMap::Initialize(FImageDimensions DimensionsIn,const FImageTile & TileIn,int32 SamplesPerPixel=1)
```

AST · строки 106–112

```
108 Вызывает check(DimensionsIn.IsSquare())
109 Записывает в Dimensions значение DimensionsIn
110 Записывает в Tile значение TileIn
111 Вызывает InitializePixelSampler(SamplesPerPixel)
```

<a id="sym-1436256"></a>

## UE::Geometry::FImageOccupancyMap::IsInterior

Source/Runtime/GeometryCore/Public/Image/ImageOccupancyMap.h, строка 117 · function

```
bool UE::Geometry::FImageOccupancyMap::IsInterior(int64 LinearIndex) const
```

AST · строки 117–120

```
119 Возвращает TexelType[LinearIndex] == InteriorTexel
```

<a id="sym-1436257"></a>

## UE::Geometry::FImageOccupancyMap::TexelNumSamples

Source/Runtime/GeometryCore/Public/Image/ImageOccupancyMap.h, строка 123 · function

```
int32 UE::Geometry::FImageOccupancyMap::TexelNumSamples(int64 LinearIndex) const
```

Возвращает результат индексирования TexelInteriorSamples значением LinearIndex. Проверка допустимости индекса внутри оператора [] зависит от типа TexelInteriorSamples.

AST · строки 123–126

```
125 Возвращает TexelInteriorSamples[LinearIndex]
```

<a id="sym-1436258"></a>

## UE::Geometry::FImageOccupancyMap::__anonb7778db80102

Source/Runtime/GeometryCore/Public/Image/ImageOccupancyMap.h, строка 137 · function

```
UE::Geometry::FImageOccupancyMap::__anonb7778db80102(int32 TriangleID)
```

Лямбда AST · строки 137–137

```
137 Захват лямбды — []
137 Возвращает TriangleID
```

<a id="sym-1436259"></a>

## UE::Geometry::FImageOccupancyMap::ClassifySamplesFromUVSpaceMesh

Source/Runtime/GeometryCore/Public/Image/ImageOccupancyMap.h, строка 135 · function

```
bool UE::Geometry::FImageOccupancyMap::ClassifySamplesFromUVSpaceMesh(const MeshType & UVSpaceMesh,GetTriangleIDFuncType GetTriangleIDFunc=[](int32 TriangleID){},const TArray<int32> * UVSpaceMeshTriCharts=nullptr)
```

AST · строки 135–145

```
140 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FImageOccupancyMap::ClassifySamples_NoSpatial)
143 Объявляет — TMeshAABBTree3<MeshType> UVSpaceMeshSpatial(&UVSpaceMesh, true);
144 Возвращает ClassifySamplesFromUVSpaceMesh(UVSpaceMesh, UVSpaceMeshSpatial, GetTriangleIDFunc, UVSpaceMeshTriCharts)
```

<a id="sym-1436260"></a>

## UE::Geometry::FImageOccupancyMap::__anonb7778db80202

Source/Runtime/GeometryCore/Public/Image/ImageOccupancyMap.h, строка 151 · function

```
UE::Geometry::FImageOccupancyMap::__anonb7778db80202(int32 TriangleID)
```

Лямбда AST · строки 151–151

```
151 Захват лямбды — []
151 Возвращает TriangleID
```

<a id="sym-1436261"></a>

## UE::Geometry::FImageOccupancyMap::ClassifySamplesFromUVSpaceMesh

Source/Runtime/GeometryCore/Public/Image/ImageOccupancyMap.h, строка 148 · function

```
bool UE::Geometry::FImageOccupancyMap::ClassifySamplesFromUVSpaceMesh(const MeshType & UVSpaceMesh,const TMeshAABBTree3<MeshType> & UVSpaceMeshSpatial,GetTriangleIDFuncType GetTriangleIDFunc=[](int32 TriangleID){},const TArray<int32> * UVSpaceMeshTriCharts=nullptr)
```

AST · строки 148–243

```
154 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FImageOccupancyMap::ClassifySamples)
156 Объявляет — const int64 LinearImageSize = Tile.Num();
157 Вызывает TexelInteriorSamples.Init(0, LinearImageSize)
158 Вызывает TexelQueryUVChart.Init(IndexConstants::InvalidID, LinearImageSize)
160 Объявляет — const int64 LinearSampleSize = Tile.Num() * PixelSampler.Num();
161 Вызывает TexelType.Init(EmptyTexel, LinearSampleSize)
162 Вызывает TexelQueryUV.Init(FVector2f::Zero(), LinearSampleSize)
163 Вызывает TexelQueryTriangle.Init(IndexConstants::InvalidID, LinearSampleSize)
165 Объявляет — const FVector2d TexelSize = Dimensions.GetTexelSize();
166 Объявляет — const double TexelDiag = TexelSize.Length();
168 Объявляет — IMeshSpatial::FQueryOptions QueryOptions;
169 Записывает в QueryOptions.MaxDistance значение (double)GutterSize * TexelDiag
171 Объявляет — const int32 NumUVSpaceMeshTriCharts = UVSpaceMeshTriCharts ? UVSpaceMeshTriCharts->Num() : 0;
174 Вызывает ParallelFor(Tile.GetHeight(), [this, &UVSpaceMesh, &GetTriangleIDFunc, &UVSpaceMeshSpatial, TexelDiag, &QueryOptions, &TexelSize, UVSpaceMeshTriCharts, NumUVSpaceMeshTriCharts] (int32 ImgY) { for (int32 ImgX = 0; ImgX < Tile.GetWidth(); ++ImgX) { const FVector2i SourceCoords = Tile.GetSourceCoords(ImgX, ImgY); const int64 SourceTexelLinearIdx = Dimensions.GetIndex(SourceCoords.X, SourceCoords.Y); const int64 TexelLinearIdx = Tile.GetIndex(ImgX, ImgY); const FVector2d SourceTexelCenterUV = Dimensions.GetTexelUV(SourceTexelLinearIdx); for (int32 Sample = 0; Sample < PixelSampler.Num(); ++Sample) { const int64 SampleLinearIdx = TexelLinearIdx * PixelSampler.Num() + Sample; const FVector2d SampleUV = PixelSampler.Sample(Sample); const FVector2d UVPoint = SourceTexelCenterUV - 0.5 * TexelSize + SampleUV * TexelSize; const FVector3d UVPoint3d(UVPoint.X, UVPoint.Y, 0); double NearDistSqr; const int32 NearestTriID = UVSpaceMeshSpatial.FindNearestTriangle(UVPoint3d, NearDistSqr, QueryOptions); if (NearestTriID >= 0) { FVector3d A, B, C; UVSpaceMesh.GetTriVertices(NearestTriID, A, B, C); const FTriangle2d UVTriangle(GetXY(A), GetXY(B), GetXY(C)); const int32 TriId = GetTriangleIDFunc(NearestTriID); if (UVTriangle.IsInsideOrOn(UVPoint)) { TexelType[SampleLinearIdx] = InteriorTexel; TexelQueryUV[SampleLinearIdx] = (FVector2f)UVPoint; TexelQueryTriangle[SampleLinearIdx] = TriId; ++TexelInteriorSamples[TexelLinearIdx]; } else if (NearDistSqr < TexelDiag * TexelDiag) { const FDistPoint3Triangle3d DistQuery = TMeshQueries<MeshType>::TriangleDistance(UVSpaceMesh, NearestTriID, UVPoint3d); FVector2d NearestUV = GetXY(DistQuery.ClosestTrianglePoint); // nudge point into triangle to improve numerical behavior of things like barycentric coord calculation // TODO Hmm this nudging could invalidate TriId? Maybe users should do it explicitly and then deal with/ignore this problem themselves NearestUV += (10.0 * FMathf::ZeroTolerance) * Normalized(NearestUV - UVPoint); // TODO Use BorderTexel here, and we should probably enable those TexelType[SampleLinearIdx] = InteriorTexel; TexelQueryUV[SampleLinearIdx] = (FVector2f)NearestUV; TexelQueryTriangle[SampleLinearIdx] = TriId; ++TexelInteriorSamples[TexelLinearIdx]; } else { TexelType[SampleLinearIdx] = GutterTexel; const FDistPoint3Triangle3d DistQuery = TMeshQueries<MeshType>::TriangleDistance(UVSpaceMesh, NearestTriID, UVPoint3d); const FVector2d NearestUV = GetXY(DistQuery.ClosestTrianglePoint); TexelQueryUV[SampleLinearIdx] = (FVector2f)NearestUV; TexelQueryTriangle[SampleLinearIdx] = TriId; } if (TriId < NumUVSpaceMeshTriCharts && TexelQueryUVChart[TexelLinearIdx] == IndexConstants::InvalidID) { TexelQueryUVChart[TexelLinearIdx] = (*UVSpaceMeshTriCharts)[TriId]; } } } // end Sample loop } // end scanline loop }, !bParallel ? EParallelForFlags::ForceSingleThread : EParallelForFlags::None)
242 Возвращает true
```

<a id="sym-1436262"></a>

## UE::Geometry::FImageOccupancyMap::ClassifySamplesFromUVSpaceMesh::__anonb7778db80302

Source/Runtime/GeometryCore/Public/Image/ImageOccupancyMap.h, строка 177 · function

```
UE::Geometry::FImageOccupancyMap::ClassifySamplesFromUVSpaceMesh::__anonb7778db80302(int32 ImgY)
```

Лямбда AST · строки 177–240

```
175 Захват лямбды — [this, &UVSpaceMesh, &GetTriangleIDFunc, &UVSpaceMeshSpatial, TexelDiag, &QueryOptions, &TexelSize, UVSpaceMeshTriCharts, NumUVSpaceMeshTriCharts]
178 Цикл — for (int32 ImgX = 0; ImgX < Tile.GetWidth(); ++ImgX)
180   Объявляет — const FVector2i SourceCoords = Tile.GetSourceCoords(ImgX, ImgY);
181   Объявляет — const int64 SourceTexelLinearIdx = Dimensions.GetIndex(SourceCoords.X, SourceCoords.Y);
182   Объявляет — const int64 TexelLinearIdx = Tile.GetIndex(ImgX, ImgY);
183   Объявляет — const FVector2d SourceTexelCenterUV = Dimensions.GetTexelUV(SourceTexelLinearIdx);
185   Цикл — for (int32 Sample = 0; Sample < PixelSampler.Num(); ++Sample)
187     Объявляет — const int64 SampleLinearIdx = TexelLinearIdx * PixelSampler.Num() + Sample;
188     Объявляет — const FVector2d SampleUV = PixelSampler.Sample(Sample);
189     Объявляет — const FVector2d UVPoint = SourceTexelCenterUV - 0.5 * TexelSize + SampleUV * TexelSize;
190     Объявляет — const FVector3d UVPoint3d(UVPoint.X, UVPoint.Y, 0);
192     Объявляет — double NearDistSqr;
193     Объявляет — const int32 NearestTriID = UVSpaceMeshSpatial.FindNearestTriangle(UVPoint3d, NearDistSqr, QueryOptions);
194     Если (NearestTriID >= 0)
196       Объявляет — FVector3d A, B, C;
197       Вызывает UVSpaceMesh.GetTriVertices(NearestTriID, A, B, C)
198       Объявляет — const FTriangle2d UVTriangle(GetXY(A), GetXY(B), GetXY(C));
200       Объявляет — const int32 TriId = GetTriangleIDFunc(NearestTriID);
201       Если (UVTriangle.IsInsideOrOn(UVPoint))
203         Записывает в TexelType[SampleLinearIdx] значение InteriorTexel
204         Записывает в TexelQueryUV[SampleLinearIdx] значение (FVector2f)UVPoint
205         Записывает в TexelQueryTriangle[SampleLinearIdx] значение TriId
206         Операция — ++TexelInteriorSamples[TexelLinearIdx]
208       Иначе
208         Если (NearDistSqr < TexelDiag * TexelDiag)
210           Объявляет — const FDistPoint3Triangle3d DistQuery = TMeshQueries<MeshType>::TriangleDistance(UVSpaceMesh, NearestTriID, UVPoint3d);
211           Объявляет — FVector2d NearestUV = GetXY(DistQuery.ClosestTrianglePoint);
215           Обновляет NearestUV операцией += с (10.0 * FMathf::ZeroTolerance) * Normalized(NearestUV - UVPoint)
218           Записывает в TexelType[SampleLinearIdx] значение InteriorTexel
219           Записывает в TexelQueryUV[SampleLinearIdx] значение (FVector2f)NearestUV
220           Записывает в TexelQueryTriangle[SampleLinearIdx] значение TriId
221           Операция — ++TexelInteriorSamples[TexelLinearIdx]
223         Иначе
225           Записывает в TexelType[SampleLinearIdx] значение GutterTexel
226           Объявляет — const FDistPoint3Triangle3d DistQuery = TMeshQueries<MeshType>::TriangleDistance(UVSpaceMesh, NearestTriID, UVPoint3d);
227           Объявляет — const FVector2d NearestUV = GetXY(DistQuery.ClosestTrianglePoint);
229           Записывает в TexelQueryUV[SampleLinearIdx] значение (FVector2f)NearestUV
230           Записывает в TexelQueryTriangle[SampleLinearIdx] значение TriId
233       Если (TriId < NumUVSpaceMeshTriCharts && TexelQueryUVChart[TexelLinearIdx] == IndexConstants::InvalidID)
235         Записывает в TexelQueryUVChart[TexelLinearIdx] значение (*UVSpaceMeshTriCharts)[TriId]
```

<a id="sym-1436263"></a>

## UE::Geometry::FImageOccupancyMap::ComputeGutterTexelsFromGutterSamples

Source/Runtime/GeometryCore/Public/Image/ImageOccupancyMap.h, строка 245 · function

```
bool UE::Geometry::FImageOccupancyMap::ComputeGutterTexelsFromGutterSamples()
```

AST · строки 245–311

```
247 Объявляет — TAtomic<int64> TotalGutterCounter = 0;
248 Объявляет — TArray< TArray64<TTuple<int64, int64>> > GutterTexelsPerScanline;
249 Вызывает GutterTexelsPerScanline.SetNum(Tile.GetHeight())
251 Вызывает ParallelFor(Tile.GetHeight(), [this, &TotalGutterCounter, &GutterTexelsPerScanline] (int32 ImgY) { for (int32 ImgX = 0; ImgX < Tile.GetWidth(); ++ImgX) { const FVector2i SourceCoords = Tile.GetSourceCoords(ImgX, ImgY); const int64 SourceTexelLinearIdx = Dimensions.GetIndex(SourceCoords.X, SourceCoords.Y); const int64 TexelLinearIdx = Tile.GetIndex(ImgX, ImgY); const TTuple<int64, int64> InvalidGutterNearestTexel(-1, -1); // With multiple samples, a texel may contain multiple gutter samples. // Since we copy nearest interior texel over top our gutter texels, we // should only consider a texel a gutter texel iff all samples in a // texel are gutter texels. TTuple<int64, int64> GutterNearestTexel = InvalidGutterNearestTexel; for (int32 Sample = 0; Sample < PixelSampler.Num(); ++Sample) { const int64 SampleLinearIdx = TexelLinearIdx * PixelSampler.Num() + Sample; if (TexelType[SampleLinearIdx] == InteriorTexel) { GutterNearestTexel = InvalidGutterNearestTexel; break; } if (TexelType[SampleLinearIdx] == GutterTexel) { const FVector2d NearestUV = (FVector2d)TexelQueryUV[SampleLinearIdx]; const FVector2i NearestCoords = Dimensions.UVToCoords(NearestUV); // To avoid artifacts with mipmapping the gutter texels store the nearest // interior texel and a post pass copies those nearest interior texel values // to each gutter pixel. // // TODO There can be interior texels closer to the gutter the texel than the one we find here. // Search :NearestInteriorGutterTexel for a related problem in the MeshMapBaker. // const int64 NearestLinearIdx = Dimensions.GetIndex(NearestCoords); GutterNearestTexel = TTuple<int64, int64>(SourceTexelLinearIdx, NearestLinearIdx); } } // end Sample loop if (GutterNearestTexel != InvalidGutterNearestTexel) { GutterTexelsPerScanline[ImgY].Add(GutterNearestTexel); } } // end scanline loop TotalGutterCounter += GutterTexelsPerScanline[ImgY].Num(); }, !bParallel ? EParallelForFlags::ForceSingleThread : EParallelForFlags::None)
304 Вызывает GutterTexels.Reserve(TotalGutterCounter)
305 Перебор — for (const TArray64<TTuple<int64, int64>>& LineGutterTexels : GutterTexelsPerScanline)
307   Вызывает GutterTexels.Append(LineGutterTexels)
310 Возвращает true
```

<a id="sym-1436264"></a>

## UE::Geometry::FImageOccupancyMap::ComputeGutterTexelsFromGutterSamples::__anonb7778db80402

Source/Runtime/GeometryCore/Public/Image/ImageOccupancyMap.h, строка 253 · function

```
UE::Geometry::FImageOccupancyMap::ComputeGutterTexelsFromGutterSamples::__anonb7778db80402(int32 ImgY)
```

Лямбда AST · строки 253–301

```
251 Захват лямбды — [this, &TotalGutterCounter, &GutterTexelsPerScanline]
254 Цикл — for (int32 ImgX = 0; ImgX < Tile.GetWidth(); ++ImgX)
256   Объявляет — const FVector2i SourceCoords = Tile.GetSourceCoords(ImgX, ImgY);
257   Объявляет — const int64 SourceTexelLinearIdx = Dimensions.GetIndex(SourceCoords.X, SourceCoords.Y);
258   Объявляет — const int64 TexelLinearIdx = Tile.GetIndex(ImgX, ImgY);
259   Объявляет — const TTuple<int64, int64> InvalidGutterNearestTexel(-1, -1);
265   Объявляет — TTuple<int64, int64> GutterNearestTexel = InvalidGutterNearestTexel;
266   Цикл — for (int32 Sample = 0; Sample < PixelSampler.Num(); ++Sample)
268     Объявляет — const int64 SampleLinearIdx = TexelLinearIdx * PixelSampler.Num() + Sample;
270     Если (TexelType[SampleLinearIdx] == InteriorTexel)
272       Записывает в GutterNearestTexel значение InvalidGutterNearestTexel
273       Выходит из ближайшего цикла или switch — break;
276     Если (TexelType[SampleLinearIdx] == GutterTexel)
278       Объявляет — const FVector2d NearestUV = (FVector2d)TexelQueryUV[SampleLinearIdx];
279       Объявляет — const FVector2i NearestCoords = Dimensions.UVToCoords(NearestUV);
288       Объявляет — const int64 NearestLinearIdx = Dimensions.GetIndex(NearestCoords);
289       Записывает в GutterNearestTexel значение TTuple<int64, int64>(SourceTexelLinearIdx, NearestLinearIdx)
293   Если (GutterNearestTexel != InvalidGutterNearestTexel)
295     Вызывает GutterTexelsPerScanline[ImgY].Add(GutterNearestTexel)
299 Обновляет TotalGutterCounter операцией += с GutterTexelsPerScanline[ImgY].Num()
```

<a id="sym-1436265"></a>

## UE::Geometry::FImageOccupancyMap::__anonb7778db80502

Source/Runtime/GeometryCore/Public/Image/ImageOccupancyMap.h, строка 325 · function

```
UE::Geometry::FImageOccupancyMap::__anonb7778db80502(int32 TriangleID)
```

Лямбда AST · строки 325–325

```
325 Захват лямбды — []
325 Возвращает TriangleID
```

<a id="sym-1436266"></a>

## UE::Geometry::FImageOccupancyMap::ComputeFromUVSpaceMesh

Source/Runtime/GeometryCore/Public/Image/ImageOccupancyMap.h, строка 323 · function

```
bool UE::Geometry::FImageOccupancyMap::ComputeFromUVSpaceMesh(const MeshType & UVSpaceMesh,GetTriangleIDFuncType GetTriangleIDFunc=[](int32 TriangleID){},const TArray<int32> * UVSpaceMeshTriCharts=nullptr)
```

AST · строки 323–333

```
328 Вызывает ClassifySamplesFromUVSpaceMesh(UVSpaceMesh, GetTriangleIDFunc, UVSpaceMeshTriCharts)
330 Вызывает ComputeGutterTexelsFromGutterSamples()
332 Возвращает true
```

<a id="sym-1436267"></a>

## UE::Geometry::FImageOccupancyMap::ParallelProcessingPass

Source/Runtime/GeometryCore/Public/Image/ImageOccupancyMap.h, строка 339 · function

```
void UE::Geometry::FImageOccupancyMap::ParallelProcessingPass(TFunctionRef<TexelValueType (int64 LinearIdx)> BeginTexel,TFunctionRef<void (int64 LinearIdx,float Weight,TexelValueType &)> AccumulateTexel,TFunctionRef<void (int64 LinearIdx,float Weight,TexelValueType &)> CompleteTexel,TFunctionRef<void (int64 LinearIdx,TexelValueType &)> WriteTexel,TFunctionRef<float (const FVector2i & TexelOffset)> WeightFunction,int32 FilterWidth,TArray<TexelValueType> & PassBuffer) const
```

AST · строки 339–405

```
349 Объявляет — int64 N = Dimensions.Num();
350 Вызывает checkSlow(N <= TMathUtilConstants<int32>::MaxReal)
351 Объявляет — int32 N32 = int32(N);
352 Вызывает PassBuffer.SetNum( N32 )
354 Вызывает ParallelFor(Dimensions.GetHeight(), [this, &BeginTexel, & AccumulateTexel, &CompleteTexel, &WeightFunction, FilterWidth, &PassBuffer] (int32 ImgY) { for (int32 ImgX = 0; ImgX < Dimensions.GetWidth(); ++ImgX) { int32 LinearIdx = (int32)Dimensions.GetIndex(ImgX, ImgY); if (TexelType[LinearIdx] != EmptyTexel) { TexelValueType AccumValue = BeginTexel(LinearIdx); float WeightSum = 0; FVector2i Coords(ImgX, ImgY); FVector2i MaxNbr = Coords + FVector2i(FilterWidth, FilterWidth); Dimensions.Clamp(MaxNbr); FVector2i MinNbr = Coords - FVector2i(FilterWidth, FilterWidth); Dimensions.Clamp(MinNbr); for (int32 Y = MinNbr.Y; Y <= MaxNbr.Y; ++Y) { for (int32 X = MinNbr.X; X <= MaxNbr.X; ++X) { FVector2i NbrCoords(X, Y); if (Dimensions.IsValidCoords(NbrCoords)) { FVector2i Offset = NbrCoords - Coords; int64 LinearNbrIndex = Dimensions.GetIndex(NbrCoords); if (TexelType[LinearNbrIndex] != EmptyTexel) { float NbrWeight = WeightFunction(Offset); AccumulateTexel(LinearNbrIndex, NbrWeight, AccumValue); WeightSum += NbrWeight; } } } } CompleteTexel(LinearIdx, WeightSum, AccumValue); PassBuffer[LinearIdx] = AccumValue; } } })
398 Цикл — for (int32 k = 0; k < N32; ++k)
400   Если (TexelType[k] != EmptyTexel)
402     Вызывает WriteTexel(k, PassBuffer[k])
```

<a id="sym-1436268"></a>

## UE::Geometry::FImageOccupancyMap::ParallelProcessingPass::__anonb7778db80602

Source/Runtime/GeometryCore/Public/Image/ImageOccupancyMap.h, строка 357 · function

```
UE::Geometry::FImageOccupancyMap::ParallelProcessingPass::__anonb7778db80602(int32 ImgY)
```

Лямбда AST · строки 357–395

```
355 Захват лямбды — [this, &BeginTexel, & AccumulateTexel, &CompleteTexel, &WeightFunction, FilterWidth, &PassBuffer]
358 Цикл — for (int32 ImgX = 0; ImgX < Dimensions.GetWidth(); ++ImgX)
360   Объявляет — int32 LinearIdx = (int32)Dimensions.GetIndex(ImgX, ImgY);
361   Если (TexelType[LinearIdx] != EmptyTexel)
363     Объявляет — TexelValueType AccumValue = BeginTexel(LinearIdx);
364     Объявляет — float WeightSum = 0;
366     Объявляет — FVector2i Coords(ImgX, ImgY);
367     Объявляет — FVector2i MaxNbr = Coords + FVector2i(FilterWidth, FilterWidth);
368     Вызывает Dimensions.Clamp(MaxNbr)
369     Объявляет — FVector2i MinNbr = Coords - FVector2i(FilterWidth, FilterWidth);
370     Вызывает Dimensions.Clamp(MinNbr)
372     Цикл — for (int32 Y = MinNbr.Y; Y <= MaxNbr.Y; ++Y)
374       Цикл — for (int32 X = MinNbr.X; X <= MaxNbr.X; ++X)
376         Объявляет — FVector2i NbrCoords(X, Y);
377         Если (Dimensions.IsValidCoords(NbrCoords))
379           Объявляет — FVector2i Offset = NbrCoords - Coords;
380           Объявляет — int64 LinearNbrIndex = Dimensions.GetIndex(NbrCoords);
381           Если (TexelType[LinearNbrIndex] != EmptyTexel)
383             Объявляет — float NbrWeight = WeightFunction(Offset);
384             Вызывает AccumulateTexel(LinearNbrIndex, NbrWeight, AccumValue)
385             Обновляет WeightSum операцией += с NbrWeight
391     Вызывает CompleteTexel(LinearIdx, WeightSum, AccumValue)
392     Записывает в PassBuffer[LinearIdx] значение AccumValue
```

<a id="sym-1436269"></a>

## UE::Geometry::FImageOccupancyMap::InitializePixelSampler

Source/Runtime/GeometryCore/Public/Image/ImageOccupancyMap.h, строка 412 · function

```
void UE::Geometry::FImageOccupancyMap::InitializePixelSampler(const int32 SamplesPerPixelIn)
```

AST · строки 412–417

```
414 Объявляет — const float GridDimensionFloat = SamplesPerPixelIn > 0 ? static_cast<float>(SamplesPerPixelIn) : 1.0f;
415 Объявляет — const int32 GridDimension = FMath::FloorToInt32(FMathf::Clamp(FMathf::Sqrt(GridDimensionFloat), 1.0f, GridDimensionFloat));
416 Записывает в PixelSampler значение FGridSampler(GridDimension)
```

<a id="sym-1436270"></a>

## UE::Geometry::FImageTile::FImageTile

Source/Runtime/GeometryCore/Public/Image/ImageTile.h, строка 22 · prototype

```
UE::Geometry::FImageTile::FImageTile()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1436271"></a>

## UE::Geometry::FImageTile::FImageTile

Source/Runtime/GeometryCore/Public/Image/ImageTile.h, строка 23 · function

```
UE::Geometry::FImageTile::FImageTile(const FVector2i & InStart,const FVector2i & InEnd)
```

AST · строки 23–29

```
24 Инициализирует — : Start(InStart) , End(InEnd) , Width(InEnd.X - InStart.X) , Height(InEnd.Y - InStart.Y)
28 Пустое тело функции.
```

<a id="sym-1436272"></a>

## UE::Geometry::FImageTile::GetStart

Source/Runtime/GeometryCore/Public/Image/ImageTile.h, строка 31 · function

```
FVector2i UE::Geometry::FImageTile::GetStart() const
```

AST · строки 31–34

```
33 Возвращает Start
```

<a id="sym-1436273"></a>

## UE::Geometry::FImageTile::GetEnd

Source/Runtime/GeometryCore/Public/Image/ImageTile.h, строка 36 · function

```
FVector2i UE::Geometry::FImageTile::GetEnd() const
```

AST · строки 36–39

```
38 Возвращает End
```

<a id="sym-1436274"></a>

## UE::Geometry::FImageTile::GetWidth

Source/Runtime/GeometryCore/Public/Image/ImageTile.h, строка 41 · function

```
int32 UE::Geometry::FImageTile::GetWidth() const
```

AST · строки 41–44

```
43 Возвращает Width
```

<a id="sym-1436275"></a>

## UE::Geometry::FImageTile::GetHeight

Source/Runtime/GeometryCore/Public/Image/ImageTile.h, строка 46 · function

```
int32 UE::Geometry::FImageTile::GetHeight() const
```

AST · строки 46–49

```
48 Возвращает Height
```

<a id="sym-1436276"></a>

## UE::Geometry::FImageTile::Num

Source/Runtime/GeometryCore/Public/Image/ImageTile.h, строка 51 · function

```
int64 UE::Geometry::FImageTile::Num() const
```

AST · строки 51–54

```
53 Возвращает Width * Height
```

<a id="sym-1436277"></a>

## UE::Geometry::FImageTile::GetIndex

Source/Runtime/GeometryCore/Public/Image/ImageTile.h, строка 57 · function

```
int64 UE::Geometry::FImageTile::GetIndex(const int32 X,const int32 Y) const
```

AST · строки 57–60

```
59 Возвращает Y * Width + X
```

<a id="sym-1436278"></a>

## UE::Geometry::FImageTile::GetIndex

Source/Runtime/GeometryCore/Public/Image/ImageTile.h, строка 63 · function

```
int64 UE::Geometry::FImageTile::GetIndex(const FVector2i & LocalCoords) const
```

Возвращает результат GetIndex с аргументами LocalCoords.X, LocalCoords.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает GetIndex(LocalCoords.X, LocalCoords.Y)
```

<a id="sym-1436279"></a>

## UE::Geometry::FImageTile::GetCoords

Source/Runtime/GeometryCore/Public/Image/ImageTile.h, строка 69 · function

```
FVector2i UE::Geometry::FImageTile::GetCoords(const int64 LinearIdx) const
```

AST · строки 69–72

```
71 Возвращает FVector2i((int32)(LinearIdx % Width), (int32)(LinearIdx / Width))
```

<a id="sym-1436280"></a>

## UE::Geometry::FImageTile::Contains

Source/Runtime/GeometryCore/Public/Image/ImageTile.h, строка 75 · function

```
bool UE::Geometry::FImageTile::Contains(const int32 X,const int32 Y) const
```

AST · строки 75–78

```
77 Возвращает (X >= Start.X && X < End.X && Y >= Start.Y && Y < End.Y)
```

<a id="sym-1436281"></a>

## UE::Geometry::FImageTile::GetIndexFromSourceCoords

Source/Runtime/GeometryCore/Public/Image/ImageTile.h, строка 81 · function

```
int64 UE::Geometry::FImageTile::GetIndexFromSourceCoords(const int32 X,const int32 Y) const
```

AST · строки 81–85

```
83 Вызывает checkSlow(Contains(X, Y))
84 Возвращает GetIndex(X - Start.X, Y - Start.Y)
```

<a id="sym-1436282"></a>

## UE::Geometry::FImageTile::GetIndexFromSourceCoords

Source/Runtime/GeometryCore/Public/Image/ImageTile.h, строка 88 · function

```
int64 UE::Geometry::FImageTile::GetIndexFromSourceCoords(const FVector2i & SourceCoords) const
```

Возвращает результат GetIndexFromSourceCoords с аргументами SourceCoords.X, SourceCoords.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает GetIndexFromSourceCoords(SourceCoords.X, SourceCoords.Y)
```

<a id="sym-1436283"></a>

## UE::Geometry::FImageTile::GetSourceCoords

Source/Runtime/GeometryCore/Public/Image/ImageTile.h, строка 94 · function

```
FVector2i UE::Geometry::FImageTile::GetSourceCoords(const int64 LinearIdx) const
```

AST · строки 94–97

```
96 Возвращает FVector2i(Start.X + int32(LinearIdx % Width), Start.Y + int32(LinearIdx / Width))
```

<a id="sym-1436284"></a>

## UE::Geometry::FImageTile::GetSourceCoords

Source/Runtime/GeometryCore/Public/Image/ImageTile.h, строка 100 · function

```
FVector2i UE::Geometry::FImageTile::GetSourceCoords(const int32 X,const int32 Y) const
```

Возвращает результат FVector2i с аргументами Start.X + X, Start.Y + Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает FVector2i(Start.X + X, Start.Y + Y)
```

<a id="sym-1436285"></a>

## UE::Geometry::FImageTile::GetSourceCoords

Source/Runtime/GeometryCore/Public/Image/ImageTile.h, строка 106 · function

```
FVector2i UE::Geometry::FImageTile::GetSourceCoords(const FVector2i & LocalCoords) const
```

Возвращает результат GetSourceCoords с аргументами LocalCoords.X, LocalCoords.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает GetSourceCoords(LocalCoords.X, LocalCoords.Y)
```

<a id="sym-1436286"></a>

## UE::Geometry::FImageTiling::FImageTiling

Source/Runtime/GeometryCore/Public/Image/ImageTile.h, строка 120 · function

```
UE::Geometry::FImageTiling::FImageTiling(const FImageDimensions DimensionsIn,const int32 TileWidthIn,const int32 TileHeightIn)
```

Передаёт управление SetTiling с аргументами DimensionsIn, TileWidthIn, TileHeightIn. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает SetTiling(DimensionsIn, TileWidthIn, TileHeightIn)
```

<a id="sym-1436287"></a>

## UE::Geometry::FImageTiling::SetTiling

Source/Runtime/GeometryCore/Public/Image/ImageTile.h, строка 125 · function

```
void UE::Geometry::FImageTiling::SetTiling(const FImageDimensions DimensionsIn,const int32 TileWidthIn,const int32 TileHeightIn)
```

AST · строки 125–131

```
127 Вызывает checkSlow(TileWidthIn >= 1 && TileHeightIn >= 1)
128 Записывает в Dimensions значение DimensionsIn
129 Записывает в TileWidth значение FMath::Clamp(TileWidthIn, 1, FMath::Max(1, Dimensions.GetWidth()))
130 Записывает в TileHeight значение FMath::Clamp(TileHeightIn, 1, FMath::Max(1, Dimensions.GetHeight()))
```

<a id="sym-1436288"></a>

## UE::Geometry::FImageTiling::NumTilesX

Source/Runtime/GeometryCore/Public/Image/ImageTile.h, строка 133 · function

```
int32 UE::Geometry::FImageTiling::NumTilesX() const
```

AST · строки 133–136

```
135 Возвращает Dimensions.GetWidth() / TileWidth + (Dimensions.GetWidth() % TileWidth == 0 ? 0 : 1)
```

<a id="sym-1436289"></a>

## UE::Geometry::FImageTiling::NumTilesY

Source/Runtime/GeometryCore/Public/Image/ImageTile.h, строка 138 · function

```
int32 UE::Geometry::FImageTiling::NumTilesY() const
```

AST · строки 138–141

```
140 Возвращает Dimensions.GetHeight() / TileHeight + (Dimensions.GetHeight() % TileHeight == 0 ? 0 : 1)
```

<a id="sym-1436290"></a>

## UE::Geometry::FImageTiling::Num

Source/Runtime/GeometryCore/Public/Image/ImageTile.h, строка 143 · function

```
int32 UE::Geometry::FImageTiling::Num() const
```

AST · строки 143–146

```
145 Возвращает NumTilesX() * NumTilesY()
```

<a id="sym-1436291"></a>

## UE::Geometry::FImageTiling::GetTile

Source/Runtime/GeometryCore/Public/Image/ImageTile.h, строка 149 · function

```
FImageTile UE::Geometry::FImageTiling::GetTile(const int32 LinearTileIndex,const int32 Padding=0) const
```

AST · строки 149–160

```
151 Объявляет — const int32 TilePadding = Padding < 0 ? 0 : Padding;
152 Объявляет — const FVector2i TileIndex(LinearTileIndex % NumTilesX(), LinearTileIndex / NumTilesX());
154 Объявляет — FVector2i TileStart, TileEnd;
155 Записывает в TileStart.X значение FMath::Clamp(TileIndex.X * TileWidth - TilePadding, 0, Dimensions.GetWidth())
156 Записывает в TileStart.Y значение FMath::Clamp(TileIndex.Y * TileHeight - TilePadding, 0, Dimensions.GetHeight())
157 Записывает в TileEnd.X значение FMath::Clamp((TileIndex.X + 1) * TileWidth + TilePadding, 0, Dimensions.GetWidth())
158 Записывает в TileEnd.Y значение FMath::Clamp((TileIndex.Y + 1) * TileHeight + TilePadding, 0, Dimensions.GetHeight())
159 Возвращает FImageTile(TileStart, TileEnd)
```

<a id="sym-1436292"></a>

## UE::Geometry::FSpatialPhotoParams::operator ==

Source/Runtime/GeometryCore/Public/Image/SpatialPhotoSet.h, строка 38 · function

```
bool UE::Geometry::FSpatialPhotoParams::operator ==(const FSpatialPhotoParams & Other) const
```

AST · строки 38–45

```
40 Возвращает Frame.Origin == Other.Frame.Origin && static_cast<const FVector4d>(Frame.Rotation) == static_cast<const FVector4d>(Other.Frame.Rotation) && NearPlaneDist == Other.NearPlaneDist && HorzFOVDegrees == Other.HorzFOVDegrees && Dimensions == Other.Dimensions
```

<a id="sym-1436293"></a>

## UE::Geometry::TSpatialPhotoSet::Add

Source/Runtime/GeometryCore/Public/Image/SpatialPhotoSet.h, строка 84 · function

```
void UE::Geometry::TSpatialPhotoSet::Add(TSpatialPhoto<PixelType> && Photo)
```

AST · строки 84–88

```
86 Объявляет — TSharedPtr<TSpatialPhoto<PixelType>, ESPMode::ThreadSafe> NewPhoto = MakeShared<TSpatialPhoto<PixelType>, ESPMode::ThreadSafe>(MoveTemp(Photo));
87 Вызывает Photos.Add(NewPhoto)
```

<a id="sym-1436294"></a>

## UE::Geometry::TSpatialPhotoSet::Num

Source/Runtime/GeometryCore/Public/Image/SpatialPhotoSet.h, строка 91 · function

```
int32 UE::Geometry::TSpatialPhotoSet::Num() const
```

Возвращает результат Photos.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает Photos.Num()
```

<a id="sym-1436295"></a>

## UE::Geometry::TSpatialPhotoSet::Empty

Source/Runtime/GeometryCore/Public/Image/SpatialPhotoSet.h, строка 94 · function

```
void UE::Geometry::TSpatialPhotoSet::Empty()
```

Возвращает результат Photos.Empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает Photos.Empty()
```

<a id="sym-1436296"></a>

## UE::Geometry::TSpatialPhotoSet::Get

Source/Runtime/GeometryCore/Public/Image/SpatialPhotoSet.h, строка 97 · function

```
const TSpatialPhoto<PixelType> & UE::Geometry::TSpatialPhotoSet::Get(int32 Index) const
```

Границы Ctags · строки 97–97

```
97 Возвращает *Photos[Index]
```

<a id="sym-1436297"></a>

## UE::Geometry::TSpatialPhotoSet::ComputeSample

Source/Runtime/GeometryCore/Public/Image/SpatialPhotoSet.h, строка 112 · prototype

```
PixelType UE::Geometry::TSpatialPhotoSet::ComputeSample(const FVector3d & Position,const FVector3d & Normal,TFunctionRef<bool (const FVector3d &,const FVector3d &)> VisibilityFunction,const PixelType & DefaultValue) const
```

[Разбор связанной реализации](symbols-1437.md#sym-1436302)

Комментарий исходника

```
Estimate a pixel value at the given 3D Position/Normal using the PhotoSet. 
This is effectively a reprojection process, that tries to find the "best"
pixel value in the photo set that projects onto the given Position/Normal.

A position may be visible from multiple photos, in this case the dot-product
between the view vector and normal is used to decide which photo pixel to use.

VisibilityFunction is used to determine if a 3D point is visible from the given photo point.
Generally the caller would implement some kind of raycast to do this.

@returns the best valid sample if found, or DefaultValue if no suitable sample is available
```

<a id="sym-1436298"></a>

## UE::Geometry::TSpatialPhotoSet::ComputeSample

Source/Runtime/GeometryCore/Public/Image/SpatialPhotoSet.h, строка 119 · prototype

```
PixelType UE::Geometry::TSpatialPhotoSet::ComputeSample(const int & PhotoIndex,const FVector2d & PhotoCoords,const PixelType & DefaultValue) const
```

[Разбор связанной реализации](symbols-1437.md#sym-1436303)

<a id="sym-1436299"></a>

## UE::Geometry::TSpatialPhotoSet::ComputeSampleNearest

Source/Runtime/GeometryCore/Public/Image/SpatialPhotoSet.h, строка 125 · prototype

```
PixelType UE::Geometry::TSpatialPhotoSet::ComputeSampleNearest(const int & PhotoIndex,const FVector2d & PhotoCoords,const PixelType & DefaultValue) const
```

[Разбор связанной реализации](symbols-1437.md#sym-1436304)

<a id="sym-1436300"></a>

## UE::Geometry::TSpatialPhotoSet::ComputeSampleLocation

Source/Runtime/GeometryCore/Public/Image/SpatialPhotoSet.h, строка 131 · prototype

```
bool UE::Geometry::TSpatialPhotoSet::ComputeSampleLocation(const FVector3d & Position,const FVector3d & Normal,TFunctionRef<bool (const FVector3d &,const FVector3d &)> VisibilityFunction,int & PhotoIndex,FVector2d & PhotoCoords) const
```

[Разбор связанной реализации](symbols-1437.md#sym-1436301)

<a id="sym-1436301"></a>

## UE::Geometry::TSpatialPhotoSet::ComputeSampleLocation

Source/Runtime/GeometryCore/Public/Image/SpatialPhotoSet.h, строка 147 · function

```
bool UE::Geometry::TSpatialPhotoSet::ComputeSampleLocation(const FVector3d & Position,const FVector3d & Normal,TFunctionRef<bool (const FVector3d &,const FVector3d &)> VisibilityFunction,int & PhotoIndex,FVector2d & PhotoCoords) const
```

AST · строки 147–207

```
154 Объявляет — double DotTolerance = -0.1;
156 Записывает в PhotoIndex значение IndexConstants::InvalidID
157 Записывает в PhotoCoords значение FVector2d(0., 0.)
159 Объявляет — double MinDot = 1.0;
161 Объявляет — int32 NumPhotos = Num();
162 Цикл — for (int32 Index = 0; Index < NumPhotos; ++Index)
164   Объявляет — const TSpatialPhoto<PixelType>& Photo = *Photos[Index];
165   Вызывает check(Photo.Dimensions.IsSquare())
167   Объявляет — FVector3d ViewDirection = Photo.Frame.X();
168   Объявляет — double ViewDot = ViewDirection.Dot(Normal);
169   Если (ViewDot > DotTolerance || ViewDot > MinDot)
171     Переходит к следующей итерации — continue;
174   Объявляет — FFrame3d ViewPlane = Photo.Frame;
175   Обновляет ViewPlane.Origin операцией += с Photo.NearPlaneDist * ViewDirection
177   Объявляет — double ViewPlaneWidthWorld = Photo.NearPlaneDist * FMathd::Tan(Photo.HorzFOVDegrees * 0.5 * FMathd::DegToRad);
178   Объявляет — double ViewPlaneHeightWorld = ViewPlaneWidthWorld;
180   Объявляет — FVector3d RayOrigin = Photo.Frame.Origin;
181   Объявляет — FVector3d RayDir = Normalized(Position - RayOrigin);
182   Объявляет — FVector3d HitPoint;
183   Объявляет — bool bHit = ViewPlane.RayPlaneIntersection(RayOrigin, RayDir, 0, HitPoint);
184   Если (bHit)
186     Объявляет — bool bVisible = VisibilityFunction(Position, HitPoint);
187     Если ( bVisible )
189       Объявляет — double PlaneX = (HitPoint - ViewPlane.Origin).Dot(ViewPlane.Y());
190       Объявляет — double PlaneY = (HitPoint - ViewPlane.Origin).Dot(ViewPlane.Z());
193       Объявляет — double u = PlaneX / ViewPlaneWidthWorld;
194       Объявляет — double v = -(PlaneY / ViewPlaneHeightWorld);
195       Если (FMathd::Abs(u) < 1 && FMathd::Abs(v) < 1)
197         Записывает в PhotoCoords.X значение (u/2.0 + 0.5) * (double)Photo.Dimensions.GetWidth()
198         Записывает в PhotoCoords.Y значение (v/2.0 + 0.5) * (double)Photo.Dimensions.GetHeight()
199         Записывает в PhotoIndex значение Index
200         Записывает в MinDot значение ViewDot
206 Возвращает PhotoIndex != IndexConstants::InvalidID
```

<a id="sym-1436302"></a>

## UE::Geometry::TSpatialPhotoSet::ComputeSample

Source/Runtime/GeometryCore/Public/Image/SpatialPhotoSet.h, строка 210 · function

```
PixelType UE::Geometry::TSpatialPhotoSet::ComputeSample(const FVector3d & Position,const FVector3d & Normal,TFunctionRef<bool (const FVector3d &,const FVector3d &)> VisibilityFunction,const PixelType & DefaultValue) const
```

AST · строки 210–229

```
216 Объявляет — PixelType Result = DefaultValue;
218 Объявляет — int PhotoIndex;
219 Объявляет — FVector2d PhotoCoords;
220 Если (ComputeSampleLocation(Position, Normal, VisibilityFunction, PhotoIndex, PhotoCoords))
224   Объявляет — const TSpatialPhoto<PixelType>& Photo = *Photos[PhotoIndex];
225   Записывает в Result значение Photo.Image.template BilinearSample<RealType>(PhotoCoords, DefaultValue)
228 Возвращает Result
```

<a id="sym-1436303"></a>

## UE::Geometry::TSpatialPhotoSet::ComputeSample

Source/Runtime/GeometryCore/Public/Image/SpatialPhotoSet.h, строка 232 · function

```
PixelType UE::Geometry::TSpatialPhotoSet::ComputeSample(const int & PhotoIndex,const FVector2d & PhotoCoords,const PixelType & DefaultValue) const
```

AST · строки 232–240

```
238 Объявляет — const TSpatialPhoto<PixelType>& Photo = *Photos[PhotoIndex];
239 Возвращает Photo.Image.template BilinearSample<RealType>(PhotoCoords, DefaultValue)
```

<a id="sym-1436304"></a>

## UE::Geometry::TSpatialPhotoSet::ComputeSampleNearest

Source/Runtime/GeometryCore/Public/Image/SpatialPhotoSet.h, строка 244 · function

```
PixelType UE::Geometry::TSpatialPhotoSet::ComputeSampleNearest(const int & PhotoIndex,const FVector2d & PhotoCoords,const PixelType & DefaultValue) const
```

AST · строки 244–260

```
249 Объявляет — const TSpatialPhoto<PixelType>& Photo = *Photos[PhotoIndex];
251 Объявляет — FVector2d UVCoords;
252 Записывает в UVCoords.X значение PhotoCoords.X / Photo.Image.GetDimensions().GetWidth()
253 Записывает в UVCoords.Y значение PhotoCoords.Y / Photo.Image.GetDimensions().GetHeight()
254 Если (UVCoords.X < 0. || UVCoords.X > 1. || UVCoords.Y < 0. || UVCoords.Y > 1.)
256   Возвращает DefaultValue
259 Возвращает Photo.Image.NearestSampleUV(UVCoords)
```

<a id="sym-1436305"></a>

## UE::Geometry::TImplicitBlend::~TImplicitBlend

Source/Runtime/GeometryCore/Public/Implicit/Blend.h, строка 27 · prototype

```
UE::Geometry::TImplicitBlend::~TImplicitBlend()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1436306"></a>

## UE::Geometry::TImplicitBlend::SetCellSizesAndFalloff

Source/Runtime/GeometryCore/Public/Implicit/Blend.h, строка 52 · function

```
void UE::Geometry::TImplicitBlend::SetCellSizesAndFalloff(FAxisAlignedBox3d Bounds,double BlendFalloffIn,int TargetInputVoxelCount,int TargetOutputVoxelCount)
```

AST · строки 52–57

```
54 Записывает в BlendFalloff значение BlendFalloffIn
55 Записывает в GridCellSize значение (Bounds.MaxDim() + BlendFalloff * 2.0) / double(TargetInputVoxelCount)
56 Записывает в MeshCellSize значение (Bounds.MaxDim() + BlendFalloff * 2.0) / double(TargetOutputVoxelCount)
```

<a id="sym-1436307"></a>

## UE::Geometry::TImplicitBlend::__anon1197b72f0102

Source/Runtime/GeometryCore/Public/Implicit/Blend.h, строка 61 · function

```
UE::Geometry::TImplicitBlend::__anon1197b72f0102()
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — []
62 Возвращает false
```

<a id="sym-1436308"></a>

## UE::Geometry::TImplicitBlend::Validate

Source/Runtime/GeometryCore/Public/Implicit/Blend.h, строка 78 · function

```
bool UE::Geometry::TImplicitBlend::Validate()
```

AST · строки 78–91

```
80 Объявляет — bool bHasSourcesWithBounds = Sources.Num() > 0 && Sources.Num() == SourceBounds.Num();
81 Цикл — for (int SourceIdx = 0; SourceIdx < Sources.Num(); SourceIdx++)
83   Если (Sources[SourceIdx] == nullptr)
85     Возвращает false
89 Объявляет — bool bValidParams = BlendPower > 0 && BlendFalloff > 0 && GridCellSize > 0 && MeshCellSize > 0 && FMath::IsFinite(GridCellSize) && FMath::IsFinite(MeshCellSize);
90 Возвращает bHasSourcesWithBounds && bValidParams
```

<a id="sym-1436309"></a>

## UE::Geometry::TImplicitBlend::Generate

Source/Runtime/GeometryCore/Public/Implicit/Blend.h, строка 96 · function

```
const FMeshShapeGenerator & UE::Geometry::TImplicitBlend::Generate(bool bReuseComputed=false)
```

Границы Ctags · строки 96–108

```
98 Вызывает MarchingCubes.Reset()
99 Если (!ensure(Validate()))
102   Возвращает MarchingCubes
105 Вызывает ComputeBounds()
106 Вызывает GenerateBlendAnalytic(bReuseComputed)
107 Возвращает MarchingCubes
```

<a id="sym-1436310"></a>

## UE::Geometry::TImplicitBlend::ComputeBounds

Source/Runtime/GeometryCore/Public/Implicit/Blend.h, строка 112 · function

```
void UE::Geometry::TImplicitBlend::ComputeBounds()
```

AST · строки 112–119

```
114 Записывает в CombinedBounds значение FAxisAlignedBox3d::Empty()
115 Перебор — for (FAxisAlignedBox3d Box : SourceBounds)
117   Вызывает CombinedBounds.Contain(Box)
```

<a id="sym-1436311"></a>

## UE::Geometry::TImplicitBlend::ComputeSpatials

Source/Runtime/GeometryCore/Public/Implicit/Blend.h, строка 121 · function

```
void UE::Geometry::TImplicitBlend::ComputeSpatials(bool bReuseComputed)
```

AST · строки 121–132

```
123 Вызывает ComputedSpatials.SetNum(Sources.Num())
124 Вызывает ParallelFor(Sources.Num(), [this, bReuseComputed](int SourceIdx) { if (!bReuseComputed || ComputedSpatials[SourceIdx].GetMesh() != Sources[SourceIdx] || !ComputedSpatials[SourceIdx].IsValid(false)) { ComputedSpatials[SourceIdx].SetMesh(Sources[SourceIdx], true); } } )
```

<a id="sym-1436312"></a>

## UE::Geometry::TImplicitBlend::ComputeSpatials::__anon1197b72f0202

Source/Runtime/GeometryCore/Public/Implicit/Blend.h, строка 125 · function

```
UE::Geometry::TImplicitBlend::ComputeSpatials::__anon1197b72f0202(int SourceIdx)
```

Лямбда AST · строки 125–130

```
124 Захват лямбды — [this, bReuseComputed]
126 Если (!bReuseComputed || ComputedSpatials[SourceIdx].GetMesh() != Sources[SourceIdx] || !ComputedSpatials[SourceIdx].IsValid(false))
128   Вызывает ComputedSpatials[SourceIdx].SetMesh(Sources[SourceIdx], true)
```

<a id="sym-1436313"></a>

## UE::Geometry::TImplicitBlend::ComputeLazySDFs

Source/Runtime/GeometryCore/Public/Implicit/Blend.h, строка 134 · function

```
void UE::Geometry::TImplicitBlend::ComputeLazySDFs(bool bReuseComputed)
```

AST · строки 134–171

```
136 Вызывает ComputeSpatials(bReuseComputed)
138 Если (!bReuseComputed || ComputedSDFs.Num() != Sources.Num())
140   Вызывает ComputedSDFs.Reserve(Sources.Num())
141   Вызывает SDFMaxDistances.Reserve(Sources.Num())
142   Цикл — for (int i = 0; i < Sources.Num(); i++)
144     Вызывает ComputedSDFs.Emplace(Sources[i], GridCellSize, &ComputedSpatials[i], false)
145     Вызывает SDFMaxDistances.Add(0.0)
149 Объявляет — double NeedDistance = BlendFalloff;
150 Вызывает ParallelFor(Sources.Num(), [this, bReuseComputed, NeedDistance](int SourceIdx) { // previously computed sdf has signs computed out to (at least) the required distance, no need to recompute if (bReuseComputed && NeedDistance <= SDFMaxDistances[SourceIdx]) { return; } // TODO: if we do have a previously computed sdf, and want to reuse computed, but need more distance // we could expand the sdf here instead of throwing it out and fully recomputing. float UseMaxOffset = (float)BlendFalloff; ComputedSDFs[SourceIdx].MaxOffsetDistance = UseMaxOffset; ComputedSDFs[SourceIdx].CellSize = GridCellSize; ComputedSDFs[SourceIdx].CancelF = CancelF; ComputedSDFs[SourceIdx].Initialize(); SDFMaxDistances[SourceIdx] = UseMaxOffset; })
```

<a id="sym-1436314"></a>

## UE::Geometry::TImplicitBlend::ComputeLazySDFs::__anon1197b72f0302

Source/Runtime/GeometryCore/Public/Implicit/Blend.h, строка 151 · function

```
UE::Geometry::TImplicitBlend::ComputeLazySDFs::__anon1197b72f0302(int SourceIdx)
```

Лямбда AST · строки 151–170

```
150 Захват лямбды — [this, bReuseComputed, NeedDistance]
153 Если (bReuseComputed && NeedDistance <= SDFMaxDistances[SourceIdx])
155   Завершает вызов без значения
161 Объявляет — float UseMaxOffset = (float)BlendFalloff;
163 Записывает в ComputedSDFs[SourceIdx].MaxOffsetDistance значение UseMaxOffset
164 Записывает в ComputedSDFs[SourceIdx].CellSize значение GridCellSize
166 Записывает в ComputedSDFs[SourceIdx].CancelF значение CancelF
167 Вызывает ComputedSDFs[SourceIdx].Initialize()
169 Записывает в SDFMaxDistances[SourceIdx] значение UseMaxOffset
```

<a id="sym-1436315"></a>

## UE::Geometry::TImplicitBlend::GenerateBlendAnalytic

Source/Runtime/GeometryCore/Public/Implicit/Blend.h, строка 173 · function

```
void UE::Geometry::TImplicitBlend::GenerateBlendAnalytic(bool bReuseComputed)
```

AST · строки 173–254

```
175 Если (CancelF())
177   Завершает вызов без значения
180 Вызывает ComputeSpatials(bReuseComputed)
182 Если (CancelF())
184   Завершает вызов без значения
187 Вызывает ComputeLazySDFs(bReuseComputed)
189 Если (CancelF())
191   Завершает вызов без значения
194 Объявляет — TSkeletalRicciNaryBlend3<TDistanceFieldToSkeletalField<TTriLinearGridInterpolant<TCachingMeshSDF<TriangleMeshType>>, double>, double> Blend;
195 Записывает в Blend.BlendPower значение BlendPower
196 Записывает в Blend.bSubtract значение bSubtract
197 Вызывает Blend.Children.Reserve(Sources.Num())
198 Объявляет — TArray<TTriLinearGridInterpolant<TCachingMeshSDF<TriangleMeshType>>> Interpolants;
198 Вызывает Interpolants.Reserve(Sources.Num())
199 Объявляет — TArray<TDistanceFieldToSkeletalField<TTriLinearGridInterpolant<TCachingMeshSDF<TriangleMeshType>>, double>> SkeletalFields;
199 Вызывает SkeletalFields.Reserve(Sources.Num())
200 Цикл — for (int SourceIdx = 0; SourceIdx < Sources.Num(); SourceIdx++)
202   Вызывает Interpolants.Add(ComputedSDFs[SourceIdx].MakeInterpolant())
203   Вызывает SkeletalFields.Emplace(&Interpolants[SourceIdx], BlendFalloff)
204   Вызывает Blend.Children.Add(&SkeletalFields[SourceIdx])
207 Записывает в MarchingCubes.CancelF значение CancelF
209 Записывает в MarchingCubes.CubeSize значение MeshCellSize
211 Записывает в MarchingCubes.IsoValue значение TDistanceFieldToSkeletalField<TBoundedImplicitFunction3<double>, double>::ZeroIsocontour
212 Записывает в MarchingCubes.Bounds значение CombinedBounds
213 Вызывает MarchingCubes.Bounds.Expand(BlendFalloff)
214 Записывает в MarchingCubes.RootMode значение ERootfindingModes::LerpSteps
215 Записывает в MarchingCubes.RootModeSteps значение 3
217 Если (CancelF())
219   Завершает вызов без значения
222 Объявляет — TArray<FVector3d> Seeds;
223 Перебор — for (const TriangleMeshType* Source : Sources)
225   Цикл — for (int VID = 0; VID < Source->MaxVertexID(); VID++)
227     Если (!Source->IsVertex(VID))
229       Переходит к следующей итерации — continue;
232     Объявляет — FVector3d Seed = Source->GetVertex(VID);
234     Если (MarchingCubes.Bounds.Contains(Seed))
236       Вызывает Seeds.Add(Seed)
241 Записывает в MarchingCubes.Implicit значение [&Blend](const FVector3d& Pt) {return Blend.Value(Pt);}
243 Вызывает MarchingCubes.GenerateContinuation(Seeds)
245 Если (Seeds.Num() > 0 && MarchingCubes.Triangles.Num() == 0)
248   Вызывает MarchingCubes.Generate()
253 Записывает в MarchingCubes.Implicit значение nullptr
```

<a id="sym-1436316"></a>

## UE::Geometry::TImplicitBlend::GenerateBlendAnalytic::__anon1197b72f0402

Source/Runtime/GeometryCore/Public/Implicit/Blend.h, строка 241 · function

```
UE::Geometry::TImplicitBlend::GenerateBlendAnalytic::__anon1197b72f0402(const FVector3d& Pt)
```

Лямбда AST · строки 241–241

```
241 Захват лямбды — [&Blend]
241 Возвращает Blend.Value(Pt)
```

<a id="sym-1436317"></a>

## UE::Geometry::TCachingMeshSDF::__anone0dfc2410102

Source/Runtime/GeometryCore/Public/Implicit/CachingMeshSDF.h, строка 81 · function

```
UE::Geometry::TCachingMeshSDF::__anone0dfc2410102()
```

Лямбда AST · строки 81–81

```
81 Захват лямбды — []
81 Возвращает false
```

<a id="sym-1436318"></a>

## UE::Geometry::TCachingMeshSDF::TCachingMeshSDF

Source/Runtime/GeometryCore/Public/Implicit/CachingMeshSDF.h, строка 91 · function

```
UE::Geometry::TCachingMeshSDF::TCachingMeshSDF(float CellSizeIn=10)
```

AST · строки 91–93

```
91 Инициализирует — : Mesh(nullptr), Spatial(nullptr), CellSize(CellSizeIn)
92 Пустое тело функции.
```

<a id="sym-1436319"></a>

## UE::Geometry::TCachingMeshSDF::TCachingMeshSDF

Source/Runtime/GeometryCore/Public/Implicit/CachingMeshSDF.h, строка 95 · function

```
UE::Geometry::TCachingMeshSDF::TCachingMeshSDF(const TriangleMeshType * MeshIn,float CellSizeIn,const TMeshAABBTree3<TriangleMeshType> * SpatialIn,bool bAutoBuild)
```

AST · строки 95–102

```
95 Инициализирует — : Mesh(MeshIn), Spatial(SpatialIn), CellSize(CellSizeIn)
98 Если (bAutoBuild)
100   Вызывает Initialize()
```

<a id="sym-1436320"></a>

## UE::Geometry::TCachingMeshSDF::Validate

Source/Runtime/GeometryCore/Public/Implicit/CachingMeshSDF.h, строка 113 · function

```
bool UE::Geometry::TCachingMeshSDF::Validate()
```

AST · строки 113–130

```
115 Объявляет — FAxisAlignedBox3d Bounds = Spatial->GetBoundingBox();
117 Если (Bounds.IsEmpty() || !FMath::IsFinite(Bounds.MaxDim()))
119   Возвращает false
121 Если (CellSize <= 0 || !FMath::IsFinite(CellSize))
123   Возвращает false
125 Если (ApproxMaxCellsPerDimension < 5)
127   Возвращает false
129 Возвращает true
```

<a id="sym-1436321"></a>

## UE::Geometry::TCachingMeshSDF::Initialize

Source/Runtime/GeometryCore/Public/Implicit/CachingMeshSDF.h, строка 132 · function

```
void UE::Geometry::TCachingMeshSDF::Initialize()
```

AST · строки 132–195

```
134 Если (!ensure(Validate()))
136   Завершает вызов без значения
140 Объявляет — FAxisAlignedBox3d Bounds = Spatial->GetBoundingBox();
142 Объявляет — double MaxDim = MaxElement(Bounds.Max - Bounds.Min + ExpandBounds * 2.0) + 4.0 * MaxOffsetDistance;
143 Если (!ensureMsgf(MaxDim / CellSize <= ApproxMaxCellsPerDimension - 4, TEXT("SDF resolution clamped to avoid excessive memory use")))
145   Записывает в CellSize значение float (MaxDim / (ApproxMaxCellsPerDimension - 4))
146   Если (!ensure(CellSize > 0 && FMath::IsFinite(CellSize)))
148     Завершает вызов без значения
152 Объявляет — float fBufferWidth = (float)FMath::Max(4 * CellSize, 2 * MaxOffsetDistance + 2 * CellSize);
153 Записывает в GridOrigin значение (FVector3f)Bounds.Min - fBufferWidth * FVector3f::One() - (FVector3f)ExpandBounds
154 Объявляет — FVector3f max = (FVector3f)Bounds.Max + fBufferWidth * FVector3f::One() + (FVector3f)ExpandBounds;
155 Объявляет — int NI = (int)((max.X - GridOrigin.X) / CellSize) + 1;
156 Объявляет — int NJ = (int)((max.Y - GridOrigin.Y) / CellSize) + 1;
157 Объявляет — int NK = (int)((max.Z - GridOrigin.Z) / CellSize) + 1;
159 Записывает в UpperBoundDistance значение ((float)(NI + NJ + NK) * CellSize)
160 Записывает в Grid значение FDenseGrid3f(NI, NJ, NK, UpperBoundDistance)
162 Записывает в MaxDistQueryDist значение MaxOffsetDistance + (2 * CellSize * FMathf::Sqrt2)
165 Если (bWantClosestTriGrid)
167   Вызывает ClosestTriGrid.Resize(NI, NJ, NK)
168   Вызывает ClosestTriGrid.Assign(-1)
171 Если (bComputeSigns == true)
174   Объявляет — FDenseGrid3i& IntersectionCount = IntersectionsGrid;
175   Вызывает IntersectionCount.Resize(NI, NJ, NK)
176   Вызывает IntersectionCount.Assign(0)
178   Вызывает compute_intersections(GridOrigin, CellSize, NI, NJ, NK, IntersectionCount)
179   Если (CancelF())
181     Вызывает CleanupUnwanted()
182     Завершает вызов без значения
186   Вызывает compute_signs(NI, NJ, NK, Grid, IntersectionCount)
187   Если (CancelF())
189     Вызывает CleanupUnwanted()
190     Завершает вызов без значения
193   Вызывает CleanupUnwanted()
```

<a id="sym-1436322"></a>

## UE::Geometry::TCachingMeshSDF::CleanupUnwanted

Source/Runtime/GeometryCore/Public/Implicit/CachingMeshSDF.h, строка 197 · function

```
void UE::Geometry::TCachingMeshSDF::CleanupUnwanted()
```

AST · строки 197–203

```
199 Если (!bWantIntersectionsGrid)
201   Вызывает IntersectionsGrid.Resize(0, 0, 0)
```

<a id="sym-1436323"></a>

## UE::Geometry::TCachingMeshSDF::GetValue

Source/Runtime/GeometryCore/Public/Implicit/CachingMeshSDF.h, строка 206 · function

```
float UE::Geometry::TCachingMeshSDF::GetValue(FVector3i Idx)
```

AST · строки 206–234

```
208 Объявляет — float f = Grid[Idx];
209 Если (f == UpperBoundDistance || f == -UpperBoundDistance)
211   Объявляет — FVector3d p = (FVector3d)cell_center(Idx);
213   Объявляет — float sign = FMath::Sign(f);
215   Объявляет — double dsqr;
216   Объявляет — int near_tid = Spatial->FindNearestTriangle(p, dsqr, MaxDistQueryDist);
218   Если (near_tid == IndexConstants::InvalidID)
220     Обновляет f операцией += с 0.0001f
222   Иначе
224     Записывает в f значение sign * (float)FMathd::Sqrt(dsqr)
227   Записывает в Grid[Idx] значение f
228   Если (bWantClosestTriGrid)
230     Записывает в ClosestTriGrid[Idx] значение near_tid
233 Возвращает f
```

<a id="sym-1436324"></a>

## UE::Geometry::TCachingMeshSDF::MakeInterpolant

Source/Runtime/GeometryCore/Public/Implicit/CachingMeshSDF.h, строка 239 · function

```
TTriLinearGridInterpolant<TCachingMeshSDF> UE::Geometry::TCachingMeshSDF::MakeInterpolant()
```

AST · строки 239–242

```
241 Возвращает TTriLinearGridInterpolant<TCachingMeshSDF>(this, (FVector3d)GridOrigin, CellSize, Dimensions())
```

<a id="sym-1436325"></a>

## UE::Geometry::TCachingMeshSDF::Dimensions

Source/Runtime/GeometryCore/Public/Implicit/CachingMeshSDF.h, строка 246 · function

```
FVector3i UE::Geometry::TCachingMeshSDF::Dimensions()
```

Возвращает результат Grid.GetDimensions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает Grid.GetDimensions()
```

<a id="sym-1436326"></a>

## UE::Geometry::TCachingMeshSDF::GetGrid

Source/Runtime/GeometryCore/Public/Implicit/CachingMeshSDF.h, строка 254 · function

```
const FDenseGrid3f & UE::Geometry::TCachingMeshSDF::GetGrid() const
```

Границы Ctags · строки 254–257

```
256 Возвращает Grid
```

<a id="sym-1436327"></a>

## UE::Geometry::TCachingMeshSDF::GetGridOrigin

Source/Runtime/GeometryCore/Public/Implicit/CachingMeshSDF.h, строка 262 · function

```
const FVector3f & UE::Geometry::TCachingMeshSDF::GetGridOrigin() const
```

Границы Ctags · строки 262–265

```
264 Возвращает GridOrigin
```

<a id="sym-1436328"></a>

## UE::Geometry::TCachingMeshSDF::GetClosestTriGrid

Source/Runtime/GeometryCore/Public/Implicit/CachingMeshSDF.h, строка 268 · function

```
const FDenseGrid3i & UE::Geometry::TCachingMeshSDF::GetClosestTriGrid() const
```

Границы Ctags · строки 268–272

```
270 Вызывает checkf(bWantClosestTriGrid == true, TEXT("Set bWantClosestTriGrid=true to return this value"))
271 Возвращает ClosestTriGrid
```

<a id="sym-1436329"></a>

## UE::Geometry::TCachingMeshSDF::GetIntersectionsGrid

Source/Runtime/GeometryCore/Public/Implicit/CachingMeshSDF.h, строка 274 · function

```
const FDenseGrid3i & UE::Geometry::TCachingMeshSDF::GetIntersectionsGrid() const
```

Границы Ctags · строки 274–278

```
276 Вызывает checkf(bWantIntersectionsGrid == true, TEXT("Set bWantIntersectionsGrid=true to return this value"))
277 Возвращает IntersectionsGrid
```

<a id="sym-1436330"></a>

## UE::Geometry::TCachingMeshSDF::At

Source/Runtime/GeometryCore/Public/Implicit/CachingMeshSDF.h, строка 280 · function

```
float UE::Geometry::TCachingMeshSDF::At(int I,int J,int K) const
```

Возвращает результат Grid.At с аргументами I, J, K. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает Grid.At(I, J, K)
```

<a id="sym-1436331"></a>

## UE::Geometry::TCachingMeshSDF::operator []

Source/Runtime/GeometryCore/Public/Implicit/CachingMeshSDF.h, строка 285 · function

```
const float UE::Geometry::TCachingMeshSDF::operator [](FVector3i Idx) const
```

Возвращает результат индексирования Grid значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа Grid.

AST · строки 285–288

```
287 Возвращает Grid[Idx]
```

<a id="sym-1436332"></a>

## UE::Geometry::TCachingMeshSDF::CellCenter

Source/Runtime/GeometryCore/Public/Implicit/CachingMeshSDF.h, строка 290 · function

```
FVector3f UE::Geometry::TCachingMeshSDF::CellCenter(int I,int J,int K)
```

AST · строки 290–293

```
292 Возвращает cell_center(FVector3i(I, J, K))
```

<a id="sym-1436333"></a>

## UE::Geometry::TCachingMeshSDF::cell_center

Source/Runtime/GeometryCore/Public/Implicit/CachingMeshSDF.h, строка 296 · function

```
FVector3f UE::Geometry::TCachingMeshSDF::cell_center(const FVector3i & IJK)
```

AST · строки 296–301

```
298 Возвращает FVector3f((float)IJK.X * CellSize + GridOrigin[0], (float)IJK.Y * CellSize + GridOrigin[1], (float)IJK.Z * CellSize + GridOrigin[2])
```

<a id="sym-1436334"></a>

## UE::Geometry::TCachingMeshSDF::compute_intersections

Source/Runtime/GeometryCore/Public/Implicit/CachingMeshSDF.h, строка 304 · function

```
void UE::Geometry::TCachingMeshSDF::compute_intersections(FVector3f Origin,float DX,int32 NI,int32 NJ,int32 NK,FDenseGrid3i & IntersectionCount)
```

AST · строки 304–374

```
306 Объявляет — double ox = (double)Origin[0], oy = (double)Origin[1], oz = (double)Origin[2];
307 Объявляет — double invdx = 1.0 / DX;
309 Объявляет — bool cancelled = false;
313 Вызывает ParallelFor(Mesh->MaxTriangleID(), [this, &Origin, &DX, &NI, &NJ, &NK, &IntersectionCount, &ox, &oy, &oz, &invdx, &cancelled](int32 TID) { if (TID % 100 == 0 && CancelF() == true) { cancelled = true; } if (cancelled || !Mesh->IsTriangle(TID)) { return; } FVector3d xp = FVector3d::Zero(), xq = FVector3d::Zero(), xr = FVector3d::Zero(); Mesh->GetTriVertices(TID, xp, xq, xr); bool neg_x = false; if (InsideMode == EInsideModes::WindingCount) { FVector3d n = VectorUtil::NormalDirection(xp, xq, xr); neg_x = n.X > 0; } // real IJK coordinates of xp/xq/xr double fip = (xp[0] - ox) * invdx, fjp = (xp[1] - oy) * invdx, fkp = (xp[2] - oz) * invdx; double fiq = (xq[0] - ox) * invdx, fjq = (xq[1] - oy) * invdx, fkq = (xq[2] - oz) * invdx; double fir = (xr[0] - ox) * invdx, fjr = (xr[1] - oy) * invdx, fkr = (xr[2] - oz) * invdx; // recompute J/K integer bounds of triangle w/o exact band int32 j0 = FMath::Clamp(FMath::CeilToInt32(FMath::Min3(fjp, fjq, fjr)), 0, NJ - 1); int32 j1 = FMath::Clamp(FMath::FloorToInt32(FMath::Max3(fjp, fjq, fjr)), 0, NJ - 1); int32 k0 = FMath::Clamp(FMath::CeilToInt32(FMath::Min3(fkp, fkq, fkr)), 0, NK - 1); int32 k1 = FMath::Clamp(FMath::FloorToInt32(FMath::Max3(fkp, fkq, fkr)), 0, NK - 1); // and do intersection counts for (int K = k0; K <= k1; ++K) { for (int J = j0; J <= j1; ++J) { double A, B, C; if (PointInTriangle2d(J, K, fjp, fkp, fjq, fkq, fjr, fkr, A, B, C)) { double fi = A * fip + B * fiq + C * fir; // intersection I coordinate int i_interval = FMath::CeilToInt32(fi); // intersection is in (i_interval-1,i_interval] if (i_interval < 0) { DenseGrid::AtomicIncDec(IntersectionCount, 0, J, K, neg_x); } else if (i_interval < NI) { DenseGrid::AtomicIncDec(IntersectionCount, i_interval, J, K, neg_x); } else { // we ignore intersections that are beyond the +x side of the Grid } } } } }, !bUseParallel)
```

<a id="sym-1436335"></a>

## UE::Geometry::TCachingMeshSDF::compute_intersections::__anone0dfc2410202

Source/Runtime/GeometryCore/Public/Implicit/CachingMeshSDF.h, строка 316 · function

```
UE::Geometry::TCachingMeshSDF::compute_intersections::__anone0dfc2410202(int32 TID)
```

Лямбда AST · строки 316–373

```
314 Захват лямбды — [this, &Origin, &DX, &NI, &NJ, &NK, &IntersectionCount, &ox, &oy, &oz, &invdx, &cancelled]
317 Если (TID % 100 == 0 && CancelF() == true)
319   Записывает в cancelled значение true
321 Если (cancelled || !Mesh->IsTriangle(TID))
323   Завершает вызов без значения
326 Объявляет — FVector3d xp = FVector3d::Zero(), xq = FVector3d::Zero(), xr = FVector3d::Zero();
327 Вызывает Mesh->GetTriVertices(TID, xp, xq, xr)
330 Объявляет — bool neg_x = false;
331 Если (InsideMode == EInsideModes::WindingCount)
333   Объявляет — FVector3d n = VectorUtil::NormalDirection(xp, xq, xr);
334   Записывает в neg_x значение n.X > 0
338 Объявляет — double fip = (xp[0] - ox) * invdx, fjp = (xp[1] - oy) * invdx, fkp = (xp[2] - oz) * invdx;
339 Объявляет — double fiq = (xq[0] - ox) * invdx, fjq = (xq[1] - oy) * invdx, fkq = (xq[2] - oz) * invdx;
340 Объявляет — double fir = (xr[0] - ox) * invdx, fjr = (xr[1] - oy) * invdx, fkr = (xr[2] - oz) * invdx;
343 Объявляет — int32 j0 = FMath::Clamp(FMath::CeilToInt32(FMath::Min3(fjp, fjq, fjr)), 0, NJ - 1);
344 Объявляет — int32 j1 = FMath::Clamp(FMath::FloorToInt32(FMath::Max3(fjp, fjq, fjr)), 0, NJ - 1);
345 Объявляет — int32 k0 = FMath::Clamp(FMath::CeilToInt32(FMath::Min3(fkp, fkq, fkr)), 0, NK - 1);
346 Объявляет — int32 k1 = FMath::Clamp(FMath::FloorToInt32(FMath::Max3(fkp, fkq, fkr)), 0, NK - 1);
349 Цикл — for (int K = k0; K <= k1; ++K)
351   Цикл — for (int J = j0; J <= j1; ++J)
353     Объявляет — double A, B, C;
354     Если (PointInTriangle2d(J, K, fjp, fkp, fjq, fkq, fjr, fkr, A, B, C))
356       Объявляет — double fi = A * fip + B * fiq + C * fir;
357       Объявляет — int i_interval = FMath::CeilToInt32(fi);
358       Если (i_interval < 0)
360         Вызывает DenseGrid::AtomicIncDec(IntersectionCount, 0, J, K, neg_x)
362       Иначе
362         Если (i_interval < NI)
364           Вызывает DenseGrid::AtomicIncDec(IntersectionCount, i_interval, J, K, neg_x)
366         Иначе
```

<a id="sym-1436336"></a>

## UE::Geometry::TCachingMeshSDF::compute_signs

Source/Runtime/GeometryCore/Public/Implicit/CachingMeshSDF.h, строка 382 · function

```
void UE::Geometry::TCachingMeshSDF::compute_signs(int NI,int NJ,int NK,FDenseGrid3f & Distances,FDenseGrid3i & IntersectionCount)
```

AST · строки 382–435

```
384 Если (bUseParallel)
387   Вызывает ParallelFor(NJ*NK, [this, &NI, &NJ, &NK, &Distances, &IntersectionCount](int32 vi) { if (CancelF()) { return; } int32 J = vi % NJ, K = vi / NJ; int32 total_count = 0; for (int I = 0; I < NI; ++I) { total_count += IntersectionCount.At(I, J, K); if ( (InsideMode == EInsideModes::WindingCount && total_count > 0) || (InsideMode == EInsideModes::CrossingCount && total_count % 2 == 1) ) { Distances.At(I, J, K) = -Distances.At(I, J, K); // we are inside the mesh } } }, !bUseParallel)
409 Иначе
411   Цикл — for (int K = 0; K < NK; ++K)
413     Если (CancelF())
415       Завершает вызов без значения
418     Цикл — for (int J = 0; J < NJ; ++J)
420       Объявляет — int total_count = 0;
421       Цикл — for (int I = 0; I < NI; ++I)
423         Обновляет total_count операцией += с IntersectionCount.At(I, J, K)
424         Если ( (InsideMode == EInsideModes::WindingCount && total_count > 0) || (InsideMode == EInsideModes::CrossingCount && total_count % 2 == 1) )
429           Записывает в Distances.At(I, J, K) значение -Distances.At(I, J, K)
```

<a id="sym-1436337"></a>

## UE::Geometry::TCachingMeshSDF::compute_signs::__anone0dfc2410302

Source/Runtime/GeometryCore/Public/Implicit/CachingMeshSDF.h, строка 388 · function

```
UE::Geometry::TCachingMeshSDF::compute_signs::__anone0dfc2410302(int32 vi)
```

Лямбда AST · строки 388–406

```
387 Захват лямбды — [this, &NI, &NJ, &NK, &Distances, &IntersectionCount]
389 Если (CancelF())
391   Завершает вызов без значения
394 Объявляет — int32 J = vi % NJ, K = vi / NJ;
395 Объявляет — int32 total_count = 0;
396 Цикл — for (int I = 0; I < NI; ++I)
397   Обновляет total_count операцией += с IntersectionCount.At(I, J, K)
398   Если ( (InsideMode == EInsideModes::WindingCount && total_count > 0) || (InsideMode == EInsideModes::CrossingCount && total_count % 2 == 1) )
403     Записывает в Distances.At(I, J, K) значение -Distances.At(I, J, K)
```

<a id="sym-1436338"></a>

## UE::Geometry::TCachingMeshSDF::Orientation

Source/Runtime/GeometryCore/Public/Implicit/CachingMeshSDF.h, строка 443 · function

```
int UE::Geometry::TCachingMeshSDF::Orientation(double X1,double Y1,double X2,double Y2,double & TwiceSignedArea)
```

AST · строки 443–453

```
445 Записывает в TwiceSignedArea значение Y1 * X2 - X1 * Y2
446 Если (TwiceSignedArea > 0)
446   Возвращает 1
447 Иначе
447   Если (TwiceSignedArea < 0)
447     Возвращает -1
448   Иначе
448     Если (Y2 > Y1)
448       Возвращает 1
449     Иначе
449       Если (Y2 < Y1)
449         Возвращает -1
450       Иначе
450         Если (X1 > X2)
450           Возвращает 1
451         Иначе
451           Если (X1 < X2)
451             Возвращает -1
452           Иначе
452             Возвращает 0
```

<a id="sym-1436339"></a>

## UE::Geometry::TCachingMeshSDF::PointInTriangle2d

Source/Runtime/GeometryCore/Public/Implicit/CachingMeshSDF.h, строка 458 · function

```
bool UE::Geometry::TCachingMeshSDF::PointInTriangle2d(double X0,double Y0,double X1,double Y1,double X2,double Y2,double X3,double Y3,double & A,double & B,double & C)
```

AST · строки 458–479

```
462 Записывает в A значение B = C = 0
463 Обновляет X1 операцией -= с X0
463 Обновляет X2 операцией -= с X0
463 Обновляет X3 операцией -= с X0
464 Обновляет Y1 операцией -= с Y0
464 Обновляет Y2 операцией -= с Y0
464 Обновляет Y3 операцией -= с Y0
465 Объявляет — int signa = Orientation(X2, Y2, X3, Y3, A);
466 Если (signa == 0)
466   Возвращает false
467 Объявляет — int signb = Orientation(X3, Y3, X1, Y1, B);
468 Если (signb != signa)
468   Возвращает false
469 Объявляет — int signc = Orientation(X1, Y1, X2, Y2, C);
470 Если (signc != signa)
470   Возвращает false
471 Объявляет — double sum = A + B + C;
474 Вызывает checkf(sum != 0, TEXT("TCachingMeshSDF::PointInTriangle2d: impossible config?"))
475 Обновляет A операцией /= с sum
476 Обновляет B операцией /= с sum
477 Обновляет C операцией /= с sum
478 Возвращает true
```

<a id="sym-1436340"></a>

## UE::Geometry::TTriLinearGridInterpolant::TTriLinearGridInterpolant

Source/Runtime/GeometryCore/Public/Implicit/GridInterpolant.h, строка 46 · function

```
UE::Geometry::TTriLinearGridInterpolant::TTriLinearGridInterpolant(GridType * Grid,TVector<RealType> GridOrigin,CellSizeType CellSize,FVector3i Dimensions)
```

AST · строки 46–48

```
46 Инициализирует — : Grid(Grid), GridOrigin(GridOrigin), CellSize(CellSize), Dimensions(Dimensions)
47 Пустое тело функции.
```

<a id="sym-1436341"></a>

## UE::Geometry::TTriLinearGridInterpolant::Bounds

Source/Runtime/GeometryCore/Public/Implicit/GridInterpolant.h, строка 50 · function

```
TAxisAlignedBox3<RealType> UE::Geometry::TTriLinearGridInterpolant::Bounds() const
```

AST · строки 50–57

```
52 Возвращает TAxisAlignedBox3<RealType>( { GridOrigin.X, GridOrigin.Y, GridOrigin.Z }, { GridOrigin.X + GetDim(CellSize, 0) * (Dimensions.X - 1), GridOrigin.Y + GetDim(CellSize, 1) * (Dimensions.Y - 1), GridOrigin.Z + GetDim(CellSize, 2) * (Dimensions.Z - 1)})
```

<a id="sym-1436342"></a>

## UE::Geometry::TTriLinearGridInterpolant::Cell

Source/Runtime/GeometryCore/Public/Implicit/GridInterpolant.h, строка 59 · function

```
FVector3i UE::Geometry::TTriLinearGridInterpolant::Cell(const TVector<RealType> & Pt) const
```

AST · строки 59–68

```
62 Объявляет — FVector3i CellCoords;
63 Записывает в CellCoords.X значение (int)((Pt.X - GridOrigin.X) / GetDim(CellSize, 0))
64 Записывает в CellCoords.Y значение (int)((Pt.Y - GridOrigin.Y) / GetDim(CellSize, 1))
65 Записывает в CellCoords.Z значение (int)((Pt.Z - GridOrigin.Z) / GetDim(CellSize, 2))
67 Возвращает CellCoords
```

<a id="sym-1436343"></a>

## UE::Geometry::TTriLinearGridInterpolant::Value

Source/Runtime/GeometryCore/Public/Implicit/GridInterpolant.h, строка 71 · function

```
RealType UE::Geometry::TTriLinearGridInterpolant::Value(const TVector<RealType> & Pt) const
```

AST · строки 71–140

```
73 Объявляет — TVector<RealType> gridPt( ((Pt.X - GridOrigin.X) / GetDim(CellSize, 0)), ((Pt.Y - GridOrigin.Y) / GetDim(CellSize, 1)), ((Pt.Z - GridOrigin.Z) / GetDim(CellSize, 2)));
78 Если (bClamped)
80   Записывает в gridPt.X значение FMath::Clamp(gridPt.X, 0, Dimensions.X - (1 + FMathd::Epsilon))
81   Записывает в gridPt.Y значение FMath::Clamp(gridPt.Y, 0, Dimensions.Y - (1 + FMathd::Epsilon))
82   Записывает в gridPt.Z значение FMath::Clamp(gridPt.Z, 0, Dimensions.Z - (1 + FMathd::Epsilon))
86 Объявляет — int X0 = (int)gridPt.X;
87 Объявляет — int Y0 = (int)gridPt.Y, Y1 = Y0 + 1;
88 Объявляет — int Z0 = (int)gridPt.Z, Z1 = Z0 + 1;
91 Если (!bClamped)
93   Если (X0 < 0 || (X0 + 1) >= Dimensions.X || Y0 < 0 || Y1 >= Dimensions.Y || Z0 < 0 || Z1 >= Dimensions.Z)
97     Возвращает Outside
102 Объявляет — RealType fAx = gridPt.X - (RealType)X0;
103 Объявляет — RealType fAy = gridPt.Y - (RealType)Y0;
104 Объявляет — RealType fAz = gridPt.Z - (RealType)Z0;
105 Объявляет — RealType OneMinusfAx = (RealType)(1.0) - fAx;
110 Объявляет — RealType xa, xb;
112 Вызывает get_value_pair(X0, Y0, Z0, xa, xb)
113 Объявляет — RealType yz = (1 - fAy) * (1 - fAz);
114 Объявляет — RealType sum = (OneMinusfAx * xa + fAx * xb) * yz;
116 Вызывает get_value_pair(X0, Y0, Z1, xa, xb)
117 Записывает в yz значение (1 - fAy) * (fAz)
118 Обновляет sum операцией += с (OneMinusfAx * xa + fAx * xb) * yz
120 Вызывает get_value_pair(X0, Y1, Z0, xa, xb)
121 Записывает в yz значение (fAy) * (1 - fAz)
122 Обновляет sum операцией += с (OneMinusfAx * xa + fAx * xb) * yz
124 Вызывает get_value_pair(X0, Y1, Z1, xa, xb)
125 Записывает в yz значение (fAy) * (fAz)
126 Обновляет sum операцией += с (OneMinusfAx * xa + fAx * xb) * yz
128 Возвращает sum
```

<a id="sym-1436344"></a>

## UE::Geometry::TTriLinearGridInterpolant::get_value_pair

Source/Runtime/GeometryCore/Public/Implicit/GridInterpolant.h, строка 144 · function

```
void UE::Geometry::TTriLinearGridInterpolant::get_value_pair(int I,int J,int K,RealType & A,RealType & B) const
```

AST · строки 144–148

```
146 Записывает в A значение (RealType)Grid->GetValue(FVector3i(I, J, K))
147 Записывает в B значение (RealType)Grid->GetValue(FVector3i(I + 1, J, K))
```

<a id="sym-1436345"></a>

## UE::Geometry::TTriLinearGridInterpolant::Gradient

Source/Runtime/GeometryCore/Public/Implicit/GridInterpolant.h, строка 152 · function

```
TVector<RealType> UE::Geometry::TTriLinearGridInterpolant::Gradient(const TVector<RealType> & Pt) const
```

AST · строки 152–218

```
154 Объявляет — TVector<RealType> gridPt = TVector<RealType>( ((Pt.X - GridOrigin.X) / GetDim(CellSize, 0)), ((Pt.Y - GridOrigin.Y) / GetDim(CellSize, 1)), ((Pt.Z - GridOrigin.Z) / GetDim(CellSize, 2)));
160 Если (gridPt.X < 0 || gridPt.X >= Dimensions.X - 1 || gridPt.Y < 0 || gridPt.Y >= Dimensions.Y - 1 || gridPt.Z < 0 || gridPt.Z >= Dimensions.Z - 1)
164   Возвращает TVector<RealType>::Zero()
168 Объявляет — int X0 = (int)gridPt.X;
169 Объявляет — int Y0 = (int)gridPt.Y, Y1 = Y0 + 1;
170 Объявляет — int Z0 = (int)gridPt.Z, Z1 = Z0 + 1;
173 Объявляет — RealType fAx = gridPt.X - (RealType)X0;
174 Объявляет — RealType fAy = gridPt.Y - (RealType)Y0;
175 Объявляет — RealType fAz = gridPt.Z - (RealType)Z0;
177 Объявляет — RealType fV000, fV100;
178 Вызывает get_value_pair(X0, Y0, Z0, fV000, fV100)
179 Объявляет — RealType fV010, fV110;
180 Вызывает get_value_pair(X0, Y1, Z0, fV010, fV110)
181 Объявляет — RealType fV001, fV101;
182 Вызывает get_value_pair(X0, Y0, Z1, fV001, fV101)
183 Объявляет — RealType fV011, fV111;
184 Вызывает get_value_pair(X0, Y1, Z1, fV011, fV111)
187 Объявляет — RealType gradX = -fV000 * (1 - fAy) * (1 - fAz) + -fV001 * (1 - fAy) * (fAz)+ -fV010 * (fAy) * (1 - fAz) + -fV011 * (fAy) * (fAz)+ fV100 * (1 - fAy) * (1 - fAz) + fV101 * (1 - fAy) * (fAz)+ fV110 * (fAy) * (1 - fAz) + fV111 * (fAy) * (fAz);
197 Объявляет — RealType gradY = -fV000 * (1 - fAx) * (1 - fAz) + -fV001 * (1 - fAx) * (fAz)+ fV010 * (1 - fAx) * (1 - fAz) + fV011 * (1 - fAx) * (fAz)+ -fV100 * (fAx) * (1 - fAz) + -fV101 * (fAx) * (fAz)+ fV110 * (fAx) * (1 - fAz) + fV111 * (fAx) * (fAz);
207 Объявляет — RealType gradZ = -fV000 * (1 - fAx) * (1 - fAy) + fV001 * (1 - fAx) * (1 - fAy) + -fV010 * (1 - fAx) * (fAy)+ fV011 * (1 - fAx) * (fAy)+ -fV100 * (fAx) * (1 - fAy) + fV101 * (fAx) * (1 - fAy) + -fV110 * (fAx) * (fAy)+ fV111 * (fAx) * (fAy);
217 Возвращает TVector<RealType>(gradX, gradY, gradZ)
```

<a id="sym-1436346"></a>

## UE::Geometry::TTriLinearGridInterpolant::GetDim

Source/Runtime/GeometryCore/Public/Implicit/GridInterpolant.h, строка 221 · function

```
RealType UE::Geometry::TTriLinearGridInterpolant::GetDim(CellSizeType CellSize,int32 Axis)
```

AST · строки 221–231

```
223 Если (bScalarCellSize)
225   Возвращает CellSize
227 Иначе
229   Возвращает CellSize[Axis]
```

<a id="sym-1436347"></a>

## UE::Geometry::TImplicitFunction3::Value

Source/Runtime/GeometryCore/Public/Implicit/ImplicitFunctions.h, строка 21 · prototype

```
TUniqueFunction<RealType (TVector<RealType>)> UE::Geometry::TImplicitFunction3::Value()
```

Реализация для этой записи пока не установлена.

<a id="sym-1436348"></a>

## UE::Geometry::TBoundedImplicitFunction3::Value

Source/Runtime/GeometryCore/Public/Implicit/ImplicitFunctions.h, строка 27 · prototype

```
TUniqueFunction<RealType (TVector<RealType>)> UE::Geometry::TBoundedImplicitFunction3::Value()
```

Реализация для этой записи пока не установлена.

<a id="sym-1436349"></a>

## UE::Geometry::TBoundedImplicitFunction3::Bounds

Source/Runtime/GeometryCore/Public/Implicit/ImplicitFunctions.h, строка 28 · prototype

```
TUniqueFunction<TAxisAlignedBox3<RealType>> UE::Geometry::TBoundedImplicitFunction3::Bounds()
```

Реализация для этой записи пока не установлена.

<a id="sym-1436350"></a>

## UE::Geometry::TImplicitPoint3::Value

Source/Runtime/GeometryCore/Public/Implicit/ImplicitFunctions.h, строка 42 · function

```
RealType UE::Geometry::TImplicitPoint3::Value(const TVector<RealType> & Point) const
```

AST · строки 42–45

```
44 Возвращает Position.Distance(Point) - Radius
```

<a id="sym-1436351"></a>

## UE::Geometry::TImplicitPoint3::Bounds

Source/Runtime/GeometryCore/Public/Implicit/ImplicitFunctions.h, строка 47 · function

```
TAxisAlignedBox3<RealType> UE::Geometry::TImplicitPoint3::Bounds() const
```

AST · строки 47–50

```
49 Возвращает TAxisAlignedBox3<RealType>(Position, Radius)
```

<a id="sym-1436352"></a>

## UE::Geometry::TImplicitLine3::Value

Source/Runtime/GeometryCore/Public/Implicit/ImplicitFunctions.h, строка 66 · function

```
RealType UE::Geometry::TImplicitLine3::Value(const TVector<RealType> & Point) const
```

AST · строки 66–70

```
68 Объявляет — RealType DistanceSqr = Segment.DistanceSquared(Point);
69 Возвращает TMathUtil<RealType>::Sqrt(DistanceSqr) - Radius
```

<a id="sym-1436353"></a>

## UE::Geometry::TImplicitLine3::Bounds

Source/Runtime/GeometryCore/Public/Implicit/ImplicitFunctions.h, строка 72 · function

```
TAxisAlignedBox3<RealType> UE::Geometry::TImplicitLine3::Bounds() const
```

Возвращает результат Segment.GetBounds с аргументами Radius. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает Segment.GetBounds(Radius)
```

<a id="sym-1436354"></a>

## UE::Geometry::TSkeletalImplicitLine3::SetScaleFromRadius

Source/Runtime/GeometryCore/Public/Implicit/ImplicitFunctions.h, строка 96 · function

```
void UE::Geometry::TSkeletalImplicitLine3::SetScaleFromRadius(double TargetRadius,double DefaultIsoValue=0.5)
```

AST · строки 96–99

```
98 Записывает в Scale значение TargetRadius / DefaultIsoValue
```

<a id="sym-1436355"></a>

## UE::Geometry::TSkeletalImplicitLine3::GetRadius

Source/Runtime/GeometryCore/Public/Implicit/ImplicitFunctions.h, строка 101 · function

```
float UE::Geometry::TSkeletalImplicitLine3::GetRadius(double DefaultIsoValue=0.5) const
```

AST · строки 101–104

```
103 Возвращает Scale * DefaultIsoValue
```

<a id="sym-1436356"></a>

## UE::Geometry::TSkeletalImplicitLine3::Value

Source/Runtime/GeometryCore/Public/Implicit/ImplicitFunctions.h, строка 106 · function

```
RealType UE::Geometry::TSkeletalImplicitLine3::Value(const TVector<RealType> & Point) const
```

AST · строки 106–113

```
108 Объявляет — RealType DistanceSqr = Segment.DistanceSquared(Point);
109 Обновляет DistanceSqr операцией /= с (Scale * Scale)
111 Объявляет — RealType T = FMathd::Max(1.0 - DistanceSqr, 0.0);
112 Возвращает T*T*T
```

<a id="sym-1436357"></a>

## UE::Geometry::TSkeletalImplicitLine3::Bounds

Source/Runtime/GeometryCore/Public/Implicit/ImplicitFunctions.h, строка 115 · function

```
TAxisAlignedBox3<RealType> UE::Geometry::TSkeletalImplicitLine3::Bounds(double DefaultIsoValue=0.5) const
```

AST · строки 115–118

```
117 Возвращает Segment.GetBounds(GetRadius(DefaultIsoValue))
```

<a id="sym-1436358"></a>

## UE::Geometry::TDistanceFieldToSkeletalField::TDistanceFieldToSkeletalField

Source/Runtime/GeometryCore/Public/Implicit/ImplicitFunctions.h, строка 139 · function

```
UE::Geometry::TDistanceFieldToSkeletalField::TDistanceFieldToSkeletalField(InputBoundedImplicitType * DistanceField=nullptr,RealType FalloffDistance=10)
```

AST · строки 139–142

```
139 Инициализирует — : DistanceField(DistanceField), FalloffDistance(FalloffDistance)
141 Вызывает checkSlow(FalloffDistance > 0)
```

<a id="sym-1436359"></a>

## UE::Geometry::TDistanceFieldToSkeletalField::Bounds

Source/Runtime/GeometryCore/Public/Implicit/ImplicitFunctions.h, строка 146 · function

```
TAxisAlignedBox3<RealType> UE::Geometry::TDistanceFieldToSkeletalField::Bounds()
```

AST · строки 146–152

```
148 Вызывает checkSlow(DistanceField != nullptr)
149 Объявляет — TAxisAlignedBox3<RealType> B = DistanceField->Bounds();
150 Вызывает B.Expand(FalloffDistance)
151 Возвращает B
```

<a id="sym-1436360"></a>

## UE::Geometry::TDistanceFieldToSkeletalField::Value

Source/Runtime/GeometryCore/Public/Implicit/ImplicitFunctions.h, строка 154 · function

```
RealType UE::Geometry::TDistanceFieldToSkeletalField::Value(const TVector<RealType> Pt)
```

AST · строки 154–165

```
156 Вызывает checkSlow(DistanceField != nullptr)
157 Объявляет — RealType Dist = DistanceField->Value(Pt);
158 Если (Dist > FalloffDistance)
159   Возвращает 0
160 Иначе
160   Если (Dist < -FalloffDistance)
161     Возвращает 1.0
162 Объявляет — RealType t = (Dist + FalloffDistance) / (2 * FalloffDistance);
163 Объявляет — RealType expr = 1 - (t * t);
164 Возвращает expr * expr * expr
```

<a id="sym-1436361"></a>

## UE::Geometry::TSkeletalRicciNaryBlend3::Value

Source/Runtime/GeometryCore/Public/Implicit/ImplicitFunctions.h, строка 182 · function

```
RealType UE::Geometry::TSkeletalRicciNaryBlend3::Value(const TVector<RealType> Pt)
```

AST · строки 182–217

```
184 Объявляет — int N = Children.Num();
185 Вызывает checkSlow(N > 0)
186 Объявляет — RealType f = Children[0]->Value(Pt);
187 Объявляет — RealType Scale = bSubtract ? -1 : 1;
188 Если (BlendPower == 1.0)
190   Цикл — for (int k = 1; k < N; ++k)
192     Обновляет f операцией += с Children[k]->Value(Pt) * Scale
194   Записывает в f значение TMathUtil<RealType>::Max(0, f)
196 Иначе
196   Если (BlendPower == 2.0)
198     Записывает в f значение f * f
199     Цикл — for (int k = 1; k < N; ++k)
201       Объявляет — RealType v = Children[k]->Value(Pt);
202       Обновляет f операцией += с v * v * Scale
204     Записывает в f значение TMathUtil<RealType>::Sqrt(TMathUtil<RealType>::Max(0, f))
206   Иначе
208     Записывает в f значение TMathUtil<RealType>::Pow(f, BlendPower)
209     Цикл — for (int k = 1; k < N; ++k)
211       Объявляет — RealType v = Children[k]->Value(Pt);
212       Обновляет f операцией += с TMathUtil<RealType>::Pow(v, BlendPower) * Scale
214     Записывает в f значение TMathUtil<RealType>::Pow(TMathUtil<RealType>::Max(0, f), 1.0 / BlendPower)
216 Возвращает f
```

<a id="sym-1436362"></a>

## UE::Geometry::TSkeletalRicciNaryBlend3::Bounds

Source/Runtime/GeometryCore/Public/Implicit/ImplicitFunctions.h, строка 219 · function

```
TAxisAlignedBox3<RealType> UE::Geometry::TSkeletalRicciNaryBlend3::Bounds()
```

AST · строки 219–227

```
221 Объявляет — TAxisAlignedBox3<RealType> Box = Children[0]->Bounds();
222 Цикл — for (int k = 1, N = Children.Num(); k < N; ++k)
224   Вызывает Box.Contain(Children[k]->Bounds())
226 Возвращает Box
```

<a id="sym-1436363"></a>

## UE::Geometry::TImplicitMorphology::SetCellSizesAndDistance

Source/Runtime/GeometryCore/Public/Implicit/Morphology.h, строка 66 · function

```
void UE::Geometry::TImplicitMorphology::SetCellSizesAndDistance(FAxisAlignedBox3d Bounds,double DistanceIn,int TargetInputVoxelCount,int TargetOutputVoxelCount)
```

AST · строки 66–71

```
68 Записывает в Distance значение DistanceIn
69 Вызывает SetGridCellSize(Bounds, DistanceIn, TargetInputVoxelCount)
70 Вызывает SetMeshCellSize(Bounds, DistanceIn, TargetOutputVoxelCount)
```

<a id="sym-1436364"></a>

## UE::Geometry::TImplicitMorphology::SetGridCellSize

Source/Runtime/GeometryCore/Public/Implicit/Morphology.h, строка 74 · function

```
void UE::Geometry::TImplicitMorphology::SetGridCellSize(FAxisAlignedBox3d Bounds,double DistanceIn,int TargetInputVoxelCount)
```

AST · строки 74–78

```
76 Объявляет — int UseTargetVoxelCount = FMath::Min(MaxTargetVoxelCount, TargetInputVoxelCount);
77 Записывает в GridCellSize значение (Bounds.MaxDim() + (!bUseCustomBounds ? DistanceIn * 2.0 : 0.0)) / double(UseTargetVoxelCount)
```

<a id="sym-1436365"></a>

## UE::Geometry::TImplicitMorphology::SetMeshCellSize

Source/Runtime/GeometryCore/Public/Implicit/Morphology.h, строка 81 · function

```
void UE::Geometry::TImplicitMorphology::SetMeshCellSize(FAxisAlignedBox3d Bounds,double DistanceIn,int TargetInputVoxelCount)
```

AST · строки 81–85

```
83 Объявляет — int UseTargetVoxelCount = FMath::Min(MaxTargetVoxelCount, TargetInputVoxelCount);
84 Записывает в MeshCellSize значение (Bounds.MaxDim() + (!bUseCustomBounds ? DistanceIn * 2.0 : 0.0)) / double(UseTargetVoxelCount)
```

<a id="sym-1436366"></a>

## UE::Geometry::TImplicitMorphology::__anon0baa773a0102

Source/Runtime/GeometryCore/Public/Implicit/Morphology.h, строка 89 · function

```
UE::Geometry::TImplicitMorphology::__anon0baa773a0102()
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — []
90 Возвращает false
```

<a id="sym-1436367"></a>

## UE::Geometry::TImplicitMorphology::Validate

Source/Runtime/GeometryCore/Public/Implicit/Morphology.h, строка 101 · function

```
bool UE::Geometry::TImplicitMorphology::Validate()
```

AST · строки 101–106

```
103 Объявляет — bool bValidMeshAndSpatial = Source != nullptr && SourceSpatial != nullptr && SourceSpatial->IsValid(false);
104 Объявляет — bool bValidParams = Distance > 0 && GridCellSize > 0 && MeshCellSize > 0 && FMath::IsFinite(MeshCellSize);
105 Возвращает bValidMeshAndSpatial && bValidParams
```

<a id="sym-1436368"></a>

## UE::Geometry::TImplicitMorphology::Generate

Source/Runtime/GeometryCore/Public/Implicit/Morphology.h, строка 108 · function

```
const FMeshShapeGenerator & UE::Geometry::TImplicitMorphology::Generate()
```

Границы Ctags · строки 108–135

```
110 Вызывает MarchingCubes.Reset()
111 Если ((Source && Source->TriangleCount() == 0) || !ensure(Validate()))
114   Возвращает MarchingCubes
117 Объявляет — double UnsignedOffset = FMathd::Abs(Distance);
118 Объявляет — double SignedOffset = UnsignedOffset;
119 Выбор ветви — switch (MorphologyOp)
121   Ветка TImplicitMorphology<TriangleMeshType>::EMorphologyOp::Dilate
122   Ветка TImplicitMorphology<TriangleMeshType>::EMorphologyOp::Close
123     Записывает в SignedOffset значение -SignedOffset
124     Выходит из ближайшего цикла или switch — break;
127 Вызывает ComputeFirstPass(UnsignedOffset, SignedOffset)
129 Если (MorphologyOp == TImplicitMorphology<TriangleMeshType>::EMorphologyOp::Close || MorphologyOp == TImplicitMorphology<TriangleMeshType>::EMorphologyOp::Open)
131   Вызывает ComputeSecondPass(UnsignedOffset, -SignedOffset)
134 Возвращает MarchingCubes
```

<a id="sym-1436369"></a>

## UE::Geometry::TImplicitMorphology::ComputeFirstPass

Source/Runtime/GeometryCore/Public/Implicit/Morphology.h, строка 142 · function

```
void UE::Geometry::TImplicitMorphology::ComputeFirstPass(double UnsignedOffset,double SignedOffset)
```

AST · строки 142–213

```
144 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Geometry_Morphology_FirstPass)
146 Операция — typedef TMeshSDF<TriangleMeshType> MeshSDFType;
148 Объявляет — MeshSDFType ComputedSDF;
149 Записывает в ComputedSDF.Mesh значение Source
151 Записывает в ComputedSDF.Spatial значение SourceSpatial
152 Записывает в ComputedSDF.ComputeMode значение MeshSDFType::EComputeModes::NarrowBand_SpatialFloodFill
154 Объявляет — double UseGridCellSize = GetSafeCellSize(2*UnsignedOffset + SourceSpatial->GetBoundingBox().MaxDim(), GridCellSize, 2);
155 Записывает в ComputedSDF.CellSize значение (float)UseGridCellSize
156 Записывает в NarrowBandMaxDistance значение UnsignedOffset + ComputedSDF.CellSize
157 Записывает в ComputedSDF.NarrowBandMaxDistance значение NarrowBandMaxDistance
158 Записывает в ComputedSDF.ExactBandWidth значение FMath::CeilToInt32(ComputedSDF.NarrowBandMaxDistance / ComputedSDF.CellSize)
161 Объявляет — double AvgEdgeLen = TMeshQueries<TriangleMeshType>::AverageEdgeLength(*Source);
162 Если (!ComputedSDF.ShouldUseSpatial(ComputedSDF.ExactBandWidth, ComputedSDF.CellSize, AvgEdgeLen))
164   Записывает в ComputedSDF.Spatial значение nullptr
165   Записывает в ComputedSDF.ComputeMode значение MeshSDFType::EComputeModes::NarrowBandOnly
169 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Geometry_Morphology_FirstPass_ComputeSDF)
170 Вызывает ComputedSDF.Compute(SourceSpatial->GetBoundingBox())
173 Объявляет — TTriLinearGridInterpolant<MeshSDFType> Interpolant = ComputedSDF.MakeInterpolant();
175 Записывает в MarchingCubes.IsoValue значение SignedOffset
176 Если (bUseCustomBounds)
178   Записывает в MarchingCubes.Bounds значение CustomBounds
180 Иначе
182   Записывает в MarchingCubes.Bounds значение SourceSpatial->GetBoundingBox()
183   Вызывает MarchingCubes.Bounds.Expand(GridCellSize)
184   Если (MarchingCubes.IsoValue < 0)
186     Вызывает MarchingCubes.Bounds.Expand(ComputedSDF.NarrowBandMaxDistance)
189 Записывает в MarchingCubes.RootMode значение ERootfindingModes::SingleLerp
190 Записывает в MarchingCubes.CubeSize значение GetSafeCellSize(MarchingCubes.Bounds.MaxDim(), MeshCellSize, 1)
192 Записывает в MarchingCubes.CancelF значение CancelF
194 Если (CancelF())
196   Завершает вызов без значения
199 Записывает в MarchingCubes.Implicit значение [Interpolant](const FVector3d& Pt) { return -Interpolant.Value(Pt); }
203 Записывает в MarchingCubes.bEnableValueCaching значение false
206 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Geometry_Morphology_FirstPass_GenerateMesh)
207 Вызывает MarchingCubes.Generate()
212 Записывает в MarchingCubes.Implicit значение nullptr
```

<a id="sym-1436370"></a>

## UE::Geometry::TImplicitMorphology::ComputeFirstPass::__anon0baa773a0202

Source/Runtime/GeometryCore/Public/Implicit/Morphology.h, строка 200 · function

```
UE::Geometry::TImplicitMorphology::ComputeFirstPass::__anon0baa773a0202(const FVector3d& Pt)
```

Лямбда AST · строки 200–202

```
199 Захват лямбды — [Interpolant]
201 Возвращает -Interpolant.Value(Pt)
```

<a id="sym-1436371"></a>

## UE::Geometry::TImplicitMorphology::ComputeSecondPass

Source/Runtime/GeometryCore/Public/Implicit/Morphology.h, строка 215 · function

```
void UE::Geometry::TImplicitMorphology::ComputeSecondPass(double UnsignedOffset,double SignedOffset)
```

AST · строки 215–311

```
217 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Geometry_Morphology_SecondPass)
219 Операция — typedef TMeshSDF<TIndexVectorMeshArrayAdapter<FIndex3i, double, FVector3d>> MeshSDFType;
221 Если (MarchingCubes.Triangles.Num() == 0)
223   Вызывает MarchingCubes.Reset()
224   Завершает вызов без значения
227 Объявляет — TIndexVectorMeshArrayAdapter<FIndex3i, double, FVector3d> MCAdapter(&MarchingCubes.Vertices, &MarchingCubes.Triangles);
228 Объявляет — TMeshAABBTree3<TIndexVectorMeshArrayAdapter<FIndex3i, double, FVector3d>> SecondSpatial(&MCAdapter, false);
230 Объявляет — FAxisAlignedBox3d Bounds = MarchingCubes.Bounds;
231 Если (!bUseCustomBounds)
233   Вызывает Bounds.Expand(MeshCellSize)
236 Объявляет — MeshSDFType SecondSDF;
237 Записывает в SecondSDF.Mesh значение &MCAdapter
240 Объявляет — double UseGridCellSize = GetSafeCellSize(2*UnsignedOffset + Bounds.MaxDim(), GridCellSize, 2);
242 Записывает в SecondSDF.CellSize значение (float)UseGridCellSize
243 Записывает в SecondSDF.Spatial значение nullptr
246 Записывает в SecondSDF.NarrowBandMaxDistance значение UnsignedOffset + SecondSDF.CellSize
247 Записывает в SecondSDF.ExactBandWidth значение FMath::CeilToInt32(SecondSDF.NarrowBandMaxDistance / SecondSDF.CellSize)
249 Если (SecondSDF.ExactBandWidth > 1)
251   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Geometry_Morphology_SecondPass_BuildSpatial)
252   Вызывает SecondSpatial.Build()
253   Записывает в SecondSDF.Spatial значение &SecondSpatial
254   Записывает в SecondSDF.ComputeMode значение MeshSDFType::EComputeModes::NarrowBand_SpatialFloodFill
255   Если (!bUseCustomBounds)
257     Записывает в Bounds значение SecondSpatial.GetBoundingBox()
260 Иначе
262   Записывает в SecondSDF.ComputeMode значение MeshSDFType::EComputeModes::NarrowBandOnly
266 Если (CancelF())
268   Завершает вызов без значения
272 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Geometry_Morphology_SecondPass_ComputeSDF)
273 Вызывает SecondSDF.Compute(Bounds)
275 Объявляет — TTriLinearGridInterpolant<MeshSDFType> Interpolant = SecondSDF.MakeInterpolant();
277 Вызывает MarchingCubes.Reset()
278 Записывает в MarchingCubes.IsoValue значение SignedOffset
279 Записывает в MarchingCubes.Bounds значение Bounds
280 Если (!bUseCustomBounds)
282   Вызывает MarchingCubes.Bounds.Expand(UseGridCellSize)
283   Если (MarchingCubes.IsoValue < 0)
285     Вызывает MarchingCubes.Bounds.Expand(NarrowBandMaxDistance)
288   Записывает в MarchingCubes.CubeSize значение GetSafeCellSize(MarchingCubes.Bounds.MaxDim(), MarchingCubes.CubeSize, 1)
292 Если (CancelF())
294   Завершает вызов без значения
297 Записывает в MarchingCubes.Implicit значение [Interpolant](const FVector3d& Pt) { return -Interpolant.Value(Pt); }
301 Записывает в MarchingCubes.bEnableValueCaching значение false
304 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Geometry_Morphology_SecondPass_GenerateMesh)
305 Вызывает MarchingCubes.Generate()
310 Записывает в MarchingCubes.Implicit значение nullptr
```

<a id="sym-1436372"></a>

## UE::Geometry::TImplicitMorphology::ComputeSecondPass::__anon0baa773a0302

Source/Runtime/GeometryCore/Public/Implicit/Morphology.h, строка 298 · function

```
UE::Geometry::TImplicitMorphology::ComputeSecondPass::__anon0baa773a0302(const FVector3d& Pt)
```

Лямбда AST · строки 298–300

```
297 Захват лямбды — [Interpolant]
299 Возвращает -Interpolant.Value(Pt)
```

<a id="sym-1436373"></a>

## UE::Geometry::TImplicitMorphology::GetSafeCellSize

Source/Runtime/GeometryCore/Public/Implicit/Morphology.h, строка 320 · function

```
double UE::Geometry::TImplicitMorphology::GetSafeCellSize(double BoundsWidth,double InitialCellSize,int32 ExtraCellCount)
```

AST · строки 320–330

```
322 Если (BoundsWidth + (double)ExtraCellCount * InitialCellSize > InitialCellSize * (double)MaxTargetVoxelCount)
324   Возвращает BoundsWidth / (double)(MaxTargetVoxelCount - ExtraCellCount)
326 Иначе
328   Возвращает InitialCellSize
```

<a id="sym-1436374"></a>

## UE::Geometry::PointTriangleDistance

Source/Runtime/GeometryCore/Public/Implicit/SDFCalculationUtils.h, строка 19 · prototype

```
double UE::Geometry::PointTriangleDistance(const FVector3d & x0,const FVector3d & x1,const FVector3d & x2,const FVector3d & x3)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433591)

<a id="sym-1436375"></a>

## UE::Geometry::PointTriangleDistance

Source/Runtime/GeometryCore/Public/Implicit/SDFCalculationUtils.h, строка 21 · prototype

```
float UE::Geometry::PointTriangleDistance(const FVector3f & x0,const FVector3f & x1,const FVector3f & x2,const FVector3f & x3)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433592)

<a id="sym-1436376"></a>

## UE::Geometry::PointInTriangle2d

Source/Runtime/GeometryCore/Public/Implicit/SDFCalculationUtils.h, строка 24 · prototype

```
bool UE::Geometry::PointInTriangle2d(double X0,double Y0,double X1,double Y1,double X2,double Y2,double X3,double Y3,double & A,double & B,double & C)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433593)

<a id="sym-1436377"></a>

## UE::Geometry::PointSegmentDistance

Source/Runtime/GeometryCore/Public/Implicit/SDFCalculationUtils.h, строка 28 · function

```
RealType UE::Geometry::PointSegmentDistance(const TVector<RealType> & x0,const TVector<RealType> & x1,const TVector<RealType> & x2)
```

AST · строки 28–44

```
30 Объявляет — TVector<RealType> DX = x2 - x1;
31 Объявляет — RealType m2 = DX.SquaredLength();
33 Объявляет — RealType s12 = (DX.Dot(x2 - x0) / m2);
34 Если (s12 < 0)
36   Записывает в s12 значение 0
38 Иначе
38   Если (s12 > 1)
40     Записывает в s12 значение 1
43 Возвращает Distance(x0, s12*x1 + (1.0 - s12)*x2)
```

<a id="sym-1436378"></a>

## UE::Geometry::Orientation

Source/Runtime/GeometryCore/Public/Implicit/SDFCalculationUtils.h, строка 50 · function

```
int UE::Geometry::Orientation(RealType X1,RealType Y1,RealType X2,RealType Y2,RealType & TwiceSignedArea)
```

AST · строки 50–60

```
52 Записывает в TwiceSignedArea значение Y1 * X2 - X1 * Y2
53 Если (TwiceSignedArea > 0)
53   Возвращает 1
54 Иначе
54   Если (TwiceSignedArea < 0)
54     Возвращает -1
55   Иначе
55     Если (Y2 > Y1)
55       Возвращает 1
56     Иначе
56       Если (Y2 < Y1)
56         Возвращает -1
57       Иначе
57         Если (X1 > X2)
57           Возвращает 1
58         Иначе
58           Если (X1 < X2)
58             Возвращает -1
59           Иначе
59             Возвращает 0
```

<a id="sym-1436379"></a>

## UE::Geometry::TImplicitSolidify::TImplicitSolidify

Source/Runtime/GeometryCore/Public/Implicit/Solidify.h, строка 26 · function

```
UE::Geometry::TImplicitSolidify::TImplicitSolidify(const TriangleMeshType * Source=nullptr,TMeshAABBTree3<TriangleMeshType> * SourceSpatial=nullptr,TFastWindingTree<TriangleMeshType> * SourceWinding=nullptr)
```

AST · строки 26–29

```
27 Инициализирует — : Source(Source), SourceSpatial(SourceSpatial), SourceWinding(SourceWinding)
28 Пустое тело функции.
```

<a id="sym-1436380"></a>

## UE::Geometry::TImplicitSolidify::SetCellSizeAndExtendBounds

Source/Runtime/GeometryCore/Public/Implicit/Solidify.h, строка 63 · function

```
void UE::Geometry::TImplicitSolidify::SetCellSizeAndExtendBounds(FAxisAlignedBox3d Bounds,double ExtendBoundsIn,int TargetOutputVoxelCount)
```

AST · строки 63–67

```
65 Записывает в ExtendBounds значение !bUseCustomBounds ? ExtendBoundsIn : 0.0
66 Записывает в MeshCellSize значение (Bounds.MaxDim() + ExtendBounds * 2.0) / double(TargetOutputVoxelCount)
```

<a id="sym-1436381"></a>

## UE::Geometry::TImplicitSolidify::__anon3de94b6d0102

Source/Runtime/GeometryCore/Public/Implicit/Solidify.h, строка 71 · function

```
UE::Geometry::TImplicitSolidify::__anon3de94b6d0102()
```

Лямбда AST · строки 71–73

```
70 Захват лямбды — []
72 Возвращает false
```

<a id="sym-1436382"></a>

## UE::Geometry::TImplicitSolidify::Validate

Source/Runtime/GeometryCore/Public/Implicit/Solidify.h, строка 84 · function

```
bool UE::Geometry::TImplicitSolidify::Validate()
```

AST · строки 84–90

```
86 Объявляет — bool bValidMeshAndSpatial = Source != nullptr && SourceSpatial != nullptr && SourceSpatial->IsValid(false);
87 Объявляет — bool bValidWinding = SourceWinding != nullptr;
88 Объявляет — bool bValidParams = SurfaceSearchSteps >= 0 && MeshCellSize > 0 && FMath::IsFinite(MeshCellSize);
89 Возвращает bValidMeshAndSpatial && bValidWinding && bValidParams
```

<a id="sym-1436383"></a>

## UE::Geometry::TImplicitSolidify::Generate

Source/Runtime/GeometryCore/Public/Implicit/Solidify.h, строка 95 · function

```
const FMeshShapeGenerator & UE::Geometry::TImplicitSolidify::Generate()
```

Границы Ctags · строки 95–155

```
97 Вызывает MarchingCubes.Reset()
98 Если (!ensure(Validate()))
101   Возвращает MarchingCubes
104 Объявляет — FAxisAlignedBox3d UseBounds = bUseCustomBounds ? CustomBounds : SourceSpatial->GetBoundingBox();
105 Если (!bUseCustomBounds)
107   Вызывает UseBounds.Expand(ExtendBounds)
110 Записывает в MarchingCubes.CubeSize значение MeshCellSize
112 Записывает в MarchingCubes.Bounds значение UseBounds
114 Если (bSolidAtBoundaries)
116   Вызывает MarchingCubes.Bounds.Expand(MeshCellSize * .1)
119 Записывает в MarchingCubes.RootMode значение ERootfindingModes::Bisection
120 Записывает в MarchingCubes.RootModeSteps значение SurfaceSearchSteps
121 Записывает в MarchingCubes.IsoValue значение WindingThreshold
122 Записывает в MarchingCubes.CancelF значение CancelF
124 Если (bSolidAtBoundaries)
126   Записывает в MarchingCubes.Implicit значение [this, UseBounds](const FVector3d& Pos) { return UseBounds.Contains(Pos) ? SourceWinding->FastWindingNumber(Pos) : -(WindingThreshold + 1); }
131 Иначе
133   Записывает в MarchingCubes.Implicit значение [this](const FVector3d& Pos) { return SourceWinding->FastWindingNumber(Pos); }
139 Объявляет — TArray<FVector3d> MCSeeds;
140 Перебор — for ( int32 VertIdx : Source->VertexIndicesItr() )
142   Объявляет — FVector3d Vertex = Source->GetVertex(VertIdx);
147   Если (MarchingCubes.Bounds.Contains(Vertex))
149     Вызывает MCSeeds.Add(Vertex)
152 Вызывает MarchingCubes.GenerateContinuation(MCSeeds)
154 Возвращает MarchingCubes
```

<a id="sym-1436384"></a>

## UE::Geometry::TImplicitSolidify::Generate::__anon3de94b6d0202

Source/Runtime/GeometryCore/Public/Implicit/Solidify.h, строка 127 · function

```
UE::Geometry::TImplicitSolidify::Generate::__anon3de94b6d0202(const FVector3d& Pos)
```

Лямбда AST · строки 127–129

```
126 Захват лямбды — [this, UseBounds]
128 Возвращает UseBounds.Contains(Pos) ? SourceWinding->FastWindingNumber(Pos) : -(WindingThreshold + 1)
```

<a id="sym-1436385"></a>

## UE::Geometry::TImplicitSolidify::Generate::__anon3de94b6d0302

Source/Runtime/GeometryCore/Public/Implicit/Solidify.h, строка 134 · function

```
UE::Geometry::TImplicitSolidify::Generate::__anon3de94b6d0302(const FVector3d& Pos)
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — [this]
135 Возвращает SourceWinding->FastWindingNumber(Pos)
```

<a id="sym-1436386"></a>

## UE::Geometry::FWindingNumberBasedSolidify::FWindingNumberBasedSolidify

Source/Runtime/GeometryCore/Public/Implicit/Solidify.h, строка 171 · function

```
UE::Geometry::FWindingNumberBasedSolidify::FWindingNumberBasedSolidify(TUniqueFunction<double (const FVector3d &)> WindingFunctionIn,const FAxisAlignedBox3d & BoundsIn,const TArray<FVector3d> & SeedPointsIn)
```

AST · строки 171–179

```
176 Записывает в this->WindingFunction значение MoveTemp(WindingFunctionIn)
177 Записывает в this->FunctionBounds значение BoundsIn
178 Записывает в this->SeedPoints значение SeedPointsIn
```

<a id="sym-1436387"></a>

## UE::Geometry::FWindingNumberBasedSolidify::~FWindingNumberBasedSolidify

Source/Runtime/GeometryCore/Public/Implicit/Solidify.h, строка 181 · prototype

```
UE::Geometry::FWindingNumberBasedSolidify::~FWindingNumberBasedSolidify()
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1436388"></a>

## UE::Geometry::FWindingNumberBasedSolidify::__anon3de94b6d0402

Source/Runtime/GeometryCore/Public/Implicit/Solidify.h, строка 188 · function

```
UE::Geometry::FWindingNumberBasedSolidify::__anon3de94b6d0402(const FVector3d& Pos)
```

Лямбда AST · строки 188–188

```
188 Захват лямбды — []
188 Возвращает 0.0
```

<a id="sym-1436389"></a>

## UE::Geometry::FWindingNumberBasedSolidify::SetCellSizeAndExtendBounds

Source/Runtime/GeometryCore/Public/Implicit/Solidify.h, строка 214 · function

```
void UE::Geometry::FWindingNumberBasedSolidify::SetCellSizeAndExtendBounds(const FAxisAlignedBox3d & Bounds,double ExtendBoundsIn,int TargetOutputVoxelCount)
```

AST · строки 214–218

```
216 Записывает в ExtendBounds значение ExtendBoundsIn
217 Записывает в MeshCellSize значение (Bounds.MaxDim() + ExtendBounds * 2.0) / double(TargetOutputVoxelCount)
```

<a id="sym-1436390"></a>

## UE::Geometry::FWindingNumberBasedSolidify::__anon3de94b6d0502

Source/Runtime/GeometryCore/Public/Implicit/Solidify.h, строка 222 · function

```
UE::Geometry::FWindingNumberBasedSolidify::__anon3de94b6d0502()
```

Лямбда AST · строки 222–224

```
221 Захват лямбды — []
223 Возвращает false
```

<a id="sym-1436391"></a>

## UE::Geometry::FWindingNumberBasedSolidify::Validate

Source/Runtime/GeometryCore/Public/Implicit/Solidify.h, строка 235 · function

```
bool UE::Geometry::FWindingNumberBasedSolidify::Validate()
```

AST · строки 235–239

```
237 Объявляет — bool bValidParams = SurfaceSearchSteps >= 0 && MeshCellSize > 0 && FMath::IsFinite(MeshCellSize);
238 Возвращает bValidParams
```

<a id="sym-1436392"></a>

## UE::Geometry::FWindingNumberBasedSolidify::Generate

Source/Runtime/GeometryCore/Public/Implicit/Solidify.h, строка 244 · function

```
const FMeshShapeGenerator & UE::Geometry::FWindingNumberBasedSolidify::Generate()
```

Границы Ctags · строки 244–294

```
246 Вызывает MarchingCubes.Reset()
247 Если (!ensure(Validate()))
250   Возвращает MarchingCubes
253 Объявляет — FAxisAlignedBox3d InternalBounds = FunctionBounds;
254 Вызывает InternalBounds.Expand(ExtendBounds)
256 Записывает в MarchingCubes.CubeSize значение MeshCellSize
258 Записывает в MarchingCubes.Bounds значение InternalBounds
261 Если (bSolidAtBoundaries)
263   Вызывает MarchingCubes.Bounds.Expand(MeshCellSize * .1)
266 Записывает в MarchingCubes.RootMode значение ERootfindingModes::Bisection
267 Записывает в MarchingCubes.RootModeSteps значение SurfaceSearchSteps
268 Записывает в MarchingCubes.IsoValue значение WindingThreshold
269 Записывает в MarchingCubes.CancelF значение CancelF
271 Если (bSolidAtBoundaries)
273   Записывает в MarchingCubes.Implicit значение [this, InternalBounds](const FVector3d& Pos) { return InternalBounds.Contains(Pos) ? WindingFunction(Pos) : -(WindingThreshold + 1); }
278 Иначе
280   Записывает в MarchingCubes.Implicit значение [this](const FVector3d& Pos) { return WindingFunction(Pos); }
286 Объявляет — TArray<TVector<double>> MCSeeds;
287 Перебор — for ( const FVector3d& SeedPoint : SeedPoints )
289   Вызывает MCSeeds.Add(SeedPoint)
291 Вызывает MarchingCubes.GenerateContinuation(MCSeeds)
293 Возвращает MarchingCubes
```

<a id="sym-1436393"></a>

## UE::Geometry::FWindingNumberBasedSolidify::Generate::__anon3de94b6d0602

Source/Runtime/GeometryCore/Public/Implicit/Solidify.h, строка 274 · function

```
UE::Geometry::FWindingNumberBasedSolidify::Generate::__anon3de94b6d0602(const FVector3d& Pos)
```

Лямбда AST · строки 274–276

```
273 Захват лямбды — [this, InternalBounds]
275 Возвращает InternalBounds.Contains(Pos) ? WindingFunction(Pos) : -(WindingThreshold + 1)
```

<a id="sym-1436394"></a>

## UE::Geometry::FWindingNumberBasedSolidify::Generate::__anon3de94b6d0702

Source/Runtime/GeometryCore/Public/Implicit/Solidify.h, строка 281 · function

```
UE::Geometry::FWindingNumberBasedSolidify::Generate::__anon3de94b6d0702(const FVector3d& Pos)
```

Лямбда AST · строки 281–283

```
280 Захват лямбды — [this]
282 Возвращает WindingFunction(Pos)
```

<a id="sym-1436395"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::__anon44a7f8300102

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 113 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::__anon44a7f8300102()
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — []
114 Возвращает false
```

<a id="sym-1436396"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::FScatterCounter::FScatterCounter

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 136 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::FScatterCounter::FScatterCounter(const FVector3i & Dims,bool bInitParallel)
```

AST · строки 136–147

```
137 Инициализирует — : MyLayout(Dims)
139 Объявляет — const FVector3i BlockDims = MyLayout::GetBlockDimensions();
140 Объявляет — const int32 NumBlocks = BlockDims[0] * BlockDims[1] * BlockDims[2];
141 Вызывает NumObjectsPerBlock.SetNum(NumBlocks)
142 Объявляет — std::atomic<int>* PerBlock = NumObjectsPerBlock.GetData();
143 Вызывает ParallelFor(NumBlocks, [PerBlock](int32 id) { PerBlock[id] = 0; }, !bInitParallel)
```

<a id="sym-1436397"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::FScatterCounter::FScatterCounter::__anon44a7f8300202

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 144 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::FScatterCounter::FScatterCounter::__anon44a7f8300202(int32 id)
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — [PerBlock]
145 Записывает в PerBlock[id] значение 0
```

<a id="sym-1436398"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::FScatterCounter::AtomicIncrement

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 150 · function

```
void UE::Geometry::TSparseNarrowBandMeshSDF::FScatterCounter::AtomicIncrement(const int32 BlockIndex)
```

AST · строки 150–154

```
152 Объявляет — std::atomic<int>& NumObjects = NumObjectsPerBlock.GetData()[BlockIndex];
153 Вызывает NumObjects.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1436399"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::FTriIDBlockGrid::FTriIDBlockGrid

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 164 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::FTriIDBlockGrid::FTriIDBlockGrid(const FScatterCounter & TriCounter,bool bInitParallel)
```

AST · строки 164–180

```
165 Инициализирует — : MyLayout(TriCounter.GetDimensions())
167 Объявляет — const FVector3i DimAsBlocks = MyLayout::GetBlockDimensions();
168 Объявляет — const int32 NumBlocks = DimAsBlocks.X * DimAsBlocks.Y * DimAsBlocks.Z;
169 Вызывает TrisInBlock.SetNum(NumBlocks)
170 Вызывает PerBlockNum.SetNum(NumBlocks)
171 Объявляет — const std::atomic<int>* PerBlockCounted = TriCounter.NumObjectsPerBlock.GetData();
172 Объявляет — std::atomic<int>* SizePerBlock = PerBlockNum.GetData();
173 Вызывает ParallelFor(NumBlocks, [this, SizePerBlock, PerBlockCounted, &TriCounter](int32 id) { TArray<int32>& Tris = TrisInBlock[id]; const int32 n = PerBlockCounted[id]; Tris.AddUninitialized(n); SizePerBlock[id] = 0; }, !bInitParallel)
```

<a id="sym-1436400"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::FTriIDBlockGrid::FTriIDBlockGrid::__anon44a7f8300302

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 174 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::FTriIDBlockGrid::FTriIDBlockGrid::__anon44a7f8300302(int32 id)
```

Лямбда AST · строки 174–179

```
173 Захват лямбды — [this, SizePerBlock, PerBlockCounted, &TriCounter]
175 Объявляет — TArray<int32>& Tris = TrisInBlock[id];
176 Объявляет — const int32 n = PerBlockCounted[id];
177 Вызывает Tris.AddUninitialized(n)
178 Записывает в SizePerBlock[id] значение 0
```

<a id="sym-1436401"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::FTriIDBlockGrid::AddTriID

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 184 · function

```
void UE::Geometry::TSparseNarrowBandMeshSDF::FTriIDBlockGrid::AddTriID(const int32 & BlockIndex,const int32 & TriId)
```

AST · строки 184–191

```
186 Объявляет — TArray<int32>& Tris = TrisInBlock.GetData()[BlockIndex];
187 Объявляет — std::atomic<int>& Num = PerBlockNum.GetData()[BlockIndex];
189 Объявляет — int32 i = Num.fetch_add(1, std::memory_order_relaxed);
189 Операция — ;
190 Записывает в Tris.GetData()[i] значение TriId
```

<a id="sym-1436402"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::FTriIDBlockGrid::GetOccupiedBlockIDs

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 192 · function

```
TArray<int32> UE::Geometry::TSparseNarrowBandMeshSDF::FTriIDBlockGrid::GetOccupiedBlockIDs() const
```

AST · строки 192–214

```
194 Объявляет — const int32 NumBlocks = TrisInBlock.Num();
195 Объявляет — int32 NumBlocksWithTris = 0;
196 Цикл — for (int32 i = 0; i < NumBlocks; ++i)
198   Если (TrisInBlock[i].Num() != 0)
200     Операция — NumBlocksWithTris++
204 Объявляет — TArray<int32> TmpArray;
205 Вызывает TmpArray.Reserve(NumBlocksWithTris)
206 Цикл — for (int32 i = 0; i < NumBlocks; ++i)
208   Если (TrisInBlock[i].Num() != 0)
210     Вызывает TmpArray.Add(i)
213 Возвращает TmpArray
```

<a id="sym-1436403"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::FTriBBox::IsValid

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 225 · function

```
bool UE::Geometry::TSparseNarrowBandMeshSDF::FTriBBox::IsValid() const
```

AST · строки 225–228

```
227 Возвращает ((BoxMax[0] >= BoxMin[0]) && (BoxMax[1] >= BoxMin[1]) && (BoxMax[2] >= BoxMin[2]))
```

<a id="sym-1436404"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::FTriBBox::Clamp

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 231 · function

```
void UE::Geometry::TSparseNarrowBandMeshSDF::FTriBBox::Clamp(const FVector3i & OtherMin,const FVector3i & OtherMax)
```

AST · строки 231–240

```
233 Записывает в BoxMin[0] значение FMath::Clamp(BoxMin[0], OtherMin[0], OtherMax[0])
234 Записывает в BoxMin[1] значение FMath::Clamp(BoxMin[1], OtherMin[1], OtherMax[1])
235 Записывает в BoxMin[2] значение FMath::Clamp(BoxMin[2], OtherMin[2], OtherMax[2])
237 Записывает в BoxMax[0] значение FMath::Clamp(BoxMax[0], OtherMin[0], OtherMax[0])
238 Записывает в BoxMax[1] значение FMath::Clamp(BoxMax[1], OtherMin[1], OtherMax[1])
239 Записывает в BoxMax[2] значение FMath::Clamp(BoxMax[2], OtherMin[2], OtherMax[2])
```

<a id="sym-1436405"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::TSparseNarrowBandMeshSDF

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 250 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::TSparseNarrowBandMeshSDF(const TriangleMeshType * Mesh=nullptr,float CellSize=1.f,TMeshAABBTree3<TriangleMeshType> * Spatial=nullptr)
```

AST · строки 250–256

```
254 Инициализирует — : Mesh(Mesh), Spatial(Spatial), CellSize(CellSize)
255 Пустое тело функции.
```

<a id="sym-1436406"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::MakeInterpolant

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 258 · function

```
TTriLinearGridInterpolant<TSparseNarrowBandMeshSDF> UE::Geometry::TSparseNarrowBandMeshSDF::MakeInterpolant()
```

AST · строки 258–261

```
260 Возвращает TTriLinearGridInterpolant<TSparseNarrowBandMeshSDF>(this, (FVector3d)GridOrigin, CellSize, Dimensions())
```

<a id="sym-1436407"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::ShouldUseSpatial

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 272 · function

```
bool UE::Geometry::TSparseNarrowBandMeshSDF::ShouldUseSpatial(int32 ExactCells,double CellSize,double AvgEdgeLen)
```

AST · строки 272–277

```
274 Объявляет — double EdgesPerCell = CellSize / AvgEdgeLen;
275 Объявляет — double EdgesPerBand = ExactCells * EdgesPerCell;
276 Возвращает ExactCells > 1 && EdgesPerBand >= .25
```

<a id="sym-1436408"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::Validate

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 279 · function

```
bool UE::Geometry::TSparseNarrowBandMeshSDF::Validate(const FAxisAlignedBox3d & Bounds)
```

AST · строки 279–294

```
281 Если (Bounds.IsEmpty() || !FMath::IsFinite(Bounds.MaxDim()))
283   Возвращает false
285 Если (CellSize <= 0 || !FMath::IsFinite(CellSize))
287   Возвращает false
289 Если (ApproxMaxCellsPerDimension < 5)
291   Возвращает false
293 Возвращает true
```

<a id="sym-1436409"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::Compute

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 301 · function

```
bool UE::Geometry::TSparseNarrowBandMeshSDF::Compute(FAxisAlignedBox3d Bounds)
```

AST · строки 301–364

```
303 Если (!ensure(Validate(Bounds)))
305   Возвращает false
308 Если (!ensureMsgf(ExactBandWidth*2 < ApproxMaxCellsPerDimension, TEXT("Cannot request band wider than half the max cells per dimension")))
310   Записывает в ExactBandWidth значение FMath::Max(ApproxMaxCellsPerDimension/2-1, 1)
313 Объявляет — double MaxDim = MaxElement(Bounds.Max - Bounds.Min + ExpandBounds * 2.0);
314 Если (!ensureMsgf(MaxDim / CellSize <= ApproxMaxCellsPerDimension - 2 * ExactBandWidth, TEXT("SDF resolution clamped to avoid excessive memory use")))
316   Записывает в CellSize значение float ( MaxDim / (ApproxMaxCellsPerDimension - 2 * ExactBandWidth) )
317   Если (!ensure(CellSize > 0 && FMath::IsFinite(CellSize)))
319     Возвращает false
323 Объявляет — float fBufferWidth = float(ExactBandWidth) * CellSize;
324 Если (ComputeMode == EComputeModes::NarrowBand_SpatialFloodFill)
326   Записывает в fBufferWidth значение (float)FMath::Max(fBufferWidth, float(NarrowBandMaxDistance))
328 Записывает в GridOrigin значение (FVector3f)Bounds.Min - fBufferWidth * FVector3f::One() - (FVector3f)ExpandBounds
329 Объявляет — FVector3f max = (FVector3f)Bounds.Max + fBufferWidth * FVector3f::One() + (FVector3f)ExpandBounds;
330 Объявляет — int32 NI = (int32)((max.X - GridOrigin.X) / CellSize) + 1;
331 Объявляет — int32 NJ = (int32)((max.Y - GridOrigin.Y) / CellSize) + 1;
332 Объявляет — int32 NK = (int32)((max.Z - GridOrigin.Z) / CellSize) + 1;
335 Если (ComputeMode == EComputeModes::NarrowBand_SpatialFloodFill)
337   Если (!ensureMsgf(Spatial && NarrowBandMaxDistance != 0, TEXT("SweepingMeshSDF::Compute: must set Spatial data structure and band max distance")))
339     Возвращает false
341   Вызывает make_level_set3_parallel_floodfill(GridOrigin, CellSize, NI, NJ, NK, Grid, NarrowBandMaxDistance)
343 Иначе
345   Если (Spatial != nullptr)
347     Вызывает make_level_set3_parallel_spatial(GridOrigin, CellSize, NI, NJ, NK, Grid, ExactBandWidth)
349   Иначе
351     Вызывает make_level_set3_parallel(GridOrigin, CellSize, NI, NJ, NK, Grid, ExactBandWidth)
355 Если (bComputeSigns)
357   Вызывает update_signs(GridOrigin, CellSize, NI, NJ, NK, Grid, IntersectionsGrid)
361 Вызывает CleanupUnwanted()
363 Возвращает !CancelF()
```

<a id="sym-1436410"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::Dimensions

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 368 · function

```
FVector3i UE::Geometry::TSparseNarrowBandMeshSDF::Dimensions() const
```

Возвращает результат Grid.GetDimensions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–371

```
370 Возвращает Grid.GetDimensions()
```

<a id="sym-1436411"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::GetClosestTriGrid

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 374 · function

```
const FBlockedGrid3i & UE::Geometry::TSparseNarrowBandMeshSDF::GetClosestTriGrid() const
```

Границы Ctags · строки 374–378

```
376 Вызывает checkf(bWantClosestTriGrid, TEXT("Set bWantClosestTriGrid=true to return this value"))
377 Возвращает ClosestTriGrid
```

<a id="sym-1436412"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::GetIntersectionsGrid

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 381 · function

```
const FBlockedGrid3i & UE::Geometry::TSparseNarrowBandMeshSDF::GetIntersectionsGrid() const
```

Границы Ctags · строки 381–385

```
383 Вызывает checkf(bWantIntersectionsGrid, TEXT("Set bWantIntersectionsGrid=true to return this value"))
384 Возвращает IntersectionsGrid
```

<a id="sym-1436413"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::At

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 388 · function

```
float UE::Geometry::TSparseNarrowBandMeshSDF::At(int32 I,int32 J,int32 K) const
```

Возвращает результат Grid.GetValue с аргументами I, J, K. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–391

```
390 Возвращает Grid.GetValue(I, J, K)
```

<a id="sym-1436414"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::operator []

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 394 · function

```
float UE::Geometry::TSparseNarrowBandMeshSDF::operator [](const FVector3i & ijk) const
```

Возвращает результат Grid.GetValue с аргументами ijk. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–397

```
396 Возвращает Grid.GetValue(ijk)
```

<a id="sym-1436415"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::GetValue

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 400 · function

```
float UE::Geometry::TSparseNarrowBandMeshSDF::GetValue(const FVector3i & ijk) const
```

Возвращает результат Grid.GetValue с аргументами ijk. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–403

```
402 Возвращает Grid.GetValue(ijk)
```

<a id="sym-1436416"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::CellCenter

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 406 · function

```
FVector3f UE::Geometry::TSparseNarrowBandMeshSDF::CellCenter(int32 I,int32 J,int32 K) const
```

AST · строки 406–409

```
408 Возвращает cell_center(FVector3i(I, J, K))
```

<a id="sym-1436417"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::inclusive_loop_3d

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 417 · function

```
void UE::Geometry::TSparseNarrowBandMeshSDF::inclusive_loop_3d(const FVector3i & start,const FVector3i & inclusive_end,FunctorType func)
```

AST · строки 417–430

```
419 Объявляет — FVector3i ijk;
420 Цикл — for (ijk[2] = start[2]; ijk[2] <= inclusive_end[2]; ++ijk[2])
422   Цикл — for (ijk[1] = start[1]; ijk[1] <= inclusive_end[1]; ++ijk[1])
424     Цикл — for (ijk[0] = start[0]; ijk[0] <= inclusive_end[0]; ++ijk[0])
426       Вызывает func(ijk)
```

<a id="sym-1436418"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::cell_center

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 432 · function

```
FVector3f UE::Geometry::TSparseNarrowBandMeshSDF::cell_center(const FVector3i & IJK) const
```

AST · строки 432–437

```
434 Возвращает FVector3f((float)IJK.X * CellSize + GridOrigin[0], (float)IJK.Y * CellSize + GridOrigin[1], (float)IJK.Z * CellSize + GridOrigin[2])
```

<a id="sym-1436419"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::upper_bound

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 439 · function

```
float UE::Geometry::TSparseNarrowBandMeshSDF::upper_bound(const FVector3i & GridDimensions,float DX) const
```

AST · строки 439–442

```
441 Возвращает float(GridDimensions[0] + GridDimensions[1] + GridDimensions[2]) * DX
```

<a id="sym-1436420"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::update_signs

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 445 · function

```
void UE::Geometry::TSparseNarrowBandMeshSDF::update_signs(const FVector3f Origin,float DX,int32 NI,int32 NJ,int32 NK,FBlockedGrid3f & Distances,FBlockedGrid3i & IntersectionCountGrid)
```

AST · строки 445–518

```
448 Операция — typedef FBlockedGrid3f::BlockData3Type FloatBlockData3Type;
451 Если (IsInsideFunction)
454   Объявляет — TArray<FloatBlockData3Type*> DistanceBlocks = Distances.GetAllocatedBlocks();
455   Объявляет — const int32 NumBlocksAllocated = DistanceBlocks.Num();
458   Вызывает ParallelFor(NumBlocksAllocated, [this, &DistanceBlocks, &Distances, Origin, DX](int32 AllocatedBlockIdx) { FloatBlockData3Type& DistanceBlock = *DistanceBlocks[AllocatedBlockIdx]; const FVector3i BlockIJK = Distances.BlockIndexToBlockIJK(DistanceBlock.Id); const FVector3i BlockOrigin = FloatBlockData3Type::BlockSize * BlockIJK; const int32 ElemCount = FloatBlockData3Type::ElemCount; for (int32 LocalIndex = 0; LocalIndex < ElemCount; ++LocalIndex) { const FVector3i GridCoord = DistanceBlock.ToLocalIJK(LocalIndex) + BlockOrigin; const FVector3d Pos((float)GridCoord.X * DX + Origin[0], (float)GridCoord.Y * DX + Origin[1], (float)GridCoord.Z * DX + Origin[2]); if (this->IsInsideFunction(Pos)) { float& dist = DistanceBlock.At(LocalIndex); dist *= -1; } } }, !this->bUseParallel)
479   Если (CancelF())
481     Завершает вызов без значения
486   Объявляет — const int32 NumBlocks = Distances.GetNumBlocks();
487   Объявляет — const FVector3d BlockCenter(0.5 * DX * (double)FloatBlockData3Type::BlockSize);
488   Вызывает ParallelFor(NumBlocks, [this, &Distances, Origin, DX, BlockCenter](int32 BlockIndex) { const FVector3i BlockIJK = Distances.BlockIndexToBlockIJK(BlockIndex); if (!Distances.IsBlockAllocated(BlockIJK)) { const FVector3i BlockOrigin = FloatBlockData3Type::BlockSize * BlockIJK; const FVector3d BlockOriginPos((float)BlockOrigin.X * DX + Origin.X, (float)BlockOrigin.Y * DX + Origin.Y, (float)BlockOrigin.Z * DX + Origin.Z); const FVector3d Pos = BlockOriginPos + BlockCenter; if (this->IsInsideFunction(Pos)) { Distances.ProcessBlockDefaultValue(BlockIJK, [](float& value) {value = -value; }); } } }, !this->bUseParallel)
505 Иначе
509   Вызывает compute_intersections(Origin, DX, NI, NJ, NK, Distances, IntersectionCountGrid)
510   Если (CancelF())
512     Завершает вызов без значения
516   Вызывает compute_signs(NI, NJ, NK, IntersectionCountGrid, Distances)
```

<a id="sym-1436421"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::update_signs::__anon44a7f8300402

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 459 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::update_signs::__anon44a7f8300402(int32 AllocatedBlockIdx)
```

Лямбда AST · строки 459–477

```
458 Захват лямбды — [this, &DistanceBlocks, &Distances, Origin, DX]
461 Объявляет — FloatBlockData3Type& DistanceBlock = *DistanceBlocks[AllocatedBlockIdx];
463 Объявляет — const FVector3i BlockIJK = Distances.BlockIndexToBlockIJK(DistanceBlock.Id);
464 Объявляет — const FVector3i BlockOrigin = FloatBlockData3Type::BlockSize * BlockIJK;
466 Объявляет — const int32 ElemCount = FloatBlockData3Type::ElemCount;
467 Цикл — for (int32 LocalIndex = 0; LocalIndex < ElemCount; ++LocalIndex)
469   Объявляет — const FVector3i GridCoord = DistanceBlock.ToLocalIJK(LocalIndex) + BlockOrigin;
470   Объявляет — const FVector3d Pos((float)GridCoord.X * DX + Origin[0], (float)GridCoord.Y * DX + Origin[1], (float)GridCoord.Z * DX + Origin[2]);
471   Если (this->IsInsideFunction(Pos))
473     Объявляет — float& dist = DistanceBlock.At(LocalIndex);
474     Обновляет dist операцией *= с -1
```

<a id="sym-1436422"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::update_signs::__anon44a7f8300502

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 489 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::update_signs::__anon44a7f8300502(int32 BlockIndex)
```

Лямбда AST · строки 489–502

```
488 Захват лямбды — [this, &Distances, Origin, DX, BlockCenter]
490 Объявляет — const FVector3i BlockIJK = Distances.BlockIndexToBlockIJK(BlockIndex);
491 Если (!Distances.IsBlockAllocated(BlockIJK))
493   Объявляет — const FVector3i BlockOrigin = FloatBlockData3Type::BlockSize * BlockIJK;
494   Объявляет — const FVector3d BlockOriginPos((float)BlockOrigin.X * DX + Origin.X, (float)BlockOrigin.Y * DX + Origin.Y, (float)BlockOrigin.Z * DX + Origin.Z);
495   Объявляет — const FVector3d Pos = BlockOriginPos + BlockCenter;
496   Если (this->IsInsideFunction(Pos))
498     Вызывает Distances.ProcessBlockDefaultValue(BlockIJK, [](float& value) {value = -value; })
```

<a id="sym-1436423"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::update_signs::__anon44a7f8300502::__anon44a7f8300602

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 498 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::update_signs::__anon44a7f8300502::__anon44a7f8300602(float& value)
```

Лямбда AST · строки 498–498

```
498 Захват лямбды — []
498 Записывает в value значение -value
```

<a id="sym-1436424"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::compute_tri_bboxes

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 522 · function

```
TArray<FTriBBox> UE::Geometry::TSparseNarrowBandMeshSDF::compute_tri_bboxes(FVector3f Origin,float DX,int32 NI,int32 NJ,int32 NK,int32 ExactBand)
```

AST · строки 522–560

```
524 Объявляет — const double invdx = 1.0 / DX;
525 Объявляет — const FVector3d org((double)Origin[0], (double)Origin[1], (double)Origin[2]);
527 Объявляет — TArray<FTriBBox> TriBBoxes;
527 Вызывает TriBBoxes.SetNum(Mesh->MaxTriangleID())
529 Объявляет — auto ComputeTriBoundingBox = [this, ExactBand, NI, NJ, NK, invdx, org](const int32 TID, FVector3i& BBMin, FVector3i& BBMax) { FVector3d xp = FVector3d::Zero(), xq = FVector3d::Zero(), xr = FVector3d::Zero(); Mesh->GetTriVertices(TID, xp, xq, xr); // real IJK coordinates of xp/xq/xr const FVector3d fp = (xp - org) * invdx; const FVector3d fq = (xq - org) * invdx; const FVector3d fr = (xr - org) * invdx; // clamped integer bounding box of triangle plus/minus exact-band BBMin[0] = FMath::Clamp(((int)FMath::Min3(fp[0], fq[0], fr[0])) - ExactBand, 0, NI - 1); BBMin[1] = FMath::Clamp(((int)FMath::Min3(fp[1], fq[1], fr[1])) - ExactBand, 0, NJ - 1); BBMin[2] = FMath::Clamp(((int)FMath::Min3(fp[2], fq[2], fr[2])) - ExactBand, 0, NK - 1); BBMax[0] = FMath::Clamp(((int)FMath::Max3(fp[0], fq[0], fr[0])) + ExactBand + 1, 0, NI - 1); BBMax[1] = FMath::Clamp(((int)FMath::Max3(fp[1], fq[1], fr[1])) + ExactBand + 1, 0, NJ - 1); BBMax[2] = FMath::Clamp(((int)FMath::Max3(fp[2], fq[2], fr[2])) + ExactBand + 1, 0, NK - 1); };
550 Вызывает ParallelFor(Mesh->MaxTriangleID(), [this, &ComputeTriBoundingBox, &TriBBoxes](int TID) { if (!Mesh->IsTriangle(TID)) return; // skipped BBoxes will be left in 'bbox.IsInvalid() == true' state FVector3i& BoxMin = TriBBoxes.GetData()[TID].BoxMin; FVector3i& BoxMax = TriBBoxes.GetData()[TID].BoxMax; ComputeTriBoundingBox(TID, BoxMin, BoxMax); })
559 Возвращает TriBBoxes
```

<a id="sym-1436425"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::compute_tri_bboxes::__anon44a7f8300702

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 530 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::compute_tri_bboxes::__anon44a7f8300702(const int32 TID, FVector3i& BBMin, FVector3i& BBMax)
```

Лямбда AST · строки 530–548

```
529 Захват лямбды — [this, ExactBand, NI, NJ, NK, invdx, org]
531 Объявляет — FVector3d xp = FVector3d::Zero(), xq = FVector3d::Zero(), xr = FVector3d::Zero();
532 Вызывает Mesh->GetTriVertices(TID, xp, xq, xr)
536 Объявляет — const FVector3d fp = (xp - org) * invdx;
537 Объявляет — const FVector3d fq = (xq - org) * invdx;
538 Объявляет — const FVector3d fr = (xr - org) * invdx;
541 Записывает в BBMin[0] значение FMath::Clamp(((int)FMath::Min3(fp[0], fq[0], fr[0])) - ExactBand, 0, NI - 1)
542 Записывает в BBMin[1] значение FMath::Clamp(((int)FMath::Min3(fp[1], fq[1], fr[1])) - ExactBand, 0, NJ - 1)
543 Записывает в BBMin[2] значение FMath::Clamp(((int)FMath::Min3(fp[2], fq[2], fr[2])) - ExactBand, 0, NK - 1)
545 Записывает в BBMax[0] значение FMath::Clamp(((int)FMath::Max3(fp[0], fq[0], fr[0])) + ExactBand + 1, 0, NI - 1)
546 Записывает в BBMax[1] значение FMath::Clamp(((int)FMath::Max3(fp[1], fq[1], fr[1])) + ExactBand + 1, 0, NJ - 1)
547 Записывает в BBMax[2] значение FMath::Clamp(((int)FMath::Max3(fp[2], fq[2], fr[2])) + ExactBand + 1, 0, NK - 1)
```

<a id="sym-1436426"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::compute_tri_bboxes::__anon44a7f8300802

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 551 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::compute_tri_bboxes::__anon44a7f8300802(int TID)
```

Лямбда AST · строки 551–557

```
550 Захват лямбды — [this, &ComputeTriBoundingBox, &TriBBoxes]
552 Если (!Mesh->IsTriangle(TID))
552   Завершает вызов без значения
554 Объявляет — FVector3i& BoxMin = TriBBoxes.GetData()[TID].BoxMin;
555 Объявляет — FVector3i& BoxMax = TriBBoxes.GetData()[TID].BoxMax;
556 Вызывает ComputeTriBoundingBox(TID, BoxMin, BoxMax)
```

<a id="sym-1436427"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::scatter_tris

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 563 · function

```
FTriIDBlockGrid UE::Geometry::TSparseNarrowBandMeshSDF::scatter_tris(const TArray<FTriBBox> & TriBBoxes,int32 NI,int32 NJ,int32 NK)
```

AST · строки 563–642

```
565 Объявляет — bool bCancel = false;
568 Объявляет — FScatterCounter TriCounter(FVector3i(NI, NJ, NK), this->bUseParallel);
570 Объявляет — const int32 NumBBoxes = TriBBoxes.Num();
571 Вызывает ParallelFor(NumBBoxes, [this, &TriBBoxes, &TriCounter, &bCancel](const int32 TID) { constexpr int32 BlockSize = FBlockedGrid3f::BlockSize; const FTriBBox& TriBBox = TriBBoxes.GetData()[TID]; if (!TriBBox.IsValid()) { return; } if (TID % 100 == 0) { bCancel = this->CancelF(); } if (bCancel) { return; } // convert bbox to block-level ijk FVector3i box_min(TriBBox.BoxMin[0] / BlockSize, TriBBox.BoxMin[1] / BlockSize, TriBBox.BoxMin[2] / BlockSize); FVector3i box_max(TriBBox.BoxMax[0] / BlockSize, TriBBox.BoxMax[1] / BlockSize, TriBBox.BoxMax[2] / BlockSize); // increment the count for each block this tri scatters to. inclusive_loop_3d(box_min, box_max, [&TriCounter](const FVector3i& block_ijk) { const int32 BlockIndex = TriCounter.BlockIJKToBlockIndex(block_ijk); TriCounter.AtomicIncrement(BlockIndex); }); }, !this->bUseParallel)
605 Объявляет — FTriIDBlockGrid TriIDBlockGrid(TriCounter, this->bUseParallel);
607 Объявляет — const int32 NumBBoxes = TriBBoxes.Num();
608 Вызывает ParallelFor(NumBBoxes, [this, &TriBBoxes, &TriIDBlockGrid, &bCancel](const int32 TID) { constexpr int32 BlockSize = FBlockedGrid3f::BlockSize; const FTriBBox& TriBBox = TriBBoxes.GetData()[TID]; if (!TriBBox.IsValid()) { return; } if (TID % 100 == 0) { bCancel = this->CancelF(); } if (bCancel) { return; } // convert bbox to block-level ijk FVector3i box_min(TriBBox.BoxMin[0] / BlockSize, TriBBox.BoxMin[1] / BlockSize, TriBBox.BoxMin[2] / BlockSize); FVector3i box_max(TriBBox.BoxMax[0] / BlockSize, TriBBox.BoxMax[1] / BlockSize, TriBBox.BoxMax[2] / BlockSize); // increment the count for each block this tri scatters to. inclusive_loop_3d(box_min, box_max, [&TriIDBlockGrid, TID](const FVector3i& block_ijk) { const int32 BlockIndex = TriIDBlockGrid.BlockIJKToBlockIndex(block_ijk); TriIDBlockGrid.AddTriID(BlockIndex, TID); // blocks have already been allocated, and this is a threadsafe add to an array }); }, !this->bUseParallel)
641 Возвращает TriIDBlockGrid
```

<a id="sym-1436428"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::scatter_tris::__anon44a7f8300902

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 572 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::scatter_tris::__anon44a7f8300902(const int32 TID)
```

Лямбда AST · строки 572–601

```
571 Захват лямбды — [this, &TriBBoxes, &TriCounter, &bCancel]
573 Объявляет — constexpr int32 BlockSize = FBlockedGrid3f::BlockSize;
575 Объявляет — const FTriBBox& TriBBox = TriBBoxes.GetData()[TID];
576 Если (!TriBBox.IsValid())
578   Завершает вызов без значения
580 Если (TID % 100 == 0)
582   Записывает в bCancel значение this->CancelF()
584 Если (bCancel)
586   Завершает вызов без значения
590 Объявляет — FVector3i box_min(TriBBox.BoxMin[0] / BlockSize, TriBBox.BoxMin[1] / BlockSize, TriBBox.BoxMin[2] / BlockSize);
591 Объявляет — FVector3i box_max(TriBBox.BoxMax[0] / BlockSize, TriBBox.BoxMax[1] / BlockSize, TriBBox.BoxMax[2] / BlockSize);
594 Вызывает inclusive_loop_3d(box_min, box_max, [&TriCounter](const FVector3i& block_ijk) { const int32 BlockIndex = TriCounter.BlockIJKToBlockIndex(block_ijk); TriCounter.AtomicIncrement(BlockIndex); })
```

<a id="sym-1436429"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::scatter_tris::__anon44a7f8300902::__anon44a7f8300a02

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 596 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::scatter_tris::__anon44a7f8300902::__anon44a7f8300a02(const FVector3i& block_ijk)
```

Лямбда AST · строки 596–599

```
595 Захват лямбды — [&TriCounter]
597 Объявляет — const int32 BlockIndex = TriCounter.BlockIJKToBlockIndex(block_ijk);
598 Вызывает TriCounter.AtomicIncrement(BlockIndex)
```

<a id="sym-1436430"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::scatter_tris::__anon44a7f8300b02

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 609 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::scatter_tris::__anon44a7f8300b02(const int32 TID)
```

Лямбда AST · строки 609–638

```
608 Захват лямбды — [this, &TriBBoxes, &TriIDBlockGrid, &bCancel]
610 Объявляет — constexpr int32 BlockSize = FBlockedGrid3f::BlockSize;
612 Объявляет — const FTriBBox& TriBBox = TriBBoxes.GetData()[TID];
613 Если (!TriBBox.IsValid())
615   Завершает вызов без значения
617 Если (TID % 100 == 0)
619   Записывает в bCancel значение this->CancelF()
621 Если (bCancel)
623   Завершает вызов без значения
627 Объявляет — FVector3i box_min(TriBBox.BoxMin[0] / BlockSize, TriBBox.BoxMin[1] / BlockSize, TriBBox.BoxMin[2] / BlockSize);
628 Объявляет — FVector3i box_max(TriBBox.BoxMax[0] / BlockSize, TriBBox.BoxMax[1] / BlockSize, TriBBox.BoxMax[2] / BlockSize);
631 Вызывает inclusive_loop_3d(box_min, box_max, [&TriIDBlockGrid, TID](const FVector3i& block_ijk) { const int32 BlockIndex = TriIDBlockGrid.BlockIJKToBlockIndex(block_ijk); TriIDBlockGrid.AddTriID(BlockIndex, TID); // blocks have already been allocated, and this is a threadsafe add to an array })
```

<a id="sym-1436431"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::scatter_tris::__anon44a7f8300b02::__anon44a7f8300c02

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 633 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::scatter_tris::__anon44a7f8300b02::__anon44a7f8300c02(const FVector3i& block_ijk)
```

Лямбда AST · строки 633–636

```
632 Захват лямбды — [&TriIDBlockGrid, TID]
634 Объявляет — const int32 BlockIndex = TriIDBlockGrid.BlockIJKToBlockIndex(block_ijk);
635 Вызывает TriIDBlockGrid.AddTriID(BlockIndex, TID)
```

<a id="sym-1436432"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::make_level_set3_parallel

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 645 · function

```
void UE::Geometry::TSparseNarrowBandMeshSDF::make_level_set3_parallel(const FVector3f Origin,float DX,int32 NI,int32 NJ,int32 NK,FBlockedGrid3f & DistanceGrid,int32 ExactBand)
```

AST · строки 645–732

```
647 Объявляет — const float upper_bound_value = upper_bound(FVector3i(NI, NJ, NK), DX);
649 Вызывает DistanceGrid.Reset(NI, NJ, NK, upper_bound_value)
650 Вызывает ClosestTriGrid.Reset(NI, NJ, NK, -1)
653 Объявляет — const TArray<FTriBBox> TriBBoxes = compute_tri_bboxes(Origin, DX, NI, NJ, NK, ExactBand);
656 Объявляет — const FTriIDBlockGrid TIDBlockGrid = scatter_tris(TriBBoxes, NI, NJ, NK);
659 Объявляет — const TArray<int32> OccupiedBlocks = TIDBlockGrid.GetOccupiedBlockIDs();
661 Если (this->CancelF())
663   Завершает вызов без значения
667 Объявляет — const double invdx = 1.0 / DX;
668 Объявляет — const FVector3d org((double)Origin[0], (double)Origin[1], (double)Origin[2]);
675 Объявляет — const int32 NumOccupied = OccupiedBlocks.Num();
676 Вызывает ParallelFor(NumOccupied, [this, &TriBBoxes, &OccupiedBlocks, &TIDBlockGrid, &DistanceGrid, ExactBand, org, invdx, DX](const int32& OccupiedId) { const FVector3i GridDimensions = DistanceGrid.GetDimensions(); const int32 BlockIndex = OccupiedBlocks.GetData()[OccupiedId]; const TArray<int32>& TrisToRasterize = TIDBlockGrid.TrisInBlock[BlockIndex]; const FVector3i BlockIJK = DistanceGrid.BlockIndexToBlockIJK(BlockIndex); // allocates block on demand. doing so here assumes the parallel memory allocator is up to it.. FBlockedGrid3f::BlockData3Type& DistanceBlock = DistanceGrid.TouchBlockData(BlockIJK); FBlockedGrid3i::BlockData3Type& ClosestTriBlock = ClosestTriGrid.TouchBlockData(BlockIJK); // bounding box for this block [inclusive, inclusive] const FVector3i BlockMin = FBlockedGrid3f::BlockSize * BlockIJK; const FVector3i BlockMax( FMath::Min(BlockMin[0] + FBlockedGrid3f::BlockSize, GridDimensions[0]) -1, FMath::Min(BlockMin[1] + FBlockedGrid3f::BlockSize, GridDimensions[1]) -1, FMath::Min(BlockMin[2] + FBlockedGrid3f::BlockSize, GridDimensions[2]) -1); for (const int32 TID : TrisToRasterize) { FVector3d xp = FVector3d::Zero(), xq = FVector3d::Zero(), xr = FVector3d::Zero(); Mesh->GetTriVertices(TID, xp, xq, xr); // real IJK coordinates of xp/xq/xr const FVector3d fp = (xp - org) * invdx; const FVector3d fq = (xq - org) * invdx; const FVector3d fr = (xr - org) * invdx; // clamped integer bounding box of triangle plus exact-band FTriBBox tri_bbox = TriBBoxes.GetData()[TID]; // clamp against the block tri_bbox.Clamp(BlockMin, BlockMax); // iter over the bbox region, min-compositing the distance from this tri into the grid. inclusive_loop_3d(tri_bbox.BoxMin, tri_bbox.BoxMax, [&](const FVector3i& ijk) { const FVector3i local_coords = ijk - BlockMin; const int32 local_index = DistanceBlock.ToLinear(local_coords[0], local_coords[1], local_coords[2]); const FVector3d cellpos((double)ijk[0], (double)ijk[1], (double)ijk[2]); float d = float(DX * PointTriangleDistance(cellpos, fp, fq, fr)); float& grid_dist = DistanceBlock.At(local_index); if (d < grid_dist) { grid_dist = d; ClosestTriBlock.At(local_index) = TID; } }); } }, !this->bUseParallel)
731 Операция — ;
```

<a id="sym-1436433"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::make_level_set3_parallel::__anon44a7f8300d02

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 677 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::make_level_set3_parallel::__anon44a7f8300d02(const int32& OccupiedId)
```

Лямбда AST · строки 677–730

```
676 Захват лямбды — [this, &TriBBoxes, &OccupiedBlocks, &TIDBlockGrid, &DistanceGrid, ExactBand, org, invdx, DX]
678 Объявляет — const FVector3i GridDimensions = DistanceGrid.GetDimensions();
679 Объявляет — const int32 BlockIndex = OccupiedBlocks.GetData()[OccupiedId];
680 Объявляет — const TArray<int32>& TrisToRasterize = TIDBlockGrid.TrisInBlock[BlockIndex];
682 Объявляет — const FVector3i BlockIJK = DistanceGrid.BlockIndexToBlockIJK(BlockIndex);
684 Объявляет — FBlockedGrid3f::BlockData3Type& DistanceBlock = DistanceGrid.TouchBlockData(BlockIJK);
685 Объявляет — FBlockedGrid3i::BlockData3Type& ClosestTriBlock = ClosestTriGrid.TouchBlockData(BlockIJK);
689 Объявляет — const FVector3i BlockMin = FBlockedGrid3f::BlockSize * BlockIJK;
690 Объявляет — const FVector3i BlockMax( FMath::Min(BlockMin[0] + FBlockedGrid3f::BlockSize, GridDimensions[0]) -1, FMath::Min(BlockMin[1] + FBlockedGrid3f::BlockSize, GridDimensions[1]) -1, FMath::Min(BlockMin[2] + FBlockedGrid3f::BlockSize, GridDimensions[2]) -1);
694 Перебор — for (const int32 TID : TrisToRasterize)
697   Объявляет — FVector3d xp = FVector3d::Zero(), xq = FVector3d::Zero(), xr = FVector3d::Zero();
698   Вызывает Mesh->GetTriVertices(TID, xp, xq, xr)
702   Объявляет — const FVector3d fp = (xp - org) * invdx;
703   Объявляет — const FVector3d fq = (xq - org) * invdx;
704   Объявляет — const FVector3d fr = (xr - org) * invdx;
707   Объявляет — FTriBBox tri_bbox = TriBBoxes.GetData()[TID];
710   Вызывает tri_bbox.Clamp(BlockMin, BlockMax)
713   Вызывает inclusive_loop_3d(tri_bbox.BoxMin, tri_bbox.BoxMax, [&](const FVector3i& ijk) { const FVector3i local_coords = ijk - BlockMin; const int32 local_index = DistanceBlock.ToLinear(local_coords[0], local_coords[1], local_coords[2]); const FVector3d cellpos((double)ijk[0], (double)ijk[1], (double)ijk[2]); float d = float(DX * PointTriangleDistance(cellpos, fp, fq, fr)); float& grid_dist = DistanceBlock.At(local_index); if (d < grid_dist) { grid_dist = d; ClosestTriBlock.At(local_index) = TID; } })
```

<a id="sym-1436434"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::make_level_set3_parallel::__anon44a7f8300d02::__anon44a7f8300e02

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 715 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::make_level_set3_parallel::__anon44a7f8300d02::__anon44a7f8300e02(const FVector3i& ijk)
```

Лямбда AST · строки 715–727

```
714 Захват лямбды — [&]
716 Объявляет — const FVector3i local_coords = ijk - BlockMin;
717 Объявляет — const int32 local_index = DistanceBlock.ToLinear(local_coords[0], local_coords[1], local_coords[2]);
718 Объявляет — const FVector3d cellpos((double)ijk[0], (double)ijk[1], (double)ijk[2]);
719 Объявляет — float d = float(DX * PointTriangleDistance(cellpos, fp, fq, fr));
721 Объявляет — float& grid_dist = DistanceBlock.At(local_index);
722 Если (d < grid_dist)
724   Записывает в grid_dist значение d
725   Записывает в ClosestTriBlock.At(local_index) значение TID
```

<a id="sym-1436435"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::make_level_set3_parallel_spatial

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 735 · function

```
void UE::Geometry::TSparseNarrowBandMeshSDF::make_level_set3_parallel_spatial(FVector3f Origin,float DX,int32 NI,int32 NJ,int32 NK,FBlockedGrid3f & DistanceGrid,int32 ExactBand)
```

AST · строки 735–833

```
737 Объявляет — const float upper_bound_value = upper_bound(FVector3i(NI, NJ, NK), DX);
739 Вызывает DistanceGrid.Reset(NI, NJ, NK, upper_bound_value)
740 Вызывает ClosestTriGrid.Reset(NI, NJ, NK, -1)
743 Объявляет — const TArray<FTriBBox> TriBBoxes = compute_tri_bboxes(Origin, DX, NI, NJ, NK, ExactBand);
746 Объявляет — const FTriIDBlockGrid TIDBlockGrid = scatter_tris(TriBBoxes, NI, NJ, NK);
749 Объявляет — const TArray<int32> OccupiedBlocks = TIDBlockGrid.GetOccupiedBlockIDs();
752 Если (this->CancelF())
754   Завершает вызов без значения
763 Объявляет — const double max_dist = ExactBand * (DX * FMathd::Sqrt2);
766 Объявляет — const int32 NumOccupied = OccupiedBlocks.Num();
767 Вызывает ParallelFor(NumOccupied, [this, &Origin, &OccupiedBlocks, &TIDBlockGrid, &DistanceGrid, &TriBBoxes, DX, upper_bound_value, max_dist](const int32& OccupiedId) { const FVector3i GridDimensions = DistanceGrid.GetDimensions(); const int32 BlockIndex = OccupiedBlocks.GetData()[OccupiedId]; const TArray<int32>& TrisToRasterize = TIDBlockGrid.TrisInBlock[BlockIndex]; const FVector3i BlockIJK = DistanceGrid.BlockIndexToBlockIJK(BlockIndex); const FVector3i BlockOrigin = FBlockedGrid3f::BlockData3Type::BlockSize * BlockIJK; // allocates block on demand. doing so here assumes the parallel memory allocator is up to it.. FBlockedGrid3f::BlockData3Type& DistanceBlock = DistanceGrid.TouchBlockData(BlockIJK); FBlockedGrid3i::BlockData3Type& ClosestTriBlock = ClosestTriGrid.TouchBlockData(BlockIJK); FBlockedGrid3b::BlockData3Type BitBlock(false, -1); // bounding box for this block [inclusive, inclusive] const FVector3i BlockMin = FBlockedGrid3f::BlockSize * BlockIJK; const FVector3i BlockMax( FMath::Min(BlockMin[0] + FBlockedGrid3f::BlockSize, GridDimensions[0]) - 1, FMath::Min(BlockMin[1] + FBlockedGrid3f::BlockSize, GridDimensions[1]) - 1, FMath::Min(BlockMin[2] + FBlockedGrid3f::BlockSize, GridDimensions[2]) - 1); for (const int32 TID : TrisToRasterize) { FVector3d xp = FVector3d::Zero(), xq = FVector3d::Zero(), xr = FVector3d::Zero(); Mesh->GetTriVertices(TID, xp, xq, xr); // clamped integer bounding box of triangle plus exact-band FTriBBox tri_bbox = TriBBoxes.GetData()[TID]; // clamp against the block tri_bbox.Clamp(BlockMin, BlockMax); inclusive_loop_3d(tri_bbox.BoxMin, tri_bbox.BoxMax, [&](const FVector3i& ijk) { const FVector3i local_coords = ijk - BlockMin; const int32 local_index = DistanceBlock.ToLinear(local_coords[0], local_coords[1], local_coords[2]); BitBlock.At(local_index) = true; }); } for (int32 local_index = 0; local_index < FBlockedGrid3f::BlockData3Type::ElemCount; ++local_index) { if (BitBlock.At(local_index) == true) { const FVector3i GridCoord = DistanceBlock.ToLocalIJK(local_index) + BlockOrigin; const FVector3d Pos((float)GridCoord.X* DX + Origin[0], (float)GridCoord.Y* DX + Origin[1], (float)GridCoord.Z* DX + Origin[2]); double dsqr; int near_tid = this->Spatial->FindNearestTriangle(Pos, dsqr, max_dist); if (near_tid == IndexConstants::InvalidID) { DistanceBlock.At(local_index) = upper_bound_value; } else { const float dist = (float)FMath::Sqrt(dsqr); DistanceBlock.At(local_index) = dist; ClosestTriBlock.At(local_index) = near_tid; } } } }, !this->bUseParallel)
```

<a id="sym-1436436"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::make_level_set3_parallel_spatial::__anon44a7f8300f02

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 768 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::make_level_set3_parallel_spatial::__anon44a7f8300f02(const int32& OccupiedId)
```

Лямбда AST · строки 768–831

```
767 Захват лямбды — [this, &Origin, &OccupiedBlocks, &TIDBlockGrid, &DistanceGrid, &TriBBoxes, DX, upper_bound_value, max_dist]
769 Объявляет — const FVector3i GridDimensions = DistanceGrid.GetDimensions();
770 Объявляет — const int32 BlockIndex = OccupiedBlocks.GetData()[OccupiedId];
771 Объявляет — const TArray<int32>& TrisToRasterize = TIDBlockGrid.TrisInBlock[BlockIndex];
773 Объявляет — const FVector3i BlockIJK = DistanceGrid.BlockIndexToBlockIJK(BlockIndex);
774 Объявляет — const FVector3i BlockOrigin = FBlockedGrid3f::BlockData3Type::BlockSize * BlockIJK;
776 Объявляет — FBlockedGrid3f::BlockData3Type& DistanceBlock = DistanceGrid.TouchBlockData(BlockIJK);
777 Объявляет — FBlockedGrid3i::BlockData3Type& ClosestTriBlock = ClosestTriGrid.TouchBlockData(BlockIJK);
779 Объявляет — FBlockedGrid3b::BlockData3Type BitBlock(false, -1);
781 Объявляет — const FVector3i BlockMin = FBlockedGrid3f::BlockSize * BlockIJK;
782 Объявляет — const FVector3i BlockMax( FMath::Min(BlockMin[0] + FBlockedGrid3f::BlockSize, GridDimensions[0]) - 1, FMath::Min(BlockMin[1] + FBlockedGrid3f::BlockSize, GridDimensions[1]) - 1, FMath::Min(BlockMin[2] + FBlockedGrid3f::BlockSize, GridDimensions[2]) - 1);
786 Перебор — for (const int32 TID : TrisToRasterize)
788   Объявляет — FVector3d xp = FVector3d::Zero(), xq = FVector3d::Zero(), xr = FVector3d::Zero();
789   Вызывает Mesh->GetTriVertices(TID, xp, xq, xr)
792   Объявляет — FTriBBox tri_bbox = TriBBoxes.GetData()[TID];
795   Вызывает tri_bbox.Clamp(BlockMin, BlockMax)
797   Вызывает inclusive_loop_3d(tri_bbox.BoxMin, tri_bbox.BoxMax, [&](const FVector3i& ijk) { const FVector3i local_coords = ijk - BlockMin; const int32 local_index = DistanceBlock.ToLinear(local_coords[0], local_coords[1], local_coords[2]); BitBlock.At(local_index) = true; })
808 Цикл — for (int32 local_index = 0; local_index < FBlockedGrid3f::BlockData3Type::ElemCount; ++local_index)
810   Если (BitBlock.At(local_index) == true)
812     Объявляет — const FVector3i GridCoord = DistanceBlock.ToLocalIJK(local_index) + BlockOrigin;
814     Объявляет — const FVector3d Pos((float)GridCoord.X* DX + Origin[0], (float)GridCoord.Y* DX + Origin[1], (float)GridCoord.Z* DX + Origin[2]);
815     Объявляет — double dsqr;
816     Объявляет — int near_tid = this->Spatial->FindNearestTriangle(Pos, dsqr, max_dist);
817     Если (near_tid == IndexConstants::InvalidID)
819       Записывает в DistanceBlock.At(local_index) значение upper_bound_value
821     Иначе
823       Объявляет — const float dist = (float)FMath::Sqrt(dsqr);
824       Записывает в DistanceBlock.At(local_index) значение dist
825       Записывает в ClosestTriBlock.At(local_index) значение near_tid
```

<a id="sym-1436437"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::make_level_set3_parallel_spatial::__anon44a7f8300f02::__anon44a7f8301002

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 799 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::make_level_set3_parallel_spatial::__anon44a7f8300f02::__anon44a7f8301002(const FVector3i& ijk)
```

Лямбда AST · строки 799–803

```
798 Захват лямбды — [&]
800 Объявляет — const FVector3i local_coords = ijk - BlockMin;
801 Объявляет — const int32 local_index = DistanceBlock.ToLinear(local_coords[0], local_coords[1], local_coords[2]);
802 Записывает в BitBlock.At(local_index) значение true
```

<a id="sym-1436438"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::make_level_set3_parallel_floodfill

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 836 · function

```
void UE::Geometry::TSparseNarrowBandMeshSDF::make_level_set3_parallel_floodfill(FVector3f Origin,float DX,int32 NI,int32 NJ,int32 NK,FBlockedGrid3f & DistanceGrid,double NarrowBandWidth)
```

AST · строки 836–1035

```
839 Операция — typedef FBlockedGrid3f::BlockData3Type FloatBlockData3Type;
840 Операция — typedef FBlockedGrid3b::BlockData3Type BoolBlockData3Type;
841 Операция — typedef FBlockedGrid3i::BlockData3Type IntBlockData3Type;
843 Операция — typedef BoolBlockData3Type::BitArrayConstIterator BitArrayConstIter;
845 Объявляет — const double ox = (double)Origin[0], oy = (double)Origin[1], oz = (double)Origin[2];
846 Объявляет — const double invdx = 1.0 / DX;
847 Объявляет — const float upper_bound_value = upper_bound(FVector3i(NI, NJ, NK), DX);
849 Вызывает DistanceGrid.Reset(NI, NJ, NK, upper_bound_value)
850 Вызывает ClosestTriGrid.Reset(NI, NJ, NK, -1)
852 Объявляет — TArray<FCriticalSection> BlockLocks;
852 Вызывает BlockLocks.SetNum(DistanceGrid.GetNumBlocks())
853 Объявляет — auto BlockLockProvider = [&BlockLocks](int32 block_id)->FCriticalSection& { return BlockLocks.GetData()[block_id]; };
861 Объявляет — FBlockedGrid3b VisitedGrid(NI, NJ, NK, false);
862 Объявляет — int32 CurCandidateID = 0;
863 Объявляет — FBlockedGrid3b CandidateGrids[2] = {FBlockedGrid3b(NI, NJ, NK, false), FBlockedGrid3b(NI, NJ, NK, false) };
870 Объявляет — FBlockedGrid3b& CandidateGrid = CandidateGrids[CurCandidateID];
873 Объявляет — bool bCancel = false;
874 Вызывает ParallelFor(Mesh->MaxVertexID(), [this, &bCancel, &CandidateGrid, &BlockLockProvider, NI, NJ, NK, Origin, DX](const int32 VID) { const double ox = (double)Origin[0], oy = (double)Origin[1], oz = (double)Origin[2]; const double invdx = 1.0 / DX; if (!Mesh->IsVertex(VID)) { return; } if (VID % 1000 == 0) { bCancel = this->CancelF(); } if (bCancel) { return; } const FVector3d v = Mesh->GetVertex(VID); // real IJK coordinates of v const double fi = (v.X - ox) * invdx, fj = (v.Y - oy) * invdx, fk = (v.Z - oz) * invdx; const FVector3i Idx( FMath::Clamp((int32)fi, 0, NI - 1), FMath::Clamp((int32)fj, 0, NJ - 1), FMath::Clamp((int32)fk, 0, NK - 1)); CandidateGrid.SetValueWithLock(Idx.X, Idx.Y, Idx.Z, true, BlockLockProvider); }, !this->bUseParallel)
904 Если (bCancel)
906   Завершает вызов без значения
910 Объявляет — const double max_dist = NarrowBandWidth;
911 Объявляет — const double max_query_dist = max_dist + (2.0 * DX * FMathd::Sqrt2);
913 Объявляет — int32 NumCandidateBlocks = CandidateGrids[CurCandidateID].GetAllocatedBlocks().Num();
914 Цикл с условием — while (NumCandidateBlocks > 0)
916   Объявляет — const FBlockedGrid3b& CandidateGrid = CandidateGrids[CurCandidateID];
917   Объявляет — FBlockedGrid3b& NextCandidateGrid = CandidateGrids[1-CurCandidateID];
919   Вызывает VisitedGrid.PreAllocateFromSourceGrid(CandidateGrid)
920   Вызывает DistanceGrid.PreAllocateFromSourceGrid(CandidateGrid)
921   Вызывает ClosestTriGrid.PreAllocateFromSourceGrid(CandidateGrid)
922   Вызывает NextCandidateGrid.Reset(NI, NJ, NK, false)
927   Объявляет — TArray<const BoolBlockData3Type*> CandidateBlocks = CandidateGrid.GetAllocatedConstBlocks();
929   Вызывает ParallelFor(NumCandidateBlocks, [this, max_query_dist, &BlockLockProvider, &VisitedGrid, &DistanceGrid, &NextCandidateGrid, &CandidateBlocks](const int32 cb) { const BoolBlockData3Type& CandidateBlock = *CandidateBlocks[cb]; const int32 BlockIdx = CandidateBlock.Id; FloatBlockData3Type& DistanceBlock = *DistanceGrid.GetBlockData(BlockIdx); IntBlockData3Type& ClosestTriBlock = *ClosestTriGrid.GetBlockData(BlockIdx); BoolBlockData3Type& VistedBlock = *VisitedGrid.GetBlockData(BlockIdx); const FVector3i BlockIJK = DistanceGrid.BlockIndexToBlockIJK(BlockIdx); const FVector3i BlockOrigin = FloatBlockData3Type::BlockSize * BlockIJK; // the candidates were scattered from neighboring blocks, but if this block has already been processed some // of them may have been visited. // make a mask that is the subtraction of the visited cells from the candidate cells. BoolBlockData3Type::BlockDataBitMask Mask = CandidateBlock.BitArray; Mask.CombineWithBitwiseXOR(VistedBlock.BitArray, EBitwiseOperatorFlags::MaintainSize); Mask.CombineWithBitwiseAND(CandidateBlock.BitArray, EBitwiseOperatorFlags::MaintainSize); // inter over unvisited candidate cells, updating result grids and creating a list of seed points. TArray<FVector3i> SeedLocalCoords; for (BitArrayConstIter CIter(Mask); CIter; ++CIter) { const int32 LocalIndex = CIter.GetIndex(); VistedBlock.BitArray[LocalIndex] = true; const FVector3i LocalCoords = DistanceBlock.ToLocalIJK(LocalIndex); const FVector3i GridCoords = LocalCoords + BlockOrigin; const FVector3d Pos(cell_center(GridCoords)); double dsqr; const int32 near_tid = this->Spatial->FindNearestTriangle(Pos, dsqr, max_query_dist); if (near_tid != IndexConstants::InvalidID) { const float dist = (float)FMath::Sqrt(dsqr); DistanceBlock.At(LocalIndex) = dist; ClosestTriBlock.At(LocalIndex) = near_tid; SeedLocalCoords.Add(LocalCoords); } } auto IsInBlock = [](const FVector3i& LocalCoords) { bool bInBlock = true; bInBlock = LocalCoords.X > -1 && LocalCoords.Y > -1 && LocalCoords.Z > -1; bInBlock = bInBlock && LocalCoords.X < FloatBlockData3Type::BlockSize&& LocalCoords.Y < FloatBlockData3Type::BlockSize && LocalCoords.Z < FloatBlockData3Type::BlockSize; return bInBlock; }; // flood fill from the seeds within the block. if flood fill exits the block, mark the locations in the NextCanidateGrid for the next pass. while(SeedLocalCoords.Num() > 0) { const FVector3i Seed = SeedLocalCoords.Pop(EAllowShrinking::No); for (const FVector3i& idx_offset : IndexUtil::GridOffsets26) { const FVector3i LocalCoords = Seed + idx_offset; const FVector3i GridCoords = LocalCoords + BlockOrigin; if (IsInBlock(LocalCoords)) { const int32 local_index = FloatBlockData3Type::ToLinear(LocalCoords.X, LocalCoords.Y, LocalCoords.Z); if ((bool)VistedBlock.BitArray[local_index] == false) { VistedBlock.BitArray[local_index] = true; const FVector3d Pos(cell_center(GridCoords)); double dsqr; const int32 near_tid = this->Spatial->FindNearestTriangle(Pos, dsqr, max_query_dist); if (near_tid != IndexConstants::InvalidID) { const float dist = (float)FMath::Sqrt(dsqr); DistanceBlock.At(local_index) = dist; ClosestTriBlock.At(local_index) = near_tid; SeedLocalCoords.Add(LocalCoords); } } } else // outside this block - mark the location as a candidate for the next pass. { if (NextCandidateGrid.IsValidIJK(GridCoords)) { const bool bIsCanidate = true; NextCandidateGrid.SetValueWithLock(GridCoords.X, GridCoords.Y, GridCoords.Z, bIsCanidate, BlockLockProvider); } } } } }, !this->bUseParallel)
1025   Записывает в CurCandidateID значение 1-CurCandidateID
1026   Записывает в NumCandidateBlocks значение CandidateGrids[CurCandidateID].GetAllocatedBlocks().Num()
1028   Если (CancelF())
1030     Завершает вызов без значения
```

<a id="sym-1436439"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::make_level_set3_parallel_floodfill::__anon44a7f8301102

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 854 · function

```
FCriticalSection & UE::Geometry::TSparseNarrowBandMeshSDF::make_level_set3_parallel_floodfill::__anon44a7f8301102(int32 block_id)
```

Лямбда AST · строки 854–856

```
853 Захват лямбды — [&BlockLocks]
855 Возвращает BlockLocks.GetData()[block_id]
```

<a id="sym-1436440"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::make_level_set3_parallel_floodfill::__anon44a7f8301202

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 875 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::make_level_set3_parallel_floodfill::__anon44a7f8301202(const int32 VID)
```

Лямбда AST · строки 875–902

```
874 Захват лямбды — [this, &bCancel, &CandidateGrid, &BlockLockProvider, NI, NJ, NK, Origin, DX]
876 Объявляет — const double ox = (double)Origin[0], oy = (double)Origin[1], oz = (double)Origin[2];
877 Объявляет — const double invdx = 1.0 / DX;
879 Если (!Mesh->IsVertex(VID))
881   Завершает вызов без значения
883 Если (VID % 1000 == 0)
885   Записывает в bCancel значение this->CancelF()
887 Если (bCancel)
889   Завершает вызов без значения
891 Объявляет — const FVector3d v = Mesh->GetVertex(VID);
894 Объявляет — const double fi = (v.X - ox) * invdx, fj = (v.Y - oy) * invdx, fk = (v.Z - oz) * invdx;
896 Объявляет — const FVector3i Idx( FMath::Clamp((int32)fi, 0, NI - 1), FMath::Clamp((int32)fj, 0, NJ - 1), FMath::Clamp((int32)fk, 0, NK - 1));
900 Вызывает CandidateGrid.SetValueWithLock(Idx.X, Idx.Y, Idx.Z, true, BlockLockProvider)
```

<a id="sym-1436441"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::make_level_set3_parallel_floodfill::__anon44a7f8301302

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 930 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::make_level_set3_parallel_floodfill::__anon44a7f8301302(const int32 cb)
```

Лямбда AST · строки 930–1022

```
929 Захват лямбды — [this, max_query_dist, &BlockLockProvider, &VisitedGrid, &DistanceGrid, &NextCandidateGrid, &CandidateBlocks]
931 Объявляет — const BoolBlockData3Type& CandidateBlock = *CandidateBlocks[cb];
932 Объявляет — const int32 BlockIdx = CandidateBlock.Id;
934 Объявляет — FloatBlockData3Type& DistanceBlock = *DistanceGrid.GetBlockData(BlockIdx);
935 Объявляет — IntBlockData3Type& ClosestTriBlock = *ClosestTriGrid.GetBlockData(BlockIdx);
936 Объявляет — BoolBlockData3Type& VistedBlock = *VisitedGrid.GetBlockData(BlockIdx);
938 Объявляет — const FVector3i BlockIJK = DistanceGrid.BlockIndexToBlockIJK(BlockIdx);
939 Объявляет — const FVector3i BlockOrigin = FloatBlockData3Type::BlockSize * BlockIJK;
945 Объявляет — BoolBlockData3Type::BlockDataBitMask Mask = CandidateBlock.BitArray;
946 Вызывает Mask.CombineWithBitwiseXOR(VistedBlock.BitArray, EBitwiseOperatorFlags::MaintainSize)
947 Вызывает Mask.CombineWithBitwiseAND(CandidateBlock.BitArray, EBitwiseOperatorFlags::MaintainSize)
950 Объявляет — TArray<FVector3i> SeedLocalCoords;
951 Цикл — for (BitArrayConstIter CIter(Mask); CIter; ++CIter)
953   Объявляет — const int32 LocalIndex = CIter.GetIndex();
954   Записывает в VistedBlock.BitArray[LocalIndex] значение true
956   Объявляет — const FVector3i LocalCoords = DistanceBlock.ToLocalIJK(LocalIndex);
957   Объявляет — const FVector3i GridCoords = LocalCoords + BlockOrigin;
958   Объявляет — const FVector3d Pos(cell_center(GridCoords));
960   Объявляет — double dsqr;
961   Объявляет — const int32 near_tid = this->Spatial->FindNearestTriangle(Pos, dsqr, max_query_dist);
962   Если (near_tid != IndexConstants::InvalidID)
964     Объявляет — const float dist = (float)FMath::Sqrt(dsqr);
965     Записывает в DistanceBlock.At(LocalIndex) значение dist
966     Записывает в ClosestTriBlock.At(LocalIndex) значение near_tid
968     Вызывает SeedLocalCoords.Add(LocalCoords)
972 Объявляет — auto IsInBlock = [](const FVector3i& LocalCoords) { bool bInBlock = true; bInBlock = LocalCoords.X > -1 && LocalCoords.Y > -1 && LocalCoords.Z > -1; bInBlock = bInBlock && LocalCoords.X < FloatBlockData3Type::BlockSize&& LocalCoords.Y < FloatBlockData3Type::BlockSize && LocalCoords.Z < FloatBlockData3Type::BlockSize; return bInBlock; };
981 Цикл с условием — while(SeedLocalCoords.Num() > 0)
983   Объявляет — const FVector3i Seed = SeedLocalCoords.Pop(EAllowShrinking::No);
984   Перебор — for (const FVector3i& idx_offset : IndexUtil::GridOffsets26)
986     Объявляет — const FVector3i LocalCoords = Seed + idx_offset;
987     Объявляет — const FVector3i GridCoords = LocalCoords + BlockOrigin;
988     Если (IsInBlock(LocalCoords))
990       Объявляет — const int32 local_index = FloatBlockData3Type::ToLinear(LocalCoords.X, LocalCoords.Y, LocalCoords.Z);
991       Если ((bool)VistedBlock.BitArray[local_index] == false)
993         Записывает в VistedBlock.BitArray[local_index] значение true
995         Объявляет — const FVector3d Pos(cell_center(GridCoords));
997         Объявляет — double dsqr;
998         Объявляет — const int32 near_tid = this->Spatial->FindNearestTriangle(Pos, dsqr, max_query_dist);
999         Если (near_tid != IndexConstants::InvalidID)
1001           Объявляет — const float dist = (float)FMath::Sqrt(dsqr);
1002           Записывает в DistanceBlock.At(local_index) значение dist
1003           Записывает в ClosestTriBlock.At(local_index) значение near_tid
1005           Вызывает SeedLocalCoords.Add(LocalCoords)
1010     Иначе
1012       Если (NextCandidateGrid.IsValidIJK(GridCoords))
1014         Объявляет — const bool bIsCanidate = true;
1015         Вызывает NextCandidateGrid.SetValueWithLock(GridCoords.X, GridCoords.Y, GridCoords.Z, bIsCanidate, BlockLockProvider)
```

<a id="sym-1436442"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::make_level_set3_parallel_floodfill::__anon44a7f8301302::__anon44a7f8301402

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 973 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::make_level_set3_parallel_floodfill::__anon44a7f8301302::__anon44a7f8301402(const FVector3i& LocalCoords)
```

Лямбда AST · строки 973–978

```
972 Захват лямбды — []
974 Объявляет — bool bInBlock = true;
975 Записывает в bInBlock значение LocalCoords.X > -1 && LocalCoords.Y > -1 && LocalCoords.Z > -1
976 Записывает в bInBlock значение bInBlock && LocalCoords.X < FloatBlockData3Type::BlockSize&& LocalCoords.Y < FloatBlockData3Type::BlockSize && LocalCoords.Z < FloatBlockData3Type::BlockSize
977 Возвращает bInBlock
```

<a id="sym-1436443"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::CleanupUnwanted

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 1038 · function

```
void UE::Geometry::TSparseNarrowBandMeshSDF::CleanupUnwanted()
```

AST · строки 1038–1049

```
1040 Если (!bWantClosestTriGrid)
1042   Вызывает ClosestTriGrid.Reset()
1045 Если (!bWantIntersectionsGrid)
1047   Вызывает IntersectionsGrid.Reset()
```

<a id="sym-1436444"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::compute_intersections

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 1054 · function

```
void UE::Geometry::TSparseNarrowBandMeshSDF::compute_intersections(FVector3f Origin,float DX,int32 NI,int32 NJ,int32 NK,const FBlockedGrid3f & DistanceGrid,FBlockedGrid3i & IntersectionCountGrid)
```

AST · строки 1054–1200

```
1058 Объявляет — struct FAtomicGrid3i : public TBlockedGrid3Layout<FBlockedGrid3f::BlockSize> { typedef TStaticArray<std::atomic<int32>, FBlockedGrid3f::BlockElemCount> BlockAtomicData; typedef TBlockedGrid3Layout<FBlockedGrid3f::BlockSize> MyLayout; FAtomicGrid3i(const FBlockedGrid3f& Grid3f, const bool bThreadedBuild) : MyLayout(Grid3f.GetDimensions()) { const int32 NumBlocks = Grid3f.GetNumBlocks(); Blocks.SetNum(NumBlocks); // we use a parallel memory allocator, so we allow allocation to occur inside this parallel loop. ParallelFor(NumBlocks, [this, &Grid3f](int32 i) { if (Grid3f.GetBlockData(i).IsValid()) { Blocks[i] = MakeUnique<BlockAtomicData>(); BlockAtomicData& Data= *Blocks[i]; for (int32 j = 0; j < FBlockedGrid3i::BlockElemCount; ++j) { Data[j] = 0; } } }, !bThreadedBuild); } TArray<TUniquePtr<BlockAtomicData>> Blocks; } AtomicGrid3i(DistanceGrid, this->bUseParallel);
1085 Объявляет — bool bCancel= false;
1089 Вызывает ParallelFor(Mesh->MaxTriangleID(), [this, Origin, DX, NI, NJ, NK, &IntersectionCountGrid, &AtomicGrid3i, &bCancel](int32 TID) { double ox = (double)Origin[0], oy = (double)Origin[1], oz = (double)Origin[2]; double invdx = 1.0 / DX; if (!Mesh->IsTriangle(TID)) { return; } if (TID % 100 == 0 && CancelF() == true) { bCancel = true; } if (bCancel) { return; } FVector3d xp = FVector3d::Zero(), xq = FVector3d::Zero(), xr = FVector3d::Zero(); Mesh->GetTriVertices(TID, xp, xq, xr); bool neg_x = false; if (InsideMode == EInsideModes::WindingCount) { FVector3d n = VectorUtil::NormalDirection(xp, xq, xr); neg_x = n.X > 0; } // real IJK coordinates of xp/xq/xr double fip = (xp[0] - ox) * invdx, fjp = (xp[1] - oy) * invdx, fkp = (xp[2] - oz) * invdx; double fiq = (xq[0] - ox) * invdx, fjq = (xq[1] - oy) * invdx, fkq = (xq[2] - oz) * invdx; double fir = (xr[0] - ox) * invdx, fjr = (xr[1] - oy) * invdx, fkr = (xr[2] - oz) * invdx; // recompute J/K integer bounds of triangle w/o exact band int32 j0 = FMath::Clamp(FMath::CeilToInt32(FMath::Min3(fjp, fjq, fjr)), 0, NJ - 1); int32 j1 = FMath::Clamp(FMath::FloorToInt32(FMath::Max3(fjp, fjq, fjr)), 0, NJ - 1); int32 k0 = FMath::Clamp(FMath::CeilToInt32(FMath::Min3(fkp, fkq, fkr)), 0, NK - 1); int32 k1 = FMath::Clamp(FMath::FloorToInt32(FMath::Max3(fkp, fkq, fkr)), 0, NK - 1); auto AtomicIncDec = [&AtomicGrid3i, neg_x](const int32 i, const int32 j, const int32 k) { int32 BlockIndex, LocalIndex; AtomicGrid3i.GetBlockAndLocalIndex(i, j, k, BlockIndex, LocalIndex); // note the grid has been pre-allocated, so the blocks will exist auto& ABlock = *AtomicGrid3i.Blocks[BlockIndex]; std::atomic<int32>& value = ABlock[LocalIndex]; if (neg_x) { value.fetch_sub(1, std::memory_order_relaxed); } else { value.fetch_add(1, std::memory_order_relaxed); } }; // and do intersection counts for (int K = k0; K <= k1; ++K) { for (int J = j0; J <= j1; ++J) { double A, B, C; if (PointInTriangle2d(J, K, fjp, fkp, fjq, fkq, fjr, fkr, A, B, C)) { double fi = A * fip + B * fiq + C * fir; // intersection I coordinate int i_interval = FMath::CeilToInt32(fi); // intersection is in (i_interval-1,i_interval] if (i_interval < 0) { AtomicIncDec(0, J, K); } else if (i_interval < NI) { AtomicIncDec(i_interval, J, K); } else { // we ignore intersections that are beyond the +x side of the Grid } } } } }, !this->bUseParallel)
1176 Вызывает IntersectionCountGrid.Reset(NI, NJ, NK, 0)
1178 Объявляет — const int32 NumBlocks = AtomicGrid3i.Blocks.Num();
1179 Вызывает ParallelFor(NumBlocks, [&IntersectionCountGrid, &AtomicGrid3i](const int32 blockid) { TUniquePtr<typename FAtomicGrid3i::BlockAtomicData>& AtomicBlockPtr = AtomicGrid3i.Blocks[blockid]; if (AtomicBlockPtr.IsValid()) { FVector3i BlockIJK = AtomicGrid3i.BlockIndexToBlockIJK(blockid); FBlockedGrid3i::BlockData3Type& BlockData = IntersectionCountGrid.TouchBlockData(BlockIJK); const typename FAtomicGrid3i::BlockAtomicData& AtomicBlockData = *AtomicBlockPtr; for (int32 j = 0; j < FBlockedGrid3i::BlockElemCount; ++j) { const int32 Count = AtomicBlockData[j]; BlockData.At(j) = Count; } // delete the atomic block after copying the data. AtomicBlockPtr.Reset(); } }, !this->bUseParallel)
```

<a id="sym-1436445"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::compute_intersections::FAtomicGrid3i::FAtomicGrid3i

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 1063 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::compute_intersections::FAtomicGrid3i::FAtomicGrid3i(const FBlockedGrid3f & Grid3f,const bool bThreadedBuild)
```

AST · строки 1063–1081

```
1064 Инициализирует — : MyLayout(Grid3f.GetDimensions())
1066 Объявляет — const int32 NumBlocks = Grid3f.GetNumBlocks();
1067 Вызывает Blocks.SetNum(NumBlocks)
1069 Вызывает ParallelFor(NumBlocks, [this, &Grid3f](int32 i) { if (Grid3f.GetBlockData(i).IsValid()) { Blocks[i] = MakeUnique<BlockAtomicData>(); BlockAtomicData& Data= *Blocks[i]; for (int32 j = 0; j < FBlockedGrid3i::BlockElemCount; ++j) { Data[j] = 0; } } }, !bThreadedBuild)
```

<a id="sym-1436446"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::compute_intersections::FAtomicGrid3i::FAtomicGrid3i::__anon44a7f8301502

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 1070 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::compute_intersections::FAtomicGrid3i::FAtomicGrid3i::__anon44a7f8301502(int32 i)
```

Лямбда AST · строки 1070–1080

```
1069 Захват лямбды — [this, &Grid3f]
1071 Если (Grid3f.GetBlockData(i).IsValid())
1073   Записывает в Blocks[i] значение MakeUnique<BlockAtomicData>()
1074   Объявляет — BlockAtomicData& Data= *Blocks[i];
1075   Цикл — for (int32 j = 0; j < FBlockedGrid3i::BlockElemCount; ++j)
1077     Записывает в Data[j] значение 0
```

<a id="sym-1436447"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::compute_intersections::__anon44a7f8301602

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 1091 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::compute_intersections::__anon44a7f8301602(int32 TID)
```

Лямбда AST · строки 1091–1174

```
1090 Захват лямбды — [this, Origin, DX, NI, NJ, NK, &IntersectionCountGrid, &AtomicGrid3i, &bCancel]
1092 Объявляет — double ox = (double)Origin[0], oy = (double)Origin[1], oz = (double)Origin[2];
1093 Объявляет — double invdx = 1.0 / DX;
1095 Если (!Mesh->IsTriangle(TID))
1097   Завершает вызов без значения
1099 Если (TID % 100 == 0 && CancelF() == true)
1101   Записывает в bCancel значение true
1103 Если (bCancel)
1105   Завершает вызов без значения
1108 Объявляет — FVector3d xp = FVector3d::Zero(), xq = FVector3d::Zero(), xr = FVector3d::Zero();
1109 Вызывает Mesh->GetTriVertices(TID, xp, xq, xr)
1112 Объявляет — bool neg_x = false;
1113 Если (InsideMode == EInsideModes::WindingCount)
1115   Объявляет — FVector3d n = VectorUtil::NormalDirection(xp, xq, xr);
1116   Записывает в neg_x значение n.X > 0
1120 Объявляет — double fip = (xp[0] - ox) * invdx, fjp = (xp[1] - oy) * invdx, fkp = (xp[2] - oz) * invdx;
1121 Объявляет — double fiq = (xq[0] - ox) * invdx, fjq = (xq[1] - oy) * invdx, fkq = (xq[2] - oz) * invdx;
1122 Объявляет — double fir = (xr[0] - ox) * invdx, fjr = (xr[1] - oy) * invdx, fkr = (xr[2] - oz) * invdx;
1125 Объявляет — int32 j0 = FMath::Clamp(FMath::CeilToInt32(FMath::Min3(fjp, fjq, fjr)), 0, NJ - 1);
1126 Объявляет — int32 j1 = FMath::Clamp(FMath::FloorToInt32(FMath::Max3(fjp, fjq, fjr)), 0, NJ - 1);
1127 Объявляет — int32 k0 = FMath::Clamp(FMath::CeilToInt32(FMath::Min3(fkp, fkq, fkr)), 0, NK - 1);
1128 Объявляет — int32 k1 = FMath::Clamp(FMath::FloorToInt32(FMath::Max3(fkp, fkq, fkr)), 0, NK - 1);
1131 Объявляет — auto AtomicIncDec = [&AtomicGrid3i, neg_x](const int32 i, const int32 j, const int32 k) { int32 BlockIndex, LocalIndex; AtomicGrid3i.GetBlockAndLocalIndex(i, j, k, BlockIndex, LocalIndex); // note the grid has been pre-allocated, so the blocks will exist auto& ABlock = *AtomicGrid3i.Blocks[BlockIndex]; std::atomic<int32>& value = ABlock[LocalIndex]; if (neg_x) { value.fetch_sub(1, std::memory_order_relaxed); } else { value.fetch_add(1, std::memory_order_relaxed); } };
1150 Цикл — for (int K = k0; K <= k1; ++K)
1152   Цикл — for (int J = j0; J <= j1; ++J)
1154     Объявляет — double A, B, C;
1155     Если (PointInTriangle2d(J, K, fjp, fkp, fjq, fkq, fjr, fkr, A, B, C))
1157       Объявляет — double fi = A * fip + B * fiq + C * fir;
1158       Объявляет — int i_interval = FMath::CeilToInt32(fi);
1159       Если (i_interval < 0)
1161         Вызывает AtomicIncDec(0, J, K)
1163       Иначе
1163         Если (i_interval < NI)
1165           Вызывает AtomicIncDec(i_interval, J, K)
1167         Иначе
```

<a id="sym-1436448"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::compute_intersections::__anon44a7f8301602::__anon44a7f8301702

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 1132 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::compute_intersections::__anon44a7f8301602::__anon44a7f8301702(const int32 i, const int32 j, const int32 k)
```

Лямбда AST · строки 1132–1147

```
1131 Захват лямбды — [&AtomicGrid3i, neg_x]
1133 Объявляет — int32 BlockIndex, LocalIndex;
1134 Вызывает AtomicGrid3i.GetBlockAndLocalIndex(i, j, k, BlockIndex, LocalIndex)
1137 Объявляет — auto& ABlock = *AtomicGrid3i.Blocks[BlockIndex];
1138 Объявляет — std::atomic<int32>& value = ABlock[LocalIndex];
1139 Если (neg_x)
1141   Вызывает value.fetch_sub(1, std::memory_order_relaxed)
1143 Иначе
1145   Вызывает value.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1436449"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::compute_intersections::__anon44a7f8301802

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 1180 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::compute_intersections::__anon44a7f8301802(const int32 blockid)
```

Лямбда AST · строки 1180–1199

```
1179 Захват лямбды — [&IntersectionCountGrid, &AtomicGrid3i]
1181 Объявляет — TUniquePtr<typename FAtomicGrid3i::BlockAtomicData>& AtomicBlockPtr = AtomicGrid3i.Blocks[blockid];
1183 Если (AtomicBlockPtr.IsValid())
1185   Объявляет — FVector3i BlockIJK = AtomicGrid3i.BlockIndexToBlockIJK(blockid);
1186   Объявляет — FBlockedGrid3i::BlockData3Type& BlockData = IntersectionCountGrid.TouchBlockData(BlockIJK);
1187   Объявляет — const typename FAtomicGrid3i::BlockAtomicData& AtomicBlockData = *AtomicBlockPtr;
1189   Цикл — for (int32 j = 0; j < FBlockedGrid3i::BlockElemCount; ++j)
1191     Объявляет — const int32 Count = AtomicBlockData[j];
1192     Записывает в BlockData.At(j) значение Count
1196   Вызывает AtomicBlockPtr.Reset()
```

<a id="sym-1436450"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::compute_signs

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 1204 · function

```
void UE::Geometry::TSparseNarrowBandMeshSDF::compute_signs(int32 NI,int32 NJ,int32 NK,const FBlockedGrid3i & IntersectionCountGrid,FBlockedGrid3f & Distances)
```

AST · строки 1204–1378

```
1206 Если (bUseParallel)
1208   Объявляет — bool bCancel = false;
1210   Объявляет — const FVector3i BlockDims = Distances.GetBlockDimensions();
1212   Вызывает ParallelFor(BlockDims.Y * BlockDims.Z, [this, BlockDims, &Distances, &IntersectionCountGrid, &bCancel](int32 BlockRowID) { const FVector3i GridDims = Distances.GetDimensions(); if (BlockRowID % 10 == 0 && CancelF() == true) { bCancel = true; } if (bCancel) { return; } constexpr int32 BlockSize = FBlockedGrid3f::BlockSize; TStaticArray<int32, BlockSize*BlockSize> BlockCrossSection; for (int32 i = 0, I = BlockSize * BlockSize; i < I; ++i) { BlockCrossSection[i] = 0; } // 2d array linearized as BlockRowID = BlockJ + BlockDims[1]*BlockK const int32 BlockJ = BlockRowID % BlockDims[1]; const int32 BlockK = BlockRowID / BlockDims[1]; FVector3i BlockIJK(0, BlockJ, BlockK); for ( BlockIJK[0] = 0; BlockIJK[0] < BlockDims[0]; ++BlockIJK[0]) { if (Distances.IsBlockAllocated(BlockIJK)) { checkSlow(IntersectionCountGrid.IsBlockAllocated(BlockIJK)); FBlockedGrid3f::BlockData3Type& DistanceBlockData = Distances.TouchBlockData(BlockIJK); const FBlockedGrid3i::BlockData3Type& IntersectionCountBlockData = *IntersectionCountGrid.GetBlockData(BlockIJK); // note, some data values stored in the blocks are formally outside the dimensions of the grids.. // so this loop potentially touches some regions that will never be accessed. for (int32 k = 0; k < BlockSize; ++k) { for (int32 j = 0; j < BlockSize; ++j) { int32& total_count = BlockCrossSection[j + k * BlockSize]; for (int32 i = 0; i < BlockSize; ++i) { const int32 LocalIndex = TBlockData3Layout<BlockSize>::ToLinear(i, j, k); total_count += IntersectionCountBlockData.At(LocalIndex); if ( (InsideMode == EInsideModes::WindingCount && total_count > 0) || (InsideMode == EInsideModes::CrossingCount && total_count % 2 == 1) ) { // we are inside the mesh float& d = DistanceBlockData.At(LocalIndex); d = -FMath::Abs(d); } } } } } else { checkSlow(!IntersectionCountGrid.IsBlockAllocated(BlockIJK)); // the block isn't allocated - so it should all share the same state (inside or outside) for water-tight meshes, // but the counting method used for sign assignment may produce odd results for non water-tight meshes where a block // far from the narrow band may have both inside and outside elements. // count the number of "inside" cells on the (already processed) neighbor block face adjacent to BlockIJK int32 NumInsideCells = 0; { for (int32 index = 0, IndexMax = BlockSize * BlockSize; index < IndexMax; ++index) { const int32 total_count = BlockCrossSection[index]; if ( (InsideMode == EInsideModes::WindingCount && total_count > 0) || (InsideMode == EInsideModes::CrossingCount && total_count % 2 == 1) ) { NumInsideCells++; } } } switch (NumInsideCells) { case 0: { // neighbor is all outside - this unallocated block can be represented by existing positive value ( do nothing) break; } case (BlockSize * BlockSize): { // neighbor is all inside - the unallocated block can be represented by single negative // we are inside the mesh Distances.ProcessBlockDefaultValue(BlockIJK, [](float& value) {value = -FMath::Abs(value); }); break; } default: { // allocate the block (unique blocks can be allocated in parallel) FBlockedGrid3f::BlockData3Type& DistanceBlockData = Distances.TouchBlockData(BlockIJK); for (int32 k = 0; k < BlockSize; ++k) { for (int32 j = 0; j < BlockSize; ++j) { const int32 total_count = BlockCrossSection[j + k * BlockSize]; for (int32 i = 0; i < BlockSize; ++i) { const int32 LocalIndex = TBlockData3Layout<BlockSize>::ToLinear(i, j, k); if ( (InsideMode == EInsideModes::WindingCount && total_count > 0) || (InsideMode == EInsideModes::CrossingCount && total_count % 2 == 1) ) { // we are inside the mesh float& d = DistanceBlockData.At(LocalIndex); d = -FMath::Abs(d); } } } } break; } } } } }, !this->bUseParallel)
1351 Иначе
1353   Цикл — for (int K = 0; K < NK; ++K)
1355     Если (CancelF())
1357       Завершает вызов без значения
1360     Цикл — for (int J = 0; J < NJ; ++J)
1362       Объявляет — int total_count = 0;
1363       Цикл — for (int I = 0; I < NI; ++I)
1365         Обновляет total_count операцией += с IntersectionCountGrid.GetValue(I, J, K)
1366         Если ( (InsideMode == EInsideModes::WindingCount && total_count > 0) || (InsideMode == EInsideModes::CrossingCount && total_count % 2 == 1) )
1372           Вызывает Distances.ProcessValue(I, J, K, [](float& value){value = -value;})
```

<a id="sym-1436451"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::compute_signs::__anon44a7f8301902

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 1213 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::compute_signs::__anon44a7f8301902(int32 BlockRowID)
```

Лямбда AST · строки 1213–1348

```
1212 Захват лямбды — [this, BlockDims, &Distances, &IntersectionCountGrid, &bCancel]
1214 Объявляет — const FVector3i GridDims = Distances.GetDimensions();
1215 Если (BlockRowID % 10 == 0 && CancelF() == true)
1217   Записывает в bCancel значение true
1220 Если (bCancel)
1222   Завершает вызов без значения
1225 Объявляет — constexpr int32 BlockSize = FBlockedGrid3f::BlockSize;
1226 Объявляет — TStaticArray<int32, BlockSize*BlockSize> BlockCrossSection;
1227 Цикл — for (int32 i = 0, I = BlockSize * BlockSize; i < I; ++i)
1229   Записывает в BlockCrossSection[i] значение 0
1233 Объявляет — const int32 BlockJ = BlockRowID % BlockDims[1];
1234 Объявляет — const int32 BlockK = BlockRowID / BlockDims[1];
1235 Объявляет — FVector3i BlockIJK(0, BlockJ, BlockK);
1236 Цикл — for ( BlockIJK[0] = 0; BlockIJK[0] < BlockDims[0]; ++BlockIJK[0])
1238   Если (Distances.IsBlockAllocated(BlockIJK))
1240     Вызывает checkSlow(IntersectionCountGrid.IsBlockAllocated(BlockIJK))
1242     Объявляет — FBlockedGrid3f::BlockData3Type& DistanceBlockData = Distances.TouchBlockData(BlockIJK);
1243     Объявляет — const FBlockedGrid3i::BlockData3Type& IntersectionCountBlockData = *IntersectionCountGrid.GetBlockData(BlockIJK);
1247     Цикл — for (int32 k = 0; k < BlockSize; ++k)
1249       Цикл — for (int32 j = 0; j < BlockSize; ++j)
1251         Объявляет — int32& total_count = BlockCrossSection[j + k * BlockSize];
1253         Цикл — for (int32 i = 0; i < BlockSize; ++i)
1255           Объявляет — const int32 LocalIndex = TBlockData3Layout<BlockSize>::ToLinear(i, j, k);
1257           Обновляет total_count операцией += с IntersectionCountBlockData.At(LocalIndex)
1259           Если ( (InsideMode == EInsideModes::WindingCount && total_count > 0) || (InsideMode == EInsideModes::CrossingCount && total_count % 2 == 1) )
1265             Объявляет — float& d = DistanceBlockData.At(LocalIndex);
1266             Записывает в d значение -FMath::Abs(d)
1274   Иначе
1276     Вызывает checkSlow(!IntersectionCountGrid.IsBlockAllocated(BlockIJK))
1283     Объявляет — int32 NumInsideCells = 0;
1285     Цикл — for (int32 index = 0, IndexMax = BlockSize * BlockSize; index < IndexMax; ++index)
1287       Объявляет — const int32 total_count = BlockCrossSection[index];
1288       Если ( (InsideMode == EInsideModes::WindingCount && total_count > 0) || (InsideMode == EInsideModes::CrossingCount && total_count % 2 == 1) )
1293         Операция — NumInsideCells++
1299     Выбор ветви — switch (NumInsideCells)
1301       Ветка 0
1304         Выходит из ближайшего цикла или switch — break;
1306       Ветка (BlockSize * BlockSize)
1310         Вызывает Distances.ProcessBlockDefaultValue(BlockIJK, [](float& value) {value = -FMath::Abs(value); })
1311         Выходит из ближайшего цикла или switch — break;
1313       Ветка default
1316         Объявляет — FBlockedGrid3f::BlockData3Type& DistanceBlockData = Distances.TouchBlockData(BlockIJK);
1318         Цикл — for (int32 k = 0; k < BlockSize; ++k)
1320           Цикл — for (int32 j = 0; j < BlockSize; ++j)
1322             Объявляет — const int32 total_count = BlockCrossSection[j + k * BlockSize];
1324             Цикл — for (int32 i = 0; i < BlockSize; ++i)
1326               Объявляет — const int32 LocalIndex = TBlockData3Layout<BlockSize>::ToLinear(i, j, k);
1328               Если ( (InsideMode == EInsideModes::WindingCount && total_count > 0) || (InsideMode == EInsideModes::CrossingCount && total_count % 2 == 1) )
1334                 Объявляет — float& d = DistanceBlockData.At(LocalIndex);
1335                 Записывает в d значение -FMath::Abs(d)
1342         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1436452"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::compute_signs::__anon44a7f8301902::__anon44a7f8301a02

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 1310 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::compute_signs::__anon44a7f8301902::__anon44a7f8301a02(float& value)
```

Лямбда AST · строки 1310–1310

```
1310 Захват лямбды — []
1310 Записывает в value значение -FMath::Abs(value)
```

<a id="sym-1436453"></a>

## UE::Geometry::TSparseNarrowBandMeshSDF::compute_signs::__anon44a7f8301b02

Source/Runtime/GeometryCore/Public/Implicit/SparseNarrowBandMeshSDF.h, строка 1372 · function

```
UE::Geometry::TSparseNarrowBandMeshSDF::compute_signs::__anon44a7f8301b02(float& value)
```

Лямбда AST · строки 1372–1372

```
1372 Захват лямбды — []
1372 Записывает в value значение -value
```

<a id="sym-1436454"></a>

## UE::Geometry::TSweepingMeshSDF::UnitCellSize

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 54 · function

```
CellSizeType UE::Geometry::TSweepingMeshSDF::UnitCellSize()
```

Возвращает результат CellSizeType с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает CellSizeType(1)
```

<a id="sym-1436455"></a>

## UE::Geometry::TSweepingMeshSDF::SetCellSize

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 62 · function

```
void UE::Geometry::TSweepingMeshSDF::SetCellSize(float InCellSize)
```

AST · строки 62–65

```
64 Записывает в CellSize значение CellSizeType(InCellSize)
```

<a id="sym-1436456"></a>

## UE::Geometry::TSweepingMeshSDF::__anonbad127160102

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 125 · function

```
UE::Geometry::TSweepingMeshSDF::__anonbad127160102()
```

Лямбда AST · строки 125–127

```
124 Захват лямбды — []
126 Возвращает false
```

<a id="sym-1436457"></a>

## UE::Geometry::TSweepingMeshSDF::TSweepingMeshSDF

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 147 · function

```
UE::Geometry::TSweepingMeshSDF::TSweepingMeshSDF(const TriangleMeshType * Mesh=nullptr,CellSizeType InCellSize=UnitCellSize (),TMeshAABBTree3<TriangleMeshType> * Spatial=nullptr)
```

AST · строки 147–149

```
147 Инициализирует — : Mesh(Mesh), Spatial(Spatial), CellSize(InCellSize), GridOrigin(0)
148 Пустое тело функции.
```

<a id="sym-1436458"></a>

## UE::Geometry::TSweepingMeshSDF::Empty

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 154 · function

```
void UE::Geometry::TSweepingMeshSDF::Empty()
```

AST · строки 154–159

```
156 Вызывает Grid.Resize(0, 0, 0, EAllowShrinking::Yes)
157 Вызывает ClosestTriGrid.Resize(0, 0, 0, EAllowShrinking::Yes)
158 Вызывает IntersectionsGrid.Resize(0, 0, 0, EAllowShrinking::Yes)
```

<a id="sym-1436459"></a>

## UE::Geometry::TSweepingMeshSDF::MakeInterpolant

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 163 · function

```
TTriLinearGridInterpolant<FDenseGrid3f,InterpolantRealType,bScalarCellSize> UE::Geometry::TSweepingMeshSDF::MakeInterpolant()
```

AST · строки 163–167

```
165 Операция — using InterpVecType = TVector<InterpolantRealType>;
166 Возвращает TTriLinearGridInterpolant<FDenseGrid3f, InterpolantRealType, bScalarCellSize>(&Grid, (InterpVecType)GridOrigin, (InterpVecType)CellSize, Dimensions())
```

<a id="sym-1436460"></a>

## UE::Geometry::TSweepingMeshSDF::ShouldUseSpatial

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 178 · function

```
bool UE::Geometry::TSweepingMeshSDF::ShouldUseSpatial(int ExactCells,double CellSize,double AvgEdgeLen)
```

AST · строки 178–183

```
180 Объявляет — double EdgesPerCell = CellSize / AvgEdgeLen;
181 Объявляет — double EdgesPerBand = ExactCells * EdgesPerCell;
182 Возвращает ExactCells > 1 && EdgesPerBand >= .25
```

<a id="sym-1436461"></a>

## UE::Geometry::TSweepingMeshSDF::Validate

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 185 · function

```
bool UE::Geometry::TSweepingMeshSDF::Validate(const FAxisAlignedBox3d & Bounds)
```

AST · строки 185–200

```
187 Если (Bounds.IsEmpty() || !FMath::IsFinite(Bounds.MaxDim()))
189   Возвращает false
191 Если (!IsValid(CellSize))
193   Возвращает false
195 Если (ApproxMaxCellsPerDimension < 5)
197   Возвращает false
199 Возвращает true
```

<a id="sym-1436462"></a>

## UE::Geometry::TSweepingMeshSDF::Compute

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 207 · function

```
bool UE::Geometry::TSweepingMeshSDF::Compute(FAxisAlignedBox3d Bounds)
```

AST · строки 207–256

```
209 Если (!ensure(Validate(Bounds)))
211   Возвращает false
214 Если (!ensureMsgf(ExactBandWidth*2 < ApproxMaxCellsPerDimension, TEXT("Cannot request band wider than half the max cells per dimension")))
216   Записывает в ExactBandWidth значение FMath::Max(ApproxMaxCellsPerDimension/2-1, 1)
219 Объявляет — FVector3d ExpandedDiagonal = (Bounds.Diagonal() + ExpandBounds * 2.0);
220 Объявляет — FVector3d ApproxVoxelsPerDim = (FVector3d)(ExpandedDiagonal / CellSize);
221 Объявляет — int32 MaxVoxelsDim = VectorUtil::Max3Index(ApproxVoxelsPerDim);
222 Если (!ensureMsgf(ApproxVoxelsPerDim[MaxVoxelsDim] <= ApproxMaxCellsPerDimension - 2 * ExactBandWidth, TEXT("SDF resolution clamped to avoid excessive memory use")))
224   Объявляет — float CellSizeFactor = float(ExpandedDiagonal[MaxVoxelsDim] / (ApproxMaxCellsPerDimension - 2 * ExactBandWidth)) / GetDim(CellSize, MaxVoxelsDim);
225   Обновляет CellSize операцией *= с CellSizeFactor
226   Если (!ensure(IsValid(CellSize)))
228     Возвращает false
232 Объявляет — CellSizeType fBufferWidth = float(ExactBandWidth) * CellSize;
233 Если (ComputeMode == EComputeModes::NarrowBand_SpatialFloodFill)
235   Если (bScalarCellSize)
237     Записывает в fBufferWidth значение (float)FMath::Max(fBufferWidth, float(NarrowBandMaxDistance))
239   Иначе
241     Цикл — for (int32 Idx = 0; Idx < 3; ++Idx)
243       Записывает в fBufferWidth значение FMath::Max(fBufferWidth, float(NarrowBandMaxDistance))
247 Объявляет — FVector3f UseOrigin = (FVector3f)Bounds.Min - fBufferWidth * FVector3f::One() - (FVector3f)ExpandBounds;
248 Объявляет — FVector3f max = (FVector3f)Bounds.Max + fBufferWidth * FVector3f::One() + (FVector3f)ExpandBounds;
249 Объявляет — FVector3i UseDims( (int)((max.X - UseOrigin.X) / GetDim(CellSize, 0)) + 1, (int)((max.Y - UseOrigin.Y) / GetDim(CellSize, 1)) + 1, (int)((max.Z - UseOrigin.Z) / GetDim(CellSize, 2)) + 1 );
255 Возвращает Compute(UseOrigin, UseDims)
```

<a id="sym-1436463"></a>

## UE::Geometry::TSweepingMeshSDF::Compute

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 264 · function

```
bool UE::Geometry::TSweepingMeshSDF::Compute(FVector3f InGridOrigin,FVector3i InDimensions)
```

AST · строки 264–307

```
266 Записывает в GridOrigin значение InGridOrigin
267 Объявляет — int NI = InDimensions.X;
268 Объявляет — int NJ = InDimensions.Y;
269 Объявляет — int NK = InDimensions.Z;
272 Если (NI < 0 || NJ < 0 || NK < 0)
274   Возвращает false
277 Если (ComputeMode == EComputeModes::NarrowBand_SpatialFloodFill)
279   Если (!ensureMsgf(Spatial && NarrowBandMaxDistance != 0, TEXT("SweepingMeshSDF::Compute: must set Spatial data structure and band max distance")))
281     Возвращает false
283   Вызывает make_level_set3_parallel_floodfill(GridOrigin, CellSize, NI, NJ, NK, Grid)
285 Иначе
287   Если (bUseParallel)
289     Если (Spatial != nullptr)
291       Вызывает make_level_set3_parallel_spatial(GridOrigin, CellSize, NI, NJ, NK, Grid, ExactBandWidth)
293     Иначе
295       Вызывает make_level_set3_parallel(GridOrigin, CellSize, NI, NJ, NK, Grid, ExactBandWidth)
298   Иначе
300     Вызывает make_level_set3(GridOrigin, CellSize, NI, NJ, NK, Grid, ExactBandWidth)
304 Вызывает CleanupUnwanted()
306 Возвращает !CancelF()
```

<a id="sym-1436464"></a>

## UE::Geometry::TSweepingMeshSDF::Dimensions

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 311 · function

```
FVector3i UE::Geometry::TSweepingMeshSDF::Dimensions() const
```

Возвращает результат Grid.GetDimensions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает Grid.GetDimensions()
```

<a id="sym-1436465"></a>

## UE::Geometry::TSweepingMeshSDF::GetClosestTriGrid

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 317 · function

```
const FDenseGrid3i & UE::Geometry::TSweepingMeshSDF::GetClosestTriGrid() const
```

Границы Ctags · строки 317–321

```
319 Вызывает checkf(bWantClosestTriGrid, TEXT("Set bWantClosestTriGrid=true to return this value"))
320 Возвращает ClosestTriGrid
```

<a id="sym-1436466"></a>

## UE::Geometry::TSweepingMeshSDF::GetIntersectionsGrid

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 322 · function

```
const FDenseGrid3i & UE::Geometry::TSweepingMeshSDF::GetIntersectionsGrid() const
```

Границы Ctags · строки 322–326

```
324 Вызывает checkf(bWantIntersectionsGrid, TEXT("Set bWantIntersectionsGrid=true to return this value"))
325 Возвращает IntersectionsGrid
```

<a id="sym-1436467"></a>

## UE::Geometry::TSweepingMeshSDF::At

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 328 · function

```
float UE::Geometry::TSweepingMeshSDF::At(int I,int J,int K) const
```

Возвращает результат Grid.GetValue с аргументами I, J, K. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–331

```
330 Возвращает Grid.GetValue(I, J, K)
```

<a id="sym-1436468"></a>

## UE::Geometry::TSweepingMeshSDF::operator []

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 333 · function

```
float UE::Geometry::TSweepingMeshSDF::operator [](const FVector3i & Idx) const
```

Возвращает результат Grid.GetValue с аргументами Idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает Grid.GetValue(Idx)
```

<a id="sym-1436469"></a>

## UE::Geometry::TSweepingMeshSDF::CellCenter

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 338 · function

```
FVector3f UE::Geometry::TSweepingMeshSDF::CellCenter(int I,int J,int K) const
```

AST · строки 338–341

```
340 Возвращает cell_center(FVector3i(I, J, K))
```

<a id="sym-1436470"></a>

## UE::Geometry::TSweepingMeshSDF::GetValue

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 343 · function

```
float UE::Geometry::TSweepingMeshSDF::GetValue(FVector3i Idx) const
```

Возвращает результат Grid.GetValue с аргументами Idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–346

```
345 Возвращает Grid.GetValue(Idx)
```

<a id="sym-1436471"></a>

## UE::Geometry::TSweepingMeshSDF::cell_center

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 349 · function

```
FVector3f UE::Geometry::TSweepingMeshSDF::cell_center(FVector3i IJK) const
```

AST · строки 349–354

```
351 Возвращает FVector3f((float)IJK.X * GetDim(CellSize, 0) + GridOrigin[0], (float)IJK.Y * GetDim(CellSize, 1) + GridOrigin[1], (float)IJK.Z * GetDim(CellSize, 2) + GridOrigin[2])
```

<a id="sym-1436472"></a>

## UE::Geometry::TSweepingMeshSDF::upper_bound

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 356 · function

```
float UE::Geometry::TSweepingMeshSDF::upper_bound(const FDenseGrid3f & GridIn) const
```

AST · строки 356–359

```
358 Возвращает float(GridIn.GetDimensions().X) * GetDim(CellSize, 0) + float(GridIn.GetDimensions().Y) * GetDim(CellSize, 1) + float(GridIn.GetDimensions().Z) * GetDim(CellSize, 2)
```

<a id="sym-1436473"></a>

## UE::Geometry::TSweepingMeshSDF::cell_tri_dist

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 361 · function

```
float UE::Geometry::TSweepingMeshSDF::cell_tri_dist(const FVector3i & Idx,int TID) const
```

AST · строки 361–367

```
363 Объявляет — FVector3d xp, xq, xr;
364 Объявляет — FVector3d c = cell_center(Idx);
365 Вызывает Mesh->GetTriVertices(TID, xp, xq, xr)
366 Возвращает (float)PointTriangleDistance(c, xp, xq, xr)
```

<a id="sym-1436474"></a>

## UE::Geometry::TSweepingMeshSDF::make_level_set3

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 370 · function

```
void UE::Geometry::TSweepingMeshSDF::make_level_set3(FVector3f Origin,CellSizeType DX,int NI,int NJ,int NK,FDenseGrid3f & Distances,int ExactBand)
```

AST · строки 370–482

```
372 Вызывает Distances.Resize(NI, NJ, NK)
373 Вызывает Distances.Assign(upper_bound(Distances))
376 Объявляет — FDenseGrid3i& closest_tri = ClosestTriGrid;
377 Вызывает ClosestTriGrid.Resize(NI, NJ, NK)
378 Вызывает ClosestTriGrid.Assign(-1)
381 Объявляет — FDenseGrid3i& intersection_count = IntersectionsGrid;
382 Вызывает IntersectionsGrid.Resize(NI, NJ, NK)
383 Вызывает IntersectionsGrid.Assign(0)
388 Объявляет — CellSizeTyped ddx = (CellSizeTyped)DX;
389 Объявляет — double ox = (double)Origin[0], oy = (double)Origin[1], oz = (double)Origin[2];
390 Объявляет — FVector3d xp, xq, xr;
391 Цикл — for (int TID = 0; TID < Mesh->MaxTriangleID(); TID++)
393   Если (!Mesh->IsTriangle(TID))
395     Переходит к следующей итерации — continue;
397   Если (TID % 100 == 0 && CancelF())
399     Выходит из ближайшего цикла или switch — break;
401   Вызывает Mesh->GetTriVertices(TID, xp, xq, xr)
404   Объявляет — double fip = (xp[0] - ox) / GetDim(ddx, 0), fjp = (xp[1] - oy) / GetDim(ddx, 1), fkp = (xp[2] - oz) / GetDim(ddx, 2);
405   Объявляет — double fiq = (xq[0] - ox) / GetDim(ddx, 0), fjq = (xq[1] - oy) / GetDim(ddx, 1), fkq = (xq[2] - oz) / GetDim(ddx, 2);
406   Объявляет — double fir = (xr[0] - ox) / GetDim(ddx, 0), fjr = (xr[1] - oy) / GetDim(ddx, 1), fkr = (xr[2] - oz) / GetDim(ddx, 2);
409   Объявляет — int i0 = FMath::Clamp(((int)FMath::Min3(fip, fiq, fir)) - ExactBand, 0, NI - 1);
410   Объявляет — int i1 = FMath::Clamp(((int)FMath::Max3(fip, fiq, fir)) + ExactBand + 1, 0, NI - 1);
411   Объявляет — int j0 = FMath::Clamp(((int)FMath::Min3(fjp, fjq, fjr)) - ExactBand, 0, NJ - 1);
412   Объявляет — int j1 = FMath::Clamp(((int)FMath::Max3(fjp, fjq, fjr)) + ExactBand + 1, 0, NJ - 1);
413   Объявляет — int k0 = FMath::Clamp(((int)FMath::Min3(fkp, fkq, fkr)) - ExactBand, 0, NK - 1);
414   Объявляет — int k1 = FMath::Clamp(((int)FMath::Max3(fkp, fkq, fkr)) + ExactBand + 1, 0, NK - 1);
418   Цикл — for (int K = k0; K <= k1; ++K)
419     Цикл — for (int J = j0; J <= j1; ++J)
420       Цикл — for (int I = i0; I <= i1; ++I)
421         Объявляет — FVector3d gx((float)I * GetDim(DX, 0) + Origin[0], (float)J * GetDim(DX, 1) + Origin[1], (float)K * GetDim(DX, 2) + Origin[2]);
422         Объявляет — float d = (float)PointTriangleDistance(gx, xp, xq, xr);
423         Если (d < Distances.At(I, J, K))
424           Записывает в Distances.At(I, J, K) значение d
425           Записывает в closest_tri.At(I, J, K) значение TID
431 Если (CancelF())
433   Завершает вызов без значения
436 Если (bComputeSigns == true)
438   Вызывает compute_intersections(Origin, DX, NI, NJ, NK, intersection_count)
439   Если (CancelF())
441     Завершает вызов без значения
444   Если (ComputeMode == EComputeModes::FullGrid)
447     Цикл — for (int pass = 0; pass < 2; ++pass)
449       Вызывает sweep_pass(Origin, DX, Distances, closest_tri)
450       Если (CancelF())
452         Завершает вызов без значения
456   Иначе
463   Вызывает compute_signs(NI, NJ, NK, Distances, intersection_count)
464   Если (CancelF())
466     Завершает вызов без значения
469   Если (!bWantIntersectionsGrid)
472     Вызывает intersection_count.Resize(0,0,0,EAllowShrinking::Yes)
476 Если (!bWantClosestTriGrid)
479   Вызывает closest_tri.Resize(0,0,0,EAllowShrinking::Yes)
```

<a id="sym-1436475"></a>

## UE::Geometry::TSweepingMeshSDF::make_level_set3_parallel

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 489 · function

```
void UE::Geometry::TSweepingMeshSDF::make_level_set3_parallel(FVector3f Origin,CellSizeType DX,int NI,int NJ,int NK,FDenseGrid3f & Distances,int ExactBand)
```

AST · строки 489–617

```
491 Вызывает Distances.Resize(NI, NJ, NK)
492 Вызывает Distances.Assign(upper_bound(Grid))
495 Объявляет — FDenseGrid3i& closest_tri = ClosestTriGrid;
496 Вызывает ClosestTriGrid.Resize(NI, NJ, NK)
497 Вызывает ClosestTriGrid.Assign(-1)
500 Объявляет — FDenseGrid3i& intersection_count = IntersectionsGrid;
501 Вызывает IntersectionsGrid.Resize(NI, NJ, NK)
502 Вызывает IntersectionsGrid.Assign(0)
504 Объявляет — double ox = (double)Origin[0], oy = (double)Origin[1], oz = (double)Origin[2];
505 Объявляет — CellSizeTyped invdx = CellSizeTyped(UnitCellSize()) / (CellSizeTyped)DX;
513 Объявляет — int wi = NI / 2, wj = NJ / 2, wk = NK / 2;
514 Объявляет — FCriticalSection GridSections[8];
516 Объявляет — bool bAbort = false;
517 Вызывает ParallelFor(Mesh->MaxTriangleID(), [this, &Origin, DX, NI, NJ, NK, &Distances, ExactBand, &closest_tri, &intersection_count, ox, oy, oz, invdx, wi, wj, wk, &GridSections, &bAbort](int TID) { if (!Mesh->IsTriangle(TID)) { return; } if (TID % 100 == 0) { bAbort = CancelF(); } if (bAbort) { return; } FVector3d xp = FVector3d::Zero(), xq = FVector3d::Zero(), xr = FVector3d::Zero(); Mesh->GetTriVertices(TID, xp, xq, xr); // real IJK coordinates of xp/xq/xr double fip = (xp[0] - ox) * GetDim(invdx, 0), fjp = (xp[1] - oy) * GetDim(invdx, 1), fkp = (xp[2] - oz) * GetDim(invdx, 2); double fiq = (xq[0] - ox) * GetDim(invdx, 0), fjq = (xq[1] - oy) * GetDim(invdx, 1), fkq = (xq[2] - oz) * GetDim(invdx, 2); double fir = (xr[0] - ox) * GetDim(invdx, 0), fjr = (xr[1] - oy) * GetDim(invdx, 1), fkr = (xr[2] - oz) * GetDim(invdx, 2); // clamped integer bounding box of triangle plus exact-band int i0 = FMath::Clamp(((int)FMath::Min3(fip, fiq, fir)) - ExactBand, 0, NI - 1); int i1 = FMath::Clamp(((int)FMath::Max3(fip, fiq, fir)) + ExactBand + 1, 0, NI - 1); int j0 = FMath::Clamp(((int)FMath::Min3(fjp, fjq, fjr)) - ExactBand, 0, NJ - 1); int j1 = FMath::Clamp(((int)FMath::Max3(fjp, fjq, fjr)) + ExactBand + 1, 0, NJ - 1); int k0 = FMath::Clamp(((int)FMath::Min3(fkp, fkq, fkr)) - ExactBand, 0, NK - 1); int k1 = FMath::Clamp(((int)FMath::Max3(fkp, fkq, fkr)) + ExactBand + 1, 0, NK - 1); // compute distance for each tri inside this bounding box // note: this can be very conservative if the triangle is large and on diagonal to Grid axes for (int K = k0; K <= k1; ++K) { for (int J = j0; J <= j1; ++J) { int base_idx = ((J < wj) ? 0 : 1) | ((K < wk) ? 0 : 2); // construct index into spinlocks array for (int I = i0; I <= i1; ++I) { FVector3d gx((float)I * GetDim(DX, 0) + Origin[0], (float)J * GetDim(DX, 1) + Origin[1], (float)K * GetDim(DX, 2) + Origin[2]); float d = (float)PointTriangleDistance(gx, xp, xq, xr); if (d < Distances.At(I, J, K)) { int lock_idx = base_idx | ((I < wi) ? 0 : 4); FScopeLock GridLock(&GridSections[lock_idx]); if (d < Distances.At(I, J, K)) { // have to check again in case Grid changed in another thread... Distances.At(I, J, K) = d; closest_tri.At(I, J, K) = TID; } } } } } })
571 Если (CancelF())
573   Завершает вызов без значения
577 Если (bComputeSigns == true)
579   Вызывает compute_intersections(Origin, DX, NI, NJ, NK, intersection_count)
580   Если (CancelF())
582     Завершает вызов без значения
585   Если (ComputeMode == EComputeModes::FullGrid)
587     Цикл — for (int pass = 0; pass < 2; ++pass)
588       Вызывает sweep_pass(Origin, DX, Distances, closest_tri)
589       Если (CancelF())
590         Завершает вызов без значения
593   Иначе
599   Вызывает compute_signs(NI, NJ, NK, Distances, intersection_count)
600   Если (CancelF())
602     Завершает вызов без значения
605   Если (!bWantIntersectionsGrid)
608     Вызывает intersection_count.Resize(0, 0, 0, EAllowShrinking::Yes)
612 Если (!bWantClosestTriGrid)
615   Вызывает closest_tri.Resize(0, 0, 0, EAllowShrinking::Yes)
```

<a id="sym-1436476"></a>

## UE::Geometry::TSweepingMeshSDF::make_level_set3_parallel::__anonbad127160202

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 518 · function

```
UE::Geometry::TSweepingMeshSDF::make_level_set3_parallel::__anonbad127160202(int TID)
```

Лямбда AST · строки 518–570

```
517 Захват лямбды — [this, &Origin, DX, NI, NJ, NK, &Distances, ExactBand, &closest_tri, &intersection_count, ox, oy, oz, invdx, wi, wj, wk, &GridSections, &bAbort]
519 Если (!Mesh->IsTriangle(TID))
521   Завершает вызов без значения
523 Если (TID % 100 == 0)
525   Записывает в bAbort значение CancelF()
527 Если (bAbort)
529   Завершает вызов без значения
532 Объявляет — FVector3d xp = FVector3d::Zero(), xq = FVector3d::Zero(), xr = FVector3d::Zero();
533 Вызывает Mesh->GetTriVertices(TID, xp, xq, xr)
536 Объявляет — double fip = (xp[0] - ox) * GetDim(invdx, 0), fjp = (xp[1] - oy) * GetDim(invdx, 1), fkp = (xp[2] - oz) * GetDim(invdx, 2);
537 Объявляет — double fiq = (xq[0] - ox) * GetDim(invdx, 0), fjq = (xq[1] - oy) * GetDim(invdx, 1), fkq = (xq[2] - oz) * GetDim(invdx, 2);
538 Объявляет — double fir = (xr[0] - ox) * GetDim(invdx, 0), fjr = (xr[1] - oy) * GetDim(invdx, 1), fkr = (xr[2] - oz) * GetDim(invdx, 2);
541 Объявляет — int i0 = FMath::Clamp(((int)FMath::Min3(fip, fiq, fir)) - ExactBand, 0, NI - 1);
542 Объявляет — int i1 = FMath::Clamp(((int)FMath::Max3(fip, fiq, fir)) + ExactBand + 1, 0, NI - 1);
543 Объявляет — int j0 = FMath::Clamp(((int)FMath::Min3(fjp, fjq, fjr)) - ExactBand, 0, NJ - 1);
544 Объявляет — int j1 = FMath::Clamp(((int)FMath::Max3(fjp, fjq, fjr)) + ExactBand + 1, 0, NJ - 1);
545 Объявляет — int k0 = FMath::Clamp(((int)FMath::Min3(fkp, fkq, fkr)) - ExactBand, 0, NK - 1);
546 Объявляет — int k1 = FMath::Clamp(((int)FMath::Max3(fkp, fkq, fkr)) + ExactBand + 1, 0, NK - 1);
550 Цикл — for (int K = k0; K <= k1; ++K)
551   Цикл — for (int J = j0; J <= j1; ++J)
552     Объявляет — int base_idx = ((J < wj) ? 0 : 1) | ((K < wk) ? 0 : 2);
554     Цикл — for (int I = i0; I <= i1; ++I)
555       Объявляет — FVector3d gx((float)I * GetDim(DX, 0) + Origin[0], (float)J * GetDim(DX, 1) + Origin[1], (float)K * GetDim(DX, 2) + Origin[2]);
556       Объявляет — float d = (float)PointTriangleDistance(gx, xp, xq, xr);
557       Если (d < Distances.At(I, J, K))
558         Объявляет — int lock_idx = base_idx | ((I < wi) ? 0 : 4);
560         Объявляет — FScopeLock GridLock(&GridSections[lock_idx]);
561         Если (d < Distances.At(I, J, K))
562           Записывает в Distances.At(I, J, K) значение d
563           Записывает в closest_tri.At(I, J, K) значение TID
```

<a id="sym-1436477"></a>

## UE::Geometry::TSweepingMeshSDF::make_level_set3_parallel_spatial

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 621 · function

```
void UE::Geometry::TSweepingMeshSDF::make_level_set3_parallel_spatial(FVector3f Origin,CellSizeType DX,int NI,int NJ,int NK,FDenseGrid3f & Distances,int ExactBand)
```

AST · строки 621–758

```
623 Вызывает Distances.Resize(NI, NJ, NK)
624 Объявляет — float upper_bound = this->upper_bound(Distances);
625 Вызывает Distances.Assign(upper_bound)
628 Объявляет — FDenseGrid3i& closest_tri = ClosestTriGrid;
629 Вызывает ClosestTriGrid.Resize(NI, NJ, NK)
630 Вызывает ClosestTriGrid.Assign(-1)
633 Объявляет — FDenseGrid3i& intersection_count = IntersectionsGrid;
634 Вызывает IntersectionsGrid.Resize(NI, NJ, NK)
635 Вызывает IntersectionsGrid.Assign(0)
637 Объявляет — double ox = (double)Origin[0], oy = (double)Origin[1], oz = (double)Origin[2];
638 Объявляет — CellSizeTyped invdx = CellSizeTyped(UnitCellSize()) / (CellSizeTyped)DX;
649 Объявляет — bool bAbort = false;
650 Вызывает ParallelFor(Mesh->MaxTriangleID(), [this, &Origin, DX, NI, NJ, NK, &Distances, ExactBand, upper_bound, &closest_tri, &intersection_count, ox, oy, oz, invdx, &bAbort](int TID) { if (!Mesh->IsTriangle(TID)) { return; } if (TID % 100 == 0) { bAbort = CancelF(); } if (bAbort) { return; } FVector3d xp = FVector3d::Zero(), xq = FVector3d::Zero(), xr = FVector3d::Zero(); Mesh->GetTriVertices(TID, xp, xq, xr); // real IJK coordinates of xp/xq/xr double fip = (xp[0] - ox) * GetDim(invdx, 0), fjp = (xp[1] - oy) * GetDim(invdx, 1), fkp = (xp[2] - oz) * GetDim(invdx, 2); double fiq = (xq[0] - ox) * GetDim(invdx, 0), fjq = (xq[1] - oy) * GetDim(invdx, 1), fkq = (xq[2] - oz) * GetDim(invdx, 2); double fir = (xr[0] - ox) * GetDim(invdx, 0), fjr = (xr[1] - oy) * GetDim(invdx, 1), fkr = (xr[2] - oz) * GetDim(invdx, 2); // clamped integer bounding box of triangle plus exact-band int i0 = FMath::Clamp(((int)FMath::Min3(fip, fiq, fir)) - ExactBand, 0, NI - 1); int i1 = FMath::Clamp(((int)FMath::Max3(fip, fiq, fir)) + ExactBand + 1, 0, NI - 1); int j0 = FMath::Clamp(((int)FMath::Min3(fjp, fjq, fjr)) - ExactBand, 0, NJ - 1); int j1 = FMath::Clamp(((int)FMath::Max3(fjp, fjq, fjr)) + ExactBand + 1, 0, NJ - 1); int k0 = FMath::Clamp(((int)FMath::Min3(fkp, fkq, fkr)) - ExactBand, 0, NK - 1); int k1 = FMath::Clamp(((int)FMath::Max3(fkp, fkq, fkr)) + ExactBand + 1, 0, NK - 1); // compute distance for each tri inside this bounding box // note: this can be very conservative if the triangle is large and on diagonal to Grid axes for (int K = k0; K <= k1; ++K) { for (int J = j0; J <= j1; ++J) { for (int I = i0; I <= i1; ++I) { Distances.At(I, J, K) = 1; } } } })
692 Объявляет — double max_dist = ExactBand * (double)GetDiagLength(DX);
693 Вызывает check(Grid.Num() <= MAX_int32)
694 Вызывает ParallelFor(static_cast<int32>(Grid.Num()), [this, &Origin, DX, NI, NJ, NK, &Distances, max_dist, upper_bound, &closest_tri](int LinearIdx) { FVector3i Idx = Grid.GetCoords(LinearIdx); if (Distances[Idx] == 1) { int I = Idx.X, J = Idx.Y, K = Idx.Z; FVector3d p((float)I * GetDim(DX, 0) + Origin[0], (float)J * GetDim(DX, 1) + Origin[1], (float)K * GetDim(DX, 2) + Origin[2]); double dsqr; int near_tid = Spatial->FindNearestTriangle(p, dsqr, max_dist); if (near_tid == IndexConstants::InvalidID) { Distances[Idx] = upper_bound; return; } Distances[Idx] = (float)FMath::Sqrt(dsqr); closest_tri[Idx] = near_tid; } })
713 Если (CancelF())
715   Завершает вызов без значения
718 Если (bComputeSigns == true)
720   Вызывает compute_intersections(Origin, DX, NI, NJ, NK, intersection_count)
721   Если (CancelF())
723     Завершает вызов без значения
726   Если (ComputeMode == EComputeModes::FullGrid)
728     Цикл — for (int pass = 0; pass < 2; ++pass)
729       Вызывает sweep_pass(Origin, DX, Distances, closest_tri)
730       Если (CancelF())
731         Завершает вызов без значения
734   Иначе
739   Вызывает compute_signs(NI, NJ, NK, Distances, intersection_count)
740   Если (CancelF())
742     Завершает вызов без значения
745   Если (!bWantIntersectionsGrid)
748     Вызывает intersection_count.Resize(0, 0, 0, EAllowShrinking::Yes)
752 Если (!bWantClosestTriGrid)
755   Вызывает closest_tri.Resize(0, 0, 0, EAllowShrinking::Yes)
```

<a id="sym-1436478"></a>

## UE::Geometry::TSweepingMeshSDF::make_level_set3_parallel_spatial::__anonbad127160302

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 651 · function

```
UE::Geometry::TSweepingMeshSDF::make_level_set3_parallel_spatial::__anonbad127160302(int TID)
```

Лямбда AST · строки 651–690

```
650 Захват лямбды — [this, &Origin, DX, NI, NJ, NK, &Distances, ExactBand, upper_bound, &closest_tri, &intersection_count, ox, oy, oz, invdx, &bAbort]
652 Если (!Mesh->IsTriangle(TID))
654   Завершает вызов без значения
656 Если (TID % 100 == 0)
658   Записывает в bAbort значение CancelF()
660 Если (bAbort)
662   Завершает вызов без значения
665 Объявляет — FVector3d xp = FVector3d::Zero(), xq = FVector3d::Zero(), xr = FVector3d::Zero();
666 Вызывает Mesh->GetTriVertices(TID, xp, xq, xr)
669 Объявляет — double fip = (xp[0] - ox) * GetDim(invdx, 0), fjp = (xp[1] - oy) * GetDim(invdx, 1), fkp = (xp[2] - oz) * GetDim(invdx, 2);
670 Объявляет — double fiq = (xq[0] - ox) * GetDim(invdx, 0), fjq = (xq[1] - oy) * GetDim(invdx, 1), fkq = (xq[2] - oz) * GetDim(invdx, 2);
671 Объявляет — double fir = (xr[0] - ox) * GetDim(invdx, 0), fjr = (xr[1] - oy) * GetDim(invdx, 1), fkr = (xr[2] - oz) * GetDim(invdx, 2);
674 Объявляет — int i0 = FMath::Clamp(((int)FMath::Min3(fip, fiq, fir)) - ExactBand, 0, NI - 1);
675 Объявляет — int i1 = FMath::Clamp(((int)FMath::Max3(fip, fiq, fir)) + ExactBand + 1, 0, NI - 1);
676 Объявляет — int j0 = FMath::Clamp(((int)FMath::Min3(fjp, fjq, fjr)) - ExactBand, 0, NJ - 1);
677 Объявляет — int j1 = FMath::Clamp(((int)FMath::Max3(fjp, fjq, fjr)) + ExactBand + 1, 0, NJ - 1);
678 Объявляет — int k0 = FMath::Clamp(((int)FMath::Min3(fkp, fkq, fkr)) - ExactBand, 0, NK - 1);
679 Объявляет — int k1 = FMath::Clamp(((int)FMath::Max3(fkp, fkq, fkr)) + ExactBand + 1, 0, NK - 1);
683 Цикл — for (int K = k0; K <= k1; ++K)
684   Цикл — for (int J = j0; J <= j1; ++J)
685     Цикл — for (int I = i0; I <= i1; ++I)
686       Записывает в Distances.At(I, J, K) значение 1
```

<a id="sym-1436479"></a>

## UE::Geometry::TSweepingMeshSDF::make_level_set3_parallel_spatial::__anonbad127160402

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 695 · function

```
UE::Geometry::TSweepingMeshSDF::make_level_set3_parallel_spatial::__anonbad127160402(int LinearIdx)
```

Лямбда AST · строки 695–709

```
694 Захват лямбды — [this, &Origin, DX, NI, NJ, NK, &Distances, max_dist, upper_bound, &closest_tri]
696 Объявляет — FVector3i Idx = Grid.GetCoords(LinearIdx);
697 Если (Distances[Idx] == 1)
698   Объявляет — int I = Idx.X, J = Idx.Y, K = Idx.Z;
699   Объявляет — FVector3d p((float)I * GetDim(DX, 0) + Origin[0], (float)J * GetDim(DX, 1) + Origin[1], (float)K * GetDim(DX, 2) + Origin[2]);
700   Объявляет — double dsqr;
701   Объявляет — int near_tid = Spatial->FindNearestTriangle(p, dsqr, max_dist);
702   Если (near_tid == IndexConstants::InvalidID)
703     Записывает в Distances[Idx] значение upper_bound
704     Завершает вызов без значения
706   Записывает в Distances[Idx] значение (float)FMath::Sqrt(dsqr)
707   Записывает в closest_tri[Idx] значение near_tid
```

<a id="sym-1436480"></a>

## UE::Geometry::TSweepingMeshSDF::make_level_set3_parallel_floodfill

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 773 · function

```
void UE::Geometry::TSweepingMeshSDF::make_level_set3_parallel_floodfill(FVector3f Origin,CellSizeType DX,int NI,int NJ,int NK,FDenseGrid3f & Distances)
```

AST · строки 773–1001

```
775 Вызывает Distances.Resize(NI, NJ, NK)
776 Объявляет — float upper_bound = this->upper_bound(Distances);
777 Вызывает Distances.Assign(upper_bound)
780 Объявляет — FDenseGrid3i& closest_tri = ClosestTriGrid;
781 Вызывает ClosestTriGrid.Resize(NI, NJ, NK)
782 Вызывает ClosestTriGrid.Assign(-1)
785 Объявляет — FDenseGrid3i& intersection_count = IntersectionsGrid;
786 Вызывает IntersectionsGrid.Resize(NI, NJ, NK)
787 Вызывает IntersectionsGrid.Assign(0)
789 Объявляет — double ox = (double)Origin[0], oy = (double)Origin[1], oz = (double)Origin[2];
790 Объявляет — CellSizeTyped invdx = CellSizeTyped(UnitCellSize()) / (CellSizeTyped)DX;
796 Объявляет — int32 NumSections = 256;
797 Объявляет — TArray<FCriticalSection> GridSections;
798 Вызывает GridSections.SetNum(NumSections)
799 Объявляет — int64 TotalGridCellCount = NI * NJ * NK;
800 Объявляет — int64 SectionSize = FMath::CeilToInt(float(TotalGridCellCount) / (float)NumSections);
803 Объявляет — auto GetGridSectionLock = [this, SectionSize, &Distances, &GridSections](FVector3i CellGridIndex) -> FCriticalSection* { int64 CellLinearIndex = Distances.GetIndex(CellGridIndex); int64 SectionIndex = CellLinearIndex / SectionSize; checkSlow(SectionIndex <= MAX_int32); return &GridSections[(int32)SectionIndex]; };
812 Объявляет — TArray<TArray<int>> SectionQueues;
813 Вызывает SectionQueues.SetNum(NumSections)
814 Объявляет — auto AddToSectionQueue = [SectionSize, &SectionQueues](int64 CellLinearIndex) { int64 SectionIndex = CellLinearIndex / SectionSize; checkSlow(SectionIndex <= MAX_int32); checkSlow(CellLinearIndex <= MAX_int32); SectionQueues[(int32)SectionIndex].Add((int32)CellLinearIndex); };
823 Объявляет — TArray<int> PendingCellQueue;
824 Объявляет — TArray<bool> done;
825 Вызывает check(Distances.Num() <= MAX_int32)
826 Вызывает done.SetNumZeroed(static_cast<int32>(Distances.Num()))
829 Объявляет — auto FlattenSectionQueues = [&PendingCellQueue, &SectionQueues]() { PendingCellQueue.Reset(); for (TArray<int>& SectionQueue : SectionQueues) { for (int Value : SectionQueue) { PendingCellQueue.Add(Value); } SectionQueue.Reset(); } };
843 Объявляет — bool bAbort = false;
845 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Geometry_SweepingMeshSDF_Distances)
846 Вызывает ParallelFor(Mesh->MaxVertexID(), [&](int vid) { if (!Mesh->IsVertex(vid)) { return; } if (vid % 100 == 0) { bAbort = CancelF(); } if (bAbort) { return; } FVector3d v = Mesh->GetVertex(vid); // real IJK coordinates of v double fi = (v.X - ox) * GetDim(invdx, 0), fj = (v.Y - oy) * GetDim(invdx, 1), fk = (v.Z - oz) * GetDim(invdx, 2); FVector3i Idx( FMath::Clamp((int)fi, 0, NI - 1), FMath::Clamp((int)fj, 0, NJ - 1), FMath::Clamp((int)fk, 0, NK - 1)); { FScopeLock GridLock(GetGridSectionLock(Idx)); if (Distances[Idx] < upper_bound) { return; } FVector3d p = (FVector3d)cell_center(Idx); double dsqr; int near_tid = Spatial->FindNearestTriangle(p, dsqr); Distances[Idx] = (float)FMathd::Sqrt(dsqr); closest_tri[Idx] = near_tid; int idx_linear = static_cast<int32>(Distances.GetIndex(Idx)); if (done[idx_linear] == false) { done[idx_linear] = true; AddToSectionQueue(idx_linear); } } }, !bUseParallel)
889 Если (CancelF())
891   Завершает вызов без значения
894 Вызывает FlattenSectionQueues()
897 Объявляет — FAxisAlignedBox3i Bounds = Distances.BoundsInclusive();
898 Объявляет — double max_dist = NarrowBandMaxDistance;
899 Объявляет — double max_query_dist = max_dist + GetDiagLength(DX);
901 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Geometry_SweepingMeshSDF_FloodFill)
902 Цикл с условием — while (PendingCellQueue.Num() > 0)
904   Вызывает ParallelFor(PendingCellQueue.Num(), [&](int QIdx) { int cur_linear_index = PendingCellQueue[QIdx]; FVector3i cur_idx = Distances.GetCoords(cur_linear_index); for (FVector3i idx_offset : IndexUtil::GridOffsets26) { FVector3i nbr_idx = cur_idx + idx_offset; if (Bounds.Contains(nbr_idx) == false) { continue; } int nbr_linear_idx = static_cast<int32>(Distances.GetIndex(nbr_idx)); // Note: this is technically unsafe to do because other threads might be writing to this memory location // which could in theory mean that the value being read is garbage or stale. However the only possible values are true and false. // If we get an incorrect false, we will just do an extra unnecessary spatial query, but because we lock before // any writes, that value will just be discarded. If we get an incorrect true, we potentially skip a grid cell // we need. However in this context we are doing a flood-fill and so except at the very edges of the populated cells, // each cell will be considered multiple times as we touch it's neighbours. In practice we have not observed // this to be a problem, however locking here dramatically slows the algorithm down (eg by 3-5x on a 64-core machine) if (done[nbr_linear_idx]) { continue; } FVector3d p = (FVector3d)cell_center(nbr_idx); double dsqr; int near_tid = Spatial->FindNearestTriangle(p, dsqr, max_query_dist); if (near_tid == -1) { FScopeLock GridLock(GetGridSectionLock(nbr_idx)); done[nbr_linear_idx] = true; continue; } double dist = FMathd::Sqrt(dsqr); { // locked section -- if index not already done, update the grid FScopeLock GridLock(GetGridSectionLock(nbr_idx)); if (done[nbr_linear_idx] == false) { Distances[nbr_linear_idx] = (float)dist; closest_tri[nbr_linear_idx] = near_tid; done[nbr_linear_idx] = true; if (dist < max_dist) { AddToSectionQueue(nbr_linear_idx); } } } } }, !bUseParallel)
957   Вызывает FlattenSectionQueues()
960 Если (CancelF())
962   Завершает вызов без значения
966 Если (bComputeSigns == true)
968   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Geometry_SweepingMeshSDF_Signs)
969   Вызывает compute_intersections(Origin, DX, NI, NJ, NK, intersection_count)
970   Если (CancelF())
972     Завершает вызов без значения
975   Если (ComputeMode == EComputeModes::FullGrid)
978     Цикл — for (int pass = 0; pass < 2; ++pass)
980       Вызывает sweep_pass(Origin, DX, Distances, closest_tri)
981       Если (CancelF())
983         Завершает вызов без значения
987   Иначе
993   Вызывает compute_signs(NI, NJ, NK, Distances, intersection_count)
994   Если (CancelF())
996     Завершает вызов без значения
```

<a id="sym-1436481"></a>

## UE::Geometry::TSweepingMeshSDF::make_level_set3_parallel_floodfill::__anonbad127160502

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 804 · function

```
FCriticalSection * UE::Geometry::TSweepingMeshSDF::make_level_set3_parallel_floodfill::__anonbad127160502(FVector3i CellGridIndex)
```

Лямбда AST · строки 804–809

```
803 Захват лямбды — [this, SectionSize, &Distances, &GridSections]
805 Объявляет — int64 CellLinearIndex = Distances.GetIndex(CellGridIndex);
806 Объявляет — int64 SectionIndex = CellLinearIndex / SectionSize;
807 Вызывает checkSlow(SectionIndex <= MAX_int32)
808 Возвращает &GridSections[(int32)SectionIndex]
```

<a id="sym-1436482"></a>

## UE::Geometry::TSweepingMeshSDF::make_level_set3_parallel_floodfill::__anonbad127160602

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 815 · function

```
UE::Geometry::TSweepingMeshSDF::make_level_set3_parallel_floodfill::__anonbad127160602(int64 CellLinearIndex)
```

Лямбда AST · строки 815–820

```
814 Захват лямбды — [SectionSize, &SectionQueues]
816 Объявляет — int64 SectionIndex = CellLinearIndex / SectionSize;
817 Вызывает checkSlow(SectionIndex <= MAX_int32)
818 Вызывает checkSlow(CellLinearIndex <= MAX_int32)
819 Вызывает SectionQueues[(int32)SectionIndex].Add((int32)CellLinearIndex)
```

<a id="sym-1436483"></a>

## UE::Geometry::TSweepingMeshSDF::make_level_set3_parallel_floodfill::__anonbad127160702

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 830 · function

```
UE::Geometry::TSweepingMeshSDF::make_level_set3_parallel_floodfill::__anonbad127160702()
```

Лямбда AST · строки 830–840

```
829 Захват лямбды — [&PendingCellQueue, &SectionQueues]
831 Вызывает PendingCellQueue.Reset()
832 Перебор — for (TArray<int>& SectionQueue : SectionQueues)
834   Перебор — for (int Value : SectionQueue)
836     Вызывает PendingCellQueue.Add(Value)
838   Вызывает SectionQueue.Reset()
```

<a id="sym-1436484"></a>

## UE::Geometry::TSweepingMeshSDF::make_level_set3_parallel_floodfill::__anonbad127160802

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 847 · function

```
UE::Geometry::TSweepingMeshSDF::make_level_set3_parallel_floodfill::__anonbad127160802(int vid)
```

Лямбда AST · строки 847–887

```
846 Захват лямбды — [&]
848 Если (!Mesh->IsVertex(vid))
850   Завершает вызов без значения
852 Если (vid % 100 == 0)
854   Записывает в bAbort значение CancelF()
856 Если (bAbort)
858   Завершает вызов без значения
861 Объявляет — FVector3d v = Mesh->GetVertex(vid);
863 Объявляет — double fi = (v.X - ox) * GetDim(invdx, 0), fj = (v.Y - oy) * GetDim(invdx, 1), fk = (v.Z - oz) * GetDim(invdx, 2);
864 Объявляет — FVector3i Idx( FMath::Clamp((int)fi, 0, NI - 1), FMath::Clamp((int)fj, 0, NJ - 1), FMath::Clamp((int)fk, 0, NK - 1));
870 Объявляет — FScopeLock GridLock(GetGridSectionLock(Idx));
871 Если (Distances[Idx] < upper_bound)
873   Завершает вызов без значения
875 Объявляет — FVector3d p = (FVector3d)cell_center(Idx);
876 Объявляет — double dsqr;
877 Объявляет — int near_tid = Spatial->FindNearestTriangle(p, dsqr);
878 Записывает в Distances[Idx] значение (float)FMathd::Sqrt(dsqr)
879 Записывает в closest_tri[Idx] значение near_tid
880 Объявляет — int idx_linear = static_cast<int32>(Distances.GetIndex(Idx));
881 Если (done[idx_linear] == false)
883   Записывает в done[idx_linear] значение true
884   Вызывает AddToSectionQueue(idx_linear)
```

<a id="sym-1436485"></a>

## UE::Geometry::TSweepingMeshSDF::make_level_set3_parallel_floodfill::__anonbad127160902

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 905 · function

```
UE::Geometry::TSweepingMeshSDF::make_level_set3_parallel_floodfill::__anonbad127160902(int QIdx)
```

Лямбда AST · строки 905–955

```
904 Захват лямбды — [&]
906 Объявляет — int cur_linear_index = PendingCellQueue[QIdx];
907 Объявляет — FVector3i cur_idx = Distances.GetCoords(cur_linear_index);
908 Перебор — for (FVector3i idx_offset : IndexUtil::GridOffsets26)
910   Объявляет — FVector3i nbr_idx = cur_idx + idx_offset;
911   Если (Bounds.Contains(nbr_idx) == false)
913     Переходит к следующей итерации — continue;
915   Объявляет — int nbr_linear_idx = static_cast<int32>(Distances.GetIndex(nbr_idx));
924   Если (done[nbr_linear_idx])
926     Переходит к следующей итерации — continue;
929   Объявляет — FVector3d p = (FVector3d)cell_center(nbr_idx);
930   Объявляет — double dsqr;
931   Объявляет — int near_tid = Spatial->FindNearestTriangle(p, dsqr, max_query_dist);
932   Если (near_tid == -1)
934     Объявляет — FScopeLock GridLock(GetGridSectionLock(nbr_idx));
935     Записывает в done[nbr_linear_idx] значение true
936     Переходит к следующей итерации — continue;
938   Объявляет — double dist = FMathd::Sqrt(dsqr);
942   Объявляет — FScopeLock GridLock(GetGridSectionLock(nbr_idx));
943   Если (done[nbr_linear_idx] == false)
945     Записывает в Distances[nbr_linear_idx] значение (float)dist
946     Записывает в closest_tri[nbr_linear_idx] значение near_tid
947     Записывает в done[nbr_linear_idx] значение true
948     Если (dist < max_dist)
950       Вызывает AddToSectionQueue(nbr_linear_idx)
```

<a id="sym-1436486"></a>

## UE::Geometry::TSweepingMeshSDF::CleanupUnwanted

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 1004 · function

```
void UE::Geometry::TSweepingMeshSDF::CleanupUnwanted()
```

AST · строки 1004–1014

```
1006 Если (!bWantIntersectionsGrid)
1008   Вызывает IntersectionsGrid.Resize(0, 0, 0, EAllowShrinking::Yes)
1010 Если (!bWantClosestTriGrid)
1012   Вызывает ClosestTriGrid.Resize(0, 0, 0, EAllowShrinking::Yes)
```

<a id="sym-1436487"></a>

## UE::Geometry::TSweepingMeshSDF::sweep_pass

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 1020 · function

```
void UE::Geometry::TSweepingMeshSDF::sweep_pass(FVector3f Origin,CellSizeType DX,FDenseGrid3f & Distances,FDenseGrid3i & closest_tri)
```

AST · строки 1020–1037

```
1022 Вызывает sweep(Distances, closest_tri, Origin, DX, +1, +1, +1)
1023 Если (CancelF())
1023   Завершает вызов без значения
1024 Вызывает sweep(Distances, closest_tri, Origin, DX, -1, -1, -1)
1025 Если (CancelF())
1025   Завершает вызов без значения
1026 Вызывает sweep(Distances, closest_tri, Origin, DX, +1, +1, -1)
1027 Если (CancelF())
1027   Завершает вызов без значения
1028 Вызывает sweep(Distances, closest_tri, Origin, DX, -1, -1, +1)
1029 Если (CancelF())
1029   Завершает вызов без значения
1030 Вызывает sweep(Distances, closest_tri, Origin, DX, +1, -1, +1)
1031 Если (CancelF())
1031   Завершает вызов без значения
1032 Вызывает sweep(Distances, closest_tri, Origin, DX, -1, +1, -1)
1033 Если (CancelF())
1033   Завершает вызов без значения
1034 Вызывает sweep(Distances, closest_tri, Origin, DX, +1, -1, -1)
1035 Если (CancelF())
1035   Завершает вызов без значения
1036 Вызывает sweep(Distances, closest_tri, Origin, DX, -1, +1, +1)
```

<a id="sym-1436488"></a>

## UE::Geometry::TSweepingMeshSDF::sweep

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 1041 · function

```
void UE::Geometry::TSweepingMeshSDF::sweep(FDenseGrid3f & phi,FDenseGrid3i & closest_tri,FVector3f Origin,CellSizeType DX,int di,int dj,int dk)
```

AST · строки 1041–1073

```
1043 Объявляет — int i0, i1;
1044 Если (di > 0)
1044   Записывает в i0 значение 1
1044   Записывает в i1 значение phi.GetDimensions().X
1045 Иначе
1045   Записывает в i0 значение phi.GetDimensions().X - 2
1045   Записывает в i1 значение -1
1046 Объявляет — int j0, j1;
1047 Если (dj > 0)
1047   Записывает в j0 значение 1
1047   Записывает в j1 значение phi.GetDimensions().Y
1048 Иначе
1048   Записывает в j0 значение phi.GetDimensions().Y - 2
1048   Записывает в j1 значение -1
1049 Объявляет — int k0, k1;
1050 Если (dk > 0)
1050   Записывает в k0 значение 1
1050   Записывает в k1 значение phi.GetDimensions().Z
1051 Иначе
1051   Записывает в k0 значение phi.GetDimensions().Z - 2
1051   Записывает в k1 значение -1
1052 Цикл — for (int K = k0; K != k1; K += dk)
1054   Если (CancelF())
1056     Завершает вызов без значения
1058   Цикл — for (int J = j0; J != j1; J += dj)
1060     Цикл — for (int I = i0; I != i1; I += di)
1062       Объявляет — FVector3d gx(float(I) * GetDim(DX, 0) + Origin[0], float(J) * GetDim(DX, 1) + Origin[1], float(K) * GetDim(DX, 2) + Origin[2]);
1063       Вызывает check_neighbour(phi, closest_tri, gx, I, J, K, I - di, J, K)
1064       Вызывает check_neighbour(phi, closest_tri, gx, I, J, K, I, J - dj, K)
1065       Вызывает check_neighbour(phi, closest_tri, gx, I, J, K, I - di, J - dj, K)
1066       Вызывает check_neighbour(phi, closest_tri, gx, I, J, K, I, J, K - dk)
1067       Вызывает check_neighbour(phi, closest_tri, gx, I, J, K, I - di, J, K - dk)
1068       Вызывает check_neighbour(phi, closest_tri, gx, I, J, K, I, J - dj, K - dk)
1069       Вызывает check_neighbour(phi, closest_tri, gx, I, J, K, I - di, J - dj, K - dk)
```

<a id="sym-1436489"></a>

## UE::Geometry::TSweepingMeshSDF::check_neighbour

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 1077 · function

```
void UE::Geometry::TSweepingMeshSDF::check_neighbour(FDenseGrid3f & phi,FDenseGrid3i & closest_tri,const FVector3d & gx,int i0,int j0,int k0,int i1,int j1,int k1)
```

AST · строки 1077–1089

```
1079 Если (closest_tri.At(i1, j1, k1) >= 0)
1081   Объявляет — FVector3d xp, xq, xr;
1082   Вызывает Mesh->GetTriVertices(closest_tri.At(i1, j1, k1), xp, xq, xr)
1083   Объявляет — float d = (float)PointTriangleDistance(gx, xp, xq, xr);
1084   Если (d < phi.At(i0, j0, k0))
1085     Записывает в phi.At(i0, j0, k0) значение d
1086     Записывает в closest_tri.At(i0, j0, k0) значение closest_tri.At(i1, j1, k1)
```

<a id="sym-1436490"></a>

## UE::Geometry::TSweepingMeshSDF::compute_intersections

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 1095 · function

```
void UE::Geometry::TSweepingMeshSDF::compute_intersections(FVector3f Origin,CellSizeType DX,int32 NI,int32 NJ,int32 NK,FDenseGrid3i & IntersectionCount)
```

AST · строки 1095–1169

```
1097 Объявляет — double ox = (double)Origin[0], oy = (double)Origin[1], oz = (double)Origin[2];
1098 Объявляет — CellSizeTyped invdx = CellSizeTyped(UnitCellSize()) / (CellSizeTyped)DX;
1100 Объявляет — bool cancelled = false;
1104 Вызывает ParallelFor(Mesh->MaxTriangleID(), [this, &Origin, &NI, &NJ, &NK, &IntersectionCount, &ox, &oy, &oz, &invdx, &cancelled](int32 TID) { if (!Mesh->IsTriangle(TID)) { return; } if (TID % 100 == 0 && CancelF() == true) { cancelled = true; } if (cancelled) { return; } FVector3d xp = FVector3d::Zero(), xq = FVector3d::Zero(), xr = FVector3d::Zero(); Mesh->GetTriVertices(TID, xp, xq, xr); bool neg_x = false; if (InsideMode == EInsideModes::WindingCount) { FVector3d n = VectorUtil::NormalDirection(xp, xq, xr); neg_x = n.X > 0; } // real IJK coordinates of xp/xq/xr double fip = (xp[0] - ox) * GetDim(invdx, 0), fjp = (xp[1] - oy) * GetDim(invdx, 1), fkp = (xp[2] - oz) * GetDim(invdx, 2); double fiq = (xq[0] - ox) * GetDim(invdx, 0), fjq = (xq[1] - oy) * GetDim(invdx, 1), fkq = (xq[2] - oz) * GetDim(invdx, 2); double fir = (xr[0] - ox) * GetDim(invdx, 0), fjr = (xr[1] - oy) * GetDim(invdx, 1), fkr = (xr[2] - oz) * GetDim(invdx, 2); // recompute J/K integer bounds of triangle w/o exact band int32 j0 = FMath::Clamp(FMath::CeilToInt32(FMath::Min3(fjp, fjq, fjr)), 0, NJ - 1); int32 j1 = FMath::Clamp(FMath::FloorToInt32(FMath::Max3(fjp, fjq, fjr)), 0, NJ - 1); int32 k0 = FMath::Clamp(FMath::CeilToInt32(FMath::Min3(fkp, fkq, fkr)), 0, NK - 1); int32 k1 = FMath::Clamp(FMath::FloorToInt32(FMath::Max3(fkp, fkq, fkr)), 0, NK - 1); // and do intersection counts for (int K = k0; K <= k1; ++K) { for (int J = j0; J <= j1; ++J) { double A, B, C; if (PointInTriangle2d(J, K, fjp, fkp, fjq, fkq, fjr, fkr, A, B, C)) { double fi = A * fip + B * fiq + C * fir; // intersection I coordinate int i_interval = FMath::CeilToInt32(fi); // intersection is in (i_interval-1,i_interval] if (i_interval < 0) { DenseGrid::AtomicIncDec(IntersectionCount, 0, J, K, neg_x); } else if (i_interval < NI) { DenseGrid::AtomicIncDec(IntersectionCount, i_interval, J, K, neg_x); } else { // we ignore intersections that are beyond the +x side of the Grid } } } } }, !bUseParallel)
```

<a id="sym-1436491"></a>

## UE::Geometry::TSweepingMeshSDF::compute_intersections::__anonbad127160a02

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 1107 · function

```
UE::Geometry::TSweepingMeshSDF::compute_intersections::__anonbad127160a02(int32 TID)
```

Лямбда AST · строки 1107–1168

```
1105 Захват лямбды — [this, &Origin, &NI, &NJ, &NK, &IntersectionCount, &ox, &oy, &oz, &invdx, &cancelled]
1108 Если (!Mesh->IsTriangle(TID))
1110   Завершает вызов без значения
1112 Если (TID % 100 == 0 && CancelF() == true)
1114   Записывает в cancelled значение true
1116 Если (cancelled)
1118   Завершает вызов без значения
1121 Объявляет — FVector3d xp = FVector3d::Zero(), xq = FVector3d::Zero(), xr = FVector3d::Zero();
1122 Вызывает Mesh->GetTriVertices(TID, xp, xq, xr)
1125 Объявляет — bool neg_x = false;
1126 Если (InsideMode == EInsideModes::WindingCount)
1128   Объявляет — FVector3d n = VectorUtil::NormalDirection(xp, xq, xr);
1129   Записывает в neg_x значение n.X > 0
1133 Объявляет — double fip = (xp[0] - ox) * GetDim(invdx, 0), fjp = (xp[1] - oy) * GetDim(invdx, 1), fkp = (xp[2] - oz) * GetDim(invdx, 2);
1134 Объявляет — double fiq = (xq[0] - ox) * GetDim(invdx, 0), fjq = (xq[1] - oy) * GetDim(invdx, 1), fkq = (xq[2] - oz) * GetDim(invdx, 2);
1135 Объявляет — double fir = (xr[0] - ox) * GetDim(invdx, 0), fjr = (xr[1] - oy) * GetDim(invdx, 1), fkr = (xr[2] - oz) * GetDim(invdx, 2);
1138 Объявляет — int32 j0 = FMath::Clamp(FMath::CeilToInt32(FMath::Min3(fjp, fjq, fjr)), 0, NJ - 1);
1139 Объявляет — int32 j1 = FMath::Clamp(FMath::FloorToInt32(FMath::Max3(fjp, fjq, fjr)), 0, NJ - 1);
1140 Объявляет — int32 k0 = FMath::Clamp(FMath::CeilToInt32(FMath::Min3(fkp, fkq, fkr)), 0, NK - 1);
1141 Объявляет — int32 k1 = FMath::Clamp(FMath::FloorToInt32(FMath::Max3(fkp, fkq, fkr)), 0, NK - 1);
1144 Цикл — for (int K = k0; K <= k1; ++K)
1146   Цикл — for (int J = j0; J <= j1; ++J)
1148     Объявляет — double A, B, C;
1149     Если (PointInTriangle2d(J, K, fjp, fkp, fjq, fkq, fjr, fkr, A, B, C))
1151       Объявляет — double fi = A * fip + B * fiq + C * fir;
1152       Объявляет — int i_interval = FMath::CeilToInt32(fi);
1153       Если (i_interval < 0)
1155         Вызывает DenseGrid::AtomicIncDec(IntersectionCount, 0, J, K, neg_x)
1157       Иначе
1157         Если (i_interval < NI)
1159           Вызывает DenseGrid::AtomicIncDec(IntersectionCount, i_interval, J, K, neg_x)
1161         Иначе
```

<a id="sym-1436492"></a>

## UE::Geometry::TSweepingMeshSDF::compute_signs

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 1177 · function

```
void UE::Geometry::TSweepingMeshSDF::compute_signs(int NI,int NJ,int NK,FDenseGrid3f & Distances,FDenseGrid3i & IntersectionCount)
```

AST · строки 1177–1230

```
1179 Если (bUseParallel)
1182   Вызывает ParallelFor(NJ * NK, [this, &NI, &NJ, &NK, &Distances, &IntersectionCount](int32 vi) { if (CancelF()) { return; } int32 J = vi % NJ, K = vi / NJ; int32 total_count = 0; for (int I = 0; I < NI; ++I) { total_count += IntersectionCount.At(I, J, K); if ( (InsideMode == EInsideModes::WindingCount && total_count > 0) || (InsideMode == EInsideModes::CrossingCount && total_count % 2 == 1) ) { Distances.At(I, J, K) = -Distances.At(I, J, K); // we are inside the mesh } } }, !bUseParallel)
1204 Иначе
1206   Цикл — for (int K = 0; K < NK; ++K)
1208     Если (CancelF())
1210       Завершает вызов без значения
1213     Цикл — for (int J = 0; J < NJ; ++J)
1215       Объявляет — int total_count = 0;
1216       Цикл — for (int I = 0; I < NI; ++I)
1218         Обновляет total_count операцией += с IntersectionCount.At(I, J, K)
1219         Если ( (InsideMode == EInsideModes::WindingCount && total_count > 0) || (InsideMode == EInsideModes::CrossingCount && total_count % 2 == 1) )
1224           Записывает в Distances.At(I, J, K) значение -Distances.At(I, J, K)
```

<a id="sym-1436493"></a>

## UE::Geometry::TSweepingMeshSDF::compute_signs::__anonbad127160b02

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 1183 · function

```
UE::Geometry::TSweepingMeshSDF::compute_signs::__anonbad127160b02(int32 vi)
```

Лямбда AST · строки 1183–1201

```
1182 Захват лямбды — [this, &NI, &NJ, &NK, &Distances, &IntersectionCount]
1184 Если (CancelF())
1186   Завершает вызов без значения
1189 Объявляет — int32 J = vi % NJ, K = vi / NJ;
1190 Объявляет — int32 total_count = 0;
1191 Цикл — for (int I = 0; I < NI; ++I)
1192   Обновляет total_count операцией += с IntersectionCount.At(I, J, K)
1193   Если ( (InsideMode == EInsideModes::WindingCount && total_count > 0) || (InsideMode == EInsideModes::CrossingCount && total_count % 2 == 1) )
1198     Записывает в Distances.At(I, J, K) значение -Distances.At(I, J, K)
```

<a id="sym-1436494"></a>

## UE::Geometry::TSweepingMeshSDF::Orientation

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 1247 · function

```
int UE::Geometry::TSweepingMeshSDF::Orientation(double X1,double Y1,double X2,double Y2,double & TwiceSignedArea)
```

AST · строки 1247–1257

```
1249 Записывает в TwiceSignedArea значение Y1 * X2 - X1 * Y2
1250 Если (TwiceSignedArea > 0)
1250   Возвращает 1
1251 Иначе
1251   Если (TwiceSignedArea < 0)
1251     Возвращает -1
1252   Иначе
1252     Если (Y2 > Y1)
1252       Возвращает 1
1253     Иначе
1253       Если (Y2 < Y1)
1253         Возвращает -1
1254       Иначе
1254         Если (X1 > X2)
1254           Возвращает 1
1255         Иначе
1255           Если (X1 < X2)
1255             Возвращает -1
1256           Иначе
1256             Возвращает 0
```

<a id="sym-1436495"></a>

## UE::Geometry::TSweepingMeshSDF::PointInTriangle2d

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 1262 · function

```
bool UE::Geometry::TSweepingMeshSDF::PointInTriangle2d(double X0,double Y0,double X1,double Y1,double X2,double Y2,double X3,double Y3,double & A,double & B,double & C)
```

AST · строки 1262–1282

```
1264 Записывает в A значение B = C = 0
1265 Обновляет X1 операцией -= с X0
1265 Обновляет X2 операцией -= с X0
1265 Обновляет X3 операцией -= с X0
1266 Обновляет Y1 операцией -= с Y0
1266 Обновляет Y2 операцией -= с Y0
1266 Обновляет Y3 операцией -= с Y0
1267 Объявляет — int signa = Orientation(X2, Y2, X3, Y3, A);
1268 Если (signa == 0)
1268   Возвращает false
1269 Объявляет — int signb = Orientation(X3, Y3, X1, Y1, B);
1270 Если (signb != signa)
1270   Возвращает false
1271 Объявляет — int signc = Orientation(X1, Y1, X2, Y2, C);
1272 Если (signc != signa)
1272   Возвращает false
1273 Объявляет — double sum = A + B + C;
1276 Вызывает checkf(sum != 0, TEXT("TCachingMeshSDF::PointInTriangle2d: impossible config?"))
1277 Обновляет A операцией /= с sum
1278 Обновляет B операцией /= с sum
1280 Обновляет C операцией /= с sum
1281 Возвращает true
```

<a id="sym-1436496"></a>

## UE::Geometry::TSweepingMeshSDF::PointSegmentDistance

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 1285 · function

```
float UE::Geometry::TSweepingMeshSDF::PointSegmentDistance(const FVector3f & x0,const FVector3f & x1,const FVector3f & x2)
```

AST · строки 1285–1301

```
1287 Объявляет — FVector3f DX = x2 - x1;
1288 Объявляет — float m2 = DX.SquaredLength();
1290 Объявляет — float s12 = (DX.Dot(x2 - x0) / m2);
1291 Если (s12 < 0)
1293   Записывает в s12 значение 0
1295 Иначе
1295   Если (s12 > 1)
1297     Записывает в s12 значение 1
1300 Возвращает Distance(x0, s12*x1 + (1.0 - s12)*x2)
```

<a id="sym-1436497"></a>

## UE::Geometry::TSweepingMeshSDF::PointSegmentDistance

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 1305 · function

```
double UE::Geometry::TSweepingMeshSDF::PointSegmentDistance(const FVector3d & x0,const FVector3d & x1,const FVector3d & x2)
```

AST · строки 1305–1321

```
1307 Объявляет — FVector3d DX = x2 - x1;
1308 Объявляет — double m2 = DX.SquaredLength();
1310 Объявляет — double s12 = (DX.Dot(x2 - x0) / m2);
1311 Если (s12 < 0)
1313   Записывает в s12 значение 0
1315 Иначе
1315   Если (s12 > 1)
1317     Записывает в s12 значение 1
1320 Возвращает Distance(x0, s12*x1 + (1.0 - s12)*x2)
```

<a id="sym-1436498"></a>

## UE::Geometry::TSweepingMeshSDF::PointTriangleDistance

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 1326 · function

```
float UE::Geometry::TSweepingMeshSDF::PointTriangleDistance(const FVector3f & x0,const FVector3f & x1,const FVector3f & x2,const FVector3f & x3)
```

AST · строки 1326–1358

```
1329 Объявляет — FVector3f x13 = (x1 - x3);
1330 Объявляет — FVector3f x23 = (x2 - x3);
1331 Объявляет — FVector3f x03 = (x0 - x3);
1332 Объявляет — float m13 = x13.SquaredLength(), m23 = x23.SquaredLength(), d = x13.Dot(x23);
1333 Объявляет — float invdet = 1.0f / FMath::Max(m13 * m23 - d * d, 1e-30f);
1334 Объявляет — float a = x13.Dot(x03), b = x23.Dot(x03);
1336 Объявляет — float w23 = invdet * (m23 * a - d * b);
1337 Объявляет — float w31 = invdet * (m13 * b - d * a);
1338 Объявляет — float w12 = 1 - w23 - w31;
1339 Если (w23 >= 0 && w31 >= 0 && w12 >= 0)
1341   Возвращает Distance(x0, w23*x1 + w31*x2 + w12*x3)
1343 Иначе
1345   Если (w23 > 0)
1347     Возвращает FMath::Min(PointSegmentDistance(x0, x1, x2), PointSegmentDistance(x0, x1, x3))
1349   Иначе
1349     Если (w31 > 0)
1351       Возвращает FMath::Min(PointSegmentDistance(x0, x1, x2), PointSegmentDistance(x0, x2, x3))
1353     Иначе
1355       Возвращает FMath::Min(PointSegmentDistance(x0, x1, x3), PointSegmentDistance(x0, x2, x3))
```

<a id="sym-1436499"></a>

## UE::Geometry::TSweepingMeshSDF::PointTriangleDistance

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 1362 · function

```
double UE::Geometry::TSweepingMeshSDF::PointTriangleDistance(const FVector3d & x0,const FVector3d & x1,const FVector3d & x2,const FVector3d & x3)
```

AST · строки 1362–1394

```
1365 Объявляет — FVector3d x13 = (x1 - x3);
1366 Объявляет — FVector3d x23 = (x2 - x3);
1367 Объявляет — FVector3d x03 = (x0 - x3);
1368 Объявляет — double m13 = x13.SquaredLength(), m23 = x23.SquaredLength(), d = x13.Dot(x23);
1369 Объявляет — double invdet = 1.0 / FMath::Max(m13 * m23 - d * d, 1e-30);
1370 Объявляет — double a = x13.Dot(x03), b = x23.Dot(x03);
1372 Объявляет — double w23 = invdet * (m23 * a - d * b);
1373 Объявляет — double w31 = invdet * (m13 * b - d * a);
1374 Объявляет — double w12 = 1 - w23 - w31;
1375 Если (w23 >= 0 && w31 >= 0 && w12 >= 0)
1377   Возвращает Distance(x0, w23*x1 + w31*x2 + w12*x3)
1379 Иначе
1381   Если (w23 > 0)
1383     Возвращает FMath::Min(PointSegmentDistance(x0, x1, x2), PointSegmentDistance(x0, x1, x3))
1385   Иначе
1385     Если (w31 > 0)
1387       Возвращает FMath::Min(PointSegmentDistance(x0, x1, x2), PointSegmentDistance(x0, x2, x3))
1389     Иначе
1391       Возвращает FMath::Min(PointSegmentDistance(x0, x1, x3), PointSegmentDistance(x0, x2, x3))
```

<a id="sym-1436500"></a>

## UE::Geometry::TSweepingMeshSDF::GetDim

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 1397 · function

```
double UE::Geometry::TSweepingMeshSDF::GetDim(CellSizeTyped CellSize,int32 Axis)
```

AST · строки 1397–1407

```
1399 Если (bScalarCellSize)
1401   Возвращает (double)CellSize
1403 Иначе
1405   Возвращает (double)CellSize[Axis]
```

<a id="sym-1436501"></a>

## UE::Geometry::TSweepingMeshSDF::GetDim

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 1408 · function

```
float UE::Geometry::TSweepingMeshSDF::GetDim(CellSizeType CellSize,int32 Axis)
```

AST · строки 1408–1418

```
1410 Если (bScalarCellSize)
1412   Возвращает (float)CellSize
1414 Иначе
1416   Возвращает (float)CellSize[Axis]
```

<a id="sym-1436502"></a>

## UE::Geometry::TSweepingMeshSDF::GetDiagLength

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 1419 · function

```
float UE::Geometry::TSweepingMeshSDF::GetDiagLength(CellSizeType CellSize)
```

AST · строки 1419–1429

```
1421 Если (bScalarCellSize)
1423   Возвращает CellSize * FMathf::Sqrt3
1425 Иначе
1427   Возвращает CellSize.Length()
```

<a id="sym-1436503"></a>

## UE::Geometry::TSweepingMeshSDF::IsValid

Source/Runtime/GeometryCore/Public/Implicit/SweepingMeshSDF.h, строка 1430 · function

```
bool UE::Geometry::TSweepingMeshSDF::IsValid(CellSizeType CellSize)
```

AST · строки 1430–1440

```
1432 Если (std::is_floating_point_v<CellSizeType>)
1434   Возвращает CellSize > 0 && FMath::IsFinite(CellSize)
1436 Иначе
1438   Возвращает CellMinDim(CellSize) > 0 && FMath::IsFinite(CellSize[0]) && FMath::IsFinite(CellSize[1]) && FMath::IsFinite(CellSize[2])
```

<a id="sym-1436504"></a>

## UE::Geometry::FIndex2i::FIndex2i

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 39 · prototype

```
UE::Geometry::FIndex2i::FIndex2i()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1436505"></a>

## UE::Geometry::FIndex2i::FIndex2i

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 40 · function

```
UE::Geometry::FIndex2i::FIndex2i(int ValA,int ValB)
```

AST · строки 40–42

```
41 Инициализирует — : A(ValA), B(ValB)
42 Пустое тело функции.
```

<a id="sym-1436506"></a>

## UE::Geometry::FIndex2i::Zero

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 44 · function

```
FIndex2i UE::Geometry::FIndex2i::Zero()
```

Возвращает результат FIndex2i с аргументами 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает FIndex2i(0, 0)
```

<a id="sym-1436507"></a>

## UE::Geometry::FIndex2i::Max

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 48 · function

```
FIndex2i UE::Geometry::FIndex2i::Max()
```

AST · строки 48–51

```
50 Возвращает FIndex2i(TNumericLimits<int>::Max(), TNumericLimits<int>::Max())
```

<a id="sym-1436508"></a>

## UE::Geometry::FIndex2i::Invalid

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 52 · function

```
FIndex2i UE::Geometry::FIndex2i::Invalid()
```

Возвращает результат FIndex2i с аргументами IndexConstants::InvalidID, IndexConstants::InvalidID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает FIndex2i(IndexConstants::InvalidID, IndexConstants::InvalidID)
```

<a id="sym-1436509"></a>

## UE::Geometry::FIndex2i::operator []

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 57 · function

```
int & UE::Geometry::FIndex2i::operator [](int Idx)
```

Границы Ctags с фрагментами · строки 57–62

```
59 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return AB[Idx];
61 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1436510"></a>

## UE::Geometry::FIndex2i::operator []

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 63 · function

```
const int & UE::Geometry::FIndex2i::operator [](int Idx) const
```

Границы Ctags с фрагментами · строки 63–68

```
65 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return AB[Idx];
67 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1436511"></a>

## UE::Geometry::FIndex2i::operator ==

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 70 · function

```
bool UE::Geometry::FIndex2i::operator ==(const FIndex2i & Other) const
```

AST · строки 70–73

```
72 Возвращает A == Other.A && B == Other.B
```

<a id="sym-1436512"></a>

## UE::Geometry::FIndex2i::operator !=

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 75 · function

```
bool UE::Geometry::FIndex2i::operator !=(const FIndex2i & Other) const
```

AST · строки 75–78

```
77 Возвращает A != Other.A || B != Other.B
```

<a id="sym-1436513"></a>

## UE::Geometry::FIndex2i::IndexOf

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 80 · function

```
int UE::Geometry::FIndex2i::IndexOf(int Value) const
```

AST · строки 80–83

```
82 Возвращает (A == Value) ? 0 : ((B == Value) ? 1 : -1)
```

<a id="sym-1436514"></a>

## UE::Geometry::FIndex2i::Contains

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 85 · function

```
bool UE::Geometry::FIndex2i::Contains(int Value) const
```

AST · строки 85–88

```
87 Возвращает (A == Value) || (B == Value)
```

<a id="sym-1436515"></a>

## UE::Geometry::FIndex2i::OtherElement

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 91 · function

```
int UE::Geometry::FIndex2i::OtherElement(int Value) const
```

AST · строки 91–105

```
93 Если (A == Value)
95   Возвращает B
97 Иначе
97   Если (B == Value)
99     Возвращает A
101   Иначе
103     Возвращает IndexConstants::InvalidID
```

<a id="sym-1436516"></a>

## UE::Geometry::FIndex2i::Swap

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 107 · function

```
void UE::Geometry::FIndex2i::Swap()
```

AST · строки 107–110

```
109 Вызывает ::Swap(A, B)
```

<a id="sym-1436517"></a>

## UE::Geometry::FIndex2i::Sort

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 112 · function

```
void UE::Geometry::FIndex2i::Sort()
```

AST · строки 112–118

```
114 Если (A > B)
116   Вызывает Swap()
```

<a id="sym-1436518"></a>

## UE::Geometry::operator <<

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 127 · function

```
FArchive & UE::Geometry::operator <<(FArchive & Ar,FIndex2i & I)
```

Границы Ctags · строки 127–131

```
129 Вызывает I.Serialize(Ar)
130 Возвращает Ar
```

<a id="sym-1436519"></a>

## UE::Geometry::FIndex2i::Serialize

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 134 · function

```
void UE::Geometry::FIndex2i::Serialize(FArchive & Ar)
```

AST · строки 134–138

```
136 Операция — Ar << A
137 Операция — Ar << B
```

<a id="sym-1436520"></a>

## UE::Geometry::GetTypeHash

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 141 · function

```
uint32 UE::Geometry::GetTypeHash(const FIndex2i & Index)
```

AST · строки 141–146

```
145 Возвращает FCrc::MemCrc_DEPRECATED(&Index, sizeof(FIndex2i))
```

<a id="sym-1436521"></a>

## UE::Geometry::FIndex3i::FIndex3i

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 172 · prototype

```
UE::Geometry::FIndex3i::FIndex3i()
```

Явное объявление · строки 172–172

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1436522"></a>

## UE::Geometry::FIndex3i::FIndex3i

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 173 · function

```
UE::Geometry::FIndex3i::FIndex3i(int ValA,int ValB,int ValC)
```

AST · строки 173–175

```
174 Инициализирует — : A(ValA), B(ValB), C(ValC)
175 Пустое тело функции.
```

<a id="sym-1436523"></a>

## UE::Geometry::FIndex3i::Zero

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 177 · function

```
FIndex3i UE::Geometry::FIndex3i::Zero()
```

Возвращает результат FIndex3i с аргументами 0, 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает FIndex3i(0, 0, 0)
```

<a id="sym-1436524"></a>

## UE::Geometry::FIndex3i::Max

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 181 · function

```
FIndex3i UE::Geometry::FIndex3i::Max()
```

AST · строки 181–184

```
183 Возвращает FIndex3i(TNumericLimits<int>::Max(), TNumericLimits<int>::Max(), TNumericLimits<int>::Max())
```

<a id="sym-1436525"></a>

## UE::Geometry::FIndex3i::Invalid

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 185 · function

```
FIndex3i UE::Geometry::FIndex3i::Invalid()
```

Возвращает результат FIndex3i с аргументами IndexConstants::InvalidID, IndexConstants::InvalidID, IndexConstants::InvalidID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает FIndex3i(IndexConstants::InvalidID, IndexConstants::InvalidID, IndexConstants::InvalidID)
```

<a id="sym-1436526"></a>

## UE::Geometry::FIndex3i::operator []

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 190 · function

```
int & UE::Geometry::FIndex3i::operator [](int Idx)
```

Границы Ctags с фрагментами · строки 190–195

```
192 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ABC[Idx];
194 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1436527"></a>

## UE::Geometry::FIndex3i::operator []

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 196 · function

```
const int & UE::Geometry::FIndex3i::operator [](int Idx) const
```

Границы Ctags с фрагментами · строки 196–201

```
198 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ABC[Idx];
200 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1436528"></a>

## UE::Geometry::FIndex3i::operator ==

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 203 · function

```
bool UE::Geometry::FIndex3i::operator ==(const FIndex3i & Other) const
```

AST · строки 203–206

```
205 Возвращает A == Other.A && B == Other.B && C == Other.C
```

<a id="sym-1436529"></a>

## UE::Geometry::FIndex3i::operator !=

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 208 · function

```
bool UE::Geometry::FIndex3i::operator !=(const FIndex3i & Other) const
```

AST · строки 208–211

```
210 Возвращает A != Other.A || B != Other.B || C != Other.C
```

<a id="sym-1436530"></a>

## UE::Geometry::FIndex3i::IndexOf

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 213 · function

```
int UE::Geometry::FIndex3i::IndexOf(int Value) const
```

AST · строки 213–216

```
215 Возвращает (A == Value) ? 0 : ((B == Value) ? 1 : (C == Value ? 2 : -1))
```

<a id="sym-1436531"></a>

## UE::Geometry::FIndex3i::Contains

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 218 · function

```
bool UE::Geometry::FIndex3i::Contains(int Value) const
```

AST · строки 218–221

```
220 Возвращает (A == Value) || (B == Value) || (C == Value)
```

<a id="sym-1436532"></a>

## UE::Geometry::FIndex3i::Sort

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 224 · function

```
void UE::Geometry::FIndex3i::Sort()
```

AST · строки 224–238

```
226 Если (A > B)
228   Вызывает Swap(A, B)
230 Если (B > C)
232   Вызывает Swap(B, C)
233   Если (A > B)
235     Вызывает Swap(A, B)
```

<a id="sym-1436533"></a>

## UE::Geometry::FIndex3i::GetOffsetBy

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 241 · function

```
FIndex3i UE::Geometry::FIndex3i::GetOffsetBy(int32 OffsetIndicesBy) const
```

Возвращает результат FIndex3i с аргументами A + OffsetIndicesBy, B + OffsetIndicesBy, C + OffsetIndicesBy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает FIndex3i(A + OffsetIndicesBy, B + OffsetIndicesBy, C + OffsetIndicesBy)
```

<a id="sym-1436534"></a>

## UE::Geometry::FIndex3i::GetCycled

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 249 · function

```
FIndex3i UE::Geometry::FIndex3i::GetCycled(int32 WantIndex0Value) const
```

AST · строки 249–260

```
251 Если (B == WantIndex0Value)
253   Возвращает FIndex3i(B, C, A)
255 Иначе
255   Если (C == WantIndex0Value)
257     Возвращает FIndex3i(C, A, B)
259 Возвращает FIndex3i(A,B,C)
```

<a id="sym-1436535"></a>

## UE::Geometry::FIndex3i::operator FIntVector

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 264 · function

```
UE::Geometry::FIndex3i::operator FIntVector() const
```

Возвращает результат FIntVector с аргументами A, B, C. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 264–267

```
266 Возвращает FIntVector(A, B, C)
```

<a id="sym-1436536"></a>

## UE::Geometry::FIndex3i::FIndex3i

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 268 · function

```
UE::Geometry::FIndex3i::FIndex3i(const FIntVector & Vec)
```

AST · строки 268–273

```
270 Записывает в A значение Vec.X
271 Записывает в B значение Vec.Y
272 Записывает в C значение Vec.Z
```

<a id="sym-1436537"></a>

## UE::Geometry::operator <<

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 282 · function

```
FArchive & UE::Geometry::operator <<(FArchive & Ar,FIndex3i & I)
```

Границы Ctags · строки 282–286

```
284 Вызывает I.Serialize(Ar)
285 Возвращает Ar
```

<a id="sym-1436538"></a>

## UE::Geometry::FIndex3i::Serialize

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 289 · function

```
void UE::Geometry::FIndex3i::Serialize(FArchive & Ar)
```

AST · строки 289–294

```
291 Операция — Ar << A
292 Операция — Ar << B
293 Операция — Ar << C
```

<a id="sym-1436539"></a>

## UE::Geometry::GetTypeHash

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 297 · function

```
uint32 UE::Geometry::GetTypeHash(const FIndex3i & Index)
```

AST · строки 297–302

```
301 Возвращает FCrc::MemCrc_DEPRECATED(&Index, sizeof(FIndex3i))
```

<a id="sym-1436540"></a>

## UE::Geometry::FIndex4i::FIndex4i

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 325 · function

```
UE::Geometry::FIndex4i::FIndex4i()
```

AST · строки 325–327

```
326 Пустое тело функции.
```

<a id="sym-1436541"></a>

## UE::Geometry::FIndex4i::FIndex4i

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 328 · function

```
UE::Geometry::FIndex4i::FIndex4i(int ValA,int ValB,int ValC,int ValD)
```

AST · строки 328–334

```
330 Записывает в this->A значение ValA
331 Записывает в this->B значение ValB
332 Записывает в this->C значение ValC
333 Записывает в this->D значение ValD
```

<a id="sym-1436542"></a>

## UE::Geometry::FIndex4i::Zero

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 336 · function

```
FIndex4i UE::Geometry::FIndex4i::Zero()
```

Возвращает результат FIndex4i с аргументами 0, 0, 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–339

```
338 Возвращает FIndex4i(0, 0, 0, 0)
```

<a id="sym-1436543"></a>

## UE::Geometry::FIndex4i::Max

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 340 · function

```
FIndex4i UE::Geometry::FIndex4i::Max()
```

AST · строки 340–343

```
342 Возвращает FIndex4i(TNumericLimits<int>::Max(), TNumericLimits<int>::Max(), TNumericLimits<int>::Max(), TNumericLimits<int>::Max())
```

<a id="sym-1436544"></a>

## UE::Geometry::FIndex4i::Invalid

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 344 · function

```
FIndex4i UE::Geometry::FIndex4i::Invalid()
```

Возвращает результат FIndex4i с аргументами IndexConstants::InvalidID, IndexConstants::InvalidID, IndexConstants::InvalidID, IndexConstants::InvalidID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–347

```
346 Возвращает FIndex4i(IndexConstants::InvalidID, IndexConstants::InvalidID, IndexConstants::InvalidID, IndexConstants::InvalidID)
```

<a id="sym-1436545"></a>

## UE::Geometry::FIndex4i::operator []

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 349 · function

```
int & UE::Geometry::FIndex4i::operator [](int Idx)
```

Границы Ctags с фрагментами · строки 349–354

```
351 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ABCD[Idx];
353 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1436546"></a>

## UE::Geometry::FIndex4i::operator []

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 355 · function

```
const int & UE::Geometry::FIndex4i::operator [](int Idx) const
```

Границы Ctags с фрагментами · строки 355–360

```
357 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ABCD[Idx];
359 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1436547"></a>

## UE::Geometry::FIndex4i::operator ==

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 362 · function

```
bool UE::Geometry::FIndex4i::operator ==(const FIndex4i & Other) const
```

AST · строки 362–365

```
364 Возвращает A == Other.A && B == Other.B && C == Other.C && D == Other.D
```

<a id="sym-1436548"></a>

## UE::Geometry::FIndex4i::operator !=

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 367 · function

```
bool UE::Geometry::FIndex4i::operator !=(const FIndex4i & Other) const
```

AST · строки 367–370

```
369 Возвращает A != Other.A || B != Other.B || C != Other.C || D != Other.D
```

<a id="sym-1436549"></a>

## UE::Geometry::FIndex4i::IndexOf

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 372 · function

```
int UE::Geometry::FIndex4i::IndexOf(int Value) const
```

AST · строки 372–375

```
374 Возвращает (A == Value) ? 0 : ((B == Value) ? 1 : ((C == Value) ? 2 : ((D == Value) ? 3 : -1)))
```

<a id="sym-1436550"></a>

## UE::Geometry::FIndex4i::Contains

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 377 · function

```
bool UE::Geometry::FIndex4i::Contains(int Idx) const
```

AST · строки 377–380

```
379 Возвращает A == Idx || B == Idx || C == Idx || D == Idx
```

<a id="sym-1436551"></a>

## UE::Geometry::operator <<

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 389 · function

```
FArchive & UE::Geometry::operator <<(FArchive & Ar,FIndex4i & I)
```

Границы Ctags · строки 389–393

```
391 Вызывает I.Serialize(Ar)
392 Возвращает Ar
```

<a id="sym-1436552"></a>

## UE::Geometry::FIndex4i::Serialize

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 396 · function

```
void UE::Geometry::FIndex4i::Serialize(FArchive & Ar)
```

AST · строки 396–402

```
398 Операция — Ar << A
399 Операция — Ar << B
400 Операция — Ar << C
401 Операция — Ar << D
```

<a id="sym-1436553"></a>

## UE::Geometry::GetTypeHash

Source/Runtime/GeometryCore/Public/IndexTypes.h, строка 405 · function

```
uint32 UE::Geometry::GetTypeHash(const FIndex4i & Index)
```

AST · строки 405–410

```
409 Возвращает FCrc::MemCrc_DEPRECATED(&Index, sizeof(FIndex4i))
```

<a id="sym-1436554"></a>

## UE::Geometry::FInterval1i::FInterval1i

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 17 · function

```
UE::Geometry::FInterval1i::FInterval1i()
```

AST · строки 17–20

```
17 Инициализирует — : FInterval1i(Empty())
19 Пустое тело функции.
```

<a id="sym-1436555"></a>

## UE::Geometry::FInterval1i::FInterval1i

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 22 · function

```
UE::Geometry::FInterval1i::FInterval1i(const int32 & Min,const int32 & Max)
```

AST · строки 22–26

```
24 Записывает в this->Min значение Min
25 Записывает в this->Max значение Max
```

<a id="sym-1436556"></a>

## UE::Geometry::FInterval1i::Empty

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 28 · function

```
FInterval1i UE::Geometry::FInterval1i::Empty()
```

AST · строки 28–31

```
30 Возвращает FInterval1i(TNumericLimits<int32>::Max(), -TNumericLimits<int32>::Max())
```

<a id="sym-1436557"></a>

## UE::Geometry::FInterval1i::Center

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 33 · function

```
int32 UE::Geometry::FInterval1i::Center() const
```

AST · строки 33–36

```
35 Возвращает (Min + Max) / 2
```

<a id="sym-1436558"></a>

## UE::Geometry::FInterval1i::Extent

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 38 · function

```
int32 UE::Geometry::FInterval1i::Extent() const
```

AST · строки 38–41

```
40 Возвращает (Max - Min) / 2
```

<a id="sym-1436559"></a>

## UE::Geometry::FInterval1i::Length

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 42 · function

```
int32 UE::Geometry::FInterval1i::Length() const
```

AST · строки 42–45

```
44 Возвращает Max - Min
```

<a id="sym-1436560"></a>

## UE::Geometry::FInterval1i::IsEmpty

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 47 · function

```
bool UE::Geometry::FInterval1i::IsEmpty() const
```

Результат определяет оператор < для левого операнда Max и правого операнда Min.

AST · строки 47–50

```
49 Возвращает Max < Min
```

<a id="sym-1436561"></a>

## UE::Geometry::FInterval1i::Expand

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 52 · function

```
void UE::Geometry::FInterval1i::Expand(int32 Radius)
```

AST · строки 52–56

```
54 Обновляет Max операцией += с Radius
55 Обновляет Min операцией -= с Radius
```

<a id="sym-1436562"></a>

## UE::Geometry::FInterval1i::Contain

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 58 · function

```
void UE::Geometry::FInterval1i::Contain(int32 V)
```

AST · строки 58–68

```
60 Если (V < Min)
62   Записывает в Min значение V
64 Если (V > Max)
66   Записывает в Max значение V
```

<a id="sym-1436563"></a>

## UE::Geometry::FAxisAlignedBox2i::FAxisAlignedBox2i

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 79 · function

```
UE::Geometry::FAxisAlignedBox2i::FAxisAlignedBox2i()
```

AST · строки 79–82

```
79 Инициализирует — : FAxisAlignedBox2i(Empty())
81 Пустое тело функции.
```

<a id="sym-1436564"></a>

## UE::Geometry::FAxisAlignedBox2i::FAxisAlignedBox2i

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 84 · function

```
UE::Geometry::FAxisAlignedBox2i::FAxisAlignedBox2i(const FVector2i & Min,const FVector2i & Max)
```

AST · строки 84–87

```
85 Инициализирует — : Min(Min), Max(Max)
86 Пустое тело функции.
```

<a id="sym-1436565"></a>

## UE::Geometry::FAxisAlignedBox2i::FAxisAlignedBox2i

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 89 · function

```
UE::Geometry::FAxisAlignedBox2i::FAxisAlignedBox2i(int32 SquareSize)
```

AST · строки 89–92

```
90 Инициализирует — : Min((int32)0, (int32)0), Max(SquareSize, SquareSize)
91 Пустое тело функции.
```

<a id="sym-1436566"></a>

## UE::Geometry::FAxisAlignedBox2i::FAxisAlignedBox2i

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 93 · function

```
UE::Geometry::FAxisAlignedBox2i::FAxisAlignedBox2i(int32 Width,int32 Height)
```

AST · строки 93–96

```
94 Инициализирует — : Min((int32)0, (int32)0), Max(Width, Height)
95 Пустое тело функции.
```

<a id="sym-1436567"></a>

## UE::Geometry::FAxisAlignedBox2i::Empty

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 98 · function

```
FAxisAlignedBox2i UE::Geometry::FAxisAlignedBox2i::Empty()
```

AST · строки 98–103

```
100 Возвращает FAxisAlignedBox2i( FVector2i(TNumericLimits<int32>::Max(), TNumericLimits<int32>::Max()), FVector2i(-TNumericLimits<int32>::Max(), -TNumericLimits<int32>::Max()))
```

<a id="sym-1436568"></a>

## UE::Geometry::FAxisAlignedBox2i::operator ==

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 105 · function

```
bool UE::Geometry::FAxisAlignedBox2i::operator ==(const FAxisAlignedBox2i & Other) const
```

AST · строки 105–108

```
107 Возвращает Max == Other.Max && Min == Other.Min
```

<a id="sym-1436569"></a>

## UE::Geometry::FAxisAlignedBox2i::operator !=

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 109 · function

```
bool UE::Geometry::FAxisAlignedBox2i::operator !=(const FAxisAlignedBox2i & Other) const
```

AST · строки 109–112

```
111 Возвращает Max != Other.Max || Min != Other.Min
```

<a id="sym-1436570"></a>

## UE::Geometry::FAxisAlignedBox2i::GetCorner

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 119 · function

```
FVector2i UE::Geometry::FAxisAlignedBox2i::GetCorner(int Index) const
```

AST · строки 119–125

```
121 Вызывает check(Index >= 0 && Index <= 3)
122 Объявляет — int32 X = ((Index % 3) == 0) ? (Min.X) : (Max.X);
123 Объявляет — int32 Y = ((Index & 2) == 0) ? (Min.Y) : (Max.Y);
124 Возвращает FVector2i(X, Y)
```

<a id="sym-1436571"></a>

## UE::Geometry::FAxisAlignedBox2i::IsEmpty

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 127 · function

```
bool UE::Geometry::FAxisAlignedBox2i::IsEmpty() const
```

AST · строки 127–130

```
129 Возвращает Max.X < Min.X || Max.Y < Min.Y
```

<a id="sym-1436572"></a>

## UE::Geometry::FAxisAlignedBox2i::Expand

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 132 · function

```
void UE::Geometry::FAxisAlignedBox2i::Expand(int32 Radius)
```

AST · строки 132–138

```
134 Обновляет Max.X операцией += с Radius
135 Обновляет Max.Y операцией += с Radius
136 Обновляет Min.X операцией -= с Radius
137 Обновляет Min.Y операцией -= с Radius
```

<a id="sym-1436573"></a>

## UE::Geometry::FAxisAlignedBox2i::Area

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 140 · function

```
int32 UE::Geometry::FAxisAlignedBox2i::Area() const
```

AST · строки 140–145

```
142 Объявляет — const int32 XLength = TMathUtil<int32>::Max(Max.X - Min.X, 0);
143 Объявляет — const int32 YLength = TMathUtil<int32>::Max(Max.Y - Min.Y, 0);
144 Возвращает XLength * YLength
```

<a id="sym-1436574"></a>

## UE::Geometry::FAxisAlignedBox2i::Diagonal

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 147 · function

```
FVector2i UE::Geometry::FAxisAlignedBox2i::Diagonal() const
```

Возвращает результат FVector2i с аргументами Max.X - Min.X, Max.Y - Min.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает FVector2i(Max.X - Min.X, Max.Y - Min.Y)
```

<a id="sym-1436575"></a>

## UE::Geometry::FAxisAlignedBox2i::Contains

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 152 · function

```
bool UE::Geometry::FAxisAlignedBox2i::Contains(const FVector2i & V) const
```

AST · строки 152–155

```
154 Возвращает (Min.X <= V.X) && (Min.Y <= V.Y) && (Max.X >= V.X) && (Max.Y >= V.Y)
```

<a id="sym-1436576"></a>

## UE::Geometry::FAxisAlignedBox2i::Contain

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 157 · function

```
void UE::Geometry::FAxisAlignedBox2i::Contain(const FVector2i & V)
```

AST · строки 157–175

```
159 Если (V.X < Min.X)
161   Записывает в Min.X значение V.X
163 Если (V.X > Max.X)
165   Записывает в Max.X значение V.X
167 Если (V.Y < Min.Y)
169   Записывает в Min.Y значение V.Y
171 Если (V.Y > Max.Y)
173   Записывает в Max.Y значение V.Y
```

<a id="sym-1436577"></a>

## UE::Geometry::FAxisAlignedBox3i::FAxisAlignedBox3i

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 188 · function

```
UE::Geometry::FAxisAlignedBox3i::FAxisAlignedBox3i()
```

AST · строки 188–191

```
188 Инициализирует — : FAxisAlignedBox3i(FAxisAlignedBox3i::Empty())
190 Пустое тело функции.
```

<a id="sym-1436578"></a>

## UE::Geometry::FAxisAlignedBox3i::FAxisAlignedBox3i

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 193 · function

```
UE::Geometry::FAxisAlignedBox3i::FAxisAlignedBox3i(const FVector3i & Min,const FVector3i & Max)
```

AST · строки 193–197

```
195 Записывает в this->Min значение Min
196 Записывает в this->Max значение Max
```

<a id="sym-1436579"></a>

## UE::Geometry::FAxisAlignedBox3i::operator ==

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 199 · function

```
bool UE::Geometry::FAxisAlignedBox3i::operator ==(const FAxisAlignedBox3i & Other) const
```

AST · строки 199–202

```
201 Возвращает Max == Other.Max && Min == Other.Min
```

<a id="sym-1436580"></a>

## UE::Geometry::FAxisAlignedBox3i::operator !=

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 203 · function

```
bool UE::Geometry::FAxisAlignedBox3i::operator !=(const FAxisAlignedBox3i & Other) const
```

AST · строки 203–206

```
205 Возвращает Max != Other.Max || Min != Other.Min
```

<a id="sym-1436581"></a>

## UE::Geometry::FAxisAlignedBox3i::Width

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 208 · function

```
int32 UE::Geometry::FAxisAlignedBox3i::Width() const
```

AST · строки 208–211

```
210 Возвращает TMathUtil<int32>::Max(Max.X - Min.X, 0)
```

<a id="sym-1436582"></a>

## UE::Geometry::FAxisAlignedBox3i::Height

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 213 · function

```
int32 UE::Geometry::FAxisAlignedBox3i::Height() const
```

AST · строки 213–216

```
215 Возвращает TMathUtil<int32>::Max(Max.Y - Min.Y, 0)
```

<a id="sym-1436583"></a>

## UE::Geometry::FAxisAlignedBox3i::Depth

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 218 · function

```
int32 UE::Geometry::FAxisAlignedBox3i::Depth() const
```

AST · строки 218–221

```
220 Возвращает TMathUtil<int32>::Max(Max.Z - Min.Z, 0)
```

<a id="sym-1436584"></a>

## UE::Geometry::FAxisAlignedBox3i::Volume

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 223 · function

```
int32 UE::Geometry::FAxisAlignedBox3i::Volume() const
```

AST · строки 223–226

```
225 Возвращает Width() * Height() * Depth()
```

<a id="sym-1436585"></a>

## UE::Geometry::FAxisAlignedBox3i::Diagonal

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 228 · function

```
FVector3i UE::Geometry::FAxisAlignedBox3i::Diagonal() const
```

Возвращает результат FVector3i с аргументами Max.X - Min.X, Max.Y - Min.Y, Max.Z - Min.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает FVector3i(Max.X - Min.X, Max.Y - Min.Y, Max.Z - Min.Z)
```

<a id="sym-1436586"></a>

## UE::Geometry::FAxisAlignedBox3i::Contains

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 233 · function

```
bool UE::Geometry::FAxisAlignedBox3i::Contains(const FVector3i & V) const
```

AST · строки 233–236

```
235 Возвращает (Min.X <= V.X) && (Min.Y <= V.Y) && (Min.Z <= V.Z) && (Max.X >= V.X) && (Max.Y >= V.Y) && (Max.Z >= V.Z)
```

<a id="sym-1436587"></a>

## UE::Geometry::FAxisAlignedBox3i::Contain

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 238 · function

```
void UE::Geometry::FAxisAlignedBox3i::Contain(const FVector3i & V)
```

AST · строки 238–264

```
240 Если (V.X < Min.X)
242   Записывает в Min.X значение V.X
244 Если (V.X > Max.X)
246   Записывает в Max.X значение V.X
248 Если (V.Y < Min.Y)
250   Записывает в Min.Y значение V.Y
252 Если (V.Y > Max.Y)
254   Записывает в Max.Y значение V.Y
256 Если (V.Z < Min.Z)
258   Записывает в Min.Z значение V.Z
260 Если (V.Z > Max.Z)
262   Записывает в Max.Z значение V.Z
```

<a id="sym-1436588"></a>

## UE::Geometry::FAxisAlignedBox3i::GetCorner

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 270 · function

```
FVector3i UE::Geometry::FAxisAlignedBox3i::GetCorner(int Index) const
```

AST · строки 270–277

```
272 Вызывает check(Index >= 0 && Index <= 7)
273 Объявляет — int32 X = (((Index & 1) != 0) ^ ((Index & 2) != 0)) ? (Max.X) : (Min.X);
274 Объявляет — int32 Y = ((Index / 2) % 2 == 0) ? (Min.Y) : (Max.Y);
275 Объявляет — int32 Z = (Index < 4) ? (Min.Z) : (Max.Z);
276 Возвращает FVector3i(X, Y, Z)
```

<a id="sym-1436589"></a>

## UE::Geometry::FAxisAlignedBox3i::Empty

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 279 · function

```
FAxisAlignedBox3i UE::Geometry::FAxisAlignedBox3i::Empty()
```

AST · строки 279–284

```
281 Возвращает FAxisAlignedBox3i( FVector3i(TNumericLimits<int32>::Max(), TNumericLimits<int32>::Max(), TNumericLimits<int32>::Max()), FVector3i(-TNumericLimits<int32>::Max(), -TNumericLimits<int32>::Max(), -TNumericLimits<int32>::Max()))
```

<a id="sym-1436590"></a>

## UE::Geometry::FAxisAlignedBox3i::Infinite

Source/Runtime/GeometryCore/Public/IntBoxTypes.h, строка 286 · function

```
FAxisAlignedBox3i UE::Geometry::FAxisAlignedBox3i::Infinite()
```

AST · строки 286–291

```
288 Возвращает FAxisAlignedBox3i( FVector3i(-TNumericLimits<int32>::Max(), -TNumericLimits<int32>::Max(), -TNumericLimits<int32>::Max()), FVector3i(TNumericLimits<int32>::Max(), TNumericLimits<int32>::Max(), TNumericLimits<int32>::Max()) )
```

<a id="sym-1436591"></a>

## UE::Geometry::FVector2i::FVector2i

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 32 · function

```
UE::Geometry::FVector2i::FVector2i()
```

AST · строки 32–35

```
33 Инициализирует — : X(0), Y(0)
34 Пустое тело функции.
```

<a id="sym-1436592"></a>

## UE::Geometry::FVector2i::FVector2i

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 37 · function

```
UE::Geometry::FVector2i::FVector2i(int32 ValX,int32 ValY)
```

AST · строки 37–40

```
38 Инициализирует — : X(ValX), Y(ValY)
39 Пустое тело функции.
```

<a id="sym-1436593"></a>

## UE::Geometry::FVector2i::FVector2i

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 42 · function

```
UE::Geometry::FVector2i::FVector2i(const int32 * Data)
```

AST · строки 42–45

```
43 Инициализирует — : X(Data[0]), Y(Data[1])
44 Пустое тело функции.
```

<a id="sym-1436594"></a>

## UE::Geometry::FVector2i::FVector2i

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 48 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS  UE::Geometry::FVector2i::FVector2i(const FVector2i & Vec)
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1436595"></a>

## UE::Geometry::FVector2i::operator =

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 49 · prototype

```
FVector2i & UE::Geometry::FVector2i::operator =(const FVector2i & V2)
```

Явное объявление · строки 49–49

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1436596"></a>

## UE::Geometry::FVector2i::operator const int32*

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 52 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS  UE::Geometry::FVector2i::operator const int32*() const
```

Границы Ctags с фрагментами · строки 52–57

```
54 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XY;
56 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1436597"></a>

## UE::Geometry::FVector2i::operator int32*

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 59 · function

```
UE::Geometry::FVector2i::operator int32*()
```

Границы Ctags с фрагментами · строки 59–64

```
61 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XY;
63 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1436598"></a>

## UE::Geometry::FVector2i::operator FVector2f

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 66 · function

```
UE::Geometry::FVector2i::operator FVector2f() const
```

Границы Ctags · строки 66–69

```
68 Возвращает FVector2f((float)X, (float)Y)
```

<a id="sym-1436599"></a>

## UE::Geometry::FVector2i::operator FVector2d

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 70 · function

```
UE::Geometry::FVector2i::operator FVector2d() const
```

Границы Ctags · строки 70–73

```
72 Возвращает FVector2d((double)X, (double)Y)
```

<a id="sym-1436600"></a>

## UE::Geometry::FVector2i::operator FIntVector2

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 74 · function

```
UE::Geometry::FVector2i::operator FIntVector2() const
```

Возвращает результат FIntVector2 с аргументами X, Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 74–77

```
76 Возвращает FIntVector2(X, Y)
```

<a id="sym-1436601"></a>

## UE::Geometry::FVector2i::FVector2i

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 79 · function

```
UE::Geometry::FVector2i::FVector2i(const FVector & Vec)
```

AST · строки 79–82

```
80 Инициализирует — : X((int32)Vec.X), Y((int32)Vec.Y)
81 Пустое тело функции.
```

<a id="sym-1436602"></a>

## UE::Geometry::FVector2i::FVector2i

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 84 · function

```
UE::Geometry::FVector2i::FVector2i(const FVector2f & Vec)
```

AST · строки 84–87

```
85 Инициализирует — : X((int32)Vec.X), Y((int32)Vec.Y)
86 Пустое тело функции.
```

<a id="sym-1436603"></a>

## UE::Geometry::FVector2i::FVector2i

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 89 · function

```
UE::Geometry::FVector2i::FVector2i(const FVector2d & Vec)
```

AST · строки 89–92

```
90 Инициализирует — : X((int32)Vec.X), Y((int32)Vec.Y)
91 Пустое тело функции.
```

<a id="sym-1436604"></a>

## UE::Geometry::FVector2i::FVector2i

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 94 · function

```
UE::Geometry::FVector2i::FVector2i(const FIntVector2 & Vec)
```

AST · строки 94–97

```
95 Инициализирует — : X(Vec.X), Y(Vec.Y)
96 Пустое тело функции.
```

<a id="sym-1436605"></a>

## UE::Geometry::FVector2i::Zero

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 99 · function

```
FVector2i UE::Geometry::FVector2i::Zero()
```

Возвращает результат FVector2i с аргументами 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает FVector2i(0, 0)
```

<a id="sym-1436606"></a>

## UE::Geometry::FVector2i::One

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 103 · function

```
FVector2i UE::Geometry::FVector2i::One()
```

Возвращает результат FVector2i с аргументами 1, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает FVector2i(1, 1)
```

<a id="sym-1436607"></a>

## UE::Geometry::FVector2i::UnitX

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 107 · function

```
FVector2i UE::Geometry::FVector2i::UnitX()
```

Возвращает результат FVector2i с аргументами 1, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает FVector2i(1, 0)
```

<a id="sym-1436608"></a>

## UE::Geometry::FVector2i::UnitY

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 111 · function

```
FVector2i UE::Geometry::FVector2i::UnitY()
```

Возвращает результат FVector2i с аргументами 0, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает FVector2i(0, 1)
```

<a id="sym-1436609"></a>

## UE::Geometry::FVector2i::operator []

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 116 · function

```
int32 & UE::Geometry::FVector2i::operator [](int Idx)
```

Границы Ctags с фрагментами · строки 116–121

```
118 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XY[Idx];
120 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1436610"></a>

## UE::Geometry::FVector2i::operator []

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 122 · function

```
const int32 & UE::Geometry::FVector2i::operator [](int Idx) const
```

Границы Ctags с фрагментами · строки 122–127

```
124 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XY[Idx];
126 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1436611"></a>

## UE::Geometry::FVector2i::SquaredLength

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 129 · function

```
int32 UE::Geometry::FVector2i::SquaredLength() const
```

AST · строки 129–132

```
131 Возвращает X * X + Y * Y
```

<a id="sym-1436612"></a>

## UE::Geometry::FVector2i::DistanceSquared

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 134 · function

```
int32 UE::Geometry::FVector2i::DistanceSquared(const FVector2i & V2) const
```

AST · строки 134–139

```
136 Объявляет — int32 dx = V2.X - X;
137 Объявляет — int32 dy = V2.Y - Y;
138 Возвращает dx * dx + dy * dy
```

<a id="sym-1436613"></a>

## UE::Geometry::FVector2i::Dot

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 141 · function

```
int32 UE::Geometry::FVector2i::Dot(const FVector2i & V2) const
```

AST · строки 141–144

```
143 Возвращает X * V2.X + Y * V2.Y
```

<a id="sym-1436614"></a>

## UE::Geometry::FVector2i::operator -

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 146 · function

```
FVector2i UE::Geometry::FVector2i::operator -() const
```

Возвращает результат FVector2i с аргументами -X, -Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает FVector2i(-X, -Y)
```

<a id="sym-1436615"></a>

## UE::Geometry::FVector2i::operator +

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 151 · function

```
FVector2i UE::Geometry::FVector2i::operator +(const FVector2i & V2) const
```

Возвращает результат FVector2i с аргументами X + V2.X, Y + V2.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает FVector2i(X + V2.X, Y + V2.Y)
```

<a id="sym-1436616"></a>

## UE::Geometry::FVector2i::operator -

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 156 · function

```
FVector2i UE::Geometry::FVector2i::operator -(const FVector2i & V2) const
```

Возвращает результат FVector2i с аргументами X - V2.X, Y - V2.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает FVector2i(X - V2.X, Y - V2.Y)
```

<a id="sym-1436617"></a>

## UE::Geometry::FVector2i::operator +

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 161 · function

```
FVector2i UE::Geometry::FVector2i::operator +(const int32 & Scalar) const
```

Возвращает результат FVector2i с аргументами X + Scalar, Y + Scalar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает FVector2i(X + Scalar, Y + Scalar)
```

<a id="sym-1436618"></a>

## UE::Geometry::FVector2i::operator -

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 166 · function

```
FVector2i UE::Geometry::FVector2i::operator -(const int32 & Scalar) const
```

Возвращает результат FVector2i с аргументами X - Scalar, Y - Scalar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает FVector2i(X - Scalar, Y - Scalar)
```

<a id="sym-1436619"></a>

## UE::Geometry::FVector2i::operator *

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 171 · function

```
FVector2i UE::Geometry::FVector2i::operator *(const int32 & Scalar) const
```

Возвращает результат FVector2i с аргументами X * Scalar, Y * Scalar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает FVector2i(X * Scalar, Y * Scalar)
```

<a id="sym-1436620"></a>

## UE::Geometry::FVector2i::operator *

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 176 · function

```
FVector2i UE::Geometry::FVector2i::operator *(const FVector2i & V2) const
```

Возвращает результат FVector2i с аргументами X * V2.X, Y * V2.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает FVector2i(X * V2.X, Y * V2.Y)
```

<a id="sym-1436621"></a>

## UE::Geometry::FVector2i::operator /

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 181 · function

```
FVector2i UE::Geometry::FVector2i::operator /(const int32 & Scalar) const
```

Возвращает результат FVector2i с аргументами X / Scalar, Y / Scalar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает FVector2i(X / Scalar, Y / Scalar)
```

<a id="sym-1436622"></a>

## UE::Geometry::FVector2i::operator /

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 186 · function

```
FVector2i UE::Geometry::FVector2i::operator /(const FVector2i & V2) const
```

Возвращает результат FVector2i с аргументами X / V2.X, Y / V2.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает FVector2i(X / V2.X, Y / V2.Y)
```

<a id="sym-1436623"></a>

## UE::Geometry::FVector2i::operator +=

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 191 · function

```
FVector2i & UE::Geometry::FVector2i::operator +=(const FVector2i & V2)
```

Границы Ctags · строки 191–196

```
193 Обновляет X операцией += с V2.X
194 Обновляет Y операцией += с V2.Y
195 Возвращает *this
```

<a id="sym-1436624"></a>

## UE::Geometry::FVector2i::operator -=

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 198 · function

```
FVector2i & UE::Geometry::FVector2i::operator -=(const FVector2i & V2)
```

Границы Ctags · строки 198–203

```
200 Обновляет X операцией -= с V2.X
201 Обновляет Y операцией -= с V2.Y
202 Возвращает *this
```

<a id="sym-1436625"></a>

## UE::Geometry::FVector2i::operator *=

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 205 · function

```
FVector2i & UE::Geometry::FVector2i::operator *=(const int32 & Scalar)
```

Границы Ctags · строки 205–210

```
207 Обновляет X операцией *= с Scalar
208 Обновляет Y операцией *= с Scalar
209 Возвращает *this
```

<a id="sym-1436626"></a>

## UE::Geometry::FVector2i::operator /=

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 212 · function

```
FVector2i & UE::Geometry::FVector2i::operator /=(const int32 & Scalar)
```

Границы Ctags · строки 212–217

```
214 Обновляет X операцией /= с Scalar
215 Обновляет Y операцией /= с Scalar
216 Возвращает *this
```

<a id="sym-1436627"></a>

## UE::Geometry::FVector2i::operator ==

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 219 · function

```
bool UE::Geometry::FVector2i::operator ==(const FVector2i & Other) const
```

AST · строки 219–222

```
221 Возвращает X == Other.X && Y == Other.Y
```

<a id="sym-1436628"></a>

## UE::Geometry::FVector2i::operator !=

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 224 · function

```
bool UE::Geometry::FVector2i::operator !=(const FVector2i & Other) const
```

AST · строки 224–227

```
226 Возвращает X != Other.X || Y != Other.Y
```

<a id="sym-1436629"></a>

## UE::Geometry::operator *

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 230 · function

```
FVector2i UE::Geometry::operator *(int32 Scalar,const FVector2i & V)
```

Возвращает результат FVector2i с аргументами Scalar * V.X, Scalar * V.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает FVector2i(Scalar * V.X, Scalar * V.Y)
```

<a id="sym-1436630"></a>

## UE::Geometry::operator <<

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 235 · function

```
std::ostream & UE::Geometry::operator <<(std::ostream & os,const FVector2i & Vec)
```

Границы Ctags · строки 235–239

```
237 Операция — os << Vec.X << " " << Vec.Y
238 Возвращает os
```

<a id="sym-1436631"></a>

## UE::Geometry::GetTypeHash

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 241 · function

```
uint32 UE::Geometry::GetTypeHash(const FVector2i & Vector)
```

AST · строки 241–244

```
243 Возвращает FCrc::MemCrc_DEPRECATED(&Vector, sizeof(FVector2i))
```

<a id="sym-1436632"></a>

## UE::Geometry::FVector3i::FVector3i

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 264 · function

```
UE::Geometry::FVector3i::FVector3i()
```

AST · строки 264–267

```
265 Инициализирует — : X(0), Y(0), Z(0)
266 Пустое тело функции.
```

<a id="sym-1436633"></a>

## UE::Geometry::FVector3i::FVector3i

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 269 · function

```
UE::Geometry::FVector3i::FVector3i(int32 ValX,int32 ValY,int32 ValZ)
```

AST · строки 269–272

```
270 Инициализирует — : X(ValX), Y(ValY), Z(ValZ)
271 Пустое тело функции.
```

<a id="sym-1436634"></a>

## UE::Geometry::FVector3i::FVector3i

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 274 · function

```
UE::Geometry::FVector3i::FVector3i(const int32 * Data)
```

AST · строки 274–277

```
275 Инициализирует — : X(Data[0]), Y(Data[1]), Z(Data[2])
276 Пустое тело функции.
```

<a id="sym-1436635"></a>

## UE::Geometry::FVector3i::FVector3i

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 280 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS  UE::Geometry::FVector3i::FVector3i(const FVector3i & Vec)
```

Явное объявление · строки 280–280

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1436636"></a>

## UE::Geometry::FVector3i::operator =

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 281 · prototype

```
FVector3i & UE::Geometry::FVector3i::operator =(const FVector3i & V2)
```

Явное объявление · строки 281–281

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1436637"></a>

## UE::Geometry::FVector3i::operator const int32*

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 284 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS  UE::Geometry::FVector3i::operator const int32*() const
```

Границы Ctags с фрагментами · строки 284–289

```
286 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XYZ;
288 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1436638"></a>

## UE::Geometry::FVector3i::operator int32*

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 290 · function

```
UE::Geometry::FVector3i::operator int32*()
```

Границы Ctags с фрагментами · строки 290–295

```
292 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XYZ;
294 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1436639"></a>

## UE::Geometry::FVector3i::operator FVector3f

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 297 · function

```
UE::Geometry::FVector3i::operator FVector3f() const
```

Границы Ctags · строки 297–300

```
299 Возвращает FVector3f((float)X, (float)Y, (float)Z)
```

<a id="sym-1436640"></a>

## UE::Geometry::FVector3i::operator FVector3d

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 301 · function

```
UE::Geometry::FVector3i::operator FVector3d() const
```

Границы Ctags · строки 301–304

```
303 Возвращает FVector3d((double)X, (double)Y, (double)Z)
```

<a id="sym-1436641"></a>

## UE::Geometry::FVector3i::operator FIntVector

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 306 · function

```
UE::Geometry::FVector3i::operator FIntVector() const
```

Возвращает результат FIntVector с аргументами X, Y, Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 306–309

```
308 Возвращает FIntVector(X, Y, Z)
```

<a id="sym-1436642"></a>

## UE::Geometry::FVector3i::FVector3i

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 311 · function

```
UE::Geometry::FVector3i::FVector3i(const FVector3f & Vec)
```

AST · строки 311–314

```
312 Инициализирует — : X((int32)Vec.X), Y((int32)Vec.Y), Z((int32)Vec.Z)
313 Пустое тело функции.
```

<a id="sym-1436643"></a>

## UE::Geometry::FVector3i::FVector3i

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 316 · function

```
UE::Geometry::FVector3i::FVector3i(const FVector3d & Vec)
```

AST · строки 316–319

```
317 Инициализирует — : X((int32)Vec.X), Y((int32)Vec.Y), Z((int32)Vec.Z)
318 Пустое тело функции.
```

<a id="sym-1436644"></a>

## UE::Geometry::FVector3i::FVector3i

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 321 · function

```
UE::Geometry::FVector3i::FVector3i(const FIntVector & Vec)
```

AST · строки 321–324

```
322 Инициализирует — : X(Vec.X), Y(Vec.Y), Z(Vec.Z)
323 Пустое тело функции.
```

<a id="sym-1436645"></a>

## UE::Geometry::FVector3i::Zero

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 326 · function

```
FVector3i UE::Geometry::FVector3i::Zero()
```

Возвращает результат FVector3i с аргументами 0, 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–329

```
328 Возвращает FVector3i(0, 0, 0)
```

<a id="sym-1436646"></a>

## UE::Geometry::FVector3i::One

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 330 · function

```
FVector3i UE::Geometry::FVector3i::One()
```

Возвращает результат FVector3i с аргументами 1, 1, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает FVector3i(1, 1, 1)
```

<a id="sym-1436647"></a>

## UE::Geometry::FVector3i::UnitX

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 334 · function

```
FVector3i UE::Geometry::FVector3i::UnitX()
```

Возвращает результат FVector3i с аргументами 1, 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–337

```
336 Возвращает FVector3i(1, 0, 0)
```

<a id="sym-1436648"></a>

## UE::Geometry::FVector3i::UnitY

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 338 · function

```
FVector3i UE::Geometry::FVector3i::UnitY()
```

Возвращает результат FVector3i с аргументами 0, 1, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает FVector3i(0, 1, 0)
```

<a id="sym-1436649"></a>

## UE::Geometry::FVector3i::UnitZ

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 342 · function

```
FVector3i UE::Geometry::FVector3i::UnitZ()
```

Возвращает результат FVector3i с аргументами 0, 0, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–345

```
344 Возвращает FVector3i(0, 0, 1)
```

<a id="sym-1436650"></a>

## UE::Geometry::FVector3i::MaxVector

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 346 · function

```
FVector3i UE::Geometry::FVector3i::MaxVector()
```

AST · строки 346–349

```
348 Возвращает FVector3i(TNumericLimits<int32>::Max(), TNumericLimits<int32>::Max(), TNumericLimits<int32>::Max())
```

<a id="sym-1436651"></a>

## UE::Geometry::FVector3i::operator []

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 351 · function

```
int32 & UE::Geometry::FVector3i::operator [](int Idx)
```

Границы Ctags с фрагментами · строки 351–356

```
353 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XYZ[Idx];
355 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1436652"></a>

## UE::Geometry::FVector3i::operator []

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 357 · function

```
const int32 & UE::Geometry::FVector3i::operator [](int Idx) const
```

Границы Ctags с фрагментами · строки 357–362

```
359 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XYZ[Idx];
361 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1436653"></a>

## UE::Geometry::FVector3i::SquaredLength

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 364 · function

```
int32 UE::Geometry::FVector3i::SquaredLength() const
```

AST · строки 364–367

```
366 Возвращает X * X + Y * Y + Z * Z
```

<a id="sym-1436654"></a>

## UE::Geometry::FVector3i::DistanceSquared

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 369 · function

```
int32 UE::Geometry::FVector3i::DistanceSquared(const FVector3i & V2) const
```

AST · строки 369–375

```
371 Объявляет — int32 dx = V2.X - X;
372 Объявляет — int32 dy = V2.Y - Y;
373 Объявляет — int32 dz = V2.Z - Z;
374 Возвращает dx * dx + dy * dy + dz * dz
```

<a id="sym-1436655"></a>

## UE::Geometry::FVector3i::operator -

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 377 · function

```
FVector3i UE::Geometry::FVector3i::operator -() const
```

Возвращает результат FVector3i с аргументами -X, -Y, -Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–380

```
379 Возвращает FVector3i(-X, -Y, -Z)
```

<a id="sym-1436656"></a>

## UE::Geometry::FVector3i::operator +

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 382 · function

```
FVector3i UE::Geometry::FVector3i::operator +(const FVector3i & V2) const
```

Возвращает результат FVector3i с аргументами X + V2.X, Y + V2.Y, Z + V2.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает FVector3i(X + V2.X, Y + V2.Y, Z + V2.Z)
```

<a id="sym-1436657"></a>

## UE::Geometry::FVector3i::operator -

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 387 · function

```
FVector3i UE::Geometry::FVector3i::operator -(const FVector3i & V2) const
```

Возвращает результат FVector3i с аргументами X - V2.X, Y - V2.Y, Z - V2.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–390

```
389 Возвращает FVector3i(X - V2.X, Y - V2.Y, Z - V2.Z)
```

<a id="sym-1436658"></a>

## UE::Geometry::FVector3i::operator +

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 392 · function

```
FVector3i UE::Geometry::FVector3i::operator +(const int32 & Scalar) const
```

Возвращает результат FVector3i с аргументами X + Scalar, Y + Scalar, Z + Scalar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает FVector3i(X + Scalar, Y + Scalar, Z + Scalar)
```

<a id="sym-1436659"></a>

## UE::Geometry::FVector3i::operator -

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 397 · function

```
FVector3i UE::Geometry::FVector3i::operator -(const int32 & Scalar) const
```

Возвращает результат FVector3i с аргументами X - Scalar, Y - Scalar, Z - Scalar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–400

```
399 Возвращает FVector3i(X - Scalar, Y - Scalar, Z - Scalar)
```

<a id="sym-1436660"></a>

## UE::Geometry::FVector3i::operator *

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 402 · function

```
FVector3i UE::Geometry::FVector3i::operator *(const int32 & Scalar) const
```

Возвращает результат FVector3i с аргументами X * Scalar, Y * Scalar, Z * Scalar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–405

```
404 Возвращает FVector3i(X * Scalar, Y * Scalar, Z * Scalar)
```

<a id="sym-1436661"></a>

## UE::Geometry::FVector3i::operator *

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 407 · function

```
FVector3i UE::Geometry::FVector3i::operator *(const FVector3i & V2) const
```

Возвращает результат FVector3i с аргументами X * V2.X, Y * V2.Y, Z * V2.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–410

```
409 Возвращает FVector3i(X * V2.X, Y * V2.Y, Z * V2.Z)
```

<a id="sym-1436662"></a>

## UE::Geometry::FVector3i::operator /

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 412 · function

```
FVector3i UE::Geometry::FVector3i::operator /(const int32 & Scalar) const
```

Возвращает результат FVector3i с аргументами X / Scalar, Y / Scalar, Z / Scalar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–415

```
414 Возвращает FVector3i(X / Scalar, Y / Scalar, Z / Scalar)
```

<a id="sym-1436663"></a>

## UE::Geometry::FVector3i::operator /

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 417 · function

```
FVector3i UE::Geometry::FVector3i::operator /(const FVector3i & V2) const
```

Возвращает результат FVector3i с аргументами X / V2.X, Y / V2.Y, Z / V2.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–420

```
419 Возвращает FVector3i(X / V2.X, Y / V2.Y, Z / V2.Z)
```

<a id="sym-1436664"></a>

## UE::Geometry::FVector3i::operator +=

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 422 · function

```
FVector3i & UE::Geometry::FVector3i::operator +=(const FVector3i & V2)
```

Границы Ctags · строки 422–428

```
424 Обновляет X операцией += с V2.X
425 Обновляет Y операцией += с V2.Y
426 Обновляет Z операцией += с V2.Z
427 Возвращает *this
```

<a id="sym-1436665"></a>

## UE::Geometry::FVector3i::operator -=

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 430 · function

```
FVector3i & UE::Geometry::FVector3i::operator -=(const FVector3i & V2)
```

Границы Ctags · строки 430–436

```
432 Обновляет X операцией -= с V2.X
433 Обновляет Y операцией -= с V2.Y
434 Обновляет Z операцией -= с V2.Z
435 Возвращает *this
```

<a id="sym-1436666"></a>

## UE::Geometry::FVector3i::operator *=

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 438 · function

```
FVector3i & UE::Geometry::FVector3i::operator *=(const int32 & Scalar)
```

Границы Ctags · строки 438–444

```
440 Обновляет X операцией *= с Scalar
441 Обновляет Y операцией *= с Scalar
442 Обновляет Z операцией *= с Scalar
443 Возвращает *this
```

<a id="sym-1436667"></a>

## UE::Geometry::FVector3i::operator /=

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 446 · function

```
FVector3i & UE::Geometry::FVector3i::operator /=(const int32 & Scalar)
```

Границы Ctags · строки 446–452

```
448 Обновляет X операцией /= с Scalar
449 Обновляет Y операцией /= с Scalar
450 Обновляет Z операцией /= с Scalar
451 Возвращает *this
```

<a id="sym-1436668"></a>

## UE::Geometry::FVector3i::Dot

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 454 · function

```
int32 UE::Geometry::FVector3i::Dot(const FVector3i & V2) const
```

AST · строки 454–457

```
456 Возвращает X * V2.X + Y * V2.Y + Z * V2.Z
```

<a id="sym-1436669"></a>

## UE::Geometry::FVector3i::operator ==

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 459 · function

```
bool UE::Geometry::FVector3i::operator ==(const FVector3i & Other) const
```

AST · строки 459–462

```
461 Возвращает X == Other.X && Y == Other.Y && Z == Other.Z
```

<a id="sym-1436670"></a>

## UE::Geometry::FVector3i::operator !=

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 464 · function

```
bool UE::Geometry::FVector3i::operator !=(const FVector3i & Other) const
```

AST · строки 464–467

```
466 Возвращает X != Other.X || Y != Other.Y || Z != Other.Z
```

<a id="sym-1436671"></a>

## UE::Geometry::FVector3i::operator <

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 469 · function

```
bool UE::Geometry::FVector3i::operator <(const FVector3i & Other) const
```

AST · строки 469–475

```
471 Если ( X != Other.X )
471   Возвращает X < Other.X
472 Иначе
472   Если (Y != Other.Y)
472     Возвращает Y < Other.Y
473   Иначе
473     Если (Z != Other.Z)
473       Возвращает Z < Other.Z
474     Иначе
474       Возвращает false
```

<a id="sym-1436672"></a>

## UE::Geometry::operator *

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 479 · function

```
FVector3i UE::Geometry::operator *(int32 Scalar,const FVector3i & V)
```

Возвращает результат FVector3i с аргументами Scalar * V.X, Scalar * V.Y, Scalar * V.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–482

```
481 Возвращает FVector3i(Scalar * V.X, Scalar * V.Y, Scalar * V.Z)
```

<a id="sym-1436673"></a>

## UE::Geometry::Min

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 485 · function

```
FVector3i UE::Geometry::Min(const FVector3i & V0,const FVector3i & V1)
```

AST · строки 485–490

```
487 Возвращает FVector3i(TMathUtil<int32>::Min(V0.X, V1.X), TMathUtil<int32>::Min(V0.Y, V1.Y), TMathUtil<int32>::Min(V0.Z, V1.Z))
```

<a id="sym-1436674"></a>

## UE::Geometry::Max

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 492 · function

```
FVector3i UE::Geometry::Max(const FVector3i & V0,const FVector3i & V1)
```

AST · строки 492–497

```
494 Возвращает FVector3i(TMathUtil<int32>::Max(V0.X, V1.X), TMathUtil<int32>::Max(V0.Y, V1.Y), TMathUtil<int32>::Max(V0.Z, V1.Z))
```

<a id="sym-1436675"></a>

## UE::Geometry::operator <<

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 501 · function

```
std::ostream & UE::Geometry::operator <<(std::ostream & os,const FVector3i & Vec)
```

Границы Ctags · строки 501–505

```
503 Операция — os << Vec.X << " " << Vec.Y << " " << Vec.Z
504 Возвращает os
```

<a id="sym-1436676"></a>

## UE::Geometry::GetTypeHash

Source/Runtime/GeometryCore/Public/IntVectorTypes.h, строка 507 · function

```
uint32 UE::Geometry::GetTypeHash(const FVector3i & Vector)
```

AST · строки 507–510

```
509 Возвращает FCrc::MemCrc_DEPRECATED(&Vector, sizeof(FVector3i))
```

<a id="sym-1436677"></a>

## UE::Geometry::IsInside

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 37 · prototype

```
bool UE::Geometry::IsInside(const TSphere3<RealType> & OuterSphere,const TSphere3<RealType> & InnerSphere)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433594)

Комментарий исходника

```
@return true if InnerSphere is fully contained within OuterSphere
```

<a id="sym-1436678"></a>

## UE::Geometry::IsInside

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 41 · prototype

```
bool UE::Geometry::IsInside(const TSphere3<RealType> & OuterSphere,const TCapsule3<RealType> & InnerCapsule)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433595)

Комментарий исходника

```
@return true if InnerCapsule is fully contained within OuterSphere
```

<a id="sym-1436679"></a>

## UE::Geometry::IsInside

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 45 · prototype

```
bool UE::Geometry::IsInside(const TSphere3<RealType> & OuterSphere,const TOrientedBox3<RealType> & InnerBox)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433596)

Комментарий исходника

```
@return true if InnerBox is fully contained within OuterSphere
```

<a id="sym-1436680"></a>

## UE::Geometry::IsInside

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 49 · function

```
bool UE::Geometry::IsInside(const TSphere3<RealType> & OuterSphere,EnumerablePointsType EnumerablePts)
```

AST · строки 49–59

```
51 Перебор — for (TVector<RealType> Point : EnumerablePts)
53   Если (OuterSphere.Contains(Point) == false)
55     Возвращает false
58 Возвращает true
```

<a id="sym-1436681"></a>

## UE::Geometry::IsInside

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 63 · function

```
bool UE::Geometry::IsInside(const TSphere3<RealType> & OuterSphere,const TTriLinearGridInterpolant<GridType> & InnerGrid)
```

AST · строки 63–66

```
65 Возвращает IsInside(OuterSphere, TOrientedBox3<RealType>(InnerGrid.Bounds()))
```

<a id="sym-1436682"></a>

## UE::Geometry::IsInside

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 76 · prototype

```
bool UE::Geometry::IsInside(const TCapsule3<RealType> & OuterCapsule,const TCapsule3<RealType> & InnerCapsule)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433599)

Комментарий исходника

```
@return true if InnerCapsule is fully contained within OuterCapsule
```

<a id="sym-1436683"></a>

## UE::Geometry::IsInside

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 80 · prototype

```
bool UE::Geometry::IsInside(const TCapsule3<RealType> & OuterCapsule,const TSphere3<RealType> & InnerSphere)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433598)

Комментарий исходника

```
@return true if InnerSphere is fully contained within OuterCapsule
```

<a id="sym-1436684"></a>

## UE::Geometry::IsInside

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 84 · prototype

```
bool UE::Geometry::IsInside(const TCapsule3<RealType> & OuterCapsule,const TOrientedBox3<RealType> & InnerBox)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433600)

Комментарий исходника

```
@return true if InnerBox is fully contained within OuterCapsule
```

<a id="sym-1436685"></a>

## UE::Geometry::IsInside

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 88 · function

```
bool UE::Geometry::IsInside(const TCapsule3<RealType> & OuterCapsule,EnumerablePointsType EnumerablePts)
```

AST · строки 88–98

```
90 Перебор — for (TVector<RealType> Point : EnumerablePts)
92   Если (OuterCapsule.Contains(Point) == false)
94     Возвращает false
97 Возвращает true
```

<a id="sym-1436686"></a>

## UE::Geometry::IsInside

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 102 · function

```
bool UE::Geometry::IsInside(const TCapsule3<RealType> & OuterCapsule,const TTriLinearGridInterpolant<GridType> & InnerGrid)
```

AST · строки 102–105

```
104 Возвращает IsInside(OuterCapsule, TOrientedBox3<RealType>(InnerGrid.Bounds()))
```

<a id="sym-1436687"></a>

## UE::Geometry::IsInside

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 115 · prototype

```
bool UE::Geometry::IsInside(const TOrientedBox3<RealType> & OuterBox,const TOrientedBox3<RealType> & InnerBox)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433602)

Комментарий исходника

```
@return true if InnerBox is fully contained within OuterBox
```

<a id="sym-1436688"></a>

## UE::Geometry::IsInside

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 119 · prototype

```
bool UE::Geometry::IsInside(const TOrientedBox3<RealType> & OuterBox,const TSphere3<RealType> & InnerSphere)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433603)

Комментарий исходника

```
@return true if InnerSphere is fully contained within OuterBox
```

<a id="sym-1436689"></a>

## UE::Geometry::IsInside

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 123 · prototype

```
bool UE::Geometry::IsInside(const TOrientedBox3<RealType> & OuterBox,const TCapsule3<RealType> & InnerCapsule)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433604)

Комментарий исходника

```
@return true if InnerCapsule is fully contained within OuterBox
```

<a id="sym-1436690"></a>

## UE::Geometry::IsInside

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 127 · function

```
bool UE::Geometry::IsInside(const TOrientedBox3<RealType> & OuterBox,EnumerablePointsType EnumerablePts)
```

AST · строки 127–137

```
129 Перебор — for (TVector<RealType> Point : EnumerablePts)
131   Если (OuterBox.Contains(Point) == false)
133     Возвращает false
136 Возвращает true
```

<a id="sym-1436691"></a>

## UE::Geometry::IsInside

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 141 · function

```
bool UE::Geometry::IsInside(const TOrientedBox3<RealType> & OuterBox,const TTriLinearGridInterpolant<GridType> & InnerGrid)
```

AST · строки 141–144

```
143 Возвращает IsInside(OuterBox, TOrientedBox3<RealType>(InnerGrid.Bounds()))
```

<a id="sym-1436692"></a>

## UE::Geometry::IsInsideHull

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 157 · prototype

```
bool UE::Geometry::IsInsideHull(TArrayView<THalfspace3<RealType>> Halfspaces,const TSphere3<RealType> & InnerSphere)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436703)

Комментарий исходника

```
Test if the convex volume defined by a set of Halfspaces contains InnerSphere. 
Each Halfspace normal should point "outwards", ie it defines the outer halfspace that is not inside the Convex Volume.
@return false if InnerSphere intersects any of the Halfspaces
```

<a id="sym-1436693"></a>

## UE::Geometry::IsInsideHull

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 165 · prototype

```
bool UE::Geometry::IsInsideHull(TArrayView<THalfspace3<RealType>> Halfspaces,const TCapsule3<RealType> & InnerCapsule)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436704)

Комментарий исходника

```
Test if the convex volume defined by a set of Halfspaces contains InnerCapsule. 
Each Halfspace normal should point "outwards", ie it defines the outer halfspace that is not inside the Convex Volume.
@return false if InnerCapsule intersects any of the Halfspaces
```

<a id="sym-1436694"></a>

## UE::Geometry::IsInsideHull

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 173 · prototype

```
bool UE::Geometry::IsInsideHull(TArrayView<THalfspace3<RealType>> Halfspaces,const TOrientedBox3<RealType> & InnerBox)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436705)

Комментарий исходника

```
Test if the convex volume defined by a set of Halfspaces contains InnerBox. 
Each Halfspace normal should point "outwards", ie it defines the outer halfspace that is not inside the Convex Volume.
@return false if InnerBox intersects any of the Halfspaces
```

<a id="sym-1436695"></a>

## UE::Geometry::IsInsideHull

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 181 · prototype

```
bool UE::Geometry::IsInsideHull(TArrayView<THalfspace3<RealType>> Halfspaces,EnumerablePointsType EnumerablePts)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436706)

Комментарий исходника

```
Test if the convex volume defined by a set of Halfspaces contains InnerSphere. 
Each Halfspace normal should point "outwards", ie it defines the outer halfspace that is not inside the Convex Volume.
@return false any of the Halfspaces contain any of the Points
```

<a id="sym-1436696"></a>

## UE::Geometry::IsInsideHull

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 184 · function

```
bool UE::Geometry::IsInsideHull(TArrayView<THalfspace3<RealType>> Halfspaces,const TTriLinearGridInterpolant<GridType> & InnerGrid)
```

AST · строки 184–187

```
186 Возвращает IsInsideHull(Halfspaces, TOrientedBox3<RealType>(InnerGrid.Bounds()))
```

<a id="sym-1436697"></a>

## UE::Geometry::IsInside

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 198 · prototype

```
bool UE::Geometry::IsInside(const TTriLinearGridInterpolant<GridType> & OuterGrid,const TTransform<RealType> & OuterGridTransform,const TSphere3<RealType> & InnerSphere)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436708)

Комментарий исходника

```
Test if the axis-aligned bounding box of InnerSphere is completely inside the negative region of the signed distance field discretized on OuterGrid
```

<a id="sym-1436698"></a>

## UE::Geometry::IsInside

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 204 · prototype

```
bool UE::Geometry::IsInside(const TTriLinearGridInterpolant<GridType> & OuterGrid,const TTransform<RealType> & OuterGridTransform,const TCapsule3<RealType> & InnerCapsule)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436710)

Комментарий исходника

```
Test if the axis-aligned bounding box of InnerCapsule is completely inside the negative region of the signed distance field discretized on OuterGrid
```

<a id="sym-1436699"></a>

## UE::Geometry::IsInside

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 210 · prototype

```
bool UE::Geometry::IsInside(const TTriLinearGridInterpolant<GridType> & OuterGrid,const TTransform<RealType> & OuterGridTransform,const TOrientedBox3<RealType> & InnerBox)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436712)

Комментарий исходника

```
Test if the axis-aligned bounding box of InnerBox is completely inside the negative region of the signed distance field discretized on OuterGrid
```

<a id="sym-1436700"></a>

## UE::Geometry::IsInside

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 216 · prototype

```
bool UE::Geometry::IsInside(const TTriLinearGridInterpolant<GridType> & OuterGrid,const TTransform<RealType> & OuterGridTransform,EnumerablePointsType EnumerablePts)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436714)

Комментарий исходника

```
Test if all enumerable points are inside the negative region of the signed distance field discretized on OuterGrid
```

<a id="sym-1436701"></a>

## UE::Geometry::IsInside

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 222 · function

```
bool UE::Geometry::IsInside(const TTriLinearGridInterpolant<GridType1> & OuterGrid,const TTransform<RealType> & OuterGridTransform,const TTriLinearGridInterpolant<GridType2> & InnerGrid,const TTransform<RealType> & InnerGridTransform)
```

AST · строки 222–226

```
225 Возвращает IsInside(OuterGrid, OuterGridTransform * InnerGridTransform.Inverse(), TOrientedBox3<RealType>(InnerGrid.Bounds()))
```

<a id="sym-1436702"></a>

## UE::Geometry::DoesCylinderContainPoint

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 235 · prototype

```
bool UE::Geometry::DoesCylinderContainPoint(const TVector<RealType> & CylinderCenter,const TVector<RealType> & NormalizedCylinderAxis,RealType CylinderRadius,RealType CylindeHeight,const TVector<RealType> & QueryPoint)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433605)

Комментарий исходника

```
Test if QueryPoint is inside (or on) the given cylinder.
```

<a id="sym-1436703"></a>

## UE::Geometry::IsInsideHull

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 243 · function

```
bool UE::Geometry::IsInsideHull(TArrayView<THalfspace3<RealType>> Halfspaces,const TSphere3<RealType> & InnerSphere)
```

Границы Ctags · строки 243–253

```
245 Перебор — for (const THalfspace3<RealType>& Halfspace : Halfspaces)
247   Если (UE::Geometry::TestIntersection(Halfspace, InnerSphere))
249     Возвращает false
252 Возвращает true
```

<a id="sym-1436704"></a>

## UE::Geometry::IsInsideHull

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 257 · function

```
bool UE::Geometry::IsInsideHull(TArrayView<THalfspace3<RealType>> Halfspaces,const TCapsule3<RealType> & InnerCapsule)
```

Границы Ctags · строки 257–267

```
259 Перебор — for (const THalfspace3<RealType>& Halfspace : Halfspaces)
261   Если (UE::Geometry::TestIntersection(Halfspace, InnerCapsule))
263     Возвращает false
266 Возвращает true
```

<a id="sym-1436705"></a>

## UE::Geometry::IsInsideHull

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 271 · function

```
bool UE::Geometry::IsInsideHull(TArrayView<THalfspace3<RealType>> Halfspaces,const TOrientedBox3<RealType> & InnerBox)
```

Границы Ctags · строки 271–281

```
273 Перебор — for (const THalfspace3<RealType>& Halfspace : Halfspaces)
275   Если (UE::Geometry::TestIntersection(Halfspace, InnerBox))
277     Возвращает false
280 Возвращает true
```

<a id="sym-1436706"></a>

## UE::Geometry::IsInsideHull

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 285 · function

```
bool UE::Geometry::IsInsideHull(TArrayView<THalfspace3<RealType>> Halfspaces,EnumerablePointsType EnumerablePts)
```

Границы Ctags · строки 285–298

```
287 Перебор — for (const THalfspace3<RealType>& Halfspace : Halfspaces)
289   Перебор — for (TVector<RealType> Point : EnumerablePts)
291     Если (Halfspace.Contains(Point))
293       Возвращает false
297 Возвращает true
```

<a id="sym-1436707"></a>

## UE::Geometry::IsInside

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 315 · function

```
bool UE::Geometry::IsInside(const TTriLinearGridInterpolant<GridType> & OuterGrid,const UE::Geometry::TAxisAlignedBox3<RealType> & InnerAABB)
```

AST · строки 315–347

```
317 Объявляет — const FVector3i MinCell = OuterGrid.Cell(InnerAABB.Min);
318 Объявляет — FVector3i MaxCell = OuterGrid.Cell(InnerAABB.Max);
320 Цикл — for (int32 Dim = 0; Dim < 3; ++Dim)
322   Если (MinCell[Dim] < 0 || MaxCell[Dim] >= OuterGrid.Dimensions[Dim])
324     Возвращает false
328 Обновляет MaxCell операцией += с FVector3i(1, 1, 1)
330 Цикл — for (int I = MinCell[0]; I < MaxCell[0]; ++I)
332   Цикл — for (int J = MinCell[1]; J < MaxCell[1]; ++J)
334     Цикл — for (int K = MinCell[2]; K < MaxCell[2]; ++K)
336       Объявляет — RealType GridCellValue = OuterGrid.Grid->GetValue(I, J, K);
338       Если (GridCellValue >= 0)
340         Возвращает false
346 Возвращает true
```

<a id="sym-1436708"></a>

## UE::Geometry::IsInside

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 350 · function

```
bool UE::Geometry::IsInside(const TTriLinearGridInterpolant<GridType> & OuterGrid,const TTransform<RealType> & OuterGridTransform,const TSphere3<RealType> & InnerSphere)
```

AST · строки 350–361

```
352 Объявляет — const TAxisAlignedBox3<RealType> InnerAABB(InnerSphere.Center - InnerSphere.Radius * TVector<RealType>::OneVector, InnerSphere.Center + InnerSphere.Radius * TVector<RealType>::OneVector);
355 Объявляет — const TAxisAlignedBox3<RealType> GridSpaceInnerAABB(InnerAABB, [&OuterGridTransform](const TVector<RealType>& Corner) { return OuterGridTransform.InverseTransformPosition(Corner); });
360 Возвращает IsInside(OuterGrid, GridSpaceInnerAABB)
```

<a id="sym-1436709"></a>

## UE::Geometry::IsInside::__anon1b9e79f70102

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 356 · function

```
UE::Geometry::IsInside::__anon1b9e79f70102(const TVector<RealType>& Corner)
```

Лямбда AST · строки 356–358

```
355 Захват лямбды — [&OuterGridTransform]
357 Возвращает OuterGridTransform.InverseTransformPosition(Corner)
```

<a id="sym-1436710"></a>

## UE::Geometry::IsInside

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 364 · function

```
bool UE::Geometry::IsInside(const TTriLinearGridInterpolant<GridType> & OuterGrid,const TTransform<RealType> & OuterGridTransform,const TCapsule3<RealType> & InnerCapsule)
```

AST · строки 364–372

```
366 Объявляет — const TAxisAlignedBox3<RealType> GridSpaceInnerAABB(InnerCapsule.GetBounds(), [&OuterGridTransform](const TVector<RealType>& Corner) { return OuterGridTransform.InverseTransformPosition(Corner); });
371 Возвращает IsInside(OuterGrid, GridSpaceInnerAABB)
```

<a id="sym-1436711"></a>

## UE::Geometry::IsInside::__anon1b9e79f70202

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 367 · function

```
UE::Geometry::IsInside::__anon1b9e79f70202(const TVector<RealType>& Corner)
```

Лямбда AST · строки 367–369

```
366 Захват лямбды — [&OuterGridTransform]
368 Возвращает OuterGridTransform.InverseTransformPosition(Corner)
```

<a id="sym-1436712"></a>

## UE::Geometry::IsInside

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 375 · function

```
bool UE::Geometry::IsInside(const TTriLinearGridInterpolant<GridType> & OuterGrid,const TTransform<RealType> & OuterGridTransform,const TOrientedBox3<RealType> & InnerBox)
```

AST · строки 375–384

```
377 Объявляет — TAxisAlignedBox3<RealType> GridSpaceInnerAABB;
378 Вызывает InnerBox.EnumerateCorners([&OuterGridTransform, &GridSpaceInnerAABB](const FVector3d& CornerPt) { GridSpaceInnerAABB.Contain(OuterGridTransform.InverseTransformPosition(CornerPt)); })
383 Возвращает IsInside(OuterGrid, GridSpaceInnerAABB)
```

<a id="sym-1436713"></a>

## UE::Geometry::IsInside::__anon1b9e79f70302

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 379 · function

```
UE::Geometry::IsInside::__anon1b9e79f70302(const FVector3d& CornerPt)
```

Лямбда AST · строки 379–381

```
378 Захват лямбды — [&OuterGridTransform, &GridSpaceInnerAABB]
380 Вызывает GridSpaceInnerAABB.Contain(OuterGridTransform.InverseTransformPosition(CornerPt))
```

<a id="sym-1436714"></a>

## UE::Geometry::IsInside

Source/Runtime/GeometryCore/Public/Intersection/ContainmentQueries3.h, строка 387 · function

```
bool UE::Geometry::IsInside(const TTriLinearGridInterpolant<GridType> & OuterGrid,const TTransform<RealType> & OuterGridTransform,EnumerablePointsType EnumerablePts)
```

AST · строки 387–396

```
389 Объявляет — TAxisAlignedBox3<RealType> GridSpaceInnerAABB;
390 Перебор — for (TVector<RealType> Point : EnumerablePts)
392   Вызывает GridSpaceInnerAABB.Contain(OuterGridTransform.InverseTransformPosition(Point))
395 Возвращает IsInside(OuterGrid, GridSpaceInnerAABB)
```

<a id="sym-1436715"></a>

## UE::Geometry::TExactIntrTriangle3Triangle3::TExactIntrTriangle3Triangle3

Source/Runtime/GeometryCore/Public/Intersection/ExactIntrTriangle3Triangle3.h, строка 24 · prototype

```
UE::Geometry::TExactIntrTriangle3Triangle3::TExactIntrTriangle3Triangle3()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1436716"></a>

## UE::Geometry::TExactIntrTriangle3Triangle3::TExactIntrTriangle3Triangle3

Source/Runtime/GeometryCore/Public/Intersection/ExactIntrTriangle3Triangle3.h, строка 25 · function

```
UE::Geometry::TExactIntrTriangle3Triangle3::TExactIntrTriangle3Triangle3(TTriangle3<Real> Triangle0,TTriangle3<Real> Triangle1)
```

AST · строки 25–26

```
25 Инициализирует — : Triangle0(Triangle0), Triangle1(Triangle1)
26 Пустое тело функции.
```

<a id="sym-1436717"></a>

## UE::Geometry::TExactIntrTriangle3Triangle3::Test

Source/Runtime/GeometryCore/Public/Intersection/ExactIntrTriangle3Triangle3.h, строка 28 · function

```
bool UE::Geometry::TExactIntrTriangle3Triangle3::Test(bool & bWasCoplanar)
```

Возвращает результат TestWithoutCoplanar с аргументами Triangle0, Triangle1, bWasCoplanar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает TestWithoutCoplanar(Triangle0, Triangle1, bWasCoplanar)
```

<a id="sym-1436718"></a>

## UE::Geometry::TExactIntrTriangle3Triangle3::FindWithoutCoplanar

Source/Runtime/GeometryCore/Public/Intersection/ExactIntrTriangle3Triangle3.h, строка 33 · function

```
bool UE::Geometry::TExactIntrTriangle3Triangle3::FindWithoutCoplanar(const TTriangle3<Real> & Triangle0,const TTriangle3<Real> & Triangle1,TVector<Real> & OutSegA,TVector<Real> & OutSegB,bool & bWasCoplanar)
```

AST · строки 33–36

```
35 Возвращает FindOrTestWithoutCoplanar<true>(Triangle0, Triangle1, OutSegA, OutSegB, bWasCoplanar)
```

<a id="sym-1436719"></a>

## UE::Geometry::TExactIntrTriangle3Triangle3::TestWithoutCoplanar

Source/Runtime/GeometryCore/Public/Intersection/ExactIntrTriangle3Triangle3.h, строка 38 · function

```
bool UE::Geometry::TExactIntrTriangle3Triangle3::TestWithoutCoplanar(const TTriangle3<Real> & Triangle0,const TTriangle3<Real> & Triangle1,bool & bWasCoplanar)
```

AST · строки 38–42

```
40 Объявляет — TVector<Real> Unused_SegA, Unused_SegB;
41 Возвращает FindOrTestWithoutCoplanar<false>(Triangle0, Triangle1, Unused_SegA, Unused_SegB, bWasCoplanar)
```

<a id="sym-1436720"></a>

## UE::Geometry::TExactIntrTriangle3Triangle3::FindOrTestWithoutCoplanar

Source/Runtime/GeometryCore/Public/Intersection/ExactIntrTriangle3Triangle3.h, строка 48 · function

```
bool UE::Geometry::TExactIntrTriangle3Triangle3::FindOrTestWithoutCoplanar(const TTriangle3<Real> & Triangle0,const TTriangle3<Real> & Triangle1,TVector<Real> & OutSegA,TVector<Real> & OutSegB,bool & bWasCoplanar)
```

AST · строки 48–205

```
50 Записывает в bWasCoplanar значение false
58 Объявляет — const TTriangle3<Real>* Tris[2]{ &Triangle0, &Triangle1 };
60 Объявляет — int32 SignCounts[2][3]{ {0,0,0},{0,0,0} };
62 Объявляет — int32 SignSubIdx[2][3]{ {-1,-1,-1},{-1,-1,-1} };
63 Цикл — for (int32 TriIdx = 0; TriIdx < 2; ++TriIdx)
65   Объявляет — const TTriangle3<Real>& CurTri = *Tris[TriIdx];
66   Объявляет — const TTriangle3<Real>& OtherTri = *Tris[1 - TriIdx];
68   Цикл — for (int32 SubIdx = 0; SubIdx < 3; ++SubIdx)
70     Объявляет — Real VertSide = ExactPredicates::Orient3<Real>(OtherTri.V[0], OtherTri.V[1], OtherTri.V[2], CurTri.V[SubIdx]);
71     Объявляет — int32 Sign = TMathUtil<Real>::SignAsInt(VertSide);
72     Операция — SignCounts[TriIdx][Sign + 1]++
73     Записывает в SignSubIdx[TriIdx][Sign + 1] значение SubIdx
75   Если (SignCounts[TriIdx][0] == 3 || SignCounts[TriIdx][2] == 3)
77     Возвращает false
79   Если (SignCounts[TriIdx][1] == 3)
81     Записывает в bWasCoplanar значение true
82     Возвращает false
88 Объявляет — int32 IdxMap[2][3];
89 Объявляет — int32 TrySignIdx[3]{ 2,0,1 };
90 Объявляет — bool OtherTriNeedsOrientationFlip[2]{ false,false };
91 Цикл — for (int32 TriIdx = 0; TriIdx < 2; ++TriIdx)
93   Цикл — for (int32 Idx = 0; Idx < 3; ++Idx)
95     Объявляет — int32 SignIdx = TrySignIdx[Idx];
96     Если (SignCounts[TriIdx][SignIdx] == 1)
98       Объявляет — int32 OffsideIdx = SignSubIdx[TriIdx][SignIdx];
99       Записывает в IdxMap[TriIdx][0] значение OffsideIdx
100       Записывает в IdxMap[TriIdx][1] значение (OffsideIdx + 1) % 3
101       Записывает в IdxMap[TriIdx][2] значение (OffsideIdx + 2) % 3
104       Записывает в OtherTriNeedsOrientationFlip[TriIdx] значение SignIdx == 0 || (SignIdx == 1 && SignCounts[TriIdx][2] == 2)
105       Выходит из ближайшего цикла или switch — break;
109 Цикл — for (int32 TriIdx = 0; TriIdx < 2; ++TriIdx)
111   Если (OtherTriNeedsOrientationFlip[TriIdx])
113     Вызывает Swap(IdxMap[1 - TriIdx][1], IdxMap[1 - TriIdx][2])
118 Объявляет — const TVector<Real>& P1 = Tris[0]->V[IdxMap[0][0]];
119 Объявляет — const TVector<Real>& Q1 = Tris[0]->V[IdxMap[0][1]];
120 Объявляет — const TVector<Real>& R1 = Tris[0]->V[IdxMap[0][2]];
122 Объявляет — const TVector<Real>& P2 = Tris[1]->V[IdxMap[1][0]];
123 Объявляет — const TVector<Real>& Q2 = Tris[1]->V[IdxMap[1][1]];
124 Объявляет — const TVector<Real>& R2 = Tris[1]->V[IdxMap[1][2]];
126 Объявляет — auto GetEdgePlaneCrossing = [](const TVector<Real>& A, const TVector<Real>& B, const TVector<Real>& N, const TVector<Real>& O) { Real AToPlane = N.Dot(O - A); Real ABLenInPlaneDir = N.Dot(B - A); // Note: ABLenInPlaneDir should be non-zero because we call this only in non-coplanar cases // However, it could still be zero due to floating point error if the vectors involved are very small ... // in that case for now, we fall back to the edge midpoint if (ABLenInPlaneDir == 0) { return (A + B) * .5; } // Find the edge crossing, with a clamp to ensure it remains at least on the edge in numerically bad (near-coplanar) cases Real FracMoveAlongAB = FMath::Clamp(AToPlane / ABLenInPlaneDir, (Real)0, (Real)1); return A * (1 - FracMoveAlongAB) + B * FracMoveAlongAB; };
142 Если (!bFindSegments)
144   Объявляет — bool bIntersects = ExactPredicates::Orient3<Real>(P1, Q1, P2, Q2) <= 0 && ExactPredicates::Orient3<Real>(P1, R1, R2, P2) <= 0;
147   Возвращает bIntersects
149 Иначе
152   Если (ExactPredicates::Orient3<Real>(P1, Q1, R2, P2) <= 0)
154     Если (ExactPredicates::Orient3<Real>(P1, Q1, Q2, P2) >= 0)
156       Если (ExactPredicates::Orient3<Real>(P1, R1, Q2, P2) < 0)
159         Объявляет — TVector<Real> N1 = VectorUtil::NormalDirection(P1, Q1, R1);
160         Объявляет — TVector<Real> N2 = VectorUtil::NormalDirection(P2, Q2, R2);
161         Записывает в OutSegA значение GetEdgePlaneCrossing(P2, Q2, N1, P1)
162         Записывает в OutSegB значение GetEdgePlaneCrossing(P1, Q1, N2, P2)
164       Иначе
167         Объявляет — TVector<Real> N2 = VectorUtil::NormalDirection(P2, Q2, R2);
168         Записывает в OutSegA значение GetEdgePlaneCrossing(P1, R1, N2, P2)
169         Записывает в OutSegB значение GetEdgePlaneCrossing(P1, Q1, N2, P2)
172     Иначе
174       Возвращает false
177   Иначе
179     Если (ExactPredicates::Orient3<Real>(P1, R1, R2, P2) <= 0)
181       Если (ExactPredicates::Orient3<Real>(P1, R1, Q2, P2) <= 0)
184         Объявляет — TVector<Real> N1 = VectorUtil::NormalDirection(P1, Q1, R1);
185         Записывает в OutSegA значение GetEdgePlaneCrossing(P2, Q2, N1, P1)
186         Записывает в OutSegB значение GetEdgePlaneCrossing(P2, R2, N1, P1)
188       Иначе
191         Объявляет — TVector<Real> N1 = VectorUtil::NormalDirection(P1, Q1, R1);
192         Объявляет — TVector<Real> N2 = VectorUtil::NormalDirection(P2, Q2, R2);
193         Записывает в OutSegA значение GetEdgePlaneCrossing(P1, R1, N2, P2)
194         Записывает в OutSegB значение GetEdgePlaneCrossing(P2, R2, N1, P1)
197     Иначе
199       Возвращает false
203   Возвращает true
```

<a id="sym-1436721"></a>

## UE::Geometry::TExactIntrTriangle3Triangle3::FindOrTestWithoutCoplanar::__anon403e59ca0102

Source/Runtime/GeometryCore/Public/Intersection/ExactIntrTriangle3Triangle3.h, строка 127 · function

```
UE::Geometry::TExactIntrTriangle3Triangle3::FindOrTestWithoutCoplanar::__anon403e59ca0102(const TVector<Real>& A, const TVector<Real>& B, const TVector<Real>& N, const TVector<Real>& O)
```

Лямбда AST · строки 127–140

```
126 Захват лямбды — []
128 Объявляет — Real AToPlane = N.Dot(O - A);
129 Объявляет — Real ABLenInPlaneDir = N.Dot(B - A);
133 Если (ABLenInPlaneDir == 0)
135   Возвращает (A + B) * .5
138 Объявляет — Real FracMoveAlongAB = FMath::Clamp(AToPlane / ABLenInPlaneDir, (Real)0, (Real)1);
139 Возвращает A * (1 - FracMoveAlongAB) + B * FracMoveAlongAB
```

<a id="sym-1436722"></a>

## UE::Geometry::TestIntersection

Source/Runtime/GeometryCore/Public/Intersection/IntersectionQueries2.h, строка 18 · prototype

```
bool UE::Geometry::TestIntersection(const TSegment2<Real> & Segment,const TAxisAlignedBox2<Real> & Box)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433606)

Комментарий исходника

```
Return true if Segment and Box intersect and false otherwise
```

<a id="sym-1436723"></a>

## UE::Geometry::DoesTriangleIntersectCircle2D

Source/Runtime/GeometryCore/Public/Intersection/IntersectionQueries2.h, строка 21 · prototype

```
bool UE::Geometry::DoesTriangleIntersectCircle2D(const TVector2<Real> & A,const TVector2<Real> & B,const TVector2<Real> & C,const TVector2<Real> & Center,double RadiusSquared)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433607)

<a id="sym-1436724"></a>

## UE::Geometry::TestIntersection

Source/Runtime/GeometryCore/Public/Intersection/IntersectionQueries3.h, строка 26 · prototype

```
bool UE::Geometry::TestIntersection(const THalfspace3<RealType> & Halfspace,const TSphere3<RealType> & Sphere)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433608)

Комментарий исходника

```
@return true if Halfspace and Sphere intersect
```

<a id="sym-1436725"></a>

## UE::Geometry::TestIntersection

Source/Runtime/GeometryCore/Public/Intersection/IntersectionQueries3.h, строка 30 · prototype

```
bool UE::Geometry::TestIntersection(const THalfspace3<RealType> & Halfspace,const TCapsule3<RealType> & Capsule)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433609)

Комментарий исходника

```
@return true if Halfspace and Capsule intersect
```

<a id="sym-1436726"></a>

## UE::Geometry::TestIntersection

Source/Runtime/GeometryCore/Public/Intersection/IntersectionQueries3.h, строка 34 · prototype

```
bool UE::Geometry::TestIntersection(const THalfspace3<RealType> & Halfspace,const TOrientedBox3<RealType> & Box)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433610)

Комментарий исходника

```
@return true if Halfspace and Box intersect
```

<a id="sym-1436727"></a>

## IntersectionUtil::RayTriangleTest

Source/Runtime/GeometryCore/Public/Intersection/IntersectionUtil.h, строка 38 · function

```
bool IntersectionUtil::RayTriangleTest(const TVector<RealType> & RayOrigin,const TVector<RealType> & RayDirection,const TVector<RealType> & V0,const TVector<RealType> & V1,const TVector<RealType> & V2)
```

AST · строки 38–95

```
43 Объявляет — TVector<RealType> diff = RayOrigin - V0;
44 Объявляет — TVector<RealType> edge1 = V1 - V0;
45 Объявляет — TVector<RealType> edge2 = V2 - V0;
46 Объявляет — TVector<RealType> normal = edge1.Cross(edge2);
53 Объявляет — RealType DdN = RayDirection.Dot(normal);
54 Объявляет — RealType sign;
55 Если (DdN > TMathUtil<RealType>::ZeroTolerance)
57   Записывает в sign значение 1
59 Иначе
59   Если (DdN < -TMathUtil<RealType>::ZeroTolerance)
61     Записывает в sign значение -1
62     Записывает в DdN значение -DdN
64   Иначе
68     Возвращает false
71 Объявляет — RealType DdQxE2 = sign * RayDirection.Dot(diff.Cross(edge2));
72 Если (DdQxE2 >= 0)
74   Объявляет — RealType DdE1xQ = sign * RayDirection.Dot(edge1.Cross(diff));
75   Если (DdE1xQ >= 0)
77     Если (DdQxE2 + DdE1xQ <= DdN)
80       Объявляет — RealType QdN = -sign * diff.Dot(normal);
81       Если (QdN >= 0)
84         Возвращает true
93 Возвращает false
```

<a id="sym-1436728"></a>

## IntersectionUtil::LineSphereTest

Source/Runtime/GeometryCore/Public/Intersection/IntersectionUtil.h, строка 104 · function

```
bool IntersectionUtil::LineSphereTest(const TVector<RealType> & LineOrigin,const TVector<RealType> & LineDirection,const TVector<RealType> & SphereCenter,RealType SphereRadius)
```

AST · строки 104–125

```
118 Объявляет — TVector<RealType> diff = LineOrigin - SphereCenter;
119 Объявляет — RealType a0 = diff.SquaredLength() - SphereRadius * SphereRadius;
120 Объявляет — RealType a1 = LineDirection.Dot(diff);
123 Объявляет — RealType discr = a1 * a1 - a0;
124 Возвращает (discr >= 0)
```

<a id="sym-1436729"></a>

## IntersectionUtil::LineSphereIntersection

Source/Runtime/GeometryCore/Public/Intersection/IntersectionUtil.h, строка 133 · function

```
bool IntersectionUtil::LineSphereIntersection(const TVector<RealType> & LineOrigin,const TVector<RealType> & LineDirection,const TVector<RealType> & SphereCenter,RealType SphereRadius,FLinearIntersection & ResultOut)
```

AST · строки 133–174

```
147 Объявляет — TVector<RealType> diff = LineOrigin - SphereCenter;
148 Объявляет — RealType a0 = diff.SquaredLength() - SphereRadius * SphereRadius;
149 Объявляет — RealType a1 = LineDirection.Dot(diff);
152 Объявляет — RealType discr = a1 * a1 - a0;
153 Если (discr > 0)
155   Записывает в ResultOut.intersects значение true
156   Записывает в ResultOut.numIntersections значение 2
157   Объявляет — RealType root = FMath::Sqrt(discr);
158   Записывает в ResultOut.parameter.Min значение -a1 - root
159   Записывает в ResultOut.parameter.Max значение -a1 + root
161 Иначе
161   Если (discr < 0)
163     Записывает в ResultOut.intersects значение false
164     Записывает в ResultOut.numIntersections значение 0
166   Иначе
168     Записывает в ResultOut.intersects значение true
169     Записывает в ResultOut.numIntersections значение 1
170     Записывает в ResultOut.parameter.Min значение -a1
171     Записывает в ResultOut.parameter.Max значение -a1
173 Возвращает ResultOut.intersects
```

<a id="sym-1436730"></a>

## IntersectionUtil::LineSphereIntersection

Source/Runtime/GeometryCore/Public/Intersection/IntersectionUtil.h, строка 177 · function

```
FLinearIntersection IntersectionUtil::LineSphereIntersection(const TVector<RealType> & LineOrigin,const TVector<RealType> & LineDirection,const TVector<RealType> & SphereCenter,RealType SphereRadius)
```

AST · строки 177–186

```
183 Объявляет — FLinearIntersection result;
184 Вызывает LineSphereIntersection(LineOrigin, LineDirection, SphereCenter, SphereRadius, result)
185 Возвращает result
```

<a id="sym-1436731"></a>

## IntersectionUtil::RaySphereTest

Source/Runtime/GeometryCore/Public/Intersection/IntersectionUtil.h, строка 194 · function

```
bool IntersectionUtil::RaySphereTest(const TVector<RealType> & RayOrigin,const TVector<RealType> & RayDirection,const TVector<RealType> & SphereCenter,RealType SphereRadius)
```

AST · строки 194–224

```
208 Объявляет — TVector<RealType> diff = RayOrigin - SphereCenter;
209 Объявляет — RealType a0 = diff.SquaredLength() - SphereRadius * SphereRadius;
210 Если (a0 <= 0)
212   Возвращает true
215 Объявляет — RealType a1 = RayDirection.Dot(diff);
216 Если (a1 >= 0)
218   Возвращает false
222 Объявляет — RealType discr = a1 * a1 - a0;
223 Возвращает (discr >= 0)
```

<a id="sym-1436732"></a>

## IntersectionUtil::RaySphereIntersection

Source/Runtime/GeometryCore/Public/Intersection/IntersectionUtil.h, строка 232 · function

```
bool IntersectionUtil::RaySphereIntersection(const TVector<RealType> & RayOrigin,const TVector<RealType> & RayDirection,const TVector<RealType> & SphereCenter,RealType SphereRadius,FLinearIntersection & Result)
```

AST · строки 232–260

```
242 Вызывает LineSphereIntersection(RayOrigin, RayDirection, SphereCenter, SphereRadius, Result)
243 Если (Result.intersects)
248   Если (Result.parameter.Max < 0)
250     Записывает в Result.intersects значение false
251     Записывает в Result.numIntersections значение 0
253   Иначе
253     Если (Result.parameter.Min < 0)
255       Операция — Result.numIntersections--
256       Записывает в Result.parameter.Min значение Result.parameter.Max
259 Возвращает Result.intersects
```

<a id="sym-1436733"></a>

## IntersectionUtil::RaySphereIntersection

Source/Runtime/GeometryCore/Public/Intersection/IntersectionUtil.h, строка 263 · function

```
FLinearIntersection IntersectionUtil::RaySphereIntersection(const TVector<RealType> & RayOrigin,const TVector<RealType> & RayDirection,const TVector<RealType> & SphereCenter,RealType SphereRadius)
```

AST · строки 263–272

```
269 Объявляет — FLinearIntersection result;
270 Вызывает LineSphereIntersection(RayOrigin, RayDirection, SphereCenter, SphereRadius, result)
271 Возвращает result
```

<a id="sym-1436734"></a>

## IntersectionUtil::RayCircleIntersection

Source/Runtime/GeometryCore/Public/Intersection/IntersectionUtil.h, строка 279 · function

```
bool IntersectionUtil::RayCircleIntersection(const TVector<RealType> & RayOrigin,const TVector<RealType> & RayDirection,const TVector<RealType> & CircleCenter,RealType CircleRadius,const TVector<RealType> & CircleNormal,FLinearIntersection & Result)
```

AST · строки 279–323

```
289 Если (FMath::IsNearlyZero(TVector<RealType>::DotProduct(CircleNormal, RayDirection)))
291   Записывает в Result.intersects значение false
292   Записывает в Result.numIntersections значение 0
293   Возвращает false
296 Объявляет — TPlane<RealType> Plane(CircleCenter, CircleNormal);
297 Объявляет — RealType Param = FMath::RayPlaneIntersectionParam(RayOrigin, RayDirection, Plane);
299 Если (Param < 0)
301   Записывает в Result.intersects значение false
302   Записывает в Result.numIntersections значение 0
303   Возвращает false
306 Объявляет — TVector<RealType> HitPoint = RayOrigin + RayDirection * Param;
307 Объявляет — TVector<RealType> Offset = HitPoint - CircleCenter;
308 Объявляет — const RealType CircleRadiusSquared = CircleRadius * CircleRadius;
310 Если (Offset.SizeSquared() <= CircleRadiusSquared)
312   Записывает в Result.intersects значение true
313   Записывает в Result.numIntersections значение 1
314   Записывает в Result.parameter.Min значение Result.parameter.Max = Param
316 Иначе
318   Записывает в Result.intersects значение false
319   Записывает в Result.numIntersections значение 0
322 Возвращает Result.intersects
```

<a id="sym-1436735"></a>

## UE::Geometry::TIntersector1::TIntersector1

Source/Runtime/GeometryCore/Public/Intersection/Intersector1.h, строка 44 · function

```
UE::Geometry::TIntersector1::TIntersector1(RealType u0,RealType u1,RealType v0,RealType v1)
```

AST · строки 44–48

```
44 Инициализирует — : Intersections(0,0), U(u0, u1), V(v0, v1)
46 Вызывает check(u0 <= u1)
47 Вызывает check(v0 <= v1)
```

<a id="sym-1436736"></a>

## UE::Geometry::TIntersector1::TIntersector1

Source/Runtime/GeometryCore/Public/Intersection/Intersector1.h, строка 50 · function

```
UE::Geometry::TIntersector1::TIntersector1(const TInterval1<RealType> & u,const TInterval1<RealType> & v)
```

AST · строки 50–52

```
50 Инициализирует — : Intersections(0, 0), U(u), V(v)
51 Пустое тело функции.
```

<a id="sym-1436737"></a>

## UE::Geometry::TIntersector1::Test

Source/Runtime/GeometryCore/Public/Intersection/Intersector1.h, строка 58 · function

```
bool UE::Geometry::TIntersector1::Test() const
```

AST · строки 58–61

```
60 Возвращает U.Min <= V.Max && U.Max >= V.Min
```

<a id="sym-1436738"></a>

## UE::Geometry::TIntersector1::GetIntersection

Source/Runtime/GeometryCore/Public/Intersection/Intersector1.h, строка 66 · function

```
RealType UE::Geometry::TIntersector1::GetIntersection(int i)
```

AST · строки 66–69

```
68 Возвращает i == 0 ? Intersections.Min : Intersections.Max
```

<a id="sym-1436739"></a>

## UE::Geometry::TIntersector1::Find

Source/Runtime/GeometryCore/Public/Intersection/Intersector1.h, строка 75 · function

```
bool UE::Geometry::TIntersector1::Find()
```

AST · строки 75–108

```
77 Если ((U.Max < V.Min) || (U.Min > V.Max))
79   Записывает в NumIntersections значение 0
81 Иначе
81   Если (U.Max > V.Min)
83     Если (U.Min < V.Max)
85       Записывает в NumIntersections значение 2
86       Записывает в Intersections.Min значение (U.Min < V.Min ? V.Min : U.Min)
87       Записывает в Intersections.Max значение (U.Max > V.Max ? V.Max : U.Max)
88       Если (Intersections.Min == Intersections.Max)
90         Записывает в NumIntersections значение 1
93     Иначе
96       Записывает в NumIntersections значение 1
97       Записывает в Intersections.Min значение U.Min
100   Иначе
103     Записывает в NumIntersections значение 1
104     Записывает в Intersections.Min значение U.Max
107 Возвращает NumIntersections > 0
```

<a id="sym-1436740"></a>

## UE::Geometry::TIntrLine2Line2::TIntrLine2Line2

Source/Runtime/GeometryCore/Public/Intersection/IntrLine2Line2.h, строка 42 · function

```
UE::Geometry::TIntrLine2Line2::TIntrLine2Line2(const TLine2<RealType> & Line1In,const TLine2<RealType> & Line2In)
```

AST · строки 42–45

```
43 Инициализирует — : Line1(Line1In), Line2(Line2In)
44 Пустое тело функции.
```

<a id="sym-1436741"></a>

## UE::Geometry::TIntrLine2Line2::GetLine1

Source/Runtime/GeometryCore/Public/Intersection/IntrLine2Line2.h, строка 48 · function

```
const TLine2<RealType> & UE::Geometry::TIntrLine2Line2::GetLine1() const
```

Границы Ctags · строки 48–51

```
50 Возвращает Line1
```

<a id="sym-1436742"></a>

## UE::Geometry::TIntrLine2Line2::SetLine1

Source/Runtime/GeometryCore/Public/Intersection/IntrLine2Line2.h, строка 53 · function

```
void UE::Geometry::TIntrLine2Line2::SetLine1(const TLine2<RealType> & Value)
```

AST · строки 53–57

```
55 Записывает в Line1 значение Value
56 Записывает в Result значение EIntersectionResult::NotComputed
```

<a id="sym-1436743"></a>

## UE::Geometry::TIntrLine2Line2::GetLine2

Source/Runtime/GeometryCore/Public/Intersection/IntrLine2Line2.h, строка 59 · function

```
const TLine2<RealType> & UE::Geometry::TIntrLine2Line2::GetLine2() const
```

Границы Ctags · строки 59–62

```
61 Возвращает Line2
```

<a id="sym-1436744"></a>

## UE::Geometry::TIntrLine2Line2::SetLine2

Source/Runtime/GeometryCore/Public/Intersection/IntrLine2Line2.h, строка 64 · function

```
void UE::Geometry::TIntrLine2Line2::SetLine2(TLine2<RealType> & Value)
```

AST · строки 64–68

```
66 Записывает в Line2 значение Value
67 Записывает в Result значение EIntersectionResult::NotComputed
```

<a id="sym-1436745"></a>

## UE::Geometry::TIntrLine2Line2::GetDotThreshold

Source/Runtime/GeometryCore/Public/Intersection/IntrLine2Line2.h, строка 71 · function

```
RealType UE::Geometry::TIntrLine2Line2::GetDotThreshold() const
```

AST · строки 71–74

```
73 Возвращает dotThresh
```

<a id="sym-1436746"></a>

## UE::Geometry::TIntrLine2Line2::GetDistThreshold

Source/Runtime/GeometryCore/Public/Intersection/IntrLine2Line2.h, строка 76 · function

```
RealType UE::Geometry::TIntrLine2Line2::GetDistThreshold() const
```

AST · строки 76–79

```
78 Возвращает DistThresh
```

<a id="sym-1436747"></a>

## UE::Geometry::TIntrLine2Line2::SetDotThreshold

Source/Runtime/GeometryCore/Public/Intersection/IntrLine2Line2.h, строка 81 · function

```
void UE::Geometry::TIntrLine2Line2::SetDotThreshold(RealType Value)
```

AST · строки 81–85

```
83 Записывает в dotThresh значение FMath::Max(Value, (RealType)0)
84 Записывает в Result значение EIntersectionResult::NotComputed
```

<a id="sym-1436748"></a>

## UE::Geometry::TIntrLine2Line2::SetDistThreshold

Source/Runtime/GeometryCore/Public/Intersection/IntrLine2Line2.h, строка 87 · function

```
void UE::Geometry::TIntrLine2Line2::SetDistThreshold(RealType Value)
```

AST · строки 87–91

```
89 Записывает в DistThresh значение FMath::Max(Value, (RealType)0)
90 Записывает в Result значение EIntersectionResult::NotComputed
```

<a id="sym-1436749"></a>

## UE::Geometry::TIntrLine2Line2::IsSimpleIntersection

Source/Runtime/GeometryCore/Public/Intersection/IntrLine2Line2.h, строка 94 · function

```
bool UE::Geometry::TIntrLine2Line2::IsSimpleIntersection() const
```

AST · строки 94–97

```
96 Возвращает Result == EIntersectionResult::Intersects && Type == EIntersectionType::Point
```

<a id="sym-1436750"></a>

## UE::Geometry::TIntrLine2Line2::Compute

Source/Runtime/GeometryCore/Public/Intersection/IntrLine2Line2.h, строка 100 · function

```
TIntrLine2Line2 & UE::Geometry::TIntrLine2Line2::Compute()
```

Границы Ctags · строки 100–104

```
102 Вызывает Find()
103 Возвращает *this
```

<a id="sym-1436751"></a>

## UE::Geometry::TIntrLine2Line2::Find

Source/Runtime/GeometryCore/Public/Intersection/IntrLine2Line2.h, строка 107 · function

```
bool UE::Geometry::TIntrLine2Line2::Find()
```

AST · строки 107–146

```
109 Если (Result != EIntersectionResult::NotComputed)
111   Возвращает (Result == EIntersectionResult::Intersects)
116 Если (IsNormalized(Line1.Direction) == false || IsNormalized(Line2.Direction) == false)
118   Записывает в Type значение EIntersectionType::Empty
119   Записывает в Result значение EIntersectionResult::InvalidQuery
120   Возвращает false
123 Объявляет — TVector2<RealType> s = TVector2<RealType>::Zero();
124 Записывает в Type значение Classify(Line1.Origin, Line1.Direction, Line2.Origin, Line2.Direction, dotThresh, DistThresh, s)
127 Если (Type == EIntersectionType::Point)
129   Записывает в Quantity значение 1
130   Записывает в Point значение Line1.Origin + s.X*Line1.Direction
131   Записывает в Segment1Parameter значение s.X
132   Записывает в Segment2Parameter значение s.Y
134 Иначе
134   Если (Type == EIntersectionType::Line)
136     Записывает в Quantity значение TNumericLimits<int32>::Max()
138   Иначе
140     Записывает в Quantity значение 0
143 Записывает в Result значение (Type != EIntersectionType::Empty) ? EIntersectionResult::Intersects : EIntersectionResult::NoIntersection
145 Возвращает (Result == EIntersectionResult::Intersects)
```

<a id="sym-1436752"></a>

## UE::Geometry::TIntrLine2Line2::Classify

Source/Runtime/GeometryCore/Public/Intersection/IntrLine2Line2.h, строка 150 · function

```
EIntersectionType UE::Geometry::TIntrLine2Line2::Classify(const TVector2<RealType> & P0,const TVector2<RealType> & D0,const TVector2<RealType> & P1,const TVector2<RealType> & D1,RealType DotThreshold,RealType DistThreshold,TVector2<RealType> & s)
```

AST · строки 150–189

```
156 Записывает в DotThreshold значение FMath::Max(DotThreshold, (RealType)0)
166 Объявляет — TVector2<RealType> diff = P1 - P0;
167 Объявляет — RealType D0DotPerpD1 = DotPerp(D0, D1);
168 Если (FMath::Abs(D0DotPerpD1) > DotThreshold)
171   Объявляет — RealType invD0DotPerpD1 = 1.0 / D0DotPerpD1;
172   Объявляет — RealType diffDotPerpD0 = DotPerp(diff, D0);
173   Объявляет — RealType diffDotPerpD1 = DotPerp(diff, D1);
174   Записывает в s[0] значение diffDotPerpD1 * invD0DotPerpD1
175   Записывает в s[1] значение diffDotPerpD0 * invD0DotPerpD1
176   Возвращает EIntersectionType::Point
180 Объявляет — RealType diffNDotPerpD1 = DotPerp(diff, D1);
181 Если (FMath::Abs(diffNDotPerpD1) <= DistThreshold)
184   Возвращает EIntersectionType::Line
188 Возвращает EIntersectionType::Empty
```

<a id="sym-1436753"></a>

## UE::Geometry::TIntrLine2Triangle2::GetLine

Source/Runtime/GeometryCore/Public/Intersection/IntrLine2Triangle2.h, строка 44 · function

```
TLine2<Real> UE::Geometry::TIntrLine2Triangle2::GetLine() const
```

AST · строки 44–47

```
46 Возвращает Line
```

<a id="sym-1436754"></a>

## UE::Geometry::TIntrLine2Triangle2::GetTriangle

Source/Runtime/GeometryCore/Public/Intersection/IntrLine2Triangle2.h, строка 48 · function

```
TTriangle2<Real> UE::Geometry::TIntrLine2Triangle2::GetTriangle() const
```

AST · строки 48–51

```
50 Возвращает Triangle
```

<a id="sym-1436755"></a>

## UE::Geometry::TIntrLine2Triangle2::SetLine

Source/Runtime/GeometryCore/Public/Intersection/IntrLine2Triangle2.h, строка 52 · function

```
void UE::Geometry::TIntrLine2Triangle2::SetLine(const TLine2<Real> & LineIn)
```

AST · строки 52–56

```
54 Записывает в Result значение EIntersectionResult::NotComputed
55 Записывает в Line значение LineIn
```

<a id="sym-1436756"></a>

## UE::Geometry::TIntrLine2Triangle2::SetTriangle

Source/Runtime/GeometryCore/Public/Intersection/IntrLine2Triangle2.h, строка 57 · function

```
void UE::Geometry::TIntrLine2Triangle2::SetTriangle(const TTriangle2<Real> & TriangleIn)
```

AST · строки 57–61

```
59 Записывает в Result значение EIntersectionResult::NotComputed
60 Записывает в Triangle значение TriangleIn
```

<a id="sym-1436757"></a>

## UE::Geometry::TIntrLine2Triangle2::IsSimpleIntersection

Source/Runtime/GeometryCore/Public/Intersection/IntrLine2Triangle2.h, строка 63 · function

```
bool UE::Geometry::TIntrLine2Triangle2::IsSimpleIntersection()
```

AST · строки 63–66

```
65 Возвращает Result == EIntersectionResult::Intersects && Type == EIntersectionType::Point
```

<a id="sym-1436758"></a>

## UE::Geometry::TIntrLine2Triangle2::TIntrLine2Triangle2

Source/Runtime/GeometryCore/Public/Intersection/IntrLine2Triangle2.h, строка 68 · function

```
UE::Geometry::TIntrLine2Triangle2::TIntrLine2Triangle2()
```

AST · строки 68–69

```
69 Пустое тело функции.
```

<a id="sym-1436759"></a>

## UE::Geometry::TIntrLine2Triangle2::TIntrLine2Triangle2

Source/Runtime/GeometryCore/Public/Intersection/IntrLine2Triangle2.h, строка 70 · function

```
UE::Geometry::TIntrLine2Triangle2::TIntrLine2Triangle2(TLine2<Real> l,TTriangle2<Real> t)
```

AST · строки 70–72

```
70 Инициализирует — : Line(l), Triangle(t)
71 Пустое тело функции.
```

<a id="sym-1436760"></a>

## UE::Geometry::TIntrLine2Triangle2::Compute

Source/Runtime/GeometryCore/Public/Intersection/IntrLine2Triangle2.h, строка 75 · function

```
TIntrLine2Triangle2 * UE::Geometry::TIntrLine2Triangle2::Compute()
```

AST · строки 75–79

```
77 Вызывает Find()
78 Возвращает this
```

<a id="sym-1436761"></a>

## UE::Geometry::TIntrLine2Triangle2::Find

Source/Runtime/GeometryCore/Public/Intersection/IntrLine2Triangle2.h, строка 82 · function

```
bool UE::Geometry::TIntrLine2Triangle2::Find()
```

AST · строки 82–144

```
84 Если (Result != EIntersectionResult::NotComputed)
86   Возвращает (Result == EIntersectionResult::Intersects)
91 Если (IsNormalized(Line.Direction) == false)
93   Записывает в Type значение EIntersectionType::Empty
94   Записывает в Result значение EIntersectionResult::InvalidQuery
95   Возвращает false
98 Объявляет — TVector<Real> Dist;
99 Объявляет — FVector3i Sign;
100 Объявляет — int Positive = 0, Negative = 0, Zero = 0;
101 Вызывает TriangleLineRelations(Line.Origin, Line.Direction, Triangle, Dist, Sign, Positive, Negative, Zero)
103 Если (Positive == 3 || Negative == 3)
106   Записывает в Quantity значение 0
107   Записывает в Type значение EIntersectionType::Empty
109 Иначе
111   Объявляет — TVector2<Real> param;
112   Вызывает GetInterval(Line.Origin, Line.Direction, Triangle, Dist, Sign, param)
114   Объявляет — TIntersector1<Real> intr(param[0], param[1], -TMathUtil<Real>::MaxReal, +TMathUtil<Real>::MaxReal);
115   Вызывает intr.Find()
117   Записывает в Quantity значение intr.NumIntersections
118   Если (Quantity == 2)
121     Записывает в Type значение EIntersectionType::Segment
122     Записывает в Param0 значение intr.GetIntersection(0)
123     Записывает в Point0 значение Line.Origin + Param0 * Line.Direction
124     Записывает в Param1 значение intr.GetIntersection(1)
125     Записывает в Point1 значение Line.Origin + Param1 * Line.Direction
127   Иначе
127     Если (Quantity == 1)
130       Записывает в Type значение EIntersectionType::Point
131       Записывает в Param0 значение intr.GetIntersection(0)
132       Записывает в Point0 значение Line.Origin + Param0 * Line.Direction
134     Иначе
137       Записывает в Type значение EIntersectionType::Empty
141 Записывает в Result значение (Type != EIntersectionType::Empty) ? EIntersectionResult::Intersects : EIntersectionResult::NoIntersection
143 Возвращает (Result == EIntersectionResult::Intersects)
```

<a id="sym-1436762"></a>

## UE::Geometry::TIntrLine2Triangle2::TriangleLineRelations

Source/Runtime/GeometryCore/Public/Intersection/IntrLine2Triangle2.h, строка 148 · function

```
void UE::Geometry::TIntrLine2Triangle2::TriangleLineRelations(const TVector2<Real> & Origin,const TVector2<Real> & Direction,const TTriangle2<Real> & Tri,TVector<Real> & Dist,FVector3i & Sign,int & Positive,int & Negative,int & Zero,Real Tolerance=TMathUtil<Real>::ZeroTolerance)
```

AST · строки 148–176

```
152 Записывает в Positive значение 0
153 Записывает в Negative значение 0
154 Записывает в Zero значение 0
155 Цикл — for (int i = 0; i < 3; ++i)
157   Объявляет — TVector2<Real> diff = Tri.V[i] - Origin;
158   Записывает в Dist[i] значение DotPerp(diff, Direction)
159   Если (Dist[i] > Tolerance)
161     Записывает в Sign[i] значение 1
162     Операция — ++Positive
164   Иначе
164     Если (Dist[i] < -Tolerance)
166       Записывает в Sign[i] значение -1
167       Операция — ++Negative
169     Иначе
171       Записывает в Dist[i] значение 0.0
172       Записывает в Sign[i] значение 0
173       Операция — ++Zero
```

<a id="sym-1436763"></a>

## UE::Geometry::TIntrLine2Triangle2::GetInterval

Source/Runtime/GeometryCore/Public/Intersection/IntrLine2Triangle2.h, строка 179 · function

```
bool UE::Geometry::TIntrLine2Triangle2::GetInterval(const TVector2<Real> & Origin,const TVector2<Real> & Direction,const TTriangle2<Real> & Tri,const TVector<Real> & Dist,const FVector3i & Sign,TVector2<Real> & param)
```

AST · строки 179–261

```
183 Объявляет — TVector<Real> proj;
184 Объявляет — int i;
185 Цикл — for (i = 0; i < 3; ++i)
187   Объявляет — TVector2<Real> diff = Tri.V[i] - Origin;
188   Записывает в proj[i] значение Direction.Dot(diff)
192 Объявляет — double numer, denom;
193 Объявляет — int i0, i1;
194 Объявляет — int quantity = 0;
195 Цикл — for (i0 = 2, i1 = 0; i1 < 3; i0 = i1++)
197   Если (Sign[i0] * Sign[i1] < 0)
199     Записывает в numer значение Dist[i0] * proj[i1] - Dist[i1] * proj[i0]
200     Записывает в denom значение Dist[i0] - Dist[i1]
201     Записывает в param[quantity++] значение numer / denom
206 Если (quantity < 2)
208   Цикл — for (i = 0; i < 3; i++)
210     Если (Sign[i] == 0)
212       Если (quantity == 2)
215         Если (param[0] > param[1])
217           Вызывает Swap(param[0], param[1])
220         Объявляет — double extraparam = proj[i];
221         Если (extraparam < param[0])
223           Записывает в param[0] значение extraparam
225         Иначе
225           Если (extraparam > param[1])
227             Записывает в param[1] значение extraparam
230       Иначе
232         Записывает в param[quantity++] значение proj[i]
240 Если (!ensureMsgf(quantity > 0, TEXT("TIntrLine2Triangle2.GetInterval: need at least one intersection")))
242   Возвращает false
246 Если (quantity == 2)
248   Если (param[0] > param[1])
250     Объявляет — double save = param[0];
251     Записывает в param[0] значение param[1]
252     Записывает в param[1] значение save
255 Иначе
257   Записывает в param[1] значение param[0]
260 Возвращает true
```

<a id="sym-1436764"></a>

## UE::Geometry::TIntrRay3AxisAlignedBox3::TestIntersection

Source/Runtime/GeometryCore/Public/Intersection/IntrRay3AxisAlignedBox3.h, строка 36 · function

```
bool UE::Geometry::TIntrRay3AxisAlignedBox3::TestIntersection(const TRay<RealType> & Ray,const TAxisAlignedBox3<RealType> & Box,RealType ExpandExtents=0)
```

AST · строки 36–99

```
38 Объявляет — TVector<RealType> WdU = TVector<RealType>::Zero();
39 Объявляет — TVector<RealType> AWdU = TVector<RealType>::Zero();
40 Объявляет — TVector<RealType> DdU = TVector<RealType>::Zero();
41 Объявляет — TVector<RealType> ADdU = TVector<RealType>::Zero();
42 Объявляет — RealType RHS;
44 Объявляет — TVector<RealType> diff = Ray.Origin - Box.Center();
45 Объявляет — TVector<RealType> extent = Box.Extents() + ExpandExtents;
47 Записывает в WdU.X значение Ray.Direction.X
48 Записывает в AWdU.X значение FMath::Abs(WdU.X)
49 Записывает в DdU.X значение diff.X
50 Записывает в ADdU.X значение FMath::Abs(DdU.X)
51 Если (ADdU.X > extent.X && DdU.X * WdU.X >= (RealType)0)
53   Возвращает false
56 Записывает в WdU.Y значение Ray.Direction.Y
57 Записывает в AWdU.Y значение FMath::Abs(WdU.Y)
58 Записывает в DdU.Y значение diff.Y
59 Записывает в ADdU.Y значение FMath::Abs(DdU.Y)
60 Если (ADdU.Y > extent.Y && DdU.Y * WdU.Y >= (RealType)0)
62   Возвращает false
65 Записывает в WdU.Z значение Ray.Direction.Z
66 Записывает в AWdU.Z значение FMath::Abs(WdU.Z)
67 Записывает в DdU.Z значение diff.Z
68 Записывает в ADdU.Z значение FMath::Abs(DdU.Z)
69 Если (ADdU.Z > extent.Z && DdU.Z * WdU.Z >= (RealType)0)
71   Возвращает false
74 Объявляет — TVector<RealType> WxD = Ray.Direction.Cross(diff);
75 Объявляет — TVector<RealType> AWxDdU = TVector<RealType>::Zero();
77 Записывает в AWxDdU.X значение FMath::Abs(WxD.X)
78 Записывает в RHS значение extent.Y * AWdU.Z + extent.Z * AWdU.Y
79 Если (AWxDdU.X > RHS)
81   Возвращает false
84 Записывает в AWxDdU.Y значение FMath::Abs(WxD.Y)
85 Записывает в RHS значение extent.X * AWdU.Z + extent.Z * AWdU.X
86 Если (AWxDdU.Y > RHS)
88   Возвращает false
91 Записывает в AWxDdU.Z значение FMath::Abs(WxD.Z)
92 Записывает в RHS значение extent.X * AWdU.Y + extent.Y * AWdU.X
93 Если (AWxDdU.Z > RHS)
95   Возвращает false
98 Возвращает true
```

<a id="sym-1436765"></a>

## UE::Geometry::TIntrRay3AxisAlignedBox3::FindIntersection

Source/Runtime/GeometryCore/Public/Intersection/IntrRay3AxisAlignedBox3.h, строка 110 · function

```
bool UE::Geometry::TIntrRay3AxisAlignedBox3::FindIntersection(const TRay<RealType> & Ray,const TAxisAlignedBox3<RealType> & Box,RealType & RayParamOut)
```

Возвращает результат FindIntersection с аргументами Ray.Origin, Ray.Direction, Box, RayParamOut. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает FindIntersection(Ray.Origin, Ray.Direction, Box, RayParamOut)
```

<a id="sym-1436766"></a>

## UE::Geometry::TIntrRay3AxisAlignedBox3::FindIntersection

Source/Runtime/GeometryCore/Public/Intersection/IntrRay3AxisAlignedBox3.h, строка 122 · function

```
bool UE::Geometry::TIntrRay3AxisAlignedBox3::FindIntersection(const TVector<RealType> & Origin,const TVector<RealType> & Direction,const TAxisAlignedBox3<RealType> & Box,RealType & RayParamOut)
```

AST · строки 122–143

```
124 Объявляет — RealType RayParam0 = 0.0;
125 Объявляет — RealType RayParam1 = TNumericLimits<RealType>::Max();
126 Объявляет — int Quantity = 0;
127 Объявляет — TVector<RealType> Point0 = TVector<RealType>::Zero();
128 Объявляет — TVector<RealType> Point1 = TVector<RealType>::Zero();
129 Объявляет — EIntersectionType Type = EIntersectionType::Empty;
130 Вызывает DoClipping(RayParam0, RayParam1, Origin, Direction, Box, true, Quantity, Point0, Point1, Type)
133 Если (Type != EIntersectionType::Empty)
135   Записывает в RayParamOut значение RayParam0
136   Возвращает true
138 Иначе
140   Записывает в RayParamOut значение TNumericLimits<RealType>::Max()
141   Возвращает false
```

<a id="sym-1436767"></a>

## UE::Geometry::TIntrRay3AxisAlignedBox3::DoClipping

Source/Runtime/GeometryCore/Public/Intersection/IntrRay3AxisAlignedBox3.h, строка 152 · function

```
bool UE::Geometry::TIntrRay3AxisAlignedBox3::DoClipping(RealType & t0,RealType & t1,const TVector<RealType> & RayOrigin,const TVector<RealType> & RayDirection,const TAxisAlignedBox3<RealType> & Box,bool solid,int & quantity,TVector<RealType> & Point0,TVector<RealType> & Point1,EIntersectionType & intrType)
```

AST · строки 152–192

```
157 Объявляет — TVector<RealType> BOrigin = RayOrigin - Box.Center();
158 Объявляет — TVector<RealType> extent = Box.Extents();
160 Объявляет — RealType saveT0 = t0, saveT1 = t1;
161 Объявляет — bool notAllClipped = Clip(+RayDirection.X, -BOrigin.X - extent.X, t0, t1) && Clip(-RayDirection.X, +BOrigin.X - extent.X, t0, t1) && Clip(+RayDirection.Y, -BOrigin.Y - extent.Y, t0, t1) && Clip(-RayDirection.Y, +BOrigin.Y - extent.Y, t0, t1) && Clip(+RayDirection.Z, -BOrigin.Z - extent.Z, t0, t1) && Clip(-RayDirection.Z, +BOrigin.Z - extent.Z, t0, t1);
169 Если (notAllClipped && (solid || t0 != saveT0 || t1 != saveT1))
171   Если (t1 > t0)
173     Записывает в intrType значение EIntersectionType::Segment
174     Записывает в quantity значение 2
175     Записывает в Point0 значение RayOrigin + t0 * RayDirection
176     Записывает в Point1 значение RayOrigin + t1 * RayDirection
178   Иначе
180     Записывает в intrType значение EIntersectionType::Point
181     Записывает в quantity значение 1
182     Записывает в Point0 значение RayOrigin + t0 * RayDirection
185 Иначе
187   Записывает в quantity значение 0
188   Записывает в intrType значение EIntersectionType::Empty
191 Возвращает intrType != EIntersectionType::Empty
```

<a id="sym-1436768"></a>

## UE::Geometry::TIntrRay3AxisAlignedBox3::Clip

Source/Runtime/GeometryCore/Public/Intersection/IntrRay3AxisAlignedBox3.h, строка 194 · function

```
bool UE::Geometry::TIntrRay3AxisAlignedBox3::Clip(RealType denom,RealType numer,RealType & t0,RealType & t1)
```

AST · строки 194–228

```
200 Если (denom > (RealType)0)
202   Если (numer > denom*t1)
204     Возвращает false
206   Если (numer > denom*t0)
208     Записывает в t0 значение numer / denom
210   Возвращает true
212 Иначе
212   Если (denom < (RealType)0)
214     Если (numer > denom*t0)
216       Возвращает false
218     Если (numer > denom*t1)
220       Записывает в t1 значение numer / denom
222     Возвращает true
224   Иначе
226     Возвращает numer <= (RealType)0
```

<a id="sym-1436769"></a>

## UE::Geometry::TIntrRay3OrientedBox3::FindIntersection

Source/Runtime/GeometryCore/Public/Intersection/IntrRay3OrientedBox3.h, строка 36 · function

```
bool UE::Geometry::TIntrRay3OrientedBox3::FindIntersection(const TRay<RealType> & Ray,const TOrientedBox3<RealType> & Box,RealType & RayParamOut)
```

AST · строки 36–64

```
41 Объявляет — const TVector<RealType> OriginOffset = Ray.Origin - Box.Frame.Origin;
43 Объявляет — const TVector<RealType> Axis0 = Box.Frame.GetAxis(0);
44 Объявляет — const TVector<RealType> Axis1 = Box.Frame.GetAxis(1);
45 Объявляет — const TVector<RealType> Axis2 = Box.Frame.GetAxis(2);
47 Объявляет — const TVector<RealType> Origin = TVector<RealType>( TVector<RealType>::DotProduct(OriginOffset, Axis0), TVector<RealType>::DotProduct(OriginOffset, Axis1), TVector<RealType>::DotProduct(OriginOffset, Axis2));
52 Объявляет — const TVector<RealType> Direction = TVector<RealType>( TVector<RealType>::DotProduct(Ray.Direction, Axis0), TVector<RealType>::DotProduct(Ray.Direction, Axis1), TVector<RealType>::DotProduct(Ray.Direction, Axis2));
57 Объявляет — const TRay<RealType> AdjustedRay(Origin, Direction);
59 Объявляет — const TAxisAlignedBox3<RealType> AxisAlignedBox( TVector<RealType>(-Box.Extents.X, -Box.Extents.Y, -Box.Extents.Z), TVector<RealType>(Box.Extents.X, Box.Extents.Y, Box.Extents.Z));
63 Возвращает TIntrRay3AxisAlignedBox3<RealType>::FindIntersection(AdjustedRay, AxisAlignedBox, RayParamOut)
```

<a id="sym-1436770"></a>

## UE::Geometry::TWatertightRay3::TWatertightRay3

Source/Runtime/GeometryCore/Public/Intersection/IntrRay3Triangle3.h, строка 30 · prototype

```
UE::Geometry::TWatertightRay3::TWatertightRay3()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1436771"></a>

## UE::Geometry::TWatertightRay3::TWatertightRay3

Source/Runtime/GeometryCore/Public/Intersection/IntrRay3Triangle3.h, строка 31 · function

```
UE::Geometry::TWatertightRay3::TWatertightRay3(const TVector<Real> & InOrigin,const TVector<Real> & InDirection)
```

Передаёт управление Init с аргументами InOrigin, InDirection. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Init(InOrigin, InDirection)
```

<a id="sym-1436772"></a>

## UE::Geometry::TWatertightRay3::TWatertightRay3

Source/Runtime/GeometryCore/Public/Intersection/IntrRay3Triangle3.h, строка 35 · function

```
UE::Geometry::TWatertightRay3::TWatertightRay3(const TRay<Real> & InRay)
```

Передаёт управление Init с аргументами InRay.Origin, InRay.Direction. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает Init(InRay.Origin, InRay.Direction)
```

<a id="sym-1436773"></a>

## UE::Geometry::TWatertightRay3::Init

Source/Runtime/GeometryCore/Public/Intersection/IntrRay3Triangle3.h, строка 40 · function

```
void UE::Geometry::TWatertightRay3::Init(const TVector<Real> & InOrigin,const TVector<Real> & InDirection)
```

AST · строки 40–59

```
43 Объявляет — static int32 NextDim[3]{ 1, 2, 0 };
44 Записывает в DimRemap.Z значение VectorUtil::Max3Index(InDirection.GetAbs())
45 Записывает в DimRemap.X значение NextDim[DimRemap.Z]
46 Записывает в DimRemap.Y значение NextDim[DimRemap.X]
48 Если (InDirection[DimRemap.Z] < 0)
50   Вызывает Swap(DimRemap.X, DimRemap.Y)
53 Вызывает checkSlow(InDirection[DimRemap.Z] != (Real)0.0)
55 Записывает в Shear значение TVector<Real>(InDirection[DimRemap.X], InDirection[DimRemap.Y], (Real)1.0) / InDirection[DimRemap.Z]
57 Записывает в Origin значение InOrigin
58 Записывает в Direction значение InDirection
```

<a id="sym-1436774"></a>

## UE::Geometry::TIntrRay3Triangle3::TIntrRay3Triangle3

Source/Runtime/GeometryCore/Public/Intersection/IntrRay3Triangle3.h, строка 79 · function

```
UE::Geometry::TIntrRay3Triangle3::TIntrRay3Triangle3(const RayType & RayIn,const TTriangle3<Real> & TriangleIn)
```

AST · строки 79–83

```
81 Записывает в Ray значение RayIn
82 Записывает в Triangle значение TriangleIn
```

<a id="sym-1436775"></a>

## UE::Geometry::TIntrRay3Triangle3::TestIntersection

Source/Runtime/GeometryCore/Public/Intersection/IntrRay3Triangle3.h, строка 86 · function

```
bool UE::Geometry::TIntrRay3Triangle3::TestIntersection(const TWatertightRay3<Real> & InRay,const TTriangle3<Real> & InTriangle,EIntersectionType & OutIntersectionType)
```

AST · строки 86–91

```
88 Объявляет — Real UnusedRayParameter;
89 Объявляет — FVector3d UnusedTriangleBaryCoords;
90 Возвращает FindWatertightIntersectionInternal<false>(InRay, InTriangle, UnusedRayParameter, UnusedTriangleBaryCoords, OutIntersectionType)
```

<a id="sym-1436776"></a>

## UE::Geometry::TIntrRay3Triangle3::TestIntersection

Source/Runtime/GeometryCore/Public/Intersection/IntrRay3Triangle3.h, строка 93 · function

```
bool UE::Geometry::TIntrRay3Triangle3::TestIntersection(const TRay<Real> & InRay,const TTriangle3<Real> & InTriangle,EIntersectionType & OutIntersectionType)
```

AST · строки 93–151

```
96 Объявляет — TVector<Real> Diff = InRay.Origin - InTriangle.V[0];
97 Объявляет — TVector<Real> Edge1 = InTriangle.V[1] - InTriangle.V[0];
98 Объявляет — TVector<Real> Edge2 = InTriangle.V[2] - InTriangle.V[0];
99 Объявляет — TVector<Real> Normal = Edge1.Cross(Edge2);
106 Объявляет — Real DdN = InRay.Direction.Dot(Normal);
107 Объявляет — Real Sign;
108 Если (DdN > TMathUtil<Real>::ZeroTolerance)
110   Записывает в Sign значение (Real)1
112 Иначе
112   Если (DdN < -TMathUtil<Real>::ZeroTolerance)
114     Записывает в Sign значение (Real)-1
115     Записывает в DdN значение -DdN
117   Иначе
121     Записывает в OutIntersectionType значение EIntersectionType::Empty
122     Возвращает false
125 Объявляет — Real DdQxE2 = Sign * InRay.Direction.Dot(Diff.Cross(Edge2));
126 Если (DdQxE2 >= (Real)0)
128   Объявляет — Real DdE1xQ = Sign * InRay.Direction.Dot(Edge1.Cross(Diff));
129   Если (DdE1xQ >= (Real)0)
131     Если (DdQxE2 + DdE1xQ <= DdN)
134       Объявляет — Real QdN = -Sign * Diff.Dot(Normal);
135       Если (QdN >= (Real)0)
138         Записывает в OutIntersectionType значение EIntersectionType::Point
139         Возвращает true
149 Записывает в OutIntersectionType значение EIntersectionType::Empty
150 Возвращает false
```

<a id="sym-1436777"></a>

## UE::Geometry::TIntrRay3Triangle3::Test

Source/Runtime/GeometryCore/Public/Intersection/IntrRay3Triangle3.h, строка 157 · function

```
bool UE::Geometry::TIntrRay3Triangle3::Test()
```

Возвращает результат TestIntersection с аргументами Ray, Triangle, IntersectionType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает TestIntersection(Ray, Triangle, IntersectionType)
```

<a id="sym-1436778"></a>

## UE::Geometry::TIntrRay3Triangle3::FindIntersection

Source/Runtime/GeometryCore/Public/Intersection/IntrRay3Triangle3.h, строка 167 · function

```
bool UE::Geometry::TIntrRay3Triangle3::FindIntersection(const TRay<Real> & InRay,const TTriangle3<Real> & InTriangle,Real & OutRayParameter,FVector3d & OutTriangleBaryCoords,EIntersectionType & OutIntersectionType)
```

AST · строки 167–231

```
171 Объявляет — TVector<Real> Diff = InRay.Origin - InTriangle.V[0];
172 Объявляет — TVector<Real> Edge1 = InTriangle.V[1] - InTriangle.V[0];
173 Объявляет — TVector<Real> Edge2 = InTriangle.V[2] - InTriangle.V[0];
174 Объявляет — TVector<Real> Normal = Edge1.Cross(Edge2);
181 Объявляет — Real DdN = InRay.Direction.Dot(Normal);
182 Объявляет — Real Sign;
183 Если (DdN > TMathUtil<Real>::ZeroTolerance)
185   Записывает в Sign значение (Real)1
187 Иначе
187   Если (DdN < -TMathUtil<Real>::ZeroTolerance)
189     Записывает в Sign значение (Real)-1
190     Записывает в DdN значение -DdN
192   Иначе
196     Записывает в OutIntersectionType значение EIntersectionType::Empty
197     Возвращает false
200 Объявляет — Real DdQxE2 = Sign * InRay.Direction.Dot(Diff.Cross(Edge2));
201 Если (DdQxE2 >= (Real)0)
203   Объявляет — Real DdE1xQ = Sign * InRay.Direction.Dot(Edge1.Cross(Diff));
204   Если (DdE1xQ >= (Real)0)
206     Если (DdQxE2 + DdE1xQ <= DdN)
209       Объявляет — Real QdN = -Sign * Diff.Dot(Normal);
210       Если (QdN >= (Real)0)
213         Объявляет — Real Inv = ((Real)1) / DdN;
214         Записывает в OutRayParameter значение QdN * Inv
215         Записывает в OutTriangleBaryCoords.Y значение DdQxE2 * Inv
216         Записывает в OutTriangleBaryCoords.Z значение DdE1xQ * Inv
217         Записывает в OutTriangleBaryCoords.X значение (Real)1 - OutTriangleBaryCoords.Y - OutTriangleBaryCoords.Z
218         Записывает в OutIntersectionType значение EIntersectionType::Point
219         Возвращает true
229 Записывает в OutIntersectionType значение EIntersectionType::Empty
230 Возвращает false
```

<a id="sym-1436779"></a>

## UE::Geometry::TIntrRay3Triangle3::FindIntersection

Source/Runtime/GeometryCore/Public/Intersection/IntrRay3Triangle3.h, строка 238 · function

```
bool UE::Geometry::TIntrRay3Triangle3::FindIntersection(const TWatertightRay3<Real> & InRay,const TTriangle3<Real> & InTriangle,Real & OutRayParameter,FVector3d & OutTriangleBaryCoords,EIntersectionType & OutIntersectionType)
```

AST · строки 238–242

```
241 Возвращает FindWatertightIntersectionInternal<true>(InRay, InTriangle, OutRayParameter, OutTriangleBaryCoords, OutIntersectionType)
```

<a id="sym-1436780"></a>

## UE::Geometry::TIntrRay3Triangle3::Find

Source/Runtime/GeometryCore/Public/Intersection/IntrRay3Triangle3.h, строка 244 · function

```
bool UE::Geometry::TIntrRay3Triangle3::Find()
```

Возвращает результат FindIntersection с аргументами Ray, Triangle, RayParameter, TriangleBaryCoords, IntersectionType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает FindIntersection(Ray, Triangle, RayParameter, TriangleBaryCoords, IntersectionType)
```

<a id="sym-1436781"></a>

## UE::Geometry::TIntrRay3Triangle3::FindWatertightIntersectionInternal

Source/Runtime/GeometryCore/Public/Intersection/IntrRay3Triangle3.h, строка 253 · function

```
bool UE::Geometry::TIntrRay3Triangle3::FindWatertightIntersectionInternal(const TWatertightRay3<Real> & InRay,const TTriangle3<Real> & InTriangle,Real & OutRayParameter,FVector3d & OutTriangleBaryCoords,EIntersectionType & OutIntersectionType)
```

AST · строки 253–312

```
256 Записывает в OutIntersectionType значение EIntersectionType::Empty
260 Объявляет — TTriangle3<Real> OriginRelTri(InTriangle.V[0] - InRay.Origin, InTriangle.V[1] - InRay.Origin, InTriangle.V[2] - InRay.Origin);
261 Объявляет — TTriangle2<Real> Tri2D;
262 Цикл — for (int32 Idx = 0; Idx < 3; ++Idx)
264   Объявляет — TVector<Real> V = OriginRelTri.V[Idx];
265   Записывает в Tri2D.V[Idx] значение TVector2<Real>(V[InRay.DimRemap.X] - InRay.Shear.X * V[InRay.DimRemap.Z], V[InRay.DimRemap.Y] - InRay.Shear.Y * V[InRay.DimRemap.Z])
270 Объявляет — TVector<Real> BaryScaled( ExactPredicates::Orient2Origin(Tri2D.V[2], Tri2D.V[1]), ExactPredicates::Orient2Origin(Tri2D.V[0], Tri2D.V[2]), ExactPredicates::Orient2Origin(Tri2D.V[1], Tri2D.V[0]) );
276 Если ((BaryScaled.X < 0 || BaryScaled.Y < 0 || BaryScaled.Z < 0) && (BaryScaled.X > 0 || BaryScaled.Y > 0 || BaryScaled.Z > 0))
279   Возвращает false
282 Объявляет — Real Det = BaryScaled.X + BaryScaled.Y + BaryScaled.Z;
283 Если (Det == 0)
285   Возвращает false
288 Объявляет — Real ScaledZ[3];
289 Цикл — for (int32 Idx = 0; Idx < 3; ++Idx)
291   Записывает в ScaledZ[Idx] значение InRay.Shear.Z * OriginRelTri.V[Idx][InRay.DimRemap.Z]
294 Объявляет — Real ScaledT = BaryScaled.X * ScaledZ[0] + BaryScaled.Y * ScaledZ[1] + BaryScaled.Z * ScaledZ[2];
299 Если ((ScaledT < 0 && Det > 0) || (ScaledT > 0 && Det < 0))
301   Возвращает false
303 Если (bNeedResult)
305   Объявляет — Real InvDet = (Real)1.0 / Det;
307   Записывает в OutTriangleBaryCoords значение BaryScaled * InvDet
308   Записывает в OutRayParameter значение ScaledT * InvDet
310 Записывает в OutIntersectionType значение EIntersectionType::Point
311 Возвращает true
```

<a id="sym-1436782"></a>

## UE::Geometry::TIntrSegment2Segment2::TIntrSegment2Segment2

Source/Runtime/GeometryCore/Public/Intersection/IntrSegment2Segment2.h, строка 79 · function

```
UE::Geometry::TIntrSegment2Segment2::TIntrSegment2Segment2(const TSegment2<RealType> & Segment1In,const TSegment2<RealType> & Segment2In)
```

AST · строки 79–82

```
80 Инициализирует — : Segment1(Segment1In), Segment2(Segment2In)
81 Пустое тело функции.
```

<a id="sym-1436783"></a>

## UE::Geometry::TIntrSegment2Segment2::GetSegment1

Source/Runtime/GeometryCore/Public/Intersection/IntrSegment2Segment2.h, строка 85 · function

```
const TSegment2<RealType> & UE::Geometry::TIntrSegment2Segment2::GetSegment1() const
```

Границы Ctags · строки 85–88

```
87 Возвращает Segment1
```

<a id="sym-1436784"></a>

## UE::Geometry::TIntrSegment2Segment2::SetSegment1

Source/Runtime/GeometryCore/Public/Intersection/IntrSegment2Segment2.h, строка 90 · function

```
void UE::Geometry::TIntrSegment2Segment2::SetSegment1(const TSegment2<RealType> & Value)
```

AST · строки 90–94

```
92 Записывает в Segment1 значение Value
93 Записывает в Result значение EIntersectionResult::NotComputed
```

<a id="sym-1436785"></a>

## UE::Geometry::TIntrSegment2Segment2::GetSegment2

Source/Runtime/GeometryCore/Public/Intersection/IntrSegment2Segment2.h, строка 96 · function

```
const TSegment2<RealType> & UE::Geometry::TIntrSegment2Segment2::GetSegment2() const
```

Границы Ctags · строки 96–99

```
98 Возвращает Segment2
```

<a id="sym-1436786"></a>

## UE::Geometry::TIntrSegment2Segment2::SetSegment2

Source/Runtime/GeometryCore/Public/Intersection/IntrSegment2Segment2.h, строка 101 · function

```
void UE::Geometry::TIntrSegment2Segment2::SetSegment2(const TSegment2<RealType> & Value)
```

AST · строки 101–105

```
103 Записывает в Segment2 значение Value
104 Записывает в Result значение EIntersectionResult::NotComputed
```

<a id="sym-1436787"></a>

## UE::Geometry::TIntrSegment2Segment2::GetIntervalThreshold

Source/Runtime/GeometryCore/Public/Intersection/IntrSegment2Segment2.h, строка 107 · function

```
RealType UE::Geometry::TIntrSegment2Segment2::GetIntervalThreshold() const
```

AST · строки 107–110

```
109 Возвращает IntervalThreshold
```

<a id="sym-1436788"></a>

## UE::Geometry::TIntrSegment2Segment2::SetIntervalThreshold

Source/Runtime/GeometryCore/Public/Intersection/IntrSegment2Segment2.h, строка 112 · function

```
void UE::Geometry::TIntrSegment2Segment2::SetIntervalThreshold(RealType Value)
```

AST · строки 112–116

```
114 Записывает в IntervalThreshold значение FMath::Max(Value, (RealType)0)
115 Записывает в Result значение EIntersectionResult::NotComputed
```

<a id="sym-1436789"></a>

## UE::Geometry::TIntrSegment2Segment2::GetDotThreshold

Source/Runtime/GeometryCore/Public/Intersection/IntrSegment2Segment2.h, строка 118 · function

```
RealType UE::Geometry::TIntrSegment2Segment2::GetDotThreshold() const
```

AST · строки 118–121

```
120 Возвращает DotThreshold
```

<a id="sym-1436790"></a>

## UE::Geometry::TIntrSegment2Segment2::SetDotThreshold

Source/Runtime/GeometryCore/Public/Intersection/IntrSegment2Segment2.h, строка 123 · function

```
void UE::Geometry::TIntrSegment2Segment2::SetDotThreshold(RealType Value)
```

AST · строки 123–127

```
125 Записывает в DotThreshold значение FMath::Max(Value, (RealType)0)
126 Записывает в Result значение EIntersectionResult::NotComputed
```

<a id="sym-1436791"></a>

## UE::Geometry::TIntrSegment2Segment2::IsSimpleIntersection

Source/Runtime/GeometryCore/Public/Intersection/IntrSegment2Segment2.h, строка 129 · function

```
bool UE::Geometry::TIntrSegment2Segment2::IsSimpleIntersection() const
```

AST · строки 129–132

```
131 Возвращает Result == EIntersectionResult::Intersects && Type == EIntersectionType::Point
```

<a id="sym-1436792"></a>

## UE::Geometry::TIntrSegment2Segment2::Compute

Source/Runtime/GeometryCore/Public/Intersection/IntrSegment2Segment2.h, строка 135 · function

```
TIntrSegment2Segment2 & UE::Geometry::TIntrSegment2Segment2::Compute()
```

Границы Ctags · строки 135–139

```
137 Вызывает Find()
138 Возвращает *this
```

<a id="sym-1436793"></a>

## UE::Geometry::TIntrSegment2Segment2::Find

Source/Runtime/GeometryCore/Public/Intersection/IntrSegment2Segment2.h, строка 145 · function

```
bool UE::Geometry::TIntrSegment2Segment2::Find()
```

AST · строки 145–278

```
147 Если (Result != EIntersectionResult::NotComputed)
149   Возвращает (Result == EIntersectionResult::Intersects)
153 Объявляет — bool bIsPoint1 = Segment1.Extent == 0;
154 Объявляет — bool bIsPoint2 = Segment2.Extent == 0;
155 Объявляет — int IsPointCount = (int)bIsPoint1 + (int)bIsPoint2;
156 Объявляет — auto SetPointIntersection = [this](TVector2<RealType> Point, RealType Param) -> void { Result = EIntersectionResult::Intersects; Type = EIntersectionType::Point; Quantity = 1; Point0 = Point; Parameter0 = Param; };
164 Объявляет — auto SetNoIntersection = [this]() -> void { Quantity = 0; Result = EIntersectionResult::NoIntersection; Type = EIntersectionType::Empty; };
170 Если (IsPointCount == 2)
172   Объявляет — bool bIntersects = UE::Geometry::DistanceSquared(Segment1.Center, Segment2.Center) <= IntervalThreshold * IntervalThreshold;
173   Если (bIntersects)
175     Вызывает SetPointIntersection((Segment1.Center + Segment2.Center) * .5, 0)
177   Иначе
179     Вызывает SetNoIntersection()
181   Возвращает bIntersects
183 Иначе
183   Если (IsPointCount == 1)
185     Объявляет — RealType DistSq;
186     Объявляет — RealType Param = 0;
187     Объявляет — TVector2<RealType> Point;
188     Если (bIsPoint1)
190       Записывает в DistSq значение Segment2.DistanceSquared(Segment1.Center)
191       Записывает в Point значение Segment1.Center
193     Иначе
195       Записывает в DistSq значение Segment1.DistanceSquared(Segment2.Center)
196       Записывает в Param значение Segment1.Project(Segment2.Center)
197       Записывает в Point значение Segment2.Center
199     Объявляет — bool bIntersects = DistSq <= IntervalThreshold * IntervalThreshold;
200     Если (bIntersects)
202       Вызывает SetPointIntersection(Point, Param)
204     Иначе
206       Вызывает SetNoIntersection()
208     Возвращает bIntersects
212 Вызывает checkSlow(IsNormalized(Segment1.Direction) && IsNormalized(Segment2.Direction))
214 Объявляет — TVector2<RealType> s = TVector2<RealType>::Zero();
215 Записывает в Type значение TIntrLine2Line2<RealType>::Classify(Segment1.Center, Segment1.Direction, Segment2.Center, Segment2.Direction, DotThreshold, IntervalThreshold, s)
219 Если (Type == EIntersectionType::Point)
222   Если (FMath::Abs(s[0]) <= Segment1.Extent + IntervalThreshold && FMath::Abs(s[1]) <= Segment2.Extent + IntervalThreshold)
225     Вызывает SetPointIntersection(Segment1.Center + s[0] * Segment1.Direction, s[0])
227   Иначе
229     Вызывает SetNoIntersection()
232 Иначе
232   Если (Type == EIntersectionType::Line)
235     Объявляет — TVector2<RealType> diff = Segment2.Center - Segment1.Center;
236     Объявляет — RealType t1 = Segment1.Direction.Dot(diff);
239     Объявляет — RealType tmin = t1 - Segment2.Extent;
240     Объявляет — RealType tmax = t1 + Segment2.Extent;
241     Объявляет — TIntersector1<RealType> calc(-Segment1.Extent, Segment1.Extent, tmin, tmax);
242     Вызывает calc.Find()
243     Записывает в Quantity значение calc.NumIntersections
244     Если (Quantity == 2)
246       Записывает в Type значение EIntersectionType::Segment
247       Записывает в Parameter0 значение calc.GetIntersection(0)
248       Записывает в Point0 значение Segment1.Center + Parameter0 * Segment1.Direction
250       Записывает в Parameter1 значение calc.GetIntersection(1)
251       Записывает в Point1 значение Segment1.Center + Parameter1 * Segment1.Direction
254     Иначе
254       Если (Quantity == 1)
256         Записывает в Type значение EIntersectionType::Point
257         Записывает в Parameter0 значение calc.GetIntersection(0)
258         Записывает в Point0 значение Segment1.Center + Parameter0 * Segment1.Direction
261       Иначе
263         Записывает в Type значение EIntersectionType::Empty
266   Иначе
268     Записывает в Quantity значение 0
271 Записывает в Result значение (Type != EIntersectionType::Empty) ? EIntersectionResult::Intersects : EIntersectionResult::NoIntersection
277 Возвращает (Result == EIntersectionResult::Intersects)
```

<a id="sym-1436794"></a>

## UE::Geometry::TIntrSegment2Segment2::Find::__anon0ccc210d0102

Source/Runtime/GeometryCore/Public/Intersection/IntrSegment2Segment2.h, строка 157 · function

```
void UE::Geometry::TIntrSegment2Segment2::Find::__anon0ccc210d0102(TVector2<RealType> Point, RealType Param)
```

Лямбда AST · строки 157–163

```
156 Захват лямбды — [this]
158 Записывает в Result значение EIntersectionResult::Intersects
159 Записывает в Type значение EIntersectionType::Point
160 Записывает в Quantity значение 1
161 Записывает в Point0 значение Point
162 Записывает в Parameter0 значение Param
```

<a id="sym-1436795"></a>

## UE::Geometry::TIntrSegment2Segment2::Find::__anon0ccc210d0202

Source/Runtime/GeometryCore/Public/Intersection/IntrSegment2Segment2.h, строка 165 · function

```
void UE::Geometry::TIntrSegment2Segment2::Find::__anon0ccc210d0202()
```

Лямбда AST · строки 165–169

```
164 Захват лямбды — [this]
166 Записывает в Quantity значение 0
167 Записывает в Result значение EIntersectionResult::NoIntersection
168 Записывает в Type значение EIntersectionType::Empty
```

<a id="sym-1436796"></a>

## UE::Geometry::TIntrSegment2Segment2::SanityCheck

Source/Runtime/GeometryCore/Public/Intersection/IntrSegment2Segment2.h, строка 282 · function

```
void UE::Geometry::TIntrSegment2Segment2::SanityCheck()
```

AST · строки 282–303

```
284 Если (Quantity == 0)
286   Вызывает check(Type == EIntersectionType::Empty)
287   Вызывает check(Result == EIntersectionResult::NoIntersection)
289 Иначе
289   Если (Quantity == 1)
291     Вызывает check(Type == EIntersectionType::Point)
292     Вызывает check(Segment1.DistanceSquared(Point0) < TMathUtil<RealType>::ZeroTolerance)
293     Вызывает check(Segment2.DistanceSquared(Point0) < TMathUtil<RealType>::ZeroTolerance)
295   Иначе
295     Если (Quantity == 2)
297       Вызывает check(Type == EIntersectionType::Segment)
298       Вызывает check(Segment1.DistanceSquared(Point0) < TMathUtil<RealType>::ZeroTolerance)
299       Вызывает check(Segment1.DistanceSquared(Point1) < TMathUtil<RealType>::ZeroTolerance)
300       Вызывает check(Segment2.DistanceSquared(Point0) < TMathUtil<RealType>::ZeroTolerance)
301       Вызывает check(Segment2.DistanceSquared(Point1) < TMathUtil<RealType>::ZeroTolerance)
```

<a id="sym-1436797"></a>

## UE::Geometry::TIntrSegment2Triangle2::IsSimpleIntersection

Source/Runtime/GeometryCore/Public/Intersection/IntrSegment2Triangle2.h, строка 40 · function

```
bool UE::Geometry::TIntrSegment2Triangle2::IsSimpleIntersection()
```

AST · строки 40–43

```
42 Возвращает Result == EIntersectionResult::Intersects && Type == EIntersectionType::Point
```

<a id="sym-1436798"></a>

## UE::Geometry::TIntrSegment2Triangle2::GetSegment

Source/Runtime/GeometryCore/Public/Intersection/IntrSegment2Triangle2.h, строка 51 · function

```
TSegment2<Real> UE::Geometry::TIntrSegment2Triangle2::GetSegment() const
```

AST · строки 51–54

```
53 Возвращает Segment
```

<a id="sym-1436799"></a>

## UE::Geometry::TIntrSegment2Triangle2::GetTriangle

Source/Runtime/GeometryCore/Public/Intersection/IntrSegment2Triangle2.h, строка 55 · function

```
TTriangle2<Real> UE::Geometry::TIntrSegment2Triangle2::GetTriangle() const
```

AST · строки 55–58

```
57 Возвращает Triangle
```

<a id="sym-1436800"></a>

## UE::Geometry::TIntrSegment2Triangle2::SetSegment

Source/Runtime/GeometryCore/Public/Intersection/IntrSegment2Triangle2.h, строка 59 · function

```
void UE::Geometry::TIntrSegment2Triangle2::SetSegment(const TSegment2<Real> & SegmentIn)
```

AST · строки 59–63

```
61 Записывает в Result значение EIntersectionResult::NotComputed
62 Записывает в Segment значение SegmentIn
```

<a id="sym-1436801"></a>

## UE::Geometry::TIntrSegment2Triangle2::SetTriangle

Source/Runtime/GeometryCore/Public/Intersection/IntrSegment2Triangle2.h, строка 64 · function

```
void UE::Geometry::TIntrSegment2Triangle2::SetTriangle(const TTriangle2<Real> & TriangleIn)
```

AST · строки 64–68

```
66 Записывает в Result значение EIntersectionResult::NotComputed
67 Записывает в Triangle значение TriangleIn
```

<a id="sym-1436802"></a>

## UE::Geometry::TIntrSegment2Triangle2::TIntrSegment2Triangle2

Source/Runtime/GeometryCore/Public/Intersection/IntrSegment2Triangle2.h, строка 70 · function

```
UE::Geometry::TIntrSegment2Triangle2::TIntrSegment2Triangle2()
```

AST · строки 70–71

```
71 Пустое тело функции.
```

<a id="sym-1436803"></a>

## UE::Geometry::TIntrSegment2Triangle2::TIntrSegment2Triangle2

Source/Runtime/GeometryCore/Public/Intersection/IntrSegment2Triangle2.h, строка 72 · function

```
UE::Geometry::TIntrSegment2Triangle2::TIntrSegment2Triangle2(TSegment2<Real> Seg,TTriangle2<Real> Tri)
```

AST · строки 72–74

```
72 Инициализирует — : Segment(Seg), Triangle(Tri)
73 Пустое тело функции.
```

<a id="sym-1436804"></a>

## UE::Geometry::TIntrSegment2Triangle2::Compute

Source/Runtime/GeometryCore/Public/Intersection/IntrSegment2Triangle2.h, строка 77 · function

```
TIntrSegment2Triangle2 * UE::Geometry::TIntrSegment2Triangle2::Compute(Real Tolerance=TMathUtil<Real>::ZeroTolerance)
```

AST · строки 77–81

```
79 Вызывает Find(Tolerance)
80 Возвращает this
```

<a id="sym-1436805"></a>

## UE::Geometry::TIntrSegment2Triangle2::Find

Source/Runtime/GeometryCore/Public/Intersection/IntrSegment2Triangle2.h, строка 84 · function

```
bool UE::Geometry::TIntrSegment2Triangle2::Find(Real Tolerance=TMathUtil<Real>::ZeroTolerance)
```

AST · строки 84–214

```
86 Если (Result != EIntersectionResult::NotComputed)
88   Возвращает (Result == EIntersectionResult::Intersects)
93 Если (Segment.Extent == (Real)0)
95   Объявляет — int pos = 0, neg = 0;
96   Цикл — for (int TriPrev = 2, TriIdx = 0; TriIdx < 3; TriPrev = TriIdx++)
98     Объявляет — TVector2<Real> ToPt = Segment.Center - Triangle.V[TriIdx];
99     Объявляет — TVector2<Real> EdgePerp = PerpCW(Triangle.V[TriIdx] - Triangle.V[TriPrev]);
100     Объявляет — Real EdgeLen = Normalize(EdgePerp);
101     Если (EdgeLen == 0)
103       Объявляет — TVector2<Real> OtherV = Triangle.V[(TriIdx + 1) % 3];
104       Записывает в EdgePerp значение OtherV - Triangle.V[TriIdx]
105       Записывает в EdgeLen значение Normalize(EdgePerp)
106       Если (EdgeLen == 0)
108         Если ( DistanceSquared(Triangle.V[0], Segment.Center) <= Tolerance*Tolerance)
110           Записывает в pos значение neg = 0
112         Иначе
114           Записывает в pos значение neg = 1
116         Выходит из ближайшего цикла или switch — break;
118       Иначе
120         Объявляет — TVector2<Real> ToPtFromOther = Segment.Center - OtherV;
121         Объявляет — TVector2<Real> BackwardsEdgePerp = -EdgePerp;
122         Объявляет — Real OtherSideSign = BackwardsEdgePerp.Dot(ToPtFromOther);
123         Если (OtherSideSign < -Tolerance)
125           Операция — neg++
127         Иначе
127           Если (OtherSideSign > Tolerance)
129             Операция — pos++
134     Объявляет — Real SideSign = EdgePerp.Dot(ToPt);
135     Если (SideSign < -Tolerance)
137       Операция — neg++
139     Иначе
139       Если (SideSign > Tolerance)
141         Операция — pos++
144   Если (pos == 0 || neg == 0)
148     Записывает в Type значение EIntersectionType::Segment
149     Записывает в Result значение EIntersectionResult::Intersects
150     Записывает в Quantity значение 2
151     Записывает в Point0 значение Segment.Center
152     Записывает в Param0 значение 0
153     Записывает в Point1 значение Segment.Center
154     Записывает в Param1 значение 0
155     Возвращает true
157   Иначе
159     Записывает в Type значение EIntersectionType::Empty
160     Записывает в Result значение EIntersectionResult::NoIntersection
161     Возвращает false
166 Вызывает checkSlow(IsNormalized(Segment.Direction))
168 Объявляет — TVector<Real> dist;
169 Объявляет — FVector3i sign;
170 Объявляет — int positive = 0, negative = 0, zero = 0;
171 Вызывает TIntrLine2Triangle2<Real>::TriangleLineRelations(Segment.Center, Segment.Direction, Triangle, dist, sign, positive, negative, zero, Tolerance)
174 Если (positive == 3 || negative == 3)
177   Записывает в Quantity значение 0
178   Записывает в Type значение EIntersectionType::Empty
180 Иначе
182   Объявляет — TVector2<Real> param;
183   Вызывает TIntrLine2Triangle2<Real>::GetInterval(Segment.Center, Segment.Direction, Triangle, dist, sign, param)
185   Объявляет — TIntersector1<Real> intr(param[0], param[1], -Segment.Extent, +Segment.Extent);
186   Вызывает intr.Find()
188   Записывает в Quantity значение intr.NumIntersections
189   Если (Quantity == 2)
192     Записывает в Type значение EIntersectionType::Segment
193     Записывает в Param0 значение intr.GetIntersection(0)
194     Записывает в Point0 значение Segment.Center + Param0 * Segment.Direction
195     Записывает в Param1 значение intr.GetIntersection(1)
196     Записывает в Point1 значение Segment.Center + Param1 * Segment.Direction
198   Иначе
198     Если (Quantity == 1)
201       Записывает в Type значение EIntersectionType::Point
202       Записывает в Param0 значение intr.GetIntersection(0)
203       Записывает в Point0 значение Segment.Center + Param0 * Segment.Direction
205     Иначе
207       Записывает в Type значение EIntersectionType::Empty
211 Записывает в Result значение (Type != EIntersectionType::Empty) ? EIntersectionResult::Intersects : EIntersectionResult::NoIntersection
213 Возвращает (Result == EIntersectionResult::Intersects)
```

<a id="sym-1436806"></a>

## UE::Geometry::TIntrTriangle2AxisAlignedBox2::TIntrTriangle2AxisAlignedBox2

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle2AxisAlignedBox2.h, строка 34 · function

```
UE::Geometry::TIntrTriangle2AxisAlignedBox2::TIntrTriangle2AxisAlignedBox2()
```

AST · строки 34–35

```
35 Пустое тело функции.
```

<a id="sym-1436807"></a>

## UE::Geometry::TIntrTriangle2AxisAlignedBox2::TIntrTriangle2AxisAlignedBox2

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle2AxisAlignedBox2.h, строка 36 · function

```
UE::Geometry::TIntrTriangle2AxisAlignedBox2::TIntrTriangle2AxisAlignedBox2(TTriangle2<Real> Triangle,TAxisAlignedBox2<Real> Box,bool bTriangleIsOriented=true)
```

AST · строки 36–39

```
37 Инициализирует — : Triangle(Triangle), Box(Box), bTriangleIsOriented(bTriangleIsOriented)
38 Пустое тело функции.
```

<a id="sym-1436808"></a>

## UE::Geometry::TIntrTriangle2AxisAlignedBox2::GetTriangle

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle2AxisAlignedBox2.h, строка 41 · function

```
TTriangle2<Real> UE::Geometry::TIntrTriangle2AxisAlignedBox2::GetTriangle() const
```

AST · строки 41–44

```
43 Возвращает Triangle
```

<a id="sym-1436809"></a>

## UE::Geometry::TIntrTriangle2AxisAlignedBox2::IsTriangleOriented

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle2AxisAlignedBox2.h, строка 45 · function

```
bool UE::Geometry::TIntrTriangle2AxisAlignedBox2::IsTriangleOriented() const
```

AST · строки 45–48

```
47 Возвращает bTriangleIsOriented
```

<a id="sym-1436810"></a>

## UE::Geometry::TIntrTriangle2AxisAlignedBox2::GetBox

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle2AxisAlignedBox2.h, строка 49 · function

```
TTriangle2<Real> UE::Geometry::TIntrTriangle2AxisAlignedBox2::GetBox() const
```

AST · строки 49–52

```
51 Возвращает Box
```

<a id="sym-1436811"></a>

## UE::Geometry::TIntrTriangle2AxisAlignedBox2::SetTriangle

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle2AxisAlignedBox2.h, строка 53 · function

```
void UE::Geometry::TIntrTriangle2AxisAlignedBox2::SetTriangle(const TTriangle2<Real> & TriangleIn)
```

Выполняет присваивание Triangle из TriangleIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–57

```
56 Записывает в Triangle значение TriangleIn
```

<a id="sym-1436812"></a>

## UE::Geometry::TIntrTriangle2AxisAlignedBox2::SetTriangleOriented

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle2AxisAlignedBox2.h, строка 58 · function

```
void UE::Geometry::TIntrTriangle2AxisAlignedBox2::SetTriangleOriented(const bool bIsOrientedIn)
```

Выполняет присваивание bTriangleIsOriented из bIsOrientedIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–61

```
60 Записывает в bTriangleIsOriented значение bIsOrientedIn
```

<a id="sym-1436813"></a>

## UE::Geometry::TIntrTriangle2AxisAlignedBox2::SetBox

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle2AxisAlignedBox2.h, строка 62 · function

```
void UE::Geometry::TIntrTriangle2AxisAlignedBox2::SetBox(const TAxisAlignedBox2<Real> & BoxIn)
```

Выполняет присваивание Box из BoxIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–66

```
65 Записывает в Box значение BoxIn
```

<a id="sym-1436814"></a>

## UE::Geometry::TIntrTriangle2AxisAlignedBox2::Test

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle2AxisAlignedBox2.h, строка 69 · function

```
bool UE::Geometry::TIntrTriangle2AxisAlignedBox2::Test()
```

AST · строки 69–126

```
71 Объявляет — TAxisAlignedBox2<Real> TriBox(Triangle.V[0], Triangle.V[0]);
72 Вызывает TriBox.Contain(Triangle.V[1])
73 Вызывает TriBox.Contain(Triangle.V[2])
75 Если (!TriBox.Intersects(Box))
78   Возвращает false
81 Объявляет — Real OrientationSign = 1;
82 Объявляет — Real SignedArea = Triangle.SignedArea();
83 Если (SignedArea < 0)
85   Если (bTriangleIsOriented && SignedArea < -TMathUtil<Real>::ZeroTolerance)
88     Возвращает false
90   Записывает в OrientationSign значение -1
94 Объявляет — auto BoxOutsideEdge = [this](TVector2<Real> EdgeVertex, TVector2<Real> EdgePerp) { for (int32 CornerIdx = 0; CornerIdx < 4; CornerIdx++) { bool bOutside = EdgePerp.Dot(Box.GetCorner(CornerIdx) - EdgeVertex) > 0; if (!bOutside) { return false; } } return true; };
108 Цикл — for (int32 LeadVert = 0, PrevVert = 2; LeadVert < 3; PrevVert = LeadVert++)
110   Объявляет — TVector2<Real> Edge = Triangle.V[LeadVert] - Triangle.V[PrevVert];
111   Объявляет — Real SquaredEdgeLen = Edge.SquaredLength();
112   Если (SquaredEdgeLen < TMathUtil<Real>::ZeroTolerance)
114     Переходит к следующей итерации — continue;
117   Если (BoxOutsideEdge(Triangle.V[LeadVert], PerpCW(Edge) * OrientationSign))
120     Возвращает false
125 Возвращает true
```

<a id="sym-1436815"></a>

## UE::Geometry::TIntrTriangle2AxisAlignedBox2::Test::__anonbf71870f0102

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle2AxisAlignedBox2.h, строка 95 · function

```
UE::Geometry::TIntrTriangle2AxisAlignedBox2::Test::__anonbf71870f0102(TVector2<Real> EdgeVertex, TVector2<Real> EdgePerp)
```

Лямбда AST · строки 95–105

```
94 Захват лямбды — [this]
96 Цикл — for (int32 CornerIdx = 0; CornerIdx < 4; CornerIdx++)
98   Объявляет — bool bOutside = EdgePerp.Dot(Box.GetCorner(CornerIdx) - EdgeVertex) > 0;
99   Если (!bOutside)
101     Возвращает false
104 Возвращает true
```

<a id="sym-1436816"></a>

## UE::Geometry::TIntrTriangle2Triangle2::IsSimpleIntersection

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle2Triangle2.h, строка 34 · function

```
bool UE::Geometry::TIntrTriangle2Triangle2::IsSimpleIntersection()
```

AST · строки 34–37

```
36 Возвращает Result == EIntersectionResult::Intersects && Type == EIntersectionType::Point
```

<a id="sym-1436817"></a>

## UE::Geometry::TIntrTriangle2Triangle2::TIntrTriangle2Triangle2

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle2Triangle2.h, строка 43 · function

```
UE::Geometry::TIntrTriangle2Triangle2::TIntrTriangle2Triangle2()
```

AST · строки 43–44

```
44 Пустое тело функции.
```

<a id="sym-1436818"></a>

## UE::Geometry::TIntrTriangle2Triangle2::TIntrTriangle2Triangle2

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle2Triangle2.h, строка 45 · function

```
UE::Geometry::TIntrTriangle2Triangle2::TIntrTriangle2Triangle2(TTriangle2<Real> T0,TTriangle2<Real> T1)
```

AST · строки 45–47

```
45 Инициализирует — : Triangle0(T0), Triangle1(T1)
46 Пустое тело функции.
```

<a id="sym-1436819"></a>

## UE::Geometry::TIntrTriangle2Triangle2::GetTriangle0

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle2Triangle2.h, строка 49 · function

```
TTriangle2<Real> UE::Geometry::TIntrTriangle2Triangle2::GetTriangle0() const
```

AST · строки 49–52

```
51 Возвращает Triangle0
```

<a id="sym-1436820"></a>

## UE::Geometry::TIntrTriangle2Triangle2::GetTriangle1

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle2Triangle2.h, строка 53 · function

```
TTriangle2<Real> UE::Geometry::TIntrTriangle2Triangle2::GetTriangle1() const
```

AST · строки 53–56

```
55 Возвращает Triangle1
```

<a id="sym-1436821"></a>

## UE::Geometry::TIntrTriangle2Triangle2::SetTriangle0

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle2Triangle2.h, строка 57 · function

```
void UE::Geometry::TIntrTriangle2Triangle2::SetTriangle0(const TTriangle2<Real> & Triangle0In)
```

AST · строки 57–61

```
59 Записывает в Result значение EIntersectionResult::NotComputed
60 Записывает в Triangle0 значение Triangle0In
```

<a id="sym-1436822"></a>

## UE::Geometry::TIntrTriangle2Triangle2::SetTriangle1

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle2Triangle2.h, строка 62 · function

```
void UE::Geometry::TIntrTriangle2Triangle2::SetTriangle1(const TTriangle2<Real> & Triangle1In)
```

AST · строки 62–66

```
64 Записывает в Result значение EIntersectionResult::NotComputed
65 Записывает в Triangle1 значение Triangle1In
```

<a id="sym-1436823"></a>

## UE::Geometry::TIntrTriangle2Triangle2::Test

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle2Triangle2.h, строка 68 · function

```
bool UE::Geometry::TIntrTriangle2Triangle2::Test()
```

AST · строки 68–99

```
70 Объявляет — int i0, i1;
71 Объявляет — TVector2<Real> dir;
74 Цикл — for (i0 = 0, i1 = 2; i0 < 3; i1 = i0++)
77   Записывает в dir.X значение Triangle0.V[i0].Y - Triangle0.V[i1].Y
78   Записывает в dir.Y значение Triangle0.V[i1].X - Triangle0.V[i0].X
79   Если (WhichSide(Triangle1, Triangle0.V[i1], dir) > 0)
82     Возвращает false
87 Цикл — for (i0 = 0, i1 = 2; i0 < 3; i1 = i0++)
90   Записывает в dir.X значение Triangle1.V[i0].Y - Triangle1.V[i1].Y
91   Записывает в dir.Y значение Triangle1.V[i1].X - Triangle1.V[i0].X
92   Если (WhichSide(Triangle0, Triangle1.V[i1], dir) > 0)
94     Возвращает false
98 Возвращает true
```

<a id="sym-1436824"></a>

## UE::Geometry::TIntrTriangle2Triangle2::Compute

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle2Triangle2.h, строка 105 · function

```
TIntrTriangle2Triangle2 * UE::Geometry::TIntrTriangle2Triangle2::Compute()
```

AST · строки 105–109

```
107 Вызывает Find()
108 Возвращает this
```

<a id="sym-1436825"></a>

## UE::Geometry::TIntrTriangle2Triangle2::Find

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle2Triangle2.h, строка 112 · function

```
bool UE::Geometry::TIntrTriangle2Triangle2::Find()
```

AST · строки 112–157

```
114 Если (Result != EIntersectionResult::NotComputed)
116   Возвращает (Result == EIntersectionResult::Intersects)
121 Записывает в Quantity значение 3
122 Цикл — for (int i = 0; i < 3; ++i)
124   Записывает в Points[i] значение Triangle1.V[i]
127 Цикл — for (int i1 = 2, i0 = 0; i0 < 3; i1 = i0++)
130   Объявляет — TVector2<Real> N( Triangle0.V[i1].Y - Triangle0.V[i0].Y, Triangle0.V[i0].X - Triangle0.V[i1].X);
133   Объявляет — double c = N.Dot(Triangle0.V[i1]);
134   Вызывает ClipConvexPolygonAgainstLine(N, c, Quantity, Points)
135   Если (Quantity == 0)
138     Записывает в Type значение EIntersectionType::Empty
140   Иначе
140     Если (Quantity == 1)
142       Записывает в Type значение EIntersectionType::Point
144     Иначе
144       Если (Quantity == 2)
146         Записывает в Type значение EIntersectionType::Segment
148       Иначе
150         Записывает в Type значение EIntersectionType::Polygon
154 Записывает в Result значение (Type != EIntersectionType::Empty) ? EIntersectionResult::Intersects : EIntersectionResult::NoIntersection
156 Возвращает (Result == EIntersectionResult::Intersects)
```

<a id="sym-1436826"></a>

## UE::Geometry::TIntrTriangle2Triangle2::WhichSide

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle2Triangle2.h, строка 162 · function

```
int UE::Geometry::TIntrTriangle2Triangle2::WhichSide(const TTriangle2<Real> & V,const TVector2<Real> & P,const TVector2<Real> & D)
```

AST · строки 162–191

```
168 Объявляет — int positive = 0, negative = 0, zero = 0;
169 Цикл — for (int i = 0; i < 3; ++i)
171   Объявляет — double t = D.Dot(V.V[i] - P);
172   Если (t > (double)0)
174     Операция — ++positive
176   Иначе
176     Если (t < (double)0)
178       Операция — ++negative
180     Иначе
182       Операция — ++zero
185   Если (positive > 0 && negative > 0)
187     Возвращает 0
190 Возвращает (zero == 0 ? (positive > 0 ? 1 : -1) : 0)
```

<a id="sym-1436827"></a>

## UE::Geometry::TIntrTriangle2Triangle2::ClipConvexPolygonAgainstLine

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle2Triangle2.h, строка 197 · function

```
void UE::Geometry::TIntrTriangle2Triangle2::ClipConvexPolygonAgainstLine(const TVector2<Real> & N,double c,int & quantity,TVector2<Real> V[6])
```

AST · строки 197–314

```
203 Объявляет — int positive = 0, negative = 0, pIndex = -1;
204 Объявляет — double test[6];
205 Объявляет — int i;
206 Цикл — for (i = 0; i < quantity; ++i)
208   Записывает в test[i] значение N.Dot(V[i]) - c
209   Если (test[i] > (double)0)
211     Операция — positive++
212     Если (pIndex < 0)
214       Записывает в pIndex значение i
217   Иначе
217     Если (test[i] < (double)0)
219       Операция — negative++
223 Если (positive > 0)
225   Если (negative > 0)
228     Объявляет — TVector2<Real> CV[6];
229     Объявляет — int cQuantity = 0, cur, prv;
230     Объявляет — double t;
232     Если (pIndex > 0)
235       Записывает в cur значение pIndex
236       Записывает в prv значение cur - 1
237       Записывает в t значение test[cur] / (test[cur] - test[prv])
238       Записывает в CV[cQuantity++] значение V[cur] + t * (V[prv] - V[cur])
241       Цикл с условием — while (cur < quantity && test[cur] >(double)0)
243         Записывает в CV[cQuantity++] значение V[cur++]
247       Если (cur < quantity)
249         Записывает в prv значение cur - 1
251       Иначе
253         Записывает в cur значение 0
254         Записывает в prv значение quantity - 1
256       Записывает в t значение test[cur] / (test[cur] - test[prv])
257       Записывает в CV[cQuantity++] значение V[cur] + t * (V[prv] - V[cur])
259     Иначе
262       Записывает в cur значение 0
263       Цикл с условием — while (cur < quantity && test[cur] >(double)0)
265         Записывает в CV[cQuantity++] значение V[cur++]
269       Записывает в prv значение cur - 1
270       Записывает в t значение test[cur] / (test[cur] - test[prv])
271       Записывает в CV[cQuantity++] значение V[cur] + t * (V[prv] - V[cur])
274       Цикл с условием — while (cur < quantity && test[cur] <= (double)0)
276         Операция — ++cur
280       Если (cur < quantity)
282         Записывает в prv значение cur - 1
283         Записывает в t значение test[cur] / (test[cur] - test[prv])
284         Записывает в CV[cQuantity++] значение V[cur] + t * (V[prv] - V[cur])
287         Цикл с условием — while (cur < quantity && test[cur] >(double)0)
289           Записывает в CV[cQuantity++] значение V[cur++]
292       Иначе
295         Записывает в prv значение quantity - 1
296         Записывает в t значение test[0] / (test[0] - test[prv])
297         Записывает в CV[cQuantity++] значение V[0] + t * (V[prv] - V[0])
301     Записывает в quantity значение cQuantity
302     Цикл — for (int Idx = 0; Idx < cQuantity; Idx++)
304       Записывает в V[Idx] значение CV[Idx]
309 Иначе
312   Записывает в quantity значение 0
```

<a id="sym-1436828"></a>

## UE::Geometry::TIntrTriangle3Triangle3::TIntrTriangle3Triangle3

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle3Triangle3.h, строка 56 · function

```
UE::Geometry::TIntrTriangle3Triangle3::TIntrTriangle3Triangle3()
```

AST · строки 56–57

```
57 Пустое тело функции.
```

<a id="sym-1436829"></a>

## UE::Geometry::TIntrTriangle3Triangle3::TIntrTriangle3Triangle3

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle3Triangle3.h, строка 58 · function

```
UE::Geometry::TIntrTriangle3Triangle3::TIntrTriangle3Triangle3(const TTriangle3<Real> & T0,const TTriangle3<Real> & T1)
```

AST · строки 58–62

```
60 Записывает в Triangle0 значение T0
61 Записывает в Triangle1 значение T1
```

<a id="sym-1436830"></a>

## UE::Geometry::TIntrTriangle3Triangle3::SetResult

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle3Triangle3.h, строка 67 · function

```
void UE::Geometry::TIntrTriangle3Triangle3::SetResult(const TVector<Real> & A,const TVector<Real> & B)
```

AST · строки 67–74

```
69 Записывает в Result значение EIntersectionResult::Intersects
70 Записывает в Type значение EIntersectionType::Segment
71 Записывает в Points[0] значение A
72 Записывает в Points[1] значение B
73 Записывает в Quantity значение 2
```

<a id="sym-1436831"></a>

## UE::Geometry::TIntrTriangle3Triangle3::SetResultNone

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle3Triangle3.h, строка 79 · function

```
void UE::Geometry::TIntrTriangle3Triangle3::SetResultNone()
```

AST · строки 79–84

```
81 Записывает в Result значение EIntersectionResult::NoIntersection
82 Записывает в Type значение EIntersectionType::Empty
83 Записывает в Quantity значение 0
```

<a id="sym-1436832"></a>

## UE::Geometry::TIntrTriangle3Triangle3::SetResult

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle3Triangle3.h, строка 89 · function

```
void UE::Geometry::TIntrTriangle3Triangle3::SetResult(bool IsIntersecting)
```

AST · строки 89–94

```
91 Записывает в Result значение IsIntersecting ? EIntersectionResult::Intersects : EIntersectionResult::NoIntersection
92 Записывает в Type значение IsIntersecting ? EIntersectionType::Unknown : EIntersectionType::Empty
93 Записывает в Quantity значение 0
```

<a id="sym-1436833"></a>

## UE::Geometry::TIntrTriangle3Triangle3::GetTriangle0

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle3Triangle3.h, строка 96 · function

```
TTriangle3<Real> UE::Geometry::TIntrTriangle3Triangle3::GetTriangle0() const
```

AST · строки 96–99

```
98 Возвращает Triangle0
```

<a id="sym-1436834"></a>

## UE::Geometry::TIntrTriangle3Triangle3::GetTriangle1

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle3Triangle3.h, строка 100 · function

```
TTriangle3<Real> UE::Geometry::TIntrTriangle3Triangle3::GetTriangle1() const
```

AST · строки 100–103

```
102 Возвращает Triangle1
```

<a id="sym-1436835"></a>

## UE::Geometry::TIntrTriangle3Triangle3::GetReportCoplanarIntersection

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle3Triangle3.h, строка 104 · function

```
bool UE::Geometry::TIntrTriangle3Triangle3::GetReportCoplanarIntersection() const
```

AST · строки 104–107

```
106 Возвращает bReportCoplanarIntersection
```

<a id="sym-1436836"></a>

## UE::Geometry::TIntrTriangle3Triangle3::GetTolerance

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle3Triangle3.h, строка 108 · function

```
Real UE::Geometry::TIntrTriangle3Triangle3::GetTolerance() const
```

AST · строки 108–111

```
110 Возвращает Tolerance
```

<a id="sym-1436837"></a>

## UE::Geometry::TIntrTriangle3Triangle3::SetTriangle0

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle3Triangle3.h, строка 112 · function

```
void UE::Geometry::TIntrTriangle3Triangle3::SetTriangle0(const TTriangle3<Real> & Triangle0In)
```

AST · строки 112–116

```
114 Записывает в Result значение EIntersectionResult::NotComputed
115 Записывает в Triangle0 значение Triangle0In
```

<a id="sym-1436838"></a>

## UE::Geometry::TIntrTriangle3Triangle3::SetTriangle1

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle3Triangle3.h, строка 117 · function

```
void UE::Geometry::TIntrTriangle3Triangle3::SetTriangle1(const TTriangle3<Real> & Triangle1In)
```

AST · строки 117–121

```
119 Записывает в Result значение EIntersectionResult::NotComputed
120 Записывает в Triangle1 значение Triangle1In
```

<a id="sym-1436839"></a>

## UE::Geometry::TIntrTriangle3Triangle3::SetReportCoplanarIntersection

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle3Triangle3.h, строка 122 · function

```
void UE::Geometry::TIntrTriangle3Triangle3::SetReportCoplanarIntersection(bool bReportCoplanarIntersectionIn)
```

AST · строки 122–126

```
124 Записывает в Result значение EIntersectionResult::NotComputed
125 Записывает в bReportCoplanarIntersection значение bReportCoplanarIntersectionIn
```

<a id="sym-1436840"></a>

## UE::Geometry::TIntrTriangle3Triangle3::SetTolerance

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle3Triangle3.h, строка 127 · function

```
void UE::Geometry::TIntrTriangle3Triangle3::SetTolerance(Real ToleranceIn)
```

AST · строки 127–131

```
129 Записывает в Result значение EIntersectionResult::NotComputed
130 Записывает в Tolerance значение ToleranceIn
```

<a id="sym-1436841"></a>

## UE::Geometry::TIntrTriangle3Triangle3::Compute

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle3Triangle3.h, строка 133 · function

```
TIntrTriangle3Triangle3 * UE::Geometry::TIntrTriangle3Triangle3::Compute()
```

AST · строки 133–137

```
135 Вызывает Find()
136 Возвращает this
```

<a id="sym-1436842"></a>

## UE::Geometry::TIntrTriangle3Triangle3::Find

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle3Triangle3.h, строка 140 · function

```
bool UE::Geometry::TIntrTriangle3Triangle3::Find()
```

AST · строки 140–278

```
142 Если (Result != EIntersectionResult::NotComputed)
144   Возвращает (Result != EIntersectionResult::NoIntersection)
150 Записывает в Result значение EIntersectionResult::NoIntersection
153 Объявляет — int i, iM, iP;
156 Объявляет — TPlane3<Real> Plane0(Triangle0.V[0], Triangle0.V[1], Triangle0.V[2]);
158 Если (Plane0.Normal == TVector<Real>::Zero())
162   Объявляет — TPlane3<Real> Plane1(Triangle1.V[0], Triangle1.V[1], Triangle1.V[2]);
163   Если (Plane1.Normal != TVector<Real>::Zero())
166     Объявляет — TIntrTriangle3Triangle3<Real> SwappedTrisIntr(Triangle1, Triangle0);
167     Записывает в SwappedTrisIntr.Tolerance значение Tolerance
168     Записывает в SwappedTrisIntr.bReportCoplanarIntersection значение bReportCoplanarIntersection
169     Объявляет — bool bRes = SwappedTrisIntr.Find();
171     Записывает в Result значение SwappedTrisIntr.Result
172     Записывает в Type значение SwappedTrisIntr.Type
173     Записывает в Quantity значение SwappedTrisIntr.Quantity
174     Цикл — for (int PtIdx = 0; PtIdx < 6; PtIdx++)
176       Записывает в Points[PtIdx] значение SwappedTrisIntr.Points[PtIdx]
178     Возвращает bRes
180   Иначе
183     Возвращает false
189 Объявляет — int pos1, neg1, zero1;
190 Объявляет — FIndex3i sign1;
191 Объявляет — TVector<Real> dist1;
192 Вызывает TrianglePlaneRelations(Triangle1, Plane0, dist1, sign1, pos1, neg1, zero1, Tolerance)
194 Если (pos1 == 3 || neg1 == 3)
197   Возвращает false
200 Если (zero1 == 3)
203   Если (bReportCoplanarIntersection)
205     Возвращает GetCoplanarIntersection(Plane0, Triangle0, Triangle1)
207   Возвращает false
211 Если (pos1 == 0 || neg1 == 0)
213   Если (zero1 == 2)
216     Цикл — for (i = 0; i < 3; ++i)
218       Если (sign1[i] != 0)
220         Записывает в iM значение (i + 2) % 3
221         Записывает в iP значение (i + 1) % 3
222         Возвращает IntersectsSegment(Plane0, Triangle0, Triangle1.V[iM], Triangle1.V[iP])
226   Иначе
229     Цикл — for (i = 0; i < 3; ++i)
231       Если (sign1[i] == 0)
233         Возвращает ContainsPoint(Triangle0, Plane0, Triangle1.V[i])
242 Объявляет — Real t;
243 Объявляет — TVector<Real> intr0, intr1;
244 Если (zero1 == 0)
246   Объявляет — int iSign = (pos1 == 1 ? +1 : -1);
247   Цикл — for (i = 0; i < 3; ++i)
249     Если (sign1[i] == iSign)
251       Записывает в iM значение (i + 2) % 3
252       Записывает в iP значение (i + 1) % 3
253       Записывает в t значение dist1[i] / (dist1[i] - dist1[iM])
254       Записывает в intr0 значение Triangle1.V[i] + t * (Triangle1.V[iM] - Triangle1.V[i])
255       Записывает в t значение dist1[i] / (dist1[i] - dist1[iP])
256       Записывает в intr1 значение Triangle1.V[i] + t * (Triangle1.V[iP] - Triangle1.V[i])
257       Возвращает IntersectsSegment(Plane0, Triangle0, intr0, intr1)
263 Цикл — for (i = 0; i < 3; ++i)
265   Если (sign1[i] == 0)
267     Записывает в iM значение (i + 2) % 3
268     Записывает в iP значение (i + 1) % 3
269     Записывает в t значение dist1[iM] / (dist1[iM] - dist1[iP])
270     Записывает в intr0 значение Triangle1.V[iM] + t * (Triangle1.V[iP] - Triangle1.V[iM])
271     Возвращает IntersectsSegment(Plane0, Triangle0, Triangle1.V[i], intr0)
276 Вызывает ensure(false)
277 Возвращает false
```

<a id="sym-1436843"></a>

## UE::Geometry::TIntrTriangle3Triangle3::Test

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle3Triangle3.h, строка 281 · function

```
bool UE::Geometry::TIntrTriangle3Triangle3::Test()
```

AST · строки 281–382

```
284 Объявляет — TVector<Real> E0[3];
285 Записывает в E0[0] значение Triangle0.V[1] - Triangle0.V[0]
286 Записывает в E0[1] значение Triangle0.V[2] - Triangle0.V[1]
287 Записывает в E0[2] значение Triangle0.V[0] - Triangle0.V[2]
290 Объявляет — TVector<Real> N0 = UnitCross(E0[0], E0[1]);
293 Объявляет — Real N0dT0V0 = N0.Dot(Triangle0.V[0]);
294 Объявляет — Real min1, max1;
295 Вызывает ProjectOntoAxis(Triangle1, N0, min1, max1)
296 Если (N0dT0V0 < min1 - Tolerance || N0dT0V0 > max1 + Tolerance)
298   Возвращает false
302 Объявляет — TVector<Real> E1[3];
303 Записывает в E1[0] значение Triangle1.V[1] - Triangle1.V[0]
304 Записывает в E1[1] значение Triangle1.V[2] - Triangle1.V[1]
305 Записывает в E1[2] значение Triangle1.V[0] - Triangle1.V[2]
308 Объявляет — TVector<Real> N1 = UnitCross(E1[0], E1[1]);
310 Объявляет — TVector<Real> dir;
311 Объявляет — Real min0, max0;
312 Объявляет — int i0, i1;
314 Объявляет — TVector<Real> N0xN1 = UnitCross(N0, N1);
315 Если (N0xN1.Dot(N0xN1) >= Tolerance)
321   Объявляет — Real N1dT1V0 = N1.Dot(Triangle1.V[0]);
322   Вызывает ProjectOntoAxis(Triangle0, N1, min0, max0)
323   Если (N1dT1V0 < min0 - Tolerance || N1dT1V0 > max0 + Tolerance)
325     Возвращает false
329   Цикл — for (i1 = 0; i1 < 3; ++i1)
331     Цикл — for (i0 = 0; i0 < 3; ++i0)
333       Записывает в dir значение UnitCross(E0[i0], E1[i1])
334       Вызывает ProjectOntoAxis(Triangle0, dir, min0, max0)
335       Вызывает ProjectOntoAxis(Triangle1, dir, min1, max1)
336       Если (max0 < min1 - Tolerance || max1 < min0 - Tolerance)
338         Возвращает false
344   Записывает в Type значение EIntersectionType::Unknown
346 Иначе
348   Если (!bReportCoplanarIntersection)
350     Возвращает false
354   Цикл — for (i0 = 0; i0 < 3; ++i0)
356     Записывает в dir значение UnitCross(N0, E0[i0])
357     Вызывает ProjectOntoAxis(Triangle0, dir, min0, max0)
358     Вызывает ProjectOntoAxis(Triangle1, dir, min1, max1)
359     Если (max0 < min1 - Tolerance || max1 < min0 - Tolerance)
361       Возвращает false
366   Цикл — for (i1 = 0; i1 < 3; ++i1)
368     Записывает в dir значение UnitCross(N1, E1[i1])
369     Вызывает ProjectOntoAxis(Triangle0, dir, min0, max0)
370     Вызывает ProjectOntoAxis(Triangle1, dir, min1, max1)
371     Если (max0 < min1 - Tolerance || max1 < min0 - Tolerance)
373       Возвращает false
378   Записывает в Type значение EIntersectionType::Plane
381 Возвращает true
```

<a id="sym-1436844"></a>

## UE::Geometry::TIntrTriangle3Triangle3::Intersects

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle3Triangle3.h, строка 386 · function

```
bool UE::Geometry::TIntrTriangle3Triangle3::Intersects(const TTriangle3<Real> & Triangle0,const TTriangle3<Real> & Triangle1,Real Tolerance=TMathUtil<Real>::ZeroTolerance)
```

AST · строки 386–466

```
389 Объявляет — TVector<Real> E0[3];
390 Записывает в E0[0] значение Triangle0.V[1] - Triangle0.V[0]
391 Записывает в E0[1] значение Triangle0.V[2] - Triangle0.V[1]
392 Записывает в E0[2] значение Triangle0.V[0] - Triangle0.V[2]
395 Объявляет — TVector<Real> N0 = UnitCross(E0[0], E0[1]);
398 Объявляет — Real N0dT0V0 = N0.Dot(Triangle0.V[0]);
399 Объявляет — Real min1, max1;
400 Вызывает ProjectOntoAxis(Triangle1, N0, min1, max1)
401 Если (N0dT0V0 < min1-Tolerance || N0dT0V0 > max1+Tolerance)
402   Возвращает false
406 Объявляет — TVector<Real> E1[3];
407 Записывает в E1[0] значение Triangle1.V[1] - Triangle1.V[0]
408 Записывает в E1[1] значение Triangle1.V[2] - Triangle1.V[1]
409 Записывает в E1[2] значение Triangle1.V[0] - Triangle1.V[2]
412 Объявляет — TVector<Real> N1 = UnitCross(E1[0], E1[1]);
414 Объявляет — TVector<Real> dir;
415 Объявляет — Real min0, max0;
416 Объявляет — int i0, i1;
418 Объявляет — TVector<Real> N0xN1 = UnitCross(N0, N1);
419 Если (N0xN1.Dot(N0xN1) >= Tolerance)
424   Объявляет — Real N1dT1V0 = N1.Dot(Triangle1.V[0]);
425   Вызывает ProjectOntoAxis(Triangle0, N1, min0, max0)
426   Если (N1dT1V0 < min0 - Tolerance || N1dT1V0 > max0 + Tolerance)
427     Возвращает false
431   Цикл — for (i1 = 0; i1 < 3; ++i1)
432     Цикл — for (i0 = 0; i0 < 3; ++i0)
433       Записывает в dir значение UnitCross(E0[i0], E1[i1])
434       Вызывает ProjectOntoAxis(Triangle0, dir, min0, max0)
435       Вызывает ProjectOntoAxis(Triangle1, dir, min1, max1)
436       Если (max0 < min1 - Tolerance || max1 < min0 - Tolerance)
437         Возвращает false
443 Иначе
445   Цикл — for (i0 = 0; i0 < 3; ++i0)
446     Записывает в dir значение UnitCross(N0, E0[i0])
447     Вызывает ProjectOntoAxis(Triangle0, dir, min0, max0)
448     Вызывает ProjectOntoAxis(Triangle1, dir, min1, max1)
449     Если (max0 < min1 - Tolerance || max1 < min0 - Tolerance)
450       Возвращает false
455   Цикл — for (i1 = 0; i1 < 3; ++i1)
456     Записывает в dir значение UnitCross(N1, E1[i1])
457     Вызывает ProjectOntoAxis(Triangle0, dir, min0, max0)
458     Вызывает ProjectOntoAxis(Triangle1, dir, min1, max1)
459     Если (max0 < min1 - Tolerance || max1 < min0 - Tolerance)
460       Возвращает false
465 Возвращает true
```

<a id="sym-1436845"></a>

## UE::Geometry::TIntrTriangle3Triangle3::ProjectOntoAxis

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle3Triangle3.h, строка 471 · function

```
void UE::Geometry::TIntrTriangle3Triangle3::ProjectOntoAxis(const TTriangle3<Real> & triangle,const TVector<Real> & axis,Real & fmin,Real & fmax)
```

AST · строки 471–497

```
473 Объявляет — Real dot0 = axis.Dot(triangle.V[0]);
474 Объявляет — Real dot1 = axis.Dot(triangle.V[1]);
475 Объявляет — Real dot2 = axis.Dot(triangle.V[2]);
477 Записывает в fmin значение dot0
478 Записывает в fmax значение fmin
480 Если (dot1 < fmin)
482   Записывает в fmin значение dot1
484 Иначе
484   Если (dot1 > fmax)
486     Записывает в fmax значение dot1
489 Если (dot2 < fmin)
491   Записывает в fmin значение dot2
493 Иначе
493   Если (dot2 > fmax)
495     Записывает в fmax значение dot2
```

<a id="sym-1436846"></a>

## UE::Geometry::TIntrTriangle3Triangle3::TrianglePlaneRelations

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle3Triangle3.h, строка 501 · function

```
void UE::Geometry::TIntrTriangle3Triangle3::TrianglePlaneRelations(const TTriangle3<Real> & triangle,const TPlane3<Real> & plane,TVector<Real> & distance,FIndex3i & sign,int & positive,int & negative,int & zero,Real Tolerance)
```

AST · строки 501–529

```
507 Записывает в positive значение 0
508 Записывает в negative значение 0
509 Записывает в zero значение 0
510 Цикл — for (int i = 0; i < 3; ++i)
512   Записывает в distance[i] значение plane.DistanceTo(triangle.V[i])
513   Если (distance[i] > Tolerance)
515     Записывает в sign[i] значение 1
516     Операция — positive++
518   Иначе
518     Если (distance[i] < -Tolerance)
520       Записывает в sign[i] значение -1
521       Операция — negative++
523     Иначе
525       Записывает в sign[i] значение 0
526       Операция — zero++
```

<a id="sym-1436847"></a>

## UE::Geometry::TIntrTriangle3Triangle3::IntersectTriangleWithCoplanarSegment

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle3Triangle3.h, строка 545 · function

```
int UE::Geometry::TIntrTriangle3Triangle3::IntersectTriangleWithCoplanarSegment(const TPlane3<Real> & plane,const TTriangle3<Real> & triangle,const TVector<Real> & end0,const TVector<Real> & end1,TVector<Real> & OutA,TVector<Real> & OutB,Real Tolerance)
```

AST · строки 545–671

```
555 Объявляет — int maxNormal = 0;
556 Объявляет — Real fmax = FMath::Abs(plane.Normal.X);
557 Объявляет — Real absMax = FMath::Abs(plane.Normal.Y);
558 Если (absMax > fmax)
560   Записывает в maxNormal значение 1
561   Записывает в fmax значение absMax
563 Записывает в absMax значение FMath::Abs(plane.Normal.Z)
564 Если (absMax > fmax)
565   Записывает в maxNormal значение 2
568 Объявляет — TTriangle2<Real> projTri;
569 Объявляет — TVector2<Real> projEnd0, projEnd1;
570 Объявляет — int i;
572 Если (maxNormal == 0)
575   Цикл — for (i = 0; i < 3; ++i)
577     Записывает в projTri.V[i] значение GetYZ(triangle.V[i])
579   Записывает в projEnd0.X значение end0.Y
580   Записывает в projEnd0.Y значение end0.Z
581   Записывает в projEnd1.X значение end1.Y
582   Записывает в projEnd1.Y значение end1.Z
584 Иначе
584   Если (maxNormal == 1)
587     Цикл — for (i = 0; i < 3; ++i)
589       Записывает в projTri.V[i] значение GetXZ(triangle.V[i])
591     Записывает в projEnd0.X значение end0.X
592     Записывает в projEnd0.Y значение end0.Z
593     Записывает в projEnd1.X значение end1.X
594     Записывает в projEnd1.Y значение end1.Z
596   Иначе
599     Цикл — for (i = 0; i < 3; ++i)
601       Записывает в projTri.V[i] значение GetXY(triangle.V[i])
603     Записывает в projEnd0.X значение end0.X
604     Записывает в projEnd0.Y значение end0.Y
605     Записывает в projEnd1.X значение end1.X
606     Записывает в projEnd1.Y значение end1.Y
609 Объявляет — TSegment2<Real> projSeg(projEnd0, projEnd1);
610 Объявляет — TIntrSegment2Triangle2<Real> calc(projSeg, projTri);
611 Если (!calc.Find(Tolerance))
613   Возвращает 0
616 Объявляет — int Quantity = 0;
618 Объявляет — TVector2<Real> intr[2];
619 Если (calc.Type == EIntersectionType::Segment)
621   Записывает в Quantity значение 2
622   Записывает в intr[0] значение calc.Point0
623   Записывает в intr[1] значение calc.Point1
625 Иначе
627   Вызывает checkSlow(calc.Type == EIntersectionType::Point)
629   Записывает в Quantity значение 1
630   Записывает в intr[0] значение calc.Point0
633 Объявляет — TVector<Real>* OutPts[2]{ &OutA, &OutB };
636 Если (maxNormal == 0)
638   Объявляет — Real invNX = ((Real)1) / plane.Normal.X;
639   Цикл — for (i = 0; i < Quantity; ++i)
641     Объявляет — Real y = intr[i].X;
642     Объявляет — Real z = intr[i].Y;
643     Объявляет — Real x = invNX * (plane.Constant - plane.Normal.Y * y - plane.Normal.Z * z);
644     Записывает в *OutPts[i] значение TVector<Real>(x, y, z)
647 Иначе
647   Если (maxNormal == 1)
649     Объявляет — Real invNY = ((Real)1) / plane.Normal.Y;
650     Цикл — for (i = 0; i < Quantity; ++i)
652       Объявляет — Real x = intr[i].X;
653       Объявляет — Real z = intr[i].Y;
654       Объявляет — Real y = invNY * (plane.Constant - plane.Normal.X * x - plane.Normal.Z * z);
655       Записывает в *OutPts[i] значение TVector<Real>(x, y, z)
658   Иначе
660     Объявляет — Real invNZ = ((Real)1) / plane.Normal.Z;
661     Цикл — for (i = 0; i < Quantity; ++i)
663       Объявляет — Real x = intr[i].X;
664       Объявляет — Real y = intr[i].Y;
665       Объявляет — Real z = invNZ * (plane.Constant - plane.Normal.X * x - plane.Normal.Y * y);
666       Записывает в *OutPts[i] значение TVector<Real>(x, y, z)
670 Возвращает Quantity
```

<a id="sym-1436848"></a>

## UE::Geometry::TIntrTriangle3Triangle3::ContainsPoint

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle3Triangle3.h, строка 677 · function

```
bool UE::Geometry::TIntrTriangle3Triangle3::ContainsPoint(const TTriangle3<Real> & triangle,const TPlane3<Real> & plane,const TVector<Real> & point)
```

AST · строки 677–713

```
686 Объявляет — TVector<Real> U0, U1;
687 Вызывает VectorUtil::MakePerpVectors(plane.Normal, U0, U1)
692 Объявляет — TVector<Real> PmV0 = point - triangle.V[0];
693 Объявляет — TVector<Real> V1mV0 = triangle.V[1] - triangle.V[0];
694 Объявляет — TVector<Real> V2mV0 = triangle.V[2] - triangle.V[0];
697 Объявляет — TVector2<Real> ProjP(U0.Dot(PmV0), U1.Dot(PmV0));
700 Объявляет — TTriangle2<Real> ProjT(TVector2<Real>::Zero(), TVector2<Real>(U0.Dot(V1mV0), U1.Dot(V1mV0)), TVector2<Real>(U0.Dot(V2mV0), U1.Dot(V2mV0)));
703 Если (ProjT.IsInsideOrOn_Oriented(ProjP) <= 0)
705   Записывает в Result значение EIntersectionResult::Intersects
706   Записывает в Type значение EIntersectionType::Point
707   Записывает в Quantity значение 1
708   Записывает в Points[0] значение point
709   Возвращает true
712 Возвращает false
```

<a id="sym-1436849"></a>

## UE::Geometry::TIntrTriangle3Triangle3::IntersectsSegment

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle3Triangle3.h, строка 716 · function

```
bool UE::Geometry::TIntrTriangle3Triangle3::IntersectsSegment(const TPlane3<Real> & plane,const TTriangle3<Real> & triangle,const TVector<Real> & end0,const TVector<Real> & end1)
```

AST · строки 716–731

```
718 Записывает в Quantity значение IntersectTriangleWithCoplanarSegment(plane, triangle, end0, end1, Points[0], Points[1], Tolerance)
719 Если (Quantity > 0)
721   Записывает в Result значение EIntersectionResult::Intersects
722   Записывает в Type значение Quantity == 2 ? EIntersectionType::Segment : EIntersectionType::Point
723   Возвращает true
725 Иначе
727   Записывает в Result значение EIntersectionResult::NoIntersection
728   Записывает в Type значение EIntersectionType::Empty
729   Возвращает false
```

<a id="sym-1436850"></a>

## UE::Geometry::TIntrTriangle3Triangle3::GetCoplanarIntersection

Source/Runtime/GeometryCore/Public/Intersection/IntrTriangle3Triangle3.h, строка 736 · function

```
bool UE::Geometry::TIntrTriangle3Triangle3::GetCoplanarIntersection(const TPlane3<Real> & plane,const TTriangle3<Real> & tri0,const TTriangle3<Real> & tri1)
```

AST · строки 736–852

```
740 Объявляет — int maxNormal = 0;
741 Объявляет — Real fmax = FMath::Abs(plane.Normal.X);
742 Объявляет — Real absMax = FMath::Abs(plane.Normal.Y);
743 Если (absMax > fmax)
745   Записывает в maxNormal значение 1
746   Записывает в fmax значение absMax
748 Записывает в absMax значение FMath::Abs(plane.Normal.Z)
749 Если (absMax > fmax)
751   Записывает в maxNormal значение 2
754 Объявляет — TTriangle2<Real> projTri0, projTri1;
755 Объявляет — int i;
757 Если (maxNormal == 0)
760   Цикл — for (i = 0; i < 3; ++i)
762     Записывает в projTri0.V[i] значение GetYZ(tri0.V[i])
763     Записывает в projTri1.V[i] значение GetYZ(tri1.V[i])
766 Иначе
766   Если (maxNormal == 1)
769     Цикл — for (i = 0; i < 3; ++i)
771       Записывает в projTri0.V[i] значение GetXZ(tri0.V[i])
772       Записывает в projTri1.V[i] значение GetXZ(tri1.V[i])
775   Иначе
778     Цикл — for (i = 0; i < 3; ++i)
780       Записывает в projTri0.V[i] значение GetXY(tri0.V[i])
781       Записывает в projTri1.V[i] значение GetXY(tri1.V[i])
786 Объявляет — TVector2<Real> save;
787 Объявляет — TVector2<Real> edge0 = projTri0.V[1] - projTri0.V[0];
788 Объявляет — TVector2<Real> edge1 = projTri0.V[2] - projTri0.V[0];
789 Если (DotPerp(edge0, edge1) < (Real)0)
792   Записывает в save значение projTri0.V[1]
793   Записывает в projTri0.V[1] значение projTri0.V[2]
794   Записывает в projTri0.V[2] значение save
797 Записывает в edge0 значение projTri1.V[1] - projTri1.V[0]
798 Записывает в edge1 значение projTri1.V[2] - projTri1.V[0]
799 Если (DotPerp(edge0, edge1) < (Real)0)
802   Записывает в save значение projTri1.V[1]
803   Записывает в projTri1.V[1] значение projTri1.V[2]
804   Записывает в projTri1.V[2] значение save
807 Объявляет — TIntrTriangle2Triangle2<Real> intr(projTri0, projTri1);
808 Если (!intr.Find())
810   Возвращает false
814 Записывает в Quantity значение intr.Quantity
815 Если (maxNormal == 0)
817   Объявляет — Real invNX = ((Real)1) / plane.Normal.X;
818   Цикл — for (i = 0; i < Quantity; i++)
820     Объявляет — Real y = intr.Points[i].X;
821     Объявляет — Real z = intr.Points[i].Y;
822     Объявляет — Real x = invNX * (plane.Constant - plane.Normal.Y * y - plane.Normal.Z * z);
823     Записывает в Points[i] значение TVector<Real>(x, y, z)
826 Иначе
826   Если (maxNormal == 1)
828     Объявляет — Real invNY = ((Real)1) / plane.Normal.Y;
829     Цикл — for (i = 0; i < Quantity; i++)
831       Объявляет — Real x = intr.Points[i].X;
832       Объявляет — Real z = intr.Points[i].Y;
833       Объявляет — Real y = invNY * (plane.Constant - plane.Normal.X * x - plane.Normal.Z * z);
834       Записывает в Points[i] значение TVector<Real>(x, y, z)
837   Иначе
839     Объявляет — Real invNZ = ((Real)1) / plane.Normal.Z;
840     Цикл — for (i = 0; i < Quantity; i++)
842       Объявляет — Real x = intr.Points[i].X;
843       Объявляет — Real y = intr.Points[i].Y;
844       Объявляет — Real z = invNZ * (plane.Constant - plane.Normal.X * x - plane.Normal.Y * y);
845       Записывает в Points[i] значение TVector<Real>(x, y, z)
849 Записывает в Result значение EIntersectionResult::Intersects
850 Записывает в Type значение EIntersectionType::Polygon
851 Возвращает true
```

<a id="sym-1436851"></a>

## UE::Geometry::TLine2::TLine2

Source/Runtime/GeometryCore/Public/LineTypes.h, строка 33 · function

```
UE::Geometry::TLine2::TLine2()
```

AST · строки 33–37

```
35 Записывает в Origin значение TVector2<T>::Zero()
36 Записывает в Direction значение TVector2<T>::UnitX()
```

<a id="sym-1436852"></a>

## UE::Geometry::TLine2::TLine2

Source/Runtime/GeometryCore/Public/LineTypes.h, строка 42 · function

```
UE::Geometry::TLine2::TLine2(const TVector2<T> & OriginIn,const TVector2<T> & DirectionIn)
```

AST · строки 42–45

```
43 Инициализирует — : Origin(OriginIn), Direction(DirectionIn)
44 Пустое тело функции.
```

<a id="sym-1436853"></a>

## UE::Geometry::TLine2::FromPoints

Source/Runtime/GeometryCore/Public/LineTypes.h, строка 51 · function

```
TLine2<T> UE::Geometry::TLine2::FromPoints(const TVector2<T> & Point0,const TVector2<T> & Point1)
```

AST · строки 51–54

```
53 Возвращает TLine2<T>(Point0, Normalized(Point1 - Point0) )
```

<a id="sym-1436854"></a>

## UE::Geometry::TLine2::PointAt

Source/Runtime/GeometryCore/Public/LineTypes.h, строка 60 · function

```
TVector2<T> UE::Geometry::TLine2::PointAt(T LineParameter) const
```

AST · строки 60–63

```
62 Возвращает Origin + LineParameter * Direction
```

<a id="sym-1436855"></a>

## UE::Geometry::TLine2::Project

Source/Runtime/GeometryCore/Public/LineTypes.h, строка 69 · function

```
T UE::Geometry::TLine2::Project(const TVector2<T> & QueryPoint) const
```

AST · строки 69–72

```
71 Возвращает (QueryPoint - Origin).Dot(Direction)
```

<a id="sym-1436856"></a>

## UE::Geometry::TLine2::DistanceSquared

Source/Runtime/GeometryCore/Public/LineTypes.h, строка 77 · function

```
T UE::Geometry::TLine2::DistanceSquared(const TVector2<T> & QueryPoint) const
```

AST · строки 77–82

```
79 Объявляет — T ParameterT = (QueryPoint - Origin).Dot(Direction);
80 Объявляет — TVector2<T> proj = Origin + ParameterT * Direction;
81 Возвращает (proj - QueryPoint).SquaredLength()
```

<a id="sym-1436857"></a>

## UE::Geometry::TLine2::NearestPoint

Source/Runtime/GeometryCore/Public/LineTypes.h, строка 87 · function

```
TVector2<T> UE::Geometry::TLine2::NearestPoint(const TVector2<T> & QueryPoint) const
```

AST · строки 87–91

```
89 Объявляет — T ParameterT = (QueryPoint - Origin).Dot(Direction);
90 Возвращает Origin + ParameterT * Direction
```

<a id="sym-1436858"></a>

## UE::Geometry::TLine2::WhichSide

Source/Runtime/GeometryCore/Public/LineTypes.h, строка 97 · function

```
int UE::Geometry::TLine2::WhichSide(const TVector2<T> & QueryPoint,T OnLineTolerance=0) const
```

AST · строки 97–105

```
99 Объявляет — T x0 = QueryPoint.X - Origin.X;
100 Объявляет — T y0 = QueryPoint.Y - Origin.Y;
101 Объявляет — T x1 = Direction.X;
102 Объявляет — T y1 = Direction.Y;
103 Объявляет — T det = x0 * y1 - x1 * y0;
104 Возвращает (det > OnLineTolerance ? +1 : (det < -OnLineTolerance ? -1 : 0))
```

<a id="sym-1436859"></a>

## UE::Geometry::TLine2::IntersectionPoint

Source/Runtime/GeometryCore/Public/LineTypes.h, строка 115 · function

```
bool UE::Geometry::TLine2::IntersectionPoint(const TLine2<T> & OtherLine,TVector2<T> & IntersectionPointOut,T ParallelDotTolerance=TMathUtil<T>::ZeroTolerance) const
```

AST · строки 115–130

```
118 Объявляет — TVector2<T> diff = OtherLine.Origin - Origin;
119 Объявляет — T D0DotPerpD1 = DotPerp(Direction, OtherLine.Direction);
120 Если (TMathUtil<T>::Abs(D0DotPerpD1) > ParallelDotTolerance)
122   Объявляет — T invD0DotPerpD1 = ((T)1) / D0DotPerpD1;
123   Объявляет — T diffDotPerpD1 = DotPerp(diff, OtherLine.Direction);
124   Объявляет — T s = diffDotPerpD1 * invD0DotPerpD1;
125   Записывает в IntersectionPointOut значение Origin + s * Direction
126   Возвращает true
129 Возвращает false
```

<a id="sym-1436860"></a>

## UE::Geometry::TLine3::TLine3

Source/Runtime/GeometryCore/Public/LineTypes.h, строка 158 · function

```
UE::Geometry::TLine3::TLine3()
```

AST · строки 158–162

```
160 Записывает в Origin значение TVector<T>::Zero()
161 Записывает в Direction значение TVector<T>::UnitX()
```

<a id="sym-1436861"></a>

## UE::Geometry::TLine3::TLine3

Source/Runtime/GeometryCore/Public/LineTypes.h, строка 167 · function

```
UE::Geometry::TLine3::TLine3(const TVector<T> & OriginIn,const TVector<T> & DirectionIn)
```

AST · строки 167–170

```
168 Инициализирует — : Origin(OriginIn), Direction(DirectionIn)
169 Пустое тело функции.
```

<a id="sym-1436862"></a>

## UE::Geometry::TLine3::FromPoints

Source/Runtime/GeometryCore/Public/LineTypes.h, строка 176 · function

```
TLine3<T> UE::Geometry::TLine3::FromPoints(const TVector<T> & Point0,const TVector<T> & Point1)
```

AST · строки 176–179

```
178 Возвращает TLine3<T>(Point0, Normalized(Point1 - Point0) )
```

<a id="sym-1436863"></a>

## UE::Geometry::TLine3::PointAt

Source/Runtime/GeometryCore/Public/LineTypes.h, строка 185 · function

```
TVector<T> UE::Geometry::TLine3::PointAt(T LineParameter) const
```

AST · строки 185–188

```
187 Возвращает Origin + LineParameter * Direction
```

<a id="sym-1436864"></a>

## UE::Geometry::TLine3::Project

Source/Runtime/GeometryCore/Public/LineTypes.h, строка 194 · function

```
T UE::Geometry::TLine3::Project(const TVector<T> & QueryPoint) const
```

AST · строки 194–197

```
196 Возвращает (QueryPoint - Origin).Dot(Direction)
```

<a id="sym-1436865"></a>

## UE::Geometry::TLine3::DistanceSquared

Source/Runtime/GeometryCore/Public/LineTypes.h, строка 202 · function

```
T UE::Geometry::TLine3::DistanceSquared(const TVector<T> & QueryPoint) const
```

AST · строки 202–207

```
204 Объявляет — T t = (QueryPoint - Origin).Dot(Direction);
205 Объявляет — TVector<T> proj = Origin + t * Direction;
206 Возвращает (proj - QueryPoint).SquaredLength()
```

<a id="sym-1436866"></a>

## UE::Geometry::TLine3::NearestPoint

Source/Runtime/GeometryCore/Public/LineTypes.h, строка 212 · function

```
TVector<T> UE::Geometry::TLine3::NearestPoint(const TVector<T> & QueryPoint) const
```

AST · строки 212–216

```
214 Объявляет — T ParameterT = (QueryPoint - Origin).Dot(Direction);
215 Возвращает Origin + ParameterT * Direction
```

<a id="sym-1436867"></a>

## TMathUtil::IsNaN

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 152 · prototype

```
bool TMathUtil::IsNaN(const RealType Value)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436899)

<a id="sym-1436868"></a>

## TMathUtil::IsFinite

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 153 · prototype

```
bool TMathUtil::IsFinite(const RealType Value)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436900)

<a id="sym-1436869"></a>

## TMathUtil::Abs

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 154 · prototype

```
RealType TMathUtil::Abs(const RealType Value)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436901)

<a id="sym-1436870"></a>

## TMathUtil::Clamp

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 155 · prototype

```
RealType TMathUtil::Clamp(const RealType Value,const RealType ClampMin,const RealType ClampMax)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436902)

<a id="sym-1436871"></a>

## TMathUtil::Sign

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 156 · prototype

```
RealType TMathUtil::Sign(const RealType Value)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436904)

<a id="sym-1436872"></a>

## TMathUtil::SignAsInt

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 157 · prototype

```
int32 TMathUtil::SignAsInt(const RealType Value)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436903)

<a id="sym-1436873"></a>

## TMathUtil::SignNonZero

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 158 · prototype

```
RealType TMathUtil::SignNonZero(const RealType Value)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436905)

<a id="sym-1436874"></a>

## TMathUtil::Max

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 159 · prototype

```
RealType TMathUtil::Max(const RealType A,const RealType B)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436906)

<a id="sym-1436875"></a>

## TMathUtil::Max3

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 160 · prototype

```
RealType TMathUtil::Max3(const RealType A,const RealType B,const RealType C)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436907)

<a id="sym-1436876"></a>

## TMathUtil::Max3Index

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 161 · prototype

```
int32 TMathUtil::Max3Index(const RealType A,const RealType B,const RealType C)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436908)

<a id="sym-1436877"></a>

## TMathUtil::Min

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 162 · prototype

```
RealType TMathUtil::Min(const RealType A,const RealType B)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436909)

<a id="sym-1436878"></a>

## TMathUtil::Min3

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 163 · prototype

```
RealType TMathUtil::Min3(const RealType A,const RealType B,const RealType C)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436910)

<a id="sym-1436879"></a>

## TMathUtil::Min3Index

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 164 · prototype

```
int32 TMathUtil::Min3Index(const RealType A,const RealType B,const RealType C)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436911)

<a id="sym-1436880"></a>

## TMathUtil::MinMax

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 166 · prototype

```
void TMathUtil::MinMax(RealType A,RealType B,RealType C,RealType & MinOut,RealType & MaxOut)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436912)

Комментарий исходника

```
compute min and max of a,b,c with max 3 comparisons (sometimes 2)
```

<a id="sym-1436881"></a>

## TMathUtil::SmoothMin

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 168 · prototype

```
RealType TMathUtil::SmoothMin(RealType A,RealType B,RealType BlendExtent)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436913)

Комментарий исходника

```
Uses a quadratic blend to smooth the min transition when A and B are less than BlendExtent apart.
```

<a id="sym-1436882"></a>

## TMathUtil::SmoothMax

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 170 · prototype

```
RealType TMathUtil::SmoothMax(RealType A,RealType B,RealType BlendExtent)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436914)

Комментарий исходника

```
Uses a quadratic blend to smooth the max transition when A and B are less than BlendExtent apart.
```

<a id="sym-1436883"></a>

## TMathUtil::Sqrt

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 171 · prototype

```
RealType TMathUtil::Sqrt(const RealType Value)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436915)

<a id="sym-1436884"></a>

## TMathUtil::Cbrt

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 173 · prototype

```
RealType TMathUtil::Cbrt(const RealType Value)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436916)

Комментарий исходника

```
Compute cube root
```

<a id="sym-1436885"></a>

## TMathUtil::Tan

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 174 · prototype

```
RealType TMathUtil::Tan(const RealType Value)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436917)

<a id="sym-1436886"></a>

## TMathUtil::Atan2

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 175 · prototype

```
RealType TMathUtil::Atan2(const RealType ValueY,const RealType ValueX)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436918)

<a id="sym-1436887"></a>

## TMathUtil::Sin

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 176 · prototype

```
RealType TMathUtil::Sin(const RealType Value)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436919)

<a id="sym-1436888"></a>

## TMathUtil::Cos

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 177 · prototype

```
RealType TMathUtil::Cos(const RealType Value)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436920)

<a id="sym-1436889"></a>

## TMathUtil::ACos

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 178 · prototype

```
RealType TMathUtil::ACos(const RealType Value)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436921)

<a id="sym-1436890"></a>

## TMathUtil::Floor

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 179 · prototype

```
RealType TMathUtil::Floor(const RealType Value)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436922)

<a id="sym-1436891"></a>

## TMathUtil::Ceil

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 180 · prototype

```
RealType TMathUtil::Ceil(const RealType Value)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436923)

<a id="sym-1436892"></a>

## TMathUtil::Round

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 181 · prototype

```
RealType TMathUtil::Round(const RealType Value)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436924)

<a id="sym-1436893"></a>

## TMathUtil::Pow

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 182 · prototype

```
RealType TMathUtil::Pow(const RealType Value,const RealType Power)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436925)

<a id="sym-1436894"></a>

## TMathUtil::Exp

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 183 · prototype

```
RealType TMathUtil::Exp(const RealType Power)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436926)

<a id="sym-1436895"></a>

## TMathUtil::Log

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 184 · prototype

```
RealType TMathUtil::Log(const RealType Value)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436927)

<a id="sym-1436896"></a>

## TMathUtil::Lerp

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 185 · prototype

```
RealType TMathUtil::Lerp(const RealType A,const RealType B,RealType Alpha)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436928)

<a id="sym-1436897"></a>

## TMathUtil::Atan2Positive

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 191 · prototype

```
RealType TMathUtil::Atan2Positive(const RealType Y,const RealType X)
```

[Разбор связанной реализации](symbols-1437.md#sym-1436929)

Комментарий исходника

```
@return result of Atan2 shifted to [0,2pi]  (normal ATan2 returns in range [-pi,pi])
```

<a id="sym-1436898"></a>

## TMathUtil::TMathUtil

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 194 · prototype

```
TMathUtil::TMathUtil()
```

Явное объявление · строки 194–194

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1436899"></a>

## TMathUtil::IsNaN

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 201 · function

```
bool TMathUtil::IsNaN(const RealType Value)
```

Возвращает результат std::isnan с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает std::isnan(Value)
```

<a id="sym-1436900"></a>

## TMathUtil::IsFinite

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 208 · function

```
bool TMathUtil::IsFinite(const RealType Value)
```

Возвращает результат std::isfinite с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает std::isfinite(Value)
```

<a id="sym-1436901"></a>

## TMathUtil::Abs

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 215 · function

```
RealType TMathUtil::Abs(const RealType Value)
```

AST · строки 215–218

```
217 Возвращает (Value >= (RealType)0) ? Value : -Value
```

<a id="sym-1436902"></a>

## TMathUtil::Clamp

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 222 · function

```
RealType TMathUtil::Clamp(const RealType Value,const RealType ClampMin,const RealType ClampMax)
```

AST · строки 222–225

```
224 Возвращает (Value < ClampMin) ? ClampMin : ((Value > ClampMax) ? ClampMax : Value)
```

<a id="sym-1436903"></a>

## TMathUtil::SignAsInt

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 228 · function

```
int32 TMathUtil::SignAsInt(const RealType Value)
```

AST · строки 228–231

```
230 Возвращает (Value > (RealType)0) ? 1 : ((Value < (RealType)0) ? -1 : 0)
```

<a id="sym-1436904"></a>

## TMathUtil::Sign

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 234 · function

```
RealType TMathUtil::Sign(const RealType Value)
```

AST · строки 234–237

```
236 Возвращает (RealType)SignAsInt(Value)
```

<a id="sym-1436905"></a>

## TMathUtil::SignNonZero

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 240 · function

```
RealType TMathUtil::SignNonZero(const RealType Value)
```

AST · строки 240–243

```
242 Возвращает (Value < (RealType)0) ? (RealType)-1 : (RealType)1
```

<a id="sym-1436906"></a>

## TMathUtil::Max

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 246 · function

```
RealType TMathUtil::Max(const RealType A,const RealType B)
```

AST · строки 246–249

```
248 Возвращает (A >= B) ? A : B
```

<a id="sym-1436907"></a>

## TMathUtil::Max3

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 252 · function

```
RealType TMathUtil::Max3(const RealType A,const RealType B,const RealType C)
```

AST · строки 252–255

```
254 Возвращает Max(Max(A, B), C)
```

<a id="sym-1436908"></a>

## TMathUtil::Max3Index

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 258 · function

```
int32 TMathUtil::Max3Index(const RealType A,const RealType B,const RealType C)
```

AST · строки 258–268

```
260 Если (A >= B)
262   Возвращает (A >= C) ? 0 : 2
264 Иначе
266   Возвращает (B >= C) ? 1 : 2
```

<a id="sym-1436909"></a>

## TMathUtil::Min

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 271 · function

```
RealType TMathUtil::Min(const RealType A,const RealType B)
```

AST · строки 271–274

```
273 Возвращает (A <= B) ? A : B
```

<a id="sym-1436910"></a>

## TMathUtil::Min3

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 277 · function

```
RealType TMathUtil::Min3(const RealType A,const RealType B,const RealType C)
```

AST · строки 277–280

```
279 Возвращает Min(Min(A, B), C)
```

<a id="sym-1436911"></a>

## TMathUtil::Min3Index

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 283 · function

```
int32 TMathUtil::Min3Index(const RealType A,const RealType B,const RealType C)
```

AST · строки 283–293

```
285 Если (A <= B)
287   Возвращает (A <= C) ? 0 : 2
289 Иначе
291   Возвращает (B <= C) ? 1 : 2
```

<a id="sym-1436912"></a>

## TMathUtil::MinMax

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 297 · function

```
void TMathUtil::MinMax(RealType A,RealType B,RealType C,RealType & MinOut,RealType & MaxOut)
```

AST · строки 297–315

```
299 Если (A < B)
300   Если (A < C)
301     Записывает в MinOut значение A
301     Записывает в MaxOut значение TMathUtil<RealType>::Max(B, C)
303   Иначе
304     Записывает в MinOut значение C
304     Записывает в MaxOut значение B
307 Иначе
308   Если (A > C)
309     Записывает в MaxOut значение A
309     Записывает в MinOut значение TMathUtil<RealType>::Min(B, C)
311   Иначе
312     Записывает в MinOut значение B
312     Записывает в MaxOut значение C
```

<a id="sym-1436913"></a>

## TMathUtil::SmoothMin

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 318 · function

```
RealType TMathUtil::SmoothMin(RealType A,RealType B,RealType BlendExtent)
```

AST · строки 318–327

```
320 Если (BlendExtent == 0)
322   Возвращает Min(A, B)
325 Объявляет — double H = (BlendExtent + B - A) / 2;
326 Возвращает Min(B - H * Clamp(H / BlendExtent, 0.0, 1.0), A)
```

<a id="sym-1436914"></a>

## TMathUtil::SmoothMax

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 330 · function

```
RealType TMathUtil::SmoothMax(RealType A,RealType B,RealType BlendExtent)
```

AST · строки 330–339

```
332 Если (BlendExtent == 0)
334   Возвращает Max(A, B)
337 Объявляет — double H = (BlendExtent + A - B) / 2;
338 Возвращает Max(B + H * Clamp(H / BlendExtent, 0.0, 1.0), A)
```

<a id="sym-1436915"></a>

## TMathUtil::Sqrt

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 342 · function

```
RealType TMathUtil::Sqrt(const RealType Value)
```

Возвращает результат sqrt с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–345

```
344 Возвращает sqrt(Value)
```

<a id="sym-1436916"></a>

## TMathUtil::Cbrt

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 348 · function

```
RealType TMathUtil::Cbrt(const RealType Value)
```

Возвращает результат cbrt с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–351

```
350 Возвращает cbrt(Value)
```

<a id="sym-1436917"></a>

## TMathUtil::Tan

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 354 · function

```
RealType TMathUtil::Tan(const RealType Value)
```

Возвращает результат tan с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–357

```
356 Возвращает tan(Value)
```

<a id="sym-1436918"></a>

## TMathUtil::Atan2

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 360 · function

```
RealType TMathUtil::Atan2(const RealType ValueY,const RealType ValueX)
```

Возвращает результат atan2 с аргументами ValueY, ValueX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает atan2(ValueY, ValueX)
```

<a id="sym-1436919"></a>

## TMathUtil::Sin

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 366 · function

```
RealType TMathUtil::Sin(const RealType Value)
```

Возвращает результат sin с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает sin(Value)
```

<a id="sym-1436920"></a>

## TMathUtil::Cos

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 372 · function

```
RealType TMathUtil::Cos(const RealType Value)
```

Возвращает результат cos с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–375

```
374 Возвращает cos(Value)
```

<a id="sym-1436921"></a>

## TMathUtil::ACos

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 378 · function

```
RealType TMathUtil::ACos(const RealType Value)
```

Возвращает результат acos с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–381

```
380 Возвращает acos(Value)
```

<a id="sym-1436922"></a>

## TMathUtil::Floor

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 384 · function

```
RealType TMathUtil::Floor(const RealType Value)
```

Возвращает результат floor с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–387

```
386 Возвращает floor(Value)
```

<a id="sym-1436923"></a>

## TMathUtil::Ceil

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 390 · function

```
RealType TMathUtil::Ceil(const RealType Value)
```

Возвращает результат ceil с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает ceil(Value)
```

<a id="sym-1436924"></a>

## TMathUtil::Round

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 396 · function

```
RealType TMathUtil::Round(const RealType Value)
```

Возвращает результат round с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–399

```
398 Возвращает round(Value)
```

<a id="sym-1436925"></a>

## TMathUtil::Pow

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 402 · function

```
RealType TMathUtil::Pow(const RealType Value,const RealType Power)
```

Возвращает результат pow с аргументами Value, Power. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–405

```
404 Возвращает pow(Value, Power)
```

<a id="sym-1436926"></a>

## TMathUtil::Exp

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 408 · function

```
RealType TMathUtil::Exp(const RealType Power)
```

Возвращает результат exp с аргументами Power. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–411

```
410 Возвращает exp(Power)
```

<a id="sym-1436927"></a>

## TMathUtil::Log

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 414 · function

```
RealType TMathUtil::Log(const RealType Power)
```

Возвращает результат log с аргументами Power. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–417

```
416 Возвращает log(Power)
```

<a id="sym-1436928"></a>

## TMathUtil::Lerp

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 422 · function

```
RealType TMathUtil::Lerp(const RealType A,const RealType B,RealType Alpha)
```

AST · строки 422–426

```
424 Записывает в Alpha значение Clamp(Alpha, (RealType)0, (RealType)1)
425 Возвращает ((RealType)1 - Alpha)*A + (Alpha)*B
```

<a id="sym-1436929"></a>

## TMathUtil::Atan2Positive

Source/Runtime/GeometryCore/Public/MathUtil.h, строка 429 · function

```
RealType TMathUtil::Atan2Positive(const RealType Y,const RealType X)
```

AST · строки 429–438

```
432 Объявляет — RealType Theta = TMathUtil<RealType>::Atan2(Y, X);
433 Если (Theta < 0)
435   Возвращает ((RealType)2 * TMathUtil<RealType>::Pi) + Theta
437 Возвращает Theta
```

<a id="sym-1436930"></a>

## UE::Geometry::TMatrix3::TMatrix3

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 22 · function

```
UE::Geometry::TMatrix3::TMatrix3()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-1436931"></a>

## UE::Geometry::TMatrix3::TMatrix3

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 26 · function

```
UE::Geometry::TMatrix3::TMatrix3(RealType ConstantValue)
```

AST · строки 26–31

```
28 Записывает в Row0 значение TVector<RealType>(ConstantValue, ConstantValue, ConstantValue)
29 Записывает в Row1 значение Row0
30 Записывает в Row2 значение Row0
```

<a id="sym-1436932"></a>

## UE::Geometry::TMatrix3::TMatrix3

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 33 · function

```
UE::Geometry::TMatrix3::TMatrix3(RealType Diag0,RealType Diag1,RealType Diag2)
```

AST · строки 33–38

```
35 Записывает в Row0 значение TVector<RealType>(Diag0, 0, 0)
36 Записывает в Row1 значение TVector<RealType>(0, Diag1, 0)
37 Записывает в Row2 значение TVector<RealType>(0, 0, Diag2)
```

<a id="sym-1436933"></a>

## UE::Geometry::TMatrix3::TMatrix3

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 44 · function

```
UE::Geometry::TMatrix3::TMatrix3(const UE::Math::TVector<RealType> & U,const UE::Math::TVector<RealType> & V)
```

AST · строки 44–49

```
45 Инициализирует — : Row0(U.X * V.X, U.X * V.Y, U.X * V.Z), Row1(U.Y * V.X, U.Y * V.Y, U.Y * V.Z), Row2(U.Z * V.X, U.Z * V.Y, U.Z * V.Z)
48 Пустое тело функции.
```

<a id="sym-1436934"></a>

## UE::Geometry::TMatrix3::TMatrix3

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 51 · function

```
UE::Geometry::TMatrix3::TMatrix3(RealType M00,RealType M01,RealType M02,RealType M10,RealType M11,RealType M12,RealType M20,RealType M21,RealType M22)
```

AST · строки 51–56

```
52 Инициализирует — : Row0(M00, M01, M02), Row1(M10, M11, M12), Row2(M20, M21, M22)
55 Пустое тело функции.
```

<a id="sym-1436935"></a>

## UE::Geometry::TMatrix3::TMatrix3

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 58 · function

```
UE::Geometry::TMatrix3::TMatrix3(const UE::Math::TVector<RealType> & V1,const UE::Math::TVector<RealType> & V2,const UE::Math::TVector<RealType> & V3,bool bRows)
```

AST · строки 58–72

```
60 Если (bRows)
62   Записывает в Row0 значение V1
63   Записывает в Row1 значение V2
64   Записывает в Row2 значение V3
66 Иначе
68   Записывает в Row0 значение TVector<RealType>(V1.X, V2.X, V3.X)
69   Записывает в Row1 значение TVector<RealType>(V1.Y, V2.Y, V3.Y)
70   Записывает в Row2 значение TVector<RealType>(V1.Z, V2.Z, V3.Z)
```

<a id="sym-1436936"></a>

## UE::Geometry::TMatrix3::TMatrix3

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 75 · function

```
UE::Geometry::TMatrix3::TMatrix3(const TMatrix3<RealType2> & Mat)
```

AST · строки 75–80

```
75 Инициализирует — : Row0(TVector<RealType>{Mat.Row0}), Row1(TVector<RealType>{Mat.Row1}), Row2(TVector<RealType>{Mat.Row2})
79 Пустое тело функции.
```

<a id="sym-1436937"></a>

## UE::Geometry::TMatrix3::Zero

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 82 · function

```
TMatrix3<RealType> UE::Geometry::TMatrix3::Zero()
```

AST · строки 82–85

```
84 Возвращает TMatrix3<RealType>(0)
```

<a id="sym-1436938"></a>

## UE::Geometry::TMatrix3::Identity

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 86 · function

```
TMatrix3<RealType> UE::Geometry::TMatrix3::Identity()
```

AST · строки 86–89

```
88 Возвращает TMatrix3<RealType>(1, 1, 1)
```

<a id="sym-1436939"></a>

## UE::Geometry::TMatrix3::operator ()

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 91 · function

```
RealType UE::Geometry::TMatrix3::operator ()(int Row,int Col) const
```

AST · строки 91–106

```
93 Вызывает check(Row >= 0 && Row < 3 && Col >= 0 && Col < 3)
94 Если (Row == 0)
96   Возвращает Row0[Col]
98 Иначе
98   Если (Row == 1)
100     Возвращает Row1[Col]
102   Иначе
104     Возвращает Row2[Col]
```

<a id="sym-1436940"></a>

## UE::Geometry::TMatrix3::operator *

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 108 · function

```
TMatrix3<RealType> UE::Geometry::TMatrix3::operator *(RealType Scale) const
```

AST · строки 108–114

```
110 Возвращает TMatrix3<RealType>( Row0.X * Scale, Row0.Y * Scale, Row0.Z * Scale, Row1.X * Scale, Row1.Y * Scale, Row1.Z * Scale, Row2.X * Scale, Row2.Y * Scale, Row2.Z * Scale)
```

<a id="sym-1436941"></a>

## UE::Geometry::TMatrix3::operator *

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 116 · function

```
TVector<RealType> UE::Geometry::TMatrix3::operator *(const UE::Math::TVector<RealType> & V) const
```

AST · строки 116–122

```
118 Возвращает TVector<RealType>( Row0.X * V.X + Row0.Y * V.Y + Row0.Z * V.Z, Row1.X * V.X + Row1.Y * V.Y + Row1.Z * V.Z, Row2.X * V.X + Row2.Y * V.Y + Row2.Z * V.Z)
```

<a id="sym-1436942"></a>

## UE::Geometry::TMatrix3::operator *

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 124 · function

```
TMatrix3<RealType> UE::Geometry::TMatrix3::operator *(const TMatrix3<RealType> & Mat2) const
```

AST · строки 124–139

```
126 Объявляет — RealType M00 = Row0.X * Mat2.Row0.X + Row0.Y * Mat2.Row1.X + Row0.Z * Mat2.Row2.X;
127 Объявляет — RealType M01 = Row0.X * Mat2.Row0.Y + Row0.Y * Mat2.Row1.Y + Row0.Z * Mat2.Row2.Y;
128 Объявляет — RealType M02 = Row0.X * Mat2.Row0.Z + Row0.Y * Mat2.Row1.Z + Row0.Z * Mat2.Row2.Z;
130 Объявляет — RealType M10 = Row1.X * Mat2.Row0.X + Row1.Y * Mat2.Row1.X + Row1.Z * Mat2.Row2.X;
131 Объявляет — RealType M11 = Row1.X * Mat2.Row0.Y + Row1.Y * Mat2.Row1.Y + Row1.Z * Mat2.Row2.Y;
132 Объявляет — RealType M12 = Row1.X * Mat2.Row0.Z + Row1.Y * Mat2.Row1.Z + Row1.Z * Mat2.Row2.Z;
134 Объявляет — RealType M20 = Row2.X * Mat2.Row0.X + Row2.Y * Mat2.Row1.X + Row2.Z * Mat2.Row2.X;
135 Объявляет — RealType M21 = Row2.X * Mat2.Row0.Y + Row2.Y * Mat2.Row1.Y + Row2.Z * Mat2.Row2.Y;
136 Объявляет — RealType M22 = Row2.X * Mat2.Row0.Z + Row2.Y * Mat2.Row1.Z + Row2.Z * Mat2.Row2.Z;
138 Возвращает TMatrix3<RealType>(M00, M01, M02, M10, M11, M12, M20, M21, M22)
```

<a id="sym-1436943"></a>

## UE::Geometry::TMatrix3::operator +

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 141 · function

```
TMatrix3<RealType> UE::Geometry::TMatrix3::operator +(const TMatrix3<RealType> & Mat2) const
```

AST · строки 141–144

```
143 Возвращает TMatrix3<RealType>(Row0 + Mat2.Row0, Row1 + Mat2.Row1, Row2 + Mat2.Row2, true)
```

<a id="sym-1436944"></a>

## UE::Geometry::TMatrix3::operator -

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 146 · function

```
TMatrix3<RealType> UE::Geometry::TMatrix3::operator -(const TMatrix3<RealType> & Mat2) const
```

AST · строки 146–149

```
148 Возвращает TMatrix3<RealType>(Row0 - Mat2.Row0, Row1 - Mat2.Row1, Row2 - Mat2.Row2, true)
```

<a id="sym-1436945"></a>

## UE::Geometry::TMatrix3::operator *=

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 151 · function

```
TMatrix3<RealType> & UE::Geometry::TMatrix3::operator *=(const RealType & Scalar)
```

Границы Ctags · строки 151–157

```
153 Обновляет Row0 операцией *= с Scalar
154 Обновляет Row1 операцией *= с Scalar
155 Обновляет Row2 операцией *= с Scalar
156 Возвращает *this
```

<a id="sym-1436946"></a>

## UE::Geometry::TMatrix3::operator +=

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 159 · function

```
TMatrix3<RealType> & UE::Geometry::TMatrix3::operator +=(const TMatrix3<RealType> & Mat2)
```

Границы Ctags · строки 159–165

```
161 Обновляет Row0 операцией += с Mat2.Row0
162 Обновляет Row1 операцией += с Mat2.Row1
163 Обновляет Row2 операцией += с Mat2.Row2
164 Возвращает *this
```

<a id="sym-1436947"></a>

## UE::Geometry::TMatrix3::InnerProduct

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 167 · function

```
RealType UE::Geometry::TMatrix3::InnerProduct(const TMatrix3<RealType> & Mat2) const
```

AST · строки 167–170

```
169 Возвращает Row0.Dot(Mat2.Row0) + Row1.Dot(Mat2.Row1) + Row2.Dot(Mat2.Row2)
```

<a id="sym-1436948"></a>

## UE::Geometry::TMatrix3::Trace

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 172 · function

```
RealType UE::Geometry::TMatrix3::Trace() const
```

AST · строки 172–175

```
174 Возвращает Row0.X + Row1.Y + Row2.Z
```

<a id="sym-1436949"></a>

## UE::Geometry::TMatrix3::Determinant

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 177 · function

```
RealType UE::Geometry::TMatrix3::Determinant() const
```

AST · строки 177–184

```
179 Объявляет — RealType a11 = Row0.X, a12 = Row0.Y, a13 = Row0.Z, a21 = Row1.X, a22 = Row1.Y, a23 = Row1.Z, a31 = Row2.X, a32 = Row2.Y, a33 = Row2.Z;
180 Объявляет — RealType i00 = a33 * a22 - a32 * a23;
181 Объявляет — RealType i01 = -(a33 * a12 - a32 * a13);
182 Объявляет — RealType i02 = a23 * a12 - a22 * a13;
183 Возвращает a11 * i00 + a21 * i01 + a31 * i02
```

<a id="sym-1436950"></a>

## UE::Geometry::TMatrix3::Inverse

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 186 · function

```
TMatrix3<RealType> UE::Geometry::TMatrix3::Inverse() const
```

AST · строки 186–205

```
188 Объявляет — RealType a11 = Row0.X, a12 = Row0.Y, a13 = Row0.Z, a21 = Row1.X, a22 = Row1.Y, a23 = Row1.Z, a31 = Row2.X, a32 = Row2.Y, a33 = Row2.Z;
189 Объявляет — RealType i00 = a33 * a22 - a32 * a23;
190 Объявляет — RealType i01 = -(a33 * a12 - a32 * a13);
191 Объявляет — RealType i02 = a23 * a12 - a22 * a13;
193 Объявляет — RealType i10 = -(a33 * a21 - a31 * a23);
194 Объявляет — RealType i11 = a33 * a11 - a31 * a13;
195 Объявляет — RealType i12 = -(a23 * a11 - a21 * a13);
197 Объявляет — RealType i20 = a32 * a21 - a31 * a22;
198 Объявляет — RealType i21 = -(a32 * a11 - a31 * a12);
199 Объявляет — RealType i22 = a22 * a11 - a21 * a12;
201 Объявляет — RealType det = a11 * i00 + a21 * i01 + a31 * i02;
202 Вызывает ensure(TMathUtil<RealType>::Abs(det) >= TMathUtil<RealType>::Epsilon)
203 Записывает в det значение 1.0 / det
204 Возвращает TMatrix3<RealType>(i00 * det, i01 * det, i02 * det, i10 * det, i11 * det, i12 * det, i20 * det, i21 * det, i22 * det)
```

<a id="sym-1436951"></a>

## UE::Geometry::TMatrix3::Transpose

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 207 · function

```
TMatrix3<RealType> UE::Geometry::TMatrix3::Transpose() const
```

AST · строки 207–213

```
209 Возвращает TMatrix3<RealType>( Row0.X, Row1.X, Row2.X, Row0.Y, Row1.Y, Row2.Y, Row0.Z, Row1.Z, Row2.Z)
```

<a id="sym-1436952"></a>

## UE::Geometry::TMatrix3::TransformByTranspose

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 215 · function

```
UE::Math::TVector<RealType> UE::Geometry::TMatrix3::TransformByTranspose(const UE::Math::TVector<RealType> & V) const
```

AST · строки 215–221

```
217 Возвращает UE::Math::TVector<RealType>( Row0.X * V.X + Row1.X * V.Y + Row2.X * V.Z, Row0.Y * V.X + Row1.Y * V.Y + Row2.Y * V.Z, Row0.Z * V.X + Row1.Z * V.Y + Row2.Z * V.Z)
```

<a id="sym-1436953"></a>

## UE::Geometry::TMatrix3::DeterminantTimesInverseTranspose

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 227 · function

```
TMatrix3<RealType> UE::Geometry::TMatrix3::DeterminantTimesInverseTranspose() const
```

AST · строки 227–244

```
229 Объявляет — RealType a11 = Row0.X, a12 = Row0.Y, a13 = Row0.Z, a21 = Row1.X, a22 = Row1.Y, a23 = Row1.Z, a31 = Row2.X, a32 = Row2.Y, a33 = Row2.Z;
231 Объявляет — RealType i00 = a33 * a22 - a32 * a23;
232 Объявляет — RealType i01 = -(a33 * a12 - a32 * a13);
233 Объявляет — RealType i02 = a23 * a12 - a22 * a13;
235 Объявляет — RealType i10 = -(a33 * a21 - a31 * a23);
236 Объявляет — RealType i11 = a33 * a11 - a31 * a13;
237 Объявляет — RealType i12 = -(a23 * a11 - a21 * a13);
239 Объявляет — RealType i20 = a32 * a21 - a31 * a22;
240 Объявляет — RealType i21 = -(a32 * a11 - a31 * a12);
241 Объявляет — RealType i22 = a22 * a11 - a21 * a12;
243 Возвращает TMatrix3<RealType>(i00, i10, i20, i01, i11, i21, i02, i12, i22)
```

<a id="sym-1436954"></a>

## UE::Geometry::TMatrix3::EpsilonEqual

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 247 · function

```
bool UE::Geometry::TMatrix3::EpsilonEqual(const TMatrix3<RealType> & Mat2,RealType Epsilon) const
```

AST · строки 247–252

```
249 Возвращает VectorUtil::EpsilonEqual(Row0, Mat2.Row0, Epsilon) && VectorUtil::EpsilonEqual(Row1, Mat2.Row1, Epsilon) && VectorUtil::EpsilonEqual(Row2, Mat2.Row2, Epsilon)
```

<a id="sym-1436955"></a>

## UE::Geometry::TMatrix3::AxisAngleR

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 254 · function

```
TMatrix3<RealType> UE::Geometry::TMatrix3::AxisAngleR(const UE::Math::TVector<RealType> & Axis,RealType AngleRad)
```

AST · строки 254–272

```
256 Объявляет — RealType cs = TMathUtil<RealType>::Cos(AngleRad);
257 Объявляет — RealType sn = TMathUtil<RealType>::Sin(AngleRad);
258 Объявляет — RealType oneMinusCos = 1.0 - cs;
259 Объявляет — RealType x2 = Axis[0] * Axis[0];
260 Объявляет — RealType y2 = Axis[1] * Axis[1];
261 Объявляет — RealType z2 = Axis[2] * Axis[2];
262 Объявляет — RealType xym = Axis[0] * Axis[1] * oneMinusCos;
263 Объявляет — RealType xzm = Axis[0] * Axis[2] * oneMinusCos;
264 Объявляет — RealType yzm = Axis[1] * Axis[2] * oneMinusCos;
265 Объявляет — RealType xSin = Axis[0] * sn;
266 Объявляет — RealType ySin = Axis[1] * sn;
267 Объявляет — RealType zSin = Axis[2] * sn;
268 Возвращает TMatrix3<RealType>( x2 * oneMinusCos + cs, xym - zSin, xzm + ySin, xym + zSin, y2 * oneMinusCos + cs, yzm - xSin, xzm - ySin, yzm + xSin, z2 * oneMinusCos + cs)
```

<a id="sym-1436956"></a>

## UE::Geometry::TMatrix3::AxisAngleD

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 274 · function

```
TMatrix3<RealType> UE::Geometry::TMatrix3::AxisAngleD(const UE::Math::TVector<RealType> & Axis,RealType AngleDeg)
```

AST · строки 274–277

```
276 Возвращает AxisAngleR(Axis, TMathUtil<RealType>::DegreesToRadians(AngleDeg))
```

<a id="sym-1436957"></a>

## UE::Geometry::TMatrix2::TMatrix2

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 287 · function

```
UE::Geometry::TMatrix2::TMatrix2()
```

AST · строки 287–289

```
288 Пустое тело функции.
```

<a id="sym-1436958"></a>

## UE::Geometry::TMatrix2::TMatrix2

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 291 · function

```
UE::Geometry::TMatrix2::TMatrix2(RealType ConstantValue)
```

AST · строки 291–294

```
293 Записывает в Row0 значение Row1 = TVector2<RealType>(ConstantValue, ConstantValue)
```

<a id="sym-1436959"></a>

## UE::Geometry::TMatrix2::TMatrix2

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 296 · function

```
UE::Geometry::TMatrix2::TMatrix2(RealType Diag0,RealType Diag1)
```

AST · строки 296–300

```
298 Записывает в Row0 значение TVector2<RealType>(Diag0, 0)
299 Записывает в Row1 значение TVector2<RealType>(0, Diag1)
```

<a id="sym-1436960"></a>

## UE::Geometry::TMatrix2::TMatrix2

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 306 · function

```
UE::Geometry::TMatrix2::TMatrix2(const TVector2<RealType> & U,const TVector2<RealType> & V)
```

AST · строки 306–310

```
307 Инициализирует — : Row0(U.X * V.X, U.X * V.Y), Row1(U.Y * V.X, U.Y * V.Y)
309 Пустое тело функции.
```

<a id="sym-1436961"></a>

## UE::Geometry::TMatrix2::TMatrix2

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 312 · function

```
UE::Geometry::TMatrix2::TMatrix2(RealType M00,RealType M01,RealType M10,RealType M11)
```

AST · строки 312–316

```
313 Инициализирует — : Row0(M00, M01), Row1(M10, M11)
315 Пустое тело функции.
```

<a id="sym-1436962"></a>

## UE::Geometry::TMatrix2::TMatrix2

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 318 · function

```
UE::Geometry::TMatrix2::TMatrix2(const TVector2<RealType> & V1,const TVector2<RealType> & V2,bool bRows)
```

AST · строки 318–330

```
320 Если (bRows)
322   Записывает в Row0 значение V1
323   Записывает в Row1 значение V2
325 Иначе
327   Записывает в Row0 значение TVector2<RealType>(V1.X, V2.X)
328   Записывает в Row1 значение TVector2<RealType>(V1.Y, V2.Y)
```

<a id="sym-1436963"></a>

## UE::Geometry::TMatrix2::Zero

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 332 · function

```
TMatrix2<RealType> UE::Geometry::TMatrix2::Zero()
```

AST · строки 332–335

```
334 Возвращает TMatrix2<RealType>(0)
```

<a id="sym-1436964"></a>

## UE::Geometry::TMatrix2::Identity

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 336 · function

```
TMatrix2<RealType> UE::Geometry::TMatrix2::Identity()
```

AST · строки 336–339

```
338 Возвращает TMatrix2<RealType>(1, 1)
```

<a id="sym-1436965"></a>

## UE::Geometry::TMatrix2::operator ()

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 341 · function

```
RealType UE::Geometry::TMatrix2::operator ()(int Row,int Col) const
```

AST · строки 341–352

```
343 Вызывает check(Row >= 0 && Row < 2 && Col >= 0 && Col < 2)
344 Если (Row == 0)
346   Возвращает Row0[Col]
348 Иначе
350   Возвращает Row1[Col]
```

<a id="sym-1436966"></a>

## UE::Geometry::TMatrix2::operator *

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 354 · function

```
TMatrix2<RealType> UE::Geometry::TMatrix2::operator *(RealType Scale) const
```

AST · строки 354–359

```
356 Возвращает TMatrix2<RealType>( Row0.X * Scale, Row0.Y * Scale, Row1.X * Scale, Row1.Y * Scale)
```

<a id="sym-1436967"></a>

## UE::Geometry::TMatrix2::operator *

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 361 · function

```
TVector2<RealType> UE::Geometry::TMatrix2::operator *(const TVector2<RealType> & V) const
```

AST · строки 361–366

```
363 Возвращает TVector2<RealType>( Row0.X * V.X + Row0.Y * V.Y, Row1.X * V.X + Row1.Y * V.Y)
```

<a id="sym-1436968"></a>

## UE::Geometry::TMatrix2::operator *

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 368 · function

```
TMatrix2<RealType> UE::Geometry::TMatrix2::operator *(const TMatrix2<RealType> & Mat2) const
```

AST · строки 368–377

```
370 Объявляет — RealType M00 = Row0.X * Mat2.Row0.X + Row0.Y * Mat2.Row1.X;
371 Объявляет — RealType M01 = Row0.X * Mat2.Row0.Y + Row0.Y * Mat2.Row1.Y;
373 Объявляет — RealType M10 = Row1.X * Mat2.Row0.X + Row1.Y * Mat2.Row1.X;
374 Объявляет — RealType M11 = Row1.X * Mat2.Row0.Y + Row1.Y * Mat2.Row1.Y;
376 Возвращает TMatrix2<RealType>(M00, M01, M10, M11)
```

<a id="sym-1436969"></a>

## UE::Geometry::TMatrix2::operator +

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 379 · function

```
TMatrix2<RealType> UE::Geometry::TMatrix2::operator +(const TMatrix2<RealType> & Mat2)
```

AST · строки 379–382

```
381 Возвращает TMatrix2<RealType>(Row0 + Mat2.Row0, Row1 + Mat2.Row1, true)
```

<a id="sym-1436970"></a>

## UE::Geometry::TMatrix2::operator -

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 384 · function

```
TMatrix2<RealType> UE::Geometry::TMatrix2::operator -(const TMatrix2<RealType> & Mat2)
```

AST · строки 384–387

```
386 Возвращает TMatrix2<RealType>(Row0 - Mat2.Row0, Row1 - Mat2.Row1, true)
```

<a id="sym-1436971"></a>

## UE::Geometry::TMatrix2::operator *=

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 389 · function

```
TMatrix2<RealType> & UE::Geometry::TMatrix2::operator *=(const RealType & Scalar)
```

Границы Ctags · строки 389–394

```
391 Обновляет Row0 операцией *= с Scalar
392 Обновляет Row1 операцией *= с Scalar
393 Возвращает *this
```

<a id="sym-1436972"></a>

## UE::Geometry::TMatrix2::operator +=

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 396 · function

```
TMatrix2<RealType> & UE::Geometry::TMatrix2::operator +=(const TMatrix2<RealType> & Mat2)
```

Границы Ctags · строки 396–401

```
398 Обновляет Row0 операцией += с Mat2.Row0
399 Обновляет Row1 операцией += с Mat2.Row1
400 Возвращает *this
```

<a id="sym-1436973"></a>

## UE::Geometry::TMatrix2::InnerProduct

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 403 · function

```
RealType UE::Geometry::TMatrix2::InnerProduct(const TMatrix2<RealType> & Mat2) const
```

AST · строки 403–406

```
405 Возвращает Row0.Dot(Mat2.Row0) + Row1.Dot(Mat2.Row1)
```

<a id="sym-1436974"></a>

## UE::Geometry::TMatrix2::Trace

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 408 · function

```
RealType UE::Geometry::TMatrix2::Trace() const
```

AST · строки 408–411

```
410 Возвращает Row0.X + Row1.Y
```

<a id="sym-1436975"></a>

## UE::Geometry::TMatrix2::Determinant

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 413 · function

```
RealType UE::Geometry::TMatrix2::Determinant() const
```

AST · строки 413–416

```
415 Возвращает Row0.X * Row1.Y - Row0.Y * Row1.X
```

<a id="sym-1436976"></a>

## UE::Geometry::TMatrix2::Inverse

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 418 · function

```
TMatrix2<RealType> UE::Geometry::TMatrix2::Inverse() const
```

AST · строки 418–424

```
420 Объявляет — RealType Det = Determinant();
421 Вызывает ensure(TMathUtil<RealType>::Abs(Det) >= TMathUtil<RealType>::Epsilon)
422 Объявляет — RealType DetInv = 1.0 / Det;
423 Возвращает TMatrix2<RealType>(Row1.Y * DetInv, -Row0.Y * DetInv, -Row1.X * DetInv, Row0.X * DetInv)
```

<a id="sym-1436977"></a>

## UE::Geometry::TMatrix2::Transpose

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 426 · function

```
TMatrix2<RealType> UE::Geometry::TMatrix2::Transpose() const
```

AST · строки 426–431

```
428 Возвращает TMatrix2<RealType>( Row0.X, Row1.X, Row0.Y, Row1.Y)
```

<a id="sym-1436978"></a>

## UE::Geometry::TMatrix2::EpsilonEqual

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 433 · function

```
bool UE::Geometry::TMatrix2::EpsilonEqual(const TMatrix2<RealType> & Mat2,RealType Epsilon) const
```

AST · строки 433–437

```
435 Возвращает VectorUtil::EpsilonEqual(Row0, Mat2.Row0, Epsilon) && VectorUtil::EpsilonEqual(Row1, Mat2.Row1, Epsilon)
```

<a id="sym-1436979"></a>

## UE::Geometry::TMatrix2::RotationRad

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 439 · function

```
TMatrix2<RealType> UE::Geometry::TMatrix2::RotationRad(RealType AngleRad)
```

AST · строки 439–444

```
441 Объявляет — RealType cs = TMathUtil<RealType>::Cos(AngleRad);
442 Объявляет — RealType sn = TMathUtil<RealType>::Sin(AngleRad);
443 Возвращает TMatrix2<RealType>(cs, -sn, sn, cs)
```

<a id="sym-1436980"></a>

## UE::Geometry::TMatrix2::RotationDeg

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 446 · function

```
TMatrix2<RealType> UE::Geometry::TMatrix2::RotationDeg(RealType AngleDeg)
```

Возвращает результат RotationRad с аргументами AngleDeg * TMathUtil<RealType>::DegToRad. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–449

```
448 Возвращает RotationRad(AngleDeg * TMathUtil<RealType>::DegToRad)
```

<a id="sym-1436981"></a>

## UE::Geometry::TMatrix2::AxisScale

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 455 · function

```
TMatrix2<RealType> UE::Geometry::TMatrix2::AxisScale(TVector2<RealType> Axis,RealType Scale,bool bNormalizeAxis=true)
```

AST · строки 455–467

```
457 Если (bNormalizeAxis)
459   Вызывает Axis.Normalize()
461 Объявляет — RealType X2 = Axis.X * Axis.X;
462 Объявляет — RealType Y2 = Axis.Y * Axis.Y;
463 Объявляет — RealType XY = Axis.X * Axis.Y;
464 Возвращает TMatrix2<RealType>( Scale * X2 + Y2, Scale * XY - XY, Scale * XY - XY, Scale * Y2 + X2)
```

<a id="sym-1436982"></a>

## UE::Geometry::TMatrix2::GetAngleRad

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 472 · function

```
RealType UE::Geometry::TMatrix2::GetAngleRad()
```

AST · строки 472–475

```
474 Возвращает TMathUtil<RealType>::Atan2(Row1.X, Row0.X)
```

<a id="sym-1436983"></a>

## UE::Geometry::operator *

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 480 · function

```
TMatrix3<RealType> UE::Geometry::operator *(RealType Scale,const TMatrix3<RealType> & Mat)
```

AST · строки 480–486

```
482 Возвращает TMatrix3<RealType>( Mat.Row0.X * Scale, Mat.Row0.Y * Scale, Mat.Row0.Z * Scale, Mat.Row1.X * Scale, Mat.Row1.Y * Scale, Mat.Row1.Z * Scale, Mat.Row2.X * Scale, Mat.Row2.Y * Scale, Mat.Row2.Z * Scale)
```

<a id="sym-1436984"></a>

## UE::Geometry::operator *

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 489 · function

```
TMatrix2<RealType> UE::Geometry::operator *(RealType Scale,const TMatrix2<RealType> & Mat)
```

AST · строки 489–494

```
491 Возвращает TMatrix2<RealType>( Mat.Row0.X * Scale, Mat.Row0.Y * Scale, Mat.Row1.X * Scale, Mat.Row1.Y * Scale)
```

<a id="sym-1436985"></a>

## UE::Geometry::CrossProductMatrix

Source/Runtime/GeometryCore/Public/MatrixTypes.h, строка 498 · function

```
TMatrix3<RealType> UE::Geometry::CrossProductMatrix(const UE::Math::TVector<RealType> & A)
```

AST · строки 498–505

```
500 Объявляет — RealType Zero(0);
502 Возвращает TMatrix3<RealType>( Zero, -A[2], A[1], A[2], Zero, -A[0], -A[1], A[0], Zero)
```

<a id="sym-1436986"></a>

## UE::Geometry::TTriangleMeshAdapter::GetTriVertices

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 35 · function

```
void UE::Geometry::TTriangleMeshAdapter::GetTriVertices(int TID,UE::Math::TVector<RealType> & V0,UE::Math::TVector<RealType> & V1,UE::Math::TVector<RealType> & V2) const
```

AST · строки 35–41

```
37 Объявляет — FIndex3i TriIndices = GetTriangle(TID);
38 Записывает в V0 значение GetVertex(TriIndices.A)
39 Записывает в V1 значение GetVertex(TriIndices.B)
40 Записывает в V2 значение GetVertex(TriIndices.C)
```

<a id="sym-1436987"></a>

## UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::BuildEdgeConnectivity

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 59 · function

```
void UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::BuildEdgeConnectivity(const TriangleMeshAdapterType & InMesh)
```

AST · строки 59–134

```
61 Вызывает EIDtoVIDs.Reset()
62 Вызывает EIDtoTIDs.Reset()
63 Вызывает EIDtoTIDSpillID.Reset()
64 Вызывает SpillIDtoTIDs.Reset()
66 Объявляет — TArray<FLocalIntArray> VIDtoNbrVIDs;
67 Вызывает VIDtoEIDs.SetNum(InMesh.MaxVertexID())
68 Вызывает VIDtoNbrVIDs.SetNum(VIDtoEIDs.Num())
69 Вызывает TIDtoEIDs.SetNum(InMesh.MaxTriangleID())
71 Объявляет — auto AddEdge = [&VIDtoNbrVIDs, this](int32 A, int32 B, int32 TID) -> int32 { int32 FoundEID = INDEX_NONE; FLocalIntArray& Nbrs = VIDtoNbrVIDs[A]; int32 BSubIdx = INDEX_NONE; if (Nbrs.Find(B, BSubIdx)) // edge already exists { FoundEID = VIDtoEIDs[A][BSubIdx]; // if it was only on one triangle, add this as the second triangle if (EIDtoTIDs[FoundEID].B == INDEX_NONE) { EIDtoTIDs[FoundEID].B = TID; } else // non-manifold case; build the spill mapping to hold the (hopefully few) non-manifold edges' neighbors
					{
						if (EIDtoTIDSpillID.IsEmpty())
						{
							EIDtoTIDSpillID.Init(INDEX_NONE, EIDtoVIDs.Num());
						}
						int32& SpillID = EIDtoTIDSpillID[FoundEID];
						if (SpillID == INDEX_NONE)
						{
							SpillID = SpillIDtoTIDs.Emplace();
						}
						SpillIDtoTIDs[SpillID].Add(TID);
					}
				}
				// edge didn't exist yet; create it else { FIndex2i SortedAB{ A,B }; // to match FDynamicMesh3 convention, store the vertices on the edge in index-sorted order SortedAB.Sort(); FoundEID = EIDtoVIDs.Add({ SortedAB.A,SortedAB.B }); EIDtoTIDs.Add({ TID,INDEX_NONE }); checkSlow(EIDtoTIDs.Num() == EIDtoVIDs.Num()); BSubIdx = Nbrs.Add(B); VIDtoEIDs[A].Add(FoundEID); VIDtoNbrVIDs[B].Add(A); VIDtoEIDs[B].Add(FoundEID); if (!EIDtoTIDSpillID.IsEmpty()) { EIDtoTIDSpillID.Add(INDEX_NONE); } } return FoundEID; };
120 Цикл — for (int32 TID = 0; TID < InMesh.MaxTriangleID(); ++TID)
122   Если (!InMesh.IsTriangle(TID))
124     Переходит к следующей итерации — continue;
126   Объявляет — const FIndex3i Tri = InMesh.GetTriangle(TID);
127   Объявляет — FIndex3i& TriEdges = TIDtoEIDs[TID];
128   Цикл — for (int32 SubIdx = 0, PrevIdx = 2; SubIdx < 3; PrevIdx = SubIdx++)
130     Объявляет — int32 EID = AddEdge(Tri[SubIdx], Tri[PrevIdx], TID);
131     Записывает в TriEdges[PrevIdx] значение EID
```

<a id="sym-1436988"></a>

## UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::BuildEdgeConnectivity::__anonb2d7cc6e0102

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 72 · function

```
int32 UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::BuildEdgeConnectivity::__anonb2d7cc6e0102(int32 A, int32 B, int32 TID)
```

Лямбда AST · строки 72–118

```
71 Захват лямбды — [&VIDtoNbrVIDs, this]
73 Объявляет — int32 FoundEID = INDEX_NONE;
75 Объявляет — FLocalIntArray& Nbrs = VIDtoNbrVIDs[A];
76 Объявляет — int32 BSubIdx = INDEX_NONE;
77 Если (Nbrs.Find(B, BSubIdx))
79   Записывает в FoundEID значение VIDtoEIDs[A][BSubIdx]
81   Если (EIDtoTIDs[FoundEID].B == INDEX_NONE)
83     Записывает в EIDtoTIDs[FoundEID].B значение TID
85   Иначе
87     Если (EIDtoTIDSpillID.IsEmpty())
89       Вызывает EIDtoTIDSpillID.Init(INDEX_NONE, EIDtoVIDs.Num())
91     Объявляет — int32& SpillID = EIDtoTIDSpillID[FoundEID];
92     Если (SpillID == INDEX_NONE)
94       Записывает в SpillID значение SpillIDtoTIDs.Emplace()
96     Вызывает SpillIDtoTIDs[SpillID].Add(TID)
100 Иначе
102   Объявляет — FIndex2i SortedAB{ A,B };
103   Вызывает SortedAB.Sort()
104   Записывает в FoundEID значение EIDtoVIDs.Add({ SortedAB.A,SortedAB.B })
105   Вызывает EIDtoTIDs.Add({ TID,INDEX_NONE })
106   Вызывает checkSlow(EIDtoTIDs.Num() == EIDtoVIDs.Num())
108   Записывает в BSubIdx значение Nbrs.Add(B)
109   Вызывает VIDtoEIDs[A].Add(FoundEID)
110   Вызывает VIDtoNbrVIDs[B].Add(A)
111   Вызывает VIDtoEIDs[B].Add(FoundEID)
112   Если (!EIDtoTIDSpillID.IsEmpty())
114     Вызывает EIDtoTIDSpillID.Add(INDEX_NONE)
117 Возвращает FoundEID
```

<a id="sym-1436989"></a>

## UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::MaxEdgeID

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 136 · function

```
int32 UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::MaxEdgeID() const
```

Возвращает результат EIDtoVIDs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает EIDtoVIDs.Num()
```

<a id="sym-1436990"></a>

## UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::IsEdge

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 141 · function

```
bool UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::IsEdge(int32 EID) const
```

Возвращает результат EIDtoVIDs.IsValidIndex с аргументами EID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает EIDtoVIDs.IsValidIndex(EID)
```

<a id="sym-1436991"></a>

## UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::IsBoundaryEdge

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 146 · function

```
bool UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::IsBoundaryEdge(int32 EID) const
```

AST · строки 146–149

```
148 Возвращает GetEdgeT(EID).B == INDEX_NONE
```

<a id="sym-1436992"></a>

## UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::GetEdgeV

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 151 · function

```
FIndex2i UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::GetEdgeV(int32 EID) const
```

Возвращает результат FIndex2i с аргументами EIDtoVIDs[EID].A, EIDtoVIDs[EID].B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает FIndex2i(EIDtoVIDs[EID].A, EIDtoVIDs[EID].B)
```

<a id="sym-1436993"></a>

## UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::GetEdgeT

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 157 · function

```
FIndex2i UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::GetEdgeT(int32 EID) const
```

Возвращает результат FIndex2i с аргументами EIDtoTIDs[EID].A, EIDtoTIDs[EID].B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает FIndex2i(EIDtoTIDs[EID].A, EIDtoTIDs[EID].B)
```

<a id="sym-1436994"></a>

## UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::GetTriEdges

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 162 · function

```
FIndex3i UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::GetTriEdges(int32 TID) const
```

Возвращает результат индексирования TIDtoEIDs значением TID. Проверка допустимости индекса внутри оператора [] зависит от типа TIDtoEIDs.

AST · строки 162–165

```
164 Возвращает TIDtoEIDs[TID]
```

<a id="sym-1436995"></a>

## UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::GetSingleVertexTriangle

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 168 · function

```
int32 UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::GetSingleVertexTriangle(int32 VID) const
```

AST · строки 168–175

```
170 Если (VIDtoEIDs[VID].IsEmpty())
172   Возвращает INDEX_NONE
174 Возвращает EIDtoTIDs[VIDtoEIDs[VID][0]].A
```

<a id="sym-1436996"></a>

## UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::EnumerateVertexVertices

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 178 · function

```
void UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::EnumerateVertexVertices(int32 VertexID,TFunctionRef<void (int32)> VertexFunc) const
```

AST · строки 178–192

```
180 Перебор — for (int32 EID : VIDtoEIDs[VertexID])
182   Объявляет — const FIndex2i& VIDs = EIDtoVIDs[EID];
183   Если (VIDs.A == VertexID)
185     Вызывает VertexFunc(VIDs.B)
187   Иначе
189     Вызывает VertexFunc(VIDs.A)
```

<a id="sym-1436997"></a>

## UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::EnumerateVertexEdges

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 195 · function

```
void UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::EnumerateVertexEdges(int32 VertexID,TFunctionRef<void (int32)> EdgeFunc) const
```

AST · строки 195–201

```
197 Перебор — for (int32 EID : VIDtoEIDs[VertexID])
199   Вызывает EdgeFunc(EID)
```

<a id="sym-1436998"></a>

## UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::EnumerateVertexTriangles

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 206 · function

```
void UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::EnumerateVertexTriangles(int32 VertexID,TFunctionRef<void (int32)> TriangleFunc,const TriangleMeshAdapterType & InMesh) const
```

AST · строки 206–231

```
208 Перебор — for (int32 EID : VIDtoEIDs[VertexID])
210   Объявляет — const int32 OtherVID = EIDtoVIDs[EID].OtherElement(VertexID);
211   Вызывает checkSlow(OtherVID != INDEX_NONE)
212   Вызывает EnumerateEdgeTriangles(EID, [this, VertexID, OtherVID, &InMesh, &TriangleFunc](int32 TID) { FIndex3i Tri = InMesh.GetTriangle(TID); // Each triangle is associate with two edges on the vertex; we report the triangle only for the 'outgoing' edge bool bIsTriangleOutgoingEdge = false; for (int32 SubIdx = 0, PrevIdx = 2; SubIdx < 3; PrevIdx = SubIdx++) { if (Tri[PrevIdx] == VertexID && Tri[SubIdx] == OtherVID) { bIsTriangleOutgoingEdge = true; } } if (bIsTriangleOutgoingEdge) { TriangleFunc(TID); } } )
```

<a id="sym-1436999"></a>

## UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::EnumerateVertexTriangles::__anonb2d7cc6e0202

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 213 · function

```
UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::EnumerateVertexTriangles::__anonb2d7cc6e0202(int32 TID)
```

Лямбда AST · строки 213–228

```
212 Захват лямбды — [this, VertexID, OtherVID, &InMesh, &TriangleFunc]
214 Объявляет — FIndex3i Tri = InMesh.GetTriangle(TID);
216 Объявляет — bool bIsTriangleOutgoingEdge = false;
217 Цикл — for (int32 SubIdx = 0, PrevIdx = 2; SubIdx < 3; PrevIdx = SubIdx++)
219   Если (Tri[PrevIdx] == VertexID && Tri[SubIdx] == OtherVID)
221     Записывает в bIsTriangleOutgoingEdge значение true
224 Если (bIsTriangleOutgoingEdge)
226   Вызывает TriangleFunc(TID)
```

<a id="sym-1437000"></a>

## UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::EnumerateEdgeTriangles

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 234 · function

```
void UE::Geometry::FTriangleMeshAdapterEdgeConnectivity::EnumerateEdgeTriangles(int32 EdgeID,TFunctionRef<void (int32)> TriangleFunc) const
```

AST · строки 234–255

```
236 Объявляет — const FIndex2i& EdgeT = EIDtoTIDs[EdgeID];
237 Вызывает TriangleFunc(EdgeT.A)
238 Если (EdgeT.B != INDEX_NONE)
240   Вызывает TriangleFunc(EdgeT.B)
243   Если (!EIDtoTIDSpillID.IsEmpty())
245     Объявляет — int32 SpillID = EIDtoTIDSpillID[EdgeID];
246     Если (SpillID != INDEX_NONE)
248       Перебор — for (int32 TID : SpillIDtoTIDs[SpillID])
250         Вызывает TriangleFunc(TID)
```

