# Записи 96001–97000

[По модулям](README.md) · [Предыдущий том](symbols-0096.md) · [Следующий том](symbols-0098.md)

<a id="sym-96001"></a>

## FLegacyDNAReader::GetVertexPosition

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 757 · function

```
FVector FLegacyDNAReader::GetVertexPosition(uint16 MeshIndex,uint32 VertexIndex) const
```

AST · строки 757–762

```
759 Объявляет — const auto Position = ReaderPtr->getVertexPosition(MeshIndex, VertexIndex);
761 Возвращает FVector(Position.x, Position.z, Position.y)
```

<a id="sym-96002"></a>

## FLegacyDNAReader::GetVertexPositionXs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 765 · function

```
TArrayView<const float> FLegacyDNAReader::GetVertexPositionXs(uint16 MeshIndex) const
```

AST · строки 765–770

```
768 Объявляет — const auto Values = ReaderPtr->getVertexPositionXs(MeshIndex);
769 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96003"></a>

## FLegacyDNAReader::GetVertexPositionYs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 773 · function

```
TArrayView<const float> FLegacyDNAReader::GetVertexPositionYs(uint16 MeshIndex) const
```

AST · строки 773–778

```
776 Объявляет — const auto Values = ReaderPtr->getVertexPositionZs(MeshIndex);
777 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96004"></a>

## FLegacyDNAReader::GetVertexPositionZs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 781 · function

```
TArrayView<const float> FLegacyDNAReader::GetVertexPositionZs(uint16 MeshIndex) const
```

AST · строки 781–786

```
784 Объявляет — const auto Values = ReaderPtr->getVertexPositionYs(MeshIndex);
785 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96005"></a>

## FLegacyDNAReader::GetVertexTextureCoordinateCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 789 · function

```
uint32 FLegacyDNAReader::GetVertexTextureCoordinateCount(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->getVertexTextureCoordinateCount с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 789–792

```
791 Возвращает ReaderPtr->getVertexTextureCoordinateCount(MeshIndex)
```

<a id="sym-96006"></a>

## FLegacyDNAReader::GetVertexTextureCoordinate

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 795 · function

```
FTextureCoordinate FLegacyDNAReader::GetVertexTextureCoordinate(uint16 MeshIndex,uint32 TextureCoordinateIndex) const
```

AST · строки 795–799

```
797 Объявляет — const auto Coordinate = ReaderPtr->getVertexTextureCoordinate(MeshIndex, TextureCoordinateIndex);
798 Возвращает FTextureCoordinate{ Coordinate.u, Coordinate.v }
```

<a id="sym-96007"></a>

## FLegacyDNAReader::GetVertexNormalCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 802 · function

```
uint32 FLegacyDNAReader::GetVertexNormalCount(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->getVertexNormalCount с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 802–805

```
804 Возвращает ReaderPtr->getVertexNormalCount(MeshIndex)
```

<a id="sym-96008"></a>

## FLegacyDNAReader::GetVertexNormal

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 808 · function

```
FVector FLegacyDNAReader::GetVertexNormal(uint16 MeshIndex,uint32 NormalIndex) const
```

AST · строки 808–813

```
810 Объявляет — const auto Normal = ReaderPtr->getVertexNormal(MeshIndex, NormalIndex);
812 Возвращает FVector(Normal.x, Normal.z, Normal.y)
```

<a id="sym-96009"></a>

## FLegacyDNAReader::GetFaceCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 816 · function

```
uint32 FLegacyDNAReader::GetFaceCount(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->getFaceCount с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 816–819

```
818 Возвращает ReaderPtr->getFaceCount(MeshIndex)
```

<a id="sym-96010"></a>

## FLegacyDNAReader::GetFaceVertexLayoutIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 822 · function

```
TArrayView<const uint32> FLegacyDNAReader::GetFaceVertexLayoutIndices(uint16 MeshIndex,uint32 FaceIndex) const
```

AST · строки 822–826

```
824 Объявляет — const auto Indices = ReaderPtr->getFaceVertexLayoutIndices(MeshIndex, FaceIndex);
825 Возвращает TArrayView<const uint32>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-96011"></a>

## FLegacyDNAReader::GetVertexLayoutCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 829 · function

```
uint32 FLegacyDNAReader::GetVertexLayoutCount(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->getVertexLayoutCount с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 829–832

```
831 Возвращает ReaderPtr->getVertexLayoutCount(MeshIndex)
```

<a id="sym-96012"></a>

## FLegacyDNAReader::GetVertexLayout

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 835 · function

```
FVertexLayout FLegacyDNAReader::GetVertexLayout(uint16 MeshIndex,uint32 LayoutIndex) const
```

AST · строки 835–839

```
837 Объявляет — const auto Layout = ReaderPtr->getVertexLayout(MeshIndex, LayoutIndex);
838 Возвращает FVertexLayout{ static_cast<int32>(Layout.position), static_cast<int32>(Layout.textureCoordinate), static_cast<int32>(Layout.normal) }
```

<a id="sym-96013"></a>

## FLegacyDNAReader::GetMaximumInfluencePerVertex

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 842 · function

```
uint16 FLegacyDNAReader::GetMaximumInfluencePerVertex(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->getMaximumInfluencePerVertex с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 842–845

```
844 Возвращает ReaderPtr->getMaximumInfluencePerVertex(MeshIndex)
```

<a id="sym-96014"></a>

## FLegacyDNAReader::GetSkinWeightsCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 848 · function

```
uint32 FLegacyDNAReader::GetSkinWeightsCount(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->getSkinWeightsCount с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 848–851

```
850 Возвращает ReaderPtr->getSkinWeightsCount(MeshIndex)
```

<a id="sym-96015"></a>

## FLegacyDNAReader::GetSkinWeightsValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 854 · function

```
TArrayView<const float> FLegacyDNAReader::GetSkinWeightsValues(uint16 MeshIndex,uint32 VertexIndex) const
```

AST · строки 854–858

```
856 Объявляет — const auto Values = ReaderPtr->getSkinWeightsValues(MeshIndex, VertexIndex);
857 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96016"></a>

## FLegacyDNAReader::GetSkinWeightsJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 861 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetSkinWeightsJointIndices(uint16 MeshIndex,uint32 VertexIndex) const
```

AST · строки 861–865

```
863 Объявляет — const auto Indices = ReaderPtr->getSkinWeightsJointIndices(MeshIndex, VertexIndex);
864 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-96017"></a>

## FLegacyDNAReader::GetBlendShapeTargetCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 868 · function

```
uint16 FLegacyDNAReader::GetBlendShapeTargetCount(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->getBlendShapeTargetCount с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 868–871

```
870 Возвращает ReaderPtr->getBlendShapeTargetCount(MeshIndex)
```

<a id="sym-96018"></a>

## FLegacyDNAReader::GetBlendShapeChannelIndex

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 874 · function

```
uint16 FLegacyDNAReader::GetBlendShapeChannelIndex(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

Возвращает результат ReaderPtr->getBlendShapeChannelIndex с аргументами MeshIndex, BlendShapeTargetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 874–877

```
876 Возвращает ReaderPtr->getBlendShapeChannelIndex(MeshIndex, BlendShapeTargetIndex)
```

<a id="sym-96019"></a>

## FLegacyDNAReader::GetBlendShapeTargetDeltaCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 880 · function

```
uint32 FLegacyDNAReader::GetBlendShapeTargetDeltaCount(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

Возвращает результат ReaderPtr->getBlendShapeTargetDeltaCount с аргументами MeshIndex, BlendShapeTargetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 880–883

```
882 Возвращает ReaderPtr->getBlendShapeTargetDeltaCount(MeshIndex, BlendShapeTargetIndex)
```

<a id="sym-96020"></a>

## FLegacyDNAReader::GetBlendShapeTargetDelta

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 886 · function

```
FVector FLegacyDNAReader::GetBlendShapeTargetDelta(uint16 MeshIndex,uint16 BlendShapeTargetIndex,uint32 DeltaIndex) const
```

AST · строки 886–891

```
888 Объявляет — const auto Delta = ReaderPtr->getBlendShapeTargetDelta(MeshIndex, BlendShapeTargetIndex, DeltaIndex);
890 Возвращает FVector(Delta.x, Delta.z, Delta.y)
```

<a id="sym-96021"></a>

## FLegacyDNAReader::GetBlendShapeTargetDeltaXs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 894 · function

```
TArrayView<const float> FLegacyDNAReader::GetBlendShapeTargetDeltaXs(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

AST · строки 894–899

```
897 Объявляет — const auto Values = ReaderPtr->getBlendShapeTargetDeltaXs(MeshIndex, BlendShapeTargetIndex);
898 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96022"></a>

## FLegacyDNAReader::GetBlendShapeTargetDeltaYs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 902 · function

```
TArrayView<const float> FLegacyDNAReader::GetBlendShapeTargetDeltaYs(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

AST · строки 902–907

```
905 Объявляет — const auto Values = ReaderPtr->getBlendShapeTargetDeltaZs(MeshIndex, BlendShapeTargetIndex);
906 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96023"></a>

## FLegacyDNAReader::GetBlendShapeTargetDeltaZs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 910 · function

```
TArrayView<const float> FLegacyDNAReader::GetBlendShapeTargetDeltaZs(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

AST · строки 910–915

```
913 Объявляет — const auto Values = ReaderPtr->getBlendShapeTargetDeltaYs(MeshIndex, BlendShapeTargetIndex);
914 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96024"></a>

## FLegacyDNAReader::GetBlendShapeTargetVertexIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 918 · function

```
TArrayView<const uint32> FLegacyDNAReader::GetBlendShapeTargetVertexIndices(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

AST · строки 918–922

```
920 Объявляет — const auto Indices = ReaderPtr->getBlendShapeTargetVertexIndices(MeshIndex, BlendShapeTargetIndex);
921 Возвращает TArrayView<const uint32>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-96025"></a>

## FLegacyDNAReader::GetMLControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 925 · function

```
uint16 FLegacyDNAReader::GetMLControlCount() const
```

Возвращает результат ReaderPtr->getMLControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 925–928

```
927 Возвращает ReaderPtr->getMLControlCount()
```

<a id="sym-96026"></a>

## FLegacyDNAReader::GetMLControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 931 · function

```
FString FLegacyDNAReader::GetMLControlName(uint16 Index) const
```

AST · строки 931–934

```
933 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getMLControlName(Index).data()))
```

<a id="sym-96027"></a>

## FLegacyDNAReader::GetNeuralNetworkCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 937 · function

```
uint16 FLegacyDNAReader::GetNeuralNetworkCount() const
```

Возвращает результат ReaderPtr->getNeuralNetworkCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 937–940

```
939 Возвращает ReaderPtr->getNeuralNetworkCount()
```

<a id="sym-96028"></a>

## FLegacyDNAReader::GetNeuralNetworkIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 943 · function

```
uint16 FLegacyDNAReader::GetNeuralNetworkIndexListCount() const
```

Возвращает результат ReaderPtr->getNeuralNetworkIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 943–946

```
945 Возвращает ReaderPtr->getNeuralNetworkIndexListCount()
```

<a id="sym-96029"></a>

## FLegacyDNAReader::GetNeuralNetworkIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 949 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetNeuralNetworkIndicesForLOD(uint16 LOD) const
```

AST · строки 949–953

```
951 Объявляет — const auto Values = ReaderPtr->getNeuralNetworkIndicesForLOD(LOD);
952 Возвращает TArrayView<const uint16>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96030"></a>

## FLegacyDNAReader::GetMeshRegionCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 956 · function

```
uint16 FLegacyDNAReader::GetMeshRegionCount(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->getMeshRegionCount с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 956–959

```
958 Возвращает ReaderPtr->getMeshRegionCount(MeshIndex)
```

<a id="sym-96031"></a>

## FLegacyDNAReader::GetMeshRegionName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 962 · function

```
FString FLegacyDNAReader::GetMeshRegionName(uint16 MeshIndex,uint16 RegionIndex) const
```

AST · строки 962–965

```
964 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getMeshRegionName(MeshIndex, RegionIndex).data()))
```

<a id="sym-96032"></a>

## FLegacyDNAReader::GetNeuralNetworkIndicesForMeshRegion

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 968 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetNeuralNetworkIndicesForMeshRegion(uint16 MeshIndex,uint16 RegionIndex) const
```

AST · строки 968–972

```
970 Объявляет — const auto Values = ReaderPtr->getNeuralNetworkIndicesForMeshRegion(MeshIndex, RegionIndex);
971 Возвращает TArrayView<const uint16>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96033"></a>

## FLegacyDNAReader::GetNeuralNetworkInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 975 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetNeuralNetworkInputIndices(uint16 NetIndex) const
```

AST · строки 975–979

```
977 Объявляет — const auto Values = ReaderPtr->getNeuralNetworkInputIndices(NetIndex);
978 Возвращает TArrayView<const uint16>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96034"></a>

## FLegacyDNAReader::GetNeuralNetworkOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 982 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetNeuralNetworkOutputIndices(uint16 NetIndex) const
```

AST · строки 982–986

```
984 Объявляет — const auto Values = ReaderPtr->getNeuralNetworkOutputIndices(NetIndex);
985 Возвращает TArrayView<const uint16>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96035"></a>

## FLegacyDNAReader::GetNeuralNetworkLayerCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 989 · function

```
uint16 FLegacyDNAReader::GetNeuralNetworkLayerCount(uint16 NetIndex) const
```

Возвращает результат ReaderPtr->getNeuralNetworkLayerCount с аргументами NetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 989–992

```
991 Возвращает ReaderPtr->getNeuralNetworkLayerCount(NetIndex)
```

<a id="sym-96036"></a>

## FLegacyDNAReader::GetNeuralNetworkLayerActivationFunction

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 995 · function

```
EActivationFunction FLegacyDNAReader::GetNeuralNetworkLayerActivationFunction(uint16 NetIndex,uint16 LayerIndex) const
```

AST · строки 995–998

```
997 Возвращает static_cast<EActivationFunction>(ReaderPtr->getNeuralNetworkLayerActivationFunction(NetIndex, LayerIndex))
```

<a id="sym-96037"></a>

## FLegacyDNAReader::GetNeuralNetworkLayerActivationFunctionParameters

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1001 · function

```
TArrayView<const float> FLegacyDNAReader::GetNeuralNetworkLayerActivationFunctionParameters(uint16 NetIndex,uint16 LayerIndex) const
```

AST · строки 1001–1005

```
1003 Объявляет — const auto Values = ReaderPtr->getNeuralNetworkLayerActivationFunctionParameters(NetIndex, LayerIndex);
1004 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96038"></a>

## FLegacyDNAReader::GetNeuralNetworkLayerBiases

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1008 · function

```
TArrayView<const float> FLegacyDNAReader::GetNeuralNetworkLayerBiases(uint16 NetIndex,uint16 LayerIndex) const
```

AST · строки 1008–1012

```
1010 Объявляет — const auto Values = ReaderPtr->getNeuralNetworkLayerBiases(NetIndex, LayerIndex);
1011 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96039"></a>

## FLegacyDNAReader::GetNeuralNetworkLayerWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1015 · function

```
TArrayView<const float> FLegacyDNAReader::GetNeuralNetworkLayerWeights(uint16 NetIndex,uint16 LayerIndex) const
```

AST · строки 1015–1019

```
1017 Объявляет — const auto Values = ReaderPtr->getNeuralNetworkLayerWeights(NetIndex, LayerIndex);
1018 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96040"></a>

## FLegacyDNAReader::GetJointTranslationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1022 · function

```
ETranslationRepresentation FLegacyDNAReader::GetJointTranslationRepresentation(uint16 JointIndex) const
```

AST · строки 1022–1025

```
1024 Возвращает static_cast<ETranslationRepresentation>(ReaderPtr->getJointTranslationRepresentation(JointIndex))
```

<a id="sym-96041"></a>

## FLegacyDNAReader::GetJointRotationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1028 · function

```
ERotationRepresentation FLegacyDNAReader::GetJointRotationRepresentation(uint16 JointIndex) const
```

AST · строки 1028–1031

```
1030 Возвращает static_cast<ERotationRepresentation>(ReaderPtr->getJointRotationRepresentation(JointIndex))
```

<a id="sym-96042"></a>

## FLegacyDNAReader::GetJointScaleRepresentation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1034 · function

```
EScaleRepresentation FLegacyDNAReader::GetJointScaleRepresentation(uint16 JointIndex) const
```

AST · строки 1034–1037

```
1036 Возвращает static_cast<EScaleRepresentation>(ReaderPtr->getJointScaleRepresentation(JointIndex))
```

<a id="sym-96043"></a>

## FLegacyDNAReader::GetRBFPoseCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1040 · function

```
uint16 FLegacyDNAReader::GetRBFPoseCount() const
```

Возвращает результат ReaderPtr->getRBFPoseCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1040–1043

```
1042 Возвращает ReaderPtr->getRBFPoseCount()
```

<a id="sym-96044"></a>

## FLegacyDNAReader::GetRBFPoseName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1046 · function

```
FString FLegacyDNAReader::GetRBFPoseName(uint16 PoseIndex) const
```

AST · строки 1046–1049

```
1048 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getRBFPoseName(PoseIndex).data()))
```

<a id="sym-96045"></a>

## FLegacyDNAReader::GetRBFPoseJointOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1052 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetRBFPoseJointOutputIndices(uint16 PoseIndex) const
```

AST · строки 1052–1056

```
1054 Объявляет — const auto Indices = ReaderPtr->getRBFPoseJointOutputIndices(PoseIndex);
1055 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-96046"></a>

## FLegacyDNAReader::GetRBFPoseBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1059 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetRBFPoseBlendShapeChannelOutputIndices(uint16 PoseIndex) const
```

AST · строки 1059–1063

```
1061 Объявляет — const auto Indices = ReaderPtr->getRBFPoseBlendShapeChannelOutputIndices(PoseIndex);
1062 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-96047"></a>

## FLegacyDNAReader::GetRBFPoseAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1066 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetRBFPoseAnimatedMapOutputIndices(uint16 PoseIndex) const
```

AST · строки 1066–1070

```
1068 Объявляет — const auto Indices = ReaderPtr->getRBFPoseAnimatedMapOutputIndices(PoseIndex);
1069 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-96048"></a>

## FLegacyDNAReader::GetRBFPoseJointOutputValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1073 · function

```
TArrayView<const float> FLegacyDNAReader::GetRBFPoseJointOutputValues(uint16 PoseIndex) const
```

AST · строки 1073–1077

```
1075 Объявляет — const auto Values = ReaderPtr->getRBFPoseJointOutputValues(PoseIndex);
1076 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96049"></a>

## FLegacyDNAReader::GetRBFPoseScale

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1080 · function

```
float FLegacyDNAReader::GetRBFPoseScale(uint16 PoseIndex) const
```

Возвращает результат ReaderPtr->getRBFPoseScale с аргументами PoseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1080–1083

```
1082 Возвращает ReaderPtr->getRBFPoseScale(PoseIndex)
```

<a id="sym-96050"></a>

## FLegacyDNAReader::GetRBFPoseControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1086 · function

```
uint16 FLegacyDNAReader::GetRBFPoseControlCount() const
```

Возвращает результат ReaderPtr->getRBFPoseControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1086–1089

```
1088 Возвращает ReaderPtr->getRBFPoseControlCount()
```

<a id="sym-96051"></a>

## FLegacyDNAReader::GetRBFPoseControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1092 · function

```
FString FLegacyDNAReader::GetRBFPoseControlName(uint16 PoseControlIndex) const
```

AST · строки 1092–1095

```
1094 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getRBFPoseControlName(PoseControlIndex).data()))
```

<a id="sym-96052"></a>

## FLegacyDNAReader::GetRBFPoseInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1098 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetRBFPoseInputControlIndices(uint16 PoseIndex) const
```

AST · строки 1098–1102

```
1100 Объявляет — const auto Indices = ReaderPtr->getRBFPoseInputControlIndices(PoseIndex);
1101 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-96053"></a>

## FLegacyDNAReader::GetRBFPoseOutputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1105 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetRBFPoseOutputControlIndices(uint16 PoseIndex) const
```

AST · строки 1105–1109

```
1107 Объявляет — const auto Indices = ReaderPtr->getRBFPoseOutputControlIndices(PoseIndex);
1108 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-96054"></a>

## FLegacyDNAReader::GetRBFPoseOutputControlWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1112 · function

```
TArrayView<const float> FLegacyDNAReader::GetRBFPoseOutputControlWeights(uint16 PoseIndex) const
```

AST · строки 1112–1116

```
1114 Объявляет — const auto Values = ReaderPtr->getRBFPoseOutputControlWeights(PoseIndex);
1115 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96055"></a>

## FLegacyDNAReader::GetRBFSolverCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1119 · function

```
uint16 FLegacyDNAReader::GetRBFSolverCount() const
```

Возвращает результат ReaderPtr->getRBFSolverCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1119–1122

```
1121 Возвращает ReaderPtr->getRBFSolverCount()
```

<a id="sym-96056"></a>

## FLegacyDNAReader::GetRBFSolverIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1125 · function

```
uint16 FLegacyDNAReader::GetRBFSolverIndexListCount() const
```

Возвращает результат ReaderPtr->getRBFSolverIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1125–1128

```
1127 Возвращает ReaderPtr->getRBFSolverIndexListCount()
```

<a id="sym-96057"></a>

## FLegacyDNAReader::GetRBFSolverIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1131 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetRBFSolverIndicesForLOD(uint16 LOD) const
```

AST · строки 1131–1135

```
1133 Объявляет — const auto Indices = ReaderPtr->getRBFSolverIndicesForLOD(LOD);
1134 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-96058"></a>

## FLegacyDNAReader::GetRBFSolverName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1138 · function

```
FString FLegacyDNAReader::GetRBFSolverName(uint16 SolverIndex) const
```

AST · строки 1138–1141

```
1140 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getRBFSolverName(SolverIndex).data()))
```

<a id="sym-96059"></a>

## FLegacyDNAReader::GetRBFSolverRawControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1144 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetRBFSolverRawControlIndices(uint16 SolverIndex) const
```

AST · строки 1144–1148

```
1146 Объявляет — const auto Indices = ReaderPtr->getRBFSolverRawControlIndices(SolverIndex);
1147 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-96060"></a>

## FLegacyDNAReader::GetRBFSolverPoseIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1151 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetRBFSolverPoseIndices(uint16 SolverIndex) const
```

AST · строки 1151–1155

```
1153 Объявляет — const auto Indices = ReaderPtr->getRBFSolverPoseIndices(SolverIndex);
1154 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-96061"></a>

## FLegacyDNAReader::GetRBFSolverRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1158 · function

```
TArrayView<const float> FLegacyDNAReader::GetRBFSolverRawControlValues(uint16 SolverIndex) const
```

AST · строки 1158–1162

```
1160 Объявляет — const auto Values = ReaderPtr->getRBFSolverRawControlValues(SolverIndex);
1161 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96062"></a>

## FLegacyDNAReader::GetRBFSolverType

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1165 · function

```
ERBFSolverType FLegacyDNAReader::GetRBFSolverType(uint16 SolverIndex) const
```

AST · строки 1165–1168

```
1167 Возвращает static_cast<ERBFSolverType>(ReaderPtr->getRBFSolverType(SolverIndex))
```

<a id="sym-96063"></a>

## FLegacyDNAReader::GetRBFSolverRadius

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1171 · function

```
float FLegacyDNAReader::GetRBFSolverRadius(uint16 SolverIndex) const
```

Возвращает результат ReaderPtr->getRBFSolverRadius с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1171–1174

```
1173 Возвращает ReaderPtr->getRBFSolverRadius(SolverIndex)
```

<a id="sym-96064"></a>

## FLegacyDNAReader::GetRBFSolverAutomaticRadius

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1177 · function

```
EAutomaticRadius FLegacyDNAReader::GetRBFSolverAutomaticRadius(uint16 SolverIndex) const
```

AST · строки 1177–1180

```
1179 Возвращает static_cast<EAutomaticRadius>(ReaderPtr->getRBFSolverAutomaticRadius(SolverIndex))
```

<a id="sym-96065"></a>

## FLegacyDNAReader::GetRBFSolverWeightThreshold

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1183 · function

```
float FLegacyDNAReader::GetRBFSolverWeightThreshold(uint16 SolverIndex) const
```

Возвращает результат ReaderPtr->getRBFSolverWeightThreshold с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1183–1186

```
1185 Возвращает ReaderPtr->getRBFSolverWeightThreshold(SolverIndex)
```

<a id="sym-96066"></a>

## FLegacyDNAReader::GetRBFSolverDistanceMethod

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1189 · function

```
ERBFDistanceMethod FLegacyDNAReader::GetRBFSolverDistanceMethod(uint16 SolverIndex) const
```

AST · строки 1189–1192

```
1191 Возвращает static_cast<ERBFDistanceMethod>(ReaderPtr->getRBFSolverDistanceMethod(SolverIndex))
```

<a id="sym-96067"></a>

## FLegacyDNAReader::GetRBFSolverNormalizeMethod

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1195 · function

```
ERBFNormalizeMethod FLegacyDNAReader::GetRBFSolverNormalizeMethod(uint16 SolverIndex) const
```

AST · строки 1195–1198

```
1197 Возвращает static_cast<ERBFNormalizeMethod>(ReaderPtr->getRBFSolverNormalizeMethod(SolverIndex))
```

<a id="sym-96068"></a>

## FLegacyDNAReader::GetRBFSolverFunctionType

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1201 · function

```
ERBFFunctionType FLegacyDNAReader::GetRBFSolverFunctionType(uint16 SolverIndex) const
```

AST · строки 1201–1204

```
1203 Возвращает static_cast<ERBFFunctionType>(ReaderPtr->getRBFSolverFunctionType(SolverIndex))
```

<a id="sym-96069"></a>

## FLegacyDNAReader::GetRBFSolverTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1207 · function

```
ETwistAxis FLegacyDNAReader::GetRBFSolverTwistAxis(uint16 SolverIndex) const
```

AST · строки 1207–1210

```
1209 Возвращает static_cast<ETwistAxis>(ReaderPtr->getRBFSolverTwistAxis(SolverIndex))
```

<a id="sym-96070"></a>

## FLegacyDNAReader::GetTwistCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1213 · function

```
uint16 FLegacyDNAReader::GetTwistCount() const
```

Возвращает результат ReaderPtr->getTwistCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1213–1216

```
1215 Возвращает ReaderPtr->getTwistCount()
```

<a id="sym-96071"></a>

## FLegacyDNAReader::GetTwistSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1219 · function

```
ETwistAxis FLegacyDNAReader::GetTwistSetupTwistAxis(uint16 TwistIndex) const
```

AST · строки 1219–1222

```
1221 Возвращает static_cast<ETwistAxis>(ReaderPtr->getTwistSetupTwistAxis(TwistIndex))
```

<a id="sym-96072"></a>

## FLegacyDNAReader::GetTwistInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1225 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetTwistInputControlIndices(uint16 TwistIndex) const
```

AST · строки 1225–1229

```
1227 Объявляет — const auto Indices = ReaderPtr->getTwistInputControlIndices(TwistIndex);
1228 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-96073"></a>

## FLegacyDNAReader::GetTwistOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1232 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetTwistOutputJointIndices(uint16 TwistIndex) const
```

AST · строки 1232–1236

```
1234 Объявляет — const auto Indices = ReaderPtr->getTwistOutputJointIndices(TwistIndex);
1235 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-96074"></a>

## FLegacyDNAReader::GetTwistBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1239 · function

```
TArrayView<const float> FLegacyDNAReader::GetTwistBlendWeights(uint16 TwistIndex) const
```

AST · строки 1239–1243

```
1241 Объявляет — const auto Values = ReaderPtr->getTwistBlendWeights(TwistIndex);
1242 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96075"></a>

## FLegacyDNAReader::GetSwingCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1246 · function

```
uint16 FLegacyDNAReader::GetSwingCount() const
```

Возвращает результат ReaderPtr->getSwingCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1246–1249

```
1248 Возвращает ReaderPtr->getSwingCount()
```

<a id="sym-96076"></a>

## FLegacyDNAReader::GetSwingSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1252 · function

```
ETwistAxis FLegacyDNAReader::GetSwingSetupTwistAxis(uint16 SwingIndex) const
```

AST · строки 1252–1256

```
1254 Возвращает static_cast<ETwistAxis>(ReaderPtr->getSwingSetupTwistAxis(SwingIndex))
```

<a id="sym-96077"></a>

## FLegacyDNAReader::GetSwingInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1259 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetSwingInputControlIndices(uint16 SwingIndex) const
```

AST · строки 1259–1263

```
1261 Объявляет — const auto Indices = ReaderPtr->getSwingInputControlIndices(SwingIndex);
1262 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-96078"></a>

## FLegacyDNAReader::GetSwingOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1266 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetSwingOutputJointIndices(uint16 SwingIndex) const
```

AST · строки 1266–1270

```
1268 Объявляет — const auto Indices = ReaderPtr->getSwingOutputJointIndices(SwingIndex);
1269 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-96079"></a>

## FLegacyDNAReader::GetSwingBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1273 · function

```
TArrayView<const float> FLegacyDNAReader::GetSwingBlendWeights(uint16 SwingIndex) const
```

AST · строки 1273–1277

```
1275 Объявляет — const auto Values = ReaderPtr->getSwingBlendWeights(SwingIndex);
1276 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96080"></a>

## FLegacyDNAReader::GetMLTypeCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1280 · function

```
uint16 FLegacyDNAReader::GetMLTypeCount() const
```

Возвращает результат ReaderPtr->getMLTypeCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1280–1283

```
1282 Возвращает ReaderPtr->getMLTypeCount()
```

<a id="sym-96081"></a>

## FLegacyDNAReader::GetMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1286 · function

```
uint16 FLegacyDNAReader::GetMLOperationSetCount(uint16 MLTypeIndex) const
```

Возвращает результат ReaderPtr->getMLOperationSetCount с аргументами MLTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1286–1289

```
1288 Возвращает ReaderPtr->getMLOperationSetCount(MLTypeIndex)
```

<a id="sym-96082"></a>

## FLegacyDNAReader::GetMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1292 · function

```
uint16 FLegacyDNAReader::GetMLOperationCount(uint16 MLTypeIndex,uint16 MLOperationSetIndex) const
```

Возвращает результат ReaderPtr->getMLOperationCount с аргументами MLTypeIndex, MLOperationSetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1292–1295

```
1294 Возвращает ReaderPtr->getMLOperationCount(MLTypeIndex, MLOperationSetIndex)
```

<a id="sym-96083"></a>

## FLegacyDNAReader::GetMLOperationType

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1298 · function

```
EMachineLearnedBehaviorOperationType FLegacyDNAReader::GetMLOperationType(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

AST · строки 1298–1301

```
1300 Возвращает static_cast<EMachineLearnedBehaviorOperationType>(ReaderPtr->getMLOperationType(MLTypeIndex, MLOperationSetIndex, MLOperationIndex))
```

<a id="sym-96084"></a>

## FLegacyDNAReader::GetMLOperationParameters

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1304 · function

```
TArrayView<const uint32> FLegacyDNAReader::GetMLOperationParameters(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

AST · строки 1304–1308

```
1306 Объявляет — const auto Values = ReaderPtr->getMLOperationParameters(MLTypeIndex, MLOperationSetIndex, MLOperationIndex);
1307 Возвращает TArrayView<const uint32>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96085"></a>

## FLegacyDNAReader::GetMLOperationDependencyOperationSetIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1311 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetMLOperationDependencyOperationSetIndices(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

AST · строки 1311–1315

```
1313 Объявляет — const auto Values = ReaderPtr->getMLOperationDependencyOperationSetIndices(MLTypeIndex, MLOperationSetIndex, MLOperationIndex);
1314 Возвращает TArrayView<const uint16>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96086"></a>

## FLegacyDNAReader::GetMLOperationDependencyOperationIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1318 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetMLOperationDependencyOperationIndices(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

AST · строки 1318–1322

```
1320 Объявляет — const auto Values = ReaderPtr->getMLOperationDependencyOperationIndices(MLTypeIndex, MLOperationSetIndex, MLOperationIndex);
1321 Возвращает TArrayView<const uint16>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96087"></a>

## FLegacyDNAReader::GetMLOperationIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1325 · function

```
uint16 FLegacyDNAReader::GetMLOperationIndexListCount(uint16 MLTypeIndex,uint16 MLOperationSetIndex) const
```

Возвращает результат ReaderPtr->getMLOperationIndexListCount с аргументами MLTypeIndex, MLOperationSetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1325–1328

```
1327 Возвращает ReaderPtr->getMLOperationIndexListCount(MLTypeIndex, MLOperationSetIndex)
```

<a id="sym-96088"></a>

## FLegacyDNAReader::GetMLOperationIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1331 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetMLOperationIndicesForLOD(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 LOD) const
```

AST · строки 1331–1335

```
1333 Объявляет — const auto Values = ReaderPtr->getMLOperationIndicesForLOD(MLTypeIndex, MLOperationSetIndex, LOD);
1334 Возвращает TArrayView<const uint16>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96089"></a>

## FLegacyDNAReader::GetMLJointsInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1338 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetMLJointsInputIndices() const
```

AST · строки 1338–1342

```
1340 Объявляет — const auto Values = ReaderPtr->getMLJointsInputIndices();
1341 Возвращает TArrayView<const uint16>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96090"></a>

## FLegacyDNAReader::GetMLJointsOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1345 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetMLJointsOutputIndices() const
```

AST · строки 1345–1349

```
1347 Объявляет — const auto Values = ReaderPtr->getMLJointsOutputIndices();
1348 Возвращает TArrayView<const uint16>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96091"></a>

## FLegacyDNAReader::GetMLJointsParameterKeys

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1352 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetMLJointsParameterKeys() const
```

AST · строки 1352–1356

```
1354 Объявляет — const auto Values = ReaderPtr->getMLJointsParameterKeys();
1355 Возвращает TArrayView<const uint16>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96092"></a>

## FLegacyDNAReader::GetMLJointsParameterValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 1359 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetMLJointsParameterValues() const
```

AST · строки 1359–1363

```
1361 Объявляет — const auto Values = ReaderPtr->getMLJointsParameterValues();
1362 Возвращает TArrayView<const uint16>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96093"></a>

## FRigInstance::FRigInstance

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 27 · prototype

```
UE_API FRigInstance::FRigInstance(FRigLogic * RigLogic)
```

[Разбор связанной реализации](symbols-0095.md#sym-94474)

<a id="sym-96094"></a>

## FRigInstance::~FRigInstance

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 28 · prototype

```
UE_API FRigInstance::~FRigInstance()
```

[Разбор связанной реализации](symbols-0095.md#sym-94475)

<a id="sym-96095"></a>

## FRigInstance::FRigInstance

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 30 · prototype

```
FRigInstance::FRigInstance(const FRigInstance &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-96096"></a>

## FRigInstance::operator =

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 31 · prototype

```
FRigInstance & FRigInstance::operator =(const FRigInstance &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-96097"></a>

## FRigInstance::FRigInstance

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 33 · prototype

```
FRigInstance::FRigInstance(FRigInstance &&)
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-96098"></a>

## FRigInstance::operator =

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 34 · prototype

```
FRigInstance & FRigInstance::operator =(FRigInstance &&)
```

Явное объявление · строки 34–34

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-96099"></a>

## FRigInstance::GetGUIControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 36 · prototype

```
UE_API uint16 FRigInstance::GetGUIControlCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94476)

<a id="sym-96100"></a>

## FRigInstance::GetGUIControl

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 37 · prototype

```
UE_API float FRigInstance::GetGUIControl(uint16 Index) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94477)

<a id="sym-96101"></a>

## FRigInstance::SetGUIControl

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 38 · prototype

```
UE_API void FRigInstance::SetGUIControl(uint16 Index,float Value)
```

[Разбор связанной реализации](symbols-0095.md#sym-94478)

<a id="sym-96102"></a>

## FRigInstance::GetGUIControlValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 39 · prototype

```
UE_API TArrayView<float> FRigInstance::GetGUIControlValues()
```

[Разбор связанной реализации](symbols-0095.md#sym-94479)

<a id="sym-96103"></a>

## FRigInstance::GetGUIControlValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 40 · prototype

```
UE_API TArrayView<const float> FRigInstance::GetGUIControlValues() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94480)

<a id="sym-96104"></a>

## FRigInstance::GetRawControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 42 · prototype

```
UE_API uint16 FRigInstance::GetRawControlCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94481)

<a id="sym-96105"></a>

## FRigInstance::GetRawControl

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 43 · prototype

```
UE_API float FRigInstance::GetRawControl(uint16 Index) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94482)

<a id="sym-96106"></a>

## FRigInstance::SetRawControl

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 44 · prototype

```
UE_API void FRigInstance::SetRawControl(uint16 Index,float Value)
```

[Разбор связанной реализации](symbols-0095.md#sym-94483)

<a id="sym-96107"></a>

## FRigInstance::GetRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 45 · prototype

```
UE_API TArrayView<float> FRigInstance::GetRawControlValues()
```

[Разбор связанной реализации](symbols-0095.md#sym-94484)

<a id="sym-96108"></a>

## FRigInstance::GetRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 46 · prototype

```
UE_API TArrayView<const float> FRigInstance::GetRawControlValues() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94485)

<a id="sym-96109"></a>

## FRigInstance::GetPSDControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 48 · prototype

```
UE_API uint16 FRigInstance::GetPSDControlCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94486)

<a id="sym-96110"></a>

## FRigInstance::GetPSDControl

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 49 · prototype

```
UE_API float FRigInstance::GetPSDControl(uint16 Index) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94487)

<a id="sym-96111"></a>

## FRigInstance::GetPSDControlValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 50 · prototype

```
UE_API TArrayView<const float> FRigInstance::GetPSDControlValues() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94488)

<a id="sym-96112"></a>

## FRigInstance::GetMLControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 52 · prototype

```
UE_API uint16 FRigInstance::GetMLControlCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94489)

<a id="sym-96113"></a>

## FRigInstance::GetMLControl

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 53 · prototype

```
UE_API float FRigInstance::GetMLControl(uint16 Index) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94490)

<a id="sym-96114"></a>

## FRigInstance::GetMLControlValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 54 · prototype

```
UE_API TArrayView<const float> FRigInstance::GetMLControlValues() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94491)

<a id="sym-96115"></a>

## FRigInstance::GetMLTypeCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 56 · prototype

```
UE_API uint16 FRigInstance::GetMLTypeCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94492)

<a id="sym-96116"></a>

## FRigInstance::GetMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 57 · prototype

```
UE_API uint16 FRigInstance::GetMLOperationSetCount(uint16 MLTypeIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94493)

<a id="sym-96117"></a>

## FRigInstance::GetMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 58 · prototype

```
UE_API uint16 FRigInstance::GetMLOperationCount(uint16 MLTypeIndex,uint16 MLOperationSetIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94494)

<a id="sym-96118"></a>

## FRigInstance::GetMLMaskValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 59 · prototype

```
UE_API TArrayView<float> FRigInstance::GetMLMaskValues()
```

[Разбор связанной реализации](symbols-0095.md#sym-94495)

<a id="sym-96119"></a>

## FRigInstance::GetMLMaskValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 60 · prototype

```
UE_API TArrayView<const float> FRigInstance::GetMLMaskValues() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94496)

<a id="sym-96120"></a>

## FRigInstance::GetRBFControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 62 · prototype

```
UE_API uint16 FRigInstance::GetRBFControlCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94497)

<a id="sym-96121"></a>

## FRigInstance::GetRBFControl

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 63 · prototype

```
UE_API float FRigInstance::GetRBFControl(uint16 Index) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94498)

<a id="sym-96122"></a>

## FRigInstance::GetRBFControlValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 64 · prototype

```
UE_API TArrayView<const float> FRigInstance::GetRBFControlValues() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94499)

<a id="sym-96123"></a>

## FRigInstance::GetJointOutputs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 66 · prototype

```
UE_API TArrayView<const float> FRigInstance::GetJointOutputs() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94500)

<a id="sym-96124"></a>

## FRigInstance::GetBlendShapeOutputs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 67 · prototype

```
UE_API TArrayView<const float> FRigInstance::GetBlendShapeOutputs() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94501)

<a id="sym-96125"></a>

## FRigInstance::GetAnimatedMapOutputs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 68 · prototype

```
UE_API TArrayView<const float> FRigInstance::GetAnimatedMapOutputs() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94502)

<a id="sym-96126"></a>

## FRigInstance::GetLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 69 · prototype

```
UE_API uint16 FRigInstance::GetLOD() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94503)

<a id="sym-96127"></a>

## FRigInstance::SetLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 70 · prototype

```
UE_API void FRigInstance::SetLOD(uint16 LOD)
```

[Разбор связанной реализации](symbols-0095.md#sym-94504)

<a id="sym-96128"></a>

## FRigInstance::Unwrap

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 74 · prototype

```
UE_API rl4::RigInstance * FRigInstance::Unwrap() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94505)

<a id="sym-96129"></a>

## FRigInstance::FRigInstanceDeleter::operator ()

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigInstance.h, строка 81 · prototype

```
void FRigInstance::FRigInstanceDeleter::operator ()(rl4::RigInstance * Pointer)
```

[Разбор связанной реализации](symbols-0095.md#sym-94473)

<a id="sym-96130"></a>

## FPerPlatformERigLogicCalculationType::FPerPlatformERigLogicCalculationType

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 84 · function

```
FPerPlatformERigLogicCalculationType::FPerPlatformERigLogicCalculationType()
```

AST · строки 84–86

```
84 Инициализирует — : FPerPlatformInt(static_cast<int32>(ERigLogicCalculationType::AnyVector))
85 Пустое тело функции.
```

<a id="sym-96131"></a>

## FPerPlatformERigLogicCalculationType::FPerPlatformERigLogicCalculationType

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 88 · function

```
FPerPlatformERigLogicCalculationType::FPerPlatformERigLogicCalculationType(ERigLogicCalculationType InValue)
```

AST · строки 88–90

```
88 Инициализирует — : FPerPlatformInt(static_cast<int32>(InValue))
89 Пустое тело функции.
```

<a id="sym-96132"></a>

## FPerPlatformERigLogicCalculationType::GetEnumValue

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 92 · function

```
ERigLogicCalculationType FPerPlatformERigLogicCalculationType::GetEnumValue() const
```

AST · строки 92–95

```
94 Возвращает static_cast<ERigLogicCalculationType>(GetValue())
```

<a id="sym-96133"></a>

## FPerPlatformERigLogicCalculationType::GetEnumValueForPlatform

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 98 · function

```
ERigLogicCalculationType FPerPlatformERigLogicCalculationType::GetEnumValueForPlatform(FName PlatformName) const
```

AST · строки 98–101

```
100 Возвращает static_cast<ERigLogicCalculationType>(GetValueForPlatform(PlatformName))
```

<a id="sym-96134"></a>

## FPerPlatformERigLogicFloatingPointType::FPerPlatformERigLogicFloatingPointType

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 124 · function

```
FPerPlatformERigLogicFloatingPointType::FPerPlatformERigLogicFloatingPointType()
```

AST · строки 124–126

```
124 Инициализирует — : FPerPlatformInt(static_cast<int32>(ERigLogicFloatingPointType::Float))
125 Пустое тело функции.
```

<a id="sym-96135"></a>

## FPerPlatformERigLogicFloatingPointType::FPerPlatformERigLogicFloatingPointType

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 128 · function

```
FPerPlatformERigLogicFloatingPointType::FPerPlatformERigLogicFloatingPointType(ERigLogicFloatingPointType InValue)
```

AST · строки 128–130

```
128 Инициализирует — : FPerPlatformInt(static_cast<int32>(InValue))
129 Пустое тело функции.
```

<a id="sym-96136"></a>

## FPerPlatformERigLogicFloatingPointType::GetEnumValue

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 132 · function

```
ERigLogicFloatingPointType FPerPlatformERigLogicFloatingPointType::GetEnumValue() const
```

AST · строки 132–135

```
134 Возвращает static_cast<ERigLogicFloatingPointType>(GetValue())
```

<a id="sym-96137"></a>

## FPerPlatformERigLogicFloatingPointType::GetEnumValueForPlatform

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 138 · function

```
ERigLogicFloatingPointType FPerPlatformERigLogicFloatingPointType::GetEnumValueForPlatform(FName PlatformName) const
```

AST · строки 138–141

```
140 Возвращает static_cast<ERigLogicFloatingPointType>(GetValueForPlatform(PlatformName))
```

<a id="sym-96138"></a>

## FRigLogicConfiguration::FRigLogicConfiguration

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 160 · function

```
FRigLogicConfiguration::FRigLogicConfiguration()
```

AST · строки 160–177

```
160 Инициализирует — : CalculationTypePerPlatform(ERigLogicCalculationType::AnyVector), FloatingPointTypePerPlatform(ERigLogicFloatingPointType::Auto), EnableMultiThreadMLComputePerPlatform(true), LoadJoints(true), LoadBlendShapes(true), LoadAnimatedMaps(true), LoadMachineLearnedBehavior(true), LoadRBFBehavior(true), LoadTwistSwingBehavior(true), TranslationType(ERigLogicTranslationType::Vector), RotationType(ERigLogicRotationType::Quaternions), ScaleType(ERigLogicScaleType::Vector), TranslationPruningThreshold(0.0f), RotationPruningThreshold(0.0f), ScalePruningThreshold(0.0f)
176 Пустое тело функции.
```

<a id="sym-96139"></a>

## FRigLogicConfiguration::FRigLogicConfiguration

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 180 · function

```
FRigLogicConfiguration::FRigLogicConfiguration(ERigLogicCalculationType CalculationType,bool LoadJoints,bool LoadBlendShapes,bool LoadAnimatedMaps,bool LoadMachineLearnedBehavior,bool LoadRBFBehavior,bool LoadTwistSwingBehavior,ERigLogicTranslationType TranslationType,ERigLogicRotationType RotationType,ERigLogicRotationOrder RotationOrder,ERigLogicScaleType ScaleType,float TranslationPruningThreshold,float RotationPruningThreshold,float ScalePruningThreshold)
```

AST · строки 180–210

```
193 Инициализирует — : CalculationTypePerPlatform(CalculationType), FloatingPointTypePerPlatform(ERigLogicFloatingPointType::Auto), EnableMultiThreadMLComputePerPlatform(true), LoadJoints(LoadJoints), LoadBlendShapes(LoadBlendShapes), LoadAnimatedMaps(LoadAnimatedMaps), LoadMachineLearnedBehavior(LoadMachineLearnedBehavior), LoadRBFBehavior(LoadRBFBehavior), LoadTwistSwingBehavior(LoadTwistSwingBehavior), TranslationType(TranslationType), RotationType(RotationType), ScaleType(ScaleType), TranslationPruningThreshold(TranslationPruningThreshold), RotationPruningThreshold(RotationPruningThreshold), ScalePruningThreshold(ScalePruningThreshold)
209 Пустое тело функции.
```

<a id="sym-96140"></a>

## FRigLogicConfiguration::FRigLogicConfiguration

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 212 · function

```
FRigLogicConfiguration::FRigLogicConfiguration(ERigLogicCalculationType CalculationType,ERigLogicFloatingPointType FloatingPointType,bool EnableMultiThreadMLCompute,bool LoadJoints,bool LoadBlendShapes,bool LoadAnimatedMaps,bool LoadMachineLearnedBehavior,bool LoadRBFBehavior,bool LoadTwistSwingBehavior,ERigLogicTranslationType TranslationType,ERigLogicRotationType RotationType,ERigLogicScaleType ScaleType,float TranslationPruningThreshold,float RotationPruningThreshold,float ScalePruningThreshold)
```

AST · строки 212–243

```
226 Инициализирует — : CalculationTypePerPlatform(CalculationType), FloatingPointTypePerPlatform(FloatingPointType), EnableMultiThreadMLComputePerPlatform(EnableMultiThreadMLCompute), LoadJoints(LoadJoints), LoadBlendShapes(LoadBlendShapes), LoadAnimatedMaps(LoadAnimatedMaps), LoadMachineLearnedBehavior(LoadMachineLearnedBehavior), LoadRBFBehavior(LoadRBFBehavior), LoadTwistSwingBehavior(LoadTwistSwingBehavior), TranslationType(TranslationType), RotationType(RotationType), ScaleType(ScaleType), TranslationPruningThreshold(TranslationPruningThreshold), RotationPruningThreshold(RotationPruningThreshold), ScalePruningThreshold(ScalePruningThreshold)
242 Пустое тело функции.
```

<a id="sym-96141"></a>

## FRigLogicConfiguration::FRigLogicConfiguration

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 246 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FRigLogicConfiguration::FRigLogicConfiguration(FRigLogicConfiguration &&)
```

Явное объявление · строки 246–246

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-96142"></a>

## FRigLogicConfiguration::FRigLogicConfiguration

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 247 · prototype

```
FRigLogicConfiguration::FRigLogicConfiguration(const FRigLogicConfiguration &)
```

Явное объявление · строки 247–247

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-96143"></a>

## FRigLogicConfiguration::operator =

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 248 · prototype

```
FRigLogicConfiguration & FRigLogicConfiguration::operator =(FRigLogicConfiguration &&)
```

Явное объявление · строки 248–248

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-96144"></a>

## FRigLogicConfiguration::operator =

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 249 · prototype

```
FRigLogicConfiguration & FRigLogicConfiguration::operator =(const FRigLogicConfiguration &)
```

Явное объявление · строки 249–249

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-96145"></a>

## FRigLogicConfiguration::PostSerialize

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 252 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FRigLogicConfiguration::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0095.md#sym-94528)

<a id="sym-96146"></a>

## FRigLogic::FRigLogic

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 340 · prototype

```
UE_API FRigLogic::FRigLogic(const IDNAReader * Reader,const FRigLogicConfiguration & Config=FRigLogicConfiguration ())
```

[Разбор связанной реализации](symbols-0095.md#sym-94533)

<a id="sym-96147"></a>

## FRigLogic::FRigLogic

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 341 · prototype

```
UE_API FRigLogic::FRigLogic(FArchive * Archive,const FRigLogicConfiguration & Config)
```

[Разбор связанной реализации](symbols-0095.md#sym-94534)

<a id="sym-96148"></a>

## FRigLogic::~FRigLogic

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 342 · prototype

```
UE_API FRigLogic::~FRigLogic()
```

[Разбор связанной реализации](symbols-0095.md#sym-94535)

<a id="sym-96149"></a>

## FRigLogic::FRigLogic

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 344 · prototype

```
FRigLogic::FRigLogic(const FRigLogic &)
```

Явное объявление · строки 344–344

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-96150"></a>

## FRigLogic::operator =

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 345 · prototype

```
FRigLogic & FRigLogic::operator =(const FRigLogic &)
```

Явное объявление · строки 345–345

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-96151"></a>

## FRigLogic::FRigLogic

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 347 · prototype

```
FRigLogic::FRigLogic(FRigLogic &&)
```

Явное объявление · строки 347–347

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-96152"></a>

## FRigLogic::operator =

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 348 · prototype

```
FRigLogic & FRigLogic::operator =(FRigLogic &&)
```

Явное объявление · строки 348–348

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-96153"></a>

## FRigLogic::Dump

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 350 · prototype

```
UE_API void FRigLogic::Dump(FArchive * Archive) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94536)

<a id="sym-96154"></a>

## FRigLogic::GetConfiguration

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 351 · prototype

```
UE_API const FRigLogicConfiguration & FRigLogic::GetConfiguration() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94537)

<a id="sym-96155"></a>

## FRigLogic::GetLODCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 352 · prototype

```
UE_API uint16 FRigLogic::GetLODCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94538)

<a id="sym-96156"></a>

## FRigLogic::GetRBFSolverIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 353 · prototype

```
UE_API TArrayView<const uint16> FRigLogic::GetRBFSolverIndicesForLOD(uint16_t LOD) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96157"></a>

## FRigLogic::GetMLOperationIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 354 · prototype

```
UE_API TArrayView<const uint16> FRigLogic::GetMLOperationIndicesForLOD(uint16_t LOD,uint16_t MLTypeIndex,uint16 MLOperationSetIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96158"></a>

## FRigLogic::GetBlendShapeChannelIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 355 · prototype

```
UE_API TArrayView<const uint16> FRigLogic::GetBlendShapeChannelIndicesForLOD(uint16_t LOD) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96159"></a>

## FRigLogic::GetAnimatedMapIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 356 · prototype

```
UE_API TArrayView<const uint16> FRigLogic::GetAnimatedMapIndicesForLOD(uint16_t LOD) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96160"></a>

## FRigLogic::GetJointIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 357 · prototype

```
UE_API TArrayView<const uint16> FRigLogic::GetJointIndicesForLOD(uint16_t LOD) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96161"></a>

## FRigLogic::GetNeutralJointValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 358 · prototype

```
UE_API TArrayView<const float> FRigLogic::GetNeutralJointValues() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94544)

<a id="sym-96162"></a>

## FRigLogic::GetJointVariableAttributeIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 359 · prototype

```
UE_API TArrayView<const uint16> FRigLogic::GetJointVariableAttributeIndices(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94545)

<a id="sym-96163"></a>

## FRigLogic::GetJointGroupCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 360 · prototype

```
UE_API uint16 FRigLogic::GetJointGroupCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94546)

<a id="sym-96164"></a>

## FRigLogic::GetRBFSolverCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 361 · prototype

```
UE_API uint16 FRigLogic::GetRBFSolverCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94547)

<a id="sym-96165"></a>

## FRigLogic::GetTwistCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 362 · prototype

```
UE_API uint16 FRigLogic::GetTwistCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94548)

<a id="sym-96166"></a>

## FRigLogic::GetSwingCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 363 · prototype

```
UE_API uint16 FRigLogic::GetSwingCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94549)

<a id="sym-96167"></a>

## FRigLogic::GetMeshCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 364 · prototype

```
UE_API uint16 FRigLogic::GetMeshCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94550)

<a id="sym-96168"></a>

## FRigLogic::GetMeshRegionCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 365 · prototype

```
UE_API uint16 FRigLogic::GetMeshRegionCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94551)

<a id="sym-96169"></a>

## FRigLogic::GetMLTypeCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 366 · prototype

```
UE_API uint16 FRigLogic::GetMLTypeCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94552)

<a id="sym-96170"></a>

## FRigLogic::GetMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 367 · prototype

```
UE_API uint16 FRigLogic::GetMLOperationSetCount(uint16 MLTypeIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94553)

<a id="sym-96171"></a>

## FRigLogic::GetMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 368 · prototype

```
UE_API uint16 FRigLogic::GetMLOperationCount(uint16 MLTypeIndex,uint16 MLOperationSetIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94554)

<a id="sym-96172"></a>

## FRigLogic::MapGUIToRawControls

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 370 · prototype

```
UE_API void FRigLogic::MapGUIToRawControls(FRigInstance * Instance) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94555)

<a id="sym-96173"></a>

## FRigLogic::MapRawToGUIControls

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 371 · prototype

```
UE_API void FRigLogic::MapRawToGUIControls(FRigInstance * Instance) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94556)

<a id="sym-96174"></a>

## FRigLogic::CalculateMLControls

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 372 · prototype

```
UE_API void FRigLogic::CalculateMLControls(FRigInstance * Instance) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94557)

<a id="sym-96175"></a>

## FRigLogic::CalculateMLControls

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 373 · prototype

```
UE_API void FRigLogic::CalculateMLControls(FRigInstance * Instance,uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94559)

<a id="sym-96176"></a>

## FRigLogic::CalculateRBFControls

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 374 · prototype

```
UE_API void FRigLogic::CalculateRBFControls(FRigInstance * Instance) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94560)

<a id="sym-96177"></a>

## FRigLogic::CalculateRBFControls

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 375 · prototype

```
UE_API void FRigLogic::CalculateRBFControls(FRigInstance * Instance,uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94561)

<a id="sym-96178"></a>

## FRigLogic::CalculatePSDControls

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 376 · prototype

```
UE_API void FRigLogic::CalculatePSDControls(FRigInstance * Instance) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94562)

<a id="sym-96179"></a>

## FRigLogic::CalculateJoints

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 377 · prototype

```
UE_API void FRigLogic::CalculateJoints(FRigInstance * Instance) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94563)

<a id="sym-96180"></a>

## FRigLogic::CalculateJoints

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 378 · prototype

```
UE_API void FRigLogic::CalculateJoints(FRigInstance * Instance,uint16 JointGroupIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94564)

<a id="sym-96181"></a>

## FRigLogic::CalculateBlendShapes

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 379 · prototype

```
UE_API void FRigLogic::CalculateBlendShapes(FRigInstance * Instance) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94565)

<a id="sym-96182"></a>

## FRigLogic::CalculateAnimatedMaps

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 380 · prototype

```
UE_API void FRigLogic::CalculateAnimatedMaps(FRigInstance * Instance) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94566)

<a id="sym-96183"></a>

## FRigLogic::Calculate

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 381 · prototype

```
UE_API void FRigLogic::Calculate(FRigInstance * Instance) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94567)

<a id="sym-96184"></a>

## FRigLogic::CollectCalculationStats

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 382 · prototype

```
UE_API void FRigLogic::CollectCalculationStats(FRigInstance * Instance) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94568)

<a id="sym-96185"></a>

## FRigLogic::Unwrap

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 386 · prototype

```
UE_API rl4::RigLogic * FRigLogic::Unwrap() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94569)

<a id="sym-96186"></a>

## FRigLogic::FRigLogicDeleter::operator ()

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogic.h, строка 393 · prototype

```
void FRigLogic::FRigLogicDeleter::operator ()(rl4::RigLogic * Pointer)
```

[Разбор связанной реализации](symbols-0095.md#sym-94529)

<a id="sym-96187"></a>

## RigLogicDNAReader::RigLogicDNAReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 13 · prototype

```
UE_API RigLogicDNAReader::RigLogicDNAReader(const dna::Reader * DNAReader)
```

[Разбор связанной реализации](symbols-0095.md#sym-94570)

<a id="sym-96188"></a>

## RigLogicDNAReader::getFileFormatGeneration

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 16 · prototype

```
UE_API uint16 RigLogicDNAReader::getFileFormatGeneration() const
```

Комментарий исходника

```
Header
```

<a id="sym-96189"></a>

## RigLogicDNAReader::getFileFormatVersion

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 17 · prototype

```
UE_API uint16 RigLogicDNAReader::getFileFormatVersion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96190"></a>

## RigLogicDNAReader::getName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 20 · prototype

```
UE_API dna::StringView RigLogicDNAReader::getName() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94573)

Комментарий исходника

```
Descriptor
```

<a id="sym-96191"></a>

## RigLogicDNAReader::getArchetype

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 21 · prototype

```
UE_API dna::Archetype RigLogicDNAReader::getArchetype() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94574)

<a id="sym-96192"></a>

## RigLogicDNAReader::getGender

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 22 · prototype

```
UE_API dna::Gender RigLogicDNAReader::getGender() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94575)

<a id="sym-96193"></a>

## RigLogicDNAReader::getAge

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 23 · prototype

```
UE_API uint16 RigLogicDNAReader::getAge() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96194"></a>

## RigLogicDNAReader::getMetaDataCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 24 · prototype

```
UE_API uint32 RigLogicDNAReader::getMetaDataCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96195"></a>

## RigLogicDNAReader::getMetaDataKey

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 25 · prototype

```
UE_API dna::StringView RigLogicDNAReader::getMetaDataKey(uint32 index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96196"></a>

## RigLogicDNAReader::getMetaDataValue

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 26 · prototype

```
UE_API dna::StringView RigLogicDNAReader::getMetaDataValue(const char * key) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94579)

<a id="sym-96197"></a>

## RigLogicDNAReader::getTranslationUnit

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 27 · prototype

```
UE_API dna::TranslationUnit RigLogicDNAReader::getTranslationUnit() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94580)

<a id="sym-96198"></a>

## RigLogicDNAReader::getRotationUnit

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 28 · prototype

```
UE_API dna::RotationUnit RigLogicDNAReader::getRotationUnit() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94581)

<a id="sym-96199"></a>

## RigLogicDNAReader::getCoordinateSystem

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 29 · prototype

```
UE_API dna::CoordinateSystem RigLogicDNAReader::getCoordinateSystem() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94582)

<a id="sym-96200"></a>

## RigLogicDNAReader::getLODCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 30 · prototype

```
UE_API uint16 RigLogicDNAReader::getLODCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96201"></a>

## RigLogicDNAReader::getDBMaxLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 31 · prototype

```
UE_API uint16 RigLogicDNAReader::getDBMaxLOD() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96202"></a>

## RigLogicDNAReader::getDBComplexity

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 32 · prototype

```
UE_API dna::StringView RigLogicDNAReader::getDBComplexity() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94585)

<a id="sym-96203"></a>

## RigLogicDNAReader::getDBName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 33 · prototype

```
UE_API dna::StringView RigLogicDNAReader::getDBName() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94586)

<a id="sym-96204"></a>

## RigLogicDNAReader::getGUIControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 36 · prototype

```
UE_API uint16 RigLogicDNAReader::getGUIControlCount() const
```

Комментарий исходника

```
Definition
```

<a id="sym-96205"></a>

## RigLogicDNAReader::getGUIControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 37 · prototype

```
UE_API dna::StringView RigLogicDNAReader::getGUIControlName(uint16 index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96206"></a>

## RigLogicDNAReader::getRawControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 38 · prototype

```
UE_API uint16 RigLogicDNAReader::getRawControlCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96207"></a>

## RigLogicDNAReader::getRawControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 39 · prototype

```
UE_API dna::StringView RigLogicDNAReader::getRawControlName(uint16 index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96208"></a>

## RigLogicDNAReader::getJointCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 40 · prototype

```
UE_API uint16 RigLogicDNAReader::getJointCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96209"></a>

## RigLogicDNAReader::getJointName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 41 · prototype

```
UE_API dna::StringView RigLogicDNAReader::getJointName(uint16 index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96210"></a>

## RigLogicDNAReader::getJointIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 42 · prototype

```
UE_API uint16 RigLogicDNAReader::getJointIndexListCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96211"></a>

## RigLogicDNAReader::getJointIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 43 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getJointIndicesForLOD(uint16 lod) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96212"></a>

## RigLogicDNAReader::getJointParentIndex

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 44 · prototype

```
UE_API uint16 RigLogicDNAReader::getJointParentIndex(uint16 index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96213"></a>

## RigLogicDNAReader::getBlendShapeChannelCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 45 · prototype

```
UE_API uint16 RigLogicDNAReader::getBlendShapeChannelCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96214"></a>

## RigLogicDNAReader::getBlendShapeChannelName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 46 · prototype

```
UE_API dna::StringView RigLogicDNAReader::getBlendShapeChannelName(uint16 index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96215"></a>

## RigLogicDNAReader::getBlendShapeChannelIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 47 · prototype

```
UE_API uint16 RigLogicDNAReader::getBlendShapeChannelIndexListCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96216"></a>

## RigLogicDNAReader::getBlendShapeChannelIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 48 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getBlendShapeChannelIndicesForLOD(uint16 lod) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96217"></a>

## RigLogicDNAReader::getAnimatedMapCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 49 · prototype

```
UE_API uint16 RigLogicDNAReader::getAnimatedMapCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96218"></a>

## RigLogicDNAReader::getAnimatedMapName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 50 · prototype

```
UE_API dna::StringView RigLogicDNAReader::getAnimatedMapName(uint16 index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96219"></a>

## RigLogicDNAReader::getAnimatedMapIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 51 · prototype

```
UE_API uint16 RigLogicDNAReader::getAnimatedMapIndexListCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96220"></a>

## RigLogicDNAReader::getAnimatedMapIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 52 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getAnimatedMapIndicesForLOD(uint16 lod) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96221"></a>

## RigLogicDNAReader::getMeshCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 53 · prototype

```
UE_API uint16 RigLogicDNAReader::getMeshCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96222"></a>

## RigLogicDNAReader::getMeshName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 54 · prototype

```
UE_API dna::StringView RigLogicDNAReader::getMeshName(uint16 index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96223"></a>

## RigLogicDNAReader::getMeshIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 55 · prototype

```
UE_API uint16 RigLogicDNAReader::getMeshIndexListCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96224"></a>

## RigLogicDNAReader::getMeshIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 56 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getMeshIndicesForLOD(uint16 lod) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96225"></a>

## RigLogicDNAReader::getMeshBlendShapeChannelMappingCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 57 · prototype

```
UE_API uint16 RigLogicDNAReader::getMeshBlendShapeChannelMappingCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96226"></a>

## RigLogicDNAReader::getMeshBlendShapeChannelMapping

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 58 · prototype

```
UE_API dna::MeshBlendShapeChannelMapping RigLogicDNAReader::getMeshBlendShapeChannelMapping(uint16 index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96227"></a>

## RigLogicDNAReader::getMeshBlendShapeChannelMappingIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 59 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getMeshBlendShapeChannelMappingIndicesForLOD(uint16 lod) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96228"></a>

## RigLogicDNAReader::getNeutralJointTranslation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 60 · prototype

```
UE_API dna::Vector3 RigLogicDNAReader::getNeutralJointTranslation(uint16 index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96229"></a>

## RigLogicDNAReader::getNeutralJointTranslationXs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 61 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getNeutralJointTranslationXs() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94612)

<a id="sym-96230"></a>

## RigLogicDNAReader::getNeutralJointTranslationYs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 62 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getNeutralJointTranslationYs() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94613)

<a id="sym-96231"></a>

## RigLogicDNAReader::getNeutralJointTranslationZs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 63 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getNeutralJointTranslationZs() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94614)

<a id="sym-96232"></a>

## RigLogicDNAReader::getNeutralJointRotation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 64 · prototype

```
UE_API dna::Vector3 RigLogicDNAReader::getNeutralJointRotation(uint16 index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96233"></a>

## RigLogicDNAReader::getNeutralJointRotationXs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 65 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getNeutralJointRotationXs() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94616)

<a id="sym-96234"></a>

## RigLogicDNAReader::getNeutralJointRotationYs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 66 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getNeutralJointRotationYs() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94617)

<a id="sym-96235"></a>

## RigLogicDNAReader::getNeutralJointRotationZs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 67 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getNeutralJointRotationZs() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94618)

<a id="sym-96236"></a>

## RigLogicDNAReader::getGUIToRawInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 70 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getGUIToRawInputIndices() const
```

Комментарий исходника

```
Behavior
```

<a id="sym-96237"></a>

## RigLogicDNAReader::getGUIToRawOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 71 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getGUIToRawOutputIndices() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96238"></a>

## RigLogicDNAReader::getGUIToRawFromValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 72 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getGUIToRawFromValues() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94621)

<a id="sym-96239"></a>

## RigLogicDNAReader::getGUIToRawToValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 73 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getGUIToRawToValues() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94622)

<a id="sym-96240"></a>

## RigLogicDNAReader::getGUIToRawSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 74 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getGUIToRawSlopeValues() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94623)

<a id="sym-96241"></a>

## RigLogicDNAReader::getGUIToRawCutValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 75 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getGUIToRawCutValues() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94624)

<a id="sym-96242"></a>

## RigLogicDNAReader::getPSDCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 76 · prototype

```
UE_API uint16 RigLogicDNAReader::getPSDCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96243"></a>

## RigLogicDNAReader::getPSDRowIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 77 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getPSDRowIndices() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96244"></a>

## RigLogicDNAReader::getPSDColumnIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 78 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getPSDColumnIndices() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96245"></a>

## RigLogicDNAReader::getPSDValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 79 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getPSDValues() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94628)

<a id="sym-96246"></a>

## RigLogicDNAReader::getJointRowCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 80 · prototype

```
UE_API uint16 RigLogicDNAReader::getJointRowCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96247"></a>

## RigLogicDNAReader::getJointColumnCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 81 · prototype

```
UE_API uint16 RigLogicDNAReader::getJointColumnCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96248"></a>

## RigLogicDNAReader::getJointVariableAttributeIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 82 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getJointVariableAttributeIndices(uint16 lod) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96249"></a>

## RigLogicDNAReader::getJointGroupCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 83 · prototype

```
UE_API uint16 RigLogicDNAReader::getJointGroupCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96250"></a>

## RigLogicDNAReader::getJointGroupLODs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 84 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getJointGroupLODs(uint16 jointGroupIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96251"></a>

## RigLogicDNAReader::getJointGroupInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 85 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getJointGroupInputIndices(uint16 jointGroupIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96252"></a>

## RigLogicDNAReader::getJointGroupOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 86 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getJointGroupOutputIndices(uint16 jointGroupIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96253"></a>

## RigLogicDNAReader::getJointGroupValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 87 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getJointGroupValues(uint16 jointGroupIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96254"></a>

## RigLogicDNAReader::getJointGroupJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 88 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getJointGroupJointIndices(uint16 jointGroupIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96255"></a>

## RigLogicDNAReader::getBlendShapeChannelLODs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 89 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getBlendShapeChannelLODs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96256"></a>

## RigLogicDNAReader::getBlendShapeChannelInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 90 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getBlendShapeChannelInputIndices() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96257"></a>

## RigLogicDNAReader::getBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 91 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getBlendShapeChannelOutputIndices() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96258"></a>

## RigLogicDNAReader::getAnimatedMapLODs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 92 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getAnimatedMapLODs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96259"></a>

## RigLogicDNAReader::getAnimatedMapInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 93 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getAnimatedMapInputIndices() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96260"></a>

## RigLogicDNAReader::getAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 94 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getAnimatedMapOutputIndices() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96261"></a>

## RigLogicDNAReader::getAnimatedMapFromValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 95 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getAnimatedMapFromValues() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94644)

<a id="sym-96262"></a>

## RigLogicDNAReader::getAnimatedMapToValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 96 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getAnimatedMapToValues() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94645)

<a id="sym-96263"></a>

## RigLogicDNAReader::getAnimatedMapSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 97 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getAnimatedMapSlopeValues() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94646)

<a id="sym-96264"></a>

## RigLogicDNAReader::getAnimatedMapCutValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 98 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getAnimatedMapCutValues() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94647)

<a id="sym-96265"></a>

## RigLogicDNAReader::getVertexPositionCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 101 · prototype

```
UE_API uint32 RigLogicDNAReader::getVertexPositionCount(uint16 meshIndex) const
```

Комментарий исходника

```
Geometry
```

<a id="sym-96266"></a>

## RigLogicDNAReader::getVertexPosition

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 102 · prototype

```
UE_API dna::Position RigLogicDNAReader::getVertexPosition(uint16 meshIndex,uint32 vertexIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96267"></a>

## RigLogicDNAReader::getVertexPositionXs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 103 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getVertexPositionXs(uint16 meshIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96268"></a>

## RigLogicDNAReader::getVertexPositionYs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 104 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getVertexPositionYs(uint16 meshIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96269"></a>

## RigLogicDNAReader::getVertexPositionZs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 105 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getVertexPositionZs(uint16 meshIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96270"></a>

## RigLogicDNAReader::getVertexTextureCoordinateCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 106 · prototype

```
UE_API uint32 RigLogicDNAReader::getVertexTextureCoordinateCount(uint16 meshIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96271"></a>

## RigLogicDNAReader::getVertexTextureCoordinate

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 107 · prototype

```
UE_API dna::TextureCoordinate RigLogicDNAReader::getVertexTextureCoordinate(uint16 meshIndex,uint32 textureCoordinateIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96272"></a>

## RigLogicDNAReader::getVertexTextureCoordinateUs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 108 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getVertexTextureCoordinateUs(uint16 meshIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96273"></a>

## RigLogicDNAReader::getVertexTextureCoordinateVs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 109 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getVertexTextureCoordinateVs(uint16 meshIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96274"></a>

## RigLogicDNAReader::getVertexNormalCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 110 · prototype

```
UE_API uint32 RigLogicDNAReader::getVertexNormalCount(uint16 meshIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96275"></a>

## RigLogicDNAReader::getVertexNormal

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 111 · prototype

```
UE_API dna::Normal RigLogicDNAReader::getVertexNormal(uint16 meshIndex,uint32 normalIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96276"></a>

## RigLogicDNAReader::getVertexNormalXs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 112 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getVertexNormalXs(uint16 meshIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96277"></a>

## RigLogicDNAReader::getVertexNormalYs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 113 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getVertexNormalYs(uint16 meshIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96278"></a>

## RigLogicDNAReader::getVertexNormalZs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 114 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getVertexNormalZs(uint16 meshIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96279"></a>

## RigLogicDNAReader::getVertexLayoutCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 115 · prototype

```
UE_API uint32 RigLogicDNAReader::getVertexLayoutCount(uint16 meshIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96280"></a>

## RigLogicDNAReader::getVertexLayout

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 116 · prototype

```
UE_API dna::VertexLayout RigLogicDNAReader::getVertexLayout(uint16 meshIndex,uint32 layoutIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96281"></a>

## RigLogicDNAReader::getVertexLayoutPositionIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 117 · prototype

```
UE_API dna::ConstArrayView<uint32> RigLogicDNAReader::getVertexLayoutPositionIndices(uint16 meshIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96282"></a>

## RigLogicDNAReader::getVertexLayoutTextureCoordinateIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 118 · prototype

```
UE_API dna::ConstArrayView<uint32> RigLogicDNAReader::getVertexLayoutTextureCoordinateIndices(uint16 meshIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96283"></a>

## RigLogicDNAReader::getVertexLayoutNormalIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 119 · prototype

```
UE_API dna::ConstArrayView<uint32> RigLogicDNAReader::getVertexLayoutNormalIndices(uint16 meshIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96284"></a>

## RigLogicDNAReader::getFaceCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 120 · prototype

```
UE_API uint32 RigLogicDNAReader::getFaceCount(uint16 meshIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96285"></a>

## RigLogicDNAReader::getFaceVertexLayoutIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 121 · prototype

```
UE_API dna::ConstArrayView<uint32> RigLogicDNAReader::getFaceVertexLayoutIndices(uint16 meshIndex,uint32 faceIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96286"></a>

## RigLogicDNAReader::getMaximumInfluencePerVertex

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 122 · prototype

```
UE_API uint16 RigLogicDNAReader::getMaximumInfluencePerVertex(uint16 meshIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96287"></a>

## RigLogicDNAReader::getSkinWeightsCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 123 · prototype

```
UE_API uint32 RigLogicDNAReader::getSkinWeightsCount(uint16 meshIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96288"></a>

## RigLogicDNAReader::getSkinWeightsValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 124 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getSkinWeightsValues(uint16 meshIndex,uint32 vertexIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96289"></a>

## RigLogicDNAReader::getSkinWeightsJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 125 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getSkinWeightsJointIndices(uint16 meshIndex,uint32 vertexIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96290"></a>

## RigLogicDNAReader::getBlendShapeTargetCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 126 · prototype

```
UE_API uint16 RigLogicDNAReader::getBlendShapeTargetCount(uint16 meshIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96291"></a>

## RigLogicDNAReader::getBlendShapeChannelIndex

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 127 · prototype

```
UE_API uint16 RigLogicDNAReader::getBlendShapeChannelIndex(uint16 meshIndex,uint16 blendShapeTargetIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96292"></a>

## RigLogicDNAReader::getBlendShapeTargetDeltaCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 128 · prototype

```
UE_API uint32 RigLogicDNAReader::getBlendShapeTargetDeltaCount(uint16 meshIndex,uint16 blendShapeTargetIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96293"></a>

## RigLogicDNAReader::getBlendShapeTargetDelta

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 129 · prototype

```
UE_API dna::Delta RigLogicDNAReader::getBlendShapeTargetDelta(uint16 meshIndex,uint16 blendShapeTargetIndex,uint32 deltaIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96294"></a>

## RigLogicDNAReader::getBlendShapeTargetDeltaXs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 130 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getBlendShapeTargetDeltaXs(uint16 meshIndex,uint16 blendShapeTargetIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96295"></a>

## RigLogicDNAReader::getBlendShapeTargetDeltaYs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 131 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getBlendShapeTargetDeltaYs(uint16 meshIndex,uint16 blendShapeTargetIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96296"></a>

## RigLogicDNAReader::getBlendShapeTargetDeltaZs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 132 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getBlendShapeTargetDeltaZs(uint16 meshIndex,uint16 blendShapeTargetIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96297"></a>

## RigLogicDNAReader::getBlendShapeTargetVertexIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 133 · prototype

```
UE_API dna::ConstArrayView<uint32> RigLogicDNAReader::getBlendShapeTargetVertexIndices(uint16 meshIndex,uint16 blendShapeTargetIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96298"></a>

## RigLogicDNAReader::getMLControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 136 · prototype

```
UE_API uint16 RigLogicDNAReader::getMLControlCount() const
```

Комментарий исходника

```
Machine Learned Behavior
```

<a id="sym-96299"></a>

## RigLogicDNAReader::getMLControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 137 · prototype

```
UE_API dna::StringView RigLogicDNAReader::getMLControlName(uint16 index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96300"></a>

## RigLogicDNAReader::getNeuralNetworkCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 138 · prototype

```
UE_API uint16 RigLogicDNAReader::getNeuralNetworkCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96301"></a>

## RigLogicDNAReader::getNeuralNetworkIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 139 · prototype

```
UE_API uint16 RigLogicDNAReader::getNeuralNetworkIndexListCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96302"></a>

## RigLogicDNAReader::getNeuralNetworkIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 140 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getNeuralNetworkIndicesForLOD(uint16 lod) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96303"></a>

## RigLogicDNAReader::getMeshRegionCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 141 · prototype

```
UE_API uint16 RigLogicDNAReader::getMeshRegionCount(uint16 meshIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96304"></a>

## RigLogicDNAReader::getMeshRegionName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 142 · prototype

```
UE_API dna::StringView RigLogicDNAReader::getMeshRegionName(uint16 meshIndex,uint16 regionIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96305"></a>

## RigLogicDNAReader::getNeuralNetworkIndicesForMeshRegion

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 143 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getNeuralNetworkIndicesForMeshRegion(uint16 meshIndex,uint16 regionIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96306"></a>

## RigLogicDNAReader::getNeuralNetworkInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 144 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getNeuralNetworkInputIndices(uint16 netIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96307"></a>

## RigLogicDNAReader::getNeuralNetworkOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 145 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getNeuralNetworkOutputIndices(uint16 netIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96308"></a>

## RigLogicDNAReader::getNeuralNetworkLayerCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 146 · prototype

```
UE_API uint16 RigLogicDNAReader::getNeuralNetworkLayerCount(uint16 netIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96309"></a>

## RigLogicDNAReader::getNeuralNetworkLayerActivationFunction

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 147 · prototype

```
UE_API dna::ActivationFunction RigLogicDNAReader::getNeuralNetworkLayerActivationFunction(uint16 netIndex,uint16 layerIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96310"></a>

## RigLogicDNAReader::getNeuralNetworkLayerActivationFunctionParameters

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 148 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getNeuralNetworkLayerActivationFunctionParameters(uint16 netIndex,uint16 layerIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96311"></a>

## RigLogicDNAReader::getNeuralNetworkLayerBiases

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 149 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getNeuralNetworkLayerBiases(uint16 netIndex,uint16 layerIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96312"></a>

## RigLogicDNAReader::getNeuralNetworkLayerWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 150 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getNeuralNetworkLayerWeights(uint16 netIndex,uint16 layerIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96313"></a>

## RigLogicDNAReader::getRBFPoseCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 153 · prototype

```
UE_API uint16 RigLogicDNAReader::getRBFPoseCount() const
```

Комментарий исходника

```
RBFBehaviorReader methods
```

<a id="sym-96314"></a>

## RigLogicDNAReader::getRBFPoseName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 154 · prototype

```
UE_API dna::StringView RigLogicDNAReader::getRBFPoseName(uint16 poseIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96315"></a>

## RigLogicDNAReader::getRBFPoseJointOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 155 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getRBFPoseJointOutputIndices(uint16 poseIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96316"></a>

## RigLogicDNAReader::getRBFPoseBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 156 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getRBFPoseBlendShapeChannelOutputIndices(uint16 poseIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96317"></a>

## RigLogicDNAReader::getRBFPoseAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 157 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getRBFPoseAnimatedMapOutputIndices(uint16 poseIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96318"></a>

## RigLogicDNAReader::getRBFPoseJointOutputValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 158 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getRBFPoseJointOutputValues(uint16 poseIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96319"></a>

## RigLogicDNAReader::getRBFPoseScale

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 159 · prototype

```
UE_API float RigLogicDNAReader::getRBFPoseScale(uint16 poseIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96320"></a>

## RigLogicDNAReader::getRBFPoseControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 160 · prototype

```
UE_API uint16 RigLogicDNAReader::getRBFPoseControlCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96321"></a>

## RigLogicDNAReader::getRBFPoseControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 161 · prototype

```
UE_API dna::StringView RigLogicDNAReader::getRBFPoseControlName(uint16 poseControlIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96322"></a>

## RigLogicDNAReader::getRBFPoseInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 162 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getRBFPoseInputControlIndices(uint16 poseIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96323"></a>

## RigLogicDNAReader::getRBFPoseOutputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 163 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getRBFPoseOutputControlIndices(uint16 poseIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96324"></a>

## RigLogicDNAReader::getRBFPoseOutputControlWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 164 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getRBFPoseOutputControlWeights(uint16 poseIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96325"></a>

## RigLogicDNAReader::getRBFSolverCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 165 · prototype

```
UE_API uint16 RigLogicDNAReader::getRBFSolverCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96326"></a>

## RigLogicDNAReader::getRBFSolverIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 166 · prototype

```
UE_API uint16 RigLogicDNAReader::getRBFSolverIndexListCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96327"></a>

## RigLogicDNAReader::getRBFSolverIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 167 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getRBFSolverIndicesForLOD(uint16 lod) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96328"></a>

## RigLogicDNAReader::getRBFSolverName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 168 · prototype

```
UE_API dna::StringView RigLogicDNAReader::getRBFSolverName(uint16 solverIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96329"></a>

## RigLogicDNAReader::getRBFSolverRawControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 169 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getRBFSolverRawControlIndices(uint16 solverIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96330"></a>

## RigLogicDNAReader::getRBFSolverPoseIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 170 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getRBFSolverPoseIndices(uint16 solverIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96331"></a>

## RigLogicDNAReader::getRBFSolverRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 171 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getRBFSolverRawControlValues(uint16 solverIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96332"></a>

## RigLogicDNAReader::getRBFSolverType

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 172 · prototype

```
UE_API dna::RBFSolverType RigLogicDNAReader::getRBFSolverType(uint16 solverIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96333"></a>

## RigLogicDNAReader::getRBFSolverRadius

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 173 · prototype

```
UE_API float RigLogicDNAReader::getRBFSolverRadius(uint16 solverIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96334"></a>

## RigLogicDNAReader::getRBFSolverAutomaticRadius

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 174 · prototype

```
UE_API dna::AutomaticRadius RigLogicDNAReader::getRBFSolverAutomaticRadius(uint16 solverIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96335"></a>

## RigLogicDNAReader::getRBFSolverWeightThreshold

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 175 · prototype

```
UE_API float RigLogicDNAReader::getRBFSolverWeightThreshold(uint16 solverIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96336"></a>

## RigLogicDNAReader::getRBFSolverDistanceMethod

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 176 · prototype

```
UE_API dna::RBFDistanceMethod RigLogicDNAReader::getRBFSolverDistanceMethod(uint16 solverIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96337"></a>

## RigLogicDNAReader::getRBFSolverNormalizeMethod

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 177 · prototype

```
UE_API dna::RBFNormalizeMethod RigLogicDNAReader::getRBFSolverNormalizeMethod(uint16 solverIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96338"></a>

## RigLogicDNAReader::getRBFSolverFunctionType

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 178 · prototype

```
UE_API dna::RBFFunctionType RigLogicDNAReader::getRBFSolverFunctionType(uint16 solverIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96339"></a>

## RigLogicDNAReader::getRBFSolverTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 179 · prototype

```
UE_API dna::TwistAxis RigLogicDNAReader::getRBFSolverTwistAxis(uint16 solverIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96340"></a>

## RigLogicDNAReader::getJointTranslationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 182 · prototype

```
UE_API dna::TranslationRepresentation RigLogicDNAReader::getJointTranslationRepresentation(uint16 jointIndex) const
```

Комментарий исходника

```
JointBehaviorMetadataReader methods
```

<a id="sym-96341"></a>

## RigLogicDNAReader::getJointRotationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 183 · prototype

```
UE_API dna::RotationRepresentation RigLogicDNAReader::getJointRotationRepresentation(uint16 jointIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96342"></a>

## RigLogicDNAReader::getJointScaleRepresentation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 184 · prototype

```
UE_API dna::ScaleRepresentation RigLogicDNAReader::getJointScaleRepresentation(uint16 jointIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96343"></a>

## RigLogicDNAReader::getTwistCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 187 · prototype

```
UE_API uint16 RigLogicDNAReader::getTwistCount() const
```

Комментарий исходника

```
TwistSwingBehaviorReader methods
```

<a id="sym-96344"></a>

## RigLogicDNAReader::getTwistSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 188 · prototype

```
UE_API dna::TwistAxis RigLogicDNAReader::getTwistSetupTwistAxis(uint16 twistIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96345"></a>

## RigLogicDNAReader::getTwistInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 189 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getTwistInputControlIndices(uint16 twistIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96346"></a>

## RigLogicDNAReader::getTwistOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 190 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getTwistOutputJointIndices(uint16 twistIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96347"></a>

## RigLogicDNAReader::getTwistBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 191 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getTwistBlendWeights(uint16 twistIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96348"></a>

## RigLogicDNAReader::getSwingCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 192 · prototype

```
UE_API uint16 RigLogicDNAReader::getSwingCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96349"></a>

## RigLogicDNAReader::getSwingSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 193 · prototype

```
UE_API dna::TwistAxis RigLogicDNAReader::getSwingSetupTwistAxis(uint16 swingIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96350"></a>

## RigLogicDNAReader::getSwingInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 194 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getSwingInputControlIndices(uint16 swingIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96351"></a>

## RigLogicDNAReader::getSwingOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 195 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getSwingOutputJointIndices(uint16 swingIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96352"></a>

## RigLogicDNAReader::getSwingBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 196 · prototype

```
UE_API dna::ConstArrayView<float> RigLogicDNAReader::getSwingBlendWeights(uint16 swingIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-96353"></a>

## RigLogicDNAReader::getMLTypeCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 199 · prototype

```
UE_API uint16 RigLogicDNAReader::getMLTypeCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94736)

Комментарий исходника

```
MachineLearnedBehaviorExtReader methods
```

<a id="sym-96354"></a>

## RigLogicDNAReader::getMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 200 · prototype

```
UE_API uint16 RigLogicDNAReader::getMLOperationSetCount(uint16 mlTypeIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94737)

<a id="sym-96355"></a>

## RigLogicDNAReader::getMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 201 · prototype

```
UE_API uint16 RigLogicDNAReader::getMLOperationCount(uint16 mlTypeIndex,uint16 mlOperationSetIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94738)

<a id="sym-96356"></a>

## RigLogicDNAReader::getMLOperationType

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 202 · prototype

```
UE_API dna::MachineLearnedBehaviorOperationType RigLogicDNAReader::getMLOperationType(uint16 mlTypeIndex,uint16 mlOperationSetIndex,uint16 mlOperationIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94739)

<a id="sym-96357"></a>

## RigLogicDNAReader::getMLOperationParameters

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 203 · prototype

```
UE_API dna::ConstArrayView<uint32> RigLogicDNAReader::getMLOperationParameters(uint16 mlTypeIndex,uint16 mlOperationSetIndex,uint16 mlOperationIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94740)

<a id="sym-96358"></a>

## RigLogicDNAReader::getMLOperationDependencyOperationSetIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 204 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getMLOperationDependencyOperationSetIndices(uint16 mlTypeIndex,uint16 mlOperationSetIndex,uint16 mlOperationIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94741)

<a id="sym-96359"></a>

## RigLogicDNAReader::getMLOperationDependencyOperationIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 205 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getMLOperationDependencyOperationIndices(uint16 mlTypeIndex,uint16 mlOperationSetIndex,uint16 mlOperationIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94742)

<a id="sym-96360"></a>

## RigLogicDNAReader::getMLOperationIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 206 · prototype

```
UE_API uint16 RigLogicDNAReader::getMLOperationIndexListCount(uint16 mlTypeIndex,uint16 mlOperationSetIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94743)

<a id="sym-96361"></a>

## RigLogicDNAReader::getMLOperationIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 207 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getMLOperationIndicesForLOD(uint16 mlTypeIndex,uint16 mlOperationSetIndex,uint16 lod) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94744)

<a id="sym-96362"></a>

## RigLogicDNAReader::getMLJointsInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 208 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getMLJointsInputIndices() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94745)

<a id="sym-96363"></a>

## RigLogicDNAReader::getMLJointsOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 209 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getMLJointsOutputIndices() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94746)

<a id="sym-96364"></a>

## RigLogicDNAReader::getMLJointsParameterKeys

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 210 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getMLJointsParameterKeys() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94747)

<a id="sym-96365"></a>

## RigLogicDNAReader::getMLJointsParameterValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 211 · prototype

```
UE_API dna::ConstArrayView<uint16> RigLogicDNAReader::getMLJointsParameterValues() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94748)

<a id="sym-96366"></a>

## RigLogicDNAReader::unload

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 214 · prototype

```
UE_API void RigLogicDNAReader::unload(dna::DataLayer Layer)
```

[Разбор связанной реализации](symbols-0095.md#sym-94749)

Комментарий исходника

```
Reader
```

<a id="sym-96367"></a>

## RigLogicDNAReader::destroy

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicDNAReader.h, строка 215 · prototype

```
UE_API void RigLogicDNAReader::destroy(dna::Reader * Pointer)
```

[Разбор связанной реализации](symbols-0095.md#sym-94750)

<a id="sym-96368"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicModule.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRigLogic,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-96369"></a>

## FRigLogicModule::StartupModule

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicModule.h, строка 42 · prototype

```
UE_API void FRigLogicModule::StartupModule()
```

[Разбор связанной реализации](symbols-0095.md#sym-94773)

<a id="sym-96370"></a>

## FRigLogicModule::ShutdownModule

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigLogicModule.h, строка 43 · prototype

```
UE_API void FRigLogicModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0095.md#sym-94774)

<a id="sym-96371"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigUnit_RigLogic.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRigLogicUnit,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-96372"></a>

## FRigUnit_RigLogic_Data::FRigUnit_RigLogic_Data

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigUnit_RigLogic.h, строка 61 · prototype

```
FRigUnit_RigLogic_Data::FRigUnit_RigLogic_Data()
```

[Разбор связанной реализации](symbols-0095.md#sym-94777)

<a id="sym-96373"></a>

## FRigUnit_RigLogic_Data::~FRigUnit_RigLogic_Data

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigUnit_RigLogic.h, строка 62 · prototype

```
FRigUnit_RigLogic_Data::~FRigUnit_RigLogic_Data()
```

[Разбор связанной реализации](symbols-0095.md#sym-94778)

<a id="sym-96374"></a>

## FRigUnit_RigLogic_Data::FRigUnit_RigLogic_Data

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigUnit_RigLogic.h, строка 63 · prototype

```
FRigUnit_RigLogic_Data::FRigUnit_RigLogic_Data(const FRigUnit_RigLogic_Data & Other)
```

[Разбор связанной реализации](symbols-0095.md#sym-94779)

<a id="sym-96375"></a>

## FRigUnit_RigLogic_Data::operator =

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigUnit_RigLogic.h, строка 64 · prototype

```
FRigUnit_RigLogic_Data & FRigUnit_RigLogic_Data::operator =(const FRigUnit_RigLogic_Data & Other)
```

[Разбор связанной реализации](symbols-0095.md#sym-94780)

<a id="sym-96376"></a>

## FRigUnit_RigLogic_Data::IsRigLogicInitialized

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigUnit_RigLogic.h, строка 121 · prototype

```
bool FRigUnit_RigLogic_Data::IsRigLogicInitialized()
```

[Разбор связанной реализации](symbols-0095.md#sym-94781)

<a id="sym-96377"></a>

## FRigUnit_RigLogic_Data::InitializeRigLogic

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigUnit_RigLogic.h, строка 122 · prototype

```
void FRigUnit_RigLogic_Data::InitializeRigLogic(const URigHierarchy * InHierarchy,TSharedPtr<FSharedRigRuntimeContext> NewContext)
```

[Разбор связанной реализации](symbols-0095.md#sym-94782)

<a id="sym-96378"></a>

## FRigUnit_RigLogic_Data::MapInputCurveIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigUnit_RigLogic.h, строка 125 · prototype

```
void FRigUnit_RigLogic_Data::MapInputCurveIndices(const URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0095.md#sym-94783)

Комментарий исходника

```
Makes a map of input curve indices from DNA file to the control rig curves *
```

<a id="sym-96379"></a>

## FRigUnit_RigLogic_Data::MapMLMaskCurveIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigUnit_RigLogic.h, строка 127 · prototype

```
void FRigUnit_RigLogic_Data::MapMLMaskCurveIndices(const URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0095.md#sym-94784)

Комментарий исходника

```
Makes a map of neural net mask indices from DNA file to the control rig curves *
```

<a id="sym-96380"></a>

## FRigUnit_RigLogic_Data::MapJoints

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigUnit_RigLogic.h, строка 129 · prototype

```
void FRigUnit_RigLogic_Data::MapJoints(const URigHierarchy * Hierarchy)
```

[Разбор связанной реализации](symbols-0095.md#sym-94785)

Комментарий исходника

```
Uses names to map joint indices from DNA file to the indices of bones in control rig hierarchy *
```

<a id="sym-96381"></a>

## FRigUnit_RigLogic_Data::MapDriverJoints

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigUnit_RigLogic.h, строка 130 · prototype

```
void FRigUnit_RigLogic_Data::MapDriverJoints(const URigHierarchy * Hierarchy)
```

[Разбор связанной реализации](symbols-0095.md#sym-94786)

<a id="sym-96382"></a>

## FRigUnit_RigLogic_Data::MapMorphTargets

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigUnit_RigLogic.h, строка 133 · prototype

```
void FRigUnit_RigLogic_Data::MapMorphTargets(const URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0095.md#sym-94789)

Комментарий исходника

```
Uses names of blend shapes and meshes in DNA file, for all LODs, to map their indices to the indices of
morph target curves in the curve container; curve name format is <mesh>__<blendshape> *
```

<a id="sym-96383"></a>

## FRigUnit_RigLogic_Data::MapMaskMultipliers

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigUnit_RigLogic.h, строка 136 · prototype

```
void FRigUnit_RigLogic_Data::MapMaskMultipliers(const URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0095.md#sym-94790)

Комментарий исходника

```
Uses names to map mask multiplier indices from DNA file, for all LODs, to the indices of curves in the
control rig's curve container *
```

<a id="sym-96384"></a>

## FRigUnit_RigLogic_Data::CalculateRigLogic

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigUnit_RigLogic.h, строка 139 · prototype

```
void FRigUnit_RigLogic_Data::CalculateRigLogic(const URigHierarchy * InHierarchy,TArrayView<const float> NeutralJointValues)
```

[Разбор связанной реализации](symbols-0095.md#sym-94791)

Комментарий исходника

```
Calculates joint positions, orientation and scale based on inputs curves of the control rig *
```

<a id="sym-96385"></a>

## FRigUnit_RigLogic_Data::UpdateJoints

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigUnit_RigLogic.h, строка 141 · prototype

```
void FRigUnit_RigLogic_Data::UpdateJoints(URigHierarchy * Hierarchy,TArrayView<const float> NeutralJointValues,TArrayView<const float> DeltaJointValues)
```

[Разбор связанной реализации](symbols-0095.md#sym-94792)

Комментарий исходника

```
Updates joint positions in the hierarchy based on inputs curves of the control rig *
```

<a id="sym-96386"></a>

## FRigUnit_RigLogic_Data::UpdateBlendShapeCurves

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigUnit_RigLogic.h, строка 143 · prototype

```
void FRigUnit_RigLogic_Data::UpdateBlendShapeCurves(URigHierarchy * InHierarchy,TArrayView<const float> BlendShapeValues)
```

[Разбор связанной реализации](symbols-0095.md#sym-94793)

Комментарий исходника

```
Updates morph target curve values based on values of input curves of the control rig *
```

<a id="sym-96387"></a>

## FRigUnit_RigLogic_Data::UpdateAnimMapCurves

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigUnit_RigLogic.h, строка 145 · prototype

```
void FRigUnit_RigLogic_Data::UpdateAnimMapCurves(URigHierarchy * InHierarchy,TArrayView<const float> AnimMapOutputs)
```

[Разбор связанной реализации](symbols-0095.md#sym-94794)

Комментарий исходника

```
Updates anim map curve values based on values of input curves of the control rig *
```

<a id="sym-96388"></a>

## FRigUnit_RigLogic::FRigUnit_RigLogic

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigUnit_RigLogic.h, строка 157 · function

```
FRigUnit_RigLogic::FRigUnit_RigLogic()
```

AST · строки 157–160

```
158 Инициализирует — : Data() , bIsInitialized(false)
160 Пустое тело функции.
```

<a id="sym-96389"></a>

## FRigUnit_RigLogic::RIGVM_METHOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigUnit_RigLogic.h, строка 169 · prototype

```
FRigUnit_RigLogic::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-96390"></a>

## FRigUnit_RigLogic::GetSharedRigRuntimeContext

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/RigUnit_RigLogic.h, строка 173 · prototype

```
TSharedPtr<FSharedRigRuntimeContext> FRigUnit_RigLogic::GetSharedRigRuntimeContext(USkeletalMesh * SkelMesh)
```

[Разбор связанной реализации](symbols-0095.md#sym-94795)

<a id="sym-96391"></a>

## FSharedRigRuntimeContext::FSharedRigRuntimeContext

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SharedRigRuntimeContext.h, строка 32 · prototype

```
FSharedRigRuntimeContext::FSharedRigRuntimeContext()
```

[Разбор связанной реализации](symbols-0095.md#sym-94797)

Комментарий исходника

```
Deprecated default constructor for ABI compatibility
```

<a id="sym-96392"></a>

## FSharedRigRuntimeContext::FSharedRigRuntimeContext

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SharedRigRuntimeContext.h, строка 34 · prototype

```
FSharedRigRuntimeContext::FSharedRigRuntimeContext(TSharedPtr<IDNAReader> InBehaviorReader,TSharedPtr<FRigLogic> InRigLogic)
```

[Разбор связанной реализации](symbols-0095.md#sym-94798)

<a id="sym-96393"></a>

## FSharedRigRuntimeContext::CacheVariableJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SharedRigRuntimeContext.h, строка 35 · prototype

```
void FSharedRigRuntimeContext::CacheVariableJointIndices()
```

[Разбор связанной реализации](symbols-0095.md#sym-94799)

<a id="sym-96394"></a>

## FSharedRigRuntimeContext::CacheInverseNeutralJointRotations

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SharedRigRuntimeContext.h, строка 36 · prototype

```
void FSharedRigRuntimeContext::CacheInverseNeutralJointRotations()
```

[Разбор связанной реализации](symbols-0095.md#sym-94800)

<a id="sym-96395"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 19 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSkelMeshDNAReader,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-96396"></a>

## FSkelMeshDNAReader::FSkelMeshDNAReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 25 · prototype

```
UE_API FSkelMeshDNAReader::FSkelMeshDNAReader(UDNAAsset * DNAAsset)
```

[Разбор связанной реализации](symbols-0095.md#sym-94802)

<a id="sym-96397"></a>

## FSkelMeshDNAReader::GetFileFormatGeneration

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 28 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetFileFormatGeneration() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94803)

Комментарий исходника

```
Header
```

<a id="sym-96398"></a>

## FSkelMeshDNAReader::GetFileFormatVersion

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 29 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetFileFormatVersion() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94804)

<a id="sym-96399"></a>

## FSkelMeshDNAReader::GetName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 31 · prototype

```
UE_API FString FSkelMeshDNAReader::GetName() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94805)

Комментарий исходника

```
Descriptor
```

<a id="sym-96400"></a>

## FSkelMeshDNAReader::GetArchetype

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 32 · prototype

```
UE_API EArchetype FSkelMeshDNAReader::GetArchetype() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94806)

<a id="sym-96401"></a>

## FSkelMeshDNAReader::GetGender

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 33 · prototype

```
UE_API EGender FSkelMeshDNAReader::GetGender() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94807)

<a id="sym-96402"></a>

## FSkelMeshDNAReader::GetAge

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 34 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetAge() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94808)

<a id="sym-96403"></a>

## FSkelMeshDNAReader::GetMetaDataCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 35 · prototype

```
UE_API uint32 FSkelMeshDNAReader::GetMetaDataCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94809)

<a id="sym-96404"></a>

## FSkelMeshDNAReader::GetMetaDataKey

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 36 · prototype

```
UE_API FString FSkelMeshDNAReader::GetMetaDataKey(uint32 Index) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94810)

<a id="sym-96405"></a>

## FSkelMeshDNAReader::GetMetaDataValue

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 37 · prototype

```
UE_API FString FSkelMeshDNAReader::GetMetaDataValue(const FString & Key) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94811)

<a id="sym-96406"></a>

## FSkelMeshDNAReader::GetTranslationUnit

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 38 · prototype

```
UE_API ETranslationUnit FSkelMeshDNAReader::GetTranslationUnit() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94812)

<a id="sym-96407"></a>

## FSkelMeshDNAReader::GetRotationUnit

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 39 · prototype

```
UE_API ERotationUnit FSkelMeshDNAReader::GetRotationUnit() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94813)

<a id="sym-96408"></a>

## FSkelMeshDNAReader::GetCoordinateSystem

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 40 · prototype

```
UE_API FCoordinateSystem FSkelMeshDNAReader::GetCoordinateSystem() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94814)

<a id="sym-96409"></a>

## FSkelMeshDNAReader::GetRotationSequence

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 41 · prototype

```
UE_API ERotationSequence FSkelMeshDNAReader::GetRotationSequence() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94815)

<a id="sym-96410"></a>

## FSkelMeshDNAReader::GetRotationSign

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 42 · prototype

```
UE_API FRotationSign FSkelMeshDNAReader::GetRotationSign() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94816)

<a id="sym-96411"></a>

## FSkelMeshDNAReader::GetFaceWindingOrder

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 43 · prototype

```
UE_API EFaceWindingOrder FSkelMeshDNAReader::GetFaceWindingOrder() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94817)

<a id="sym-96412"></a>

## FSkelMeshDNAReader::GetLODCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 44 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetLODCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94818)

<a id="sym-96413"></a>

## FSkelMeshDNAReader::GetDBMaxLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 45 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetDBMaxLOD() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94819)

<a id="sym-96414"></a>

## FSkelMeshDNAReader::GetDBComplexity

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 46 · prototype

```
UE_API FString FSkelMeshDNAReader::GetDBComplexity() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94820)

<a id="sym-96415"></a>

## FSkelMeshDNAReader::GetDBName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 47 · prototype

```
UE_API FString FSkelMeshDNAReader::GetDBName() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94821)

<a id="sym-96416"></a>

## FSkelMeshDNAReader::GetGUIControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 49 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetGUIControlCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94822)

Комментарий исходника

```
Definition
```

<a id="sym-96417"></a>

## FSkelMeshDNAReader::GetGUIControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 50 · prototype

```
UE_API FString FSkelMeshDNAReader::GetGUIControlName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94823)

<a id="sym-96418"></a>

## FSkelMeshDNAReader::GetRawControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 51 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetRawControlCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94824)

<a id="sym-96419"></a>

## FSkelMeshDNAReader::GetRawControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 52 · prototype

```
UE_API FString FSkelMeshDNAReader::GetRawControlName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94825)

<a id="sym-96420"></a>

## FSkelMeshDNAReader::GetJointCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 53 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetJointCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94826)

<a id="sym-96421"></a>

## FSkelMeshDNAReader::GetJointName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 54 · prototype

```
UE_API FString FSkelMeshDNAReader::GetJointName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94827)

<a id="sym-96422"></a>

## FSkelMeshDNAReader::GetJointIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 55 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetJointIndexListCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94828)

<a id="sym-96423"></a>

## FSkelMeshDNAReader::GetJointIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 56 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetJointIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94829)

<a id="sym-96424"></a>

## FSkelMeshDNAReader::GetJointParentIndex

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 57 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetJointParentIndex(uint16 Index) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94847)

<a id="sym-96425"></a>

## FSkelMeshDNAReader::GetBlendShapeChannelCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 58 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetBlendShapeChannelCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94830)

<a id="sym-96426"></a>

## FSkelMeshDNAReader::GetBlendShapeChannelName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 59 · prototype

```
UE_API FString FSkelMeshDNAReader::GetBlendShapeChannelName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94831)

<a id="sym-96427"></a>

## FSkelMeshDNAReader::GetBlendShapeChannelIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 60 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetBlendShapeChannelIndexListCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94832)

<a id="sym-96428"></a>

## FSkelMeshDNAReader::GetBlendShapeChannelIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 61 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetBlendShapeChannelIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94833)

<a id="sym-96429"></a>

## FSkelMeshDNAReader::GetAnimatedMapCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 62 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetAnimatedMapCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94834)

<a id="sym-96430"></a>

## FSkelMeshDNAReader::GetAnimatedMapName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 63 · prototype

```
UE_API FString FSkelMeshDNAReader::GetAnimatedMapName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94835)

<a id="sym-96431"></a>

## FSkelMeshDNAReader::GetAnimatedMapIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 64 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetAnimatedMapIndexListCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94836)

<a id="sym-96432"></a>

## FSkelMeshDNAReader::GetAnimatedMapIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 65 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetAnimatedMapIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94837)

<a id="sym-96433"></a>

## FSkelMeshDNAReader::GetMeshCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 66 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetMeshCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94838)

<a id="sym-96434"></a>

## FSkelMeshDNAReader::GetMeshName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 67 · prototype

```
UE_API FString FSkelMeshDNAReader::GetMeshName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94839)

<a id="sym-96435"></a>

## FSkelMeshDNAReader::GetMeshIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 68 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetMeshIndexListCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94840)

<a id="sym-96436"></a>

## FSkelMeshDNAReader::GetMeshIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 69 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetMeshIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94841)

<a id="sym-96437"></a>

## FSkelMeshDNAReader::GetMeshBlendShapeChannelMappingCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 70 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetMeshBlendShapeChannelMappingCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94842)

<a id="sym-96438"></a>

## FSkelMeshDNAReader::GetMeshBlendShapeChannelMapping

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 71 · prototype

```
UE_API FMeshBlendShapeChannelMapping FSkelMeshDNAReader::GetMeshBlendShapeChannelMapping(uint16 Index) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94843)

<a id="sym-96439"></a>

## FSkelMeshDNAReader::GetMeshBlendShapeChannelMappingIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 72 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetMeshBlendShapeChannelMappingIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94844)

<a id="sym-96440"></a>

## FSkelMeshDNAReader::GetNeutralJointTranslation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 73 · prototype

```
UE_API FVector FSkelMeshDNAReader::GetNeutralJointTranslation(uint16 Index) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94845)

<a id="sym-96441"></a>

## FSkelMeshDNAReader::GetNeutralJointRotation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 74 · prototype

```
UE_API FVector FSkelMeshDNAReader::GetNeutralJointRotation(uint16 Index) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94846)

<a id="sym-96442"></a>

## FSkelMeshDNAReader::GetGUIToRawInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 76 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetGUIToRawInputIndices() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94848)

Комментарий исходника

```
Behavior
```

<a id="sym-96443"></a>

## FSkelMeshDNAReader::GetGUIToRawOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 77 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetGUIToRawOutputIndices() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94849)

<a id="sym-96444"></a>

## FSkelMeshDNAReader::GetGUIToRawFromValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 78 · prototype

```
UE_API TArrayView<const float> FSkelMeshDNAReader::GetGUIToRawFromValues() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94850)

<a id="sym-96445"></a>

## FSkelMeshDNAReader::GetGUIToRawToValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 79 · prototype

```
UE_API TArrayView<const float> FSkelMeshDNAReader::GetGUIToRawToValues() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94851)

<a id="sym-96446"></a>

## FSkelMeshDNAReader::GetGUIToRawSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 80 · prototype

```
UE_API TArrayView<const float> FSkelMeshDNAReader::GetGUIToRawSlopeValues() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94852)

<a id="sym-96447"></a>

## FSkelMeshDNAReader::GetGUIToRawCutValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 81 · prototype

```
UE_API TArrayView<const float> FSkelMeshDNAReader::GetGUIToRawCutValues() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94853)

<a id="sym-96448"></a>

## FSkelMeshDNAReader::GetPSDCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 82 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetPSDCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94854)

<a id="sym-96449"></a>

## FSkelMeshDNAReader::GetPSDRowIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 83 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetPSDRowIndices() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94855)

<a id="sym-96450"></a>

## FSkelMeshDNAReader::GetPSDColumnIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 84 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetPSDColumnIndices() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94856)

<a id="sym-96451"></a>

## FSkelMeshDNAReader::GetPSDValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 85 · prototype

```
UE_API TArrayView<const float> FSkelMeshDNAReader::GetPSDValues() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94857)

<a id="sym-96452"></a>

## FSkelMeshDNAReader::GetJointRowCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 86 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetJointRowCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94858)

<a id="sym-96453"></a>

## FSkelMeshDNAReader::GetJointColumnCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 87 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetJointColumnCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94859)

<a id="sym-96454"></a>

## FSkelMeshDNAReader::GetJointVariableAttributeIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 88 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetJointVariableAttributeIndices(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94861)

<a id="sym-96455"></a>

## FSkelMeshDNAReader::GetJointGroupCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 89 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetJointGroupCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94862)

<a id="sym-96456"></a>

## FSkelMeshDNAReader::GetJointGroupLODs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 90 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetJointGroupLODs(uint16 JointGroupIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94863)

<a id="sym-96457"></a>

## FSkelMeshDNAReader::GetJointGroupInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 91 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetJointGroupInputIndices(uint16 JointGroupIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94864)

<a id="sym-96458"></a>

## FSkelMeshDNAReader::GetJointGroupOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 92 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetJointGroupOutputIndices(uint16 JointGroupIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94865)

<a id="sym-96459"></a>

## FSkelMeshDNAReader::GetJointGroupValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 93 · prototype

```
UE_API TArrayView<const float> FSkelMeshDNAReader::GetJointGroupValues(uint16 JointGroupIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94866)

<a id="sym-96460"></a>

## FSkelMeshDNAReader::GetJointGroupJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 94 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetJointGroupJointIndices(uint16 JointGroupIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94860)

<a id="sym-96461"></a>

## FSkelMeshDNAReader::GetBlendShapeChannelLODs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 95 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetBlendShapeChannelLODs() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94867)

<a id="sym-96462"></a>

## FSkelMeshDNAReader::GetBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 96 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetBlendShapeChannelOutputIndices() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94869)

<a id="sym-96463"></a>

## FSkelMeshDNAReader::GetBlendShapeChannelInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 97 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetBlendShapeChannelInputIndices() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94868)

<a id="sym-96464"></a>

## FSkelMeshDNAReader::GetAnimatedMapLODs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 98 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetAnimatedMapLODs() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94870)

<a id="sym-96465"></a>

## FSkelMeshDNAReader::GetAnimatedMapInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 99 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetAnimatedMapInputIndices() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94871)

<a id="sym-96466"></a>

## FSkelMeshDNAReader::GetAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 100 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetAnimatedMapOutputIndices() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94872)

<a id="sym-96467"></a>

## FSkelMeshDNAReader::GetAnimatedMapFromValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 101 · prototype

```
UE_API TArrayView<const float> FSkelMeshDNAReader::GetAnimatedMapFromValues() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94873)

<a id="sym-96468"></a>

## FSkelMeshDNAReader::GetAnimatedMapToValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 102 · prototype

```
UE_API TArrayView<const float> FSkelMeshDNAReader::GetAnimatedMapToValues() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94874)

<a id="sym-96469"></a>

## FSkelMeshDNAReader::GetAnimatedMapSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 103 · prototype

```
UE_API TArrayView<const float> FSkelMeshDNAReader::GetAnimatedMapSlopeValues() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94875)

<a id="sym-96470"></a>

## FSkelMeshDNAReader::GetAnimatedMapCutValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 104 · prototype

```
UE_API TArrayView<const float> FSkelMeshDNAReader::GetAnimatedMapCutValues() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94876)

<a id="sym-96471"></a>

## FSkelMeshDNAReader::GetVertexPositionCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 106 · prototype

```
UE_API uint32 FSkelMeshDNAReader::GetVertexPositionCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94877)

Комментарий исходника

```
Geometry
```

<a id="sym-96472"></a>

## FSkelMeshDNAReader::GetVertexPosition

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 107 · prototype

```
UE_API FVector FSkelMeshDNAReader::GetVertexPosition(uint16 MeshIndex,uint32 VertexIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94878)

<a id="sym-96473"></a>

## FSkelMeshDNAReader::GetVertexPositionXs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 108 · prototype

```
UE_API TArrayView<const float> FSkelMeshDNAReader::GetVertexPositionXs(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94879)

<a id="sym-96474"></a>

## FSkelMeshDNAReader::GetVertexPositionYs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 109 · prototype

```
UE_API TArrayView<const float> FSkelMeshDNAReader::GetVertexPositionYs(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94880)

<a id="sym-96475"></a>

## FSkelMeshDNAReader::GetVertexPositionZs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 110 · prototype

```
UE_API TArrayView<const float> FSkelMeshDNAReader::GetVertexPositionZs(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94881)

<a id="sym-96476"></a>

## FSkelMeshDNAReader::GetVertexTextureCoordinateCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 111 · prototype

```
UE_API uint32 FSkelMeshDNAReader::GetVertexTextureCoordinateCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94882)

<a id="sym-96477"></a>

## FSkelMeshDNAReader::GetVertexTextureCoordinate

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 112 · prototype

```
UE_API FTextureCoordinate FSkelMeshDNAReader::GetVertexTextureCoordinate(uint16 MeshIndex,uint32 TextureCoordinateIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94883)

<a id="sym-96478"></a>

## FSkelMeshDNAReader::GetVertexNormalCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 113 · prototype

```
UE_API uint32 FSkelMeshDNAReader::GetVertexNormalCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94884)

<a id="sym-96479"></a>

## FSkelMeshDNAReader::GetVertexNormal

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 114 · prototype

```
UE_API FVector FSkelMeshDNAReader::GetVertexNormal(uint16 MeshIndex,uint32 NormalIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94885)

<a id="sym-96480"></a>

## FSkelMeshDNAReader::GetFaceCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 115 · prototype

```
UE_API uint32 FSkelMeshDNAReader::GetFaceCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94888)

<a id="sym-96481"></a>

## FSkelMeshDNAReader::GetFaceVertexLayoutIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 116 · prototype

```
UE_API TArrayView<const uint32> FSkelMeshDNAReader::GetFaceVertexLayoutIndices(uint16 MeshIndex,uint32 FaceIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94889)

<a id="sym-96482"></a>

## FSkelMeshDNAReader::GetVertexLayoutCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 117 · prototype

```
UE_API uint32 FSkelMeshDNAReader::GetVertexLayoutCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94886)

<a id="sym-96483"></a>

## FSkelMeshDNAReader::GetVertexLayout

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 118 · prototype

```
UE_API FVertexLayout FSkelMeshDNAReader::GetVertexLayout(uint16 MeshIndex,uint32 LayoutIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94887)

<a id="sym-96484"></a>

## FSkelMeshDNAReader::GetMaximumInfluencePerVertex

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 119 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetMaximumInfluencePerVertex(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94890)

<a id="sym-96485"></a>

## FSkelMeshDNAReader::GetSkinWeightsCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 120 · prototype

```
UE_API uint32 FSkelMeshDNAReader::GetSkinWeightsCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94891)

<a id="sym-96486"></a>

## FSkelMeshDNAReader::GetSkinWeightsValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 121 · prototype

```
UE_API TArrayView<const float> FSkelMeshDNAReader::GetSkinWeightsValues(uint16 MeshIndex,uint32 VertexIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94892)

<a id="sym-96487"></a>

## FSkelMeshDNAReader::GetSkinWeightsJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 122 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetSkinWeightsJointIndices(uint16 MeshIndex,uint32 VertexIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94893)

<a id="sym-96488"></a>

## FSkelMeshDNAReader::GetBlendShapeTargetCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 123 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetBlendShapeTargetCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94894)

<a id="sym-96489"></a>

## FSkelMeshDNAReader::GetBlendShapeChannelIndex

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 124 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetBlendShapeChannelIndex(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94895)

<a id="sym-96490"></a>

## FSkelMeshDNAReader::GetBlendShapeTargetDeltaCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 125 · prototype

```
UE_API uint32 FSkelMeshDNAReader::GetBlendShapeTargetDeltaCount(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94896)

<a id="sym-96491"></a>

## FSkelMeshDNAReader::GetBlendShapeTargetDelta

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 126 · prototype

```
UE_API FVector FSkelMeshDNAReader::GetBlendShapeTargetDelta(uint16 MeshIndex,uint16 BlendShapeTargetIndex,uint32 DeltaIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94897)

<a id="sym-96492"></a>

## FSkelMeshDNAReader::GetBlendShapeTargetDeltaXs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 127 · prototype

```
UE_API TArrayView<const float> FSkelMeshDNAReader::GetBlendShapeTargetDeltaXs(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94898)

<a id="sym-96493"></a>

## FSkelMeshDNAReader::GetBlendShapeTargetDeltaYs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 128 · prototype

```
UE_API TArrayView<const float> FSkelMeshDNAReader::GetBlendShapeTargetDeltaYs(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94899)

<a id="sym-96494"></a>

## FSkelMeshDNAReader::GetBlendShapeTargetDeltaZs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 129 · prototype

```
UE_API TArrayView<const float> FSkelMeshDNAReader::GetBlendShapeTargetDeltaZs(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94900)

<a id="sym-96495"></a>

## FSkelMeshDNAReader::GetBlendShapeTargetVertexIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 130 · prototype

```
UE_API TArrayView<const uint32> FSkelMeshDNAReader::GetBlendShapeTargetVertexIndices(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94901)

<a id="sym-96496"></a>

## FSkelMeshDNAReader::GetMLControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 132 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetMLControlCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94902)

Комментарий исходника

```
Machine Learned Behavior
```

<a id="sym-96497"></a>

## FSkelMeshDNAReader::GetMLControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 133 · prototype

```
UE_API FString FSkelMeshDNAReader::GetMLControlName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94903)

<a id="sym-96498"></a>

## FSkelMeshDNAReader::GetNeuralNetworkCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 134 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetNeuralNetworkCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94904)

<a id="sym-96499"></a>

## FSkelMeshDNAReader::GetNeuralNetworkIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 135 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetNeuralNetworkIndexListCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94905)

<a id="sym-96500"></a>

## FSkelMeshDNAReader::GetNeuralNetworkIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 136 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetNeuralNetworkIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94906)

<a id="sym-96501"></a>

## FSkelMeshDNAReader::GetMeshRegionCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 137 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetMeshRegionCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94907)

<a id="sym-96502"></a>

## FSkelMeshDNAReader::GetMeshRegionName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 138 · prototype

```
UE_API FString FSkelMeshDNAReader::GetMeshRegionName(uint16 MeshIndex,uint16 RegionIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94908)

<a id="sym-96503"></a>

## FSkelMeshDNAReader::GetNeuralNetworkIndicesForMeshRegion

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 139 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetNeuralNetworkIndicesForMeshRegion(uint16 MeshIndex,uint16 RegionIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94909)

<a id="sym-96504"></a>

## FSkelMeshDNAReader::GetNeuralNetworkInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 140 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetNeuralNetworkInputIndices(uint16 NetIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94910)

<a id="sym-96505"></a>

## FSkelMeshDNAReader::GetNeuralNetworkOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 141 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetNeuralNetworkOutputIndices(uint16 NetIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94911)

<a id="sym-96506"></a>

## FSkelMeshDNAReader::GetNeuralNetworkLayerCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 142 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetNeuralNetworkLayerCount(uint16 NetIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94912)

<a id="sym-96507"></a>

## FSkelMeshDNAReader::GetNeuralNetworkLayerActivationFunction

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 143 · prototype

```
UE_API EActivationFunction FSkelMeshDNAReader::GetNeuralNetworkLayerActivationFunction(uint16 NetIndex,uint16 LayerIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94913)

<a id="sym-96508"></a>

## FSkelMeshDNAReader::GetNeuralNetworkLayerActivationFunctionParameters

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 144 · prototype

```
UE_API TArrayView<const float> FSkelMeshDNAReader::GetNeuralNetworkLayerActivationFunctionParameters(uint16 NetIndex,uint16 LayerIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94914)

<a id="sym-96509"></a>

## FSkelMeshDNAReader::GetNeuralNetworkLayerBiases

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 145 · prototype

```
UE_API TArrayView<const float> FSkelMeshDNAReader::GetNeuralNetworkLayerBiases(uint16 NetIndex,uint16 LayerIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94915)

<a id="sym-96510"></a>

## FSkelMeshDNAReader::GetNeuralNetworkLayerWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 146 · prototype

```
UE_API TArrayView<const float> FSkelMeshDNAReader::GetNeuralNetworkLayerWeights(uint16 NetIndex,uint16 LayerIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94916)

<a id="sym-96511"></a>

## FSkelMeshDNAReader::GetJointTranslationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 148 · prototype

```
UE_API ETranslationRepresentation FSkelMeshDNAReader::GetJointTranslationRepresentation(uint16 JointIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94917)

Комментарий исходника

```
JointBehaviorMetadataReader
```

<a id="sym-96512"></a>

## FSkelMeshDNAReader::GetJointRotationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 149 · prototype

```
UE_API ERotationRepresentation FSkelMeshDNAReader::GetJointRotationRepresentation(uint16 JointIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94918)

<a id="sym-96513"></a>

## FSkelMeshDNAReader::GetJointScaleRepresentation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 150 · prototype

```
UE_API EScaleRepresentation FSkelMeshDNAReader::GetJointScaleRepresentation(uint16 JointIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94919)

<a id="sym-96514"></a>

## FSkelMeshDNAReader::GetRBFPoseCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 152 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetRBFPoseCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94920)

Комментарий исходника

```
RBFBehavior
```

<a id="sym-96515"></a>

## FSkelMeshDNAReader::GetRBFPoseName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 153 · prototype

```
UE_API FString FSkelMeshDNAReader::GetRBFPoseName(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94921)

<a id="sym-96516"></a>

## FSkelMeshDNAReader::GetRBFPoseJointOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 154 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetRBFPoseJointOutputIndices(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94922)

<a id="sym-96517"></a>

## FSkelMeshDNAReader::GetRBFPoseBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 155 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetRBFPoseBlendShapeChannelOutputIndices(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94923)

<a id="sym-96518"></a>

## FSkelMeshDNAReader::GetRBFPoseAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 156 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetRBFPoseAnimatedMapOutputIndices(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94924)

<a id="sym-96519"></a>

## FSkelMeshDNAReader::GetRBFPoseJointOutputValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 157 · prototype

```
UE_API TArrayView<const float> FSkelMeshDNAReader::GetRBFPoseJointOutputValues(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94925)

<a id="sym-96520"></a>

## FSkelMeshDNAReader::GetRBFPoseScale

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 158 · prototype

```
UE_API float FSkelMeshDNAReader::GetRBFPoseScale(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94926)

<a id="sym-96521"></a>

## FSkelMeshDNAReader::GetRBFPoseControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 159 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetRBFPoseControlCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94927)

<a id="sym-96522"></a>

## FSkelMeshDNAReader::GetRBFPoseControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 160 · prototype

```
UE_API FString FSkelMeshDNAReader::GetRBFPoseControlName(uint16 PoseControlIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94928)

<a id="sym-96523"></a>

## FSkelMeshDNAReader::GetRBFPoseInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 161 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetRBFPoseInputControlIndices(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94929)

<a id="sym-96524"></a>

## FSkelMeshDNAReader::GetRBFPoseOutputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 162 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetRBFPoseOutputControlIndices(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94930)

<a id="sym-96525"></a>

## FSkelMeshDNAReader::GetRBFPoseOutputControlWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 163 · prototype

```
UE_API TArrayView<const float> FSkelMeshDNAReader::GetRBFPoseOutputControlWeights(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94931)

<a id="sym-96526"></a>

## FSkelMeshDNAReader::GetRBFSolverCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 164 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetRBFSolverCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94932)

<a id="sym-96527"></a>

## FSkelMeshDNAReader::GetRBFSolverIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 165 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetRBFSolverIndexListCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94933)

<a id="sym-96528"></a>

## FSkelMeshDNAReader::GetRBFSolverIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 166 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetRBFSolverIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94934)

<a id="sym-96529"></a>

## FSkelMeshDNAReader::GetRBFSolverName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 167 · prototype

```
UE_API FString FSkelMeshDNAReader::GetRBFSolverName(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94935)

<a id="sym-96530"></a>

## FSkelMeshDNAReader::GetRBFSolverRawControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 168 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetRBFSolverRawControlIndices(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94936)

<a id="sym-96531"></a>

## FSkelMeshDNAReader::GetRBFSolverPoseIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 169 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetRBFSolverPoseIndices(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94937)

<a id="sym-96532"></a>

## FSkelMeshDNAReader::GetRBFSolverRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 170 · prototype

```
UE_API TArrayView<const float> FSkelMeshDNAReader::GetRBFSolverRawControlValues(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94938)

<a id="sym-96533"></a>

## FSkelMeshDNAReader::GetRBFSolverType

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 171 · prototype

```
UE_API ERBFSolverType FSkelMeshDNAReader::GetRBFSolverType(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94939)

<a id="sym-96534"></a>

## FSkelMeshDNAReader::GetRBFSolverRadius

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 172 · prototype

```
UE_API float FSkelMeshDNAReader::GetRBFSolverRadius(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94940)

<a id="sym-96535"></a>

## FSkelMeshDNAReader::GetRBFSolverAutomaticRadius

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 173 · prototype

```
UE_API EAutomaticRadius FSkelMeshDNAReader::GetRBFSolverAutomaticRadius(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94941)

<a id="sym-96536"></a>

## FSkelMeshDNAReader::GetRBFSolverWeightThreshold

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 174 · prototype

```
UE_API float FSkelMeshDNAReader::GetRBFSolverWeightThreshold(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94942)

<a id="sym-96537"></a>

## FSkelMeshDNAReader::GetRBFSolverDistanceMethod

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 175 · prototype

```
UE_API ERBFDistanceMethod FSkelMeshDNAReader::GetRBFSolverDistanceMethod(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94943)

<a id="sym-96538"></a>

## FSkelMeshDNAReader::GetRBFSolverNormalizeMethod

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 176 · prototype

```
UE_API ERBFNormalizeMethod FSkelMeshDNAReader::GetRBFSolverNormalizeMethod(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94944)

<a id="sym-96539"></a>

## FSkelMeshDNAReader::GetRBFSolverFunctionType

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 177 · prototype

```
UE_API ERBFFunctionType FSkelMeshDNAReader::GetRBFSolverFunctionType(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94945)

<a id="sym-96540"></a>

## FSkelMeshDNAReader::GetRBFSolverTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 178 · prototype

```
UE_API ETwistAxis FSkelMeshDNAReader::GetRBFSolverTwistAxis(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94946)

<a id="sym-96541"></a>

## FSkelMeshDNAReader::GetTwistCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 180 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetTwistCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94947)

Комментарий исходника

```
TwistSwingBehavior
```

<a id="sym-96542"></a>

## FSkelMeshDNAReader::GetTwistSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 181 · prototype

```
UE_API ETwistAxis FSkelMeshDNAReader::GetTwistSetupTwistAxis(uint16 TwistIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94948)

<a id="sym-96543"></a>

## FSkelMeshDNAReader::GetTwistInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 182 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetTwistInputControlIndices(uint16 TwistIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94949)

<a id="sym-96544"></a>

## FSkelMeshDNAReader::GetTwistOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 183 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetTwistOutputJointIndices(uint16 TwistIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94950)

<a id="sym-96545"></a>

## FSkelMeshDNAReader::GetTwistBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 184 · prototype

```
UE_API TArrayView<const float> FSkelMeshDNAReader::GetTwistBlendWeights(uint16 TwistIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94951)

<a id="sym-96546"></a>

## FSkelMeshDNAReader::GetSwingCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 185 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetSwingCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94952)

<a id="sym-96547"></a>

## FSkelMeshDNAReader::GetSwingSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 186 · prototype

```
UE_API ETwistAxis FSkelMeshDNAReader::GetSwingSetupTwistAxis(uint16 SwingIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94953)

<a id="sym-96548"></a>

## FSkelMeshDNAReader::GetSwingInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 187 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetSwingInputControlIndices(uint16 SwingIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94954)

<a id="sym-96549"></a>

## FSkelMeshDNAReader::GetSwingOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 188 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetSwingOutputJointIndices(uint16 SwingIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94955)

<a id="sym-96550"></a>

## FSkelMeshDNAReader::GetSwingBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 189 · prototype

```
UE_API TArrayView<const float> FSkelMeshDNAReader::GetSwingBlendWeights(uint16 SwingIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94956)

<a id="sym-96551"></a>

## FSkelMeshDNAReader::GetMLTypeCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 191 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetMLTypeCount() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94957)

Комментарий исходника

```
MachineLearnedBehaviorExtReader
```

<a id="sym-96552"></a>

## FSkelMeshDNAReader::GetMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 192 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetMLOperationSetCount(uint16 MLTypeIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94958)

<a id="sym-96553"></a>

## FSkelMeshDNAReader::GetMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 193 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetMLOperationCount(uint16 MLTypeIndex,uint16 MLOperationSetIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94959)

<a id="sym-96554"></a>

## FSkelMeshDNAReader::GetMLOperationType

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 194 · prototype

```
UE_API EMachineLearnedBehaviorOperationType FSkelMeshDNAReader::GetMLOperationType(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94960)

<a id="sym-96555"></a>

## FSkelMeshDNAReader::GetMLOperationParameters

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 195 · prototype

```
UE_API TArrayView<const uint32> FSkelMeshDNAReader::GetMLOperationParameters(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94961)

<a id="sym-96556"></a>

## FSkelMeshDNAReader::GetMLOperationDependencyOperationSetIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 196 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetMLOperationDependencyOperationSetIndices(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94962)

<a id="sym-96557"></a>

## FSkelMeshDNAReader::GetMLOperationDependencyOperationIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 197 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetMLOperationDependencyOperationIndices(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94963)

<a id="sym-96558"></a>

## FSkelMeshDNAReader::GetMLOperationIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 198 · prototype

```
UE_API uint16 FSkelMeshDNAReader::GetMLOperationIndexListCount(uint16 MLTypeIndex,uint16 MLOperationSetIndex) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94964)

<a id="sym-96559"></a>

## FSkelMeshDNAReader::GetMLOperationIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 199 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetMLOperationIndicesForLOD(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 LOD) const
```

[Разбор связанной реализации](symbols-0095.md#sym-94965)

<a id="sym-96560"></a>

## FSkelMeshDNAReader::GetMLJointsInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 200 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetMLJointsInputIndices() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94966)

<a id="sym-96561"></a>

## FSkelMeshDNAReader::GetMLJointsOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 201 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetMLJointsOutputIndices() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94967)

<a id="sym-96562"></a>

## FSkelMeshDNAReader::GetMLJointsParameterKeys

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 202 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetMLJointsParameterKeys() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94968)

<a id="sym-96563"></a>

## FSkelMeshDNAReader::GetMLJointsParameterValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 203 · prototype

```
UE_API TArrayView<const uint16> FSkelMeshDNAReader::GetMLJointsParameterValues() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94969)

<a id="sym-96564"></a>

## FSkelMeshDNAReader::Unload

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 205 · prototype

```
UE_API void FSkelMeshDNAReader::Unload(EDNADataLayer)
```

[Разбор связанной реализации](symbols-0095.md#sym-94970)

<a id="sym-96565"></a>

## FSkelMeshDNAReader::GetConfig

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 207 · prototype

```
UE_API const FDNAConfig & FSkelMeshDNAReader::GetConfig() const
```

[Разбор связанной реализации](symbols-0095.md#sym-94971)

<a id="sym-96566"></a>

## FSkelMeshDNAReader::Unwrap

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAReader.h, строка 210 · function

```
UE_API dna::Reader * FSkelMeshDNAReader::Unwrap() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 210–210

```
210 Возвращает nullptr
```

<a id="sym-96567"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAUtils.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDNAUtils,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-96568"></a>

## USkelMeshDNAUtils::CreateMapForUpdatingNeutralMesh

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAUtils.h, строка 38 · prototype

```
UE_API FDNAToSkelMeshMap * USkelMeshDNAUtils::CreateMapForUpdatingNeutralMesh(IDNAReader * InDNAReader,USkeletalMesh * InSkelMesh)
```

[Разбор связанной реализации](symbols-0095.md#sym-94975)

Комментарий исходника

```
Prepare context object that will allow mapping of DNA structures to SkelMesh ones for updating *
```

<a id="sym-96569"></a>

## USkelMeshDNAUtils::CreateMapForUpdatingNeutralMesh

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAUtils.h, строка 40 · prototype

```
UE_API FDNAToSkelMeshMap * USkelMeshDNAUtils::CreateMapForUpdatingNeutralMesh(USkeletalMesh * InSkelMesh)
```

[Разбор связанной реализации](symbols-0095.md#sym-94976)

Комментарий исходника

```
Prepare context object that will allow mapping of DNA structures extracted from DNAAsset to SkelMesh ones for updating *
```

<a id="sym-96570"></a>

## USkelMeshDNAUtils::UpdateJoints

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAUtils.h, строка 44 · prototype

```
UE_API void USkelMeshDNAUtils::UpdateJoints(USkeletalMesh * InSkelMesh,IDNAReader * InDNAReader,FDNAToSkelMeshMap * InDNAToSkelMeshMap)
```

[Разбор связанной реализации](symbols-0095.md#sym-94977)

Комментарий исходника

```
Updates the positions, orientation and scale in the joint hierarchy using the data from DNA file *
```

<a id="sym-96571"></a>

## USkelMeshDNAUtils::UpdateBaseMesh

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAUtils.h, строка 48 · prototype

```
UE_API void USkelMeshDNAUtils::UpdateBaseMesh(USkeletalMesh * InSkelMesh,IDNAReader * InDNAReader,FDNAToSkelMeshMap * InDNAToSkelMeshMap,ELodUpdateOption InUpdateOption=ELodUpdateOption::LOD0Only)
```

[Разбор связанной реализации](symbols-0095.md#sym-94979)

Комментарий исходника

```
Updates the base mesh vertex positions for all mesh sections of all LODs, using the data from DNA file
NOTE: Not calling RebuildRenderData automatically, it needs to be called explicitly after the first update
      As the topology doesn't change, for subsequent updates it can be ommited to gain performance *
```

<a id="sym-96572"></a>

## USkelMeshDNAUtils::UpdateMorphTargets

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAUtils.h, строка 50 · prototype

```
UE_API void USkelMeshDNAUtils::UpdateMorphTargets(USkeletalMesh * InSkelMesh,IDNAReader * InDNAReader,FDNAToSkelMeshMap * InDNAToSkelMeshMap,ELodUpdateOption InUpdateOption=ELodUpdateOption::LOD0Only)
```

[Разбор связанной реализации](symbols-0095.md#sym-94980)

Комментарий исходника

```
Updates the morph targets for all mesh sections of LODs, using the data from DNA file *
```

<a id="sym-96573"></a>

## USkelMeshDNAUtils::UpdateSkinWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAUtils.h, строка 52 · prototype

```
UE_API void USkelMeshDNAUtils::UpdateSkinWeights(USkeletalMesh * InSkelMesh,IDNAReader * InDNAReader,FDNAToSkelMeshMap * InDNAToSkelMeshMap,ELodUpdateOption InUpdateOption=ELodUpdateOption::LOD0Only)
```

[Разбор связанной реализации](symbols-0095.md#sym-94982)

Комментарий исходника

```
Updates the skin weights for all LODs using the data from DNA file *
```

<a id="sym-96574"></a>

## USkelMeshDNAUtils::RebuildRenderData

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAUtils.h, строка 54 · prototype

```
UE_API void USkelMeshDNAUtils::RebuildRenderData(USkeletalMesh * InSkelMesh)
```

[Разбор связанной реализации](symbols-0095.md#sym-94983)

Комментарий исходника

```
Rechunks the mesh after the update *
```

<a id="sym-96575"></a>

## USkelMeshDNAUtils::RebuildRenderData_VertexPosition

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAUtils.h, строка 56 · prototype

```
UE_API void USkelMeshDNAUtils::RebuildRenderData_VertexPosition(USkeletalMesh * InSkelMesh,bool InRebuildTangents=false)
```

[Разбор связанной реализации](symbols-0095.md#sym-94984)

Комментарий исходника

```
Re-initialize vertex positions for rendering after the update, and optionally tangents *
```

<a id="sym-96576"></a>

## USkelMeshDNAUtils::UpdateJointBehavior

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAUtils.h, строка 59 · prototype

```
UE_API void USkelMeshDNAUtils::UpdateJointBehavior(USkeletalMeshComponent * InSkelMeshComponent)
```

[Разбор связанной реализации](symbols-0095.md#sym-94986)

Комментарий исходника

```
NOTE: DNAAsset->SetBehaviorReader needs to be called before this
```

<a id="sym-96577"></a>

## USkelMeshDNAUtils::GetMeshDNA

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAUtils.h, строка 63 · prototype

```
UE_API UDNAAsset * USkelMeshDNAUtils::GetMeshDNA(USkeletalMesh * InSkelMesh)
```

[Разбор связанной реализации](symbols-0095.md#sym-94987)

Комментарий исходника

```
UE_DEPRECATED(5.8, "Use GetMeshDNAAsset instead which returns the new UDNA asset type")
```

<a id="sym-96578"></a>

## USkelMeshDNAUtils::GetMeshDNAAsset

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAUtils.h, строка 66 · prototype

```
UE_API UDNA * USkelMeshDNAUtils::GetMeshDNAAsset(USkeletalMesh * InSkelMesh)
```

[Разбор связанной реализации](symbols-0095.md#sym-94988)

Комментарий исходника

```
Gets the DNA asset embedded in the mesh
```

<a id="sym-96579"></a>

## USkelMeshDNAUtils::GetDNAReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAUtils.h, строка 69 · prototype

```
UE_API TSharedPtr<IDNAReader> USkelMeshDNAUtils::GetDNAReader(USkeletalMesh * InSkelMesh)
```

[Разбор связанной реализации](symbols-0095.md#sym-94989)

Комментарий исходника

```
Gets DNA Reader either from old version of UDNAAsset or new UDNA, because the reader is widely used so having that in function can be useful
```

<a id="sym-96580"></a>

## USkelMeshDNAUtils::SetDNAReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAUtils.h, строка 76 · prototype

```
UE_API void USkelMeshDNAUtils::SetDNAReader(USkeletalMesh * InSkelMesh,TSharedPtr<IDNAReader> InDNAReader,EDNACopyPolicy CopyPolicy=EDNACopyPolicy::Copy,ERigLogicInitPolicy InitPolicy=ERigLogicInitPolicy::Initialize)
```

[Разбор связанной реализации](symbols-0095.md#sym-94990)

Комментарий исходника

```
Sets DNA Reader either from old version of UDNAAsset or new UDNA, because the reader is widely used so having that in function can be useful.

 Pass ERigLogicInitPolicy::Defer when this call is immediately followed by another
 operation that rebuilds the runtime context (e.g. RestoreLegacyUEMHCCompatibility).
```

<a id="sym-96581"></a>

## USkelMeshDNAUtils::ConvertDNAVertexToUE4CoordSystem

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAUtils.h, строка 82 · function

```
FVector USkelMeshDNAUtils::ConvertDNAVertexToUE4CoordSystem(FVector InVertexPositionInDNA)
```

AST · строки 82–85

```
84 Возвращает FVector{ -InVertexPositionInDNA.X, InVertexPositionInDNA.Y, -InVertexPositionInDNA.Z }
```

<a id="sym-96582"></a>

## USkelMeshDNAUtils::ConvertUE4CoordSystemToDNAVertex

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAUtils.h, строка 88 · function

```
FVector USkelMeshDNAUtils::ConvertUE4CoordSystemToDNAVertex(FVector InVertexPositionInUE4)
```

AST · строки 88–91

```
90 Возвращает FVector{ -InVertexPositionInUE4.X, InVertexPositionInUE4.Y, -InVertexPositionInUE4.Z }
```

<a id="sym-96583"></a>

## USkelMeshDNAUtils::GetLODRange

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/SkelMeshDNAUtils.h, строка 95 · function

```
void USkelMeshDNAUtils::GetLODRange(ELodUpdateOption InUpdateOption,const int32 & InLODNum,int32 & OutLODStart,int32 & OutLODRangeSize)
```

AST · строки 95–111

```
97 Записывает в OutLODStart значение 0
98 Записывает в OutLODRangeSize значение InLODNum
99 Если (InUpdateOption == ELodUpdateOption::LOD1AndHigher)
101   Записывает в OutLODStart значение 1
103 Иначе
103   Если (InUpdateOption == ELodUpdateOption::LOD0Only && OutLODRangeSize > 0)
105     Записывает в OutLODRangeSize значение 1
107   Иначе
107     Если (InUpdateOption == ELodUpdateOption::LOD0AndLOD1Only && OutLODRangeSize > 1)
109       Записывает в OutLODRangeSize значение 2
```

<a id="sym-96584"></a>

## USkeletalMeshBackedDynamicMeshComponent::FSkeletonChangeTracker::Init

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 26 · function

```
void USkeletalMeshBackedDynamicMeshComponent::FSkeletonChangeTracker::Init(int32 NumBones)
```

Границы Ctags · строки 26–35

```
28 Вызывает BoneIndexTracker.Reserve(NumBones)
29 Цикл — for (int32 Index = 0; Index < NumBones; Index++)
31   Вызывает BoneIndexTracker.Add(Index)
34 Записывает в ChangeCount значение 0
```

<a id="sym-96585"></a>

## USkeletalMeshBackedDynamicMeshComponent::FSkeletonChangeTracker::HandleSkeletonChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 37 · function

```
void USkeletalMeshBackedDynamicMeshComponent::FSkeletonChangeTracker::HandleSkeletonChanged(const TArray<int32> ToolBoneIndexTracker)
```

Границы Ctags · строки 37–50

```
39 Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneIndexTracker.Num(); BoneIndex++)
41   Объявляет — int32 PreviousNewBoneIndex = BoneIndexTracker[BoneIndex];
42   Если (ToolBoneIndexTracker.IsValidIndex(PreviousNewBoneIndex))
44     Объявляет — int32 NewBoneIndex = ToolBoneIndexTracker[PreviousNewBoneIndex];
45     Записывает в BoneIndexTracker[BoneIndex] значение NewBoneIndex
49 Операция — ChangeCount++
```

<a id="sym-96586"></a>

## USkeletalMeshBackedDynamicMeshComponent::FSkeletonChangeTracker::GetChangeCount

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 52 · function

```
int32 USkeletalMeshBackedDynamicMeshComponent::FSkeletonChangeTracker::GetChangeCount() const
```

Границы Ctags · строки 52–55

```
54 Возвращает ChangeCount
```

<a id="sym-96587"></a>

## USkeletalMeshBackedDynamicMeshComponent::FSkeletonChangeTracker::GetBoneIndexTracker

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 57 · function

```
const TArray<int32> & USkeletalMeshBackedDynamicMeshComponent::FSkeletonChangeTracker::GetBoneIndexTracker() const
```

Границы Ctags · строки 57–60

```
59 Возвращает BoneIndexTracker
```

<a id="sym-96588"></a>

## USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::Init

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 62 · function

```
void USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::Init(const TArray<FName> ExistingMorphTargets)
```

Границы Ctags · строки 62–71

```
64 Вызывает OriginalNameToCurrentName.Reset()
65 Вызывает CurrentNameToOriginalName.Reset()
66 Перебор — for (const FName& MorphTarget : ExistingMorphTargets)
68   Вызывает OriginalNameToCurrentName.Emplace(MorphTarget, MorphTarget)
69   Вызывает CurrentNameToOriginalName.Emplace(MorphTarget, MorphTarget)
```

<a id="sym-96589"></a>

## USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::HandleRenameMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 73 · function

```
void USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::HandleRenameMorphTarget(FName CurrentName,FName NewName)
```

Границы Ctags · строки 73–90

```
75 Объявляет — FName OriginalName = CurrentNameToOriginalName[CurrentName];
77 Если (OriginalName != NAME_None)
79   Записывает в OriginalNameToCurrentName[OriginalName] значение NewName
82 Вызывает CurrentNameToOriginalName.Remove(CurrentName)
83 Вызывает CurrentNameToOriginalName.Emplace(NewName, OriginalName)
85 Если (EditedMorphTargets.Contains(CurrentName))
87   Вызывает EditedMorphTargets.Remove(CurrentName)
88   Вызывает EditedMorphTargets.Add(NewName)
```

<a id="sym-96590"></a>

## USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::HandleRemoveMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 92 · function

```
void USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::HandleRemoveMorphTarget(FName Name)
```

Границы Ctags · строки 92–103

```
94 Объявляет — FName OriginalName = CurrentNameToOriginalName[Name];
95 Если (OriginalName != NAME_None)
97   Записывает в OriginalNameToCurrentName[OriginalName] значение NAME_None
100 Вызывает CurrentNameToOriginalName.Remove(Name)
102 Вызывает EditedMorphTargets.Remove(Name)
```

<a id="sym-96591"></a>

## USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::HandleAddMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 105 · function

```
void USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::HandleAddMorphTarget(FName Name)
```

Передаёт управление CurrentNameToOriginalName.Emplace с аргументами Name, NAME_None. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 105–108

```
107 Вызывает CurrentNameToOriginalName.Emplace(Name, NAME_None)
```

<a id="sym-96592"></a>

## USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::HandleEditMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 110 · function

```
void USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::HandleEditMorphTarget(FName Name)
```

Передаёт управление EditedMorphTargets.Add с аргументами Name. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 110–113

```
112 Вызывает EditedMorphTargets.Add(Name)
```

<a id="sym-96593"></a>

## USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetCurrentMorphTargetName

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 115 · function

```
FName USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetCurrentMorphTargetName(FName OriginalName) const
```

Границы Ctags · строки 115–123

```
117 Если (const FName* CurrentName = OriginalNameToCurrentName.Find(OriginalName))
119   Возвращает *CurrentName
122 Возвращает NAME_None
```

<a id="sym-96594"></a>

## USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetOriginalMorphTargetName

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 125 · function

```
FName USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetOriginalMorphTargetName(FName CurrentName) const
```

Границы Ctags · строки 125–133

```
127 Если (const FName* OriginalName = CurrentNameToOriginalName.Find(CurrentName))
129   Возвращает *OriginalName
132 Возвращает NAME_None
```

<a id="sym-96595"></a>

## USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetEditedMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 135 · function

```
const TSet<FName> & USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetEditedMorphTargets() const
```

Границы Ctags · строки 135–138

```
137 Возвращает EditedMorphTargets
```

<a id="sym-96596"></a>

## USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetCurvesToRename

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 140 · function

```
TArray<USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::FNameInfo> USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetCurvesToRename() const
```

Границы Ctags · строки 140–155

```
142 Объявляет — TArray<FNameInfo> Renamed;
143 Перебор — for (const TPair<FName, FName>& OriginalToCurrent : OriginalNameToCurrentName)
145   Если (OriginalToCurrent.Value != OriginalToCurrent.Key && OriginalToCurrent.Value != NAME_None)
147     Объявляет — FNameInfo Info;
148     Записывает в Info.OldName значение OriginalToCurrent.Key
149     Записывает в Info.NewName значение OriginalToCurrent.Value
150     Вызывает Renamed.Add(Info)
154 Возвращает Renamed
```

<a id="sym-96597"></a>

## USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetCurvesToRemove

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 157 · function

```
TArray<FName> USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetCurvesToRemove() const
```

Границы Ctags · строки 157–169

```
159 Объявляет — TArray<FName> Removed;
160 Перебор — for (const TPair<FName, FName>& OriginalToCurrent : OriginalNameToCurrentName)
162   Если (OriginalToCurrent.Value == NAME_None)
164     Вызывает Removed.Add(OriginalToCurrent.Key)
168 Возвращает Removed
```

<a id="sym-96598"></a>

## USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetCurvesToAdd

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 171 · function

```
TArray<FName> USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetCurvesToAdd() const
```

Границы Ctags · строки 171–183

```
173 Объявляет — TArray<FName> Added;
174 Перебор — for (const TPair<FName, FName>& CurrentToOriginal : CurrentNameToOriginalName)
176   Если (CurrentToOriginal.Value == NAME_None)
178     Вызывает Added.Add(CurrentToOriginal.Key)
182 Возвращает Added
```

<a id="sym-96599"></a>

## USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetCurrentMorphTargetNames

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 185 · function

```
TArray<FName> USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetCurrentMorphTargetNames() const
```

Границы Ctags · строки 185–190

```
187 Объявляет — TArray<FName> CurrentMorphTargetNames;
188 Вызывает CurrentNameToOriginalName.GenerateKeyArray(CurrentMorphTargetNames)
189 Возвращает CurrentMorphTargetNames
```

<a id="sym-96600"></a>

## USkeletalMeshBackedDynamicMeshComponent::Init

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 192 · function

```
EMeshLODIdentifier USkeletalMeshBackedDynamicMeshComponent::Init(USkeletalMesh * InSkeletalMesh,EMeshLODIdentifier InLOD)
```

AST · строки 192–232

```
194 Записывает в WeakSkeletalMesh значение InSkeletalMesh
195 Записывает в LOD значение GetValidEditingLOD(InLOD)
196 Записывает в LODIndex значение static_cast<int32>(InLOD)
199 Объявляет — FMeshDescription* MeshDescription = InSkeletalMesh->GetMeshDescription(LODIndex);
200 Объявляет — FDynamicMesh3 LODMesh;
201 Объявляет — FMeshDescriptionToDynamicMesh Converter;
204 Записывает в Converter.bTransformVertexColorsLinearToSRGB значение false
205 Объявляет — constexpr bool bWantTangents = true;
206 Записывает в Converter.bVIDsFromNonManifoldMeshDescriptionAttr значение true
207 Вызывает Converter.Convert(MeshDescription, LODMesh, bWantTangents)
209 Вызывает SetMesh(MoveTemp(LODMesh))
212 Вызывает ResetTrackersDirect()
218 Если (GEditor && GEditor->Trans)
220   Если (UTransBuffer* TransBuffer = Cast<UTransBuffer>(GEditor->Trans))
223     Если (ensure(!TransBuffer->OnTransactionStateChanged().IsBoundToObject(this)))
225       Записывает в TransactionStateChangedHandle значение TransBuffer->OnTransactionStateChanged().AddUObject( this, &USkeletalMeshBackedDynamicMeshComponent::OnTransactionStateChanged)
231 Возвращает static_cast<EMeshLODIdentifier>(LODIndex)
```

<a id="sym-96601"></a>

## USkeletalMeshBackedDynamicMeshComponent::GetLOD

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 234 · function

```
EMeshLODIdentifier USkeletalMeshBackedDynamicMeshComponent::GetLOD() const
```

AST · строки 234–237

```
236 Возвращает LOD
```

<a id="sym-96602"></a>

## USkeletalMeshBackedDynamicMeshComponent::CommitToSkeletalMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 239 · function

```
bool USkeletalMeshBackedDynamicMeshComponent::CommitToSkeletalMesh()
```

AST · строки 239–356

```
241 Если (GetChangeCount() == 0)
243   Возвращает false
247 Если (bExpectAssetChange)
249   Возвращает false
252 Записывает в bExpectAssetChange значение true
254 Объявляет — USkeletalMesh* SkeletalMesh = WeakSkeletalMesh.Get();
257 Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(SkeletalMesh);
259 Объявляет — TArray<FName> OldEngineGeneratedMorphTargets;
260 Вызывает USkeletalMeshEditorSubsystem::GetMorphTargetsGeneratedByEngine(SkeletalMesh, OldEngineGeneratedMorphTargets)
262 Если (GetSkeletonChangeTracker().GetChangeCount() != 0)
264   Объявляет — USkeletonModifier* SkeletonModifier = NewObject<USkeletonModifier>();
265   Вызывает SkeletonModifier->SetSkeletalMesh(SkeletalMesh)
267   Вызывает SkeletonModifier->ExternalUpdate(GetRefSkeleton(), GetSkeletonChangeTracker().GetBoneIndexTracker())
268   Вызывает SkeletonModifier->CommitSkeletonToSkeletalMesh()
271 Объявляет — USkeletalMeshToolTargetFactory* LocalFactory = NewObject<USkeletalMeshToolTargetFactory>();
272 Вызывает LocalFactory->SetActiveEditingLOD(GetLOD())
273 Объявляет — USkeletalMeshToolTarget* LocalTarget = CastChecked<USkeletalMeshToolTarget>(LocalFactory->BuildTarget(SkeletalMesh, {}));
275 Вызывает LocalTarget->CommitDynamicMesh(*GetMesh())
280 Объявляет — TArray<FString> NewEngineGeneratedMorphTargets;
282 Перебор — for (const FName& OldEngineGeneratedMorphTarget : OldEngineGeneratedMorphTargets)
284   Объявляет — FName CurrentName = GetMorphTargetChangeTracker().GetCurrentMorphTargetName(OldEngineGeneratedMorphTarget);
285   Если (CurrentName != NAME_None)
287     Вызывает NewEngineGeneratedMorphTargets.AddUnique(CurrentName.ToString())
288     Вызывает USkeletalMeshEditorSubsystem::SetMorphTargetsToGeneratedByEngine(SkeletalMesh, {CurrentName.ToString()})
292 Перебор — for (const FName& EditedMorphTarget : GetMorphTargetChangeTracker().GetEditedMorphTargets())
294   Вызывает NewEngineGeneratedMorphTargets.AddUnique(EditedMorphTarget.ToString())
297 Вызывает USkeletalMeshEditorSubsystem::SetMorphTargetsToGeneratedByEngine(SkeletalMesh, NewEngineGeneratedMorphTargets)
303 Объявляет — UAnimCurveMetaData* AnimCurveMetaData = SkeletalMesh->GetAssetUserData<UAnimCurveMetaData>();
304 Если (AnimCurveMetaData == nullptr)
306   Записывает в AnimCurveMetaData значение NewObject<UAnimCurveMetaData>(SkeletalMesh, NAME_None, RF_Transactional)
307   Вызывает SkeletalMesh->AddAssetUserData(AnimCurveMetaData)
310 Перебор — for (const FMorphTargetChangeTracker::FNameInfo& NameInfo : GetMorphTargetChangeTracker().GetCurvesToRename())
313   Если (FCurveMetaData* CurveMetaData = AnimCurveMetaData->GetCurveMetaData(NameInfo.OldName))
315     Если (CurveMetaData->Type.bMorphtarget)
317       Вызывает AnimCurveMetaData->RenameCurveMetaData(NameInfo.OldName, NameInfo.NewName)
322 Перебор — for (const FName OldCurve : GetMorphTargetChangeTracker().GetCurvesToRemove())
325   Если (FCurveMetaData* CurveMetaData = AnimCurveMetaData->GetCurveMetaData(OldCurve))
327     Если (CurveMetaData->Type.bMorphtarget)
329       Вызывает AnimCurveMetaData->RemoveCurveMetaData(OldCurve)
334 Перебор — for (const FName NewCurve : GetMorphTargetChangeTracker().GetCurvesToAdd())
336   Вызывает AnimCurveMetaData->AddCurveMetaData(NewCurve)
339   Если (FCurveMetaData* CurveMetaData = AnimCurveMetaData->GetCurveMetaData(NewCurve))
341     Вызывает AnimCurveMetaData->Modify()
342     Записывает в CurveMetaData->Type.bMorphtarget значение true
348 Объявляет — FTrackerChangeScope TrackerScope(this);
349 Вызывает TrackerScope.MarkAsCommitChange()
350 Вызывает ResetTrackersDirect()
355 Возвращает true
```

<a id="sym-96603"></a>

## USkeletalMeshBackedDynamicMeshComponent::DiscardChanges

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 358 · function

```
void USkeletalMeshBackedDynamicMeshComponent::DiscardChanges()
```

AST · строки 358–367

```
361 Объявляет — FChangeScope ChangeScope(this);
363 Объявляет — FDynamicMesh3 InitialMeshCopy = *Trackers.InitialAssetMesh;
364 Вызывает SetMesh(MoveTemp(InitialMeshCopy))
366 Вызывает ResetTrackersDirect()
```

<a id="sym-96604"></a>

## USkeletalMeshBackedDynamicMeshComponent::HandleSkeletonChange

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 370 · function

```
void USkeletalMeshBackedDynamicMeshComponent::HandleSkeletonChange(USkeletonModifier * InModifier)
```

AST · строки 370–378

```
372 Объявляет — FTrackerChangeScope ChangeScope(this);
374 Записывает в Trackers.RefSkeleton значение InModifier->GetReferenceSkeleton()
375 Вызывает Trackers.RefSkeleton.GetBoneAbsoluteTransforms(Trackers.ComponentSpaceBoneTransformsRefPose)
376 Вызывает Trackers.SkeletonChangeTracker.HandleSkeletonChanged(InModifier->GetBoneIndexTracker())
377 Вызывает MarkDirtyDirect()
```

<a id="sym-96605"></a>

## USkeletalMeshBackedDynamicMeshComponent::ForwardVisibilityChangeRequest

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 380 · function

```
void USkeletalMeshBackedDynamicMeshComponent::ForwardVisibilityChangeRequest(bool bInVisible)
```

Передаёт управление OnRequestingVisibilityChangeDelegate.Broadcast с аргументами bInVisible. Сам вызов записан как отдельная инструкция.

AST · строки 380–386

```
385 Вызывает OnRequestingVisibilityChangeDelegate.Broadcast(bInVisible)
```

<a id="sym-96606"></a>

## USkeletalMeshBackedDynamicMeshComponent::HandleGeometryUpdate

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 388 · function

```
void USkeletalMeshBackedDynamicMeshComponent::HandleGeometryUpdate(const FName EditingMorphTargetName,const FDynamicMesh3 & PosedMesh,const TArray<FMatrix> & BoneMatrices,const TMap<FName,float> & MorphTargetWeights,const UE::Geometry::FDynamicSubmesh3 * InSubmesh)
```

AST · строки 388–484

```
395 Объявляет — using namespace UE::Geometry;
396 Объявляет — using namespace SkeletalMeshToolsHelper;
398 Объявляет — FDynamicMeshMorphTargetAttribute* MorphTargetAttribute = nullptr;
399 Объявляет — float EditingMorphTargetWeight = 1.0f;
401 Вызывает ProcessMesh([&](const FDynamicMesh3& Mesh) { MorphTargetAttribute = Mesh.Attributes()->GetMorphTargetAttribute(EditingMorphTargetName); if (MorphTargetAttribute) { const float* FoundWeight = MorphTargetWeights.Find(EditingMorphTargetName); if (ensure(FoundWeight)) { EditingMorphTargetWeight = *FoundWeight; } } })
414 Если (FMath::IsNearlyZero(EditingMorphTargetWeight))
416   Завершает вызов без значения
419 Объявляет — FChangeScope ChangeScope(this);
422 Вызывает EditMesh([&](FDynamicMesh3& Mesh) { TFunction<void(FVertInfo, const FVector&)> WriteFunction; TMap<FName, float> UnposeMorphTargetWeights = MorphTargetWeights; if (MorphTargetAttribute) { WriteFunction = [&](FVertInfo VertInfo, const FVector& UnposedVertPos) { const int32 VertID = VertInfo.VertID; FVector NewDelta = UnposedVertPos - Mesh.GetVertexRef(VertID); NewDelta /= EditingMorphTargetWeight; MorphTargetAttribute->SetValue(VertID, NewDelta); }; // Exclude the morph target we are trying to extract UnposeMorphTargetWeights.Remove(EditingMorphTargetName); } else { WriteFunction = [&](FVertInfo VertInfo, const FVector& UnposedVertPos) { Mesh.SetVertex(VertInfo.VertID, UnposedVertPos); }; } // SourceMesh = base mesh always. The submesh's attribute snapshot (skin weights + every
			// morph delta) is taken at SetTriangleIsolation time and never refreshed; using it here
			// makes the unpose math diverge from DeformPreviewMesh's pose math after any edit to a // different morph target, contaminating the editing morph delta with the divergence. // When isolated, the PosedMesh lives in submesh-VID space, so we translate per-vert. TArray<int32> BaseVertArray; if (InSubmesh) { const FDynamicMesh3& Submesh = InSubmesh->GetSubmesh(); BaseVertArray.Reserve(Submesh.VertexCount()); for (int32 SubVID : Submesh.VertexIndicesItr()) { BaseVertArray.Add(InSubmesh->MapVertexToBaseMesh(SubVID)); } } auto GetPosedVertexFunc = [&PosedMesh, InSubmesh](int32 BaseVID) -> FVector { const int32 PosedVID = InSubmesh ? InSubmesh->MapVertexToSubmesh(BaseVID) : BaseVID; return PosedMesh.GetVertex(PosedVID); }; GetUnposedMesh(WriteFunction, GetPosedVertexFunc, Mesh, BoneMatrices, NAME_None, UnposeMorphTargetWeights, BaseVertArray); })
474 Если (MorphTargetAttribute)
476   Вызывает Trackers.MorphTargetChangeTracker.HandleEditMorphTarget(EditingMorphTargetName)
478 Иначе
480   Вызывает MarkBaseGeometryDirtyDirect()
483 Вызывает MarkDirtyDirect()
```

<a id="sym-96607"></a>

## USkeletalMeshBackedDynamicMeshComponent::HandleGeometryUpdate::__anone3de25880102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 402 · function

```
USkeletalMeshBackedDynamicMeshComponent::HandleGeometryUpdate::__anone3de25880102(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 402–412

```
401 Захват лямбды — [&]
403 Записывает в MorphTargetAttribute значение Mesh.Attributes()->GetMorphTargetAttribute(EditingMorphTargetName)
404 Если (MorphTargetAttribute)
406   Объявляет — const float* FoundWeight = MorphTargetWeights.Find(EditingMorphTargetName);
407   Если (ensure(FoundWeight))
409     Записывает в EditingMorphTargetWeight значение *FoundWeight
```

<a id="sym-96608"></a>

## USkeletalMeshBackedDynamicMeshComponent::HandleGeometryUpdate::__anone3de25880202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 423 · function

```
USkeletalMeshBackedDynamicMeshComponent::HandleGeometryUpdate::__anone3de25880202(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 423–471

```
422 Захват лямбды — [&]
424 Объявляет — TFunction<void(FVertInfo, const FVector&)> WriteFunction;
425 Объявляет — TMap<FName, float> UnposeMorphTargetWeights = MorphTargetWeights;
427 Если (MorphTargetAttribute)
429   Записывает в WriteFunction значение [&](FVertInfo VertInfo, const FVector& UnposedVertPos) { const int32 VertID = VertInfo.VertID; FVector NewDelta = UnposedVertPos - Mesh.GetVertexRef(VertID); NewDelta /= EditingMorphTargetWeight; MorphTargetAttribute->SetValue(VertID, NewDelta); }
438   Вызывает UnposeMorphTargetWeights.Remove(EditingMorphTargetName)
440 Иначе
442   Записывает в WriteFunction значение [&](FVertInfo VertInfo, const FVector& UnposedVertPos) { Mesh.SetVertex(VertInfo.VertID, UnposedVertPos); }
453 Объявляет — TArray<int32> BaseVertArray;
454 Если (InSubmesh)
456   Объявляет — const FDynamicMesh3& Submesh = InSubmesh->GetSubmesh();
457   Вызывает BaseVertArray.Reserve(Submesh.VertexCount())
458   Перебор — for (int32 SubVID : Submesh.VertexIndicesItr())
460     Вызывает BaseVertArray.Add(InSubmesh->MapVertexToBaseMesh(SubVID))
464 Объявляет — auto GetPosedVertexFunc = [&PosedMesh, InSubmesh](int32 BaseVID) -> FVector { const int32 PosedVID = InSubmesh ? InSubmesh->MapVertexToSubmesh(BaseVID) : BaseVID; return PosedMesh.GetVertex(PosedVID); };
470 Вызывает GetUnposedMesh(WriteFunction, GetPosedVertexFunc, Mesh, BoneMatrices, NAME_None, UnposeMorphTargetWeights, BaseVertArray)
```

<a id="sym-96609"></a>

## USkeletalMeshBackedDynamicMeshComponent::HandleGeometryUpdate::__anone3de25880202::__anone3de25880302

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 430 · function

```
USkeletalMeshBackedDynamicMeshComponent::HandleGeometryUpdate::__anone3de25880202::__anone3de25880302(FVertInfo VertInfo, const FVector& UnposedVertPos)
```

Лямбда AST · строки 430–435

```
429 Захват лямбды — [&]
431 Объявляет — const int32 VertID = VertInfo.VertID;
432 Объявляет — FVector NewDelta = UnposedVertPos - Mesh.GetVertexRef(VertID);
433 Обновляет NewDelta операцией /= с EditingMorphTargetWeight
434 Вызывает MorphTargetAttribute->SetValue(VertID, NewDelta)
```

<a id="sym-96610"></a>

## USkeletalMeshBackedDynamicMeshComponent::HandleGeometryUpdate::__anone3de25880202::__anone3de25880402

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 443 · function

```
USkeletalMeshBackedDynamicMeshComponent::HandleGeometryUpdate::__anone3de25880202::__anone3de25880402(FVertInfo VertInfo, const FVector& UnposedVertPos)
```

Лямбда AST · строки 443–445

```
442 Захват лямбды — [&]
444 Вызывает Mesh.SetVertex(VertInfo.VertID, UnposedVertPos)
```

<a id="sym-96611"></a>

## USkeletalMeshBackedDynamicMeshComponent::HandleGeometryUpdate::__anone3de25880202::__anone3de25880502

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 465 · function

```
FVector USkeletalMeshBackedDynamicMeshComponent::HandleGeometryUpdate::__anone3de25880202::__anone3de25880502(int32 BaseVID)
```

Лямбда AST · строки 465–468

```
464 Захват лямбды — [&PosedMesh, InSubmesh]
466 Объявляет — const int32 PosedVID = InSubmesh ? InSubmesh->MapVertexToSubmesh(BaseVID) : BaseVID;
467 Возвращает PosedMesh.GetVertex(PosedVID)
```

<a id="sym-96612"></a>

## USkeletalMeshBackedDynamicMeshComponent::AddMorphTargetDirect

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 486 · function

```
FName USkeletalMeshBackedDynamicMeshComponent::AddMorphTargetDirect(FDynamicMesh3 & Mesh,FName InName)
```

AST · строки 486–498

```
488 Объявляет — using namespace UE::Geometry;
489 Объявляет — const FName ActualName = GetAvailableMorphTargetName(InName);
491 Объявляет — FDynamicMeshMorphTargetAttribute* MorphTargetAttribute = new FDynamicMeshMorphTargetAttribute(&Mesh);
492 Вызывает MorphTargetAttribute->SetName(ActualName)
493 Вызывает Mesh.Attributes()->AttachMorphTargetAttribute(ActualName, MorphTargetAttribute)
495 Вызывает Trackers.MorphTargetChangeTracker.HandleAddMorphTarget(ActualName)
497 Возвращает ActualName
```

<a id="sym-96613"></a>

## USkeletalMeshBackedDynamicMeshComponent::AddMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 500 · function

```
FName USkeletalMeshBackedDynamicMeshComponent::AddMorphTarget(FName InName)
```

AST · строки 500–507

```
502 Объявляет — FChangeScope ChangeScope(this);
503 Объявляет — FName Result = NAME_None;
504 Вызывает EditMesh([&](FDynamicMesh3& Mesh) { Result = AddMorphTargetDirect(Mesh, InName); })
505 Вызывает MarkDirtyDirect()
506 Возвращает Result
```

<a id="sym-96614"></a>

## USkeletalMeshBackedDynamicMeshComponent::AddMorphTarget::__anone3de25880602

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 504 · function

```
USkeletalMeshBackedDynamicMeshComponent::AddMorphTarget::__anone3de25880602(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 504–504

```
504 Захват лямбды — [&]
504 Записывает в Result значение AddMorphTargetDirect(Mesh, InName)
```

<a id="sym-96615"></a>

## USkeletalMeshBackedDynamicMeshComponent::AddMorphTargetsIfMissing

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 509 · function

```
TArray<FName> USkeletalMeshBackedDynamicMeshComponent::AddMorphTargetsIfMissing(const TArray<FName> & Names)
```

AST · строки 509–541

```
511 Объявляет — const TArray<FName>& Existing = GetMorphTargetChangeTracker().GetCurrentMorphTargetNames();
513 Объявляет — TArray<FName> ToCreate;
514 Вызывает ToCreate.Reserve(Names.Num())
515 Перебор — for (const FName& Name : Names)
517   Если (!Name.IsNone() && !Existing.Contains(Name) && !ToCreate.Contains(Name))
519     Вызывает ToCreate.Add(Name)
522 Если (ToCreate.IsEmpty())
524   Возвращает {}
527 Объявляет — TArray<FName> Created;
528 Вызывает Created.Reserve(ToCreate.Num())
530 Объявляет — FChangeScope ChangeScope(this);
531 Вызывает EditMesh([&](FDynamicMesh3& Mesh) { for (const FName& Name : ToCreate) { Created.Add(AddMorphTargetDirect(Mesh, Name)); } })
538 Вызывает MarkDirtyDirect()
540 Возвращает Created
```

<a id="sym-96616"></a>

## USkeletalMeshBackedDynamicMeshComponent::AddMorphTargetsIfMissing::__anone3de25880702

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 532 · function

```
USkeletalMeshBackedDynamicMeshComponent::AddMorphTargetsIfMissing::__anone3de25880702(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 532–537

```
531 Захват лямбды — [&]
533 Перебор — for (const FName& Name : ToCreate)
535   Вызывает Created.Add(AddMorphTargetDirect(Mesh, Name))
```

<a id="sym-96617"></a>

## USkeletalMeshBackedDynamicMeshComponent::RenameMorphTargetDirect

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 543 · function

```
FName USkeletalMeshBackedDynamicMeshComponent::RenameMorphTargetDirect(FDynamicMesh3 & Mesh,FName InOldName,FName InNewName)
```

AST · строки 543–569

```
545 Объявляет — using namespace UE::Geometry;
546 Если (InOldName == InNewName)
548   Возвращает InNewName
550 Если (!GetMorphTargetChangeTracker().GetCurrentMorphTargetNames().Contains(InOldName))
552   Возвращает NAME_None
555 Объявляет — const FName ActualNewName = GetAvailableMorphTargetName(InNewName, InOldName);
557 Объявляет — FDynamicMeshMorphTargetAttribute* OldMorphTargetAttribute = Mesh.Attributes()->GetMorphTargetAttribute(InOldName);
559 Объявляет — FDynamicMeshMorphTargetAttribute* NewMorphTargetAttribute = new FDynamicMeshMorphTargetAttribute(&Mesh);
560 Вызывает NewMorphTargetAttribute->SetName(ActualNewName)
561 Записывает в *NewMorphTargetAttribute значение MoveTemp(*OldMorphTargetAttribute)
563 Вызывает Mesh.Attributes()->AttachMorphTargetAttribute(ActualNewName, NewMorphTargetAttribute)
564 Вызывает Mesh.Attributes()->RemoveMorphTargetAttribute(InOldName)
566 Вызывает Trackers.MorphTargetChangeTracker.HandleRenameMorphTarget(InOldName, ActualNewName)
568 Возвращает ActualNewName
```

<a id="sym-96618"></a>

## USkeletalMeshBackedDynamicMeshComponent::RenameMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 571 · function

```
FName USkeletalMeshBackedDynamicMeshComponent::RenameMorphTarget(FName InOldName,FName InNewName)
```

AST · строки 571–578

```
573 Объявляет — FChangeScope ChangeScope(this);
574 Объявляет — FName Result = NAME_None;
575 Вызывает EditMesh([&](FDynamicMesh3& Mesh) { Result = RenameMorphTargetDirect(Mesh, InOldName, InNewName); })
576 Вызывает MarkDirtyDirect()
577 Возвращает Result
```

<a id="sym-96619"></a>

## USkeletalMeshBackedDynamicMeshComponent::RenameMorphTarget::__anone3de25880802

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 575 · function

```
USkeletalMeshBackedDynamicMeshComponent::RenameMorphTarget::__anone3de25880802(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 575–575

```
575 Захват лямбды — [&]
575 Записывает в Result значение RenameMorphTargetDirect(Mesh, InOldName, InNewName)
```

<a id="sym-96620"></a>

## USkeletalMeshBackedDynamicMeshComponent::RemoveMorphTargetsDirect

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 580 · function

```
void USkeletalMeshBackedDynamicMeshComponent::RemoveMorphTargetsDirect(FDynamicMesh3 & Mesh,const TArray<FName> & InNames)
```

AST · строки 580–607

```
582 Объявляет — using namespace UE::Geometry;
584 Объявляет — TArray<FName> MorphsToRemove;
585 Перебор — for (const FName& Name : InNames)
587   Если (GetMorphTargetChangeTracker().GetCurrentMorphTargetNames().Contains(Name))
589     Вызывает MorphsToRemove.Add(Name)
593 Если (MorphsToRemove.IsEmpty())
595   Завершает вызов без значения
598 Перебор — for (const FName& Name : MorphsToRemove)
600   Вызывает Mesh.Attributes()->RemoveMorphTargetAttribute(Name)
603 Перебор — for (const FName& Name : MorphsToRemove)
605   Вызывает Trackers.MorphTargetChangeTracker.HandleRemoveMorphTarget(Name)
```

<a id="sym-96621"></a>

## USkeletalMeshBackedDynamicMeshComponent::RemoveMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 609 · function

```
void USkeletalMeshBackedDynamicMeshComponent::RemoveMorphTargets(const TArray<FName> & InNames)
```

AST · строки 609–614

```
611 Объявляет — FChangeScope ChangeScope(this);
612 Вызывает EditMesh([&](FDynamicMesh3& Mesh) { RemoveMorphTargetsDirect(Mesh, InNames); })
613 Вызывает MarkDirtyDirect()
```

<a id="sym-96622"></a>

## USkeletalMeshBackedDynamicMeshComponent::RemoveMorphTargets::__anone3de25880902

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 612 · function

```
USkeletalMeshBackedDynamicMeshComponent::RemoveMorphTargets::__anone3de25880902(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 612–612

```
612 Захват лямбды — [&]
612 Вызывает RemoveMorphTargetsDirect(Mesh, InNames)
```

<a id="sym-96623"></a>

## USkeletalMeshBackedDynamicMeshComponent::DuplicateMorphTargetsDirect

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 616 · function

```
TArray<FName> USkeletalMeshBackedDynamicMeshComponent::DuplicateMorphTargetsDirect(FDynamicMesh3 & Mesh,const TArray<FName> & InNames)
```

AST · строки 616–654

```
618 Объявляет — using namespace UE::Geometry;
620 Объявляет — TArray<FName> MorphsToDuplicate;
621 Перебор — for (const FName& Name : InNames)
623   Если (GetMorphTargetChangeTracker().GetCurrentMorphTargetNames().Contains(Name))
625     Вызывает MorphsToDuplicate.Add(Name)
629 Если (MorphsToDuplicate.IsEmpty())
631   Возвращает {}
634 Объявляет — TArray<FName> NewMorphs;
635 Вызывает NewMorphs.Reserve(MorphsToDuplicate.Num())
636 Перебор — for (const FName& Name : MorphsToDuplicate)
638   Объявляет — const FName DuplicateName = GetAvailableMorphTargetName(Name);
639   Вызывает NewMorphs.Add(DuplicateName)
641   Объявляет — FDynamicMeshMorphTargetAttribute* SourceMorphTargetAttribute = Mesh.Attributes()->GetMorphTargetAttribute(Name);
643   Объявляет — FDynamicMeshMorphTargetAttribute* DuplicatedMorphTargetAttribute = new FDynamicMeshMorphTargetAttribute(&Mesh);
644   Вызывает DuplicatedMorphTargetAttribute->Copy(*SourceMorphTargetAttribute)
645   Вызывает DuplicatedMorphTargetAttribute->SetName(DuplicateName)
647   Вызывает Mesh.Attributes()->AttachMorphTargetAttribute(DuplicateName, DuplicatedMorphTargetAttribute)
649   Вызывает Trackers.MorphTargetChangeTracker.HandleAddMorphTarget(DuplicateName)
650   Вызывает Trackers.MorphTargetChangeTracker.HandleEditMorphTarget(DuplicateName)
653 Возвращает NewMorphs
```

<a id="sym-96624"></a>

## USkeletalMeshBackedDynamicMeshComponent::DuplicateMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 656 · function

```
TArray<FName> USkeletalMeshBackedDynamicMeshComponent::DuplicateMorphTargets(const TArray<FName> & InNames)
```

AST · строки 656–663

```
658 Объявляет — FChangeScope ChangeScope(this);
659 Объявляет — TArray<FName> NewMorphs;
660 Вызывает EditMesh([&](FDynamicMesh3& Mesh) { NewMorphs = DuplicateMorphTargetsDirect(Mesh, InNames); })
661 Вызывает MarkDirtyDirect()
662 Возвращает NewMorphs
```

<a id="sym-96625"></a>

## USkeletalMeshBackedDynamicMeshComponent::DuplicateMorphTargets::__anone3de25880a02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 660 · function

```
USkeletalMeshBackedDynamicMeshComponent::DuplicateMorphTargets::__anone3de25880a02(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 660–660

```
660 Захват лямбды — [&]
660 Записывает в NewMorphs значение DuplicateMorphTargetsDirect(Mesh, InNames)
```

<a id="sym-96626"></a>

## USkeletalMeshBackedDynamicMeshComponent::MirrorMorphTargetsDirect

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 665 · function

```
void USkeletalMeshBackedDynamicMeshComponent::MirrorMorphTargetsDirect(FDynamicMesh3 & Mesh,const TArray<FName> & InNames)
```

AST · строки 665–694

```
667 Объявляет — using namespace UE::Geometry;
668 Вызывает check(ReadOnlySymmetry)
670 Объявляет — TArray<FName> MorphsToEdit;
671 Перебор — for (const FName& Name : InNames)
673   Если (GetMorphTargetChangeTracker().GetCurrentMorphTargetNames().Contains(Name))
675     Вызывает MorphsToEdit.Add(Name)
679 Если (MorphsToEdit.IsEmpty())
681   Завершает вызов без значения
684 Перебор — for (const FName& Name : MorphsToEdit)
687   Вызывает SkeletalMeshToolsHelper::MirrorMorphTargetOnMesh(Mesh, Name, *ReadOnlySymmetry)
690 Перебор — for (const FName& Name : MorphsToEdit)
692   Вызывает Trackers.MorphTargetChangeTracker.HandleEditMorphTarget(Name)
```

<a id="sym-96627"></a>

## USkeletalMeshBackedDynamicMeshComponent::MirrorMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 696 · function

```
void USkeletalMeshBackedDynamicMeshComponent::MirrorMorphTargets(const TArray<FName> & InNames)
```

AST · строки 696–702

```
698 Вызывает UpdateSymmetryIfNeeded()
699 Объявляет — FChangeScope ChangeScope(this);
700 Вызывает EditMesh([&](FDynamicMesh3& Mesh) { MirrorMorphTargetsDirect(Mesh, InNames); })
701 Вызывает MarkDirtyDirect()
```

<a id="sym-96628"></a>

## USkeletalMeshBackedDynamicMeshComponent::MirrorMorphTargets::__anone3de25880b02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 700 · function

```
USkeletalMeshBackedDynamicMeshComponent::MirrorMorphTargets::__anone3de25880b02(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 700–700

```
700 Захват лямбды — [&]
700 Вызывает MirrorMorphTargetsDirect(Mesh, InNames)
```

<a id="sym-96629"></a>

## USkeletalMeshBackedDynamicMeshComponent::FlipMorphTargetsDirect

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 704 · function

```
void USkeletalMeshBackedDynamicMeshComponent::FlipMorphTargetsDirect(FDynamicMesh3 & Mesh,const TArray<FName> & InNames)
```

AST · строки 704–788

```
706 Объявляет — using namespace UE::Geometry;
707 Вызывает check(ReadOnlySymmetry)
709 Объявляет — TArray<FName> MorphsToEdit;
710 Перебор — for (const FName& Name : InNames)
712   Если (GetMorphTargetChangeTracker().GetCurrentMorphTargetNames().Contains(Name))
714     Вызывает MorphsToEdit.Add(Name)
718 Если (MorphsToEdit.IsEmpty())
720   Завершает вызов без значения
723 Перебор — for (const FName& Name : MorphsToEdit)
725   Объявляет — FDynamicMeshMorphTargetAttribute* SourceMorphTargetAttribute = Mesh.Attributes()->GetMorphTargetAttribute(Name);
727   Вызывает ParallelFor(Mesh.MaxVertexID(), [&](int32 VertID) { if (!Mesh.IsVertex(VertID)) { return; } FVector Position = Mesh.GetVertex(VertID); FVector Delta; SourceMorphTargetAttribute->GetValue(VertID, Delta); constexpr bool bForceSameSizeWithGaps = true; TArray<int32> MirroredVertID; ReadOnlySymmetry->GetMirrorVertexROI({VertID}, MirroredVertID, bForceSameSizeWithGaps); // INDEX_NONE means either an on-plane vert or an unmatched vert with no mirror pair. // Constrain (Position + Delta) to the symmetry plane: if the constraint changes the delta, // the delta has a symmetry-axis component, indicating the vert is on-plane — flip it. // If unchanged, the vert is either unmatched or has no axis component to flip — skip. if (MirroredVertID[0] == INDEX_NONE) { TArray<FVector> ConstrainedPosition; ConstrainedPosition.Add(Position + Delta); ReadOnlySymmetry->ApplySymmetryPlaneConstraints({VertID}, ConstrainedPosition); FVector ConstrainedDelta = ConstrainedPosition[0] - Position; if (!ConstrainedDelta.Equals(Delta)) { FVector FlippedDelta = ReadOnlySymmetry->GetMirroredAxis(Delta); SourceMorphTargetAttribute->SetValue(VertID, FlippedDelta); } } else { // Process positive side only; read both deltas, then swap with mirrored axis if (Position.X < 0) { return; } int32 NegVertID = MirroredVertID[0]; FVector NegDelta; SourceMorphTargetAttribute->GetValue(NegVertID, NegDelta); FVector MirroredNegDelta = ReadOnlySymmetry->GetMirroredAxis(NegDelta); FVector MirroredPosDelta = ReadOnlySymmetry->GetMirroredAxis(Delta); // Swap: pos_vert gets mirrored neg delta, neg_vert gets mirrored pos delta SourceMorphTargetAttribute->SetValue(VertID, MirroredNegDelta); SourceMorphTargetAttribute->SetValue(NegVertID, MirroredPosDelta); } })
784 Перебор — for (const FName& Name : MorphsToEdit)
786   Вызывает Trackers.MorphTargetChangeTracker.HandleEditMorphTarget(Name)
```

<a id="sym-96630"></a>

## USkeletalMeshBackedDynamicMeshComponent::FlipMorphTargetsDirect::__anone3de25880c02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 728 · function

```
USkeletalMeshBackedDynamicMeshComponent::FlipMorphTargetsDirect::__anone3de25880c02(int32 VertID)
```

Лямбда AST · строки 728–781

```
727 Захват лямбды — [&]
729 Если (!Mesh.IsVertex(VertID))
731   Завершает вызов без значения
734 Объявляет — FVector Position = Mesh.GetVertex(VertID);
736 Объявляет — FVector Delta;
737 Вызывает SourceMorphTargetAttribute->GetValue(VertID, Delta)
739 Объявляет — constexpr bool bForceSameSizeWithGaps = true;
740 Объявляет — TArray<int32> MirroredVertID;
741 Вызывает ReadOnlySymmetry->GetMirrorVertexROI({VertID}, MirroredVertID, bForceSameSizeWithGaps)
747 Если (MirroredVertID[0] == INDEX_NONE)
749   Объявляет — TArray<FVector> ConstrainedPosition;
750   Вызывает ConstrainedPosition.Add(Position + Delta)
751   Вызывает ReadOnlySymmetry->ApplySymmetryPlaneConstraints({VertID}, ConstrainedPosition)
753   Объявляет — FVector ConstrainedDelta = ConstrainedPosition[0] - Position;
755   Если (!ConstrainedDelta.Equals(Delta))
757     Объявляет — FVector FlippedDelta = ReadOnlySymmetry->GetMirroredAxis(Delta);
758     Вызывает SourceMorphTargetAttribute->SetValue(VertID, FlippedDelta)
761 Иначе
764   Если (Position.X < 0)
766     Завершает вызов без значения
769   Объявляет — int32 NegVertID = MirroredVertID[0];
771   Объявляет — FVector NegDelta;
772   Вызывает SourceMorphTargetAttribute->GetValue(NegVertID, NegDelta)
774   Объявляет — FVector MirroredNegDelta = ReadOnlySymmetry->GetMirroredAxis(NegDelta);
775   Объявляет — FVector MirroredPosDelta = ReadOnlySymmetry->GetMirroredAxis(Delta);
778   Вызывает SourceMorphTargetAttribute->SetValue(VertID, MirroredNegDelta)
779   Вызывает SourceMorphTargetAttribute->SetValue(NegVertID, MirroredPosDelta)
```

<a id="sym-96631"></a>

## USkeletalMeshBackedDynamicMeshComponent::FlipMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 790 · function

```
void USkeletalMeshBackedDynamicMeshComponent::FlipMorphTargets(const TArray<FName> & InNames)
```

AST · строки 790–796

```
792 Вызывает UpdateSymmetryIfNeeded()
793 Объявляет — FChangeScope ChangeScope(this);
794 Вызывает EditMesh([&](FDynamicMesh3& Mesh) { FlipMorphTargetsDirect(Mesh, InNames); })
795 Вызывает MarkDirtyDirect()
```

<a id="sym-96632"></a>

## USkeletalMeshBackedDynamicMeshComponent::FlipMorphTargets::__anone3de25880d02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 794 · function

```
USkeletalMeshBackedDynamicMeshComponent::FlipMorphTargets::__anone3de25880d02(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 794–794

```
794 Захват лямбды — [&]
794 Вызывает FlipMorphTargetsDirect(Mesh, InNames)
```

<a id="sym-96633"></a>

## USkeletalMeshBackedDynamicMeshComponent::GenerateFlippedMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 798 · function

```
void USkeletalMeshBackedDynamicMeshComponent::GenerateFlippedMorphTargets(const TArray<TPair<FName,FName>> & InPairs)
```

AST · строки 798–847

```
800 Вызывает UpdateSymmetryIfNeeded()
802 Объявляет — const TArray<FName>& Existing = GetMorphTargetChangeTracker().GetCurrentMorphTargetNames();
804 Объявляет — TArray<TPair<FName, FName>> PairsToEdit;
805 Вызывает PairsToEdit.Reserve(InPairs.Num())
806 Перебор — for (const TPair<FName, FName>& Pair : InPairs)
808   Если (Existing.Contains(Pair.Key))
810     Вызывает PairsToEdit.Add(Pair)
814 Если (PairsToEdit.IsEmpty())
816   Завершает вызов без значения
819 Объявляет — FChangeScope ChangeScope(this);
821 Вызывает EditMesh([&](FDynamicMesh3& Mesh) { using namespace UE::Geometry; // 1. Add any missing destinations and full-copy source deltas into each destination. TArray<FName> DestNames; DestNames.Reserve(PairsToEdit.Num()); for (const TPair<FName, FName>& Pair : PairsToEdit) { if (!GetMorphTargetChangeTracker().GetCurrentMorphTargetNames().Contains(Pair.Value)) { AddMorphTargetDirect(Mesh, Pair.Value); } FDynamicMeshMorphTargetAttribute* SourceAttr = Mesh.Attributes()->GetMorphTargetAttribute(Pair.Key); FDynamicMeshMorphTargetAttribute* DestAttr = Mesh.Attributes()->GetMorphTargetAttribute(Pair.Value); DestAttr->Copy(*SourceAttr); DestNames.Add(Pair.Value); } // 2. Flip the destinations in place. FlipMorphTargetsDirect(Mesh, DestNames); })
846 Вызывает MarkDirtyDirect()
```

<a id="sym-96634"></a>

## USkeletalMeshBackedDynamicMeshComponent::GenerateFlippedMorphTargets::__anone3de25880e02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 822 · function

```
USkeletalMeshBackedDynamicMeshComponent::GenerateFlippedMorphTargets::__anone3de25880e02(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 822–844

```
821 Захват лямбды — [&]
823 Объявляет — using namespace UE::Geometry;
826 Объявляет — TArray<FName> DestNames;
827 Вызывает DestNames.Reserve(PairsToEdit.Num())
828 Перебор — for (const TPair<FName, FName>& Pair : PairsToEdit)
830   Если (!GetMorphTargetChangeTracker().GetCurrentMorphTargetNames().Contains(Pair.Value))
832     Вызывает AddMorphTargetDirect(Mesh, Pair.Value)
835   Объявляет — FDynamicMeshMorphTargetAttribute* SourceAttr = Mesh.Attributes()->GetMorphTargetAttribute(Pair.Key);
836   Объявляет — FDynamicMeshMorphTargetAttribute* DestAttr = Mesh.Attributes()->GetMorphTargetAttribute(Pair.Value);
837   Вызывает DestAttr->Copy(*SourceAttr)
839   Вызывает DestNames.Add(Pair.Value)
843 Вызывает FlipMorphTargetsDirect(Mesh, DestNames)
```

<a id="sym-96635"></a>

## USkeletalMeshBackedDynamicMeshComponent::MergeMorphTargetsDirect

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 849 · function

```
FName USkeletalMeshBackedDynamicMeshComponent::MergeMorphTargetsDirect(FDynamicMesh3 & Mesh,const TArray<FName> & InNames)
```

AST · строки 849–909

```
851 Объявляет — using namespace UE::Geometry;
854 Объявляет — TArray<FName> MorphsToMerge;
855 Перебор — for (const FName& Name : InNames)
857   Если (GetMorphTargetChangeTracker().GetCurrentMorphTargetNames().Contains(Name))
859     Вызывает MorphsToMerge.Add(Name)
862 Если (MorphsToMerge.Num() < 2)
864   Возвращает NAME_None
868 Объявляет — const FString MergedBaseName = MorphsToMerge[0].ToString() + TEXT("_Merged");
869 Объявляет — const FName MergedName = GetAvailableMorphTargetName(FName(*MergedBaseName));
873 Объявляет — TArray<FDynamicMeshMorphTargetAttribute*> SourceAttrs;
874 Вызывает SourceAttrs.Reserve(MorphsToMerge.Num())
875 Перебор — for (const FName& Name : MorphsToMerge)
877   Вызывает SourceAttrs.Add(Mesh.Attributes()->GetMorphTargetAttribute(Name))
880 Объявляет — FDynamicMeshMorphTargetAttribute* MergedAttr = new FDynamicMeshMorphTargetAttribute(&Mesh);
881 Вызывает MergedAttr->SetName(MergedName)
882 Вызывает Mesh.Attributes()->AttachMorphTargetAttribute(MergedName, MergedAttr)
884 Вызывает ParallelFor(Mesh.MaxVertexID(), [&](int32 VertID) { if (!Mesh.IsVertex(VertID)) { return; } FVector Sum = FVector::ZeroVector; for (FDynamicMeshMorphTargetAttribute* Src : SourceAttrs) { FVector Delta; Src->GetValue(VertID, Delta); Sum += Delta; } MergedAttr->SetValue(VertID, Sum); })
902 Вызывает Trackers.MorphTargetChangeTracker.HandleAddMorphTarget(MergedName)
903 Вызывает Trackers.MorphTargetChangeTracker.HandleEditMorphTarget(MergedName)
906 Вызывает RemoveMorphTargetsDirect(Mesh, MorphsToMerge)
908 Возвращает MergedName
```

<a id="sym-96636"></a>

## USkeletalMeshBackedDynamicMeshComponent::MergeMorphTargetsDirect::__anone3de25880f02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 885 · function

```
USkeletalMeshBackedDynamicMeshComponent::MergeMorphTargetsDirect::__anone3de25880f02(int32 VertID)
```

Лямбда AST · строки 885–899

```
884 Захват лямбды — [&]
886 Если (!Mesh.IsVertex(VertID))
888   Завершает вызов без значения
891 Объявляет — FVector Sum = FVector::ZeroVector;
892 Перебор — for (FDynamicMeshMorphTargetAttribute* Src : SourceAttrs)
894   Объявляет — FVector Delta;
895   Вызывает Src->GetValue(VertID, Delta)
896   Обновляет Sum операцией += с Delta
898 Вызывает MergedAttr->SetValue(VertID, Sum)
```

<a id="sym-96637"></a>

## USkeletalMeshBackedDynamicMeshComponent::MergeMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 911 · function

```
FName USkeletalMeshBackedDynamicMeshComponent::MergeMorphTargets(const TArray<FName> & InNames)
```

AST · строки 911–918

```
913 Объявляет — FChangeScope ChangeScope(this);
914 Объявляет — FName Result = NAME_None;
915 Вызывает EditMesh([&](FDynamicMesh3& Mesh) { Result = MergeMorphTargetsDirect(Mesh, InNames); })
916 Вызывает MarkDirtyDirect()
917 Возвращает Result
```

<a id="sym-96638"></a>

## USkeletalMeshBackedDynamicMeshComponent::MergeMorphTargets::__anone3de25881002

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 915 · function

```
USkeletalMeshBackedDynamicMeshComponent::MergeMorphTargets::__anone3de25881002(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 915–915

```
915 Захват лямбды — [&]
915 Записывает в Result значение MergeMorphTargetsDirect(Mesh, InNames)
```

<a id="sym-96639"></a>

## USkeletalMeshBackedDynamicMeshComponent::ApplyWeightToMorphTargetDirect

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 920 · function

```
void USkeletalMeshBackedDynamicMeshComponent::ApplyWeightToMorphTargetDirect(FDynamicMesh3 & Mesh,FName InName,float InWeight)
```

AST · строки 920–952

```
922 Объявляет — using namespace UE::Geometry;
924 Если (!GetMorphTargetChangeTracker().GetCurrentMorphTargetNames().Contains(InName))
926   Завершает вызов без значения
928 Если (FMath::IsNearlyEqual(InWeight, 1.0f))
930   Завершает вызов без значения
933 Объявляет — FDynamicMeshMorphTargetAttribute* Attr = Mesh.Attributes()->GetMorphTargetAttribute(InName);
934 Если (!Attr)
936   Завершает вызов без значения
939 Вызывает ParallelFor(Mesh.MaxVertexID(), [&](int32 VertID) { if (!Mesh.IsVertex(VertID)) { return; } FVector Delta; Attr->GetValue(VertID, Delta); Attr->SetValue(VertID, Delta * InWeight); })
951 Вызывает Trackers.MorphTargetChangeTracker.HandleEditMorphTarget(InName)
```

<a id="sym-96640"></a>

## USkeletalMeshBackedDynamicMeshComponent::ApplyWeightToMorphTargetDirect::__anone3de25881102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 940 · function

```
USkeletalMeshBackedDynamicMeshComponent::ApplyWeightToMorphTargetDirect::__anone3de25881102(int32 VertID)
```

Лямбда AST · строки 940–949

```
939 Захват лямбды — [&]
941 Если (!Mesh.IsVertex(VertID))
943   Завершает вызов без значения
946 Объявляет — FVector Delta;
947 Вызывает Attr->GetValue(VertID, Delta)
948 Вызывает Attr->SetValue(VertID, Delta * InWeight)
```

<a id="sym-96641"></a>

## USkeletalMeshBackedDynamicMeshComponent::ApplyWeightToMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 954 · function

```
void USkeletalMeshBackedDynamicMeshComponent::ApplyWeightToMorphTarget(FName InName,float InWeight)
```

AST · строки 954–959

```
956 Объявляет — FChangeScope ChangeScope(this);
957 Вызывает EditMesh([&](FDynamicMesh3& Mesh) { ApplyWeightToMorphTargetDirect(Mesh, InName, InWeight); })
958 Вызывает MarkDirtyDirect()
```

<a id="sym-96642"></a>

## USkeletalMeshBackedDynamicMeshComponent::ApplyWeightToMorphTarget::__anone3de25881202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 957 · function

```
USkeletalMeshBackedDynamicMeshComponent::ApplyWeightToMorphTarget::__anone3de25881202(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 957–957

```
957 Захват лямбды — [&]
957 Вызывает ApplyWeightToMorphTargetDirect(Mesh, InName, InWeight)
```

<a id="sym-96643"></a>

## USkeletalMeshBackedDynamicMeshComponent::MarkMorphTargetEdited

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 961 · function

```
void USkeletalMeshBackedDynamicMeshComponent::MarkMorphTargetEdited(FName InName)
```

AST · строки 961–968

```
963 Объявляет — FTrackerChangeScope Scope(this);
966 Вызывает Trackers.MorphTargetChangeTracker.HandleEditMorphTarget(InName)
```

<a id="sym-96644"></a>

## USkeletalMeshBackedDynamicMeshComponent::IsSkeletonDirty

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 970 · function

```
bool USkeletalMeshBackedDynamicMeshComponent::IsSkeletonDirty() const
```

AST · строки 970–973

```
972 Возвращает GetSkeletonChangeTracker().GetChangeCount() != 0
```

<a id="sym-96645"></a>

## USkeletalMeshBackedDynamicMeshComponent::IsDirty

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 975 · function

```
bool USkeletalMeshBackedDynamicMeshComponent::IsDirty() const
```

AST · строки 975–978

```
977 Возвращает GetChangeCount() != 0
```

<a id="sym-96646"></a>

## USkeletalMeshBackedDynamicMeshComponent::GetChangeCount

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 980 · function

```
int32 USkeletalMeshBackedDynamicMeshComponent::GetChangeCount() const
```

AST · строки 980–983

```
982 Возвращает Trackers.ChangeCount
```

<a id="sym-96647"></a>

## USkeletalMeshBackedDynamicMeshComponent::GetSkeletalMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 985 · function

```
USkeletalMesh * USkeletalMeshBackedDynamicMeshComponent::GetSkeletalMesh() const
```

Возвращает результат WeakSkeletalMesh.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 985–988

```
987 Возвращает WeakSkeletalMesh.Get()
```

<a id="sym-96648"></a>

## USkeletalMeshBackedDynamicMeshComponent::FlushPendingEvents

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 990 · function

```
void USkeletalMeshBackedDynamicMeshComponent::FlushPendingEvents()
```

AST · строки 990–1003

```
992 Если (bPendingChangeEvent)
994   Записывает в bPendingChangeEvent значение false
995   Вызывает OnChangedEvent.Broadcast()
998 Если (bPendingSkeletonChangeEvent)
1000   Записывает в bPendingSkeletonChangeEvent значение false
1001   Вызывает OnSkeletonChangedEvent.Broadcast()
```

<a id="sym-96649"></a>

## USkeletalMeshBackedDynamicMeshComponent::BeginDestroy

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 1005 · function

```
void USkeletalMeshBackedDynamicMeshComponent::BeginDestroy()
```

AST · строки 1005–1020

```
1007 Если (TransactionStateChangedHandle.IsValid())
1009   Если (GEditor && GEditor->Trans)
1011     Если (UTransBuffer* TransBuffer = Cast<UTransBuffer>(GEditor->Trans))
1013       Вызывает TransBuffer->OnTransactionStateChanged().Remove(TransactionStateChangedHandle)
1016   Вызывает TransactionStateChangedHandle.Reset()
1019 Вызывает Super::BeginDestroy()
```

<a id="sym-96650"></a>

## USkeletalMeshBackedDynamicMeshComponent::OnTransactionStateChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 1022 · function

```
void USkeletalMeshBackedDynamicMeshComponent::OnTransactionStateChanged(const FTransactionContext &,ETransactionStateEventType EventType)
```

AST · строки 1022–1044

```
1025 Выбор ветви — switch (EventType)
1027   Ветка ETransactionStateEventType::TransactionFinalized
1028   Ветка ETransactionStateEventType::UndoRedoFinalized
1029     Вызывает FlushPendingEvents()
1030     Выходит из ближайшего цикла или switch — break;
1037   Ветка ETransactionStateEventType::TransactionCanceled
1038     Вызывает FlushPendingEvents()
1039     Выходит из ближайшего цикла или switch — break;
1041   Ветка default
1042     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-96651"></a>

## USkeletalMeshBackedDynamicMeshComponent::ResetTrackersDirect

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 1046 · function

```
void USkeletalMeshBackedDynamicMeshComponent::ResetTrackersDirect()
```

AST · строки 1046–1060

```
1048 Записывает в Trackers.InitialAssetMesh значение GetMeshCopy()
1050 Записывает в Trackers.ChangeCount значение 0
1051 Записывает в Trackers.BaseGeometryChangeCount значение 0
1053 Записывает в Trackers.RefSkeleton значение WeakSkeletalMesh->GetRefSkeleton()
1054 Вызывает Trackers.RefSkeleton.GetBoneAbsoluteTransforms(Trackers.ComponentSpaceBoneTransformsRefPose)
1055 Вызывает Trackers.SkeletonChangeTracker.Init(Trackers.RefSkeleton.GetRawBoneNum())
1057 Объявляет — TArray<FName> MorphTargetNames;
1058 Вызывает GetMesh()->Attributes()->GetMorphTargetAttributes().GenerateKeyArray(MorphTargetNames)
1059 Вызывает Trackers.MorphTargetChangeTracker.Init(MorphTargetNames)
```

<a id="sym-96652"></a>

## USkeletalMeshBackedDynamicMeshComponent::GetAvailableMorphTargetName

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 1062 · function

```
FName USkeletalMeshBackedDynamicMeshComponent::GetAvailableMorphTargetName(FName InNewName,FName InOldName) const
```

AST · строки 1062–1075

```
1064 Объявляет — TArray<FName> MorphTargets = GetMorphTargetChangeTracker().GetCurrentMorphTargetNames();
1066 Вызывает MorphTargets.Remove(InOldName)
1068 Объявляет — FName ActualName = InNewName;
1069 Цикл с условием — while (MorphTargets.Contains(ActualName))
1071   Вызывает ActualName.SetNumber(ActualName.GetNumber() + 1)
1074 Возвращает ActualName
```

<a id="sym-96653"></a>

## USkeletalMeshBackedDynamicMeshComponent::GetValidEditingLOD

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 1077 · function

```
EMeshLODIdentifier USkeletalMeshBackedDynamicMeshComponent::GetValidEditingLOD(EMeshLODIdentifier InLOD) const
```

AST · строки 1077–1088

```
1079 Объявляет — constexpr bool bSkipAutoGenerated= true;
1080 Объявляет — TArray<EMeshLODIdentifier> AssetAvailableLODs = UE::ToolTarget::GetAvailableLODs(WeakSkeletalMesh.Get(), bSkipAutoGenerated);
1082 Если (!AssetAvailableLODs.Contains(InLOD))
1084   Возвращает AssetAvailableLODs[0]
1087 Возвращает InLOD
```

<a id="sym-96654"></a>

## USkeletalMeshBackedDynamicMeshComponent::GetMeshCopy

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 1090 · function

```
TSharedPtr<FDynamicMesh3> USkeletalMeshBackedDynamicMeshComponent::GetMeshCopy()
```

AST · строки 1090–1095

```
1092 Объявляет — TSharedPtr<FDynamicMesh3> Mesh = MakeShared<FDynamicMesh3>();
1093 Вызывает ProcessMesh([&](const FDynamicMesh3& ReadMesh) { *Mesh = ReadMesh; })
1094 Возвращает Mesh
```

<a id="sym-96655"></a>

## USkeletalMeshBackedDynamicMeshComponent::GetMeshCopy::__anone3de25881302

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 1093 · function

```
USkeletalMeshBackedDynamicMeshComponent::GetMeshCopy::__anone3de25881302(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 1093–1093

```
1093 Захват лямбды — [&]
1093 Записывает в *Mesh значение ReadMesh
```

<a id="sym-96656"></a>

## USkeletalMeshBackedDynamicMeshComponent::MarkDirtyDirect

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 1097 · function

```
void USkeletalMeshBackedDynamicMeshComponent::MarkDirtyDirect()
```

AST · строки 1097–1100

```
1099 Операция — Trackers.ChangeCount++
```

<a id="sym-96657"></a>

## USkeletalMeshBackedDynamicMeshComponent::MarkBaseGeometryDirtyDirect

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 1102 · function

```
void USkeletalMeshBackedDynamicMeshComponent::MarkBaseGeometryDirtyDirect()
```

AST · строки 1102–1105

```
1104 Операция — Trackers.BaseGeometryChangeCount++
```

<a id="sym-96658"></a>

## USkeletalMeshBackedDynamicMeshComponent::MarkDirty

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 1107 · function

```
void USkeletalMeshBackedDynamicMeshComponent::MarkDirty()
```

AST · строки 1107–1112

```
1109 Объявляет — FTrackerChangeScope ChangeScope(this);
1111 Вызывает MarkDirtyDirect()
```

<a id="sym-96659"></a>

## USkeletalMeshBackedDynamicMeshComponent::MarkBaseGeometryDirty

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 1114 · function

```
void USkeletalMeshBackedDynamicMeshComponent::MarkBaseGeometryDirty()
```

AST · строки 1114–1119

```
1116 Объявляет — FTrackerChangeScope ChangeScope(this);
1118 Вызывает MarkBaseGeometryDirtyDirect()
```

<a id="sym-96660"></a>

## USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::FTrackerChange

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 1122 · function

```
USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::FTrackerChange(USkeletalMeshBackedDynamicMeshComponent * InComponent)
```

Границы Ctags · строки 1122–1126

```
1124 Записывает в OldTrackers значение InComponent->Trackers
1125 Записывает в NewTrackers значение OldTrackers
```

<a id="sym-96661"></a>

## USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::ToString

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 1128 · function

```
FString USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::ToString() const
```

Возвращает результат TEXT с аргументами "State Changed". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1128–1131

```
1130 Возвращает TEXT("State Changed")
```

<a id="sym-96662"></a>

## USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::Apply

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 1133 · function

```
void USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::Apply(UObject * Object)
```

Границы Ctags · строки 1133–1151

```
1135 Если (USkeletalMeshBackedDynamicMeshComponent* Component = Cast<USkeletalMeshBackedDynamicMeshComponent>(Object))
1137   Если (bIsCommitChange)
1139     Записывает в Component->bExpectAssetChange значение true
1141   Если (ShouldEnqueueMeshChangedEvent())
1143     Записывает в Component->bPendingChangeEvent значение true
1145   Если (ShouldEnqueueSkeletonChangedEvent())
1147     Записывает в Component->bPendingSkeletonChangeEvent значение true
1149   Записывает в Component->Trackers значение NewTrackers
```

<a id="sym-96663"></a>

## USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::Revert

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 1153 · function

```
void USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::Revert(UObject * Object)
```

Границы Ctags · строки 1153–1171

```
1155 Если (USkeletalMeshBackedDynamicMeshComponent* Component = Cast<USkeletalMeshBackedDynamicMeshComponent>(Object))
1157   Если (bIsCommitChange)
1159     Записывает в Component->bExpectAssetChange значение true
1161   Если (ShouldEnqueueMeshChangedEvent())
1163     Записывает в Component->bPendingChangeEvent значение true
1165   Если (ShouldEnqueueSkeletonChangedEvent())
1167     Записывает в Component->bPendingSkeletonChangeEvent значение true
1169   Записывает в Component->Trackers значение OldTrackers
```

<a id="sym-96664"></a>

## USkeletalMeshBackedDynamicMeshComponent::FChangeScope::MarkAsCommitChange

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 1173 · function

```
void USkeletalMeshBackedDynamicMeshComponent::FChangeScope::MarkAsCommitChange()
```

Границы Ctags · строки 1173–1179

```
1175 Если (TrackerChange)
1177   Записывает в TrackerChange->bIsCommitChange значение true
```

<a id="sym-96665"></a>

## USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::Close

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 1181 · function

```
void USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::Close(USkeletalMeshBackedDynamicMeshComponent * InComponent)
```

Выполняет присваивание NewTrackers из InComponent->Trackers. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 1181–1184

```
1183 Записывает в NewTrackers значение InComponent->Trackers
```

<a id="sym-96666"></a>

## USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::ShouldEnqueueMeshChangedEvent

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 1186 · function

```
bool USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::ShouldEnqueueMeshChangedEvent() const
```

Результат определяет оператор != для левого операнда NewTrackers.ChangeCount и правого операнда OldTrackers.ChangeCount.

Границы Ctags · строки 1186–1189

```
1188 Возвращает NewTrackers.ChangeCount != OldTrackers.ChangeCount
```

<a id="sym-96667"></a>

## USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::ShouldEnqueueSkeletonChangedEvent

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 1191 · function

```
bool USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::ShouldEnqueueSkeletonChangedEvent() const
```

Границы Ctags · строки 1191–1194

```
1193 Возвращает NewTrackers.SkeletonChangeTracker.GetChangeCount() != OldTrackers.SkeletonChangeTracker.GetChangeCount()
```

<a id="sym-96668"></a>

## USkeletalMeshBackedDynamicMeshComponent::FChangeScope::FChangeScope

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 1196 · function

```
USkeletalMeshBackedDynamicMeshComponent::FChangeScope::FChangeScope(USkeletalMeshBackedDynamicMeshComponent * InComponent,bool bInRecordMeshChange)
```

Границы Ctags · строки 1196–1212

```
1198 Записывает в Component значение InComponent
1199 Записывает в bRecordMeshChange значение bInRecordMeshChange
1201 Если (GUndo)
1203   Записывает в TrackerChange значение MakeUnique<FTrackerChange>(Component)
1205   Если (bRecordMeshChange)
1207     Записывает в OldMesh значение Component->GetMeshCopy()
1208     Записывает в NewMesh значение OldMesh
```

<a id="sym-96669"></a>

## USkeletalMeshBackedDynamicMeshComponent::FChangeScope::~FChangeScope

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 1214 · function

```
USkeletalMeshBackedDynamicMeshComponent::FChangeScope::~FChangeScope()
```

Границы Ctags · строки 1214–1243

```
1216 Если (GUndo)
1219   Вызывает TrackerChange->Close(Component)
1220   Если (TrackerChange->ShouldEnqueueMeshChangedEvent())
1222     Записывает в Component->bPendingChangeEvent значение true
1224   Если (TrackerChange->ShouldEnqueueSkeletonChangedEvent())
1226     Записывает в Component->bPendingSkeletonChangeEvent значение true
1228   Вызывает GUndo->StoreUndo(Component, MoveTemp(TrackerChange))
1231   Если (bRecordMeshChange)
1233     Записывает в NewMesh значение Component->GetMeshCopy()
1235     Объявляет — TUniquePtr<FMeshReplacementChange> ReplaceChange = MakeUnique<FMeshReplacementChange>(OldMesh, NewMesh);
1237     Вызывает Component->GetDynamicMesh()->Modify()
1238     Вызывает GUndo->StoreUndo(Component->GetDynamicMesh(), MoveTemp(ReplaceChange))
```

<a id="sym-96670"></a>

## USkeletalMeshBackedDynamicMeshComponent::GetGroupTopology

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 1245 · function

```
const UE::Geometry::FGroupTopology & USkeletalMeshBackedDynamicMeshComponent::GetGroupTopology()
```

Границы Ctags · строки 1245–1250

```
1247 Вызывает UpdateGroupTopologyIfNeeded()
1248 Вызывает check(CachedGroupTopology)
1249 Возвращает *CachedGroupTopology
```

<a id="sym-96671"></a>

## USkeletalMeshBackedDynamicMeshComponent::UpdateGroupTopologyIfNeeded

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 1252 · function

```
void USkeletalMeshBackedDynamicMeshComponent::UpdateGroupTopologyIfNeeded()
```

AST · строки 1252–1265

```
1254 Если (BaseGeometryVersionForCurrentGroupTopology == Trackers.BaseGeometryChangeCount)
1256   Завершает вызов без значения
1259 Записывает в BaseGeometryVersionForCurrentGroupTopology значение Trackers.BaseGeometryChangeCount
1261 Вызывает GetDynamicMesh()->ProcessMesh([this](const FDynamicMesh3& Mesh) { CachedGroupTopology = MakePimpl<UE::Geometry::FGroupTopology>(&Mesh, true); })
```

<a id="sym-96672"></a>

## USkeletalMeshBackedDynamicMeshComponent::UpdateGroupTopologyIfNeeded::__anone3de25881402

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 1262 · function

```
USkeletalMeshBackedDynamicMeshComponent::UpdateGroupTopologyIfNeeded::__anone3de25881402(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 1262–1264

```
1261 Захват лямбды — [this]
1263 Записывает в CachedGroupTopology значение MakePimpl<UE::Geometry::FGroupTopology>(&Mesh, true)
```

<a id="sym-96673"></a>

## USkeletalMeshBackedDynamicMeshComponent::UpdateSymmetryIfNeeded

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 1267 · function

```
void USkeletalMeshBackedDynamicMeshComponent::UpdateSymmetryIfNeeded()
```

AST · строки 1267–1291

```
1269 Объявляет — using namespace UE::Geometry;
1271 Если (BaseGeometryVersionForCurrentSymmetry == Trackers.BaseGeometryChangeCount)
1273   Завершает вызов без значения
1276 Записывает в BaseGeometryVersionForCurrentSymmetry значение Trackers.BaseGeometryChangeCount
1278 Вызывает GetDynamicMesh()->ProcessMesh([this](const FDynamicMesh3& Mesh) { FAxisAlignedBox3d Bounds = Mesh.GetBounds(true); TArray<FVector3d> PreferSymmetryPlaneNormal; PreferSymmetryPlaneNormal.Add(FVector3d::UnitX()); FFrame3d SymmetryFrame(FVector3d::Zero(), FVector3d::UnitX()); constexpr bool bForceComputeVertexPairs = true; ReadOnlySymmetry = MakePimpl<FMeshPlanarSymmetry>(); ReadOnlySymmetry->Initialize(const_cast<FDynamicMesh3*>(&Mesh), Bounds, SymmetryFrame, bForceComputeVertexPairs); })
```

<a id="sym-96674"></a>

## USkeletalMeshBackedDynamicMeshComponent::UpdateSymmetryIfNeeded::__anone3de25881502

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 1279 · function

```
USkeletalMeshBackedDynamicMeshComponent::UpdateSymmetryIfNeeded::__anone3de25881502(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 1279–1290

```
1278 Захват лямбды — [this]
1280 Объявляет — FAxisAlignedBox3d Bounds = Mesh.GetBounds(true);
1281 Объявляет — TArray<FVector3d> PreferSymmetryPlaneNormal;
1282 Вызывает PreferSymmetryPlaneNormal.Add(FVector3d::UnitX())
1284 Объявляет — FFrame3d SymmetryFrame(FVector3d::Zero(), FVector3d::UnitX());
1286 Объявляет — constexpr bool bForceComputeVertexPairs = true;
1288 Записывает в ReadOnlySymmetry значение MakePimpl<FMeshPlanarSymmetry>()
1289 Вызывает ReadOnlySymmetry->Initialize(const_cast<FDynamicMesh3*>(&Mesh), Bounds, SymmetryFrame, bForceComputeVertexPairs)
```

<a id="sym-96675"></a>

## USkeletalMeshBackedDynamicMeshComponent::GetBaseMeshSymmetry

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.cpp, строка 1293 · function

```
const UE::Geometry::FMeshPlanarSymmetry * USkeletalMeshBackedDynamicMeshComponent::GetBaseMeshSymmetry()
```

AST · строки 1293–1297

```
1295 Вызывает UpdateSymmetryIfNeeded()
1296 Возвращает ReadOnlySymmetry.Get()
```

<a id="sym-96676"></a>

## USkeletalMeshBackedDynamicMeshComponent::FSkeletonChangeTracker::Init

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 37 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::FSkeletonChangeTracker::Init(int32 NumBones)
```

[Разбор связанной реализации](symbols-0097.md#sym-96584)

<a id="sym-96677"></a>

## USkeletalMeshBackedDynamicMeshComponent::FSkeletonChangeTracker::HandleSkeletonChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 38 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::FSkeletonChangeTracker::HandleSkeletonChanged(const TArray<int32> ToolBoneIndexTracker)
```

[Разбор связанной реализации](symbols-0097.md#sym-96585)

<a id="sym-96678"></a>

## USkeletalMeshBackedDynamicMeshComponent::FSkeletonChangeTracker::GetChangeCount

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 39 · prototype

```
int32 USkeletalMeshBackedDynamicMeshComponent::FSkeletonChangeTracker::GetChangeCount() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96586)

<a id="sym-96679"></a>

## USkeletalMeshBackedDynamicMeshComponent::FSkeletonChangeTracker::GetBoneIndexTracker

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 40 · prototype

```
const TArray<int32> & USkeletalMeshBackedDynamicMeshComponent::FSkeletonChangeTracker::GetBoneIndexTracker() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96587)

<a id="sym-96680"></a>

## USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::Init

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 51 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::Init(const TArray<FName> ExistingMorphTargets)
```

[Разбор связанной реализации](symbols-0097.md#sym-96588)

<a id="sym-96681"></a>

## USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::HandleRenameMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 52 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::HandleRenameMorphTarget(FName CurrentName,FName NewName)
```

[Разбор связанной реализации](symbols-0097.md#sym-96589)

<a id="sym-96682"></a>

## USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::HandleRemoveMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 53 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::HandleRemoveMorphTarget(FName Name)
```

[Разбор связанной реализации](symbols-0097.md#sym-96590)

<a id="sym-96683"></a>

## USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::HandleAddMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 54 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::HandleAddMorphTarget(FName Name)
```

[Разбор связанной реализации](symbols-0097.md#sym-96591)

<a id="sym-96684"></a>

## USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::HandleEditMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 55 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::HandleEditMorphTarget(FName Name)
```

[Разбор связанной реализации](symbols-0097.md#sym-96592)

<a id="sym-96685"></a>

## USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetCurrentMorphTargetName

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 56 · prototype

```
FName USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetCurrentMorphTargetName(FName OriginalName) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96593)

<a id="sym-96686"></a>

## USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetOriginalMorphTargetName

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 57 · prototype

```
FName USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetOriginalMorphTargetName(FName CurrentName) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96594)

<a id="sym-96687"></a>

## USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetEditedMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 58 · prototype

```
const TSet<FName> & USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetEditedMorphTargets() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96595)

<a id="sym-96688"></a>

## USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetCurvesToRename

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 64 · prototype

```
TArray<FNameInfo> USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetCurvesToRename() const
```

Реализация для этой записи пока не установлена.

<a id="sym-96689"></a>

## USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetCurvesToRemove

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 65 · prototype

```
TArray<FName> USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetCurvesToRemove() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96597)

<a id="sym-96690"></a>

## USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetCurvesToAdd

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 66 · prototype

```
TArray<FName> USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetCurvesToAdd() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96598)

<a id="sym-96691"></a>

## USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetCurrentMorphTargetNames

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 68 · prototype

```
TArray<FName> USkeletalMeshBackedDynamicMeshComponent::FMorphTargetChangeTracker::GetCurrentMorphTargetNames() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96599)

<a id="sym-96692"></a>

## USkeletalMeshBackedDynamicMeshComponent::Init

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 78 · prototype

```
EMeshLODIdentifier USkeletalMeshBackedDynamicMeshComponent::Init(USkeletalMesh * InSkeletalMesh,EMeshLODIdentifier InLOD)
```

[Разбор связанной реализации](symbols-0097.md#sym-96600)

<a id="sym-96693"></a>

## USkeletalMeshBackedDynamicMeshComponent::GetLOD

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 79 · prototype

```
EMeshLODIdentifier USkeletalMeshBackedDynamicMeshComponent::GetLOD() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96601)

<a id="sym-96694"></a>

## USkeletalMeshBackedDynamicMeshComponent::CommitToSkeletalMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 80 · prototype

```
bool USkeletalMeshBackedDynamicMeshComponent::CommitToSkeletalMesh()
```

[Разбор связанной реализации](symbols-0097.md#sym-96602)

<a id="sym-96695"></a>

## USkeletalMeshBackedDynamicMeshComponent::DiscardChanges

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 82 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::DiscardChanges()
```

[Разбор связанной реализации](symbols-0097.md#sym-96603)

<a id="sym-96696"></a>

## USkeletalMeshBackedDynamicMeshComponent::MarkDirty

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 84 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::MarkDirty()
```

[Разбор связанной реализации](symbols-0097.md#sym-96658)

<a id="sym-96697"></a>

## USkeletalMeshBackedDynamicMeshComponent::MarkBaseGeometryDirty

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 85 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::MarkBaseGeometryDirty()
```

[Разбор связанной реализации](symbols-0097.md#sym-96659)

<a id="sym-96698"></a>

## USkeletalMeshBackedDynamicMeshComponent::HandleSkeletonChange

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 86 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::HandleSkeletonChange(USkeletonModifier * InModifier)
```

[Разбор связанной реализации](symbols-0097.md#sym-96604)

<a id="sym-96699"></a>

## USkeletalMeshBackedDynamicMeshComponent::ForwardVisibilityChangeRequest

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 87 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::ForwardVisibilityChangeRequest(bool bInVisible)
```

[Разбор связанной реализации](symbols-0097.md#sym-96605)

<a id="sym-96700"></a>

## USkeletalMeshBackedDynamicMeshComponent::HandleGeometryUpdate

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 89 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::HandleGeometryUpdate(const FName EditingMorphTargetName,const FDynamicMesh3 & PosedMesh,const TArray<FMatrix> & BoneMatrices,const TMap<FName,float> & MorphTargetWeights,const UE::Geometry::FDynamicSubmesh3 * InSubmesh=nullptr)
```

[Разбор связанной реализации](symbols-0097.md#sym-96606)

<a id="sym-96701"></a>

## USkeletalMeshBackedDynamicMeshComponent::AddMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 97 · prototype

```
FName USkeletalMeshBackedDynamicMeshComponent::AddMorphTarget(FName InName)
```

[Разбор связанной реализации](symbols-0097.md#sym-96613)

<a id="sym-96702"></a>

## USkeletalMeshBackedDynamicMeshComponent::AddMorphTargetsIfMissing

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 98 · prototype

```
TArray<FName> USkeletalMeshBackedDynamicMeshComponent::AddMorphTargetsIfMissing(const TArray<FName> & Names)
```

[Разбор связанной реализации](symbols-0097.md#sym-96615)

<a id="sym-96703"></a>

## USkeletalMeshBackedDynamicMeshComponent::RenameMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 99 · prototype

```
FName USkeletalMeshBackedDynamicMeshComponent::RenameMorphTarget(FName InOldName,FName InNewName)
```

[Разбор связанной реализации](symbols-0097.md#sym-96618)

<a id="sym-96704"></a>

## USkeletalMeshBackedDynamicMeshComponent::RemoveMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 100 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::RemoveMorphTargets(const TArray<FName> & InNames)
```

[Разбор связанной реализации](symbols-0097.md#sym-96621)

<a id="sym-96705"></a>

## USkeletalMeshBackedDynamicMeshComponent::DuplicateMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 101 · prototype

```
TArray<FName> USkeletalMeshBackedDynamicMeshComponent::DuplicateMorphTargets(const TArray<FName> & InNames)
```

[Разбор связанной реализации](symbols-0097.md#sym-96624)

<a id="sym-96706"></a>

## USkeletalMeshBackedDynamicMeshComponent::MirrorMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 102 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::MirrorMorphTargets(const TArray<FName> & InNames)
```

[Разбор связанной реализации](symbols-0097.md#sym-96627)

<a id="sym-96707"></a>

## USkeletalMeshBackedDynamicMeshComponent::FlipMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 103 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::FlipMorphTargets(const TArray<FName> & InNames)
```

[Разбор связанной реализации](symbols-0097.md#sym-96631)

<a id="sym-96708"></a>

## USkeletalMeshBackedDynamicMeshComponent::MergeMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 104 · prototype

```
FName USkeletalMeshBackedDynamicMeshComponent::MergeMorphTargets(const TArray<FName> & InNames)
```

[Разбор связанной реализации](symbols-0097.md#sym-96637)

<a id="sym-96709"></a>

## USkeletalMeshBackedDynamicMeshComponent::ApplyWeightToMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 105 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::ApplyWeightToMorphTarget(FName InName,float InWeight)
```

[Разбор связанной реализации](symbols-0097.md#sym-96641)

<a id="sym-96710"></a>

## USkeletalMeshBackedDynamicMeshComponent::GenerateFlippedMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 106 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::GenerateFlippedMorphTargets(const TArray<TPair<FName,FName>> & InPairs)
```

[Разбор связанной реализации](symbols-0097.md#sym-96633)

<a id="sym-96711"></a>

## USkeletalMeshBackedDynamicMeshComponent::MarkMorphTargetEdited

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 108 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::MarkMorphTargetEdited(FName InName)
```

[Разбор связанной реализации](symbols-0097.md#sym-96643)

<a id="sym-96712"></a>

## USkeletalMeshBackedDynamicMeshComponent::GetSkeletonChangeTracker

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 110 · function

```
const FSkeletonChangeTracker & USkeletalMeshBackedDynamicMeshComponent::GetSkeletonChangeTracker() const
```

Границы Ctags · строки 110–110

```
110 Возвращает Trackers.SkeletonChangeTracker
```

<a id="sym-96713"></a>

## USkeletalMeshBackedDynamicMeshComponent::GetMorphTargetChangeTracker

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 111 · function

```
const FMorphTargetChangeTracker & USkeletalMeshBackedDynamicMeshComponent::GetMorphTargetChangeTracker() const
```

Границы Ctags · строки 111–111

```
111 Возвращает Trackers.MorphTargetChangeTracker
```

<a id="sym-96714"></a>

## USkeletalMeshBackedDynamicMeshComponent::GetRefSkeleton

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 112 · function

```
const FReferenceSkeleton & USkeletalMeshBackedDynamicMeshComponent::GetRefSkeleton() const
```

Границы Ctags · строки 112–112

```
112 Возвращает Trackers.RefSkeleton
```

<a id="sym-96715"></a>

## USkeletalMeshBackedDynamicMeshComponent::GetComponentSpaceBoneTransformsRefPose

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 113 · function

```
const TArray<FTransform> & USkeletalMeshBackedDynamicMeshComponent::GetComponentSpaceBoneTransformsRefPose() const
```

Границы Ctags · строки 113–113

```
113 Возвращает Trackers.ComponentSpaceBoneTransformsRefPose
```

<a id="sym-96716"></a>

## USkeletalMeshBackedDynamicMeshComponent::IsSkeletonDirty

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 115 · prototype

```
bool USkeletalMeshBackedDynamicMeshComponent::IsSkeletonDirty() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96644)

<a id="sym-96717"></a>

## USkeletalMeshBackedDynamicMeshComponent::IsDirty

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 116 · prototype

```
bool USkeletalMeshBackedDynamicMeshComponent::IsDirty() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96645)

<a id="sym-96718"></a>

## USkeletalMeshBackedDynamicMeshComponent::GetChangeCount

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 117 · prototype

```
int32 USkeletalMeshBackedDynamicMeshComponent::GetChangeCount() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96646)

<a id="sym-96719"></a>

## USkeletalMeshBackedDynamicMeshComponent::GetSkeletalMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 120 · prototype

```
USkeletalMesh * USkeletalMeshBackedDynamicMeshComponent::GetSkeletalMesh() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96647)

<a id="sym-96720"></a>

## USkeletalMeshBackedDynamicMeshComponent::GetGroupTopology

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 122 · prototype

```
const UE::Geometry::FGroupTopology & USkeletalMeshBackedDynamicMeshComponent::GetGroupTopology()
```

[Разбор связанной реализации](symbols-0097.md#sym-96670)

<a id="sym-96721"></a>

## USkeletalMeshBackedDynamicMeshComponent::GetBaseMeshSymmetry

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 125 · prototype

```
const UE::Geometry::FMeshPlanarSymmetry * USkeletalMeshBackedDynamicMeshComponent::GetBaseMeshSymmetry()
```

[Разбор связанной реализации](symbols-0097.md#sym-96675)

Комментарий исходника

```
Lazily rebuilds when base geometry changes; pointer is invalidated by such edits.
```

<a id="sym-96722"></a>

## USkeletalMeshBackedDynamicMeshComponent::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 127 · prototype

```
USkeletalMeshBackedDynamicMeshComponent::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRequestingVisibilityChange,bool)
```

Явное объявление · строки 127–127

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRequestingVisibilityChange,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-96723"></a>

## USkeletalMeshBackedDynamicMeshComponent::GetOnRequestingVisibilityChange

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 128 · function

```
FOnRequestingVisibilityChange & USkeletalMeshBackedDynamicMeshComponent::GetOnRequestingVisibilityChange()
```

Границы Ctags · строки 128–128

```
128 Возвращает OnRequestingVisibilityChangeDelegate
```

<a id="sym-96724"></a>

## USkeletalMeshBackedDynamicMeshComponent::IsExpectingAssetChange

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 133 · function

```
bool USkeletalMeshBackedDynamicMeshComponent::IsExpectingAssetChange() const
```

AST · строки 133–133

```
133 Возвращает bExpectAssetChange
```

<a id="sym-96725"></a>

## USkeletalMeshBackedDynamicMeshComponent::ClearExpectAssetChange

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 134 · function

```
void USkeletalMeshBackedDynamicMeshComponent::ClearExpectAssetChange()
```

Выполняет присваивание bExpectAssetChange из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–134

```
134 Записывает в bExpectAssetChange значение false
```

<a id="sym-96726"></a>

## USkeletalMeshBackedDynamicMeshComponent::FlushPendingEvents

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 136 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::FlushPendingEvents()
```

[Разбор связанной реализации](symbols-0097.md#sym-96648)

<a id="sym-96727"></a>

## USkeletalMeshBackedDynamicMeshComponent::OnChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 137 · function

```
FSimpleMulticastDelegate & USkeletalMeshBackedDynamicMeshComponent::OnChanged()
```

Границы Ctags · строки 137–137

```
137 Возвращает OnChangedEvent
```

<a id="sym-96728"></a>

## USkeletalMeshBackedDynamicMeshComponent::OnSkeletonChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 138 · function

```
FSimpleMulticastDelegate & USkeletalMeshBackedDynamicMeshComponent::OnSkeletonChanged()
```

Границы Ctags · строки 138–138

```
138 Возвращает OnSkeletonChangedEvent
```

<a id="sym-96729"></a>

## USkeletalMeshBackedDynamicMeshComponent::BeginDestroy

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 140 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-0097.md#sym-96649)

<a id="sym-96730"></a>

## USkeletalMeshBackedDynamicMeshComponent::ResetTrackersDirect

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 142 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::ResetTrackersDirect()
```

[Разбор связанной реализации](symbols-0097.md#sym-96651)

<a id="sym-96731"></a>

## USkeletalMeshBackedDynamicMeshComponent::GetAvailableMorphTargetName

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 143 · prototype

```
FName USkeletalMeshBackedDynamicMeshComponent::GetAvailableMorphTargetName(FName InNewName,FName InOldName=NAME_None) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96652)

<a id="sym-96732"></a>

## USkeletalMeshBackedDynamicMeshComponent::GetValidEditingLOD

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 144 · prototype

```
EMeshLODIdentifier USkeletalMeshBackedDynamicMeshComponent::GetValidEditingLOD(EMeshLODIdentifier InLOD) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96653)

<a id="sym-96733"></a>

## USkeletalMeshBackedDynamicMeshComponent::AddMorphTargetDirect

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 149 · prototype

```
FName USkeletalMeshBackedDynamicMeshComponent::AddMorphTargetDirect(FDynamicMesh3 & Mesh,FName InName)
```

[Разбор связанной реализации](symbols-0097.md#sym-96612)

Комментарий исходника

```
Direct mesh-mutation primitives. Caller is responsible for opening FChangeScope, running EditMesh
once for the whole batch, and calling MarkDirtyDirect afterwards. Trackers are updated here so
subsequent Direct calls in the same batch see the new state.
```

<a id="sym-96734"></a>

## USkeletalMeshBackedDynamicMeshComponent::RenameMorphTargetDirect

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 150 · prototype

```
FName USkeletalMeshBackedDynamicMeshComponent::RenameMorphTargetDirect(FDynamicMesh3 & Mesh,FName InOldName,FName InNewName)
```

[Разбор связанной реализации](symbols-0097.md#sym-96617)

<a id="sym-96735"></a>

## USkeletalMeshBackedDynamicMeshComponent::RemoveMorphTargetsDirect

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 151 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::RemoveMorphTargetsDirect(FDynamicMesh3 & Mesh,const TArray<FName> & InNames)
```

[Разбор связанной реализации](symbols-0097.md#sym-96620)

<a id="sym-96736"></a>

## USkeletalMeshBackedDynamicMeshComponent::DuplicateMorphTargetsDirect

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 152 · prototype

```
TArray<FName> USkeletalMeshBackedDynamicMeshComponent::DuplicateMorphTargetsDirect(FDynamicMesh3 & Mesh,const TArray<FName> & InNames)
```

[Разбор связанной реализации](symbols-0097.md#sym-96623)

<a id="sym-96737"></a>

## USkeletalMeshBackedDynamicMeshComponent::MirrorMorphTargetsDirect

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 153 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::MirrorMorphTargetsDirect(FDynamicMesh3 & Mesh,const TArray<FName> & InNames)
```

[Разбор связанной реализации](symbols-0097.md#sym-96626)

<a id="sym-96738"></a>

## USkeletalMeshBackedDynamicMeshComponent::FlipMorphTargetsDirect

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 154 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::FlipMorphTargetsDirect(FDynamicMesh3 & Mesh,const TArray<FName> & InNames)
```

[Разбор связанной реализации](symbols-0097.md#sym-96629)

<a id="sym-96739"></a>

## USkeletalMeshBackedDynamicMeshComponent::MergeMorphTargetsDirect

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 155 · prototype

```
FName USkeletalMeshBackedDynamicMeshComponent::MergeMorphTargetsDirect(FDynamicMesh3 & Mesh,const TArray<FName> & InNames)
```

[Разбор связанной реализации](symbols-0097.md#sym-96635)

<a id="sym-96740"></a>

## USkeletalMeshBackedDynamicMeshComponent::ApplyWeightToMorphTargetDirect

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 156 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::ApplyWeightToMorphTargetDirect(FDynamicMesh3 & Mesh,FName InName,float InWeight)
```

[Разбор связанной реализации](symbols-0097.md#sym-96639)

<a id="sym-96741"></a>

## USkeletalMeshBackedDynamicMeshComponent::GetMeshCopy

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 158 · prototype

```
TSharedPtr<FDynamicMesh3> USkeletalMeshBackedDynamicMeshComponent::GetMeshCopy()
```

[Разбор связанной реализации](symbols-0097.md#sym-96654)

<a id="sym-96742"></a>

## USkeletalMeshBackedDynamicMeshComponent::MarkDirtyDirect

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 159 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::MarkDirtyDirect()
```

[Разбор связанной реализации](symbols-0097.md#sym-96656)

<a id="sym-96743"></a>

## USkeletalMeshBackedDynamicMeshComponent::MarkBaseGeometryDirtyDirect

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 160 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::MarkBaseGeometryDirtyDirect()
```

[Разбор связанной реализации](symbols-0097.md#sym-96657)

<a id="sym-96744"></a>

## USkeletalMeshBackedDynamicMeshComponent::OnTransactionStateChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 194 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::OnTransactionStateChanged(const FTransactionContext & Context,ETransactionStateEventType EventType)
```

[Разбор связанной реализации](symbols-0097.md#sym-96650)

Комментарий исходника

```
Fires pending change events when the containing transaction settles (forward commit,
undo/redo replay, or cancel). Replaces the previous Tick-driven flush so observers
see a coherent post-transaction state before subsequent code reads it.
```

<a id="sym-96745"></a>

## USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::FTrackerChange

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 203 · prototype

```
USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::FTrackerChange(USkeletalMeshBackedDynamicMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-0097.md#sym-96660)

<a id="sym-96746"></a>

## USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::ToString

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 204 · prototype

```
FString USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::ToString() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96661)

<a id="sym-96747"></a>

## USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::Apply

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 205 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0097.md#sym-96662)

<a id="sym-96748"></a>

## USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::Revert

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 206 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0097.md#sym-96663)

<a id="sym-96749"></a>

## USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::Close

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 207 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::Close(USkeletalMeshBackedDynamicMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-0097.md#sym-96665)

<a id="sym-96750"></a>

## USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::ShouldEnqueueMeshChangedEvent

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 209 · prototype

```
bool USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::ShouldEnqueueMeshChangedEvent() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96666)

<a id="sym-96751"></a>

## USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::ShouldEnqueueSkeletonChangedEvent

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 210 · prototype

```
bool USkeletalMeshBackedDynamicMeshComponent::FTrackerChange::ShouldEnqueueSkeletonChangedEvent() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96667)

<a id="sym-96752"></a>

## USkeletalMeshBackedDynamicMeshComponent::FChangeScope::FChangeScope

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 217 · prototype

```
USkeletalMeshBackedDynamicMeshComponent::FChangeScope::FChangeScope(USkeletalMeshBackedDynamicMeshComponent * InComponent,bool bInRecordMeshChange=true)
```

[Разбор связанной реализации](symbols-0097.md#sym-96668)

<a id="sym-96753"></a>

## USkeletalMeshBackedDynamicMeshComponent::FChangeScope::~FChangeScope

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 218 · prototype

```
USkeletalMeshBackedDynamicMeshComponent::FChangeScope::~FChangeScope()
```

[Разбор связанной реализации](symbols-0097.md#sym-96669)

<a id="sym-96754"></a>

## USkeletalMeshBackedDynamicMeshComponent::FChangeScope::MarkAsCommitChange

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 220 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::FChangeScope::MarkAsCommitChange()
```

[Разбор связанной реализации](symbols-0097.md#sym-96664)

<a id="sym-96755"></a>

## USkeletalMeshBackedDynamicMeshComponent::FTrackerChangeScope::FTrackerChangeScope

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 236 · function

```
USkeletalMeshBackedDynamicMeshComponent::FTrackerChangeScope::FTrackerChangeScope(USkeletalMeshBackedDynamicMeshComponent * InComponent)
```

AST · строки 236–236

```
236 Инициализирует — : FChangeScope(InComponent, false)
236 Пустое тело функции.
```

<a id="sym-96756"></a>

## USkeletalMeshBackedDynamicMeshComponent::UpdateSymmetryIfNeeded

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 247 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::UpdateSymmetryIfNeeded()
```

[Разбор связанной реализации](symbols-0097.md#sym-96673)

<a id="sym-96757"></a>

## USkeletalMeshBackedDynamicMeshComponent::UpdateGroupTopologyIfNeeded

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Components/SKMBackedDynaMeshComponent.h, строка 252 · prototype

```
void USkeletalMeshBackedDynamicMeshComponent::UpdateGroupTopologyIfNeeded()
```

[Разбор связанной реализации](symbols-0097.md#sym-96671)

<a id="sym-96758"></a>

## UE::SkeletalMeshModelingTools::FSKMMTMirroringPropertiesAxisCustomization::MakeInstance

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SKMMTMirroringPropertiesAxisCustomization.cpp, строка 13 · function

```
TSharedRef<IPropertyTypeCustomization> UE::SkeletalMeshModelingTools::FSKMMTMirroringPropertiesAxisCustomization::MakeInstance()
```

AST · строки 13–16

```
15 Возвращает MakeShared<FSKMMTMirroringPropertiesAxisCustomization>()
```

<a id="sym-96759"></a>

## UE::SkeletalMeshModelingTools::FSKMMTMirroringPropertiesAxisCustomization::CustomizeHeader

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SKMMTMirroringPropertiesAxisCustomization.cpp, строка 18 · function

```
void UE::SkeletalMeshModelingTools::FSKMMTMirroringPropertiesAxisCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 18–23

```
22 Пустое тело функции.
```

<a id="sym-96760"></a>

## UE::SkeletalMeshModelingTools::FSKMMTMirroringPropertiesAxisCustomization::CustomizeChildren

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SKMMTMirroringPropertiesAxisCustomization.cpp, строка 25 · function

```
void UE::SkeletalMeshModelingTools::FSKMMTMirroringPropertiesAxisCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 25–94

```
30 Объявляет — TArray<UObject*> OuterObjects;
31 Вызывает InStructPropertyHandle->GetOuterObjects(OuterObjects)
33 Объявляет — const bool bValid = OuterObjects.Num() == 1 && OuterObjects[0] && OuterObjects[0]->GetClass() == UMirroringProperties::StaticClass();
34 Если (!ensureMsgf(bValid, TEXT("Unexpected unexpected objects wheen trying to customize the Mirroring Properties' Mirroring Axis")))
36   Завершает вызов без значения
38 Объявляет — const TWeakObjectPtr<UMirroringProperties> WeakMirroringProperties = CastChecked<UMirroringProperties>(OuterObjects[0]);
40 Объявляет — const TAttribute<EVisibility> VisibilityAttribute = TAttribute<EVisibility>::CreateLambda([WeakMirroringProperties]() { const bool bVisible = WeakMirroringProperties.IsValid() && WeakMirroringProperties->ParentTool.IsValid() && WeakMirroringProperties->ParentTool->GetOperation() != EEditingOperation::Create; return bVisible ? EVisibility::Visible : EVisibility::Hidden; });
50 Объявляет — const TAttribute<bool> EnabledAttribute = TAttribute<bool>::CreateLambda([WeakMirroringProperties]() { return WeakMirroringProperties.IsValid() && WeakMirroringProperties->ParentTool.IsValid() && !WeakMirroringProperties->ParentTool->GetSelection().IsEmpty() && WeakMirroringProperties->ParentTool->GetOperation() != EEditingOperation::Parent; });
59 Объявляет — uint32 NumChildren = 0;
60 Вызывает InStructPropertyHandle->GetNumChildren(NumChildren)
62 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ChildIndex++)
64   Если (const TSharedPtr<IPropertyHandle> ChildProperty = InStructPropertyHandle->GetChildHandle(ChildIndex))
66     Объявляет — const FProperty* Property = ChildProperty->GetProperty();
67     Объявляет — const FName PropertyName = Property ? Property->GetFName() : NAME_None;
69     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FMirrorOptions, MirrorAxis))
71       Операция — StructBuilder.AddCustomRow(ChildProperty->GetPropertyDisplayName()) .NameContent() [ ChildProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SSKMEnumPropertyComboBox<EAxis::Type>, ChildProperty.ToSharedRef()) .ExcludedEnumerators({ EAxis::None }) .Visibility(VisibilityAttribute) .IsEnabled(EnabledAttribute) ] .ExtensionContent() [ ChildProperty->CreateDefaultPropertyButtonWidgets() ]
88     Иначе
90       Вызывает StructBuilder.AddProperty(ChildProperty.ToSharedRef())
```

<a id="sym-96761"></a>

## UE::SkeletalMeshModelingTools::FSKMMTMirroringPropertiesAxisCustomization::CustomizeChildren::__anone8762fbd0102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SKMMTMirroringPropertiesAxisCustomization.cpp, строка 41 · function

```
UE::SkeletalMeshModelingTools::FSKMMTMirroringPropertiesAxisCustomization::CustomizeChildren::__anone8762fbd0102()
```

Лямбда AST · строки 41–48

```
40 Захват лямбды — [WeakMirroringProperties]
42 Объявляет — const bool bVisible = WeakMirroringProperties.IsValid() && WeakMirroringProperties->ParentTool.IsValid() && WeakMirroringProperties->ParentTool->GetOperation() != EEditingOperation::Create;
47 Возвращает bVisible ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-96762"></a>

## UE::SkeletalMeshModelingTools::FSKMMTMirroringPropertiesAxisCustomization::CustomizeChildren::__anone8762fbd0202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SKMMTMirroringPropertiesAxisCustomization.cpp, строка 51 · function

```
UE::SkeletalMeshModelingTools::FSKMMTMirroringPropertiesAxisCustomization::CustomizeChildren::__anone8762fbd0202()
```

Лямбда AST · строки 51–57

```
50 Захват лямбды — [WeakMirroringProperties]
52 Возвращает WeakMirroringProperties.IsValid() && WeakMirroringProperties->ParentTool.IsValid() && !WeakMirroringProperties->ParentTool->GetSelection().IsEmpty() && WeakMirroringProperties->ParentTool->GetOperation() != EEditingOperation::Parent
```

<a id="sym-96763"></a>

## UE::SkeletalMeshModelingTools::FSKMMTMirroringPropertiesAxisCustomization::MakeInstance

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SKMMTMirroringPropertiesAxisCustomization.h, строка 15 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::SkeletalMeshModelingTools::FSKMMTMirroringPropertiesAxisCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0097.md#sym-96758)

Комментарий исходника

```
Creates an instance of this property type customization
```

<a id="sym-96764"></a>

## UE::SkeletalMeshModelingTools::FSKMMTMirroringPropertiesAxisCustomization::CustomizeHeader

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SKMMTMirroringPropertiesAxisCustomization.h, строка 19 · prototype

```
void UE::SkeletalMeshModelingTools::FSKMMTMirroringPropertiesAxisCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0097.md#sym-96759)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization interface
```

<a id="sym-96765"></a>

## UE::SkeletalMeshModelingTools::FSKMMTMirroringPropertiesAxisCustomization::CustomizeChildren

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SKMMTMirroringPropertiesAxisCustomization.h, строка 20 · prototype

```
void UE::SkeletalMeshModelingTools::FSKMMTMirroringPropertiesAxisCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0097.md#sym-96760)

<a id="sym-96766"></a>

## UE::SkeletalMeshModelingTools::FSKMMTOrientPropertiesAxisCustomization::MakeInstance

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SKMMTOrientPropertiesAxisCustomization.cpp, строка 13 · function

```
TSharedRef<IPropertyTypeCustomization> UE::SkeletalMeshModelingTools::FSKMMTOrientPropertiesAxisCustomization::MakeInstance()
```

AST · строки 13–16

```
15 Возвращает MakeShared<FSKMMTOrientPropertiesAxisCustomization>()
```

<a id="sym-96767"></a>

## UE::SkeletalMeshModelingTools::FSKMMTOrientPropertiesAxisCustomization::CustomizeHeader

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SKMMTOrientPropertiesAxisCustomization.cpp, строка 18 · function

```
void UE::SkeletalMeshModelingTools::FSKMMTOrientPropertiesAxisCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 18–23

```
22 Пустое тело функции.
```

<a id="sym-96768"></a>

## UE::SkeletalMeshModelingTools::FSKMMTOrientPropertiesAxisCustomization::CustomizeChildren

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SKMMTOrientPropertiesAxisCustomization.cpp, строка 25 · function

```
void UE::SkeletalMeshModelingTools::FSKMMTOrientPropertiesAxisCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 25–98

```
30 Объявляет — TArray<UObject*> OuterObjects;
31 Вызывает InStructPropertyHandle->GetOuterObjects(OuterObjects)
33 Объявляет — const bool bValid = OuterObjects.Num() == 1 && OuterObjects[0] && OuterObjects[0]->GetClass() == UOrientingProperties::StaticClass();
34 Если (!ensureMsgf(bValid, TEXT("Unexpected unexpected objects wheen trying to customize the Orient Properties' Orient Axis")))
36   Завершает вызов без значения
38 Объявляет — const TWeakObjectPtr<UOrientingProperties> WeakOrientProperties = CastChecked<UOrientingProperties>(OuterObjects[0]);
40 Объявляет — const TAttribute<EVisibility> VisibilityAttribute = TAttribute<EVisibility>::CreateLambda([WeakOrientProperties]() { const bool bVisible = WeakOrientProperties.IsValid() && WeakOrientProperties->ParentTool.IsValid() && WeakOrientProperties->ParentTool->GetOperation() != EEditingOperation::Create; return bVisible ? EVisibility::Visible : EVisibility::Hidden; });
50 Объявляет — const TAttribute<bool> EnabledAttribute = TAttribute<bool>::CreateLambda([WeakOrientProperties]() { return WeakOrientProperties.IsValid() && WeakOrientProperties->ParentTool.IsValid() && !WeakOrientProperties->ParentTool->GetSelection().IsEmpty() && WeakOrientProperties->ParentTool->GetOperation() != EEditingOperation::Parent; });
59 Объявляет — uint32 NumChildren = 0;
60 Вызывает InStructPropertyHandle->GetNumChildren(NumChildren)
62 Объявляет — const TSharedPtr<IPropertyHandle> PrimaryOrientAxisProperty = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOrientOptions, Primary));
63 Объявляет — const TSharedPtr<IPropertyHandle> SecondaryOrientAxisProperty = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOrientOptions, Secondary));
65 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ChildIndex++)
67   Если (const TSharedPtr<IPropertyHandle> ChildProperty = InStructPropertyHandle->GetChildHandle(ChildIndex))
69     Объявляет — const FProperty* Property = ChildProperty->GetProperty();
70     Объявляет — const FName PropertyName = Property ? Property->GetFName() : NAME_None;
72     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FOrientOptions, Primary) || PropertyName == GET_MEMBER_NAME_CHECKED(FOrientOptions, Secondary))
75       Операция — StructBuilder.AddCustomRow(ChildProperty->GetPropertyDisplayName()) .NameContent() [ ChildProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SSKMEnumPropertyComboBox<EOrientAxis>, ChildProperty.ToSharedRef()) .ExcludedEnumerators({ EOrientAxis::None }) .Visibility(VisibilityAttribute) .IsEnabled(EnabledAttribute) ] .ExtensionContent() [ ChildProperty->CreateDefaultPropertyButtonWidgets() ]
92     Иначе
94       Вызывает StructBuilder.AddProperty(ChildProperty.ToSharedRef())
```

<a id="sym-96769"></a>

## UE::SkeletalMeshModelingTools::FSKMMTOrientPropertiesAxisCustomization::CustomizeChildren::__anonfbf7f3550102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SKMMTOrientPropertiesAxisCustomization.cpp, строка 41 · function

```
UE::SkeletalMeshModelingTools::FSKMMTOrientPropertiesAxisCustomization::CustomizeChildren::__anonfbf7f3550102()
```

Лямбда AST · строки 41–48

```
40 Захват лямбды — [WeakOrientProperties]
42 Объявляет — const bool bVisible = WeakOrientProperties.IsValid() && WeakOrientProperties->ParentTool.IsValid() && WeakOrientProperties->ParentTool->GetOperation() != EEditingOperation::Create;
47 Возвращает bVisible ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-96770"></a>

## UE::SkeletalMeshModelingTools::FSKMMTOrientPropertiesAxisCustomization::CustomizeChildren::__anonfbf7f3550202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SKMMTOrientPropertiesAxisCustomization.cpp, строка 51 · function

```
UE::SkeletalMeshModelingTools::FSKMMTOrientPropertiesAxisCustomization::CustomizeChildren::__anonfbf7f3550202()
```

Лямбда AST · строки 51–57

```
50 Захват лямбды — [WeakOrientProperties]
52 Возвращает WeakOrientProperties.IsValid() && WeakOrientProperties->ParentTool.IsValid() && !WeakOrientProperties->ParentTool->GetSelection().IsEmpty() && WeakOrientProperties->ParentTool->GetOperation() != EEditingOperation::Parent
```

<a id="sym-96771"></a>

## UE::SkeletalMeshModelingTools::FSKMMTOrientPropertiesAxisCustomization::MakeInstance

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SKMMTOrientPropertiesAxisCustomization.h, строка 15 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::SkeletalMeshModelingTools::FSKMMTOrientPropertiesAxisCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0097.md#sym-96766)

Комментарий исходника

```
Creates an instance of this property type customization
```

<a id="sym-96772"></a>

## UE::SkeletalMeshModelingTools::FSKMMTOrientPropertiesAxisCustomization::CustomizeHeader

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SKMMTOrientPropertiesAxisCustomization.h, строка 19 · prototype

```
void UE::SkeletalMeshModelingTools::FSKMMTOrientPropertiesAxisCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0097.md#sym-96767)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization interface
```

<a id="sym-96773"></a>

## UE::SkeletalMeshModelingTools::FSKMMTOrientPropertiesAxisCustomization::CustomizeChildren

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SKMMTOrientPropertiesAxisCustomization.h, строка 20 · prototype

```
void UE::SkeletalMeshModelingTools::FSKMMTOrientPropertiesAxisCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0097.md#sym-96768)

<a id="sym-96774"></a>

## FSkeletonEditingPropertiesDetailCustomization::MakeInstance

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 21 · function

```
TSharedRef<IDetailCustomization> FSkeletonEditingPropertiesDetailCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSkeletonEditingPropertiesDetailCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает MakeShareable(new FSkeletonEditingPropertiesDetailCustomization)
```

<a id="sym-96775"></a>

## ISkeletonEditingPropertiesDetailCustomization::GetCreationVisibility

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 26 · function

```
TAttribute<EVisibility> ISkeletonEditingPropertiesDetailCustomization::GetCreationVisibility() const
```

AST · строки 26–36

```
28 Возвращает TAttribute<EVisibility>::CreateLambda([this]() { if (!Tool.IsValid()) { return EVisibility::Hidden; } return Tool->GetOperation() == EEditingOperation::Create ? EVisibility::Visible : EVisibility::Hidden; })
```

<a id="sym-96776"></a>

## ISkeletonEditingPropertiesDetailCustomization::GetCreationVisibility::__anonb4774e750102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 29 · function

```
ISkeletonEditingPropertiesDetailCustomization::GetCreationVisibility::__anonb4774e750102()
```

Лямбда AST · строки 29–35

```
28 Захват лямбды — [this]
30 Если (!Tool.IsValid())
32   Возвращает EVisibility::Hidden
34 Возвращает Tool->GetOperation() == EEditingOperation::Create ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-96777"></a>

## ISkeletonEditingPropertiesDetailCustomization::GetEditionVisibility

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 38 · function

```
TAttribute<EVisibility> ISkeletonEditingPropertiesDetailCustomization::GetEditionVisibility() const
```

AST · строки 38–48

```
40 Возвращает TAttribute<EVisibility>::CreateLambda([this]() { if (!Tool.IsValid()) { return EVisibility::Hidden; } return Tool->GetOperation() == EEditingOperation::Create ? EVisibility::Hidden : EVisibility::Visible; })
```

<a id="sym-96778"></a>

## ISkeletonEditingPropertiesDetailCustomization::GetEditionVisibility::__anonb4774e750202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 41 · function

```
ISkeletonEditingPropertiesDetailCustomization::GetEditionVisibility::__anonb4774e750202()
```

Лямбда AST · строки 41–47

```
40 Захват лямбды — [this]
42 Если (!Tool.IsValid())
44   Возвращает EVisibility::Hidden
46 Возвращает Tool->GetOperation() == EEditingOperation::Create ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-96779"></a>

## ISkeletonEditingPropertiesDetailCustomization::IsEnabledBySelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 50 · function

```
TAttribute<bool> ISkeletonEditingPropertiesDetailCustomization::IsEnabledBySelection() const
```

AST · строки 50–60

```
52 Возвращает TAttribute<bool>::CreateLambda([this]() { if (!Tool.IsValid()) { return false; } return !Tool->GetSelection().IsEmpty() && Tool->GetOperation() != EEditingOperation::Parent; })
```

<a id="sym-96780"></a>

## ISkeletonEditingPropertiesDetailCustomization::IsEnabledBySelection::__anonb4774e750302

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 53 · function

```
ISkeletonEditingPropertiesDetailCustomization::IsEnabledBySelection::__anonb4774e750302()
```

Лямбда AST · строки 53–59

```
52 Захват лямбды — [this]
54 Если (!Tool.IsValid())
56   Возвращает false
58 Возвращает !Tool->GetSelection().IsEmpty() && Tool->GetOperation() != EEditingOperation::Parent
```

<a id="sym-96781"></a>

## ISkeletonEditingPropertiesDetailCustomization::UpdateProperties

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 62 · function

```
void ISkeletonEditingPropertiesDetailCustomization::UpdateProperties(IDetailLayoutBuilder & DetailBuilder,const TAttribute<EVisibility> & InVisibility,const TAttribute<bool> & InEnabled) const
```

AST · строки 62–79

```
67 Перебор — for (const FName& PropName: GetProperties())
69   Объявляет — const TSharedRef<IPropertyHandle> Handle = DetailBuilder.GetProperty(PropName);
70   Если (IDetailPropertyRow* Row = DetailBuilder.EditDefaultProperty(Handle))
72     Вызывает Row->Visibility(InVisibility)
73     Если (InEnabled.IsSet())
75       Вызывает Row->IsEnabled(InEnabled)
```

<a id="sym-96782"></a>

## FSkeletonEditingPropertiesDetailCustomization::CustomizeDetails

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 81 · function

```
void FSkeletonEditingPropertiesDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 81–183

```
83 Объявляет — const TWeakObjectPtr<USkeletonEditingProperties> Properties = GetCustomizedObject<USkeletonEditingProperties>(DetailBuilder);
84 Если (!GetParentTool(Properties).IsValid())
86   Завершает вызов без значения
89 Вызывает RelativeArray.Init(true, 4)
91 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(TEXT("Details"));
92 Объявляет — const TSharedRef<IPropertyHandle> NodePropHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USkeletonEditingProperties, Name));
93 Если (NodePropHandle->IsValidHandle())
95   Объявляет — TSharedRef<SWidget> ValueWidget = NodePropHandle->CreatePropertyValueWidget();
96   Вызывает ValueWidget->SetEnabled(TAttribute<bool>::Create([this]{ return !Tool->GetSelection().IsEmpty(); }))
97   Объявляет — static const FText MultiValues = LOCTEXT("MultipleValues", "Multiple Values");
99   Операция — DetailBuilder.AddPropertyToCategory(NodePropHandle) .CustomWidget() .NameContent() [ NodePropHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SEditableTextBox) .Font(FAppStyle::GetFontStyle( TEXT( "PropertyWindow.NormalFont" ) )) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(false) .SelectAllTextOnCommit(true) .Text_Lambda([this]() { const TArray<FName>& Bones = Tool->GetSelection(); if (Bones.Num() == 0) { return FText::FromName(NAME_None); } if (Bones.Num() == 1) { return FText::FromName(Bones[0]); } return MultiValues; }) .OnTextCommitted_Lambda([this, NodePropHandle](const FText& NewText, ETextCommit::Type InCommitType) { if (InCommitType == ETextCommit::OnCleared || NewText.EqualTo(MultiValues)) { return; } FText CurrentText; NodePropHandle->GetValueAsFormattedText(CurrentText); if (!NewText.ToString().Equals(CurrentText.ToString(), ESearchCase::CaseSensitive)) { NodePropHandle->SetValueFromFormattedString(NewText.ToString()); } }) .IsEnabled_Lambda([this] { return !Tool->GetSelection().IsEmpty(); }) ]
141 Объявляет — SAdvancedTransformInputBox<FTransform>::FArguments TransformWidgetArgs = SAdvancedTransformInputBox<FTransform>::FArguments() .IsEnabled(true) .DisplayRelativeWorld(true) .Font(IDetailLayoutBuilder::GetDetailFont()) .DisplayScaleLock(false) .AllowEditRotationRepresentation(false);
148 Вызывает TransformWidgetArgs .OnGetIsComponentRelative_Lambda( [this](ESlateTransformComponent::Type InComponent) { return RelativeArray[InComponent]; }) .OnIsComponentRelativeChanged_Lambda( [this](ESlateTransformComponent::Type InComponent, bool bIsRelative) { RelativeArray[InComponent] = bIsRelative; })
159 Вызывает CustomizeValueGet(TransformWidgetArgs)
162 Вызывает CustomizeValueSet(TransformWidgetArgs)
164 Вызывает CustomizeClipboard(TransformWidgetArgs)
166 Вызывает TransformWidgetArgs .IsEnabled_Lambda([this]() { return !Tool->GetSelection().IsEmpty(); })
172 Вызывает SAdvancedTransformInputBox<FTransform>::ConstructGroupedTransformRows( CategoryBuilder, LOCTEXT("ReferenceTransform", "Transform"), LOCTEXT("ReferenceBoneTransformTooltip", "The reference transform of the bone"), TransformWidgetArgs)
178 Объявляет — const TSharedRef<IPropertyHandle> Handle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USkeletonEditingProperties, bUpdateChildren));
179 Если (IDetailPropertyRow* Row = DetailBuilder.EditDefaultProperty(Handle))
181   Вызывает Row->IsEnabled(IsEnabledBySelection())
```

<a id="sym-96783"></a>

## FSkeletonEditingPropertiesDetailCustomization::CustomizeDetails::__anonb4774e750402

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 96 · function

```
FSkeletonEditingPropertiesDetailCustomization::CustomizeDetails::__anonb4774e750402
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — [this]
96 Возвращает !Tool->GetSelection().IsEmpty()
```

<a id="sym-96784"></a>

## FSkeletonEditingPropertiesDetailCustomization::CustomizeDetails::__anonb4774e750502

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 113 · function

```
FSkeletonEditingPropertiesDetailCustomization::CustomizeDetails::__anonb4774e750502()
```

Лямбда AST · строки 113–124

```
112 Захват лямбды — [this]
114 Объявляет — const TArray<FName>& Bones = Tool->GetSelection();
115 Если (Bones.Num() == 0)
117   Возвращает FText::FromName(NAME_None)
119 Если (Bones.Num() == 1)
121   Возвращает FText::FromName(Bones[0])
123 Возвращает MultiValues
```

<a id="sym-96785"></a>

## FSkeletonEditingPropertiesDetailCustomization::CustomizeDetails::__anonb4774e750602

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 126 · function

```
FSkeletonEditingPropertiesDetailCustomization::CustomizeDetails::__anonb4774e750602(const FText& NewText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 126–136

```
125 Захват лямбды — [this, NodePropHandle]
127 Если (InCommitType == ETextCommit::OnCleared || NewText.EqualTo(MultiValues))
129   Завершает вызов без значения
131 Объявляет — FText CurrentText;
131 Вызывает NodePropHandle->GetValueAsFormattedText(CurrentText)
132 Если (!NewText.ToString().Equals(CurrentText.ToString(), ESearchCase::CaseSensitive))
134   Вызывает NodePropHandle->SetValueFromFormattedString(NewText.ToString())
```

<a id="sym-96786"></a>

## FSkeletonEditingPropertiesDetailCustomization::CustomizeDetails::__anonb4774e750702

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 137 · function

```
FSkeletonEditingPropertiesDetailCustomization::CustomizeDetails::__anonb4774e750702
```

Лямбда AST · строки 137–137

```
137 Захват лямбды — [this]
137 Возвращает !Tool->GetSelection().IsEmpty()
```

<a id="sym-96787"></a>

## FSkeletonEditingPropertiesDetailCustomization::CustomizeDetails::__anonb4774e750802

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 150 · function

```
FSkeletonEditingPropertiesDetailCustomization::CustomizeDetails::__anonb4774e750802(ESlateTransformComponent::Type InComponent)
```

Лямбда AST · строки 150–152

```
149 Захват лямбды — [this]
151 Возвращает RelativeArray[InComponent]
```

<a id="sym-96788"></a>

## FSkeletonEditingPropertiesDetailCustomization::CustomizeDetails::__anonb4774e750902

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 154 · function

```
FSkeletonEditingPropertiesDetailCustomization::CustomizeDetails::__anonb4774e750902(ESlateTransformComponent::Type InComponent, bool bIsRelative)
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — [this]
155 Записывает в RelativeArray[InComponent] значение bIsRelative
```

<a id="sym-96789"></a>

## FSkeletonEditingPropertiesDetailCustomization::CustomizeDetails::__anonb4774e750a02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 168 · function

```
FSkeletonEditingPropertiesDetailCustomization::CustomizeDetails::__anonb4774e750a02()
```

Лямбда AST · строки 168–170

```
167 Захват лямбды — [this]
169 Возвращает !Tool->GetSelection().IsEmpty()
```

<a id="sym-96790"></a>

## FSkeletonEditingPropertiesDetailCustomization::GetProperties

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 185 · function

```
const TArray<FName> & FSkeletonEditingPropertiesDetailCustomization::GetProperties() const
```

Границы Ctags · строки 185–193

```
187 Объявляет — static const TArray< FName > Properties( { GET_MEMBER_NAME_CHECKED(USkeletonEditingProperties, Name), GET_MEMBER_NAME_CHECKED(USkeletonEditingProperties, bUpdateChildren) });
192 Возвращает Properties
```

<a id="sym-96791"></a>

## FSkeletonEditingPropertiesDetailCustomization::CustomizeValueGet

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 195 · function

```
void FSkeletonEditingPropertiesDetailCustomization::CustomizeValueGet(SAdvancedTransformInputBox<FTransform>::FArguments & InOutArgs)
```

AST · строки 195–283

```
197 Если (!Tool.IsValid())
199   Завершает вызов без значения
202 Объявляет — auto GetNumericValue = [this]( const FName InBoneName, ESlateTransformComponent::Type InComponent, ESlateRotationRepresentation::Type InRepresentation, ESlateTransformSubComponent::Type InSubComponent) { const bool bWorld = !RelativeArray[InComponent]; return SAdvancedTransformInputBox<FTransform>::GetNumericValueFromTransform( Tool->GetTransform(InBoneName, bWorld), InComponent, InRepresentation, InSubComponent); };
216 Вызывает InOutArgs.OnGetNumericValue_Lambda( [this, GetNumericValue]( ESlateTransformComponent::Type InComponent, ESlateRotationRepresentation::Type InRepresentation, ESlateTransformSubComponent::Type InSubComponent) { const TArray<FName>& Bones = Tool->GetSelection(); if (Bones.IsEmpty()) { return SAdvancedTransformInputBox<FTransform>::GetNumericValueFromTransform( FTransform::Identity, InComponent, InRepresentation, InSubComponent); } TOptional<FVector::FReal> Value = GetNumericValue(Bones[0], InComponent, InRepresentation, InSubComponent); if (Value) { for (int32 Index = 1; Index < Bones.Num(); Index++) { const TOptional<FVector::FReal> NextValue = GetNumericValue(Bones[Index], InComponent, InRepresentation, InSubComponent); if (NextValue) { if (!FMath::IsNearlyEqual(*Value, *NextValue)) { return TOptional<FVector::FReal>(); } } } } return Value; } )
246 Вызывает InOutArgs.DiffersFromDefault_Lambda([this](ESlateTransformComponent::Type InComponent) { const TArray<FName>& Bones = Tool->GetSelection(); for (const FName& BoneName: Bones) { const bool bWorld = !RelativeArray[InComponent]; const FTransform& Transform = Tool->GetTransform(BoneName, bWorld); switch (InComponent) { case ESlateTransformComponent::Location: if (!Transform.GetLocation().Equals(FVector::ZeroVector)) { return true; } break; case ESlateTransformComponent::Rotation: if(!Transform.GetRotation().Equals(FQuat::Identity)) { return true; } break; case ESlateTransformComponent::Scale: if(!Transform.GetScale3D().Equals(FVector::OneVector)) { return true; } break; default: if (!Transform.Equals(FTransform::Identity)) { return true; } break; } } return false; })
```

<a id="sym-96792"></a>

## FSkeletonEditingPropertiesDetailCustomization::CustomizeValueGet::__anonb4774e750b02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 207 · function

```
FSkeletonEditingPropertiesDetailCustomization::CustomizeValueGet::__anonb4774e750b02( const FName InBoneName, ESlateTransformComponent::Type InComponent, ESlateRotationRepresentation::Type InRepresentation, ESlateTransformSubComponent::Type InSubComponent)
```

Лямбда AST · строки 207–214

```
202 Захват лямбды — [this]
208 Объявляет — const bool bWorld = !RelativeArray[InComponent];
209 Возвращает SAdvancedTransformInputBox<FTransform>::GetNumericValueFromTransform( Tool->GetTransform(InBoneName, bWorld), InComponent, InRepresentation, InSubComponent)
```

<a id="sym-96793"></a>

## FSkeletonEditingPropertiesDetailCustomization::CustomizeValueGet::__anonb4774e750c02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 220 · function

```
FSkeletonEditingPropertiesDetailCustomization::CustomizeValueGet::__anonb4774e750c02( ESlateTransformComponent::Type InComponent, ESlateRotationRepresentation::Type InRepresentation, ESlateTransformSubComponent::Type InSubComponent)
```

Лямбда AST · строки 220–244

```
216 Захват лямбды — [this, GetNumericValue]
221 Объявляет — const TArray<FName>& Bones = Tool->GetSelection();
222 Если (Bones.IsEmpty())
224   Возвращает SAdvancedTransformInputBox<FTransform>::GetNumericValueFromTransform( FTransform::Identity, InComponent, InRepresentation, InSubComponent)
228 Объявляет — TOptional<FVector::FReal> Value = GetNumericValue(Bones[0], InComponent, InRepresentation, InSubComponent);
229 Если (Value)
231   Цикл — for (int32 Index = 1; Index < Bones.Num(); Index++)
233     Объявляет — const TOptional<FVector::FReal> NextValue = GetNumericValue(Bones[Index], InComponent, InRepresentation, InSubComponent);
234     Если (NextValue)
236       Если (!FMath::IsNearlyEqual(*Value, *NextValue))
238         Возвращает TOptional<FVector::FReal>()
243 Возвращает Value
```

<a id="sym-96794"></a>

## FSkeletonEditingPropertiesDetailCustomization::CustomizeValueGet::__anonb4774e750d02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 247 · function

```
FSkeletonEditingPropertiesDetailCustomization::CustomizeValueGet::__anonb4774e750d02(ESlateTransformComponent::Type InComponent)
```

Лямбда AST · строки 247–282

```
246 Захват лямбды — [this]
248 Объявляет — const TArray<FName>& Bones = Tool->GetSelection();
249 Перебор — for (const FName& BoneName: Bones)
251   Объявляет — const bool bWorld = !RelativeArray[InComponent];
252   Объявляет — const FTransform& Transform = Tool->GetTransform(BoneName, bWorld);
253   Выбор ветви — switch (InComponent)
255     Ветка ESlateTransformComponent::Location
256       Если (!Transform.GetLocation().Equals(FVector::ZeroVector))
258         Возвращает true
260       Выходит из ближайшего цикла или switch — break;
261     Ветка ESlateTransformComponent::Rotation
262       Если (!Transform.GetRotation().Equals(FQuat::Identity))
264         Возвращает true
266       Выходит из ближайшего цикла или switch — break;
267     Ветка ESlateTransformComponent::Scale
268       Если (!Transform.GetScale3D().Equals(FVector::OneVector))
270         Возвращает true
272       Выходит из ближайшего цикла или switch — break;
273     Ветка default
274       Если (!Transform.Equals(FTransform::Identity))
276         Возвращает true
278       Выходит из ближайшего цикла или switch — break;
281 Возвращает false
```

<a id="sym-96795"></a>

## FSkeletonEditingPropertiesDetailCustomization::CustomizeValueSet

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 285 · function

```
void FSkeletonEditingPropertiesDetailCustomization::CustomizeValueSet(SAdvancedTransformInputBox<FTransform>::FArguments & InOutArgs)
```

AST · строки 285–467

```
287 Если (!Tool.IsValid())
289   Завершает вызов без значения
292 Объявляет — auto PrepareNumericValueChanged = [this]( const FName InBoneName, ESlateTransformComponent::Type InComponent, ESlateRotationRepresentation::Type InRepresentation, ESlateTransformSubComponent::Type InSubComponent, FTransform::FReal InValue) { const bool bWorld = !RelativeArray[InComponent]; const FTransform& InTransform = Tool->GetTransform(InBoneName, bWorld); FTransform OutTransform = InTransform; SAdvancedTransformInputBox<FTransform>::ApplyNumericValueChange(OutTransform, InValue, InComponent, InRepresentation, InSubComponent); return MakeTuple(InTransform, OutTransform); };
305 Вызывает InOutArgs.OnNumericValueChanged_Lambda([this, PrepareNumericValueChanged]( ESlateTransformComponent::Type InComponent, ESlateRotationRepresentation::Type InRepresentation, ESlateTransformSubComponent::Type InSubComponent, FVector::FReal InValue) { const TArray<FName>& Bones = Tool->GetSelection(); TArray<FName> BonesToMove; BonesToMove.Reserve(Bones.Num()); TArray<FTransform> UpdatedTransforms; UpdatedTransforms.Reserve(Bones.Num()); FTransform CurrentTransform, UpdatedTransform; for (const FName& BoneName: Bones) { Tie(CurrentTransform, UpdatedTransform) = PrepareNumericValueChanged(BoneName, InComponent, InRepresentation, InSubComponent, InValue); if (!UpdatedTransform.Equals(CurrentTransform)) { BonesToMove.Add(BoneName); UpdatedTransforms.Add(UpdatedTransform); } } if (!BonesToMove.IsEmpty()) { if (!ActiveChange.IsValid()) { ActiveChange = MakeUnique<SkeletonEditingTool::FRefSkeletonChange>(Tool.Get()); } const bool bWorld = !RelativeArray[InComponent]; Tool->SetTransforms(BonesToMove, UpdatedTransforms, bWorld); } })
339 Вызывает InOutArgs.OnNumericValueCommitted_Lambda([this, PrepareNumericValueChanged]( ESlateTransformComponent::Type InComponent, ESlateRotationRepresentation::Type InRepresentation, ESlateTransformSubComponent::Type InSubComponent, FVector::FReal InValue, ETextCommit::Type InCommitType) { const TArray<FName>& Bones = Tool->GetSelection(); TArray<FName> BonesToMove; BonesToMove.Reserve(Bones.Num()); TArray<FTransform> UpdatedTransforms; UpdatedTransforms.Reserve(Bones.Num()); FTransform CurrentTransform, UpdatedTransform; for (const FName& BoneName: Bones) { Tie(CurrentTransform, UpdatedTransform) = PrepareNumericValueChanged(BoneName, InComponent, InRepresentation, InSubComponent, InValue); if (!UpdatedTransform.Equals(CurrentTransform)) { BonesToMove.Add(BoneName); UpdatedTransforms.Add(UpdatedTransform); } } if (!BonesToMove.IsEmpty()) { if (!ActiveChange.IsValid()) { ActiveChange = MakeUnique<SkeletonEditingTool::FRefSkeletonChange>(Tool.Get()); } const bool bWorld = !RelativeArray[InComponent]; Tool->SetTransforms(BonesToMove, UpdatedTransforms, bWorld); } if (ActiveChange.IsValid()) { // send transaction if (UInteractiveToolManager* ToolManager = Tool->GetToolManager()) { ActiveChange->StoreSkeleton(Tool.Get()); static const FText TransactionDesc = LOCTEXT("ChangeNumericValue", "Change Numeric Value"); ToolManager->BeginUndoTransaction(TransactionDesc); ToolManager->EmitObjectChange(Tool.Get(), MoveTemp(ActiveChange), TransactionDesc); ToolManager->EndUndoTransaction(); } ActiveChange.Reset(); } })
394 Объявляет — auto PrepareNumericValueReset = [this]( const FName InBoneName, ESlateTransformComponent::Type InComponent) { const bool bWorld = !RelativeArray[InComponent]; const FTransform& InTransform = Tool->GetTransform(InBoneName, bWorld); FTransform OutTransform = InTransform; switch (InComponent) { case ESlateTransformComponent::Location: OutTransform.SetLocation(FVector::ZeroVector); break; case ESlateTransformComponent::Rotation: OutTransform.SetRotation(FQuat::Identity); break; case ESlateTransformComponent::Scale: OutTransform.SetScale3D(FVector::OneVector); break; default: OutTransform = FTransform::Identity; break; } return MakeTuple(InTransform, OutTransform); };
419 Вызывает InOutArgs.OnResetToDefault_Lambda([this, PrepareNumericValueReset](ESlateTransformComponent::Type InComponent) { const TArray<FName>& Bones = Tool->GetSelection(); TArray<FName> BonesToMove; BonesToMove.Reserve(Bones.Num()); TArray<FTransform> UpdatedTransforms; UpdatedTransforms.Reserve(Bones.Num()); FTransform CurrentTransform, UpdatedTransform; for (const FName& BoneName: Bones) { Tie(CurrentTransform, UpdatedTransform) = PrepareNumericValueReset(BoneName, InComponent); if (!UpdatedTransform.Equals(CurrentTransform)) { BonesToMove.Add(BoneName); UpdatedTransforms.Add(UpdatedTransform); } } if (!BonesToMove.IsEmpty()) { if (!ActiveChange.IsValid()) { ActiveChange = MakeUnique<SkeletonEditingTool::FRefSkeletonChange>(Tool.Get()); } const bool bWorld = !RelativeArray[InComponent]; Tool->SetTransforms(BonesToMove, UpdatedTransforms, bWorld); } if (ActiveChange.IsValid()) { // send transaction if (UInteractiveToolManager* ToolManager = Tool->GetToolManager()) { ActiveChange->StoreSkeleton(Tool.Get()); static const FText TransactionDesc = LOCTEXT("ResetNumericValue", "Reset Numeric Value"); ToolManager->BeginUndoTransaction(TransactionDesc); ToolManager->EmitObjectChange(Tool.Get(), MoveTemp(ActiveChange), TransactionDesc); ToolManager->EndUndoTransaction(); } ActiveChange.Reset(); } })
```

<a id="sym-96796"></a>

## FSkeletonEditingPropertiesDetailCustomization::CustomizeValueSet::__anonb4774e750e02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 297 · function

```
FSkeletonEditingPropertiesDetailCustomization::CustomizeValueSet::__anonb4774e750e02( const FName InBoneName, ESlateTransformComponent::Type InComponent, ESlateRotationRepresentation::Type InRepresentation, ESlateTransformSubComponent::Type InSubComponent, FTransform::FReal InValue)
```

Лямбда AST · строки 297–303

```
292 Захват лямбды — [this]
298 Объявляет — const bool bWorld = !RelativeArray[InComponent];
299 Объявляет — const FTransform& InTransform = Tool->GetTransform(InBoneName, bWorld);
300 Объявляет — FTransform OutTransform = InTransform;
301 Вызывает SAdvancedTransformInputBox<FTransform>::ApplyNumericValueChange(OutTransform, InValue, InComponent, InRepresentation, InSubComponent)
302 Возвращает MakeTuple(InTransform, OutTransform)
```

<a id="sym-96797"></a>

## FSkeletonEditingPropertiesDetailCustomization::CustomizeValueSet::__anonb4774e750f02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 310 · function

```
FSkeletonEditingPropertiesDetailCustomization::CustomizeValueSet::__anonb4774e750f02( ESlateTransformComponent::Type InComponent, ESlateRotationRepresentation::Type InRepresentation, ESlateTransformSubComponent::Type InSubComponent, FVector::FReal InValue)
```

Лямбда AST · строки 310–337

```
305 Захват лямбды — [this, PrepareNumericValueChanged]
311 Объявляет — const TArray<FName>& Bones = Tool->GetSelection();
312 Объявляет — TArray<FName> BonesToMove;
312 Вызывает BonesToMove.Reserve(Bones.Num())
313 Объявляет — TArray<FTransform> UpdatedTransforms;
313 Вызывает UpdatedTransforms.Reserve(Bones.Num())
315 Объявляет — FTransform CurrentTransform, UpdatedTransform;
316 Перебор — for (const FName& BoneName: Bones)
318   Записывает в Tie(CurrentTransform, UpdatedTransform) значение PrepareNumericValueChanged(BoneName, InComponent, InRepresentation, InSubComponent, InValue)
320   Если (!UpdatedTransform.Equals(CurrentTransform))
322     Вызывает BonesToMove.Add(BoneName)
323     Вызывает UpdatedTransforms.Add(UpdatedTransform)
327 Если (!BonesToMove.IsEmpty())
329   Если (!ActiveChange.IsValid())
331     Записывает в ActiveChange значение MakeUnique<SkeletonEditingTool::FRefSkeletonChange>(Tool.Get())
334   Объявляет — const bool bWorld = !RelativeArray[InComponent];
335   Вызывает Tool->SetTransforms(BonesToMove, UpdatedTransforms, bWorld)
```

<a id="sym-96798"></a>

## FSkeletonEditingPropertiesDetailCustomization::CustomizeValueSet::__anonb4774e751002

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 345 · function

```
FSkeletonEditingPropertiesDetailCustomization::CustomizeValueSet::__anonb4774e751002( ESlateTransformComponent::Type InComponent, ESlateRotationRepresentation::Type InRepresentation, ESlateTransformSubComponent::Type InSubComponent, FVector::FReal InValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 345–392

```
339 Захват лямбды — [this, PrepareNumericValueChanged]
346 Объявляет — const TArray<FName>& Bones = Tool->GetSelection();
348 Объявляет — TArray<FName> BonesToMove;
349 Вызывает BonesToMove.Reserve(Bones.Num())
351 Объявляет — TArray<FTransform> UpdatedTransforms;
352 Вызывает UpdatedTransforms.Reserve(Bones.Num())
354 Объявляет — FTransform CurrentTransform, UpdatedTransform;
355 Перебор — for (const FName& BoneName: Bones)
357   Записывает в Tie(CurrentTransform, UpdatedTransform) значение PrepareNumericValueChanged(BoneName, InComponent, InRepresentation, InSubComponent, InValue)
359   Если (!UpdatedTransform.Equals(CurrentTransform))
361     Вызывает BonesToMove.Add(BoneName)
362     Вызывает UpdatedTransforms.Add(UpdatedTransform)
366 Если (!BonesToMove.IsEmpty())
368   Если (!ActiveChange.IsValid())
370     Записывает в ActiveChange значение MakeUnique<SkeletonEditingTool::FRefSkeletonChange>(Tool.Get())
373   Объявляет — const bool bWorld = !RelativeArray[InComponent];
374   Вызывает Tool->SetTransforms(BonesToMove, UpdatedTransforms, bWorld)
377 Если (ActiveChange.IsValid())
380   Если (UInteractiveToolManager* ToolManager = Tool->GetToolManager())
382     Вызывает ActiveChange->StoreSkeleton(Tool.Get())
384     Объявляет — static const FText TransactionDesc = LOCTEXT("ChangeNumericValue", "Change Numeric Value");
385     Вызывает ToolManager->BeginUndoTransaction(TransactionDesc)
386     Вызывает ToolManager->EmitObjectChange(Tool.Get(), MoveTemp(ActiveChange), TransactionDesc)
387     Вызывает ToolManager->EndUndoTransaction()
390   Вызывает ActiveChange.Reset()
```

<a id="sym-96799"></a>

## FSkeletonEditingPropertiesDetailCustomization::CustomizeValueSet::__anonb4774e751102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 395 · function

```
FSkeletonEditingPropertiesDetailCustomization::CustomizeValueSet::__anonb4774e751102( const FName InBoneName, ESlateTransformComponent::Type InComponent)
```

Лямбда AST · строки 395–417

```
394 Захват лямбды — [this]
396 Объявляет — const bool bWorld = !RelativeArray[InComponent];
397 Объявляет — const FTransform& InTransform = Tool->GetTransform(InBoneName, bWorld);
398 Объявляет — FTransform OutTransform = InTransform;
400 Выбор ветви — switch (InComponent)
402   Ветка ESlateTransformComponent::Location
403     Вызывает OutTransform.SetLocation(FVector::ZeroVector)
404     Выходит из ближайшего цикла или switch — break;
405   Ветка ESlateTransformComponent::Rotation
406     Вызывает OutTransform.SetRotation(FQuat::Identity)
407     Выходит из ближайшего цикла или switch — break;
408   Ветка ESlateTransformComponent::Scale
409     Вызывает OutTransform.SetScale3D(FVector::OneVector)
410     Выходит из ближайшего цикла или switch — break;
411   Ветка default
412     Записывает в OutTransform значение FTransform::Identity
413     Выходит из ближайшего цикла или switch — break;
416 Возвращает MakeTuple(InTransform, OutTransform)
```

<a id="sym-96800"></a>

## FSkeletonEditingPropertiesDetailCustomization::CustomizeValueSet::__anonb4774e751202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 420 · function

```
FSkeletonEditingPropertiesDetailCustomization::CustomizeValueSet::__anonb4774e751202(ESlateTransformComponent::Type InComponent)
```

Лямбда AST · строки 420–466

```
419 Захват лямбды — [this, PrepareNumericValueReset]
421 Объявляет — const TArray<FName>& Bones = Tool->GetSelection();
423 Объявляет — TArray<FName> BonesToMove;
424 Вызывает BonesToMove.Reserve(Bones.Num())
426 Объявляет — TArray<FTransform> UpdatedTransforms;
427 Вызывает UpdatedTransforms.Reserve(Bones.Num())
429 Объявляет — FTransform CurrentTransform, UpdatedTransform;
430 Перебор — for (const FName& BoneName: Bones)
432   Записывает в Tie(CurrentTransform, UpdatedTransform) значение PrepareNumericValueReset(BoneName, InComponent)
433   Если (!UpdatedTransform.Equals(CurrentTransform))
435     Вызывает BonesToMove.Add(BoneName)
436     Вызывает UpdatedTransforms.Add(UpdatedTransform)
440 Если (!BonesToMove.IsEmpty())
442   Если (!ActiveChange.IsValid())
444     Записывает в ActiveChange значение MakeUnique<SkeletonEditingTool::FRefSkeletonChange>(Tool.Get())
447   Объявляет — const bool bWorld = !RelativeArray[InComponent];
448   Вызывает Tool->SetTransforms(BonesToMove, UpdatedTransforms, bWorld)
451 Если (ActiveChange.IsValid())
454   Если (UInteractiveToolManager* ToolManager = Tool->GetToolManager())
456     Вызывает ActiveChange->StoreSkeleton(Tool.Get())
458     Объявляет — static const FText TransactionDesc = LOCTEXT("ResetNumericValue", "Reset Numeric Value");
459     Вызывает ToolManager->BeginUndoTransaction(TransactionDesc)
460     Вызывает ToolManager->EmitObjectChange(Tool.Get(), MoveTemp(ActiveChange), TransactionDesc)
461     Вызывает ToolManager->EndUndoTransaction()
464   Вызывает ActiveChange.Reset()
```

<a id="sym-96801"></a>

## FSkeletonEditingToolClipboardLocals::GetContentFromData

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 473 · function

```
void FSkeletonEditingToolClipboardLocals::GetContentFromData(const DataType & InData,FString & Content)
```

AST · строки 473–476

```
475 Вызывает TBaseStructure<DataType>::Get()->ExportText(Content, &InData, &InData, nullptr, PPF_None, nullptr)
```

<a id="sym-96802"></a>

## FSkeletonEditingToolClipboardLocals::FSkeletonEditingToolBoneErrorPipe::FSkeletonEditingToolBoneErrorPipe

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 483 · function

```
FSkeletonEditingToolClipboardLocals::FSkeletonEditingToolBoneErrorPipe::FSkeletonEditingToolBoneErrorPipe()
```

AST · строки 483–486

```
484 Инициализирует — : FOutputDevice() , NumErrors(0)
486 Пустое тело функции.
```

<a id="sym-96803"></a>

## FSkeletonEditingToolClipboardLocals::FSkeletonEditingToolBoneErrorPipe::Serialize

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 488 · function

```
void FSkeletonEditingToolClipboardLocals::FSkeletonEditingToolBoneErrorPipe::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 488–491

```
490 Операция — NumErrors++
```

<a id="sym-96804"></a>

## FSkeletonEditingToolClipboardLocals::GetDataFromContent

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 495 · function

```
bool FSkeletonEditingToolClipboardLocals::GetDataFromContent(const FString & Content,DataType & OutData)
```

AST · строки 495–501

```
497 Объявляет — FSkeletonEditingToolBoneErrorPipe ErrorPipe;
498 Объявляет — static UScriptStruct* DataStruct = TBaseStructure<DataType>::Get();
499 Вызывает DataStruct->ImportText(*Content, &OutData, nullptr, PPF_None, &ErrorPipe, DataStruct->GetName(), true)
500 Возвращает (ErrorPipe.NumErrors == 0)
```

<a id="sym-96805"></a>

## FSkeletonEditingPropertiesDetailCustomization::CustomizeClipboard

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 505 · function

```
void FSkeletonEditingPropertiesDetailCustomization::CustomizeClipboard(SAdvancedTransformInputBox<FTransform>::FArguments & InOutArgs)
```

AST · строки 505–660

```
507 Если (!Tool.IsValid())
509   Завершает вызов без значения
512 Объявляет — auto OnCopyToClipboard = [this](const FName InBoneName, ESlateTransformComponent::Type InComponent) { using namespace FSkeletonEditingToolClipboardLocals; const bool bWorld = !RelativeArray[InComponent]; const FTransform& Xfo = Tool->GetTransform(InBoneName, bWorld); FString Content; switch(InComponent) { case ESlateTransformComponent::Location: { GetContentFromData(Xfo.GetLocation(), Content); break; } case ESlateTransformComponent::Rotation: { GetContentFromData(Xfo.Rotator(), Content); break; } case ESlateTransformComponent::Scale: { GetContentFromData(Xfo.GetScale3D(), Content); break; } case ESlateTransformComponent::Max: default: { GetContentFromData(Xfo, Content); break; } } if (!Content.IsEmpty()) { FPlatformApplicationMisc::ClipboardCopy(*Content); } };
551 Объявляет — auto PreparePasteFromClipboard = [this](const FName InBoneName, ESlateTransformComponent::Type InComponent) { using namespace FSkeletonEditingToolClipboardLocals; FString Content; FPlatformApplicationMisc::ClipboardPaste(Content); const bool bWorld = !RelativeArray[InComponent]; FTransform Xfo = Tool->GetTransform(InBoneName, bWorld); if (Content.IsEmpty()) { return MakeTuple(Xfo, Xfo); } switch(InComponent) { case ESlateTransformComponent::Location: { FVector Data = Xfo.GetLocation(); if (GetDataFromContent(Content, Data)) { Xfo.SetLocation(Data); } break; } case ESlateTransformComponent::Rotation: { FRotator Data = Xfo.Rotator(); if (GetDataFromContent(Content, Data)) { Xfo.SetRotation(FQuat(Data)); } break; } case ESlateTransformComponent::Scale: { FVector Data = Xfo.GetScale3D(); if (GetDataFromContent(Content, Data)) { Xfo.SetScale3D(Data); } break; } case ESlateTransformComponent::Max: default: { FTransform Data = Xfo; if (GetDataFromContent(Content, Data)) { Xfo = Data; } break; } } return MakeTuple(Tool->GetTransform(InBoneName, bWorld), Xfo); };
610 Вызывает InOutArgs.OnCopyToClipboard_Lambda( [this, OnCopyToClipboard](ESlateTransformComponent::Type InComponent) { const TArray<FName>& Bones = Tool->GetSelection(); if (!Bones.IsEmpty()) { OnCopyToClipboard(Bones[0], InComponent); } }) .OnPasteFromClipboard_Lambda([this, PreparePasteFromClipboard](ESlateTransformComponent::Type InComponent) { const TArray<FName>& Bones = Tool->GetSelection(); TArray<FName> BonesToMove; BonesToMove.Reserve(Bones.Num()); TArray<FTransform> UpdatedTransforms; UpdatedTransforms.Reserve(Bones.Num()); FTransform CurrentTransform, UpdatedTransform; for (const FName& BoneName: Bones) { Tie(CurrentTransform, UpdatedTransform) = PreparePasteFromClipboard(BoneName, InComponent); if (!UpdatedTransform.Equals(CurrentTransform)) { BonesToMove.Add(BoneName); UpdatedTransforms.Add(UpdatedTransform); } } if (BonesToMove.IsEmpty()) { return; } if (!ActiveChange.IsValid()) { ActiveChange = MakeUnique<SkeletonEditingTool::FRefSkeletonChange>(Tool.Get()); } const bool bWorld = !RelativeArray[InComponent]; Tool->SetTransforms(BonesToMove, UpdatedTransforms, bWorld); // send transaction if (UInteractiveToolManager* ToolManager = Tool->GetToolManager()) { ActiveChange->StoreSkeleton(Tool.Get()); static const FText TransactionDesc = LOCTEXT("PasteTransform", "Paste Transform"); ToolManager->BeginUndoTransaction(TransactionDesc); ToolManager->EmitObjectChange(Tool.Get(), MoveTemp(ActiveChange), TransactionDesc); ToolManager->EndUndoTransaction(); } ActiveChange.Reset(); })
```

<a id="sym-96806"></a>

## FSkeletonEditingPropertiesDetailCustomization::CustomizeClipboard::__anonb4774e751302

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 513 · function

```
FSkeletonEditingPropertiesDetailCustomization::CustomizeClipboard::__anonb4774e751302(const FName InBoneName, ESlateTransformComponent::Type InComponent)
```

Лямбда AST · строки 513–549

```
512 Захват лямбды — [this]
514 Объявляет — using namespace FSkeletonEditingToolClipboardLocals;
516 Объявляет — const bool bWorld = !RelativeArray[InComponent];
517 Объявляет — const FTransform& Xfo = Tool->GetTransform(InBoneName, bWorld);
519 Объявляет — FString Content;
520 Выбор ветви — switch(InComponent)
522   Ветка ESlateTransformComponent::Location
524     Вызывает GetContentFromData(Xfo.GetLocation(), Content)
525     Выходит из ближайшего цикла или switch — break;
527   Ветка ESlateTransformComponent::Rotation
529     Вызывает GetContentFromData(Xfo.Rotator(), Content)
530     Выходит из ближайшего цикла или switch — break;
532   Ветка ESlateTransformComponent::Scale
534     Вызывает GetContentFromData(Xfo.GetScale3D(), Content)
535     Выходит из ближайшего цикла или switch — break;
537   Ветка ESlateTransformComponent::Max
538   Ветка default
540     Вызывает GetContentFromData(Xfo, Content)
541     Выходит из ближайшего цикла или switch — break;
545 Если (!Content.IsEmpty())
547   Вызывает FPlatformApplicationMisc::ClipboardCopy(*Content)
```

<a id="sym-96807"></a>

## FSkeletonEditingPropertiesDetailCustomization::CustomizeClipboard::__anonb4774e751402

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 552 · function

```
FSkeletonEditingPropertiesDetailCustomization::CustomizeClipboard::__anonb4774e751402(const FName InBoneName, ESlateTransformComponent::Type InComponent)
```

Лямбда AST · строки 552–608

```
551 Захват лямбды — [this]
553 Объявляет — using namespace FSkeletonEditingToolClipboardLocals;
555 Объявляет — FString Content;
556 Вызывает FPlatformApplicationMisc::ClipboardPaste(Content)
558 Объявляет — const bool bWorld = !RelativeArray[InComponent];
559 Объявляет — FTransform Xfo = Tool->GetTransform(InBoneName, bWorld);
561 Если (Content.IsEmpty())
563   Возвращает MakeTuple(Xfo, Xfo)
566 Выбор ветви — switch(InComponent)
568   Ветка ESlateTransformComponent::Location
570     Объявляет — FVector Data = Xfo.GetLocation();
571     Если (GetDataFromContent(Content, Data))
573       Вызывает Xfo.SetLocation(Data)
575     Выходит из ближайшего цикла или switch — break;
577   Ветка ESlateTransformComponent::Rotation
579     Объявляет — FRotator Data = Xfo.Rotator();
580     Если (GetDataFromContent(Content, Data))
582       Вызывает Xfo.SetRotation(FQuat(Data))
584     Выходит из ближайшего цикла или switch — break;
586   Ветка ESlateTransformComponent::Scale
588     Объявляет — FVector Data = Xfo.GetScale3D();
589     Если (GetDataFromContent(Content, Data))
591       Вызывает Xfo.SetScale3D(Data)
593     Выходит из ближайшего цикла или switch — break;
595   Ветка ESlateTransformComponent::Max
596   Ветка default
598     Объявляет — FTransform Data = Xfo;
599     Если (GetDataFromContent(Content, Data))
601       Записывает в Xfo значение Data
603     Выходит из ближайшего цикла или switch — break;
607 Возвращает MakeTuple(Tool->GetTransform(InBoneName, bWorld), Xfo)
```

<a id="sym-96808"></a>

## FSkeletonEditingPropertiesDetailCustomization::CustomizeClipboard::__anonb4774e751502

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 611 · function

```
FSkeletonEditingPropertiesDetailCustomization::CustomizeClipboard::__anonb4774e751502(ESlateTransformComponent::Type InComponent)
```

Лямбда AST · строки 611–617

```
610 Захват лямбды — [this, OnCopyToClipboard]
612 Объявляет — const TArray<FName>& Bones = Tool->GetSelection();
613 Если (!Bones.IsEmpty())
615   Вызывает OnCopyToClipboard(Bones[0], InComponent)
```

<a id="sym-96809"></a>

## FSkeletonEditingPropertiesDetailCustomization::CustomizeClipboard::__anonb4774e751602

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 619 · function

```
FSkeletonEditingPropertiesDetailCustomization::CustomizeClipboard::__anonb4774e751602(ESlateTransformComponent::Type InComponent)
```

Лямбда AST · строки 619–659

```
618 Захват лямбды — [this, PreparePasteFromClipboard]
620 Объявляет — const TArray<FName>& Bones = Tool->GetSelection();
621 Объявляет — TArray<FName> BonesToMove;
621 Вызывает BonesToMove.Reserve(Bones.Num())
622 Объявляет — TArray<FTransform> UpdatedTransforms;
622 Вызывает UpdatedTransforms.Reserve(Bones.Num())
624 Объявляет — FTransform CurrentTransform, UpdatedTransform;
625 Перебор — for (const FName& BoneName: Bones)
627   Записывает в Tie(CurrentTransform, UpdatedTransform) значение PreparePasteFromClipboard(BoneName, InComponent)
628   Если (!UpdatedTransform.Equals(CurrentTransform))
630     Вызывает BonesToMove.Add(BoneName)
631     Вызывает UpdatedTransforms.Add(UpdatedTransform)
635 Если (BonesToMove.IsEmpty())
637   Завершает вызов без значения
640 Если (!ActiveChange.IsValid())
642   Записывает в ActiveChange значение MakeUnique<SkeletonEditingTool::FRefSkeletonChange>(Tool.Get())
645 Объявляет — const bool bWorld = !RelativeArray[InComponent];
646 Вызывает Tool->SetTransforms(BonesToMove, UpdatedTransforms, bWorld)
649 Если (UInteractiveToolManager* ToolManager = Tool->GetToolManager())
651   Вызывает ActiveChange->StoreSkeleton(Tool.Get())
653   Объявляет — static const FText TransactionDesc = LOCTEXT("PasteTransform", "Paste Transform");
654   Вызывает ToolManager->BeginUndoTransaction(TransactionDesc)
655   Вызывает ToolManager->EmitObjectChange(Tool.Get(), MoveTemp(ActiveChange), TransactionDesc)
656   Вызывает ToolManager->EndUndoTransaction()
658 Вызывает ActiveChange.Reset()
```

<a id="sym-96810"></a>

## FMirroringPropertiesDetailCustomization::MakeInstance

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 662 · function

```
TSharedRef<IDetailCustomization> FMirroringPropertiesDetailCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMirroringPropertiesDetailCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 662–665

```
664 Возвращает MakeShareable(new FMirroringPropertiesDetailCustomization)
```

<a id="sym-96811"></a>

## FMirroringPropertiesDetailCustomization::GetProperties

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 667 · function

```
const TArray<FName> & FMirroringPropertiesDetailCustomization::GetProperties() const
```

Границы Ctags · строки 667–674

```
669 Объявляет — static const TArray< FName > Properties( { GET_MEMBER_NAME_CHECKED(UMirroringProperties, Options) });
673 Возвращает Properties
```

<a id="sym-96812"></a>

## FMirroringPropertiesDetailCustomization::CustomizeDetails

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 676 · function

```
void FMirroringPropertiesDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 676–715

```
678 Объявляет — using namespace UE::SkeletalMeshModelingTools;
680 Вызывает DetailBuilder.RegisterInstancedCustomPropertyTypeLayout( FMirrorOptions::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSKMMTMirroringPropertiesAxisCustomization::MakeInstance))
684 Объявляет — const TWeakObjectPtr<UMirroringProperties> Properties = GetCustomizedObject<UMirroringProperties>(DetailBuilder);
685 Если (!GetParentTool(Properties).IsValid())
687   Завершает вызов без значения
689 Объявляет — const TAttribute<EVisibility> EditionVisibility = GetEditionVisibility();
691 Вызывает UpdateProperties(DetailBuilder, EditionVisibility, IsEnabledBySelection())
693 Объявляет — static const FName MirrorCategoryName("Mirror");
694 Объявляет — IDetailCategoryBuilder& MirrorCategory = DetailBuilder.EditCategory(MirrorCategoryName, FText::GetEmpty(), ECategoryPriority::Important);
696 Вызывает MirrorCategory.AddCustomRow(LOCTEXT("MirrorButtonRow", "Mirror")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2.f, 4.f) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("MirrorButtonLabel", "Mirror")) .OnClicked_Lambda([Properties]() { Properties->MirrorBones(); return FReply::Handled(); }) ] ] .Visibility(EditionVisibility) .IsEnabled(IsEnabledBySelection())
```

<a id="sym-96813"></a>

## FMirroringPropertiesDetailCustomization::CustomizeDetails::__anonb4774e751702

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 707 · function

```
FMirroringPropertiesDetailCustomization::CustomizeDetails::__anonb4774e751702()
```

Лямбда AST · строки 707–710

```
706 Захват лямбды — [Properties]
708 Вызывает Properties->MirrorBones()
709 Возвращает FReply::Handled()
```

<a id="sym-96814"></a>

## FOrientingPropertiesDetailCustomization::MakeInstance

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 717 · function

```
TSharedRef<IDetailCustomization> FOrientingPropertiesDetailCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FOrientingPropertiesDetailCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 717–720

```
719 Возвращает MakeShareable(new FOrientingPropertiesDetailCustomization)
```

<a id="sym-96815"></a>

## FOrientingPropertiesDetailCustomization::GetProperties

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 722 · function

```
const TArray<FName> & FOrientingPropertiesDetailCustomization::GetProperties() const
```

Границы Ctags · строки 722–730

```
724 Объявляет — static const TArray< FName > Properties( { GET_MEMBER_NAME_CHECKED(UOrientingProperties, Options), GET_MEMBER_NAME_CHECKED(UOrientingProperties, bAutoOrient) });
729 Возвращает Properties
```

<a id="sym-96816"></a>

## FOrientingPropertiesDetailCustomization::CustomizeDetails

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 732 · function

```
void FOrientingPropertiesDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 732–773

```
734 Объявляет — using namespace UE::SkeletalMeshModelingTools;
736 Вызывает DetailBuilder.RegisterInstancedCustomPropertyTypeLayout( FOrientOptions::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSKMMTOrientPropertiesAxisCustomization::MakeInstance))
740 Объявляет — TWeakObjectPtr<UOrientingProperties> Properties = GetCustomizedObject<UOrientingProperties>(DetailBuilder);
741 Если (!GetParentTool(Properties).IsValid())
743   Завершает вызов без значения
745 Объявляет — const TAttribute<EVisibility> EditionVisibility = GetEditionVisibility();
747 Вызывает UpdateProperties(DetailBuilder, EditionVisibility, IsEnabledBySelection())
748 Объявляет — static const FName OrientCategoryName("Orient");
749 Объявляет — IDetailCategoryBuilder& OrientCategory = DetailBuilder.EditCategory(OrientCategoryName, FText::GetEmpty(), ECategoryPriority::Important);
750 Вызывает OrientCategory.AddCustomRow(LOCTEXT("OrientButtonRow", "Orient"), false) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2.f, 4.f) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("OrientButtonLabel", "Orient")) .IsEnabled_Lambda([Properties]() { return Properties->Options.Primary != EOrientAxis::None; }) .OnClicked_Lambda([Properties]() { Properties->OrientBones(); return FReply::Handled(); }) ] ] .Visibility(EditionVisibility) .IsEnabled(IsEnabledBySelection())
```

<a id="sym-96817"></a>

## FOrientingPropertiesDetailCustomization::CustomizeDetails::__anonb4774e751802

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 761 · function

```
FOrientingPropertiesDetailCustomization::CustomizeDetails::__anonb4774e751802()
```

Лямбда AST · строки 761–763

```
760 Захват лямбды — [Properties]
762 Возвращает Properties->Options.Primary != EOrientAxis::None
```

<a id="sym-96818"></a>

## FOrientingPropertiesDetailCustomization::CustomizeDetails::__anonb4774e751902

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 765 · function

```
FOrientingPropertiesDetailCustomization::CustomizeDetails::__anonb4774e751902()
```

Лямбда AST · строки 765–768

```
764 Захват лямбды — [Properties]
766 Вызывает Properties->OrientBones()
767 Возвращает FReply::Handled()
```

<a id="sym-96819"></a>

## FProjectionPropertiesDetailCustomization::MakeInstance

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 775 · function

```
TSharedRef<IDetailCustomization> FProjectionPropertiesDetailCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FProjectionPropertiesDetailCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 775–778

```
777 Возвращает MakeShareable(new FProjectionPropertiesDetailCustomization)
```

<a id="sym-96820"></a>

## FProjectionPropertiesDetailCustomization::GetProperties

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 780 · function

```
const TArray<FName> & FProjectionPropertiesDetailCustomization::GetProperties() const
```

Границы Ctags · строки 780–787

```
782 Объявляет — static const TArray< FName > Properties( { GET_MEMBER_NAME_CHECKED(UProjectionProperties, ProjectionType) });
786 Возвращает Properties
```

<a id="sym-96821"></a>

## FProjectionPropertiesDetailCustomization::CustomizeDetails

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 789 · function

```
void FProjectionPropertiesDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 789–797

```
791 Объявляет — const TWeakObjectPtr<UProjectionProperties> Properties = GetCustomizedObject<UProjectionProperties>(DetailBuilder);
792 Если (!GetParentTool(Properties).IsValid())
794   Завершает вызов без значения
796 Вызывает UpdateProperties(DetailBuilder, GetCreationVisibility())
```

<a id="sym-96822"></a>

## FSkeletonEditingToolDetailCustomization::MakeInstance

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 809 · function

```
TSharedRef<IDetailCustomization> FSkeletonEditingToolDetailCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSkeletonEditingToolDetailCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 809–812

```
811 Возвращает MakeShareable(new FSkeletonEditingToolDetailCustomization)
```

<a id="sym-96823"></a>

## FSkeletonEditingToolDetailCustomization::CustomizeDetails

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 814 · function

```
void FSkeletonEditingToolDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 814–933

```
816 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
817 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
819 Записывает в Tool значение ObjectsBeingCustomized.Num() == 1 ? CastChecked<USkeletonEditingTool>(ObjectsBeingCustomized[0]) : nullptr
822 Если (!Tool.IsValid())
824   Завершает вызов без значения
827 Объявляет — const FSegmentedControlStyle& SegmentedControlStyle = FAppStyle::Get().GetWidgetStyle<FSegmentedControlStyle>("SegmentedControl");
829 Объявляет — auto IsCreateEnabled = [this]() { return Tool->GetOperation() == EEditingOperation::Create; };
833 Объявляет — using namespace SkeletonEditingCustomizationLocals;
835 Объявляет — IDetailCategoryBuilder& ActionCategory = DetailBuilder.EditCategory("Action", FText::GetEmpty(), ECategoryPriority::Important);
836 Операция — ActionCategory.AddCustomRow(LOCTEXT("ActionCategory", "Action"), false) [ SNew(SBorder) .BorderImage(&SegmentedControlStyle.BackgroundBrush) .Padding(FMargin(0,0,SegmentedControlStyle.UniformPadding.Right,0)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SCheckBox) .Clipping(EWidgetClipping::ClipToBounds) .Style(&SegmentedControlStyle.FirstControlStyle) .ToolTipText(LOCTEXT("AddModeTooltip", "Create new bones. (N)")) .OnCheckStateChanged_Lambda([this](ECheckBoxState InCheckState) { if (InCheckState == ECheckBoxState::Checked) { Tool->SetOperation(EEditingOperation::Create); } }) .IsChecked_Lambda([IsCreateEnabled]() { return IsCreateEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(SOverlay) + SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("AddMode", "Add")) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("ButtonText")) .ColorAndOpacity(FLinearColor::White) ] ] ] +SHorizontalBox::Slot() [ SNew(SCheckBox) .Clipping(EWidgetClipping::ClipToBounds) .Style(&SegmentedControlStyle.LastControlStyle) .ToolTipText(LOCTEXT("EditModeTooltip", "Edit current bone(s) selection. (Esc)")) .OnCheckStateChanged_Lambda([this](ECheckBoxState InCheckState) { if (InCheckState == ECheckBoxState::Checked) { Tool->SetOperation(EEditingOperation::Select); } }) .IsChecked_Lambda([IsCreateEnabled]() { return IsCreateEnabled() ? ECheckBoxState::Unchecked : ECheckBoxState::Checked; }) [ SNew(SOverlay) + SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("EditMode", "Edit")) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("ButtonText")) .ColorAndOpacity(FLinearColor::White) ] ] ] + SHorizontalBox::Slot() .Padding(FMargin(4.f, 0.f, 0.f, 0.f)) .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SCheckBox) .Clipping(EWidgetClipping::ClipToBounds) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .ToolTipText(LOCTEXT("ComponentModeTooltip", "Select vertices, edges, and triangles to place bone. (T)")) .OnCheckStateChanged_Lambda([this](ECheckBoxState) { Tool->Properties->bEnableComponentSelection = !Tool->Properties->bEnableComponentSelection; }) .IsChecked_Lambda([this]() { return Tool->Properties->bEnableComponentSelection ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(SImage) .Image(FModelingToolsEditorModeStyle::Get()->GetBrush("ModelingToolsManagerCommands.BeginMeshSelectionTool")) ] ] ] ]
931 Вызывает CustomizeEditAction(ActionCategory)
932 Вызывает CustomizeComponentSelection(DetailBuilder)
```

<a id="sym-96824"></a>

## FSkeletonEditingToolDetailCustomization::CustomizeDetails::__anonb4774e751a02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 830 · function

```
FSkeletonEditingToolDetailCustomization::CustomizeDetails::__anonb4774e751a02()
```

Лямбда AST · строки 830–832

```
829 Захват лямбды — [this]
831 Возвращает Tool->GetOperation() == EEditingOperation::Create
```

<a id="sym-96825"></a>

## FSkeletonEditingToolDetailCustomization::CustomizeDetails::__anonb4774e751b02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 850 · function

```
FSkeletonEditingToolDetailCustomization::CustomizeDetails::__anonb4774e751b02(ECheckBoxState InCheckState)
```

Лямбда AST · строки 850–855

```
849 Захват лямбды — [this]
851 Если (InCheckState == ECheckBoxState::Checked)
853   Вызывает Tool->SetOperation(EEditingOperation::Create)
```

<a id="sym-96826"></a>

## FSkeletonEditingToolDetailCustomization::CustomizeDetails::__anonb4774e751c02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 857 · function

```
FSkeletonEditingToolDetailCustomization::CustomizeDetails::__anonb4774e751c02()
```

Лямбда AST · строки 857–859

```
856 Захват лямбды — [IsCreateEnabled]
858 Возвращает IsCreateEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-96827"></a>

## FSkeletonEditingToolDetailCustomization::CustomizeDetails::__anonb4774e751d02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 880 · function

```
FSkeletonEditingToolDetailCustomization::CustomizeDetails::__anonb4774e751d02(ECheckBoxState InCheckState)
```

Лямбда AST · строки 880–885

```
879 Захват лямбды — [this]
881 Если (InCheckState == ECheckBoxState::Checked)
883   Вызывает Tool->SetOperation(EEditingOperation::Select)
```

<a id="sym-96828"></a>

## FSkeletonEditingToolDetailCustomization::CustomizeDetails::__anonb4774e751e02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 887 · function

```
FSkeletonEditingToolDetailCustomization::CustomizeDetails::__anonb4774e751e02()
```

Лямбда AST · строки 887–889

```
886 Захват лямбды — [IsCreateEnabled]
888 Возвращает IsCreateEnabled() ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-96829"></a>

## FSkeletonEditingToolDetailCustomization::CustomizeDetails::__anonb4774e751f02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 916 · function

```
FSkeletonEditingToolDetailCustomization::CustomizeDetails::__anonb4774e751f02(ECheckBoxState)
```

Лямбда AST · строки 916–918

```
915 Захват лямбды — [this]
917 Записывает в Tool->Properties->bEnableComponentSelection значение !Tool->Properties->bEnableComponentSelection
```

<a id="sym-96830"></a>

## FSkeletonEditingToolDetailCustomization::CustomizeDetails::__anonb4774e752002

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 920 · function

```
FSkeletonEditingToolDetailCustomization::CustomizeDetails::__anonb4774e752002()
```

Лямбда AST · строки 920–922

```
919 Захват лямбды — [this]
921 Возвращает Tool->Properties->bEnableComponentSelection ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-96831"></a>

## FSkeletonEditingToolDetailCustomization::CustomizeComponentSelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 935 · function

```
void FSkeletonEditingToolDetailCustomization::CustomizeComponentSelection(IDetailLayoutBuilder & DetailBuilder) const
```

AST · строки 935–1009

```
937 Объявляет — const TAttribute<bool> IsEnabledBySelection = TAttribute<bool>::CreateLambda([this]() { return Tool.IsValid() ? Tool->HasSelectedComponent() && !Tool->GetSelection().IsEmpty() : false; });
942 Объявляет — const TAttribute<EVisibility> VisibilityAttribute = TAttribute<EVisibility>::CreateLambda([this]() { return (Tool.IsValid() && Tool->Properties->bEnableComponentSelection) ? EVisibility::Visible : EVisibility::Hidden; });
947 Объявляет — static const FName SnapCategoryName("Component Snapping");
948 Объявляет — IDetailCategoryBuilder& SnapCategory = DetailBuilder.EditCategory(SnapCategoryName, FText::GetEmpty(), ECategoryPriority::Important);
950 Вызывает SnapCategory.AddCustomRow(LOCTEXT("SnapButtonRow", "Snap"), false) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2.f, 4.f) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text_Lambda([this] { const bool bCreate = Tool.IsValid() && Tool->GetOperation() == EEditingOperation::Create; return bCreate ? LOCTEXT("SnapCreateButtonLabel", "Create") : LOCTEXT("SnapButtonLabel", "Snap"); }) .ToolTipText_Lambda([this] { const bool bCreate = Tool.IsValid() && Tool->GetOperation() == EEditingOperation::Create; return bCreate ? LOCTEXT("SnapCreateButtonTooltip", "Create a new bone and snap it to the selected components. (V)") : LOCTEXT("SnapButtonTooltip", "Snap the selected bone to the selected components. (V)"); }) .IsEnabled_Lambda([this]() { if (!Tool.IsValid()) { return false; } const bool bCreate = Tool->GetOperation() == EEditingOperation::Create; return bCreate ? Tool->HasSelectedComponent() : Tool->HasSelectedComponent() && !Tool->GetSelection().IsEmpty(); }) .OnClicked_Lambda([this]() { const bool bCreate = Tool.IsValid() && Tool->GetOperation() == EEditingOperation::Create; Tool->SnapBoneToComponentSelection(bCreate); return FReply::Handled(); }) ] ] .Visibility(VisibilityAttribute)
990 Объявляет — TObjectPtr<UMeshTopologySelectionMechanicProperties> SelectionMechanicProperties = Tool->SelectionMechanic->Properties;
991 Если (IDetailPropertyRow* SelectionMechanicRow = SnapCategory.AddExternalObjects({SelectionMechanicProperties}))
993   Объявляет — TSharedPtr<SWidget> NameWidget, ValueWidget;
994   Вызывает SelectionMechanicRow->GetDefaultWidgets(NameWidget, ValueWidget)
995   Операция — SelectionMechanicRow->CustomWidget() .NameContent() [ SNew(STextBlock) .Text(FText::FromString(TEXT("Options"))) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ ValueWidget->AsShared() ]
1006   Вызывает SelectionMechanicRow->ShouldAutoExpand(false)
1007   Вызывает SelectionMechanicRow->Visibility(VisibilityAttribute)
```

<a id="sym-96832"></a>

## FSkeletonEditingToolDetailCustomization::CustomizeComponentSelection::__anonb4774e752102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 938 · function

```
FSkeletonEditingToolDetailCustomization::CustomizeComponentSelection::__anonb4774e752102()
```

Лямбда AST · строки 938–940

```
937 Захват лямбды — [this]
939 Возвращает Tool.IsValid() ? Tool->HasSelectedComponent() && !Tool->GetSelection().IsEmpty() : false
```

<a id="sym-96833"></a>

## FSkeletonEditingToolDetailCustomization::CustomizeComponentSelection::__anonb4774e752202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 943 · function

```
FSkeletonEditingToolDetailCustomization::CustomizeComponentSelection::__anonb4774e752202()
```

Лямбда AST · строки 943–945

```
942 Захват лямбды — [this]
944 Возвращает (Tool.IsValid() && Tool->Properties->bEnableComponentSelection) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-96834"></a>

## FSkeletonEditingToolDetailCustomization::CustomizeComponentSelection::__anonb4774e752302

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 960 · function

```
FSkeletonEditingToolDetailCustomization::CustomizeComponentSelection::__anonb4774e752302
```

Лямбда AST · строки 960–963

```
959 Захват лямбды — [this]
961 Объявляет — const bool bCreate = Tool.IsValid() && Tool->GetOperation() == EEditingOperation::Create;
962 Возвращает bCreate ? LOCTEXT("SnapCreateButtonLabel", "Create") : LOCTEXT("SnapButtonLabel", "Snap")
```

<a id="sym-96835"></a>

## FSkeletonEditingToolDetailCustomization::CustomizeComponentSelection::__anonb4774e752402

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 965 · function

```
FSkeletonEditingToolDetailCustomization::CustomizeComponentSelection::__anonb4774e752402
```

Лямбда AST · строки 965–969

```
964 Захват лямбды — [this]
966 Объявляет — const bool bCreate = Tool.IsValid() && Tool->GetOperation() == EEditingOperation::Create;
967 Возвращает bCreate ? LOCTEXT("SnapCreateButtonTooltip", "Create a new bone and snap it to the selected components. (V)") : LOCTEXT("SnapButtonTooltip", "Snap the selected bone to the selected components. (V)")
```

<a id="sym-96836"></a>

## FSkeletonEditingToolDetailCustomization::CustomizeComponentSelection::__anonb4774e752502

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 971 · function

```
FSkeletonEditingToolDetailCustomization::CustomizeComponentSelection::__anonb4774e752502()
```

Лямбда AST · строки 971–978

```
970 Захват лямбды — [this]
972 Если (!Tool.IsValid())
974   Возвращает false
976 Объявляет — const bool bCreate = Tool->GetOperation() == EEditingOperation::Create;
977 Возвращает bCreate ? Tool->HasSelectedComponent() : Tool->HasSelectedComponent() && !Tool->GetSelection().IsEmpty()
```

<a id="sym-96837"></a>

## FSkeletonEditingToolDetailCustomization::CustomizeComponentSelection::__anonb4774e752602

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 980 · function

```
FSkeletonEditingToolDetailCustomization::CustomizeComponentSelection::__anonb4774e752602()
```

Лямбда AST · строки 980–984

```
979 Захват лямбды — [this]
981 Объявляет — const bool bCreate = Tool.IsValid() && Tool->GetOperation() == EEditingOperation::Create;
982 Вызывает Tool->SnapBoneToComponentSelection(bCreate)
983 Возвращает FReply::Handled()
```

<a id="sym-96838"></a>

## FSkeletonEditingToolDetailCustomization::CustomizeEditAction

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 1011 · function

```
void FSkeletonEditingToolDetailCustomization::CustomizeEditAction(IDetailCategoryBuilder & InActionCategory) const
```

AST · строки 1011–1114

```
1013 Если (!Tool.IsValid())
1015   Завершает вызов без значения
1018 Объявляет — const TAttribute<EVisibility> EditionVisibility = TAttribute<EVisibility>::CreateLambda([this]() { if (!Tool.IsValid()) { return EVisibility::Hidden; } return Tool->GetOperation() == EEditingOperation::Create ? EVisibility::Hidden : EVisibility::Visible; });
1027 Объявляет — const TAttribute<bool> IsEnabledBySelection = TAttribute<bool>::CreateLambda([this]() { return Tool.IsValid() ? !Tool->GetSelection().IsEmpty() : false; });
1031 Объявляет — FSegmentedControlStyle SegmentedControlStyle = FAppStyle::Get().GetWidgetStyle<FSegmentedControlStyle>("SegmentedControl");
1033 Вызывает InActionCategory.AddCustomRow(LOCTEXT("EditCategory", "Edit"), false) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2.f, 4.f) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "SegmentedCombo.ButtonOnly") .OnCheckStateChanged_Lambda([this](ECheckBoxState InCheckState) { const EEditingOperation Operation = InCheckState == ECheckBoxState::Checked ? EEditingOperation::Parent : EEditingOperation::Select; Tool->SetOperation(Operation); }) .IsChecked_Lambda([this]() { return Tool->GetOperation() == EEditingOperation::Parent ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .IsEnabled(IsEnabledBySelection) [ SNew(SOverlay) + SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("EditParent", "Reparent")) .ToolTipText(LOCTEXT("EditParentTooltip", "Click on a bone to be set as the new parent. (B)")) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("ButtonText")) .ColorAndOpacity(FLinearColor::White) ] ] ] +SHorizontalBox::Slot() .Padding(2.f, 4.f) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("EditDisconnect", "Disconnect")) .ToolTipText(LOCTEXT("EditDisconnectTooltip", "Unparent current selection. (SHIFT+P)")) .OnClicked_Lambda([this]() { Tool->UnParentBones(); return FReply::Handled(); }) .IsEnabled_Lambda([this]() { if (!Tool.IsValid()) { return false; } return !Tool->GetSelection().IsEmpty() && Tool->GetOperation() != EEditingOperation::Parent; }) ] +SHorizontalBox::Slot() .Padding(2.f, 4.f) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("EditRemove", "Remove")) .ToolTipText(LOCTEXT("EditRemoveTooltip", "Remove current selection. (Delete)")) .OnClicked_Lambda([this]() { Tool->RemoveBones(); return FReply::Handled(); }) .IsEnabled_Lambda([this]() { if (!Tool.IsValid()) { return false; } return !Tool->GetSelection().IsEmpty() && Tool->GetOperation() != EEditingOperation::Parent; }) ] ] .Visibility(EditionVisibility)
```

<a id="sym-96839"></a>

## FSkeletonEditingToolDetailCustomization::CustomizeEditAction::__anonb4774e752702

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 1019 · function

```
FSkeletonEditingToolDetailCustomization::CustomizeEditAction::__anonb4774e752702()
```

Лямбда AST · строки 1019–1025

```
1018 Захват лямбды — [this]
1020 Если (!Tool.IsValid())
1022   Возвращает EVisibility::Hidden
1024 Возвращает Tool->GetOperation() == EEditingOperation::Create ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-96840"></a>

## FSkeletonEditingToolDetailCustomization::CustomizeEditAction::__anonb4774e752802

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 1028 · function

```
FSkeletonEditingToolDetailCustomization::CustomizeEditAction::__anonb4774e752802()
```

Лямбда AST · строки 1028–1030

```
1027 Захват лямбды — [this]
1029 Возвращает Tool.IsValid() ? !Tool->GetSelection().IsEmpty() : false
```

<a id="sym-96841"></a>

## FSkeletonEditingToolDetailCustomization::CustomizeEditAction::__anonb4774e752902

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 1042 · function

```
FSkeletonEditingToolDetailCustomization::CustomizeEditAction::__anonb4774e752902(ECheckBoxState InCheckState)
```

Лямбда AST · строки 1042–1046

```
1041 Захват лямбды — [this]
1043 Объявляет — const EEditingOperation Operation = InCheckState == ECheckBoxState::Checked ? EEditingOperation::Parent : EEditingOperation::Select;
1045 Вызывает Tool->SetOperation(Operation)
```

<a id="sym-96842"></a>

## FSkeletonEditingToolDetailCustomization::CustomizeEditAction::__anonb4774e752a02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 1048 · function

```
FSkeletonEditingToolDetailCustomization::CustomizeEditAction::__anonb4774e752a02()
```

Лямбда AST · строки 1048–1050

```
1047 Захват лямбды — [this]
1049 Возвращает Tool->GetOperation() == EEditingOperation::Parent ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-96843"></a>

## FSkeletonEditingToolDetailCustomization::CustomizeEditAction::__anonb4774e752b02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 1076 · function

```
FSkeletonEditingToolDetailCustomization::CustomizeEditAction::__anonb4774e752b02()
```

Лямбда AST · строки 1076–1079

```
1075 Захват лямбды — [this]
1077 Вызывает Tool->UnParentBones()
1078 Возвращает FReply::Handled()
```

<a id="sym-96844"></a>

## FSkeletonEditingToolDetailCustomization::CustomizeEditAction::__anonb4774e752c02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 1081 · function

```
FSkeletonEditingToolDetailCustomization::CustomizeEditAction::__anonb4774e752c02()
```

Лямбда AST · строки 1081–1087

```
1080 Захват лямбды — [this]
1082 Если (!Tool.IsValid())
1084   Возвращает false
1086 Возвращает !Tool->GetSelection().IsEmpty() && Tool->GetOperation() != EEditingOperation::Parent
```

<a id="sym-96845"></a>

## FSkeletonEditingToolDetailCustomization::CustomizeEditAction::__anonb4774e752d02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 1099 · function

```
FSkeletonEditingToolDetailCustomization::CustomizeEditAction::__anonb4774e752d02()
```

Лямбда AST · строки 1099–1102

```
1098 Захват лямбды — [this]
1100 Вызывает Tool->RemoveBones()
1101 Возвращает FReply::Handled()
```

<a id="sym-96846"></a>

## FSkeletonEditingToolDetailCustomization::CustomizeEditAction::__anonb4774e752e02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.cpp, строка 1104 · function

```
FSkeletonEditingToolDetailCustomization::CustomizeEditAction::__anonb4774e752e02()
```

Лямбда AST · строки 1104–1110

```
1103 Захват лямбды — [this]
1105 Если (!Tool.IsValid())
1107   Возвращает false
1109 Возвращает !Tool->GetSelection().IsEmpty() && Tool->GetOperation() != EEditingOperation::Parent
```

<a id="sym-96847"></a>

## FSkeletonEditingToolDetailCustomization::MakeInstance

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.h, строка 19 · prototype

```
TSharedRef<IDetailCustomization> FSkeletonEditingToolDetailCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0097.md#sym-96822)

<a id="sym-96848"></a>

## FSkeletonEditingToolDetailCustomization::CustomizeDetails

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.h, строка 20 · prototype

```
void FSkeletonEditingToolDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0097.md#sym-96823)

<a id="sym-96849"></a>

## FSkeletonEditingToolDetailCustomization::CustomizeEditAction

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.h, строка 22 · prototype

```
void FSkeletonEditingToolDetailCustomization::CustomizeEditAction(IDetailCategoryBuilder & InActionCategory) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96838)

<a id="sym-96850"></a>

## FSkeletonEditingToolDetailCustomization::CustomizeComponentSelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.h, строка 23 · prototype

```
void FSkeletonEditingToolDetailCustomization::CustomizeComponentSelection(IDetailLayoutBuilder & DetailBuilder) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96831)

<a id="sym-96851"></a>

## ISkeletonEditingPropertiesDetailCustomization::GetCustomizedObject

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.h, строка 36 · function

```
TWeakObjectPtr<T> ISkeletonEditingPropertiesDetailCustomization::GetCustomizedObject(const IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 36–45

```
38 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
39 Вызывает InDetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
40 Если (ObjectsBeingCustomized.Num() != 1)
42   Возвращает nullptr
44 Возвращает CastChecked<T>(ObjectsBeingCustomized[0])
```

<a id="sym-96852"></a>

## ISkeletonEditingPropertiesDetailCustomization::GetParentTool

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.h, строка 48 · function

```
TWeakObjectPtr<USkeletonEditingTool> ISkeletonEditingPropertiesDetailCustomization::GetParentTool(const TWeakObjectPtr<TProperty> & InProperties)
```

AST · строки 48–52

```
50 Записывает в Tool значение InProperties.IsValid() ? InProperties->ParentTool : nullptr
51 Возвращает Tool
```

<a id="sym-96853"></a>

## ISkeletonEditingPropertiesDetailCustomization::GetCreationVisibility

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.h, строка 54 · prototype

```
TAttribute<EVisibility> ISkeletonEditingPropertiesDetailCustomization::GetCreationVisibility() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96775)

<a id="sym-96854"></a>

## ISkeletonEditingPropertiesDetailCustomization::GetEditionVisibility

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.h, строка 55 · prototype

```
TAttribute<EVisibility> ISkeletonEditingPropertiesDetailCustomization::GetEditionVisibility() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96777)

<a id="sym-96855"></a>

## ISkeletonEditingPropertiesDetailCustomization::IsEnabledBySelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.h, строка 56 · prototype

```
TAttribute<bool> ISkeletonEditingPropertiesDetailCustomization::IsEnabledBySelection() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96779)

<a id="sym-96856"></a>

## ISkeletonEditingPropertiesDetailCustomization::UpdateProperties

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.h, строка 58 · prototype

```
void ISkeletonEditingPropertiesDetailCustomization::UpdateProperties(IDetailLayoutBuilder & InDetailBuilder,const TAttribute<EVisibility> & InVisibility,const TAttribute<bool> & InEnabled=TAttribute<bool> ()) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96781)

<a id="sym-96857"></a>

## ISkeletonEditingPropertiesDetailCustomization::GetProperties

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.h, строка 63 · prototype

```
const TArray<FName> & ISkeletonEditingPropertiesDetailCustomization::GetProperties() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-96858"></a>

## FSkeletonEditingPropertiesDetailCustomization::MakeInstance

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.h, строка 75 · prototype

```
TSharedRef<IDetailCustomization> FSkeletonEditingPropertiesDetailCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0097.md#sym-96774)

<a id="sym-96859"></a>

## FSkeletonEditingPropertiesDetailCustomization::CustomizeDetails

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.h, строка 76 · prototype

```
void FSkeletonEditingPropertiesDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0097.md#sym-96782)

<a id="sym-96860"></a>

## FSkeletonEditingPropertiesDetailCustomization::GetProperties

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.h, строка 79 · prototype

```
const TArray<FName> & FSkeletonEditingPropertiesDetailCustomization::GetProperties() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96790)

<a id="sym-96861"></a>

## FSkeletonEditingPropertiesDetailCustomization::CustomizeValueGet

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.h, строка 82 · prototype

```
void FSkeletonEditingPropertiesDetailCustomization::CustomizeValueGet(SAdvancedTransformInputBox<FTransform>::FArguments & InOutArgs)
```

[Разбор связанной реализации](symbols-0097.md#sym-96791)

<a id="sym-96862"></a>

## FSkeletonEditingPropertiesDetailCustomization::CustomizeValueSet

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.h, строка 83 · prototype

```
void FSkeletonEditingPropertiesDetailCustomization::CustomizeValueSet(SAdvancedTransformInputBox<FTransform>::FArguments & InOutArgs)
```

[Разбор связанной реализации](symbols-0097.md#sym-96795)

<a id="sym-96863"></a>

## FSkeletonEditingPropertiesDetailCustomization::CustomizeClipboard

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.h, строка 84 · prototype

```
void FSkeletonEditingPropertiesDetailCustomization::CustomizeClipboard(SAdvancedTransformInputBox<FTransform>::FArguments & InOutArgs)
```

[Разбор связанной реализации](symbols-0097.md#sym-96805)

<a id="sym-96864"></a>

## FMirroringPropertiesDetailCustomization::MakeInstance

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.h, строка 97 · prototype

```
TSharedRef<IDetailCustomization> FMirroringPropertiesDetailCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0097.md#sym-96810)

<a id="sym-96865"></a>

## FMirroringPropertiesDetailCustomization::CustomizeDetails

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.h, строка 98 · prototype

```
void FMirroringPropertiesDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0097.md#sym-96812)

<a id="sym-96866"></a>

## FMirroringPropertiesDetailCustomization::GetProperties

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.h, строка 101 · prototype

```
const TArray<FName> & FMirroringPropertiesDetailCustomization::GetProperties() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96811)

<a id="sym-96867"></a>

## FOrientingPropertiesDetailCustomization::MakeInstance

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.h, строка 111 · prototype

```
TSharedRef<IDetailCustomization> FOrientingPropertiesDetailCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0097.md#sym-96814)

<a id="sym-96868"></a>

## FOrientingPropertiesDetailCustomization::CustomizeDetails

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.h, строка 112 · prototype

```
void FOrientingPropertiesDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0097.md#sym-96816)

<a id="sym-96869"></a>

## FOrientingPropertiesDetailCustomization::GetProperties

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.h, строка 115 · prototype

```
const TArray<FName> & FOrientingPropertiesDetailCustomization::GetProperties() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96815)

<a id="sym-96870"></a>

## FProjectionPropertiesDetailCustomization::MakeInstance

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.h, строка 125 · prototype

```
TSharedRef<IDetailCustomization> FProjectionPropertiesDetailCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0097.md#sym-96819)

<a id="sym-96871"></a>

## FProjectionPropertiesDetailCustomization::CustomizeDetails

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.h, строка 126 · prototype

```
void FProjectionPropertiesDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0097.md#sym-96821)

<a id="sym-96872"></a>

## FProjectionPropertiesDetailCustomization::GetProperties

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkeletonEditingToolPropertyCustomizations.h, строка 129 · prototype

```
const TArray<FName> & FProjectionPropertiesDetailCustomization::GetProperties() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96820)

<a id="sym-96873"></a>

## FSkinWeightDetailCustomization::~FSkinWeightDetailCustomization

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 33 · function

```
FSkinWeightDetailCustomization::~FSkinWeightDetailCustomization()
```

AST · строки 33–42

```
35 Если (Tool.IsValid())
37   Вызывает Tool->OnSelectionChanged.RemoveAll(this)
40 Вызывает Tool.Reset()
41 Вызывает ToolSettings.Reset()
```

<a id="sym-96874"></a>

## FSkinWeightDetailCustomization::CustomizeDetails

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 44 · function

```
void FSkinWeightDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 44–243

```
46 Объявляет — TWeakPtr<FSkinWeightDetailCustomization> WeakThis = SharedThis(this);
47 Записывает в CurrentDetailBuilder значение &DetailBuilder
49 Объявляет — TArray<TWeakObjectPtr<UObject>> DetailObjects;
50 Вызывает DetailBuilder.GetObjectsBeingCustomized(DetailObjects)
53 Вызывает ensure(DetailObjects.Num()==1)
54 Записывает в ToolSettings значение Cast<USkinWeightsPaintToolProperties>(DetailObjects[0])
55 Записывает в Tool значение ToolSettings->WeightTool
56 Вызывает Tool->OnSelectionChanged.AddSP(this, &FSkinWeightDetailCustomization::OnSelectionChanged)
59 Объявляет — IDetailCategoryBuilder& EditModeCategory = DetailBuilder.EditCategory("Weight Editing Mode", FText::GetEmpty(), ECategoryPriority::Important);
62 Операция — EditModeCategory.AddCustomRow(LOCTEXT("EditModeCategory", "Weight Editing Mode"), false) .WholeRowContent() [ SNew(SBox) .Padding(2.0f) [ SNew(SSegmentedControl<EWeightEditMode>) .ToolTipText(LOCTEXT("EditingModeTooltip", "Brush: edit weights by painting on mesh.\n" "Mesh: select vertices/edges/faces to edit weights directly.\n" "Bones: select and manipulate bones to preview deformations.\n")) .Value_Lambda([this]() { return ToolSettings.IsValid() ? ToolSettings->EditingMode : EWeightEditMode::Brush; }) .OnValueChanged_Lambda([this](EWeightEditMode Mode) { if (ToolSettings.IsValid()) { ToolSettings->EditingMode = Mode; ToolSettings->WeightTool->ToggleEditingMode(); if (CurrentDetailBuilder) { CurrentDetailBuilder->ForceRefreshDetails(); } } }) +SSegmentedControl<EWeightEditMode>::Slot(EWeightEditMode::Brush) .Text(LOCTEXT("BrushEditMode", "Brush")) + SSegmentedControl<EWeightEditMode>::Slot(EWeightEditMode::Mesh) .Text(LOCTEXT("MeshEditMode", "Mesh")) + SSegmentedControl<EWeightEditMode>::Slot(EWeightEditMode::Bones) .Text(LOCTEXT("BoneEditMode", "Bones")) ] ]
99 Если (ToolSettings->EditingMode == EWeightEditMode::Brush)
101   Вызывает AddBrushUI(DetailBuilder)
105 Если (ToolSettings->EditingMode == EWeightEditMode::Mesh)
107   Вызывает AddSelectionUI(DetailBuilder)
111 Объявляет — IDetailCategoryBuilder& MeshDisplayCategory = DetailBuilder.EditCategory("MeshDisplay", FText::GetEmpty(), ECategoryPriority::Important);
112 Вызывает MeshDisplayCategory.InitiallyCollapsed(false)
113 Операция — MeshDisplayCategory.AddCustomRow(LOCTEXT("ColorModeCategory", "Color Mode"), false) .WholeRowContent() [ SNew(SBox) .Padding(2.0f) .HAlign(HAlign_Center) [ SNew(SSegmentedControl<EWeightColorMode>) .ToolTipText(LOCTEXT("WeightColorTooltip", "Adjust the weight display in the viewport.\n\n" "Greyscale: Displays weights on the current bone by blending from black (0) to white (1).\n" "Ramp: Displays weights on the current bone. Weights at 0 and 1 use the min and max colors. Weights inbetween 0 and 1 use the ramp colors.\n" "Multi Color: Displays weights on ALL bones using the color of the bones.\n" "Full Material: Displays normal mesh materials with textures.\n")) .Value_Lambda([this]() { return ToolSettings.IsValid() ? ToolSettings->ColorMode : EWeightColorMode::Greyscale; }) .OnValueChanged_Lambda([this](EWeightColorMode Mode) { if (ToolSettings.IsValid()) { ToolSettings->SetColorMode(Mode); } }) + SSegmentedControl<EWeightColorMode>::Slot(EWeightColorMode::Greyscale) .Text(LOCTEXT("GreyscaleMode", "Greyscale")) +SSegmentedControl<EWeightColorMode>::Slot(EWeightColorMode::Ramp) .Text(LOCTEXT("RampMode", "Ramp")) +SSegmentedControl<EWeightColorMode>::Slot(EWeightColorMode::BoneColors) .Text(LOCTEXT("BoneColorsMode", "Bone Colors")) +SSegmentedControl<EWeightColorMode>::Slot(EWeightColorMode::FullMaterial) .Text(LOCTEXT("MaterialMode", "Full Material")) ] ]
150 Объявляет — IDetailCategoryBuilder& MeshElementDisplayCategory = DetailBuilder.EditCategory("MeshElementDisplay", LOCTEXT("MeshElementDisplayCategory", "Mesh Element Display"), ECategoryPriority::Important);
153 Объявляет — auto MakeOnPropertyChangedDelegate = [this, WeakThis](TFunction<void(USkinWeightsPaintToolProperties&, UMeshElementsVisualizerProperties&)> ApplyFn) { return FSimpleDelegate::CreateLambda([this, WeakThis, ApplyFn]() { if (!WeakThis.IsValid()) { return; } USkinWeightsPaintToolProperties* Settings = ToolSettings.Get(); USkinWeightsPaintTool* WeightTool = Tool.Get(); if (!Settings) { return; } UMeshElementsVisualizer* Visualizer = WeightTool ? WeightTool->GetMeshElementsDisplay() : nullptr; if (Visualizer && Visualizer->Settings) { ApplyFn(*Settings, *Visualizer->Settings); } Settings->SaveConfig(); }); };
177 Объявляет — TSharedRef<IPropertyHandle> ShowGroupBoundariesHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USkinWeightsPaintToolProperties, bShowGroupBoundaries));
179 Вызывает MeshElementDisplayCategory.AddProperty(ShowGroupBoundariesHandle) .DisplayName(LOCTEXT("ShowPolygroupEdgesLabel", "Show Polygroup Edges"))
181 Вызывает ShowGroupBoundariesHandle->SetOnPropertyValueChanged(MakeOnPropertyChangedDelegate( [](USkinWeightsPaintToolProperties& ToolProperties, UMeshElementsVisualizerProperties& VisualizerProperties) { VisualizerProperties.bVisible = ToolProperties.bShowGroupBoundaries; }))
187 Объявляет — TSharedRef<IPropertyHandle> GroupBoundaryColorHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USkinWeightsPaintToolProperties, GroupBoundaryColor));
189 Вызывает MeshElementDisplayCategory.AddProperty(GroupBoundaryColorHandle) .DisplayName(LOCTEXT("PolygroupEdgeColorLabel", "Polygroup Edge Color"))
191 Вызывает GroupBoundaryColorHandle->SetOnPropertyValueChanged(MakeOnPropertyChangedDelegate( [](USkinWeightsPaintToolProperties& ToolProperties, UMeshElementsVisualizerProperties& VisualizerProperties) { VisualizerProperties.GroupBoundaryColor = ToolProperties.GroupBoundaryColor; }))
197 Объявляет — TSharedRef<IPropertyHandle> GroupBoundaryThicknessHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USkinWeightsPaintToolProperties, GroupBoundaryThickness));
199 Вызывает MeshElementDisplayCategory.AddProperty(GroupBoundaryThicknessHandle) .DisplayName(LOCTEXT("PolygroupEdgeThicknessLabel", "Polygroup Edge Thickness"))
201 Вызывает GroupBoundaryThicknessHandle->SetOnPropertyValueChanged(MakeOnPropertyChangedDelegate( [](USkinWeightsPaintToolProperties& ToolProperties, UMeshElementsVisualizerProperties& VisualizerProperties) { VisualizerProperties.ThicknessScale = ToolProperties.GroupBoundaryThickness; }))
207 Вызывает AddTransferUI(DetailBuilder)
210 Объявляет — IDetailCategoryBuilder& SkinWeightLayerCategory = DetailBuilder.EditCategory("SkinWeightLayer", FText::GetEmpty(), ECategoryPriority::Important);
211 Вызывает SkinWeightLayerCategory.InitiallyCollapsed(true)
214 Объявляет — TArray<FName> PropertiesToHide;
215 Вызывает PropertiesToHide.Add(GET_MEMBER_NAME_CHECKED(USkinWeightsPaintToolProperties, BrushMode))
217 Вызывает PropertiesToHide.Add(GET_MEMBER_NAME_CHECKED(USkinWeightsPaintToolProperties, EditingMode))
218 Вызывает PropertiesToHide.Add(GET_MEMBER_NAME_CHECKED(USkinWeightsPaintToolProperties, ColorMode))
219 Вызывает PropertiesToHide.Add(GET_MEMBER_NAME_CHECKED(USkinWeightsPaintToolProperties, MeshSelectMode))
220 Вызывает PropertiesToHide.Add(GET_MEMBER_NAME_CHECKED(USkinWeightsPaintToolProperties, bShowGroupBoundaries))
221 Вызывает PropertiesToHide.Add(GET_MEMBER_NAME_CHECKED(USkinWeightsPaintToolProperties, GroupBoundaryColor))
222 Вызывает PropertiesToHide.Add(GET_MEMBER_NAME_CHECKED(USkinWeightsPaintToolProperties, GroupBoundaryThickness))
223 Вызывает PropertiesToHide.Add(GET_MEMBER_NAME_CHECKED(USkinWeightsPaintToolProperties, SourceSkeletalMesh))
224 Вызывает PropertiesToHide.Add(GET_MEMBER_NAME_CHECKED(USkinWeightsPaintToolProperties, SourceLOD))
225 Вызывает PropertiesToHide.Add(GET_MEMBER_NAME_CHECKED(USkinWeightsPaintToolProperties, SourceSkinWeightProfile))
226 Перебор — for (const FName PropertyToHide : PropertiesToHide)
228   Объявляет — TSharedRef<IPropertyHandle> Property = DetailBuilder.GetProperty(PropertyToHide);
229   Вызывает DetailBuilder.HideProperty(Property)
232 Вызывает PropertiesToHide.Reset()
233 Вызывает PropertiesToHide.Add(GET_MEMBER_NAME_CHECKED(UBrushBaseProperties, bSpecifyRadius))
234 Вызывает PropertiesToHide.Add(GET_MEMBER_NAME_CHECKED(UBrushBaseProperties, BrushSize))
235 Вызывает PropertiesToHide.Add(GET_MEMBER_NAME_CHECKED(UBrushBaseProperties, BrushStrength))
236 Вызывает PropertiesToHide.Add(GET_MEMBER_NAME_CHECKED(UBrushBaseProperties, BrushFalloffAmount))
237 Вызывает PropertiesToHide.Add(GET_MEMBER_NAME_CHECKED(UBrushBaseProperties, BrushRadius))
238 Перебор — for (const FName PropertyToHide : PropertiesToHide)
240   Объявляет — TSharedRef<IPropertyHandle> Property = DetailBuilder.GetProperty(PropertyToHide, UBrushBaseProperties::StaticClass());
241   Вызывает DetailBuilder.HideProperty(Property)
```

<a id="sym-96875"></a>

## FSkinWeightDetailCustomization::CustomizeDetails::__anon7c75ef460102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 74 · function

```
FSkinWeightDetailCustomization::CustomizeDetails::__anon7c75ef460102()
```

Лямбда AST · строки 74–76

```
73 Захват лямбды — [this]
75 Возвращает ToolSettings.IsValid() ? ToolSettings->EditingMode : EWeightEditMode::Brush
```

<a id="sym-96876"></a>

## FSkinWeightDetailCustomization::CustomizeDetails::__anon7c75ef460202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 78 · function

```
FSkinWeightDetailCustomization::CustomizeDetails::__anon7c75ef460202(EWeightEditMode Mode)
```

Лямбда AST · строки 78–88

```
77 Захват лямбды — [this]
79 Если (ToolSettings.IsValid())
81   Записывает в ToolSettings->EditingMode значение Mode
82   Вызывает ToolSettings->WeightTool->ToggleEditingMode()
83   Если (CurrentDetailBuilder)
85     Вызывает CurrentDetailBuilder->ForceRefreshDetails()
```

<a id="sym-96877"></a>

## FSkinWeightDetailCustomization::CustomizeDetails::__anon7c75ef460302

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 128 · function

```
FSkinWeightDetailCustomization::CustomizeDetails::__anon7c75ef460302()
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — [this]
129 Возвращает ToolSettings.IsValid() ? ToolSettings->ColorMode : EWeightColorMode::Greyscale
```

<a id="sym-96878"></a>

## FSkinWeightDetailCustomization::CustomizeDetails::__anon7c75ef460402

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 132 · function

```
FSkinWeightDetailCustomization::CustomizeDetails::__anon7c75ef460402(EWeightColorMode Mode)
```

Лямбда AST · строки 132–137

```
131 Захват лямбды — [this]
133 Если (ToolSettings.IsValid())
135   Вызывает ToolSettings->SetColorMode(Mode)
```

<a id="sym-96879"></a>

## FSkinWeightDetailCustomization::CustomizeDetails::__anon7c75ef460502

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 154 · function

```
FSkinWeightDetailCustomization::CustomizeDetails::__anon7c75ef460502(TFunction<void(USkinWeightsPaintToolProperties&, UMeshElementsVisualizerProperties&)> ApplyFn)
```

Лямбда AST · строки 154–175

```
153 Захват лямбды — [this, WeakThis]
155 Возвращает FSimpleDelegate::CreateLambda([this, WeakThis, ApplyFn]() { if (!WeakThis.IsValid()) { return; } USkinWeightsPaintToolProperties* Settings = ToolSettings.Get(); USkinWeightsPaintTool* WeightTool = Tool.Get(); if (!Settings) { return; } UMeshElementsVisualizer* Visualizer = WeightTool ? WeightTool->GetMeshElementsDisplay() : nullptr; if (Visualizer && Visualizer->Settings) { ApplyFn(*Settings, *Visualizer->Settings); } Settings->SaveConfig(); })
```

<a id="sym-96880"></a>

## FSkinWeightDetailCustomization::CustomizeDetails::__anon7c75ef460502::__anon7c75ef460602

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 156 · function

```
FSkinWeightDetailCustomization::CustomizeDetails::__anon7c75ef460502::__anon7c75ef460602()
```

Лямбда AST · строки 156–174

```
155 Захват лямбды — [this, WeakThis, ApplyFn]
157 Если (!WeakThis.IsValid())
159   Завершает вызов без значения
161 Объявляет — USkinWeightsPaintToolProperties* Settings = ToolSettings.Get();
162 Объявляет — USkinWeightsPaintTool* WeightTool = Tool.Get();
163 Если (!Settings)
165   Завершает вызов без значения
168 Объявляет — UMeshElementsVisualizer* Visualizer = WeightTool ? WeightTool->GetMeshElementsDisplay() : nullptr;
169 Если (Visualizer && Visualizer->Settings)
171   Вызывает ApplyFn(*Settings, *Visualizer->Settings)
173 Вызывает Settings->SaveConfig()
```

<a id="sym-96881"></a>

## FSkinWeightDetailCustomization::CustomizeDetails::__anon7c75ef460702

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 183 · function

```
FSkinWeightDetailCustomization::CustomizeDetails::__anon7c75ef460702(USkinWeightsPaintToolProperties& ToolProperties, UMeshElementsVisualizerProperties& VisualizerProperties)
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — []
184 Записывает в VisualizerProperties.bVisible значение ToolProperties.bShowGroupBoundaries
```

<a id="sym-96882"></a>

## FSkinWeightDetailCustomization::CustomizeDetails::__anon7c75ef460802

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 193 · function

```
FSkinWeightDetailCustomization::CustomizeDetails::__anon7c75ef460802(USkinWeightsPaintToolProperties& ToolProperties, UMeshElementsVisualizerProperties& VisualizerProperties)
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — []
194 Записывает в VisualizerProperties.GroupBoundaryColor значение ToolProperties.GroupBoundaryColor
```

<a id="sym-96883"></a>

## FSkinWeightDetailCustomization::CustomizeDetails::__anon7c75ef460902

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 203 · function

```
FSkinWeightDetailCustomization::CustomizeDetails::__anon7c75ef460902(USkinWeightsPaintToolProperties& ToolProperties, UMeshElementsVisualizerProperties& VisualizerProperties)
```

Лямбда AST · строки 203–205

```
202 Захват лямбды — []
204 Записывает в VisualizerProperties.ThicknessScale значение ToolProperties.GroupBoundaryThickness
```

<a id="sym-96884"></a>

## FSkinWeightDetailCustomization::AddBrushUI

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 245 · function

```
void FSkinWeightDetailCustomization::AddBrushUI(IDetailLayoutBuilder & DetailBuilder) const
```

AST · строки 245–515

```
248 Объявляет — IDetailCategoryBuilder& BrushCategory = DetailBuilder.EditCategory("Brush", FText::GetEmpty(), ECategoryPriority::Important);
251 Операция — BrushCategory.AddCustomRow(LOCTEXT("BrushModeCategory", "Brush Mode"), false) .WholeRowContent() [ SNew(SBox) .Padding(2.0f) [ SNew(SSegmentedControl<EWeightEditOperation>) .ToolTipText(LOCTEXT("BrushTooltip", "Select the operation to apply when using the brush.\n" "Add: applies the current weight plus the Strength value to the new weight.\n" "Replace: applies the current weight minus the Strength value to the new weight.\n" "Multiply: applies the current weight multiplied by the Strength value to the new weight.\n" "Relax: applies the average of the connected (by edge) vertex weights to the new vertex weight, blended by the Strength.")) .Value_Lambda([this]() { return ToolSettings.IsValid() ? ToolSettings->BrushMode : EWeightEditOperation::Add; }) .OnValueChanged_Lambda([this](EWeightEditOperation Mode) { if (ToolSettings.IsValid()) { ToolSettings->SetBrushMode(Mode); } }) +SSegmentedControl<EWeightEditOperation>::Slot(EWeightEditOperation::Add) .Text(LOCTEXT("BrushAddMode", "Add")) + SSegmentedControl<EWeightEditOperation>::Slot(EWeightEditOperation::Replace) .Text(LOCTEXT("BrushReplaceMode", "Replace")) + SSegmentedControl<EWeightEditOperation>::Slot(EWeightEditOperation::Multiply) .Text(LOCTEXT("BrushMultiplyMode", "Multiply")) + SSegmentedControl<EWeightEditOperation>::Slot(EWeightEditOperation::Relax) .Text(LOCTEXT("BrushRelaxMode", "Relax")) ] ]
287 Операция — BrushCategory.AddCustomRow(LOCTEXT("BrushFalloffModeCategory", "Brush Falloff Mode"), false) .WholeRowContent() [ SNew(SBox) .Padding(2.0f) [ SNew(SSegmentedControl<EWeightBrushFalloffMode>) .ToolTipText(LOCTEXT("BrushFalloffModeTooltip", "Surface: falloff is based on the distance along the surface from the brush center to nearby connected vertices.\n" "Volume: falloff is based on the straight-line distance from the brush center to surrounding vertices.\n")) .Value_Lambda([this]() { return ToolSettings.IsValid() ? ToolSettings->GetBrushConfig().FalloffMode : EWeightBrushFalloffMode::Surface; }) .OnValueChanged_Lambda([this](EWeightBrushFalloffMode Mode) { if (ToolSettings.IsValid()) { ToolSettings->SetFalloffMode(Mode); } }) +SSegmentedControl<EWeightBrushFalloffMode>::Slot(EWeightBrushFalloffMode::Surface) .Text(LOCTEXT("SurfaceMode", "Surface")) + SSegmentedControl<EWeightBrushFalloffMode>::Slot(EWeightBrushFalloffMode::Volume) .Text(LOCTEXT("VolumeMode", "Volume")) ] ]
315 Операция — BrushCategory.AddCustomRow(LOCTEXT("BrushSizeCategory", "Brush Radius"), false) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("BrushRadiusLabel", "Radius")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .ToolTipText(LOCTEXT("BrushRadiusTooltip", "The radius of the brush in scene units.")) ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.f) .FillWidth(1.0f) [ SNew(SSpinBox<float>) .MinValue(0.01f) .MaxSliderValue(20.f) .Value(10.0f) .SupportDynamicSliderMaxValue(true) .Value_Lambda([this]() { return ToolSettings.IsValid() ? ToolSettings->GetBrushConfig().Radius : 20.f; }) .OnValueChanged_Lambda([this](float NewValue) { if (ToolSettings.IsValid()) { ToolSettings->BrushRadius = NewValue; // Honour the user's Sync toggle: lockstep across modes when on, // per-mode save when off. OnPropertyModified will also see this via // PostEditChangeProperty and applies the same gate; the explicit write // here keeps the live slider responsive without depending on that round-trip. if (ToolSettings->bSyncBrushRadiusAcrossModes) { ToolSettings->SetSharedRadius(NewValue); } else { ToolSettings->GetBrushConfig().Radius = NewValue; } FPropertyChangedEvent PropertyChangedEvent(UBrushBaseProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UBrushBaseProperties, BrushRadius))); ToolSettings->PostEditChangeProperty(PropertyChangedEvent); } }) .OnValueCommitted_Lambda([this](float NewValue, ETextCommit::Type CommitType) { if (ToolSettings.IsValid()) { ToolSettings->SaveConfig(); } }) ] + SHorizontalBox::Slot() .Padding(2.f) .AutoWidth() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .IsChecked_Lambda([this]() -> ECheckBoxState { const bool bSync = ToolSettings.IsValid() && ToolSettings->bSyncBrushRadiusAcrossModes; return bSync ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](const ECheckBoxState NewState) { if (!ToolSettings.IsValid()) return; const bool bNewSync = (NewState == ECheckBoxState::Checked); ToolSettings->bSyncBrushRadiusAcrossModes = bNewSync; // Snap-on-enable: when re-linking, push the live radius to every per-mode config // so toggling on never silently drops the active value. if (bNewSync) { ToolSettings->SetSharedRadius(ToolSettings->BrushRadius); } ToolSettings->SaveConfig(); }) .Padding(2.0f) .ToolTipText(LOCTEXT("SyncBrushRadiusTooltip", "When linked, the brush radius is shared across all brush modes. " "When unlinked, each mode remembers its own radius.")) .HAlign(HAlign_Center) [ SNew(SImage) .Image_Lambda([this]() { const bool bSync = ToolSettings.IsValid() && ToolSettings->bSyncBrushRadiusAcrossModes; return FAppStyle::GetBrush(bSync ? "Icons.Link" : "Icons.Unlink"); }) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
409 Операция — BrushCategory.AddCustomRow(LOCTEXT("BrushStrengthCategory", "Brush Strength"), false) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("BrushStrengthLabel", "Strength")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .ToolTipText(LOCTEXT("BrushStrengthTooltip", "The strength of the effect on the weights. Exact effect depends on the Brush mode.")) ] .ValueContent() [ SNew(SSpinBox<float>) .MinValue(0.f) .MaxValue(1.0f) .MaxSliderValue(1.0f) .Value(1.0f) .Value_Lambda([this]() { return ToolSettings.IsValid() ? ToolSettings->GetBrushConfig().Strength : 1.f; }) .OnValueChanged_Lambda([this](float NewValue) { if (ToolSettings.IsValid()) { ToolSettings->BrushStrength = NewValue; ToolSettings->GetBrushConfig().Strength = NewValue; FPropertyChangedEvent PropertyChangedEvent(UBrushBaseProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UBrushBaseProperties, BrushStrength))); ToolSettings->PostEditChangeProperty(PropertyChangedEvent); } }) .OnValueCommitted_Lambda([this](float NewValue, ETextCommit::Type CommitType) { if (ToolSettings.IsValid()) { ToolSettings->SaveConfig(); } }) ]
447 Операция — BrushCategory.AddCustomRow(LOCTEXT("BrushFalloffCategory", "Brush Falloff"), false) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("BrushFalloffLabel", "Falloff")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .ToolTipText(LOCTEXT("BrushFalloffTooltip", "At 0, the brush has no falloff. At 1 it has exponential falloff.")) ] .ValueContent() [ SNew(SSpinBox<float>) .MinValue(0.f) .MaxValue(1.f) .Value_Lambda([this]() { return ToolSettings.IsValid() ? ToolSettings->GetBrushConfig().Falloff : 1.f; }) .OnValueChanged_Lambda([this](float NewValue) { if (ToolSettings.IsValid()) { ToolSettings->BrushFalloffAmount = NewValue; ToolSettings->GetBrushConfig().Falloff = NewValue; FPropertyChangedEvent PropertyChangedEvent(UBrushBaseProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UBrushBaseProperties, BrushFalloffAmount))); ToolSettings->PostEditChangeProperty(PropertyChangedEvent); } }) .OnValueCommitted_Lambda([this](float NewValue, ETextCommit::Type CommitType) { if (ToolSettings.IsValid()) { ToolSettings->SaveConfig(); } }) ]
483 Операция — BrushCategory.AddCustomRow(LOCTEXT("BrushAccumulateCategory", "Brush Accumulate"), false) .Visibility(TAttribute<EVisibility>::CreateLambda([this]() { const bool bIsRelax = ToolSettings.IsValid() && ToolSettings->BrushMode == EWeightEditOperation::Relax; return bIsRelax ? EVisibility::Visible : EVisibility::Collapsed; })) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("BrushAccumulateLabel", "Accumulate")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .ToolTipText(LOCTEXT("BrushAccumulateTooltip", "When enabled, repeated strokes over the same area continue to smooth. " "When disabled, each stroke produces a single bounded result.")) ] .ValueContent() [ SNew(SCheckBox) .IsChecked_Lambda([this]() { const bool bChecked = ToolSettings.IsValid() && ToolSettings->RelaxBrushAdvancedConfig.bAccumulate; return bChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { if (ToolSettings.IsValid()) { ToolSettings->RelaxBrushAdvancedConfig.bAccumulate = (NewState == ECheckBoxState::Checked); ToolSettings->SaveConfig(); } }) ]
```

<a id="sym-96885"></a>

## FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef460a02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 265 · function

```
FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef460a02()
```

Лямбда AST · строки 265–267

```
264 Захват лямбды — [this]
266 Возвращает ToolSettings.IsValid() ? ToolSettings->BrushMode : EWeightEditOperation::Add
```

<a id="sym-96886"></a>

## FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef460b02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 269 · function

```
FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef460b02(EWeightEditOperation Mode)
```

Лямбда AST · строки 269–274

```
268 Захват лямбды — [this]
270 Если (ToolSettings.IsValid())
272   Вызывает ToolSettings->SetBrushMode(Mode)
```

<a id="sym-96887"></a>

## FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef460c02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 298 · function

```
FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef460c02()
```

Лямбда AST · строки 298–300

```
297 Захват лямбды — [this]
299 Возвращает ToolSettings.IsValid() ? ToolSettings->GetBrushConfig().FalloffMode : EWeightBrushFalloffMode::Surface
```

<a id="sym-96888"></a>

## FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef460d02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 302 · function

```
FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef460d02(EWeightBrushFalloffMode Mode)
```

Лямбда AST · строки 302–307

```
301 Захват лямбды — [this]
303 Если (ToolSettings.IsValid())
305   Вызывает ToolSettings->SetFalloffMode(Mode)
```

<a id="sym-96889"></a>

## FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef460e02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 336 · function

```
FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef460e02()
```

Лямбда AST · строки 336–338

```
335 Захват лямбды — [this]
337 Возвращает ToolSettings.IsValid() ? ToolSettings->GetBrushConfig().Radius : 20.f
```

<a id="sym-96890"></a>

## FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef460f02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 340 · function

```
FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef460f02(float NewValue)
```

Лямбда AST · строки 340–359

```
339 Захват лямбды — [this]
341 Если (ToolSettings.IsValid())
343   Записывает в ToolSettings->BrushRadius значение NewValue
348   Если (ToolSettings->bSyncBrushRadiusAcrossModes)
350     Вызывает ToolSettings->SetSharedRadius(NewValue)
352   Иначе
354     Записывает в ToolSettings->GetBrushConfig().Radius значение NewValue
356   Объявляет — FPropertyChangedEvent PropertyChangedEvent(UBrushBaseProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UBrushBaseProperties, BrushRadius)));
357   Вызывает ToolSettings->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-96891"></a>

## FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef461002

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 361 · function

```
FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef461002(float NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 361–366

```
360 Захват лямбды — [this]
362 Если (ToolSettings.IsValid())
364   Вызывает ToolSettings->SaveConfig()
```

<a id="sym-96892"></a>

## FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef461102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 375 · function

```
ECheckBoxState FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef461102()
```

Лямбда AST · строки 375–378

```
374 Захват лямбды — [this]
376 Объявляет — const bool bSync = ToolSettings.IsValid() && ToolSettings->bSyncBrushRadiusAcrossModes;
377 Возвращает bSync ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-96893"></a>

## FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef461202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 380 · function

```
FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef461202(const ECheckBoxState NewState)
```

Лямбда AST · строки 380–391

```
379 Захват лямбды — [this]
381 Если (!ToolSettings.IsValid())
381   Завершает вызов без значения
382 Объявляет — const bool bNewSync = (NewState == ECheckBoxState::Checked);
383 Записывает в ToolSettings->bSyncBrushRadiusAcrossModes значение bNewSync
386 Если (bNewSync)
388   Вызывает ToolSettings->SetSharedRadius(ToolSettings->BrushRadius)
390 Вызывает ToolSettings->SaveConfig()
```

<a id="sym-96894"></a>

## FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef461302

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 400 · function

```
FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef461302()
```

Лямбда AST · строки 400–403

```
399 Захват лямбды — [this]
401 Объявляет — const bool bSync = ToolSettings.IsValid() && ToolSettings->bSyncBrushRadiusAcrossModes;
402 Возвращает FAppStyle::GetBrush(bSync ? "Icons.Link" : "Icons.Unlink")
```

<a id="sym-96895"></a>

## FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef461402

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 425 · function

```
FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef461402()
```

Лямбда AST · строки 425–427

```
424 Захват лямбды — [this]
426 Возвращает ToolSettings.IsValid() ? ToolSettings->GetBrushConfig().Strength : 1.f
```

<a id="sym-96896"></a>

## FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef461502

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 429 · function

```
FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef461502(float NewValue)
```

Лямбда AST · строки 429–437

```
428 Захват лямбды — [this]
430 Если (ToolSettings.IsValid())
432   Записывает в ToolSettings->BrushStrength значение NewValue
433   Записывает в ToolSettings->GetBrushConfig().Strength значение NewValue
434   Объявляет — FPropertyChangedEvent PropertyChangedEvent(UBrushBaseProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UBrushBaseProperties, BrushStrength)));
435   Вызывает ToolSettings->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-96897"></a>

## FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef461602

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 439 · function

```
FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef461602(float NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 439–444

```
438 Захват лямбды — [this]
440 Если (ToolSettings.IsValid())
442   Вызывает ToolSettings->SaveConfig()
```

<a id="sym-96898"></a>

## FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef461702

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 461 · function

```
FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef461702()
```

Лямбда AST · строки 461–463

```
460 Захват лямбды — [this]
462 Возвращает ToolSettings.IsValid() ? ToolSettings->GetBrushConfig().Falloff : 1.f
```

<a id="sym-96899"></a>

## FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef461802

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 465 · function

```
FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef461802(float NewValue)
```

Лямбда AST · строки 465–473

```
464 Захват лямбды — [this]
466 Если (ToolSettings.IsValid())
468   Записывает в ToolSettings->BrushFalloffAmount значение NewValue
469   Записывает в ToolSettings->GetBrushConfig().Falloff значение NewValue
470   Объявляет — FPropertyChangedEvent PropertyChangedEvent(UBrushBaseProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UBrushBaseProperties, BrushFalloffAmount)));
471   Вызывает ToolSettings->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-96900"></a>

## FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef461902

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 475 · function

```
FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef461902(float NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 475–480

```
474 Захват лямбды — [this]
476 Если (ToolSettings.IsValid())
478   Вызывает ToolSettings->SaveConfig()
```

<a id="sym-96901"></a>

## FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef461a02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 485 · function

```
FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef461a02()
```

Лямбда AST · строки 485–488

```
484 Захват лямбды — [this]
486 Объявляет — const bool bIsRelax = ToolSettings.IsValid() && ToolSettings->BrushMode == EWeightEditOperation::Relax;
487 Возвращает bIsRelax ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-96902"></a>

## FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef461b02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 502 · function

```
FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef461b02()
```

Лямбда AST · строки 502–505

```
501 Захват лямбды — [this]
503 Объявляет — const bool bChecked = ToolSettings.IsValid() && ToolSettings->RelaxBrushAdvancedConfig.bAccumulate;
504 Возвращает bChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-96903"></a>

## FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef461c02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 507 · function

```
FSkinWeightDetailCustomization::AddBrushUI::__anon7c75ef461c02(ECheckBoxState NewState)
```

Лямбда AST · строки 507–513

```
506 Захват лямбды — [this]
508 Если (ToolSettings.IsValid())
510   Записывает в ToolSettings->RelaxBrushAdvancedConfig.bAccumulate значение (NewState == ECheckBoxState::Checked)
511   Вызывает ToolSettings->SaveConfig()
```

<a id="sym-96904"></a>

## FSkinWeightDetailCustomization::AddSelectionUI

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 517 · function

```
void FSkinWeightDetailCustomization::AddSelectionUI(IDetailLayoutBuilder & DetailBuilder) const
```

AST · строки 517–1632

```
520 Объявляет — IDetailCategoryBuilder& EditSelectionCategory = DetailBuilder.EditCategory("Edit Selection", FText::GetEmpty(), ECategoryPriority::Important);
521 Вызывает EditSelectionCategory.InitiallyCollapsed(true)
524 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(MakeShared<FUICommandList>(), FMultiBoxCustomization::None);
525 Вызывает ToolbarBuilder.SetStyle(FModelingToolsEditorModeStyle::Get().Get(), "PolyEd.SelectionToolbar")
526 Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed)
528 Вызывает ToolbarBuilder.BeginSection("SelectionFilter")
529 Вызывает ToolbarBuilder.BeginBlockGroup()
531 Объявляет — auto AddToggleButtonForBool = [&ToolbarBuilder, this](EComponentSelectionMode Mode, const FText& Label, const FText& Tooltip, const FName IconName) { ToolbarBuilder.AddToolBarButton(FUIAction( FExecuteAction::CreateLambda([this, Mode]() { if (ToolSettings.IsValid()) { const bool bConvertSelection = FSlateApplication::Get().GetModifierKeys().IsControlDown(); ToolSettings->SetComponentSelectionMode(Mode, bConvertSelection); } }), FCanExecuteAction::CreateLambda([this]() { return ToolSettings.IsValid() ? ToolSettings->EditingMode == EWeightEditMode::Mesh : false; }), FIsActionChecked::CreateLambda([this, Mode]() { return ToolSettings.IsValid() ? ToolSettings->ComponentSelectionMode == Mode : false; })), NAME_None, // Extension hook Label, // Label Tooltip, // Tooltip FSlateIcon(FModelingToolsEditorModeStyle::Get()->GetStyleSetName(), IconName), EUserInterfaceActionType::ToggleButton); };
557 Вызывает AddToggleButtonForBool( EComponentSelectionMode::Vertices, LOCTEXT("VerticesLabel", "Vertices"), LOCTEXT("VerticesTooltip", "Select mesh vertices. Ctrl-clicking converts the current selection to vertices."), "PolyEd.SelectCorners")
562 Вызывает AddToggleButtonForBool( EComponentSelectionMode::Edges, LOCTEXT("EdgesLabel", "Edges"), LOCTEXT("EdgesTooltip", "Select mesh edges. Ctrl-clicking converts the current selection to edges."), "PolyEd.SelectEdges")
567 Вызывает AddToggleButtonForBool( EComponentSelectionMode::Faces, LOCTEXT("FacesLabel", "Faces"), LOCTEXT("FacesTooltip", "Select mesh faces. Ctrl-clicking converts the current selection to faces."), "PolyEd.SelectFaces")
573 Вызывает ToolbarBuilder.EndBlockGroup()
574 Вызывает ToolbarBuilder.EndSection()
577 Операция — EditSelectionCategory.AddCustomRow(LOCTEXT("EditSelectionRow", "Edit Selection"), false) .WholeRowContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.0f, WeightEditVerticalPadding) [ SNew(SHorizontalBox) // Selection Modes +SHorizontalBox::Slot() [ ToolbarBuilder.MakeWidget() ] // Isolate selection +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .Style(FSkeletalMeshModelingToolsStyle::Get(), "SkeletalMeshModelingTools.ToggleButtonCheckbox") .HAlign(HAlign_Center) .ToolTipText(LOCTEXT("IsolateSelectedTooltip", "Shows only the selected faces in the viewport.\n" "Weight editing operations will not affect hidden vertices.\n" "NOTE: This only works on the target (main) mesh.")) .IsEnabled_Lambda([this]() { if (Tool.IsValid()) { // isolated selection only available on main mesh (for now) const bool bHasSelection = Tool->GetMainMeshSelector()->IsAnyComponentSelected(); const bool bAlreadyIsolatingSelection = !Tool->GetSelectionIsolator()->CanIsolate(); return bHasSelection || bAlreadyIsolatingSelection; } return false; }) .IsChecked_Lambda([this]() { if (Tool.IsValid()) { const bool bAlreadyIsolatingSelection = !Tool->GetSelectionIsolator()->CanIsolate(); return bAlreadyIsolatingSelection ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState InCheckBoxState) { if (UWeightToolSelectionIsolator* SelectionIsolator = Tool.IsValid() ? Tool->GetSelectionIsolator() : nullptr) { if (InCheckBoxState == ECheckBoxState::Checked) { SelectionIsolator->IsolateSelectionAsTransaction(); } else { SelectionIsolator->UnIsolateSelectionAsTransaction(); } } }) [ SNew(STextBlock) .Text_Lambda([this]() { if (!Tool.IsValid() || !Tool->GetSelectionIsolator()->CanIsolate()) { return LOCTEXT("ShowAllButtonLabel", "Show Full Mesh"); } return LOCTEXT("IsolateButtonLabel", "Isolate Selected"); }) ] ] ] ] // GROW / SHRINK / FLOOD +SVerticalBox::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2.f, WeightEditVerticalPadding) [ SNew(SButton) .IsEnabled_Lambda([this] { return Tool.IsValid() ? Tool->GetActiveMeshSelector()->IsAnyComponentSelected() : false; }) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("GrowSelectionButtonLabel", "Grow")) .ToolTipText(LOCTEXT("GrowSelectionTooltip", "Grow the current selection by adding connected neighbors to current selection.\n")) .OnClicked_Lambda([this]() { if (Tool.IsValid()) { Tool->GetActiveMeshSelector()->GrowSelection(); } return FReply::Handled(); }) ] +SHorizontalBox::Slot() .Padding(2.f, WeightEditVerticalPadding) [ SNew(SButton) .IsEnabled_Lambda([this] { return Tool.IsValid() ? Tool->GetActiveMeshSelector()->IsAnyComponentSelected() : false; }) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("ShrinkSelectionButtonLabel", "Shrink")) .ToolTipText(LOCTEXT("ShrinkSelectionTooltip", "Shrink the current selection by removing components on the border of the current selection.\n")) .OnClicked_Lambda([this]() { if (Tool.IsValid()) { Tool->GetActiveMeshSelector()->ShrinkSelection(); } return FReply::Handled(); }) ] +SHorizontalBox::Slot() .Padding(2.f, WeightEditVerticalPadding) [ SNew(SButton) .IsEnabled_Lambda([this] { return Tool.IsValid() ? Tool->GetActiveMeshSelector()->IsAnyComponentSelected() : false; }) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("FloodSelectionButtonLabel", "Flood")) .ToolTipText(LOCTEXT("FloodSelectionTooltip", "Flood the current selection by adding all connected components to the current selection.\n")) .OnClicked_Lambda([this]() { if (Tool.IsValid()) { Tool->GetActiveMeshSelector()->FloodSelection(); } return FReply::Handled(); }) ] ] // SELECT AFFECTED VERTICES +SVerticalBox::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2.f, WeightEditVerticalPadding) [ SNew(SButton) .IsEnabled_Lambda([this] { // only allow selecting affected vertices on the target/main mesh return ToolSettings.IsValid() ? ToolSettings->MeshSelectMode == EMeshTransferOption::Target : false; }) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("AffectedSelectionButtonLabel", "Affected")) .ToolTipText(LOCTEXT("AffectedSelectionTooltip", "Select vertices that are affected by the currently selected bone(s).\n" "Holding Shift or Ctrl will add or subtract affected vertices from the current selection.")) .OnClicked_Lambda([this]() { if (Tool.IsValid()) { Tool->SelectAffected(); } return FReply::Handled(); }) ] +SHorizontalBox::Slot() .Padding(2.f, WeightEditVerticalPadding) [ SNew(SButton) .IsEnabled_Lambda([this] { return Tool.IsValid() ? Tool->GetActiveMeshSelector()->IsAnyComponentSelected() : false; }) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("BorderSelectionButtonLabel", "Convert to Border")) .ToolTipText(LOCTEXT("BorderSelectionTooltip", "Select vertices on the border of the current selection.")) .OnClicked_Lambda([this]() { if (Tool.IsValid()) { Tool->GetActiveMeshSelector()->SelectBorder(); } return FReply::Handled(); }) ] ] // SELECT BY INFLUENCE COUNT +SVerticalBox::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2.f, WeightEditVerticalPadding) [ SNew(SButton) .IsEnabled_Lambda([this] { // only allow selecting affected vertices on the target/main mesh return ToolSettings.IsValid() ? ToolSettings->MeshSelectMode == EMeshTransferOption::Target : false; }) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("InfluenceCountSelectionButtonLabel", "Influence Count")) .ToolTipText(LOCTEXT("InfluenceCountSelectionTooltip", "Select vertices that are affected by at least N influences.")) .OnClicked_Lambda([this]() { if (Tool.IsValid()) { Tool->SelectByInfluenceCount(Tool->GetWeightToolProperties()->ClampSelectValue); } return FReply::Handled(); }) ] +SHorizontalBox::Slot() .Padding(2.f, WeightEditVerticalPadding) [ SNew(SSpinBox<int32>) .MinValue(1) .MaxValue(24) .Value_Lambda([this]() { return ToolSettings.IsValid() ? ToolSettings->ClampSelectValue : 8; }) .OnValueChanged_Lambda([this](int32 NewValue) { if (ToolSettings.IsValid()) { ToolSettings->ClampSelectValue = NewValue; } }) .OnValueCommitted_Lambda([this](int32 NewValue, ETextCommit::Type CommitType) { if (ToolSettings.IsValid()) { ToolSettings->SaveConfig(); } }) ] ] ]
846 Объявляет — IDetailCategoryBuilder& EditWeightsCategory = DetailBuilder.EditCategory("Edit Weights", FText::GetEmpty(), ECategoryPriority::Important);
847 Вызывает EditWeightsCategory.InitiallyCollapsed(true)
849 Операция — EditWeightsCategory.AddCustomRow(LOCTEXT("SelectMessageRow", "Select Vertices"), false) .WholeRowContent() .VAlign(VAlign_Center) [ SNew(STextBlock) .Visibility_Lambda([this]() { return Tool.IsValid() && !Tool->HasActiveSelectionOnMainMesh() ? EVisibility::Visible : EVisibility::Collapsed; }) .Text_Lambda([this]() { return LOCTEXT("NothingSelectedLabel", "Select vertices on target mesh to edit weights..."); }) ]
865 Вызывает ToolSettings->DirectEditState.Reset()
866 Операция — EditWeightsCategory.AddCustomRow(LOCTEXT("FloodWeightsRow", "Flood Weights Slider"), false) .WholeRowContent() [ SNew(SHorizontalBox) .IsEnabled_Lambda([this] { return Tool.IsValid() && Tool->HasActiveSelectionOnMainMesh(); }) +SHorizontalBox::Slot() [ SNew(SSegmentedControl<EWeightEditOperation>) .ToolTipText(LOCTEXT("InteractiveEditModeTooltip", "Add: applies the current weight plus the flood value to the new weight.\n" "Multiply: applies the current weight multiplied by the flood value to the new weight.\n" "This operation applies interactively while dragging the slider. It operates on the currently selected vertices.")) .Value_Lambda([this]() { return ToolSettings.IsValid() ? ToolSettings->DirectEditState.EditMode : EWeightEditOperation::Add; }) .OnValueChanged_Lambda([this](EWeightEditOperation Mode) { if(ToolSettings.IsValid()) { ToolSettings->DirectEditState.EditMode = Mode; ToolSettings->DirectEditState.Reset(); } }) +SSegmentedControl<EWeightEditOperation>::Slot(EWeightEditOperation::Add) .Text(LOCTEXT("BrushAddMode", "Add")) + SSegmentedControl<EWeightEditOperation>::Slot(EWeightEditOperation::Multiply) .Text(LOCTEXT("BrushMultiplyMode", "Multiply")) ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SSpinBox<float>) .Visibility_Lambda([this]() { const bool bIsVisible = ToolSettings.IsValid() && ToolSettings->DirectEditState.EditMode != EWeightEditOperation::Relax; return bIsVisible ? EVisibility::Visible : EVisibility::Collapsed; }) .MinSliderValue_Lambda([this]() { return ToolSettings.IsValid() ? ToolSettings->DirectEditState.GetModeMinValue() : 0.f; }) .MaxSliderValue_Lambda([this]() { return ToolSettings.IsValid() ? ToolSettings->DirectEditState.GetModeMaxValue() : 0.f; }) .MinValue_Lambda([this]() { return ToolSettings.IsValid() ? ToolSettings->DirectEditState.GetModeMinValue() : 0.f; }) .MaxValue_Lambda([this]() { return ToolSettings.IsValid() ? ToolSettings->DirectEditState.GetModeMaxValue() : 0.f; }) .Value_Lambda([this]() { return ToolSettings.IsValid() ? ToolSettings->DirectEditState.CurrentValue : 0.f; }) .OnValueChanged_Lambda([this](float NewValue) { if (ToolSettings.IsValid()) { ToolSettings->DirectEditState.CurrentValue = NewValue; if (ToolSettings->DirectEditState.bInTransaction) { float Value = NewValue; if (ToolSettings->DirectEditState.EditMode == EWeightEditOperation::Add) { Value = NewValue - ToolSettings->DirectEditState.StartValue; } if (Tool.IsValid()) { constexpr bool bShouldTransact = false; Tool->EditWeightsOnVertices( Tool->GetCurrentBoneIndex(), Value, 0, // iterations ToolSettings->DirectEditState.EditMode, Tool->GetMainMeshSelector()->GetSelectedVertices(), bShouldTransact); } } } }) .OnValueCommitted_Lambda([this](float NewValue, ETextCommit::Type CommitType) { if (ToolSettings.IsValid()) { if (!ToolSettings->DirectEditState.bInTransaction) { if (Tool.IsValid()) { constexpr bool bShouldTransact = true; Tool->EditWeightsOnVertices( Tool->GetCurrentBoneIndex(), NewValue, 0, // iterations ToolSettings->DirectEditState.EditMode, Tool->GetMainMeshSelector()->GetSelectedVertices(), bShouldTransact); } } ToolSettings->DirectEditState.bInTransaction = false; } }) .OnBeginSliderMovement_Lambda([this]() { if (ToolSettings.IsValid()) { ToolSettings->DirectEditState.StartValue = ToolSettings->DirectEditState.CurrentValue; ToolSettings->DirectEditState.bInTransaction = true; } if (Tool.IsValid()) { Tool->BeginChange(); } }) .OnEndSliderMovement_Lambda([this](float) { const FText TransactionLabel = LOCTEXT("FloodWeightChange", "Flood weights on vertices."); if (Tool.IsValid()) { Tool->EndChange(TransactionLabel); } if (ToolSettings.IsValid()) { ToolSettings->DirectEditState.bInTransaction = false; // reset multiply slider if (ToolSettings->DirectEditState.EditMode == EWeightEditOperation::Multiply) { // multiplying operation is always relative to 1.0 ToolSettings->DirectEditState.CurrentValue = 1.0f; ToolSettings->DirectEditState.StartValue = 1.0f; } // reset add slider if (ToolSettings->DirectEditState.EditMode == EWeightEditOperation::Add) { // add operation is always relative to 0.0 ToolSettings->DirectEditState.CurrentValue = 0.0f; ToolSettings->DirectEditState.StartValue = 0.0f; } } }) .ToolTipText(LOCTEXT("FloodWeightsToolTip", "Drag the slider to interactively adjust weights on the selected vertices.")) ] ] ]
1030 Операция — EditWeightsCategory.AddCustomRow(LOCTEXT("AddWeightsRow", "Add"), false) .WholeRowContent() [ SNew(SVerticalBox) .IsEnabled_Lambda([this] { return Tool.IsValid() ? Tool->HasActiveSelectionOnMainMesh() : false; }) + SVerticalBox::Slot() .Padding(WeightEditHorizontalPadding, WeightEditVerticalPadding) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SBox) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("AddWeightsButtonLabel", "Add")) .ToolTipText(LOCTEXT("AddButtonTooltip", "Add: applies the current weight plus the flood value to the new weight.\n" "This operation applies to the currently selected vertices.")) .OnClicked_Lambda([this]() { if (Tool.IsValid() && ToolSettings.IsValid()) { constexpr bool bShouldTransact = true; Tool->EditWeightsOnVertices( Tool->GetCurrentBoneIndex(), ToolSettings->AddStrength, 0, // iterations EWeightEditOperation::Add, Tool->GetMainMeshSelector()->GetSelectedVertices(), bShouldTransact); } return FReply::Handled(); }) ] ] +SHorizontalBox::Slot() [ SNew(SSpinBox<float>) .MinValue(0) .MaxValue(1) .ToolTipText(LOCTEXT("AddWeightsSliderToolTip", "Adjust the value to Add to the selected vertices.")) .Value_Lambda([this]() { return ToolSettings.IsValid() ? ToolSettings->AddStrength : 1.f; }) .OnValueChanged_Lambda([this](float NewValue) { if (ToolSettings.IsValid()) { ToolSettings->AddStrength = NewValue; } }) .OnValueCommitted_Lambda([this](float NewValue, ETextCommit::Type CommitType) { if (ToolSettings.IsValid()) { ToolSettings->SaveConfig(); } }) ] ] ]
1100 Операция — EditWeightsCategory.AddCustomRow(LOCTEXT("ReplaceWeightsRow", "Replace"), false) .WholeRowContent() [ SNew(SVerticalBox) .IsEnabled_Lambda([this] { return Tool.IsValid() ? Tool->HasActiveSelectionOnMainMesh() : false; }) + SVerticalBox::Slot() .Padding(WeightEditHorizontalPadding, WeightEditVerticalPadding) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SBox) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("ReplaceWeightsButtonLabel", "Replace")) .ToolTipText(LOCTEXT("ReplaceButtonTooltip", "Replace: the weight of selected vertices is replaced by the specified value.\n" "This operation applies to the currently selected vertices.")) .OnClicked_Lambda([this]() { if (Tool.IsValid() && ToolSettings.IsValid()) { constexpr bool bShouldTransact = true; Tool->EditWeightsOnVertices( Tool->GetCurrentBoneIndex(), ToolSettings->ReplaceValue, 0, // iterations EWeightEditOperation::Replace, Tool->GetMainMeshSelector()->GetSelectedVertices(), bShouldTransact); } return FReply::Handled(); }) ] ] +SHorizontalBox::Slot() [ SNew(SSpinBox<float>) .MinValue(0.f) .MaxValue(1.f) .ToolTipText(LOCTEXT("ReplaceWeightsSliderToolTip", "Adjust the value to Replace on the selected vertices.")) .Value_Lambda([this]() { return ToolSettings.IsValid() ? ToolSettings->ReplaceValue : 1.f; }) .OnValueChanged_Lambda([this](float NewValue) { if (ToolSettings.IsValid()) { ToolSettings->ReplaceValue = NewValue; } }) .OnValueCommitted_Lambda([this](float NewValue, ETextCommit::Type CommitType) { if (ToolSettings.IsValid()) { ToolSettings->SaveConfig(); } }) ] ] ]
1171 Операция — EditWeightsCategory.AddCustomRow(LOCTEXT("AverageWeightsRow", "Average"), false) .WholeRowContent() [ SNew(SVerticalBox) .IsEnabled_Lambda([this]{ return Tool->HasActiveSelectionOnMainMesh(); }) + SVerticalBox::Slot() .Padding(WeightEditHorizontalPadding, WeightEditVerticalPadding) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SBox) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("AverageWeightsButtonLabel", "Average")) .ToolTipText(LOCTEXT("AverageButtonTooltip", "Weights on all selected vertices are set to the average of all selected vertices.")) .OnClicked_Lambda([this]() { if (ToolSettings.IsValid()) { ToolSettings->WeightTool->AverageWeights(ToolSettings->AverageStrength); } return FReply::Handled(); }) ] ] +SHorizontalBox::Slot() [ SNew(SSpinBox<float>) .MinValue(0.f) .MaxValue(1.f) .ToolTipText(LOCTEXT("AverageWeightsSliderToolTip", "Blend the amount to Average the weights on the selected vertices.")) .Value_Lambda([this]() { return ToolSettings.IsValid() ? ToolSettings->AverageStrength : 1.f; }) .OnValueChanged_Lambda([this](float NewValue) { if (ToolSettings.IsValid()) { ToolSettings->AverageStrength = NewValue; } }) .OnValueCommitted_Lambda([this](float NewValue, ETextCommit::Type CommitType) { if (ToolSettings.IsValid()) { ToolSettings->SaveConfig(); } }) ] ] ]
1231 Операция — EditWeightsCategory.AddCustomRow(LOCTEXT("RelaxWeightsRow", "Relax"), false) .WholeRowContent() [ SNew(SVerticalBox) .IsEnabled_Lambda([this] { return Tool.IsValid() ? Tool->HasActiveSelectionOnMainMesh() : false; }) + SVerticalBox::Slot() .Padding(WeightEditHorizontalPadding, WeightEditVerticalPadding) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SBox) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("RelaxWeightsButtonLabel", "Relax")) .ToolTipText(LOCTEXT("RelaxButtonTooltip", "Relax: the weight of each selected vertex is replaced by the average of it's neighbors. \n" "This smooths weights across the mesh.")) .OnClicked_Lambda([this]() { if (Tool.IsValid() && ToolSettings.IsValid()) { constexpr bool bShouldTransact = true; constexpr int32 DefaultRelaxIterations = 5; // provides a reasonable falloff distance Tool->EditWeightsOnVertices( Tool->GetCurrentBoneIndex(), ToolSettings->RelaxStrength, DefaultRelaxIterations, EWeightEditOperation::Relax, Tool->GetMainMeshSelector()->GetSelectedVertices(), bShouldTransact); } return FReply::Handled(); }) ] ] +SHorizontalBox::Slot() [ SNew(SSpinBox<float>) .MinValue(0) .MaxValue(1) .ToolTipText(LOCTEXT("RelaxWeightsSliderToolTip", "Blend the amount to Relax the weights on the selected vertices.")) .Value_Lambda([this]() { return ToolSettings.IsValid() ? ToolSettings->RelaxStrength : 0.5f; }) .OnValueChanged_Lambda([this](float NewValue) { if (ToolSettings.IsValid()) { ToolSettings->RelaxStrength = NewValue; } }) .OnValueCommitted_Lambda([this](float NewValue, ETextCommit::Type CommitType) { if (ToolSettings.IsValid()) { ToolSettings->SaveConfig(); } }) ] ] ]
1302 Операция — EditWeightsCategory.AddCustomRow(LOCTEXT("MirrorWeightsRow", "Mirror"), false) .WholeRowContent() [ SNew(SVerticalBox) .IsEnabled_Lambda([this]{ return Tool->HasActiveSelectionOnMainMesh(); }) + SVerticalBox::Slot() .Padding(WeightEditHorizontalPadding, WeightEditVerticalPadding) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(WeightEditingLabelsPercent) [ SNew(STextBlock) .Text(LOCTEXT("MirrorPlaneLabel", "Mirror Plane")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .ToolTipText(LOCTEXT("MirrorPlaneTooltip", "The plane to copy weights across.")) ] +SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SSegmentedControl<EAxis::Type>) .ToolTipText(LOCTEXT("MirrorAxisTooltip", "X: copies weights across the YZ plane.\n" "Y: copies weights across the XZ plane.\n" "Z: copies weights across the XY plane.")) .Value_Lambda([this]() { return ToolSettings.IsValid() ? ToolSettings->MirrorAxis : TEnumAsByte<EAxis::Type>(EAxis::X); }) .OnValueChanged_Lambda([this](EAxis::Type Mode) { if (ToolSettings.IsValid()) { ToolSettings->MirrorAxis = Mode; } }) + SSegmentedControl<EAxis::Type>::Slot(EAxis::X) .Text(LOCTEXT("MirrorXLabel", "X")) + SSegmentedControl<EAxis::Type>::Slot(EAxis::Y) .Text(LOCTEXT("MirrorYLabel", "Y")) + SSegmentedControl<EAxis::Type>::Slot(EAxis::Z) .Text(LOCTEXT("MirrorZLabel", "Z")) ] +SHorizontalBox::Slot() [ SNew(SSegmentedControl<EMirrorDirection>) .ToolTipText(LOCTEXT("MirrorDirectionTooltip", "The direction that determines what side of the plane to copy weights from.")) .Value_Lambda([this]() { return ToolSettings.IsValid() ? ToolSettings->MirrorDirection : EMirrorDirection::PositiveToNegative; }) .OnValueChanged_Lambda([this](EMirrorDirection Mode) { if (ToolSettings.IsValid()) { ToolSettings->MirrorDirection = Mode; } }) + SSegmentedControl<EMirrorDirection>::Slot(EMirrorDirection::PositiveToNegative) .Text(LOCTEXT("MirrorPosToNegLabel", "+ to -")) + SSegmentedControl<EMirrorDirection>::Slot(EMirrorDirection::NegativeToPositive) .Text(LOCTEXT("MirrorNegToPosLabel", "- to +")) ] ] ] +SVerticalBox::Slot() .Padding(0.f, WeightEditVerticalPadding) [ SNew(SBox) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("MirrorWeightsButtonLabel", "Mirror")) .ToolTipText(LOCTEXT("MirrorButtonTooltip", "Weights are copied across the given plane in the given direction.\n" "This command operates on the selected vertices.")) .OnClicked_Lambda([this]() { if (Tool.IsValid() && ToolSettings.IsValid()) { Tool->MirrorWeights(ToolSettings->MirrorAxis, ToolSettings->MirrorDirection); } return FReply::Handled(); }) ] ] ]
1400 Операция — EditWeightsCategory.AddCustomRow(LOCTEXT("NormalizeWeightsRow", "Normalize"), false) .WholeRowContent() [ SNew(SHorizontalBox) .IsEnabled_Lambda([this]{ return Tool->HasActiveSelectionOnMainMesh(); }) +SHorizontalBox::Slot() .Padding(2.f, WeightEditVerticalPadding) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("NormalizeWeightsButtonLabel", "Normalize")) .ToolTipText(LOCTEXT("NormalizeWeightsTooltip", "Forces the weights on the selected vertices to sum to 1.\n" "This command operates on the selected vertices.")) .IsEnabled_Lambda([this]() { return ToolSettings.IsValid() ? ToolSettings->EditingMode == EWeightEditMode::Mesh : false; }) .OnClicked_Lambda([this]() { if (Tool.IsValid()) { Tool->NormalizeWeights(); } return FReply::Handled(); }) ] +SHorizontalBox::Slot() .Padding(2.f, WeightEditVerticalPadding) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("HammerWeightsButtonLabel", "Hammer")) .ToolTipText(LOCTEXT("HammerWeightsTooltip", "Copies the weight of the nearest non-selected vertex.\n" "This command operates on the selected vertices.")) .IsEnabled_Lambda([this]() { return ToolSettings.IsValid() ? ToolSettings->EditingMode == EWeightEditMode::Mesh : false; }) .OnClicked_Lambda([this]() { if (Tool.IsValid()) { Tool->HammerWeights(); } return FReply::Handled(); }) ] ]
1456 Операция — EditWeightsCategory.AddCustomRow(LOCTEXT("PruneWeightsRow", "Prune"), false) .WholeRowContent() [ SNew(SHorizontalBox) .IsEnabled_Lambda([this]{ return Tool->HasActiveSelectionOnMainMesh(); }) +SHorizontalBox::Slot() .Padding(2.f, WeightEditVerticalPadding) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("PruneWeightsButtonLabel", "Prune")) .ToolTipText(LOCTEXT("PruneButtonTooltip", "Removes influences with weights below the given threshold value.\n" "Pruned bones are removed from the list of bones affecting the given vertex.\n" "Pruned bones will no longer receive weight when a vertex is normalized.\n" "This command operates on the selected vertices.")) .OnClicked_Lambda([this]() { if (ToolSettings.IsValid()) { ToolSettings->WeightTool->PruneWeights(ToolSettings->PruneValue, TArray<BoneIndex>()); } return FReply::Handled(); }) ] +SHorizontalBox::Slot() .Padding(2.f, WeightEditVerticalPadding) [ SNew(SSpinBox<float>) .MinValue(0.f) .MaxValue(1.f) .Value_Lambda([this]() { return ToolSettings.IsValid() ? ToolSettings->PruneValue : 0.01; }) .OnValueChanged_Lambda([this](float NewValue) { if (ToolSettings.IsValid()) { ToolSettings->PruneValue = NewValue; } }) .OnValueCommitted_Lambda([this](float NewValue, ETextCommit::Type CommitType) { if (ToolSettings.IsValid()) { ToolSettings->SaveConfig(); } }) ] ]
1511 Операция — EditWeightsCategory.AddCustomRow(LOCTEXT("ClampInfluencesRow", "Clamp"), false) .WholeRowContent() [ SNew(SHorizontalBox) .IsEnabled_Lambda([this] { return Tool.IsValid() ? Tool->HasActiveSelectionOnMainMesh() : false; }) +SHorizontalBox::Slot() .Padding(2.f, WeightEditVerticalPadding) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("ClampInfluencesButtonLabel", "Clamp")) .ToolTipText(LOCTEXT("ClampInfluencesButtonTooltip", "Clamp the number of influences to not exceed the target value.\n" "Removes smallest influences first.\n" "This command operates on the selected vertices.")) .OnClicked_Lambda([this]() { if (ToolSettings.IsValid()) { ToolSettings->WeightTool->ClampInfluences(ToolSettings->ClampValue); } return FReply::Handled(); }) ] +SHorizontalBox::Slot() .Padding(2.f, WeightEditVerticalPadding) [ SNew(SSpinBox<int32>) .MinValue(1) .MaxValue(24) .Value_Lambda([this]() { return ToolSettings.IsValid() ? ToolSettings->ClampValue : 8; }) .OnValueChanged_Lambda([this](int32 NewValue) { if (ToolSettings.IsValid()) { ToolSettings->ClampValue = NewValue; } }) .OnValueCommitted_Lambda([this](int32 NewValue, ETextCommit::Type CommitType) { if (ToolSettings.IsValid()) { ToolSettings->SaveConfig(); } }) ] ]
1568 Операция — EditWeightsCategory.AddCustomRow(LOCTEXT("CopyPasteWeightsRow", "Copy Paste"), false) .WholeRowContent() [ SNew(SHorizontalBox) .IsEnabled_Lambda([this] { return Tool.IsValid() ? Tool->HasActiveSelectionOnMainMesh() : false; }) +SHorizontalBox::Slot() .Padding(2.f, WeightEditVerticalPadding) [ SNew(SBox) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("CopyWeightsButtonLabel", "Copy")) .ToolTipText(LOCTEXT("CopyButtonTooltip", "Copy the average weights of the selected vertices to the clipboard. \n" "This is designed to work with the Paste command.")) .OnClicked_Lambda([this]() { if (ToolSettings.IsValid()) { ToolSettings->WeightTool->CopyWeights(); } return FReply::Handled(); }) ] ] +SHorizontalBox::Slot() .Padding(2.f, WeightEditVerticalPadding) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("PasteWeightsButtonLabel", "Paste")) .ToolTipText(LOCTEXT("PasteButtonTooltip", "Paste the weights on the selected vertices.\n" "This command requires the clipboard contain weights from the Copy command.")) .OnClicked_Lambda([this]() { if (ToolSettings.IsValid()) { ToolSettings->WeightTool->PasteWeights(); } return FReply::Handled(); }) ] ]
1620 Операция — EditWeightsCategory.AddCustomRow(LOCTEXT("VertexEditorRow", "Component Editor"), false) .WholeRowContent() [ SNew(SBox) .IsEnabled_Lambda([this] { return Tool.IsValid() ? Tool->HasActiveSelectionOnMainMesh() : false; }) [ SNew(SVertexWeightEditor, ToolSettings->WeightTool) ] ]
```

<a id="sym-96905"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef461d02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 532 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef461d02(EComponentSelectionMode Mode, const FText& Label, const FText& Tooltip, const FName IconName)
```

Лямбда AST · строки 532–555

```
531 Захват лямбды — [&ToolbarBuilder, this]
533 Вызывает ToolbarBuilder.AddToolBarButton(FUIAction( FExecuteAction::CreateLambda([this, Mode]() { if (ToolSettings.IsValid()) { const bool bConvertSelection = FSlateApplication::Get().GetModifierKeys().IsControlDown(); ToolSettings->SetComponentSelectionMode(Mode, bConvertSelection); } }), FCanExecuteAction::CreateLambda([this]() { return ToolSettings.IsValid() ? ToolSettings->EditingMode == EWeightEditMode::Mesh : false; }), FIsActionChecked::CreateLambda([this, Mode]() { return ToolSettings.IsValid() ? ToolSettings->ComponentSelectionMode == Mode : false; })), NAME_None, // Extension hook Label, // Label Tooltip, // Tooltip FSlateIcon(FModelingToolsEditorModeStyle::Get()->GetStyleSetName(), IconName), EUserInterfaceActionType::ToggleButton)
```

<a id="sym-96906"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef461d02::__anon7c75ef461e02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 535 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef461d02::__anon7c75ef461e02()
```

Лямбда AST · строки 535–541

```
534 Захват лямбды — [this, Mode]
536 Если (ToolSettings.IsValid())
538   Объявляет — const bool bConvertSelection = FSlateApplication::Get().GetModifierKeys().IsControlDown();
539   Вызывает ToolSettings->SetComponentSelectionMode(Mode, bConvertSelection)
```

<a id="sym-96907"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef461d02::__anon7c75ef461f02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 543 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef461d02::__anon7c75ef461f02()
```

Лямбда AST · строки 543–545

```
542 Захват лямбды — [this]
544 Возвращает ToolSettings.IsValid() ? ToolSettings->EditingMode == EWeightEditMode::Mesh : false
```

<a id="sym-96908"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef461d02::__anon7c75ef462002

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 547 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef461d02::__anon7c75ef462002()
```

Лямбда AST · строки 547–549

```
546 Захват лямбды — [this, Mode]
548 Возвращает ToolSettings.IsValid() ? ToolSettings->ComponentSelectionMode == Mode : false
```

<a id="sym-96909"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 612 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462102()
```

Лямбда AST · строки 612–621

```
611 Захват лямбды — [this]
613 Если (Tool.IsValid())
616   Объявляет — const bool bHasSelection = Tool->GetMainMeshSelector()->IsAnyComponentSelected();
617   Объявляет — const bool bAlreadyIsolatingSelection = !Tool->GetSelectionIsolator()->CanIsolate();
618   Возвращает bHasSelection || bAlreadyIsolatingSelection
620 Возвращает false
```

<a id="sym-96910"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 623 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462202()
```

Лямбда AST · строки 623–630

```
622 Захват лямбды — [this]
624 Если (Tool.IsValid())
626   Объявляет — const bool bAlreadyIsolatingSelection = !Tool->GetSelectionIsolator()->CanIsolate();
627   Возвращает bAlreadyIsolatingSelection ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
629 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-96911"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462302

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 632 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462302(ECheckBoxState InCheckBoxState)
```

Лямбда AST · строки 632–644

```
631 Захват лямбды — [this]
633 Если (UWeightToolSelectionIsolator* SelectionIsolator = Tool.IsValid() ? Tool->GetSelectionIsolator() : nullptr)
635   Если (InCheckBoxState == ECheckBoxState::Checked)
637     Вызывает SelectionIsolator->IsolateSelectionAsTransaction()
639   Иначе
641     Вызывает SelectionIsolator->UnIsolateSelectionAsTransaction()
```

<a id="sym-96912"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462402

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 648 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462402()
```

Лямбда AST · строки 648–655

```
647 Захват лямбды — [this]
649 Если (!Tool.IsValid() || !Tool->GetSelectionIsolator()->CanIsolate())
651   Возвращает LOCTEXT("ShowAllButtonLabel", "Show Full Mesh")
654 Возвращает LOCTEXT("IsolateButtonLabel", "Isolate Selected")
```

<a id="sym-96913"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462502

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 671 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462502
```

Лямбда AST · строки 671–673

```
670 Захват лямбды — [this]
672 Возвращает Tool.IsValid() ? Tool->GetActiveMeshSelector()->IsAnyComponentSelected() : false
```

<a id="sym-96914"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462602

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 680 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462602()
```

Лямбда AST · строки 680–686

```
679 Захват лямбды — [this]
681 Если (Tool.IsValid())
683   Вызывает Tool->GetActiveMeshSelector()->GrowSelection()
685 Возвращает FReply::Handled()
```

<a id="sym-96915"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462702

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 694 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462702
```

Лямбда AST · строки 694–696

```
693 Захват лямбды — [this]
695 Возвращает Tool.IsValid() ? Tool->GetActiveMeshSelector()->IsAnyComponentSelected() : false
```

<a id="sym-96916"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462802

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 703 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462802()
```

Лямбда AST · строки 703–709

```
702 Захват лямбды — [this]
704 Если (Tool.IsValid())
706   Вызывает Tool->GetActiveMeshSelector()->ShrinkSelection()
708 Возвращает FReply::Handled()
```

<a id="sym-96917"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462902

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 717 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462902
```

Лямбда AST · строки 717–719

```
716 Захват лямбды — [this]
718 Возвращает Tool.IsValid() ? Tool->GetActiveMeshSelector()->IsAnyComponentSelected() : false
```

<a id="sym-96918"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462a02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 726 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462a02()
```

Лямбда AST · строки 726–732

```
725 Захват лямбды — [this]
727 Если (Tool.IsValid())
729   Вызывает Tool->GetActiveMeshSelector()->FloodSelection()
731 Возвращает FReply::Handled()
```

<a id="sym-96919"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462b02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 746 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462b02
```

Лямбда AST · строки 746–749

```
745 Захват лямбды — [this]
748 Возвращает ToolSettings.IsValid() ? ToolSettings->MeshSelectMode == EMeshTransferOption::Target : false
```

<a id="sym-96920"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462c02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 757 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462c02()
```

Лямбда AST · строки 757–763

```
756 Захват лямбды — [this]
758 Если (Tool.IsValid())
760   Вызывает Tool->SelectAffected()
762 Возвращает FReply::Handled()
```

<a id="sym-96921"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462d02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 771 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462d02
```

Лямбда AST · строки 771–773

```
770 Захват лямбды — [this]
772 Возвращает Tool.IsValid() ? Tool->GetActiveMeshSelector()->IsAnyComponentSelected() : false
```

<a id="sym-96922"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462e02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 779 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462e02()
```

Лямбда AST · строки 779–785

```
778 Захват лямбды — [this]
780 Если (Tool.IsValid())
782   Вызывает Tool->GetActiveMeshSelector()->SelectBorder()
784 Возвращает FReply::Handled()
```

<a id="sym-96923"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462f02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 799 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef462f02
```

Лямбда AST · строки 799–802

```
798 Захват лямбды — [this]
801 Возвращает ToolSettings.IsValid() ? ToolSettings->MeshSelectMode == EMeshTransferOption::Target : false
```

<a id="sym-96924"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463002

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 809 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463002()
```

Лямбда AST · строки 809–815

```
808 Захват лямбды — [this]
810 Если (Tool.IsValid())
812   Вызывает Tool->SelectByInfluenceCount(Tool->GetWeightToolProperties()->ClampSelectValue)
814 Возвращает FReply::Handled()
```

<a id="sym-96925"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 825 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463102()
```

Лямбда AST · строки 825–827

```
824 Захват лямбды — [this]
826 Возвращает ToolSettings.IsValid() ? ToolSettings->ClampSelectValue : 8
```

<a id="sym-96926"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 829 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463202(int32 NewValue)
```

Лямбда AST · строки 829–834

```
828 Захват лямбды — [this]
830 Если (ToolSettings.IsValid())
832   Записывает в ToolSettings->ClampSelectValue значение NewValue
```

<a id="sym-96927"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463302

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 836 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463302(int32 NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 836–841

```
835 Захват лямбды — [this]
837 Если (ToolSettings.IsValid())
839   Вызывает ToolSettings->SaveConfig()
```

<a id="sym-96928"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463402

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 855 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463402()
```

Лямбда AST · строки 855–857

```
854 Захват лямбды — [this]
856 Возвращает Tool.IsValid() && !Tool->HasActiveSelectionOnMainMesh() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-96929"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463502

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 859 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463502()
```

Лямбда AST · строки 859–861

```
858 Захват лямбды — [this]
860 Возвращает LOCTEXT("NothingSelectedLabel", "Select vertices on target mesh to edit weights...")
```

<a id="sym-96930"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463602

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 871 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463602
```

Лямбда AST · строки 871–873

```
870 Захват лямбды — [this]
872 Возвращает Tool.IsValid() && Tool->HasActiveSelectionOnMainMesh()
```

<a id="sym-96931"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463702

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 883 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463702()
```

Лямбда AST · строки 883–885

```
882 Захват лямбды — [this]
884 Возвращает ToolSettings.IsValid() ? ToolSettings->DirectEditState.EditMode : EWeightEditOperation::Add
```

<a id="sym-96932"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463802

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 887 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463802(EWeightEditOperation Mode)
```

Лямбда AST · строки 887–893

```
886 Захват лямбды — [this]
888 Если (ToolSettings.IsValid())
890   Записывает в ToolSettings->DirectEditState.EditMode значение Mode
891   Вызывает ToolSettings->DirectEditState.Reset()
```

<a id="sym-96933"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463902

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 910 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463902()
```

Лямбда AST · строки 910–913

```
909 Захват лямбды — [this]
911 Объявляет — const bool bIsVisible = ToolSettings.IsValid() && ToolSettings->DirectEditState.EditMode != EWeightEditOperation::Relax;
912 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-96934"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463a02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 915 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463a02()
```

Лямбда AST · строки 915–917

```
914 Захват лямбды — [this]
916 Возвращает ToolSettings.IsValid() ? ToolSettings->DirectEditState.GetModeMinValue() : 0.f
```

<a id="sym-96935"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463b02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 919 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463b02()
```

Лямбда AST · строки 919–921

```
918 Захват лямбды — [this]
920 Возвращает ToolSettings.IsValid() ? ToolSettings->DirectEditState.GetModeMaxValue() : 0.f
```

<a id="sym-96936"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463c02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 923 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463c02()
```

Лямбда AST · строки 923–925

```
922 Захват лямбды — [this]
924 Возвращает ToolSettings.IsValid() ? ToolSettings->DirectEditState.GetModeMinValue() : 0.f
```

<a id="sym-96937"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463d02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 927 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463d02()
```

Лямбда AST · строки 927–929

```
926 Захват лямбды — [this]
928 Возвращает ToolSettings.IsValid() ? ToolSettings->DirectEditState.GetModeMaxValue() : 0.f
```

<a id="sym-96938"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463e02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 931 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463e02()
```

Лямбда AST · строки 931–933

```
930 Захват лямбды — [this]
932 Возвращает ToolSettings.IsValid() ? ToolSettings->DirectEditState.CurrentValue : 0.f
```

<a id="sym-96939"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463f02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 935 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef463f02(float NewValue)
```

Лямбда AST · строки 935–961

```
934 Захват лямбды — [this]
936 Если (ToolSettings.IsValid())
938   Записывает в ToolSettings->DirectEditState.CurrentValue значение NewValue
940   Если (ToolSettings->DirectEditState.bInTransaction)
942     Объявляет — float Value = NewValue;
943     Если (ToolSettings->DirectEditState.EditMode == EWeightEditOperation::Add)
945       Записывает в Value значение NewValue - ToolSettings->DirectEditState.StartValue
948     Если (Tool.IsValid())
950       Объявляет — constexpr bool bShouldTransact = false;
951       Вызывает Tool->EditWeightsOnVertices( Tool->GetCurrentBoneIndex(), Value, 0, // iterations ToolSettings->DirectEditState.EditMode, Tool->GetMainMeshSelector()->GetSelectedVertices(), bShouldTransact)
```

<a id="sym-96940"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464002

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 963 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464002(float NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 963–982

```
962 Захват лямбды — [this]
964 Если (ToolSettings.IsValid())
966   Если (!ToolSettings->DirectEditState.bInTransaction)
968     Если (Tool.IsValid())
970       Объявляет — constexpr bool bShouldTransact = true;
971       Вызывает Tool->EditWeightsOnVertices( Tool->GetCurrentBoneIndex(), NewValue, 0, // iterations ToolSettings->DirectEditState.EditMode, Tool->GetMainMeshSelector()->GetSelectedVertices(), bShouldTransact)
980   Записывает в ToolSettings->DirectEditState.bInTransaction значение false
```

<a id="sym-96941"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 984 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464102()
```

Лямбда AST · строки 984–994

```
983 Захват лямбды — [this]
985 Если (ToolSettings.IsValid())
987   Записывает в ToolSettings->DirectEditState.StartValue значение ToolSettings->DirectEditState.CurrentValue
988   Записывает в ToolSettings->DirectEditState.bInTransaction значение true
990 Если (Tool.IsValid())
992   Вызывает Tool->BeginChange()
```

<a id="sym-96942"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 996 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464202(float)
```

Лямбда AST · строки 996–1023

```
995 Захват лямбды — [this]
997 Объявляет — const FText TransactionLabel = LOCTEXT("FloodWeightChange", "Flood weights on vertices.");
998 Если (Tool.IsValid())
1000   Вызывает Tool->EndChange(TransactionLabel)
1003 Если (ToolSettings.IsValid())
1005   Записывает в ToolSettings->DirectEditState.bInTransaction значение false
1008   Если (ToolSettings->DirectEditState.EditMode == EWeightEditOperation::Multiply)
1011     Записывает в ToolSettings->DirectEditState.CurrentValue значение 1.0f
1012     Записывает в ToolSettings->DirectEditState.StartValue значение 1.0f
1016   Если (ToolSettings->DirectEditState.EditMode == EWeightEditOperation::Add)
1019     Записывает в ToolSettings->DirectEditState.CurrentValue значение 0.0f
1020     Записывает в ToolSettings->DirectEditState.StartValue значение 0.0f
```

<a id="sym-96943"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464302

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1035 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464302
```

Лямбда AST · строки 1035–1037

```
1034 Захват лямбды — [this]
1036 Возвращает Tool.IsValid() ? Tool->HasActiveSelectionOnMainMesh() : false
```

<a id="sym-96944"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464402

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1054 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464402()
```

Лямбда AST · строки 1054–1067

```
1053 Захват лямбды — [this]
1055 Если (Tool.IsValid() && ToolSettings.IsValid())
1057   Объявляет — constexpr bool bShouldTransact = true;
1058   Вызывает Tool->EditWeightsOnVertices( Tool->GetCurrentBoneIndex(), ToolSettings->AddStrength, 0, // iterations EWeightEditOperation::Add, Tool->GetMainMeshSelector()->GetSelectedVertices(), bShouldTransact)
1066 Возвращает FReply::Handled()
```

<a id="sym-96945"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464502

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1078 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464502()
```

Лямбда AST · строки 1078–1080

```
1077 Захват лямбды — [this]
1079 Возвращает ToolSettings.IsValid() ? ToolSettings->AddStrength : 1.f
```

<a id="sym-96946"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464602

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1082 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464602(float NewValue)
```

Лямбда AST · строки 1082–1087

```
1081 Захват лямбды — [this]
1083 Если (ToolSettings.IsValid())
1085   Записывает в ToolSettings->AddStrength значение NewValue
```

<a id="sym-96947"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464702

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1089 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464702(float NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 1089–1094

```
1088 Захват лямбды — [this]
1090 Если (ToolSettings.IsValid())
1092   Вызывает ToolSettings->SaveConfig()
```

<a id="sym-96948"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464802

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1105 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464802
```

Лямбда AST · строки 1105–1107

```
1104 Захват лямбды — [this]
1106 Возвращает Tool.IsValid() ? Tool->HasActiveSelectionOnMainMesh() : false
```

<a id="sym-96949"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464902

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1125 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464902()
```

Лямбда AST · строки 1125–1138

```
1124 Захват лямбды — [this]
1126 Если (Tool.IsValid() && ToolSettings.IsValid())
1128   Объявляет — constexpr bool bShouldTransact = true;
1129   Вызывает Tool->EditWeightsOnVertices( Tool->GetCurrentBoneIndex(), ToolSettings->ReplaceValue, 0, // iterations EWeightEditOperation::Replace, Tool->GetMainMeshSelector()->GetSelectedVertices(), bShouldTransact)
1137 Возвращает FReply::Handled()
```

<a id="sym-96950"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464a02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1149 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464a02()
```

Лямбда AST · строки 1149–1151

```
1148 Захват лямбды — [this]
1150 Возвращает ToolSettings.IsValid() ? ToolSettings->ReplaceValue : 1.f
```

<a id="sym-96951"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464b02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1153 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464b02(float NewValue)
```

Лямбда AST · строки 1153–1158

```
1152 Захват лямбды — [this]
1154 Если (ToolSettings.IsValid())
1156   Записывает в ToolSettings->ReplaceValue значение NewValue
```

<a id="sym-96952"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464c02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1160 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464c02(float NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 1160–1165

```
1159 Захват лямбды — [this]
1161 Если (ToolSettings.IsValid())
1163   Вызывает ToolSettings->SaveConfig()
```

<a id="sym-96953"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464d02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1175 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464d02
```

Лямбда AST · строки 1175–1175

```
1175 Захват лямбды — [this]
1175 Возвращает Tool->HasActiveSelectionOnMainMesh()
```

<a id="sym-96954"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464e02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1192 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464e02()
```

Лямбда AST · строки 1192–1198

```
1191 Захват лямбды — [this]
1193 Если (ToolSettings.IsValid())
1195   Вызывает ToolSettings->WeightTool->AverageWeights(ToolSettings->AverageStrength)
1197 Возвращает FReply::Handled()
```

<a id="sym-96955"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464f02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1209 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef464f02()
```

Лямбда AST · строки 1209–1211

```
1208 Захват лямбды — [this]
1210 Возвращает ToolSettings.IsValid() ? ToolSettings->AverageStrength : 1.f
```

<a id="sym-96956"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465002

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1213 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465002(float NewValue)
```

Лямбда AST · строки 1213–1218

```
1212 Захват лямбды — [this]
1214 Если (ToolSettings.IsValid())
1216   Записывает в ToolSettings->AverageStrength значение NewValue
```

<a id="sym-96957"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1220 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465102(float NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 1220–1225

```
1219 Захват лямбды — [this]
1221 Если (ToolSettings.IsValid())
1223   Вызывает ToolSettings->SaveConfig()
```

<a id="sym-96958"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1236 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465202
```

Лямбда AST · строки 1236–1238

```
1235 Захват лямбды — [this]
1237 Возвращает Tool.IsValid() ? Tool->HasActiveSelectionOnMainMesh() : false
```

<a id="sym-96959"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465302

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1255 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465302()
```

Лямбда AST · строки 1255–1269

```
1254 Захват лямбды — [this]
1256 Если (Tool.IsValid() && ToolSettings.IsValid())
1258   Объявляет — constexpr bool bShouldTransact = true;
1259   Объявляет — constexpr int32 DefaultRelaxIterations = 5;
1260   Вызывает Tool->EditWeightsOnVertices( Tool->GetCurrentBoneIndex(), ToolSettings->RelaxStrength, DefaultRelaxIterations, EWeightEditOperation::Relax, Tool->GetMainMeshSelector()->GetSelectedVertices(), bShouldTransact)
1268 Возвращает FReply::Handled()
```

<a id="sym-96960"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465402

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1280 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465402()
```

Лямбда AST · строки 1280–1282

```
1279 Захват лямбды — [this]
1281 Возвращает ToolSettings.IsValid() ? ToolSettings->RelaxStrength : 0.5f
```

<a id="sym-96961"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465502

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1284 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465502(float NewValue)
```

Лямбда AST · строки 1284–1289

```
1283 Захват лямбды — [this]
1285 Если (ToolSettings.IsValid())
1287   Записывает в ToolSettings->RelaxStrength значение NewValue
```

<a id="sym-96962"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465602

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1291 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465602(float NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 1291–1296

```
1290 Захват лямбды — [this]
1292 Если (ToolSettings.IsValid())
1294   Вызывает ToolSettings->SaveConfig()
```

<a id="sym-96963"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465702

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1306 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465702
```

Лямбда AST · строки 1306–1306

```
1306 Захват лямбды — [this]
1306 Возвращает Tool->HasActiveSelectionOnMainMesh()
```

<a id="sym-96964"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465802

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1335 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465802()
```

Лямбда AST · строки 1335–1337

```
1334 Захват лямбды — [this]
1336 Возвращает ToolSettings.IsValid() ? ToolSettings->MirrorAxis : TEnumAsByte<EAxis::Type>(EAxis::X)
```

<a id="sym-96965"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465902

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1339 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465902(EAxis::Type Mode)
```

Лямбда AST · строки 1339–1344

```
1338 Захват лямбды — [this]
1340 Если (ToolSettings.IsValid())
1342   Записывает в ToolSettings->MirrorAxis значение Mode
```

<a id="sym-96966"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465a02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1358 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465a02()
```

Лямбда AST · строки 1358–1360

```
1357 Захват лямбды — [this]
1359 Возвращает ToolSettings.IsValid() ? ToolSettings->MirrorDirection : EMirrorDirection::PositiveToNegative
```

<a id="sym-96967"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465b02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1362 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465b02(EMirrorDirection Mode)
```

Лямбда AST · строки 1362–1367

```
1361 Захват лямбды — [this]
1363 Если (ToolSettings.IsValid())
1365   Записывает в ToolSettings->MirrorDirection значение Mode
```

<a id="sym-96968"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465c02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1388 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465c02()
```

Лямбда AST · строки 1388–1394

```
1387 Захват лямбды — [this]
1389 Если (Tool.IsValid() && ToolSettings.IsValid())
1391   Вызывает Tool->MirrorWeights(ToolSettings->MirrorAxis, ToolSettings->MirrorDirection)
1393 Возвращает FReply::Handled()
```

<a id="sym-96969"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465d02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1404 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465d02
```

Лямбда AST · строки 1404–1404

```
1404 Захват лямбды — [this]
1404 Возвращает Tool->HasActiveSelectionOnMainMesh()
```

<a id="sym-96970"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465e02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1417 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465e02()
```

Лямбда AST · строки 1417–1419

```
1416 Захват лямбды — [this]
1418 Возвращает ToolSettings.IsValid() ? ToolSettings->EditingMode == EWeightEditMode::Mesh : false
```

<a id="sym-96971"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465f02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1421 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef465f02()
```

Лямбда AST · строки 1421–1427

```
1420 Захват лямбды — [this]
1422 Если (Tool.IsValid())
1424   Вызывает Tool->NormalizeWeights()
1426 Возвращает FReply::Handled()
```

<a id="sym-96972"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466002

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1441 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466002()
```

Лямбда AST · строки 1441–1443

```
1440 Захват лямбды — [this]
1442 Возвращает ToolSettings.IsValid() ? ToolSettings->EditingMode == EWeightEditMode::Mesh : false
```

<a id="sym-96973"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1445 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466102()
```

Лямбда AST · строки 1445–1451

```
1444 Захват лямбды — [this]
1446 Если (Tool.IsValid())
1448   Вызывает Tool->HammerWeights()
1450 Возвращает FReply::Handled()
```

<a id="sym-96974"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1460 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466202
```

Лямбда AST · строки 1460–1460

```
1460 Захват лямбды — [this]
1460 Возвращает Tool->HasActiveSelectionOnMainMesh()
```

<a id="sym-96975"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466302

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1474 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466302()
```

Лямбда AST · строки 1474–1480

```
1473 Захват лямбды — [this]
1475 Если (ToolSettings.IsValid())
1477   Вызывает ToolSettings->WeightTool->PruneWeights(ToolSettings->PruneValue, TArray<BoneIndex>())
1479 Возвращает FReply::Handled()
```

<a id="sym-96976"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466402

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1490 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466402()
```

Лямбда AST · строки 1490–1492

```
1489 Захват лямбды — [this]
1491 Возвращает ToolSettings.IsValid() ? ToolSettings->PruneValue : 0.01
```

<a id="sym-96977"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466502

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1494 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466502(float NewValue)
```

Лямбда AST · строки 1494–1499

```
1493 Захват лямбды — [this]
1495 Если (ToolSettings.IsValid())
1497   Записывает в ToolSettings->PruneValue значение NewValue
```

<a id="sym-96978"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466602

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1501 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466602(float NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 1501–1506

```
1500 Захват лямбды — [this]
1502 Если (ToolSettings.IsValid())
1504   Вызывает ToolSettings->SaveConfig()
```

<a id="sym-96979"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466702

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1516 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466702
```

Лямбда AST · строки 1516–1518

```
1515 Захват лямбды — [this]
1517 Возвращает Tool.IsValid() ? Tool->HasActiveSelectionOnMainMesh() : false
```

<a id="sym-96980"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466802

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1531 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466802()
```

Лямбда AST · строки 1531–1537

```
1530 Захват лямбды — [this]
1532 Если (ToolSettings.IsValid())
1534   Вызывает ToolSettings->WeightTool->ClampInfluences(ToolSettings->ClampValue)
1536 Возвращает FReply::Handled()
```

<a id="sym-96981"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466902

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1547 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466902()
```

Лямбда AST · строки 1547–1549

```
1546 Захват лямбды — [this]
1548 Возвращает ToolSettings.IsValid() ? ToolSettings->ClampValue : 8
```

<a id="sym-96982"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466a02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1551 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466a02(int32 NewValue)
```

Лямбда AST · строки 1551–1556

```
1550 Захват лямбды — [this]
1552 Если (ToolSettings.IsValid())
1554   Записывает в ToolSettings->ClampValue значение NewValue
```

<a id="sym-96983"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466b02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1558 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466b02(int32 NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 1558–1563

```
1557 Захват лямбды — [this]
1559 Если (ToolSettings.IsValid())
1561   Вызывает ToolSettings->SaveConfig()
```

<a id="sym-96984"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466c02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1573 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466c02
```

Лямбда AST · строки 1573–1575

```
1572 Захват лямбды — [this]
1574 Возвращает Tool.IsValid() ? Tool->HasActiveSelectionOnMainMesh() : false
```

<a id="sym-96985"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466d02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1589 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466d02()
```

Лямбда AST · строки 1589–1595

```
1588 Захват лямбды — [this]
1590 Если (ToolSettings.IsValid())
1592   Вызывает ToolSettings->WeightTool->CopyWeights()
1594 Возвращает FReply::Handled()
```

<a id="sym-96986"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466e02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1609 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466e02()
```

Лямбда AST · строки 1609–1615

```
1608 Захват лямбды — [this]
1610 Если (ToolSettings.IsValid())
1612   Вызывает ToolSettings->WeightTool->PasteWeights()
1614 Возвращает FReply::Handled()
```

<a id="sym-96987"></a>

## FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466f02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1625 · function

```
FSkinWeightDetailCustomization::AddSelectionUI::__anon7c75ef466f02
```

Лямбда AST · строки 1625–1627

```
1624 Захват лямбды — [this]
1626 Возвращает Tool.IsValid() ? Tool->HasActiveSelectionOnMainMesh() : false
```

<a id="sym-96988"></a>

## FSkinWeightDetailCustomization::AddTransferUI

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1634 · function

```
void FSkinWeightDetailCustomization::AddTransferUI(IDetailLayoutBuilder & DetailBuilder) const
```

AST · строки 1634–1727

```
1636 Если (!ensure(Tool.IsValid()))
1638   Завершает вызов без значения
1641 Объявляет — IDetailCategoryBuilder& TransferWeightsCategory = DetailBuilder.EditCategory("WeightTransfer", FText::GetEmpty(), ECategoryPriority::Important);
1642 Вызывает TransferWeightsCategory.InitiallyCollapsed(true)
1645 Операция — TransferWeightsCategory.AddCustomRow(LOCTEXT("TransferWeightsRow", "Transfer Weights"), false) .WholeRowContent() [ SNew(SBox) .Padding(0.f, WeightEditVerticalPadding) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("TransferWeightsButtonLabel", "Transfer Weights")) .ToolTipText(LOCTEXT("TransferButtonTooltip", "Weights are transferred from the source skeletal mesh.\n" "Vertices may be selected on the source and/or target mesh to filter which parts to copy from and which parts to copy to.\n" "If either mesh has no vertices selected, the whole mesh is considered.\n")) .OnClicked_Lambda([this]() { if (Tool.IsValid()) { Tool->GetWeightTransferManager()->TransferWeights(); } return FReply::Handled(); }) .IsEnabled_Lambda([this]() { return Tool.IsValid() ? Tool->GetWeightTransferManager()->CanTransferWeights() : false; }) ] ]
1674 Объявляет — const TSharedRef<IPropertyHandle> SourceSkeletalMeshHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USkinWeightsPaintToolProperties, SourceSkeletalMesh), USkinWeightsPaintToolProperties::StaticClass());
1675 Вызывает TransferWeightsCategory.AddProperty(SourceSkeletalMeshHandle)
1678 Объявляет — const TSharedRef<IPropertyHandle> LODHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USkinWeightsPaintToolProperties, SourceLOD), USkinWeightsPaintToolProperties::StaticClass());
1679 Вызывает TransferWeightsCategory.AddProperty(LODHandle)
1682 Объявляет — const TSharedRef<IPropertyHandle> SourceProfileHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USkinWeightsPaintToolProperties, SourceSkinWeightProfile), USkinWeightsPaintToolProperties::StaticClass());
1683 Вызывает TransferWeightsCategory.AddProperty(SourceProfileHandle)
1686 Объявляет — const TSharedRef<IPropertyHandle> TransferSelectModeHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USkinWeightsPaintToolProperties, MeshSelectMode), USkinWeightsPaintToolProperties::StaticClass());
1687 Объявляет — FDetailWidgetRow& TransferSelectModeRow = TransferWeightsCategory.AddCustomRow(LOCTEXT("SelectionModeRow", "Selection Mode"), false) .NameContent() [ TransferSelectModeHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SBox) .Padding(2.0f) .HAlign(HAlign_Center) [ SNew(SSegmentedControl<EMeshTransferOption>) .ToolTipText(LOCTEXT("SelectionSourceTooltip", "Choose which mesh to select components on (vertices/edges/faces).\n" "Weights will be transferred from selected components on the source to selected components on the target.\n" "If no components are selected on either the source or target, the whole mesh will be considered.\n" "Source: The mesh to copy weights FROM.\n" "Target: The mesh to copy weights TO (the main mesh in the tool).")) .Value_Lambda([this]() { return ToolSettings.IsValid() ? ToolSettings->MeshSelectMode : EMeshTransferOption::Target; }) .OnValueChanged_Lambda([this](EMeshTransferOption Mode) { if (ToolSettings.IsValid()) { ToolSettings->MeshSelectMode = Mode; ToolSettings->WeightTool->UpdateSelectorState(); } }) + SSegmentedControl<EMeshTransferOption>::Slot(EMeshTransferOption::Source) .Text(LOCTEXT("SourceMode", "Source")) +SSegmentedControl<EMeshTransferOption>::Slot(EMeshTransferOption::Target) .Text(LOCTEXT("TargetMode", "Target")) ] ];
1725 Объявляет — const TSharedRef<IPropertyHandle> PreviewOffsetHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USkinWeightsPaintToolProperties, SourcePreviewOffset), USkinWeightsPaintToolProperties::StaticClass());
1726 Вызывает TransferWeightsCategory.AddProperty(PreviewOffsetHandle)
```

<a id="sym-96989"></a>

## FSkinWeightDetailCustomization::AddTransferUI::__anon7c75ef467002

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1659 · function

```
FSkinWeightDetailCustomization::AddTransferUI::__anon7c75ef467002()
```

Лямбда AST · строки 1659–1665

```
1658 Захват лямбды — [this]
1660 Если (Tool.IsValid())
1662   Вызывает Tool->GetWeightTransferManager()->TransferWeights()
1664 Возвращает FReply::Handled()
```

<a id="sym-96990"></a>

## FSkinWeightDetailCustomization::AddTransferUI::__anon7c75ef467102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1667 · function

```
FSkinWeightDetailCustomization::AddTransferUI::__anon7c75ef467102()
```

Лямбда AST · строки 1667–1669

```
1666 Захват лямбды — [this]
1668 Возвращает Tool.IsValid() ? Tool->GetWeightTransferManager()->CanTransferWeights() : false
```

<a id="sym-96991"></a>

## FSkinWeightDetailCustomization::AddTransferUI::__anon7c75ef467202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1706 · function

```
FSkinWeightDetailCustomization::AddTransferUI::__anon7c75ef467202()
```

Лямбда AST · строки 1706–1708

```
1705 Захват лямбды — [this]
1707 Возвращает ToolSettings.IsValid() ? ToolSettings->MeshSelectMode : EMeshTransferOption::Target
```

<a id="sym-96992"></a>

## FSkinWeightDetailCustomization::AddTransferUI::__anon7c75ef467302

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1710 · function

```
FSkinWeightDetailCustomization::AddTransferUI::__anon7c75ef467302(EMeshTransferOption Mode)
```

Лямбда AST · строки 1710–1716

```
1709 Захват лямбды — [this]
1711 Если (ToolSettings.IsValid())
1713   Записывает в ToolSettings->MeshSelectMode значение Mode
1714   Вызывает ToolSettings->WeightTool->UpdateSelectorState()
```

<a id="sym-96993"></a>

## SVertexWeightItem::Construct

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1729 · function

```
void SVertexWeightItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTableView)
```

AST · строки 1729–1734

```
1731 Записывает в Element значение InArgs._Element
1732 Записывает в ParentTable значение InArgs._ParentTable
1733 Вызывает SMultiColumnTableRow<TSharedPtr<FWeightEditorElement>>::Construct(FSuperRowType::FArguments(), OwnerTableView)
```

<a id="sym-96994"></a>

## SVertexWeightItem::GenerateWidgetForColumn

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1736 · function

```
TSharedRef<SWidget> SVertexWeightItem::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 1736–1870

```
1738 Если (ColumnName == ColumnName_Bone)
1740   Объявляет — const FName BoneName = ParentTable->Tool.IsValid() ? ParentTable->Tool->GetBoneNameFromIndex(Element->BoneIndex) : NAME_None;
1741   Возвращает SNew(STextBlock) .Text_Lambda([Tool = ParentTable->Tool, BoneName, BoneIndex = Element->BoneIndex]() { bool bLocked = Tool.IsValid() ? Tool->GetFinalLockedBoneIndices().Contains(BoneIndex) : false; return FText::Format(LOCTEXT("VertexWeightBoneNameFormat", "{0}{1}"), FText::FromName(BoneName), bLocked ? LOCTEXT("VertexWeightBoneNameLockedText", " (Locked)") : FText()); })
1751 Если (ColumnName == ColumnName_Weight)
1753   Возвращает SNew(SNumericEntryBox<float>) .AllowSpin(true) .MinSliderValue(0.f) .MinValue(0.f) .MaxSliderValue(1.0f) .MaxValue(1.f) .Value_Lambda([this]() { if (bInTransaction) { return ValueDuringSlide; } if (!ParentTable->Tool.IsValid()) { return 0.f; } return ParentTable->Tool->GetAverageWeightOnBone(Element->BoneIndex, ParentTable->Tool->GetMainMeshSelector()->GetSelectedVertices()); }) .OnValueChanged_Lambda([this](float NewValue) { if (bInTransaction) { ValueDuringSlide = NewValue; if (ParentTable->Tool.IsValid()) { const bool bScalingUp = NewValue >= ValueAtStartOfSlide || FMath::IsNearlyEqual(ValueAtStartOfSlide, 0.f); const float RangeEnd = bScalingUp ? 1.f : 0.f; float RelativeScale = (NewValue - ValueAtStartOfSlide) * 1.f / (RangeEnd - ValueAtStartOfSlide); RelativeScale *= bScalingUp ? 1.f : -1.f; constexpr bool bShouldTransact = false; ParentTable->Tool->EditWeightsOnVertices( Element->BoneIndex, RelativeScale, 0, // iterations EWeightEditOperation::RelativeScale, ParentTable->Tool->GetMainMeshSelector()->GetSelectedVertices(), bShouldTransact); } } }) .OnValueCommitted_Lambda([this](float NewValue, ETextCommit::Type CommitType) { if (!bInTransaction) { if (ParentTable->Tool.IsValid()) { constexpr bool bShouldTransact = true; ParentTable->Tool->EditWeightsOnVertices( Element->BoneIndex, NewValue, 0, // iterations, EWeightEditOperation::Replace, ParentTable->Tool->GetMainMeshSelector()->GetSelectedVertices(), bShouldTransact); } } bInTransaction = false; }) .OnBeginSliderMovement_Lambda([this]() { if (ParentTable->Tool.IsValid()) { ParentTable->Tool->BeginChange(); ValueAtStartOfSlide = ParentTable->Tool->GetAverageWeightOnBone(Element->BoneIndex, ParentTable->Tool->GetMainMeshSelector()->GetSelectedVertices()); } ValueDuringSlide = ValueAtStartOfSlide; bInTransaction = true; }) .OnEndSliderMovement_Lambda([this](float) { if (ParentTable->Tool.IsValid()) { const FText TransactionLabel = LOCTEXT("DirectWeightChange", "Scale weights on vertices."); ParentTable->Tool->EndChange(TransactionLabel); } bInTransaction = false; }) .ToolTipText(LOCTEXT("WeightSliderToolTip", "Set the weight on this bone for the selected vertices."))
1836 Если (ColumnName == ColumnName_Prune)
1838   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .HAlign(HAlign_Right) .ToolTipText(LOCTEXT("PruneInfluence", "Prune the influence from the selected vertices.")) .OnClicked_Lambda([this]() -> FReply { // use a negative threshold weight that no weight will ever // be below because we only want to prune based on the bone, regardless of the weight if (ParentTable->Tool.IsValid()) { constexpr float NegativeThreshold = -1.0f; ParentTable->Tool->PruneWeights(NegativeThreshold, {Element->BoneIndex}); } return FReply::Handled(); }) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
1868 Вызывает checkNoEntry()
1869 Возвращает SNullWidget::NullWidget
```

<a id="sym-96995"></a>

## SVertexWeightItem::GenerateWidgetForColumn::__anon7c75ef467402

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1743 · function

```
SVertexWeightItem::GenerateWidgetForColumn::__anon7c75ef467402()
```

Лямбда AST · строки 1743–1748

```
1742 Захват лямбды — [Tool = ParentTable->Tool, BoneName, BoneIndex = Element->BoneIndex]
1744 Объявляет — bool bLocked = Tool.IsValid() ? Tool->GetFinalLockedBoneIndices().Contains(BoneIndex) : false;
1745 Возвращает FText::Format(LOCTEXT("VertexWeightBoneNameFormat", "{0}{1}"), FText::FromName(BoneName), bLocked ? LOCTEXT("VertexWeightBoneNameLockedText", " (Locked)") : FText())
```

<a id="sym-96996"></a>

## SVertexWeightItem::GenerateWidgetForColumn::__anon7c75ef467502

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1760 · function

```
SVertexWeightItem::GenerateWidgetForColumn::__anon7c75ef467502()
```

Лямбда AST · строки 1760–1772

```
1759 Захват лямбды — [this]
1761 Если (bInTransaction)
1763   Возвращает ValueDuringSlide
1766 Если (!ParentTable->Tool.IsValid())
1768   Возвращает 0.f
1771 Возвращает ParentTable->Tool->GetAverageWeightOnBone(Element->BoneIndex, ParentTable->Tool->GetMainMeshSelector()->GetSelectedVertices())
```

<a id="sym-96997"></a>

## SVertexWeightItem::GenerateWidgetForColumn::__anon7c75ef467602

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1774 · function

```
SVertexWeightItem::GenerateWidgetForColumn::__anon7c75ef467602(float NewValue)
```

Лямбда AST · строки 1774–1795

```
1773 Захват лямбды — [this]
1775 Если (bInTransaction)
1777   Записывает в ValueDuringSlide значение NewValue
1779   Если (ParentTable->Tool.IsValid())
1781     Объявляет — const bool bScalingUp = NewValue >= ValueAtStartOfSlide || FMath::IsNearlyEqual(ValueAtStartOfSlide, 0.f);
1782     Объявляет — const float RangeEnd = bScalingUp ? 1.f : 0.f;
1783     Объявляет — float RelativeScale = (NewValue - ValueAtStartOfSlide) * 1.f / (RangeEnd - ValueAtStartOfSlide);
1784     Обновляет RelativeScale операцией *= с bScalingUp ? 1.f : -1.f
1785     Объявляет — constexpr bool bShouldTransact = false;
1786     Вызывает ParentTable->Tool->EditWeightsOnVertices( Element->BoneIndex, RelativeScale, 0, // iterations EWeightEditOperation::RelativeScale, ParentTable->Tool->GetMainMeshSelector()->GetSelectedVertices(), bShouldTransact)
```

<a id="sym-96998"></a>

## SVertexWeightItem::GenerateWidgetForColumn::__anon7c75ef467702

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1797 · function

```
SVertexWeightItem::GenerateWidgetForColumn::__anon7c75ef467702(float NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 1797–1813

```
1796 Захват лямбды — [this]
1798 Если (!bInTransaction)
1800   Если (ParentTable->Tool.IsValid())
1802     Объявляет — constexpr bool bShouldTransact = true;
1803     Вызывает ParentTable->Tool->EditWeightsOnVertices( Element->BoneIndex, NewValue, 0, // iterations, EWeightEditOperation::Replace, ParentTable->Tool->GetMainMeshSelector()->GetSelectedVertices(), bShouldTransact)
1812 Записывает в bInTransaction значение false
```

<a id="sym-96999"></a>

## SVertexWeightItem::GenerateWidgetForColumn::__anon7c75ef467802

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1815 · function

```
SVertexWeightItem::GenerateWidgetForColumn::__anon7c75ef467802()
```

Лямбда AST · строки 1815–1823

```
1814 Захват лямбды — [this]
1816 Если (ParentTable->Tool.IsValid())
1818   Вызывает ParentTable->Tool->BeginChange()
1819   Записывает в ValueAtStartOfSlide значение ParentTable->Tool->GetAverageWeightOnBone(Element->BoneIndex, ParentTable->Tool->GetMainMeshSelector()->GetSelectedVertices())
1821 Записывает в ValueDuringSlide значение ValueAtStartOfSlide
1822 Записывает в bInTransaction значение true
```

<a id="sym-97000"></a>

## SVertexWeightItem::GenerateWidgetForColumn::__anon7c75ef467902

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1825 · function

```
SVertexWeightItem::GenerateWidgetForColumn::__anon7c75ef467902(float)
```

Лямбда AST · строки 1825–1832

```
1824 Захват лямбды — [this]
1826 Если (ParentTable->Tool.IsValid())
1828   Объявляет — const FText TransactionLabel = LOCTEXT("DirectWeightChange", "Scale weights on vertices.");
1829   Вызывает ParentTable->Tool->EndChange(TransactionLabel)
1831 Записывает в bInTransaction значение false
```

