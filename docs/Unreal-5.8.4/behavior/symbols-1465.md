# Записи 1464001–1465000

[По модулям](README.md) · [Предыдущий том](symbols-1464.md) · [Следующий том](symbols-1466.md)

<a id="sym-1464001"></a>

## FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0202

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 487 · function

```
FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0202(const FName InAttributeName, auto InAttributesRef)
```

Лямбда AST · строки 487–500

```
486 Захват лямбды — [&]
488 Если (FSkeletalMeshAttributes::IsSkinWeightAttribute(InAttributeName))
490   Объявляет — const FName ProfileName = FSkeletalMeshAttributes::GetProfileNameFromAttribute(InAttributeName);
492   Объявляет — FDynamicMeshVertexSkinWeightsAttribute *VertexSkinWeightsAttrib = new FDynamicMeshVertexSkinWeightsAttribute(&MeshOut);
494   Вызывает SkinWeightAttribs.Add({ Attributes.GetVertexSkinWeightsFromAttributeName(InAttributeName), VertexSkinWeightsAttrib })
498   Вызывает MeshOut.Attributes()->AttachSkinWeightsAttribute(ProfileName, VertexSkinWeightsAttrib)
```

<a id="sym-1464002"></a>

## FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0302

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 504 · function

```
FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0302(const FName InAttributeName, auto InAttributesRef)
```

Лямбда AST · строки 504–517

```
503 Захват лямбды — [&]
505 Если (FSkeletalMeshAttributes::IsMorphTargetAttribute(InAttributeName))
507   Объявляет — const FName MorphTargetName = FSkeletalMeshAttributes::GetMorphTargetNameFromAttribute(InAttributeName);
509   Объявляет — FDynamicMeshMorphTargetAttribute *MorphTargetAttribute = new FDynamicMeshMorphTargetAttribute(&MeshOut);
510   Вызывает MorphTargetAttribs.Add({ Attributes.GetVertexMorphPositionDelta(MorphTargetName), MorphTargetAttribute })
515   Вызывает MeshOut.Attributes()->AttachMorphTargetAttribute(MorphTargetName, MorphTargetAttribute)
```

<a id="sym-1464003"></a>

## FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0402

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 546 · function

```
FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0402(const FName AttributeName, auto AttributesRef)
```

Лямбда AST · строки 546–555

```
545 Захват лямбды — [&TriAttribsSet, &TriangleLabelAttributes, &MeshOut]
547 Если (FSkeletalMeshAttributes::IsReservedAttributeName(AttributeName))
547   Завершает вызов без значения
549 Если (TriAttribsSet.template HasAttributeOfType<FName>(AttributeName))
551   Объявляет — FDynamicMeshTriangleLabelAttribute* NewTriangleLabelAttrib = new FDynamicMeshTriangleLabelAttribute(&MeshOut);
552   Вызывает MeshOut.Attributes()->AttachTriangleLabelAttribute(AttributeName, NewTriangleLabelAttrib)
553   Вызывает TriangleLabelAttributes.Add({TriAttribsSet.GetAttributesRef<FName>(AttributeName), NewTriangleLabelAttrib})
```

<a id="sym-1464004"></a>

## FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0502

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 564 · function

```
FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0502(const FName AttributeName, auto AttributesRef)
```

Лямбда AST · строки 564–572

```
563 Захват лямбды — [&]
565 Если (FSkeletalMeshAttributes::IsReservedAttributeName(AttributeName))
565   Завершает вызов без значения
567 Если (TriAttribsSet.template HasAttributeOfType<int32>(AttributeName))
569   Вызывает PolygroupAttribs.Add(TriAttribsSet.GetAttributesRef<int32>(AttributeName))
570   Вызывает PolygroupAttribNames.Add(AttributeName)
```

<a id="sym-1464005"></a>

## FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0602

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 580 · function

```
FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0602(const FName AttributeName, auto AttributesRef)
```

Лямбда AST · строки 580–589

```
579 Захват лямбды — [&]
581 Если (FSkeletalMeshAttributes::IsReservedAttributeName(AttributeName))
581   Завершает вызов без значения
582 Если (FSkeletalMeshAttributes::IsSkinWeightAttribute(AttributeName))
582   Завершает вызов без значения
584 Если (VertAttribsSet.template HasAttributeOfType<float>(AttributeName))
586   Вызывает WeightAttribs.Add(VertAttribsSet.GetAttributesRef<float>(AttributeName))
587   Вызывает WeightAttribNames.Add(AttributeName)
```

<a id="sym-1464006"></a>

## FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0702

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 609 · function

```
FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0702()
```

Лямбда AST · строки 609–771

```
608 Захват лямбды — [&, UVLayerIndex, bUseSharedUVs]
611 Объявляет — FDynamicMeshUVOverlay* UVOverlay = MeshOut.Attributes()->GetUVLayer(UVLayerIndex);
612 Если (UVOverlay == nullptr)
612   Завершает вызов без значения
614 Если (!bUseSharedUVs)
617   Объявляет — FUVWelder UVWelder;
618   Записывает в UVWelder.UVOverlay значение UVOverlay
620   Перебор — for (int32 TriangleID : MeshOut.TriangleIndicesItr())
622     Объявляет — FIndex3i Tri = MeshOut.GetTriangle(TriangleID);
623     Объявляет — const FTriData& TriData = AddedTriangles[TriangleID];
624     Объявляет — FIndex3i TriUV;
625     Цикл — for (int j = 0; j < 3; ++j)
627       Объявляет — FVector2f UV = InstanceUVs.Get(TriData.TriInstances[j], UVLayerIndex);
628       Записывает в TriUV[j] значение UVWelder.FindOrAddUnique(UV, Tri[j])
630     Вызывает UVOverlay->SetTriangle(TriangleID, TriUV)
633 Иначе
637   Объявляет — const FUVArray& UVs = MeshIn->UVs(UVLayerIndex);
638   Объявляет — TUVAttributesRef<const FVector2f> UVCoordinates = UVs.GetAttributes().GetAttributesRef<FVector2f>(MeshAttribute::UV::UVCoordinate);
641   Объявляет — TArray<int32> UVIndexMap;
644   Объявляет — int32 MaxUVElID = -1;
645   Перебор — for (FUVID UVID : UVs.GetElementIDs())
647     Записывает в MaxUVElID значение FMath::Max(MaxUVElID, UVID.GetValue())
649   Вызывает UVIndexMap.AddUninitialized(MaxUVElID+1)
651   Перебор — for (FUVID UVID : UVs.GetElementIDs())
653     Объявляет — const FVector2f UVvalue = UVCoordinates[UVID];
654     Объявляет — int32 NewIndex = UVOverlay->AppendElement(FVector2f(UVvalue));
655     Записывает в UVIndexMap[UVID.GetValue()] значение NewIndex
659   Объявляет — FUVID InvalidUVID(INDEX_NONE);
660   Объявляет — TArray<int32> TrisMissingUVs;
661   Объявляет — TMap<FIndex2i, int> SplitUVMapping;
662   Перебор — for (int32 TriID : MeshOut.TriangleIndicesItr())
664     Объявляет — FTriangleID TriangleID = TriIDMap[TriID];
667     Объявляет — TArrayView<FUVID> UVIndices = const_cast<FMeshDescription*>(MeshIn)->GetTriangleUVIndices(TriangleID, UVLayerIndex);
669     Если (UVIndices[0] == InvalidUVID || UVIndices[1] == InvalidUVID || UVIndices[2] == InvalidUVID)
672       Вызывает TrisMissingUVs.Add(TriID)
673       Переходит к следующей итерации — continue;
677     Объявляет — FIndex3i TriUV( UVIndexMap[UVIndices[0].GetValue()], UVIndexMap[UVIndices[1].GetValue()], UVIndexMap[UVIndices[2].GetValue()] );
685     Объявляет — auto SplitVertexUV = [&SplitUVMapping, &UVCoordinates, &UVIndices, &UVOverlay](int ParentVID, FIndex3i& TriUV, int Idx) { FIndex2i SplitUVID(ParentVID, TriUV[Idx]); int* FoundUVEl = SplitUVMapping.Find(SplitUVID); if (FoundUVEl) { TriUV[Idx] = *FoundUVEl; } else { const FVector2f UVvalue = UVCoordinates[UVIndices[Idx]]; int NewUVEl = UVOverlay->AppendElement(FVector2f(UVvalue)); TriUV[Idx] = NewUVEl; SplitUVMapping.Add(SplitUVID, NewUVEl); } };
704     Объявляет — const FIndex3i ParentTriangle = MeshOut.GetTriangle(TriID);
705     Цикл — for (int i = 0; i < 3; ++i)
707       Объявляет — int32 ParentVID = UVOverlay->GetParentVertex(TriUV[i]);
708       Если (ParentVID != FDynamicMesh3::InvalidID && ParentVID != ParentTriangle[i])
710         Вызывает SplitVertexUV(ParentTriangle[i], TriUV, i)
718     Если (TriUV[0] == TriUV[1] && TriUV[0] == TriUV[2])
720       Объявляет — const FVector2f UVvalue = UVCoordinates[UVIndices[1]];
721       Вызывает SplitVertexUV(ParentTriangle[1], TriUV, 1)
722       Вызывает SplitVertexUV(ParentTriangle[2], TriUV, 2)
724     Иначе
726       Объявляет — int SplitWhich = -1;
727       Если (TriUV[0] == TriUV[1])
729         Записывает в SplitWhich значение 1
731       Иначе
731         Если (TriUV[0] == TriUV[2] || TriUV[1] == TriUV[2])
733           Записывает в SplitWhich значение 2
735       Если (SplitWhich > -1)
737         Вызывает SplitVertexUV(ParentTriangle[SplitWhich], TriUV, SplitWhich)
743     Вызывает UVOverlay->SetTriangle(TriID, TriUV)
752   Если (TrisMissingUVs.Num() != 0)
754     Объявляет — FUVWelder UVWelder;
755     Записывает в UVWelder.UVOverlay значение UVOverlay
756     Перебор — for (int32 TriangleID : TrisMissingUVs)
758       Объявляет — const FIndex3i Tri = MeshOut.GetTriangle(TriangleID);
759       Объявляет — const FTriData& TriData = AddedTriangles[TriangleID];
760       Объявляет — FIndex3i TriUV;
761       Цикл — for (int j = 0; j < 3; ++j)
763         Объявляет — const FVector2f UV = InstanceUVs.Get(TriData.TriInstances[j], UVLayerIndex);
764         Записывает в TriUV[j] значение UVWelder.FindOrAddUnique(UV, Tri[j])
766       Вызывает UVOverlay->SetTriangle(TriangleID, TriUV)
```

<a id="sym-1464007"></a>

## FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0702::__anon05dc941b0802

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 686 · function

```
FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0702::__anon05dc941b0802(int ParentVID, FIndex3i& TriUV, int Idx)
```

Лямбда AST · строки 686–700

```
685 Захват лямбды — [&SplitUVMapping, &UVCoordinates, &UVIndices, &UVOverlay]
687 Объявляет — FIndex2i SplitUVID(ParentVID, TriUV[Idx]);
688 Объявляет — int* FoundUVEl = SplitUVMapping.Find(SplitUVID);
689 Если (FoundUVEl)
691   Записывает в TriUV[Idx] значение *FoundUVEl
693 Иначе
695   Объявляет — const FVector2f UVvalue = UVCoordinates[UVIndices[Idx]];
696   Объявляет — int NewUVEl = UVOverlay->AppendElement(FVector2f(UVvalue));
697   Записывает в TriUV[Idx] значение NewUVEl
698   Вызывает SplitUVMapping.Add(SplitUVID, NewUVEl)
```

<a id="sym-1464008"></a>

## FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0902

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 779 · function

```
FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0902()
```

Лямбда AST · строки 779–794

```
778 Захват лямбды — [&]
780 Объявляет — FNormalWelder NormalWelder;
781 Записывает в NormalWelder.NormalOverlay значение NormalOverlay
782 Перебор — for (int32 TriangleID : MeshOut.TriangleIndicesItr())
784   Объявляет — const FIndex3i Tri = MeshOut.GetTriangle(TriangleID);
785   Объявляет — const FTriData& TriData = AddedTriangles[TriangleID];
786   Объявляет — FIndex3i TriNormals;
787   Цикл — for (int j = 0; j < 3; ++j)
789     Объявляет — const FVector3f Normal = InstanceNormals.Get(TriData.TriInstances[j]);
790     Записывает в TriNormals[j] значение NormalWelder.FindOrAddUnique(Normal, Tri[j])
792   Вызывает NormalOverlay->SetTriangle(TriangleID, TriNormals)
```

<a id="sym-1464009"></a>

## FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0a02

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 802 · function

```
FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0a02()
```

Лямбда AST · строки 802–817

```
801 Захват лямбды — [&]
803 Объявляет — FNormalWelder TangentWelder;
804 Записывает в TangentWelder.NormalOverlay значение TangentOverlay
805 Перебор — for (int32 TriangleID : MeshOut.TriangleIndicesItr())
807   Объявляет — const FIndex3i Tri = MeshOut.GetTriangle(TriangleID);
808   Объявляет — const FTriData& TriData = AddedTriangles[TriangleID];
809   Объявляет — FIndex3i TriVector;
810   Цикл — for (int j = 0; j < 3; ++j)
812     Объявляет — const FVector3f Vector = InstanceTangents.Get(TriData.TriInstances[j]);
813     Записывает в TriVector[j] значение TangentWelder.FindOrAddUnique(Vector, Tri[j])
815   Вызывает TangentOverlay->SetTriangle(TriangleID, TriVector)
```

<a id="sym-1464010"></a>

## FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0b02

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 824 · function

```
FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0b02()
```

Лямбда AST · строки 824–847

```
823 Захват лямбды — [&]
825 Объявляет — FNormalWelder BiTangentWelder;
826 Записывает в BiTangentWelder.NormalOverlay значение BiTangentOverlay
827 Перебор — for (int32 TriangleID : MeshOut.TriangleIndicesItr())
829   Объявляет — const FIndex3i Tri = MeshOut.GetTriangle(TriangleID);
830   Объявляет — const FTriData& TriData = AddedTriangles[TriangleID];
831   Объявляет — FIndex3i TriVector;
832   Цикл — for (int j = 0; j < 3; ++j)
835     Объявляет — const FVertexInstanceID VertexInstanceID = TriData.TriInstances[j];
836     Объявляет — const FVector3f NormalVector = InstanceNormals.Get(VertexInstanceID);
837     Объявляет — const FVector3f TangentVector = InstanceTangents.Get(VertexInstanceID);
838     Объявляет — const float BiSign = InstanceBiTangentSign.Get(VertexInstanceID);
840     Объявляет — FVector3f BiTangentVector = BiSign * FVector3f::CrossProduct(NormalVector, TangentVector);
841     Вызывает BiTangentVector.Normalize()
843     Записывает в TriVector[j] значение BiTangentWelder.FindOrAddUnique(BiTangentVector, Tri[j])
845   Вызывает BiTangentOverlay->SetTriangle(TriangleID, TriVector)
```

<a id="sym-1464011"></a>

## FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0c02

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 854 · function

```
FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0c02()
```

Лямбда AST · строки 854–876

```
853 Захват лямбды — [&]
855 Объявляет — const FVector4f DefaultColor4 = InstanceColors.GetDefaultValue();
857 Объявляет — FColorWelder ColorWelder(ColorOverlay);
858 Перебор — for (int32 TriangleID : MeshOut.TriangleIndicesItr())
860   Объявляет — const FIndex3i Tri = MeshOut.GetTriangle(TriangleID);
861   Объявляет — const FTriData& TriData = AddedTriangles[TriangleID];
862   Объявляет — FIndex3i TriVector;
863   Цикл — for (int j = 0; j < 3; ++j)
865     Объявляет — FVector4f InstanceColor4 = InstanceColors.Get(TriData.TriInstances[j], 0);
866     Вызывает ApplyVertexColorTransform(InstanceColor4)
868     Объявляет — const FVector4f OverlayColor(InstanceColor4.X, InstanceColor4.Y, InstanceColor4.Z, InstanceColor4.W);
869     Записывает в TriVector[j] значение ColorWelder.FindOrAddUnique(OverlayColor, Tri[j])
872     Обновляет bFoundNonDefaultVertexInstanceColor операцией |= с (InstanceColor4 != DefaultColor4)
874   Вызывает ColorOverlay->SetTriangle(TriangleID, TriVector)
```

<a id="sym-1464012"></a>

## FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0d02

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 883 · function

```
FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0d02()
```

Лямбда AST · строки 883–894

```
882 Захват лямбды — [&]
884 Перебор — for (int32 TriangleID : MeshOut.TriangleIndicesItr())
886   Объявляет — const FTriData& TriData = AddedTriangles[TriangleID];
887   Объявляет — int32 MaterialIndex = TriData.PolygonGroupID;
888   Если (PolygonGroupToMaterialIndexMap.IsValidIndex(TriData.PolygonGroupID))
890     Записывает в MaterialIndex значение PolygonGroupToMaterialIndexMap[TriData.PolygonGroupID]
892   Вызывает MaterialIDAttrib->SetValue(TriangleID, &MaterialIndex)
```

<a id="sym-1464013"></a>

## FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0e02

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 901 · function

```
void FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0e02()
```

Лямбда AST · строки 901–907

```
900 Захват лямбды — [&, SkinWeightAttribInfo]
902 Перебор — for (int32 VertexID: MeshOut.VertexIndicesItr())
904   Вызывает SkinWeightAttribInfo.DynaMeshAttribRef->SetValue(VertexID, SkinWeightAttribInfo.MeshDescAttribRef.Get(VertIDMap[VertexID]))
```

<a id="sym-1464014"></a>

## FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0f02

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 914 · function

```
void FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0f02()
```

Лямбда AST · строки 914–920

```
913 Захват лямбды — [&, MorphTargetAttribInfo]
915 Перебор — for (int32 VertexID: MeshOut.VertexIndicesItr())
917   Объявляет — const FVector3f& V = MorphTargetAttribInfo.MeshDescAttribRef.Get(VertIDMap[VertexID]);
918   Вызывает MorphTargetAttribInfo.DynaMeshAttribRef->SetValue(VertexID, V)
```

<a id="sym-1464015"></a>

## FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b1002

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 927 · function

```
void FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b1002()
```

Лямбда AST · строки 927–949

```
926 Захват лямбды — [&]
928 Объявляет — const int NumBones = Attributes.GetNumBones();
929 Цикл — for (int32 BoneID = 0; BoneID < NumBones; ++BoneID)
931   Вызывает BoneNameAttrib->SetValue(BoneID, Attributes.GetBoneNames().Get(BoneID))
933   Если (BoneParentIndexAttrib)
935     Вызывает BoneParentIndexAttrib->SetValue(BoneID, Attributes.GetBoneParentIndices().Get(BoneID))
938   Если (BonePoseAttrib)
940     Вызывает BonePoseAttrib->SetValue(BoneID, Attributes.GetBonePoses().Get(BoneID))
943   Если (BoneColorAttrib)
945     Вызывает BoneColorAttrib->SetValue(BoneID, Attributes.GetBoneColors().Get(BoneID))
```

<a id="sym-1464016"></a>

## FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b1102

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 957 · function

```
FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b1102()
```

Лямбда AST · строки 957–970

```
956 Захват лямбды — [&,Index=GroupLayerIdx]
958 Объявляет — TTriangleAttributesConstRef<int32> InputGroupSet = PolygroupAttribs[Index];
959 Объявляет — FDynamicMeshPolygroupAttribute* OutputGroupSet = MeshOut.Attributes()->GetPolygroupLayer(Index);
960 Если (ensure(OutputGroupSet))
962   Вызывает OutputGroupSet->SetName(PolygroupAttribNames[Index])
963   Перебор — for (int32 tid : MeshOut.TriangleIndicesItr())
965     Объявляет — FTriangleID SourceTriangleID = TriIDMap[tid];
966     Объявляет — int32 GroupID = InputGroupSet.Get(SourceTriangleID);
967     Вызывает OutputGroupSet->SetValue(tid, &GroupID)
```

<a id="sym-1464017"></a>

## FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b1202

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 978 · function

```
FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b1202()
```

Лямбда AST · строки 978–987

```
977 Захват лямбды — [&, TriLabelAttrInfo]
979 Если (ensure(TriLabelAttrInfo.DynaMeshAttribRef))
981   Перебор — for (int32 tid : MeshOut.TriangleIndicesItr())
983     Объявляет — FTriangleID SourceTriangleID = TriIDMap[tid];
984     Вызывает TriLabelAttrInfo.DynaMeshAttribRef->SetValue(tid, TriLabelAttrInfo.MeshDescAttribRef.Get(SourceTriangleID))
```

<a id="sym-1464018"></a>

## FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b1302

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 995 · function

```
FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b1302()
```

Лямбда AST · строки 995–1008

```
994 Захват лямбды — [this, &WeightAttribs, &WeightAttribNames, &MeshOut, WeightLayerIdx]
996 Объявляет — TVertexAttributesConstRef<float> InputWeights = WeightAttribs[WeightLayerIdx];
997 Объявляет — FDynamicMeshWeightAttribute* OutputWeights = MeshOut.Attributes()->GetWeightLayer(WeightLayerIdx);
998 Если (ensure(OutputWeights))
1000   Вызывает OutputWeights->SetName(WeightAttribNames[WeightLayerIdx])
1001   Перебор — for (int32 vid : MeshOut.VertexIndicesItr())
1003     Объявляет — FVertexID SourceVertexID = VertIDMap[vid];
1004     Объявляет — float Value = InputWeights.Get(SourceVertexID);
1005     Вызывает OutputWeights->SetValue(vid, &Value)
```

<a id="sym-1464019"></a>

## CopyTangents_Internal

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 1058 · function

```
void CopyTangents_Internal(const FMeshDescription * SourceMesh,const FDynamicMesh3 * TargetMesh,TMeshTangents<RealType> * TangentsOut,const TArray<FTriangleID> & TriIDMap)
```

AST · строки 1058–1090

```
1061 Объявляет — FStaticMeshConstAttributes Attributes(*SourceMesh);
1063 Объявляет — TArrayView<const FVector3f> InstanceNormals = Attributes.GetVertexInstanceNormals().GetRawArray();
1064 Объявляет — TArrayView<const FVector3f> InstanceTangents = Attributes.GetVertexInstanceTangents().GetRawArray();
1065 Объявляет — TArrayView<const float> InstanceSigns = Attributes.GetVertexInstanceBinormalSigns().GetRawArray();
1067 Если (!ensureMsgf(InstanceNormals.Num() != 0, TEXT("Cannot CopyTangents from MeshDescription with invalid Instance Normals")))
1067   Завершает вызов без значения
1068 Если (!ensureMsgf(InstanceTangents.Num() != 0, TEXT("Cannot CopyTangents from MeshDescription with invalid Instance Tangents")))
1068   Завершает вызов без значения
1069 Если (!ensureMsgf(InstanceSigns.Num() != 0, TEXT("Cannot CopyTangents from MeshDescription with invalid Instance BinormalSigns")))
1069   Завершает вызов без значения
1071 Вызывает TangentsOut->SetMesh(TargetMesh)
1072 Вызывает TangentsOut->InitializeTriVertexTangents(false)
1074 Перебор — for (int32 TriID : TargetMesh->TriangleIndicesItr())
1077   Объявляет — const FTriangleID TriangleID = TriIDMap[TriID];
1078   Объявляет — TArrayView<const FVertexInstanceID> InstanceTri = SourceMesh->GetTriangleVertexInstances(TriangleID);
1079   Цикл — for (int32 j = 0; j < 3; ++j)
1081     Объявляет — FVector Normal(InstanceNormals[InstanceTri[j]]);
1082     Объявляет — FVector Tangent(InstanceTangents[InstanceTri[j]]);
1083     Объявляет — float BitangentSign = InstanceSigns[InstanceTri[j]];
1084     Объявляет — TVector<RealType> Bitangent = VectorUtil::Bitangent((TVector<RealType>)Normal, (TVector<RealType>)Tangent, (RealType)BitangentSign);
1085     Вызывает Tangent.Normalize()
1086     Вызывает UE::Geometry::Normalize(Bitangent)
1087     Вызывает TangentsOut->SetPerTriangleTangent(TriID, j, (TVector<RealType>)Tangent, (TVector<RealType>)Bitangent)
```

<a id="sym-1464020"></a>

## FMeshDescriptionToDynamicMesh::CopyTangents

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 1094 · function

```
void FMeshDescriptionToDynamicMesh::CopyTangents(const FMeshDescription * SourceMesh,const FDynamicMesh3 * TargetMesh,TMeshTangents<float> * TangentsOut)
```

AST · строки 1094–1100

```
1096 Если (!ensureMsgf(bCalculateMaps, TEXT("Cannot CopyTangents unless Maps were calculated")))
1096   Завершает вызов без значения
1097 Объявляет — int32 TargetTriCount = TargetMesh->TriangleCount();
1098 Если (!ensureMsgf(TriIDMap.Num() == TargetTriCount, TEXT("Tried to CopyTangents to mesh with different triangle count")))
1098   Завершает вызов без значения
1099 Вызывает CopyTangents_Internal<float>(SourceMesh, TargetMesh, TangentsOut, TriIDMap)
```

<a id="sym-1464021"></a>

## FMeshDescriptionToDynamicMesh::CopyTangents

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 1104 · function

```
void FMeshDescriptionToDynamicMesh::CopyTangents(const FMeshDescription * SourceMesh,const FDynamicMesh3 * TargetMesh,TMeshTangents<double> * TangentsOut)
```

AST · строки 1104–1109

```
1106 Если (!ensureMsgf(bCalculateMaps, TEXT("Cannot CopyTangents unless Maps were calculated")))
1106   Завершает вызов без значения
1107 Если (!ensureMsgf(TriIDMap.Num() == TargetMesh->TriangleCount(), TEXT("Tried to CopyTangents to mesh with different triangle count")))
1107   Завершает вызов без значения
1108 Вызывает CopyTangents_Internal<double>(SourceMesh, TargetMesh, TangentsOut, TriIDMap)
```

<a id="sym-1464022"></a>

## FMeshDescriptionToDynamicMesh::ApplyVertexColorTransform

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 1111 · function

```
void FMeshDescriptionToDynamicMesh::ApplyVertexColorTransform(FVector4f & Color) const
```

AST · строки 1111–1129

```
1113 Если (bTransformVertexColorsLinearToSRGB)
1127   Вызывает LinearColors::LinearToSRGB(Color)
```

<a id="sym-1464023"></a>

## MeshDescriptionUVsToDynamicMeshLocals::ShouldConversionUseSharedUVs

Source/Runtime/MeshConversion/Private/MeshDescriptionUVsToDynamicMesh.cpp, строка 18 · function

```
bool MeshDescriptionUVsToDynamicMeshLocals::ShouldConversionUseSharedUVs(const FMeshDescription * MeshDescription,int32 LayerIndex)
```

AST · строки 18–22

```
20 Объявляет — const int32 NumSharedUVLayers = MeshDescription->GetNumUVElementChannels();
21 Возвращает NumSharedUVLayers > LayerIndex && MeshDescription->UVs(LayerIndex).GetArraySize() != 0
```

<a id="sym-1464024"></a>

## MeshDescriptionUVsToDynamicMeshLocals::UVToVertPosition

Source/Runtime/MeshConversion/Private/MeshDescriptionUVsToDynamicMesh.cpp, строка 34 · function

```
FVector3d MeshDescriptionUVsToDynamicMeshLocals::UVToVertPosition(const FVector2f & UV,double ScaleFactor)
```

AST · строки 34–37

```
36 Возвращает FVector3d((1 - UV.Y) * ScaleFactor, UV.X * ScaleFactor, 0)
```

<a id="sym-1464025"></a>

## MeshDescriptionUVsToDynamicMeshLocals::VertPositionToUV

Source/Runtime/MeshConversion/Private/MeshDescriptionUVsToDynamicMesh.cpp, строка 38 · function

```
FVector2f MeshDescriptionUVsToDynamicMeshLocals::VertPositionToUV(const FVector3d & VertPosition,double ScaleFactor)
```

AST · строки 38–41

```
40 Возвращает FVector2f(VertPosition.Y / ScaleFactor, 1 - (VertPosition.X / ScaleFactor))
```

<a id="sym-1464026"></a>

## MeshDescriptionUVsToDynamicMeshLocals::FVertexUV::operator ==

Source/Runtime/MeshConversion/Private/MeshDescriptionUVsToDynamicMesh.cpp, строка 50 · function

```
bool MeshDescriptionUVsToDynamicMeshLocals::FVertexUV::operator ==(const FVertexUV & o) const
```

AST · строки 50–53

```
52 Возвращает vid == o.vid && x == o.x && y == o.y
```

<a id="sym-1464027"></a>

## MeshDescriptionUVsToDynamicMeshLocals::GetTypeHash

Source/Runtime/MeshConversion/Private/MeshDescriptionUVsToDynamicMesh.cpp, строка 55 · function

```
uint32 MeshDescriptionUVsToDynamicMeshLocals::GetTypeHash(const FVertexUV & Vector)
```

AST · строки 55–59

```
58 Возвращает FCrc::MemCrc32(&Vector, sizeof(Vector))
```

<a id="sym-1464028"></a>

## MeshDescriptionUVsToDynamicMeshLocals::FUVMeshWelder::FUVMeshWelder

Source/Runtime/MeshConversion/Private/MeshDescriptionUVsToDynamicMesh.cpp, строка 68 · function

```
MeshDescriptionUVsToDynamicMeshLocals::FUVMeshWelder::FUVMeshWelder(FDynamicMesh3 * MeshToAddTo,double ScaleFactorIn)
```

AST · строки 68–73

```
69 Инициализирует — : Mesh(MeshToAddTo) , ScaleFactor(ScaleFactorIn)
72 Вызывает check(MeshToAddTo && ScaleFactorIn != 0)
```

<a id="sym-1464029"></a>

## MeshDescriptionUVsToDynamicMeshLocals::FUVMeshWelder::FindOrAddUnique

Source/Runtime/MeshConversion/Private/MeshDescriptionUVsToDynamicMesh.cpp, строка 75 · function

```
int MeshDescriptionUVsToDynamicMeshLocals::FUVMeshWelder::FindOrAddUnique(const FVector2f & UV,int VertexID)
```

AST · строки 75–88

```
77 Объявляет — FVertexUV VertUV = { VertexID, UV.X, UV.Y };
79 Объявляет — const int32* FoundIndex = UniqueVertexUVs.Find(VertUV);
80 Если (FoundIndex != nullptr)
82   Возвращает *FoundIndex
85 Объявляет — int32 NewIndex = Mesh->AppendVertex(UVToVertPosition(UV, ScaleFactor));
86 Вызывает UniqueVertexUVs.Add(VertUV, NewIndex)
87 Возвращает NewIndex
```

<a id="sym-1464030"></a>

## FMeshDescriptionUVsToDynamicMesh::GetNumUVLayers

Source/Runtime/MeshConversion/Private/MeshDescriptionUVsToDynamicMesh.cpp, строка 99 · function

```
int32 FMeshDescriptionUVsToDynamicMesh::GetNumUVLayers(const FMeshDescription * MeshDescription) const
```

AST · строки 99–103

```
101 Объявляет — FStaticMeshConstAttributes Attributes(*MeshDescription);
102 Возвращает Attributes.GetVertexInstanceUVs().GetNumChannels()
```

<a id="sym-1464031"></a>

## FMeshDescriptionUVsToDynamicMesh::GetUVMesh

Source/Runtime/MeshConversion/Private/MeshDescriptionUVsToDynamicMesh.cpp, строка 105 · function

```
TSharedPtr<FDynamicMesh3> FMeshDescriptionUVsToDynamicMesh::GetUVMesh(const FMeshDescription * MeshDescription)
```

AST · строки 105–256

```
108 Объявляет — using namespace MeshDescriptionUVsToDynamicMeshLocals;
110 Вызывает check(ScaleFactor != 0)
112 Объявляет — bool bUseSharedUVs = ShouldConversionUseSharedUVs(MeshDescription, UVLayerIndex);
115 Объявляет — TSharedPtr<FDynamicMesh3> MeshOut = MakeShared<FDynamicMesh3>();
117 Если (bUseSharedUVs)
120   Объявляет — const FUVArray& SharedUVs = MeshDescription->UVs(UVLayerIndex);
121   Объявляет — TUVAttributesRef<const FVector2f> SharedUVCoordinates = SharedUVs.GetAttributes().GetAttributesRef<FVector2f>(MeshAttribute::UV::UVCoordinate);
123   Вызывает MeshOut->BeginUnsafeVerticesInsert()
124   Перебор — for (FUVID UVID : SharedUVs.GetElementIDs())
126     Объявляет — const FVector2f UV = SharedUVCoordinates[UVID];
127     Вызывает MeshOut->InsertVertex(UVID.GetValue(), UVToVertPosition(UV, ScaleFactor), true)
129   Вызывает MeshOut->EndUnsafeVerticesInsert()
134 Объявляет — FStaticMeshConstAttributes Attributes(*MeshDescription);
135 Объявляет — TVertexInstanceAttributesConstRef<FVector2f> InstanceUVs = Attributes.GetVertexInstanceUVs();
136 Объявляет — FUVMeshWelder UVMeshWelder(MeshOut.Get(), ScaleFactor);
139 Вызывает MeshOut->BeginUnsafeTrianglesInsert()
140 Перебор — for (const FTriangleID TriangleID : MeshDescription->Triangles().GetElementIDs())
143   Объявляет — int32 Tid = TriangleID.GetValue();
146   Объявляет — FIndex3i TriangleToInsert;
149   Объявляет — auto MakeWeldedUVsForTri = [this, MeshDescription, &UVMeshWelder, &InstanceUVs](const FTriangleID& TriangleIDIn, FIndex3i& TriangleToInsertOut) { TArrayView<const FVertexID> SourceTriangleVids = MeshDescription->GetTriangleVertices(TriangleIDIn); TArrayView<const FVertexInstanceID> SourceTriangleInstanceIds = MeshDescription->GetTriangleVertexInstances(TriangleIDIn); for (int32 i = 0; i < 3; ++i) { FVector2f UV = InstanceUVs.Get(SourceTriangleInstanceIds[i], UVLayerIndex); TriangleToInsertOut[i] = UVMeshWelder.FindOrAddUnique(UV, SourceTriangleVids[i].GetValue()); } };
160   Если (!bUseSharedUVs)
164     Вызывает MakeWeldedUVsForTri(TriangleID, TriangleToInsert)
166   Иначе
168     Объявляет — TArrayView<FUVID> TriUVIndices = MeshDescription->GetTriangleUVIndices(TriangleID, UVLayerIndex);
174     Объявляет — FUVID InvalidUVID(INDEX_NONE);
175     Если (TriUVIndices[0] == InvalidUVID || TriUVIndices[1] == InvalidUVID || TriUVIndices[2] == InvalidUVID)
177       Вызывает MakeWeldedUVsForTri(TriangleID, TriangleToInsert)
179     Иначе
183       Цикл — for (int32 i = 0; i < 3; ++i)
185         Записывает в TriangleToInsert[i] значение TriUVIndices[i].GetValue()
191   Объявляет — auto SplitDynamicMeshVertex = [MeshOut](int32 Vid) { check(MeshOut->IsVertex(Vid)); const FVector3d Position = MeshOut->GetVertex(Vid); return MeshOut->AppendVertex(Position); };
198   Если (TriangleToInsert[0] == TriangleToInsert[1] || TriangleToInsert[0] == TriangleToInsert[2])
200     Записывает в TriangleToInsert[0] значение SplitDynamicMeshVertex(TriangleToInsert[0])
202   Если (TriangleToInsert[1] == TriangleToInsert[2])
204     Записывает в TriangleToInsert[1] значение SplitDynamicMeshVertex(TriangleToInsert[1])
208   Объявляет — EMeshResult Result = MeshOut->InsertTriangle(Tid, TriangleToInsert, 0, true);
211   Если (Result == EMeshResult::Failed_WouldCreateNonmanifoldEdge)
213     Объявляет — bool bDuplicate[3] = { false, false, false };
215     Объявляет — int e0 = MeshOut->FindEdge(TriangleToInsert[0], TriangleToInsert[1]);
216     Объявляет — int e1 = MeshOut->FindEdge(TriangleToInsert[1], TriangleToInsert[2]);
217     Объявляет — int e2 = MeshOut->FindEdge(TriangleToInsert[2], TriangleToInsert[0]);
221     Если (e0 != FDynamicMesh3::InvalidID && MeshOut->IsBoundaryEdge(e0) == false)
223       Записывает в bDuplicate[0] значение true
224       Записывает в bDuplicate[1] значение true
226     Если (e1 != FDynamicMesh3::InvalidID && MeshOut->IsBoundaryEdge(e1) == false)
228       Записывает в bDuplicate[1] значение true
229       Записывает в bDuplicate[2] значение true
231     Если (e2 != FDynamicMesh3::InvalidID && MeshOut->IsBoundaryEdge(e2) == false)
233       Записывает в bDuplicate[2] значение true
234       Записывает в bDuplicate[0] значение true
238     Цикл — for (int32 i = 0; i < 3; ++i)
240       Если (bDuplicate[i])
242         Записывает в TriangleToInsert[i] значение SplitDynamicMeshVertex(TriangleToInsert[i])
247     Записывает в Result значение MeshOut->InsertTriangle(Tid, TriangleToInsert, 0, true)
250   Вызывает check(Result == EMeshResult::Ok || Result == EMeshResult::Failed_TriangleAlreadyExists)
253 Вызывает MeshOut->EndUnsafeTrianglesInsert()
255 Возвращает MeshOut
```

<a id="sym-1464032"></a>

## FMeshDescriptionUVsToDynamicMesh::GetUVMesh::__anon93784cd90102

Source/Runtime/MeshConversion/Private/MeshDescriptionUVsToDynamicMesh.cpp, строка 149 · function

```
FMeshDescriptionUVsToDynamicMesh::GetUVMesh::__anon93784cd90102(const FTriangleID& TriangleIDIn, FIndex3i& TriangleToInsertOut)
```

Лямбда AST · строки 149–158

```
149 Захват лямбды — [this, MeshDescription, &UVMeshWelder, &InstanceUVs]
151 Объявляет — TArrayView<const FVertexID> SourceTriangleVids = MeshDescription->GetTriangleVertices(TriangleIDIn);
152 Объявляет — TArrayView<const FVertexInstanceID> SourceTriangleInstanceIds = MeshDescription->GetTriangleVertexInstances(TriangleIDIn);
153 Цикл — for (int32 i = 0; i < 3; ++i)
155   Объявляет — FVector2f UV = InstanceUVs.Get(SourceTriangleInstanceIds[i], UVLayerIndex);
156   Записывает в TriangleToInsertOut[i] значение UVMeshWelder.FindOrAddUnique(UV, SourceTriangleVids[i].GetValue())
```

<a id="sym-1464033"></a>

## FMeshDescriptionUVsToDynamicMesh::GetUVMesh::__anon93784cd90202

Source/Runtime/MeshConversion/Private/MeshDescriptionUVsToDynamicMesh.cpp, строка 191 · function

```
FMeshDescriptionUVsToDynamicMesh::GetUVMesh::__anon93784cd90202(int32 Vid)
```

Лямбда AST · строки 191–195

```
191 Захват лямбды — [MeshOut]
192 Вызывает check(MeshOut->IsVertex(Vid))
193 Объявляет — const FVector3d Position = MeshOut->GetVertex(Vid);
194 Возвращает MeshOut->AppendVertex(Position)
```

<a id="sym-1464034"></a>

## FMeshDescriptionUVsToDynamicMesh::BakeBackUVsFromUVMesh

Source/Runtime/MeshConversion/Private/MeshDescriptionUVsToDynamicMesh.cpp, строка 258 · function

```
void FMeshDescriptionUVsToDynamicMesh::BakeBackUVsFromUVMesh(const FDynamicMesh3 * DynamicMesh,FMeshDescription * MeshDescription) const
```

AST с фрагментами · строки 258–369

```
260 Объявляет — using namespace MeshDescriptionUVsToDynamicMeshLocals;
262 Вызывает check(ScaleFactor != 0)
263 Вызывает check(DynamicMesh->TriangleCount() == MeshDescription->Triangles().Num())
267 Объявляет — FStaticMeshAttributes Attributes(*MeshDescription);
268 Объявляет — TVertexInstanceAttributesRef<FVector2f> InstanceUVs = Attributes.GetVertexInstanceUVs();
269 Перебор — for (int32 Tid : DynamicMesh->TriangleIndicesItr())
271   Объявляет — TArrayView<const FVertexInstanceID> MeshDescriptionTriInstanceIds = MeshDescription->GetTriangleVertexInstances(Tid);
272   Объявляет — FIndex3i DynamicMeshTriVids = DynamicMesh->GetTriangle(Tid);
273   Цикл — for (int i = 0; i < 3; ++i)
275     Объявляет — FVector3d VertPosition = DynamicMesh->GetVertex(DynamicMeshTriVids[i]);
276     Вызывает InstanceUVs.Set(MeshDescriptionTriInstanceIds[i], UVLayerIndex, VertPositionToUV(VertPosition, ScaleFactor))
280 Если (ShouldConversionUseSharedUVs(MeshDescription, UVLayerIndex))
287   Объявляет — TArray<int32> VidToUVElement;
288   Вызывает VidToUVElement.SetNum(DynamicMesh->MaxVertexID())
289   Перебор — for (int32& Value : VidToUVElement)
291     Записывает в Value значение INDEX_NONE
294   Объявляет — FUVArray& SharedUvs = MeshDescription->UVs(UVLayerIndex);
295   Объявляет — TUVAttributesRef<FVector2f> SharedUVCoordinates = SharedUvs.GetAttributes().GetAttributesRef<FVector2f>(MeshAttribute::UV::UVCoordinate);
297   Вызывает MeshDescription->SuspendUVIndexing()
299   Перебор — for (int32 Tid : DynamicMesh->TriangleIndicesItr())
303     Объявляет — TArrayView<FUVID> TriUVIDs = MeshDescription->GetTriangleUVIndices(FTriangleID(Tid), UVLayerIndex);
304     Объявляет — FIndex3i TriVids = DynamicMesh->GetTriangle(Tid);
306     Объявляет — bool bTriUVIDsChanged = false;
309     Цикл — for (int i = 0; i < 3; ++i)
312       Объявляет — int32 Vid = TriVids[i];
313       Объявляет — int32 ExpectedVid = TriUVIDs[i].GetValue();
316       Если (VidToUVElement[Vid] != INDEX_NONE)
320         Если (VidToUVElement[Vid] != ExpectedVid)
322           Записывает в TriUVIDs[i] значение VidToUVElement[Vid]
323           Записывает в bTriUVIDsChanged значение true
325         Переходит к следующей итерации — continue;
330       Объявляет — FVector3d VertPosition = DynamicMesh->GetVertex(Vid);
331       Объявляет — FVector2f NewUVValue = VertPositionToUV(VertPosition, ScaleFactor);
335       Если (Vid == ExpectedVid || (DynamicMesh->IsVertex(ExpectedVid) && DynamicMesh->GetVertex(ExpectedVid) == VertPosition))
338         Записывает в VidToUVElement[Vid] значение ExpectedVid
339         Вызывает SharedUVCoordinates.Set(TriUVIDs[i], NewUVValue)
341         Переходит к следующей итерации — continue;
345       Если (MeshDescription->IsUVValid(FUVID(Vid), UVLayerIndex))
347         Записывает в VidToUVElement[Vid] значение Vid
348         Вызывает SharedUVCoordinates.Set(FUVID(Vid), NewUVValue)
349         Записывает в TriUVIDs[i] значение FUVID(Vid)
350         Записывает в bTriUVIDsChanged значение true
351         Переходит к следующей итерации — continue;
355       Записывает в TriUVIDs[i] значение MeshDescription->CreateUV(UVLayerIndex)
356       Записывает в VidToUVElement[Vid] значение TriUVIDs[i].GetValue()
357       Вызывает SharedUVCoordinates.Set(TriUVIDs[i], NewUVValue)
358       Записывает в bTriUVIDsChanged значение true
361     Если (bTriUVIDsChanged)
363       Вызывает MeshDescription->SetTriangleUVIndices(Tid, TriUVIDs, UVLayerIndex)
367   Вызывает MeshDescription->ResumeUVIndexing()
```

<a id="sym-1464035"></a>

## PREDECLARE_GEOMETRY

Source/Runtime/MeshConversion/Public/DynamicMeshToMeshDescription.h, строка 12 · prototype

```
PREDECLARE_GEOMETRY(template<typename RealType> class TMeshTangents)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-1464036"></a>

## FDynamicMeshToMeshDescription::SetMaterialIDMapFromInverseMap

Source/Runtime/MeshConversion/Public/DynamicMeshToMeshDescription.h, строка 34 · prototype

```
void FDynamicMeshToMeshDescription::SetMaterialIDMapFromInverseMap(TArrayView<const int32> PolygroupIDToMaterialIDMap)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463932)

Комментарий исходника

```
Set MaterialID to Polygroup mapping via the reverse mapping
```

<a id="sym-1464037"></a>

## FDynamicMeshToMeshDescription::FDynamicMeshToMeshDescription

Source/Runtime/MeshConversion/Public/DynamicMeshToMeshDescription.h, строка 36 · function

```
FDynamicMeshToMeshDescription::FDynamicMeshToMeshDescription()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-1464038"></a>

## FDynamicMeshToMeshDescription::FDynamicMeshToMeshDescription

Source/Runtime/MeshConversion/Public/DynamicMeshToMeshDescription.h, строка 40 · function

```
FDynamicMeshToMeshDescription::FDynamicMeshToMeshDescription(FConversionToMeshDescriptionOptions ConversionOptions)
```

AST · строки 40–42

```
40 Инициализирует — : ConversionOptions(ConversionOptions)
41 Пустое тело функции.
```

<a id="sym-1464039"></a>

## FDynamicMeshToMeshDescription::HaveMatchingElementCounts

Source/Runtime/MeshConversion/Public/DynamicMeshToMeshDescription.h, строка 53 · prototype

```
bool FDynamicMeshToMeshDescription::HaveMatchingElementCounts(const FDynamicMesh3 * DynamicMesh,const FMeshDescription * MeshDescription,bool bVerticesOnly,bool bAttributesOnly)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463933)

Комментарий исходника

```
Checks if element counts match. If false then Update can't be called -- you must call Convert

@param DynamicMesh The dynamic mesh with updated vertices or attributes
@param MeshDescription The corresponding mesh description
@param bVerticesOnly If true, only check vertex counts match
@param bAttributesOnly If true, only check what needs to be checked for UpdateAttributes
(will check vertices or triangles depending on whether attributes are per vertex or in overlays)
```

<a id="sym-1464040"></a>

## FDynamicMeshToMeshDescription::HaveMatchingElementCounts

Source/Runtime/MeshConversion/Public/DynamicMeshToMeshDescription.h, строка 62 · prototype

```
bool FDynamicMeshToMeshDescription::HaveMatchingElementCounts(const FDynamicMesh3 * DynamicMesh,const FMeshDescription * MeshDescription)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463934)

Комментарий исходника

```
Checks if element counts match. If false then Update can't be called -- you must call Convert
Result is based on the current ConversionOptions (e.g. if you are only updating vertices, mismatched triangles are ok)

@param DynamicMesh The dynamic mesh with updated vertices or attributes
@param MeshDescription The corresponding mesh description
```

<a id="sym-1464041"></a>

## FDynamicMeshToMeshDescription::Convert

Source/Runtime/MeshConversion/Public/DynamicMeshToMeshDescription.h, строка 73 · prototype

```
void FDynamicMeshToMeshDescription::Convert(const FDynamicMesh3 * MeshIn,FMeshDescription & MeshOut,bool bCopyTangents=false)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463931)

Комментарий исходника

```
Default conversion of DynamicMesh to MeshDescription. Calls functions below depending on mesh state

@param bCopyTangents - should tangent, bitangent overlays exist on the MeshIn, this will use them when producing the MeshDescription MeshOut
                        
Note: Don't copy tangents if the resulting MeshDescription corresponds to a StaticMesh with autogenerated tangents
      in this case the MeshDescription is expected to have empty tangents.
```

<a id="sym-1464042"></a>

## FDynamicMeshToMeshDescription::UpdateUsingConversionOptions

Source/Runtime/MeshConversion/Public/DynamicMeshToMeshDescription.h, строка 81 · prototype

```
void FDynamicMeshToMeshDescription::UpdateUsingConversionOptions(const FDynamicMesh3 * MeshIn,FMeshDescription & MeshOut)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463935)

Комментарий исходника

```
Updates the given mesh description based conversion options provided in the constructor. Assumes
the mesh topology has not changed. 
Annoyingly, this can't just be named Update() due to ambiguity with the function below, which
existed beforehand and should probably have been this function instead.
```

<a id="sym-1464043"></a>

## FDynamicMeshToMeshDescription::Update

Source/Runtime/MeshConversion/Public/DynamicMeshToMeshDescription.h, строка 88 · prototype

```
void FDynamicMeshToMeshDescription::Update(const FDynamicMesh3 * MeshIn,FMeshDescription & MeshOut,bool bUpdateNormals=true,bool bUpdateTangents=false,bool bUpdateUVs=false)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463926)

Комментарий исходника

```
Update existing MeshDescription based on DynamicMesh. Assumes mesh topology has not changed.
Copies positions 
optionally, normals, tangents and UVs
```

<a id="sym-1464044"></a>

## FDynamicMeshToMeshDescription::UpdateAttributes

Source/Runtime/MeshConversion/Public/DynamicMeshToMeshDescription.h, строка 100 · prototype

```
void FDynamicMeshToMeshDescription::UpdateAttributes(const FDynamicMesh3 * MeshIn,FMeshDescription & MeshOut,bool bUpdateNormals,bool bUpdateTangents,bool bUpdateUVs)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463927)

Комментарий исходника

```
Update only attributes, assuming the mesh topology has not changed.  Does not touch positions.
NOTE: assumes the order of triangles in the MeshIn correspond to the ordering you'd get by iterating over triangles, on MeshOut
	  This matches conversion currently used in MeshDescriptionToDynamicMesh.cpp, but if that changes we will need to change this function to match!
 @param bUpdateNormals   Specifies if the normals should be transfered from the MeshIn PrimaryNormal overlay if it exists
 @param bUpdateTangents  Specifies if the tangent and bitangent sign should be populated from the MeshIn PrimaryTangents and PrimaryBiTangents. 
                         this requires the PrimaryNormals to exist as well. 
 @param bUpdateUVs       Specifices if the UV layers should be transfered from the MeshIn overlays.
```

<a id="sym-1464045"></a>

## FDynamicMeshToMeshDescription::UpdateTangents

Source/Runtime/MeshConversion/Public/DynamicMeshToMeshDescription.h, строка 109 · prototype

```
void FDynamicMeshToMeshDescription::UpdateTangents(const FDynamicMesh3 * MeshIn,FMeshDescription & MeshOut,const UE::Geometry::TMeshTangents<double> * SrcTangents)
```

Комментарий исходника

```
Use the TMeshTangents to update the Tangent and BinormalSign attributes of the MeshDescription, assuming mesh topology has not changed. Does not modify any other attributes.
 NOTE: this ignores any tangent or bitangent overlays on the MeshIn, and instead uses the tangent and bitangent information
       stored in the TMeshTangents
NOTE: assumes the order of triangles in the MeshIn correspond to the ordering you'd get by iterating over triangles, on MeshOut
	  This matches conversion currently used in MeshDescriptionToDynamicMesh.cpp, but if that changes we will need to change this function to match!
```

<a id="sym-1464046"></a>

## FDynamicMeshToMeshDescription::UpdateTangents

Source/Runtime/MeshConversion/Public/DynamicMeshToMeshDescription.h, строка 117 · prototype

```
void FDynamicMeshToMeshDescription::UpdateTangents(const FDynamicMesh3 * MeshIn,FMeshDescription & MeshOut)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463929)

Комментарий исходника

```
Use the MeshIn Overlays to update the Tangent and BinormalSign attributes of the MeshDescription, assuming mesh topology has not changed. Does not modify any other attributes.
NOTE: assumes the order of triangles in the MeshIn correspond to the ordering you'd get by iterating over triangles, on MeshOut
	  This matches conversion currently used in MeshDescriptionToDynamicMesh.cpp, but if that changes we will need to change this function to match!
```

<a id="sym-1464047"></a>

## FDynamicMeshToMeshDescription::UpdateVertexColors

Source/Runtime/MeshConversion/Public/DynamicMeshToMeshDescription.h, строка 125 · prototype

```
void FDynamicMeshToMeshDescription::UpdateVertexColors(const FDynamicMesh3 * MeshIn,FMeshDescription & MeshOut)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463930)

Комментарий исходника

```
Update only vertex colors, assuming the mesh topology has not changed.  Does not touch positions or other attributes.
NOTE: assumes the order of triangles in the MeshIn correspond to the ordering you'd get by iterating over triangles, on MeshOut
	  This matches conversion currently used in MeshDescriptionToDynamicMesh.cpp, but if that changes we will need to change this function to match!
```

<a id="sym-1464048"></a>

## FDynamicMeshToMeshDescription::Convert_NoAttributes

Source/Runtime/MeshConversion/Public/DynamicMeshToMeshDescription.h, строка 137 · prototype

```
void FDynamicMeshToMeshDescription::Convert_NoAttributes(const FDynamicMesh3 * MeshIn,FMeshDescription & MeshOut)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463936)

Комментарий исходника

```
Ignore any Attributes on input Mesh, calculate per-vertex normals and have MeshDescription compute tangents.
One VertexInstance per input vertex is generated
```

<a id="sym-1464049"></a>

## FDynamicMeshToMeshDescription::Convert_SharedInstances

Source/Runtime/MeshConversion/Public/DynamicMeshToMeshDescription.h, строка 146 · prototype

```
void FDynamicMeshToMeshDescription::Convert_SharedInstances(const FDynamicMesh3 * MeshIn,FMeshDescription & MeshOut)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463937)

Комментарий исходника

```
Convert while minimizing VertexInstance count, IE new VertexInstances are only created 
if a unique UV or Normal is required.

Note: This doesn't copy any tangents from the FDynamicMesh
Note: This conversion is not currently being used. It is unclear if all consumers of FMeshDescription can handle such shared vertex instances
```

<a id="sym-1464050"></a>

## FDynamicMeshToMeshDescription::Convert_NoSharedInstances

Source/Runtime/MeshConversion/Public/DynamicMeshToMeshDescription.h, строка 158 · prototype

```
void FDynamicMeshToMeshDescription::Convert_NoSharedInstances(const FDynamicMesh3 * MeshIn,FMeshDescription & MeshOut,bool bCopyTangents)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463939)

Комментарий исходника

```
Convert with no shared VertexInstances. A new VertexInstance is created for
each triangle vertex (ie corner). However vertex positions are shared and
the shared UVs structures are populated.

@param bCopyTangents - should tangent, bitangent overlays exist on the MeshIn, this will use them when producing the MeshDescription MeshOut

Note: Don't copy tangents if the resulting MeshDescription corresponds to a StaticMesh with autogenerated tangents
      in this case the MeshDescription is expected to have empty tangents.
```

<a id="sym-1464051"></a>

## FDynamicMeshToMeshDescription::ConvertPolygroupLayers

Source/Runtime/MeshConversion/Public/DynamicMeshToMeshDescription.h, строка 169 · prototype

```
void FDynamicMeshToMeshDescription::ConvertPolygroupLayers(const FDynamicMesh3 * MeshIn,FMeshDescription & MeshOut,const TArray<FTriangleID> & IndexToTriangleIDMap)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463946)

Комментарий исходника

```
Transfer PolygroupLayers from DynamicMesh AttributeSet to MeshDescription.
Will copy to existing MeshDescription TriangleAttribute<int32> if one with the same name exists.
Otherwise will register a new one.
```

<a id="sym-1464052"></a>

## FDynamicMeshToMeshDescription::ConvertWeightLayers

Source/Runtime/MeshConversion/Public/DynamicMeshToMeshDescription.h, строка 176 · prototype

```
void FDynamicMeshToMeshDescription::ConvertWeightLayers(const FDynamicMesh3 * MeshIn,FMeshDescription & MeshOut,const TArray<FVertexID> & IndexToVertexIDMap)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463948)

Комментарий исходника

```
Transfer WeightLayers from DynamicMesh AttributeSet to MeshDescription.
Will copy to existing MeshDescription VertexAttribute<float> if one with the same name exists.
Otherwise will register a new one.
```

<a id="sym-1464053"></a>

## FDynamicMeshToMeshDescription::ConvertTriangleAttributes

Source/Runtime/MeshConversion/Public/DynamicMeshToMeshDescription.h, строка 183 · prototype

```
UE_INTERNAL void FDynamicMeshToMeshDescription::ConvertTriangleAttributes(const FDynamicMesh3 * MeshIn,FMeshDescription & MeshOut,const TArray<FTriangleID> & IndexToTriangleIDMap)
```

Комментарий исходника

```
Transfer triangle label attributes from DynamicMesh AttributeSet to MeshDescription.
Will copy to existing MeshDescription TriangleAttribute<FName> if one with the same name exists.
Otherwise will register a new one.
```

<a id="sym-1464054"></a>

## FDynamicMeshToMeshDescription::ApplyVertexColorTransform

Source/Runtime/MeshConversion/Public/DynamicMeshToMeshDescription.h, строка 194 · prototype

```
void FDynamicMeshToMeshDescription::ApplyVertexColorTransform(FVector4f & Color) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463953)

Комментарий исходника

```
Applies an optional sRGB-to-Linear color transform on the input. The color transform
is controlled by ConversionOptions.bTransformVtxColorsSRGBToLinear.

The counterpart to this method is MeshDescriptionToDynamicMesh::ApplyVertexColorTransform
which will undo this color transformation when the MeshDescription is read back.

@param Color color to transform
```

<a id="sym-1464055"></a>

## FMeshConversionModule::StartupModule

Source/Runtime/MeshConversion/Public/MeshConversionModule.h, строка 14 · prototype

```
void FMeshConversionModule::StartupModule()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463954)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-1464056"></a>

## FMeshConversionModule::ShutdownModule

Source/Runtime/MeshConversion/Public/MeshConversionModule.h, строка 15 · prototype

```
void FMeshConversionModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463955)

<a id="sym-1464057"></a>

## FConversionToMeshDescriptionOptions::SetToVertexColorsOnly

Source/Runtime/MeshConversion/Public/MeshConversionOptions.h, строка 46 · function

```
void FConversionToMeshDescriptionOptions::SetToVertexColorsOnly()
```

AST · строки 46–50

```
48 Записывает в bSetPolyGroups значение bUpdatePositions = bUpdateNormals = bUpdateTangents = bUpdateUVs = false
49 Записывает в bUpdateVtxColors значение true
```

<a id="sym-1464058"></a>

## FMeshDescriptionTriangleMeshAdapter::FMeshDescriptionTriangleMeshAdapter

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 35 · function

```
FMeshDescriptionTriangleMeshAdapter::FMeshDescriptionTriangleMeshAdapter(const FMeshDescription * MeshIn)
```

AST · строки 35–43

```
35 Инициализирует — : Mesh(MeshIn)
37 Объявляет — FStaticMeshConstAttributes Attributes(*MeshIn);
38 Записывает в VertexPositions значение Attributes.GetVertexPositions()
39 Записывает в VertexInstanceNormals значение Attributes.GetVertexInstanceNormals()
40 Записывает в VertexInstanceUVs значение Attributes.GetVertexInstanceUVs()
41 Записывает в TriangleVertexInstanceIndices значение Attributes.GetTriangleVertexInstanceIndices().GetRawArray()
```

<a id="sym-1464059"></a>

## FMeshDescriptionTriangleMeshAdapter::SetBuildScale

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 45 · function

```
void FMeshDescriptionTriangleMeshAdapter::SetBuildScale(const FVector3d & BuildScaleIn,bool bScaleNormalsIn)
```

AST · строки 45–49

```
47 Записывает в BuildScale значение BuildScaleIn
48 Записывает в bScaleNormals значение bScaleNormalsIn
```

<a id="sym-1464060"></a>

## FMeshDescriptionTriangleMeshAdapter::IsTriangle

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 51 · function

```
bool FMeshDescriptionTriangleMeshAdapter::IsTriangle(int32 TID) const
```

AST · строки 51–54

```
53 Возвращает TID >= 0 && TID < Mesh->Triangles().Num()
```

<a id="sym-1464061"></a>

## FMeshDescriptionTriangleMeshAdapter::IsVertex

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 55 · function

```
bool FMeshDescriptionTriangleMeshAdapter::IsVertex(int32 VID) const
```

AST · строки 55–58

```
57 Возвращает VID >= 0 && VID < Mesh->Vertices().Num()
```

<a id="sym-1464062"></a>

## FMeshDescriptionTriangleMeshAdapter::MaxTriangleID

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 60 · function

```
int32 FMeshDescriptionTriangleMeshAdapter::MaxTriangleID() const
```

AST · строки 60–63

```
62 Возвращает Mesh->Triangles().Num()
```

<a id="sym-1464063"></a>

## FMeshDescriptionTriangleMeshAdapter::TriangleCount

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 64 · function

```
int32 FMeshDescriptionTriangleMeshAdapter::TriangleCount() const
```

AST · строки 64–67

```
66 Возвращает Mesh->Triangles().Num()
```

<a id="sym-1464064"></a>

## FMeshDescriptionTriangleMeshAdapter::MaxVertexID

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 68 · function

```
int32 FMeshDescriptionTriangleMeshAdapter::MaxVertexID() const
```

AST · строки 68–71

```
70 Возвращает Mesh->Vertices().Num()
```

<a id="sym-1464065"></a>

## FMeshDescriptionTriangleMeshAdapter::VertexCount

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 72 · function

```
int32 FMeshDescriptionTriangleMeshAdapter::VertexCount() const
```

AST · строки 72–75

```
74 Возвращает Mesh->Vertices().Num()
```

<a id="sym-1464066"></a>

## FMeshDescriptionTriangleMeshAdapter::GetChangeStamp

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 76 · function

```
uint64 FMeshDescriptionTriangleMeshAdapter::GetChangeStamp() const
```

AST · строки 76–81

```
80 Возвращает 1
```

<a id="sym-1464067"></a>

## FMeshDescriptionTriangleMeshAdapter::GetTriangle

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 82 · function

```
FIndex3i FMeshDescriptionTriangleMeshAdapter::GetTriangle(int32 IDValue) const
```

AST · строки 82–86

```
84 Объявляет — TArrayView<const FVertexID> TriVertIDs = Mesh->GetTriangleVertices(FTriangleID(IDValue));
85 Возвращает FIndex3i(TriVertIDs[0].GetValue(), TriVertIDs[1].GetValue(), TriVertIDs[2].GetValue())
```

<a id="sym-1464068"></a>

## FMeshDescriptionTriangleMeshAdapter::GetVertex

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 87 · function

```
FVector3d FMeshDescriptionTriangleMeshAdapter::GetVertex(int32 IDValue) const
```

AST · строки 87–91

```
89 Объявляет — const FVector3f& Position = VertexPositions[FVertexID(IDValue)];
90 Возвращает FVector3d(BuildScale.X * (double)Position.X, BuildScale.Y * (double)Position.Y, BuildScale.Z * (double)Position.Z)
```

<a id="sym-1464069"></a>

## FMeshDescriptionTriangleMeshAdapter::GetTriVertices

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 93 · function

```
void FMeshDescriptionTriangleMeshAdapter::GetTriVertices(int32 IDValue,FVector3d & V0,FVector3d & V1,FVector3d & V2) const
```

AST · строки 93–102

```
95 Объявляет — TArrayView<const FVertexID> TriVertIDs = Mesh->GetTriangleVertices(FTriangleID(IDValue));
96 Объявляет — const FVector3f& A = VertexPositions[TriVertIDs[0]];
97 Записывает в V0 значение FVector3d(BuildScale.X * (double)A.X, BuildScale.Y * (double)A.Y, BuildScale.Z * (double)A.Z)
98 Объявляет — const FVector3f& B = VertexPositions[TriVertIDs[1]];
99 Записывает в V1 значение FVector3d(BuildScale.X * (double)B.X, BuildScale.Y * (double)B.Y, BuildScale.Z * (double)B.Z)
100 Объявляет — const FVector3f& C = VertexPositions[TriVertIDs[2]];
101 Записывает в V2 значение FVector3d(BuildScale.X * (double)C.X, BuildScale.Y * (double)C.Y, BuildScale.Z * (double)C.Z)
```

<a id="sym-1464070"></a>

## FMeshDescriptionTriangleMeshAdapter::GetTriVertices

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 105 · function

```
void FMeshDescriptionTriangleMeshAdapter::GetTriVertices(int32 IDValue,VectorType & V0,VectorType & V1,VectorType & V2) const
```

AST · строки 105–114

```
107 Объявляет — TArrayView<const FVertexID> TriVertIDs = Mesh->GetTriangleVertices(FTriangleID(IDValue));
108 Объявляет — const FVector3f& A = VertexPositions[TriVertIDs[0]];
109 Записывает в V0 значение VectorType(BuildScale.X * (double)A.X, BuildScale.Y * (double)A.Y, BuildScale.Z * (double)A.Z)
110 Объявляет — const FVector3f& B = VertexPositions[TriVertIDs[1]];
111 Записывает в V1 значение VectorType(BuildScale.X * (double)B.X, BuildScale.Y * (double)B.Y, BuildScale.Z * (double)B.Z)
112 Объявляет — const FVector3f& C = VertexPositions[TriVertIDs[2]];
113 Записывает в V2 значение VectorType(BuildScale.X * (double)C.X, BuildScale.Y * (double)C.Y, BuildScale.Z * (double)C.Z)
```

<a id="sym-1464071"></a>

## FMeshDescriptionTriangleMeshAdapter::HasNormals

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 116 · function

```
bool FMeshDescriptionTriangleMeshAdapter::HasNormals() const
```

Возвращает результат VertexInstanceNormals.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает VertexInstanceNormals.IsValid()
```

<a id="sym-1464072"></a>

## FMeshDescriptionTriangleMeshAdapter::IsNormal

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 120 · function

```
bool FMeshDescriptionTriangleMeshAdapter::IsNormal(int32 NID) const
```

AST · строки 120–123

```
122 Возвращает HasNormals() && NID >= 0 && NID < NormalCount()
```

<a id="sym-1464073"></a>

## FMeshDescriptionTriangleMeshAdapter::MaxNormalID

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 124 · function

```
int32 FMeshDescriptionTriangleMeshAdapter::MaxNormalID() const
```

AST · строки 124–127

```
126 Возвращает HasNormals() ? VertexInstanceNormals.GetNumElements() : 0
```

<a id="sym-1464074"></a>

## FMeshDescriptionTriangleMeshAdapter::NormalCount

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 128 · function

```
int32 FMeshDescriptionTriangleMeshAdapter::NormalCount() const
```

AST · строки 128–131

```
130 Возвращает HasNormals() ? VertexInstanceNormals.GetNumElements() : 0
```

<a id="sym-1464075"></a>

## FMeshDescriptionTriangleMeshAdapter::GetNormal

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 134 · function

```
FVector3f FMeshDescriptionTriangleMeshAdapter::GetNormal(int32 IDValue) const
```

AST · строки 134–139

```
136 Объявляет — const FVector3f& InstanceNormal = VertexInstanceNormals[FVertexInstanceID(IDValue)];
137 Возвращает (!bScaleNormals) ? InstanceNormal : UE::Geometry::Normalized(FVector3f(InstanceNormal.X/BuildScale.X, InstanceNormal.Y/BuildScale.Y, InstanceNormal.Z/BuildScale.Z))
```

<a id="sym-1464076"></a>

## FMeshDescriptionTriangleMeshAdapter::GetTriNormals

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 143 · function

```
void FMeshDescriptionTriangleMeshAdapter::GetTriNormals(int32 TriId,VectorType & N0,VectorType & N1,VectorType & N2)
```

AST · строки 143–148

```
145 Записывает в N0 значение GetNormal(TriangleVertexInstanceIndices[TriId*3])
146 Записывает в N1 значение GetNormal(TriangleVertexInstanceIndices[TriId*3+1])
147 Записывает в N2 значение GetNormal(TriangleVertexInstanceIndices[TriId*3+2])
```

<a id="sym-1464077"></a>

## FMeshDescriptionTriangleMeshAdapter::HasUVs

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 150 · function

```
bool FMeshDescriptionTriangleMeshAdapter::HasUVs(const int32 UVLayer=0) const
```

AST · строки 150–153

```
152 Возвращает VertexInstanceUVs.IsValid() && Mesh && UVLayer >= 0 && UVLayer < Mesh->GetNumUVElementChannels()
```

<a id="sym-1464078"></a>

## FMeshDescriptionTriangleMeshAdapter::IsUV

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 154 · function

```
bool FMeshDescriptionTriangleMeshAdapter::IsUV(const int32 UVId) const
```

AST · строки 154–157

```
156 Возвращает HasUVs() && UVId >= 0 && UVId < UVCount()
```

<a id="sym-1464079"></a>

## FMeshDescriptionTriangleMeshAdapter::MaxUVID

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 158 · function

```
int32 FMeshDescriptionTriangleMeshAdapter::MaxUVID() const
```

AST · строки 158–161

```
160 Возвращает HasUVs() ? VertexInstanceUVs.GetNumElements() : 0
```

<a id="sym-1464080"></a>

## FMeshDescriptionTriangleMeshAdapter::UVCount

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 162 · function

```
int32 FMeshDescriptionTriangleMeshAdapter::UVCount() const
```

AST · строки 162–165

```
164 Возвращает HasUVs() ? VertexInstanceUVs.GetNumElements() : 0
```

<a id="sym-1464081"></a>

## FMeshDescriptionTriangleMeshAdapter::GetUV

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 168 · function

```
FVector2f FMeshDescriptionTriangleMeshAdapter::GetUV(const int32 IDValue,const int32 UVLayer) const
```

AST · строки 168–171

```
170 Возвращает VertexInstanceUVs.Get(FVertexInstanceID(IDValue), UVLayer)
```

<a id="sym-1464082"></a>

## FMeshDescriptionTriangleMeshAdapter::GetTriUVs

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 175 · function

```
void FMeshDescriptionTriangleMeshAdapter::GetTriUVs(const int32 TriId,const int32 UVLayer,VectorType & UV0,VectorType & UV1,VectorType & UV2)
```

AST · строки 175–180

```
177 Записывает в UV0 значение GetUV(TriangleVertexInstanceIndices[TriId*3], UVLayer)
178 Записывает в UV1 значение GetUV(TriangleVertexInstanceIndices[TriId*3+1], UVLayer)
179 Записывает в UV2 значение GetUV(TriangleVertexInstanceIndices[TriId*3+2], UVLayer)
```

<a id="sym-1464083"></a>

## FMeshDescriptionEditableTriangleMeshAdapter::FMeshDescriptionEditableTriangleMeshAdapter

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 197 · function

```
FMeshDescriptionEditableTriangleMeshAdapter::FMeshDescriptionEditableTriangleMeshAdapter(FMeshDescription * MeshIn)
```

AST · строки 197–202

```
197 Инициализирует — : Mesh(MeshIn)
199 Объявляет — FStaticMeshAttributes Attributes(*MeshIn);
200 Записывает в VertexPositions значение Attributes.GetVertexPositions()
201 Записывает в VertexInstanceNormals значение Attributes.GetVertexInstanceNormals()
```

<a id="sym-1464084"></a>

## FMeshDescriptionEditableTriangleMeshAdapter::IsTriangle

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 204 · function

```
bool FMeshDescriptionEditableTriangleMeshAdapter::IsTriangle(int32 TID) const
```

AST · строки 204–207

```
206 Возвращает TID >= 0 && TID < Mesh->Triangles().Num()
```

<a id="sym-1464085"></a>

## FMeshDescriptionEditableTriangleMeshAdapter::IsVertex

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 208 · function

```
bool FMeshDescriptionEditableTriangleMeshAdapter::IsVertex(int32 VID) const
```

AST · строки 208–211

```
210 Возвращает VID >= 0 && VID < Mesh->Vertices().Num()
```

<a id="sym-1464086"></a>

## FMeshDescriptionEditableTriangleMeshAdapter::MaxTriangleID

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 213 · function

```
int32 FMeshDescriptionEditableTriangleMeshAdapter::MaxTriangleID() const
```

AST · строки 213–216

```
215 Возвращает Mesh->Triangles().Num()
```

<a id="sym-1464087"></a>

## FMeshDescriptionEditableTriangleMeshAdapter::TriangleCount

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 217 · function

```
int32 FMeshDescriptionEditableTriangleMeshAdapter::TriangleCount() const
```

AST · строки 217–220

```
219 Возвращает Mesh->Triangles().Num()
```

<a id="sym-1464088"></a>

## FMeshDescriptionEditableTriangleMeshAdapter::MaxVertexID

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 221 · function

```
int32 FMeshDescriptionEditableTriangleMeshAdapter::MaxVertexID() const
```

AST · строки 221–224

```
223 Возвращает Mesh->Vertices().Num()
```

<a id="sym-1464089"></a>

## FMeshDescriptionEditableTriangleMeshAdapter::VertexCount

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 225 · function

```
int32 FMeshDescriptionEditableTriangleMeshAdapter::VertexCount() const
```

AST · строки 225–228

```
227 Возвращает Mesh->Vertices().Num()
```

<a id="sym-1464090"></a>

## FMeshDescriptionEditableTriangleMeshAdapter::GetChangeStamp

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 229 · function

```
uint64 FMeshDescriptionEditableTriangleMeshAdapter::GetChangeStamp() const
```

AST · строки 229–234

```
233 Возвращает 1
```

<a id="sym-1464091"></a>

## FMeshDescriptionEditableTriangleMeshAdapter::GetTriangle

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 235 · function

```
FIndex3i FMeshDescriptionEditableTriangleMeshAdapter::GetTriangle(int32 IDValue) const
```

AST · строки 235–239

```
237 Объявляет — TArrayView<const FVertexID> TriVertIDs = Mesh->GetTriangleVertices(FTriangleID(IDValue));
238 Возвращает FIndex3i(TriVertIDs[0].GetValue(), TriVertIDs[1].GetValue(), TriVertIDs[2].GetValue())
```

<a id="sym-1464092"></a>

## FMeshDescriptionEditableTriangleMeshAdapter::GetVertex

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 240 · function

```
FVector3d FMeshDescriptionEditableTriangleMeshAdapter::GetVertex(int32 IDValue) const
```

AST · строки 240–243

```
242 Возвращает FVector3d(VertexPositions[FVertexID(IDValue)])
```

<a id="sym-1464093"></a>

## FMeshDescriptionEditableTriangleMeshAdapter::SetVertex

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 244 · function

```
void FMeshDescriptionEditableTriangleMeshAdapter::SetVertex(int32 IDValue,const FVector3d & NewPos)
```

AST · строки 244–247

```
246 Записывает в VertexPositions[FVertexID(IDValue)] значение (FVector3f)NewPos
```

<a id="sym-1464094"></a>

## FMeshDescriptionEditableTriangleMeshAdapter::GetTriVertices

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 249 · function

```
void FMeshDescriptionEditableTriangleMeshAdapter::GetTriVertices(int32 IDValue,FVector3d & V0,FVector3d & V1,FVector3d & V2) const
```

AST · строки 249–255

```
251 Объявляет — TArrayView<const FVertexID> TriVertIDs = Mesh->GetTriangleVertices(FTriangleID(IDValue));
252 Записывает в V0 значение FVector3d(VertexPositions[TriVertIDs[0]])
253 Записывает в V1 значение FVector3d(VertexPositions[TriVertIDs[1]])
254 Записывает в V2 значение FVector3d(VertexPositions[TriVertIDs[2]])
```

<a id="sym-1464095"></a>

## FMeshDescriptionEditableTriangleMeshAdapter::HasNormals

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 258 · function

```
bool FMeshDescriptionEditableTriangleMeshAdapter::HasNormals() const
```

Возвращает результат VertexInstanceNormals.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает VertexInstanceNormals.IsValid()
```

<a id="sym-1464096"></a>

## FMeshDescriptionEditableTriangleMeshAdapter::IsNormal

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 262 · function

```
bool FMeshDescriptionEditableTriangleMeshAdapter::IsNormal(int32 NID) const
```

AST · строки 262–265

```
264 Возвращает HasNormals() && NID >= 0 && NID < NormalCount()
```

<a id="sym-1464097"></a>

## FMeshDescriptionEditableTriangleMeshAdapter::MaxNormalID

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 266 · function

```
int32 FMeshDescriptionEditableTriangleMeshAdapter::MaxNormalID() const
```

AST · строки 266–269

```
268 Возвращает HasNormals() ? VertexInstanceNormals.GetNumElements() : 0
```

<a id="sym-1464098"></a>

## FMeshDescriptionEditableTriangleMeshAdapter::NormalCount

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 270 · function

```
int32 FMeshDescriptionEditableTriangleMeshAdapter::NormalCount() const
```

AST · строки 270–273

```
272 Возвращает HasNormals() ? VertexInstanceNormals.GetNumElements() : 0
```

<a id="sym-1464099"></a>

## FMeshDescriptionEditableTriangleMeshAdapter::GetNormal

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 274 · function

```
FVector3f FMeshDescriptionEditableTriangleMeshAdapter::GetNormal(int32 IDValue) const
```

AST · строки 274–277

```
276 Возвращает FVector3f(VertexInstanceNormals[FVertexInstanceID(IDValue)])
```

<a id="sym-1464100"></a>

## FMeshDescriptionEditableTriangleMeshAdapter::SetNormal

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 278 · function

```
void FMeshDescriptionEditableTriangleMeshAdapter::SetNormal(int32 IDValue,const FVector3f & Normal)
```

AST · строки 278–281

```
280 Записывает в VertexInstanceNormals[FVertexInstanceID(IDValue)] значение Normal
```

<a id="sym-1464101"></a>

## FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 293 · function

```
FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd(const FMeshDescription * MeshIn)
```

AST · строки 293–304

```
293 Инициализирует — : ParentAdapter(MeshIn)
295 Записывает в IsTriangle значение [this](int index) { return ParentAdapter.IsTriangle(index);}
296 Записывает в IsVertex значение [this](int index) { return ParentAdapter.IsVertex(index); }
297 Записывает в MaxTriangleID значение [this]() { return ParentAdapter.MaxTriangleID();}
298 Записывает в MaxVertexID значение [this]() { return ParentAdapter.MaxVertexID();}
299 Записывает в TriangleCount значение [this]() { return ParentAdapter.TriangleCount();}
300 Записывает в VertexCount значение [this]() { return ParentAdapter.VertexCount();}
301 Записывает в GetChangeStamp значение [this]() { return ParentAdapter.GetChangeStamp();}
302 Записывает в GetTriangle значение [this](int32 TriangleID) { return ParentAdapter.GetTriangle(TriangleID); }
303 Записывает в GetVertex значение [this](int32 VertexID) { return ParentAdapter.GetVertex(VertexID); }
```

<a id="sym-1464102"></a>

## FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300102

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 295 · function

```
FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300102(int index)
```

Лямбда AST · строки 295–295

```
295 Захват лямбды — [this]
295 Возвращает ParentAdapter.IsTriangle(index)
```

<a id="sym-1464103"></a>

## FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300202

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 296 · function

```
FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300202(int index)
```

Лямбда AST · строки 296–296

```
296 Захват лямбды — [this]
296 Возвращает ParentAdapter.IsVertex(index)
```

<a id="sym-1464104"></a>

## FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300302

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 297 · function

```
FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300302()
```

Лямбда AST · строки 297–297

```
297 Захват лямбды — [this]
297 Возвращает ParentAdapter.MaxTriangleID()
```

<a id="sym-1464105"></a>

## FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300402

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 298 · function

```
FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300402()
```

Лямбда AST · строки 298–298

```
298 Захват лямбды — [this]
298 Возвращает ParentAdapter.MaxVertexID()
```

<a id="sym-1464106"></a>

## FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300502

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 299 · function

```
FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300502()
```

Лямбда AST · строки 299–299

```
299 Захват лямбды — [this]
299 Возвращает ParentAdapter.TriangleCount()
```

<a id="sym-1464107"></a>

## FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300602

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 300 · function

```
FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300602()
```

Лямбда AST · строки 300–300

```
300 Захват лямбды — [this]
300 Возвращает ParentAdapter.VertexCount()
```

<a id="sym-1464108"></a>

## FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300702

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 301 · function

```
FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300702()
```

Лямбда AST · строки 301–301

```
301 Захват лямбды — [this]
301 Возвращает ParentAdapter.GetChangeStamp()
```

<a id="sym-1464109"></a>

## FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300802

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 302 · function

```
FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300802(int32 TriangleID)
```

Лямбда AST · строки 302–302

```
302 Захват лямбды — [this]
302 Возвращает ParentAdapter.GetTriangle(TriangleID)
```

<a id="sym-1464110"></a>

## FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300902

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 303 · function

```
FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300902(int32 VertexID)
```

Лямбда AST · строки 303–303

```
303 Захват лямбды — [this]
303 Возвращает ParentAdapter.GetVertex(VertexID)
```

<a id="sym-1464111"></a>

## FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 306 · function

```
FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd(FMeshDescriptionTriangleMeshAdapter ParentAdapterIn)
```

AST · строки 306–317

```
306 Инициализирует — : ParentAdapter(ParentAdapterIn)
308 Записывает в IsTriangle значение [this](int index) { return ParentAdapter.IsTriangle(index);}
309 Записывает в IsVertex значение [this](int index) { return ParentAdapter.IsVertex(index); }
310 Записывает в MaxTriangleID значение [this]() { return ParentAdapter.MaxTriangleID();}
311 Записывает в MaxVertexID значение [this]() { return ParentAdapter.MaxVertexID();}
312 Записывает в TriangleCount значение [this]() { return ParentAdapter.TriangleCount();}
313 Записывает в VertexCount значение [this]() { return ParentAdapter.VertexCount();}
314 Записывает в GetChangeStamp значение [this]() { return ParentAdapter.GetChangeStamp();}
315 Записывает в GetTriangle значение [this](int32 TriangleID) { return ParentAdapter.GetTriangle(TriangleID); }
316 Записывает в GetVertex значение [this](int32 VertexID) { return ParentAdapter.GetVertex(VertexID); }
```

<a id="sym-1464112"></a>

## FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300a02

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 308 · function

```
FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300a02(int index)
```

Лямбда AST · строки 308–308

```
308 Захват лямбды — [this]
308 Возвращает ParentAdapter.IsTriangle(index)
```

<a id="sym-1464113"></a>

## FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300b02

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 309 · function

```
FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300b02(int index)
```

Лямбда AST · строки 309–309

```
309 Захват лямбды — [this]
309 Возвращает ParentAdapter.IsVertex(index)
```

<a id="sym-1464114"></a>

## FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300c02

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 310 · function

```
FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300c02()
```

Лямбда AST · строки 310–310

```
310 Захват лямбды — [this]
310 Возвращает ParentAdapter.MaxTriangleID()
```

<a id="sym-1464115"></a>

## FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300d02

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 311 · function

```
FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300d02()
```

Лямбда AST · строки 311–311

```
311 Захват лямбды — [this]
311 Возвращает ParentAdapter.MaxVertexID()
```

<a id="sym-1464116"></a>

## FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300e02

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 312 · function

```
FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300e02()
```

Лямбда AST · строки 312–312

```
312 Захват лямбды — [this]
312 Возвращает ParentAdapter.TriangleCount()
```

<a id="sym-1464117"></a>

## FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300f02

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 313 · function

```
FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a300f02()
```

Лямбда AST · строки 313–313

```
313 Захват лямбды — [this]
313 Возвращает ParentAdapter.VertexCount()
```

<a id="sym-1464118"></a>

## FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a301002

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 314 · function

```
FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a301002()
```

Лямбда AST · строки 314–314

```
314 Захват лямбды — [this]
314 Возвращает ParentAdapter.GetChangeStamp()
```

<a id="sym-1464119"></a>

## FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a301102

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 315 · function

```
FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a301102(int32 TriangleID)
```

Лямбда AST · строки 315–315

```
315 Захват лямбды — [this]
315 Возвращает ParentAdapter.GetTriangle(TriangleID)
```

<a id="sym-1464120"></a>

## FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a301202

Source/Runtime/MeshConversion/Public/MeshDescriptionAdapter.h, строка 316 · function

```
FMeshDescriptionMeshAdapterd::FMeshDescriptionMeshAdapterd::__anone5702a301202(int32 VertexID)
```

Лямбда AST · строки 316–316

```
316 Захват лямбды — [this]
316 Возвращает ParentAdapter.GetVertex(VertexID)
```

<a id="sym-1464121"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 17 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-1464122"></a>

## FMeshDescriptionBuilder::SetMeshDescription

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 37 · prototype

```
void FMeshDescriptionBuilder::SetMeshDescription(FMeshDescription * Description)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463956)

<a id="sym-1464123"></a>

## FMeshDescriptionBuilder::ReserveNewVertices

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 40 · prototype

```
void FMeshDescriptionBuilder::ReserveNewVertices(int32 Count)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463958)

Комментарий исходника

```
Pre-allocate space in the mesh description
```

<a id="sym-1464124"></a>

## FMeshDescriptionBuilder::AppendVertex

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 43 · prototype

```
FVertexID FMeshDescriptionBuilder::AppendVertex(const FVector & Position)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463959)

Комментарий исходника

```
Append vertex and return new vertex ID
```

<a id="sym-1464125"></a>

## FMeshDescriptionBuilder::AppendVertexWithId

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 46 · prototype

```
FVertexID FMeshDescriptionBuilder::AppendVertexWithId(int32 NewVertexID,const FVector & Position)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463960)

Комментарий исходника

```
Append vertex with a specific ID and return it
```

<a id="sym-1464126"></a>

## FMeshDescriptionBuilder::GetPosition

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 49 · prototype

```
FVector FMeshDescriptionBuilder::GetPosition(const FVertexID & VertexID)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463968)

Комментарий исходника

```
Return position of vertex
```

<a id="sym-1464127"></a>

## FMeshDescriptionBuilder::GetPosition

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 52 · prototype

```
FVector FMeshDescriptionBuilder::GetPosition(const FVertexInstanceID & InstanceID)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463969)

Комментарий исходника

```
Return position of vertex parent of instance
```

<a id="sym-1464128"></a>

## FMeshDescriptionBuilder::SetPosition

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 55 · prototype

```
void FMeshDescriptionBuilder::SetPosition(const FVertexID & VertexID,const FVector & NewPosition)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463967)

Комментарий исходника

```
Set the position of a vertex
```

<a id="sym-1464129"></a>

## FMeshDescriptionBuilder::SetNumUVLayers

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 58 · prototype

```
void FMeshDescriptionBuilder::SetNumUVLayers(int32 NumUVLayers)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463973)

Комментарий исходника

```
Set the number of UV layers
```

<a id="sym-1464130"></a>

## FMeshDescriptionBuilder::ReserveNewUVs

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 61 · prototype

```
void FMeshDescriptionBuilder::ReserveNewUVs(int32 Count,int UVLayerIndex)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463964)

Комментарий исходника

```
Pre-allocate space in the mesh description for UVs in the indicated UVLayer
```

<a id="sym-1464131"></a>

## FMeshDescriptionBuilder::AppendUV

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 64 · prototype

```
FUVID FMeshDescriptionBuilder::AppendUV(const FVector2D & UVvalue,int32 UVLayerIndex)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463965)

Комментарий исходника

```
Append a UV 'vertex' and return a new UV ID
```

<a id="sym-1464132"></a>

## FMeshDescriptionBuilder::AppendInstance

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 67 · prototype

```
FVertexInstanceID FMeshDescriptionBuilder::AppendInstance(const FVertexID & VertexID)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463963)

Комментарий исходника

```
Append new vertex instance and return ID
```

<a id="sym-1464133"></a>

## FMeshDescriptionBuilder::SetInstanceUV

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 74 · prototype

```
void FMeshDescriptionBuilder::SetInstanceUV(const FVertexInstanceID & InstanceID,const FVector2D & InstanceUV,int32 UVLayerIndex=0)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463972)

Комментарий исходника

```
Set the UV of a vertex instance.
Note: this generally shouldn't be called directly because it alters the instance UVs but not the shared UVs
When setting UVs use AppendUVTriangle
```

<a id="sym-1464134"></a>

## FMeshDescriptionBuilder::SetInstanceNormal

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 77 · prototype

```
void FMeshDescriptionBuilder::SetInstanceNormal(const FVertexInstanceID & InstanceID,const FVector & Normal)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463970)

Комментарий исходника

```
Set the Normal of a vertex instance
```

<a id="sym-1464135"></a>

## FMeshDescriptionBuilder::SetInstanceTangentSpace

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 80 · prototype

```
void FMeshDescriptionBuilder::SetInstanceTangentSpace(const FVertexInstanceID & InstanceID,const FVector & Normal,const FVector & Tangent,float Sign)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463971)

Комментарий исходника

```
Set the full tangent space of a vertex instance, this is stored as a vec3 normal, vec3 tangent, and a bitangent sign
```

<a id="sym-1464136"></a>

## FMeshDescriptionBuilder::SetInstanceColor

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 83 · prototype

```
void FMeshDescriptionBuilder::SetInstanceColor(const FVertexInstanceID & InstanceID,const FVector4f & Color)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463974)

Комментарий исходника

```
Set the Color of a vertex instance
```

<a id="sym-1464137"></a>

## FMeshDescriptionBuilder::EnablePolyGroups

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 86 · prototype

```
void FMeshDescriptionBuilder::EnablePolyGroups()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463957)

Комментарий исходника

```
Enable per-triangle integer attribute named PolyTriGroups
```

<a id="sym-1464138"></a>

## FMeshDescriptionBuilder::SetPolyGroupID

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 89 · prototype

```
void FMeshDescriptionBuilder::SetPolyGroupID(const FTriangleID & TriangleID,int GroupID)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463978)

Комментарий исходника

```
Set the PolyTriGroups attribute value to a specific GroupID for a Triangle
```

<a id="sym-1464139"></a>

## FMeshDescriptionBuilder::AppendUVTriangle

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 92 · prototype

```
void FMeshDescriptionBuilder::AppendUVTriangle(const FTriangleID & TriangleID,const FUVID UVverterxID0,const FUVID UVvertexID1,const FUVID UVvertexID2,int32 UVLayerIndex)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463966)

Комментарий исходника

```
Append a UV triangle to the specified UV layer. This will use both shared and per-instance UV storage
```

<a id="sym-1464140"></a>

## FMeshDescriptionBuilder::AppendTriangle

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 95 · prototype

```
FTriangleID FMeshDescriptionBuilder::AppendTriangle(const FVertexID & Vertex0,const FVertexID & Vertex1,const FVertexID & Vertex2,const FPolygonGroupID & PolygonGroup)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463962)

Комментарий исходника

```
Append a triangle to the mesh with the given PolygonGroup ID
```

<a id="sym-1464141"></a>

## FMeshDescriptionBuilder::AppendTriangle

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 99 · prototype

```
FTriangleID FMeshDescriptionBuilder::AppendTriangle(const FVertexID * Triangle,const FPolygonGroupID & PolygonGroup)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463975)

Комментарий исходника

```
Append a triangle to the mesh with the given PolygonGroup ID
```

<a id="sym-1464142"></a>

## FMeshDescriptionBuilder::AppendTriangle

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 105 · prototype

```
FTriangleID FMeshDescriptionBuilder::AppendTriangle(const FVertexInstanceID & Instance0,const FVertexInstanceID & Instance1,const FVertexInstanceID & Instance2,const FPolygonGroupID & PolygonGroup)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463977)

Комментарий исходника

```
Append a triangle to the mesh using the given vertex instances and PolygonGroup ID
```

<a id="sym-1464143"></a>

## FMeshDescriptionBuilder::AppendPolygon

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 111 · prototype

```
FPolygonID FMeshDescriptionBuilder::AppendPolygon(const TArray<FVertexID> & Vertices,const FPolygonGroupID & PolygonGroup)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463976)

Комментарий исходника

```
Append an arbitrary polygon to the mesh with the given PolygonGroup ID
Unique Vertex instances will be created for each polygon-vertex.
```

<a id="sym-1464144"></a>

## FMeshDescriptionBuilder::AppendPolygonGroup

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 119 · prototype

```
FPolygonGroupID FMeshDescriptionBuilder::AppendPolygonGroup(FName MaterialSlotName=NAME_None)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463961)

Комментарий исходника

```
Create a new MeshDescription PolygonGroup and return it's ID.
PolygonGroups are not the same as Polygroups, they essentially represent
Mesh Sections, which then reference Material Slots, etc
```

<a id="sym-1464145"></a>

## FMeshDescriptionBuilder::SetVertexAttributeValue

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 126 · function

```
void FMeshDescriptionBuilder::SetVertexAttributeValue(FName AttributeName,FVertexID VertexID,const T & Value)
```

AST · строки 126–136

```
128 Объявляет — TAttributesSet<FVertexID>& VertexAttributes = MeshDescription->VertexAttributes();
130 Если (!VertexAttributes.GetAttributesRef<T>(AttributeName).IsValid())
132   Вызывает VertexAttributes.RegisterAttribute<T>(AttributeName)
135 Вызывает VertexAttributes.GetAttributesRef<T>(AttributeName).Set(VertexID, Value)
```

<a id="sym-1464146"></a>

## FMeshDescriptionBuilder::SetAllEdgesHardness

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 139 · prototype

```
void FMeshDescriptionBuilder::SetAllEdgesHardness(bool bHard)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463980)

Комментарий исходника

```
Set MeshAttribute::Edge::IsHard to true for all edges
```

<a id="sym-1464147"></a>

## FMeshDescriptionBuilder::Translate

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 142 · prototype

```
void FMeshDescriptionBuilder::Translate(const FVector & Translation)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463979)

Комментарий исходника

```
Translate the MeshDescription vertex positions
```

<a id="sym-1464148"></a>

## FMeshDescriptionBuilder::ComputeBoundingBox

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 146 · prototype

```
FBox FMeshDescriptionBuilder::ComputeBoundingBox() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463981)

Комментарий исходника

```
Return the current bounding box of the mesh
```

<a id="sym-1464149"></a>

## FMeshDescriptionBuilder::SuspendMeshDescriptionIndexing

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 149 · prototype

```
void FMeshDescriptionBuilder::SuspendMeshDescriptionIndexing()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463982)

Комментарий исходника

```
Disable the construction of secondary data structures in the mesh description
```

<a id="sym-1464150"></a>

## FMeshDescriptionBuilder::ResumeMeshDescriptionIndexing

Source/Runtime/MeshConversion/Public/MeshDescriptionBuilder.h, строка 152 · prototype

```
void FMeshDescriptionBuilder::ResumeMeshDescriptionIndexing()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463983)

Комментарий исходника

```
Enable the construction of secondary data structures in the mesh description
```

<a id="sym-1464151"></a>

## PREDECLARE_GEOMETRY

Source/Runtime/MeshConversion/Public/MeshDescriptionToDynamicMesh.h, строка 13 · prototype

```
PREDECLARE_GEOMETRY(template<typename RealType> class TMeshTangents)
```

[Одноимённые определения макроса](macros.md#macro-1653)

Комментарий исходника

```
predeclare tangents template
```

<a id="sym-1464152"></a>

## FMeshDescriptionToDynamicMesh::SetPolygonGroupToMaterialIndexMap

Source/Runtime/MeshConversion/Public/MeshDescriptionToDynamicMesh.h, строка 60 · function

```
void FMeshDescriptionToDynamicMesh::SetPolygonGroupToMaterialIndexMap(const TArray<int32> & PolygonGroupToMaterialIndexMapIn)
```

Выполняет присваивание PolygonGroupToMaterialIndexMap из PolygonGroupToMaterialIndexMapIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–63

```
62 Записывает в PolygonGroupToMaterialIndexMap значение PolygonGroupToMaterialIndexMapIn
```

<a id="sym-1464153"></a>

## FMeshDescriptionToDynamicMesh::Convert

Source/Runtime/MeshConversion/Public/MeshDescriptionToDynamicMesh.h, строка 107 · prototype

```
void FMeshDescriptionToDynamicMesh::Convert(const FMeshDescription * MeshIn,FDynamicMesh3 & MeshOut,bool bCopyTangents=false)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463999)

Комментарий исходника

```
Default conversion of MeshDescription to DynamicMesh
@param bCopyTangents  - if bDisableAttributes is false, this requests the tangent plane vectors (tangent and bitangent) 
                         be stored as overlays in the MeshOut DynamicAttributeSet, provided they exist on the MeshIn
```

<a id="sym-1464154"></a>

## FMeshDescriptionToDynamicMesh::CopyTangents

Source/Runtime/MeshConversion/Public/MeshDescriptionToDynamicMesh.h, строка 113 · prototype

```
void FMeshDescriptionToDynamicMesh::CopyTangents(const FMeshDescription * SourceMesh,const FDynamicMesh3 * TargetMesh,UE::Geometry::TMeshTangents<float> * TangentsOut)
```

Комментарий исходника

```
Copy tangents from MeshDescription to a FMeshTangents instance.
@warning Convert() must have been used to create the TargetMesh before calling this function
```

<a id="sym-1464155"></a>

## FMeshDescriptionToDynamicMesh::CopyTangents

Source/Runtime/MeshConversion/Public/MeshDescriptionToDynamicMesh.h, строка 119 · prototype

```
void FMeshDescriptionToDynamicMesh::CopyTangents(const FMeshDescription * SourceMesh,const FDynamicMesh3 * TargetMesh,UE::Geometry::TMeshTangents<double> * TangentsOut)
```

Комментарий исходника

```
Copy tangents from MeshDescription to a FMeshTangents instance.
@warning Convert() must have been used to create the TargetMesh before calling this function
```

<a id="sym-1464156"></a>

## FMeshDescriptionToDynamicMesh::ApplyVertexColorTransform

Source/Runtime/MeshConversion/Public/MeshDescriptionToDynamicMesh.h, строка 131 · prototype

```
void FMeshDescriptionToDynamicMesh::ApplyVertexColorTransform(FVector4f & Color) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464022)

Комментарий исходника

```
Applies an optional Linear-to-sRGB color transform on the input. The color transform
is controlled by bTransformVtxColorsLinearToSRGB.

This is the counterpart to DynamicMeshToMeshDescription::ApplyVertexColorTransform to
undo an applied sRGB-to-Linear transformation when the MeshDescription was built.

@param Color color to transform
```

<a id="sym-1464157"></a>

## UE::Geometry::FMeshDescriptionUVsToDynamicMesh::GetNumUVLayers

Source/Runtime/MeshConversion/Public/MeshDescriptionUVsToDynamicMesh.h, строка 39 · prototype

```
int32 UE::Geometry::FMeshDescriptionUVsToDynamicMesh::GetNumUVLayers(const FMeshDescription * InputMeshDescription) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464030)

<a id="sym-1464158"></a>

## UE::Geometry::FMeshDescriptionUVsToDynamicMesh::GetUVMesh

Source/Runtime/MeshConversion/Public/MeshDescriptionUVsToDynamicMesh.h, строка 43 · prototype

```
TSharedPtr<FDynamicMesh3> UE::Geometry::FMeshDescriptionUVsToDynamicMesh::GetUVMesh(const FMeshDescription * InputMeshDescription)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464031)

Комментарий исходника

```
TODO: The conversion function forward to a dynamic mesh should be made to produce maps
similar to MeshDescriptionToDynamicMesh, which is why this is not a const function.
```

<a id="sym-1464159"></a>

## UE::Geometry::FMeshDescriptionUVsToDynamicMesh::BakeBackUVsFromUVMesh

Source/Runtime/MeshConversion/Public/MeshDescriptionUVsToDynamicMesh.h, строка 45 · prototype

```
void UE::Geometry::FMeshDescriptionUVsToDynamicMesh::BakeBackUVsFromUVMesh(const FDynamicMesh3 * DynamicUVMesh,FMeshDescription * OutputMeshDescription) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464034)

<a id="sym-1464160"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::FSkeletalMeshLODRenderDataMeshAdapter

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 34 · function

```
FSkeletalMeshLODRenderDataMeshAdapter::FSkeletalMeshLODRenderDataMeshAdapter()
```

AST · строки 34–38

```
35 Инициализирует — : Mesh(nullptr) , NumTriangles(0)
37 Пустое тело функции.
```

<a id="sym-1464161"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::FSkeletalMeshLODRenderDataMeshAdapter

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 41 · function

```
FSkeletalMeshLODRenderDataMeshAdapter::FSkeletalMeshLODRenderDataMeshAdapter(const FSkeletalMeshLODRenderData * MeshIn)
```

AST · строки 41–89

```
42 Инициализирует — : Mesh(MeshIn) , NumTriangles(0)
45 Если (MeshIn)
47   Вызывает TriangleOffsetArray.Reserve(MeshIn->RenderSections.Num() + 1)
48   Вызывает ValidSections.Reserve(MeshIn->RenderSections.Num())
50   Перебор — for (const FSkelMeshRenderSection& Section : MeshIn->RenderSections)
52     Вызывает TriangleOffsetArray.Add(NumTriangles)
53     Обновляет NumTriangles операцией += с Section.NumTriangles
54     Вызывает ValidSections.Add(&Section)
57   Вызывает TriangleOffsetArray.Add(NumTriangles)
59   Вызывает MeshIn->MultiSizeIndexContainer.GetIndexBuffer(SrcIndexBuffer)
61   Объявляет — const FSkinWeightVertexBuffer* SkinWeightBuffer = &MeshIn->SkinWeightVertexBuffer;
62   Объявляет — const bool bSkinWeightsValid = SkinWeightBuffer->GetDataVertexBuffer() && SkinWeightBuffer->GetDataVertexBuffer()->IsInitialized() && SkinWeightBuffer->GetDataVertexBuffer()->GetNumVertices() > 0;
63   Если (bSkinWeightsValid)
65     Объявляет — const int32 NumVerts = Mesh && Mesh->StaticVertexBuffers.PositionVertexBuffer.GetAllowCPUAccess() ? Mesh->GetNumVertices() : 0;
67     Вызывает SkinWeights.Reserve(NumVerts)
68     Перебор — for (const FSkelMeshRenderSection& Section : MeshIn->RenderSections)
70       Объявляет — const int32 BaseVertexIndex = static_cast<int32>(Section.BaseVertexIndex);
71       Объявляет — const int32 NumSectionVtx = static_cast<int32>(Section.NumVertices);
72       Цикл — for (int32 VtxIndex = BaseVertexIndex; VtxIndex < NumSectionVtx + BaseVertexIndex; ++VtxIndex)
74         Объявляет — FSkinWeightInfo SrcWeights = SkinWeightBuffer->GetVertexSkinWeights(VtxIndex);
76         Цикл — for (int32 Idx = 0; Idx < MAX_TOTAL_INFLUENCES; ++Idx)
78           Объявляет — const int32 SectionBoneIdx = static_cast<int32>(SrcWeights.InfluenceBones[Idx]);
79           Если (ensure(SectionBoneIdx < Section.BoneMap.Num()))
81             Записывает в SrcWeights.InfluenceBones[Idx] значение Section.BoneMap[SectionBoneIdx]
84         Вызывает SkinWeights.Add(SrcWeights)
```

<a id="sym-1464162"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::SetBuildScale

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 91 · function

```
void FSkeletalMeshLODRenderDataMeshAdapter::SetBuildScale(const FVector3d & BuildScaleIn,bool bScaleNormalsIn)
```

AST · строки 91–96

```
93 Записывает в BuildScale значение BuildScaleIn
94 Записывает в InvBuildScale значение UE::Geometry::FTransformSRT3d::GetSafeScaleReciprocal(BuildScaleIn)
95 Записывает в bScaleNormals значение bScaleNormalsIn
```

<a id="sym-1464163"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::IsTriangle

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 98 · function

```
bool FSkeletalMeshLODRenderDataMeshAdapter::IsTriangle(int32 TID) const
```

AST · строки 98–101

```
100 Возвращает TID >= 0 && TID < MaxTriangleID()
```

<a id="sym-1464164"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::IsVertex

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 102 · function

```
bool FSkeletalMeshLODRenderDataMeshAdapter::IsVertex(int32 VID) const
```

AST · строки 102–105

```
104 Возвращает VID >= 0 && VID < MaxVertexID()
```

<a id="sym-1464165"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::MaxTriangleID

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 107 · function

```
int32 FSkeletalMeshLODRenderDataMeshAdapter::MaxTriangleID() const
```

Возвращает результат TriangleCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает TriangleCount()
```

<a id="sym-1464166"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::TriangleCount

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 111 · function

```
int32 FSkeletalMeshLODRenderDataMeshAdapter::TriangleCount() const
```

AST · строки 111–114

```
113 Возвращает Mesh && Mesh->MultiSizeIndexContainer.IsIndexBufferValid() ? NumTriangles : 0
```

<a id="sym-1464167"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::MaxVertexID

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 115 · function

```
int32 FSkeletalMeshLODRenderDataMeshAdapter::MaxVertexID() const
```

Возвращает результат VertexCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает VertexCount()
```

<a id="sym-1464168"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::VertexCount

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 119 · function

```
int32 FSkeletalMeshLODRenderDataMeshAdapter::VertexCount() const
```

AST · строки 119–122

```
121 Возвращает Mesh && Mesh->StaticVertexBuffers.PositionVertexBuffer.GetAllowCPUAccess() ? Mesh->GetNumVertices() : 0
```

<a id="sym-1464169"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::GetChangeStamp

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 123 · function

```
uint64 FSkeletalMeshLODRenderDataMeshAdapter::GetChangeStamp() const
```

AST · строки 123–128

```
127 Возвращает 1
```

<a id="sym-1464170"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::TriangleToSection

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 130 · function

```
const FSkelMeshRenderSection & FSkeletalMeshLODRenderDataMeshAdapter::TriangleToSection(int32 & InOutIDValue) const
```

Границы Ctags · строки 130–135

```
132 Объявляет — int32 SectionIdx = Algo::UpperBound(TriangleOffsetArray, InOutIDValue) - 1;
133 Обновляет InOutIDValue операцией -= с TriangleOffsetArray[SectionIdx]
134 Возвращает *ValidSections[SectionIdx]
```

<a id="sym-1464171"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::GetTriangle

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 137 · function

```
FIndex3i FSkeletalMeshLODRenderDataMeshAdapter::GetTriangle(int32 IDValue) const
```

AST · строки 137–144

```
139 Объявляет — const FSkelMeshRenderSection& TriSection = TriangleToSection(IDValue);
141 Возвращает FIndex3i(SrcIndexBuffer[TriSection.BaseIndex + IDValue * 3 + 0], SrcIndexBuffer[TriSection.BaseIndex + IDValue * 3 + 1], SrcIndexBuffer[TriSection.BaseIndex + IDValue * 3 + 2])
```

<a id="sym-1464172"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::GetVertex

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 146 · function

```
FVector3d FSkeletalMeshLODRenderDataMeshAdapter::GetVertex(int32 IDValue) const
```

AST · строки 146–150

```
148 Объявляет — const FVector3f& Position = Mesh->StaticVertexBuffers.PositionVertexBuffer.VertexPosition(IDValue);
149 Возвращает FVector3d(BuildScale.X * (double)Position.X, BuildScale.Y * (double)Position.Y, BuildScale.Z * (double)Position.Z)
```

<a id="sym-1464173"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::GetTriVertices

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 152 · function

```
void FSkeletalMeshLODRenderDataMeshAdapter::GetTriVertices(int32 IDValue,FVector3d & V0,FVector3d & V1,FVector3d & V2) const
```

AST · строки 152–159

```
154 Объявляет — FIndex3i VtxIndices = GetTriangle(IDValue);
156 Записывает в V0 значение GetVertex(VtxIndices.A)
157 Записывает в V1 значение GetVertex(VtxIndices.B)
158 Записывает в V2 значение GetVertex(VtxIndices.C)
```

<a id="sym-1464174"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::GetTriVertices

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 162 · function

```
void FSkeletalMeshLODRenderDataMeshAdapter::GetTriVertices(int32 IDValue,VectorType & V0,VectorType & V1,VectorType & V2) const
```

AST · строки 162–169

```
164 Объявляет — FIndex3i VtxIndices = GetTriangle(IDValue);
166 Записывает в V0 значение GetVertex(VtxIndices.A)
167 Записывает в V1 значение GetVertex(VtxIndices.B)
168 Записывает в V2 значение GetVertex(VtxIndices.C)
```

<a id="sym-1464175"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::HasNormals

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 171 · function

```
bool FSkeletalMeshLODRenderDataMeshAdapter::HasNormals() const
```

AST · строки 171–174

```
173 Возвращает Mesh && Mesh->StaticVertexBuffers.StaticMeshVertexBuffer.GetAllowCPUAccess() && Mesh->StaticVertexBuffers.StaticMeshVertexBuffer.GetTangentData()
```

<a id="sym-1464176"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::IsNormal

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 175 · function

```
bool FSkeletalMeshLODRenderDataMeshAdapter::IsNormal(int32 NID) const
```

AST · строки 175–178

```
177 Возвращает NID >= 0 && NID < NormalCount()
```

<a id="sym-1464177"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::MaxNormalID

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 179 · function

```
int32 FSkeletalMeshLODRenderDataMeshAdapter::MaxNormalID() const
```

Возвращает результат NormalCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает NormalCount()
```

<a id="sym-1464178"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::NormalCount

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 183 · function

```
int32 FSkeletalMeshLODRenderDataMeshAdapter::NormalCount() const
```

AST · строки 183–186

```
185 Возвращает HasNormals() ? VertexCount() : 0
```

<a id="sym-1464179"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::GetNormal

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 188 · function

```
FVector3f FSkeletalMeshLODRenderDataMeshAdapter::GetNormal(int32 IDValue) const
```

AST · строки 188–193

```
190 Объявляет — const FVector4f& Normal = Mesh->StaticVertexBuffers.StaticMeshVertexBuffer.VertexTangentZ(IDValue);
191 Возвращает (!bScaleNormals) ? FVector3f(Normal.X, Normal.Y, Normal.Z) : UE::Geometry::Normalized(FVector3f(Normal.X * InvBuildScale.X, Normal.Y * InvBuildScale.Y, Normal.Z * InvBuildScale.Z))
```

<a id="sym-1464180"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::GetTriNormals

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 197 · function

```
void FSkeletalMeshLODRenderDataMeshAdapter::GetTriNormals(int32 TriId,VectorType & N0,VectorType & N1,VectorType & N2)
```

AST · строки 197–204

```
199 Объявляет — FIndex3i VtxIndices = GetTriangle(TriId);
201 Записывает в N0 значение GetNormal(VtxIndices.A)
202 Записывает в N1 значение GetNormal(VtxIndices.B)
203 Записывает в N2 значение GetNormal(VtxIndices.C)
```

<a id="sym-1464181"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::GetTangentX

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 207 · function

```
FVector3f FSkeletalMeshLODRenderDataMeshAdapter::GetTangentX(int32 IDValue) const
```

AST · строки 207–212

```
209 Объявляет — const FVector4f& TangentX = Mesh->StaticVertexBuffers.StaticMeshVertexBuffer.VertexTangentX(IDValue);
210 Возвращает (!bScaleNormals) ? FVector3f(TangentX.X, TangentX.Y, TangentX.Z) : UE::Geometry::Normalized(FVector3f(TangentX.X * BuildScale.X, TangentX.Y * BuildScale.Y, TangentX.Z * BuildScale.Z))
```

<a id="sym-1464182"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::GetTriTangentsX

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 216 · function

```
void FSkeletalMeshLODRenderDataMeshAdapter::GetTriTangentsX(int32 TriId,VectorType & T0,VectorType & T1,VectorType & T2)
```

AST · строки 216–222

```
218 Объявляет — FIndex3i VtxIndices = GetTriangle(TriId);
219 Записывает в T0 значение GetTangentX(VtxIndices.A)
220 Записывает в T1 значение GetTangentX(VtxIndices.B)
221 Записывает в T2 значение GetTangentX(VtxIndices.C)
```

<a id="sym-1464183"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::GetTangentY

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 225 · function

```
FVector3f FSkeletalMeshLODRenderDataMeshAdapter::GetTangentY(int32 IDValue) const
```

AST · строки 225–230

```
227 Объявляет — const FVector4f& TangentY = Mesh->StaticVertexBuffers.StaticMeshVertexBuffer.VertexTangentY(IDValue);
228 Возвращает (!bScaleNormals) ? FVector3f(TangentY.X, TangentY.Y, TangentY.Z) : UE::Geometry::Normalized(FVector3f(TangentY.X * BuildScale.X, TangentY.Y * BuildScale.Y, TangentY.Z * BuildScale.Z))
```

<a id="sym-1464184"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::GetTriTangentsY

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 234 · function

```
void FSkeletalMeshLODRenderDataMeshAdapter::GetTriTangentsY(int32 TriId,VectorType & T0,VectorType & T1,VectorType & T2)
```

AST · строки 234–240

```
236 Объявляет — FIndex3i VtxIndices = GetTriangle(TriId);
237 Записывает в T0 значение GetTangentY(VtxIndices.A)
238 Записывает в T1 значение GetTangentY(VtxIndices.B)
239 Записывает в T2 значение GetTangentY(VtxIndices.C)
```

<a id="sym-1464185"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::HasUVs

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 243 · function

```
bool FSkeletalMeshLODRenderDataMeshAdapter::HasUVs(const int32 UVLayer=0) const
```

AST · строки 243–246

```
245 Возвращает Mesh && Mesh->StaticVertexBuffers.StaticMeshVertexBuffer.GetAllowCPUAccess() && Mesh->StaticVertexBuffers.StaticMeshVertexBuffer.GetTexCoordData() && (int32)Mesh->StaticVertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords() > UVLayer && UVLayer >= 0
```

<a id="sym-1464186"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::NumUVLayers

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 247 · function

```
int32 FSkeletalMeshLODRenderDataMeshAdapter::NumUVLayers() const
```

AST · строки 247–251

```
249 Возвращает (Mesh && Mesh->StaticVertexBuffers.StaticMeshVertexBuffer.GetAllowCPUAccess() && Mesh->StaticVertexBuffers.StaticMeshVertexBuffer.GetTexCoordData()) ? (int32)Mesh->StaticVertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords() : 0
```

<a id="sym-1464187"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::IsUV

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 252 · function

```
bool FSkeletalMeshLODRenderDataMeshAdapter::IsUV(const int32 UVId) const
```

AST · строки 252–255

```
254 Возвращает HasUVs() && UVId >= 0 && UVId < UVCount()
```

<a id="sym-1464188"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::MaxUVID

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 256 · function

```
int32 FSkeletalMeshLODRenderDataMeshAdapter::MaxUVID() const
```

Возвращает результат UVCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает UVCount()
```

<a id="sym-1464189"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::UVCount

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 260 · function

```
int32 FSkeletalMeshLODRenderDataMeshAdapter::UVCount() const
```

AST · строки 260–263

```
262 Возвращает HasUVs() ? Mesh->GetNumVertices() : 0
```

<a id="sym-1464190"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::GetUV

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 266 · function

```
FVector2f FSkeletalMeshLODRenderDataMeshAdapter::GetUV(const int32 IDValue,const int32 UVLayer) const
```

Возвращает результат Mesh->StaticVertexBuffers.StaticMeshVertexBuffer.GetVertexUV с аргументами IDValue, UVLayer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–269

```
268 Возвращает Mesh->StaticVertexBuffers.StaticMeshVertexBuffer.GetVertexUV(IDValue, UVLayer)
```

<a id="sym-1464191"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::GetTriUVs

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 273 · function

```
void FSkeletalMeshLODRenderDataMeshAdapter::GetTriUVs(const int32 TriId,const int32 UVLayer,VectorType & UV0,VectorType & UV1,VectorType & UV2)
```

AST · строки 273–280

```
275 Объявляет — FIndex3i VtxIndices = GetTriangle(TriId);
277 Записывает в UV0 значение GetUV(VtxIndices.A, UVLayer)
278 Записывает в UV1 значение GetUV(VtxIndices.B, UVLayer)
279 Записывает в UV2 значение GetUV(VtxIndices.C, UVLayer)
```

<a id="sym-1464192"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::HasColors

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 283 · function

```
bool FSkeletalMeshLODRenderDataMeshAdapter::HasColors() const
```

AST · строки 283–286

```
285 Возвращает Mesh && Mesh->StaticVertexBuffers.ColorVertexBuffer.GetAllowCPUAccess()
```

<a id="sym-1464193"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::IsColor

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 287 · function

```
bool FSkeletalMeshLODRenderDataMeshAdapter::IsColor(int32 ColorIndex) const
```

AST · строки 287–290

```
289 Возвращает ColorIndex >= 0 && ColorIndex < ColorCount()
```

<a id="sym-1464194"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::MaxColorID

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 291 · function

```
int32 FSkeletalMeshLODRenderDataMeshAdapter::MaxColorID() const
```

Возвращает результат ColorCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает ColorCount()
```

<a id="sym-1464195"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::ColorCount

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 295 · function

```
int32 FSkeletalMeshLODRenderDataMeshAdapter::ColorCount() const
```

AST · строки 295–298

```
297 Возвращает HasColors() ? VertexCount() : 0
```

<a id="sym-1464196"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::GetColor

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 300 · function

```
FColor FSkeletalMeshLODRenderDataMeshAdapter::GetColor(int32 IDValue) const
```

Возвращает результат Mesh->StaticVertexBuffers.ColorVertexBuffer.VertexColor с аргументами IDValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает Mesh->StaticVertexBuffers.ColorVertexBuffer.VertexColor(IDValue)
```

<a id="sym-1464197"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::GetTriColors

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 306 · function

```
void FSkeletalMeshLODRenderDataMeshAdapter::GetTriColors(int32 TriId,FColor & C0,FColor & C1,FColor & C2)
```

AST · строки 306–312

```
308 Объявляет — FIndex3i VtxIndices = GetTriangle(TriId);
309 Записывает в C0 значение GetColor(VtxIndices.A)
310 Записывает в C1 значение GetColor(VtxIndices.B)
311 Записывает в C2 значение GetColor(VtxIndices.C)
```

<a id="sym-1464198"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::HasSkinWeights

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 314 · function

```
bool FSkeletalMeshLODRenderDataMeshAdapter::HasSkinWeights()
```

AST · строки 314–322

```
316 Объявляет — const bool bSkinWeightsValid = Mesh && Mesh->SkinWeightVertexBuffer.GetDataVertexBuffer() && Mesh->SkinWeightVertexBuffer.GetDataVertexBuffer()->IsInitialized() && Mesh->SkinWeightVertexBuffer.GetDataVertexBuffer()->GetNumVertices() > 0;
321 Возвращает bSkinWeightsValid
```

<a id="sym-1464199"></a>

## FSkeletalMeshLODRenderDataMeshAdapter::GetSkinWeightInfo

Source/Runtime/MeshConversion/Public/SkeletalMeshLODRenderDataMeshAdapter.h, строка 324 · function

```
FSkinWeightInfo FSkeletalMeshLODRenderDataMeshAdapter::GetSkinWeightInfo(int32 VID)
```

Возвращает результат индексирования SkinWeights значением VID. Проверка допустимости индекса внутри оператора [] зависит от типа SkinWeights.

AST · строки 324–327

```
326 Возвращает SkinWeights[VID]
```

<a id="sym-1464200"></a>

## FStaticMeshLODResourcesMeshAdapter::FStaticMeshLODResourcesMeshAdapter

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 32 · function

```
FStaticMeshLODResourcesMeshAdapter::FStaticMeshLODResourcesMeshAdapter()
```

AST · строки 32–36

```
33 Инициализирует — : Mesh(nullptr) , NumTriangles(0)
35 Пустое тело функции.
```

<a id="sym-1464201"></a>

## FStaticMeshLODResourcesMeshAdapter::FStaticMeshLODResourcesMeshAdapter

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 39 · function

```
FStaticMeshLODResourcesMeshAdapter::FStaticMeshLODResourcesMeshAdapter(const FStaticMeshLODResources * MeshIn)
```

AST · строки 39–54

```
40 Инициализирует — : Mesh(MeshIn) , NumTriangles(0)
43 Вызывает TriangleOffsetArray.Reserve(MeshIn->Sections.Num() + 1)
44 Вызывает ValidSections.Reserve(MeshIn->Sections.Num())
46 Перебор — for (const FStaticMeshSection& Section : MeshIn->Sections)
48   Вызывает TriangleOffsetArray.Add(NumTriangles)
49   Обновляет NumTriangles операцией += с Section.NumTriangles
50   Вызывает ValidSections.Add(&Section)
53 Вызывает TriangleOffsetArray.Add(NumTriangles)
```

<a id="sym-1464202"></a>

## FStaticMeshLODResourcesMeshAdapter::SetBuildScale

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 56 · function

```
void FStaticMeshLODResourcesMeshAdapter::SetBuildScale(const FVector3d & BuildScaleIn,bool bScaleNormalsIn)
```

AST · строки 56–61

```
58 Записывает в BuildScale значение BuildScaleIn
59 Записывает в InvBuildScale значение UE::Geometry::FTransformSRT3d::GetSafeScaleReciprocal(BuildScaleIn)
60 Записывает в bScaleNormals значение bScaleNormalsIn
```

<a id="sym-1464203"></a>

## FStaticMeshLODResourcesMeshAdapter::IsTriangle

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 63 · function

```
bool FStaticMeshLODResourcesMeshAdapter::IsTriangle(int32 TID) const
```

AST · строки 63–66

```
65 Возвращает TID >= 0 && TID < MaxTriangleID()
```

<a id="sym-1464204"></a>

## FStaticMeshLODResourcesMeshAdapter::IsVertex

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 67 · function

```
bool FStaticMeshLODResourcesMeshAdapter::IsVertex(int32 VID) const
```

AST · строки 67–70

```
69 Возвращает VID >= 0 && VID < MaxVertexID()
```

<a id="sym-1464205"></a>

## FStaticMeshLODResourcesMeshAdapter::MaxTriangleID

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 72 · function

```
int32 FStaticMeshLODResourcesMeshAdapter::MaxTriangleID() const
```

Возвращает результат TriangleCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает TriangleCount()
```

<a id="sym-1464206"></a>

## FStaticMeshLODResourcesMeshAdapter::TriangleCount

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 76 · function

```
int32 FStaticMeshLODResourcesMeshAdapter::TriangleCount() const
```

AST · строки 76–79

```
78 Возвращает Mesh && Mesh->IndexBuffer.GetAllowCPUAccess() ? NumTriangles : 0
```

<a id="sym-1464207"></a>

## FStaticMeshLODResourcesMeshAdapter::MaxVertexID

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 80 · function

```
int32 FStaticMeshLODResourcesMeshAdapter::MaxVertexID() const
```

Возвращает результат VertexCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает VertexCount()
```

<a id="sym-1464208"></a>

## FStaticMeshLODResourcesMeshAdapter::VertexCount

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 84 · function

```
int32 FStaticMeshLODResourcesMeshAdapter::VertexCount() const
```

AST · строки 84–87

```
86 Возвращает Mesh && Mesh->VertexBuffers.PositionVertexBuffer.GetAllowCPUAccess() ? Mesh->GetNumVertices() : 0
```

<a id="sym-1464209"></a>

## FStaticMeshLODResourcesMeshAdapter::GetChangeStamp

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 88 · function

```
uint64 FStaticMeshLODResourcesMeshAdapter::GetChangeStamp() const
```

AST · строки 88–93

```
92 Возвращает 1
```

<a id="sym-1464210"></a>

## FStaticMeshLODResourcesMeshAdapter::TriangleToSection

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 95 · function

```
const FStaticMeshSection & FStaticMeshLODResourcesMeshAdapter::TriangleToSection(int32 & InOutIDValue) const
```

Границы Ctags · строки 95–100

```
97 Объявляет — int32 SectionIdx = Algo::UpperBound(TriangleOffsetArray, InOutIDValue) - 1;
98 Обновляет InOutIDValue операцией -= с TriangleOffsetArray[SectionIdx]
99 Возвращает *ValidSections[SectionIdx]
```

<a id="sym-1464211"></a>

## FStaticMeshLODResourcesMeshAdapter::GetTriangle

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 102 · function

```
FIndex3i FStaticMeshLODResourcesMeshAdapter::GetTriangle(int32 IDValue) const
```

AST · строки 102–109

```
104 Объявляет — const FStaticMeshSection& TriSection = TriangleToSection(IDValue);
105 Объявляет — const FIndexArrayView IndexArrayView = Mesh->IndexBuffer.GetArrayView();
106 Возвращает FIndex3i(IndexArrayView[TriSection.FirstIndex + IDValue * 3 + 0], IndexArrayView[TriSection.FirstIndex + IDValue * 3 + 1], IndexArrayView[TriSection.FirstIndex + IDValue * 3 + 2])
```

<a id="sym-1464212"></a>

## FStaticMeshLODResourcesMeshAdapter::GetVertex

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 111 · function

```
FVector3d FStaticMeshLODResourcesMeshAdapter::GetVertex(int32 IDValue) const
```

AST · строки 111–115

```
113 Объявляет — const FVector3f& Position = Mesh->VertexBuffers.PositionVertexBuffer.VertexPosition(IDValue);
114 Возвращает FVector3d(BuildScale.X * (double)Position.X, BuildScale.Y * (double)Position.Y, BuildScale.Z * (double)Position.Z)
```

<a id="sym-1464213"></a>

## FStaticMeshLODResourcesMeshAdapter::GetTriVertices

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 117 · function

```
void FStaticMeshLODResourcesMeshAdapter::GetTriVertices(int32 IDValue,FVector3d & V0,FVector3d & V1,FVector3d & V2) const
```

AST · строки 117–124

```
119 Объявляет — FIndex3i VtxIndices = GetTriangle(IDValue);
121 Записывает в V0 значение GetVertex(VtxIndices.A)
122 Записывает в V1 значение GetVertex(VtxIndices.B)
123 Записывает в V2 значение GetVertex(VtxIndices.C)
```

<a id="sym-1464214"></a>

## FStaticMeshLODResourcesMeshAdapter::GetTriVertices

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 127 · function

```
void FStaticMeshLODResourcesMeshAdapter::GetTriVertices(int32 IDValue,VectorType & V0,VectorType & V1,VectorType & V2) const
```

AST · строки 127–134

```
129 Объявляет — FIndex3i VtxIndices = GetTriangle(IDValue);
131 Записывает в V0 значение GetVertex(VtxIndices.A)
132 Записывает в V1 значение GetVertex(VtxIndices.B)
133 Записывает в V2 значение GetVertex(VtxIndices.C)
```

<a id="sym-1464215"></a>

## FStaticMeshLODResourcesMeshAdapter::HasNormals

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 136 · function

```
bool FStaticMeshLODResourcesMeshAdapter::HasNormals() const
```

AST · строки 136–139

```
138 Возвращает Mesh && Mesh->VertexBuffers.StaticMeshVertexBuffer.GetAllowCPUAccess() && Mesh->VertexBuffers.StaticMeshVertexBuffer.GetTangentData()
```

<a id="sym-1464216"></a>

## FStaticMeshLODResourcesMeshAdapter::IsNormal

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 140 · function

```
bool FStaticMeshLODResourcesMeshAdapter::IsNormal(int32 NID) const
```

AST · строки 140–143

```
142 Возвращает NID >= 0 && NID < NormalCount()
```

<a id="sym-1464217"></a>

## FStaticMeshLODResourcesMeshAdapter::MaxNormalID

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 144 · function

```
int32 FStaticMeshLODResourcesMeshAdapter::MaxNormalID() const
```

Возвращает результат NormalCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает NormalCount()
```

<a id="sym-1464218"></a>

## FStaticMeshLODResourcesMeshAdapter::NormalCount

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 148 · function

```
int32 FStaticMeshLODResourcesMeshAdapter::NormalCount() const
```

AST · строки 148–151

```
150 Возвращает HasNormals() ? VertexCount() : 0
```

<a id="sym-1464219"></a>

## FStaticMeshLODResourcesMeshAdapter::GetNormal

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 153 · function

```
FVector3f FStaticMeshLODResourcesMeshAdapter::GetNormal(int32 IDValue) const
```

AST · строки 153–158

```
155 Объявляет — const FVector4f& Normal = Mesh->VertexBuffers.StaticMeshVertexBuffer.VertexTangentZ(IDValue);
156 Возвращает (!bScaleNormals) ? FVector3f(Normal.X, Normal.Y, Normal.Z) : UE::Geometry::Normalized(FVector3f(Normal.X * InvBuildScale.X, Normal.Y * InvBuildScale.Y, Normal.Z * InvBuildScale.Z))
```

<a id="sym-1464220"></a>

## FStaticMeshLODResourcesMeshAdapter::GetTriNormals

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 162 · function

```
void FStaticMeshLODResourcesMeshAdapter::GetTriNormals(int32 TriId,VectorType & N0,VectorType & N1,VectorType & N2)
```

AST · строки 162–169

```
164 Объявляет — FIndex3i VtxIndices = GetTriangle(TriId);
166 Записывает в N0 значение GetNormal(VtxIndices.A)
167 Записывает в N1 значение GetNormal(VtxIndices.B)
168 Записывает в N2 значение GetNormal(VtxIndices.C)
```

<a id="sym-1464221"></a>

## FStaticMeshLODResourcesMeshAdapter::GetTangentX

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 172 · function

```
FVector3f FStaticMeshLODResourcesMeshAdapter::GetTangentX(int32 IDValue) const
```

AST · строки 172–177

```
174 Объявляет — const FVector4f& TangentX = Mesh->VertexBuffers.StaticMeshVertexBuffer.VertexTangentX(IDValue);
175 Возвращает (!bScaleNormals) ? FVector3f(TangentX.X, TangentX.Y, TangentX.Z) : UE::Geometry::Normalized(FVector3f(TangentX.X * BuildScale.X, TangentX.Y * BuildScale.Y, TangentX.Z * BuildScale.Z))
```

<a id="sym-1464222"></a>

## FStaticMeshLODResourcesMeshAdapter::GetTriTangentsX

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 181 · function

```
void FStaticMeshLODResourcesMeshAdapter::GetTriTangentsX(int32 TriId,VectorType & T0,VectorType & T1,VectorType & T2)
```

AST · строки 181–187

```
183 Объявляет — FIndex3i VtxIndices = GetTriangle(TriId);
184 Записывает в T0 значение GetTangentX(VtxIndices.A)
185 Записывает в T1 значение GetTangentX(VtxIndices.B)
186 Записывает в T2 значение GetTangentX(VtxIndices.C)
```

<a id="sym-1464223"></a>

## FStaticMeshLODResourcesMeshAdapter::GetTangentY

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 190 · function

```
FVector3f FStaticMeshLODResourcesMeshAdapter::GetTangentY(int32 IDValue) const
```

AST · строки 190–195

```
192 Объявляет — const FVector4f& TangentY = Mesh->VertexBuffers.StaticMeshVertexBuffer.VertexTangentY(IDValue);
193 Возвращает (!bScaleNormals) ? FVector3f(TangentY.X, TangentY.Y, TangentY.Z) : UE::Geometry::Normalized(FVector3f(TangentY.X * BuildScale.X, TangentY.Y * BuildScale.Y, TangentY.Z * BuildScale.Z))
```

<a id="sym-1464224"></a>

## FStaticMeshLODResourcesMeshAdapter::GetTriTangentsY

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 199 · function

```
void FStaticMeshLODResourcesMeshAdapter::GetTriTangentsY(int32 TriId,VectorType & T0,VectorType & T1,VectorType & T2)
```

AST · строки 199–205

```
201 Объявляет — FIndex3i VtxIndices = GetTriangle(TriId);
202 Записывает в T0 значение GetTangentY(VtxIndices.A)
203 Записывает в T1 значение GetTangentY(VtxIndices.B)
204 Записывает в T2 значение GetTangentY(VtxIndices.C)
```

<a id="sym-1464225"></a>

## FStaticMeshLODResourcesMeshAdapter::HasUVs

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 208 · function

```
bool FStaticMeshLODResourcesMeshAdapter::HasUVs(const int32 UVLayer=0) const
```

AST · строки 208–211

```
210 Возвращает Mesh && Mesh->VertexBuffers.StaticMeshVertexBuffer.GetAllowCPUAccess() && Mesh->VertexBuffers.StaticMeshVertexBuffer.GetTexCoordData() && (int32)Mesh->VertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords() > UVLayer && UVLayer >= 0
```

<a id="sym-1464226"></a>

## FStaticMeshLODResourcesMeshAdapter::NumUVLayers

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 212 · function

```
int32 FStaticMeshLODResourcesMeshAdapter::NumUVLayers() const
```

AST · строки 212–216

```
214 Возвращает (Mesh && Mesh->VertexBuffers.StaticMeshVertexBuffer.GetAllowCPUAccess() && Mesh->VertexBuffers.StaticMeshVertexBuffer.GetTexCoordData()) ? (int32)Mesh->VertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords() : 0
```

<a id="sym-1464227"></a>

## FStaticMeshLODResourcesMeshAdapter::IsUV

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 217 · function

```
bool FStaticMeshLODResourcesMeshAdapter::IsUV(const int32 UVId) const
```

AST · строки 217–220

```
219 Возвращает HasUVs() && UVId >= 0 && UVId < UVCount()
```

<a id="sym-1464228"></a>

## FStaticMeshLODResourcesMeshAdapter::MaxUVID

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 221 · function

```
int32 FStaticMeshLODResourcesMeshAdapter::MaxUVID() const
```

Возвращает результат UVCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает UVCount()
```

<a id="sym-1464229"></a>

## FStaticMeshLODResourcesMeshAdapter::UVCount

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 225 · function

```
int32 FStaticMeshLODResourcesMeshAdapter::UVCount() const
```

AST · строки 225–228

```
227 Возвращает HasUVs() ? Mesh->GetNumVertices() : 0
```

<a id="sym-1464230"></a>

## FStaticMeshLODResourcesMeshAdapter::GetUV

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 231 · function

```
FVector2f FStaticMeshLODResourcesMeshAdapter::GetUV(const int32 IDValue,const int32 UVLayer) const
```

Возвращает результат Mesh->VertexBuffers.StaticMeshVertexBuffer.GetVertexUV с аргументами IDValue, UVLayer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает Mesh->VertexBuffers.StaticMeshVertexBuffer.GetVertexUV(IDValue, UVLayer)
```

<a id="sym-1464231"></a>

## FStaticMeshLODResourcesMeshAdapter::GetTriUVs

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 238 · function

```
void FStaticMeshLODResourcesMeshAdapter::GetTriUVs(const int32 TriId,const int32 UVLayer,VectorType & UV0,VectorType & UV1,VectorType & UV2)
```

AST · строки 238–245

```
240 Объявляет — FIndex3i VtxIndices = GetTriangle(TriId);
242 Записывает в UV0 значение GetUV(VtxIndices.A, UVLayer)
243 Записывает в UV1 значение GetUV(VtxIndices.B, UVLayer)
244 Записывает в UV2 значение GetUV(VtxIndices.C, UVLayer)
```

<a id="sym-1464232"></a>

## FStaticMeshLODResourcesMeshAdapter::HasColors

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 248 · function

```
bool FStaticMeshLODResourcesMeshAdapter::HasColors() const
```

AST · строки 248–251

```
250 Возвращает Mesh && Mesh->VertexBuffers.ColorVertexBuffer.GetAllowCPUAccess()
```

<a id="sym-1464233"></a>

## FStaticMeshLODResourcesMeshAdapter::IsColor

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 252 · function

```
bool FStaticMeshLODResourcesMeshAdapter::IsColor(int32 ColorIndex) const
```

AST · строки 252–255

```
254 Возвращает ColorIndex >= 0 && ColorIndex < ColorCount()
```

<a id="sym-1464234"></a>

## FStaticMeshLODResourcesMeshAdapter::MaxColorID

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 256 · function

```
int32 FStaticMeshLODResourcesMeshAdapter::MaxColorID() const
```

Возвращает результат ColorCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает ColorCount()
```

<a id="sym-1464235"></a>

## FStaticMeshLODResourcesMeshAdapter::ColorCount

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 260 · function

```
int32 FStaticMeshLODResourcesMeshAdapter::ColorCount() const
```

AST · строки 260–263

```
262 Возвращает HasColors() ? VertexCount() : 0
```

<a id="sym-1464236"></a>

## FStaticMeshLODResourcesMeshAdapter::GetColor

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 265 · function

```
FColor FStaticMeshLODResourcesMeshAdapter::GetColor(int32 IDValue) const
```

Возвращает результат Mesh->VertexBuffers.ColorVertexBuffer.VertexColor с аргументами IDValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает Mesh->VertexBuffers.ColorVertexBuffer.VertexColor(IDValue)
```

<a id="sym-1464237"></a>

## FStaticMeshLODResourcesMeshAdapter::GetTriColors

Source/Runtime/MeshConversion/Public/StaticMeshLODResourcesAdapter.h, строка 271 · function

```
void FStaticMeshLODResourcesMeshAdapter::GetTriColors(int32 TriId,FColor & C0,FColor & C1,FColor & C2)
```

AST · строки 271–277

```
273 Объявляет — FIndex3i VtxIndices = GetTriangle(TriId);
274 Записывает в C0 значение GetColor(VtxIndices.A)
275 Записывает в C1 значение GetColor(VtxIndices.B)
276 Записывает в C2 значение GetColor(VtxIndices.C)
```

<a id="sym-1464238"></a>

## UE::Geometry::TToDynamicMeshBase::TToDynamicMeshBase

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 56 · function

```
UE::Geometry::TToDynamicMeshBase::TToDynamicMeshBase()
```

AST · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-1464239"></a>

## UE::Geometry::TToDynamicMeshBase::Convert

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 69 · function

```
void UE::Geometry::TToDynamicMeshBase::Convert(FDynamicMesh3 & MeshOut,const SrcMeshType & MeshIn,TFunctionRef<int32 (const SrcTriIDType & SrcTrID)> GroupIDFunction)
```

AST · строки 69–176

```
71 Вызывает MeshOut.Clear()
72 Вызывает MeshOut.DiscardAttributes()
74 Вызывает MeshOut.EnableTriangleGroups(0)
76 Вызывает ToSrcVertIDMap.Reset()
77 Вызывает ToSrcTriIDMap.Reset()
79 Объявляет — const int32 NumSrcVerts = MeshIn.NumVerts();
80 Объявляет — const int32 NumSrcTris = MeshIn.NumTris();
82 Если (NumSrcVerts == 0 || NumSrcTris == 0)
84   Завершает вызов без значения
88 Вызывает ToSrcVertIDMap.AddUninitialized(NumSrcVerts)
89 Вызывает ToSrcTriIDMap.AddUninitialized(NumSrcTris)
91 Объявляет — int32 MaxSrcVertID = -1;
92 Перебор — for (const SrcVertIDType& SrcVertID : MeshIn.GetVertIDs())
94   Объявляет — const FVector3d Position = MeshIn.GetPosition(SrcVertID);
95   Объявляет — const int32 DstVertID = MeshOut.AppendVertex(Position);
96   Записывает в ToSrcVertIDMap[DstVertID] значение SrcVertID
98   Записывает в MaxSrcVertID значение FMath::Max((int32)SrcVertID, MaxSrcVertID)
101 Объявляет — TArray<int32> FromSrcVertIDMap;
102 Вызывает FromSrcVertIDMap.AddUninitialized(MaxSrcVertID+1)
103 Цикл — for (int32 i = 0; i < ToSrcVertIDMap.Num(); ++i)
105   Объявляет — int32 SrcVertID = (int32)ToSrcVertIDMap[i];
106   Записывает в FromSrcVertIDMap[SrcVertID] значение i
109 Записывает в Time_AfterVertices значение FDateTime::Now()
112 Перебор — for (const SrcTriIDType& SrcTriID : MeshIn.GetTriIDs())
115   Объявляет — const int32 DstGroupID = GroupIDFunction(SrcTriID);
117   Объявляет — SrcVertIDType SrcTriVerts[3];
118   Вызывает MeshIn.GetTri(SrcTriID, SrcTriVerts[0], SrcTriVerts[1], SrcTriVerts[2])
120   Объявляет — FIndex3i DstTriVerts(FromSrcVertIDMap[SrcTriVerts[0]], FromSrcVertIDMap[SrcTriVerts[1]], FromSrcVertIDMap[SrcTriVerts[2]]);
125   Объявляет — int32 DstTriangleID = MeshOut.AppendTriangle(DstTriVerts, DstGroupID);
128   Если (DstTriangleID == FDynamicMesh3::DuplicateTriangleID || DstTriangleID == FDynamicMesh3::InvalidID)
130     Переходит к следующей итерации — continue;
135   Если (DstTriangleID == FDynamicMesh3::NonManifoldID)
138     Объявляет — bool bDuplicate[3] = { false, false, false };
139     Цикл — for (int i = 0; i < 3; ++i)
141       Объявляет — int ii = (i + 1) % 3;
142       Объявляет — int EID = MeshOut.FindEdge(DstTriVerts[i], DstTriVerts[ii]);
143       Если (EID != FDynamicMesh3::InvalidID && MeshOut.IsBoundaryEdge(EID) == false)
145         Записывает в bDuplicate[i] значение true
146         Записывает в bDuplicate[ii] значение true
149     Цикл — for (int i = 0; i < 3; ++i)
151       Если (bDuplicate[i])
153         Объявляет — const FVector3d Position = MeshOut.GetVertex(DstTriVerts[i]);
154         Объявляет — const int32 NewDstVertID = MeshOut.AppendVertex(Position);
155         Записывает в DstTriVerts[i] значение NewDstVertID
157         Вызывает ToSrcVertIDMap.SetNumUninitialized(NewDstVertID + 1)
159         Записывает в ToSrcVertIDMap[NewDstVertID] значение SrcTriVerts[i]
164     Записывает в DstTriangleID значение MeshOut.AppendTriangle(DstTriVerts, DstGroupID)
165     Вызывает checkSlow(DstTriangleID != FDynamicMesh3::NonManifoldID)
169   Записывает в ToSrcTriIDMap[DstTriangleID] значение SrcTriID
172 Объявляет — const int32 MaxDstTriID = MeshOut.MaxTriangleID();
174 Вызывает ToSrcTriIDMap.SetNum(MaxDstTriID)
175 Записывает в Time_AfterTriangles значение FDateTime::Now()
```

<a id="sym-1464240"></a>

## UE::Geometry::TVertexAttr::operator ==

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 186 · function

```
bool UE::Geometry::TVertexAttr::operator ==(const TVertexAttr & o) const
```

AST · строки 186–189

```
188 Возвращает VID == o.VID && AttrValue == o.AttrValue
```

<a id="sym-1464241"></a>

## UE::Geometry::GetTypeHash

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 193 · function

```
uint32 UE::Geometry::GetTypeHash(const TVertexAttr<AttrType> & Vector)
```

AST · строки 193–197

```
196 Возвращает FCrc::MemCrc32(&Vector, sizeof(Vector))
```

<a id="sym-1464242"></a>

## UE::Geometry::TAttrWelder::TAttrWelder

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 215 · function

```
UE::Geometry::TAttrWelder::TAttrWelder()
```

AST · строки 215–215

```
215 Инициализирует — : Overlay(nullptr)
215 Пустое тело функции.
```

<a id="sym-1464243"></a>

## UE::Geometry::TAttrWelder::TAttrWelder

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 217 · function

```
UE::Geometry::TAttrWelder::TAttrWelder(OverlayType * OverlayIn)
```

AST · строки 217–221

```
219 Вызывает check(OverlayIn)
220 Записывает в Overlay значение OverlayIn
```

<a id="sym-1464244"></a>

## UE::Geometry::TAttrWelder::FindOrAddUnique

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 223 · function

```
int UE::Geometry::TAttrWelder::FindOrAddUnique(const AttrType & AttrValue,int VertexID)
```

AST · строки 223–236

```
225 Объявляет — FVertexAttr VertAttr = { VertexID, AttrValue };
227 Объявляет — const int32* FoundIndex = UniqueVertexAttrs.Find(VertAttr);
228 Если (FoundIndex != nullptr)
230   Возвращает *FoundIndex
233 Объявляет — int32 NewIndex = Overlay->AppendElement(AttrValue);
234 Вызывает UniqueVertexAttrs.Add(VertAttr, NewIndex)
235 Возвращает NewIndex
```

<a id="sym-1464245"></a>

## UE::Geometry::TToDynamicMesh::TToDynamicMesh

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 340 · function

```
UE::Geometry::TToDynamicMesh::TToDynamicMesh()
```

AST · строки 340–340

```
340 Инициализирует — :MyBase()
340 Пустое тело функции.
```

<a id="sym-1464246"></a>

## UE::Geometry::TToDynamicMesh::ConvertWOAttributes

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 345 · function

```
void UE::Geometry::TToDynamicMesh::ConvertWOAttributes(FDynamicMesh3 & MeshOut,const SrcMeshType & MeshIn,TFunctionRef<int32 (const SrcTriIDType & SrcTrID)> GroupIDFunction)
```

Передаёт управление MyBase::Convert с аргументами MeshOut, MeshIn, GroupIDFunction. Сам вызов записан как отдельная инструкция.

AST · строки 345–350

```
349 Вызывает MyBase::Convert(MeshOut, MeshIn, GroupIDFunction)
```

<a id="sym-1464247"></a>

## UE::Geometry::TToDynamicMesh::Convert

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 354 · function

```
void UE::Geometry::TToDynamicMesh::Convert(FDynamicMesh3 & MeshOut,const SrcMeshType & MeshIn,TFunctionRef<int32 (const SrcTriIDType & SrcTrID)> GroupIDFunction,TFunctionRef<int32 (const SrcTriIDType & SrcTrID)> MaterialIDFunction,bool bCopyTangents)
```

AST · строки 354–363

```
361 Вызывает MyBase::Convert(MeshOut, MeshIn, GroupIDFunction)
362 Вызывает PopulateOverlays(MeshOut, MeshIn, MaterialIDFunction, bCopyTangents)
```

<a id="sym-1464248"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 370 · function

```
void UE::Geometry::TToDynamicMesh::PopulateOverlays(FDynamicMesh3 & MeshOut,const SrcMeshType & MeshIn,TFunctionRef<int32 (const SrcTriIDType & SrcTrID)> MaterialIDFunction,bool bCopyTangents)
```

AST · строки 370–616

```
373 Объявляет — FDynamicMeshNormalOverlay* NormalOverlay = nullptr;
374 Объявляет — FDynamicMeshNormalOverlay* TangentOverlay = nullptr;
375 Объявляет — FDynamicMeshNormalOverlay* BiTangentOverlay = nullptr;
376 Объявляет — FDynamicMeshColorOverlay* ColorOverlay = nullptr;
377 Объявляет — FDynamicMeshMaterialAttribute* MaterialIDAttrib = nullptr;
380 Записывает в bCopyTangents значение bCopyTangents && MeshIn.HasTangents() && MeshIn.HasBiTangents()
383 Объявляет — const int32 NumUVLayers = MeshIn.NumUVLayers();
385 Вызывает MeshOut.EnableAttributes()
388 Объявляет — int32 NumRequiredNormalLayers = (bCopyTangents) ? 3 : 1;
389 Если (MeshOut.Attributes()->NumNormalLayers() < NumRequiredNormalLayers)
391   Вызывает MeshOut.Attributes()->SetNumNormalLayers(NumRequiredNormalLayers)
393 Цикл — for (int32 i = 0; i < NumRequiredNormalLayers; ++i)
395   Вызывает MeshOut.Attributes()->GetNormalLayer(i)->InitializeTriangles(MeshOut.MaxTriangleID())
398 Записывает в NormalOverlay значение MeshOut.Attributes()->PrimaryNormals()
399 Если (bCopyTangents)
401   Записывает в TangentOverlay значение MeshOut.Attributes()->PrimaryTangents()
402   Записывает в BiTangentOverlay значение MeshOut.Attributes()->PrimaryBiTangents()
406 Вызывает MeshOut.Attributes()->SetNumUVLayers(FMath::Max(1, NumUVLayers))
408 Цикл — for (int32 i = 1; i < NumUVLayers; ++i)
410   Вызывает MeshOut.Attributes()->GetUVLayer(i)->InitializeTriangles(MeshOut.MaxTriangleID())
414 Если (MeshIn.HasColors())
416   Вызывает MeshOut.Attributes()->EnablePrimaryColors()
417   Записывает в ColorOverlay значение MeshOut.Attributes()->PrimaryColors()
418   Вызывает ColorOverlay->InitializeTriangles(MeshOut.MaxTriangleID())
422 Вызывает MeshOut.Attributes()->EnableMaterialID()
423 Записывает в MaterialIDAttrib значение MeshOut.Attributes()->GetMaterialID()
427 Объявляет — TArray<TFuture<void>> Pending;
432 Цикл — for (int UVLayerIndex = 0; UVLayerIndex < NumUVLayers; UVLayerIndex++)
434   Объявляет — auto UVFuture = Async(EAsyncExecution::ThreadPool, [&, UVLayerIndex]() { FDynamicMeshUVOverlay* Overlay = MeshOut.Attributes()->GetUVLayer(UVLayerIndex); PopulateOverlay<FVector2f, SrcUVIDType>( Overlay, MeshIn.GetUVIDs(UVLayerIndex), [&MeshIn, UVLayerIndex](const SrcUVIDType& UVID)->FVector2f { return MeshIn.GetUV(UVLayerIndex, UVID); }, [&MeshIn, UVLayerIndex](const SrcTriIDType& TriID, SrcUVIDType& UV0, SrcUVIDType& UV1, SrcUVIDType& UV2)->bool {return MeshIn.GetUVTri(UVLayerIndex, TriID, UV0, UV1, UV2); }, [&MeshIn, UVLayerIndex](const SrcWedgeIDType& WID)->FVector2f {return MeshIn.GetWedgeUV(UVLayerIndex, WID); }, [&MeshIn](const SrcTriIDType& TriID, SrcWedgeIDType& WID0, SrcWedgeIDType& WID1, SrcWedgeIDType& WID2)->void { MeshIn.GetWedgeIDs(TriID, WID0, WID1, WID2); } ); });
447   Вызывает Pending.Add(MoveTemp(UVFuture))
450 Если (NormalOverlay != nullptr)
452   Объявляет — auto NormalFuture = Async(EAsyncExecution::ThreadPool, [&]() { PopulateOverlay<FVector3f, SrcNormalIDType>( NormalOverlay, MeshIn.GetNormalIDs(), [&MeshIn](const SrcNormalIDType& NID)->FVector3f { return MeshIn.GetNormal(NID); }, [&MeshIn](const SrcTriIDType& TriID, SrcNormalIDType& N0, SrcNormalIDType& N1, SrcNormalIDType& N2)->bool {return MeshIn.GetNormalTri(TriID, N0, N1, N2); }, [&MeshIn](const SrcWedgeIDType& WID)->FVector3f {return MeshIn.GetWedgeNormal(WID); }, [&MeshIn](const SrcTriIDType& TriID, SrcWedgeIDType& WID0, SrcWedgeIDType& WID1, SrcWedgeIDType& WID2)->void { MeshIn.GetWedgeIDs(TriID, WID0, WID1, WID2); } ); });
463   Вызывает Pending.Add(MoveTemp(NormalFuture))
466 Если (TangentOverlay != nullptr)
468   Объявляет — auto TangentFuture = Async(EAsyncExecution::ThreadPool, [&]() { PopulateOverlay<FVector3f, SrcNormalIDType>( TangentOverlay, MeshIn.GetTangentIDs(), [&MeshIn](const SrcNormalIDType& NID)->FVector3f { return MeshIn.GetTangent(NID); }, [&MeshIn](const SrcTriIDType& TriID, SrcNormalIDType& N0, SrcNormalIDType& N1, SrcNormalIDType& N2)->bool {return MeshIn.GetTangentTri(TriID, N0, N1, N2); }, [&MeshIn](const SrcWedgeIDType& WID)->FVector3f {return MeshIn.GetWedgeTangent(WID); }, [&MeshIn](const SrcTriIDType& TriID, SrcWedgeIDType& WID0, SrcWedgeIDType& WID1, SrcWedgeIDType& WID2)->void { MeshIn.GetWedgeIDs(TriID, WID0, WID1, WID2); } ); });
479   Вызывает Pending.Add(MoveTemp(TangentFuture))
482 Если (BiTangentOverlay != nullptr)
484   Объявляет — auto BiTangentFuture = Async(EAsyncExecution::ThreadPool, [&]() { PopulateOverlay<FVector3f, SrcNormalIDType>( BiTangentOverlay, MeshIn.GetBiTangentIDs(), [&MeshIn](const SrcNormalIDType& NID)->FVector3f { return MeshIn.GetBiTangent(NID); }, [&MeshIn](const SrcTriIDType& TriID, SrcNormalIDType& N0, SrcNormalIDType& N1, SrcNormalIDType& N2)->bool {return MeshIn.GetBiTangentTri(TriID, N0, N1, N2); }, [&MeshIn](const SrcWedgeIDType& WID)->FVector3f {return MeshIn.GetWedgeBiTangent(WID); }, [&MeshIn](const SrcTriIDType& TriID, SrcWedgeIDType& WID0, SrcWedgeIDType& WID1, SrcWedgeIDType& WID2)->void { MeshIn.GetWedgeIDs(TriID, WID0, WID1, WID2); } ); });
496   Вызывает Pending.Add(MoveTemp(BiTangentFuture))
498 Если (ColorOverlay != nullptr)
500   Объявляет — auto ColorFuture = Async(EAsyncExecution::ThreadPool, [&]() { PopulateOverlay<FVector4f, SrcColorIDType>( ColorOverlay, MeshIn.GetColorIDs(), [&MeshIn](const SrcColorIDType& CID)->FVector4f { return MeshIn.GetColor(CID); }, [&MeshIn](const SrcTriIDType& TriID, SrcColorIDType& C0, SrcColorIDType& C1, SrcColorIDType& C2)->bool {return MeshIn.GetColorTri(TriID, C0, C1, C2); }, [&MeshIn](const SrcWedgeIDType& WID)->FVector4f {return MeshIn.GetWedgeColor(WID); }, [&MeshIn](const SrcTriIDType& TriID, SrcWedgeIDType& WID0, SrcWedgeIDType& WID1, SrcWedgeIDType& WID2)->void { MeshIn.GetWedgeIDs(TriID, WID0, WID1, WID2); } ); });
512   Вызывает Pending.Add(MoveTemp(ColorFuture))
516 Если (MaterialIDAttrib != nullptr)
518   Объявляет — auto MaterialFuture = Async(EAsyncExecution::ThreadPool, [&]() { for (int32 TriangleID : MeshOut.TriangleIndicesItr()) { SrcTriIDType SrcTriID = MyBase::ToSrcTriIDMap[TriangleID]; MaterialIDAttrib->SetValue(TriangleID, MaterialIDFunction(SrcTriID)); } });
526   Вызывает Pending.Add(MoveTemp(MaterialFuture))
530 Объявляет — const int32 NumWeightMaps = MeshIn.NumWeightMapLayers();
531 Вызывает MeshOut.Attributes()->SetNumWeightLayers(NumWeightMaps)
532 Цикл — for (int WeightMapIndex = 0; WeightMapIndex < NumWeightMaps; WeightMapIndex++)
534   Объявляет — auto WeightMapFuture = Async(EAsyncExecution::ThreadPool, [this, &MeshIn, &MeshOut, WeightMapIndex]() { FDynamicMeshWeightAttribute* WeightMapAttrib = MeshOut.Attributes()->GetWeightLayer(WeightMapIndex); for (int32 VertexID : MeshOut.VertexIndicesItr()) { SrcVertIDType SrcVertID = MyBase::ToSrcVertIDMap[VertexID]; float Weight = MeshIn.GetVertexWeight(WeightMapIndex, SrcVertID); WeightMapAttrib->SetValue(VertexID, &Weight); } WeightMapAttrib->SetName( MeshIn.GetWeightMapName(WeightMapIndex) ); });
547   Вызывает Pending.Add(MoveTemp(WeightMapFuture))
552 Объявляет — const int32 NumSkinWeightAttributes = MeshIn.NumSkinWeightAttributes();
555 Цикл — for (int AttributeIndex = 0; AttributeIndex < NumSkinWeightAttributes; ++AttributeIndex)
557   Объявляет — UE::Geometry::FDynamicMeshVertexSkinWeightsAttribute* Attribute = new UE::Geometry::FDynamicMeshVertexSkinWeightsAttribute(&MeshOut);
558   Объявляет — const FName AttribName = MeshIn.GetSkinWeightAttributeName(AttributeIndex);
559   Вызывает Attribute->SetName(AttribName)
560   Вызывает MeshOut.Attributes()->AttachSkinWeightsAttribute(AttribName, Attribute)
564 Цикл — for (int AttributeIndex = 0; AttributeIndex < NumSkinWeightAttributes; ++AttributeIndex)
566   Объявляет — auto SkinAttributeFeature = Async(EAsyncExecution::ThreadPool, [this, &MeshIn, &MeshOut, AttributeIndex]() { const FName AttribName = MeshIn.GetSkinWeightAttributeName(AttributeIndex); UE::Geometry::FDynamicMeshVertexSkinWeightsAttribute* OutAttribute = MeshOut.Attributes()->GetSkinWeightsAttribute(AttribName); checkSlow(OutAttribute != nullptr); if (OutAttribute) { for (int32 VertexID : MeshOut.VertexIndicesItr()) { SrcVertIDType SrcVertID = MyBase::ToSrcVertIDMap[VertexID]; UE::AnimationCore::FBoneWeights SkinWeight = MeshIn.GetVertexSkinWeight(AttributeIndex, SrcVertID); OutAttribute->SetValue(VertexID, SkinWeight); } } });
583   Вызывает Pending.Add(MoveTemp(SkinAttributeFeature))
587 Объявляет — const int NumBones = MeshIn.GetNumBones();
588 Если (MeshIn.GetNumBones())
590   Вызывает MeshOut.Attributes()->EnableBones(NumBones)
591   Объявляет — FDynamicMeshBoneNameAttribute* BoneNameAttrib = MeshOut.Attributes()->GetBoneNames();
592   Объявляет — FDynamicMeshBoneParentIndexAttribute* BoneParentIndices = MeshOut.Attributes()->GetBoneParentIndices();
593   Объявляет — FDynamicMeshBonePoseAttribute* BonePoses = MeshOut.Attributes()->GetBonePoses();
594   Объявляет — FDynamicMeshBoneColorAttribute* BoneColors = MeshOut.Attributes()->GetBoneColors();
596   Объявляет — auto BoneAttributeFeature = Async(EAsyncExecution::ThreadPool, [this, &MeshIn, &MeshOut, BoneNameAttrib, BoneParentIndices, BonePoses, BoneColors, NumBones]() { for (int32 BoneIdx = 0; BoneIdx < NumBones; ++BoneIdx) { BoneNameAttrib->SetValue(BoneIdx, MeshIn.GetBoneName(BoneIdx)); BoneParentIndices->SetValue(BoneIdx, MeshIn.GetBoneParentIndex(BoneIdx)); BonePoses->SetValue(BoneIdx, MeshIn.GetBonePose(BoneIdx)); BoneColors->SetValue(BoneIdx, MeshIn.GetBoneColor(BoneIdx)); } });
606   Вызывает Pending.Add(MoveTemp(BoneAttributeFeature))
612 Перебор — for (TFuture<void>& Future : Pending)
614   Вызывает Future.Wait()
```

<a id="sym-1464249"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930102

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 435 · function

```
UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930102()
```

Лямбда AST · строки 435–446

```
434 Захват лямбды — [&, UVLayerIndex]
436 Объявляет — FDynamicMeshUVOverlay* Overlay = MeshOut.Attributes()->GetUVLayer(UVLayerIndex);
438 Вызывает PopulateOverlay<FVector2f, SrcUVIDType>( Overlay, MeshIn.GetUVIDs(UVLayerIndex), [&MeshIn, UVLayerIndex](const SrcUVIDType& UVID)->FVector2f { return MeshIn.GetUV(UVLayerIndex, UVID); }, [&MeshIn, UVLayerIndex](const SrcTriIDType& TriID, SrcUVIDType& UV0, SrcUVIDType& UV1, SrcUVIDType& UV2)->bool {return MeshIn.GetUVTri(UVLayerIndex, TriID, UV0, UV1, UV2); }, [&MeshIn, UVLayerIndex](const SrcWedgeIDType& WID)->FVector2f {return MeshIn.GetWedgeUV(UVLayerIndex, WID); }, [&MeshIn](const SrcTriIDType& TriID, SrcWedgeIDType& WID0, SrcWedgeIDType& WID1, SrcWedgeIDType& WID2)->void { MeshIn.GetWedgeIDs(TriID, WID0, WID1, WID2); } )
```

<a id="sym-1464250"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930102::__anonc52166930202

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 441 · function

```
FVector2f UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930102::__anonc52166930202(const SrcUVIDType& UVID)
```

Лямбда AST · строки 441–441

```
441 Захват лямбды — [&MeshIn, UVLayerIndex]
441 Возвращает MeshIn.GetUV(UVLayerIndex, UVID)
```

<a id="sym-1464251"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930102::__anonc52166930302

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 442 · function

```
bool UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930102::__anonc52166930302(const SrcTriIDType& TriID, SrcUVIDType& UV0, SrcUVIDType& UV1, SrcUVIDType& UV2)
```

Лямбда AST · строки 442–442

```
442 Захват лямбды — [&MeshIn, UVLayerIndex]
442 Возвращает MeshIn.GetUVTri(UVLayerIndex, TriID, UV0, UV1, UV2)
```

<a id="sym-1464252"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930102::__anonc52166930402

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 443 · function

```
FVector2f UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930102::__anonc52166930402(const SrcWedgeIDType& WID)
```

Лямбда AST · строки 443–443

```
443 Захват лямбды — [&MeshIn, UVLayerIndex]
443 Возвращает MeshIn.GetWedgeUV(UVLayerIndex, WID)
```

<a id="sym-1464253"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930102::__anonc52166930502

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 444 · function

```
void UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930102::__anonc52166930502(const SrcTriIDType& TriID, SrcWedgeIDType& WID0, SrcWedgeIDType& WID1, SrcWedgeIDType& WID2)
```

Лямбда AST · строки 444–444

```
444 Захват лямбды — [&MeshIn]
444 Вызывает MeshIn.GetWedgeIDs(TriID, WID0, WID1, WID2)
```

<a id="sym-1464254"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930602

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 453 · function

```
UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930602()
```

Лямбда AST · строки 453–462

```
452 Захват лямбды — [&]
454 Вызывает PopulateOverlay<FVector3f, SrcNormalIDType>( NormalOverlay, MeshIn.GetNormalIDs(), [&MeshIn](const SrcNormalIDType& NID)->FVector3f { return MeshIn.GetNormal(NID); }, [&MeshIn](const SrcTriIDType& TriID, SrcNormalIDType& N0, SrcNormalIDType& N1, SrcNormalIDType& N2)->bool {return MeshIn.GetNormalTri(TriID, N0, N1, N2); }, [&MeshIn](const SrcWedgeIDType& WID)->FVector3f {return MeshIn.GetWedgeNormal(WID); }, [&MeshIn](const SrcTriIDType& TriID, SrcWedgeIDType& WID0, SrcWedgeIDType& WID1, SrcWedgeIDType& WID2)->void { MeshIn.GetWedgeIDs(TriID, WID0, WID1, WID2); } )
```

<a id="sym-1464255"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930602::__anonc52166930702

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 457 · function

```
FVector3f UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930602::__anonc52166930702(const SrcNormalIDType& NID)
```

Лямбда AST · строки 457–457

```
457 Захват лямбды — [&MeshIn]
457 Возвращает MeshIn.GetNormal(NID)
```

<a id="sym-1464256"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930602::__anonc52166930802

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 458 · function

```
bool UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930602::__anonc52166930802(const SrcTriIDType& TriID, SrcNormalIDType& N0, SrcNormalIDType& N1, SrcNormalIDType& N2)
```

Лямбда AST · строки 458–458

```
458 Захват лямбды — [&MeshIn]
458 Возвращает MeshIn.GetNormalTri(TriID, N0, N1, N2)
```

<a id="sym-1464257"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930602::__anonc52166930902

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 459 · function

```
FVector3f UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930602::__anonc52166930902(const SrcWedgeIDType& WID)
```

Лямбда AST · строки 459–459

```
459 Захват лямбды — [&MeshIn]
459 Возвращает MeshIn.GetWedgeNormal(WID)
```

<a id="sym-1464258"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930602::__anonc52166930a02

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 460 · function

```
void UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930602::__anonc52166930a02(const SrcTriIDType& TriID, SrcWedgeIDType& WID0, SrcWedgeIDType& WID1, SrcWedgeIDType& WID2)
```

Лямбда AST · строки 460–460

```
460 Захват лямбды — [&MeshIn]
460 Вызывает MeshIn.GetWedgeIDs(TriID, WID0, WID1, WID2)
```

<a id="sym-1464259"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930b02

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 469 · function

```
UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930b02()
```

Лямбда AST · строки 469–478

```
468 Захват лямбды — [&]
470 Вызывает PopulateOverlay<FVector3f, SrcNormalIDType>( TangentOverlay, MeshIn.GetTangentIDs(), [&MeshIn](const SrcNormalIDType& NID)->FVector3f { return MeshIn.GetTangent(NID); }, [&MeshIn](const SrcTriIDType& TriID, SrcNormalIDType& N0, SrcNormalIDType& N1, SrcNormalIDType& N2)->bool {return MeshIn.GetTangentTri(TriID, N0, N1, N2); }, [&MeshIn](const SrcWedgeIDType& WID)->FVector3f {return MeshIn.GetWedgeTangent(WID); }, [&MeshIn](const SrcTriIDType& TriID, SrcWedgeIDType& WID0, SrcWedgeIDType& WID1, SrcWedgeIDType& WID2)->void { MeshIn.GetWedgeIDs(TriID, WID0, WID1, WID2); } )
```

<a id="sym-1464260"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930b02::__anonc52166930c02

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 473 · function

```
FVector3f UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930b02::__anonc52166930c02(const SrcNormalIDType& NID)
```

Лямбда AST · строки 473–473

```
473 Захват лямбды — [&MeshIn]
473 Возвращает MeshIn.GetTangent(NID)
```

<a id="sym-1464261"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930b02::__anonc52166930d02

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 474 · function

```
bool UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930b02::__anonc52166930d02(const SrcTriIDType& TriID, SrcNormalIDType& N0, SrcNormalIDType& N1, SrcNormalIDType& N2)
```

Лямбда AST · строки 474–474

```
474 Захват лямбды — [&MeshIn]
474 Возвращает MeshIn.GetTangentTri(TriID, N0, N1, N2)
```

<a id="sym-1464262"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930b02::__anonc52166930e02

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 475 · function

```
FVector3f UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930b02::__anonc52166930e02(const SrcWedgeIDType& WID)
```

Лямбда AST · строки 475–475

```
475 Захват лямбды — [&MeshIn]
475 Возвращает MeshIn.GetWedgeTangent(WID)
```

<a id="sym-1464263"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930b02::__anonc52166930f02

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 476 · function

```
void UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166930b02::__anonc52166930f02(const SrcTriIDType& TriID, SrcWedgeIDType& WID0, SrcWedgeIDType& WID1, SrcWedgeIDType& WID2)
```

Лямбда AST · строки 476–476

```
476 Захват лямбды — [&MeshIn]
476 Вызывает MeshIn.GetWedgeIDs(TriID, WID0, WID1, WID2)
```

<a id="sym-1464264"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931002

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 485 · function

```
UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931002()
```

Лямбда AST · строки 485–495

```
484 Захват лямбды — [&]
486 Вызывает PopulateOverlay<FVector3f, SrcNormalIDType>( BiTangentOverlay, MeshIn.GetBiTangentIDs(), [&MeshIn](const SrcNormalIDType& NID)->FVector3f { return MeshIn.GetBiTangent(NID); }, [&MeshIn](const SrcTriIDType& TriID, SrcNormalIDType& N0, SrcNormalIDType& N1, SrcNormalIDType& N2)->bool {return MeshIn.GetBiTangentTri(TriID, N0, N1, N2); }, [&MeshIn](const SrcWedgeIDType& WID)->FVector3f {return MeshIn.GetWedgeBiTangent(WID); }, [&MeshIn](const SrcTriIDType& TriID, SrcWedgeIDType& WID0, SrcWedgeIDType& WID1, SrcWedgeIDType& WID2)->void { MeshIn.GetWedgeIDs(TriID, WID0, WID1, WID2); } )
```

<a id="sym-1464265"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931002::__anonc52166931102

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 489 · function

```
FVector3f UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931002::__anonc52166931102(const SrcNormalIDType& NID)
```

Лямбда AST · строки 489–489

```
489 Захват лямбды — [&MeshIn]
489 Возвращает MeshIn.GetBiTangent(NID)
```

<a id="sym-1464266"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931002::__anonc52166931202

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 490 · function

```
bool UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931002::__anonc52166931202(const SrcTriIDType& TriID, SrcNormalIDType& N0, SrcNormalIDType& N1, SrcNormalIDType& N2)
```

Лямбда AST · строки 490–490

```
490 Захват лямбды — [&MeshIn]
490 Возвращает MeshIn.GetBiTangentTri(TriID, N0, N1, N2)
```

<a id="sym-1464267"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931002::__anonc52166931302

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 491 · function

```
FVector3f UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931002::__anonc52166931302(const SrcWedgeIDType& WID)
```

Лямбда AST · строки 491–491

```
491 Захват лямбды — [&MeshIn]
491 Возвращает MeshIn.GetWedgeBiTangent(WID)
```

<a id="sym-1464268"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931002::__anonc52166931402

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 492 · function

```
void UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931002::__anonc52166931402(const SrcTriIDType& TriID, SrcWedgeIDType& WID0, SrcWedgeIDType& WID1, SrcWedgeIDType& WID2)
```

Лямбда AST · строки 492–492

```
492 Захват лямбды — [&MeshIn]
492 Вызывает MeshIn.GetWedgeIDs(TriID, WID0, WID1, WID2)
```

<a id="sym-1464269"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931502

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 501 · function

```
UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931502()
```

Лямбда AST · строки 501–511

```
500 Захват лямбды — [&]
502 Вызывает PopulateOverlay<FVector4f, SrcColorIDType>( ColorOverlay, MeshIn.GetColorIDs(), [&MeshIn](const SrcColorIDType& CID)->FVector4f { return MeshIn.GetColor(CID); }, [&MeshIn](const SrcTriIDType& TriID, SrcColorIDType& C0, SrcColorIDType& C1, SrcColorIDType& C2)->bool {return MeshIn.GetColorTri(TriID, C0, C1, C2); }, [&MeshIn](const SrcWedgeIDType& WID)->FVector4f {return MeshIn.GetWedgeColor(WID); }, [&MeshIn](const SrcTriIDType& TriID, SrcWedgeIDType& WID0, SrcWedgeIDType& WID1, SrcWedgeIDType& WID2)->void { MeshIn.GetWedgeIDs(TriID, WID0, WID1, WID2); } )
```

<a id="sym-1464270"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931502::__anonc52166931602

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 505 · function

```
FVector4f UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931502::__anonc52166931602(const SrcColorIDType& CID)
```

Лямбда AST · строки 505–505

```
505 Захват лямбды — [&MeshIn]
505 Возвращает MeshIn.GetColor(CID)
```

<a id="sym-1464271"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931502::__anonc52166931702

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 506 · function

```
bool UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931502::__anonc52166931702(const SrcTriIDType& TriID, SrcColorIDType& C0, SrcColorIDType& C1, SrcColorIDType& C2)
```

Лямбда AST · строки 506–506

```
506 Захват лямбды — [&MeshIn]
506 Возвращает MeshIn.GetColorTri(TriID, C0, C1, C2)
```

<a id="sym-1464272"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931502::__anonc52166931802

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 507 · function

```
FVector4f UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931502::__anonc52166931802(const SrcWedgeIDType& WID)
```

Лямбда AST · строки 507–507

```
507 Захват лямбды — [&MeshIn]
507 Возвращает MeshIn.GetWedgeColor(WID)
```

<a id="sym-1464273"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931502::__anonc52166931902

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 508 · function

```
void UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931502::__anonc52166931902(const SrcTriIDType& TriID, SrcWedgeIDType& WID0, SrcWedgeIDType& WID1, SrcWedgeIDType& WID2)
```

Лямбда AST · строки 508–508

```
508 Захват лямбды — [&MeshIn]
508 Вызывает MeshIn.GetWedgeIDs(TriID, WID0, WID1, WID2)
```

<a id="sym-1464274"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931a02

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 519 · function

```
UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931a02()
```

Лямбда AST · строки 519–525

```
518 Захват лямбды — [&]
520 Перебор — for (int32 TriangleID : MeshOut.TriangleIndicesItr())
522   Объявляет — SrcTriIDType SrcTriID = MyBase::ToSrcTriIDMap[TriangleID];
523   Вызывает MaterialIDAttrib->SetValue(TriangleID, MaterialIDFunction(SrcTriID))
```

<a id="sym-1464275"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931b02

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 535 · function

```
UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931b02()
```

Лямбда AST · строки 535–546

```
534 Захват лямбды — [this, &MeshIn, &MeshOut, WeightMapIndex]
536 Объявляет — FDynamicMeshWeightAttribute* WeightMapAttrib = MeshOut.Attributes()->GetWeightLayer(WeightMapIndex);
538 Перебор — for (int32 VertexID : MeshOut.VertexIndicesItr())
540   Объявляет — SrcVertIDType SrcVertID = MyBase::ToSrcVertIDMap[VertexID];
541   Объявляет — float Weight = MeshIn.GetVertexWeight(WeightMapIndex, SrcVertID);
542   Вызывает WeightMapAttrib->SetValue(VertexID, &Weight)
545 Вызывает WeightMapAttrib->SetName( MeshIn.GetWeightMapName(WeightMapIndex) )
```

<a id="sym-1464276"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931c02

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 567 · function

```
UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931c02()
```

Лямбда AST · строки 567–582

```
566 Захват лямбды — [this, &MeshIn, &MeshOut, AttributeIndex]
568 Объявляет — const FName AttribName = MeshIn.GetSkinWeightAttributeName(AttributeIndex);
570 Объявляет — UE::Geometry::FDynamicMeshVertexSkinWeightsAttribute* OutAttribute = MeshOut.Attributes()->GetSkinWeightsAttribute(AttribName);
571 Вызывает checkSlow(OutAttribute != nullptr)
573 Если (OutAttribute)
575   Перебор — for (int32 VertexID : MeshOut.VertexIndicesItr())
577     Объявляет — SrcVertIDType SrcVertID = MyBase::ToSrcVertIDMap[VertexID];
578     Объявляет — UE::AnimationCore::FBoneWeights SkinWeight = MeshIn.GetVertexSkinWeight(AttributeIndex, SrcVertID);
579     Вызывает OutAttribute->SetValue(VertexID, SkinWeight)
```

<a id="sym-1464277"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931d02

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 597 · function

```
UE::Geometry::TToDynamicMesh::PopulateOverlays::__anonc52166931d02()
```

Лямбда AST · строки 597–605

```
596 Захват лямбды — [this, &MeshIn, &MeshOut, BoneNameAttrib, BoneParentIndices, BonePoses, BoneColors, NumBones]
598 Цикл — for (int32 BoneIdx = 0; BoneIdx < NumBones; ++BoneIdx)
600   Вызывает BoneNameAttrib->SetValue(BoneIdx, MeshIn.GetBoneName(BoneIdx))
601   Вызывает BoneParentIndices->SetValue(BoneIdx, MeshIn.GetBoneParentIndex(BoneIdx))
602   Вызывает BonePoses->SetValue(BoneIdx, MeshIn.GetBonePose(BoneIdx))
603   Вызывает BoneColors->SetValue(BoneIdx, MeshIn.GetBoneColor(BoneIdx))
```

<a id="sym-1464278"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlayFromWedgeAttr

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 621 · function

```
void UE::Geometry::TToDynamicMesh::PopulateOverlayFromWedgeAttr(typename TOverlayTraits<AttrType>::OverlayType * Overlay,TFunctionRef<AttrType (const SrcWedgeIDType & WedgeID)> WedgeAttrs,TFunctionRef<void (const SrcTriIDType & SrcTriID,SrcWedgeIDType & WID0,SrcWedgeIDType & WID1,SrcWedgeIDType & WID2)> TriToWedges,bool bWeldIdenticalAttrs=true)
```

AST · строки 621–660

```
627 Объявляет — FDynamicMesh3& MeshOut = *Overlay->GetParentMesh();
628 Объявляет — TAttrWelder<AttrType> AttrWelder(Overlay);
630 Перебор — for (int32 TriangleID : MeshOut.TriangleIndicesItr())
634   Если (Overlay->IsSetTriangle(TriangleID))
636     Переходит к следующей итерации — continue;
639   Объявляет — const SrcTriIDType& SrcTriID = MyBase::ToSrcTriIDMap[TriangleID];
641   Объявляет — SrcWedgeIDType WID[3];
642   Вызывает TriToWedges(SrcTriID, WID[0], WID[1], WID[2])
644   Объявляет — FIndex3i Tri = MeshOut.GetTriangle(TriangleID);
645   Объявляет — FIndex3i AttrTri;
646   Цикл — for (int j = 0; j < 3; ++j)
648     Объявляет — const AttrType& AttrValue = WedgeAttrs(WID[j]);
649     Если (bWeldIdenticalAttrs)
651       Записывает в AttrTri[j] значение AttrWelder.FindOrAddUnique(AttrValue, Tri[j])
653     Иначе
655       Записывает в AttrTri[j] значение Overlay->AppendElement(AttrValue)
658   Вызывает Overlay->SetTriangle(TriangleID, AttrTri)
```

<a id="sym-1464279"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlayFromSharedAttr

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 664 · function

```
void UE::Geometry::TToDynamicMesh::PopulateOverlayFromSharedAttr(typename TOverlayTraits<AttrType>::OverlayType * Overlay,const TArray<SrcAttrIDType> & SrcAttrIDs,TFunctionRef<AttrType (const SrcAttrIDType & AttrID)> SharedAttrValues,TFunctionRef<bool (const SrcTriIDType & SrcTriID,SrcAttrIDType & AttrID0,SrcAttrIDType & AttrID1,SrcAttrIDType & AttrID2)> AttrTriIndices)
```

AST · строки 664–766

```
669 Объявляет — FDynamicMesh3& MeshOut = *Overlay->GetParentMesh();
672 Если (SrcAttrIDs.Num() == 0)
674   Завершает вызов без значения
678 Объявляет — int32 MaxSrcAttrID = -1;
679 Перебор — for (const SrcAttrIDType& SrcAttrID : SrcAttrIDs)
681   Записывает в MaxSrcAttrID значение FMath::Max(MaxSrcAttrID, (int32)SrcAttrID)
683 Объявляет — TArray<int32> FromSrcAttrIDMap;
684 Вызывает FromSrcAttrIDMap.Init(-1, MaxSrcAttrID+1)
686 Перебор — for (const SrcAttrIDType& SrcAttrID : SrcAttrIDs)
688   Объявляет — const AttrType AttrValue = SharedAttrValues(SrcAttrID);
689   Объявляет — const int32 NewIndex = Overlay->AppendElement(AttrValue);
690   Объявляет — int32 SrcAttrID32 = (int32)SrcAttrID;
691   Записывает в FromSrcAttrIDMap[SrcAttrID32] значение NewIndex
695 Перебор — for (int32 TriID : MeshOut.TriangleIndicesItr())
697   Объявляет — const SrcTriIDType SrcTriID = MyBase::ToSrcTriIDMap[TriID];
698   Объявляет — SrcAttrIDType SrcAttrTri[3];
699   Объявляет — bool bHasValidAttrTri = AttrTriIndices(SrcTriID, SrcAttrTri[0], SrcAttrTri[1], SrcAttrTri[2]);
701   Если (!bHasValidAttrTri)
704     Переходит к следующей итерации — continue;
708   Объявляет — FIndex3i AttrTri(FromSrcAttrIDMap[(int32)SrcAttrTri[0]], FromSrcAttrIDMap[(int32)SrcAttrTri[1]], FromSrcAttrIDMap[(int32)SrcAttrTri[2]]);
716   Объявляет — const FIndex3i ParentTriangle = MeshOut.GetTriangle(TriID);
717   Цикл — for (int i = 0; i < 3; ++i)
719     Объявляет — int32 ParentVID = Overlay->GetParentVertex(AttrTri[i]);
720     Если (ParentVID != FDynamicMesh3::InvalidID && ParentVID != ParentTriangle[i])
722       Объявляет — const AttrType AttrValue = SharedAttrValues(SrcAttrTri[i]);
723       Записывает в AttrTri[i] значение Overlay->AppendElement(AttrValue)
731   Если (AttrTri[0] == AttrTri[1] && AttrTri[0] == AttrTri[2])
733     Объявляет — const AttrType AttrValue = SharedAttrValues(SrcAttrTri[0]);
734     Записывает в AttrTri[0] значение Overlay->AppendElement(AttrValue)
735     Записывает в AttrTri[1] значение Overlay->AppendElement(AttrValue)
736     Записывает в AttrTri[2] значение Overlay->AppendElement(AttrValue)
739   Иначе
741     Если (AttrTri[0] == AttrTri[1])
743       Объявляет — const AttrType AttrValue = SharedAttrValues(SrcAttrTri[0]);
744       Записывает в AttrTri[0] значение Overlay->AppendElement(AttrValue)
745       Записывает в AttrTri[1] значение Overlay->AppendElement(AttrValue)
747     Если (AttrTri[0] == AttrTri[2])
749       Объявляет — const AttrType AttrValue = SharedAttrValues(SrcAttrTri[0]);
750       Записывает в AttrTri[0] значение Overlay->AppendElement(AttrValue)
751       Записывает в AttrTri[2] значение Overlay->AppendElement(AttrValue)
753     Если (AttrTri[1] == AttrTri[2])
755       Объявляет — const AttrType AttrValue = SharedAttrValues(SrcAttrTri[1]);
756       Записывает в AttrTri[1] значение Overlay->AppendElement(AttrValue)
757       Записывает в AttrTri[2] значение Overlay->AppendElement(AttrValue)
763   Вызывает Overlay->SetTriangle(TriID, AttrTri)
```

<a id="sym-1464280"></a>

## UE::Geometry::TToDynamicMesh::PopulateOverlay

Source/Runtime/MeshConversion/Public/ToDynamicMesh.h, строка 769 · function

```
void UE::Geometry::TToDynamicMesh::PopulateOverlay(typename TOverlayTraits<AttrType>::OverlayType * Overlay,const TArray<SrcAttrIDType> & SrcAttrIDs,TFunctionRef<AttrType (const SrcAttrIDType & AttrID)> SharedAttrValues,TFunctionRef<bool (const SrcTriIDType & SrcTriID,SrcAttrIDType & AttrID0,SrcAttrIDType & AttrID1,SrcAttrIDType & AttrID2)> AttrTriIndices,TFunctionRef<AttrType (const SrcWedgeIDType & WegdeID)> WedgeAttrs,TFunctionRef<void (const SrcTriIDType & SrcTriID,SrcWedgeIDType & WID0,SrcWedgeIDType & WID1,SrcWedgeIDType & WID2)> TriToWedges)
```

AST · строки 769–779

```
776 Вызывает PopulateOverlayFromSharedAttr(Overlay, SrcAttrIDs, SharedAttrValues, AttrTriIndices)
778 Вызывает PopulateOverlayFromWedgeAttr(Overlay, WedgeAttrs, TriToWedges)
```

<a id="sym-1464281"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/MeshConversionEngineTypes/Private/DynamicMeshToSkeleton.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDynamicMeshToSkeleton,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1464282"></a>

## UE::Conversion::Private::DoesParentChainMatch

Source/Runtime/MeshConversionEngineTypes/Private/DynamicMeshToSkeleton.cpp, строка 20 · function

```
bool UE::Conversion::Private::DoesParentChainMatch(int32 StartBoneIndex,const FReferenceSkeleton & SkeletonRefSkel,const FDynamicMesh3 & InDynamicMesh,const TMap<FName,int32> & BoneNameToID)
```

AST · строки 20–52

```
22 Объявляет — const int32* FoundMeshBoneIndex = BoneNameToID.Find(SkeletonRefSkel.GetBoneName(StartBoneIndex));
23 Если (!FoundMeshBoneIndex)
25   Возвращает false
28 Объявляет — const FDynamicMeshBoneNameAttribute* BoneNames = InDynamicMesh.Attributes()->GetBoneNames();
29 Объявляет — const FDynamicMeshBoneParentIndexAttribute* BoneParentIndices = InDynamicMesh.Attributes()->GetBoneParentIndices();
31 Объявляет — int32 SkeletonBoneIndex = StartBoneIndex;
32 Объявляет — int32 MeshBoneIndex = *FoundMeshBoneIndex;
34 Тело цикла — do
36   Объявляет — const int32 ParentSkeletonIndex = SkeletonRefSkel.GetParentIndex(SkeletonBoneIndex);
37   Объявляет — const int32 ParentMeshBoneIndex = BoneParentIndices->GetValue(MeshBoneIndex);
39   Если (ParentSkeletonIndex == INDEX_NONE || ParentMeshBoneIndex == INDEX_NONE)
41     Возвращает ParentSkeletonIndex == ParentMeshBoneIndex
44   Если (SkeletonRefSkel.GetBoneName(ParentSkeletonIndex) != BoneNames->GetValue(ParentMeshBoneIndex))
46     Возвращает false
49   Записывает в SkeletonBoneIndex значение ParentSkeletonIndex
50   Записывает в MeshBoneIndex значение ParentMeshBoneIndex
34 Условие продолжения — (true)
```

<a id="sym-1464283"></a>

## UE::Conversion::IsDynamicMeshCompatibleWithSkeleton

Source/Runtime/MeshConversionEngineTypes/Private/DynamicMeshToSkeleton.cpp, строка 55 · function

```
bool UE::Conversion::IsDynamicMeshCompatibleWithSkeleton(const FDynamicMesh3 & InDynamicMesh,const USkeleton & Skeleton,bool bDoParentChainCheck)
```

AST · строки 55–123

```
57 Если (!InDynamicMesh.HasAttributes() || !InDynamicMesh.Attributes()->HasBones())
59   Возвращает false
62 Объявляет — const FReferenceSkeleton& SkeletonRefSkel = Skeleton.GetReferenceSkeleton();
63 Если (SkeletonRefSkel.GetRawBoneNum() == 0)
65   Возвращает false
68 Объявляет — const FDynamicMeshBoneNameAttribute* BoneNames = InDynamicMesh.Attributes()->GetBoneNames();
69 Объявляет — const FDynamicMeshBoneParentIndexAttribute* BoneParentIndices = InDynamicMesh.Attributes()->GetBoneParentIndices();
70 Объявляет — const int32 NumBones = InDynamicMesh.Attributes()->GetNumBones();
72 Объявляет — TMap<FName, int32> BoneNameToIndex;
73 Вызывает BoneNameToIndex.Reserve(NumBones)
74 Цикл — for (int32 BoneIdx = 0; BoneIdx < NumBones; ++BoneIdx)
76   Вызывает BoneNameToIndex.Add(BoneNames->GetValue(BoneIdx), BoneIdx)
79 Объявляет — int32 NumOfBoneMatches = 0;
81 Цикл — for (int32 MeshBoneIndex = 0; MeshBoneIndex < NumBones; ++MeshBoneIndex)
83   Объявляет — const FName MeshBoneName = BoneNames->GetValue(MeshBoneIndex);
84   Объявляет — int32 SkeletonBoneIndex = SkeletonRefSkel.FindBoneIndex(MeshBoneName);
85   Если (SkeletonBoneIndex != INDEX_NONE)
87     Операция — ++NumOfBoneMatches
89     Если (bDoParentChainCheck && !Private::DoesParentChainMatch(SkeletonBoneIndex, SkeletonRefSkel, InDynamicMesh, BoneNameToIndex))
91       Вызывает UE_LOGF(LogDynamicMeshToSkeleton, Verbose, "%ls : Hierarchy does not match.", *MeshBoneName.ToString())
92       Возвращает false
95   Иначе
97     Объявляет — int32 CurrentMeshBoneIndex = MeshBoneIndex;
98     Цикл с условием — while (SkeletonBoneIndex == INDEX_NONE)
100       Записывает в CurrentMeshBoneIndex значение BoneParentIndices->GetValue(CurrentMeshBoneIndex)
101       Если (CurrentMeshBoneIndex == INDEX_NONE)
103         Выходит из ближайшего цикла или switch — break;
105       Записывает в SkeletonBoneIndex значение SkeletonRefSkel.FindBoneIndex(BoneNames->GetValue(CurrentMeshBoneIndex))
108     Если (SkeletonBoneIndex == INDEX_NONE)
110       Вызывает UE_LOGF(LogDynamicMeshToSkeleton, Verbose, "%ls : Missing joint on skeleton.  Make sure to assign to the skeleton.", *MeshBoneName.ToString())
111       Возвращает false
114     Если (bDoParentChainCheck && !Private::DoesParentChainMatch(SkeletonBoneIndex, SkeletonRefSkel, InDynamicMesh, BoneNameToIndex))
116       Вызывает UE_LOGF(LogDynamicMeshToSkeleton, Verbose, "%ls : Hierarchy does not match.", *MeshBoneName.ToString())
117       Возвращает false
122 Возвращает NumOfBoneMatches > 0
```

<a id="sym-1464284"></a>

## UE::Geometry::FGeometryCollectionToDynamicMeshes::GetCollectionTransforms

Source/Runtime/MeshConversionEngineTypes/Private/GeometryCollectionToDynamicMesh.cpp, строка 24 · function

```
TConstArrayView<FTransform3f> UE::Geometry::FGeometryCollectionToDynamicMeshes::GetCollectionTransforms(const FManagedArrayCollection & Collection)
```

AST · строки 24–35

```
26 Объявляет — const GeometryCollection::Facades::FCollectionTransformFacade TransformFacade(Collection);
27 Если (TransformFacade.IsValid())
29   Если (const TManagedArray<FTransform3f>* Transforms = TransformFacade.FindTransforms())
31     Возвращает TConstArrayView<FTransform3f>(Transforms->GetConstArray())
34 Возвращает TConstArrayView<FTransform3f>()
```

<a id="sym-1464285"></a>

## UE::Geometry::FGeometryCollectionToDynamicMeshes::InitHelper

Source/Runtime/MeshConversionEngineTypes/Private/GeometryCollectionToDynamicMesh.cpp, строка 37 · function

```
bool UE::Geometry::FGeometryCollectionToDynamicMeshes::InitHelper(const FManagedArrayCollection & Collection,bool bTransformInComponentSpace,TConstArrayView<FTransform3f> Transforms,bool bAllTransforms,TConstArrayView<int32> TransformIndices,const FToMeshOptions & Options)
```

AST · строки 37–279

```
39 Вызывает Meshes.Reset()
41 Объявляет — const GeometryCollection::Facades::FCollectionMeshFacade MeshFacade(Collection);
42 Если (!MeshFacade.IsValid())
44   Возвращает false
46 Объявляет — TManagedArrayAccessor<int32> ParentAttribute(Collection, FTransformCollection::ParentAttribute, FTransformCollection::TransformGroup);
47 Если (!ParentAttribute.IsValid())
49   Возвращает false
51 Объявляет — TManagedArrayAccessor<int32> SimTypeAttribute(Collection, FGeometryCollection::SimulationTypeAttribute, FTransformCollection::TransformGroup);
53 Если (Transforms.IsEmpty())
55   Возвращает true
58 Объявляет — const GeometryCollection::UV::FConstUVLayers UVLayers = GeometryCollection::UV::FindActiveUVLayers(Collection);
60 Объявляет — TConstArrayView<int32> UseTransformIndices = TransformIndices;
61 Объявляет — TArray<int32> LocalTransformIndices;
62 Если (bAllTransforms)
64   Вызывает LocalTransformIndices.SetNum(Transforms.Num())
65   Цикл — for (int32 Idx = 0; Idx < Transforms.Num(); ++Idx)
67     Записывает в LocalTransformIndices[Idx] значение Idx
69   Записывает в UseTransformIndices значение TConstArrayView<int32>(LocalTransformIndices)
72 Перебор — for (int32 TransformIdx : UseTransformIndices)
74   Объявляет — int32 GeometryIdx = MeshFacade.TransformToGeometryIndexAttribute[TransformIdx];
75   Если (GeometryIdx == INDEX_NONE)
78     Переходит к следующей итерации — continue;
80   Если (SimTypeAttribute.IsValid() && SimTypeAttribute[TransformIdx] != FGeometryCollection::ESimulationTypes::FST_Rigid)
84     Переходит к следующей итерации — continue;
87   Объявляет — FTransformSRT3d CollectionToLocal;
88   Если (bTransformInComponentSpace)
90     Записывает в CollectionToLocal значение FTransformSRT3d(FTransform(Transforms[TransformIdx]) * Options.Transform)
92   Иначе
94     Записывает в CollectionToLocal значение FTransformSRT3d(GeometryCollectionAlgo::GlobalMatrix(Transforms, TArrayView<const int32>(ParentAttribute.Get().GetConstArray()), TransformIdx) * Options.Transform)
97   Объявляет — int32 AddedMeshIdx = Meshes.Emplace();
98   Объявляет — FMeshInfo& MeshData = Meshes[AddedMeshIdx];
99   Записывает в MeshData.Transform значение FTransform(CollectionToLocal)
100   Записывает в MeshData.TransformIndex значение TransformIdx
101   Записывает в MeshData.Mesh значение MakeUnique<FDynamicMesh3>()
102   Объявляет — FDynamicMesh3& Mesh = *MeshData.Mesh;
104   Вызывает Mesh.EnableAttributes()
105   Вызывает Mesh.Attributes()->EnableMaterialID()
106   Вызывает Mesh.Attributes()->EnablePrimaryColors()
107   Вызывает Mesh.Attributes()->EnableTangents()
108   Вызывает Mesh.Attributes()->SetNumUVLayers(UVLayers.Num())
109   Объявляет — bool bInvisiblePolygroup = Options.InvisibleFaces != EInvisibleFaceConversion::TagWithPolygroup;
110   Объявляет — int32 NumCustomPolygroupLayers = (int32)Options.bInternalFaceTagsAsPolygroups + (int32)bInvisiblePolygroup;
111   Объявляет — FDynamicMeshPolygroupAttribute* InternalFacePolygroups = nullptr;
112   Объявляет — FDynamicMeshPolygroupAttribute* VisibleFacePolygroups = nullptr;
113   Вызывает Mesh.Attributes()->SetNumPolygroupLayers(NumCustomPolygroupLayers)
115   Объявляет — int32 CustomLayerIdx = 0;
116   Если (Options.bInternalFaceTagsAsPolygroups)
118     Записывает в InternalFacePolygroups значение Mesh.Attributes()->GetPolygroupLayer(CustomLayerIdx)
119     Вызывает InternalFacePolygroups->SetName(InternalFacePolyGroupName())
120     Операция — CustomLayerIdx++
122   Если (bInvisiblePolygroup)
124     Записывает в VisibleFacePolygroups значение Mesh.Attributes()->GetPolygroupLayer(CustomLayerIdx)
125     Вызывает VisibleFacePolygroups->SetName(VisibleFacePolyGroupName())
126     Операция — CustomLayerIdx++
130   Объявляет — const int32 VertexStart = MeshFacade.VertexStartAttribute[GeometryIdx];
131   Объявляет — const int32 VertexCount = MeshFacade.VertexCountAttribute[GeometryIdx];
132   Объявляет — const TArray<FVector3f>& VertexPositions = MeshFacade.VertexAttribute.Get().GetConstArray();
133   Объявляет — const TArray<FLinearColor>& VertexColors = MeshFacade.ColorAttribute.Get().GetConstArray();
134   Объявляет — const TArray<FVector3f>& VertexNormals = MeshFacade.NormalAttribute.Get().GetConstArray();
135   Объявляет — const TArray<FVector3f>& VertexTangents = MeshFacade.NormalAttribute.Get().GetConstArray();
136   Объявляет — const TArray<FVector3f>& VertexBitangents = MeshFacade.NormalAttribute.Get().GetConstArray();
138   Цикл — for (int32 Idx = VertexStart, N = VertexStart + VertexCount; Idx < N; ++Idx)
140     Объявляет — FVector3d Position = CollectionToLocal.TransformPosition(FVector3d(VertexPositions[Idx]));
141     Объявляет — int32 VID = Mesh.AppendVertex(Position);
143     Объявляет — const int32 ColorEID = Mesh.Attributes()->PrimaryColors()->AppendElement((FVector4f)VertexColors[Idx]);
144     Вызывает checkSlow(ColorEID == VID)
145     Объявляет — const int32 NormalEID = Mesh.Attributes()->PrimaryNormals()->AppendElement(VertexNormals[Idx]);
146     Вызывает checkSlow(NormalEID == VID)
147     Объявляет — const int32 TangentEID = Mesh.Attributes()->PrimaryTangents()->AppendElement(VertexTangents[Idx]);
148     Вызывает checkSlow(TangentEID == VID)
149     Объявляет — const int32 BiTangentEID = Mesh.Attributes()->PrimaryBiTangents()->AppendElement(VertexBitangents[Idx]);
150     Вызывает checkSlow(BiTangentEID == VID)
151     Цикл — for (int32 UVLayer = 0; UVLayer < UVLayers.Num(); ++UVLayer)
153       Объявляет — const int32 UVElID = Mesh.Attributes()->GetUVLayer(UVLayer)->AppendElement(UVLayers[UVLayer][Idx]);
154       Вызывает checkSlow(UVElID == VID)
160   Объявляет — FIntVector VertexOffset(VertexStart, VertexStart, VertexStart);
161   Объявляет — const int32 FaceStart = MeshFacade.FaceStartAttribute[GeometryIdx];
162   Объявляет — const int32 FaceCount = MeshFacade.FaceCountAttribute[GeometryIdx];
164   Объявляет — const TArray<FIntVector>& FacesArray = MeshFacade.IndicesAttribute.Get().GetConstArray();
165   Объявляет — const TBitArray<>& VisibleArray = MeshFacade.VisibleAttribute.Get().GetConstArray();
166   Объявляет — const TBitArray<>& InternalArray = MeshFacade.InternalAttribute.Get().GetConstArray();
167   Объявляет — const TArray<int32>& MaterialIDs = MeshFacade.MaterialIDAttribute.Get().GetConstArray();
169   Объявляет — bool bSrcIsManifold = true;
171   Цикл — for (int32 FaceIdx = FaceStart, N = FaceStart + FaceCount; FaceIdx < N; ++FaceIdx)
173     Если (Options.InvisibleFaces == EInvisibleFaceConversion::Skip && !VisibleArray[FaceIdx])
175       Переходит к следующей итерации — continue;
177     Объявляет — FIndex3i AddTri = FacesArray[FaceIdx] - VertexOffset;
178     Объявляет — int32 TID = Mesh.AppendTriangle(AddTri, 0);
179     Если (TID == FDynamicMesh3::NonManifoldID)
181       Записывает в bSrcIsManifold значение false
183       Объявляет — int E0 = Mesh.FindEdge(AddTri[0], AddTri[1]);
184       Объявляет — int E1 = Mesh.FindEdge(AddTri[1], AddTri[2]);
185       Объявляет — int E2 = Mesh.FindEdge(AddTri[2], AddTri[0]);
188       Объявляет — bool bDuplicate[3] = { false, false, false };
189       Если (E0 != FDynamicMesh3::InvalidID && Mesh.IsBoundaryEdge(E0) == false)
191         Записывает в bDuplicate[0] значение true
192         Записывает в bDuplicate[1] значение true
194       Если (E1 != FDynamicMesh3::InvalidID && Mesh.IsBoundaryEdge(E1) == false)
196         Записывает в bDuplicate[1] значение true
197         Записывает в bDuplicate[2] значение true
199       Если (E2 != FDynamicMesh3::InvalidID && Mesh.IsBoundaryEdge(E2) == false)
201         Записывает в bDuplicate[2] значение true
202         Записывает в bDuplicate[0] значение true
204       Цикл — for (int32 SubIdx = 0; SubIdx < 3; ++SubIdx)
206         Если (bDuplicate[SubIdx])
209           Объявляет — int32 ToDupVID = AddTri[SubIdx];
210           Объявляет — FVector3d Position = Mesh.GetVertex(ToDupVID);
211           Объявляет — int32 NewVID = Mesh.AppendVertex(Position);
212           Объявляет — int32 ColorEID = Mesh.Attributes()->PrimaryColors()->AppendElement(Mesh.Attributes()->PrimaryColors()->GetElement(ToDupVID));
213           Вызывает checkSlow(ColorEID == NewVID)
214           Цикл — for (int32 NormalLayerIdx = 0; NormalLayerIdx < 3; ++NormalLayerIdx)
216             Объявляет — const int32 NormalEID = Mesh.Attributes()->GetNormalLayer(NormalLayerIdx)->AppendElement(Mesh.Attributes()->GetNormalLayer(NormalLayerIdx)->GetElement(ToDupVID));
217             Вызывает checkSlow(NormalEID == NewVID)
219           Цикл — for (int32 UVLayer = 0; UVLayer < UVLayers.Num(); ++UVLayer)
221             Объявляет — const int32 UVElID = Mesh.Attributes()->GetUVLayer(UVLayer)->AppendElement(Mesh.Attributes()->GetUVLayer(UVLayer)->GetElement(ToDupVID));
222             Вызывает checkSlow(UVElID == NewVID)
225           Записывает в AddTri[SubIdx] значение NewVID
230       Записывает в TID значение Mesh.AppendTriangle(AddTri)
231       Вызывает checkSlow(TID != FDynamicMesh3::NonManifoldID)
233     Если (TID < 0)
235       Переходит к следующей итерации — continue;
238     Вызывает Mesh.Attributes()->PrimaryColors()->SetTriangle(TID, AddTri, false)
239     Цикл — for (int32 NormalLayerIdx = 0; NormalLayerIdx < 3; ++NormalLayerIdx)
241       Вызывает Mesh.Attributes()->GetNormalLayer(NormalLayerIdx)->SetTriangle(TID, AddTri, false)
243     Цикл — for (int32 UVLayerIdx = 0; UVLayerIdx < UVLayers.Num(); ++UVLayerIdx)
245       Вызывает Mesh.Attributes()->GetUVLayer(UVLayerIdx)->SetTriangle(TID, AddTri, false)
248     Вызывает Mesh.Attributes()->GetMaterialID()->SetValue(TID, MaterialIDs[FaceIdx])
249     Если (InternalFacePolygroups)
251       Вызывает InternalFacePolygroups->SetValue(TID, 1 + (int32)InternalArray[FaceIdx])
253     Если (VisibleFacePolygroups)
255       Вызывает VisibleFacePolygroups->SetValue(TID, 1 + (int32)VisibleArray[FaceIdx])
260   Если (!Options.bSaveIsolatedVertices)
262     Объявляет — FDynamicMeshEditor Editor(&Mesh);
263     Вызывает Editor.RemoveIsolatedVertices()
266   Если (Options.bWeldVertices)
268     Объявляет — FMergeCoincidentMeshEdges Welder(&Mesh);
269     Записывает в Welder.MergeVertexTolerance значение FMathd::Epsilon
270     Записывает в Welder.bWeldAttrsOnMergedEdges значение true
271     Вызывает Welder.Apply()
275   Вызывает Mesh.CompactInPlace()
278 Возвращает true
```

<a id="sym-1464286"></a>

## UE::Geometry::FGeometryCollectionToDynamicMeshes::Init

Source/Runtime/MeshConversionEngineTypes/Private/GeometryCollectionToDynamicMesh.cpp, строка 282 · function

```
bool UE::Geometry::FGeometryCollectionToDynamicMeshes::Init(const FManagedArrayCollection & Collection,const FToMeshOptions & Options)
```

AST · строки 282–285

```
284 Возвращает InitHelper(Collection, false, GetCollectionTransforms(Collection), true, TConstArrayView<int32>(), Options)
```

<a id="sym-1464287"></a>

## UE::Geometry::FGeometryCollectionToDynamicMeshes::InitFromTransformSelection

Source/Runtime/MeshConversionEngineTypes/Private/GeometryCollectionToDynamicMesh.cpp, строка 287 · function

```
bool UE::Geometry::FGeometryCollectionToDynamicMeshes::InitFromTransformSelection(const FManagedArrayCollection & Collection,TConstArrayView<int32> TransformIndices,const FToMeshOptions & Options)
```

AST · строки 287–290

```
289 Возвращает InitHelper(Collection, false, GetCollectionTransforms(Collection), false, TransformIndices, Options)
```

<a id="sym-1464288"></a>

## UE::Geometry::__anon7819eeed0111::TUniqueMeshVertex::TUniqueMeshVertex

Source/Runtime/MeshConversionEngineTypes/Private/GeometryCollectionToDynamicMesh.cpp, строка 307 · function

```
UE::Geometry::__anon7819eeed0111::TUniqueMeshVertex::TUniqueMeshVertex()
```

Передаёт управление InitEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 307–310

```
309 Вызывает InitEmpty()
```

<a id="sym-1464289"></a>

## UE::Geometry::__anon7819eeed0111::TUniqueMeshVertex::TUniqueMeshVertex

Source/Runtime/MeshConversionEngineTypes/Private/GeometryCollectionToDynamicMesh.cpp, строка 311 · function

```
UE::Geometry::__anon7819eeed0111::TUniqueMeshVertex::TUniqueMeshVertex(const FDynamicMesh3 & Mesh,int32 TID,int32 SubIdx)
```

AST · строки 311–337

```
313 Если (!Mesh.HasAttributes())
315   Вызывает InitEmpty()
316   Завершает вызов без значения
318 Объявляет — const int32 NumNormalLayers = FMath::Min(3, Mesh.Attributes()->NumNormalLayers());
319 Цикл — for (int32 NormalLayerIdx = 0; NormalLayerIdx < NumNormalLayers; ++NormalLayerIdx)
321   Записывает в NormalEIDs[NormalLayerIdx] значение Mesh.Attributes()->GetNormalLayer(NormalLayerIdx)->GetTriangle(TID)[SubIdx]
323 Цикл — for (int32 NormalLayerIdx = NumNormalLayers; NormalLayerIdx < 3; ++NormalLayerIdx)
325   Записывает в NormalEIDs[NormalLayerIdx] значение -1
327 Записывает в ColorEID значение Mesh.Attributes()->PrimaryColors() ? Mesh.Attributes()->PrimaryColors()->GetTriangle(TID)[SubIdx] : -1
328 Объявляет — int32 NumUVs = FMath::Min(MaxUVLayers, Mesh.Attributes()->NumUVLayers());
329 Цикл — for (int32 UVIdx = 0; UVIdx < NumUVs; ++UVIdx)
331   Записывает в UVsEIDs[UVIdx] значение (Mesh.Attributes()->GetUVLayer(UVIdx)->GetTriangle(TID)[SubIdx])
333 Цикл — for (int32 UVIdx = NumUVs; UVIdx < MaxUVLayers; ++UVIdx)
335   Записывает в UVsEIDs[UVIdx] значение INDEX_NONE
```

<a id="sym-1464290"></a>

## UE::Geometry::__anon7819eeed0111::TUniqueMeshVertex::InitEmpty

Source/Runtime/MeshConversionEngineTypes/Private/GeometryCollectionToDynamicMesh.cpp, строка 339 · function

```
void UE::Geometry::__anon7819eeed0111::TUniqueMeshVertex::InitEmpty()
```

AST · строки 339–347

```
341 Записывает в ColorEID значение -1
342 Записывает в NormalEIDs значение { -1,-1,-1 }
343 Цикл — for (int32 UVIdx = 0; UVIdx < MaxUVLayers; ++UVIdx)
345   Записывает в UVsEIDs[UVIdx] значение -1
```

<a id="sym-1464291"></a>

## UE::Geometry::__anon7819eeed0111::TUniqueMeshVertex::operator ==

Source/Runtime/MeshConversionEngineTypes/Private/GeometryCollectionToDynamicMesh.cpp, строка 349 · function

```
bool UE::Geometry::__anon7819eeed0111::TUniqueMeshVertex::operator ==(const TUniqueMeshVertex & Other) const
```

AST · строки 349–364

```
352 Объявляет — bool bEquality = true;
353 Цикл — for (int32 UVLayerIdx = 0; UVLayerIdx < MaxUVLayers; ++UVLayerIdx)
355   Обновляет bEquality операцией &= с (this->UVsEIDs[UVLayerIdx] == Other.UVsEIDs[UVLayerIdx])
357 Обновляет bEquality операцией &= с (this->NormalEIDs[0] == Other.NormalEIDs[0])
358 Обновляет bEquality операцией &= с (this->NormalEIDs[1] == Other.NormalEIDs[1])
359 Обновляет bEquality операцией &= с (this->NormalEIDs[2] == Other.NormalEIDs[2])
360 Обновляет bEquality операцией &= с (this->ColorEID == Other.ColorEID)
363 Возвращает bEquality
```

<a id="sym-1464292"></a>

## UE::Geometry::FGeometryCollectionToDynamicMeshes::UpdateGeometryCollection

Source/Runtime/MeshConversionEngineTypes/Private/GeometryCollectionToDynamicMesh.cpp, строка 369 · function

```
bool UE::Geometry::FGeometryCollectionToDynamicMeshes::UpdateGeometryCollection(FGeometryCollection & Collection,const FToCollectionOptions & Options) const
```

AST · строки 369–466

```
371 Объявляет — bool bAllSucceeded = true;
373 Объявляет — int32 NumGeometry = Collection.NumElements(FGeometryCollection::GeometryGroup);
374 Объявляет — TArray<int32> NewFaceCounts, NewVertexCounts;
375 Вызывает NewFaceCounts.SetNumUninitialized(NumGeometry)
376 Вызывает NewVertexCounts.SetNumUninitialized(NumGeometry)
377 Цикл — for (int32 GeomIdx = 0; GeomIdx < Collection.FaceCount.Num(); GeomIdx++)
379   Записывает в NewFaceCounts[GeomIdx] значение Collection.FaceCount[GeomIdx]
380   Записывает в NewVertexCounts[GeomIdx] значение Collection.VertexCount[GeomIdx]
382 Объявляет — bool bNeedsSplits = false, bNeedsResize = false;
384 Объявляет — TArray<TUniqueMeshVertex<>> Uniques;
385 Объявляет — auto CountUniqueVerts = [&Uniques](const FDynamicMesh3& Mesh) { int32 Count = 0; for (int32 VID : Mesh.VertexIndicesItr()) { Uniques.Reset(); for (int32 TID : Mesh.VtxTrianglesItr(VID)) { FIndex3i Tri = Mesh.GetTriangle(TID); int32 SubIdx = Tri.IndexOf(VID); Uniques.AddUnique(TUniqueMeshVertex<>(Mesh, TID, SubIdx)); } Count += FMath::Max(1, Uniques.Num()); } return Count; };
401 Объявляет — int32 NeedsAppend = 0;
402 Цикл — for (int MeshIdx = 0; MeshIdx < Meshes.Num(); MeshIdx++)
404   Объявляет — const FMeshInfo& MeshData = Meshes[MeshIdx];
405   Если (MeshData.Mesh.IsValid())
407     Если (Collection.TransformToGeometryIndex.IsValidIndex(MeshData.TransformIndex))
409       Объявляет — int32 GeomIdx = Collection.TransformToGeometryIndex[MeshData.TransformIndex];
410       Объявляет — int32 PrevTriCount = NewFaceCounts[GeomIdx];
411       Записывает в NewFaceCounts[GeomIdx] значение MeshData.Mesh->TriangleCount()
412       Записывает в bNeedsResize значение bNeedsResize || NewFaceCounts[GeomIdx] != PrevTriCount
413       Объявляет — int32 PrevVertexCount = NewVertexCounts[GeomIdx];
414       Записывает в NewVertexCounts[GeomIdx] значение CountUniqueVerts(*MeshData.Mesh)
415       Записывает в bNeedsSplits значение bNeedsSplits || NewVertexCounts[GeomIdx] != MeshData.Mesh->VertexCount()
416       Записывает в bNeedsResize значение bNeedsResize || NewVertexCounts[GeomIdx] != PrevVertexCount
418     Иначе
420       Операция — ++NeedsAppend
425 Если (bNeedsResize)
427   Объявляет — bool bDoValidation = false;
428   Ветка препроцессора — #if UE_BUILD_DEBUG
429     Записывает в bDoValidation значение true
431   Вызывает GeometryCollectionAlgo::ResizeGeometries(&Collection, NewFaceCounts, NewVertexCounts, bDoValidation)
434 Цикл — for (int MeshIdx = 0; MeshIdx < Meshes.Num(); MeshIdx++)
436   Объявляет — const FMeshInfo& MeshData = Meshes[MeshIdx];
437   Если (!MeshData.Mesh.IsValid() || !Collection.TransformToGeometryIndex.IsValidIndex(MeshData.TransformIndex))
440     Переходит к следующей итерации — continue;
442   Объявляет — const FDynamicMesh3& Mesh = *MeshData.Mesh;
443   Объявляет — int32 GeometryIdx = Collection.TransformToGeometryIndex[MeshData.TransformIndex];
444   Объявляет — bool bSucceeded = UpdateCollection(MeshData.Transform, Mesh, GeometryIdx, Collection, Options);
445   Обновляет bAllSucceeded операцией &= с bSucceeded
447 Если (NeedsAppend > 0)
449   Цикл — for (int MeshIdx = 0; MeshIdx < Meshes.Num(); MeshIdx++)
451     Объявляет — const FMeshInfo& MeshData = Meshes[MeshIdx];
452     Если (!MeshData.Mesh.IsValid() || Collection.TransformToGeometryIndex.IsValidIndex(MeshData.TransformIndex))
455       Переходит к следующей итерации — continue;
457     Объявляет — const FDynamicMesh3& Mesh = *MeshData.Mesh;
458     Объявляет — const int32 NewTransformIdx = AppendMeshToCollection(Collection, Mesh, MeshData.Transform, Options);
460     Объявляет — bool bSucceeded = NewTransformIdx != INDEX_NONE;
461     Обновляет bAllSucceeded операцией &= с bSucceeded
465 Возвращает bAllSucceeded
```

<a id="sym-1464293"></a>

## UE::Geometry::FGeometryCollectionToDynamicMeshes::UpdateGeometryCollection::__anon7819eeed0202

Source/Runtime/MeshConversionEngineTypes/Private/GeometryCollectionToDynamicMesh.cpp, строка 386 · function

```
UE::Geometry::FGeometryCollectionToDynamicMeshes::UpdateGeometryCollection::__anon7819eeed0202(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 386–400

```
385 Захват лямбды — [&Uniques]
387 Объявляет — int32 Count = 0;
388 Перебор — for (int32 VID : Mesh.VertexIndicesItr())
390   Вызывает Uniques.Reset()
391   Перебор — for (int32 TID : Mesh.VtxTrianglesItr(VID))
393     Объявляет — FIndex3i Tri = Mesh.GetTriangle(TID);
394     Объявляет — int32 SubIdx = Tri.IndexOf(VID);
395     Вызывает Uniques.AddUnique(TUniqueMeshVertex<>(Mesh, TID, SubIdx))
397   Обновляет Count операцией += с FMath::Max(1, Uniques.Num())
399 Возвращает Count
```

<a id="sym-1464294"></a>

## UE::Geometry::FGeometryCollectionToDynamicMeshes::AppendMeshToCollection

Source/Runtime/MeshConversionEngineTypes/Private/GeometryCollectionToDynamicMesh.cpp, строка 468 · function

```
int32 UE::Geometry::FGeometryCollectionToDynamicMeshes::AppendMeshToCollection(FGeometryCollection & Collection,const FDynamicMesh3 & Mesh,const FTransform & MeshTransform,const FToCollectionOptions & Options)
```

AST · строки 468–552

```
470 Объявляет — TArray<TUniqueMeshVertex<>> Uniques;
471 Объявляет — auto CountUniqueVerts = [&Uniques](const FDynamicMesh3& Mesh) { int32 Count = 0; for (int32 VID : Mesh.VertexIndicesItr()) { Uniques.Reset(); for (int32 TID : Mesh.VtxTrianglesItr(VID)) { FIndex3i Tri = Mesh.GetTriangle(TID); int32 SubIdx = Tri.IndexOf(VID); Uniques.AddUnique(TUniqueMeshVertex<>(Mesh, TID, SubIdx)); } Count += FMath::Max(1, Uniques.Num()); } return Count; };
488 Объявляет — const int32 GeometryIdx = Collection.AddElements(1, FGeometryCollection::GeometryGroup);
489 Объявляет — const int32 TransformIdx = Collection.AddElements(1, FGeometryCollection::TransformGroup);
490 Объявляет — const int32 NumTriangles = Mesh.TriangleCount();
491 Объявляет — const int32 NumVertices = CountUniqueVerts(Mesh);
492 Объявляет — const int32 FacesStart = Collection.AddElements(NumTriangles, FGeometryCollection::FacesGroup);
493 Объявляет — const int32 VerticesStart = Collection.AddElements(NumVertices, FGeometryCollection::VerticesGroup);
495 Записывает в Collection.FaceCount[GeometryIdx] значение NumTriangles
496 Записывает в Collection.FaceStart[GeometryIdx] значение FacesStart
497 Записывает в Collection.VertexCount[GeometryIdx] значение NumVertices
498 Записывает в Collection.VertexStart[GeometryIdx] значение VerticesStart
499 Записывает в Collection.TransformIndex[GeometryIdx] значение TransformIdx
500 Записывает в Collection.TransformToGeometryIndex[TransformIdx] значение GeometryIdx
501 Объявляет — int32 TransformParent = Options.NewMeshParentIndex;
503 Если (TransformParent >= TransformIdx)
505   Записывает в TransformParent значение INDEX_NONE
508 Если (!Options.bAllowAppendAsRoot)
510   Если (TransformParent == INDEX_NONE)
512     Цикл — for (int32 Idx = 0; Idx < TransformIdx; ++Idx)
514       Если (Collection.Parent[Idx] == INDEX_NONE && Collection.SimulationType[Idx] == FGeometryCollection::ESimulationTypes::FST_Clustered)
516         Записывает в TransformParent значение Idx
521   Если (!Collection.Parent.IsValidIndex(TransformParent))
523     Записывает в TransformParent значение Collection.AddElements(1, FGeometryCollection::TransformGroup)
524     Записывает в Collection.Parent[TransformParent] значение INDEX_NONE
525     Записывает в Collection.BoneColor[TransformParent] значение FLinearColor::White
529 Если (TransformParent > INDEX_NONE)
531   Записывает в Collection.BoneName[TransformIdx] значение Collection.BoneName[TransformParent] + "_" + FString::FromInt(Collection.Children[TransformParent].Num())
532   Записывает в Collection.BoneColor[TransformIdx] значение Collection.BoneColor[TransformParent]
533   Вызывает Collection.Children[TransformParent].Add(TransformIdx)
534   Записывает в Collection.SimulationType[TransformParent] значение FGeometryCollection::ESimulationTypes::FST_Clustered
536 Иначе
538   Записывает в Collection.BoneName[TransformIdx] значение FString::FromInt(Collection.BoneName.Num())
539   Записывает в Collection.BoneColor[TransformIdx] значение FLinearColor::White
541 Записывает в Collection.Parent[TransformIdx] значение TransformParent
543 Записывает в Collection.Transform[TransformIdx] значение FTransform3f::Identity
544 Записывает в Collection.SimulationType[TransformIdx] значение FGeometryCollection::ESimulationTypes::FST_Rigid
546 Объявляет — bool bSuccess = UpdateCollection(MeshTransform, Mesh, GeometryIdx, Collection, Options);
547 Если (!ensure(bSuccess))
549   Возвращает INDEX_NONE
551 Возвращает TransformIdx
```

<a id="sym-1464295"></a>

## UE::Geometry::FGeometryCollectionToDynamicMeshes::AppendMeshToCollection::__anon7819eeed0302

Source/Runtime/MeshConversionEngineTypes/Private/GeometryCollectionToDynamicMesh.cpp, строка 472 · function

```
UE::Geometry::FGeometryCollectionToDynamicMeshes::AppendMeshToCollection::__anon7819eeed0302(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 472–486

```
471 Захват лямбды — [&Uniques]
473 Объявляет — int32 Count = 0;
474 Перебор — for (int32 VID : Mesh.VertexIndicesItr())
476   Вызывает Uniques.Reset()
477   Перебор — for (int32 TID : Mesh.VtxTrianglesItr(VID))
479     Объявляет — FIndex3i Tri = Mesh.GetTriangle(TID);
480     Объявляет — int32 SubIdx = Tri.IndexOf(VID);
481     Вызывает Uniques.AddUnique(TUniqueMeshVertex<>(Mesh, TID, SubIdx))
483   Обновляет Count операцией += с FMath::Max(1, Uniques.Num())
485 Возвращает Count
```

<a id="sym-1464296"></a>

## UE::Geometry::FGeometryCollectionToDynamicMeshes::UpdateCollection

Source/Runtime/MeshConversionEngineTypes/Private/GeometryCollectionToDynamicMesh.cpp, строка 556 · function

```
bool UE::Geometry::FGeometryCollectionToDynamicMeshes::UpdateCollection(const FTransform & FromCollection,const FDynamicMesh3 & Mesh,int32 GeometryIdx,FGeometryCollection & Output,const FToCollectionOptions & Options)
```

AST · строки 556–742

```
558 Объявляет — int32 VertexCount = Output.VertexCount[GeometryIdx];
559 Объявляет — int32 VertexStart = Output.VertexStart[GeometryIdx];
560 Объявляет — int32 TriangleCount = Output.FaceCount[GeometryIdx];
561 Объявляет — int32 TriangleStart = Output.FaceStart[GeometryIdx];
563 Объявляет — int32 UVLayerCount = Mesh.HasAttributes() ? Mesh.Attributes()->NumUVLayers() : 1;
564 Вызывает Output.SetNumUVLayers(UVLayerCount)
565 Объявляет — GeometryCollection::UV::FUVLayers OutputUVLayers = GeometryCollection::UV::FindActiveUVLayers(Output);
567 Объявляет — int32 TransformIdx = Output.TransformIndex[GeometryIdx];
569 Объявляет — FBox Bounds;
572 Объявляет — TArray<int32> VertexIDToIdxStart;
573 Вызывает VertexIDToIdxStart.Init(INDEX_NONE, Mesh.MaxVertexID())
574 Объявляет — TArray<TUniqueMeshVertex<>> PerIdxElements;
575 Вызывает PerIdxElements.Reserve(VertexCount)
577 Объявляет — TArray<TUniqueMeshVertex<>> Uniques;
579 Объявляет — int32 Count = 0;
580 Перебор — for (int32 VID : Mesh.VertexIndicesItr())
582   Записывает в VertexIDToIdxStart[VID] значение PerIdxElements.Num()
583   Вызывает Uniques.Reset()
584   Объявляет — FVector3f Pos = (FVector3f)FromCollection.InverseTransformPosition(FVector(Mesh.GetVertex(VID)));
585   Обновляет Bounds операцией += с (FVector)Pos
586   Перебор — for (int32 TID : Mesh.VtxTrianglesItr(VID))
588     Объявляет — FIndex3i Tri = Mesh.GetTriangle(TID);
589     Объявляет — int32 SubIdx = Tri.IndexOf(VID);
590     Вызывает Uniques.AddUnique(TUniqueMeshVertex<>(Mesh, TID, SubIdx))
592   Если (Uniques.IsEmpty())
594     Вызывает Uniques.Emplace()
596   Цикл — for (int32 SubIdx = 0; SubIdx < Uniques.Num(); ++SubIdx)
598     Объявляет — int32 CopyToIdx = VertexStart + PerIdxElements.Add(Uniques[SubIdx]);
599     Записывает в Output.Vertex[CopyToIdx] значение Pos
600     Записывает в Output.BoneMap[CopyToIdx] значение TransformIdx
601     Объявляет — FVector3f NormalVals[3]{ FVector3f::ZAxisVector, FVector3f::XAxisVector, FVector3f::YAxisVector };
602     Если (Mesh.HasAttributes())
604       Объявляет — int32 NumNormalLayers = FMath::Min(3, Mesh.Attributes()->NumNormalLayers());
605       Цикл — for (int32 NormalLayerIdx = 0; NormalLayerIdx < NumNormalLayers; ++NormalLayerIdx)
607         Объявляет — int32 ElID = Uniques[SubIdx].NormalEIDs[NormalLayerIdx];
608         Если (ElID > -1)
610           Записывает в NormalVals[NormalLayerIdx] значение Mesh.Attributes()->GetNormalLayer(NormalLayerIdx)->GetElement(ElID)
614     Записывает в Output.Normal[CopyToIdx] значение (FVector3f)FromCollection.InverseTransformVectorNoScale(FVector(NormalVals[0]))
615     Записывает в Output.TangentU[CopyToIdx] значение (FVector3f)FromCollection.InverseTransformVectorNoScale(FVector(NormalVals[1]))
616     Записывает в Output.TangentV[CopyToIdx] значение (FVector3f)FromCollection.InverseTransformVectorNoScale(FVector(NormalVals[2]))
617     Если (const FDynamicMeshColorOverlay* Colors = Mesh.Attributes()->PrimaryColors())
619       Объявляет — int32 ElID = Uniques[SubIdx].ColorEID;
620       Если (ElID > -1)
622         Записывает в Output.Color[CopyToIdx] значение FLinearColor(Colors->GetElement(ElID))
626     Цикл — for (int32 UVLayer = 0; UVLayer < UVLayerCount; ++UVLayer)
628       Объявляет — FVector2f UV(0, 0);
629       Если (const FDynamicMeshUVOverlay* UVs = Mesh.Attributes()->GetUVLayer(UVLayer))
631         Объявляет — int32 ElID = Uniques[SubIdx].UVsEIDs[UVLayer];
632         Если (ElID > -1)
634           Записывает в UV значение UVs->GetElement(ElID)
637       Записывает в OutputUVLayers[UVLayer][CopyToIdx] значение UV
645 Вызывает check(PerIdxElements.Num() == VertexCount)
647 Объявляет — const FDynamicMeshPolygroupAttribute* VisLayer = nullptr;
648 Объявляет — const FDynamicMeshPolygroupAttribute* InternalLayer = nullptr;
650 Если (Mesh.HasAttributes())
652   Цикл — for (int32 Idx = 0; Idx < Mesh.Attributes()->NumPolygroupLayers(); ++Idx)
654     Объявляет — const FDynamicMeshPolygroupAttribute* Layer = Mesh.Attributes()->GetPolygroupLayer(Idx);
655     Если (Layer->GetName() == VisibleFacePolyGroupName())
657       Записывает в VisLayer значение Layer
659     Если (Layer->GetName() == InternalFacePolyGroupName())
661       Записывает в InternalLayer значение Layer
666 Объявляет — FIntVector VertexStartOffset(VertexStart);
667 Объявляет — int32 TriIdxOffset = 0;
668 Перебор — for (int32 TID : Mesh.TriangleIndicesItr())
670   Объявляет — int32 CopyToIdx = TriangleStart + TriIdxOffset;
671   Операция — TriIdxOffset++
672   Объявляет — bool bVis = Options.bDefaultFaceVisible, bInternal = Options.bDefaultFaceInternal;
673   Объявляет — int32 MatID = 0;
674   Если (Mesh.HasAttributes())
676     Если (VisLayer)
678       Объявляет — int32 VisTag = VisLayer->GetValue(TID) - 1;
679       Если (VisTag > -1)
681         Записывает в bVis значение bool(VisTag)
684     Если (InternalLayer)
686       Объявляет — int32 InternalTag = InternalLayer->GetValue(TID) - 1;
687       Если (InternalTag > -1)
689         Записывает в bInternal значение bool(InternalTag)
692     Если (const FDynamicMeshMaterialAttribute* Mats = Mesh.Attributes()->GetMaterialID())
694       Записывает в MatID значение Mats->GetValue(TID)
698   Записывает в Output.Visible[CopyToIdx] значение bVis
699   Записывает в Output.Internal[CopyToIdx] значение bInternal
700   Записывает в Output.MaterialID[CopyToIdx] значение MatID
701   Объявляет — FIndex3i Tri = Mesh.GetTriangle(TID);
702   Объявляет — FIntVector OutTri;
703   Цикл — for (int32 SubIdx = 0; SubIdx < 3; ++SubIdx)
705     Объявляет — TUniqueMeshVertex<> Unique(Mesh, TID, SubIdx);
706     Объявляет — int32 MeshVID = Tri[SubIdx];
707     Объявляет — int32 StartIdx = VertexIDToIdxStart[MeshVID];
708     Объявляет — int32 NextMeshVID = MeshVID + 1;
710     Цикл с условием — while (NextMeshVID < VertexIDToIdxStart.Num() && VertexIDToIdxStart[NextMeshVID] == INDEX_NONE)
712       Операция — NextMeshVID++
714     Объявляет — int32 EndIdx = NextMeshVID < VertexIDToIdxStart.Num() ? VertexIDToIdxStart[NextMeshVID] : PerIdxElements.Num();
715     Объявляет — int32 FoundIdx = -1;
716     Цикл — for (int32 TestIdx = StartIdx; TestIdx < EndIdx; ++TestIdx)
718       Если (PerIdxElements[TestIdx] == Unique)
720         Записывает в FoundIdx значение TestIdx
721         Выходит из ближайшего цикла или switch — break;
724     Если (ensure(FoundIdx > -1))
726       Записывает в OutTri[SubIdx] значение FoundIdx + VertexStart
728     Иначе
730       Записывает в OutTri[SubIdx] значение StartIdx + VertexStart
733   Записывает в Output.Indices[CopyToIdx] значение OutTri
735 Вызывает ensure(TriIdxOffset == TriangleCount)
736 Если (Output.BoundingBox.Num())
738   Записывает в Output.BoundingBox[GeometryIdx] значение Bounds
741 Возвращает true
```

<a id="sym-1464297"></a>

## UE::Geometry::FGeometryCollectionToDynamicMeshes::InternalFacePolyGroupName

Source/Runtime/MeshConversionEngineTypes/Private/GeometryCollectionToDynamicMesh.cpp, строка 745 · function

```
FName UE::Geometry::FGeometryCollectionToDynamicMeshes::InternalFacePolyGroupName()
```

Возвращает результат FName с аргументами "GeometryCollectionInternalFaces". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 745–748

```
747 Возвращает FName("GeometryCollectionInternalFaces")
```

<a id="sym-1464298"></a>

## UE::Geometry::FGeometryCollectionToDynamicMeshes::VisibleFacePolyGroupName

Source/Runtime/MeshConversionEngineTypes/Private/GeometryCollectionToDynamicMesh.cpp, строка 749 · function

```
FName UE::Geometry::FGeometryCollectionToDynamicMeshes::VisibleFacePolyGroupName()
```

Возвращает результат FName с аргументами "GeometryCollectionVisibleFaces". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 749–752

```
751 Возвращает FName("GeometryCollectionVisibleFaces")
```

<a id="sym-1464299"></a>

## UE::Conversion::RenderBuffersToDynamicMesh

Source/Runtime/MeshConversionEngineTypes/Private/IndexedMeshToDynamicMesh.cpp, строка 11 · function

```
bool UE::Conversion::RenderBuffersToDynamicMesh(const FStaticMeshVertexBuffers & VertexData,const FRawStaticIndexBuffer & IndexData,const FStaticMeshSectionArray & SectionData,FDynamicMesh3 & MeshOut,bool bAttemptToWeldSeams)
```

Границы Ctags · строки 11–188

```
18 Если (!ensureMsgf(VertexData.StaticMeshVertexBuffer.GetAllowCPUAccess(), TEXT("bAllowCPUAccess must be set to true for StaticMeshes before calling RenderBuffersToDynamicMesh(), otherwise the mesh geometry data isn't accessible!")))
20   Возвращает false
22 Объявляет — const FStaticMeshVertexBuffer& VertexBuffer = VertexData.StaticMeshVertexBuffer;
23 Объявляет — const FPositionVertexBuffer& PositionBuffer = VertexData.PositionVertexBuffer;
24 Объявляет — const FColorVertexBuffer& ColorBuffer = VertexData.ColorVertexBuffer;
26 Объявляет — int32 NumUVChannels = VertexBuffer.GetNumTexCoords();
27 Объявляет — bool bHasUVs = (NumUVChannels > 0);
28 Записывает в NumUVChannels значение FMath::Max(1, NumUVChannels)
30 Вызывает MeshOut.Clear()
32 Вызывает MeshOut.EnableAttributes()
33 Объявляет — FDynamicMeshNormalOverlay* Normals = MeshOut.Attributes()->PrimaryNormals();
34 Вызывает MeshOut.Attributes()->EnableTangents()
35 Объявляет — FDynamicMeshNormalOverlay* Tangents = MeshOut.Attributes()->PrimaryTangents();
36 Объявляет — FDynamicMeshNormalOverlay* BiTangents = MeshOut.Attributes()->PrimaryBiTangents();
38 Вызывает MeshOut.Attributes()->SetNumUVLayers(NumUVChannels)
39 Объявляет — TArray<FDynamicMeshUVOverlay*> UVs;
40 Цикл — for (int32 ui = 0; ui < NumUVChannels; ++ui)
42   Вызывает UVs.Add(MeshOut.Attributes()->GetUVLayer(ui))
44 Вызывает MeshOut.Attributes()->EnableMaterialID()
45 Объявляет — FDynamicMeshMaterialAttribute* MaterialID = MeshOut.Attributes()->GetMaterialID();
47 Объявляет — int32 NumVertices = PositionBuffer.GetNumVertices();
48 Цикл — for (int32 vi = 0; vi < NumVertices; ++vi)
50   Объявляет — FVector3f Position = PositionBuffer.VertexPosition(vi);
51   Объявляет — int32 vid = MeshOut.AppendVertex(FVector3d(Position));
52   Вызывает ensure(vid == vi)
54   Объявляет — FVector4f Normal = VertexBuffer.VertexTangentZ(vi);
55   Объявляет — int32 nid = Normals->AppendElement(&Normal.X);
56   Вызывает ensure(nid == vi)
58   Объявляет — FVector3f Tangent = VertexBuffer.VertexTangentX(vi);
59   Объявляет — int32 tid = Tangents->AppendElement(&Tangent.X);
60   Вызывает ensure(tid == vi)
62   Объявляет — FVector3f BiTangent = VertexBuffer.VertexTangentY(vi);
63   Объявляет — int32 bid = BiTangents->AppendElement(&BiTangent.X);
64   Вызывает ensure(bid == vi)
66   Цикл — for (int32 ui = 0; ui < NumUVChannels; ++ui)
68     Объявляет — FVector2f UV = (bHasUVs) ? VertexBuffer.GetVertexUV(vi, ui) : FVector2f::ZeroVector;
69     Объявляет — int32 uvid = UVs[ui]->AppendElement(UV);
70     Вызывает ensure(uvid == vi)
75 Объявляет — int32 NumTriangles = IndexData.GetNumIndices() / 3;
76 Объявляет — TArray<int> ToTIDMap;
77 Вызывает ToTIDMap.Init(FDynamicMesh3::InvalidID, NumTriangles)
78 Цикл — for (int32 ti = 0; ti < NumTriangles; ++ti)
80   Объявляет — int32 a = IndexData.GetIndex(3 * ti);
81   Объявляет — int32 b = IndexData.GetIndex(3 * ti + 1);
82   Объявляет — int32 c = IndexData.GetIndex(3 * ti + 2);
83   Объявляет — int32 tid = MeshOut.AppendTriangle(a, b, c);
86   Если (tid == FDynamicMesh3::DuplicateTriangleID || tid == FDynamicMesh3::InvalidID)
88     Переходит к следующей итерации — continue;
92   Если (tid == FDynamicMesh3::NonManifoldID)
94     Объявляет — int32 tri[3] = { a, b, c };
95     Объявляет — int e0 = MeshOut.FindEdge(tri[0], tri[1]);
96     Объявляет — int e1 = MeshOut.FindEdge(tri[1], tri[2]);
97     Объявляет — int e2 = MeshOut.FindEdge(tri[2], tri[0]);
99     Объявляет — bool bToSplit[3] = { false, false, false };
100     Если (e0 != FDynamicMesh3::InvalidID && MeshOut.IsBoundaryEdge(e0) == false)
102       Записывает в bToSplit[0] значение true
103       Записывает в bToSplit[1] значение true
105     Если (e1 != FDynamicMesh3::InvalidID && MeshOut.IsBoundaryEdge(e1) == false)
107       Записывает в bToSplit[1] значение true
108       Записывает в bToSplit[2] значение true
110     Если (e2 != FDynamicMesh3::InvalidID && MeshOut.IsBoundaryEdge(e2) == false)
112       Записывает в bToSplit[2] значение true
113       Записывает в bToSplit[0] значение true
116     Цикл — for (int32 i = 0; i < 3; ++i)
118       Если (bToSplit[i])
120         Объявляет — const int32 vi = tri[i];
121         Объявляет — const FVector3f Position = PositionBuffer.VertexPosition(vi);
122         Объявляет — const int32 newvi = MeshOut.AppendVertex((FVector3d)Position);
123         Объявляет — const FVector4f Normal = VertexBuffer.VertexTangentZ(vi);
124         Объявляет — const int32 nid = Normals->AppendElement(&Normal.X);
125         Вызывает ensure(nid == newvi)
126         Объявляет — const FVector3f Tangent = VertexBuffer.VertexTangentX(vi);
127         Объявляет — const int32 tnid = Tangents->AppendElement(&Tangent.X);
128         Вызывает ensure(tnid == newvi)
129         Объявляет — const FVector3f BiTangent = VertexBuffer.VertexTangentY(vi);
130         Объявляет — const int32 bid = BiTangents->AppendElement(&BiTangent.X);
131         Вызывает ensure(bid == newvi)
132         Цикл — for (int32 ui = 0; ui < NumUVChannels; ++ui)
134           Объявляет — const FVector2f UV = (bHasUVs) ? VertexBuffer.GetVertexUV(vi, ui) : FVector2f::ZeroVector;
135           Объявляет — const int32 uvid = UVs[ui]->AppendElement(UV);
136           Вызывает ensure(uvid == newvi)
138         Записывает в tri[i] значение newvi
143     Записывает в tid значение MeshOut.AppendTriangle(tri[0], tri[1], tri[2])
145     Если (tid == FDynamicMesh3::NonManifoldID)
147       Вызывает ensure(0)
148       Переходит к следующей итерации — continue;
150     Записывает в a значение tri[0]
151     Записывает в b значение tri[1]
152     Записывает в c значение tri[2]
155   Записывает в ToTIDMap[ti] значение tid
157   Вызывает Normals->SetTriangle(tid, FIndex3i(a, b, c))
158   Вызывает Tangents->SetTriangle(tid, FIndex3i(a, b, c))
159   Вызывает BiTangents->SetTriangle(tid, FIndex3i(a, b, c))
160   Цикл — for (int32 ui = 0; ui < NumUVChannels; ++ui)
162     Вызывает UVs[ui]->SetTriangle(tid, FIndex3i(a, b, c))
166 Перебор — for (const FStaticMeshSection& Section : SectionData)
168   Объявляет — int32 MatIndex = Section.MaterialIndex;
169   Цикл — for (uint32 k = 0; k < Section.NumTriangles; ++k)
171     Объявляет — const uint32 TriIdx = (Section.FirstIndex / 3) + k;
172     Объявляет — const int32 TID = ToTIDMap[static_cast<int32>(TriIdx)];
173     Если (TID != FDynamicMesh3::InvalidID)
175       Вызывает MaterialID->SetValue(TID, MatIndex)
181 Если (bAttemptToWeldSeams)
183   Объявляет — FMergeCoincidentMeshEdges Merge(&MeshOut);
184   Вызывает Merge.Apply()
187 Возвращает true
```

<a id="sym-1464300"></a>

## FMeshConversionEngineTypesModule::StartupModule

Source/Runtime/MeshConversionEngineTypes/Private/MeshConversionEngineTypesModule.cpp, строка 7 · function

```
void FMeshConversionEngineTypesModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-1464301"></a>

## FMeshConversionEngineTypesModule::ShutdownModule

Source/Runtime/MeshConversionEngineTypes/Private/MeshConversionEngineTypesModule.cpp, строка 12 · function

```
void FMeshConversionEngineTypesModule::ShutdownModule()
```

AST · строки 12–16

```
13 Пустое тело функции.
```

<a id="sym-1464302"></a>

## FSkeletalMeshLODModelWrapper::FSkeletalMeshLODModelWrapper

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 23 · function

```
FSkeletalMeshLODModelWrapper::FSkeletalMeshLODModelWrapper(const FSkeletalMeshLODModel & MeshIn,bool bUseDisabledSections)
```

AST · строки 23–120

```
23 Инициализирует — : bIncludeDisabledSections(bUseDisabledSections), Mesh(&MeshIn)
27 Объявляет — auto SkipSection = [bUseDisabledSections](const FSkelMeshSection& Section)->bool { return (!bUseDisabledSections && Section.bDisabled); };
33 Объявляет — int32 TriCount = 0;
34 Объявляет — int32 VertCount = 0;
35 Перебор — for (const FSkelMeshSection& Section : Mesh->Sections)
37   Если (SkipSection(Section))
39     Переходит к следующей итерации — continue;
42   Обновляет VertCount операцией += с (int32)Section.NumVertices
43   Обновляет TriCount операцией += с (int32)Section.NumTriangles
47 Вызывает VertIDs.Reserve(VertCount)
48 Перебор — for (const FSkelMeshSection& Section : Mesh->Sections)
50   Если (SkipSection(Section))
52     Переходит к следующей итерации — continue;
55   Объявляет — const int32 BaseVertexIndex = Section.BaseVertexIndex;
56   Объявляет — const int32 NumSectionVtx = Section.SoftVertices.Num();
57   Цикл — for (int32 SectionVtxIndex = 0, VtxIndex = BaseVertexIndex; SectionVtxIndex < NumSectionVtx; ++SectionVtxIndex, ++VtxIndex)
59     Вызывает VertIDs.Add(VtxIndex)
64 Вызывает TriIDs.Reserve(TriCount)
65 Цикл — for (int32 SectionIdx = 0; SectionIdx < Mesh->Sections.Num(); ++SectionIdx)
67   Объявляет — const FSkelMeshSection& Section = Mesh->Sections[SectionIdx];
69   Если (SkipSection(Section))
71     Переходит к следующей итерации — continue;
73   Объявляет — const int32 BaseIndex = Section.BaseIndex;
74   Объявляет — const int32 BaseTriIdx = BaseIndex / 3;
75   Объявляет — const int32 NumSectionTris = (int32)Section.NumTriangles;
76   Цикл — for (int32 i = 0, j = BaseTriIdx; i < NumSectionTris; ++i, ++j)
78     Вызывает TriIDs.Add(j)
83 Объявляет — const int32 MaxVertID = VertIDs.Last();
84 Вызывает VertIDToSectionID.Init(-1, MaxVertID + 1)
85 Цикл — for (int32 SectionIdx = 0; SectionIdx < Mesh->Sections.Num(); ++SectionIdx)
87   Объявляет — const FSkelMeshSection& Section = Mesh->Sections[SectionIdx];
88   Если (SkipSection(Section))
90     Переходит к следующей итерации — continue;
93   Объявляет — const int32 BaseVertexIndex = (int32)Section.BaseVertexIndex;
94   Объявляет — const int32 NumSectionVtx = Section.SoftVertices.Num();
95   Цикл — for (int32 SectionVtxIndex = 0, VtxIndex = BaseVertexIndex; SectionVtxIndex < NumSectionVtx; ++SectionVtxIndex, ++VtxIndex)
97     Записывает в VertIDToSectionID[VtxIndex] значение SectionIdx
101 Объявляет — const int32 MaxTriID = TriIDs.Last();
102 Вызывает TriIDToSectionID.Init(-1, MaxTriID + 1)
103 Цикл — for (int32 SectionIdx = 0; SectionIdx < Mesh->Sections.Num(); ++SectionIdx)
105   Объявляет — const FSkelMeshSection& Section = Mesh->Sections[SectionIdx];
106   Если (SkipSection(Section))
108     Переходит к следующей итерации — continue;
111   Объявляет — const int32 BaseIndex = (int32)Section.BaseIndex;
112   Объявляет — const int32 BaseTriID = BaseIndex / 3;
113   Объявляет — const int32 NumSectionTris = (int32)Section.NumTriangles;
114   Цикл — for (int32 i = 0; i < NumSectionTris; ++i)
116     Записывает в TriIDToSectionID[i + BaseTriID] значение SectionIdx
```

<a id="sym-1464303"></a>

## FSkeletalMeshLODModelWrapper::FSkeletalMeshLODModelWrapper::__anond65e5e270102

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 28 · function

```
bool FSkeletalMeshLODModelWrapper::FSkeletalMeshLODModelWrapper::__anond65e5e270102(const FSkelMeshSection& Section)
```

Лямбда AST · строки 28–30

```
27 Захват лямбды — [bUseDisabledSections]
29 Возвращает (!bUseDisabledSections && Section.bDisabled)
```

<a id="sym-1464304"></a>

## FSkeletalMeshLODModelWrapper::NumTris

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 123 · function

```
int32 FSkeletalMeshLODModelWrapper::NumTris() const
```

Возвращает результат TriIDs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает TriIDs.Num()
```

<a id="sym-1464305"></a>

## FSkeletalMeshLODModelWrapper::NumVerts

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 128 · function

```
int32 FSkeletalMeshLODModelWrapper::NumVerts() const
```

Возвращает результат VertIDs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает VertIDs.Num()
```

<a id="sym-1464306"></a>

## FSkeletalMeshLODModelWrapper::NumUVLayers

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 133 · function

```
int32 FSkeletalMeshLODModelWrapper::NumUVLayers() const
```

AST · строки 133–136

```
135 Возвращает Mesh->NumTexCoords
```

<a id="sym-1464307"></a>

## FSkeletalMeshLODModelWrapper::NumWeightMapLayers

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 138 · function

```
int32 FSkeletalMeshLODModelWrapper::NumWeightMapLayers() const
```

AST · строки 138–141

```
140 Возвращает 0
```

<a id="sym-1464308"></a>

## FSkeletalMeshLODModelWrapper::GetVertexWeight

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 143 · function

```
float FSkeletalMeshLODModelWrapper::GetVertexWeight(int32,int32) const
```

AST · строки 143–147

```
145 Вызывает ensure(false)
146 Возвращает 0.0f
```

<a id="sym-1464309"></a>

## FSkeletalMeshLODModelWrapper::GetWeightMapName

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 149 · function

```
FName FSkeletalMeshLODModelWrapper::GetWeightMapName(int32 LayerIndex) const
```

Возвращает результат FName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает FName()
```

<a id="sym-1464310"></a>

## FSkeletalMeshLODModelWrapper::GetVertIDs

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 156 · function

```
const TArray<VertIDType> & FSkeletalMeshLODModelWrapper::GetVertIDs() const
```

Границы Ctags · строки 156–159

```
158 Возвращает VertIDs
```

<a id="sym-1464311"></a>

## FSkeletalMeshLODModelWrapper::GetPosition

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 160 · function

```
FVector3d FSkeletalMeshLODModelWrapper::GetPosition(VertIDType VtxID) const
```

AST · строки 160–168

```
162 Объявляет — int32 SectionID = VertIDToSectionID[VtxID];
163 Вызывает checkSlow(SectionID != -1)
164 Объявляет — const FSkelMeshSection& Section = Mesh->Sections[SectionID];
165 Объявляет — const int32 BaseVertexIndex = (int32)Section.BaseVertexIndex;
167 Возвращает FVector3d(Section.SoftVertices[VtxID - BaseVertexIndex].Position)
```

<a id="sym-1464312"></a>

## FSkeletalMeshLODModelWrapper::GetTriIDs

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 171 · function

```
const TArray<TriIDType> & FSkeletalMeshLODModelWrapper::GetTriIDs() const
```

Границы Ctags · строки 171–174

```
173 Возвращает TriIDs
```

<a id="sym-1464313"></a>

## FSkeletalMeshLODModelWrapper::GetTri

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 175 · function

```
bool FSkeletalMeshLODModelWrapper::GetTri(TriIDType TriID,VertIDType & VID0,VertIDType & VID1,VertIDType & VID2) const
```

AST · строки 175–184

```
177 Объявляет — int32 Offset = TriID * 3;
178 Записывает в VID0 значение Mesh->IndexBuffer[Offset]
179 Записывает в VID1 значение Mesh->IndexBuffer[Offset + 1]
180 Записывает в VID2 значение Mesh->IndexBuffer[Offset + 2]
183 Возвращает true
```

<a id="sym-1464314"></a>

## FSkeletalMeshLODModelWrapper::HasNormals

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 186 · function

```
bool FSkeletalMeshLODModelWrapper::HasNormals() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 186–189

```
188 Возвращает true
```

<a id="sym-1464315"></a>

## FSkeletalMeshLODModelWrapper::HasTangents

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 191 · function

```
bool FSkeletalMeshLODModelWrapper::HasTangents() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 191–194

```
193 Возвращает true
```

<a id="sym-1464316"></a>

## FSkeletalMeshLODModelWrapper::HasBiTangents

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 196 · function

```
bool FSkeletalMeshLODModelWrapper::HasBiTangents() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 196–199

```
198 Возвращает true
```

<a id="sym-1464317"></a>

## FSkeletalMeshLODModelWrapper::HasColors

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 201 · function

```
bool FSkeletalMeshLODModelWrapper::HasColors() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 201–204

```
203 Возвращает true
```

<a id="sym-1464318"></a>

## FSkeletalMeshLODModelWrapper::GetWedgeIDs

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 207 · function

```
void FSkeletalMeshLODModelWrapper::GetWedgeIDs(const TriIDType & TriID,WedgeIDType & WID0,WedgeIDType & WID1,WedgeIDType & WID2) const
```

AST · строки 207–213

```
209 Объявляет — int32 Offset = 3 * TriID;
210 Записывает в WID0 значение Offset
211 Записывает в WID1 значение Offset + 1
212 Записывает в WID2 значение Offset + 2
```

<a id="sym-1464319"></a>

## FSkeletalMeshLODModelWrapper::GetWedgeUV

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 215 · function

```
FVector2f FSkeletalMeshLODModelWrapper::GetWedgeUV(int32 UVLayerIndex,WedgeIDType WID) const
```

AST · строки 215–218

```
217 Возвращает (FVector2f)GetWedgeVertexInstance(WID).UVs[UVLayerIndex]
```

<a id="sym-1464320"></a>

## FSkeletalMeshLODModelWrapper::GetWedgeNormal

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 220 · function

```
FVector3f FSkeletalMeshLODModelWrapper::GetWedgeNormal(WedgeIDType WID) const
```

AST · строки 220–224

```
222 Объявляет — const FVector4f& TangentZ = GetWedgeVertexInstance(WID).TangentZ;
223 Возвращает FVector3f(TangentZ.X, TangentZ.Y, TangentZ.Z)
```

<a id="sym-1464321"></a>

## FSkeletalMeshLODModelWrapper::GetWedgeTangent

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 226 · function

```
FVector3f FSkeletalMeshLODModelWrapper::GetWedgeTangent(WedgeIDType WID) const
```

AST · строки 226–229

```
228 Возвращает FVector3f(GetWedgeVertexInstance(WID).TangentX)
```

<a id="sym-1464322"></a>

## FSkeletalMeshLODModelWrapper::GetWedgeBiTangent

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 231 · function

```
FVector3f FSkeletalMeshLODModelWrapper::GetWedgeBiTangent(WedgeIDType WID) const
```

AST · строки 231–234

```
233 Возвращает FVector3f(GetWedgeVertexInstance(WID).TangentY)
```

<a id="sym-1464323"></a>

## FSkeletalMeshLODModelWrapper::GetWedgeColor

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 236 · function

```
FVector4f FSkeletalMeshLODModelWrapper::GetWedgeColor(WedgeIDType WID) const
```

AST · строки 236–240

```
238 Объявляет — FLinearColor LinearColor = GetWedgeVertexInstance(WID).Color.ReinterpretAsLinear();
239 Возвращает FVector4f(LinearColor.R, LinearColor.G, LinearColor.B, LinearColor.A)
```

<a id="sym-1464324"></a>

## FSkeletalMeshLODModelWrapper::GetMaterialIndex

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 243 · function

```
int32 FSkeletalMeshLODModelWrapper::GetMaterialIndex(TriIDType TriID) const
```

AST · строки 243–248

```
245 Объявляет — int32 SectionID = TriIDToSectionID[TriID];
246 Объявляет — const FSkelMeshSection& Section = Mesh->Sections[SectionID];
247 Возвращает Section.MaterialIndex
```

<a id="sym-1464325"></a>

## FSkeletalMeshLODModelWrapper::GetUVIDs

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 253 · function

```
const TArray<int32> & FSkeletalMeshLODModelWrapper::GetUVIDs(int32 LayerID) const
```

Границы Ctags · строки 253–253

```
253 Возвращает EmptyArray
```

<a id="sym-1464326"></a>

## FSkeletalMeshLODModelWrapper::GetUV

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 254 · function

```
FVector2f FSkeletalMeshLODModelWrapper::GetUV(int32 LayerID,UVIDType UVID) const
```

AST · строки 254–254

```
254 Вызывает check(0)
254 Возвращает FVector2f()
```

<a id="sym-1464327"></a>

## FSkeletalMeshLODModelWrapper::GetUVTri

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 255 · function

```
bool FSkeletalMeshLODModelWrapper::GetUVTri(int32 LayerID,const TriIDType &,UVIDType & ID0,UVIDType & ID1,UVIDType & ID2) const
```

AST · строки 255–255

```
255 Записывает в ID0 значение ID1 = ID2 = UVIDType(-1)
255 Возвращает false
```

<a id="sym-1464328"></a>

## FSkeletalMeshLODModelWrapper::GetNormalIDs

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 257 · function

```
const TArray<int32> & FSkeletalMeshLODModelWrapper::GetNormalIDs() const
```

Границы Ctags · строки 257–257

```
257 Возвращает EmptyArray
```

<a id="sym-1464329"></a>

## FSkeletalMeshLODModelWrapper::GetNormal

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 258 · function

```
FVector3f FSkeletalMeshLODModelWrapper::GetNormal(NormalIDType ID) const
```

AST · строки 258–258

```
258 Вызывает check(0)
258 Возвращает FVector3f()
```

<a id="sym-1464330"></a>

## FSkeletalMeshLODModelWrapper::GetNormalTri

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 259 · function

```
bool FSkeletalMeshLODModelWrapper::GetNormalTri(const TriIDType &,NormalIDType & ID0,NormalIDType & ID1,NormalIDType & ID2) const
```

AST · строки 259–259

```
259 Записывает в ID0 значение ID1 = ID2 = NormalIDType(-1)
259 Возвращает false
```

<a id="sym-1464331"></a>

## FSkeletalMeshLODModelWrapper::GetTangentIDs

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 261 · function

```
const TArray<int32> & FSkeletalMeshLODModelWrapper::GetTangentIDs() const
```

Границы Ctags · строки 261–261

```
261 Возвращает EmptyArray
```

<a id="sym-1464332"></a>

## FSkeletalMeshLODModelWrapper::GetTangent

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 262 · function

```
FVector3f FSkeletalMeshLODModelWrapper::GetTangent(NormalIDType ID) const
```

AST · строки 262–262

```
262 Вызывает check(0)
262 Возвращает FVector3f()
```

<a id="sym-1464333"></a>

## FSkeletalMeshLODModelWrapper::GetTangentTri

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 263 · function

```
bool FSkeletalMeshLODModelWrapper::GetTangentTri(const TriIDType &,NormalIDType & ID0,NormalIDType & ID1,NormalIDType & ID2) const
```

AST · строки 263–263

```
263 Записывает в ID0 значение ID1 = ID2 = NormalIDType(-1)
263 Возвращает false
```

<a id="sym-1464334"></a>

## FSkeletalMeshLODModelWrapper::GetBiTangentIDs

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 266 · function

```
const TArray<int32> & FSkeletalMeshLODModelWrapper::GetBiTangentIDs() const
```

Границы Ctags · строки 266–266

```
266 Возвращает EmptyArray
```

<a id="sym-1464335"></a>

## FSkeletalMeshLODModelWrapper::GetBiTangent

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 267 · function

```
FVector3f FSkeletalMeshLODModelWrapper::GetBiTangent(NormalIDType ID) const
```

AST · строки 267–267

```
267 Вызывает check(0)
267 Возвращает FVector3f()
```

<a id="sym-1464336"></a>

## FSkeletalMeshLODModelWrapper::GetBiTangentTri

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 268 · function

```
bool FSkeletalMeshLODModelWrapper::GetBiTangentTri(const TriIDType &,NormalIDType & ID0,NormalIDType & ID1,NormalIDType & ID2) const
```

AST · строки 268–268

```
268 Записывает в ID0 значение ID1 = ID2 = NormalIDType(-1)
268 Возвращает false
```

<a id="sym-1464337"></a>

## FSkeletalMeshLODModelWrapper::GetColorIDs

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 270 · function

```
const TArray<int32> & FSkeletalMeshLODModelWrapper::GetColorIDs() const
```

Границы Ctags · строки 270–270

```
270 Возвращает EmptyArray
```

<a id="sym-1464338"></a>

## FSkeletalMeshLODModelWrapper::GetColor

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 271 · function

```
FVector4f FSkeletalMeshLODModelWrapper::GetColor(ColorIDType ID) const
```

AST · строки 271–271

```
271 Вызывает check(0)
271 Возвращает FVector4f()
```

<a id="sym-1464339"></a>

## FSkeletalMeshLODModelWrapper::GetColorTri

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 272 · function

```
bool FSkeletalMeshLODModelWrapper::GetColorTri(const TriIDType &,ColorIDType & ID0,ColorIDType & ID1,ColorIDType & ID2) const
```

AST · строки 272–272

```
272 Записывает в ID0 значение ID1 = ID2 = ColorIDType(-1)
272 Возвращает false
```

<a id="sym-1464340"></a>

## FSkeletalMeshLODModelWrapper::NumSkinWeightAttributes

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 276 · function

```
int32 FSkeletalMeshLODModelWrapper::NumSkinWeightAttributes() const
```

AST · строки 276–276

```
276 Возвращает 0
```

<a id="sym-1464341"></a>

## FSkeletalMeshLODModelWrapper::GetVertexSkinWeight

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 277 · function

```
UE::AnimationCore::FBoneWeights FSkeletalMeshLODModelWrapper::GetVertexSkinWeight(int32 SkinWeightAttributeIndex,VertIDType VertexID) const
```

Возвращает результат UE::AnimationCore::FBoneWeights без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–277

```
277 Возвращает UE::AnimationCore::FBoneWeights()
```

<a id="sym-1464342"></a>

## FSkeletalMeshLODModelWrapper::GetSkinWeightAttributeName

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 278 · function

```
FName FSkeletalMeshLODModelWrapper::GetSkinWeightAttributeName(int32 SkinWeightAttributeIndex) const
```

AST · строки 278–278

```
278 Возвращает NAME_None
```

<a id="sym-1464343"></a>

## FSkeletalMeshLODModelWrapper::GetNumBones

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 280 · function

```
int32 FSkeletalMeshLODModelWrapper::GetNumBones() const
```

AST · строки 280–280

```
280 Возвращает 0
```

<a id="sym-1464344"></a>

## FSkeletalMeshLODModelWrapper::GetBoneName

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 281 · function

```
FName FSkeletalMeshLODModelWrapper::GetBoneName(int32 BoneIdx) const
```

AST · строки 281–281

```
281 Возвращает NAME_None
```

<a id="sym-1464345"></a>

## FSkeletalMeshLODModelWrapper::GetBoneParentIndex

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 282 · function

```
int32 FSkeletalMeshLODModelWrapper::GetBoneParentIndex(int32 BoneIdx) const
```

AST · строки 282–282

```
282 Возвращает INDEX_NONE
```

<a id="sym-1464346"></a>

## FSkeletalMeshLODModelWrapper::GetBonePose

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 283 · function

```
FTransform FSkeletalMeshLODModelWrapper::GetBonePose(int32 BoneIdx) const
```

AST · строки 283–283

```
283 Возвращает FTransform::Identity
```

<a id="sym-1464347"></a>

## FSkeletalMeshLODModelWrapper::GetBoneColor

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 284 · function

```
FVector4f FSkeletalMeshLODModelWrapper::GetBoneColor(int32 BoneIdx) const
```

Возвращает результат FVector4f::One без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–284

```
284 Возвращает FVector4f::One()
```

<a id="sym-1464348"></a>

## FSkeletalMeshLODModelWrapper::GetSrcMesh

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 287 · function

```
const FSkeletalMeshLODModel & FSkeletalMeshLODModelWrapper::GetSrcMesh() const
```

Границы Ctags · строки 287–290

```
289 Возвращает *Mesh
```

<a id="sym-1464349"></a>

## FSkeletalMeshLODModelWrapper::GetWedgeVertexInstance

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 295 · function

```
const FSoftSkinVertex & FSkeletalMeshLODModelWrapper::GetWedgeVertexInstance(WedgeIDType WID) const
```

Границы Ctags · строки 295–303

```
297 Объявляет — int32 VertID = GetVertID(WID);
298 Объявляет — int32 SectionID = VertIDToSectionID[VertID];
299 Вызывает checkSlow(SectionID != -1)
300 Объявляет — const FSkelMeshSection& Section = Mesh->Sections[SectionID];
301 Объявляет — const int32 BaseVertexIndex = (int32)Section.BaseVertexIndex;
302 Возвращает Section.SoftVertices[VertID - BaseVertexIndex]
```

<a id="sym-1464350"></a>

## FSkeletalMeshLODModelWrapper::FSkeletalMeshLODModelWrapper

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 305 · prototype

```
FSkeletalMeshLODModelWrapper::FSkeletalMeshLODModelWrapper()
```

Реализация для этой записи пока не установлена.

<a id="sym-1464351"></a>

## FSkeletalMeshLODModelWrapper::FSkeletalMeshLODModelWrapper

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 306 · prototype

```
FSkeletalMeshLODModelWrapper::FSkeletalMeshLODModelWrapper(const FSkeletalMeshLODModelWrapper &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1464352"></a>

## FSkeletalMeshLODModelWrapper::GetVertID

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 311 · function

```
const VertIDType FSkeletalMeshLODModelWrapper::GetVertID(int32 WedgeID) const
```

Возвращает результат индексирования Mesh->IndexBuffer значением WedgeID. Проверка допустимости индекса внутри оператора [] зависит от типа Mesh->IndexBuffer.

AST · строки 311–314

```
313 Возвращает Mesh->IndexBuffer[WedgeID]
```

<a id="sym-1464353"></a>

## FSkeletalMeshLODModelToDynamicMesh::Convert

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 331 · function

```
void FSkeletalMeshLODModelToDynamicMesh::Convert(const FSkeletalMeshLODModel * MeshIn,FDynamicMesh3 & MeshOut,bool bCopyTangents)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR
```

AST · строки 331–392

```
336 Объявляет — const bool bIncludeDisabledSections = true;
337 Объявляет — FSkeletalMeshLODModelWrapper ModelWrapper(*MeshIn, bIncludeDisabledSections);
339 Если (bPrintDebugMessages)
341   Вызывает UE_LOGF(LogTemp, Warning, "FSkeletalMeshLODModelToDynamicMesh:FSkeletalMeshLODModel verts %d  instances %d", ModelWrapper.NumVerts(), 3*ModelWrapper.NumTris())
345 Объявляет — auto TriToGroupID = [&ModelWrapper](const int32& SrcTriID)->int32 {return (ModelWrapper.GetMaterialIndex(SrcTriID) + 1); };
348 Объявляет — TToDynamicMesh<FSkeletalMeshLODModelWrapper> SkeletalToDynamicMesh;
349 Если (bDisableAttributes)
351   Вызывает SkeletalToDynamicMesh.ConvertWOAttributes(MeshOut, ModelWrapper, TriToGroupID )
353 Иначе
355   Объявляет — auto TriToMaterialID = [&ModelWrapper](const int32& SrcTriID)->int32 { return ModelWrapper.GetMaterialIndex(SrcTriID); };
356   Вызывает SkeletalToDynamicMesh.Convert(MeshOut, ModelWrapper, TriToGroupID, TriToMaterialID, bCopyTangents)
360 Если (!bEnableOutputGroups)
362   Вызывает MeshOut.DiscardTriangleGroups()
364 Объявляет — FDateTime Time_AfterAttribs = FDateTime::Now();
367 Если (bCalculateMaps)
369   Вызывает Swap(TriIDMap, SkeletalToDynamicMesh.ToSrcTriIDMap)
370   Вызывает Swap(VertIDMap, SkeletalToDynamicMesh.ToSrcVertIDMap)
374 Если (bPrintDebugMessages)
376   Объявляет — int NumUVLayers = ModelWrapper.NumUVLayers();
377   Вызывает UE_LOGF(LogTemp, Warning, "FSkeletalMeshLODModelToDynamicMesh:  Conversion Timing: Triangles %fs   Attributes %fs", (SkeletalToDynamicMesh.Time_AfterTriangles - SkeletalToDynamicMesh.Time_AfterVertices).GetTotalSeconds(), (Time_AfterAttribs - SkeletalToDynamicMesh.Time_AfterTriangles).GetTotalSeconds())
382   Объявляет — int NumUVs = (MeshOut.HasAttributes() && NumUVLayers > 0) ? MeshOut.Attributes()->PrimaryUV()->MaxElementID() : 0;
383   Объявляет — int NumNormals = 0;
384   Если (MeshOut.HasAttributes())
386     Операция — (MeshOut.Attributes()->PrimaryNormals() != nullptr) ? MeshOut.Attributes()->PrimaryNormals()->MaxElementID() : 0
389   Вызывает UE_LOGF(LogTemp, Warning, "FSkeletalMeshLODModelToDynamicMesh:  FDynamicMesh verts %d triangles %d (primary) uvs %d normals %d", MeshOut.MaxVertexID(), MeshOut.MaxTriangleID(), NumUVs, NumNormals)
```

<a id="sym-1464354"></a>

## FSkeletalMeshLODModelToDynamicMesh::Convert::__anond65e5e270202

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 345 · function

```
int32 FSkeletalMeshLODModelToDynamicMesh::Convert::__anond65e5e270202(const int32& SrcTriID)
```

Лямбда AST · строки 345–345

```
345 Захват лямбды — [&ModelWrapper]
345 Возвращает (ModelWrapper.GetMaterialIndex(SrcTriID) + 1)
```

<a id="sym-1464355"></a>

## FSkeletalMeshLODModelToDynamicMesh::Convert::__anond65e5e270302

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 355 · function

```
int32 FSkeletalMeshLODModelToDynamicMesh::Convert::__anond65e5e270302(const int32& SrcTriID)
```

Лямбда AST · строки 355–355

```
355 Захват лямбды — [&ModelWrapper]
355 Возвращает ModelWrapper.GetMaterialIndex(SrcTriID)
```

<a id="sym-1464356"></a>

## FSkeletalMeshLODModelToDynamicMesh::Convert

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODModelToDynamicMesh.cpp, строка 396 · function

```
void FSkeletalMeshLODModelToDynamicMesh::Convert(const FSkeletalMeshLODModel * MeshIn,FDynamicMesh3 & MeshOut,bool bCopyTangents)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR → #else
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 396–400

```
399 Вызывает check(0)
```

<a id="sym-1464357"></a>

## FSkeletalMeshLODRenderDataToDynamicMesh::Convert

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODRenderDataToDynamicMesh.cpp, строка 14 · function

```
bool FSkeletalMeshLODRenderDataToDynamicMesh::Convert(const FSkeletalMeshLODRenderData * SkeletalMeshResources,const FReferenceSkeleton & RefSkeleton,const ConversionOptions & Options,FDynamicMesh3 & OutputMesh,bool bHasVertexColors,TFunctionRef<FColor (int32)> GetVertexColorFromLODVertexIndex)
```

AST · строки 14–270

```
22 Если (!ensureMsgf(SkeletalMeshResources && SkeletalMeshResources->StaticVertexBuffers.StaticMeshVertexBuffer.GetAllowCPUAccess(), TEXT("bAllowCPUAccess must be set to true for SkeletalMesh before calling FSkeletalMeshLODRenderDataToDynamicMesh::Convert(), otherwise the mesh geometry data isn't accessible!")))
24   Возвращает false
27 Объявляет — FSkeletalMeshLODRenderDataMeshAdapter Adapter(SkeletalMeshResources);
29 Вызывает Adapter.SetBuildScale(Options.BuildScale, false)
31 Записывает в OutputMesh значение FDynamicMesh3()
32 Вызывает OutputMesh.EnableTriangleGroups()
33 Если (Options.bWantNormals || Options.bWantTangents || Options.bWantUVs || Options.bWantVertexColors || Options.bWantMaterialIDs)
35   Вызывает OutputMesh.EnableAttributes()
39 Объявляет — TArray<int32> ToDstTriID;
47 Объявляет — TArray<int32> ToSrcVID;
50 Объявляет — int32 SrcVertexCount = Adapter.VertexCount();
51 Вызывает ToSrcVID.SetNumUninitialized(SrcVertexCount)
52 Цикл — for (int32 SrcVertID = 0; SrcVertID < SrcVertexCount; ++SrcVertID)
54   Объявляет — FVector3d Position = Adapter.GetVertex(SrcVertID);
55   Объявляет — int32 DstVertID = OutputMesh.AppendVertex(Position);
56   Записывает в ToSrcVID[DstVertID] значение SrcVertID
58   Если (DstVertID != SrcVertID)
61     Вызывает OutputMesh.Clear()
62     Вызывает ensure(false)
63     Возвращает false
68 Объявляет — int32 SrcTriangleCount = Adapter.TriangleCount();
69 Вызывает ToDstTriID.Init(FDynamicMesh3::InvalidID, SrcTriangleCount)
70 Цикл — for (int32 SrcTriID = 0; SrcTriID < SrcTriangleCount; ++SrcTriID)
72   Объявляет — FIndex3i Tri = Adapter.GetTriangle(SrcTriID);
73   Объявляет — int32 DstTriID = OutputMesh.AppendTriangle(Tri.A, Tri.B, Tri.C);
75   Если (DstTriID == FDynamicMesh3::DuplicateTriangleID || DstTriID == FDynamicMesh3::InvalidID)
77     Переходит к следующей итерации — continue;
81   Если (DstTriID == FDynamicMesh3::NonManifoldID)
83     Объявляет — int e01 = OutputMesh.FindEdge(Tri[0], Tri[1]);
84     Объявляет — int e12 = OutputMesh.FindEdge(Tri[1], Tri[2]);
85     Объявляет — int e20 = OutputMesh.FindEdge(Tri[2], Tri[0]);
88     Объявляет — bool bToSplit[3] = { false, false, false };
89     Если (e01 != FDynamicMesh3::InvalidID && OutputMesh.IsBoundaryEdge(e01) == false)
91       Записывает в bToSplit[0] значение true
92       Записывает в bToSplit[1] значение true
94     Если (e12 != FDynamicMesh3::InvalidID && OutputMesh.IsBoundaryEdge(e12) == false)
96       Записывает в bToSplit[1] значение true
97       Записывает в bToSplit[2] значение true
99     Если (e20 != FDynamicMesh3::InvalidID && OutputMesh.IsBoundaryEdge(e20) == false)
101       Записывает в bToSplit[2] значение true
102       Записывает в bToSplit[0] значение true
104     Цикл — for (int32 i = 0; i < 3; ++i)
106       Если (bToSplit[i])
108         Объявляет — const int32 SrcVID = Tri[i];
109         Объявляет — const FVector3d Position = Adapter.GetVertex(SrcVID);
110         Объявляет — const int32 NewDstVertIdx = OutputMesh.AppendVertex(Position);
111         Записывает в Tri[i] значение NewDstVertIdx
112         Вызывает ToSrcVID.SetNumUninitialized(NewDstVertIdx + 1)
113         Записывает в ToSrcVID[NewDstVertIdx] значение SrcVID
117     Записывает в DstTriID значение OutputMesh.AppendTriangle(Tri[0], Tri[1], Tri[2])
120   Записывает в ToDstTriID[SrcTriID] значение DstTriID
125 Объявляет — FDynamicMeshMaterialAttribute* MaterialIDs = nullptr;
126 Если (Options.bWantMaterialIDs)
128   Вызывает OutputMesh.Attributes()->EnableMaterialID()
129   Записывает в MaterialIDs значение OutputMesh.Attributes()->GetMaterialID()
131 Цикл — for (int32 SectionIdx = 0; SectionIdx < SkeletalMeshResources->RenderSections.Num(); ++SectionIdx)
133   Объявляет — const FSkelMeshRenderSection& Section = SkeletalMeshResources->RenderSections[SectionIdx];
134   Цикл — for (uint32 TriIdx = 0; TriIdx < Section.NumTriangles; ++TriIdx)
136     Объявляет — int32 SrcTriangleID = (int32)(Section.BaseIndex / 3 + TriIdx);
137     Объявляет — int32 DstTriID = ToDstTriID[SrcTriangleID];
138     Если (DstTriID != FDynamicMesh3::InvalidID)
140       Вызывает OutputMesh.SetTriangleGroup(DstTriID, SectionIdx)
141       Если (MaterialIDs != nullptr)
143         Объявляет — int32 MaterialIndex = (int32)Section.MaterialIndex;
144         Вызывает MaterialIDs->SetValue(DstTriID, MaterialIndex)
151 Объявляет — auto CopyPerVertexOverlay = [SrcTriangleCount, &ToSrcVID, &ToDstTriID, &OutputMesh](auto* Overlay, auto GetElement) { const int32 DstVertexCount = ToSrcVID.Num(); for (int32 DstVertID = 0; DstVertID < DstVertexCount; ++DstVertID) { const int32 SrcVID = ToSrcVID[DstVertID]; auto Element = GetElement(SrcVID); int32 ElemID = Overlay->AppendElement(Element); check(ElemID == DstVertID); } for (int32 SrcTriID = 0; SrcTriID < SrcTriangleCount; ++SrcTriID) { const int32 DstTriID = ToDstTriID[SrcTriID]; if (DstTriID != FDynamicMesh3::InvalidID) { FIndex3i Tri = OutputMesh.GetTriangle(DstTriID); Overlay->SetTriangle(DstTriID, FIndex3i(Tri.A, Tri.B, Tri.C)); } } };
174 Если (Adapter.HasNormals() && Options.bWantNormals)
176   Объявляет — FDynamicMeshNormalOverlay* Normals = OutputMesh.Attributes()->PrimaryNormals();
177   Если (Normals != nullptr)
179     Вызывает CopyPerVertexOverlay(Normals, [&](int32 SrcVID)->FVector3f { return Adapter.GetNormal(SrcVID); })
184 Если (Adapter.HasNormals() && Options.bWantTangents)
186   Вызывает OutputMesh.Attributes()->EnableTangents()
187   Объявляет — FDynamicMeshNormalOverlay* TangentsX = OutputMesh.Attributes()->PrimaryTangents();
188   Если (TangentsX != nullptr)
190     Вызывает CopyPerVertexOverlay(TangentsX, [&](int32 SrcVID)->FVector3f { return Adapter.GetTangentX(SrcVID); })
193   Объявляет — FDynamicMeshNormalOverlay* TangentsY = OutputMesh.Attributes()->PrimaryBiTangents();
194   Если (TangentsY != nullptr)
196     Вызывает CopyPerVertexOverlay(TangentsY, [&](int32 SrcVID)->FVector3f { return Adapter.GetTangentY(SrcVID); })
201 Если (Adapter.HasUVs() && Options.bWantUVs)
203   Объявляет — int32 NumUVLayers = Adapter.NumUVLayers();
204   Если (NumUVLayers > 0)
206     Вызывает OutputMesh.Attributes()->SetNumUVLayers(NumUVLayers)
207     Цикл — for (int32 UVLayerIndex = 0; UVLayerIndex < NumUVLayers; ++UVLayerIndex)
209       Объявляет — FDynamicMeshUVOverlay* UVOverlay = OutputMesh.Attributes()->GetUVLayer(UVLayerIndex);
210       Вызывает CopyPerVertexOverlay(UVOverlay, [&](int32 SrcVID)->FVector2f { return Adapter.GetUV(SrcVID, UVLayerIndex); })
216 Если (bHasVertexColors && Options.bWantVertexColors)
218   Вызывает OutputMesh.Attributes()->EnablePrimaryColors()
219   Объявляет — FDynamicMeshColorOverlay* Colors = OutputMesh.Attributes()->PrimaryColors();
221   Вызывает CopyPerVertexOverlay(Colors, [&](int32 SrcVID)->FVector4f { return GetVertexColorFromLODVertexIndex(SrcVID).ReinterpretAsLinear(); })
225 Если (Adapter.HasSkinWeights() && Options.bWantSkinWeights)
227   Объявляет — auto CopyPerVertexSkinWeights = [&ToSrcVID, &OutputMesh, &Adapter](FDynamicMeshVertexSkinWeightsAttribute* Overlay) { const int32 DstVertexCount = ToSrcVID.Num(); for (int32 DstVertID = 0; DstVertID < DstVertexCount; ++DstVertID) { const int32 SrcVID = ToSrcVID[DstVertID]; const FSkinWeightInfo WeightInfo = Adapter.GetSkinWeightInfo(SrcVID);; const UE::AnimationCore::FBoneWeights Weights = UE::AnimationCore::FBoneWeights::Create(WeightInfo.InfluenceBones, WeightInfo.InfluenceWeights); Overlay->SetValue(DstVertID, Weights); } };
240   Объявляет — FDynamicMeshVertexSkinWeightsAttribute* SkinAttribute = new FDynamicMeshVertexSkinWeightsAttribute(&OutputMesh);
242   Вызывает CopyPerVertexSkinWeights(SkinAttribute)
244   Вызывает SkinAttribute->SetName(FSkeletalMeshAttributes::DefaultSkinWeightProfileName)
246   Вызывает OutputMesh.Attributes()->AttachSkinWeightsAttribute(FSkeletalMeshAttributes::DefaultSkinWeightProfileName, SkinAttribute)
249   Объявляет — const int32 NumBones = RefSkeleton.GetRawBoneNum();
250   Если (NumBones)
252     Вызывает OutputMesh.Attributes()->EnableBones(NumBones)
253     Объявляет — FDynamicMeshBoneNameAttribute* BoneNameAttrib = OutputMesh.Attributes()->GetBoneNames();
254     Объявляет — FDynamicMeshBoneParentIndexAttribute* BoneParentIndices = OutputMesh.Attributes()->GetBoneParentIndices();
255     Объявляет — FDynamicMeshBonePoseAttribute* BonePoses = OutputMesh.Attributes()->GetBonePoses();
256     Объявляет — FDynamicMeshBoneColorAttribute* BoneColors = OutputMesh.Attributes()->GetBoneColors();
258     Цикл — for (int32 BoneIdx = 0; BoneIdx < NumBones; ++BoneIdx)
260       Вызывает BoneNameAttrib->SetValue(BoneIdx, RefSkeleton.GetRawRefBoneInfo()[BoneIdx].Name)
261       Вызывает BoneParentIndices->SetValue(BoneIdx, RefSkeleton.GetRawRefBoneInfo()[BoneIdx].ParentIndex)
262       Вызывает BonePoses->SetValue(BoneIdx, RefSkeleton.GetRawRefBonePose()[BoneIdx])
263       Вызывает BoneColors->SetValue(BoneIdx, FVector4f::One())
269 Возвращает true
```

<a id="sym-1464358"></a>

## FSkeletalMeshLODRenderDataToDynamicMesh::Convert::__anon90523c500102

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODRenderDataToDynamicMesh.cpp, строка 152 · function

```
FSkeletalMeshLODRenderDataToDynamicMesh::Convert::__anon90523c500102(auto* Overlay, auto GetElement)
```

Лямбда AST · строки 152–171

```
151 Захват лямбды — [SrcTriangleCount, &ToSrcVID, &ToDstTriID, &OutputMesh]
153 Объявляет — const int32 DstVertexCount = ToSrcVID.Num();
154 Цикл — for (int32 DstVertID = 0; DstVertID < DstVertexCount; ++DstVertID)
156   Объявляет — const int32 SrcVID = ToSrcVID[DstVertID];
157   Объявляет — auto Element = GetElement(SrcVID);
158   Объявляет — int32 ElemID = Overlay->AppendElement(Element);
159   Вызывает check(ElemID == DstVertID)
162 Цикл — for (int32 SrcTriID = 0; SrcTriID < SrcTriangleCount; ++SrcTriID)
164   Объявляет — const int32 DstTriID = ToDstTriID[SrcTriID];
165   Если (DstTriID != FDynamicMesh3::InvalidID)
167     Объявляет — FIndex3i Tri = OutputMesh.GetTriangle(DstTriID);
168     Вызывает Overlay->SetTriangle(DstTriID, FIndex3i(Tri.A, Tri.B, Tri.C))
```

<a id="sym-1464359"></a>

## FSkeletalMeshLODRenderDataToDynamicMesh::Convert::__anon90523c500202

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODRenderDataToDynamicMesh.cpp, строка 179 · function

```
FVector3f FSkeletalMeshLODRenderDataToDynamicMesh::Convert::__anon90523c500202(int32 SrcVID)
```

Лямбда AST · строки 179–179

```
179 Захват лямбды — [&]
179 Возвращает Adapter.GetNormal(SrcVID)
```

<a id="sym-1464360"></a>

## FSkeletalMeshLODRenderDataToDynamicMesh::Convert::__anon90523c500302

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODRenderDataToDynamicMesh.cpp, строка 190 · function

```
FVector3f FSkeletalMeshLODRenderDataToDynamicMesh::Convert::__anon90523c500302(int32 SrcVID)
```

Лямбда AST · строки 190–190

```
190 Захват лямбды — [&]
190 Возвращает Adapter.GetTangentX(SrcVID)
```

<a id="sym-1464361"></a>

## FSkeletalMeshLODRenderDataToDynamicMesh::Convert::__anon90523c500402

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODRenderDataToDynamicMesh.cpp, строка 196 · function

```
FVector3f FSkeletalMeshLODRenderDataToDynamicMesh::Convert::__anon90523c500402(int32 SrcVID)
```

Лямбда AST · строки 196–196

```
196 Захват лямбды — [&]
196 Возвращает Adapter.GetTangentY(SrcVID)
```

<a id="sym-1464362"></a>

## FSkeletalMeshLODRenderDataToDynamicMesh::Convert::__anon90523c500502

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODRenderDataToDynamicMesh.cpp, строка 210 · function

```
FVector2f FSkeletalMeshLODRenderDataToDynamicMesh::Convert::__anon90523c500502(int32 SrcVID)
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — [&]
210 Возвращает Adapter.GetUV(SrcVID, UVLayerIndex)
```

<a id="sym-1464363"></a>

## FSkeletalMeshLODRenderDataToDynamicMesh::Convert::__anon90523c500602

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODRenderDataToDynamicMesh.cpp, строка 221 · function

```
FVector4f FSkeletalMeshLODRenderDataToDynamicMesh::Convert::__anon90523c500602(int32 SrcVID)
```

Лямбда AST · строки 221–221

```
221 Захват лямбды — [&]
221 Возвращает GetVertexColorFromLODVertexIndex(SrcVID).ReinterpretAsLinear()
```

<a id="sym-1464364"></a>

## FSkeletalMeshLODRenderDataToDynamicMesh::Convert::__anon90523c500702

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODRenderDataToDynamicMesh.cpp, строка 228 · function

```
FSkeletalMeshLODRenderDataToDynamicMesh::Convert::__anon90523c500702(FDynamicMeshVertexSkinWeightsAttribute* Overlay)
```

Лямбда AST · строки 228–237

```
227 Захват лямбды — [&ToSrcVID, &OutputMesh, &Adapter]
229 Объявляет — const int32 DstVertexCount = ToSrcVID.Num();
230 Цикл — for (int32 DstVertID = 0; DstVertID < DstVertexCount; ++DstVertID)
232   Объявляет — const int32 SrcVID = ToSrcVID[DstVertID];
233   Объявляет — const FSkinWeightInfo WeightInfo = Adapter.GetSkinWeightInfo(SrcVID);
233   Операция — ;
234   Объявляет — const UE::AnimationCore::FBoneWeights Weights = UE::AnimationCore::FBoneWeights::Create(WeightInfo.InfluenceBones, WeightInfo.InfluenceWeights);
235   Вызывает Overlay->SetValue(DstVertID, Weights)
```

<a id="sym-1464365"></a>

## FSkeletalMeshLODRenderDataToDynamicMesh::Convert

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODRenderDataToDynamicMesh.cpp, строка 273 · function

```
bool FSkeletalMeshLODRenderDataToDynamicMesh::Convert(const FSkeletalMeshLODRenderData * SkeletalMeshResources,const FReferenceSkeleton & RefSkeleton,const ConversionOptions & Options,FDynamicMesh3 & OutputMesh)
```

AST · строки 273–285

```
279 Объявляет — bool bHasVertexColors = SkeletalMeshResources && SkeletalMeshResources->StaticVertexBuffers.ColorVertexBuffer.GetAllowCPUAccess();
280 Возвращает Convert(SkeletalMeshResources, RefSkeleton, Options, OutputMesh, bHasVertexColors, [SkeletalMeshResources](int32 VID) { return SkeletalMeshResources->StaticVertexBuffers.ColorVertexBuffer.VertexColor(VID); })
```

<a id="sym-1464366"></a>

## FSkeletalMeshLODRenderDataToDynamicMesh::Convert::__anon90523c500802

Source/Runtime/MeshConversionEngineTypes/Private/SkeletalMeshLODRenderDataToDynamicMesh.cpp, строка 282 · function

```
FSkeletalMeshLODRenderDataToDynamicMesh::Convert::__anon90523c500802(int32 VID)
```

Лямбда AST · строки 282–284

```
281 Захват лямбды — [SkeletalMeshResources]
283 Возвращает SkeletalMeshResources->StaticVertexBuffers.ColorVertexBuffer.VertexColor(VID)
```

<a id="sym-1464367"></a>

## FStaticMeshLODResourcesToDynamicMesh::Convert

Source/Runtime/MeshConversionEngineTypes/Private/StaticMeshLODResourcesToDynamicMesh.cpp, строка 13 · function

```
bool FStaticMeshLODResourcesToDynamicMesh::Convert(const FStaticMeshLODResources * StaticMeshResources,const ConversionOptions & Options,FDynamicMesh3 & OutputMesh,bool bHasVertexColors,TFunctionRef<FColor (int32)> GetVertexColorFromLODVertexIndex)
```

AST · строки 13–222

```
20 Если (!ensureMsgf(StaticMeshResources && StaticMeshResources->VertexBuffers.StaticMeshVertexBuffer.GetAllowCPUAccess(), TEXT("bAllowCPUAccess must be set to true for StaticMeshes before calling FStaticMeshLODResourcesToDynamicMesh::Convert(), otherwise the mesh geometry data isn't accessible!")))
22   Возвращает false
25 Объявляет — FStaticMeshLODResourcesMeshAdapter Adapter(StaticMeshResources);
27 Вызывает Adapter.SetBuildScale(Options.BuildScale, false)
29 Записывает в OutputMesh значение FDynamicMesh3()
30 Вызывает OutputMesh.EnableTriangleGroups()
31 Если (Options.bWantNormals || Options.bWantTangents || Options.bWantUVs || Options.bWantVertexColors || Options.bWantMaterialIDs)
33   Вызывает OutputMesh.EnableAttributes()
37 Объявляет — TArray<int32> ToDstTriID;
45 Объявляет — TArray<int32> ToSrcVID;
48 Объявляет — int32 SrcVertexCount = Adapter.VertexCount();
49 Вызывает ToSrcVID.SetNumUninitialized(SrcVertexCount)
50 Цикл — for ( int32 SrcVertID = 0; SrcVertID < SrcVertexCount; ++SrcVertID )
52   Объявляет — FVector3d Position = Adapter.GetVertex(SrcVertID);
53   Объявляет — int32 DstVertID = OutputMesh.AppendVertex(Position);
54   Записывает в ToSrcVID[DstVertID] значение SrcVertID
56   Если (DstVertID != SrcVertID)
59     Вызывает OutputMesh.Clear()
60     Вызывает ensure(false)
61     Возвращает false
66 Объявляет — int32 SrcTriangleCount = Adapter.TriangleCount();
67 Вызывает ToDstTriID.Init(FDynamicMesh3::InvalidID, SrcTriangleCount)
68 Цикл — for (int32 SrcTriID = 0; SrcTriID < SrcTriangleCount; ++SrcTriID)
70   Объявляет — FIndex3i Tri = Adapter.GetTriangle(SrcTriID);
71   Объявляет — int32 DstTriID = OutputMesh.AppendTriangle(Tri.A, Tri.B, Tri.C);
73   Если (DstTriID == FDynamicMesh3::DuplicateTriangleID || DstTriID == FDynamicMesh3::InvalidID)
75     Переходит к следующей итерации — continue;
79   Если (DstTriID == FDynamicMesh3::NonManifoldID)
81     Объявляет — int e01 = OutputMesh.FindEdge(Tri[0], Tri[1]);
82     Объявляет — int e12 = OutputMesh.FindEdge(Tri[1], Tri[2]);
83     Объявляет — int e20 = OutputMesh.FindEdge(Tri[2], Tri[0]);
86     Объявляет — bool bToSplit[3] = { false, false, false };
87     Если (e01 != FDynamicMesh3::InvalidID && OutputMesh.IsBoundaryEdge(e01) == false)
89       Записывает в bToSplit[0] значение true
90       Записывает в bToSplit[1] значение true
92     Если (e12 != FDynamicMesh3::InvalidID && OutputMesh.IsBoundaryEdge(e12) == false)
94       Записывает в bToSplit[1] значение true
95       Записывает в bToSplit[2] значение true
97     Если (e20 != FDynamicMesh3::InvalidID && OutputMesh.IsBoundaryEdge(e20) == false)
99       Записывает в bToSplit[2] значение true
100       Записывает в bToSplit[0] значение true
102     Цикл — for (int32 i = 0; i < 3; ++i)
104       Если (bToSplit[i])
106         Объявляет — const int32 SrcVID = Tri[i];
107         Объявляет — const FVector3d Position = Adapter.GetVertex(SrcVID);
108         Объявляет — const int32 NewDstVertIdx = OutputMesh.AppendVertex(Position);
109         Записывает в Tri[i] значение NewDstVertIdx
110         Вызывает ToSrcVID.SetNumUninitialized(NewDstVertIdx + 1)
111         Записывает в ToSrcVID[NewDstVertIdx] значение SrcVID
115     Записывает в DstTriID значение OutputMesh.AppendTriangle(Tri[0], Tri[1], Tri[2])
118   Записывает в ToDstTriID[SrcTriID] значение DstTriID
123 Объявляет — FDynamicMeshMaterialAttribute* MaterialIDs = nullptr;
124 Если (Options.bWantMaterialIDs)
126   Вызывает OutputMesh.Attributes()->EnableMaterialID()
127   Записывает в MaterialIDs значение OutputMesh.Attributes()->GetMaterialID()
129 Цикл — for ( int32 SectionIdx = 0; SectionIdx < StaticMeshResources->Sections.Num(); ++SectionIdx)
131   Объявляет — const FStaticMeshSection& Section = StaticMeshResources->Sections[SectionIdx];
132   Цикл — for (uint32 TriIdx = 0; TriIdx < Section.NumTriangles; ++TriIdx)
134     Объявляет — int32 SrcTriangleID = (int32)(Section.FirstIndex/3 + TriIdx);
135     Объявляет — int32 DstTriID = ToDstTriID[SrcTriangleID];
136     Если (DstTriID != FDynamicMesh3::InvalidID)
138       Вызывает OutputMesh.SetTriangleGroup(DstTriID, SectionIdx)
139       Если (MaterialIDs != nullptr)
141         Вызывает MaterialIDs->SetValue(DstTriID, Section.MaterialIndex)
148 Объявляет — auto CopyPerVertexOverlay = [SrcTriangleCount, &ToSrcVID, &ToDstTriID, &OutputMesh](auto* Overlay, auto GetElement) { const int32 DstVertexCount = ToSrcVID.Num(); for (int32 DstVertID = 0; DstVertID < DstVertexCount; ++DstVertID) { const int32 SrcVID = ToSrcVID[DstVertID]; auto Element = GetElement(SrcVID); int32 ElemID = Overlay->AppendElement(Element); check(ElemID == DstVertID); } for (int32 SrcTriID = 0; SrcTriID < SrcTriangleCount; ++SrcTriID) { const int32 DstTriID = ToDstTriID[SrcTriID]; if (DstTriID != FDynamicMesh3::InvalidID) { FIndex3i Tri = OutputMesh.GetTriangle(DstTriID); Overlay->SetTriangle(DstTriID, FIndex3i(Tri.A, Tri.B, Tri.C)); } } };
171 Если (Adapter.HasNormals() && Options.bWantNormals)
173   Объявляет — FDynamicMeshNormalOverlay* Normals = OutputMesh.Attributes()->PrimaryNormals();
174   Если (Normals != nullptr)
176     Вызывает CopyPerVertexOverlay(Normals, [&](int32 SrcVID)->FVector3f { return Adapter.GetNormal(SrcVID); })
181 Если ( Adapter.HasNormals() && Options.bWantTangents )
183   Вызывает OutputMesh.Attributes()->EnableTangents()
184   Объявляет — FDynamicMeshNormalOverlay* TangentsX = OutputMesh.Attributes()->PrimaryTangents();
185   Если (TangentsX != nullptr)
187     Вызывает CopyPerVertexOverlay(TangentsX, [&](int32 SrcVID)->FVector3f { return Adapter.GetTangentX(SrcVID); })
190   Объявляет — FDynamicMeshNormalOverlay* TangentsY = OutputMesh.Attributes()->PrimaryBiTangents();
191   Если (TangentsY != nullptr)
193     Вызывает CopyPerVertexOverlay(TangentsY, [&](int32 SrcVID)->FVector3f { return Adapter.GetTangentY(SrcVID); })
198 Если (Adapter.HasUVs() && Options.bWantUVs)
200   Объявляет — int32 NumUVLayers = Adapter.NumUVLayers();
201   Если (NumUVLayers > 0)
203     Вызывает OutputMesh.Attributes()->SetNumUVLayers(NumUVLayers)
204     Цикл — for (int32 UVLayerIndex = 0; UVLayerIndex < NumUVLayers; ++UVLayerIndex)
206       Объявляет — FDynamicMeshUVOverlay* UVOverlay = OutputMesh.Attributes()->GetUVLayer(UVLayerIndex);
207       Вызывает CopyPerVertexOverlay(UVOverlay, [&](int32 SrcVID)->FVector2f { return Adapter.GetUV(SrcVID, UVLayerIndex); })
213 Если (bHasVertexColors && Options.bWantVertexColors)
215   Вызывает OutputMesh.Attributes()->EnablePrimaryColors()
216   Объявляет — FDynamicMeshColorOverlay* Colors = OutputMesh.Attributes()->PrimaryColors();
218   Вызывает CopyPerVertexOverlay(Colors, [&](int32 SrcVID)->FVector4f { return GetVertexColorFromLODVertexIndex(SrcVID).ReinterpretAsLinear(); })
221 Возвращает true
```

<a id="sym-1464368"></a>

## FStaticMeshLODResourcesToDynamicMesh::Convert::__anon712e69440102

Source/Runtime/MeshConversionEngineTypes/Private/StaticMeshLODResourcesToDynamicMesh.cpp, строка 149 · function

```
FStaticMeshLODResourcesToDynamicMesh::Convert::__anon712e69440102(auto* Overlay, auto GetElement)
```

Лямбда AST · строки 149–168

```
148 Захват лямбды — [SrcTriangleCount, &ToSrcVID, &ToDstTriID, &OutputMesh]
150 Объявляет — const int32 DstVertexCount = ToSrcVID.Num();
151 Цикл — for (int32 DstVertID = 0; DstVertID < DstVertexCount; ++DstVertID)
153   Объявляет — const int32 SrcVID = ToSrcVID[DstVertID];
154   Объявляет — auto Element = GetElement(SrcVID);
155   Объявляет — int32 ElemID = Overlay->AppendElement(Element);
156   Вызывает check(ElemID == DstVertID)
159 Цикл — for (int32 SrcTriID = 0; SrcTriID < SrcTriangleCount; ++SrcTriID)
161   Объявляет — const int32 DstTriID = ToDstTriID[SrcTriID];
162   Если (DstTriID != FDynamicMesh3::InvalidID)
164     Объявляет — FIndex3i Tri = OutputMesh.GetTriangle(DstTriID);
165     Вызывает Overlay->SetTriangle(DstTriID, FIndex3i(Tri.A, Tri.B, Tri.C))
```

<a id="sym-1464369"></a>

## FStaticMeshLODResourcesToDynamicMesh::Convert::__anon712e69440202

Source/Runtime/MeshConversionEngineTypes/Private/StaticMeshLODResourcesToDynamicMesh.cpp, строка 176 · function

```
FVector3f FStaticMeshLODResourcesToDynamicMesh::Convert::__anon712e69440202(int32 SrcVID)
```

Лямбда AST · строки 176–176

```
176 Захват лямбды — [&]
176 Возвращает Adapter.GetNormal(SrcVID)
```

<a id="sym-1464370"></a>

## FStaticMeshLODResourcesToDynamicMesh::Convert::__anon712e69440302

Source/Runtime/MeshConversionEngineTypes/Private/StaticMeshLODResourcesToDynamicMesh.cpp, строка 187 · function

```
FVector3f FStaticMeshLODResourcesToDynamicMesh::Convert::__anon712e69440302(int32 SrcVID)
```

Лямбда AST · строки 187–187

```
187 Захват лямбды — [&]
187 Возвращает Adapter.GetTangentX(SrcVID)
```

<a id="sym-1464371"></a>

## FStaticMeshLODResourcesToDynamicMesh::Convert::__anon712e69440402

Source/Runtime/MeshConversionEngineTypes/Private/StaticMeshLODResourcesToDynamicMesh.cpp, строка 193 · function

```
FVector3f FStaticMeshLODResourcesToDynamicMesh::Convert::__anon712e69440402(int32 SrcVID)
```

Лямбда AST · строки 193–193

```
193 Захват лямбды — [&]
193 Возвращает Adapter.GetTangentY(SrcVID)
```

<a id="sym-1464372"></a>

## FStaticMeshLODResourcesToDynamicMesh::Convert::__anon712e69440502

Source/Runtime/MeshConversionEngineTypes/Private/StaticMeshLODResourcesToDynamicMesh.cpp, строка 207 · function

```
FVector2f FStaticMeshLODResourcesToDynamicMesh::Convert::__anon712e69440502(int32 SrcVID)
```

Лямбда AST · строки 207–207

```
207 Захват лямбды — [&]
207 Возвращает Adapter.GetUV(SrcVID, UVLayerIndex)
```

<a id="sym-1464373"></a>

## FStaticMeshLODResourcesToDynamicMesh::Convert::__anon712e69440602

Source/Runtime/MeshConversionEngineTypes/Private/StaticMeshLODResourcesToDynamicMesh.cpp, строка 218 · function

```
FVector4f FStaticMeshLODResourcesToDynamicMesh::Convert::__anon712e69440602(int32 SrcVID)
```

Лямбда AST · строки 218–218

```
218 Захват лямбды — [&]
218 Возвращает GetVertexColorFromLODVertexIndex(SrcVID).ReinterpretAsLinear()
```

<a id="sym-1464374"></a>

## FStaticMeshLODResourcesToDynamicMesh::Convert

Source/Runtime/MeshConversionEngineTypes/Private/StaticMeshLODResourcesToDynamicMesh.cpp, строка 225 · function

```
bool FStaticMeshLODResourcesToDynamicMesh::Convert(const FStaticMeshLODResources * StaticMeshResources,const ConversionOptions & Options,FDynamicMesh3 & OutputMesh)
```

AST · строки 225–236

```
230 Объявляет — bool bHasVertexColors = StaticMeshResources && StaticMeshResources->VertexBuffers.ColorVertexBuffer.GetAllowCPUAccess();
231 Возвращает Convert(StaticMeshResources, Options, OutputMesh, bHasVertexColors, [StaticMeshResources](int32 VID) { return StaticMeshResources->VertexBuffers.ColorVertexBuffer.VertexColor(VID); })
```

<a id="sym-1464375"></a>

## FStaticMeshLODResourcesToDynamicMesh::Convert::__anon712e69440702

Source/Runtime/MeshConversionEngineTypes/Private/StaticMeshLODResourcesToDynamicMesh.cpp, строка 233 · function

```
FStaticMeshLODResourcesToDynamicMesh::Convert::__anon712e69440702(int32 VID)
```

Лямбда AST · строки 233–235

```
232 Захват лямбды — [StaticMeshResources]
234 Возвращает StaticMeshResources->VertexBuffers.ColorVertexBuffer.VertexColor(VID)
```

<a id="sym-1464376"></a>

## UE::Conversion::IsDynamicMeshCompatibleWithSkeleton

Source/Runtime/MeshConversionEngineTypes/Public/DynamicMeshToSkeleton.h, строка 23 · prototype

```
bool UE::Conversion::IsDynamicMeshCompatibleWithSkeleton(const FDynamicMesh3 & InDynamicMesh,const USkeleton & InSkeleton,bool bDoParentChainCheck=true)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464283)

Комментарий исходника

```
Verify if a dynamic mesh is compatible with a USkeleton

@param InDynamicMesh  Dynamic mesh to compare the Skeleton against. Must have bone attributes enabled.
@param InSkeleton Skeleton asset to compare against the dynamic mesh skeletal attributes
@param bDoParentChainCheck  When true (the default) this method also compares if chains match with the parent.

@return true if the skeleton is compatible with the supplied dynamic mesh, false if not.
```

<a id="sym-1464377"></a>

## PREDECLARE_GEOMETRY

Source/Runtime/MeshConversionEngineTypes/Public/GeometryCollectionToDynamicMesh.h, строка 9 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-1464378"></a>

## UE::Geometry::FGeometryCollectionToDynamicMeshes::Init

Source/Runtime/MeshConversionEngineTypes/Public/GeometryCollectionToDynamicMesh.h, строка 63 · prototype

```
bool UE::Geometry::FGeometryCollectionToDynamicMeshes::Init(const FManagedArrayCollection & Collection,const FToMeshOptions & Options)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464286)

Комментарий исходника

```
Convert all meshes in the given collection to dynamic meshes
```

<a id="sym-1464379"></a>

## UE::Geometry::FGeometryCollectionToDynamicMeshes::InitFromTransformSelection

Source/Runtime/MeshConversionEngineTypes/Public/GeometryCollectionToDynamicMesh.h, строка 66 · prototype

```
bool UE::Geometry::FGeometryCollectionToDynamicMeshes::InitFromTransformSelection(const FManagedArrayCollection & Collection,TConstArrayView<int32> TransformIndices,const FToMeshOptions & Options)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464287)

Комментарий исходника

```
Convert the meshes in the collection at the given transforms to dynamic meshes
```

<a id="sym-1464380"></a>

## UE::Geometry::FGeometryCollectionToDynamicMeshes::UpdateGeometryCollection

Source/Runtime/MeshConversionEngineTypes/Public/GeometryCollectionToDynamicMesh.h, строка 70 · prototype

```
bool UE::Geometry::FGeometryCollectionToDynamicMeshes::UpdateGeometryCollection(FGeometryCollection & Collection,const FToCollectionOptions & Options) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464292)

Комментарий исходника

```
Update a geometry collection with the current meshes array
Note this updates a Geometry Collection rather than the more general FManagedArrayCollection because some of the updating code is specific to geometry collection
```

<a id="sym-1464381"></a>

## UE::Geometry::FGeometryCollectionToDynamicMeshes::AppendMeshToCollection

Source/Runtime/MeshConversionEngineTypes/Public/GeometryCollectionToDynamicMesh.h, строка 75 · prototype

```
int32 UE::Geometry::FGeometryCollectionToDynamicMeshes::AppendMeshToCollection(FGeometryCollection & Collection,const FDynamicMesh3 & Mesh,const FTransform & MeshTransform,const FToCollectionOptions & Options)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464294)

Комментарий исходника

```
Add a new mesh to the geometry collection
Note this updates a Geometry Collection rather than the more general FManagedArrayCollection because some of the updating code is specific to geometry collection
@return Index of added transform
```

<a id="sym-1464382"></a>

## UE::Geometry::FGeometryCollectionToDynamicMeshes::InternalFacePolyGroupName

Source/Runtime/MeshConversionEngineTypes/Public/GeometryCollectionToDynamicMesh.h, строка 80 · prototype

```
FName UE::Geometry::FGeometryCollectionToDynamicMeshes::InternalFacePolyGroupName()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464297)

Комментарий исходника

```
Get the name used for the polygroup that we optionally set on the dynamic mesh, corresponding to the internal face tags of the geometry collection triangles
```

<a id="sym-1464383"></a>

## UE::Geometry::FGeometryCollectionToDynamicMeshes::VisibleFacePolyGroupName

Source/Runtime/MeshConversionEngineTypes/Public/GeometryCollectionToDynamicMesh.h, строка 82 · prototype

```
FName UE::Geometry::FGeometryCollectionToDynamicMeshes::VisibleFacePolyGroupName()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464298)

Комментарий исходника

```
Get the name used for the polygroup that we optionally set on the dynamic mesh, corresponding to the invisible face tags of the geometry collection triangles
```

<a id="sym-1464384"></a>

## UE::Geometry::FGeometryCollectionToDynamicMeshes::InitHelper

Source/Runtime/MeshConversionEngineTypes/Public/GeometryCollectionToDynamicMesh.h, строка 88 · prototype

```
bool UE::Geometry::FGeometryCollectionToDynamicMeshes::InitHelper(const FManagedArrayCollection & Collection,bool bTransformInComponentSpace,TConstArrayView<FTransform3f> Transforms,bool bAllTransforms,TConstArrayView<int32> TransformIndices,const FToMeshOptions & Options)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464285)

Комментарий исходника

```
private helper method with shared implementation for all Init* methods
@param bTransformInComponentSpace If false, the Transforms array holds transforms that are relative to the corresponding bone parent. If true, the Transforms are all relative to a common coordinate space.
```

<a id="sym-1464385"></a>

## UE::Geometry::FGeometryCollectionToDynamicMeshes::GetCollectionTransforms

Source/Runtime/MeshConversionEngineTypes/Public/GeometryCollectionToDynamicMesh.h, строка 89 · prototype

```
TConstArrayView<FTransform3f> UE::Geometry::FGeometryCollectionToDynamicMeshes::GetCollectionTransforms(const FManagedArrayCollection & Collection)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464284)

<a id="sym-1464386"></a>

## UE::Geometry::FGeometryCollectionToDynamicMeshes::UpdateCollection

Source/Runtime/MeshConversionEngineTypes/Public/GeometryCollectionToDynamicMesh.h, строка 92 · prototype

```
bool UE::Geometry::FGeometryCollectionToDynamicMeshes::UpdateCollection(const FTransform & FromCollection,const FDynamicMesh3 & Mesh,int32 GeometryIdx,FGeometryCollection & Output,const FToCollectionOptions & Options)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464296)

Комментарий исходника

```
Update an existing geometry in a collection w/ a new mesh (w/ the same number of faces and vertices!)
```

<a id="sym-1464387"></a>

## UE::Conversion::RenderBuffersToDynamicMesh

Source/Runtime/MeshConversionEngineTypes/Public/IndexedMeshToDynamicMesh.h, строка 21 · prototype

```
bool UE::Conversion::RenderBuffersToDynamicMesh(const FStaticMeshVertexBuffers & VertexData,const FRawStaticIndexBuffer & IndexData,const FStaticMeshSectionArray & SectionData,FDynamicMesh3 & MeshOut,bool bAttemptToWeldSeams=false)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464299)

Комментарий исходника

```
Convert rendering buffer data (from FStaticMeshLODResources) to a DynamicMesh3.
The output FDynamicMesh3 attribute set will have as many UV channels as found in VertexData,
as well as overlay Tangents enabled/copied, and MaterialID set.
@param bAttemptToWeldSeams if true, try to weld seam edges together to create a more closed mesh using FMergeCoincidentMeshEdges
```

<a id="sym-1464388"></a>

## FMeshConversionEngineTypesModule::StartupModule

Source/Runtime/MeshConversionEngineTypes/Public/MeshConversionEngineTypesModule.h, строка 14 · prototype

```
void FMeshConversionEngineTypesModule::StartupModule()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464300)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-1464389"></a>

## FMeshConversionEngineTypesModule::ShutdownModule

Source/Runtime/MeshConversionEngineTypes/Public/MeshConversionEngineTypesModule.h, строка 15 · prototype

```
void FMeshConversionEngineTypesModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464301)

<a id="sym-1464390"></a>

## FSkeletalMeshLODModelToDynamicMesh::Convert

Source/Runtime/MeshConversionEngineTypes/Public/SkeletalMeshLODModelToDynamicMesh.h, строка 50 · prototype

```
void FSkeletalMeshLODModelToDynamicMesh::Convert(const FSkeletalMeshLODModel * MeshIn,FDynamicMesh3 & MeshOut,bool bCopyTangents=false)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1465.md#sym-1464353) · [вариант 2](symbols-1465.md#sym-1464356)

Комментарий исходника

```
Default conversion of MeshDescription to DynamicMesh
@param bCopyTangents  - if bDisableAttributes is false, this requests the tangent plane vectors (tangent and bitangent)
                         be stored as overlays in the MeshOut DynamicAttributeSet, provided they exist on the MeshIn
```

<a id="sym-1464391"></a>

## UE::Geometry::FSkeletalMeshLODRenderDataToDynamicMesh::Convert

Source/Runtime/MeshConversionEngineTypes/Public/SkeletalMeshLODRenderDataToDynamicMesh.h, строка 47 · prototype

```
bool UE::Geometry::FSkeletalMeshLODRenderDataToDynamicMesh::Convert(const FSkeletalMeshLODRenderData * SkeletalMeshResources,const FReferenceSkeleton & RefSkeleton,const ConversionOptions & Options,FDynamicMesh3 & OutputMesh,bool bHasVertexColors,TFunctionRef<FColor (int32)> GetVertexColorFromLODVertexIndex)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464357)

Комментарий исходника

```
@param bHasVertexColors					Whether to add vertex colors to the output (if available)
@param GetVertexColorFromLODVertexIndex	Function for getting the vertex color of a given vertex index
```

<a id="sym-1464392"></a>

## UE::Geometry::FSkeletalMeshLODRenderDataToDynamicMesh::Convert

Source/Runtime/MeshConversionEngineTypes/Public/SkeletalMeshLODRenderDataToDynamicMesh.h, строка 55 · prototype

```
bool UE::Geometry::FSkeletalMeshLODRenderDataToDynamicMesh::Convert(const FSkeletalMeshLODRenderData * SkeletalMeshResources,const FReferenceSkeleton & RefSkeleton,const ConversionOptions & Options,FDynamicMesh3 & OutputMesh)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464365)

<a id="sym-1464393"></a>

## UE::Geometry::FStaticMeshLODResourcesToDynamicMesh::Convert

Source/Runtime/MeshConversionEngineTypes/Public/StaticMeshLODResourcesToDynamicMesh.h, строка 41 · prototype

```
bool UE::Geometry::FStaticMeshLODResourcesToDynamicMesh::Convert(const FStaticMeshLODResources * StaticMeshResources,const ConversionOptions & Options,FDynamicMesh3 & OutputMesh,bool bHasVertexColors,TFunctionRef<FColor (int32)> GetVertexColorFromLODVertexIndex)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464367)

Комментарий исходника

```
@param bHasVertexColors					Whether to add vertex colors to the output (if available)
@param GetVertexColorFromLODVertexIndex	Function for getting the vertex color of a given vertex index
```

<a id="sym-1464394"></a>

## UE::Geometry::FStaticMeshLODResourcesToDynamicMesh::Convert

Source/Runtime/MeshConversionEngineTypes/Public/StaticMeshLODResourcesToDynamicMesh.h, строка 48 · prototype

```
bool UE::Geometry::FStaticMeshLODResourcesToDynamicMesh::Convert(const FStaticMeshLODResources * StaticMeshResources,const ConversionOptions & Options,FDynamicMesh3 & OutputMesh)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464374)

<a id="sym-1464395"></a>

## operator <<

Source/Runtime/MeshDescription/Private/MeshAttributeArray.cpp, строка 9 · function

```
FArchive & operator <<(FArchive & Ar,FAttributesSetEntry & Entry)
```

Границы Ctags · строки 9–37

```
11 Если (Ar.IsLoading())
13   Объявляет — uint32 AttributeType;
14   Операция — Ar << AttributeType
16   Объявляет — uint32 Extent = 1;
17   Если (Ar.CustomVer(FReleaseObjectVersion::GUID) == FReleaseObjectVersion::MeshDescriptionNewFormat || Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::MeshDescriptionNewFormat)
20     Операция — Ar << Extent
23   Вызывает Entry.CreateArrayOfType(AttributeType, Extent)
24   Вызывает Entry.Ptr->Serialize(Ar)
26 Иначе
28   Вызывает check(Entry.Ptr.IsValid())
29   Объявляет — uint32 AttributeType = Entry.Ptr->GetType();
30   Операция — Ar << AttributeType
31   Объявляет — uint32 Extent = Entry.Ptr->GetExtent();
32   Операция — Ar << Extent
33   Вызывает Entry.Ptr->Serialize(Ar)
36 Возвращает Ar
```

<a id="sym-1464396"></a>

## SerializeLegacy

Source/Runtime/MeshDescription/Private/MeshAttributeArray.cpp, строка 41 · function

```
void SerializeLegacy(FArchive & Ar,FAttributesSetBase & AttributesSet)
```

AST · строки 41–53

```
43 Операция — Ar << AttributesSet.NumElements
45 Объявляет — TMap<FName, TMeshAttributeArraySet<T>> OldContainer;
46 Операция — Ar << OldContainer
48 Перебор — for( const auto& MapEntry : OldContainer )
50   Вызывает AttributesSet.RegisterAttribute<T>( MapEntry.Key, 0 )
51   Записывает в static_cast<TMeshAttributeArraySet<T>&>( *AttributesSet.Map.FindChecked( MapEntry.Key ).Get() ) значение MapEntry.Value
```

<a id="sym-1464397"></a>

## operator <<

Source/Runtime/MeshDescription/Private/MeshAttributeArray.cpp, строка 56 · function

```
FArchive & operator <<(FArchive & Ar,FAttributesSetBase & AttributesSet)
```

Границы Ctags · строки 56–114

```
58 Вызывает Ar.UsingCustomVersion( FEditorObjectVersion::GUID )
59 Вызывает Ar.UsingCustomVersion( FReleaseObjectVersion::GUID )
61 Если ( Ar.IsLoading() && Ar.CustomVer( FEditorObjectVersion::GUID ) < FEditorObjectVersion::MeshDescriptionNewAttributeFormat )
64   Объявляет — int32 NumAttributeTypes;
65   Операция — Ar << NumAttributeTypes
66   Вызывает check( NumAttributeTypes == 7 )
68   Вызывает AttributesSet.Map.Empty()
69   Вызывает SerializeLegacy<FVector4f>( Ar, AttributesSet )
70   Вызывает SerializeLegacy<FVector3f>( Ar, AttributesSet )
71   Вызывает SerializeLegacy<FVector2f>( Ar, AttributesSet )
72   Вызывает SerializeLegacy<float>( Ar, AttributesSet )
73   Вызывает SerializeLegacy<int>( Ar, AttributesSet )
74   Вызывает SerializeLegacy<bool>( Ar, AttributesSet )
75   Вызывает SerializeLegacy<FName>( Ar, AttributesSet )
77   Возвращает Ar
80 Операция — Ar << AttributesSet.NumElements
83 Объявляет — TArray<TTuple<FName, FAttributesSetEntry>> TransientArrays;
84 Если ( Ar.IsSaving() && !Ar.IsTransacting() )
86   Цикл — for( TMap<FName, FAttributesSetEntry>::TIterator It( AttributesSet.Map ); It; ++It )
88     Если ( EnumHasAnyFlags( It.Value()->GetFlags(), EMeshAttributeFlags::Transient ) )
90       Вызывает TransientArrays.Emplace( MakeTuple( It.Key(), MoveTemp( It.Value() ) ) )
95   Перебор — for (const TTuple<FName, FAttributesSetEntry>& Item: TransientArrays)
97     Вызывает AttributesSet.Map.Remove(Item.Key)
102 Операция — Ar << AttributesSet.Map
105 Если ( Ar.IsSaving() && !Ar.IsTransacting() )
107   Перебор — for( TTuple<FName, FAttributesSetEntry>& TransientArray : TransientArrays )
109     Вызывает AttributesSet.Map.Emplace( TransientArray.Get<0>(), MoveTemp( TransientArray.Get<1>() ) )
113 Возвращает Ar
```

<a id="sym-1464398"></a>

## FAttributesSetBase::Remap

Source/Runtime/MeshDescription/Private/MeshAttributeArray.cpp, строка 117 · function

```
void FAttributesSetBase::Remap(const TSparseArray<int32> & IndexRemap)
```

AST · строки 117–134

```
120 Записывает в NumElements значение 0
121 Перебор — for( const int32 ElementIndex : IndexRemap )
123   Записывает в NumElements значение FMath::Max( NumElements, ElementIndex + 1 )
126 Перебор — for( auto& MapEntry : Map )
128   Если (MapEntry.Value->GetNumChannels() > 0)
130     Вызывает MapEntry.Value->Remap( IndexRemap )
131     Вызывает check( MapEntry.Value->GetNumElements() == NumElements )
```

<a id="sym-1464399"></a>

## FAttributesSetBase::AppendAttributesFrom

Source/Runtime/MeshDescription/Private/MeshAttributeArray.cpp, строка 137 · function

```
void FAttributesSetBase::AppendAttributesFrom(const FAttributesSetBase & OtherAttributesSet)
```

AST · строки 137–152

```
139 Вызывает check(OtherAttributesSet.NumElements == NumElements)
141 Перебор — for (const auto& MapPair : OtherAttributesSet.Map)
143   Если (Map.Contains(MapPair.Key))
145     Вызывает UE_LOGF(LogMeshDescription, Log, "Appending attribute '%ls' which already exists.", *MapPair.Key.ToString())
147   Иначе
149     Вызывает Map.Add(MapPair.Key, MapPair.Value)
```

<a id="sym-1464400"></a>

## FMeshAttributes::Register

Source/Runtime/MeshDescription/Private/MeshAttributes.cpp, строка 44 · function

```
void FMeshAttributes::Register(bool bKeepExistingAttribute)
```

AST · строки 44–47

```
45 Пустое тело функции.
```

<a id="sym-1464401"></a>

## FMeshDescription::FMeshDescription

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 37 · function

```
FMeshDescription::FMeshDescription()
```

Передаёт управление Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает Initialize()
```

<a id="sym-1464402"></a>

## FMeshDescription::FMeshDescription

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 43 · function

```
FMeshDescription::FMeshDescription(const FMeshDescription & Other)
```

AST · строки 43–47

```
45 Записывает в Elements значение Other.Elements
46 Вызывает Cache()
```

<a id="sym-1464403"></a>

## FMeshDescription::operator =

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 50 · function

```
FMeshDescription & FMeshDescription::operator =(const FMeshDescription & Other)
```

Границы Ctags · строки 50–58

```
52 Если (this != &Other)
54   Записывает в Elements значение Other.Elements
55   Вызывает Cache()
57 Возвращает *this
```

<a id="sym-1464404"></a>

## FMeshDescription::Initialize

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 61 · function

```
void FMeshDescription::Initialize()
```

AST · строки 61–103

```
64 Записывает в VertexElements значение Elements.Emplace(VerticesName).Get()
65 Записывает в VertexInstanceElements значение Elements.Emplace(VertexInstancesName).Get()
66 Записывает в UVElements значение Elements.Emplace(UVsName).Get()
67 Записывает в EdgeElements значение Elements.Emplace(EdgesName).Get()
68 Записывает в TriangleElements значение Elements.Emplace(TrianglesName).Get()
69 Записывает в PolygonElements значение Elements.Emplace(PolygonsName).Get()
70 Записывает в PolygonGroupElements значение Elements.Emplace(PolygonGroupsName).Get()
75 Записывает в VertexInstanceVertices значение VertexInstanceElements->Get().GetAttributes().RegisterIndexAttribute<FVertexID>(MeshAttribute::VertexInstance::VertexIndex, 1, EMeshAttributeFlags::Mandatory)
78 Записывает в EdgeVertices значение EdgeElements->Get().GetAttributes().RegisterIndexAttribute<FVertexID[2]>(MeshAttribute::Edge::VertexIndex, 1, EMeshAttributeFlags::Mandatory)
81 Записывает в TriangleVertexInstances значение TriangleElements->Get().GetAttributes().RegisterIndexAttribute<FVertexInstanceID[3]>(MeshAttribute::Triangle::VertexInstanceIndex, 1, EMeshAttributeFlags::Mandatory)
82 Записывает в TrianglePolygons значение TriangleElements->Get().GetAttributes().RegisterIndexAttribute<FPolygonID>(MeshAttribute::Triangle::PolygonIndex, 1, EMeshAttributeFlags::Mandatory)
83 Записывает в TrianglePolygonGroups значение TriangleElements->Get().GetAttributes().RegisterIndexAttribute<FPolygonGroupID>(MeshAttribute::Triangle::PolygonGroupIndex, 1, EMeshAttributeFlags::Mandatory)
86 Записывает в TriangleUVs значение TriangleElements->Get().GetAttributes().RegisterIndexAttribute<FUVID[3]>(MeshAttribute::Triangle::UVIndex, 0, EMeshAttributeFlags::Mandatory)
89 Записывает в TriangleVertices значение TriangleElements->Get().GetAttributes().RegisterIndexAttribute<FVertexID[3]>(MeshAttribute::Triangle::VertexIndex, 1, EMeshAttributeFlags::Mandatory | EMeshAttributeFlags::Transient)
90 Записывает в TriangleEdges значение TriangleElements->Get().GetAttributes().RegisterIndexAttribute<FEdgeID[3]>(MeshAttribute::Triangle::EdgeIndex, 1, EMeshAttributeFlags::Mandatory | EMeshAttributeFlags::Transient)
93 Записывает в PolygonPolygonGroups значение PolygonElements->Get().GetAttributes().RegisterIndexAttribute<FPolygonGroupID>(MeshAttribute::Polygon::PolygonGroupIndex, 1, EMeshAttributeFlags::Mandatory)
96 Записывает в VertexPositions значение VertexElements->Get().GetAttributes().RegisterAttribute(MeshAttribute::Vertex::Position, 1, FVector3f::ZeroVector, EMeshAttributeFlags::Lerpable | EMeshAttributeFlags::Mandatory)
99 Вызывает UVElements->Get().GetAttributes().RegisterAttribute(MeshAttribute::UV::UVCoordinate, 1, FVector2f::ZeroVector, EMeshAttributeFlags::Lerpable | EMeshAttributeFlags::Mandatory)
102 Вызывает InitializeIndexers()
```

<a id="sym-1464405"></a>

## FMeshDescription::InitializeIndexers

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 106 · function

```
void FMeshDescription::InitializeIndexers()
```

AST · строки 106–138

```
109 Вызывает VertexToVertexInstances.SetInitialNumReferences(6)
110 Вызывает VertexToVertexInstances.Set(VertexElements, VertexInstanceElements, MeshAttribute::VertexInstance::VertexIndex)
113 Вызывает VertexToEdges.SetInitialNumReferences(6)
114 Вызывает VertexToEdges.Set(VertexElements, EdgeElements, MeshAttribute::Edge::VertexIndex)
117 Вызывает VertexInstanceToTriangles.Set(VertexInstanceElements, TriangleElements, MeshAttribute::Triangle::VertexInstanceIndex)
120 Вызывает EdgeToTriangles.SetInitialNumReferences(2)
121 Вызывает EdgeToTriangles.Set(EdgeElements, TriangleElements, MeshAttribute::Triangle::EdgeIndex)
124 Вызывает UVToTriangles.SetInitialNumReferences(6)
125 Вызывает UVToTriangles.Set(UVElements, TriangleElements, MeshAttribute::Triangle::UVIndex)
128 Вызывает PolygonToTriangles.SetInitialNumReferences(1)
129 Вызывает PolygonToTriangles.Set(PolygonElements, TriangleElements, MeshAttribute::Triangle::PolygonIndex)
132 Вызывает PolygonGroupToTriangles.SetUnchunked()
133 Вызывает PolygonGroupToPolygons.SetUnchunked()
134 Вызывает PolygonGroupToTriangles.SetInitialNumReferences(256)
135 Вызывает PolygonGroupToPolygons.SetInitialNumReferences(256)
136 Вызывает PolygonGroupToTriangles.Set(PolygonGroupElements, TriangleElements, MeshAttribute::Triangle::PolygonGroupIndex)
137 Вызывает PolygonGroupToPolygons.Set(PolygonGroupElements, PolygonElements, MeshAttribute::Polygon::PolygonGroupIndex)
```

<a id="sym-1464406"></a>

## FMeshDescription::Cache

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 141 · function

```
void FMeshDescription::Cache()
```

AST · строки 141–168

```
144 Записывает в VertexElements значение Elements.Find(VerticesName)->Get()
145 Записывает в VertexInstanceElements значение Elements.Find(VertexInstancesName)->Get()
146 Записывает в UVElements значение Elements.Find(UVsName)->Get()
147 Записывает в EdgeElements значение Elements.Find(EdgesName)->Get()
148 Записывает в TriangleElements значение Elements.Find(TrianglesName)->Get()
149 Записывает в PolygonElements значение Elements.Find(PolygonsName)->Get()
150 Записывает в PolygonGroupElements значение Elements.Find(PolygonGroupsName)->Get()
153 Записывает в TriangleVertices значение TriangleElements->Get().GetAttributes().RegisterIndexAttribute<FVertexID[3]>(MeshAttribute::Triangle::VertexIndex, 1, EMeshAttributeFlags::Mandatory | EMeshAttributeFlags::Transient)
154 Записывает в TriangleEdges значение TriangleElements->Get().GetAttributes().RegisterIndexAttribute<FEdgeID[3]>(MeshAttribute::Triangle::EdgeIndex, 1, EMeshAttributeFlags::Mandatory | EMeshAttributeFlags::Transient)
157 Записывает в VertexInstanceVertices значение VertexInstanceElements->Get().GetAttributes().GetAttributesRef<FVertexID>(MeshAttribute::VertexInstance::VertexIndex)
158 Записывает в EdgeVertices значение EdgeElements->Get().GetAttributes().GetAttributesRef<TArrayView<FVertexID>>(MeshAttribute::Edge::VertexIndex)
159 Записывает в TriangleVertexInstances значение TriangleElements->Get().GetAttributes().GetAttributesRef<TArrayView<FVertexInstanceID>>(MeshAttribute::Triangle::VertexInstanceIndex)
160 Записывает в TrianglePolygons значение TriangleElements->Get().GetAttributes().GetAttributesRef<FPolygonID>(MeshAttribute::Triangle::PolygonIndex)
161 Записывает в TrianglePolygonGroups значение TriangleElements->Get().GetAttributes().GetAttributesRef<FPolygonGroupID>(MeshAttribute::Triangle::PolygonGroupIndex)
162 Записывает в TriangleUVs значение TriangleElements->Get().GetAttributes().GetAttributesRef<TArrayView<FUVID>>(MeshAttribute::Triangle::UVIndex)
163 Записывает в PolygonPolygonGroups значение PolygonElements->Get().GetAttributes().GetAttributesRef<FPolygonGroupID>(MeshAttribute::Polygon::PolygonGroupIndex)
164 Записывает в VertexPositions значение VertexElements->Get().GetAttributes().GetAttributesRef<FVector3f>(MeshAttribute::Vertex::Position)
167 Вызывает InitializeIndexers()
```

<a id="sym-1464407"></a>

## FMeshDescription::GetSerializationFormatVersions

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 170 · function

```
TConstArrayView<TPair<FGuid,int32>> FMeshDescription::GetSerializationFormatVersions()
```

AST · строки 170–184

```
176 Объявляет — static TPair<FGuid, int32> Versions[] { { FEditorObjectVersion::GUID, FEditorObjectVersion::SkeletalMeshSourceDataSupport16bitOfMaterialNumber }, { FReleaseObjectVersion::GUID, FReleaseObjectVersion::GeometryCollectionCacheRemovesMassToLocal }, { FEnterpriseObjectVersion::GUID, FEnterpriseObjectVersion::AddedParametricSurfaceData }, { FUE5MainStreamObjectVersion::GUID, FUE5MainStreamObjectVersion::RuntimeVirtualTextureMaterialValidation }, { FFortniteMainBranchObjectVersion::GUID, FFortniteMainBranchObjectVersion::DynamicMeshAttributesTriangleLabels }, };
183 Возвращает MakeArrayView(Versions)
```

<a id="sym-1464408"></a>

## FMeshDescription::Serialize

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 187 · function

```
void FMeshDescription::Serialize(FArchive & BaseAr)
```

AST · строки 187–250

```
189 Объявляет — FNameAsStringProxyArchive Ar(BaseAr);
197 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
198 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
199 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
200 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
202 Если (Ar.IsLoading() && Ar.CustomVer(FReleaseObjectVersion::GUID) < FReleaseObjectVersion::MeshDescriptionNewSerialization)
204   Вызывает UE_LOGF(LogLoad, Warning, "Deprecated serialization format")
207 Если (Ar.IsLoading() && Ar.CustomVer(FReleaseObjectVersion::GUID) != FReleaseObjectVersion::MeshDescriptionNewFormat && Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::MeshDescriptionNewFormat)
212   Вызывает SerializeLegacy(Ar)
214 Иначе
216   Операция — Ar << Elements
219   Если (Ar.IsLoading())
222     Если (Elements.Find(UVsName) == nullptr)
224       Вызывает UE_LOGF(LogLoad, Warning, "Couldn't find UV element container in mesh - adding an empty one")
225       Записывает в UVElements значение Elements.Emplace(UVsName).Get()
228     Вызывает Cache()
230     Перебор — for (FTriangleID TriangleID : TriangleElements->Get().GetElementIDs())
232       Цикл — for (int32 I = 0; I < 3; I++)
234         Объявляет — FVertexInstanceID VertexInstanceID = TriangleVertexInstances[TriangleID][I];
235         Записывает в TriangleVertices[TriangleID][I] значение VertexInstanceVertices[VertexInstanceID]
236         Вызывает VertexInstanceToTriangles.AddReferenceToKey(VertexInstanceID, TriangleID)
239       Цикл — for (int32 I = 0; I < 3; I++)
241         Объявляет — FEdgeID EdgeID = GetVertexPairEdge(TriangleVertices[TriangleID][I], TriangleVertices[TriangleID][(I+1) % 3]);
242         Записывает в TriangleEdges[TriangleID][I] значение EdgeID
243         Вызывает EdgeToTriangles.AddReferenceToKey(EdgeID, TriangleID)
247     Вызывает RebuildIndexers()
```

<a id="sym-1464409"></a>

## operator <<

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 258 · function

```
FArchive & operator <<(FArchive & Ar,FMeshVertex_Legacy & Vertex)
```

Границы Ctags · строки 258–268

```
260 Вызывает check(Ar.IsLoading())
261 Если (Ar.CustomVer(FReleaseObjectVersion::GUID) < FReleaseObjectVersion::MeshDescriptionNewSerialization)
263   Операция — Ar << Vertex.VertexInstanceIDs
264   Операция — Ar << Vertex.ConnectedEdgeIDs
267 Возвращает Ar
```

<a id="sym-1464410"></a>

## operator <<

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 277 · function

```
FArchive & operator <<(FArchive & Ar,FMeshVertexInstance_Legacy & VertexInstance)
```

Границы Ctags · строки 277–288

```
279 Вызывает check(Ar.IsLoading())
280 Операция — Ar << VertexInstance.VertexID
281 Если (Ar.CustomVer(FReleaseObjectVersion::GUID) < FReleaseObjectVersion::MeshDescriptionNewSerialization)
283   Объявляет — TArray<FPolygonID> ConnectedPolygons_DISCARD;
284   Операция — Ar << ConnectedPolygons_DISCARD
287 Возвращает Ar
```

<a id="sym-1464411"></a>

## operator <<

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 297 · function

```
FArchive & operator <<(FArchive & Ar,FMeshEdge_Legacy & Edge)
```

Границы Ctags · строки 297–309

```
299 Вызывает check(Ar.IsLoading())
300 Операция — Ar << Edge.VertexIDs[0]
301 Операция — Ar << Edge.VertexIDs[1]
302 Если (Ar.CustomVer(FReleaseObjectVersion::GUID) < FReleaseObjectVersion::MeshDescriptionNewSerialization)
304   Объявляет — TArray<FPolygonID> ConnectedPolygons_DISCARD;
305   Операция — Ar << ConnectedPolygons_DISCARD
308 Возвращает Ar
```

<a id="sym-1464412"></a>

## operator <<

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 318 · function

```
FArchive & operator <<(FArchive & Ar,FMeshTriangle_Legacy & Triangle)
```

Границы Ctags · строки 318–331

```
320 Вызывает check(Ar.IsLoading())
321 Операция — Ar << Triangle.VertexInstanceIDs[0]
322 Операция — Ar << Triangle.VertexInstanceIDs[1]
323 Операция — Ar << Triangle.VertexInstanceIDs[2]
325 Если (Ar.CustomVer(FEditorObjectVersion::GUID) >= FEditorObjectVersion::MeshDescriptionTriangles)
327   Операция — Ar << Triangle.PolygonID
330 Возвращает Ar
```

<a id="sym-1464413"></a>

## operator <<

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 341 · function

```
FArchive & operator <<(FArchive & Ar,FMeshPolygon_Legacy & Polygon)
```

Границы Ctags · строки 341–361

```
343 Вызывает check(Ar.IsLoading())
344 Операция — Ar << Polygon.VertexInstanceIDs
346 Если (Ar.CustomVer(FEditorObjectVersion::GUID) < FEditorObjectVersion::MeshDescriptionRemovedHoles)
348   Объявляет — TArray<TArray<FVertexInstanceID>> Empty;
349   Операция — Ar << Empty
352 Если (Ar.CustomVer(FReleaseObjectVersion::GUID) < FReleaseObjectVersion::MeshDescriptionNewSerialization)
354   Объявляет — TArray<FMeshTriangle_Legacy> Triangles_DISCARD;
355   Операция — Ar << Triangles_DISCARD
358 Операция — Ar << Polygon.PolygonGroupID
360 Возвращает Ar
```

<a id="sym-1464414"></a>

## operator <<

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 369 · function

```
FArchive & operator <<(FArchive & Ar,FMeshPolygonGroup_Legacy & PolygonGroup)
```

Границы Ctags · строки 369–378

```
371 Вызывает check(Ar.IsLoading())
372 Если (Ar.CustomVer(FReleaseObjectVersion::GUID) < FReleaseObjectVersion::MeshDescriptionNewSerialization)
374   Операция — Ar << PolygonGroup.Polygons
377 Возвращает Ar
```

<a id="sym-1464415"></a>

## FFixAttributesSizeHelper::FFixAttributesSizeHelper

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 385 · function

```
FFixAttributesSizeHelper::FFixAttributesSizeHelper(int32 InExpectedNum)
```

AST · строки 385–388

```
386 Инициализирует — : ExpectedNum(InExpectedNum), bAllDefault(true)
388 Пустое тело функции.
```

<a id="sym-1464416"></a>

## FFixAttributesSizeHelper::operator ()

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 391 · function

```
void FFixAttributesSizeHelper::operator ()(const FName AttributeName,TMeshAttributesRef<T,TArrayView<U>> AttributeArrayRef)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 391–395

```
394 Вызывает check(false)
```

<a id="sym-1464417"></a>

## FFixAttributesSizeHelper::operator ()

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 398 · function

```
void FFixAttributesSizeHelper::operator ()(const FName AttributeName,TMeshAttributesRef<T,TArrayAttribute<U>> AttributeArrayRef)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 398–402

```
401 Вызывает check(false)
```

<a id="sym-1464418"></a>

## FFixAttributesSizeHelper::operator ()

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 404 · function

```
void FFixAttributesSizeHelper::operator ()(const FName AttributeName,TMeshAttributesRef<T,FTransform> AttributeArrayRef)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 404–408

```
407 Вызывает check(false)
```

<a id="sym-1464419"></a>

## FFixAttributesSizeHelper::operator ()

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 411 · function

```
void FFixAttributesSizeHelper::operator ()(const FName AttributeName,TMeshAttributesRef<T,U> AttributeArrayRef)
```

AST · строки 411–427

```
413 Если (bAllDefault)
415   Цикл — for (int32 Channel = 0; Channel < AttributeArrayRef.GetNumChannels(); Channel++)
417     Цикл — for (int32 Index = ExpectedNum; Index < AttributeArrayRef.GetNumElements(); Index++)
419       Если (AttributeArrayRef.Get(T(Index), Channel) != AttributeArrayRef.GetDefaultValue())
421         Записывает в bAllDefault значение false
422         Завершает вызов без значения
```

<a id="sym-1464420"></a>

## FixAttributesSize

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 435 · function

```
void FixAttributesSize(int32 ExpectedNum,TAttributesSet<T> & AttributesSet)
```

AST · строки 435–443

```
439 Объявляет — FFixAttributesSizeHelper<T> Helper(ExpectedNum);
440 Вызывает AttributesSet.ForEach(Helper)
441 Вызывает check(Helper.bAllDefault)
442 Вызывает AttributesSet.SetNumElements(ExpectedNum)
```

<a id="sym-1464421"></a>

## FMeshDescription::SerializeLegacy

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 445 · function

```
void FMeshDescription::SerializeLegacy(FArchive & Ar)
```

AST · строки 445–584

```
447 Объявляет — TMeshElementArray<FMeshVertex_Legacy, FVertexID> VertexArray;
448 Объявляет — TMeshElementArray<FMeshVertexInstance_Legacy, FVertexInstanceID> VertexInstanceArray;
449 Объявляет — TMeshElementArray<FMeshEdge_Legacy, FEdgeID> EdgeArray;
450 Объявляет — TMeshElementArray<FMeshTriangle_Legacy, FTriangleID> TriangleArray;
451 Объявляет — TMeshElementArray<FMeshPolygon_Legacy, FPolygonID> PolygonArray;
452 Объявляет — TMeshElementArray<FMeshPolygonGroup_Legacy, FPolygonGroupID> PolygonGroupArray;
454 Объявляет — TAttributesSet<FVertexID> VertexAttributesSet;
455 Объявляет — TAttributesSet<FVertexInstanceID> VertexInstanceAttributesSet;
456 Объявляет — TAttributesSet<FEdgeID> EdgeAttributesSet;
457 Объявляет — TAttributesSet<FTriangleID> TriangleAttributesSet;
458 Объявляет — TAttributesSet<FPolygonID> PolygonAttributesSet;
459 Объявляет — TAttributesSet<FPolygonGroupID> PolygonGroupAttributesSet;
461 Операция — Ar << VertexArray
462 Операция — Ar << VertexInstanceArray
463 Операция — Ar << EdgeArray
464 Операция — Ar << PolygonArray
465 Операция — Ar << PolygonGroupArray
467 Операция — Ar << VertexAttributesSet
468 Операция — Ar << VertexInstanceAttributesSet
469 Операция — Ar << EdgeAttributesSet
470 Операция — Ar << PolygonAttributesSet
471 Операция — Ar << PolygonGroupAttributesSet
473 Вызывает FixAttributesSize(VertexArray.GetArraySize(), VertexAttributesSet)
474 Вызывает FixAttributesSize(VertexInstanceArray.GetArraySize(), VertexInstanceAttributesSet)
475 Вызывает FixAttributesSize(EdgeArray.GetArraySize(), EdgeAttributesSet)
476 Вызывает FixAttributesSize(PolygonArray.GetArraySize(), PolygonAttributesSet)
477 Вызывает FixAttributesSize(PolygonGroupArray.GetArraySize(), PolygonGroupAttributesSet)
480 Если (Ar.CustomVer(FEditorObjectVersion::GUID) >= FEditorObjectVersion::MeshDescriptionTriangles)
482   Операция — Ar << TriangleArray
483   Операция — Ar << TriangleAttributesSet
485   Вызывает FixAttributesSize(TriangleArray.GetArraySize(), TriangleAttributesSet)
491 Вызывает Initialize()
493 Перебор — for (FVertexID VertexID : VertexArray.GetElementIDs())
495   Вызывает VertexElements->Get().Insert(VertexID)
498 Перебор — for (FVertexInstanceID VertexInstanceID : VertexInstanceArray.GetElementIDs())
500   Вызывает VertexInstanceElements->Get().Insert(VertexInstanceID)
501   Объявляет — FVertexID VertexID = VertexInstanceArray[VertexInstanceID].VertexID;
502   Записывает в VertexInstanceVertices[VertexInstanceID] значение VertexID
503   Вызывает VertexToVertexInstances.AddReferenceToKey(VertexID, VertexInstanceID)
506 Перебор — for (FEdgeID EdgeID : EdgeArray.GetElementIDs())
508   Вызывает EdgeElements->Get().Insert(EdgeID)
509   Объявляет — FVertexID VertexID0 = EdgeArray[EdgeID].VertexIDs[0];
510   Объявляет — FVertexID VertexID1 = EdgeArray[EdgeID].VertexIDs[1];
511   Записывает в EdgeVertices[EdgeID][0] значение VertexID0
512   Записывает в EdgeVertices[EdgeID][1] значение VertexID1
513   Вызывает VertexToEdges.AddReferenceToKey(VertexID0, EdgeID)
514   Вызывает VertexToEdges.AddReferenceToKey(VertexID1, EdgeID)
517 Перебор — for (FPolygonGroupID PolygonGroupID : PolygonGroupArray.GetElementIDs())
519   Вызывает PolygonGroupElements->Get().Insert(PolygonGroupID)
522 Перебор — for (FPolygonID PolygonID : PolygonArray.GetElementIDs())
524   Вызывает PolygonElements->Get().Insert(PolygonID)
525   Объявляет — FPolygonGroupID PolygonGroupID = PolygonArray[PolygonID].PolygonGroupID;
526   Записывает в PolygonPolygonGroups[PolygonID] значение PolygonGroupID
527   Вызывает PolygonGroupToPolygons.AddReferenceToKey(PolygonGroupID, PolygonID)
530   Если (Ar.CustomVer(FEditorObjectVersion::GUID) < FEditorObjectVersion::MeshDescriptionTriangles)
532     Вызывает check(PolygonArray[PolygonID].VertexInstanceIDs.Num() >= 3)
533     Вызывает CreatePolygonTriangles(PolygonID, PolygonArray[PolygonID].VertexInstanceIDs)
538 Если (Ar.CustomVer(FEditorObjectVersion::GUID) >= FEditorObjectVersion::MeshDescriptionTriangles)
540   Перебор — for (FTriangleID TriangleID : TriangleArray.GetElementIDs())
542     Вызывает TriangleElements->Get().Insert(TriangleID)
543     Объявляет — FPolygonID PolygonID = TriangleArray[TriangleID].PolygonID;
544     Объявляет — FPolygonGroupID PolygonGroupID = PolygonArray[PolygonID].PolygonGroupID;
545     Записывает в TrianglePolygons[TriangleID] значение PolygonID
546     Записывает в TrianglePolygonGroups[TriangleID] значение PolygonGroupID
547     Вызывает PolygonToTriangles.AddReferenceToKey(PolygonID, TriangleID)
548     Вызывает PolygonGroupToTriangles.AddReferenceToKey(PolygonGroupID, TriangleID)
550     Цикл — for (int32 I = 0; I < 3; I++)
552       Объявляет — FVertexInstanceID VertexInstanceID = TriangleArray[TriangleID].VertexInstanceIDs[I];
553       Записывает в TriangleVertexInstances[TriangleID][I] значение VertexInstanceID
554       Записывает в TriangleVertices[TriangleID][I] значение VertexInstanceVertices[VertexInstanceID]
555       Вызывает VertexInstanceToTriangles.AddReferenceToKey(VertexInstanceID, TriangleID)
558     Цикл — for (int32 I = 0; I < 3; I++)
560       Объявляет — FEdgeID EdgeID = GetVertexPairEdge(TriangleVertices[TriangleID][I], TriangleVertices[TriangleID][(I+1) % 3]);
561       Записывает в TriangleEdges[TriangleID][I] значение EdgeID
562       Вызывает EdgeToTriangles.AddReferenceToKey(EdgeID, TriangleID)
568 Вызывает VertexElements->Get().GetAttributes().UnregisterAttribute(MeshAttribute::Vertex::Position)
571 Вызывает VertexElements->Get().GetAttributes().AppendAttributesFrom(VertexAttributesSet)
572 Вызывает VertexInstanceElements->Get().GetAttributes().AppendAttributesFrom(VertexInstanceAttributesSet)
573 Вызывает EdgeElements->Get().GetAttributes().AppendAttributesFrom(EdgeAttributesSet)
574 Вызывает PolygonElements->Get().GetAttributes().AppendAttributesFrom(PolygonAttributesSet)
575 Вызывает PolygonGroupElements->Get().GetAttributes().AppendAttributesFrom(PolygonGroupAttributesSet)
577 Если (Ar.CustomVer(FEditorObjectVersion::GUID) >= FEditorObjectVersion::MeshDescriptionTriangles)
579   Вызывает TriangleElements->Get().GetAttributes().AppendAttributesFrom(TriangleAttributesSet)
582 Вызывает Cache()
583 Вызывает BuildIndexers()
```

<a id="sym-1464422"></a>

## FMeshDescription::ResetIndexers

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 587 · function

```
void FMeshDescription::ResetIndexers()
```

AST · строки 587–597

```
589 Вызывает VertexToVertexInstances.Reset()
590 Вызывает VertexToEdges.Reset()
591 Вызывает VertexInstanceToTriangles.Reset()
592 Вызывает EdgeToTriangles.Reset()
593 Вызывает UVToTriangles.Reset()
594 Вызывает PolygonToTriangles.Reset()
595 Вызывает PolygonGroupToTriangles.Reset()
596 Вызывает PolygonGroupToPolygons.Reset()
```

<a id="sym-1464423"></a>

## FMeshDescription::BuildIndexers

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 600 · function

```
void FMeshDescription::BuildIndexers()
```

AST · строки 600–610

```
602 Вызывает VertexToVertexInstances.Build()
603 Вызывает VertexToEdges.Build()
604 Вызывает VertexInstanceToTriangles.Build()
605 Вызывает EdgeToTriangles.Build()
606 Вызывает UVToTriangles.Build()
607 Вызывает PolygonToTriangles.Build()
608 Вызывает PolygonGroupToTriangles.Build()
609 Вызывает PolygonGroupToPolygons.Build()
```

<a id="sym-1464424"></a>

## FMeshDescription::RebuildIndexers

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 613 · function

```
void FMeshDescription::RebuildIndexers()
```

AST · строки 613–623

```
615 Вызывает VertexToVertexInstances.ForceRebuild()
616 Вызывает VertexToEdges.ForceRebuild()
617 Вызывает VertexInstanceToTriangles.ForceRebuild()
618 Вызывает EdgeToTriangles.ForceRebuild()
619 Вызывает UVToTriangles.ForceRebuild()
620 Вызывает PolygonToTriangles.ForceRebuild()
621 Вызывает PolygonGroupToTriangles.ForceRebuild()
622 Вызывает PolygonGroupToPolygons.ForceRebuild()
```

<a id="sym-1464425"></a>

## FMeshDescription::Empty

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 626 · function

```
void FMeshDescription::Empty()
```

AST · строки 626–633

```
628 Перебор — for (TPair<FName, FMeshElementTypeWrapper>& ElementsItem: Elements)
630   Вызывает ElementsItem.Value.Get()->Reset()
632 Вызывает ResetIndexers()
```

<a id="sym-1464426"></a>

## FMeshDescription::IsEmpty

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 636 · function

```
bool FMeshDescription::IsEmpty() const
```

AST · строки 636–646

```
638 Перебор — for (const TPair<FName, FMeshElementTypeWrapper>& ElementsItem: Elements)
640   Если (!ElementsItem.Value.Get()->IsEmpty())
642     Возвращает false
645 Возвращает true
```

<a id="sym-1464427"></a>

## FMeshDescription::NeedsCompact

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 648 · function

```
bool FMeshDescription::NeedsCompact() const
```

AST · строки 648–659

```
650 Возвращает ( VertexElements->Get().GetArraySize() != VertexElements->Get().Num() || VertexInstanceElements->Get().GetArraySize() != VertexInstanceElements->Get().Num() || EdgeElements->Get().GetArraySize() != EdgeElements->Get().Num() || TriangleElements->Get().GetArraySize() != TriangleElements->Get().Num() || PolygonElements->Get().GetArraySize() != PolygonElements->Get().Num() || PolygonGroupElements->Get().GetArraySize() != PolygonGroupElements->Get().Num() )
```

<a id="sym-1464428"></a>

## FMeshDescription::Compact

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 661 · function

```
void FMeshDescription::Compact(FElementIDRemappings & OutRemappings)
```

AST · строки 661–671

```
663 Вызывает VertexElements->Get().Compact(OutRemappings.NewVertexIndexLookup)
664 Вызывает VertexInstanceElements->Get().Compact(OutRemappings.NewVertexInstanceIndexLookup)
665 Вызывает EdgeElements->Get().Compact(OutRemappings.NewEdgeIndexLookup)
666 Вызывает TriangleElements->Get().Compact(OutRemappings.NewTriangleIndexLookup)
667 Вызывает PolygonElements->Get().Compact(OutRemappings.NewPolygonIndexLookup)
668 Вызывает PolygonGroupElements->Get().Compact(OutRemappings.NewPolygonGroupIndexLookup)
670 Вызывает FixUpElementIDs(OutRemappings)
```

<a id="sym-1464429"></a>

## FMeshDescription::Remap

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 674 · function

```
void FMeshDescription::Remap(const FElementIDRemappings & Remappings)
```

AST · строки 674–684

```
676 Вызывает VertexElements->Get().Remap(Remappings.NewVertexIndexLookup)
677 Вызывает VertexInstanceElements->Get().Remap(Remappings.NewVertexInstanceIndexLookup)
678 Вызывает EdgeElements->Get().Remap(Remappings.NewEdgeIndexLookup)
679 Вызывает TriangleElements->Get().Remap(Remappings.NewTriangleIndexLookup)
680 Вызывает PolygonElements->Get().Remap(Remappings.NewPolygonIndexLookup)
681 Вызывает PolygonGroupElements->Get().Remap(Remappings.NewPolygonGroupIndexLookup)
683 Вызывает FixUpElementIDs(Remappings)
```

<a id="sym-1464430"></a>

## FMeshDescription::FixUpElementIDs

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 687 · function

```
void FMeshDescription::FixUpElementIDs(const FElementIDRemappings & Remappings)
```

AST · строки 687–724

```
690 Перебор — for (const FVertexInstanceID VertexInstanceID : VertexInstanceElements->Get().GetElementIDs())
692   Записывает в VertexInstanceVertices[VertexInstanceID] значение Remappings.GetRemappedVertexID(VertexInstanceVertices[VertexInstanceID])
695 Перебор — for (const FEdgeID EdgeID : EdgeElements->Get().GetElementIDs())
698   Цикл — for (int32 Index = 0; Index < 2; Index++)
700     Записывает в EdgeVertices[EdgeID][Index] значение Remappings.GetRemappedVertexID(EdgeVertices[EdgeID][Index])
704 Перебор — for (const FTriangleID TriangleID : TriangleElements->Get().GetElementIDs())
707   Цикл — for (int32 Index = 0; Index < 3; Index++)
709     Записывает в TriangleVertexInstances[TriangleID][Index] значение Remappings.GetRemappedVertexInstanceID(TriangleVertexInstances[TriangleID][Index])
710     Записывает в TriangleEdges[TriangleID][Index] значение Remappings.GetRemappedEdgeID(TriangleEdges[TriangleID][Index])
711     Записывает в TriangleVertices[TriangleID][Index] значение Remappings.GetRemappedVertexID(TriangleVertices[TriangleID][Index])
714   Записывает в TrianglePolygons[TriangleID] значение Remappings.GetRemappedPolygonID(TrianglePolygons[TriangleID])
715   Записывает в TrianglePolygonGroups[TriangleID] значение Remappings.GetRemappedPolygonGroupID(TrianglePolygonGroups[TriangleID])
718 Перебор — for (const FPolygonID PolygonID : PolygonElements->Get().GetElementIDs())
720   Записывает в PolygonPolygonGroups[PolygonID] значение Remappings.GetRemappedPolygonGroupID(PolygonPolygonGroups[PolygonID])
723 Вызывает RebuildIndexers()
```

<a id="sym-1464431"></a>

## FMeshDescription::CreateVertexInstance_Internal

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 727 · function

```
void FMeshDescription::CreateVertexInstance_Internal(const FVertexInstanceID VertexInstanceID,const FVertexID VertexID)
```

AST · строки 727–731

```
729 Записывает в VertexInstanceVertices[VertexInstanceID] значение VertexID
730 Вызывает VertexToVertexInstances.AddReferenceToKey(VertexID, VertexInstanceID)
```

<a id="sym-1464432"></a>

## FMeshDescription::DeleteVertexInstance_Internal

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 735 · function

```
void FMeshDescription::DeleteVertexInstance_Internal(const FVertexInstanceID VertexInstanceID,TContainer<FVertexID> * InOutOrphanedVerticesPtr)
```

AST · строки 735–753

```
737 Вызывает checkSlow(VertexInstanceToTriangles.Find(VertexInstanceID).Num() == 0)
739 Объявляет — const FVertexID VertexID = VertexInstanceVertices[VertexInstanceID];
740 Вызывает VertexToVertexInstances.RemoveReferenceFromKey(VertexID, VertexInstanceID)
742 Вызывает VertexInstanceElements->Get().Remove(VertexInstanceID)
743 Вызывает VertexInstanceToTriangles.RemoveKey(VertexInstanceID)
747 Если (InOutOrphanedVerticesPtr && VertexToVertexInstances.Find(VertexID).Num() == 0 && VertexToEdges.Find(VertexID).Num() == 0)
751   Вызывает AddUnique(*InOutOrphanedVerticesPtr, VertexID)
```

<a id="sym-1464433"></a>

## FMeshDescription::DeleteVertexInstance

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 755 · function

```
void FMeshDescription::DeleteVertexInstance(const FVertexInstanceID VertexInstanceID,TArray<FVertexID> * InOutOrphanedVerticesPtr)
```

AST · строки 755–758

```
757 Вызывает DeleteVertexInstance_Internal<TArray>(VertexInstanceID, InOutOrphanedVerticesPtr)
```

<a id="sym-1464434"></a>

## FMeshDescription::CreateEdge_Internal

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 760 · function

```
void FMeshDescription::CreateEdge_Internal(const FEdgeID EdgeID,const FVertexID VertexID0,const FVertexID VertexID1)
```

AST · строки 760–770

```
762 Вызывает checkSlow(GetVertexPairEdge(VertexID0, VertexID1) == INDEX_NONE)
764 Объявляет — TArrayView<FVertexID> EdgeVertexIDs = EdgeVertices[EdgeID];
765 Записывает в EdgeVertexIDs[0] значение VertexID0
766 Записывает в EdgeVertexIDs[1] значение VertexID1
768 Вызывает VertexToEdges.AddReferenceToKey(VertexID0, EdgeID)
769 Вызывает VertexToEdges.AddReferenceToKey(VertexID1, EdgeID)
```

<a id="sym-1464435"></a>

## FMeshDescription::DeleteEdge_Internal

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 773 · function

```
void FMeshDescription::DeleteEdge_Internal(const FEdgeID EdgeID,TContainer<FVertexID> * InOutOrphanedVerticesPtr)
```

AST · строки 773–800

```
775 Объявляет — const FVertexID VertexID0 = EdgeVertices[EdgeID][0];
776 Объявляет — const FVertexID VertexID1 = EdgeVertices[EdgeID][1];
778 Вызывает VertexToEdges.RemoveReferenceFromKey(VertexID0, EdgeID)
779 Вызывает VertexToEdges.RemoveReferenceFromKey(VertexID1, EdgeID)
781 Вызывает EdgeElements->Get().Remove(EdgeID)
782 Вызывает EdgeToTriangles.RemoveKey(EdgeID)
786 Если (InOutOrphanedVerticesPtr)
788   Если (VertexToEdges.Find(VertexID0).Num() == 0)
790     Вызывает check(VertexToVertexInstances.Find(VertexID0).Num() == 0)
791     Вызывает AddUnique(*InOutOrphanedVerticesPtr, VertexID0)
794   Если (VertexToEdges.Find(VertexID1).Num() == 0)
796     Вызывает check(VertexToVertexInstances.Find(VertexID1).Num() == 0)
797     Вызывает AddUnique(*InOutOrphanedVerticesPtr, VertexID1)
```

<a id="sym-1464436"></a>

## FMeshDescription::DeleteEdge

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 802 · function

```
void FMeshDescription::DeleteEdge(const FEdgeID EdgeID,TArray<FVertexID> * InOutOrphanedVerticesPtr)
```

AST · строки 802–805

```
804 Вызывает DeleteEdge_Internal<TArray>(EdgeID, InOutOrphanedVerticesPtr)
```

<a id="sym-1464437"></a>

## FMeshDescription::CreateTriangle_Internal

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 807 · function

```
void FMeshDescription::CreateTriangle_Internal(const FTriangleID TriangleID,const FPolygonGroupID PolygonGroupID,TArrayView<const FVertexInstanceID> VertexInstanceIDs,TArray<FEdgeID> * OutEdgeIDs)
```

AST · строки 807–863

```
809 Если (OutEdgeIDs)
811   Вызывает OutEdgeIDs->Empty()
815 Объявляет — TArrayView<FVertexInstanceID> TriVertexInstanceIDs = TriangleVertexInstances[TriangleID];
816 Вызывает check(VertexInstanceIDs.Num() == 3)
817 Записывает в TriVertexInstanceIDs[0] значение VertexInstanceIDs[0]
818 Записывает в TriVertexInstanceIDs[1] значение VertexInstanceIDs[1]
819 Записывает в TriVertexInstanceIDs[2] значение VertexInstanceIDs[2]
822 Записывает в TrianglePolygonGroups[TriangleID] значение PolygonGroupID
823 Вызывает PolygonGroupToTriangles.AddReferenceToKey(PolygonGroupID, TriangleID)
827 Объявляет — FPolygonID PolygonID = PolygonElements->Get().Add();
828 Записывает в PolygonPolygonGroups[PolygonID] значение PolygonGroupID
829 Вызывает PolygonGroupToPolygons.AddReferenceToKey(PolygonGroupID, PolygonID)
831 Записывает в TrianglePolygons[TriangleID] значение PolygonID
832 Вызывает PolygonToTriangles.AddReferenceToKey(PolygonID, TriangleID)
834 Объявляет — TArrayView<FVertexID> TriVertexIDs = TriangleVertices[TriangleID];
835 Объявляет — TArrayView<FEdgeID> TriEdgeIDs = TriangleEdges[TriangleID];
837 Цикл — for (int32 Index = 0; Index < 3; ++Index)
839   Объявляет — const FVertexInstanceID VertexInstanceID = TriVertexInstanceIDs[Index];
840   Объявляет — const FVertexInstanceID NextVertexInstanceID = TriVertexInstanceIDs[(Index == 2) ? 0 : Index + 1];
842   Объявляет — const FVertexID ThisVertexID = VertexInstanceVertices[VertexInstanceID];
843   Объявляет — const FVertexID NextVertexID = VertexInstanceVertices[NextVertexInstanceID];
845   Записывает в TriVertexIDs[Index] значение ThisVertexID
848   Объявляет — FEdgeID EdgeID = GetVertexPairEdge(ThisVertexID, NextVertexID);
849   Если (EdgeID == INDEX_NONE)
851     Записывает в EdgeID значение CreateEdge(ThisVertexID, NextVertexID)
852     Если (OutEdgeIDs)
854       Вызывает OutEdgeIDs->Add(EdgeID)
858   Записывает в TriEdgeIDs[Index] значение EdgeID
860   Вызывает VertexInstanceToTriangles.AddReferenceToKey(VertexInstanceID, TriangleID)
861   Вызывает EdgeToTriangles.AddReferenceToKey(EdgeID, TriangleID)
```

<a id="sym-1464438"></a>

## FMeshDescription::SetTriangleUVIndices

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 866 · function

```
void FMeshDescription::SetTriangleUVIndices(const FTriangleID TriangleID,TArrayView<const FUVID> UVIDs,int32 UVChannel)
```

AST · строки 866–875

```
868 Объявляет — TArrayView<FUVID> TriUVs = TriangleUVs.Get(TriangleID, UVChannel);
869 Записывает в TriUVs[0] значение UVIDs[0]
870 Записывает в TriUVs[1] значение UVIDs[1]
871 Записывает в TriUVs[2] значение UVIDs[2]
872 Вызывает UVToTriangles.AddReferenceToKey(UVIDs[0], TriangleID, UVChannel)
873 Вызывает UVToTriangles.AddReferenceToKey(UVIDs[1], TriangleID, UVChannel)
874 Вызывает UVToTriangles.AddReferenceToKey(UVIDs[2], TriangleID, UVChannel)
```

<a id="sym-1464439"></a>

## FMeshDescription::DeleteTriangle_Internal

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 879 · function

```
void FMeshDescription::DeleteTriangle_Internal(const FTriangleID TriangleID,TContainer<FEdgeID> * InOutOrphanedEdgesPtr,TContainer<FVertexInstanceID> * InOutOrphanedVertexInstancesPtr,TContainer<FPolygonGroupID> * InOutOrphanedPolygonGroupsPtr)
```

AST · строки 879–953

```
881 Объявляет — const FPolygonGroupID PolygonGroupID = TrianglePolygonGroups[TriangleID];
882 Вызывает PolygonGroupToTriangles.RemoveReferenceFromKey(PolygonGroupID, TriangleID)
884 Объявляет — const FPolygonID PolygonID = TrianglePolygons[TriangleID];
885 Вызывает PolygonToTriangles.RemoveReferenceFromKey(PolygonID, TriangleID)
887 Объявляет — TArrayView<FVertexInstanceID> TriVertexInstanceIDs = TriangleVertexInstances[TriangleID];
888 Объявляет — TArrayView<FEdgeID> TriEdgeIDs = TriangleEdges[TriangleID];
890 Цикл — for (int32 Index = 0; Index < 3; ++Index)
904   Объявляет — const FVertexInstanceID VertexInstanceID = TriVertexInstanceIDs[Index];
906   Вызывает VertexInstanceToTriangles.RemoveReferenceFromKey(VertexInstanceID, TriangleID)
907   Записывает в TriVertexInstanceIDs[Index] значение INDEX_NONE
909   Если (InOutOrphanedVertexInstancesPtr && VertexInstanceToTriangles.Find(VertexInstanceID).Num() == 0)
911     Вызывает AddUnique(*InOutOrphanedVertexInstancesPtr, VertexInstanceID)
916   Объявляет — const FEdgeID EdgeID = TriEdgeIDs[Index];
918   Вызывает EdgeToTriangles.RemoveReferenceFromKey(EdgeID, TriangleID)
919   Записывает в TriEdgeIDs[Index] значение INDEX_NONE
921   Если (InOutOrphanedEdgesPtr && EdgeToTriangles.Find(EdgeID).Num() == 0)
923     Вызывает AddUnique(*InOutOrphanedEdgesPtr, EdgeID)
928   Цикл — for (int32 UVIndex = 0; UVIndex < TriangleUVs.GetNumChannels(); UVIndex++)
930     Объявляет — TArrayView<const FUVID> TriUVs = TriangleUVs.Get(TriangleID, UVIndex);
931     Объявляет — FUVID UVID = TriUVs[Index];
932     Вызывает UVToTriangles.RemoveReferenceFromKey(UVID, TriangleID, UVIndex)
936 Если (PolygonToTriangles.Find(PolygonID).Num() == 0)
939   Вызывает check(PolygonPolygonGroups[PolygonID] == PolygonGroupID)
940   Вызывает PolygonGroupToPolygons.RemoveReferenceFromKey(PolygonGroupID, PolygonID)
942   Вызывает PolygonElements->Get().Remove(PolygonID)
943   Вызывает PolygonToTriangles.RemoveKey(PolygonID)
946 Вызывает TriangleElements->Get().Remove(TriangleID)
949 Если (InOutOrphanedPolygonGroupsPtr && PolygonGroupToTriangles.Find(PolygonGroupID).Num() == 0)
951   Вызывает AddUnique(*InOutOrphanedPolygonGroupsPtr, PolygonGroupID)
```

<a id="sym-1464440"></a>

## FMeshDescription::DeleteTriangle

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 955 · function

```
void FMeshDescription::DeleteTriangle(const FTriangleID TriangleID,TArray<FEdgeID> * InOutOrphanedEdgesPtr,TArray<FVertexInstanceID> * InOutOrphanedVertexInstancesPtr,TArray<FPolygonGroupID> * InOutOrphanedPolygonGroupsPtr)
```

AST · строки 955–958

```
957 Вызывает DeleteTriangle_Internal<TArray>(TriangleID, InOutOrphanedEdgesPtr, InOutOrphanedVertexInstancesPtr, InOutOrphanedPolygonGroupsPtr)
```

<a id="sym-1464441"></a>

## FMeshDescription::DeleteTriangles

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 960 · function

```
void FMeshDescription::DeleteTriangles(const TArray<FTriangleID> & Triangles)
```

AST · строки 960–987

```
962 Объявляет — TSet<FEdgeID> OrphanedEdges;
963 Объявляет — TSet<FVertexInstanceID> OrphanedVertexInstances;
964 Объявляет — TSet<FPolygonGroupID> OrphanedPolygonGroups;
965 Объявляет — TSet<FVertexID> OrphanedVertices;
967 Перебор — for (FTriangleID TriangleID : Triangles)
969   Вызывает DeleteTriangle_Internal<TSet>(TriangleID, &OrphanedEdges, &OrphanedVertexInstances, &OrphanedPolygonGroups)
971 Перебор — for (FPolygonGroupID PolygonGroupID : OrphanedPolygonGroups)
973   Вызывает DeletePolygonGroup(PolygonGroupID)
975 Перебор — for (FVertexInstanceID VertexInstanceID : OrphanedVertexInstances)
977   Вызывает DeleteVertexInstance_Internal<TSet>(VertexInstanceID, &OrphanedVertices)
979 Перебор — for (FEdgeID EdgeID : OrphanedEdges)
981   Вызывает DeleteEdge_Internal<TSet>(EdgeID, &OrphanedVertices)
983 Перебор — for (FVertexID VertexID : OrphanedVertices)
985   Вызывает DeleteVertex(VertexID)
```

<a id="sym-1464442"></a>

## FMeshDescription::CreatePolygon_Internal

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 989 · function

```
void FMeshDescription::CreatePolygon_Internal(const FPolygonID PolygonID,const FPolygonGroupID PolygonGroupID,TArrayView<const FVertexInstanceID> VertexInstanceIDs,TArray<FEdgeID> * OutEdgeIDs)
```

AST · строки 989–1021

```
991 Если (OutEdgeIDs)
993   Вызывает OutEdgeIDs->Empty()
996 Вызывает check(PolygonGroupID != INDEX_NONE)
997 Записывает в PolygonPolygonGroups[PolygonID] значение PolygonGroupID
998 Вызывает PolygonGroupToPolygons.AddReferenceToKey(PolygonGroupID, PolygonID)
1000 Объявляет — const int32 NumVertices = VertexInstanceIDs.Num();
1001 Цикл — for (int32 Index = 0; Index < NumVertices; ++Index)
1003   Объявляет — const FVertexInstanceID ThisVertexInstanceID = VertexInstanceIDs[Index];
1004   Объявляет — const FVertexInstanceID NextVertexInstanceID = VertexInstanceIDs[(Index + 1 == NumVertices) ? 0 : Index + 1];
1005   Объявляет — const FVertexID ThisVertexID = VertexInstanceVertices[ThisVertexInstanceID];
1006   Объявляет — const FVertexID NextVertexID = VertexInstanceVertices[NextVertexInstanceID];
1009   Объявляет — FEdgeID EdgeID = GetVertexPairEdge(ThisVertexID, NextVertexID);
1010   Если (EdgeID == INDEX_NONE)
1012     Записывает в EdgeID значение CreateEdge(ThisVertexID, NextVertexID)
1013     Если (OutEdgeIDs)
1015       Вызывает OutEdgeIDs->Add(EdgeID)
1020 Вызывает CreatePolygonTriangles(PolygonID, VertexInstanceIDs)
```

<a id="sym-1464443"></a>

## FMeshDescription::DeletePolygon_Internal

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1024 · function

```
void FMeshDescription::DeletePolygon_Internal(const FPolygonID PolygonID,TContainer<FEdgeID> * InOutOrphanedEdgesPtr,TContainer<FVertexInstanceID> * InOutOrphanedVertexInstancesPtr,TContainer<FPolygonGroupID> * InOutOrphanedPolygonGroupsPtr)
```

AST · строки 1024–1106

```
1026 Объявляет — const FPolygonGroupID PolygonGroupID = PolygonPolygonGroups[PolygonID];
1029 Объявляет — TArrayView<const FTriangleID> TriangleIDs = PolygonToTriangles.Find<FTriangleID>(PolygonID);
1031 Объявляет — TArray<FEdgeID, TInlineAllocator<8>> InternalEdgesToRemove;
1032 Вызывает InternalEdgesToRemove.Reserve(TriangleIDs.Num() - 1)
1035 Перебор — for (const FTriangleID TriangleID : TriangleIDs)
1037   Объявляет — TArrayView<FVertexInstanceID> TriVertexInstanceIDs = TriangleVertexInstances[TriangleID];
1038   Объявляет — TArrayView<FEdgeID> TriEdgeIDs = TriangleEdges[TriangleID];
1040   Цикл — for (int32 Index = 0; Index < 3; ++Index)
1042     Объявляет — const FEdgeID EdgeID = TriEdgeIDs[Index];
1043     Если (IsEdgeInternal(EdgeID))
1047       Вызывает InternalEdgesToRemove.AddUnique(EdgeID)
1049     Иначе
1051       Вызывает EdgeToTriangles.RemoveReferenceFromKey(EdgeID, TriangleID)
1055       Записывает в TriEdgeIDs[Index] значение INDEX_NONE
1057       Если (InOutOrphanedEdgesPtr && EdgeToTriangles.Find(EdgeID).Num() == 0)
1059         Вызывает AddUnique(*InOutOrphanedEdgesPtr, EdgeID)
1063     Объявляет — const FVertexInstanceID VertexInstanceID = TriVertexInstanceIDs[Index];
1064     Вызывает VertexInstanceToTriangles.RemoveReferenceFromKey(VertexInstanceID, TriangleID)
1068     Записывает в TriVertexInstanceIDs[Index] значение INDEX_NONE
1070     Если (InOutOrphanedVertexInstancesPtr && VertexInstanceToTriangles.Find(VertexInstanceID).Num() == 0)
1072       Вызывает AddUnique(*InOutOrphanedVertexInstancesPtr, VertexInstanceID)
1078 Перебор — for (const FTriangleID TriangleID : TriangleIDs)
1080   Вызывает check(TrianglePolygonGroups[TriangleID] == PolygonGroupID)
1081   Вызывает PolygonGroupToTriangles.RemoveReferenceFromKey(PolygonGroupID, TriangleID)
1082   Вызывает TriangleElements->Get().Remove(TriangleID)
1086 Перебор — for (const FEdgeID EdgeID : InternalEdgesToRemove)
1088   Перебор — for (const FVertexID EdgeVertexID : EdgeVertices[EdgeID])
1090     Вызывает VertexToEdges.RemoveReferenceFromKey(EdgeVertexID, EdgeID)
1093   Вызывает EdgeElements->Get().Remove(EdgeID)
1094   Вызывает EdgeToTriangles.RemoveKey(EdgeID)
1097 Вызывает PolygonGroupToPolygons.RemoveReferenceFromKey(PolygonGroupID, PolygonID)
1099 Вызывает PolygonElements->Get().Remove(PolygonID)
1100 Вызывает PolygonToTriangles.RemoveKey(PolygonID)
1102 Если (InOutOrphanedPolygonGroupsPtr && PolygonGroupToPolygons.Find(PolygonGroupID).Num() == 0)
1104   Вызывает AddUnique(*InOutOrphanedPolygonGroupsPtr, PolygonGroupID)
```

<a id="sym-1464444"></a>

## FMeshDescription::DeletePolygon

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1108 · function

```
void FMeshDescription::DeletePolygon(const FPolygonID PolygonID,TArray<FEdgeID> * InOutOrphanedEdgesPtr,TArray<FVertexInstanceID> * InOutOrphanedVertexInstancesPtr,TArray<FPolygonGroupID> * InOutOrphanedPolygonGroupsPtr)
```

AST · строки 1108–1111

```
1110 Вызывает DeletePolygon_Internal<TArray>(PolygonID, InOutOrphanedEdgesPtr, InOutOrphanedVertexInstancesPtr, InOutOrphanedPolygonGroupsPtr)
```

<a id="sym-1464445"></a>

## FMeshDescription::DeletePolygons

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1113 · function

```
void FMeshDescription::DeletePolygons(const TArray<FPolygonID> & Polygons)
```

AST · строки 1113–1140

```
1115 Объявляет — TSet<FEdgeID> OrphanedEdges;
1116 Объявляет — TSet<FVertexInstanceID> OrphanedVertexInstances;
1117 Объявляет — TSet<FPolygonGroupID> OrphanedPolygonGroups;
1118 Объявляет — TSet<FVertexID> OrphanedVertices;
1120 Перебор — for (FPolygonID PolygonID : Polygons)
1122   Вызывает DeletePolygon_Internal<TSet>(PolygonID, &OrphanedEdges, &OrphanedVertexInstances, &OrphanedPolygonGroups)
1124 Перебор — for (FPolygonGroupID PolygonGroupID : OrphanedPolygonGroups)
1126   Вызывает DeletePolygonGroup(PolygonGroupID)
1128 Перебор — for (FVertexInstanceID VertexInstanceID : OrphanedVertexInstances)
1130   Вызывает DeleteVertexInstance_Internal<TSet>(VertexInstanceID, &OrphanedVertices)
1132 Перебор — for (FEdgeID EdgeID : OrphanedEdges)
1134   Вызывает DeleteEdge_Internal<TSet>(EdgeID, &OrphanedVertices)
1136 Перебор — for (FVertexID VertexID : OrphanedVertices)
1138   Вызывает DeleteVertex(VertexID)
```

<a id="sym-1464446"></a>

## FMeshDescription::IsVertexOrphaned

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1142 · function

```
bool FMeshDescription::IsVertexOrphaned(const FVertexID VertexID) const
```

AST · строки 1142–1155

```
1144 Объявляет — TArrayView<const FVertexInstanceID> VertexInstanceIDs = VertexToVertexInstances.Find<FVertexInstanceID>(VertexID);
1145 Перебор — for (const FVertexInstanceID VertexInstanceID : VertexInstanceIDs)
1147   Объявляет — TArrayView<const FTriangleID> TriangleIDs = VertexInstanceToTriangles.Find<FTriangleID>(VertexInstanceID);
1148   Если (TriangleIDs.Num() > 0)
1150     Возвращает false
1154 Возвращает true
```

<a id="sym-1464447"></a>

## FMeshDescription::GetVertexPairEdge

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1158 · function

```
FEdgeID FMeshDescription::GetVertexPairEdge(const FVertexID VertexID0,const FVertexID VertexID1) const
```

AST · строки 1158–1186

```
1160 Объявляет — TArrayView<const FEdgeID> ConnectedEdgeIDs = VertexToEdges.Find<FEdgeID>(VertexID0);
1161 Перебор — for (const FEdgeID VertexConnectedEdgeID : ConnectedEdgeIDs)
1167   Если (!EdgeElements->Get().IsValid(VertexConnectedEdgeID))
1169     Объявляет — static bool bLoggedOnce = false;
1170     Если (!bLoggedOnce)
1172       Записывает в bLoggedOnce значение true
1173       Вызывает UE_LOGF(LogLoad, Warning, "FMeshDescription::GetVertexPairEdge skipped stale EdgeID %d from VertexToEdges indexer. Further occurrences will be silent.", VertexConnectedEdgeID.GetValue())
1175     Переходит к следующей итерации — continue;
1177   Объявляет — const FVertexID EdgeVertexID0 = EdgeVertices[VertexConnectedEdgeID][0];
1178   Объявляет — const FVertexID EdgeVertexID1 = EdgeVertices[VertexConnectedEdgeID][1];
1179   Если ((EdgeVertexID0 == VertexID0 && EdgeVertexID1 == VertexID1) || (EdgeVertexID0 == VertexID1 && EdgeVertexID1 == VertexID0))
1181     Возвращает VertexConnectedEdgeID
1185 Возвращает INDEX_NONE
```

<a id="sym-1464448"></a>

## FMeshDescription::GetVertexInstancePairEdge

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1189 · function

```
FEdgeID FMeshDescription::GetVertexInstancePairEdge(const FVertexInstanceID VertexInstanceID0,const FVertexInstanceID VertexInstanceID1) const
```

AST · строки 1189–1216

```
1191 Объявляет — const FVertexID VertexID0 = VertexInstanceVertices[VertexInstanceID0];
1192 Объявляет — const FVertexID VertexID1 = VertexInstanceVertices[VertexInstanceID1];
1193 Объявляет — TArrayView<const FEdgeID> ConnectedEdgeIDs = VertexToEdges.Find<FEdgeID>(VertexID0);
1194 Перебор — for (const FEdgeID VertexConnectedEdgeID : ConnectedEdgeIDs)
1197   Если (!EdgeElements->Get().IsValid(VertexConnectedEdgeID))
1199     Объявляет — static bool bLoggedOnce = false;
1200     Если (!bLoggedOnce)
1202       Записывает в bLoggedOnce значение true
1203       Вызывает UE_LOGF(LogLoad, Warning, "FMeshDescription::GetVertexInstancePairEdge skipped stale EdgeID %d from VertexToEdges indexer. Further occurrences will be silent.", VertexConnectedEdgeID.GetValue())
1205     Переходит к следующей итерации — continue;
1207   Объявляет — const FVertexID EdgeVertexID0 = EdgeVertices[VertexConnectedEdgeID][0];
1208   Объявляет — const FVertexID EdgeVertexID1 = EdgeVertices[VertexConnectedEdgeID][1];
1209   Если ((EdgeVertexID0 == VertexID0 && EdgeVertexID1 == VertexID1) || (EdgeVertexID0 == VertexID1 && EdgeVertexID1 == VertexID0))
1211     Возвращает VertexConnectedEdgeID
1215 Возвращает INDEX_NONE
```

<a id="sym-1464449"></a>

## FMeshDescription::SetPolygonVertexInstance

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1219 · function

```
void FMeshDescription::SetPolygonVertexInstance(const FPolygonID PolygonID,const int32 PerimeterIndex,const FVertexInstanceID VertexInstanceID)
```

AST · строки 1219–1251

```
1221 Объявляет — TArrayView<const FTriangleID> Tris = PolygonToTriangles.Find<FTriangleID>(PolygonID);
1222 Если (Tris.Num() == 1)
1224   Вызывает check(PerimeterIndex < 3)
1225   Объявляет — FVertexInstanceID OldVertexInstanceID = TriangleVertexInstances[Tris[0]][PerimeterIndex];
1226   Вызывает check(VertexInstanceVertices[OldVertexInstanceID] == VertexInstanceVertices[VertexInstanceID])
1227   Вызывает VertexInstanceToTriangles.RemoveReferenceFromKey(OldVertexInstanceID, Tris[0])
1228   Записывает в TriangleVertexInstances[Tris[0]][PerimeterIndex] значение VertexInstanceID
1229   Вызывает VertexInstanceToTriangles.AddReferenceToKey(VertexInstanceID, Tris[0])
1231 Иначе
1233   Объявляет — TArray<FVertexInstanceID, TInlineAllocator<8>> PolygonVertexInstances = GetPolygonVertexInstances<TInlineAllocator<8>>(PolygonID);
1234   Вызывает check(PerimeterIndex < PolygonVertexInstances.Num())
1235   Объявляет — FVertexInstanceID OldVertexInstanceID = PolygonVertexInstances[PerimeterIndex];
1236   Вызывает check(VertexInstanceVertices[OldVertexInstanceID] == VertexInstanceVertices[VertexInstanceID])
1238   Перебор — for (const FTriangleID Tri : Tris)
1240     Перебор — for (FVertexInstanceID& VertexInstance : TriangleVertexInstances[Tri])
1242       Если (VertexInstance == OldVertexInstanceID)
1244         Вызывает VertexInstanceToTriangles.RemoveReferenceFromKey(OldVertexInstanceID, Tri)
1245         Записывает в VertexInstance значение VertexInstanceID
1246         Вызывает VertexInstanceToTriangles.AddReferenceToKey(VertexInstanceID, Tri)
```

<a id="sym-1464450"></a>

## FMeshDescription::SetPolygonVertexInstances

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1254 · function

```
void FMeshDescription::SetPolygonVertexInstances(const FPolygonID PolygonID,TArrayView<const FVertexInstanceID> VertexInstanceIDs)
```

AST · строки 1254–1258

```
1256 Вызывает RemovePolygonTriangles(PolygonID)
1257 Вызывает CreatePolygonTriangles(PolygonID, VertexInstanceIDs)
```

<a id="sym-1464451"></a>

## FMeshDescription::ComputePolygonPlane

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1261 · function

```
FPlane FMeshDescription::ComputePolygonPlane(TArrayView<const FVertexInstanceID> PerimeterVertexInstanceIDs) const
```

AST · строки 1261–1294

```
1271 Объявляет — FVector3f Centroid = FVector3f::ZeroVector;
1272 Объявляет — FVector Normal = FVector::ZeroVector;
1275 Цикл — for (int32 VertexNumberI = PerimeterVertexInstanceIDs.Num() - 1, VertexNumberJ = 0; VertexNumberJ < PerimeterVertexInstanceIDs.Num(); VertexNumberI = VertexNumberJ, VertexNumberJ++)
1277   Объявляет — const FVertexID VertexIDI = PerimeterVertexInstanceIDs[VertexNumberI];
1278   Объявляет — const FVector3f PositionI = VertexPositions[VertexInstanceVertices[VertexIDI]];
1280   Объявляет — const FVertexID VertexIDJ = PerimeterVertexInstanceIDs[VertexNumberJ];
1281   Объявляет — const FVector3f PositionJ = VertexPositions[VertexInstanceVertices[VertexIDJ]];
1283   Обновляет Centroid операцией += с PositionJ
1285   Обновляет Normal.X операцией += с (PositionJ.Y - PositionI.Y) * (PositionI.Z + PositionJ.Z)
1286   Обновляет Normal.Y операцией += с (PositionJ.Z - PositionI.Z) * (PositionI.X + PositionJ.X)
1287   Обновляет Normal.Z операцией += с (PositionJ.X - PositionI.X) * (PositionI.Y + PositionJ.Y)
1290 Вызывает Normal.Normalize()
1293 Возвращает FPlane(Normal, FVector::DotProduct(FVector(Centroid), Normal) / (float)PerimeterVertexInstanceIDs.Num())
```

<a id="sym-1464452"></a>

## FMeshDescription::ComputePolygonNormal

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1297 · function

```
FVector FMeshDescription::ComputePolygonNormal(TArrayView<const FVertexInstanceID> PerimeterVertexInstanceIDs) const
```

AST · строки 1297–1305

```
1302 Объявляет — const FPlane PolygonPlane = ComputePolygonPlane(PerimeterVertexInstanceIDs);
1303 Объявляет — const FVector PolygonNormal(PolygonPlane.X, PolygonPlane.Y, PolygonPlane.Z);
1304 Возвращает PolygonNormal
```

<a id="sym-1464453"></a>

## IsTriangleFlipped

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1309 · function

```
bool IsTriangleFlipped(const FVector ReferenceNormal,const FVector VertexPositionA,const FVector VertexPositionB,const FVector VertexPositionC)
```

AST · строки 1309–1315

```
1311 Объявляет — const FVector TriangleNormal = FVector::CrossProduct( VertexPositionC - VertexPositionA, VertexPositionB - VertexPositionA).GetSafeNormal();
1314 Возвращает (FVector::DotProduct(ReferenceNormal, TriangleNormal) <= 0.0f)
```

<a id="sym-1464454"></a>

## VectorsOnSameSide

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1319 · function

```
bool VectorsOnSameSide(const FVector & Vec,const FVector & A,const FVector & B,const float SameSideDotProductEpsilon)
```

AST · строки 1319–1325

```
1321 Объявляет — const FVector CrossA = FVector::CrossProduct(Vec, A);
1322 Объявляет — const FVector CrossB = FVector::CrossProduct(Vec, B);
1323 Объявляет — float DotWithEpsilon = SameSideDotProductEpsilon + FVector::DotProduct(CrossA, CrossB);
1324 Возвращает !(DotWithEpsilon < 0.0f)
```

<a id="sym-1464455"></a>

## PointInTriangle

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1329 · function

```
bool PointInTriangle(const FVector & A,const FVector & B,const FVector & C,const FVector & P,const float InsideTriangleDotProductEpsilon)
```

AST · строки 1329–1336

```
1333 Возвращает (VectorsOnSameSide(B - A, P - A, C - A, InsideTriangleDotProductEpsilon) && VectorsOnSameSide(C - B, P - B, A - B, InsideTriangleDotProductEpsilon) && VectorsOnSameSide(A - C, P - C, B - C, InsideTriangleDotProductEpsilon))
```

<a id="sym-1464456"></a>

## FMeshDescription::FindPolygonPerimeter

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1339 · function

```
void FMeshDescription::FindPolygonPerimeter(const FPolygonID PolygonID,TArrayView<FEdgeID> Edges) const
```

AST · строки 1339–1432

```
1341 Объявляет — TArrayView<const FTriangleID> PolygonTris = PolygonToTriangles.Find<FTriangleID>(PolygonID);
1342 Вызывает check(Edges.Num() == PolygonTris.Num() + 2)
1345 Если (PolygonTris.Num() == 1)
1347   Цикл — for (int I = 0; I < 3; I++)
1349     Записывает в Edges[I] значение TriangleEdges[PolygonTris[0]][I]
1351   Завершает вызов без значения
1358 Объявляет — TArray<FEdgeID, TInlineAllocator<8>> PerimeterEdges;
1359 Объявляет — TArray<int32, TInlineAllocator<8>> TriIndices;
1361 Цикл — for (int32 TriIndex = 0; TriIndex < PolygonTris.Num(); TriIndex++)
1363   Объявляет — FTriangleID PolygonTri = PolygonTris[TriIndex];
1365   Объявляет — TArrayView<const FEdgeID> TriEdges = TriangleEdges[PolygonTri];
1366   Перебор — for (FEdgeID EdgeID : TriEdges)
1368     Объявляет — int32 EdgeIndex = PerimeterEdges.Find(EdgeID);
1369     Если (EdgeIndex != INDEX_NONE)
1372       Вызывает PerimeterEdges.RemoveAtSwap(EdgeIndex, EAllowShrinking::No)
1373       Вызывает TriIndices.RemoveAtSwap(EdgeIndex, EAllowShrinking::No)
1375     Иначе
1377       Вызывает PerimeterEdges.Add(EdgeID)
1378       Вызывает TriIndices.Add(TriIndex)
1382 Вызывает check(PerimeterEdges.Num() == PolygonTris.Num() + 2)
1383 Вызывает check(PerimeterEdges.Num() == TriIndices.Num())
1386 Цикл — for (int32 EdgeIndex = 0; EdgeIndex < PerimeterEdges.Num() - 2; EdgeIndex++)
1388   Объявляет — TArrayView<const FVertexID> EdgeVertexIDs = EdgeVertices[PerimeterEdges[EdgeIndex]];
1389   Цикл — for (int32 NextEdgeIndex = EdgeIndex + 1; NextEdgeIndex < PerimeterEdges.Num(); NextEdgeIndex++)
1391     Объявляет — TArrayView<const FVertexID> NextEdgeVertexIDs = EdgeVertices[PerimeterEdges[NextEdgeIndex]];
1392     Если (EdgeVertexIDs[0] == NextEdgeVertexIDs[0] || EdgeVertexIDs[0] == NextEdgeVertexIDs[1] || EdgeVertexIDs[1] == NextEdgeVertexIDs[0] || EdgeVertexIDs[1] == NextEdgeVertexIDs[1])
1395       Если (NextEdgeIndex > EdgeIndex + 1)
1397         Вызывает Swap(PerimeterEdges[EdgeIndex + 1], PerimeterEdges[NextEdgeIndex])
1398         Вызывает Swap(TriIndices[EdgeIndex + 1], TriIndices[NextEdgeIndex])
1400       Выходит из ближайшего цикла или switch — break;
1404 Вызывает check(EdgeVertices[PerimeterEdges.Last()][0] == EdgeVertices[PerimeterEdges[0]][0] || EdgeVertices[PerimeterEdges.Last()][0] == EdgeVertices[PerimeterEdges[0]][1] || EdgeVertices[PerimeterEdges.Last()][1] == EdgeVertices[PerimeterEdges[0]][0] || EdgeVertices[PerimeterEdges.Last()][1] == EdgeVertices[PerimeterEdges[0]][1])
1408 Объявляет — FEdgeID FirstEdge = PerimeterEdges[0];
1409 Объявляет — FEdgeID SecondEdge = PerimeterEdges[1];
1412 Объявляет — FTriangleID FirstTriangle = PolygonTris[TriIndices[0]];
1413 Объявляет — int32 TriEdgeIndex = TriangleEdges[FirstTriangle].Find(FirstEdge);
1416 Объявляет — FVertexID SecondVertex = TriangleVertices[FirstTriangle][(TriEdgeIndex + 1) % 3];
1419 Если (EdgeVertices[SecondEdge][0] != SecondVertex && EdgeVertices[SecondEdge][1] != SecondVertex)
1421   Цикл — for (int32 I = 0; I < PerimeterEdges.Num() / 2; I++)
1423     Вызывает Swap(PerimeterEdges[I], PerimeterEdges[PerimeterEdges.Num() - 1 - I])
1424     Вызывает Swap(TriIndices[I], TriIndices[PerimeterEdges.Num() - 1 - I])
1428 Цикл — for (int I = 0; I < PerimeterEdges.Num(); I++)
1430   Записывает в Edges[I] значение PerimeterEdges[I]
```

<a id="sym-1464457"></a>

## FMeshDescription::FindPolygonPerimeter

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1435 · function

```
void FMeshDescription::FindPolygonPerimeter(TArrayView<const FTriangleID> Triangles,TArrayView<TTuple<int32,int32>> Result) const
```

AST · строки 1435–1528

```
1438 Вызывает check(Result.Num() == Triangles.Num() + 2)
1441 Если (Triangles.Num() == 1)
1444   Записывает в Result[0] значение MakeTuple(0, 0)
1445   Записывает в Result[1] значение MakeTuple(0, 1)
1446   Записывает в Result[2] значение MakeTuple(0, 2)
1447   Завершает вызов без значения
1454 Объявляет — TArray<FEdgeID, TInlineAllocator<8>> PerimeterEdges;
1455 Объявляет — TArray<TTuple<int32, int32>, TInlineAllocator<8>> Indices;
1457 Цикл — for (int32 TriIndex = 0; TriIndex < Triangles.Num(); TriIndex++)
1459   Объявляет — FTriangleID PolygonTri = Triangles[TriIndex];
1461   Объявляет — TArrayView<const FEdgeID> TriEdges = TriangleEdges[PolygonTri];
1462   Цикл — for (int32 EdgeIndex = 0; EdgeIndex < 3; EdgeIndex++)
1464     Объявляет — FEdgeID EdgeID = TriEdges[EdgeIndex];
1465     Объявляет — int32 PerimeterIndex = PerimeterEdges.Find(EdgeID);
1466     Если (PerimeterIndex != INDEX_NONE)
1469       Вызывает PerimeterEdges.RemoveAtSwap(PerimeterIndex, EAllowShrinking::No)
1470       Вызывает Indices.RemoveAtSwap(PerimeterIndex, EAllowShrinking::No)
1472     Иначе
1474       Вызывает PerimeterEdges.Add(EdgeID)
1475       Вызывает Indices.Add(MakeTuple(TriIndex, EdgeIndex))
1479 Вызывает check(PerimeterEdges.Num() == Triangles.Num() + 2)
1480 Вызывает check(PerimeterEdges.Num() == Indices.Num())
1483 Цикл — for (int32 EdgeIndex = 0; EdgeIndex < PerimeterEdges.Num() - 2; EdgeIndex++)
1485   Объявляет — TArrayView<const FVertexID> EdgeVertexIDs = EdgeVertices[PerimeterEdges[EdgeIndex]];
1486   Цикл — for (int32 NextEdgeIndex = EdgeIndex + 1; NextEdgeIndex < PerimeterEdges.Num(); NextEdgeIndex++)
1488     Объявляет — TArrayView<const FVertexID> NextEdgeVertexIDs = EdgeVertices[PerimeterEdges[NextEdgeIndex]];
1489     Если (EdgeVertexIDs[0] == NextEdgeVertexIDs[0] || EdgeVertexIDs[0] == NextEdgeVertexIDs[1] || EdgeVertexIDs[1] == NextEdgeVertexIDs[0] || EdgeVertexIDs[1] == NextEdgeVertexIDs[1])
1492       Если (NextEdgeIndex > EdgeIndex + 1)
1494         Вызывает Swap(PerimeterEdges[EdgeIndex + 1], PerimeterEdges[NextEdgeIndex])
1495         Вызывает Swap(Indices[EdgeIndex + 1], Indices[NextEdgeIndex])
1497       Выходит из ближайшего цикла или switch — break;
1501 Вызывает check(EdgeVertices[PerimeterEdges.Last()][0] == EdgeVertices[PerimeterEdges[0]][0] || EdgeVertices[PerimeterEdges.Last()][0] == EdgeVertices[PerimeterEdges[0]][1] || EdgeVertices[PerimeterEdges.Last()][1] == EdgeVertices[PerimeterEdges[0]][0] || EdgeVertices[PerimeterEdges.Last()][1] == EdgeVertices[PerimeterEdges[0]][1])
1505 Объявляет — FEdgeID FirstEdge = PerimeterEdges[0];
1506 Объявляет — FEdgeID SecondEdge = PerimeterEdges[1];
1509 Объявляет — FTriangleID FirstTriangle = Triangles[Indices[0].Get<0>()];
1510 Объявляет — int32 TriEdgeIndex = TriangleEdges[FirstTriangle].Find(FirstEdge);
1513 Объявляет — FVertexID SecondVertex = TriangleVertices[FirstTriangle][(TriEdgeIndex + 1) % 3];
1516 Если (EdgeVertices[SecondEdge][0] != SecondVertex && EdgeVertices[SecondEdge][1] != SecondVertex)
1518   Цикл — for (int32 I = 0; I < Indices.Num() / 2; I++)
1520     Вызывает Swap(Indices[I], Indices[PerimeterEdges.Num() - 1 - I])
1524 Цикл — for (int I = 0; I < Indices.Num(); I++)
1526   Записывает в Result[I] значение Indices[I]
```

<a id="sym-1464458"></a>

## FMeshDescription::ComputePolygonTriangulation

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1531 · function

```
void FMeshDescription::ComputePolygonTriangulation(const FPolygonID PolygonID)
```

AST · строки 1531–1552

```
1533 Объявляет — TArrayView<const FTriangleID> TriangleIDs = PolygonToTriangles.Find<FTriangleID>(PolygonID);
1536 Вызывает check(TriangleIDs.Num() > 0)
1539 Если (TriangleIDs.Num() == 1)
1541   Завершает вызов без значения
1545 Объявляет — TArray<FVertexInstanceID, TInlineAllocator<8>> PolygonVertexInstanceIDs = GetPolygonVertexInstances<TInlineAllocator<8>>(PolygonID);
1548 Вызывает RemovePolygonTriangles(PolygonID)
1551 Вызывает CreatePolygonTriangles(PolygonID, PolygonVertexInstanceIDs)
```

<a id="sym-1464459"></a>

## FMeshDescription::RemovePolygonTriangles

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1555 · function

```
void FMeshDescription::RemovePolygonTriangles(const FPolygonID PolygonID)
```

AST · строки 1555–1599

```
1557 Объявляет — TArrayView<const FTriangleID> TriangleIDs = PolygonToTriangles.Find<FTriangleID>(PolygonID);
1558 Объявляет — const FPolygonGroupID PolygonGroupID = PolygonPolygonGroups[PolygonID];
1561 Объявляет — TArray<FEdgeID> InternalEdgesToRemove;
1562 Вызывает InternalEdgesToRemove.Reserve(TriangleIDs.Num() - 1)
1564 Перебор — for (const FTriangleID TriangleID : TriangleIDs)
1566   Объявляет — TArrayView<FVertexInstanceID> TriVertexInstanceIDs = TriangleVertexInstances[TriangleID];
1567   Объявляет — TArrayView<FEdgeID> TriEdgeIDs = TriangleEdges[TriangleID];
1569   Цикл — for (int32 Index = 0; Index < 3; ++Index)
1571     Вызывает VertexInstanceToTriangles.RemoveReferenceFromKey(TriVertexInstanceIDs[Index], TriangleID)
1573     Объявляет — const FEdgeID EdgeID = TriEdgeIDs[Index];
1574     Если (IsEdgeInternal(EdgeID))
1576       Вызывает InternalEdgesToRemove.Add(EdgeID)
1579     Вызывает EdgeToTriangles.RemoveReferenceFromKey(EdgeID, TriangleID)
1582   Вызывает PolygonGroupToTriangles.RemoveReferenceFromKey(PolygonGroupID, TriangleID)
1583   Вызывает TriangleElements->Get().Remove(TriangleID)
1586 Вызывает PolygonToTriangles.RemoveKey(PolygonID)
1589 Перебор — for (const FEdgeID EdgeID : InternalEdgesToRemove)
1591   Перебор — for (const FVertexID EdgeVertexID : EdgeVertices[EdgeID])
1593     Вызывает VertexToEdges.RemoveReferenceFromKey(EdgeVertexID, EdgeID)
1596   Вызывает EdgeElements->Get().Remove(EdgeID)
1597   Вызывает EdgeToTriangles.RemoveKey(EdgeID)
```

<a id="sym-1464460"></a>

## FMeshDescription::SplitPolygon

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1602 · function

```
void FMeshDescription::SplitPolygon(FPolygonID OriginalPolygonID)
```

AST · строки 1602–1624

```
1604 Объявляет — TArrayView<const FTriangleID> TriangleIDs = PolygonToTriangles.Find<FTriangleID>(OriginalPolygonID);
1605 Если (TriangleIDs.Num() == 1)
1607   Завершает вызов без значения
1610 Объявляет — const FPolygonGroupID PolygonGroupID = PolygonPolygonGroups[OriginalPolygonID];
1611 Объявляет — TArray<FTriangleID, TInlineAllocator<64>> TriangleIDsCopy(TriangleIDs);
1613 Цикл — for (int32 TriangleIndex = 1; TriangleIndex < TriangleIDsCopy.Num(); TriangleIndex++)
1615   Объявляет — FPolygonID NewPolygonID = PolygonElements->Get().Add();
1616   Записывает в PolygonPolygonGroups[NewPolygonID] значение PolygonGroupID
1617   Вызывает PolygonGroupToPolygons.AddReferenceToKey(PolygonGroupID, NewPolygonID)
1619   Объявляет — FTriangleID TriangleID = TriangleIDsCopy[TriangleIndex];
1620   Вызывает PolygonToTriangles.RemoveReferenceFromKey(OriginalPolygonID, TriangleID)
1621   Записывает в TrianglePolygons[TriangleID] значение NewPolygonID
1622   Вызывает PolygonToTriangles.AddReferenceToKey(NewPolygonID, TriangleID)
```

<a id="sym-1464461"></a>

## FMeshDescription::CreatePolygonTriangles

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1627 · function

```
void FMeshDescription::CreatePolygonTriangles(const FPolygonID PolygonID,TArrayView<const FVertexInstanceID> VertexInstanceIDs)
```

AST · строки 1627–1820

```
1629 Объявляет — FPolygonGroupID PolygonGroupID = PolygonPolygonGroups[PolygonID];
1632 Если (VertexInstanceIDs.Num() == 3)
1634   Объявляет — const FTriangleID TriangleID = TriangleElements->Get().Add();
1637   Объявляет — TArrayView<FVertexInstanceID> TriVertexInstanceIDs = TriangleVertexInstances[TriangleID];
1638   Записывает в TriVertexInstanceIDs[0] значение VertexInstanceIDs[0]
1639   Записывает в TriVertexInstanceIDs[1] значение VertexInstanceIDs[1]
1640   Записывает в TriVertexInstanceIDs[2] значение VertexInstanceIDs[2]
1643   Записывает в TrianglePolygonGroups[TriangleID] значение PolygonGroupID
1644   Вызывает PolygonGroupToTriangles.AddReferenceToKey(PolygonGroupID, TriangleID)
1647   Записывает в TrianglePolygons[TriangleID] значение PolygonID
1648   Вызывает PolygonToTriangles.AddReferenceToKey(PolygonID, TriangleID)
1650   Объявляет — TArrayView<FVertexID> TriVertexIDs = TriangleVertices[TriangleID];
1651   Объявляет — TArrayView<FEdgeID> TriEdgeIDs = TriangleEdges[TriangleID];
1653   Цикл — for (int32 Index = 0; Index < 3; ++Index)
1655     Объявляет — const FVertexInstanceID VertexInstanceID = TriVertexInstanceIDs[Index];
1656     Объявляет — const FVertexInstanceID NextVertexInstanceID = TriVertexInstanceIDs[(Index == 2) ? 0 : Index + 1];
1658     Объявляет — const FVertexID ThisVertexID = VertexInstanceVertices[VertexInstanceID];
1659     Объявляет — const FVertexID NextVertexID = VertexInstanceVertices[NextVertexInstanceID];
1661     Записывает в TriVertexIDs[Index] значение ThisVertexID
1663     Объявляет — FEdgeID EdgeID = GetVertexPairEdge(ThisVertexID, NextVertexID);
1664     Вызывает check(EdgeID != INDEX_NONE)
1665     Записывает в TriEdgeIDs[Index] значение EdgeID
1667     Вызывает VertexInstanceToTriangles.AddReferenceToKey(VertexInstanceID, TriangleID)
1668     Вызывает EdgeToTriangles.AddReferenceToKey(EdgeID, TriangleID)
1671   Завершает вызов без значения
1681 Объявляет — const FVector PolygonNormal = ComputePolygonNormal(VertexInstanceIDs);
1685 Объявляет — TArray<int32> PrevVertexNumbers;
1686 Объявляет — TArray<int32> NextVertexNumbers;
1687 Объявляет — TArray<FVector3f> PolyVertexPositions;
1688 Объявляет — int32 PolygonVertexCount = VertexInstanceIDs.Num();
1690 Вызывает PrevVertexNumbers.SetNumUninitialized(PolygonVertexCount, EAllowShrinking::No)
1691 Вызывает NextVertexNumbers.SetNumUninitialized(PolygonVertexCount, EAllowShrinking::No)
1692 Вызывает PolyVertexPositions.SetNumUninitialized(PolygonVertexCount, EAllowShrinking::No)
1694 Цикл — for (int32 VertexNumber = 0; VertexNumber < PolygonVertexCount; ++VertexNumber)
1696   Записывает в PrevVertexNumbers[VertexNumber] значение VertexNumber - 1
1697   Записывает в NextVertexNumbers[VertexNumber] значение VertexNumber + 1
1699   Записывает в PolyVertexPositions[VertexNumber] значение VertexPositions[GetVertexInstanceVertex(VertexInstanceIDs[VertexNumber])]
1701 Записывает в PrevVertexNumbers[0] значение PolygonVertexCount - 1
1702 Записывает в NextVertexNumbers[PolygonVertexCount - 1] значение 0
1705 Объявляет — int32 EarVertexNumber = 0;
1706 Объявляет — int32 EarTestCount = 0;
1707 Цикл — for (int32 RemainingVertexCount = PolygonVertexCount; RemainingVertexCount >= 3; )
1709   Объявляет — bool bIsEar = true;
1714   Если (RemainingVertexCount > 3 && EarTestCount < RemainingVertexCount)
1716     Объявляет — const FVector PrevVertexPosition(PolyVertexPositions[PrevVertexNumbers[EarVertexNumber]]);
1717     Объявляет — const FVector EarVertexPosition(PolyVertexPositions[EarVertexNumber]);
1718     Объявляет — const FVector NextVertexPosition(PolyVertexPositions[NextVertexNumbers[EarVertexNumber]]);
1723     Если (!IsTriangleFlipped(PolygonNormal, PrevVertexPosition, EarVertexPosition, NextVertexPosition))
1725       Объявляет — int32 TestVertexNumber = NextVertexNumbers[NextVertexNumbers[EarVertexNumber]];
1727       Тело цикла — do
1731         Объявляет — const FVector TestVertexPosition(PolyVertexPositions[TestVertexNumber]);
1732         Если (PointInTriangle(PrevVertexPosition, EarVertexPosition, NextVertexPosition, TestVertexPosition, SMALL_NUMBER))
1734           Записывает в bIsEar значение false
1735           Выходит из ближайшего цикла или switch — break;
1738         Записывает в TestVertexNumber значение NextVertexNumbers[TestVertexNumber]
1727       Условие продолжения — (TestVertexNumber != PrevVertexNumbers[EarVertexNumber])
1742     Иначе
1744       Записывает в bIsEar значение false
1748   Если (bIsEar)
1754     Объявляет — const FTriangleID TriangleID = TriangleElements->Get().Add();
1757     Объявляет — TArrayView<FVertexInstanceID> TriVertexInstanceIDs = TriangleVertexInstances[TriangleID];
1758     Записывает в TriVertexInstanceIDs[0] значение VertexInstanceIDs[PrevVertexNumbers[EarVertexNumber]]
1759     Записывает в TriVertexInstanceIDs[1] значение VertexInstanceIDs[EarVertexNumber]
1760     Записывает в TriVertexInstanceIDs[2] значение VertexInstanceIDs[NextVertexNumbers[EarVertexNumber]]
1763     Записывает в TrianglePolygonGroups[TriangleID] значение PolygonGroupID
1764     Вызывает PolygonGroupToTriangles.AddReferenceToKey(PolygonGroupID, TriangleID)
1767     Записывает в TrianglePolygons[TriangleID] значение PolygonID
1768     Вызывает PolygonToTriangles.AddReferenceToKey(PolygonID, TriangleID)
1770     Объявляет — TArrayView<FVertexID> TriVertexIDs = TriangleVertices[TriangleID];
1771     Объявляет — TArrayView<FEdgeID> TriEdgeIDs = TriangleEdges[TriangleID];
1773     Цикл — for (int32 Index = 0; Index < 3; ++Index)
1775       Объявляет — const FVertexInstanceID VertexInstanceID = TriVertexInstanceIDs[Index];
1776       Объявляет — const FVertexInstanceID NextVertexInstanceID = TriVertexInstanceIDs[(Index == 2) ? 0 : Index + 1];
1778       Объявляет — const FVertexID ThisVertexID = VertexInstanceVertices[VertexInstanceID];
1779       Объявляет — const FVertexID NextVertexID = VertexInstanceVertices[NextVertexInstanceID];
1781       Записывает в TriVertexIDs[Index] значение ThisVertexID
1783       Объявляет — FEdgeID EdgeID = GetVertexPairEdge(ThisVertexID, NextVertexID);
1784       Если (EdgeID == INDEX_NONE)
1787         Записывает в EdgeID значение CreateEdge(ThisVertexID, NextVertexID)
1789       Записывает в TriEdgeIDs[Index] значение EdgeID
1791       Вызывает VertexInstanceToTriangles.AddReferenceToKey(VertexInstanceID, TriangleID)
1792       Вызывает EdgeToTriangles.AddReferenceToKey(EdgeID, TriangleID)
1799     Записывает в NextVertexNumbers[PrevVertexNumbers[EarVertexNumber]] значение NextVertexNumbers[EarVertexNumber]
1800     Записывает в PrevVertexNumbers[NextVertexNumbers[EarVertexNumber]] значение PrevVertexNumbers[EarVertexNumber]
1801     Операция — --RemainingVertexCount
1805     Записывает в EarVertexNumber значение PrevVertexNumbers[EarVertexNumber]
1807     Записывает в EarTestCount значение 0
1809   Иначе
1813     Записывает в EarVertexNumber значение NextVertexNumbers[EarVertexNumber]
1817     Операция — ++EarTestCount
```

<a id="sym-1464462"></a>

## FMeshDescription::GetBounds

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1823 · function

```
FBoxSphereBounds FMeshDescription::GetBounds() const
```

AST · строки 1823–1852

```
1825 Объявляет — FBoxSphereBounds BoundingBoxAndSphere;
1827 Объявляет — FBox BoundingBox;
1828 Вызывает BoundingBox.Init()
1830 Перебор — for (const FVertexID VertexID : Vertices().GetElementIDs())
1832   Если (!IsVertexOrphaned(VertexID))
1834     Обновляет BoundingBox операцией += с FVector(VertexPositions[VertexID])
1838 Вызывает BoundingBox.GetCenterAndExtents(BoundingBoxAndSphere.Origin, BoundingBoxAndSphere.BoxExtent)
1841 Записывает в BoundingBoxAndSphere.SphereRadius значение 0.0f
1843 Перебор — for (const FVertexID VertexID : Vertices().GetElementIDs())
1845   Если (!IsVertexOrphaned(VertexID))
1847     Записывает в BoundingBoxAndSphere.SphereRadius значение FMath::Max<FVector::FReal>((FVector(VertexPositions[VertexID]) - BoundingBoxAndSphere.Origin).Size(), BoundingBoxAndSphere.SphereRadius)
1851 Возвращает BoundingBoxAndSphere
```

<a id="sym-1464463"></a>

## FMeshDescription::TriangulateMesh

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1854 · function

```
void FMeshDescription::TriangulateMesh()
```

AST · строки 1854–1861

```
1857 Перебор — for( const FPolygonID PolygonID : Polygons().GetElementIDs() )
1859   Вызывает ComputePolygonTriangulation( PolygonID )
```

<a id="sym-1464464"></a>

## FMeshDescription::SetNumUVChannels

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1864 · function

```
void FMeshDescription::SetNumUVChannels(const int32 NumUVChannels)
```

AST · строки 1864–1874

```
1866 Вызывает UVElements->SetNumChannels(NumUVChannels)
1867 Записывает в TriangleUVs значение TriangleElements->Get().GetAttributes().RegisterIndexAttribute<FUVID[3]>(MeshAttribute::Triangle::UVIndex, NumUVChannels)
1870 Цикл — for (int32 Index = 0; Index < NumUVChannels; Index++)
1872   Вызывает UVElements->Get(Index).GetAttributes().RegisterAttribute(MeshAttribute::UV::UVCoordinate, 1, FVector2f::ZeroVector, EMeshAttributeFlags::Lerpable)
```

<a id="sym-1464465"></a>

## FMeshDescription::GetPolygonCornerAngleForVertex

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1917 · function

```
float FMeshDescription::GetPolygonCornerAngleForVertex(const FPolygonID PolygonID,const FVertexID VertexID) const
```

AST · строки 1917–1958

```
1919 Объявляет — TArray<FVertexInstanceID> PolygonVertexInstanceIDs = GetPolygonVertexInstances(PolygonID);
1922 Объявляет — auto GetContourAngle = [this](const TArray<FVertexInstanceID>& VertexInstanceIDs, const int32 ContourIndex) { const int32 NumVertices = VertexInstanceIDs.Num(); const int32 PrevIndex = (ContourIndex + NumVertices - 1) % NumVertices; const int32 NextIndex = (ContourIndex + 1) % NumVertices; const FVertexID PrevVertexID = GetVertexInstanceVertex(VertexInstanceIDs[PrevIndex]); const FVertexID ThisVertexID = GetVertexInstanceVertex(VertexInstanceIDs[ContourIndex]); const FVertexID NextVertexID = GetVertexInstanceVertex(VertexInstanceIDs[NextIndex]); const FVector PrevVertexPosition(VertexPositions[PrevVertexID]); const FVector ThisVertexPosition(VertexPositions[ThisVertexID]); const FVector NextVertexPosition(VertexPositions[NextVertexID]); const FVector Direction1 = (PrevVertexPosition - ThisVertexPosition).GetSafeNormal(); const FVector Direction2 = (NextVertexPosition - ThisVertexPosition).GetSafeNormal(); return FMath::Acos(FVector::DotProduct(Direction1, Direction2)); };
1943 Объявляет — auto IsVertexInstancedFromThisVertex = [this, VertexID](const FVertexInstanceID VertexInstanceID) { return this->GetVertexInstanceVertex(VertexInstanceID) == VertexID; };
1949 Объявляет — int32 ContourIndex = PolygonVertexInstanceIDs.IndexOfByPredicate(IsVertexInstancedFromThisVertex);
1950 Если (ContourIndex != INDEX_NONE)
1953   Возвращает GetContourAngle(PolygonVertexInstanceIDs, ContourIndex)
1957 Возвращает 0.0f
```

<a id="sym-1464466"></a>

## FMeshDescription::GetPolygonCornerAngleForVertex::__anon2bd0e4e40102

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1923 · function

```
FMeshDescription::GetPolygonCornerAngleForVertex::__anon2bd0e4e40102(const TArray<FVertexInstanceID>& VertexInstanceIDs, const int32 ContourIndex)
```

Лямбда AST · строки 1923–1941

```
1922 Захват лямбды — [this]
1924 Объявляет — const int32 NumVertices = VertexInstanceIDs.Num();
1926 Объявляет — const int32 PrevIndex = (ContourIndex + NumVertices - 1) % NumVertices;
1927 Объявляет — const int32 NextIndex = (ContourIndex + 1) % NumVertices;
1929 Объявляет — const FVertexID PrevVertexID = GetVertexInstanceVertex(VertexInstanceIDs[PrevIndex]);
1930 Объявляет — const FVertexID ThisVertexID = GetVertexInstanceVertex(VertexInstanceIDs[ContourIndex]);
1931 Объявляет — const FVertexID NextVertexID = GetVertexInstanceVertex(VertexInstanceIDs[NextIndex]);
1933 Объявляет — const FVector PrevVertexPosition(VertexPositions[PrevVertexID]);
1934 Объявляет — const FVector ThisVertexPosition(VertexPositions[ThisVertexID]);
1935 Объявляет — const FVector NextVertexPosition(VertexPositions[NextVertexID]);
1937 Объявляет — const FVector Direction1 = (PrevVertexPosition - ThisVertexPosition).GetSafeNormal();
1938 Объявляет — const FVector Direction2 = (NextVertexPosition - ThisVertexPosition).GetSafeNormal();
1940 Возвращает FMath::Acos(FVector::DotProduct(Direction1, Direction2))
```

<a id="sym-1464467"></a>

## FMeshDescription::GetPolygonCornerAngleForVertex::__anon2bd0e4e40202

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1944 · function

```
FMeshDescription::GetPolygonCornerAngleForVertex::__anon2bd0e4e40202(const FVertexInstanceID VertexInstanceID)
```

Лямбда AST · строки 1944–1946

```
1943 Захват лямбды — [this, VertexID]
1945 Возвращает this->GetVertexInstanceVertex(VertexInstanceID) == VertexID
```

<a id="sym-1464468"></a>

## FMeshDescription::ComputeBoundingBox

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1960 · function

```
FBox FMeshDescription::ComputeBoundingBox() const
```

AST · строки 1960–1970

```
1962 Объявляет — FBox BoundingBox(ForceInit);
1964 Перебор — for (const FVertexID VertexID : Vertices().GetElementIDs())
1966   Обновляет BoundingBox операцией += с FVector(VertexPositions[VertexID])
1969 Возвращает BoundingBox
```

<a id="sym-1464469"></a>

## FMeshDescription::ReverseTriangleFacing

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1973 · function

```
void FMeshDescription::ReverseTriangleFacing(const FTriangleID TriangleID)
```

AST · строки 1973–1981

```
1975 Объявляет — TArrayView<FVertexInstanceID> TriVertexInstances = TriangleVertexInstances[TriangleID];
1976 Объявляет — TArrayView<FVertexID> TriVertices = TriangleVertices[TriangleID];
1977 Объявляет — TArrayView<FEdgeID> TriEdges = TriangleEdges[TriangleID];
1978 Вызывает Swap(TriVertexInstances[0], TriVertexInstances[1])
1979 Вызывает Swap(TriVertices[0], TriVertices[1])
1980 Вызывает Swap(TriEdges[1], TriEdges[2])
```

<a id="sym-1464470"></a>

## FMeshDescription::ReversePolygonFacing

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1984 · function

```
void FMeshDescription::ReversePolygonFacing(const FPolygonID PolygonID)
```

AST · строки 1984–1995

```
1987 Объявляет — TArray<FVertexInstanceID> Contour = GetPolygonVertexInstances(PolygonID);
1988 Цикл — for (int32 i = 0; i < Contour.Num() / 2; ++i)
1990   Вызывает Swap(Contour[i], Contour[Contour.Num() - i - 1])
1993 Вызывает RemovePolygonTriangles(PolygonID)
1994 Вызывает CreatePolygonTriangles(PolygonID, Contour)
```

<a id="sym-1464471"></a>

## FMeshDescription::ReverseAllPolygonFacing

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 1998 · function

```
void FMeshDescription::ReverseAllPolygonFacing()
```

AST · строки 1998–2005

```
2001 Перебор — for (const FPolygonID PolygonID : Polygons().GetElementIDs())
2003   Вызывает ReversePolygonFacing(PolygonID)
```

<a id="sym-1464472"></a>

## FMeshDescription::RemapPolygonGroups

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 2008 · function

```
void FMeshDescription::RemapPolygonGroups(const TMap<FPolygonGroupID,FPolygonGroupID> & Remap)
```

AST · строки 2008–2058

```
2010 Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupNames = PolygonGroupAttributes().GetAttributesRef<FName>(MeshAttribute_::PolygonGroup::ImportedMaterialSlotName);
2012 Операция — struct FOldPolygonGroupData { FName Name; TArray<FTriangleID> Triangles; TArray<FPolygonID> Polygons; }
2019 Объявляет — TMap<FPolygonGroupID, FOldPolygonGroupData> OldData;
2020 Перебор — for (const FPolygonGroupID PolygonGroupID : PolygonGroups().GetElementIDs())
2022   Если (!Remap.Contains(PolygonGroupID) || PolygonGroupID == Remap[PolygonGroupID])
2025     Переходит к следующей итерации — continue;
2027   Объявляет — FOldPolygonGroupData& PolygonGroupData = OldData.FindOrAdd(PolygonGroupID);
2028   Записывает в PolygonGroupData.Name значение PolygonGroupNames[PolygonGroupID]
2029   Записывает в PolygonGroupData.Triangles значение PolygonGroupToTriangles.Find<FTriangleID>(PolygonGroupID)
2030   Записывает в PolygonGroupData.Polygons значение PolygonGroupToPolygons.Find<FPolygonID>(PolygonGroupID)
2031   Вызывает PolygonGroupElements->Get().Remove(PolygonGroupID)
2032   Вызывает PolygonGroupToPolygons.RemoveKey(PolygonGroupID)
2033   Вызывает PolygonGroupToTriangles.RemoveKey(PolygonGroupID)
2036 Перебор — for (auto Kvp : OldData)
2038   Объявляет — FPolygonGroupID GroupID = Kvp.Key;
2039   Объявляет — FPolygonGroupID ToGroupID = Remap[GroupID];
2040   Если (!PolygonGroups().IsValid(ToGroupID))
2042     Вызывает CreatePolygonGroupWithID(ToGroupID)
2044   Записывает в PolygonGroupNames[ToGroupID] значение Kvp.Value.Name
2046   Перебор — for (const FTriangleID TriangleID : Kvp.Value.Triangles)
2048     Записывает в TrianglePolygonGroups[TriangleID] значение ToGroupID
2049     Вызывает PolygonGroupToTriangles.AddReferenceToKey(ToGroupID, TriangleID)
2052   Перебор — for (const FPolygonID PolygonID : Kvp.Value.Polygons)
2054     Записывает в PolygonPolygonGroups[PolygonID] значение ToGroupID
2055     Вызывает PolygonGroupToPolygons.AddReferenceToKey(ToGroupID, PolygonID)
```

<a id="sym-1464473"></a>

## FMeshDescription::TransferPolygonGroup

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 2060 · function

```
void FMeshDescription::TransferPolygonGroup(FPolygonGroupID SourceID,FPolygonGroupID DestinationID)
```

AST · строки 2060–2086

```
2062 Если (SourceID == DestinationID || !IsPolygonGroupValid(SourceID) || !IsPolygonGroupValid(DestinationID))
2065   Завершает вызов без значения
2067 Объявляет — TArray<FTriangleID> Triangles;
2068 Записывает в Triangles значение PolygonGroupToTriangles.Find<FTriangleID>(SourceID)
2069 Объявляет — TArray<FPolygonID> Polygons;
2070 Записывает в Polygons значение PolygonGroupToPolygons.Find<FPolygonID>(SourceID)
2071 Вызывает PolygonGroupElements->Get().Remove(SourceID)
2072 Вызывает PolygonGroupToPolygons.RemoveKey(SourceID)
2073 Вызывает PolygonGroupToTriangles.RemoveKey(SourceID)
2075 Перебор — for (const FTriangleID TriangleID : Triangles)
2077   Записывает в TrianglePolygonGroups[TriangleID] значение DestinationID
2078   Вызывает PolygonGroupToTriangles.AddReferenceToKey(DestinationID, TriangleID)
2081 Перебор — for (const FPolygonID PolygonID : Polygons)
2083   Записывает в PolygonPolygonGroups[PolygonID] значение DestinationID
2084   Вызывает PolygonGroupToPolygons.AddReferenceToKey(DestinationID, PolygonID)
```

<a id="sym-1464474"></a>

## FMeshDescriptionBulkData::GetMeshDescriptionCustomVersions

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 2092 · function

```
TConstArrayView<FGuid> FMeshDescriptionBulkData::GetMeshDescriptionCustomVersions()
```

AST · строки 2092–2110

```
2096 Объявляет — static struct FVersionAggregator { FVersionAggregator() { for (const TPair<FGuid, int32>& Version: FMeshDescription::GetSerializationFormatVersions()) { Versions.Add(Version.Key); } } TArray<FGuid> Versions; } AggregatedVersions;
2109 Возвращает AggregatedVersions.Versions
```

<a id="sym-1464475"></a>

## FMeshDescriptionBulkData::GetMeshDescriptionCustomVersions::FVersionAggregator::FVersionAggregator

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 2098 · function

```
FMeshDescriptionBulkData::GetMeshDescriptionCustomVersions::FVersionAggregator::FVersionAggregator()
```

AST · строки 2098–2104

```
2100 Перебор — for (const TPair<FGuid, int32>& Version: FMeshDescription::GetSerializationFormatVersions())
2102   Вызывает Versions.Add(Version.Key)
```

<a id="sym-1464476"></a>

## FMeshDescriptionBulkData::Serialize

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 2113 · function

```
void FMeshDescriptionBulkData::Serialize(FArchive & Ar,UObject * Owner)
```

AST · строки 2113–2199

```
2115 Перебор — for (const FGuid& VersionGuid: GetMeshDescriptionCustomVersions())
2117   Вызывает Ar.UsingCustomVersion(VersionGuid)
2121 Если (Ar.ShouldSkipBulkData() || Ar.IsObjectReferenceCollector())
2123   Завершает вызов без значения
2126 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMeshDescriptionBulkData::Serialize)
2128 Если ( Ar.IsTransacting() )
2131   Операция — Ar << UEVersion
2132   Операция — Ar << LicenseeUEVersion
2133   Вызывает CustomVersions.Serialize( Ar )
2134   Операция — Ar << bBulkDataUpdated
2136 Иначе
2138   Если ( Ar.IsSaving() )
2142     Вызывает UpdateMeshDescriptionFormat()
2146 Объявляет — bool bSerializedOldDataTypes = false;
2147 Объявляет — FByteBulkData TempBulkData;
2148 Если (Ar.IsLoading() && Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::VirtualizedBulkDataHaveUniqueGuids)
2150   Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::MeshDescriptionVirtualization)
2153     Вызывает TempBulkData.Serialize(Ar, Owner)
2154     Записывает в bSerializedOldDataTypes значение true
2156   Иначе
2158     Вызывает BulkData.Serialize(Ar, Owner, false /* bAllowRegister */)
2159     Вызывает BulkData.CreateLegacyUniqueIdentifier(Owner)
2162 Иначе
2164   Вызывает BulkData.Serialize(Ar, Owner)
2167 Если ( Ar.IsLoading() && Ar.CustomVer( FEditorObjectVersion::GUID ) < FEditorObjectVersion::MeshDescriptionBulkDataGuid )
2169   Вызывает FPlatformMisc::CreateGuid( Guid )
2171 Иначе
2173   Операция — Ar << Guid
2177 Если ( Ar.IsLoading() && Ar.CustomVer( FEnterpriseObjectVersion::GUID ) < FEnterpriseObjectVersion::MeshDescriptionBulkDataGuidIsHash )
2179   Записывает в bGuidIsHash значение false
2181 Иначе
2183   Операция — Ar << bGuidIsHash
2186 Если (!Ar.IsTransacting() && Ar.IsLoading())
2190   Вызывает BulkData.GetBulkDataVersions(Ar, UEVersion, LicenseeUEVersion, CustomVersions)
2195 Если (bSerializedOldDataTypes)
2197   Вызывает BulkData.CreateFromBulkData(TempBulkData, Guid, Owner)
```

<a id="sym-1464477"></a>

## FMeshDescriptionBulkData::SaveMeshDescription

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 2202 · function

```
void FMeshDescriptionBulkData::SaveMeshDescription(FMeshDescription & MeshDescription)
```

AST · строки 2202–2236

```
2204 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMeshDescriptionBulkData::SaveMeshDescription)
2206 Ветка препроцессора — #if WITH_EDITOR
2207   Объявляет — FRWScopeLock ScopeLock(BulkDataLock, SLT_Write);
2210 Вызывает BulkData.Reset()
2212 Если ( !MeshDescription.IsEmpty() )
2214   Объявляет — const bool bIsPersistent = true;
2215   Объявляет — UE::Serialization::FEditorBulkDataWriter Ar(BulkData, bIsPersistent);
2216   Операция — Ar << MeshDescription
2219   Записывает в UEVersion значение Ar.UEVer()
2220   Записывает в LicenseeUEVersion значение Ar.LicenseeUEVer()
2221   Записывает в CustomVersions значение Ar.GetCustomVersions()
2224 Если (bGuidIsHash)
2226   Вызывает UseHashAsGuid()
2228 Иначе
2230   Вызывает FPlatformMisc::CreateGuid( Guid )
2235 Записывает в bBulkDataUpdated значение true
```

<a id="sym-1464478"></a>

## FMeshDescriptionBulkData::LoadMeshDescription

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 2238 · function

```
void FMeshDescriptionBulkData::LoadMeshDescription(FMeshDescription & MeshDescription)
```

AST · строки 2238–2270

```
2240 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMeshDescriptionBulkData::LoadMeshDescription)
2242 Вызывает MeshDescription.Empty()
2244 Если (BulkData.HasPayloadData())
2246   Ветка препроцессора — #if WITH_EDITOR
2249     Объявляет — FRWScopeLock ScopeLock(BulkDataLock, SLT_Write);
2252   Объявляет — constexpr bool bIsPersistent = true;
2253   Объявляет — UE::Serialization::FEditorBulkDataReader Ar(BulkData, bIsPersistent);
2258   Если (Ar.IsValid())
2262     Вызывает Ar.SetUEVer(UEVersion)
2263     Вызывает Ar.SetLicenseeUEVer(LicenseeUEVersion)
2264     Вызывает Ar.SetCustomVersions(CustomVersions)
2265     Операция — Ar << MeshDescription
2268   Вызывает BulkData.UnloadData()
```

<a id="sym-1464479"></a>

## FMeshDescriptionBulkData::UpdateMeshDescriptionFormat

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 2272 · function

```
void FMeshDescriptionBulkData::UpdateMeshDescriptionFormat()
```

AST · строки 2272–2332

```
2274 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMeshDescriptionBulkData::UpdateMeshDescriptionFormat)
2275 Если (bBulkDataUpdated)
2277   Завершает вызов без значения
2280 Если (!BulkData.HasPayloadData())
2282   Завершает вызов без значения
2285 Ветка препроцессора — #if WITH_EDITOR
2288   Объявляет — FRWScopeLock ScopeLock(BulkDataLock, SLT_Write);
2291 Объявляет — FSharedBuffer OldBytes = BulkData.GetPayload().Get();
2292 Объявляет — FMemoryReaderView Reader(OldBytes.GetView(), true /* bIsPersistent */);
2293 Вызывает BulkData.UnloadData()
2296 Вызывает Reader.SetUEVer(UEVersion)
2297 Вызывает Reader.SetLicenseeUEVer(LicenseeUEVersion)
2298 Вызывает Reader.SetCustomVersions(CustomVersions)
2299 Объявляет — FMeshDescription MeshDescription;
2300 Вызывает MeshDescription.Empty()
2301 Операция — Reader << MeshDescription
2303 Объявляет — FLargeMemoryWriter NewBytes(OldBytes.GetSize(), true /* bIsPersistent */);
2304 Если (!MeshDescription.IsEmpty())
2306   Операция — NewBytes << MeshDescription
2308 Объявляет — uint64 NumBytes = static_cast<uint64>(NewBytes.TotalSize());
2310 Если (NumBytes != OldBytes.GetSize() || 0 != FMemory::Memcmp(OldBytes.GetData(), NewBytes.GetData(), NumBytes))
2314   Вызывает BulkData.UpdatePayload(FSharedBuffer::TakeOwnership(NewBytes.ReleaseOwnership(), NumBytes, FMemory::Free))
2316   Записывает в UEVersion значение NewBytes.UEVer()
2317   Записывает в LicenseeUEVersion значение NewBytes.LicenseeUEVer()
2318   Записывает в CustomVersions значение NewBytes.GetCustomVersions()
2319   Если (bGuidIsHash)
2321     Вызывает UseHashAsGuid()
2323   Иначе
2331 Записывает в bBulkDataUpdated значение true
```

<a id="sym-1464480"></a>

## FMeshDescriptionBulkData::Empty

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 2334 · function

```
void FMeshDescriptionBulkData::Empty()
```

Передаёт управление BulkData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2334–2337

```
2336 Вызывает BulkData.Reset()
```

<a id="sym-1464481"></a>

## FMeshDescriptionBulkData::GetIdStringFromVersionList

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 2339 · function

```
FString FMeshDescriptionBulkData::GetIdStringFromVersionList(TConstArrayView<TPair<FGuid,int32>> InVersionList) const
```

AST · строки 2339–2357

```
2341 Объявляет — UE::DerivedData::FBuildVersionBuilder Builder;
2342 Операция — Builder << const_cast<FGuid&>(Guid)
2343 Операция — Builder << GPackageFileUEVersion
2344 Операция — Builder << GPackageFileLicenseeUEVersion
2345 Перебор — for (const TPair<FGuid, int32>& Version : InVersionList)
2347   Операция — Builder << const_cast<FGuid&>(Version.Key)
2348   Операция — Builder << Version.Value
2351 Объявляет — FString GuidString = Builder.Build().ToString();
2352 Если (bGuidIsHash)
2354   Обновляет GuidString операцией += с TEXT("X")
2356 Возвращает GuidString
```

<a id="sym-1464482"></a>

## FMeshDescriptionBulkData::GetHash

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 2359 · function

```
FGuid FMeshDescriptionBulkData::GetHash() const
```

AST · строки 2359–2367

```
2361 Если (BulkData.HasPayloadData())
2363   Возвращает UE::Serialization::IoHashToGuid(BulkData.GetPayloadId())
2366 Возвращает FGuid()
```

<a id="sym-1464483"></a>

## FMeshDescriptionBulkData::GetSerializationVersionIdString

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 2369 · function

```
FString FMeshDescriptionBulkData::GetSerializationVersionIdString()
```

AST · строки 2369–2381

```
2371 Объявляет — UE::DerivedData::FBuildVersionBuilder Builder;
2372 Операция — Builder << GPackageFileUEVersion
2373 Операция — Builder << GPackageFileLicenseeUEVersion
2374 Перебор — for (const TPair<FGuid, int32>& Version : FMeshDescription::GetSerializationFormatVersions())
2376   Операция — Builder << const_cast<FGuid&>(Version.Key)
2377   Операция — Builder << Version.Value
2380 Возвращает Builder.Build().ToString()
```

<a id="sym-1464484"></a>

## FMeshDescriptionBulkData::GetFrozenVersions

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 2383 · function

```
TConstArrayView<TPair<FGuid,int32>> FMeshDescriptionBulkData::GetFrozenVersions()
```

AST · строки 2383–2394

```
2387 Объявляет — static TPair<FGuid, int32> Versions[] { { FEditorObjectVersion::GUID, FEditorObjectVersion::SkeletalMeshSourceDataSupport16bitOfMaterialNumber }, { FReleaseObjectVersion::GUID, FReleaseObjectVersion::GeometryCollectionCacheRemovesMassToLocal }, { FEnterpriseObjectVersion::GUID, FEnterpriseObjectVersion::AddedParametricSurfaceData }, { FUE5MainStreamObjectVersion::GUID, FUE5MainStreamObjectVersion::RuntimeVirtualTextureMaterialValidation }, };
2393 Возвращает MakeArrayView(Versions)
```

<a id="sym-1464485"></a>

## FMeshDescriptionBulkData::UseHashAsGuid

Source/Runtime/MeshDescription/Private/MeshDescription.cpp, строка 2396 · function

```
void FMeshDescriptionBulkData::UseHashAsGuid()
```

AST · строки 2396–2408

```
2398 Если (BulkData.HasPayloadData())
2400   Записывает в bGuidIsHash значение true
2402   Записывает в Guid значение GetHash()
2404 Иначе
2406   Вызывает Guid.Invalidate()
```

<a id="sym-1464486"></a>

## UMeshDescriptionBase::Serialize

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 11 · function

```
void UMeshDescriptionBase::Serialize(FArchive & Ar)
```

AST · строки 11–24

```
13 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
15 Вызывает Super::Serialize(Ar)
17 Если (!Ar.IsObjectReferenceCollector())
19   Если (!Ar.IsLoading() || Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::SerializeMeshDescriptionBase)
21     Операция — Ar << OwnedMeshDescription
```

<a id="sym-1464487"></a>

## UMeshDescriptionBase::RegisterAttributes

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 26 · function

```
void UMeshDescriptionBase::RegisterAttributes()
```

AST · строки 26–30

```
28 Записывает в RequiredAttributes значение MakeUnique<FMeshAttributes>(GetMeshDescription())
29 Вызывает RequiredAttributes->Register()
```

<a id="sym-1464488"></a>

## UMeshDescriptionBase::Reset

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 32 · function

```
void UMeshDescriptionBase::Reset()
```

AST · строки 32–36

```
34 Записывает в OwnedMeshDescription значение FMeshDescription()
35 Вызывает RegisterAttributes()
```

<a id="sym-1464489"></a>

## UMeshDescriptionBase::Empty

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 38 · function

```
void UMeshDescriptionBase::Empty()
```

AST · строки 38–41

```
40 Вызывает GetMeshDescription().Empty()
```

<a id="sym-1464490"></a>

## UMeshDescriptionBase::IsEmpty

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 43 · function

```
bool UMeshDescriptionBase::IsEmpty() const
```

AST · строки 43–46

```
45 Возвращает GetMeshDescription().IsEmpty()
```

<a id="sym-1464491"></a>

## UMeshDescriptionBase::ReserveNewVertices

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 48 · function

```
void UMeshDescriptionBase::ReserveNewVertices(int32 NumberOfNewVertices)
```

AST · строки 48–51

```
50 Вызывает GetMeshDescription().ReserveNewVertices(NumberOfNewVertices)
```

<a id="sym-1464492"></a>

## UMeshDescriptionBase::CreateVertex

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 53 · function

```
FVertexID UMeshDescriptionBase::CreateVertex()
```

AST · строки 53–56

```
55 Возвращает GetMeshDescription().CreateVertex()
```

<a id="sym-1464493"></a>

## UMeshDescriptionBase::CreateVertexWithID

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 58 · function

```
void UMeshDescriptionBase::CreateVertexWithID(FVertexID VertexID)
```

AST · строки 58–68

```
60 Если (!GetMeshDescription().IsVertexValid(VertexID))
62   Вызывает GetMeshDescription().CreateVertexWithID(VertexID)
64 Иначе
66   Вызывает UE_LOGF(LogMeshDescription, Warning, "CreateVertexWithID: VertexID %d already exists.", VertexID.GetValue())
```

<a id="sym-1464494"></a>

## UMeshDescriptionBase::DeleteVertex

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 70 · function

```
void UMeshDescriptionBase::DeleteVertex(FVertexID VertexID)
```

AST · строки 70–80

```
72 Если (GetMeshDescription().IsVertexValid(VertexID))
74   Вызывает GetMeshDescription().DeleteVertex(VertexID)
76 Иначе
78   Вызывает UE_LOGF(LogMeshDescription, Warning, "DeleteVertex: VertexID %d doesn't exist.", VertexID.GetValue())
```

<a id="sym-1464495"></a>

## UMeshDescriptionBase::IsVertexValid

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 82 · function

```
bool UMeshDescriptionBase::IsVertexValid(FVertexID VertexID) const
```

AST · строки 82–85

```
84 Возвращает GetMeshDescription().IsVertexValid(VertexID)
```

<a id="sym-1464496"></a>

## UMeshDescriptionBase::ReserveNewVertexInstances

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 87 · function

```
void UMeshDescriptionBase::ReserveNewVertexInstances(int32 NumberOfNewVertexInstances)
```

AST · строки 87–90

```
89 Вызывает GetMeshDescription().ReserveNewEdges(NumberOfNewVertexInstances)
```

<a id="sym-1464497"></a>

## UMeshDescriptionBase::CreateVertexInstance

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 92 · function

```
FVertexInstanceID UMeshDescriptionBase::CreateVertexInstance(FVertexID VertexID)
```

AST · строки 92–103

```
94 Если (GetMeshDescription().IsVertexValid(VertexID))
96   Возвращает GetMeshDescription().CreateVertexInstance(VertexID)
98 Иначе
100   Вызывает UE_LOGF(LogMeshDescription, Warning, "CreateVertexInstance: VertexID %d doesn't exist.", VertexID.GetValue())
101   Возвращает INDEX_NONE
```

<a id="sym-1464498"></a>

## UMeshDescriptionBase::CreateVertexInstanceWithID

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 105 · function

```
void UMeshDescriptionBase::CreateVertexInstanceWithID(FVertexInstanceID VertexInstanceID,FVertexID VertexID)
```

AST · строки 105–122

```
107 Если (GetMeshDescription().IsVertexValid(VertexID))
109   Если (!GetMeshDescription().IsVertexInstanceValid(VertexInstanceID))
111     Вызывает GetMeshDescription().CreateVertexInstanceWithID(VertexInstanceID, VertexID)
113   Иначе
115     Вызывает UE_LOGF(LogMeshDescription, Warning, "CreateVertexInstanceWithID: VertexInstanceID %d already exists.", VertexInstanceID.GetValue())
118 Иначе
120   Вызывает UE_LOGF(LogMeshDescription, Warning, "CreateVertexInstanceWithID: VertexID %d doesn't exist.", VertexID.GetValue())
```

<a id="sym-1464499"></a>

## UMeshDescriptionBase::DeleteVertexInstance

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 124 · function

```
void UMeshDescriptionBase::DeleteVertexInstance(FVertexInstanceID VertexInstanceID,TArray<FVertexID> & OrphanedVertices)
```

AST · строки 124–134

```
126 Если (GetMeshDescription().IsVertexInstanceValid(VertexInstanceID))
128   Вызывает GetMeshDescription().DeleteVertexInstance(VertexInstanceID, &OrphanedVertices)
130 Иначе
132   Вызывает UE_LOGF(LogMeshDescription, Warning, "DeleteVertexInstance: VertexInstanceID %d doesn't exist.", VertexInstanceID.GetValue())
```

<a id="sym-1464500"></a>

## UMeshDescriptionBase::IsVertexInstanceValid

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 136 · function

```
bool UMeshDescriptionBase::IsVertexInstanceValid(FVertexInstanceID VertexInstanceID) const
```

AST · строки 136–139

```
138 Возвращает GetMeshDescription().IsVertexInstanceValid(VertexInstanceID)
```

<a id="sym-1464501"></a>

## UMeshDescriptionBase::ReserveNewEdges

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 141 · function

```
void UMeshDescriptionBase::ReserveNewEdges(int32 NumberOfNewEdges)
```

AST · строки 141–144

```
143 Вызывает GetMeshDescription().ReserveNewEdges(NumberOfNewEdges)
```

<a id="sym-1464502"></a>

## UMeshDescriptionBase::CreateEdge

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 146 · function

```
FEdgeID UMeshDescriptionBase::CreateEdge(FVertexID VertexID0,FVertexID VertexID1)
```

AST · строки 146–161

```
148 Если (!GetMeshDescription().IsVertexValid(VertexID0))
150   Вызывает UE_LOGF(LogMeshDescription, Warning, "CreateEdge: VertexID %d doesn't exist.", VertexID0.GetValue())
151   Возвращает INDEX_NONE
154 Если (!GetMeshDescription().IsVertexValid(VertexID1))
156   Вызывает UE_LOGF(LogMeshDescription, Warning, "CreateEdge: VertexID %d doesn't exist.", VertexID1.GetValue())
157   Возвращает INDEX_NONE
160 Возвращает GetMeshDescription().CreateEdge(VertexID0, VertexID1)
```

<a id="sym-1464503"></a>

## UMeshDescriptionBase::CreateEdgeWithID

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 163 · function

```
void UMeshDescriptionBase::CreateEdgeWithID(FEdgeID EdgeID,FVertexID VertexID0,FVertexID VertexID1)
```

AST · строки 163–184

```
165 Если (GetMeshDescription().IsEdgeValid(EdgeID))
167   Вызывает UE_LOGF(LogMeshDescription, Warning, "CreateEdgeWithID: EdgeID %d already exists.", EdgeID.GetValue())
168   Завершает вызов без значения
171 Если (!GetMeshDescription().IsVertexValid(VertexID0))
173   Вызывает UE_LOGF(LogMeshDescription, Warning, "CreateEdgeWithID: VertexID %d doesn't exist.", VertexID0.GetValue())
174   Завершает вызов без значения
177 Если (!GetMeshDescription().IsVertexValid(VertexID1))
179   Вызывает UE_LOGF(LogMeshDescription, Warning, "CreateEdgeWithID: VertexID %d doesn't exist.", VertexID1.GetValue())
180   Завершает вызов без значения
183 Вызывает GetMeshDescription().CreateEdgeWithID(EdgeID, VertexID0, VertexID1)
```

<a id="sym-1464504"></a>

## UMeshDescriptionBase::DeleteEdge

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 186 · function

```
void UMeshDescriptionBase::DeleteEdge(FEdgeID EdgeID,TArray<FVertexID> & OrphanedVertices)
```

AST · строки 186–196

```
188 Если (GetMeshDescription().IsEdgeValid(EdgeID))
190   Вызывает GetMeshDescription().DeleteEdge(EdgeID, &OrphanedVertices)
192 Иначе
194   Вызывает UE_LOGF(LogMeshDescription, Warning, "DeleteEdge: EdgeID %d doesn't exist.", EdgeID.GetValue())
```

<a id="sym-1464505"></a>

## UMeshDescriptionBase::IsEdgeValid

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 198 · function

```
bool UMeshDescriptionBase::IsEdgeValid(FEdgeID EdgeID) const
```

AST · строки 198–201

```
200 Возвращает GetMeshDescription().IsEdgeValid(EdgeID)
```

<a id="sym-1464506"></a>

## UMeshDescriptionBase::ReserveNewTriangles

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 203 · function

```
void UMeshDescriptionBase::ReserveNewTriangles(int32 NumberOfNewTriangles)
```

AST · строки 203–206

```
205 Вызывает GetMeshDescription().ReserveNewTriangles(NumberOfNewTriangles)
```

<a id="sym-1464507"></a>

## UMeshDescriptionBase::CreateTriangle

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 208 · function

```
FTriangleID UMeshDescriptionBase::CreateTriangle(FPolygonGroupID PolygonGroupID,const TArray<FVertexInstanceID> & VertexInstanceIDs,TArray<FEdgeID> & NewEdgeIDs)
```

AST · строки 208–217

```
210 Если (!GetMeshDescription().IsPolygonGroupValid(PolygonGroupID))
212   Вызывает UE_LOGF(LogMeshDescription, Warning, "CreateTriangle: PolygonGroupID %d doesn't exist.", PolygonGroupID.GetValue())
213   Возвращает INDEX_NONE
216 Возвращает GetMeshDescription().CreateTriangle(PolygonGroupID, VertexInstanceIDs, &NewEdgeIDs)
```

<a id="sym-1464508"></a>

## UMeshDescriptionBase::CreateTriangleWithID

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 219 · function

```
void UMeshDescriptionBase::CreateTriangleWithID(FTriangleID TriangleID,FPolygonGroupID PolygonGroupID,const TArray<FVertexInstanceID> & VertexInstanceIDs,TArray<FEdgeID> & NewEdgeIDs)
```

AST · строки 219–234

```
221 Если (GetMeshDescription().IsTriangleValid(TriangleID))
223   Вызывает UE_LOGF(LogMeshDescription, Warning, "CreateTriangleWithID: TriangleID %d already exists.", TriangleID.GetValue())
224   Завершает вызов без значения
227 Если (!GetMeshDescription().IsPolygonGroupValid(PolygonGroupID))
229   Вызывает UE_LOGF(LogMeshDescription, Warning, "CreateTriangleWithID: PolygonGroupID %d doesn't exist.", PolygonGroupID.GetValue())
230   Завершает вызов без значения
233 Вызывает GetMeshDescription().CreateTriangleWithID(TriangleID, PolygonGroupID, VertexInstanceIDs, &NewEdgeIDs)
```

<a id="sym-1464509"></a>

## UMeshDescriptionBase::DeleteTriangle

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 236 · function

```
void UMeshDescriptionBase::DeleteTriangle(FTriangleID TriangleID,TArray<FEdgeID> & OrphanedEdges,TArray<FVertexInstanceID> & OrphanedVertexInstances,TArray<FPolygonGroupID> & OrphanedPolygonGroups)
```

AST · строки 236–245

```
238 Если (!GetMeshDescription().IsTriangleValid(TriangleID))
240   Вызывает UE_LOGF(LogMeshDescription, Warning, "DeleteTriangle: TriangleID %d doesn't exist.", TriangleID.GetValue())
241   Завершает вызов без значения
244 Вызывает GetMeshDescription().DeleteTriangle(TriangleID, &OrphanedEdges, &OrphanedVertexInstances, &OrphanedPolygonGroups)
```

<a id="sym-1464510"></a>

## UMeshDescriptionBase::IsTriangleValid

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 247 · function

```
bool UMeshDescriptionBase::IsTriangleValid(const FTriangleID TriangleID) const
```

AST · строки 247–250

```
249 Возвращает GetMeshDescription().IsTriangleValid(TriangleID)
```

<a id="sym-1464511"></a>

## UMeshDescriptionBase::ReserveNewPolygons

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 252 · function

```
void UMeshDescriptionBase::ReserveNewPolygons(const int32 NumberOfNewPolygons)
```

AST · строки 252–255

```
254 Вызывает GetMeshDescription().ReserveNewPolygons(NumberOfNewPolygons)
```

<a id="sym-1464512"></a>

## UMeshDescriptionBase::CreatePolygon

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 257 · function

```
FPolygonID UMeshDescriptionBase::CreatePolygon(FPolygonGroupID PolygonGroupID,TArray<FVertexInstanceID> & VertexInstanceIDs,TArray<FEdgeID> & NewEdgeIDs)
```

AST · строки 257–266

```
259 Если (!GetMeshDescription().IsPolygonGroupValid(PolygonGroupID))
261   Вызывает UE_LOGF(LogMeshDescription, Warning, "CreatePolygon: PolygonGroupID %d doesn't exist.", PolygonGroupID.GetValue())
262   Возвращает INDEX_NONE
265 Возвращает GetMeshDescription().CreatePolygon(PolygonGroupID, VertexInstanceIDs, &NewEdgeIDs)
```

<a id="sym-1464513"></a>

## UMeshDescriptionBase::CreatePolygonWithID

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 268 · function

```
void UMeshDescriptionBase::CreatePolygonWithID(FPolygonID PolygonID,FPolygonGroupID PolygonGroupID,TArray<FVertexInstanceID> & VertexInstanceIDs,TArray<FEdgeID> & NewEdgeIDs)
```

AST · строки 268–283

```
270 Если (GetMeshDescription().IsPolygonValid(PolygonID))
272   Вызывает UE_LOGF(LogMeshDescription, Warning, "CreatePolygonWithID: PolygonID %d already exists.", PolygonID.GetValue())
273   Завершает вызов без значения
276 Если (!GetMeshDescription().IsPolygonGroupValid(PolygonGroupID))
278   Вызывает UE_LOGF(LogMeshDescription, Warning, "CreatePolygonWithID: PolygonGroupID %d doesn't exist.", PolygonGroupID.GetValue())
279   Завершает вызов без значения
282 Вызывает GetMeshDescription().CreatePolygonWithID(PolygonID, PolygonGroupID, VertexInstanceIDs, &NewEdgeIDs)
```

<a id="sym-1464514"></a>

## UMeshDescriptionBase::DeletePolygon

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 285 · function

```
void UMeshDescriptionBase::DeletePolygon(FPolygonID PolygonID,TArray<FEdgeID> & OrphanedEdges,TArray<FVertexInstanceID> & OrphanedVertexInstances,TArray<FPolygonGroupID> & OrphanedPolygonGroups)
```

AST · строки 285–294

```
287 Если (!GetMeshDescription().IsPolygonValid(PolygonID))
289   Вызывает UE_LOGF(LogMeshDescription, Warning, "DeletePolygon: PolygonID %d doesn't exist.", PolygonID.GetValue())
290   Завершает вызов без значения
293 Вызывает GetMeshDescription().DeletePolygon(PolygonID, &OrphanedEdges, &OrphanedVertexInstances, &OrphanedPolygonGroups)
```

<a id="sym-1464515"></a>

## UMeshDescriptionBase::IsPolygonValid

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 296 · function

```
bool UMeshDescriptionBase::IsPolygonValid(FPolygonID PolygonID) const
```

AST · строки 296–299

```
298 Возвращает GetMeshDescription().IsPolygonValid(PolygonID)
```

<a id="sym-1464516"></a>

## UMeshDescriptionBase::ReserveNewPolygonGroups

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 301 · function

```
void UMeshDescriptionBase::ReserveNewPolygonGroups(int32 NumberOfNewPolygonGroups)
```

AST · строки 301–304

```
303 Вызывает GetMeshDescription().ReserveNewPolygonGroups(NumberOfNewPolygonGroups)
```

<a id="sym-1464517"></a>

## UMeshDescriptionBase::CreatePolygonGroup

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 306 · function

```
FPolygonGroupID UMeshDescriptionBase::CreatePolygonGroup()
```

AST · строки 306–309

```
308 Возвращает GetMeshDescription().CreatePolygonGroup()
```

<a id="sym-1464518"></a>

## UMeshDescriptionBase::CreatePolygonGroupWithID

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 311 · function

```
void UMeshDescriptionBase::CreatePolygonGroupWithID(FPolygonGroupID PolygonGroupID)
```

AST · строки 311–320

```
313 Если (GetMeshDescription().IsPolygonGroupValid(PolygonGroupID))
315   Вызывает UE_LOGF(LogMeshDescription, Warning, "CreatePolygonGroupWithID: PolygonGroupID %d already exists.", PolygonGroupID.GetValue())
316   Завершает вызов без значения
319 Вызывает GetMeshDescription().CreatePolygonGroupWithID(PolygonGroupID)
```

<a id="sym-1464519"></a>

## UMeshDescriptionBase::DeletePolygonGroup

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 322 · function

```
void UMeshDescriptionBase::DeletePolygonGroup(FPolygonGroupID PolygonGroupID)
```

AST · строки 322–331

```
324 Если (!GetMeshDescription().IsPolygonGroupValid(PolygonGroupID))
326   Вызывает UE_LOGF(LogMeshDescription, Warning, "DeletePolygonGroup: FPolygonGroupID %d doesn't exist.", PolygonGroupID.GetValue())
327   Завершает вызов без значения
330 Вызывает GetMeshDescription().DeletePolygonGroup(PolygonGroupID)
```

<a id="sym-1464520"></a>

## UMeshDescriptionBase::IsPolygonGroupValid

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 333 · function

```
bool UMeshDescriptionBase::IsPolygonGroupValid(FPolygonGroupID PolygonGroupID) const
```

AST · строки 333–336

```
335 Возвращает GetMeshDescription().IsPolygonGroupValid(PolygonGroupID)
```

<a id="sym-1464521"></a>

## UMeshDescriptionBase::IsVertexOrphaned

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 342 · function

```
bool UMeshDescriptionBase::IsVertexOrphaned(FVertexID VertexID) const
```

AST · строки 342–351

```
344 Если (!GetMeshDescription().IsVertexValid(VertexID))
346   Вызывает UE_LOGF(LogMeshDescription, Warning, "IsVertexOrphaned: VertexID %d doesn't exist.", VertexID.GetValue())
347   Возвращает false
350 Возвращает GetMeshDescription().IsVertexOrphaned(VertexID)
```

<a id="sym-1464522"></a>

## UMeshDescriptionBase::GetVertexPairEdge

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 353 · function

```
FEdgeID UMeshDescriptionBase::GetVertexPairEdge(FVertexID VertexID0,FVertexID VertexID1) const
```

AST · строки 353–368

```
355 Если (!GetMeshDescription().IsVertexValid(VertexID0))
357   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetVertexPairEdge: VertexID %d doesn't exist.", VertexID0.GetValue())
358   Возвращает INDEX_NONE
361 Если (!GetMeshDescription().IsVertexValid(VertexID1))
363   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetVertexPairEdge: VertexID %d doesn't exist.", VertexID1.GetValue())
364   Возвращает INDEX_NONE
367 Возвращает GetMeshDescription().GetVertexPairEdge(VertexID0, VertexID1)
```

<a id="sym-1464523"></a>

## UMeshDescriptionBase::GetVertexConnectedEdges

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 370 · function

```
void UMeshDescriptionBase::GetVertexConnectedEdges(FVertexID VertexID,TArray<FEdgeID> & OutEdgeIDs) const
```

AST · строки 370–379

```
372 Если (!GetMeshDescription().IsVertexValid(VertexID))
374   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetVertexConnectedEdges: VertexID %d doesn't exist.", VertexID.GetValue())
375   Завершает вызов без значения
378 Записывает в OutEdgeIDs значение GetMeshDescription().GetVertexConnectedEdgeIDs(VertexID)
```

<a id="sym-1464524"></a>

## UMeshDescriptionBase::GetNumVertexConnectedEdges

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 381 · function

```
int32 UMeshDescriptionBase::GetNumVertexConnectedEdges(FVertexID VertexID) const
```

AST · строки 381–390

```
383 Если (!GetMeshDescription().IsVertexValid(VertexID))
385   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetNumVertexConnectedEdges: VertexID %d doesn't exist.", VertexID.GetValue())
386   Возвращает 0
389 Возвращает GetMeshDescription().GetNumVertexConnectedEdges(VertexID)
```

<a id="sym-1464525"></a>

## UMeshDescriptionBase::GetVertexVertexInstances

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 392 · function

```
void UMeshDescriptionBase::GetVertexVertexInstances(FVertexID VertexID,TArray<FVertexInstanceID> & OutVertexInstanceIDs) const
```

AST · строки 392–401

```
394 Если (!GetMeshDescription().IsVertexValid(VertexID))
396   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetVertexVertexInstances: VertexID %d doesn't exist.", VertexID.GetValue())
397   Завершает вызов без значения
400 Записывает в OutVertexInstanceIDs значение GetMeshDescription().GetVertexVertexInstanceIDs(VertexID)
```

<a id="sym-1464526"></a>

## UMeshDescriptionBase::GetNumVertexVertexInstances

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 403 · function

```
int32 UMeshDescriptionBase::GetNumVertexVertexInstances(FVertexID VertexID) const
```

AST · строки 403–412

```
405 Если (!GetMeshDescription().IsVertexValid(VertexID))
407   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetNumVertexVertexInstances: VertexID %d doesn't exist.", VertexID.GetValue())
408   Возвращает 0
411 Возвращает GetMeshDescription().GetNumVertexVertexInstances(VertexID)
```

<a id="sym-1464527"></a>

## UMeshDescriptionBase::GetVertexConnectedTriangles

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 414 · function

```
void UMeshDescriptionBase::GetVertexConnectedTriangles(FVertexID VertexID,TArray<FTriangleID> & OutConnectedTriangleIDs) const
```

AST · строки 414–423

```
416 Если (!GetMeshDescription().IsVertexValid(VertexID))
418   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetVertexConnectedTriangles: VertexID %d doesn't exist.", VertexID.GetValue())
419   Завершает вызов без значения
422 Вызывает GetMeshDescription().GetVertexConnectedTriangles(VertexID, OutConnectedTriangleIDs)
```

<a id="sym-1464528"></a>

## UMeshDescriptionBase::GetNumVertexConnectedTriangles

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 425 · function

```
int32 UMeshDescriptionBase::GetNumVertexConnectedTriangles(FVertexID VertexID) const
```

AST · строки 425–434

```
427 Если (!GetMeshDescription().IsVertexValid(VertexID))
429   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetNumVertexConnectedTriangles: VertexID %d doesn't exist.", VertexID.GetValue())
430   Возвращает 0
433 Возвращает GetMeshDescription().GetNumVertexConnectedTriangles(VertexID)
```

<a id="sym-1464529"></a>

## UMeshDescriptionBase::GetVertexConnectedPolygons

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 436 · function

```
void UMeshDescriptionBase::GetVertexConnectedPolygons(FVertexID VertexID,TArray<FPolygonID> & OutConnectedPolygonIDs) const
```

AST · строки 436–445

```
438 Если (!GetMeshDescription().IsVertexValid(VertexID))
440   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetVertexConnectedPolygons: VertexID %d doesn't exist.", VertexID.GetValue())
441   Завершает вызов без значения
444 Вызывает GetMeshDescription().GetVertexConnectedPolygons(VertexID, OutConnectedPolygonIDs)
```

<a id="sym-1464530"></a>

## UMeshDescriptionBase::GetNumVertexConnectedPolygons

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 447 · function

```
int32 UMeshDescriptionBase::GetNumVertexConnectedPolygons(FVertexID VertexID) const
```

AST · строки 447–456

```
449 Если (!GetMeshDescription().IsVertexValid(VertexID))
451   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetNumVertexConnectedPolygons: VertexID %d doesn't exist.", VertexID.GetValue())
452   Возвращает 0
455 Возвращает GetMeshDescription().GetNumVertexConnectedPolygons(VertexID)
```

<a id="sym-1464531"></a>

## UMeshDescriptionBase::GetVertexAdjacentVertices

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 458 · function

```
void UMeshDescriptionBase::GetVertexAdjacentVertices(FVertexID VertexID,TArray<FVertexID> & OutAdjacentVertexIDs) const
```

AST · строки 458–467

```
460 Если (!GetMeshDescription().IsVertexValid(VertexID))
462   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetVertexAdjacentVertices: VertexID %d doesn't exist.", VertexID.GetValue())
463   Завершает вызов без значения
466 Вызывает GetMeshDescription().GetVertexAdjacentVertices(VertexID, OutAdjacentVertexIDs)
```

<a id="sym-1464532"></a>

## UMeshDescriptionBase::GetVertexPosition

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 469 · function

```
FVector UMeshDescriptionBase::GetVertexPosition(FVertexID VertexID) const
```

AST · строки 469–484

```
471 Если (!GetMeshDescription().IsVertexValid(VertexID))
473   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetVertexAttribute: VertexID %d doesn't exist.", VertexID.GetValue())
474   Возвращает FVector::ZeroVector
477 Если (!GetMeshDescription().VertexAttributes().HasAttribute(MeshAttribute::Vertex::Position))
479   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetVertexAttribute: VertexAttribute Position doesn't exist.")
480   Возвращает FVector::ZeroVector
483 Возвращает FVector(GetMeshDescription().VertexAttributes().GetAttribute<FVector3f>(VertexID, MeshAttribute::Vertex::Position))
```

<a id="sym-1464533"></a>

## UMeshDescriptionBase::SetVertexPosition

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 486 · function

```
void UMeshDescriptionBase::SetVertexPosition(FVertexID VertexID,const FVector & Position)
```

AST · строки 486–501

```
488 Если (!GetMeshDescription().IsVertexValid(VertexID))
490   Вызывает UE_LOGF(LogMeshDescription, Warning, "SetVertexAttribute: VertexID %d doesn't exist.", VertexID.GetValue())
491   Завершает вызов без значения
494 Если (!GetMeshDescription().VertexAttributes().HasAttribute(MeshAttribute::Vertex::Position))
496   Вызывает UE_LOGF(LogMeshDescription, Warning, "SetVertexAttribute: VertexAttribute Position doesn't exist.")
497   Завершает вызов без значения
500 Вызывает GetMeshDescription().VertexAttributes().SetAttribute(VertexID, MeshAttribute::Vertex::Position, 0, FVector3f(Position))
```

<a id="sym-1464534"></a>

## UMeshDescriptionBase::GetVertexInstanceVertex

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 507 · function

```
FVertexID UMeshDescriptionBase::GetVertexInstanceVertex(FVertexInstanceID VertexInstanceID) const
```

AST · строки 507–516

```
509 Если (!GetMeshDescription().IsVertexInstanceValid(VertexInstanceID))
511   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetVertexInstanceVertex: VertexInstanceID %d doesn't exist.", VertexInstanceID.GetValue())
512   Возвращает INDEX_NONE
515 Возвращает GetMeshDescription().GetVertexInstanceVertex(VertexInstanceID)
```

<a id="sym-1464535"></a>

## UMeshDescriptionBase::GetVertexInstancePairEdge

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 518 · function

```
FEdgeID UMeshDescriptionBase::GetVertexInstancePairEdge(FVertexInstanceID VertexInstanceID0,FVertexInstanceID VertexInstanceID1) const
```

AST · строки 518–533

```
520 Если (!GetMeshDescription().IsVertexInstanceValid(VertexInstanceID0))
522   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetVertexInstancePairEdge: VertexInstanceID %d doesn't exist.", VertexInstanceID0.GetValue())
523   Возвращает INDEX_NONE
526 Если (!GetMeshDescription().IsVertexInstanceValid(VertexInstanceID1))
528   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetVertexInstancePairEdge: VertexInstanceID %d doesn't exist.", VertexInstanceID1.GetValue())
529   Возвращает INDEX_NONE
532 Возвращает GetMeshDescription().GetVertexInstancePairEdge(VertexInstanceID0, VertexInstanceID1)
```

<a id="sym-1464536"></a>

## UMeshDescriptionBase::GetVertexInstanceConnectedTriangles

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 535 · function

```
void UMeshDescriptionBase::GetVertexInstanceConnectedTriangles(FVertexInstanceID VertexInstanceID,TArray<FTriangleID> & OutConnectedTriangleIDs) const
```

AST · строки 535–544

```
537 Если (!GetMeshDescription().IsVertexInstanceValid(VertexInstanceID))
539   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetVertexInstanceConnectedTriangles: VertexInstanceID %d doesn't exist.", VertexInstanceID.GetValue())
540   Завершает вызов без значения
543 Записывает в OutConnectedTriangleIDs значение GetMeshDescription().GetVertexInstanceConnectedTriangleIDs(VertexInstanceID)
```

<a id="sym-1464537"></a>

## UMeshDescriptionBase::GetNumVertexInstanceConnectedTriangles

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 546 · function

```
int32 UMeshDescriptionBase::GetNumVertexInstanceConnectedTriangles(FVertexInstanceID VertexInstanceID) const
```

AST · строки 546–555

```
548 Если (!GetMeshDescription().IsVertexInstanceValid(VertexInstanceID))
550   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetNumVertexInstanceConnectedTriangles: VertexInstanceID %d doesn't exist.", VertexInstanceID.GetValue())
551   Возвращает 0
554 Возвращает GetMeshDescription().GetNumVertexInstanceConnectedTriangles(VertexInstanceID)
```

<a id="sym-1464538"></a>

## UMeshDescriptionBase::GetVertexInstanceConnectedPolygons

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 557 · function

```
void UMeshDescriptionBase::GetVertexInstanceConnectedPolygons(FVertexInstanceID VertexInstanceID,TArray<FPolygonID> & OutConnectedPolygonIDs) const
```

AST · строки 557–566

```
559 Если (!GetMeshDescription().IsVertexInstanceValid(VertexInstanceID))
561   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetVertexInstanceConnectedPolygons: VertexInstanceID %d doesn't exist.", VertexInstanceID.GetValue())
562   Завершает вызов без значения
565 Вызывает GetMeshDescription().GetVertexInstanceConnectedPolygons(VertexInstanceID, OutConnectedPolygonIDs)
```

<a id="sym-1464539"></a>

## UMeshDescriptionBase::GetNumVertexInstanceConnectedPolygons

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 568 · function

```
int32 UMeshDescriptionBase::GetNumVertexInstanceConnectedPolygons(FVertexInstanceID VertexInstanceID) const
```

AST · строки 568–577

```
570 Если (!GetMeshDescription().IsVertexInstanceValid(VertexInstanceID))
572   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetNumVertexInstanceConnectedPolygons: VertexInstanceID %d doesn't exist.", VertexInstanceID.GetValue())
573   Возвращает 0
576 Возвращает GetMeshDescription().GetNumVertexInstanceConnectedPolygons(VertexInstanceID)
```

<a id="sym-1464540"></a>

## UMeshDescriptionBase::IsEdgeInternal

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 583 · function

```
bool UMeshDescriptionBase::IsEdgeInternal(FEdgeID EdgeID) const
```

AST · строки 583–592

```
585 Если (!GetMeshDescription().IsEdgeValid(EdgeID))
587   Вызывает UE_LOGF(LogMeshDescription, Warning, "IsEdgeInternal: EdgeID %d doesn't exist.", EdgeID.GetValue())
588   Возвращает false
591 Возвращает GetMeshDescription().IsEdgeInternal(EdgeID)
```

<a id="sym-1464541"></a>

## UMeshDescriptionBase::IsEdgeInternalToPolygon

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 594 · function

```
bool UMeshDescriptionBase::IsEdgeInternalToPolygon(FEdgeID EdgeID,FPolygonID PolygonID) const
```

AST · строки 594–609

```
596 Если (!GetMeshDescription().IsEdgeValid(EdgeID))
598   Вызывает UE_LOGF(LogMeshDescription, Warning, "IsEdgeInternalToPolygon: EdgeID %d doesn't exist.", EdgeID.GetValue())
599   Возвращает false
602 Если (!GetMeshDescription().IsPolygonValid(PolygonID))
604   Вызывает UE_LOGF(LogMeshDescription, Warning, "IsEdgeInternalToPolygon: PolygonID %d doesn't exist.", PolygonID.GetValue())
605   Возвращает false
608 Возвращает GetMeshDescription().IsEdgeInternalToPolygon(EdgeID, PolygonID)
```

<a id="sym-1464542"></a>

## UMeshDescriptionBase::GetEdgeConnectedTriangles

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 611 · function

```
void UMeshDescriptionBase::GetEdgeConnectedTriangles(FEdgeID EdgeID,TArray<FTriangleID> & OutConnectedTriangleIDs) const
```

AST · строки 611–620

```
613 Если (!GetMeshDescription().IsEdgeValid(EdgeID))
615   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetEdgeConnectedTriangles: EdgeID %d doesn't exist.", EdgeID.GetValue())
616   Завершает вызов без значения
619 Записывает в OutConnectedTriangleIDs значение GetMeshDescription().GetEdgeConnectedTriangleIDs(EdgeID)
```

<a id="sym-1464543"></a>

## UMeshDescriptionBase::GetNumEdgeConnectedTriangles

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 622 · function

```
int32 UMeshDescriptionBase::GetNumEdgeConnectedTriangles(FEdgeID EdgeID) const
```

AST · строки 622–631

```
624 Если (!GetMeshDescription().IsEdgeValid(EdgeID))
626   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetNumEdgeConnectedTriangles: EdgeID %d doesn't exist.", EdgeID.GetValue())
627   Возвращает 0
630 Возвращает GetMeshDescription().GetNumEdgeConnectedTriangles(EdgeID)
```

<a id="sym-1464544"></a>

## UMeshDescriptionBase::GetEdgeConnectedPolygons

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 633 · function

```
void UMeshDescriptionBase::GetEdgeConnectedPolygons(FEdgeID EdgeID,TArray<FPolygonID> & OutConnectedPolygonIDs) const
```

AST · строки 633–642

```
635 Если (!GetMeshDescription().IsEdgeValid(EdgeID))
637   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetEdgeConnectedPolygons: EdgeID %d doesn't exist.", EdgeID.GetValue())
638   Завершает вызов без значения
641 Вызывает GetMeshDescription().GetEdgeConnectedPolygons(EdgeID, OutConnectedPolygonIDs)
```

<a id="sym-1464545"></a>

## UMeshDescriptionBase::GetNumEdgeConnectedPolygons

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 644 · function

```
int32 UMeshDescriptionBase::GetNumEdgeConnectedPolygons(FEdgeID EdgeID) const
```

AST · строки 644–653

```
646 Если (!GetMeshDescription().IsEdgeValid(EdgeID))
648   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetNumEdgeConnectedPolygons: EdgeID %d doesn't exist.", EdgeID.GetValue())
649   Возвращает 0
652 Возвращает GetMeshDescription().GetNumEdgeConnectedPolygons(EdgeID)
```

<a id="sym-1464546"></a>

## UMeshDescriptionBase::GetEdgeVertex

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 655 · function

```
FVertexID UMeshDescriptionBase::GetEdgeVertex(FEdgeID EdgeID,int32 VertexNumber) const
```

AST · строки 655–670

```
657 Если (!GetMeshDescription().IsEdgeValid(EdgeID))
659   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetEdgeVertex: EdgeID %d doesn't exist.", EdgeID.GetValue())
660   Возвращает INDEX_NONE
663 Если (VertexNumber != 0 && VertexNumber != 1)
665   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetEdgeVertex: invalid vertex number %d.", VertexNumber)
666   Возвращает INDEX_NONE
669 Возвращает GetMeshDescription().GetEdgeVertex(EdgeID, VertexNumber)
```

<a id="sym-1464547"></a>

## UMeshDescriptionBase::GetEdgeVertices

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 672 · function

```
void UMeshDescriptionBase::GetEdgeVertices(const FEdgeID EdgeID,TArray<FVertexID> & OutVertexIDs) const
```

AST · строки 672–681

```
674 Если (!GetMeshDescription().IsEdgeValid(EdgeID))
676   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetEdgeVertices: EdgeID %d doesn't exist.", EdgeID.GetValue())
677   Завершает вызов без значения
680 Вызывает Algo::Copy(GetMeshDescription().GetEdgeVertices(EdgeID), OutVertexIDs)
```

<a id="sym-1464548"></a>

## UMeshDescriptionBase::GetTrianglePolygon

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 687 · function

```
FPolygonID UMeshDescriptionBase::GetTrianglePolygon(FTriangleID TriangleID) const
```

AST · строки 687–696

```
689 Если (!GetMeshDescription().IsTriangleValid(TriangleID))
691   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetTrianglePolygon: TriangleID %d doesn't exist.", TriangleID.GetValue())
692   Возвращает INDEX_NONE
695 Возвращает GetMeshDescription().GetTrianglePolygon(TriangleID)
```

<a id="sym-1464549"></a>

## UMeshDescriptionBase::GetTrianglePolygonGroup

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 698 · function

```
FPolygonGroupID UMeshDescriptionBase::GetTrianglePolygonGroup(FTriangleID TriangleID) const
```

AST · строки 698–707

```
700 Если (!GetMeshDescription().IsTriangleValid(TriangleID))
702   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetTrianglePolygonGroup: TriangleID %d doesn't exist.", TriangleID.GetValue())
703   Возвращает INDEX_NONE
706 Возвращает GetMeshDescription().GetTrianglePolygonGroup(TriangleID)
```

<a id="sym-1464550"></a>

## UMeshDescriptionBase::IsTrianglePartOfNgon

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 709 · function

```
bool UMeshDescriptionBase::IsTrianglePartOfNgon(FTriangleID TriangleID) const
```

AST · строки 709–718

```
711 Если (!GetMeshDescription().IsTriangleValid(TriangleID))
713   Вызывает UE_LOGF(LogMeshDescription, Warning, "IsTrianglePartOfNgon: TriangleID %d doesn't exist.", TriangleID.GetValue())
714   Возвращает false
717 Возвращает GetMeshDescription().IsTrianglePartOfNgon(TriangleID)
```

<a id="sym-1464551"></a>

## UMeshDescriptionBase::GetTriangleVertexInstances

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 720 · function

```
void UMeshDescriptionBase::GetTriangleVertexInstances(FTriangleID TriangleID,TArray<FVertexInstanceID> & OutVertexInstanceIDs) const
```

AST · строки 720–729

```
722 Если (!GetMeshDescription().IsTriangleValid(TriangleID))
724   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetTriangleVertexInstances: TriangleID %d doesn't exist.", TriangleID.GetValue())
725   Завершает вызов без значения
728 Вызывает Algo::Copy(GetMeshDescription().GetTriangleVertexInstances(TriangleID), OutVertexInstanceIDs)
```

<a id="sym-1464552"></a>

## UMeshDescriptionBase::GetTriangleVertexInstance

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 731 · function

```
FVertexInstanceID UMeshDescriptionBase::GetTriangleVertexInstance(FTriangleID TriangleID,int32 Index) const
```

AST · строки 731–746

```
733 Если (!GetMeshDescription().IsTriangleValid(TriangleID))
735   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetTriangleVertexInstance: TriangleID %d doesn't exist.", TriangleID.GetValue())
736   Возвращает INDEX_NONE
739 Если (Index < 0 || Index > 2)
741   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetTriangleVertexInstance: invalid vertex index %d.", Index)
742   Возвращает INDEX_NONE
745 Возвращает GetMeshDescription().GetTriangleVertexInstance(TriangleID, Index)
```

<a id="sym-1464553"></a>

## UMeshDescriptionBase::GetTriangleVertices

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 748 · function

```
void UMeshDescriptionBase::GetTriangleVertices(FTriangleID TriangleID,TArray<FVertexID> & OutVertexIDs) const
```

AST · строки 748–758

```
750 Если (!GetMeshDescription().IsTriangleValid(TriangleID))
752   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetTriangleVertices: TriangleID %d doesn't exist.", TriangleID.GetValue())
753   Завершает вызов без значения
756 Вызывает OutVertexIDs.SetNumUninitialized(3)
757 Вызывает Algo::Copy(GetMeshDescription().GetTriangleVertices(TriangleID), OutVertexIDs)
```

<a id="sym-1464554"></a>

## UMeshDescriptionBase::GetTriangleEdges

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 760 · function

```
void UMeshDescriptionBase::GetTriangleEdges(FTriangleID TriangleID,TArray<FEdgeID> & OutEdgeIDs) const
```

AST · строки 760–770

```
762 Если (!GetMeshDescription().IsTriangleValid(TriangleID))
764   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetTriangleEdges: TriangleID %d doesn't exist.", TriangleID.GetValue())
765   Завершает вызов без значения
768 Вызывает OutEdgeIDs.SetNumUninitialized(3)
769 Вызывает Algo::Copy(GetMeshDescription().GetTriangleEdges(TriangleID), OutEdgeIDs)
```

<a id="sym-1464555"></a>

## UMeshDescriptionBase::GetTriangleAdjacentTriangles

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 772 · function

```
void UMeshDescriptionBase::GetTriangleAdjacentTriangles(FTriangleID TriangleID,TArray<FTriangleID> & OutTriangleIDs) const
```

AST · строки 772–781

```
774 Если (!GetMeshDescription().IsTriangleValid(TriangleID))
776   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetTriangleAdjacentTriangles: TriangleID %d doesn't exist.", TriangleID.GetValue())
777   Завершает вызов без значения
780 Вызывает GetMeshDescription().GetTriangleAdjacentTriangles(TriangleID, OutTriangleIDs)
```

<a id="sym-1464556"></a>

## UMeshDescriptionBase::GetVertexInstanceForTriangleVertex

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 783 · function

```
FVertexInstanceID UMeshDescriptionBase::GetVertexInstanceForTriangleVertex(FTriangleID TriangleID,FVertexID VertexID) const
```

AST · строки 783–792

```
785 Если (!GetMeshDescription().IsTriangleValid(TriangleID))
787   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetVertexInstanceForTriangleVertex: TriangleID %d doesn't exist.", TriangleID.GetValue())
788   Возвращает INDEX_NONE
791 Возвращает GetMeshDescription().GetVertexInstanceForTriangleVertex(TriangleID, VertexID)
```

<a id="sym-1464557"></a>

## UMeshDescriptionBase::GetPolygonTriangles

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 798 · function

```
void UMeshDescriptionBase::GetPolygonTriangles(FPolygonID PolygonID,TArray<FTriangleID> & OutTriangleIDs) const
```

AST · строки 798–807

```
800 Если (!GetMeshDescription().IsPolygonValid(PolygonID))
802   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetPolygonTriangles: PolygonID %d doesn't exist.", PolygonID.GetValue())
803   Завершает вызов без значения
806 Записывает в OutTriangleIDs значение GetMeshDescription().GetPolygonTriangles(PolygonID)
```

<a id="sym-1464558"></a>

## UMeshDescriptionBase::GetNumPolygonTriangles

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 809 · function

```
int32 UMeshDescriptionBase::GetNumPolygonTriangles(FPolygonID PolygonID) const
```

AST · строки 809–818

```
811 Если (!GetMeshDescription().IsPolygonValid(PolygonID))
813   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetNumPolygonTriangles: PolygonID %d doesn't exist.", PolygonID.GetValue())
814   Возвращает 0
817 Возвращает GetMeshDescription().GetNumPolygonTriangles(PolygonID)
```

<a id="sym-1464559"></a>

## UMeshDescriptionBase::GetPolygonVertexInstances

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 820 · function

```
void UMeshDescriptionBase::GetPolygonVertexInstances(FPolygonID PolygonID,TArray<FVertexInstanceID> & OutVertexInstanceIDs) const
```

AST · строки 820–829

```
822 Если (!GetMeshDescription().IsPolygonValid(PolygonID))
824   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetPolygonVertexInstances: PolygonID %d doesn't exist.", PolygonID.GetValue())
825   Завершает вызов без значения
828 Записывает в OutVertexInstanceIDs значение GetMeshDescription().GetPolygonVertexInstances(PolygonID)
```

<a id="sym-1464560"></a>

## UMeshDescriptionBase::GetNumPolygonVertices

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 831 · function

```
int32 UMeshDescriptionBase::GetNumPolygonVertices(FPolygonID PolygonID) const
```

AST · строки 831–840

```
833 Если (!GetMeshDescription().IsPolygonValid(PolygonID))
835   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetNumPolygonVertices: PolygonID %d doesn't exist.", PolygonID.GetValue())
836   Возвращает 0
839 Возвращает GetMeshDescription().GetNumPolygonVertices(PolygonID)
```

<a id="sym-1464561"></a>

## UMeshDescriptionBase::GetPolygonVertices

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 842 · function

```
void UMeshDescriptionBase::GetPolygonVertices(FPolygonID PolygonID,TArray<FVertexID> & OutVertexIDs) const
```

AST · строки 842–851

```
844 Если (!GetMeshDescription().IsPolygonValid(PolygonID))
846   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetPolygonVertices: PolygonID %d doesn't exist.", PolygonID.GetValue())
847   Завершает вызов без значения
850 Вызывает GetMeshDescription().GetPolygonVertices(PolygonID, OutVertexIDs)
```

<a id="sym-1464562"></a>

## UMeshDescriptionBase::GetPolygonPerimeterEdges

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 853 · function

```
void UMeshDescriptionBase::GetPolygonPerimeterEdges(FPolygonID PolygonID,TArray<FEdgeID> & OutEdgeIDs) const
```

AST · строки 853–862

```
855 Если (!GetMeshDescription().IsPolygonValid(PolygonID))
857   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetPolygonPerimeterEdges: PolygonID %d doesn't exist.", PolygonID.GetValue())
858   Завершает вызов без значения
861 Вызывает GetMeshDescription().GetPolygonPerimeterEdges(PolygonID, OutEdgeIDs)
```

<a id="sym-1464563"></a>

## UMeshDescriptionBase::GetPolygonInternalEdges

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 864 · function

```
void UMeshDescriptionBase::GetPolygonInternalEdges(FPolygonID PolygonID,TArray<FEdgeID> & OutEdgeIDs) const
```

AST · строки 864–873

```
866 Если (!GetMeshDescription().IsPolygonValid(PolygonID))
868   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetPolygonInternalEdges: PolygonID %d doesn't exist.", PolygonID.GetValue())
869   Завершает вызов без значения
872 Вызывает GetMeshDescription().GetPolygonInternalEdges(PolygonID, OutEdgeIDs)
```

<a id="sym-1464564"></a>

## UMeshDescriptionBase::GetNumPolygonInternalEdges

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 875 · function

```
int32 UMeshDescriptionBase::GetNumPolygonInternalEdges(FPolygonID PolygonID) const
```

AST · строки 875–884

```
877 Если (!GetMeshDescription().IsPolygonValid(PolygonID))
879   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetNumPolygonInternalEdges: PolygonID %d doesn't exist.", PolygonID.GetValue())
880   Возвращает 0
883 Возвращает GetMeshDescription().GetNumPolygonInternalEdges(PolygonID)
```

<a id="sym-1464565"></a>

## UMeshDescriptionBase::GetPolygonAdjacentPolygons

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 886 · function

```
void UMeshDescriptionBase::GetPolygonAdjacentPolygons(FPolygonID PolygonID,TArray<FPolygonID> & OutPolygonIDs) const
```

AST · строки 886–895

```
888 Если (!GetMeshDescription().IsPolygonValid(PolygonID))
890   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetPolygonAdjacentPolygons: PolygonID %d doesn't exist.", PolygonID.GetValue())
891   Завершает вызов без значения
894 Вызывает GetMeshDescription().GetPolygonAdjacentPolygons(PolygonID, OutPolygonIDs)
```

<a id="sym-1464566"></a>

## UMeshDescriptionBase::GetPolygonPolygonGroup

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 897 · function

```
FPolygonGroupID UMeshDescriptionBase::GetPolygonPolygonGroup(FPolygonID PolygonID) const
```

AST · строки 897–906

```
899 Если (!GetMeshDescription().IsPolygonValid(PolygonID))
901   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetPolygonPolygonGroup: PolygonID %d doesn't exist.", PolygonID.GetValue())
902   Возвращает INDEX_NONE
905 Возвращает GetMeshDescription().GetPolygonPolygonGroup(PolygonID)
```

<a id="sym-1464567"></a>

## UMeshDescriptionBase::GetVertexInstanceForPolygonVertex

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 908 · function

```
FVertexInstanceID UMeshDescriptionBase::GetVertexInstanceForPolygonVertex(FPolygonID PolygonID,FVertexID VertexID) const
```

AST · строки 908–917

```
910 Если (!GetMeshDescription().IsPolygonValid(PolygonID))
912   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetVertexInstanceForPolygonVertex: PolygonID %d doesn't exist.", PolygonID.GetValue())
913   Возвращает INDEX_NONE
916 Возвращает GetMeshDescription().GetVertexInstanceForPolygonVertex(PolygonID, VertexID)
```

<a id="sym-1464568"></a>

## UMeshDescriptionBase::SetPolygonVertexInstances

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 919 · function

```
void UMeshDescriptionBase::SetPolygonVertexInstances(FPolygonID PolygonID,const TArray<FVertexInstanceID> & VertexInstanceIDs)
```

AST · строки 919–937

```
921 Если (!GetMeshDescription().IsPolygonValid(PolygonID))
923   Вызывает UE_LOGF(LogMeshDescription, Warning, "SetPolygonVertexInstances: PolygonID %d doesn't exist.", PolygonID.GetValue())
924   Завершает вызов без значения
927 Перебор — for (FVertexInstanceID VertexInstanceID : VertexInstanceIDs)
929   Если (!GetMeshDescription().IsVertexInstanceValid(VertexInstanceID))
931     Вызывает UE_LOGF(LogMeshDescription, Warning, "SetPolygonVertexInstances: VertexInstanceID %d doesn't exist.", VertexInstanceID.GetValue())
932     Завершает вызов без значения
936 Вызывает GetMeshDescription().SetPolygonVertexInstances(PolygonID, VertexInstanceIDs)
```

<a id="sym-1464569"></a>

## UMeshDescriptionBase::SetPolygonPolygonGroup

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 939 · function

```
void UMeshDescriptionBase::SetPolygonPolygonGroup(FPolygonID PolygonID,FPolygonGroupID PolygonGroupID)
```

AST · строки 939–954

```
941 Если (!GetMeshDescription().IsPolygonValid(PolygonID))
943   Вызывает UE_LOGF(LogMeshDescription, Warning, "SetPolygonPolygonGroup: PolygonID %d doesn't exist.", PolygonID.GetValue())
944   Завершает вызов без значения
947 Если (!GetMeshDescription().IsPolygonGroupValid(PolygonGroupID))
949   Вызывает UE_LOGF(LogMeshDescription, Warning, "SetPolygonPolygonGroup: PolygonGroupID %d doesn't exist.", PolygonGroupID.GetValue())
950   Завершает вызов без значения
953 Вызывает GetMeshDescription().SetPolygonPolygonGroup(PolygonID, PolygonGroupID)
```

<a id="sym-1464570"></a>

## UMeshDescriptionBase::ReversePolygonFacing

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 956 · function

```
void UMeshDescriptionBase::ReversePolygonFacing(FPolygonID PolygonID)
```

AST · строки 956–965

```
958 Если (!GetMeshDescription().IsPolygonValid(PolygonID))
960   Вызывает UE_LOGF(LogMeshDescription, Warning, "ReversePolygonFacing: PolygonID %d doesn't exist.", PolygonID.GetValue())
961   Завершает вызов без значения
964 Вызывает GetMeshDescription().ReversePolygonFacing(PolygonID)
```

<a id="sym-1464571"></a>

## UMeshDescriptionBase::ComputePolygonTriangulation

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 967 · function

```
void UMeshDescriptionBase::ComputePolygonTriangulation(FPolygonID PolygonID)
```

AST · строки 967–976

```
969 Если (!GetMeshDescription().IsPolygonValid(PolygonID))
971   Вызывает UE_LOGF(LogMeshDescription, Warning, "ComputePolygonTriangulation: PolygonID %d doesn't exist.", PolygonID.GetValue())
972   Завершает вызов без значения
975 Вызывает GetMeshDescription().ComputePolygonTriangulation(PolygonID)
```

<a id="sym-1464572"></a>

## UMeshDescriptionBase::GetPolygonGroupPolygons

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 982 · function

```
void UMeshDescriptionBase::GetPolygonGroupPolygons(FPolygonGroupID PolygonGroupID,TArray<FPolygonID> & OutPolygonIDs) const
```

AST · строки 982–991

```
984 Если (!GetMeshDescription().IsPolygonGroupValid(PolygonGroupID))
986   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetPolygonGroupPolygons: PolygonGroupID %d doesn't exist.", PolygonGroupID.GetValue())
987   Завершает вызов без значения
990 Записывает в OutPolygonIDs значение GetMeshDescription().GetPolygonGroupPolygonIDs(PolygonGroupID)
```

<a id="sym-1464573"></a>

## UMeshDescriptionBase::GetNumPolygonGroupPolygons

Source/Runtime/MeshDescription/Private/MeshDescriptionBase.cpp, строка 993 · function

```
int32 UMeshDescriptionBase::GetNumPolygonGroupPolygons(FPolygonGroupID PolygonGroupID) const
```

AST · строки 993–1002

```
995 Если (!GetMeshDescription().IsPolygonGroupValid(PolygonGroupID))
997   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetNumPolygonGroupPolygons: PolygonGroupID %d doesn't exist.", PolygonGroupID.GetValue())
998   Возвращает 0
1001 Возвращает GetMeshDescription().GetNumPolygonGroupPolygons(PolygonGroupID)
```

<a id="sym-1464574"></a>

## UMeshDescriptionBaseBulkData::UMeshDescriptionBaseBulkData

Source/Runtime/MeshDescription/Private/MeshDescriptionBaseBulkData.cpp, строка 10 · function

```
UMeshDescriptionBaseBulkData::UMeshDescriptionBaseBulkData()
```

AST · строки 10–16

```
12 Ветка препроцессора — #if WITH_EDITORONLY_DATA
13   Записывает в BulkData значение MakePimpl<FMeshDescriptionBulkData>()
14   Записывает в MeshDescription значение nullptr
```

<a id="sym-1464575"></a>

## UMeshDescriptionBaseBulkData::Serialize

Source/Runtime/MeshDescription/Private/MeshDescriptionBaseBulkData.cpp, строка 19 · function

```
void UMeshDescriptionBaseBulkData::Serialize(FArchive & Ar)
```

AST · строки 19–36

```
21 Ветка препроцессора — #if WITH_EDITORONLY_DATA
22   Вызывает Super::Serialize(Ar)
24   Если (!Ar.IsFilterEditorOnly())
26     Вызывает check(BulkData.IsValid())
27     Вызывает BulkData->Serialize(Ar, GetOuter())
30   Если (Ar.IsLoading() && MeshDescription != nullptr)
33     Вызывает CacheMeshDescription()
```

<a id="sym-1464576"></a>

## UMeshDescriptionBaseBulkData::IsEditorOnly

Source/Runtime/MeshDescription/Private/MeshDescriptionBaseBulkData.cpp, строка 39 · function

```
bool UMeshDescriptionBaseBulkData::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–42

```
41 Возвращает true
```

<a id="sym-1464577"></a>

## UMeshDescriptionBaseBulkData::NeedsLoadForClient

Source/Runtime/MeshDescription/Private/MeshDescriptionBaseBulkData.cpp, строка 45 · function

```
bool UMeshDescriptionBaseBulkData::NeedsLoadForClient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–48

```
47 Возвращает false
```

<a id="sym-1464578"></a>

## UMeshDescriptionBaseBulkData::NeedsLoadForServer

Source/Runtime/MeshDescription/Private/MeshDescriptionBaseBulkData.cpp, строка 51 · function

```
bool UMeshDescriptionBaseBulkData::NeedsLoadForServer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–54

```
53 Возвращает false
```

<a id="sym-1464579"></a>

## UMeshDescriptionBaseBulkData::NeedsLoadForEditorGame

Source/Runtime/MeshDescription/Private/MeshDescriptionBaseBulkData.cpp, строка 57 · function

```
bool UMeshDescriptionBaseBulkData::NeedsLoadForEditorGame() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–60

```
59 Возвращает true
```

<a id="sym-1464580"></a>

## UMeshDescriptionBaseBulkData::Empty

Source/Runtime/MeshDescription/Private/MeshDescriptionBaseBulkData.cpp, строка 65 · function

```
void UMeshDescriptionBaseBulkData::Empty()
```

Передаёт управление BulkData->Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает BulkData->Empty()
```

<a id="sym-1464581"></a>

## UMeshDescriptionBaseBulkData::CreateMeshDescription

Source/Runtime/MeshDescription/Private/MeshDescriptionBaseBulkData.cpp, строка 71 · function

```
UMeshDescriptionBase * UMeshDescriptionBaseBulkData::CreateMeshDescription()
```

AST · строки 71–84

```
73 Если (MeshDescription == nullptr)
75   Вызывает check(PreallocatedMeshDescription)
76   Записывает в MeshDescription значение PreallocatedMeshDescription
81 Вызывает MeshDescription->Reset()
83 Возвращает MeshDescription
```

<a id="sym-1464582"></a>

## UMeshDescriptionBaseBulkData::GetMeshDescription

Source/Runtime/MeshDescription/Private/MeshDescriptionBaseBulkData.cpp, строка 87 · function

```
UMeshDescriptionBase * UMeshDescriptionBaseBulkData::GetMeshDescription() const
```

AST · строки 87–90

```
89 Возвращает MeshDescription
```

<a id="sym-1464583"></a>

## UMeshDescriptionBaseBulkData::HasCachedMeshDescription

Source/Runtime/MeshDescription/Private/MeshDescriptionBaseBulkData.cpp, строка 93 · function

```
bool UMeshDescriptionBaseBulkData::HasCachedMeshDescription() const
```

AST · строки 93–96

```
95 Возвращает (MeshDescription != nullptr)
```

<a id="sym-1464584"></a>

## UMeshDescriptionBaseBulkData::CacheMeshDescription

Source/Runtime/MeshDescription/Private/MeshDescriptionBaseBulkData.cpp, строка 99 · function

```
bool UMeshDescriptionBaseBulkData::CacheMeshDescription()
```

AST · строки 99–115

```
101 Вызывает check(MeshDescription)
103 Если (!BulkData->IsEmpty())
105   Объявляет — FMeshDescription NewMeshDescription;
106   Вызывает BulkData->LoadMeshDescription(NewMeshDescription)
107   Вызывает MeshDescription->SetMeshDescription(MoveTemp(NewMeshDescription))
108   Возвращает true
110 Иначе
112   Вызывает RemoveMeshDescription()
113   Возвращает false
```

<a id="sym-1464585"></a>

## UMeshDescriptionBaseBulkData::CommitMeshDescription

Source/Runtime/MeshDescription/Private/MeshDescriptionBaseBulkData.cpp, строка 118 · function

```
void UMeshDescriptionBaseBulkData::CommitMeshDescription(bool bUseHashAsGuid)
```

AST · строки 118–132

```
120 Если (MeshDescription != nullptr)
122   Вызывает BulkData->SaveMeshDescription(MeshDescription->GetMeshDescription())
123   Если (bUseHashAsGuid)
125     Вызывает BulkData->UseHashAsGuid()
128 Иначе
130   Вызывает BulkData->Empty()
```

<a id="sym-1464586"></a>

## UMeshDescriptionBaseBulkData::RemoveMeshDescription

Source/Runtime/MeshDescription/Private/MeshDescriptionBaseBulkData.cpp, строка 135 · function

```
void UMeshDescriptionBaseBulkData::RemoveMeshDescription()
```

AST · строки 135–142

```
137 Если (MeshDescription != nullptr)
139   Вызывает MeshDescription->Reset()
140   Записывает в MeshDescription значение nullptr
```

<a id="sym-1464587"></a>

## UMeshDescriptionBaseBulkData::IsBulkDataValid

Source/Runtime/MeshDescription/Private/MeshDescriptionBaseBulkData.cpp, строка 145 · function

```
bool UMeshDescriptionBaseBulkData::IsBulkDataValid() const
```

AST · строки 145–148

```
147 Возвращает !BulkData->IsEmpty()
```

<a id="sym-1464588"></a>

## UMeshDescriptionBaseBulkData::GetBulkData

Source/Runtime/MeshDescription/Private/MeshDescriptionBaseBulkData.cpp, строка 151 · function

```
const FMeshDescriptionBulkData & UMeshDescriptionBaseBulkData::GetBulkData() const
```

Границы Ctags · строки 151–154

```
153 Возвращает *BulkData
```

<a id="sym-1464589"></a>

## UMeshDescriptionBaseBulkData::GetBulkData

Source/Runtime/MeshDescription/Private/MeshDescriptionBaseBulkData.cpp, строка 157 · function

```
FMeshDescriptionBulkData & UMeshDescriptionBaseBulkData::GetBulkData()
```

Границы Ctags · строки 157–160

```
159 Возвращает *BulkData
```

<a id="sym-1464590"></a>

## FMeshDescriptionModule::FMeshDescriptionModule

Source/Runtime/MeshDescription/Private/MeshDescriptionModule.cpp, строка 10 · function

```
FMeshDescriptionModule::FMeshDescriptionModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-1464591"></a>

## FMeshDescriptionModule::StartupModule

Source/Runtime/MeshDescription/Private/MeshDescriptionModule.cpp, строка 14 · function

```
void FMeshDescriptionModule::StartupModule()
```

AST · строки 14–17

```
15 Пустое тело функции.
```

<a id="sym-1464592"></a>

## FMeshDescriptionModule::ShutdownModule

Source/Runtime/MeshDescription/Private/MeshDescriptionModule.cpp, строка 19 · function

```
void FMeshDescriptionModule::ShutdownModule()
```

AST · строки 19–22

```
20 Пустое тело функции.
```

<a id="sym-1464593"></a>

## IMPLEMENT_MODULE

Source/Runtime/MeshDescription/Private/MeshDescriptionModule.cpp, строка 28 · prototype

```
IMPLEMENT_MODULE(FMeshDescriptionModule,MeshDescription)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1464594"></a>

## FMeshElementContainer::Compact

Source/Runtime/MeshDescription/Private/MeshElementContainer.cpp, строка 7 · function

```
void FMeshElementContainer::Compact(TSparseArray<int32> & OutIndexRemap)
```

AST · строки 7–23

```
9 Объявляет — const int32 NumElements = BitArray.Num() - NumHoles;
10 Вызывает OutIndexRemap.Empty(BitArray.Num())
12 Объявляет — int32 NewIndex = 0;
13 Цикл — for (TConstSetBitIterator<> It(BitArray); It; ++It)
15   Вызывает OutIndexRemap.Insert(It.GetIndex(), NewIndex)
16   Операция — NewIndex++
19 Записывает в BitArray значение TBitArray<>(true, NumElements)
20 Записывает в NumHoles значение 0
22 Вызывает Attributes.Remap(OutIndexRemap)
```

<a id="sym-1464595"></a>

## FMeshElementContainer::Remap

Source/Runtime/MeshDescription/Private/MeshElementContainer.cpp, строка 26 · function

```
void FMeshElementContainer::Remap(const TSparseArray<int32> & IndexRemap)
```

AST · строки 26–44

```
28 Вызывает check(IndexRemap.Num() == BitArray.Num() - NumHoles)
29 Объявляет — const int32 MaxNewIndex = *Algo::MaxElement(IndexRemap);
31 Объявляет — TBitArray<> NewBitArray(false, MaxNewIndex + 1);
32 Цикл — for (TConstSetBitIterator<> It(BitArray); It; ++It)
34   Объявляет — const int32 OldIndex = It.GetIndex();
35   Объявляет — const int32 NewIndex = IndexRemap[OldIndex];
36   Вызывает check(!NewBitArray[NewIndex])
37   Записывает в NewBitArray[NewIndex] значение true
40 Записывает в BitArray значение MoveTemp(NewBitArray)
41 Записывает в NumHoles значение BitArray.Num() - IndexRemap.Num()
43 Вызывает Attributes.Remap(IndexRemap)
```

<a id="sym-1464596"></a>

## FMeshElementIndexer::FMeshElementIndexer

Source/Runtime/MeshDescription/Private/MeshElementIndexer.cpp, строка 8 · function

```
FMeshElementIndexer::FMeshElementIndexer(const FMeshElementChannels * InKey,const FMeshElementChannels * Referencer,FName AttributeName,int32 ReferencerChannelIndex)
```

Передаёт управление Set с аргументами InKey, Referencer, AttributeName, ReferencerChannelIndex. Сам вызов записан как отдельная инструкция.

AST · строки 8–11

```
10 Вызывает Set(InKey, Referencer, AttributeName, ReferencerChannelIndex)
```

<a id="sym-1464597"></a>

## FMeshElementIndexer::Set

Source/Runtime/MeshDescription/Private/MeshElementIndexer.cpp, строка 14 · function

```
void FMeshElementIndexer::Set(const FMeshElementChannels * InKey,const FMeshElementChannels * Referencer,FName AttributeName,int32 ReferencerChannelIndex)
```

AST · строки 14–31

```
17 Вызывает PerChannelIndices.Reset()
18 Записывает в bSuspended значение false
22 Записывает в ReferencedElementType значение InKey
25 Вызывает check(ReferencerChannelIndex >= 0 && ReferencerChannelIndex < Referencer->GetNumChannels())
26 Объявляет — const FMeshElementContainer& Container = Referencer->Get(ReferencerChannelIndex);
27 Записывает в ReferencingAttributeRef значение Container.GetAttributes().GetAttributesRef<TArrayView<int32>>(AttributeName)
29 Вызывает UpdatePerChannelIndices()
30 Записывает в bEverythingStale значение true
```

<a id="sym-1464598"></a>

## FMeshElementIndexer::Reset

Source/Runtime/MeshDescription/Private/MeshElementIndexer.cpp, строка 34 · function

```
void FMeshElementIndexer::Reset()
```

AST · строки 34–47

```
36 Вызывает PerChannelIndices.Reset()
37 Записывает в bSuspended значение false
40 Если (ReferencedElementType == nullptr || !ReferencingAttributeRef.IsValid())
42   Завершает вызов без значения
45 Вызывает UpdatePerChannelIndices()
46 Записывает в bEverythingStale значение true
```

<a id="sym-1464599"></a>

## FMeshElementIndexer::ForceRebuild

Source/Runtime/MeshDescription/Private/MeshElementIndexer.cpp, строка 50 · function

```
void FMeshElementIndexer::ForceRebuild()
```

AST · строки 50–55

```
52 Записывает в bEverythingStale значение true
53 Записывает в bSuspended значение false
54 Вызывает Build()
```

<a id="sym-1464600"></a>

## FMeshElementIndexer::RemoveKey

Source/Runtime/MeshDescription/Private/MeshElementIndexer.cpp, строка 58 · function

```
void FMeshElementIndexer::RemoveKey(int32 KeyIndex,int32 KeyChannelIndex)
```

AST · строки 58–82

```
60 Если (bSuspended || bEverythingStale)
62   Завершает вызов без значения
65 Если (KeyChannelIndex >= PerChannelIndices.Num())
67   Вызывает PerChannelIndices.SetNum(KeyChannelIndex + 1)
70 Вызывает check(KeyIndex != INDEX_NONE)
71 Объявляет — int32 Chunk = GetChunkForKey(KeyIndex);
72 Объявляет — int32 ChunkElement = GetChunkElementForKey(KeyIndex);
74 Если (Chunk < PerChannelIndices[KeyChannelIndex].Chunks.Num())
76   Записывает в PerChannelIndices[KeyChannelIndex].Chunks[Chunk].Count[ChunkElement] значение 0
78 Иначе
80   Вызывает check(PerChannelIndices[KeyChannelIndex].StaleKeyIndices.Contains(KeyIndex))
```

<a id="sym-1464601"></a>

## FMeshElementIndexer::RemoveReferenceFromKey

Source/Runtime/MeshDescription/Private/MeshElementIndexer.cpp, строка 85 · function

```
void FMeshElementIndexer::RemoveReferenceFromKey(int32 KeyIndex,int32 ReferenceIndex,int32 KeyChannelIndex)
```

AST · строки 85–116

```
87 Если (bSuspended || bEverythingStale)
89   Завершает вызов без значения
92 Если (KeyChannelIndex >= PerChannelIndices.Num())
94   Вызывает PerChannelIndices.SetNum(KeyChannelIndex + 1)
97 Вызывает check(KeyIndex != INDEX_NONE)
98 Вызывает check(ReferenceIndex != INDEX_NONE)
99 Объявляет — int32 Chunk = GetChunkForKey(KeyIndex);
100 Объявляет — int32 ChunkElement = GetChunkElementForKey(KeyIndex);
105 Если (Chunk < PerChannelIndices[KeyChannelIndex].Chunks.Num())
107   Если (!PerChannelIndices[KeyChannelIndex].Chunks[Chunk].Remove(ChunkElement, ReferenceIndex))
109     Вызывает check(PerChannelIndices[KeyChannelIndex].StaleKeyIndices.Contains(KeyIndex))
112 Иначе
114   Вызывает check(PerChannelIndices[KeyChannelIndex].StaleKeyIndices.Contains(KeyIndex))
```

<a id="sym-1464602"></a>

## FMeshElementIndexer::AddReferenceToKey

Source/Runtime/MeshDescription/Private/MeshElementIndexer.cpp, строка 119 · function

```
void FMeshElementIndexer::AddReferenceToKey(int32 KeyIndex,int32 ReferenceIndex,int32 KeyChannelIndex)
```

AST · строки 119–165

```
121 Если (bSuspended || bEverythingStale)
123   Завершает вызов без значения
126 Если (KeyChannelIndex >= PerChannelIndices.Num())
128   Вызывает PerChannelIndices.SetNum(KeyChannelIndex + 1)
131 Вызывает check(KeyIndex != INDEX_NONE)
132 Вызывает check(ReferenceIndex != INDEX_NONE)
135 Если (ChunkBits == 0)
137   Вызывает AddUnchunked(KeyIndex, ReferenceIndex, KeyChannelIndex)
138   Завершает вызов без значения
141 Объявляет — int32 Chunk = GetChunkForKey(KeyIndex);
143 Объявляет — bool bChunkAdded = false;
146 Если (Chunk < PerChannelIndices[KeyChannelIndex].Chunks.Num())
148   Объявляет — int32 ChunkElement = GetChunkElementForKey(KeyIndex);
151   Записывает в bChunkAdded значение PerChannelIndices[KeyChannelIndex].Chunks[Chunk].Contains(ChunkElement, ReferenceIndex)
153   Если (!bChunkAdded)
155     Записывает в bChunkAdded значение PerChannelIndices[KeyChannelIndex].Chunks[Chunk].Add(ChunkElement, ReferenceIndex)
160 Если (!bChunkAdded)
162   Вызывает PerChannelIndices[KeyChannelIndex].StaleKeyIndices.Add(KeyIndex)
163   Вызывает PerChannelIndices[KeyChannelIndex].StaleReferencerIndices.Add(ReferenceIndex)
```

<a id="sym-1464603"></a>

## FMeshElementIndexer::ConditionalBuild

Source/Runtime/MeshDescription/Private/MeshElementIndexer.cpp, строка 168 · function

```
void FMeshElementIndexer::ConditionalBuild(int32 KeyIndex,int32 KeyChannelIndex)
```

AST · строки 168–180

```
171 Если (KeyChannelIndex >= PerChannelIndices.Num() || bEverythingStale)
173   Вызывает Build()
176 Иначе
176   Если (PerChannelIndices[KeyChannelIndex].StaleKeyIndices.Contains(KeyIndex))
178     Вызывает BuildIndex(KeyChannelIndex)
```

<a id="sym-1464604"></a>

## FMeshElementIndexer::UpdatePerChannelIndices

Source/Runtime/MeshDescription/Private/MeshElementIndexer.cpp, строка 183 · function

```
void FMeshElementIndexer::UpdatePerChannelIndices()
```

AST · строки 183–205

```
199 Объявляет — int32 NumReferencingAttributeIndices = ReferencingAttributeRef.GetNumChannels();
200 Объявляет — int32 NumElementTypeIndices = ReferencedElementType->GetNumChannels();
201 Объявляет — int32 NumIndicesToUse = FMath::Min(NumReferencingAttributeIndices, NumElementTypeIndices);
204 Вызывает PerChannelIndices.SetNum(NumIndicesToUse)
```

<a id="sym-1464605"></a>

## FMeshElementIndexer::Build

Source/Runtime/MeshDescription/Private/MeshElementIndexer.cpp, строка 208 · function

```
void FMeshElementIndexer::Build()
```

AST · строки 208–235

```
210 Вызывает check(!bSuspended)
213 Если (ReferencedElementType == nullptr || !ReferencingAttributeRef.IsValid())
215   Вызывает PerChannelIndices.Reset()
216   Завершает вызов без значения
219 Вызывает UpdatePerChannelIndices()
221 Цикл — for (int32 Index = 0; Index < PerChannelIndices.Num(); Index++)
223   Объявляет — const FIndexPerChannel& PerChannelIndex = PerChannelIndices[Index];
224   Если (bEverythingStale)
226     Вызывает RebuildIndex(Index)
228   Иначе
228     Если (PerChannelIndex.StaleKeyIndices.Num() > 0)
230       Вызывает BuildIndex(Index)
234 Записывает в bEverythingStale значение false
```

<a id="sym-1464606"></a>

## FMeshElementIndexer::RebuildIndex

Source/Runtime/MeshDescription/Private/MeshElementIndexer.cpp, строка 238 · function

```
void FMeshElementIndexer::RebuildIndex(int32 Index)
```

AST · строки 238–352

```
240 Вызывает check(!bSuspended)
243 Вызывает check(Index >= 0)
244 Вызывает check(ReferencedElementType != nullptr)
245 Вызывает check(Index < ReferencedElementType->GetNumChannels())
246 Вызывает check(ReferencingAttributeRef.IsValid())
247 Вызывает check(Index < ReferencingAttributeRef.GetNumChannels())
250 Объявляет — const FMeshElementContainer& ReferencedElementContainer = ReferencedElementType->Get(Index);
251 Объявляет — int32 NumReferencedElements = ReferencedElementContainer.GetArraySize();
252 Объявляет — int32 NumChunks = GetNumChunksForKeys(NumReferencedElements);
255 Объявляет — FIndexPerChannel& PerChannelIndex = PerChannelIndices[Index];
256 Вызывает PerChannelIndex.Chunks.Reset()
259 Вызывает PerChannelIndex.Chunks.Reserve(NumChunks)
260 Цикл с условием — while (PerChannelIndex.Chunks.Num() < NumChunks)
264   Вызывает PerChannelIndex.Chunks.Emplace(0, GetChunkSize())
268 Объявляет — int32 NumElements = ReferencingAttributeRef.GetNumElements();
269 Если (NumElements > 0 && NumReferencedElements > 0)
271   Объявляет — TArrayView<const int32> ReferencingAttributes = ReferencingAttributeRef.GetRawArray(Index);
272   Объявляет — uint32 AttributeExtent = ReferencingAttributeRef.GetExtent();
277   Цикл — for (int32 I = 0; I < ReferencingAttributes.Num(); I++)
280     Объявляет — int32 Reference = ReferencingAttributes[I];
281     Если (Reference != INDEX_NONE)
284       Объявляет — int32 Chunk = GetChunkForKey(Reference);
285       Объявляет — int32 ChunkElement = GetChunkElementForKey(Reference);
288       Операция — ++PerChannelIndex.Chunks[Chunk].MaxCount[ChunkElement]
295   Перебор — for (FChunk& Chunk : PerChannelIndex.Chunks)
297     Объявляет — int32 CurrentStartIndex = 0;
298     Объявляет — const int32 ChunkSize = GetChunkSize();
299     Цикл — for (int32 I = 0; I < ChunkSize; I++)
303       Записывает в Chunk.StartIndex[I] значение CurrentStartIndex
304       Записывает в Chunk.MaxCount[I] значение FMath::Max(InitialSize, Chunk.MaxCount[I])
305       Обновляет CurrentStartIndex операцией += с Chunk.MaxCount[I]
309     Вызывает Chunk.Data.SetNumUninitialized(CurrentStartIndex, EAllowShrinking::No)
316   Объявляет — int32 I = 0;
317   Цикл — for (int32 ElementIndex = 0; ElementIndex < NumElements; ElementIndex++)
319     Цикл — for (uint32 N = 0; N < AttributeExtent; N++)
321       Объявляет — int32 Reference = ReferencingAttributes[I];
322       Если (Reference != INDEX_NONE)
325         Объявляет — int32 Chunk = GetChunkForKey(Reference);
326         Объявляет — int32 ChunkElement = GetChunkElementForKey(Reference);
329         Вызывает PerChannelIndex.Chunks[Chunk].AddUnsorted(ChunkElement, ElementIndex)
332       Операция — I++
339   Перебор — for (FChunk& Chunk : PerChannelIndex.Chunks)
341     Объявляет — const int32 ChunkSize = GetChunkSize();
342     Цикл — for (int32 I = 0; I < ChunkSize; I++)
344       Вызывает Chunk.Sort(I)
350 Вызывает PerChannelIndex.StaleKeyIndices.Reset()
351 Вызывает PerChannelIndex.StaleReferencerIndices.Reset()
```

<a id="sym-1464607"></a>

## FMeshElementIndexer::BuildIndex

Source/Runtime/MeshDescription/Private/MeshElementIndexer.cpp, строка 355 · function

```
void FMeshElementIndexer::BuildIndex(int32 Index)
```

AST · строки 355–538

```
363 Вызывает check(!bSuspended)
365 Объявляет — FIndexPerChannel& PerChannelIndex = PerChannelIndices[Index];
368 Объявляет — TArray<int32, TInlineAllocator<256>> KeysToUpdate;
372 Объявляет — const FMeshElementContainer& ReferencedElementContainer = ReferencedElementType->Get(Index);
373 Объявляет — int32 NumReferencedElements = ReferencedElementContainer.GetArraySize();
374 Объявляет — int32 NumChunks = GetNumChunksForKeys(NumReferencedElements);
377 Вызывает PerChannelIndex.Chunks.Reserve(NumChunks)
378 Цикл с условием — while (PerChannelIndex.Chunks.Num() < NumChunks)
380   Вызывает PerChannelIndex.Chunks.Emplace(InitialSize, GetChunkSize())
384 Если (PerChannelIndex.Chunks.Num() > NumChunks)
386   Вызывает PerChannelIndex.Chunks.RemoveAt(NumChunks, PerChannelIndex.Chunks.Num() - NumChunks, EAllowShrinking::No)
391 Перебор — for (int32 StaleReferencerIndex : PerChannelIndex.StaleReferencerIndices)
393   Объявляет — TArrayView<const int32> References = ReferencingAttributeRef.Get(StaleReferencerIndex, Index);
394   Перебор — for (int32 Reference : References)
396     Если (Reference != INDEX_NONE)
398       Объявляет — int32 Chunk = GetChunkForKey(Reference);
399       Объявляет — int32 ChunkElement = GetChunkElementForKey(Reference);
400       Если (!PerChannelIndex.Chunks[Chunk].Get(ChunkElement).Contains(StaleReferencerIndex))
402         Вызывает KeysToUpdate.Add(Reference)
411 Вызывает Algo::Sort(KeysToUpdate)
414 Объявляет — int32 I = 0;
415 Цикл с условием — while (I < KeysToUpdate.Num())
418   Объявляет — int32 StartI = I;
419   Объявляет — int32 CurrentChunk = GetChunkForKey(KeysToUpdate[I]);
420   Объявляет — int32 ExtraChunkElements = 0;
421   Цикл с условием — while (++I < KeysToUpdate.Num())
423     Если (GetChunkForKey(KeysToUpdate[I]) != CurrentChunk)
425       Выходит из ближайшего цикла или switch — break;
430   Объявляет — FChunk& ThisChunk = PerChannelIndex.Chunks[CurrentChunk];
432   Объявляет — int32 J = StartI;
433   Цикл с условием — while (J < I)
436     Объявляет — int32 KeyToUpdate = KeysToUpdate[J];
437     Объявляет — int32 ContiguousEqualKeys = 1;
438     Цикл с условием — while (++J < I)
440       Если (KeysToUpdate[J] == KeyToUpdate)
442         Операция — ContiguousEqualKeys++
444       Иначе
446         Выходит из ближайшего цикла или switch — break;
450     Объявляет — int32 ChunkElement = GetChunkElementForKey(KeyToUpdate);
451     Объявляет — int32 MaxCount = ThisChunk.MaxCount[ChunkElement];
452     Объявляет — int32 Count = ThisChunk.Count[ChunkElement];
453     Обновляет ExtraChunkElements операцией += с FMath::Max(0, ContiguousEqualKeys - (MaxCount - Count))
460   Вызывает ThisChunk.Data.AddDefaulted(ExtraChunkElements)
463   Объявляет — int32 LastDataElement = ThisChunk.Data.Num();
465   Объявляет — int32 LastKeyToMove = GetChunkSize();
467   Объявляет — int32* DataPtr = ThisChunk.Data.GetData();
469   Объявляет — int32 K = I - 1;
470   Цикл с условием — while (K >= StartI)
473     Объявляет — int32 KeyToUpdate = KeysToUpdate[K];
474     Объявляет — int32 ContiguousEqualKeys = 1;
475     Цикл с условием — while (--K >= StartI)
477       Если (KeysToUpdate[K] == KeyToUpdate)
479         Операция — ContiguousEqualKeys++
481       Иначе
483         Выходит из ближайшего цикла или switch — break;
489     Объявляет — int32 ChunkElement = GetChunkElementForKey(KeyToUpdate);
490     Объявляет — int32 FirstDataElement = ThisChunk.StartIndex[ChunkElement] + ThisChunk.MaxCount[ChunkElement];
491     Объявляет — int32 ElementsAdded = FMath::Max(0, ContiguousEqualKeys - (ThisChunk.MaxCount[ChunkElement] - ThisChunk.Count[ChunkElement]));
493     Вызывает FMemory::Memmove(DataPtr + FirstDataElement + ExtraChunkElements, DataPtr + FirstDataElement, sizeof(int32) * (LastDataElement - FirstDataElement - ExtraChunkElements))
496     Обновляет ThisChunk.MaxCount[ChunkElement] операцией += с ElementsAdded
499     Цикл — for (int N = GetChunkElementForKey(KeyToUpdate) + 1; N < LastKeyToMove; N++)
501       Вызывает check(N < GetChunkSize())
502       Обновляет ThisChunk.StartIndex[N] операцией += с ExtraChunkElements
507     Записывает в LastDataElement значение FirstDataElement + ExtraChunkElements
508     Записывает в LastKeyToMove значение GetChunkElementForKey(KeyToUpdate) + 1
511     Обновляет ExtraChunkElements операцией -= с ElementsAdded
512     Вызывает check(ExtraChunkElements >= 0)
518 Перебор — for (int32 StaleReferencerIndex : PerChannelIndex.StaleReferencerIndices)
520   Объявляет — TArrayView<const int32> References = ReferencingAttributeRef.Get(StaleReferencerIndex, Index);
521   Перебор — for (int32 Reference : References)
523     Если (Reference != INDEX_NONE)
525       Объявляет — int32 Chunk = GetChunkForKey(Reference);
526       Объявляет — int32 ChunkElement = GetChunkElementForKey(Reference);
527       Если (!PerChannelIndex.Chunks[Chunk].Get(ChunkElement).Contains(StaleReferencerIndex))
529         Вызывает PerChannelIndex.Chunks[Chunk].Add(ChunkElement, StaleReferencerIndex)
536 Вызывает PerChannelIndex.StaleKeyIndices.Reset()
537 Вызывает PerChannelIndex.StaleReferencerIndices.Reset()
```

<a id="sym-1464608"></a>

## FMeshElementIndexer::AddUnchunked

Source/Runtime/MeshDescription/Private/MeshElementIndexer.cpp, строка 541 · function

```
void FMeshElementIndexer::AddUnchunked(int32 KeyIndex,int32 ReferenceIndex,int32 KeyChannelIndex)
```

AST · строки 541–576

```
543 Вызывает check(ChunkBits == 0)
545 Объявляет — FIndexPerChannel& PerChannelIndex = PerChannelIndices[KeyChannelIndex];
549 Объявляет — const FMeshElementContainer& ReferencedElementContainer = ReferencedElementType->Get(KeyChannelIndex);
550 Объявляет — int32 NumReferencedElements = ReferencedElementContainer.GetArraySize();
553 Вызывает PerChannelIndex.Chunks.Reserve(NumReferencedElements)
554 Цикл с условием — while (PerChannelIndex.Chunks.Num() < NumReferencedElements)
556   Вызывает PerChannelIndex.Chunks.Emplace(InitialSize, 1)
560 Если (PerChannelIndex.Chunks.Num() > NumReferencedElements)
562   Вызывает PerChannelIndex.Chunks.RemoveAt(NumReferencedElements, PerChannelIndex.Chunks.Num() - NumReferencedElements, EAllowShrinking::No)
565 Объявляет — FChunk& Chunk = PerChannelIndex.Chunks[KeyIndex];
566 Вызывает check(Chunk.StartIndex[0] == 0)
567 Если (Chunk.Count[0] == Chunk.MaxCount[0])
570   Вызывает check(Chunk.Data.Num() == Chunk.MaxCount[0])
571   Обновляет Chunk.MaxCount[0] операцией += с (Chunk.MaxCount[0] / 2)
572   Вызывает Chunk.Data.SetNumUninitialized(Chunk.MaxCount[0])
575 Вызывает Chunk.Add(0, ReferenceIndex)
```

<a id="sym-1464609"></a>

## FMeshElementIndexer::FChunk::Add

Source/Runtime/MeshDescription/Private/MeshElementIndexer.cpp, строка 579 · function

```
bool FMeshElementIndexer::FChunk::Add(int32 Index,int32 Value)
```

Границы Ctags · строки 579–603

```
581 Если (Count[Index] >= MaxCount[Index])
583   Возвращает false
587 Объявляет — int32* Ptr = Data.GetData() + StartIndex[Index];
588 Объявляет — TArrayView<int32> View(Ptr, Count[Index]);
591 Объявляет — int32 ViewIndex = Algo::LowerBound(View, Value);
592 Объявляет — bool bExists = (ViewIndex < Count[Index] && View[ViewIndex] == Value);
593 Вызывает ensureMsgf(!bExists, TEXT("FMeshElementIndexer: duplicate reference %d added to key (chunk element %d)"), Value, Index)
595 Если (!bExists)
597   Вызывает FMemory::Memmove(Ptr + ViewIndex + 1, Ptr + ViewIndex, sizeof(int32) * (Count[Index] - ViewIndex))
598   Записывает в Ptr[ViewIndex] значение Value
599   Операция — Count[Index]++
602 Возвращает true
```

<a id="sym-1464610"></a>

## FMeshElementIndexer::FChunk::AddUnsorted

Source/Runtime/MeshDescription/Private/MeshElementIndexer.cpp, строка 606 · function

```
bool FMeshElementIndexer::FChunk::AddUnsorted(int32 Index,int32 Value)
```

Границы Ctags · строки 606–616

```
609 Вызывает check(Count[Index] < MaxCount[Index])
611 Объявляет — int32* Ptr = Data.GetData() + StartIndex[Index];
612 Записывает в Ptr[Count[Index]] значение Value
613 Операция — Count[Index]++
615 Возвращает true
```

<a id="sym-1464611"></a>

## FMeshElementIndexer::FChunk::Sort

Source/Runtime/MeshDescription/Private/MeshElementIndexer.cpp, строка 619 · function

```
void FMeshElementIndexer::FChunk::Sort(int32 Index)
```

Границы Ctags · строки 619–624

```
621 Объявляет — int32* Ptr = Data.GetData() + StartIndex[Index];
622 Объявляет — TArrayView<int32> View(Ptr, Count[Index]);
623 Вызывает Algo::Sort(View)
```

<a id="sym-1464612"></a>

## FMeshElementIndexer::FChunk::Remove

Source/Runtime/MeshDescription/Private/MeshElementIndexer.cpp, строка 627 · function

```
bool FMeshElementIndexer::FChunk::Remove(int32 Index,int32 Value)
```

Границы Ctags · строки 627–644

```
630 Объявляет — int32* Ptr = Data.GetData() + StartIndex[Index];
631 Объявляет — TArrayView<int32> View(Ptr, Count[Index]);
634 Объявляет — int32 ViewIndex = Algo::LowerBound(View, Value);
636 Если (ViewIndex < Count[Index] && View[ViewIndex] == Value)
638   Вызывает FMemory::Memmove(Ptr + ViewIndex, Ptr + ViewIndex + 1, sizeof(int32) * (Count[Index] - ViewIndex - 1))
639   Операция — Count[Index]--
640   Возвращает true
643 Возвращает false
```

<a id="sym-1464613"></a>

## FMeshElementIndexer::FChunk::Contains

Source/Runtime/MeshDescription/Private/MeshElementIndexer.cpp, строка 647 · function

```
bool FMeshElementIndexer::FChunk::Contains(int32 Index,int32 Value) const
```

Границы Ctags · строки 647–656

```
650 Объявляет — const int32* Ptr = Data.GetData() + StartIndex[Index];
651 Объявляет — TArrayView<const int32> View(Ptr, Count[Index]);
654 Объявляет — int32 ViewIndex = Algo::LowerBound(View, Value);
655 Возвращает (ViewIndex < Count[Index] && View[ViewIndex] == Value)
```

<a id="sym-1464614"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/MeshDescription/Private/MeshTypes.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogMeshDescription)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1464615"></a>

## FElementID::Invalid

Source/Runtime/MeshDescription/Private/MeshTypes.cpp, строка 10 · prototype

```
const FElementID FElementID::Invalid(INDEX_NONE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1464616"></a>

## FVertexID::Invalid

Source/Runtime/MeshDescription/Private/MeshTypes.cpp, строка 11 · prototype

```
const FVertexID FVertexID::Invalid(INDEX_NONE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1464617"></a>

## FVertexInstanceID::Invalid

Source/Runtime/MeshDescription/Private/MeshTypes.cpp, строка 12 · prototype

```
const FVertexInstanceID FVertexInstanceID::Invalid(INDEX_NONE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1464618"></a>

## FEdgeID::Invalid

Source/Runtime/MeshDescription/Private/MeshTypes.cpp, строка 13 · prototype

```
const FEdgeID FEdgeID::Invalid(INDEX_NONE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1464619"></a>

## FTriangleID::Invalid

Source/Runtime/MeshDescription/Private/MeshTypes.cpp, строка 14 · prototype

```
const FTriangleID FTriangleID::Invalid(INDEX_NONE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1464620"></a>

## FPolygonGroupID::Invalid

Source/Runtime/MeshDescription/Private/MeshTypes.cpp, строка 15 · prototype

```
const FPolygonGroupID FPolygonGroupID::Invalid(INDEX_NONE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1464621"></a>

## FPolygonID::Invalid

Source/Runtime/MeshDescription/Private/MeshTypes.cpp, строка 16 · prototype

```
const FPolygonID FPolygonID::Invalid(INDEX_NONE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1464622"></a>

## __anonae23e77e0111::FTestID::FTestID

Source/Runtime/MeshDescription/Private/Tests/MeshElementArrayTests.cpp, строка 21 · function

```
__anonae23e77e0111::FTestID::FTestID()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-1464623"></a>

## __anonae23e77e0111::FTestID::FTestID

Source/Runtime/MeshDescription/Private/Tests/MeshElementArrayTests.cpp, строка 25 · function

```
__anonae23e77e0111::FTestID::FTestID(const FElementID InitElementID)
```

AST · строки 25–28

```
26 Инициализирует — : FElementID(InitElementID.GetValue())
27 Пустое тело функции.
```

<a id="sym-1464624"></a>

## __anonae23e77e0111::FTestID::FTestID

Source/Runtime/MeshDescription/Private/Tests/MeshElementArrayTests.cpp, строка 30 · function

```
__anonae23e77e0111::FTestID::FTestID(const int32 InitIDValue)
```

AST · строки 30–33

```
31 Инициализирует — : FElementID(InitIDValue)
32 Пустое тело функции.
```

<a id="sym-1464625"></a>

## FMeshElementArrayTestSerialization::RunTest

Source/Runtime/MeshDescription/Private/Tests/MeshElementArrayTests.cpp, строка 44 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMeshElementArrayTestSerialization,TEXT ("System.MeshDescription.MeshElementArray.Serialization"),TestFlags)bool FMeshElementArrayTestSerialization::RunTest(const FString & Parameters)
```

AST · строки 44–113

```
46 Объявляет — TMeshElementArray<int32, FTestID> OriginalArray;
48 Объявляет — const int32 NumElementsToAdd = 10 * 1024;
49 Объявляет — const int32 RemovalFrequency = 3;
50 Объявляет — const int32 CutOffPoint = (NumElementsToAdd / 4) * 3;
52 Объявляет — TArray<FTestID> ElementsToRemove;
53 Цикл — for (int32 Index = 0; Index < NumElementsToAdd; ++Index)
55   Объявляет — FTestID ElementID = OriginalArray.Add();
56   Записывает в OriginalArray[ElementID] значение Index
59   Если (Index % RemovalFrequency || Index >= CutOffPoint)
61     Вызывает ElementsToRemove.Add(ElementID)
66 Перебор — for (FTestID ElementID : ElementsToRemove)
68   Вызывает OriginalArray.Remove(ElementID)
71 Объявляет — TArray<uint8> OriginalArrayBytes;
75 Объявляет — FMemoryWriter Ar(OriginalArrayBytes);
76 Операция — Ar << OriginalArray
79 Объявляет — TMeshElementArray<int32, FTestID> NewArray;
83 Объявляет — FMemoryReader Ar(OriginalArrayBytes);
84 Операция — Ar << NewArray
88 Объявляет — TArray<uint8> NewArrayBytes;
91 Объявляет — FMemoryWriter Ar(NewArrayBytes);
92 Операция — Ar << NewArray
96 Вызывает TestTrue(TEXT("Byte arrays are the same length"), OriginalArrayBytes.Num() == NewArrayBytes.Num())
97 Вызывает TestTrue(TEXT("Byte arrays are binary equivalent"), FMemory::Memcmp(OriginalArrayBytes.GetData(), NewArrayBytes.GetData(), OriginalArrayBytes.Num()) == 0)
100 Вызывает TestTrue(TEXT("MeshElementArrays are the same number of valid elements"), OriginalArray.Num() == NewArray.Num())
102 Объявляет — const int32 MaxElement = FMath::Min(OriginalArray.GetArraySize(), NewArray.GetArraySize());
103 Цикл — for (int32 Index = 0; Index < NumElementsToAdd; ++Index)
105   Вызывает TestTrue(TEXT("MeshElementArrays have the same validity"), OriginalArray.IsValid(Index) == NewArray.IsValid(Index))
106   Если (OriginalArray.IsValid(Index) && NewArray.IsValid(Index))
108     Вызывает TestTrue(TEXT("MeshElementArrays have the same element value"), OriginalArray[Index] == NewArray[Index])
112 Возвращает true
```

<a id="sym-1464626"></a>

## TAttributeArrayContainer::TAttributeArrayContainer

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 14 · prototype

```
TAttributeArrayContainer::TAttributeArrayContainer()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1464627"></a>

## TAttributeArrayContainer::TAttributeArrayContainer

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 16 · function

```
TAttributeArrayContainer::TAttributeArrayContainer(const AttributeType & InDefaultValue)
```

AST · строки 16–18

```
17 Инициализирует — : DefaultValue(InDefaultValue)
18 Пустое тело функции.
```

<a id="sym-1464628"></a>

## TAttributeArrayContainer::Num

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 21 · function

```
int32 TAttributeArrayContainer::Num() const
```

AST · строки 21–21

```
21 Возвращает NumElements
```

<a id="sym-1464629"></a>

## TAttributeArrayContainer::Initialize

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 24 · function

```
void TAttributeArrayContainer::Initialize(const int32 ElementCount,const AttributeType & Default)
```

AST · строки 24–39

```
27 Вызывает check(ElementCount >= 0)
28 Объявляет — int32 NumChunks = GetNumRequiredChunks(ElementCount);
29 Вызывает Chunks.Empty(NumChunks)
30 Вызывает Chunks.SetNum(NumChunks)
31 Если (NumChunks > 0)
35   Записывает в Chunks.Last().NumElements значение GetElementsInLastChunk(ElementCount)
38 Записывает в NumElements значение ElementCount
```

<a id="sym-1464630"></a>

## TAttributeArrayContainer::SetNum

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 42 · function

```
void TAttributeArrayContainer::SetNum(const int32 ElementCount,const AttributeType & Default)
```

AST · строки 42–96

```
44 Вызывает check(ElementCount >= 0)
46 Объявляет — int32 OldNumChunks = Chunks.Num();
47 Объявляет — int32 NumChunks = GetNumRequiredChunks(ElementCount);
48 Вызывает Chunks.SetNum(NumChunks)
50 Если (ElementCount < NumElements)
53   Если (NumChunks > 0)
55     Записывает в Chunks.Last().NumElements значение GetElementsInLastChunk(ElementCount)
58 Иначе
58   Если (ElementCount > NumElements)
61     Объявляет — int32 IndexInOldLastChunk = NumElements & ChunkMask;
62     Объявляет — int32 ElementsInLastChunk = GetElementsInLastChunk(ElementCount);
64     Если (IndexInOldLastChunk > 0)
69       Объявляет — int32 LastIndex = (NumChunks == OldNumChunks) ? ElementsInLastChunk : ChunkSize;
71       Объявляет — FChunk& OldLastChunk = Chunks[OldNumChunks - 1];
75       Объявляет — int32 DataStartIndex = OldLastChunk.StartIndex[IndexInOldLastChunk - 1] + OldLastChunk.MaxCount[IndexInOldLastChunk - 1];
76       Вызывает OldLastChunk.Data.SetNum(DataStartIndex, EAllowShrinking::No)
78       Цикл — for (; IndexInOldLastChunk < LastIndex; IndexInOldLastChunk++)
80         Записывает в OldLastChunk.StartIndex[IndexInOldLastChunk] значение DataStartIndex
81         Записывает в OldLastChunk.Count[IndexInOldLastChunk] значение 0
82         Записывает в OldLastChunk.MaxCount[IndexInOldLastChunk] значение 0
86       Записывает в OldLastChunk.NumElements значение LastIndex
92     Записывает в Chunks.Last().NumElements значение ElementsInLastChunk
95 Записывает в NumElements значение ElementCount
```

<a id="sym-1464631"></a>

## TAttributeArrayContainer::GetHash

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 98 · function

```
uint32 TAttributeArrayContainer::GetHash(uint32 Crc=0) const
```

AST · строки 98–105

```
100 Перебор — for (const FChunk& Chunk : Chunks)
102   Записывает в Crc значение FCrc::MemCrc32(Chunk.Data.GetData(), Chunk.Data.Num() * sizeof(AttributeType), Crc)
104 Возвращает Crc
```

<a id="sym-1464632"></a>

## TAttributeArrayContainer::Insert

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 108 · function

```
void TAttributeArrayContainer::Insert(const int32 Index,const AttributeType & Default)
```

AST · строки 108–117

```
110 Вызывает check(Index >= 0)
112 Объявляет — int32 EndIndex = Index + 1;
113 Если (EndIndex > NumElements)
115   Вызывает SetNum(EndIndex, Default)
```

<a id="sym-1464633"></a>

## TAttributeArrayContainer::SetToDefault

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 120 · function

```
void TAttributeArrayContainer::SetToDefault(const int32 Index,const AttributeType & Default)
```

AST · строки 120–128

```
122 Вызывает checkSlow(Index >= 0 && Index < NumElements)
123 Объявляет — int32 ChunkIndex = Index >> ChunkBits;
124 Объявляет — int32 ElementIndex = Index & ChunkMask;
127 Записывает в Chunks[ChunkIndex].Count[ElementIndex] значение 0
```

<a id="sym-1464634"></a>

## TAttributeArrayContainer::Remap

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 131 · prototype

```
void TAttributeArrayContainer::Remap(const TSparseArray<int32> & IndexRemap,const AttributeType & Default)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464649)

Комментарий исходника

```
Remaps elements according to the passed remapping table
```

<a id="sym-1464635"></a>

## operator <<

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 133 · function

```
FArchive & operator <<(FArchive & Ar,TAttributeArrayContainer<AttributeType> & Array)
```

Границы Ctags · строки 133–139

```
135 Операция — Ar << Array.Chunks
136 Операция — Ar << Array.NumElements
137 Операция — Ar << Array.DefaultValue
138 Возвращает Ar
```

<a id="sym-1464636"></a>

## TAttributeArrayContainer::Get

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 142 · function

```
TArrayView<AttributeType> TAttributeArrayContainer::Get(int32 Index)
```

AST · строки 142–149

```
144 Вызывает checkSlow(Index >= 0 && Index < NumElements)
145 Объявляет — int32 ChunkIndex = Index >> ChunkBits;
146 Объявляет — int32 ElementIndex = Index & ChunkMask;
147 Объявляет — FChunk& Chunk = Chunks[ChunkIndex];
148 Возвращает TArrayView<AttributeType>(Chunk.Data.GetData() + Chunk.StartIndex[ElementIndex], Chunk.Count[ElementIndex])
```

<a id="sym-1464637"></a>

## TAttributeArrayContainer::Get

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 152 · function

```
TArrayView<const AttributeType> TAttributeArrayContainer::Get(int32 Index) const
```

AST · строки 152–159

```
154 Вызывает checkSlow(Index >= 0 && Index < NumElements)
155 Объявляет — int32 ChunkIndex = Index >> ChunkBits;
156 Объявляет — int32 ElementIndex = Index & ChunkMask;
157 Объявляет — const FChunk& Chunk = Chunks[ChunkIndex];
158 Возвращает TArrayView<const AttributeType>(Chunk.Data.GetData() + Chunk.StartIndex[ElementIndex], Chunk.Count[ElementIndex])
```

<a id="sym-1464638"></a>

## TAttributeArrayContainer::GetElementCount

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 162 · function

```
int32 TAttributeArrayContainer::GetElementCount(int32 Index) const
```

AST · строки 162–169

```
164 Вызывает checkSlow(Index >= 0 && Index < NumElements)
165 Объявляет — int32 ChunkIndex = Index >> ChunkBits;
166 Объявляет — int32 ElementIndex = Index & ChunkMask;
167 Объявляет — const FChunk& Chunk = Chunks[ChunkIndex];
168 Возвращает Chunk.Count[ElementIndex]
```

<a id="sym-1464639"></a>

## TAttributeArrayContainer::GetReservedElementCount

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 172 · function

```
int32 TAttributeArrayContainer::GetReservedElementCount(int32 Index) const
```

AST · строки 172–179

```
174 Вызывает checkSlow(Index >= 0 && Index < NumElements)
175 Объявляет — int32 ChunkIndex = Index >> ChunkBits;
176 Объявляет — int32 ElementIndex = Index & ChunkMask;
177 Объявляет — const FChunk& Chunk = Chunks[ChunkIndex];
178 Возвращает Chunk.MaxCount[ElementIndex]
```

<a id="sym-1464640"></a>

## TAttributeArrayContainer::Set

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 182 · function

```
void TAttributeArrayContainer::Set(int32 Index,TArrayView<const AttributeType> Value)
```

AST · строки 182–192

```
184 Объявляет — const bool bSetCount = true;
185 Объявляет — const bool bSetDefault = false;
186 Объявляет — TArrayView<AttributeType> Element = SetElementSize(Index, Value.Num(), bSetCount, bSetDefault);
188 Цикл — for (int32 I = 0; I < Value.Num(); I++)
190   Записывает в Element[I] значение Value[I]
```

<a id="sym-1464641"></a>

## TAttributeArrayContainer::SetElementSize

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 195 · function

```
TArrayView<AttributeType> TAttributeArrayContainer::SetElementSize(int32 Index,int32 Size,bool bSetCount,bool bSetDefault=true)
```

AST · строки 195–250

```
197 Вызывает checkSlow(Index >= 0 && Index < NumElements)
198 Объявляет — int32 ChunkIndex = Index >> ChunkBits;
199 Объявляет — int32 ElementIndex = Index & ChunkMask;
200 Объявляет — FChunk& Chunk = Chunks[ChunkIndex];
202 Объявляет — AttributeType* BasePtr = Chunk.Data.GetData();
204 Объявляет — int32 Extra = Size - Chunk.MaxCount[ElementIndex];
205 Если (Extra > 0)
209   Объявляет — int32 OldDataSize = Chunk.Data.Num();
210   Вызывает Chunk.Data.SetNum(OldDataSize + Extra)
211   Записывает в BasePtr значение Chunk.Data.GetData()
213   Объявляет — AttributeType* StartPtr = BasePtr + Chunk.StartIndex[ElementIndex] + Chunk.MaxCount[ElementIndex];
214   Объявляет — AttributeType* EndPtr = BasePtr + OldDataSize;
215   Вызывает FMemory::Memmove(StartPtr + Extra, StartPtr, (EndPtr - StartPtr) * sizeof(AttributeType))
217   Записывает в Chunk.MaxCount[ElementIndex] значение Size
218   Цикл — for (int32 I = ElementIndex + 1; I < Chunk.NumElements; I++)
220     Обновляет Chunk.StartIndex[I] операцией += с Extra
224 Если (bSetDefault)
226   Если (Size > Chunk.Count[ElementIndex])
229     Цикл — for (int32 I = Chunk.Count[ElementIndex]; I < Chunk.MaxCount[ElementIndex]; I++)
231       Записывает в Chunk.Data[Chunk.StartIndex[ElementIndex] + I] значение DefaultValue
234   Иначе
237     Цикл — for (int32 I = Size; I < Chunk.Count[ElementIndex]; I++)
239       Записывает в Chunk.Data[Chunk.StartIndex[ElementIndex] + I] значение DefaultValue
244 Если (bSetCount)
246   Записывает в Chunk.Count[ElementIndex] значение Size
249 Возвращает TArrayView<AttributeType>(BasePtr + Chunk.StartIndex[ElementIndex], Chunk.Count[ElementIndex])
```

<a id="sym-1464642"></a>

## TAttributeArrayContainer::InsertIntoElement

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 252 · function

```
TArrayView<AttributeType> TAttributeArrayContainer::InsertIntoElement(int32 Index,int32 SubArrayIndex,int32 InsertCount=1)
```

AST · строки 252–284

```
254 Вызывает checkSlow(Index >= 0 && Index < NumElements)
255 Объявляет — int32 ChunkIndex = Index >> ChunkBits;
256 Объявляет — int32 ElementIndex = Index & ChunkMask;
257 Объявляет — FChunk& Chunk = Chunks[ChunkIndex];
259 Объявляет — int32 CurrentCount = Chunk.Count[ElementIndex];
260 Вызывает checkSlow(SubArrayIndex >= 0 && SubArrayIndex <= CurrentCount)
261 Объявляет — int32 NewCount = CurrentCount + InsertCount;
263 Если (NewCount > Chunk.MaxCount[ElementIndex])
267   Записывает в NewCount значение NewCount * 4 / 3
270   Объявляет — const bool bSetCount = false;
271   Объявляет — const bool bSetDefault = true;
272   Вызывает SetElementSize(Index, NewCount, bSetCount, bSetDefault)
275 Обновляет Chunk.Count[ElementIndex] операцией += с InsertCount
278 Объявляет — TArrayView<AttributeType> Element = Get(Index);
279 Объявляет — int32 SpanSize = NewCount - SubArrayIndex;
280 Объявляет — TArrayView<AttributeType> ElementToRotate(Element.GetData() + SubArrayIndex, SpanSize);
281 Вызывает Algo::Rotate(ElementToRotate, SpanSize - InsertCount)
283 Возвращает Element
```

<a id="sym-1464643"></a>

## TAttributeArrayContainer::RemoveFromElement

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 286 · function

```
TArrayView<AttributeType> TAttributeArrayContainer::RemoveFromElement(int32 Index,int32 SubArrayIndex,int32 Count=1)
```

AST · строки 286–297

```
288 Объявляет — TArrayView<AttributeType> Element = Get(Index);
289 Цикл — for (int32 I = SubArrayIndex + Count; I < Element.Num(); I++)
291   Записывает в Element[I - Count] значение Element[I]
294 Объявляет — const bool bSetCount = true;
295 Объявляет — const bool bSetDefault = true;
296 Возвращает SetElementSize(Index, Element.Num() - Count, bSetCount, bSetDefault)
```

<a id="sym-1464644"></a>

## TAttributeArrayContainer::GetDefault

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 299 · function

```
AttributeType TAttributeArrayContainer::GetDefault() const
```

AST · строки 299–299

```
299 Возвращает DefaultValue
```

<a id="sym-1464645"></a>

## TAttributeArrayContainer::GetNumRequiredChunks

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 303 · function

```
int32 TAttributeArrayContainer::GetNumRequiredChunks(const int32 ElementCount)
```

AST · строки 303–306

```
305 Возвращает (ElementCount + ChunkSize - 1) >> ChunkBits
```

<a id="sym-1464646"></a>

## TAttributeArrayContainer::GetElementsInLastChunk

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 308 · function

```
int32 TAttributeArrayContainer::GetElementsInLastChunk(const int32 ElementCount)
```

AST · строки 308–311

```
310 Возвращает ((ElementCount + ChunkSize - 1) & ChunkMask) + 1
```

<a id="sym-1464647"></a>

## TAttributeArrayContainer::FChunk::FChunk

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 319 · function

```
TAttributeArrayContainer::FChunk::FChunk()
```

Передаёт управление Data.Reserve с аргументами ChunkSize. Сам вызов записан как отдельная инструкция.

AST · строки 319–322

```
321 Вызывает Data.Reserve(ChunkSize)
```

<a id="sym-1464648"></a>

## TAttributeArrayContainer::operator <<

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 324 · function

```
FArchive & TAttributeArrayContainer::operator <<(FArchive & Ar,FChunk & Chunk)
```

Границы Ctags · строки 324–345

```
326 Операция — Ar << Chunk.Data
327 Операция — Ar << Chunk.NumElements
329 Цикл — for (int32 Index = 0; Index < Chunk.NumElements; Index++)
331   Операция — Ar << Chunk.StartIndex[Index]
334 Цикл — for (int32 Index = 0; Index < Chunk.NumElements; Index++)
336   Операция — Ar << Chunk.Count[Index]
339 Цикл — for (int32 Index = 0; Index < Chunk.NumElements; Index++)
341   Операция — Ar << Chunk.MaxCount[Index]
344 Возвращает Ar
```

<a id="sym-1464649"></a>

## TAttributeArrayContainer::Remap

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 371 · function

```
void TAttributeArrayContainer::Remap(const TSparseArray<int32> & IndexRemap,const AttributeType & Default)
```

AST · строки 371–385

```
373 Объявляет — TAttributeArrayContainer<AttributeType> NewAttributeArray(Default);
375 Цикл — for (TSparseArray<int32>::TConstIterator It(IndexRemap); It; ++It)
377   Объявляет — const int32 OldElementIndex = It.GetIndex();
378   Объявляет — const int32 NewElementIndex = IndexRemap[OldElementIndex];
380   Вызывает NewAttributeArray.Insert(NewElementIndex, Default)
381   Вызывает NewAttributeArray.Set(NewElementIndex, Get(OldElementIndex))
384 Записывает в *this значение MoveTemp(NewAttributeArray)
```

<a id="sym-1464650"></a>

## TArrayAttribute::TArrayAttribute

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 398 · function

```
TArrayAttribute::TArrayAttribute(ArrayType & InArray,int32 InIndex)
```

AST · строки 398–401

```
399 Инициализирует — : Array(&InArray), Index(InIndex)
401 Пустое тело функции.
```

<a id="sym-1464651"></a>

## TArrayAttribute::TArrayAttribute

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 407 · function

```
TArrayAttribute::TArrayAttribute(TArrayAttribute<std::remove_cv_t<T>> InValue)
```

AST · строки 407–410

```
408 Инициализирует — : Array(InValue.Array), Index(InValue.Index)
410 Пустое тело функции.
```

<a id="sym-1464652"></a>

## TArrayAttribute::GetData

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 415 · function

```
AttributeType * TArrayAttribute::GetData() const
```

AST · строки 415–418

```
417 Возвращает Array->Get(Index).GetData()
```

<a id="sym-1464653"></a>

## TArrayAttribute::IsValidIndex

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 427 · function

```
bool TArrayAttribute::IsValidIndex(int32 ArrayAttributeIndex) const
```

AST · строки 427–430

```
429 Возвращает Array->Get(Index).IsValidIndex(ArrayAttributeIndex)
```

<a id="sym-1464654"></a>

## TArrayAttribute::IsEmpty

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 437 · function

```
bool TArrayAttribute::IsEmpty() const
```

AST · строки 437–440

```
439 Возвращает Array->Get(Index).IsEmpty()
```

<a id="sym-1464655"></a>

## TArrayAttribute::Num

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 447 · function

```
int32 TArrayAttribute::Num() const
```

AST · строки 447–450

```
449 Возвращает Array->Get(Index).Num()
```

<a id="sym-1464656"></a>

## TArrayAttribute::operator []

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 457 · function

```
AttributeType & TArrayAttribute::operator [](int32 ArrayAttributeIndex) const
```

Границы Ctags · строки 457–460

```
459 Возвращает Array->Get(Index)[ArrayAttributeIndex]
```

<a id="sym-1464657"></a>

## TArrayAttribute::Last

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 470 · function

```
AttributeType & TArrayAttribute::Last(int32 IndexFromTheEnd=0) const
```

Границы Ctags · строки 470–473

```
472 Возвращает Array->Get(Index).Last()
```

<a id="sym-1464658"></a>

## TArrayAttribute::SetNum

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 478 · function

```
void TArrayAttribute::SetNum(int32 Num)
```

AST · строки 478–483

```
480 Объявляет — const bool bSetCount = true;
481 Объявляет — const bool bSetDefault = true;
482 Вызывает Array->SetElementSize(Index, Num, bSetCount, bSetDefault)
```

<a id="sym-1464659"></a>

## TArrayAttribute::SetNumUninitialized

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 491 · function

```
void TArrayAttribute::SetNumUninitialized(int32 Num)
```

AST · строки 491–496

```
493 Объявляет — const bool bSetCount = true;
494 Объявляет — const bool bSetDefault = false;
495 Вызывает Array->SetElementSize(Index, Num, bSetCount, bSetDefault)
```

<a id="sym-1464660"></a>

## TArrayAttribute::Reserve

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 502 · function

```
void TArrayAttribute::Reserve(int32 Num)
```

AST · строки 502–507

```
504 Объявляет — const bool bSetCount = false;
505 Объявляет — const bool bSetDefault = true;
506 Вызывает Array->SetElementSize(Index, Num, bSetCount, bSetDefault)
```

<a id="sym-1464661"></a>

## TArrayAttribute::Add

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 513 · function

```
int32 TArrayAttribute::Add(const AttributeType & Value)
```

AST · строки 513–519

```
515 Объявляет — int32 ElementCount = Array->GetElementCount(Index);
516 Объявляет — TArrayView<AttributeType> Element = Array->InsertIntoElement(Index, ElementCount, 1);
517 Записывает в Element[ElementCount] значение Value
518 Возвращает ElementCount
```

<a id="sym-1464662"></a>

## TArrayAttribute::AddUnique

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 525 · function

```
int32 TArrayAttribute::AddUnique(const AttributeType & Value)
```

AST · строки 525–536

```
527 Объявляет — int32 FoundIndex = Find(Value);
528 Если (FoundIndex == INDEX_NONE)
530   Возвращает Add(Value)
532 Иначе
534   Возвращает FoundIndex
```

<a id="sym-1464663"></a>

## TArrayAttribute::InsertDefaulted

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 542 · function

```
void TArrayAttribute::InsertDefaulted(int32 StartIndex,int32 Count)
```

Передаёт управление Array->InsertIntoElement с аргументами Index, StartIndex, Count. Сам вызов записан как отдельная инструкция.

AST · строки 542–545

```
544 Вызывает Array->InsertIntoElement(Index, StartIndex, Count)
```

<a id="sym-1464664"></a>

## TArrayAttribute::Insert

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 551 · function

```
void TArrayAttribute::Insert(const AttributeType & Value,int32 StartIndex)
```

AST · строки 551–555

```
553 Объявляет — TArrayView<AttributeType> Element = Array->InsertIntoElement(Index, StartIndex, 1);
554 Записывает в Element[StartIndex] значение Value
```

<a id="sym-1464665"></a>

## TArrayAttribute::RemoveAt

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 561 · function

```
void TArrayAttribute::RemoveAt(int32 StartIndex,int32 Count)
```

Передаёт управление Array->RemoveFromElement с аргументами Index, StartIndex, Count. Сам вызов записан как отдельная инструкция.

AST · строки 561–564

```
563 Вызывает Array->RemoveFromElement(Index, StartIndex, Count)
```

<a id="sym-1464666"></a>

## TArrayAttribute::RemoveAll

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 571 · function

```
int32 TArrayAttribute::RemoveAll(Predicate Pred)
```

AST · строки 571–591

```
573 Объявляет — TArrayView<AttributeType> Element = Array->Get(Index);
574 Объявляет — int32 Count = Element.Num();
576 Объявляет — int32 WriteIndex = 0;
577 Цикл — for (int32 ReadIndex = 0; ReadIndex < Count; ReadIndex++)
579   Если (!Pred(Element[ReadIndex]))
581     Записывает в Element[WriteIndex] значение Element[ReadIndex]
582     Операция — WriteIndex++
586 Объявляет — const bool bSetCount = true;
587 Объявляет — const bool bSetDefault = true;
588 Вызывает Array->SetElementSize(Index, WriteIndex, bSetCount, bSetDefault)
590 Возвращает Count - WriteIndex
```

<a id="sym-1464667"></a>

## TArrayAttribute::Remove

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 594 · function

```
int32 TArrayAttribute::Remove(const AttributeType & Value)
```

AST · строки 594–597

```
596 Возвращает RemoveAll([&Value](const AttributeType& ToCompare) { return Value == ToCompare; })
```

<a id="sym-1464668"></a>

## TArrayAttribute::Remove::__anon54ccc4f20102

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 596 · function

```
TArrayAttribute::Remove::__anon54ccc4f20102(const AttributeType& ToCompare)
```

Лямбда AST · строки 596–596

```
596 Захват лямбды — [&Value]
596 Возвращает Value == ToCompare
```

<a id="sym-1464669"></a>

## TArrayAttribute::Find

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 603 · function

```
int32 TArrayAttribute::Find(const AttributeType & Value) const
```

AST · строки 603–606

```
605 Возвращает Array->Get(Index).Find(Value)
```

<a id="sym-1464670"></a>

## TArrayAttribute::FindByPredicate

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 618 · function

```
AttributeType * TArrayAttribute::FindByPredicate(Predicate Pred) const
```

AST · строки 618–621

```
620 Возвращает Array->Get(Index).FindByPredicate(MoveTemp(Pred))
```

<a id="sym-1464671"></a>

## TArrayAttribute::IndexOfByPredicate

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 633 · function

```
int32 TArrayAttribute::IndexOfByPredicate(Predicate Pred) const
```

AST · строки 633–636

```
635 Возвращает Array->Get(Index).IndexOfByPredicate(MoveTemp(Pred))
```

<a id="sym-1464672"></a>

## TArrayAttribute::Contains

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 642 · function

```
bool TArrayAttribute::Contains(const AttributeType & Value) const
```

AST · строки 642–645

```
644 Возвращает Array->Get(Index).Contains(Value)
```

<a id="sym-1464673"></a>

## TArrayAttribute::ContainsByPredicate

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 656 · function

```
bool TArrayAttribute::ContainsByPredicate(Predicate Pred) const
```

AST · строки 656–659

```
658 Возвращает Array->Get(Index).ContainsByPredicate(MoveTemp(Pred))
```

<a id="sym-1464674"></a>

## TArrayAttribute::Sort

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 665 · function

```
void TArrayAttribute::Sort()
```

AST · строки 665–668

```
667 Вызывает Array->Get(Index).Sort()
```

<a id="sym-1464675"></a>

## TArrayAttribute::SortByPredicate

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 674 · function

```
void TArrayAttribute::SortByPredicate(Predicate Pred)
```

AST · строки 674–677

```
676 Вызывает Array->Get(Index).template Sort<Predicate>(Pred)
```

<a id="sym-1464676"></a>

## TArrayAttribute::StableSort

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 683 · function

```
void TArrayAttribute::StableSort()
```

AST · строки 683–686

```
685 Вызывает Array->Get(Index).StableSort()
```

<a id="sym-1464677"></a>

## TArrayAttribute::StableSortByPredicate

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 693 · function

```
void TArrayAttribute::StableSortByPredicate(Predicate Pred)
```

AST · строки 693–696

```
695 Вызывает Array->Get(Index).template StableSort<Predicate>(Pred)
```

<a id="sym-1464678"></a>

## TArrayAttribute::ToArrayView

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 701 · function

```
TArrayView<AttributeType> TArrayAttribute::ToArrayView()
```

Возвращает результат Array->Get с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 701–701

```
701 Возвращает Array->Get(Index)
```

<a id="sym-1464679"></a>

## TArrayAttribute::operator TArrayView<AttributeType>

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 706 · function

```
TArrayAttribute::operator TArrayView<AttributeType>()
```

Возвращает результат Array->Get с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 706–706

```
706 Возвращает Array->Get(Index)
```

<a id="sym-1464680"></a>

## TArrayAttribute::begin

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 713 · function

```
AttributeType * TArrayAttribute::begin() const
```

Возвращает результат GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 713–713

```
713 Возвращает GetData()
```

<a id="sym-1464681"></a>

## TArrayAttribute::end

Source/Runtime/MeshDescription/Public/AttributeArrayContainer.h, строка 714 · function

```
AttributeType * TArrayAttribute::end() const
```

AST · строки 714–714

```
714 Возвращает GetData() + Num()
```

<a id="sym-1464682"></a>

## IMeshDescriptionModule::Get

Source/Runtime/MeshDescription/Public/IMeshDescriptionModule.h, строка 19 · function

```
IMeshDescriptionModule & IMeshDescriptionModule::Get()
```

Границы Ctags · строки 19–22

```
21 Возвращает FModuleManager::LoadModuleChecked<IMeshDescriptionModule>( "MeshDescription" )
```

<a id="sym-1464683"></a>

## IMeshDescriptionModule::IsAvailable

Source/Runtime/MeshDescription/Public/IMeshDescriptionModule.h, строка 29 · function

```
bool IMeshDescriptionModule::IsAvailable()
```

AST · строки 29–32

```
31 Возвращает FModuleManager::Get().IsModuleLoaded( "MeshDescription" )
```

<a id="sym-1464684"></a>

## TMeshAttributeArrayBase::TMeshAttributeArrayBase

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 86 · function

```
TMeshAttributeArrayBase::TMeshAttributeArrayBase(uint32 InExtent=1)
```

AST · строки 86–88

```
87 Инициализирует — : Extent(InExtent)
88 Пустое тело функции.
```

<a id="sym-1464685"></a>

## TMeshAttributeArrayBase::Num

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 95 · function

```
int32 TMeshAttributeArrayBase::Num() const
```

AST · строки 95–95

```
95 Возвращает Container.Num() / Extent
```

<a id="sym-1464686"></a>

## TMeshAttributeArrayBase::GetData

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 99 · function

```
const AttributeType * TMeshAttributeArrayBase::GetData() const
```

Возвращает результат Container.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает Container.GetData()
```

<a id="sym-1464687"></a>

## TMeshAttributeArrayBase::Initialize

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 102 · function

```
void TMeshAttributeArrayBase::Initialize(const int32 ElementCount,const AttributeType & Default)
```

AST · строки 102–109

```
104 Вызывает Container.Reset(ElementCount * Extent)
105 Если (ElementCount > 0)
107   Вызывает Insert(ElementCount - 1, Default)
```

<a id="sym-1464688"></a>

## TMeshAttributeArrayBase::SetNum

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 111 · function

```
void TMeshAttributeArrayBase::SetNum(const int32 ElementCount,const AttributeType & Default)
```

AST · строки 111–123

```
113 Если (int32(ElementCount * Extent) < Container.Num())
116   Вызывает Container.SetNum(ElementCount * Extent)
118 Иначе
121   Вызывает Insert(ElementCount - 1, Default)
```

<a id="sym-1464689"></a>

## TMeshAttributeArrayBase::GetHash

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 125 · function

```
uint32 TMeshAttributeArrayBase::GetHash(uint32 Crc=0) const
```

AST · строки 125–128

```
127 Возвращает FCrc::MemCrc32(Container.GetData(), Container.Num() * sizeof(AttributeType), Crc)
```

<a id="sym-1464690"></a>

## TMeshAttributeArrayBase::Insert

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 131 · prototype

```
void TMeshAttributeArrayBase::Insert(const int32 Index,const AttributeType & Default)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464699)

Комментарий исходника

```
Expands the array if necessary so that the passed element index is valid. Newly created elements will be assigned the default value.
```

<a id="sym-1464691"></a>

## TMeshAttributeArrayBase::SetToDefault

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 134 · function

```
void TMeshAttributeArrayBase::SetToDefault(const int32 Index,const AttributeType & Default)
```

AST · строки 134–140

```
136 Цикл — for (uint32 I = 0; I < Extent; ++I)
138   Записывает в Container[Index * Extent + I] значение Default
```

<a id="sym-1464692"></a>

## TMeshAttributeArrayBase::Remap

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 143 · prototype

```
void TMeshAttributeArrayBase::Remap(const TSparseArray<int32> & IndexRemap,const AttributeType & Default)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464700)

Комментарий исходника

```
Remaps elements according to the passed remapping table
```

<a id="sym-1464693"></a>

## TMeshAttributeArrayBase::operator []

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 147 · function

```
const AttributeType & TMeshAttributeArrayBase::operator [](const int32 Index) const
```

Возвращает результат индексирования Container значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Container.

Границы Ctags · строки 147–147

```
147 Возвращает Container[Index]
```

<a id="sym-1464694"></a>

## TMeshAttributeArrayBase::operator []

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 150 · function

```
AttributeType & TMeshAttributeArrayBase::operator [](const int32 Index)
```

Возвращает результат индексирования Container значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Container.

Границы Ctags · строки 150–150

```
150 Возвращает Container[Index]
```

<a id="sym-1464695"></a>

## TMeshAttributeArrayBase::GetElementBase

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 152 · function

```
const AttributeType * TMeshAttributeArrayBase::GetElementBase(const int32 Index) const
```

AST · строки 152–152

```
152 Возвращает &Container[Index * Extent]
```

<a id="sym-1464696"></a>

## TMeshAttributeArrayBase::GetElementBase

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 153 · function

```
AttributeType * TMeshAttributeArrayBase::GetElementBase(const int32 Index)
```

AST · строки 153–153

```
153 Возвращает &Container[Index * Extent]
```

<a id="sym-1464697"></a>

## TMeshAttributeArrayBase::GetExtent

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 155 · function

```
uint32 TMeshAttributeArrayBase::GetExtent() const
```

AST · строки 155–155

```
155 Возвращает Extent
```

<a id="sym-1464698"></a>

## TMeshAttributeArrayBase::GetHash

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 168 · function

```
uint32 TMeshAttributeArrayBase::GetHash(uint32 Crc) const
```

AST · строки 168–176

```
170 Перебор — for (const FName& Item : Container)
172   Объявляет — const FString ItemStr = Item.ToString();
173   Записывает в Crc значение FCrc::MemCrc32(*ItemStr, ItemStr.Len() * sizeof(TCHAR), Crc)
175 Возвращает Crc
```

<a id="sym-1464699"></a>

## TMeshAttributeArrayBase::Insert

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 179 · function

```
void TMeshAttributeArrayBase::Insert(const int32 Index,const AttributeType & Default)
```

AST · строки 179–197

```
181 Объявляет — int32 EndIndex = (Index + 1) * Extent;
182 Если (EndIndex > Container.Num())
185   Объявляет — int32 StartIndex = Container.AddUninitialized(EndIndex - Container.Num());
186   Объявляет — AttributeType* Data = Container.GetData() + StartIndex;
190   Цикл с условием — while (StartIndex < EndIndex)
192     Операция — new(Data) AttributeType(Default)
193     Операция — StartIndex++
194     Операция — Data++
```

<a id="sym-1464700"></a>

## TMeshAttributeArrayBase::Remap

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 200 · function

```
void TMeshAttributeArrayBase::Remap(const TSparseArray<int32> & IndexRemap,const AttributeType & Default)
```

AST · строки 200–219

```
202 Объявляет — TMeshAttributeArrayBase NewAttributeArray(Extent);
204 Цикл — for (typename TSparseArray<int32>::TConstIterator It(IndexRemap); It; ++It)
206   Объявляет — const int32 OldElementIndex = It.GetIndex();
207   Объявляет — const int32 NewElementIndex = IndexRemap[OldElementIndex];
209   Вызывает NewAttributeArray.Insert(NewElementIndex, Default)
210   Объявляет — AttributeType* DestElementBase = NewAttributeArray.GetElementBase(NewElementIndex);
211   Объявляет — AttributeType* SrcElementBase = GetElementBase(OldElementIndex);
212   Цикл — for (uint32 Index = 0; Index < Extent; ++Index)
214     Записывает в DestElementBase[Index] значение MoveTemp(SrcElementBase[Index])
218 Записывает в Container значение MoveTemp(NewAttributeArray.Container)
```

<a id="sym-1464701"></a>

## operator <<

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 222 · function

```
TEnableIf<!TIsBulkSerializable<T>::Value,FArchive>::Type & operator <<(FArchive & Ar,TMeshAttributeArrayBase<T> & Array)
```

Границы Ctags · строки 222–257

```
224 Если (Ar.IsLoading() && Ar.CustomVer(FReleaseObjectVersion::GUID) != FReleaseObjectVersion::MeshDescriptionNewFormat && Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::MeshDescriptionNewFormat)
228   Записывает в Array.Extent значение 1
230 Иначе
232   Операция — Ar << Array.Extent
239 Если (std::is_same_v<T, FTransform>)
241   Если (Ar.IsLoading())
245     Объявляет — const FCustomVersion* PossiblySavedVersion = Ar.GetCustomVersions().GetVersion(FFortniteMainBranchObjectVersion::GUID);
246     Если (PossiblySavedVersion && PossiblySavedVersion->Version < FFortniteMainBranchObjectVersion::MeshDescriptionForSkeletalMesh)
248       Вызывает Array.Container.BulkSerialize( Ar )
249       Возвращает Ar
255 Операция — Ar << Array.Container
256 Возвращает Ar
```

<a id="sym-1464702"></a>

## operator <<

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 260 · function

```
TEnableIf<!TIsBulkSerializable<FName>::Value,FArchive>::Type & operator <<(FArchive & Ar,TMeshAttributeArrayBase<FName> & Array)
```

Границы Ctags · строки 260–445

```
262 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::DynamicMeshAttributesTriangleLabels)
265   Если (Ar.IsLoading() && Ar.CustomVer(FReleaseObjectVersion::GUID) != FReleaseObjectVersion::MeshDescriptionNewFormat && Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::MeshDescriptionNewFormat)
269     Записывает в Array.Extent значение 1
271   Иначе
273     Операция — Ar << Array.Extent
276   Операция — Ar << Array.Container
278   Возвращает Ar
281 Операция — Ar << Array.Extent
283 Операция — enum class EIndexSize : uint8 { U8 = 0, U16 = 1, U32 = 2 }
285 Объявляет — TArray<FName>& Names = Array.Container;
287 Если (Ar.IsLoading())
290   Объявляет — uint32 NumNames = 0;
291   Операция — Ar << NumNames
293   Объявляет — constexpr uint32 ArrayMax = static_cast<uint32>(std::numeric_limits<TArray<FName>::SizeType>::max());
294   Если (!ensure(NumNames <= ArrayMax))
296     Вызывает Ar.SetError()
297     Возвращает Ar
300   Если (NumNames == 0)
302     Вызывает Names.Reset()
303     Возвращает Ar
307   Объявляет — uint32 NumUniqueNames = 0;
308   Операция — Ar << NumUniqueNames
310   Если (!ensure(NumUniqueNames <= ArrayMax))
312     Вызывает Ar.SetError()
313     Возвращает Ar
316   Объявляет — TArray<FName> UniqueNames;
317   Вызывает UniqueNames.Reserve(NumUniqueNames)
319   Цикл — for (uint32 Index = 0; Index < NumUniqueNames; ++Index)
321     Объявляет — FString NameStr;
322     Операция — Ar << NameStr
323     Вызывает UniqueNames.Add(FName(NameStr))
327   Если (NumUniqueNames == 1)
329     Вызывает Names.Init(UniqueNames[0], NumNames)
330     Возвращает Ar
334   Если (NumUniqueNames == NumNames)
336     Записывает в Names значение MoveTemp(UniqueNames)
337     Возвращает Ar
340   Вызывает Names.Init(NAME_None, NumNames)
343   Объявляет — EIndexSize IndexSize = EIndexSize::U8;
344   Операция — Ar << IndexSize
347   Цикл — for (uint32 Index = 0; Index < NumNames; ++Index)
349     Объявляет — uint32 NameIndex = 0;
350     Если (IndexSize == EIndexSize::U8)
352       Объявляет — uint8 v = 0;
353       Операция — Ar << v
354       Записывает в NameIndex значение v
356     Иначе
356       Если (IndexSize == EIndexSize::U16)
358         Объявляет — uint16 v = 0;
359         Операция — Ar << v
360         Записывает в NameIndex значение v
362       Иначе
364         Операция — Ar << NameIndex
367     Если (ensure(UniqueNames.IsValidIndex(NameIndex)))
369       Записывает в Names[Index] значение UniqueNames[NameIndex]
373 Иначе
376   Объявляет — uint32 NumNames = Names.Num();
377   Операция — Ar << NumNames
379   Если (NumNames == 0)
381     Возвращает Ar
385   Объявляет — TMap<FName, uint32> NameToIndex;
386   Объявляет — TArray<FString> UniqueNames;
387   Объявляет — TArray<uint32> NameIndices;
388   Вызывает NameIndices.Init(0, NumNames)
390   Цикл — for (uint32 Index = 0; Index < NumNames; ++Index)
392     Объявляет — const FName Name = Names[Index];
393     Если (const uint32* Found = NameToIndex.Find(Name))
395       Записывает в NameIndices[Index] значение *Found
397     Иначе
399       Записывает в NameIndices[Index] значение UniqueNames.Num()
400       Вызывает NameToIndex.Add(Name, UniqueNames.Num())
401       Вызывает UniqueNames.Emplace(Name.ToString())
406   Объявляет — uint32 NumUniqueNames = UniqueNames.Num();
407   Операция — Ar << NumUniqueNames
409   Цикл — for (uint32 Index = 0; Index < NumUniqueNames; ++Index)
411     Операция — Ar << UniqueNames[Index]
415   Если (NumUniqueNames == 1 || NumUniqueNames == NumNames)
417     Возвращает Ar
421   Объявляет — EIndexSize IndexSize = (NumUniqueNames <= MAX_uint8) ? EIndexSize::U8 : (NumUniqueNames <= MAX_uint16) ? EIndexSize::U16 : EIndexSize::U32;
422   Операция — Ar << IndexSize
425   Цикл — for (uint32 Index = 0; Index < NumNames; ++Index)
427     Если (IndexSize == EIndexSize::U8)
429       Объявляет — uint8 v = static_cast<uint8>(NameIndices[Index]);
430       Операция — Ar << v
432     Иначе
432       Если (IndexSize == EIndexSize::U16)
434         Объявляет — uint16 v = static_cast<uint16>(NameIndices[Index]);
435         Операция — Ar << v
437       Иначе
439         Операция — Ar << NameIndices[Index]
444 Возвращает Ar
```

<a id="sym-1464703"></a>

## operator <<

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 449 · function

```
TEnableIf<TIsBulkSerializable<T>::Value,FArchive>::Type & operator <<(FArchive & Ar,TMeshAttributeArrayBase<T> & Array)
```

Границы Ctags · строки 449–474

```
451 Если (Ar.IsLoading() && Ar.CustomVer(FReleaseObjectVersion::GUID) != FReleaseObjectVersion::MeshDescriptionNewFormat && Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::MeshDescriptionNewFormat)
455   Записывает в Array.Extent значение 1
457 Иначе
459   Операция — Ar << Array.Extent
462 Если ( Ar.IsLoading() && Ar.CustomVer( FReleaseObjectVersion::GUID ) < FReleaseObjectVersion::MeshDescriptionNewSerialization )
465   Операция — Ar << Array.Container
467 Иначе
470   Вызывает Array.Container.BulkSerialize( Ar )
473 Возвращает Ar
```

<a id="sym-1464704"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 491 · prototype

```
ENUM_CLASS_FLAGS(EMeshAttributeFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1464705"></a>

## FMeshAttributeArraySetBase::FMeshAttributeArraySetBase

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 510 · function

```
FMeshAttributeArraySetBase::FMeshAttributeArraySetBase(const uint32 InType,const EMeshAttributeFlags InFlags,const int32 InNumberOfElements,const uint32 InExtent)
```

AST · строки 510–515

```
511 Инициализирует — : Type(InType), Extent(InExtent), NumElements(InNumberOfElements), Flags(InFlags)
515 Пустое тело функции.
```

<a id="sym-1464706"></a>

## FMeshAttributeArraySetBase::~FMeshAttributeArraySetBase

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 518 · prototype

```
FMeshAttributeArraySetBase::~FMeshAttributeArraySetBase()
```

Явное объявление · строки 518–518

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1464707"></a>

## FMeshAttributeArraySetBase::Clone

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 519 · prototype

```
TUniquePtr<FMeshAttributeArraySetBase> FMeshAttributeArraySetBase::Clone() const
```

Явное объявление · строки 519–519

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1464708"></a>

## FMeshAttributeArraySetBase::Insert

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 520 · prototype

```
void FMeshAttributeArraySetBase::Insert(const int32 Index)
```

Явное объявление · строки 520–520

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1464709"></a>

## FMeshAttributeArraySetBase::Remove

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 521 · prototype

```
void FMeshAttributeArraySetBase::Remove(const int32 Index)
```

Явное объявление · строки 521–521

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1464710"></a>

## FMeshAttributeArraySetBase::Initialize

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 522 · prototype

```
void FMeshAttributeArraySetBase::Initialize(const int32 Count)
```

Явное объявление · строки 522–522

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1464711"></a>

## FMeshAttributeArraySetBase::SetNumElements

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 523 · prototype

```
void FMeshAttributeArraySetBase::SetNumElements(const int32 Count)
```

Явное объявление · строки 523–523

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1464712"></a>

## FMeshAttributeArraySetBase::GetHash

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 524 · prototype

```
uint32 FMeshAttributeArraySetBase::GetHash() const
```

Явное объявление · строки 524–524

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1464713"></a>

## FMeshAttributeArraySetBase::Serialize

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 525 · prototype

```
void FMeshAttributeArraySetBase::Serialize(FArchive & Ar)
```

Явное объявление · строки 525–525

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1464714"></a>

## FMeshAttributeArraySetBase::Remap

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 526 · prototype

```
void FMeshAttributeArraySetBase::Remap(const TSparseArray<int32> & IndexRemap)
```

Явное объявление · строки 526–526

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1464715"></a>

## FMeshAttributeArraySetBase::GetNumIndices

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 529 · prototype

```
int32 FMeshAttributeArraySetBase::GetNumIndices() const
```

Явное объявление · строки 529–529

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1464716"></a>

## FMeshAttributeArraySetBase::SetNumIndices

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 531 · prototype

```
void FMeshAttributeArraySetBase::SetNumIndices(const int32 NumIndices)
```

Явное объявление · строки 531–531

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1464717"></a>

## FMeshAttributeArraySetBase::InsertIndex

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 533 · prototype

```
void FMeshAttributeArraySetBase::InsertIndex(const int32 Index)
```

Явное объявление · строки 533–533

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1464718"></a>

## FMeshAttributeArraySetBase::RemoveIndex

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 535 · prototype

```
void FMeshAttributeArraySetBase::RemoveIndex(const int32 Index)
```

Явное объявление · строки 535–535

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1464719"></a>

## FMeshAttributeArraySetBase::GetNumChannels

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 537 · prototype

```
int32 FMeshAttributeArraySetBase::GetNumChannels() const
```

Явное объявление · строки 537–537

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1464720"></a>

## FMeshAttributeArraySetBase::SetNumChannels

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 538 · prototype

```
void FMeshAttributeArraySetBase::SetNumChannels(const int32 NumChannels)
```

Явное объявление · строки 538–538

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1464721"></a>

## FMeshAttributeArraySetBase::InsertChannel

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 539 · prototype

```
void FMeshAttributeArraySetBase::InsertChannel(const int32 Index)
```

Явное объявление · строки 539–539

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1464722"></a>

## FMeshAttributeArraySetBase::RemoveChannel

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 540 · prototype

```
void FMeshAttributeArraySetBase::RemoveChannel(const int32 Index)
```

Явное объявление · строки 540–540

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1464723"></a>

## FMeshAttributeArraySetBase::HasType

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 544 · function

```
bool FMeshAttributeArraySetBase::HasType() const
```

AST · строки 544–547

```
546 Возвращает TTupleIndex<T, AttributeTypes>::Value == Type
```

<a id="sym-1464724"></a>

## FMeshAttributeArraySetBase::GetType

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 550 · function

```
uint32 FMeshAttributeArraySetBase::GetType() const
```

AST · строки 550–550

```
550 Возвращает Type
```

<a id="sym-1464725"></a>

## FMeshAttributeArraySetBase::GetExtent

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 553 · function

```
uint32 FMeshAttributeArraySetBase::GetExtent() const
```

AST · строки 553–553

```
553 Возвращает Extent
```

<a id="sym-1464726"></a>

## FMeshAttributeArraySetBase::GetFlags

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 556 · function

```
EMeshAttributeFlags FMeshAttributeArraySetBase::GetFlags() const
```

AST · строки 556–556

```
556 Возвращает Flags
```

<a id="sym-1464727"></a>

## FMeshAttributeArraySetBase::SetFlags

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 559 · function

```
void FMeshAttributeArraySetBase::SetFlags(const EMeshAttributeFlags InFlags)
```

Выполняет присваивание Flags из InFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 559–559

```
559 Записывает в Flags значение InFlags
```

<a id="sym-1464728"></a>

## FMeshAttributeArraySetBase::GetNumElements

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 562 · function

```
int32 FMeshAttributeArraySetBase::GetNumElements() const
```

AST · строки 562–562

```
562 Возвращает NumElements
```

<a id="sym-1464729"></a>

## TMeshAttributeArraySet::TMeshAttributeArraySet

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 591 · function

```
TMeshAttributeArraySet::TMeshAttributeArraySet(const int32 Extent=1)
```

AST · строки 591–593

```
592 Инициализирует — : Super(TTupleIndex<AttributeType, AttributeTypes>::Value, EMeshAttributeFlags::None, 0, Extent)
593 Пустое тело функции.
```

<a id="sym-1464730"></a>

## TMeshAttributeArraySet::TMeshAttributeArraySet

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 595 · function

```
TMeshAttributeArraySet::TMeshAttributeArraySet(const int32 NumberOfChannels,const AttributeType & InDefaultValue,const EMeshAttributeFlags InFlags,const int32 InNumberOfElements,const uint32 Extent)
```

AST · строки 595–600

```
596 Инициализирует — : Super(TTupleIndex<AttributeType, AttributeTypes>::Value, InFlags, InNumberOfElements, Extent), DefaultValue(InDefaultValue)
599 Вызывает SetNumChannels(NumberOfChannels)
```

<a id="sym-1464731"></a>

## TMeshAttributeArraySet::Clone

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 603 · function

```
TUniquePtr<FMeshAttributeArraySetBase> TMeshAttributeArraySet::Clone() const
```

AST · строки 603–606

```
605 Возвращает MakeUnique<TMeshAttributeArraySet>(*this)
```

<a id="sym-1464732"></a>

## TMeshAttributeArraySet::Insert

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 609 · function

```
void TMeshAttributeArraySet::Insert(const int32 Index)
```

AST · строки 609–617

```
611 Перебор — for (TMeshAttributeArrayBase<AttributeType>& ArrayForChannel : ArrayForChannels)
613   Вызывает ArrayForChannel.Insert(Index, DefaultValue)
616 Записывает в NumElements значение FMath::Max(NumElements, Index + 1)
```

<a id="sym-1464733"></a>

## TMeshAttributeArraySet::Remove

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 620 · function

```
void TMeshAttributeArraySet::Remove(const int32 Index)
```

AST · строки 620–626

```
622 Перебор — for (TMeshAttributeArrayBase<AttributeType>& ArrayForChannel : ArrayForChannels)
624   Вызывает ArrayForChannel.SetToDefault(Index, DefaultValue)
```

<a id="sym-1464734"></a>

## TMeshAttributeArraySet::Initialize

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 629 · function

```
void TMeshAttributeArraySet::Initialize(const int32 Count)
```

AST · строки 629–636

```
631 Записывает в NumElements значение Count
632 Перебор — for (TMeshAttributeArrayBase<AttributeType>& ArrayForChannel : ArrayForChannels)
634   Вызывает ArrayForChannel.Initialize(Count, DefaultValue)
```

<a id="sym-1464735"></a>

## TMeshAttributeArraySet::SetNumElements

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 639 · function

```
void TMeshAttributeArraySet::SetNumElements(const int32 Count)
```

AST · строки 639–646

```
641 Записывает в NumElements значение Count
642 Перебор — for (TMeshAttributeArrayBase<AttributeType>& ArrayForChannel : ArrayForChannels)
644   Вызывает ArrayForChannel.SetNum(Count, DefaultValue)
```

<a id="sym-1464736"></a>

## TMeshAttributeArraySet::GetHash

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 648 · function

```
uint32 TMeshAttributeArraySet::GetHash() const
```

AST · строки 648–656

```
650 Объявляет — uint32 CrcResult = 0;
651 Перебор — for (const TMeshAttributeArrayBase<AttributeType>& ArrayForChannel : ArrayForChannels)
653   Записывает в CrcResult значение ArrayForChannel.GetHash(CrcResult)
655 Возвращает CrcResult
```

<a id="sym-1464737"></a>

## TMeshAttributeArraySet::Serialize

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 659 · function

```
void TMeshAttributeArraySet::Serialize(FArchive & Ar)
```

AST · строки 659–662

```
661 Операция — Ar << (*this)
```

<a id="sym-1464738"></a>

## TMeshAttributeArraySet::Remap

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 665 · function

```
void TMeshAttributeArraySet::Remap(const TSparseArray<int32> & IndexRemap)
```

AST · строки 665–672

```
667 Перебор — for (TMeshAttributeArrayBase<AttributeType>& ArrayForChannel : ArrayForChannels)
669   Вызывает ArrayForChannel.Remap(IndexRemap, DefaultValue)
670   Записывает в NumElements значение ArrayForChannel.Num()
```

<a id="sym-1464739"></a>

## TMeshAttributeArraySet::GetNumIndices

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 675 · function

```
int32 TMeshAttributeArraySet::GetNumIndices() const
```

Возвращает результат GetNumChannels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 675–675

```
675 Возвращает GetNumChannels()
```

<a id="sym-1464740"></a>

## TMeshAttributeArraySet::GetNumChannels

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 678 · function

```
int32 TMeshAttributeArraySet::GetNumChannels() const
```

Возвращает результат ArrayForChannels.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 678–678

```
678 Возвращает ArrayForChannels.Num()
```

<a id="sym-1464741"></a>

## TMeshAttributeArraySet::SetNumIndices

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 681 · function

```
void TMeshAttributeArraySet::SetNumIndices(const int32 NumIndices)
```

Передаёт управление SetNumChannels с аргументами NumIndices. Сам вызов записан как отдельная инструкция.

AST · строки 681–681

```
681 Вызывает SetNumChannels(NumIndices)
```

<a id="sym-1464742"></a>

## TMeshAttributeArraySet::SetNumChannels

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 684 · function

```
void TMeshAttributeArraySet::SetNumChannels(const int32 NumChannels)
```

AST · строки 684–697

```
686 Если (NumChannels < ArrayForChannels.Num())
688   Вызывает ArrayForChannels.SetNum(NumChannels)
689   Завершает вызов без значения
692 Цикл с условием — while (ArrayForChannels.Num() < NumChannels)
694   Объявляет — TMeshAttributeArrayBase<AttributeType>& Array = ArrayForChannels.Emplace_GetRef(Extent);
695   Вызывает Array.Initialize(NumElements, DefaultValue)
```

<a id="sym-1464743"></a>

## TMeshAttributeArraySet::InsertIndex

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 700 · function

```
void TMeshAttributeArraySet::InsertIndex(const int32 Index)
```

Передаёт управление InsertChannel с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 700–703

```
702 Вызывает InsertChannel(Index)
```

<a id="sym-1464744"></a>

## TMeshAttributeArraySet::InsertChannel

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 706 · function

```
void TMeshAttributeArraySet::InsertChannel(const int32 Index)
```

AST · строки 706–710

```
708 Объявляет — TMeshAttributeArrayBase<AttributeType>& Array = ArrayForChannels.EmplaceAt_GetRef(Index, Extent);
709 Вызывает Array.Initialize(NumElements, DefaultValue)
```

<a id="sym-1464745"></a>

## TMeshAttributeArraySet::RemoveIndex

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 713 · function

```
void TMeshAttributeArraySet::RemoveIndex(const int32 Index)
```

Передаёт управление RemoveChannel с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 713–716

```
715 Вызывает RemoveChannel(Index)
```

<a id="sym-1464746"></a>

## TMeshAttributeArraySet::RemoveChannel

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 719 · function

```
void TMeshAttributeArraySet::RemoveChannel(const int32 Index)
```

Передаёт управление ArrayForChannels.RemoveAt с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 719–722

```
721 Вызывает ArrayForChannels.RemoveAt(Index)
```

<a id="sym-1464747"></a>

## TMeshAttributeArraySet::GetArrayForIndex

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 726 · function

```
const TMeshAttributeArrayBase<AttributeType> & TMeshAttributeArraySet::GetArrayForIndex(const int32 Index) const
```

Границы Ctags · строки 726–726

```
726 Возвращает ArrayForChannels[ Index ]
```

<a id="sym-1464748"></a>

## TMeshAttributeArraySet::GetArrayForIndex

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 728 · function

```
TMeshAttributeArrayBase<AttributeType> & TMeshAttributeArraySet::GetArrayForIndex(const int32 Index)
```

Границы Ctags · строки 728–728

```
728 Возвращает ArrayForChannels[ Index ]
```

<a id="sym-1464749"></a>

## TMeshAttributeArraySet::GetArrayForChannel

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 731 · function

```
const TMeshAttributeArrayBase<AttributeType> & TMeshAttributeArraySet::GetArrayForChannel(const int32 Index) const
```

Границы Ctags · строки 731–731

```
731 Возвращает ArrayForChannels[ Index ]
```

<a id="sym-1464750"></a>

## TMeshAttributeArraySet::GetArrayForChannel

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 732 · function

```
TMeshAttributeArrayBase<AttributeType> & TMeshAttributeArraySet::GetArrayForChannel(const int32 Index)
```

Границы Ctags · строки 732–732

```
732 Возвращает ArrayForChannels[ Index ]
```

<a id="sym-1464751"></a>

## TMeshAttributeArraySet::GetDefaultValue

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 735 · function

```
AttributeType TMeshAttributeArraySet::GetDefaultValue() const
```

AST · строки 735–735

```
735 Возвращает DefaultValue
```

<a id="sym-1464752"></a>

## operator <<

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 738 · function

```
FArchive & operator <<(FArchive & Ar,TMeshAttributeArraySet & AttributeArraySet)
```

Границы Ctags · строки 738–746

```
740 Операция — Ar << AttributeArraySet.NumElements
741 Операция — Ar << AttributeArraySet.ArrayForChannels
742 Операция — Ar << AttributeArraySet.DefaultValue
743 Операция — Ar << AttributeArraySet.Flags
745 Возвращает Ar
```

<a id="sym-1464753"></a>

## TMeshUnboundedAttributeArraySet::TMeshUnboundedAttributeArraySet

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 767 · function

```
TMeshUnboundedAttributeArraySet::TMeshUnboundedAttributeArraySet()
```

AST · строки 767–769

```
768 Инициализирует — : Super(TTupleIndex<AttributeType, AttributeTypes>::Value, EMeshAttributeFlags::None, 0, 0)
769 Пустое тело функции.
```

<a id="sym-1464754"></a>

## TMeshUnboundedAttributeArraySet::TMeshUnboundedAttributeArraySet

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 771 · function

```
TMeshUnboundedAttributeArraySet::TMeshUnboundedAttributeArraySet(const int32 NumberOfChannels,const AttributeType & InDefaultValue,const EMeshAttributeFlags InFlags,const int32 InNumberOfElements)
```

AST · строки 771–776

```
772 Инициализирует — : Super(TTupleIndex<AttributeType, AttributeTypes>::Value, InFlags, InNumberOfElements, 0), DefaultValue(InDefaultValue)
775 Вызывает SetNumChannels(NumberOfChannels)
```

<a id="sym-1464755"></a>

## TMeshUnboundedAttributeArraySet::Clone

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 779 · function

```
TUniquePtr<FMeshAttributeArraySetBase> TMeshUnboundedAttributeArraySet::Clone() const
```

AST · строки 779–782

```
781 Возвращает MakeUnique<TMeshUnboundedAttributeArraySet>(*this)
```

<a id="sym-1464756"></a>

## TMeshUnboundedAttributeArraySet::Insert

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 785 · function

```
void TMeshUnboundedAttributeArraySet::Insert(const int32 Index)
```

AST · строки 785–793

```
787 Перебор — for (TAttributeArrayContainer<AttributeType>& ArrayForChannel : ArrayForChannels)
789   Вызывает ArrayForChannel.Insert(Index, DefaultValue)
792 Записывает в NumElements значение FMath::Max(NumElements, Index + 1)
```

<a id="sym-1464757"></a>

## TMeshUnboundedAttributeArraySet::Remove

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 796 · function

```
void TMeshUnboundedAttributeArraySet::Remove(const int32 Index)
```

AST · строки 796–802

```
798 Перебор — for (TAttributeArrayContainer<AttributeType>& ArrayForChannel : ArrayForChannels)
800   Вызывает ArrayForChannel.SetToDefault(Index, DefaultValue)
```

<a id="sym-1464758"></a>

## TMeshUnboundedAttributeArraySet::Initialize

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 805 · function

```
void TMeshUnboundedAttributeArraySet::Initialize(const int32 Count)
```

AST · строки 805–812

```
807 Записывает в NumElements значение Count
808 Перебор — for (TAttributeArrayContainer<AttributeType>& ArrayForChannel : ArrayForChannels)
810   Вызывает ArrayForChannel.Initialize(Count, DefaultValue)
```

<a id="sym-1464759"></a>

## TMeshUnboundedAttributeArraySet::SetNumElements

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 815 · function

```
void TMeshUnboundedAttributeArraySet::SetNumElements(const int32 Count)
```

AST · строки 815–822

```
817 Записывает в NumElements значение Count
818 Перебор — for (TAttributeArrayContainer<AttributeType>& ArrayForChannel : ArrayForChannels)
820   Вызывает ArrayForChannel.SetNum(Count, DefaultValue)
```

<a id="sym-1464760"></a>

## TMeshUnboundedAttributeArraySet::GetHash

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 824 · function

```
uint32 TMeshUnboundedAttributeArraySet::GetHash() const
```

AST · строки 824–832

```
826 Объявляет — uint32 CrcResult = 0;
827 Перебор — for (const TAttributeArrayContainer<AttributeType>& ArrayForChannel : ArrayForChannels)
829   Записывает в CrcResult значение ArrayForChannel.GetHash(CrcResult)
831 Возвращает CrcResult
```

<a id="sym-1464761"></a>

## TMeshUnboundedAttributeArraySet::Serialize

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 835 · function

```
void TMeshUnboundedAttributeArraySet::Serialize(FArchive & Ar)
```

AST · строки 835–838

```
837 Операция — Ar << (*this)
```

<a id="sym-1464762"></a>

## TMeshUnboundedAttributeArraySet::Remap

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 841 · function

```
void TMeshUnboundedAttributeArraySet::Remap(const TSparseArray<int32> & IndexRemap)
```

AST · строки 841–848

```
843 Перебор — for (TAttributeArrayContainer<AttributeType>& ArrayForChannel : ArrayForChannels)
845   Вызывает ArrayForChannel.Remap(IndexRemap, DefaultValue)
846   Записывает в NumElements значение ArrayForChannel.Num()
```

<a id="sym-1464763"></a>

## TMeshUnboundedAttributeArraySet::GetNumIndices

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 851 · function

```
int32 TMeshUnboundedAttributeArraySet::GetNumIndices() const
```

Возвращает результат GetNumChannels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 851–851

```
851 Возвращает GetNumChannels()
```

<a id="sym-1464764"></a>

## TMeshUnboundedAttributeArraySet::GetNumChannels

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 854 · function

```
int32 TMeshUnboundedAttributeArraySet::GetNumChannels() const
```

Возвращает результат ArrayForChannels.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 854–854

```
854 Возвращает ArrayForChannels.Num()
```

<a id="sym-1464765"></a>

## TMeshUnboundedAttributeArraySet::SetNumIndices

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 857 · function

```
void TMeshUnboundedAttributeArraySet::SetNumIndices(const int32 NumIndices)
```

Передаёт управление SetNumChannels с аргументами NumIndices. Сам вызов записан как отдельная инструкция.

AST · строки 857–857

```
857 Вызывает SetNumChannels(NumIndices)
```

<a id="sym-1464766"></a>

## TMeshUnboundedAttributeArraySet::SetNumChannels

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 860 · function

```
void TMeshUnboundedAttributeArraySet::SetNumChannels(const int32 NumChannels)
```

AST · строки 860–873

```
862 Если (NumChannels < ArrayForChannels.Num())
864   Вызывает ArrayForChannels.SetNum(NumChannels)
865   Завершает вызов без значения
868 Цикл с условием — while (ArrayForChannels.Num() < NumChannels)
870   Объявляет — TAttributeArrayContainer<AttributeType>& Array = ArrayForChannels.Emplace_GetRef(DefaultValue);
871   Вызывает Array.Initialize(NumElements, DefaultValue)
```

<a id="sym-1464767"></a>

## TMeshUnboundedAttributeArraySet::InsertIndex

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 876 · function

```
void TMeshUnboundedAttributeArraySet::InsertIndex(const int32 Index)
```

Передаёт управление InsertChannel с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 876–879

```
878 Вызывает InsertChannel(Index)
```

<a id="sym-1464768"></a>

## TMeshUnboundedAttributeArraySet::InsertChannel

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 882 · function

```
void TMeshUnboundedAttributeArraySet::InsertChannel(const int32 Index)
```

AST · строки 882–886

```
884 Объявляет — TAttributeArrayContainer<AttributeType>& Array = ArrayForChannels.EmplaceAt_GetRef(Index, DefaultValue);
885 Вызывает Array.Initialize(NumElements, DefaultValue)
```

<a id="sym-1464769"></a>

## TMeshUnboundedAttributeArraySet::RemoveIndex

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 889 · function

```
void TMeshUnboundedAttributeArraySet::RemoveIndex(const int32 Index)
```

Передаёт управление RemoveChannel с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 889–892

```
891 Вызывает RemoveChannel(Index)
```

<a id="sym-1464770"></a>

## TMeshUnboundedAttributeArraySet::RemoveChannel

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 895 · function

```
void TMeshUnboundedAttributeArraySet::RemoveChannel(const int32 Index)
```

Передаёт управление ArrayForChannels.RemoveAt с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 895–898

```
897 Вызывает ArrayForChannels.RemoveAt(Index)
```

<a id="sym-1464771"></a>

## TMeshUnboundedAttributeArraySet::GetArrayForChannel

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 901 · function

```
const TAttributeArrayContainer<AttributeType> & TMeshUnboundedAttributeArraySet::GetArrayForChannel(const int32 Index) const
```

Границы Ctags · строки 901–901

```
901 Возвращает ArrayForChannels[ Index ]
```

<a id="sym-1464772"></a>

## TMeshUnboundedAttributeArraySet::GetArrayForChannel

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 902 · function

```
TAttributeArrayContainer<AttributeType> & TMeshUnboundedAttributeArraySet::GetArrayForChannel(const int32 Index)
```

Границы Ctags · строки 902–902

```
902 Возвращает ArrayForChannels[ Index ]
```

<a id="sym-1464773"></a>

## TMeshUnboundedAttributeArraySet::GetDefaultValue

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 905 · function

```
AttributeType TMeshUnboundedAttributeArraySet::GetDefaultValue() const
```

AST · строки 905–905

```
905 Возвращает DefaultValue
```

<a id="sym-1464774"></a>

## operator <<

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 908 · function

```
FArchive & operator <<(FArchive & Ar,TMeshUnboundedAttributeArraySet & AttributeArraySet)
```

Границы Ctags · строки 908–916

```
910 Операция — Ar << AttributeArraySet.NumElements
911 Операция — Ar << AttributeArraySet.ArrayForChannels
912 Операция — Ar << AttributeArraySet.DefaultValue
913 Операция — Ar << AttributeArraySet.Flags
915 Возвращает Ar
```

<a id="sym-1464775"></a>

## TMeshAttributesRef::TMeshAttributesRef

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1033 · function

```
TMeshAttributesRef::TMeshAttributesRef(BaseArrayType * InArrayPtr=nullptr,uint32 InExtent=1)
```

AST · строки 1033–1035

```
1034 Инициализирует — : ArrayPtr(InArrayPtr)
1035 Пустое тело функции.
```

<a id="sym-1464776"></a>

## TMeshAttributesRef::TMeshAttributesRef

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1042 · function

```
TMeshAttributesRef::TMeshAttributesRef(const TMeshAttributesRef<ElementIDType,SrcAttributeType> & InRef)
```

AST · строки 1042–1044

```
1043 Инициализирует — : ArrayPtr(InRef.ArrayPtr)
1044 Пустое тело функции.
```

<a id="sym-1464777"></a>

## TMeshAttributesRef::TMeshAttributesRef

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1049 · function

```
TMeshAttributesRef::TMeshAttributesRef(const TMeshAttributesRef<int32,AttributeType> & InRef)
```

AST · строки 1049–1051

```
1050 Инициализирует — : ArrayPtr(InRef.ArrayPtr)
1051 Пустое тело функции.
```

<a id="sym-1464778"></a>

## TMeshAttributesRef::TMeshAttributesRef

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1060 · function

```
TMeshAttributesRef::TMeshAttributesRef(const TMeshAttributesRef<int32,SrcAttributeType> & InRef)
```

AST · строки 1060–1062

```
1061 Инициализирует — : ArrayPtr(InRef.ArrayPtr)
1062 Пустое тело функции.
```

<a id="sym-1464779"></a>

## TMeshAttributesRef::operator []

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1066 · function

```
AttributeType & TMeshAttributesRef::operator [](const ElementIDType ElementID) const
```

Границы Ctags · строки 1066–1069

```
1068 Возвращает static_cast<ArrayType*>(ArrayPtr)->GetArrayForChannel(0).GetElementBase(ElementID.GetValue())[0]
```

<a id="sym-1464780"></a>

## TMeshAttributesRef::Get

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1073 · function

```
AttributeType TMeshAttributesRef::Get(const ElementIDType ElementID,const int32 Channel=0) const
```

AST · строки 1073–1076

```
1075 Возвращает static_cast<ArrayType*>(ArrayPtr)->GetArrayForChannel(Channel).GetElementBase(ElementID.GetValue())[0]
```

<a id="sym-1464781"></a>

## TMeshAttributesRef::operator []

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1078 · function

```
AttributeType & TMeshAttributesRef::operator [](int32 ElementIndex) const
```

Границы Ctags · строки 1078–1081

```
1080 Возвращает static_cast<ArrayType*>(ArrayPtr)->GetArrayForChannel(0).GetElementBase(ElementIndex)[0]
```

<a id="sym-1464782"></a>

## TMeshAttributesRef::Get

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1083 · function

```
AttributeType TMeshAttributesRef::Get(int32 ElementIndex,const int32 Channel=0) const
```

AST · строки 1083–1086

```
1085 Возвращает static_cast<ArrayType*>(ArrayPtr)->GetArrayForChannel(Channel).GetElementBase(ElementIndex)[0]
```

<a id="sym-1464783"></a>

## TMeshAttributesRef::GetArrayView

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1088 · function

```
TArrayView<AttributeType> TMeshAttributesRef::GetArrayView(int32 ElementIndex,const int32 Channel=0) const
```

AST · строки 1088–1091

```
1090 Возвращает TArrayView<AttributeType>(static_cast<ArrayType*>(ArrayPtr)->GetArrayForChannel(Channel).GetElementBase(ElementIndex), 1)
```

<a id="sym-1464784"></a>

## TMeshAttributesRef::GetRawArray

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1093 · function

```
TArrayView<AttributeType> TMeshAttributesRef::GetRawArray(const int32 AttributeChannel=0) const
```

AST · строки 1093–1102

```
1095 Если (ArrayPtr == nullptr || GetNumElements() == 0)
1097   Возвращает TArrayView<AttributeType>()
1100 Объявляет — AttributeType* Element = static_cast<ArrayType*>(ArrayPtr)->GetArrayForChannel(AttributeChannel).GetElementBase(0);
1101 Возвращает TArrayView<AttributeType>(Element, GetNumElements())
```

<a id="sym-1464785"></a>

## TMeshAttributesRef::IsValid

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1105 · function

```
bool TMeshAttributesRef::IsValid() const
```

AST · строки 1105–1105

```
1105 Возвращает (ArrayPtr != nullptr)
```

<a id="sym-1464786"></a>

## TMeshAttributesRef::GetDefaultValue

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1108 · function

```
AttributeType TMeshAttributesRef::GetDefaultValue() const
```

AST · строки 1108–1108

```
1108 Возвращает static_cast<ArrayType*>(ArrayPtr)->GetDefaultValue()
```

<a id="sym-1464787"></a>

## TMeshAttributesRef::GetNumIndices

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1111 · function

```
int32 TMeshAttributesRef::GetNumIndices() const
```

AST · строки 1111–1114

```
1113 Возвращает static_cast<ArrayType*>(ArrayPtr)->ArrayType::GetNumChannels()
```

<a id="sym-1464788"></a>

## TMeshAttributesRef::GetNumChannels

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1117 · function

```
int32 TMeshAttributesRef::GetNumChannels() const
```

AST · строки 1117–1120

```
1119 Возвращает static_cast<ArrayType*>(ArrayPtr)->ArrayType::GetNumChannels()
```

<a id="sym-1464789"></a>

## TMeshAttributesRef::GetNumElements

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1123 · function

```
int32 TMeshAttributesRef::GetNumElements() const
```

Возвращает результат ArrayPtr->GetNumElements без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1123–1126

```
1125 Возвращает ArrayPtr->GetNumElements()
```

<a id="sym-1464790"></a>

## TMeshAttributesRef::GetFlags

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1129 · function

```
EMeshAttributeFlags TMeshAttributesRef::GetFlags() const
```

Возвращает результат ArrayPtr->GetFlags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1129–1129

```
1129 Возвращает ArrayPtr->GetFlags()
```

<a id="sym-1464791"></a>

## TMeshAttributesRef::GetExtent

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1132 · function

```
uint32 TMeshAttributesRef::GetExtent() const
```

AST · строки 1132–1132

```
1132 Возвращает 1
```

<a id="sym-1464792"></a>

## TMeshAttributesRef::Set

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1136 · function

```
void TMeshAttributesRef::Set(const ElementIDType ElementID,const AttributeType & Value) const
```

AST · строки 1136–1139

```
1138 Записывает в static_cast<ArrayType*>(ArrayPtr)->GetArrayForChannel(0).GetElementBase(ElementID.GetValue())[0] значение Value
```

<a id="sym-1464793"></a>

## TMeshAttributesRef::Set

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1143 · function

```
void TMeshAttributesRef::Set(const ElementIDType ElementID,const int32 Channel,const AttributeType & Value) const
```

AST · строки 1143–1146

```
1145 Записывает в static_cast<ArrayType*>(ArrayPtr)->GetArrayForChannel(Channel).GetElementBase(ElementID.GetValue())[0] значение Value
```

<a id="sym-1464794"></a>

## TMeshAttributesRef::Set

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1148 · function

```
void TMeshAttributesRef::Set(int32 ElementIndex,const AttributeType & Value) const
```

AST · строки 1148–1151

```
1150 Записывает в static_cast<ArrayType*>(ArrayPtr)->GetArrayForChannel(0).GetElementBase(ElementIndex)[0] значение Value
```

<a id="sym-1464795"></a>

## TMeshAttributesRef::Set

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1153 · function

```
void TMeshAttributesRef::Set(int32 ElementIndex,const int32 Channel,const AttributeType & Value) const
```

AST · строки 1153–1156

```
1155 Записывает в static_cast<ArrayType*>(ArrayPtr)->GetArrayForChannel(Channel).GetElementBase(ElementIndex)[0] значение Value
```

<a id="sym-1464796"></a>

## TMeshAttributesRef::SetArrayView

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1158 · function

```
void TMeshAttributesRef::SetArrayView(int32 ElementIndex,TArrayView<const AttributeType> Value) const
```

AST · строки 1158–1162

```
1160 Вызывает check(Value.Num() == 1)
1161 Записывает в static_cast<ArrayType*>(ArrayPtr)->GetArrayForChannel(0).GetElementBase(ElementIndex)[0] значение Value[0]
```

<a id="sym-1464797"></a>

## TMeshAttributesRef::SetArrayView

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1164 · function

```
void TMeshAttributesRef::SetArrayView(int32 ElementIndex,const int32 Channel,TArrayView<const AttributeType> Value) const
```

AST · строки 1164–1168

```
1166 Вызывает check(Value.Num() == 1)
1167 Записывает в static_cast<ArrayType*>(ArrayPtr)->GetArrayForChannel(Channel).GetElementBase(ElementIndex)[0] значение Value[0]
```

<a id="sym-1464798"></a>

## TMeshAttributesRef::Copy

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1171 · prototype

```
void TMeshAttributesRef::Copy(TMeshAttributesRef<ElementIDType,const AttributeType> Src,const int32 DestChannel=0,const int32 SrcChannel=0)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464805)

Комментарий исходника

```
Copies the given attribute array and channel to this channel
```

<a id="sym-1464799"></a>

## TMeshAttributesRef::SetNumIndices

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1174 · function

```
void TMeshAttributesRef::SetNumIndices(const int32 NumChannels) const
```

AST · строки 1174–1177

```
1176 Вызывает static_cast<ArrayType*>(ArrayPtr)->ArrayType::SetNumChannels(NumChannels)
```

<a id="sym-1464800"></a>

## TMeshAttributesRef::SetNumChannels

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1180 · function

```
void TMeshAttributesRef::SetNumChannels(const int32 NumChannels) const
```

AST · строки 1180–1183

```
1182 Вызывает static_cast<ArrayType*>(ArrayPtr)->ArrayType::SetNumChannels(NumChannels)
```

<a id="sym-1464801"></a>

## TMeshAttributesRef::InsertIndex

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1186 · function

```
void TMeshAttributesRef::InsertIndex(const int32 Index) const
```

AST · строки 1186–1189

```
1188 Вызывает static_cast<ArrayType*>(ArrayPtr)->ArrayType::InsertChannel(Index)
```

<a id="sym-1464802"></a>

## TMeshAttributesRef::InsertChannel

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1192 · function

```
void TMeshAttributesRef::InsertChannel(const int32 Channel) const
```

AST · строки 1192–1195

```
1194 Вызывает static_cast<ArrayType*>(ArrayPtr)->ArrayType::InsertChannel(Channel)
```

<a id="sym-1464803"></a>

## TMeshAttributesRef::RemoveIndex

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1198 · function

```
void TMeshAttributesRef::RemoveIndex(const int32 Index) const
```

AST · строки 1198–1201

```
1200 Вызывает static_cast<ArrayType*>(ArrayPtr)->ArrayType::RemoveChannel(Index)
```

<a id="sym-1464804"></a>

## TMeshAttributesRef::RemoveChannel

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1204 · function

```
void TMeshAttributesRef::RemoveChannel(const int32 Channel) const
```

AST · строки 1204–1207

```
1206 Вызывает static_cast<ArrayType*>(ArrayPtr)->ArrayType::RemoveChannel(Channel)
```

<a id="sym-1464805"></a>

## TMeshAttributesRef::Copy

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1214 · function

```
void TMeshAttributesRef::Copy(TMeshAttributesRef<ElementIDType,const AttributeType> Src,const int32 DestChannel,const int32 SrcChannel)
```

AST · строки 1214–1224

```
1216 Вызывает check(Src.IsValid())
1217 Объявляет — const TMeshAttributeArrayBase<AttributeType>& SrcArray = static_cast<const ArrayType*>(Src.ArrayPtr)->GetArrayForChannel(SrcChannel);
1218 Объявляет — TMeshAttributeArrayBase<AttributeType>& DestArray = static_cast<ArrayType*>(ArrayPtr)->GetArrayForChannel(DestChannel);
1219 Объявляет — const int32 Num = FMath::Min(SrcArray.Num(), DestArray.Num());
1220 Цикл — for (int32 Index = 0; Index < Num; Index++)
1222   Записывает в DestArray.GetElementBase(Index)[0] значение SrcArray.GetElementBase(Index)[0]
```

<a id="sym-1464806"></a>

## TMeshAttributesRef::TMeshAttributesRef

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1238 · function

```
TMeshAttributesRef::TMeshAttributesRef(BaseArrayType * InArrayPtr=nullptr,uint32 InExtent=1)
```

AST · строки 1238–1241

```
1239 Инициализирует — : ArrayPtr(InArrayPtr), Extent(InExtent)
1241 Пустое тело функции.
```

<a id="sym-1464807"></a>

## TMeshAttributesRef::TMeshAttributesRef

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1248 · function

```
TMeshAttributesRef::TMeshAttributesRef(const TMeshAttributesRef<ElementIDType,TArrayView<SrcAttributeType>> & InRef)
```

AST · строки 1248–1251

```
1249 Инициализирует — : ArrayPtr(InRef.ArrayPtr), Extent(InRef.Extent)
1251 Пустое тело функции.
```

<a id="sym-1464808"></a>

## TMeshAttributesRef::TMeshAttributesRef

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1256 · function

```
TMeshAttributesRef::TMeshAttributesRef(const TMeshAttributesRef<int32,TArrayView<AttributeType>> & InRef)
```

AST · строки 1256–1259

```
1257 Инициализирует — : ArrayPtr(InRef.ArrayPtr), Extent(InRef.Extent)
1259 Пустое тело функции.
```

<a id="sym-1464809"></a>

## TMeshAttributesRef::TMeshAttributesRef

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1268 · function

```
TMeshAttributesRef::TMeshAttributesRef(const TMeshAttributesRef<int32,TArrayView<SrcAttributeType>> & InRef)
```

AST · строки 1268–1271

```
1269 Инициализирует — : ArrayPtr(InRef.ArrayPtr), Extent(InRef.Extent)
1271 Пустое тело функции.
```

<a id="sym-1464810"></a>

## TMeshAttributesRef::operator []

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1276 · function

```
TArrayView<AttributeType> TMeshAttributesRef::operator [](const ElementIDType ElementID) const
```

AST · строки 1276–1287

```
1278 Если (Extent > 0)
1280   Объявляет — AttributeType* Element = static_cast<BoundedArrayType*>(ArrayPtr)->GetArrayForChannel(0).GetElementBase(ElementID.GetValue());
1281   Возвращает TArrayView<AttributeType>(Element, Extent)
1283 Иначе
1285   Возвращает static_cast<UnboundedArrayType*>(ArrayPtr)->GetArrayForChannel(0).Get(ElementID.GetValue())
```

<a id="sym-1464811"></a>

## TMeshAttributesRef::Get

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1291 · function

```
TArrayView<AttributeType> TMeshAttributesRef::Get(const ElementIDType ElementID,const int32 Channel=0) const
```

AST · строки 1291–1302

```
1293 Если (Extent > 0)
1295   Объявляет — AttributeType* Element = static_cast<BoundedArrayType*>(ArrayPtr)->GetArrayForChannel(Channel).GetElementBase(ElementID.GetValue());
1296   Возвращает TArrayView<AttributeType>(Element, Extent)
1298 Иначе
1300   Возвращает static_cast<UnboundedArrayType*>(ArrayPtr)->GetArrayForChannel(Channel).Get(ElementID.GetValue())
```

<a id="sym-1464812"></a>

## TMeshAttributesRef::operator []

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1304 · function

```
TArrayView<AttributeType> TMeshAttributesRef::operator [](int32 ElementIndex) const
```

AST · строки 1304–1315

```
1306 Если (Extent > 0)
1308   Объявляет — AttributeType* Element = static_cast<BoundedArrayType*>(ArrayPtr)->GetArrayForChannel(0).GetElementBase(ElementIndex);
1309   Возвращает TArrayView<AttributeType>(Element, Extent)
1311 Иначе
1313   Возвращает static_cast<UnboundedArrayType*>(ArrayPtr)->GetArrayForChannel(0).Get(ElementIndex)
```

<a id="sym-1464813"></a>

## TMeshAttributesRef::Get

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1317 · function

```
TArrayView<AttributeType> TMeshAttributesRef::Get(int32 ElementIndex,const int32 Channel=0) const
```

AST · строки 1317–1328

```
1319 Если (Extent > 0)
1321   Объявляет — AttributeType* Element = static_cast<BoundedArrayType*>(ArrayPtr)->GetArrayForChannel(Channel).GetElementBase(ElementIndex);
1322   Возвращает TArrayView<AttributeType>(Element, Extent)
1324 Иначе
1326   Возвращает static_cast<UnboundedArrayType*>(ArrayPtr)->GetArrayForChannel(Channel).Get(ElementIndex)
```

<a id="sym-1464814"></a>

## TMeshAttributesRef::GetArrayView

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1330 · function

```
TArrayView<AttributeType> TMeshAttributesRef::GetArrayView(int32 ElementIndex,const int32 Channel=0) const
```

AST · строки 1330–1340

```
1332 Если (Extent > 0)
1334   Возвращает TArrayView<AttributeType>(static_cast<BoundedArrayType*>(ArrayPtr)->GetArrayForChannel(Channel).GetElementBase(ElementIndex), Extent)
1336 Иначе
1338   Возвращает static_cast<UnboundedArrayType*>(ArrayPtr)->GetArrayForChannel(Channel).Get(ElementIndex)
```

<a id="sym-1464815"></a>

## TMeshAttributesRef::GetRawArray

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1342 · function

```
TArrayView<AttributeType> TMeshAttributesRef::GetRawArray(const int32 ChannelIndex=0) const
```

AST · строки 1342–1354

```
1345 Вызывает check(Extent > 0)
1347 Если (ArrayPtr == nullptr || GetNumElements() == 0)
1349   Возвращает TArrayView<AttributeType>()
1352 Объявляет — AttributeType* Element = static_cast<BoundedArrayType*>(ArrayPtr)->GetArrayForChannel(ChannelIndex).GetElementBase(0);
1353 Возвращает TArrayView<AttributeType>(Element, GetNumElements() * Extent)
```

<a id="sym-1464816"></a>

## TMeshAttributesRef::IsValid

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1357 · function

```
bool TMeshAttributesRef::IsValid() const
```

AST · строки 1357–1357

```
1357 Возвращает (ArrayPtr != nullptr)
```

<a id="sym-1464817"></a>

## TMeshAttributesRef::GetDefaultValue

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1360 · function

```
AttributeType TMeshAttributesRef::GetDefaultValue() const
```

AST · строки 1360–1360

```
1360 Возвращает static_cast<BoundedArrayType*>(ArrayPtr)->GetDefaultValue()
```

<a id="sym-1464818"></a>

## TMeshAttributesRef::GetNumIndices

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1363 · function

```
int32 TMeshAttributesRef::GetNumIndices() const
```

Возвращает результат ArrayPtr->GetNumChannels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1363–1366

```
1365 Возвращает ArrayPtr->GetNumChannels()
```

<a id="sym-1464819"></a>

## TMeshAttributesRef::GetNumChannels

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1369 · function

```
int32 TMeshAttributesRef::GetNumChannels() const
```

Возвращает результат ArrayPtr->GetNumChannels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1369–1372

```
1371 Возвращает ArrayPtr->GetNumChannels()
```

<a id="sym-1464820"></a>

## TMeshAttributesRef::GetNumElements

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1375 · function

```
int32 TMeshAttributesRef::GetNumElements() const
```

Возвращает результат ArrayPtr->GetNumElements без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1375–1378

```
1377 Возвращает ArrayPtr->GetNumElements()
```

<a id="sym-1464821"></a>

## TMeshAttributesRef::GetFlags

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1381 · function

```
EMeshAttributeFlags TMeshAttributesRef::GetFlags() const
```

Возвращает результат ArrayPtr->GetFlags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1381–1381

```
1381 Возвращает ArrayPtr->GetFlags()
```

<a id="sym-1464822"></a>

## TMeshAttributesRef::GetExtent

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1384 · function

```
uint32 TMeshAttributesRef::GetExtent() const
```

AST · строки 1384–1384

```
1384 Возвращает Extent
```

<a id="sym-1464823"></a>

## TMeshAttributesRef::Set

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1388 · function

```
void TMeshAttributesRef::Set(const ElementIDType ElementID,TArrayView<const AttributeType> Value) const
```

AST · строки 1388–1396

```
1390 Объявляет — TArrayView<AttributeType> Elements = Get(ElementID);
1391 Вызывает check(Value.Num() == Elements.Num())
1392 Цикл — for (uint32 Index = 0; Index < Extent; Index++)
1394   Записывает в Elements[Index] значение Value[Index]
```

<a id="sym-1464824"></a>

## TMeshAttributesRef::Set

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1400 · function

```
void TMeshAttributesRef::Set(const ElementIDType ElementID,const int32 Channel,TArrayView<const AttributeType> Value) const
```

AST · строки 1400–1408

```
1402 Объявляет — TArrayView<AttributeType> Elements = Get(ElementID, Channel);
1403 Вызывает check(Value.Num() == Elements.Num())
1404 Цикл — for (uint32 Index = 0; Index < Extent; Index++)
1406   Записывает в Elements[Index] значение Value[Index]
```

<a id="sym-1464825"></a>

## TMeshAttributesRef::Set

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1410 · function

```
void TMeshAttributesRef::Set(int32 ElementIndex,TArrayView<const AttributeType> Value) const
```

AST · строки 1410–1418

```
1412 Объявляет — TArrayView<AttributeType> Elements = Get(ElementIndex);
1413 Вызывает check(Value.Num() == Elements.Num())
1414 Цикл — for (uint32 Index = 0; Index < Extent; Index++)
1416   Записывает в Elements[Index] значение Value[Index]
```

<a id="sym-1464826"></a>

## TMeshAttributesRef::Set

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1420 · function

```
void TMeshAttributesRef::Set(int32 ElementIndex,const int32 Channel,TArrayView<const AttributeType> Value) const
```

AST · строки 1420–1428

```
1422 Объявляет — TArrayView<AttributeType> Elements = Get(ElementIndex, Channel);
1423 Вызывает check(Value.Num() == Elements.Num())
1424 Цикл — for (uint32 Index = 0; Index < Extent; Index++)
1426   Записывает в Elements[Index] значение Value[Index]
```

<a id="sym-1464827"></a>

## TMeshAttributesRef::SetArrayView

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1430 · function

```
void TMeshAttributesRef::SetArrayView(int32 ElementIndex,TArrayView<const AttributeType> Value) const
```

Передаёт управление Set с аргументами ElementIndex, Value. Сам вызов записан как отдельная инструкция.

AST · строки 1430–1433

```
1432 Вызывает Set(ElementIndex, Value)
```

<a id="sym-1464828"></a>

## TMeshAttributesRef::SetArrayView

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1435 · function

```
void TMeshAttributesRef::SetArrayView(int32 ElementIndex,const int32 Channel,TArrayView<const AttributeType> Value) const
```

Передаёт управление Set с аргументами ElementIndex, Channel, Value. Сам вызов записан как отдельная инструкция.

AST · строки 1435–1438

```
1437 Вызывает Set(ElementIndex, Channel, Value)
```

<a id="sym-1464829"></a>

## TMeshAttributesRef::Copy

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1441 · prototype

```
void TMeshAttributesRef::Copy(TMeshAttributesConstRef<ElementIDType,TArrayView<AttributeType>> Src,const int32 DestChannel=0,const int32 SrcChannel=0)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464836)

Комментарий исходника

```
Copies the given attribute array and index to this index
```

<a id="sym-1464830"></a>

## TMeshAttributesRef::SetNumIndices

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1444 · function

```
void TMeshAttributesRef::SetNumIndices(const int32 NumChannels) const
```

Передаёт управление ArrayPtr->SetNumChannels с аргументами NumChannels. Сам вызов записан как отдельная инструкция.

AST · строки 1444–1447

```
1446 Вызывает ArrayPtr->SetNumChannels(NumChannels)
```

<a id="sym-1464831"></a>

## TMeshAttributesRef::SetNumChannels

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1450 · function

```
void TMeshAttributesRef::SetNumChannels(const int32 NumChannels) const
```

Передаёт управление ArrayPtr->SetNumChannels с аргументами NumChannels. Сам вызов записан как отдельная инструкция.

AST · строки 1450–1453

```
1452 Вызывает ArrayPtr->SetNumChannels(NumChannels)
```

<a id="sym-1464832"></a>

## TMeshAttributesRef::InsertIndex

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1456 · function

```
void TMeshAttributesRef::InsertIndex(const int32 Index) const
```

Передаёт управление ArrayPtr->InsertChannel с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 1456–1459

```
1458 Вызывает ArrayPtr->InsertChannel(Index)
```

<a id="sym-1464833"></a>

## TMeshAttributesRef::InsertChannel

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1462 · function

```
void TMeshAttributesRef::InsertChannel(const int32 Channel) const
```

Передаёт управление ArrayPtr->InsertChannel с аргументами Channel. Сам вызов записан как отдельная инструкция.

AST · строки 1462–1465

```
1464 Вызывает ArrayPtr->InsertChannel(Channel)
```

<a id="sym-1464834"></a>

## TMeshAttributesRef::RemoveIndex

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1468 · function

```
void TMeshAttributesRef::RemoveIndex(const int32 Index) const
```

Передаёт управление ArrayPtr->RemoveChannel с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 1468–1471

```
1470 Вызывает ArrayPtr->RemoveChannel(Index)
```

<a id="sym-1464835"></a>

## TMeshAttributesRef::RemoveChannel

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1474 · function

```
void TMeshAttributesRef::RemoveChannel(const int32 Channel) const
```

Передаёт управление ArrayPtr->RemoveChannel с аргументами Channel. Сам вызов записан как отдельная инструкция.

AST · строки 1474–1477

```
1476 Вызывает ArrayPtr->RemoveChannel(Channel)
```

<a id="sym-1464836"></a>

## TMeshAttributesRef::Copy

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1485 · function

```
void TMeshAttributesRef::Copy(TMeshAttributesConstRef<ElementIDType,TArrayView<AttributeType>> Src,const int32 DestChannel,const int32 SrcChannel)
```

AST · строки 1485–1500

```
1487 Вызывает check(Extent > 0)
1488 Вызывает check(Src.IsValid())
1489 Вызывает check(Src.Extent == Extent)
1490 Объявляет — const TMeshAttributeArrayBase<AttributeType>& SrcArray = static_cast<const BoundedArrayType*>(Src.ArrayPtr)->GetArrayForChannel(SrcChannel);
1491 Объявляет — TMeshAttributeArrayBase<AttributeType>& DestArray = static_cast<BoundedArrayType*>(ArrayPtr)->GetArrayForChannel(DestChannel);
1492 Объявляет — const int32 Num = FMath::Min(SrcArray.Num(), DestArray.Num());
1493 Цикл — for (int32 Index = 0; Index < Num; Index++)
1495   Цикл — for (uint32 Count = 0; Count < Extent; Count++)
1497     Записывает в DestArray.GetElementBase(Index)[Count] значение SrcArray.GetElementBase(Index)[Count]
```

<a id="sym-1464837"></a>

## TMeshAttributesRef::TMeshAttributesRef

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1513 · function

```
TMeshAttributesRef::TMeshAttributesRef(BaseArrayType * InArrayPtr=nullptr,uint32 InExtent=0)
```

AST · строки 1513–1515

```
1514 Инициализирует — : ArrayPtr(InArrayPtr)
1515 Пустое тело функции.
```

<a id="sym-1464838"></a>

## TMeshAttributesRef::TMeshAttributesRef

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1522 · function

```
TMeshAttributesRef::TMeshAttributesRef(const TMeshAttributesRef<ElementIDType,TArrayAttribute<SrcAttributeType>> & InRef)
```

AST · строки 1522–1524

```
1523 Инициализирует — : ArrayPtr(InRef.ArrayPtr)
1524 Пустое тело функции.
```

<a id="sym-1464839"></a>

## TMeshAttributesRef::TMeshAttributesRef

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1529 · function

```
TMeshAttributesRef::TMeshAttributesRef(const TMeshAttributesRef<int32,TArrayAttribute<AttributeType>> & InRef)
```

AST · строки 1529–1531

```
1530 Инициализирует — : ArrayPtr(InRef.ArrayPtr)
1531 Пустое тело функции.
```

<a id="sym-1464840"></a>

## TMeshAttributesRef::TMeshAttributesRef

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1540 · function

```
TMeshAttributesRef::TMeshAttributesRef(const TMeshAttributesRef<int32,TArrayAttribute<SrcAttributeType>> & InRef)
```

AST · строки 1540–1542

```
1541 Инициализирует — : ArrayPtr(InRef.ArrayPtr)
1542 Пустое тело функции.
```

<a id="sym-1464841"></a>

## TMeshAttributesRef::operator []

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1547 · function

```
TArrayAttribute<AttributeType> TMeshAttributesRef::operator [](const ElementIDType ElementID) const
```

AST · строки 1547–1550

```
1549 Возвращает TArrayAttribute<AttributeType>(static_cast<ArrayType*>(ArrayPtr)->GetArrayForChannel(0), ElementID.GetValue())
```

<a id="sym-1464842"></a>

## TMeshAttributesRef::Get

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1554 · function

```
TArrayAttribute<AttributeType> TMeshAttributesRef::Get(const ElementIDType ElementID,const int32 Channel=0) const
```

AST · строки 1554–1557

```
1556 Возвращает TArrayAttribute<AttributeType>(static_cast<ArrayType*>(ArrayPtr)->GetArrayForChannel(Channel), ElementID.GetValue())
```

<a id="sym-1464843"></a>

## TMeshAttributesRef::operator []

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1559 · function

```
TArrayAttribute<AttributeType> TMeshAttributesRef::operator [](int32 ElementIndex) const
```

AST · строки 1559–1562

```
1561 Возвращает TArrayAttribute<AttributeType>(static_cast<ArrayType*>(ArrayPtr)->GetArrayForChannel(0), ElementIndex)
```

<a id="sym-1464844"></a>

## TMeshAttributesRef::Get

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1564 · function

```
TArrayAttribute<AttributeType> TMeshAttributesRef::Get(int32 ElementIndex,const int32 Channel=0) const
```

AST · строки 1564–1567

```
1566 Возвращает TArrayAttribute<AttributeType>(static_cast<ArrayType*>(ArrayPtr)->GetArrayForChannel(Channel), ElementIndex)
```

<a id="sym-1464845"></a>

## TMeshAttributesRef::GetArrayView

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1569 · function

```
TArrayView<AttributeType> TMeshAttributesRef::GetArrayView(int32 ElementIndex,const int32 Channel=0) const
```

AST · строки 1569–1572

```
1571 Возвращает Get(ElementIndex, Channel).ToArrayView()
```

<a id="sym-1464846"></a>

## TMeshAttributesRef::GetRawArray

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1575 · function

```
const TAttributeArrayContainer<AttributeType> * TMeshAttributesRef::GetRawArray(const int32 AttributeChannel=0) const
```

AST · строки 1575–1583

```
1577 Если (ArrayPtr == nullptr || GetNumElements() == 0)
1579   Возвращает nullptr
1582 Возвращает &static_cast<ArrayType*>(ArrayPtr)->GetArrayForChannel(AttributeChannel)
```

<a id="sym-1464847"></a>

## TMeshAttributesRef::IsValid

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1586 · function

```
bool TMeshAttributesRef::IsValid() const
```

AST · строки 1586–1586

```
1586 Возвращает (ArrayPtr != nullptr)
```

<a id="sym-1464848"></a>

## TMeshAttributesRef::GetDefaultValue

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1589 · function

```
AttributeType TMeshAttributesRef::GetDefaultValue() const
```

AST · строки 1589–1589

```
1589 Возвращает static_cast<ArrayType*>(ArrayPtr)->GetDefaultValue()
```

<a id="sym-1464849"></a>

## TMeshAttributesRef::GetNumChannels

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1592 · function

```
int32 TMeshAttributesRef::GetNumChannels() const
```

AST · строки 1592–1595

```
1594 Возвращает static_cast<ArrayType*>(ArrayPtr)->ArrayType::GetNumChannels()
```

<a id="sym-1464850"></a>

## TMeshAttributesRef::GetNumElements

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1598 · function

```
int32 TMeshAttributesRef::GetNumElements() const
```

Возвращает результат ArrayPtr->GetNumElements без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1598–1601

```
1600 Возвращает ArrayPtr->GetNumElements()
```

<a id="sym-1464851"></a>

## TMeshAttributesRef::GetFlags

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1604 · function

```
EMeshAttributeFlags TMeshAttributesRef::GetFlags() const
```

Возвращает результат ArrayPtr->GetFlags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1604–1604

```
1604 Возвращает ArrayPtr->GetFlags()
```

<a id="sym-1464852"></a>

## TMeshAttributesRef::Set

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1608 · function

```
void TMeshAttributesRef::Set(const ElementIDType ElementID,TArrayAttribute<const AttributeType> Value) const
```

AST · строки 1608–1611

```
1610 Вызывает static_cast<ArrayType*>(ArrayPtr)->GetArrayForChannel(0).Set(ElementID.GetValue(), Value.ToArrayView())
```

<a id="sym-1464853"></a>

## TMeshAttributesRef::Set

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1615 · function

```
void TMeshAttributesRef::Set(const ElementIDType ElementID,const int32 Channel,TArrayAttribute<const AttributeType> Value) const
```

AST · строки 1615–1618

```
1617 Вызывает static_cast<ArrayType*>(ArrayPtr)->GetArrayForChannel(Channel).Set(ElementID.GetValue(), Value.ToArrayView())
```

<a id="sym-1464854"></a>

## TMeshAttributesRef::Set

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1620 · function

```
void TMeshAttributesRef::Set(int32 ElementIndex,TArrayAttribute<const AttributeType> Value) const
```

AST · строки 1620–1623

```
1622 Вызывает static_cast<ArrayType*>(ArrayPtr)->GetArrayForChannel(0).Set(ElementIndex, Value.ToArrayView())
```

<a id="sym-1464855"></a>

## TMeshAttributesRef::Set

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1625 · function

```
void TMeshAttributesRef::Set(int32 ElementIndex,const int32 Channel,TArrayAttribute<const AttributeType> Value) const
```

AST · строки 1625–1628

```
1627 Вызывает static_cast<ArrayType*>(ArrayPtr)->GetArrayForChannel(Channel).Set(ElementIndex, Value.ToArrayView())
```

<a id="sym-1464856"></a>

## TMeshAttributesRef::SetArrayView

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1630 · function

```
void TMeshAttributesRef::SetArrayView(int32 ElementIndex,TArrayView<const AttributeType> Value) const
```

AST · строки 1630–1633

```
1632 Вызывает static_cast<ArrayType*>(ArrayPtr)->GetArrayForChannel(0).Set(ElementIndex, Value)
```

<a id="sym-1464857"></a>

## TMeshAttributesRef::SetArrayView

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1635 · function

```
void TMeshAttributesRef::SetArrayView(int32 ElementIndex,const int32 Channel,TArrayView<const AttributeType> Value) const
```

AST · строки 1635–1638

```
1637 Вызывает static_cast<ArrayType*>(ArrayPtr)->GetArrayForChannel(Channel).Set(ElementIndex, Value)
```

<a id="sym-1464858"></a>

## TMeshAttributesRef::Copy

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1641 · prototype

```
void TMeshAttributesRef::Copy(TMeshAttributesConstRef<ElementIDType,TArrayAttribute<AttributeType>> Src,const int32 DestChannel=0,const int32 SrcChannel=0)
```

Комментарий исходника

```
Copies the given attribute array and index to this index
```

<a id="sym-1464859"></a>

## TMeshAttributesRef::SetNumChannels

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1644 · function

```
void TMeshAttributesRef::SetNumChannels(const int32 NumChannels) const
```

AST · строки 1644–1647

```
1646 Вызывает static_cast<ArrayType*>(ArrayPtr)->ArrayType::SetNumChannels(NumChannels)
```

<a id="sym-1464860"></a>

## TMeshAttributesRef::InsertChannel

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1650 · function

```
void TMeshAttributesRef::InsertChannel(const int32 Index) const
```

AST · строки 1650–1653

```
1652 Вызывает static_cast<ArrayType*>(ArrayPtr)->ArrayType::InsertChannel(Index)
```

<a id="sym-1464861"></a>

## TMeshAttributesRef::RemoveChannel

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1656 · function

```
void TMeshAttributesRef::RemoveChannel(const int32 Index) const
```

AST · строки 1656–1659

```
1658 Вызывает static_cast<ArrayType*>(ArrayPtr)->ArrayType::RemoveChannel(Index)
```

<a id="sym-1464862"></a>

## FAttributesSetEntry::FAttributesSetEntry

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1678 · prototype

```
FAttributesSetEntry::FAttributesSetEntry()
```

Явное объявление · строки 1678–1678

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1464863"></a>

## FAttributesSetEntry::FAttributesSetEntry

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1684 · function

```
FAttributesSetEntry::FAttributesSetEntry(const int32 NumberOfChannels,const AttributeType & Default,const EMeshAttributeFlags Flags,const int32 NumElements,const int32 Extent)
```

AST · строки 1684–1694

```
1686 Если (Extent > 0)
1688   Записывает в Ptr значение MakeUnique<TMeshAttributeArraySet<AttributeType>>(NumberOfChannels, Default, Flags, NumElements, Extent)
1690 Иначе
1692   Записывает в Ptr значение MakeUnique<TMeshUnboundedAttributeArraySet<AttributeType>>(NumberOfChannels, Default, Flags, NumElements)
```

<a id="sym-1464864"></a>

## FAttributesSetEntry::~FAttributesSetEntry

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1697 · prototype

```
FAttributesSetEntry::~FAttributesSetEntry()
```

Явное объявление · строки 1697–1697

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1464865"></a>

## FAttributesSetEntry::FAttributesSetEntry

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1700 · function

```
FAttributesSetEntry::FAttributesSetEntry(const FAttributesSetEntry & Other)
```

AST · строки 1700–1702

```
1701 Инициализирует — : Ptr(Other.Ptr ? Other.Ptr->Clone() : nullptr)
1702 Пустое тело функции.
```

<a id="sym-1464866"></a>

## FAttributesSetEntry::FAttributesSetEntry

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1705 · prototype

```
FAttributesSetEntry::FAttributesSetEntry(FAttributesSetEntry &&)
```

Явное объявление · строки 1705–1705

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1464867"></a>

## FAttributesSetEntry::operator =

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1708 · function

```
FAttributesSetEntry & FAttributesSetEntry::operator =(const FAttributesSetEntry & Other)
```

Границы Ctags · строки 1708–1713

```
1710 Объявляет — FAttributesSetEntry Temp(Other);
1711 Вызывает Swap(*this, Temp)
1712 Возвращает *this
```

<a id="sym-1464868"></a>

## FAttributesSetEntry::operator =

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1716 · prototype

```
FAttributesSetEntry & FAttributesSetEntry::operator =(FAttributesSetEntry &&)
```

Явное объявление · строки 1716–1716

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1464869"></a>

## FAttributesSetEntry::Get

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1719 · function

```
const FMeshAttributeArraySetBase * FAttributesSetEntry::Get() const
```

Возвращает результат Ptr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1719–1719

```
1719 Возвращает Ptr.Get()
```

<a id="sym-1464870"></a>

## FAttributesSetEntry::operator ->

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1720 · function

```
const FMeshAttributeArraySetBase * FAttributesSetEntry::operator ->() const
```

Возвращает результат Ptr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1720–1720

```
1720 Возвращает Ptr.Get()
```

<a id="sym-1464871"></a>

## FAttributesSetEntry::operator *

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1721 · function

```
const FMeshAttributeArraySetBase & FAttributesSetEntry::operator *() const
```

Границы Ctags · строки 1721–1721

```
1721 Возвращает *Ptr
```

<a id="sym-1464872"></a>

## FAttributesSetEntry::Get

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1722 · function

```
FMeshAttributeArraySetBase * FAttributesSetEntry::Get()
```

Возвращает результат Ptr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1722–1722

```
1722 Возвращает Ptr.Get()
```

<a id="sym-1464873"></a>

## FAttributesSetEntry::operator ->

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1723 · function

```
FMeshAttributeArraySetBase * FAttributesSetEntry::operator ->()
```

Возвращает результат Ptr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1723–1723

```
1723 Возвращает Ptr.Get()
```

<a id="sym-1464874"></a>

## FAttributesSetEntry::operator *

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1724 · function

```
FMeshAttributeArraySetBase & FAttributesSetEntry::operator *()
```

Границы Ctags · строки 1724–1724

```
1724 Возвращает *Ptr
```

<a id="sym-1464875"></a>

## FAttributesSetEntry::operator bool

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1727 · function

```
FAttributesSetEntry::operator bool() const
```

Возвращает результат Ptr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1727–1727

```
1727 Возвращает Ptr.IsValid()
```

<a id="sym-1464876"></a>

## FAttributesSetEntry::operator !

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1728 · function

```
bool FAttributesSetEntry::operator !() const
```

AST · строки 1728–1728

```
1728 Возвращает !Ptr.IsValid()
```

<a id="sym-1464877"></a>

## FAttributesSetEntry::CreateArrayOfType

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1731 · prototype

```
void FAttributesSetEntry::CreateArrayOfType(const uint32 Type,const uint32 Extent)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464938)

Комментарий исходника

```
Given a type at runtime, allocate an attribute array of that type, owned by Ptr
```

<a id="sym-1464878"></a>

## FAttributesSetBase::FAttributesSetBase

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1749 · function

```
FAttributesSetBase::FAttributesSetBase()
```

AST · строки 1749–1751

```
1750 Инициализирует — : NumElements(0)
1751 Пустое тело функции.
```

<a id="sym-1464879"></a>

## FAttributesSetBase::RegisterAttributeInternal

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1766 · function

```
TMeshAttributesArray<typename TMeshAttributesRegisterType<T>::RefType> FAttributesSetBase::RegisterAttributeInternal(const FName AttributeName,const int32 NumberOfChannels=1,const typename TMeshAttributesRegisterType<T>::RealAttributeType & Default=typename TMeshAttributesRegisterType<T>::RealAttributeType (),const EMeshAttributeFlags Flags=EMeshAttributeFlags::None)
```

AST · строки 1766–1793

```
1772 Операция — using AttributeType = typename TMeshAttributesRegisterType<T>::AttributeType;
1773 Операция — using RealAttributeType = typename TMeshAttributesRegisterType<T>::RealAttributeType;
1774 Операция — using RefType = typename TMeshAttributesRegisterType<T>::RefType;
1775 Объявляет — const uint32 Extent = TMeshAttributesRegisterType<T>::Extent;
1777 Если (FAttributesSetEntry* ArraySetPtr = Map.Find(AttributeName))
1779   Если ((*ArraySetPtr)->HasType<RealAttributeType>() && (*ArraySetPtr)->GetExtent() == Extent)
1781     Вызывает (*ArraySetPtr)->SetNumChannels(NumberOfChannels)
1782     Вызывает (*ArraySetPtr)->SetFlags(Flags)
1783     Возвращает TMeshAttributesArray<RefType>(ArraySetPtr->Get(), Extent)
1785   Иначе
1787     Вызывает Map.Remove(AttributeName)
1791 Объявляет — FAttributesSetEntry& Entry = Map.Emplace(AttributeName, FAttributesSetEntry(NumberOfChannels, Default, Flags, NumElements, Extent));
1792 Возвращает TMeshAttributesArray<RefType>(Entry.Get(), Extent)
```

<a id="sym-1464880"></a>

## FAttributesSetBase::RegisterAttribute

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1803 · function

```
TMeshAttributesArray<typename TMeshAttributesRegisterType<T>::RefType> FAttributesSetBase::RegisterAttribute(const FName AttributeName,const int32 NumberOfChannels=1,const T & Default=T (),const EMeshAttributeFlags Flags=EMeshAttributeFlags::None)
```

AST · строки 1803–1810

```
1809 Возвращает this->RegisterAttributeInternal<T>(AttributeName, NumberOfChannels, Default, Flags)
```

<a id="sym-1464881"></a>

## FAttributesSetBase::RegisterAttribute

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1820 · function

```
TMeshAttributesArray<typename TMeshAttributesRegisterType<T>::RefType> FAttributesSetBase::RegisterAttribute(const FName AttributeName,const int32 NumberOfChannels=1,const typename TMeshAttributesRegisterType<T>::RealAttributeType & Default=typename TMeshAttributesRegisterType<T>::RealAttributeType (),const EMeshAttributeFlags Flags=EMeshAttributeFlags::None)
```

AST · строки 1820–1827

```
1826 Возвращает this->RegisterAttributeInternal<T>(AttributeName, NumberOfChannels, Default, Flags)
```

<a id="sym-1464882"></a>

## FAttributesSetBase::RegisterIndexAttribute

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1837 · function

```
TMeshAttributesArray<typename TMeshAttributesRegisterType<T>::RefType> FAttributesSetBase::RegisterIndexAttribute(const FName AttributeName,const int32 NumberOfChannels=1,const EMeshAttributeFlags Flags=EMeshAttributeFlags::None)
```

AST · строки 1837–1843

```
1842 Возвращает this->RegisterAttributeInternal<T>(AttributeName, NumberOfChannels, int32(INDEX_NONE), Flags | EMeshAttributeFlags::IndexReference)
```

<a id="sym-1464883"></a>

## FAttributesSetBase::UnregisterAttribute

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1848 · function

```
void FAttributesSetBase::UnregisterAttribute(const FName AttributeName)
```

Передаёт управление Map.Remove с аргументами AttributeName. Сам вызов записан как отдельная инструкция.

AST · строки 1848–1851

```
1850 Вызывает Map.Remove(AttributeName)
```

<a id="sym-1464884"></a>

## FAttributesSetBase::HasAttribute

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1854 · function

```
bool FAttributesSetBase::HasAttribute(const FName AttributeName) const
```

Возвращает результат Map.Contains с аргументами AttributeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1854–1857

```
1856 Возвращает Map.Contains(AttributeName)
```

<a id="sym-1464885"></a>

## FAttributesSetBase::HasAttributeOfType

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1863 · function

```
bool FAttributesSetBase::HasAttributeOfType(const FName AttributeName) const
```

AST · строки 1863–1875

```
1865 Операция — using RealAttributeType = typename TMeshAttributesRefType<T>::RealAttributeType;
1867 Если (const FAttributesSetEntry* ArraySetPtr = Map.Find(AttributeName))
1869   Возвращает (*ArraySetPtr)->HasType<RealAttributeType>() && (*ArraySetPtr)->GetExtent() >= TMeshAttributesRefType<T>::MinExpectedExtent && (*ArraySetPtr)->GetExtent() <= TMeshAttributesRefType<T>::MaxExpectedExtent
1874 Возвращает false
```

<a id="sym-1464886"></a>

## FAttributesSetBase::Initialize

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1878 · function

```
void FAttributesSetBase::Initialize(const int32 Count)
```

AST · строки 1878–1885

```
1880 Записывает в NumElements значение Count
1881 Перебор — for (auto& MapEntry : Map)
1883   Вызывает MapEntry.Value->Initialize(Count)
```

<a id="sym-1464887"></a>

## FAttributesSetBase::SetNumElements

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1888 · function

```
void FAttributesSetBase::SetNumElements(const int32 Count)
```

AST · строки 1888–1895

```
1890 Записывает в NumElements значение Count
1891 Перебор — for (auto& MapEntry : Map)
1893   Вызывает MapEntry.Value->SetNumElements(Count)
```

<a id="sym-1464888"></a>

## FAttributesSetBase::GetNumElements

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1898 · function

```
int32 FAttributesSetBase::GetNumElements() const
```

AST · строки 1898–1901

```
1900 Возвращает NumElements
```

<a id="sym-1464889"></a>

## FAttributesSetBase::Remap

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1904 · prototype

```
void FAttributesSetBase::Remap(const TSparseArray<int32> & IndexRemap)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464398)

Комментарий исходника

```
Applies the given remapping to the attributes set
```

<a id="sym-1464890"></a>

## FAttributesSetBase::GetAttributeNames

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1908 · function

```
void FAttributesSetBase::GetAttributeNames(TArray<FName,Allocator> & OutAttributeNames) const
```

Передаёт управление Map.GetKeys с аргументами OutAttributeNames. Сам вызов записан как отдельная инструкция.

AST · строки 1908–1911

```
1910 Вызывает Map.GetKeys(OutAttributeNames)
```

<a id="sym-1464891"></a>

## FAttributesSetBase::DoesAttributeHaveAnyFlags

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1914 · function

```
bool FAttributesSetBase::DoesAttributeHaveAnyFlags(const FName AttributeName,EMeshAttributeFlags AttributeFlags) const
```

AST · строки 1914–1922

```
1916 Если (const FAttributesSetEntry* ArraySetPtr = Map.Find(AttributeName))
1918   Возвращает EnumHasAnyFlags((*ArraySetPtr)->GetFlags(), AttributeFlags)
1921 Возвращает false
```

<a id="sym-1464892"></a>

## FAttributesSetBase::DoesAttributeHaveAllFlags

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1925 · function

```
bool FAttributesSetBase::DoesAttributeHaveAllFlags(const FName AttributeName,EMeshAttributeFlags AttributeFlags) const
```

AST · строки 1925–1933

```
1927 Если (const FAttributesSetEntry* ArraySetPtr = Map.Find(AttributeName))
1929   Возвращает EnumHasAllFlags((*ArraySetPtr)->GetFlags(), AttributeFlags)
1932 Возвращает false
```

<a id="sym-1464893"></a>

## FAttributesSetBase::GetHash

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1935 · function

```
uint32 FAttributesSetBase::GetHash(const FName AttributeName) const
```

AST · строки 1935–1942

```
1937 Если (const FAttributesSetEntry* ArraySetPtr = Map.Find(AttributeName))
1939   Возвращает (*ArraySetPtr)->GetHash()
1941 Возвращает 0
```

<a id="sym-1464894"></a>

## FAttributesSetBase::Insert

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1948 · function

```
void FAttributesSetBase::Insert(const int32 Index)
```

AST · строки 1948–1975

```
1950 Записывает в NumElements значение FMath::Max(NumElements, Index + 1)
1952 Перебор — for (auto& MapEntry : Map)
1954   Вызывает MapEntry.Value->Insert(Index)
1956   Ветка препроцессора — #if DO_CHECK
1958     Если (MapEntry.Value->GetNumElements() != NumElements)
1960       Вызывает UE_LOGFMT(LogMeshDescription, Error, "NumElements mismatch in FAttributesSetBase::Insert")
1961       Вызывает UE_LOGFMT(LogMeshDescription, Error, "NumElements: {NumElements}", NumElements)
1962       Вызывает UE_LOGFMT(LogMeshDescription, Error, "Index: {Index}", Index)
1963       Вызывает UE_LOGFMT(LogMeshDescription, Error, "Mismatched attribute: {Attribute}\n", MapEntry.Key.ToString())
1965       Перебор — for (const TPair<FName, FAttributesSetEntry>& Pair : Map)
1967         Вызывает UE_LOGFMT(LogMeshDescription, Error, "Attribute {Attribute} NumElements: {NumElements}\n", Pair.Key.ToString(), Pair.Value->GetNumElements())
1971       Вызывает checkf(false, TEXT("NumElements mismatch in FAttributesSetBase::Insert: %s: %i != %i"), *MapEntry.Key.ToString(), MapEntry.Value->GetNumElements(), NumElements)
```

<a id="sym-1464895"></a>

## FAttributesSetBase::Remove

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1981 · function

```
void FAttributesSetBase::Remove(const int32 Index)
```

AST · строки 1981–1987

```
1983 Перебор — for (auto& MapEntry : Map)
1985   Вызывает MapEntry.Value->Remove(Index)
```

<a id="sym-1464896"></a>

## FAttributesSetBase::GetAttributesRef

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 1994 · function

```
TMeshAttributesConstRef<int32,typename TMeshAttributesRefType<T>::ConstRefType> FAttributesSetBase::GetAttributesRef(const FName AttributeName) const
```

AST · строки 1994–2014

```
1996 Операция — using RefType = typename TMeshAttributesRefType<T>::ConstRefType;
1998 Если (const FAttributesSetEntry* ArraySetPtr = this->Map.Find(AttributeName))
2000   Операция — using AttributeType = typename TMeshAttributesRefType<T>::AttributeType;
2001   Операция — using RealAttributeType = typename TMeshAttributesRefType<T>::RealAttributeType;
2003   Если ((*ArraySetPtr)->HasType<RealAttributeType>())
2005     Объявляет — uint32 ActualExtent = (*ArraySetPtr)->GetExtent();
2006     Если (ActualExtent >= TMeshAttributesRefType<T>::MinExpectedExtent && ActualExtent <= TMeshAttributesRefType<T>::MaxExpectedExtent)
2008       Возвращает TMeshAttributesConstRef<int32, RefType>(ArraySetPtr->Get(), ActualExtent)
2013 Возвращает TMeshAttributesConstRef<int32, RefType>()
```

<a id="sym-1464897"></a>

## FAttributesSetBase::GetAttributesRef

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2017 · function

```
TMeshAttributesRef<int32,typename TMeshAttributesRefType<T>::RefType> FAttributesSetBase::GetAttributesRef(const FName AttributeName)
```

AST · строки 2017–2037

```
2019 Операция — using RefType = typename TMeshAttributesRefType<T>::RefType;
2021 Если (FAttributesSetEntry* ArraySetPtr = this->Map.Find(AttributeName))
2023   Операция — using AttributeType = typename TMeshAttributesRefType<T>::AttributeType;
2024   Операция — using RealAttributeType = typename TMeshAttributesRefType<T>::RealAttributeType;
2026   Если ((*ArraySetPtr)->HasType<RealAttributeType>())
2028     Объявляет — uint32 ActualExtent = (*ArraySetPtr)->GetExtent();
2029     Если (ActualExtent >= TMeshAttributesRefType<T>::MinExpectedExtent && ActualExtent <= TMeshAttributesRefType<T>::MaxExpectedExtent)
2031       Возвращает TMeshAttributesRef<int32, RefType>(ArraySetPtr->Get(), ActualExtent)
2036 Возвращает TMeshAttributesRef<int32, RefType>()
```

<a id="sym-1464898"></a>

## FAttributesSetBase::AppendAttributesFrom

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2039 · prototype

```
void FAttributesSetBase::AppendAttributesFrom(const FAttributesSetBase & OtherAttributesSet)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464399)

<a id="sym-1464899"></a>

## TAttributesSet::GetAttributesRef

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2084 · function

```
TMeshAttributesConstRef<ElementIDType,typename TMeshAttributesRefType<T>::ConstRefType> TAttributesSet::GetAttributesRef(const FName AttributeName) const
```

AST · строки 2084–2104

```
2086 Операция — using RefType = typename TMeshAttributesRefType<T>::ConstRefType;
2088 Если (const FAttributesSetEntry* ArraySetPtr = this->Map.Find(AttributeName))
2090   Операция — using AttributeType = typename TMeshAttributesRefType<T>::AttributeType;
2091   Операция — using RealAttributeType = typename TMeshAttributesRefType<T>::RealAttributeType;
2093   Если ((*ArraySetPtr)->HasType<RealAttributeType>())
2095     Объявляет — uint32 ActualExtent = (*ArraySetPtr)->GetExtent();
2096     Если (ActualExtent >= TMeshAttributesRefType<T>::MinExpectedExtent && ActualExtent <= TMeshAttributesRefType<T>::MaxExpectedExtent)
2098       Возвращает TMeshAttributesConstRef<ElementIDType, RefType>(ArraySetPtr->Get(), ActualExtent)
2103 Возвращает TMeshAttributesConstRef<ElementIDType, RefType>()
```

<a id="sym-1464900"></a>

## TAttributesSet::GetAttributesRef

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2108 · function

```
TMeshAttributesRef<ElementIDType,typename TMeshAttributesRefType<T>::RefType> TAttributesSet::GetAttributesRef(const FName AttributeName)
```

AST · строки 2108–2128

```
2110 Операция — using RefType = typename TMeshAttributesRefType<T>::RefType;
2112 Если (FAttributesSetEntry* ArraySetPtr = this->Map.Find(AttributeName))
2114   Операция — using AttributeType = typename TMeshAttributesRefType<T>::AttributeType;
2115   Операция — using RealAttributeType = typename TMeshAttributesRefType<T>::RealAttributeType;
2117   Если ((*ArraySetPtr)->HasType<RealAttributeType>())
2119     Объявляет — uint32 ActualExtent = (*ArraySetPtr)->GetExtent();
2120     Если (ActualExtent >= TMeshAttributesRefType<T>::MinExpectedExtent && ActualExtent <= TMeshAttributesRefType<T>::MaxExpectedExtent)
2122       Возвращает TMeshAttributesRef<ElementIDType, RefType>(ArraySetPtr->Get(), ActualExtent)
2127 Возвращает TMeshAttributesRef<ElementIDType, RefType>()
```

<a id="sym-1464901"></a>

## TAttributesSet::GetAttributeIndexCount

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2132 · function

```
int32 TAttributesSet::GetAttributeIndexCount(const FName AttributeName) const
```

Возвращает результат GetAttributeChannelCount с аргументами AttributeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2132–2135

```
2134 Возвращает GetAttributeChannelCount(AttributeName)
```

<a id="sym-1464902"></a>

## TAttributesSet::GetAttributeChannelCount

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2138 · function

```
int32 TAttributesSet::GetAttributeChannelCount(const FName AttributeName) const
```

AST · строки 2138–2146

```
2140 Если (const FAttributesSetEntry* ArraySetPtr = this->Map.Find(AttributeName))
2142   Возвращает (*ArraySetPtr)->GetNumChannels()
2145 Возвращает 0
```

<a id="sym-1464903"></a>

## TAttributesSet::GetAttributeIndexCount

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2150 · function

```
int32 TAttributesSet::GetAttributeIndexCount(const FName AttributeName) const
```

AST · строки 2150–2162

```
2152 Если (const FAttributesSetEntry* ArraySetPtr = this->Map.Find(AttributeName))
2154   Если ((*ArraySetPtr)->HasType<AttributeType>())
2156     Операция — using ArrayType = TMeshAttributeArraySet<AttributeType>;
2157     Возвращает static_cast<const ArrayType*>( ArraySetPtr->Get() )->ArrayType::GetNumChannels()
2161 Возвращает 0
```

<a id="sym-1464904"></a>

## TAttributesSet::SetAttributeIndexCount

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2165 · function

```
void TAttributesSet::SetAttributeIndexCount(const FName AttributeName,const int32 NumChannels)
```

Передаёт управление SetAttributeChannelCount с аргументами AttributeName, NumChannels. Сам вызов записан как отдельная инструкция.

AST · строки 2165–2168

```
2167 Вызывает SetAttributeChannelCount(AttributeName, NumChannels)
```

<a id="sym-1464905"></a>

## TAttributesSet::SetAttributeChannelCount

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2171 · function

```
void TAttributesSet::SetAttributeChannelCount(const FName AttributeName,const int32 NumChannels)
```

AST · строки 2171–2177

```
2173 Если (FAttributesSetEntry* ArraySetPtr = this->Map.Find(AttributeName))
2175   Вызывает (*ArraySetPtr)->SetNumChannels(NumChannels)
```

<a id="sym-1464906"></a>

## TAttributesSet::SetAttributeIndexCount

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2181 · function

```
void TAttributesSet::SetAttributeIndexCount(const FName AttributeName,const int32 NumIndices)
```

AST · строки 2181–2191

```
2183 Если (FAttributesSetEntry* ArraySetPtr = this->Map.Find(AttributeName))
2185   Если ((*ArraySetPtr)->HasType<AttributeType>())
2187     Операция — using ArrayType = TMeshAttributeArraySet<AttributeType>;
2188     Вызывает static_cast<ArrayType*>(ArraySetPtr->Get())->ArrayType::SetNumChannels(NumIndices)
```

<a id="sym-1464907"></a>

## TAttributesSet::InsertAttributeIndex

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2194 · function

```
void TAttributesSet::InsertAttributeIndex(const FName AttributeName,const int32 Index)
```

Передаёт управление InsertAttributeChannel с аргументами AttributeName, Index. Сам вызов записан как отдельная инструкция.

AST · строки 2194–2197

```
2196 Вызывает InsertAttributeChannel(AttributeName, Index)
```

<a id="sym-1464908"></a>

## TAttributesSet::InsertAttributeChannel

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2200 · function

```
void TAttributesSet::InsertAttributeChannel(const FName AttributeName,const int32 Index)
```

AST · строки 2200–2206

```
2202 Если (FAttributesSetEntry* ArraySetPtr = this->Map.Find(AttributeName))
2204   Вызывает (*ArraySetPtr)->InsertChannel(Index)
```

<a id="sym-1464909"></a>

## TAttributesSet::InsertAttributeIndex

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2210 · function

```
void TAttributesSet::InsertAttributeIndex(const FName AttributeName,const int32 Index)
```

AST · строки 2210–2220

```
2212 Если (FAttributesSetEntry* ArraySetPtr = this->Map.Find(AttributeName))
2214   Если ((*ArraySetPtr)->HasType<AttributeType>())
2216     Операция — using ArrayType = TMeshAttributeArraySet<AttributeType>;
2217     Вызывает static_cast<ArrayType*>(ArraySetPtr->Get())->ArrayType::InsertChannel(Index)
```

<a id="sym-1464910"></a>

## TAttributesSet::RemoveAttributeIndex

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2223 · function

```
void TAttributesSet::RemoveAttributeIndex(const FName AttributeName,const int32 Index)
```

Передаёт управление RemoveAttributeChannel с аргументами AttributeName, Index. Сам вызов записан как отдельная инструкция.

AST · строки 2223–2226

```
2225 Вызывает RemoveAttributeChannel(AttributeName, Index)
```

<a id="sym-1464911"></a>

## TAttributesSet::RemoveAttributeChannel

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2229 · function

```
void TAttributesSet::RemoveAttributeChannel(const FName AttributeName,const int32 Index)
```

AST · строки 2229–2235

```
2231 Если (FAttributesSetEntry* ArraySetPtr = this->Map.Find(AttributeName))
2233   Вызывает (*ArraySetPtr)->RemoveChannel(Index)
```

<a id="sym-1464912"></a>

## TAttributesSet::RemoveAttributeIndex

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2239 · function

```
void TAttributesSet::RemoveAttributeIndex(const FName AttributeName,const int32 Index)
```

AST · строки 2239–2249

```
2241 Если (FAttributesSetEntry* ArraySetPtr = this->Map.Find(AttributeName))
2243   Если ((*ArraySetPtr)->HasType<AttributeType>())
2245     Операция — using ArrayType = TMeshAttributeArraySet<AttributeType>;
2246     Вызывает static_cast<ArrayType*>(ArraySetPtr->Get())->ArrayType::RemoveChannel(Index)
```

<a id="sym-1464913"></a>

## TAttributesSet::GetAttribute

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2256 · function

```
T TAttributesSet::GetAttribute(const ElementIDType ElementID,const FName AttributeName,const int32 AttributeChannel=0) const
```

AST · строки 2256–2269

```
2258 Операция — using RefType = typename TMeshAttributesRefType<T>::ConstRefType;
2259 Операция — using AttributeType = typename TMeshAttributesRefType<T>::AttributeType;
2260 Операция — using RealAttributeType = typename TMeshAttributesRefType<T>::RealAttributeType;
2262 Объявляет — const FMeshAttributeArraySetBase* ArraySetPtr = this->Map.FindChecked(AttributeName).Get();
2263 Объявляет — uint32 ActualExtent = ArraySetPtr->GetExtent();
2264 Вызывает check(ArraySetPtr->HasType<RealAttributeType>())
2265 Вызывает check(ActualExtent >= TMeshAttributesRefType<AttributeType>::MinExpectedExtent && ActualExtent <= TMeshAttributesRefType<AttributeType>::MaxExpectedExtent)
2267 Объявляет — TMeshAttributesConstRef<FElementID, RefType> Ref(ArraySetPtr, ActualExtent);
2268 Возвращает Ref.Get(ElementID, AttributeChannel)
```

<a id="sym-1464914"></a>

## TAttributesSet::SetAttribute

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2277 · function

```
void TAttributesSet::SetAttribute(const ElementIDType ElementID,const FName AttributeName,const int32 AttributeChannel,const T & AttributeValue)
```

AST · строки 2277–2290

```
2279 Операция — using NonConstRefType = typename TMeshAttributesRefType<T>::NonConstRefType;
2280 Операция — using AttributeType = typename TMeshAttributesRefType<T>::AttributeType;
2281 Операция — using RealAttributeType = typename TMeshAttributesRefType<T>::RealAttributeType;
2283 Объявляет — FMeshAttributeArraySetBase* ArraySetPtr = this->Map.FindChecked(AttributeName).Get();
2284 Объявляет — uint32 ActualExtent = ArraySetPtr->GetExtent();
2285 Вызывает check(ArraySetPtr->HasType<std::remove_cv_t<RealAttributeType>>())
2286 Вызывает check(ActualExtent >= TMeshAttributesRefType<AttributeType>::MinExpectedExtent && ActualExtent <= TMeshAttributesRefType<AttributeType>::MaxExpectedExtent)
2288 Объявляет — TMeshAttributesRef<FElementID, NonConstRefType> Ref(ArraySetPtr, ActualExtent);
2289 Возвращает Ref.Set(ElementID, AttributeChannel, AttributeValue)
```

<a id="sym-1464915"></a>

## TAttributesSet::Insert

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2295 · function

```
void TAttributesSet::Insert(const ElementIDType ElementID)
```

AST · строки 2295–2298

```
2297 Вызывает this->Insert(ElementID.GetValue())
```

<a id="sym-1464916"></a>

## TAttributesSet::Remove

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2301 · function

```
void TAttributesSet::Remove(const ElementIDType ElementID)
```

AST · строки 2301–2304

```
2303 Вызывает this->Remove(ElementID.GetValue())
```

<a id="sym-1464917"></a>

## TAttributesSet::ForEach

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2310 · prototype

```
void TAttributesSet::ForEach(ForEachFunc Func)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464924)

Комментарий исходника

```
Call the supplied function on each attribute.
The prototype should be Func( const FName AttributeName, auto AttributesRef );
```

<a id="sym-1464918"></a>

## TAttributesSet::ForEach

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2316 · prototype

```
void TAttributesSet::ForEach(ForEachFunc Func) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464927)

Комментарий исходника

```
Call the supplied function on each attribute.
The prototype should be Func( const FName AttributeName, auto AttributesConstRef );
```

<a id="sym-1464919"></a>

## TAttributesSet::ForEachByType

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2323 · prototype

```
void TAttributesSet::ForEachByType(ForEachFunc Func)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464934)

Комментарий исходника

```
Call the supplied function on each attribute that matches the given type.
The type can be given as either a plain type T, TArrayView<T> or TArrayAttribute<T>. 
The prototype should be Func( const FName AttributeName, auto AttributesRef );
```

<a id="sym-1464920"></a>

## TAttributesSet::ForEachByType

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2330 · prototype

```
void TAttributesSet::ForEachByType(ForEachFunc Func) const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464935)

Комментарий исходника

```
Call the supplied function on each attribute that matches the given type.
The type can be given as either a plain type T, TArrayView<T> or TArrayAttribute<T>. 
The prototype should be Func( const FName AttributeName, auto AttributesConstRef );
```

<a id="sym-1464921"></a>

## TJumpTable::TJumpTable

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2376 · function

```
TJumpTable::TJumpTable(T...Ts)
```

AST · строки 2376–2376

```
2376 Инициализирует — : Fns{ Ts... }
2376 Пустое тело функции.
```

<a id="sym-1464922"></a>

## ForEachImpl::Dispatch

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2391 · function

```
void ForEachImpl::Dispatch(FName Name,ForEachFunc Fn,FMeshAttributeArraySetBase * Attributes)
```

AST · строки 2391–2406

```
2393 Операция — using AttributeType = typename TTupleElement<I, AttributeTypes>::Type;
2394 Если (Attributes->GetExtent() == 0)
2396   Вызывает Fn(Name, TMeshAttributesRef<ElementIDType, TArrayAttribute<AttributeType>>(static_cast<TMeshUnboundedAttributeArraySet<AttributeType>*>(Attributes)))
2398 Иначе
2398   Если (Attributes->GetExtent() == 1)
2400     Вызывает Fn(Name, TMeshAttributesRef<ElementIDType, AttributeType>(static_cast<TMeshAttributeArraySet<AttributeType>*>(Attributes)))
2402   Иначе
2404     Вызывает Fn(Name, TMeshAttributesRef<ElementIDType, TArrayView<AttributeType>>(static_cast<TMeshAttributeArraySet<AttributeType>*>(Attributes), Attributes->GetExtent()))
```

<a id="sym-1464923"></a>

## ForEachImpl::MakeJumpTable

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2410 · function

```
JumpTableType<ElementIDType,ForEachFunc> ForEachImpl::MakeJumpTable(TIntegerSequence<uint32,Is...>)
```

AST · строки 2410–2413

```
2412 Возвращает JumpTableType<ElementIDType, ForEachFunc>(Dispatch<ElementIDType, ForEachFunc, Is>...)
```

<a id="sym-1464924"></a>

## TAttributesSet::ForEach

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2418 · function

```
void TAttributesSet::ForEach(ForEachFunc Func)
```

AST · строки 2418–2429

```
2421 Объявляет — static constexpr ForEachImpl::JumpTableType<ElementIDType, ForEachFunc> JumpTable = ForEachImpl::MakeJumpTable<ElementIDType, ForEachFunc>(TMakeIntegerSequence<uint32, TTupleArity<AttributeTypes>::Value>());
2424 Перебор — for (auto& MapEntry : this->Map)
2426   Объявляет — const uint32 Type = MapEntry.Value->GetType();
2427   Вызывает JumpTable.Fns[Type](MapEntry.Key, Func, MapEntry.Value.Get())
```

<a id="sym-1464925"></a>

## ForEachConstImpl::Dispatch

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2440 · function

```
void ForEachConstImpl::Dispatch(FName Name,ForEachFunc Fn,const FMeshAttributeArraySetBase * Attributes)
```

AST · строки 2440–2455

```
2442 Операция — using AttributeType = typename TTupleElement<I, AttributeTypes>::Type;
2443 Если (Attributes->GetExtent() == 0)
2445   Вызывает Fn(Name, TMeshAttributesConstRef<ElementIDType, TArrayAttribute<const AttributeType>>(static_cast<const TMeshUnboundedAttributeArraySet<AttributeType>*>(Attributes)))
2447 Иначе
2447   Если (Attributes->GetExtent() == 1)
2449     Вызывает Fn(Name, TMeshAttributesConstRef<ElementIDType, AttributeType>(static_cast<const TMeshAttributeArraySet<AttributeType>*>(Attributes)))
2451   Иначе
2453     Вызывает Fn(Name, TMeshAttributesConstRef<ElementIDType, TArrayView<const AttributeType>>(static_cast<const TMeshAttributeArraySet<AttributeType>*>(Attributes), Attributes->GetExtent()))
```

<a id="sym-1464926"></a>

## ForEachConstImpl::MakeJumpTable

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2459 · function

```
JumpTableType<ElementIDType,ForEachFunc> ForEachConstImpl::MakeJumpTable(TIntegerSequence<uint32,Is...>)
```

AST · строки 2459–2462

```
2461 Возвращает JumpTableType<ElementIDType, ForEachFunc>(Dispatch<ElementIDType, ForEachFunc, Is>...)
```

<a id="sym-1464927"></a>

## TAttributesSet::ForEach

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2467 · function

```
void TAttributesSet::ForEach(ForEachFunc Func) const
```

AST · строки 2467–2478

```
2470 Объявляет — static constexpr ForEachConstImpl::JumpTableType<ElementIDType, ForEachFunc> JumpTable = ForEachConstImpl::MakeJumpTable<ElementIDType, ForEachFunc>(TMakeIntegerSequence<uint32, TTupleArity<AttributeTypes>::Value>());
2473 Перебор — for (const auto& MapEntry : this->Map)
2475   Объявляет — const uint32 Type = MapEntry.Value->GetType();
2476   Вызывает JumpTable.Fns[Type](MapEntry.Key, Func, MapEntry.Value.Get())
```

<a id="sym-1464928"></a>

## ForEachByTypeImpl::DispatchFunctor::operator ()

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2486 · function

```
void ForEachByTypeImpl::DispatchFunctor::operator ()(FName Name,ForEachFunc Fn,FMeshAttributeArraySetBase * Attributes)
```

AST · строки 2486–2492

```
2488 Если (TTupleIndex<AttributeType, AttributeTypes>::Value == Attributes->GetType() && Attributes->GetExtent() == 1)
2490   Вызывает Fn(Name, TMeshAttributesRef<ElementIDType, AttributeType>(static_cast<TMeshAttributeArraySet<AttributeType>*>(Attributes)))
```

<a id="sym-1464929"></a>

## ForEachByTypeImpl::DispatchFunctor::operator ()

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2498 · function

```
void ForEachByTypeImpl::DispatchFunctor::operator ()(FName Name,ForEachFunc Fn,FMeshAttributeArraySetBase * Attributes)
```

AST · строки 2498–2504

```
2500 Если (TTupleIndex<AttributeType, AttributeTypes>::Value == Attributes->GetType() && Attributes->GetExtent() >= 1)
2502   Вызывает Fn(Name, TMeshAttributesRef<ElementIDType, TArrayView<AttributeType>>(static_cast<TMeshAttributeArraySet<AttributeType>*>(Attributes), Attributes->GetExtent()))
```

<a id="sym-1464930"></a>

## ForEachByTypeImpl::DispatchFunctor::operator ()

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2510 · function

```
void ForEachByTypeImpl::DispatchFunctor::operator ()(FName Name,ForEachFunc Fn,FMeshAttributeArraySetBase * Attributes)
```

AST · строки 2510–2516

```
2512 Если (TTupleIndex<AttributeType, AttributeTypes>::Value == Attributes->GetType() && Attributes->GetExtent() == 0)
2514   Вызывает Fn(Name, TMeshAttributesRef<ElementIDType, TArrayAttribute<AttributeType>>(static_cast<TMeshUnboundedAttributeArraySet<AttributeType>*>(Attributes)))
```

<a id="sym-1464931"></a>

## ForEachByTypeImpl::ConstDispatchFunctor::operator ()

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2522 · function

```
void ForEachByTypeImpl::ConstDispatchFunctor::operator ()(FName Name,ForEachFunc Fn,const FMeshAttributeArraySetBase * Attributes)
```

AST · строки 2522–2528

```
2524 Если (TTupleIndex<AttributeType, AttributeTypes>::Value == Attributes->GetType() && Attributes->GetExtent() == 1)
2526   Вызывает Fn(Name, TMeshAttributesConstRef<ElementIDType, AttributeType>(static_cast<const TMeshAttributeArraySet<AttributeType>*>(Attributes)))
```

<a id="sym-1464932"></a>

## ForEachByTypeImpl::ConstDispatchFunctor::operator ()

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2534 · function

```
void ForEachByTypeImpl::ConstDispatchFunctor::operator ()(FName Name,ForEachFunc Fn,const FMeshAttributeArraySetBase * Attributes)
```

AST · строки 2534–2540

```
2536 Если (TTupleIndex<AttributeType, AttributeTypes>::Value == Attributes->GetType() && Attributes->GetExtent() >= 1)
2538   Вызывает Fn(Name, TMeshAttributesConstRef<ElementIDType, TArrayView<const AttributeType>>(static_cast<const TMeshAttributeArraySet<AttributeType>*>(Attributes), Attributes->GetExtent()))
```

<a id="sym-1464933"></a>

## ForEachByTypeImpl::ConstDispatchFunctor::operator ()

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2546 · function

```
void ForEachByTypeImpl::ConstDispatchFunctor::operator ()(FName Name,ForEachFunc Fn,const FMeshAttributeArraySetBase * Attributes)
```

AST · строки 2546–2552

```
2548 Если (TTupleIndex<AttributeType, AttributeTypes>::Value == Attributes->GetType() && Attributes->GetExtent() == 0)
2550   Вызывает Fn(Name, TMeshAttributesConstRef<ElementIDType, TArrayAttribute<const AttributeType>>(static_cast<const TMeshUnboundedAttributeArraySet<AttributeType>*>(Attributes)))
```

<a id="sym-1464934"></a>

## TAttributesSet::ForEachByType

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2557 · function

```
void TAttributesSet::ForEachByType(ForEachFunc Func)
```

AST · строки 2557–2563

```
2559 Перебор — for (auto& MapEntry : this->Map)
2561   Вызывает ForEachByTypeImpl::DispatchFunctor<ElementIDType, std::remove_const_t<AttributeType>, ForEachFunc>()(MapEntry.Key, Func, MapEntry.Value.Get())
```

<a id="sym-1464935"></a>

## TAttributesSet::ForEachByType

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2567 · function

```
void TAttributesSet::ForEachByType(ForEachFunc Func) const
```

AST · строки 2567–2573

```
2569 Перебор — for (const auto& MapEntry : this->Map)
2571   Вызывает ForEachByTypeImpl::ConstDispatchFunctor<ElementIDType, std::remove_const_t<AttributeType>, ForEachFunc>()(MapEntry.Key, Func, MapEntry.Value.Get())
```

<a id="sym-1464936"></a>

## CreateTypeImpl::Dispatch

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2589 · function

```
TUniquePtr<FMeshAttributeArraySetBase> CreateTypeImpl::Dispatch(uint32 Extent)
```

AST · строки 2589–2600

```
2591 Операция — using AttributeType = typename TTupleElement<I, AttributeTypes>::Type;
2592 Если (Extent > 0)
2594   Возвращает MakeUnique<TMeshAttributeArraySet<AttributeType>>(Extent)
2596 Иначе
2598   Возвращает MakeUnique<TMeshUnboundedAttributeArraySet<AttributeType>>()
```

<a id="sym-1464937"></a>

## CreateTypeImpl::MakeJumpTable

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2604 · function

```
JumpTableType CreateTypeImpl::MakeJumpTable(TIntegerSequence<uint32,Is...>)
```

Возвращает результат JumpTableType с аргументами Dispatch<Is>.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2604–2607

```
2606 Возвращает JumpTableType(Dispatch<Is>...)
```

<a id="sym-1464938"></a>

## FAttributesSetEntry::CreateArrayOfType

Source/Runtime/MeshDescription/Public/MeshAttributeArray.h, строка 2610 · function

```
void FAttributesSetEntry::CreateArrayOfType(const uint32 Type,const uint32 Extent)
```

AST · строки 2610–2614

```
2612 Объявляет — static constexpr CreateTypeImpl::JumpTableType JumpTable = CreateTypeImpl::MakeJumpTable(TMakeIntegerSequence<uint32, TTupleArity<AttributeTypes>::Value>());
2613 Записывает в Ptr значение JumpTable.Fns[Type](Extent)
```

<a id="sym-1464939"></a>

## FMeshAttributes::FMeshAttributes

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 61 · function

```
FMeshAttributes::FMeshAttributes(FMeshDescription & InMeshDescription)
```

AST · строки 61–63

```
62 Инициализирует — : MeshDescription(InMeshDescription)
63 Пустое тело функции.
```

<a id="sym-1464940"></a>

## FMeshAttributes::~FMeshAttributes

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 65 · prototype

```
FMeshAttributes::~FMeshAttributes()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1464941"></a>

## FMeshAttributes::Register

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 67 · prototype

```
void FMeshAttributes::Register(bool bKeepExistingAttribute=false)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464400)

<a id="sym-1464942"></a>

## FMeshAttributes::IsReservedAttributeName

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 69 · function

```
bool FMeshAttributes::IsReservedAttributeName(const FName InAttributeName)
```

AST · строки 69–82

```
71 Возвращает InAttributeName == MeshAttribute::Vertex::Position || InAttributeName == MeshAttribute::VertexInstance::VertexIndex || InAttributeName == MeshAttribute::Edge::VertexIndex || InAttributeName == MeshAttribute::Triangle::VertexInstanceIndex || InAttributeName == MeshAttribute::Triangle::PolygonIndex || InAttributeName == MeshAttribute::Triangle::EdgeIndex || InAttributeName == MeshAttribute::Triangle::VertexIndex || InAttributeName == MeshAttribute::Triangle::UVIndex || InAttributeName == MeshAttribute::Triangle::PolygonGroupIndex || InAttributeName == MeshAttribute::UV::UVCoordinate || InAttributeName == MeshAttribute::Polygon::PolygonGroupIndex
```

<a id="sym-1464943"></a>

## FMeshAttributes::GetVertexPositions

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 85 · function

```
TVertexAttributesRef<FVector3f> FMeshAttributes::GetVertexPositions()
```

AST · строки 85–88

```
87 Возвращает MeshDescription.VertexAttributes().GetAttributesRef<FVector3f>(MeshAttribute::Vertex::Position)
```

<a id="sym-1464944"></a>

## FMeshAttributes::GetVertexPositions

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 90 · function

```
TVertexAttributesConstRef<FVector3f> FMeshAttributes::GetVertexPositions() const
```

AST · строки 90–93

```
92 Возвращает MeshDescription.VertexAttributes().GetAttributesRef<FVector3f>(MeshAttribute::Vertex::Position)
```

<a id="sym-1464945"></a>

## FMeshAttributes::GetVertexInstanceVertexIndices

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 96 · function

```
TVertexInstanceAttributesRef<FVertexID> FMeshAttributes::GetVertexInstanceVertexIndices()
```

AST · строки 96–99

```
98 Возвращает MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVertexID>(MeshAttribute::VertexInstance::VertexIndex)
```

<a id="sym-1464946"></a>

## FMeshAttributes::GetVertexInstanceVertexIndices

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 101 · function

```
TVertexInstanceAttributesConstRef<FVertexID> FMeshAttributes::GetVertexInstanceVertexIndices() const
```

AST · строки 101–104

```
103 Возвращает MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVertexID>(MeshAttribute::VertexInstance::VertexIndex)
```

<a id="sym-1464947"></a>

## FMeshAttributes::GetEdgeVertexIndices

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 107 · function

```
TEdgeAttributesRef<TArrayView<FVertexID>> FMeshAttributes::GetEdgeVertexIndices()
```

AST · строки 107–110

```
109 Возвращает MeshDescription.EdgeAttributes().GetAttributesRef<TArrayView<FVertexID>>(MeshAttribute::Edge::VertexIndex)
```

<a id="sym-1464948"></a>

## FMeshAttributes::GetEdgeVertexIndices

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 112 · function

```
TEdgeAttributesConstRef<TArrayView<FVertexID>> FMeshAttributes::GetEdgeVertexIndices() const
```

AST · строки 112–115

```
114 Возвращает MeshDescription.EdgeAttributes().GetAttributesRef<TArrayView<FVertexID>>(MeshAttribute::Edge::VertexIndex)
```

<a id="sym-1464949"></a>

## FMeshAttributes::GetTriangleVertexInstanceIndices

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 118 · function

```
TTriangleAttributesRef<TArrayView<FVertexInstanceID>> FMeshAttributes::GetTriangleVertexInstanceIndices()
```

AST · строки 118–121

```
120 Возвращает MeshDescription.TriangleAttributes().GetAttributesRef<TArrayView<FVertexInstanceID>>(MeshAttribute::Triangle::VertexInstanceIndex)
```

<a id="sym-1464950"></a>

## FMeshAttributes::GetTriangleVertexInstanceIndices

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 123 · function

```
TTriangleAttributesConstRef<TArrayView<FVertexInstanceID>> FMeshAttributes::GetTriangleVertexInstanceIndices() const
```

AST · строки 123–126

```
125 Возвращает MeshDescription.TriangleAttributes().GetAttributesRef<TArrayView<FVertexInstanceID>>(MeshAttribute::Triangle::VertexInstanceIndex)
```

<a id="sym-1464951"></a>

## FMeshAttributes::GetTriangleEdgeIndices

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 129 · function

```
TTriangleAttributesRef<TArrayView<FEdgeID>> FMeshAttributes::GetTriangleEdgeIndices()
```

AST · строки 129–132

```
131 Возвращает MeshDescription.TriangleAttributes().GetAttributesRef<TArrayView<FEdgeID>>(MeshAttribute::Triangle::EdgeIndex)
```

<a id="sym-1464952"></a>

## FMeshAttributes::GetTriangleEdgeIndices

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 134 · function

```
TTriangleAttributesConstRef<TArrayView<FEdgeID>> FMeshAttributes::GetTriangleEdgeIndices() const
```

AST · строки 134–137

```
136 Возвращает MeshDescription.TriangleAttributes().GetAttributesRef<TArrayView<FEdgeID>>(MeshAttribute::Triangle::EdgeIndex)
```

<a id="sym-1464953"></a>

## FMeshAttributes::GetTriangleVertexIndices

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 140 · function

```
TTriangleAttributesRef<TArrayView<FVertexID>> FMeshAttributes::GetTriangleVertexIndices()
```

AST · строки 140–143

```
142 Возвращает MeshDescription.TriangleAttributes().GetAttributesRef<TArrayView<FVertexID>>(MeshAttribute::Triangle::VertexIndex)
```

<a id="sym-1464954"></a>

## FMeshAttributes::GetTriangleVertexIndices

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 145 · function

```
TTriangleAttributesConstRef<TArrayView<FVertexID>> FMeshAttributes::GetTriangleVertexIndices() const
```

AST · строки 145–148

```
147 Возвращает MeshDescription.TriangleAttributes().GetAttributesRef<TArrayView<FVertexID>>(MeshAttribute::Triangle::VertexIndex)
```

<a id="sym-1464955"></a>

## FMeshAttributes::GetTriangleUVIndices

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 151 · function

```
TTriangleAttributesRef<TArrayView<FUVID>> FMeshAttributes::GetTriangleUVIndices()
```

AST · строки 151–154

```
153 Возвращает MeshDescription.TriangleAttributes().GetAttributesRef<TArrayView<FUVID>>(MeshAttribute::Triangle::UVIndex)
```

<a id="sym-1464956"></a>

## FMeshAttributes::GetTriangleUVIndices

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 156 · function

```
TTriangleAttributesConstRef<TArrayView<FUVID>> FMeshAttributes::GetTriangleUVIndices() const
```

AST · строки 156–159

```
158 Возвращает MeshDescription.TriangleAttributes().GetAttributesRef<TArrayView<FUVID>>(MeshAttribute::Triangle::UVIndex)
```

<a id="sym-1464957"></a>

## FMeshAttributes::GetUVCoordinates

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 162 · function

```
TUVAttributesRef<FVector2f> FMeshAttributes::GetUVCoordinates(int32 UVChannel)
```

AST · строки 162–165

```
164 Возвращает MeshDescription.UVAttributes(UVChannel).GetAttributesRef<FVector2f>(MeshAttribute::UV::UVCoordinate)
```

<a id="sym-1464958"></a>

## FMeshAttributes::GetUVCoordinates

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 167 · function

```
TUVAttributesConstRef<FVector2f> FMeshAttributes::GetUVCoordinates(int32 UVChannel) const
```

AST · строки 167–170

```
169 Возвращает MeshDescription.UVAttributes(UVChannel).GetAttributesRef<FVector2f>(MeshAttribute::UV::UVCoordinate)
```

<a id="sym-1464959"></a>

## FMeshAttributes::GetTrianglePolygonGroupIndices

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 173 · function

```
TTriangleAttributesRef<FPolygonGroupID> FMeshAttributes::GetTrianglePolygonGroupIndices()
```

AST · строки 173–176

```
175 Возвращает MeshDescription.TriangleAttributes().GetAttributesRef<FPolygonGroupID>(MeshAttribute::Triangle::PolygonGroupIndex)
```

<a id="sym-1464960"></a>

## FMeshAttributes::GetTrianglePolygonGroupIndices

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 178 · function

```
TTriangleAttributesConstRef<FPolygonGroupID> FMeshAttributes::GetTrianglePolygonGroupIndices() const
```

AST · строки 178–181

```
180 Возвращает MeshDescription.TriangleAttributes().GetAttributesRef<FPolygonGroupID>(MeshAttribute::Triangle::PolygonGroupIndex)
```

<a id="sym-1464961"></a>

## FMeshAttributes::GetPolygonPolygonGroupIndices

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 184 · function

```
TPolygonAttributesRef<FPolygonGroupID> FMeshAttributes::GetPolygonPolygonGroupIndices()
```

AST · строки 184–187

```
186 Возвращает MeshDescription.PolygonAttributes().GetAttributesRef<FPolygonGroupID>(MeshAttribute::Polygon::PolygonGroupIndex)
```

<a id="sym-1464962"></a>

## FMeshAttributes::GetPolygonPolygonGroupIndices

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 189 · function

```
TPolygonAttributesConstRef<FPolygonGroupID> FMeshAttributes::GetPolygonPolygonGroupIndices() const
```

AST · строки 189–192

```
191 Возвращает MeshDescription.PolygonAttributes().GetAttributesRef<FPolygonGroupID>(MeshAttribute::Polygon::PolygonGroupIndex)
```

<a id="sym-1464963"></a>

## FMeshConstAttributes::FMeshConstAttributes

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 203 · function

```
FMeshConstAttributes::FMeshConstAttributes(const FMeshDescription & InMeshDescription)
```

AST · строки 203–205

```
204 Инициализирует — : MeshDescription(InMeshDescription)
205 Пустое тело функции.
```

<a id="sym-1464964"></a>

## FMeshConstAttributes::GetVertexPositions

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 208 · function

```
TVertexAttributesConstRef<FVector3f> FMeshConstAttributes::GetVertexPositions() const
```

AST · строки 208–208

```
208 Возвращает MeshDescription.VertexAttributes().GetAttributesRef<FVector3f>(MeshAttribute::Vertex::Position)
```

<a id="sym-1464965"></a>

## FMeshConstAttributes::GetVertexInstanceVertexIndices

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 211 · function

```
TVertexInstanceAttributesConstRef<FVertexID> FMeshConstAttributes::GetVertexInstanceVertexIndices() const
```

AST · строки 211–214

```
213 Возвращает MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVertexID>(MeshAttribute::VertexInstance::VertexIndex)
```

<a id="sym-1464966"></a>

## FMeshConstAttributes::GetEdgeVertexIndices

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 217 · function

```
TEdgeAttributesConstRef<TArrayView<FVertexID>> FMeshConstAttributes::GetEdgeVertexIndices() const
```

AST · строки 217–220

```
219 Возвращает MeshDescription.EdgeAttributes().GetAttributesRef<TArrayView<FVertexID>>(MeshAttribute::Edge::VertexIndex)
```

<a id="sym-1464967"></a>

## FMeshConstAttributes::GetTriangleVertexInstanceIndices

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 223 · function

```
TTriangleAttributesConstRef<TArrayView<FVertexInstanceID>> FMeshConstAttributes::GetTriangleVertexInstanceIndices() const
```

AST · строки 223–226

```
225 Возвращает MeshDescription.TriangleAttributes().GetAttributesRef<TArrayView<FVertexInstanceID>>(MeshAttribute::Triangle::VertexInstanceIndex)
```

<a id="sym-1464968"></a>

## FMeshConstAttributes::GetTriangleEdgeIndices

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 229 · function

```
TTriangleAttributesConstRef<TArrayView<FEdgeID>> FMeshConstAttributes::GetTriangleEdgeIndices() const
```

AST · строки 229–232

```
231 Возвращает MeshDescription.TriangleAttributes().GetAttributesRef<TArrayView<FEdgeID>>(MeshAttribute::Triangle::EdgeIndex)
```

<a id="sym-1464969"></a>

## FMeshConstAttributes::GetTriangleVertexIndices

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 235 · function

```
TTriangleAttributesConstRef<TArrayView<FVertexID>> FMeshConstAttributes::GetTriangleVertexIndices() const
```

AST · строки 235–238

```
237 Возвращает MeshDescription.TriangleAttributes().GetAttributesRef<TArrayView<FVertexID>>(MeshAttribute::Triangle::VertexIndex)
```

<a id="sym-1464970"></a>

## FMeshConstAttributes::GetTriangleUVIndices

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 241 · function

```
TTriangleAttributesConstRef<TArrayView<FUVID>> FMeshConstAttributes::GetTriangleUVIndices() const
```

AST · строки 241–244

```
243 Возвращает MeshDescription.TriangleAttributes().GetAttributesRef<TArrayView<FUVID>>(MeshAttribute::Triangle::UVIndex)
```

<a id="sym-1464971"></a>

## FMeshConstAttributes::GetUVCoordinates

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 247 · function

```
TUVAttributesConstRef<FVector2f> FMeshConstAttributes::GetUVCoordinates(int32 UVChannel) const
```

AST · строки 247–250

```
249 Возвращает MeshDescription.UVAttributes(UVChannel).GetAttributesRef<FVector2f>(MeshAttribute::UV::UVCoordinate)
```

<a id="sym-1464972"></a>

## FMeshConstAttributes::GetTrianglePolygonGroupIndices

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 253 · function

```
TTriangleAttributesConstRef<FPolygonGroupID> FMeshConstAttributes::GetTrianglePolygonGroupIndices() const
```

AST · строки 253–256

```
255 Возвращает MeshDescription.TriangleAttributes().GetAttributesRef<FPolygonGroupID>(MeshAttribute::Triangle::PolygonGroupIndex)
```

<a id="sym-1464973"></a>

## FMeshConstAttributes::GetPolygonPolygonGroupIndices

Source/Runtime/MeshDescription/Public/MeshAttributes.h, строка 259 · function

```
TPolygonAttributesConstRef<FPolygonGroupID> FMeshConstAttributes::GetPolygonPolygonGroupIndices() const
```

AST · строки 259–262

```
261 Возвращает MeshDescription.PolygonAttributes().GetAttributesRef<FPolygonGroupID>(MeshAttribute::Polygon::PolygonGroupIndex)
```

<a id="sym-1464974"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 90 · prototype

```
ENUM_CLASS_FLAGS(EComputeNTBsOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1464975"></a>

## FMeshDescription::FMeshDescription

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 99 · prototype

```
FMeshDescription::FMeshDescription()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464401)

Комментарий исходника

```
Mesh description should be a moveable type.
Hence explicitly declare all the below as defaulted, to ensure they will be generated by the compiler.
```

<a id="sym-1464976"></a>

## FMeshDescription::~FMeshDescription

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 100 · prototype

```
FMeshDescription::~FMeshDescription()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1464977"></a>

## FMeshDescription::FMeshDescription

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 101 · prototype

```
FMeshDescription::FMeshDescription(const FMeshDescription &)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464402)

<a id="sym-1464978"></a>

## FMeshDescription::operator =

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 102 · prototype

```
FMeshDescription & FMeshDescription::operator =(const FMeshDescription &)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464403)

<a id="sym-1464979"></a>

## FMeshDescription::FMeshDescription

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 103 · prototype

```
FMeshDescription::FMeshDescription(FMeshDescription &&)
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1464980"></a>

## FMeshDescription::operator =

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 104 · prototype

```
FMeshDescription & FMeshDescription::operator =(FMeshDescription &&)
```

Явное объявление · строки 104–104

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1464981"></a>

## operator <<

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 106 · function

```
FArchive & operator <<(FArchive & Ar,FMeshDescription & MeshDescription)
```

Границы Ctags · строки 106–110

```
108 Вызывает MeshDescription.Serialize(Ar)
109 Возвращает Ar
```

<a id="sym-1464982"></a>

## FMeshDescription::GetSerializationFormatVersions

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 112 · prototype

```
TConstArrayView<TPair<FGuid,int32>> FMeshDescription::GetSerializationFormatVersions()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464407)

<a id="sym-1464983"></a>

## FMeshDescription::Serialize

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 115 · prototype

```
void FMeshDescription::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464408)

Комментарий исходника

```
Serialize the mesh description
```

<a id="sym-1464984"></a>

## FMeshDescription::SerializeLegacy

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 118 · prototype

```
void FMeshDescription::SerializeLegacy(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1465.md#sym-1464421)

Комментарий исходника

```
Legacy serialization for old assets
```

<a id="sym-1464985"></a>

## FMeshDescription::Empty

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 121 · prototype

```
void FMeshDescription::Empty()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464425)

Комментарий исходника

```
Empty the meshdescription
```

<a id="sym-1464986"></a>

## FMeshDescription::ResetIndexers

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 124 · prototype

```
void FMeshDescription::ResetIndexers()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464422)

Комментарий исходника

```
Operations on all the indexers
```

<a id="sym-1464987"></a>

## FMeshDescription::BuildIndexers

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 125 · prototype

```
void FMeshDescription::BuildIndexers()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464423)

<a id="sym-1464988"></a>

## FMeshDescription::RebuildIndexers

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 126 · prototype

```
void FMeshDescription::RebuildIndexers()
```

[Разбор связанной реализации](symbols-1465.md#sym-1464424)

<a id="sym-1464989"></a>

## FMeshDescription::IsEmpty

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 129 · prototype

```
bool FMeshDescription::IsEmpty() const
```

[Разбор связанной реализации](symbols-1465.md#sym-1464426)

Комментарий исходника

```
Return whether the mesh description is empty
```

<a id="sym-1464990"></a>

## FMeshDescription::Vertices

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 131 · function

```
FVertexArray & FMeshDescription::Vertices()
```

Границы Ctags · строки 131–131

```
131 Возвращает static_cast<TMeshElementContainer<FVertexID>&>(VertexElements->Get())
```

<a id="sym-1464991"></a>

## FMeshDescription::Vertices

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 132 · function

```
const FVertexArray & FMeshDescription::Vertices() const
```

Границы Ctags · строки 132–132

```
132 Возвращает static_cast<const TMeshElementContainer<FVertexID>&>(VertexElements->Get())
```

<a id="sym-1464992"></a>

## FMeshDescription::VertexInstances

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 134 · function

```
FVertexInstanceArray & FMeshDescription::VertexInstances()
```

Границы Ctags · строки 134–134

```
134 Возвращает static_cast<TMeshElementContainer<FVertexInstanceID>&>(VertexInstanceElements->Get())
```

<a id="sym-1464993"></a>

## FMeshDescription::VertexInstances

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 135 · function

```
const FVertexInstanceArray & FMeshDescription::VertexInstances() const
```

Границы Ctags · строки 135–135

```
135 Возвращает static_cast<const TMeshElementContainer<FVertexInstanceID>&>(VertexInstanceElements->Get())
```

<a id="sym-1464994"></a>

## FMeshDescription::Edges

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 137 · function

```
FEdgeArray & FMeshDescription::Edges()
```

Границы Ctags · строки 137–137

```
137 Возвращает static_cast<TMeshElementContainer<FEdgeID>&>(EdgeElements->Get())
```

<a id="sym-1464995"></a>

## FMeshDescription::Edges

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 138 · function

```
const FEdgeArray & FMeshDescription::Edges() const
```

Границы Ctags · строки 138–138

```
138 Возвращает static_cast<const TMeshElementContainer<FEdgeID>&>(EdgeElements->Get())
```

<a id="sym-1464996"></a>

## FMeshDescription::UVs

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 140 · function

```
FUVArray & FMeshDescription::UVs(int32 Index)
```

Границы Ctags · строки 140–140

```
140 Возвращает static_cast<TMeshElementContainer<FUVID>&>(UVElements->Get(Index))
```

<a id="sym-1464997"></a>

## FMeshDescription::UVs

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 141 · function

```
const FUVArray & FMeshDescription::UVs(int32 Index) const
```

Границы Ctags · строки 141–141

```
141 Возвращает static_cast<const TMeshElementContainer<FUVID>&>(UVElements->Get(Index))
```

<a id="sym-1464998"></a>

## FMeshDescription::Triangles

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 143 · function

```
FTriangleArray & FMeshDescription::Triangles()
```

Границы Ctags · строки 143–143

```
143 Возвращает static_cast<TMeshElementContainer<FTriangleID>&>(TriangleElements->Get())
```

<a id="sym-1464999"></a>

## FMeshDescription::Triangles

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 144 · function

```
const FTriangleArray & FMeshDescription::Triangles() const
```

Границы Ctags · строки 144–144

```
144 Возвращает static_cast<const TMeshElementContainer<FTriangleID>&>(TriangleElements->Get())
```

<a id="sym-1465000"></a>

## FMeshDescription::Polygons

Source/Runtime/MeshDescription/Public/MeshDescription.h, строка 146 · function

```
FPolygonArray & FMeshDescription::Polygons()
```

Границы Ctags · строки 146–146

```
146 Возвращает static_cast<TMeshElementContainer<FPolygonID>&>(PolygonElements->Get())
```

