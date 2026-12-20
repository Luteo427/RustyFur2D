# Записи 1404001–1405000

[По модулям](README.md) · [Предыдущий том](symbols-1404.md) · [Следующий том](symbols-1406.md)

<a id="sym-1404001"></a>

## Chaos::FConvex::GetVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 542 · function

```
const FVec3Type & Chaos::FConvex::GetVertex(int32 VertexIndex) const
```

Возвращает результат индексирования Vertices значением VertexIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Vertices.

Границы Ctags · строки 542–545

```
544 Возвращает Vertices[VertexIndex]
```

<a id="sym-1404002"></a>

## Chaos::FConvex::FindMostOpposingFace

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 548 · prototype

```
int32 Chaos::FConvex::FindMostOpposingFace(const FVec3 & Position,const FVec3 & UnitDir,int32 HintFaceIndex,FReal SearchDist) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395913)

<a id="sym-1404003"></a>

## Chaos::FConvex::FindMostOpposingFaceScaled

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 550 · prototype

```
int32 Chaos::FConvex::FindMostOpposingFaceScaled(const FVec3 & Position,const FVec3 & UnitDir,int32 HintFaceIndex,FReal SearchDist,const FVec3 & Scale) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395914)

<a id="sym-1404004"></a>

## Chaos::FConvex::FindGeometryOpposingNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 552 · function

```
FVec3 Chaos::FConvex::FindGeometryOpposingNormal(const FVec3 & DenormDir,int32 FaceIndex,const FVec3 & OriginalNormal) const
```

AST · строки 552–563

```
557 Если (CHAOS_ENSURE(FaceIndex != INDEX_NONE))
559   Объявляет — const FPlaneType& OpposingFace = GetFaces()[FaceIndex];
560   Возвращает OpposingFace.Normal()
562 Возвращает OriginalNormal
```

<a id="sym-1404005"></a>

## Chaos::FConvex::FindClosestFaceAndVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 565 · prototype

```
int32 Chaos::FConvex::FindClosestFaceAndVertices(const FVec3 & Position,TArray<FVec3> & FaceVertices,FReal SearchDist=0.01f) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395915)

<a id="sym-1404006"></a>

## Chaos::FConvex::GetWindingOrder

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 568 · function

```
FReal Chaos::FConvex::GetWindingOrder() const
```

AST · строки 568–571

```
570 Возвращает 1.0f
```

<a id="sym-1404007"></a>

## Chaos::FConvex::GetSupportVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 574 · function

```
int32 Chaos::FConvex::GetSupportVertex(const FVec3Type & Direction) const
```

AST · строки 574–591

```
576 Объявляет — FRealType MaxDot = TNumericLimits<FRealType>::Lowest();
577 Объявляет — int32 MaxVIdx = INDEX_NONE;
578 Объявляет — const int32 NumVertices = Vertices.Num();
580 Цикл — for (int32 Idx = 0; Idx < NumVertices; ++Idx)
582   Объявляет — const FRealType Dot = FVec3Type::DotProduct(Vertices[Idx], Direction);
583   Если (Dot > MaxDot)
585     Записывает в MaxDot значение Dot
586     Записывает в MaxVIdx значение Idx
590 Возвращает MaxVIdx
```

<a id="sym-1404008"></a>

## Chaos::FConvex::IntersectPlanes3

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 596 · function

```
bool Chaos::FConvex::IntersectPlanes3(const FVec3 & X1,const FVec3 & N1,const FVec3 & X2,const FVec3 & N2,const FVec3 & X3,const FVec3 & N3,FVec3 & OutX,const FReal EpsilonSq=FReal (1.e-6)) const
```

AST · строки 596–618

```
599 Объявляет — const FVec3 N1CrossN2 = FVec3::CrossProduct(N1, N2);
600 Объявляет — const FReal Det = FVec3::DotProduct(N1CrossN2, N3);
601 Если (FMath::Square(Det) < EpsilonSq)
604   Записывает в OutX значение FVec3(0)
605   Возвращает false
607 Иначе
610   Объявляет — const FVec3 N2CrossN3 = FVec3::CrossProduct(N2, N3);
611   Объявляет — const FVec3 N3CrossN1 = FVec3::CrossProduct(N3, N1);
612   Объявляет — const FReal D1 = FVec3::DotProduct(X1, N1);
613   Объявляет — const FReal D2 = FVec3::DotProduct(X2, N2);
614   Объявляет — const FReal D3 = FVec3::DotProduct(X3, N3);
615   Записывает в OutX значение (D1 * N2CrossN3 + D2 * N3CrossN1 + D3 * N1CrossN2) / Det
617 Возвращает true
```

<a id="sym-1404009"></a>

## Chaos::FConvex::GetMarginAdjustedVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 620 · function

```
FVec3 Chaos::FConvex::GetMarginAdjustedVertex(const int32 VertexIndex,const FReal InMargin,FReal * OutSupportDelta) const
```

AST · строки 620–677

```
627 Если (InMargin == FReal(0))
629   Возвращает GetVertex(VertexIndex)
633 Объявляет — int32 PlaneIndex0 = INDEX_NONE;
634 Объявляет — int32 PlaneIndex1 = INDEX_NONE;
635 Объявляет — int32 PlaneIndex2 = INDEX_NONE;
636 Объявляет — const int32 NumVertexPlanes = GetVertexPlanes3(VertexIndex, PlaneIndex0, PlaneIndex1, PlaneIndex2);
639 Если (NumVertexPlanes >= 3)
641   Объявляет — FVec3 VertexPos = Vertices[VertexIndex];
642   Если (IntersectPlanes3( VertexPos - InMargin * Planes[PlaneIndex0].Normal(), Planes[PlaneIndex0].Normal(), VertexPos - InMargin * Planes[PlaneIndex1].Normal(), Planes[PlaneIndex1].Normal(), VertexPos - InMargin * Planes[PlaneIndex2].Normal(), Planes[PlaneIndex2].Normal(), VertexPos))
648     Если (OutSupportDelta != nullptr)
650       Записывает в *OutSupportDelta значение (Vertices[VertexIndex] - VertexPos).Size() - InMargin
652     Возвращает VertexPos
659 Если (NumVertexPlanes == 2)
661   Объявляет — const FVec3 NewPlaneX = GetVertex(VertexIndex);
662   Объявляет — const FVec3 NewPlaneN0 = Planes[PlaneIndex0].Normal();
663   Объявляет — const FVec3 NewPlaneN1 = Planes[PlaneIndex1].Normal();
664   Объявляет — const FVec3 NewPlaneN = (NewPlaneN0 + NewPlaneN1).GetSafeNormal();
665   Возвращает NewPlaneX - (InMargin * NewPlaneN)
668 Если (NumVertexPlanes == 1)
670   Объявляет — const FVec3 NewPlaneX = GetVertex(VertexIndex);
671   Объявляет — const FVec3 NewPlaneN = Planes[PlaneIndex0].Normal();
672   Возвращает NewPlaneX - (InMargin * NewPlaneN)
676 Возвращает GetVertex(VertexIndex)
```

<a id="sym-1404010"></a>

## Chaos::FConvex::GetMarginAdjustedVertexScaled

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 679 · function

```
FVec3 Chaos::FConvex::GetMarginAdjustedVertexScaled(int32 VertexIndex,FReal InMargin,const FVec3 & Scale,FReal * OutSupportDelta) const
```

AST · строки 679–733

```
682 Объявляет — int32 PlaneIndex0 = INDEX_NONE;
683 Объявляет — int32 PlaneIndex1 = INDEX_NONE;
684 Объявляет — int32 PlaneIndex2 = INDEX_NONE;
685 Объявляет — const int32 NumVertexPlanes = GetVertexPlanes3(VertexIndex, PlaneIndex0, PlaneIndex1, PlaneIndex2);
686 Объявляет — const FVec3 InvScale = FVec3(FReal(1) / Scale.X, FReal(1) / Scale.Y, FReal(1) / Scale.Z);
689 Если (NumVertexPlanes >= 3)
691   Объявляет — const FVec3 VertexPos = Scale * Vertices[VertexIndex];
693   Объявляет — const FVec3 NewPlaneN0 = (Planes[PlaneIndex0].Normal() * InvScale).GetUnsafeNormal();
694   Объявляет — const FVec3 NewPlaneN1 = (Planes[PlaneIndex1].Normal() * InvScale).GetUnsafeNormal();
695   Объявляет — const FVec3 NewPlaneN2 = (Planes[PlaneIndex2].Normal() * InvScale).GetUnsafeNormal();
697   Объявляет — FVec3 AdjustedVertexPos = VertexPos;
698   Если (IntersectPlanes3( VertexPos - InMargin * NewPlaneN0, NewPlaneN0, VertexPos - InMargin * NewPlaneN1, NewPlaneN1, VertexPos - InMargin * NewPlaneN2, NewPlaneN2, AdjustedVertexPos))
704     Если (OutSupportDelta != nullptr)
706       Записывает в *OutSupportDelta значение (VertexPos - AdjustedVertexPos).Size() - InMargin
708     Возвращает AdjustedVertexPos
715 Если (NumVertexPlanes == 2)
717   Объявляет — const FVec3 NewPlaneX = Scale * GetVertex(VertexIndex);
718   Объявляет — const FVec3 NewPlaneN0 = (Planes[PlaneIndex0].Normal() * InvScale).GetUnsafeNormal();
719   Объявляет — const FVec3 NewPlaneN1 = (Planes[PlaneIndex1].Normal() * InvScale).GetUnsafeNormal();
720   Объявляет — const FVec3 NewPlaneN = (NewPlaneN0 + NewPlaneN1).GetSafeNormal();
721   Возвращает NewPlaneX - (InMargin * NewPlaneN)
724 Если (NumVertexPlanes == 1)
726   Объявляет — const FVec3 NewPlaneX = Scale * GetVertex(VertexIndex);
727   Объявляет — const FVec3 NewPlaneN = (Planes[PlaneIndex0].Normal() * InvScale).GetUnsafeNormal();
728   Возвращает NewPlaneX - (InMargin * NewPlaneN)
732 Возвращает GetVertex(VertexIndex) * Scale
```

<a id="sym-1404011"></a>

## Chaos::FConvex::SupportCore

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 737 · function

```
FVec3 Chaos::FConvex::SupportCore(const FVec3 & Direction,const FReal InMargin,FReal * OutSupportDelta,int32 & VertexIndex) const
```

AST · строки 737–746

```
739 Объявляет — const int32 SupportVertexIndex = GetSupportVertex(FVec3Type(Direction));
740 Записывает в VertexIndex значение SupportVertexIndex
741 Если (SupportVertexIndex != INDEX_NONE)
743   Возвращает GetMarginAdjustedVertex(SupportVertexIndex, InMargin, OutSupportDelta)
745 Возвращает FVec3(0)
```

<a id="sym-1404012"></a>

## Chaos::FConvex::SupportCoreSimd

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 749 · function

```
VectorRegister4Float Chaos::FConvex::SupportCoreSimd(const VectorRegister4Float & Direction,const FReal InMargin) const
```

AST · строки 749–760

```
751 Объявляет — FVec3 DirectionVec3;
752 Вызывает VectorStoreFloat3(Direction, &DirectionVec3)
753 Объявляет — const int32 SupportVertexIndex = GetSupportVertex(DirectionVec3);
754 Если (SupportVertexIndex != INDEX_NONE)
756   Объявляет — FVec3 SupportVert = GetMarginAdjustedVertex(SupportVertexIndex, InMargin, nullptr);
757   Возвращает MakeVectorRegisterFloatFromDouble(MakeVectorRegister(SupportVert.X, SupportVert.Y, SupportVert.Z, 0.0))
759 Возвращает VectorZeroFloat()
```

<a id="sym-1404013"></a>

## Chaos::FConvex::SupportCoreScaled

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 765 · function

```
FVec3 Chaos::FConvex::SupportCoreScaled(const FVec3 & Direction,FReal InMargin,const FVec3 & Scale,FReal * OutSupportDelta,int32 & VertexIndex) const
```

AST · строки 765–786

```
768 Объявляет — const FVec3Type DirectionScaled = FVec3Type(Scale * Direction);
769 Объявляет — const int32 SupportVertexIndex = GetSupportVertex(DirectionScaled);
770 Записывает в VertexIndex значение SupportVertexIndex
772 Если (SupportVertexIndex != INDEX_NONE)
774   Если (InMargin == 0.0f)
776     Возвращает FVec3(GetVertex(VertexIndex)) * Scale
778   Иначе
782     Возвращает FVec3(GetMarginAdjustedVertexScaled(SupportVertexIndex, InMargin, Scale, OutSupportDelta))
785 Возвращает FVec3(0)
```

<a id="sym-1404014"></a>

## Chaos::FConvex::Support

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 790 · function

```
FVec3 Chaos::FConvex::Support(const FVec3 & Direction,const FReal Thickness,int32 & VertexIndex) const
```

AST · строки 790–803

```
792 Объявляет — const int32 MaxVIdx = GetSupportVertex(FVec3Type(Direction));
793 Записывает в VertexIndex значение MaxVIdx
794 Если (MaxVIdx != INDEX_NONE)
796   Если (Thickness != 0.0f)
798     Возвращает Vertices[MaxVIdx] + Direction.GetUnsafeNormal() * Thickness
800   Возвращает Vertices[MaxVIdx]
802 Возвращает FVec3(0)
```

<a id="sym-1404015"></a>

## Chaos::FConvex::SupportScaled

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 805 · function

```
FVec3 Chaos::FConvex::SupportScaled(const FVec3 & Direction,const FReal Thickness,const FVec3 & Scale,int32 & VertexIndex) const
```

AST · строки 805–813

```
807 Объявляет — FVec3 SupportPoint = Support(Direction * Scale, 0.0f, VertexIndex) * Scale;
808 Если (Thickness > 0.0f)
810   Обновляет SupportPoint операцией += с Thickness * Direction.GetSafeNormal()
812 Возвращает SupportPoint
```

<a id="sym-1404016"></a>

## Chaos::FConvex::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 815 · function

```
FString Chaos::FConvex::ToString() const
```

Возвращает результат ToStringSummary без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 815–818

```
817 Возвращает ToStringSummary()
```

<a id="sym-1404017"></a>

## Chaos::FConvex::ToStringSummary

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 821 · function

```
FString Chaos::FConvex::ToStringSummary() const
```

AST · строки 821–824

```
823 Возвращает FString::Printf(TEXT("Convex: Verts: %d, Edges %d, Planes: %d, Margin %f"), NumVertices(), NumEdges(), NumPlanes(), GetMargin())
```

<a id="sym-1404018"></a>

## Chaos::FConvex::ToStringFull

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 827 · function

```
FString Chaos::FConvex::ToStringFull() const
```

AST · строки 827–862

```
829 Объявляет — FString S = ToStringSummary();
830 Вызывает S.Append(TEXT("\n"))
831 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices(); ++VertexIndex)
833   Объявляет — const FVec3 Vert = GetVertex(VertexIndex);
834   Вызывает S.Append(FString::Printf(TEXT("  Vertex %d: [%f, %f, %f]\n"), VertexIndex, Vert.X, Vert.Y, Vert.Z))
836 Цикл — for (int32 PlaneIndex = 0; PlaneIndex < NumPlanes(); ++PlaneIndex)
838   Объявляет — const TPlaneConcrete<FReal, 3> Plane = GetPlane(PlaneIndex);
839   Вызывает S.Append(FString::Printf(TEXT("  Plane %d: Normal: [%f, %f, %f], Distance: %f, Verts: ["), PlaneIndex, Plane.Normal().X, Plane.Normal().Y, Plane.Normal().Z, FVec3::DotProduct(Plane.X(), Plane.Normal())))
840   Объявляет — const int32 PlaneVertexCount = NumPlaneVertices(PlaneIndex);
841   Цикл — for (int32 PlaneVertexIndex = 0; PlaneVertexIndex < PlaneVertexCount; ++PlaneVertexIndex)
843     Вызывает S.Append(FString::Printf(TEXT("%d"), GetPlaneVertex(PlaneIndex, PlaneVertexIndex)))
844     Если (PlaneVertexIndex < PlaneVertexCount - 1)
846       Вызывает S.Append(FString::Printf(TEXT(", ")))
849   Вызывает S.Append(FString::Printf(TEXT("]\n")))
851 Вызывает S.Append(FString::Printf(TEXT("  Edges: ")))
852 Цикл — for (int32 EdgeIndex = 0; EdgeIndex < NumEdges(); ++EdgeIndex)
854   Вызывает S.Append(FString::Printf(TEXT("[%d, %d]"), GetEdgeVertex(EdgeIndex, 0), GetEdgeVertex(EdgeIndex, 1)))
855   Если (EdgeIndex < NumEdges() - 1)
857     Вызывает S.Append(FString::Printf(TEXT(", ")))
860 Вызывает S.Append(FString::Printf(TEXT("\n")))
861 Возвращает S
```

<a id="sym-1404019"></a>

## Chaos::FConvex::GetVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 864 · function

```
const TArray<FVec3Type> & Chaos::FConvex::GetVertices() const
```

Границы Ctags · строки 864–867

```
866 Возвращает Vertices
```

<a id="sym-1404020"></a>

## Chaos::FConvex::GetFaces

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 869 · function

```
const TArray<FPlaneType> & Chaos::FConvex::GetFaces() const
```

Границы Ctags · строки 869–872

```
871 Возвращает Planes
```

<a id="sym-1404021"></a>

## Chaos::FConvex::GetVolume

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 874 · function

```
const FReal Chaos::FConvex::GetVolume() const
```

AST · строки 874–877

```
876 Возвращает Volume
```

<a id="sym-1404022"></a>

## Chaos::FConvex::GetInertiaTensor

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 879 · function

```
const FMatrix33 Chaos::FConvex::GetInertiaTensor(const FReal Mass) const
```

AST · строки 879–883

```
881 Объявляет — const FVec3 ScaledInertiaTensorDiagonal{ UnitMassInertiaTensor * Mass };
882 Возвращает FMatrix33(ScaledInertiaTensorDiagonal.X, ScaledInertiaTensorDiagonal.Y, ScaledInertiaTensorDiagonal.Z)
```

<a id="sym-1404023"></a>

## Chaos::FConvex::GetRotationOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 885 · function

```
FRotation3 Chaos::FConvex::GetRotationOfMass() const
```

AST · строки 885–888

```
887 Возвращает RotationOfMass
```

<a id="sym-1404024"></a>

## Chaos::FConvex::GetCenterOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 890 · function

```
const FVec3 Chaos::FConvex::GetCenterOfMass() const
```

AST · строки 890–893

```
892 Возвращает CenterOfMass
```

<a id="sym-1404025"></a>

## Chaos::FConvex::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 895 · function

```
uint32 Chaos::FConvex::GetTypeHash() const
```

AST · строки 895–912

```
897 Объявляет — uint32 Result = LocalBoundingBox.GetTypeHash();
899 Перебор — for (const FVec3Type& Vertex: Vertices)
901   Записывает в Result значение HashCombine(Result, ::GetTypeHash(Vertex[0]))
902   Записывает в Result значение HashCombine(Result, ::GetTypeHash(Vertex[1]))
903   Записывает в Result значение HashCombine(Result, ::GetTypeHash(Vertex[2]))
906 Перебор — for(const FPlaneType& Plane : Planes)
908   Записывает в Result значение HashCombine(Result, Plane.GetTypeHash())
911 Возвращает Result
```

<a id="sym-1404026"></a>

## Chaos::FConvex::SerializeImp

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 914 · function

```
void Chaos::FConvex::SerializeImp(FArchive & Ar)
```

AST · строки 914–1024

```
916 Вызывает Ar.UsingCustomVersion(FExternalPhysicsCustomObjectVersion::GUID)
917 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
918 Вызывает Ar.UsingCustomVersion(FPhysicsObjectVersion::GUID)
919 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
920 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
921 Вызывает FImplicitObject::SerializeImp(Ar)
923 Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) < FExternalPhysicsCustomObjectVersion::ConvexUsesTPlaneConcrete)
925   Объявляет — TArray<TPlane<FRealType, 3>> TmpPlanes;
926   Операция — Ar << TmpPlanes
928   Вызывает Planes.SetNum(TmpPlanes.Num())
929   Цикл — for(int32 Idx = 0; Idx < Planes.Num(); ++Idx)
931     Записывает в Planes[Idx] значение TmpPlanes[Idx].PlaneConcrete()
934 Иначе
936   Операция — Ar << Planes
943 Объявляет — bool bConvexVerticesNewFormatUE4 = (Ar.CustomVer(FPhysicsObjectVersion::GUID) >= FPhysicsObjectVersion::ConvexUsesVerticesArray);
944 Объявляет — bool bConvexVerticesNewFormatUE5 = (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::ConvexUsesVerticesArray);
945 Объявляет — bool bConvexVerticesNewFormatFN = (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::ChaosConvexVariableStructureDataAndVerticesArray);
946 Объявляет — bool bConvexVerticesNewFormat = bConvexVerticesNewFormatUE4 || bConvexVerticesNewFormatUE5 || bConvexVerticesNewFormatFN;
948 Если (!bConvexVerticesNewFormat)
950   Объявляет — TParticles<FRealType, 3> TmpSurfaceParticles;
951   Операция — Ar << TmpSurfaceParticles
953   Объявляет — const int32 NumVertices = (int32)TmpSurfaceParticles.Size();
954   Вызывает Vertices.SetNum(NumVertices)
955   Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
957     Записывает в Vertices[VertexIndex] значение TmpSurfaceParticles.GetX(VertexIndex)
960 Иначе
962   Операция — Ar << Vertices
966 Вызывает TBox<FRealType,3>::SerializeAsAABB(Ar, LocalBoundingBox)
968 Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) >= FExternalPhysicsCustomObjectVersion::AddConvexCenterOfMassAndVolume)
970   Объявляет — FRealSingle VolumeFloat = (FRealSingle)Volume;
971   Операция — Ar << VolumeFloat
972   Записывает в Volume значение (FRealType)VolumeFloat
976   Если (FMath::IsNaN(Volume) && Ar.IsLoading())
978     Записывает в Volume значение 0
981   Операция — Ar << CenterOfMass
983 Иначе
983   Если (Ar.IsLoading())
987     Объявляет — TArray<TArray<int32>> FaceIndices;
988     Объявляет — TArray<FVec3Type> TempVertices;
989     Вызывает FConvexBuilder::Build(Vertices, Planes, FaceIndices, TempVertices, LocalBoundingBox)
992     Вызывает CalculateVolumeAndCenterOfMass(Vertices, FaceIndices, Volume, CenterOfMass)
995 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
996 Если (Ar.CustomVer(FReleaseObjectVersion::GUID) >= FReleaseObjectVersion::MarginAddedToConvexAndBox)
998   Объявляет — FRealSingle MarginFloat = (FRealSingle)FImplicitObject::Margin;
999   Операция — Ar << MarginFloat
1000   Записывает в FImplicitObject::Margin значение MarginFloat
1003 Если (Ar.CustomVer(FReleaseObjectVersion::GUID) >= FReleaseObjectVersion::StructureDataAddedToConvex)
1005   Операция — Ar << StructureData
1007 Иначе
1007   Если (Ar.IsLoading())
1010     Объявляет — TArray<TArray<int32>> FaceIndices;
1011     Вызывает FConvexBuilder::BuildPlaneVertexIndices(Planes, Vertices, FaceIndices)
1012     Вызывает CreateStructureData(MoveTemp(FaceIndices))
1015 Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) >= FUE5ReleaseStreamObjectVersion::AddedInertiaTensorAndRotationOfMassAddedToConvex)
1017   Операция — Ar << UnitMassInertiaTensor
1018   Операция — Ar << RotationOfMass
1020 Иначе
1020   Если (Ar.IsLoading())
1022     Вызывает ComputeUnitMassInertiaTensorAndRotationOfMass(Volume)
```

<a id="sym-1404027"></a>

## Chaos::FConvex::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 1026 · function

```
void Chaos::FConvex::Serialize(FChaosArchive & Ar)
```

AST · строки 1026–1030

```
1028 Объявляет — FChaosArchiveScopedMemory ScopedMemory(Ar, GetTypeName());
1029 Вызывает SerializeImp(Ar)
```

<a id="sym-1404028"></a>

## Chaos::FConvex::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 1032 · function

```
void Chaos::FConvex::Serialize(FArchive & Ar)
```

Передаёт управление SerializeImp с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 1032–1035

```
1034 Вызывает SerializeImp(Ar)
```

<a id="sym-1404029"></a>

## Chaos::FConvex::IsValidGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 1037 · function

```
bool Chaos::FConvex::IsValidGeometry() const
```

AST · строки 1037–1040

```
1039 Возвращает (Vertices.Num() > 0 && Planes.Num() > 0)
```

<a id="sym-1404030"></a>

## Chaos::FConvex::IsPerformanceWarning

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 1042 · function

```
bool Chaos::FConvex::IsPerformanceWarning() const
```

AST · строки 1042–1045

```
1044 Возвращает FConvexBuilder::IsPerformanceWarning(Planes.Num(), Vertices.Num())
```

<a id="sym-1404031"></a>

## Chaos::FConvex::PerformanceWarningAndSimplifaction

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 1047 · function

```
FString Chaos::FConvex::PerformanceWarningAndSimplifaction()
```

AST · строки 1047–1058

```
1050 Объявляет — FString PerformanceWarningString = FConvexBuilder::PerformanceWarningString(Planes.Num(), Vertices.Num());
1051 Если (FConvexBuilder::IsGeometryReductionEnabled())
1053   Обновляет PerformanceWarningString операцией += с ", [Simplifying]"
1054   Вызывает SimplifyGeometry()
1057 Возвращает PerformanceWarningString
```

<a id="sym-1404032"></a>

## Chaos::FConvex::SimplifyGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 1060 · function

```
void Chaos::FConvex::SimplifyGeometry()
```

AST · строки 1060–1072

```
1062 Объявляет — TArray<TArray<int32>> FaceIndices;
1063 Вызывает FConvexBuilder::Simplify(Planes, FaceIndices, Vertices, LocalBoundingBox)
1066 Объявляет — const FRealType DistanceTolerance = 1.0f;
1067 Объявляет — const FRealType AngleTolerance = 1.e-6f;
1068 Вызывает FConvexBuilder::MergeFaces(Planes, FaceIndices, Vertices, DistanceTolerance)
1069 Вызывает FConvexBuilder::MergeColinearEdges(Planes, FaceIndices, Vertices, AngleTolerance)
1071 Вызывает CreateStructureData(MoveTemp(FaceIndices))
```

<a id="sym-1404033"></a>

## Chaos::FConvex::GetCenter

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 1074 · function

```
FVec3 Chaos::FConvex::GetCenter() const
```

Возвращает результат GetCenterOfMass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1074–1077

```
1076 Возвращает GetCenterOfMass()
```

<a id="sym-1404034"></a>

## Chaos::FConvex::FISPCDataVerifier::OffsetOfPlanes

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 1085 · function

```
int32 Chaos::FConvex::FISPCDataVerifier::OffsetOfPlanes()
```

Возвращает результат offsetof с аргументами FConvex, Planes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1085–1085

```
1085 Возвращает offsetof(FConvex, Planes)
```

<a id="sym-1404035"></a>

## Chaos::FConvex::FISPCDataVerifier::SizeOfPlanes

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 1086 · function

```
int32 Chaos::FConvex::FISPCDataVerifier::SizeOfPlanes()
```

Возвращает результат sizeof с аргументами FConvex::Planes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1086–1086

```
1086 Возвращает sizeof(FConvex::Planes)
```

<a id="sym-1404036"></a>

## Chaos::FConvex::FISPCDataVerifier::OffsetOfVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 1087 · function

```
int32 Chaos::FConvex::FISPCDataVerifier::OffsetOfVertices()
```

Возвращает результат offsetof с аргументами FConvex, Vertices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1087–1087

```
1087 Возвращает offsetof(FConvex, Vertices)
```

<a id="sym-1404037"></a>

## Chaos::FConvex::FISPCDataVerifier::SizeOfVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 1088 · function

```
int32 Chaos::FConvex::FISPCDataVerifier::SizeOfVertices()
```

Возвращает результат sizeof с аргументами FConvex::Vertices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1088–1088

```
1088 Возвращает sizeof(FConvex::Vertices)
```

<a id="sym-1404038"></a>

## Chaos::FConvex::FISPCDataVerifier::OffsetOfStructureData

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 1089 · function

```
int32 Chaos::FConvex::FISPCDataVerifier::OffsetOfStructureData()
```

Возвращает результат offsetof с аргументами FConvex, StructureData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1089–1089

```
1089 Возвращает offsetof(FConvex, StructureData)
```

<a id="sym-1404039"></a>

## Chaos::FConvex::FISPCDataVerifier::SizeOfStructureData

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 1090 · function

```
int32 Chaos::FConvex::FISPCDataVerifier::SizeOfStructureData()
```

Возвращает результат sizeof с аргументами FConvex::StructureData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1090–1090

```
1090 Возвращает sizeof(FConvex::StructureData)
```

<a id="sym-1404040"></a>

## Chaos::FConvex::ComputeUnitMassInertiaTensorAndRotationOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 1096 · prototype

```
void Chaos::FConvex::ComputeUnitMassInertiaTensorAndRotationOfMass(const FReal InVolume)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395924)

<a id="sym-1404041"></a>

## Chaos::FConvex::FConvex

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 1099 · function

```
Chaos::FConvex::FConvex(const FConvex & Other)
```

AST · строки 1099–1111

```
1100 Инициализирует — : FImplicitObject(EImplicitObject::IsConvex | EImplicitObject::HasBoundingBox, ImplicitObjectType::Convex) , Planes(Other.Planes) , Vertices(Other.Vertices) , LocalBoundingBox(Other.LocalBoundingBox) , Volume(Other.Volume) , CenterOfMass(Other.CenterOfMass) , UnitMassInertiaTensor(Other.UnitMassInertiaTensor) , RotationOfMass(Other.RotationOfMass)
1109 Вызывает StructureData.CopyFrom(Other.StructureData)
1110 Вызывает SetMargin(Other.Margin)
```

<a id="sym-1404042"></a>

## Chaos::Legacy::FConvexFlattenedArrayStructureData::FConvexFlattenedArrayStructureData

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexFlattenedArrayStructureData.h, строка 33 · function

```
Chaos::Legacy::FConvexFlattenedArrayStructureData::FConvexFlattenedArrayStructureData()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1404043"></a>

## Chaos::Legacy::FConvexFlattenedArrayStructureData::~FConvexFlattenedArrayStructureData

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexFlattenedArrayStructureData.h, строка 34 · prototype

```
Chaos::Legacy::FConvexFlattenedArrayStructureData::~FConvexFlattenedArrayStructureData()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1404044"></a>

## Chaos::Legacy::TConvexFlattenedArrayStructureData::NumVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexFlattenedArrayStructureData.h, строка 59 · function

```
int32 Chaos::Legacy::TConvexFlattenedArrayStructureData::NumVertices() const
```

Возвращает результат VertexPlanesOffsetCount.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает VertexPlanesOffsetCount.Num()
```

<a id="sym-1404045"></a>

## Chaos::Legacy::TConvexFlattenedArrayStructureData::NumPlanes

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexFlattenedArrayStructureData.h, строка 64 · function

```
int32 Chaos::Legacy::TConvexFlattenedArrayStructureData::NumPlanes() const
```

Возвращает результат PlaneVerticesOffsetCount.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает PlaneVerticesOffsetCount.Num()
```

<a id="sym-1404046"></a>

## Chaos::Legacy::TConvexFlattenedArrayStructureData::NumVertexPlanes

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexFlattenedArrayStructureData.h, строка 70 · function

```
int32 Chaos::Legacy::TConvexFlattenedArrayStructureData::NumVertexPlanes(int32 VertexIndex) const
```

AST · строки 70–73

```
72 Возвращает VertexPlanesOffsetCount[VertexIndex].Value
```

<a id="sym-1404047"></a>

## Chaos::Legacy::TConvexFlattenedArrayStructureData::GetVertexPlane

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexFlattenedArrayStructureData.h, строка 76 · function

```
int32 Chaos::Legacy::TConvexFlattenedArrayStructureData::GetVertexPlane(int32 VertexIndex,int32 VertexPlaneIndex) const
```

AST · строки 76–82

```
78 Вызывает check(VertexPlaneIndex < NumVertexPlanes(VertexIndex))
80 Объявляет — const int32 VertexPlaneFlatArrayIndex = VertexPlanesOffsetCount[VertexIndex].Key + VertexPlaneIndex;
81 Возвращает (int32)VertexPlanes[VertexPlaneFlatArrayIndex]
```

<a id="sym-1404048"></a>

## Chaos::Legacy::TConvexFlattenedArrayStructureData::NumPlaneVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexFlattenedArrayStructureData.h, строка 85 · function

```
int32 Chaos::Legacy::TConvexFlattenedArrayStructureData::NumPlaneVertices(int32 PlaneIndex) const
```

AST · строки 85–88

```
87 Возвращает PlaneVerticesOffsetCount[PlaneIndex].Value
```

<a id="sym-1404049"></a>

## Chaos::Legacy::TConvexFlattenedArrayStructureData::GetPlaneVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexFlattenedArrayStructureData.h, строка 91 · function

```
int32 Chaos::Legacy::TConvexFlattenedArrayStructureData::GetPlaneVertex(int32 PlaneIndex,int32 PlaneVertexIndex) const
```

AST · строки 91–97

```
93 Вызывает check(PlaneVertexIndex < PlaneVerticesOffsetCount[PlaneIndex].Value)
95 Объявляет — const int32 PlaneVertexFlatArrayIndex = PlaneVerticesOffsetCount[PlaneIndex].Key + PlaneVertexIndex;
96 Возвращает (int32)PlaneVertices[PlaneVertexFlatArrayIndex]
```

<a id="sym-1404050"></a>

## Chaos::Legacy::TConvexFlattenedArrayStructureData::SetPlaneVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexFlattenedArrayStructureData.h, строка 99 · function

```
void Chaos::Legacy::TConvexFlattenedArrayStructureData::SetPlaneVertices(const TArray<TArray<int32>> & InPlaneVertices,int32 NumVerts)
```

AST · строки 99–155

```
103 Вызывает Reset()
106 Вызывает PlaneVerticesOffsetCount.SetNumZeroed(InPlaneVertices.Num())
107 Вызывает VertexPlanesOffsetCount.SetNumZeroed(NumVerts)
110 Объявляет — int FlatArrayIndexCount = 0;
111 Цикл — for (int32 PlaneIndex = 0; PlaneIndex < InPlaneVertices.Num(); ++PlaneIndex)
113   Обновляет FlatArrayIndexCount операцией += с InPlaneVertices[PlaneIndex].Num()
115   Цикл — for (int32 PlaneVertexIndex = 0; PlaneVertexIndex < InPlaneVertices[PlaneIndex].Num(); ++PlaneVertexIndex)
117     Объявляет — const int32 VertexIndex = InPlaneVertices[PlaneIndex][PlaneVertexIndex];
118     Операция — VertexPlanesOffsetCount[VertexIndex].Value++
123 Объявляет — int VertexPlanesArrayStart = 0;
124 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVerts; ++VertexIndex)
126   Записывает в VertexPlanesOffsetCount[VertexIndex].Key значение VertexPlanesArrayStart
127   Обновляет VertexPlanesArrayStart операцией += с VertexPlanesOffsetCount[VertexIndex].Value
128   Записывает в VertexPlanesOffsetCount[VertexIndex].Value значение 0
132 Вызывает PlaneVertices.SetNumZeroed(FlatArrayIndexCount)
133 Вызывает VertexPlanes.SetNumZeroed(FlatArrayIndexCount)
136 Объявляет — int32 PlaneVerticesArrayStart = 0;
137 Цикл — for (int32 PlaneIndex = 0; PlaneIndex < InPlaneVertices.Num(); ++PlaneIndex)
139   Записывает в PlaneVerticesOffsetCount[PlaneIndex].Key значение PlaneVerticesArrayStart
140   Записывает в PlaneVerticesOffsetCount[PlaneIndex].Value значение InPlaneVertices[PlaneIndex].Num()
141   Обновляет PlaneVerticesArrayStart операцией += с InPlaneVertices[PlaneIndex].Num()
143   Цикл — for (int32 PlaneVertexIndex = 0; PlaneVertexIndex < InPlaneVertices[PlaneIndex].Num(); ++PlaneVertexIndex)
145     Объявляет — const int32 VertexIndex = InPlaneVertices[PlaneIndex][PlaneVertexIndex];
147     Объявляет — const int32 PlaneVertexFlatArrayIndex = PlaneVerticesOffsetCount[PlaneIndex].Key + PlaneVertexIndex;
148     Записывает в PlaneVertices[PlaneVertexFlatArrayIndex] значение VertexIndex
150     Объявляет — const int32 VertexPlaneFlatArrayIndex = VertexPlanesOffsetCount[VertexIndex].Key + VertexPlanesOffsetCount[VertexIndex].Value;
151     Операция — VertexPlanesOffsetCount[VertexIndex].Value++
152     Записывает в VertexPlanes[VertexPlaneFlatArrayIndex] значение PlaneIndex
```

<a id="sym-1404051"></a>

## Chaos::Legacy::TConvexFlattenedArrayStructureData::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexFlattenedArrayStructureData.h, строка 157 · function

```
void Chaos::Legacy::TConvexFlattenedArrayStructureData::Reset()
```

AST · строки 157–163

```
159 Вызывает PlaneVerticesOffsetCount.Reset()
160 Вызывает VertexPlanesOffsetCount.Reset()
161 Вызывает PlaneVertices.Reset()
162 Вызывает VertexPlanes.Reset()
```

<a id="sym-1404052"></a>

## Chaos::Legacy::TConvexFlattenedArrayStructureData::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexFlattenedArrayStructureData.h, строка 165 · function

```
void Chaos::Legacy::TConvexFlattenedArrayStructureData::Serialize(FArchive & Ar)
```

AST · строки 165–171

```
167 Операция — Ar << PlaneVerticesOffsetCount
168 Операция — Ar << VertexPlanesOffsetCount
169 Операция — Ar << PlaneVertices
170 Операция — Ar << VertexPlanes
```

<a id="sym-1404053"></a>

## Chaos::Legacy::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexFlattenedArrayStructureData.h, строка 173 · function

```
FArchive & Chaos::Legacy::operator <<(FArchive & Ar,TConvexFlattenedArrayStructureData<T_INDEX,T_OFFSETINDEX> & Value)
```

Границы Ctags · строки 173–177

```
175 Вызывает Value.Serialize(Ar)
176 Возвращает Ar
```

<a id="sym-1404054"></a>

## Chaos::Legacy::FLegacyConvexStructureDataLoader::Load

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexFlattenedArrayStructureData.h, строка 203 · function

```
void Chaos::Legacy::FLegacyConvexStructureDataLoader::Load(FArchive & Ar,TArray<TArray<int32>> & OutPlaneVertices,int32 & OutNumVertices)
```

AST · строки 203–217

```
205 Объявляет — bool bUseVariableSizeStructureDataUE4 = Ar.CustomVer(FPhysicsObjectVersion::GUID) >= FPhysicsObjectVersion::VariableConvexStructureData;
206 Объявляет — bool bUseVariableSizeStructureDataFN = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::ChaosConvexVariableStructureDataAndVerticesArray;
207 Объявляет — bool bUseVariableSizeStructureData = bUseVariableSizeStructureDataUE4 || bUseVariableSizeStructureDataFN;
209 Если (!bUseVariableSizeStructureData)
211   Вызывает LoadFixedSizeRaggedArrays(Ar, OutPlaneVertices, OutNumVertices)
213 Иначе
215   Вызывает LoadVariableSizePackedArrays(Ar, OutPlaneVertices, OutNumVertices)
```

<a id="sym-1404055"></a>

## Chaos::Legacy::FLegacyConvexStructureDataLoader::LoadFixedSizeRaggedArrays

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexFlattenedArrayStructureData.h, строка 228 · function

```
void Chaos::Legacy::FLegacyConvexStructureDataLoader::LoadFixedSizeRaggedArrays(FArchive & Ar,TArray<TArray<int32>> & OutPlaneVertices,int32 & OutNumVertices)
```

AST · строки 228–237

```
230 Объявляет — TArray<TArray<int32>> OldPlaneVertices;
231 Объявляет — TArray<TArray<int32>> OldVertexPlanes;
232 Операция — Ar << OldPlaneVertices
233 Операция — Ar << OldVertexPlanes
235 Записывает в OutPlaneVertices значение MoveTemp(OldPlaneVertices)
236 Записывает в OutNumVertices значение OldVertexPlanes.Num()
```

<a id="sym-1404056"></a>

## Chaos::Legacy::FLegacyConvexStructureDataLoader::LoadVariableSizePackedArrays

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexFlattenedArrayStructureData.h, строка 240 · function

```
void Chaos::Legacy::FLegacyConvexStructureDataLoader::LoadVariableSizePackedArrays(FArchive & Ar,TArray<TArray<int32>> & OutPlaneVertices,int32 & OutNumVertices)
```

AST · строки 240–264

```
242 Объявляет — EIndexType OldIndexType;
243 Объявляет — TArray<TArray<int32>> OldPlaneVertices;
244 Объявляет — int32 OldNumVertices = 0;
246 Операция — Ar << OldIndexType
249 Если (OldIndexType == EIndexType::S32)
251   Объявляет — FConvexFlattenedArrayStructureDataS32 OldData;
252   Операция — Ar << OldData
253   Вызывает ExtractData(OldData, OldPlaneVertices, OldNumVertices)
255 Иначе
255   Если (OldIndexType == EIndexType::U8)
257     Объявляет — FConvexFlattenedArrayStructureDataU8 OldData;
258     Операция — Ar << OldData
259     Вызывает ExtractData(OldData, OldPlaneVertices, OldNumVertices)
262 Записывает в OutPlaneVertices значение MoveTemp(OldPlaneVertices)
263 Записывает в OutNumVertices значение OldNumVertices
```

<a id="sym-1404057"></a>

## Chaos::Legacy::FLegacyConvexStructureDataLoader::ExtractData

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexFlattenedArrayStructureData.h, строка 269 · function

```
void Chaos::Legacy::FLegacyConvexStructureDataLoader::ExtractData(const T_OLDCONTAINER & OldData,TArray<TArray<int32>> & OldPlaneVertices,int32 & OldNumVertices)
```

AST · строки 269–281

```
271 Вызывает OldPlaneVertices.SetNum(OldData.NumPlanes())
272 Цикл — for (int32 PlaneIndex = 0; PlaneIndex < OldData.NumPlanes(); ++PlaneIndex)
274   Вызывает OldPlaneVertices[PlaneIndex].SetNum(OldData.NumPlaneVertices(PlaneIndex))
275   Цикл — for (int32 PlaneVertexIndex = 0; PlaneVertexIndex < OldData.NumPlaneVertices(PlaneIndex); ++PlaneVertexIndex)
277     Записывает в OldPlaneVertices[PlaneIndex][PlaneVertexIndex] значение (int32)OldData.GetPlaneVertex(PlaneIndex, PlaneVertexIndex)
280 Записывает в OldNumVertices значение OldData.NumVertices()
```

<a id="sym-1404058"></a>

## Chaos::TConvexHalfEdgeStructureData::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 56 · function

```
FArchive & Chaos::TConvexHalfEdgeStructureData::operator <<(FArchive & Ar,FPlaneData & Value)
```

Границы Ctags · строки 56–59

```
58 Возвращает Ar << Value.FirstHalfEdgeIndex << Value.NumHalfEdges
```

<a id="sym-1404059"></a>

## Chaos::TConvexHalfEdgeStructureData::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 73 · function

```
FArchive & Chaos::TConvexHalfEdgeStructureData::operator <<(FArchive & Ar,FHalfEdgeData & Value)
```

Границы Ctags · строки 73–76

```
75 Возвращает Ar << Value.PlaneIndex << Value.VertexIndex << Value.TwinHalfEdgeIndex
```

<a id="sym-1404060"></a>

## Chaos::TConvexHalfEdgeStructureData::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 85 · function

```
FArchive & Chaos::TConvexHalfEdgeStructureData::operator <<(FArchive & Ar,FVertexData & Value)
```

Границы Ctags · строки 85–88

```
87 Возвращает Ar << Value.FirstHalfEdgeIndex
```

<a id="sym-1404061"></a>

## Chaos::TConvexHalfEdgeStructureData::MakePlaneVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 108 · function

```
FConvexHalfEdgeStructureData Chaos::TConvexHalfEdgeStructureData::MakePlaneVertices(const TArray<TArray<int32>> & InPlaneVertices,int32 InNumVertices)
```

AST · строки 108–113

```
110 Объявляет — FConvexHalfEdgeStructureData StructureData;
111 Вызывает StructureData.SetPlaneVertices(InPlaneVertices, InNumVertices)
112 Возвращает StructureData
```

<a id="sym-1404062"></a>

## Chaos::TConvexHalfEdgeStructureData::CanMake

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 116 · function

```
bool Chaos::TConvexHalfEdgeStructureData::CanMake(const TArray<TArray<int32>> & InPlaneVertices,int32 InNumVertices)
```

AST · строки 116–126

```
118 Объявляет — int32 HalfEdgeCount = 0;
119 Цикл — for (int32 PlaneIndex = 0; PlaneIndex < InPlaneVertices.Num(); ++PlaneIndex)
121   Обновляет HalfEdgeCount операцией += с InPlaneVertices[PlaneIndex].Num()
125 Возвращает ((HalfEdgeCount <= MaxIndex) && (InPlaneVertices.Num() <= MaxIndex) && (InNumVertices <= MaxIndex))
```

<a id="sym-1404063"></a>

## Chaos::TConvexHalfEdgeStructureData::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 129 · function

```
bool Chaos::TConvexHalfEdgeStructureData::IsValid() const
```

AST · строки 129–129

```
129 Возвращает Planes.Num() > 0
```

<a id="sym-1404064"></a>

## Chaos::TConvexHalfEdgeStructureData::NumPlanes

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 130 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::NumPlanes() const
```

Возвращает результат Planes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает Planes.Num()
```

<a id="sym-1404065"></a>

## Chaos::TConvexHalfEdgeStructureData::NumHalfEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 131 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::NumHalfEdges() const
```

Возвращает результат HalfEdges.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает HalfEdges.Num()
```

<a id="sym-1404066"></a>

## Chaos::TConvexHalfEdgeStructureData::NumVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 132 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::NumVertices() const
```

Возвращает результат Vertices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает Vertices.Num()
```

<a id="sym-1404067"></a>

## Chaos::TConvexHalfEdgeStructureData::NumEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 135 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::NumEdges() const
```

Возвращает результат Edges.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает Edges.Num()
```

<a id="sym-1404068"></a>

## Chaos::TConvexHalfEdgeStructureData::GetPlane

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 137 · function

```
FPlaneData & Chaos::TConvexHalfEdgeStructureData::GetPlane(int32 PlaneIndex)
```

Возвращает результат индексирования Planes значением PlaneIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Planes.

Границы Ctags · строки 137–137

```
137 Возвращает Planes[PlaneIndex]
```

<a id="sym-1404069"></a>

## Chaos::TConvexHalfEdgeStructureData::GetPlane

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 138 · function

```
const FPlaneData & Chaos::TConvexHalfEdgeStructureData::GetPlane(int32 PlaneIndex) const
```

Возвращает результат индексирования Planes значением PlaneIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Planes.

Границы Ctags · строки 138–138

```
138 Возвращает Planes[PlaneIndex]
```

<a id="sym-1404070"></a>

## Chaos::TConvexHalfEdgeStructureData::GetHalfEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 139 · function

```
FHalfEdgeData & Chaos::TConvexHalfEdgeStructureData::GetHalfEdge(int32 HalfEdgeIndex)
```

Возвращает результат индексирования HalfEdges значением HalfEdgeIndex. Проверка допустимости индекса внутри оператора [] зависит от типа HalfEdges.

Границы Ctags · строки 139–139

```
139 Возвращает HalfEdges[HalfEdgeIndex]
```

<a id="sym-1404071"></a>

## Chaos::TConvexHalfEdgeStructureData::GetHalfEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 140 · function

```
const FHalfEdgeData & Chaos::TConvexHalfEdgeStructureData::GetHalfEdge(int32 HalfEdgeIndex) const
```

Возвращает результат индексирования HalfEdges значением HalfEdgeIndex. Проверка допустимости индекса внутри оператора [] зависит от типа HalfEdges.

Границы Ctags · строки 140–140

```
140 Возвращает HalfEdges[HalfEdgeIndex]
```

<a id="sym-1404072"></a>

## Chaos::TConvexHalfEdgeStructureData::GetHalfEdgeIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 141 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::GetHalfEdgeIndex(int32 EdgeIndex) const
```

Возвращает результат индексирования Edges значением EdgeIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Edges.

AST · строки 141–141

```
141 Возвращает Edges[EdgeIndex]
```

<a id="sym-1404073"></a>

## Chaos::TConvexHalfEdgeStructureData::GetVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 142 · function

```
FVertexData & Chaos::TConvexHalfEdgeStructureData::GetVertex(int32 VertexIndex)
```

Возвращает результат индексирования Vertices значением VertexIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Vertices.

Границы Ctags · строки 142–142

```
142 Возвращает Vertices[VertexIndex]
```

<a id="sym-1404074"></a>

## Chaos::TConvexHalfEdgeStructureData::GetVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 143 · function

```
const FVertexData & Chaos::TConvexHalfEdgeStructureData::GetVertex(int32 VertexIndex) const
```

Возвращает результат индексирования Vertices значением VertexIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Vertices.

Границы Ctags · строки 143–143

```
143 Возвращает Vertices[VertexIndex]
```

<a id="sym-1404075"></a>

## Chaos::TConvexHalfEdgeStructureData::NumPlaneHalfEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 146 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::NumPlaneHalfEdges(int32 PlaneIndex) const
```

AST · строки 146–149

```
148 Возвращает GetPlane(PlaneIndex).NumHalfEdges
```

<a id="sym-1404076"></a>

## Chaos::TConvexHalfEdgeStructureData::GetPlaneHalfEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 155 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::GetPlaneHalfEdge(int32 PlaneIndex,int32 PlaneEdgeIndex) const
```

AST · строки 155–160

```
157 Вызывает check(PlaneEdgeIndex >= 0)
158 Вызывает check(PlaneEdgeIndex < NumPlaneHalfEdges(PlaneIndex))
159 Возвращает GetPlane(PlaneIndex).FirstHalfEdgeIndex + PlaneEdgeIndex
```

<a id="sym-1404077"></a>

## Chaos::TConvexHalfEdgeStructureData::NumPlaneVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 164 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::NumPlaneVertices(int32 PlaneIndex) const
```

AST · строки 164–167

```
166 Возвращает GetPlane(PlaneIndex).NumHalfEdges
```

<a id="sym-1404078"></a>

## Chaos::TConvexHalfEdgeStructureData::GetPlaneVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 173 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::GetPlaneVertex(int32 PlaneIndex,int32 PlaneVertexIndex) const
```

AST · строки 173–177

```
175 Объявляет — const int32 HalfEdgeIndex = GetPlaneHalfEdge(PlaneIndex, PlaneVertexIndex);
176 Возвращает GetHalfEdge(HalfEdgeIndex).VertexIndex
```

<a id="sym-1404079"></a>

## Chaos::TConvexHalfEdgeStructureData::GetHalfEdgePlane

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 181 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::GetHalfEdgePlane(int32 HalfEdgeIndex) const
```

AST · строки 181–184

```
183 Возвращает GetHalfEdge(HalfEdgeIndex).PlaneIndex
```

<a id="sym-1404080"></a>

## Chaos::TConvexHalfEdgeStructureData::GetHalfEdgeVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 188 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::GetHalfEdgeVertex(int32 HalfEdgeIndex) const
```

AST · строки 188–191

```
190 Возвращает GetHalfEdge(HalfEdgeIndex).VertexIndex
```

<a id="sym-1404081"></a>

## Chaos::TConvexHalfEdgeStructureData::GetTwinHalfEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 195 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::GetTwinHalfEdge(int32 HalfEdgeIndex) const
```

AST · строки 195–198

```
197 Возвращает GetHalfEdge(HalfEdgeIndex).TwinHalfEdgeIndex
```

<a id="sym-1404082"></a>

## Chaos::TConvexHalfEdgeStructureData::GetPrevHalfEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 203 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::GetPrevHalfEdge(int32 HalfEdgeIndex) const
```

AST · строки 203–209

```
206 Объявляет — const int32 PlaneIndex = GetHalfEdge(HalfEdgeIndex).PlaneIndex;
207 Объявляет — const int32 PlaneHalfEdgeIndex = HalfEdgeIndex - GetPlane(PlaneIndex).FirstHalfEdgeIndex;
208 Возвращает GetPrevPlaneHalfEdge(PlaneIndex, PlaneHalfEdgeIndex)
```

<a id="sym-1404083"></a>

## Chaos::TConvexHalfEdgeStructureData::GetNextHalfEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 214 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::GetNextHalfEdge(int32 HalfEdgeIndex) const
```

AST · строки 214–220

```
217 Объявляет — const int32 PlaneIndex = GetHalfEdge(HalfEdgeIndex).PlaneIndex;
218 Объявляет — const int32 PlaneHalfEdgeIndex = HalfEdgeIndex - GetPlane(PlaneIndex).FirstHalfEdgeIndex;
219 Возвращает GetNextPlaneHalfEdge(PlaneIndex, PlaneHalfEdgeIndex)
```

<a id="sym-1404084"></a>

## Chaos::TConvexHalfEdgeStructureData::GetEdgeVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 226 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::GetEdgeVertex(int32 EdgeIndex,int32 EdgeVertexIndex) const
```

AST · строки 226–236

```
228 Если (EdgeVertexIndex == 0)
230   Возвращает GetHalfEdgeVertex(Edges[EdgeIndex])
232 Иначе
234   Возвращает GetHalfEdgeVertex(GetTwinHalfEdge(Edges[EdgeIndex]))
```

<a id="sym-1404085"></a>

## Chaos::TConvexHalfEdgeStructureData::GetEdgePlane

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 242 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::GetEdgePlane(int32 EdgeIndex,int32 EdgePlaneIndex) const
```

AST · строки 242–252

```
244 Если (EdgePlaneIndex == 0)
246   Возвращает GetHalfEdgePlane(Edges[EdgeIndex])
248 Иначе
250   Возвращает GetHalfEdgePlane(GetTwinHalfEdge(Edges[EdgeIndex]))
```

<a id="sym-1404086"></a>

## Chaos::TConvexHalfEdgeStructureData::GetVertexFirstHalfEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 256 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::GetVertexFirstHalfEdge(int32 VertexIndex) const
```

AST · строки 256–259

```
258 Возвращает GetVertex(VertexIndex).FirstHalfEdgeIndex
```

<a id="sym-1404087"></a>

## Chaos::TConvexHalfEdgeStructureData::VisitPlaneEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 265 · function

```
void Chaos::TConvexHalfEdgeStructureData::VisitPlaneEdges(int32 PlaneIndex,const FVisitorType & Visitor) const
```

AST · строки 265–282

```
267 Объявляет — const int32 FirstHalfEdgeIndex = GetPlane(PlaneIndex).FirstHalfEdgeIndex;
268 Объявляет — int32 HalfEdgeIndex0 = FirstHalfEdgeIndex;
269 Если (HalfEdgeIndex0 != InvalidIndex)
271   Объявляет — bool bContinue = true;
272   Тело цикла — do
274     Объявляет — const int32 HalfEdgeIndex1 = GetNextHalfEdge(HalfEdgeIndex0);
275     Если (HalfEdgeIndex1 != InvalidIndex)
277       Записывает в bContinue значение Visitor(HalfEdgeIndex0, HalfEdgeIndex1)
279     Записывает в HalfEdgeIndex0 значение HalfEdgeIndex1
272   Условие продолжения — (bContinue && (HalfEdgeIndex0 != FirstHalfEdgeIndex) && (HalfEdgeIndex0 != InvalidIndex))
```

<a id="sym-1404088"></a>

## Chaos::TConvexHalfEdgeStructureData::VisitVertexHalfEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 288 · function

```
void Chaos::TConvexHalfEdgeStructureData::VisitVertexHalfEdges(int32 VertexIndex,const FVisitorType & Visitor) const
```

AST · строки 288–306

```
290 Объявляет — const int32 FirstHalfEdgeIndex = GetVertex(VertexIndex).FirstHalfEdgeIndex;
291 Объявляет — int32 HalfEdgeIndex = FirstHalfEdgeIndex;
292 Если (HalfEdgeIndex != InvalidIndex)
294   Объявляет — bool bContinue = true;
295   Тело цикла — do
297     Записывает в bContinue значение Visitor(HalfEdgeIndex)
298     Объявляет — const int32 TwinHalfEdgeIndex = GetTwinHalfEdge(HalfEdgeIndex);
299     Если (TwinHalfEdgeIndex == InvalidIndex)
301       Выходит из ближайшего цикла или switch — break;
303     Записывает в HalfEdgeIndex значение GetNextHalfEdge(TwinHalfEdgeIndex)
295   Условие продолжения — (bContinue && (HalfEdgeIndex != FirstHalfEdgeIndex) && (HalfEdgeIndex != InvalidIndex))
```

<a id="sym-1404089"></a>

## Chaos::TConvexHalfEdgeStructureData::FindVertexPlanes

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 309 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::FindVertexPlanes(int32 VertexIndex,int32 * PlaneIndices,int32 MaxVertexPlanes) const
```

AST · строки 309–324

```
311 Объявляет — int32 NumPlanesFound = 0;
313 Если (MaxVertexPlanes > 0)
315   Вызывает VisitVertexHalfEdges(VertexIndex, [this, PlaneIndices, MaxVertexPlanes, &NumPlanesFound](int32 HalfEdgeIndex) { PlaneIndices[NumPlanesFound++] = GetHalfEdgePlane(HalfEdgeIndex); return (NumPlanesFound < MaxVertexPlanes); })
323 Возвращает NumPlanesFound
```

<a id="sym-1404090"></a>

## Chaos::TConvexHalfEdgeStructureData::FindVertexPlanes::__anonc9435a010102

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 317 · function

```
Chaos::TConvexHalfEdgeStructureData::FindVertexPlanes::__anonc9435a010102(int32 HalfEdgeIndex)
```

Лямбда AST · строки 317–320

```
316 Захват лямбды — [this, PlaneIndices, MaxVertexPlanes, &NumPlanesFound]
318 Записывает в PlaneIndices[NumPlanesFound++] значение GetHalfEdgePlane(HalfEdgeIndex)
319 Возвращает (NumPlanesFound < MaxVertexPlanes)
```

<a id="sym-1404091"></a>

## Chaos::TConvexHalfEdgeStructureData::GetVertexPlanes3

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 326 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::GetVertexPlanes3(int32 VertexIndex,int32 & PlaneIndex0,int32 & PlaneIndex1,int32 & PlaneIndex2) const
```

AST · строки 326–333

```
328 Объявляет — const FVertexPlanes& VertexPlane = VertexPlanes[VertexIndex];
329 Записывает в PlaneIndex0 значение (int32)VertexPlane.PlaneIndices[0]
330 Записывает в PlaneIndex1 значение (int32)VertexPlane.PlaneIndices[1]
331 Записывает в PlaneIndex2 значение (int32)VertexPlane.PlaneIndices[2]
332 Возвращает (int32)VertexPlane.NumPlaneIndices
```

<a id="sym-1404092"></a>

## Chaos::TConvexHalfEdgeStructureData::BuildRegularDatas

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 336 · function

```
bool Chaos::TConvexHalfEdgeStructureData::BuildRegularDatas(const TArray<TArray<int32>> & InPlaneVertices,int32 InNumVertices)
```

AST с фрагментами · строки 336–437

```
339 Объявляет — int32 HalfEdgeCount = 0;
340 Цикл — for (int32 PlaneIndex = 0; PlaneIndex < InPlaneVertices.Num(); ++PlaneIndex)
342   Обновляет HalfEdgeCount операцией += с InPlaneVertices[PlaneIndex].Num()
345 Если ((InPlaneVertices.Num() > MaxIndex) || (HalfEdgeCount > MaxIndex) || (InNumVertices > MaxIndex))
348   Вызывает UE_LOG(LogChaos, Error, TEXT("Unable to create structure data for convex. MaxIndex too small (%" SIZE_T_FMT " bytes) for Planes: %d HalfEdges: %d Verts: %d"), sizeof(FIndex), InPlaneVertices.Num(), HalfEdgeCount, InNumVertices)
349   Возвращает false
352 Вызывает Planes.SetNum(InPlaneVertices.Num())
353 Вызывает HalfEdges.SetNum(HalfEdgeCount)
354 Вызывает Vertices.SetNum(InNumVertices)
355 Вызывает VertexPlanes.SetNum(InNumVertices)
357 Объявляет — TArray<FVertexHalfEdges> VertexHalfEdges;
358 Объявляет — TArray<FIndex> HalfEdgeVertices;
360 Вызывает VertexHalfEdges.SetNum(InNumVertices)
361 Вызывает HalfEdgeVertices.SetNum(HalfEdgeCount)
364 Цикл — for (int32 VertexIndex = 0; VertexIndex < Vertices.Num(); ++VertexIndex)
366   Записывает в GetVertex(VertexIndex).FirstHalfEdgeIndex значение InvalidIndex
372 Объявляет — int32 NextHalfEdgeIndex = 0;
373 Цикл — for (int32 PlaneIndex = 0; PlaneIndex < InPlaneVertices.Num(); ++PlaneIndex)
375   Объявляет — const TArray<int32>& PlaneVertices = InPlaneVertices[PlaneIndex];
377   Записывает в GetPlane(PlaneIndex) значение { (FIndex)NextHalfEdgeIndex, (FIndex)PlaneVertices.Num() }
383   Цикл — for (int32 PlaneVertexIndex = 0; PlaneVertexIndex < PlaneVertices.Num(); ++PlaneVertexIndex)
386     Объявляет — const int32 VertexIndex0 = PlaneVertices[PlaneVertexIndex];
387     Объявляет — const int32 VertexIndex1 = PlaneVertices[(PlaneVertexIndex + 1) % PlaneVertices.Num()];
388     Записывает в GetHalfEdge(NextHalfEdgeIndex) значение { (FIndex)PlaneIndex, (FIndex)VertexIndex0, (FIndex)VertexIndex1, // Will get converted to a half-edge index later }
394     Записывает в HalfEdgeVertices[NextHalfEdgeIndex] значение (FIndex)VertexIndex1
398     Если (Vertices[VertexIndex0].FirstHalfEdgeIndex == InvalidIndex)
400       Записывает в Vertices[VertexIndex0].FirstHalfEdgeIndex значение (FIndex)NextHalfEdgeIndex
404     Записывает в VertexHalfEdges[VertexIndex0].HalfEdgeIndices[VertexHalfEdges[VertexIndex0].NumHalfEdgeIndices++] значение (FIndex)NextHalfEdgeIndex
407     Записывает в VertexPlanes[VertexIndex0].PlaneIndices[VertexPlanes[VertexIndex0].NumPlaneIndices++] значение (FIndex)PlaneIndex
409     Операция — ++NextHalfEdgeIndex
412 Вызывает Edges.Empty()
413 Вызывает Edges.Reserve(NumHalfEdges() / 2)
415 Цикл — for (int32 HalfEdgeIndex = 0; HalfEdgeIndex < HalfEdges.Num(); ++HalfEdgeIndex)
417   Объявляет — const int32 VertexIndex0 = HalfEdges[HalfEdgeIndex].VertexIndex;
418   Объявляет — const int32 VertexIndex1 = HalfEdges[HalfEdgeIndex].TwinHalfEdgeIndex;
420   Цикл — for(int32 VertexHalfEdgeIndex = 0, NumHalfEdgeIndices = VertexHalfEdges[VertexIndex1].NumHalfEdgeIndices; VertexHalfEdgeIndex < NumHalfEdgeIndices; ++VertexHalfEdgeIndex)
423     Объявляет — const FIndex TwinHalfEdgeIndex = VertexHalfEdges[VertexIndex1].HalfEdgeIndices[VertexHalfEdgeIndex];
424     Если (HalfEdgeVertices[TwinHalfEdgeIndex] == VertexIndex0)
426       Записывает в HalfEdges[HalfEdgeIndex].TwinHalfEdgeIndex значение TwinHalfEdgeIndex
427       Выходит из ближайшего цикла или switch — break;
431   Если (VertexIndex0 < HalfEdges[HalfEdges[HalfEdgeIndex].TwinHalfEdgeIndex].VertexIndex)
433     Вызывает Edges.Add((FIndex)HalfEdgeIndex)
436 Возвращает true
```

<a id="sym-1404093"></a>

## Chaos::TConvexHalfEdgeStructureData::SetPlaneVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 443 · function

```
bool Chaos::TConvexHalfEdgeStructureData::SetPlaneVertices(const TArray<TArray<int32>> & InPlaneVertices,int32 InNumVertices)
```

AST с фрагментами · строки 443–555

```
446 Объявляет — int32 HalfEdgeCount = 0;
447 Цикл — for (int32 PlaneIndex = 0; PlaneIndex < InPlaneVertices.Num(); ++PlaneIndex)
449   Обновляет HalfEdgeCount операцией += с InPlaneVertices[PlaneIndex].Num()
452 Если ((InPlaneVertices.Num() > MaxIndex) || (HalfEdgeCount > MaxIndex) || (InNumVertices > MaxIndex))
455   Вызывает UE_LOG(LogChaos, Error, TEXT("Unable to create structure data for convex. MaxIndex too small (%" SIZE_T_FMT " bytes) for Planes: %d HalfEdges: %d Verts: %d"), sizeof(FIndex), InPlaneVertices.Num(), HalfEdgeCount, InNumVertices)
456   Возвращает false
459 Вызывает Planes.SetNum(InPlaneVertices.Num())
460 Вызывает HalfEdges.SetNum(HalfEdgeCount)
461 Вызывает Vertices.SetNum(InNumVertices)
464 Цикл — for (int32 VertexIndex = 0; VertexIndex < Vertices.Num(); ++VertexIndex)
466   Записывает в GetVertex(VertexIndex).FirstHalfEdgeIndex значение InvalidIndex
472 Объявляет — int32 NextHalfEdgeIndex = 0;
473 Цикл — for (int32 PlaneIndex = 0; PlaneIndex < InPlaneVertices.Num(); ++PlaneIndex)
475   Объявляет — const TArray<int32>& PlaneVertices = InPlaneVertices[PlaneIndex];
477   Записывает в GetPlane(PlaneIndex) значение { (FIndex)NextHalfEdgeIndex, (FIndex)PlaneVertices.Num() }
483   Цикл — for (int32 PlaneVertexIndex = 0; PlaneVertexIndex < PlaneVertices.Num(); ++PlaneVertexIndex)
486     Объявляет — const int32 VertexIndex0 = PlaneVertices[PlaneVertexIndex];
487     Объявляет — const int32 VertexIndex1 = PlaneVertices[(PlaneVertexIndex + 1) % PlaneVertices.Num()];
488     Записывает в GetHalfEdge(NextHalfEdgeIndex) значение { (FIndex)PlaneIndex, (FIndex)VertexIndex0, (FIndex)VertexIndex1, // Will get converted to a half-edge index later }
496     Если (Vertices[VertexIndex0].FirstHalfEdgeIndex == InvalidIndex)
498       Записывает в Vertices[VertexIndex0].FirstHalfEdgeIndex значение (FIndex)NextHalfEdgeIndex
501     Операция — ++NextHalfEdgeIndex
510 Объявляет — TArray<bool> HalfEdgeTwinned;
511 Объявляет — TArray<FIndex> TwinHalfEdgeIndices;
512 Вызывает TwinHalfEdgeIndices.SetNum(HalfEdges.Num())
513 Вызывает HalfEdgeTwinned.SetNum(HalfEdges.Num())
514 Цикл — for (int32 HalfEdgeIndex = 0; HalfEdgeIndex < TwinHalfEdgeIndices.Num(); ++HalfEdgeIndex)
516   Записывает в TwinHalfEdgeIndices[HalfEdgeIndex] значение InvalidIndex
517   Записывает в HalfEdgeTwinned[HalfEdgeIndex] значение false
519 Цикл — for (int32 HalfEdgeIndex0 = 0; HalfEdgeIndex0 < HalfEdges.Num(); ++HalfEdgeIndex0)
521   Объявляет — const int32 VertexIndex0 = HalfEdges[HalfEdgeIndex0].VertexIndex;
522   Объявляет — const int32 VertexIndex1 = HalfEdges[HalfEdgeIndex0].TwinHalfEdgeIndex;
525   Цикл — for (int32 HalfEdgeIndex1 = 0; HalfEdgeIndex1 < HalfEdges.Num(); ++HalfEdgeIndex1)
527     Если ((HalfEdges[HalfEdgeIndex1].VertexIndex == VertexIndex1) && (HalfEdges[HalfEdgeIndex1].TwinHalfEdgeIndex == VertexIndex0))
530       Если (!HalfEdgeTwinned[HalfEdgeIndex1])
532         Записывает в TwinHalfEdgeIndices[HalfEdgeIndex0] значение (FIndex)HalfEdgeIndex1
533         Записывает в HalfEdgeTwinned[HalfEdgeIndex1] значение true
535       Иначе
537         Записывает в TwinHalfEdgeIndices[HalfEdgeIndex0] значение InvalidIndex
539       Выходит из ближайшего цикла или switch — break;
545 Цикл — for (int32 HalfEdgeIndex = 0; HalfEdgeIndex < HalfEdges.Num(); ++HalfEdgeIndex)
547   Записывает в GetHalfEdge(HalfEdgeIndex).TwinHalfEdgeIndex значение (FIndex)TwinHalfEdgeIndices[HalfEdgeIndex]
550 Вызывает BuildVertexPlanes()
552 Вызывает BuildUniqueEdgeList()
554 Возвращает true
```

<a id="sym-1404094"></a>

## Chaos::TConvexHalfEdgeStructureData::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 557 · function

```
void Chaos::TConvexHalfEdgeStructureData::Serialize(FArchive & Ar)
```

AST · строки 557–583

```
559 Вызывает Ar.UsingCustomVersion(FPhysicsObjectVersion::GUID)
561 Операция — Ar << Planes
562 Операция — Ar << HalfEdges
563 Операция — Ar << Vertices
565 Объявляет — const bool bHasUniqueEdgeList = Ar.CustomVer(FPhysicsObjectVersion::GUID) >= FPhysicsObjectVersion::ChaosConvexHasUniqueEdgeSet;
566 Если (bHasUniqueEdgeList)
568   Операция — Ar << Edges
573 Если (Ar.IsLoading() && (Edges.Num() == 0) && (HalfEdges.Num() > 0))
575   Вызывает BuildUniqueEdgeList()
576   Вызывает ensureMsgf(Edges.Num() > 0, TEXT("Invalid edge data on convex in Load"))
579 Если (Ar.IsLoading())
581   Вызывает BuildVertexPlanes()
```

<a id="sym-1404095"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 585 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,FConvexHalfEdgeStructureData & Value)
```

Границы Ctags · строки 585–589

```
587 Вызывает Value.Serialize(Ar)
588 Возвращает Ar
```

<a id="sym-1404096"></a>

## Chaos::TConvexHalfEdgeStructureData::FISPCDataVerifier::OffsetOfPlanes

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 597 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::FISPCDataVerifier::OffsetOfPlanes()
```

Возвращает результат offsetof с аргументами TConvexHalfEdgeStructureData, Planes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 597–597

```
597 Возвращает offsetof(TConvexHalfEdgeStructureData, Planes)
```

<a id="sym-1404097"></a>

## Chaos::TConvexHalfEdgeStructureData::FISPCDataVerifier::SizeOfPlanes

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 598 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::FISPCDataVerifier::SizeOfPlanes()
```

Возвращает результат sizeof с аргументами TConvexHalfEdgeStructureData::Planes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 598–598

```
598 Возвращает sizeof(TConvexHalfEdgeStructureData::Planes)
```

<a id="sym-1404098"></a>

## Chaos::TConvexHalfEdgeStructureData::FISPCDataVerifier::OffsetOfHalfEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 599 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::FISPCDataVerifier::OffsetOfHalfEdges()
```

Возвращает результат offsetof с аргументами TConvexHalfEdgeStructureData, HalfEdges. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 599–599

```
599 Возвращает offsetof(TConvexHalfEdgeStructureData, HalfEdges)
```

<a id="sym-1404099"></a>

## Chaos::TConvexHalfEdgeStructureData::FISPCDataVerifier::SizeOfHalfEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 600 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::FISPCDataVerifier::SizeOfHalfEdges()
```

Возвращает результат sizeof с аргументами TConvexHalfEdgeStructureData::HalfEdges. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 600–600

```
600 Возвращает sizeof(TConvexHalfEdgeStructureData::HalfEdges)
```

<a id="sym-1404100"></a>

## Chaos::TConvexHalfEdgeStructureData::FISPCDataVerifier::OffsetOfVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 601 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::FISPCDataVerifier::OffsetOfVertices()
```

Возвращает результат offsetof с аргументами TConvexHalfEdgeStructureData, Vertices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 601–601

```
601 Возвращает offsetof(TConvexHalfEdgeStructureData, Vertices)
```

<a id="sym-1404101"></a>

## Chaos::TConvexHalfEdgeStructureData::FISPCDataVerifier::SizeOfVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 602 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::FISPCDataVerifier::SizeOfVertices()
```

Возвращает результат sizeof с аргументами TConvexHalfEdgeStructureData::Vertices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 602–602

```
602 Возвращает sizeof(TConvexHalfEdgeStructureData::Vertices)
```

<a id="sym-1404102"></a>

## Chaos::TConvexHalfEdgeStructureData::FISPCDataVerifier::OffsetOfEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 603 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::FISPCDataVerifier::OffsetOfEdges()
```

Возвращает результат offsetof с аргументами TConvexHalfEdgeStructureData, Edges. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 603–603

```
603 Возвращает offsetof(TConvexHalfEdgeStructureData, Edges)
```

<a id="sym-1404103"></a>

## Chaos::TConvexHalfEdgeStructureData::FISPCDataVerifier::SizeOfEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 604 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::FISPCDataVerifier::SizeOfEdges()
```

Возвращает результат sizeof с аргументами TConvexHalfEdgeStructureData::Edges. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 604–604

```
604 Возвращает sizeof(TConvexHalfEdgeStructureData::Edges)
```

<a id="sym-1404104"></a>

## Chaos::TConvexHalfEdgeStructureData::FISPCDataVerifier::OffsetOfVertexPlanes

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 605 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::FISPCDataVerifier::OffsetOfVertexPlanes()
```

Возвращает результат offsetof с аргументами TConvexHalfEdgeStructureData, VertexPlanes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 605–605

```
605 Возвращает offsetof(TConvexHalfEdgeStructureData, VertexPlanes)
```

<a id="sym-1404105"></a>

## Chaos::TConvexHalfEdgeStructureData::FISPCDataVerifier::SizeOfVertexPlanes

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 606 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::FISPCDataVerifier::SizeOfVertexPlanes()
```

Возвращает результат sizeof с аргументами TConvexHalfEdgeStructureData::VertexPlanes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 606–606

```
606 Возвращает sizeof(TConvexHalfEdgeStructureData::VertexPlanes)
```

<a id="sym-1404106"></a>

## Chaos::TConvexHalfEdgeStructureData::GetPrevPlaneHalfEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 617 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::GetPrevPlaneHalfEdge(int32 PlaneIndex,int32 PlaneHalfEdgeIndex) const
```

AST · строки 617–625

```
620 Вызывает check(PlaneHalfEdgeIndex >= 0)
621 Вызывает check(PlaneHalfEdgeIndex < NumPlaneHalfEdges(PlaneIndex))
622 Объявляет — const int32 PlaneHalfEdgeCount = NumPlaneHalfEdges(PlaneIndex);
623 Объявляет — const int32 PrevPlaneHalfEdgeIndex = (PlaneHalfEdgeIndex + PlaneHalfEdgeCount - 1) % PlaneHalfEdgeCount;
624 Возвращает GetPlaneHalfEdge(PlaneIndex, PrevPlaneHalfEdgeIndex)
```

<a id="sym-1404107"></a>

## Chaos::TConvexHalfEdgeStructureData::GetNextPlaneHalfEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 631 · function

```
int32 Chaos::TConvexHalfEdgeStructureData::GetNextPlaneHalfEdge(int32 PlaneIndex,int32 PlaneHalfEdgeIndex) const
```

AST · строки 631–639

```
634 Вызывает check(PlaneHalfEdgeIndex >= 0)
635 Вызывает check(PlaneHalfEdgeIndex < NumPlaneHalfEdges(PlaneIndex))
636 Объявляет — const int32 PlaneHalfEdgeCount = NumPlaneHalfEdges(PlaneIndex);
637 Объявляет — const int32 NextPlaneHalfEdgeIndex = (PlaneHalfEdgeIndex + 1) % PlaneHalfEdgeCount;
638 Возвращает GetPlaneHalfEdge(PlaneIndex, NextPlaneHalfEdgeIndex)
```

<a id="sym-1404108"></a>

## Chaos::TConvexHalfEdgeStructureData::BuildUniqueEdgeList

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 643 · function

```
void Chaos::TConvexHalfEdgeStructureData::BuildUniqueEdgeList()
```

AST · строки 643–663

```
645 Вызывает Edges.Empty()
646 Вызывает Edges.Reserve(NumHalfEdges() / 2)
648 Цикл — for (int32 HalfEdgeIndex = 0; HalfEdgeIndex < NumHalfEdges(); ++HalfEdgeIndex)
650   Объявляет — const FHalfEdgeData& Edge = GetHalfEdge(HalfEdgeIndex);
651   Если (Edge.TwinHalfEdgeIndex != InvalidIndex)
653     Объявляет — const FHalfEdgeData& TwinEdge = GetHalfEdge(Edge.TwinHalfEdgeIndex);
654     Если ((Edge.VertexIndex != InvalidIndex) && (TwinEdge.VertexIndex != InvalidIndex))
656       Если (Edge.VertexIndex < TwinEdge.VertexIndex)
658         Вызывает Edges.Add((FIndex)HalfEdgeIndex)
```

<a id="sym-1404109"></a>

## Chaos::TConvexHalfEdgeStructureData::BuildVertexPlanes

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexHalfEdgeStructureData.h, строка 665 · function

```
void Chaos::TConvexHalfEdgeStructureData::BuildVertexPlanes()
```

AST · строки 665–710

```
667 Вызывает VertexPlanes.SetNum(Vertices.Num())
669 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices(); ++VertexIndex)
671   Объявляет — FVertexPlanes& VertexPlane = VertexPlanes[VertexIndex];
672   Записывает в VertexPlane.NumPlaneIndices значение 0
673   Записывает в VertexPlane.PlaneIndices[0] значение FIndex(INDEX_NONE)
674   Записывает в VertexPlane.PlaneIndices[1] значение FIndex(INDEX_NONE)
675   Записывает в VertexPlane.PlaneIndices[2] значение FIndex(INDEX_NONE)
677   Объявляет — const int32 FirstHalfEdgeIndex = GetVertex(VertexIndex).FirstHalfEdgeIndex;
678   Объявляет — int32 HalfEdgeIndex = FirstHalfEdgeIndex;
679   Если (HalfEdgeIndex != InvalidIndex)
681     Тело цикла — do
683       Если (VertexPlane.NumPlaneIndices < (FIndex)UE_ARRAY_COUNT(VertexPlane.PlaneIndices))
685         Записывает в VertexPlane.PlaneIndices[VertexPlane.NumPlaneIndices] значение (FIndex)GetHalfEdgePlane(HalfEdgeIndex)
692       Операция — ++VertexPlane.NumPlaneIndices
695       Если (!ensure(VertexPlane.NumPlaneIndices <= Planes.Num()))
697         Записывает в VertexPlane.NumPlaneIndices значение 0
698         Выходит из ближайшего цикла или switch — break;
701       Объявляет — const int32 TwinHalfEdgeIndex = GetTwinHalfEdge(HalfEdgeIndex);
702       Если (TwinHalfEdgeIndex == InvalidIndex)
704         Выходит из ближайшего цикла или switch — break;
706       Записывает в HalfEdgeIndex значение GetNextHalfEdge(TwinHalfEdgeIndex)
681     Условие продолжения — ((HalfEdgeIndex != FirstHalfEdgeIndex) && (HalfEdgeIndex != InvalidIndex))
```

<a id="sym-1404110"></a>

## Chaos::Private::FConvexOptimizer::FConvexOptimizer

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexOptimizer.h, строка 56 · prototype

```
Chaos::Private::FConvexOptimizer::FConvexOptimizer()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395925)

<a id="sym-1404111"></a>

## Chaos::Private::FConvexOptimizer::~FConvexOptimizer

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexOptimizer.h, строка 59 · prototype

```
Chaos::Private::FConvexOptimizer::~FConvexOptimizer()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395926)

Комментарий исходника

```
Default destructor
```

<a id="sym-1404112"></a>

## Chaos::Private::FConvexOptimizer::SimplifyRootConvexes

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexOptimizer.h, строка 62 · prototype

```
void Chaos::Private::FConvexOptimizer::SimplifyRootConvexes(const Chaos::FImplicitObjectUnionPtr & UnionGeometry,const FShapesArray & UnionShapes,const EObjectStateType ObjectState,const TBitArray<> & bOptimizeConvexes)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395932)

Комментарий исходника

```
Simplify all the convexes in the hierarchy
```

<a id="sym-1404113"></a>

## Chaos::Private::FConvexOptimizer::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexOptimizer.h, строка 66 · function

```
bool Chaos::Private::FConvexOptimizer::IsValid() const
```

AST · строки 66–66

```
66 Возвращает !SimplifiedConvexes.IsEmpty()
```

<a id="sym-1404114"></a>

## Chaos::Private::FConvexOptimizer::VisitCollisionObjects

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexOptimizer.h, строка 69 · prototype

```
void Chaos::Private::FConvexOptimizer::VisitCollisionObjects(const FImplicitHierarchyVisitor & VisitorFunc) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395927)

Комментарий исходника

```
Visit all the collision objects if they exist / otherwise forward it to the RootHierarchy
```

<a id="sym-1404115"></a>

## Chaos::Private::FConvexOptimizer::VisitOverlappingObjects

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexOptimizer.h, строка 72 · prototype

```
void Chaos::Private::FConvexOptimizer::VisitOverlappingObjects(const FAABB3 & LocalBounds,const FImplicitHierarchyVisitor & VisitorFunc) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395928)

Комментарий исходника

```
Visit all the overlapping objects if they exist / otherwise forward it to the RootHierarchy
```

<a id="sym-1404116"></a>

## Chaos::Private::FConvexOptimizer::GetShapeInstances

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexOptimizer.h, строка 75 · function

```
const FShapeInstanceArray & Chaos::Private::FConvexOptimizer::GetShapeInstances() const
```

Границы Ctags · строки 75–75

```
75 Возвращает ShapesArray
```

<a id="sym-1404117"></a>

## Chaos::Private::FConvexOptimizer::NumCollisionObjects

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexOptimizer.h, строка 78 · prototype

```
int32 Chaos::Private::FConvexOptimizer::NumCollisionObjects() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395943)

Комментарий исходника

```
Get the number of collision objects
```

<a id="sym-1404118"></a>

## Chaos::Private::FConvexOptimizer::BuildUnionConnectivity

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexOptimizer.h, строка 83 · prototype

```
void Chaos::Private::FConvexOptimizer::BuildUnionConnectivity(const Chaos::FImplicitObjectUnionPtr & UnionGeometry)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395938)

Комментарий исходника

```
Build union connectivity for merging
```

<a id="sym-1404119"></a>

## Chaos::Private::FConvexOptimizer::MergeConnectedShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexOptimizer.h, строка 86 · prototype

```
void Chaos::Private::FConvexOptimizer::MergeConnectedShapes(const Chaos::FImplicitObjectUnionPtr & UnionGeometry,TArray<FTriboxNode> & MergedNodes)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395941)

Комментарий исходника

```
Merge the connected shapes
```

<a id="sym-1404120"></a>

## Chaos::Private::FConvexOptimizer::BuildSingleConvex

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexOptimizer.h, строка 89 · prototype

```
void Chaos::Private::FConvexOptimizer::BuildSingleConvex(const Chaos::FImplicitObjectUnionPtr & UnionGeometry,const FShapesArray & UnionShapes,const TBitArray<> & bOptimizeConvexes)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395937)

Комментарий исходника

```
Build a single convex
```

<a id="sym-1404121"></a>

## Chaos::Private::FConvexOptimizer::BuildMultipleConvex

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexOptimizer.h, строка 92 · prototype

```
void Chaos::Private::FConvexOptimizer::BuildMultipleConvex(const Chaos::FImplicitObjectUnionPtr & UnionGeometry,const FShapesArray & UnionShapes,const bool bEnableMerging,const TBitArray<> & bOptimizeConvexes)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395942)

Комментарий исходника

```
Build several convexes
```

<a id="sym-1404122"></a>

## Chaos::Private::FConvexOptimizer::BuildConvexShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexOptimizer.h, строка 95 · prototype

```
void Chaos::Private::FConvexOptimizer::BuildConvexShapes(const FShapesArray & UnionShapes)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395931)

Комментарий исходника

```
Build the simplified shapes
```

<a id="sym-1404123"></a>

## Chaos::Private::VisitCollisionObjects

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexOptimizer.h, строка 120 · prototype

```
void Chaos::Private::VisitCollisionObjects(const FConvexOptimizer * ConvexOptimizer,const FImplicitObject * ImplicitObject,const FImplicitHierarchyVisitor & VisitorFunc)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395944)

Комментарий исходника

```
Visit all the collision objects if they exist / otherwise forward it to the RootHierarchy
```

<a id="sym-1404124"></a>

## Chaos::Private::VisitOverlappingObjects

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexOptimizer.h, строка 123 · prototype

```
void Chaos::Private::VisitOverlappingObjects(const FConvexOptimizer * ConvexOptimizer,const FImplicitObject * ImplicitObject,const FAABB3 & LocalBounds,const FImplicitHierarchyVisitor & VisitorFunc)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395945)

Комментарий исходника

```
Visit all the overlapping objects if they exist / otherwise forward it to the RootHierarchy
```

<a id="sym-1404125"></a>

## Chaos::FConvexStructureData::DataL

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 36 · function

```
const FConvexStructureDataLarge & Chaos::FConvexStructureData::DataL() const
```

Границы Ctags · строки 36–36

```
36 Вызывает checkSlow(IndexType == EIndexType::Large)
36 Возвращает *Data.DataL
```

<a id="sym-1404126"></a>

## Chaos::FConvexStructureData::DataM

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 37 · function

```
const FConvexStructureDataMedium & Chaos::FConvexStructureData::DataM() const
```

Границы Ctags · строки 37–37

```
37 Вызывает checkSlow(IndexType == EIndexType::Medium)
37 Возвращает *Data.DataM
```

<a id="sym-1404127"></a>

## Chaos::FConvexStructureData::DataS

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 38 · function

```
const FConvexStructureDataSmall & Chaos::FConvexStructureData::DataS() const
```

Границы Ctags · строки 38–38

```
38 Вызывает checkSlow(IndexType == EIndexType::Small)
38 Возвращает *Data.DataS
```

<a id="sym-1404128"></a>

## Chaos::FConvexStructureData::DataL

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 41 · function

```
FConvexStructureDataLarge & Chaos::FConvexStructureData::DataL()
```

Границы Ctags · строки 41–41

```
41 Вызывает checkSlow(IndexType == EIndexType::Large)
41 Возвращает *Data.DataL
```

<a id="sym-1404129"></a>

## Chaos::FConvexStructureData::DataM

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 42 · function

```
FConvexStructureDataMedium & Chaos::FConvexStructureData::DataM()
```

Границы Ctags · строки 42–42

```
42 Вызывает checkSlow(IndexType == EIndexType::Medium)
42 Возвращает *Data.DataM
```

<a id="sym-1404130"></a>

## Chaos::FConvexStructureData::DataS

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 43 · function

```
FConvexStructureDataSmall & Chaos::FConvexStructureData::DataS()
```

Границы Ctags · строки 43–43

```
43 Вызывает checkSlow(IndexType == EIndexType::Small)
43 Возвращает *Data.DataS
```

<a id="sym-1404131"></a>

## Chaos::FConvexStructureData::ConstDataOp

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 56 · function

```
auto Chaos::FConvexStructureData::ConstDataOp(const T_OP & Op,const T_EMPTYOP & EmptyOp) const
```

AST · строки 56–68

```
58 Выбор ветви — switch (IndexType)
60   Ветка EIndexType::Small
61     Возвращает Op(DataS())
62   Ветка EIndexType::Medium
63     Возвращает Op(DataM())
64   Ветка EIndexType::Large
65     Возвращает Op(DataL())
67 Возвращает EmptyOp()
```

<a id="sym-1404132"></a>

## Chaos::FConvexStructureData::NonConstDataOp

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 84 · function

```
auto Chaos::FConvexStructureData::NonConstDataOp(const T_OP & Op,const T_EMPTYOP & EmptyOp)
```

AST · строки 84–96

```
86 Выбор ветви — switch (IndexType)
88   Ветка EIndexType::Small
89     Возвращает Op(DataS())
90   Ветка EIndexType::Medium
91     Возвращает Op(DataM())
92   Ветка EIndexType::Large
93     Возвращает Op(DataL())
95 Возвращает EmptyOp()
```

<a id="sym-1404133"></a>

## Chaos::FConvexStructureData::FConvexStructureData

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 100 · function

```
Chaos::FConvexStructureData::FConvexStructureData()
```

AST · строки 100–104

```
101 Инициализирует — : Data{ nullptr } , IndexType(EIndexType::None)
103 Пустое тело функции.
```

<a id="sym-1404134"></a>

## Chaos::FConvexStructureData::FConvexStructureData

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 106 · prototype

```
Chaos::FConvexStructureData::FConvexStructureData(const FConvexStructureData & Other)
```

Явное объявление · строки 106–106

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1404135"></a>

## Chaos::FConvexStructureData::FConvexStructureData

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 108 · function

```
Chaos::FConvexStructureData::FConvexStructureData(FConvexStructureData && Other)
```

AST · строки 108–111

```
110 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1404136"></a>

## Chaos::FConvexStructureData::~FConvexStructureData

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 113 · function

```
Chaos::FConvexStructureData::~FConvexStructureData()
```

Передаёт управление DestroyDataContainer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает DestroyDataContainer()
```

<a id="sym-1404137"></a>

## Chaos::FConvexStructureData::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 118 · prototype

```
FConvexStructureData & Chaos::FConvexStructureData::operator =(const FConvexStructureData & Other)
```

Явное объявление · строки 118–118

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1404138"></a>

## Chaos::FConvexStructureData::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 120 · function

```
FConvexStructureData & Chaos::FConvexStructureData::operator =(FConvexStructureData && Other)
```

Границы Ctags · строки 120–129

```
122 Записывает в Data.Ptr значение Other.Data.Ptr
123 Записывает в IndexType значение Other.IndexType
125 Записывает в Other.Data.Ptr значение nullptr
126 Записывает в Other.IndexType значение EIndexType::None
128 Возвращает *this
```

<a id="sym-1404139"></a>

## Chaos::FConvexStructureData::CopyFrom

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 131 · function

```
void Chaos::FConvexStructureData::CopyFrom(const FConvexStructureData & Other)
```

AST · строки 131–155

```
133 Вызывает DestroyDataContainer()
135 Вызывает check(Data.Ptr == nullptr)
136 Вызывает check(IndexType == EIndexType::None)
138 Если (Other.IndexType == EIndexType::Large)
140   Вызывает check(Other.Data.DataL)
141   Записывает в Data.DataL значение new FConvexStructureDataLarge(*Other.Data.DataL)
143 Иначе
143   Если (Other.IndexType == EIndexType::Medium)
145     Вызывает check(Other.Data.DataM)
146     Записывает в Data.DataM значение new FConvexStructureDataMedium(*Other.Data.DataM)
148   Иначе
148     Если (Other.IndexType == EIndexType::Small)
150       Вызывает check(Other.Data.DataS)
151       Записывает в Data.DataS значение new FConvexStructureDataSmall(*Other.Data.DataS)
154 Записывает в IndexType значение Other.IndexType
```

<a id="sym-1404140"></a>

## Chaos::FConvexStructureData::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 157 · function

```
bool Chaos::FConvexStructureData::IsValid() const
```

AST · строки 157–160

```
159 Возвращает (Data.Ptr != nullptr)
```

<a id="sym-1404141"></a>

## Chaos::FConvexStructureData::GetIndexType

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 162 · function

```
EIndexType Chaos::FConvexStructureData::GetIndexType() const
```

AST · строки 162–165

```
164 Возвращает IndexType
```

<a id="sym-1404142"></a>

## Chaos::FConvexStructureData::FindVertexPlanes

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 167 · function

```
int32 Chaos::FConvexStructureData::FindVertexPlanes(int32 VertexIndex,int32 * VertexPlanes,int32 MaxVertexPlanes) const
```

AST · строки 167–172

```
169 Возвращает ConstDataOp( [VertexIndex, VertexPlanes, MaxVertexPlanes](const auto& ConcreteData) { return ConcreteData.FindVertexPlanes(VertexIndex, VertexPlanes, MaxVertexPlanes); }, []() { return 0; })
```

<a id="sym-1404143"></a>

## Chaos::FConvexStructureData::FindVertexPlanes::__anon428c2f110102

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 170 · function

```
Chaos::FConvexStructureData::FindVertexPlanes::__anon428c2f110102(const auto& ConcreteData)
```

Лямбда AST · строки 170–170

```
170 Захват лямбды — [VertexIndex, VertexPlanes, MaxVertexPlanes]
170 Возвращает ConcreteData.FindVertexPlanes(VertexIndex, VertexPlanes, MaxVertexPlanes)
```

<a id="sym-1404144"></a>

## Chaos::FConvexStructureData::FindVertexPlanes::__anon428c2f110202

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 171 · function

```
Chaos::FConvexStructureData::FindVertexPlanes::__anon428c2f110202()
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — []
171 Возвращает 0
```

<a id="sym-1404145"></a>

## Chaos::FConvexStructureData::GetVertexPlanes3

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 174 · function

```
int32 Chaos::FConvexStructureData::GetVertexPlanes3(int32 VertexIndex,int32 & PlaneIndex0,int32 & PlaneIndex1,int32 & PlaneIndex2) const
```

AST · строки 174–186

```
176 Выбор ветви — switch (IndexType)
178   Ветка EIndexType::Small
179     Возвращает DataS().GetVertexPlanes3(VertexIndex, PlaneIndex0, PlaneIndex1, PlaneIndex2)
180   Ветка EIndexType::Medium
181     Возвращает DataM().GetVertexPlanes3(VertexIndex, PlaneIndex0, PlaneIndex1, PlaneIndex2)
182   Ветка EIndexType::Large
183     Возвращает DataL().GetVertexPlanes3(VertexIndex, PlaneIndex0, PlaneIndex1, PlaneIndex2)
185 Возвращает 0
```

<a id="sym-1404146"></a>

## Chaos::FConvexStructureData::NumPlaneVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 189 · function

```
int32 Chaos::FConvexStructureData::NumPlaneVertices(int32 PlaneIndex) const
```

AST · строки 189–194

```
191 Возвращает ConstDataOp( [PlaneIndex](const auto& ConcreteData) { return ConcreteData.NumPlaneVertices(PlaneIndex); }, []() { return 0; })
```

<a id="sym-1404147"></a>

## Chaos::FConvexStructureData::NumPlaneVertices::__anon428c2f110302

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 192 · function

```
Chaos::FConvexStructureData::NumPlaneVertices::__anon428c2f110302(const auto& ConcreteData)
```

Лямбда AST · строки 192–192

```
192 Захват лямбды — [PlaneIndex]
192 Возвращает ConcreteData.NumPlaneVertices(PlaneIndex)
```

<a id="sym-1404148"></a>

## Chaos::FConvexStructureData::NumPlaneVertices::__anon428c2f110402

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 193 · function

```
Chaos::FConvexStructureData::NumPlaneVertices::__anon428c2f110402()
```

Лямбда AST · строки 193–193

```
193 Захват лямбды — []
193 Возвращает 0
```

<a id="sym-1404149"></a>

## Chaos::FConvexStructureData::GetPlaneVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 197 · function

```
int32 Chaos::FConvexStructureData::GetPlaneVertex(int32 PlaneIndex,int32 PlaneVertexIndex) const
```

AST · строки 197–203

```
199 Вызывает checkSlow(IsValid())
200 Возвращает ConstDataOp( [PlaneIndex, PlaneVertexIndex](const auto& ConcreteData) { return ConcreteData.GetPlaneVertex(PlaneIndex, PlaneVertexIndex); }, []() { return (int32)INDEX_NONE; })
```

<a id="sym-1404150"></a>

## Chaos::FConvexStructureData::GetPlaneVertex::__anon428c2f110502

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 201 · function

```
Chaos::FConvexStructureData::GetPlaneVertex::__anon428c2f110502(const auto& ConcreteData)
```

Лямбда AST · строки 201–201

```
201 Захват лямбды — [PlaneIndex, PlaneVertexIndex]
201 Возвращает ConcreteData.GetPlaneVertex(PlaneIndex, PlaneVertexIndex)
```

<a id="sym-1404151"></a>

## Chaos::FConvexStructureData::GetPlaneVertex::__anon428c2f110602

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 202 · function

```
Chaos::FConvexStructureData::GetPlaneVertex::__anon428c2f110602()
```

Лямбда AST · строки 202–202

```
202 Захват лямбды — []
202 Возвращает (int32)INDEX_NONE
```

<a id="sym-1404152"></a>

## Chaos::FConvexStructureData::NumHalfEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 206 · function

```
int32 Chaos::FConvexStructureData::NumHalfEdges() const
```

AST · строки 206–211

```
208 Возвращает ConstDataOp( [](const auto& ConcreteData) { return ConcreteData.NumHalfEdges(); }, []() { return 0; })
```

<a id="sym-1404153"></a>

## Chaos::FConvexStructureData::NumHalfEdges::__anon428c2f110702

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 209 · function

```
Chaos::FConvexStructureData::NumHalfEdges::__anon428c2f110702(const auto& ConcreteData)
```

Лямбда AST · строки 209–209

```
209 Захват лямбды — []
209 Возвращает ConcreteData.NumHalfEdges()
```

<a id="sym-1404154"></a>

## Chaos::FConvexStructureData::NumHalfEdges::__anon428c2f110802

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 210 · function

```
Chaos::FConvexStructureData::NumHalfEdges::__anon428c2f110802()
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — []
210 Возвращает 0
```

<a id="sym-1404155"></a>

## Chaos::FConvexStructureData::NumEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 213 · function

```
int32 Chaos::FConvexStructureData::NumEdges() const
```

AST · строки 213–218

```
215 Возвращает ConstDataOp( [](const auto& ConcreteData) { return ConcreteData.NumEdges(); }, []() { return 0; })
```

<a id="sym-1404156"></a>

## Chaos::FConvexStructureData::NumEdges::__anon428c2f110902

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 216 · function

```
Chaos::FConvexStructureData::NumEdges::__anon428c2f110902(const auto& ConcreteData)
```

Лямбда AST · строки 216–216

```
216 Захват лямбды — []
216 Возвращает ConcreteData.NumEdges()
```

<a id="sym-1404157"></a>

## Chaos::FConvexStructureData::NumEdges::__anon428c2f110a02

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 217 · function

```
Chaos::FConvexStructureData::NumEdges::__anon428c2f110a02()
```

Лямбда AST · строки 217–217

```
217 Захват лямбды — []
217 Возвращает 0
```

<a id="sym-1404158"></a>

## Chaos::FConvexStructureData::GetEdgeVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 220 · function

```
int32 Chaos::FConvexStructureData::GetEdgeVertex(int32 EdgeIndex,int32 EdgeVertexIndex) const
```

AST · строки 220–228

```
222 Возвращает ConstDataOp( [EdgeIndex, EdgeVertexIndex](const auto& ConcreteData) { return ConcreteData.GetEdgeVertex(EdgeIndex, EdgeVertexIndex); }, []() { return (int32)INDEX_NONE; })
```

<a id="sym-1404159"></a>

## Chaos::FConvexStructureData::GetEdgeVertex::__anon428c2f110b02

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 224 · function

```
Chaos::FConvexStructureData::GetEdgeVertex::__anon428c2f110b02(const auto& ConcreteData)
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — [EdgeIndex, EdgeVertexIndex]
225 Возвращает ConcreteData.GetEdgeVertex(EdgeIndex, EdgeVertexIndex)
```

<a id="sym-1404160"></a>

## Chaos::FConvexStructureData::GetEdgeVertex::__anon428c2f110c02

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 227 · function

```
Chaos::FConvexStructureData::GetEdgeVertex::__anon428c2f110c02()
```

Лямбда AST · строки 227–227

```
227 Захват лямбды — []
227 Возвращает (int32)INDEX_NONE
```

<a id="sym-1404161"></a>

## Chaos::FConvexStructureData::GetEdgePlane

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 230 · function

```
int32 Chaos::FConvexStructureData::GetEdgePlane(int32 EdgeIndex,int32 EdgePlaneIndex) const
```

AST · строки 230–238

```
232 Возвращает ConstDataOp( [EdgeIndex, EdgePlaneIndex](const auto& ConcreteData) { return ConcreteData.GetEdgePlane(EdgeIndex, EdgePlaneIndex); }, []() { return (int32)INDEX_NONE; })
```

<a id="sym-1404162"></a>

## Chaos::FConvexStructureData::GetEdgePlane::__anon428c2f110d02

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 234 · function

```
Chaos::FConvexStructureData::GetEdgePlane::__anon428c2f110d02(const auto& ConcreteData)
```

Лямбда AST · строки 234–236

```
233 Захват лямбды — [EdgeIndex, EdgePlaneIndex]
235 Возвращает ConcreteData.GetEdgePlane(EdgeIndex, EdgePlaneIndex)
```

<a id="sym-1404163"></a>

## Chaos::FConvexStructureData::GetEdgePlane::__anon428c2f110e02

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 237 · function

```
Chaos::FConvexStructureData::GetEdgePlane::__anon428c2f110e02()
```

Лямбда AST · строки 237–237

```
237 Захват лямбды — []
237 Возвращает (int32)INDEX_NONE
```

<a id="sym-1404164"></a>

## Chaos::FConvexStructureData::GetPlaneHalfEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 240 · function

```
int32 Chaos::FConvexStructureData::GetPlaneHalfEdge(int32 PlaneIndex,int32 FaceVertexIndex) const
```

AST · строки 240–248

```
242 Возвращает ConstDataOp( [PlaneIndex, FaceVertexIndex](const auto& ConcreteData) { return ConcreteData.GetPlaneHalfEdge(PlaneIndex, FaceVertexIndex); }, []() { return (int32)INDEX_NONE; })
```

<a id="sym-1404165"></a>

## Chaos::FConvexStructureData::GetPlaneHalfEdge::__anon428c2f110f02

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 244 · function

```
Chaos::FConvexStructureData::GetPlaneHalfEdge::__anon428c2f110f02(const auto& ConcreteData)
```

Лямбда AST · строки 244–246

```
243 Захват лямбды — [PlaneIndex, FaceVertexIndex]
245 Возвращает ConcreteData.GetPlaneHalfEdge(PlaneIndex, FaceVertexIndex)
```

<a id="sym-1404166"></a>

## Chaos::FConvexStructureData::GetPlaneHalfEdge::__anon428c2f111002

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 247 · function

```
Chaos::FConvexStructureData::GetPlaneHalfEdge::__anon428c2f111002()
```

Лямбда AST · строки 247–247

```
247 Захват лямбды — []
247 Возвращает (int32)INDEX_NONE
```

<a id="sym-1404167"></a>

## Chaos::FConvexStructureData::GetHalfEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 250 · function

```
void Chaos::FConvexStructureData::GetHalfEdges(int32 EdgeIndex,int32 & OutEdgeIndex0,int32 & OutEdgeIndex1) const
```

AST · строки 250–265

```
252 Возвращает ConstDataOp( [EdgeIndex, &OutEdgeIndex0, &OutEdgeIndex1](const auto& ConcreteData) { OutEdgeIndex0 = ConcreteData.GetHalfEdgeIndex(EdgeIndex); OutEdgeIndex1 = ConcreteData.GetTwinHalfEdge(OutEdgeIndex0); return; }, [&OutEdgeIndex0, &OutEdgeIndex1]() { OutEdgeIndex0 = INDEX_NONE; OutEdgeIndex1 = INDEX_NONE; return; })
```

<a id="sym-1404168"></a>

## Chaos::FConvexStructureData::GetHalfEdges::__anon428c2f111102

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 254 · function

```
Chaos::FConvexStructureData::GetHalfEdges::__anon428c2f111102(const auto& ConcreteData)
```

Лямбда AST · строки 254–258

```
253 Захват лямбды — [EdgeIndex, &OutEdgeIndex0, &OutEdgeIndex1]
255 Записывает в OutEdgeIndex0 значение ConcreteData.GetHalfEdgeIndex(EdgeIndex)
256 Записывает в OutEdgeIndex1 значение ConcreteData.GetTwinHalfEdge(OutEdgeIndex0)
257 Завершает вызов без значения
```

<a id="sym-1404169"></a>

## Chaos::FConvexStructureData::GetHalfEdges::__anon428c2f111202

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 260 · function

```
Chaos::FConvexStructureData::GetHalfEdges::__anon428c2f111202()
```

Лямбда AST · строки 260–264

```
259 Захват лямбды — [&OutEdgeIndex0, &OutEdgeIndex1]
261 Записывает в OutEdgeIndex0 значение INDEX_NONE
262 Записывает в OutEdgeIndex1 значение INDEX_NONE
263 Завершает вызов без значения
```

<a id="sym-1404170"></a>

## Chaos::FConvexStructureData::SetPlaneVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 268 · function

```
bool Chaos::FConvexStructureData::SetPlaneVertices(const TArray<TArray<int32>> & InPlaneVertices,int32 NumVerts,const bool bRegularDatas=false)
```

AST · строки 268–278

```
270 Объявляет — const EIndexType NewIndexType = GetRequiredIndexType(InPlaneVertices, NumVerts);
271 Вызывает CreateDataContainer(NewIndexType)
273 Возвращает NonConstDataOp( [InPlaneVertices, NumVerts, bRegularDatas](auto& ConcreteData) { return bRegularDatas ? ConcreteData.BuildRegularDatas(InPlaneVertices, NumVerts) : ConcreteData.SetPlaneVertices(InPlaneVertices, NumVerts); }, []() { return true; })
```

<a id="sym-1404171"></a>

## Chaos::FConvexStructureData::SetPlaneVertices::__anon428c2f111302

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 274 · function

```
Chaos::FConvexStructureData::SetPlaneVertices::__anon428c2f111302(auto& ConcreteData)
```

Лямбда AST · строки 274–276

```
274 Захват лямбды — [InPlaneVertices, NumVerts, bRegularDatas]
275 Возвращает bRegularDatas ? ConcreteData.BuildRegularDatas(InPlaneVertices, NumVerts) : ConcreteData.SetPlaneVertices(InPlaneVertices, NumVerts)
```

<a id="sym-1404172"></a>

## Chaos::FConvexStructureData::SetPlaneVertices::__anon428c2f111402

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 277 · function

```
Chaos::FConvexStructureData::SetPlaneVertices::__anon428c2f111402()
```

Лямбда AST · строки 277–277

```
277 Захват лямбды — []
277 Возвращает true
```

<a id="sym-1404173"></a>

## Chaos::FConvexStructureData::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 280 · function

```
void Chaos::FConvexStructureData::Serialize(FArchive & Ar)
```

AST · строки 280–310

```
282 Вызывает Ar.UsingCustomVersion(FPhysicsObjectVersion::GUID)
283 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
285 Объявляет — const bool bUseHalfEdgeStructureData = Ar.CustomVer(FPhysicsObjectVersion::GUID) >= FPhysicsObjectVersion::ChaosConvexUsesHalfEdges;
288 Если (Ar.IsLoading() && !bUseHalfEdgeStructureData)
290   Вызывает LoadLegacyData(Ar)
291   Завершает вызов без значения
294 Если (Ar.IsLoading())
297   Объявляет — EIndexType NewIndexType;
298   Операция — Ar << NewIndexType
299   Вызывает CreateDataContainer(NewIndexType)
301 Иначе
303   Операция — Ar << IndexType
307 Вызывает NonConstDataOp( [&Ar](auto& ConcreteData) { Ar << ConcreteData; }, []() {})
```

<a id="sym-1404174"></a>

## Chaos::FConvexStructureData::Serialize::__anon428c2f111502

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 308 · function

```
Chaos::FConvexStructureData::Serialize::__anon428c2f111502(auto& ConcreteData)
```

Лямбда AST · строки 308–308

```
308 Захват лямбды — [&Ar]
308 Операция — Ar << ConcreteData
```

<a id="sym-1404175"></a>

## Chaos::FConvexStructureData::Serialize::__anon428c2f111602

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 309 · function

```
Chaos::FConvexStructureData::Serialize::__anon428c2f111602()
```

Лямбда AST · строки 309–309

```
309 Захват лямбды — []
309 Пустое тело функции.
```

<a id="sym-1404176"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 312 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,FConvexStructureData & Value)
```

Границы Ctags · строки 312–316

```
314 Вызывает Value.Serialize(Ar)
315 Возвращает Ar
```

<a id="sym-1404177"></a>

## Chaos::FConvexStructureData::FISPCDataVerifier::OffsetOfData

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 324 · function

```
int32 Chaos::FConvexStructureData::FISPCDataVerifier::OffsetOfData()
```

Возвращает результат offsetof с аргументами FConvexStructureData, Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–324

```
324 Возвращает offsetof(FConvexStructureData, Data)
```

<a id="sym-1404178"></a>

## Chaos::FConvexStructureData::FISPCDataVerifier::SizeOfData

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 325 · function

```
int32 Chaos::FConvexStructureData::FISPCDataVerifier::SizeOfData()
```

Возвращает результат sizeof с аргументами FConvexStructureData::Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–325

```
325 Возвращает sizeof(FConvexStructureData::Data)
```

<a id="sym-1404179"></a>

## Chaos::FConvexStructureData::FISPCDataVerifier::OffsetOfIndexType

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 326 · function

```
int32 Chaos::FConvexStructureData::FISPCDataVerifier::OffsetOfIndexType()
```

Возвращает результат offsetof с аргументами FConvexStructureData, IndexType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–326

```
326 Возвращает offsetof(FConvexStructureData, IndexType)
```

<a id="sym-1404180"></a>

## Chaos::FConvexStructureData::FISPCDataVerifier::SizeOfIndexType

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 327 · function

```
int32 Chaos::FConvexStructureData::FISPCDataVerifier::SizeOfIndexType()
```

Возвращает результат sizeof с аргументами FConvexStructureData::IndexType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–327

```
327 Возвращает sizeof(FConvexStructureData::IndexType)
```

<a id="sym-1404181"></a>

## Chaos::FConvexStructureData::LoadLegacyData

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 335 · function

```
void Chaos::FConvexStructureData::LoadLegacyData(FArchive & Ar)
```

AST · строки 335–343

```
337 Объявляет — TArray<TArray<int32>> OldPlaneVertices;
338 Объявляет — int32 OldNumVertices = 0;
340 Вызывает Legacy::FLegacyConvexStructureDataLoader::Load(Ar, OldPlaneVertices, OldNumVertices)
342 Вызывает SetPlaneVertices(OldPlaneVertices, OldNumVertices)
```

<a id="sym-1404182"></a>

## Chaos::FConvexStructureData::GetRequiredIndexType

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 346 · function

```
EIndexType Chaos::FConvexStructureData::GetRequiredIndexType(const TArray<TArray<int32>> & InPlaneVertices,int32 NumVerts)
```

AST · строки 346–360

```
348 Если (FConvexStructureDataSmall::CanMake(InPlaneVertices, NumVerts))
350   Возвращает EIndexType::Small
352 Иначе
352   Если (FConvexStructureDataMedium::CanMake(InPlaneVertices, NumVerts))
354     Возвращает EIndexType::Medium
356   Иначе
358     Возвращает EIndexType::Large
```

<a id="sym-1404183"></a>

## Chaos::FConvexStructureData::CreateDataContainer

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 363 · function

```
void Chaos::FConvexStructureData::CreateDataContainer(EIndexType InIndexType)
```

AST · строки 363–384

```
365 Вызывает DestroyDataContainer()
367 Вызывает check(Data.Ptr == nullptr)
368 Вызывает check(IndexType == EIndexType::None)
370 Если (InIndexType == EIndexType::Large)
372   Записывает в Data.DataL значение new FConvexStructureDataLarge()
374 Иначе
374   Если (InIndexType == EIndexType::Medium)
376     Записывает в Data.DataM значение new FConvexStructureDataMedium()
378   Иначе
378     Если (InIndexType == EIndexType::Small)
380       Записывает в Data.DataS значение new FConvexStructureDataSmall()
383 Записывает в IndexType значение InIndexType
```

<a id="sym-1404184"></a>

## Chaos::FConvexStructureData::DestroyDataContainer

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 387 · function

```
void Chaos::FConvexStructureData::DestroyDataContainer()
```

AST · строки 387–403

```
389 Если (Data.Ptr != nullptr)
391   Вызывает check(IndexType != EIndexType::None)
393   Вызывает NonConstDataOp( [](auto& ConcreteData) { delete &ConcreteData; }, []() {})
400   Записывает в IndexType значение EIndexType::None
401   Записывает в Data.Ptr значение nullptr
```

<a id="sym-1404185"></a>

## Chaos::FConvexStructureData::DestroyDataContainer::__anon428c2f111702

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 395 · function

```
Chaos::FConvexStructureData::DestroyDataContainer::__anon428c2f111702(auto& ConcreteData)
```

Лямбда AST · строки 395–397

```
394 Захват лямбды — []
396 Операция — delete &ConcreteData
```

<a id="sym-1404186"></a>

## Chaos::FConvexStructureData::DestroyDataContainer::__anon428c2f111802

Source/Runtime/Experimental/Chaos/Public/Chaos/ConvexStructureData.h, строка 398 · function

```
Chaos::FConvexStructureData::DestroyDataContainer::__anon428c2f111802()
```

Лямбда AST · строки 398–398

```
398 Захват лямбды — []
398 Пустое тело функции.
```

<a id="sym-1404187"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/Curve.h, строка 15 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,FCurveKey & Key)
```

Границы Ctags · строки 15–20

```
17 Операция — Ar << Key.Time
18 Операция — Ar << Key.Value
19 Возвращает Ar
```

<a id="sym-1404188"></a>

## Chaos::FLinearCurve::FLinearCurve

Source/Runtime/Experimental/Chaos/Public/Chaos/Curve.h, строка 28 · prototype

```
Chaos::FLinearCurve::FLinearCurve()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1404189"></a>

## Chaos::FLinearCurve::FLinearCurve

Source/Runtime/Experimental/Chaos/Public/Chaos/Curve.h, строка 30 · function

```
Chaos::FLinearCurve::FLinearCurve(std::initializer_list<FCurveKey> InKeys)
```

AST · строки 30–32

```
31 Инициализирует — : Keys(InKeys)
32 Пустое тело функции.
```

<a id="sym-1404190"></a>

## Chaos::FLinearCurve::GetNumKeys

Source/Runtime/Experimental/Chaos/Public/Chaos/Curve.h, строка 34 · function

```
int32 Chaos::FLinearCurve::GetNumKeys() const
```

Возвращает результат Keys.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает Keys.Num()
```

<a id="sym-1404191"></a>

## Chaos::FLinearCurve::Eval

Source/Runtime/Experimental/Chaos/Public/Chaos/Curve.h, строка 37 · function

```
float Chaos::FLinearCurve::Eval(float InTime) const
```

AST · строки 37–69

```
39 Объявляет — const int32 NumKeys = Keys.Num();
40 Если (NumKeys == 0)
42   Возвращает 0.f
45 Если (InTime <= Keys[0].Time)
47   Возвращает Keys[0].Value
50 Если (InTime >= Keys[NumKeys - 1].Time)
52   Возвращает Keys[NumKeys - 1].Value
56 Цикл — for (int32 i = 1; i < NumKeys; ++i)
58   Если (InTime < Keys[i].Time)
60     Объявляет — const FCurveKey& A = Keys[i - 1];
61     Объявляет — const FCurveKey& B = Keys[i];
63     Объявляет — const float Alpha = (InTime - A.Time) / (B.Time - A.Time);
64     Возвращает FMath::Lerp(A.Value, B.Value, Alpha)
68 Возвращает 0.f
```

<a id="sym-1404192"></a>

## Chaos::FLinearCurve::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/Curve.h, строка 71 · function

```
bool Chaos::FLinearCurve::Serialize(FArchive & Ar)
```

AST · строки 71–75

```
73 Операция — Ar << Keys
74 Возвращает true
```

<a id="sym-1404193"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/Curve.h, строка 77 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,FLinearCurve & Curve)
```

Границы Ctags · строки 77–81

```
79 Вызывает Curve.Serialize(Ar)
80 Возвращает Ar
```

<a id="sym-1404194"></a>

## Chaos::FCylinder::FCylinder

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 20 · function

```
Chaos::FCylinder::FCylinder(const FVec3 & x1,const FVec3 & x2,const FReal Radius)
```

AST · строки 20–30

```
21 Инициализирует — : FImplicitObject(EImplicitObject::FiniteConvex, ImplicitObjectType::Cylinder) , MPlane1(x1, (x2 - x1).GetSafeNormal()) // Plane normals point inward , MPlane2(x2, -MPlane1.Normal()) , MHeight((x2 - x1).Size()) , MRadius(Radius) , MLocalBoundingBox(x1, x1)
28 Вызывает MLocalBoundingBox.GrowToInclude(x2)
29 Записывает в MLocalBoundingBox значение FAABB3(MLocalBoundingBox.Min() - FVec3(MRadius), MLocalBoundingBox.Max() + FVec3(MRadius))
```

<a id="sym-1404195"></a>

## Chaos::FCylinder::FCylinder

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 31 · function

```
Chaos::FCylinder::FCylinder(const FCylinder & Other)
```

AST · строки 31–39

```
32 Инициализирует — : FImplicitObject(EImplicitObject::FiniteConvex, ImplicitObjectType::Cylinder) , MPlane1(Other.MPlane1) , MPlane2(Other.MPlane2) , MHeight(Other.MHeight) , MRadius(Other.MRadius) , MLocalBoundingBox(Other.MLocalBoundingBox)
38 Пустое тело функции.
```

<a id="sym-1404196"></a>

## Chaos::FCylinder::FCylinder

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 40 · function

```
Chaos::FCylinder::FCylinder(FCylinder && Other)
```

AST · строки 40–48

```
41 Инициализирует — : FImplicitObject(EImplicitObject::FiniteConvex, ImplicitObjectType::Cylinder) , MPlane1(MoveTemp(Other.MPlane1)) , MPlane2(MoveTemp(Other.MPlane2)) , MHeight(Other.MHeight) , MRadius(Other.MRadius) , MLocalBoundingBox(MoveTemp(Other.MLocalBoundingBox))
47 Пустое тело функции.
```

<a id="sym-1404197"></a>

## Chaos::FCylinder::~FCylinder

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 49 · prototype

```
Chaos::FCylinder::~FCylinder()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1404198"></a>

## Chaos::FCylinder::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 51 · function

```
EImplicitObjectType Chaos::FCylinder::StaticType()
```

AST · строки 51–51

```
51 Возвращает ImplicitObjectType::Cylinder
```

<a id="sym-1404199"></a>

## Chaos::FCylinder::ComputeLocalSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 60 · prototype

```
TArray<FVec3> Chaos::FCylinder::ComputeLocalSamplePoints(const int32 NumPoints,const bool IncludeEndCaps=true) const
```

[Разбор связанной реализации](symbols-1405.md#sym-1404232)

Комментарий исходника

```
Returns sample points centered about the origin.

\p NumPoints specifies how many points to generate.
\p IncludeEndCaps determines whether or not points are generated on the 
   end caps of the cylinder.
```

<a id="sym-1404200"></a>

## Chaos::FCylinder::ComputeLocalSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 70 · function

```
TArray<FVec3> Chaos::FCylinder::ComputeLocalSamplePoints(const FReal PointsPerUnitArea,const bool IncludeEndCaps=true,const int32 MinPoints=0,const int32 MaxPoints=1000) const
```

AST · строки 70–71

```
71 Возвращает ComputeLocalSamplePoints(FMath::Clamp(static_cast<int32>(ceil(PointsPerUnitArea * GetArea(IncludeEndCaps))), MinPoints, MaxPoints), IncludeEndCaps)
```

<a id="sym-1404201"></a>

## Chaos::FCylinder::ComputeSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 80 · prototype

```
TArray<FVec3> Chaos::FCylinder::ComputeSamplePoints(const int32 NumPoints,const bool IncludeEndCaps=true) const
```

[Разбор связанной реализации](symbols-1405.md#sym-1404231)

Комментарий исходника

```
Returns sample points at the current location of the cylinder.

\p NumPoints specifies how many points to generate.
\p IncludeEndCaps determines whether or not points are generated on the 
   end caps of the cylinder.
```

<a id="sym-1404202"></a>

## Chaos::FCylinder::ComputeSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 90 · function

```
TArray<FVec3> Chaos::FCylinder::ComputeSamplePoints(const FReal PointsPerUnitArea,const bool IncludeEndCaps=true,const int32 MinPoints=0,const int32 MaxPoints=1000) const
```

AST · строки 90–91

```
91 Возвращает ComputeSamplePoints(FMath::Clamp(static_cast<int32>(ceil(PointsPerUnitArea * GetArea(IncludeEndCaps))), MinPoints, MaxPoints), IncludeEndCaps)
```

<a id="sym-1404203"></a>

## Chaos::FCylinder::PhiWithNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 104 · function

```
FReal Chaos::FCylinder::PhiWithNormal(const FVec3 & x,FVec3 & Normal) const
```

AST · строки 104–158

```
106 Объявляет — FVec3 Normal1, Normal2;
107 Объявляет — const FReal Distance1 = MPlane1.PhiWithNormal(x, Normal1);
108 Если (Distance1 < 0)
110   Вызывает check(MPlane2.PhiWithNormal(x, Normal2) > 0)
111   Объявляет — const FVec3 v = x - FVec3(Normal1 * Distance1 + MPlane1.X());
112   Если (v.Size() > MRadius)
114     Объявляет — const FVec3 Corner = v.GetSafeNormal() * MRadius + MPlane1.X();
115     Записывает в Normal значение x - Corner
116     Возвращает Normal.SafeNormalize()
118   Иначе
120     Записывает в Normal значение -Normal1
121     Возвращает -Distance1
124 Объявляет — const FReal Distance2 = MPlane2.PhiWithNormal(x, Normal2);
125 Если (Distance2 < 0)
127   Вызывает check(MPlane1.PhiWithNormal(x, Normal1) > 0)
128   Объявляет — const FVec3 v = x - FVec3(Normal2 * Distance2 + MPlane2.X());
129   Если (v.Size() > MRadius)
131     Объявляет — const FVec3 Corner = v.GetSafeNormal() * MRadius + MPlane2.X();
132     Записывает в Normal значение x - Corner
133     Возвращает Normal.SafeNormalize()
135   Иначе
137     Записывает в Normal значение -Normal2
138     Возвращает -Distance2
142 Вызывает check(FMath::Abs(Distance1 + Distance2 - MHeight) < UE_KINDA_SMALL_NUMBER)
143 Объявляет — const FVec3 SideVector = (x - FVec3(Normal1 * Distance1 + MPlane1.X()));
144 Объявляет — const FReal SideDistance = SideVector.Size() - MRadius;
145 Если (SideDistance < 0)
149   Объявляет — const FReal TopDistance = Distance1 < Distance2 ? Distance1 : Distance2;
150   Если (TopDistance < -SideDistance)
152     Записывает в Normal значение Distance1 < Distance2 ? -Normal1 : -Normal2
153     Возвращает -TopDistance
156 Записывает в Normal значение SideVector.GetSafeNormal()
157 Возвращает SideDistance
```

<a id="sym-1404204"></a>

## Chaos::FCylinder::BoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 160 · function

```
const FAABB3 Chaos::FCylinder::BoundingBox() const
```

AST · строки 160–160

```
160 Возвращает MLocalBoundingBox
```

<a id="sym-1404205"></a>

## Chaos::FCylinder::GetRadius

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 162 · function

```
FReal Chaos::FCylinder::GetRadius() const
```

AST · строки 162–162

```
162 Возвращает MRadius
```

<a id="sym-1404206"></a>

## Chaos::FCylinder::GetHeight

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 163 · function

```
FReal Chaos::FCylinder::GetHeight() const
```

AST · строки 163–163

```
163 Возвращает MHeight
```

<a id="sym-1404207"></a>

## Chaos::FCylinder::GetX1

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 164 · function

```
const FVec3 & Chaos::FCylinder::GetX1() const
```

Возвращает результат MPlane1.X без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 164–164

```
164 Возвращает MPlane1.X()
```

<a id="sym-1404208"></a>

## Chaos::FCylinder::GetX2

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 165 · function

```
const FVec3 & Chaos::FCylinder::GetX2() const
```

Возвращает результат MPlane2.X без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 165–165

```
165 Возвращает MPlane2.X()
```

<a id="sym-1404209"></a>

## Chaos::FCylinder::GetOrigin

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 167 · function

```
const FVec3 & Chaos::FCylinder::GetOrigin() const
```

Возвращает результат MPlane1.X без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 167–167

```
167 Возвращает MPlane1.X()
```

<a id="sym-1404210"></a>

## Chaos::FCylinder::GetInsertion

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 169 · function

```
const FVec3 & Chaos::FCylinder::GetInsertion() const
```

Возвращает результат MPlane2.X без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 169–169

```
169 Возвращает MPlane2.X()
```

<a id="sym-1404211"></a>

## Chaos::FCylinder::GetCenter

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 170 · function

```
FVec3 Chaos::FCylinder::GetCenter() const
```

AST · строки 170–170

```
170 Возвращает (MPlane1.X() + MPlane2.X()) * (FReal)0.5
```

<a id="sym-1404212"></a>

## Chaos::FCylinder::GetCenterOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 172 · function

```
FVec3 Chaos::FCylinder::GetCenterOfMass() const
```

Возвращает результат GetCenter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает GetCenter()
```

<a id="sym-1404213"></a>

## Chaos::FCylinder::GetAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 174 · function

```
FVec3 Chaos::FCylinder::GetAxis() const
```

AST · строки 174–174

```
174 Возвращает (MPlane2.X() - MPlane1.X()).GetSafeNormal()
```

<a id="sym-1404214"></a>

## Chaos::FCylinder::GetArea

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 176 · function

```
FReal Chaos::FCylinder::GetArea(const bool IncludeEndCaps=true) const
```

Возвращает результат GetArea с аргументами MHeight, MRadius, IncludeEndCaps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–176

```
176 Возвращает GetArea(MHeight, MRadius, IncludeEndCaps)
```

<a id="sym-1404215"></a>

## Chaos::FCylinder::GetArea

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 177 · function

```
FReal Chaos::FCylinder::GetArea(const FReal Height,const FReal Radius,const bool IncludeEndCaps)
```

AST · строки 177–183

```
179 Объявляет — static const FReal PI2 = 2. * UE_PI;
180 Возвращает IncludeEndCaps ? PI2 * Radius * (Height + Radius) : PI2 * Radius * Height
```

<a id="sym-1404216"></a>

## Chaos::FCylinder::GetVolume

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 185 · function

```
FReal Chaos::FCylinder::GetVolume() const
```

Возвращает результат GetVolume с аргументами MHeight, MRadius. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает GetVolume(MHeight, MRadius)
```

<a id="sym-1404217"></a>

## Chaos::FCylinder::GetVolume

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 186 · function

```
FReal Chaos::FCylinder::GetVolume(const FReal Height,const FReal Radius)
```

AST · строки 186–186

```
186 Возвращает UE_PI * Radius * Radius * Height
```

<a id="sym-1404218"></a>

## Chaos::FCylinder::GetInertiaTensor

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 188 · function

```
FMatrix33 Chaos::FCylinder::GetInertiaTensor(const FReal Mass) const
```

Возвращает результат GetInertiaTensor с аргументами Mass, MHeight, MRadius. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–188

```
188 Возвращает GetInertiaTensor(Mass, MHeight, MRadius)
```

<a id="sym-1404219"></a>

## Chaos::FCylinder::GetInertiaTensor

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 189 · function

```
FMatrix33 Chaos::FCylinder::GetInertiaTensor(const FReal Mass,const FReal Height,const FReal Radius)
```

AST · строки 189–196

```
192 Объявляет — const FReal RR = Radius * Radius;
193 Объявляет — const FReal Diag12 = static_cast<FReal>(Mass / 12. * (3.*RR + Height*Height));
194 Объявляет — const FReal Diag3 = static_cast<FReal>(Mass / 2. * RR);
195 Возвращает FMatrix33(Diag12, Diag12, Diag3)
```

<a id="sym-1404220"></a>

## Chaos::FCylinder::GetRotationOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 198 · function

```
FRotation3 Chaos::FCylinder::GetRotationOfMass() const
```

AST · строки 198–198

```
198 Возвращает GetRotationOfMass(GetAxis())
```

<a id="sym-1404221"></a>

## Chaos::FCylinder::GetRotationOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 199 · function

```
FRotation3 Chaos::FCylinder::GetRotationOfMass(const FVec3 & Axis)
```

AST · строки 199–204

```
203 Возвращает FRotation3::FromRotatedVector(FVec3(0, 0, 1), Axis)
```

<a id="sym-1404222"></a>

## Chaos::FCylinder::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 206 · function

```
void Chaos::FCylinder::Serialize(FChaosArchive & Ar)
```

AST · строки 206–215

```
208 Объявляет — FChaosArchiveScopedMemory ScopedMemory(Ar, GetTypeName());
209 Вызывает FImplicitObject::SerializeImp(Ar)
210 Операция — Ar << MPlane1
211 Операция — Ar << MPlane2
212 Операция — Ar << MHeight
213 Операция — Ar << MRadius
214 Вызывает TBox<FReal, 3>::SerializeAsAABB(Ar, MLocalBoundingBox)
```

<a id="sym-1404223"></a>

## Chaos::FCylinder::FindClosestIntersectionImp

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 218 · function

```
Pair<FVec3,bool> Chaos::FCylinder::FindClosestIntersectionImp(const FVec3 & StartPoint,const FVec3 & EndPoint,const FReal Thickness) const
```

AST · строки 218–248

```
220 Объявляет — TArray<Pair<FReal, FVec3>> Intersections;
223 Объявляет — FVec3 ProjectedEnd = EndPoint - FVec3::DotProduct(EndPoint - StartPoint, MPlane1.Normal()) * MPlane1.Normal();
224 Объявляет — FVec3 ProjectedCenter = MPlane1.X() - FVec3::DotProduct(MPlane1.X() - StartPoint, MPlane1.Normal()) * MPlane1.Normal();
225 Объявляет — auto ProjectedSphere = FSphere(ProjectedCenter, MRadius);
226 Объявляет — auto InfiniteCylinderIntersection = ProjectedSphere.FindClosestIntersection(StartPoint, ProjectedEnd, Thickness);
227 Если (InfiniteCylinderIntersection.Second)
229   Объявляет — auto UnprojectedIntersection = TPlane<FReal, 3>(InfiniteCylinderIntersection.First, (StartPoint - InfiniteCylinderIntersection.First).GetSafeNormal()).FindClosestIntersection(StartPoint, EndPoint, 0);
230   Вызывает check(UnprojectedIntersection.Second)
231   Вызывает Intersections.Add(MakePair((FReal)(UnprojectedIntersection.First - StartPoint).Size(), UnprojectedIntersection.First))
233 Объявляет — auto Plane1Intersection = MPlane1.FindClosestIntersection(StartPoint, EndPoint, Thickness);
234 Если (Plane1Intersection.Second)
235   Вызывает Intersections.Add(MakePair((FReal)(Plane1Intersection.First - StartPoint).Size(), Plane1Intersection.First))
236 Объявляет — auto Plane2Intersection = MPlane2.FindClosestIntersection(StartPoint, EndPoint, Thickness);
237 Если (Plane2Intersection.Second)
238   Вызывает Intersections.Add(MakePair((FReal)(Plane2Intersection.First - StartPoint).Size(), Plane2Intersection.First))
239 Вызывает Intersections.Sort([](const Pair<FReal, FVec3>& Elem1, const Pair<FReal, FVec3>& Elem2) { return Elem1.First < Elem2.First; })
240 Перебор — for (const auto& Elem : Intersections)
242   Если (SignedDistance(Elem.Second) <= (Thickness + 1e-4))
244     Возвращает MakePair(Elem.Second, true)
247 Возвращает MakePair(FVec3(0), false)
```

<a id="sym-1404224"></a>

## Chaos::FCylinder::FindClosestIntersectionImp::__anon1bed09ed0102

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 239 · function

```
Chaos::FCylinder::FindClosestIntersectionImp::__anon1bed09ed0102(const Pair<FReal, FVec3>& Elem1, const Pair<FReal, FVec3>& Elem2)
```

Лямбда AST · строки 239–239

```
239 Захват лямбды — []
239 Возвращает Elem1.First < Elem2.First
```

<a id="sym-1404225"></a>

## Chaos::FCylinder::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 250 · function

```
uint32 Chaos::FCylinder::GetTypeHash() const
```

AST · строки 250–256

```
252 Объявляет — const uint32 PlaneHashes = HashCombine(MPlane1.GetTypeHash(), MPlane2.GetTypeHash());
253 Объявляет — const uint32 PropertyHash = HashCombine(::GetTypeHash(MHeight), ::GetTypeHash(MRadius));
255 Возвращает HashCombine(PlaneHashes, PropertyHash)
```

<a id="sym-1404226"></a>

## Chaos::FCylinder::FCylinder

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 259 · function

```
Chaos::FCylinder::FCylinder()
```

AST · строки 259–259

```
259 Инициализирует — : FImplicitObject(EImplicitObject::HasBoundingBox, ImplicitObjectType::Cylinder)
259 Пустое тело функции.
```

<a id="sym-1404227"></a>

## Chaos::FCylinderSpecializeSamplingHelper::ComputeSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 270 · function

```
void Chaos::FCylinderSpecializeSamplingHelper::ComputeSamplePoints(TArray<FVec3> & Points,const FCylinder & Cylinder,const int32 NumPoints,const bool IncludeEndCaps=true)
```

AST · строки 270–290

```
272 Если (NumPoints <= 1 || Cylinder.GetRadius() <= UE_KINDA_SMALL_NUMBER)
274   Объявляет — const int32 Offset = Points.Num();
275   Если (Cylinder.GetHeight() <= UE_KINDA_SMALL_NUMBER)
277     Вызывает Points.SetNumUninitialized(Offset + 1)
278     Записывает в Points[Offset] значение Cylinder.GetCenter()
280   Иначе
282     Вызывает Points.SetNumUninitialized(Offset + 3)
283     Записывает в Points[Offset + 0] значение Cylinder.GetOrigin()
284     Записывает в Points[Offset + 1] значение Cylinder.GetCenter()
285     Записывает в Points[Offset + 2] значение Cylinder.GetInsertion()
287   Завершает вызов без значения
289 Вызывает ComputeGoldenSpiralPoints(Points, Cylinder, NumPoints, IncludeEndCaps)
```

<a id="sym-1404228"></a>

## Chaos::FCylinderSpecializeSamplingHelper::ComputeGoldenSpiralPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 292 · function

```
void Chaos::FCylinderSpecializeSamplingHelper::ComputeGoldenSpiralPoints(TArray<FVec3> & Points,const FCylinder & Cylinder,const int32 NumPoints,const bool IncludeEndCaps=true)
```

AST · строки 292–293

```
293 Вызывает ComputeGoldenSpiralPoints(Points, Cylinder.GetOrigin(), Cylinder.GetAxis(), Cylinder.GetRadius(), Cylinder.GetHeight(), NumPoints, IncludeEndCaps)
```

<a id="sym-1404229"></a>

## Chaos::FCylinderSpecializeSamplingHelper::ComputeGoldenSpiralPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 317 · function

```
void Chaos::FCylinderSpecializeSamplingHelper::ComputeGoldenSpiralPoints(TArray<FVec3> & Points,const FVec3 & Origin,const FVec3 & Axis,const FReal Radius,const FReal Height,const int32 NumPoints,const bool IncludeEndCaps=true,int32 SpiralSeed=0)
```

AST · строки 317–345

```
328 Вызывает checkSlow(FMath::Abs(Axis.Size() - 1.0) < UE_KINDA_SMALL_NUMBER)
330 Объявляет — const int32 Offset = Points.Num();
331 Вызывает ComputeGoldenSpiralPointsUnoriented(Points, Radius, Height, NumPoints, IncludeEndCaps, SpiralSeed)
335 Объявляет — const FReal HalfHeight = Height / 2;
336 Объявляет — const FRotation3 Rotation = FRotation3::FromRotatedVector(FVec3(0, 0, 1), Axis);
337 Вызывает checkSlow(((Origin + Axis * Height) - (Rotation.RotateVector(FVec3(0, 0, Height)) + Origin)).Size() < UE_KINDA_SMALL_NUMBER)
338 Цикл — for (int32 i = Offset; i < Points.Num(); i++)
340   Объявляет — FVec3& Point = Points[i];
341   Объявляет — const FVec3 PointNew = Rotation.RotateVector(Point + FVec3(0, 0, HalfHeight)) + Origin;
342   Вызывает checkSlow(FMath::Abs(FCylinder(Origin, Origin + Axis * Height, Radius).SignedDistance(PointNew)) < UE_KINDA_SMALL_NUMBER)
343   Записывает в Point значение PointNew
```

<a id="sym-1404230"></a>

## Chaos::FCylinderSpecializeSamplingHelper::ComputeGoldenSpiralPointsUnoriented

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 368 · function

```
void Chaos::FCylinderSpecializeSamplingHelper::ComputeGoldenSpiralPointsUnoriented(TArray<FVec3> & Points,const FReal Radius,const FReal Height,const int32 NumPoints,const bool IncludeEndCaps=true,int32 SpiralSeed=0)
```

AST · строки 368–460

```
377 Объявляет — int32 NumPointsEndCap;
378 Объявляет — int32 NumPointsCylinder;
379 Если (IncludeEndCaps)
381   Объявляет — const FReal CapArea = UE_PI * Radius * Radius;
382   Объявляет — const FReal CylArea = static_cast<FReal>(2.0 * UE_PI * Radius * Height);
383   Объявляет — const FReal AllArea = CylArea + CapArea * 2;
384   Если (AllArea > UE_KINDA_SMALL_NUMBER)
386     Записывает в NumPointsCylinder значение static_cast<int32>(round(CylArea / AllArea * (FReal)NumPoints))
387     Обновляет NumPointsCylinder операцией += с (NumPoints - NumPointsCylinder) % 2
388     Записывает в NumPointsEndCap значение (NumPoints - NumPointsCylinder) / 2
390   Иначе
392     Записывает в NumPointsCylinder значение 0
393     Записывает в NumPointsEndCap значение (NumPoints - (NumPoints % 2)) / 2
396 Иначе
398   Записывает в NumPointsCylinder значение NumPoints
399   Записывает в NumPointsEndCap значение 0
401 Объявляет — const int32 NumPointsToAdd = NumPointsCylinder + NumPointsEndCap * 2;
402 Вызывает Points.Reserve(Points.Num() + NumPointsToAdd)
404 Объявляет — int32 Offset = Points.Num();
405 Объявляет — const FReal HalfHeight = Height / 2;
406 Объявляет — TArray<FVec2> Points2D;
407 Вызывает Points2D.Reserve(NumPointsEndCap)
408 Если (IncludeEndCaps)
410   Вызывает TSphereSpecializeSamplingHelper<FReal, 2>::ComputeGoldenSpiralPoints( Points2D, FVec2((FReal)0.0), Radius, NumPointsEndCap, SpiralSeed)
412   Записывает в Offset значение Points.AddUninitialized(Points2D.Num())
413   Цикл — for (int32 i = 0; i < Points2D.Num(); i++)
415     Объявляет — const FVec2& Pt = Points2D[i];
416     Вызывает checkSlow(Pt.Size() < Radius + UE_KINDA_SMALL_NUMBER)
417     Записывает в Points[i + Offset] значение FVec3(Pt[0], Pt[1], -HalfHeight)
420   Обновляет SpiralSeed операцией += с Points2D.Num()
423 Записывает в Offset значение Points.AddUninitialized(NumPointsCylinder)
424 Объявляет — static const FReal Increment = static_cast<FReal>(UE_PI * (1.0 + sqrt(5)));
425 Цикл — for (int32 i = 0; i < NumPointsCylinder; i++)
431   Объявляет — const FReal R = Radius;
432   Объявляет — const FReal Theta = Increment * (0.5f + (FReal)i + (FReal)SpiralSeed);
435   Объявляет — const FReal Z = FMath::LerpStable(-HalfHeight, HalfHeight, static_cast<FReal>(i) / (static_cast<FReal>(NumPointsCylinder) - 1));
436   Записывает в Points[i + Offset] значение FVec3( R * FMath::Cos(Theta), R * FMath::Sin(Theta), Z)
442   Вызывает checkSlow(FMath::Abs(FVec2(Points[i + Offset][0], Points[i + Offset][1]).Size() - Radius) < UE_KINDA_SMALL_NUMBER)
445 Обновляет SpiralSeed операцией += с NumPointsCylinder
447 Если (IncludeEndCaps)
449   Вызывает Points2D.Reset()
450   Вызывает TSphereSpecializeSamplingHelper<FReal, 2>::ComputeGoldenSpiralPoints( Points2D, FVec2((FReal)0.0), Radius, NumPointsEndCap, SpiralSeed)
452   Записывает в Offset значение Points.AddUninitialized(Points2D.Num())
453   Цикл — for (int32 i = 0; i < Points2D.Num(); i++)
455     Объявляет — const FVec2& Pt = Points2D[i];
456     Вызывает checkSlow(Pt.Size() < Radius + UE_KINDA_SMALL_NUMBER)
457     Записывает в Points[i + Offset] значение FVec3(Pt[0], Pt[1], HalfHeight)
```

<a id="sym-1404231"></a>

## Chaos::FCylinder::ComputeSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 463 · function

```
TArray<FVec3> Chaos::FCylinder::ComputeSamplePoints(const int32 NumPoints,const bool IncludeEndCaps) const
```

AST · строки 463–468

```
465 Объявляет — TArray<FVec3> Points;
466 Вызывает FCylinderSpecializeSamplingHelper::ComputeSamplePoints(Points, *this, NumPoints, IncludeEndCaps)
467 Возвращает Points
```

<a id="sym-1404232"></a>

## Chaos::FCylinder::ComputeLocalSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Cylinder.h, строка 470 · function

```
TArray<FVec3> Chaos::FCylinder::ComputeLocalSamplePoints(const int32 NumPoints,const bool IncludeEndCaps) const
```

AST · строки 470–477

```
472 Объявляет — TArray<FVec3> Points;
473 Объявляет — const FVec3 Mid = GetCenter();
474 Вызывает FCylinderSpecializeSamplingHelper::ComputeSamplePoints( Points, FCylinder(MPlane1.X() - Mid, MPlane2.X() - Mid, GetRadius()), NumPoints, IncludeEndCaps)
476 Возвращает Points
```

<a id="sym-1404233"></a>

## Chaos::FChaosDDImplicitObject::Draw

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDraw/DebugDrawImplicitObject.h, строка 18 · prototype

```
UE_API void Chaos::FChaosDDImplicitObject::Draw(const FConstImplicitObjectPtr & Implicit,const FRigidTransform3 & Transform,const FColor & Color,float LineThickness,float Duration)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395946)

<a id="sym-1404234"></a>

## Chaos::Private::ChaosDDRenderImplicitObject

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDraw/DebugDrawImplicitObject.h, строка 29 · prototype

```
void Chaos::Private::ChaosDDRenderImplicitObject(ChaosDD::Private::IChaosDDRenderer & Renderer,const FConstImplicitObjectPtr & Implicit,const FRigidTransform3 & Transform,const FColor & Color,float LineThickness,float Duration)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395955)

<a id="sym-1404235"></a>

## Chaos::FChaosDDParticle::DrawShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDraw/DebugDrawParticle.h, строка 18 · prototype

```
UE_API void Chaos::FChaosDDParticle::DrawShapes(const FRigidTransform3 & SpaceTransform,const FGeometryParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395972)

Комментарий исходника

```
Draw a particle's shapes with auto-coloring. SpaceTransform is simulation space to world transform (for RBAN)
```

<a id="sym-1404236"></a>

## Chaos::FChaosDDParticle::DrawShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDraw/DebugDrawParticle.h, строка 23 · prototype

```
UE_API void Chaos::FChaosDDParticle::DrawShapes(const FGeometryParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395973)

Комментарий исходника

```
Draw a particle's shapes with auto-coloring
```

<a id="sym-1404237"></a>

## Chaos::FChaosDDParticle::DrawShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDraw/DebugDrawParticle.h, строка 27 · prototype

```
UE_API void Chaos::FChaosDDParticle::DrawShapes(const FGeometryParticleHandle * Particle,const FColor & Color)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395974)

Комментарий исходника

```
Draw a particle's shapes with manual coloring
```

<a id="sym-1404238"></a>

## Chaos::FChaosDDParticle::DrawOptimizedShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDraw/DebugDrawParticle.h, строка 32 · prototype

```
UE_API bool Chaos::FChaosDDParticle::DrawOptimizedShapes(const FGeometryParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395975)

Комментарий исходника

```
Draw a particle's optimized shapes with auto-coloring if it has any
```

<a id="sym-1404239"></a>

## Chaos::FChaosDDPrimitives::DrawPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDraw/DebugDrawPrimitives.h, строка 33 · prototype

```
UE_API void Chaos::FChaosDDPrimitives::DrawPoint(const FVector3d & Position,const FColor & Color,float PointSize,float Duration)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395977)

<a id="sym-1404240"></a>

## Chaos::FChaosDDPrimitives::DrawLine

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDraw/DebugDrawPrimitives.h, строка 34 · prototype

```
UE_API void Chaos::FChaosDDPrimitives::DrawLine(const FVector3d & A,const FVector3d & B,const FColor & Color,float LineThickness,float Duration)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395979)

<a id="sym-1404241"></a>

## Chaos::FChaosDDPrimitives::DrawArrow

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDraw/DebugDrawPrimitives.h, строка 35 · prototype

```
UE_API void Chaos::FChaosDDPrimitives::DrawArrow(const FVector3d & A,const FVector3d & B,float ArrowSize,const FColor & Color,float LineThickness,float Duration)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395981)

<a id="sym-1404242"></a>

## Chaos::FChaosDDPrimitives::DrawCircle

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDraw/DebugDrawPrimitives.h, строка 36 · prototype

```
UE_API void Chaos::FChaosDDPrimitives::DrawCircle(const FVector3d & Center,const FMatrix & Axes,float Radius,const FColor & Color,float LineThickness,float Duration)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395983)

<a id="sym-1404243"></a>

## Chaos::FChaosDDPrimitives::DrawSphere

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDraw/DebugDrawPrimitives.h, строка 37 · prototype

```
UE_API void Chaos::FChaosDDPrimitives::DrawSphere(const FVector3d & Center,const float Radius,const FColor & Color,float LineThickness,float Duration)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395985)

<a id="sym-1404244"></a>

## Chaos::FChaosDDPrimitives::DrawCapsule

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDraw/DebugDrawPrimitives.h, строка 38 · prototype

```
UE_API void Chaos::FChaosDDPrimitives::DrawCapsule(const FVector3d & Center,const FQuat4d & Rotation,float HalfHeight,float Radius,const FColor & Color,float LineThickness,float Duration)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395987)

<a id="sym-1404245"></a>

## Chaos::FChaosDDPrimitives::DrawBox

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDraw/DebugDrawPrimitives.h, строка 39 · prototype

```
UE_API void Chaos::FChaosDDPrimitives::DrawBox(const FVector3d & Center,const FQuat4d & Rotation,const FVector3d & Size,const FColor & Color,float LineThickness,float Duration)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395989)

<a id="sym-1404246"></a>

## Chaos::FChaosDDPrimitives::DrawTriangle

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDraw/DebugDrawPrimitives.h, строка 40 · prototype

```
UE_API void Chaos::FChaosDDPrimitives::DrawTriangle(const FVector3d & A,const FVector3d & B,const FVector3d & C,const FColor & Color,float LineThickness,float Duration)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395991)

<a id="sym-1404247"></a>

## Chaos::FChaosDDPrimitives::DrawString

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDraw/DebugDrawPrimitives.h, строка 41 · prototype

```
UE_API void Chaos::FChaosDDPrimitives::DrawString(const FVector3d & TextLocation,const FString & Text,const FColor & Color,float FontScale,bool bDrawShadow,float Duration)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395993)

<a id="sym-1404248"></a>

## Chaos::FLatentDrawCommand::FLatentDrawCommand

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawCommand.h, строка 55 · function

```
Chaos::FLatentDrawCommand::FLatentDrawCommand()
```

AST · строки 55–58

```
56 Инициализирует — : TestBaseActor(nullptr)
57 Пустое тело функции.
```

<a id="sym-1404249"></a>

## Chaos::FLatentDrawCommand::DrawPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawCommand.h, строка 60 · function

```
FLatentDrawCommand Chaos::FLatentDrawCommand::DrawPoint(const FVector & Position,const FColor & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 60–71

```
62 Объявляет — FLatentDrawCommand Command;
63 Записывает в Command.LineStart значение Position
64 Записывает в Command.Color значение Color
65 Записывает в Command.bPersistentLines значение bPersistentLines
66 Записывает в Command.LifeTime значение LifeTime
67 Записывает в Command.DepthPriority значение DepthPriority
68 Записывает в Command.Thickness значение Thickness
69 Записывает в Command.Type значение EDrawType::Point
70 Возвращает Command
```

<a id="sym-1404250"></a>

## Chaos::FLatentDrawCommand::DrawLine

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawCommand.h, строка 74 · function

```
FLatentDrawCommand Chaos::FLatentDrawCommand::DrawLine(const FVector & LineStart,const FVector & LineEnd,const FColor & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 74–86

```
76 Объявляет — FLatentDrawCommand Command;
77 Записывает в Command.LineStart значение LineStart
78 Записывает в Command.LineEnd значение LineEnd
79 Записывает в Command.Color значение Color
80 Записывает в Command.bPersistentLines значение bPersistentLines
81 Записывает в Command.LifeTime значение LifeTime
82 Записывает в Command.DepthPriority значение DepthPriority
83 Записывает в Command.Thickness значение Thickness
84 Записывает в Command.Type значение EDrawType::Line
85 Возвращает Command
```

<a id="sym-1404251"></a>

## Chaos::FLatentDrawCommand::DrawDirectionalArrow

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawCommand.h, строка 88 · function

```
FLatentDrawCommand Chaos::FLatentDrawCommand::DrawDirectionalArrow(const FVector & LineStart,FVector const & LineEnd,float ArrowSize,const FColor & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 88–101

```
90 Объявляет — FLatentDrawCommand Command;
91 Записывает в Command.LineStart значение LineStart
92 Записывает в Command.LineEnd значение LineEnd
93 Записывает в Command.ArrowSize значение ArrowSize
94 Записывает в Command.Color значение Color
95 Записывает в Command.bPersistentLines значение bPersistentLines
96 Записывает в Command.LifeTime значение LifeTime
97 Записывает в Command.DepthPriority значение DepthPriority
98 Записывает в Command.Thickness значение Thickness
99 Записывает в Command.Type значение EDrawType::DirectionalArrow
100 Возвращает Command
```

<a id="sym-1404252"></a>

## Chaos::FLatentDrawCommand::DrawDebugSphere

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawCommand.h, строка 103 · function

```
FLatentDrawCommand Chaos::FLatentDrawCommand::DrawDebugSphere(const FVector & Center,FVector::FReal Radius,int32 Segments,const FColor & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 103–116

```
105 Объявляет — FLatentDrawCommand Command;
106 Записывает в Command.LineStart значение Center
107 Записывает в Command.Radius значение Radius
108 Записывает в Command.Color значение Color
109 Записывает в Command.Segments значение Segments
110 Записывает в Command.bPersistentLines значение bPersistentLines
111 Записывает в Command.LifeTime значение LifeTime
112 Записывает в Command.DepthPriority значение DepthPriority
113 Записывает в Command.Thickness значение Thickness
114 Записывает в Command.Type значение EDrawType::Sphere
115 Возвращает Command
```

<a id="sym-1404253"></a>

## Chaos::FLatentDrawCommand::DrawDebugBox

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawCommand.h, строка 118 · function

```
FLatentDrawCommand Chaos::FLatentDrawCommand::DrawDebugBox(const FVector & Center,const FVector & Extent,const FQuat & Rotation,const FColor & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 118–131

```
120 Объявляет — FLatentDrawCommand Command;
121 Записывает в Command.Center значение Center
122 Записывает в Command.Extent значение Extent
123 Записывает в Command.Rotation значение Rotation
124 Записывает в Command.Color значение Color
125 Записывает в Command.bPersistentLines значение bPersistentLines
126 Записывает в Command.LifeTime значение LifeTime
127 Записывает в Command.DepthPriority значение DepthPriority
128 Записывает в Command.Thickness значение Thickness
129 Записывает в Command.Type значение EDrawType::Box
130 Возвращает Command
```

<a id="sym-1404254"></a>

## Chaos::FLatentDrawCommand::DrawDebugString

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawCommand.h, строка 133 · function

```
FLatentDrawCommand Chaos::FLatentDrawCommand::DrawDebugString(const FVector & TextLocation,const FString & Text,class AActor * TestBaseActor,const FColor & Color,float Duration,bool bDrawShadow,float FontScale)
```

AST · строки 133–146

```
135 Объявляет — FLatentDrawCommand Command;
136 Записывает в Command.TextLocation значение TextLocation
137 Записывает в Command.Text значение Text
138 Записывает в Command.TestBaseActor значение TestBaseActor
139 Записывает в Command.Color значение Color
140 Записывает в Command.Duration значение Duration
141 Записывает в Command.LifeTime значение Duration
142 Записывает в Command.bDrawShadow значение bDrawShadow
143 Записывает в Command.FontScale значение FontScale
144 Записывает в Command.Type значение EDrawType::String
145 Возвращает Command
```

<a id="sym-1404255"></a>

## Chaos::FLatentDrawCommand::DrawDebugCircle

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawCommand.h, строка 148 · function

```
FLatentDrawCommand Chaos::FLatentDrawCommand::DrawDebugCircle(const FVector & Center,FReal Radius,int32 Segments,const FColor & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness,const FVector & YAxis,const FVector & ZAxis,bool bDrawAxis)
```

AST · строки 148–164

```
150 Объявляет — FLatentDrawCommand Command;
151 Записывает в Command.Center значение Center
152 Записывает в Command.Radius значение Radius
153 Записывает в Command.Segments значение Segments
154 Записывает в Command.Color значение Color
155 Записывает в Command.bPersistentLines значение bPersistentLines
156 Записывает в Command.LifeTime значение LifeTime
157 Записывает в Command.DepthPriority значение DepthPriority
158 Записывает в Command.Thickness значение Thickness
159 Записывает в Command.YAxis значение YAxis
160 Записывает в Command.ZAxis значение ZAxis
161 Записывает в Command.bDrawAxis значение bDrawAxis
162 Записывает в Command.Type значение EDrawType::Circle
163 Возвращает Command
```

<a id="sym-1404256"></a>

## Chaos::FLatentDrawCommand::DrawDebugCapsule

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawCommand.h, строка 166 · function

```
FLatentDrawCommand Chaos::FLatentDrawCommand::DrawDebugCapsule(const FVector & Center,FReal HalfHeight,FReal Radius,const FQuat & Rotation,const FColor & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 166–180

```
168 Объявляет — FLatentDrawCommand Command;
169 Записывает в Command.Center значение Center
170 Записывает в Command.HalfHeight значение HalfHeight
171 Записывает в Command.Radius значение Radius
172 Записывает в Command.Rotation значение Rotation
173 Записывает в Command.Color значение Color
174 Записывает в Command.bPersistentLines значение bPersistentLines
175 Записывает в Command.LifeTime значение LifeTime
176 Записывает в Command.DepthPriority значение DepthPriority
177 Записывает в Command.Thickness значение Thickness
178 Записывает в Command.Type значение EDrawType::Capsule
179 Возвращает Command
```

<a id="sym-1404257"></a>

## Chaos::TListThreadSafe::TListThreadSafe

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 34 · function

```
Chaos::TListThreadSafe::TListThreadSafe()
```

AST · строки 34–36

```
34 Инициализирует — : FirstElement(nullptr)
36 Пустое тело функции.
```

<a id="sym-1404258"></a>

## Chaos::TListThreadSafe::AddElement

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 42 · function

```
void Chaos::TListThreadSafe::AddElement(TList<ElementType> * Element)
```

AST · строки 42–51

```
45 Объявляет — TList<ElementType>* LocalFirstElement;
46 Тело цикла — do
48   Записывает в LocalFirstElement значение FirstElement
49   Записывает в Element->Next значение LocalFirstElement
46 Условие продолжения — (FPlatformAtomics::InterlockedCompareExchangePointer((void**)&FirstElement, Element, LocalFirstElement) != LocalFirstElement)
```

<a id="sym-1404259"></a>

## Chaos::TListThreadSafe::ExtractAll

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 57 · function

```
TList<ElementType> * Chaos::TListThreadSafe::ExtractAll()
```

AST · строки 57–66

```
60 Объявляет — TList<ElementType>* LocalFirstElement;
61 Тело цикла — do
63   Записывает в LocalFirstElement значение FirstElement
61 Условие продолжения — (FPlatformAtomics::InterlockedCompareExchangePointer((void**)&FirstElement, NULL, LocalFirstElement) != LocalFirstElement)
65 Возвращает LocalFirstElement
```

<a id="sym-1404260"></a>

## Chaos::TListThreadSafe::Clear

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 71 · function

```
void Chaos::TListThreadSafe::Clear()
```

AST · строки 71–86

```
73 Цикл с условием — while (FirstElement)
76   Объявляет — TList<ElementType>* Element = ExtractAll();
79   Цикл с условием — while (Element)
81     Объявляет — TList<ElementType>* NextElement = Element->Next;
82     Операция — delete Element
83     Записывает в Element значение NextElement
84   Операция — ;
85 Операция — ;
```

<a id="sym-1404261"></a>

## Chaos::FDebugDrawQueue::ExtractAllElements

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 103 · function

```
void Chaos::FDebugDrawQueue::ExtractAllElements(TArray<FLatentDrawCommand> & OutDrawCommands,bool bPaused=false)
```

AST · строки 103–112

```
105 Объявляет — FScopeLock Lock(&CommandQueueCS);
108 Объявляет — int Capacity = CommandQueue.Max();
109 Записывает в OutDrawCommands значение MoveTemp(CommandQueue)
110 Вызывает CommandQueue.Reserve(Capacity)
111 Записывает в RequestedCommandCost значение 0
```

<a id="sym-1404262"></a>

## Chaos::FDebugDrawQueue::DrawDebugPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 114 · function

```
void Chaos::FDebugDrawQueue::DrawDebugPoint(const FVector & Position,const FColor & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 114–124

```
116 Если (IsDebugDrawingEnabled())
118   Объявляет — FScopeLock Lock(&CommandQueueCS);
119   Если (AcceptCommand(1, Position))
121     Вызывает AddCommand(FLatentDrawCommand::DrawPoint(Position, Color, bPersistentLines, LifeTime, DepthPriority, Thickness))
```

<a id="sym-1404263"></a>

## Chaos::FDebugDrawQueue::DrawDebugLine

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 126 · function

```
void Chaos::FDebugDrawQueue::DrawDebugLine(const FVector & LineStart,const FVector & LineEnd,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

AST · строки 126–136

```
128 Если (IsDebugDrawingEnabled())
130   Объявляет — FScopeLock Lock(&CommandQueueCS);
131   Если (AcceptCommand(1, LineStart))
133     Вызывает AddCommand(FLatentDrawCommand::DrawLine(LineStart, LineEnd, Color, bPersistentLines, LifeTime, DepthPriority, Thickness))
```

<a id="sym-1404264"></a>

## Chaos::FDebugDrawQueue::DrawDebugDirectionalArrow

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 138 · function

```
void Chaos::FDebugDrawQueue::DrawDebugDirectionalArrow(const FVector & LineStart,const FVector & LineEnd,float ArrowSize,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

AST · строки 138–148

```
140 Если (IsDebugDrawingEnabled())
142   Объявляет — FScopeLock Lock(&CommandQueueCS);
143   Если (AcceptCommand(3, LineStart))
145     Вызывает AddCommand(FLatentDrawCommand::DrawDirectionalArrow(LineStart, LineEnd, ArrowSize, Color, bPersistentLines, LifeTime, DepthPriority, Thickness))
```

<a id="sym-1404265"></a>

## Chaos::FDebugDrawQueue::DrawDebugCoordinateSystem

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 150 · function

```
void Chaos::FDebugDrawQueue::DrawDebugCoordinateSystem(const FVector & Position,const FRotator & AxisRot,FReal Scale,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

AST · строки 150–168

```
152 Если (IsDebugDrawingEnabled())
154   Объявляет — FScopeLock Lock(&CommandQueueCS);
156   Объявляет — FRotationMatrix R(AxisRot);
157   Объявляет — FVector const X = R.GetScaledAxis(EAxis::X);
158   Объявляет — FVector const Y = R.GetScaledAxis(EAxis::Y);
159   Объявляет — FVector const Z = R.GetScaledAxis(EAxis::Z);
161   Если (AcceptCommand(3, Position))
163     Вызывает AddCommand(FLatentDrawCommand::DrawLine(Position, Position + X * Scale, FColor::Red, bPersistentLines, LifeTime, DepthPriority, Thickness))
164     Вызывает AddCommand(FLatentDrawCommand::DrawLine(Position, Position + Y * Scale, FColor::Green, bPersistentLines, LifeTime, DepthPriority, Thickness))
165     Вызывает AddCommand(FLatentDrawCommand::DrawLine(Position, Position + Z * Scale, FColor::Blue, bPersistentLines, LifeTime, DepthPriority, Thickness))
```

<a id="sym-1404266"></a>

## Chaos::FDebugDrawQueue::DrawDebugSphere

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 171 · function

```
void Chaos::FDebugDrawQueue::DrawDebugSphere(FVector const & Center,FReal Radius,int32 Segments,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

AST · строки 171–182

```
173 Если (IsDebugDrawingEnabled())
175   Объявляет — FScopeLock Lock(&CommandQueueCS);
176   Объявляет — const int Cost = Segments * Segments;
177   Если (AcceptCommand(Cost, Center))
179     Вызывает AddCommand(FLatentDrawCommand::DrawDebugSphere(Center, Radius, Segments, Color, bPersistentLines, LifeTime, DepthPriority, Thickness))
```

<a id="sym-1404267"></a>

## Chaos::FDebugDrawQueue::DrawDebugBox

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 184 · function

```
void Chaos::FDebugDrawQueue::DrawDebugBox(FVector const & Center,FVector const & Extent,const FQuat & Rotation,FColor const & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 184–194

```
186 Если (IsDebugDrawingEnabled())
188   Объявляет — FScopeLock Lock(&CommandQueueCS);
189   Если (AcceptCommand(12, Center))
191     Вызывает AddCommand(FLatentDrawCommand::DrawDebugBox(Center, Extent, Rotation, Color, bPersistentLines, LifeTime, DepthPriority, Thickness))
```

<a id="sym-1404268"></a>

## Chaos::FDebugDrawQueue::DrawDebugString

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 196 · function

```
void Chaos::FDebugDrawQueue::DrawDebugString(FVector const & TextLocation,const FString & Text,class AActor * TestBaseActor,FColor const & Color,float Duration,bool bDrawShadow,float FontScale)
```

AST · строки 196–207

```
198 Если (IsDebugDrawingEnabled())
200   Объявляет — FScopeLock Lock(&CommandQueueCS);
201   Объявляет — int Cost = Text.Len();
202   Если (AcceptCommand(Cost, TextLocation))
204     Вызывает AddCommand(FLatentDrawCommand::DrawDebugString(TextLocation, Text, TestBaseActor, Color, Duration, bDrawShadow, FontScale))
```

<a id="sym-1404269"></a>

## Chaos::FDebugDrawQueue::DrawDebugCircle

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 209 · function

```
void Chaos::FDebugDrawQueue::DrawDebugCircle(const FVector & Center,FReal Radius,int32 Segments,const FColor & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness,const FVector & YAxis,const FVector & ZAxis,bool bDrawAxis)
```

AST · строки 209–219

```
211 Если (IsDebugDrawingEnabled())
213   Объявляет — FScopeLock Lock(&CommandQueueCS);
214   Если (AcceptCommand(Segments, Center))
216     Вызывает AddCommand(FLatentDrawCommand::DrawDebugCircle(Center, Radius, Segments, Color, bPersistentLines, LifeTime, DepthPriority, Thickness, YAxis, ZAxis, bDrawAxis))
```

<a id="sym-1404270"></a>

## Chaos::FDebugDrawQueue::DrawDebugCapsule

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 221 · function

```
void Chaos::FDebugDrawQueue::DrawDebugCapsule(const FVector & Center,FReal HalfHeight,FReal Radius,const FQuat & Rotation,const FColor & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 221–231

```
223 Если (IsDebugDrawingEnabled())
225   Объявляет — FScopeLock Lock(&CommandQueueCS);
226   Если (AcceptCommand(16, Center))
228     Вызывает AddCommand(FLatentDrawCommand::DrawDebugCapsule(Center, HalfHeight, Radius, Rotation, Color, bPersistentLines, LifeTime, DepthPriority, Thickness))
```

<a id="sym-1404271"></a>

## Chaos::FDebugDrawQueue::SetEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 233 · function

```
void Chaos::FDebugDrawQueue::SetEnabled(bool bInEnabled)
```

AST · строки 233–237

```
235 Объявляет — FScopeLock Lock(&CommandQueueCS);
236 Записывает в bEnableDebugDrawing значение bInEnabled
```

<a id="sym-1404272"></a>

## Chaos::FDebugDrawQueue::SetMaxCost

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 239 · function

```
void Chaos::FDebugDrawQueue::SetMaxCost(int32 InMaxCost)
```

AST · строки 239–243

```
241 Объявляет — FScopeLock Lock(&CommandQueueCS);
242 Записывает в MaxCommandCost значение InMaxCost
```

<a id="sym-1404273"></a>

## Chaos::FDebugDrawQueue::SetRegionOfInterest

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 245 · function

```
void Chaos::FDebugDrawQueue::SetRegionOfInterest(const FVector & Pos,float InRadius)
```

AST · строки 245–250

```
247 Объявляет — FScopeLock Lock(&CommandQueueCS);
248 Записывает в CenterOfInterest значение Pos
249 Записывает в RadiusOfInterest значение InRadius
```

<a id="sym-1404274"></a>

## Chaos::FDebugDrawQueue::GetCenterOfInterest

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 252 · function

```
FVector Chaos::FDebugDrawQueue::GetCenterOfInterest() const
```

Возвращает результат GetCenterOfInterestImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает GetCenterOfInterestImpl()
```

<a id="sym-1404275"></a>

## Chaos::FDebugDrawQueue::GetRadiusOfInterest

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 257 · function

```
FReal Chaos::FDebugDrawQueue::GetRadiusOfInterest() const
```

Возвращает результат GetRadiusOfInterestImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает GetRadiusOfInterestImpl()
```

<a id="sym-1404276"></a>

## Chaos::FDebugDrawQueue::IsInRegionOfInterest

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 262 · function

```
bool Chaos::FDebugDrawQueue::IsInRegionOfInterest(FVector Pos) const
```

Возвращает результат IsInRegionOfInterestImpl с аргументами Pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает IsInRegionOfInterestImpl(Pos)
```

<a id="sym-1404277"></a>

## Chaos::FDebugDrawQueue::IsInRegionOfInterest

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 267 · function

```
bool Chaos::FDebugDrawQueue::IsInRegionOfInterest(FVector Pos,FReal Radius) const
```

Возвращает результат IsInRegionOfInterestImpl с аргументами Pos, Radius. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает IsInRegionOfInterestImpl(Pos, Radius)
```

<a id="sym-1404278"></a>

## Chaos::FDebugDrawQueue::IsInRegionOfInterest

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 272 · function

```
bool Chaos::FDebugDrawQueue::IsInRegionOfInterest(FAABB3 Bounds) const
```

Возвращает результат IsInRegionOfInterestImpl с аргументами Bounds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–275

```
274 Возвращает IsInRegionOfInterestImpl(Bounds)
```

<a id="sym-1404279"></a>

## Chaos::FDebugDrawQueue::SetConsumerActive

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 277 · prototype

```
void Chaos::FDebugDrawQueue::SetConsumerActive(void * Consumer,bool bConsumerActive)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395995)

<a id="sym-1404280"></a>

## Chaos::FDebugDrawQueue::GetInstance

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 279 · prototype

```
FDebugDrawQueue & Chaos::FDebugDrawQueue::GetInstance()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395996)

<a id="sym-1404281"></a>

## Chaos::FDebugDrawQueue::IsDebugDrawingEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 281 · function

```
bool Chaos::FDebugDrawQueue::IsDebugDrawingEnabled()
```

AST · строки 281–285

```
284 Возвращает GetInstance().bEnableDebugDrawing && (GetInstance().NumConsumers > 0)
```

<a id="sym-1404282"></a>

## Chaos::FDebugDrawQueue::FDebugDrawQueue

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 288 · function

```
Chaos::FDebugDrawQueue::FDebugDrawQueue()
```

AST · строки 288–294

```
289 Инициализирует — : RequestedCommandCost(0) , MaxCommandCost(10000) , CenterOfInterest(FVector::ZeroVector) , RadiusOfInterest(0) , bEnableDebugDrawing(false)
294 Пустое тело функции.
```

<a id="sym-1404283"></a>

## Chaos::FDebugDrawQueue::~FDebugDrawQueue

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 295 · prototype

```
Chaos::FDebugDrawQueue::~FDebugDrawQueue()
```

Явное объявление · строки 295–295

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1404284"></a>

## Chaos::FDebugDrawQueue::GetCenterOfInterestImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 297 · function

```
FVector Chaos::FDebugDrawQueue::GetCenterOfInterestImpl() const
```

AST · строки 297–306

```
299 Если (bChaosDebugDraw_UseNewQueue)
301   Объявляет — ChaosDD::Private::FChaosDDFrameWriter DDWriter = ChaosDD::Private::FChaosDDContext::Get().GetWriter();
302   Возвращает DDWriter.GetDrawRegion().Center
305 Возвращает CenterOfInterest
```

<a id="sym-1404285"></a>

## Chaos::FDebugDrawQueue::GetRadiusOfInterestImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 308 · function

```
FReal Chaos::FDebugDrawQueue::GetRadiusOfInterestImpl() const
```

AST · строки 308–317

```
310 Если (bChaosDebugDraw_UseNewQueue)
312   Объявляет — ChaosDD::Private::FChaosDDFrameWriter DDWriter = ChaosDD::Private::FChaosDDContext::Get().GetWriter();
313   Возвращает DDWriter.GetDrawRegion().W
316 Возвращает RadiusOfInterest
```

<a id="sym-1404286"></a>

## Chaos::FDebugDrawQueue::IsInRegionOfInterestImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 319 · function

```
bool Chaos::FDebugDrawQueue::IsInRegionOfInterestImpl(FVector Pos) const
```

AST · строки 319–328

```
321 Если (bChaosDebugDraw_UseNewQueue)
323   Объявляет — ChaosDD::Private::FChaosDDFrameWriter DDWriter = ChaosDD::Private::FChaosDDContext::Get().GetWriter();
324   Возвращает DDWriter.IsInDrawRegion(Pos)
327 Возвращает (RadiusOfInterest <= 0.0f) || ((Pos - CenterOfInterest).SizeSquared() < RadiusOfInterest * RadiusOfInterest)
```

<a id="sym-1404287"></a>

## Chaos::FDebugDrawQueue::IsInRegionOfInterestImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 330 · function

```
bool Chaos::FDebugDrawQueue::IsInRegionOfInterestImpl(FVector Pos,FReal Radius) const
```

AST · строки 330–339

```
332 Если (bChaosDebugDraw_UseNewQueue)
334   Объявляет — ChaosDD::Private::FChaosDDFrameWriter DDWriter = ChaosDD::Private::FChaosDDContext::Get().GetWriter();
335   Возвращает DDWriter.IsInDrawRegion(FSphere3d(Pos, Radius))
338 Возвращает (RadiusOfInterest <= 0.0f) || ((Pos - CenterOfInterest).SizeSquared() < (RadiusOfInterest + Radius) * (RadiusOfInterest + Radius))
```

<a id="sym-1404288"></a>

## Chaos::FDebugDrawQueue::IsInRegionOfInterestImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 341 · function

```
bool Chaos::FDebugDrawQueue::IsInRegionOfInterestImpl(FAABB3 Bounds) const
```

AST · строки 341–349

```
343 Если (bChaosDebugDraw_UseNewQueue)
345   Объявляет — ChaosDD::Private::FChaosDDFrameWriter DDWriter = ChaosDD::Private::FChaosDDContext::Get().GetWriter();
346   Возвращает DDWriter.IsInDrawRegion(FBox3d(Bounds.Min(), Bounds.Max()))
348 Возвращает Bounds.ThickenSymmetrically(FVec3(RadiusOfInterest)).Contains(CenterOfInterest)
```

<a id="sym-1404289"></a>

## Chaos::FDebugDrawQueue::AcceptCommand

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 351 · function

```
bool Chaos::FDebugDrawQueue::AcceptCommand(int Cost,const FVec3 & Position)
```

AST · строки 351–376

```
353 Если (bChaosDebugDraw_UseNewQueue)
355   Объявляет — ChaosDD::Private::FChaosDDFrameWriter DDWriter = ChaosDD::Private::FChaosDDContext::Get().GetWriter();
356   Если (DDWriter.IsInDrawRegion(Position))
358     Возвращает DDWriter.AddToCost(Cost)
360   Возвращает false
366 Если (bChaosDebugDraw_UseLegacyQueue)
368   Если (IsInRegionOfInterest(Position))
370     Обновляет RequestedCommandCost операцией += с Cost
371     Возвращает IsInBudget()
375 Возвращает false
```

<a id="sym-1404290"></a>

## Chaos::FDebugDrawQueue::AddCommand

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 378 · function

```
void Chaos::FDebugDrawQueue::AddCommand(const FLatentDrawCommand & Command)
```

AST · строки 378–394

```
381 Если (bChaosDebugDraw_UseNewQueue)
383   Вызывает ChaosDD::Private::FChaosDDContext::GetWriter().EnqueueLatentCommand(Command)
384   Завершает вызов без значения
390 Если (bChaosDebugDraw_UseLegacyQueue)
392   Вызывает CommandQueue.Add(Command)
```

<a id="sym-1404291"></a>

## Chaos::FDebugDrawQueue::IsInBudget

Source/Runtime/Experimental/Chaos/Public/Chaos/DebugDrawQueue.h, строка 396 · function

```
bool Chaos::FDebugDrawQueue::IsInBudget() const
```

AST · строки 396–399

```
398 Возвращает (MaxCommandCost <= 0) || (RequestedCommandCost <= MaxCommandCost)
```

<a id="sym-1404292"></a>

## Chaos::MegaPascalToKgPerCmS2

Source/Runtime/Experimental/Chaos/Public/Chaos/Defines.h, строка 46 · function

```
float Chaos::MegaPascalToKgPerCmS2(float MegaPascals)
```

AST · строки 46–49

```
48 Возвращает MegaPascals * 10000
```

<a id="sym-1404293"></a>

## Chaos::FChaosPhysicsMaterialStrength::FChaosPhysicsMaterialStrength

Source/Runtime/Experimental/Chaos/Public/Chaos/Defines.h, строка 55 · function

```
Chaos::FChaosPhysicsMaterialStrength::FChaosPhysicsMaterialStrength()
```

AST · строки 55–59

```
56 Инициализирует — : TensileStrength(MegaPascalToKgPerCmS2(2)) , CompressionStrength(MegaPascalToKgPerCmS2(20)) , ShearStrength(MegaPascalToKgPerCmS2(6))
59 Пустое тело функции.
```

<a id="sym-1404294"></a>

## Chaos::FChaosPhysicsMaterial::FChaosPhysicsMaterial

Source/Runtime/Experimental/Chaos/Public/Chaos/Defines.h, строка 125 · function

```
Chaos::FChaosPhysicsMaterial::FChaosPhysicsMaterial()
```

AST · строки 125–144

```
126 Инициализирует — : Friction(0.5) , StaticFriction(0.0) , Restitution(0.1f) , Density(1.f) , LinearEtherDrag(0.0) , AngularEtherDrag(0.0) , SleepingLinearThreshold(1) , SleepingAngularThreshold(1) , DisabledLinearThreshold(0) , DisabledAngularThreshold(0) , SleepCounterThreshold(0) , UserData(nullptr) , BaseFrictionImpulse(0.0) , FrictionCombineMode(ECombineMode::Avg) , RestitutionCombineMode(ECombineMode::Avg) , SoftCollisionMode(EChaosPhysicsMaterialSoftCollisionMode::None) , SoftCollisionThickness(0)
143 Пустое тело функции.
```

<a id="sym-1404295"></a>

## Chaos::FChaosPhysicsMaterial::CombineHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/Defines.h, строка 146 · function

```
FReal Chaos::FChaosPhysicsMaterial::CombineHelper(FReal A,FReal B,ECombineMode Mode)
```

AST · строки 146–158

```
148 Выбор ветви — switch(Mode)
150   Ветка ECombineMode::Avg
150     Возвращает (A+B)*(FReal)0.5
151   Ветка ECombineMode::Min
151     Возвращает FMath::Min(A,B)
152   Ветка ECombineMode::Max
152     Возвращает FMath::Max(A,B)
153   Ветка ECombineMode::Multiply
153     Возвращает A*B
154   Ветка default
154     Вызывает ensure(false)
157 Возвращает 0
```

<a id="sym-1404296"></a>

## Chaos::FChaosPhysicsMaterial::ChooseCombineMode

Source/Runtime/Experimental/Chaos/Public/Chaos/Defines.h, строка 160 · function

```
ECombineMode Chaos::FChaosPhysicsMaterial::ChooseCombineMode(ECombineMode A,ECombineMode B)
```

AST · строки 160–164

```
162 Объявляет — const uint8 MaxVal = FMath::Max(static_cast<uint8>(A),static_cast<uint8>(B));
163 Возвращает static_cast<ECombineMode>(MaxVal)
```

<a id="sym-1404297"></a>

## Chaos::FChaosPhysicsMaterial::StaticSerialize

Source/Runtime/Experimental/Chaos/Public/Chaos/Defines.h, строка 168 · function

```
void Chaos::FChaosPhysicsMaterial::StaticSerialize(FArchive & Ar,TSerializablePtr<FChaosPhysicsMaterial> & Serializable)
```

AST · строки 168–179

```
170 Объявляет — FChaosPhysicsMaterial* Material = const_cast<FChaosPhysicsMaterial*>(Serializable.Get());
172 Если (Ar.IsLoading())
174   Записывает в Material значение new FChaosPhysicsMaterial()
175   Вызывает Serializable.SetFromRawLowLevel(Material)
178 Вызывает Material->Serialize(Ar)
```

<a id="sym-1404298"></a>

## Chaos::FChaosPhysicsMaterial::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/Defines.h, строка 181 · function

```
void Chaos::FChaosPhysicsMaterial::Serialize(FArchive & Ar)
```

AST · строки 181–196

```
183 Вызывает Ar.UsingCustomVersion(FExternalPhysicsCustomObjectVersion::GUID)
185 Операция — Ar << Friction << StaticFriction << Restitution << LinearEtherDrag << AngularEtherDrag << SleepingLinearThreshold << SleepingAngularThreshold << DisabledLinearThreshold << DisabledAngularThreshold
187 Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) >= FExternalPhysicsCustomObjectVersion::PhysicsMaterialSleepCounterThreshold)
189   Операция — Ar << SleepCounterThreshold
192 Если (Ar.CustomVer(FFortniteValkyrieBranchObjectVersion::GUID) >= FFortniteValkyrieBranchObjectVersion::ChaosAddDensityToPhysicsMaterial)
194   Операция — Ar << Density
```

<a id="sym-1404299"></a>

## Chaos::FChaosPhysicsMaterialMask::FChaosPhysicsMaterialMask

Source/Runtime/Experimental/Chaos/Public/Chaos/Defines.h, строка 211 · function

```
Chaos::FChaosPhysicsMaterialMask::FChaosPhysicsMaterialMask()
```

AST · строки 211–219

```
212 Инициализирует — : SizeX(0) , SizeY(0) , MaskData() , UVChannelIndex(0) , AddressX(0) , AddressY(0)
218 Пустое тело функции.
```

<a id="sym-1404300"></a>

## Chaos::FChaosPhysicsMaterialMask::StaticSerialize

Source/Runtime/Experimental/Chaos/Public/Chaos/Defines.h, строка 223 · function

```
void Chaos::FChaosPhysicsMaterialMask::StaticSerialize(FArchive & Ar,TSerializablePtr<FChaosPhysicsMaterialMask> & Serializable)
```

AST · строки 223–234

```
225 Объявляет — FChaosPhysicsMaterialMask* MaterialMask = const_cast<FChaosPhysicsMaterialMask*>(Serializable.Get());
227 Если (Ar.IsLoading())
229   Записывает в MaterialMask значение new FChaosPhysicsMaterialMask()
230   Вызывает Serializable.SetFromRawLowLevel(MaterialMask)
233 Вызывает MaterialMask->Serialize(Ar)
```

<a id="sym-1404301"></a>

## Chaos::FChaosPhysicsMaterialMask::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/Defines.h, строка 236 · function

```
void Chaos::FChaosPhysicsMaterialMask::Serialize(FArchive & Ar)
```

AST · строки 236–239

```
238 Операция — Ar << SizeX << SizeY << UVChannelIndex << AddressX << AddressY << MaskData
```

<a id="sym-1404302"></a>

## Chaos::Softs::FCollisionObjectAddedBodies::FCollisionObjectAddedBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableCollisionsProxy.h, строка 26 · function

```
Chaos::Softs::FCollisionObjectAddedBodies::FCollisionObjectAddedBodies(FCollisionObjectKey InKey=FCollisionObjectKey (),FTransform InTransform=FTransform::Identity,FString InType="",FImplicitObject * InShapes=nullptr)
```

AST · строки 26–33

```
30 Инициализирует — : Key(InKey) , Transform(InTransform) , Type(InType) , Shapes(InShapes)
33 Пустое тело функции.
```

<a id="sym-1404303"></a>

## Chaos::Softs::FCollisionObjectParticleHandel::FCollisionObjectParticleHandel

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableCollisionsProxy.h, строка 54 · function

```
Chaos::Softs::FCollisionObjectParticleHandel::FCollisionObjectParticleHandel(int32 InParticleIndex=INDEX_NONE,int32 InActiveViewIndex=INDEX_NONE,FTransform InTransform=FTransform::Identity)
```

AST · строки 54–59

```
57 Инициализирует — : ParticleIndex(InParticleIndex) , ActiveViewIndex(InActiveViewIndex) , Transform(InTransform)
59 Пустое тело функции.
```

<a id="sym-1404304"></a>

## Chaos::Softs::FCollisionManagerProxy::FCollisionManagerProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableCollisionsProxy.h, строка 72 · function

```
Chaos::Softs::FCollisionManagerProxy::FCollisionManagerProxy(UObject * InOwner)
```

AST · строки 72–74

```
73 Инициализирует — : Super(InOwner, TypeName())
74 Пустое тело функции.
```

<a id="sym-1404305"></a>

## Chaos::Softs::FCollisionManagerProxy::TypeName

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableCollisionsProxy.h, строка 76 · function

```
FName Chaos::Softs::FCollisionManagerProxy::TypeName()
```

Возвращает результат FName с аргументами "CollisionManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает FName("CollisionManager")
```

<a id="sym-1404306"></a>

## Chaos::Softs::FCollisionManagerProxy::FCollisionsInputBuffer::FCollisionsInputBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableCollisionsProxy.h, строка 85 · function

```
Chaos::Softs::FCollisionManagerProxy::FCollisionsInputBuffer::FCollisionsInputBuffer(const TArray<FCollisionObjectAddedBodies> & InAdded,const TArray<FCollisionObjectRemovedBodies> & InRemoved,const TArray<FCollisionObjectUpdatedBodies> & InUpdate,const UObject * InOwner)
```

AST · строки 85–94

```
90 Инициализирует — : Super(InOwner, FCollisionManagerProxy::TypeName()) , Added(InAdded) , Removed(InRemoved) , Updated(InUpdate)
94 Пустое тело функции.
```

<a id="sym-1404307"></a>

## Chaos::Softs::FDeformableConstraintParameters::FDeformableConstraintParameters

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableConstraintsProxy.h, строка 19 · function

```
Chaos::Softs::FDeformableConstraintParameters::FDeformableConstraintParameters(float InStiffness=100000.f,float InDamping=1.f,EDeformableConstraintType InType=EDeformableConstraintType::Kinematic)
```

AST · строки 19–24

```
21 Инициализирует — : Type(InType) , Stiffness(InStiffness) , Damping(InDamping)
24 Пустое тело функции.
```

<a id="sym-1404308"></a>

## Chaos::Softs::FConstraintObjectAdded::FConstraintObjectAdded

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableConstraintsProxy.h, строка 34 · function

```
Chaos::Softs::FConstraintObjectAdded::FConstraintObjectAdded(FConstraintObjectKey InKey=FConstraintObjectKey (),FDeformableConstraintParameters InParamaters=FDeformableConstraintParameters ())
```

AST · строки 34–37

```
36 Инициализирует — : FConstraintObjectKey(InKey) , Parameters(InParamaters)
37 Пустое тело функции.
```

<a id="sym-1404309"></a>

## Chaos::Softs::FConstraintObjectRemoved::FConstraintObjectRemoved

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableConstraintsProxy.h, строка 44 · function

```
Chaos::Softs::FConstraintObjectRemoved::FConstraintObjectRemoved(FConstraintObjectKey InKey=FConstraintObjectKey ())
```

AST · строки 44–45

```
45 Инициализирует — : FConstraintObjectKey(InKey)
45 Пустое тело функции.
```

<a id="sym-1404310"></a>

## Chaos::Softs::FConstraintObjectUpdated::FConstraintObjectUpdated

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableConstraintsProxy.h, строка 50 · function

```
Chaos::Softs::FConstraintObjectUpdated::FConstraintObjectUpdated(FConstraintObjectKey InKey=FConstraintObjectKey (),FDeformableConstraintParameters InParamaters=FDeformableConstraintParameters ())
```

AST · строки 50–53

```
52 Инициализирует — : FConstraintObjectKey(InKey) , Parameters(InParamaters)
53 Пустое тело функции.
```

<a id="sym-1404311"></a>

## Chaos::Softs::FConstraintObjectParticleHandel::FConstraintObjectParticleHandel

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableConstraintsProxy.h, строка 60 · function

```
Chaos::Softs::FConstraintObjectParticleHandel::FConstraintObjectParticleHandel(int32 InSourceParticleIndex=INDEX_NONE,int32 InTargetParticleIndex=INDEX_NONE)
```

AST · строки 60–65

```
63 Инициализирует — : SourceParticleIndex(InSourceParticleIndex) , TargetParticleIndex(InTargetParticleIndex)
65 Пустое тело функции.
```

<a id="sym-1404312"></a>

## Chaos::Softs::FConstraintManagerProxy::FConstraintManagerProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableConstraintsProxy.h, строка 79 · function

```
Chaos::Softs::FConstraintManagerProxy::FConstraintManagerProxy(UObject * InOwner)
```

AST · строки 79–81

```
80 Инициализирует — : Super(InOwner, TypeName())
81 Пустое тело функции.
```

<a id="sym-1404313"></a>

## Chaos::Softs::FConstraintManagerProxy::TypeName

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableConstraintsProxy.h, строка 83 · function

```
FName Chaos::Softs::FConstraintManagerProxy::TypeName()
```

Возвращает результат FName с аргументами "ConstraintManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает FName("ConstraintManager")
```

<a id="sym-1404314"></a>

## Chaos::Softs::FConstraintManagerProxy::FConstraintsInputBuffer::FConstraintsInputBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableConstraintsProxy.h, строка 92 · function

```
Chaos::Softs::FConstraintManagerProxy::FConstraintsInputBuffer::FConstraintsInputBuffer(const TArray<FConstraintObjectAdded> & InAdded,const TArray<FConstraintObjectRemoved> & InRemoved,const TArray<FConstraintObjectUpdated> & InUpdate,const UObject * InOwner)
```

AST · строки 92–101

```
97 Инициализирует — : Super(InOwner, FConstraintManagerProxy::TypeName()) , Added(InAdded) , Removed(InRemoved) , Updated(InUpdate)
101 Пустое тело функции.
```

<a id="sym-1404315"></a>

## Chaos::Softs::FDeformableSolver::FDeformableSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 44 · prototype

```
Chaos::Softs::FDeformableSolver::FDeformableSolver(FDeformableSolverProperties InProp=FDeformableSolverProperties ())
```

[Разбор связанной реализации](symbols-1396.md#sym-1395998)

<a id="sym-1404316"></a>

## Chaos::Softs::FDeformableSolver::~FDeformableSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 45 · prototype

```
Chaos::Softs::FDeformableSolver::~FDeformableSolver()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395999)

<a id="sym-1404317"></a>

## Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::FPhysicsThreadAccess

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 51 · function

```
Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::FPhysicsThreadAccess(FDeformableSolver * InSolver,const FPhysicsThreadAccessor &)
```

AST · строки 51–51

```
51 Инициализирует — : Solver(InSolver)
51 Пустое тело функции.
```

<a id="sym-1404318"></a>

## Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::operator ()

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 52 · function

```
bool Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::operator ()()
```

Результат определяет оператор != для левого операнда Solver и правого операнда nullptr.

AST · строки 52–52

```
52 Возвращает Solver != nullptr
```

<a id="sym-1404319"></a>

## Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::LoadRestartData

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 55 · prototype

```
void Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::LoadRestartData()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396104)

Комментарий исходника

```
Pre-Simulation Advance
```

<a id="sym-1404320"></a>

## Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::UpdateProxyInputPackages

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 58 · prototype

```
void Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::UpdateProxyInputPackages()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396115)

Комментарий исходника

```
Simulation Advance
```

<a id="sym-1404321"></a>

## Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::Simulate

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 59 · prototype

```
void Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::Simulate(FSolverReal DeltaTime)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396106)

<a id="sym-1404322"></a>

## Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::AdvanceDt

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 60 · prototype

```
void Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::AdvanceDt(FSolverReal DeltaTime)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396105)

<a id="sym-1404323"></a>

## Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 61 · prototype

```
void Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::Reset(const FDeformableSolverProperties &)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396103)

<a id="sym-1404324"></a>

## Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::Update

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 62 · prototype

```
void Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::Update(FSolverReal DeltaTime)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396117)

<a id="sym-1404325"></a>

## Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::UpdateOutputState

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 63 · prototype

```
void Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::UpdateOutputState(FThreadingProxy &)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396124)

<a id="sym-1404326"></a>

## Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::PullInputPackage

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 64 · prototype

```
TUniquePtr<FDeformablePackage> Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::PullInputPackage()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396114)

<a id="sym-1404327"></a>

## Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::PushOutputPackage

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 65 · prototype

```
void Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::PushOutputPackage(int32 Frame,FDeformableDataMap && Package)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396118)

<a id="sym-1404328"></a>

## Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::InitializeSimulationObjects

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 68 · prototype

```
void Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::InitializeSimulationObjects()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396107)

Комментарий исходника

```
Iteration Advance
```

<a id="sym-1404329"></a>

## Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::InitializeSimulationObject

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 69 · prototype

```
void Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::InitializeSimulationObject(FThreadingProxy &)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396108)

<a id="sym-1404330"></a>

## Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::InitializeKinematicConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 70 · prototype

```
void Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::InitializeKinematicConstraint()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396109)

<a id="sym-1404331"></a>

## Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::InitializeSelfCollisionVariables

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 71 · prototype

```
void Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::InitializeSelfCollisionVariables()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396110)

<a id="sym-1404332"></a>

## Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::RemoveSimulationObjects

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 72 · prototype

```
void Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::RemoveSimulationObjects()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396116)

<a id="sym-1404333"></a>

## Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::GetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 74 · function

```
const FDeformableSolverProperties & Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::GetProperties() const
```

Возвращает результат Solver->GetProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 74–74

```
74 Возвращает Solver->GetProperties()
```

<a id="sym-1404334"></a>

## Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::GetEvolution

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 76 · function

```
FPBDEvolution * Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::GetEvolution()
```

Возвращает результат Solver->Evolution.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает Solver->Evolution.Get()
```

<a id="sym-1404335"></a>

## Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::GetEvolution

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 77 · function

```
const FPBDEvolution * Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::GetEvolution() const
```

Возвращает результат Solver->Evolution.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает Solver->Evolution.Get()
```

<a id="sym-1404336"></a>

## Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::GetObjectsMap

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 79 · function

```
TArrayCollectionArray<const UObject * > & Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::GetObjectsMap()
```

Границы Ctags · строки 79–79

```
79 Возвращает Solver->MObjects
```

<a id="sym-1404337"></a>

## Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::GetObjectsMap

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 80 · function

```
const TArrayCollectionArray<const UObject * > & Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::GetObjectsMap() const
```

Границы Ctags · строки 80–80

```
80 Возвращает Solver->MObjects
```

<a id="sym-1404338"></a>

## Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::GetParticleMuscleActivation

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 83 · prototype

```
TArray<float> Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess::GetParticleMuscleActivation()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396125)

Комментарий исходника

```
Returns per-particle muscle activation: 0-1 for contractibles, -1 for non-contractibles
```

<a id="sym-1404339"></a>

## Chaos::Softs::FDeformableSolver::FGameThreadAccess::FGameThreadAccess

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 94 · function

```
Chaos::Softs::FDeformableSolver::FGameThreadAccess::FGameThreadAccess(FDeformableSolver * InSolver,const FGameThreadAccessor &)
```

AST · строки 94–94

```
94 Инициализирует — : Solver(InSolver)
94 Пустое тело функции.
```

<a id="sym-1404340"></a>

## Chaos::Softs::FDeformableSolver::FGameThreadAccess::operator ()

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 95 · function

```
bool Chaos::Softs::FDeformableSolver::FGameThreadAccess::operator ()()
```

Результат определяет оператор != для левого операнда Solver и правого операнда nullptr.

AST · строки 95–95

```
95 Возвращает Solver != nullptr
```

<a id="sym-1404341"></a>

## Chaos::Softs::FDeformableSolver::FGameThreadAccess::GetFrame

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 97 · function

```
int32 Chaos::Softs::FDeformableSolver::FGameThreadAccess::GetFrame() const
```

Возвращает результат Solver->GetFrame без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает Solver->GetFrame()
```

<a id="sym-1404342"></a>

## Chaos::Softs::FDeformableSolver::FGameThreadAccess::HasObject

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 98 · prototype

```
bool Chaos::Softs::FDeformableSolver::FGameThreadAccess::HasObject(UObject * InObject) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396111)

<a id="sym-1404343"></a>

## Chaos::Softs::FDeformableSolver::FGameThreadAccess::AddProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 99 · prototype

```
void Chaos::Softs::FDeformableSolver::FGameThreadAccess::AddProxy(FThreadingProxy * InObject)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396120)

<a id="sym-1404344"></a>

## Chaos::Softs::FDeformableSolver::FGameThreadAccess::RemoveProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 100 · prototype

```
void Chaos::Softs::FDeformableSolver::FGameThreadAccess::RemoveProxy(FThreadingProxy * InObject)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396121)

<a id="sym-1404345"></a>

## Chaos::Softs::FDeformableSolver::FGameThreadAccess::PushInputPackage

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 101 · prototype

```
void Chaos::Softs::FDeformableSolver::FGameThreadAccess::PushInputPackage(int32 Frame,FDeformableDataMap && InPackage)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396112)

<a id="sym-1404346"></a>

## Chaos::Softs::FDeformableSolver::FGameThreadAccess::PushRestartPackage

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 102 · prototype

```
void Chaos::Softs::FDeformableSolver::FGameThreadAccess::PushRestartPackage(int32 Frame,FDeformableDataMap && InPackage)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396113)

<a id="sym-1404347"></a>

## Chaos::Softs::FDeformableSolver::FGameThreadAccess::SetEnableSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 103 · prototype

```
void Chaos::Softs::FDeformableSolver::FGameThreadAccess::SetEnableSolver(bool InbEnableSolver)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396122)

<a id="sym-1404348"></a>

## Chaos::Softs::FDeformableSolver::FGameThreadAccess::GetEnableSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 104 · prototype

```
bool Chaos::Softs::FDeformableSolver::FGameThreadAccess::GetEnableSolver()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396123)

<a id="sym-1404349"></a>

## Chaos::Softs::FDeformableSolver::FGameThreadAccess::PullOutputPackage

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 106 · prototype

```
TUniquePtr<FDeformablePackage> Chaos::Softs::FDeformableSolver::FGameThreadAccess::PullOutputPackage()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396119)

<a id="sym-1404350"></a>

## Chaos::Softs::FDeformableSolver::SetEnableSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 114 · function

```
void Chaos::Softs::FDeformableSolver::SetEnableSolver(bool InbEnableSolver)
```

AST · строки 114–114

```
114 Объявляет — FScopeLock Lock(&SolverEnabledMutex);
114 Записывает в bEnableSolver значение InbEnableSolver
```

<a id="sym-1404351"></a>

## Chaos::Softs::FDeformableSolver::GetEnableSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 115 · function

```
bool Chaos::Softs::FDeformableSolver::GetEnableSolver() const
```

AST · строки 115–115

```
115 Возвращает bEnableSolver
```

<a id="sym-1404352"></a>

## Chaos::Softs::FDeformableSolver::LoadRestartData

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 118 · prototype

```
void Chaos::Softs::FDeformableSolver::LoadRestartData()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396001)

Комментарий исходника

```
Pre-Simulation Advance
```

<a id="sym-1404353"></a>

## Chaos::Softs::FDeformableSolver::UpdateProxyRestartPackages

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 119 · prototype

```
void Chaos::Softs::FDeformableSolver::UpdateProxyRestartPackages()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396002)

<a id="sym-1404354"></a>

## Chaos::Softs::FDeformableSolver::UpdateRestartParticlePositions

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 120 · prototype

```
void Chaos::Softs::FDeformableSolver::UpdateRestartParticlePositions()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396003)

<a id="sym-1404355"></a>

## Chaos::Softs::FDeformableSolver::GetFrame

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 123 · function

```
int32 Chaos::Softs::FDeformableSolver::GetFrame() const
```

AST · строки 123–123

```
123 Возвращает Frame
```

<a id="sym-1404356"></a>

## Chaos::Softs::FDeformableSolver::UpdateProxyInputPackages

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 124 · prototype

```
void Chaos::Softs::FDeformableSolver::UpdateProxyInputPackages()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396085)

<a id="sym-1404357"></a>

## Chaos::Softs::FDeformableSolver::Simulate

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 125 · prototype

```
void Chaos::Softs::FDeformableSolver::Simulate(FSolverReal DeltaTime)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396004)

<a id="sym-1404358"></a>

## Chaos::Softs::FDeformableSolver::AdvanceDt

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 126 · prototype

```
void Chaos::Softs::FDeformableSolver::AdvanceDt(FSolverReal DeltaTime)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396080)

<a id="sym-1404359"></a>

## Chaos::Softs::FDeformableSolver::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 127 · prototype

```
void Chaos::Softs::FDeformableSolver::Reset(const FDeformableSolverProperties &)
```

[Разбор связанной реализации](symbols-1396.md#sym-1396000)

<a id="sym-1404360"></a>

## Chaos::Softs::FDeformableSolver::Update

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 128 · prototype

```
void Chaos::Softs::FDeformableSolver::Update(FSolverReal DeltaTime)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396086)

<a id="sym-1404361"></a>

## Chaos::Softs::FDeformableSolver::UpdateSimulationObjects

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 129 · prototype

```
void Chaos::Softs::FDeformableSolver::UpdateSimulationObjects(FSolverReal DeltaTime)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396012)

<a id="sym-1404362"></a>

## Chaos::Softs::FDeformableSolver::UpdateOutputState

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 130 · prototype

```
void Chaos::Softs::FDeformableSolver::UpdateOutputState(FThreadingProxy &)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396091)

<a id="sym-1404363"></a>

## Chaos::Softs::FDeformableSolver::PushOutputPackage

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 131 · prototype

```
void Chaos::Softs::FDeformableSolver::PushOutputPackage(int32 Frame,FDeformableDataMap && Package)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396087)

<a id="sym-1404364"></a>

## Chaos::Softs::FDeformableSolver::PullInputPackage

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 132 · prototype

```
TUniquePtr<FDeformablePackage> Chaos::Softs::FDeformableSolver::PullInputPackage()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396082)

<a id="sym-1404365"></a>

## Chaos::Softs::FDeformableSolver::PullRestartPackage

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 133 · prototype

```
TUniquePtr<FDeformablePackage> Chaos::Softs::FDeformableSolver::PullRestartPackage()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396084)

<a id="sym-1404366"></a>

## Chaos::Softs::FDeformableSolver::InitializeSimulationSpace

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 136 · prototype

```
void Chaos::Softs::FDeformableSolver::InitializeSimulationSpace()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396010)

Комментарий исходника

```
Iteration Advance
```

<a id="sym-1404367"></a>

## Chaos::Softs::FDeformableSolver::InitializeSimulationObjects

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 137 · prototype

```
void Chaos::Softs::FDeformableSolver::InitializeSimulationObjects()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396011)

<a id="sym-1404368"></a>

## Chaos::Softs::FDeformableSolver::InitializeSimulationObject

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 138 · prototype

```
void Chaos::Softs::FDeformableSolver::InitializeSimulationObject(FThreadingProxy &)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396013)

<a id="sym-1404369"></a>

## Chaos::Softs::FDeformableSolver::InitializeDeformableParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 139 · prototype

```
void Chaos::Softs::FDeformableSolver::InitializeDeformableParticles(FFleshThreadingProxy &)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396014)

<a id="sym-1404370"></a>

## Chaos::Softs::FDeformableSolver::UpdateTransientConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 140 · prototype

```
void Chaos::Softs::FDeformableSolver::UpdateTransientConstraints()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396005)

<a id="sym-1404371"></a>

## Chaos::Softs::FDeformableSolver::PostProcessTransientConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 141 · prototype

```
void Chaos::Softs::FDeformableSolver::PostProcessTransientConstraints()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396009)

<a id="sym-1404372"></a>

## Chaos::Softs::FDeformableSolver::InitializeKinematicParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 142 · prototype

```
void Chaos::Softs::FDeformableSolver::InitializeKinematicParticles(FFleshThreadingProxy &)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396019)

<a id="sym-1404373"></a>

## Chaos::Softs::FDeformableSolver::InitializeTetrahedralOrTriangleConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 143 · prototype

```
void Chaos::Softs::FDeformableSolver::InitializeTetrahedralOrTriangleConstraint(FFleshThreadingProxy &)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396031)

<a id="sym-1404374"></a>

## Chaos::Softs::FDeformableSolver::InitializeGridBasedConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 144 · prototype

```
void Chaos::Softs::FDeformableSolver::InitializeGridBasedConstraints(FFleshThreadingProxy &)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396037)

<a id="sym-1404375"></a>

## Chaos::Softs::FDeformableSolver::InitializeGaussSeidelConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 145 · prototype

```
void Chaos::Softs::FDeformableSolver::InitializeGaussSeidelConstraints(FFleshThreadingProxy & Proxy)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396039)

<a id="sym-1404376"></a>

## Chaos::Softs::FDeformableSolver::InitializeWeakConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 146 · prototype

```
void Chaos::Softs::FDeformableSolver::InitializeWeakConstraint(FFleshThreadingProxy &)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396020)

<a id="sym-1404377"></a>

## Chaos::Softs::FDeformableSolver::InitializeKinematicConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 147 · prototype

```
void Chaos::Softs::FDeformableSolver::InitializeKinematicConstraint()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396041)

<a id="sym-1404378"></a>

## Chaos::Softs::FDeformableSolver::InitializeCollisionBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 148 · prototype

```
void Chaos::Softs::FDeformableSolver::InitializeCollisionBodies(FCollisionManagerProxy &)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396023)

<a id="sym-1404379"></a>

## Chaos::Softs::FDeformableSolver::InitializeConstraintBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 149 · prototype

```
void Chaos::Softs::FDeformableSolver::InitializeConstraintBodies(FConstraintManagerProxy & Proxy)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396025)

<a id="sym-1404380"></a>

## Chaos::Softs::FDeformableSolver::InitializeSelfCollisionVariables

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 150 · prototype

```
void Chaos::Softs::FDeformableSolver::InitializeSelfCollisionVariables()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396047)

<a id="sym-1404381"></a>

## Chaos::Softs::FDeformableSolver::InitializeGridBasedConstraintVariables

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 151 · prototype

```
void Chaos::Softs::FDeformableSolver::InitializeGridBasedConstraintVariables()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396049)

<a id="sym-1404382"></a>

## Chaos::Softs::FDeformableSolver::InitializeGaussSeidelConstraintVariables

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 152 · prototype

```
void Chaos::Softs::FDeformableSolver::InitializeGaussSeidelConstraintVariables()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396053)

<a id="sym-1404383"></a>

## Chaos::Softs::FDeformableSolver::InitializeMuscleActivationVariables

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 153 · prototype

```
void Chaos::Softs::FDeformableSolver::InitializeMuscleActivationVariables()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396074)

<a id="sym-1404384"></a>

## Chaos::Softs::FDeformableSolver::InitializeMuscleActivation

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 154 · prototype

```
void Chaos::Softs::FDeformableSolver::InitializeMuscleActivation(FFleshThreadingProxy & Proxy)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396076)

<a id="sym-1404385"></a>

## Chaos::Softs::FDeformableSolver::UpdateCollisionBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 155 · prototype

```
void Chaos::Softs::FDeformableSolver::UpdateCollisionBodies(FCollisionManagerProxy &,FThreadingProxy::FKey,FSolverReal DeltaTime)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396024)

<a id="sym-1404386"></a>

## Chaos::Softs::FDeformableSolver::UpdateConstraintBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 156 · prototype

```
void Chaos::Softs::FDeformableSolver::UpdateConstraintBodies(FConstraintManagerProxy & Proxy,FThreadingProxy::FKey Owner,FSolverReal DeltaTime)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396026)

<a id="sym-1404387"></a>

## Chaos::Softs::FDeformableSolver::RemoveSimulationObjects

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 157 · prototype

```
void Chaos::Softs::FDeformableSolver::RemoveSimulationObjects()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396078)

<a id="sym-1404388"></a>

## Chaos::Softs::FDeformableSolver::ComputeParticleTargets

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 158 · prototype

```
TArray<Chaos::TVec3<FSolverReal>> Chaos::Softs::FDeformableSolver::ComputeParticleTargets(const TArray<TArray<int32>> & ParticleIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-1404389"></a>

## Chaos::Softs::FDeformableSolver::DebugDrawSimulationData

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 161 · prototype

```
void Chaos::Softs::FDeformableSolver::DebugDrawSimulationData()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396094)

Комментарий исходника

```
Debug Output
```

<a id="sym-1404390"></a>

## Chaos::Softs::FDeformableSolver::DebugDrawTetrahedralParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 162 · prototype

```
void Chaos::Softs::FDeformableSolver::DebugDrawTetrahedralParticles(FFleshThreadingProxy & Proxy)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396027)

<a id="sym-1404391"></a>

## Chaos::Softs::FDeformableSolver::WriteFrame

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 163 · prototype

```
void Chaos::Softs::FDeformableSolver::WriteFrame(FThreadingProxy & InProxy,const FSolverReal DeltaTime)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396101)

<a id="sym-1404392"></a>

## Chaos::Softs::FDeformableSolver::WriteTrisGEO

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 164 · prototype

```
void Chaos::Softs::FDeformableSolver::WriteTrisGEO(const FSolverParticles & Particles,const TArray<TVec3<int32>> & Mesh)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396102)

<a id="sym-1404393"></a>

## Chaos::Softs::FDeformableSolver::HasObject

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 167 · function

```
bool Chaos::Softs::FDeformableSolver::HasObject(UObject * InObject) const
```

Возвращает результат InitializedObjects_External.Contains с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–167

```
167 Возвращает InitializedObjects_External.Contains(InObject)
```

<a id="sym-1404394"></a>

## Chaos::Softs::FDeformableSolver::AddProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 168 · prototype

```
void Chaos::Softs::FDeformableSolver::AddProxy(FThreadingProxy * InObject)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396089)

<a id="sym-1404395"></a>

## Chaos::Softs::FDeformableSolver::RemoveProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 169 · prototype

```
void Chaos::Softs::FDeformableSolver::RemoveProxy(FThreadingProxy * InObject)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396090)

<a id="sym-1404396"></a>

## Chaos::Softs::FDeformableSolver::PullOutputPackage

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 170 · prototype

```
TUniquePtr<FDeformablePackage> Chaos::Softs::FDeformableSolver::PullOutputPackage()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396088)

<a id="sym-1404397"></a>

## Chaos::Softs::FDeformableSolver::PushInputPackage

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 171 · prototype

```
void Chaos::Softs::FDeformableSolver::PushInputPackage(int32 Frame,FDeformableDataMap && InPackage)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396081)

<a id="sym-1404398"></a>

## Chaos::Softs::FDeformableSolver::PushRestartPackage

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 172 · prototype

```
void Chaos::Softs::FDeformableSolver::PushRestartPackage(int32 InFrame,FDeformableDataMap && InPackage)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396083)

<a id="sym-1404399"></a>

## Chaos::Softs::FDeformableSolver::GetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 174 · function

```
const FDeformableSolverProperties & Chaos::Softs::FDeformableSolver::GetProperties() const
```

Границы Ctags · строки 174–174

```
174 Возвращает Property
```

<a id="sym-1404400"></a>

## Chaos::Softs::FDeformableSolver::ResetGaussSeidelVariables

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolver.h, строка 175 · prototype

```
void Chaos::Softs::FDeformableSolver::ResetGaussSeidelVariables()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396077)

<a id="sym-1404401"></a>

## Chaos::Softs::FThreadingProxy::FThreadingProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 31 · function

```
Chaos::Softs::FThreadingProxy::FThreadingProxy(const UObject * InOwner=nullptr,FName InTypeName=FName ())
```

AST · строки 31–34

```
32 Инициализирует — : Owner(InOwner) , TypeName(InTypeName)
34 Пустое тело функции.
```

<a id="sym-1404402"></a>

## Chaos::Softs::FThreadingProxy::~FThreadingProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 35 · prototype

```
Chaos::Softs::FThreadingProxy::~FThreadingProxy()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1404403"></a>

## Chaos::Softs::FThreadingProxy::BaseTypeName

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 37 · function

```
FName Chaos::Softs::FThreadingProxy::BaseTypeName() const
```

AST · строки 37–37

```
37 Возвращает TypeName
```

<a id="sym-1404404"></a>

## Chaos::Softs::FThreadingProxy::As

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 40 · function

```
T * Chaos::Softs::FThreadingProxy::As()
```

AST · строки 40–40

```
40 Возвращает T::TypeName().IsEqual(BaseTypeName()) ? (T*)this : nullptr
```

<a id="sym-1404405"></a>

## Chaos::Softs::FThreadingProxy::As

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 43 · function

```
T * Chaos::Softs::FThreadingProxy::As() const
```

AST · строки 43–43

```
43 Возвращает T::TypeName().IsEqual(BaseTypeName()) ? (T*)this : nullptr
```

<a id="sym-1404406"></a>

## Chaos::Softs::FThreadingProxy::GetOwner

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 45 · function

```
const UObject * Chaos::Softs::FThreadingProxy::GetOwner() const
```

AST · строки 45–45

```
45 Возвращает Owner
```

<a id="sym-1404407"></a>

## Chaos::Softs::FThreadingProxy::FBuffer::FBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 54 · function

```
Chaos::Softs::FThreadingProxy::FBuffer::FBuffer(const FThreadingProxy & Ref)
```

AST · строки 54–56

```
55 Инициализирует — : Owner(Ref.GetOwner()) , TypeName(Ref.BaseTypeName())
56 Пустое тело функции.
```

<a id="sym-1404408"></a>

## Chaos::Softs::FThreadingProxy::FBuffer::FBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 58 · function

```
Chaos::Softs::FThreadingProxy::FBuffer::FBuffer(const UObject * InOwner,FName InTypeName)
```

AST · строки 58–60

```
59 Инициализирует — : Owner(InOwner) , TypeName(InTypeName)
60 Пустое тело функции.
```

<a id="sym-1404409"></a>

## Chaos::Softs::FThreadingProxy::FBuffer::~FBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 61 · prototype

```
Chaos::Softs::FThreadingProxy::FBuffer::~FBuffer()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1404410"></a>

## Chaos::Softs::FThreadingProxy::FBuffer::BaseTypeName

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 63 · function

```
FName Chaos::Softs::FThreadingProxy::FBuffer::BaseTypeName() const
```

AST · строки 63–63

```
63 Возвращает TypeName
```

<a id="sym-1404411"></a>

## Chaos::Softs::FThreadingProxy::FBuffer::As

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 66 · function

```
T * Chaos::Softs::FThreadingProxy::FBuffer::As()
```

AST · строки 66–66

```
66 Возвращает T::Source::TypeName().IsEqual(BaseTypeName()) ? (T*)this : nullptr
```

<a id="sym-1404412"></a>

## Chaos::Softs::FThreadingProxy::FBuffer::As

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 69 · function

```
T * Chaos::Softs::FThreadingProxy::FBuffer::As() const
```

AST · строки 69–69

```
69 Возвращает T::Source::TypeName().IsEqual(BaseTypeName()) ? (T*)this : nullptr
```

<a id="sym-1404413"></a>

## Chaos::Softs::FFleshThreadingProxy::FFleshThreadingProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 95 · function

```
Chaos::Softs::FFleshThreadingProxy::FFleshThreadingProxy(UObject * InOwner,const FTransform & InWorldToComponentXf,const FTransform & InComponentToBoneXf,const ChaosDeformableSimSpace InSimSpace,TSharedRef<const FManagedArrayCollection> InRest,const FManagedArrayCollection & InDynamic)
```

AST · строки 95–114

```
102 Инициализирует — : Super(InOwner, TypeName()) , WorldToComponentXf(InWorldToComponentXf) , ComponentToBoneXf(InComponentToBoneXf) , Rest(InRest) , Dynamic(InDynamic) , SimSpace(InSimSpace)
109 Записывает в ComponentToWorldXf значение FTransform(WorldToComponentXf.ToMatrixWithScale().Inverse())
110 Если (SimSpace == ChaosDeformableSimSpace::Bone)
112   Записывает в BoneToComponentXf значение FTransform(ComponentToBoneXf.ToMatrixWithScale().Inverse())
```

<a id="sym-1404414"></a>

## Chaos::Softs::FFleshThreadingProxy::~FFleshThreadingProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 115 · prototype

```
Chaos::Softs::FFleshThreadingProxy::~FFleshThreadingProxy()
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1404415"></a>

## Chaos::Softs::FFleshThreadingProxy::TypeName

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 117 · function

```
FName Chaos::Softs::FFleshThreadingProxy::TypeName()
```

Возвращает результат FName с аргументами "Flesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает FName("Flesh")
```

<a id="sym-1404416"></a>

## Chaos::Softs::FFleshThreadingProxy::CanSimulate

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 119 · function

```
bool Chaos::Softs::FFleshThreadingProxy::CanSimulate() const
```

AST · строки 119–122

```
121 Возвращает Rest->NumElements(FGeometryCollection::VerticesGroup) > 0
```

<a id="sym-1404417"></a>

## Chaos::Softs::FFleshThreadingProxy::IsBoneSpace

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 124 · function

```
bool Chaos::Softs::FFleshThreadingProxy::IsBoneSpace() const
```

Результат определяет оператор == для левого операнда SimSpace и правого операнда ChaosDeformableSimSpace::Bone.

AST · строки 124–127

```
126 Возвращает SimSpace == ChaosDeformableSimSpace::Bone
```

<a id="sym-1404418"></a>

## Chaos::Softs::FFleshThreadingProxy::SetIsCached

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 129 · function

```
void Chaos::Softs::FFleshThreadingProxy::SetIsCached(bool bInIsCached)
```

Выполняет присваивание bIsCached из bInIsCached. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–129

```
129 Записывает в bIsCached значение bInIsCached
```

<a id="sym-1404419"></a>

## Chaos::Softs::FFleshThreadingProxy::GetIsCached

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 130 · function

```
bool Chaos::Softs::FFleshThreadingProxy::GetIsCached() const
```

AST · строки 130–130

```
130 Возвращает bIsCached
```

<a id="sym-1404420"></a>

## Chaos::Softs::FFleshThreadingProxy::UpdateSimSpace

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 133 · function

```
void Chaos::Softs::FFleshThreadingProxy::UpdateSimSpace(const FTransform & InWorldToComponentXf,const FTransform & InComponentToBoneXf)
```

AST · строки 133–145

```
135 Записывает в WorldToComponentXf значение InWorldToComponentXf
136 Записывает в ComponentToWorldXf значение FTransform(WorldToComponentXf.ToMatrixWithScale().Inverse())
137 Если (SimSpace == ChaosDeformableSimSpace::Bone)
139   Записывает в PrevComponentToBoneXf значение ComponentToBoneXf
140   Записывает в PrevBoneToComponentXf значение BoneToComponentXf
142   Записывает в ComponentToBoneXf значение InComponentToBoneXf
143   Записывает в BoneToComponentXf значение FTransform(ComponentToBoneXf.ToMatrixWithScale().Inverse())
```

<a id="sym-1404421"></a>

## Chaos::Softs::FFleshThreadingProxy::GetInitialPointsTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 149 · function

```
const FTransform & Chaos::Softs::FFleshThreadingProxy::GetInitialPointsTransform() const
```

Границы Ctags · строки 149–166

```
151 Выбор ветви — switch (SimSpace)
153   Ветка ChaosDeformableSimSpace::World
155     Возвращает WorldToComponentXf
156   Ветка ChaosDeformableSimSpace::ComponentXf
158     Возвращает FTransform::Identity
159   Ветка ChaosDeformableSimSpace::Bone
162     Возвращает BoneToComponentXf
163   Ветка default
164     Возвращает FTransform::Identity
```

<a id="sym-1404422"></a>

## Chaos::Softs::FFleshThreadingProxy::GetCurrentPointsTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 168 · function

```
const FTransform & Chaos::Softs::FFleshThreadingProxy::GetCurrentPointsTransform() const
```

Границы Ctags · строки 168–181

```
170 Выбор ветви — switch (SimSpace)
172   Ветка ChaosDeformableSimSpace::World
173     Возвращает WorldToComponentXf
174   Ветка ChaosDeformableSimSpace::ComponentXf
175     Возвращает FTransform::Identity
176   Ветка ChaosDeformableSimSpace::Bone
177     Возвращает BoneToComponentXf
178   Ветка default
179     Возвращает FTransform::Identity
```

<a id="sym-1404423"></a>

## Chaos::Softs::FFleshThreadingProxy::GetPreviousPointsTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 183 · function

```
const FTransform & Chaos::Softs::FFleshThreadingProxy::GetPreviousPointsTransform() const
```

Границы Ctags · строки 183–196

```
185 Выбор ветви — switch (SimSpace)
187   Ветка ChaosDeformableSimSpace::World
188     Возвращает WorldToComponentXf
189   Ветка ChaosDeformableSimSpace::ComponentXf
190     Возвращает FTransform::Identity
191   Ветка ChaosDeformableSimSpace::Bone
192     Возвращает PrevBoneToComponentXf
193   Ветка default
194     Возвращает FTransform::Identity
```

<a id="sym-1404424"></a>

## Chaos::Softs::FFleshThreadingProxy::RotateWorldSpaceVector

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 198 · function

```
Chaos::TVector<Chaos::FRealSingle,3> Chaos::Softs::FFleshThreadingProxy::RotateWorldSpaceVector(const Chaos::TVector<Chaos::FRealSingle,3> & Dir) const
```

AST · строки 198–217

```
200 Выбор ветви — switch (SimSpace)
202   Ветка ChaosDeformableSimSpace::World
203     Возвращает Dir
204   Ветка ChaosDeformableSimSpace::ComponentXf
206     Возвращает Chaos::TVector<Chaos::FRealSingle, 3>( ComponentToWorldXf.TransformVectorNoScale(FVector(Dir[0], Dir[1], Dir[2])))
209   Ветка ChaosDeformableSimSpace::Bone
211     Объявляет — FVector Tmp = ComponentToWorldXf.TransformVectorNoScale(FVector(Dir[0], Dir[1], Dir[2]));
212     Возвращает Chaos::TVector<Chaos::FRealSingle, 3>(ComponentToBoneXf.TransformVectorNoScale(Tmp))
214   Ветка default
215     Возвращает Dir
```

<a id="sym-1404425"></a>

## Chaos::Softs::FFleshThreadingProxy::GetFinalTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 221 · function

```
FTransform Chaos::Softs::FFleshThreadingProxy::GetFinalTransform() const
```

AST · строки 221–234

```
223 Выбор ветви — switch (SimSpace)
225   Ветка ChaosDeformableSimSpace::World
226     Возвращает ComponentToWorldXf
227   Ветка ChaosDeformableSimSpace::ComponentXf
228     Возвращает FTransform::Identity
229   Ветка ChaosDeformableSimSpace::Bone
230     Возвращает ComponentToBoneXf
231   Ветка default
232     Возвращает FTransform::Identity
```

<a id="sym-1404426"></a>

## Chaos::Softs::FFleshThreadingProxy::SetSolverParticleRange

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 236 · function

```
void Chaos::Softs::FFleshThreadingProxy::SetSolverParticleRange(int32 InStart,int32 InRange)
```

AST · строки 236–239

```
238 Записывает в SolverParticleRange значение Chaos::FRange(InStart, InRange)
```

<a id="sym-1404427"></a>

## Chaos::Softs::FFleshThreadingProxy::GetSolverParticleRange

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 241 · function

```
const Chaos::FRange & Chaos::Softs::FFleshThreadingProxy::GetSolverParticleRange() const
```

Границы Ctags · строки 241–244

```
243 Возвращает SolverParticleRange
```

<a id="sym-1404428"></a>

## Chaos::Softs::FFleshThreadingProxy::GetDynamicCollection

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 246 · function

```
FManagedArrayCollection & Chaos::Softs::FFleshThreadingProxy::GetDynamicCollection()
```

Границы Ctags · строки 246–246

```
246 Возвращает Dynamic
```

<a id="sym-1404429"></a>

## Chaos::Softs::FFleshThreadingProxy::GetDynamicCollection

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 247 · function

```
const FManagedArrayCollection & Chaos::Softs::FFleshThreadingProxy::GetDynamicCollection() const
```

Границы Ctags · строки 247–247

```
247 Возвращает Dynamic
```

<a id="sym-1404430"></a>

## Chaos::Softs::FFleshThreadingProxy::GetRestCollection

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 248 · function

```
const FManagedArrayCollection & Chaos::Softs::FFleshThreadingProxy::GetRestCollection() const
```

Границы Ctags · строки 248–248

```
248 Возвращает *Rest
```

<a id="sym-1404431"></a>

## Chaos::Softs::FFleshThreadingProxy::FFleshInputBuffer::FFleshInputBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 257 · function

```
Chaos::Softs::FFleshThreadingProxy::FFleshInputBuffer::FFleshInputBuffer(const FManagedArrayCollection && InSimulationCollection,const FTransform & InWorldToComponentXf,const FTransform & InComponentToBoneXf,const int32 InSimSpaceBoneIndex,const bool InbEnableGravity,const float InStiffnessMultiplier,const float InDampingMultiplier,const float InMassMultiplier,const float InInCompressibilityMultiplier,const float InInflationMultiplier,const UObject * InOwner=nullptr)
```

AST · строки 257–282

```
269 Инициализирует — : Super(InOwner, FFleshThreadingProxy::TypeName()) , SimulationCollection(InSimulationCollection) , WorldToComponentXf(InWorldToComponentXf) , ComponentToBoneXf(InComponentToBoneXf) , Transforms(TArray<FTransform>()) , RestTransforms(TArray<FTransform>()) , bEnableGravity(InbEnableGravity) , StiffnessMultiplier(InStiffnessMultiplier) , DampingMultiplier(InDampingMultiplier) , MassMultiplier(InMassMultiplier) , IncompressibilityMultiplier(InInCompressibilityMultiplier) , InflationMultiplier(InInflationMultiplier) , SimSpaceBoneIndex(InSimSpaceBoneIndex)
282 Пустое тело функции.
```

<a id="sym-1404432"></a>

## Chaos::Softs::FFleshThreadingProxy::FFleshInputBuffer::FFleshInputBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 284 · function

```
Chaos::Softs::FFleshThreadingProxy::FFleshInputBuffer::FFleshInputBuffer(const FManagedArrayCollection && InSimulationCollection,const FTransform & InWorldToComponentXf,const FTransform & InComponentToBoneXf,const int32 InSimSpaceBoneIndex,const TArray<FTransform> && InTransforms,const TArray<FTransform> && InRestTransforms,const bool InbEnableGravity,const float InStiffnessMultiplier,const float InDampingMultiplier,const float InMassMultiplier,const float InInCompressibilityMultiplier,const float InInflationMultiplier,const UObject * InOwner=nullptr)
```

AST · строки 284–311

```
298 Инициализирует — : Super(InOwner, FFleshThreadingProxy::TypeName()) , SimulationCollection(InSimulationCollection) , WorldToComponentXf(InWorldToComponentXf) , ComponentToBoneXf(InComponentToBoneXf) , Transforms(InTransforms) , RestTransforms(InRestTransforms) , bEnableGravity(InbEnableGravity) , StiffnessMultiplier(InStiffnessMultiplier) , DampingMultiplier(InDampingMultiplier) , MassMultiplier(InMassMultiplier) , IncompressibilityMultiplier(InInCompressibilityMultiplier) , InflationMultiplier(InInflationMultiplier) , SimSpaceBoneIndex(InSimSpaceBoneIndex)
311 Пустое тело функции.
```

<a id="sym-1404433"></a>

## Chaos::Softs::FFleshThreadingProxy::FFleshInputBuffer::FFleshInputBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 313 · function

```
Chaos::Softs::FFleshThreadingProxy::FFleshInputBuffer::FFleshInputBuffer(const FManagedArrayCollection && InSimulationCollection,const FTransform & InWorldToComponentXf,const FTransform & InComponentToBoneXf,const int32 InSimSpaceBoneIndex,const TArray<FTransform> && InTransforms,const TArray<FTransform> && InRestTransforms,const bool InbEnableGravity,const float InStiffnessMultiplier,const float InDampingMultiplier,const float InMassMultiplier,const float InInCompressibilityMultiplier,const float InInflationMultiplier,const TArray<int32> && InMuscleIndices,const TArray<float> && InMuscleActivation,const UObject * InOwner=nullptr)
```

AST · строки 313–344

```
329 Инициализирует — : Super(InOwner, FFleshThreadingProxy::TypeName()) , SimulationCollection(InSimulationCollection) , WorldToComponentXf(InWorldToComponentXf) , ComponentToBoneXf(InComponentToBoneXf) , Transforms(InTransforms) , RestTransforms(InRestTransforms) , bEnableGravity(InbEnableGravity) , StiffnessMultiplier(InStiffnessMultiplier) , DampingMultiplier(InDampingMultiplier) , MassMultiplier(InMassMultiplier) , IncompressibilityMultiplier(InInCompressibilityMultiplier) , InflationMultiplier(InInflationMultiplier) , SimSpaceBoneIndex(InSimSpaceBoneIndex) , MuscleIndices(InMuscleIndices) , MuscleActivation(InMuscleActivation)
344 Пустое тело функции.
```

<a id="sym-1404434"></a>

## Chaos::Softs::FFleshThreadingProxy::FFleshInputBuffer::~FFleshInputBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 346 · prototype

```
Chaos::Softs::FFleshThreadingProxy::FFleshInputBuffer::~FFleshInputBuffer()
```

Явное объявление · строки 346–346

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1404435"></a>

## Chaos::Softs::FFleshThreadingProxy::FFleshOutputBuffer::FFleshOutputBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 372 · function

```
Chaos::Softs::FFleshThreadingProxy::FFleshOutputBuffer::FFleshOutputBuffer(const Source & Ref)
```

AST · строки 372–378

```
373 Инициализирует — : Super(Ref)
376 Вызывает Dynamic.AddAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup)
377 Вызывает Dynamic.CopyMatchingAttributesFrom(Ref.GetDynamicCollection())
```

<a id="sym-1404436"></a>

## Chaos::Softs::FFleshThreadingProxy::FFleshOutputBuffer::~FFleshOutputBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 379 · prototype

```
Chaos::Softs::FFleshThreadingProxy::FFleshOutputBuffer::~FFleshOutputBuffer()
```

Явное объявление · строки 379–379

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1404437"></a>

## Chaos::Softs::FFleshThreadingProxy::FFleshRestartBuffer::FFleshRestartBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 390 · function

```
Chaos::Softs::FFleshThreadingProxy::FFleshRestartBuffer::FFleshRestartBuffer(const FManagedArrayCollection & InDynamicCollection,const UObject * InOwner=nullptr)
```

AST · строки 390–396

```
392 Инициализирует — : Super(InOwner, FFleshThreadingProxy::TypeName())
394 Вызывает Dynamic.AddAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup)
395 Вызывает Dynamic.CopyMatchingAttributesFrom(InDynamicCollection)
```

<a id="sym-1404438"></a>

## Chaos::Softs::FFleshThreadingProxy::FFleshRestartBuffer::~FFleshRestartBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverProxy.h, строка 397 · prototype

```
Chaos::Softs::FFleshThreadingProxy::FFleshRestartBuffer::~FFleshRestartBuffer()
```

Явное объявление · строки 397–397

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1404439"></a>

## Chaos::Softs::FDeformableSolverProperties::FDeformableSolverProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverTypes.h, строка 18 · function

```
Chaos::Softs::FDeformableSolverProperties::FDeformableSolverProperties()
```

AST · строки 18–52

```
19 Инициализирует — : FDeformableSolverProperties( /* InNumSolverSubSteps */ 2, /* InNumSolverIterations */ 5, /* InFixTimeStep */ false, /* InTimeStepSize */ (FSolverReal)0.05, /* InCacheToFile */ false, /* InbEnableKinematics */ true, /* InbUseFloor */ true, /* InbUseGridBasedConstraints */ false, /* InGridDx */ (FSolverReal)1.0, /* InbDoQuasistatics */ false, /* InbDoBlended */ false, /* InBlendedZeta */ (FSolverReal)0.1, /* InbEnableGravity */ true, /* InbEnableCorotatedConstraints */ true, /* InbEnablePositionTargets */ true, /* InbUseGaussSeidelConstraints */ false, /* InbUseSOR */ true, /* InOmegaSOR */ (FSolverReal)1.6, /* InbUseGSNeohookean */ false, /* InbDoSpringCollision */ false, /* InbDoInComponentSpringCollision */ false, /* InNRingExcluded */ 1, /* InSpringCollisionSearchRadius */ (FSolverReal)0, /* InSpringCollisionStiffness */ (FSolverReal)500.0, /* InbAllowSliding */ true, /* InbDoSphereRepulsion */ false, /* InSphereRepulsionRadius */ (FSolverReal)0, /* InSphereRepulsionStiffness */ (FSolverReal)500.0, /* InbDoLengthBasedMuscleActivation */ false, /* InbOverrideMuscleActivationWithAnimatedCurves */ false, /* InbCollideWithFullMesh */ false, /* InbEnableDynamicSprings */ true)
52 Пустое тело функции.
```

<a id="sym-1404440"></a>

## Chaos::Softs::FDeformableSolverProperties::FDeformableSolverProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverTypes.h, строка 54 · function

```
Chaos::Softs::FDeformableSolverProperties::FDeformableSolverProperties(int32 InNumSolverSubSteps,int32 InNumSolverIterations,bool InFixTimeStep,FSolverReal InTimeStepSize,bool InCacheToFile,bool InbEnableKinematics,bool InbUseFloor,bool InbUseGridBasedConstraints,FSolverReal InGridDx,bool InbDoQuasistatics,bool InbDoBlended,FSolverReal InBlendedZeta,bool InbEnableGravity,bool InbEnableCorotatedConstraints,bool InbEnablePositionTargets,bool InbUseGaussSeidelConstraints,bool InbUseSOR,FSolverReal InOmegaSOR,bool InbUseGSNeohookean,bool InbDoSpringCollision,bool InbDoInComponentSpringCollision,int32 InNRingExcluded,FSolverReal InSpringCollisionSearchRadius,FSolverReal InSpringCollisionStiffness,bool InbAllowSliding,bool InbDoSphereRepulsion,FSolverReal InSphereRepulsionRadius,FSolverReal InSphereRepulsionStiffness,bool InbDoLengthBasedMuscleActivation,bool InbOverrideMuscleActivationWithAnimatedCurves,bool InbCollideWithFullMesh,bool InbEnableDynamicSprings)
```

AST · строки 54–119

```
87 Инициализирует — : NumSolverSubSteps(InNumSolverSubSteps) , NumSolverIterations(InNumSolverIterations) , FixTimeStep(InFixTimeStep) , TimeStepSize(InTimeStepSize) , CacheToFile(InCacheToFile) , bEnableKinematics(InbEnableKinematics) , bUseFloor(InbUseFloor) , bUseGridBasedConstraints(InbUseGridBasedConstraints) , GridDx(InGridDx) , bDoQuasistatics(InbDoQuasistatics) , bDoBlended(InbDoBlended) , BlendedZeta(InBlendedZeta) , bEnableGravity(InbEnableGravity) , bEnableCorotatedConstraints(InbEnableCorotatedConstraints) , bEnablePositionTargets(InbEnablePositionTargets) , bUseGaussSeidelConstraints(InbUseGaussSeidelConstraints) , bUseSOR(InbUseSOR) , OmegaSOR(InOmegaSOR) , bUseGSNeohookean(InbUseGSNeohookean) , bDoSpringCollision(InbDoSpringCollision) , bDoInComponentSpringCollision(InbDoInComponentSpringCollision) , NRingExcluded(InNRingExcluded) , SpringCollisionSearchRadius(InSpringCollisionSearchRadius) , SpringCollisionStiffness(InSpringCollisionStiffness) , bAllowSliding(InbAllowSliding) , bDoSphereRepulsion(InbDoSphereRepulsion) , SphereRepulsionRadius(InSphereRepulsionRadius) , SphereRepulsionStiffness(InSphereRepulsionStiffness) , bDoLengthBasedMuscleActivation(InbDoLengthBasedMuscleActivation) , bOverrideMuscleActivationWithAnimatedCurves(InbOverrideMuscleActivationWithAnimatedCurves) , bCollideWithFullMesh(InbCollideWithFullMesh) , bEnableDynamicSprings(InbEnableDynamicSprings)
119 Пустое тело функции.
```

<a id="sym-1404441"></a>

## Chaos::Softs::FDeformablePackage::FDeformablePackage

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverTypes.h, строка 161 · function

```
Chaos::Softs::FDeformablePackage::FDeformablePackage()
```

AST · строки 161–162

```
162 Пустое тело функции.
```

<a id="sym-1404442"></a>

## Chaos::Softs::FDeformablePackage::FDeformablePackage

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverTypes.h, строка 164 · function

```
Chaos::Softs::FDeformablePackage::FDeformablePackage(int32 InFrame,FDeformableDataMap && InMap)
```

AST · строки 164–167

```
165 Инициализирует — : Frame(InFrame) , ObjectMap(InMap)
167 Пустое тело функции.
```

<a id="sym-1404443"></a>

## Chaos::Softs::FGameThreadAccessor::FGameThreadAccessor

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverTypes.h, строка 182 · function

```
Chaos::Softs::FGameThreadAccessor::FGameThreadAccessor()
```

AST · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-1404444"></a>

## Chaos::Softs::FPhysicsThreadAccessor::FPhysicsThreadAccessor

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverTypes.h, строка 195 · function

```
Chaos::Softs::FPhysicsThreadAccessor::FPhysicsThreadAccessor()
```

AST · строки 195–195

```
195 Пустое тело функции.
```

<a id="sym-1404445"></a>

## Chaos::Softs::FDeformableDebugParams::IsDebugDrawingEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/ChaosDeformableSolverTypes.h, строка 207 · function

```
bool Chaos::Softs::FDeformableDebugParams::IsDebugDrawingEnabled()
```

AST · строки 207–215

```
209 Ветка препроцессора — #if WITH_EDITOR
211   Возвращает Chaos::FDebugDrawQueue::GetInstance().IsDebugDrawingEnabled()
212   Ветка препроцессора — #else
213     Возвращает false
```

<a id="sym-1404446"></a>

## Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::FGaussSeidelCorotatedTriangleConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedCodimensionalConstraints.h, строка 21 · prototype

```
Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::FGaussSeidelCorotatedTriangleConstraints(const FSolverParticlesRange & InParticles,const TArray<TVector<int32,3>> & InMesh,const bool bRecordMetricIn=true,const FSolverReal & EMesh=(FSolverReal)10.0,const FSolverReal & NuMesh=(FSolverReal).3)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396126)

<a id="sym-1404447"></a>

## Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::FGaussSeidelCorotatedTriangleConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedCodimensionalConstraints.h, строка 28 · function

```
Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::FGaussSeidelCorotatedTriangleConstraints(const FSolverParticles & InParticles,const TArray<TVector<int32,3>> & InMesh,const bool bRecordMetricIn=true,const FSolverReal & EMesh=(FSolverReal)10.0,const FSolverReal & NuMesh=(FSolverReal).3)
```

AST · строки 28–37

```
34 Инициализирует — : FGaussSeidelCorotatedTriangleConstraints( FSolverParticlesRange(InParticles), InMesh, bRecordMetricIn, EMesh, NuMesh)
37 Пустое тело функции.
```

<a id="sym-1404448"></a>

## Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::FGaussSeidelCorotatedTriangleConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedCodimensionalConstraints.h, строка 39 · prototype

```
Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::FGaussSeidelCorotatedTriangleConstraints(const FSolverParticlesRange & InParticles,const TArray<TVector<int32,3>> & InMesh,const TArray<FSolverReal> & EMeshArray,const FSolverReal & NuMesh=(FSolverReal).3)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396127)

<a id="sym-1404449"></a>

## Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::FGaussSeidelCorotatedTriangleConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedCodimensionalConstraints.h, строка 45 · function

```
Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::FGaussSeidelCorotatedTriangleConstraints(const FSolverParticles & InParticles,const TArray<TVector<int32,3>> & InMesh,const TArray<FSolverReal> & EMeshArray,const FSolverReal & NuMesh=(FSolverReal).3)
```

AST · строки 45–53

```
50 Инициализирует — : FGaussSeidelCorotatedTriangleConstraints( FSolverParticlesRange(InParticles), InMesh, EMeshArray, NuMesh)
53 Пустое тело функции.
```

<a id="sym-1404450"></a>

## Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::~FGaussSeidelCorotatedTriangleConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedCodimensionalConstraints.h, строка 55 · prototype

```
Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::~FGaussSeidelCorotatedTriangleConstraints()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1404451"></a>

## Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::GetConstraintsArray

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedCodimensionalConstraints.h, строка 57 · prototype

```
TArray<TArray<int32>> Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::GetConstraintsArray() const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396130)

<a id="sym-1404452"></a>

## Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::AddHyperelasticResidualAndHessian

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedCodimensionalConstraints.h, строка 59 · prototype

```
void Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::AddHyperelasticResidualAndHessian(const FSolverParticlesRange & Particles,const int32 ElementIndex,const int32 ElementIndexLocal,const FSolverReal Dt,TVec3<FSolverReal> & ParticleResidual,Chaos::PMatrix<FSolverReal,3,3> & ParticleHessian)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396135)

<a id="sym-1404453"></a>

## Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::Ds

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedCodimensionalConstraints.h, строка 63 · prototype

```
PMatrix<FSolverReal,3,2> Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::Ds(const int32 ElemIdx,const FSolverParticlesRange & InParticles) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396128)

<a id="sym-1404454"></a>

## Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::F

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedCodimensionalConstraints.h, строка 65 · prototype

```
PMatrix<FSolverReal,3,2> Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::F(const int32 ElemIdx,const FSolverParticlesRange & InParticles) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396129)

<a id="sym-1404455"></a>

## Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::ComputeNodalMass

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedCodimensionalConstraints.h, строка 67 · prototype

```
void Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::ComputeNodalMass(const FSolverReal InDensity,const int32 NumParticles,TArray<FSolverReal> & NodalMass) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396131)

<a id="sym-1404456"></a>

## Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::InitializeCodimensionData

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedCodimensionalConstraints.h, строка 69 · prototype

```
void Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::InitializeCodimensionData(const FSolverParticlesRange & Particles)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396132)

<a id="sym-1404457"></a>

## Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::SafeRecip

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedCodimensionalConstraints.h, строка 71 · function

```
FSolverReal Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::SafeRecip(const FSolverReal Len,const FSolverReal Fallback)
```

AST · строки 71–78

```
73 Если (Len > (FSolverReal)UE_SMALL_NUMBER)
75   Возвращает (FSolverReal)1. / Len
77 Возвращает Fallback
```

<a id="sym-1404458"></a>

## Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::SymSchur2D

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedCodimensionalConstraints.h, строка 80 · function

```
void Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::SymSchur2D(const FSolverReal Aqq,const FSolverReal App,const FSolverReal Apq,FSolverReal & C,FSolverReal & S)
```

AST · строки 80–112

```
92 Если (Apq != 0)
94   Объявляет — FSolverReal Tau = FSolverReal(0.5) * (Aqq - App) / Apq;
95   Объявляет — FSolverReal T;
96   Если (Tau >= 0)
98     Записывает в T значение FSolverReal(1) / (Tau + FMath::Sqrt((FSolverReal)1. + Tau * Tau))
100   Иначе
102     Записывает в T значение FSolverReal(-1) / (-Tau + FMath::Sqrt((FSolverReal)1. + Tau * Tau))
104   Записывает в C значение FSolverReal(1) / FMath::Sqrt((FSolverReal)1. + T * T)
105   Записывает в S значение T * C
107 Иначе
109   Записывает в C значение (FSolverReal)1.
110   Записывает в S значение (FSolverReal)0.
```

<a id="sym-1404459"></a>

## Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::Jacobi

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedCodimensionalConstraints.h, строка 114 · function

```
void Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::Jacobi(const PMatrix<FSolverReal,2,2> & B,PMatrix<FSolverReal,2,2> & D,PMatrix<FSolverReal,2,2> & V)
```

AST · строки 114–125

```
116 Объявляет — FSolverReal C, S;
117 Вызывает SymSchur2D(B.M[3], B.M[0], B.M[1], C, S)
119 Записывает в V.M[0] значение C
120 Записывает в V.M[1] значение -S
121 Записывает в V.M[2] значение S
122 Записывает в V.M[3] значение C
124 Записывает в D значение V.GetTransposed() * B * V
```

<a id="sym-1404460"></a>

## Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::ComputeR

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedCodimensionalConstraints.h, строка 127 · prototype

```
PMatrix<FSolverReal,3,2> Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::ComputeR(const PMatrix<FSolverReal,3,2> & Fe)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396133)

<a id="sym-1404461"></a>

## Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::ComputeRSimple

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedCodimensionalConstraints.h, строка 129 · prototype

```
PMatrix<FSolverReal,3,2> Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::ComputeRSimple(const PMatrix<FSolverReal,3,2> & InputMatrix)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396134)

<a id="sym-1404462"></a>

## Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::GramSchmidt

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedCodimensionalConstraints.h, строка 132 · function

```
Chaos::PMatrix<FSolverReal,3,2> Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::GramSchmidt(const Chaos::PMatrix<FSolverReal,3,2> & InputMatrix)
```

AST · строки 132–143

```
134 Объявляет — TVec3<FSolverReal> Col1(InputMatrix.M[0], InputMatrix.M[1], InputMatrix.M[2]), Col2(InputMatrix.M[3], InputMatrix.M[4], InputMatrix.M[5]);
135 Объявляет — const FSolverReal Col1Norm = Col1.Length();
136 Объявляет — const FSolverReal OneOverCol1Norm = SafeRecip(Col1Norm, 0.f);
137 Объявляет — TVec3<FSolverReal> Col1Normalized = Col1 * OneOverCol1Norm;
138 Объявляет — TVec3<FSolverReal> Col2Orthogonal = Col2 - TVec3<FSolverReal>::DotProduct(Col1Normalized, Col2) * Col1Normalized;
139 Объявляет — const FSolverReal Col2OrthogonalNorm = Col2Orthogonal.Length();
140 Объявляет — const FSolverReal OneOverCol2OrthogonalNorm = SafeRecip(Col2OrthogonalNorm, 0.f);
141 Обновляет Col2Orthogonal операцией *= с OneOverCol2OrthogonalNorm
142 Возвращает Chaos::PMatrix<FSolverReal, 3, 2>(Col1Normalized[0], Col1Normalized[1], Col1Normalized[2], Col2Orthogonal[0], Col2Orthogonal[1], Col2Orthogonal[2])
```

<a id="sym-1404463"></a>

## Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::ComputeFTF

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedCodimensionalConstraints.h, строка 145 · function

```
PMatrix<FSolverReal,2,2> Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::ComputeFTF(const PMatrix<FSolverReal,3,2> & InputMatrix)
```

AST · строки 145–150

```
147 Возвращает PMatrix<FSolverReal, 2, 2>(InputMatrix.M[0] * InputMatrix.M[0] + InputMatrix.M[1] * InputMatrix.M[1] + InputMatrix.M[2] * InputMatrix.M[2], InputMatrix.M[0] * InputMatrix.M[3] + InputMatrix.M[1] * InputMatrix.M[4] + InputMatrix.M[2] * InputMatrix.M[5], InputMatrix.M[3] * InputMatrix.M[3] + InputMatrix.M[4] * InputMatrix.M[4] + InputMatrix.M[5] * InputMatrix.M[5])
```

<a id="sym-1404464"></a>

## Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::dJdF32

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedCodimensionalConstraints.h, строка 153 · function

```
void Chaos::Softs::FGaussSeidelCorotatedTriangleConstraints::dJdF32(const PMatrix<FSolverReal,3,2> & F,PMatrix<FSolverReal,3,2> & dJ)
```

AST · строки 153–168

```
155 Объявляет — const PMatrix<FSolverReal, 2, 2> FTF = ComputeFTF(F);
156 Объявляет — const FSolverReal J2 = FTF.Determinant();
158 Объявляет — const PMatrix<FSolverReal, 2, 2> J2invT(FTF.M[3], -FTF.M[2], -FTF.M[1], FTF.M[0]);
160 Если (J2 > FSolverReal(0))
162   Записывает в dJ значение (FSolverReal(1) / FMath::Sqrt(J2)) * (F * J2invT)
164 Иначе
166   Записывает в dJ значение PMatrix<FSolverReal, 3, 2>(TVec3<FSolverReal>((FSolverReal)0.), TVec3<FSolverReal>((FSolverReal)0.))
```

<a id="sym-1404465"></a>

## Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::FGaussSeidelCorotatedTetrahedralConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedConstraints.h, строка 31 · prototype

```
Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::FGaussSeidelCorotatedTetrahedralConstraints(const FSolverParticlesRange & InParticles,const TArray<TVector<int32,4>> & InMesh,const TArray<FSolverReal> & EMeshArray,const TArray<FSolverReal> & NuMeshArray,TArray<FSolverReal> && AlphaJMeshArray,TArray<TArray<int32>> && IncidentElementsIn,TArray<TArray<int32>> && IncidentElementsLocalIn,const int32 ParticleStartIndexIn,const int32 ParticleEndIndexIn,const bool bDoQuasistaticsIn=false,const bool bDoSORIn=true,const FSolverReal InOmegaSOR=(FSolverReal)1.6,const FDeformableXPBDCorotatedParams & InParams=FDeformableXPBDCorotatedParams (),const FSolverReal & NuMesh=(FSolverReal).3,const bool bRecordMetricIn=false)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396137)

<a id="sym-1404466"></a>

## Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::FGaussSeidelCorotatedTetrahedralConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedConstraints.h, строка 48 · prototype

```
Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::FGaussSeidelCorotatedTetrahedralConstraints(const FSolverParticles & InParticles,const TArray<TVector<int32,4>> & InMesh,const TArray<FSolverReal> & EMeshArray,const TArray<FSolverReal> & NuMeshArray,TArray<FSolverReal> && AlphaJMeshArray,TArray<TArray<int32>> && IncidentElementsIn,TArray<TArray<int32>> && IncidentElementsLocalIn,const int32 ParticleStartIndexIn,const int32 ParticleEndIndexIn,const bool bDoQuasistaticsIn=false,const bool bDoSORIn=true,const FSolverReal InOmegaSOR=(FSolverReal)1.6,const FDeformableXPBDCorotatedParams & InParams=FDeformableXPBDCorotatedParams (),const FSolverReal & NuMesh=(FSolverReal).3,const bool bRecordMetricIn=false)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396136)

<a id="sym-1404467"></a>

## Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::~FGaussSeidelCorotatedTetrahedralConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedConstraints.h, строка 65 · prototype

```
Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::~FGaussSeidelCorotatedTetrahedralConstraints()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1404468"></a>

## Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedConstraints.h, строка 67 · prototype

```
void Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::Apply(FSolverParticlesRange & Particles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396138)

<a id="sym-1404469"></a>

## Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedConstraints.h, строка 69 · prototype

```
void Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::Apply(FSolverParticles & Particles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396140)

<a id="sym-1404470"></a>

## Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedConstraints.h, строка 71 · prototype

```
void Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::Init(const FSolverReal Dt,const FSolverParticlesRange & Particles) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396141)

<a id="sym-1404471"></a>

## Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedConstraints.h, строка 73 · prototype

```
void Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::Init(const FSolverReal Dt,const FSolverParticles & Particles) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396142)

<a id="sym-1404472"></a>

## Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedConstraints.h, строка 75 · function

```
void Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::Init() const
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1404473"></a>

## Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::GetIncidentElements

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedConstraints.h, строка 77 · function

```
TArray<TArray<int32>> & Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::GetIncidentElements()
```

Границы Ctags · строки 77–77

```
77 Возвращает IncidentElements
```

<a id="sym-1404474"></a>

## Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::GetIncidentElementsLocal

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedConstraints.h, строка 78 · function

```
TArray<TArray<int32>> & Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::GetIncidentElementsLocal()
```

Границы Ctags · строки 78–78

```
78 Возвращает IncidentElementsLocal
```

<a id="sym-1404475"></a>

## Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::GetMeshConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedConstraints.h, строка 79 · function

```
TArray<TVector<int32,4>> Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::GetMeshConstraints() const
```

AST · строки 79–79

```
79 Возвращает MeshConstraints
```

<a id="sym-1404476"></a>

## Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::SetParticlesPerColor

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedConstraints.h, строка 80 · function

```
void Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::SetParticlesPerColor(TArray<TArray<int32>> && InParticlesPerColor)
```

AST · строки 80–80

```
80 Записывает в ParticlesPerColor значение MoveTemp(InParticlesPerColor)
```

<a id="sym-1404477"></a>

## Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::GetMeshArray

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedConstraints.h, строка 82 · prototype

```
TArray<TArray<int32>> Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::GetMeshArray() const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396143)

<a id="sym-1404478"></a>

## Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::AddHyperelasticResidualAndHessian

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedConstraints.h, строка 84 · prototype

```
void Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::AddHyperelasticResidualAndHessian(const FSolverParticlesRange & Particles,const int32 ElementIndex,const int32 ElementIndexLocal,const FSolverReal Dt,TVec3<FSolverReal> & ParticleResidual,Chaos::PMatrix<FSolverReal,3,3> & ParticleHessian)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396148)

<a id="sym-1404479"></a>

## Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::InitColor

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedConstraints.h, строка 87 · prototype

```
void Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::InitColor(const FSolverParticlesRange & Particles)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396149)

<a id="sym-1404480"></a>

## Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::InitColor

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedConstraints.h, строка 88 · prototype

```
void Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::InitColor(const FSolverParticles & Particles)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396150)

<a id="sym-1404481"></a>

## Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::InitializeCorotatedLambdas

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedConstraints.h, строка 89 · prototype

```
void Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::InitializeCorotatedLambdas()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396151)

<a id="sym-1404482"></a>

## Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::ApplySOR

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedConstraints.h, строка 91 · prototype

```
void Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::ApplySOR(FSolverParticlesRange & Particles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396144)

<a id="sym-1404483"></a>

## Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::ComputePerParticleResidual

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedConstraints.h, строка 93 · prototype

```
Chaos::TVector<FSolverReal,3> Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::ComputePerParticleResidual(const int32 ParticleIdx,const int32 IncidentIndex,const FSolverParticlesRange & Particles,const FSolverReal Dt,const bool AddMass=true) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396146)

<a id="sym-1404484"></a>

## Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::ComputePerParticleCorotatedHessianSimple

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedConstraints.h, строка 96 · prototype

```
Chaos::PMatrix<FSolverReal,3,3> Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::ComputePerParticleCorotatedHessianSimple(const int32 ParticleIdx,const int32 IncidentIndex,const FSolverParticlesRange & Particles,const FSolverReal Dt,const bool AddMass=true) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396147)

<a id="sym-1404485"></a>

## Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::ComputeDeltax

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelCorotatedConstraints.h, строка 100 · prototype

```
TVector<FSolverReal,3> Chaos::Softs::FGaussSeidelCorotatedTetrahedralConstraints::ComputeDeltax(const int32 ParticleIdx,const int32 IncidentIndex,const FSolverParticlesRange & Particles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396156)

<a id="sym-1404486"></a>

## Chaos::Softs::FGaussSeidelDynamicSpringConstraints::FGaussSeidelDynamicSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelDynamicWeakConstraints.h, строка 33 · function

```
Chaos::Softs::FGaussSeidelDynamicSpringConstraints::FGaussSeidelDynamicSpringConstraints(const FDeformableXPBDWeightedSpringConstraintParams & InParams)
```

AST · строки 33–37

```
34 Инициализирует — : Base({}, {}, {}, {}, {}, {}, {}, InParams)
36 Вызывает ConstraintsData.AddArray(&Handles)
```

<a id="sym-1404487"></a>

## Chaos::Softs::FGaussSeidelDynamicSpringConstraints::~FGaussSeidelDynamicSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelDynamicWeakConstraints.h, строка 39 · function

```
Chaos::Softs::FGaussSeidelDynamicSpringConstraints::~FGaussSeidelDynamicSpringConstraints()
```

AST · строки 39–45

```
41 Перебор — for (GSConstraintHandle* Handle:Handles)
43   Операция — delete Handle
```

<a id="sym-1404488"></a>

## Chaos::Softs::FGaussSeidelDynamicSpringConstraints::AddSingleParticleTetrahedraConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelDynamicWeakConstraints.h, строка 47 · function

```
const GSConstraintHandle * Chaos::Softs::FGaussSeidelDynamicSpringConstraints::AddSingleParticleTetrahedraConstraint(const GeometryCollection::Facades::FTetrahedralFacade & InTargetGeom,const FSolverParticles & AllParticles,const GeometryCollection::Facades::TetrahedralParticleEmbedding & InIntersection,const int32 InConstraintIndex,const Chaos::FRange & SourceRange,const Chaos::FRange & TargetRange,const FSolverReal PositionTargetStiffness)
```

AST · строки 47–74

```
49 Объявляет — GSConstraintHandle* NewConstraintPtr = new GSConstraintHandle();
50 Записывает в NewConstraintPtr -> ConstraintIndex значение InConstraintIndex
51 Записывает в Handles[InConstraintIndex] значение NewConstraintPtr
53 Объявляет — const FIntVector4 TargetTet = InTargetGeom.Tetrahedron[InTargetGeom.TetrahedronStart[InIntersection.GeometryIndex] + InIntersection.TetrahedronIndex] + FIntVector4(TargetRange.Start);
55 Объявляет — FGaussSeidelSpringConstraintSingleData SingleConstraintData;
56 Записывает в SingleConstraintData.SingleIndices значение { InIntersection.ParticleIndex + SourceRange.Start }
57 Записывает в SingleConstraintData.SingleSecondIndices значение {TargetTet[0], TargetTet[1], TargetTet[2], TargetTet[3]}
58 Записывает в SingleConstraintData.SingleWeights значение {(FSolverReal)1.}
59 Записывает в SingleConstraintData.SingleSecondWeights значение {InIntersection.BarycentricWeights[0], InIntersection.BarycentricWeights[1], InIntersection.BarycentricWeights[2], InIntersection.BarycentricWeights[3]}
60 Записывает в SingleConstraintData.bIsAnisotropic значение false
61 Записывает в SingleConstraintData.SingleNormal значение TVec3<FSolverReal>((FSolverReal)0.)
62 Объявляет — float ConstraintStiffness = 0.f;
63 Цикл — for (int32 k = 0; k < 4; k++)
65   Обновляет ConstraintStiffness операцией += с SingleConstraintData.SingleSecondWeights[k] * PositionTargetStiffness * AllParticles.M(TargetTet[k])
67 Обновляет ConstraintStiffness операцией += с PositionTargetStiffness * AllParticles.M(SingleConstraintData.SingleIndices[0])
68 Записывает в SingleConstraintData.SingleStiffness значение (FSolverReal)ConstraintStiffness
70 Вызывает ConstraintsData.SetSingleConstraint(SingleConstraintData, InConstraintIndex)
72 Возвращает NewConstraintPtr
```

<a id="sym-1404489"></a>

## Chaos::Softs::FGaussSeidelDynamicSpringConstraints::RemoveSingleConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelDynamicWeakConstraints.h, строка 76 · function

```
void Chaos::Softs::FGaussSeidelDynamicSpringConstraints::RemoveSingleConstraint(const GSConstraintHandle * DeletedSingleConstraint)
```

AST · строки 76–118

```
78 Объявляет — const int32 OldConstraintIndex = DeletedSingleConstraint->ConstraintIndex;
80 Объявляет — const FGaussSeidelSpringConstraintSingleData& SingleData = ConstraintsData.GetSingleConstraintData(OldConstraintIndex);
82 Операция — delete DeletedSingleConstraint
84 Вызывает ConstraintsData.RemoveConstraint(OldConstraintIndex)
85 Если (ConstraintsData.Size() > 0)
87   Записывает в Handles[OldConstraintIndex]->ConstraintIndex значение OldConstraintIndex
90 Объявляет — const int32 IndicesOffset = SingleData.SingleIndices.Num();
91 Цикл — for (int32 i = 0; i < SingleData.SingleIndices.Num(); i++)
93   Объявляет — const int32 ParticleIndex = SingleData.SingleIndices[i];
94   Цикл — for (int32 j = 0; j < WCIncidentElements[ParticleIndex].Num(); j++)
96     Если (WCIncidentElements[ParticleIndex][j] == i && WCIncidentElementsLocal[ParticleIndex][j] == i)
98       Вызывает WCIncidentElements[ParticleIndex].Remove(j)
99       Вызывает WCIncidentElementsLocal[ParticleIndex].Remove(j)
100       Выходит из ближайшего цикла или switch — break;
104 Цикл — for (int32 i = 0; i < SingleData.SingleSecondIndices.Num(); i++)
106   Объявляет — const int32 ParticleIndex = SingleData.SingleSecondIndices[i];
107   Цикл — for (int32 j = 0; j < WCIncidentElements[ParticleIndex].Num(); j++)
109     Если (WCIncidentElements[ParticleIndex][j] == i && WCIncidentElementsLocal[ParticleIndex][j] == i + IndicesOffset)
111       Вызывает WCIncidentElements[ParticleIndex].Remove(j)
112       Вызывает WCIncidentElementsLocal[ParticleIndex].Remove(j)
113       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1404490"></a>

## Chaos::Softs::FGaussSeidelDynamicSpringConstraints::AddParticleTetrahedraConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelDynamicWeakConstraints.h, строка 120 · function

```
TArray<const GSConstraintHandle * > Chaos::Softs::FGaussSeidelDynamicSpringConstraints::AddParticleTetrahedraConstraints(const GeometryCollection::Facades::FTetrahedralFacade & InTargetGeom,const FSolverParticles & AllParticles,const TArray<GeometryCollection::Facades::TetrahedralParticleEmbedding> & InIntersections,const Chaos::FRange & SourceRange,const Chaos::FRange & TargetRange,const FSolverReal ConstraintStiffness)
```

AST · строки 120–134

```
122 Объявляет — TArray<const GSConstraintHandle*> ConstraintHandles;
123 Вызывает ConstraintHandles.SetNum(InIntersections.Num())
126 Объявляет — const int32 NumConstraintsOffset = ConstraintsData.Size();
127 Вызывает ConstraintsData.AddConstraints(InIntersections.Num())
128 Цикл — for (int32 i = 0; i < InIntersections.Num(); i++)
130   Записывает в ConstraintHandles[i] значение AddSingleParticleTetrahedraConstraint(InTargetGeom, AllParticles, InIntersections[i], NumConstraintsOffset + i, SourceRange, TargetRange, ConstraintStiffness)
132 Вызывает Base::ComputeInitialWCData(AllParticles)
133 Возвращает ConstraintHandles
```

<a id="sym-1404491"></a>

## Chaos::Softs::FGaussSeidelDynamicSpringConstraints::RemoveConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelDynamicWeakConstraints.h, строка 136 · function

```
void Chaos::Softs::FGaussSeidelDynamicSpringConstraints::RemoveConstraints(const TArray<const GSConstraintHandle * > & DeletedPtrs)
```

AST · строки 136–142

```
138 Перебор — for (const GSConstraintHandle* DeletedPtr: DeletedPtrs )
140   Вызывает RemoveSingleConstraint(DeletedPtr)
```

<a id="sym-1404492"></a>

## Chaos::Softs::FGaussSeidelDynamicSpringConstraints::ReComputeNodalWeights

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelDynamicWeakConstraints.h, строка 144 · function

```
void Chaos::Softs::FGaussSeidelDynamicSpringConstraints::ReComputeNodalWeights(const TSet<int32> & DirtyVerts)
```

AST · строки 144–185

```
146 Перебор — for (const int32 Vert : DirtyVerts)
148   Вызывает check(Vert < NodalWeights.Num())
149   Вызывает NodalWeights[Vert].Init(FSolverReal(0), 6)
150   Цикл — for (int32 j = 0; j < WCIncidentElements[Vert].Num(); j++)
152     Объявляет — const int32 ConstraintIndex = WCIncidentElements[Vert][j];
153     Объявляет — const int32 LocalIndex = WCIncidentElementsLocal[Vert][j];
155     Объявляет — FSolverReal Weight = FSolverReal(0);
156     Если (LocalIndex >= ConstraintsData.GetIndices(ConstraintIndex).Num())
158       Записывает в Weight значение ConstraintsData.GetSecondWeights(ConstraintIndex)[LocalIndex - ConstraintsData.GetIndices(ConstraintIndex).Num()]
160     Иначе
162       Записывает в Weight значение ConstraintsData.GetWeights(ConstraintIndex)[LocalIndex]
165     Если (ConstraintsData.GetIsAnisotropic(ConstraintIndex))
167       Цикл — for (int32 alpha = 0; alpha < 3; alpha++)
169         Обновляет NodalWeights[Vert][alpha] операцией += с ConstraintsData.GetNormal(ConstraintIndex)[alpha] * ConstraintsData.GetNormal(ConstraintIndex)[alpha] * Weight * Weight * ConstraintsData.GetStiffness(ConstraintIndex)
172       Обновляет NodalWeights[Vert][3] операцией += с ConstraintsData.GetNormal(ConstraintIndex)[0] * ConstraintsData.GetNormal(ConstraintIndex)[1] * Weight * Weight * ConstraintsData.GetStiffness(ConstraintIndex)
173       Обновляет NodalWeights[Vert][4] операцией += с ConstraintsData.GetNormal(ConstraintIndex)[0] * ConstraintsData.GetNormal(ConstraintIndex)[2] * Weight * Weight * ConstraintsData.GetStiffness(ConstraintIndex)
174       Обновляет NodalWeights[Vert][5] операцией += с ConstraintsData.GetNormal(ConstraintIndex)[1] * ConstraintsData.GetNormal(ConstraintIndex)[2] * Weight * Weight * ConstraintsData.GetStiffness(ConstraintIndex)
176     Иначе
178       Цикл — for (int32 alpha = 0; alpha < 3; alpha++)
180         Обновляет NodalWeights[Vert][alpha] операцией += с Weight * Weight * ConstraintsData.GetStiffness(ConstraintIndex)
```

<a id="sym-1404493"></a>

## Chaos::Softs::FGaussSeidelDynamicSpringConstraints::AdjustStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelDynamicWeakConstraints.h, строка 187 · function

```
void Chaos::Softs::FGaussSeidelDynamicSpringConstraints::AdjustStiffness(const TArray<const GSConstraintHandle * > ConstraintHandles,const TArray<FSolverReal> & StiffnessPerConstraint,const FSolverParticles & Particles)
```

AST · строки 187–210

```
189 Объявляет — TSet<int32> DirtyVertices;
190 Цикл — for (int32 i = 0; i < ConstraintHandles.Num(); i++)
192   Объявляет — const GSConstraintHandle* SingleHandle = ConstraintHandles[i];
193   Объявляет — const FSolverReal NewStiffness = StiffnessPerConstraint[i];
194   Объявляет — const int32 ConstraintIndex = SingleHandle->ConstraintIndex;
195   Объявляет — const FGaussSeidelSpringConstraintSingleData& SingleConstraintData = ConstraintsData.GetSingleConstraintData(ConstraintIndex);
196   Объявляет — FSolverReal NewConstraintStiffness = (FSolverReal)0.;
197   Цикл — for (int32 k = 0; k < SingleConstraintData.SingleWeights.Num(); k++)
199     Обновляет NewConstraintStiffness операцией += с SingleConstraintData.SingleWeights[k] * NewStiffness * Particles.M(SingleConstraintData.SingleIndices[k])
201   Цикл — for (int32 k = 0; k < SingleConstraintData.SingleSecondWeights.Num(); k++)
203     Обновляет NewConstraintStiffness операцией += с SingleConstraintData.SingleSecondWeights[k] * NewStiffness * Particles.M(SingleConstraintData.SingleSecondIndices[k])
205   Вызывает ConstraintsData.SetStiffness(ConstraintIndex, NewConstraintStiffness)
206   Вызывает DirtyVertices.Append(SingleConstraintData.SingleIndices)
207   Вызывает DirtyVertices.Append(SingleConstraintData.SingleSecondIndices)
209 Вызывает ReComputeNodalWeights(DirtyVertices)
```

<a id="sym-1404494"></a>

## Chaos::Softs::FGaussSeidelLinearTriangleConstraints::FGaussSeidelLinearTriangleConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelLinearCodimensionalConstraints.h, строка 22 · prototype

```
Chaos::Softs::FGaussSeidelLinearTriangleConstraints::FGaussSeidelLinearTriangleConstraints(const FSolverParticles & InParticles,const TArray<TVector<int32,3>> & InMesh,const FSolverReal & EMesh=(FSolverReal)10.0,const FSolverReal & NuMesh=(FSolverReal).3)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396157)

<a id="sym-1404495"></a>

## Chaos::Softs::FGaussSeidelLinearTriangleConstraints::FGaussSeidelLinearTriangleConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelLinearCodimensionalConstraints.h, строка 28 · prototype

```
Chaos::Softs::FGaussSeidelLinearTriangleConstraints::FGaussSeidelLinearTriangleConstraints(const FSolverParticles & InParticles,const TArray<TVector<int32,3>> & InMesh,const TArray<FSolverReal> & EMeshArray,const FSolverReal & NuMesh=(FSolverReal).3)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396158)

<a id="sym-1404496"></a>

## Chaos::Softs::FGaussSeidelLinearTriangleConstraints::~FGaussSeidelLinearTriangleConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelLinearCodimensionalConstraints.h, строка 34 · prototype

```
Chaos::Softs::FGaussSeidelLinearTriangleConstraints::~FGaussSeidelLinearTriangleConstraints()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1404497"></a>

## Chaos::Softs::FGaussSeidelLinearTriangleConstraints::GetConstraintsArray

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelLinearCodimensionalConstraints.h, строка 36 · prototype

```
TArray<TArray<int32>> Chaos::Softs::FGaussSeidelLinearTriangleConstraints::GetConstraintsArray() const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396161)

<a id="sym-1404498"></a>

## Chaos::Softs::FGaussSeidelLinearTriangleConstraints::AddHyperelasticResidualAndHessian

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelLinearCodimensionalConstraints.h, строка 38 · prototype

```
void Chaos::Softs::FGaussSeidelLinearTriangleConstraints::AddHyperelasticResidualAndHessian(const FSolverParticlesRange & Particles,const int32 ElementIndex,const int32 ElementIndexLocal,const FSolverReal Dt,TVec3<FSolverReal> & ParticleResidual,Chaos::PMatrix<FSolverReal,3,3> & ParticleHessian)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396163)

<a id="sym-1404499"></a>

## Chaos::Softs::FGaussSeidelLinearTriangleConstraints::Ds

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelLinearCodimensionalConstraints.h, строка 42 · prototype

```
PMatrix<FSolverReal,3,2> Chaos::Softs::FGaussSeidelLinearTriangleConstraints::Ds(const int32 ElemIdx,const FSolverParticlesRange & InParticles) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396159)

<a id="sym-1404500"></a>

## Chaos::Softs::FGaussSeidelLinearTriangleConstraints::F

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelLinearCodimensionalConstraints.h, строка 44 · prototype

```
PMatrix<FSolverReal,3,2> Chaos::Softs::FGaussSeidelLinearTriangleConstraints::F(const int32 ElemIdx,const FSolverParticlesRange & InParticles) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396160)

<a id="sym-1404501"></a>

## Chaos::Softs::FGaussSeidelLinearTriangleConstraints::InitializeCodimensionData

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelLinearCodimensionalConstraints.h, строка 46 · prototype

```
void Chaos::Softs::FGaussSeidelLinearTriangleConstraints::InitializeCodimensionData(const FSolverParticlesRange & Particles)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396162)

<a id="sym-1404502"></a>

## Chaos::Softs::FGaussSeidelLinearTriangleConstraints::SafeRecip

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelLinearCodimensionalConstraints.h, строка 48 · function

```
FSolverReal Chaos::Softs::FGaussSeidelLinearTriangleConstraints::SafeRecip(const FSolverReal Len,const FSolverReal Fallback)
```

AST · строки 48–55

```
50 Если (Len > (FSolverReal)UE_SMALL_NUMBER)
52   Возвращает (FSolverReal)1. / Len
54 Возвращает Fallback
```

<a id="sym-1404503"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 24 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDeformableGaussSeidelMainConstraint,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1404504"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::FGaussSeidelMainConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 44 · prototype

```
Chaos::Softs::FGaussSeidelMainConstraints::FGaussSeidelMainConstraints(const FSolverParticlesRange & InParticles,const bool bDoQuasistaticsIn=false,const bool bDoSORIn=true,const FSolverReal InOmegaSOR=(FSolverReal)1.6,const int32 ParallelMaxIn=1000,const FSolverReal MaxDxRatioIn=FSolverReal (1),const FDeformableXPBDCorotatedParams & InParams=FDeformableXPBDCorotatedParams ())
```

[Разбор связанной реализации](symbols-1397.md#sym-1396177)

<a id="sym-1404505"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::FGaussSeidelMainConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 53 · prototype

```
Chaos::Softs::FGaussSeidelMainConstraints::FGaussSeidelMainConstraints(const FSolverParticles & InParticles,const bool bDoQuasistaticsIn=false,const bool bDoSORIn=true,const FSolverReal InOmegaSOR=(FSolverReal)1.6,const int32 ParallelMaxIn=1000,const FSolverReal MaxDxRatioIn=FSolverReal (1),const FDeformableXPBDCorotatedParams & InParams=FDeformableXPBDCorotatedParams ())
```

[Разбор связанной реализации](symbols-1397.md#sym-1396178)

<a id="sym-1404506"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::FGaussSeidelMainConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 62 · prototype

```
Chaos::Softs::FGaussSeidelMainConstraints::FGaussSeidelMainConstraints(const FSolverParticlesRange & InParticles,const FCollectionPropertyConstFacade & Property,const FSolverReal MaxDxRatioIn)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396179)

<a id="sym-1404507"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::FGaussSeidelMainConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 64 · prototype

```
Chaos::Softs::FGaussSeidelMainConstraints::FGaussSeidelMainConstraints(const FSolverParticles & InParticles,const FCollectionPropertyConstFacade & Property,const FSolverReal MaxDxRatioIn)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396180)

<a id="sym-1404508"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::~FGaussSeidelMainConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 66 · prototype

```
Chaos::Softs::FGaussSeidelMainConstraints::~FGaussSeidelMainConstraints()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1404509"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::Resize

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 68 · prototype

```
void Chaos::Softs::FGaussSeidelMainConstraints::Resize(const int32 NewSize)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396181)

<a id="sym-1404510"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::StaticConstraintResidualAndHessian

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 70 · function

```
const TArray<FGSConstraintResidualHessianFunc> & Chaos::Softs::FGaussSeidelMainConstraints::StaticConstraintResidualAndHessian() const
```

Границы Ctags · строки 70–70

```
70 Возвращает AddStaticConstraintResidualAndHessian
```

<a id="sym-1404511"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::StaticConstraintResidualAndHessian

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 71 · function

```
TArray<FGSConstraintResidualHessianFunc> & Chaos::Softs::FGaussSeidelMainConstraints::StaticConstraintResidualAndHessian()
```

Границы Ctags · строки 71–71

```
71 Возвращает AddStaticConstraintResidualAndHessian
```

<a id="sym-1404512"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::TransientConstraintResidualAndHessian

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 72 · function

```
const TArray<FGSConstraintResidualHessianFunc> & Chaos::Softs::FGaussSeidelMainConstraints::TransientConstraintResidualAndHessian() const
```

Границы Ctags · строки 72–72

```
72 Возвращает AddTransientConstraintResidualAndHessian
```

<a id="sym-1404513"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::TransientConstraintResidualAndHessian

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 73 · function

```
TArray<FGSConstraintResidualHessianFunc> & Chaos::Softs::FGaussSeidelMainConstraints::TransientConstraintResidualAndHessian()
```

Границы Ctags · строки 73–73

```
73 Возвращает AddTransientConstraintResidualAndHessian
```

<a id="sym-1404514"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::DynamicConstraintResidualAndHessian

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 74 · function

```
const TArray<FGSConstraintResidualHessianFunc> & Chaos::Softs::FGaussSeidelMainConstraints::DynamicConstraintResidualAndHessian() const
```

Границы Ctags · строки 74–74

```
74 Возвращает AddDynamicConstraintResidualAndHessian
```

<a id="sym-1404515"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::DynamicConstraintResidualAndHessian

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 75 · function

```
TArray<FGSConstraintResidualHessianFunc> & Chaos::Softs::FGaussSeidelMainConstraints::DynamicConstraintResidualAndHessian()
```

Границы Ctags · строки 75–75

```
75 Возвращает AddDynamicConstraintResidualAndHessian
```

<a id="sym-1404516"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::CrossBodyStaticConstraintResidualAndHessian

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 77 · function

```
const TArray<FGSCrossBodyResidualHessianFunc> & Chaos::Softs::FGaussSeidelMainConstraints::CrossBodyStaticConstraintResidualAndHessian() const
```

Границы Ctags · строки 77–77

```
77 Возвращает AddCrossBodyStaticConstraintResidualAndHessian
```

<a id="sym-1404517"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::CrossBodyStaticConstraintResidualAndHessian

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 78 · function

```
TArray<FGSCrossBodyResidualHessianFunc> & Chaos::Softs::FGaussSeidelMainConstraints::CrossBodyStaticConstraintResidualAndHessian()
```

Границы Ctags · строки 78–78

```
78 Возвращает AddCrossBodyStaticConstraintResidualAndHessian
```

<a id="sym-1404518"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::CrossBodyTransientConstraintResidualAndHessian

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 79 · function

```
const TArray<FGSCrossBodyResidualHessianFunc> & Chaos::Softs::FGaussSeidelMainConstraints::CrossBodyTransientConstraintResidualAndHessian() const
```

Границы Ctags · строки 79–79

```
79 Возвращает AddCrossBodyTransientConstraintResidualAndHessian
```

<a id="sym-1404519"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::CrossBodyTransientConstraintResidualAndHessian

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 80 · function

```
TArray<FGSCrossBodyResidualHessianFunc> & Chaos::Softs::FGaussSeidelMainConstraints::CrossBodyTransientConstraintResidualAndHessian()
```

Границы Ctags · строки 80–80

```
80 Возвращает AddCrossBodyTransientConstraintResidualAndHessian
```

<a id="sym-1404520"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::PerNodeHessian

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 82 · function

```
const TArray<FGSPerNodeHessianFunc> & Chaos::Softs::FGaussSeidelMainConstraints::PerNodeHessian() const
```

Границы Ctags · строки 82–82

```
82 Возвращает AddPerNodeHessian
```

<a id="sym-1404521"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::PerNodeHessian

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 83 · function

```
TArray<FGSPerNodeHessianFunc> & Chaos::Softs::FGaussSeidelMainConstraints::PerNodeHessian()
```

Границы Ctags · строки 83–83

```
83 Возвращает AddPerNodeHessian
```

<a id="sym-1404522"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::TransientPerNodeHessian

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 84 · function

```
const TArray<FGSPerNodeHessianFunc> & Chaos::Softs::FGaussSeidelMainConstraints::TransientPerNodeHessian() const
```

Границы Ctags · строки 84–84

```
84 Возвращает AddTransientPerNodeHessian
```

<a id="sym-1404523"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::TransientPerNodeHessian

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 85 · function

```
TArray<FGSPerNodeHessianFunc> & Chaos::Softs::FGaussSeidelMainConstraints::TransientPerNodeHessian()
```

Границы Ctags · строки 85–85

```
85 Возвращает AddTransientPerNodeHessian
```

<a id="sym-1404524"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::InternalForceDifferentials

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 86 · function

```
const TArray<FGSForceDifferentialFunc> & Chaos::Softs::FGaussSeidelMainConstraints::InternalForceDifferentials() const
```

Границы Ctags · строки 86–86

```
86 Возвращает AddInternalForceDifferentials
```

<a id="sym-1404525"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::InternalForceDifferentials

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 87 · function

```
TArray<FGSForceDifferentialFunc> & Chaos::Softs::FGaussSeidelMainConstraints::InternalForceDifferentials()
```

Границы Ctags · строки 87–87

```
87 Возвращает AddInternalForceDifferentials
```

<a id="sym-1404526"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::AddStaticConstraintResidualAndHessianRange

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 89 · prototype

```
int32 Chaos::Softs::FGaussSeidelMainConstraints::AddStaticConstraintResidualAndHessianRange(int32 NumConstraints)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396182)

<a id="sym-1404527"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::AddTransientConstraintResidualAndHessianRange

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 91 · prototype

```
int32 Chaos::Softs::FGaussSeidelMainConstraints::AddTransientConstraintResidualAndHessianRange(int32 NumConstraints)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396183)

<a id="sym-1404528"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::AddDynamicConstraintResidualAndHessianRange

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 93 · prototype

```
int32 Chaos::Softs::FGaussSeidelMainConstraints::AddDynamicConstraintResidualAndHessianRange(int32 NumConstraints)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396184)

<a id="sym-1404529"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::AddCrossBodyStaticConstraintResidualAndHessianRange

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 95 · prototype

```
int32 Chaos::Softs::FGaussSeidelMainConstraints::AddCrossBodyStaticConstraintResidualAndHessianRange(int32 NumConstraints)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396185)

<a id="sym-1404530"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::AddCrossBodyTransientConstraintResidualAndHessianRange

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 97 · prototype

```
int32 Chaos::Softs::FGaussSeidelMainConstraints::AddCrossBodyTransientConstraintResidualAndHessianRange(int32 NumConstraints)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396186)

<a id="sym-1404531"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::AddPerNodeHessianRange

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 99 · prototype

```
int32 Chaos::Softs::FGaussSeidelMainConstraints::AddPerNodeHessianRange(int32 NumConstraints)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396187)

<a id="sym-1404532"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::AddTransientPerNodeHessianRange

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 101 · prototype

```
int32 Chaos::Softs::FGaussSeidelMainConstraints::AddTransientPerNodeHessianRange(int32 NumConstraints)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396188)

<a id="sym-1404533"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::AddAddInternalForceDifferentialsRange

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 103 · prototype

```
int32 Chaos::Softs::FGaussSeidelMainConstraints::AddAddInternalForceDifferentialsRange(int32 NumConstraints)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396189)

<a id="sym-1404534"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::AddStaticConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 105 · prototype

```
void Chaos::Softs::FGaussSeidelMainConstraints::AddStaticConstraints(const TArray<TArray<int32>> & ExtraConstraints,const TArray<TArray<int32>> & ExtraIncidentElements,const TArray<TArray<int32>> & ExtraIncidentElementsLocal)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396165)

<a id="sym-1404535"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::AddTransientConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 107 · prototype

```
void Chaos::Softs::FGaussSeidelMainConstraints::AddTransientConstraints(const TArray<TArray<int32>> & ExtraConstraints,const TArray<TArray<int32>> & ExtraIncidentElements,const TArray<TArray<int32>> & ExtraIncidentElementsLocal,bool CheckIncidentElements=false)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396166)

<a id="sym-1404536"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::AddDynamicConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 109 · prototype

```
void Chaos::Softs::FGaussSeidelMainConstraints::AddDynamicConstraints(const TArray<TArray<int32>> & ExtraConstraints,const TArray<TArray<int32>> & ExtraIncidentElements,const TArray<TArray<int32>> & ExtraIncidentElementsLocal,bool CheckIncidentElements=false)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396167)

<a id="sym-1404537"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::ResetDynamicConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 111 · prototype

```
void Chaos::Softs::FGaussSeidelMainConstraints::ResetDynamicConstraints()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396190)

<a id="sym-1404538"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::ResetTransientConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 112 · prototype

```
void Chaos::Softs::FGaussSeidelMainConstraints::ResetTransientConstraints()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396191)

<a id="sym-1404539"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::ResetTransientConstraintsAndRules

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 113 · prototype

```
void Chaos::Softs::FGaussSeidelMainConstraints::ResetTransientConstraintsAndRules()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396192)

<a id="sym-1404540"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 115 · prototype

```
void Chaos::Softs::FGaussSeidelMainConstraints::Apply(FSolverParticlesRange & Particles,const FSolverReal Dt,const int32 MaxWriteIters=10,const bool Write2File=false,const TPBDActiveView<FSolverParticles> * InParticleActiveView=nullptr)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396194)

<a id="sym-1404541"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 116 · prototype

```
void Chaos::Softs::FGaussSeidelMainConstraints::Apply(FSolverParticles & Particles,const FSolverReal Dt,const int32 MaxWriteIters=10,const bool Write2File=false,const TPBDActiveView<FSolverParticles> * InParticleActiveView=nullptr)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396193)

<a id="sym-1404542"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::InitStaticColor

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 118 · prototype

```
void Chaos::Softs::FGaussSeidelMainConstraints::InitStaticColor(const FSolverParticlesRange & Particles,const TPBDActiveView<FSolverParticles> * InParticleActiveView=nullptr)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396198)

<a id="sym-1404543"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::InitStaticColor

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 119 · prototype

```
void Chaos::Softs::FGaussSeidelMainConstraints::InitStaticColor(const FSolverParticles & Particles,const TPBDActiveView<FSolverParticles> * InParticleActiveView=nullptr)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396199)

<a id="sym-1404544"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::InitTransientColor

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 121 · prototype

```
void Chaos::Softs::FGaussSeidelMainConstraints::InitTransientColor(const FSolverParticlesRange & Particles)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396200)

<a id="sym-1404545"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::InitTransientColor

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 122 · prototype

```
void Chaos::Softs::FGaussSeidelMainConstraints::InitTransientColor(const FSolverParticles & Particles)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396201)

<a id="sym-1404546"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::InitDynamicColor

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 124 · prototype

```
void Chaos::Softs::FGaussSeidelMainConstraints::InitDynamicColor(const FSolverParticlesRange & Particles)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396202)

<a id="sym-1404547"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::InitDynamicColor

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 125 · prototype

```
void Chaos::Softs::FGaussSeidelMainConstraints::InitDynamicColor(const FSolverParticles & Particles)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396203)

<a id="sym-1404548"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 127 · prototype

```
void Chaos::Softs::FGaussSeidelMainConstraints::Init(const FSolverReal Dt,const FSolverParticlesRange & Particles)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396204)

<a id="sym-1404549"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 128 · prototype

```
void Chaos::Softs::FGaussSeidelMainConstraints::Init(const FSolverReal Dt,const FSolverParticles & Particles)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396205)

<a id="sym-1404550"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::ComputeNewtonResiduals

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 130 · prototype

```
TArray<TVec3<FSolverReal>> Chaos::Softs::FGaussSeidelMainConstraints::ComputeNewtonResiduals(const FSolverParticlesRange & Particles,const FSolverReal Dt,const bool Write2File=false,TArray<PMatrix<FSolverReal,3,3>> * AllParticleHessian=nullptr)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396168)

<a id="sym-1404551"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::ComputeNewtonResiduals

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 131 · prototype

```
TArray<TVec3<FSolverReal>> Chaos::Softs::FGaussSeidelMainConstraints::ComputeNewtonResiduals(const FSolverParticles & Particles,const FSolverReal Dt,const bool Write2File=false,TArray<PMatrix<FSolverReal,3,3>> * AllParticleHessian=nullptr)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396170)

<a id="sym-1404552"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::ApplyCG

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 133 · prototype

```
void Chaos::Softs::FGaussSeidelMainConstraints::ApplyCG(FSolverParticlesRange & Particles,const FSolverReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396171)

<a id="sym-1404553"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::ApplyCG

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 134 · prototype

```
void Chaos::Softs::FGaussSeidelMainConstraints::ApplyCG(FSolverParticles & Particles,const FSolverReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396176)

<a id="sym-1404554"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::AddExternalAcceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 137 · function

```
void Chaos::Softs::FGaussSeidelMainConstraints::AddExternalAcceleration(const TVec3<FSolverReal> & Acceleration)
```

AST · строки 137–137

```
137 Обновляет ExternalAcceleration операцией += с Acceleration
```

<a id="sym-1404555"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::ResetExternalAcceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 139 · function

```
void Chaos::Softs::FGaussSeidelMainConstraints::ResetExternalAcceleration()
```

AST · строки 139–139

```
139 Записывает в ExternalAcceleration значение TVec3<FSolverReal>((FSolverReal)0.)
```

<a id="sym-1404556"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 141 · prototype

```
Chaos::Softs::FGaussSeidelMainConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(UseGaussSeidelConstraints,bool)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1404557"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 142 · prototype

```
Chaos::Softs::FGaussSeidelMainConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(AccelerateSolverUsingSOR,bool)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1404558"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 143 · prototype

```
Chaos::Softs::FGaussSeidelMainConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(OmegaSOR,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1404559"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 144 · prototype

```
Chaos::Softs::FGaussSeidelMainConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(DoQuasistatics,bool)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1404560"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::ApplySingleParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 148 · prototype

```
bool Chaos::Softs::FGaussSeidelMainConstraints::ApplySingleParticle(const int32 ParticleIdx,const FSolverReal Dt,FSolverParticlesRange & Particles)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396207)

<a id="sym-1404561"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::InitializeLambdas

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 150 · prototype

```
void Chaos::Softs::FGaussSeidelMainConstraints::InitializeLambdas()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396209)

<a id="sym-1404562"></a>

## Chaos::Softs::FGaussSeidelMainConstraints::IsClean

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelMainConstraint.h, строка 152 · prototype

```
bool Chaos::Softs::FGaussSeidelMainConstraints::IsClean(const TArray<TArray<int32>> & ConstraintsIn,const TArray<TArray<int32>> & IncidentElementsIn,const TArray<TArray<int32>> & IncidentElementsLocalIn)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396206)

<a id="sym-1404563"></a>

## Chaos::Softs::FGaussSeidelNeohookeanTetrahedralConstraints::FGaussSeidelNeohookeanTetrahedralConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelNeohookeanConstraints.h, строка 39 · function

```
Chaos::Softs::FGaussSeidelNeohookeanTetrahedralConstraints::FGaussSeidelNeohookeanTetrahedralConstraints(const FSolverParticles & InParticles,const TArray<TVector<int32,4>> & InMesh,const TArray<FSolverReal> & EMeshArray,const TArray<FSolverReal> & NuMeshArray,TArray<FSolverReal> && AlphaJMeshArray,TArray<TArray<int32>> && IncidentElementsIn,TArray<TArray<int32>> && IncidentElementsLocalIn,const int32 ParticleStartIndexIn,const int32 ParticleEndIndexIn,const bool bDoQuasistaticsIn=false,const bool bDoSORIn=true,const FSolverReal InOmegaSOR=(FSolverReal)1.6,const FDeformableXPBDCorotatedParams & InParams=FDeformableXPBDCorotatedParams (),const FSolverReal & NuMesh=(FSolverReal).3,const bool bRecordMetricIn=false)
```

AST · строки 39–59

```
56 Инициализирует — : GSBase(InParticles, InMesh, EMeshArray, NuMeshArray, MoveTemp(AlphaJMeshArray), MoveTemp(IncidentElementsIn), MoveTemp(IncidentElementsLocalIn), ParticleStartIndexIn, ParticleEndIndexIn, bDoQuasistaticsIn, bDoSORIn, InOmegaSOR, InParams, NuMesh, bRecordMetricIn)
58 Вызывает InitializeNeohookeanLambdas()
```

<a id="sym-1404564"></a>

## Chaos::Softs::FGaussSeidelNeohookeanTetrahedralConstraints::~FGaussSeidelNeohookeanTetrahedralConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelNeohookeanConstraints.h, строка 61 · prototype

```
Chaos::Softs::FGaussSeidelNeohookeanTetrahedralConstraints::~FGaussSeidelNeohookeanTetrahedralConstraints()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1404565"></a>

## Chaos::Softs::FGaussSeidelNeohookeanTetrahedralConstraints::InitializeNeohookeanLambdas

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelNeohookeanConstraints.h, строка 65 · function

```
void Chaos::Softs::FGaussSeidelNeohookeanTetrahedralConstraints::InitializeNeohookeanLambdas()
```

AST · строки 65–135

```
67 Записывает в ComputeStress значение [](const Chaos::PMatrix<FSolverReal, 3, 3>& Fe, const FSolverReal mu, const FSolverReal lambda, Chaos::PMatrix<FSolverReal, 3, 3>& P) { PNeohookeanMM(Fe, mu, lambda, P); }
71 Записывает в ComputeHessianHelper значение [](const Chaos::PMatrix<FSolverReal, 3, 3>& Fe, const Chaos::PMatrix<FSolverReal, 3, 3>& DmInv, const FSolverReal mu, const FSolverReal lambda, const int32 local_index, const FSolverReal Coeff, Chaos::PMatrix<FSolverReal, 3, 3>& final_hessian) { FSolverReal LambdaHat = mu + lambda; Chaos::PMatrix<FSolverReal, 3, 3> JFinvT((FSolverReal)0.); JFinvT.SetAt(0, 0, Fe.GetAt(1, 1) * Fe.GetAt(2, 2) - Fe.GetAt(2, 1) * Fe.GetAt(1, 2)); JFinvT.SetAt(0, 1, Fe.GetAt(2, 0) * Fe.GetAt(1, 2) - Fe.GetAt(1, 0) * Fe.GetAt(2, 2)); JFinvT.SetAt(0, 2, Fe.GetAt(1, 0) * Fe.GetAt(2, 1) - Fe.GetAt(2, 0) * Fe.GetAt(1, 1)); JFinvT.SetAt(1, 0, Fe.GetAt(2, 1) * Fe.GetAt(0, 2) - Fe.GetAt(0, 1) * Fe.GetAt(2, 2)); JFinvT.SetAt(1, 1, Fe.GetAt(0, 0) * Fe.GetAt(2, 2) - Fe.GetAt(2, 0) * Fe.GetAt(0, 2)); JFinvT.SetAt(1, 2, Fe.GetAt(2, 0) * Fe.GetAt(0, 1) - Fe.GetAt(0, 0) * Fe.GetAt(2, 1)); JFinvT.SetAt(2, 0, Fe.GetAt(0, 1) * Fe.GetAt(1, 2) - Fe.GetAt(1, 1) * Fe.GetAt(0, 2)); JFinvT.SetAt(2, 1, Fe.GetAt(1, 0) * Fe.GetAt(0, 2) - Fe.GetAt(0, 0) * Fe.GetAt(1, 2)); JFinvT.SetAt(2, 2, Fe.GetAt(0, 0) * Fe.GetAt(1, 1) - Fe.GetAt(1, 0) * Fe.GetAt(0, 1)); Chaos::PMatrix<FSolverReal, 3, 3> JFinv = JFinvT.GetTransposed(); if (local_index == 0) { FSolverReal DmInvsum = FSolverReal(0); for (int32 nu = 0; nu < 3; nu++) { FSolverReal localDmsum = FSolverReal(0); for (int32 k = 0; k < 3; k++) { localDmsum += DmInv.GetAt(k, nu); } DmInvsum += localDmsum * localDmsum; } for (int32 alpha = 0; alpha < 3; alpha++) { final_hessian.SetAt(alpha, alpha, final_hessian.GetAt(alpha, alpha) + Coeff * mu * DmInvsum); } Chaos::PMatrix<FSolverReal, 3, 3> DmInvJFinv = JFinv * DmInv; Chaos::TVector<FSolverReal, 3> l((FSolverReal)0.); for (int32 alpha = 0; alpha < 3; alpha++) { for (int32 k = 0; k < 3; k++) { l[alpha] += DmInvJFinv.GetAt(k, alpha); } } for (int32 alpha = 0; alpha < 3; alpha++) { final_hessian.SetRow(alpha, final_hessian.GetRow(alpha) + Coeff * LambdaHat * l[alpha] * l); } } else { FSolverReal DmInvsum = FSolverReal(0); for (int32 nu = 0; nu < 3; nu++) { DmInvsum += DmInv.GetAt(local_index - 1, nu) * DmInv.GetAt(local_index - 1, nu); } for (int32 alpha = 0; alpha < 3; alpha++) { final_hessian.SetAt(alpha, alpha, final_hessian.GetAt(alpha, alpha) + Coeff * mu * DmInvsum); } Chaos::PMatrix<FSolverReal, 3, 3> DmInvJFinv = JFinv * DmInv; Chaos::TVector<FSolverReal, 3> l((FSolverReal)0.); for (int32 alpha = 0; alpha < 3; alpha++) { l[alpha] = DmInvJFinv.GetAt(local_index - 1, alpha); } for (int32 alpha = 0; alpha < 3; alpha++) { final_hessian.SetRow(alpha, final_hessian.GetRow(alpha) + Coeff * LambdaHat * l[alpha] * l); } } }
```

<a id="sym-1404566"></a>

## Chaos::Softs::FGaussSeidelNeohookeanTetrahedralConstraints::InitializeNeohookeanLambdas::__anon9cf2cc2b0102

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelNeohookeanConstraints.h, строка 68 · function

```
Chaos::Softs::FGaussSeidelNeohookeanTetrahedralConstraints::InitializeNeohookeanLambdas::__anon9cf2cc2b0102(const Chaos::PMatrix<FSolverReal, 3, 3>& Fe, const FSolverReal mu, const FSolverReal lambda, Chaos::PMatrix<FSolverReal, 3, 3>& P)
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — []
69 Вызывает PNeohookeanMM(Fe, mu, lambda, P)
```

<a id="sym-1404567"></a>

## Chaos::Softs::FGaussSeidelNeohookeanTetrahedralConstraints::InitializeNeohookeanLambdas::__anon9cf2cc2b0202

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelNeohookeanConstraints.h, строка 72 · function

```
Chaos::Softs::FGaussSeidelNeohookeanTetrahedralConstraints::InitializeNeohookeanLambdas::__anon9cf2cc2b0202(const Chaos::PMatrix<FSolverReal, 3, 3>& Fe, const Chaos::PMatrix<FSolverReal, 3, 3>& DmInv, const FSolverReal mu, const FSolverReal lambda, const int32 local_index, const FSolverReal Coeff, Chaos::PMatrix<FSolverReal, 3, 3>& final_hessian)
```

Лямбда AST · строки 72–134

```
71 Захват лямбды — []
73 Объявляет — FSolverReal LambdaHat = mu + lambda;
74 Объявляет — Chaos::PMatrix<FSolverReal, 3, 3> JFinvT((FSolverReal)0.);
75 Вызывает JFinvT.SetAt(0, 0, Fe.GetAt(1, 1) * Fe.GetAt(2, 2) - Fe.GetAt(2, 1) * Fe.GetAt(1, 2))
76 Вызывает JFinvT.SetAt(0, 1, Fe.GetAt(2, 0) * Fe.GetAt(1, 2) - Fe.GetAt(1, 0) * Fe.GetAt(2, 2))
77 Вызывает JFinvT.SetAt(0, 2, Fe.GetAt(1, 0) * Fe.GetAt(2, 1) - Fe.GetAt(2, 0) * Fe.GetAt(1, 1))
78 Вызывает JFinvT.SetAt(1, 0, Fe.GetAt(2, 1) * Fe.GetAt(0, 2) - Fe.GetAt(0, 1) * Fe.GetAt(2, 2))
79 Вызывает JFinvT.SetAt(1, 1, Fe.GetAt(0, 0) * Fe.GetAt(2, 2) - Fe.GetAt(2, 0) * Fe.GetAt(0, 2))
80 Вызывает JFinvT.SetAt(1, 2, Fe.GetAt(2, 0) * Fe.GetAt(0, 1) - Fe.GetAt(0, 0) * Fe.GetAt(2, 1))
81 Вызывает JFinvT.SetAt(2, 0, Fe.GetAt(0, 1) * Fe.GetAt(1, 2) - Fe.GetAt(1, 1) * Fe.GetAt(0, 2))
82 Вызывает JFinvT.SetAt(2, 1, Fe.GetAt(1, 0) * Fe.GetAt(0, 2) - Fe.GetAt(0, 0) * Fe.GetAt(1, 2))
83 Вызывает JFinvT.SetAt(2, 2, Fe.GetAt(0, 0) * Fe.GetAt(1, 1) - Fe.GetAt(1, 0) * Fe.GetAt(0, 1))
85 Объявляет — Chaos::PMatrix<FSolverReal, 3, 3> JFinv = JFinvT.GetTransposed();
87 Если (local_index == 0)
88   Объявляет — FSolverReal DmInvsum = FSolverReal(0);
89   Цикл — for (int32 nu = 0; nu < 3; nu++)
90     Объявляет — FSolverReal localDmsum = FSolverReal(0);
91     Цикл — for (int32 k = 0; k < 3; k++)
92       Обновляет localDmsum операцией += с DmInv.GetAt(k, nu)
94     Обновляет DmInvsum операцией += с localDmsum * localDmsum
96   Цикл — for (int32 alpha = 0; alpha < 3; alpha++)
97     Вызывает final_hessian.SetAt(alpha, alpha, final_hessian.GetAt(alpha, alpha) + Coeff * mu * DmInvsum)
100   Объявляет — Chaos::PMatrix<FSolverReal, 3, 3> DmInvJFinv = JFinv * DmInv;
101   Объявляет — Chaos::TVector<FSolverReal, 3> l((FSolverReal)0.);
102   Цикл — for (int32 alpha = 0; alpha < 3; alpha++)
103     Цикл — for (int32 k = 0; k < 3; k++)
104       Обновляет l[alpha] операцией += с DmInvJFinv.GetAt(k, alpha)
107   Цикл — for (int32 alpha = 0; alpha < 3; alpha++)
109     Вызывает final_hessian.SetRow(alpha, final_hessian.GetRow(alpha) + Coeff * LambdaHat * l[alpha] * l)
113 Иначе
114   Объявляет — FSolverReal DmInvsum = FSolverReal(0);
115   Цикл — for (int32 nu = 0; nu < 3; nu++)
117     Обновляет DmInvsum операцией += с DmInv.GetAt(local_index - 1, nu) * DmInv.GetAt(local_index - 1, nu)
119   Цикл — for (int32 alpha = 0; alpha < 3; alpha++)
121     Вызывает final_hessian.SetAt(alpha, alpha, final_hessian.GetAt(alpha, alpha) + Coeff * mu * DmInvsum)
124   Объявляет — Chaos::PMatrix<FSolverReal, 3, 3> DmInvJFinv = JFinv * DmInv;
125   Объявляет — Chaos::TVector<FSolverReal, 3> l((FSolverReal)0.);
126   Цикл — for (int32 alpha = 0; alpha < 3; alpha++)
127     Записывает в l[alpha] значение DmInvJFinv.GetAt(local_index - 1, alpha)
129   Цикл — for (int32 alpha = 0; alpha < 3; alpha++)
131     Вызывает final_hessian.SetRow(alpha, final_hessian.GetRow(alpha) + Coeff * LambdaHat * l[alpha] * l)
```

<a id="sym-1404568"></a>

## Chaos::Softs::FGaussSeidelParticleSphereRepulsionConstraints::FGaussSeidelParticleSphereRepulsionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelSphereRepulsionConstraints.h, строка 29 · prototype

```
Chaos::Softs::FGaussSeidelParticleSphereRepulsionConstraints::FGaussSeidelParticleSphereRepulsionConstraints(FSolverReal InRadius,FSolverReal InStiffness,const FSolverParticles & InParticles,const FDeformableXPBDWeightedSpringConstraintParams & InParams)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396212)

<a id="sym-1404569"></a>

## Chaos::Softs::FGaussSeidelParticleSphereRepulsionConstraints::~FGaussSeidelParticleSphereRepulsionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelSphereRepulsionConstraints.h, строка 31 · prototype

```
Chaos::Softs::FGaussSeidelParticleSphereRepulsionConstraints::~FGaussSeidelParticleSphereRepulsionConstraints()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1404570"></a>

## Chaos::Softs::FGaussSeidelParticleSphereRepulsionConstraints::AddSphereRepulsionResidualAndHessian

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelSphereRepulsionConstraints.h, строка 33 · prototype

```
void Chaos::Softs::FGaussSeidelParticleSphereRepulsionConstraints::AddSphereRepulsionResidualAndHessian(const FSolverParticlesRange & InParticles,const int32 ConstraintIndex,const int32 LocalIndex,const FSolverReal Dt,TVec3<FSolverReal> & ParticleResidual,Chaos::PMatrix<FSolverReal,3,3> & ParticleHessian)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396213)

<a id="sym-1404571"></a>

## Chaos::Softs::FGaussSeidelParticleSphereRepulsionConstraints::VisualizeAllBindings

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelSphereRepulsionConstraints.h, строка 35 · prototype

```
void Chaos::Softs::FGaussSeidelParticleSphereRepulsionConstraints::VisualizeAllBindings(const FSolverParticles & InParticles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396214)

<a id="sym-1404572"></a>

## Chaos::Softs::FGaussSeidelParticleSphereRepulsionConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelSphereRepulsionConstraints.h, строка 37 · prototype

```
void Chaos::Softs::FGaussSeidelParticleSphereRepulsionConstraints::Init(const FSolverParticles & InParticles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396216)

<a id="sym-1404573"></a>

## Chaos::Softs::FGaussSeidelParticleSphereRepulsionConstraints::UpdateSphereRepulsionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelSphereRepulsionConstraints.h, строка 39 · prototype

```
void Chaos::Softs::FGaussSeidelParticleSphereRepulsionConstraints::UpdateSphereRepulsionConstraints(const FSolverParticles & Particles,const TArray<int32> & SurfaceVertices,const TArray<int32> & ComponentIndex)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396217)

<a id="sym-1404574"></a>

## Chaos::Softs::FGaussSeidelParticleSphereRepulsionConstraints::ReturnSphereRepulsionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelSphereRepulsionConstraints.h, строка 41 · prototype

```
void Chaos::Softs::FGaussSeidelParticleSphereRepulsionConstraints::ReturnSphereRepulsionConstraints(TArray<TArray<int32>> & ExtraConstraints,TArray<TArray<int32>> & ExtraIncidentElements,TArray<TArray<int32>> & ExtraIncidentElementsLocal)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396219)

<a id="sym-1404575"></a>

## Chaos::Softs::FGaussSeidelParticleSphereRepulsionConstraints::FSphereSpatialEntry::X

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelSphereRepulsionConstraints.h, строка 54 · function

```
FSolverVec3 Chaos::Softs::FGaussSeidelParticleSphereRepulsionConstraints::FSphereSpatialEntry::X() const
```

AST · строки 54–57

```
56 Возвращает (*Points)[Index]
```

<a id="sym-1404576"></a>

## Chaos::Softs::FGaussSeidelParticleSphereRepulsionConstraints::FSphereSpatialEntry::GetPayload

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelSphereRepulsionConstraints.h, строка 60 · function

```
int32 Chaos::Softs::FGaussSeidelParticleSphereRepulsionConstraints::FSphereSpatialEntry::GetPayload(int32) const
```

AST · строки 60–63

```
62 Возвращает Index
```

<a id="sym-1404577"></a>

## Chaos::Softs::FGaussSeidelUnilateralVolumeConstraints::FGaussSeidelUnilateralVolumeConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelUnilateralTetConstraints.h, строка 14 · prototype

```
Chaos::Softs::FGaussSeidelUnilateralVolumeConstraints::FGaussSeidelUnilateralVolumeConstraints(const FSolverParticles & Particles,TArray<TVector<int32,4>> && InConstraints,TArray<FSolverReal> InStiffnessArray)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396220)

<a id="sym-1404578"></a>

## Chaos::Softs::FGaussSeidelUnilateralVolumeConstraints::AddEnergy

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelUnilateralTetConstraints.h, строка 19 · prototype

```
void Chaos::Softs::FGaussSeidelUnilateralVolumeConstraints::AddEnergy(const FSolverParticles & InParticles,const int32 ConstraintIndex,const FSolverReal Dt,FSolverReal & Energy) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396222)

<a id="sym-1404579"></a>

## Chaos::Softs::FGaussSeidelUnilateralVolumeConstraints::AddResidualAndHessian

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelUnilateralTetConstraints.h, строка 21 · prototype

```
void Chaos::Softs::FGaussSeidelUnilateralVolumeConstraints::AddResidualAndHessian(const FSolverParticles & InParticles,const int32 ConstraintIndex,const int32 LocalIndex,const FSolverReal Dt,TVec3<FSolverReal> & ParticleResidual,Chaos::PMatrix<FSolverReal,3,3> & ParticleHessian) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396223)

<a id="sym-1404580"></a>

## Chaos::Softs::FGaussSeidelUnilateralVolumeConstraints::GetStaticConstraintArrays

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelUnilateralTetConstraints.h, строка 23 · prototype

```
TArray<TArray<int32>> Chaos::Softs::FGaussSeidelUnilateralVolumeConstraints::GetStaticConstraintArrays(const TArray<TArray<int32>> * & OutIncidentElements,const TArray<TArray<int32>> * & OutIncidentElementsLocal) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396224)

<a id="sym-1404581"></a>

## Chaos::Softs::FGaussSeidelUnilateralVolumeConstraints::GetStaticConstraintArrays

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelUnilateralTetConstraints.h, строка 26 · prototype

```
TArray<TArray<int32>> Chaos::Softs::FGaussSeidelUnilateralVolumeConstraints::GetStaticConstraintArrays(TArray<TArray<int32>> & IncidentElements,TArray<TArray<int32>> & IncidentElementsLocal) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396225)

<a id="sym-1404582"></a>

## Chaos::Softs::FGaussSeidelUnilateralVolumeConstraints::NumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelUnilateralTetConstraints.h, строка 28 · function

```
int32 Chaos::Softs::FGaussSeidelUnilateralVolumeConstraints::NumConstraints() const
```

Возвращает результат Constraints.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает Constraints.Num()
```

<a id="sym-1404583"></a>

## Chaos::Softs::FGaussSeidelUnilateralVolumeConstraints::ComputeVolume

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelUnilateralTetConstraints.h, строка 34 · prototype

```
FSolverReal Chaos::Softs::FGaussSeidelUnilateralVolumeConstraints::ComputeVolume(const TVec3<FSolverReal> & P1,const TVec3<FSolverReal> & P2,const TVec3<FSolverReal> & P3,const TVec3<FSolverReal> & P4)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396221)

<a id="sym-1404584"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::FGaussSeidelSpringConstraintData

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 38 · prototype

```
Chaos::Softs::FGaussSeidelSpringConstraintData::FGaussSeidelSpringConstraintData()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396226)

<a id="sym-1404585"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::FGaussSeidelSpringConstraintData

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 39 · prototype

```
Chaos::Softs::FGaussSeidelSpringConstraintData::FGaussSeidelSpringConstraintData(const FGaussSeidelSpringConstraintData & Other)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396227)

<a id="sym-1404586"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::FGaussSeidelSpringConstraintData

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 40 · prototype

```
Chaos::Softs::FGaussSeidelSpringConstraintData::FGaussSeidelSpringConstraintData(FGaussSeidelSpringConstraintData && Other)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396228)

<a id="sym-1404587"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::~FGaussSeidelSpringConstraintData

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 42 · prototype

```
Chaos::Softs::FGaussSeidelSpringConstraintData::~FGaussSeidelSpringConstraintData()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1404588"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::AddConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 44 · function

```
void Chaos::Softs::FGaussSeidelSpringConstraintData::AddConstraints(const int32 Num)
```

Передаёт управление AddElementsHelper с аргументами Num. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает AddElementsHelper(Num)
```

<a id="sym-1404589"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::RemoveConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 45 · function

```
void Chaos::Softs::FGaussSeidelSpringConstraintData::RemoveConstraint(const int32 Idx)
```

Передаёт управление RemoveAtSwapHelper с аргументами Idx. Сам вызов записан как отдельная инструкция.

AST · строки 45–45

```
45 Вызывает RemoveAtSwapHelper(Idx)
```

<a id="sym-1404590"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::SetSingleConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 47 · prototype

```
void Chaos::Softs::FGaussSeidelSpringConstraintData::SetSingleConstraint(const FGaussSeidelSpringConstraintSingleData & SingleData,const int32 ConstraintIndex)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396230)

<a id="sym-1404591"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::AddSingleConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 48 · prototype

```
void Chaos::Softs::FGaussSeidelSpringConstraintData::AddSingleConstraint(const FGaussSeidelSpringConstraintSingleData & SingleData)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396231)

<a id="sym-1404592"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::Size

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 50 · function

```
int32 Chaos::Softs::FGaussSeidelSpringConstraintData::Size() const
```

AST · строки 50–50

```
50 Возвращает static_cast<int32>(MSize)
```

<a id="sym-1404593"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::Resize

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 51 · function

```
void Chaos::Softs::FGaussSeidelSpringConstraintData::Resize(const int32 Num)
```

Передаёт управление ResizeHelper с аргументами Num. Сам вызов записан как отдельная инструкция.

AST · строки 51–51

```
51 Вызывает ResizeHelper(Num)
```

<a id="sym-1404594"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 53 · prototype

```
FGaussSeidelSpringConstraintData & Chaos::Softs::FGaussSeidelSpringConstraintData::operator =(FGaussSeidelSpringConstraintData && Other)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396229)

<a id="sym-1404595"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::Indices

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 55 · function

```
const TArrayCollectionArray<TArray<int32>> & Chaos::Softs::FGaussSeidelSpringConstraintData::Indices() const
```

Границы Ctags · строки 55–55

```
55 Возвращает MIndices
```

<a id="sym-1404596"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::GetIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 56 · function

```
const TArray<int32> & Chaos::Softs::FGaussSeidelSpringConstraintData::GetIndices(const int32 Index) const
```

Возвращает результат индексирования MIndices значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MIndices.

Границы Ctags · строки 56–56

```
56 Возвращает MIndices[Index]
```

<a id="sym-1404597"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::SetIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 57 · function

```
void Chaos::Softs::FGaussSeidelSpringConstraintData::SetIndices(const int32 Index,const TArray<int32> & InIndices)
```

AST · строки 57–57

```
57 Записывает в MIndices[Index] значение InIndices
```

<a id="sym-1404598"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::SecondIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 59 · function

```
const TArrayCollectionArray<TArray<int32>> & Chaos::Softs::FGaussSeidelSpringConstraintData::SecondIndices() const
```

Границы Ctags · строки 59–59

```
59 Возвращает MSecondIndices
```

<a id="sym-1404599"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::GetSecondIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 60 · function

```
const TArray<int32> & Chaos::Softs::FGaussSeidelSpringConstraintData::GetSecondIndices(const int32 Index) const
```

Возвращает результат индексирования MSecondIndices значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MSecondIndices.

Границы Ctags · строки 60–60

```
60 Возвращает MSecondIndices[Index]
```

<a id="sym-1404600"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::SetSecondIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 61 · function

```
void Chaos::Softs::FGaussSeidelSpringConstraintData::SetSecondIndices(const int32 Index,const TArray<int32> & InIndices)
```

AST · строки 61–61

```
61 Записывает в MSecondIndices[Index] значение InIndices
```

<a id="sym-1404601"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::Weights

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 63 · function

```
const TArrayCollectionArray<TArray<FSolverReal>> & Chaos::Softs::FGaussSeidelSpringConstraintData::Weights() const
```

Границы Ctags · строки 63–63

```
63 Возвращает MWeights
```

<a id="sym-1404602"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::GetWeights

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 64 · function

```
const TArray<FSolverReal> & Chaos::Softs::FGaussSeidelSpringConstraintData::GetWeights(const int32 Index) const
```

Возвращает результат индексирования MWeights значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MWeights.

Границы Ctags · строки 64–64

```
64 Возвращает MWeights[Index]
```

<a id="sym-1404603"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::SetWeights

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 65 · function

```
void Chaos::Softs::FGaussSeidelSpringConstraintData::SetWeights(const int32 Index,const TArray<FSolverReal> & InWeights)
```

AST · строки 65–65

```
65 Записывает в MWeights[Index] значение InWeights
```

<a id="sym-1404604"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::SecondWeights

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 67 · function

```
const TArrayCollectionArray<TArray<FSolverReal>> & Chaos::Softs::FGaussSeidelSpringConstraintData::SecondWeights() const
```

Границы Ctags · строки 67–67

```
67 Возвращает MSecondWeights
```

<a id="sym-1404605"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::GetSecondWeights

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 68 · function

```
const TArray<FSolverReal> & Chaos::Softs::FGaussSeidelSpringConstraintData::GetSecondWeights(const int32 Index) const
```

Возвращает результат индексирования MSecondWeights значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MSecondWeights.

Границы Ctags · строки 68–68

```
68 Возвращает MSecondWeights[Index]
```

<a id="sym-1404606"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::SetSecondWeights

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 69 · function

```
void Chaos::Softs::FGaussSeidelSpringConstraintData::SetSecondWeights(const int32 Index,const TArray<FSolverReal> & InWeights)
```

AST · строки 69–69

```
69 Записывает в MSecondWeights[Index] значение InWeights
```

<a id="sym-1404607"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::GetIsAnisotropic

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 71 · function

```
const bool Chaos::Softs::FGaussSeidelSpringConstraintData::GetIsAnisotropic(const int32 Index) const
```

Возвращает результат индексирования MIsAnisotropic значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MIsAnisotropic.

AST · строки 71–71

```
71 Возвращает MIsAnisotropic[Index]
```

<a id="sym-1404608"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::SetIsAnisotropic

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 72 · function

```
void Chaos::Softs::FGaussSeidelSpringConstraintData::SetIsAnisotropic(const int32 Index,const bool InIsAnisotropic)
```

AST · строки 72–72

```
72 Записывает в MIsAnisotropic[Index] значение InIsAnisotropic
```

<a id="sym-1404609"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::Normals

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 74 · function

```
const TArrayCollectionArray<TVec3<FSolverReal>> & Chaos::Softs::FGaussSeidelSpringConstraintData::Normals() const
```

Границы Ctags · строки 74–74

```
74 Возвращает MNormals
```

<a id="sym-1404610"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::GetNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 75 · function

```
const TVec3<FSolverReal> & Chaos::Softs::FGaussSeidelSpringConstraintData::GetNormal(const int32 Index) const
```

Возвращает результат индексирования MNormals значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MNormals.

Границы Ctags · строки 75–75

```
75 Возвращает MNormals[Index]
```

<a id="sym-1404611"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::SetNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 76 · function

```
void Chaos::Softs::FGaussSeidelSpringConstraintData::SetNormal(const int32 Index,const TVec3<FSolverReal> & InNormal)
```

AST · строки 76–76

```
76 Записывает в MNormals[Index] значение InNormal
```

<a id="sym-1404612"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::Stiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 78 · function

```
const TArrayCollectionArray<FSolverReal> & Chaos::Softs::FGaussSeidelSpringConstraintData::Stiffness() const
```

Границы Ctags · строки 78–78

```
78 Возвращает MStiffness
```

<a id="sym-1404613"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::GetStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 79 · function

```
FSolverReal Chaos::Softs::FGaussSeidelSpringConstraintData::GetStiffness(const int32 Index) const
```

Возвращает результат индексирования MStiffness значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MStiffness.

AST · строки 79–79

```
79 Возвращает MStiffness[Index]
```

<a id="sym-1404614"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::SetStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 80 · function

```
void Chaos::Softs::FGaussSeidelSpringConstraintData::SetStiffness(const int32 Index,const FSolverReal InStiffness)
```

AST · строки 80–80

```
80 Записывает в MStiffness[Index] значение InStiffness
```

<a id="sym-1404615"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::GetIsZeroRestLength

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 82 · function

```
const bool Chaos::Softs::FGaussSeidelSpringConstraintData::GetIsZeroRestLength(const int32 Index) const
```

Возвращает результат индексирования MIsZeroRestLength значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MIsZeroRestLength.

AST · строки 82–82

```
82 Возвращает MIsZeroRestLength[Index]
```

<a id="sym-1404616"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::SetIsZeroRestLength

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 83 · function

```
void Chaos::Softs::FGaussSeidelSpringConstraintData::SetIsZeroRestLength(const int32 Index,const bool InIsZeroRestLength)
```

AST · строки 83–83

```
83 Записывает в MIsZeroRestLength[Index] значение InIsZeroRestLength
```

<a id="sym-1404617"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::SetRestLength

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 85 · function

```
void Chaos::Softs::FGaussSeidelSpringConstraintData::SetRestLength(const int32 Index,const FSolverReal InRestLength)
```

AST · строки 85–85

```
85 Записывает в MRestLength[Index] значение InRestLength
```

<a id="sym-1404618"></a>

## Chaos::Softs::FGaussSeidelSpringConstraintData::GetSingleConstraintData

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 87 · prototype

```
const FGaussSeidelSpringConstraintSingleData Chaos::Softs::FGaussSeidelSpringConstraintData::GetSingleConstraintData(const int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396232)

<a id="sym-1404619"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::FGaussSeidelSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 106 · prototype

```
Chaos::Softs::FGaussSeidelSpringConstraints::FGaussSeidelSpringConstraints(const TArray<TArray<int32>> & InIndices,const TArray<TArray<FSolverReal>> & InWeights,const TArray<FSolverReal> & InStiffness,const TArray<TArray<int32>> & InSecondIndices,const TArray<TArray<FSolverReal>> & InSecondWeights,const TArray<bool> & InIsAnisotropic,const TArray<bool> & InZeroRestLength,const FDeformableXPBDWeightedSpringConstraintParams & InParams)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396233)

Комментарий исходника

```
TODO(Yizhou): Add unittest for Gauss Seidel Weak Constraints
```

<a id="sym-1404620"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::FGaussSeidelSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 118 · prototype

```
Chaos::Softs::FGaussSeidelSpringConstraints::FGaussSeidelSpringConstraints(const TArray<TArray<int32>> & InIndices,const TArray<TArray<FSolverReal>> & InWeights,const TArray<FSolverReal> & InStiffness,const TArray<TArray<int32>> & InSecondIndices,const TArray<TArray<FSolverReal>> & InSecondWeights,const FDeformableXPBDWeightedSpringConstraintParams & InParams,bool bIsAnisotropic,bool bIsZeroRestLength)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396234)

Комментарий исходника

```
Scalar-bool overload: applies the same bIsAnisotropic and bIsZeroRestLength to all constraints
```

<a id="sym-1404621"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::FGaussSeidelSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 130 · prototype

```
Chaos::Softs::FGaussSeidelSpringConstraints::FGaussSeidelSpringConstraints(const TArray<TArray<int32>> & InIndices,const TArray<TArray<FSolverReal>> & InWeights,const TArray<FSolverReal> & InStiffness,const TArray<TArray<int32>> & InSecondIndices,const TArray<TArray<FSolverReal>> & InSecondWeights,const FDeformableXPBDWeightedSpringConstraintParams & InParams)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396235)

<a id="sym-1404622"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::~FGaussSeidelSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 144 · prototype

```
Chaos::Softs::FGaussSeidelSpringConstraints::~FGaussSeidelSpringConstraints()
```

Явное объявление · строки 144–144

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1404623"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::ComputeInitialWCData

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 146 · prototype

```
void Chaos::Softs::FGaussSeidelSpringConstraints::ComputeInitialWCData(const FSolverParticlesRange & InParticles)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396236)

<a id="sym-1404624"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::ComputeInitialWCData

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 147 · prototype

```
void Chaos::Softs::FGaussSeidelSpringConstraints::ComputeInitialWCData(const FSolverParticles & InParticles)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396237)

<a id="sym-1404625"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::AddWCHessian

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 149 · prototype

```
void Chaos::Softs::FGaussSeidelSpringConstraints::AddWCHessian(const int32 ParticleIdx,const FSolverReal Dt,Chaos::PMatrix<FSolverReal,3,3> & ParticleHessian) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396238)

<a id="sym-1404626"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::AddExtraConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 151 · prototype

```
void Chaos::Softs::FGaussSeidelSpringConstraints::AddExtraConstraints(const TArray<TArray<int32>> & InIndices,const TArray<TArray<FSolverReal>> & InWeights,const TArray<FSolverReal> & InStiffness,const TArray<TArray<int32>> & InSecondIndices,const TArray<TArray<FSolverReal>> & InSecondWeights,const TArray<bool> & InIsAnisotropic,const TArray<bool> & InIsZeroRestLength)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396239)

<a id="sym-1404627"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 159 · prototype

```
void Chaos::Softs::FGaussSeidelSpringConstraints::Init(const FSolverParticlesRange & InParticles,const FSolverReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396240)

<a id="sym-1404628"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 160 · prototype

```
void Chaos::Softs::FGaussSeidelSpringConstraints::Init(const FSolverParticles & InParticles,const FSolverReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396241)

<a id="sym-1404629"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::CollisionDetectionBVH

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 163 · prototype

```
void Chaos::Softs::FGaussSeidelSpringConstraints::CollisionDetectionBVH(const FSolverParticles & Particles,const TArray<TVec3<int32>> & SurfaceElements,const TArray<int32> & ComponentIndex,float DetectRadius=1.f,float PositionTargetStiffness=10000.f,bool UseAnisotropicSpring=true)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396242)

Комментарий исходника

```
CollisionDetectionSpatialHash should be faster than CollisionDetectionBVH
```

<a id="sym-1404630"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::CollisionDetectionSpatialHash

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 166 · prototype

```
void Chaos::Softs::FGaussSeidelSpringConstraints::CollisionDetectionSpatialHash(const FSolverParticles & Particles,const TArray<int32> & SurfaceVertices,const FTriangleMesh & TriangleMesh,const TArray<int32> & ComponentIndex,const SpatialAccelerator & Spatial,float DetectRadius=1.f,float PositionTargetStiffness=10000.f,bool UseAnisotropicSpring=true)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396267)

<a id="sym-1404631"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::CollisionDetectionSpatialHashInComponent

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 169 · prototype

```
void Chaos::Softs::FGaussSeidelSpringConstraints::CollisionDetectionSpatialHashInComponent(const FSolverParticles & Particles,const TArray<int32> & SurfaceVertices,const FTriangleMesh & TriangleMesh,const TMap<int32,TSet<int32>> & ExcludeMap,const SpatialAccelerator & Spatial,float DetectRadius=0.f,float PositionTargetStiffness=10000.f,bool UseAnisotropicSpring=true)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396270)

<a id="sym-1404632"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::ComputeCollisionWCDataSimplified

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 171 · prototype

```
void Chaos::Softs::FGaussSeidelSpringConstraints::ComputeCollisionWCDataSimplified(TArray<TArray<int32>> & ExtraConstraints,TArray<TArray<int32>> & ExtraWCIncidentElements,TArray<TArray<int32>> & ExtraWCIncidentElementsLocal)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396243)

<a id="sym-1404633"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::GetStaticConstraintArrays

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 173 · prototype

```
const TArray<TArray<int32>> & Chaos::Softs::FGaussSeidelSpringConstraints::GetStaticConstraintArrays(const TArray<TArray<int32>> * & OutIncidentElements,const TArray<TArray<int32>> * & OutIncidentElementsLocal) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396244)

<a id="sym-1404634"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::GetStaticConstraintArrays

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 176 · prototype

```
const TArray<TArray<int32>> & Chaos::Softs::FGaussSeidelSpringConstraints::GetStaticConstraintArrays(TArray<TArray<int32>> & IncidentElements,TArray<TArray<int32>> & IncidentElementsLocal) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396245)

<a id="sym-1404635"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::GetDynamicConstraintArrays

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 178 · prototype

```
TArray<TArray<int32>> Chaos::Softs::FGaussSeidelSpringConstraints::GetDynamicConstraintArrays(TArray<TArray<int32>> & IncidentElements,TArray<TArray<int32>> & IncidentElementsLocal) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396246)

<a id="sym-1404636"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::AddZeroRestLengthWCResidualAndHessian

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 181 · prototype

```
void Chaos::Softs::FGaussSeidelSpringConstraints::AddZeroRestLengthWCResidualAndHessian(const FSolverParticles & InParticles,const int32 ConstraintIndex,const int32 LocalIndex,const FSolverReal Dt,TVec3<FSolverReal> & ParticleResidual,Chaos::PMatrix<FSolverReal,3,3> & ParticleHessian) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396247)

<a id="sym-1404637"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::AddWCResidual

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 183 · prototype

```
void Chaos::Softs::FGaussSeidelSpringConstraints::AddWCResidual(const FSolverParticlesRange & InParticles,const int32 ConstraintIndex,const int32 LocalIndex,const FSolverReal Dt,TVec3<FSolverReal> & ParticleResidual,Chaos::PMatrix<FSolverReal,3,3> & ParticleHessian) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396248)

<a id="sym-1404638"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::AddWCResidual

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 185 · prototype

```
void Chaos::Softs::FGaussSeidelSpringConstraints::AddWCResidual(const FSolverParticles & InParticles,const int32 ConstraintIndex,const int32 LocalIndex,const FSolverReal Dt,TVec3<FSolverReal> & ParticleResidual,Chaos::PMatrix<FSolverReal,3,3> & ParticleHessian) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396249)

<a id="sym-1404639"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::GetInitialWCSize

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 187 · function

```
int32 Chaos::Softs::FGaussSeidelSpringConstraints::GetInitialWCSize() const
```

AST · строки 187–187

```
187 Возвращает InitialWCSize
```

<a id="sym-1404640"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::GetConstraintsData

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 188 · function

```
const FGaussSeidelSpringConstraintData & Chaos::Softs::FGaussSeidelSpringConstraints::GetConstraintsData() const
```

Границы Ctags · строки 188–188

```
188 Возвращает ConstraintsData
```

<a id="sym-1404641"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::SetConstraintsRestLength

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 191 · prototype

```
void Chaos::Softs::FGaussSeidelSpringConstraints::SetConstraintsRestLength(const FSolverParticlesRange & InParticles,const FSolverParticlesRange & InSecondParticles)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396250)

<a id="sym-1404642"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::UpdateTriangleNormalAndNodalWeight

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 193 · prototype

```
void Chaos::Softs::FGaussSeidelSpringConstraints::UpdateTriangleNormalAndNodalWeight(const FSolverParticlesRange & InParticles,const FSolverParticlesRange & InSecondParticles,bool bUseParticleX)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396251)

<a id="sym-1404643"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::ComputeSpringEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 195 · prototype

```
TVec3<FSolverReal> Chaos::Softs::FGaussSeidelSpringConstraints::ComputeSpringEdge(const FSolverParticlesRange & InParticles,const FSolverParticlesRange & InSecondParticles,const TArray<int32> & LocalIndices,const TArray<int32> & LocalSecondIndices,const TArray<FSolverReal> & Weight,const TArray<FSolverReal> & SecondWeight,bool bUseParticleX) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396252)

<a id="sym-1404644"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::ComputeSpringEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 199 · prototype

```
TVec3<FSolverReal> Chaos::Softs::FGaussSeidelSpringConstraints::ComputeSpringEdge(const FSolverParticles & InParticles,const FSolverParticles & InSecondParticles,const TArray<int32> & LocalIndices,const TArray<int32> & LocalSecondIndices,const TArray<FSolverReal> & Weight,const TArray<FSolverReal> & SecondWeight,bool bUseParticleX) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396254)

<a id="sym-1404645"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::ComputeSpringEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 203 · prototype

```
TVec3<FSolverReal> Chaos::Softs::FGaussSeidelSpringConstraints::ComputeSpringEdge(const FSolverParticlesRange & InParticles,const TArray<int32> & LocalIndices,const TArray<int32> & LocalSecondIndices,const TArray<FSolverReal> & Weight,const TArray<FSolverReal> & SecondWeight,bool bUseParticleX) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396255)

<a id="sym-1404646"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::ComputeSpringEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 207 · prototype

```
TVec3<FSolverReal> Chaos::Softs::FGaussSeidelSpringConstraints::ComputeSpringEdge(const FSolverParticles & InParticles,const TArray<int32> & LocalIndices,const TArray<int32> & LocalSecondIndices,const TArray<FSolverReal> & Weight,const TArray<FSolverReal> & SecondWeight,bool bUseParticleX) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396256)

<a id="sym-1404647"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::SetNoCollisionData

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 210 · prototype

```
void Chaos::Softs::FGaussSeidelSpringConstraints::SetNoCollisionData()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396257)

<a id="sym-1404648"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::ComputeIncidentElements

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 224 · prototype

```
void Chaos::Softs::FGaussSeidelSpringConstraints::ComputeIncidentElements()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396258)

<a id="sym-1404649"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::UpdateTriangleNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 226 · prototype

```
void Chaos::Softs::FGaussSeidelSpringConstraints::UpdateTriangleNormal(const FSolverParticlesRange & InParticles,const FSolverParticlesRange & InSecondParticles,bool bUseParticleX)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396259)

<a id="sym-1404650"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::UpdateNodalWeight

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 228 · prototype

```
void Chaos::Softs::FGaussSeidelSpringConstraints::UpdateNodalWeight(const FSolverParticlesRange & InParticles,const FSolverParticlesRange & InSecondParticles,bool bUseParticleX)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396261)

<a id="sym-1404651"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::UpdateTriangleNormalAndNodalWeight

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 230 · prototype

```
void Chaos::Softs::FGaussSeidelSpringConstraints::UpdateTriangleNormalAndNodalWeight(const FSolverParticlesRange & InParticles,bool bUseParticleX)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396262)

<a id="sym-1404652"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::Resize

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 232 · prototype

```
void Chaos::Softs::FGaussSeidelSpringConstraints::Resize(int32 Size)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396263)

<a id="sym-1404653"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::UpdatePointTriangleCollisionWCData

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 234 · prototype

```
void Chaos::Softs::FGaussSeidelSpringConstraints::UpdatePointTriangleCollisionWCData(const FSolverParticles & Particles)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396264)

<a id="sym-1404654"></a>

## Chaos::Softs::FGaussSeidelSpringConstraints::VisualizeAllBindings

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/GaussSeidelWeakConstraints.h, строка 236 · prototype

```
void Chaos::Softs::FGaussSeidelSpringConstraints::VisualizeAllBindings(const FSolverParticlesRange & InParticles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396265)

<a id="sym-1404655"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/MuscleActivationConstraints.h, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMuscleActivationConstraint,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1404656"></a>

## Chaos::Softs::FMuscleActivationTetrahedralConstraints::FMuscleActivationTetrahedralConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/MuscleActivationConstraints.h, строка 21 · function

```
Chaos::Softs::FMuscleActivationTetrahedralConstraints::FMuscleActivationTetrahedralConstraints()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1404657"></a>

## Chaos::Softs::FMuscleActivationTetrahedralConstraints::~FMuscleActivationTetrahedralConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/MuscleActivationConstraints.h, строка 23 · prototype

```
Chaos::Softs::FMuscleActivationTetrahedralConstraints::~FMuscleActivationTetrahedralConstraints()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1404658"></a>

## Chaos::Softs::FMuscleActivationTetrahedralConstraints::AddMuscles

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/MuscleActivationConstraints.h, строка 25 · function

```
void Chaos::Softs::FMuscleActivationTetrahedralConstraints::AddMuscles(const FSolverParticles & RestParticles,const Facade & FMuscleActivation,int32 VertexOffset=0,int32 ElementOffset=0)
```

AST · строки 25–84

```
27 Цикл — for (int MuscleIdx = 0; MuscleIdx < FMuscleActivation.NumMuscles(); MuscleIdx++)
29   Объявляет — Data MuscleActivationData = FMuscleActivation.GetMuscleActivationData(MuscleIdx);
30   Если (FMuscleActivation.IsValidGeometryIndex(MuscleActivationData.GeometryGroupIndex))
32     Если (ensureMsgf(MuscleActivationData.MuscleLengthRatioThresholdForMaxActivation > 0 && MuscleActivationData.MuscleLengthRatioThresholdForMaxActivation < 1, TEXT("MuscleLengthRatioThresholdForMaxActivation %f of muscle indexed %d is out of range (0,1), please check your setup."), MuscleActivationData.MuscleLengthRatioThresholdForMaxActivation, MuscleIdx) && ensureMsgf(MuscleActivationData.MuscleActivationElement.Num() == MuscleActivationData.FiberDirectionMatrix.Num(), TEXT("MuscleActivationElement size %d is not equal to FiberDirectionMatrix size %d for muscle indexed %d"), MuscleActivationData.MuscleActivationElement.Num(), MuscleActivationData.FiberDirectionMatrix.Num(), MuscleIdx) && ensureMsgf(MuscleActivationData.FiberLengthRatioAtMaxActivation > 0 && MuscleActivationData.FiberLengthRatioAtMaxActivation < 1, TEXT("FiberLengthRatioAtMaxActivation %f of muscle indexed %d is out of range (0,1), please check your setup."), MuscleActivationData.FiberLengthRatioAtMaxActivation, MuscleIdx) && ensureMsgf(MuscleActivationData.InflationVolumeScale > 0, TEXT("FiberLengthRatioAtMaxActivation %f of muscle indexed %d is <= 0, please check your setup."), MuscleActivationData.InflationVolumeScale, MuscleIdx))
46       Обновляет MuscleActivationData.OriginInsertionPair[0] операцией += с VertexOffset
47       Обновляет MuscleActivationData.OriginInsertionPair[1] операцией += с VertexOffset
48       Если (!RestParticles.XArray().IsValidIndex(MuscleActivationData.OriginInsertionPair[0]) || !RestParticles.XArray().IsValidIndex(MuscleActivationData.OriginInsertionPair[1]))
51         Вызывает UE_LOGF(LogMuscleActivationConstraint, Error, "Muscle Idx[%d] has invalid origin[%d] or insertion[%d].", MuscleIdx, MuscleActivationData.OriginInsertionPair[0], MuscleActivationData.OriginInsertionPair[1])
53         Переходит к следующей итерации — continue;
55       Объявляет — const int32 OldSize = MuscleActivationElement.AddDefaulted(1);
56       Вызывает FiberDirectionMatrix.AddDefaulted(1)
57       Вызывает ContractionVolumeScale.AddDefaulted(1)
58       Цикл — for (int32 i = 0; i < MuscleActivationData.MuscleActivationElement.Num(); i++)
60         Если (FMuscleActivation.IsValidElementIndex(MuscleActivationData.MuscleActivationElement[i]))
62           Вызывает MuscleActivationElement[OldSize].Add(MuscleActivationData.MuscleActivationElement[i] + ElementOffset)
63           Вызывает FiberDirectionMatrix[OldSize].Add(MuscleActivationData.FiberDirectionMatrix[i])
64           Вызывает ContractionVolumeScale[OldSize].Add(MuscleActivationData.ContractionVolumeScale[i])
67       Вызывает FiberLengthRatioAtMaxActivation.Add(MuscleActivationData.FiberLengthRatioAtMaxActivation)
68       Вызывает MuscleLengthRatioThresholdForMaxActivation.Add(MuscleActivationData.MuscleLengthRatioThresholdForMaxActivation)
69       Вызывает InflationVolumeScale.Add(MuscleActivationData.InflationVolumeScale)
70       Вызывает OriginInsertionPair.Add(MuscleActivationData.OriginInsertionPair)
71       Вызывает MuscleRestLength.Add((RestParticles.GetX(MuscleActivationData.OriginInsertionPair[0]) - RestParticles.GetX(MuscleActivationData.OriginInsertionPair[1])).Size())
72       Вызывает MuscleActivation.Add(FSolverReal(0))
73       Вызывает MuscleVertexOffset.Add(FMuscleActivation.MuscleVertexOffset(MuscleIdx))
74       Вызывает MuscleVertexCount.Add(FMuscleActivation.NumMuscleVertices(MuscleIdx))
75       Вызывает LengthActivationCurves.Add(FMuscleActivation.GetLengthActivationCurve(MuscleIdx))
78   Иначе
80     Вызывает UE_LOGF(LogMuscleActivationConstraint, Error, "Muscle Idx[%d] has invalid geometry index[%d].", MuscleIdx, MuscleActivationData.GeometryGroupIndex)
```

<a id="sym-1404659"></a>

## Chaos::Softs::FMuscleActivationTetrahedralConstraints::UpdateLengthBasedMuscleActivation

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/MuscleActivationConstraints.h, строка 86 · function

```
void Chaos::Softs::FMuscleActivationTetrahedralConstraints::UpdateLengthBasedMuscleActivation(const FSolverParticles & InParticles)
```

AST · строки 86–116

```
88 Цикл — for (int32 MuscleIdx = 0; MuscleIdx < MuscleActivationElement.Num(); MuscleIdx++)
90   Если (ensureMsgf(MuscleLengthRatioThresholdForMaxActivation[MuscleIdx] > 0 && MuscleLengthRatioThresholdForMaxActivation[MuscleIdx] < 1, TEXT("MuscleLengthRatioThresholdForMaxActivation %f of muscle indexed %d is out of range (0,1), please check your setup."), MuscleLengthRatioThresholdForMaxActivation[MuscleIdx], MuscleIdx))
95     Объявляет — const FSolverReal MuscleLengthRatio = (InParticles.P(OriginInsertionPair[MuscleIdx][0]) - InParticles.P(OriginInsertionPair[MuscleIdx][1])).Size() / MuscleRestLength[MuscleIdx];
96     Если (MuscleLengthRatio >= FSolverReal(1))
99       Записывает в MuscleActivation[MuscleIdx] значение FSolverReal(0)
101     Иначе
103       Объявляет — FSolverReal NormalizedMuscleLengthLevel = FMath::Clamp((FSolverReal(1) - MuscleLengthRatio) / (FSolverReal(1) - MuscleLengthRatioThresholdForMaxActivation[MuscleIdx]), FSolverReal(0), FSolverReal(1));
104       Если (LengthActivationCurves[MuscleIdx].GetNumKeys())
106         Записывает в MuscleActivation[MuscleIdx] значение LengthActivationCurves[MuscleIdx].Eval(NormalizedMuscleLengthLevel)
108       Иначе
111         Записывает в MuscleActivation[MuscleIdx] значение NormalizedMuscleLengthLevel
```

<a id="sym-1404660"></a>

## Chaos::Softs::FMuscleActivationTetrahedralConstraints::ApplyMuscleActivation

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/MuscleActivationConstraints.h, строка 118 · function

```
void Chaos::Softs::FMuscleActivationTetrahedralConstraints::ApplyMuscleActivation(FXPBDCorotatedTetrahedralConstraints & Constraints) const
```

AST · строки 118–135

```
120 Цикл — for (int32 MuscleIdx = 0; MuscleIdx < MuscleActivationElement.Num(); MuscleIdx++)
122   Если (ensureMsgf(MuscleActivationElement[MuscleIdx].Num() == FiberDirectionMatrix[MuscleIdx].Num(), TEXT("MuscleActivationElement[%d].Num() = %d, not equal to FiberDirectionMatrix[%d].Num() = %d"), MuscleIdx, MuscleActivationElement[MuscleIdx].Num(), MuscleIdx, FiberDirectionMatrix[MuscleIdx].Num()) && ensureMsgf(FiberLengthRatioAtMaxActivation[MuscleIdx] > 0 && FiberLengthRatioAtMaxActivation[MuscleIdx] < 1, TEXT("FiberLengthRatioAtMaxActivation %f of muscle indexed %d is out of range (0,1), please check your setup."), FiberLengthRatioAtMaxActivation[MuscleIdx], MuscleIdx))
128     Объявляет — const FSolverReal FiberLengthRatio = FSolverReal(1) - MuscleActivation[MuscleIdx] * (FSolverReal(1) - FiberLengthRatioAtMaxActivation[MuscleIdx]);
129     Цикл — for (int32 ElemIdx = 0; ElemIdx < MuscleActivationElement[MuscleIdx].Num(); ElemIdx++)
131       Вызывает Constraints.ModifyDmInverseFromMuscleLength(MuscleActivationElement[MuscleIdx][ElemIdx], FiberLengthRatio, FiberDirectionMatrix[MuscleIdx][ElemIdx], ContractionVolumeScale[MuscleIdx][ElemIdx])
```

<a id="sym-1404661"></a>

## Chaos::Softs::FMuscleActivationTetrahedralConstraints::ApplyInflationVolumeScale

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/MuscleActivationConstraints.h, строка 137 · function

```
void Chaos::Softs::FMuscleActivationTetrahedralConstraints::ApplyInflationVolumeScale(FXPBDCorotatedTetrahedralConstraints & Constraints) const
```

AST · строки 137–152

```
139 Цикл — for (int32 MuscleIdx = 0; MuscleIdx < MuscleActivationElement.Num(); MuscleIdx++)
141   Если (ensureMsgf(MuscleActivationElement[MuscleIdx].Num() == FiberDirectionMatrix[MuscleIdx].Num(), TEXT("MuscleActivationElement[%d].Num() = %d, not equal to FiberDirectionMatrix[%d].Num() = %d"), MuscleIdx, MuscleActivationElement[MuscleIdx].Num(), MuscleIdx, FiberDirectionMatrix[MuscleIdx].Num()) && ensureMsgf(InflationVolumeScale[MuscleIdx] > 0, TEXT("InflationVolumeScale %f of muscle indexed %d is <= 0, please check your setup."), InflationVolumeScale[MuscleIdx], MuscleIdx))
146     Цикл — for (int32 ElemIdx = 0; ElemIdx < MuscleActivationElement[MuscleIdx].Num(); ElemIdx++)
148       Вызывает Constraints.ModifyDmInverseSaveFromInflationVolumeScale(MuscleActivationElement[MuscleIdx][ElemIdx], InflationVolumeScale[MuscleIdx], FiberDirectionMatrix[MuscleIdx][ElemIdx])
```

<a id="sym-1404662"></a>

## Chaos::Softs::FMuscleActivationTetrahedralConstraints::NumMuscles

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/MuscleActivationConstraints.h, строка 154 · function

```
int32 Chaos::Softs::FMuscleActivationTetrahedralConstraints::NumMuscles()
```

Возвращает результат MuscleActivationElement.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает MuscleActivationElement.Num()
```

<a id="sym-1404663"></a>

## Chaos::Softs::FMuscleActivationTetrahedralConstraints::GetMuscleVertexOffset

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/MuscleActivationConstraints.h, строка 155 · function

```
int32 Chaos::Softs::FMuscleActivationTetrahedralConstraints::GetMuscleVertexOffset(int32 MuscleIndex)
```

Возвращает результат индексирования MuscleVertexOffset значением MuscleIndex. Проверка допустимости индекса внутри оператора [] зависит от типа MuscleVertexOffset.

AST · строки 155–155

```
155 Возвращает MuscleVertexOffset[MuscleIndex]
```

<a id="sym-1404664"></a>

## Chaos::Softs::FMuscleActivationTetrahedralConstraints::GetMuscleVertexCount

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/MuscleActivationConstraints.h, строка 156 · function

```
int32 Chaos::Softs::FMuscleActivationTetrahedralConstraints::GetMuscleVertexCount(int32 MuscleIndex)
```

Возвращает результат индексирования MuscleVertexCount значением MuscleIndex. Проверка допустимости индекса внутри оператора [] зависит от типа MuscleVertexCount.

AST · строки 156–156

```
156 Возвращает MuscleVertexCount[MuscleIndex]
```

<a id="sym-1404665"></a>

## Chaos::Softs::FMuscleActivationTetrahedralConstraints::GetMuscleActivation

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/MuscleActivationConstraints.h, строка 159 · function

```
FSolverReal Chaos::Softs::FMuscleActivationTetrahedralConstraints::GetMuscleActivation(int32 MuscleIndex) const
```

AST · строки 159–165

```
160 Если (MuscleActivation.IsValidIndex(MuscleIndex))
162   Возвращает MuscleActivation[MuscleIndex]
164 Возвращает FSolverReal(0)
```

<a id="sym-1404666"></a>

## Chaos::Softs::FMuscleActivationTetrahedralConstraints::SetMuscleActivation

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/MuscleActivationConstraints.h, строка 168 · function

```
bool Chaos::Softs::FMuscleActivationTetrahedralConstraints::SetMuscleActivation(int32 MuscleIndex,FSolverReal InMuscleActivation)
```

AST · строки 168–176

```
170 Если (MuscleActivation.IsValidIndex(MuscleIndex))
172   Записывает в MuscleActivation[MuscleIndex] значение FMath::Clamp(InMuscleActivation, FSolverReal(0), FSolverReal(1))
173   Возвращает true
175 Возвращает false
```

<a id="sym-1404667"></a>

## Chaos::Utilities::GetTetFaces

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/Utilities.h, строка 24 · function

```
void Chaos::Utilities::GetTetFaces(const FIntVector4 & Tet,FIntVector3 & Face1,FIntVector3 & Face2,FIntVector3 & Face3,FIntVector3 & Face4,const bool invert)
```

AST · строки 24–50

```
32 Объявляет — const int32 i = Tet[0];
33 Объявляет — const int32 j = Tet[1];
34 Объявляет — const int32 k = Tet[2];
35 Объявляет — const int32 l = Tet[3];
36 Если (invert)
38   Записывает в Face1 значение { i, k, j }
39   Записывает в Face2 значение { i, j, l }
40   Записывает в Face3 значение { i, l, k }
41   Записывает в Face4 значение { j, k, l }
43 Иначе
45   Записывает в Face1 значение { i, j, k }
46   Записывает в Face2 значение { i, l, j }
47   Записывает в Face3 значение { i, k, l }
48   Записывает в Face4 значение { j, l, k }
```

<a id="sym-1404668"></a>

## Chaos::Utilities::GetMin

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/Utilities.h, строка 53 · function

```
int32 Chaos::Utilities::GetMin(const FIntVector3 & V)
```

Возвращает результат FMath::Min3 с аргументами V[0], V[1], V[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает FMath::Min3(V[0], V[1], V[2])
```

<a id="sym-1404669"></a>

## Chaos::Utilities::GetMid

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/Utilities.h, строка 58 · function

```
int32 Chaos::Utilities::GetMid(const FIntVector3 & V)
```

AST · строки 58–65

```
60 Объявляет — const int32 X = V[0];
60 Объявляет — const int32 Y = V[1];
60 Объявляет — const int32 Z = V[2];
61 Объявляет — const int32 XmY = X - Y;
62 Объявляет — const int32 YmZ = Y - Z;
63 Объявляет — const int32 XmZ = X - Z;
64 Возвращает (XmY * YmZ > -1 ? Y : XmY * XmZ < 1 ? X : Z)
```

<a id="sym-1404670"></a>

## Chaos::Utilities::GetMax

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/Utilities.h, строка 67 · function

```
int32 Chaos::Utilities::GetMax(const FIntVector3 & V)
```

Возвращает результат FMath::Max3 с аргументами V[0], V[1], V[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает FMath::Max3(V[0], V[1], V[2])
```

<a id="sym-1404671"></a>

## Chaos::Utilities::GetOrdered

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/Utilities.h, строка 72 · function

```
FIntVector3 Chaos::Utilities::GetOrdered(const FIntVector3 & V)
```

AST · строки 72–75

```
74 Возвращает FIntVector3(GetMin(V), GetMid(V), GetMax(V))
```

<a id="sym-1404672"></a>

## Chaos::Utilities::GetOrdered

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/Utilities.h, строка 77 · function

```
FIntVector4 Chaos::Utilities::GetOrdered(const FIntVector4 & V)
```

AST · строки 77–82

```
79 Объявляет — TArray<int32> VA = { V[0], V[1], V[2], V[3] };
80 Вызывает VA.Sort()
81 Возвращает FIntVector4(VA[0], VA[1], VA[2], VA[3])
```

<a id="sym-1404673"></a>

## Chaos::Utilities::GetSurfaceElements

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/Utilities.h, строка 85 · function

```
void Chaos::Utilities::GetSurfaceElements(const TArray<FIntVector4> & Tets,TArray<FIntVector3> & SurfaceElements,const bool KeepInteriorFaces=false,const bool InvertFaces=false)
```

AST · строки 85–180

```
91 Объявляет — FIntVector3 Faces[4];
93 Если (KeepInteriorFaces)
95   Вызывает SurfaceElements.Reserve(Tets.Num() * 4)
96   Перебор — for (const FIntVector4& Tet : Tets)
98     Вызывает GetTetFaces(Tet, Faces[0], Faces[1], Faces[2], Faces[3], InvertFaces)
99     Цикл — for (int i = 0; i < 4; i++)
100       Вызывает SurfaceElements.Add(Faces[i])
103 Иначе
105   Операция — typedef TMap<int32, TPair<uint8, FIntVector3>> ZToCount;
106   Операция — typedef TMap<int32, ZToCount> YToZ;
107   Операция — typedef TMap<int32, YToZ> XToY;
108   Объявляет — XToY CoordToCount;
110   Объявляет — int32 Idx = -1;
111   Объявляет — int32 Count = 0;
112   Перебор — for (const FIntVector4& Tet : Tets)
114     Операция — ++Idx
115     Если (!(Tet[0] != Tet[1] && Tet[0] != Tet[2] && Tet[0] != Tet[3] && Tet[1] != Tet[2] && Tet[1] != Tet[3] && Tet[2] != Tet[3]))
123       Переходит к следующей итерации — continue;
126     Вызывает GetTetFaces(Tet, Faces[0], Faces[1], Faces[2], Faces[3], InvertFaces)
127     Цикл — for (int i = 0; i < 4; i++)
129       Объявляет — const FIntVector3 OFace = GetOrdered(Faces[i]);
130       Вызывает check(OFace[0] <= OFace[1] && OFace[1] <= OFace[2])
131       Объявляет — const int32 OA = OFace[0];
132       Объявляет — const int32 OB = OFace[1];
133       Объявляет — const int32 OC = OFace[2];
135       Объявляет — auto& zc = CoordToCount.FindOrAdd(OFace[0]).FindOrAdd(OFace[1]);
136       Объявляет — auto zcIt = zc.Find(OFace[2]);
137       Если (zcIt == nullptr)
139         Вызывает zc.Add(OFace[2], TPair<uint8, FIntVector3>((uint8)1, Faces[i]))
141         Операция — Count++
143       Иначе
145         Операция — zcIt->Key++
149         Операция — Count--
154   Объявляет — size_t nonManifold = 0;
155   Вызывает SurfaceElements.Reserve(Count)
156   Перебор — for (auto& xyIt : CoordToCount)
158     Объявляет — const YToZ& yz = xyIt.Value;
159     Перебор — for (auto& yzIt : yz)
161       Объявляет — const ZToCount& zc = yzIt.Value;
162       Перебор — for (auto& zcIt : zc)
164         Объявляет — const uint8 FaceCount = zcIt.Value.Key;
165         Если (FaceCount == 1)
167           Вызывает SurfaceElements.Add(zcIt.Value.Value)
169         Иначе
169           Если (FaceCount > 2)
172             Операция — nonManifold++
```

<a id="sym-1404674"></a>

## Chaos::Utilities::FindClosestTriangle

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/Utilities.h, строка 183 · function

```
void Chaos::Utilities::FindClosestTriangle(const TArray<TVector<FRealSingle,3>> & Positions,const TArray<FIntVector3> & SurfaceElements,const TArray<TVector<FRealSingle,3>> & TrianglePositions,TArray<int32> & SurfaceTriangleIndices,TArray<TVector<FRealSingle,3>> & BarycentricWeights,const FRealSingle BoxSize=FRealSingle (10.))
```

AST · строки 183–233

```
191 Вызывает SurfaceTriangleIndices.Init(-1, Positions.Num())
192 Вызывает BarycentricWeights.Init(TVector<FRealSingle, 3>(0.), Positions.Num())
193 Объявляет — TArray<TVector<FRealSingle, 3>> TrianglePositionsTemp = TrianglePositions;
194 Объявляет — TParticles<FRealSingle, 3> TriangleParticles(MoveTemp(TrianglePositionsTemp));
195 Объявляет — TArray<FIntVector3> SurfaceElementsTemp = SurfaceElements;
196 Объявляет — TArray<uint16> MaterialIndices;
199 Объявляет — TArray<TVec3<int32>> Elements;
200 Вызывает Elements.Init(TVec3<int32>(0), SurfaceElements.Num())
201 Цикл — for (int32 i = 0; i < SurfaceElements.Num(); i++)
203   Записывает в Elements[i] значение TVec3<int32>(SurfaceElements[i][0], SurfaceElements[i][1], SurfaceElements[i][2])
205 Объявляет — auto TriangleMesh = MakeUnique<FTriangleMeshImplicitObject>(MoveTemp(TriangleParticles), MoveTemp(Elements), MoveTemp(MaterialIndices));
207 Цикл — for (int32 p = 0; p < Positions.Num(); p++)
209   Объявляет — TVector<FReal, 3> MinCorner = { Positions[p][0] - BoxSize / (FReal)2., Positions[p][1] - BoxSize / (FReal)2. , Positions[p][2] - BoxSize / (FReal)2. };
210   Объявляет — TVector<FReal, 3> MaxCorner = { Positions[p][0] + BoxSize / (FReal)2., Positions[p][1] + BoxSize / (FReal)2. , Positions[p][2] + BoxSize / (FReal)2. };
212   Объявляет — Chaos::FAABB3 QueryBox(MinCorner, MaxCorner);
214   Объявляет — int32 MinTriangleIndex = -1;
215   Объявляет — FRealSingle ClosestDistance = (FRealSingle)1e6;
216   Объявляет — TVector<FRealSingle, 3> ClosestBary;
217   Вызывает TriangleMesh->VisitTriangles(QueryBox, Chaos::FRigidTransform3(FMatrix44d::Identity), [&](const FTriangle& Triangle, const int32 TriangleIndex, const int32 VertexIndex0, const int32 VertexIndex1, const int32 VertexIndex2) { TVector<FRealSingle, 3> Bary; TVector<FRealSingle, 3> ClosestPoint = Chaos::FindClosestPointAndBaryOnTriangle(TrianglePositions[VertexIndex0], TrianglePositions[VertexIndex1], TrianglePositions[VertexIndex2], Positions[p], Bary); FRealSingle CurrentDistance = (Positions[p] - ClosestPoint).Size(); if (CurrentDistance < ClosestDistance) { ClosestDistance = CurrentDistance; MinTriangleIndex = TriangleIndex; ClosestBary = Bary; } })
230   Записывает в BarycentricWeights[p] значение ClosestBary
231   Записывает в SurfaceTriangleIndices[p] значение MinTriangleIndex
```

<a id="sym-1404675"></a>

## Chaos::Utilities::FindClosestTriangle::__anond0b02e2f0102

Source/Runtime/Experimental/Chaos/Public/Chaos/Deformable/Utilities.h, строка 218 · function

```
Chaos::Utilities::FindClosestTriangle::__anond0b02e2f0102(const FTriangle& Triangle, const int32 TriangleIndex, const int32 VertexIndex0, const int32 VertexIndex1, const int32 VertexIndex2)
```

Лямбда AST · строки 218–229

```
217 Захват лямбды — [&]
219 Объявляет — TVector<FRealSingle, 3> Bary;
220 Объявляет — TVector<FRealSingle, 3> ClosestPoint = Chaos::FindClosestPointAndBaryOnTriangle(TrianglePositions[VertexIndex0], TrianglePositions[VertexIndex1], TrianglePositions[VertexIndex2], Positions[p], Bary);
221 Объявляет — FRealSingle CurrentDistance = (Positions[p] - ClosestPoint).Size();
222 Если (CurrentDistance < ClosestDistance)
224   Записывает в ClosestDistance значение CurrentDistance
225   Записывает в MinTriangleIndex значение TriangleIndex
226   Записывает в ClosestBary значение Bary
```

<a id="sym-1404676"></a>

## Chaos::FMassMatrix::M

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 19 · function

```
FReal Chaos::FMassMatrix::M() const
```

AST · строки 19–22

```
21 Возвращает Mass
```

<a id="sym-1404677"></a>

## Chaos::FMassMatrix::I

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 24 · function

```
const FReal Chaos::FMassMatrix::I(int32 RowIndex,int32 ColIndex) const
```

AST · строки 24–29

```
26 Вызывает checkSlow(RowIndex < 3)
27 Вызывает checkSlow(ColIndex < 3)
28 Возвращает Inertia.M[RowIndex][ColIndex]
```

<a id="sym-1404678"></a>

## Chaos::FMassMatrix::Make

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 31 · function

```
FMassMatrix Chaos::FMassMatrix::Make(const FReal InM,const FMatrix33 & InI)
```

Возвращает результат FMassMatrix с аргументами InM, InI. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает FMassMatrix(InM, InI)
```

<a id="sym-1404679"></a>

## Chaos::FMassMatrix::Make

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 36 · function

```
FMassMatrix Chaos::FMassMatrix::Make(const FReal InM,FMatrix33 && InI)
```

AST · строки 36–39

```
38 Возвращает FMassMatrix(InM, MoveTemp(InI))
```

<a id="sym-1404680"></a>

## Chaos::FMassMatrix::Make

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 41 · function

```
FMassMatrix Chaos::FMassMatrix::Make(const FReal InM,const FRotation3 & Q,const FMatrix33 & InI)
```

Возвращает результат FMassMatrix с аргументами InM, Q, InI. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает FMassMatrix(InM, Q, InI)
```

<a id="sym-1404681"></a>

## Chaos::FMassMatrix::FMassMatrix

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 47 · function

```
Chaos::FMassMatrix::FMassMatrix(const FReal InM,const FMatrix33 & InI)
```

AST · строки 47–51

```
48 Инициализирует — : Mass(InM) , Inertia(InI)
50 Пустое тело функции.
```

<a id="sym-1404682"></a>

## Chaos::FMassMatrix::FMassMatrix

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 53 · function

```
Chaos::FMassMatrix::FMassMatrix(const FReal InM,FMatrix33 && InI)
```

AST · строки 53–57

```
54 Инициализирует — : Mass(InM) , Inertia(MoveTemp(InI))
56 Пустое тело функции.
```

<a id="sym-1404683"></a>

## Chaos::FMassMatrix::FMassMatrix

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 59 · function

```
Chaos::FMassMatrix::FMassMatrix(const FReal InM,const FRotation3 & Q,const FMatrix33 & InI)
```

AST · строки 59–63

```
60 Инициализирует — : Mass(InM) , Inertia(Utilities::ComputeWorldSpaceInertia(Q, InI))
62 Пустое тело функции.
```

<a id="sym-1404684"></a>

## Chaos::TDenseMatrix::TDenseMatrix

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 83 · function

```
Chaos::TDenseMatrix::TDenseMatrix()
```

AST · строки 83–87

```
84 Инициализирует — : NRows(0) , NCols(0)
86 Пустое тело функции.
```

<a id="sym-1404685"></a>

## Chaos::TDenseMatrix::TDenseMatrix

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 89 · function

```
Chaos::TDenseMatrix::TDenseMatrix(const int32 InNRows,const int32 InNCols)
```

AST · строки 89–93

```
90 Инициализирует — : NRows(InNRows) , NCols(InNCols)
92 Пустое тело функции.
```

<a id="sym-1404686"></a>

## Chaos::TDenseMatrix::TDenseMatrix

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 95 · function

```
Chaos::TDenseMatrix::TDenseMatrix(const TDenseMatrix<MaxElements> & A)
```

AST · строки 95–98

```
97 Записывает в *this значение A
```

<a id="sym-1404687"></a>

## Chaos::TDenseMatrix::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 100 · function

```
TDenseMatrix<MaxElements> & Chaos::TDenseMatrix::operator =(const TDenseMatrix<MaxElements> & A)
```

Границы Ctags · строки 100–108

```
102 Вызывает SetDimensions(A.NumRows(), A.NumColumns())
103 Цикл — for (int32 Index = 0; Index < NumElements(); ++Index)
105   Записывает в M[Index] значение A.M[Index]
107 Возвращает *this
```

<a id="sym-1404688"></a>

## Chaos::TDenseMatrix::NumRows

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 113 · function

```
int32 Chaos::TDenseMatrix::NumRows() const
```

AST · строки 113–116

```
115 Возвращает NRows
```

<a id="sym-1404689"></a>

## Chaos::TDenseMatrix::NumColumns

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 121 · function

```
int32 Chaos::TDenseMatrix::NumColumns() const
```

AST · строки 121–124

```
123 Возвращает NCols
```

<a id="sym-1404690"></a>

## Chaos::TDenseMatrix::NumElements

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 129 · function

```
int32 Chaos::TDenseMatrix::NumElements() const
```

AST · строки 129–132

```
131 Возвращает NRows * NCols
```

<a id="sym-1404691"></a>

## Chaos::TDenseMatrix::SetDimensions

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 138 · function

```
void Chaos::TDenseMatrix::SetDimensions(const int32 InNumRows,const int32 InNumColumns)
```

AST · строки 138–143

```
140 Вызывает check(InNumRows * InNumColumns <= MaxElements)
141 Записывает в NRows значение InNumRows
142 Записывает в NCols значение InNumColumns
```

<a id="sym-1404692"></a>

## Chaos::TDenseMatrix::AddRows

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 150 · function

```
int32 Chaos::TDenseMatrix::AddRows(const int32 InNumRows)
```

AST · строки 150–156

```
152 Вызывает check((NumRows() + InNumRows) * NumColumns() <= MaxElements)
153 Объявляет — const int32 NewRowIndex = NRows;
154 Записывает в NRows значение NRows + InNumRows
155 Возвращает NewRowIndex
```

<a id="sym-1404693"></a>

## Chaos::TDenseMatrix::At

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 161 · function

```
FReal & Chaos::TDenseMatrix::At(const int32 RowIndex,const int32 ColumnIndex)
```

Границы Ctags · строки 161–166

```
163 Вызывает checkSlow(RowIndex < NumRows())
164 Вызывает checkSlow(ColumnIndex < NumColumns())
165 Возвращает M[ElementIndex(RowIndex, ColumnIndex)]
```

<a id="sym-1404694"></a>

## Chaos::TDenseMatrix::At

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 171 · function

```
const FReal & Chaos::TDenseMatrix::At(const int32 RowIndex,const int32 ColumnIndex) const
```

Границы Ctags · строки 171–176

```
173 Вызывает checkSlow(RowIndex < NumRows())
174 Вызывает checkSlow(ColumnIndex < NumColumns())
175 Возвращает M[ElementIndex(RowIndex, ColumnIndex)]
```

<a id="sym-1404695"></a>

## Chaos::TDenseMatrix::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 181 · function

```
void Chaos::TDenseMatrix::Init(const int32 InNRows,const int32 InNCols,FReal V)
```

AST · строки 181–185

```
183 Вызывает SetDimensions(InNRows, InNCols)
184 Вызывает Set(V)
```

<a id="sym-1404696"></a>

## Chaos::TDenseMatrix::SetAt

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 190 · function

```
void Chaos::TDenseMatrix::SetAt(const int32 RowIndex,const int32 ColumnIndex,const FReal V)
```

AST · строки 190–193

```
192 Записывает в At(RowIndex, ColumnIndex) значение V
```

<a id="sym-1404697"></a>

## Chaos::TDenseMatrix::Set

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 198 · function

```
void Chaos::TDenseMatrix::Set(FReal V)
```

AST · строки 198–204

```
200 Цикл — for (int32 II = 0; II < NumElements(); ++II)
202   Записывает в M[II] значение V
```

<a id="sym-1404698"></a>

## Chaos::TDenseMatrix::SetDiagonal

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 210 · function

```
void Chaos::TDenseMatrix::SetDiagonal(FReal V)
```

AST · строки 210–217

```
212 Вызывает check(NumRows() == NumColumns())
213 Цикл — for (int32 II = 0; II < NRows; ++II)
215   Записывает в At(II, II) значение V
```

<a id="sym-1404699"></a>

## Chaos::TDenseMatrix::SetDiagonalAt

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 222 · function

```
void Chaos::TDenseMatrix::SetDiagonalAt(int32 Start,int32 Num,FReal V)
```

AST · строки 222–231

```
224 Вызывает check(Start + Num <= NumRows())
225 Вызывает check(Start + Num <= NumColumns())
226 Цикл — for (int32 II = 0; II < Num; ++II)
228   Объявляет — int32 JJ = Start + II;
229   Записывает в At(JJ, JJ) значение V
```

<a id="sym-1404700"></a>

## Chaos::TDenseMatrix::SetRowAt

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 236 · function

```
void Chaos::TDenseMatrix::SetRowAt(const int32 RowIndex,const int32 ColumnIndex,const FReal * V,const int32 NumV)
```

AST · строки 236–245

```
238 Вызывает check(RowIndex + NumV < NumRows())
239 Вызывает check(ColumnIndex < NumColumns())
240 Объявляет — FReal* Row = &At(RowIndex, ColumnIndex);
241 Цикл — for (int32 II = 0; II < NumV; ++II)
243   Записывает в *Row++ значение *V++
```

<a id="sym-1404701"></a>

## Chaos::TDenseMatrix::SetRowAt

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 247 · function

```
void Chaos::TDenseMatrix::SetRowAt(const int32 RowIndex,const int32 ColumnIndex,const FVec3 & V)
```

Передаёт управление SetRowAt с аргументами RowIndex, ColumnIndex, V[0], V[1], V[2]. Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает SetRowAt(RowIndex, ColumnIndex, V[0], V[1], V[2])
```

<a id="sym-1404702"></a>

## Chaos::TDenseMatrix::SetRowAt

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 252 · function

```
void Chaos::TDenseMatrix::SetRowAt(const int32 RowIndex,const int32 ColumnIndex,const FReal V0,const FReal V1,const FReal V2)
```

AST · строки 252–260

```
254 Вызывает check(RowIndex + 1 <= NumRows())
255 Вызывает check(ColumnIndex + 3 <= NumColumns())
256 Объявляет — FReal* Row = &At(RowIndex, ColumnIndex);
257 Записывает в *Row++ значение V0
258 Записывает в *Row++ значение V1
259 Записывает в *Row++ значение V2
```

<a id="sym-1404703"></a>

## Chaos::TDenseMatrix::SetColumnAt

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 265 · function

```
void Chaos::TDenseMatrix::SetColumnAt(const int32 RowIndex,const int32 ColumnIndex,const FReal * V,const int32 NumV)
```

AST · строки 265–273

```
267 Вызывает check(RowIndex + NumV <= NumRows())
268 Вызывает check(ColumnIndex + 1 <= NumColumns())
269 Цикл — for (int32 II = 0; II < NumV; ++II)
271   Записывает в At(RowIndex + II, ColumnIndex) значение V[II]
```

<a id="sym-1404704"></a>

## Chaos::TDenseMatrix::SetColumnAt

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 275 · function

```
void Chaos::TDenseMatrix::SetColumnAt(const int32 RowIndex,const int32 ColumnIndex,const FVec3 & V)
```

AST · строки 275–282

```
277 Вызывает check(RowIndex + 3 <= NumRows())
278 Вызывает check(ColumnIndex + 1 <= NumColumns())
279 Записывает в At(RowIndex + 0, ColumnIndex) значение V[0]
280 Записывает в At(RowIndex + 1, ColumnIndex) значение V[1]
281 Записывает в At(RowIndex + 2, ColumnIndex) значение V[2]
```

<a id="sym-1404705"></a>

## Chaos::TDenseMatrix::SetBlockAt

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 288 · function

```
void Chaos::TDenseMatrix::SetBlockAt(const int32 RowOffset,const int32 ColumnOffset,const TDenseMatrix<T_EA> & V)
```

AST · строки 288–299

```
290 Вызывает check(RowOffset + V.NumRows() <= NumRows())
291 Вызывает check(ColumnOffset + V.NumColumns() <= NumColumns())
292 Цикл — for (int32 II = 0; II < V.NumRows(); ++II)
294   Цикл — for (int32 JJ = 0; JJ < V.NumColumns(); ++JJ)
296     Записывает в At(II + RowOffset, JJ + ColumnOffset) значение V.At(II, JJ)
```

<a id="sym-1404706"></a>

## Chaos::TDenseMatrix::SetBlockAt

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 304 · function

```
void Chaos::TDenseMatrix::SetBlockAt(const int32 RowOffset,const int32 ColumnOffset,const FMatrix33 & V)
```

AST · строки 304–315

```
306 Вызывает check(RowOffset + 3 <= NumRows())
307 Вызывает check(ColumnOffset + 3 <= NumColumns())
308 Цикл — for (int32 II = 0; II < 3; ++II)
310   Цикл — for (int32 JJ = 0; JJ < 3; ++JJ)
312     Записывает в At(II + RowOffset, JJ + ColumnOffset) значение V.M[JJ][II]
```

<a id="sym-1404707"></a>

## Chaos::TDenseMatrix::SetBlockAtDiagonal33

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 320 · function

```
void Chaos::TDenseMatrix::SetBlockAtDiagonal33(const int32 RowOffset,const int32 ColumnOffset,const FReal VDiag,const FReal VOffDiag)
```

AST · строки 320–336

```
322 Вызывает check(RowOffset + 3 <= NumRows())
323 Вызывает check(ColumnOffset + 3 <= NumColumns())
324 Объявляет — FReal* Row0 = &At(RowOffset + 0, ColumnOffset);
325 Записывает в *Row0++ значение VDiag
326 Записывает в *Row0++ значение VOffDiag
327 Записывает в *Row0++ значение VOffDiag
328 Объявляет — FReal* Row1 = &At(RowOffset + 1, ColumnOffset);
329 Записывает в *Row1++ значение VOffDiag
330 Записывает в *Row1++ значение VDiag
331 Записывает в *Row1++ значение VOffDiag
332 Объявляет — FReal* Row2 = &At(RowOffset + 2, ColumnOffset);
333 Записывает в *Row2++ значение VOffDiag
334 Записывает в *Row2++ значение VOffDiag
335 Записывает в *Row2++ значение VDiag
```

<a id="sym-1404708"></a>

## Chaos::TDenseMatrix::Make

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 345 · function

```
TDenseMatrix<MaxElements> Chaos::TDenseMatrix::Make(const int32 InNumRows,const int32 InNumCols)
```

AST · строки 345–348

```
347 Возвращает TDenseMatrix<MaxElements>(InNumRows, InNumCols)
```

<a id="sym-1404709"></a>

## Chaos::TDenseMatrix::Make

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 353 · function

```
TDenseMatrix<MaxElements> Chaos::TDenseMatrix::Make(const int32 InNumRows,const int32 InNumCols,const FReal V)
```

AST · строки 353–356

```
355 Возвращает TDenseMatrix<MaxElements>(InNumRows, InNumCols, V)
```

<a id="sym-1404710"></a>

## Chaos::TDenseMatrix::Make

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 362 · function

```
TDenseMatrix<MaxElements> Chaos::TDenseMatrix::Make(const int32 InNumRows,const int32 InNumCols,const FReal * V,const int32 VLen)
```

AST · строки 362–365

```
364 Возвращает TDenseMatrix<MaxElements>(InNumRows, InNumCols, V, VLen)
```

<a id="sym-1404711"></a>

## Chaos::TDenseMatrix::Make

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 370 · function

```
TDenseMatrix<MaxElements> Chaos::TDenseMatrix::Make(const FVec3 & InM)
```

AST · строки 370–377

```
372 Объявляет — TDenseMatrix<MaxElements> M(3, 1);
373 Записывает в M.At(0, 0) значение InM[0]
374 Записывает в M.At(1, 0) значение InM[1]
375 Записывает в M.At(2, 0) значение InM[2]
376 Возвращает M
```

<a id="sym-1404712"></a>

## Chaos::TDenseMatrix::Make

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 382 · function

```
TDenseMatrix<MaxElements> Chaos::TDenseMatrix::Make(const FMatrix33 & InM)
```

AST · строки 382–396

```
385 Объявляет — TDenseMatrix<MaxElements> M(3, 3);
386 Записывает в M.At(0, 0) значение InM.M[0][0]
387 Записывает в M.At(0, 1) значение InM.M[1][0]
388 Записывает в M.At(0, 2) значение InM.M[2][0]
389 Записывает в M.At(1, 0) значение InM.M[0][1]
390 Записывает в M.At(1, 1) значение InM.M[1][1]
391 Записывает в M.At(1, 2) значение InM.M[2][1]
392 Записывает в M.At(2, 0) значение InM.M[0][2]
393 Записывает в M.At(2, 1) значение InM.M[1][2]
394 Записывает в M.At(2, 2) значение InM.M[2][2]
395 Возвращает M
```

<a id="sym-1404713"></a>

## Chaos::TDenseMatrix::MakeDiagonal

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 401 · function

```
TDenseMatrix<MaxElements> Chaos::TDenseMatrix::MakeDiagonal(const int32 InNumRows,const int32 InNumCols,const FReal D)
```

AST · строки 401–412

```
403 Объявляет — TDenseMatrix<MaxElements> M(InNumRows, InNumCols);
404 Цикл — for (int32 I = 0; I < InNumRows; ++I)
406   Цикл — for (int32 J = 0; J < InNumCols; ++J)
408     Записывает в M.At(I, J) значение (I == J) ? D : 0
411 Возвращает M
```

<a id="sym-1404714"></a>

## Chaos::TDenseMatrix::MakeIdentity

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 417 · function

```
TDenseMatrix<MaxElements> Chaos::TDenseMatrix::MakeIdentity(const int32 InDim)
```

AST · строки 417–420

```
419 Возвращает MakeDiagonal(InDim, InDim, (FReal)1)
```

<a id="sym-1404715"></a>

## Chaos::TDenseMatrix::Transpose

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 430 · function

```
TDenseMatrix<MaxElements> Chaos::TDenseMatrix::Transpose(const TDenseMatrix<T_EA> & A)
```

AST · строки 430–441

```
432 Объявляет — TDenseMatrix<T_MAXELEMENTS> Result(A.NumColumns(), A.NumRows());
433 Цикл — for (int32 IRow = 0; IRow < Result.NumRows(); ++IRow)
435   Цикл — for (int32 ICol = 0; ICol < Result.NumColumns(); ++ICol)
437     Записывает в Result.At(IRow, ICol) значение A.At(ICol, IRow)
440 Возвращает Result
```

<a id="sym-1404716"></a>

## Chaos::TDenseMatrix::Negate

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 447 · function

```
TDenseMatrix<MaxElements> Chaos::TDenseMatrix::Negate(const TDenseMatrix<T_EA> & A)
```

AST · строки 447–459

```
450 Объявляет — TDenseMatrix<T_MAXELEMENTS> Result(A.NumRows(), A.NumColumns());
451 Цикл — for (int32 IRow = 0; IRow < Result.NumRows(); ++IRow)
453   Цикл — for (int32 ICol = 0; ICol < Result.NumColumns(); ++ICol)
455     Записывает в Result.At(IRow, ICol) значение -A.At(IRow, ICol)
458 Возвращает Result
```

<a id="sym-1404717"></a>

## Chaos::TDenseMatrix::Add

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 465 · function

```
TDenseMatrix<MaxElements> Chaos::TDenseMatrix::Add(const TDenseMatrix<T_EA> & A,const TDenseMatrix<T_EB> & B)
```

AST · строки 465–479

```
468 Вызывает check(A.NumColumns() == B.NumColumns())
469 Вызывает check(A.NumRows() == B.NumRows())
470 Объявляет — TDenseMatrix<T_MAXELEMENTS> Result(A.NumRows(), A.NumColumns());
471 Цикл — for (int32 IRow = 0; IRow < Result.NumRows(); ++IRow)
473   Цикл — for (int32 ICol = 0; ICol < Result.NumColumns(); ++ICol)
475     Записывает в Result.At(IRow, ICol) значение A.At(IRow, ICol) + B.At(IRow, ICol)
478 Возвращает Result
```

<a id="sym-1404718"></a>

## Chaos::TDenseMatrix::Add_Symmetric

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 485 · function

```
TDenseMatrix<MaxElements> Chaos::TDenseMatrix::Add_Symmetric(const TDenseMatrix<T_EA> & A,const TDenseMatrix<T_EB> & B)
```

AST · строки 485–501

```
488 Вызывает check(A.NumColumns() == B.NumColumns())
489 Вызывает check(A.NumRows() == B.NumRows())
490 Объявляет — TDenseMatrix<T_MAXELEMENTS> Result(A.NumRows(), A.NumColumns());
491 Цикл — for (int32 IRow = 0; IRow < Result.NumRows(); ++IRow)
493   Цикл — for (int32 ICol = IRow; ICol < Result.NumColumns(); ++ICol)
495     Объявляет — FReal V = A.At(IRow, ICol) + B.At(IRow, ICol);
496     Записывает в Result.At(IRow, ICol) значение V
497     Записывает в Result.At(ICol, IRow) значение V
500 Возвращает Result
```

<a id="sym-1404719"></a>

## Chaos::TDenseMatrix::Subtract

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 507 · function

```
TDenseMatrix<MaxElements> Chaos::TDenseMatrix::Subtract(const TDenseMatrix<T_EA> & A,const TDenseMatrix<T_EB> & B)
```

AST · строки 507–521

```
510 Вызывает check(A.NumColumns() == B.NumColumns())
511 Вызывает check(A.NumRows() == B.NumRows())
512 Объявляет — TDenseMatrix<T_MAXELEMENTS> Result(A.NumRows(), A.NumColumns());
513 Цикл — for (int32 IRow = 0; IRow < Result.NumRows(); ++IRow)
515   Цикл — for (int32 ICol = 0; ICol < Result.NumColumns(); ++ICol)
517     Записывает в Result.At(IRow, ICol) значение A.At(IRow, ICol) - B.At(IRow, ICol)
520 Возвращает Result
```

<a id="sym-1404720"></a>

## Chaos::TDenseMatrix::MultiplyAB

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 528 · function

```
TDenseMatrix<MaxElements> Chaos::TDenseMatrix::MultiplyAB(const TDenseMatrix<T_EA> & A,const TDenseMatrix<T_EB> & B)
```

AST · строки 528–546

```
531 Вызывает check(A.NumColumns() == B.NumRows())
532 Объявляет — TDenseMatrix<T_MAXELEMENTS> Result(A.NumRows(), B.NumColumns());
533 Цикл — for (int32 IRow = 0; IRow < Result.NumRows(); ++IRow)
535   Цикл — for (int32 ICol = 0; ICol < Result.NumColumns(); ++ICol)
537     Объявляет — FReal V = 0;
538     Цикл — for (int32 II = 0; II < A.NumColumns(); ++II)
540       Обновляет V операцией += с A.At(IRow, II) * B.At(II, ICol)
542     Записывает в Result.At(IRow, ICol) значение V
545 Возвращает Result
```

<a id="sym-1404721"></a>

## Chaos::TDenseMatrix::MultiplyAtB

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 553 · function

```
TDenseMatrix<MaxElements> Chaos::TDenseMatrix::MultiplyAtB(const TDenseMatrix<T_EA> & A,const TDenseMatrix<T_EB> & B)
```

AST · строки 553–571

```
556 Вызывает check(A.NumRows() == B.NumRows())
557 Объявляет — TDenseMatrix<T_MAXELEMENTS> Result(A.NumColumns(), B.NumColumns());
558 Цикл — for (int32 IRow = 0; IRow < Result.NumRows(); ++IRow)
560   Цикл — for (int32 ICol = 0; ICol < Result.NumColumns(); ++ICol)
562     Объявляет — FReal V = 0;
563     Цикл — for (int32 II = 0; II < A.NumRows(); ++II)
565       Обновляет V операцией += с A.At(II, IRow) * B.At(II, ICol)
567     Записывает в Result.At(IRow, ICol) значение V
570 Возвращает Result
```

<a id="sym-1404722"></a>

## Chaos::TDenseMatrix::MultiplyABt

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 578 · function

```
TDenseMatrix<MaxElements> Chaos::TDenseMatrix::MultiplyABt(const TDenseMatrix<T_EA> & A,const TDenseMatrix<T_EB> & B)
```

AST · строки 578–596

```
581 Вызывает check(A.NumColumns() == B.NumColumns())
582 Объявляет — TDenseMatrix<T_MAXELEMENTS> Result(A.NumRows(), B.NumRows());
583 Цикл — for (int32 IRow = 0; IRow < Result.NumRows(); ++IRow)
585   Цикл — for (int32 ICol = 0; ICol < Result.NumColumns(); ++ICol)
587     Объявляет — FReal V = 0;
588     Цикл — for (int32 II = 0; II < A.NumColumns(); ++II)
590       Обновляет V операцией += с A.At(IRow, II) * B.At(ICol, II)
592     Записывает в Result.At(IRow, ICol) значение V
595 Возвращает Result
```

<a id="sym-1404723"></a>

## Chaos::TDenseMatrix::MultiplyAtBt

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 603 · function

```
TDenseMatrix<MaxElements> Chaos::TDenseMatrix::MultiplyAtBt(const TDenseMatrix<T_EA> & A,const TDenseMatrix<T_EB> & B)
```

AST · строки 603–621

```
606 Вызывает check(A.NumRows() == B.NumColumns())
607 Объявляет — TDenseMatrix<T_MAXELEMENTS> Result(A.NumColumns(), B.NumRows());
608 Цикл — for (int32 IRow = 0; IRow < Result.NumRows(); ++IRow)
610   Цикл — for (int32 ICol = 0; ICol < Result.NumColumns(); ++ICol)
612     Объявляет — FReal V = 0;
613     Цикл — for (int32 II = 0; II < A.NumRows(); ++II)
615       Обновляет V операцией += с A.At(II, IRow) * B.At(ICol, II)
617     Записывает в Result.At(IRow, ICol) значение V
620 Возвращает Result
```

<a id="sym-1404724"></a>

## Chaos::TDenseMatrix::MultiplyAB_Symmetric

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 628 · function

```
TDenseMatrix<MaxElements> Chaos::TDenseMatrix::MultiplyAB_Symmetric(const TDenseMatrix<T_EA> & A,const TDenseMatrix<T_EB> & B)
```

AST · строки 628–647

```
631 Вызывает check(A.NumColumns() == B.NumRows())
632 Объявляет — TDenseMatrix<T_MAXELEMENTS> Result(A.NumRows(), B.NumColumns());
633 Цикл — for (int32 IRow = 0; IRow < Result.NumRows(); ++IRow)
635   Цикл — for (int32 ICol = IRow; ICol < Result.NumColumns(); ++ICol)
637     Объявляет — FReal V = 0;
638     Цикл — for (int32 II = 0; II < A.NumColumns(); ++II)
640       Обновляет V операцией += с A.At(IRow, II) * B.At(II, ICol)
642     Записывает в Result.At(IRow, ICol) значение V
643     Записывает в Result.At(ICol, IRow) значение V
646 Возвращает Result
```

<a id="sym-1404725"></a>

## Chaos::TDenseMatrix::MultiplyBCAddA_Symmetric

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 654 · function

```
TDenseMatrix<MaxElements> Chaos::TDenseMatrix::MultiplyBCAddA_Symmetric(const TDenseMatrix<T_EA> & A,const TDenseMatrix<T_EB> & B,const TDenseMatrix<T_EC> & C)
```

AST · строки 654–676

```
657 Вызывает check(B.NumColumns() == C.NumRows())
658 Вызывает check(A.NumRows() == B.NumRows())
659 Вызывает check(A.NumRows() == C.NumColumns())
660 Объявляет — TDenseMatrix<T_MAXELEMENTS> Result(A.NumRows(), A.NumColumns());
661 Цикл — for (int32 IRow = 0; IRow < Result.NumRows(); ++IRow)
663   Цикл — for (int32 ICol = IRow; ICol < Result.NumColumns(); ++ICol)
665     Объявляет — FReal V = 0;
666     Цикл — for (int32 II = 0; II < B.NumColumns(); ++II)
668       Обновляет V операцией += с B.At(IRow, II) * C.At(II, ICol)
670     Объявляет — FReal VA = A.At(IRow, ICol);
671     Записывает в Result.At(IRow, ICol) значение VA + V
672     Записывает в Result.At(ICol, IRow) значение VA + V
675 Возвращает Result
```

<a id="sym-1404726"></a>

## Chaos::TDenseMatrix::MultiplyAB

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 684 · function

```
TDenseMatrix<MaxElements> Chaos::TDenseMatrix::MultiplyAB(const TDenseMatrix<T_EA> & A,const FMassMatrix & B)
```

AST · строки 684–714

```
686 Вызывает check(A.NumColumns() == 6)
688 Объявляет — TDenseMatrix<T_MAXELEMENTS> Result = TDenseMatrix<T_MAXELEMENTS>::Make(A.NumRows(), 6);
691 Цикл — for (int32 IRow = 0; IRow < Result.NumRows(); ++IRow)
693   Цикл — for (int32 ICol = 0; ICol < 3; ++ICol)
695     Записывает в Result.At(IRow, ICol) значение A.At(IRow, ICol) * B.M()
700 Цикл — for (int32 IRow = 0; IRow < Result.NumRows(); ++IRow)
702   Цикл — for (int32 ICol = 3; ICol < 6; ++ICol)
704     Объявляет — FReal V = 0;
705     Цикл — for (int32 KK = 3; KK < 6; ++KK)
707       Обновляет V операцией += с A.At(IRow, KK) * B.I(KK - 3, ICol - 3)
709     Записывает в Result.At(IRow, ICol) значение V
713 Возвращает Result
```

<a id="sym-1404727"></a>

## Chaos::TDenseMatrix::MultiplyAB

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 723 · function

```
TDenseMatrix<MaxElements> Chaos::TDenseMatrix::MultiplyAB(const FMassMatrix & A,const TDenseMatrix<T_EB> & B)
```

AST · строки 723–753

```
725 Вызывает check(B.NumRows() == 6)
727 Объявляет — TDenseMatrix<T_MAXELEMENTS> Result = TDenseMatrix<T_MAXELEMENTS>::Make(6, B.NumColumns());
730 Цикл — for (int32 IRow = 0; IRow < 3; ++IRow)
732   Цикл — for (int32 ICol = 0; ICol < B.NumColumns(); ++ICol)
734     Записывает в Result.At(IRow, ICol) значение A.M() * B.At(IRow, ICol)
739 Цикл — for (int32 IRow = 3; IRow < 6; ++IRow)
741   Цикл — for (int32 ICol = 0; ICol < B.NumColumns(); ++ICol)
743     Объявляет — FReal V = 0;
744     Цикл — for (int32 KK = 3; KK < 6; ++KK)
746       Обновляет V операцией += с A.I(IRow - 3, KK - 3) * B.At(KK, ICol)
748     Записывает в Result.At(IRow, ICol) значение V
752 Возвращает Result
```

<a id="sym-1404728"></a>

## Chaos::TDenseMatrix::MultiplyABt

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 761 · function

```
TDenseMatrix<MaxElements> Chaos::TDenseMatrix::MultiplyABt(const FMassMatrix & A,const TDenseMatrix<T_EB> & B)
```

AST · строки 761–791

```
763 Вызывает check(B.NumColumns() == 6)
765 Объявляет — TDenseMatrix<T_MAXELEMENTS> Result = TDenseMatrix<T_MAXELEMENTS>::Make(6, B.NumRows());
768 Цикл — for (int32 IRow = 0; IRow < 3; ++IRow)
770   Цикл — for (int32 ICol = 0; ICol < B.NumRows(); ++ICol)
772     Записывает в Result.At(IRow, ICol) значение A.M() * B.At(ICol, IRow)
777 Цикл — for (int32 IRow = 3; IRow < 6; ++IRow)
779   Цикл — for (int32 ICol = 0; ICol < B.NumRows(); ++ICol)
781     Объявляет — FReal V = 0;
782     Цикл — for (int32 KK = 3; KK < 6; ++KK)
784       Обновляет V операцией += с A.I(IRow - 3, KK - 3) * B.At(ICol, KK)
786     Записывает в Result.At(IRow, ICol) значение V
790 Возвращает Result
```

<a id="sym-1404729"></a>

## Chaos::TDenseMatrix::Multiply

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 798 · function

```
TDenseMatrix<MaxElements> Chaos::TDenseMatrix::Multiply(const TDenseMatrix<T_EA> & A,const FReal V)
```

AST · строки 798–810

```
801 Объявляет — TDenseMatrix<T_MAXELEMENTS> Result(A.NumRows(), A.NumColumns());
802 Цикл — for (int32 IRow = 0; IRow < Result.NumRows(); ++IRow)
804   Цикл — for (int32 ICol = 0; ICol < Result.NumColumns(); ++ICol)
806     Записывает в Result.At(IRow, ICol) значение A.At(IRow, ICol) * V
809 Возвращает Result
```

<a id="sym-1404730"></a>

## Chaos::TDenseMatrix::Multiply

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 816 · function

```
TDenseMatrix<MaxElements> Chaos::TDenseMatrix::Multiply(const FReal V,const TDenseMatrix<T_EA> & A)
```

Возвращает результат Multiply с аргументами A, V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 816–819

```
818 Возвращает Multiply(A, V)
```

<a id="sym-1404731"></a>

## Chaos::TDenseMatrix::Divide

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 825 · function

```
TDenseMatrix<MaxElements> Chaos::TDenseMatrix::Divide(const TDenseMatrix<T_EA> & A,const FReal V)
```

AST · строки 825–837

```
828 Объявляет — TDenseMatrix<T_MAXELEMENTS> Result(A.NumRows(), A.NumColumns());
829 Цикл — for (int32 IRow = 0; IRow < Result.NumRows(); ++IRow)
831   Цикл — for (int32 ICol = 0; ICol < Result.NumColumns(); ++ICol)
833     Записывает в Result.At(IRow, ICol) значение A.At(IRow, ICol) / V
836 Возвращает Result
```

<a id="sym-1404732"></a>

## Chaos::TDenseMatrix::DotProduct

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 843 · function

```
TDenseMatrix<MaxElements> Chaos::TDenseMatrix::DotProduct(const TDenseMatrix<T_EA> & A,const TDenseMatrix<T_EB> & B)
```

Возвращает результат MultiplyAtB с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 843–846

```
845 Возвращает MultiplyAtB(A, B)
```

<a id="sym-1404733"></a>

## Chaos::TDenseMatrix::TDenseMatrix

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 849 · function

```
Chaos::TDenseMatrix::TDenseMatrix(const int32 InNRows,const int32 InNCols,const FReal V)
```

AST · строки 849–857

```
850 Инициализирует — : NRows(InNRows) , NCols(InNCols)
853 Цикл — for (int32 I = 0; I < NumElements(); ++I)
855   Записывает в M[I] значение V
```

<a id="sym-1404734"></a>

## Chaos::TDenseMatrix::TDenseMatrix

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 859 · function

```
Chaos::TDenseMatrix::TDenseMatrix(const int32 InNRows,const int32 InNCols,const FReal * V,const int32 N)
```

AST · строки 859–868

```
860 Инициализирует — : NRows(InNRows) , NCols(InNCols)
863 Объявляет — int32 NLimited = FMath::Min<int32>(NumElements(), N);
864 Цикл — for (int32 I = 0; I < NLimited; ++I)
866   Записывает в M[I] значение V[I]
```

<a id="sym-1404735"></a>

## Chaos::TDenseMatrix::ElementIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 870 · function

```
int32 Chaos::TDenseMatrix::ElementIndex(const int32 RowIndex,const int32 ColumnIndex) const
```

AST · строки 870–873

```
872 Возвращает RowIndex * NCols + ColumnIndex
```

<a id="sym-1404736"></a>

## Chaos::FDenseMatrixSolver::CholeskyFactorize

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 896 · function

```
bool Chaos::FDenseMatrixSolver::CholeskyFactorize(TDenseMatrix<T_E> & A)
```

AST · строки 896–934

```
898 Вызывает check(A.NumRows() == A.NumColumns())
899 Объявляет — const int32 N = A.NumRows();
900 Цикл — for (int32 I = 0; I < N; ++I)
902   Цикл — for (int32 J = I; J < N; ++J)
904     Объявляет — FReal Sum = A.At(I, J);
905     Цикл — for (int32 K = I - 1; K >= 0; --K)
907       Обновляет Sum операцией -= с A.At(I, K) * A.At(J, K)
909     Если (I == J)
911       Если (Sum <= 0)
914         Возвращает false
916       Записывает в A.At(I, J) значение FMath::Sqrt(Sum)
918     Иначе
920       Записывает в A.At(J, I) значение Sum / A.At(I, I)
925 Цикл — for (int32 I = 0; I < N; ++I)
927   Цикл — for (int32 J = 0; J < I; ++J)
929     Записывает в A.At(J, I) значение 0
933 Возвращает true
```

<a id="sym-1404737"></a>

## Chaos::FDenseMatrixSolver::SolveCholeskyFactorized

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 946 · function

```
void Chaos::FDenseMatrixSolver::SolveCholeskyFactorized(const TDenseMatrix<T_EA> & G,const TDenseMatrix<T_EB> & B,TDenseMatrix<T_EX> & X)
```

AST · строки 946–983

```
948 Вызывает check(B.NumColumns() == 1)
949 Вызывает check(G.NumRows() == B.NumRows())
951 Объявляет — const int32 N = G.NumRows();
952 Вызывает X.SetDimensions(N, 1)
963 Цикл — for (int32 I = 0; I < N; ++I)
965   Объявляет — FReal Sum = B.At(I, 0);
966   Цикл — for (int32 K = I - 1; K >= 0; --K)
968     Обновляет Sum операцией -= с G.At(I, K) * X.At(K, 0)
970   Записывает в X.At(I, 0) значение Sum / G.At(I, I)
974 Цикл — for (int32 I = N - 1; I >= 0; --I)
976   Объявляет — FReal Sum = X.At(I, 0);
977   Цикл — for (int32 K = I + 1; K < N; ++K)
979     Обновляет Sum операцией -= с G.At(K, I) * X.At(K, 0)
981   Записывает в X.At(I, 0) значение Sum / G.At(I, I)
```

<a id="sym-1404738"></a>

## Chaos::FDenseMatrixSolver::SolvePositiveDefinite

Source/Runtime/Experimental/Chaos/Public/Chaos/DenseMatrix.h, строка 998 · function

```
bool Chaos::FDenseMatrixSolver::SolvePositiveDefinite(const TDenseMatrix<T_EA> & A,const TDenseMatrix<T_EB> & B,TDenseMatrix<T_EX> & X)
```

AST · строки 998–1012

```
1000 Вызывает check(B.NumColumns() == 1)
1001 Вызывает check(A.NumRows() == B.NumRows())
1003 Объявляет — TDenseMatrix<T_EA> G = A;
1004 Если (!CholeskyFactorize(G))
1007   Возвращает false
1010 Вызывает SolveCholeskyFactorized(G, B, X)
1011 Возвращает true
```

<a id="sym-1404739"></a>

## Chaos::TDynamicParticles::TDynamicParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/DynamicParticles.h, строка 13 · function

```
Chaos::TDynamicParticles::TDynamicParticles()
```

AST · строки 13–20

```
14 Инициализирует — : TParticles<T, d>()
16 Вызывает TArrayCollection::AddArray(&MV)
17 Вызывает TArrayCollection::AddArray(&MAcceleration)
18 Вызывает TArrayCollection::AddArray(&MM)
19 Вызывает TArrayCollection::AddArray(&MInvM)
```

<a id="sym-1404740"></a>

## Chaos::TDynamicParticles::TDynamicParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/DynamicParticles.h, строка 21 · prototype

```
Chaos::TDynamicParticles::TDynamicParticles(const TDynamicParticles<T,d> & Other)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1404741"></a>

## Chaos::TDynamicParticles::TDynamicParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/DynamicParticles.h, строка 22 · function

```
Chaos::TDynamicParticles::TDynamicParticles(TDynamicParticles<T,d> && Other)
```

AST · строки 22–29

```
23 Инициализирует — : TParticles<T, d>(MoveTemp(Other)), MV(MoveTemp(Other.MV)), MAcceleration(MoveTemp(Other.MAcceleration)), MM(MoveTemp(Other.MM)), MInvM(MoveTemp(Other.MInvM))
25 Вызывает TArrayCollection::AddArray(&MV)
26 Вызывает TArrayCollection::AddArray(&MAcceleration)
27 Вызывает TArrayCollection::AddArray(&MM)
28 Вызывает TArrayCollection::AddArray(&MInvM)
```

<a id="sym-1404742"></a>

## Chaos::TDynamicParticles::V

Source/Runtime/Experimental/Chaos/Public/Chaos/DynamicParticles.h, строка 31 · function

```
const TVector<T,d> & Chaos::TDynamicParticles::V(const int32 Index) const
```

Возвращает результат индексирования MV значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MV.

Границы Ctags · строки 31–31

```
31 Возвращает MV[Index]
```

<a id="sym-1404743"></a>

## Chaos::TDynamicParticles::GetV

Source/Runtime/Experimental/Chaos/Public/Chaos/DynamicParticles.h, строка 32 · function

```
const TVector<T,d> Chaos::TDynamicParticles::GetV(const int32 Index) const
```

Возвращает результат индексирования MV значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MV.

AST · строки 32–32

```
32 Возвращает MV[Index]
```

<a id="sym-1404744"></a>

## Chaos::TDynamicParticles::V

Source/Runtime/Experimental/Chaos/Public/Chaos/DynamicParticles.h, строка 33 · function

```
TVector<T,d> & Chaos::TDynamicParticles::V(const int32 Index)
```

Возвращает результат индексирования MV значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MV.

Границы Ctags · строки 33–33

```
33 Возвращает MV[Index]
```

<a id="sym-1404745"></a>

## Chaos::TDynamicParticles::SetV

Source/Runtime/Experimental/Chaos/Public/Chaos/DynamicParticles.h, строка 34 · function

```
void Chaos::TDynamicParticles::SetV(const int32 Index,const TVector<T,d> & InV)
```

AST · строки 34–34

```
34 Записывает в MV[Index] значение InV
```

<a id="sym-1404746"></a>

## Chaos::TDynamicParticles::GetV

Source/Runtime/Experimental/Chaos/Public/Chaos/DynamicParticles.h, строка 35 · function

```
const TArrayCollectionArray<TVector<T,d>> & Chaos::TDynamicParticles::GetV() const
```

Границы Ctags · строки 35–35

```
35 Возвращает MV
```

<a id="sym-1404747"></a>

## Chaos::TDynamicParticles::GetV

Source/Runtime/Experimental/Chaos/Public/Chaos/DynamicParticles.h, строка 36 · function

```
TArrayCollectionArray<TVector<T,d>> & Chaos::TDynamicParticles::GetV()
```

Границы Ctags · строки 36–36

```
36 Возвращает MV
```

<a id="sym-1404748"></a>

## Chaos::TDynamicParticles::Acceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/DynamicParticles.h, строка 38 · function

```
const TVector<T,d> & Chaos::TDynamicParticles::Acceleration(const int32 Index) const
```

Возвращает результат индексирования MAcceleration значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MAcceleration.

Границы Ctags · строки 38–38

```
38 Возвращает MAcceleration[Index]
```

<a id="sym-1404749"></a>

## Chaos::TDynamicParticles::Acceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/DynamicParticles.h, строка 39 · function

```
TVector<T,d> & Chaos::TDynamicParticles::Acceleration(const int32 Index)
```

Возвращает результат индексирования MAcceleration значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MAcceleration.

Границы Ctags · строки 39–39

```
39 Возвращает MAcceleration[Index]
```

<a id="sym-1404750"></a>

## Chaos::TDynamicParticles::GetAcceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/DynamicParticles.h, строка 40 · function

```
const TArrayCollectionArray<TVector<T,d>> & Chaos::TDynamicParticles::GetAcceleration() const
```

Границы Ctags · строки 40–40

```
40 Возвращает MAcceleration
```

<a id="sym-1404751"></a>

## Chaos::TDynamicParticles::GetAcceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/DynamicParticles.h, строка 41 · function

```
TArrayCollectionArray<TVector<T,d>> & Chaos::TDynamicParticles::GetAcceleration()
```

Границы Ctags · строки 41–41

```
41 Возвращает MAcceleration
```

<a id="sym-1404752"></a>

## Chaos::TDynamicParticles::M

Source/Runtime/Experimental/Chaos/Public/Chaos/DynamicParticles.h, строка 43 · function

```
const T Chaos::TDynamicParticles::M(const int32 Index) const
```

Возвращает результат индексирования MM значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MM.

AST · строки 43–43

```
43 Возвращает MM[Index]
```

<a id="sym-1404753"></a>

## Chaos::TDynamicParticles::M

Source/Runtime/Experimental/Chaos/Public/Chaos/DynamicParticles.h, строка 44 · function

```
T & Chaos::TDynamicParticles::M(const int32 Index)
```

Возвращает результат индексирования MM значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MM.

Границы Ctags · строки 44–44

```
44 Возвращает MM[Index]
```

<a id="sym-1404754"></a>

## Chaos::TDynamicParticles::GetM

Source/Runtime/Experimental/Chaos/Public/Chaos/DynamicParticles.h, строка 45 · function

```
const TArrayCollectionArray<T> & Chaos::TDynamicParticles::GetM() const
```

Границы Ctags · строки 45–45

```
45 Возвращает MM
```

<a id="sym-1404755"></a>

## Chaos::TDynamicParticles::GetM

Source/Runtime/Experimental/Chaos/Public/Chaos/DynamicParticles.h, строка 46 · function

```
TArrayCollectionArray<T> & Chaos::TDynamicParticles::GetM()
```

Границы Ctags · строки 46–46

```
46 Возвращает MM
```

<a id="sym-1404756"></a>

## Chaos::TDynamicParticles::InvM

Source/Runtime/Experimental/Chaos/Public/Chaos/DynamicParticles.h, строка 48 · function

```
const T Chaos::TDynamicParticles::InvM(const int32 Index) const
```

Возвращает результат индексирования MInvM значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MInvM.

AST · строки 48–48

```
48 Возвращает MInvM[Index]
```

<a id="sym-1404757"></a>

## Chaos::TDynamicParticles::InvM

Source/Runtime/Experimental/Chaos/Public/Chaos/DynamicParticles.h, строка 49 · function

```
T & Chaos::TDynamicParticles::InvM(const int32 Index)
```

Возвращает результат индексирования MInvM значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MInvM.

Границы Ctags · строки 49–49

```
49 Возвращает MInvM[Index]
```

<a id="sym-1404758"></a>

## Chaos::TDynamicParticles::GetInvM

Source/Runtime/Experimental/Chaos/Public/Chaos/DynamicParticles.h, строка 50 · function

```
const TArrayCollectionArray<T> & Chaos::TDynamicParticles::GetInvM() const
```

Границы Ctags · строки 50–50

```
50 Возвращает MInvM
```

<a id="sym-1404759"></a>

## Chaos::TDynamicParticles::GetInvM

Source/Runtime/Experimental/Chaos/Public/Chaos/DynamicParticles.h, строка 51 · function

```
TArrayCollectionArray<T> & Chaos::TDynamicParticles::GetInvM()
```

Границы Ctags · строки 51–51

```
51 Возвращает MInvM
```

<a id="sym-1404760"></a>

## Chaos::MinkowskiVert

Source/Runtime/Experimental/Chaos/Public/Chaos/EPA.h, строка 25 · function

```
const TVec3<T> Chaos::MinkowskiVert(const TVec3<T> * VertsABuffer,const TVec3<T> * VertsBBuffer,const int32 Idx)
```

AST · строки 25–28

```
27 Возвращает VertsABuffer[Idx] - VertsBBuffer[Idx]
```

<a id="sym-1404761"></a>

## Chaos::TEPAEntry::operator >

Source/Runtime/Experimental/Chaos/Public/Chaos/EPA.h, строка 41 · function

```
bool Chaos::TEPAEntry::operator >(const TEPAEntry<T> & Other) const
```

Результат определяет оператор > для левого операнда Distance и правого операнда Other.Distance.

AST · строки 41–44

```
43 Возвращает Distance > Other.Distance
```

<a id="sym-1404762"></a>

## Chaos::TEPAEntry::SelectEpsilon

Source/Runtime/Experimental/Chaos/Public/Chaos/EPA.h, строка 46 · function

```
T Chaos::TEPAEntry::SelectEpsilon(float FloatEpsilon,double DoubleEpsilon)
```

AST · строки 46–56

```
48 Если (sizeof(T) <= sizeof(float))
50   Возвращает FloatEpsilon
52 Иначе
54   Возвращает DoubleEpsilon
```

<a id="sym-1404763"></a>

## Chaos::TEPAEntry::Initialize

Source/Runtime/Experimental/Chaos/Public/Chaos/EPA.h, строка 58 · function

```
bool Chaos::TEPAEntry::Initialize(const TVec3<T> * VerticesA,const TVec3<T> * VerticesB,int32 InIdx0,int32 InIdx1,int32 InIdx2,const TVector<int32,3> & InAdjFaces,const TVector<int32,3> & InAdjEdges)
```

AST · строки 58–88

```
60 Объявляет — const TVec3<T> V0 = MinkowskiVert(VerticesA, VerticesB, InIdx0);
61 Объявляет — const TVec3<T> V1 = MinkowskiVert(VerticesA, VerticesB, InIdx1);
62 Объявляет — const TVec3<T> V2 = MinkowskiVert(VerticesA, VerticesB, InIdx2);
64 Объявляет — const TVec3<T> V0V1 = V1 - V0;
65 Объявляет — const TVec3<T> V0V2 = V2 - V0;
66 Объявляет — const TVec3<T> Norm = TVec3<T>::CrossProduct(V0V1, V0V2);
67 Объявляет — const T NormLenSq = Norm.SizeSquared();
70 Объявляет — const T Eps = TEPAEntry::SelectEpsilon(1.e-4f * 1.e-4f * 1.e-4f * 1.e-4f, 1.e-8 * 1.e-8 * 1.e-8 * 1.e-8);
71 Если (NormLenSq < Eps)
73   Возвращает false
75 Записывает в PlaneNormal значение Norm * FMath::InvSqrt(NormLenSq)
77 Записывает в IdxBuffer[0] значение InIdx0
78 Записывает в IdxBuffer[1] значение InIdx1
79 Записывает в IdxBuffer[2] значение InIdx2
81 Записывает в AdjFaces значение InAdjFaces
82 Записывает в AdjEdges значение InAdjEdges
84 Записывает в Distance значение TVec3<T>::DotProduct(PlaneNormal, V0)
85 Записывает в bObsolete значение false
87 Возвращает true
```

<a id="sym-1404764"></a>

## Chaos::TEPAEntry::SwapWinding

Source/Runtime/Experimental/Chaos/Public/Chaos/EPA.h, строка 90 · function

```
void Chaos::TEPAEntry::SwapWinding(TEPAEntry * Entries)
```

AST · строки 90–118

```
93 Вызывает std::swap(IdxBuffer[0], IdxBuffer[1])
101 Объявляет — auto UpdateAdjEdge = [Entries, this](int32 Old, int32 New) { TEPAEntry& AdjFace = Entries[AdjFaces[Old]]; int32& StaleAdjIdx = AdjFace.AdjEdges[AdjEdges[Old]]; check(StaleAdjIdx == Old); StaleAdjIdx = New; };
109 Вызывает UpdateAdjEdge(1, 2)
110 Вызывает UpdateAdjEdge(2, 1)
113 Вызывает std::swap(AdjFaces[1], AdjFaces[2])
114 Вызывает std::swap(AdjEdges[1], AdjEdges[2])
116 Записывает в PlaneNormal значение -PlaneNormal
117 Записывает в Distance значение -Distance
```

<a id="sym-1404765"></a>

## Chaos::TEPAEntry::SwapWinding::__anonf0f1f3690102

Source/Runtime/Experimental/Chaos/Public/Chaos/EPA.h, строка 102 · function

```
Chaos::TEPAEntry::SwapWinding::__anonf0f1f3690102(int32 Old, int32 New)
```

Лямбда AST · строки 102–107

```
101 Захват лямбды — [Entries, this]
103 Объявляет — TEPAEntry& AdjFace = Entries[AdjFaces[Old]];
104 Объявляет — int32& StaleAdjIdx = AdjFace.AdjEdges[AdjEdges[Old]];
105 Вызывает check(StaleAdjIdx == Old)
106 Записывает в StaleAdjIdx значение New
```

<a id="sym-1404766"></a>

## Chaos::TEPAEntry::DistanceToPlane

Source/Runtime/Experimental/Chaos/Public/Chaos/EPA.h, строка 120 · function

```
T Chaos::TEPAEntry::DistanceToPlane(const TVec3<T> & X) const
```

AST · строки 120–123

```
122 Возвращает TVec3<T>::DotProduct(PlaneNormal, X) - Distance
```

<a id="sym-1404767"></a>

## Chaos::TEPAEntry::IsOriginProjectedInside

Source/Runtime/Experimental/Chaos/Public/Chaos/EPA.h, строка 125 · function

```
bool Chaos::TEPAEntry::IsOriginProjectedInside(const TVec3<T> * VertsABuffer,const TVec3<T> * VertsBBuffer,const T Epsilon) const
```

AST · строки 125–152

```
128 Объявляет — const TVec3<T> PN = Distance * PlaneNormal;
129 Объявляет — const TVec3<T> PA = MinkowskiVert(VertsABuffer, VertsBBuffer, IdxBuffer[0]) - PN;
130 Объявляет — const TVec3<T> PB = MinkowskiVert(VertsABuffer, VertsBBuffer, IdxBuffer[1]) - PN;
131 Объявляет — const TVec3<T> PC = MinkowskiVert(VertsABuffer, VertsBBuffer, IdxBuffer[2]) - PN;
133 Объявляет — const TVec3<T> PACNormal = TVec3<T>::CrossProduct(PA, PC);
134 Объявляет — const T PACSign = TVec3<T>::DotProduct(PACNormal, PlaneNormal);
135 Объявляет — const TVec3<T> PCBNormal = TVec3<T>::CrossProduct(PC, PB);
136 Объявляет — const T PCBSign = TVec3<T>::DotProduct(PCBNormal, PlaneNormal);
138 Если ((PACSign < -Epsilon && PCBSign > Epsilon) || (PACSign > Epsilon && PCBSign < -Epsilon))
140   Возвращает false
143 Объявляет — const TVec3<T> PBANormal = TVec3<T>::CrossProduct(PB, PA);
144 Объявляет — const T PBASign = TVec3<T>::DotProduct(PBANormal, PlaneNormal);
146 Если ((PACSign < -Epsilon && PBASign > Epsilon) || (PACSign > Epsilon && PBASign < -Epsilon))
148   Возвращает false
151 Возвращает true
```

<a id="sym-1404768"></a>

## Chaos::InitializeEPA

Source/Runtime/Experimental/Chaos/Public/Chaos/EPA.h, строка 156 · function

```
bool Chaos::InitializeEPA(TArray<TVec3<T>> & VertsA,TArray<TVec3<T>> & VertsB,TFunctionRef<TVector<T,3> (const TVec3<T> & V)> SupportA,TFunctionRef<TVector<T,3> (const TVec3<T> & V)> SupportB,TEPAWorkingArray<TEPAEntry<T>> & OutEntries,TVec3<T> & OutTouchNormal)
```

AST · строки 156–317

```
158 Объявляет — const int32 NumVerts = VertsA.Num();
159 Вызывает check(VertsB.Num() == NumVerts)
161 Объявляет — auto AddFartherPoint = [&](const TVec3<T>& Dir) { const TVec3<T> NegDir = -Dir; const TVec3<T> A0 = SupportA(Dir); //should we have a function that does both directions at once? const TVec3<T> A1 = SupportA(NegDir); const TVec3<T> B0 = SupportB(NegDir); const TVec3<T> B1 = SupportB(Dir); const TVec3<T> W0 = A0 - B0; const TVec3<T> W1 = A1 - B1; const T Dist0 = TVec3<T>::DotProduct(W0, Dir); const T Dist1 = TVec3<T>::DotProduct(W1, NegDir); if (Dist1 >= Dist0) { VertsA.Add(A1); VertsB.Add(B1); } else { VertsA.Add(A0); VertsB.Add(B0); } };
187 Вызывает OutEntries.AddUninitialized(4)
188 Записывает в OutTouchNormal значение TVec3<T>(0,0,1)
190 Объявляет — bool bValid = false;
192 Выбор ветви — switch(NumVerts)
194   Ветка 1
197     Вызывает AddFartherPoint(OutTouchNormal)
201   Ветка 2
204     Объявляет — TVec3<T> Dir = MinkowskiVert(VertsA.GetData(), VertsB.GetData(), 1) - MinkowskiVert(VertsA.GetData(), VertsB.GetData(), 0);
206     Записывает в bValid значение Dir.SizeSquared() > 1e-4
207     Если (bValid)
210       Объявляет — int32 BestAxis = 0;
211       Объявляет — T MinVal = TNumericLimits<T>::Max();
212       Цикл — for (int32 Axis = 0; Axis < 3; ++Axis)
214         Объявляет — const T AbsVal = FMath::Abs(Dir[Axis]);
215         Если (MinVal > AbsVal)
217           Записывает в BestAxis значение Axis
218           Записывает в MinVal значение AbsVal
221       Объявляет — const TVec3<T> OtherAxis = TVec3<T>::AxisVector(BestAxis);
222       Объявляет — const TVec3<T> Orthog = TVec3<T>::CrossProduct(Dir, OtherAxis);
223       Объявляет — const TVec3<T> Orthog2 = TVec3<T>::CrossProduct(Orthog, Dir);
225       Вызывает AddFartherPoint(Orthog)
226       Вызывает AddFartherPoint(Orthog2)
228       Записывает в bValid значение OutEntries[0].Initialize(VertsA.GetData(), VertsB.GetData(), 1, 2, 3, { 3,1,2 }, { 1,1,1 })
229       Обновляет bValid операцией &= с OutEntries[1].Initialize(VertsA.GetData(), VertsB.GetData(), 0, 3, 2, { 2,0,3 }, { 2,1,0 })
230       Обновляет bValid операцией &= с OutEntries[2].Initialize(VertsA.GetData(), VertsB.GetData(), 0, 1, 3, { 3,0,1 }, { 2,2,0 })
231       Обновляет bValid операцией &= с OutEntries[3].Initialize(VertsA.GetData(), VertsB.GetData(), 0, 2, 1, { 1,0,2 }, { 2,0,0 })
233       Если (!bValid)
235         Записывает в OutTouchNormal значение Orthog.GetUnsafeNormal()
236         Возвращает false
239     Иначе
242       Вызывает CHAOS_ENSURE(NumVerts == 1)
243       Возвращает false
245     Выходит из ближайшего цикла или switch — break;
247   Ветка 3
250     Записывает в bValid значение OutEntries[3].Initialize(VertsA.GetData(), VertsB.GetData(), 0, 2, 1, { 1,0,2 }, { 2,0,0 })
251     Если (CHAOS_ENSURE(bValid))
253       Объявляет — const TEPAEntry<T>& Base = OutEntries[3];
255       Вызывает AddFartherPoint(Base.PlaneNormal)
257       Записывает в bValid значение OutEntries[0].Initialize(VertsA.GetData(), VertsB.GetData(), 1, 2, 3, { 3,1,2 }, { 1,1,1 })
258       Обновляет bValid операцией &= с OutEntries[1].Initialize(VertsA.GetData(), VertsB.GetData(), 0, 3, 2, { 2,0,3 }, { 2,1,0 })
259       Обновляет bValid операцией &= с OutEntries[2].Initialize(VertsA.GetData(), VertsB.GetData(), 0, 1, 3, { 3,0,1 }, { 2,2,0 })
261       Если (!bValid)
263         Записывает в OutTouchNormal значение Base.PlaneNormal
264         Возвращает false
267     Выходит из ближайшего цикла или switch — break;
269   Ветка 4
271     Записывает в bValid значение OutEntries[0].Initialize(VertsA.GetData(), VertsB.GetData(), 1, 2, 3, { 3,1,2 }, { 1,1,1 })
272     Обновляет bValid операцией &= с OutEntries[1].Initialize(VertsA.GetData(), VertsB.GetData(), 0, 3, 2, { 2,0,3 }, { 2,1,0 })
273     Обновляет bValid операцией &= с OutEntries[2].Initialize(VertsA.GetData(), VertsB.GetData(), 0, 1, 3, { 3,0,1 }, { 2,2,0 })
274     Обновляет bValid операцией &= с OutEntries[3].Initialize(VertsA.GetData(), VertsB.GetData(), 0, 2, 1, { 1,0,2 }, { 2,0,0 })
276     Если (!bValid)
278       Вызывает CHAOS_ENSURE(false)
279       Вызывает UE_LOGF(LogChaos, Log, "Invalid tetrahedron encountered in InitializeEPA")
282     Выходит из ближайшего цикла или switch — break;
285   Ветка default
287     Вызывает CHAOS_ENSURE(false)
288     Выходит из ближайшего цикла или switch — break;
292 Если (bValid)
298   Объявляет — T MaxSignedDistance = 0;
299   Перебор — for (TEPAEntry<T>& Entry : OutEntries)
301     Если (FMath::Abs(Entry.Distance) > FMath::Abs(MaxSignedDistance))
303       Записывает в MaxSignedDistance значение Entry.Distance
307   Если (MaxSignedDistance < 0.0f)
309     Перебор — for (TEPAEntry<T>& Entry : OutEntries)
311       Вызывает Entry.SwapWinding(OutEntries.GetData())
316 Возвращает bValid
```

<a id="sym-1404769"></a>

## Chaos::InitializeEPA::__anonf0f1f3690202

Source/Runtime/Experimental/Chaos/Public/Chaos/EPA.h, строка 162 · function

```
Chaos::InitializeEPA::__anonf0f1f3690202(const TVec3<T>& Dir)
```

Лямбда AST · строки 162–185

```
161 Захват лямбды — [&]
163 Объявляет — const TVec3<T> NegDir = -Dir;
164 Объявляет — const TVec3<T> A0 = SupportA(Dir);
165 Объявляет — const TVec3<T> A1 = SupportA(NegDir);
166 Объявляет — const TVec3<T> B0 = SupportB(NegDir);
167 Объявляет — const TVec3<T> B1 = SupportB(Dir);
169 Объявляет — const TVec3<T> W0 = A0 - B0;
170 Объявляет — const TVec3<T> W1 = A1 - B1;
172 Объявляет — const T Dist0 = TVec3<T>::DotProduct(W0, Dir);
173 Объявляет — const T Dist1 = TVec3<T>::DotProduct(W1, NegDir);
175 Если (Dist1 >= Dist0)
177   Вызывает VertsA.Add(A1)
178   Вызывает VertsB.Add(B1)
180 Иначе
182   Вызывает VertsA.Add(A0)
183   Вызывает VertsB.Add(B0)
```

<a id="sym-1404770"></a>

## Chaos::InitializeEPA

Source/Runtime/Experimental/Chaos/Public/Chaos/EPA.h, строка 320 · function

```
bool Chaos::InitializeEPA(TArray<TVec3<T>> & VertsA,TArray<TVec3<T>> & VertsB,const SupportALambda & SupportA,const SupportBLambda & SupportB,TEPAWorkingArray<TEPAEntry<T>> & OutEntries,TVec3<T> & OutTouchNormal)
```

AST · строки 320–326

```
322 Объявляет — TFunctionRef<TVector<T, 3>(const TVec3<T>& V)> SupportARef(SupportA);
323 Объявляет — TFunctionRef<TVector<T, 3>(const TVec3<T>& V)> SupportBRef(SupportB);
325 Возвращает InitializeEPA<T>(VertsA, VertsB, SupportARef, SupportBRef, OutEntries, OutTouchNormal)
```

<a id="sym-1404771"></a>

## Chaos::EPAComputeVisibilityBorder

Source/Runtime/Experimental/Chaos/Public/Chaos/EPA.h, строка 335 · function

```
void Chaos::EPAComputeVisibilityBorder(TEPAWorkingArray<TEPAEntry<T>> & Entries,int32 EntryIdx,const TVec3<T> & W,TEPAWorkingArray<FEPAFloodEntry> & OutBorderEdges,TEPAWorkingArray<FEPAFloodEntry> & ToVisitStack)
```

AST · строки 335–376

```
338 Объявляет — TEPAEntry<T>& Entry = Entries[EntryIdx];
339 Цикл — for (int i = 0; i < 3; ++i)
341   Вызывает ToVisitStack.Add({ Entry.AdjFaces[i], Entry.AdjEdges[i] })
345 Объявляет — int32 Iteration = 0;
346 Объявляет — const int32 MaxIteration = 10000;
348 Цикл с условием — while (ToVisitStack.Num() && Iteration++ < MaxIteration)
350   Объявляет — const FEPAFloodEntry FloodEntry = ToVisitStack.Pop(EAllowShrinking::No);
351   Объявляет — TEPAEntry<T>& Entry = Entries[FloodEntry.EntryIdx];
352   Если (!Entry.bObsolete)
354     Если (Entry.DistanceToPlane(W) <= TEPAEntry<T>::SelectEpsilon(1.e-4f, 1.e-8))
357       Вызывает OutBorderEdges.Add(FloodEntry)
359     Иначе
362       Записывает в Entry.bObsolete значение true
363       Объявляет — const int32 Idx0 = FloodEntry.EdgeIdx;
364       Объявляет — const int32 Idx1 = (Idx0 + 1) % 3;
365       Объявляет — const int32 Idx2 = (Idx0 + 2) % 3;
366       Вызывает ToVisitStack.Add({ Entry.AdjFaces[Idx1], Entry.AdjEdges[Idx1] })
367       Вызывает ToVisitStack.Add({ Entry.AdjFaces[Idx2], Entry.AdjEdges[Idx2] })
372 Если (Iteration >= MaxIteration)
374   Вызывает UE_LOGF(LogChaos,Warning,"EPAComputeVisibilityBorder reached max iteration - something is wrong")
```

<a id="sym-1404772"></a>

## Chaos::ComputeEPAResults

Source/Runtime/Experimental/Chaos/Public/Chaos/EPA.h, строка 379 · function

```
void Chaos::ComputeEPAResults(const TVec3<T> * VertsA,const TVec3<T> * VertsB,const TEPAEntry<T> & Entry,T & OutPenetration,TVec3<T> & OutDir,TVec3<T> & OutA,TVec3<T> & OutB)
```

AST · строки 379–419

```
382 Объявляет — FSimplex SimplexIDs({ 0,1,2 });
383 Объявляет — TVec3<T> As[4] = { VertsA[Entry.IdxBuffer[0]], VertsA[Entry.IdxBuffer[1]], VertsA[Entry.IdxBuffer[2]] };
384 Объявляет — TVec3<T> Bs[4] = { VertsB[Entry.IdxBuffer[0]], VertsB[Entry.IdxBuffer[1]], VertsB[Entry.IdxBuffer[2]] };
385 Объявляет — TVec3<T> Simplex[4] = { As[0] - Bs[0], As[1] - Bs[1], As[2] - Bs[2] };
386 Объявляет — T Barycentric[4];
388 Записывает в OutDir значение SimplexFindClosestToOrigin(Simplex, SimplexIDs, Barycentric, As, Bs)
389 Записывает в OutPenetration значение OutDir.Size()
392 Если (OutPenetration < 1e-4)
394   Записывает в OutDir значение Entry.PlaneNormal
395   Если (Entry.Distance < 0)
397     Записывает в OutPenetration значение -OutPenetration
400 Иначе
402   Обновляет OutDir операцией /= с OutPenetration
403   Если (Entry.Distance < 0)
406     Записывает в OutDir значение -OutDir
407     Записывает в OutPenetration значение -OutPenetration
411 Записывает в OutA значение TVec3<T>(0)
412 Записывает в OutB значение TVec3<T>(0)
414 Цикл — for (int i = 0; i < SimplexIDs.NumVerts; ++i)
416   Обновляет OutA операцией += с As[i] * Barycentric[i]
417   Обновляет OutB операцией += с Bs[i] * Barycentric[i]
```

<a id="sym-1404773"></a>

## Chaos::IsEPASuccess

Source/Runtime/Experimental/Chaos/Public/Chaos/EPA.h, строка 431 · function

```
const bool Chaos::IsEPASuccess(EEPAResult EPAResult)
```

AST · строки 431–434

```
433 Возвращает (EPAResult == EEPAResult::Ok) || (EPAResult == EEPAResult::MaxIterations)
```

<a id="sym-1404774"></a>

## Chaos::EPA

Source/Runtime/Experimental/Chaos/Public/Chaos/EPA.h, строка 444 · function

```
EEPAResult Chaos::EPA(TArray<TVec3<T>> & VertsABuffer,TArray<TVec3<T>> & VertsBBuffer,const TSupportA & SupportA,const TSupportB & SupportB,T & OutPenetration,TVec3<T> & OutDir,TVec3<T> & WitnessA,TVec3<T> & WitnessB,const FReal Eps=1.e-2f)
```

AST · строки 444–449

```
446 Объявляет — const TFunctionRef<TVector<T, 3>(const TVec3<T>& V)> SupportFuncA(SupportA);
447 Объявляет — const TFunctionRef<TVector<T, 3>(const TVec3<T>& V)> SupportFuncB(SupportB);
448 Возвращает EPA<T>(VertsABuffer, VertsBBuffer, SupportFuncA, SupportFuncB, OutPenetration, OutDir, WitnessA, WitnessB, Eps)
```

<a id="sym-1404775"></a>

## Chaos::EPA

Source/Runtime/Experimental/Chaos/Public/Chaos/EPA.h, строка 452 · function

```
EEPAResult Chaos::EPA(TArray<TVec3<T>> & VertsABuffer,TArray<TVec3<T>> & VertsBBuffer,const TFunctionRef<TVector<T,3> (const TVec3<T> & V)> & SupportA,const TFunctionRef<TVector<T,3> (const TVec3<T> & V)> & SupportB,T & OutPenetration,TVec3<T> & OutDir,TVec3<T> & WitnessA,TVec3<T> & WitnessB,const FReal EpsRel=1.e-2f)
```

AST · строки 452–648

```
455 Операция — struct FEPAEntryWrapper { const TArray<TEPAEntry<T>>* Entries; int32 Idx; bool operator>(const FEPAEntryWrapper& Other) const { return (*Entries)[Idx] > (*Entries)[Other.Idx]; } }
466 Объявляет — constexpr T OriginInsideEps = 0.0f;
468 Объявляет — TEPAWorkingArray<TEPAEntry<T>> Entries;
470 Если (!InitializeEPA(VertsABuffer,VertsBBuffer,SupportA,SupportB, Entries, OutDir))
473   Записывает в OutPenetration значение 0
474   Записывает в WitnessA значение TVec3<T>(0)
475   Записывает в WitnessB значение TVec3<T>(0)
476   Возвращает EEPAResult::BadInitialSimplex
479 Ветка препроцессора — #if DEBUG_EPA
480   Объявляет — TArray<TVec3<T>> VertsWBuffer;
481   Цикл — for (int32 Idx = 0; Idx < 4; ++Idx)
483     Вызывает VertsWBuffer.Add(MinkowskiVert(VertsABuffer.GetData(), VertsBBuffer.GetData(), Idx))
487 Объявляет — TEPAWorkingArray<int32> Queue;
488 Цикл — for(int32 Idx = 0; Idx < Entries.Num(); ++Idx)
492   Если (Entries[Idx].Distance <= 0.0f || Entries[Idx].IsOriginProjectedInside(VertsABuffer.GetData(), VertsBBuffer.GetData(), OriginInsideEps))
494     Вызывает Queue.Add(Idx)
498 Объявляет — TEPAWorkingArray<FEPAFloodEntry> VisibilityBorder;
499 Объявляет — TEPAWorkingArray<FEPAFloodEntry> VisibilityBorderToVisitStack;
503 Объявляет — TEPAEntry<T> LastEntry = Queue.Num() > 0 ? Entries[Queue.Last()] : Entries[0];
504 Объявляет — T UpperBound = TNumericLimits<T>::Max();
505 Объявляет — T LowerBound = TNumericLimits<T>::Lowest();
506 Объявляет — bool bQueueDirty = true;
507 Объявляет — int32 Iteration = 0;
508 Объявляет — int32 constexpr MaxIterations = 128;
509 Объявляет — EEPAResult ResultStatus = EEPAResult::MaxIterations;
510 Цикл с условием — while (Queue.Num() && (Iteration++ < MaxIterations))
512   Если (bQueueDirty)
515     Вызывает std::sort(Queue.GetData(), Queue.GetData() + Queue.Num(), [&Entries](const int32 L, const int32 R) { return Entries[L] > Entries[R]; })
516     Записывает в bQueueDirty значение false
519   Объявляет — int32 EntryIdx = Queue.Pop(EAllowShrinking::No);
520   Объявляет — TEPAEntry<T>& Entry = Entries[EntryIdx];
526   Если (Entry.bObsolete)
529     Переходит к следующей итерации — continue;
532   Если (Entry.Distance > UpperBound)
534     Записывает в ResultStatus значение EEPAResult::Ok
535     Выходит из ближайшего цикла или switch — break;
538   Объявляет — const TVec3<T> ASupport = SupportA(Entry.PlaneNormal);
539   Объявляет — const TVec3<T> BSupport = SupportB(-Entry.PlaneNormal);
540   Объявляет — const TVec3<T> W = ASupport - BSupport;
541   Объявляет — const T DistanceToSupportPlane = TVec3<T>::DotProduct(Entry.PlaneNormal, W);
542   Если (DistanceToSupportPlane < UpperBound)
544     Записывает в UpperBound значение DistanceToSupportPlane
550   Записывает в LowerBound значение Entry.Distance
554   Объявляет — const T UpperBoundTolerance = (T(1) + EpsRel) * FMath::Abs(LowerBound);
555   Если (UpperBound <= UpperBoundTolerance)
557     Записывает в ResultStatus значение EEPAResult::Ok
558     Записывает в LastEntry значение Entry
559     Выходит из ближайшего цикла или switch — break;
562   Если (UpperBound < LowerBound)
565     Записывает в ResultStatus значение EEPAResult::Ok
566     Выходит из ближайшего цикла или switch — break;
569   Записывает в LastEntry значение Entry
572   Объявляет — const int32 NewVertIdx = VertsABuffer.Add(ASupport);
573   Вызывает VertsBBuffer.Add(BSupport)
575   Ветка препроцессора — #if DEBUG_EPA
576     Вызывает VertsWBuffer.Add(MinkowskiVert(VertsABuffer.GetData(), VertsBBuffer.GetData(), NewVertIdx))
579   Записывает в Entry.bObsolete значение true
580   Вызывает VisibilityBorder.Reset()
581   Вызывает VisibilityBorderToVisitStack.Reset()
582   Вызывает EPAComputeVisibilityBorder(Entries, EntryIdx, W, VisibilityBorder, VisibilityBorderToVisitStack)
583   Объявляет — const int32 NumBorderEdges = VisibilityBorder.Num();
584   Объявляет — const int32 FirstIdxInBatch = Entries.Num();
585   Объявляет — int32 NewIdx = FirstIdxInBatch;
586   Вызывает Entries.AddUninitialized(NumBorderEdges)
587   Если (NumBorderEdges >= 3)
589     Объявляет — bool bTerminate = false;
590     Цикл — for (int32 VisibilityIdx = 0; VisibilityIdx < NumBorderEdges; ++VisibilityIdx)
593       Объявляет — const FEPAFloodEntry& BorderInfo = VisibilityBorder[VisibilityIdx];
594       Объявляет — TEPAEntry<T>& NewEntry = Entries[NewIdx];
595       Объявляет — const int32 BorderEntryIdx = BorderInfo.EntryIdx;
596       Объявляет — TEPAEntry<T>& BorderEntry = Entries[BorderEntryIdx];
597       Объявляет — const int32 BorderEdgeIdx0 = BorderInfo.EdgeIdx;
598       Объявляет — const int32 BorderEdgeIdx1 = (BorderEdgeIdx0 + 1) % 3;
599       Объявляет — const int32 NextEntryIdx = (VisibilityIdx + 1) < VisibilityBorder.Num() ? NewIdx + 1 : FirstIdxInBatch;
600       Объявляет — const int32 PrevEntryIdx = NewIdx > FirstIdxInBatch ? NewIdx - 1 : FirstIdxInBatch + NumBorderEdges - 1;
601       Объявляет — const bool bValidTri = NewEntry.Initialize(VertsABuffer.GetData(), VertsBBuffer.GetData(), BorderEntry.IdxBuffer[BorderEdgeIdx1], BorderEntry.IdxBuffer[BorderEdgeIdx0], NewVertIdx, { BorderEntryIdx, PrevEntryIdx, NextEntryIdx }, { BorderEdgeIdx0, 2, 1 });
604       Записывает в BorderEntry.AdjFaces[BorderEdgeIdx0] значение NewIdx
605       Записывает в BorderEntry.AdjEdges[BorderEdgeIdx0] значение 0
607       Если (!bValidTri)
610         Записывает в ResultStatus значение EEPAResult::Degenerate
611         Записывает в bTerminate значение true
612         Выходит из ближайшего цикла или switch — break;
619       Если (bValidTri && NewEntry.Distance <= UpperBound)
622         Если (NewEntry.Distance <= 0.0f || NewEntry.IsOriginProjectedInside(VertsABuffer.GetData(), VertsBBuffer.GetData(), OriginInsideEps))
624           Вызывает Queue.Add(NewIdx)
625           Записывает в bQueueDirty значение true
629       Операция — ++NewIdx
632     Если (bTerminate)
634       Выходит из ближайшего цикла или switch — break;
637   Иначе
640     Записывает в ResultStatus значение EEPAResult::Degenerate
641     Выходит из ближайшего цикла или switch — break;
645 Вызывает ComputeEPAResults(VertsABuffer.GetData(), VertsBBuffer.GetData(), LastEntry, OutPenetration, OutDir, WitnessA, WitnessB)
647 Возвращает ResultStatus
```

<a id="sym-1404776"></a>

## Chaos::EPA::FEPAEntryWrapper::operator >

Source/Runtime/Experimental/Chaos/Public/Chaos/EPA.h, строка 460 · function

```
bool Chaos::EPA::FEPAEntryWrapper::operator >(const FEPAEntryWrapper & Other) const
```

AST · строки 460–463

```
462 Возвращает (*Entries)[Idx] > (*Entries)[Other.Idx]
```

<a id="sym-1404777"></a>

## Chaos::EPA::__anonf0f1f3690302

Source/Runtime/Experimental/Chaos/Public/Chaos/EPA.h, строка 515 · function

```
Chaos::EPA::__anonf0f1f3690302(const int32 L, const int32 R)
```

Лямбда AST · строки 515–515

```
515 Захват лямбды — [&Entries]
515 Возвращает Entries[L] > Entries[R]
```

<a id="sym-1404778"></a>

## Chaos::VectorMinkowskiVert

Source/Runtime/Experimental/Chaos/Public/Chaos/EPAVectorized.h, строка 19 · function

```
const VectorRegister4Float Chaos::VectorMinkowskiVert(const VectorRegister4Float * VertsABuffer,const VectorRegister4Float * VertsBBuffer,const int32 Idx)
```

Возвращает результат VectorSubtract с аргументами VertsABuffer[Idx], VertsBBuffer[Idx]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает VectorSubtract(VertsABuffer[Idx], VertsBBuffer[Idx])
```

<a id="sym-1404779"></a>

## Chaos::VectorTEPAEntry::operator >

Source/Runtime/Experimental/Chaos/Public/Chaos/EPAVectorized.h, строка 34 · function

```
bool Chaos::VectorTEPAEntry::operator >(const VectorTEPAEntry & Other) const
```

AST · строки 34–37

```
36 Возвращает static_cast<bool>(::VectorMaskBits(VectorCompareGT(Distance, Other.Distance)))
```

<a id="sym-1404780"></a>

## Chaos::VectorTEPAEntry::Initialize

Source/Runtime/Experimental/Chaos/Public/Chaos/EPAVectorized.h, строка 39 · function

```
bool Chaos::VectorTEPAEntry::Initialize(const VectorRegister4Float * VerticesA,const VectorRegister4Float * VerticesB,int32 InIdx0,int32 InIdx1,int32 InIdx2,const TVector<int32,3> & InAdjFaces,const TVector<int32,3> & InAdjEdges)
```

AST · строки 39–68

```
41 Объявляет — const VectorRegister4Float V0 = VectorMinkowskiVert(VerticesA, VerticesB, InIdx0);
42 Объявляет — const VectorRegister4Float V1 = VectorMinkowskiVert(VerticesA, VerticesB, InIdx1);
43 Объявляет — const VectorRegister4Float V2 = VectorMinkowskiVert(VerticesA, VerticesB, InIdx2);
45 Объявляет — const VectorRegister4Float V0V1 = VectorSubtract(V1, V0);
46 Объявляет — const VectorRegister4Float V0V2 = VectorSubtract(V2, V0);
47 Объявляет — const VectorRegister4Float Norm = VectorCross(V0V1, V0V2);
48 Объявляет — const VectorRegister4Float NormLenSq = VectorDot3(Norm, Norm);
49 Объявляет — constexpr VectorRegister4Float Eps = MakeVectorRegisterFloatConstant(1e-4f, 1e-4f, 1e-4f, 1e-4f);
50 Объявляет — const VectorRegister4Float EpsGTNormLenSq = VectorCompareGT(Eps, NormLenSq);
51 Если (::VectorMaskBits(EpsGTNormLenSq))
53   Возвращает false
55 Записывает в PlaneNormal значение VectorMultiply(Norm, VectorReciprocalSqrt(NormLenSq))
57 Записывает в IdxBuffer[0] значение InIdx0
58 Записывает в IdxBuffer[1] значение InIdx1
59 Записывает в IdxBuffer[2] значение InIdx2
61 Записывает в AdjFaces значение InAdjFaces
62 Записывает в AdjEdges значение InAdjEdges
64 Записывает в Distance значение VectorDot3(PlaneNormal, V0)
65 Записывает в bObsolete значение false
67 Возвращает true
```

<a id="sym-1404781"></a>

## Chaos::VectorTEPAEntry::SwapWinding

Source/Runtime/Experimental/Chaos/Public/Chaos/EPAVectorized.h, строка 70 · function

```
void Chaos::VectorTEPAEntry::SwapWinding(VectorTEPAEntry * Entries)
```

AST · строки 70–98

```
73 Вызывает std::swap(IdxBuffer[0], IdxBuffer[1])
81 Объявляет — auto UpdateAdjEdge = [Entries, this](int32 Old, int32 New) { VectorTEPAEntry& AdjFace = Entries[AdjFaces[Old]]; int32& StaleAdjIdx = AdjFace.AdjEdges[AdjEdges[Old]]; check(StaleAdjIdx == Old); StaleAdjIdx = New; };
89 Вызывает UpdateAdjEdge(1, 2)
90 Вызывает UpdateAdjEdge(2, 1)
93 Вызывает std::swap(AdjFaces[1], AdjFaces[2])
94 Вызывает std::swap(AdjEdges[1], AdjEdges[2])
96 Записывает в PlaneNormal значение VectorNegate(PlaneNormal)
97 Записывает в Distance значение VectorNegate(Distance)
```

<a id="sym-1404782"></a>

## Chaos::VectorTEPAEntry::SwapWinding::__anon696e9b480102

Source/Runtime/Experimental/Chaos/Public/Chaos/EPAVectorized.h, строка 82 · function

```
Chaos::VectorTEPAEntry::SwapWinding::__anon696e9b480102(int32 Old, int32 New)
```

Лямбда AST · строки 82–87

```
81 Захват лямбды — [Entries, this]
83 Объявляет — VectorTEPAEntry& AdjFace = Entries[AdjFaces[Old]];
84 Объявляет — int32& StaleAdjIdx = AdjFace.AdjEdges[AdjEdges[Old]];
85 Вызывает check(StaleAdjIdx == Old)
86 Записывает в StaleAdjIdx значение New
```

<a id="sym-1404783"></a>

## Chaos::VectorTEPAEntry::DistanceToPlane

Source/Runtime/Experimental/Chaos/Public/Chaos/EPAVectorized.h, строка 100 · function

```
VectorRegister4Float Chaos::VectorTEPAEntry::DistanceToPlane(const VectorRegister4Float & X) const
```

AST · строки 100–103

```
102 Возвращает VectorSubtract(VectorDot3(PlaneNormal, X), Distance)
```

<a id="sym-1404784"></a>

## Chaos::VectorTEPAEntry::IsOriginProjectedInside

Source/Runtime/Experimental/Chaos/Public/Chaos/EPAVectorized.h, строка 105 · function

```
bool Chaos::VectorTEPAEntry::IsOriginProjectedInside(const VectorRegister4Float * VertsABuffer,const VectorRegister4Float * VertsBBuffer,const VectorRegister4Float Epsilon) const
```

AST · строки 105–145

```
108 Объявляет — const VectorRegister4Float PN = VectorMultiply(Distance, PlaneNormal);
109 Объявляет — const VectorRegister4Float PA = VectorSubtract(VectorMinkowskiVert(VertsABuffer, VertsBBuffer, IdxBuffer[0]), PN);
110 Объявляет — const VectorRegister4Float PB = VectorSubtract(VectorMinkowskiVert(VertsABuffer, VertsBBuffer, IdxBuffer[1]), PN);
111 Объявляет — const VectorRegister4Float PC = VectorSubtract(VectorMinkowskiVert(VertsABuffer, VertsBBuffer, IdxBuffer[2]), PN);
113 Объявляет — const VectorRegister4Float PACNormal = VectorCross(PA, PC);
114 Объявляет — const VectorRegister4Float PACSign = VectorDot3(PACNormal, PlaneNormal);
115 Объявляет — const VectorRegister4Float PCBNormal = VectorCross(PC, PB);
116 Объявляет — const VectorRegister4Float PCBSign = VectorDot3(PCBNormal, PlaneNormal);
119 Объявляет — const VectorRegister4Float MinusEps = VectorNegate(Epsilon);
120 Объявляет — const VectorRegister4Float MinusEpsGTPACSign = VectorCompareGT(MinusEps, PACSign);
121 Объявляет — const VectorRegister4Float PCBSignGTEps = VectorCompareGT(PCBSign, Epsilon);
122 Объявляет — const VectorRegister4Float PACSignGTEps = VectorCompareGT(PACSign, Epsilon);
123 Объявляет — const VectorRegister4Float MinusEpsGTPCBSign = VectorCompareGT(MinusEps, PCBSign);
125 Объявляет — const VectorRegister4Float InterACCB = VectorBitwiseAnd(MinusEpsGTPACSign, PCBSignGTEps);
126 Объявляет — const VectorRegister4Float InterCBAC = VectorBitwiseAnd(PACSignGTEps, MinusEpsGTPCBSign);
127 Объявляет — const VectorRegister4Float IsFalse1 = VectorBitwiseOr(InterACCB, InterCBAC);
132 Объявляет — const VectorRegister4Float PBANormal = VectorCross(PB, PA);
133 Объявляет — const VectorRegister4Float PBASign = VectorDot3(PBANormal, PlaneNormal);
135 Объявляет — const VectorRegister4Float PBASignGTEps = VectorCompareGT(PBASign, Epsilon);
136 Объявляет — const VectorRegister4Float MinusEpsGTPBASign = VectorCompareGT(MinusEps, PBASign);
138 Объявляет — const VectorRegister4Float InterACBA = VectorBitwiseAnd(MinusEpsGTPACSign, PBASignGTEps);
139 Объявляет — const VectorRegister4Float InterBAAC = VectorBitwiseAnd(PACSignGTEps, MinusEpsGTPBASign);
140 Объявляет — const VectorRegister4Float IsFalse2 = VectorBitwiseOr(InterACBA, InterBAAC);
142 Объявляет — const VectorRegister4Float IsFalse = VectorBitwiseOr(IsFalse1, IsFalse2);
144 Возвращает !static_cast<bool>(::VectorMaskBits(IsFalse))
```

<a id="sym-1404785"></a>

## Chaos::VectorInitializeEPA

Source/Runtime/Experimental/Chaos/Public/Chaos/EPAVectorized.h, строка 148 · function

```
bool Chaos::VectorInitializeEPA(TArray<VectorRegister4Float> & VertsA,TArray<VectorRegister4Float> & VertsB,const SupportALambda & SupportA,const SupportBLambda & SupportB,TEPAWorkingArray<VectorTEPAEntry> & OutEntries,VectorRegister4Float & OutTouchNormal)
```

AST · строки 148–316

```
150 Объявляет — const int32 NumVerts = VertsA.Num();
151 Вызывает check(VertsB.Num() == NumVerts)
153 Объявляет — auto AddFartherPoint = [&](const VectorRegister4Float& Dir) { const VectorRegister4Float NegDir = VectorNegate(Dir); const VectorRegister4Float A0 = SupportA(Dir); //should we have a function that does both directions at once? const VectorRegister4Float A1 = SupportA(NegDir); const VectorRegister4Float B0 = SupportB(NegDir); const VectorRegister4Float B1 = SupportB(Dir); const VectorRegister4Float W0 = VectorSubtract(A0, B0); const VectorRegister4Float W1 = VectorSubtract(A1, B1); const VectorRegister4Float Dist0 = VectorDot3(W0, Dir); const VectorRegister4Float Dist1 = VectorDot3(W1, NegDir); const VectorRegister4Float IsDist1GEDist0 = VectorCompareGE(Dist1, Dist0); if (::VectorMaskBits(IsDist1GEDist0)) { VertsA.Add(A1); VertsB.Add(B1); } else { VertsA.Add(A0); VertsB.Add(B0); } };
181 Вызывает OutEntries.AddUninitialized(4)
182 Записывает в OutTouchNormal значение MakeVectorRegisterFloat(0.0f, 0.0f, 1.0f, 0.0f)
184 Объявляет — bool bValid = false;
186 Выбор ветви — switch (NumVerts)
188   Ветка 1
191     Вызывает AddFartherPoint(OutTouchNormal)
195   Ветка 2
198     Объявляет — const VectorRegister4Float Dir = VectorSubtract(VectorMinkowskiVert(VertsA.GetData(), VertsB.GetData(), 1), VectorMinkowskiVert(VertsA.GetData(), VertsB.GetData(), 0));
200     Объявляет — constexpr VectorRegister4Float Eps = MakeVectorRegisterFloatConstant(1e-4f, 1e-4f, 1e-4f, 1e-4f);
201     Объявляет — const VectorRegister4Float Valid = VectorCompareGT(VectorDot3(Dir, Dir), Eps);
202     Если (::VectorMaskBits(Valid))
205       Объявляет — const VectorRegister4Float DirAbs = VectorAbs(Dir);
206       Объявляет — const VectorRegister4Float DirAbs0 = VectorSwizzle(DirAbs, 0, 0, 0, 0);
207       Объявляет — const VectorRegister4Float DirAbs1 = VectorSwizzle(DirAbs, 1, 1, 1, 1);
208       Объявляет — const VectorRegister4Float DirAbs2 = VectorSwizzle(DirAbs, 2, 2, 2, 2);
210       Объявляет — const VectorRegister4Float Dir0GTDir1 = VectorCompareGT(DirAbs0, DirAbs1);
211       Объявляет — const VectorRegister4Float Dir0GTDir2 = VectorCompareGT(DirAbs0, DirAbs2);
212       Объявляет — const VectorRegister4Float Dir1GTDir2 = VectorCompareGT(DirAbs1, DirAbs2);
214       Объявляет — constexpr VectorRegister4Float Axis1 = MakeVectorRegisterFloatConstant(0.0f, 1.0f, 0.0f, 0.0f);
215       Объявляет — constexpr VectorRegister4Float Axis2 = MakeVectorRegisterFloatConstant(0.0f, 0.0f, 1.0f, 0.0f);
217       Объявляет — const VectorRegister4Float Axis01 = VectorSelect(Dir0GTDir1, Axis1, GlobalVectorConstants::Float1000);
218       Объявляет — const VectorRegister4Float Axis02 = VectorSelect(Dir0GTDir2, Axis2, GlobalVectorConstants::Float1000);
219       Объявляет — const VectorRegister4Float OtherAxis = VectorSelect(Dir1GTDir2, Axis02, Axis01);
221       Объявляет — const VectorRegister4Float Orthog = VectorCross(Dir, OtherAxis);
222       Объявляет — const VectorRegister4Float Orthog2 = VectorCross(Orthog, Dir);
224       Вызывает AddFartherPoint(Orthog)
225       Вызывает AddFartherPoint(Orthog2)
227       Записывает в bValid значение OutEntries[0].Initialize(VertsA.GetData(), VertsB.GetData(), 1, 2, 3, { 3,1,2 }, { 1,1,1 })
228       Обновляет bValid операцией &= с OutEntries[1].Initialize(VertsA.GetData(), VertsB.GetData(), 0, 3, 2, { 2,0,3 }, { 2,1,0 })
229       Обновляет bValid операцией &= с OutEntries[2].Initialize(VertsA.GetData(), VertsB.GetData(), 0, 1, 3, { 3,0,1 }, { 2,2,0 })
230       Обновляет bValid операцией &= с OutEntries[3].Initialize(VertsA.GetData(), VertsB.GetData(), 0, 2, 1, { 1,0,2 }, { 2,0,0 })
232       Если (!bValid)
234         Записывает в OutTouchNormal значение VectorNormalizeAccurate(Orthog)
235         Возвращает false
238     Иначе
241       Вызывает CHAOS_ENSURE(NumVerts == 1)
242       Возвращает false
244     Выходит из ближайшего цикла или switch — break;
246   Ветка 3
249     Записывает в bValid значение OutEntries[3].Initialize(VertsA.GetData(), VertsB.GetData(), 0, 2, 1, { 1,0,2 }, { 2,0,0 })
250     Если (CHAOS_ENSURE(bValid))
252       Объявляет — const VectorTEPAEntry& Base = OutEntries[3];
254       Вызывает AddFartherPoint(Base.PlaneNormal)
256       Записывает в bValid значение OutEntries[0].Initialize(VertsA.GetData(), VertsB.GetData(), 1, 2, 3, { 3,1,2 }, { 1,1,1 })
257       Обновляет bValid операцией &= с OutEntries[1].Initialize(VertsA.GetData(), VertsB.GetData(), 0, 3, 2, { 2,0,3 }, { 2,1,0 })
258       Обновляет bValid операцией &= с OutEntries[2].Initialize(VertsA.GetData(), VertsB.GetData(), 0, 1, 3, { 3,0,1 }, { 2,2,0 })
260       Если (!bValid)
262         Записывает в OutTouchNormal значение Base.PlaneNormal
263         Возвращает false
266     Выходит из ближайшего цикла или switch — break;
268   Ветка 4
270     Записывает в bValid значение OutEntries[0].Initialize(VertsA.GetData(), VertsB.GetData(), 1, 2, 3, { 3,1,2 }, { 1,1,1 })
271     Обновляет bValid операцией &= с OutEntries[1].Initialize(VertsA.GetData(), VertsB.GetData(), 0, 3, 2, { 2,0,3 }, { 2,1,0 })
272     Обновляет bValid операцией &= с OutEntries[2].Initialize(VertsA.GetData(), VertsB.GetData(), 0, 1, 3, { 3,0,1 }, { 2,2,0 })
273     Обновляет bValid операцией &= с OutEntries[3].Initialize(VertsA.GetData(), VertsB.GetData(), 0, 2, 1, { 1,0,2 }, { 2,0,0 })
275     Если (!bValid)
277       Вызывает CHAOS_ENSURE(false)
278       Вызывает UE_LOGF(LogChaos, Log, "Invalid tetrahedron encountered in VectorInitializeEPA")
281     Выходит из ближайшего цикла или switch — break;
284   Ветка default
286     Вызывает CHAOS_ENSURE(false)
287     Выходит из ближайшего цикла или switch — break;
291 Если (bValid)
297   Объявляет — VectorRegister4Float MaxSignedDistance = VectorZero();
298   Перебор — for (VectorTEPAEntry& Entry : OutEntries)
300     Объявляет — const VectorRegister4Float AbsDistance = VectorAbs(Entry.Distance);
301     Объявляет — const VectorRegister4Float AbsMaxSignedDistance = VectorAbs(MaxSignedDistance);
302     Объявляет — const VectorRegister4Float AbsDistGTMax = VectorCompareGT(AbsDistance, AbsMaxSignedDistance);
303     Записывает в MaxSignedDistance значение VectorSelect(AbsDistGTMax, Entry.Distance, MaxSignedDistance)
305   Объявляет — VectorRegister4Float MaxSignedDistanceNeg = VectorCompareGT(VectorZero(), MaxSignedDistance);
306   Если (::VectorMaskBits(MaxSignedDistanceNeg))
308     Перебор — for (VectorTEPAEntry& Entry : OutEntries)
310       Вызывает Entry.SwapWinding(OutEntries.GetData())
315 Возвращает bValid
```

<a id="sym-1404786"></a>

## Chaos::VectorInitializeEPA::__anon696e9b480202

Source/Runtime/Experimental/Chaos/Public/Chaos/EPAVectorized.h, строка 154 · function

```
Chaos::VectorInitializeEPA::__anon696e9b480202(const VectorRegister4Float& Dir)
```

Лямбда AST · строки 154–179

```
153 Захват лямбды — [&]
155 Объявляет — const VectorRegister4Float NegDir = VectorNegate(Dir);
156 Объявляет — const VectorRegister4Float A0 = SupportA(Dir);
157 Объявляет — const VectorRegister4Float A1 = SupportA(NegDir);
158 Объявляет — const VectorRegister4Float B0 = SupportB(NegDir);
159 Объявляет — const VectorRegister4Float B1 = SupportB(Dir);
161 Объявляет — const VectorRegister4Float W0 = VectorSubtract(A0, B0);
162 Объявляет — const VectorRegister4Float W1 = VectorSubtract(A1, B1);
164 Объявляет — const VectorRegister4Float Dist0 = VectorDot3(W0, Dir);
165 Объявляет — const VectorRegister4Float Dist1 = VectorDot3(W1, NegDir);
167 Объявляет — const VectorRegister4Float IsDist1GEDist0 = VectorCompareGE(Dist1, Dist0);
169 Если (::VectorMaskBits(IsDist1GEDist0))
171   Вызывает VertsA.Add(A1)
172   Вызывает VertsB.Add(B1)
174 Иначе
176   Вызывает VertsA.Add(A0)
177   Вызывает VertsB.Add(B0)
```

<a id="sym-1404787"></a>

## Chaos::VectorEPAComputeVisibilityBorder

Source/Runtime/Experimental/Chaos/Public/Chaos/EPAVectorized.h, строка 319 · function

```
void Chaos::VectorEPAComputeVisibilityBorder(TEPAWorkingArray<VectorTEPAEntry> & Entries,int32 EntryIdx,const VectorRegister4Float & W,TEPAWorkingArray<FEPAFloodEntry> & OutBorderEdges,TEPAWorkingArray<FEPAFloodEntry> & ToVisitStack)
```

AST · строки 319–361

```
321 Объявляет — constexpr VectorRegister4Float Eps = MakeVectorRegisterFloatConstant(1.e-4f, 1.e-4f, 1.e-4f, 1.e-4f);
323 Объявляет — VectorTEPAEntry& Entry = Entries[EntryIdx];
324 Цикл — for (int i = 0; i < 3; ++i)
326   Вызывает ToVisitStack.Add({ Entry.AdjFaces[i], Entry.AdjEdges[i] })
330 Объявляет — int32 Iteration = 0;
331 Объявляет — const int32 MaxIteration = 10000;
333 Цикл с условием — while (ToVisitStack.Num() && Iteration++ < MaxIteration)
335   Объявляет — const FEPAFloodEntry FloodEntry = ToVisitStack.Pop(EAllowShrinking::No);
336   Объявляет — VectorTEPAEntry& Entry = Entries[FloodEntry.EntryIdx];
337   Если (!Entry.bObsolete)
339     Если (::VectorMaskBits(VectorCompareLE(Entry.DistanceToPlane(W), Eps)))
342       Вызывает OutBorderEdges.Add(FloodEntry)
344     Иначе
347       Записывает в Entry.bObsolete значение true
348       Объявляет — const int32 Idx0 = FloodEntry.EdgeIdx;
349       Объявляет — const int32 Idx1 = (Idx0 + 1) % 3;
350       Объявляет — const int32 Idx2 = (Idx0 + 2) % 3;
351       Вызывает ToVisitStack.Add({ Entry.AdjFaces[Idx1], Entry.AdjEdges[Idx1] })
352       Вызывает ToVisitStack.Add({ Entry.AdjFaces[Idx2], Entry.AdjEdges[Idx2] })
357 Если (Iteration >= MaxIteration)
359   Вызывает UE_LOGF(LogChaos, Warning, "VectorEPAComputeVisibilityBorder reached max iteration - something is wrong")
```

<a id="sym-1404788"></a>

## Chaos::VectorComputeEPAResults

Source/Runtime/Experimental/Chaos/Public/Chaos/EPAVectorized.h, строка 363 · function

```
void Chaos::VectorComputeEPAResults(const VectorRegister4Float * VertsA,const VectorRegister4Float * VertsB,const VectorTEPAEntry & Entry,VectorRegister4Float & OutPenetration,VectorRegister4Float & OutDir,VectorRegister4Float & OutA,VectorRegister4Float & OutB,EEPAResult & ResultStatus)
```

AST · строки 363–422

```
367 Объявляет — VectorRegister4Float As[4] = { VertsA[Entry.IdxBuffer[0]], VertsA[Entry.IdxBuffer[1]], VertsA[Entry.IdxBuffer[2]] };
368 Объявляет — VectorRegister4Float Bs[4] = { VertsB[Entry.IdxBuffer[0]], VertsB[Entry.IdxBuffer[1]], VertsB[Entry.IdxBuffer[2]] };
369 Объявляет — VectorRegister4Float Simplex[4] = { VectorSubtract(As[0], Bs[0]), VectorSubtract(As[1], Bs[1]), VectorSubtract(As[2], Bs[2]) };
370 Объявляет — VectorRegister4Float Barycentric;
371 Объявляет — int32 NumVerts = 3;
372 Записывает в OutDir значение VectorSimplexFindClosestToOrigin(Simplex, NumVerts, Barycentric, As, Bs)
374 Объявляет — const VectorRegister4Float DotDir = VectorDot4(OutDir, OutDir);
376 Если (VectorContainsNaNOrInfinite(DotDir))
378   Записывает в OutPenetration значение VectorZero()
379   Записывает в ResultStatus значение EEPAResult::NoValidContact
382 Записывает в OutPenetration значение VectorSqrt(DotDir)
384 Объявляет — constexpr float EpsFloat = 1e-4f;
385 Объявляет — constexpr VectorRegister4Float Eps = MakeVectorRegisterFloatConstant(EpsFloat, EpsFloat, EpsFloat, EpsFloat);
388 Если (::VectorMaskBits(VectorCompareGT(Eps, OutPenetration)))
390   Записывает в OutDir значение Entry.PlaneNormal
391   Если (::VectorMaskBits(VectorCompareGT(VectorZero(), Entry.Distance)))
393     Записывает в OutPenetration значение VectorNegate(OutPenetration)
396 Иначе
398   Записывает в OutDir значение VectorDivide(OutDir, OutPenetration)
399   Если (::VectorMaskBits(VectorCompareGT(VectorZero(), Entry.Distance)))
402     Записывает в OutDir значение VectorNegate(OutDir)
403     Записывает в OutPenetration значение VectorNegate(OutPenetration)
407 Записывает в OutA значение VectorZero()
408 Записывает в OutB значение VectorZero()
411 Объявляет — VectorRegister4Float Barycentrics[4];
412 Записывает в Barycentrics[0] значение VectorSwizzle(Barycentric, 0, 0, 0, 0)
413 Записывает в Barycentrics[1] значение VectorSwizzle(Barycentric, 1, 1, 1, 1)
414 Записывает в Barycentrics[2] значение VectorSwizzle(Barycentric, 2, 2, 2, 2)
415 Записывает в Barycentrics[3] значение VectorSwizzle(Barycentric, 3, 3, 3, 3)
417 Цикл — for (int i = 0; i < NumVerts; ++i)
419   Записывает в OutA значение VectorMultiplyAdd(As[i], Barycentrics[i], OutA)
420   Записывает в OutB значение VectorMultiplyAdd(Bs[i], Barycentrics[i], OutB)
```

<a id="sym-1404789"></a>

## Chaos::VectorEPA

Source/Runtime/Experimental/Chaos/Public/Chaos/EPAVectorized.h, строка 425 · function

```
EEPAResult Chaos::VectorEPA(TArray<VectorRegister4Float> & VertsABuffer,TArray<VectorRegister4Float> & VertsBBuffer,const TSupportA & SupportA,const TSupportB & SupportB,VectorRegister4Float & OutPenetration,VectorRegister4Float & OutDir,VectorRegister4Float & WitnessA,VectorRegister4Float & WitnessB)
```

AST · строки 425–614

```
427 Объявляет — const VectorRegister4Float OriginInsideEps = VectorZero();
429 Объявляет — TEPAWorkingArray<VectorTEPAEntry> Entries;
431 Если (!VectorInitializeEPA(VertsABuffer, VertsBBuffer, SupportA, SupportB, Entries, OutDir))
434   Записывает в OutPenetration значение VectorZero()
435   Записывает в WitnessA значение VectorZero()
436   Записывает в WitnessB значение VectorZero()
437   Возвращает EEPAResult::BadInitialSimplex
440 Ветка препроцессора — #if DEBUG_EPA
441   Объявляет — TArray<TVec3<FRealSingle>> VertsWBuffer;
442   Цикл — for (int32 Idx = 0; Idx < 4; ++Idx)
444     Вызывает VertsWBuffer.Add(VectorMinkowskiVert(VertsABuffer.GetData(), VertsBBuffer.GetData(), Idx))
448 Объявляет — TEPAWorkingArray<int32> Queue;
449 Цикл — for(int32 Idx = 0; Idx < Entries.Num(); ++Idx)
451   Объявляет — const bool bIsZeroGTDist = static_cast<bool>(::VectorMaskBits(VectorCompareGE(VectorZero(), Entries[Idx].Distance)));
454   Если (bIsZeroGTDist || Entries[Idx].IsOriginProjectedInside(VertsABuffer.GetData(), VertsBBuffer.GetData(), OriginInsideEps))
456     Вызывает Queue.Add(Idx)
460 Объявляет — TEPAWorkingArray<FEPAFloodEntry> VisibilityBorder;
461 Объявляет — TEPAWorkingArray<FEPAFloodEntry> VisibilityBorderToVisitStack;
463 Объявляет — VectorTEPAEntry LastEntry = Queue.Num() > 0 ? Entries[Queue.Last()] : Entries[0];
465 Объявляет — constexpr VectorRegister4Float MaxLimit = MakeVectorRegisterFloatConstant(TNumericLimits<FRealSingle>::Max(), TNumericLimits<FRealSingle>::Max(), TNumericLimits<FRealSingle>::Max(), TNumericLimits<FRealSingle>::Max());
466 Объявляет — constexpr VectorRegister4Float MinLimit = MakeVectorRegisterFloatConstant(TNumericLimits<FRealSingle>::Lowest(), TNumericLimits<FRealSingle>::Lowest(), TNumericLimits<FRealSingle>::Lowest(), TNumericLimits<FRealSingle>::Lowest());
468 Объявляет — VectorRegister4Float UpperBound = MaxLimit;
469 Объявляет — VectorRegister4Float LowerBound = MinLimit;
470 Объявляет — bool bQueueDirty = true;
471 Объявляет — int32 Iteration = 0;
472 Объявляет — int32 constexpr MaxIterations = 128;
473 Объявляет — EEPAResult ResultStatus = EEPAResult::MaxIterations;
474 Цикл с условием — while (Queue.Num() && (Iteration++ < MaxIterations))
476   Если (bQueueDirty)
479     Вызывает std::sort(Queue.GetData(), Queue.GetData() + Queue.Num(), [&Entries](const int32 L, const int32 R) { return Entries[L] > Entries[R]; })
480     Записывает в bQueueDirty значение false
483   Объявляет — int32 EntryIdx = Queue.Pop(EAllowShrinking::No);
484   Объявляет — VectorTEPAEntry& Entry = Entries[EntryIdx];
490   Если (Entry.bObsolete)
493     Переходит к следующей итерации — continue;
496   Если (::VectorMaskBits(VectorCompareGT(Entry.Distance, UpperBound)))
498     Записывает в ResultStatus значение EEPAResult::Ok
499     Выходит из ближайшего цикла или switch — break;
502   Объявляет — const VectorRegister4Float ASupport = SupportA(Entry.PlaneNormal);
503   Объявляет — const VectorRegister4Float BSupport = SupportB(VectorNegate(Entry.PlaneNormal));
504   Объявляет — const VectorRegister4Float W = VectorSubtract(ASupport, BSupport);
505   Объявляет — const VectorRegister4Float DistanceToSupportPlane = VectorDot3(Entry.PlaneNormal, W);
510   Записывает в UpperBound значение VectorMin(DistanceToSupportPlane, UpperBound)
511   Записывает в LowerBound значение Entry.Distance
514   Объявляет — constexpr VectorRegister4Float SmallFloatEps = MakeVectorRegisterFloatConstant(1.e-5f, 1.e-5f, 1.e-5f, 1.e-5f);
516   Объявляет — constexpr VectorRegister4Float OnePlusRelativeEps = MakeVectorRegisterFloatConstant(1.01f, 1.01f, 1.01f, 1.01f);
519   Объявляет — const VectorRegister4Float UpperBoundTolerance = VectorAdd(VectorMultiply(OnePlusRelativeEps, VectorAbs(LowerBound)), SmallFloatEps);
520   Объявляет — const VectorRegister4Float UpperBoundLEUpperBoundTolerance = VectorCompareLE(UpperBound, UpperBoundTolerance);
521   Если (::VectorMaskBits(UpperBoundLEUpperBoundTolerance))
523     Записывает в ResultStatus значение EEPAResult::Ok
524     Записывает в LastEntry значение Entry
525     Выходит из ближайшего цикла или switch — break;
528   Объявляет — const VectorRegister4Float LowGTUp = VectorCompareGT(LowerBound, UpperBound);
529   Если (::VectorMaskBits(LowGTUp))
532     Записывает в ResultStatus значение EEPAResult::Ok
533     Выходит из ближайшего цикла или switch — break;
536   Записывает в LastEntry значение Entry
538   Объявляет — const int32 NewVertIdx = VertsABuffer.Add(ASupport);
539   Вызывает VertsBBuffer.Add(BSupport)
541   Ветка препроцессора — #if DEBUG_EPA
542     Вызывает VertsWBuffer.Add(VectorMinkowskiVert(VertsABuffer.GetData(), VertsBBuffer.GetData(), NewVertIdx))
545   Записывает в Entry.bObsolete значение true
546   Вызывает VisibilityBorder.Reset()
547   Вызывает VisibilityBorderToVisitStack.Reset()
548   Вызывает VectorEPAComputeVisibilityBorder(Entries, EntryIdx, W, VisibilityBorder, VisibilityBorderToVisitStack)
549   Объявляет — const int32 NumBorderEdges = VisibilityBorder.Num();
550   Объявляет — const int32 FirstIdxInBatch = Entries.Num();
551   Объявляет — int32 NewIdx = FirstIdxInBatch;
552   Вызывает Entries.AddUninitialized(NumBorderEdges)
553   Если (NumBorderEdges >= 3)
555     Объявляет — bool bTerminate = false;
556     Цикл — for (int32 VisibilityIdx = 0; VisibilityIdx < NumBorderEdges; ++VisibilityIdx)
559       Объявляет — const FEPAFloodEntry& BorderInfo = VisibilityBorder[VisibilityIdx];
560       Объявляет — VectorTEPAEntry& NewEntry = Entries[NewIdx];
561       Объявляет — const int32 BorderEntryIdx = BorderInfo.EntryIdx;
562       Объявляет — VectorTEPAEntry& BorderEntry = Entries[BorderEntryIdx];
563       Объявляет — const int32 BorderEdgeIdx0 = BorderInfo.EdgeIdx;
564       Объявляет — const int32 BorderEdgeIdx1 = (BorderEdgeIdx0 + 1) % 3;
565       Объявляет — const int32 NextEntryIdx = (VisibilityIdx + 1) < VisibilityBorder.Num() ? NewIdx + 1 : FirstIdxInBatch;
566       Объявляет — const int32 PrevEntryIdx = NewIdx > FirstIdxInBatch ? NewIdx - 1 : FirstIdxInBatch + NumBorderEdges - 1;
567       Объявляет — const bool bValidTri = NewEntry.Initialize(VertsABuffer.GetData(), VertsBBuffer.GetData(), BorderEntry.IdxBuffer[BorderEdgeIdx1], BorderEntry.IdxBuffer[BorderEdgeIdx0], NewVertIdx, { BorderEntryIdx, PrevEntryIdx, NextEntryIdx }, { BorderEdgeIdx0, 2, 1 });
570       Записывает в BorderEntry.AdjFaces[BorderEdgeIdx0] значение NewIdx
571       Записывает в BorderEntry.AdjEdges[BorderEdgeIdx0] значение 0
573       Если (!bValidTri)
576         Записывает в ResultStatus значение EEPAResult::Degenerate
577         Записывает в bTerminate значение true
578         Выходит из ближайшего цикла или switch — break;
585       Если (bValidTri && ::VectorMaskBits(VectorCompareGE(UpperBound, NewEntry.Distance)))
588         Если (::VectorMaskBits(VectorCompareGE(VectorZero(), NewEntry.Distance))|| NewEntry.IsOriginProjectedInside(VertsABuffer.GetData(), VertsBBuffer.GetData(), OriginInsideEps))
590           Вызывает Queue.Add(NewIdx)
591           Записывает в bQueueDirty значение true
595       Операция — ++NewIdx
598     Если (bTerminate)
600       Выходит из ближайшего цикла или switch — break;
603   Иначе
606     Записывает в ResultStatus значение EEPAResult::Degenerate
607     Выходит из ближайшего цикла или switch — break;
611 Вызывает VectorComputeEPAResults(VertsABuffer.GetData(), VertsBBuffer.GetData(), LastEntry, OutPenetration, OutDir, WitnessA, WitnessB, ResultStatus)
613 Возвращает ResultStatus
```

<a id="sym-1404790"></a>

## Chaos::VectorEPA::__anon696e9b480302

Source/Runtime/Experimental/Chaos/Public/Chaos/EPAVectorized.h, строка 479 · function

```
Chaos::VectorEPA::__anon696e9b480302(const int32 L, const int32 R)
```

Лямбда AST · строки 479–479

```
479 Захват лямбды — [&Entries]
479 Возвращает Entries[L] > Entries[R]
```

<a id="sym-1404791"></a>

## Chaos::FErrorReporter::FErrorReporter

Source/Runtime/Experimental/Chaos/Public/Chaos/ErrorReporter.h, строка 11 · function

```
Chaos::FErrorReporter::FErrorReporter(FString ErrorPrefix="")
```

AST · строки 11–16

```
12 Инициализирует — : bEncountedErrors(false) , bUnhandledErrors(false) , Prefix(ErrorPrefix)
15 Пустое тело функции.
```

<a id="sym-1404792"></a>

## Chaos::FErrorReporter::HandleLatestError

Source/Runtime/Experimental/Chaos/Public/Chaos/ErrorReporter.h, строка 18 · function

```
void Chaos::FErrorReporter::HandleLatestError()
```

Выполняет присваивание bUnhandledErrors из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в bUnhandledErrors значение false
```

<a id="sym-1404793"></a>

## Chaos::FErrorReporter::ContainsUnhandledError

Source/Runtime/Experimental/Chaos/Public/Chaos/ErrorReporter.h, строка 23 · function

```
bool Chaos::FErrorReporter::ContainsUnhandledError() const
```

AST · строки 23–26

```
25 Возвращает bUnhandledErrors
```

<a id="sym-1404794"></a>

## Chaos::FErrorReporter::ReportLog

Source/Runtime/Experimental/Chaos/Public/Chaos/ErrorReporter.h, строка 28 · function

```
void Chaos::FErrorReporter::ReportLog(const TCHAR * ErrorMsg)
```

AST · строки 28–38

```
30 Если (Prefix != "")
32   Вызывает UE_LOGF(LogChaos, Log, "ErrorReporter (%ls): %ls", *Prefix, ErrorMsg)
34 Иначе
36   Вызывает UE_LOGF(LogChaos, Log, "ErrorReporter: %ls", ErrorMsg)
```

<a id="sym-1404795"></a>

## Chaos::FErrorReporter::ReportWarning

Source/Runtime/Experimental/Chaos/Public/Chaos/ErrorReporter.h, строка 40 · function

```
void Chaos::FErrorReporter::ReportWarning(const TCHAR * ErrorMsg)
```

AST · строки 40–50

```
42 Если (Prefix != "")
44   Вызывает UE_LOGF(LogChaos, Warning, "ErrorReporter (%ls): %ls", *Prefix, ErrorMsg)
46 Иначе
48   Вызывает UE_LOGF(LogChaos, Warning, "ErrorReporter: %ls", ErrorMsg)
```

<a id="sym-1404796"></a>

## Chaos::FErrorReporter::ReportError

Source/Runtime/Experimental/Chaos/Public/Chaos/ErrorReporter.h, строка 52 · function

```
void Chaos::FErrorReporter::ReportError(const TCHAR * ErrorMsg)
```

AST · строки 52–57

```
54 Вызывает ReportWarning(ErrorMsg)
55 Записывает в bEncountedErrors значение true
56 Записывает в bUnhandledErrors значение true
```

<a id="sym-1404797"></a>

## Chaos::FErrorReporter::EncounteredAnyErrors

Source/Runtime/Experimental/Chaos/Public/Chaos/ErrorReporter.h, строка 59 · function

```
bool Chaos::FErrorReporter::EncounteredAnyErrors() const
```

AST · строки 59–62

```
61 Возвращает bEncountedErrors
```

<a id="sym-1404798"></a>

## Chaos::FErrorReporter::SetPrefix

Source/Runtime/Experimental/Chaos/Public/Chaos/ErrorReporter.h, строка 64 · function

```
void Chaos::FErrorReporter::SetPrefix(FString NewPrefix)
```

Выполняет присваивание Prefix из NewPrefix. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в Prefix значение NewPrefix
```

<a id="sym-1404799"></a>

## Chaos::FErrorReporter::GetPrefix

Source/Runtime/Experimental/Chaos/Public/Chaos/ErrorReporter.h, строка 69 · function

```
FString Chaos::FErrorReporter::GetPrefix()
```

AST · строки 69–72

```
71 Возвращает Prefix
```

<a id="sym-1404800"></a>

## Chaos::Private::TABTestingConstraintContainerSolver::TABTestingConstraintContainerSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ABTestingConstraintContainerSolver.h, строка 56 · function

```
Chaos::Private::TABTestingConstraintContainerSolver::TABTestingConstraintContainerSolver(TUniquePtr<FContainerSolverTypeA> && InSolverA,TUniquePtr<FContainerSolverTypeB> && InSolverB,const int32 InPriority,const FABTestFunctor & InABTestFunctor)
```

AST · строки 56–68

```
61 Инициализирует — : FConstraintContainerSolver(InPriority) , SolverA(MoveTemp(InSolverA)) , SolverB(MoveTemp(InSolverB)) , SolverBodyContainerA(nullptr) , SolverBodyContainerB() , ABTestFunctor(InABTestFunctor)
67 Пустое тело функции.
```

<a id="sym-1404801"></a>

## Chaos::Private::TABTestingConstraintContainerSolver::GetNumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ABTestingConstraintContainerSolver.h, строка 70 · function

```
int32 Chaos::Private::TABTestingConstraintContainerSolver::GetNumConstraints() const
```

Возвращает результат SolverA->GetNumConstraints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает SolverA->GetNumConstraints()
```

<a id="sym-1404802"></a>

## Chaos::Private::TABTestingConstraintContainerSolver::AddConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ABTestingConstraintContainerSolver.h, строка 75 · function

```
void Chaos::Private::TABTestingConstraintContainerSolver::AddConstraints()
```

AST · строки 75–79

```
77 Вызывает SolverA->AddConstraints()
78 Вызывает SolverB->AddConstraints()
```

<a id="sym-1404803"></a>

## Chaos::Private::TABTestingConstraintContainerSolver::AddConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ABTestingConstraintContainerSolver.h, строка 81 · function

```
void Chaos::Private::TABTestingConstraintContainerSolver::AddConstraints(const TArrayView<Private::FPBDIslandConstraint * > & Constraints)
```

AST · строки 81–85

```
83 Вызывает SolverA->AddConstraints(Constraints)
84 Вызывает SolverB->AddConstraints(Constraints)
```

<a id="sym-1404804"></a>

## Chaos::Private::TABTestingConstraintContainerSolver::AddBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ABTestingConstraintContainerSolver.h, строка 87 · function

```
void Chaos::Private::TABTestingConstraintContainerSolver::AddBodies(FSolverBodyContainer & SolverBodyContainer)
```

AST · строки 87–92

```
89 Записывает в SolverBodyContainerA значение &SolverBodyContainer
91 Вызывает SolverA->AddBodies(*SolverBodyContainerA)
```

<a id="sym-1404805"></a>

## Chaos::Private::TABTestingConstraintContainerSolver::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ABTestingConstraintContainerSolver.h, строка 94 · function

```
void Chaos::Private::TABTestingConstraintContainerSolver::GatherInput(const FReal Dt)
```

Передаёт управление SolverA->GatherInput с аргументами Dt. Сам вызов записан как отдельная инструкция.

AST · строки 94–98

```
96 Вызывает SolverA->GatherInput(Dt)
```

<a id="sym-1404806"></a>

## Chaos::Private::TABTestingConstraintContainerSolver::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ABTestingConstraintContainerSolver.h, строка 100 · function

```
void Chaos::Private::TABTestingConstraintContainerSolver::GatherInput(const FReal Dt,const int32 BeginIndex,const int32 EndIndex)
```

Передаёт управление SolverA->GatherInput с аргументами Dt, BeginIndex, EndIndex. Сам вызов записан как отдельная инструкция.

AST · строки 100–104

```
102 Вызывает SolverA->GatherInput(Dt, BeginIndex, EndIndex)
```

<a id="sym-1404807"></a>

## Chaos::Private::TABTestingConstraintContainerSolver::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ABTestingConstraintContainerSolver.h, строка 106 · function

```
void Chaos::Private::TABTestingConstraintContainerSolver::ScatterOutput(const FReal Dt)
```

AST · строки 106–111

```
108 Вызывает SolverA->ScatterOutput(Dt)
109 Записывает в SolverBodyContainerA значение nullptr
```

<a id="sym-1404808"></a>

## Chaos::Private::TABTestingConstraintContainerSolver::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ABTestingConstraintContainerSolver.h, строка 113 · function

```
void Chaos::Private::TABTestingConstraintContainerSolver::ScatterOutput(const FReal Dt,const int32 BeginIndex,const int32 EndIndex)
```

AST · строки 113–118

```
115 Вызывает SolverA->ScatterOutput(Dt, BeginIndex, EndIndex)
116 Записывает в SolverBodyContainerA значение nullptr
```

<a id="sym-1404809"></a>

## Chaos::Private::TABTestingConstraintContainerSolver::PreApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ABTestingConstraintContainerSolver.h, строка 120 · function

```
void Chaos::Private::TABTestingConstraintContainerSolver::PreApplyPositionConstraints(const FReal Dt)
```

AST · строки 120–135

```
123 Вызывает SolverBodyContainerA->CopyTo(SolverBodyContainerB)
126 Вызывает SolverB->AddBodies(SolverBodyContainerB)
129 Вызывает SolverB->GatherInput(Dt)
131 Вызывает SolverA->PreApplyPositionConstraints(Dt)
132 Вызывает SolverB->PreApplyPositionConstraints(Dt)
134 Вызывает CallABTestFunctor(ESolverPhase::PreApplyPositionConstraints)
```

<a id="sym-1404810"></a>

## Chaos::Private::TABTestingConstraintContainerSolver::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ABTestingConstraintContainerSolver.h, строка 137 · function

```
void Chaos::Private::TABTestingConstraintContainerSolver::ApplyPositionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 137–143

```
139 Вызывает SolverA->ApplyPositionConstraints(Dt, It, NumIts)
140 Вызывает SolverB->ApplyPositionConstraints(Dt, It, NumIts)
142 Вызывает CallABTestFunctor(ESolverPhase::PostApplyPositionConstraints)
```

<a id="sym-1404811"></a>

## Chaos::Private::TABTestingConstraintContainerSolver::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ABTestingConstraintContainerSolver.h, строка 145 · function

```
void Chaos::Private::TABTestingConstraintContainerSolver::ApplyPositionConstraints(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex)
```

AST · строки 145–151

```
147 Вызывает SolverA->ApplyPositionConstraints(Dt, It, NumIts, BeginIndex, EndIndex)
148 Вызывает SolverB->ApplyPositionConstraints(Dt, It, NumIts, BeginIndex, EndIndex)
150 Вызывает CallABTestFunctor(ESolverPhase::PostApplyPositionConstraints)
```

<a id="sym-1404812"></a>

## Chaos::Private::TABTestingConstraintContainerSolver::PreApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ABTestingConstraintContainerSolver.h, строка 153 · function

```
void Chaos::Private::TABTestingConstraintContainerSolver::PreApplyVelocityConstraints(const FReal Dt)
```

AST · строки 153–161

```
155 Вызывает SolverBodyContainerB.SetImplicitVelocities(Dt)
157 Вызывает SolverA->PreApplyVelocityConstraints(Dt)
158 Вызывает SolverB->PreApplyVelocityConstraints(Dt)
160 Вызывает CallABTestFunctor(ESolverPhase::PreApplyVelocityConstraints)
```

<a id="sym-1404813"></a>

## Chaos::Private::TABTestingConstraintContainerSolver::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ABTestingConstraintContainerSolver.h, строка 163 · function

```
void Chaos::Private::TABTestingConstraintContainerSolver::ApplyVelocityConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 163–169

```
165 Вызывает SolverA->ApplyVelocityConstraints(Dt, It, NumIts)
166 Вызывает SolverB->ApplyVelocityConstraints(Dt, It, NumIts)
168 Вызывает CallABTestFunctor(ESolverPhase::PostApplyVelocityConstraints)
```

<a id="sym-1404814"></a>

## Chaos::Private::TABTestingConstraintContainerSolver::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ABTestingConstraintContainerSolver.h, строка 171 · function

```
void Chaos::Private::TABTestingConstraintContainerSolver::ApplyVelocityConstraints(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex)
```

AST · строки 171–177

```
173 Вызывает SolverA->ApplyVelocityConstraints(Dt, It, NumIts, BeginIndex, EndIndex)
174 Вызывает SolverB->ApplyVelocityConstraints(Dt, It, NumIts, BeginIndex, EndIndex)
176 Вызывает CallABTestFunctor(ESolverPhase::PostApplyVelocityConstraints)
```

<a id="sym-1404815"></a>

## Chaos::Private::TABTestingConstraintContainerSolver::PreApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ABTestingConstraintContainerSolver.h, строка 179 · function

```
void Chaos::Private::TABTestingConstraintContainerSolver::PreApplyProjectionConstraints(const FReal Dt)
```

AST · строки 179–187

```
181 Вызывает SolverBodyContainerB.ApplyCorrections()
183 Вызывает SolverA->PreApplyProjectionConstraints(Dt)
184 Вызывает SolverB->PreApplyProjectionConstraints(Dt)
186 Вызывает CallABTestFunctor(ESolverPhase::PreApplyProjectionConstraints)
```

<a id="sym-1404816"></a>

## Chaos::Private::TABTestingConstraintContainerSolver::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ABTestingConstraintContainerSolver.h, строка 189 · function

```
void Chaos::Private::TABTestingConstraintContainerSolver::ApplyProjectionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 189–195

```
191 Вызывает SolverA->ApplyProjectionConstraints(Dt, It, NumIts)
192 Вызывает SolverB->ApplyProjectionConstraints(Dt, It, NumIts)
194 Вызывает CallABTestFunctor(ESolverPhase::PostApplyProjectionConstraints)
```

<a id="sym-1404817"></a>

## Chaos::Private::TABTestingConstraintContainerSolver::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ABTestingConstraintContainerSolver.h, строка 197 · function

```
void Chaos::Private::TABTestingConstraintContainerSolver::ApplyProjectionConstraints(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex)
```

AST · строки 197–203

```
199 Вызывает SolverA->ApplyProjectionConstraints(Dt, It, NumIts, BeginIndex, EndIndex)
200 Вызывает SolverB->ApplyProjectionConstraints(Dt, It, NumIts, BeginIndex, EndIndex)
202 Вызывает CallABTestFunctor(ESolverPhase::PostApplyProjectionConstraints)
```

<a id="sym-1404818"></a>

## Chaos::Private::TABTestingConstraintContainerSolver::CallABTestFunctor

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ABTestingConstraintContainerSolver.h, строка 206 · function

```
void Chaos::Private::TABTestingConstraintContainerSolver::CallABTestFunctor(const ESolverPhase Phase)
```

AST · строки 206–212

```
208 Если (ABTestFunctor != nullptr)
210   Вызывает ABTestFunctor(Phase, *SolverA, *SolverB, *SolverBodyContainerA, SolverBodyContainerB)
```

<a id="sym-1404819"></a>

## Chaos::Private::TABTestingConstraintContainerSolver::ResetImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ABTestingConstraintContainerSolver.h, строка 221 · function

```
void Chaos::Private::TABTestingConstraintContainerSolver::ResetImpl(const int32 MaxConstraints)
```

AST · строки 221–226

```
223 Вызывает SolverA->Reset(MaxConstraints)
224 Вызывает SolverB->Reset(MaxConstraints)
225 Записывает в SolverBodyContainerA значение nullptr
```

<a id="sym-1404820"></a>

## Chaos::Private::TABTestingConstraintContainerSolver::SupportsPartitioning

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ABTestingConstraintContainerSolver.h, строка 228 · function

```
bool Chaos::Private::TABTestingConstraintContainerSolver::SupportsPartitioning() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 228–228

```
228 Возвращает false
```

<a id="sym-1404821"></a>

## Chaos::Private::TABTestingConstraintContainerSolver::SortConstraintsByPartitionIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ABTestingConstraintContainerSolver.h, строка 230 · function

```
bool Chaos::Private::TABTestingConstraintContainerSolver::SortConstraintsByPartitionIndex(const TArray<int32> & PartitionIndices,const TArray<int32> & PrefixSum)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 230–234

```
233 Возвращает false
```

<a id="sym-1404822"></a>

## Chaos::Private::TABTestingConstraintContainerSolver::GetAllConstrainedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ABTestingConstraintContainerSolver.h, строка 236 · function

```
void Chaos::Private::TABTestingConstraintContainerSolver::GetAllConstrainedParticles(TArray<const FGeometryParticleHandle * > & ParticleHandles) const
```

Передаёт управление ParticleHandles.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 236–240

```
239 Вызывает ParticleHandles.Reset()
```

<a id="sym-1404823"></a>

## Chaos::Private::FPBDConstraintGroupSolver::UE_NONCOPYABLE

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 25 · prototype

```
Chaos::Private::FPBDConstraintGroupSolver::UE_NONCOPYABLE(FPBDConstraintGroupSolver)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1404824"></a>

## Chaos::Private::FPBDConstraintGroupSolver::FPBDConstraintGroupSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 27 · prototype

```
Chaos::Private::FPBDConstraintGroupSolver::FPBDConstraintGroupSolver()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396304)

<a id="sym-1404825"></a>

## Chaos::Private::FPBDConstraintGroupSolver::~FPBDConstraintGroupSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 28 · prototype

```
Chaos::Private::FPBDConstraintGroupSolver::~FPBDConstraintGroupSolver()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396305)

<a id="sym-1404826"></a>

## Chaos::Private::FPBDConstraintGroupSolver::GetIterationSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 33 · function

```
FIterationSettings Chaos::Private::FPBDConstraintGroupSolver::GetIterationSettings() const
```

AST · строки 33–36

```
35 Возвращает Iterations
```

<a id="sym-1404827"></a>

## Chaos::Private::FPBDConstraintGroupSolver::SetIterationSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 41 · function

```
void Chaos::Private::FPBDConstraintGroupSolver::SetIterationSettings(const FIterationSettings & InIterations)
```

Выполняет присваивание Iterations из InIterations. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–44

```
43 Записывает в Iterations значение InIterations
```

<a id="sym-1404828"></a>

## Chaos::Private::FPBDConstraintGroupSolver::GetNumSolverBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 51 · function

```
int32 Chaos::Private::FPBDConstraintGroupSolver::GetNumSolverBodies() const
```

Возвращает результат SolverBodyContainer.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает SolverBodyContainer.Num()
```

<a id="sym-1404829"></a>

## Chaos::Private::FPBDConstraintGroupSolver::GetNumSolverConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 59 · function

```
int32 Chaos::Private::FPBDConstraintGroupSolver::GetNumSolverConstraints() const
```

AST · строки 59–62

```
61 Возвращает TotalNumConstraints
```

<a id="sym-1404830"></a>

## Chaos::Private::FPBDConstraintGroupSolver::SetConstraintSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 67 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::SetConstraintSolver(const int32 ContainerId,TUniquePtr<FConstraintContainerSolver> && Solver)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396306)

Комментарий исходника

```
Attach a constraint solver to the specified ContainerId. This must be for the same constraint type as the container with that Id.
```

<a id="sym-1404831"></a>

## Chaos::Private::FPBDConstraintGroupSolver::SetConstraintSolverPriority

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 72 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::SetConstraintSolverPriority(const int32 ContainerId,const int32 Priority)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396307)

Комментарий исходника

```
Set the solver priority of the specified constraint type
```

<a id="sym-1404832"></a>

## Chaos::Private::FPBDConstraintGroupSolver::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 77 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::Reset()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396310)

Комментарий исходника

```
Reset all state - called once per tick
```

<a id="sym-1404833"></a>

## Chaos::Private::FPBDConstraintGroupSolver::AddConstraintsAndBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 82 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::AddConstraintsAndBodies()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396311)

Комментарий исходника

```
Set up the constraints solvers and body containers with pointers to their constraint and particles, but do not collect any data.
```

<a id="sym-1404834"></a>

## Chaos::Private::FPBDConstraintGroupSolver::GatherBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 87 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::GatherBodies(const FReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396312)

Комментарий исходника

```
Collect all the data for all solver bodies from their respective particles.
```

<a id="sym-1404835"></a>

## Chaos::Private::FPBDConstraintGroupSolver::GatherBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 93 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::GatherBodies(const FReal Dt,const int32 BeginBodyIndex,const int32 EndBodyIndex)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396314)

Комментарий исходника

```
Collect all the data for the specified range of solver bodies from their respective particles. Will be called from multiple
threads with different non-overlapping indices.
```

<a id="sym-1404836"></a>

## Chaos::Private::FPBDConstraintGroupSolver::GatherConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 98 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::GatherConstraints(const FReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396313)

Комментарий исходника

```
Collect all the data for all constraint solvers from their respective constraints.
```

<a id="sym-1404837"></a>

## Chaos::Private::FPBDConstraintGroupSolver::GatherConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 104 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::GatherConstraints(const FReal Dt,const int32 BeginConstraintIndex,const int32 EndConstraintIndex)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396316)

Комментарий исходника

```
Collect all the data for the specified range of constraint solvers from their respective constraints. Will be called from multiple
threads with different non-overlapping indices.
```

<a id="sym-1404838"></a>

## Chaos::Private::FPBDConstraintGroupSolver::PreApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 110 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::PreApplyPositionConstraints(const FReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396332)

Комментарий исходника

```
For additional processing after gathering all the data.
Calls PreApplyConstraints on each container solver.
```

<a id="sym-1404839"></a>

## Chaos::Private::FPBDConstraintGroupSolver::PreApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 111 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::PreApplyVelocityConstraints(const FReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396339)

<a id="sym-1404840"></a>

## Chaos::Private::FPBDConstraintGroupSolver::PreApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 112 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::PreApplyProjectionConstraints(const FReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396346)

<a id="sym-1404841"></a>

## Chaos::Private::FPBDConstraintGroupSolver::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 117 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::ApplyPositionConstraints(const FReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396335)

Комментарий исходника

```
Apply positional constraints, and set the body velocities
```

<a id="sym-1404842"></a>

## Chaos::Private::FPBDConstraintGroupSolver::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 122 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::ApplyVelocityConstraints(const FReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396342)

Комментарий исходника

```
Apply any velocity constraints, and update the body velocities
```

<a id="sym-1404843"></a>

## Chaos::Private::FPBDConstraintGroupSolver::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 127 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::ApplyProjectionConstraints(const FReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396349)

Комментарий исходника

```
Apply projection to attempt to fix up any errors left over from the Position and Velocity saolver phases
```

<a id="sym-1404844"></a>

## Chaos::Private::FPBDConstraintGroupSolver::ApplyConstraintsParallelTasks

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 150 · prototype

```
TArray<UE::Tasks::FTask> Chaos::Private::FPBDConstraintGroupSolver::ApplyConstraintsParallelTasks(const FReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396350)

Комментарий исходника

```
Calls the private pre-apply and apply constraints functions in the following order:
 PreApplyPositionConstraintsParallelTasks
 ApplyPositionConstraintsParallelTasks

 PreApplyVelocityConstraintsParallelTasks
 ApplyVelocityConstraintsParallelTasks

 PreApplyProjectionConstraintsParallelTasks
 ApplyProjectionConstraintsParallelTasks

This is equivalent to calling the public pre-apply and apply constraints functions,
however, it parallelizes the constraint solve by scheduling and executing tasks
provided their respective prerequisite tasks.

The function returns a TArray<UE::Tasks::FTask> of the tasks to be executed last.
The caller of this function must do one of the following:
  1) if there will be more tasks launched, use the returned tasks as a prerequisites for the next task
  2) if these were the last tasks and this is NOT called from within task, call UE::Tasks::Wait.
  3) if these were the last tasks and this IS called from within task, call UE::Tasks::AddNested.
```

<a id="sym-1404845"></a>

## Chaos::Private::FPBDConstraintGroupSolver::ScatterBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 155 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::ScatterBodies(const FReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396318)

Комментарий исходника

```
Push results from all solver bodies back to their respective particles.
```

<a id="sym-1404846"></a>

## Chaos::Private::FPBDConstraintGroupSolver::ScatterBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 161 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::ScatterBodies(const FReal Dt,const int32 BeginBodyIndex,const int32 EndBodyIndex)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396320)

Комментарий исходника

```
Push results from the specified range of solver bodies back to their respective particles. Will be called from multiple
threads with different non-overlapping indices.
```

<a id="sym-1404847"></a>

## Chaos::Private::FPBDConstraintGroupSolver::ScatterConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 166 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::ScatterConstraints(const FReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396319)

Комментарий исходника

```
Push results from all constraint solvers back to their respective constraints.
```

<a id="sym-1404848"></a>

## Chaos::Private::FPBDConstraintGroupSolver::ScatterConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 172 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::ScatterConstraints(const FReal Dt,const int32 BeginConstraintIndex,const int32 EndConstraintIndex)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396321)

Комментарий исходника

```
Push results from the specified range of constraint solvers back to their respective constraints.Will be called from multiple
threads with different non-overlapping indices. The range covers all constraint types.
```

<a id="sym-1404849"></a>

## Chaos::Private::FPBDConstraintGroupSolver::SolveInParallel

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 177 · prototype

```
const bool Chaos::Private::FPBDConstraintGroupSolver::SolveInParallel() const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396323)

Комментарий исходника

```
Decides whether the constraint solver is called in parallel batches
```

<a id="sym-1404850"></a>

## Chaos::Private::FPBDConstraintGroupSolver::GetNumSerialConstraintBatches

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 183 · prototype

```
UE_INTERNAL int32 Chaos::Private::FPBDConstraintGroupSolver::GetNumSerialConstraintBatches(const int32 ContainerId) const
```

Комментарий исходника

```
Returns the number of serial constraint batches for the given ContainerId.
Returns 0 if partitioning is disabled or the container doesn't exist in this group.
```

<a id="sym-1404851"></a>

## Chaos::Private::FPBDConstraintGroupSolver::ApplyToConstraintRange

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 190 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::ApplyToConstraintRange(const int32 BeginConstraintIndex,const int32 EndConstraintIndex,const LambdaType & Lambda)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396315)

Комментарий исходника

```
Loop over the range of constraints and apply the lambda. The range is treats constraints of all types as a contiguous list
and the function loops over constraint types and maps the range into the solver ranges for each type.
```

<a id="sym-1404852"></a>

## Chaos::Private::FPBDConstraintGroupSolver::SortSolverContainers

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 193 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::SortSolverContainers()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396308)

Комментарий исходника

```
Sort the solvers based on Level and other criteria for more stable solving
```

<a id="sym-1404853"></a>

## Chaos::Private::FPBDConstraintGroupSolver::ResetImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 196 · function

```
void Chaos::Private::FPBDConstraintGroupSolver::ResetImpl()
```

AST · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-1404854"></a>

## Chaos::Private::FPBDConstraintGroupSolver::SetConstraintSolverImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 199 · function

```
void Chaos::Private::FPBDConstraintGroupSolver::SetConstraintSolverImpl(const int32 ContainerId)
```

AST · строки 199–199

```
199 Пустое тело функции.
```

<a id="sym-1404855"></a>

## Chaos::Private::FPBDConstraintGroupSolver::AddConstraintsImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 202 · function

```
void Chaos::Private::FPBDConstraintGroupSolver::AddConstraintsImpl()
```

AST · строки 202–202

```
202 Пустое тело функции.
```

<a id="sym-1404856"></a>

## Chaos::Private::FPBDConstraintGroupSolver::GatherBodiesImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 205 · function

```
void Chaos::Private::FPBDConstraintGroupSolver::GatherBodiesImpl(const FReal Dt,const int32 BeginBodyIndex,const int32 EndBodyIndex)
```

AST · строки 205–205

```
205 Пустое тело функции.
```

<a id="sym-1404857"></a>

## Chaos::Private::FPBDConstraintGroupSolver::DispatchUpdateSolverBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 225 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::DispatchUpdateSolverBodies(Lambda UpdateSolverBodies,const FReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396325)

<a id="sym-1404858"></a>

## Chaos::Private::FPBDConstraintGroupSolver::DispatchApplyConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 228 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::DispatchApplyConstraints(Lambda ApplyConstraints,const FReal Dt,const int32 It,const int32 NumIts)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396327)

<a id="sym-1404859"></a>

## Chaos::Private::FPBDConstraintGroupSolver::PreApplyPositionConstraintsParallelTasks

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 232 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::PreApplyPositionConstraintsParallelTasks(const FReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396330)

Комментарий исходника

```
Parallelized version of the public pre-apply and apply functions
These functions are private because they must only be called by ApplyConstraintsParallelTasks.
```

<a id="sym-1404860"></a>

## Chaos::Private::FPBDConstraintGroupSolver::PreApplyVelocityConstraintsParallelTasks

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 233 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::PreApplyVelocityConstraintsParallelTasks(const FReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396336)

<a id="sym-1404861"></a>

## Chaos::Private::FPBDConstraintGroupSolver::PreApplyProjectionConstraintsParallelTasks

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 234 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::PreApplyProjectionConstraintsParallelTasks(const FReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396343)

<a id="sym-1404862"></a>

## Chaos::Private::FPBDConstraintGroupSolver::ApplyPositionConstraintsParallelTasks

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 235 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::ApplyPositionConstraintsParallelTasks(const FReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396333)

<a id="sym-1404863"></a>

## Chaos::Private::FPBDConstraintGroupSolver::ApplyVelocityConstraintsParallelTasks

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 236 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::ApplyVelocityConstraintsParallelTasks(const FReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396340)

<a id="sym-1404864"></a>

## Chaos::Private::FPBDConstraintGroupSolver::ApplyProjectionConstraintsParallelTasks

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 237 · prototype

```
void Chaos::Private::FPBDConstraintGroupSolver::ApplyProjectionConstraintsParallelTasks(const FReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396347)

<a id="sym-1404865"></a>

## Chaos::Private::FPBDSceneConstraintGroupSolver::FPBDSceneConstraintGroupSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 257 · function

```
Chaos::Private::FPBDSceneConstraintGroupSolver::FPBDSceneConstraintGroupSolver(const FIterationSettings & InIterations)
```

Выполняет присваивание Iterations из InIterations. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 257–260

```
259 Записывает в Iterations значение InIterations
```

<a id="sym-1404866"></a>

## Chaos::Private::FPBDSceneConstraintGroupSolver::AddConstraintsImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/ConstraintGroupSolver.h, строка 264 · prototype

```
void Chaos::Private::FPBDSceneConstraintGroupSolver::AddConstraintsImpl()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396351)

Комментарий исходника

```
The Scene Group Solver adds all constraints from all containers
```

<a id="sym-1404867"></a>

## Chaos::FIndexedConstraintHandle::FIndexedConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 19 · function

```
Chaos::FIndexedConstraintHandle::FIndexedConstraintHandle()
```

AST · строки 19–23

```
20 Инициализирует — : FConstraintHandle() , ConstraintIndex(INDEX_NONE)
22 Пустое тело функции.
```

<a id="sym-1404868"></a>

## Chaos::FIndexedConstraintHandle::FIndexedConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 25 · function

```
Chaos::FIndexedConstraintHandle::FIndexedConstraintHandle(FPBDConstraintContainer * InContainer,int32 InConstraintIndex)
```

AST · строки 25–29

```
26 Инициализирует — : FConstraintHandle(InContainer) , ConstraintIndex(InConstraintIndex)
28 Пустое тело функции.
```

<a id="sym-1404869"></a>

## Chaos::FIndexedConstraintHandle::~FIndexedConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 31 · prototype

```
Chaos::FIndexedConstraintHandle::~FIndexedConstraintHandle()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1404870"></a>

## Chaos::FIndexedConstraintHandle::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 33 · function

```
bool Chaos::FIndexedConstraintHandle::IsValid() const
```

AST · строки 33–36

```
35 Возвращает (ConstraintIndex != INDEX_NONE) && FConstraintHandle::IsValid()
```

<a id="sym-1404871"></a>

## Chaos::FIndexedConstraintHandle::GetConstraintIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 38 · function

```
int32 Chaos::FIndexedConstraintHandle::GetConstraintIndex() const
```

AST · строки 38–41

```
40 Возвращает ConstraintIndex
```

<a id="sym-1404872"></a>

## Chaos::FIndexedConstraintHandle::SetConstraintIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 43 · function

```
void Chaos::FIndexedConstraintHandle::SetConstraintIndex(const int32 InConstraintIndex)
```

Выполняет присваивание ConstraintIndex из InConstraintIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в ConstraintIndex значение InConstraintIndex
```

<a id="sym-1404873"></a>

## Chaos::FIndexedConstraintHandle::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 48 · function

```
const FConstraintHandleTypeID & Chaos::FIndexedConstraintHandle::StaticType()
```

Границы Ctags · строки 48–52

```
50 Объявляет — static FConstraintHandleTypeID STypeID(TEXT("FIndexedConstraintHandle"), &FConstraintHandle::StaticType());
51 Возвращает STypeID
```

<a id="sym-1404874"></a>

## Chaos::TIndexedContainerConstraintHandle::TIndexedContainerConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 72 · function

```
Chaos::TIndexedContainerConstraintHandle::TIndexedContainerConstraintHandle()
```

AST · строки 72–75

```
73 Инициализирует — : FIndexedConstraintHandle()
74 Пустое тело функции.
```

<a id="sym-1404875"></a>

## Chaos::TIndexedContainerConstraintHandle::TIndexedContainerConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 77 · function

```
Chaos::TIndexedContainerConstraintHandle::TIndexedContainerConstraintHandle(FConstraintContainer * InConstraintContainer,int32 InConstraintIndex)
```

AST · строки 77–80

```
78 Инициализирует — : FIndexedConstraintHandle(InConstraintContainer, InConstraintIndex)
79 Пустое тело функции.
```

<a id="sym-1404876"></a>

## Chaos::TIndexedContainerConstraintHandle::SetEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 82 · function

```
void Chaos::TIndexedContainerConstraintHandle::SetEnabled(bool bInEnabled)
```

AST · строки 82–88

```
84 Если (ConcreteContainer() != nullptr)
86   Вызывает ConcreteContainer()->SetConstraintEnabled(ConstraintIndex, bInEnabled)
```

<a id="sym-1404877"></a>

## Chaos::TIndexedContainerConstraintHandle::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 90 · function

```
bool Chaos::TIndexedContainerConstraintHandle::IsEnabled() const
```

AST · строки 90–97

```
92 Если (ConcreteContainer() != nullptr)
94   Возвращает ConcreteContainer()->IsConstraintEnabled(ConstraintIndex)
96 Возвращает false
```

<a id="sym-1404878"></a>

## Chaos::TIndexedContainerConstraintHandle::RemoveConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 100 · function

```
void Chaos::TIndexedContainerConstraintHandle::RemoveConstraint()
```

AST · строки 100–103

```
102 Вызывает ConcreteContainer()->RemoveConstraint(ConstraintIndex)
```

<a id="sym-1404879"></a>

## Chaos::TIndexedContainerConstraintHandle::ConcreteContainer

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 106 · function

```
FConstraintContainer * Chaos::TIndexedContainerConstraintHandle::ConcreteContainer()
```

AST · строки 106–109

```
108 Возвращает static_cast<FConstraintContainer*>(ConstraintContainer)
```

<a id="sym-1404880"></a>

## Chaos::TIndexedContainerConstraintHandle::ConcreteContainer

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 111 · function

```
const FConstraintContainer * Chaos::TIndexedContainerConstraintHandle::ConcreteContainer() const
```

AST · строки 111–114

```
113 Возвращает static_cast<const FConstraintContainer*>(ConstraintContainer)
```

<a id="sym-1404881"></a>

## Chaos::TIndexedConstraintContainerSolver::TIndexedConstraintContainerSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 132 · function

```
Chaos::TIndexedConstraintContainerSolver::TIndexedConstraintContainerSolver(FConstraintContainerType & InConstraintContainer,const int32 InPriority)
```

AST · строки 132–136

```
133 Инициализирует — : FConstraintContainerSolver(InPriority) , ConstraintContainer(InConstraintContainer)
135 Пустое тело функции.
```

<a id="sym-1404882"></a>

## Chaos::TIndexedConstraintContainerSolver::GetNumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 138 · function

```
int32 Chaos::TIndexedConstraintContainerSolver::GetNumConstraints() const
```

Возвращает результат ConstraintIndices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает ConstraintIndices.Num()
```

<a id="sym-1404883"></a>

## Chaos::TIndexedConstraintContainerSolver::AddConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 143 · function

```
void Chaos::TIndexedConstraintContainerSolver::AddConstraints()
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 143–147

```
146 Вызывает ensure(false)
```

<a id="sym-1404884"></a>

## Chaos::TIndexedConstraintContainerSolver::AddConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 149 · function

```
void Chaos::TIndexedConstraintContainerSolver::AddConstraints(const TArrayView<Private::FPBDIslandConstraint * > & IslandConstraints)
```

AST · строки 149–166

```
151 Перебор — for (const Private::FPBDIslandConstraint* IslandConstraint : IslandConstraints)
154   Если (!IslandConstraint->IsSleeping())
156     Объявляет — FConstraintHandle* Constraint = IslandConstraint->GetConstraint();
159     Объявляет — const FIndexedConstraintHandle* IndexedConstraintHandle = Constraint->AsUnsafe<FIndexedConstraintHandle>();
161     Объявляет — int32 ConstraintIndex = IndexedConstraintHandle->GetConstraintIndex();
163     Вызывает ConstraintIndices.Add(ConstraintIndex)
```

<a id="sym-1404885"></a>

## Chaos::TIndexedConstraintContainerSolver::AddBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 168 · function

```
void Chaos::TIndexedConstraintContainerSolver::AddBodies(FSolverBodyContainer & SolverBodyContainer)
```

Передаёт управление ConstraintContainer.AddBodies с аргументами ConstraintIndices, SolverBodyContainer. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает ConstraintContainer.AddBodies(ConstraintIndices, SolverBodyContainer)
```

<a id="sym-1404886"></a>

## Chaos::TIndexedConstraintContainerSolver::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 173 · function

```
void Chaos::TIndexedConstraintContainerSolver::GatherInput(const FReal Dt)
```

Передаёт управление ConstraintContainer.GatherInput с аргументами ConstraintIndices, Dt. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает ConstraintContainer.GatherInput(ConstraintIndices, Dt)
```

<a id="sym-1404887"></a>

## Chaos::TIndexedConstraintContainerSolver::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 178 · function

```
void Chaos::TIndexedConstraintContainerSolver::GatherInput(const FReal Dt,const int32 BeginIndex,const int32 EndIndex)
```

AST · строки 178–189

```
180 Вызывает check(BeginIndex >= 0)
181 Вызывает check(EndIndex <= GetNumConstraints())
183 Объявляет — const int32 RangeSize = EndIndex - BeginIndex;
184 Если (RangeSize > 0)
186   Объявляет — TArrayView<int32> RangeIndices = MakeArrayView(&ConstraintIndices[BeginIndex], RangeSize);
187   Вызывает ConstraintContainer.GatherInput(RangeIndices, Dt)
```

<a id="sym-1404888"></a>

## Chaos::TIndexedConstraintContainerSolver::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 191 · function

```
void Chaos::TIndexedConstraintContainerSolver::ScatterOutput(const FReal Dt)
```

Передаёт управление ConstraintContainer.ScatterOutput с аргументами ConstraintIndices, Dt. Сам вызов записан как отдельная инструкция.

AST · строки 191–194

```
193 Вызывает ConstraintContainer.ScatterOutput(ConstraintIndices, Dt)
```

<a id="sym-1404889"></a>

## Chaos::TIndexedConstraintContainerSolver::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 196 · function

```
void Chaos::TIndexedConstraintContainerSolver::ScatterOutput(const FReal Dt,const int32 BeginIndex,const int32 EndIndex)
```

AST · строки 196–207

```
198 Вызывает check(BeginIndex >= 0)
199 Вызывает check(EndIndex <= GetNumConstraints())
201 Объявляет — const int32 RangeSize = EndIndex - BeginIndex;
202 Если (RangeSize > 0)
204   Объявляет — TArrayView<int32> RangeIndices = MakeArrayView(&ConstraintIndices[BeginIndex], RangeSize);
205   Вызывает ConstraintContainer.ScatterOutput(RangeIndices, Dt)
```

<a id="sym-1404890"></a>

## Chaos::TIndexedConstraintContainerSolver::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 209 · function

```
void Chaos::TIndexedConstraintContainerSolver::ApplyPositionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

Передаёт управление ConstraintContainer.ApplyPositionConstraints с аргументами ConstraintIndices, Dt, It, NumIts. Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает ConstraintContainer.ApplyPositionConstraints(ConstraintIndices, Dt, It, NumIts)
```

<a id="sym-1404891"></a>

## Chaos::TIndexedConstraintContainerSolver::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 214 · function

```
void Chaos::TIndexedConstraintContainerSolver::ApplyPositionConstraints(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex)
```

AST · строки 214–225

```
216 Вызывает check(BeginIndex >= 0)
217 Вызывает check(EndIndex <= GetNumConstraints())
219 Объявляет — const int32 RangeSize = EndIndex - BeginIndex;
220 Если (RangeSize > 0)
222   Объявляет — TArrayView<int32> RangeIndices = MakeArrayView(&ConstraintIndices[BeginIndex], RangeSize);
223   Вызывает ConstraintContainer.ApplyPositionConstraints(RangeIndices, Dt, It, NumIts)
```

<a id="sym-1404892"></a>

## Chaos::TIndexedConstraintContainerSolver::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 227 · function

```
void Chaos::TIndexedConstraintContainerSolver::ApplyVelocityConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

Передаёт управление ConstraintContainer.ApplyVelocityConstraints с аргументами ConstraintIndices, Dt, It, NumIts. Сам вызов записан как отдельная инструкция.

AST · строки 227–230

```
229 Вызывает ConstraintContainer.ApplyVelocityConstraints(ConstraintIndices, Dt, It, NumIts)
```

<a id="sym-1404893"></a>

## Chaos::TIndexedConstraintContainerSolver::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 232 · function

```
void Chaos::TIndexedConstraintContainerSolver::ApplyVelocityConstraints(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex)
```

AST · строки 232–243

```
234 Вызывает check(BeginIndex >= 0)
235 Вызывает check(EndIndex <= GetNumConstraints())
237 Объявляет — const int32 RangeSize = EndIndex - BeginIndex;
238 Если (RangeSize > 0)
240   Объявляет — TArrayView<int32> RangeIndices = MakeArrayView(&ConstraintIndices[BeginIndex], RangeSize);
241   Вызывает ConstraintContainer.ApplyVelocityConstraints(RangeIndices, Dt, It, NumIts)
```

<a id="sym-1404894"></a>

## Chaos::TIndexedConstraintContainerSolver::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 245 · function

```
void Chaos::TIndexedConstraintContainerSolver::ApplyProjectionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

Передаёт управление ConstraintContainer.ApplyProjectionConstraints с аргументами ConstraintIndices, Dt, It, NumIts. Сам вызов записан как отдельная инструкция.

AST · строки 245–248

```
247 Вызывает ConstraintContainer.ApplyProjectionConstraints(ConstraintIndices, Dt, It, NumIts)
```

<a id="sym-1404895"></a>

## Chaos::TIndexedConstraintContainerSolver::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 250 · function

```
void Chaos::TIndexedConstraintContainerSolver::ApplyProjectionConstraints(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex)
```

AST · строки 250–261

```
252 Вызывает check(BeginIndex >= 0)
253 Вызывает check(EndIndex <= GetNumConstraints())
255 Объявляет — const int32 RangeSize = EndIndex - BeginIndex;
256 Если (RangeSize > 0)
258   Объявляет — TArrayView<int32> RangeIndices = MakeArrayView(&ConstraintIndices[BeginIndex], RangeSize);
259   Вызывает ConstraintContainer.ApplyProjectionConstraints(RangeIndices, Dt, It, NumIts)
```

<a id="sym-1404896"></a>

## Chaos::TIndexedConstraintContainerSolver::ResetImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 264 · function

```
void Chaos::TIndexedConstraintContainerSolver::ResetImpl(const int32 MaxConstraints)
```

Передаёт управление ConstraintIndices.Reset с аргументами MaxConstraints. Сам вызов записан как отдельная инструкция.

AST · строки 264–267

```
266 Вызывает ConstraintIndices.Reset(MaxConstraints)
```

<a id="sym-1404897"></a>

## Chaos::TIndexedConstraintContainerSolver::SupportsPartitioning

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 269 · function

```
bool Chaos::TIndexedConstraintContainerSolver::SupportsPartitioning() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 269–269

```
269 Возвращает true
```

<a id="sym-1404898"></a>

## Chaos::TIndexedConstraintContainerSolver::SortConstraintsByPartitionIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 271 · function

```
bool Chaos::TIndexedConstraintContainerSolver::SortConstraintsByPartitionIndex(const TArray<int32> & PartitionIndices,const TArray<int32> & PrefixSum)
```

AST · строки 271–275

```
273 Вызывает Private::SortArrayByPartitionIndex(ConstraintIndices, PartitionIndices, PrefixSum)
274 Возвращает true
```

<a id="sym-1404899"></a>

## Chaos::TIndexedConstraintContainerSolver::GetAllConstrainedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 277 · function

```
void Chaos::TIndexedConstraintContainerSolver::GetAllConstrainedParticles(TArray<const FGeometryParticleHandle * > & ParticleHandles) const
```

AST · строки 277–289

```
279 Вызывает ParticleHandles.Reset()
280 Вызывает ParticleHandles.Reserve(ConstraintIndices.Num() * 2)
282 Перебор — for (int32 Index : ConstraintIndices)
284   Объявляет — const FConstraintHandle* Constraint = ConstraintContainer.GetConstraintHandles()[Index];
285   Объявляет — const FParticlePair& Pair = Constraint->GetConstrainedParticles();
286   Вызывает ParticleHandles.Add(Pair[0])
287   Вызывает ParticleHandles.Add(Pair[1])
```

<a id="sym-1404900"></a>

## Chaos::FPBDIndexedConstraintContainer::FPBDIndexedConstraintContainer

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 302 · function

```
Chaos::FPBDIndexedConstraintContainer::FPBDIndexedConstraintContainer(FConstraintHandleTypeID InType)
```

AST · строки 302–305

```
303 Инициализирует — : FPBDConstraintContainer(InType)
304 Пустое тело функции.
```

<a id="sym-1404901"></a>

## Chaos::FPBDIndexedConstraintContainer::SetConstraintEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 307 · function

```
void Chaos::FPBDIndexedConstraintContainer::SetConstraintEnabled(int32 ConstraintIndex,bool bEnabled)
```

AST · строки 307–307

```
307 Пустое тело функции.
```

<a id="sym-1404902"></a>

## Chaos::FPBDIndexedConstraintContainer::IsConstraintEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 308 · function

```
bool Chaos::FPBDIndexedConstraintContainer::IsConstraintEnabled(int32 ConstraintIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 308–308

```
308 Возвращает true
```

<a id="sym-1404903"></a>

## Chaos::FPBDIndexedConstraintContainer::GetConstraintIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 312 · function

```
int32 Chaos::FPBDIndexedConstraintContainer::GetConstraintIndex(const FIndexedConstraintHandle * ConstraintHandle) const
```

Возвращает результат ConstraintHandle->GetConstraintIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–315

```
314 Возвращает ConstraintHandle->GetConstraintIndex()
```

<a id="sym-1404904"></a>

## Chaos::FPBDIndexedConstraintContainer::SetConstraintIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 317 · function

```
void Chaos::FPBDIndexedConstraintContainer::SetConstraintIndex(FIndexedConstraintHandle * ConstraintHandle,int32 ConstraintIndex) const
```

Выполняет присваивание ConstraintHandle->ConstraintIndex из ConstraintIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 317–320

```
319 Записывает в ConstraintHandle->ConstraintIndex значение ConstraintIndex
```

<a id="sym-1404905"></a>

## Chaos::TPBDIndexedConstraintContainer::TPBDIndexedConstraintContainer

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 329 · function

```
Chaos::TPBDIndexedConstraintContainer::TPBDIndexedConstraintContainer(FConstraintHandleTypeID InType)
```

AST · строки 329–332

```
330 Инициализирует — : FPBDIndexedConstraintContainer(InType)
331 Пустое тело функции.
```

<a id="sym-1404906"></a>

## Chaos::TPBDIndexedConstraintContainer::CreateSceneSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 335 · function

```
TUniquePtr<FConstraintContainerSolver> Chaos::TPBDIndexedConstraintContainer::CreateSceneSolver(const int32 Priority)
```

AST · строки 335–338

```
337 Возвращает MakeUnique<TSimpleConstraintContainerSolver<FConstaintContainerType>>(static_cast<FConstaintContainerType&>(*this), Priority)
```

<a id="sym-1404907"></a>

## Chaos::TPBDIndexedConstraintContainer::CreateGroupSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IndexedConstraintContainer.h, строка 341 · function

```
TUniquePtr<FConstraintContainerSolver> Chaos::TPBDIndexedConstraintContainer::CreateGroupSolver(const int32 Priority)
```

AST · строки 341–344

```
343 Возвращает MakeUnique<TIndexedConstraintContainerSolver<FConstaintContainerType>>(static_cast<FConstaintContainerType&>(*this), Priority)
```

<a id="sym-1404908"></a>

## Chaos::Private::TIterationSettings::MakeEmpty

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IterationSettings.h, строка 30 · function

```
TIterationSettings<FIndexType> Chaos::Private::TIterationSettings::MakeEmpty()
```

AST · строки 30–33

```
32 Возвращает TIterationSettings<FIndexType>(InvalidIterations, InvalidIterations, InvalidIterations)
```

<a id="sym-1404909"></a>

## Chaos::Private::TIterationSettings::Merge

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IterationSettings.h, строка 37 · function

```
TIterationSettings<FIndexType> Chaos::Private::TIterationSettings::Merge(const TIterationSettings<FIndexType> & L,const TIterationSettings<TOtherIndex> & R)
```

AST · строки 37–44

```
39 Возвращает TIterationSettings<FIndexType>( FMath::Max((int32)L.NumPositionIterations, (int32)R.NumPositionIterations), FMath::Max((int32)L.NumVelocityIterations, (int32)R.NumVelocityIterations), FMath::Max((int32)L.NumProjectionIterations, (int32)R.NumProjectionIterations) )
```

<a id="sym-1404910"></a>

## Chaos::Private::TIterationSettings::TIterationSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IterationSettings.h, строка 46 · function

```
Chaos::Private::TIterationSettings::TIterationSettings()
```

AST · строки 46–51

```
47 Инициализирует — : NumPositionIterations(InvalidIterations) , NumVelocityIterations(InvalidIterations) , NumProjectionIterations(InvalidIterations)
50 Пустое тело функции.
```

<a id="sym-1404911"></a>

## Chaos::Private::TIterationSettings::TIterationSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IterationSettings.h, строка 53 · function

```
Chaos::Private::TIterationSettings::TIterationSettings(const int32 InNumPositionIterations,const int32 InNumVelocityIterations,const int32 InNumProjectionInterations)
```

AST · строки 53–58

```
55 Вызывает SetNumPositionIterations(InNumPositionIterations)
56 Вызывает SetNumVelocityIterations(InNumVelocityIterations)
57 Вызывает SetNumProjectionIterations(InNumProjectionInterations)
```

<a id="sym-1404912"></a>

## Chaos::Private::TIterationSettings::GetNumPositionIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IterationSettings.h, строка 60 · function

```
int32 Chaos::Private::TIterationSettings::GetNumPositionIterations() const
```

AST · строки 60–60

```
60 Возвращает NumPositionIterations
```

<a id="sym-1404913"></a>

## Chaos::Private::TIterationSettings::GetNumVelocityIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IterationSettings.h, строка 61 · function

```
int32 Chaos::Private::TIterationSettings::GetNumVelocityIterations() const
```

AST · строки 61–61

```
61 Возвращает NumVelocityIterations
```

<a id="sym-1404914"></a>

## Chaos::Private::TIterationSettings::GetNumProjectionIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IterationSettings.h, строка 62 · function

```
int32 Chaos::Private::TIterationSettings::GetNumProjectionIterations() const
```

AST · строки 62–62

```
62 Возвращает NumProjectionIterations
```

<a id="sym-1404915"></a>

## Chaos::Private::TIterationSettings::SetNumPositionIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IterationSettings.h, строка 64 · function

```
void Chaos::Private::TIterationSettings::SetNumPositionIterations(const int32 InNum)
```

AST · строки 64–64

```
64 Записывает в NumPositionIterations значение FIndexType(FMath::Clamp(InNum, InvalidIterations, MaxIterations))
```

<a id="sym-1404916"></a>

## Chaos::Private::TIterationSettings::SetNumVelocityIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IterationSettings.h, строка 65 · function

```
void Chaos::Private::TIterationSettings::SetNumVelocityIterations(const int32 InNum)
```

AST · строки 65–65

```
65 Записывает в NumVelocityIterations значение FIndexType(FMath::Clamp(InNum, InvalidIterations, MaxIterations))
```

<a id="sym-1404917"></a>

## Chaos::Private::TIterationSettings::SetNumProjectionIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IterationSettings.h, строка 66 · function

```
void Chaos::Private::TIterationSettings::SetNumProjectionIterations(const int32 InNum)
```

AST · строки 66–66

```
66 Записывает в NumProjectionIterations значение FIndexType(FMath::Clamp(InNum, InvalidIterations, MaxIterations))
```

<a id="sym-1404918"></a>

## Chaos::Private::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IterationSettings.h, строка 68 · function

```
bool Chaos::Private::operator ==(const TIterationSettings & L,const TIterationSettings & R)
```

AST · строки 68–71

```
70 Возвращает (L.NumPositionIterations == R.NumPositionIterations) && (L.NumVelocityIterations == R.NumVelocityIterations) && (L.NumProjectionIterations == R.NumProjectionIterations)
```

<a id="sym-1404919"></a>

## Chaos::Private::operator !=

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/IterationSettings.h, строка 73 · function

```
bool Chaos::Private::operator !=(const TIterationSettings & L,const TIterationSettings & R)
```

AST · строки 73–76

```
75 Возвращает !(L == R)
```

<a id="sym-1404920"></a>

## Chaos::FPBDMinEvolution::FPBDMinEvolution

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 37 · prototype

```
Chaos::FPBDMinEvolution::FPBDMinEvolution(FRigidParticleSOAs & InParticles,TArrayCollectionArray<FVec3> & InPrevX,TArrayCollectionArray<FRotation3> & InPrevR,FCollisionDetector & InCollisionDetector)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396354)

<a id="sym-1404921"></a>

## Chaos::FPBDMinEvolution::~FPBDMinEvolution

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 38 · prototype

```
Chaos::FPBDMinEvolution::~FPBDMinEvolution()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396355)

<a id="sym-1404922"></a>

## Chaos::FPBDMinEvolution::AddConstraintContainer

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 40 · prototype

```
void Chaos::FPBDMinEvolution::AddConstraintContainer(FPBDConstraintContainer & InContainer,const int32 Priority=0)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396356)

<a id="sym-1404923"></a>

## Chaos::FPBDMinEvolution::SetConstraintContainerPriority

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 41 · prototype

```
void Chaos::FPBDMinEvolution::SetConstraintContainerPriority(const int32 ContainerId,const int32 Priority)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396357)

<a id="sym-1404924"></a>

## Chaos::FPBDMinEvolution::Advance

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 43 · prototype

```
void Chaos::FPBDMinEvolution::Advance(const FReal StepDt,const int32 NumSteps,const FReal RewindDt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396358)

<a id="sym-1404925"></a>

## Chaos::FPBDMinEvolution::AdvanceOneTimeStep

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 44 · prototype

```
void Chaos::FPBDMinEvolution::AdvanceOneTimeStep(const FReal Dt,const FReal StepFraction)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396359)

<a id="sym-1404926"></a>

## Chaos::FPBDMinEvolution::SetNumPositionIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 46 · function

```
void Chaos::FPBDMinEvolution::SetNumPositionIterations(const int32 NumIts)
```

AST · строки 46–51

```
48 Объявляет — Private::FIterationSettings Iterations = ConstraintSolver.GetIterationSettings();
49 Вызывает Iterations.SetNumPositionIterations(NumIts)
50 Вызывает ConstraintSolver.SetIterationSettings(Iterations)
```

<a id="sym-1404927"></a>

## Chaos::FPBDMinEvolution::SetNumVelocityIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 53 · function

```
void Chaos::FPBDMinEvolution::SetNumVelocityIterations(const int32 NumIts)
```

AST · строки 53–58

```
55 Объявляет — Private::FIterationSettings Iterations = ConstraintSolver.GetIterationSettings();
56 Вызывает Iterations.SetNumVelocityIterations(NumIts)
57 Вызывает ConstraintSolver.SetIterationSettings(Iterations)
```

<a id="sym-1404928"></a>

## Chaos::FPBDMinEvolution::SetNumProjectionIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 60 · function

```
void Chaos::FPBDMinEvolution::SetNumProjectionIterations(const int32 NumIts)
```

AST · строки 60–65

```
62 Объявляет — Private::FIterationSettings Iterations = ConstraintSolver.GetIterationSettings();
63 Вызывает Iterations.SetNumProjectionIterations(NumIts)
64 Вызывает ConstraintSolver.SetIterationSettings(Iterations)
```

<a id="sym-1404929"></a>

## Chaos::FPBDMinEvolution::SetGravity

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 67 · function

```
void Chaos::FPBDMinEvolution::SetGravity(const FVec3 & G)
```

Выполняет присваивание Gravity из G. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–70

```
69 Записывает в Gravity значение G
```

<a id="sym-1404930"></a>

## Chaos::FPBDMinEvolution::SetRewindVelocities

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 72 · function

```
void Chaos::FPBDMinEvolution::SetRewindVelocities(bool InRewindVelocities)
```

Выполняет присваивание bRewindVelocities из InRewindVelocities. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–75

```
74 Записывает в bRewindVelocities значение InRewindVelocities
```

<a id="sym-1404931"></a>

## Chaos::FPBDMinEvolution::SetSimulationSpace

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 77 · function

```
void Chaos::FPBDMinEvolution::SetSimulationSpace(const FSimulationSpace & InSimulationSpace)
```

Выполняет присваивание SimulationSpace из InSimulationSpace. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–80

```
79 Записывает в SimulationSpace значение InSimulationSpace
```

<a id="sym-1404932"></a>

## Chaos::FPBDMinEvolution::GetSimulationSpaceSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 82 · function

```
FSimulationSpaceSettings & Chaos::FPBDMinEvolution::GetSimulationSpaceSettings()
```

Границы Ctags · строки 82–85

```
84 Возвращает SimulationSpaceSettings
```

<a id="sym-1404933"></a>

## Chaos::FPBDMinEvolution::GetSimulationSpaceSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 87 · function

```
const FSimulationSpaceSettings & Chaos::FPBDMinEvolution::GetSimulationSpaceSettings() const
```

Границы Ctags · строки 87–90

```
89 Возвращает SimulationSpaceSettings
```

<a id="sym-1404934"></a>

## Chaos::FPBDMinEvolution::SetSimulationSpaceSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 92 · function

```
void Chaos::FPBDMinEvolution::SetSimulationSpaceSettings(const FSimulationSpaceSettings & InSimulationSpaceSettings)
```

Выполняет присваивание SimulationSpaceSettings из InSimulationSpaceSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–95

```
94 Записывает в SimulationSpaceSettings значение InSimulationSpaceSettings
```

<a id="sym-1404935"></a>

## Chaos::FPBDMinEvolution::FPBDMinEvolution

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 99 · function

```
Chaos::FPBDMinEvolution::FPBDMinEvolution(FRigidParticleSOAs & InParticles,TArrayCollectionArray<FVec3> & InPrevX,TArrayCollectionArray<FRotation3> & InPrevR,FCollisionDetector & InCollisionDetector,const FReal InBoundsExtension)
```

AST · строки 99–102

```
100 Инициализирует — : FPBDMinEvolution(InParticles, InPrevX, InPrevR, InCollisionDetector)
101 Пустое тело функции.
```

<a id="sym-1404936"></a>

## Chaos::FPBDMinEvolution::SetBoudsExtension

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 105 · function

```
void Chaos::FPBDMinEvolution::SetBoudsExtension(const FReal Unused)
```

AST · строки 105–107

```
106 Пустое тело функции.
```

<a id="sym-1404937"></a>

## Chaos::FPBDMinEvolution::PrepareTick

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 110 · prototype

```
void Chaos::FPBDMinEvolution::PrepareTick()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396360)

<a id="sym-1404938"></a>

## Chaos::FPBDMinEvolution::UnprepareTick

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 111 · prototype

```
void Chaos::FPBDMinEvolution::UnprepareTick()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396361)

<a id="sym-1404939"></a>

## Chaos::FPBDMinEvolution::Rewind

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 112 · prototype

```
void Chaos::FPBDMinEvolution::Rewind(FReal Dt,FReal RewindDt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396362)

<a id="sym-1404940"></a>

## Chaos::FPBDMinEvolution::Integrate

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 113 · prototype

```
void Chaos::FPBDMinEvolution::Integrate(FReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396363)

<a id="sym-1404941"></a>

## Chaos::FPBDMinEvolution::ApplyKinematicTargets

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 114 · prototype

```
void Chaos::FPBDMinEvolution::ApplyKinematicTargets(FReal Dt,FReal StepFraction)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396364)

<a id="sym-1404942"></a>

## Chaos::FPBDMinEvolution::DetectCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 115 · prototype

```
void Chaos::FPBDMinEvolution::DetectCollisions(FReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396367)

<a id="sym-1404943"></a>

## Chaos::FPBDMinEvolution::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 116 · prototype

```
void Chaos::FPBDMinEvolution::GatherInput(FReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396368)

<a id="sym-1404944"></a>

## Chaos::FPBDMinEvolution::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 117 · prototype

```
void Chaos::FPBDMinEvolution::ScatterOutput(FReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396369)

<a id="sym-1404945"></a>

## Chaos::FPBDMinEvolution::ApplyConstraintsPhase1

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 118 · prototype

```
void Chaos::FPBDMinEvolution::ApplyConstraintsPhase1(FReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396370)

<a id="sym-1404946"></a>

## Chaos::FPBDMinEvolution::ApplyConstraintsPhase2

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 119 · prototype

```
void Chaos::FPBDMinEvolution::ApplyConstraintsPhase2(FReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396371)

<a id="sym-1404947"></a>

## Chaos::FPBDMinEvolution::ApplyConstraintsPhase3

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/PBDMinEvolution.h, строка 120 · prototype

```
void Chaos::FPBDMinEvolution::ApplyConstraintsPhase3(FReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396372)

<a id="sym-1404948"></a>

## Chaos::FSimulationSpace::FSimulationSpace

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SimulationSpace.h, строка 17 · function

```
Chaos::FSimulationSpace::FSimulationSpace()
```

AST · строки 17–23

```
18 Инициализирует — : LinearAcceleration(0) , AngularAcceleration(0) , LinearVelocity(0) , AngularVelocity(0)
22 Пустое тело функции.
```

<a id="sym-1404949"></a>

## Chaos::FSimulationSpaceSettings::FSimulationSpaceSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SimulationSpace.h, строка 47 · function

```
Chaos::FSimulationSpaceSettings::FSimulationSpaceSettings()
```

AST · строки 47–60

```
48 Инициализирует — : MasterAlpha(0) , Alpha(0) , bEnabled(false) , LinearAccelerationAlpha(1) , CoriolisAlpha(1) , CentrifugalAlpha(1) , EulerAlpha(1) , AngularAccelerationAlpha(1) , LinearVelocityAlpha(1) , AngularVelocityAlpha(1) , ExternalLinearEtherDrag(FVec3(0))
59 Пустое тело функции.
```

<a id="sym-1404950"></a>

## Chaos::FSimulationSpaceSettings::FSimulationSpaceSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SimulationSpace.h, строка 63 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS Chaos::FSimulationSpaceSettings::FSimulationSpaceSettings(const FSimulationSpaceSettings &)
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1404951"></a>

## Chaos::FSimulationSpaceSettings::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SimulationSpace.h, строка 64 · prototype

```
FSimulationSpaceSettings & Chaos::FSimulationSpaceSettings::operator =(const FSimulationSpaceSettings &)
```

Явное объявление · строки 64–64

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1404952"></a>

## ChaosSolverCheckNaN

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 19 · function

```
void ChaosSolverCheckNaN(const Chaos::FRealSingle & V)
```

AST · строки 19–19

```
19 Вызывает ensure(!FMath::IsNaN(V))
```

<a id="sym-1404953"></a>

## ChaosSolverCheckNaN

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 20 · function

```
void ChaosSolverCheckNaN(const Chaos::TVec3<Chaos::FRealSingle> & V)
```

AST · строки 20–20

```
20 Вызывает ensure(!V.ContainsNaN())
```

<a id="sym-1404954"></a>

## ChaosSolverCheckNaN

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 21 · function

```
void ChaosSolverCheckNaN(const Chaos::TRotation3<Chaos::FRealSingle> & V)
```

AST · строки 21–21

```
21 Вызывает ensure(!V.ContainsNaN())
```

<a id="sym-1404955"></a>

## ChaosSolverCheckNaN

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 23 · function

```
void ChaosSolverCheckNaN(const Chaos::FRealDouble & V)
```

AST · строки 23–23

```
23 Вызывает ensure(!FMath::IsNaN(V))
```

<a id="sym-1404956"></a>

## ChaosSolverCheckNaN

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 24 · function

```
void ChaosSolverCheckNaN(const Chaos::TVec3<Chaos::FRealDouble> & V)
```

AST · строки 24–24

```
24 Вызывает ensure(!V.ContainsNaN())
```

<a id="sym-1404957"></a>

## ChaosSolverCheckNaN

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 25 · function

```
void ChaosSolverCheckNaN(const Chaos::TRotation3<Chaos::FRealDouble> & V)
```

AST · строки 25–25

```
25 Вызывает ensure(!V.ContainsNaN())
```

<a id="sym-1404958"></a>

## Chaos::SolverQuaternionNormalizeApprox

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 76 · prototype

```
void Chaos::SolverQuaternionNormalizeApprox(FRotation3 & InOutQ)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396374)

Комментарий исходника

```
@brief An approximate quaternion normalize for use in the solver

@note we need to correctly normalize the final quaternion before pushing it back to the
particle otherwise some tolerance checks elsewhere will fail (Integrate)

This avoids the sqrt which is a massively dominating cost especially with doubles
when we do not have a fast reciproical sqrt (AVX2)

This uses the first order Pade approximation instead of a Taylor expansion
to get more accurate results for small quaternion deltas (i.e., where
Q.SizeSquared() is already near 1). 

Q.Normalized ~= Q * (2 / (1 + Q.SizeSquared)))

In practice we can use this for almost any delta generated in collision detection
but we have an accurate fallback just in case. The fallback adds a branch but this 
does not seem to cost much.
```

<a id="sym-1404959"></a>

## Chaos::SolverQuaternionApplyAngularDeltaApprox

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 78 · prototype

```
FRotation3 Chaos::SolverQuaternionApplyAngularDeltaApprox(const FRotation3 & InQ0,const FVec3 & InDR)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396375)

<a id="sym-1404960"></a>

## Chaos::FSolverBody::ZeroMassThreshold

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 101 · function

```
FSolverReal Chaos::FSolverBody::ZeroMassThreshold()
```

AST · строки 101–101

```
101 Возвращает std::numeric_limits<FSolverReal>::min()
```

<a id="sym-1404961"></a>

## Chaos::FSolverBody::MakeInitialized

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 108 · function

```
FSolverBody Chaos::FSolverBody::MakeInitialized()
```

AST · строки 108–113

```
110 Объявляет — FSolverBody SolverBody;
111 Вызывает SolverBody.State.Init()
112 Возвращает SolverBody
```

<a id="sym-1404962"></a>

## Chaos::FSolverBody::MakeUninitialized

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 118 · function

```
FSolverBody Chaos::FSolverBody::MakeUninitialized()
```

Возвращает результат FSolverBody без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает FSolverBody()
```

<a id="sym-1404963"></a>

## Chaos::FSolverBody::FSolverBody

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 126 · function

```
Chaos::FSolverBody::FSolverBody()
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-1404964"></a>

## Chaos::FSolverBody::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 131 · function

```
void Chaos::FSolverBody::Reset()
```

AST · строки 131–137

```
133 Записывает в State.DP значение FSolverVec3(0)
134 Записывает в State.DQ значение FSolverVec3(0)
135 Записывает в State.CP значение FSolverVec3(0)
136 Записывает в State.CQ значение FSolverVec3(0)
```

<a id="sym-1404965"></a>

## Chaos::FSolverBody::SetImplicitVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 142 · function

```
void Chaos::FSolverBody::SetImplicitVelocity(FReal Dt)
```

AST · строки 142–150

```
144 Если (IsDynamic() && (Dt != FReal(0)))
146   Объявляет — const FSolverReal InvDt = FSolverReal(1) / FSolverReal(Dt);
147   Вызывает SetV(State.V + FVec3((State.DP - State.CP) * InvDt))
148   Вызывает SetW(State.W + FVec3((State.DQ - State.CQ) * InvDt))
```

<a id="sym-1404966"></a>

## Chaos::FSolverBody::InvM

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 156 · function

```
FSolverReal Chaos::FSolverBody::InvM() const
```

AST · строки 156–156

```
156 Возвращает State.InvM
```

<a id="sym-1404967"></a>

## Chaos::FSolverBody::SetInvM

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 161 · function

```
void Chaos::FSolverBody::SetInvM(FReal InInvM)
```

AST · строки 161–161

```
161 Записывает в State.InvM значение FSolverReal(InInvM)
```

<a id="sym-1404968"></a>

## Chaos::FSolverBody::InvI

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 166 · function

```
const FSolverMatrix33 & Chaos::FSolverBody::InvI() const
```

Границы Ctags · строки 166–166

```
166 Возвращает State.InvI
```

<a id="sym-1404969"></a>

## Chaos::FSolverBody::SetInvI

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 171 · function

```
void Chaos::FSolverBody::SetInvI(const FMatrix33 & InInvI)
```

AST · строки 171–171

```
171 Записывает в State.InvI значение FSolverMatrix33(InInvI)
```

<a id="sym-1404970"></a>

## Chaos::FSolverBody::InvILocal

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 176 · function

```
const FSolverVec3 & Chaos::FSolverBody::InvILocal() const
```

Границы Ctags · строки 176–176

```
176 Возвращает State.InvILocal
```

<a id="sym-1404971"></a>

## Chaos::FSolverBody::SetInvILocal

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 181 · function

```
void Chaos::FSolverBody::SetInvILocal(const FVec3 & InInvILocal)
```

AST · строки 181–185

```
183 Записывает в State.InvILocal значение FSolverVec3(InInvILocal)
184 Вызывает UpdateRotationDependentState()
```

<a id="sym-1404972"></a>

## Chaos::FSolverBody::CoMTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 190 · function

```
FRigidTransform3 Chaos::FSolverBody::CoMTransform() const
```

AST · строки 190–190

```
190 Возвращает FRigidTransform3(P(), Q())
```

<a id="sym-1404973"></a>

## Chaos::FSolverBody::X

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 195 · function

```
const FVec3 & Chaos::FSolverBody::X() const
```

Границы Ctags · строки 195–195

```
195 Возвращает State.X
```

<a id="sym-1404974"></a>

## Chaos::FSolverBody::SetX

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 196 · function

```
void Chaos::FSolverBody::SetX(const FVec3 & InX)
```

Выполняет присваивание State.X из InX. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 196–196

```
196 Записывает в State.X значение InX
```

<a id="sym-1404975"></a>

## Chaos::FSolverBody::R

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 201 · function

```
const FRotation3 & Chaos::FSolverBody::R() const
```

Границы Ctags · строки 201–201

```
201 Возвращает State.R
```

<a id="sym-1404976"></a>

## Chaos::FSolverBody::SetR

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 202 · function

```
void Chaos::FSolverBody::SetR(const FRotation3 & InR)
```

AST · строки 202–206

```
204 Вызывает ChaosSolverCheckNaN(InR)
205 Записывает в State.R значение InR
```

<a id="sym-1404977"></a>

## Chaos::FSolverBody::P

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 213 · function

```
const FVec3 & Chaos::FSolverBody::P() const
```

Границы Ctags · строки 213–213

```
213 Возвращает State.P
```

<a id="sym-1404978"></a>

## Chaos::FSolverBody::SetP

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 214 · function

```
void Chaos::FSolverBody::SetP(const FVec3 & InP)
```

Выполняет присваивание State.P из InP. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 214–214

```
214 Записывает в State.P значение InP
```

<a id="sym-1404979"></a>

## Chaos::FSolverBody::Q

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 221 · function

```
const FRotation3 & Chaos::FSolverBody::Q() const
```

Границы Ctags · строки 221–221

```
221 Возвращает State.Q
```

<a id="sym-1404980"></a>

## Chaos::FSolverBody::SetQ

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 222 · function

```
void Chaos::FSolverBody::SetQ(const FRotation3 & InQ)
```

AST · строки 222–226

```
224 Вызывает ChaosSolverCheckNaN(InQ)
225 Записывает в State.Q значение InQ
```

<a id="sym-1404981"></a>

## Chaos::FSolverBody::V

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 231 · function

```
const FSolverVec3 & Chaos::FSolverBody::V() const
```

Границы Ctags · строки 231–231

```
231 Возвращает State.V
```

<a id="sym-1404982"></a>

## Chaos::FSolverBody::SetV

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 232 · function

```
void Chaos::FSolverBody::SetV(const FVec3 & InV)
```

AST · строки 232–236

```
234 Вызывает ChaosSolverCheckNaN(InV)
235 Записывает в State.V значение FSolverVec3(InV)
```

<a id="sym-1404983"></a>

## Chaos::FSolverBody::W

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 241 · function

```
const FSolverVec3 & Chaos::FSolverBody::W() const
```

Границы Ctags · строки 241–241

```
241 Возвращает State.W
```

<a id="sym-1404984"></a>

## Chaos::FSolverBody::SetW

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 242 · function

```
void Chaos::FSolverBody::SetW(const FVec3 & InW)
```

AST · строки 242–246

```
244 Вызывает ChaosSolverCheckNaN(InW)
245 Записывает в State.W значение FSolverVec3(InW)
```

<a id="sym-1404985"></a>

## Chaos::FSolverBody::CoM

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 248 · function

```
const FVec3 & Chaos::FSolverBody::CoM() const
```

Границы Ctags · строки 248–248

```
248 Возвращает State.CoM
```

<a id="sym-1404986"></a>

## Chaos::FSolverBody::SetCoM

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 249 · function

```
void Chaos::FSolverBody::SetCoM(const FVec3 & InCoM)
```

Выполняет присваивание State.CoM из InCoM. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 249–249

```
249 Записывает в State.CoM значение InCoM
```

<a id="sym-1404987"></a>

## Chaos::FSolverBody::RoM

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 251 · function

```
const FRotation3 & Chaos::FSolverBody::RoM() const
```

Границы Ctags · строки 251–251

```
251 Возвращает State.RoM
```

<a id="sym-1404988"></a>

## Chaos::FSolverBody::SetRoM

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 252 · function

```
void Chaos::FSolverBody::SetRoM(const FRotation3 & InRoM)
```

Выполняет присваивание State.RoM из InRoM. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 252–252

```
252 Записывает в State.RoM значение InRoM
```

<a id="sym-1404989"></a>

## Chaos::FSolverBody::DP

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 257 · function

```
const FSolverVec3 & Chaos::FSolverBody::DP() const
```

Границы Ctags · строки 257–257

```
257 Возвращает State.DP
```

<a id="sym-1404990"></a>

## Chaos::FSolverBody::SetDP

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 258 · function

```
void Chaos::FSolverBody::SetDP(const FSolverVec3 & InDP)
```

Выполняет присваивание State.DP из InDP. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 258–258

```
258 Записывает в State.DP значение InDP
```

<a id="sym-1404991"></a>

## Chaos::FSolverBody::DQ

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 263 · function

```
const FSolverVec3 & Chaos::FSolverBody::DQ() const
```

Границы Ctags · строки 263–263

```
263 Возвращает State.DQ
```

<a id="sym-1404992"></a>

## Chaos::FSolverBody::SetDQ

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 264 · function

```
void Chaos::FSolverBody::SetDQ(const FSolverVec3 & InDQ)
```

Выполняет присваивание State.DQ из InDQ. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 264–264

```
264 Записывает в State.DQ значение InDQ
```

<a id="sym-1404993"></a>

## Chaos::FSolverBody::CP

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 270 · function

```
const FSolverVec3 & Chaos::FSolverBody::CP() const
```

Границы Ctags · строки 270–270

```
270 Возвращает State.CP
```

<a id="sym-1404994"></a>

## Chaos::FSolverBody::CQ

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 276 · function

```
const FSolverVec3 & Chaos::FSolverBody::CQ() const
```

Границы Ctags · строки 276–276

```
276 Возвращает State.CQ
```

<a id="sym-1404995"></a>

## Chaos::FSolverBody::CorrectedP

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 282 · function

```
FVec3 Chaos::FSolverBody::CorrectedP() const
```

AST · строки 282–282

```
282 Возвращает State.P + FVec3(State.DP)
```

<a id="sym-1404996"></a>

## Chaos::FSolverBody::CorrectedQ

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 288 · function

```
FRotation3 Chaos::FSolverBody::CorrectedQ() const
```

AST · строки 288–288

```
288 Возвращает (IsDynamic() && !State.DQ.IsZero()) ? FRotation3::IntegrateRotationWithAngularVelocity(State.Q, FVec3(State.DQ), FReal(1)) : State.Q
```

<a id="sym-1404997"></a>

## Chaos::FSolverBody::ApplyCorrections

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 295 · function

```
void Chaos::FSolverBody::ApplyCorrections()
```

AST · строки 295–303

```
297 Записывает в State.P значение CorrectedP()
298 Записывает в State.Q значение CorrectedQ()
299 Записывает в State.DP значение FSolverVec3(0)
300 Записывает в State.DQ значение FSolverVec3(0)
301 Записывает в State.CP значение FSolverVec3(0)
302 Записывает в State.CQ значение FSolverVec3(0)
```

<a id="sym-1404998"></a>

## Chaos::FSolverBody::ActorP

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 308 · function

```
FVec3 Chaos::FSolverBody::ActorP() const
```

AST · строки 308–308

```
308 Возвращает P() - FVec3(ActorQ().RotateVector(CoM()))
```

<a id="sym-1404999"></a>

## Chaos::FSolverBody::ActorQ

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 313 · function

```
FRotation3 Chaos::FSolverBody::ActorQ() const
```

AST · строки 313–313

```
313 Возвращает Q() * RoM().Inverse()
```

<a id="sym-1405000"></a>

## Chaos::FSolverBody::CorrectedActorP

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 319 · function

```
FVec3 Chaos::FSolverBody::CorrectedActorP() const
```

AST · строки 319–319

```
319 Возвращает CorrectedP() - CorrectedActorQ().RotateVector(CoM())
```

